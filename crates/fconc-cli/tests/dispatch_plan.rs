//! Public Sim scheduling command, complete-pour waits and exact benchmark.
use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(path: &Path, exit: i32) -> Json {
    let result =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["dispatch", "plan", "--input"]).arg(path).output().unwrap();
    assert_eq!(result.status.code(), Some(exit), "{}", String::from_utf8_lossy(&result.stdout));
    Json::parse(std::str::from_utf8(&result.stdout).unwrap()).unwrap()
}

#[test]
fn continuous_pour_goes_first_and_oracle_finds_a_better_assignment() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch/plan.json");
    let body = run(&fixture, 0);
    let data = body.get("data").unwrap();
    assert_eq!(data.get("served_yd3"), Some(&Json::str("16")));
    let Json::Arr(pours) = data.get("pours").unwrap() else { panic!("pours") };
    assert_eq!(pours[0].get("wait_reason"), Some(&Json::str("InfeasibleWithPriorBookings")));
    let optimum = data.get("oracle").unwrap();
    assert_eq!(optimum.get("status"), Some(&Json::str("Exact")));
    assert_eq!(optimum.get("served_yd3"), Some(&Json::str("23")));
    assert_eq!(optimum.get("gap_yd3"), Some(&Json::str("7")));
    assert_eq!(optimum.get("relative_gap").unwrap().get("denominator"), Some(&Json::str("23")));
    let Json::Arr(exact) = optimum.get("pours").unwrap() else { panic!("exact pours") };
    let Json::Arr(trips) = exact[1].get("trips").unwrap() else { panic!("trips") };
    assert_eq!(trips[0].get("alternative"), Some(&Json::str("late")));
    assert_eq!(trips[1].get("alternative"), Some(&Json::str("late")));
    let repaired = data.get("repair").unwrap();
    assert_eq!(repaired.get("served_yd3"), Some(&Json::str("23")));
    assert_eq!(repaired.get("gain_yd3"), Some(&Json::str("7")));
    assert_eq!(repaired.get("oracle_gap_yd3"), Some(&Json::str("0")));
    let Json::Arr(exchanges) = repaired.get("exchanges").unwrap() else { panic!("exchanges") };
    assert_eq!(exchanges[0].get("admitted"), Some(&Json::str("single-footing")));
    assert_eq!(exchanges[0].get("rerouted"), Some(&Json::str("continuous-deck")));
    let invalid = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dispatch-unknown-plant.json");
    let bytes = std::fs::read_to_string(fixture).unwrap().replace("\"plant\": \"Central\"", "\"plant\": \"missing\"");
    std::fs::write(&invalid, bytes).unwrap();
    assert!(run(&invalid, 3).get("refusal").unwrap().encode().contains("606"));
}
