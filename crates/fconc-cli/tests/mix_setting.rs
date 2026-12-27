//! `fconc mix setting` against the answers that `tools/twin/setting_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/setting_answers.json");
const LAB: &str = "4.7:6.3";

fn setting(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["mix", "setting"]).args(args).output().unwrap();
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

/// What the command says about one mix.
fn told(args: &[&str]) -> Json {
    field(field(&setting(args, 0), "data"), "told").clone()
}

fn hours(said: &Json, key: &str, set: &str) -> f64 {
    number(field(field(said, key), set))
}

/// Why the command does not answer, after checking the code.
fn refused(args: &[&str]) -> String {
    let response = setting(args, 3);
    let refusal = field(&response, "refusal");
    assert_eq!(text(field(refusal, "code")), "FCONC-REF-190");
    text(field(refusal, "what")).to_owned()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 11);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (mine, expected) = (told(&args), field(answer, "data"));
        // Piece by piece, so that a difference is easy to read.
        for key in
            ["lab", "concrete_f", "expected", "earliest", "latest", "between_hours", "other_rules", "by_temperature"]
        {
            assert_eq!(field(&mine, key), field(expected, key), "{args:?} {key}");
        }
        assert_eq!(&mine, expected, "{args:?}");
    }
}

#[test]
fn without_options_it_shows_the_rule_and_how_far_off_it_is() {
    let response = setting(&[], 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "told"), &Json::Null);
    let checks = field(data, "checks");
    for row in items(field(checks, "by_document")) {
        assert!(field(field(data, "sources"), text(field(row, "document"))).get("sha256").is_some());
    }
    let off = |rule: &str| number(field(field(field(checks, "all"), rule), "off"));
    assert!(1.5 * off("rule") < off("double_per_20f") && off("double_per_20f") < off("no_correction"));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_mix_that_is_only_asked_about_is_not_labelled_as_seen() {
    for args in [&["--lab", LAB][..], &["--lab", LAB, "--concrete-f", "50"]] {
        let response = setting(args, 0);
        let epistemic = field(&response, "epistemic");
        assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
        assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    }
}

#[test]
fn colder_concrete_sets_later_and_the_range_goes_with_it() {
    let mut before = 0.0;
    for f in ["121", "95", "80", "73", "60", "50", "41"] {
        let said = told(&["--lab", LAB, "--concrete-f", f]);
        let expected = hours(&said, "expected", "initial_hours");
        assert!(expected > before, "{f}");
        before = expected;
        for set in ["initial_hours", "final_hours"] {
            assert!(hours(&said, "earliest", set) < hours(&said, "expected", set), "{f}");
            assert!(hours(&said, "expected", set) < hours(&said, "latest", set), "{f}");
        }
        // The rule of thumb moves more than this one, both ways.
        let thumb = number(field(field(field(&said, "other_rules"), "double_per_20f"), "initial_hours"));
        match f.parse::<i32>().unwrap() {
            73 => assert_eq!(thumb, expected),
            80.. => assert!(thumb < expected, "{f}"),
            _ => assert!(thumb > expected, "{f}"),
        }
    }
    let same = told(&["--lab", LAB, "--lab-f", "78", "--concrete-f", "78"]);
    assert_eq!((hours(&same, "expected", "initial_hours"), hours(&same, "expected", "final_hours")), (4.7, 6.3));
}

#[test]
fn the_last_hour_that_is_given_holds_on() {
    let long = ["50"; 40].join(",");
    let short = told(&["--lab", LAB, "--hourly-f", "60,50"]);
    let more = told(&["--lab", LAB, "--hourly-f", &format!("60,{long}")]);
    for key in ["expected", "earliest", "latest", "between_hours", "other_rules"] {
        assert_eq!(field(&short, key), field(&more, key), "{key}");
    }
    let one = told(&["--lab", LAB, "--concrete-f", "50"]);
    assert_eq!(told(&["--lab", LAB, "--hourly-f", "50"]), one);
    assert!(hours(&short, "expected", "final_hours") < hours(&one, "expected", "final_hours"));
}

#[test]
fn the_table_over_temperatures_has_the_same_numbers() {
    let said = told(&["--lab", LAB]);
    for key in ["concrete_f", "expected", "earliest", "latest", "between_hours", "other_rules"] {
        assert_eq!(field(&said, key), &Json::Null);
    }
    let rows = items(field(&said, "by_temperature"));
    assert_eq!(rows.len(), 15);
    for row in rows {
        let one = told(&["--lab", LAB, "--concrete-f", text(field(row, "concrete_f"))]);
        for set in ["initial_hours", "final_hours"] {
            assert_eq!(field(row, set), field(field(&one, "expected"), set));
        }
    }
}

#[test]
fn the_time_to_finish_has_a_range_of_its_own() {
    let rule = field(field(&setting(&[], 0), "data"), "rule").clone();
    let (least, most) =
        (number(field(&rule, "between_shortest_percent")), number(field(&rule, "between_longest_percent")));
    for f in ["41", "50", "73", "95", "121"] {
        let said = told(&["--lab", "6:11.5", "--concrete-f", f]);
        let expected = hours(&said, "between_hours", "expected");
        let sets = hours(&said, "expected", "final_hours") - hours(&said, "expected", "initial_hours");
        assert!((expected - sets).abs() < 1e-9, "{f}");
        for (end, percent) in [("shortest", least), ("longest", most)] {
            assert!((hours(&said, "between_hours", end) - expected * percent / 100.0).abs() < 0.0501, "{f} {end}");
        }
    }
}

#[test]
fn what_was_never_tested_is_refused() {
    for (args, said) in [
        (["--lab", LAB, "--concrete-f", "40"], "Concrete at 40 °F is outside of what was tested, 41 to 121 °F. Colder"),
        (["--lab", LAB, "--concrete-f", "122"], "Concrete at 122 °F is outside of what was tested, 41 to 121 °F"),
        (["--lab", LAB, "--hourly-f", "60,50,31"], "Concrete at 31 °F"),
        (["--lab", LAB, "--lab-f", "67"], "from 68 to 78 °F, where ASTM C403 has them made, not from 67 °F"),
        (["--lab", LAB, "--lab-f", "79"], "from 68 to 78 °F, where ASTM C403 has them made, not from 79 °F"),
        (["--lab", "3.39:6", "--concrete-f", "50"], "Initial set after 3.39 hours in the laboratory is outside"),
        (["--lab", "17.81:20", "--concrete-f", "50"], "Initial set after 17.81 hours"),
        (["--lab", "4:4.69", "--concrete-f", "50"], "Final set after 4.69 hours"),
        (["--lab", "4:33.61", "--concrete-f", "50"], "behind this rule, 4.7 to 33.6 hours"),
    ] {
        let why = refused(&args);
        assert!(why.contains(said), "{why}");
    }
    // The ends themselves are answered.
    told(&["--lab", "3.4:4.7", "--lab-f", "68", "--hourly-f", "121,41"]);
    told(&["--lab", "17.8:33.6", "--lab-f", "78", "--concrete-f", "41"]);
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    for lab in
        ["", "4.7", "4.7:", ":6.3", "4.7:6.3:8", "6.3:4.7", "4.7:4.7", "4.777:6.3", "04.7:6.3", "-4.7:6.3", "4,7:6,3"]
    {
        setting(&["--lab", lab], 2);
    }
    for args in [
        &["--concrete-f", "50"][..],
        &["--lab-f", "73"],
        &["--lab", LAB, "--concrete-f", "50", "--hourly-f", "50"],
        &["--lab", LAB, "--concrete-f", "50,60"],
        &["--lab", LAB, "--concrete-f", "50.5"],
        &["--lab", LAB, "--hourly-f", "50,,60"],
        &["--lab", LAB, "--lab-f", "73.4"],
        &["--lab", LAB, "--air-f", "40"],
    ] {
        setting(args, 2);
    }
    let many = |hours: usize| vec!["50"; hours].join(",");
    setting(&["--lab", LAB, "--hourly-f", &many(73)], 2);
    setting(&["--lab", LAB, "--hourly-f", &many(72)], 0);
}
