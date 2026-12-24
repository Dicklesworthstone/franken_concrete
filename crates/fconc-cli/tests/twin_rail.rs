//! `fconc twin rail` against the archived table and the tons that `tools/twin/test_rail_table.py` adds up.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/rail.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "rail"]).args(args).output().unwrap();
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

/// What a usage error says.
fn refused(response: &Json) -> &str {
    text(field(field(response, "data"), "error"))
}

/// The tons are `HOUSTON` in `tools/twin/test_rail_table.py`.
#[test]
fn a_regions_cement_comes_from_where_the_second_program_says() {
    let response = run(&["--to", "Houston"], 0);
    let data = field(&response, "data");
    let last = items(field(data, "years")).iter().position(|year| text(year) == "2024").unwrap();
    let found: Vec<(&str, &str)> = items(field(data, "moves"))
        .iter()
        .filter_map(|row| Some((text(field(row, "from")), text(items(field(row, "years"))[last].get("tons")?))))
        .collect();
    assert_eq!(found, [("134", "880495"), ("127", "182596"), ("020", "1506")]);
    assert_eq!(text(&items(field(data, "moves_tons"))[last]), (880_495 + 182_596 + 1_506).to_string());
    assert_eq!(text(field(field(data, "to"), "name")), "Houston-Galveston-Brazoria, TX");
    assert_eq!((field(data, "from"), field(data, "regions")), (&Json::Null, &Json::Null));

    // The code, the start of the name and the whole name mean the same region.
    for name in ["131", "Houston-Galveston", "Houston-Galveston-Brazoria, TX"] {
        assert_eq!(field(field(&run(&["--to", name], 0), "data"), "moves"), field(data, "moves"), "{name}");
    }
    let both = run(&["--from", "San Antonio", "--to", "131"], 0);
    let [one] = items(field(field(&both, "data"), "moves")) else { panic!("one move expected") };
    assert_eq!((text(field(one, "from")), text(field(one, "to"))), ("134", "131"));
}

#[test]
fn without_a_region_it_shows_every_move_and_region() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let table = Json::parse(TABLE).unwrap();
    for key in ["years", "moves", "regions", "totals", "prices", "checks", "last_evidence_us"] {
        assert_eq!(field(data, key), field(&table, key), "{key}");
    }
    // Each sum is of the moves above it, and a year in which the Board names no move adds nothing.
    for (year, sum) in items(field(data, "moves_tons")).iter().enumerate() {
        let years = items(field(data, "moves")).iter().map(|row| &items(field(row, "years"))[year]);
        let tons: u64 = years.filter_map(|one| one.get("tons")).map(|tons| text(tons).parse::<u64>().unwrap()).sum();
        assert_eq!(text(sum), tons.to_string());
    }
}

#[test]
fn a_region_that_the_table_does_not_hold_or_two_that_fit_are_usage_errors() {
    for name in ["Atlantis", "999", "Hous", "houston"] {
        let what = run(&["--from", name], 2);
        assert!(refused(&what).contains("No region is called"), "{}", what.encode());
    }
    // Two cities are called Charleston; the whole name or the code tells them apart.
    let what = run(&["--from", "Charleston"], 2);
    assert!(refused(&what).contains("give the code of one"), "{}", what.encode());
    let west = run(&["--from", "Charleston, WV-KY-OH"], 0);
    assert_eq!(text(field(field(field(&west, "data"), "from"), "code")), "048");
}

#[test]
fn two_regions_without_a_named_move_give_none_and_no_tons() {
    let response = run(&["--from", "Houston", "--to", "San Antonio"], 0);
    let data = field(&response, "data");
    assert_eq!(items(field(data, "moves")).len(), 0);
    assert!(items(field(data, "moves_tons")).iter().all(|tons| *tons == Json::Null));
}

#[test]
fn it_is_an_estimate_from_public_records_dated_by_its_evidence() {
    let response = run(&["--from", "160"], 0);
    let data = field(&response, "data");
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}
