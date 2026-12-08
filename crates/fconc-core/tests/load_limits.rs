//! Supplied-Sim load-limit arithmetic and evidence boundaries from P3B §19.7.

use fconc_core::load_limits::{
    AuditContext, AuditInput, BridgeRounding, BridgeRule, CheckKind, CheckScope, Constraint, GrossObservation, Limit,
    LoadLimitError, Observation, PermitScope, PolicyRounding, RoundingReceipt, RulePin, SpacingConvention, TieRule,
    Verdict, audit, raw_bridge_lb,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::exact::Rational;

fn q(value: i128) -> Rational {
    Rational::from_integer(value)
}
fn ratio(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}
fn observed(value: Rational, uncertainty: Rational) -> Observation {
    Observation { value, uncertainty, evidence: Some("supplied-sim-observation".into()) }
}
fn pin() -> RulePin {
    RulePin {
        id: "supplied-sim-rule".into(),
        edition: "fixture-1".into(),
        source: "fixture-source".into(),
        precedence: vec!["supplied-statute".into(), "supplied-table".into()],
    }
}
fn bridge_input(axles: u8, spacing: Rational, gross: i128, uncertainty: i128) -> AuditInput {
    AuditInput {
        context: AuditContext {
            vehicle: "truck-1".into(),
            route_segments: vec!["road-a".into(), "road-b".into()],
            at_micros: 100,
            axle_count: Some(axles),
            route_rule: Some(pin()),
        },
        gross: GrossObservation {
            tare: Some(observed(q(28_000), q(0))),
            batches: vec![observed(q(gross - 28_000), q(uncertainty))],
            retained: Some(observed(q(0), q(0))),
            fuel_water: Some(observed(q(0), q(0))),
        },
        required_constraints: vec!["outer-bridge".into()],
        constraints: vec![Constraint {
            id: "outer-bridge".into(),
            kind: CheckKind::Bridge,
            scope: CheckScope::Gross,
            rule: Some(pin()),
            limit: Some(Limit::Bridge(BridgeRule {
                spacing_ft: observed(spacing, q(0)),
                rounding: Some(BridgeRounding { tie: TieRule::HalfUp, table_edition: "supplied-table-1".into() }),
                spacing_convention: Some(SpacingConvention::MeasuredInterval),
            })),
            observation: None,
            permit: None,
        }],
    }
}
fn bridge_rule(input: &mut AuditInput) -> &mut BridgeRule {
    let Some(Limit::Bridge(rule)) = &mut input.constraints[0].limit else { panic!("bridge fixture") };
    rule
}
fn fixed(id: &str, kind: CheckKind, scope: CheckScope, observation: Option<Observation>, cap: i128) -> Constraint {
    Constraint {
        id: id.into(),
        kind,
        scope,
        rule: Some(pin()),
        limit: Some(Limit::Fixed(q(cap))),
        observation,
        permit: None,
    }
}

#[test]
fn rounded_bridge_known_answers_govern_in_both_directions() {
    let four = audit(&bridge_input(4, q(25), 58_600, 50)).unwrap();
    assert_eq!(four.verdict, Verdict::NonCompliant);
    assert!(!four.admissible);
    assert_eq!(four.admit_sim(), Err(RefusalCode::LegalLoadExceeded));
    let bridge = four.constraints[0].bridge.as_ref().unwrap();
    assert_eq!(bridge.raw_lb.lower, ratio(176_000, 3));
    assert_eq!(bridge.rounded_lb.lower, q(58_500));
    assert_eq!(four.gross_lb.unwrap().lower, q(58_550));
    for receipt in &bridge.weight_rounding {
        receipt.verify().unwrap();
        assert_eq!(receipt.input.checked_add(receipt.residual).unwrap(), receipt.output);
    }
    let five = audit(&bridge_input(5, q(35), 69_950, 50)).unwrap();
    assert_eq!(five.verdict, Verdict::Compliant);
    assert_eq!(five.admit_sim(), Ok(()));
    let bridge = five.constraints[0].bridge.as_ref().unwrap();
    assert_eq!(bridge.raw_lb.lower, q(69_875));
    assert_eq!(bridge.rounded_lb.lower, q(70_000));
    assert_eq!(five.gross_lb.unwrap().upper, q(70_000));
    assert_eq!(raw_bridge_lb(3, q(20)).unwrap(), q(51_000));
}

#[test]
fn half_increment_needs_explicit_tie_and_table_pins() {
    for (tie, cap, verdict) in [
        (TieRule::HalfDown, 51_500, Verdict::NonCompliant),
        (TieRule::HalfUp, 52_000, Verdict::Compliant),
        (TieRule::HalfEven, 52_000, Verdict::Compliant),
    ] {
        let mut input = bridge_input(3, q(21), 51_750, 0);
        bridge_rule(&mut input).rounding.as_mut().unwrap().tie = tie;
        let report = audit(&input).unwrap();
        let bridge = report.constraints[0].bridge.as_ref().unwrap();
        assert_eq!(bridge.raw_lb.lower, q(51_750));
        assert_eq!(bridge.rounded_lb.lower, q(cap));
        assert_eq!(report.verdict, verdict);
        for receipt in &bridge.weight_rounding {
            receipt.verify().unwrap();
        }
    }
    let mut input = bridge_input(3, q(21), 40_000, 0);
    bridge_rule(&mut input).rounding = None;
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Indeterminate);
    bridge_rule(&mut input).rounding = Some(BridgeRounding { tie: TieRule::HalfUp, table_edition: String::new() });
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Indeterminate);
}

#[test]
fn spacing_uncertainty_propagates_through_the_pinned_convention() {
    for (spacing, cap) in [(ratio(49, 2), 58_500), (ratio(51, 2), 59_000)] {
        let report = audit(&bridge_input(4, spacing, 58_000, 0)).unwrap();
        assert_eq!(report.constraints[0].bridge.as_ref().unwrap().rounded_lb.lower, q(cap));
    }
    let mut input = bridge_input(4, q(25), 58_750, 0);
    bridge_rule(&mut input).spacing_ft.uncertainty = ratio(1, 2);
    let report = audit(&input).unwrap();
    let bridge = report.constraints[0].bridge.as_ref().unwrap();
    assert_eq!(bridge.rounded_lb.lower, q(58_500));
    assert_eq!(bridge.rounded_lb.upper, q(59_000));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert_eq!(report.refusal, Some(RefusalCode::LegalLoadExceeded));
    bridge_rule(&mut input).spacing_convention = Some(SpacingConvention::WholeFeetFloor);
    let report = audit(&input).unwrap();
    let bridge = report.constraints[0].bridge.as_ref().unwrap();
    assert_eq!(bridge.applied_spacing_ft.lower, q(24));
    assert_eq!(bridge.applied_spacing_ft.upper, q(25));
    assert_eq!(bridge.rounded_lb.lower, q(58_000));
    assert_eq!(bridge.rounded_lb.upper, q(58_500));
    assert_eq!(report.verdict, Verdict::NonCompliant);
    for receipt in &bridge.spacing_rounding {
        receipt.verify().unwrap();
    }
    bridge_rule(&mut input).spacing_convention = Some(SpacingConvention::WholeFeetNearest(TieRule::HalfUp));
    let report = audit(&input).unwrap();
    let bridge = report.constraints[0].bridge.as_ref().unwrap();
    assert_eq!(bridge.applied_spacing_ft.lower, q(25));
    assert_eq!(bridge.applied_spacing_ft.upper, q(26));
    assert_eq!(bridge.rounded_lb.lower, q(58_500));
    assert_eq!(bridge.rounded_lb.upper, q(59_500));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    bridge_rule(&mut input).spacing_convention = None;
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Indeterminate);
}

#[test]
fn exact_uncertainty_boundaries_do_not_become_extra_payload() {
    for (gross, uncertainty, expected) in [
        (58_450, 50, Verdict::Compliant),
        (58_500, 0, Verdict::Compliant),
        (58_500, 50, Verdict::Indeterminate),
        (58_550, 50, Verdict::Indeterminate),
        (58_551, 50, Verdict::NonCompliant),
    ] {
        assert_eq!(audit(&bridge_input(4, q(25), gross, uncertainty)).unwrap().verdict, expected);
    }
}

#[test]
fn every_tandem_steer_gvwr_posting_and_drum_constraint_remains_binding() {
    let mut input = bridge_input(5, q(35), 69_000, 50);
    input.constraints.extend([
        fixed(
            "tandem",
            CheckKind::Axle,
            CheckScope::AxleGroup { first: 2, last: 3 },
            Some(observed(q(35_000), q(50))),
            34_000,
        ),
        fixed(
            "steer",
            CheckKind::Axle,
            CheckScope::AxleGroup { first: 1, last: 1 },
            Some(observed(q(13_000), q(50))),
            12_000,
        ),
        fixed("gvwr", CheckKind::Gvwr, CheckScope::Gross, None, 68_000),
        fixed("posting", CheckKind::Posting, CheckScope::Gross, None, 67_000),
        fixed("drum", CheckKind::Drum, CheckScope::DrumVolume, Some(observed(q(9), q(0))), 8),
    ]);
    input.required_constraints = input.constraints.iter().map(|c| c.id.clone()).collect();
    let report = audit(&input).unwrap();
    assert_eq!(report.constraints.len(), 6);
    assert_eq!(report.constraints[0].verdict, Verdict::Compliant);
    assert!(report.constraints[1..].iter().all(|c| c.verdict == Verdict::NonCompliant));
    assert_eq!(report.verdict, Verdict::NonCompliant);
    assert_eq!(report.refusal, Some(RefusalCode::LegalLoadExceeded));
}

#[test]
fn bridge_subgroups_use_their_own_axle_count_and_measured_weight() {
    let mut input = bridge_input(5, q(35), 60_000, 0);
    let mut subgroup = input.constraints[0].clone();
    subgroup.id = "inner-bridge".into();
    subgroup.scope = CheckScope::AxleGroup { first: 2, last: 4 };
    subgroup.observation = Some(observed(q(53_000), q(20)));
    let Some(Limit::Bridge(rule)) = &mut subgroup.limit else { panic!("bridge fixture") };
    rule.spacing_ft = observed(q(20), q(0));
    input.constraints.push(subgroup);
    let report = audit(&input).unwrap();
    assert_eq!(report.constraints[0].verdict, Verdict::Compliant);
    let inner = &report.constraints[1];
    assert_eq!(inner.bridge.as_ref().unwrap().axle_count, 3);
    assert_eq!(inner.limit.unwrap().lower, q(51_000));
    assert_eq!(inner.verdict, Verdict::NonCompliant);
}

#[test]
fn gross_includes_all_recorded_components_and_adds_uncertainty_conservatively() {
    let mut input = bridge_input(4, q(25), 58_000, 20);
    input.gross.tare.as_mut().unwrap().uncertainty = q(30);
    input.gross.retained = Some(observed(q(400), q(10)));
    input.gross.fuel_water = Some(observed(q(200), q(5)));
    let report = audit(&input).unwrap();
    assert_eq!(report.gross_lb.unwrap().lower, q(58_535));
    assert_eq!(report.gross_lb.unwrap().upper, q(58_665));
    assert_eq!(report.verdict, Verdict::NonCompliant);
    input.gross.retained = None;
    let report = audit(&input).unwrap();
    assert_eq!(report.gross_lb, None);
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert!(report.findings.iter().any(|f| f.code == "missing_observation"));
}

#[test]
fn missing_manifest_entries_pins_and_observation_evidence_fail_closed() {
    let good = bridge_input(4, q(25), 40_000, 0);
    let mut variants = Vec::new();
    let mut input = good.clone();
    input.required_constraints.push("missing-tandem-limit".into());
    variants.push(input);
    let mut input = good.clone();
    input.required_constraints.clear();
    variants.push(input);
    let mut input = good.clone();
    input.context.route_rule = None;
    variants.push(input);
    let mut input = good.clone();
    input.constraints[0].rule.as_mut().unwrap().precedence.clear();
    variants.push(input);
    let mut input = good.clone();
    input.gross.tare.as_mut().unwrap().evidence = None;
    variants.push(input);
    let mut input = good.clone();
    input.constraints[0].limit = None;
    variants.push(input);
    let mut input = good.clone();
    input.context.route_segments.clear();
    variants.push(input);
    let mut input = good;
    bridge_rule(&mut input).spacing_ft.evidence = None;
    variants.push(input);
    for input in variants {
        let report = audit(&input).unwrap();
        assert_eq!(report.verdict, Verdict::Indeterminate);
        assert!(!report.admissible);
        assert_eq!(report.refusal, Some(RefusalCode::LegalLoadExceeded));
    }
}

fn permit_input() -> AuditInput {
    let mut input = bridge_input(4, q(25), 58_000, 0);
    let mut permit = fixed("permit", CheckKind::Permit, CheckScope::Gross, None, 70_000);
    permit.permit = Some(PermitScope {
        evidence: Some("supplied-permit".into()),
        vehicle: "truck-1".into(),
        route_segments: input.context.route_segments.clone(),
        valid_from_micros: 100,
        valid_until_micros: 200,
    });
    input.constraints.push(permit);
    input
}

#[test]
fn permits_are_vehicle_route_and_half_open_time_scoped() {
    let mut input = permit_input();
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Compliant);
    for time in [99, 200, 201] {
        input.context.at_micros = time;
        let report = audit(&input).unwrap();
        assert_eq!(report.refusal, Some(RefusalCode::LoadPermitInvalid));
        assert_eq!(report.constraints[0].verdict, Verdict::Compliant);
        assert_eq!(report.constraints[1].verdict, Verdict::NonCompliant);
    }
    input.context.at_micros = 199;
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Compliant);
    input.context.vehicle = "truck-2".into();
    assert_eq!(audit(&input).unwrap().refusal, Some(RefusalCode::LoadPermitInvalid));
    input.context.vehicle = "truck-1".into();
    input.context.route_segments.push("unpermitted-road".into());
    assert_eq!(audit(&input).unwrap().refusal, Some(RefusalCode::LoadPermitInvalid));
    input.context.route_segments.pop();
    input.constraints[1].permit = None;
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Indeterminate);
}

#[test]
fn a_permissive_permit_never_overrides_another_supplied_limit() {
    let mut input = permit_input();
    input.gross.batches[0].value = q(32_000);
    let report = audit(&input).unwrap();
    assert_eq!(report.constraints[0].verdict, Verdict::NonCompliant);
    assert_eq!(report.constraints[1].verdict, Verdict::Compliant);
    assert_eq!(report.refusal, Some(RefusalCode::LegalLoadExceeded));
}

#[test]
fn contradictory_independent_axle_and_gross_observations_do_not_admit() {
    let mut input = bridge_input(4, q(25), 58_000, 50);
    for axle in 1..=4 {
        input.constraints.push(fixed(
            &format!("single-{axle}"),
            CheckKind::Axle,
            CheckScope::AxleGroup { first: axle, last: axle },
            Some(observed(q(10_000), q(10))),
            20_000,
        ));
    }
    let report = audit(&input).unwrap();
    assert!(report.constraints.iter().all(|c| c.verdict == Verdict::Compliant));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert!(report.findings.iter().any(|f| f.code == "contradictory_gross_and_axle_sum"));
    for constraint in &mut input.constraints[2..] {
        constraint.observation.as_mut().unwrap().value = q(16_000);
    }
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Compliant);
    input.constraints.push(fixed(
        "outer-observation",
        CheckKind::Axle,
        CheckScope::AxleGroup { first: 1, last: 4 },
        Some(observed(q(40_000), q(10))),
        80_000,
    ));
    let report = audit(&input).unwrap();
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert!(report.findings.iter().any(|f| f.code == "contradictory_gross_and_axles"));
    assert!(report.findings.iter().any(|f| f.code == "contradictory_axle_sum"));
}

#[test]
fn contradictory_repeated_group_observations_do_not_admit() {
    let mut input = bridge_input(4, q(25), 58_000, 50);
    for (id, mass) in [("tandem-a", 20_000), ("tandem-b", 25_000)] {
        input.constraints.push(fixed(
            id,
            CheckKind::Axle,
            CheckScope::AxleGroup { first: 2, last: 3 },
            Some(observed(q(mass), q(20))),
            34_000,
        ));
    }
    let report = audit(&input).unwrap();
    assert!(report.constraints.iter().all(|c| c.verdict == Verdict::Compliant));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert!(report.findings.iter().any(|f| f.code == "contradictory_axle_observations"));
}

#[test]
fn twenty_overweight_legal_and_unknown_configuration_cases() {
    for index in 0..20 {
        let over = audit(&bridge_input(4, q(25), 58_600 + index * 10, 50)).unwrap();
        assert_eq!(over.verdict, Verdict::NonCompliant);
        assert_eq!(over.refusal, Some(RefusalCode::LegalLoadExceeded));
        let legal = bridge_input(4, q(25), 58_000 - index * 10, 50);
        assert!(audit(&legal).unwrap().admissible);
        let mut unknown = legal;
        unknown.context.axle_count = None;
        let report = audit(&unknown).unwrap();
        assert_eq!(report.verdict, Verdict::Indeterminate);
        assert_eq!(report.refusal, Some(RefusalCode::LegalLoadExceeded));
    }
}

#[test]
fn shape_arithmetic_and_receipt_tampering_refuse_explicitly() {
    let good = bridge_input(4, q(25), 58_000, 0);
    let mut input = good.clone();
    input.constraints.push(input.constraints[0].clone());
    assert!(matches!(audit(&input), Err(LoadLimitError::InvalidInput(_))));
    let mut input = good.clone();
    input.constraints[0].observation = Some(observed(q(1), q(0)));
    assert!(matches!(audit(&input), Err(LoadLimitError::InvalidInput(_))));
    let mut input = good.clone();
    input.gross.batches[0].uncertainty = q(-1);
    assert!(matches!(audit(&input), Err(LoadLimitError::InvalidInput(_))));
    let mut input = good.clone();
    input.gross.batches[0].value = q(i128::MAX);
    input.gross.batches[0].uncertainty = q(1);
    assert_eq!(audit(&input).unwrap_err(), LoadLimitError::Overflow);
    assert_eq!(LoadLimitError::Overflow.refusal_code(), RefusalCode::QuantityOverflow);
    assert_eq!(raw_bridge_lb(4, q(i128::MAX)), Err(LoadLimitError::Overflow));
    let report = audit(&good).unwrap();
    let mut receipt = report.constraints[0].bridge.as_ref().unwrap().weight_rounding[0].clone();
    receipt.output = receipt.output.checked_add(q(500)).unwrap();
    assert!(receipt.verify().is_err());
}

#[test]
fn overlapping_groups_and_gross_need_a_jointly_feasible_axle_distribution() {
    let mut input = bridge_input(4, q(25), 58_000, 0);
    // Axles 1+2=30k and 3+4=30k contradict gross58k, despite individually legal groups
    // and without any complete collection of single-axle measurements.
    input.constraints.extend([
        fixed(
            "front",
            CheckKind::Axle,
            CheckScope::AxleGroup { first: 1, last: 2 },
            Some(observed(q(30_000), q(0))),
            34_000,
        ),
        fixed(
            "rear",
            CheckKind::Axle,
            CheckScope::AxleGroup { first: 3, last: 4 },
            Some(observed(q(30_000), q(0))),
            34_000,
        ),
    ]);
    let report = audit(&input).unwrap();
    assert!(report.constraints.iter().all(|c| c.verdict == Verdict::Compliant));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert!(report.findings.iter().any(|f| f.code == "inconsistent_axle_measurements"));
    input.constraints[2].observation.as_mut().unwrap().value = q(28_000);
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Compliant);

    // Even when the two covering groups agree with gross, an overlapping 2..3 group
    // and an observed first axle can force the fourth axle to be negative.
    input.constraints.push(fixed(
        "first",
        CheckKind::Axle,
        CheckScope::AxleGroup { first: 1, last: 1 },
        Some(observed(q(20_000), q(0))),
        25_000,
    ));
    input.constraints.push(fixed(
        "middle",
        CheckKind::Axle,
        CheckScope::AxleGroup { first: 2, last: 3 },
        Some(observed(q(40_000), q(0))),
        45_000,
    ));
    let report = audit(&input).unwrap();
    assert!(report.constraints.iter().all(|c| c.verdict == Verdict::Compliant));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert!(report.findings.iter().any(|f| f.code == "inconsistent_axle_measurements"));
    input.constraints[4].observation.as_mut().unwrap().value = q(30_000);
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Compliant);
}

#[test]
fn policy_rounding_does_not_overflow_only_to_scale_a_denominator() {
    let receipt = RoundingReceipt {
        input: ratio(1, i128::MAX),
        increment: q(500),
        policy: PolicyRounding::Nearest(TieRule::HalfUp),
        output: q(0),
        residual: ratio(-1, i128::MAX),
        cause: "supplied-large-denominator-regression".into(),
    };
    receipt.verify().unwrap();
}

#[test]
fn unknown_permit_vehicle_is_indeterminate_until_a_known_scope_violation() {
    let mut input = permit_input();
    input.context.vehicle.clear();
    let report = audit(&input).unwrap();
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert_eq!(report.refusal, Some(RefusalCode::LegalLoadExceeded));
    assert_eq!(report.constraints[1].verdict, Verdict::Indeterminate);
    input.context.vehicle = "truck-1".into();
    input.constraints[1].permit.as_mut().unwrap().vehicle.clear();
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Indeterminate);
    input.context.at_micros = 200;
    assert_eq!(audit(&input).unwrap().refusal, Some(RefusalCode::LoadPermitInvalid));
}

fn group_bridge(id: &str, first: u8, last: u8, spacing: Rational, mass: i128) -> Constraint {
    Constraint {
        id: id.into(),
        kind: CheckKind::Bridge,
        scope: CheckScope::AxleGroup { first, last },
        rule: Some(pin()),
        limit: Some(Limit::Bridge(BridgeRule {
            spacing_ft: observed(spacing, q(0)),
            rounding: Some(BridgeRounding { tie: TieRule::HalfUp, table_edition: "supplied-table-1".into() }),
            spacing_convention: Some(SpacingConvention::MeasuredInterval),
        })),
        observation: Some(observed(q(mass), q(0))),
        permit: None,
    }
}

#[test]
fn nested_bridge_spacings_must_describe_one_layout_before_policy_rounding() {
    let mut input = bridge_input(4, q(25), 58_000, 0);
    input.constraints.push(group_bridge("inner", 2, 3, q(30), 20_000));
    let report = audit(&input).unwrap();
    assert!(report.constraints.iter().all(|c| c.verdict == Verdict::Compliant));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert_eq!(report.refusal, Some(RefusalCode::LegalLoadExceeded));
    assert!(report.findings.iter().any(|f| f.code == "inconsistent_axle_spacings"));
    let Some(Limit::Bridge(rule)) = &mut input.constraints[1].limit else { panic!("bridge fixture") };
    rule.spacing_ft.value = q(15);
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Compliant);

    // Both values become 25 ft under this pinned policy. Their unrounded observed layout
    // is still impossible: an inner span cannot exceed the whole vehicle's outer span.
    for (index, spacing) in [(0, ratio(127, 5)), (1, ratio(509, 20))] {
        let Some(Limit::Bridge(rule)) = &mut input.constraints[index].limit else { panic!("bridge fixture") };
        rule.spacing_ft.value = spacing;
        rule.spacing_convention = Some(SpacingConvention::WholeFeetFloor);
    }
    let report = audit(&input).unwrap();
    assert!(report.constraints.iter().all(|c| c.verdict == Verdict::Compliant));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert!(report.findings.iter().any(|f| f.code == "inconsistent_axle_spacings"));
}

#[test]
fn overlapping_bridge_spacings_need_a_jointly_feasible_position_system() {
    let mut input = bridge_input(4, q(25), 58_000, 0);
    // Masses can be [14k,15k,15k,14k]. Every group is individually within its bound.
    input.constraints.extend([
        group_bridge("front-three", 1, 3, q(20), 44_000),
        group_bridge("rear-three", 2, 4, q(20), 44_000),
        group_bridge("middle-two", 2, 3, q(10), 30_000),
    ]);
    // The spans require outer=20+20-10=30 ft, contradicting the observed25 ft.
    let report = audit(&input).unwrap();
    assert!(report.constraints.iter().all(|c| c.verdict == Verdict::Compliant));
    assert!(!report.findings.iter().any(|f| f.code == "inconsistent_axle_measurements"));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert!(report.findings.iter().any(|f| f.code == "inconsistent_axle_spacings"));
    let Some(Limit::Bridge(rule)) = &mut input.constraints[3].limit else { panic!("bridge fixture") };
    rule.spacing_ft.value = q(15);
    // Positions [0,5,20,25] satisfy all four spacing observations.
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Compliant);
}

#[test]
fn repeated_drum_observations_must_have_a_common_load_volume() {
    let mut input = bridge_input(4, q(25), 58_000, 0);
    input.constraints.extend([
        fixed("drum-a", CheckKind::Drum, CheckScope::DrumVolume, Some(observed(q(8), q(0))), 10),
        fixed("drum-b", CheckKind::Drum, CheckScope::DrumVolume, Some(observed(q(9), q(0))), 10),
    ]);
    let report = audit(&input).unwrap();
    assert!(report.constraints.iter().all(|c| c.verdict == Verdict::Compliant));
    assert_eq!(report.verdict, Verdict::Indeterminate);
    assert_eq!(report.refusal, Some(RefusalCode::LegalLoadExceeded));
    assert!(report.findings.iter().any(|f| f.code == "contradictory_drum_observations"));
    input.constraints[1].observation.as_mut().unwrap().uncertainty = q(1);
    input.constraints[2].observation.as_mut().unwrap().uncertainty = q(1);
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Compliant);
    input.constraints.push(fixed(
        "drum-c",
        CheckKind::Drum,
        CheckScope::DrumVolume,
        Some(observed(ratio(15, 2), ratio(1, 4))),
        10,
    ));
    assert_eq!(audit(&input).unwrap().verdict, Verdict::Indeterminate);
}
