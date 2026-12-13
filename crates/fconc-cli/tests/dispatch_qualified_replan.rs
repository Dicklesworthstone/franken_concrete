//! Qualified rolling snapshots retain immutable admission evidence through holds and recovery.
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

fn fixture() -> Json {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch/qualified_replan.json");
    Json::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}
fn get<'a>(value: &'a Json, name: &str) -> &'a Json {
    value.get(name).unwrap_or_else(|| panic!("missing {name}: {}", value.encode()))
}
fn field<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("object required") };
    &mut fields.iter_mut().find(|(key, _)| key.as_str() == name).unwrap().1
}
fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array required") };
    values
}
fn array(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(values) = value else { panic!("array required") };
    values
}
fn revision(doc: &mut Json, index: usize) -> &mut Json {
    &mut array(field(doc, "revisions"))[index]
}
fn scenario(doc: &mut Json, index: usize) -> &mut Json {
    field(revision(doc, index), "scenario")
}
fn evidence<'a>(snapshot: &'a mut Json, load: &str) -> &'a mut Json {
    array(field(snapshot, "load_evidence")).iter_mut().find(|row| row.get("load") == Some(&Json::str(load))).unwrap()
}
fn constraint<'a>(audit: &'a mut Json, id: &str) -> &'a mut Json {
    array(field(audit, "constraints")).iter_mut().find(|row| row.get("id") == Some(&Json::str(id))).unwrap()
}
fn posting(snapshot: &mut Json, load: &str, value: &str) {
    *field(field(constraint(field(evidence(snapshot, load), "audit"), "route-posting"), "limit"), "value") =
        Json::str(value);
}
fn invoke(name: &str, raw: &str, exit: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("qualified-replan-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["dispatch", "replan", "--input"]).arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(exit), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    let result = Json::parse(&raw).unwrap();
    assert_eq!(get(get(&result, "world"), "kind"), &Json::str("Sim"));
    assert_eq!(get(get(&result, "epistemic"), "decision_grade"), &Json::Bool(false));
    result
}
fn run(name: &str, doc: &Json, exit: i32) -> Json {
    invoke(name, &doc.encode(), exit)
}
fn reports(result: &Json) -> &[Json] {
    items(get(get(result, "data"), "revisions"))
}
fn trips(report: &Json) -> &[Json] {
    items(get(&items(get(report, "pours"))[0], "trips"))
}
fn candidate<'a>(report: &'a Json, load: &str) -> &'a Json {
    items(get(get(report, "load_qualification"), "candidates"))
        .iter()
        .find(|row| get(row, "candidate").get("load") == Some(&Json::str(load)))
        .unwrap()
}
fn reference(value: &Json, kind: &str, id: Option<&str>) {
    assert_eq!(get(get(value, "snapshot"), "kind"), &Json::str(kind));
    if let Some(id) = id {
        assert_eq!(get(get(value, "snapshot"), "id"), &Json::str(id));
    }
    let Json::Str(hash) = get(value, "snapshot_digest") else { panic!("digest string") };
    assert_eq!(hash.len(), 64);
}
fn refused(result: &Json, code: &str) {
    assert!(get(result, "refusal").encode().contains(code), "{}", result.encode());
}

#[test]
fn hold_recovery_and_completion_preserve_original_admission_and_current_audits() {
    let result = run("fixture", &fixture(), 0);
    let data = get(&result, "data");
    assert_eq!(get(data, "conduct_scope"), &Json::str("SuppliedTicketAndLoadChecksAtEachSnapshot"));
    assert_eq!(get(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(get(get(data, "replay_work"), "candidate_combinations"), &Json::str("6"));
    assert_eq!(get(get(data, "replay_work"), "constraints"), &Json::str("30"));
    let initial = get(data, "initial_snapshot");
    let initial_trips = items(get(&items(get(data, "initial_pours"))[0], "trips"));
    let original = get(&initial_trips[0], "load_audit_ref");
    reference(original, "Initial", None);
    assert_eq!(get(original, "snapshot_digest"), get(initial, "snapshot_digest"));
    let held = &reports(&result)[0];
    assert_eq!(get(held, "complete_pour_yd3"), &Json::str("0"));
    assert_eq!(get(&items(get(held, "pours"))[0], "status"), &Json::str("Held"));
    assert_eq!(get(candidate(held, "second"), "load_refusal"), &Json::str("FCONC-REF-103"));
    assert_eq!(get(candidate(held, "second"), "ticket_admitted"), &Json::Bool(true));
    let retained = get(&items(get(held, "frozen"))[0], "trip");
    assert_eq!(get(retained, "load_audit_ref"), original);
    assert_eq!(get(retained, "historical_load_audit_ref"), original);
    reference(get(retained, "current_load_audit_ref"), "Revision", Some("load-held"));
    assert_eq!(get(retained, "batch_us"), &Json::str("60000000"));
    assert_eq!(get(retained, "current_candidate_matches_trip"), &Json::Bool(true));
    let recovered = &reports(&result)[1];
    assert_eq!(get(recovered, "complete_pour_yd3"), &Json::str("16"));
    assert_eq!(get(&trips(recovered)[0], "load_audit_ref"), original);
    let replacement = &trips(recovered)[1];
    assert_eq!(get(replacement, "batch_us"), &Json::str("660000000"));
    reference(get(replacement, "load_audit_ref"), "Revision", Some("load-recovered"));
    let completed = &reports(&result)[2];
    assert_eq!(get(completed, "complete_pour_yd3"), &Json::str("16"));
    assert_eq!(get(completed, "discharged_yd3"), &Json::str("16"));
    assert_eq!(get(&items(get(completed, "pours"))[0], "status"), &Json::str("Completed"));
    assert_eq!(get(get(completed, "generation"), "generated"), &Json::str("0"));
    for (index, trip) in trips(completed).iter().enumerate() {
        assert_eq!(get(trip, "current_load_audit_ref"), &Json::Null);
        assert_eq!(get(trip, "current_candidate_admitted"), &Json::Bool(false));
        assert_eq!(get(trip, "current_candidate_matches_trip"), &Json::Bool(false));
        assert_eq!(get(trip, "load_audit_ref"), get(&trips(recovered)[index], "load_audit_ref"));
    }
    for snapshot in std::iter::once(initial).chain(reports(&result)) {
        for row in items(get(get(snapshot, "load_qualification"), "candidates")) {
            assert_eq!(get(get(row, "audit"), "input_digest"), get(data, "input_digest"));
            assert_eq!(get(get(row, "identity"), "snapshot_digest"), get(snapshot, "snapshot_digest"));
        }
    }
}

#[test]
fn initial_selection_must_pass_full_qualification_and_no_snapshot_may_downgrade() {
    let mut refused_initial = fixture();
    posting(field(&mut refused_initial, "initial"), "first", "68000");
    run("refused-initial-selection", &refused_initial, 2);
    for (index, schema) in [
        (None, "fconc.dispatch.routes.v1"),
        (Some(0), "fconc.dispatch.ticketed-routes.v1"),
        (Some(1), "fconc.dispatch.plan.v1"),
    ] {
        let mut doc = fixture();
        let snapshot = match index {
            None => field(&mut doc, "initial"),
            Some(index) => scenario(&mut doc, index),
        };
        *field(snapshot, "schema") = Json::str(schema);
        run(&format!("downgrade-{index:?}"), &doc, 2);
    }
    let mut numeric = fixture();
    *field(revision(&mut numeric, 0), "freeze_until_us") = Json::Int(180000000);
    refused(&run("numeric-freeze", &numeric, 3), "FCONC-REF-175");
    let duplicate = fixture().encode().replacen("\"schema\":", "\"schema\":\"duplicate\",\"schema\":", 1);
    refused(&invoke("duplicate-key", &duplicate, 3), "FCONC-REF-175");
}

#[test]
fn current_refusal_never_replaces_the_started_trips_original_observations() {
    let mut doc = fixture();
    posting(scenario(&mut doc, 0), "first", "68000");
    let result = run("started-now-refused", &doc, 0);
    let data = get(&result, "data");
    let initial = candidate(get(data, "initial_snapshot"), "first");
    let current = candidate(&reports(&result)[0], "first");
    assert_eq!(get(get(initial, "audit"), "admissible"), &Json::Bool(true));
    assert_eq!(get(get(current, "audit"), "admissible"), &Json::Bool(false));
    let frozen = get(&items(get(&reports(&result)[0], "frozen"))[0], "trip");
    assert_eq!(get(frozen, "load_audit_ref"), get(initial, "identity"));
    assert_eq!(get(frozen, "current_load_audit_ref"), get(current, "identity"));
    assert_eq!(get(frozen, "current_candidate_admitted"), &Json::Bool(false));
    assert_eq!(get(frozen, "current_candidate_matches_trip"), &Json::Bool(true));
    assert_eq!(get(&reports(&result)[1], "complete_pour_yd3"), &Json::str("16"));
}

#[test]
fn changed_route_clocks_cannot_be_attached_to_immutable_started_trip() {
    let mut doc = fixture();
    array(field(&mut doc, "revisions")).truncate(1);
    *field(&mut array(field(scenario(&mut doc, 0), "routes"))[0], "outbound_us") = Json::str("120000000");
    let result = run("changed-route", &doc, 0);
    let row = &reports(&result)[0];
    let frozen = get(&items(get(row, "frozen"))[0], "trip");
    assert_eq!(get(frozen, "arrive_site_us"), &Json::str("180000000"));
    assert_eq!(get(frozen, "finish_us"), &Json::str("300000000"));
    assert_eq!(get(frozen, "return_us"), &Json::str("360000000"));
    assert_eq!(get(frozen, "current_candidate_matches_trip"), &Json::Bool(false));
    assert_eq!(get(candidate(row, "first"), "arrive_site_us"), &Json::str("240000000"));
    assert!(
        items(get(&items(get(row, "pours"))[0], "holds"))
            .iter()
            .any(|hold| hold.get("reason") == Some(&Json::str("FrozenAlternativeChanged")))
    );
}

fn extra_start(snapshot: &mut Json, with_evidence: bool) {
    array(field(&mut array(field(snapshot, "shifts"))[0], "batch_starts_us")).push(Json::str("0"));
    if with_evidence {
        let mut row = evidence(snapshot, "first").clone();
        *field(&mut row, "batch_us") = Json::str("0");
        *field(field(field(&mut row, "audit"), "context"), "at_us") = Json::str("60000000");
        array(field(snapshot, "load_evidence")).push(row);
    }
}

#[test]
fn only_verified_selected_past_keys_regenerate_and_unused_evidence_still_refuses() {
    let mut doc = fixture();
    array(field(&mut doc, "revisions")).truncate(1);
    extra_start(field(&mut doc, "initial"), true);
    extra_start(scenario(&mut doc, 0), false);
    let result = run("unselected-past-filtered", &doc, 0);
    assert_eq!(get(get(&reports(&result)[0], "generation"), "before_decision"), &Json::str("1"));
    assert_eq!(get(get(&reports(&result)[0], "generation"), "generated"), &Json::str("2"));
    let mut stale = doc.clone();
    let mut evidence = evidence(scenario(&mut stale, 0), "first").clone();
    *field(&mut evidence, "batch_us") = Json::str("0");
    *field(field(field(&mut evidence, "audit"), "context"), "at_us") = Json::str("60000000");
    array(field(scenario(&mut stale, 0), "load_evidence")).push(evidence);
    refused(&run("stale-load-evidence", &stale, 3), "FCONC-REF-606");
    let material = &mut array(field(&mut array(field(scenario(&mut doc, 0), "tickets"))[0], "materials"))[0];
    array(field(material, "turn_forecasts")).push(Json::obj(vec![
        ("route", Json::str("road")),
        ("truck", Json::str("A")),
        ("batch_us", Json::str("0")),
        ("added_site_hold_us", Json::str("0")),
        ("departure_revs", Json::str("0")),
        ("stated_anchor_revs", Json::Null),
        ("to_assessment_revs", Json::str("1")),
    ]));
    refused(&run("stale-turn-evidence", &doc, 3), "FCONC-REF-606");
}

#[test]
fn withheld_future_start_does_not_become_completed_history_when_requalified_late() {
    let mut doc = fixture();
    array(field(&mut doc, "revisions")).truncate(2);
    *field(scenario(&mut doc, 0), "as_of_us") = Json::str("30000000");
    *field(revision(&mut doc, 0), "freeze_until_us") = Json::str("90000000");
    posting(scenario(&mut doc, 0), "first", "68000");
    *field(scenario(&mut doc, 1), "as_of_us") = Json::str("400000000");
    *field(revision(&mut doc, 1), "freeze_until_us") = Json::str("400000000");
    let result = run("unconfirmed-start", &doc, 0);
    let late = &reports(&result)[1];
    assert_eq!(get(late, "discharged_yd3"), &Json::str("0"));
    assert_eq!(get(late, "complete_pour_yd3"), &Json::str("0"));
    assert_eq!(get(candidate(late, "first"), "admitted"), &Json::Bool(true));
    assert!(
        items(get(&items(get(late, "pours"))[0], "holds"))
            .iter()
            .any(|hold| hold.get("reason") == Some(&Json::str("FrozenStartUnconfirmed")))
    );
}

fn single_future_snapshot(snapshot: &mut Json, at: &str, posting_limit: &str) {
    *field(snapshot, "as_of_us") = Json::str(at);
    array(field(&mut array(field(snapshot, "pours"))[0], "loads")).truncate(1);
    array(field(&mut array(field(snapshot, "tickets"))[0], "materials")).truncate(1);
    array(field(snapshot, "load_evidence")).truncate(1);
    *field(&mut array(field(snapshot, "shifts"))[0], "batch_starts_us") = Json::Arr(vec![Json::str("600000000")]);
    let row = evidence(snapshot, "first");
    *field(row, "batch_us") = Json::str("600000000");
    *field(field(field(row, "audit"), "context"), "at_us") = Json::str("660000000");
    posting(snapshot, "first", posting_limit);
}

#[test]
fn new_volume_or_pump_after_whole_waitlist_gets_a_new_admitting_origin() {
    for mode in ["volume", "pump"] {
        let mut doc = fixture();
        array(field(&mut doc, "revisions")).truncate(2);
        single_future_snapshot(field(&mut doc, "initial"), "0", "72000");
        single_future_snapshot(scenario(&mut doc, 0), "10000000", "68000");
        single_future_snapshot(scenario(&mut doc, 1), "20000000", "72000");
        *field(revision(&mut doc, 0), "freeze_until_us") = Json::str("10000000");
        *field(revision(&mut doc, 1), "freeze_until_us") = Json::str("20000000");
        let selected = array(field(&mut array(field(&mut doc, "selection"))[0], "trips"));
        selected.truncate(1);
        *field(&mut selected[0], "alternative") = Json::str("4:road|1:A@600000000+0");
        let current = scenario(&mut doc, 1);
        if mode == "volume" {
            let load = &mut array(field(&mut array(field(current, "pours"))[0], "loads"))[0];
            *field(load, "volume_yd3") = Json::str("9");
            *field(&mut array(field(load, "eligible"))[0], "max_yd3") = Json::str("9");
            let entry = evidence(current, "first");
            *field(entry, "volume_yd3") = Json::str("9");
            *field(field(constraint(field(entry, "audit"), "drum-capacity"), "observation"), "value") = Json::str("9");
        } else {
            array(field(current, "resources")).push(Json::obj(vec![
                ("id", Json::str("other-pump")),
                ("kind", Json::str("pump")),
                ("slots", Json::str("1")),
            ]));
            *field(&mut array(field(current, "pours"))[0], "pump") = Json::str("other-pump");
            *field(&mut array(field(current, "routes"))[0], "pump") = Json::str("other-pump");
        }
        let result = run(&format!("new-origin-{mode}"), &doc, 0);
        assert_eq!(get(&items(get(&reports(&result)[0], "pours"))[0], "status"), &Json::str("Waitlisted"));
        assert!(items(get(&reports(&result)[0], "frozen")).is_empty());
        let trip = &trips(&reports(&result)[1])[0];
        assert_eq!(get(trip, "volume_yd3"), &Json::str(if mode == "volume" { "9" } else { "8" }));
        reference(get(trip, "load_audit_ref"), "Revision", Some("load-recovered"));
        assert_eq!(get(trip, "historical_load_audit_ref"), &Json::Null);
        assert_eq!(get(trip, "load_audit_ref"), get(trip, "current_load_audit_ref"));
        assert_eq!(get(trip, "current_candidate_matches_trip"), &Json::Bool(true));
        let original = &items(get(&items(get(get(&result, "data"), "initial_pours"))[0], "trips"))[0];
        assert_eq!(get(original, "volume_yd3"), &Json::str("8"));
        assert_ne!(get(original, "load_audit_ref"), get(trip, "load_audit_ref"));
    }
}

fn reverse_objects(value: &mut Json) {
    match value {
        Json::Obj(fields) => {
            for (_, value) in fields.iter_mut() {
                reverse_objects(value);
            }
            fields.reverse();
        }
        Json::Arr(values) => {
            for value in values {
                reverse_objects(value);
            }
        }
        _ => {}
    }
}

#[test]
fn snapshot_namespaces_and_canonical_digests_are_distinct_from_exact_file_bytes() {
    let mut doc = fixture();
    array(field(&mut doc, "revisions")).truncate(1);
    let initial = get(&doc, "initial").clone();
    *field(revision(&mut doc, 0), "scenario") = initial;
    *field(revision(&mut doc, 0), "id") = Json::str("initial");
    *field(revision(&mut doc, 0), "freeze_until_us") = Json::str("0");
    let first = run("snapshot-digests", &doc, 0);
    assert_eq!(first, run("snapshot-digests", &doc, 0));
    let data = get(&first, "data");
    let initial = get(data, "initial_snapshot");
    let current = &reports(&first)[0];
    assert_eq!(get(initial, "snapshot_digest"), get(current, "snapshot_digest"));
    let trip = &trips(current)[0];
    reference(get(trip, "load_audit_ref"), "Initial", None);
    reference(get(trip, "current_load_audit_ref"), "Revision", Some("initial"));
    assert_ne!(get(trip, "load_audit_ref"), get(trip, "current_load_audit_ref"));
    reverse_objects(&mut doc);
    let reordered = run("snapshot-digests", &doc, 0);
    assert_ne!(get(data, "input_digest"), get(get(&reordered, "data"), "input_digest"));
    assert_ne!(get(&first, "anchor"), get(&reordered, "anchor"));
    assert_eq!(
        get(initial, "snapshot_digest"),
        get(get(get(&reordered, "data"), "initial_snapshot"), "snapshot_digest")
    );
    assert_eq!(get(current, "snapshot_digest"), get(&reports(&reordered)[0], "snapshot_digest"));
    let whitespace = invoke("snapshot-digests", &(doc.encode() + "\n"), 0);
    assert_ne!(get(get(&reordered, "data"), "input_digest"), get(get(&whitespace, "data"), "input_digest"));
    assert_eq!(get(&reports(&reordered)[0], "snapshot_digest"), get(&reports(&whitespace)[0], "snapshot_digest"));
}

#[test]
fn replay_wide_budgets_refuse_before_individual_snapshots_expand_or_audit() {
    for mode in ["candidates", "constraints", "evidence"] {
        let mut doc = fixture();
        let mut snapshot = get(&doc, "initial").clone();
        match mode {
            "candidates" => {
                for (index, shift) in array(field(&mut snapshot, "shifts")).iter_mut().enumerate() {
                    let start = if index == 0 { 60_000_000 } else { 600_000_000 };
                    *field(shift, "batch_starts_us") =
                        Json::Arr((0..500).map(|offset| Json::Str((start + offset).to_string())).collect());
                }
            }
            "constraints" => {
                for entry in array(field(&mut snapshot, "load_evidence")) {
                    *field(field(entry, "audit"), "constraints") = Json::Arr(
                        (0..2048)
                            .map(|index| {
                                Json::obj(vec![
                                    ("id", Json::Str(format!("c{index}"))),
                                    ("kind", Json::str("Gross")),
                                    ("scope", Json::obj(vec![("kind", Json::str("Gross"))])),
                                ])
                            })
                            .collect(),
                    );
                }
            }
            "evidence" => {
                for entry in array(field(&mut snapshot, "load_evidence")) {
                    let audit = field(entry, "audit");
                    *field(field(field(audit, "context"), "route_rule"), "precedence") =
                        Json::Arr(vec![Json::str("r"); 4096]);
                    for constraint in array(field(audit, "constraints")) {
                        *field(field(constraint, "rule"), "precedence") = Json::Arr(vec![Json::str("r"); 1024]);
                    }
                }
            }
            _ => unreachable!(),
        }
        *field(&mut doc, "initial") = snapshot.clone();
        *field(&mut doc, "revisions") = Json::Arr(
            (0..8)
                .map(|index| {
                    Json::obj(vec![
                        ("id", Json::Str(format!("r{index}"))),
                        ("scenario", snapshot.clone()),
                        ("freeze_until_us", Json::str("0")),
                        ("frozen", Json::Arr(vec![])),
                    ])
                })
                .collect(),
        );
        let result = run(&format!("budget-{mode}"), &doc, 3);
        refused(&result, "FCONC-REF-606");
        let message = result.encode();
        assert!(message.contains("qualified replay exceeds"), "{message}");
        assert!(
            message.contains(match mode {
                "candidates" => "8192",
                "constraints" => "32768",
                _ => "131072",
            }),
            "{message}"
        );
    }
}

#[test]
fn finite_replan_contract_remains_available_without_qualified_fields() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch/replan_recovery.json");
    let raw = std::fs::read_to_string(path).unwrap();
    let result = invoke("legacy", &raw, 0);
    let data = get(&result, "data");
    assert_eq!(get(data, "conduct_scope"), &Json::str("TimingAndCapacityOnly"));
    assert!(data.get("initial_snapshot").is_none());
    assert_eq!(get(&reports(&result)[1], "complete_pour_yd3"), &Json::str("24"));
}
