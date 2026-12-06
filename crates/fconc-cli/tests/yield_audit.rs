//! Public plant audit including incomplete evidence, ambiguity and malformed input.
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const FIXTURE: &str = include_str!("../../../fixtures/batch/yield_audit.json");

fn run(case: &str, scenario: &str, exit: i32) -> Json {
    let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("yield-audit-{case}.json"));
    std::fs::write(&p, scenario).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["yield", "audit", "--input"]).arg(p).output().unwrap();
    assert_eq!(out.status.code(), Some(exit), "{}", String::from_utf8_lossy(&out.stdout));
    Json::parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap()
}

fn field<'a>(row: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(row, |a, k| a.get(k).unwrap())
}

fn ratio(num: &str, den: &str) -> Json {
    Json::obj(vec![("numerator", Json::str(num)), ("denominator", Json::str(den))])
}

#[test]
fn yield_audit_reports_mass_yield_and_cement_on_their_own_bases() {
    let result = run("fixture", FIXTURE, 0);
    let data = field(&result, &["data"]);
    let Json::Arr(loads) = field(data, &["loads"]) else { panic!("loads") };
    assert_eq!(loads.len(), 1);
    assert_eq!(field(&loads[0], &["measured_yd3"]), &ratio("9875", "999"));
    assert_eq!(field(&loads[0], &["reference_minus_measured_yd3"]), &ratio("9875", "72927"));
    assert_eq!(field(&loads[0], &["ticket_minus_measured_yd3"]), &ratio("115", "999"));
    let sep = field(data, &["period", "separation"]);
    assert_eq!(field(sep, &["indication_minus_weighed", "direction"]), &Json::str("Above"));
    assert_eq!(field(sep, &["weighed_minus_design", "direction"]), &Json::str("Equal"));
    assert_eq!(field(data, &["period", "stock_minus_indicated_lb", "low"]), &ratio("-196", "5"));
}

#[test]
fn incomplete_evidence_keeps_the_numerical_audit_and_offers_a_separating_measurement() {
    let mut scenario = Json::parse(FIXTURE).unwrap();
    let Json::Obj(fields) = &mut scenario else { unreachable!() };
    fields.retain(|(key, _)| key != "weighed_cement");
    let result = run("no-reference", &scenario.encode(), 0);
    assert_eq!(field(&result, &["data", "period", "separation", "state"]), &Json::str("NonIdentifiable"));
    assert_eq!(field(&result, &["data", "period", "indicated_minus_design_lb"]), &ratio("196", "5"));
}

#[test]
fn same_instrument_and_scope_errors_refuse_and_a_json_number_is_not_an_exact_mass() {
    for (name, input, code) in [
        ("instrument", FIXTURE.replace("independent-bin-2", "hopper-1"), "190"),
        ("scope", FIXTURE.replace("\"load_ids\":[\"L1\"]", "\"load_ids\":[\"L2\"]"), "190"),
        ("number", FIXTURE.replace("\"tare_lb\":\"30000\"", "\"tare_lb\":30000"), "175"),
    ] {
        let result = run(name, &input, 3);
        assert!(result.get("refusal").unwrap().encode().contains(code));
    }
}
