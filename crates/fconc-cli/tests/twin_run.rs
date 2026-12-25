//! `fconc twin run` against the answers that `tools/twin/run_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/run_answers.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "run"]).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{raw}");
    Json::parse(raw.trim()).unwrap()
}

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

fn numbers(value: &Json) -> Vec<i64> {
    items(value).iter().map(|n| text(n).parse().unwrap()).collect()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 7);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (run(&args, 0), field(field(answer, "data"), "run"));
        let mine = field(field(&response, "data"), "run");
        // Piece by piece, so that a difference is easy to read.
        for key in ["start", "known", "beside", "too_full", "demand", "kilns", "imports", "clinker", "really", "years"]
        {
            assert_eq!(field(mine, key), field(expected, key), "{args:?} {key}");
        }
        for (mine, other) in items(field(mine, "districts")).iter().zip(items(field(expected, "districts"))) {
            assert_eq!(mine, other, "{args:?}");
        }
        assert_eq!(mine, expected, "{args:?}");
    }
}

#[test]
fn every_start_in_the_list_can_be_asked_for() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let starts: Vec<&str> = items(field(data, "starts")).iter().map(text).collect();
    assert_eq!((starts.len(), starts[0], starts[20]), (21, "2006", "2026"));
    assert_eq!(text(field(field(data, "run"), "start")), "2026-09");
    for start in starts {
        let response = run(&["--start", start], 0);
        let run = field(field(&response, "data"), "run");
        let first = format!("{start}-01");
        assert_eq!((text(field(run, "start")), text(&items(field(run, "months"))[0])), (&*first, &*first));
        // Never the numbers that were fitted on the year itself, if it is one of those that were judged.
        let of: Vec<i64> = numbers(field(run, "fitted_on"));
        let year: i64 = start.parse().unwrap();
        let judged = (2006..=2014).contains(&year) || (2016..=2024).contains(&year);
        assert_eq!(judged, !(of[0]..=of[1]).contains(&year) && year < 2025, "{start}: {of:?}");
    }
    assert_eq!((items(field(data, "areas")).len(), items(field(data, "districts")).len()), (55, 18));
}

#[test]
fn districts_add_up_and_ports_give_way_more_than_kilns() {
    let of = |args: &[&str]| {
        let response = run(args, 0);
        field(field(&response, "data"), "run").clone()
    };
    let (plain, less) = (of(&[]), of(&["--percent", "-20"]));
    for run in [&plain, &less] {
        for (whole, part) in [("kilns", "sold"), ("clinker", "clinker")] {
            let rows: Vec<Vec<i64>> =
                items(field(run, "districts")).iter().map(|row| numbers(field(row, part))).collect();
            let sums: Vec<i64> = (0..24).map(|k| rows.iter().map(|row| row[k]).sum()).collect();
            assert_eq!(sums, numbers(field(run, whole)));
        }
    }
    let sum = |run: &Json, key: &str| numbers(field(run, key)).iter().sum::<i64>();
    let left = |key: &str| 1000 * sum(&less, key) / sum(&plain, key);
    assert!(left("imports") < left("kilns") && left("kilns") < left("clinker") && left("clinker") < 1000);
    assert!((799..=800).contains(&left("demand")));
}

#[test]
fn what_it_cannot_answer_is_a_usage_error() {
    for (args, words) in [
        (vec!["--start", "2005"], "from 2006 to 2026"),
        (vec!["--start", "2027"], "from 2006 to 2026"),
        (vec!["--start", "2008-01"], "from 2006 to 2026"),
        (vec!["--start", "2026-09"], "from 2006 to 2026"),
        (vec!["--percent", "0"], "from -50 to 50"),
        (vec!["--percent", "51"], "from -50 to 50"),
        (vec!["--percent", "+5"], "from -50 to 50"),
        (vec!["--percent", "05"], "from -50 to 50"),
        (vec!["--area", "Florida"], "--area goes with --percent"),
        (vec!["--percent", "5", "--area", "Hawaii"], "No area is called"),
        (vec!["--year", "2009"], "Unknown option"),
    ] {
        let response = run(&args, 2);
        assert!(text(field(field(&response, "data"), "error")).contains(words), "{args:?}: {}", response.encode());
    }
}

#[test]
fn a_run_is_labelled_as_worked_out_and_not_as_seen() {
    for args in [&[][..], &["--start", "2008"], &["--percent", "-20"]] {
        let response = run(args, 0);
        assert_eq!(field(field(&response, "anchor"), "as_of"), field(field(&response, "data"), "last_evidence_us"));
        let epistemic = field(&response, "epistemic");
        assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
        assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    }
}
