//! `fconc twin energy` against the answers that `tools/twin/energy_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/energy_answers.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "energy"]).args(args).output().unwrap();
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
    assert_eq!(items(&answers).len(), 6);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (run(&args, 0), field(answer, "data"));
        for part in ["kilns", "power", "carbon", "swapped"] {
            assert_eq!(field(field(&response, "data"), part), field(expected, part), "{args:?}: {part}");
        }
    }
}

#[test]
fn fuel_and_stone_add_up_and_a_smaller_swap_changes_less() {
    let all = run(&[], 0);
    for row in items(field(field(&all, "data"), "carbon")) {
        let (fuel, both) = (items(field(row, "fuel")), items(field(row, "together")));
        for end in [0, 1] {
            let off = number(&fuel[end]) + number(field(row, "stone")) - number(&both[end]);
            assert!(off.abs() <= 1, "{}", row.encode());
        }
    }
    let change = |percent: &str| {
        let answer = run(&["--year", "2019", "--replace", "solid", "--with", "gas", "--percent", percent], 0);
        let swapped = field(field(&answer, "data"), "swapped");
        [0, 1].map(|end| number(&items(field(swapped, "co2_change"))[end]))
    };
    let (half, whole) = (change("50"), change("100"));
    for end in [0, 1] {
        assert!(whole[end] < 0 && (whole[end] - 2 * half[end]).abs() <= 1, "{half:?} {whole:?}");
    }
    assert!(whole[0] < whole[1]);
}

#[test]
fn what_it_cannot_answer_is_a_usage_error() {
    let swap = |old, new, percent| vec!["--replace", old, "--with", new, "--percent", percent];
    for (args, words) in [
        (vec!["--year", "2002"], "--year is from 2003 to 2023"),
        (vec!["--replace", "coal"], "go together"),
        (vec!["--with", "gas", "--percent", "5"], "go together"),
        (swap("coal", "coal", "5"), "two different fuels of coal, petcoke, oil, gas, tires, solid, liquid"),
        (swap("coal", "wood", "5"), "two different fuels"),
        (swap("peat", "coal", "5"), "two different fuels"),
        (swap("coal", "gas", "0"), "--percent is from 1 to 100"),
        (swap("coal", "gas", "101"), "--percent is from 1 to 100"),
        (swap("coal", "gas", "05"), "--percent requires"),
        (vec!["--month", "3"], "Unknown option"),
    ] {
        let response = run(&args, 2);
        assert!(text(field(field(&response, "data"), "error")).contains(words), "{args:?}: {}", response.encode());
    }
}

#[test]
fn a_question_that_starts_with_if_is_labelled_as_one() {
    let origins = |args: &[&str]| {
        let response = run(args, 0);
        assert_eq!(field(field(&response, "anchor"), "as_of"), field(field(&response, "data"), "last_evidence_us"));
        assert_eq!(field(field(&response, "epistemic"), "decision_grade"), &Json::Bool(false));
        field(field(&response, "epistemic"), "origins").clone()
    };
    assert_eq!(origins(&["--year", "2023"]), Json::Arr(vec![Json::str("ObservedPublic")]));
    let asked = ["--replace", "coal", "--with", "gas", "--percent", "50"];
    assert_eq!(origins(&asked), Json::Arr(vec![Json::str("CounterfactualInference")]));
}

/// The two years are typed by hand in the limitation, so they are held to the table.
#[test]
fn the_limitation_names_the_years_outside_the_range() {
    let response = run(&["--year", "2011"], 0);
    let data = field(&response, "data");
    let outside: Vec<&str> = items(field(field(field(data, "checks"), "epa"), "outside")).iter().map(text).collect();
    let said = format!("In {} it lies outside the range", outside.join(" and "));
    assert!(text(field(data, "limitation")).contains(&said), "{said}");
}
