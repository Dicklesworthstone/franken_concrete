//! Thermal clocks and the fitted claim's full-history curing support are checked independently.
use fconc_core::maturity::{Applicability, Calibration, Clock, Curing, Exposure, Range, audit};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::Rational;

const H: i64 = 3_600_000_000;
fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}
fn n(x: i128) -> Rational {
    Rational::integer(x)
}
fn r(lo: i128, hi: i128) -> Range {
    Range { low: n(lo), high: n(hi) }
}
fn clock() -> Clock {
    Clock { datum_c: n(-10), reference_c: n(23) }
}
fn calibration() -> Calibration {
    Calibration {
        evidence: "fit".into(),
        mix_version: "A".into(),
        clock: clock(),
        w_cm: Range { low: q(4, 10), high: q(5, 10) },
        age_hours: r(12, 60),
        equivalent_hours: r(12, 96),
        temperature_c: r(5, 45),
        regime: "moist".into(),
        internal_rh: Range { low: q(9, 10), high: n(1) },
        ultimate_psi: n(6000),
        tau_hours: n(24),
        error_psi: n(120),
    }
}
fn segment(start: i64, end: i64, temp: i128, regime: &str, rh: Rational) -> Exposure {
    Exposure {
        start_us: start,
        end_us: end,
        logger: "logger-feed".into(),
        temperature_c: n(temp),
        curing: Some(Curing { record: "curing log".into(), regime: regime.into(), internal_rh: rh }),
    }
}
fn check(a: Applicability, code: RefusalCode, index: Option<usize>) {
    match a {
        Applicability::Refused { code: got, exposure, .. } => {
            assert_eq!(got, code);
            assert_eq!(exposure, index)
        }
        _ => panic!("unexpected supported strength"),
    }
}
#[test]
fn reference_clock_and_warm_acceleration_have_exact_strength_and_error_arithmetic() {
    for (temp, equivalent) in [(23, n(24)), (35, q(360, 11))] {
        let h = segment(0, 24 * H, temp, "moist", n(1));
        let a = audit("A", q(45, 100), 0, 24 * H, clock(), &[h], Some(&calibration())).unwrap();
        assert_eq!(a.final_clock.equivalent_hours, equivalent);
        let Applicability::Supported { psi, bounds_psi } = a.applicability else { panic!("supported") };
        let expected = if temp == 23 { n(3000) } else { q(45000, 13) };
        assert_eq!(psi, expected);
        assert_eq!(bounds_psi.low, expected.checked_sub(n(120)).unwrap());
        assert_eq!(bounds_psi.high, expected.checked_add(n(120)).unwrap());
    }
}
#[test]
fn twenty_paired_histories_keep_the_same_thermal_clock_and_refuse_drying_even_after_rewetting() {
    for seed in 0..20 {
        let start = seed * 101;
        let mid = start + (6 + seed % 12) * H;
        let end = start + 24 * H;
        let temp = i128::from(25 + seed);
        let assess = |regime, rh| {
            audit(
                "A",
                q(45, 100),
                start,
                end,
                clock(),
                &[segment(start, mid, temp, regime, rh), segment(mid, end, temp, "moist", n(1))],
                Some(&calibration()),
            )
            .unwrap()
        };
        let moist = assess("moist", n(1));
        assert!(matches!(moist.applicability, Applicability::Supported { .. }));
        for (regime, rh) in [("moist", q(1, 2)), ("unprotected", q(1, 2)), ("unprotected", n(1))] {
            let dry = assess(regime, rh);
            assert_eq!(dry.final_clock.equivalent_hours, moist.final_clock.equivalent_hours);
            assert_eq!(dry.trace[0].degree_hours, moist.trace[0].degree_hours);
            check(dry.applicability, RefusalCode::CuringApplicabilityUnsupported, Some(0));
        }
    }
}
#[test]
fn missing_moisture_calibration_or_qualified_mix_never_creates_strength() {
    let mut h = segment(0, 24 * H, 23, "moist", n(1));
    h.curing = None;
    let a = |mix, w, cal| audit(mix, w, 0, 24 * H, clock(), std::slice::from_ref(&h), cal).unwrap().applicability;
    check(a("A", q(45, 100), None), RefusalCode::MaturityUncalibrated, None);
    let c = calibration();
    check(a("A", q(45, 100), Some(&c)), RefusalCode::CuringApplicabilityUnsupported, Some(0));
    check(a("other", q(45, 100), Some(&c)), RefusalCode::OutsideValidityBox, None);
    check(a("A", q(51, 100), Some(&c)), RefusalCode::OutsideValidityBox, None);
}
#[test]
fn clock_refuses_missing_time_evidence_and_calibration_cannot_extrapolate_age() {
    let attempt = |hist: &[Exposure]| audit("A", q(45, 100), 0, 24 * H, clock(), hist, None);
    for (start, end) in [(1, 24 * H), (0, 24 * H - 1), (0, 24 * H + 1), (0, 0)] {
        assert_eq!(
            attempt(&[segment(start, end, 23, "moist", n(1))]).err().unwrap().code,
            RefusalCode::OutsideValidityBox
        );
    }
    let mut c = calibration();
    c.age_hours = r(672, 720);
    let h = segment(0, 24 * H, 23, "moist", n(1));
    let a = audit("A", q(45, 100), 0, 24 * H, clock(), &[h], Some(&c)).unwrap();
    check(a.applicability, RefusalCode::OutsideValidityBox, None);
}
