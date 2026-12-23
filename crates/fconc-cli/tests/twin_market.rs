//! `fconc twin market` against the archived table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/market.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "market"]).args(args).output().unwrap();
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

fn tons(value: &Json) -> i64 {
    text(value).parse().unwrap()
}

/// The tons of a row's months.
fn months(row: &Json, key: &str) -> Vec<i64> {
    items(field(row, key)).iter().map(tons).collect()
}

fn names<'a>(rows: &'a Json, key: &str) -> Vec<&'a str> {
    items(rows).iter().map(|row| text(field(row, key))).collect()
}

#[test]
fn the_nation_is_its_states_and_the_shipments_abroad() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let nation = field(data, "nation");
    assert_eq!((items(field(data, "months")).len(), items(field(data, "states")).len()), (20, 52));
    let (cement, portland, blended) = (months(nation, "cement"), months(nation, "portland"), months(nation, "blended"));
    for at in 0..20 {
        assert_eq!(cement[at], portland[at] + blended[at]);
    }
    let states: i64 = items(field(data, "states")).iter().map(|state| tons(field(state, "ytd"))).sum();
    let archived = Json::parse(TABLE).unwrap();
    let abroad = items(field(&archived, "destinations")).iter().find(|row| field(row, "state") == &Json::Null);
    let of_year = |kind: &str| -> i64 { months(abroad.unwrap(), kind)[12..].iter().sum() };
    let parts = states + of_year("portland") + of_year("blended");
    // Eight months of rows that USGS rounded one by one.
    assert!((parts - tons(field(nation, "ytd"))).abs() < 8 * 500, "{parts}");
    assert_eq!(field(data, "destinations"), &Json::Null);
    assert!(items(field(data, "states")).iter().all(|state| state.get("cement").is_none()));

    let imports = field(data, "imports");
    let year = tons(field(field(imports, "ytd"), "t"));
    let countries = items(field(imports, "by_country")).iter().map(|row| tons(field(field(row, "ytd"), "t")));
    assert_eq!(countries.sum::<i64>(), year);
    let ports = items(field(imports, "by_customs_district")).iter().map(|row| tons(field(row, "ytd")));
    assert_eq!(ports.sum::<i64>(), year);
    assert!(text(field(data, "credit")).starts_with("U.S. Geological Survey"));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_state_shows_its_parts_its_clinker_districts_and_its_ports() {
    let response = run(&["--state", "TX"], 0);
    let data = field(&response, "data");
    let [texas] = items(field(data, "states")) else { panic!("one state expected") };
    let parts = field(data, "destinations");
    assert_eq!(names(parts, "destination"), ["Texas, northern", "Texas, southern"]);
    for (at, shown) in months(texas, "cement").into_iter().enumerate() {
        let sum: i64 = items(parts).iter().map(|part| months(part, "portland")[at] + months(part, "blended")[at]).sum();
        assert_eq!(shown, sum);
    }
    assert_eq!(names(field(data, "clinker_made"), "district"), ["Texas, northern", "Texas, southern"]);
    let imports = field(data, "imports");
    assert_eq!(imports.keys(), ["by_customs_district"]);
    let ports = names(field(imports, "by_customs_district"), "customs_district");
    assert!(ports.contains(&"Houston-Galveston, TX") && ports.iter().all(|port| port.ends_with(", TX")), "{ports:?}");
}

#[test]
fn a_district_of_several_states_is_shown_for_each_and_a_withheld_month_is_not_zero() {
    for state in ["AL", "KY", "TN"] {
        let response = run(&["--state", state], 0);
        assert_eq!(
            names(field(field(&response, "data"), "clinker_made"), "district"),
            ["Alabama, Kentucky, Tennessee"]
        );
    }
    let response = run(&["--state=PR"], 0);
    let [island] = items(field(field(&response, "data"), "clinker_made")) else { panic!("one district expected") };
    assert_eq!(field(island, "months"), &Json::Arr(vec![Json::Null; 20]));
    // Cement clears customs in the Virgin Islands, and USGS has no destination of that name.
    let response = run(&["--state", "VI"], 0);
    let data = field(&response, "data");
    assert!(items(field(data, "states")).is_empty());
    assert_eq!(items(field(field(data, "imports"), "by_customs_district")).len(), 1);
}

#[test]
fn places_that_usgs_does_not_name_and_malformed_selections_are_usage_errors() {
    for args in [&["--state", "ZZ"][..], &["--state", "Texas"], &["--state", ""], &["--id", "3"], &["TX"]] {
        run(args, 2);
    }
}
