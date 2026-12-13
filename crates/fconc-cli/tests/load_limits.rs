//! Whole-command supplied load-limit audits, exact bridge policies and hostile evidence boundaries.
use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational as R;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

fn fixture(name: &str) -> Json {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/load_limits").join(name);
    Json::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object for {key}") };
    &mut fields.iter_mut().find(|(name, _)| name.as_str() == key).expect("known field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("expected array") };
    items
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("expected array") };
    items
}

fn check<'a>(data: &'a Json, id: &str) -> &'a Json {
    items(field(data, "constraints"))
        .iter()
        .find(|row| field(row, "id") == &Json::str(id))
        .unwrap_or_else(|| panic!("missing constraint {id}"))
}

fn check_mut<'a>(scenario: &'a mut Json, id: &str) -> &'a mut Json {
    items_mut(field_mut(scenario, "constraints"))
        .iter_mut()
        .find(|row| row.get("id") == Some(&Json::str(id)))
        .unwrap_or_else(|| panic!("missing constraint {id}"))
}

fn write(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("load-limits-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn invoke(path: &Path, expected: i32) -> Json {
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["load", "limits", "--input"]).arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(expected), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    let report = Json::parse(&raw).unwrap();
    assert_eq!(field(&report, "exit"), &Json::Int(i128::from(expected)));
    assert_eq!(field(field(&report, "world"), "kind"), &Json::str("Sim"));
    assert_eq!(field(field(&report, "epistemic"), "decision_grade"), &Json::Bool(false));
    report
}

fn run(name: &str, scenario: &Json, expected: i32) -> Json {
    invoke(&write(name, &scenario.encode()), expected)
}

fn exact(numerator: i128, denominator: i128) -> Json {
    let value = R::new(numerator, denominator).unwrap();
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}

fn quantity(value: &Json) -> R {
    let Json::Str(numerator) = field(value, "numerator") else { panic!("canonical numerator") };
    let Json::Str(denominator) = field(value, "denominator") else { panic!("canonical denominator") };
    R::new(numerator.parse().unwrap(), denominator.parse().unwrap()).unwrap()
}

fn interval(value: &Json, lower: (i128, i128), upper: (i128, i128)) {
    assert_eq!(field(value, "lower"), &exact(lower.0, lower.1));
    assert_eq!(field(value, "upper"), &exact(upper.0, upper.1));
}

fn audit(report: &Json, verdict: &str, admissible: bool, refusal: Option<u16>) {
    assert_eq!(field(report, "status"), &Json::str("ok"));
    assert_eq!(field(report, "refusal"), &Json::Null);
    let data = field(report, "data");
    assert_eq!(field(data, "evaluation"), &Json::str("CompletedAudit"));
    assert_eq!(field(data, "rule_scope"), &Json::str("SuppliedRulesAndRequiredManifest"));
    assert_eq!(field(data, "permission_to_release"), &Json::Bool(false));
    assert_eq!(field(data, "verdict"), &Json::str(verdict));
    assert_eq!(field(data, "admissible"), &Json::Bool(admissible));
    assert_eq!(
        field(data, "admission_refusal"),
        &refusal.map_or(Json::Null, |number| Json::Str(format!("FCONC-REF-{number:03}")))
    );
}

fn envelope_refusal(report: &Json, code: u16) {
    assert!(field(report, "refusal").encode().contains(&format!("FCONC-REF-{code:03}")), "{}", report.encode());
}

fn finding(value: &Json, code: &str) -> bool {
    items(field(value, "findings")).iter().any(|row| field(row, "code") == &Json::str(code))
}

fn observation(value: &str, uncertainty: &str, evidence: &str) -> Json {
    Json::obj(vec![
        ("value", Json::str(value)),
        ("uncertainty", Json::str(uncertainty)),
        ("evidence", Json::str(evidence)),
    ])
}

fn assert_receipts(bridge: &Json) {
    for key in ["spacing_rounding", "weight_rounding"] {
        for row in items(field(bridge, key)) {
            let input = quantity(field(row, "input"));
            let output = quantity(field(row, "output"));
            let increment = quantity(field(row, "increment"));
            assert_eq!(output.checked_sub(input).unwrap(), quantity(field(row, "residual")));
            assert_eq!(field(row, "residual_convention"), &Json::str("InputPlusResidualEqualsOutput"));
            assert_eq!(output.checked_div(increment).unwrap().den(), 1);
            let Json::Str(cause) = field(row, "cause") else { panic!("receipt cause") };
            assert!(!cause.is_empty());
        }
    }
    assert!(!items(field(bridge, "weight_rounding")).is_empty());
}

#[test]
fn plan_bridge_known_answers_use_rounded_limits_and_composed_uncertainty() {
    let first = fixture("bridge_4_axle.json");
    let report = run("four-axle-kat", &first, 0);
    audit(&report, "NonCompliant", false, Some(103));
    let data = field(&report, "data");
    assert_eq!(field(data, "supplied"), &first);
    interval(field(data, "gross_lb"), (58550, 1), (58650, 1));
    let row = check(data, "outer-bridge");
    assert_eq!(field(row, "verdict"), &Json::str("NonCompliant"));
    assert_eq!(field(row, "refusal"), &Json::str("FCONC-REF-103"));
    interval(field(row, "limit"), (58500, 1), (58500, 1));
    let bridge = field(row, "bridge");
    assert_eq!(field(bridge, "axle_count"), &Json::str("4"));
    interval(field(bridge, "raw_lb"), (176000, 3), (176000, 3));
    interval(field(bridge, "rounded_lb"), (58500, 1), (58500, 1));
    assert_eq!(field(&items(field(bridge, "weight_rounding"))[0], "residual"), &exact(-500, 3));
    assert_receipts(bridge);

    let second = fixture("bridge_5_axle.json");
    let report = run("five-axle-kat", &second, 0);
    audit(&report, "Compliant", true, None);
    let data = field(&report, "data");
    interval(field(data, "gross_lb"), (69900, 1), (70000, 1));
    let row = check(data, "outer-bridge");
    let bridge = field(row, "bridge");
    interval(field(bridge, "raw_lb"), (69875, 1), (69875, 1));
    interval(field(row, "limit"), (70000, 1), (70000, 1));
    assert_receipts(bridge);
    // Equality at the conservative gross upper endpoint passes this supplied bridge constraint.
    assert_eq!(field(field(row, "observed"), "upper"), field(field(row, "limit"), "lower"));
}

#[test]
fn half_increment_weight_ties_are_explicit_and_missing_rounding_never_uses_the_raw_value() {
    let original = fixture("bridge_tie.json");
    for (tie, limit, verdict, admissible) in [
        ("HalfDown", 51500, "NonCompliant", false),
        ("HalfUp", 52000, "Compliant", true),
        ("HalfEven", 52000, "Compliant", true),
    ] {
        let mut scenario = original.clone();
        *field_mut(field_mut(field_mut(check_mut(&mut scenario, "outer-bridge"), "limit"), "rounding"), "tie") =
            Json::str(tie);
        let report = run(&format!("weight-tie-{tie}"), &scenario, 0);
        audit(&report, verdict, admissible, (!admissible).then_some(103));
        let bridge = field(check(field(&report, "data"), "outer-bridge"), "bridge");
        interval(field(bridge, "raw_lb"), (51750, 1), (51750, 1));
        interval(field(bridge, "rounded_lb"), (limit, 1), (limit, 1));
        for receipt in items(field(bridge, "weight_rounding")) {
            assert_eq!(field(field(receipt, "policy"), "tie"), &Json::str(tie));
        }
        assert_receipts(bridge);
    }
    let mut unknown = original;
    *field_mut(field_mut(check_mut(&mut unknown, "outer-bridge"), "limit"), "rounding") = Json::Null;
    let report = run("missing-weight-rounding", &unknown, 0);
    audit(&report, "Indeterminate", false, Some(103));
    let row = check(field(&report, "data"), "outer-bridge");
    assert_eq!(field(row, "limit"), &Json::Null);
    assert!(finding(row, "unpinned_bridge_rounding"));
}

#[test]
fn spacing_conventions_preserve_exact_half_foot_ties_and_rounding_causes() {
    let mut original = fixture("bridge_4_axle.json");
    let gross = field_mut(&mut original, "gross");
    *field_mut(&mut items_mut(field_mut(gross, "batches"))[0], "value") = Json::str("27650");
    for key in ["tare", "retained", "fuel_water"] {
        *field_mut(field_mut(gross, key), "uncertainty") = Json::str("0");
    }
    *field_mut(&mut items_mut(field_mut(gross, "batches"))[0], "uncertainty") = Json::str("0");
    *field_mut(field_mut(field_mut(check_mut(&mut original, "outer-bridge"), "limit"), "spacing_ft"), "value") =
        Json::str("24.5");
    for (kind, tie, feet, limit, admissible) in [
        ("WholeFeetFloor", None, 24, 58000, false),
        ("WholeFeetNearest", Some("HalfDown"), 24, 58000, false),
        ("WholeFeetNearest", Some("HalfUp"), 25, 58500, true),
        ("WholeFeetNearest", Some("HalfEven"), 24, 58000, false),
    ] {
        let mut scenario = original.clone();
        let mut convention = vec![("kind", Json::str(kind))];
        if let Some(tie) = tie {
            convention.push(("tie", Json::str(tie)));
        }
        *field_mut(field_mut(check_mut(&mut scenario, "outer-bridge"), "limit"), "spacing_convention") =
            Json::obj(convention);
        let report = run(&format!("spacing-{kind}-{}", tie.unwrap_or("floor")), &scenario, 0);
        audit(&report, if admissible { "Compliant" } else { "NonCompliant" }, admissible, (!admissible).then_some(103));
        let bridge = field(check(field(&report, "data"), "outer-bridge"), "bridge");
        interval(field(bridge, "measured_spacing_ft"), (49, 2), (49, 2));
        interval(field(bridge, "applied_spacing_ft"), (feet, 1), (feet, 1));
        interval(field(bridge, "rounded_lb"), (limit, 1), (limit, 1));
        assert!(!items(field(bridge, "spacing_rounding")).is_empty());
        assert_receipts(bridge);
    }
}

#[test]
fn measurement_and_spacing_uncertainty_overlap_are_indeterminate_without_enforcement_slack() {
    let mut scenario = fixture("bridge_4_axle.json");
    *field_mut(field_mut(field_mut(check_mut(&mut scenario, "outer-bridge"), "limit"), "spacing_ft"), "uncertainty") =
        Json::str("0.5");
    let report = run("uncertain-bridge-spacing", &scenario, 0);
    audit(&report, "Indeterminate", false, Some(103));
    let row = check(field(&report, "data"), "outer-bridge");
    interval(field(row, "observed"), (58550, 1), (58650, 1));
    interval(field(row, "limit"), (58500, 1), (59000, 1));
    assert!(finding(row, "uncertainty_overlap"));
    assert_receipts(field(row, "bridge"));

    let mut scenario = fixture("bridge_5_axle.json");
    *field_mut(field_mut(field_mut(&mut scenario, "gross"), "tare"), "uncertainty") = Json::str("21");
    let report = run("uncertain-gross-at-boundary", &scenario, 0);
    audit(&report, "Indeterminate", false, Some(103));
    interval(field(field(&report, "data"), "gross_lb"), (69899, 1), (70001, 1));
    assert!(finding(check(field(&report, "data"), "outer-bridge"), "uncertainty_overlap"));
}

#[test]
fn every_axle_gross_vehicle_posting_permit_and_drum_constraint_is_retained_and_enforced() {
    let original = fixture("binding_group.json");
    let report = run("binding-inner-group", &original, 0);
    audit(&report, "NonCompliant", false, Some(103));
    let data = field(&report, "data");
    assert_eq!(items(field(data, "constraints")).len(), 9);
    let expected_ids: Vec<_> = items(field(&original, "constraints")).iter().map(|r| field(r, "id")).collect();
    let actual_ids: Vec<_> = items(field(data, "constraints")).iter().map(|r| field(r, "id")).collect();
    assert_eq!(actual_ids, expected_ids);
    assert_eq!(field(check(data, "outer-bridge"), "verdict"), &Json::str("Compliant"));
    let binding = check(data, "inner-tandem");
    assert_eq!(field(binding, "verdict"), &Json::str("NonCompliant"));
    interval(field(binding, "limit"), (34000, 1), (34000, 1));
    for id in
        ["statutory-gross", "vehicle-gvwr", "route-posting", "scoped-permit", "steer", "rear-tandem", "drum-capacity"]
    {
        assert_eq!(field(check(data, id), "verdict"), &Json::str("Compliant"), "{id}");
    }

    let mut clear = original;
    *field_mut(field_mut(check_mut(&mut clear, "inner-tandem"), "limit"), "value") = Json::str("36000");
    audit(&run("all-supplied-bounds-pass", &clear, 0), "Compliant", true, None);
    let mut extra = check_mut(&mut clear, "route-posting").clone();
    *field_mut(&mut extra, "id") = Json::str("additional-posting");
    *field_mut(field_mut(&mut extra, "limit"), "value") = Json::str("68000");
    items_mut(field_mut(&mut clear, "constraints")).push(extra);
    let report = run("extra-bound-outside-manifest", &clear, 0);
    audit(&report, "NonCompliant", false, Some(103));
    assert_eq!(items(field(field(&report, "data"), "constraints")).len(), 10);
    assert_eq!(field(check(field(&report, "data"), "additional-posting"), "verdict"), &Json::str("NonCompliant"));
}

#[test]
fn retained_material_fuel_and_drum_observations_cannot_be_replaced_with_nominal_payload_assumptions() {
    for component in ["retained", "fuel_water"] {
        let mut scenario = fixture("bridge_5_axle.json");
        let value = if component == "retained" { "800" } else { "550" };
        *field_mut(field_mut(field_mut(&mut scenario, "gross"), component), "value") = Json::str(value);
        let report = run(&format!("added-{component}"), &scenario, 0);
        audit(&report, "NonCompliant", false, Some(103));
        interval(field(field(&report, "data"), "gross_lb"), (70100, 1), (70200, 1));
    }

    let mut scenario = fixture("binding_group.json");
    *field_mut(field_mut(check_mut(&mut scenario, "inner-tandem"), "limit"), "value") = Json::str("36000");
    *field_mut(field_mut(check_mut(&mut scenario, "drum-capacity"), "observation"), "value") = Json::str("9");
    let report = run("drum-uncertainty", &scenario, 0);
    audit(&report, "Indeterminate", false, Some(103));
    assert!(finding(check(field(&report, "data"), "drum-capacity"), "uncertainty_overlap"));
    *field_mut(field_mut(check_mut(&mut scenario, "drum-capacity"), "observation"), "value") = Json::str("9.2");
    let report = run("drum-over-capacity", &scenario, 0);
    audit(&report, "NonCompliant", false, Some(103));
    assert_eq!(field(check(field(&report, "data"), "drum-capacity"), "refusal"), &Json::str("FCONC-REF-103"));
}

#[test]
fn absent_observations_pins_configuration_or_manifest_entries_fail_closed_but_keep_the_audit() {
    for case in [
        "tare",
        "retained",
        "fuel-water",
        "tare-evidence",
        "route-rule",
        "axles",
        "constraint-rule",
        "limit",
        "rounding",
        "spacing-convention",
        "spacing-evidence",
        "required-name",
    ] {
        let mut scenario = fixture("bridge_5_axle.json");
        match case {
            "tare" | "retained" => *field_mut(field_mut(&mut scenario, "gross"), case) = Json::Null,
            "fuel-water" => *field_mut(field_mut(&mut scenario, "gross"), "fuel_water") = Json::Null,
            "tare-evidence" => {
                *field_mut(field_mut(field_mut(&mut scenario, "gross"), "tare"), "evidence") = Json::Null;
            }
            "route-rule" => *field_mut(field_mut(&mut scenario, "context"), "route_rule") = Json::Null,
            "axles" => *field_mut(field_mut(&mut scenario, "context"), "axle_count") = Json::Null,
            "constraint-rule" => *field_mut(check_mut(&mut scenario, "outer-bridge"), "rule") = Json::Null,
            "limit" => *field_mut(check_mut(&mut scenario, "outer-bridge"), "limit") = Json::Null,
            "rounding" => {
                *field_mut(field_mut(check_mut(&mut scenario, "outer-bridge"), "limit"), "rounding") = Json::Null;
            }
            "spacing-convention" => {
                *field_mut(field_mut(check_mut(&mut scenario, "outer-bridge"), "limit"), "spacing_convention") =
                    Json::Null;
            }
            "spacing-evidence" => {
                *field_mut(
                    field_mut(field_mut(check_mut(&mut scenario, "outer-bridge"), "limit"), "spacing_ft"),
                    "evidence",
                ) = Json::Null;
            }
            "required-name" => {
                items_mut(field_mut(&mut scenario, "required_constraints")).push(Json::str("missing-group"));
            }
            _ => unreachable!(),
        }
        let report = run(&format!("missing-{case}"), &scenario, 0);
        audit(&report, "Indeterminate", false, Some(103));
        assert_eq!(items(field(field(&report, "data"), "constraints")).len(), 1);
        assert_eq!(field(field(&report, "data"), "supplied"), &scenario);
        if case == "required-name" {
            assert!(finding(field(&report, "data"), "missing_required_constraint"));
            assert_eq!(field(check(field(&report, "data"), "outer-bridge"), "verdict"), &Json::str("Compliant"));
        }
    }

    let mut scenario = fixture("binding_group.json");
    *field_mut(field_mut(check_mut(&mut scenario, "inner-tandem"), "limit"), "value") = Json::str("36000");
    *field_mut(check_mut(&mut scenario, "steer"), "observation") = Json::Null;
    let report = run("missing-group-observation", &scenario, 0);
    audit(&report, "Indeterminate", false, Some(103));
    assert!(finding(check(field(&report, "data"), "steer"), "missing_observation"));
}

#[test]
fn permit_vehicle_route_evidence_and_half_open_dates_are_checked_without_overriding_other_bounds() {
    let original = fixture("scoped_permit.json");
    audit(&run("valid-scoped-permit", &original, 0), "Compliant", true, None);
    for case in ["vehicle", "route", "expired", "not-yet-effective"] {
        let mut scenario = original.clone();
        let permit = field_mut(check_mut(&mut scenario, "scoped-permit"), "permit");
        match case {
            "vehicle" => *field_mut(permit, "vehicle") = Json::str("sim/another-truck"),
            "route" => {
                items_mut(field_mut(permit, "route_segments")).pop();
            }
            "expired" => *field_mut(permit, "valid_until_us") = Json::str("1000"),
            "not-yet-effective" => *field_mut(permit, "valid_from_us") = Json::str("1001"),
            _ => unreachable!(),
        }
        let report = run(&format!("invalid-permit-{case}"), &scenario, 0);
        audit(&report, "NonCompliant", false, Some(104));
        let data = field(&report, "data");
        assert_eq!(field(check(data, "outer-bridge"), "verdict"), &Json::str("Compliant"));
        let row = check(data, "scoped-permit");
        assert_eq!(field(row, "refusal"), &Json::str("FCONC-REF-104"));
        assert!(finding(row, "invalid_permit_scope"));
    }
    for missing in ["permit", "evidence"] {
        let mut scenario = original.clone();
        let row = check_mut(&mut scenario, "scoped-permit");
        if missing == "permit" {
            *field_mut(row, "permit") = Json::Null;
        } else {
            *field_mut(field_mut(row, "permit"), "evidence") = Json::Null;
        }
        let report = run(&format!("unknown-permit-{missing}"), &scenario, 0);
        audit(&report, "Indeterminate", false, Some(103));
        assert!(finding(check(field(&report, "data"), "scoped-permit"), "missing_permit_evidence"));
    }
    let mut bound = original;
    *field_mut(field_mut(check_mut(&mut bound, "scoped-permit"), "limit"), "value") = Json::str("69000");
    audit(&run("valid-permit-lower-cap", &bound, 0), "NonCompliant", false, Some(103));
}

#[test]
fn contradictory_full_axle_observations_are_not_laundered_as_independent_compliance() {
    let mut scenario = fixture("bridge_5_axle.json");
    let mut additional = check_mut(&mut scenario, "outer-bridge").clone();
    *field_mut(&mut additional, "id") = Json::str("whole-vehicle-scale");
    *field_mut(&mut additional, "kind") = Json::str("Axle");
    *field_mut(&mut additional, "scope") =
        Json::obj(vec![("kind", Json::str("AxleGroup")), ("first", Json::str("1")), ("last", Json::str("5"))]);
    *field_mut(&mut additional, "limit") = Json::obj(vec![("kind", Json::str("Fixed")), ("value", Json::str("80000"))]);
    *field_mut(&mut additional, "observation") = observation("69800", "0", "sim/disagreeing-axle-scale");
    items_mut(field_mut(&mut scenario, "constraints")).push(additional);
    let report = run("contradictory-gross-and-axles", &scenario, 0);
    audit(&report, "Indeterminate", false, Some(103));
    let data = field(&report, "data");
    assert!(finding(data, "contradictory_gross_and_axles"));
    assert_eq!(items(field(data, "constraints")).len(), 2);
    assert!(items(field(data, "constraints")).iter().all(|row| field(row, "verdict") == &Json::str("Compliant")));
}

#[test]
fn malformed_physical_shapes_and_attempted_gross_substitution_refuse_before_any_compliance_claim() {
    for case in ["duplicate-id", "negative-uncertainty", "gross-substitution", "reversed-axles", "too-many"] {
        let mut scenario = fixture("bridge_5_axle.json");
        match case {
            "duplicate-id" => {
                let row = items(field(&scenario, "constraints"))[0].clone();
                items_mut(field_mut(&mut scenario, "constraints")).push(row);
            }
            "negative-uncertainty" => {
                *field_mut(field_mut(field_mut(&mut scenario, "gross"), "tare"), "uncertainty") = Json::str("-1");
            }
            "gross-substitution" => {
                *field_mut(check_mut(&mut scenario, "outer-bridge"), "observation") =
                    observation("1", "0", "sim/forged-gross-override");
            }
            "reversed-axles" => {
                *field_mut(check_mut(&mut scenario, "outer-bridge"), "scope") = Json::obj(vec![
                    ("kind", Json::str("AxleGroup")),
                    ("first", Json::str("4")),
                    ("last", Json::str("2")),
                ]);
                *field_mut(check_mut(&mut scenario, "outer-bridge"), "observation") =
                    observation("10000", "0", "sim/group-scale");
            }
            "too-many" => {
                let original = items(field(&scenario, "constraints"))[0].clone();
                *field_mut(&mut scenario, "constraints") = Json::Arr(
                    (0..513)
                        .map(|index| {
                            let mut row = original.clone();
                            *field_mut(&mut row, "id") = Json::Str(format!("constraint-{index}"));
                            row
                        })
                        .collect(),
                );
                *field_mut(&mut scenario, "required_constraints") = Json::Arr(vec![Json::str("constraint-0")]);
            }
            _ => unreachable!(),
        }
        envelope_refusal(&run(&format!("bad-physical-{case}"), &scenario, 3), 103);
    }
    let mut overflow = fixture("bridge_5_axle.json");
    let gross = field_mut(&mut overflow, "gross");
    *field_mut(&mut items_mut(field_mut(gross, "batches"))[0], "value") = Json::Str(i128::MAX.to_string());
    *field_mut(&mut items_mut(field_mut(gross, "batches"))[0], "uncertainty") = Json::str("0");
    envelope_refusal(&run("gross-arithmetic-overflow", &overflow, 3), 172);
}

#[test]
fn strict_wire_rejects_floats_duplicate_fields_unknown_bases_and_hidden_latent_inputs() {
    let canonical = fixture("bridge_5_axle.json").encode();
    for (name, replacement) in [
        ("json-number", r#""value":30000"#),
        ("json-float", r#""value":30000.0"#),
        ("json-exponent", r#""value":3e4"#),
        ("unreduced", r#""value":{"numerator":"60000","denominator":"2"}"#),
    ] {
        let invalid = canonical.replacen(r#""value":"30000""#, replacement, 1);
        assert_ne!(invalid, canonical);
        envelope_refusal(&invoke(&write(name, &invalid), 3), 175);
    }
    let duplicate = format!("{},\"schema\":\"fconc.load.limits.v1\"}}", &canonical[..canonical.len() - 1]);
    envelope_refusal(&invoke(&write("duplicate-schema", &duplicate), 3), 175);
    let mut numeric = fixture("bridge_5_axle.json");
    *field_mut(field_mut(&mut numeric, "context"), "axle_count") = Json::Int(5);
    envelope_refusal(&run("numeric-axle-count", &numeric, 3), 175);
    let mut leading_zero = fixture("bridge_5_axle.json");
    *field_mut(field_mut(&mut leading_zero, "context"), "at_us") = Json::str("01000");
    envelope_refusal(&run("noncanonical-time", &leading_zero, 3), 175);

    let mut units = fixture("bridge_5_axle.json");
    *field_mut(field_mut(&mut units, "units"), "mass") = Json::str("kg");
    assert_eq!(field(&run("wrong-mass-basis", &units, 2), "refusal"), &Json::Null);
    for (name, extra) in [("latent-mass", "latent_gross_lb"), ("nominal-density", "nominal_payload_density")] {
        let mut scenario = fixture("bridge_5_axle.json");
        let Json::Obj(fields) = &mut scenario else { panic!("scenario") };
        fields.push((extra.into(), Json::str("1")));
        assert_eq!(field(&run(name, &scenario, 2), "refusal"), &Json::Null);
    }
    let mut slack = fixture("bridge_5_axle.json");
    let Json::Obj(fields) = check_mut(&mut slack, "outer-bridge") else { panic!("constraint") };
    fields.push(("enforcement_tolerance_lb".into(), Json::str("500")));
    assert_eq!(field(&run("hidden-enforcement-slack", &slack, 2), "refusal"), &Json::Null);
}

#[test]
fn exact_large_permit_times_and_input_bytes_remain_bound_to_the_completed_audit() {
    let mut scenario = fixture("scoped_permit.json");
    *field_mut(field_mut(&mut scenario, "context"), "at_us") = Json::str("9007199254740993");
    let permit = field_mut(check_mut(&mut scenario, "scoped-permit"), "permit");
    *field_mut(permit, "valid_from_us") = Json::str("9007199254740992");
    *field_mut(permit, "valid_until_us") = Json::str("9007199254740994");
    let report = run("large-exact-time", &scenario, 0);
    audit(&report, "Compliant", true, None);
    assert_eq!(
        field(field(field(field(&report, "data"), "supplied"), "context"), "at_us"),
        &Json::str("9007199254740993")
    );
    *field_mut(field_mut(&mut scenario, "context"), "at_us") = Json::str("9007199254740994");
    audit(&run("large-exact-expiry", &scenario, 0), "NonCompliant", false, Some(104));

    let raw = fixture("bridge_5_axle.json").encode();
    let path = write("bound-source", &raw);
    let first = invoke(&path, 0);
    assert_eq!(first, invoke(&path, 0));
    std::fs::write(&path, format!("{raw}\n")).unwrap();
    let second = invoke(&path, 0);
    for key in ["verdict", "admissible", "gross_lb", "constraints", "supplied"] {
        assert_eq!(field(field(&first, "data"), key), field(field(&second, "data"), key), "{key}");
    }
    assert_ne!(field(field(&first, "data"), "input_digest"), field(field(&second, "data"), "input_digest"));
    assert_ne!(field(field(&first, "anchor"), "data_hash"), field(field(&second, "anchor"), "data_hash"));
}
