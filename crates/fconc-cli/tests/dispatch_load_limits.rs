//! Measured load admission affects the public insertion, repair and oracle schedules.
use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixture() -> Json {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch/load_qualified_routes.json");
    Json::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn field<'a>(value: &'a Json, name: &str) -> &'a Json {
    value.get(name).unwrap_or_else(|| panic!("missing {name}: {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object for {name}") };
    &mut fields.iter_mut().find(|(key, _)| key.as_str() == name).expect("known field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(rows) = value else { panic!("expected array") };
    rows
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(rows) = value else { panic!("expected array") };
    rows
}

fn evidence_mut<'a>(doc: &'a mut Json, truck: &str) -> &'a mut Json {
    items_mut(field_mut(doc, "load_evidence"))
        .iter_mut()
        .find(|row| row.get("truck") == Some(&Json::str(truck)))
        .expect("candidate evidence")
}

fn audit_mut<'a>(doc: &'a mut Json, truck: &str) -> &'a mut Json {
    field_mut(evidence_mut(doc, truck), "audit")
}

fn constraint_mut<'a>(audit: &'a mut Json, id: &str) -> &'a mut Json {
    items_mut(field_mut(audit, "constraints"))
        .iter_mut()
        .find(|row| row.get("id") == Some(&Json::str(id)))
        .expect("constraint")
}

fn permit_mut(doc: &mut Json) -> &mut Json {
    field_mut(constraint_mut(audit_mut(doc, "T-ok"), "scoped-permit"), "permit")
}

fn candidate<'a>(data: &'a Json, truck: &str) -> &'a Json {
    items(field(field(data, "load_qualification"), "candidates"))
        .iter()
        .find(|row| field(row, "candidate").get("truck") == Some(&Json::str(truck)))
        .expect("candidate audit")
}

fn finding(row: &Json, code: &str) -> bool {
    items(field(row, "findings")).iter().any(|value| field(value, "code") == &Json::str(code))
}

fn write(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("dispatch-load-limits-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn invoke(path: &Path, exit: i32) -> Json {
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["dispatch", "plan", "--input"]).arg(path).output().unwrap();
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
    invoke(&write(name, &doc.encode()), exit)
}

fn schedules(data: &Json) -> [&Json; 3] {
    assert_eq!(field(field(data, "oracle"), "status"), &Json::str("Exact"));
    [field(data, "pours"), field(field(data, "repair"), "pours"), field(field(data, "oracle"), "pours")]
}

fn all_waitlisted(result: &Json) {
    assert_eq!(field(result, "status"), &Json::str("ok"));
    assert_eq!(field(result, "refusal"), &Json::Null);
    let data = field(result, "data");
    assert_eq!(field(data, "served_yd3"), &Json::str("0"));
    assert_eq!(field(field(data, "repair"), "served_yd3"), &Json::str("0"));
    assert_eq!(field(field(data, "oracle"), "served_yd3"), &Json::str("0"));
    for schedule in schedules(data) {
        for pour in items(schedule) {
            assert_eq!(field(pour, "status"), &Json::str("Waitlisted"));
            assert!(pour.get("trips").is_none());
        }
    }
    let qualification = field(data, "load_qualification");
    assert_eq!(field(qualification, "evaluation"), &Json::str("CompletedAudit"));
    assert_eq!(field(qualification, "admitted"), &Json::str("0"));
}

fn refusal(result: &Json, code: u16) {
    assert!(field(result, "refusal").encode().contains(&format!("FCONC-REF-{code:03}")), "{}", result.encode());
}

#[test]
fn all_three_schedulers_select_measured_legal_candidate_and_retain_every_audit() {
    let doc = fixture();
    let result = run("qualified", &doc, 0);
    assert_eq!(field(&result, "refusal"), &Json::Null);
    let data = field(&result, "data");
    assert_eq!(field(data, "conduct_scope"), &Json::str("SuppliedTicketAndLoadChecksAtPlannedDeparture"));
    assert_eq!(field(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(field(data, "served_yd3"), &Json::str("8"));
    let report = field(data, "load_qualification");
    for (name, expected) in [
        ("generated", "3"),
        ("load_admitted", "2"),
        ("load_withheld", "1"),
        ("ticket_admitted", "2"),
        ("admitted", "1"),
        ("withheld", "2"),
    ] {
        assert_eq!(field(report, name), &Json::str(expected), "{name}");
    }
    assert_eq!(field(report, "supplied"), &doc);
    assert_eq!(field(report, "audit_digest_scope"), &Json::str("ContainingDispatchInputFile"));
    let heavy = candidate(data, "T-heavy");
    assert_eq!(field(heavy, "load_refusal"), &Json::str("FCONC-REF-103"));
    assert_eq!(field(heavy, "ticket_admitted"), &Json::Bool(true));
    assert_eq!(field(field(heavy, "audit"), "verdict"), &Json::str("NonCompliant"));
    let ticket = candidate(data, "T-ticket");
    assert_eq!(field(ticket, "load_admitted"), &Json::Bool(true));
    assert_eq!(field(ticket, "ticket_refusal"), &Json::str("FCONC-REF-101"));
    assert_eq!(field(field(ticket, "audit"), "verdict"), &Json::str("Compliant"));
    let legal = candidate(data, "T-ok");
    assert_eq!(field(legal, "admitted"), &Json::Bool(true));
    assert_eq!(field(legal, "arrive_site_us"), &Json::str("480000000"));
    for row in items(field(report, "candidates")) {
        let audit = field(row, "audit");
        assert_eq!(items(field(audit, "constraints")).len(), 5);
        assert_eq!(field(audit, "input_digest"), field(data, "input_digest"));
        assert_eq!(field(audit, "permission_to_release"), &Json::Bool(false));
        assert_eq!(field(row, "audit_error"), &Json::Null);
    }
    for schedule in schedules(data) {
        let trips = items(field(&items(schedule)[0], "trips"));
        assert_eq!(trips.len(), 1);
        assert_eq!(field(&trips[0], "truck"), &Json::str("T-ok"));
        assert_eq!(field(&trips[0], "batch_us"), &Json::str("120000000"));
        assert_eq!(field(&trips[0], "load_audit_ref"), field(legal, "identity"));
    }
}

#[test]
fn tighter_constraints_and_unknown_measurements_withhold_complete_pours() {
    for case in ["posting", "axle", "overlap", "no-evidence", "retained-mass", "drum"] {
        let mut doc = fixture();
        let audit = audit_mut(&mut doc, "T-ok");
        match case {
            "posting" => {
                *field_mut(field_mut(constraint_mut(audit, "route-posting"), "limit"), "value") = Json::str("68000");
            }
            "axle" => *field_mut(field_mut(audit, "context"), "axle_count") = Json::Null,
            "overlap" => {
                *field_mut(field_mut(field_mut(audit, "gross"), "tare"), "uncertainty") = Json::str("21");
            }
            "no-evidence" => {
                *field_mut(field_mut(field_mut(audit, "gross"), "tare"), "evidence") = Json::Null;
            }
            "retained-mass" => {
                *field_mut(field_mut(field_mut(audit, "gross"), "retained"), "value") = Json::str("800");
            }
            "drum" => {
                *field_mut(field_mut(constraint_mut(audit, "drum-capacity"), "limit"), "value") = Json::str("7");
            }
            _ => unreachable!(),
        }
        let result = run(case, &doc, 0);
        all_waitlisted(&result);
        let row = candidate(field(&result, "data"), "T-ok");
        assert_eq!(field(row, "load_refusal"), &Json::str("FCONC-REF-103"));
        assert_eq!(field(row, "ticket_admitted"), &Json::Bool(true));
        assert_eq!(field(row, "load_admitted"), &Json::Bool(false));
        assert_eq!(items(field(field(row, "audit"), "constraints")).len(), 5);
    }
}

#[test]
fn permit_must_cover_candidate_vehicle_route_and_entire_loaded_outbound_interval() {
    for case in ["expires-en-route", "future-start", "wrong-vehicle", "wrong-route"] {
        let mut doc = fixture();
        let permit = permit_mut(&mut doc);
        match case {
            "expires-en-route" => *field_mut(permit, "valid_until_us") = Json::str("479999999"),
            "future-start" => *field_mut(permit, "valid_from_us") = Json::str("180000001"),
            "wrong-vehicle" => *field_mut(permit, "vehicle") = Json::str("Other-truck"),
            "wrong-route" => items_mut(field_mut(permit, "route_segments")).truncate(1),
            _ => unreachable!(),
        }
        let result = run(case, &doc, 0);
        all_waitlisted(&result);
        let row = candidate(field(&result, "data"), "T-ok");
        assert_eq!(field(row, "load_refusal"), &Json::str("FCONC-REF-104"));
        if case == "expires-en-route" {
            assert_eq!(field(field(row, "audit"), "verdict"), &Json::str("Compliant"));
            assert!(finding(row, "permit_journey_invalid"));
        }
    }
    let mut doc = fixture();
    *field_mut(permit_mut(&mut doc), "evidence") = Json::Null;
    let result = run("missing-permit-evidence", &doc, 0);
    all_waitlisted(&result);
    assert_eq!(field(candidate(field(&result, "data"), "T-ok"), "load_refusal"), &Json::str("FCONC-REF-103"));
    // The checked-in control expires exactly at site arrival; [depart, arrival) is still covered.
    let result = run("permit-exact-arrival", &fixture(), 0);
    assert_eq!(field(candidate(field(&result, "data"), "T-ok"), "admitted"), &Json::Bool(true));
}

#[test]
fn supplied_audits_cannot_be_reused_for_another_candidate_context_or_volume() {
    for (case, code) in [
        ("volume", "evidence_volume_mismatch"),
        ("vehicle", "evidence_vehicle_mismatch"),
        ("route", "evidence_route_mismatch"),
        ("departure", "evidence_departure_mismatch"),
        ("drum", "drum_volume_mismatch"),
    ] {
        let mut doc = fixture();
        let evidence = evidence_mut(&mut doc, "T-ok");
        match case {
            "volume" => *field_mut(evidence, "volume_yd3") = Json::str("9"),
            "vehicle" => {
                *field_mut(field_mut(field_mut(evidence, "audit"), "context"), "vehicle") = Json::str("Other-truck");
            }
            "route" => {
                *field_mut(field_mut(field_mut(evidence, "audit"), "context"), "route_segments") =
                    Json::Arr(vec![Json::str("different-road")]);
            }
            "departure" => {
                *field_mut(field_mut(field_mut(evidence, "audit"), "context"), "at_us") = Json::str("179999999");
            }
            "drum" => {
                *field_mut(
                    field_mut(constraint_mut(field_mut(evidence, "audit"), "drum-capacity"), "observation"),
                    "value",
                ) = Json::str("7");
            }
            _ => unreachable!(),
        }
        let result = run(&format!("binding-{case}"), &doc, 0);
        all_waitlisted(&result);
        let row = candidate(field(&result, "data"), "T-ok");
        assert!(!matches!(field(row, "audit"), Json::Null));
        assert!(finding(row, code), "{}", row.encode());
        assert_eq!(field(row, "load_admitted"), &Json::Bool(false));
        assert_eq!(field(field(&result, "data"), "load_qualification").get("supplied"), Some(&doc));
    }
}

#[test]
fn absent_evidence_and_core_audit_errors_are_retained_without_discarding_other_results() {
    let mut missing = fixture();
    items_mut(field_mut(&mut missing, "load_evidence")).retain(|row| row.get("truck") != Some(&Json::str("T-ok")));
    let result = run("missing-candidate-evidence", &missing, 0);
    all_waitlisted(&result);
    let data = field(&result, "data");
    assert_eq!(items(field(field(data, "load_qualification"), "candidates")).len(), 3);
    let row = candidate(data, "T-ok");
    assert_eq!(field(row, "audit"), &Json::Null);
    assert_eq!(field(row, "load_refusal"), &Json::str("FCONC-REF-103"));
    assert!(finding(row, "missing_load_evidence"));

    let mut no_route = fixture();
    items_mut(field_mut(&mut no_route, "route_segments")).clear();
    let result = run("missing-route-segments", &no_route, 0);
    all_waitlisted(&result);
    assert!(finding(candidate(field(&result, "data"), "T-ok"), "missing_route_segments"));

    for (case, value, code) in
        [("negative-uncertainty", "-1".to_owned(), 103), ("overflow", i128::MAX.to_string(), 172)]
    {
        let mut doc = fixture();
        let gross = field_mut(audit_mut(&mut doc, "T-ok"), "gross");
        if case == "overflow" {
            *field_mut(&mut items_mut(field_mut(gross, "batches"))[0], "value") = Json::Str(value);
        } else {
            *field_mut(field_mut(gross, "tare"), "uncertainty") = Json::Str(value);
        }
        let result = run(case, &doc, 0);
        all_waitlisted(&result);
        let data = field(&result, "data");
        let row = candidate(data, "T-ok");
        assert_eq!(field(row, "audit"), &Json::Null);
        assert_eq!(field(field(row, "audit_error"), "refusal"), &Json::Str(format!("FCONC-REF-{code:03}")));
        assert!(finding(row, "audit_error"));
        assert_eq!(field(field(candidate(data, "T-ticket"), "audit"), "verdict"), &Json::str("Compliant"));
    }
}

#[test]
fn simultaneous_ticket_and_weight_failures_retain_both_and_consume_turn_evidence() {
    let mut doc = fixture();
    let material = &mut items_mut(field_mut(&mut items_mut(field_mut(&mut doc, "tickets"))[0], "materials"))[0];
    for forecast in items_mut(field_mut(material, "turn_forecasts")) {
        if forecast.get("truck") == Some(&Json::str("T-heavy")) {
            *field_mut(forecast, "to_assessment_revs") = Json::str("81");
        }
    }
    let result = run("two-independent-failures", &doc, 0);
    let data = field(&result, "data");
    let row = candidate(data, "T-heavy");
    assert_eq!(field(row, "load_refusal"), &Json::str("FCONC-REF-103"));
    assert_eq!(field(row, "ticket_refusal"), &Json::str("FCONC-REF-101"));
    assert_eq!(field(field(row, "audit"), "verdict"), &Json::str("NonCompliant"));
    assert_eq!(field(field(data, "ticket_qualification"), "overrun_101"), &Json::str("2"));
    assert_eq!(field(data, "served_yd3"), &Json::str("8"));
    for schedule in schedules(data) {
        assert_eq!(field(&items(field(&items(schedule)[0], "trips"))[0], "truck"), &Json::str("T-ok"));
    }
}

#[test]
fn strict_nested_inputs_and_exact_candidate_keys_reject_forged_or_unmatched_records() {
    let mut duplicate = fixture();
    let repeated = items(field(&duplicate, "load_evidence"))[1].clone();
    items_mut(field_mut(&mut duplicate, "load_evidence")).push(repeated);
    run("duplicate-candidate", &duplicate, 2);

    let mut duplicate_route = fixture();
    let repeated = items(field(&duplicate_route, "route_segments"))[0].clone();
    items_mut(field_mut(&mut duplicate_route, "route_segments")).push(repeated);
    run("duplicate-route-map", &duplicate_route, 2);

    let mut unknown_route = fixture();
    *field_mut(&mut items_mut(field_mut(&mut unknown_route, "route_segments"))[0], "route") = Json::str("undeclared");
    run("unknown-route-map", &unknown_route, 2);

    let mut unmatched = fixture();
    *field_mut(evidence_mut(&mut unmatched, "T-ok"), "batch_us") = Json::str("120000001");
    refusal(&run("unmatched-candidate", &unmatched, 3), 606);

    let mut numeric = fixture();
    *field_mut(evidence_mut(&mut numeric, "T-ok"), "batch_us") = Json::Int(120000000);
    refusal(&run("numeric-candidate-time", &numeric, 3), 175);

    let mut decimal = fixture();
    *field_mut(field_mut(field_mut(audit_mut(&mut decimal, "T-ok"), "gross"), "tare"), "value") =
        Json::obj(vec![("numerator", Json::str("60000")), ("denominator", Json::str("2"))]);
    refusal(&run("unreduced-nested-quantity", &decimal, 3), 175);

    let mut latent = fixture();
    let Json::Obj(fields) = audit_mut(&mut latent, "T-ok") else { unreachable!() };
    fields.push(("latent_true_gross".into(), Json::str("60000")));
    run("hidden-true-mass", &latent, 2);

    let mut nominal = fixture();
    let Json::Obj(fields) = evidence_mut(&mut nominal, "T-ok") else { unreachable!() };
    fields.push(("nominal_density_lb_yd3".into(), Json::str("3950")));
    run("nominal-density-substitution", &nominal, 2);
}

#[test]
fn blocking_one_load_withholds_the_whole_pour_and_keeps_capacity_for_another_order() {
    let mut doc = fixture();
    let source_load = items(field(&items(field(&doc, "pours"))[0], "loads"))[0].clone();
    let source_ticket = items(field(&doc, "tickets"))[0].clone();
    let source_evidence = evidence_mut(&mut doc, "T-ok").clone();
    let route_qualification = items(field(&source_load, "eligible"))[1].clone();

    items_mut(field_mut(&mut doc, "resources")).push(Json::obj(vec![
        ("id", Json::str("T-follow")),
        ("kind", Json::str("truck")),
        ("slots", Json::str("1")),
    ]));
    let mut follow_shift = items(field(&doc, "shifts"))[1].clone();
    *field_mut(&mut follow_shift, "truck") = Json::str("T-follow");
    *field_mut(&mut follow_shift, "batch_starts_us") = Json::Arr(vec![Json::str("240000000")]);
    items_mut(field_mut(&mut doc, "shifts")).push(follow_shift);

    let mut follow_load = source_load.clone();
    *field_mut(&mut follow_load, "id") = Json::str("follow");
    let mut follow_qualification = route_qualification.clone();
    *field_mut(&mut follow_qualification, "truck") = Json::str("T-follow");
    *field_mut(&mut follow_load, "eligible") = Json::Arr(vec![follow_qualification]);
    items_mut(field_mut(&mut items_mut(field_mut(&mut doc, "pours"))[0], "loads")).push(follow_load);

    let mut follow_material = items(field(&source_ticket, "materials"))[0].clone();
    *field_mut(&mut follow_material, "load") = Json::str("follow");
    let mut follow_turns = items(field(&follow_material, "turn_forecasts"))[1].clone();
    *field_mut(&mut follow_turns, "truck") = Json::str("T-follow");
    *field_mut(&mut follow_turns, "batch_us") = Json::str("240000000");
    *field_mut(&mut follow_material, "turn_forecasts") = Json::Arr(vec![follow_turns]);
    items_mut(field_mut(&mut items_mut(field_mut(&mut doc, "tickets"))[0], "materials")).push(follow_material);

    let mut follow_evidence = Json::parse(&source_evidence.encode().replace("T-ok", "T-follow")).unwrap();
    *field_mut(&mut follow_evidence, "load") = Json::str("follow");
    *field_mut(&mut follow_evidence, "batch_us") = Json::str("240000000");
    let follow_audit = field_mut(&mut follow_evidence, "audit");
    *field_mut(field_mut(follow_audit, "context"), "at_us") = Json::str("300000000");
    *field_mut(field_mut(constraint_mut(follow_audit, "scoped-permit"), "permit"), "valid_until_us") =
        Json::str("2000000000");
    *field_mut(field_mut(constraint_mut(follow_audit, "route-posting"), "limit"), "value") = Json::str("68000");
    items_mut(field_mut(&mut doc, "load_evidence")).push(follow_evidence);

    let mut footing = items(field(&doc, "pours"))[0].clone();
    *field_mut(&mut footing, "id") = Json::str("footing");
    *field_mut(&mut footing, "max_gap_us") = Json::Null;
    let mut footing_load = source_load;
    *field_mut(&mut footing_load, "id") = Json::str("single");
    *field_mut(&mut footing_load, "eligible") = Json::Arr(vec![route_qualification]);
    *field_mut(&mut footing, "loads") = Json::Arr(vec![footing_load]);
    items_mut(field_mut(&mut doc, "pours")).push(footing);
    let mut footing_ticket = source_ticket;
    *field_mut(&mut footing_ticket, "pour") = Json::str("footing");
    let material = &mut items_mut(field_mut(&mut footing_ticket, "materials"))[0];
    *field_mut(material, "load") = Json::str("single");
    let turns = items(field(material, "turn_forecasts"))[1].clone();
    *field_mut(material, "turn_forecasts") = Json::Arr(vec![turns]);
    items_mut(field_mut(&mut doc, "tickets")).push(footing_ticket);
    let mut footing_evidence = source_evidence;
    *field_mut(&mut footing_evidence, "pour") = Json::str("footing");
    *field_mut(&mut footing_evidence, "load") = Json::str("single");
    items_mut(field_mut(&mut doc, "load_evidence")).push(footing_evidence);

    let result = run("complete-pour-rollback", &doc, 0);
    let data = field(&result, "data");
    assert_eq!(field(data, "served_yd3"), &Json::str("8"));
    for schedule in schedules(data) {
        let pours = items(schedule);
        let deck = pours.iter().find(|row| row.get("pour") == Some(&Json::str("deck"))).unwrap();
        let footing = pours.iter().find(|row| row.get("pour") == Some(&Json::str("footing"))).unwrap();
        assert_eq!(field(deck, "status"), &Json::str("Waitlisted"));
        assert!(deck.get("trips").is_none());
        let trip = &items(field(footing, "trips"))[0];
        assert_eq!(field(trip, "truck"), &Json::str("T-ok"));
        assert_eq!(field(field(trip, "load_audit_ref"), "pour"), &Json::str("footing"));
    }
}

#[test]
fn repeated_results_are_deterministic_and_same_path_source_changes_rebind_every_audit() {
    let raw = fixture().encode();
    let path = write("deterministic", &raw);
    let first = invoke(&path, 0);
    assert_eq!(first, invoke(&path, 0));
    std::fs::write(&path, format!("{raw}\n")).unwrap();
    let second = invoke(&path, 0);
    let before = field(&first, "data");
    let after = field(&second, "data");
    assert_ne!(field(before, "input_digest"), field(after, "input_digest"));
    assert_ne!(field(&first, "anchor"), field(&second, "anchor"));
    assert_eq!(field(before, "pours"), field(after, "pours"));
    for truck in ["T-heavy", "T-ok", "T-ticket"] {
        assert_eq!(field(candidate(before, truck), "identity"), field(candidate(after, truck), "identity"));
        assert_eq!(field(field(candidate(after, truck), "audit"), "input_digest"), field(after, "input_digest"));
    }
    for name in ["routes.json", "ticketed_routes.json"] {
        let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch").join(name);
        let result = invoke(&old, 0);
        assert!(field(&result, "data").get("load_qualification").is_none());
    }
}
