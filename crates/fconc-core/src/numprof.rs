//! `fconc-core::numprof`: numeric profiles, determinism classes, and `FX-NUM-PROFILE-01` (plan P2 §12.2–§12.5,
//! ADR-LEDGER-04, INV-LEDGER-5, GPR A09, IR-23).
//!
//! Certificates record a [`DeterminismClass`] and the domain-separated BLAKE3 digest of the [`NumericProfile`]
//! (`FMT-NUMPROF-1`) they executed under:
//! - [`DeterminismClass::Exact`]: integer and checked-rational arithmetic, identical on every host.
//! - [`DeterminismClass::BitwisePortable`]: pinned std-only deterministic arithmetic with `FmaPolicy::Forbidden`,
//!   fixed reduction order, `NaN` refusal, `-0.0` canonicalization to `+0.0`, and preserved subnormals; matches
//!   byte-for-byte across `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin`.
//! - [`DeterminismClass::DeterministicPerIsa`]: reproducible on its named target triple, never relabelled as
//!   `BitwisePortable` or `Exact` when replayed on another ISA.
//! - [`DeterminismClass::ThreadVariant`]: never certifiable (`FCONC-REF-220`).
//!
//! Threshold-adjacent floating comparisons within `threshold_eps` resolve through an exact rational re-check
//! ([`decide_threshold`]), or return [`ThresholdDecision::IndeterminateNoExactRecheck`] when no exact re-check exists.

use std::fmt;

use crate::acceptance::{CalculationMode, FcrBasis, Psi, required_average_strength};
use crate::blake3::{ContentHash, hash_domain};
use crate::det::ToolchainPin;
use crate::gaterec::json::Json;
use crate::ids::IdMint;
use crate::refusal::RefusalCode;
use crate::units::exact::Rational;

/// Domain separator for canonical `FMT-NUMPROF-1` profile digests.
pub const PROFILE_DOMAIN: &str = "org.frankenconcrete.numprof.v1";
/// Domain separator for canonical `FX-NUM-PROFILE-01` portable output digests.
pub const FX_NUM_PROFILE_01_DOMAIN: &str = "org.frankenconcrete.fx-num-profile-01.v1";

/// Determinism hierarchy owned by P2 §12.2 (`ADR-LEDGER-04`, `INV-LEDGER-5`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeterminismClass {
    /// Integer and checked-rational arithmetic; identical everywhere.
    Exact,
    /// Pinned deterministic float kernel; byte-identical across x86_64-linux and aarch64-darwin.
    BitwisePortable,
    /// Reproducible on one declared ISA/toolchain/FMA policy; never relabelled portable.
    DeterministicPerIsa,
    /// Unpinned parallel or thread-order-dependent execution; never certifiable.
    ThreadVariant,
}

impl DeterminismClass {
    /// Wire spelling (Rust variant name per ADR-GUARD-07).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Exact => "Exact",
            Self::BitwisePortable => "BitwisePortable",
            Self::DeterministicPerIsa => "DeterministicPerIsa",
            Self::ThreadVariant => "ThreadVariant",
        }
    }

    /// Parses the canonical wire name.
    #[must_use]
    pub fn from_wire(s: &str) -> Option<Self> {
        match s {
            "Exact" => Some(Self::Exact),
            "BitwisePortable" => Some(Self::BitwisePortable),
            "DeterministicPerIsa" => Some(Self::DeterministicPerIsa),
            "ThreadVariant" => Some(Self::ThreadVariant),
            _ => None,
        }
    }

    /// Strict strength rank: `Exact > BitwisePortable > DeterministicPerIsa > ThreadVariant`.
    #[must_use]
    pub const fn rank(self) -> u8 {
        match self {
            Self::Exact => 3,
            Self::BitwisePortable => 2,
            Self::DeterministicPerIsa => 1,
            Self::ThreadVariant => 0,
        }
    }

    /// Whether a certificate may carry this determinism class (`ThreadVariant` is never certified).
    #[must_use]
    pub const fn is_certifiable(self) -> bool {
        !matches!(self, Self::ThreadVariant)
    }

    /// True if claiming `self` exceeds what `profile_class` supports (`INV-LEDGER-5`).
    #[must_use]
    pub const fn exceeds(self, profile_class: Self) -> bool {
        self.rank() > profile_class.rank()
    }
}

/// Registered math-implementation identifier (`FMT-NUMPROF-1`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MathImplId(String);

impl MathImplId {
    /// Integer and exact rational arithmetic only (no floating point).
    pub const EXACT_ONLY: &'static str = "exact-rational-v1";
    /// Pinned std-only deterministic arithmetic with no platform libm transcendental calls.
    pub const STD_PINNED_V1: &'static str = "std-ieee754-no-fma-v1";
    /// Platform libm under a per-ISA profile.
    pub const PLATFORM_LIBM: &'static str = "platform-libm";

    /// Constructs a validated math implementation identifier.
    ///
    /// # Errors
    /// Refuses `FCONC-REF-220` if empty, untrimmed, or containing control characters.
    pub fn new(id: impl Into<String>) -> Result<Self, NumProfError> {
        let s = id.into();
        if s.is_empty() || s.len() > 128 || s.trim() != s || s.chars().any(char::is_control) {
            return Err(NumProfError::new(
                RefusalCode::DeterminismClassExceeded,
                "math implementation id must be nonempty trimmed non-control text",
            ));
        }
        Ok(Self(s))
    }

    /// Underlying identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Fused multiply-add policy (`ADR-LEDGER-04`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FmaPolicy {
    /// FMA / `mul_add` is prohibited (required for `BitwisePortable`).
    Forbidden,
    /// Platform FMA is permitted (only under `DeterministicPerIsa`).
    Allowed,
}

impl FmaPolicy {
    /// Canonical wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Forbidden => "Forbidden",
            Self::Allowed => "Allowed",
        }
    }
}

/// Deterministic floating-point reduction order (`ADR-LEDGER-04`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReductionOrder {
    /// Strictly sequential left-to-right accumulation.
    Sequential,
    /// Fixed-shape deterministic binary pairwise tree.
    FixedPairwise,
}

impl ReductionOrder {
    /// Canonical wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sequential => "Sequential",
            Self::FixedPairwise => "FixedPairwise",
        }
    }
}

/// Floating-point edge-case rules required by `ADR-LEDGER-04`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FloatRules {
    /// Any `NaN` refuses rather than propagating silently.
    pub nan_refuses: bool,
    /// `-0.0` is canonicalized to `+0.0` at quantization/export boundaries.
    pub canonicalize_neg_zero: bool,
    /// Subnormal values are preserved, never flushed to zero (FTZ/DAZ off).
    pub keep_subnormals: bool,
}

impl FloatRules {
    /// The normative portable rule set required for `BitwisePortable` kernels.
    #[must_use]
    pub const fn portable() -> Self {
        Self { nan_refuses: true, canonicalize_neg_zero: true, keep_subnormals: true }
    }

    /// True iff all three portable rules are enabled.
    #[must_use]
    pub const fn is_portable(self) -> bool {
        self.nan_refuses && self.canonicalize_neg_zero && self.keep_subnormals
    }
}

/// Registered numeric profile (`FMT-NUMPROF-1`, plan P2 §12.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumericProfile {
    /// Maximum determinism class guaranteed by this profile.
    pub class: DeterminismClass,
    /// Pinned math implementation identifier.
    pub math: MathImplId,
    /// Compiler channel, release version, and target triple.
    pub toolchain: ToolchainPin,
    /// Explicit target-feature list (sorted during canonical encoding).
    pub target_features: Vec<String>,
    /// FMA policy.
    pub fma: FmaPolicy,
    /// Reduction order.
    pub reduction: ReductionOrder,
    /// NaN, signed-zero, and subnormal rules.
    pub nan_zero_subnormal: FloatRules,
    /// Exact rational threshold-adjacency guard band `eps >= 0`.
    pub threshold_eps: Rational,
}

impl NumericProfile {
    /// Canonical `Exact` numeric profile for `toolchain`.
    #[must_use]
    pub fn exact(toolchain: ToolchainPin) -> Self {
        Self {
            class: DeterminismClass::Exact,
            math: MathImplId(MathImplId::EXACT_ONLY.to_owned()),
            toolchain,
            target_features: Vec::new(),
            fma: FmaPolicy::Forbidden,
            reduction: ReductionOrder::Sequential,
            nan_zero_subnormal: FloatRules::portable(),
            threshold_eps: Rational::from_integer(0),
        }
    }

    /// Canonical `BitwisePortable` numeric profile for `toolchain` with threshold band `threshold_eps`.
    ///
    /// # Errors
    /// Refuses `FCONC-REF-220` if `threshold_eps < 0`.
    pub fn bitwise_portable(toolchain: ToolchainPin, threshold_eps: Rational) -> Result<Self, NumProfError> {
        let profile = Self {
            class: DeterminismClass::BitwisePortable,
            math: MathImplId(MathImplId::STD_PINNED_V1.to_owned()),
            toolchain,
            target_features: Vec::new(),
            fma: FmaPolicy::Forbidden,
            reduction: ReductionOrder::Sequential,
            nan_zero_subnormal: FloatRules::portable(),
            threshold_eps,
        };
        profile.validate()?;
        Ok(profile)
    }

    /// Canonical `DeterministicPerIsa` numeric profile for `toolchain`.
    ///
    /// # Errors
    /// Refuses `FCONC-REF-220` if `threshold_eps < 0`.
    pub fn deterministic_per_isa(
        toolchain: ToolchainPin,
        target_features: Vec<String>,
        fma: FmaPolicy,
        threshold_eps: Rational,
    ) -> Result<Self, NumProfError> {
        let profile = Self {
            class: DeterminismClass::DeterministicPerIsa,
            math: MathImplId(MathImplId::PLATFORM_LIBM.to_owned()),
            toolchain,
            target_features,
            fma,
            reduction: ReductionOrder::Sequential,
            nan_zero_subnormal: FloatRules::portable(),
            threshold_eps,
        };
        profile.validate()?;
        Ok(profile)
    }

    /// Validates internal invariants of this profile (`ADR-LEDGER-04`, `INV-LEDGER-5`).
    ///
    /// # Errors
    /// Refuses `FCONC-REF-220` (`DeterminismClassExceeded`, exit 8) if uncertifiable or inconsistent.
    pub fn validate(&self) -> Result<(), NumProfError> {
        if !self.class.is_certifiable() {
            return Err(NumProfError::new(
                RefusalCode::DeterminismClassExceeded,
                "ThreadVariant profile is never certifiable",
            ));
        }
        if self.toolchain.version.trim().is_empty() || self.toolchain.target.trim().is_empty() {
            return Err(NumProfError::new(
                RefusalCode::DeterminismClassExceeded,
                "numeric profile toolchain version and target must be non-empty",
            ));
        }
        if self
            .target_features
            .iter()
            .any(|f| f.is_empty() || f.trim() != f || f.chars().any(char::is_control))
        {
            return Err(NumProfError::new(
                RefusalCode::DeterminismClassExceeded,
                "numeric profile target_features entries must be non-empty trimmed non-control strings",
            ));
        }
        if self.threshold_eps.numerator() < 0 {
            return Err(NumProfError::new(
                RefusalCode::DeterminismClassExceeded,
                "threshold_eps must be non-negative",
            ));
        }
        if self.class == DeterminismClass::Exact && self.math.as_str() != MathImplId::EXACT_ONLY {
            return Err(NumProfError::new(
                RefusalCode::DeterminismClassExceeded,
                "Exact profiles allow no floating-point math implementation (must use exact-rational-v1)",
            ));
        }
        if matches!(self.class, DeterminismClass::Exact | DeterminismClass::BitwisePortable) {
            if self.fma != FmaPolicy::Forbidden {
                return Err(NumProfError::new(
                    RefusalCode::DeterminismClassExceeded,
                    "Exact and BitwisePortable profiles forbid FMA",
                ));
            }
            if !self.nan_zero_subnormal.is_portable() {
                return Err(NumProfError::new(
                    RefusalCode::DeterminismClassExceeded,
                    "Exact and BitwisePortable profiles require NaN refusal, -0 canonicalization, and kept subnormals",
                ));
            }
            if self.math.as_str() == MathImplId::PLATFORM_LIBM {
                return Err(NumProfError::new(
                    RefusalCode::DeterminismClassExceeded,
                    "Exact and BitwisePortable profiles must never use platform libm",
                ));
            }
        }
        Ok(())
    }

    /// Canonical `FMT-NUMPROF-1` JSON representation.
    #[must_use]
    pub fn canonical_json(&self) -> Json {
        let mut features = self.target_features.clone();
        features.sort();
        features.dedup();
        Json::obj(vec![
            ("class", Json::str(self.class.as_str())),
            ("math", Json::str(self.math.as_str())),
            (
                "toolchain",
                Json::obj(vec![
                    ("channel", Json::str(self.toolchain.channel.as_str())),
                    ("version", Json::str(&self.toolchain.version)),
                    ("target", Json::str(&self.toolchain.target)),
                ]),
            ),
            ("target_features", Json::Arr(features.into_iter().map(|f| Json::str(&f)).collect())),
            ("fma", Json::str(self.fma.as_str())),
            ("reduction", Json::str(self.reduction.as_str())),
            (
                "nan_zero_subnormal",
                Json::obj(vec![
                    ("nan_refuses", Json::Bool(self.nan_zero_subnormal.nan_refuses)),
                    ("canonicalize_neg_zero", Json::Bool(self.nan_zero_subnormal.canonicalize_neg_zero)),
                    ("keep_subnormals", Json::Bool(self.nan_zero_subnormal.keep_subnormals)),
                ]),
            ),
            (
                "threshold_eps",
                Json::obj(vec![
                    ("num", Json::str(&self.threshold_eps.numerator().to_string())),
                    ("den", Json::str(&self.threshold_eps.denominator().to_string())),
                ]),
            ),
        ])
    }

    /// Domain-separated BLAKE3 digest binding all fields of this numeric profile.
    #[must_use]
    pub fn digest(&self) -> ContentHash {
        hash_domain(PROFILE_DOMAIN, self.canonical_json().encode().as_bytes())
    }
}

/// Refusal returned by numeric-profile checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumProfError {
    /// Registered refusal (`FCONC-REF-220`, `222`, or `241`, all exit 8).
    pub code: RefusalCode,
    /// Diagnostic explanation.
    pub detail: String,
}

impl NumProfError {
    fn new(code: RefusalCode, detail: impl Into<String>) -> Self {
        Self { code, detail: detail.into() }
    }
}

impl fmt::Display for NumProfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for NumProfError {}

/// Outcome of replaying a certificate's declared [`DeterminismClass`] and [`NumericProfile`] on `runner_target`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileReplayStatus {
    /// `Exact` kernel: portable across all ISAs.
    ExactPortable {
        /// Bound profile digest.
        profile_digest: ContentHash,
    },
    /// `BitwisePortable` kernel: expected byte-identical across x86_64-linux and aarch64-darwin.
    BitwisePortable {
        /// Bound profile digest.
        profile_digest: ContentHash,
    },
    /// `DeterministicPerIsa` kernel replayed on its recorded target triple.
    SameIsaDeterministic {
        /// Recorded and runner target triple.
        target: String,
        /// Bound profile digest.
        profile_digest: ContentHash,
    },
    /// `DeterministicPerIsa` kernel replayed on a different ISA: explicitly reported and NEVER relabelled portable.
    DifferentIsaNotRelabelled {
        /// Target triple named in the certificate's profile.
        recorded_target: String,
        /// Target triple performing replay.
        runner_target: String,
        /// Bound profile digest.
        profile_digest: ContentHash,
    },
}

/// Verifies `INV-LEDGER-5` and `ADR-LEDGER-04` for a certificate's profile binding.
///
/// # Errors
/// - Refuses `FCONC-REF-241` (`NumericProfileMissing`, exit 8) when the profile or digest is absent or all-zero.
/// - Refuses `FCONC-REF-222` (`DigestMismatch`, exit 8) when `recorded_digest` does not equal `profile.digest()`.
/// - Refuses `FCONC-REF-220` (`DeterminismClassExceeded`, exit 8) when the profile is invalid, `declared` is
///   `ThreadVariant`, or `declared` exceeds `profile.class`.
pub fn verify_certificate_profile(
    declared: DeterminismClass,
    profile: Option<&NumericProfile>,
    recorded_digest: Option<ContentHash>,
    runner_target: &str,
) -> Result<ProfileReplayStatus, NumProfError> {
    if runner_target.trim().is_empty() || runner_target.trim() != runner_target {
        return Err(NumProfError::new(
            RefusalCode::DeterminismClassExceeded,
            "runner_target must be a non-empty trimmed target triple",
        ));
    }
    let Some(digest) = recorded_digest else {
        return Err(NumProfError::new(
            RefusalCode::NumericProfileMissing,
            "certificate is missing its NumericProfile digest (INV-LEDGER-5)",
        ));
    };
    if digest == ContentHash([0u8; 32]) {
        return Err(NumProfError::new(
            RefusalCode::NumericProfileMissing,
            "certificate carries an all-zero NumericProfile digest (INV-LEDGER-5)",
        ));
    }
    let Some(profile) = profile else {
        return Err(NumProfError::new(
            RefusalCode::NumericProfileMissing,
            "certificate names no registered NumericProfile record",
        ));
    };
    profile.validate()?;
    let actual_digest = profile.digest();
    if actual_digest != digest {
        return Err(NumProfError::new(
            RefusalCode::DigestMismatch,
            format!("NumericProfile digest mismatch: recorded {}, computed {}", digest.to_hex(), actual_digest.to_hex()),
        ));
    }
    if !declared.is_certifiable() {
        return Err(NumProfError::new(
            RefusalCode::DeterminismClassExceeded,
            "ThreadVariant results cannot be certified (ADR-LEDGER-04)",
        ));
    }
    if declared.exceeds(profile.class) {
        return Err(NumProfError::new(
            RefusalCode::DeterminismClassExceeded,
            format!(
                "certificate claims {} which exceeds profile class {}",
                declared.as_str(),
                profile.class.as_str()
            ),
        ));
    }
    match declared {
        DeterminismClass::Exact => Ok(ProfileReplayStatus::ExactPortable { profile_digest: actual_digest }),
        DeterminismClass::BitwisePortable => Ok(ProfileReplayStatus::BitwisePortable { profile_digest: actual_digest }),
        DeterminismClass::DeterministicPerIsa => {
            if profile.toolchain.target == runner_target {
                Ok(ProfileReplayStatus::SameIsaDeterministic {
                    target: runner_target.to_owned(),
                    profile_digest: actual_digest,
                })
            } else {
                Ok(ProfileReplayStatus::DifferentIsaNotRelabelled {
                    recorded_target: profile.toolchain.target.clone(),
                    runner_target: runner_target.to_owned(),
                    profile_digest: actual_digest,
                })
            }
        }
        DeterminismClass::ThreadVariant => unreachable!("checked by is_certifiable above"),
    }
}

/// Canonicalizes a floating-point value under portable rules: `NaN` refuses `220`, `-0.0` becomes `+0.0`,
/// subnormals are preserved.
///
/// # Errors
/// Refuses `FCONC-REF-220` if `x.is_nan()`.
pub fn canonicalize_float(x: f64) -> Result<f64, NumProfError> {
    if x.is_nan() {
        return Err(NumProfError::new(RefusalCode::DeterminismClassExceeded, "NaN refused under portable float rules"));
    }
    if x == 0.0 {
        Ok(0.0_f64)
    } else {
        Ok(x)
    }
}

/// Strictly sequential left-to-right IEEE-754 summation without FMA (`ReductionOrder::Sequential`).
///
/// # Errors
/// Refuses `FCONC-REF-220` if any input or intermediate value is `NaN`.
pub fn sum_sequential(xs: &[f64]) -> Result<f64, NumProfError> {
    let mut acc = 0.0_f64;
    for &x in xs {
        let cx = canonicalize_float(x)?;
        acc = canonicalize_float(acc + cx)?;
    }
    Ok(acc)
}

/// Fixed-shape binary pairwise IEEE-754 summation (`ReductionOrder::FixedPairwise`).
///
/// # Errors
/// Refuses `FCONC-REF-220` if any input or intermediate value is `NaN`.
pub fn sum_pairwise(xs: &[f64]) -> Result<f64, NumProfError> {
    if xs.is_empty() {
        return Ok(0.0_f64);
    }
    let mut level: Vec<f64> = xs.iter().copied().map(canonicalize_float).collect::<Result<_, _>>()?;
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        let mut i = 0;
        while i + 1 < level.len() {
            next.push(canonicalize_float(level[i] + level[i + 1])?);
            i += 2;
        }
        if i < level.len() {
            next.push(level[i]);
        }
        level = next;
    }
    Ok(level[0])
}

/// Decision for a floating-point threshold comparison with exact re-check guard (`ADR-LEDGER-04`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThresholdDecision {
    /// Safely below `threshold - eps`.
    DefiniteBelow,
    /// Safely above `threshold + eps`.
    DefiniteAbove,
    /// Within `threshold ± eps`: recorded `ThresholdAdjacent` and resolved by exact rational re-check.
    ThresholdAdjacentExact {
        /// True iff the exact rational value is `>=` the exact rational threshold.
        exact_meets_or_exceeds: bool,
    },
    /// Within `threshold ± eps`, and no exact re-check was supplied.
    IndeterminateNoExactRecheck,
}

/// Evaluates `value >= threshold` under `ADR-LEDGER-04`'s threshold-branch rule.
///
/// Any float within `eps` of `threshold` (including 1 ulp) is classified `ThresholdAdjacent` and routed to
/// `exact_recheck`; if none is provided, returns [`ThresholdDecision::IndeterminateNoExactRecheck`].
///
/// # Errors
/// Refuses `FCONC-REF-220` if any float input is `NaN` or non-finite, or `eps < 0.0`.
pub fn decide_threshold<F>(
    value: f64,
    threshold: f64,
    eps: f64,
    exact_recheck: Option<F>,
) -> Result<ThresholdDecision, NumProfError>
where
    F: FnOnce() -> bool,
{
    let v = canonicalize_float(value)?;
    let t = canonicalize_float(threshold)?;
    let e = canonicalize_float(eps)?;
    if !v.is_finite() || !t.is_finite() || !e.is_finite() || e < 0.0 {
        return Err(NumProfError::new(
            RefusalCode::DeterminismClassExceeded,
            "threshold comparison requires finite inputs and non-negative eps",
        ));
    }
    if (v - t).abs() <= e {
        match exact_recheck {
            Some(check) => Ok(ThresholdDecision::ThresholdAdjacentExact { exact_meets_or_exceeds: check() }),
            None => Ok(ThresholdDecision::IndeterminateNoExactRecheck),
        }
    } else if v > t {
        Ok(ThresholdDecision::DefiniteAbove)
    } else {
        Ok(ThresholdDecision::DefiniteBelow)
    }
}

/// Exact 2x2 rational linear solver (`A * x = b`) used by `FX-NUM-PROFILE-01`'s ill-conditioned fixture.
///
/// # Errors
/// Refuses `FCONC-REF-220` if `det(A) == 0` or exact rational arithmetic overflows.
pub fn solve_2x2_exact(a: [[Rational; 2]; 2], b: [Rational; 2]) -> Result<[Rational; 2], NumProfError> {
    let map_err = |_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "exact 2x2 rational overflow");
    let det = a[0][0].checked_mul(a[1][1]).map_err(map_err)?.checked_sub(a[0][1].checked_mul(a[1][0]).map_err(map_err)?).map_err(map_err)?;
    if det.numerator() == 0 {
        return Err(NumProfError::new(RefusalCode::DeterminismClassExceeded, "singular 2x2 system"));
    }
    let x0_num = b[0].checked_mul(a[1][1]).map_err(map_err)?.checked_sub(a[0][1].checked_mul(b[1]).map_err(map_err)?).map_err(map_err)?;
    let x1_num = a[0][0].checked_mul(b[1]).map_err(map_err)?.checked_sub(b[0].checked_mul(a[1][0]).map_err(map_err)?).map_err(map_err)?;
    Ok([x0_num.checked_div(det).map_err(map_err)?, x1_num.checked_div(det).map_err(map_err)?])
}

/// Deterministic IEEE-754 2x2 Gaussian elimination without FMA for `FX-NUM-PROFILE-01`.
///
/// # Errors
/// Refuses `FCONC-REF-220` if pivot is zero or any result is `NaN`.
pub fn solve_2x2_f64_no_fma(a: [[f64; 2]; 2], b: [f64; 2]) -> Result<[f64; 2], NumProfError> {
    let a00 = canonicalize_float(a[0][0])?;
    let a01 = canonicalize_float(a[0][1])?;
    let a10 = canonicalize_float(a[1][0])?;
    let a11 = canonicalize_float(a[1][1])?;
    let b0 = canonicalize_float(b[0])?;
    let b1 = canonicalize_float(b[1])?;
    if a00 == 0.0 {
        return Err(NumProfError::new(RefusalCode::DeterminismClassExceeded, "zero first pivot in 2x2 float solve"));
    }
    let m = canonicalize_float(a10 / a00)?;
    let u11 = canonicalize_float(a11 - (m * a01))?;
    if u11 == 0.0 {
        return Err(NumProfError::new(RefusalCode::DeterminismClassExceeded, "singular 2x2 float system"));
    }
    let rhs1 = canonicalize_float(b1 - (m * b0))?;
    let x1 = canonicalize_float(rhs1 / u11)?;
    let x0 = canonicalize_float((b0 - (a01 * x1)) / a00)?;
    Ok([x0, x1])
}

/// Structured result of running the complete `FX-NUM-PROFILE-01` failure-mode fixture suite (plan P2 §12.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FxNumProfile01Report {
    /// Exact f′cr floor (`113802/25 = 4552.08` psi for E242/E243 `f′c=4000, s=412, n=30`).
    pub fcr_exact_floor: Rational,
    /// Threshold decision 1 ulp below the f′cr floor (must resolve `false` via exact re-check).
    pub threshold_below_1ulp: ThresholdDecision,
    /// Threshold decision at the exact f′cr floor (must resolve `true` via exact re-check).
    pub threshold_exact_floor: ThresholdDecision,
    /// Threshold decision when no exact re-check is supplied (must be `IndeterminateNoExactRecheck`).
    pub threshold_no_recheck: ThresholdDecision,
    /// IEEE-754 bits of `(1e16 + 1.0) - 1e16` (`0x0000_0000_0000_0000`, showing catastrophic cancellation).
    pub cancellation_float_bits: u64,
    /// Exact rational `(10^16 + 1) - 10^16` (must equal `1`).
    pub cancellation_exact: Rational,
    /// IEEE-754 bits of `1e308 * 10.0` (`+inf`: `0x7ff0_0000_0000_0000`).
    pub overflow_float_bits: u64,
    /// IEEE-754 bits of preserved subnormal `f64::MIN_POSITIVE / 2.0` (`0x0008_0000_0000_0000`, never flushed to 0).
    pub subnormal_float_bits: u64,
    /// IEEE-754 bits of canonicalized `-0.0` (`0x0000_0000_0000_0000`).
    pub neg_zero_canonical_bits: u64,
    /// Exact solution to ill-conditioned `[[1, 1], [1, 1 + 10^-15]] x = [2, 2 + 10^-15]` (must be `[1, 1]`).
    pub ill_cond_exact: [Rational; 2],
    /// IEEE-754 bit patterns of the non-FMA float solve on the same ill-conditioned system.
    pub ill_cond_float_bits: [u64; 2],
    /// IEEE-754 bits of sequential sum `[1e16, 1.0, -1e16]` (`0.0`).
    pub reduction_forward_bits: u64,
    /// IEEE-754 bits of sequential sum `[-1e16, 1e16, 1.0]` (`1.0`).
    pub reduction_permuted_bits: u64,
    /// Exact rational sum invariant under permutation (`1`).
    pub reduction_exact: Rational,
    /// Canonical cross-ISA `BitwisePortable` output digest (target-independent; identical on x86_64-linux & aarch64-darwin).
    pub portable_digest: ContentHash,
}

impl FxNumProfile01Report {
    /// Canonical target-independent byte encoding of all `FX-NUM-PROFILE-01` fixture outputs.
    #[must_use]
    pub fn canonical_json(&self) -> Json {
        let hex64 = |bits: u64| format!("{bits:016x}");
        let rat = |r: Rational| format!("{}/{}", r.numerator(), r.denominator());
        let dec = |d: ThresholdDecision| match d {
            ThresholdDecision::DefiniteBelow => "DefiniteBelow",
            ThresholdDecision::DefiniteAbove => "DefiniteAbove",
            ThresholdDecision::ThresholdAdjacentExact { exact_meets_or_exceeds: true } => "ThresholdAdjacentExact:true",
            ThresholdDecision::ThresholdAdjacentExact { exact_meets_or_exceeds: false } => "ThresholdAdjacentExact:false",
            ThresholdDecision::IndeterminateNoExactRecheck => "IndeterminateNoExactRecheck",
        };
        Json::obj(vec![
            ("fcr_exact_floor", Json::str(&rat(self.fcr_exact_floor))),
            ("threshold_below_1ulp", Json::str(dec(self.threshold_below_1ulp))),
            ("threshold_exact_floor", Json::str(dec(self.threshold_exact_floor))),
            ("threshold_no_recheck", Json::str(dec(self.threshold_no_recheck))),
            ("cancellation_float_bits", Json::str(&hex64(self.cancellation_float_bits))),
            ("cancellation_exact", Json::str(&rat(self.cancellation_exact))),
            ("overflow_float_bits", Json::str(&hex64(self.overflow_float_bits))),
            ("subnormal_float_bits", Json::str(&hex64(self.subnormal_float_bits))),
            ("neg_zero_canonical_bits", Json::str(&hex64(self.neg_zero_canonical_bits))),
            ("ill_cond_exact_0", Json::str(&rat(self.ill_cond_exact[0]))),
            ("ill_cond_exact_1", Json::str(&rat(self.ill_cond_exact[1]))),
            ("ill_cond_float_bits_0", Json::str(&hex64(self.ill_cond_float_bits[0]))),
            ("ill_cond_float_bits_1", Json::str(&hex64(self.ill_cond_float_bits[1]))),
            ("reduction_forward_bits", Json::str(&hex64(self.reduction_forward_bits))),
            ("reduction_permuted_bits", Json::str(&hex64(self.reduction_permuted_bits))),
            ("reduction_exact", Json::str(&rat(self.reduction_exact))),
        ])
    }
}

/// Runs the complete `FX-NUM-PROFILE-01` fixture battery on the M0 toy kernels.
///
/// # Errors
/// Refuses `FCONC-REF-220` if any exact or portable float operation fails unexpectedly.
pub fn run_fx_num_profile_01() -> Result<FxNumProfile01Report, NumProfError> {
    // 1. Threshold-adjacent decision: real E242/E243 f′cr = 4552.08 psi (113802/25), 1 ulp below vs exact floor.
    let mut mint = IdMint::new(1).map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "id mint"))?;
    let rule = mint.mint().map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "mint rule"))?;
    let rec = mint.mint().map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "mint claim"))?;
    let basis = FcrBasis::documented(rule, Psi::from_integer(412).expect("412 psi"), 30, rec)
        .map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "fcr basis"))?;
    let fcr_res = required_average_strength(Psi::from_integer(4000).expect("4000 psi"), basis, CalculationMode::Sim)
        .map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "fcr calc"))?;
    let fcr_exact_floor = fcr_res.required_average().value();
    let floor_f64: f64 = 4552.08_f64;
    let below_1ulp = f64::from_bits(floor_f64.to_bits() - 1);
    let eps = 1e-9_f64;
    // Exact rational strictly below 113802/25 by 10^-12 psi (representing the 1-ulp-below target).
    let below_exact = fcr_exact_floor
        .checked_sub(Rational::new(1, 1_000_000_000_000).expect("1e-12"))
        .map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "exact sub"))?;
    let threshold_below_1ulp = decide_threshold(
        below_1ulp,
        floor_f64,
        eps,
        Some(|| fcr_res.check_target(Psi::new(below_exact).expect("below psi")).is_ok()),
    )?;
    let threshold_exact_floor = decide_threshold(
        floor_f64,
        floor_f64,
        eps,
        Some(|| fcr_res.check_target(Psi::new(fcr_exact_floor).expect("floor psi")).is_ok()),
    )?;
    let threshold_no_recheck = decide_threshold(below_1ulp, floor_f64, eps, None::<fn() -> bool>)?;

    // 2. Catastrophic cancellation: (1e16 + 1.0) - 1e16 loses 1.0 in f64 while Exact retains 1.
    let big_f = 1e16_f64;
    let cancellation_float = canonicalize_float((big_f + 1.0_f64) - big_f)?;
    let big_r = Rational::from_integer(10_000_000_000_000_000);
    let cancellation_exact = big_r
        .checked_add(Rational::from_integer(1))
        .and_then(|s| s.checked_sub(big_r))
        .map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "exact cancel"))?;

    // 3. Overflow, subnormal preservation (no FTZ/DAZ), and -0.0 -> +0.0 canonicalization.
    let overflow_float = canonicalize_float(1e308_f64 * 10.0_f64)?;
    let subnormal_float = canonicalize_float(f64::MIN_POSITIVE / 2.0_f64)?;
    let neg_zero_canonical = canonicalize_float(-0.0_f64)?;

    // 4. Ill-conditioned 2x2 solve: [[1, 1], [1, 1 + 10^-15]] * x = [2, 2 + 10^-15] -> exact [1, 1].
    let delta_r = Rational::new(1, 1_000_000_000_000_000).expect("1e-15");
    let one_r = Rational::from_integer(1);
    let two_r = Rational::from_integer(2);
    let one_plus_delta = one_r
        .checked_add(delta_r)
        .map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "1+1e-15"))?;
    let two_plus_delta = two_r
        .checked_add(delta_r)
        .map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "2+1e-15"))?;
    let ill_cond_exact = solve_2x2_exact([[one_r, one_r], [one_r, one_plus_delta]], [two_r, two_plus_delta])?;
    let a11_f = 1.0_f64 + 1e-15_f64;
    let b1_f = 2.0_f64 + 1e-15_f64;
    let ill_cond_float = solve_2x2_f64_no_fma([[1.0_f64, 1.0_f64], [1.0_f64, a11_f]], [2.0_f64, b1_f])?;

    // 5. Reduction-order permutation: [1e16, 1.0, -1e16] vs [-1e16, 1e16, 1.0].
    let reduction_forward = sum_sequential(&[1e16_f64, 1.0_f64, -1e16_f64])?;
    let reduction_permuted = sum_sequential(&[-1e16_f64, 1e16_f64, 1.0_f64])?;
    let reduction_exact = big_r
        .checked_add(Rational::from_integer(1))
        .and_then(|s| s.checked_add(Rational::from_integer(-10_000_000_000_000_000)))
        .map_err(|_| NumProfError::new(RefusalCode::DeterminismClassExceeded, "exact reduce"))?;

    let mut report = FxNumProfile01Report {
        fcr_exact_floor,
        threshold_below_1ulp,
        threshold_exact_floor,
        threshold_no_recheck,
        cancellation_float_bits: cancellation_float.to_bits(),
        cancellation_exact,
        overflow_float_bits: overflow_float.to_bits(),
        subnormal_float_bits: subnormal_float.to_bits(),
        neg_zero_canonical_bits: neg_zero_canonical.to_bits(),
        ill_cond_exact,
        ill_cond_float_bits: [ill_cond_float[0].to_bits(), ill_cond_float[1].to_bits()],
        reduction_forward_bits: reduction_forward.to_bits(),
        reduction_permuted_bits: reduction_permuted.to_bits(),
        reduction_exact,
        portable_digest: ContentHash([0u8; 32]),
    };
    report.portable_digest = hash_domain(FX_NUM_PROFILE_01_DOMAIN, report.canonical_json().encode().as_bytes());
    Ok(report)
}
