//! Actual execution, custody, budgets and byte provenance through the public Sim command.

use fconc_core::blake3::{hash_bytes, hash_domain};
use fconc_core::gaterec::json::Json;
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

fn integer(value: &Json) -> i128 {
    let Json::Str(value) = value else { panic!("exact integer string") };
    value.parse().unwrap()
}

fn invoke(name: &str, bytes: &str, exit: i32) -> Json {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dispatch-simulation-{name}.json"));
    std::fs::write(&path, bytes).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["dispatch", "simulate", "--input"]).arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(exit), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    Json::parse(std::str::from_utf8(&output.stdout).unwrap()).unwrap()
}

fn run(name: &str, input: &Json, exit: i32) -> Json {
    invoke(name, &input.encode(), exit)
}

fn discover(args: &[&str]) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty());
    Json::parse(std::str::from_utf8(&output.stdout).unwrap()).unwrap()
}

fn load<'a>(data: &'a Json, pour: &str, load: &str) -> &'a Json {
    items(get(data, "loads"))
        .iter()
        .find(|row| get(row, "pour") == &Json::str(pour) && get(row, "load") == &Json::str(load))
        .unwrap()
}

fn balance(data: &Json, expected: [&str; 5]) {
    let value = get(data, "volume_balance");
    for (key, expected) in
        ["requested_yd3", "selected_yd3", "delivered_yd3", "retained_yd3", "unbatched_yd3"].into_iter().zip(expected)
    {
        assert_eq!(get(value, key), &Json::str(expected), "{key}");
    }
    assert_eq!(
        integer(get(value, "requested_yd3")),
        integer(get(value, "delivered_yd3"))
            + integer(get(value, "retained_yd3"))
            + integer(get(value, "unbatched_yd3"))
    );
}

fn exact_values(value: &Json) {
    match value {
        Json::Int(_) => panic!("numeric JSON value in exact simulation data"),
        Json::Arr(values) => values.iter().for_each(exact_values),
        Json::Obj(fields) => fields.iter().for_each(|(_, value)| exact_values(value)),
        _ => {}
    }
}

#[test]
fn delays_outages_and_ranked_queues_change_actual_phases_without_rewriting_the_plan() {
    let out = run("actual-queues", &fixture("simulation"), 0);
    let data = get(&out, "data");
    assert_eq!(get(data, "schema"), &Json::str("fconc.dispatch.simulate.routes.report.v1"));
    balance(data, ["21", "21", "21", "0", "0"]);
    assert_eq!(get(data, "stop"), &Json::str("Complete"));
    assert_eq!(get(data, "stopped_at_us"), &Json::str("26"));
    assert_eq!(get(data, "budget_limited"), &Json::Bool(false));
    for (pour, clocks) in [
        ("alpha", ["0", "2", "8", "8", "12", "13", "16", "17"]),
        ("beta", ["7", "9", "11", "17", "21", "22", "25", "26"]),
        ("gamma", ["5", "7", "9", "13", "17", "18", "21", "22"]),
    ] {
        let row = load(data, pour, "load");
        assert_eq!(get(row, "status"), &Json::str("Delivered"));
        for (key, time) in [
            "batch_us",
            "depart_us",
            "arrive_site_us",
            "discharge_us",
            "finish_us",
            "washout_done_us",
            "back_at_plant_us",
            "ready_us",
        ]
        .into_iter()
        .zip(clocks)
        {
            assert_eq!(get(get(row, "actual"), key), &Json::str(time), "{pour}.{key}");
        }
    }
    assert_eq!(get(get(load(data, "alpha", "load"), "planned"), "finish_us"), &Json::str("8"));
    assert_eq!(get(get(load(data, "beta", "load"), "planned"), "batch_us"), &Json::str("2"));
    assert_eq!(get(data, "conduct_scope"), &Json::str("TimingAndCapacityOnly"));
    assert_eq!(get(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(get(get(&out, "effect_state"), "state"), &Json::str("none"));
    assert_eq!(get(get(&out, "epistemic"), "decision_grade"), &Json::Bool(false));
    let Json::Obj(flags) = get(get(&out, "epistemic"), "no_claim") else { panic!("claim flags") };
    assert_eq!(flags.len(), 8);
    assert!(flags.iter().all(|(_, value)| value == &Json::Bool(false)));
    exact_values(data);
}

#[test]
fn same_tick_completion_and_outage_end_precede_new_acquisitions() {
    let out = run("precedence", &fixture("simulation"), 0);
    let events = items(get(get(&out, "data"), "events"));
    let position = |kind: &str, at: &str, pour: Option<&str>| {
        events
            .iter()
            .position(|event| {
                get(event, "kind") == &Json::str(kind)
                    && get(event, "at_us") == &Json::str(at)
                    && pour.is_none_or(|pour| get(event, "pour") == &Json::str(pour))
            })
            .unwrap()
    };
    assert!(position("Departed", "2", Some("alpha")) < position("OutageStarted", "2", None));
    assert!(position("OutageEnded", "5", None) < position("BatchStarted", "5", Some("gamma")));
    assert!(position("Discharged", "17", Some("gamma")) < position("DischargeStarted", "17", Some("beta")));
    for (index, event) in events.iter().enumerate() {
        assert_eq!(get(event, "sequence"), &Json::Str(index.to_string()));
    }
}

#[test]
fn cancelled_outbound_concrete_returns_without_freeing_its_truck_or_becoming_delivered() {
    let out = run("cancel-custody", &fixture("simulation_cancellation"), 0);
    let data = get(&out, "data");
    balance(data, ["15", "15", "0", "8", "7"]);
    let cancelled = load(data, "cancelled", "load");
    assert_eq!(get(cancelled, "status"), &Json::str("Retained"));
    assert_eq!(get(cancelled, "hold_reason"), &Json::str("Cancelled"));
    let actual = get(cancelled, "actual");
    for (field, value) in [("depart_us", "2"), ("arrive_site_us", "4"), ("back_at_plant_us", "7")] {
        assert_eq!(get(actual, field), &Json::str(value));
    }
    for field in ["discharge_us", "finish_us", "washout_done_us", "ready_us"] {
        assert_eq!(get(actual, field), &Json::Null);
    }
    assert!(
        items(get(data, "events"))
            .iter()
            .any(|event| { get(event, "kind") == &Json::str("Retained") && get(event, "at_us") == &Json::str("8") })
    );
    assert_eq!(get(get(cancelled, "planned"), "return_us"), &Json::str("13"));
    let next = load(data, "next-job", "load");
    assert_eq!(get(get(next, "actual"), "batch_us"), &Json::Null);
    assert!(items(get(data, "events")).iter().all(|event| get(event, "kind") != &Json::str("Discharged")));
}

#[test]
fn cancellation_at_an_offered_start_prevents_batching_before_resources_are_acquired() {
    let mut doc = fixture("simulation_cancellation");
    *field(&mut array(field(&mut doc, "cancellations"))[0], "at_us") = Json::str("0");
    let out = run("cancel-before-acquire", &doc, 0);
    let data = get(&out, "data");
    balance(data, ["15", "15", "7", "0", "8"]);
    let cancelled = load(data, "cancelled", "load");
    assert_eq!(get(cancelled, "status"), &Json::str("Cancelled"));
    assert_eq!(get(get(cancelled, "actual"), "batch_us"), &Json::Null);
    assert_eq!(get(get(load(data, "next-job", "load"), "actual"), "batch_us"), &Json::str("13"));
    assert!(!items(get(data, "events")).iter().any(|event| {
        get(event, "pour") == &Json::str("cancelled") && get(event, "kind") == &Json::str("BatchStarted")
    }));
}

#[test]
fn a_horizon_preserves_inflight_volume_and_never_turns_planned_finish_into_delivery() {
    let mut doc = fixture("simulation");
    *field(&mut doc, "until_us") = Json::str("10");
    let out = run("horizon", &doc, 0);
    let data = get(&out, "data");
    balance(data, ["21", "21", "0", "21", "0"]);
    assert_eq!(get(data, "stop"), &Json::str("Horizon"));
    assert_eq!(get(data, "stopped_at_us"), &Json::str("10"));
    let alpha = load(data, "alpha", "load");
    assert_eq!(get(alpha, "status"), &Json::str("Discharging"));
    assert_eq!(get(get(alpha, "planned"), "finish_us"), &Json::str("8"));
    assert_eq!(get(get(alpha, "actual"), "finish_us"), &Json::Null);
}

#[test]
fn a_known_window_failure_prevents_material_creation() {
    let mut doc = fixture("simulation");
    let snapshot = field(&mut doc, "snapshot");
    *field(&mut array(field(snapshot, "pours"))[0], "closes_us") = Json::str("10");
    let out = run("window-closed", &doc, 0);
    let data = get(&out, "data");
    balance(data, ["21", "21", "13", "0", "8"]);
    let alpha = load(data, "alpha", "load");
    assert_eq!(get(alpha, "status"), &Json::str("Held"));
    assert_eq!(get(alpha, "hold_reason"), &Json::str("WindowClosed"));
    assert_eq!(get(get(alpha, "actual"), "batch_us"), &Json::Null);
    assert_eq!(get(get(alpha, "actual"), "discharge_us"), &Json::Null);
}

#[test]
fn an_actual_pump_queue_can_expire_a_batched_load_without_delivering_it() {
    let mut doc = fixture("simulation");
    let snapshot = field(&mut doc, "snapshot");
    *field(&mut array(field(snapshot, "pours"))[1], "closes_us") = Json::str("18");
    let out = run("queued-window-closed", &doc, 0);
    let data = get(&out, "data");
    balance(data, ["21", "21", "14", "7", "0"]);
    let beta = load(data, "beta", "load");
    assert_eq!(get(beta, "status"), &Json::str("Retained"));
    assert_eq!(get(beta, "hold_reason"), &Json::str("WindowClosed"));
    assert_eq!(get(get(beta, "actual"), "batch_us"), &Json::str("7"));
    assert_eq!(get(get(beta, "actual"), "discharge_us"), &Json::Null);
    assert_eq!(get(get(beta, "actual"), "ready_us"), &Json::Null);
}

#[test]
fn budgets_return_degraded_partial_state_with_no_invented_completion() {
    for (field_name, stop) in [("max_events", "EventLimit"), ("max_work", "WorkLimit")] {
        let mut doc = fixture("simulation");
        let Json::Obj(fields) = &mut doc else { panic!("object") };
        fields.push((field_name.to_owned(), Json::str("1")));
        let out = run(field_name, &doc, 4);
        let data = get(&out, "data");
        assert_eq!(get(data, "stop"), &Json::str(stop));
        assert_eq!(get(data, "budget_limited"), &Json::Bool(true));
        assert_eq!(get(get(data, "volume_balance"), "delivered_yd3"), &Json::str("0"));
        let volume = get(data, "volume_balance");
        assert_eq!(integer(get(volume, "retained_yd3")) + integer(get(volume, "unbatched_yd3")), 21);
        assert!(!items(get(data, "events")).iter().any(|event| get(event, "kind") == &Json::str("Discharged")));
        if field_name == "max_events" {
            assert!(items(get(data, "events")).len() <= 1);
        }
    }
}

#[test]
fn exact_source_binding_is_distinct_from_the_reproducible_actual_result_digest() {
    let raw = fixture("simulation").encode();
    let first = invoke("digest", &raw, 0);
    assert_eq!(first, invoke("digest", &raw, 0));
    let changed = invoke("digest", &(raw + "\n"), 0);
    let data = get(&first, "data");
    assert_ne!(get(data, "input_digest"), get(get(&changed, "data"), "input_digest"));
    assert_ne!(get(get(&first, "anchor"), "data_hash"), get(get(&changed, "anchor"), "data_hash"));
    assert_eq!(get(data, "result_digest"), get(get(&changed, "data"), "result_digest"));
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
        ]
        .into_iter()
        .map(|key| (key, get(data, key).clone()))
        .collect(),
    );
    assert_eq!(
        get(data, "result_digest"),
        &Json::Str(hash_domain("fconc.dispatch.simulate.routes.report.v1", payload.encode().as_bytes()).to_hex())
    );
}

#[test]
fn independent_input_array_order_does_not_change_execution_or_its_digest() {
    let original = fixture("simulation");
    let first = run("order-original", &original, 0);
    let mut reordered = original;
    array(field(&mut reordered, "desk_ranks")).reverse();
    let snapshot = field(&mut reordered, "snapshot");
    for key in ["resources", "shifts", "pours"] {
        array(field(snapshot, key)).reverse();
    }
    let second = run("order-reversed", &reordered, 0);
    let first = get(&first, "data");
    let second = get(&second, "data");
    assert_ne!(get(first, "input_digest"), get(second, "input_digest"));
    for key in ["events", "loads", "volume_balance", "work", "result_digest"] {
        assert_eq!(get(first, key), get(second, key), "{key}");
    }
}

#[test]
fn malformed_numbers_unknown_fields_and_duplicate_identities_refuse() {
    let original = fixture("simulation");
    let mut doc = original.clone();
    *field(&mut doc, "until_us") = Json::Int(40);
    assert!(get(&run("numeric-clock", &doc, 3), "refusal").encode().contains("175"));
    let mut doc = original.clone();
    *field(&mut doc, "until_us") = Json::str("040");
    assert!(get(&run("noncanonical-clock", &doc, 3), "refusal").encode().contains("175"));
    let duplicate = original.encode().replacen("\"schema\":", "\"schema\":\"duplicate\",\"schema\":", 1);
    assert!(get(&invoke("duplicate-member", &duplicate, 3), "refusal").encode().contains("175"));
    let mut doc = original.clone();
    let Json::Obj(fields) = &mut doc else { panic!("object") };
    fields.push(("surprise".into(), Json::Null));
    run("unknown-field", &doc, 2);
    for key in ["delays", "outages", "desk_ranks"] {
        let mut doc = original.clone();
        let rows = array(field(&mut doc, key));
        rows.push(rows[0].clone());
        run(&format!("duplicate-{key}"), &doc, 2);
    }
    let mut doc = fixture("simulation_cancellation");
    let rows = array(field(&mut doc, "cancellations"));
    rows.push(rows[0].clone());
    run("duplicate-cancellation", &doc, 2);
}

#[test]
fn unknown_scenario_references_invalid_horizons_and_oversized_budgets_refuse() {
    let original = fixture("simulation");
    let mut doc = original.clone();
    *field(&mut array(field(&mut doc, "delays"))[0], "load") = Json::str("unknown");
    assert!(get(&run("unknown-load", &doc, 3), "refusal").encode().contains("606"));
    let mut doc = original.clone();
    *field(&mut array(field(&mut doc, "outages"))[0], "resource") = Json::str("unknown");
    assert!(get(&run("unknown-resource", &doc, 3), "refusal").encode().contains("606"));
    let mut doc = original.clone();
    *field(&mut doc, "until_us") = Json::str("-1");
    run("backward-horizon", &doc, 3);
    for (key, value) in [("max_events", "0"), ("max_events", "16385"), ("max_work", "2000001")] {
        let mut doc = original.clone();
        let Json::Obj(fields) = &mut doc else { panic!("object") };
        fields.push((key.into(), Json::str(value)));
        run(&format!("invalid-{key}-{value}"), &doc, 3);
    }
}

#[test]
fn qualified_snapshots_cannot_be_silently_downgraded_and_both_supported_strategies_execute() {
    let original = fixture("simulation");
    for schema in [
        "fconc.dispatch.plan.v1",
        "fconc.dispatch.ticketed-routes.v1",
        "fconc.dispatch.load-qualified-routes.v1",
        "fconc.dispatch.return-qualified-routes.v1",
        "fconc.dispatch.driver-qualified-routes.v1",
    ] {
        let mut doc = original.clone();
        *field(field(&mut doc, "snapshot"), "schema") = Json::str(schema);
        run(&format!("reject-{schema}"), &doc, 2);
    }
    let repair = run("strategy-repair", &original, 0);
    let mut insertion = original;
    *field(&mut insertion, "strategy") = Json::str("insertion");
    let insertion = run("strategy-insertion", &insertion, 0);
    assert_eq!(get(get(&repair, "data"), "events"), get(get(&insertion, "data"), "events"));
    assert_ne!(get(get(&repair, "data"), "result_digest"), get(get(&insertion, "data"), "result_digest"));
}

#[test]
fn an_unreadable_input_retains_the_existing_verification_exit() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dispatch-simulation-missing-input.json");
    assert!(!path.exists());
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["dispatch", "simulate", "--input"]).arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(8), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty());
    Json::parse(std::str::from_utf8(&output.stdout).unwrap()).unwrap();
}

#[test]
fn the_existing_finite_schema_keeps_its_known_answer_and_trace_digest() {
    let out = run("finite-compatibility", &fixture("simulate"), 0);
    let data = get(&out, "data");
    assert_eq!(get(data, "schema"), &Json::str("fconc.dispatch.simulation-report.v1"));
    for key in ["batched_yd3", "discharged_yd3", "returned_yd3"] {
        assert_eq!(get(data, key), &Json::str("20"), "{key}");
    }
    assert_eq!(get(data, "pending_at_us"), &Json::Null);
    let mut bytes = b"fconc-dispatch-trace-v1\0".to_vec();
    bytes.extend_from_slice(get(data, "trace").encode().as_bytes());
    assert_eq!(get(data, "trace_digest"), &Json::Str(hash_bytes(&bytes).to_hex()));
    assert!(data.get("result_digest").is_none());

    let mut route_as_finite = fixture("simulation");
    *field(&mut route_as_finite, "schema") = Json::str("fconc.dispatch.simulate.v1");
    run("route-shape-is-not-finite", &route_as_finite, 2);
    let mut finite_as_route = fixture("simulate");
    *field(&mut finite_as_route, "schema") = Json::str("fconc.dispatch.simulate.routes.v1");
    run("finite-shape-is-not-route", &finite_as_route, 2);
}

#[test]
fn one_command_discovers_all_strict_input_and_output_schema_variants() {
    let cases = [
        ("simulate", "fconc.dispatch.simulate.v1", "fconc.dispatch.simulation-report.v1"),
        ("simulation", "fconc.dispatch.simulate.routes.v1", "fconc.dispatch.simulate.routes.report.v1"),
        (
            "simulation_ticketed_release",
            "fconc.dispatch.simulate.ticketed.v1",
            "fconc.dispatch.simulate.ticketed.report.v1",
        ),
        (
            "simulation_load_limits",
            "fconc.dispatch.simulate.load-qualified.v1",
            "fconc.dispatch.simulate.load-qualified.report.v1",
        ),
        (
            "simulation_driver_hours",
            "fconc.dispatch.simulate.driver-qualified.v1",
            "fconc.dispatch.simulate.driver-qualified.report.v1",
        ),
    ];
    let executions: Vec<_> = cases
        .iter()
        .map(|(name, input_schema, output_schema)| {
            let input = fixture(name);
            assert_eq!(get(&input, "schema"), &Json::str(input_schema));
            let output = run(&format!("schema-discovery-{name}"), &input, 0);
            let data = get(&output, "data").clone();
            assert_eq!(get(&data, "schema"), &Json::str(output_schema));
            (input, data)
        })
        .collect();
    for (id, output) in [("FMT-DISPATCH-SIMULATE-IN-1", false), ("FMT-DISPATCH-SIMULATE-OUT-1", true)] {
        let out = discover(&["robot-docs", "schema", id]);
        let data = get(&out, "data");
        assert_eq!(get(data, "commands"), &Json::Arr(vec![Json::str("dispatch simulate")]));
        let variants = items(get(data, "variants"));
        assert_eq!(variants.len(), cases.len());
        for ((variant, (_, input_schema, output_schema)), (input, result)) in
            variants.iter().zip(&cases).zip(&executions)
        {
            let schema = if output { output_schema } else { input_schema };
            assert_eq!(get(variant, "schema"), &Json::str(schema));
            let declared: std::collections::BTreeSet<_> = items(get(variant, "fields"))
                .iter()
                .map(|name| {
                    let Json::Str(name) = name else { panic!("schema field name must be a string") };
                    name.as_str()
                })
                .collect();
            assert_eq!(declared.len(), items(get(variant, "fields")).len(), "duplicate fields in {schema}");
            let Json::Obj(fields) = (if output { result } else { input }) else { panic!("scenario/report object") };
            let actual: std::collections::BTreeSet<_> = fields.iter().map(|(name, _)| name.as_str()).collect();
            if output {
                assert_eq!(declared, actual, "advertised fields must match emitted {schema}");
            } else {
                assert!(actual.is_subset(&declared), "fixture uses an undiscoverable field in {schema}");
            }
        }
    }
    let out = discover(&["capabilities"]);
    let verbs = items(get(get(&out, "data"), "verbs"));
    assert_eq!(verbs.iter().filter(|verb| get(verb, "name") == &Json::str("dispatch simulate")).count(), 1);
    let help = discover(&["robot-docs", "dispatch", "simulate"]);
    let notes = get(get(&help, "data"), "notes");
    assert!(notes.get("dispatch_simulation_inputs").is_some());
    assert!(notes.get("dispatch_route_simulation_inputs").is_some());
    assert!(notes.get("dispatch_ticketed_simulation_inputs").is_some());
    assert!(notes.get("dispatch_actual_load_qualification_inputs").is_some());
    assert!(notes.get("dispatch_actual_driver_qualification_inputs").is_some());
}

#[test]
fn microsecond_clocks_above_javascript_integer_precision_remain_exact() {
    let offset = 9_007_199_254_740_993_i128;
    let mut doc = fixture("simulation");
    let advance = |value: &mut Json| *value = Json::Str((integer(value) + offset).to_string());
    advance(field(&mut doc, "until_us"));
    for outage in array(field(&mut doc, "outages")) {
        advance(field(outage, "start_us"));
        advance(field(outage, "end_us"));
    }
    let snapshot = field(&mut doc, "snapshot");
    advance(field(snapshot, "as_of_us"));
    for shift in array(field(snapshot, "shifts")) {
        advance(field(shift, "end_us"));
        for start in array(field(shift, "batch_starts_us")) {
            advance(start);
        }
    }
    for pour in array(field(snapshot, "pours")) {
        advance(field(pour, "opens_us"));
        advance(field(pour, "closes_us"));
    }
    let out = run("large-clock", &doc, 0);
    let data = get(&out, "data");
    assert_eq!(get(data, "stopped_at_us"), &Json::Str((offset + 26).to_string()));
    assert_eq!(get(get(load(data, "gamma", "load"), "actual"), "batch_us"), &Json::Str((offset + 5).to_string()));
    balance(data, ["21", "21", "21", "0", "0"]);
    exact_values(data);
}
