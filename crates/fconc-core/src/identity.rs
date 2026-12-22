//! Identity evidence scoring (plan P2 §9.3 ADR-ID-08, §9.6; GPR EM-22, A01; IR-20): the plan's one normative identity
//! formula, as the M0 toy that GATE-ID-CONF-01 checks. A registered float kernel (INV-UNIT-2, P2 §12.2).
//!
//! For a facet, each supporting item contributes `eᵢ = wᵢ·sᵢ·exp(−ageᵢ/τᵢ)`, aged from its *original* observation (no
//! decay when τ is `None`); a contradicting item contributes `eᵢ = wᵢ·sᵢ` and does not decay until a reviewer's
//! disposition supersedes it. Within one provenance cluster only the strongest item counts. `c_for = 1 − Π(1 − ε_k)`
//! over supporting clusters, `c_against` the same over contradicting ones, and `score = c_for·(1 − c_against)`.
//!
//! Inputs are exact (weights and strengths are rationals, τ is a span). Contradictions do not decay, so `c_against` is
//! computed exactly and the `Conflicted` decision (`c_against ≥ 2/5`) is exact; aging never clears it. The decay needs
//! `exp`, so `c_for` and the score are computed in `f64` and leave only as half-even [`QuantizationEvent`]s at
//! [`PLACES`] decimal places. A decaying score more than [`EPSILON`] below θ_stale = 0.30 is `Stale{since}`; one
//! within [`EPSILON`] of it is `Indeterminate` (threshold-adjacent, no exact re-check exists); otherwise `Known`.
//! Every score is `Heuristic` until GATE-ID-CAL-01 calibrates it, and renders as a score, never as P(match).
//!
//! This toy does not hold `IdLink`, `IdResolution`, Tier A shipping or calibration.

use std::collections::BTreeMap;

use crate::acceptance::stats::quantize;
use crate::blake3::ContentHash;
use crate::ids::SourceId;
use crate::time::{ConcreteTime, Span};
use crate::units::exact::{QuantizationEvent, Rational};

/// Decimal places of every quantized score.
pub const PLACES: u32 = 12;
/// The threshold-adjacent band around θ_stale.
pub const EPSILON: f64 = 1e-9;
const THETA_STALE: f64 = 0.30;
/// Microseconds in a Julian year.
pub const YEAR_US: i64 = 31_557_600_000_000;

/// θ_conflict = 2/5 (ASSUMED), compared exactly.
#[must_use]
pub fn theta_conflict() -> Rational {
    Rational::new(2, 5).expect("a nonzero denominator")
}

/// What an identity score is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IdentityFacet {
    /// That two records name one entity.
    Link,
    /// That the entity exists.
    Existence,
    /// That it operates.
    OperatingStatus,
    /// Its capacity.
    Capacity,
    /// Who controls it.
    Controller,
}

/// Whether an item supports or contradicts the facet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Polarity {
    /// Supports it.
    Supports,
    /// Contradicts it.
    Contradicts,
}

/// The digest of an original disclosure; every copy of it shares the cluster.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClusterId(pub ContentHash);

/// One item of identity evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdentityEvidence {
    /// The facet.
    pub facet: IdentityFacet,
    /// The source it came from.
    pub source: SourceId,
    /// The original disclosure's cluster.
    pub cluster: ClusterId,
    /// Supports or contradicts.
    pub polarity: Polarity,
    /// wᵢ, in [0, 1].
    pub weight: Rational,
    /// sᵢ, in [0, 1].
    pub strength: Rational,
    /// When the original was observed.
    pub observed: ConcreteTime,
    /// The decay constant; `None` for no decay.
    pub tau: Option<Span>,
}

/// A reviewer's disposition of a contradicting cluster, which supersedes it from `at`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Disposition {
    /// The contradicting cluster.
    pub cluster: ClusterId,
    /// When the reviewer recorded it.
    pub at: ConcreteTime,
}

/// What a score means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScoreSemantics {
    /// Uncalibrated; never a probability of match.
    Heuristic,
}

/// A facet's knowledge state: the subset of P2's `KnowledgeState`s that identity scoring sets. It is its own type
/// because `claim` leaves fconc-core for `fconc-claim` at M2 and no other core module may depend on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FacetState {
    /// Scored and current.
    Known,
    /// Contradicted at or above θ_conflict; held for human review.
    Conflicted,
    /// A decaying score fell below θ_stale.
    Stale {
        /// From when.
        since: ConcreteTime,
    },
    /// The score lies within [`EPSILON`] of θ_stale, where a float comparison cannot decide.
    Indeterminate,
}

/// A facet's score at a time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FacetScore {
    /// The facet.
    pub facet: IdentityFacet,
    /// `1 − Π(1 − ε_k)` over supporting clusters, quantized.
    pub c_for: QuantizationEvent,
    /// The same over contradicting clusters, exact.
    pub c_against: Rational,
    /// `c_for · (1 − c_against)`, quantized.
    pub score: QuantizationEvent,
    /// Heuristic until calibrated.
    pub semantics: ScoreSemantics,
    /// Known, conflicted, stale or threshold-adjacent.
    pub state: FacetState,
}

impl FacetScore {
    /// A quantized value as a rational.
    #[must_use]
    pub fn value(event: &QuantizationEvent) -> Rational {
        Rational::new(event.output, 10_i128.pow(PLACES)).expect("a nonzero denominator")
    }
}

/// Why a score cannot be computed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityError {
    /// A weight or strength outside [0, 1], or a nonpositive τ.
    OutOfRange,
    /// Exact arithmetic overflowed or quantization failed.
    Overflow,
}

fn f(r: Rational) -> f64 {
    r.numerator() as f64 / r.denominator() as f64
}

fn unit(r: Rational) -> bool {
    r >= Rational::from_integer(0) && r <= Rational::from_integer(1)
}

/// The facet's items that count at `at`: observed by then, and (for contradictions) not superseded.
fn counted<'a>(
    items: &'a [IdentityEvidence],
    facet: IdentityFacet,
    at: ConcreteTime,
    dispositions: &'a [Disposition],
) -> impl Iterator<Item = &'a IdentityEvidence> {
    items.iter().filter(move |e| {
        e.facet == facet
            && e.observed <= at
            && !(e.polarity == Polarity::Contradicts
                && dispositions.iter().any(|d| d.cluster == e.cluster && d.at <= at))
    })
}

/// `c_for` in `f64` at `at`.
fn c_for(items: &[IdentityEvidence], facet: IdentityFacet, at: ConcreteTime, dispositions: &[Disposition]) -> f64 {
    let mut strongest: BTreeMap<ClusterId, f64> = BTreeMap::new();
    for e in counted(items, facet, at, dispositions).filter(|e| e.polarity == Polarity::Supports) {
        let base = f(e.weight) * f(e.strength);
        let age = (at.0 - e.observed.0) as f64;
        let ei = e.tau.map_or(base, |tau| base * (-age / tau.0 as f64).exp());
        let slot = strongest.entry(e.cluster).or_insert(0.0);
        *slot = slot.max(ei);
    }
    1.0 - strongest.values().map(|e| 1.0 - e).product::<f64>()
}

/// `c_against` exactly at `at`.
fn c_against(
    items: &[IdentityEvidence],
    facet: IdentityFacet,
    at: ConcreteTime,
    dispositions: &[Disposition],
) -> Result<Rational, IdentityError> {
    let mut strongest: BTreeMap<ClusterId, Rational> = BTreeMap::new();
    for e in counted(items, facet, at, dispositions).filter(|e| e.polarity == Polarity::Contradicts) {
        let ei = e.weight.checked_mul(e.strength).map_err(|_| IdentityError::Overflow)?;
        let slot = strongest.entry(e.cluster).or_insert(Rational::from_integer(0));
        *slot = (*slot).max(ei);
    }
    let one = Rational::from_integer(1);
    let mut remaining = one;
    for e in strongest.values() {
        let keep = one.checked_sub(*e).map_err(|_| IdentityError::Overflow)?;
        remaining = remaining.checked_mul(keep).map_err(|_| IdentityError::Overflow)?;
    }
    one.checked_sub(remaining).map_err(|_| IdentityError::Overflow)
}

/// The facet's score and state at `at` from `items` and the dispositions recorded so far.
pub fn score(
    items: &[IdentityEvidence],
    facet: IdentityFacet,
    at: ConcreteTime,
    dispositions: &[Disposition],
) -> Result<FacetScore, IdentityError> {
    if items.iter().any(|e| !unit(e.weight) || !unit(e.strength) || e.tau.is_some_and(|t| t.0 <= 0)) {
        return Err(IdentityError::OutOfRange);
    }
    let against = c_against(items, facet, at, dispositions)?;
    let support = c_for(items, facet, at, dispositions);
    let value = support * (1.0 - f(against));
    let decays = counted(items, facet, at, dispositions).any(|e| e.polarity == Polarity::Supports && e.tau.is_some());
    let state = if against >= theta_conflict() {
        FacetState::Conflicted
    } else if decays && (value - THETA_STALE).abs() <= EPSILON {
        FacetState::Indeterminate
    } else if decays && value < THETA_STALE {
        FacetState::Stale { since: stale_since(items, facet, at, dispositions, f(against)) }
    } else {
        FacetState::Known
    };
    let q = |x: f64, cause: &str| quantize(x, PLACES, cause).map_err(|_| IdentityError::Overflow);
    Ok(FacetScore {
        facet,
        c_for: q(support, "identity c_for (P2 §9.6)")?,
        c_against: against,
        score: q(value, "identity score (P2 §9.6)")?,
        semantics: ScoreSemantics::Heuristic,
        state,
    })
}

/// The earliest time, at or after the newest observation and at most `at`, from which the score stays below θ_stale.
/// Supporting items only decay, so between new observations the score falls; bisection finds the crossing.
fn stale_since(
    items: &[IdentityEvidence],
    facet: IdentityFacet,
    at: ConcreteTime,
    dispositions: &[Disposition],
    against: f64,
) -> ConcreteTime {
    let newest = items.iter().filter(|e| e.facet == facet && e.observed <= at).map(|e| e.observed.0).max();
    let below = |t: i64| c_for(items, facet, ConcreteTime(t), dispositions) * (1.0 - against) < THETA_STALE;
    let (mut lo, mut hi) = (newest.unwrap_or(at.0), at.0);
    if below(lo) {
        return ConcreteTime(lo);
    }
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if below(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    ConcreteTime(hi)
}
