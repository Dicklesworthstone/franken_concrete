//! Commercial option and dispatch capacity known answers, through the public Sim verb.
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const FIXTURE: &str = include_str!("../../../fixtures/market/reservation.json");

fn run(name: &str, input: &str, exit: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("market-reserve-{name}.json"));
    std::fs::write(&path, input).unwrap();
    let out =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["market", "reserve", "--input"]).arg(path).output().unwrap();
    assert_eq!(out.status.code(), Some(exit), "{}", String::from_utf8_lossy(&out.stdout));
    Json::parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap()
}

fn field<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, name| value.get(name).unwrap())
}

fn ratio(n: &str, d: &str) -> Json {
    Json::obj(vec![("numerator", Json::str(n)), ("denominator", Json::str(d))])
}

#[test]
fn paid_hold_and_competing_uses_of_one_plant_day() {
    let envelope = run("fixture", FIXTURE, 0);
    let data = field(&envelope, &["data"]);
    assert_eq!(field(data, &["reserved", "nonrefundable_fee_cash"]), &ratio("600", "1"));
    assert_eq!(field(data, &["reserved", "delivered_revenue"]), &ratio("0", "1"));
    for (branch, status, allocated, available) in [
        ("reserved", "Reserved", "100", "0"),
        ("converted", "Ordered", "100", "0"),
        ("expired", "Expired", "0", "100"),
        ("firm", "Ordered", "100", "0"),
    ] {
        let pos = field(data, &[branch, "position"]);
        assert_eq!(field(pos, &["status"]), &Json::str(status));
        assert_eq!(field(pos, &["allocated_yd3"]), &Json::str(allocated));
        assert_eq!(field(pos, &["available_yd3"]), &Json::str(available));
    }
    assert_eq!(
        field(data, &["reserved", "position", "allocation_id"]),
        field(data, &["converted", "position", "allocation_id"])
    );
    assert_eq!(field(data, &["converted", "position", "order"]), &Json::str("awarded-job"));
    assert_eq!(field(data, &["expired", "position", "at_us"]), &Json::str("43200000000"));
    for (branch, axis, amount) in [
        ("converted", "fee_credit_if_fulfilled", "600"),
        ("converted", "invoice_balance_if_fulfilled", "9400"),
        ("converted", "margin_if_fulfilled", "6000"),
        ("expired", "margin", "1600"),
        ("firm", "margin_if_fulfilled", "4000"),
    ] {
        assert_eq!(field(data, &[branch, axis]), &ratio(amount, "1"));
    }
    assert_eq!(field(data, &["break_even", "probability"]), &ratio("6", "11"));
    let Json::Arr(rows) = field(data, &["valuations"]) else { panic!("missing valuations") };
    assert_eq!(rows.len(), 3);
    for (row, (margin, choice)) in rows.iter().zip([("3800", "Firm"), ("4000", "Tie"), ("4240", "Reserve")]) {
        assert_eq!(field(row, &["expected_reserve_margin"]), &ratio(margin, "1"));
        assert_eq!(field(row, &["choice"]), &Json::str(choice));
    }
}

#[test]
fn fee_credit_and_salvage_change_the_conversion_threshold() {
    let no_fee = FIXTURE.replace("\"option_fee\": \"600\"", "\"option_fee\": \"0\"");
    assert_eq!(field(&run("no-fee", &no_fee, 0), &["data", "break_even", "probability"]), &ratio("3", "5"));
    let no_salvage = no_fee.replace("\"salvage_margin\": \"1000\"", "\"salvage_margin\": \"0\"");
    assert_eq!(field(&run("no-salvage", &no_salvage, 0), &["data", "break_even", "probability"]), &ratio("2", "3"));
    let extra_fee = FIXTURE.replace("\"credit_on_conversion\": true", "\"credit_on_conversion\": false");
    let envelope = run("uncredited", &extra_fee, 0);
    assert_eq!(field(&envelope, &["data", "converted", "fee_credit_if_fulfilled"]), &ratio("0", "1"));
    assert_eq!(field(&envelope, &["data", "converted", "margin_if_fulfilled"]), &ratio("6600", "1"));
    assert_eq!(field(&envelope, &["data", "break_even", "probability"]), &ratio("12", "25"));
}

#[test]
fn ties_and_dominance_include_falling_reservation_values() {
    let descending = FIXTURE
        .replace("\"salvage_margin\": \"1000\"", "\"salvage_margin\": \"7400\"")
        .replace("\"firm_margin\": \"4000\"", "\"firm_margin\": \"7000\"");
    let envelope = run("descending", &descending, 0);
    assert_eq!(field(&envelope, &["data", "break_even", "probability"]), &ratio("1", "2"));
    let Json::Arr(rows) = field(&envelope, &["data", "valuations"]) else { panic!("missing valuations") };
    assert_eq!(field(&rows[0], &["choice"]), &Json::str("Tie"));
    assert_eq!(field(&rows[2], &["choice"]), &Json::str("Firm"));
    let flat = FIXTURE.replace("\"salvage_margin\": \"1000\"", "\"salvage_margin\": \"5400\"");
    assert_eq!(field(&run("dominates", &flat, 0), &["data", "break_even", "kind"]), &Json::str("None"));
    let tied = flat.replace("\"firm_margin\": \"4000\"", "\"firm_margin\": \"6000\"");
    assert_eq!(field(&run("all-tied", &tied, 0), &["data", "break_even", "kind"]), &Json::str("All"));
}

#[test]
fn refused_terms_and_infeasible_exercise_are_visible_to_operators() {
    let late = FIXTURE.replace("\"exercise_at_us\": \"3600000000\"", "\"exercise_at_us\": \"43200000000\"");
    assert!(field(&run("late", &late, 3), &["refusal"]).encode().contains("866"));
    for (name, input) in [
        ("bad-probability", FIXTURE.replace("\"0.6\"", "\"1.1\"")),
        ("over-credit", FIXTURE.replace("\"option_fee\": \"600\"", "\"option_fee\": \"10001\"")),
    ] {
        assert!(field(&run(name, &input, 3), &["refusal"]).encode().contains("InfeasibleAction"));
    }
}
