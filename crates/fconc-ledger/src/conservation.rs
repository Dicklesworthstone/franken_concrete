//! Exact conserved model transitions and unadjusted observations (ADR-CONS-01..03).
//!
//! This supplied Sim chemistry registry does not establish matdb admission or authenticated
//! provenance. Every reaction is checked against every element in its participating formulas.
//! Paired internal transfers, evidenced external flows and reaction extents are distinct inputs.
//! A scenario is staged privately; a refusal publishes no partial inventory.
//!
//! Species and element values use exact moles. Energy uses 10^-8 J, delivery identities use
//! micrograms, and postings use declared currency/price-year minor units. Volume is not conserved.

pub mod carbon;
mod checks;
mod chemistry;
mod model;
mod observations;
pub mod persistence;
mod replay;

pub use chemistry::Chemistry;
pub use model::*;
pub use replay::{ConservedLedger, audit};

use fconc_core::blake3::ContentHash;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::{Rational, Result, UnitError};

fn violation(detail: impl Into<String>) -> UnitError {
    UnitError::new(RefusalCode::ConservationViolation, detail)
}

fn name(value: &str, what: &str) -> Result<()> {
    if value.is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
        return Err(violation(format!("{what} must be a nonempty bounded identifier")));
    }
    Ok(())
}

fn nonnegative(value: Rational, what: &str) -> Result<()> {
    if value < Rational::ZERO {
        return Err(violation(format!("{what} cannot be negative")));
    }
    Ok(())
}

fn positive(value: Rational, what: &str) -> Result<()> {
    if value <= Rational::ZERO {
        return Err(violation(format!("{what} must be positive")));
    }
    Ok(())
}

fn evidence(value: ContentHash, what: &str) -> Result<()> {
    if value == ContentHash([0; 32]) {
        return Err(UnitError::new(RefusalCode::MissingProvenance, format!("{what} is missing")));
    }
    Ok(())
}

fn bounded(len: usize, what: &str) -> Result<()> {
    if len > 4096 {
        return Err(violation(format!("{what} exceeds the 4096-entry budget")));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
