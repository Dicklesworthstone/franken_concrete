//! Unit and known-answer tests for `fconc_core::numprof` (`GATE-NUMPROF-01`, `FX-NUM-PROFILE-01`).

use fconc_core::blake3::ContentHash;
use fconc_core::det::{ToolchainChannel, ToolchainPin};
use fconc_core::numprof::{
    DeterminismClass, FloatRules, FmaPolicy, MathImplId, NumericProfile, ProfileReplayStatus, ReductionOrder,
    ThresholdDecision, canonicalize_float, decide_threshold, run_fx_num_profile_01, sum_pairwise, sum_sequential,
    verify_certificate_profile,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::exact::Rational;

fn pin(target: &str) -> ToolchainPin {
    ToolchainPin { channel: ToolchainChannel::Stable, version: "1.95.0".to_owned(), target: target.to_owned() }
}

#[test]
fn certificate_without_profile_or_digest_refuses_241_exit_8() {
    let prof = NumericProfile::bitwise_portable(pin("x86_64-unknown-linux-gnu"), Rational::new(1, 1_000_000_000).unwrap()).unwrap();
    let e_none_digest = verify_certificate_profile(DeterminismClass::BitwisePortable, Some(&prof), None, "x86_64-unknown-linux-gnu").unwrap_err();
    assert_eq!((e_none_digest.code, e_none_digest.code.number(), e_none_digest.code.exit()), (RefusalCode::NumericProfileMissing, 241, 8));

    let e_zero = verify_certificate_profile(DeterminismClass::BitwisePortable, Some(&prof), Some(ContentHash([0; 32])), "x86_64-unknown-linux-gnu").unwrap_err();
    assert_eq!((e_zero.code, e_zero.code.number(), e_zero.code.exit()), (RefusalCode::NumericProfileMissing, 241, 8));

    let e_none_prof = verify_certificate_profile(DeterminismClass::BitwisePortable, None, Some(prof.digest()), "x86_64-unknown-linux-gnu").unwrap_err();
    assert_eq!((e_none_prof.code, e_none_prof.code.number(), e_none_prof.code.exit()), (RefusalCode::NumericProfileMissing, 241, 8));
}

#[test]
fn class_exceeding_profile_thread_variant_and_digest_mismatch_refuse_220_or_222() {
    let per_isa = NumericProfile::deterministic_per_isa(
        pin("x86_64-unknown-linux-gnu"),
        vec!["fma".to_owned()],
        FmaPolicy::Allowed,
        Rational::new(1, 1_000_000).unwrap(),
    )
    .unwrap();
    // Claiming BitwisePortable on a DeterministicPerIsa profile refuses 220 (exit 8).
    let err = verify_certificate_profile(
        DeterminismClass::BitwisePortable,
        Some(&per_isa),
        Some(per_isa.digest()),
        "x86_64-unknown-linux-gnu",
    )
    .unwrap_err();
    assert_eq!((err.code, err.code.number(), err.code.exit()), (RefusalCode::DeterminismClassExceeded, 220, 8));

    // ThreadVariant is never certifiable (220).
    let tv = verify_certificate_profile(
        DeterminismClass::ThreadVariant,
        Some(&per_isa),
        Some(per_isa.digest()),
        "x86_64-unknown-linux-gnu",
    )
    .unwrap_err();
    assert_eq!((tv.code, tv.code.number(), tv.code.exit()), (RefusalCode::DeterminismClassExceeded, 220, 8));

    // Tampered profile digest refuses 222 (exit 8).
    let mut bad_digest = per_isa.digest();
    bad_digest.0[0] ^= 0xff;
    let dm = verify_certificate_profile(
        DeterminismClass::DeterministicPerIsa,
        Some(&per_isa),
        Some(bad_digest),
        "x86_64-unknown-linux-gnu",
    )
    .unwrap_err();
    assert_eq!((dm.code, dm.code.number(), dm.code.exit()), (RefusalCode::DigestMismatch, 222, 8));

    // BitwisePortable with FMA allowed or platform libm refuses 220.
    let bad_bp = NumericProfile {
        class: DeterminismClass::BitwisePortable,
        math: MathImplId::new(MathImplId::STD_PINNED_V1).unwrap(),
        toolchain: pin("x86_64-unknown-linux-gnu"),
        target_features: vec![],
        fma: FmaPolicy::Allowed,
        reduction: ReductionOrder::Sequential,
        nan_zero_subnormal: FloatRules::portable(),
        threshold_eps: Rational::from_integer(0),
    };
    assert_eq!(bad_bp.validate().unwrap_err().code, RefusalCode::DeterminismClassExceeded);
}

#[test]
fn deterministic_per_isa_on_other_isa_is_reported_and_never_relabelled_portable() {
    let per_isa = NumericProfile::deterministic_per_isa(
        pin("x86_64-unknown-linux-gnu"),
        vec!["avx2".to_owned(), "fma".to_owned()],
        FmaPolicy::Allowed,
        Rational::new(1, 1_000_000).unwrap(),
    )
    .unwrap();
    let d = per_isa.digest();
    assert_eq!(
        verify_certificate_profile(DeterminismClass::DeterministicPerIsa, Some(&per_isa), Some(d), "x86_64-unknown-linux-gnu").unwrap(),
        ProfileReplayStatus::SameIsaDeterministic { target: "x86_64-unknown-linux-gnu".to_owned(), profile_digest: d }
    );
    assert_eq!(
        verify_certificate_profile(DeterminismClass::DeterministicPerIsa, Some(&per_isa), Some(d), "aarch64-apple-darwin").unwrap(),
        ProfileReplayStatus::DifferentIsaNotRelabelled {
            recorded_target: "x86_64-unknown-linux-gnu".to_owned(),
            runner_target: "aarch64-apple-darwin".to_owned(),
            profile_digest: d,
        }
    );
}

#[test]
fn fx_num_profile_01_all_five_failure_modes_and_portable_float_rules() {
    let rep = run_fx_num_profile_01().unwrap();
    assert_eq!(rep.fcr_exact_floor, Rational::new(113_802, 25).unwrap());
    assert_eq!(rep.threshold_below_1ulp, ThresholdDecision::ThresholdAdjacentExact { exact_meets_or_exceeds: false });
    assert_eq!(rep.threshold_exact_floor, ThresholdDecision::ThresholdAdjacentExact { exact_meets_or_exceeds: true });
    assert_eq!(rep.threshold_no_recheck, ThresholdDecision::IndeterminateNoExactRecheck);
    assert_eq!(rep.cancellation_float_bits, 0.0_f64.to_bits());
    assert_eq!(rep.cancellation_exact, Rational::from_integer(1));
    assert_eq!(rep.overflow_float_bits, f64::INFINITY.to_bits());
    assert_eq!(rep.subnormal_float_bits, (f64::MIN_POSITIVE / 2.0_f64).to_bits());
    assert_ne!(rep.subnormal_float_bits, 0, "subnormals must never be flushed to zero");
    assert_eq!(rep.neg_zero_canonical_bits, 0.0_f64.to_bits());
    assert_eq!(rep.ill_cond_exact, [Rational::from_integer(1), Rational::from_integer(1)]);
    assert_ne!(f64::from_bits(rep.ill_cond_float_bits[1]), 1.0_f64, "ill-conditioned float solve must exhibit error");
    assert_eq!(rep.reduction_forward_bits, 0.0_f64.to_bits());
    assert_eq!(rep.reduction_permuted_bits, 1.0_f64.to_bits());
    assert_eq!(rep.reduction_exact, Rational::from_integer(1));

    // NaN refuses 220; pairwise reduction is deterministic and handles NaN cleanly.
    assert_eq!(canonicalize_float(f64::NAN).unwrap_err().code, RefusalCode::DeterminismClassExceeded);
    assert_eq!(decide_threshold(f64::NAN, 1.0, 1e-9, None::<fn() -> bool>).unwrap_err().code, RefusalCode::DeterminismClassExceeded);
    assert_eq!(sum_sequential(&[-0.0_f64, 0.0_f64]).unwrap().to_bits(), 0.0_f64.to_bits());
    assert_eq!(sum_pairwise(&[1.0, 2.0, 3.0, 4.0, 5.0]).unwrap(), 15.0);
    // Repeated runs yield byte-identical portable digest.
    let rep2 = run_fx_num_profile_01().unwrap();
    assert_eq!(rep.portable_digest, rep2.portable_digest);

    // Fresh-eyes regressions: DefiniteBelow / DefiniteAbove / above_1ulp, Exact rejecting float math, blank runner_target.
    assert_eq!(decide_threshold(4500.0, 4552.08, 1e-9, Some(|| true)).unwrap(), ThresholdDecision::DefiniteBelow);
    assert_eq!(decide_threshold(4600.0, 4552.08, 1e-9, Some(|| false)).unwrap(), ThresholdDecision::DefiniteAbove);
    let above_1ulp = f64::from_bits(4552.08_f64.to_bits() + 1);
    assert_eq!(
        decide_threshold(above_1ulp, 4552.08, 1e-9, Some(|| true)).unwrap(),
        ThresholdDecision::ThresholdAdjacentExact { exact_meets_or_exceeds: true }
    );
    let bad_exact = NumericProfile {
        class: DeterminismClass::Exact,
        math: MathImplId::new(MathImplId::STD_PINNED_V1).unwrap(),
        toolchain: pin("x86_64-unknown-linux-gnu"),
        target_features: vec![],
        fma: FmaPolicy::Forbidden,
        reduction: ReductionOrder::Sequential,
        nan_zero_subnormal: FloatRules::portable(),
        threshold_eps: Rational::from_integer(0),
    };
    assert_eq!(bad_exact.validate().unwrap_err().code, RefusalCode::DeterminismClassExceeded);
    let ok_exact = NumericProfile::exact(pin("x86_64-unknown-linux-gnu"));
    assert_eq!(
        verify_certificate_profile(DeterminismClass::Exact, Some(&ok_exact), Some(ok_exact.digest()), "   ")
            .unwrap_err()
            .code,
        RefusalCode::DeterminismClassExceeded
    );
}
