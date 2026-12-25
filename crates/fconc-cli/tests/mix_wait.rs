//! `fconc mix wait` against the answers that `tools/twin/ripe_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/ripe_answers.json");
const LAB: &str = "1:1550,3:2900,7:4030,28:5500";

fn wait(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["mix", "wait"]).args(args).output().unwrap();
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

/// What the command says about one mix, strength and temperature.
fn told(lab: &str, need: &str, warmth: [&str; 2]) -> Json {
    let args = ["--lab", lab, "--need-psi", need, warmth[0], warmth[1]];
    field(field(&wait(&args, 0), "data"), "told").clone()
}

fn hours(said: &Json, key: &str) -> f64 {
    number(field(field(said, key), "hours"))
}

/// Why the command does not answer, after checking the code.
fn refused(lab: &str, need: &str, warmth: [&str; 2]) -> String {
    let response = wait(&["--lab", lab, "--need-psi", need, warmth[0], warmth[1]], 3);
    let refusal = field(&response, "refusal");
    assert_eq!(text(field(refusal, "code")), "FCONC-REF-190");
    text(field(refusal, "what")).to_owned()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 14);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (wait(&args, 0), field(answer, "data"));
        let mine = field(field(&response, "data"), "told");
        // Piece by piece, so that a difference is easy to read.
        for key in [
            "lab",
            "need_psi",
            "need_percent_of_28_days",
            "concrete_f",
            "in_lab",
            "expected",
            "low_end",
            "other_rules",
            "by_day",
        ] {
            assert_eq!(field(mine, key), field(expected, key), "{args:?} {key}");
        }
        assert_eq!(mine, expected, "{args:?}");
    }
}

#[test]
fn without_options_it_lists_the_mixes_behind_the_rule() {
    let response = wait(&[], 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "told"), &Json::Null);
    let mixes = items(field(data, "mixes"));
    assert_eq!(mixes.len(), 31);
    for mix in mixes {
        assert!(field(field(data, "sources"), text(field(mix, "document"))).get("sha256").is_some());
    }
    let answered: f64 = mixes.iter().map(|mix| number(field(mix, "tests"))).sum();
    assert_eq!(answered, number(field(field(data, "checks"), "tests")));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_pour_that_is_only_asked_about_is_not_labelled_as_seen() {
    let response = wait(&["--lab", LAB, "--need-psi", "3000", "--concrete-f", "50"], 0);
    assert_eq!(field(field(&response, "data"), "mixes"), &Json::Null);
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
}

#[test]
fn colder_concrete_waits_longer_by_the_degrees_above_32() {
    let mut before = 0.0;
    for f in ["106", "90", "73", "60", "50", "41"] {
        let said = told(LAB, "3000", ["--concrete-f", f]);
        let expected = hours(&said, "expected");
        assert!(expected > before, "{f}");
        before = expected;
        // A day at f °F counts as (f - 32) / 41 days; the answers are whole hours.
        let same = expected * (f.parse::<f64>().unwrap() - 32.0) / 41.0;
        assert!((same - hours(&said, "in_lab")).abs() <= 2.0, "{f}: {same}");
        // The low end leaves room, so it takes longer.
        assert!(hours(&said, "low_end") > expected, "{f}");
    }
    // At the laboratory's temperature all rules agree.
    let same = told(LAB, "3000", ["--concrete-f", "73"]);
    for key in ["datum_14f", "kj_41_5"] {
        assert_eq!(field(field(&same, "other_rules"), key), field(&same, "expected"));
    }
    // In the cold both others tell a shorter wait.
    let cold = told(LAB, "3000", ["--concrete-f", "45"]);
    for key in ["datum_14f", "kj_41_5"] {
        assert!(hours(field(&cold, "other_rules"), key) < hours(&cold, "expected"), "{key}");
    }
}

#[test]
fn the_last_day_that_is_given_holds_on() {
    let short = told(LAB, "4000", ["--daily-f", "70,60,50"]);
    let long = told(LAB, "4000", ["--daily-f", "70,60,50,50,50,50,50,50"]);
    for key in ["expected", "low_end", "by_day"] {
        assert_eq!(field(&short, key), field(&long, key), "{key}");
    }
    let one = told(LAB, "4000", ["--concrete-f", "50"]);
    assert_eq!(told(LAB, "4000", ["--daily-f", "50"]), one);
    assert!(hours(&short, "expected") < hours(&one, "expected"));
}

#[test]
fn below_two_fifths_of_the_strength_it_only_says_by_when_at_most() {
    // 40% of 5,500 psi are 2,200, and 18% less than that are 1,801.
    let told = |need: &str| told(LAB, need, ["--concrete-f", "50"]);
    let at_most = |said: &Json, key: &str| field(field(said, key), "at_most") == &Json::Bool(true);
    let (tiny, small, enough) = (told("300"), told("1800"), told("2300"));
    assert!(at_most(&tiny, "expected") && at_most(&tiny, "low_end"));
    assert_eq!(field(&tiny, "expected"), field(&small, "expected"));
    assert_eq!(field(&tiny, "low_end"), field(&small, "low_end"));
    let between = told("2000");
    assert!(at_most(&between, "expected") && !at_most(&between, "low_end"));
    assert!(!at_most(&enough, "expected") && !at_most(&enough, "low_end"));
    assert!(hours(&enough, "expected") > hours(&small, "expected"));
}

#[test]
fn nothing_is_told_past_the_last_test_of_the_laboratory() {
    let said = told(LAB, "5000", ["--concrete-f", "60"]);
    assert_ne!(field(&said, "expected"), &Json::Null);
    assert_eq!(field(&said, "low_end"), &Json::Null);
    for row in items(field(&said, "by_day")) {
        assert!(number(field(row, "lab_days")) <= 28.0);
        assert!(number(field(row, "low_end_psi")) < number(field(row, "expected_psi")));
        assert!(number(field(row, "expected_psi")) >= 2200.0);
    }
    let why = refused(LAB, "5501", ["--concrete-f", "60"]);
    assert!(why.contains("reached 5500 psi in its last test, and 5501 psi are asked for"), "{why}");
    // The last test's own strength is reached at its age, in whatever hour that falls.
    for (f, days) in [("73", 28.0), ("65", 34.8), ("50", 63.8), ("41", 127.6)] {
        let said = told(LAB, "5500", ["--concrete-f", f]);
        assert_eq!(number(field(field(&said, "expected"), "days")), days, "{f}");
        assert_eq!(field(&said, "low_end"), &Json::Null);
    }
}

#[test]
fn warm_concrete_is_told_no_more_than_nine_tenths() {
    // 90% of 5,500 psi are 4,950.
    for warmth in [["--concrete-f", "80"], ["--concrete-f", "106"], ["--daily-f", "60,80,50"]] {
        let why = refused(LAB, "4951", warmth);
        assert!(why.contains("as warm as 80 °F") && why.contains("above 90%") && why.contains("4950 psi"), "{why}");
        let said = told(LAB, "4950", warmth);
        assert_ne!(field(&said, "expected"), &Json::Null);
        assert_eq!(field(&said, "low_end"), &Json::Null);
        for row in items(field(&said, "by_day")) {
            assert!(number(field(row, "expected_psi")) <= 4950.0);
        }
        // With room for 18% less, 4,052 psi are the most that can be told.
        assert_ne!(field(&told(LAB, "4052", warmth), "low_end"), &Json::Null);
        assert_eq!(field(&told(LAB, "4053", warmth), "low_end"), &Json::Null);
    }
    told(LAB, "5500", ["--concrete-f", "79"]);
}

#[test]
fn what_was_never_tested_is_refused() {
    for (lab, warmth, said) in [
        (LAB, ["--concrete-f", "40"], "Concrete at 40 °F is outside of what was tested, 41 to 106 °F. Colder"),
        (LAB, ["--concrete-f", "107"], "Concrete at 107 °F is outside of what was tested, 41 to 106 °F. Hotter"),
        (LAB, ["--daily-f", "60,50,31"], "Concrete at 31 °F"),
        ("28:5500", ["--concrete-f", "50"], "One strength does not tell how fast"),
        ("1:1550,3:2900,7:4030", ["--concrete-f", "50"], "The strength at 28 days has to lie between"),
        ("1:1550,27.99:5500", ["--concrete-f", "50"], "The strength at 28 days has to lie between"),
        ("28.01:5000,56:5500", ["--concrete-f", "50"], "The strength at 28 days has to lie between"),
        ("35:5000,56:5500", ["--concrete-f", "50"], "The strength at 28 days has to lie between"),
        (
            "0.29:400,28:5500",
            ["--concrete-f", "50"],
            "test at 0.29 days is outside of the ages behind this rule, 0.3 to 56",
        ),
        ("7:4030,28:5500,56.01:6000", ["--concrete-f", "50"], "test at 56.01 days"),
        (
            "0.5:900,28:5500",
            ["--concrete-f", "50"],
            "no laboratory test between 0.5 and 28 days. Gaps of up to 28 times",
        ),
        (
            "7:2000,28:3050",
            ["--concrete-f", "50"],
            "This mix has 3050 psi at 28 days. The mixes behind this rule had 3100",
        ),
        ("7:12000,28:16600", ["--concrete-f", "50"], "This mix has 16600 psi"),
    ] {
        let why = refused(lab, "2000", warmth);
        assert!(why.contains(said), "{why}");
    }
    // The ends themselves were tested.
    told("0.3:700,7:2300,28:3100,56:3300", "2000", ["--concrete-f", "41"]);
    told("1:1550,28:5500", "2000", ["--daily-f", "106,41"]);
    told("7:12000,28:16500", "2000", ["--concrete-f", "50"]);
    told("28:5000,56:5500", "2000", ["--concrete-f", "50"]);
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    let warm = ["--concrete-f", "50"];
    let need = ["--need-psi", "3000"];
    for lab in [
        "",
        "1",
        "1:",
        ":1550",
        "1:1550,",
        "1:1550;28:5500",
        "1:1550,3",
        "01:1550,28:5500",
        "1.234:1550,28:5500",
        "1:1550.5,28:5500",
        "3:2900,1:1550,28:5500",
        "1:1550,1:1550,28:5500",
        "1:1550,7:1500,28:5500",
        "-1:1550,28:5500",
        "1 :1550,28:5500",
    ] {
        wait(&[&["--lab", lab][..], &need, &warm].concat(), 2);
    }
    let lab = ["--lab", LAB];
    for args in [
        [&lab[..], &need].concat(),
        [&lab[..], &warm].concat(),
        [&need[..], &warm].concat(),
        [&lab[..], &need, &warm, &["--daily-f", "50"]].concat(),
        [&lab[..], &need, &["--concrete-f", "50,60"]].concat(),
        [&lab[..], &need, &["--concrete-f", "50.5"]].concat(),
        [&lab[..], &need, &["--daily-f", "50,,60"]].concat(),
        [&lab[..], &warm, &["--need-psi", "0"]].concat(),
        [&lab[..], &warm, &["--need-psi", "3000.5"]].concat(),
        [&lab[..], &need, &warm, &["--air-f", "40"]].concat(),
    ] {
        wait(&args, 2);
    }
    let days = |many: usize| vec!["50"; many].join(",");
    wait(&[&lab[..], &need, &["--daily-f", &days(61)]].concat(), 2);
    wait(&[&lab[..], &need, &["--daily-f", &days(60)]].concat(), 0);
}
