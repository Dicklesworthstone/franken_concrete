//! The real CLI carries staffed Sim history through holds, recovery and completion.
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

fn fixture() -> Json {
    Json::parse(include_str!("../../../fixtures/dispatch/driver_qualified_replan.json")).unwrap()
}

fn get<'a>(value: &'a Json, name: &str) -> &'a Json {
    value.get(name).unwrap_or_else(|| panic!("missing {name}: {}", value.encode()))
}

fn field<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object") };
    &mut fields.iter_mut().find(|(key, _)| key == name).unwrap().1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("expected array") };
    values
}

fn array(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(values) = value else { panic!("expected array") };
    values
}

fn snapshot(doc: &mut Json, revision: usize) -> &mut Json {
    field(&mut array(field(doc, "revisions"))[revision], "scenario")
}

fn clock(snapshot: &mut Json) -> &mut Json {
    field(&mut array(field(snapshot, "driver_clocks"))[0], "clock")
}

fn run_raw(name: &str, verb: (&str, &str), raw: &str, exit: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("driver-replan-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args([verb.0, verb.1, "--input"]).arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(exit), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    Json::parse(&raw).unwrap()
}

fn run(name: &str, doc: &Json, exit: i32) -> Json {
    run_raw(name, ("dispatch", "replan"), &doc.encode(), exit)
}

fn refusal(name: &str, doc: &Json, code: &str) {
    let output = run(name, doc, 3);
    assert!(get(&output, "refusal").encode().contains(code), "{}", output.encode());
}

fn reports(output: &Json) -> &[Json] {
    items(get(get(output, "data"), "revisions"))
}

fn audit(report: &Json) -> &Json {
    &items(get(get(report, "driver_schedule"), "drivers"))[0]
}

#[test]
fn hold_recovery_and_completion_preserve_the_actual_driver_clock() {
    let output = run("hold-recovery", &fixture(), 0);
    let data = get(&output, "data");
    assert_eq!(get(data, "conduct_scope"), &Json::str("SuppliedRollingDriverHoursReturnCustodyTicketAndLoadChecks"));
    assert_eq!(get(data, "permission_to_release"), &Json::Bool(false));
    let initial = get(data, "initial_snapshot");
    assert_eq!(get(get(audit(initial), "at_end"), "driving_us"), &Json::str("240000000"));
    for (index, (status, driving, volume)) in
        [("Held", "60000000", "0"), ("Scheduled", "60000000", "16"), ("Completed", "240000000", "16")]
            .into_iter()
            .enumerate()
    {
        let report = &reports(&output)[index];
        assert_eq!(get(&items(get(report, "pours"))[0], "status"), &Json::str(status));
        assert_eq!(get(report, "complete_pour_yd3"), &Json::str(volume));
        assert_eq!(get(get(audit(report), "at_decision"), "driving_us"), &Json::str(driving));
        assert_eq!(get(get(report, "driver_schedule"), "admissible"), &Json::Bool(true));
        assert_eq!(get(audit(report), "input_digest"), get(data, "input_digest"));
    }
    let held = &reports(&output)[0];
    let retained = get(&items(get(held, "frozen"))[0], "trip");
    assert_eq!(get(retained, "driver"), &Json::str("driver-ana"));
    assert_eq!(get(get(get(retained, "driver_binding_ref"), "snapshot"), "kind"), &Json::str("Initial"));
    assert_eq!(get(retained, "driver_binding_ref"), get(retained, "return_audit_ref"));
    let completed = &reports(&output)[2];
    assert_eq!(get(get(completed, "generation"), "generated"), &Json::str("0"));
    for trip in items(get(&items(get(completed, "pours"))[0], "trips")) {
        assert_eq!(get(trip, "driver"), &Json::str("driver-ana"));
        assert_eq!(get(trip, "current_load_audit_ref"), &Json::Null);
        assert_eq!(get(trip, "current_driver_binding_matches"), &Json::Bool(false));
    }
}

#[test]
fn every_exported_clock_can_be_reaudited_by_the_registered_driver_verb() {
    let output = run("export-clocks", &fixture(), 0);
    let initial = get(get(&output, "data"), "initial_snapshot");
    for (index, report) in std::iter::once(initial).chain(reports(&output)).enumerate() {
        let prior = audit(report);
        let replay = run_raw(&format!("reaudit-{index}"), ("driver", "clocks"), &get(prior, "supplied").encode(), 0);
        for name in ["admissible", "findings", "exceptions", "at_decision", "at_end"] {
            assert_eq!(get(get(&replay, "data"), name), get(prior, name));
        }
    }
}

#[test]
fn elapsed_driving_radius_and_evidence_cannot_be_rewritten() {
    for mode in ["duty", "radius", "evidence"] {
        let mut doc = fixture();
        array(field(&mut doc, "revisions")).truncate(1);
        let segments = array(field(clock(snapshot(&mut doc, 0)), "segments"));
        let driven = segments.iter_mut().find(|s| get(get(s, "duty"), "kind") == &Json::str("Driving")).unwrap();
        match mode {
            "duty" => *field(driven, "duty") = Json::obj(vec![("kind", Json::str("OffDuty"))]),
            "radius" => *field(driven, "max_air_miles") = Json::str("1"),
            _ => *field(driven, "evidence") = Json::str("replacement-evidence"),
        }
        refusal(mode, &doc, "FCONC-REF-606");
    }
}

#[test]
fn driver_history_cannot_be_dropped_or_changed_to_another_cycle() {
    for mode in ["roster", "cycle", "day"] {
        let mut doc = fixture();
        array(field(&mut doc, "revisions")).truncate(1);
        let snapshot = snapshot(&mut doc, 0);
        match mode {
            "roster" => {
                array(field(snapshot, "driver_clocks")).clear();
                array(field(snapshot, "driver_assignments")).clear();
            }
            "cycle" => *field(clock(snapshot), "cycle") = Json::str("SeventyInEight"),
            _ => *field(clock(snapshot), "carrier_day_origin_us") = Json::str("1"),
        }
        refusal(mode, &doc, "FCONC-REF-606");
    }
}

#[test]
fn an_unproved_initial_driver_schedule_cannot_mint_history() {
    let mut doc = fixture();
    *field(clock(field(&mut doc, "initial")), "rule") = Json::Null;
    refusal("initial-unknown-rule", &doc, "FCONC-REF-105");
}

#[test]
fn a_started_trip_cannot_change_its_driver_binding_evidence() {
    let mut doc = fixture();
    array(field(&mut doc, "revisions")).truncate(1);
    let assignments = array(field(snapshot(&mut doc, 0), "driver_assignments"));
    *field(&mut assignments[0], "evidence") = Json::str("replacement-assignment");
    let output = run("changed-frozen-assignment", &doc, 0);
    let report = &reports(&output)[0];
    assert_eq!(get(report, "dispatch_withheld"), &Json::Bool(true));
    assert_eq!(get(get(report, "driver_schedule"), "admissible"), &Json::Bool(false));
    let frozen = get(&items(get(report, "frozen"))[0], "trip");
    assert_eq!(get(frozen, "driver"), &Json::str("driver-ana"));
    assert_eq!(get(frozen, "current_driver_binding_matches"), &Json::Bool(false));
    assert_eq!(get(get(audit(report), "at_decision"), "driving_us"), &Json::str("60000000"));
}

#[test]
fn staffed_chains_cannot_downgrade_their_schema() {
    for schema in ["fconc.dispatch.load-qualified-routes.v1", "fconc.dispatch.return-qualified-routes.v1"] {
        let mut doc = fixture();
        *field(snapshot(&mut doc, 0), "schema") = Json::str(schema);
        run(schema, &doc, 2);
    }
}

#[test]
fn identical_staffed_replays_are_deterministic_and_strict_json_is_preserved() {
    let doc = fixture();
    assert_eq!(run("deterministic", &doc, 0), run("deterministic", &doc, 0));
    let duplicate = doc.encode().replacen("\"schema\":", "\"schema\":\"duplicate\",\"schema\":", 1);
    let refused = run_raw("duplicate", ("dispatch", "replan"), &duplicate, 3);
    assert!(get(&refused, "refusal").encode().contains("FCONC-REF-175"));
}
