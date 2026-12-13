//! Public curing applicability audit, including a warm interval followed by rewetting.
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const FIXTURE: &str = include_str!("../../../fixtures/quality/curing_applicability.json");

fn run(case: &str, input: &str, status: i32) -> Json {
    let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("maturity-{case}.json"));
    std::fs::write(&p, input).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .args(["maturity", "applicability", "--input"])
        .arg(p)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(status), "{}", String::from_utf8_lossy(&out.stdout));
    Json::parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap()
}
fn field<'a>(v: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(v, |v, k| v.get(k).unwrap())
}
fn ratio(n: &str, d: &str) -> Json {
    Json::obj(vec![("numerator", Json::str(n)), ("denominator", Json::str(d))])
}

#[test]
fn audit_reports_a_supported_fit_and_preserves_the_warm_clock_after_a_dry_interruption() {
    let supported = run("warm", FIXTURE, 0);
    let a = field(&supported, &["data", "applicability", "estimate"]);
    assert_eq!(field(a, &["state"]), &Json::str("SupportedSimEstimate"));
    assert_eq!(field(a, &["psi"]), &ratio("45000", "13"));
    let dry = run("rewet", &FIXTURE.replacen("\"internal_rh\":\"0.97\"", "\"internal_rh\":\"0.5\"", 1), 0);
    for output in [&supported, &dry] {
        assert_eq!(field(output, &["data", "clock", "equivalent_hours"]), &ratio("360", "11"));
    }
    let d = field(&dry, &["data", "applicability", "estimate"]);
    assert_eq!(field(d, &["refusal"]), &Json::str("FCONC-REF-861"));
    assert_eq!(field(d, &["exposure_index"]), &Json::str("0"));
    assert!(d.get("psi").is_none());
}

#[test]
fn thermal_clock_survives_missing_fit_and_invalid_history_is_refused() {
    let mut v = Json::parse(FIXTURE).unwrap();
    let Json::Obj(fields) = &mut v else { unreachable!() };
    fields.retain(|(k, _)| k != "calibration");
    assert_eq!(
        field(&run("no-fit", &v.encode(), 0), &["data", "applicability", "estimate", "refusal"]),
        &Json::str("FCONC-REF-191")
    );
    let bad = run("gap", &FIXTURE.replace("\"start_us\":\"43200000000\"", "\"start_us\":\"43200000001\""), 3);
    assert!(bad.get("refusal").unwrap().encode().contains("190"));
}
