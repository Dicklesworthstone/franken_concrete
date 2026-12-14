//! Actual-load wrapper, independent evidence binding and conserved execution through the real CLI.
use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use std::path::PathBuf;
use std::process::Command;

fn fixture() -> Json {
    Json::parse(include_str!("../../../fixtures/dispatch/simulation_load_limits.json")).unwrap()
}
fn get<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap()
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
fn evidence(doc: &mut Json) -> &mut Json {
    &mut array(field(doc, "load_evidence"))[0]
}
fn permit(doc: &mut Json) -> &mut Json {
    let audit = field(evidence(doc), "audit");
    let constraints = array(field(audit, "constraints"));
    field(constraints.iter_mut().find(|row| get(row, "kind") == &Json::str("Permit")).unwrap(), "permit")
}
fn run_bytes(name: &str, bytes: &str, exit: i32) -> Json {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dispatch-actual-load-{name}.json"));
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
fn first_check(output: &Json) -> &Json {
    &items(get(data(output), "load_checks"))[0]
}
fn integer(value: &Json) -> usize {
    let Json::Str(value) = value else { panic!("integer string") };
    value.parse().unwrap()
}

#[test]
fn delayed_departure_holds_a_point_valid_permit_that_cannot_cover_the_journey() {
    let output = run("journey", &fixture(), 0);
    assert_eq!(get(data(&output), "schema"), &Json::str("fconc.dispatch.simulate.load-qualified.report.v1"));
    assert_eq!(get(first_check(&output), "at_us"), &Json::str("420000000"));
    assert_eq!(get(first_check(&output), "predicted_arrival_us"), &Json::str("540000000"));
    assert_eq!(get(first_check(&output), "refusal"), &Json::str("FCONC-REF-104"));
    assert_eq!(get(get(first_check(&output), "audit"), "admissible"), &Json::Bool(true));
    assert_eq!(get(&items(get(data(&output), "ticket_checks"))[0], "accepted"), &Json::Bool(true));
    let volume = get(data(&output), "volume_balance");
    assert_eq!(get(volume, "delivered_yd3"), &Json::str("0"));
    assert_eq!(get(volume, "retained_yd3"), &Json::str("8"));
    let actual = get(&items(get(data(&output), "loads"))[0], "actual");
    assert_eq!(get(actual, "depart_us"), &Json::Null);
    assert_eq!(get(actual, "ready_us"), &Json::Null);
    let event = &items(get(data(&output), "events"))[integer(get(first_check(&output), "source_event"))];
    assert_eq!(get(event, "kind"), &Json::str("Held"));
}

#[test]
fn permit_equality_passes_and_later_observation_expiry_fails_closed() {
    let mut doc = fixture();
    *field(permit(&mut doc), "valid_until_us") = Json::str("540000000");
    let passed = run("boundary", &doc, 0);
    assert_eq!(get(first_check(&passed), "admitted"), &Json::Bool(true));
    assert_eq!(get(get(data(&passed), "volume_balance"), "delivered_yd3"), &Json::str("8"));
    *field(evidence(&mut doc), "valid_until_us") = Json::str("420000000");
    let expired = run("expiry", &doc, 0);
    assert_eq!(get(first_check(&expired), "refusal"), &Json::str("FCONC-REF-103"));
    assert!(get(first_check(&expired), "findings").encode().contains("observation_unavailable_or_expired"));
}

#[test]
fn missing_evidence_and_wrong_observation_context_hold_without_coercion() {
    let mut doc = fixture();
    array(field(&mut doc, "load_evidence")).clear();
    let missing = run("missing", &doc, 0);
    assert_eq!(get(first_check(&missing), "refusal"), &Json::str("FCONC-REF-103"));
    assert_eq!(get(first_check(&missing), "audit"), &Json::Null);
    let mut doc = fixture();
    *field(field(field(evidence(&mut doc), "audit"), "context"), "at_us") = Json::str("120000000");
    let wrong = run("wrong-clock", &doc, 0);
    assert!(get(first_check(&wrong), "findings").encode().contains("evidence_departure_mismatch"));
    let source = get(get(first_check(&wrong), "audit"), "supplied");
    assert_eq!(get(get(source, "context"), "at_us"), &Json::str("120000000"));
}

#[test]
fn exact_input_bytes_bind_provenance_while_object_order_preserves_execution_digest() {
    let doc = fixture();
    let first = run("canonical-one", &doc, 0);
    let mut changed = doc.clone();
    if let Json::Obj(fields) = field(evidence(&mut changed), "audit") {
        fields.reverse();
    }
    let second = run_bytes("canonical-two", &format!(" \n{}\n", changed.encode()), 0);
    assert_ne!(get(data(&first), "input_digest"), get(data(&second), "input_digest"));
    assert_eq!(get(data(&first), "result_digest"), get(data(&second), "result_digest"));
    *field(evidence(&mut changed), "valid_until_us") = Json::str("600000001");
    let third = run("changed-evidence", &changed, 0);
    assert_ne!(get(data(&first), "result_digest"), get(data(&third), "result_digest"));
}

#[test]
fn event_budget_cannot_publish_a_load_check_without_its_physical_event() {
    let mut doc = fixture();
    let simulation = field(field(&mut doc, "simulation"), "simulation");
    let Json::Obj(fields) = simulation else { panic!("object") };
    fields.push(("max_events".into(), Json::str("2")));
    let prefix = run("prefix", &doc, 4);
    assert!(items(get(data(&prefix), "load_checks")).is_empty());
    assert!(items(get(data(&prefix), "ticket_checks")).is_empty());
    assert_eq!(get(get(data(&prefix), "volume_balance"), "retained_yd3"), &Json::str("8"));
}

#[test]
fn strict_wrapper_rejects_duplicate_evidence_and_unknown_fields() {
    let mut doc = fixture();
    let duplicate = evidence(&mut doc).clone();
    array(field(&mut doc, "load_evidence")).push(duplicate);
    run("duplicate", &doc, 2);
    let mut doc = fixture();
    let Json::Obj(fields) = evidence(&mut doc) else { panic!("object") };
    fields.push(("latent_mass".into(), Json::str("70000")));
    run("unknown", &doc, 2);
}
