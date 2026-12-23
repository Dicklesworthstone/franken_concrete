//! `fconc twin trends` against the archived table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/trends.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "trends"]).args(args).output().unwrap();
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
fn every_part_is_the_archived_one_and_every_list_follows_its_months() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let archived = Json::parse(TABLE).unwrap();
    let parts = [
        ("prices", "index", 35),
        ("construction", "month", 6),
        ("construction", "annual_rate", 6),
        ("canada_sales", "sales", 36),
        ("canada_sales", "quality", 36),
        ("canada_rail", "tons", 36),
    ];
    for (part, list, months) in parts {
        let shown = field(data, part);
        assert_eq!(shown, field(&archived, part));
        assert_eq!(items(field(shown, "months")).len(), months, "{part}");
        for row in items(field(shown, "rows")) {
            assert_eq!(items(field(row, list)).len(), months, "{part}: {}", row.encode());
        }
    }
    // The notice that Statistics Canada's licence asks for.
    let credit = items(field(data, "credit"));
    assert!(credit.iter().any(|line| {
        let line = text(line);
        line.starts_with("Adapted from Statistics Canada, ")
            && line.ends_with("This does not constitute an endorsement by Statistics Canada of this product.")
    }));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_month_without_a_number_says_why() {
    let response = run(&[], 0);
    let sales = field(field(&response, "data"), "canada_sales");
    let (mut withheld, mut unreliable) = (0, 0);
    for row in items(field(sales, "rows")) {
        for (sold, quality) in items(field(row, "sales")).iter().zip(items(field(row, "quality"))) {
            withheld += usize::from(text(quality) == "x");
            unreliable += usize::from(text(quality) == "F");
            assert_eq!(sold == &Json::Null, matches!(text(quality), "x" | "F"), "{}", row.encode());
        }
    }
    assert_eq!((withheld, unreliable), (81, 5));
}

#[test]
fn any_argument_is_a_usage_error() {
    for args in [&["--state", "TX"][..], &["prices"]] {
        run(args, 2);
    }
}
