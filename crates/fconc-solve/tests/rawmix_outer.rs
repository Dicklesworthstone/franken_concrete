//! Independent corner enumeration and physical-joint contrast for the enclosing-box certificate.
use fconc_core::units::Rational as R;
use fconc_solve::Certificate;
use fconc_solve::rawmix::{
    Assay, Band, Blend, Lot, Member,
    outer::{LotBox, OuterBox},
};
use std::collections::BTreeMap;

fn r(n: i128) -> R {
    R::integer(n)
}
fn a([c, s, al, f]: [i128; 4]) -> Assay {
    Assay { cao: r(c), sio2: r(s), al2o3: r(al), fe2o3: r(f) }
}
fn terms() -> (Blend, OuterBox) {
    let lot = |id: &str, available| Lot {
        id: id.to_string(),
        tonnes: r(available),
        cost: r(7),
        custody: "sim".into(),
        loi_ref: "dry".into(),
    };
    let blend = Blend {
        tonnes: r(10),
        windows: [Band { low: r(0), high: r(500) }, Band { low: r(0), high: r(8) }, Band { low: r(0), high: r(9) }],
        floor_pct: [r(1); 3],
        lots: vec![lot("a", 3), lot("b", 7)],
        members: vec![],
    };
    let bounds = OuterBox {
        support: "Sim".into(),
        assays: BTreeMap::from([
            ("a".into(), LotBox { low: a([40, 15, 8, 4]), high: a([65, 25, 16, 8]) }),
            ("b".into(), LotBox { low: a([25, 11, 4, 2]), high: a([41, 17, 8, 3]) }),
        ]),
    };
    (blend, bounds)
}

#[test]
fn sharp_bounds_equal_all_256_corners_of_two_independent_lots() {
    let (blend, bounds) = terms();
    let solved = blend.solve_outer(&bounds, 128).unwrap();
    let Certificate::Optimal { point, .. } = &solved.certificate else { panic!() };
    assert_eq!(point, &[r(3), r(7)]);
    let (_, model) = blend.outer_constraints(&bounds).unwrap();
    model.verify(&solved.certificate).unwrap();
    let checks = solved.checks.unwrap();
    let mut ratios: [Vec<R>; 3] = Default::default();
    let mut denominators: [Vec<R>; 3] = Default::default();
    for corner in 0..256 {
        let mut values = [0_i128; 4];
        for (i, lot) in blend.lots.iter().enumerate() {
            let b = &bounds.assays[&lot.id];
            for (k, slot) in values.iter_mut().enumerate() {
                let l = if (corner >> (4 * i + k)) & 1 == 0 { b.low } else { b.high };
                *slot += point[i].num() * [l.cao, l.sio2, l.al2o3, l.fe2o3][k].num();
            }
        }
        let [c, s, al, f] = values;
        let d100 = 280 * s + 118 * al + 65 * f;
        for (i, (num, den, scale)) in [(10000 * c, d100, 100), (s, al + f, 1), (al, f, 1)].into_iter().enumerate() {
            ratios[i].push(R::new(num, den).unwrap());
            denominators[i].push(R::new(den, 10 * scale).unwrap());
        }
    }
    for i in 0..3 {
        assert_eq!(checks[i].minimum, *ratios[i].iter().min().unwrap());
        assert_eq!(checks[i].maximum, *ratios[i].iter().max().unwrap());
        assert_eq!(checks[i].min_denominator_pct, *denominators[i].iter().min().unwrap());
    }
}

#[test]
fn box_infeasibility_can_coexist_with_feasible_joint_assays() {
    let (mut blend, mut bounds) = terms();
    blend.lots.truncate(1);
    blend.lots[0].tonnes = r(10);
    bounds.assays.remove("b");
    blend.windows[1].low = r(1);
    let solved = blend.solve_outer(&bounds, 128).unwrap();
    assert!(matches!(solved.certificate, Certificate::Infeasible { .. }));
    let (_, model) = blend.outer_constraints(&bounds).unwrap();
    model.verify(&solved.certificate).unwrap();
    for (id, assay) in [("first", a([40, 15, 8, 4])), ("second", a([45, 25, 16, 8]))] {
        blend.members.push(Member {
            id: id.into(),
            support: "joint blends".into(),
            assays: BTreeMap::from([("a".into(), assay)]),
        });
    }
    assert!(matches!(blend.solve(128).unwrap().certificate, Certificate::Optimal { .. }));
}

#[test]
fn invalid_bounds_refuse_and_denominator_floor_is_a_separate_certified_row() {
    let (blend, mut bounds) = terms();
    bounds.assays.get_mut("a").unwrap().high.fe2o3 = r(3);
    assert!(blend.outer_constraints(&bounds).is_err());
    bounds.assays.get_mut("a").unwrap().high.fe2o3 = r(8);
    for b in bounds.assays.values_mut() {
        b.low.fe2o3 = R::ZERO;
    }
    let solved = blend.solve_outer(&bounds, 128).unwrap();
    let Certificate::Infeasible { weights } = &solved.certificate else { panic!() };
    let i = solved.rows.iter().position(|n| n == "outer_box.am.denominator").unwrap();
    // The simplex can witness an earlier contradictory upper AM row instead.
    assert!(weights.iter().zip(&solved.rows).any(|(w, label)| *w > R::ZERO && label.starts_with("outer_box.am.")));
    let (_, model) = blend.outer_constraints(&bounds).unwrap();
    assert!(model.rows[i].a.iter().all(|v| *v == R::ZERO));
    assert_eq!(model.rows[i].limit, r(-10));
    model.verify(&solved.certificate).unwrap();
}
