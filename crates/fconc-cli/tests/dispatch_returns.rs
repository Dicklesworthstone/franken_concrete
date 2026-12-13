//! Returned concrete occupies dispatch trucks until an evidenced physical handoff clears every lot.
use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const BLOCKED: &str = include_str!("../../../fixtures/dispatch/return_qualified_routes.json");
const CLEARED: &str = include_str!("../../../fixtures/dispatch/return_cleared_routes.json");

fn field<'a>(value: &'a Json, name: &str) -> &'a Json {
    value.get(name).unwrap_or_else(|| panic!("missing {name}: {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object for {name}") };
    &mut fields.iter_mut().find(|(key, _)| key.as_str() == name).expect("known field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(rows) = value else { panic!("expected array: {}", value.encode()) };
    rows
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(rows) = value else { panic!("expected array") };
    rows
}

fn fixture(name: &str) -> Json {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../fixtures/dispatch/{name}.json"));
    Json::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn blocked() -> Json {
    Json::parse(BLOCKED).unwrap()
}

fn cleared() -> Json {
    Json::parse(CLEARED).unwrap()
}

fn inventory_mut(doc: &mut Json) -> &mut Json {
    field_mut(doc, "returned_inventory")
}

fn opening_mut(doc: &mut Json) -> &mut Json {
    &mut items_mut(field_mut(inventory_mut(doc), "opening_lots"))[0]
}

fn events_mut(doc: &mut Json) -> &mut Vec<Json> {
    items_mut(field_mut(inventory_mut(doc), "events"))
}

fn disposal() -> Json {
    items(field(field(&cleared(), "returned_inventory"), "events"))[0].clone()
}

fn exact(value: i128) -> Json {
    Json::obj(vec![("numerator", Json::Str(value.to_string())), ("denominator", Json::str("1"))])
}

fn write(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("dispatch-returns-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn invoke(verb: &str, path: &Path, exit: i32) -> Json {
    invoke_command("dispatch", verb, path, exit)
}

fn invoke_command(group: &str, verb: &str, path: &Path, exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args([group, verb, "--input"]).arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(exit), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    let result = Json::parse(&raw).unwrap();
    assert_eq!(field(&result, "exit"), &Json::Int(i128::from(exit)));
    assert_eq!(field(field(&result, "world"), "kind"), &Json::str("Sim"));
    assert_eq!(field(field(&result, "epistemic"), "decision_grade"), &Json::Bool(false));
    result
}

fn run(name: &str, doc: &Json, exit: i32) -> Json {
    invoke("plan", &write(name, &doc.encode()), exit)
}

fn refusal(result: &Json, code: u16) {
    assert!(field(result, "refusal").encode().contains(&format!("FCONC-REF-{code:03}")), "{}", result.encode());
}

fn report(result: &Json) -> &Json {
    field(field(result, "data"), "return_qualification")
}

fn inventory(result: &Json) -> &Json {
    field(report(result), "inventory")
}

fn candidate<'a>(report: &'a Json, truck: &str) -> &'a Json {
    items(field(report, "candidates"))
        .iter()
        .find(|row| field(row, "candidate").get("truck") == Some(&Json::str(truck)))
        .expect("candidate audit")
}

fn row<'a>(value: &'a Json, collection: &str, key: &str, id: &str) -> &'a Json {
    items(field(value, collection))
        .iter()
        .find(|row| field(row, key) == &Json::str(id))
        .unwrap_or_else(|| panic!("missing {collection} {id}"))
}

fn schedules(data: &Json) -> [&Json; 3] {
    assert_eq!(field(field(data, "oracle"), "status"), &Json::str("Exact"));
    [field(data, "pours"), field(field(data, "repair"), "pours"), field(field(data, "oracle"), "pours")]
}

fn all_waitlisted(result: &Json) {
    assert_eq!(field(result, "status"), &Json::str("ok"));
    assert_eq!(field(result, "refusal"), &Json::Null);
    let data = field(result, "data");
    for outcome in [data, field(data, "repair"), field(data, "oracle")] {
        assert_eq!(field(outcome, "served_yd3"), &Json::str("0"));
    }
    for schedule in schedules(data) {
        assert_eq!(items(schedule).len(), 1);
        for pour in items(schedule) {
            assert_eq!(field(pour, "status"), &Json::str("Waitlisted"));
            assert!(pour.get("trips").is_none());
        }
    }
    assert_eq!(field(report(result), "admitted"), &Json::str("0"));
}

fn all_select_available_truck(result: &Json, with_return_ref: bool) {
    assert_eq!(field(result, "refusal"), &Json::Null);
    let data = field(result, "data");
    for outcome in [data, field(data, "repair"), field(data, "oracle")] {
        assert_eq!(field(outcome, "served_yd3"), &Json::str("8"));
    }
    let legal = candidate(field(data, "load_qualification"), "T-ok");
    for schedule in schedules(data) {
        let trips = items(field(&items(schedule)[0], "trips"));
        assert_eq!(trips.len(), 1);
        assert_eq!(field(&trips[0], "truck"), &Json::str("T-ok"));
        assert_eq!(field(&trips[0], "batch_us"), &Json::str("120000000"));
        assert_eq!(field(&trips[0], "load_audit_ref"), field(legal, "identity"));
        if with_return_ref {
            let custody = candidate(report(result), "T-ok");
            assert_eq!(field(&trips[0], "return_audit_ref"), field(custody, "identity"));
        } else {
            assert!(trips[0].get("return_audit_ref").is_none());
        }
    }
}

fn conserved(inventory: &Json) {
    let balances = field(inventory, "balances");
    for name in ["concrete_mass_residual_ug", "contained_water_residual_ug", "wash_water_residual_ug"] {
        assert_eq!(field(balances, name), &Json::str("0"));
    }
    assert_eq!(field(balances, "carrying_cost_residual_quanta"), &exact(0));
}

#[test]
fn expired_quarantined_return_withholds_all_schedules_and_preserves_every_independent_audit() {
    let doc = blocked();
    let result = run("occupied", &doc, 0);
    all_waitlisted(&result);
    let data = field(&result, "data");
    assert_eq!(
        field(data, "conduct_scope"),
        &Json::str("SuppliedReturnCustodyAtDecisionAndTicketLoadChecksAtPlannedDeparture")
    );
    assert_eq!(field(data, "permission_to_release"), &Json::Bool(false));
    let report = report(&result);
    assert_eq!(field(report, "evaluation"), &Json::str("CompletedCustodyAudit"));
    assert_eq!(field(report, "scope"), &Json::str("SuppliedReturnCustodyAtDecision"));
    assert_eq!(field(report, "as_of_us"), &Json::str("0"));
    for (name, value) in
        [("generated", "3"), ("custody_admitted", "2"), ("custody_withheld", "1"), ("admitted", "0"), ("withheld", "3")]
    {
        assert_eq!(field(report, name), &Json::str(value), "{name}");
    }
    for (truck, load, ticket, custody, refusal) in [
        ("T-heavy", false, true, true, "FCONC-REF-103"),
        ("T-ok", true, true, false, "FCONC-REF-866"),
        ("T-ticket", true, false, true, "FCONC-REF-101"),
    ] {
        let row = candidate(report, truck);
        assert_eq!(field(row, "load_admitted"), &Json::Bool(load));
        assert_eq!(field(row, "ticket_admitted"), &Json::Bool(ticket));
        assert_eq!(field(row, "custody_admitted"), &Json::Bool(custody));
        assert_eq!(field(row, "admitted"), &Json::Bool(false));
        assert_eq!(field(row, "refusal"), &Json::str(refusal));
        let original = candidate(field(data, "load_qualification"), truck);
        assert_eq!(field(row, "identity"), field(original, "identity"));
        assert_eq!(field(row, "candidate"), field(original, "candidate"));
        assert_eq!(items(field(field(original, "audit"), "constraints")).len(), 5);
    }
    let occupied = candidate(report, "T-ok");
    assert_eq!(field(occupied, "custody_refusal"), &Json::str("FCONC-REF-866"));
    assert_eq!(field(occupied, "custody_truck"), &Json::str("T-ok"));
    // The load-only audit still records its admitted alternative; custody supplies the final exclusion.
    assert_eq!(field(field(data, "load_qualification"), "admitted"), &Json::str("1"));
    let truck = &items(field(report, "trucks"))[0];
    assert_eq!(field(truck, "truck"), &Json::str("T-ok"));
    assert_eq!(field(truck, "mass_ug"), &Json::str("5000000000000"));
    assert_eq!(field(truck, "physical_water_ug"), &Json::str("500000000000"));
    let lot = &items(field(truck, "lots"))[0];
    assert_eq!(field(lot, "lot"), &Json::str("retained-T-ok"));
    assert_eq!(field(lot, "source_load"), &Json::str("prior-load-T-ok"));
    assert_eq!(field(lot, "first_contact_us"), &Json::str("-3600000000"));
    assert_eq!(field(lot, "fresh_until_us"), &Json::str("-1"));
    assert_eq!(field(field(lot, "status"), "kind"), &Json::str("Quarantined"));
    let replay = inventory(&result);
    assert_eq!(field(replay, "supplied"), field(&doc, "returned_inventory"));
    assert_eq!(field(replay, "evaluation"), &Json::str("CompletedReplayAudit"));
    assert_eq!(field(replay, "permission_to_release"), &Json::Bool(false));
    assert_eq!(field(replay, "unique_events"), &Json::str("0"));
    assert_eq!(field(replay, "last_observed_us"), &Json::str("0"));
    conserved(replay);
}

#[test]
fn permitted_charged_disposal_at_decision_releases_truck_for_all_three_schedulers() {
    let result = run("cleared", &cleared(), 0);
    all_select_available_truck(&result, true);
    let report = report(&result);
    for (name, value) in
        [("generated", "3"), ("custody_admitted", "3"), ("custody_withheld", "0"), ("admitted", "1"), ("withheld", "2")]
    {
        assert_eq!(field(report, name), &Json::str(value));
    }
    assert!(items(field(report, "trucks")).is_empty());
    let legal = candidate(report, "T-ok");
    assert_eq!(field(legal, "admitted"), &Json::Bool(true));
    assert_eq!(field(legal, "custody_refusal"), &Json::Null);
    assert_eq!(field(legal, "custody_truck"), &Json::Null);
    let replay = inventory(&result);
    assert!(items(field(replay, "custody")).is_empty());
    assert_eq!(field(replay, "refused_events"), &Json::str("0"));
    assert_eq!(items(field(replay, "lots")).len(), 2);
    let charge = &items(field(replay, "charges"))[0];
    assert_eq!(field(charge, "job"), &Json::str("prior-job-T-ok"));
    assert_eq!(field(charge, "quanta"), &Json::str("60000000"));
    let balances = field(replay, "balances");
    assert_eq!(field(field(balances, "active"), "mass_ug"), &Json::str("0"));
    assert_eq!(field(field(balances, "terminal"), "mass_ug"), &Json::str("5000000000000"));
    assert_eq!(field(field(balances, "terminal"), "physical_water_ug"), &Json::str("500000000000"));
    assert_eq!(field(balances, "terminal_carrying_cost_quanta"), &exact(500_000_000));
    assert_eq!(field(balances, "incurred_cost_quanta"), &exact(60_000_000));
    conserved(replay);
}

#[test]
fn refused_cleanup_keeps_custody_and_does_not_post_material_or_charge_effects() {
    for (name, expected) in [("missing-permit", 118), ("expired-permit", 118), ("missing-charge", 606)] {
        let mut doc = cleared();
        let event = &mut events_mut(&mut doc)[0];
        match name {
            "missing-permit" => *field_mut(event, "authority") = Json::Null,
            "expired-permit" => *field_mut(field_mut(event, "authority"), "valid_until_us") = Json::str("0"),
            "missing-charge" => *field_mut(event, "charge") = Json::Null,
            _ => unreachable!(),
        }
        let result = run(name, &doc, 0);
        all_waitlisted(&result);
        let replay = inventory(&result);
        assert_eq!(field(replay, "refused_events"), &Json::str("1"));
        let event = row(replay, "events", "id", "clear-T-ok");
        assert_eq!(field(event, "outcome"), &Json::str("Refused"));
        assert_eq!(field(event, "refusal"), &Json::Str(format!("FCONC-REF-{expected:03}")));
        assert_eq!(field(event, "receipt"), &Json::Null);
        assert_eq!(items(field(replay, "lots")).len(), 1);
        assert!(items(field(replay, "charges")).is_empty());
        let balances = field(replay, "balances");
        assert_eq!(field(field(balances, "active"), "mass_ug"), &Json::str("5000000000000"));
        assert_eq!(field(field(balances, "terminal"), "mass_ug"), &Json::str("0"));
        assert_eq!(field(balances, "incurred_cost_quanta"), &exact(0));
        conserved(replay);
    }
}

#[test]
fn partial_cleanup_keeps_only_the_remaining_material_in_truck_custody() {
    let mut doc = blocked();
    events_mut(&mut doc).push(Json::obj(vec![
        ("id", Json::str("split-stock")),
        ("at_us", Json::str("0")),
        ("kind", Json::str("split")),
        ("lot", Json::str("retained-T-ok")),
        (
            "children",
            Json::Arr(vec![
                Json::obj(vec![
                    ("id", Json::str("for-cleanup")),
                    ("mass_ug", Json::str("2000000000000")),
                    ("physical_water_ug", Json::str("200000000000")),
                ]),
                Json::obj(vec![
                    ("id", Json::str("still-aboard")),
                    ("mass_ug", Json::str("3000000000000")),
                    ("physical_water_ug", Json::str("300000000000")),
                ]),
            ]),
        ),
    ]));
    let mut cleanup = disposal();
    *field_mut(&mut cleanup, "lot") = Json::str("for-cleanup");
    events_mut(&mut doc).push(cleanup);
    let result = run("partial-cleanup", &doc, 0);
    all_waitlisted(&result);
    let truck = &items(field(report(&result), "trucks"))[0];
    assert_eq!(field(truck, "mass_ug"), &Json::str("3000000000000"));
    assert_eq!(field(truck, "physical_water_ug"), &Json::str("300000000000"));
    assert_eq!(items(field(truck, "lots")).len(), 1);
    let lot = &items(field(truck, "lots"))[0];
    assert_eq!(field(lot, "lot"), &Json::str("still-aboard"));
    assert_eq!(field(lot, "root"), &Json::str("retained-T-ok"));
    assert_eq!(field(lot, "fresh_until_us"), &Json::str("-1"));
    assert_eq!(field(field(lot, "reading"), "revolutions"), &Json::str("351"));
    conserved(inventory(&result));

    let mut last = disposal();
    *field_mut(&mut last, "id") = Json::str("clear-last-lot");
    *field_mut(&mut last, "lot") = Json::str("still-aboard");
    *field_mut(&mut last, "child") = Json::str("disposed-last-lot");
    events_mut(&mut doc).push(last);
    let cleared = run("last-lot-cleanup", &doc, 0);
    all_select_available_truck(&cleared, true);
    assert!(items(field(report(&cleared), "trucks")).is_empty());
    assert_eq!(items(field(inventory(&cleared), "charges")).len(), 2);
    let usage = &items(field(inventory(&cleared), "authorities"))[0];
    assert_eq!(field(usage, "used_mass_ug"), &Json::str("5000000000000"));
    conserved(inventory(&cleared));
}

#[test]
fn audit_retains_custody_failures_for_candidates_already_rejected_by_load_or_ticket() {
    for (truck, other_refusal) in [("T-heavy", "FCONC-REF-103"), ("T-ticket", "FCONC-REF-101")] {
        let mut doc = blocked();
        *field_mut(opening_mut(&mut doc), "truck") = Json::str(truck);
        let result = run(&format!("overlapping-{truck}"), &doc, 0);
        all_select_available_truck(&result, true);
        let report = report(&result);
        assert_eq!(field(report, "generated"), &Json::str("3"));
        assert_eq!(field(report, "custody_withheld"), &Json::str("1"));
        let row = candidate(report, truck);
        assert_eq!(field(row, "custody_admitted"), &Json::Bool(false));
        assert_eq!(field(row, "custody_refusal"), &Json::str("FCONC-REF-866"));
        assert_eq!(field(row, "refusal"), &Json::str(other_refusal));
        assert_eq!(field(row, "admitted"), &Json::Bool(false));
        let load = candidate(field(field(&result, "data"), "load_qualification"), truck);
        assert_eq!(field(load, "identity"), field(row, "identity"));
        assert_eq!(field(load, "refusal"), &Json::str(other_refusal));
        assert_ne!(field(load, "audit"), &Json::Null);
    }
}

#[test]
fn decision_uses_final_inventory_clock_and_never_forecasts_future_cleanup() {
    for name in ["stale", "future", "future-cleanup"] {
        let mut doc = if name == "future-cleanup" { cleared() } else { blocked() };
        match name {
            "stale" => *field_mut(inventory_mut(&mut doc), "as_of_us") = Json::str("-1"),
            "future" => *field_mut(inventory_mut(&mut doc), "as_of_us") = Json::str("1"),
            "future-cleanup" => *field_mut(&mut events_mut(&mut doc)[0], "at_us") = Json::str("1"),
            _ => unreachable!(),
        }
        refusal(&run(&format!("clock-{name}"), &doc, 3), 606);
    }
    // Historical opening time is permitted once an explicit observation advances the replay to this decision.
    let mut doc = blocked();
    *field_mut(inventory_mut(&mut doc), "as_of_us") = Json::str("-1");
    events_mut(&mut doc).push(Json::obj(vec![
        ("id", Json::str("observe-decision")),
        ("at_us", Json::str("0")),
        ("kind", Json::str("advance")),
    ]));
    let result = run("clock-advanced", &doc, 0);
    all_waitlisted(&result);
    assert_eq!(field(inventory(&result), "as_of_us"), &Json::str("-1"));
    assert_eq!(field(inventory(&result), "last_observed_us"), &Json::str("0"));
}

#[test]
fn every_opening_truck_must_be_an_exact_registered_single_truck_even_after_cleanup() {
    for name in ["unknown", "plant", "pump", "multislot", "cleared-unknown"] {
        let mut doc = if name == "cleared-unknown" { cleared() } else { blocked() };
        let truck = match name {
            "plant" => "Central",
            "pump" => "North",
            "multislot" => "T-ok",
            _ => "unknown-truck",
        };
        *field_mut(opening_mut(&mut doc), "truck") = Json::str(truck);
        if name == "multislot" {
            let resource = items_mut(field_mut(&mut doc, "resources"))
                .iter_mut()
                .find(|row| row.get("id") == Some(&Json::str("T-ok")))
                .unwrap();
            *field_mut(resource, "slots") = Json::str("2");
        }
        refusal(&run(&format!("truck-{name}"), &doc, 3), 606);
    }
}

#[test]
fn retrying_disposal_reuses_the_receipt_without_repeating_cost_quota_or_material_effects() {
    let mut doc = cleared();
    events_mut(&mut doc).push(disposal());
    let result = run("cleanup-retry", &doc, 0);
    all_select_available_truck(&result, true);
    let replay = inventory(&result);
    assert_eq!(field(replay, "unique_events"), &Json::str("1"));
    assert_eq!(field(replay, "duplicate_events"), &Json::str("1"));
    assert_eq!(field(replay, "refused_events"), &Json::str("0"));
    assert_eq!(items(field(replay, "lots")).len(), 2);
    assert_eq!(items(field(replay, "charges")).len(), 1);
    let events = items(field(replay, "events"));
    assert_eq!(field(&events[0], "receipt"), field(&events[1], "receipt"));
    assert_eq!(field(&items(field(replay, "authorities"))[0], "used_mass_ug"), &Json::str("5000000000000"));
    assert_eq!(field(field(replay, "balances"), "incurred_cost_quanta"), &exact(60_000_000));
    conserved(replay);
}

#[test]
fn containing_file_digest_binds_return_replay_and_all_load_audits_deterministically() {
    let path = write("source-bytes", CLEARED);
    let first = invoke("plan", &path, 0);
    let again = invoke("plan", &path, 0);
    assert_eq!(field(&first, "data"), field(&again, "data"));
    let expected = Json::Str(fconc_core::blake3::hash_bytes(CLEARED.as_bytes()).to_hex());
    let data = field(&first, "data");
    assert_eq!(field(data, "input_digest"), &expected);
    assert_eq!(field(inventory(&first), "input_digest"), &expected);
    assert_eq!(field(inventory(&first), "input_digest_scope"), &Json::str("ContainingDispatchInputFile"));
    for candidate in items(field(field(data, "load_qualification"), "candidates")) {
        assert_eq!(field(field(candidate, "audit"), "input_digest"), &expected);
    }
    let padded = invoke("plan", &write("source-padded", &format!("{CLEARED}\n ")), 0);
    assert_eq!(field(inventory(&first), "supplied"), field(inventory(&padded), "supplied"));
    assert_ne!(field(inventory(&first), "input_digest"), field(inventory(&padded), "input_digest"));
    assert_ne!(field(field(&first, "anchor"), "data_hash"), field(field(&padded, "anchor"), "data_hash"));
}

#[test]
fn original_load_qualified_schema_keeps_its_behavior_and_does_not_claim_return_custody() {
    let result = run("original-schema", &fixture("load_qualified_routes"), 0);
    all_select_available_truck(&result, false);
    let data = field(&result, "data");
    assert!(data.get("return_qualification").is_none());
    assert_eq!(field(data, "conduct_scope"), &Json::str("SuppliedTicketAndLoadChecksAtPlannedDeparture"));
}

#[test]
fn explicit_empty_inventory_preserves_return_schema_and_still_applies_every_load_and_ticket_check() {
    let mut doc = blocked();
    *field_mut(inventory_mut(&mut doc), "opening_lots") = Json::Arr(vec![]);
    let result = run("explicit-empty-inventory", &doc, 0);
    all_select_available_truck(&result, true);
    let report = report(&result);
    assert_eq!(field(report, "generated"), &Json::str("3"));
    assert_eq!(field(report, "custody_admitted"), &Json::str("3"));
    assert_eq!(field(report, "custody_withheld"), &Json::str("0"));
    assert_eq!(field(report, "admitted"), &Json::str("1"));
    assert!(items(field(report, "trucks")).is_empty());
    assert_eq!(field(candidate(report, "T-heavy"), "refusal"), &Json::str("FCONC-REF-103"));
    assert_eq!(field(candidate(report, "T-ticket"), "refusal"), &Json::str("FCONC-REF-101"));
    let replay = inventory(&result);
    assert!(items(field(replay, "lots")).is_empty());
    assert!(items(field(replay, "custody")).is_empty());
    assert_eq!(field(replay, "last_observed_us"), &Json::str("0"));
    assert_eq!(field(field(field(replay, "balances"), "opening"), "mass_ug"), &Json::str("0"));
    conserved(replay);
}

#[test]
fn explicit_empty_standalone_return_replay_closes_all_balances_without_minting_inventory() {
    let mut doc = field(&blocked(), "returned_inventory").clone();
    *field_mut(&mut doc, "opening_lots") = Json::Arr(vec![]);
    let path = write("empty-standalone-replay", &doc.encode());
    let result = invoke_command("load", "returns", &path, 0);
    let data = field(&result, "data");
    assert_eq!(field(data, "evaluation"), &Json::str("CompletedReplayAudit"));
    assert_eq!(field(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(field(data, "supplied"), &doc);
    assert_eq!(field(data, "unique_events"), &Json::str("0"));
    assert_eq!(field(data, "last_observed_us"), &Json::str("0"));
    for name in ["lots", "events", "charges", "wash_water", "authorities", "custody"] {
        assert!(items(field(data, name)).is_empty());
    }
    let balances = field(data, "balances");
    for name in ["opening", "active", "terminal"] {
        assert_eq!(field(field(balances, name), "mass_ug"), &Json::str("0"));
        assert_eq!(field(field(balances, name), "physical_water_ug"), &Json::str("0"));
    }
    assert_eq!(field(balances, "incurred_cost_quanta"), &exact(0));
    conserved(data);
}

#[test]
fn neither_rolling_schema_can_silently_drop_return_custody_from_initial_or_revised_snapshot() {
    for schema in ["replan", "qualified_replan"] {
        for position in ["initial", "revision"] {
            let mut doc = fixture(schema);
            if position == "initial" {
                *field_mut(&mut doc, "initial") = blocked();
            } else {
                *field_mut(&mut items_mut(field_mut(&mut doc, "revisions"))[0], "scenario") = blocked();
            }
            invoke("replan", &write(&format!("{schema}-{position}"), &doc.encode()), 2);
        }
    }
}

#[test]
fn nested_inventory_keeps_strict_shapes_and_canonical_exact_quantities() {
    let mut unknown = blocked();
    let Json::Obj(fields) = inventory_mut(&mut unknown) else { unreachable!() };
    fields.push(("ignore_return_custody".into(), Json::Bool(true)));
    run("unknown-inventory-field", &unknown, 2);

    let mut numeric = blocked();
    *field_mut(opening_mut(&mut numeric), "mass_ug") = Json::Int(5_000_000_000_000);
    refusal(&run("numeric-return-mass", &numeric, 3), 175);
    let duplicate = BLOCKED.replacen("\"opening_lots\":", "\"opening_lots\": [], \"opening_lots\":", 1);
    refusal(&invoke("plan", &write("duplicate-return-field", &duplicate), 3), 175);

    let mut missing = blocked();
    let Json::Obj(fields) = &mut missing else { unreachable!() };
    fields.retain(|(key, _)| key.as_str() != "returned_inventory");
    run("missing-inventory", &missing, 2);

    let mut null = blocked();
    *field_mut(inventory_mut(&mut null), "opening_lots") = Json::Null;
    run("null-opening-inventory", &null, 2);
    let mut missing_opening = blocked();
    let Json::Obj(fields) = inventory_mut(&mut missing_opening) else { unreachable!() };
    fields.retain(|(key, _)| key.as_str() != "opening_lots");
    run("missing-opening-inventory", &missing_opening, 2);
}
