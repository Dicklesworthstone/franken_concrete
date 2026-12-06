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
    let refused = run("budget", &budget, 4);
    assert!(refused.get("refusal").unwrap().encode().contains("451"));
    assert!(refused.get("data").unwrap().get("draws").is_none());
}

#[test]
fn an_interrupted_feasible_draw_keeps_a_checked_cost_bracket_and_never_claims_optimality() {
    let swapped = INPUT
        .replace("\"usd_per_dry_t\": \"10\"", "\"usd_per_dry_t\": \"first\"")
        .replace("\"usd_per_dry_t\": \"14\"", "\"usd_per_dry_t\": \"10\"")
        .replace("first", "14");
    let data = run("degraded", &swapped.replace("\"max_pivots\": \"128\"", "\"max_pivots\": \"9\""), 4);
    assert_eq!(data.get("status"), Some(&Json::str("degraded")));
    assert_eq!(data.get("refusal"), Some(&Json::Null));
    let d = data.get("data").unwrap();
    assert_eq!(d.get("budget_code"), Some(&Json::str("FCONC-REF-451")));
    assert_eq!(d.get("verified_optimal"), Some(&Json::Bool(false)));
    assert!(d.get("minimum_cost_usd").is_none() && d.get("certificate").is_none());
    for (field, n) in [("incumbent_cost_usd", "1100"), ("dual_lower_bound_usd", "1000"), ("gap_usd", "100")] {
        assert_eq!(d.get(field).unwrap().get("numerator"), Some(&Json::str(n)));
    }
    let Json::Arr(draws) = d.get("draws").unwrap() else { panic!() };
    for (draw, n) in draws.iter().zip(["25", "75"]) {
        assert_eq!(draw.get("dry_tonnes").unwrap().get("numerator"), Some(&Json::str(n)));
    }
    let full = run("swapped-complete", &swapped, 0);
    assert_eq!(full.get("data").unwrap().get("minimum_cost_usd"), d.get("dual_lower_bound_usd"));

    let outer = include_str!("../../../fixtures/rawmix/outer_box.json")
        .replace("\"max_pivots\": \"128\"", "\"max_pivots\": \"2\"");
    let full = run("outer-incumbent", &outer, 4);
    let d = full.get("data").unwrap();
    assert_eq!(d.get("certificate_scope"), Some(&Json::str("ConservativeOuter")));
    assert_eq!(d.get("gap_usd").unwrap().get("numerator"), Some(&Json::str("0")));
    assert_eq!(d.get("verified_optimal"), Some(&Json::Bool(false)));
}
