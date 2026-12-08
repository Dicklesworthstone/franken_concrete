//! Rolling returned stock is conserved through an immutable opening boundary and event prefix.
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const BLOCKED: &str = include_str!("../../../fixtures/dispatch/return_qualified_routes.json");
const CLEARED: &str = include_str!("../../../fixtures/dispatch/return_cleared_routes.json");
const INTAKE: &str = include_str!("../../../fixtures/dispatch/return_intake_replan.json");

fn get<'a>(value: &'a Json, name: &str) -> &'a Json {
    value.get(name).unwrap_or_else(|| panic!("missing {name}: {}", value.encode()))
}

fn field<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object") };
    &mut fields.iter_mut().find(|(key, _)| key == name).expect("known field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("expected array: {}", value.encode()) };
    items
}

fn array(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("expected array") };
    items
}

fn advance(id: &str, at: i64) -> Json {
    Json::obj(vec![("id", Json::str(id)), ("at_us", Json::Str(at.to_string())), ("kind", Json::str("advance"))])
}

fn inventory(value: &mut Json) -> &mut Json {
    field(value, "returned_inventory")
}

fn events(value: &mut Json) -> &mut Vec<Json> {
    array(field(inventory(value), "events"))
}

fn fixture() -> Json {
    let mut initial = Json::parse(BLOCKED).unwrap();
    // Remove the already elapsed, unselected alternative from the common candidate universe.
    array(field(&mut initial, "load_evidence")).retain(|row| get(row, "truck") != &Json::str("T-heavy"));
    let load = &mut array(field(&mut array(field(&mut initial, "pours"))[0], "loads"))[0];
    array(field(load, "eligible")).retain(|row| get(row, "truck") != &Json::str("T-heavy"));
    let material = &mut array(field(&mut array(field(&mut initial, "tickets"))[0], "materials"))[0];
    array(field(material, "turn_forecasts")).retain(|row| get(row, "truck") != &Json::str("T-heavy"));
    *field(&mut initial, "as_of_us") = Json::str("30000000");
    events(&mut initial).push(advance("observe-opening", 30_000_000));
    let mut current = initial.clone();
    *field(&mut current, "as_of_us") = Json::str("60000000");
    let cleared = Json::parse(CLEARED).unwrap();
    let mut disposal = items(get(get(&cleared, "returned_inventory"), "events"))[0].clone();
    *field(&mut disposal, "at_us") = Json::str("60000000");
    events(&mut current).push(disposal);
    Json::obj(vec![
        ("schema", Json::str("fconc.dispatch.qualified-replan.v1")),
        ("initial", initial),
        ("selection", Json::Arr(vec![Json::obj(vec![("pour", Json::str("deck")), ("trips", Json::Null)])])),
        (
            "revisions",
            Json::Arr(vec![Json::obj(vec![
                ("id", Json::str("dispose-and-replan")),
                ("scenario", current),
                ("freeze_until_us", Json::str("60000000")),
                ("frozen", Json::Arr(vec![])),
            ])]),
        ),
    ])
}

fn revision(doc: &mut Json) -> &mut Json {
    field(&mut array(field(doc, "revisions"))[0], "scenario")
}

fn run(name: &str, doc: &Json, exit: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("return-replan-{name}.json"));
    std::fs::write(&path, doc.encode()).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["dispatch", "replan", "--input"]).arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(exit), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    Json::parse(&raw).unwrap()
}

fn refuse(name: &str, doc: &Json) {
    let output = run(name, doc, 3);
    assert!(get(&output, "refusal").encode().contains("FCONC-REF-606"), "{}", output.encode());
}

fn report(output: &Json) -> &Json {
    &items(get(get(output, "data"), "revisions"))[0]
}

#[test]
fn a_new_return_received_after_opening_blocks_its_truck_until_recorded_disposal() {
    let output = run("intake-during-replay", &Json::parse(INTAKE).unwrap(), 0);
    let reports = items(get(get(&output, "data"), "revisions"));
    assert_eq!(get(&reports[0], "complete_pour_yd3"), &Json::str("0"));
    let occupied = get(&reports[0], "return_qualification");
    assert_eq!(get(&items(get(occupied, "trucks"))[0], "mass_ug"), &Json::str("5000000000000"));
    let received = get(get(get(occupied, "inventory"), "balances"), "received");
    assert_eq!(get(received, "mass_ug"), &Json::str("5000000000000"));
    assert_eq!(get(&reports[1], "complete_pour_yd3"), &Json::str("8"));
    let cleared = get(&reports[1], "return_qualification");
    assert!(items(get(cleared, "trucks")).is_empty());
    assert_eq!(get(get(get(cleared, "inventory"), "balances"), "received"), received);
    let trip = &items(get(&items(get(&reports[1], "pours"))[0], "trips"))[0];
    assert_eq!(get(trip, "truck"), &Json::str("T-ok"));
    assert_eq!(get(get(get(trip, "return_audit_ref"), "snapshot"), "id"), &Json::str("truck-cleared"));
}

#[test]
fn a_failed_new_intake_cannot_leave_an_apparently_empty_truck_dispatchable() {
    let mut doc = Json::parse(INTAKE).unwrap();
    array(field(&mut doc, "revisions")).truncate(1);
    let received = &mut events(revision(&mut doc))[1];
    *field(field(received, "lot"), "source_mass_ug") = Json::str("1");
    let output = run("failed-intake-refuses-dispatch", &doc, 3);
    assert_ne!(get(&output, "refusal"), &Json::Null);
}

#[test]
fn an_accepted_intake_cannot_be_deleted_from_the_next_revision() {
    let mut doc = Json::parse(INTAKE).unwrap();
    let next = field(&mut array(field(&mut doc, "revisions"))[1], "scenario");
    events(next).remove(1);
    refuse("drop-recorded-intake", &doc);
}

#[test]
fn an_appended_complete_handoff_releases_custody_for_new_dispatch() {
    let output = run("complete-handoff", &fixture(), 0);
    let data = get(&output, "data");
    assert_eq!(get(data, "conduct_scope"), &Json::str("SuppliedRollingReturnCustodyTicketAndLoadChecks"));
    assert_eq!(get(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(get(&items(get(data, "initial_pours"))[0], "status"), &Json::str("Waitlisted"));
    let report = report(&output);
    assert_eq!(get(report, "complete_pour_yd3"), &Json::str("8"));
    assert_eq!(get(&items(get(report, "pours"))[0], "status"), &Json::str("Scheduled"));
    let custody = get(report, "return_qualification");
    assert!(items(get(custody, "trucks")).is_empty());
    assert_eq!(items(get(get(custody, "inventory"), "charges")).len(), 1);
    assert_eq!(get(get(custody, "continuity"), "retained_events"), &Json::str("1"));
    assert_eq!(get(get(custody, "continuity"), "previous_observed_us"), &Json::str("30000000"));
}

#[test]
fn advancing_time_without_disposition_keeps_the_entire_truck_occupied() {
    let mut doc = fixture();
    events(revision(&mut doc))[1] = advance("no-cleanup", 60_000_000);
    let output = run("expiry-is-not-clearance", &doc, 0);
    let report = report(&output);
    assert_eq!(get(report, "complete_pour_yd3"), &Json::str("0"));
    assert_eq!(get(&items(get(report, "pours"))[0], "status"), &Json::str("Waitlisted"));
    let custody = get(report, "return_qualification");
    assert_eq!(get(&items(get(custody, "trucks"))[0], "mass_ug"), &Json::str("5000000000000"));
}

#[test]
fn opening_inventory_cannot_be_dropped_to_free_a_truck() {
    let mut doc = fixture();
    array(field(inventory(revision(&mut doc)), "opening_lots")).clear();
    events(revision(&mut doc)).truncate(1);
    events(revision(&mut doc)).push(advance("erase-and-advance", 60_000_000));
    refuse("drop-opening", &doc);
}

#[test]
fn opening_mass_and_source_evidence_cannot_be_rewritten() {
    for (name, replacement) in [("mass_ug", "1000"), ("source_evidence", "replacement-evidence")] {
        let mut doc = fixture();
        let opening = &mut array(field(inventory(revision(&mut doc)), "opening_lots"))[0];
        *field(opening, name) = Json::str(replacement);
        refuse(name, &doc);
    }
}

#[test]
fn prior_event_receipts_cannot_be_dropped_or_rewritten() {
    let mut dropped = fixture();
    events(revision(&mut dropped)).remove(0);
    refuse("drop-event", &dropped);
    let mut changed = fixture();
    *field(&mut events(revision(&mut changed))[0], "id") = Json::str("rewritten-observation");
    refuse("rewrite-event", &changed);
}

#[test]
fn prior_events_cannot_be_reordered() {
    let mut doc = fixture();
    events(field(&mut doc, "initial")).push(advance("second-opening-observation", 30_000_000));
    events(revision(&mut doc)).insert(1, advance("second-opening-observation", 30_000_000));
    events(revision(&mut doc)).swap(0, 1);
    refuse("reorder-events", &doc);
}

#[test]
fn money_axes_and_initial_observation_boundary_remain_immutable() {
    let mut money = fixture();
    *field(field(inventory(revision(&mut money)), "money"), "currency") = Json::str("CAD");
    refuse("money-axis", &money);
    let mut clock = fixture();
    *field(inventory(revision(&mut clock)), "as_of_us") = Json::str("1");
    refuse("opening-clock", &clock);
}

#[test]
fn appended_receipts_cannot_precede_the_previous_observation() {
    let mut doc = fixture();
    *field(&mut events(revision(&mut doc))[1], "at_us") = Json::str("29999999");
    refuse("backdated-disposal", &doc);
}

fn reverse_objects(value: &mut Json) {
    match value {
        Json::Obj(fields) => {
            for (_, value) in fields.iter_mut() {
                reverse_objects(value);
            }
            fields.reverse();
        }
        Json::Arr(values) => values.iter_mut().for_each(reverse_objects),
        _ => {}
    }
}

#[test]
fn json_object_key_order_does_not_break_inventory_continuity() {
    let mut doc = fixture();
    reverse_objects(inventory(revision(&mut doc)));
    let output = run("reordered-object-keys", &doc, 0);
    assert_eq!(get(report(&output), "complete_pour_yd3"), &Json::str("8"));
}

#[test]
fn appending_a_new_opening_load_is_not_an_intake_event() {
    let mut doc = fixture();
    let lots = array(field(inventory(revision(&mut doc)), "opening_lots"));
    let mut added = lots[0].clone();
    *field(&mut added, "id") = Json::str("new-return");
    *field(&mut added, "source_load") = Json::str("new-source");
    *field(&mut added, "truck") = Json::str("T-heavy");
    lots.push(added);
    refuse("opening-is-not-intake", &doc);
}
