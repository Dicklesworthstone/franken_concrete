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
