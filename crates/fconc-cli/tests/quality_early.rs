//! `fconc quality early` against the answers that `tools/twin/early_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/early_answers.json");

fn early(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["quality", "early"]).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{args:?}: {raw}");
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

fn number(value: &Json) -> f64 {
    text(value).parse().unwrap()
}

/// What the command says about one early break: its age, strength, month and specified strength, and own pairs.
fn told(age: &str, psi: &str, month: &str, fc: &str, pairs: &[&str]) -> Json {
    let given = ["--age-days", age, "--psi", psi, "--made-month", month, "--fc-psi", fc];
    let joined = pairs.join(",");
    let more: &[&str] = if pairs.is_empty() { &[] } else { &["--pairs", &joined] };
    field(field(&early(&[&given[..], more].concat(), 0), "data"), "told").clone()
}

fn below(said: &Json) -> f64 {
    number(field(said, "below_specified_percent"))
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 11);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let response = early(&args, 0);
        assert_eq!(field(field(&response, "data"), "told"), field(answer, "data"), "{args:?}");
    }
}

#[test]
fn without_options_it_shows_the_samples_behind_it() {
    let response = early(&[], 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "told"), &Json::Null);
    assert_eq!(items(field(data, "by_age")).len(), 14);
    assert_eq!(items(field(data, "by_month")).len(), 12);
    let steps = items(field(field(data, "misses"), "below_per_million"));
    assert!(steps.windows(2).all(|pair| number(&pair[0]) <= number(&pair[1])));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_forecast_is_not_labelled_as_seen() {
    let response = early(&["--age-days", "7", "--psi", "3400", "--made-month", "6", "--fc-psi", "4000"], 0);
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
}

#[test]
fn what_is_still_to_come_does_not_depend_on_the_strength() {
    let gain = |psi: &str| text(field(&told("7", psi, "6", "4000", &[]), "gain_psi")).to_string();
    assert_eq!(gain("2500"), gain("6500"));
    // Two weeks earlier or later on the scale of ln(28 / age): 14 days are one halving away, 7 days two.
    let of = |age: &str| number(field(&told(age, "3400", "6", "4000", &[]), "gain_psi"));
    assert!((of("7") - 2.0 * of("14")).abs() <= 1.5);
    assert!(of("1") > of("3") && of("3") > of("7"));
}

#[test]
fn a_stronger_break_is_less_often_low_and_the_break_needed_does_what_it_says() {
    for (age, month, fc) in [("7", "6", "4000"), ("3", "1", "4000"), ("14", "9", "5000")] {
        let mut before = 100.0;
        for psi in ["2500", "2750", "3000", "3250", "3500", "4000", "4500", "5000", "6000"] {
            let now = below(&told(age, psi, month, fc, &[]));
            assert!(now <= before, "{age} {psi}: {now} after {before}");
            before = now;
        }
        let rows = field(&told(age, "3000", month, fc, &[]), "early_break_needed").clone();
        assert_eq!(
            items(&rows).iter().map(|row| text(field(row, "below_specified_percent"))).collect::<Vec<_>>(),
            ["10", "5", "1"]
        );
        for row in items(&rows) {
            let chance = number(field(row, "below_specified_percent"));
            let now = below(&told(age, text(field(row, "psi")), month, fc, &[]));
            assert!((now - chance).abs() < 0.12 * chance + 0.1, "{age} {month} {fc}: {now} for {chance}");
        }
    }
}

#[test]
fn seventy_percent_at_seven_days_is_a_likely_low_test() {
    let said = told("7", "2800", "6", "4000", &[]);
    // The printed curve takes such a break for just enough.
    assert_eq!(text(field(&said, "aci_209_psi")), "4009");
    assert!(below(&said) > 50.0);
    assert!(number(field(&said, "more_than_500_below_percent")) < below(&said));
    // Breaks as weak as this are rare, so the answer says how such chances fared.
    let weak = field(&said, "weak_breaks");
    assert!(number(field(weak, "samples")) >= number(field(weak, "low_seen")));
    assert_eq!(field(&told("7", "3200", "6", "4000", &[]), "weak_breaks"), &Json::Null);
    assert_eq!(field(&told("5", "2800", "6", "4000", &[]), "weak_breaks"), &Json::Null);
}

#[test]
fn no_break_is_asked_for_that_is_weaker_than_all_that_were_seen() {
    let said = told("1", "1200", "1", "2000", &[]);
    let rows = items(field(&said, "early_break_needed"));
    assert_eq!(field(&rows[0], "psi"), &Json::Null);
    assert!(number(field(&rows[2], "psi")) > 400.0);
}

#[test]
fn own_pairs_move_the_level_only_as_far_as_their_number_goes() {
    let plain = number(field(&told("7", "3400", "4", "4000", &[]), "level_psi"));
    let mut before = plain;
    for n in [1, 5, 30] {
        let said = told("7", "3400", "4", "4000", &vec!["4:3000:5000"; n]);
        let own = field(&said, "own_pairs");
        assert_eq!(text(field(own, "pairs")), n.to_string());
        let (level, mine) = (number(field(&said, "level_psi")), number(field(own, "level_psi")));
        assert!(before < level && level < mine, "{n}: {before} {level} {mine}");
        before = level;
    }
}

#[test]
fn what_the_samples_did_not_have_is_refused() {
    for (age, psi, fc, said) in [
        ("15", "3400", "4000", "1 to 14 days old, not 15"),
        ("7", "900", "4000", "A break of 900 psi is outside"),
        ("7", "15000", "4000", "A break of 15000 psi is outside"),
        // Each age has a range of its own: a break of 1,500 psi was seen after a day and never after two weeks.
        ("14", "1500", "4000", "had at 14 days"),
        ("7", "5400", "6000", "stronger ones gained about half as much again"),
    ] {
        let response = early(&["--age-days", age, "--psi", psi, "--made-month", "6", "--fc-psi", fc], 3);
        let refusal = field(&response, "refusal");
        assert_eq!(text(field(refusal, "code")), "FCONC-REF-190");
        assert!(text(field(refusal, "what")).contains(said), "{}", refusal.encode());
    }
    let shrinking = ["7:6000:3000"; 20].join(",");
    let args =
        ["--age-days", "7", "--psi", "3400", "--made-month", "6", "--fc-psi", "4000", "--pairs", shrinking.as_str()];
    let response = early(&args, 3);
    assert!(text(field(field(&response, "refusal"), "what")).contains("gains nothing"));
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    let asked = ["--age-days", "7", "--psi", "3400", "--made-month", "6", "--fc-psi", "4000"];
    for args in [&asked[..6], &asked[2..], &["--psi", "3400"][..]] {
        early(args, 2);
    }
    for (option, value) in
        [(1, "0"), (1, "28"), (1, "7.5"), (3, "0"), (3, "3,400"), (5, "0"), (5, "13"), (5, "June"), (7, "1999")]
    {
        let mut args = asked;
        args[option] = value;
        early(&args, 2);
    }
    let many = ["4:3000:4400"; 31].join(",");
    for pairs in ["", "4:3000", "4:3000:4400:1", "13:3000:4400", "4:3000:4400,", "4:3000:abc", many.as_str()] {
        early(&[&asked[..], &["--pairs", pairs]].concat(), 2);
    }
    early(&[&asked[..], &["--air", "40"]].concat(), 2);
}
