//! Exact physical and cost known answers, independent proofs and moisture-basis regressions.
use fconc_core::refusal::RefusalCode;
use fconc_core::solver::lp::mix::{Kind, Material, Mix};
use fconc_core::solver::lp::{Certificate, SolveOutcome};
use fconc_core::units::Rational as R;

fn r(n: i128, d: i128) -> R {
    R::new(n, d).unwrap()
}
fn material(id: &str, kind: Kind, density: R, cost: R) -> Material {
    Material {
        id: id.into(),
        source: format!("fixture:{id}"),
        kind,
        density_kg_m3: density,
        minimum_dry_kg: R::ZERO,
        available_dry_kg: r(10000, 1),
        usd_per_dry_kg: cost,
    }
}
fn fixture() -> Mix {
    Mix {
        volume_m3: R::ONE,
        air_fraction: r(1, 50),
        dosage_water_kg: r(150, 1),
        water_density_kg_m3: r(1000, 1),
        water_usd_per_kg: r(1, 500),
        minimum_cementitious_kg: r(300, 1),
        max_water_cementitious_ratio: r(1, 2),
        max_scm_fraction: r(1, 2),
        materials: vec![
            material("cement", Kind::Cement, r(3000, 1), r(3, 25)),
            material("scm", Kind::Scm, r(2500, 1), r(3, 50)),
            material("stone", Kind::Aggregate { moisture: r(1, 25), absorption: r(1, 50) }, r(2550, 1), r(1, 100)),
        ],
    }
}
fn optimum(mix: &Mix) -> (Vec<R>, Vec<R>, R) {
    let SolveOutcome::Complete(Certificate::Optimal { point, weights, cost }) = mix.solve(1024).unwrap() else {
        panic!("expected a verified optimum")
    };
    (point, weights, cost)
}

#[test]
fn hand_solved_absolute_volume_cost_and_water() {
    let mix = fixture();
    let (point, weights, cost) = optimum(&mix);
    assert_eq!(point, vec![r(150, 1), r(150, 1), r(1800, 1), r(114, 1)]);
    assert_eq!(cost, r(11307, 250)); // 18 + 9 + 18 + 0.228 USD.
    mix.constraints().unwrap().1.verify(&Certificate::Optimal { point: point.clone(), weights, cost }).unwrap();
    let b = mix.batch(&point).unwrap();
    assert_eq!(b.metered_water_kg, r(114, 1));
    assert_eq!(b.total_water_kg, r(186, 1));
    assert_eq!(b.dosage_water_kg, r(150, 1));
    assert_eq!(b.batched_mass_kg, r(2286, 1));
    assert_eq!(b.volume_m3, R::ONE);
    assert_eq!(b.water_cementitious_ratio, r(1, 2));
    assert_eq!(b.scm_fraction, r(1, 2));
    assert_eq!(b.draws[2].batched_kg, r(1872, 1));
    assert_eq!(b.draws[2].ssd_kg, Some(r(1836, 1)));
    assert_eq!(b.draws[2].absolute_volume_m3, r(18, 25));
    assert_eq!(b.draws[2].free_water_kg, r(36, 1));
}

#[test]
fn wet_ssd_and_dry_aggregate_preserve_dosage_and_total_mass() {
    for (moisture, water) in [(r(1, 25), 114), (r(1, 50), 150), (R::ZERO, 186)] {
        let mut mix = fixture();
        mix.materials[2].kind = Kind::Aggregate { moisture, absorption: r(1, 50) };
        let (point, _, _) = optimum(&mix);
        let b = mix.batch(&point).unwrap();
        assert_eq!(b.metered_water_kg, r(water, 1));
        assert_eq!(b.batched_mass_kg, r(2286, 1));
        assert_eq!(b.total_water_kg, r(186, 1));
        assert_eq!(b.volume_m3, R::ONE);
        assert_eq!(b.dosage_water_kg, r(150, 1));
    }
}

#[test]
fn tighter_water_ratio_changes_binder_and_aggregate_proportions() {
    let mut mix = fixture();
    mix.max_water_cementitious_ratio = r(2, 5);
    let (point, _, _) = optimum(&mix);
    assert_eq!(point, vec![r(375, 2), r(375, 2), r(6925, 4), r(923, 8)]);
    let b = mix.batch(&point).unwrap();
    assert_eq!(b.cementitious_kg, r(375, 1));
    assert_eq!(b.water_cementitious_ratio, r(2, 5));
    assert_eq!(b.volume_m3, R::ONE);
}

#[test]
fn insufficient_cementitious_stock_has_an_independently_checked_farkas_proof() {
    let mut mix = fixture();
    mix.materials[0].available_dry_kg = r(100, 1);
    mix.materials[1].available_dry_kg = r(100, 1);
    let SolveOutcome::Complete(proof @ Certificate::Infeasible { .. }) = mix.solve(1024).unwrap() else {
        panic!("stock shortage must have a proof");
    };
    mix.constraints().unwrap().1.verify(&proof).unwrap();
}

#[test]
fn noncementitious_filler_cannot_satisfy_the_binder_floor() {
    let mut mix = fixture();
    mix.materials[0].available_dry_kg = r(200, 1);
    mix.materials[1].kind = Kind::Filler;
    assert!(matches!(mix.solve(1024).unwrap(), SolveOutcome::Complete(Certificate::Infeasible { .. })));
}

#[test]
fn fixed_recipe_with_excess_aggregate_water_is_infeasible() {
    let mut mix = fixture();
    mix.materials[0].minimum_dry_kg = r(150, 1);
    mix.materials[0].available_dry_kg = r(150, 1);
    mix.materials[1].minimum_dry_kg = r(150, 1);
    mix.materials[1].available_dry_kg = r(150, 1);
    mix.materials[2].kind = Kind::Aggregate { moisture: r(1, 5), absorption: r(1, 50) };
    assert!(matches!(mix.solve(1024).unwrap(), SolveOutcome::Complete(Certificate::Infeasible { .. })));
}

#[test]
fn source_minima_and_combined_scm_limit_are_enforced() {
    let mut mix = fixture();
    mix.materials[1].available_dry_kg = r(75, 1);
    mix.materials.insert(2, material("second-scm", Kind::Scm, r(2500, 1), r(3, 50)));
    mix.materials[2].minimum_dry_kg = r(75, 1);
    let (point, _, _) = optimum(&mix);
    assert_eq!(point[..3], [r(150, 1), r(75, 1), r(75, 1)]);
    assert_eq!(mix.batch(&point).unwrap().scm_fraction, r(1, 2));
}

#[test]
fn changed_recipe_or_certificate_is_rejected_without_a_solver_rerun() {
    let mix = fixture();
    let (point, weights, cost) = optimum(&mix);
    let (_, program) = mix.constraints().unwrap();
    let mut changed = point.clone();
    changed[3] = changed[3].checked_add(R::ONE).unwrap();
    assert_eq!(mix.batch(&changed).unwrap_err().code, RefusalCode::CertificateRejected);
    assert_eq!(
        program.verify(&Certificate::Optimal { point: changed, weights: weights.clone(), cost }).unwrap_err().code,
        RefusalCode::CertificateRejected
    );
    assert_eq!(
        program
            .verify(&Certificate::Optimal { point, weights, cost: cost.checked_sub(R::ONE).unwrap() })
            .unwrap_err()
            .code,
        RefusalCode::CertificateRejected
    );
}

#[test]
fn incomplete_search_never_claims_infeasibility_or_optimality() {
    assert_eq!(fixture().solve(0).unwrap_err().code, RefusalCode::SolveBudgetExhausted);
    let mix = fixture();
    for budget in 1..32 {
        match mix.solve(budget) {
            Ok(SolveOutcome::Budget(incumbent)) => {
                let b = mix.batch(&incumbent.point).unwrap();
                assert_eq!(b.cost_usd, incumbent.cost);
                if let Some(lower) = incumbent.lower_bound {
                    assert!(lower.value <= incumbent.cost);
                    let (_, p) = mix.constraints().unwrap();
                    assert_eq!(p.verified_lower_bound(lower.weights).unwrap().unwrap().value, lower.value);
                }
            }
            Ok(SolveOutcome::Complete(proof)) => mix.constraints().unwrap().1.verify(&proof).unwrap(),
            Err(e) => assert_eq!(e.code, RefusalCode::SolveBudgetExhausted),
        }
    }
}

#[test]
fn invalid_source_basis_bounds_and_duplicate_ids_refuse() {
    let mut mix = fixture();
    mix.materials[1].id = "cement".into();
    assert_eq!(mix.constraints().unwrap_err().code, RefusalCode::SolverInputRefused);
    let mut mix = fixture();
    mix.materials[0].density_kg_m3 = R::ZERO;
    assert_eq!(mix.constraints().unwrap_err().code, RefusalCode::SolverInputRefused);
    let mut mix = fixture();
    mix.materials[2].kind = Kind::Aggregate { moisture: r(-1, 100), absorption: R::ZERO };
    assert_eq!(mix.constraints().unwrap_err().code, RefusalCode::SolverInputRefused);
    let mut mix = fixture();
    mix.materials[0].minimum_dry_kg = r(20000, 1);
    assert_eq!(mix.constraints().unwrap_err().code, RefusalCode::SolverInputRefused);
}
