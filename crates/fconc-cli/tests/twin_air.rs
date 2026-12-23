//! `fconc twin air` against the archived table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/air.json");
const PLANTS: &str = include_str!("../../../archive/twin/plants.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "air"]).args(args).output().unwrap();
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

#[test]
fn the_overview_has_the_plants_of_the_plant_table_in_its_order() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let (archived, census) = (Json::parse(TABLE).unwrap(), Json::parse(PLANTS).unwrap());
    let ids = |plants: &Json| -> Vec<String> {
        items(plants).iter().map(|plant| text(field(plant, "msha_id")).to_owned()).collect()
    };
    let shown = ids(field(data, "plants"));
    assert_eq!((shown.len(), &shown), (100, &ids(field(&census, "plants"))));
    assert_eq!(field(data, "nation"), field(&archived, "nation"));
    assert_eq!(field(data, "rules"), &Json::Null);
    let failed: u32 = items(field(data, "plants"))
        .iter()
        .map(|plant| text(field(field(plant, "test_results"), "failed")).parse::<u32>().unwrap())
        .sum();
    assert_eq!(failed.to_string(), text(field(field(field(data, "nation"), "stack_tests"), "failed")));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn one_plant_shows_its_whole_record_and_names_its_rules() {
    let response = run(&["--id", "0300256"], 0);
    let data = field(&response, "data");
    let [plant] = items(field(data, "plants")) else { panic!("one plant expected") };
    let archived = Json::parse(TABLE).unwrap();
    assert!(items(field(&archived, "plants")).contains(plant));
    let rules = items(field(plant, "rules"));
    assert!(!rules.is_empty());
    for code in rules {
        assert_eq!(field(field(data, "rules"), text(code)), field(field(&archived, "rules"), text(code)));
    }
    let failed = field(field(plant, "test_results"), "failed");
    assert_eq!(items(field(plant, "failed_tests")).len().to_string(), text(failed));
}

#[test]
fn a_state_shows_its_plants_and_a_wrong_argument_is_a_usage_error() {
    let response = run(&["--state", "TX"], 0);
    let plants = items(field(field(&response, "data"), "plants"));
    assert!(!plants.is_empty() && plants.iter().all(|plant| text(field(plant, "state")) == "TX"));
    for args in [&["--id", "0000000"][..], &["--state", "tx"], &["--state", "TX", "--id", "0300256"], &["kilns"]] {
        run(args, 2);
    }
}
