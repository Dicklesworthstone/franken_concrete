//! `fconc mill hours` and `fconc mill year` against `crates/fconc-world/reference/mill_hours.py`, which does the same
//! with other code (plan §44.54, BD-141).

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const HOURS: &str = include_str!("../../../fixtures/mill/hours.json");
const ANSWERS: &str = include_str!("../../../fixtures/twin/mill_answers.json");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mill").join(name)
}

fn saved(case: &str, text: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mill-hours-{case}.json"));
    std::fs::write(&path, text).unwrap();
    path
}

fn fconc(args: &[&str], exit: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(exit), "{args:?}: {said}");
    fconc_wire::decode::decode_envelope(said.trim()).unwrap();
    Json::parse(said.trim()).unwrap()
}

fn hours(file: &Path, exit: i32) -> Json {
    fconc(&["mill", "hours", "--input", file.to_str().unwrap()], exit)
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} in {}", value.encode())))
}

fn rows(value: &Json) -> &[Json] {
    let Json::Arr(rows) = value else { panic!("a list: {}", value.encode()) };
    rows
}

fn text(value: &Json) -> &str {
    let Json::Str(text) = value else { panic!("a text: {}", value.encode()) };
    text
}

fn number(value: &Json) -> f64 {
    text(value).parse().unwrap()
}

/// What the reference says about supplied files, one answer for each.
fn reference(files: &[PathBuf]) -> Vec<Json> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../fconc-world/reference/mill_hours.py");
    let out = Command::new("python3").args(["-I", "-B", script]).args(files).output().unwrap();
    assert!(out.status.success(), "mill_hours.py: {}", String::from_utf8_lossy(&out.stderr));
    let answers: Vec<Json> =
        String::from_utf8(out.stdout).unwrap().lines().map(|line| Json::parse(line).unwrap()).collect();
    assert_eq!(answers.len(), files.len());
    answers
}

fn same(file: &Path, expected: &Json) {
    let answer = hours(file, 0);
    let Json::Obj(fields) = expected else { panic!("an object") };
    assert_eq!(fields.len(), 7);
    for (name, value) in fields {
        assert_eq!(at(&answer, &["data", name]), value, "{} in {}", name, file.display());
    }
}

/// A file with other numbers each time, as a small generator gives them.
fn made(seed: u64) -> String {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut next = |low: i64, high: i64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        low + i64::try_from(state >> 33).unwrap() % (high - low + 1)
    };
    let holds = next(300, 9000);
    let count = next(1, 96);
    let hours: Vec<String> = (0..count)
        .map(|hour| {
            let price = next(-9000, 30_000);
            let sign = if price < 0 { "-" } else { "" };
            let stand = if next(0, 9) == 0 { ", \"must_stand\": true" } else { "" };
            format!(
                "{{\"starts\": \"h{hour}\", \"price_usd_per_mwh\": \"{sign}{}.{:02}\", \"drawn_tons\": \"{}.{}\"{stand}}}",
                price.abs() / 100,
                price.abs() % 100,
                next(0, 160),
                next(0, 9),
            )
        })
        .collect();
    format!(
        "{{\"schema\": \"fconc.mill.hours.v1\", \"mill\": {{\"tons_per_hour\": \"{}.5\", \"power_kw\": \"{}\", \"start_usd\": \"{}\", \"runs_now\": {}}}, \"silo\": {{\"holds_tons\": \"{holds}\", \"in_it_tons\": \"{}\", \"keep_tons\": \"{}\"}}, \"hours\": [{}]}}",
        next(60, 250),
        next(500, 9000),
        next(0, 2) * next(0, 700),
        next(0, 1) == 1,
        next(0, holds),
        next(0, holds / 2),
        hours.join(", "),
    )
}

#[test]
fn the_examples_and_random_files_get_the_answer_of_the_reference() {
    let mut files = vec![fixture("hours.json"), fixture("hours_repair.json")];
    files.extend((1..=40).map(|seed| saved(&format!("random-{seed}"), &made(seed))));
    for (file, expected) in files.iter().zip(reference(&files)) {
        same(file, &expected);
    }
}

#[test]
fn the_years_get_the_answers_of_the_reference() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(rows(&answers).len(), 3);
    for answer in rows(&answers) {
        let asked: Vec<&str> = rows(at(answer, &["args"])).iter().map(text).collect();
        let said = fconc(&[&["mill", "year"][..], &asked].concat(), 0);
        assert_eq!(at(&said, &["data", "told"]), at(answer, &["data"]), "{asked:?}");
    }
}

#[test]
fn a_year_says_that_it_is_worked_out_and_not_seen() {
    let said = fconc(&["mill", "year"], 0);
    assert_eq!(at(&said, &["epistemic", "decision_grade"]), &Json::Bool(false));
    assert_eq!(at(&said, &["epistemic", "origins"]), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(rows(at(&said, &["data", "by_year"])).len(), 8);
    // The prices themselves are too many to be printed.
    assert!(at(&said, &["data"]).get("days").is_none());
}

#[test]
fn a_mill_that_cannot_keep_up_is_told_so() {
    let short = HOURS.replace("\"tons_per_hour\": \"130\"", "\"tons_per_hour\": \"20\"");
    assert_ne!(short, HOURS);
    let said = hours(&saved("short", &short), 0);
    assert_eq!(text(at(&said, &["data", "busy_percent"])), "100");
    assert!(number(at(&said, &["data", "plan", "hours_below_keep"])) > 0.0);
    let empty = short.replace("\"in_it_tons\": \"3600\"", "\"in_it_tons\": \"400\"");
    assert_ne!(empty, short);
    let said = hours(&saved("empty", &empty), 0);
    assert!(text(at(&said, &["data", "runs_empty_at"])).starts_with("2026-04-21T"));
    assert!(number(at(&said, &["data", "plan", "least_tons"])) < 0.0);
}

#[test]
fn wrong_files_and_options_are_refused_in_plain_words() {
    for (case, from, to, exit, why) in [
        ("schema", "fconc.mill.hours.v1", "fconc.mill.hours.v2", 2, "schema must be fconc.mill.hours.v1"),
        ("full", "\"in_it_tons\": \"3600\"", "\"in_it_tons\": \"6001\"", 2, "must not be more than holds_tons"),
        ("field", "\"runs_now\": true", "\"runs\": true", 2, "Unknown field mill.runs"),
        ("cents", "\"29.99\"", "\"29.999\"", 2, "at most 2 decimals"),
        ("bare", "\"tons_per_hour\": \"130\"", "\"tons_per_hour\": 130", 3, "exact decimal string"),
        ("word", "\"runs_now\": true", "\"runs_now\": \"yes\"", 2, "runs_now is true or false"),
    ] {
        let wrong = HOURS.replacen(from, to, 1);
        assert_ne!(wrong, HOURS, "{case}");
        let said = hours(&saved(case, &wrong), exit).encode();
        assert!(said.contains(why), "{case}: {said}");
    }
    let none = format!("{}\"hours\": []}}", HOURS.split("\"hours\": [").next().unwrap());
    assert!(hours(&saved("none", &none), 2).encode().contains("1 to 168 rows"));
    for (args, exit) in [
        (["--area", "west"], 2),
        (["--busy-percent", "96"], 2),
        (["--busy-percent", "7.5"], 3),
        (["--silo-days", "0"], 2),
        (["--price", "3"], 2),
    ] {
        fconc(&["mill", "year", args[0], args[1]], exit);
    }
}
