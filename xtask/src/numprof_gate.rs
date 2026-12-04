//! `GATE-NUMPROF-01` (M0 toy leg; plan P2 §12.5, ADR-LEDGER-04, INV-LEDGER-5, GPR A09, IR-23): `check-numprof`.
//!
//! Runs `FX-NUM-PROFILE-01` on `fconc_core::numprof` across all five failure modes:
//! 1. Threshold-adjacent decision (1 ulp below and at the exact E242/E243 f′cr floor `4552.08 = 113802/25` psi),
//!    resolved by exact rational re-check (and `IndeterminateNoExactRecheck` when no exact re-check exists).
//! 2. Catastrophic cancellation (`(1e16 + 1.0) - 1e16 == 0.0` in float vs exact `1` in `Rational`).
//! 3. Overflow, subnormal preservation (`f64::MIN_POSITIVE / 2.0 != 0.0`), `-0.0 -> +0.0` canonicalization, and `NaN` refusal (220).
//! 4. Ill-conditioned 2x2 solve (`[[1, 1], [1, 1 + 10^-15]] x = [2, 2 + 10^-15]` -> exact `[1, 1]` vs deterministic non-FMA float bits
//!    `0x3ff3333333333333` / `0x3fe999999999999a`, matching `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu` bit-for-bit).
//! 5. Reduction-order permutation (`[1e16, 1.0, -1e16]` vs `[-1e16, 1e16, 1.0]` vs exact `1`).
//!
//! Also verifies certificate profile binding: missing/zero profile digest refuses `241` (exit 8), digest mismatch
//! refuses `222` (exit 8), `ThreadVariant` or exceeding profile class refuses `220` (exit 8), and a `DeterministicPerIsa`
//! profile replayed on the other ISA returns `DifferentIsaNotRelabelled` (never relabelled `BitwisePortable`).

use fconc_core::blake3::ContentHash;
use fconc_core::det::{ToolchainChannel, ToolchainPin};
use fconc_core::numprof::{
    DeterminismClass, FmaPolicy, FxNumProfile01Report, NumProfError, NumericProfile, ProfileReplayStatus,
    ThresholdDecision, canonicalize_float, run_fx_num_profile_01, verify_certificate_profile,
};
use fconc_core::units::exact::Rational;

use super::{CheckRun, violation};

/// Source inputs hashed into `GATE-NUMPROF-01`'s `FMT-GATEREC-1` record.
pub const SOURCES: [&str; 2] = ["crates/fconc-core/src/numprof.rs", "crates/fconc-core/src/det.rs"];

const NUMPROF: (&str, &str, i32) = ("GATE-NUMPROF-01", "NumProfFixtureFailed", 8);

/// Expected cross-ISA IEEE-754 bits for `FX-NUM-PROFILE-01`'s non-FMA ill-conditioned 2x2 float solve
/// (verified independently on `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu`).
const EXPECTED_ILL_COND_BITS: [u64; 2] = [0x3ff3_3333_3333_3333, 0x3fe9_9999_9999_999a];

/// Pluggable certificate-profile verifier for planted-negative gate records.
pub type VerifyCertFn = dyn Fn(DeterminismClass, Option<&NumericProfile>, Option<ContentHash>, &str) -> Result<ProfileReplayStatus, NumProfError>;

fn pin(target: &str) -> ToolchainPin {
    ToolchainPin { channel: ToolchainChannel::Stable, version: "1.95.0".to_owned(), target: target.to_owned() }
}

/// Runs `GATE-NUMPROF-01` (M0 toy leg) against `fconc_core::numprof`.
#[must_use]
pub fn check_numprof() -> CheckRun {
    check_numprof_with(&verify_certificate_profile, &run_fx_num_profile_01)
}

/// Runs `GATE-NUMPROF-01` with pluggable verifiers for planted-negative testing.
#[must_use]
pub fn check_numprof_with(
    verify_cert: &VerifyCertFn,
    run_fx: &dyn Fn() -> Result<FxNumProfile01Report, NumProfError>,
) -> CheckRun {
    let mut run = CheckRun::default();

    // 1. Run FX-NUM-PROFILE-01 across all five failure modes and check cross-ISA pinned IEEE-754 bit patterns.
    let mut modes_ok = 0usize;
    let mut digest_hex = String::new();
    match run_fx() {
        Err(err) => {
            run.violations.push(violation(NUMPROF, format!("FX-NUM-PROFILE-01 failed to execute: {err}")));
        }
        Ok(rep) => {
            digest_hex = rep.portable_digest.to_hex();
            // Mode 1: threshold-adjacent f′cr 1-ulp check.
            if rep.fcr_exact_floor == Rational::new(113_802, 25).expect("113802/25")
                && rep.threshold_below_1ulp == (ThresholdDecision::ThresholdAdjacentExact { exact_meets_or_exceeds: false })
                && rep.threshold_exact_floor == (ThresholdDecision::ThresholdAdjacentExact { exact_meets_or_exceeds: true })
                && rep.threshold_no_recheck == ThresholdDecision::IndeterminateNoExactRecheck
            {
                modes_ok += 1;
            } else {
                run.violations.push(violation(NUMPROF, format!("mode 1 threshold-adjacent failed: {rep:?}")));
            }
            // Mode 2: catastrophic cancellation.
            if rep.cancellation_float_bits == 0 && rep.cancellation_exact == Rational::from_integer(1) {
                modes_ok += 1;
            } else {
                run.violations.push(violation(NUMPROF, "mode 2 catastrophic cancellation failed".to_owned()));
            }
            // Mode 3: overflow, subnormals kept, -0 canonicalized, NaN refused 220.
            let nan_refused = canonicalize_float(f64::NAN).is_err_and(|e| e.code.number() == 220 && e.code.exit() == 8);
            if rep.overflow_float_bits == 0x7ff0_0000_0000_0000
                && rep.subnormal_float_bits == 0x0008_0000_0000_0000
                && rep.neg_zero_canonical_bits == 0
                && nan_refused
            {
                modes_ok += 1;
            } else {
                run.violations.push(violation(NUMPROF, "mode 3 overflow/subnormal/-0/NaN rule failed".to_owned()));
            }
            // Mode 4: ill-conditioned 2x2 solve (exact [1, 1] + cross-ISA pinned non-FMA float bits).
            if rep.ill_cond_exact == [Rational::from_integer(1), Rational::from_integer(1)]
                && rep.ill_cond_float_bits == EXPECTED_ILL_COND_BITS
            {
                modes_ok += 1;
            } else {
                run.violations.push(violation(
                    NUMPROF,
                    format!(
                        "mode 4 ill-conditioned solve mismatch: exact={:?} float_bits={:016x?}",
                        rep.ill_cond_exact, rep.ill_cond_float_bits
                    ),
                ));
            }
            // Mode 5: reduction-order permutation.
            if rep.reduction_forward_bits == 0
                && rep.reduction_permuted_bits == 0x3ff0_0000_0000_0000
                && rep.reduction_exact == Rational::from_integer(1)
            {
                modes_ok += 1;
            } else {
                run.violations.push(violation(NUMPROF, "mode 5 reduction-order permutation failed".to_owned()));
            }
        }
    }
    run.step("fx-num-profile-01", format!("{modes_ok}/5 failure modes passed; portable_digest={digest_hex}"));

    // 2. Certificate profile binding & cross-ISA policy (241 missing, 220 class exceeded/ThreadVariant, 222 digest, non-relabelling).
    let mut cert_checks_ok = 0usize;
    let eps = Rational::new(1, 1_000_000_000).expect("1e-9");
    let bp_linux = NumericProfile::bitwise_portable(pin("x86_64-unknown-linux-gnu"), eps).expect("bp linux");
    let per_isa = NumericProfile::deterministic_per_isa(
        pin("x86_64-unknown-linux-gnu"),
        vec!["fma".to_owned()],
        FmaPolicy::Allowed,
        eps,
    )
    .expect("per-isa");

    // (a) Missing profile digest refuses 241 (exit 8).
    let miss_241 = verify_cert(DeterminismClass::BitwisePortable, Some(&bp_linux), None, "aarch64-apple-darwin")
        .is_err_and(|e| e.code.number() == 241 && e.code.exit() == 8);
    if miss_241 {
        cert_checks_ok += 1;
    } else {
        run.violations.push(violation(NUMPROF, "certificate missing profile digest did not refuse 241 (exit 8)".to_owned()));
    }

    // (b) Claiming BitwisePortable on a DeterministicPerIsa profile refuses 220 (exit 8).
    let exceed_220 = verify_cert(
        DeterminismClass::BitwisePortable,
        Some(&per_isa),
        Some(per_isa.digest()),
        "x86_64-unknown-linux-gnu",
    )
    .is_err_and(|e| e.code.number() == 220 && e.code.exit() == 8);
    if exceed_220 {
        cert_checks_ok += 1;
    } else {
        run.violations.push(violation(NUMPROF, "class exceeding profile did not refuse 220 (exit 8)".to_owned()));
    }

    // (c) ThreadVariant refuses 220 (exit 8).
    let tv_220 = verify_cert(
        DeterminismClass::ThreadVariant,
        Some(&bp_linux),
        Some(bp_linux.digest()),
        "x86_64-unknown-linux-gnu",
    )
    .is_err_and(|e| e.code.number() == 220 && e.code.exit() == 8);
    if tv_220 {
        cert_checks_ok += 1;
    } else {
        run.violations.push(violation(NUMPROF, "ThreadVariant certificate did not refuse 220 (exit 8)".to_owned()));
    }

    // (d) Tampered digest refuses 222 (exit 8).
    let mut bad_digest = bp_linux.digest();
    bad_digest.0[0] ^= 0x01;
    let dm_222 = verify_cert(
        DeterminismClass::BitwisePortable,
        Some(&bp_linux),
        Some(bad_digest),
        "x86_64-unknown-linux-gnu",
    )
    .is_err_and(|e| e.code.number() == 222 && e.code.exit() == 8);
    if dm_222 {
        cert_checks_ok += 1;
    } else {
        run.violations.push(violation(NUMPROF, "tampered profile digest did not refuse 222 (exit 8)".to_owned()));
    }

    // (e) DeterministicPerIsa replayed on aarch64-apple-darwin is reported DifferentIsaNotRelabelled (never BitwisePortable).
    let other_isa = verify_cert(
        DeterminismClass::DeterministicPerIsa,
        Some(&per_isa),
        Some(per_isa.digest()),
        "aarch64-apple-darwin",
    );
    if matches!(
        other_isa,
        Ok(ProfileReplayStatus::DifferentIsaNotRelabelled { ref recorded_target, ref runner_target, .. })
            if recorded_target == "x86_64-unknown-linux-gnu" && runner_target == "aarch64-apple-darwin"
    ) {
        cert_checks_ok += 1;
    } else {
        run.violations.push(violation(
            NUMPROF,
            format!("DeterministicPerIsa cross-ISA replay was not reported DifferentIsaNotRelabelled: {other_isa:?}"),
        ));
    }

    // (f) BitwisePortable verified across ISAs returns BitwisePortable.
    let bp_ok = verify_cert(
        DeterminismClass::BitwisePortable,
        Some(&bp_linux),
        Some(bp_linux.digest()),
        "aarch64-apple-darwin",
    );
    if matches!(bp_ok, Ok(ProfileReplayStatus::BitwisePortable { .. })) {
        cert_checks_ok += 1;
    } else {
        run.violations.push(violation(NUMPROF, format!("BitwisePortable cross-ISA verification failed: {bp_ok:?}")));
    }

    run.step("cert-profile-policy", format!("{cert_checks_ok}/6 certificate profile & cross-ISA rules verified"));
    run.arith.push((
        "numprof".to_owned(),
        format!(
            "FX-NUM-PROFILE-01: {modes_ok}/5 failure modes (host={}, portable_digest={}); certificate/cross-ISA checks: {cert_checks_ok}/6; violations: {}; pass rule: 5/5 and 6/6",
            ToolchainPin::current().target,
            digest_hex,
            run.violations.len()
        ),
    ));
    run
}
