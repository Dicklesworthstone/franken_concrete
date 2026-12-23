//! The exact simplex and the certificates that go with its answers.
use fconc_core::refusal::RefusalCode;
use fconc_core::units::Rational as R;
use fconc_solve::{Certificate, Program, Row, SolveOutcome};

fn r(n: i128) -> R {
    R::new(n, 1).unwrap()
}
fn row(a: &[i128], b: i128) -> Row {
    Row { a: a.iter().copied().map(r).collect(), limit: r(b) }
}

#[test]
fn fractional_boundary_budget_and_independent_witness_checks() {
    let p = Program { cost: vec![r(1), r(2)], rows: vec![row(&[-2, -1], -1), row(&[1, 1], 1)] };
    let signed = p.solve(20).unwrap();
    let Certificate::Optimal { point, weights, cost } = &signed else { panic!() };
    assert_eq!(point, &[R::new(1, 2).unwrap(), r(0)]);
    assert_eq!(*cost, R::new(1, 2).unwrap());
    assert_eq!(weights, &[R::new(1, 2).unwrap(), r(0)]);
    assert_eq!(p.solve(0).unwrap_err().code, RefusalCode::SolveBudgetExhausted);
    let mut altered = p.clone();
    altered.cost[0] = r(2);
    assert_eq!(altered.verify(&signed).unwrap_err().code, RefusalCode::CertificateRejected);
}

#[test]
fn contradiction_and_recession_proofs_verify_on_original_rows() {
    let p = Program { cost: vec![r(3)], rows: vec![row(&[-1], -2), row(&[1], 1)] };
    let proof = p.solve(8).unwrap();
    assert!(matches!(proof, Certificate::Infeasible { .. }));
    let mut relaxed = p.clone();
    relaxed.rows[1].limit = r(2);
    assert!(relaxed.verify(&proof).is_err());
    let p = Program { cost: vec![r(-1), r(0)], rows: vec![row(&[-1, 0], -3), row(&[1, -1], 0)] };
    let proof = p.solve(8).unwrap();
    assert!(matches!(proof, Certificate::Unbounded { .. }));
    let empty = Program { cost: vec![r(-1)], rows: vec![] };
    assert!(matches!(empty.solve(0).unwrap(), Certificate::Unbounded { .. }));
}

#[test]
fn bounded_two_column_programs_match_an_independent_vertex_enumeration() {
    // Try every pair of boundary equalities, including the implicit axes.
    let mut seed = 7_u64;
    let mut draw = |modulus: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 32) % modulus) as i128
    };
    for _ in 0..300 {
        let cost = [draw(9) - 4, draw(9) - 4];
        let mut faces = vec![(1, 0, 4), (0, 1, 5), (-1, 0, 0), (0, -1, 0)];
        for _ in 0..4 {
            faces.push((draw(7) - 3, draw(7) - 3, draw(15) - 5));
        }
        let mut best = None;
        for (i, &(a, b, t)) in faces.iter().enumerate() {
            for &(c, d, u) in &faces[i + 1..] {
                let mut det = a * d - b * c;
                if det == 0 {
                    continue;
                }
                let (mut x, mut y) = (t * d - b * u, a * u - t * c);
                if det < 0 {
                    det = -det;
                    x = -x;
                    y = -y;
                }
                if faces.iter().all(|&(a, b, t)| a * x + b * y <= t * det) {
                    let value = R::new(cost[0] * x + cost[1] * y, det).unwrap();
                    best = Some(best.map_or(value, |prev: R| prev.min(value)));
                }
            }
        }
        let p = Program {
            cost: cost.into_iter().map(r).collect(),
            rows: faces.iter().map(|&(a, b, t)| row(&[a, b], t)).collect(),
        };
        match (p.solve(100).unwrap(), best) {
            (Certificate::Optimal { cost, .. }, Some(value)) => assert_eq!(cost, value),
            (Certificate::Infeasible { .. }, None) => {}
            other => panic!("oracle mismatch {other:?}"),
        }
    }
}

#[test]
fn a_pivot_limit_retains_only_independently_verified_feasible_points_and_bounds() {
    let program = Program { cost: vec![r(-2)], rows: vec![row(&[2], 6)] };
    let SolveOutcome::Budget(partial) = program.solve_with_budget(0).unwrap() else { panic!() };
    assert_eq!(partial.point, vec![R::ZERO]);
    let independent = program.inspect(&partial.point).unwrap();
    assert!(independent.feasible);
    assert_eq!(partial.cost, independent.objective);
    let bound = partial.lower_bound.unwrap();
    assert_eq!(bound.value, r(-6));
    assert_eq!(program.verified_lower_bound(bound.weights.clone()).unwrap(), Some(bound));
    assert!(program.verified_lower_bound(vec![r(-1)]).unwrap().is_none());
    assert!(program.verified_lower_bound(vec![R::ZERO]).unwrap().is_none());
    assert_eq!(program.solve(0).unwrap_err().code, RefusalCode::SolveBudgetExhausted);
    assert!(
        matches!(program.solve_with_budget(1).unwrap(), SolveOutcome::Complete(Certificate::Optimal { cost, .. }) if cost == r(-6))
    );

    let phase_one = Program { cost: vec![r(1)], rows: vec![row(&[-1], -5)] };
    assert_eq!(phase_one.solve_with_budget(0).unwrap_err().code, RefusalCode::SolveBudgetExhausted);
    // Bounded together; neither variable has a singleton upper row. No valid dual bound is known here.
    let coupled = Program { cost: vec![r(-1), r(-2)], rows: vec![row(&[1, 1], 3)] };
    let SolveOutcome::Budget(partial) = coupled.solve_with_budget(0).unwrap() else { panic!() };
    assert!(coupled.inspect(&partial.point).unwrap().feasible);
    assert!(partial.lower_bound.is_none());
}
