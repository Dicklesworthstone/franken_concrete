//! Whole-command water-protocol replays, physical noninterference and immutable event receipts.
use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational as R;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

const INPUT: &str = include_str!("../../../fixtures/adjustment/incremental.json");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/adjustment").join(name)
}

fn temp(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("adjustment-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn save(name: &str, value: &Json) -> PathBuf {
    temp(name, &value.encode())
}

fn run(path: &Path, expected: i32) -> Json {
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["load", "adjust", "--input"]).arg(path).output().unwrap();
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

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key} in {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object for {key}") };
    &mut fields.iter_mut().find(|(name, _)| name.as_str() == key).expect("known field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("expected array: {}", value.encode()) };
    items
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("expected array") };
    items
}

fn base() -> Json {
    let mut value = Json::parse(INPUT).unwrap();
    *field_mut(&mut value, "events") = Json::Arr(vec![]);
    value
}

fn push(value: &mut Json, event: Json) {
    items_mut(field_mut(value, "events")).push(event);
}

fn exact(numerator: i128, denominator: i128) -> Json {
    let value = R::new(numerator, denominator).unwrap();
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}

fn assert_quantity(value: &Json, key: &str, numerator: i128, denominator: i128) {
    assert_eq!(field(value, key), &exact(numerator, denominator), "{key}");
}

fn assert_refusal(value: &Json, code: u16) {
    assert!(field(value, "refusal").encode().contains(&format!("FCONC-REF-{code}")), "{}", value.encode());
}

fn assert_event_refusal(event: &Json) {
    assert_eq!(field(event, "result"), &Json::str("Refused"));
    assert_eq!(field(event, "refusal"), &Json::str("FCONC-REF-107"));
    let Json::Str(reason) = field(event, "reason") else { panic!("refusal reason") };
    assert!(!reason.is_empty());
}

fn event<'a>(data: &'a Json, id: &str) -> &'a Json {
    items(field(data, "events"))
        .iter()
        .find(|row| field(row, "id") == &Json::str(id))
        .unwrap_or_else(|| panic!("missing event {id}"))
}

fn last_event<'a>(data: &'a Json, id: &str) -> &'a Json {
    items(field(data, "events"))
        .iter()
        .rev()
        .find(|row| field(row, "id") == &Json::str(id))
        .unwrap_or_else(|| panic!("missing event {id}"))
}

fn admit(id: &str, kg: Json, elapsed: &str) -> Json {
    Json::obj(vec![
        ("kind", Json::str("admit")),
        ("id", Json::str(id)),
        ("authority", Json::str("buyer")),
        ("kg", kg),
        ("location", Json::str("Site")),
        ("automated", Json::Bool(false)),
        ("elapsed_s", Json::str(elapsed)),
    ])
}

fn actual(id: &str, kg: Json, authority: Option<&str>) -> Json {
    Json::obj(vec![
        ("kind", Json::str("actual_add")),
        ("id", Json::str(id)),
        ("authority", authority.map_or(Json::Null, Json::str)),
        ("kg", kg),
    ])
}

fn mixing(id: &str, increment: &str, revolutions: &str) -> Json {
    Json::obj(vec![
        ("kind", Json::str("mixing")),
        ("id", Json::str(id)),
        ("increment", Json::str(increment)),
        ("revolutions", Json::str(revolutions)),
    ])
}

fn sample(id: &str, increment: &str) -> Json {
    Json::obj(vec![("kind", Json::str("sample")), ("id", Json::str(id)), ("increment", Json::str(increment))])
}

fn discharge(kind: &str, id: &str, kg: Json) -> Json {
    Json::obj(vec![("kind", Json::str(kind)), ("id", Json::str(id)), ("kg", kg)])
}

#[test]
fn two_lawful_increments_reconcile_and_repeated_discharges_do_not_remove_mass_twice() {
    let report = run(&fixture("incremental.json"), 0);
    assert_eq!(field(&report, "status"), &Json::str("ok"));
    assert_eq!(field(&report, "refusal"), &Json::Null);
    let data = field(&report, "data");
    assert_eq!(field(data, "evaluation"), &Json::str("CompletedAudit"));
    assert_eq!(field(data, "permission_to_actuate"), &Json::Bool(false));
    assert_eq!(field(data, "scope"), &Json::str("Sim"));
    let Json::Obj(flags) = field(field(&report, "epistemic"), "no_claim") else { panic!("claim limits") };
    assert_eq!(flags.len(), 8);
    assert!(flags.iter().all(|(_, value)| value == &Json::Bool(false)));
    assert_eq!(field(data, "unique_events"), &Json::str("10"));
    assert_eq!(field(data, "duplicate_events"), &Json::str("2"));
    assert_eq!(field(data, "refused_measured_events"), &Json::str("0"));

    let first = event(data, "water-1");
    assert_eq!(field(first, "admitted"), &Json::Bool(true));
    assert_quantity(field(first, "measured"), "mass_kg", 1005, 1);
    assert_quantity(field(first, "measured"), "dosage_water_kg", 45, 1);
    assert_eq!(field(field(first, "measured"), "mixing_revolutions_due"), &Json::str("30"));
    assert_eq!(field(field(first, "measured"), "sample_due"), &Json::Bool(true));
    assert_quantity(field(first, "physical"), "mass_kg", 1000, 1);

    let measured = field(data, "measured");
    let physical = field(data, "physical");
    for state in [measured, physical] {
        assert_quantity(state, "mass_kg", 909, 1);
        assert_quantity(state, "cementitious_kg", 90, 1);
        assert_quantity(state, "dosage_water_kg", 45, 1);
        assert_quantity(state, "wcm", 1, 2);
    }
    assert_quantity(measured, "cumulative_admitted_kg", 10, 1);
    assert_quantity(measured, "total_allowance_remaining_kg", 2, 1);
    assert_quantity(measured, "wcm_margin_kg", 0, 1);
    assert_eq!(field(measured, "mixing_revolutions_due"), &Json::str("0"));
    assert_eq!(field(measured, "sample_due"), &Json::Bool(false));
    assert_eq!(field(measured, "admitted_count"), &Json::str("2"));
    assert_eq!(field(measured, "sample_count"), &Json::str("2"));
    assert_quantity(physical, "mobile_kg", 45, 1);
    assert_eq!(field(physical, "addition_count"), &Json::str("2"));
    assert_eq!(items(field(data, "sample_receipts")).len(), 2);
    for id in ["measured-delivery", "actual-delivery"] {
        let retry = last_event(data, id);
        assert_eq!(field(retry, "duplicate"), &Json::Bool(true));
        assert_eq!(field(retry, "measured"), measured);
        assert_eq!(field(retry, "physical"), physical);
    }
}

#[test]
fn single_and_forbidden_protocols_keep_refused_additions_in_independent_physical_truth() {
    let report = run(&fixture("single_before_discharge.json"), 0);
    let data = field(&report, "data");
    assert_eq!(field(event(data, "water-first"), "admitted"), &Json::Bool(true));
    assert_event_refusal(event(data, "water-second"));
    assert_eq!(field(event(data, "water-second"), "admitted"), &Json::Bool(false));
    assert_quantity(field(data, "measured"), "mass_kg", 1005, 1);
    assert_quantity(field(data, "measured"), "wcm", 9, 20);
    assert_quantity(field(data, "physical"), "mass_kg", 1006, 1);
    assert_quantity(field(data, "physical"), "wcm", 23, 50);
    assert_eq!(field(data, "refused_measured_events"), &Json::str("1"));

    let mut after_discharge = base();
    *field_mut(field_mut(&mut after_discharge, "protocol"), "mode") =
        Json::obj(vec![("kind", Json::str("SingleBeforeDischarge"))]);
    push(&mut after_discharge, discharge("measured_discharge", "preliminary", Json::str("0.1")));
    push(&mut after_discharge, admit("too-late", Json::str("1"), "10"));
    let report = run(&save("single-after-small-discharge", &after_discharge), 0);
    assert_event_refusal(event(field(&report, "data"), "too-late"));

    let report = run(&fixture("forbidden.json"), 0);
    let data = field(&report, "data");
    assert_event_refusal(event(data, "forbidden-water"));
    let measured = field(data, "measured");
    assert_quantity(measured, "mass_kg", 900, 1);
    assert_quantity(measured, "cementitious_kg", 90, 1);
    assert_quantity(measured, "dosage_water_kg", 36, 1);
    assert_quantity(measured, "wcm", 2, 5);
    assert_quantity(measured, "cumulative_admitted_kg", 0, 1);
    let physical = field(data, "physical");
    assert_quantity(physical, "mass_kg", 724, 1);
    assert_quantity(physical, "cementitious_kg", 72, 1);
    assert_quantity(physical, "dosage_water_kg", 164, 5);
    assert_quantity(physical, "mobile_kg", 164, 5);
    assert_quantity(physical, "wcm", 41, 90);
    assert_eq!(field(physical, "addition_count"), &Json::str("1"));
    assert_eq!(field(data, "duplicate_events"), &Json::str("2"));
    assert_eq!(field(data, "refused_measured_events"), &Json::str("1"));
    let addition = &items(field(data, "actual_additions"))[0];
    assert_eq!(field(addition, "authority"), &Json::Null);
    assert_quantity(addition, "kg", 5, 1);
    assert_eq!(field(last_event(data, "unrecorded-hose"), "duplicate"), &Json::Bool(true));
}

#[test]
fn partial_discharge_scales_the_allowance_to_remaining_binder_and_preserves_the_window_boundary() {
    let report = run(&fixture("partial_discharge.json"), 0);
    let data = field(&report, "data");
    let preliminary = field(event(data, "preliminary-measured"), "measured");
    assert_quantity(preliminary, "cementitious_kg", 90, 1);
    assert_quantity(preliminary, "dosage_water_kg", 36, 1);
    assert_quantity(preliminary, "wcm_margin_kg", 9, 1);
    assert_eq!(field(event(data, "water-first"), "admitted"), &Json::Bool(true));
    assert_event_refusal(event(data, "water-excess"));
    assert_eq!(field(event(data, "water-excess"), "measured"), field(event(data, "sample-first"), "measured"));
    assert_eq!(field(event(data, "water-fits"), "admitted"), &Json::Bool(true));
    let measured = field(data, "measured");
    assert_quantity(measured, "mass_kg", 909, 1);
    assert_quantity(measured, "cementitious_kg", 90, 1);
    assert_quantity(measured, "dosage_water_kg", 45, 1);
    assert_quantity(measured, "wcm", 1, 2);
    assert_quantity(measured, "cumulative_admitted_kg", 9, 1);
    assert_quantity(measured, "total_allowance_remaining_kg", 3, 1);
    assert_quantity(field(data, "physical"), "mass_kg", 914, 1);
    assert_quantity(field(data, "physical"), "wcm", 5, 9);

    let mut late = base();
    push(&mut late, discharge("measured_discharge", "past-window", Json::str("101")));
    push(&mut late, admit("late-water", Json::str("1"), "10"));
    let report = run(&save("past-discharge-window", &late), 0);
    let data = field(&report, "data");
    assert_event_refusal(event(data, "late-water"));
    assert_eq!(field(event(data, "late-water"), "measured"), field(event(data, "past-window"), "measured"));
}

#[test]
fn twenty_sequences_of_small_increments_stop_at_the_first_cumulative_excess() {
    for n in 1_i128..=20 {
        let mut scenario = base();
        *field_mut(field_mut(&mut scenario, "protocol"), "max_total_kg") = Json::str("2");
        for index in 0..2 * n {
            let id = format!("increment-{index}");
            let amount = exact(1, n);
            push(&mut scenario, admit(&id, amount.clone(), "10"));
            push(&mut scenario, actual(&format!("hose-{index}"), amount, Some("buyer")));
            push(&mut scenario, mixing(&format!("mixing-{index}"), &id, "30"));
        }
        push(&mut scenario, admit("crossing", exact(1, n), "10"));
        push(&mut scenario, actual("crossing-hose", exact(1, n), None));
        let report = run(&save(&format!("cumulative-excess-{n}"), &scenario), 0);
        let data = field(&report, "data");
        let rows = items(field(data, "events"));
        let requests: Vec<_> = rows.iter().filter(|row| field(row, "kind") == &Json::str("admit")).collect();
        assert_eq!(requests.len() as i128, 2 * n + 1);
        assert!(requests[..requests.len() - 1].iter().all(|row| field(row, "admitted") == &Json::Bool(true)));
        assert_event_refusal(requests[requests.len() - 1]);
        let crossing = event(data, "crossing");
        assert_eq!(field(crossing, "admitted"), &Json::Bool(false));
        assert_eq!(field(crossing, "measured"), field(&rows[rows.len() - 3], "measured"));
        assert_eq!(field(data, "refused_measured_events"), &Json::str("1"));
        let measured = field(data, "measured");
        assert_quantity(measured, "mass_kg", 1002, 1);
        assert_quantity(measured, "dosage_water_kg", 42, 1);
        assert_quantity(measured, "cumulative_admitted_kg", 2, 1);
        assert_quantity(measured, "total_allowance_remaining_kg", 0, 1);
        assert_quantity(measured, "wcm_margin_kg", 8, 1);
        assert_eq!(field(measured, "admitted_count"), &Json::Str((2 * n).to_string()));
        let physical = field(data, "physical");
        assert_quantity(physical, "mass_kg", 1002 * n + 1, n);
        assert_quantity(physical, "dosage_water_kg", 42 * n + 1, n);
        assert_eq!(field(physical, "addition_count"), &Json::Str((2 * n + 1).to_string()));
    }
}

#[test]
fn changing_only_physical_sources_and_actual_events_cannot_change_measured_admission() {
    let original = Json::parse(INPUT).unwrap();
    let first = run(&save("noninterference-first", &original), 0);
    let mut changed = original.clone();
    *field_mut(field_mut(&mut changed, "physical"), "metered_kg") = Json::str("70");
    for row in items_mut(field_mut(&mut changed, "events")) {
        if row.get("kind") == Some(&Json::str("actual_add")) {
            *field_mut(row, "kg") = Json::str("7");
            *field_mut(row, "authority") = Json::Null;
        }
    }
    let second = run(&save("noninterference-second", &changed), 0);
    let a = field(&first, "data");
    let b = field(&second, "data");
    assert_eq!(field(field(a, "initial"), "measured"), field(field(b, "initial"), "measured"));
    assert_eq!(field(a, "measured"), field(b, "measured"));
    assert_ne!(field(field(a, "initial"), "physical"), field(field(b, "initial"), "physical"));
    assert_ne!(field(a, "physical"), field(b, "physical"));
    let a_events = items(field(a, "events"));
    let b_events = items(field(b, "events"));
    assert_eq!(a_events.len(), b_events.len());
    for (a, b) in a_events.iter().zip(b_events) {
        for key in ["id", "kind", "duplicate", "result", "admitted", "refusal", "reason", "measured"] {
            assert_eq!(field(a, key), field(b, key), "physical information affected {key}");
        }
    }
    assert_eq!(field(a, "permission_to_actuate"), &Json::Bool(false));
    assert_eq!(field(b, "permission_to_actuate"), &Json::Bool(false));
}

#[test]
fn receipt_retries_cannot_reopen_refusals_clear_later_samples_or_redose_a_finished_load() {
    let mut scenario = base();
    let first = admit("water-1", Json::str("5"), "10");
    let blocked = admit("water-blocked", Json::str("5"), "20");
    let quarter = mixing("mixing-25", "water-1", "25");
    let first_sample = sample("sample-1", "water-1");
    let delivered = discharge("measured_discharge", "delivered", Json::str("1010"));
    let actual_delivered = discharge("actual_discharge", "actual-delivered", Json::str("1010"));
    for row in [
        first.clone(),
        actual("actual-water-1", Json::str("5"), Some("buyer")),
        blocked.clone(),
        quarter.clone(),
        quarter,
        mixing("same-counter-new-receipt", "water-1", "25"),
        mixing("lower-counter-reading", "water-1", "5"),
        mixing("mixing-30", "water-1", "30"),
        first_sample.clone(),
        blocked,
        admit("water-2", Json::str("5"), "30"),
        actual("actual-water-2", Json::str("5"), Some("buyer")),
        first,
        mixing("stale-mixing", "water-1", "30"),
        mixing("mixing-2", "water-2", "30"),
        first_sample,
        sample("stale-sample", "water-1"),
        discharge("measured_discharge", "premature-final", Json::str("1010")),
        sample("sample-2", "water-2"),
        delivered.clone(),
        delivered,
        actual_delivered.clone(),
        actual_delivered,
    ] {
        push(&mut scenario, row);
    }
    let report = run(&save("receipt-lifecycle", &scenario), 0);
    let data = field(&report, "data");
    for id in ["mixing-25", "same-counter-new-receipt", "lower-counter-reading"] {
        assert_eq!(field(field(last_event(data, id), "measured"), "mixing_revolutions_due"), &Json::str("5"));
    }
    let refused = event(data, "water-blocked");
    let retried = last_event(data, "water-blocked");
    assert_event_refusal(refused);
    assert_event_refusal(retried);
    assert_eq!(field(retried, "duplicate"), &Json::Bool(true));
    assert_eq!(field(retried, "reason"), field(refused, "reason"));
    assert_eq!(field(field(retried, "measured"), "mixing_revolutions_due"), &Json::str("0"));
    assert_eq!(field(event(data, "water-2"), "admitted"), &Json::Bool(true));
    assert_quantity(field(last_event(data, "water-1"), "measured"), "cumulative_admitted_kg", 10, 1);
    assert_event_refusal(event(data, "stale-mixing"));
    assert_eq!(field(field(event(data, "stale-mixing"), "measured"), "mixing_revolutions_due"), &Json::str("30"));
    let old_sample = last_event(data, "sample-1");
    assert_eq!(field(old_sample, "duplicate"), &Json::Bool(true));
    assert_eq!(field(old_sample, "result"), &Json::str("Recorded"));
    assert_eq!(field(field(old_sample, "measured"), "sample_due"), &Json::Bool(true));
    assert_event_refusal(event(data, "stale-sample"));
    assert_event_refusal(event(data, "premature-final"));
    assert_quantity(field(event(data, "premature-final"), "measured"), "mass_kg", 1010, 1);
    for key in ["measured", "physical"] {
        let state = field(data, key);
        assert_quantity(state, "mass_kg", 0, 1);
        assert_quantity(state, "cementitious_kg", 0, 1);
        assert_quantity(state, "dosage_water_kg", 0, 1);
        assert_eq!(field(state, "wcm"), &Json::Null);
    }
    assert_quantity(field(data, "measured"), "cumulative_admitted_kg", 10, 1);
    assert_eq!(field(field(data, "measured"), "sample_count"), &Json::str("2"));
    assert_eq!(field(data, "duplicate_events"), &Json::str("6"));
    for id in ["delivered", "actual-delivered"] {
        assert_eq!(field(last_event(data, id), "duplicate"), &Json::Bool(true));
    }
}

#[test]
fn conflicting_event_ids_and_impossible_actual_events_refuse_while_semantic_retries_are_idempotent() {
    for (name, rows) in [
        (
            "conflicting-measured-discharge",
            vec![
                discharge("measured_discharge", "same", Json::str("100")),
                discharge("measured_discharge", "same", Json::str("101")),
            ],
        ),
        (
            "conflicting-actual-discharge",
            vec![
                discharge("actual_discharge", "same", Json::str("100")),
                discharge("actual_discharge", "same", Json::str("101")),
            ],
        ),
        ("cross-kind-reuse", vec![admit("same", Json::str("1"), "10"), actual("same", Json::str("1"), None)]),
        ("zero-actual-addition", vec![actual("zero", Json::str("0"), None)]),
        ("oversized-actual-discharge", vec![discharge("actual_discharge", "too-much", Json::str("1001"))]),
        (
            "actual-addition-after-empty",
            vec![
                discharge("actual_discharge", "empty", Json::str("1000")),
                actual("after-empty", Json::str("1"), None),
            ],
        ),
    ] {
        let mut scenario = base();
        *field_mut(&mut scenario, "events") = Json::Arr(rows);
        assert_refusal(&run(&save(name, &scenario), 3), 107);
    }
    let mut scenario = base();
    let first = discharge("measured_discharge", "same-receipt", Json::str("100"));
    let mut retry = discharge("measured_discharge", "same-receipt", exact(100, 1));
    let Json::Obj(fields) = &mut retry else { panic!("event") };
    fields.reverse();
    push(&mut scenario, first);
    push(&mut scenario, retry);
    let report = run(&save("semantic-retry", &scenario), 0);
    let data = field(&report, "data");
    assert_quantity(field(data, "measured"), "mass_kg", 900, 1);
    assert_quantity(field(data, "measured"), "cementitious_kg", 90, 1);
    assert_eq!(field(data, "duplicate_events"), &Json::str("1"));
    assert_eq!(field(last_event(data, "same-receipt"), "duplicate"), &Json::Bool(true));
}

#[test]
fn order_authority_location_channel_time_and_increment_limits_are_independent_admission_checks() {
    for (name, key, value) in [
        ("wrong-authority", "authority", Json::str("unlisted")),
        ("wrong-location", "location", Json::str("Plant")),
        ("wrong-channel", "automated", Json::Bool(true)),
        ("too-early", "elapsed_s", Json::str("4")),
        ("too-late", "elapsed_s", Json::str("101")),
        ("large-increment", "kg", Json::str("7")),
    ] {
        let mut scenario = base();
        let mut request = admit("request", Json::str("1"), "10");
        *field_mut(&mut request, key) = value;
        push(&mut scenario, request);
        let report = run(&save(name, &scenario), 0);
        let data = field(&report, "data");
        assert_event_refusal(event(data, "request"));
        assert_eq!(field(data, "measured"), field(field(data, "initial"), "measured"));
        assert_eq!(field(data, "physical"), field(field(data, "initial"), "physical"));
    }
    let mut scenario = base();
    for row in [
        admit("earliest", Json::str("6"), "5"),
        mixing("mix-earliest", "earliest", "30"),
        admit("latest", Json::str("4"), "100"),
        mixing("mix-latest", "latest", "30"),
        admit("backward", Json::str("1"), "99"),
    ] {
        push(&mut scenario, row);
    }
    let report = run(&save("inclusive-time-and-amount-boundaries", &scenario), 0);
    let data = field(&report, "data");
    assert_eq!(field(event(data, "earliest"), "admitted"), &Json::Bool(true));
    assert_eq!(field(event(data, "latest"), "admitted"), &Json::Bool(true));
    assert_event_refusal(event(data, "backward"));
    assert_quantity(field(data, "measured"), "cumulative_admitted_kg", 10, 1);
    assert_quantity(field(data, "measured"), "wcm", 1, 2);
}

#[test]
fn strict_input_requires_exact_quantities_explicit_water_sources_and_content_bound_provenance() {
    let canonical = base().encode();
    for (name, replacement) in [
        ("integer-water", r#""dosage_water_kg":40"#),
        ("float-water", r#""dosage_water_kg":40.0"#),
        ("exponent-water", r#""dosage_water_kg":4e1"#),
        ("unreduced-water", r#""dosage_water_kg":{"numerator":"80","denominator":"2"}"#),
    ] {
        let invalid = canonical.replace(r#""dosage_water_kg":"40""#, replacement);
        assert_ne!(invalid, canonical);
        assert_refusal(&run(&temp(name, &invalid), 3), 175);
    }
    let duplicate = format!("{},\"schema\":\"fconc.load.adjust.v1\"}}", &canonical[..canonical.len() - 1]);
    assert_refusal(&run(&temp("duplicate-root-key", &duplicate), 3), 175);

    let mut scenario = base();
    let Json::Obj(fields) = &mut scenario else { panic!("scenario") };
    fields.push(("unknown".into(), Json::Bool(true)));
    assert_eq!(field(&run(&save("unknown-root-field", &scenario), 2), "refusal"), &Json::Null);

    let mut scenario = base();
    *field_mut(field_mut(&mut scenario, "protocol"), "min_mixing_revs") = Json::Int(30);
    assert_refusal(&run(&save("numeric-revolutions", &scenario), 3), 175);

    let mut scenario = base();
    let Json::Obj(fields) = field_mut(&mut scenario, "physical") else { panic!("physical") };
    fields.retain(|(key, _)| key != "metered_kg");
    assert_refusal(&run(&save("unquantified-water-source", &scenario), 3), 198);

    let mut scenario = base();
    push(&mut scenario, admit(&"x".repeat(1025), Json::str("1"), "10"));
    assert_eq!(field(&run(&save("oversized-event-id", &scenario), 2), "refusal"), &Json::Null);
    let mut scenario = base();
    push(&mut scenario, admit(" ", Json::str("1"), "10"));
    assert_refusal(&run(&save("blank-event-id", &scenario), 3), 107);

    let path = temp("content-bound-scenario", INPUT);
    let first = run(&path, 0);
    assert_eq!(run(&path, 0), first);
    std::fs::write(&path, format!("{INPUT}\n")).unwrap();
    let second = run(&path, 0);
    assert_eq!(field(field(&first, "data"), "measured"), field(field(&second, "data"), "measured"));
    assert_eq!(field(field(&first, "data"), "physical"), field(field(&second, "data"), "physical"));
    assert_ne!(field(field(&first, "data"), "input_digest"), field(field(&second, "data"), "input_digest"));
    assert_ne!(field(field(&first, "anchor"), "data_hash"), field(field(&second, "anchor"), "data_hash"));
}
