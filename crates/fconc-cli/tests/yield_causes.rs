//! `fconc yield causes` against the plants and answers of `tools/batch/causes.py`, which is other code (plan §12.3).
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const OPEN: &str = include_str!("../../../fixtures/batch/causes.json");
const SETTLED: &str = include_str!("../../../fixtures/batch/causes_settled.json");
const ANSWERS: &str = include_str!("../../../fixtures/batch/causes_answer.json");
const DRAWN: &str = include_str!("../../../fixtures/batch/causes_drawn.json");

fn run(case: &str, input: &str, exit: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("yield-causes-{case}.json"));
    std::fs::write(&path, input).unwrap();
    let out =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["yield", "causes", "--input"]).arg(path).output().unwrap();
    assert_eq!(out.status.code(), Some(exit), "{case}: {}", String::from_utf8_lossy(&out.stdout));
    Json::parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap()
}

fn field<'a>(row: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(row, |at, key| at.get(key).unwrap_or_else(|| panic!("{path:?}")))
}

fn rows(value: &Json) -> &[Json] {
    let Json::Arr(rows) = value else { panic!("a list") };
    rows
}

/// Every field of the other implementation's answer, number by number. Returns how many it compared.
fn same(case: &str, ours: &Json, theirs: &Json) -> usize {
    let Json::Obj(fields) = theirs else { panic!("an answer") };
    let mut compared = 0;
    for (key, value) in fields {
        if key == "causes" {
            let Json::Obj(states) = value else { panic!("states") };
            let told = rows(field(ours, &["causes"]));
            assert_eq!(told.len(), states.len());
            for ((cause, state), row) in states.iter().zip(told) {
                assert_eq!((field(row, &["cause"]), field(row, &["state"])), (&Json::str(cause), state), "{case}");
            }
            compared += states.len();
        } else {
            assert_eq!(field(ours, &[key]).encode(), value.encode(), "{case}: {key}");
            compared += 1;
        }
    }
    compared
}

fn state<'a>(data: &'a Json, cause: &str) -> &'a Json {
    let row = rows(field(data, &["causes"])).iter().find(|row| row.get("cause") == Some(&Json::str(cause)));
    field(row.unwrap(), &["state"])
}

#[test]
fn every_planted_fault_gets_the_same_answer_from_both_implementations() {
    let drawn = Json::parse(DRAWN).unwrap();
    assert_eq!(rows(&drawn).len(), 21);
    let mut compared = 0;
    for (at, row) in rows(&drawn).iter().enumerate() {
        let Json::Str(case) = field(row, &["planted"]) else { panic!("a name") };
        let answer = run(&format!("drawn-{at}"), &field(row, &["input"]).encode(), 0);
        compared += same(case, field(&answer, &["data"]), field(row, &["answer"]));
    }
    assert_eq!(compared, 21 * 15);
}

/// One plant of 43 readings. Its scale shows 0.7% too little, its batcher asks for 0.4% more than the designs, and one
/// load in two gets 1.4 gallons a cubic yard on the site that no ticket names.
#[test]
fn the_story_stays_open_until_the_scale_is_tested_and_the_meters_are_read() {
    let answers = Json::parse(ANSWERS).unwrap();
    let open = run("open", OPEN, 0);
    let open = field(&open, &["data"]);
    same("open", open, &rows(&answers)[0]);
    assert_eq!(field(open, &["with_batching", "seen"]), &Json::str("Below"));
    for cause in ["scale", "deliveries_or_losses", "dosing"] {
        assert_eq!(state(open, cause), &Json::str("Indeterminate"), "{cause}");
    }
    assert_eq!(state(open, "field_water"), &Json::str("NotSeen"));

    let settled = run("settled", SETTLED, 0);
    let settled = field(&settled, &["data"]);
    same("settled", settled, &rows(&answers)[1]);
    for cause in ["scale", "dosing", "field_water"] {
        assert_eq!(state(settled, cause), &Json::str("Shown"), "{cause}");
    }
    assert_eq!(state(settled, "deliveries_or_losses"), &Json::str("NotSeen"));
    // The tests name the causes. They change nothing in what the readings say.
    for part in ["totals", "readings", "with_batching", "with_stock"] {
        assert_eq!(field(open, &[part]), field(settled, &[part]), "{part}");
    }
}

#[test]
fn a_file_with_a_mistake_is_refused_with_the_reason() {
    for (case, input, exit, says) in [
        (
            "weights",
            SETTLED.replace("\"test_weights_lb\": \"1000\"", "\"test_weights_lb\": \"900\""),
            3,
            "FCONC-REF-110",
        ),
        (
            "elsewhen",
            SETTLED.replace("\"day\": \"2026-09-08\",\n  \"evidence\"", "\"day\": \"2026-08-08\",\n  \"evidence\""),
            3,
            "FCONC-REF-171",
        ),
        (
            "adjusted",
            SETTLED.replace("\"adjusted_in_period\": false", "\"adjusted_in_period\": true"),
            3,
            "end the file on that day",
        ),
        ("undeclared", SETTLED.replace("  \"adjusted_in_period\": false,\n", ""), 2, "adjusted_in_period"),
        (
            "meter",
            SETTLED.replacen(",\n   \"metered_error_gal_per_yd3\": \"0.1\"", "", 1),
            2,
            "metered_error_gal_per_yd3",
        ),
        ("number", OPEN.replacen("\"stock_lb\": \"224899\"", "\"stock_lb\": 224899", 1), 3, "FCONC-REF-175"),
        ("too-much", OPEN.replacen("\"stock_lb\": \"224899\"", "\"stock_lb\": \"22489900\"", 1), 3, "FCONC-REF-190"),
        ("no-day", OPEN.replacen("\"day\": \"2026-09-02\"", "\"day\": \"2026-09-31\"", 1), 2, "a day of the calendar"),
        ("schema", OPEN.replace("fconc.yield.causes.v1", "fconc.yield.causes.v2"), 2, "expected fconc.yield.causes.v1"),
        ("unknown", OPEN.replacen("\"silo\":", "\"tank\":", 1), 2, "Unknown field input.tank"),
        (
            "first",
            OPEN.replacen("\"stock_lb\": \"224899\"", "\"stock_lb\": \"224899\",\n   \"batched_lb\": \"1\"", 1),
            2,
            "Unknown field readings[0].batched_lb",
        ),
        ("price", SETTLED.replace("\"cement_usd_per_ton\": \"150\"", "\"cement_usd_per_ton\": \"0\""), 2, "above 0"),
    ] {
        assert!(input != OPEN && input != SETTLED, "{case} changes nothing");
        let answer = run(case, &input, exit).encode();
        assert!(answer.contains(says), "{case}: {answer}");
    }
}
