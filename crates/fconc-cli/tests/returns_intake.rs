//! Explicit later returns enter custody once, and failed intake cannot publish an empty inventory.
use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

const INPUT: &str = include_str!("../../../fixtures/returns/intake.json");

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object for {key}") };
    &mut fields.iter_mut().find(|(name, _)| name == key).expect("existing field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("expected array: {}", value.encode()) };
    items
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("expected array") };
    items
}

fn row<'a>(value: &'a Json, collection: &str, id: &str) -> &'a Json {
    items(field(value, collection)).iter().find(|row| field(row, "id") == &Json::str(id)).expect("existing row")
}

fn exact(numerator: i128, denominator: i128) -> Json {
    let value = Rational::new(numerator, denominator).unwrap();
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}

fn temp(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("returns-intake-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn save(name: &str, value: &Json) -> PathBuf {
    temp(name, &value.encode())
}

fn run(path: &Path, exit: i32) -> Json {
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["load", "returns", "--input"]).arg(path).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "{raw}");
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    let response = Json::parse(&raw).unwrap();
    assert_eq!(field(&response, "exit"), &Json::Int(i128::from(exit)));
    assert_eq!(field(field(&response, "world"), "kind"), &Json::str("Sim"));
    assert_eq!(field(field(&response, "epistemic"), "decision_grade"), &Json::Bool(false));
    response
}

fn scenario() -> Json {
    Json::parse(INPUT).unwrap()
}

fn arrival() -> Json {
    let mut input = scenario();
    items_mut(field_mut(&mut input, "events")).truncate(2);
    input
}

fn arrival_lot(input: &mut Json) -> &mut Json {
    field_mut(&mut items_mut(field_mut(input, "events"))[1], "lot")
}

fn append(input: &mut Json, event: Json) {
    items_mut(field_mut(input, "events")).push(event);
}

fn refused(response: &Json, code: u16) {
    assert!(field(response, "refusal").encode().contains(&format!("FCONC-REF-{code}")), "{}", response.encode());
    let data = field(response, "data");
    assert!(data.get("custody").is_none(), "a refused intake cannot publish an apparently complete custody map");
    assert!(data.get("evaluation").is_none(), "a refused intake cannot publish a completed replay audit");
}

fn closed(data: &Json) {
    let balance = field(data, "balances");
    for field_name in ["concrete_mass_residual_ug", "contained_water_residual_ug", "wash_water_residual_ug"] {
        assert_eq!(field(balance, field_name), &Json::str("0"));
    }
    assert_eq!(field(balance, "carrying_cost_residual_quanta"), &exact(0, 1));
}

#[test]
fn later_expired_intake_and_permitted_cleanup_conserve_received_material_and_cost() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/returns/intake.json");
    let response = run(&path, 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "supplied"), &scenario());
    assert_eq!(field(data, "unique_events"), &Json::str("4"));
    assert_eq!(field(data, "duplicate_events"), &Json::str("1"));
    assert_eq!(field(data, "refused_events"), &Json::str("0"));
    assert_eq!(field(data, "custody_history_complete"), &Json::Bool(true));
    assert_eq!(field(data, "custody_history_scope"), &Json::str("SuppliedOpeningLotsAndRecordedIntakes"));
    assert_eq!(field(data, "inventory_completeness_authenticated"), &Json::Bool(false));
    assert_eq!(field(data, "permission_to_release"), &Json::Bool(false));
    assert!(items(field(data, "custody")).is_empty());
    let balance = field(data, "balances");
    assert_eq!(field(field(balance, "opening"), "mass_ug"), &Json::str("0"));
    assert_eq!(field(field(balance, "received"), "mass_ug"), &Json::str("4000000000000"));
    assert_eq!(field(field(balance, "received"), "physical_water_ug"), &Json::str("400000000000"));
    assert_eq!(field(field(balance, "active"), "mass_ug"), &Json::str("0"));
    assert_eq!(field(field(balance, "terminal"), "mass_ug"), &Json::str("4000000000000"));
    assert_eq!(field(balance, "received_carrying_cost_quanta"), &exact(250_000_000, 1));
    assert_eq!(field(balance, "terminal_carrying_cost_quanta"), &exact(250_000_000, 1));
    assert_eq!(field(balance, "incurred_cost_quanta"), &exact(25_000_000, 1));
    let received = field(field(row(data, "events", "receive-return-1"), "receipt"), "received");
    assert_eq!(field(received, "lot"), &Json::str("received-return-1"));
    assert_eq!(field(received, "source_load"), &Json::str("load-return-1"));
    assert_eq!(field(received, "truck"), &Json::str("truck-return-1"));
    assert_eq!(field(received, "job"), &Json::str("job-return-1"));
    assert_eq!(field(field(received, "amount"), "mass_ug"), &Json::str("4000000000000"));
    let lot = row(data, "lots", "received-return-1");
    assert_eq!(field(lot, "created_by"), &Json::str("receive-return-1"));
    assert_eq!(field(lot, "created_at_us"), &Json::str("1200000000"));
    assert_eq!(field(lot, "first_contact_us"), &Json::str("300000000"));
    assert_eq!(field(lot, "fresh_until_us"), &Json::str("900000000"));
    closed(data);
}

#[test]
fn expired_arrival_still_occupies_its_source_truck_until_recorded_cleanup() {
    let response = run(&save("occupied-expired", &arrival()), 0);
    let data = field(&response, "data");
    let custody = items(field(data, "custody"));
    assert_eq!(custody.len(), 1);
    assert_eq!(field(&custody[0], "truck"), &Json::str("truck-return-1"));
    assert_eq!(field(&custody[0], "mass_ug"), &Json::str("4000000000000"));
    let lot = row(data, "lots", "received-return-1");
    assert_eq!(field(field(lot, "status"), "kind"), &Json::str("Quarantined"));
    assert_eq!(field(lot, "physical_age_at_observation_us"), &Json::str("900000000"));
    assert_eq!(field(field(field(data, "balances"), "active"), "mass_ug"), &Json::str("4000000000000"));
    closed(data);
}

#[test]
fn invalid_intake_aborts_instead_of_publishing_empty_truck_custody() {
    let mut input = arrival();
    *field_mut(arrival_lot(&mut input), "source_mass_ug") = Json::str("1");
    let response = run(&save("invalid-source-mass", &input), 3);
    refused(&response, 226);
    assert!(field(&response, "data").encode().contains("receive-return-1"));
}

#[test]
fn later_receipt_cannot_put_a_second_source_on_an_occupied_truck() {
    let mut input = arrival();
    let mut second = items(field(&input, "events"))[1].clone();
    *field_mut(&mut second, "id") = Json::str("receive-return-2");
    *field_mut(&mut second, "at_us") = Json::str("1200000001");
    let lot = field_mut(&mut second, "lot");
    *field_mut(lot, "id") = Json::str("received-return-2");
    *field_mut(lot, "source_load") = Json::str("load-return-2");
    *field_mut(lot, "source_ticket") = Json::str("ticket-return-2");
    append(&mut input, second);
    refused(&run(&save("occupied-second-source", &input), 3), 866);
}

#[test]
fn original_source_cannot_be_received_again_after_its_first_return_is_disposed() {
    let mut input = scenario();
    let mut second = items(field(&input, "events"))[1].clone();
    *field_mut(&mut second, "id") = Json::str("receive-again");
    *field_mut(&mut second, "at_us") = Json::str("1320000000");
    *field_mut(field_mut(&mut second, "lot"), "id") = Json::str("aliased-return");
    append(&mut input, second);
    refused(&run(&save("source-reimport", &input), 3), 231);
}

#[test]
fn exact_retry_after_cleanup_returns_the_original_receipt_without_reopening_custody() {
    let mut input = scenario();
    let retry = items(field(&input, "events"))[1].clone();
    append(&mut input, retry);
    let response = run(&save("retry-after-cleanup", &input), 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "unique_events"), &Json::str("4"));
    assert_eq!(field(data, "duplicate_events"), &Json::str("2"));
    assert_eq!(field(data, "last_observed_us"), &Json::str("1320000000"));
    assert!(items(field(data, "custody")).is_empty());
    let events = items(field(data, "events"));
    let retry = events.last().unwrap();
    assert_eq!(field(retry, "replayed"), &Json::Bool(true));
    assert_eq!(field(retry, "receipt"), field(&events[1], "receipt"));
    assert_eq!(field(field(field(data, "balances"), "received"), "mass_ug"), &Json::str("4000000000000"));
    closed(data);
}

#[test]
fn disposition_refusal_remains_inspectable_and_does_not_invalidate_successful_intake() {
    let mut input = scenario();
    *field_mut(&mut items_mut(field_mut(&mut input, "events"))[3], "authority") = Json::Null;
    let response = run(&save("refused-disposal", &input), 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "custody_history_complete"), &Json::Bool(true));
    assert_eq!(field(data, "refused_events"), &Json::str("1"));
    let refusal = row(data, "events", "dispose-return-1");
    assert_eq!(field(refusal, "outcome"), &Json::str("Refused"));
    assert_eq!(field(refusal, "refusal"), &Json::str("FCONC-REF-118"));
    assert_eq!(field(&items(field(data, "custody"))[0], "mass_ug"), &Json::str("4000000000000"));
    assert_eq!(field(field(field(data, "balances"), "terminal"), "mass_ug"), &Json::str("0"));
    closed(data);
}

#[test]
fn opening_and_received_material_are_separate_inflows_with_one_combined_conservation_balance() {
    let mut input = scenario();
    let mut opening = field(&items(field(&input, "events"))[1], "lot").clone();
    *field_mut(&mut opening, "id") = Json::str("opening-other-source");
    *field_mut(&mut opening, "source_load") = Json::str("load-opening");
    *field_mut(&mut opening, "source_ticket") = Json::str("ticket-opening");
    *field_mut(&mut opening, "truck") = Json::str("truck-opening");
    *field_mut(field_mut(&mut opening, "reading"), "at_us") = Json::str("600000000");
    *field_mut(&mut input, "as_of_us") = Json::str("600000000");
    *field_mut(&mut input, "opening_lots") = Json::Arr(vec![opening]);
    let response = run(&save("opening-plus-intake", &input), 0);
    let data = field(&response, "data");
    let balance = field(data, "balances");
    for section in ["opening", "received", "active", "terminal"] {
        assert_eq!(field(field(balance, section), "mass_ug"), &Json::str("4000000000000"));
    }
    assert_eq!(field(balance, "opening_carrying_cost_quanta"), &exact(250_000_000, 1));
    assert_eq!(field(balance, "received_carrying_cost_quanta"), &exact(250_000_000, 1));
    assert_eq!(field(&items(field(data, "custody"))[0], "truck"), &Json::str("truck-opening"));
    closed(data);
}

#[test]
fn receive_uses_closed_nested_records_and_requires_explicit_nullable_metadata() {
    for variant in ["event-extra", "lot-extra", "missing-authority"] {
        let mut input = arrival();
        let receive = &mut items_mut(field_mut(&mut input, "events"))[1];
        match variant {
            "event-extra" => {
                let Json::Obj(fields) = receive else { unreachable!() };
                fields.push(("trust_missing_inventory".into(), Json::Bool(true)));
            }
            "lot-extra" => {
                let Json::Obj(fields) = field_mut(receive, "lot") else { unreachable!() };
                fields.push(("reset_age".into(), Json::Bool(true)));
            }
            _ => {
                let Json::Obj(fields) = field_mut(receive, "lot") else { unreachable!() };
                fields.retain(|(key, _)| key != "reuse_authority");
            }
        }
        let response = run(&save(variant, &input), 2);
        assert!(field(&response, "data").get("custody").is_none());
    }
}

#[test]
fn nested_receive_quantities_preserve_exact_wire_values_and_reject_duplicate_keys() {
    let mut input = arrival();
    let lot = arrival_lot(&mut input);
    *field_mut(lot, "mass_ug") = Json::str("9007199254740993");
    *field_mut(lot, "source_mass_ug") = Json::str("9007199254740993");
    *field_mut(lot, "carrying_cost_quanta") = exact(1, 3);
    let response = run(&save("large-exact-intake", &input), 0);
    let data = field(&response, "data");
    assert_eq!(field(field(field(data, "balances"), "received"), "mass_ug"), &Json::str("9007199254740993"));
    assert_eq!(field(field(data, "balances"), "received_carrying_cost_quanta"), &exact(1, 3));
    closed(data);
    *field_mut(arrival_lot(&mut input), "mass_ug") = Json::Int(9_007_199_254_740_993);
    refused(&run(&save("numeric-intake-mass", &input), 3), 175);
    let raw = arrival().encode().replacen(
        "\"source_load\":\"load-return-1\"",
        "\"source_load\":\"load-return-1\",\"source_load\":\"load-return-1\"",
        1,
    );
    refused(&run(&temp("duplicate-intake-key", &raw), 3), 175);
}
