//! Actual ticket admission, conserved custody, economic consequences and exact source binding.

use fconc_core::blake3::hash_domain;
use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use std::path::PathBuf;
use std::process::Command;

fn fixture(name: &str) -> Json {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../fixtures/dispatch/{name}.json"));
    Json::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn get<'a>(value: &'a Json, name: &str) -> &'a Json {
    value.get(name).unwrap_or_else(|| panic!("missing {name}: {value:?}"))
}

fn field<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("object") };
    &mut fields.iter_mut().find(|(key, _)| key == name).unwrap().1
}

fn insert(value: &mut Json, name: &str, item: Json) {
    let Json::Obj(fields) = value else { panic!("object") };
    assert!(!fields.iter().any(|(key, _)| key == name));
    fields.push((name.into(), item));
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("array") };
    items
}

fn array(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("array") };
    items
}

fn integer(value: &Json) -> usize {
    let Json::Str(value) = value else { panic!("exact integer string") };
    value.parse().unwrap()
}

fn ticket<'a>(doc: &'a mut Json, pour: &str) -> &'a mut Json {
    array(field(doc, "tickets")).iter_mut().find(|row| get(row, "pour") == &Json::str(pour)).unwrap()
}

fn invoke(verb: &str, name: &str, bytes: &str, exit: i32) -> Json {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dispatch-execution-ticket-{name}.json"));
    std::fs::write(&path, bytes).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["dispatch", verb, "--input"]).arg(path).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "{stdout}");
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    decode_envelope(stdout.trim()).expect("strict FMT-ENV-1 output");
    Json::parse(stdout.trim()).unwrap()
}

fn run(name: &str, input: &Json, exit: i32) -> Json {
    invoke("simulate", name, &input.encode(), exit)
}

fn load<'a>(data: &'a Json, pour: &str) -> &'a Json {
    items(get(data, "loads")).iter().find(|row| get(row, "pour") == &Json::str(pour)).unwrap()
}

fn check<'a>(data: &'a Json, pour: &str, stage: &str) -> &'a Json {
    items(get(data, "ticket_checks"))
        .iter()
        .find(|row| get(row, "pour") == &Json::str(pour) && get(row, "stage") == &Json::str(stage))
        .unwrap()
}

fn event_present(data: &Json, pour: &str, kind: &str) -> bool {
    items(get(data, "events"))
        .iter()
        .any(|event| get(event, "pour") == &Json::str(pour) && get(event, "kind") == &Json::str(kind))
}

fn causal_checks(data: &Json) {
    let events = items(get(data, "events"));
    let mut last = None;
    for check in items(get(data, "ticket_checks")) {
        let index = integer(get(check, "source_event"));
        assert!(last.is_none_or(|previous| previous < index));
        last = Some(index);
        let event = &events[index];
        for name in ["pour", "load", "at_us"] {
            assert_eq!(get(check, name), get(event, name), "causal {name}");
        }
        assert_eq!(get(get(check, "reading"), "at_us"), get(check, "at_us"));
        let kind = if get(check, "accepted") == &Json::Bool(false) {
            "Held"
        } else if get(check, "stage") == &Json::str("Release") {
            "Departed"
        } else {
            "DischargeStarted"
        };
        assert_eq!(get(event, "kind"), &Json::str(kind));
    }
}

fn balance(data: &Json, delivered: &str, retained: &str, unbatched: &str) {
    let volume = get(data, "volume_balance");
    for (name, expected) in [("delivered_yd3", delivered), ("retained_yd3", retained), ("unbatched_yd3", unbatched)] {
        assert_eq!(get(volume, name), &Json::str(expected));
    }
    assert_eq!(
        integer(get(volume, "requested_yd3")),
        integer(get(volume, "delivered_yd3"))
            + integer(get(volume, "retained_yd3"))
            + integer(get(volume, "unbatched_yd3")),
    );
}

fn refusal(output: &Json, code: &str) {
    assert!(get(output, "refusal").encode().contains(code), "{output:?}");
}

fn exact(value: &Json) {
    match value {
        Json::Int(_) => panic!("numeric JSON in an exact ticket execution"),
        Json::Arr(values) => values.iter().for_each(exact),
        Json::Obj(fields) => fields.iter().for_each(|(_, value)| exact(value)),
        _ => {}
    }
}

fn revolution_ticket(row: &mut Json, discharge: &str, forecast: &str) {
    *field(row, "limit_min") = Json::Null;
    *field(row, "limit_revs") = Json::str("100");
    *field(row, "readings") = Json::obj(vec![
        ("departure_revs", Json::str("10")),
        ("arrival_revs", Json::str("20")),
        ("discharge_revs", Json::str(discharge)),
    ]);
    *field(row, "release_forecast") =
        Json::obj(vec![("to_discharge_revs", Json::str(forecast)), ("stated_anchor_revs", Json::Null)]);
}

#[test]
fn a_pump_queue_rechecks_actual_age_and_returns_seven_yards_without_discharge() {
    let doc = fixture("simulation_ticketed_queue");
    let output = run("queue", &doc, 0);
    let data = get(&output, "data");
    assert_eq!(get(data, "schema"), &Json::str("fconc.dispatch.simulate.ticketed.report.v1"));
    assert_eq!(get(data, "conduct_scope"), &Json::str("TimingCapacityAndSuppliedDischargeTerms"));
    assert_eq!(get(data, "ticket_assessment"), &Json::str("DischargeStartOnly"));
    assert_eq!(
        get(get(data, "execution_policy"), "same_tick_precedence"),
        &Json::str("CompleteThenRevealThenValidateThenCompleteThenAcquire"),
    );
    assert_eq!(
        get(get(data, "execution_policy"), "queue_order"),
        &Json::str("DeskRankThenPourAndOriginalLoadSequence"),
    );
    assert_eq!(get(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(get(get(&output, "effect_state"), "state"), &Json::str("none"));
    assert_eq!(get(get(&output, "epistemic"), "decision_grade"), &Json::Bool(false));
    assert_eq!(get(data, "supplied"), &doc);
    balance(data, "14", "7", "0");
    assert_eq!(get(data, "stop"), &Json::str("Complete"));
    assert_eq!(get(data, "stopped_at_us"), &Json::str("1320000000"));
    let beta = load(data, "beta");
    assert_eq!(get(beta, "status"), &Json::str("Retained"));
    assert_eq!(get(beta, "hold_reason"), &Json::str("DischargeRefused"));
    for (name, at) in [
        ("batch_us", "420000000"),
        ("depart_us", "540000000"),
        ("arrive_site_us", "660000000"),
        ("back_at_plant_us", "1200000000"),
    ] {
        assert_eq!(get(get(beta, "actual"), name), &Json::str(at));
    }
    for name in ["discharge_us", "finish_us", "washout_done_us", "ready_us"] {
        assert_eq!(get(get(beta, "actual"), name), &Json::Null);
    }
    let release = check(data, "beta", "Release");
    assert_eq!(get(release, "accepted"), &Json::Bool(true));
    assert_eq!(get(release, "assessment_us"), &Json::str("780000000"));
    assert_eq!(get(get(release, "margins"), "remaining_us"), &Json::str("60000000"));
    let discharge = check(data, "beta", "Discharge");
    assert_eq!(get(discharge, "at_us"), &Json::str("1020000000"));
    assert_eq!(get(discharge, "prediction"), &Json::Null);
    assert_eq!(get(discharge, "refusal"), &Json::str("FCONC-REF-102"));
    assert!(!event_present(data, "beta", "Discharged"));
    assert!(!event_present(data, "beta", "Ready"));
    causal_checks(data);
    exact(data);
}

#[test]
fn batching_delay_changes_release_prediction_and_keeps_refused_material_at_the_plant() {
    let output = run("release-delay", &fixture("simulation_ticketed_release"), 0);
    let data = get(&output, "data");
    balance(data, "0", "8", "0");
    let row = load(data, "cancelled");
    assert_eq!(get(row, "status"), &Json::str("Retained"));
    assert_eq!(get(row, "hold_reason"), &Json::str("ReleaseRefused"));
    assert_eq!(get(get(row, "actual"), "batch_us"), &Json::str("0"));
    assert_eq!(get(get(row, "actual"), "back_at_plant_us"), &Json::str("420000000"));
    for name in ["depart_us", "arrive_site_us", "discharge_us", "finish_us", "ready_us"] {
        assert_eq!(get(get(row, "actual"), name), &Json::Null);
    }
    let release = check(data, "cancelled", "Release");
    assert_eq!(get(release, "at_us"), &Json::str("420000000"));
    assert_eq!(get(release, "assessment_us"), &Json::str("540000000"));
    assert_eq!(get(get(release, "clock"), "first_contact_us"), &Json::str("0"));
    assert_eq!(get(release, "refusal"), &Json::str("FCONC-REF-101"));
    assert_eq!(items(get(data, "ticket_checks")).len(), 1);
    assert!(event_present(data, "cancelled", "BatchCompleted"));
    assert!(!event_present(data, "cancelled", "Departed"));
    assert!(!event_present(data, "cancelled", "Discharged"));
    causal_checks(data);
}

#[test]
fn the_actual_time_limit_is_inclusive_and_one_extra_microsecond_refuses() {
    let mut doc = fixture("simulation_ticketed_queue");
    *field(ticket(&mut doc, "beta"), "limit_min") = Json::str("10");
    let output = run("time-equality", &doc, 0);
    let data = get(&output, "data");
    balance(data, "21", "0", "0");
    assert_eq!(get(get(check(data, "beta", "Discharge"), "margins"), "remaining_us"), &Json::str("0"));

    array(field(field(&mut doc, "simulation"), "delays")).push(Json::obj(vec![
        ("pour", Json::str("gamma")),
        ("load", Json::str("load")),
        ("batching_us", Json::str("0")),
        ("outbound_us", Json::str("0")),
        ("unloading_us", Json::str("1")),
        ("inbound_us", Json::str("0")),
    ]));
    let output = run("time-one-over", &doc, 0);
    let data = get(&output, "data");
    balance(data, "14", "7", "0");
    assert_eq!(get(check(data, "beta", "Release"), "accepted"), &Json::Bool(true));
    let discharge = check(data, "beta", "Discharge");
    assert_eq!(get(discharge, "at_us"), &Json::str("1020000001"));
    assert_eq!(get(discharge, "refusal"), &Json::str("FCONC-REF-102"));
}

#[test]
fn actual_revolutions_are_separate_from_release_forecasts_and_equality_passes() {
    let mut doc = fixture("simulation_ticketed_queue");
    revolution_ticket(ticket(&mut doc, "beta"), "101", "30");
    let output = run("actual-turns-over", &doc, 0);
    let data = get(&output, "data");
    let release = check(data, "beta", "Release");
    assert_eq!(get(get(release, "reading"), "revolutions"), &Json::str("10"));
    assert_eq!(get(get(release, "margins"), "term_revolutions"), &Json::str("40"));
    let discharge = check(data, "beta", "Discharge");
    assert_eq!(get(get(discharge, "reading"), "revolutions"), &Json::str("101"));
    assert_eq!(get(discharge, "refusal"), &Json::str("FCONC-REF-102"));
    balance(data, "14", "7", "0");

    revolution_ticket(ticket(&mut doc, "beta"), "100", "30");
    let output = run("actual-turns-equal", &doc, 0);
    let data = get(&output, "data");
    balance(data, "21", "0", "0");
    assert_eq!(get(get(check(data, "beta", "Discharge"), "margins"), "remaining_revolutions"), &Json::str("0"));

    revolution_ticket(ticket(&mut doc, "beta"), "100", "91");
    let output = run("forecast-turns-over", &doc, 0);
    let data = get(&output, "data");
    assert_eq!(get(check(data, "beta", "Release"), "refusal"), &Json::str("FCONC-REF-101"));
    assert!(!event_present(data, "beta", "Departed"));
    assert!(
        !items(get(data, "ticket_checks"))
            .iter()
            .any(|row| { get(row, "pour") == &Json::str("beta") && get(row, "stage") == &Json::str("Discharge") })
    );
}

#[test]
fn all_clock_anchors_preserve_observed_contact_and_use_actual_event_clocks() {
    for (anchor, term_age, at) in [
        ("first-contact", "1020000000", None),
        ("departed", "480000000", Some("540000000")),
        ("arrived", "360000000", Some("660000000")),
        ("pour-started", "0", Some("1020000000")),
    ] {
        let mut doc = fixture("simulation_ticketed_queue");
        let ticket = ticket(&mut doc, "beta");
        *field(ticket, "anchor") = Json::str(anchor);
        *field(ticket, "limit_min") = Json::str("30");
        *field(ticket, "first_contact") = Json::obj(vec![("at_us", Json::str("0"))]);
        let output = run(&format!("actual-anchor-{anchor}"), &doc, 0);
        let data = get(&output, "data");
        balance(data, "21", "0", "0");
        assert_eq!(get(get(load(data, "beta"), "actual"), "batch_us"), &Json::str("420000000"));
        for stage in ["Release", "Discharge"] {
            assert_eq!(get(get(check(data, "beta", stage), "clock"), "first_contact_us"), &Json::str("0"));
        }
        let discharge = check(data, "beta", "Discharge");
        assert_eq!(get(get(discharge, "margins"), "physical_age_us"), &Json::str("1020000000"));
        assert_eq!(get(get(discharge, "margins"), "term_age_us"), &Json::str(term_age));
        let stated = get(get(discharge, "clock"), "stated");
        if let Some(at) = at {
            assert_eq!(get(stated, "event"), &Json::str(anchor));
            assert_eq!(get(get(stated, "reading"), "at_us"), &Json::str(at));
        } else {
            assert_eq!(stated, &Json::Null);
        }
        causal_checks(data);
    }
}

#[test]
fn future_turn_anchors_are_forecast_separately_and_actual_anchors_use_observations() {
    for (anchor, forecast_anchor, actual_anchor, turns) in [
        ("departed", Json::Null, "10", "90"),
        ("arrived", Json::str("25"), "20", "80"),
        ("pour-started", Json::str("40"), "100", "0"),
    ] {
        let mut doc = fixture("simulation_ticketed_queue");
        let row = ticket(&mut doc, "beta");
        revolution_ticket(row, "100", "30");
        *field(row, "anchor") = Json::str(anchor);
        *field(field(row, "release_forecast"), "stated_anchor_revs") = forecast_anchor.clone();
        let output = run(&format!("counter-anchor-{anchor}"), &doc, 0);
        let data = get(&output, "data");
        let release = check(data, "beta", "Release");
        assert_eq!(get(get(release, "prediction"), "stated_anchor_revs"), &forecast_anchor);
        let discharge = check(data, "beta", "Discharge");
        let stated = get(get(discharge, "clock"), "stated");
        assert_eq!(get(get(stated, "reading"), "revolutions"), &Json::str(actual_anchor));
        assert_eq!(get(get(discharge, "margins"), "term_revolutions"), &Json::str(turns));
    }
}

#[test]
fn cancellation_at_batch_completion_precedes_release_admission() {
    let mut doc = fixture("simulation_ticketed_release");
    array(field(field(&mut doc, "simulation"), "cancellations"))
        .push(Json::obj(vec![("pour", Json::str("cancelled")), ("at_us", Json::str("420000000"))]));
    let output = run("cancel-at-release", &doc, 0);
    let data = get(&output, "data");
    balance(data, "0", "8", "0");
    assert_eq!(get(load(data, "cancelled"), "hold_reason"), &Json::str("Cancelled"));
    assert!(items(get(data, "ticket_checks")).is_empty());
    assert!(!event_present(data, "cancelled", "Departed"));
    let events = items(get(data, "events"));
    let position = |kind: &str| events.iter().position(|event| get(event, "kind") == &Json::str(kind)).unwrap();
    assert!(position("BatchCompleted") < position("OrderCancelled"));
    assert!(position("OrderCancelled") < position("Returned"));
}

#[test]
fn budget_prefixes_commit_only_checks_owned_by_an_emitted_physical_event() {
    for budget in ["2", "3"] {
        let mut doc = fixture("simulation_ticketed_release");
        insert(field(&mut doc, "simulation"), "max_events", Json::str(budget));
        let output = run(&format!("event-prefix-{budget}"), &doc, 4);
        let data = get(&output, "data");
        assert_eq!(get(data, "stop"), &Json::str("EventLimit"));
        assert_eq!(items(get(data, "events")).len(), budget.parse::<usize>().unwrap());
        assert_eq!(items(get(data, "ticket_checks")).len(), if budget == "2" { 0 } else { 1 });
        balance(data, "0", "8", "0");
        assert!(!event_present(data, "cancelled", "Departed"));
        if budget == "2" {
            assert_eq!(get(load(data, "cancelled"), "status"), &Json::str("AwaitingRelease"));
            assert_eq!(get(load(data, "cancelled"), "hold_reason"), &Json::Null);
        }
        causal_checks(data);
    }
    let mut doc = fixture("simulation_ticketed_queue");
    insert(field(&mut doc, "simulation"), "max_work", Json::str("1"));
    let output = run("work-prefix", &doc, 4);
    let data = get(&output, "data");
    assert_eq!(get(data, "stop"), &Json::str("WorkLimit"));
    assert!(items(get(data, "ticket_checks")).is_empty());
    causal_checks(data);
}

#[test]
fn contracts_are_complete_dated_and_explicitly_start_assessed() {
    let original = fixture("simulation_ticketed_queue");
    for (name, value) in [
        ("edition", Json::str("C94")),
        ("assessment", Json::str("finish")),
        ("source", Json::str("default")),
        ("anchor", Json::str("batch-end")),
        ("limit_min", Json::Null),
        ("limit_min", Json::str("65536")),
    ] {
        let mut doc = original.clone();
        *field(ticket(&mut doc, "beta"), name) = value.clone();
        refusal(&run(&format!("invalid-{name}-{}", value.encode().len()), &doc, 3), "102");
    }
    let mut doc = original.clone();
    array(field(&mut doc, "tickets")).pop();
    refusal(&run("missing-ticket", &doc, 3), "102");
    let mut doc = original.clone();
    let mut unknown = ticket(&mut doc, "beta").clone();
    *field(&mut unknown, "load") = Json::str("unknown");
    array(field(&mut doc, "tickets")).push(unknown);
    refusal(&run("unknown-ticket-load", &doc, 3), "606");
    let mut doc = original;
    let duplicate = ticket(&mut doc, "beta").clone();
    array(field(&mut doc, "tickets")).push(duplicate);
    run("duplicate-ticket", &doc, 2);
}

#[test]
fn revolution_limits_require_explicit_monotone_actual_readings_and_independent_forecasts() {
    let mut original = fixture("simulation_ticketed_queue");
    revolution_ticket(ticket(&mut original, "beta"), "100", "30");
    for name in ["readings", "release_forecast"] {
        let mut doc = original.clone();
        *field(ticket(&mut doc, "beta"), name) = Json::Null;
        refusal(&run(&format!("missing-{name}"), &doc, 3), "102");
    }
    let mut doc = original.clone();
    *field(field(ticket(&mut doc, "beta"), "readings"), "arrival_revs") = Json::str("9");
    refusal(&run("counter-reversal", &doc, 3), "102");
    let mut doc = original.clone();
    *field(ticket(&mut doc, "beta"), "anchor") = Json::str("arrived");
    refusal(&run("missing-future-anchor", &doc, 3), "102");
    let mut doc = original.clone();
    *field(field(ticket(&mut doc, "beta"), "release_forecast"), "stated_anchor_revs") = Json::str("1");
    refusal(&run("reset-contact-counter", &doc, 3), "102");
    let mut doc = original;
    *field(field(ticket(&mut doc, "beta"), "readings"), "discharge_revs") = Json::str("4294967296");
    refusal(&run("counter-range", &doc, 3), "102");
}

#[test]
fn strict_shapes_and_canonical_integer_strings_are_enforced_without_mode_downgrades() {
    let original = fixture("simulation_ticketed_queue");
    for (name, value) in [("valid_until_us", Json::Int(7_200_000_000)), ("limit_min", Json::str("07"))] {
        let mut doc = original.clone();
        *field(ticket(&mut doc, "beta"), name) = value;
        refusal(&run(&format!("exact-{name}"), &doc, 3), "175");
    }
    let mut doc = original.clone();
    insert(ticket(&mut doc, "beta"), "alternatives", Json::Arr(Vec::new()));
    run("planned-forecast-not-actual", &doc, 2);
    let mut doc = original.clone();
    insert(&mut doc, "unexpected", Json::Null);
    run("unknown-wrapper-field", &doc, 2);
    let mut doc = original.clone();
    let Json::Obj(fields) = ticket(&mut doc, "beta") else { panic!("ticket") };
    fields.retain(|(name, _)| name != "release_forecast");
    run("missing-explicit-forecast-field", &doc, 2);
    let mut doc = original.clone();
    *field(field(field(&mut doc, "simulation"), "snapshot"), "schema") = Json::str("fconc.dispatch.ticketed-routes.v1");
    run("qualified-snapshot-not-downgraded", &doc, 2);
    let raw = original.encode().replacen("\"schema\":", "\"schema\":\"duplicate\",\"schema\":", 1);
    refusal(&invoke("simulate", "duplicate-member", &raw, 3), "175");
}

#[test]
fn complete_contract_semantics_and_causal_checks_are_bound_in_a_distinct_result_domain() {
    let original = fixture("simulation_ticketed_queue");
    let output = run("result-original", &original, 0);
    let data = get(&output, "data");
    let domain = "fconc.dispatch.simulate.ticketed.report.v1";
    assert_eq!(get(data, "result_digest_domain"), &Json::str(domain));
    let payload = Json::obj(
        [
            "execution_policy",
            "as_of_us",
            "until_us",
            "stopped_at_us",
            "stop",
            "budget_limited",
            "work",
            "volume_balance",
            "loads",
            "events",
            "conduct_scope",
            "ticket_assessment",
            "release_prediction",
            "ticket_contracts",
            "ticket_checks",
        ]
        .into_iter()
        .map(|name| (name, get(data, name).clone()))
        .collect(),
    );
    assert_eq!(get(data, "result_digest"), &Json::Str(hash_domain(domain, payload.encode().as_bytes()).to_hex()));
    let changed = invoke("simulate", "result-whitespace", &(original.encode() + "\n"), 0);
    assert_ne!(get(data, "input_digest"), get(get(&changed, "data"), "input_digest"));
    assert_eq!(get(data, "result_digest"), get(get(&changed, "data"), "result_digest"));
    let mut reordered = original.clone();
    array(field(&mut reordered, "tickets")).reverse();
    let reordered = run("result-reordered", &reordered, 0);
    assert_eq!(get(data, "result_digest"), get(get(&reordered, "data"), "result_digest"));

    let mut changed = original;
    *field(ticket(&mut changed, "alpha"), "edition") = Json::str("C94-21a");
    let changed = run("result-edition", &changed, 0);
    let changed = get(&changed, "data");
    assert_eq!(get(data, "events"), get(changed, "events"));
    assert_eq!(get(data, "ticket_checks"), get(changed, "ticket_checks"));
    assert_ne!(get(data, "result_digest"), get(changed, "result_digest"));
}

#[test]
fn ticketed_economics_values_the_same_held_and_retained_execution_with_no_invented_cash() {
    let doc = fixture("economics_ticketed_queue");
    let output = invoke("economics", "economic-queue", &doc.encode(), 0);
    let data = get(&output, "data");
    assert_eq!(get(data, "conduct_scope"), &Json::str("TimingCapacityAndSuppliedDischargeTerms"));
    assert_eq!(get(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(get(data, "exposure_count"), &Json::str("6"));
    assert_eq!(get(data, "open_exposure_count"), &Json::str("4"));
    assert_eq!(get(data, "unresolved_outcome_count"), &Json::str("0"));
    for (name, quanta) in [
        ("actual_cash", "0"),
        ("actual_cash_pv", "0"),
        ("open_liability_pv", "129000000"),
        ("accounted_pv", "129000000"),
        ("reconciliation_residual", "0"),
    ] {
        let value = get(get(get(data, "totals"), name), "quanta");
        assert_eq!(get(value, "numerator"), &Json::str(quanta));
        assert_eq!(get(value, "denominator"), &Json::str("1"));
    }
    let execution = get(data, "execution");
    balance(execution, "14", "7", "0");
    causal_checks(execution);
    let simulated = run("economic-same-physical", get(&doc, "simulation"), 0);
    for name in ["events", "loads", "volume_balance", "ticket_checks", "ticket_contracts"] {
        assert_eq!(get(execution, name), get(get(&simulated, "data"), name));
    }
    let events = items(get(execution, "events"));
    for (component, trigger) in [("service", "Held"), ("returned_material", "Retained")] {
        let outcome = items(get(data, "outcomes"))
            .iter()
            .find(|row| get(row, "pour") == &Json::str("beta") && get(row, "component") == &Json::str(component))
            .unwrap();
        assert_eq!(get(outcome, "final_trigger"), &Json::str(trigger));
        let event = &events[integer(get(outcome, "source_event"))];
        assert_eq!(get(event, "kind"), &Json::str(trigger));
    }
    assert!(items(get(data, "cash_flows")).is_empty());
    assert!(!event_present(execution, "beta", "Discharged"));
    let payload = Json::obj(
        [
            "planning",
            "execution",
            "money",
            "economic_horizon_us",
            "payment_horizon_inclusive",
            "exposure_count",
            "open_exposure_count",
            "unresolved_outcome_count",
            "outcomes",
            "postings",
            "exposures",
            "cash_flows",
            "applied_payments",
            "deferred_payments",
            "totals",
        ]
        .into_iter()
        .map(|name| (name, get(data, name).clone()))
        .collect(),
    );
    assert_eq!(
        get(data, "result_digest"),
        &Json::Str(hash_domain("fconc.dispatch.economics.report.v1", payload.encode().as_bytes(),).to_hex())
    );
}

#[test]
fn legacy_physical_and_economic_modes_keep_their_explicit_timing_only_scope() {
    for (verb, fixture_name) in [("simulate", "simulation"), ("economics", "economics")] {
        let output = invoke(verb, &format!("legacy-{verb}"), &fixture(fixture_name).encode(), 0);
        let data = get(&output, "data");
        assert_eq!(get(data, "conduct_scope"), &Json::str("TimingAndCapacityOnly"));
        let execution = if verb == "economics" { get(data, "execution") } else { data };
        assert!(execution.get("ticket_checks").is_none());
        assert!(execution.get("ticket_contracts").is_none());
        assert!(!event_present(execution, "alpha", "BatchCompleted"));
        balance(execution, "21", "0", "0");
    }
}
