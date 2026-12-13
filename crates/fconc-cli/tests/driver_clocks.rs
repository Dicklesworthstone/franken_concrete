//! Full-command exact-clock boundaries, history completeness and declared-exception diagnostics.
use fconc_core::gaterec::json::Json;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

fn field<'a>(value: &'a Json, name: &str) -> &'a Json {
    value.get(name).unwrap_or_else(|| panic!("missing {name} in {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object") };
    &mut fields.iter_mut().find(|(key, _)| key == name).expect("known field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("expected array") };
    values
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(values) = value else { panic!("expected array") };
    values
}

fn write(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("driver-clocks-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn invoke(path: &Path, exit: i32) -> Json {
    let result =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["driver", "clocks", "--input"]).arg(path).output().unwrap();
    assert!(result.stderr.is_empty(), "{}", String::from_utf8_lossy(&result.stderr));
    let raw = String::from_utf8(result.stdout).unwrap();
    assert_eq!(result.status.code(), Some(exit), "{raw}");
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    let result = Json::parse(&raw).unwrap();
    assert_eq!(field(&result, "exit"), &Json::Int(i128::from(exit)));
    assert_eq!(field(field(&result, "world"), "kind"), &Json::str("Sim"));
    assert_eq!(field(field(&result, "epistemic"), "decision_grade"), &Json::Bool(false));
    result
}

fn run(name: &str, value: &Json, exit: i32) -> Json {
    invoke(&write(name, &value.encode()), exit)
}

fn refusal(value: &Json, code: u16) {
    assert!(field(value, "refusal").encode().contains(&format!("FCONC-REF-{code}")), "{}", value.encode());
}

const ORDINARY: &str = include_str!("../../../fixtures/hos/driver_clocks_ordinary.json");
const SHORT_HAUL: &str = include_str!("../../../fixtures/hos/driver_clocks_short_haul.json");
const HOUR: i64 = 3_600_000_000;
const MINUTE: i64 = 60_000_000;

fn exact(value: i64) -> Json {
    Json::Str(value.to_string())
}

fn segment_mut(value: &mut Json, index: usize) -> &mut Json {
    &mut items_mut(field_mut(value, "segments"))[index]
}

fn admissible(response: &Json, expected: bool) -> &Json {
    let data = field(response, "data");
    assert_eq!(field(data, "evaluation"), &Json::str("CompletedAudit"));
    assert_eq!(field(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(field(data, "admissible"), &Json::Bool(expected));
    assert_eq!(field(data, "admission_refusal"), &if expected { Json::Null } else { Json::str("FCONC-REF-105") });
    data
}

fn has_finding(data: &Json, kind: &str, historical: bool) -> bool {
    items(field(data, "findings"))
        .iter()
        .any(|row| field(row, "kind") == &Json::str(kind) && field(row, "historical") == &Json::Bool(historical))
}

fn exception<'a>(data: &'a Json, kind: &str) -> &'a Json {
    items(field(data, "exceptions"))
        .iter()
        .find(|row| field(row, "kind") == &Json::str(kind))
        .unwrap_or_else(|| panic!("missing exception {kind} in {}", data.encode()))
}

#[test]
fn ordinary_clocks_separate_observed_history_from_planned_driving() {
    let input = Json::parse(ORDINARY).unwrap();
    let response = run("ordinary", &input, 0);
    let data = admissible(&response, true);
    assert_eq!(field(data, "supplied"), &input);
    assert_eq!(field(data, "driver"), &Json::str("driver-ana"));
    assert_eq!(field(data, "input_digest_scope"), &Json::str("ExactContainingInputBytes"));
    let decision = field(data, "at_decision");
    for (key, hours) in [
        ("at_us", 2),
        ("driving_us", 1),
        ("driving_left_us", 10),
        ("window_left_us", 12),
        ("cycle_on_duty_us", 2),
        ("cycle_left_us", 58),
    ] {
        assert_eq!(field(decision, key), &exact(hours * HOUR), "{key}");
    }
    let end = field(data, "at_end");
    for (key, hours) in [
        ("at_us", 11),
        ("driving_us", 9),
        ("driving_since_break_us", 1),
        ("driving_left_us", 2),
        ("window_left_us", 3),
        ("cycle_on_duty_us", 11),
        ("cycle_left_us", 49),
    ] {
        assert_eq!(field(end, key), &exact(hours * HOUR), "{key}");
    }
    // Other work prevents the special waiting claim, while the ordinary non-driving interruption counts.
    assert_eq!(field(exception(data, "ReadyMixWaiting30"), "eligible"), &Json::Bool(false));
    assert!(items(field(data, "findings")).is_empty());
    let mut later = input;
    *field_mut(segment_mut(&mut later, 6), "end_us") = exact(12 * HOUR);
    *field_mut(field_mut(&mut later, "coverage"), "end_us") = exact(12 * HOUR);
    let changed = run("longer-future", &later, 0);
    let changed = admissible(&changed, true);
    assert_eq!(field(changed, "at_decision"), decision);
    assert_eq!(field(field(changed, "at_end"), "driving_us"), &exact(10 * HOUR));
}

#[test]
fn complete_short_haul_tour_waives_only_the_driving_interruption() {
    let input = Json::parse(SHORT_HAUL).unwrap();
    let response = run("short-haul", &input, 0);
    let data = admissible(&response, true);
    assert_eq!(field(exception(data, "ShortHaul150"), "eligible"), &Json::Bool(true));
    assert_eq!(field(exception(data, "ReadyMixWaiting30"), "eligible"), &Json::Bool(false));
    assert_eq!(field(field(data, "at_end"), "driving_us"), &exact(11 * HOUR));
    assert_eq!(field(field(data, "at_end"), "driving_left_us"), &exact(0));
    let mut ordinary = input;
    *field_mut(&mut ordinary, "short_haul") = Json::Arr(vec![]);
    let response = run("without-short-haul", &ordinary, 0);
    assert!(has_finding(admissible(&response, false), "BreakRequired", false));
}

#[test]
fn exact_radius_boundary_and_ordinary_break_fallback_remain_independent() {
    let mut input = Json::parse(SHORT_HAUL).unwrap();
    *field_mut(segment_mut(&mut input, 2), "max_air_miles") = Json::str("150");
    admissible(&run("radius-equality", &input, 0), true);
    *field_mut(segment_mut(&mut input, 2), "max_air_miles") = Json::str("150.0000001");
    let response = run("radius-one-fraction-over", &input, 0);
    let data = admissible(&response, false);
    assert_eq!(field(exception(data, "ShortHaul150"), "eligible"), &Json::Bool(false));
    assert!(has_finding(data, "BreakRequired", false));
    *field_mut(segment_mut(&mut input, 3), "end_us") = exact(9 * HOUR + 30 * MINUTE);
    *field_mut(segment_mut(&mut input, 4), "start_us") = exact(9 * HOUR + 30 * MINUTE);
    *field_mut(segment_mut(&mut input, 4), "end_us") = exact(12 * HOUR + 30 * MINUTE);
    *field_mut(segment_mut(&mut input, 5), "start_us") = exact(12 * HOUR + 30 * MINUTE);
    let response = run("ordinary-fallback", &input, 0);
    let data = admissible(&response, true);
    assert_eq!(field(exception(data, "ShortHaul150"), "eligible"), &Json::Bool(false));
    assert_eq!(field(exception(data, "ReadyMixWaiting30"), "eligible"), &Json::Bool(true));
    assert!(!has_finding(data, "BreakRequired", false));
}

#[test]
fn incomplete_exception_support_never_grants_the_waiver() {
    for key in ["returned_at_us", "released_at_us", "return_location", "records_evidence"] {
        let mut input = Json::parse(SHORT_HAUL).unwrap();
        *field_mut(&mut items_mut(field_mut(&mut input, "short_haul"))[0], key) = Json::Null;
        let response = run(&format!("missing-tour-{key}"), &input, 0);
        let data = admissible(&response, false);
        let result = exception(data, "ShortHaul150");
        assert_eq!(field(result, "eligible"), &Json::Bool(false));
        assert!(!items(field(result, "reasons")).is_empty());
        assert!(has_finding(data, "BreakRequired", false));
    }
}

#[test]
fn null_declarations_and_explicit_unknown_history_are_visible_admission_failures() {
    for key in ["rule", "cycle", "carrier_day_origin_us", "records_evidence"] {
        let mut input = Json::parse(ORDINARY).unwrap();
        *field_mut(&mut input, key) = Json::Null;
        let response = run(&format!("unknown-{key}"), &input, 0);
        let data = admissible(&response, false);
        assert!(!items(field(data, "findings")).is_empty());
        assert_eq!(field(field(data, "supplied"), key), &Json::Null);
    }
    let mut input = Json::parse(ORDINARY).unwrap();
    *field_mut(segment_mut(&mut input, 0), "duty") = Json::obj(vec![("kind", Json::str("Unknown"))]);
    let response = run("unknown-covered-history", &input, 0);
    assert!(has_finding(admissible(&response, false), "DailyRestUnknown", false));
}

#[test]
fn complete_chronology_rejects_gaps_overlaps_reordering_and_reused_segment_ids() {
    for (name, start) in [("gap", 1), ("overlap", -1)] {
        let mut input = Json::parse(ORDINARY).unwrap();
        *field_mut(segment_mut(&mut input, 1), "start_us") = exact(start);
        refusal(&run(name, &input, 3), 606);
    }
    let mut input = Json::parse(ORDINARY).unwrap();
    items_mut(field_mut(&mut input, "segments")).swap(1, 2);
    refusal(&run("reordered", &input, 3), 606);
    let mut input = Json::parse(ORDINARY).unwrap();
    *field_mut(segment_mut(&mut input, 1), "id") = Json::str("restart");
    refusal(&run("duplicate-segment-id", &input, 3), 606);
}

#[test]
fn eleven_hour_driving_equality_passes_and_one_microsecond_over_fails() {
    let mut input = Json::parse(ORDINARY).unwrap();
    *field_mut(segment_mut(&mut input, 6), "end_us") = exact(13 * HOUR);
    *field_mut(field_mut(&mut input, "coverage"), "end_us") = exact(13 * HOUR);
    admissible(&run("eleven-hours", &input, 0), true);
    *field_mut(segment_mut(&mut input, 6), "end_us") = exact(13 * HOUR + 1);
    *field_mut(field_mut(&mut input, "coverage"), "end_us") = exact(13 * HOUR + 1);
    let response = run("eleven-hours-one-tick-over", &input, 0);
    assert!(has_finding(admissible(&response, false), "DrivingLimit", false));
}

#[test]
fn fourteen_hour_elapsed_window_is_independent_of_remaining_driving() {
    let mut input = Json::parse(ORDINARY).unwrap();
    *field_mut(segment_mut(&mut input, 5), "end_us") = exact(13 * HOUR);
    *field_mut(segment_mut(&mut input, 6), "start_us") = exact(13 * HOUR);
    *field_mut(segment_mut(&mut input, 6), "end_us") = exact(14 * HOUR);
    *field_mut(field_mut(&mut input, "coverage"), "end_us") = exact(14 * HOUR);
    admissible(&run("fourteen-hour-window", &input, 0), true);
    *field_mut(segment_mut(&mut input, 6), "end_us") = exact(14 * HOUR + 1);
    *field_mut(field_mut(&mut input, "coverage"), "end_us") = exact(14 * HOUR + 1);
    let response = run("fourteen-hour-window-one-tick-over", &input, 0);
    let data = admissible(&response, false);
    assert!(has_finding(data, "WindowLimit", false));
    assert!(!has_finding(data, "DrivingLimit", false));
}

#[test]
fn rule_pin_edition_and_support_must_cover_the_supported_planned_suffix() {
    let mut input = Json::parse(ORDINARY).unwrap();
    *field_mut(field_mut(&mut input, "rule"), "valid_until_us") = exact(11 * HOUR);
    admissible(&run("rule-through-horizon", &input, 0), true);
    *field_mut(field_mut(&mut input, "rule"), "valid_until_us") = exact(11 * HOUR - 1);
    let response = run("rule-expires-one-tick-early", &input, 0);
    assert!(has_finding(admissible(&response, false), "RuleOutsideSupport", false));
    let mut input = Json::parse(ORDINARY).unwrap();
    *field_mut(field_mut(&mut input, "rule"), "edition") = Json::str("2019");
    let response = run("unsupported-rule-edition", &input, 0);
    assert!(has_finding(admissible(&response, false), "RuleUnknown", false));
}

#[test]
fn exact_strings_closed_shapes_and_duplicate_keys_are_enforced_at_the_boundary() {
    for (name, value) in [("numeric-time", Json::Int(0)), ("leading-zero", Json::str("00"))] {
        let mut input = Json::parse(ORDINARY).unwrap();
        *field_mut(&mut input, "as_of_us") = value;
        refusal(&run(name, &input, 3), 175);
    }
    let mut input = Json::parse(ORDINARY).unwrap();
    *field_mut(&mut input, "as_of_us") = Json::str("9223372036854775808");
    refusal(&run("time-overflow", &input, 3), 169);
    let mut input = Json::parse(ORDINARY).unwrap();
    let Json::Obj(fields) = &mut input else { unreachable!() };
    fields.push(("assume_zero_history".into(), Json::Bool(true)));
    run("unknown-field", &input, 2);
    let mut input = Json::parse(ORDINARY).unwrap();
    *field_mut(segment_mut(&mut input, 0), "duty") = Json::obj(vec![("kind", Json::str("PersonalConveyance"))]);
    run("unsupported-duty", &input, 2);
    let raw = ORDINARY.replacen("\"schema\":", "\"schema\":\"fconc.driver.clocks.v1\",\"schema\":", 1);
    refusal(&invoke(&write("duplicate-json-key", &raw), 3), 175);
}

#[test]
fn reports_are_deterministic_and_bind_exact_source_bytes() {
    let first = invoke(&write("source-binding", ORDINARY), 0);
    let same = invoke(&write("source-binding", ORDINARY), 0);
    assert_eq!(first, same);
    let changed = invoke(&write("source-binding", &format!("{ORDINARY}\n")), 0);
    assert_ne!(field(field(&first, "data"), "input_digest"), field(field(&changed, "data"), "input_digest"));
    assert_ne!(field(field(&first, "anchor"), "data_hash"), field(field(&changed, "anchor"), "data_hash"));
    assert_eq!(field(field(&first, "data"), "supplied"), field(field(&changed, "data"), "supplied"));
}
