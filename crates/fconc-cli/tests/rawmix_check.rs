//! Audit a supplied recipe, and recheck rather than trust a previously emitted optimality claim.
use fconc_core::gaterec::json::Json;
use std::{
    path::{Path, PathBuf},
    process::Command,
};
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rawmix").join(name)
}
fn run(verb: &str, input: &Path, recipe: Option<&Path>, status: i32) -> (Json, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_fconc"));
    cmd.args(["rawmix", verb, "--input"]).arg(input);
    if let Some(recipe) = recipe {
        cmd.arg("--recipe").arg(recipe);
    }
    let out = cmd.output().unwrap();
    let raw = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(status), "{raw}");
    (Json::parse(&raw).unwrap(), raw)
}
fn tmp(name: &str, text: &str) -> PathBuf {
    let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&p, text).unwrap();
    p
}

#[test]
fn submitted_candidate_names_the_failing_assay_and_does_not_gain_an_optimality_claim() {
    let (report, _) = run("check", &fixture("finite.json"), Some(&fixture("recipe.json")), 0);
    let d = report.get("data").unwrap();
    assert_eq!(d.get("feasible_on_set"), Some(&Json::Bool(false)));
    assert_eq!(d.get("verified_optimal"), Some(&Json::Bool(false)));
    let Json::Arr(rows) = d.get("constraints").unwrap() else { panic!() };
    let failed = rows
        .iter()
        .filter(|r| r.get("satisfied") == Some(&Json::Bool(false)))
        .map(|r| r.get("row").unwrap())
        .collect::<Vec<_>>();
    assert_eq!(failed, vec![&Json::str("member[1].lsf.max")]);
    let feasible = tmp(
        "more-expensive.json",
        r#"{"schema":"fconc.rawmix.recipe.v1","draws":[{"lot":"corrective","dry_tonnes":"100"},{"lot":"limestone","dry_tonnes":"0"}]}"#,
    );
    let (report, _) = run("check", &fixture("finite.json"), Some(&feasible), 0);
    let d = report.get("data").unwrap();
    assert_eq!(d.get("feasible_on_set"), Some(&Json::Bool(true)));
    assert_eq!(d.get("verified_optimal"), Some(&Json::Bool(false)));
    assert_eq!(d.get("draw_cost_usd").unwrap().get("numerator"), Some(&Json::str("1400")));
}

#[test]
fn both_solver_scopes_roundtrip_and_changed_proof_or_scenario_bytes_refuse() {
    for name in ["finite.json", "outer_box.json"] {
        let input = fixture(name);
        let (_, raw) = run("solve", &input, None, 0);
        let path = tmp(&format!("solution-{name}"), &raw);
        let (report, _) = run("check", &input, Some(&path), 0);
        assert_eq!(report.get("data").unwrap().get("verified_optimal"), Some(&Json::Bool(true)));
        let mut body = std::fs::read_to_string(&input).unwrap();
        body.push('\n');
        let wrong = tmp(&format!("altered-{name}"), &body);
        assert!(run("check", &wrong, Some(&path), 8).0.get("refusal").unwrap().encode().contains("453"));
    }
    let input = fixture("finite.json");
    let (_, raw) = run("solve", &input, None, 0);
    let altered_scope = raw.replace("TestedMembers", "PredictiveDistribution");
    let path = tmp("forged-scope.json", &altered_scope);
    assert!(run("check", &input, Some(&path), 8).0.get("refusal").unwrap().encode().contains("453"));
    let altered = raw.replace("\"numerator\":\"1300\"", "\"numerator\":\"1299\"");
    assert_ne!(altered, raw);
    let path = tmp("forged.json", &altered);
    assert!(run("check", &input, Some(&path), 8).0.get("refusal").unwrap().encode().contains("453"));
}
