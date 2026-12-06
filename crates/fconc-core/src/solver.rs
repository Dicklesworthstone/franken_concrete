//! Solver verified-gap admission check (`ADR-ATLAS-04`, `FCONC-REF-452`; plan P5A §31.6; BD-060).
//!
//! Pure exact [`Rational`] check (zero floats): given a verified incumbent objective, a verified
//! dual/closed-tree bound, and a problem family's registered maximum gap bound, checks whether the
//! exact relative gap lies within the bound. A verified gap strictly above the registered bound
//! refuses **`FCONC-REF-452` (`GapAboveBound`, exit 4)**.

pub mod lp;

use crate::refusal::RefusalCode;
use crate::units::{Rational, Result, UnitError};

/// Optimization direction for exact verified-gap calculation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    /// Minimization: `verified_bound <= incumbent`, gap = `(incumbent - verified_bound) / max(|verified_bound|, 1)`.
    Minimize,
    /// Maximization: `incumbent <= verified_bound`, gap = `(verified_bound - incumbent) / max(|verified_bound|, 1)`.
    Maximize,
}

/// Verified gap check result in exact rationals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifiedGapReport {
    /// Exact relative optimality gap (`>= 0`).
    pub relative_gap: Rational,
    /// Registered maximum allowed gap (`>= 0`).
    pub max_gap: Rational,
}

fn abs_rational(x: Rational) -> Result<Rational> {
    if x < Rational::ZERO { x.checked_neg() } else { Ok(x) }
}

/// Converts an exact non-negative basis-point gap bound (`registries/solvers.toml` `max_verified_gap_bps`)
/// into an exact [`Rational`] fraction (`bps / 10_000`).
///
/// # Errors
/// Returns `FCONC-REF-172` (`QuantityOverflow`) only if conversion fails (unreachable for `u64`).
pub fn max_gap_from_bps(bps: u64) -> Result<Rational> {
    Rational::new(i128::from(bps), 10_000)
}

/// Verifies that an exact relative gap between `incumbent` and `verified_bound` does not exceed `max_gap`.
///
/// The denominator is `max(|verified_bound|, 1)` so zero-objective instances stay exact without division by zero.
///
/// # Errors
/// - `FCONC-REF-452` (`GapAboveBound`, exit 4) when `relative_gap > max_gap` (caller must label the incumbent `heuristic`).
/// - `FCONC-REF-171` (`SupportMismatch`) when `max_gap < 0` or the bound violates the declared [`Sense`].
pub fn check_verified_gap(
    sense: Sense,
    incumbent: Rational,
    verified_bound: Rational,
    max_gap: Rational,
) -> Result<VerifiedGapReport> {
    if max_gap < Rational::ZERO {
        return Err(UnitError::new(
            RefusalCode::SupportMismatch,
            "registered max_gap must be non-negative",
        ));
    }
    let numerator = match sense {
        Sense::Minimize => {
            if incumbent < verified_bound {
                return Err(UnitError::new(
                    RefusalCode::SupportMismatch,
                    "minimization incumbent cannot be strictly below verified dual lower bound",
                ));
            }
            incumbent.checked_sub(verified_bound)?
        }
        Sense::Maximize => {
            if incumbent > verified_bound {
                return Err(UnitError::new(
                    RefusalCode::SupportMismatch,
                    "maximization incumbent cannot exceed verified dual upper bound",
                ));
            }
            verified_bound.checked_sub(incumbent)?
        }
    };
    let abs_bound = abs_rational(verified_bound)?;
    let denom = if abs_bound > Rational::ONE { abs_bound } else { Rational::ONE };
    let relative_gap = numerator.checked_div(denom)?;
    if relative_gap > max_gap {
        return Err(UnitError::new(
            RefusalCode::GapAboveBound,
            format!(
                "verified relative gap {}/{} exceeds registered bound {}/{}; label heuristic",
                relative_gap.num(),
                relative_gap.den(),
                max_gap.num(),
                max_gap.den()
            ),
        ));
    }
    Ok(VerifiedGapReport { relative_gap, max_gap })
}
