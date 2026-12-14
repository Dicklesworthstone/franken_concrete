//! Physical feasible sets, certified extrema, provenance and honest bounded inference.

use fconc_core::blake3::ContentHash;
use fconc_core::solver::lp::Certificate;
use fconc_core::twin::{
    BoundProgress, BoundsOutcome, CertifiedBounds, DataIdentifiability as Status, Disclosure, GaussianPrior,
    PosteriorContraction, Problem, TwinError,
};
use fconc_core::units::Rational as R;
use fconc_core::units::exact::Rational as Q;

fn q(n: i128) -> Q {
    Q::from_integer(n)
}

fn h(n: u8) -> ContentHash {
    ContentHash([n; 32])
}

fn disclosure(coefficients: &[i128], value: i128, noise: i128, cluster: u8) -> Disclosure {
    Disclosure {
        coefficients: coefficients.iter().map(|x| q(*x)).collect(),
        value: q(value),
        noise_var: q(noise),
        cluster: h(cluster),
    }
}

fn district() -> Problem {
    Problem {
        capacities: vec![q(1500), q(1200), q(1000)],
        disclosures: vec![disclosure(&[1, 1, 0], 2000, 0, 1), disclosure(&[0, 0, 1], 600, 1900, 2)],
    }
}

fn complete(problem: &Problem, functional: &[Q]) -> CertifiedBounds {
    let BoundsOutcome::Certified(result) = problem.bounds_with_budget(functional, 128).unwrap() else {
        panic!("expected certified bounds");
    };
    problem.verify_bounds(functional, &result).unwrap();
    result
}

#[test]
fn district_sum_plant_bounds_and_unobserved_contrast_are_separate() {
    let problem = district();
    let a = complete(&problem, &[q(1), q(0), q(0)]);
    let b = complete(&problem, &[q(0), q(1), q(0)]);
    let total = complete(&problem, &[q(1), q(1), q(0)]);
    let difference = complete(&problem, &[q(1), q(-1), q(0)]);
    assert_eq!((a.lower, a.upper), (q(800), q(1500)));
    assert_eq!((b.lower, b.upper), (q(500), q(1200)));
    assert_eq!(a.identifiability, Status::PartiallyIdentifiedSet { lo: q(800), hi: q(1500) });
    assert_eq!((total.lower, total.upper), (q(2000), q(2000)));
    assert_eq!(total.identifiability, Status::IdentifiedFunctional);
    assert_eq!((difference.lower, difference.upper), (q(-400), q(1000)));
    assert_eq!(difference.identifiability, Status::UnidentifiedDirection { nullspace: vec![vec![q(-1), q(1), q(0)]] });
}

#[test]
fn contradictory_total_never_returns_identified_even_for_zero_functional() {
    let cases = [
        Problem { capacities: vec![q(1), q(1)], disclosures: vec![disclosure(&[1, 1], 3, 0, 1)] },
        Problem {
            capacities: vec![q(2), q(2)],
            disclosures: vec![disclosure(&[1, 1], 2, 0, 1), disclosure(&[1, 1], 3, 0, 2)],
        },
        Problem { capacities: vec![q(1), q(1)], disclosures: vec![disclosure(&[0, 0], 1, 0, 1)] },
    ];
    for problem in cases {
        for functional in [[q(1), q(1)], [q(1), q(0)], [q(0), q(0)]] {
            assert_eq!(problem.identifiability(&functional), Err(TwinError::Infeasible));
            let BoundsOutcome::Infeasible { certificate } = problem.bounds_with_budget(&functional, 128).unwrap()
            else {
                panic!("inconsistent exact totals need a proof");
            };
            let model = problem.bound_model(&functional).unwrap();
            model.minimum.verify(&certificate).unwrap();
            model.maximum.verify(&certificate).unwrap();
        }
    }
}

#[test]
fn positive_noise_does_not_become_an_exact_physical_equality() {
    let problem = Problem { capacities: vec![q(10)], disclosures: vec![disclosure(&[1], 100, 25, 1)] };
    let bound = complete(&problem, &[q(1)]);
    assert_eq!((bound.lower, bound.upper), (q(0), q(10)));
    assert_eq!(bound.identifiability, Status::IdentifiedFunctional);
    // Statistical identification by an observation does not imply a point-identified physical set.
    assert_eq!(problem.bound_model(&[q(1)]).unwrap().minimum.rows.len(), 1);
}

#[test]
fn duplicated_provenance_is_fitted_once_and_noise_conflicts_cannot_select_first_row() {
    let problem = district();
    let functional = [q(1), q(0), q(0)];
    let expected = complete(&problem, &functional);
    let mut copied = problem.clone();
    copied.disclosures.push(problem.disclosures[0].clone());
    assert_eq!(complete(&copied, &functional), expected);
    copied.disclosures.reverse();
    assert_eq!(complete(&copied, &functional), expected);
    assert_eq!(copied.bound_model(&functional).unwrap().provenance_clusters.len(), 2);
    for field in 0..3 {
        let mut bad = copied.clone();
        match field {
            0 => bad.disclosures[0].noise_var = q(1),
            1 => bad.disclosures[0].value = q(2001),
            _ => bad.disclosures[0].coefficients[0] = q(2),
        }
        assert!(matches!(bad.bounds_with_budget(&functional, 128), Err(TwinError::ClusterConflict)));
        bad.disclosures.reverse();
        assert!(matches!(bad.bounds_with_budget(&functional, 128), Err(TwinError::ClusterConflict)));
    }
}

#[test]
fn a_thirty_two_plant_total_uses_bounded_lp_search() {
    let problem = Problem { capacities: vec![q(100); 32], disclosures: vec![disclosure(&[1; 32], 3150, 0, 1)] };
    let mut functional = vec![q(0); 32];
    functional[0] = q(1);
    let result = complete(&problem, &functional);
    assert_eq!((result.lower, result.upper), (q(50), q(100)));
    assert_eq!(result.identifiability, Status::PartiallyIdentifiedSet { lo: q(50), hi: q(100) });
}

#[test]
fn zero_budget_keeps_unknown_feasibility_and_feasible_incumbents_distinct() {
    let BoundsOutcome::Incomplete { minimum, maximum } = district().bounds_with_budget(&[q(1), q(0), q(0)], 0).unwrap()
    else {
        panic!("phase-one work cannot be free");
    };
    assert_eq!(minimum, BoundProgress::Budget { incumbent: None });
    assert_eq!(maximum, BoundProgress::Budget { incumbent: None });

    let box_only = Problem { capacities: vec![q(10)], disclosures: vec![] };
    let BoundsOutcome::Incomplete { minimum, maximum } = box_only.bounds_with_budget(&[q(1)], 0).unwrap() else {
        panic!("maximum needs a pivot");
    };
    assert!(matches!(minimum, BoundProgress::Certified(Certificate::Optimal { cost, .. }) if cost == R::ZERO));
    let BoundProgress::Budget { incumbent: Some(incumbent) } = maximum else {
        panic!("zero is feasible");
    };
    assert_eq!(incumbent.point, vec![R::ZERO]);
    assert_eq!(incumbent.cost, R::ZERO);
    assert_eq!(incumbent.lower_bound.as_ref().unwrap().value, R::integer(-10));
    let model = box_only.bound_model(&[q(1)]).unwrap();
    assert!(model.maximum.inspect(&incumbent.point).unwrap().feasible);
    assert_eq!(
        model.maximum.verified_lower_bound(incumbent.lower_bound.unwrap().weights).unwrap().unwrap().value,
        R::integer(-10)
    );
}

#[test]
fn fractions_and_signed_functionals_remain_exact() {
    let problem = Problem {
        capacities: vec![q(2), q(2)],
        disclosures: vec![Disclosure { coefficients: vec![q(2), q(3)], value: q(5), noise_var: q(0), cluster: h(1) }],
    };
    let a = complete(&problem, &[q(1), q(0)]);
    let b = complete(&problem, &[q(0), q(1)]);
    assert_eq!((a.lower, a.upper), (q(0), q(2)));
    assert_eq!((b.lower, b.upper), (Q::new(1, 3).unwrap(), Q::new(5, 3).unwrap()));
    let negative = complete(&problem, &[q(0), Q::new(-1, 2).unwrap()]);
    assert_eq!((negative.lower, negative.upper), (Q::new(-5, 6).unwrap(), Q::new(-1, 6).unwrap()));
}

#[test]
fn proofs_reject_changed_extrema_points_multipliers_and_status() {
    let problem = district();
    let functional = [q(1), q(0), q(0)];
    let original = complete(&problem, &functional);
    for mutation in 0..5 {
        let mut bad = original.clone();
        match mutation {
            0 => bad.lower = q(799),
            1 => bad.upper = q(1499),
            2 => bad.identifiability = Status::IdentifiedFunctional,
            3 => {
                let Certificate::Optimal { point, .. } = &mut bad.minimum else { unreachable!() };
                point[0] = R::integer(799);
            }
            _ => {
                let Certificate::Optimal { weights, .. } = &mut bad.maximum else { unreachable!() };
                weights.fill(R::ZERO);
            }
        }
        assert_eq!(problem.verify_bounds(&functional, &bad), Err(TwinError::CertificateRejected));
    }
    let mut changed = problem.clone();
    changed.disclosures[0].value = q(2100);
    assert_eq!(changed.verify_bounds(&functional, &original), Err(TwinError::CertificateRejected));
}

#[test]
fn small_integral_networks_match_independent_exhaustive_extrema() {
    // Unit-coefficient totals with integral boxes have integral vertices. Enumerating these finite test
    // populations is an independent oracle for continuous LP endpoints, including signed objectives.
    let capacities = [3, 4, 2];
    for total in 0..=9 {
        for coefficients in [[1, 0, 0], [1, -2, 3], [-1, -1, -1], [0, 1, -1]] {
            let problem = Problem {
                capacities: capacities.map(q).to_vec(),
                disclosures: vec![disclosure(&[1, 1, 1], total, 0, 1)],
            };
            let mut values = Vec::new();
            for a in 0..=capacities[0] {
                for b in 0..=capacities[1] {
                    for c in 0..=capacities[2] {
                        if a + b + c == total {
                            values.push(a * coefficients[0] + b * coefficients[1] + c * coefficients[2]);
                        }
                    }
                }
            }
            let bound = complete(&problem, &coefficients.map(q));
            assert_eq!(
                (bound.lower, bound.upper),
                (q(*values.iter().min().unwrap()), q(*values.iter().max().unwrap()))
            );
        }
    }
}

#[test]
fn input_sign_dimension_and_size_errors_refuse_before_inference() {
    let mut bad = district();
    bad.capacities[0] = q(-1);
    assert_eq!(bad.identifiability(&[q(1), q(1), q(0)]), Err(TwinError::InvalidInput));
    let mut bad = district();
    bad.disclosures[0].noise_var = q(-1);
    assert_eq!(bad.identifiability(&[q(1), q(1), q(0)]), Err(TwinError::InvalidInput));
    let mut bad = district();
    bad.disclosures[0].coefficients.pop();
    assert_eq!(bad.identifiability(&[q(1), q(1), q(0)]), Err(TwinError::Shape));
    assert_eq!(Problem { capacities: vec![], disclosures: vec![] }.identifiability(&[]), Err(TwinError::Shape));
    assert_eq!(
        Problem { capacities: vec![q(1); 33], disclosures: vec![] }.identifiability(&[q(1); 33]),
        Err(TwinError::Shape)
    );
    let mut bad = district();
    bad.disclosures = vec![bad.disclosures[0].clone(); 129];
    assert_eq!(bad.identifiability(&[q(1), q(1), q(0)]), Err(TwinError::Shape));
}

fn prior(variance_a: i128, family: u8) -> GaussianPrior {
    GaussianPrior {
        mean: vec![q(1000), q(1000), q(600)],
        covariance: vec![q(variance_a), q(0), q(0), q(0), q(250000), q(0), q(0), q(0), q(100)],
        family: h(family),
    }
}

#[test]
fn prior_contraction_changes_no_data_bound_or_identifiability_class() {
    let problem = district();
    let functional = [q(1), q(0), q(0)];
    let bounds = complete(&problem, &functional);
    let diffuse = problem.contraction(&functional, &prior(250000, 1)).unwrap();
    let tight = problem.contraction(&functional, &prior(400, 2)).unwrap();
    assert_ne!(diffuse.sd, tight.sd);
    assert_eq!(complete(&problem, &functional), bounds);
    let c = problem.contraction(&[q(0), q(0), q(1)], &prior(250000, 1)).unwrap();
    assert_eq!(PosteriorContraction::value(&c.var_ratio), Q::new(95, 100).unwrap());
}

#[test]
fn invalid_covariances_and_impossible_physical_premises_cannot_produce_posterior_diagnostics() {
    let problem = district();
    let functional = [q(1), q(0), q(0)];
    let mut asymmetric = prior(250000, 1);
    asymmetric.covariance[1] = q(1);
    assert_eq!(problem.contraction(&functional, &asymmetric), Err(TwinError::InvalidPrior));
    let mut indefinite = prior(250000, 1);
    indefinite.covariance[1] = q(500000);
    indefinite.covariance[3] = q(500000);
    assert_eq!(problem.contraction(&functional, &indefinite), Err(TwinError::InvalidPrior));
    let mut impossible = problem;
    impossible.disclosures[0].value = q(3000);
    assert_eq!(impossible.contraction(&functional, &prior(250000, 1)), Err(TwinError::Infeasible));
}
