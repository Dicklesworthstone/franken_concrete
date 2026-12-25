//! `fconc twin swing` against the answers that `tools/twin/swing_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/swing_answers.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "swing"]).args(args).output().unwrap();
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
    assert_eq!(items(&answers).len(), 5);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (run(&args, 0), field(field(answer, "data"), "swung"));
        let swung = field(field(&response, "data"), "swung");
        if let Json::Null = expected {
            assert_eq!(swung, expected);
            continue;
        }
        // Row by row, so that a difference is easy to read.
        for (mine, other) in items(field(swung, "origins")).iter().zip(items(field(expected, "origins"))) {
            assert_eq!(mine, other, "{args:?}");
        }
        assert_eq!(swung, expected, "{args:?}");
    }
}

#[test]
fn every_source_is_either_a_district_with_a_capacity_or_a_port_without_one() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let origins = items(field(data, "origins"));
    let kilns = origins.iter().filter(|o| text(field(o, "kind")) == "kilns").count();
    assert_eq!(kilns, 18);
    for (i, origin) in origins.iter().enumerate() {
        let district = i < kilns;
        assert_eq!(text(field(origin, "kind")), if district { "kilns" } else { "port" });
        match field(origin, "capacity") {
            Json::Null => assert!(!district),
            most => assert!(district && number(most) > number(field(origin, "tons"))),
        }
    }
    assert!(items(field(data, "areas")).len() > 50);
}

#[test]
fn a_larger_change_moves_everybody_further_the_same_way() {
    let after = |percent: &str| -> Vec<i64> {
        let response = run(&["--percent", percent], 0);
        let swung = field(field(&response, "data"), "swung").clone();
        items(field(&swung, "origins")).iter().map(|row| number(field(row, "after"))).collect()
    };
    let (less, little, more) = (after("-20"), after("-1"), after("20"));
    for i in 0..less.len() {
        assert!(less[i] < little[i] && little[i] < more[i], "source {i}: {} {} {}", less[i], little[i], more[i]);
    }
}

#[test]
fn what_it_cannot_answer_is_a_usage_error() {
    for (args, words) in [
        (vec!["--percent", "0"], "from -50 to 50"),
        (vec!["--percent", "51"], "from -50 to 50"),
        (vec!["--percent", "-51"], "from -50 to 50"),
        (vec!["--percent", "+5"], "from -50 to 50"),
        (vec!["--percent", "05"], "from -50 to 50"),
        (vec!["--percent", "-0"], "from -50 to 50"),
        (vec!["--percent", "1.5"], "from -50 to 50"),
        (vec!["--area", "Florida"], "--area goes with --percent"),
        (vec!["--percent", "5", "--area", "Hawaii"], "No area is called"),
        (vec!["--year", "2009"], "Unknown option"),
    ] {
        let response = run(&args, 2);
        assert!(text(field(field(&response, "data"), "error")).contains(words), "{args:?}: {}", response.encode());
    }
}

#[test]
fn only_a_question_that_starts_with_if_is_labelled_as_one() {
    let origins = |args: &[&str]| {
        let response = run(args, 0);
        assert_eq!(field(field(&response, "anchor"), "as_of"), field(field(&response, "data"), "last_evidence_us"));
        assert_eq!(field(field(&response, "epistemic"), "decision_grade"), &Json::Bool(false));
        field(field(&response, "epistemic"), "origins").clone()
    };
    assert_eq!(origins(&[]), Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(origins(&["--percent", "-20"]), Json::Arr(vec![Json::str("CounterfactualInference")]));
}
