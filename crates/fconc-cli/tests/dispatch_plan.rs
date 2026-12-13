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

#[test]
fn route_and_shift_clocks_generate_a_continuous_two_load_schedule() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch/routes.json");
    let result = run(&path, 0);
    let data = result.get("data").unwrap();
    let generation = data.get("generation").unwrap();
    for (name, n) in [
        ("generated", "3"),
        ("before_decision", "1"),
        ("outside_shift", "3"),
        ("outside_site_window", "1"),
        ("above_payload", "2"),
    ] {
        assert_eq!(generation.get(name), Some(&Json::str(n)), "{name}");
    }
    assert_eq!(data.get("served_yd3"), Some(&Json::str("15")));
    let Json::Arr(pours) = data.get("pours").unwrap() else { panic!("pours") };
    let Json::Arr(trips) = pours[0].get("trips").unwrap() else { panic!("trips") };
    assert_eq!(trips[0].get("route"), Some(&Json::str("North-road")));
    assert_eq!(trips[0].get("arrive_site_us"), Some(&Json::str("1560000000")));
    assert_eq!(trips[0].get("finish_us"), trips[1].get("discharge_us"));
    assert_eq!(trips[1].get("added_site_hold_us"), Some(&Json::str("60000000")));
    assert_eq!(trips[1].get("back_at_plant_us"), Some(&Json::str("3180000000")));
    assert_eq!(trips[1].get("return_us"), Some(&Json::str("3360000000")));
}

#[test]
fn planned_discharge_gate_filters_stale_expired_and_incomplete_forecasts_before_scheduling() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch/ticketed_routes.json");
    let result = run(&path, 0);
    let data = result.get("data").unwrap();
    assert_eq!(data.get("conduct_scope"), Some(&Json::str("SuppliedTicketForecastAtPlannedDeparture")));
    let qual = data.get("ticket_qualification").unwrap();
    for (key, val) in [("admitted", "1"), ("overrun_101", "2"), ("unsupported_102", "2")] {
        assert_eq!(qual.get(key), Some(&Json::str(val)));
    }
    let Json::Arr(pours) = data.get("pours").unwrap() else { panic!("pours") };
    let Json::Arr(trips) = pours[0].get("trips").unwrap() else { panic!("trips") };
    let proof = trips[0].get("ticket_forecast").unwrap();
    assert_eq!(trips[0].get("batch_us"), Some(&Json::str("900000000")));
    assert_eq!(proof.get("remaining_us"), Some(&Json::str("0")));
    assert_eq!(proof.get("remaining_revolutions"), Some(&Json::str("0")));
    assert_eq!(proof.get("assessment"), Some(&Json::str("finish")));
    let raw = std::fs::read_to_string(&path).unwrap();
    let bad = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dispatch-undated-term.json");
    std::fs::write(&bad, raw.replace("C94-21", "C94")).unwrap();
    assert!(run(&bad, 3).get("refusal").unwrap().encode().contains("102"));
}
