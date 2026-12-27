//! Public reporting continuation, complete sample order and persistent trend identities.

use fconc_core::gaterec::json::Json;
use std::path::PathBuf;
use std::process::Command;

const DAY: i128 = 86_400_000_000;
const DELAYED: &str = include_str!("../../../fixtures/quality/season_delayed_report.json");
const RUNOUT: &str = include_str!("../../../fixtures/quality/season_report_runout.json");

fn get<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}"))
}
fn field<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("object") };
    &mut fields.iter_mut().find(|(name, _)| name == key).unwrap().1
}
fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array") };
    values
}
fn array(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(values) = value else { panic!("array") };
    values
}
fn test<'a>(data: &'a Json, label: &str) -> &'a Json {
    items(get(data, "tests")).iter().find(|test| get(test, "test") == &Json::str(label)).unwrap()
}
fn invoke(name: &str, source: &str, exit: i32) -> Json {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("quality-season-{name}.json"));
    std::fs::write(&path, source).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["quality", "season", "--input"]).arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(exit), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let source = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(&source).unwrap();
    Json::parse(&source).unwrap()
}
fn run(name: &str, value: &Json, exit: i32) -> Json {
    invoke(name, &value.encode(), exit)
}
fn refusal(value: &Json, code: u16) {
    assert!(get(value, "refusal").encode().contains(&format!("FCONC-REF-{code}")), "{}", value.encode());
}
fn without_digest(data: &Json) -> Json {
    let Json::Obj(values) = data else { panic!("object") };
    Json::Obj(values.iter().filter(|(key, _)| key != "input_digest").cloned().collect())
}

#[test]
fn an_unreported_middle_test_blocks_its_windows_without_hiding_later_individual_results() {
    let result = invoke("delayed", DELAYED, 0);
    assert_eq!(result, invoke("delayed", DELAYED, 0));
    let data = get(&result, "data");
    assert_eq!(get(data, "schema"), &Json::str("FMT-QUALITY-SEASON-OUT-1"));
    assert_eq!(get(data, "status"), &Json::str("ReportRunOut"));
    assert_eq!(get(data, "report_horizon_us"), &Json::Str((17 * DAY).to_string()));
    assert_eq!(items(get(data, "tests")).len(), 7);
    assert_eq!(get(test(data, "test-4"), "report_status"), &Json::str("Pending"));
    assert_eq!(get(test(data, "test-4"), "report"), &Json::Null);
    assert_eq!(get(test(data, "test-4"), "available_at_us"), &Json::Null);
    for name in ["test-4", "test-5", "test-6"] {
        assert_eq!(get(get(test(data, name), "rolling"), "status"), &Json::str("Pending"));
    }
    for name in ["test-5", "test-6"] {
        assert_eq!(get(get(test(data, name), "criterion"), "individual_meets_threshold"), &Json::Bool(true));
        assert_eq!(get(get(test(data, name), "criterion"), "three_test_mean_psi"), &Json::Null);
    }
    let cases = items(get(data, "cases"));
    assert_eq!(cases.len(), 2);
    assert!(cases.iter().all(|case| get(case, "kind") == &Json::str("StrengthTrendNonconformance")));
    assert!(cases.iter().all(|case| items(get(case, "windows")).len() == 1));
    assert!(items(get(data, "case_aliases")).is_empty());
    assert_eq!(get(get(&result, "epistemic"), "decision_grade"), &Json::Bool(false));
}

#[test]
fn late_bridging_windows_merge_cases_after_the_season_and_preserve_the_oldest_identity() {
    let before = invoke("before-merge", DELAYED, 0);
    let after = invoke("after-merge", RUNOUT, 0);
    let before = get(&before, "data");
    let after = get(&after, "data");
    assert_eq!(get(after, "status"), &Json::str("ReportsComplete"));
    let previous = items(get(before, "cases"));
    let cases = items(get(after, "cases"));
    assert_eq!(cases.len(), 1);
    assert_eq!(get(&cases[0], "case_id"), get(&previous[0], "case_id"));
    assert_eq!(items(get(&cases[0], "windows")).len(), 5);
    assert_eq!(items(get(&cases[0], "tests")).len(), 7);
    let aliases = items(get(after, "case_aliases"));
    assert_eq!(aliases.len(), 1);
    assert_eq!(get(&aliases[0], "retired"), get(&previous[1], "case_id"));
    assert_eq!(get(&aliases[0], "survivor"), get(&previous[0], "case_id"));
    assert_eq!(get(&aliases[0], "at_us"), &Json::Str((17 * DAY).to_string()));
    assert_eq!(get(test(after, "test-4"), "reported_beyond_lag"), &Json::Bool(true));
    assert_eq!(get(&cases[0], "closed"), &Json::Bool(false));
    let obligations = items(get(&cases[0], "initial_obligations"));
    assert_eq!(obligations.len(), 1);
    assert_eq!(get(&obligations[0], "branch"), &Json::str("ProcessCorrection"));
    assert_eq!(get(&obligations[0], "state"), &Json::str("Pending"));
    assert_eq!(items(get(after, "case_events")).len(), 5);
}

#[test]
fn an_overdue_report_stays_outstanding_instead_of_becoming_a_pass_or_a_forced_closure() {
    let mut input = Json::parse(DELAYED).unwrap();
    *field(&mut input, "as_of_us") = Json::Str((15 * DAY).to_string());
    let result = run("overdue", &input, 0);
    assert_eq!(get(test(get(&result, "data"), "test-4"), "report_status"), &Json::str("Overdue"));
    array(field(&mut input, "reports")).remove(3);
    *field(&mut input, "as_of_us") = Json::Str((100 * DAY).to_string());
    let result = run("never-arrived", &input, 0);
    let data = get(&result, "data");
    assert_eq!(get(data, "status"), &Json::str("ReportRunOut"));
    assert_eq!(get(test(data, "test-4"), "criterion"), &Json::Null);
    assert_eq!(items(get(data, "cases")).len(), 2);
}

#[test]
fn future_strength_and_future_arrival_do_not_change_the_observed_result() {
    let mut input = Json::parse(DELAYED).unwrap();
    let before = run("future-before", &input, 0);
    for specimen in array(field(&mut array(field(&mut input, "reports"))[3], "specimens")) {
        *field(specimen, "strength_psi") = Json::str("1000");
        *field(specimen, "reported_at_us") = Json::Str((24 * DAY).to_string());
    }
    let after = run("future-after", &input, 0);
    assert_ne!(get(get(&before, "data"), "input_digest"), get(get(&after, "data"), "input_digest"));
    assert_eq!(without_digest(get(&before, "data")), without_digest(get(&after, "data")));
}

#[test]
fn source_array_order_does_not_change_case_identity_or_sampling_sequence() {
    let mut input = Json::parse(RUNOUT).unwrap();
    let before = run("ordered", &input, 0);
    array(field(&mut input, "roster")).reverse();
    array(field(&mut input, "reports")).reverse();
    for row in array(field(&mut input, "roster")) {
        array(field(row, "assignments")).reverse();
    }
    for row in array(field(&mut input, "reports")) {
        array(field(row, "specimens")).reverse();
    }
    let after = run("reordered", &input, 0);
    assert_eq!(without_digest(get(&before, "data")), without_digest(get(&after, "data")));
}

#[test]
fn an_individual_deficiency_remains_separate_from_the_connected_trend_case() {
    let mut input = Json::parse(RUNOUT).unwrap();
    for specimen in array(field(&mut array(field(&mut input, "reports"))[6], "specimens")) {
        *field(specimen, "strength_psi") = Json::str("3499.9999");
    }
    let result = run("individual", &input, 0);
    let cases = items(get(get(&result, "data"), "cases"));
    assert_eq!(cases.len(), 2);
    let individual = cases.iter().find(|case| get(case, "kind") == &Json::str("IndividualTestDeficiency")).unwrap();
    assert_eq!(items(get(individual, "tests")), &[Json::str("test-7")]);
    assert!(
        items(get(individual, "initial_obligations"))
            .iter()
            .any(|node| get(node, "branch") == &Json::str("ValidityReview")
                && get(node, "applicability") == &Json::str("Mandatory"))
    );
}

#[test]
fn duplicate_replacement_unregistered_and_cross_test_specimens_are_refused() {
    for attack in 0..4 {
        let mut input = Json::parse(RUNOUT).unwrap();
        match attack {
            0 => {
                let row = get(&input, "reports").clone();
                let report = items(&row)[0].clone();
                array(field(&mut input, "reports")).push(report);
            }
            1 => *field(&mut array(field(&mut input, "reports"))[0], "test") = Json::str("unregistered"),
            2 => {
                let assignment = &mut array(field(&mut array(field(&mut input, "roster"))[1], "assignments"))[0];
                *field(assignment, "specimen") = Json::str("cylinder-1-1");
            }
            3 => {
                let result = &mut array(field(&mut array(field(&mut input, "reports"))[0], "specimens"))[0];
                *field(result, "specimen") = Json::str("unassigned-companion");
            }
            _ => unreachable!(),
        }
        let result = run(&format!("bad-roster-{attack}"), &input, 3);
        assert!(get(&result, "refusal") != &Json::Null);
    }
}

#[test]
fn exact_wire_numbers_duplicate_fields_and_unknown_shapes_fail_closed() {
    let mut input = Json::parse(DELAYED).unwrap();
    *field(&mut input, "as_of_us") = Json::Int(14 * DAY);
    refusal(&run("numeric-time", &input, 3), 175);
    let raw = DELAYED.replacen("\"schema\":", "\"as_of_us\":\"0\",\"schema\":", 1);
    refusal(&invoke("duplicate-key", &raw, 3), 175);
    let mut input = Json::parse(DELAYED).unwrap();
    let Json::Obj(fields) = &mut input else { unreachable!() };
    fields.push(("pretend_complete".into(), Json::Bool(true)));
    run("unknown-field", &input, 2);
}

#[test]
fn robot_docs_expose_the_actual_output_and_complete_input_contract() {
    let discover = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(0));
        Json::parse(std::str::from_utf8(&output.stdout).unwrap()).unwrap()
    };
    let result = invoke("discover-output", DELAYED, 0);
    let schema = discover(&["robot-docs", "schema", "FMT-QUALITY-SEASON-OUT-1"]);
    let Json::Obj(fields) = get(&result, "data") else { panic!("object") };
    let actual: Vec<_> = fields.iter().map(|(name, _)| Json::str(name)).collect();
    assert_eq!(items(get(get(&schema, "data"), "fields")), actual);
    let schema = discover(&["robot-docs", "schema", "FMT-QUALITY-SEASON-IN-1"]);
    for field in ["protocol", "roster", "reports", "as_of_us", "season_end_us"] {
        assert!(items(get(get(&schema, "data"), "fields")).contains(&Json::str(field)));
    }
    let help = discover(&["robot-docs", "quality", "season"]);
    assert!(get(&help, "data").encode().contains("unreported middle test"));
}
