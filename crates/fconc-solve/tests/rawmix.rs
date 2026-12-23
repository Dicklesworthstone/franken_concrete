//! Raw-mix blends: one recipe that meets every supplied assay at the least cost, its proof, and limited stock.
use fconc_core::refusal::RefusalCode;
use fconc_core::units::Rational as R;
use fconc_solve::{
    Certificate,
    rawmix::{Assay, Band, Blend, Lot, Member},
};
use std::collections::BTreeMap;

fn r(n: i128) -> R {
    R::integer(n)
}
fn assay(cao: &str) -> Assay {
    Assay { cao: R::parse_decimal(cao).unwrap(), sio2: r(10), al2o3: r(10), fe2o3: r(4) }
}
fn example() -> Blend {
    let lot = |id: &str, cost| Lot {
        id: id.into(),
        tonnes: r(100),
        cost: r(cost),
        custody: "stock receipt".into(),
        loi_ref: "dry XRF/LOI".into(),
    };
    let scenario = |id: &str, a, b| Member {
        id: id.into(),
        support: "bench composite".into(),
        assays: BTreeMap::from([("limestone".to_string(), assay(a)), ("corrective".to_string(), assay(b))]),
    };
    Blend {
        tonnes: r(100),
        windows: [
            Band { low: r(60), high: r(100) },
            Band { low: R::new(1, 2).unwrap(), high: r(1) },
            Band { low: r(2), high: r(3) },
        ],
        floor_pct: [r(1); 3],
        lots: vec![lot("limestone", 10), lot("corrective", 14)],
        members: vec![scenario("A", "52.4", "32.4"), scenario("B", "55.9", "37.9")],
    }
}

#[test]
fn one_recipe_meets_both_joint_assays_at_the_exact_least_cost() {
    let mut b = example();
    let solved = b.solve(100).unwrap();
    let Certificate::Optimal { point, cost, .. } = solved.certificate else { panic!() };
    assert_eq!(point, [r(25), r(75)]);
    assert_eq!(cost, r(1300));
    assert_eq!(solved.checks[1][0], (r(100), R::new(212, 5).unwrap()));
    assert_eq!(solved.checks[0][1].0, R::new(5, 7).unwrap());
    b.members.pop();
    let Certificate::Optimal { point, cost, .. } = b.solve(100).unwrap().certificate else { panic!() };
    assert_eq!(point, [r(50), r(50)]);
    assert_eq!(cost, r(1200));
}

#[test]
fn zero_denominators_and_insufficient_inventory_cannot_certify_a_blend() {
    let mut b = example();
    for m in &mut b.members {
        for a in m.assays.values_mut() {
            a.fe2o3 = R::ZERO;
            a.al2o3 = R::ZERO;
        }
    }
    assert!(matches!(b.solve(100).unwrap().certificate, Certificate::Infeasible { .. }));
    let mut b = example();
    b.lots[0].tonnes = r(20);
    b.lots[1].tonnes = r(20);
    assert!(matches!(b.solve(100).unwrap().certificate, Certificate::Infeasible { .. }));
    let mut b = example();
    b.floor_pct[2] = R::ZERO;
    assert_eq!(b.solve(100).err().unwrap().code, RefusalCode::ModulusDenominatorFloor);
    let mut b = example();
    b.lots[0].custody.clear();
    assert_eq!(b.solve(100).err().unwrap().code, RefusalCode::KilnFeedWithoutCustody);
    let mut b = example();
    b.members.clear();
    assert_eq!(b.solve(100).err().unwrap().code, RefusalCode::FeasibilitySetUnstated);
}

#[test]
fn scarce_or_empty_cheap_stock_tightens_the_verified_incumbent_bound() {
    for (available, expected) in [(15, 1340), (0, 1400)] {
        let mut blend = example();
        blend.lots[0].tonnes = r(available);
        let (names, original) = blend.constraints().unwrap();
        let partial = (0..64)
            .find_map(|budget| match blend.solve_with_budget(budget) {
                Ok(fconc_solve::SolveOutcome::Budget(partial)) => Some(partial),
                Ok(_) => None,
                Err(e) => {
                    assert_eq!(e.code, RefusalCode::SolveBudgetExhausted);
                    None
                }
            })
            .expect("at least one budget interrupts after primal feasibility");
        assert!(original.inspect(&partial.point).unwrap().feasible);
        let bound = partial.lower_bound.unwrap();
        assert_eq!(bound.value, r(expected));
        assert!(bound.value <= partial.cost);
        let named: Vec<_> = names
            .iter()
            .zip(&bound.weights)
            .filter(|(_, w)| **w != R::ZERO)
            .map(|(name, w)| (name.as_str(), *w))
            .collect();
        assert_eq!(named, [("dry_tonnes.min", r(14)), ("lot[0].available", r(4))]);
        assert_eq!(original.verified_lower_bound(bound.weights.clone()).unwrap(), Some(bound));
    }
}
