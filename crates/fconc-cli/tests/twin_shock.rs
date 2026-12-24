//! `fconc twin shock` against the archived table and the answers of `tools/twin/shock_table.py`.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/shock.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "shock"]).args(args).output().unwrap();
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

fn column(rows: &Json, key: &str) -> Vec<i64> {
    items(rows).iter().map(|row| number(field(row, key))).collect()
}

/// The tons are `ANSWERS` in `tools/twin/test_shock_table.py`.
#[test]
fn a_stopped_kiln_costs_what_the_second_program_says() {
    let response = run(&["--district", "Kansas", "--kilns", "1", "--from", "2026-03", "--months", "2"], 0);
    let data = field(&response, "data");
    let loss = field(data, "loss");
    let months = field(loss, "by_month");
    assert_eq!(column(months, "clinker_lost"), [32533, 54234, 0, 0, 0, 0, 0]);
    assert_eq!(column(months, "shipped_less"), [2676, 7573, 7492, 5676, 4610, 4012, 2372]);
    let named: Vec<&str> = items(months).iter().map(|row| text(field(row, "month"))).collect();
    assert_eq!(named, ["2026-03", "2026-04", "2026-05", "2026-06", "2026-07", "2026-08", "2026-09"]);
    let of = |key: &str| number(field(loss, key));
    assert_eq!((of("clinker_lost"), of("shipped_less")), (86767, 34411));
    assert_eq!((of("low"), of("high")), (24972, 43850));
    assert_eq!(field(data, "demand"), &Json::Null);
    let [kansas] = items(field(data, "origins")) else { panic!("one district expected") };
    // 97,599 t and 162,703 t of clinker, of 61 days at 7,900 t.
    assert_eq!(text(field(kansas, "kilns_used_percent")), "54.0");
    assert_eq!((text(field(kansas, "kilns")), field(kansas, "change")), ("3", &Json::Null));
}

/// The tons are `MOVES` in `tools/twin/test_shock_table.py`.
#[test]
fn a_state_that_takes_less_is_felt_where_the_second_program_says() {
    let ask = |percent: &str| run(&["--state", "TX", "--percent", percent, "--from", "2026-03", "--months", "2"], 0);
    let less = ask("-10");
    let data = field(&less, "data");
    let change = column(field(data, "origins"), "change");
    assert_eq!(
        change,
        [
            -11, -590, -361, -49, -699, -9305, -8271, -512, -363, -117, -4988, -17271, -109096, -86780, -2920, -193,
            -2552, -174, -82079
        ]
    );
    let demand = field(data, "demand");
    assert_eq!(change.iter().sum::<i64>(), number(field(demand, "change")));
    assert_eq!(field(data, "loss"), &Json::Null);
    let north = &items(field(data, "origins"))[12];
    assert_eq!(text(field(north, "name")), "Texas, northern");
    let share = 1000.0 * 109_096.0 / number(field(north, "shipped")) as f64;
    assert_eq!(text(field(north, "change_percent")), format!("-{:.1}", share.round() / 10.0));
    let more = ask("10");
    let grown = column(field(field(&more, "data"), "origins"), "change");
    assert_eq!(grown, change.iter().map(|tons| -tons).collect::<Vec<_>>());
}

#[test]
fn without_a_change_it_shows_the_year_and_what_can_be_asked() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let table = Json::parse(TABLE).unwrap();
    assert_eq!(field(data, "months"), field(&table, "year"));
    assert_eq!(field(data, "checks"), field(&table, "checks"));
    assert_eq!((field(data, "demand"), field(data, "loss")), (&Json::Null, &Json::Null));
    let (ours, theirs) = (items(field(data, "origins")), items(field(&table, "origins")));
    assert_eq!((ours.len(), theirs.len()), (19, 19));
    for (row, archived) in ours.iter().zip(theirs) {
        assert_eq!(field(row, "name"), field(archived, "name"));
        let shipped: i64 = items(field(archived, "shipped")).iter().map(number).sum();
        assert_eq!(number(field(row, "shipped")), shipped);
        assert_eq!(field(row, "change"), &Json::Null);
    }
    let imports = &ours[18];
    for key in ["kilns", "kilns_used_percent", "days_of_maintenance", "clinker_stock", "cement_stock"] {
        assert_eq!(field(imports, key), &Json::Null, "{key}");
    }
}

#[test]
fn it_is_an_inference_dated_by_its_evidence() {
    let response = run(&["--district", "Florida", "--kilns", "10", "--from", "2026-08"], 0);
    let data = field(&response, "data");
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(data, "last_evidence_us"), field(&Json::parse(TABLE).unwrap(), "last_evidence_us"));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
    // The months after the change run on past the last month that USGS has reported.
    let months = items(field(field(data, "loss"), "by_month"));
    assert_eq!((months.len(), text(field(&months[5], "month"))), (6, "2027-01"));
}

#[test]
fn what_cannot_be_asked_is_a_usage_error() {
    for args in [
        &["--state", "TX"][..],
        &["--percent", "5"],
        &["--district", "Kansas"],
        &["--kilns", "1"],
        &["--state", "TX", "--percent", "5", "--district", "Kansas", "--kilns", "1"],
        &["--state", "HI", "--percent", "5"],
        &["--state", "tx", "--percent", "5"],
        &["--state", "TX", "--percent", "101"],
        &["--state", "TX", "--percent", "2.5"],
        &["--district", "Kansas", "--kilns", "4"],
        &["--district", "Kansas", "--kilns", "0"],
        &["--district", "kansas", "--kilns", "1"],
        &["--district", "imports", "--kilns", "1"],
        &["--district", "Kansas", "--kilns", "1", "--from", "2025-08"],
        &["--district", "Kansas", "--kilns", "1", "--from", "2026-08", "--months", "2"],
        &["--district", "Kansas", "--kilns", "1", "--months", "0"],
        &["--months", "3"],
        &["--from", "2026-03"],
        &["extra"],
    ] {
        run(args, 2);
    }
}
