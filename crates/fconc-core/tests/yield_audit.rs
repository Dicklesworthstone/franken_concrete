//! Known-answer yields and identifiability of plant-period cement differences.
use fconc_core::refusal::RefusalCode;
use fconc_core::units::Rational;
use fconc_core::yield_audit::{Bounds, Direction, Load, Stock, Support, WeighedCement, reconcile};
use std::collections::BTreeMap;

fn n(value: i128) -> Rational {
    Rational::integer(value)
}
fn q(num: i128, den: i128) -> Rational {
    Rational::new(num, den).unwrap()
}
fn point(value: i128) -> Bounds {
    Bounds::point(n(value))
}

fn scope() -> Support {
    Support { plant: "A".into(), silo: "C".into(), start_us: 2, end_us: 8 }
}

fn load() -> Load {
    Load {
        id: "ticket-1".into(),
        batched_us: 2,
        gross_lb: n(69500),
        tare_lb: n(30000),
        components_lb: BTreeMap::from([("cement".into(), q(28196, 5)), ("other".into(), n(33900))]),
        design_cement_lb: n(5600),
        ticketed_yd3: n(10),
        measured_pcf: n(148),
        reference_pcf: n(146),
    }
}

fn stock() -> Stock {
    Stock { opening_lb: point(10000), receipts_lb: n(5000), closing_lb: point(9200), other_withdrawals_lb: n(200) }
}

fn independent(net_lb: Bounds) -> WeighedCement {
    WeighedCement {
        support: scope(),
        evidence: "weigh-slip-1".into(),
        instrument: "bin".into(),
        load_ids: vec!["ticket-1".into()],
        net_lb,
    }
}

#[test]
fn fx_mat_yield_01_preserves_two_different_comparators() {
    let a = load().yield_comparison().unwrap();
    assert_eq!(a.batch_lb, n(39500));
    assert_eq!(a.measured_yd3, q(9875, 999));
    assert_eq!(a.reference_yd3, q(19750, 1971));
    assert_eq!(a.density_difference_yd3, q(9875, 72927));
    assert_eq!(a.ticket_shortage_yd3, q(115, 999));
    assert_eq!(a.relative_yield, q(1975, 1998));
    assert_eq!(a.mass_residual_lb, q(-196, 5));
    let mut overyield = load();
    overyield.measured_pcf = n(146);
    let a = overyield.yield_comparison().unwrap();
    assert_eq!(a.density_difference_yd3, Rational::ZERO);
    assert!(a.ticket_shortage_yd3 < Rational::ZERO);
}

#[test]
fn identical_raw_ticket_can_mean_high_indication_or_real_excess() {
    let raw = reconcile(&scope(), "hopper", &[load()], &stock(), None).unwrap();
    assert_eq!(raw.indicated_minus_design_lb, q(196, 5));
    assert_eq!(raw.stock_use_lb, point(5600));
    assert_eq!(raw.stock_minus_indicated_lb, Bounds::point(q(-196, 5)));
    assert!(raw.separated.is_none());
    let measured =
        |lb| reconcile(&scope(), "hopper", &[load()], &stock(), Some(&independent(lb))).unwrap().separated.unwrap();
    let indicated_high = measured(point(5600));
    assert_eq!(indicated_high.indication_minus_weighed_lb.direction(), Direction::Above);
    assert_eq!(indicated_high.weighed_minus_design_lb.direction(), Direction::Equal);
    let overbatch = measured(Bounds::point(q(28196, 5)));
    assert_eq!(overbatch.indication_minus_weighed_lb.direction(), Direction::Equal);
    assert_eq!(overbatch.weighed_minus_design_lb.direction(), Direction::Above);
    assert_eq!(overbatch.stock_minus_weighed_lb.direction(), Direction::Below);
    let uncertain = measured(Bounds { low: n(5500), high: n(5700) });
    assert_eq!(uncertain.indication_minus_weighed_lb.direction(), Direction::NonIdentifiable);
    assert_eq!(uncertain.weighed_minus_design_lb.direction(), Direction::NonIdentifiable);
}

#[test]
fn interval_residuals_leave_the_raw_stock_observations_intact() {
    let stock = Stock {
        opening_lb: Bounds { low: n(100), high: n(105) },
        closing_lb: Bounds { low: n(112), high: n(119) },
        receipts_lb: n(7),
        other_withdrawals_lb: n(1),
    };
    let a = reconcile(&scope(), "hopper", &[load()], &stock, None).unwrap();
    assert_eq!(a.stock_use_lb, Bounds { low: n(-13), high: n(-1) });
    assert_eq!(stock.opening_lb.low, n(100));
    assert_eq!(Bounds { low: n(0), high: n(3) }.direction(), Direction::NonIdentifiable);
    assert_eq!(Bounds { low: n(-2), high: n(0) }.direction(), Direction::NonIdentifiable);
}

#[test]
fn aggregate_coverage_requires_the_same_load_set_and_independent_instrument() {
    let mut second = load();
    second.id = "ticket-2".into();
    second.batched_us = 7;
    let loads = [load(), second];
    let mut w = independent(point(11200));
    let check = |w: &WeighedCement| reconcile(&scope(), "hopper", &loads, &stock(), Some(w));
    assert_eq!(check(&w).err().unwrap().code, RefusalCode::OutsideValidityBox);
    w.load_ids.insert(0, "ticket-2".into());
    let result = check(&w).unwrap();
    assert_eq!(result.yields.len(), 2);
    assert_eq!(result.design_cement_lb, n(11200));
    w.load_ids.push("ticket-2".into());
    assert!(check(&w).is_err());
    w.load_ids.pop();
    w.support.silo = "other silo".into();
    assert!(check(&w).is_err());
    w.support = scope();
    w.instrument = " hopper ".into();
    assert!(check(&w).is_err());
    w.instrument = "independent".into();
    w.net_lb = Bounds { low: n(12000), high: n(11200) };
    assert!(check(&w).is_err());
}

#[test]
fn invalid_loads_and_periods_cannot_enter_a_supported_total() {
    let check = |v: &[Load]| reconcile(&scope(), "hopper", v, &stock(), None);
    assert!(check(&[load(), load()]).is_err());
    let mut bad = load();
    bad.batched_us = 8;
    assert!(check(&[bad]).is_err());
    let mut bad = load();
    bad.components_lb.remove("cement");
    assert!(check(&[bad]).is_err());
    let mut bad = load();
    bad.measured_pcf = n(0);
    assert!(check(&[bad]).is_err());
    let mut bad = load();
    bad.gross_lb = bad.tare_lb;
    assert!(check(&[bad]).is_err());
}

mod checkweights {
    use super::*;
    use fconc_core::yield_audit::calibration::{CheckPoint, Estimate, ScaleCurve, reconcile_with_curves};

    fn curve(id: &str, start: i64, end: i64) -> ScaleCurve {
        ScaleCurve {
            id: id.into(),
            plant: "A".into(),
            scale: "hopper".into(),
            checked_us: 0,
            valid_from_us: start,
            valid_until_us: end,
            capacity_lb: n(10000),
            test_weights_lb: n(1000),
            error_lb: n(0),
            drift_lb_per_day: n(0),
            points: vec![
                CheckPoint { applied_lb: n(0), indicated_lb: n(0), substitution_ref: None },
                CheckPoint { applied_lb: n(5000), indicated_lb: n(5035), substitution_ref: Some("strain-1".into()) },
                CheckPoint { applied_lb: n(10000), indicated_lb: n(10070), substitution_ref: Some("strain-2".into()) },
            ],
        }
    }

    #[test]
    fn piecewise_inverse_interpolates_between_the_bracketing_steps_only() {
        let mut c = curve("old", 0, 8);
        c.points[1].indicated_lb = n(5100);
        let mut a = load();
        a.components_lb.insert("cement".into(), n(7585));
        let independent = independent(point(7300));
        let (raw, calibration) =
            reconcile_with_curves(&scope(), "hopper", &[a], &stock(), Some(&independent), &[c]).unwrap();
        let p = calibration.period.unwrap();
        assert_eq!(raw.indicated_cement_lb, n(7585));
        assert_eq!(p.cement_lb, point(7500));
        assert_eq!(p.indicated_minus_calibrated_lb, point(85));
        assert_eq!(p.weighed_minus_calibrated_lb, Some(point(-200)));
        assert_eq!(raw.separated.unwrap().weighed_minus_design_lb, point(1700));
    }

    #[test]
    fn drift_grows_with_time_and_the_error_of_one_scale_accumulates_for_every_load() {
        let day = 86_400_000_000;
        let mut s = scope();
        s.start_us = 0;
        s.end_us = 3 * day;
        let mut c = curve("check-at-zero", 0, s.end_us);
        c.error_lb = n(2);
        c.drift_lb_per_day = n(1);
        let mut a = load();
        a.batched_us = day;
        let mut b = load();
        b.batched_us = 2 * day;
        b.id = "ticket-2".into();
        let (_, corrected) = reconcile_with_curves(&s, "hopper", &[a, b], &stock(), None, &[c]).unwrap();
        assert_eq!(corrected.period.unwrap().cement_lb, Bounds { low: n(11193), high: n(11207) });
    }

    #[test]
    fn prospective_revision_never_backfills_a_load_or_revives_a_superseded_curve() {
        let mut old = curve("original", 3, 100);
        old.points[2].indicated_lb = n(10000);
        let mut new = curve("replacement", 5, 7);
        new.checked_us = 5;
        let loads: Vec<_> = (2..8)
            .map(|t| {
                let mut l = load();
                l.id = t.to_string();
                l.batched_us = t;
                l
            })
            .collect();
        let (_, audit) = reconcile_with_curves(&scope(), "hopper", &loads, &stock(), None, &[new, old]).unwrap();
        assert!(audit.period.is_none());
        assert!(matches!(audit.loads[0].estimate, Estimate::Unverified("NoEffectiveCurve")));
        assert_eq!(audit.loads[1].curve.as_deref(), Some("original"));
        assert_eq!(audit.loads[3].curve.as_deref(), Some("replacement"));
        assert!(matches!(audit.loads[3].estimate,Estimate::Supported{nominal_lb,..} if nominal_lb==n(5600)));
        assert!(matches!(audit.loads[5].estimate, Estimate::Unverified("Expired")));
    }

    #[test]
    fn exact_endpoints_are_supported_but_neither_end_is_extrapolated() {
        let mut c = curve("curve", 0, 8);
        c.points[0].applied_lb = n(100);
        c.points[0].indicated_lb = n(111);
        let loads: Vec<_> = [n(110), n(111), n(10070), q(100701, 10)]
            .into_iter()
            .enumerate()
            .map(|(i, r)| {
                let mut l = load();
                l.id = i.to_string();
                l.components_lb.insert("cement".into(), r);
                l
            })
            .collect();
        let (_, report) = reconcile_with_curves(&scope(), "hopper", &loads, &stock(), None, &[c]).unwrap();
        assert!(report.period.is_none());
        assert!(matches!(report.loads[0].estimate, Estimate::Unverified("OutsideIndicatedRange")));
        assert!(matches!(report.loads[1].estimate, Estimate::Supported{nominal_lb,..} if nominal_lb==n(100)));
        assert!(matches!(report.loads[2].estimate, Estimate::Supported{nominal_lb,..} if nominal_lb==n(10000)));
        assert!(matches!(report.loads[3].estimate, Estimate::Unverified("OutsideIndicatedRange")));
    }

    #[test]
    fn certificate_load_and_evidence_failures_refuse_110() {
        let check = |rows: &[ScaleCurve]| {
            reconcile_with_curves(&scope(), "hopper", &[load()], &stock(), None, rows).err().unwrap().code
        };
        let mut c = curve("c", 0, 8);
        c.test_weights_lb = n(999);
        assert_eq!(check(&[c]), RefusalCode::BatchToleranceExceeded);
        let mut c = curve("c", 0, 8);
        c.points[2].substitution_ref = None;
        assert_eq!(check(&[c]), RefusalCode::BatchToleranceExceeded);
        let mut c = curve("c", 0, 8);
        c.points[2].indicated_lb = c.points[1].indicated_lb;
        assert_eq!(check(&[c]), RefusalCode::BatchToleranceExceeded);
        let mut c = curve("c", 0, 8);
        c.checked_us = 3;
        assert_eq!(check(&[c]), RefusalCode::BatchToleranceExceeded);
        assert_eq!(check(&[curve("a", 0, 8), curve("b", 0, 8)]), RefusalCode::BatchToleranceExceeded);
    }
}
