//! `fconc twin terminals` against the archived table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/terminals.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "terminals"]).args(args).output().unwrap();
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
fn the_list_holds_every_terminal_and_credits_the_state_whose_list_it_copies() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let archived = Json::parse(TABLE).unwrap();
    let (shown, all) = (items(field(data, "terminals")), items(field(&archived, "terminals")));
    assert_eq!(shown.len(), all.len());
    assert_eq!(text(field(data, "terminals_in_table")), all.len().to_string());
    for (short, full) in shown.iter().zip(all) {
        for key in short.keys() {
            assert_eq!(short.get(key), full.get(key), "{key}");
        }
    }
    assert!(text(field(data, "credit")).starts_with("Tennessee Department of Transportation"));
    assert_eq!(field(data, "left_out"), field(&archived, "left_out"));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_state_selects_its_terminals_and_a_state_without_any_is_incomplete_and_not_zero() {
    let response = run(&["--state", "SC"], 0);
    let data = field(&response, "data");
    let towns: Vec<&str> = items(field(data, "terminals")).iter().map(|t| text(field(t, "town"))).collect();
    assert_eq!(towns, ["GEORGETOWN", "SPARTANBURG"]);
    assert!(items(field(data, "left_out")).iter().all(|row| text(field(row, "state")) == "SC"));

    let response = run(&["--state", "AK"], 0);
    let data = field(&response, "data");
    assert!(items(field(data, "terminals")).is_empty());
    let [state] = items(field(data, "states")) else { panic!("one state expected") };
    assert_eq!((text(field(state, "state")), text(field(state, "coverage"))), ("AK", "Incomplete"));
    assert_eq!(field(state, "found"), &Json::Null);
    let states = run(&[], 0);
    let states = items(field(field(&states, "data"), "states"));
    assert_eq!(states.len(), 51);
    assert!(states.iter().all(|state| text(field(state, "coverage")) == "Incomplete"));
}

#[test]
fn one_terminal_shows_every_record_behind_it() {
    // Lehigh's and then Nevada Cement's terminal at 205 Port Road, Stockton: two EPA records, one place.
    let all = run(&["--state=CA"], 0);
    let stockton = items(field(field(&all, "data"), "terminals"))
        .iter()
        .find(|t| text(field(t, "name")) == "STOCKTON CEMENT TERMINAL")
        .expect("Stockton is in the table");
    let response = run(&["--id", text(field(stockton, "id"))], 0);
    let data = field(&response, "data");
    let [terminal] = items(field(data, "terminals")) else { panic!("one terminal expected") };
    let sources = items(field(terminal, "sources"));
    assert_eq!(sources.len(), 2);
    assert_eq!(field(&sources[0], "joined"), &Json::Null);
    assert_eq!(text(field(&sources[1], "joined")), "the same street address");
    for source in sources {
        assert_eq!(text(field(source, "list")), "EPA-01");
        assert!(text(field(source, "row")).parse::<u32>().unwrap() > 1);
    }
    assert_eq!(field(data, "left_out"), &Json::Null);
    let [state] = items(field(data, "states")) else { panic!("one state expected") };
    assert_eq!(text(field(state, "state")), "CA");
}

#[test]
fn unknown_ids_and_malformed_selections_are_usage_errors() {
    for args in [
        &["--id", "EPA-01:1"][..],
        &["--id", ""],
        &["--state", "Texas"],
        &["--state", "TX", "--id", "EPA-01:110001670040"],
        &["TX"],
        &["--world", "Real"],
    ] {
        run(args, 2);
    }
}
