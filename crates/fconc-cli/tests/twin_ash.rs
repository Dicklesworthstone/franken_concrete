//! `fconc twin ash` against the archived table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/ash.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "ash"]).args(args).output().unwrap();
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

/// An amount with at most one decimal, in tenths; an empty cell adds nothing.
fn tenths(value: &Json) -> i64 {
    let Json::Str(shown) = value else { return 0 };
    let (whole, part) = shown.split_once('.').unwrap_or((shown, "0"));
    assert_eq!(part.len(), 1, "{shown}");
    let size: i64 = format!("{}{part}", whole.trim_start_matches('-')).parse().unwrap();
    if shown.starts_with('-') { -size } else { size }
}

#[test]
fn the_list_holds_every_plant_and_its_sums_are_the_states_and_the_nations() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let archived = Json::parse(TABLE).unwrap();
    let (shown, all) = (items(field(data, "plants")), items(field(&archived, "plants")));
    assert_eq!(shown.len(), all.len());
    assert_eq!(text(field(data, "plants_in_table")), all.len().to_string());
    for (short, full) in shown.iter().zip(all) {
        for key in short.keys() {
            assert_eq!(short.get(key), full.get(key), "{key}");
        }
    }
    for key in ["sold", "total"] {
        let of = |rows: &str| -> i64 { items(field(data, rows)).iter().map(|row| tenths(field(row, key))).sum() };
        assert_eq!((of("plants"), of("plants")), (of("states"), of("national")), "{key}");
    }
    assert_eq!(text(field(data, "unit")), "thousand short tons");
    assert!(text(field(data, "credit")).starts_with("U.S. Energy Information Administration"));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_state_selects_its_plants_and_its_totals() {
    let response = run(&["--state", "TX"], 0);
    let data = field(&response, "data");
    let plants = items(field(data, "plants"));
    assert!(plants.iter().all(|plant| text(field(plant, "state")) == "TX"));
    let [texas] = items(field(data, "states")) else { panic!("one state expected") };
    assert_eq!(text(field(texas, "plants")), plants.len().to_string());
    assert_eq!(tenths(field(texas, "sold")), plants.iter().map(|plant| tenths(field(plant, "sold"))).sum::<i64>());
    // Vermont has no plant in EIA's table; that is an empty list, not an error.
    let data = run(&["--state", "VT"], 0);
    assert!(items(field(field(&data, "data"), "plants")).is_empty());
    assert!(items(field(field(&data, "data"), "states")).is_empty());
}

#[test]
fn one_plant_shows_what_it_burned_and_keeps_an_empty_cell_apart_from_zero() {
    let response = run(&["--id", "3"], 0);
    let data = field(&response, "data");
    let [barry] = items(field(data, "plants")) else { panic!("one plant expected") };
    assert_eq!((text(field(barry, "name")), text(field(barry, "main_coal"))), ("Barry", "BIT"));
    // Most of its heat came from gas.
    assert_eq!(field(barry, "burned_mmbtu").keys(), ["NG", "BIT"]);
    let [ash] = items(field(barry, "ash")) else { panic!("one kind of ash expected") };
    assert_eq!((text(field(ash, "sold")), field(ash, "landfill")), ("31.7", &Json::Null));
    let [state] = items(field(data, "states")) else { panic!("one state expected") };
    assert_eq!(text(field(state, "state")), "AL");

    // Nacogdoches burned wood.
    let response = run(&["--id=55708"], 0);
    let [wood] = items(field(field(&response, "data"), "plants")) else { panic!("one plant expected") };
    assert_eq!(field(wood, "main_coal"), &Json::Null);
    assert_eq!(field(wood, "burned_mmbtu").keys(), ["WDS"]);
}

#[test]
fn unknown_ids_and_malformed_selections_are_usage_errors() {
    for args in [
        &["--id", "0"][..],
        &["--id", ""],
        &["--state", "Texas"],
        &["--state", "TX", "--id", "3"],
        &["TX"],
        &["--world", "Real"],
    ] {
        run(args, 2);
    }
}
