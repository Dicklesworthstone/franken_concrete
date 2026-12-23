//! Black-box paired replay tests: exact scores, full denominators, strict input and no skill upgrade.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
const FIXTURE: &str = include_str!("../../../fixtures/forecast/paired_replay.json");

fn fixture() -> Json {
    Json::parse(FIXTURE).unwrap()
}

fn member<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    if path.is_empty() {
        return value;
    }
    let next = match value {
        Json::Obj(fields) => &fields.iter().find(|(key, _)| key == path[0]).unwrap().1,
        Json::Arr(values) => &values[path[0].parse::<usize>().unwrap()],
        _ => panic!("cannot descend into {value:?}"),
    };
    member(next, &path[1..])
}

fn set(value: &mut Json, path: &[&str], replacement: Json) {
    if path.is_empty() {
        *value = replacement;
        return;
    }
    let next = match value {
        Json::Obj(fields) => &mut fields.iter_mut().find(|(key, _)| key == path[0]).unwrap().1,
        Json::Arr(values) => &mut values[path[0].parse::<usize>().unwrap()],
        _ => panic!("cannot descend into {value:?}"),
    };
    set(next, &path[1..], replacement);
}

struct Scenario {
    directory: PathBuf,
    path: PathBuf,
    source: String,
}

impl Scenario {
    fn raw(source: String) -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fconc-forecast-replay-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("scenario.json");
        std::fs::write(&path, &source).unwrap();
        Self { directory, path, source }
    }

    fn new(input: Json) -> Self {
        Self::raw(input.encode())
    }

    fn run(&self, exit: i32) -> Json {
        let response = run(&self.path, &[], exit);
        assert_eq!(std::fs::read_to_string(&self.path).unwrap(), self.source, "replay changed its input");
        let names =
            std::fs::read_dir(&self.directory).unwrap().map(|entry| entry.unwrap().file_name()).collect::<Vec<_>>();
        assert_eq!(names, vec![std::ffi::OsString::from("scenario.json")], "replay wrote state");
        response
    }
}

impl Drop for Scenario {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn run(path: &Path, extra: &[&str], expected_exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .args(["forecast", "replay", "--input"])
        .arg(path)
        .args(extra)
        .current_dir(std::env::temp_dir())
        .output()
        .expect("run paired forecast replay");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(expected_exit), "{stdout}\n{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let response = Json::parse(stdout.trim()).unwrap();
    assert_eq!(response.get("exit"), Some(&Json::Int(i128::from(expected_exit))));
    assert_eq!(member(&response, &["world", "effects_real"]), &Json::Bool(false));
    assert_eq!(member(&response, &["epistemic", "decision_grade"]), &Json::Bool(false));
    assert_eq!(member(&response, &["epistemic", "weakest_class"]), &Json::str("Assumed"));
    assert_eq!(NoClaimFlags::verify(member(&response, &["epistemic", "no_claim"])), Ok(NoClaimFlags));
    assert_eq!(response.get("receipts"), Some(&Json::Arr(vec![])));
    for name in NoClaimFlags::NAMES {
        assert_eq!(stdout.matches(name).count(), 1, "duplicated claim-limit field {name}");
    }
    response
}

fn exact(value: &Json, numerator: &str, denominator: &str) {
    exact_in("index_points", value, numerator, denominator);
}

fn exact_in(unit: &str, value: &Json, numerator: &str, denominator: &str) {
    assert_eq!(value.get("numerator"), Some(&Json::str(numerator)));
    assert_eq!(value.get("denominator"), Some(&Json::str(denominator)));
    assert_eq!(value.get("unit"), Some(&Json::str(unit)));
}

fn refused(input: Json, number: u16) {
    let response = Scenario::new(input).run(if number == 222 { 8 } else { 3 });
    assert_eq!(member(&response, &["refusal", "code"]), &Json::str(&format!("FCONC-REF-{number}")));
}

#[test]
fn fixture_replays_exact_pairs_and_incomplete_periods_without_counted_skill() {
    let input = fixture();
    let scenario = Scenario::new(input.clone());
    let response = scenario.run(0);
    let data = member(&response, &["data"]);
    assert_eq!(response.get("verb"), Some(&Json::str("forecast replay")));
    assert_eq!(data.get("scope"), Some(&Json::str("ReplayOnly")));
    assert_eq!(data.get("provenance_status"), Some(&Json::str("SuppliedUnverified")));
    assert_eq!(data.get("input_digest"), Some(&Json::str(&hash_bytes(scenario.source.as_bytes()).to_hex())));
    assert_eq!(data.get("input_digest_algorithm"), Some(&Json::str("BLAKE3")));
    assert_eq!(data.get("skill_count"), Some(&Json::str("0")));
    assert_eq!(data.get("inference"), Some(&Json::str("NotPerformed")));
    assert_eq!(data.get("sample_unit"), Some(&Json::str("calendar_month")));
    for (key, value) in [
        ("expected_pairs", "4"),
        ("resolved_pairs", "3"),
        ("unresolved_pairs", "1"),
        ("registered_periods", "2"),
        ("complete_periods", "1"),
        ("incomplete_periods", "1"),
    ] {
        assert_eq!(data.get(key), Some(&Json::str(value)));
    }
    exact(member(data, &["rows", "0", "scores", "candidate_loss"]), "1", "5");
    exact(member(data, &["rows", "0", "scores", "baseline_minus_candidate"]), "-1", "5");
    exact(member(data, &["periods", "0", "complete_period_mean", "candidate_loss"]), "6", "5");
    exact(member(data, &["periods", "0", "complete_period_mean", "baseline_loss"]), "3", "2");
    exact(member(data, &["periods", "0", "complete_period_mean", "baseline_minus_candidate"]), "3", "10");
    assert_eq!(member(data, &["periods", "1", "unresolved_series"]), &Json::Arr(vec![Json::str("plant-b")]));
    exact(member(data, &["periods", "1", "resolved_subset_mean", "candidate_loss"]), "7", "10");
    assert_eq!(member(data, &["periods", "1", "complete_period_mean"]), &Json::Null);
    assert_eq!(member(data, &["rows", "3", "resolution"]), &Json::Null);
    assert_eq!(member(data, &["rows", "3", "scores"]), &Json::Null);
    assert_eq!(data.get("complete_panel_mean"), Some(&Json::Null));

    for index in 0..4 {
        for side in ["candidate", "baseline"] {
            for field in [
                "registration_sha256",
                "build_sha256",
                "author",
                "protocol",
                "target",
                "recorded_at_us",
                "information_cutoff_us",
                "input_available_at_us",
                "horizon_us",
            ] {
                assert_eq!(
                    member(data, &["rows", &index.to_string(), side, field]),
                    member(&input, &["pairs", &index.to_string(), side, field]),
                    "original metadata changed at row {index} {side}.{field}",
                );
            }
        }
    }
}

#[test]
fn the_first_real_batch_scores_as_the_settlement_tool_scored_it() {
    // Statistics Canada's ready-mix sales for October 2026: registered 2026-12-01, released 2026-12-14. The rows are
    // what `tools/week1/settle.py show rl-con-07-rmx 2026-10 --replay` prints, and the scores were worked by hand.
    let input = include_str!("../../../fixtures/forecast/ready_mix_2026_10.json");
    let response = Scenario::raw(input.to_owned()).run(0);
    let data = member(&response, &["data"]);
    // A change of logarithms has no unit.
    let exact = |value: &Json, numerator: &str, denominator: &str| exact_in("1", value, numerator, denominator);
    assert_eq!(data.get("resolved_pairs"), Some(&Json::str("3")));
    assert_eq!(data.get("unresolved_pairs"), Some(&Json::str("0")));
    assert_eq!(data.get("skill_count"), Some(&Json::str("0")));
    exact(member(data, &["rows", "0", "scores", "candidate_loss"]), "735674322941", "10000000000000");
    exact(member(data, &["rows", "0", "scores", "baseline_loss"]), "84071936601", "500000000000");
    exact(member(data, &["rows", "1", "scores", "baseline_minus_candidate"]), "-1897710638569", "10000000000000");
    exact(
        member(data, &["periods", "0", "complete_period_mean", "baseline_minus_candidate"]),
        "-36413701211",
        "10000000000000",
    );
}

#[test]
fn supplying_the_last_outcome_completes_the_declared_panel_but_still_counts_no_skill() {
    let mut input = fixture();
    let mut resolution = member(&input, &["pairs", "2", "resolution"]).clone();
    set(&mut resolution, &["target"], member(&input, &["pairs", "3", "candidate", "target"]).clone());
    set(&mut resolution, &["outcome"], Json::str("-2"));
    set(&mut input, &["pairs", "3", "resolution"], resolution);
    let response = Scenario::new(input).run(0);
    let data = member(&response, &["data"]);
    assert_eq!(data.get("resolved_pairs"), Some(&Json::str("4")));
    assert_eq!(data.get("complete_periods"), Some(&Json::str("2")));
    assert_eq!(data.get("skill_count"), Some(&Json::str("0")));
    exact(member(data, &["complete_panel_mean", "candidate_loss"]), "53", "40");
    exact(member(data, &["complete_panel_mean", "baseline_loss"]), "15", "8");
    exact(member(data, &["complete_panel_mean", "baseline_minus_candidate"]), "11", "20");
}

#[test]
fn revised_wrong_source_support_vintage_and_late_resolutions_refuse() {
    for (path, value, code) in [
        (vec!["pairs", "0", "resolution", "vintage_kind"], "Revised", 216),
        (vec!["pairs", "0", "resolution", "target", "source"], "synthetic://other", 216),
        (vec!["pairs", "0", "resolution", "target", "support"], "another population", 216),
        (vec!["pairs", "0", "resolution", "target", "vintage"], "revised", 216),
        (vec!["pairs", "0", "resolution", "published_at_us"], "19", 214),
        (vec!["pairs", "0", "resolution", "captured_at_us"], "29", 214),
        (vec!["pairs", "0", "candidate", "recorded_at_us"], "20", 214),
        (vec!["pairs", "0", "candidate", "input_available_at_us"], "11", 214),
        (vec!["pairs", "0", "candidate", "horizon_us"], "101", 214),
        (vec!["pairs", "0", "candidate", "protocol"], "candidate-v2", 245),
        (vec!["pairs", "0", "candidate", "quantiles", "0", "weight"], "2", 244),
    ] {
        let mut input = fixture();
        set(&mut input, &path, Json::str(value));
        refused(input, code);
    }
}

#[test]
fn deleting_unresolved_cells_or_reusing_original_digests_cannot_hide_missing_outcomes() {
    let mut input = fixture();
    let Json::Arr(mut pairs) = member(&input, &["pairs"]).clone() else { panic!() };
    pairs.pop();
    set(&mut input, &["pairs"], Json::Arr(pairs));
    refused(input, 214);
    let mut input = fixture();
    let reused = member(&input, &["pairs", "0", "candidate", "registration_sha256"]).clone();
    set(&mut input, &["pairs", "3", "candidate", "registration_sha256"], reused);
    refused(input, 222);
    let mut input = fixture();
    set(&mut input, &["expected_series"], Json::Arr(vec![Json::str("plant-a")]));
    refused(input, 216);
    let mut input = fixture();
    set(&mut input, &["expected_periods"], Json::Arr(vec![Json::str("2026-01")]));
    refused(input, 216);
}

#[test]
fn strict_input_rejects_provenance_upgrade_knobs_unknown_fields_and_missing_resolutions() {
    for key in ["counted", "verified", "world", "origin", "effects_real"] {
        let mut input = fixture();
        let Json::Obj(fields) = &mut input else { panic!() };
        fields.push((key.into(), Json::Bool(true)));
        Scenario::new(input).run(2);
    }
    let mut input = fixture();
    let Json::Obj(mut fields) = member(&input, &["pairs", "0", "candidate"]).clone() else { panic!() };
    fields.push(("counted".into(), Json::Bool(true)));
    set(&mut input, &["pairs", "0", "candidate"], Json::Obj(fields));
    Scenario::new(input).run(2);
    let mut input = fixture();
    let Json::Obj(mut fields) = member(&input, &["pairs", "3"]).clone() else { panic!() };
    fields.retain(|(key, _)| key != "resolution");
    set(&mut input, &["pairs", "3"], Json::Obj(fields));
    Scenario::new(input).run(2);
    let scenario = Scenario::new(fixture());
    run(&scenario.path, &["--verified"], 2);
    run(&scenario.path, &["--counted"], 2);
}

#[test]
fn exact_rational_objects_round_trip_and_noncanonical_numeric_inputs_refuse() {
    let mut input = fixture();
    set(
        &mut input,
        &["pairs", "0", "resolution", "outcome"],
        Json::obj(vec![("numerator", Json::str("1")), ("denominator", Json::str("3"))]),
    );
    let response = Scenario::new(input).run(0);
    exact(member(&response, &["data", "rows", "0", "resolution", "outcome"]), "1", "3");
    exact(member(&response, &["data", "rows", "0", "scores", "candidate_loss"]), "11", "30");
    for value in [
        Json::Int(1),
        Json::str("NaN"),
        Json::str("1e2"),
        Json::str("-0"),
        Json::obj(vec![("numerator", Json::str("2")), ("denominator", Json::str("6"))]),
        Json::obj(vec![("numerator", Json::str("1")), ("denominator", Json::str("-3"))]),
    ] {
        let mut input = fixture();
        set(&mut input, &["pairs", "0", "resolution", "outcome"], value);
        refused(input, 175);
    }
    let mut input = fixture();
    set(&mut input, &["pairs", "0", "candidate", "recorded_at_us"], Json::Int(10));
    refused(input, 175);
    let duplicate = FIXTURE.replacen("\"schema\":", "\"schema\":\"duplicate\",\"schema\":", 1);
    let response = Scenario::raw(duplicate).run(3);
    assert_eq!(member(&response, &["refusal", "code"]), &Json::str("FCONC-REF-175"));
}

#[test]
fn content_binding_changes_with_outcomes_and_original_registration_metadata() {
    let original = Scenario::new(fixture()).run(0);
    for (path, value) in [
        (vec!["pairs", "0", "resolution", "outcome"], "1"),
        (vec!["pairs", "0", "candidate", "author"], "another synthetic author"),
    ] {
        let mut input = fixture();
        set(&mut input, &path, Json::str(value));
        let changed = Scenario::new(input).run(0);
        assert_ne!(member(&original, &["data", "input_digest"]), member(&changed, &["data", "input_digest"]));
        assert_ne!(member(&original, &["anchor", "data_hash"]), member(&changed, &["anchor", "data_hash"]));
    }
}

#[test]
fn bounded_file_reader_refuses_directories_and_oversized_scenarios() {
    let scenario = Scenario::new(fixture());
    run(&scenario.directory, &[], 2);
    let too_large = Scenario::raw(" ".repeat(4 * 1024 * 1024 + 1));
    too_large.run(2);
}
