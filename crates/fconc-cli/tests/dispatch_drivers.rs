//! Real CLI coverage for jointly staffed routes, exact clocks, immutable evidence and selected timelines.
use fconc_core::gaterec::json::Json;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

const INPUT: &str = include_str!("../../../fixtures/dispatch/driver_qualified_routes.json");
const HOUR: i64 = 3_600_000_000;
const MINUTE: i64 = 60_000_000;

fn field<'a>(value: &'a Json, name: &str) -> &'a Json {
    value.get(name).unwrap_or_else(|| panic!("missing {name}: {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object") };
    &mut fields.iter_mut().find(|(key, _)| key == name).expect("known field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("expected array: {}", value.encode()) };
    values
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(values) = value else { panic!("expected array") };
    values
}

fn exact(value: i64) -> Json {
    Json::Str(value.to_string())
}

fn write(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("dispatch-drivers-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn invoke(group: &str, verb: &str, path: &Path, exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args([group, verb, "--input"]).arg(path).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "{raw}");
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    let value = Json::parse(&raw).unwrap();
    assert_eq!(field(&value, "exit"), &Json::Int(i128::from(exit)));
    assert_eq!(field(field(&value, "world"), "kind"), &Json::str("Sim"));
    assert_eq!(field(field(&value, "epistemic"), "decision_grade"), &Json::Bool(false));
    value
}

fn run(name: &str, input: &Json, exit: i32) -> Json {
    invoke("dispatch", "plan", &write(name, &input.encode()), exit)
}

fn input() -> Json {
    Json::parse(INPUT).unwrap()
}

fn clock_mut(input: &mut Json) -> &mut Json {
    field_mut(&mut items_mut(field_mut(input, "driver_clocks"))[0], "clock")
}

fn outcomes(response: &Json) -> [&Json; 3] {
    let data = field(response, "data");
    assert_eq!(field(field(data, "oracle"), "status"), &Json::str("Exact"));
    [data, field(data, "repair"), field(data, "oracle")]
}

fn all_serve(response: &Json, volume: &str) {
    assert_eq!(field(response, "refusal"), &Json::Null);
    for outcome in outcomes(response) {
        assert_eq!(field(outcome, "served_yd3"), &Json::str(volume));
        let audit = field(outcome, "driver_schedule");
        assert_eq!(field(audit, "admissible"), &Json::Bool(true));
        assert_eq!(field(audit, "admission_refusal"), &Json::Null);
        assert_eq!(field(audit, "permission_to_release"), &Json::Bool(false));
    }
}

fn refusal(response: &Json, code: u16) {
    assert!(field(response, "refusal").encode().contains(&format!("FCONC-REF-{code}")), "{}", response.encode());
}

fn candidate<'a>(summary: &'a Json, truck: &str) -> &'a Json {
    items(field(summary, "candidates"))
        .iter()
        .find(|row| field(field(row, "candidate"), "truck") == &Json::str(truck))
        .expect("original candidate")
}

fn driver<'a>(audit: &'a Json, name: &str) -> &'a Json {
    items(field(audit, "drivers")).iter().find(|row| field(row, "driver") == &Json::str(name)).expect("driver audit")
}

#[test]
fn original_bindings_survive_all_qualifiers_and_every_selected_timeline_is_replayable() {
    let input = input();
    let response = run("qualified", &input, 0);
    all_serve(&response, "8");
    let data = field(&response, "data");
    assert_eq!(
        field(data, "conduct_scope"),
        &Json::str("SuppliedJointDriverHoursWithReturnCustodyTicketAndLoadChecks")
    );
    assert_eq!(field(data, "permission_to_release"), &Json::Bool(false));
    let summary = field(data, "driver_qualification");
    assert_eq!(field(summary, "generated"), &Json::str("3"));
    assert_eq!(field(summary, "assignable"), &Json::str("3"));
    assert_eq!(field(summary, "hos_scope"), &Json::str("CompleteSelectedSchedule"));
    for truck in ["T-heavy", "T-ok", "T-ticket"] {
        let row = candidate(summary, truck);
        assert_eq!(field(row, "driver"), &Json::str("driver-ana"));
        assert_eq!(field(row, "assignable"), &Json::Bool(true));
        assert_eq!(field(row, "identity"), field(candidate(field(data, "load_qualification"), truck), "identity"));
    }
    // These fail other independent qualifiers even though their original driver bindings are inspectable.
    assert_eq!(field(candidate(field(data, "load_qualification"), "T-heavy"), "admitted"), &Json::Bool(false));
    assert_eq!(field(candidate(field(data, "load_qualification"), "T-ticket"), "admitted"), &Json::Bool(false));
    let baseline = &items(field(summary, "baseline_drivers"))[0];
    assert_eq!(field(field(baseline, "at_end"), "driving_us"), &Json::str("0"));
    assert_eq!(field(field(baseline, "at_end"), "cycle_on_duty_us"), &Json::str("3000000000"));
    let expected_digest = field(data, "input_digest");
    for (index, outcome) in outcomes(&response).into_iter().enumerate() {
        let trip = &items(field(&items(field(outcome, "pours"))[0], "trips"))[0];
        assert_eq!(field(trip, "truck"), &Json::str("T-ok"));
        assert_eq!(field(trip, "driver"), &Json::str("driver-ana"));
        assert_eq!(field(field(trip, "driver_audit_ref"), "driver"), &Json::str("driver-ana"));
        let audit = driver(field(outcome, "driver_schedule"), "driver-ana");
        assert_eq!(field(audit, "input_digest"), expected_digest);
        assert_eq!(field(audit, "input_digest_scope"), &Json::str("ContainingDispatchInputFile"));
        assert_eq!(field(field(audit, "at_decision"), "driving_us"), &Json::str("0"));
        // Both route legs count; batch, unloading, wash and turnaround remain on duty.
        assert_eq!(field(field(audit, "at_end"), "driving_us"), &Json::str("600000000"));
        assert_eq!(field(field(audit, "at_end"), "cycle_on_duty_us"), &Json::str("3000000000"));
        let supplied = field(audit, "supplied");
        assert_ne!(supplied, field(baseline, "supplied"));
        let replay = invoke("driver", "clocks", &write(&format!("selected-clock-{index}"), &supplied.encode()), 0);
        let replay = field(&replay, "data");
        for key in ["admissible", "findings", "exceptions", "at_decision", "at_end"] {
            assert_eq!(field(replay, key), field(audit, key), "{key}");
        }
    }
}

fn two_pours() -> Json {
    let mut doc = input();
    let mut pour = items(field(&doc, "pours"))[0].clone();
    *field_mut(&mut pour, "id") = Json::str("wall");
    let load = &mut items_mut(field_mut(&mut pour, "loads"))[0];
    items_mut(field_mut(load, "eligible")).retain(|row| field(row, "truck") == &Json::str("T-ticket"));

    let mut ticket = items(field(&doc, "tickets"))[0].clone();
    *field_mut(&mut ticket, "pour") = Json::str("wall");
    let material = &mut items_mut(field_mut(&mut ticket, "materials"))[0];
    let forecasts = items_mut(field_mut(material, "turn_forecasts"));
    forecasts.retain(|row| field(row, "truck") == &Json::str("T-ticket"));
    *field_mut(&mut forecasts[0], "to_assessment_revs") = Json::str("80");

    let mut evidence = items(field(&doc, "load_evidence"))
        .iter()
        .find(|row| field(row, "truck") == &Json::str("T-ticket"))
        .unwrap()
        .clone();
    *field_mut(&mut evidence, "pour") = Json::str("wall");
    let mut assignment = items(field(&doc, "driver_assignments"))
        .iter()
        .find(|row| field(row, "truck") == &Json::str("T-ticket"))
        .unwrap()
        .clone();
    *field_mut(&mut assignment, "pour") = Json::str("wall");
    items_mut(field_mut(&mut doc, "pours")).push(pour);
    items_mut(field_mut(&mut doc, "tickets")).push(ticket);
    items_mut(field_mut(&mut doc, "load_evidence")).push(evidence);
    items_mut(field_mut(&mut doc, "driver_assignments")).push(assignment);
    doc
}

fn second_driver_for_wall(doc: &mut Json) {
    let mut second = items(field(doc, "driver_clocks"))[0].clone();
    *field_mut(field_mut(&mut second, "clock"), "driver") = Json::str("driver-bea");
    items_mut(field_mut(doc, "driver_clocks")).push(second);
    for assignment in items_mut(field_mut(doc, "driver_assignments")) {
        if field(assignment, "pour") == &Json::str("wall") {
            *field_mut(assignment, "driver") = Json::str("driver-bea");
        }
    }
}

#[test]
fn one_driver_cannot_staff_overlapping_trips_on_independent_trucks() {
    let mut doc = two_pours();
    all_serve(&run("one-driver-two-trucks", &doc, 0), "8");
    second_driver_for_wall(&mut doc);
    let response = run("two-drivers-two-trucks", &doc, 0);
    all_serve(&response, "16");
    for outcome in outcomes(&response) {
        assert_eq!(items(field(field(outcome, "driver_schedule"), "assignments")).len(), 2);
    }
}

fn duty(id: &str, start: i64, end: i64, kind: &str) -> Json {
    Json::obj(vec![
        ("id", Json::str(id)),
        ("start_us", exact(start)),
        ("end_us", exact(end)),
        ("duty", Json::obj(vec![("kind", Json::str(kind))])),
        ("max_air_miles", Json::Null),
        ("evidence", Json::Str(format!("supplied-{id}"))),
    ])
}

fn move_ticket_truck_start(doc: &mut Json, start: i64) {
    for shift in items_mut(field_mut(doc, "shifts")) {
        if field(shift, "truck") == &Json::str("T-ticket") {
            *field_mut(shift, "batch_starts_us") = Json::Arr(vec![exact(start)]);
        }
    }
    for ticket in items_mut(field_mut(doc, "tickets")) {
        for material in items_mut(field_mut(ticket, "materials")) {
            for forecast in items_mut(field_mut(material, "turn_forecasts")) {
                if field(forecast, "truck") == &Json::str("T-ticket") {
                    *field_mut(forecast, "batch_us") = exact(start);
                }
            }
        }
    }
    for evidence in items_mut(field_mut(doc, "load_evidence")) {
        if field(evidence, "truck") == &Json::str("T-ticket") {
            *field_mut(evidence, "batch_us") = exact(start);
            *field_mut(field_mut(field_mut(evidence, "audit"), "context"), "at_us") = exact(start + MINUTE);
        }
    }
    for assignment in items_mut(field_mut(doc, "driver_assignments")) {
        if field(assignment, "truck") == &Json::str("T-ticket") {
            *field_mut(assignment, "batch_us") = exact(start);
        }
    }
}

#[test]
fn two_nonoverlapping_trips_cannot_each_spend_the_same_remaining_driving_allowance() {
    let mut doc = two_pours();
    move_ticket_truck_start(&mut doc, 20 * MINUTE);
    let clock = clock_mut(&mut doc);
    *field_mut(field_mut(clock, "coverage"), "start_us") = exact(-47 * HOUR);
    *field_mut(clock, "segments") = Json::Arr(vec![
        duty("restart", -47 * HOUR, -13 * HOUR, "OffDuty"),
        duty("prior-pre-trip", -13 * HOUR, -12 * HOUR, "OnDuty"),
        duty("prior-drive-a", -12 * HOUR, -4 * HOUR, "Driving"),
        duty("prior-break", -4 * HOUR, -3 * HOUR - 30 * MINUTE, "OnDuty"),
        duty("prior-drive-b", -3 * HOUR - 30 * MINUTE, -45 * MINUTE, "Driving"),
        duty("staffed-availability", -45 * MINUTE, 50 * MINUTE, "OnDuty"),
    ]);
    let response = run("shared-remaining-clock", &doc, 0);
    all_serve(&response, "8");
    let summary = field(field(&response, "data"), "driver_qualification");
    let baseline = &items(field(summary, "baseline_drivers"))[0];
    assert_eq!(field(field(baseline, "at_decision"), "driving_left_us"), &exact(15 * MINUTE));
    assert_eq!(field(summary, "assignable"), &Json::str("4"));
    second_driver_for_wall(&mut doc);
    all_serve(&run("independent-remaining-clocks", &doc, 0), "16");
}

#[test]
fn missing_binding_or_a_single_tick_of_unavailable_time_withholds_the_candidate() {
    for name in ["missing-binding", "availability-gap"] {
        let mut doc = input();
        if name == "missing-binding" {
            items_mut(field_mut(&mut doc, "driver_assignments"))
                .retain(|row| field(row, "truck") != &Json::str("T-ok"));
        } else {
            let roster = &mut items_mut(field_mut(&mut doc, "driver_clocks"))[0];
            *field_mut(roster, "available") = Json::Arr(vec![
                Json::obj(vec![("start_us", exact(0)), ("end_us", exact(500_000_000))]),
                Json::obj(vec![("start_us", exact(500_000_001)), ("end_us", exact(3_000_000_000))]),
            ]);
        }
        let response = run(name, &doc, 0);
        all_serve(&response, "0");
        let summary = field(field(&response, "data"), "driver_qualification");
        let row = candidate(summary, "T-ok");
        assert_eq!(field(row, "assignable"), &Json::Bool(false));
        assert_eq!(field(row, "refusal"), &Json::str("FCONC-REF-105"));
        assert!(!items(field(row, "reasons")).is_empty());
    }
}

#[test]
fn unknown_selected_history_withholds_work_and_unused_unknown_drivers_remain_visible() {
    let mut doc = input();
    *field_mut(clock_mut(&mut doc), "rule") = Json::Null;
    let response = run("selected-unknown-rule", &doc, 0);
    all_serve(&response, "0");
    assert_eq!(
        field(driver(field(field(&response, "data"), "driver_schedule"), "driver-ana"), "admissible"),
        &Json::Bool(false)
    );

    let mut doc = input();
    let mut unused = items(field(&doc, "driver_clocks"))[0].clone();
    *field_mut(field_mut(&mut unused, "clock"), "driver") = Json::str("driver-unknown");
    *field_mut(field_mut(&mut unused, "clock"), "rule") = Json::Null;
    items_mut(field_mut(&mut doc, "driver_clocks")).push(unused);
    let response = run("unused-unknown-driver", &doc, 0);
    all_serve(&response, "8");
    for outcome in outcomes(&response) {
        assert_eq!(
            field(driver(field(outcome, "driver_schedule"), "driver-unknown"), "admissible"),
            &Json::Bool(false)
        );
        assert_eq!(field(driver(field(outcome, "driver_schedule"), "driver-ana"), "admissible"), &Json::Bool(true));
    }
}

#[test]
fn original_driver_evidence_is_validated_even_when_load_checks_later_remove_the_candidate() {
    for name in ["unknown-driver", "duplicate-assignment", "unmatched-assignment", "duplicate-driver"] {
        let mut doc = input();
        match name {
            "unknown-driver" => {
                *field_mut(&mut items_mut(field_mut(&mut doc, "driver_assignments"))[0], "driver") =
                    Json::str("unregistered");
            }
            "duplicate-assignment" => {
                let first = items(field(&doc, "driver_assignments"))[0].clone();
                items_mut(field_mut(&mut doc, "driver_assignments")).push(first);
            }
            "unmatched-assignment" => {
                *field_mut(&mut items_mut(field_mut(&mut doc, "driver_assignments"))[0], "batch_us") = exact(1);
            }
            "duplicate-driver" => {
                let first = items(field(&doc, "driver_clocks"))[0].clone();
                items_mut(field_mut(&mut doc, "driver_clocks")).push(first);
            }
            _ => unreachable!(),
        }
        refusal(&run(name, &doc, 3), 606);
    }
}

#[test]
fn future_rest_cannot_be_relabelled_as_replaceable_work_and_decision_clocks_must_match() {
    let mut doc = input();
    let segments = items_mut(field_mut(clock_mut(&mut doc), "segments"));
    *field_mut(&mut segments[1], "duty") = Json::obj(vec![("kind", Json::str("OffDuty"))]);
    refusal(&run("availability-over-rest", &doc, 3), 606);
    let mut doc = input();
    *field_mut(clock_mut(&mut doc), "as_of_us") = exact(1);
    refusal(&run("different-decision", &doc, 3), 606);
}

#[test]
fn custody_still_withholds_qualified_driver_and_load_after_failed_cleanup() {
    let mut doc = input();
    *field_mut(field_mut(&mut doc, "returned_inventory"), "events") = Json::Arr(vec![]);
    let response = run("uncleared-material", &doc, 0);
    all_serve(&response, "0");
    let data = field(&response, "data");
    assert_eq!(field(candidate(field(data, "driver_qualification"), "T-ok"), "assignable"), &Json::Bool(true));
    assert_eq!(
        field(candidate(field(data, "return_qualification"), "T-ok"), "custody_refusal"),
        &Json::str("FCONC-REF-866")
    );
}

#[test]
fn failing_fixed_future_driving_cannot_be_hidden_by_waitlisting_every_requested_pour() {
    let mut doc = input();
    *field_mut(clock_mut(&mut doc), "rule") = Json::Null;
    let segments = items_mut(field_mut(clock_mut(&mut doc), "segments"));
    *field_mut(&mut segments[1], "duty") = Json::obj(vec![("kind", Json::str("Driving"))]);
    let roster = &mut items_mut(field_mut(&mut doc, "driver_clocks"))[0];
    *field_mut(roster, "available") = Json::Arr(vec![]);
    refusal(&run("invalid-fixed-driving-with-all-wait", &doc, 3), 105);
}

#[test]
fn driver_input_shapes_numbers_and_containing_source_digest_remain_strict() {
    let mut doc = input();
    let Json::Obj(fields) = &mut items_mut(field_mut(&mut doc, "driver_assignments"))[0] else { unreachable!() };
    fields.push(("ignore_hours".into(), Json::Bool(true)));
    run("unknown-binding-field", &doc, 2);
    let mut doc = input();
    *field_mut(&mut items_mut(field_mut(&mut doc, "driver_assignments"))[0], "batch_us") = Json::Int(0);
    refusal(&run("numeric-batch", &doc, 3), 175);
    let duplicate = INPUT.replacen("\"driver_assignments\":", "\"driver_assignments\":[],\"driver_assignments\":", 1);
    refusal(&invoke("dispatch", "plan", &write("duplicate-json-key", &duplicate), 3), 175);
    let first = invoke("dispatch", "plan", &write("source-binding", INPUT), 0);
    let same = invoke("dispatch", "plan", &write("source-binding", INPUT), 0);
    assert_eq!(first, same);
    let padded = invoke("dispatch", "plan", &write("source-binding", &format!("{INPUT}\n")), 0);
    let left = field(field(&first, "data"), "driver_qualification");
    let right = field(field(&padded, "data"), "driver_qualification");
    assert_eq!(field(left, "supplied"), field(right, "supplied"));
    assert_ne!(field(left, "input_digest"), field(right, "input_digest"));
    assert_ne!(field(field(&first, "anchor"), "data_hash"), field(field(&padded, "anchor"), "data_hash"));
}

#[test]
fn rolling_schemas_cannot_drop_driver_history_or_assignments() {
    for schema in ["replan", "qualified_replan"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../fixtures/dispatch/{schema}.json"));
        for position in ["initial", "revision"] {
            let mut doc = Json::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
            if position == "initial" {
                *field_mut(&mut doc, "initial") = input();
            } else {
                *field_mut(&mut items_mut(field_mut(&mut doc, "revisions"))[0], "scenario") = input();
            }
            invoke("dispatch", "replan", &write(&format!("{schema}-{position}"), &doc.encode()), 2);
        }
    }
}
