//! Tests for `KILL-CONS-1` / `FX-KILL-CONS-01` (`fconc_core::kill_cons`) and `FCONC-REF-452` (`fconc_core::solver`).

use fconc_core::kill_cons::{
    KillCons1Verdict, ReconcilerReceiptClaim, TenantQualificationInput, assert_reconciler_conclusion,
    evaluate_kill_cons_1, noise_threshold,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::solver::{Sense, check_verified_gap};
use fconc_core::units::Rational;

fn rat(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn sample_input(usage: i128, point_num: i128, lcb_num: i128) -> TenantQualificationInput {
    TenantQualificationInput {
        tenant: "tenant-alpha".to_owned(),
        plant: "plant-01".to_owned(),
        period: "2026-Q3".to_owned(),
        next_period: "2026-Q4".to_owned(),
        monthly_cement_usage: rat(usage, 1),
        noise_point_estimate: rat(point_num, 1000),
        noise_lcb_90: rat(lcb_num, 1000),
        separating_measurement: "dedicated silo load-cell reconciliation audit".to_owned(),
    }
}

#[test]
fn fx_kill_cons_01_not_run_without_tenant_export() {
    let v = evaluate_kill_cons_1(None).unwrap();
    assert_eq!(v, KillCons1Verdict::NotRun { reason: "no_tenant" });
    assert_reconciler_conclusion(&v, ReconcilerReceiptClaim::AttributionRefusedPendingEvidence).unwrap();
    let err = assert_reconciler_conclusion(&v, ReconcilerReceiptClaim::NoValueWithoutEquivalenceBound).unwrap_err();
    assert_eq!(err.code, RefusalCode::NoValueFromInconclusive);
    assert_eq!(err.code.exit(), 3);
}

#[test]
fn fx_kill_cons_01_lcb_above_one_percent_records_kill_only_ie() {
    // Usage = 1000 t; point = 18.5 t (1.85%); 90% LCB = 10.5 t (1.05% > 1%).
    let inp = sample_input(1000, 18_500, 10_500);
    let v = evaluate_kill_cons_1(Some(&inp)).unwrap();
    match &v {
        KillCons1Verdict::InsufficientEvidenceRecord {
            ie_only,
            kills_fired,
            other_quarantines,
            lcb_fraction,
            point_fraction,
            refused_attribution_scope,
            shipped_fallback,
            next_action,
        } => {
            assert!(*ie_only);
            assert_eq!(*kills_fired, 0);
            assert_eq!(*other_quarantines, 0);
            assert!(*lcb_fraction > noise_threshold());
            assert_eq!(*lcb_fraction, rat(21, 2000));
            assert_eq!(*point_fraction, rat(37, 2000));
            assert!(refused_attribution_scope.contains("tenant-alpha"));
            assert!(refused_attribution_scope.contains("plant-01"));
            assert!(refused_attribution_scope.contains("2026-Q3"));
            assert!(shipped_fallback.contains("money chain"));
            assert!(next_action.contains("dedicated silo load-cell reconciliation audit"));
            assert!(next_action.contains("2026-Q4"));
        }
        other => panic!("expected InsufficientEvidenceRecord, got {other:?}"),
    }
    assert_reconciler_conclusion(&v, ReconcilerReceiptClaim::AttributionRefusedPendingEvidence).unwrap();
    assert_reconciler_conclusion(&v, ReconcilerReceiptClaim::RawResidualAndMoneyChainOnly).unwrap();
    let err = assert_reconciler_conclusion(&v, ReconcilerReceiptClaim::NoValueWithoutEquivalenceBound).unwrap_err();
    assert_eq!(err.code, RefusalCode::NoValueFromInconclusive);
    assert_eq!(err.code.exit(), 3);
}

#[test]
fn fx_kill_cons_01_point_above_one_percent_with_lcb_at_or_below_records_nothing() {
    // Usage = 1000 t; point = 14.0 t (1.4% > 1%); 90% LCB = 9.5 t (0.95% <= 1%).
    let inp = sample_input(1000, 14_000, 9_500);
    let v = evaluate_kill_cons_1(Some(&inp)).unwrap();
    assert_eq!(
        v,
        KillCons1Verdict::NoRecordNextPeriod {
            lcb_fraction: rat(19, 2000),
            point_fraction: rat(7, 500),
            next_period: "2026-Q4".to_owned(),
        }
    );
    // Exact boundary: 90% LCB == exactly 1.00% (10.0 t / 1000 t) also does not trigger IE record.
    let at_boundary = sample_input(1000, 12_000, 10_000);
    let vb = evaluate_kill_cons_1(Some(&at_boundary)).unwrap();
    assert_eq!(
        vb,
        KillCons1Verdict::NoRecordNextPeriod {
            lcb_fraction: rat(1, 100),
            point_fraction: rat(3, 250),
            next_period: "2026-Q4".to_owned(),
        }
    );
    // Calling reconciler "no value" on inconclusive next-period window also refuses 409 (exit 3).
    let err = assert_reconciler_conclusion(&v, ReconcilerReceiptClaim::NoValueWithoutEquivalenceBound).unwrap_err();
    assert_eq!(err.code, RefusalCode::NoValueFromInconclusive);
    assert_eq!(err.code.exit(), 3);
}

#[test]
fn fx_kill_cons_01_rejects_malformed_inputs() {
    let mut bad_lcb = sample_input(1000, 8_000, 9_000);
    assert_eq!(evaluate_kill_cons_1(Some(&bad_lcb)).unwrap_err().code, RefusalCode::SupportMismatch);
    bad_lcb.noise_lcb_90 = rat(5_000, 1000);
    bad_lcb.monthly_cement_usage = Rational::ZERO;
    assert_eq!(evaluate_kill_cons_1(Some(&bad_lcb)).unwrap_err().code, RefusalCode::SupportMismatch);
    let mut blank = sample_input(1000, 12_000, 11_000);
    blank.separating_measurement = "   ".to_owned();
    assert_eq!(evaluate_kill_cons_1(Some(&blank)).unwrap_err().code, RefusalCode::SupportMismatch);
    let mut untrimmed = sample_input(1000, 12_000, 11_000);
    untrimmed.tenant = " tenant-alpha ".to_owned();
    assert_eq!(evaluate_kill_cons_1(Some(&untrimmed)).unwrap_err().code, RefusalCode::SupportMismatch);
    let mut ctrl = sample_input(1000, 12_000, 11_000);
    ctrl.plant = "plant\n01".to_owned();
    assert_eq!(evaluate_kill_cons_1(Some(&ctrl)).unwrap_err().code, RefusalCode::SupportMismatch);
}

#[test]
fn solver_verified_gap_enforces_exact_bound_and_refuses_452() {
    use fconc_core::solver::max_gap_from_bps;
    assert_eq!(max_gap_from_bps(200).unwrap(), rat(2, 100));
    assert_eq!(max_gap_from_bps(0).unwrap(), Rational::ZERO);
    // 2% max gap (200 bps): incumbent 102, verified bound 100 -> gap = 2/100 == max -> passes.
    let ok = check_verified_gap(Sense::Minimize, rat(102, 1), rat(100, 1), rat(2, 100)).unwrap();
    assert_eq!(ok.relative_gap, rat(1, 50));

    // Incumbent 10201/100, bound 100 -> gap = 201/10000 > 2/100 -> refuses FCONC-REF-452 (exit 4).
    let err = check_verified_gap(Sense::Minimize, rat(10_201, 100), rat(100, 1), rat(2, 100)).unwrap_err();
    assert_eq!(err.code, RefusalCode::GapAboveBound);
    assert_eq!(err.code.exit(), 4);

    // Maximization sense: incumbent 97, verified upper bound 100, max gap 2% -> gap = 3/100 -> refuses 452.
    let max_err = check_verified_gap(Sense::Maximize, rat(97, 1), rat(100, 1), rat(2, 100)).unwrap_err();
    assert_eq!(max_err.code, RefusalCode::GapAboveBound);
    assert_eq!(max_err.code.exit(), 4);

    // Zero-objective instance uses max(|bound|, 1) = 1 without division by zero.
    let zero_ok = check_verified_gap(Sense::Minimize, Rational::ZERO, Rational::ZERO, Rational::ZERO).unwrap();
    assert_eq!(zero_ok.relative_gap, Rational::ZERO);
    let zero_fail = check_verified_gap(Sense::Minimize, rat(1, 1000), Rational::ZERO, Rational::ZERO).unwrap_err();
    assert_eq!(zero_fail.code, RefusalCode::GapAboveBound);

    // Inverted bound relative to sense refuses SupportMismatch (171).
    let inv = check_verified_gap(Sense::Minimize, rat(99, 1), rat(100, 1), rat(2, 100)).unwrap_err();
    assert_eq!(inv.code, RefusalCode::SupportMismatch);
}
