//! `fconc twin readymix` against the archived table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/readymix.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "readymix"]).args(args).output().unwrap();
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

#[test]
fn without_a_choice_it_shows_the_states_and_the_checks_but_no_place() {
    let response = run(&[], 0);
    let (data, table) = (field(&response, "data"), Json::parse(TABLE).unwrap());
    assert_eq!((field(data, "states"), field(data, "checks")), (field(&table, "states"), field(&table, "checks")));
    assert_eq!(field(data, "places"), &Json::Null);
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn every_state_shows_its_own_places_in_the_order_of_the_table() {
    let table = Json::parse(TABLE).unwrap();
    // Texas has the most places, Hawaii the fewest, and Census does not count Puerto Rico here.
    for state in ["TX", "HI", "PR"] {
        let response = run(&["--state", state], 0);
        let data = field(&response, "data");
        let own: Vec<&Json> =
            items(field(&table, "places")).iter().filter(|place| items(place)[0] == Json::str(state)).collect();
        assert_eq!(items(field(data, "places")).iter().collect::<Vec<_>>(), own);
        let [row] = items(field(data, "states")) else { panic!("one state expected") };
        assert_eq!(field(row, "places"), &Json::Str(own.len().to_string()));
        assert!(own.iter().all(|place| items(place).len() == items(field(data, "columns")).len()));
    }
}

#[test]
fn a_county_shows_only_its_places() {
    let response = run(&["--county", "48201"], 0);
    let data = field(&response, "data");
    let places = items(field(data, "places"));
    assert!(places.len() > 50 && places.iter().all(|place| items(place)[1] == Json::str("48201")));
    // Loving County, Texas, has none. That is an answer and no mistake.
    let empty = run(&["--county", "48301"], 0);
    assert_eq!(field(field(&empty, "data"), "places"), &Json::Arr(Vec::new()));
}

#[test]
fn a_wrong_argument_is_a_usage_error() {
    let wrong: [&[&str]; 7] = [
        &["--state", "tx"],
        &["--state", "ZZ"],
        &["--county", "4820"],
        &["--county", "99001"],
        &["--county", "Harris"],
        &["--state", "TX", "--county", "48201"],
        &["plants"],
    ];
    for args in wrong {
        run(args, 2);
    }
}
