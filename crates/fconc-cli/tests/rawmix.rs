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

/// The example `five_lots.json` was refused with 172 until the solver could count beyond 38 digits.
#[test]
fn an_ordinary_quarry_with_five_lots_gets_an_answer_that_the_check_accepts() {
    const FIVE: &str = include_str!("../../../fixtures/rawmix/five_lots.json");
    let known = Json::parse(include_str!("../../../fixtures/solver/wide.json")).unwrap();
    let Some(Json::Arr(problems)) = known.get("problems") else { panic!("problems") };
    let known = problems.iter().find(|p| p.get("name") == Some(&Json::str("5 lots, 3 assays, seed 5"))).unwrap();
    let words = |value: &Json| {
        let part = |name: &str| match value.get(name) {
            Some(Json::Str(digits)) => digits.clone(),
            other => panic!("{other:?}"),
        };
        Json::Str(format!("{}/{}", part("numerator"), part("denominator")))
    };
    let answer = run("five", FIVE, 0);
    let data = answer.get("data").unwrap();
    assert_eq!(Some(&words(data.get("minimum_cost_usd").unwrap())), known.get("least_cost"));
    let Some(Json::Arr(draws)) = data.get("draws") else { panic!("draws") };
    let point: Vec<Json> = draws.iter().map(|draw| words(draw.get("dry_tonnes").unwrap())).collect();
    assert_eq!(Some(&Json::Arr(point)), known.get("point"));

    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let check = |id: &str, saved: &Json, exit: i32| {
        let path = folder.join(format!("rawmix-five-{id}.json"));
        std::fs::write(&path, saved.encode()).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_fconc"));
        command.args(["rawmix", "check", "--input"]).arg(folder.join(format!("rawmix-{}.json", id.replace("x-", ""))));
        let r = command.arg("--recipe").arg(path).output().unwrap();
        assert_eq!(r.status.code(), Some(exit), "{}", String::from_utf8_lossy(&r.stdout));
        Json::parse(std::str::from_utf8(&r.stdout).unwrap()).unwrap()
    };
    let checked = check("five", &answer, 0);
    let checked = checked.get("data").unwrap();
    assert_eq!(checked.get("verified_optimal"), Some(&Json::Bool(true)));
    assert_eq!(checked.get("feasible_on_set"), Some(&Json::Bool(true)));

    // One multiplier a little off: the proof no longer holds, however long its numbers are.
    let whole = answer.encode();
    let at = whole.find("\"multiplier\":{\"numerator\":\"").unwrap() + "\"multiplier\":{\"numerator\":\"".len();
    let digit = if &whole[at..=at] == "1" { "2" } else { "1" };
    let forged = Json::parse(&format!("{}{digit}{}", &whole[..at], &whole[at + 1..])).unwrap();
    assert!(check("x-five", &forged, 8).get("refusal").unwrap().encode().contains("453"));

    // Stopped one step before the end, it shows a mix that meets every window and says how far off it may be.
    let short = run("five-short", &FIVE.replace("\"max_pivots\": \"2048\"", "\"max_pivots\": \"28\""), 4);
    assert_eq!(short.get("status"), Some(&Json::str("degraded")));
    let bracket = check("five-short", &short, 0);
    let bracket = bracket.get("data").unwrap();
    assert_eq!(bracket.get("feasible_on_set"), Some(&Json::Bool(true)));
    assert_eq!(bracket.get("verified_optimal"), Some(&Json::Bool(false)));
    assert!(bracket.get("gap_usd").is_some());
}
