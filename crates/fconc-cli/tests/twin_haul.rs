//! `fconc twin haul` against the archived table and the second solver, `tools/twin/haul_table.py`.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/haul.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "haul"]).args(args).output().unwrap();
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

/// The sum of a column over the rows of a list.
fn sum(rows: &Json, key: &str) -> i64 {
    items(rows).iter().map(|row| number(field(row, key))).sum()
}

#[test]
fn both_solvers_find_the_same_least_haul_and_values() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let table = Json::parse(TABLE).unwrap();
    assert_eq!(field(data, "haul_tm"), field(&table, "haul_tm"));
    assert_eq!(field(data, "haul_tm_with_all"), field(&table, "haul_tm"));
    assert_eq!(field(data, "checks"), field(&table, "checks"));
    let (ours, theirs) = (items(field(data, "origins")), items(field(&table, "origins")));
    assert_eq!((ours.len(), theirs.len()), (52, 52));
    for (row, archived) in ours.iter().zip(theirs) {
        for key in ["name", "kind", "tons"] {
            assert_eq!(field(row, key), field(archived, key));
        }
        // The command shows kilometres to one decimal, the table whole metres.
        let tenths: i64 = text(field(row, "value_km")).replace('.', "").parse().unwrap();
        assert!((tenths * 100 - number(field(archived, "value_m"))).abs() <= 50, "{}", row.encode());
        assert_eq!(field(row, "more"), &Json::Null);
    }
}

#[test]
fn it_is_an_inference_dated_by_its_evidence() {
    let response = run(&["--state", "DC"], 0);
    let data = field(&response, "data");
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(data, "last_evidence_us"), field(&Json::parse(TABLE).unwrap(), "last_evidence_us"));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
    assert_eq!(text(field(data, "county_tons")), "ModelBasedDisaggregation");
}

#[test]
fn every_ton_arrives() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let tons = number(field(data, "tons"));
    assert_eq!(tons, 68_312_212);
    assert_eq!((sum(field(data, "origins"), "tons"), sum(field(data, "states"), "tons")), (tons, tons));
    let states = items(field(data, "states"));
    assert_eq!(states.len(), 49);
    for state in states {
        assert_eq!(sum(field(state, "from"), "tons"), number(field(state, "tons")), "{}", state.encode());
    }
    let within: Vec<i64> = items(field(data, "within")).iter().map(|band| number(field(band, "tons"))).collect();
    assert!(within.is_sorted() && within.len() == 5 && within[4] <= tons, "{within:?}");
    assert_eq!(field(data, "counties"), &Json::Null);
}

#[test]
fn one_state_shows_its_counties() {
    let response = run(&["--state", "TX"], 0);
    let data = field(&response, "data");
    let [texas] = items(field(data, "states")) else { panic!("one state expected") };
    assert_eq!(text(field(texas, "state")), "TX");
    let counties = field(data, "counties");
    assert_eq!(items(counties).len(), 254);
    assert_eq!(sum(counties, "tons"), number(field(texas, "tons")));
    assert_eq!(items(field(data, "origins")).len(), 52);
}

/// The totals are the ones that `tools/twin/test_haul_table.py` asks of the Python solver (`LOSSES`).
#[test]
fn what_a_loss_adds_is_what_the_second_solver_finds() {
    let table = Json::parse(TABLE).unwrap();
    for (name, haul) in [("California", "14672437440162"), ("port of Houston-Galveston, TX", "10097175955895")] {
        let response = run(&["--without", name], 0);
        let data = field(&response, "data");
        assert_eq!((text(field(data, "without")), text(field(data, "haul_tm"))), (name, haul));
        let origins = items(field(data, "origins"));
        assert!(origins.len() == 51 && origins.iter().all(|row| text(field(row, "name")) != name));
        let ports = origins.iter().filter(|row| text(field(row, "kind")) == "port");
        let more: i64 = ports.map(|row| number(field(row, "more"))).sum();
        let lost = items(field(&table, "origins")).iter().find(|row| text(field(row, "name")) == name).unwrap();
        assert_eq!(more, number(field(lost, "tons")));
        assert_eq!(field(data, "checks"), &Json::Null);
    }
}

#[test]
fn unknown_names_are_usage_errors() {
    for args in [&["--without", "florida"][..], &["--state", "HI"], &["--state", "tx"], &["--id", "1"], &["extra"]] {
        run(args, 2);
    }
}
