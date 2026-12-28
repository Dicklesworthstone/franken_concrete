//! `fconc twin docks` against the archived table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/docks.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "docks"]).args(args).output().unwrap();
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
fn the_list_holds_every_dock_and_each_district_with_one() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let archived = Json::parse(TABLE).unwrap();
    let (shown, all) = (items(field(data, "docks")), items(field(&archived, "docks")));
    assert_eq!(shown.len(), all.len());
    assert_eq!(text(field(data, "docks_in_table")), all.len().to_string());
    for (short, full) in shown.iter().zip(all) {
        for key in short.keys() {
            assert_eq!(short.get(key), full.get(key), "{key}");
        }
        assert!(short.get("calls").is_none(), "the list is short; --id shows the calls");
    }
    assert_eq!(field(data, "districts"), field(&archived, "districts"));
    assert_eq!(field(data, "ships"), field(&archived, "ships"));
    assert!(text(field(data, "credit")).starts_with("NOAA Office for Coastal Management"));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_state_brings_its_districts_whole_and_not_only_its_own_docks() {
    let response = run(&["--state", "NJ"], 0);
    let data = field(&response, "data");
    let docks = items(field(data, "docks"));
    assert!(!docks.is_empty() && docks.iter().all(|dock| text(field(dock, "state")) == "NJ"));
    // Newark lies in New York's district and Gloucester City in Philadelphia's.
    let names: Vec<&str> = items(field(data, "districts")).iter().map(|d| text(field(d, "name"))).collect();
    assert_eq!(names, ["New York City, NY", "Philadelphia, PA"]);
    let of_new_york = items(field(&items(field(data, "districts"))[0], "docks")).len();
    let shown = docks.iter().filter(|dock| text(field(dock, "district")) == "New York City, NY").count();
    assert!(of_new_york > shown, "{of_new_york} docks of the district, {shown} of them in New Jersey");

    // Nothing in the table says that cement is landed in Colorado.
    let response = run(&["--state=CO"], 0);
    let data = field(&response, "data");
    assert!(items(field(data, "docks")).is_empty() && items(field(data, "districts")).is_empty());
}

#[test]
fn one_dock_shows_each_sure_ship_and_never_whose_it_was() {
    let response = run(&["--id", "0Y5E"], 0);
    let data = field(&response, "data");
    let [dock] = items(field(data, "docks")) else { panic!("one dock expected") };
    let calls = items(field(dock, "calls"));
    assert_eq!(calls.len().to_string(), text(field(dock, "cement_ships")));
    // The ship that brought Boston's cement of January.
    assert_eq!(text(field(&calls[0], "from")), "2023-01-17T13");
    assert_eq!(text(field(&calls[0], "sure_by")), "dock");
    // All that customs counted there in January, and no second ship came that could have brought some of it.
    assert_eq!(text(field(&calls[0], "load_t")), "32000");
    for call in calls {
        assert_eq!(
            call.keys(),
            ["from", "hours", "at_anchor_before", "length_m", "came_m", "went_m", "sure_by", "cut", "load_t"]
        );
    }
    let [district] = items(field(data, "districts")) else { panic!("one district expected") };
    assert_eq!(text(field(district, "name")), "Boston, MA");
    let by_month = items(field(district, "imported_by_month_t"));
    assert_eq!((text(&by_month[0]), text(&by_month[1])), ("32000", "0"));

    // Most months bring more than one ship or load, and then nobody can tell what a ship brought.
    let response = run(&["--id", "0UEB"], 0);
    let [dock] = items(field(field(&response, "data"), "docks")) else { panic!("one dock expected") };
    let known = items(field(dock, "calls")).iter().filter(|call| field(call, "load_t") != &Json::Null).count();
    assert_eq!(known, 2);
}

#[test]
fn unknown_ids_and_malformed_selections_are_usage_errors() {
    for args in [
        &["--id", "XXXX"][..],
        &["--id", ""],
        &["--state", "Texas"],
        &["--state", "TX", "--id", "0Y5E"],
        &["TX"],
        &["--world", "Real"],
    ] {
        run(args, 2);
    }
}
