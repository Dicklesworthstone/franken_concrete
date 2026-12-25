//! `fconc twin price` against the answers that `tools/twin/price_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/price_answers.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "price"]).args(args).output().unwrap();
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

fn number(value: &Json) -> i128 {
    text(value).replace('.', "").parse().unwrap()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 4);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (run(&args, 0), field(answer, "data"));
        for part in ["districts", "nation", "rows"] {
            assert_eq!(field(field(&response, "data"), part), field(expected, part), "{args:?}: {part}");
        }
    }
}

#[test]
fn a_years_districts_add_up_to_the_nation_and_their_use_is_made_over_capacity() {
    for year in ["2004", "2009", "2016", "2023"] {
        let response = run(&["--year", year], 0);
        let data = field(&response, "data");
        let rows = items(field(data, "rows"));
        assert_eq!(rows.len(), 20);
        let nation = items(field(data, "nation")).iter().find(|row| text(field(row, "year")) == year).unwrap();
        for key in ["shipped", "value"] {
            let (sum, whole): (i128, i128) =
                (rows.iter().map(|row| number(field(row, key))).sum(), number(field(nation, key)));
            // USGS prints its total to three digits.
            assert!((sum - whole).abs() * 200 <= whole, "{year}: {key} {sum} {whole}");
        }
        for row in rows.iter().filter(|row| field(row, "capacity") != &Json::Null) {
            let (made, capacity, tenths) =
                (number(field(row, "made")), number(field(row, "capacity")), number(field(row, "use")));
            assert!((made * 1000 - tenths * capacity).abs() * 2 <= capacity, "{}", row.encode());
        }
    }
}

#[test]
fn what_is_not_in_the_table_is_a_usage_error() {
    for (args, words) in [
        (vec!["--district", "Guam"], "No district is called"),
        (vec!["--district", "United States"], "No district is called"),
        (vec!["--year", "2002"], "--year is from 2003 to 2023"),
        (vec!["--district", "Kansas", "--year", "2024"], "--year is from 2003 to 2023"),
        (vec!["--month", "3"], "Unknown option"),
    ] {
        let response = run(&args, 2);
        assert!(text(field(field(&response, "data"), "error")).contains(words), "{args:?}: {}", response.encode());
    }
}

#[test]
fn it_is_partly_estimated_public_data_and_says_so() {
    let response = run(&[], 0);
    let (data, epistemic) = (field(&response, "data"), field(&response, "epistemic"));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(text(field(data, "scope")), "MeanValueBeforeDelivery");
    assert!(items(field(data, "rows")).iter().all(|row| text(field(row, "year")) == "2023"));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

/// The sentence about revised prices is typed by hand, so it is held to the table.
#[test]
fn the_limitation_names_the_revisions_of_the_table() {
    let response = run(&["--district", "Kansas"], 0);
    let data = field(&response, "data");
    let revised = field(field(data, "checks"), "revised");
    let said =
        format!("{} of {} prices", text(field(revised, "by_more_than_1_percent")), text(field(revised, "prices")));
    assert!(text(field(data, "limitation")).contains(&said), "{said}");
}
