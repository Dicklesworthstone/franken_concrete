//! End-to-end supplied returned-material lifecycle, conservation and immutable receipt checks.
use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

const INPUT: &str = include_str!("../../../fixtures/returns/lifecycle.json");

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key} in {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object for {key}") };
    &mut fields.iter_mut().find(|(name, _)| name == key).expect("known field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("expected array: {}", value.encode()) };
    items
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("expected array") };
    items
}

fn exact(numerator: i128, denominator: i128) -> Json {
    let value = Rational::new(numerator, denominator).unwrap();
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}

fn temp(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("load-returns-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn save(name: &str, value: &Json) -> PathBuf {
    temp(name, &value.encode())
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/returns/lifecycle.json")
}

fn run(path: &Path, expected: i32) -> Json {
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["load", "returns", "--input"]).arg(path).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{raw}");
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    let value = Json::parse(&raw).unwrap();
    assert_eq!(field(&value, "exit"), &Json::Int(i128::from(expected)));
    assert_eq!(field(field(&value, "world"), "kind"), &Json::str("Sim"));
    assert_eq!(field(field(&value, "epistemic"), "decision_grade"), &Json::Bool(false));
    value
}

fn base() -> Json {
    let mut value = Json::parse(INPUT).unwrap();
    *field_mut(&mut value, "events") = Json::Arr(vec![]);
    value
}

fn push(value: &mut Json, event: Json) {
    items_mut(field_mut(value, "events")).push(event);
}

fn assert_refusal(value: &Json, code: u16) {
    assert!(field(value, "refusal").encode().contains(&format!("FCONC-REF-{code}")), "{}", value.encode());
}

fn row<'a>(value: &'a Json, collection: &str, key: &str, id: &str) -> &'a Json {
    items(field(value, collection))
        .iter()
        .find(|item| field(item, key) == &Json::str(id))
        .unwrap_or_else(|| panic!("missing {collection} {id}"))
}

fn source_event(id: &str) -> Json {
    row(&Json::parse(INPUT).unwrap(), "events", "id", id).clone()
}

fn opening_mut(value: &mut Json) -> &mut Json {
    &mut items_mut(field_mut(value, "opening_lots"))[0]
}

fn whole_transfer(id: &str, at: &str, purpose: &str) -> Json {
    let mut event = source_event("fresh-batch-contribution");
    *field_mut(&mut event, "id") = Json::str(id);
    *field_mut(&mut event, "at_us") = Json::str(at);
    *field_mut(&mut event, "lot") = Json::str("returned-root");
    *field_mut(&mut event, "child") = Json::Str(format!("child-{id}"));
    *field_mut(&mut event, "purpose") = Json::str(purpose);
    *field_mut(&mut event, "charge") = Json::Null;
    let authority = field_mut(&mut event, "authority");
    *field_mut(authority, "id") = Json::Str(format!("authority-{id}"));
    *field_mut(authority, "purpose") = Json::str(purpose);
    *field_mut(authority, "max_mass_ug") = Json::str("10000000000000");
    event
}

fn whole_reassign(id: &str, at: &str) -> Json {
    let mut event = source_event("accept-order");
    *field_mut(&mut event, "id") = Json::str(id);
    *field_mut(&mut event, "at_us") = Json::str(at);
    *field_mut(&mut event, "lot") = Json::str("returned-root");
    *field_mut(&mut event, "child") = Json::str("whole-assigned");
    *field_mut(field_mut(&mut event, "authority"), "max_mass_ug") = Json::str("10000000000000");
    event
}

fn assert_event_refusal(value: &Json, id: &str, code: u16) {
    let event = row(value, "events", "id", id);
    assert_eq!(field(event, "outcome"), &Json::str("Refused"));
    assert_eq!(field(event, "refusal"), &Json::Str(format!("FCONC-REF-{code}")));
    assert_eq!(field(event, "receipt"), &Json::Null);
}

fn assert_closed(value: &Json) {
    let balances = field(value, "balances");
    for key in ["concrete_mass_residual_ug", "contained_water_residual_ug", "wash_water_residual_ug"] {
        assert_eq!(field(balances, key), &Json::str("0"));
    }
    assert_eq!(field(balances, "carrying_cost_residual_quanta"), &exact(0, 1));
}

#[test]
fn lifecycle_conserves_concrete_and_cost_while_delivery_and_cleanup_release_custody() {
    let response = run(&fixture(), 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "evaluation"), &Json::str("CompletedReplayAudit"));
    assert_eq!(field(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(field(data, "supplied"), &Json::parse(INPUT).unwrap());
    assert_eq!(field(data, "unique_events"), &Json::str("7"));
    assert_eq!(field(data, "duplicate_events"), &Json::str("3"));
    assert_eq!(field(data, "refused_events"), &Json::str("1"));
    assert_eq!(field(data, "last_observed_us"), &Json::str("3600000003"));
    assert_eq!(items(field(data, "lots")).len(), 8);
    assert_eq!(items(field(data, "charges")).len(), 2);
    assert_eq!(items(field(data, "wash_water")).len(), 1);
    assert!(items(field(data, "custody")).is_empty());
    assert_event_refusal(data, "expired-salvage-attempt", 101);
    let balances = field(data, "balances");
    assert_eq!(field(field(balances, "active"), "mass_ug"), &Json::str("0"));
    assert_eq!(field(field(balances, "terminal"), "mass_ug"), &Json::str("10000000000000"));
    assert_eq!(field(field(balances, "terminal"), "physical_water_ug"), &Json::str("1000000000000"));
    assert_eq!(field(balances, "wash_water_in_ug"), &Json::str("200000000000"));
    assert_eq!(field(balances, "incurred_cost_quanta"), &exact(75_000_000, 1));
    assert_eq!(field(balances, "terminal_carrying_cost_quanta"), &exact(1_000_000_000, 1));
    assert_closed(data);
    for (id, volume, cost) in [
        ("delivered-contribution", exact(5, 4), 300_000_000),
        ("batch-contribution", exact(5, 6), 200_000_000),
        ("disposal-contribution", exact(25, 12), 500_000_000),
    ] {
        let lot = row(data, "lots", "id", id);
        assert_eq!(field(lot, "root"), &Json::str("returned-root"));
        assert_eq!(field(lot, "first_contact_us"), &Json::str("0"));
        assert_eq!(field(lot, "fresh_until_us"), &Json::str("3600000000"));
        assert_eq!(field(lot, "volume_m3"), &volume);
        assert_eq!(field(lot, "carrying_cost_quanta"), &exact(cost, 1));
    }
    let delivered = row(data, "lots", "id", "delivered-contribution");
    assert_eq!(field(field(delivered, "status"), "kind"), &Json::str("Delivered"));
    assert_eq!(
        field(field(field(delivered, "assignment"), "term"), "source_ref"),
        &Json::str("independent-order-purchase-document")
    );
    let used = items(field(data, "authorities"))
        .iter()
        .find(|usage| field(field(usage, "authority"), "id") == &Json::str("independent-purchase"))
        .unwrap();
    assert_eq!(field(used, "used_mass_ug"), &Json::str("3000000000000"));
    for charge in items(field(data, "charges")) {
        assert_eq!(field(charge, "job"), &Json::str("job-original"));
    }
    assert!(
        !items(field(data, "lots")).iter().any(|lot| field(lot, "id") == &Json::str("forbidden-batch-contribution"))
    );
}

#[test]
fn split_carrying_cost_is_exact_and_parent_cannot_be_consumed_again() {
    let mut input = base();
    *field_mut(opening_mut(&mut input), "carrying_cost_quanta") = Json::str("1");
    push(&mut input, source_event("split-three"));
    let mut again = source_event("split-three");
    *field_mut(&mut again, "id") = Json::str("second-consumption");
    *field_mut(&mut again, "at_us") = Json::str("610000001");
    push(&mut input, again);
    let response = run(&save("fractional-cost", &input), 0);
    let data = field(&response, "data");
    assert_event_refusal(data, "second-consumption", 231);
    for (id, expected) in [("for-order", exact(3, 10)), ("for-batch", exact(1, 5)), ("for-cleanup", exact(1, 2))] {
        assert_eq!(field(row(data, "lots", "id", id), "carrying_cost_quanta"), &expected);
    }
    assert_eq!(items(field(data, "lots")).len(), 4);
    assert_eq!(field(&items(field(data, "custody"))[0], "mass_ug"), &Json::str("10000000000000"));
    assert_closed(data);
}

#[test]
fn twenty_post_expiry_fresh_dispositions_are_withheld_without_creating_salvage() {
    let mut input = base();
    for tick in 1..=5 {
        for purpose in ["FreshReuse", "Stabilize", "SecondaryProduct", "Reassign"] {
            let id = format!("expired-{purpose}-{tick}");
            let at = (3_600_000_000_i64 + tick).to_string();
            let mut event =
                if purpose == "Reassign" { whole_reassign(&id, &at) } else { whole_transfer(&id, &at, purpose) };
            *field_mut(&mut event, "revolutions") = Json::str("100");
            push(&mut input, event);
        }
    }
    let response = run(&save("twenty-expiry", &input), 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "unique_events"), &Json::str("20"));
    assert_eq!(field(data, "refused_events"), &Json::str("20"));
    for event in items(field(data, "events")) {
        assert_eq!(field(event, "refusal"), &Json::str("FCONC-REF-101"));
        assert_eq!(field(event, "receipt"), &Json::Null);
    }
    assert_eq!(items(field(data, "lots")).len(), 1);
    assert!(items(field(data, "charges")).is_empty());
    assert_eq!(field(field(field(data, "balances"), "active"), "mass_ug"), &Json::str("10000000000000"));
    assert_closed(data);
}

#[test]
fn exact_material_boundary_passes_and_terminal_contribution_is_not_reusable() {
    let mut input = base();
    let transfer = whole_transfer("at-boundary", "3600000000", "FreshReuse");
    push(&mut input, transfer.clone());
    let mut reordered = transfer;
    let Json::Obj(fields) = &mut reordered else { unreachable!() };
    fields.reverse();
    push(&mut input, reordered);
    let mut again = whole_transfer("reuse-terminal", "3600000001", "FreshReuse");
    *field_mut(&mut again, "lot") = Json::str("child-at-boundary");
    push(&mut input, again);
    let response = run(&save("exact-material-boundary", &input), 0);
    let data = field(&response, "data");
    assert_eq!(field(row(data, "events", "id", "at-boundary"), "outcome"), &Json::str("Recorded"));
    assert_eq!(field(data, "duplicate_events"), &Json::str("1"));
    assert_event_refusal(data, "reuse-terminal", 231);
    assert_eq!(items(field(data, "lots")).len(), 2);
    assert!(items(field(data, "custody")).is_empty());
    assert_closed(data);
}

#[test]
fn unknown_source_authority_quarantines_fresh_uses_but_evidenced_reclaim_remains_available() {
    let mut input = base();
    *field_mut(opening_mut(&mut input), "reuse_authority") = Json::Null;
    push(&mut input, whole_transfer("unknown-fresh", "700000000", "FreshReuse"));
    push(&mut input, whole_transfer("allowed-reclaim", "700000001", "Reclaim"));
    let response = run(&save("quarantined-reclaim", &input), 0);
    let data = field(&response, "data");
    assert_event_refusal(data, "unknown-fresh", 119);
    assert_eq!(field(row(data, "events", "id", "allowed-reclaim"), "outcome"), &Json::str("Recorded"));
    assert_eq!(
        field(field(row(data, "lots", "id", "child-allowed-reclaim"), "status"), "purpose"),
        &Json::str("Reclaim")
    );
    assert!(items(field(data, "custody")).is_empty());
    assert_closed(data);
}

#[test]
fn malformed_partitions_refuse_atomically_and_do_not_reserve_child_ids() {
    let mut input = base();
    let mut mass_bad = source_event("split-three");
    *field_mut(&mut mass_bad, "id") = Json::str("unbalanced-mass");
    *field_mut(&mut items_mut(field_mut(&mut mass_bad, "children"))[0], "mass_ug") = Json::str("2999999999999");
    push(&mut input, mass_bad);
    let mut water_bad = source_event("split-three");
    *field_mut(&mut water_bad, "id") = Json::str("unbalanced-water");
    *field_mut(&mut items_mut(field_mut(&mut water_bad, "children"))[0], "physical_water_ug") =
        Json::str("299999999999");
    push(&mut input, water_bad);
    push(&mut input, source_event("split-three"));
    let response = run(&save("atomic-partitions", &input), 0);
    let data = field(&response, "data");
    assert_event_refusal(data, "unbalanced-mass", 226);
    assert_event_refusal(data, "unbalanced-water", 226);
    assert_eq!(field(row(data, "events", "id", "split-three"), "outcome"), &Json::str("Recorded"));
    assert_eq!(items(field(data, "lots")).len(), 4);
    assert_closed(data);
}

#[test]
fn source_aliases_and_conflicting_global_receipts_refuse_the_replay() {
    let mut duplicate = base();
    let mut other = opening_mut(&mut duplicate).clone();
    *field_mut(&mut other, "id") = Json::str("source-alias");
    *field_mut(&mut other, "truck") = Json::str("truck-2");
    items_mut(field_mut(&mut duplicate, "opening_lots")).push(other);
    assert_refusal(&run(&save("duplicate-source", &duplicate), 3), 231);
    let mut conflict = base();
    let event = whole_reassign("same-receipt", "620000000");
    push(&mut conflict, event.clone());
    let mut changed = event;
    *field_mut(field_mut(&mut changed, "term"), "source_ref") = Json::str("a-different-purchase-source");
    push(&mut conflict, changed);
    assert_refusal(&run(&save("conflicting-receipt", &conflict), 3), 231);
}

#[test]
fn independent_destination_terms_and_actual_delivery_boundaries_use_inherited_age() {
    let mut input = base();
    *field_mut(opening_mut(&mut input), "fresh_until_us") = Json::str("7200000000");
    let mut missing = whole_reassign("missing-term", "620000000");
    *field_mut(&mut missing, "term") = Json::Null;
    push(&mut input, missing);
    let mut too_tight = whole_reassign("destination-too-short", "620000001");
    *field_mut(field_mut(&mut too_tight, "term"), "limit_min") = Json::str("10");
    push(&mut input, too_tight);
    push(&mut input, whole_reassign("independent-acceptance", "620000002"));
    let mut late = source_event("deliver-order");
    *field_mut(&mut late, "id") = Json::str("late-actual-delivery");
    *field_mut(&mut late, "lot") = Json::str("whole-assigned");
    *field_mut(&mut late, "at_us") = Json::str("3600000001");
    push(&mut input, late);
    let response = run(&save("destination-and-delivery", &input), 0);
    let data = field(&response, "data");
    assert_event_refusal(data, "missing-term", 102);
    assert_event_refusal(data, "destination-too-short", 101);
    assert_event_refusal(data, "late-actual-delivery", 102);
    assert_eq!(field(field(row(data, "lots", "id", "whole-assigned"), "status"), "kind"), &Json::str("Reassigned"));
    assert_eq!(field(field(field(data, "balances"), "active"), "mass_ug"), &Json::str("10000000000000"));
    assert_closed(data);
    let mut boundary = base();
    push(&mut boundary, whole_reassign("initial-acceptance", "620000000"));
    let mut delivery = source_event("deliver-order");
    *field_mut(&mut delivery, "lot") = Json::str("whole-assigned");
    *field_mut(&mut delivery, "at_us") = Json::str("3600000000");
    *field_mut(&mut delivery, "revolutions") = Json::str("300");
    push(&mut boundary, delivery.clone());
    push(&mut boundary, delivery);
    let response = run(&save("actual-exact-boundary", &boundary), 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "refused_events"), &Json::str("0"));
    assert_eq!(field(data, "duplicate_events"), &Json::str("1"));
    assert!(items(field(data, "custody")).is_empty());
    let check = field(field(row(data, "events", "id", "deliver-order"), "receipt"), "discharge");
    assert_eq!(field(check, "physical_age_us"), &Json::str("3600000000"));
    assert_eq!(field(check, "remaining_us"), &Json::str("0"));
    assert_eq!(field(check, "remaining_revolutions"), &Json::str("0"));
    assert_closed(data);
}

#[test]
fn source_scoped_destination_documents_bind_purpose_order_validity_and_quantity() {
    let mut input = base();
    let cases = [
        ("missing-acceptance", None),
        ("wrong-source", Some(("source_load", "unrelated-load"))),
        ("wrong-purpose", Some(("purpose", "FreshReuse"))),
        ("wrong-destination", Some(("destination", "unrelated-order"))),
        ("expired-acceptance", Some(("valid_until_us", "620000000"))),
        ("small-allowance", Some(("max_mass_ug", "9999999999999"))),
    ];
    for (index, (id, change)) in cases.iter().enumerate() {
        let mut event = whole_reassign(id, &(620_000_000 + index).to_string());
        if let Some((key, value)) = change {
            let authority = field_mut(&mut event, "authority");
            *field_mut(authority, "id") = Json::str(id);
            *field_mut(authority, key) = Json::str(value);
        } else {
            *field_mut(&mut event, "authority") = Json::Null;
        }
        push(&mut input, event);
    }
    push(&mut input, whole_reassign("accepted-after-refusals", "700000000"));
    let response = run(&save("scoped-acceptance", &input), 0);
    let data = field(&response, "data");
    for (id, _) in cases {
        assert_event_refusal(data, id, 119);
    }
    assert_eq!(field(row(data, "events", "id", "accepted-after-refusals"), "outcome"), &Json::str("Recorded"));
    assert_eq!(items(field(data, "lots")).len(), 2);
    assert_closed(data);
}

#[test]
fn authority_mass_allowance_is_shared_across_split_descendants_and_failed_uses_spend_nothing() {
    let mut input = base();
    push(&mut input, source_event("split-three"));
    let mut first = whole_transfer("use-three", "700000000", "FreshReuse");
    *field_mut(&mut first, "lot") = Json::str("for-order");
    let authority = field_mut(&mut first, "authority");
    *field_mut(authority, "id") = Json::str("shared-four-tonne-document");
    *field_mut(authority, "max_mass_ug") = Json::str("4000000000000");
    let shared = authority.clone();
    push(&mut input, first);
    let mut excessive = whole_transfer("try-two", "700000001", "FreshReuse");
    *field_mut(&mut excessive, "lot") = Json::str("for-batch");
    *field_mut(&mut excessive, "authority") = shared.clone();
    push(&mut input, excessive);
    push(
        &mut input,
        Json::obj(vec![
            ("id", Json::str("split-second")),
            ("at_us", Json::str("700000002")),
            ("kind", Json::str("split")),
            ("lot", Json::str("for-batch")),
            (
                "children",
                Json::Arr(
                    ["one-tonne-a", "one-tonne-b"]
                        .into_iter()
                        .map(|id| {
                            Json::obj(vec![
                                ("id", Json::str(id)),
                                ("mass_ug", Json::str("1000000000000")),
                                ("physical_water_ug", Json::str("100000000000")),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]),
    );
    let mut last = whole_transfer("use-one", "700000003", "FreshReuse");
    *field_mut(&mut last, "lot") = Json::str("one-tonne-a");
    *field_mut(&mut last, "authority") = shared;
    push(&mut input, last);
    let response = run(&save("shared-authority-budget", &input), 0);
    let data = field(&response, "data");
    assert_event_refusal(data, "try-two", 119);
    assert_eq!(field(row(data, "events", "id", "use-one"), "outcome"), &Json::str("Recorded"));
    let usage = items(field(data, "authorities"))
        .iter()
        .find(|usage| field(field(usage, "authority"), "id") == &Json::str("shared-four-tonne-document"))
        .unwrap();
    assert_eq!(field(usage, "used_mass_ug"), &Json::str("4000000000000"));
    assert_eq!(field(field(field(data, "balances"), "active"), "mass_ug"), &Json::str("6000000000000"));
    assert_closed(data);
}

#[test]
fn missing_water_permit_or_overhead_cost_rolls_back_all_children_flows_and_allowance_spending() {
    let mut input = base();
    let template = source_event("permitted-disposal");
    let mut bad = whole_transfer("bad-wash-path", "700000000", "Disposal");
    *field_mut(&mut bad, "charge") = field(&template, "charge").clone();
    *field_mut(&mut bad, "wash_water") = field(&template, "wash_water").clone();
    *field_mut(field_mut(&mut bad, "wash_water"), "authority") = Json::Null;
    push(&mut input, bad.clone());
    push(&mut input, bad.clone());
    let mut overhead = bad.clone();
    *field_mut(&mut overhead, "id") = Json::str("forbidden-overhead-charge");
    *field_mut(&mut overhead, "at_us") = Json::str("700000001");
    *field_mut(&mut overhead, "wash_water") = field(&template, "wash_water").clone();
    *field_mut(field_mut(&mut overhead, "charge"), "job") = Json::str("overhead");
    push(&mut input, overhead);
    let mut missing_charge = bad.clone();
    *field_mut(&mut missing_charge, "id") = Json::str("missing-disposal-charge");
    *field_mut(&mut missing_charge, "at_us") = Json::str("700000002");
    *field_mut(&mut missing_charge, "wash_water") = field(&template, "wash_water").clone();
    *field_mut(&mut missing_charge, "charge") = Json::Null;
    push(&mut input, missing_charge);
    let mut fixed = bad;
    *field_mut(&mut fixed, "id") = Json::str("evidenced-cleanup");
    *field_mut(&mut fixed, "at_us") = Json::str("700000003");
    *field_mut(&mut fixed, "wash_water") = field(&template, "wash_water").clone();
    push(&mut input, fixed);
    let response = run(&save("atomic-cleanup", &input), 0);
    let data = field(&response, "data");
    assert_event_refusal(data, "bad-wash-path", 118);
    assert_event_refusal(data, "forbidden-overhead-charge", 606);
    assert_event_refusal(data, "missing-disposal-charge", 606);
    assert_eq!(field(data, "duplicate_events"), &Json::str("1"));
    assert_eq!(field(row(data, "events", "id", "evidenced-cleanup"), "outcome"), &Json::str("Recorded"));
    assert_eq!(items(field(data, "lots")).len(), 2);
    assert_eq!(items(field(data, "wash_water")).len(), 1);
    assert_eq!(items(field(data, "charges")).len(), 1);
    assert_eq!(field(field(data, "balances"), "incurred_cost_quanta"), &exact(60_000_000, 1));
    assert!(items(field(data, "custody")).is_empty());
    assert_closed(data);
}

#[test]
fn refused_requests_preserve_observation_clock_and_turns_and_cannot_be_backdated_into_freshness() {
    let mut input = base();
    let expired = whole_transfer("observed-expiry", "3600000001", "FreshReuse");
    push(&mut input, expired.clone());
    push(&mut input, whole_transfer("backdated-revival", "3600000000", "FreshReuse"));
    let mut counter = whole_transfer("counter-reset", "3600000002", "FreshReuse");
    *field_mut(&mut counter, "revolutions") = Json::str("80");
    push(&mut input, counter);
    push(&mut input, expired);
    let response = run(&save("refused-observations", &input), 0);
    let data = field(&response, "data");
    assert_event_refusal(data, "observed-expiry", 101);
    assert_event_refusal(data, "backdated-revival", 169);
    assert_event_refusal(data, "counter-reset", 102);
    assert_eq!(field(data, "last_observed_us"), &Json::str("3600000002"));
    assert_eq!(field(data, "duplicate_events"), &Json::str("1"));
    let reading = field(row(data, "lots", "id", "returned-root"), "reading");
    assert_eq!(field(reading, "at_us"), &Json::str("3600000001"));
    assert_eq!(field(reading, "revolutions"), &Json::str("90"));
    assert_eq!(items(field(data, "lots")).len(), 1);
    assert_closed(data);
}

#[test]
fn split_siblings_share_material_drum_motion_until_each_terminal_handoff() {
    let mut input = base();
    push(&mut input, source_event("split-three"));
    push(
        &mut input,
        Json::obj(vec![
            ("id", Json::str("observed-drum-301")),
            ("kind", Json::str("observe")),
            ("at_us", Json::str("620000000")),
            ("lot", Json::str("for-order")),
            ("revolutions", Json::str("301")),
        ]),
    );
    let mut low = whole_transfer("sibling-counter-reset", "620000001", "FreshReuse");
    *field_mut(&mut low, "lot") = Json::str("for-batch");
    *field_mut(&mut low, "revolutions") = Json::str("100");
    push(&mut input, low);
    let mut over = whole_transfer("sibling-expired-turns", "620000002", "FreshReuse");
    *field_mut(&mut over, "lot") = Json::str("for-cleanup");
    *field_mut(&mut over, "revolutions") = Json::str("301");
    push(&mut input, over);
    let response = run(&save("sibling-turns", &input), 0);
    let data = field(&response, "data");
    assert_event_refusal(data, "sibling-counter-reset", 102);
    assert_event_refusal(data, "sibling-expired-turns", 101);
    for id in ["for-order", "for-batch", "for-cleanup"] {
        assert_eq!(field(field(row(data, "lots", "id", id), "reading"), "revolutions"), &Json::str("301"));
        assert_eq!(field(row(data, "lots", "id", id), "first_contact_us"), &Json::str("0"));
    }
    assert_closed(data);
}

#[test]
fn strict_wire_shapes_keep_exact_quantities_and_complete_source_byte_provenance() {
    let mut numeric = base();
    *field_mut(opening_mut(&mut numeric), "mass_ug") = Json::Int(10_000_000_000_000);
    assert_refusal(&run(&save("numeric-mass", &numeric), 3), 175);
    let mut unreduced = base();
    *field_mut(opening_mut(&mut unreduced), "density_kg_m3") =
        Json::obj(vec![("numerator", Json::str("4800")), ("denominator", Json::str("2"))]);
    assert_refusal(&run(&save("unreduced-density", &unreduced), 3), 175);
    let duplicate = INPUT.replacen("\"schema\":", "\"schema\": \"fconc.load.returns.v1\", \"schema\":", 1);
    assert_refusal(&run(&temp("duplicate-key", &duplicate), 3), 175);
    let mut unknown = base();
    let Json::Obj(fields) = &mut unknown else { unreachable!() };
    fields.push(("ignore_expiry".into(), Json::Bool(true)));
    run(&save("unknown-field", &unknown), 2);
    let first = run(&fixture(), 0);
    let again = run(&fixture(), 0);
    assert_eq!(field(&first, "data"), field(&again, "data"));
    assert_eq!(
        field(field(&first, "data"), "input_digest"),
        &Json::Str(fconc_core::blake3::hash_bytes(INPUT.as_bytes()).to_hex())
    );
    let padded = run(&temp("source-whitespace", &format!("{INPUT}\n ")), 0);
    assert_eq!(field(field(&first, "data"), "supplied"), field(field(&padded, "data"), "supplied"));
    assert_ne!(field(field(&first, "data"), "input_digest"), field(field(&padded, "data"), "input_digest"));
    assert_ne!(field(field(&first, "anchor"), "data_hash"), field(field(&padded, "anchor"), "data_hash"));
}

/// Fourteen trucks, weighed in whole pounds, come back and are emptied in part. The exact shares of their costs do not
/// add up within 128 bits, and the later hand-overs used to be refused with 172 for it.
#[test]
fn a_day_of_many_partly_emptied_trucks_goes_through_and_says_that_its_cost_totals_are_rounded() {
    let response = run(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/returns/busy_day.json"), 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "refused_events"), &Json::str("0"));
    assert_eq!(items(field(data, "events")).len(), 28);
    for event in items(field(data, "events")) {
        assert_eq!(field(event, "outcome"), &Json::str("Recorded"), "{}", event.encode());
    }
    assert_closed(data);
    assert_eq!(field(field(data, "balances"), "cost_totals_rounded"), &Json::Bool(true));
    // An ordinary day has exact totals and does not mention rounding.
    let ordinary = run(&fixture(), 0);
    assert!(field(field(&ordinary, "data"), "balances").get("cost_totals_rounded").is_none());
}
