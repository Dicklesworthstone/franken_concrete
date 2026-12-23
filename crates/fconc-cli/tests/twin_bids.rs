//! `fconc twin bids` against the archived table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/bids.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "bids"]).args(args).output().unwrap();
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

fn number(row: &Json, key: &str) -> f64 {
    text(field(row, key)).parse().unwrap()
}

#[test]
fn the_overview_has_every_group_in_every_year_and_every_item_once() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let archived = Json::parse(TABLE).unwrap();
    for part in ["groups", "sizes", "bids", "left_out"] {
        assert_eq!(field(data, part), field(&archived, part));
    }
    assert_eq!((items(field(data, "groups")).len(), items(field(data, "items")).len()), (6 * 34, 57));
    let listed: f64 = items(field(data, "items")).iter().map(|item| number(item, "bids")).sum();
    assert_eq!(listed, number(data, "bids"));
    // An overview is no place for thousands of bids.
    assert!(items(field(data, "items")).iter().all(|item| item.get("recent").is_none()));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_larger_job_pays_less_for_a_yard_in_every_group() {
    let response = run(&[], 0);
    let sizes = items(field(field(&response, "data"), "sizes"));
    assert_eq!(sizes.len(), 6 * 4);
    for group in sizes.chunks(4) {
        assert!(group.iter().all(|row| field(row, "group") == field(&group[0], "group")));
        let medians: Vec<f64> = group.iter().map(|row| number(row, "median")).collect();
        assert!(medians.is_sorted_by(|smaller, larger| smaller > larger), "{medians:?}");
    }
}

#[test]
fn one_item_shows_its_years_and_its_recent_bids() {
    let response = run(&["--item", "510053"], 0);
    let data = field(&response, "data");
    assert_eq!((field(data, "groups"), field(data, "sizes")), (&Json::Null, &Json::Null));
    let [bridge] = items(field(data, "items")) else { panic!("one item expected") };
    assert_eq!(text(field(bridge, "name")), "STRUCTURAL CONCRETE, BRIDGE");
    let years = items(field(bridge, "years"));
    assert_eq!(years.len(), 34);
    let recent = items(field(bridge, "recent"));
    let since: f64 = years.iter().filter(|row| number(row, "year") >= 2022.0).map(|row| number(row, "bids")).sum();
    assert_eq!(recent.len() as f64, since);
    for bid in recent {
        let [date, district, contract, yards, price] = items(bid) else { panic!("{}", bid.encode()) };
        assert!(text(date) >= "2022-01-01" && text(contract).starts_with(text(district)), "{}", bid.encode());
        assert!(text(yards).parse::<f64>().unwrap() > 0.0 && text(price).parse::<f64>().unwrap() > 0.0);
    }
}

#[test]
fn an_unknown_item_and_any_other_argument_are_usage_errors() {
    for args in [&["--item", "999999"][..], &["--item"], &["--state", "CA"], &["bridge"]] {
        run(args, 2);
    }
}
