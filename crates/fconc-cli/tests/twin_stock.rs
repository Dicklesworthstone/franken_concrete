//! `fconc twin stock` against the answers that `tools/twin/stock_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/stock_answers.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "stock"]).args(args).output().unwrap();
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

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 8);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (run(&args, 0), field(answer, "data"));
        for part in ["districts", "years", "stopped"] {
            assert_eq!(field(field(&response, "data"), part), field(expected, part), "{args:?}: {part}");
        }
    }
}

#[test]
fn each_year_starts_and_ends_with_a_count_and_the_next_one_goes_on_from_it() {
    let all = run(&[], 0);
    for district in items(field(field(&all, "data"), "districts")) {
        let response = run(&["--district", text(field(district, "name"))], 0);
        let years = items(field(field(&response, "data"), "years"));
        assert_eq!(years.len() as i64, number(field(district, "years")));
        for row in years {
            let ratio = text(field(row, "cement_per_clinker")).replace('.', "").parse::<i64>().unwrap();
            let stock = items(field(row, "stock"));
            assert_eq!(stock.len(), 13);
            for (end, month) in [(0, 0), (1, 12)] {
                let (cement, clinker) = (&items(field(row, "cement"))[end], &items(field(row, "clinker"))[end]);
                // The ratio has three decimals, so the clinker is off by a two-thousandth at most.
                let off = 1000 * (number(&stock[month]) - number(cement)) - ratio * number(clinker);
                assert!(off.abs() <= number(clinker) / 2 + 1000, "{}", row.encode());
            }
        }
        for pair in years.windows(2) {
            if number(field(&pair[1], "year")) == number(field(&pair[0], "year")) + 1 {
                for kind in ["cement", "clinker"] {
                    assert_eq!(items(field(&pair[0], kind))[1], items(field(&pair[1], kind))[0], "{kind}");
                }
            }
        }
    }
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    let all = run(&[], 0);
    let [left_out, ..] = items(field(field(&all, "data"), "left_out")) else { panic!("a year is left out") };
    let [district, year, _] = items(left_out) else { panic!("a district, a year and a reason expected") };
    for (args, says) in [
        (vec!["--district", "Ohio"], "No district is called \"Ohio\""),
        (vec!["--year", "2004"], "from 2005 to 2023"),
        (vec!["--year", "2024"], "from 2005 to 2023"),
        (vec!["--district", text(district), "--year", text(year)], "`left_out` lists for the district"),
        (vec!["--month", "3"], "Unknown option"),
        (vec!["--district", "Kansas", "--kilns", "4", "--from", "2023-03"], "--kilns is from 1 to 3"),
        (vec!["--district", "Kansas", "--kilns", "0", "--from", "2023-03"], "--kilns is from 1 to 3"),
        (vec!["--district", "Kansas", "--kilns", "1", "--from", "2023-11", "--months", "3"], "--months is from 1 to 2"),
        (vec!["--district", "Kansas", "--kilns", "1", "--from", "2024-01"], "--from is a month such as 2023-03"),
        (vec!["--district", "Kansas", "--kilns", "1", "--from", "2023-3"], "--from is a month such as 2023-03"),
        (vec!["--district", "Kansas", "--kilns", "1", "--from", "2023"], "--from is a month such as 2023-03"),
        (vec!["--district", "Kansas", "--kilns", "1"], "--kilns goes with"),
        (vec!["--district", "Kansas", "--months", "2"], "--kilns goes with"),
        (vec!["--kilns", "1", "--from", "2023-03"], "--kilns goes with"),
        (vec!["--district", "Kansas", "--year", "2023", "--kilns", "1", "--from", "2023-03"], "--kilns goes with"),
    ] {
        let response = run(&args, 2);
        let what = text(field(field(&response, "data"), "error"));
        assert!(what.contains(says), "{args:?}: {what}");
    }
}

#[test]
fn a_kiln_that_stands_takes_its_share_from_the_stock_and_the_loss_stays() {
    let args = ["--district", "Michigan", "--kilns", "2", "--from", "2012-05", "--months", "4"];
    let response = run(&args, 0);
    // A kiln that never stopped is no observation, though the year is.
    let origins = field(field(&response, "epistemic"), "origins");
    assert_eq!(origins, &Json::Arr(vec![Json::str("CounterfactualInference")]));
    let data = field(&response, "data");
    let ([year], still) = (items(field(data, "years")), field(data, "stopped")) else { panic!("one year expected") };
    let lost: Vec<i64> = items(field(year, "stock"))
        .iter()
        .zip(items(field(still, "stock")))
        .map(|(was, left)| number(was) - number(left))
        .collect();
    assert_eq!(lost[..5], [0; 5]);
    assert!(lost.windows(2).all(|pair| pair[0] <= pair[1]), "{lost:?}");
    assert_eq!(lost[8..], [number(field(still, "cement_lost")); 5]);
    let made: i64 = items(field(year, "clinker_made"))[4..8].iter().map(number).sum();
    let share = 2 * made / number(field(year, "kilns"));
    assert!((number(field(still, "clinker_lost")) - share).abs() <= 1);
}

#[test]
fn it_is_an_estimate_between_public_counts_and_says_so() {
    let response = run(&[], 0);
    let (data, epistemic) = (field(&response, "data"), field(&response, "epistemic"));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(text(field(data, "scope")), "StocksBetweenYearlyCounts");
    assert_eq!((items(field(data, "districts")).len(), field(data, "years")), (18, &Json::Null));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}
