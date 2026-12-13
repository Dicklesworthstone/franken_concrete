//! The event simulation's public wire contract and physically completed known answers.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use std::path::{Path, PathBuf};
use std::process::Command;

fn scenario() -> Json {
    Json::parse(include_str!("../../../fixtures/dispatch/simulate.json")).unwrap()
}

fn field<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("object") };
    &mut fields.iter_mut().find(|(key, _)| key == name).unwrap().1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("array") };
    items
}

fn call(path: &Path, exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .args(["dispatch", "simulate", "--input"])
        .arg(path)
        .output()
        .unwrap();
    let source = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "{source}");
    decode_envelope(source.trim()).expect("simulation obeys the strict envelope contract");
    Json::parse(source.trim()).unwrap()
}

fn run(input: Json, name: &str, exit: i32) -> Json {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("simulate-{name}.json"));
    std::fs::write(&path, input.encode()).unwrap();
    call(&path, exit)
}

#[test]
fn outage_cancellation_and_revealed_order_deliver_twenty_yards() {
    let body = run(scenario(), "known-answer", 0);
    let data = body.get("data").unwrap();
    for name in ["batched_yd3", "discharged_yd3", "returned_yd3"] {
        assert_eq!(data.get(name), Some(&Json::str("20")), "{name}");
    }
    assert_eq!(data.get("stop"), Some(&Json::str("Complete")));
    assert_eq!(data.get("pending_at_us"), Some(&Json::Null));
    assert_eq!(data.get("as_of_us"), Some(&Json::str("7200000000")));
    assert_eq!(data.get("permission_to_release"), Some(&Json::Bool(false)));
    assert_eq!(data.get("conduct_scope"), Some(&Json::str("TimingAndCapacityOnly")));
    assert_eq!(data.get("cancelled_pours"), Some(&Json::Arr(vec![Json::str("withdrawn-pour")])));
    let executions = items(data.get("executions").unwrap());
    assert_eq!(executions.len(), 3);
    assert!(executions.iter().all(|row| row.get("phase") == Some(&Json::str("Returned"))));
    assert!(executions.iter().all(|row| row.get("pour") != Some(&Json::str("withdrawn-pour"))));
    let recovered = executions.iter().find(|row| row.get("pour") == Some(&Json::str("recovered-pour"))).unwrap();
    assert_eq!(recovered.get("trip").unwrap().get("alternative"), Some(&Json::str("after-outage")));
    assert_eq!(recovered.get("elapsed_since_batch_us"), Some(&Json::str("3600000000")));
    let trace = data.get("trace").unwrap();
    let at_reveal: Vec<_> = items(trace)
        .iter()
        .filter(|row| row.get("at_us") == Some(&Json::str("2400000000")))
        .map(|row| row.get("kind").unwrap().clone())
        .collect();
    assert_eq!(at_reveal, ["Returned", "Revealed", "Revealed", "Revealed", "Replanned"].map(Json::str));
    let mut digest_bytes = b"fconc-dispatch-trace-v1\0".to_vec();
    digest_bytes.extend_from_slice(trace.encode().as_bytes());
    assert_eq!(data.get("trace_digest"), Some(&Json::Str(hash_bytes(&digest_bytes).to_hex())));
}

#[test]
fn repeated_input_has_identical_trace_and_output_anchor() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch/simulate.json");
    assert_eq!(call(&path, 0), call(&path, 0));
}

#[test]
fn hidden_future_order_cannot_change_an_earlier_decision() {
    let original = run(scenario(), "future-original", 0);
    let mut changed = scenario();
    let Json::Arr(events) = field(&mut changed, "events") else { panic!("events") };
    let order = field(&mut events[2], "order");
    let Json::Arr(loads) = field(order, "loads") else { panic!("loads") };
    *field(&mut loads[0], "volume_yd3") = Json::str("6");
    let modified = run(changed, "future-changed", 0);
    let a = original.get("data").unwrap();
    let b = modified.get("data").unwrap();
    assert_eq!(items(a.get("decisions").unwrap())[0], items(b.get("decisions").unwrap())[0]);
    let prefix = |value: &Json| {
        items(value.get("trace").unwrap())
            .iter()
            .take_while(|row| row.get("at_us") != Some(&Json::str("2400000000")))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(prefix(a), prefix(b));
    assert_ne!(a.get("input_digest"), b.get("input_digest"));
    assert_eq!(b.get("discharged_yd3"), Some(&Json::str("21")));
}

#[test]
fn record_budget_stops_before_an_incomplete_tick() {
    let mut input = scenario();
    *field(field(&mut input, "budget"), "max_records") = Json::str("1");
    let body = run(input, "record-budget", 4);
    let data = body.get("data").unwrap();
    assert_eq!(data.get("stop"), Some(&Json::str("RecordBudget")));
    assert_eq!(data.get("pending_at_us"), Some(&Json::str("0")));
    assert_eq!(data.get("batched_yd3"), Some(&Json::str("0")));
    assert_eq!(data.get("discharged_yd3"), Some(&Json::str("0")));
    assert!(items(data.get("trace").unwrap()).is_empty());
    assert!(items(data.get("executions").unwrap()).is_empty());
    assert!(data.get("degraded_reason").is_some());
}

#[test]
fn decision_budget_preserves_only_the_committed_prefix() {
    let mut input = scenario();
    *field(field(&mut input, "budget"), "max_decisions") = Json::str("1");
    let body = run(input, "decision-budget", 4);
    let data = body.get("data").unwrap();
    assert_eq!(data.get("stop"), Some(&Json::str("DecisionBudget")));
    assert_eq!(data.get("pending_at_us"), Some(&Json::str("2400000000")));
    assert_eq!(data.get("batched_yd3"), Some(&Json::str("8")));
    assert_eq!(data.get("discharged_yd3"), Some(&Json::str("8")));
    assert_eq!(data.get("returned_yd3"), Some(&Json::str("0")));
    assert_eq!(data.get("as_of_us"), Some(&Json::str("1800000000")));
    assert!(items(data.get("cancelled_pours").unwrap()).is_empty());
}

#[test]
fn stopping_during_delivery_does_not_count_its_planned_completion() {
    let mut input = scenario();
    *field(&mut input, "until_us") = Json::str("1500000000");
    *field(&mut input, "events") = Json::Arr(Vec::new());
    let body = run(input, "mid-discharge", 0);
    let data = body.get("data").unwrap();
    assert_eq!(data.get("batched_yd3"), Some(&Json::str("8")));
    assert_eq!(data.get("discharged_yd3"), Some(&Json::str("0")));
    assert_eq!(data.get("returned_yd3"), Some(&Json::str("0")));
    let execution = &items(data.get("executions").unwrap())[0];
    assert_eq!(execution.get("phase"), Some(&Json::str("Discharging")));
    assert_eq!(execution.get("elapsed_since_batch_us"), Some(&Json::str("1500000000")));
}

#[test]
fn exact_integers_unknown_fields_and_duplicate_events_are_rejected() {
    let mut numeric = scenario();
    *field(&mut numeric, "until_us") = Json::Int(7_200_000_000);
    assert!(run(numeric, "numeric-clock", 3).get("refusal").unwrap().encode().contains("175"));
    let mut unknown = scenario();
    let Json::Obj(fields) = &mut unknown else { panic!("object") };
    fields.push(("ticket_qualified".to_owned(), Json::Bool(true)));
    run(unknown, "unknown-evidence", 2);
    let mut duplicate = scenario();
    let Json::Arr(events) = field(&mut duplicate, "events") else { panic!("events") };
    *field(&mut events[1], "id") = Json::str("withdraw-before-batching");
    assert!(run(duplicate, "duplicate-id", 3).get("refusal").unwrap().encode().contains("606"));
}

#[test]
fn duplicate_json_members_are_never_silently_overwritten() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("simulate-duplicate-key.json");
    let source = scenario().encode().replacen(
        "\"until_us\":\"7200000000\"",
        "\"until_us\":\"7200000000\",\"until_us\":\"0\"",
        1,
    );
    assert_ne!(source, scenario().encode());
    std::fs::write(&path, source).unwrap();
    assert!(call(&path, 3).get("refusal").unwrap().encode().contains("175"));
}
