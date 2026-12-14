//! Actual execution driver clocks compose with independently qualified tickets and measured loads.
use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use std::path::PathBuf;
use std::process::Command;

const HOUR: i64 = 3_600_000_000;
const MINUTE: i64 = 60_000_000;

fn fixture() -> Json {
    Json::parse(include_str!("../../../fixtures/dispatch/simulation_driver_hours.json")).unwrap()
}
fn get<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key} in {}", value.encode()))
}
fn field<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("object") };
    &mut fields.iter_mut().find(|(name, _)| name == key).unwrap().1
}
fn array(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(values) = value else { panic!("array") };
    values
}
fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array") };
    values
}
fn history(doc: &mut Json) -> &mut Json {
    field(&mut array(field(doc, "driver_clocks"))[0], "history")
}
fn execution(doc: &mut Json) -> &mut Json {
    field(field(field(doc, "simulation"), "simulation"), "simulation")
}
fn window_left(doc: &mut Json, remaining: i64) {
    let segments = array(field(history(doc), "segments"));
    let shift = Json::Str((-14 * HOUR + remaining).to_string());
    *field(&mut segments[0], "end_us") = shift.clone();
    *field(&mut segments[1], "start_us") = shift;
}
fn add(value: &mut Json, key: &str, item: Json) {
    let Json::Obj(fields) = value else { panic!("object") };
    fields.push((key.to_owned(), item));
}
fn run_bytes(name: &str, bytes: &str, exit: i32) -> Json {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dispatch-actual-driver-{name}.json"));
    std::fs::write(&path, bytes).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["dispatch", "simulate", "--input"]).arg(path).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "{stdout}");
    assert!(output.stderr.is_empty());
    decode_envelope(stdout.trim()).unwrap();
    Json::parse(stdout.trim()).unwrap()
}
fn run(name: &str, doc: &Json, exit: i32) -> Json {
    run_bytes(name, &doc.encode(), exit)
}
fn data(output: &Json) -> &Json {
    get(output, "data")
}
fn checks(output: &Json) -> &[Json] {
    items(get(data(output), "driver_checks"))
}
fn actual(output: &Json) -> &Json {
    get(&items(get(data(output), "loads"))[0], "actual")
}
fn state(output: &Json) -> &Json {
    &items(get(data(output), "driver_states"))[0]
}
fn integer(value: &Json) -> i64 {
    let Json::Str(value) = value else { panic!("integer string") };
    value.parse().unwrap()
}
fn causal(output: &Json) {
    let report = data(output);
    let events = items(get(report, "events"));
    for check in checks(output) {
        let event = &events[usize::try_from(integer(get(check, "source_event"))).unwrap()];
        assert_eq!(get(check, "at_us"), get(event, "at_us"));
        assert_eq!(get(check, "pour"), get(event, "pour"));
        assert_eq!(get(check, "load"), get(event, "load"));
        if get(check, "admitted") == &Json::Bool(false) {
            assert_eq!(get(event, "kind"), &Json::str("Held"));
        }
    }
    for state in items(get(report, "driver_states")) {
        let observed = get(state, "observed_clock");
        assert_eq!(get(observed, "as_of_us"), get(report, "stopped_at_us"));
        assert_eq!(get(get(observed, "coverage"), "end_us"), get(report, "stopped_at_us"));
        for segment in items(get(observed, "segments")) {
            assert!(integer(get(segment, "end_us")) <= integer(get(report, "stopped_at_us")));
        }
    }
}

#[test]
fn delayed_release_rechecks_actual_driver_window_after_ticket_and_load_admission() {
    let output = run("delayed", &fixture(), 0);
    let report = data(&output);
    assert_eq!(get(report, "schema"), &Json::str("fconc.dispatch.simulate.driver-qualified.report.v1"));
    assert_eq!(get(report, "scope"), &Json::str("Sim"));
    assert_eq!(get(report, "permission_to_release"), &Json::Bool(false));
    assert_eq!(checks(&output).len(), 2);
    assert_eq!(get(&checks(&output)[0], "stage"), &Json::str("Batch"));
    assert_eq!(get(&checks(&output)[0], "admitted"), &Json::Bool(true));
    let release = &checks(&output)[1];
    assert_eq!(get(release, "stage"), &Json::str("Release"));
    assert_eq!(get(release, "at_us"), &Json::str("420000000"));
    assert_eq!(get(release, "predicted_driving_end_us"), &Json::str("540000000"));
    assert_eq!(get(release, "refusal"), &Json::str("FCONC-REF-105"));
    assert!(get(get(release, "audit"), "findings").encode().contains("WindowLimit"));
    assert_eq!(get(&items(get(report, "ticket_checks"))[0], "accepted"), &Json::Bool(true));
    assert_eq!(get(&items(get(report, "load_checks"))[0], "admitted"), &Json::Bool(true));
    assert_eq!(get(get(report, "volume_balance"), "retained_yd3"), &Json::str("8"));
    assert_eq!(get(get(report, "volume_balance"), "delivered_yd3"), &Json::str("0"));
    assert_eq!(get(actual(&output), "depart_us"), &Json::Null);
    assert_eq!(get(actual(&output), "ready_us"), &Json::Null);
    assert_eq!(get(get(state(&output), "occupied_by"), "pour"), &Json::str("delivery"));
    causal(&output);
}

#[test]
fn exact_return_window_boundary_passes_but_one_microsecond_less_keeps_the_driver_at_site() {
    let mut doc = fixture();
    window_left(&mut doc, 17 * MINUTE);
    let passed = run("return-equality", &doc, 0);
    assert_eq!(checks(&passed).len(), 3);
    assert!(checks(&passed).iter().all(|check| get(check, "admitted") == &Json::Bool(true)));
    assert_eq!(get(&checks(&passed)[2], "stage"), &Json::str("Return"));
    assert_eq!(get(&checks(&passed)[2], "predicted_driving_end_us"), &Json::str("1020000000"));
    assert_eq!(get(actual(&passed), "back_at_plant_us"), &Json::str("1020000000"));
    assert_eq!(get(actual(&passed), "ready_us"), &Json::str("1080000000"));
    assert_eq!(get(state(&passed), "occupied_by"), &Json::Null);
    causal(&passed);

    window_left(&mut doc, 17 * MINUTE - 1);
    let denied = run("return-one-tick", &doc, 0);
    assert_eq!(get(&checks(&denied)[2], "refusal"), &Json::str("FCONC-REF-105"));
    assert_eq!(get(&items(get(data(&denied), "loads"))[0], "status"), &Json::str("DriverHeld"));
    assert_eq!(get(get(data(&denied), "volume_balance"), "delivered_yd3"), &Json::str("8"));
    assert_eq!(get(get(data(&denied), "volume_balance"), "retained_yd3"), &Json::str("0"));
    assert_eq!(get(actual(&denied), "back_at_plant_us"), &Json::Null);
    assert_eq!(get(actual(&denied), "ready_us"), &Json::Null);
    assert_eq!(get(get(state(&denied), "occupied_by"), "load"), &Json::str("load"));
    assert!(!items(get(data(&denied), "events")).iter().any(|event| {
        matches!(get(event, "kind"), Json::Str(kind) if matches!(kind.as_str(), "ReturnStarted" | "Returned" | "Ready"))
    }));
    causal(&denied);
}

#[test]
fn missing_assignment_and_unknown_initial_rule_hold_before_material_is_batched() {
    let mut doc = fixture();
    array(field(&mut doc, "driver_assignments")).clear();
    let missing = run("missing-assignment", &doc, 0);
    assert_eq!(checks(&missing).len(), 1);
    assert_eq!(get(&checks(&missing)[0], "driver"), &Json::Null);
    assert_eq!(get(&checks(&missing)[0], "refusal"), &Json::str("FCONC-REF-105"));
    assert_eq!(get(get(data(&missing), "volume_balance"), "unbatched_yd3"), &Json::str("8"));
    assert!(items(get(data(&missing), "ticket_checks")).is_empty());
    assert!(items(get(data(&missing), "load_checks")).is_empty());
    causal(&missing);

    let mut doc = fixture();
    *field(history(&mut doc), "rule") = Json::Null;
    let unknown = run("unknown-rule", &doc, 0);
    assert_eq!(get(&checks(&unknown)[0], "refusal"), &Json::str("FCONC-REF-105"));
    assert_eq!(get(actual(&unknown), "batch_us"), &Json::Null);
    assert!(get(get(&checks(&unknown)[0], "audit"), "findings").encode().contains("RuleUnknown"));
    causal(&unknown);
}

#[test]
fn exhausted_event_and_work_budgets_keep_only_committed_driver_checks() {
    let mut doc = fixture();
    add(execution(&mut doc), "max_events", Json::str("2"));
    let prefix = run("event-prefix", &doc, 4);
    assert_eq!(get(data(&prefix), "stop"), &Json::str("EventLimit"));
    assert_eq!(items(get(data(&prefix), "events")).len(), 2);
    assert_eq!(checks(&prefix).len(), 1);
    assert_eq!(get(&checks(&prefix)[0], "stage"), &Json::str("Batch"));
    assert!(items(get(data(&prefix), "ticket_checks")).is_empty());
    assert!(items(get(data(&prefix), "load_checks")).is_empty());
    assert_eq!(get(get(data(&prefix), "volume_balance"), "retained_yd3"), &Json::str("8"));
    causal(&prefix);

    let mut doc = fixture();
    add(execution(&mut doc), "max_work", Json::str("1"));
    let work = run("work-prefix", &doc, 4);
    assert_eq!(get(data(&work), "stop"), &Json::str("WorkLimit"));
    assert!(integer(get(data(&work), "work")) <= 1);
    assert!(checks(&work).is_empty());
    causal(&work);
}

#[test]
fn source_bytes_and_canonical_driver_declarations_have_separate_digest_roles() {
    let doc = fixture();
    let first = run("digest-one", &doc, 0);
    let mut changed = doc.clone();
    let Json::Obj(fields) = history(&mut changed) else { panic!("object") };
    fields.reverse();
    let second = run_bytes("digest-two", &format!(" \n{}\n", changed.encode()), 0);
    assert_ne!(get(data(&first), "input_digest"), get(data(&second), "input_digest"));
    assert_eq!(get(data(&first), "result_digest"), get(data(&second), "result_digest"));
    *field(&mut array(field(&mut changed, "driver_assignments"))[0], "evidence") =
        Json::str("sim/driver-A/changed-binding-evidence");
    let third = run("digest-changed", &changed, 0);
    assert_ne!(get(data(&first), "result_digest"), get(data(&third), "result_digest"));
}

#[test]
fn driver_wrapper_rejects_future_history_duplicate_bindings_and_undeclared_fields() {
    let mut doc = fixture();
    *field(field(history(&mut doc), "coverage"), "end_us") = Json::str("1");
    let future = run("future-history", &doc, 3);
    assert!(get(&future, "refusal").encode().contains("FCONC-REF-606"));

    let mut doc = fixture();
    let assignments = array(field(&mut doc, "driver_assignments"));
    assignments.push(assignments[0].clone());
    run("duplicate-binding", &doc, 2);

    let mut doc = fixture();
    add(&mut array(field(&mut doc, "driver_clocks"))[0], "automatic_rest", Json::Bool(true));
    run("unknown-field", &doc, 2);

    let mut doc = fixture();
    *field(&mut array(field(&mut doc, "driver_clocks"))[0], "staffed_until_us") = Json::Int(1);
    let numeric = run("numeric-clock", &doc, 3);
    assert!(get(&numeric, "refusal").encode().contains("FCONC-REF-175"));
}
