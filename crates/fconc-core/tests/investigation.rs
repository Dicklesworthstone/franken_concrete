//! Plan §20.9's bounded Sim investigation, with no-core closure and conditional core/follow-up paths.

use fconc_core::acceptance::{
    AcceptanceError, AcceptanceProtocol, Applicability, Branch, CalculationMode, CoreAssessment, CoreDisposition,
    CoreObservation, Cure, ElementEvidence, FollowUpDisposition, InvestigationNode, InvestigationScope,
    InvestigationStatus, ObligationState, ProtocolSpec, Psi, ScopedDetermination, SeriesKey, SpecimenAssignment,
    SpecimenDisposition, SpecimenPopulation, SpecimenResult, SpecimenRole, SpecimenSize, StrengthInvestigation,
    StrengthTest, StructuralFinding, TestPlan, TestPlanSpec, ValidityFinding,
};
use fconc_core::ids::{
    Claim, ClaimId, Element, ExternalDetermination, GraphEdition, IdMint, Lab, Mix, Project, Protocol, RuleEdition,
    Sample, Specimen, Test,
};
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::exact::Rational;

const DAY_US: i64 = 86_400_000_000;

fn psi(value: &str) -> Psi {
    Psi::new(fconc_core::units::Rational::parse_decimal(value).unwrap().into()).unwrap()
}

fn fixture(mint: &mut IdMint, mean: &str) -> (AcceptanceProtocol, StrengthTest, StrengthInvestigation) {
    let protocol = AcceptanceProtocol::pin(
        ProtocolSpec {
            id: mint.mint::<Protocol>().unwrap(),
            version: 1,
            criterion: mint.mint::<RuleEdition>().unwrap(),
            graph: mint.mint::<GraphEdition>().unwrap(),
            approval: mint.mint::<ExternalDetermination>().unwrap(),
            series: SeriesKey {
                project: mint.mint::<Project>().unwrap(),
                family: mint.mint::<Mix>().unwrap(),
                specified_strength: psi("4000"),
            },
            test_age: Span::from_micros(28 * DAY_US),
            age_tolerance: Span::from_micros(0),
            reporting_lag: Span::from_micros(DAY_US),
            population: SpecimenPopulation {
                size: SpecimenSize::Cyl6x12,
                cure: Cure::StandardCured,
                lab: mint.mint::<Lab>().unwrap(),
                method: mint.mint::<RuleEdition>().unwrap(),
            },
            invalidation_reasons: Vec::new(),
            pinned_at: ConcreteTime::from_micros(0),
        },
        CalculationMode::Sim,
    )
    .unwrap();
    let sampled_at = ConcreteTime::from_micros(1);
    let plan = TestPlan::register(
        &protocol,
        TestPlanSpec {
            test: mint.mint::<Test>().unwrap(),
            sample: mint.mint::<Sample>().unwrap(),
            first_contact_at: sampled_at,
            sampled_at,
            registered_at: sampled_at,
            assignments: (0..2)
                .map(|_| SpecimenAssignment {
                    specimen: mint.mint::<Specimen>().unwrap(),
                    age: protocol.spec().test_age,
                    role: SpecimenRole::Acceptance,
                    population: protocol.spec().population,
                })
                .collect(),
        },
    )
    .unwrap();
    let broken_at = sampled_at.checked_add(protocol.spec().test_age).unwrap();
    let test = plan
        .assemble(
            plan.spec()
                .assignments
                .iter()
                .map(|assignment| SpecimenResult {
                    specimen: assignment.specimen,
                    broken_at,
                    reported_at: broken_at,
                    disposition: SpecimenDisposition::Measured(psi(mean)),
                })
                .collect(),
        )
        .unwrap();
    let case =
        StrengthInvestigation::open(&protocol, &test, mint.mint::<Element>().unwrap(), CalculationMode::Sim).unwrap();
    (protocol, test, case)
}

fn determination(
    mint: &mut IdMint,
    scope: InvestigationScope,
    branch: Branch,
    evidence: Vec<ClaimId>,
) -> ScopedDetermination {
    ScopedDetermination::record(
        mint.mint::<ExternalDetermination>().unwrap(),
        scope,
        branch,
        evidence,
        "Synthetic outside finding; no real authority or engineering verdict.".to_owned(),
    )
    .unwrap()
}

fn reference(mint: &mut IdMint, scope: InvestigationScope, branch: Branch) -> ScopedDetermination {
    let claim = mint.mint::<Claim>().unwrap();
    determination(mint, scope, branch, vec![claim])
}

fn element_record(
    mint: &mut IdMint,
    scope: InvestigationScope,
    branch: Branch,
) -> (ElementEvidence, ScopedDetermination) {
    let claim = mint.mint::<Claim>().unwrap();
    (ElementEvidence { element: scope.element, claim }, determination(mint, scope, branch, vec![claim]))
}

fn confirm(mint: &mut IdMint, case: &mut StrengthInvestigation) {
    let record = reference(mint, case.scope(), Branch::ValidityReview);
    case.record_validity(ValidityFinding::LowStrengthConfirmed, Some(record)).unwrap();
}

fn structural(mint: &mut IdMint, case: &mut StrengthInvestigation, finding: StructuralFinding) {
    let (evidence, record) = element_record(mint, case.scope(), Branch::StructuralCalc);
    case.record_structural(finding, evidence, Some(record)).unwrap();
}

fn cores(mint: &mut IdMint, scope: InvestigationScope, fc: &str, values: [&str; 3]) -> CoreAssessment {
    let cores = values.map(|value| CoreObservation {
        specimen: mint.mint::<Specimen>().unwrap(),
        strength: psi(value),
        evidence: mint.mint::<Claim>().unwrap(),
    });
    CoreAssessment::evaluate(scope, psi(fc), cores, CalculationMode::Sim).unwrap()
}

fn core_record(mint: &mut IdMint, assessment: &CoreAssessment) -> ScopedDetermination {
    determination(
        mint,
        assessment.scope(),
        Branch::Cores,
        assessment.cores().iter().map(|core| core.evidence).collect(),
    )
}

fn node(case: &StrengthInvestigation, branch: Branch) -> InvestigationNode {
    case.nodes().into_iter().find(|node| node.branch() == branch).unwrap()
}

fn refusal<T: std::fmt::Debug>(result: Result<T, AcceptanceError>, number: u16) {
    let error = result.unwrap_err();
    assert_eq!(error.refusal_code().number(), number, "{error}");
    assert_eq!(error.refusal_code().exit(), if number == 871 { 7 } else { 3 }, "{error}");
}

#[test]
fn fx_qc_branch_03_calculation_supported_closure_never_requires_a_core() {
    let mut mint = IdMint::new(501).unwrap();
    let (_, test, mut case) = fixture(&mut mint, "3499");
    let closing = reference(&mut mint, case.scope(), Branch::Closure);
    let initial = case.clone();
    refusal(case.close(Some(closing.clone())), 116);
    assert_eq!(case, initial);

    let validity = reference(&mut mint, case.scope(), Branch::ValidityReview);
    case.record_validity(ValidityFinding::LowStrengthConfirmed, Some(validity.clone())).unwrap();
    refusal(case.close(Some(closing.clone())), 116);
    let (evidence, finding) = element_record(&mut mint, case.scope(), Branch::StructuralCalc);
    case.record_structural(StructuralFinding::AdequacyNotSignificantlyReduced, evidence, Some(finding.clone()))
        .unwrap();
    assert!(matches!(node(&case, Branch::Cores).applicability(), Applicability::Inapplicable { .. }));
    assert!(case.core_assessment().is_none());
    case.skip(Branch::ComparativeNdt).unwrap();
    case.close(Some(closing.clone())).unwrap();
    assert_eq!(case.status(), InvestigationStatus::Closed);
    assert_eq!(case.original_test(), &test);
    assert!(
        case.nodes()
            .iter()
            .filter(|node| node.applicability() == Applicability::Mandatory)
            .all(|node| { node.state() == ObligationState::Resolved && node.determination().is_some() })
    );

    let closed = case.clone();
    case.record_validity(ValidityFinding::LowStrengthConfirmed, Some(validity)).unwrap();
    case.record_structural(StructuralFinding::AdequacyNotSignificantlyReduced, evidence, Some(finding)).unwrap();
    case.close(Some(closing)).unwrap();
    assert_eq!(case, closed);
}

#[test]
fn invalidated_test_is_retained_and_does_not_create_an_element_finding() {
    let mut mint = IdMint::new(502).unwrap();
    let (_, test, mut case) = fixture(&mut mint, "3499");
    let record = reference(&mut mint, case.scope(), Branch::ValidityReview);
    case.record_validity(ValidityFinding::TestInvalidated, Some(record)).unwrap();
    let before = case.clone();
    let (evidence, record) = element_record(&mut mint, case.scope(), Branch::StructuralCalc);
    refusal(case.record_structural(StructuralFinding::AdequacyNotSignificantlyReduced, evidence, Some(record)), 234);
    assert_eq!(case, before);
    let closing = reference(&mut mint, case.scope(), Branch::Closure);
    case.close(Some(closing)).unwrap();
    assert_eq!(case.original_test(), &test);
    assert_eq!(case.original_test().mean(), psi("3499"));
    assert!(case.structural_finding().is_none());
    assert!(case.core_assessment().is_none());
}

#[test]
fn exact_core_boundaries_separate_mean_and_minimum_inequalities() {
    let mut mint = IdMint::new(503).unwrap();
    let (_, _, case) = fixture(&mut mint, "3499");
    for (values, mean_ok, minimum_ok) in [
        (["3000", "3600", "3600"], true, true),
        (["2999.999999999999", "3600.000000000001", "3600"], true, false),
        (["3000", "3599.999999999999", "3600"], false, true),
        (["2999", "2999", "2999"], false, false),
    ] {
        let result = cores(&mut mint, case.scope(), "4000", values);
        assert_eq!(result.mean_threshold(), psi("3400"));
        assert_eq!(result.minimum_threshold(), psi("3000"));
        assert_eq!(result.mean_meets_threshold(), mean_ok);
        assert_eq!(result.minimum_meets_threshold(), minimum_ok);
    }
    let fractional = cores(&mut mint, case.scope(), "4000.01", ["3400.0085"; 3]);
    assert_eq!(fractional.mean_threshold(), psi("3400.0085"));
    assert_eq!(fractional.minimum_threshold(), psi("3000.0075"));
    assert!(fractional.mean_meets_threshold());
    assert!(fractional.minimum_meets_threshold());
    let max = i128::MAX.to_string();
    let wide = cores(&mut mint, case.scope(), "4000", [&max; 3]);
    assert_eq!(wide.mean().value(), Rational::from_integer(i128::MAX));
}

#[test]
fn core_set_has_three_distinct_in_place_observations_and_stays_sim_only() {
    let mut mint = IdMint::new(504).unwrap();
    let (protocol, test, case) = fixture(&mut mint, "3499");
    let valid = cores(&mut mint, case.scope(), "4000", ["3400"; 3]);
    let mut repeated = *valid.cores();
    repeated[2].specimen = repeated[0].specimen;
    refusal(CoreAssessment::evaluate(case.scope(), psi("4000"), repeated, CalculationMode::Sim), 130);
    refusal(CoreAssessment::evaluate(case.scope(), psi("0"), *valid.cores(), CalculationMode::Sim), 130);
    for mode in [CalculationMode::Replay, CalculationMode::Shadow, CalculationMode::Real] {
        refusal(CoreAssessment::evaluate(case.scope(), psi("4000"), *valid.cores(), mode), 401);
        refusal(StrengthInvestigation::open(&protocol, &test, case.scope().element, mode), 401);
    }
}

#[test]
fn an_individual_passing_test_cannot_open_an_investigation_even_if_a_trend_would_fail() {
    let mut mint = IdMint::new(505).unwrap();
    let (protocol, test, case) = fixture(&mut mint, "3499");
    let plan = test.plan();
    let passing = plan
        .assemble(
            test.specimen_results()
                .iter()
                .map(|result| SpecimenResult { disposition: SpecimenDisposition::Measured(psi("3950")), ..*result })
                .collect(),
        )
        .unwrap();
    refusal(StrengthInvestigation::open(&protocol, &passing, case.scope().element, CalculationMode::Sim), 130);
}

#[test]
fn cores_activate_only_after_both_validity_and_the_structural_finding() {
    let mut mint = IdMint::new(506).unwrap();
    let (_, _, mut case) = fixture(&mut mint, "3499");
    let assessment = cores(&mut mint, case.scope(), "4000", ["3400"; 3]);
    let core_determination = core_record(&mut mint, &assessment);
    let (evidence, structural_record) = element_record(&mut mint, case.scope(), Branch::StructuralCalc);
    let before = case.clone();
    refusal(
        case.record_structural(StructuralFinding::SignificantlyReduced, evidence, Some(structural_record.clone())),
        234,
    );
    refusal(
        case.record_cores(assessment.clone(), CoreDisposition::NoFurtherAction, Some(core_determination.clone())),
        234,
    );
    refusal(case.skip(Branch::Cores), 234);
    assert_eq!(case, before);

    confirm(&mut mint, &mut case);
    let confirmed = case.clone();
    refusal(
        case.record_cores(assessment.clone(), CoreDisposition::NoFurtherAction, Some(core_determination.clone())),
        234,
    );
    assert_eq!(case, confirmed);
    case.record_structural(StructuralFinding::SignificantlyReduced, evidence, Some(structural_record)).unwrap();
    assert_eq!(node(&case, Branch::Cores).applicability(), Applicability::Mandatory);
    refusal(case.skip(Branch::Cores), 116);
    let before = case.clone();
    refusal(case.record_cores(assessment.clone(), CoreDisposition::NoFurtherAction, None), 871);
    let closing = reference(&mut mint, case.scope(), Branch::Closure);
    refusal(case.close(Some(closing.clone())), 116);
    assert_eq!(case, before);
    case.record_cores(assessment, CoreDisposition::NoFurtherAction, Some(core_determination)).unwrap();
    assert_eq!(case.status(), InvestigationStatus::Open);
    case.close(Some(closing)).unwrap();
    assert_eq!(case.status(), InvestigationStatus::Closed);
}

#[test]
fn further_tests_and_remediation_are_separate_mandatory_branches_without_discarding_low_cores() {
    let mut mint = IdMint::new(507).unwrap();
    let (_, _, mut case) = fixture(&mut mint, "3499");
    confirm(&mut mint, &mut case);
    structural(&mut mint, &mut case, StructuralFinding::SignificantlyReduced);
    let assessment = cores(&mut mint, case.scope(), "4000", ["2500", "3400", "3600"]);
    let record = core_record(&mut mint, &assessment);
    case.record_cores(assessment.clone(), CoreDisposition::AdditionalTestsRequired, Some(record)).unwrap();
    assert_eq!(node(&case, Branch::AdditionalTests).applicability(), Applicability::Mandatory);
    assert!(matches!(node(&case, Branch::Remediation).applicability(), Applicability::Inapplicable { .. }));
    let closing = reference(&mut mint, case.scope(), Branch::Closure);
    refusal(case.close(Some(closing.clone())), 116);
    refusal(case.skip(Branch::AdditionalTests), 116);
    let (evidence, record) = element_record(&mut mint, case.scope(), Branch::AdditionalTests);
    case.record_additional_tests(FollowUpDisposition::RemediationRequired, evidence, Some(record)).unwrap();
    assert_eq!(node(&case, Branch::Remediation).applicability(), Applicability::Mandatory);
    refusal(case.close(Some(closing.clone())), 116);
    refusal(case.skip(Branch::Remediation), 116);
    let (evidence, record) = element_record(&mut mint, case.scope(), Branch::Remediation);
    case.record_remediation(evidence, Some(record)).unwrap();
    case.close(Some(closing)).unwrap();
    assert_eq!(case.status(), InvestigationStatus::Closed);
    assert_eq!(case.core_assessment(), Some(&assessment));
    assert!(!case.core_assessment().unwrap().minimum_meets_threshold());
}

#[test]
fn authority_dispositions_are_inputs_not_generated_from_core_thresholds() {
    let mut mint = IdMint::new(508).unwrap();
    for disposition in [CoreDisposition::NoFurtherAction, CoreDisposition::RemediationRequired] {
        let (_, _, mut case) = fixture(&mut mint, "3499");
        confirm(&mut mint, &mut case);
        structural(&mut mint, &mut case, StructuralFinding::SignificantlyReduced);
        let assessment = cores(&mut mint, case.scope(), "4000", ["3400"; 3]);
        let record = core_record(&mut mint, &assessment);
        case.record_cores(assessment, disposition, Some(record)).unwrap();
        let closing = reference(&mut mint, case.scope(), Branch::Closure);
        if disposition == CoreDisposition::RemediationRequired {
            refusal(case.close(Some(closing.clone())), 116);
            let (evidence, record) = element_record(&mut mint, case.scope(), Branch::Remediation);
            case.record_remediation(evidence, Some(record)).unwrap();
        }
        case.close(Some(closing)).unwrap();
        assert_eq!(case.status(), InvestigationStatus::Closed);
    }
}

#[test]
fn every_determination_scope_component_is_checked_without_mutation() {
    let mut mint = IdMint::new(509).unwrap();
    let (_, _, mut case) = fixture(&mut mint, "3499");
    let original = case.clone();
    for index in 0..6 {
        let mut scope = case.scope();
        let mut branch = Branch::ValidityReview;
        match index {
            0 => scope.protocol = mint.mint::<Protocol>().unwrap(),
            1 => scope.protocol_version += 1,
            2 => scope.graph = mint.mint::<GraphEdition>().unwrap(),
            3 => scope.test = mint.mint::<Test>().unwrap(),
            4 => scope.element = mint.mint::<Element>().unwrap(),
            _ => branch = Branch::Closure,
        }
        let record = reference(&mut mint, scope, branch);
        refusal(case.record_validity(ValidityFinding::LowStrengthConfirmed, Some(record)), 234);
        assert_eq!(case, original);
    }
    refusal(case.record_validity(ValidityFinding::LowStrengthConfirmed, None), 871);
    assert_eq!(case, original);
}

#[test]
fn determination_needs_rationale_evidence_and_immutable_identity() {
    let mut mint = IdMint::new(510).unwrap();
    let (_, _, mut case) = fixture(&mut mint, "3499");
    let id = mint.mint::<ExternalDetermination>().unwrap();
    let claim = mint.mint::<Claim>().unwrap();
    refusal(ScopedDetermination::record(id, case.scope(), Branch::ValidityReview, vec![], "reason".into()), 871);
    refusal(ScopedDetermination::record(id, case.scope(), Branch::ValidityReview, vec![claim], "  ".into()), 871);
    refusal(
        ScopedDetermination::record(id, case.scope(), Branch::ValidityReview, vec![claim, claim], "reason".into()),
        234,
    );
    let record =
        ScopedDetermination::record(id, case.scope(), Branch::ValidityReview, vec![claim], "retained reason".into())
            .unwrap();
    case.record_validity(ValidityFinding::LowStrengthConfirmed, Some(record.clone())).unwrap();
    let before = case.clone();
    refusal(case.record_validity(ValidityFinding::TestInvalidated, Some(record.clone())), 234);
    let rebound =
        ScopedDetermination::record(id, case.scope(), Branch::StructuralCalc, vec![claim], "retained reason".into())
            .unwrap();
    refusal(
        case.record_structural(
            StructuralFinding::SignificantlyReduced,
            ElementEvidence { element: case.scope().element, claim },
            Some(rebound),
        ),
        234,
    );
    assert_eq!(case, before);
    assert_eq!(node(&case, Branch::ValidityReview).determination(), Some(&record));
}

#[test]
fn element_findings_cannot_borrow_another_element_or_uncited_evidence() {
    let mut mint = IdMint::new(511).unwrap();
    let (_, _, mut case) = fixture(&mut mint, "3499");
    confirm(&mut mint, &mut case);
    let original = case.clone();
    let (mut evidence, record) = element_record(&mut mint, case.scope(), Branch::StructuralCalc);
    evidence.element = mint.mint::<Element>().unwrap();
    refusal(case.record_structural(StructuralFinding::SignificantlyReduced, evidence, Some(record)), 234);
    let (mut evidence, record) = element_record(&mut mint, case.scope(), Branch::StructuralCalc);
    evidence.claim = mint.mint::<Claim>().unwrap();
    refusal(case.record_structural(StructuralFinding::SignificantlyReduced, evidence, Some(record)), 234);
    assert_eq!(case, original);
}

#[test]
fn core_assessment_cannot_change_case_strength_basis_or_reuse_acceptance_specimens() {
    let mut mint = IdMint::new(512).unwrap();
    let (_, _, mut case) = fixture(&mut mint, "3499");
    confirm(&mut mint, &mut case);
    structural(&mut mint, &mut case, StructuralFinding::SignificantlyReduced);
    let original = case.clone();

    let wrong_basis = cores(&mut mint, case.scope(), "4001", ["3400"; 3]);
    let record = core_record(&mut mint, &wrong_basis);
    refusal(case.record_cores(wrong_basis, CoreDisposition::NoFurtherAction, Some(record)), 234);

    let mut other_scope = case.scope();
    other_scope.element = mint.mint::<Element>().unwrap();
    let wrong_scope = cores(&mut mint, other_scope, "4000", ["3400"; 3]);
    let record = determination(
        &mut mint,
        case.scope(),
        Branch::Cores,
        wrong_scope.cores().iter().map(|core| core.evidence).collect(),
    );
    refusal(case.record_cores(wrong_scope, CoreDisposition::NoFurtherAction, Some(record)), 234);

    let correct = cores(&mut mint, case.scope(), "4000", ["3400"; 3]);
    let mut reused = *correct.cores();
    reused[0].specimen = case.original_test().plan().spec().assignments[0].specimen;
    let reused = CoreAssessment::evaluate(case.scope(), psi("4000"), reused, CalculationMode::Sim).unwrap();
    let record = core_record(&mut mint, &reused);
    refusal(case.record_cores(reused, CoreDisposition::NoFurtherAction, Some(record)), 164);

    let record = reference(&mut mint, case.scope(), Branch::Cores);
    refusal(case.record_cores(correct, CoreDisposition::NoFurtherAction, Some(record)), 234);
    assert_eq!(case, original);
}

#[test]
fn optional_ndt_never_satisfies_a_mandatory_calculation_and_cannot_rewrite_skipped_state() {
    let mut mint = IdMint::new(513).unwrap();
    let (_, _, mut case) = fixture(&mut mint, "3499");
    confirm(&mut mint, &mut case);
    let (evidence, record) = element_record(&mut mint, case.scope(), Branch::ComparativeNdt);
    case.record_comparative_ndt(evidence, Some(record)).unwrap();
    refusal(case.skip(Branch::ComparativeNdt), 116);
    let closing = reference(&mut mint, case.scope(), Branch::Closure);
    refusal(case.close(Some(closing)), 116);

    let (_, _, mut skipped) = fixture(&mut mint, "3499");
    confirm(&mut mint, &mut skipped);
    skipped.skip(Branch::ComparativeNdt).unwrap();
    skipped.skip(Branch::ComparativeNdt).unwrap();
    assert_eq!(node(&skipped, Branch::ComparativeNdt).state(), ObligationState::Skipped);
    let before = skipped.clone();
    let (evidence, record) = element_record(&mut mint, skipped.scope(), Branch::ComparativeNdt);
    refusal(skipped.record_comparative_ndt(evidence, Some(record)), 234);
    assert_eq!(skipped, before);
}

#[test]
fn twenty_planted_mandatory_skips_and_missing_determinations_fail_atomically() {
    for namespace in 600..620 {
        let mut mint = IdMint::new(namespace).unwrap();
        let (_, _, mut case) = fixture(&mut mint, "3499");
        let initial = case.clone();
        refusal(case.skip(Branch::ValidityReview), 116);
        refusal(case.record_validity(ValidityFinding::LowStrengthConfirmed, None), 871);
        assert_eq!(case, initial);
        confirm(&mut mint, &mut case);
        let confirmed = case.clone();
        refusal(case.skip(Branch::StructuralCalc), 116);
        let (evidence, _) = element_record(&mut mint, case.scope(), Branch::StructuralCalc);
        refusal(case.record_structural(StructuralFinding::SignificantlyReduced, evidence, None), 871);
        assert_eq!(case, confirmed);
    }
}

#[test]
fn conflicting_replacements_and_new_actions_after_closure_leave_history_unchanged() {
    let mut mint = IdMint::new(514).unwrap();
    let (_, _, mut case) = fixture(&mut mint, "3499");
    confirm(&mut mint, &mut case);
    structural(&mut mint, &mut case, StructuralFinding::SignificantlyReduced);
    let assessment = cores(&mut mint, case.scope(), "4000", ["3400"; 3]);
    let record = core_record(&mut mint, &assessment);
    case.record_cores(assessment.clone(), CoreDisposition::NoFurtherAction, Some(record.clone())).unwrap();
    let closing = reference(&mut mint, case.scope(), Branch::Closure);
    case.close(Some(closing)).unwrap();
    let original = case.clone();
    case.record_cores(assessment.clone(), CoreDisposition::NoFurtherAction, Some(record.clone())).unwrap();
    refusal(case.record_cores(assessment, CoreDisposition::RemediationRequired, Some(record)), 234);
    let (evidence, record) = element_record(&mut mint, case.scope(), Branch::ComparativeNdt);
    refusal(case.record_comparative_ndt(evidence, Some(record)), 234);
    refusal(case.skip(Branch::ComparativeNdt), 234);
    let closing = reference(&mut mint, case.scope(), Branch::Closure);
    refusal(case.close(Some(closing)), 234);
    assert_eq!(case, original);
}

#[test]
fn additional_testing_can_close_without_automatic_remediation() {
    let mut mint = IdMint::new(515).unwrap();
    let (_, _, mut case) = fixture(&mut mint, "3499");
    confirm(&mut mint, &mut case);
    structural(&mut mint, &mut case, StructuralFinding::SignificantlyReduced);
    let assessment = cores(&mut mint, case.scope(), "4000", ["2500", "3500", "3500"]);
    let record = core_record(&mut mint, &assessment);
    case.record_cores(assessment, CoreDisposition::AdditionalTestsRequired, Some(record)).unwrap();
    let (evidence, record) = element_record(&mut mint, case.scope(), Branch::AdditionalTests);
    case.record_additional_tests(FollowUpDisposition::NoFurtherAction, evidence, Some(record)).unwrap();
    assert!(matches!(node(&case, Branch::Remediation).applicability(), Applicability::Inapplicable { .. }));
    let closing = reference(&mut mint, case.scope(), Branch::Closure);
    case.close(Some(closing)).unwrap();
    assert_eq!(case.status(), InvestigationStatus::Closed);
}
