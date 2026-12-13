//! Whole-command coverage of the feasible and conservative-infeasible box fixtures.
use fconc_core::gaterec::json::Json;
use std::{path::Path, process::Command};

const INPUT: &str = include_str!("../../../fixtures/rawmix/outer_box.json");

fn run(id: &str, data: &str, exit: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("outer-{id}.json"));
    std::fs::write(&path, data).unwrap();
    let out =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["rawmix", "solve", "--input"]).arg(path).output().unwrap();
    assert_eq!(out.status.code(), Some(exit), "{}", String::from_utf8_lossy(&out.stdout));
    Json::parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap()
}
#[test]
fn physically_impossible_upper_corner_is_admitted_with_verifiable_bounds() {
    let full = run("feasible", INPUT, 0);
    let data = full.get("data").unwrap();
    assert_eq!(data.get("certificate_scope"), Some(&Json::str("ConservativeOuter")));
    let evidence = data.get("outer_box").unwrap();
    assert!(evidence.get("warning").unwrap().encode().contains("physically impossible corners"));
    let sm = evidence.get("moduli").unwrap().get("sm").unwrap();
    assert_eq!(sm.get("minimum").unwrap().encode(), r#"{"numerator":"5","denominator":"8"}"#);
    assert_eq!(sm.get("maximum").unwrap().encode(), r#"{"numerator":"25","denominator":"12"}"#);
    assert_eq!(sm.get("min_denominator_pct").unwrap().get("numerator"), Some(&Json::str("12")));
    assert!(sm.get("lower_face").unwrap().encode().contains("low sio2"));
    assert!(sm.get("upper_face").unwrap().encode().contains("low al2o3, fe2o3"));
}
#[test]
fn infeasibility_names_the_limiting_box_row_and_its_scope() {
    let result = run("infeasible", &INPUT.replace(r#""low": "0.6""#, r#""low": "1""#), 3);
    let evidence = result.get("refusal").unwrap().encode();
    assert!(
        evidence.contains("454")
            && evidence.contains("ConservativeInfeasible")
            && evidence.contains("outer_box.sm.min"),
        "{evidence}"
    );
}
