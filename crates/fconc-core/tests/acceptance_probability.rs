//! Exact finite joint laws checked against independently assembled acceptance-test series.

use fconc_core::acceptance::*;
use fconc_core::ids::*;
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::exact::Rational;

fn r(numerator: i128, denominator: i128) -> Rational {
    Rational::new(numerator, denominator).unwrap()
}

fn psi(value: i128) -> Psi {
    Psi::from_integer(value).unwrap()
}

fn fixture(reference_sd: i128, candidate_sd: i128) -> (IdMint, RiskMatchRequest) {
    let mut ids = IdMint::new(739).unwrap();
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
            population: "same-supplied-series-support".into(),
            start: ConcreteTime::EPOCH,
            end: ConcreteTime::from_micros(Span::from_days(365).unwrap().micros()),
        },
    };
    let reference = AcceptanceMix {
        mix: ids.mint::<Mix>().unwrap(),
        version: MixVersionId::from_canonical_body(b"risk-reference"),
        scope: scope.clone(),
        dispersion: FcrBasis::documented(scope.fcr_rule, psi(reference_sd), 30, ids.mint::<Claim>().unwrap()).unwrap(),
    };
    let candidate = AcceptanceMix {
        mix: ids.mint::<Mix>().unwrap(),
        version: MixVersionId::from_canonical_body(b"risk-candidate"),
        scope,
        dispersion: FcrBasis::documented(reference.scope.fcr_rule, psi(candidate_sd), 30, ids.mint::<Claim>().unwrap())
            .unwrap(),
    };
    let reference_law = common(&mut ids, &reference, "reference-law", reference_sd, 3);
    let candidate_law = common(&mut ids, &candidate, "candidate-law", candidate_sd, 3);
    let request = RiskMatchRequest {
        reference: RiskMix { mix: reference, law: reference_law },
        candidate: RiskMix { mix: candidate, law: candidate_law },
        target_probability: r(99, 100),
        cement_response: Some(CementResponseAssumption {
            psi_per_lb_per_yd3: r(8, 1),
            evidence: ids.mint::<Claim>().unwrap(),
            price: Some(NominalCementPrice {
                usd_per_lb: r(77, 1000),
                year: 2026,
                evidence: ids.mint::<Claim>().unwrap(),
            }),
        }),
    };
    (ids, request)
}

fn law(ids: &mut IdMint, mix: &AcceptanceMix, name: &str, paths: Vec<JointTestPath>) -> FiniteJointLaw {
    let count = paths.first().unwrap().offsets_psi.len();
    FiniteJointLaw {
        id: name.into(),
        mix_version: mix.version,
        evidence: ids.mint::<Claim>().unwrap(),
        sampled_at: (0..count)
            .map(|index| ConcreteTime::from_micros(i64::try_from(index).unwrap() * 86_400_000_000 + 1))
            .collect(),
        paths,
    }
}

fn common(ids: &mut IdMint, mix: &AcceptanceMix, name: &str, sigma: i128, count: usize) -> FiniteJointLaw {
    let paths = [(-2 * sigma, r(1, 8)), (0, r(3, 4)), (2 * sigma, r(1, 8))]
        .into_iter()
        .enumerate()
        .map(|(index, (offset, probability))| JointTestPath {
            id: format!("common-{index}"),
            probability,
            offsets_psi: vec![r(offset, 1); count],
        })
        .collect();
    law(ids, mix, name, paths)
}

fn independent(ids: &mut IdMint, mix: &AcceptanceMix, name: &str, sigma: i128) -> FiniteJointLaw {
    let marginal = [(-2 * sigma, r(1, 8)), (0, r(3, 4)), (2 * sigma, r(1, 8))];
    let mut paths = Vec::new();
    for (i, (a, pa)) in marginal.into_iter().enumerate() {
        for (j, (b, pb)) in marginal.into_iter().enumerate() {
            for (k, (c, pc)) in marginal.into_iter().enumerate() {
                paths.push(JointTestPath {
                    id: format!("independent-{i}-{j}-{k}"),
                    probability: pa.checked_mul(pb).unwrap().checked_mul(pc).unwrap(),
                    offsets_psi: vec![r(a, 1), r(b, 1), r(c, 1)],
                });
            }
        }
    }
    law(ids, mix, name, paths)
}

fn run(request: &RiskMatchRequest) -> MatchedRiskComparison {
    match_acceptance_risk(request, CalculationMode::Sim).unwrap()
}

fn refused(request: &RiskMatchRequest, code: u16) {
    assert_eq!(match_acceptance_risk(request, CalculationMode::Sim).unwrap_err().refusal_code().number(), code);
}

// This oracle never uses JointPathThreshold. It creates protocol-bound specimen results and invokes the
// existing criterion evaluator, including every overlapping window and its separate trigger types.
fn path_outcome(mix: &RiskMix, path: &JointTestPath, mean: Rational) -> (bool, bool, bool) {
    let mut ids = IdMint::new(740).unwrap();
    let scope = &mix.mix.scope;
    let protocol = AcceptanceProtocol::pin(
        ProtocolSpec {
            id: scope.protocol,
            version: scope.protocol_version,
            criterion: scope.criterion,
            graph: ids.mint::<GraphEdition>().unwrap(),
            approval: ids.mint::<ExternalDetermination>().unwrap(),
            series: SeriesKey {
                project: scope.project,
                family: scope.family,
                specified_strength: scope.specified_strength,
            },
            test_age: scope.test_age,
            age_tolerance: scope.age_tolerance,
            reporting_lag: Span::ZERO,
            population: scope.population,
            invalidation_reasons: Vec::new(),
            pinned_at: ConcreteTime::from_micros(-1),
        },
        CalculationMode::Sim,
    )
    .unwrap();
    let mut tests = Vec::new();
    for (&sampled_at, &offset) in mix.law.sampled_at.iter().zip(&path.offsets_psi) {
        let specimen_count = match scope.population.size {
            SpecimenSize::Cyl6x12 => 2,
            SpecimenSize::Cyl4x8 => 3,
        };
        let assignments: Vec<_> = (0..specimen_count)
            .map(|_| SpecimenAssignment {
                specimen: ids.mint::<Specimen>().unwrap(),
                age: scope.test_age,
                role: SpecimenRole::Acceptance,
                population: scope.population,
            })
            .collect();
        let broken_at = sampled_at.checked_add(scope.test_age).unwrap();
        let results = assignments
            .iter()
            .map(|assignment| SpecimenResult {
                specimen: assignment.specimen,
                broken_at,
                reported_at: broken_at,
                disposition: SpecimenDisposition::Measured(Psi::new(mean.checked_add(offset).unwrap()).unwrap()),
            })
            .collect();
        let plan = TestPlan::register(
            &protocol,
            TestPlanSpec {
                test: ids.mint::<Test>().unwrap(),
                sample: ids.mint::<Sample>().unwrap(),
                first_contact_at: sampled_at,
                sampled_at,
                registered_at: sampled_at,
                assignments,
            },
        )
        .unwrap();
        tests.push(plan.assemble(results).unwrap());
    }
    // Deliberately reverse input order: only the registered chronology may form rolling windows.
    tests.reverse();
    let evaluated = evaluate_criterion(&protocol, &tests).unwrap();
    let single = evaluated.iter().any(|test| !test.single_ok);
    let trend = evaluated.iter().any(|test| test.avg_ok == Some(false));
    (!single && !trend, single, trend)
}

fn oracle(mix: &RiskMix, mean: Rational) -> SeriesProbabilities {
    let mut result = SeriesProbabilities {
        all_criteria: r(0, 1),
        any_individual_deficiency: r(0, 1),
        any_trend_nonconformance: r(0, 1),
        both_trigger_types: r(0, 1),
    };
    for path in &mix.law.paths {
        let (passes, single, trend) = path_outcome(mix, path, mean);
        for (event, total) in [
            (passes, &mut result.all_criteria),
            (single, &mut result.any_individual_deficiency),
            (trend, &mut result.any_trend_nonconformance),
            (single && trend, &mut result.both_trigger_types),
        ] {
            if event {
                *total = total.checked_add(path.probability).unwrap();
            }
        }
    }
    result
}

fn check_oracle(mix: &RiskMix, target: &FiniteRiskTarget, probability: Rational) {
    assert_eq!(target.probabilities, oracle(mix, target.required_mean.value()));
    assert!(target.probability_below_quantile < probability);
    assert!(target.probability_at_quantile >= probability);
    assert_eq!(target.target_overshoot, target.probabilities.all_criteria.checked_sub(probability).unwrap());
    if let Some(at_floor) = target.probabilities_at_documented_floor {
        assert_eq!(at_floor, oracle(mix, target.documented.required_average().value()));
    }
    for threshold in &target.path_thresholds {
        let path = mix.law.paths.iter().find(|path| path.id == threshold.id).unwrap();
        let physical = path.offsets_psi.iter().copied().map(|offset| offset.checked_neg().unwrap()).max().unwrap();
        if threshold.required_mean_psi >= physical {
            assert!(path_outcome(mix, path, threshold.required_mean_psi).0, "inclusive threshold for {}", path.id);
            let below = threshold.required_mean_psi.checked_sub(r(1, 1000)).unwrap();
            if below >= physical {
                assert!(!path_outcome(mix, path, below).0, "threshold must be minimal for {}", path.id);
            }
        }
    }
}

#[test]
fn equal_marginals_with_different_joint_dependence_require_different_means() {
    let (mut ids, mut request) = fixture(512, 512);
    request.reference.law = independent(&mut ids, &request.reference.mix, "independent-reference", 512);
    let result = run(&request);
    assert_eq!(result.reference.documented.required_average().value(), r(469296, 100));
    assert_eq!(result.candidate.documented.required_average().value(), r(469296, 100));
    assert_eq!(result.reference.probability_quantile_psi, r(14048, 3));
    assert_eq!(result.reference.probability_below_quantile, r(493, 512));
    assert_eq!(result.reference.probability_at_quantile, r(511, 512));
    assert_eq!(result.reference.required_mean.value(), r(469296, 100));
    assert_eq!(result.reference.probabilities.all_criteria, r(511, 512));
    assert_eq!(result.reference.binding, vec![RiskBinding::DocumentedFloor]);
    assert_eq!(result.candidate.required_mean.value(), r(5024, 1));
    assert_eq!(result.candidate.probabilities.all_criteria, r(1, 1));
    assert_eq!(result.candidate.probability_below_quantile, r(7, 8));
    assert_eq!(result.candidate.binding, vec![RiskBinding::ProbabilityTarget]);
    assert_eq!(result.required_mean_reduction_psi, r(-33104, 100));
    assert_eq!(result.cement.unwrap().reduction_lb_per_yd3(), r(-4138, 100));
    assert_eq!(result.cement.unwrap().reduction_usd_per_yd3(), Some(r(-318626, 100000)));
    assert_eq!(result.reference.dependence.offset_variances_psi2, vec![r(262144, 1); 3]);
    assert_eq!(result.candidate.dependence.offset_variances_psi2, result.reference.dependence.offset_variances_psi2);
    assert_eq!(result.reference.dependence.average_pair_correlation, Some(r(0, 1)));
    assert_eq!(result.candidate.dependence.average_pair_correlation, Some(r(1, 1)));
    assert_eq!(result.reference.dependence.effective_test_count, Some(r(3, 1)));
    assert_eq!(result.candidate.dependence.effective_test_count, Some(r(1, 1)));
    check_oracle(&request.reference, &result.reference, request.target_probability);
    check_oracle(&request.candidate, &result.candidate, request.target_probability);
}

#[test]
fn true_risk_delta_and_documented_floor_delta_are_separate_and_neither_is_laundered() {
    let (mut ids, mut request) = fixture(512, 412);
    let common = run(&request);
    assert_eq!(common.floor_comparison.required_average_reduction_psi(), r(14088, 100));
    assert_eq!(common.reference.required_mean.value(), r(5024, 1));
    assert_eq!(common.candidate.required_mean.value(), r(4824, 1));
    assert_eq!(common.required_mean_reduction_psi, r(200, 1));
    assert_eq!(common.cement.unwrap().reduction_lb_per_yd3(), r(25, 1));
    assert_eq!(common.cement.unwrap().reduction_usd_per_yd3(), Some(r(1925, 1000)));
    assert!(common.floor_comparison.cement().is_none());
    request.reference.law = independent(&mut ids, &request.reference.mix, "independent-reference", 512);
    request.candidate.law = independent(&mut ids, &request.candidate.mix, "independent-candidate", 412);
    let independent = run(&request);
    assert_eq!(independent.required_mean_reduction_psi, r(14088, 100));
    assert_eq!(independent.cement.unwrap().reduction_lb_per_yd3(), r(1761, 100));
    check_oracle(&request.reference, &independent.reference, request.target_probability);
    check_oracle(&request.candidate, &independent.candidate, request.target_probability);
    std::mem::swap(&mut request.reference, &mut request.candidate);
    assert_eq!(run(&request).required_mean_reduction_psi, r(-14088, 100));
}

#[test]
fn every_overlapping_window_and_both_trigger_types_are_counted_without_double_counting() {
    let (mut ids, mut request) = fixture(0, 0);
    let rows = [
        [1000, -300, -300, -300, 1000], // Only the middle three-test window fails at mean 4000.
        [-1000, 300, 300, 300, -1000],
        [-600, 600, 0, 600, -600], // Individual deficiency, all rolling windows pass at equality or above.
        [600, -600, 0, -600, 600],
        [0, 0, 0, 0, 0],
    ];
    let paths = rows
        .into_iter()
        .enumerate()
        .map(|(index, offsets)| JointTestPath {
            id: format!("window-{index}"),
            probability: r(1, 5),
            offsets_psi: offsets.into_iter().map(|offset| r(offset, 1)).collect(),
        })
        .collect();
    request.reference.law = law(&mut ids, &request.reference.mix, "all-windows", paths);
    request.candidate = request.reference.clone();
    request.target_probability = r(1, 5);
    let result = run(&request);
    assert_eq!(result.reference.required_mean.value(), r(4000, 1));
    assert_eq!(
        result.reference.probabilities,
        SeriesProbabilities {
            all_criteria: r(1, 5),
            any_individual_deficiency: r(3, 5),
            any_trend_nonconformance: r(3, 5),
            both_trigger_types: r(2, 5),
        }
    );
    check_oracle(&request.reference, &result.reference, request.target_probability);
    assert_eq!(result.reference.path_thresholds[0].rolling_mean_psi, Some(r(4300, 1)));
    assert_eq!(result.reference.path_thresholds[2].rolling_mean_psi, Some(r(4000, 1)));
    assert_eq!(result.reference.path_thresholds[2].individual_mean_psi, r(4100, 1));
}

#[test]
fn inclusive_thresholds_and_both_strength_regimes_agree_with_registered_criterion() {
    for specified in [5000, 5001] {
        for count in [1, 2, 3, 5] {
            let (mut ids, mut request) = fixture(0, 0);
            request.reference.mix.scope.specified_strength = psi(specified);
            request.reference.mix.scope.population.size = SpecimenSize::Cyl4x8;
            request.reference.law = common(&mut ids, &request.reference.mix, "boundary", 600, count);
            request.candidate = request.reference.clone();
            request.target_probability = r(1, 1);
            let result = run(&request);
            let low = result.reference.path_thresholds.first().unwrap();
            let individual_floor = if specified <= 5000 { r(specified - 500, 1) } else { r(specified * 9, 10) };
            assert_eq!(low.individual_mean_psi, individual_floor.checked_add(r(1200, 1)).unwrap());
            assert_eq!(low.rolling_mean_psi, (count >= 3).then_some(r(specified + 1200, 1)));
            check_oracle(&request.reference, &result.reference, request.target_probability);
        }
    }
}

#[test]
fn rare_paths_remain_physical_even_below_the_requested_tail_probability() {
    let (mut ids, mut request) = fixture(0, 0);
    request.reference.law = law(
        &mut ids,
        &request.reference.mix,
        "rare-tail",
        vec![
            JointTestPath { id: "rare".into(), probability: r(1, 100), offsets_psi: vec![r(-6000, 1); 3] },
            JointTestPath { id: "usual".into(), probability: r(99, 100), offsets_psi: vec![r(6000, 99); 3] },
        ],
    );
    request.candidate = request.reference.clone();
    request.target_probability = r(9, 10);
    let result = run(&request);
    assert_eq!(result.reference.minimum_physical_mean.value(), r(6000, 1));
    assert_eq!(result.reference.required_mean.value(), r(6000, 1));
    assert_eq!(result.reference.binding, vec![RiskBinding::NonnegativeStrengthSupport]);
    assert!(result.reference.probabilities_at_documented_floor.is_none());
    assert_eq!(result.reference.probabilities.all_criteria, r(99, 100));
    assert_eq!(result.reference.target_overshoot, r(9, 100));
    check_oracle(&request.reference, &result.reference, request.target_probability);
}

#[test]
fn tied_probability_floor_and_physical_bounds_are_all_retained() {
    let (mut ids, mut request) = fixture(0, 0);
    request.reference.law = law(
        &mut ids,
        &request.reference.mix,
        "three-way-tie",
        vec![
            JointTestPath { id: "low".into(), probability: r(1, 4), offsets_psi: vec![r(-4000, 1); 3] },
            JointTestPath { id: "middle".into(), probability: r(1, 2), offsets_psi: vec![r(0, 1); 3] },
            JointTestPath { id: "high".into(), probability: r(1, 4), offsets_psi: vec![r(4000, 1); 3] },
        ],
    );
    request.candidate = request.reference.clone();
    request.target_probability = r(3, 4);
    let result = run(&request);
    assert_eq!(result.reference.required_mean.value(), r(4000, 1));
    assert_eq!(
        result.reference.binding,
        vec![RiskBinding::DocumentedFloor, RiskBinding::ProbabilityTarget, RiskBinding::NonnegativeStrengthSupport]
    );
    assert_eq!(result.reference.probability_below_quantile, r(1, 4));
    assert_eq!(result.reference.probability_at_quantile, r(3, 4));
    check_oracle(&request.reference, &result.reference, request.target_probability);
}

#[test]
fn heteroscedastic_and_anticorrelated_laws_do_not_invent_independent_unit_counts() {
    for offsets in [vec![r(100, 1), r(-200, 1)], vec![r(100, 1), r(-100, 1)], vec![r(0, 1); 2]] {
        let (mut ids, mut request) = fixture(0, 0);
        let negated = offsets.iter().map(|offset| offset.checked_neg().unwrap()).collect();
        request.reference.law = law(
            &mut ids,
            &request.reference.mix,
            "dependence-moments",
            vec![
                JointTestPath { id: "a".into(), probability: r(1, 2), offsets_psi: offsets.clone() },
                JointTestPath { id: "b".into(), probability: r(1, 2), offsets_psi: negated },
            ],
        );
        request.candidate = request.reference.clone();
        let target = run(&request).reference;
        assert!(target.dependence.effective_test_count.is_none());
        if offsets == vec![r(100, 1), r(-100, 1)] {
            assert_eq!(target.dependence.variance_of_series_average_psi2, r(0, 1));
            assert_eq!(target.dependence.average_pair_correlation, Some(r(-1, 1)));
        } else {
            assert!(target.dependence.average_pair_correlation.is_none());
        }
    }
}

#[test]
fn reordered_paths_preserve_self_comparison_identity_and_every_computed_result() {
    let (mut ids, mut request) = fixture(512, 512);
    request.reference.law = independent(&mut ids, &request.reference.mix, "one-law", 512);
    request.candidate = request.reference.clone();
    let expected = run(&request);
    request.candidate.law.paths.reverse();
    assert_eq!(run(&request), expected);
    request.reference.law.paths.rotate_left(11);
    assert_eq!(run(&request), expected);
    assert_eq!(expected.required_mean_reduction_psi, r(0, 1));
}

#[test]
fn law_scope_weight_and_centering_attacks_refuse_without_partial_estimates() {
    let (_, base) = fixture(512, 412);
    for attack in 0..21 {
        let mut request = base.clone();
        match attack {
            0 => request.target_probability = r(0, 1),
            1 => request.target_probability = r(101, 100),
            2 => request.reference.law.paths[0].probability = r(0, 1),
            3 => request.reference.law.paths[0].probability = r(-1, 8),
            4 => request.reference.law.paths[0].probability = r(1, 9),
            5 => request.reference.law.paths[0].offsets_psi[0] = r(-1023, 1),
            6 => {
                request.reference.law.paths = vec![JointTestPath {
                    id: "series-mean-zero-only".into(),
                    probability: r(1, 1),
                    offsets_psi: vec![r(1, 1), r(-1, 1), r(0, 1)],
                }]
            }
            7 => request.reference.law.paths[0].id = request.reference.law.paths[1].id.clone(),
            8 => request.reference.law.paths.clear(),
            9 => request.reference.law.sampled_at.clear(),
            10 => request.reference.law.mix_version = request.candidate.mix.version,
            11 => request.reference.law.id = " ".into(),
            12 => request.reference.law.paths[0].id = " ".into(),
            13 => request.candidate.law.sampled_at[0] = ConcreteTime::from_micros(2),
            14 => request.reference.law.sampled_at.swap(0, 1),
            15 => request.reference.law.sampled_at[0] = ConcreteTime::from_micros(-1),
            16 => request.reference.law.sampled_at[2] = request.reference.mix.scope.support.end,
            17 => {
                request.reference.law.paths[0].offsets_psi.pop();
            }
            18 => request.candidate.law.id = request.reference.law.id.clone(),
            19 => request.reference.mix.dispersion = FcrBasis::no_record(request.reference.mix.scope.fcr_rule),
            20 => request.candidate.mix.scope.sampling_point = "another-support".into(),
            _ => unreachable!(),
        }
        assert_eq!(
            match_acceptance_risk(&request, CalculationMode::Sim).unwrap_err().refusal_code().number(),
            111,
            "attack {attack}"
        );
    }
}

#[test]
fn exact_overflow_and_non_sim_use_refuse_before_returning_a_probability() {
    let (mut ids, mut request) = fixture(0, 0);
    request.reference.law = law(
        &mut ids,
        &request.reference.mix,
        "overflow",
        vec![
            JointTestPath { id: "negative".into(), probability: r(1, 2), offsets_psi: vec![r(-i128::MAX, 1); 3] },
            JointTestPath { id: "positive".into(), probability: r(1, 2), offsets_psi: vec![r(i128::MAX, 1); 3] },
        ],
    );
    request.candidate = request.reference.clone();
    refused(&request, 172);
    for mode in [CalculationMode::Replay, CalculationMode::Shadow, CalculationMode::Real] {
        assert_eq!(match_acceptance_risk(&request, mode).unwrap_err().refusal_code().number(), 401);
    }
}

#[test]
fn declared_work_limits_are_enforced_and_the_full_allowed_offset_budget_is_usable() {
    for (paths, tests, valid) in [(1024, 32, true), (1025, 3, false), (257, 128, false), (1, 129, false)] {
        let (mut ids, mut request) = fixture(0, 0);
        let values = (0..paths)
            .map(|index| JointTestPath {
                id: format!("path-{index:04}"),
                probability: r(1, i128::from(paths)),
                offsets_psi: vec![r(0, 1); tests],
            })
            .collect();
        request.reference.law = law(&mut ids, &request.reference.mix, "bounded-law", values);
        request.candidate = request.reference.clone();
        if valid {
            let result = run(&request);
            assert_eq!(result.reference.path_thresholds.len(), MAX_JOINT_PATHS);
            assert_eq!(result.reference.probabilities.all_criteria, r(1, 1));
        } else {
            refused(&request, 111);
        }
    }
}
