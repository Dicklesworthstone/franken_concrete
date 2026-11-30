//! Known answers and attacks for M0 toy acceptance arithmetic; these tests do not close the whole plan gates.

use fconc_core::acceptance::*;
use fconc_core::ids::*;
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::exact::Rational;

fn ratio(num: i128, den: i128) -> Rational {
    Rational::new(num, den).unwrap()
}
fn psi(value: i128) -> Psi {
    Psi::from_integer(value).unwrap()
}
fn day(value: i64) -> ConcreteTime {
    ConcreteTime::from_micros(Span::from_days(value).unwrap().micros())
}
fn refusal<T: std::fmt::Debug>(result: Result<T, AcceptanceError>, code: u16) {
    let error = result.expect_err("input should be refused");
    assert_eq!(error.refusal_code().number(), code, "{error}");
    assert_eq!(error.refusal_code().exit(), if code == 871 { 7 } else { 3 });
}
fn basis(mint: &mut IdMint, s: i128, n: u16) -> FcrBasis {
    FcrBasis::documented(mint.mint::<RuleEdition>().unwrap(), psi(s), n, mint.mint::<Claim>().unwrap()).unwrap()
}
fn protocol(mint: &mut IdMint, fc: i128, age: i64, size: SpecimenSize) -> AcceptanceProtocol {
    AcceptanceProtocol::pin(
        ProtocolSpec {
            id: mint.mint::<Protocol>().unwrap(),
            version: 1,
            criterion: mint.mint::<RuleEdition>().unwrap(),
            graph: mint.mint::<GraphEdition>().unwrap(),
            approval: mint.mint::<ExternalDetermination>().unwrap(),
            series: SeriesKey {
                project: mint.mint::<Project>().unwrap(),
                family: mint.mint::<Mix>().unwrap(),
                specified_strength: psi(fc),
            },
            test_age: Span::from_days(age).unwrap(),
            age_tolerance: Span::from_micros(0),
            reporting_lag: Span::from_days(2).unwrap(),
            population: SpecimenPopulation {
                size,
                cure: Cure::StandardCured,
                lab: mint.mint::<Lab>().unwrap(),
                method: mint.mint::<RuleEdition>().unwrap(),
            },
            invalidation_reasons: vec![InvalidationReason::DamagedSpecimen],
            pinned_at: day(0),
        },
        CalculationMode::Sim,
    )
    .unwrap()
}
fn plan_spec(mint: &mut IdMint, protocol: &AcceptanceProtocol, sampled: i64, count: usize) -> TestPlanSpec {
    TestPlanSpec {
        test: mint.mint::<Test>().unwrap(),
        sample: mint.mint::<Sample>().unwrap(),
        first_contact_at: day(sampled),
        sampled_at: day(sampled),
        registered_at: day(sampled),
        assignments: (0..count)
            .map(|_| SpecimenAssignment {
                specimen: mint.mint::<Specimen>().unwrap(),
                age: protocol.spec().test_age,
                role: SpecimenRole::Acceptance,
                population: protocol.spec().population,
            })
            .collect(),
    }
}
fn results(plan: &TestPlan, values: &[i128]) -> Vec<SpecimenResult> {
    plan.spec()
        .assignments
        .iter()
        .zip(values)
        .map(|(assignment, value)| {
            let broken_at = plan.spec().first_contact_at.checked_add(assignment.age).unwrap();
            SpecimenResult {
                specimen: assignment.specimen,
                broken_at,
                reported_at: broken_at.checked_add(Span::from_days(2).unwrap()).unwrap(),
                disposition: SpecimenDisposition::Measured(psi(*value)),
            }
        })
        .collect()
}
fn test(mint: &mut IdMint, protocol: &AcceptanceProtocol, sampled: i64, values: &[i128]) -> StrengthTest {
    let plan = TestPlan::register(protocol, plan_spec(mint, protocol, sampled, values.len())).unwrap();
    plan.assemble(results(&plan, values)).unwrap()
}

#[test]
fn fcr_exact_known_answers_cover_both_strength_ranges() {
    let mut mint = IdMint::new(40).unwrap();
    for (fc, s, expected, branch) in [
        (4_000, 412, ratio(455_208, 100), FcrBranch::ThreeTestAverage),
        (4_000, 512, ratio(469_296, 100), FcrBranch::IndividualTest),
        (4_000, 700, ratio(5_131, 1), FcrBranch::IndividualTest),
        (6_000, 512, ratio(668_608, 100), FcrBranch::ThreeTestAverage),
        (6_000, 700, ratio(7_031, 1), FcrBranch::IndividualTest),
    ] {
        let basis = basis(&mut mint, s, 30);
        let result = required_average_strength(psi(fc), basis, CalculationMode::Sim).unwrap();
        assert_eq!(result.required_average().value(), expected);
        assert_eq!(result.margin().value(), expected.checked_sub(ratio(fc, 1)).unwrap());
        assert_eq!(result.branch(), branch);
        assert_eq!(result.basis(), basis);
        assert_eq!(result.maturity(), "ToyFixture");
        assert_eq!(result.source_status(), "FACT[U]");
        assert!(result.source().contains("OPEN-QUAL-3"));
    }
}

#[test]
fn snell_seven_rows_are_exact_before_display_rounding() {
    let mut mint = IdMint::new(41).unwrap();
    for (s, num, den) in [
        (350, 4_469, 1),
        (450, 4_603, 1),
        (550, 9_563, 2),
        (650, 10_029, 2),
        (750, 10_495, 2),
        (1_200, 6_296, 1),
        (1_500, 6_995, 1),
    ] {
        let result = required_average_strength(psi(4_000), basis(&mut mint, s, 30), CalculationMode::Sim).unwrap();
        assert_eq!(result.required_average().value(), ratio(num, den));
    }
}

#[test]
fn only_registered_sample_size_factors_are_used() {
    let mut mint = IdMint::new(42).unwrap();
    for (n, factor) in [(15, 116), (20, 108), (25, 103), (30, 100), (31, 100), (u16::MAX, 100)] {
        let result = required_average_strength(psi(4_000), basis(&mut mint, 400, n), CalculationMode::Sim).unwrap();
        assert_eq!(result.sample_factor(), Some(ratio(factor, 100)));
    }
    for n in [0, 14, 16, 19, 21, 24, 26, 29] {
        refusal(
            FcrBasis::documented(mint.mint::<RuleEdition>().unwrap(), psi(400), n, mint.mint::<Claim>().unwrap()),
            115,
        );
    }
}

#[test]
fn no_record_is_explicit_and_has_exact_boundary_behavior() {
    let mut mint = IdMint::new(43).unwrap();
    let basis = FcrBasis::no_record(mint.mint::<RuleEdition>().unwrap());
    for (fc, num, den) in
        [(2_999, 3_999, 1), (3_000, 4_200, 1), (5_000, 6_200, 1), (5_001, 62_011, 10), (6_000, 7_300, 1)]
    {
        let result = required_average_strength(psi(fc), basis, CalculationMode::Sim).unwrap();
        assert_eq!(result.required_average().value(), ratio(num, den));
        assert_eq!(result.branch(), FcrBranch::NoRecord);
        assert_eq!(result.sample_factor(), None);
    }
}

#[test]
fn unverified_toy_rules_refuse_observed_or_real_modes() {
    let mut mint = IdMint::new(44).unwrap();
    let documented = basis(&mut mint, 412, 30);
    let no_record = FcrBasis::no_record(mint.mint::<RuleEdition>().unwrap());
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    for mode in [CalculationMode::Replay, CalculationMode::Shadow, CalculationMode::Real] {
        refusal(required_average_strength(psi(4_000), documented, mode), 401);
        refusal(required_average_strength(psi(4_000), no_record, mode), 401);
        refusal(AcceptanceProtocol::pin(protocol.spec().clone(), mode), 401);
    }
}

#[test]
fn twenty_below_floor_controls_refuse_and_equality_is_admitted() {
    let mut mint = IdMint::new(45).unwrap();
    for i in 0..20 {
        let result =
            required_average_strength(psi(4_000), basis(&mut mint, 400 + i, 30), CalculationMode::Sim).unwrap();
        let below = Psi::new(result.required_average().value().checked_sub(ratio(1, 1_000)).unwrap()).unwrap();
        refusal(result.check_target(below), 131);
        result.check_target(result.required_average()).unwrap();
    }
}

#[test]
fn invalid_signs_and_overflow_do_not_produce_valid_strengths() {
    let mut mint = IdMint::new(46).unwrap();
    refusal(Psi::from_integer(-1), 130);
    refusal(required_average_strength(psi(0), basis(&mut mint, 400, 30), CalculationMode::Sim), 130);
    refusal(required_average_strength(psi(i128::MAX), basis(&mut mint, i128::MAX, 30), CalculationMode::Sim), 172);
    let result = required_average_strength(psi(100), basis(&mut mint, 0, 30), CalculationMode::Sim).unwrap();
    assert_eq!(result.individual_test_branch(), Some(ratio(-400, 1)), "a mathematical bound is never clamped");
    assert_eq!(result.required_average(), psi(100));
}

#[test]
fn individual_boundaries_are_inclusive_in_both_ranges() {
    let mut mint = IdMint::new(47).unwrap();
    for (fc, accepted, deficient) in [(4_000, 3_500, 3_499), (5_000, 4_500, 4_499), (6_000, 5_400, 5_399)] {
        let protocol = protocol(&mut mint, fc, 28, SpecimenSize::Cyl6x12);
        let tests = [test(&mut mint, &protocol, 1, &[accepted; 2]), test(&mut mint, &protocol, 2, &[deficient; 2])];
        let output = evaluate_criterion(&protocol, &tests).unwrap();
        assert!(output[0].single_ok);
        assert!(output[0].triggers.is_empty());
        assert!(!output[1].single_ok);
        assert_eq!(output[1].triggers, [QualityTrigger::IndividualTestDeficiency { test: tests[1].id() }]);
    }
}

#[test]
fn low_trend_requests_process_correction_without_investigation_or_cores() {
    let mut mint = IdMint::new(48).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    let tests: Vec<_> = (1..=4).map(|sampled| test(&mut mint, &protocol, sampled, &[3_950; 2])).collect();
    let output = evaluate_criterion(&protocol, &tests).unwrap();
    assert!(output.iter().all(|result| result.single_ok));
    assert_eq!(output[0].running_avg3, None);
    assert_eq!(output[1].avg_ok, None);
    for result in &output[2..] {
        assert_eq!(result.running_avg3, Some(psi(3_950)));
        assert_eq!(result.avg_ok, Some(false));
        assert_eq!(result.triggers.len(), 1);
        assert!(matches!(result.triggers[0], QualityTrigger::StrengthTrendNonconformance { .. }));
        assert_eq!(result.obligations.len(), 1);
        assert_eq!(result.obligations[0].branch(), Branch::ProcessCorrection);
    }
    let episodes = trend_episodes(&output);
    assert_eq!(episodes.len(), 1);
    assert_eq!(episodes[0].tests().len(), 4);
    assert_eq!(episodes[0].windows().len(), 2);
    let mut reverse = output.clone();
    reverse.reverse();
    reverse.extend(output);
    assert_eq!(trend_episodes(&reverse), episodes);
}

#[test]
fn individual_and_trend_failures_keep_separate_triggers() {
    let mut mint = IdMint::new(49).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    let tests = [
        test(&mut mint, &protocol, 1, &[3_500; 2]),
        test(&mut mint, &protocol, 2, &[3_500; 2]),
        test(&mut mint, &protocol, 3, &[3_499; 2]),
    ];
    let output = evaluate_criterion(&protocol, &tests).unwrap();
    assert_eq!(output[2].triggers.len(), 2);
    assert!(matches!(output[2].triggers[0], QualityTrigger::IndividualTestDeficiency { .. }));
    assert!(matches!(output[2].triggers[1], QualityTrigger::StrengthTrendNonconformance { .. }));
    assert!(output[2].obligations.iter().any(|node| node.branch() == Branch::ValidityReview));
}

#[test]
fn four_by_eight_pair_refuses_and_three_valid_results_keep_the_exact_mean() {
    let mut mint = IdMint::new(50).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl4x8);
    refusal(TestPlan::register(&protocol, plan_spec(&mut mint, &protocol, 1, 2)), 130);
    let test = test(&mut mint, &protocol, 2, &[4_000, 4_001, 4_001]);
    assert_eq!(test.mean().value(), ratio(12_002, 3));
}

#[test]
fn mixed_measurands_labs_and_assignment_ages_refuse() {
    let mut mint = IdMint::new(51).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    let spec = plan_spec(&mut mint, &protocol, 1, 3);
    let mut bad = spec.clone();
    bad.assignments[0].population.size = SpecimenSize::Cyl4x8;
    refusal(TestPlan::register(&protocol, bad), 164);
    let mut bad = spec.clone();
    bad.assignments[0].population.cure = Cure::FieldCured;
    refusal(TestPlan::register(&protocol, bad), 164);
    let mut bad = spec.clone();
    bad.assignments[0].population.lab = mint.mint::<Lab>().unwrap();
    refusal(TestPlan::register(&protocol, bad), 117);
    let mut bad = spec;
    bad.assignments[0].age = Span::from_days(7).unwrap();
    refusal(TestPlan::register(&protocol, bad), 132);
}

#[test]
fn all_valid_results_count_and_omissions_duplicates_or_substitutions_refuse() {
    let mut mint = IdMint::new(52).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    let plan = TestPlan::register(&protocol, plan_spec(&mut mint, &protocol, 1, 4)).unwrap();
    let records = results(&plan, &[3_000, 4_000, 4_000, 4_000]);
    assert_eq!(plan.assemble(records.clone()).unwrap().mean(), psi(3_750));
    refusal(plan.assemble(records[1..].to_vec()), 106);
    let mut duplicate = records.clone();
    duplicate.push(records[0]);
    refusal(plan.assemble(duplicate), 106);
    let mut substitute = records;
    substitute[0].specimen = mint.mint::<Specimen>().unwrap();
    refusal(plan.assemble(substitute), 106);
}

#[test]
fn documented_invalidation_is_retained_and_requires_a_registered_reason() {
    let mut mint = IdMint::new(53).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    let plan = TestPlan::register(&protocol, plan_spec(&mut mint, &protocol, 1, 3)).unwrap();
    let mut records = results(&plan, &[3_000, 4_000, 4_000]);
    let invalidation = InvalidationRecord {
        specimen: records[0].specimen,
        protocol: protocol.spec().id,
        reason: InvalidationReason::DamagedSpecimen,
        evidence: mint.mint::<Claim>().unwrap(),
        determination: mint.mint::<ExternalDetermination>().unwrap(),
    };
    records[0].disposition = SpecimenDisposition::Invalidated(invalidation);
    let assembled = plan.assemble(records.clone()).unwrap();
    assert_eq!(assembled.mean(), psi(4_000));
    assert_eq!(assembled.specimen_results().len(), 3);
    assert_eq!(assembled.specimen_results()[0].disposition, records[0].disposition);
    records[0].disposition = SpecimenDisposition::Invalidated(InvalidationRecord {
        reason: InvalidationReason::ProcedureDeviation,
        ..invalidation
    });
    refusal(plan.assemble(records), 106);
}

#[test]
fn elapsed_age_uses_first_contact_and_cannot_substitute_twenty_eight_for_fifty_six_days() {
    let mut mint = IdMint::new(54).unwrap();
    let protocol = protocol(&mut mint, 4_000, 56, SpecimenSize::Cyl6x12);
    let plan = TestPlan::register(&protocol, plan_spec(&mut mint, &protocol, 1, 2)).unwrap();
    let mut records = results(&plan, &[4_000; 2]);
    for record in &mut records {
        record.broken_at = day(29);
        record.reported_at = day(31);
    }
    refusal(plan.assemble(records), 132);
    let mut spec = plan_spec(&mut mint, &protocol, 2, 2);
    spec.first_contact_at = day(1);
    let plan = TestPlan::register(&protocol, spec).unwrap();
    let mut records = results(&plan, &[4_000; 2]);
    for record in &mut records {
        record.broken_at = day(58);
        record.reported_at = day(60);
    }
    refusal(plan.assemble(records), 132);
}

#[test]
fn late_reports_enter_sample_order_not_favourable_arrival_order() {
    let mut mint = IdMint::new(55).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    let tests = [
        test(&mut mint, &protocol, 1, &[3_900; 2]),
        test(&mut mint, &protocol, 2, &[3_900; 2]),
        test(&mut mint, &protocol, 3, &[3_900; 2]),
        test(&mut mint, &protocol, 4, &[4_500; 2]),
    ];
    let expected = evaluate_criterion(&protocol, &tests).unwrap();
    let arrival = [tests[3].clone(), tests[1].clone(), tests[0].clone(), tests[2].clone()];
    assert_eq!(evaluate_criterion(&protocol, &arrival).unwrap(), expected);
    assert_eq!(expected[2].avg_ok, Some(false));
    assert_eq!(expected[3].avg_ok, Some(true));
}

#[test]
fn repinning_or_pooling_cannot_erase_an_existing_low_result() {
    let mut mint = IdMint::new(56).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    let original = test(&mut mint, &protocol, 1, &[3_499; 2]);
    let mut changed = protocol.spec().clone();
    changed.version += 1;
    changed.test_age = Span::from_days(56).unwrap();
    changed.pinned_at = day(35);
    let changed = AcceptanceProtocol::pin(changed, CalculationMode::Sim).unwrap();
    refusal(evaluate_criterion(&changed, std::slice::from_ref(&original)), 860);
    let mut changed = protocol.spec().clone();
    changed.series.project = mint.mint::<Project>().unwrap();
    let changed = AcceptanceProtocol::pin(changed, CalculationMode::Sim).unwrap();
    refusal(evaluate_criterion(&changed, std::slice::from_ref(&original)), 864);
    refusal(evaluate_criterion(&protocol, &[original.clone(), original]), 864);
}

#[test]
fn post_hoc_assignment_and_reversed_report_chronology_refuse() {
    let mut mint = IdMint::new(57).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    let mut spec = plan_spec(&mut mint, &protocol, 1, 2);
    spec.registered_at = day(30);
    refusal(TestPlan::register(&protocol, spec), 106);
    let plan = TestPlan::register(&protocol, plan_spec(&mut mint, &protocol, 2, 2)).unwrap();
    let mut records = results(&plan, &[4_000; 2]);
    records[0].reported_at = day(20);
    refusal(plan.assemble(records), 130);
}

#[test]
fn report_horizon_covers_all_protocol_ages_and_refuses_time_overflow() {
    let mut mint = IdMint::new(58).unwrap();
    for age in [7, 28, 56, 90] {
        let protocol = protocol(&mut mint, 4_000, age, SpecimenSize::Cyl6x12);
        assert_eq!(protocol.report_horizon(day(100), day(100)).unwrap(), day(102 + age));
        assert_eq!(protocol.report_horizon(day(1), day(200)).unwrap(), day(200));
        refusal(protocol.report_horizon(ConcreteTime::from_micros(i64::MAX), day(100)), 169);
    }
}

#[test]
fn mandatory_steps_require_scope_and_never_force_automatic_cores() {
    let mut mint = IdMint::new(59).unwrap();
    let protocol = mint.mint::<Protocol>().unwrap();
    let test = mint.mint::<Test>().unwrap();
    let mut nodes = initial_obligations(protocol, &QualityTrigger::IndividualTestDeficiency { test });
    let validity = nodes.iter_mut().find(|node| node.branch() == Branch::ValidityReview).unwrap();
    refusal(validity.skip(), 116);
    refusal(validity.resolve(None), 871);
    let mut determination = RecordedDeterminationRef {
        record: mint.mint::<ExternalDetermination>().unwrap(),
        protocol,
        branch: Branch::StructuralCalc,
    };
    refusal(validity.resolve(Some(determination)), 234);
    determination.branch = Branch::ValidityReview;
    validity.resolve(Some(determination)).unwrap();
    validity.resolve(Some(determination)).unwrap();
    assert_eq!(validity.state(), ObligationState::Resolved);
    assert_eq!(validity.determination(), Some(determination));
    let structural = nodes.iter_mut().find(|node| node.branch() == Branch::StructuralCalc).unwrap();
    structural
        .resolve(Some(RecordedDeterminationRef {
            record: mint.mint::<ExternalDetermination>().unwrap(),
            protocol,
            branch: Branch::StructuralCalc,
        }))
        .unwrap();
    let cores = nodes.iter_mut().find(|node| node.branch() == Branch::Cores).unwrap();
    assert!(matches!(cores.applicability(), Applicability::Inapplicable { .. }));
    cores.skip().unwrap();
    assert_eq!(cores.state(), ObligationState::Skipped);
}

#[test]
fn exact_means_of_identical_maximum_values_do_not_overflow() {
    let mut mint = IdMint::new(60).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl4x8);
    let tests = [
        test(&mut mint, &protocol, 1, &[i128::MAX; 3]),
        test(&mut mint, &protocol, 2, &[i128::MAX; 3]),
        test(&mut mint, &protocol, 3, &[i128::MAX; 3]),
    ];
    assert_eq!(tests[0].mean(), psi(i128::MAX));
    assert_eq!(evaluate_criterion(&protocol, &tests).unwrap()[2].running_avg3, Some(psi(i128::MAX)));
}

#[test]
fn a_specimen_cannot_be_reused_between_distinct_tests_or_samples() {
    let mut mint = IdMint::new(61).unwrap();
    let protocol = protocol(&mut mint, 4_000, 28, SpecimenSize::Cyl6x12);
    let first = test(&mut mint, &protocol, 1, &[4_000; 2]);
    let mut reused = plan_spec(&mut mint, &protocol, 2, 2);
    reused.assignments[0].specimen = first.plan().spec().assignments[0].specimen;
    let plan = TestPlan::register(&protocol, reused).unwrap();
    let second = plan.assemble(results(&plan, &[4_000; 2])).unwrap();
    refusal(evaluate_criterion(&protocol, &[first, second]), 106);
}
