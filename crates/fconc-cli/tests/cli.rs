//! Black-box checks of exact arithmetic, refusals, strict options and canonical JSON responses.
use fconc_core::gaterec::json::Json;
use std::process::Command;

struct Response {
    stdout: String,
    value: Json,
}

fn invoke(args: &[&str], expected_exit: i32) -> Response {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("could not run fconc {args:?}: {error}"));
    let stdout = String::from_utf8(output.stdout).expect("stdout must be UTF-8");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(expected_exit), "fconc {args:?}\nstdout: {stdout}\nstderr: {stderr}");
    let value = Json::parse(stdout.trim()).unwrap_or_else(|error| {
        panic!("fconc {args:?} did not emit one JSON response: {error:?}\nstdout: {stdout}\nstderr: {stderr}")
    });
    assert!(matches!(&value, Json::Obj(_)), "fconc {args:?} must emit an envelope object: {stdout}");
    assert_eq!(value.get("v"), Some(&Json::Int(1)));
    assert_eq!(value.get("exit"), Some(&Json::Int(i128::from(expected_exit))));
    assert_eq!(value.get("world").and_then(|world| world.get("effects_real")), Some(&Json::Bool(false)));
    assert_eq!(value.get("epistemic").and_then(|epistemic| epistemic.get("decision_grade")), Some(&Json::Bool(false)),);
    Response { stdout, value }
}
fn contains_string(response: &Response, expected: &str) -> bool {
    response.value.encode().contains(&Json::str(expected).encode())
}
fn assert_refusal(args: &[&str], code: u16, exit: i32) {
    let response = invoke(args, exit);
    let expected = format!("FCONC-REF-{code}");
    assert!(contains_string(&response, &expected), "expected {expected}: {}", response.stdout);
}
fn fcr_target(fc: &str, sd: &str, tests: &str, target: &str, exit: i32) -> Response {
    invoke(&["quality", "fcr", "--fc-psi", fc, "--sd-psi", sd, "--tests", tests, "--target-psi", target], exit)
}
fn evaluate(fc: &str, tests: &str, specimen: &str, age: &str, protocol_age: &str, exit: i32) -> Response {
    invoke(
        &[
            "quality",
            "evaluate",
            "--fc-psi",
            fc,
            "--tests",
            tests,
            "--specimen",
            specimen,
            "--age-days",
            age,
            "--protocol-age-days",
            protocol_age,
        ],
        exit,
    )
}

#[test]
fn documented_fcr_uses_exact_published_floors_and_record_factors() {
    for (fc, sd, tests, floor, just_below) in [
        ("4000", "412", "30", "4552.08", "4552.079999"),
        ("4000", "512", "30", "4692.96", "4692.959999"),
        ("6000", "512", "30", "6686.08", "6686.079999"),
        ("6000", "700", "30", "7031", "7030.999999"),
        ("4000", "512", "15", "4883.8336", "4883.83359999"),
        ("4000", "512", "20", "4788.3968", "4788.39679999"),
        ("4000", "512", "25", "4728.7488", "4728.74879999"),
    ] {
        fcr_target(fc, sd, tests, floor, 0);
        let refused = fcr_target(fc, sd, tests, just_below, 3);
        assert!(contains_string(&refused, "FCONC-REF-131"), "{}", refused.stdout);
    }
    assert_refusal(&["quality", "fcr", "--fc-psi", "4000", "--sd-psi", "512", "--tests", "16"], 115, 3);
    let refused = fcr_target("4000", "512", "30", "4686.08", 3);
    assert!(contains_string(&refused, "FCONC-REF-131"));
}

#[test]
fn no_record_is_explicit_and_respects_table_boundaries() {
    for (fc, floor, below) in [
        ("2999.99", "3999.99", "3999.989"),
        ("3000", "4200", "4199.999"),
        ("5000", "6200", "6199.999"),
        ("6000", "7300", "7299.999"),
    ] {
        invoke(&["quality", "fcr", "--fc-psi", fc, "--no-record", "--target-psi", floor], 0);
        assert_refusal(&["quality", "fcr", "--fc-psi", fc, "--no-record", "--target-psi", below], 131, 3);
    }
}

#[test]
fn low_strength_outcomes_are_successful_typed_results() {
    let boundary = evaluate("4000", "3500,3500;4000,4000;4500,4500", "6x12", "28", "28", 0);
    assert!(!contains_string(&boundary, "IndividualTestDeficiency"));
    assert!(!contains_string(&boundary, "StrengthTrendNonconformance"));
    let individual = evaluate("4000", "3499,3499", "6x12", "28", "28", 0);
    assert!(contains_string(&individual, "IndividualTestDeficiency"));
    assert!(!contains_string(&individual, "StrengthTrendNonconformance"));
    let trend = evaluate("4000", "3950,3950;3950,3950;3950,3950", "6x12", "28", "28", 0);
    assert!(contains_string(&trend, "StrengthTrendNonconformance"));
    assert!(!contains_string(&trend, "IndividualTestDeficiency"));
    let high_boundary = evaluate("6000", "5400,5400", "6x12", "28", "28", 0);
    assert!(!contains_string(&high_boundary, "IndividualTestDeficiency"));
    let high_low = evaluate("6000", "5399.9999,5399.9999", "6x12", "28", "28", 0);
    assert!(contains_string(&high_low, "IndividualTestDeficiency"));
}

#[test]
fn a_low_test_says_that_it_calls_for_steps_and_rejects_nothing() {
    // The words of plan §20.7.
    let words = "the code requires steps; the building official judges significance";
    for (tests, low) in
        [("3500,3500;4000,4000;4500,4500", false), ("3499,3499", true), ("3950,3950;3950,3950;3950,3950", true)]
    {
        let answer = evaluate("4000", tests, "6x12", "28", "28", 0);
        assert_eq!(contains_string(&answer, words), low, "{tests}");
    }
    // Only the last of the three closes a low average, so only its row has the words.
    let trend = evaluate("4000", "3950,3950;3950,3950;3950,3950", "6x12", "28", "28", 0);
    let Some(Json::Arr(rows)) = trend.value.get("data").and_then(|data| data.get("tests")) else {
        panic!("rows expected")
    };
    let said: Vec<_> = rows.iter().map(|row| row.get("what_it_means") == Some(&Json::str(words))).collect();
    assert_eq!(said, [false, false, true]);
}

#[test]
fn specimen_assembly_and_protocol_age_keep_their_refusal_codes() {
    let assembled = evaluate("4000", "3999,4000,4001", "4x8", "28", "28", 0);
    assert!(!contains_string(&assembled, "IndividualTestDeficiency"));
    let too_few = evaluate("4000", "4000,4000", "4x8", "28", "28", 3);
    assert!(contains_string(&too_few, "FCONC-REF-130"));
    let wrong_age = evaluate("4000", "4000,4000", "6x12", "28", "56", 3);
    assert!(contains_string(&wrong_age, "FCONC-REF-132"));
}

#[test]
fn unknown_duplicate_missing_and_incompatible_options_are_usage_errors() {
    let cases = [
        vec!["quality", "unknown"],
        vec!["triage", "unexpected-positional"],
        vec!["quality", "fcr", "--fc-psi"],
        vec!["quality", "fcr", "--fc-psi", "4000", "--sd-psi", "512", "--tests", "30", "--unknown", "1"],
        vec!["quality", "fcr", "--fc-psi", "4000", "--fc-psi", "5000", "--sd-psi", "512", "--tests", "30"],
        vec!["quality", "fcr", "--fc-psi", "4000", "--no-record", "--sd-psi", "512"],
        vec!["--json", "--json", "triage"],
        vec!["--world", "Sim", "triage", "--world", "Sim"],
        vec!["quality", "fcr", "--fc-psi=4000", "--sd-psi=512", "--tests=30", "--tests", "30"],
    ];
    for args in cases {
        invoke(&args, 2);
    }
}

#[test]
fn global_flags_work_before_inside_and_after_commands() {
    invoke(&["--json", "--world", "Sim", "quality", "fcr", "--fc-psi", "4000", "--sd-psi", "512", "--tests", "30"], 0);
    invoke(&["quality", "--json", "fcr", "--fc-psi", "4000", "--sd-psi", "512", "--tests", "30", "--world", "Sim"], 0);
    invoke(&["quality", "fcr", "--fc-psi=4000", "--sd-psi=512", "--tests=30", "--world=Sim"], 0);
    assert_refusal(
        &["--world", "Real", "quality", "fcr", "--fc-psi", "4000", "--sd-psi", "512", "--tests", "30"],
        320,
        2,
    );
    assert_refusal(
        &["quality", "fcr", "--fc-psi", "4000", "--sd-psi", "512", "--tests", "30", "--world", "Real"],
        320,
        2,
    );
}

#[test]
fn numeric_input_remains_exact_beyond_binary_float_integer_precision() {
    let refused = fcr_target("9007199254740993", "0", "30", "9007199254740992", 3);
    assert!(contains_string(&refused, "FCONC-REF-131"));
    fcr_target("9007199254740993", "0", "30", "9007199254740993", 0);
    assert_refusal(&["quality", "fcr", "--fc-psi", "4e3", "--sd-psi", "512", "--tests", "30"], 175, 3);
}

#[test]
fn information_verbs_emit_json_and_doctor_exposes_missing_integration() {
    for (args, exit) in [(vec!["triage"], 0), (vec!["capabilities"], 0), (vec!["robot-docs"], 0), (vec!["doctor"], 4)] {
        let response = invoke(&args, exit);
        if args == ["doctor"] {
            assert!(contains_string(&response, "not configured"), "{}", response.stdout);
        }
    }
    for code in ["131", "FCONC-REF-131"] {
        let response = invoke(&["refusal", "explain", code], 0);
        assert!(contains_string(&response, "FCONC-REF-131"));
    }
}

#[test]
fn repeated_identical_calculations_have_identical_envelope_bytes() {
    let args = ["quality", "fcr", "--fc-psi", "4000", "--sd-psi", "512", "--tests", "30"];
    assert_eq!(invoke(&args, 0).stdout, invoke(&args, 0).stdout);
}

#[test]
fn robot_docs_views_are_executable_and_refusal_explanation_does_not_refuse() {
    for args in [
        vec!["robot-docs", "guide"],
        vec!["robot-docs", "schema", "FMT-ENV-1"],
        vec!["robot-docs", "schema", "FMT-QUALITY-FCR-OUT-1"],
        vec!["robot-docs", "exit-codes"],
        vec!["robot-docs", "refusals"],
    ] {
        invoke(&args, 0);
    }
    invoke(&["robot-docs", "schema"], 2);
    invoke(&["robot-docs", "schema", "not-a-schema"], 2);
    let explanation = invoke(&["refusal", "explain", "315"], 0);
    assert_eq!(explanation.value.get("data").and_then(|data| data.get("exit")), Some(&Json::Int(9)));
    assert_eq!(explanation.value.get("effect_state").and_then(|state| state.get("state")), Some(&Json::str("none")),);
    // It says when the code is refused, in the registry's words.
    let withheld = invoke(&["refusal", "explain", "258"], 0);
    let meaning = withheld.value.get("data").and_then(|data| data.get("meaning"));
    assert_eq!(meaning, Some(&Json::str("suppressed or CBI cell written as Observed")));
}

#[test]
fn decimal_ages_and_tolerance_are_exact_at_the_boundary() {
    let args = [
        "quality",
        "evaluate",
        "--fc-psi",
        "4000",
        "--tests",
        "4000,4000",
        "--specimen",
        "6x12",
        "--age-days",
        "28.5",
        "--protocol-age-days",
        "28",
        "--tolerance-seconds",
    ];
    let mut boundary = args.to_vec();
    boundary.push("43200");
    invoke(&boundary, 0);
    let mut outside = args.to_vec();
    outside.push("43199");
    assert_refusal(&outside, 132, 3);
    let fractional_microsecond = evaluate("4000", "4000,4000", "6x12", "0.000000000001", "28", 3);
    assert!(contains_string(&fractional_microsecond, "FCONC-REF-173"));
    let overflow = evaluate("4000", "4000,4000", "6x12", "999999999", "28", 3);
    assert!(contains_string(&overflow, "FCONC-REF-169"));
}

#[test]
fn ticket_check_charges_release_latency_and_refuses_one_tick_over() {
    let mut args = [
        "load",
        "check",
        "--stage",
        "release",
        "--source",
        "purchaser",
        "--edition",
        "C94-21",
        "--valid-until-us",
        "86400000000",
        "--limit-min",
        "60",
        "--at-us",
        "3000000000",
        "--to-discharge-us",
        "540000000",
        "--latency-us",
        "60000000",
    ];
    let response = invoke(&args, 0);
    let data = response.value.get("data").unwrap();
    assert_eq!(data.get("physical_age_us"), Some(&Json::str("3600000000")));
    assert_eq!(data.get("remaining_us"), Some(&Json::str("0")));
    args[17] = "60000001";
    assert_refusal(&args, 101, 3);
}

#[test]
fn ticket_check_refuses_actual_discharge_past_a_revolution_only_limit() {
    let mut args = [
        "load",
        "check",
        "--stage",
        "discharge",
        "--source",
        "producer-set",
        "--edition",
        "C94-21",
        "--valid-until-us",
        "86400000000",
        "--limit-revs",
        "300",
        "--at-us",
        "4200000000",
        "--at-revs",
        "300",
    ];
    let response = invoke(&args, 0);
    let data = response.value.get("data").unwrap();
    assert_eq!(data.get("remaining_us"), Some(&Json::Null));
    assert_eq!(data.get("remaining_revolutions"), Some(&Json::str("0")));
    args[15] = "301";
    assert_refusal(&args, 102, 3);
}

#[test]
fn evidence_algebra_explains_ceilings_without_admitting_user_declared_sources() {
    for (transform, inputs, expected) in [
        ("arithmetic", "Measured,Measured", "Derived"),
        ("exact-conversion", "Measured", "Measured"),
        ("copy", "Assertion", "Assertion"),
        ("copy", "ModelledUncalibrated,Transferred", "Assumed"),
        ("copy", "Elicited,Transferred", "Assumed"),
        ("model-calibrated", "Measured,Derived", "ModelledCalibrated"),
        ("model-uncalibrated", "Derived", "ModelledUncalibrated"),
        ("extraction", "Measured", "Assertion"),
        ("arithmetic", "Assumed,Measured", "Assumed"),
    ] {
        let response = invoke(&["evidence", "derive", "--transform", transform, "--inputs", inputs], 0);
        let data = response.value.get("data").unwrap();
        assert_eq!(data.get("output_class"), Some(&Json::str(expected)));
        assert_eq!(data.get("scope"), Some(&Json::str("HypotheticalEvidence")));
        let epistemic = response.value.get("epistemic").unwrap();
        assert_eq!(epistemic.get("weakest_class"), Some(&Json::str("Assumed")));
        assert_eq!(epistemic.get("origins"), Some(&Json::Arr(vec![Json::str("Synthetic")])));
        assert_eq!(epistemic.get("decision_grade"), Some(&Json::Bool(false)));
    }
    for (transform, inputs) in
        [("observe", "Measured"), ("copy", "measured"), ("copy", "Measured,"), ("copy", "Modelled"), ("arithmetic", "")]
    {
        invoke(&["evidence", "derive", "--transform", transform, "--inputs", inputs], 2);
    }
    invoke(&["robot-docs", "schema", "FMT-EVIDENCE-DERIVE-OUT-1"], 0);
}

#[test]
fn forecast_lanes_exposes_the_verified_build_snapshot() {
    let response = invoke(&["forecast", "lanes", "--json"], 0);
    let data = response.value.get("data").unwrap();
    let archived = include_str!("../../../archive/forecasts/lanes.json");
    assert_eq!(data, &Json::parse(archived).unwrap());
    assert_eq!(response.value.get("anchor").unwrap().get("as_of"), data.get("last_evidence_us"));
    assert_eq!(response.value.get("world").unwrap().get("clock").unwrap().get("now"), data.get("last_evidence_us"));
    assert_eq!(
        response.value.get("epistemic").unwrap().get("origins"),
        Some(&Json::Arr(vec![Json::str("ObservedPublic")]))
    );
    let Json::Arr(lanes) = data.get("lanes").unwrap() else { panic!("expected lane list") };
    assert_eq!(lanes.len(), 11);
    assert_eq!(lanes[0].get("lane"), Some(&Json::str("RL-CON-01")));
    assert_eq!(lanes[8].get("lane"), Some(&Json::str("RL-CON-BID-01")));
    assert_eq!(lanes[8].get("role"), Some(&Json::str("experimental")));
    let sealed = lanes[8].get("day1").unwrap().get("record").unwrap();
    assert_eq!(sealed.get("witness_status"), Some(&Json::str("Witnessed")));
    assert_eq!(sealed.get("registration").unwrap().get("alpha_i"), Some(&Json::str("1/120")));
    // The second registrations on RL-CON-01 and -02 spend a third of the first ones' error.
    for (lane, name) in lanes[9..].iter().zip(["RL-CON-01-WX", "RL-CON-02-WX"]) {
        assert_eq!(lane.get("lane"), Some(&Json::str(name)));
        assert_eq!(lane.get("role"), Some(&Json::str("second_registration")));
        let test = lane.get("day1").unwrap().get("record").unwrap().get("registration").unwrap();
        assert_eq!(test.get("alpha_i"), Some(&Json::str("1/360")));
        assert_eq!(test.get("alpha_ledger_index"), Some(&Json::Int(2)));
    }
    for lane in &lanes[..3] {
        let day1 = lane.get("day1").unwrap();
        let record = day1.get("record").unwrap();
        let design = record.get("registration").unwrap();
        assert_eq!(record.get("witness_status"), Some(&Json::str("Witnessed")));
        assert_eq!(design.get("test"), Some(&Json::str("DM-HAC")));
        assert_eq!(design.get("power_shortfall"), Some(&Json::Bool(true)));
        let amendment = day1.get("amendment").unwrap();
        assert_eq!(amendment.get("witness_status"), Some(&Json::str("Witnessed")));
        assert_eq!(amendment.get("registration").unwrap().get("amends"), record.get("sha256"));
    }
    let msha = lanes[7].get("day1").unwrap().get("record").unwrap().get("registration").unwrap();
    assert_eq!(msha.get("claim"), Some(&Json::str("NoSkillClaim")));
    let guide = invoke(&["robot-docs", "schema", "FMT-FORECAST-LANES-OUT-1"], 0);
    assert!(contains_string(&guide, "forecast lanes"));
    invoke(&["forecast", "lanes", "--unexpected"], 2);
    assert_refusal(&["--world", "Real", "forecast", "lanes"], 320, 2);
}

#[test]
fn compiled_forecast_inventory_reproduces_from_pinned_source_records() {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/week1/forecast_lanes.py");
    let status = Command::new("python3").arg("-I").arg(script).arg("--check").status().unwrap();
    assert!(status.success(), "rebuild the lane inventory after verifying tape or witness changes");
}
