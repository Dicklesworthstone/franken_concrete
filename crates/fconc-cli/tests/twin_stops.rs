//! `fconc twin stops` against the answers that `tools/twin/stops_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/stops_answers.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "stops"]).args(args).output().unwrap();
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

fn number(value: &Json) -> i64 {
    text(value).parse().unwrap()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 8);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (run(&args, 0), field(answer, "data"));
        for part in ["plant", "stop", "year"] {
            // What the question does not ask for is null.
            let said = field(field(&response, "data"), part);
            assert_eq!(said, expected.get(part).unwrap_or(&Json::Null), "{args:?}: {part}");
        }
    }
}

#[test]
fn the_hours_of_every_year_are_run_or_stood_and_add_up_to_the_record() {
    let (mut hours, mut ran) = (0, 0);
    for year in 2002..=2018 {
        let response = run(&["--year", &year.to_string()], 0);
        let parts = items(field(field(&response, "data"), "year"));
        // Catskill's 2005 is on record in two pieces: January to March, and May to September.
        let pieces = match year {
            2005 => 3,
            2003..=2010 => 2,
            _ => 1,
        };
        assert_eq!(parts.len(), pieces, "{year}");
        for part in parts {
            let (mut stood, mut from) = (0, 0);
            for stop in items(field(part, "stops")) {
                let [hour, length] = items(stop) else { panic!("a pair expected") };
                assert!(number(hour) >= from && number(length) > 0, "{}", stop.encode());
                from = number(hour) + number(length) + 1;
                stood += number(length);
            }
            assert!(from <= number(field(part, "hours")) + 1);
            assert_eq!(number(field(part, "ran")) + stood, number(field(part, "hours")), "{year}");
            hours += number(field(part, "hours"));
            ran += number(field(part, "ran"));
        }
    }
    let all = run(&[], 0);
    let kilns = items(field(field(&all, "data"), "kilns"));
    let sum = |key: &str| kilns.iter().map(|kiln| number(field(kiln, key))).sum::<i64>();
    assert_eq!((hours, ran), (sum("hours"), sum("ran")));
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    for (args, says) in [
        (["--plant", "9999999"], "No kiln stack with a CO2 monitor"),
        (["--hours", "0"], "from 1 to 1389"),
        (["--hours", "1390"], "the longest stop in the record"),
        (["--hours", "+1"], "canonical decimal integer"),
        (["--year", "2001"], "2002 to 2018"),
        (["--year", "02005"], "2002 to 2018"),
        (["--kiln", "Catskill"], "Unknown option"),
    ] {
        let response = run(&args, 2);
        let what = text(field(field(&response, "data"), "error"));
        assert!(what.contains(says), "{args:?}: {what}");
    }
}

#[test]
fn it_is_a_record_with_estimates_and_says_so() {
    let response = run(&[], 0);
    let (data, epistemic) = (field(&response, "data"), field(&response, "epistemic"));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(text(field(data, "scope")), "TwoKilnsByTheHour");
    assert_eq!(items(field(data, "kilns")).len(), 2);
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}
