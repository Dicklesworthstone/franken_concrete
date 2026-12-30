//! `fconc twin pour` against the answers that `tools/twin/pour_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/pour_answers.json");
const PLAIN: [&str; 14] = [
    "--shape",
    "ground",
    "--thick-ft",
    "6",
    "--forms",
    "wood",
    "--cement",
    "448",
    "--water",
    "261",
    "--placed-f",
    "70",
    "--air-f",
    "70",
];

fn pour(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "pour"]).args(args).output().unwrap();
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

fn degrees(value: &Json) -> f64 {
    text(value).parse().unwrap()
}

/// The plain question with one option changed, or added.
fn with<'a>(name: &'a str, value: &'a str) -> Vec<&'a str> {
    let mut args = PLAIN.to_vec();
    match args.iter().position(|word| *word == name) {
        Some(at) => args[at + 1] = value,
        None => args.extend([name, value]),
    }
    args
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 5);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (pour(&args, 0), field(answer, "data"));
        let mine = field(field(&response, "data"), "told");
        // Piece by piece, so that a difference is easy to read.
        for key in [
            "pour",
            "peak_f",
            "peak_hour",
            "tight_blanket_f",
            "quick_rule_f",
            "place_at_most_f",
            "beyond",
            "curve_f",
            "section",
        ] {
            assert_eq!(field(mine, key), field(expected, key), "{args:?} {key}");
        }
        assert_eq!(mine, expected, "{args:?}");
    }
}

#[test]
fn without_options_it_lists_the_measured_pours() {
    let response = pour(&[], 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "told"), &Json::Null);
    let pours = items(field(data, "pours"));
    assert_eq!(pours.len(), 60);
    for row in pours {
        assert!(field(field(data, "reports"), text(field(row, "report"))).get("sha256").is_some());
        assert!((90.0..200.0).contains(&degrees(field(row, "command_f"))), "{}", row.encode());
    }
    // Nine mixes that lost no heat: the rule is too hot for each, and slag warms concrete far more than ash does.
    let lossless = field(field(data, "checks"), "lossless");
    let mixes = items(field(lossless, "mixes"));
    assert_eq!(mixes.len(), 9);
    for row in mixes {
        assert!(degrees(field(row, "command_rise_f")) > degrees(field(row, "measured_rise_f")), "{}", row.encode());
    }
    let measured = |name: &str| {
        let row = mixes.iter().find(|row| text(field(row, "mix")) == name).expect("a mix of the report");
        degrees(field(row, "measured_rise_f"))
    };
    assert!(measured("half-slag") > 1.4 * measured("half-ash"));
    let rms = |name: &str| degrees(field(field(lossless, name), "rms"));
    assert!(rms("command") > 2.0 * rms("published"));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_pour_that_is_only_asked_about_is_not_labelled_as_seen() {
    let response = pour(&PLAIN, 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "pours"), &Json::Null);
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
}

#[test]
fn a_section_shows_a_warm_middle_and_cooler_edges() {
    let mut args = with("--wide-ft", "12");
    args.push("--section");
    let response = pour(&args, 0);
    let told = field(field(&response, "data"), "told");
    let section = field(told, "section");
    let curve = items(field(told, "curve_f"));
    let hours = items(field(section, "cells_f"));
    assert_eq!(hours.len(), curve.len());
    let (across, down) = (items(field(section, "across_ft")), items(field(section, "down_ft")));
    for (cells, hottest) in hours.iter().zip(curve) {
        assert_eq!(items(cells).len(), down.len());
        for row in items(cells) {
            assert_eq!(items(row).len(), across.len());
            assert!(items(row).iter().all(|cell| degrees(cell) <= degrees(hottest) + 0.1));
        }
    }
    // At the end every row is coolest at the side, and the top is cooler than the middle of the depth.
    let last = items(&hours[hours.len() - 1]);
    for row in last {
        assert!(degrees(&items(row)[0]) < degrees(&items(row)[across.len() - 1]));
    }
    let middle = |row: usize| degrees(&items(&last[row])[across.len() - 1]);
    assert!(middle(0) < middle(down.len() / 2));
    // Half the width and the whole depth, less half a cell at each end.
    let ends = |places: &[Json]| degrees(&places[0]) + degrees(&places[places.len() - 1]);
    assert!((ends(across) - 6.0).abs() < 0.03 && (ends(down) - 6.0).abs() < 0.03);
    assert_eq!(field(field(field(&pour(&PLAIN, 0), "data"), "told"), "section"), &Json::Null);
}

#[test]
fn more_cement_more_thickness_warmer_concrete_and_air_make_it_hotter() {
    let peak = |args: &[&str]| degrees(field(field(field(&pour(args, 0), "data"), "told"), "peak_f"));
    let plain = peak(&PLAIN);
    for (name, value) in [("--cement", "550"), ("--thick-ft", "8.25"), ("--placed-f", "80"), ("--air-f", "85")] {
        assert!(peak(&with(name, value)) > plain + 1.0, "{name} {value}");
    }
    // A footing without a width has no sides, so its forms change nothing. With sides it loses heat, more through steel.
    assert_eq!(peak(&with("--forms", "steel")), plain);
    let narrow = with("--wide-ft", "6");
    assert!(peak(&narrow) < plain - 1.0);
    let steel: Vec<&str> = narrow.iter().map(|word| if *word == "wood" { "steel" } else { word }).collect();
    assert!(peak(&steel) < peak(&narrow));
    let mut blanket = PLAIN.to_vec();
    blanket.push("--blanket");
    assert!(peak(&blanket) > plain);
}

#[test]
fn the_ends_of_what_can_be_asked_are_worked_out_too() {
    // The coldest and the hottest, the thinnest and the thickest, the leanest and the richest mix.
    for (shape, thick, cement, slag, water, placed, air) in [
        ("formed", "2", "100", "0", "500", "32", "-40"),
        ("ground", "16", "1200", "0", "100", "110", "120"),
        ("round", "16", "100", "1000", "100", "110", "120"),
        ("ground", "2", "1200", "1000", "500", "32", "-40"),
    ] {
        let args = [
            "--shape",
            shape,
            "--thick-ft",
            thick,
            "--forms",
            "steel",
            "--cement",
            cement,
            "--slag",
            slag,
            "--water",
            water,
            "--placed-f",
            placed,
            "--air-f",
            air,
        ];
        let response = pour(&args, 0);
        let told = field(field(&response, "data"), "told");
        let peak = degrees(field(told, "peak_f"));
        assert!((32.0..=400.0).contains(&peak), "{args:?} {peak}");
        assert!(!items(field(told, "beyond")).is_empty());
    }
}

#[test]
fn what_it_cannot_answer_is_a_usage_error() {
    let cases = [
        (with("--shape", "square"), "one of formed, ground, round"),
        (with("--forms", "plastic"), "one of steel, wood"),
        (with("--thick-ft", "1.99"), "from 2 to 16"),
        (with("--thick-ft", "6.125"), "two decimals"),
        (with("--thick-ft", "6."), "two decimals"),
        (with("--wide-ft", "201"), "from 2 to 200"),
        (with("--cement", "448.5"), "a whole number"),
        (with("--cement", "0448"), "a whole number"),
        (with("--water", "-261"), "a whole number"),
        (with("--placed-f", "31"), "from 32 to 110"),
        (with("--limit-f", "300"), "from 100 to 250"),
        (with("--ash", "100"), "go together"),
        (with("--ash-class", "F"), "go together"),
        (with("--plant", "1300095"), "--plant and --month"),
        (with("--month", "3"), "--plant and --month"),
        (with("--fume", "30"), "Unknown option"),
        (vec!["--shape", "formed"], "--thick-ft"),
        (vec!["--blanket"], "--shape"),
        (PLAIN[..12].to_vec(), "--air-f"),
        ([&PLAIN[..12], &["--plant", "9999999", "--month", "3"][..]].concat(), "No plant has MSHA id"),
        ([&PLAIN[..12], &["--plant", "1300095", "--month", "13"][..]].concat(), "from 1 to 12"),
    ];
    for (args, words) in &cases {
        let response = pour(args, 2);
        let said = text(field(field(&response, "data"), "error"));
        assert!(said.contains(words), "{args:?}: {said}");
    }
    let mut round = with("--shape", "round");
    round.extend(["--wide-ft", "8"]);
    let response = pour(&round, 2);
    assert!(text(field(field(&response, "data"), "error")).contains("formed or ground"));
}
