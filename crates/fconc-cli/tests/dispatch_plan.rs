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

#[test]
fn starts_in_equal_steps_are_the_same_as_each_start_by_itself() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch/routes.json");
    let listed = std::fs::read_to_string(&fixture).unwrap();
    let from = listed.rfind("\"batch_starts_us\": [").expect("the last truck's starts");
    let to = from + listed[from..].find(']').expect("their end") + 1;
    let again: String = listed[from..to].split_whitespace().collect();
    assert_eq!(again, r#""batch_starts_us":["1440000000","1800000000"]"#);
    let with = |steps: &str| {
        let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dispatch-equal-steps.json");
        std::fs::write(&path, format!("{}\"batch_starts_us\": {steps}{}", &listed[..from], &listed[to..])).unwrap();
        path
    };
    let plan = |body: &Json| {
        let Some(Json::Obj(fields)) = body.get("data") else { panic!("data") };
        fields.iter().filter(|(name, _)| name != "input_digest").cloned().collect::<Vec<_>>()
    };
    let expected = plan(&run(&fixture, 0));
    // The last start is the last step that does not go beyond `to_us`.
    for to in ["1800000000", "2159999999"] {
        let steps = format!(r#"{{"from_us": "1440000000", "to_us": "{to}", "every_us": "360000000"}}"#);
        assert_eq!(plan(&run(&with(&steps), 0)), expected, "{to}");
    }
    for (from, to, every) in [("0", "1", "0"), ("1", "0", "1"), ("0", "512", "1"), ("0", "1", "-1")] {
        let steps = format!(r#"{{"from_us": "{from}", "to_us": "{to}", "every_us": "{every}"}}"#);
        assert!(run(&with(&steps), 2).get("data").unwrap().encode().contains("batch_starts_us"), "{steps}");
    }
    run(&with(r#"{"from_us": "0", "to_us": "1"}"#), 2);
}
