//! Public execution-derived economics: loss, custody, explicit cash, strict inputs and provenance.

use fconc_core::blake3::{hash_bytes, hash_domain};
use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use std::collections::BTreeSet;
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

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("array") };
    items
}

fn array(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("array") };
    items
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string") };
    value
}

fn invoke(verb: &str, name: &str, bytes: &str, exit: i32) -> Json {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dispatch-economics-{name}.json"));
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
    invoke("economics", name, &input.encode(), exit)
}

fn discover(args: &[&str]) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty());
    Json::parse(std::str::from_utf8(&output.stdout).unwrap()).unwrap()
}

fn money(data: &Json, name: &str, dollars: i128) {
    let amount = get(get(data, "totals"), name);
    assert_eq!(get(get(amount, "quanta"), "numerator"), &Json::Str((dollars * 1_000_000).to_string()), "{name}");
    assert_eq!(get(get(amount, "quanta"), "denominator"), &Json::str("1"), "{name}");
    assert_eq!(get(get(amount, "major"), "numerator"), &Json::Str(dollars.to_string()), "{name}");
    assert_eq!(get(get(amount, "major"), "denominator"), &Json::str("1"), "{name}");
}

fn outcome<'a>(data: &'a Json, pour: &str, component: &str) -> &'a Json {
    items(get(data, "outcomes"))
        .iter()
        .find(|row| get(row, "pour") == &Json::str(pour) && get(row, "component") == &Json::str(component))
        .unwrap()
}

fn exposure<'a>(data: &'a Json, pour: &str, component: &str) -> &'a Json {
    let id = get(outcome(data, pour, component), "exposure");
    items(get(data, "exposures")).iter().find(|row| get(row, "id") == id).unwrap()
}

fn refusal(body: &Json, code: &str) {
    assert!(get(body, "refusal").encode().contains(code), "{body:?}");
}

fn exact_values(value: &Json) {
    match value {
        Json::Int(_) => panic!("numeric JSON value in an exact amount, count or clock"),
        Json::Arr(values) => values.iter().for_each(exact_values),
        Json::Obj(fields) => {
            for (name, value) in fields {
                if name != "nominal_year" {
                    exact_values(value);
                }
            }
        }
        _ => {}
    }
}

#[test]
fn actual_delays_and_dated_cash_have_the_exact_forty_dollar_accounted_result() {
    let input = fixture("economics");
    let body = run("known-answer", &input, 0);
    let data = get(&body, "data");
    assert_eq!(get(data, "schema"), &Json::str("fconc.dispatch.economics.report.v1"));
    for (name, dollars) in [
        ("recognized_pv", 90),
        ("remeasurement_pv", -33),
        ("release_pv", -15),
        ("settlement_residual_pv", -2),
        ("actual_cash", 10),
        ("actual_cash_pv", 10),
        ("open_liability_pv", 30),
        ("accounted_pv", 40),
        ("reconciliation_residual", 0),
    ] {
        money(data, name, dollars);
    }
    assert_eq!(get(data, "exposure_count"), &Json::str("6"));
    assert_eq!(get(data, "open_exposure_count"), &Json::str("2"));
    assert_eq!(get(data, "unresolved_outcome_count"), &Json::str("0"));
    let execution = get(data, "execution");
    assert_eq!(get(get(execution, "volume_balance"), "delivered_yd3"), &Json::str("21"));
    for (pour, finish) in [("alpha", "720000000"), ("beta", "1260000000"), ("gamma", "1020000000")] {
        let load = items(get(execution, "loads")).iter().find(|row| get(row, "pour") == &Json::str(pour)).unwrap();
        assert_eq!(get(get(load, "actual"), "finish_us"), &Json::str(finish));
        assert_eq!(get(exposure(data, pour, "returned_material"), "state"), &Json::str("Released"));
    }
    assert_eq!(get(exposure(data, "alpha", "service"), "state"), &Json::str("Settled"));
    assert_eq!(get(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(get(data, "conduct_scope"), &Json::str("TimingAndCapacityOnly"));
    assert_eq!(get(data, "accounting_scope"), &Json::str("SuppliedAdditiveLossContracts"));
    assert_eq!(get(data, "supplied"), &input);
    let events = items(get(execution, "events"));
    for posting in items(get(data, "postings")) {
        if let Json::Str(index) = get(posting, "source_event") {
            let physical = &events[index.parse::<usize>().unwrap()];
            for key in ["pour", "load", "at_us"] {
                assert_eq!(get(posting, key), get(physical, key), "physical provenance {key}");
            }
        }
    }
    let cash = &items(get(data, "cash_flows"))[0];
    assert_eq!(get(cash, "exposure"), get(outcome(data, "alpha", "service"), "exposure"));
    assert_eq!(get(cash, "paid_at_us"), &Json::str("1800000000"));
    exact_values(data);
}

#[test]
fn cancellation_cash_does_not_clear_retained_concrete_or_truck_custody() {
    let body = run("retained-cancellation", &fixture("economics_cancellation"), 0);
    let data = get(&body, "data");
    money(data, "actual_cash", 9);
    money(data, "settlement_residual_pv", -1);
    money(data, "open_liability_pv", 16);
    money(data, "accounted_pv", 25);
    money(data, "reconciliation_residual", 0);
    let execution = get(data, "execution");
    assert_eq!(get(get(execution, "volume_balance"), "delivered_yd3"), &Json::str("0"));
    assert_eq!(get(get(execution, "volume_balance"), "retained_yd3"), &Json::str("8"));
    let load = &items(get(execution, "loads"))[0];
    assert_eq!(get(load, "status"), &Json::str("Retained"));
    assert_eq!(get(get(load, "actual"), "ready_us"), &Json::Null);
    assert_eq!(get(get(load, "actual"), "finish_us"), &Json::Null);
    assert_eq!(get(exposure(data, "cancelled", "service"), "state"), &Json::str("Settled"));
    assert_eq!(get(exposure(data, "cancelled", "returned_material"), "state"), &Json::str("Open"));
}

#[test]
fn removing_payments_retains_all_forty_two_dollars_as_liability() {
    let mut input = fixture("economics");
    array(field(field(&mut input, "contract"), "payments")).clear();
    let body = run("no-cash-inference", &input, 0);
    let data = get(&body, "data");
    money(data, "actual_cash", 0);
    money(data, "actual_cash_pv", 0);
    money(data, "settlement_residual_pv", 0);
    money(data, "open_liability_pv", 42);
    money(data, "accounted_pv", 42);
    money(data, "reconciliation_residual", 0);
    assert!(items(get(data, "cash_flows")).is_empty());
    assert!(items(get(data, "applied_payments")).is_empty());
    assert_eq!(get(data, "open_exposure_count"), &Json::str("3"));
}

#[test]
fn partial_horizon_retains_every_requested_obligation_and_defers_future_payment() {
    let mut input = fixture("economics");
    *field(field(&mut input, "simulation"), "until_us") = Json::str("600000000");
    let body = run("partial-horizon", &input, 0);
    let data = get(&body, "data");
    assert_eq!(get(get(data, "execution"), "stop"), &Json::str("Horizon"));
    assert_eq!(get(data, "unresolved_outcome_count"), &Json::str("6"));
    assert_eq!(get(data, "exposure_count"), &Json::str("6"));
    assert_eq!(items(get(data, "deferred_payments")).len(), 1);
    assert!(items(get(data, "applied_payments")).is_empty());
    money(data, "actual_cash", 0);
    money(data, "open_liability_pv", 90);
    money(data, "reconciliation_residual", 0);
    for pour in ["alpha", "beta", "gamma"] {
        assert_eq!(get(outcome(data, pour, "service"), "finalized"), &Json::Bool(false));
    }
}

#[test]
fn event_budget_returns_a_degraded_economic_prefix_without_finalizing_future_cancellation() {
    let mut input = fixture("economics_cancellation");
    let Json::Obj(fields) = field(&mut input, "simulation") else { panic!("simulation") };
    fields.push(("max_events".into(), Json::str("2")));
    let body = run("event-budget", &input, 4);
    let data = get(&body, "data");
    assert_eq!(get(get(data, "execution"), "stop"), &Json::str("EventLimit"));
    assert_eq!(get(data, "payment_horizon_inclusive"), &Json::Bool(false));
    assert_eq!(get(data, "unresolved_outcome_count"), &Json::str("2"));
    assert_eq!(items(get(data, "deferred_payments")).len(), 1);
    assert!(data.get("degraded_reason").is_some());
    money(data, "actual_cash", 0);
    money(data, "open_liability_pv", 30);
    money(data, "reconciliation_residual", 0);
}

#[test]
fn numeric_exact_values_duplicate_members_and_unknown_fields_are_rejected() {
    let original = fixture("economics");
    let mut numeric = original.clone();
    *field(&mut array(field(field(&mut numeric, "contract"), "payments"))[0], "quanta") = Json::Int(10_000_000);
    refusal(&run("numeric-cash", &numeric, 3), "175");
    let duplicate = original.encode().replacen("\"schema\":", "\"schema\":\"duplicate\",\"schema\":", 1);
    assert_ne!(duplicate, original.encode());
    refusal(&invoke("economics", "duplicate-member", &duplicate, 3), "175");
    let mut unknown = original.clone();
    let Json::Obj(fields) = field(&mut unknown, "contract") else { panic!("contract") };
    fields.push(("authenticated".into(), Json::Bool(true)));
    run("unknown-economic-evidence", &unknown, 2);
    let mut duplicate_terms = original;
    let terms = array(field(field(&mut duplicate_terms, "contract"), "terms"));
    terms.push(terms[0].clone());
    run("duplicate-terms", &duplicate_terms, 2);
}

#[test]
fn complete_term_coverage_and_qualified_snapshot_boundaries_are_enforced() {
    let mut missing = fixture("economics");
    array(field(field(&mut missing, "contract"), "terms")).remove(1);
    refusal(&run("missing-request-terms", &missing, 3), "606");
    let mut unknown = fixture("economics");
    *field(&mut array(field(field(&mut unknown, "contract"), "terms"))[0], "pour") = Json::str("unknown");
    refusal(&run("unknown-load-terms", &unknown, 3), "606");
    let mut qualified = fixture("economics");
    *field(field(field(&mut qualified, "simulation"), "snapshot"), "schema") =
        Json::str("fconc.dispatch.driver-qualified-routes.v1");
    run("qualified-cannot-downgrade", &qualified, 2);
}

#[test]
fn invalid_discount_coverage_negative_rates_and_wrong_periods_refuse() {
    let mut missing_curve = fixture("economics");
    *field(&mut array(field(field(&mut missing_curve, "contract"), "discounts"))[1], "at_us") = Json::str("600000000");
    refusal(&run("discount-extrapolation", &missing_curve, 3), "606");
    let mut negative = fixture("economics");
    *field(&mut array(field(field(&mut negative, "contract"), "terms"))[0], "delay_quanta_per_us") = Json::str("-1");
    refusal(&run("negative-rate", &negative, 3), "606");
    let mut period = fixture("economics");
    *field(field(field(&mut period, "contract"), "period"), "start_us") = Json::str("1");
    refusal(&run("wrong-economic-period", &period, 3), "606");
}

#[test]
fn duplicate_cash_uses_the_registered_safety_exit_and_premature_cash_remains_a_domain_refusal() {
    let mut duplicate = fixture("economics");
    let payments = array(field(field(&mut duplicate, "contract"), "payments"));
    payments.push(payments[0].clone());
    refusal(&run("duplicate-cash", &duplicate, 8), "633");
    let mut early = fixture("economics");
    *field(&mut array(field(field(&mut early, "contract"), "payments"))[0], "at_us") = Json::str("600000000");
    refusal(&run("premature-cash", &early, 3), "606");
}

#[test]
fn result_digest_binds_semantic_results_while_source_digest_preserves_original_bytes() {
    let input = fixture("economics");
    let bytes = input.encode();
    let a = invoke("economics", "compact-source", &bytes, 0);
    let b = invoke("economics", "spaced-source", &format!(" \n{bytes}\n"), 0);
    let x = get(&a, "data");
    let y = get(&b, "data");
    assert_ne!(get(x, "input_digest"), get(y, "input_digest"));
    assert_eq!(get(x, "input_digest"), &Json::Str(hash_bytes(bytes.as_bytes()).to_hex()));
    assert_eq!(get(x, "result_digest"), get(y, "result_digest"));
    assert_ne!(get(&a, "anchor"), get(&b, "anchor"));
    let Json::Obj(fields) = x else { panic!("result") };
    let included = [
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
    ];
    let core = Json::obj(
        fields
            .iter()
            .filter(|(name, _)| included.contains(&name.as_str()))
            .map(|(name, value)| (name.as_str(), value.clone()))
            .collect(),
    );
    assert_eq!(
        get(x, "result_digest"),
        &Json::Str(hash_domain("fconc.dispatch.economics.report.v1", core.encode().as_bytes(),).to_hex())
    );
    let mut changed = input;
    *field(&mut array(field(field(&mut changed, "contract"), "payments"))[0], "quanta") = Json::str("11000000");
    let changed = run("different-actual-cash", &changed, 0);
    assert_ne!(get(x, "result_digest"), get(get(&changed, "data"), "result_digest"));
}

#[test]
fn waitlisting_every_order_preserves_all_requested_service_losses() {
    let mut input = fixture("economics");
    array(field(field(&mut input, "contract"), "payments")).clear();
    let snapshot = field(field(&mut input, "simulation"), "snapshot");
    array(field(snapshot, "commitments")).push(Json::obj(vec![
        ("resource", Json::str("plant")),
        ("start_us", Json::str("0")),
        ("end_us", Json::str("7200000000")),
        ("slots", Json::str("1")),
    ]));
    let body = run("decline-all", &input, 0);
    let data = get(&body, "data");
    assert_eq!(get(get(get(data, "execution"), "volume_balance"), "selected_yd3"), &Json::str("0"));
    assert_eq!(get(get(get(data, "execution"), "volume_balance"), "requested_yd3"), &Json::str("21"));
    assert_eq!(get(data, "exposure_count"), &Json::str("3"));
    money(data, "actual_cash", 0);
    money(data, "open_liability_pv", 300);
    money(data, "accounted_pv", 300);
    money(data, "reconciliation_residual", 0);
    for pour in ["alpha", "beta", "gamma"] {
        assert_eq!(get(outcome(data, pour, "service"), "final_trigger"), &Json::str("Unselected"));
    }
}

#[test]
fn machine_discovery_matches_the_emitted_contract_and_lists_one_economics_verb() {
    let body = run("schema-result", &fixture("economics"), 0);
    let Json::Obj(fields) = get(&body, "data") else { panic!("result") };
    let emitted: BTreeSet<_> = fields.iter().map(|(name, _)| name.clone()).collect();
    let schema = discover(&["robot-docs", "schema", "FMT-DISPATCH-ECONOMICS-OUT-1"]);
    let data = get(&schema, "data");
    let documented: BTreeSet<_> = items(get(data, "fields")).iter().map(|value| text(value).to_owned()).collect();
    assert_eq!(emitted, documented);
    assert_eq!(get(data, "commands"), &Json::Arr(vec![Json::str("dispatch economics")]));
    let input = discover(&["robot-docs", "schema", "FMT-DISPATCH-ECONOMICS-IN-1"]);
    assert_eq!(
        get(get(&input, "data"), "fields"),
        &Json::Arr(["schema", "simulation", "contract"].map(Json::str).to_vec())
    );
    assert_eq!(
        get(get(&input, "data"), "simulation_variants"),
        &Json::Arr(
            [
                "fconc.dispatch.simulate.routes.v1",
                "fconc.dispatch.simulate.ticketed.v1",
                "fconc.dispatch.simulate.load-qualified.v1",
                "fconc.dispatch.simulate.driver-qualified.v1",
            ]
            .map(Json::str)
            .to_vec()
        )
    );
    let caps = discover(&["capabilities"]);
    assert_eq!(
        items(get(get(&caps, "data"), "verbs"))
            .iter()
            .filter(|verb| get(verb, "name") == &Json::str("dispatch economics"))
            .count(),
        1
    );
    let help = discover(&["robot-docs", "dispatch", "economics"]);
    assert!(get(get(&help, "data"), "notes").get("dispatch_economics_inputs").is_some());
}

#[test]
fn economic_replay_preserves_standalone_physical_simulation_output() {
    let input = fixture("economics");
    let economic = run("coupled-physical", &input, 0);
    let physical = invoke("simulate", "standalone-physical", &get(&input, "simulation").encode(), 0);
    let e = get(&economic, "data");
    let p = get(&physical, "data");
    assert_eq!(get(e, "planning"), get(p, "planning"));
    let Json::Obj(fields) = get(e, "execution") else { panic!("execution") };
    for (name, value) in fields {
        assert_eq!(value, get(p, name), "physical field {name} changed through economic integration");
    }
}

mod qualified_cash {
    use super::*;
    use fconc_core::units::Rational;

    pub(super) fn total(data: &Json, name: &str, numerator: i128, denominator: i128) {
        let amount = get(get(get(data, "totals"), name), "major");
        let actual = Rational::new(
            text(get(amount, "numerator")).parse().unwrap(),
            text(get(amount, "denominator")).parse().unwrap(),
        )
        .unwrap();
        assert_eq!(actual, Rational::new(numerator, denominator).unwrap(), "{name}");
    }

    fn partials(input: &mut Json) -> &mut Vec<Json> {
        array(field(field(input, "contract"), "partial_payments"))
    }

    fn physical(input: &mut Json) -> &mut Json {
        field(field(field(input, "simulation"), "simulation"), "simulation")
    }

    #[test]
    fn measured_release_refusal_and_installments_have_independent_exact_cash_and_custody() {
        let input = fixture("economics_load_installments");
        let envelope = run("load-installments", &input, 0);
        let data = get(&envelope, "data");
        assert_eq!(
            get(data, "conduct_scope"),
            &Json::str("TimingCapacitySuppliedDischargeTermsAndActualReleaseLoadLimits")
        );
        let execution = get(data, "execution");
        let check = &items(get(execution, "load_checks"))[0];
        assert_eq!(get(check, "admitted"), &Json::Bool(false));
        assert!(text(get(check, "refusal")).contains("104"));
        assert_eq!(get(check, "at_us"), &Json::str("420000000"));
        let event_index: usize = text(get(check, "source_event")).parse().unwrap();
        assert_eq!(get(&items(get(execution, "events"))[event_index], "kind"), &Json::str("Held"));
        assert_eq!(get(get(execution, "volume_balance"), "retained_yd3"), &Json::str("8"));
        assert_eq!(get(get(execution, "volume_balance"), "delivered_yd3"), &Json::str("0"));
        assert_eq!(get(data, "exposure_count"), &Json::str("2"));
        assert_eq!(get(data, "unresolved_outcome_count"), &Json::str("0"));
        assert_eq!(get(exposure(data, "delivery", "service"), "state"), &Json::str("Settled"));
        assert_eq!(get(exposure(data, "delivery", "returned_material"), "state"), &Json::str("Open"));
        assert_eq!(items(get(data, "applied_payments")).len(), 1);
        assert_eq!(items(get(data, "applied_partial_payments")).len(), 2);
        assert!(items(get(data, "deferred_partial_payments")).is_empty());
        assert_eq!(items(get(data, "cash_flows")).len(), 3);
        assert_eq!(
            items(get(data, "postings")).iter().filter(|row| get(row, "kind") == &Json::str("partial_settle")).count(),
            2
        );
        // 30*.90 + 5*.88 + 90*.80 = 103.40 cash PV; unpaid material is 10*.88 = 8.80.
        total(data, "actual_cash", 125, 1);
        total(data, "actual_cash_pv", 517, 5);
        total(data, "open_liability_pv", 44, 5);
        total(data, "accounted_pv", 561, 5);
        total(data, "recognized_pv", 14, 1);
        total(data, "remeasurement_pv", 2343, 25);
        total(data, "settlement_residual_pv", 112, 25);
        total(data, "reconciliation_residual", 0, 1);
        exact_values(data);
        let standalone = invoke("simulate", "load-installments-physical", &get(&input, "simulation").encode(), 0);
        let Json::Obj(fields) = execution else { panic!("execution") };
        for (name, value) in fields {
            assert_eq!(value, get(get(&standalone, "data"), name), "economic inputs changed physical {name}");
        }
    }

    #[test]
    fn unpaid_marks_and_future_installments_follow_the_safe_cash_prefix() {
        let mut input = fixture("economics_load_installments");
        *field(physical(&mut input), "until_us") = Json::str("600000000");
        let envelope = run("installment-prefix", &input, 0);
        let data = get(&envelope, "data");
        assert_eq!(get(exposure(data, "delivery", "service"), "state"), &Json::str("Open"));
        assert_eq!(
            get(get(get(exposure(data, "delivery", "service"), "value"), "major"), "numerator"),
            &Json::str("80")
        );
        assert_eq!(items(get(data, "applied_partial_payments")).len(), 1);
        assert_eq!(items(get(data, "deferred_partial_payments")).len(), 1);
        assert_eq!(items(get(data, "deferred_payments")).len(), 1);
        total(data, "actual_cash", 30, 1);
        total(data, "actual_cash_pv", 27, 1);
        total(data, "open_liability_pv", 2168, 25);
        let mut future = input.clone();
        *field(&mut array(field(field(&mut future, "contract"), "payments"))[0], "quanta") = Json::str("900000000");
        *field(&mut partials(&mut future)[1], "remaining_quanta") = Json::str("100000000");
        let changed = run("changed-future-installments", &future, 0);
        assert_eq!(get(data, "postings"), get(get(&changed, "data"), "postings"));
        assert_eq!(get(data, "cash_flows"), get(get(&changed, "data"), "cash_flows"));
        *field(&mut partials(&mut input)[0], "remaining_quanta") = Json::str("0");
        let zero = run("zero-installment-mark", &input, 0);
        let zero_data = get(&zero, "data");
        assert_eq!(get(exposure(zero_data, "delivery", "service"), "state"), &Json::str("Open"));
        assert_eq!(
            get(get(get(exposure(zero_data, "delivery", "service"), "value"), "major"), "numerator"),
            &Json::str("0")
        );
        total(zero_data, "actual_cash", 30, 1);
        total(zero_data, "open_liability_pv", 368, 25);
    }

    #[test]
    fn incomplete_load_refusal_tick_defers_its_cash_and_remaining_mark() {
        let mut input = fixture("economics_load_installments");
        let complete = run("load-cutoff-complete", &input, 0);
        let data = get(&complete, "data");
        let check = &items(get(get(data, "execution"), "load_checks"))[0];
        let event_index: usize = text(get(check, "source_event")).parse().unwrap();
        let at = get(check, "at_us").clone();
        let Json::Obj(fields) = physical(&mut input) else { panic!("physical") };
        fields.push(("max_events".into(), Json::Str((event_index + 1).to_string())));
        *field(&mut partials(&mut input)[0], "at_us") = at;
        let prefix = run("load-cutoff-partial", &input, 4);
        let data = get(&prefix, "data");
        assert_eq!(get(data, "payment_horizon_inclusive"), &Json::Bool(false));
        assert!(items(get(data, "applied_partial_payments")).is_empty());
        assert_eq!(items(get(data, "deferred_partial_payments")).len(), 2);
        assert!(!items(get(data, "postings")).iter().any(|row| get(row, "kind") == &Json::str("partial_settle")));
        assert_eq!(get(outcome(data, "delivery", "returned_material"), "finalized"), &Json::Bool(false));
        total(data, "actual_cash", 0, 1);
        total(data, "open_liability_pv", 97, 1);
        let check = &items(get(get(data, "execution"), "load_checks"))[0];
        assert_eq!(get(check, "source_event"), &Json::Str(event_index.to_string()));
    }

    #[test]
    fn duplicate_and_ambiguous_installments_cannot_create_cash_or_resurrect_closed_liabilities() {
        for variant in 0..7 {
            let mut input = fixture("economics_load_installments");
            let (exit, code) = match variant {
                0 => {
                    let id = get(&items(get(get(&input, "contract"), "payments"))[0], "id").clone();
                    *field(&mut partials(&mut input)[0], "id") = id;
                    (8, "633")
                }
                1 => {
                    *field(&mut partials(&mut input)[0], "remaining_quanta") = Json::str("-1");
                    (3, "606")
                }
                2 => {
                    *field(&mut partials(&mut input)[0], "remaining_quanta") = Json::Int(80);
                    (3, "175")
                }
                3 => {
                    *field(&mut partials(&mut input)[0], "at_us") = Json::str("360000000");
                    (3, "606")
                }
                4 => {
                    *field(&mut partials(&mut input)[0], "at_us") = Json::str("1260000000");
                    (8, "633")
                }
                5 => {
                    let mut second = partials(&mut input)[0].clone();
                    *field(&mut second, "id") = Json::Str("f".repeat(64));
                    partials(&mut input).push(second);
                    (3, "606")
                }
                6 => {
                    *field(&mut partials(&mut input)[0], "quanta") = Json::str("-1");
                    (3, "606")
                }
                _ => unreachable!(),
            };
            refusal(&run(&format!("invalid-installment-{variant}"), &input, exit), code);
        }
        let mut input = fixture("economics_load_installments");
        let Json::Obj(fields) = &mut partials(&mut input)[0] else { panic!("partial") };
        fields.retain(|(name, _)| name != "remaining_quanta");
        run("missing-installment-remainder", &input, 2);
        let mut input = fixture("economics_load_installments");
        let Json::Obj(fields) = &mut partials(&mut input)[0] else { panic!("partial") };
        fields.push(("invented_refund".into(), Json::str("1")));
        run("unknown-installment-field", &input, 2);
    }

    #[test]
    fn load_evidence_and_deferred_installments_are_bound_without_hashing_object_order() {
        let input = fixture("economics_load_installments");
        let a = run("canonical-load-economics", &input, 0);
        let mut reordered = input.clone();
        let evidence = &mut array(field(field(&mut reordered, "simulation"), "load_evidence"))[0];
        let Json::Obj(fields) = field(evidence, "audit") else { panic!("audit") };
        fields.reverse();
        partials(&mut reordered).reverse();
        let b = run("reordered-load-economics", &reordered, 0);
        assert_ne!(get(get(&a, "data"), "input_digest"), get(get(&b, "data"), "input_digest"));
        assert_eq!(get(get(&a, "data"), "result_digest"), get(get(&b, "data"), "result_digest"));
        let mut changed = input;
        let evidence = &mut array(field(field(&mut changed, "simulation"), "load_evidence"))[0];
        *field(evidence, "valid_until_us") = Json::str("600000001");
        let c = run("changed-load-evidence", &changed, 0);
        assert_eq!(get(get(&a, "data"), "postings"), get(get(&c, "data"), "postings"));
        assert_ne!(get(get(&a, "data"), "result_digest"), get(get(&c, "data"), "result_digest"));
    }

    #[test]
    fn an_empty_installment_schedule_preserves_the_existing_full_payment_result() {
        let mut input = fixture("economics");
        let old = run("legacy-full-payment", &input, 0);
        let Json::Obj(fields) = field(&mut input, "contract") else { panic!("contract") };
        fields.push(("partial_payments".into(), Json::Arr(Vec::new())));
        let explicit = run("explicit-no-installments", &input, 0);
        assert_eq!(get(get(&old, "data"), "result_digest"), get(get(&explicit, "data"), "result_digest"));
        assert!(get(&explicit, "data").get("applied_partial_payments").is_none());
        assert!(
            items(get(get(&explicit, "data"), "postings")).iter().any(|row| get(row, "kind") == &Json::str("settle"))
        );
    }
}

mod driver_cash {
    use super::qualified_cash::total;
    use super::*;

    fn physical(input: &mut Json) -> &mut Json {
        field(field(field(field(input, "simulation"), "simulation"), "simulation"), "simulation")
    }

    fn window_left(input: &mut Json, minutes: i64) {
        let driver = &mut array(field(field(input, "simulation"), "driver_clocks"))[0];
        let segments = array(field(field(driver, "history"), "segments"));
        let start = Json::Str((-14 * 3_600_000_000i64 + minutes * 60_000_000).to_string());
        *field(&mut segments[0], "end_us") = start.clone();
        *field(&mut segments[1], "start_us") = start;
    }

    #[test]
    fn discharged_service_installments_preserve_stranded_driver_custody_and_exact_cash_dates() {
        let input = fixture("economics_driver_installments");
        let envelope = run("driver-installments", &input, 0);
        let data = get(&envelope, "data");
        assert_eq!(
            get(data, "conduct_scope"),
            &Json::str("TimingCapacitySuppliedDischargeTermsLoadLimitsAndActualDriverHours")
        );
        assert_eq!(get(data, "exposure_count"), &Json::str("2"));
        assert_eq!(get(data, "open_exposure_count"), &Json::str("0"));
        assert_eq!(get(data, "unresolved_outcome_count"), &Json::str("0"));
        assert_eq!(get(exposure(data, "delivery", "service"), "state"), &Json::str("Settled"));
        assert_eq!(get(exposure(data, "delivery", "returned_material"), "state"), &Json::str("Released"));
        assert_eq!(get(outcome(data, "delivery", "service"), "final_trigger"), &Json::str("Discharged"));
        assert_eq!(get(outcome(data, "delivery", "returned_material"), "final_trigger"), &Json::str("Discharged"));
        total(data, "recognized_pv", 14, 1);
        total(data, "remeasurement_pv", 161, 10);
        total(data, "release_pv", -4, 1);
        total(data, "settlement_residual_pv", 4, 1);
        total(data, "actual_cash", 37, 1);
        total(data, "actual_cash_pv", 301, 10);
        total(data, "open_liability_pv", 0, 1);
        total(data, "accounted_pv", 301, 10);
        total(data, "reconciliation_residual", 0, 1);
        assert_eq!(items(get(data, "applied_partial_payments")).len(), 1);
        assert_eq!(items(get(data, "applied_payments")).len(), 1);
        assert_eq!(get(data, "economic_horizon_us"), &Json::str("3600000000"));
        let execution = get(data, "execution");
        assert_eq!(get(execution, "stopped_at_us"), &Json::str("840000000"));
        assert_eq!(get(get(execution, "volume_balance"), "delivered_yd3"), &Json::str("8"));
        assert_eq!(get(get(execution, "volume_balance"), "retained_yd3"), &Json::str("0"));
        let load = &items(get(execution, "loads"))[0];
        assert_eq!(get(load, "status"), &Json::str("DriverHeld"));
        assert_eq!(get(get(load, "actual"), "finish_us"), &Json::str("780000000"));
        assert_eq!(get(get(load, "actual"), "back_at_plant_us"), &Json::Null);
        assert_eq!(get(get(load, "actual"), "ready_us"), &Json::Null);
        let checks = items(get(execution, "driver_checks"));
        assert_eq!(checks.len(), 3);
        assert_eq!(get(&checks[2], "stage"), &Json::str("Return"));
        assert_eq!(get(&checks[2], "refusal"), &Json::str("FCONC-REF-105"));
        let state = &items(get(execution, "driver_states"))[0];
        assert_eq!(get(get(state, "occupied_by"), "pour"), &Json::str("delivery"));
        assert_eq!(get(get(state, "observed_clock"), "as_of_us"), get(execution, "stopped_at_us"));
        assert_eq!(get(get(get(state, "observed_clock"), "coverage"), "end_us"), get(execution, "stopped_at_us"));
        let held_index = get(&checks[2], "source_event");
        assert!(!items(get(data, "postings")).iter().any(|posting| get(posting, "source_event") == held_index));
        exact_values(data);

        let standalone = invoke("simulate", "driver-installments-physical", &get(&input, "simulation").encode(), 0);
        let Json::Obj(fields) = execution else { panic!("execution") };
        for (name, value) in fields {
            assert_eq!(value, get(get(&standalone, "data"), name), "driver economic inputs changed physical {name}");
        }
    }

    #[test]
    fn incomplete_return_decision_defers_same_tick_cash_and_does_not_publish_a_driver_check() {
        let mut input = fixture("economics_driver_installments");
        let complete = run("driver-cutoff-complete", &input, 0);
        let execution = get(get(&complete, "data"), "execution");
        let check = &items(get(execution, "driver_checks"))[2];
        let event_index: usize = text(get(check, "source_event")).parse().unwrap();
        let at = get(check, "at_us").clone();
        let Json::Obj(fields) = physical(&mut input) else { panic!("physical") };
        fields.push(("max_events".into(), Json::Str(event_index.to_string())));
        *field(&mut array(field(field(&mut input, "contract"), "partial_payments"))[0], "at_us") = at;
        let prefix = run("driver-cutoff-prefix", &input, 4);
        let data = get(&prefix, "data");
        let execution = get(data, "execution");
        assert_eq!(items(get(execution, "driver_checks")).len(), 2);
        assert_eq!(get(&items(get(execution, "loads"))[0], "status"), &Json::str("AwaitingReturn"));
        assert_eq!(get(data, "payment_horizon_inclusive"), &Json::Bool(false));
        assert!(items(get(data, "applied_partial_payments")).is_empty());
        assert_eq!(items(get(data, "deferred_partial_payments")).len(), 1);
        assert_eq!(items(get(data, "deferred_payments")).len(), 1);
        total(data, "actual_cash", 0, 1);
        total(data, "open_liability_pv", 261, 10);
        assert_eq!(get(exposure(data, "delivery", "returned_material"), "state"), &Json::str("Released"));
        assert!(
            !items(get(data, "postings")).iter().any(|posting| get(posting, "kind") == &Json::str("partial_settle"))
        );
    }

    #[test]
    fn loaded_driver_hold_keeps_material_unresolved_and_refuses_full_or_partial_material_cash() {
        let mut input = fixture("economics_driver_installments");
        window_left(&mut input, 10);
        array(field(physical(&mut input), "cancellations"))
            .push(Json::obj(vec![("pour", Json::str("delivery")), ("at_us", Json::str("540000000"))]));
        let output = run("driver-loaded-stranded", &input, 0);
        let data = get(&output, "data");
        assert_eq!(get(data, "unresolved_outcome_count"), &Json::str("1"));
        assert_eq!(get(exposure(data, "delivery", "returned_material"), "state"), &Json::str("Open"));
        assert_eq!(get(outcome(data, "delivery", "returned_material"), "finalized"), &Json::Bool(false));
        assert_eq!(get(outcome(data, "delivery", "service"), "final_trigger"), &Json::str("Cancelled"));
        total(data, "open_liability_pv", 4, 1);
        let execution = get(data, "execution");
        assert_eq!(get(get(execution, "volume_balance"), "retained_yd3"), &Json::str("8"));
        assert_eq!(get(&items(get(execution, "loads"))[0], "status"), &Json::str("DriverHeld"));
        assert!(!items(get(execution, "events")).iter().any(|event| get(event, "kind") == &Json::str("Retained")));
        for schedule in ["payments", "partial_payments"] {
            let mut attacked = input.clone();
            let rows = array(field(field(&mut attacked, "contract"), schedule));
            let mut payment = rows[0].clone();
            *field(&mut payment, "id") = Json::Str(hash_bytes(schedule.as_bytes()).to_hex());
            *field(&mut payment, "component") = Json::str("returned_material");
            rows.push(payment);
            refusal(&run(&format!("driver-unresolved-{schedule}"), &attacked, 3), "606");
        }
    }

    #[test]
    fn driver_evidence_is_hashed_and_invalid_or_missing_assignments_cannot_be_priced_into_admission() {
        let input = fixture("economics_driver_installments");
        let original = run("driver-evidence-original", &input, 0);
        let mut changed = input.clone();
        let driver = &mut array(field(field(&mut changed, "simulation"), "driver_clocks"))[0];
        *field(driver, "evidence") = Json::str("another-explicit-staffing-source");
        let different = run("driver-evidence-changed", &changed, 0);
        let a = get(&original, "data");
        let b = get(&different, "data");
        assert_ne!(get(a, "result_digest"), get(b, "result_digest"));
        assert_eq!(get(get(a, "execution"), "events"), get(get(b, "execution"), "events"));
        assert_eq!(get(a, "postings"), get(b, "postings"));
        array(field(field(&mut changed, "simulation"), "driver_assignments")).clear();
        let withheld = run("driver-unassigned", &changed, 0);
        let data = get(&withheld, "data");
        assert_eq!(get(data, "exposure_count"), &Json::str("1"));
        assert_eq!(get(get(get(data, "execution"), "volume_balance"), "unbatched_yd3"), &Json::str("8"));
        assert_eq!(items(get(get(data, "execution"), "driver_checks")).len(), 1);
        assert_eq!(get(&items(get(get(data, "execution"), "driver_checks"))[0], "admitted"), &Json::Bool(false));
        let assignment = array(field(field(&mut changed, "simulation"), "driver_assignments"));
        let mut original_assignment = items(get(get(&input, "simulation"), "driver_assignments"))[0].clone();
        *field(&mut original_assignment, "driver") = Json::str("unregistered-driver");
        assignment.push(original_assignment);
        refusal(&run("driver-unknown-identity", &changed, 3), "606");
    }
}
