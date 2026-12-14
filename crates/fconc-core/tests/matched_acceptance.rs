//! Known answers and scope attacks for the bounded supplied-Sim documented-floor comparison.

use fconc_core::acceptance::*;
use fconc_core::ids::*;
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::exact::Rational;

fn r(num: i128, den: i128) -> Rational {
    Rational::new(num, den).unwrap()
}

fn psi(value: i128) -> Psi {
    Psi::from_integer(value).unwrap()
}

fn fixture() -> (IdMint, AcceptanceMix, AcceptanceMix, CementResponseAssumption) {
    let mut ids = IdMint::new(732).unwrap();
    let scope = AcceptanceComparisonScope {
        project: ids.mint::<Project>().unwrap(),
        family: ids.mint::<Mix>().unwrap(),
        protocol: ids.mint::<Protocol>().unwrap(),
        protocol_version: 1,
        criterion: ids.mint::<RuleEdition>().unwrap(),
        fcr_rule: ids.mint::<RuleEdition>().unwrap(),
        specified_strength: psi(4000),
        test_age: Span::from_days(28).unwrap(),
        age_tolerance: Span::ZERO,
        population: SpecimenPopulation {
            size: SpecimenSize::Cyl6x12,
            cure: Cure::StandardCured,
            lab: ids.mint::<Lab>().unwrap(),
            method: ids.mint::<RuleEdition>().unwrap(),
        },
        sampling_point: "truck-discharge".into(),
        support: ComparisonSupport {
            population: "supplied-common-population".into(),
            start: ConcreteTime::EPOCH,
            end: ConcreteTime::from_micros(Span::from_days(365).unwrap().micros()),
        },
    };
    let reference = AcceptanceMix {
        mix: ids.mint::<Mix>().unwrap(),
        version: MixVersionId::from_canonical_body(b"reference-fixture"),
        scope: scope.clone(),
        dispersion: FcrBasis::documented(scope.fcr_rule, psi(512), 30, ids.mint::<Claim>().unwrap()).unwrap(),
    };
    let candidate = AcceptanceMix {
        mix: ids.mint::<Mix>().unwrap(),
        version: MixVersionId::from_canonical_body(b"candidate-fixture"),
        scope: scope.clone(),
        dispersion: FcrBasis::documented(scope.fcr_rule, psi(412), 30, ids.mint::<Claim>().unwrap()).unwrap(),
    };
    let response = CementResponseAssumption {
        psi_per_lb_per_yd3: r(8, 1),
        evidence: ids.mint::<Claim>().unwrap(),
        price: Some(NominalCementPrice { usd_per_lb: r(77, 1000), year: 2026, evidence: ids.mint::<Claim>().unwrap() }),
    };
    (ids, reference, candidate, response)
}

fn compare(
    reference: &AcceptanceMix,
    candidate: &AcceptanceMix,
) -> Result<MatchedAcceptanceComparison, AcceptanceError> {
    compare_at_acceptance(reference, candidate, ComparisonAt::Acceptance, None, CalculationMode::Sim)
}

fn refused(result: Result<MatchedAcceptanceComparison, AcceptanceError>, code: u16) {
    assert_eq!(result.unwrap_err().refusal_code().number(), code);
}

#[test]
fn known_answer_preserves_branch_switch_exact_floors_and_supplied_equivalents() {
    let (_, reference, candidate, response) = fixture();
    let result =
        compare_at_acceptance(&reference, &candidate, ComparisonAt::Acceptance, Some(response), CalculationMode::Sim)
            .unwrap();
    assert_eq!(result.scope(), &reference.scope);
    assert_eq!(result.reference().required_average().value(), r(469296, 100));
    assert_eq!(result.candidate().required_average().value(), r(455208, 100));
    assert_eq!(result.reference().margin().value(), r(69296, 100));
    assert_eq!(result.candidate().margin().value(), r(55208, 100));
    assert_eq!(result.reference().branch(), FcrBranch::IndividualTest);
    assert_eq!(result.candidate().branch(), FcrBranch::ThreeTestAverage);
    assert_eq!(result.reference().three_test_average_branch(), Some(r(468608, 100)));
    assert_eq!(result.candidate().individual_test_branch(), Some(r(445996, 100)));
    assert_eq!(result.required_average_reduction_psi(), r(14088, 100));
    let equivalent = result.cement().unwrap();
    assert_eq!(equivalent.assumption(), response);
    assert_eq!(equivalent.reduction_lb_per_yd3(), r(1761, 100));
    assert_eq!(equivalent.reduction_usd_per_yd3(), Some(r(135597, 100000)));
}

#[test]
fn reversal_retains_signed_increases_and_missing_assumptions_stay_absent() {
    let (_, reference, candidate, mut response) = fixture();
    let forward = compare(&reference, &candidate).unwrap();
    assert_eq!(forward.cement(), None);
    response.price = None;
    let reverse =
        compare_at_acceptance(&candidate, &reference, ComparisonAt::Acceptance, Some(response), CalculationMode::Sim)
            .unwrap();
    assert_eq!(reverse.required_average_reduction_psi(), r(-14088, 100));
    assert_eq!(reverse.cement().unwrap().reduction_lb_per_yd3(), r(-1761, 100));
    assert_eq!(reverse.cement().unwrap().reduction_usd_per_yd3(), None);
    assert_eq!(compare(&reference, &reference).unwrap().required_average_reduction_psi(), r(0, 1));
}

#[test]
fn each_side_uses_its_own_documented_count_and_never_interpolates_factors() {
    let (mut ids, reference, mut candidate, _) = fixture();
    candidate.dispersion =
        FcrBasis::documented(candidate.scope.fcr_rule, psi(412), 15, ids.mint::<Claim>().unwrap()).unwrap();
    let result = compare(&reference, &candidate).unwrap();
    assert_eq!(result.reference().sample_factor(), Some(r(1, 1)));
    assert_eq!(result.candidate().sample_factor(), Some(r(116, 100)));
    assert_eq!(result.candidate().required_average().value(), r(46404128, 10000));
    assert_eq!(result.required_average_reduction_psi(), r(525472, 10000));
    assert_eq!(
        FcrBasis::documented(candidate.scope.fcr_rule, psi(412), 16, ids.mint::<Claim>().unwrap())
            .unwrap_err()
            .refusal_code()
            .number(),
        115,
    );
}

#[test]
fn all_scope_dimensions_are_checked_before_a_delta_is_returned() {
    let (mut ids, reference, candidate, _) = fixture();
    for dimension in 0..16 {
        let mut altered = candidate.clone();
        match dimension {
            0 => altered.scope.project = ids.mint::<Project>().unwrap(),
            1 => altered.scope.family = ids.mint::<Mix>().unwrap(),
            2 => altered.scope.protocol = ids.mint::<Protocol>().unwrap(),
            3 => altered.scope.protocol_version = 2,
            4 => altered.scope.criterion = ids.mint::<RuleEdition>().unwrap(),
            5 => altered.scope.fcr_rule = ids.mint::<RuleEdition>().unwrap(),
            6 => altered.scope.specified_strength = psi(5000),
            7 => altered.scope.test_age = Span::from_days(56).unwrap(),
            8 => altered.scope.age_tolerance = Span::from_days(1).unwrap(),
            9 => altered.scope.population.size = SpecimenSize::Cyl4x8,
            10 => altered.scope.population.cure = Cure::FieldCured,
            11 => altered.scope.population.lab = ids.mint::<Lab>().unwrap(),
            12 => altered.scope.population.method = ids.mint::<RuleEdition>().unwrap(),
            13 => altered.scope.sampling_point = "plant".into(),
            14 => altered.scope.support.population = "another-population".into(),
            15 => altered.scope.support.end = ConcreteTime::from_micros(1),
            _ => unreachable!(),
        }
        refused(compare(&reference, &altered), 111);
    }
}

#[test]
fn twenty_mean_only_requests_refuse_and_no_record_is_never_substituted() {
    let (mut ids, reference, mut candidate, _) = fixture();
    for sd in 400..420 {
        candidate.dispersion =
            FcrBasis::documented(candidate.scope.fcr_rule, psi(sd), 30, ids.mint::<Claim>().unwrap()).unwrap();
        refused(
            compare_at_acceptance(&reference, &candidate, ComparisonAt::MeanStrength, None, CalculationMode::Sim),
            111,
        );
    }
    candidate.dispersion = FcrBasis::no_record(candidate.scope.fcr_rule);
    refused(compare(&reference, &candidate), 111);
}

#[test]
fn conflicting_reuse_of_a_record_or_fcr_rule_is_not_independent_documentation() {
    let (mut ids, reference, mut candidate, _) = fixture();
    let FcrRecord::Documented { record, .. } = reference.dispersion.record() else { unreachable!() };
    candidate.dispersion = FcrBasis::documented(candidate.scope.fcr_rule, psi(412), 30, record).unwrap();
    refused(compare(&reference, &candidate), 111);
    candidate.dispersion = FcrBasis::documented(candidate.scope.fcr_rule, psi(512), 15, record).unwrap();
    refused(compare(&reference, &candidate), 111);
    candidate.dispersion =
        FcrBasis::documented(ids.mint::<RuleEdition>().unwrap(), psi(412), 30, ids.mint::<Claim>().unwrap()).unwrap();
    refused(compare(&reference, &candidate), 111);
}

#[test]
fn common_but_invalid_support_cure_and_versions_are_not_matchable() {
    let (_, reference, _, _) = fixture();
    for invalid in 0..8 {
        let mut mix = reference.clone();
        match invalid {
            0 => mix.scope.protocol_version = 0,
            1 => mix.scope.support.end = mix.scope.support.start,
            2 => mix.scope.support.population = String::new(),
            3 => mix.scope.sampling_point = " ".into(),
            4 => mix.scope.test_age = Span::from_days(10).unwrap(),
            5 => mix.scope.age_tolerance = mix.scope.test_age,
            6 => mix.scope.population.cure = Cure::FieldCured,
            7 => mix.scope.specified_strength = psi(0),
            _ => unreachable!(),
        }
        refused(compare(&mix, &mix), 111);
    }
}

#[test]
fn response_and_price_need_valid_explicit_bases_and_non_sim_modes_remain_closed() {
    let (_, reference, candidate, response) = fixture();
    for invalid in 0..5 {
        let mut assumption = response;
        match invalid {
            0 => assumption.psi_per_lb_per_yd3 = r(0, 1),
            1 => assumption.psi_per_lb_per_yd3 = r(-8, 1),
            2 => assumption.price.as_mut().unwrap().usd_per_lb = r(-1, 1),
            3 => assumption.price.as_mut().unwrap().year = 0,
            4 => assumption.price.as_mut().unwrap().year = 10000,
            _ => unreachable!(),
        }
        refused(
            compare_at_acceptance(
                &reference,
                &candidate,
                ComparisonAt::Acceptance,
                Some(assumption),
                CalculationMode::Sim,
            ),
            111,
        );
    }
    for mode in [CalculationMode::Replay, CalculationMode::Shadow, CalculationMode::Real] {
        refused(compare_at_acceptance(&reference, &candidate, ComparisonAt::Acceptance, None, mode), 401);
    }
}

#[test]
fn high_strength_branch_and_exact_tie_remain_canonical() {
    let (mut ids, mut reference, mut candidate, _) = fixture();
    reference.scope.specified_strength = psi(6000);
    candidate.scope.specified_strength = psi(6000);
    let result = compare(&reference, &candidate).unwrap();
    assert_eq!(result.reference().required_average().value(), r(668608, 100));
    assert_eq!(result.required_average_reduction_psi(), r(134, 1));
    reference.scope.specified_strength = psi(4000);
    candidate.scope.specified_strength = psi(4000);
    reference.dispersion = FcrBasis::documented(
        reference.scope.fcr_rule,
        Psi::new(r(50000, 99)).unwrap(),
        30,
        ids.mint::<Claim>().unwrap(),
    )
    .unwrap();
    assert_eq!(compare(&reference, &candidate).unwrap().reference().branch(), FcrBranch::Both);
}
