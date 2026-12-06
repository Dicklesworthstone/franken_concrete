//! Whole-command tests for a certified blend, an infeasible support, and an exhausted budget.
use fconc_core::gaterec::json::Json;
use std::{path::Path, process::Command};
const INPUT: &str = include_str!("../../../fixtures/rawmix/finite.json");
fn run(id: &str, input: &str, exit: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rawmix-{id}.json"));
    std::fs::write(&path, input).unwrap();
    let r = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["rawmix", "solve", "--input"]).arg(path).output().unwrap();
    assert_eq!(r.status.code(), Some(exit), "{}", String::from_utf8_lossy(&r.stdout));
    Json::parse(std::str::from_utf8(&r.stdout).unwrap()).unwrap()
}
#[test]
fn reported_draws_and_primal_and_dual_costs_match() {
    let report = run("good", INPUT, 0);
    let d = report.get("data").unwrap();
    let cost = d.get("minimum_cost_usd").unwrap();
    assert_eq!(cost.get("numerator"), Some(&Json::str("1300")));
    assert_eq!(d.get("certificate").unwrap().get("dual_lower_bound_usd"), Some(cost));
    assert_eq!(d.get("certificate_scope"), Some(&Json::str("TestedMembers")));
    let Json::Arr(draws) = d.get("draws").unwrap() else { panic!() };
    assert_eq!(draws.len(), 2);
    for (draw, expected) in draws.iter().zip(["25", "75"]) {
        assert_eq!(draw.get("dry_tonnes").unwrap().get("numerator"), Some(&Json::str(expected)));
    }
}
#[test]
fn infeasibility_has_named_proof_rows_and_budget_exhaustion_is_distinct() {
    let invalid = INPUT.replace("\"available_dry_t\": \"100\"", "\"available_dry_t\": \"20\"");
    let message = run("short", &invalid, 3).get("refusal").unwrap().encode();
    assert!(message.contains("454") && message.contains("dry_tonnes.min") && message.contains("available"));
    let budget = INPUT.replace("\"max_pivots\": \"128\"", "\"max_pivots\": \"0\"");
    assert!(run("budget", &budget, 4).get("refusal").unwrap().encode().contains("451"));
}
