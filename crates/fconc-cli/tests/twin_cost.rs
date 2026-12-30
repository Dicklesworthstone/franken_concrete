//! `fconc twin cost` against the answers that `tools/twin/cost_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/cost_answers.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "cost"]).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{raw}");
    Json::parse(raw.trim()).unwrap()
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode())))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

/// A number with two decimals, in hundredths.
fn cents(value: &Json) -> i128 {
    text(value).replace('.', "").parse().unwrap()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 6);
    for answer in items(&answers) {
        let args: Vec<&str> = items(at(answer, &["args"])).iter().map(text).collect();
        let response = run(&args, 0);
        for part in ["cement", "not_made", "concrete", "states"] {
            assert_eq!(at(&response, &["data", part]), at(answer, &["data", part]), "{args:?}: {part}");
        }
    }
}

#[test]
fn what_a_ton_saves_and_loses_is_its_price() {
    let response = run(&["--tons-not-made", "1"], 0);
    let lost = at(&response, &["data", "not_made"]);
    let (saves, loses) = (items(at(lost, &["saves_usd_per_t"])), items(at(lost, &["loses_usd_per_t"])));
    for (low, high) in [(0, 1), (1, 0)] {
        assert_eq!(cents(&saves[low]) + cents(&loses[high]), cents(at(lost, &["price_usd_per_t"])));
    }
    // One ton is told in whole dollars, a hundred tons in the cents of one.
    let many = run(&["--tons-not-made", "100"], 0);
    let told = items(at(&many, &["data", "not_made", "asked", "loses_usd"]));
    assert_eq!(told.iter().map(cents).collect::<Vec<_>>(), loses.iter().map(cents).collect::<Vec<_>>());
}

#[test]
fn a_withheld_number_is_null_and_a_state_can_lack_one_industry() {
    let of = |state: &str| items(at(&run(&["--state", state], 0), &["data", "states"])).to_vec();
    let new_york = of("NY");
    let [cement, concrete] = &new_york[..] else { panic!("New York has both industries") };
    assert_eq!(at(cement, &["sales_usd"]), &Json::Null);
    assert_eq!(at(cement, &["shares", "fuels"]), &Json::Null);
    assert_ne!(at(concrete, &["shares", "materials"]), &Json::Null);
    let hawaii = of("HI");
    assert!(hawaii.iter().all(|row| text(at(row, &["state"])) == "HI"));
    assert_eq!(items(at(&run(&[], 0), &["data", "states"])).len(), 76);
}

#[test]
fn what_cannot_be_asked_is_a_usage_error() {
    for (args, words) in [
        (vec!["--state", "PR"], "Census has no cement plant"),
        (vec!["--state", "tx"], "Census has no cement plant"),
        (vec!["--tons-not-made", "0"], "from 1 to 1000000000"),
        (vec!["--tons-not-made", "1000000001"], "from 1 to 1000000000"),
        (vec!["--tons-not-made", "-5"], "canonical decimal integer"),
        (vec!["--tons-not-made", "1.5"], "canonical decimal integer"),
        (vec!["--year", "2017"], "Unknown option"),
    ] {
        let response = run(&args, 2);
        assert!(text(at(&response, &["data", "error"])).contains(words), "{args:?}: {}", response.encode());
    }
}

#[test]
fn it_is_partly_estimated_public_data_and_says_so() {
    let response = run(&[], 0);
    assert_eq!(at(&response, &["epistemic", "origins"]), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(at(&response, &["epistemic", "decision_grade"]), &Json::Bool(false));
    assert_eq!(text(at(&response, &["data", "scope"])), "MeanOfAnIndustry");
    assert_eq!(at(&response, &["anchor", "as_of"]), at(&response, &["data", "last_evidence_us"]));
    assert_eq!(at(&response, &["data", "not_made", "asked"]), &Json::Null);
}

/// The sentences about the checks are typed by hand, so they are held to the table.
#[test]
fn the_limitation_names_what_the_checks_found() {
    let response = run(&["--state", "TX"], 0);
    let said = text(at(&response, &["data", "limitation"]));
    let [before, now] = items(at(&response, &["data", "checks", "years"])) else { panic!("two years") };
    assert!(said.contains(&format!("two ways that are {}% apart", text(at(now, &["ways_apart"])))), "{said}");
    for rule in ["usd_per_t", "kwh", "per_yard"] {
        assert_eq!(at(before, &[rule]), &Json::Bool(false), "2017: {rule}");
        assert_eq!(at(now, &[rule]), &Json::Bool(true), "2022: {rule}");
    }
}
