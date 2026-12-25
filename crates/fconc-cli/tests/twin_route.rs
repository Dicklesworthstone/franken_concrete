//! `fconc twin route` against the answers that `tools/twin/route_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/route_answers.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "route"]).args(args).output().unwrap();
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

/// Dollars and cents as cents.
fn cents(value: &Json) -> i64 {
    text(value).replace('.', "").parse().unwrap()
}

/// What a usage error says.
fn refused(response: &Json) -> &str {
    text(field(field(response, "data"), "error"))
}

const PARTS: [&str; 8] = ["ways", "nation", "places", "within", "cheapest_for", "terminals", "markets", "map"];

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 8);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (run(&args, 0), field(answer, "data"));
        let data = field(&response, "data");
        // What the question does not ask for is null, and everything else is the program's to the last cent.
        for part in PARTS {
            assert_eq!(field(data, part), expected.get(part).unwrap_or(&Json::Null), "{args:?}: {part}");
        }
        assert_eq!(expected.keys().len(), PARTS.iter().filter(|part| *field(data, part) != Json::Null).count());
    }
}

#[test]
fn a_barge_down_the_river_beats_the_truck_until_the_terminal_costs_too_much() {
    let to_memphis = |more: &[&str]| run(&[&["--from", "2300284", "--to", "47157"][..], more].concat(), 0);
    let first = to_memphis(&[]);
    let data = field(&first, "data");
    assert_eq!(text(field(field(data, "from"), "name")), "Amrize Ste Genevieve Plant");
    assert_eq!(text(field(field(data, "to"), "name")), "Shelby");
    let [barge, truck, rail] = items(field(data, "ways")) else { panic!("three ways expected") };
    assert_eq!([barge, truck, rail].map(|way| text(field(way, "way"))), ["barge", "truck", "rail"]);
    let spare = cents(field(barge, "terminal_may_cost"));
    assert!((spare - cents(field(truck, "dollars_per_t")) + cents(field(barge, "dollars_per_t"))).abs() <= 1);

    // One dollar below that price the barge is still the cheapest, and one dollar above it the truck is.
    for (charge, cheapest) in [(spare / 100 - 1, "barge"), (spare / 100 + 1, "truck")] {
        let response = to_memphis(&["--terminal", &charge.to_string()]);
        let data = field(&response, "data");
        assert_eq!(text(field(&items(field(data, "ways"))[0], "way")), cheapest, "{charge}");
        assert_eq!(text(field(field(data, "assumed"), "terminal_dollars_per_t")), format!("{charge}.00"));
    }
}

#[test]
fn the_map_holds_the_same_ways_as_the_other_questions() {
    let nation = run(&[], 0);
    let rows = items(field(field(&nation, "data"), "map"));
    assert_eq!(rows.len(), 3_108, "a way leads to every county");
    let of = |rows: &[Json], code: &str| -> Vec<Json> {
        items(rows.iter().find(|row| text(&items(row)[0]) == code).expect("a row for the county")).to_vec()
    };
    let shelby = of(rows, "47157");
    let to = run(&["--to", "47157"], 0);
    let first = &items(field(field(&to, "data"), "places"))[0];
    let terminal = field(field(first, "terminal"), "id");
    let same = [field(first, "dollars_per_t"), field(first, "way"), field(first, "id"), terminal];
    assert_eq!(shelby[1..].iter().collect::<Vec<_>>(), same);

    // One place alone: only the counties that it reaches, all from there, and nowhere for less than the nation's best.
    let from = run(&["--from", "2300284"], 0);
    let own = items(field(field(&from, "data"), "map"));
    assert!(own.len() < rows.len());
    for row in own {
        let [code, cost, _, place, _] = items(row) else { panic!("five fields expected") };
        assert_eq!(text(place), "2300284");
        assert!(cents(cost) >= cents(&of(rows, text(code))[1]), "{}", row.encode());
    }
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    for (args, says) in [
        (["--from", "9999999"], "No plant or port has the id"),
        (["--to", "4802"], "No county"),
        (["--to", "02020"], "No county"),
        (["--terminal", "5.001"], "at most two decimals"),
        (["--terminal", "1000.01"], "at most two decimals"),
        (["--terminal", ".50"], "at most two decimals"),
        (["--truck", "0"], "from 1 to 1000"),
        (["--rail", "1001"], "from 1 to 1000"),
        (["--barge", "+90"], "canonical decimal integer"),
        (["--by", "truck"], "Unknown option"),
    ] {
        let what = run(&args, 2);
        assert!(refused(&what).contains(says), "{args:?}: {}", what.encode());
    }
}

#[test]
fn it_is_a_model_and_says_so() {
    let response = run(&["--to", "48029"], 0);
    let data = field(&response, "data");
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(text(field(data, "scope")), "LeastCostNotObserved");
    assert_eq!(text(field(data, "county_tons")), "ModelBasedDisaggregation");
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}
