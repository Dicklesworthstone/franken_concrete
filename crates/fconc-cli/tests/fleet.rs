//! `fconc gym fleet` against the answers that `tools/twin/fleet_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/fleet_answers.json");

fn fleet(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["gym", "fleet"]).args(args).output().unwrap();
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

/// What the command says about a business.
fn told(args: &[&str]) -> Json {
    field(field(&fleet(args, 0), "data"), "told").clone()
}

fn trucks(args: &[&str]) -> f64 {
    number(field(&told(args), "trucks"))
}

/// Driver days in a year, about: the drivers of all months.
fn drivers(args: &[&str]) -> f64 {
    items(field(&told(args), "months")).iter().map(|month| number(&items(month)[3])).sum()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 7);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (mine, expected) = (told(&args), field(answer, "data"));
        let (Json::Obj(mine), Json::Obj(expected)) = (&mine, expected) else { panic!("two objects expected") };
        // Piece by piece, so that a difference is easy to read.
        assert_eq!(mine.len(), expected.len());
        for (mine, expected) in mine.iter().zip(expected) {
            assert_eq!(mine, expected, "{args:?}");
        }
    }
}

#[test]
fn without_options_it_lists_the_areas_and_the_simulated_days() {
    let response = fleet(&[], 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "told"), &Json::Null);
    assert_eq!((items(field(data, "areas")).len(), items(field(data, "seasons")).len()), (55, 55));
    let columns = items(field(data, "columns")).len();
    assert_eq!(items(field(data, "grid")).len(), 234);
    assert!(items(field(data, "grid")).iter().all(|row| items(row).len() == columns));
    for area in items(field(data, "areas")).iter().map(items) {
        assert!(items(field(data, "seasons")).iter().any(|row| items(row)[0] == area[0]));
    }
    // Every area that is listed gets the answer that is listed, at the usual size and costs.
    for area in [0, 27, 54].map(|n| items(&items(field(data, "areas"))[n])) {
        for (dispatcher, at) in [("punctual", 1), ("nearest", 3)] {
            let said = told(&["--area", text(&area[0]), "--dispatcher", dispatcher]);
            assert_eq!((field(&said, "trucks"), field(&said, "yards_a_truck_year")), (&area[at], &area[at + 1]));
        }
    }
}

#[test]
fn a_year_of_simulated_days_is_not_labelled_as_seen() {
    for args in [&[][..], &["--area", "Ohio"]] {
        let response = fleet(args, 0);
        let (data, epistemic) = (field(&response, "data"), field(&response, "epistemic"));
        assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
        assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
        assert_eq!(field(data, "scope"), &Json::str("ToyFixture"));
        assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
        assert_eq!(field(data, "grid") == &Json::Null, !args.is_empty());
    }
}

#[test]
fn seasons_and_costs_move_the_fleet_the_right_way() {
    let usual = ["--area", "Minnesota"];
    let with = |more: [&'static str; 2]| [usual[0], usual[1], more[0], more[1]];
    // The same work in a year takes more trucks where half of it comes in five months.
    assert!(trucks(&usual) > trucks(&["--area", "Florida"]));
    assert!(trucks(&usual) > number(field(field(&told(&usual), "without_seasons"), "trucks")));
    assert!(trucks(&with(["--own-year", "90000"])) < trucks(&usual));
    assert!(trucks(&with(["--yards-a-day", "600"])) < trucks(&usual));
    assert!(drivers(&with(["--paid-hour", "95"])) < drivers(&usual));
    assert!(drivers(&with(["--crew-hour", "200"])) < drivers(&usual));
    assert!(drivers(&with(["--joint-cost", "500"])) < drivers(&usual));
    assert!(trucks(&with(["--dispatcher", "nearest"])) > trucks(&usual));
}

#[test]
fn every_other_fleet_earns_less() {
    let said = told(&["--area", "Colorado"]);
    let best = number(field(&said, "trucks"));
    let near = items(field(&said, "nearly_as_good"));
    assert!(number(&near[0]) <= best && best <= number(&near[1]));
    let others = items(field(&said, "other_fleets"));
    assert!(others.len() >= 5);
    for row in others.iter().map(items) {
        assert!(number(&row[1]) >= 0.0 && number(&row[1]) % 10_000.0 == 0.0, "{row:?}");
        assert!(number(&row[0]) != best || text(&row[1]) == "0", "{row:?}");
    }
    for month in items(field(&said, "months")).iter().map(items) {
        assert!(number(&month[3]) <= best);
    }
}

#[test]
fn days_that_were_not_played_are_refused() {
    let refused = |args: &[&str]| {
        let response = fleet(args, 3);
        let refusal = field(&response, "refusal");
        assert_eq!(text(field(refusal, "code")), "FCONC-REF-190");
        text(field(refusal, "what")).to_owned()
    };
    for (area, yards) in [("North Dakota", "150"), ("Florida", "5000")] {
        let what = refused(&["--area", area, "--yards-a-day", yards]);
        assert!(what.starts_with("In month ") && what.contains(" cubic yards. Days with "), "{what}");
    }
    let what = refused(&["--area", "Minnesota", "--paid-hour", "1", "--own-year", "1000"]);
    assert!(what.contains("were not played with more"), "{what}");
    // Without the two assumed prices hardly any truck is worth having.
    for area in ["Florida", "Minnesota"] {
        let what = refused(&["--area", area, "--crew-hour", "0", "--joint-cost", "0"]);
        assert!(what.contains("were not played with fewer"), "{what}");
    }
}

#[test]
fn a_question_that_makes_no_sense_is_a_usage_error() {
    let cases: [(&[&str], &str); 9] = [
        (&["--yards-a-day", "600"], "Missing required option --area"),
        (&["--area", "Atlantis"], "No area is called \"Atlantis\"; fconc gym fleet lists them under `areas`"),
        (&["--area", "Ohio", "--yards-a-day", "600.5"], "--yards-a-day is a whole number from 1 to 1000000"),
        (&["--area", "Ohio", "--paid-hour", "0"], "--paid-hour is a number with at most two decimals from 1 to 1000"),
        (&["--area", "Ohio", "--own-year", "999"], "--own-year is a number with at most two decimals from 1000"),
        (&["--area", "Ohio", "--crew-hour", "-1"], "--crew-hour is a number with at most two decimals from 0 to 10000"),
        (&["--area", "Ohio", "--joint-cost", "100001"], "--joint-cost is a number with at most two decimals from 0 to"),
        (&["--area", "Ohio", "--dispatcher", "rolling"], "--dispatcher is one of punctual, nearest"),
        (&["--area", "Ohio", "--trucks", "35"], "Unknown option --trucks"),
    ];
    for (args, words) in cases {
        let response = fleet(args, 2);
        let said = text(field(field(&response, "data"), "error"));
        assert!(said.starts_with(words), "{args:?}: {said}");
    }
}
