//! Exact integers on the wire (ADR-UNIT-14; INV-UNIT-5): a canonical decimal string matching `-?(0|[1-9][0-9]*)`,
//! never a JSON number. Anything else refuses 175; a canonical string outside `i128` refuses 172.

use super::{Result, UnitError};
use crate::refusal::RefusalCode;

/// The canonical decimal string of `q`.
#[must_use]
pub fn format_exact(q: i128) -> String {
    q.to_string()
}

/// Parses a canonical decimal string.
///
/// # Errors
/// 175 for an empty string, a sign other than one leading `-`, `-0`, a leading zero, or any non-digit (spaces,
/// `+`, `.`, `e`); 172 for a canonical value outside `i128`.
pub fn parse_exact(s: &str) -> Result<i128> {
    let bad = |why: &str| UnitError::new(RefusalCode::NonCanonicalExactInteger, format!("{s:?} is not a canonical exact integer: {why}"));
    let digits = s.strip_prefix('-').unwrap_or(s);
    if digits.is_empty() {
        return Err(bad("no digits"));
    }
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad("a character other than a digit or one leading '-'"));
    }
    if digits.len() > 1 && digits.starts_with('0') {
        return Err(bad("a leading zero"));
    }
    if s.starts_with('-') && digits == "0" {
        return Err(bad("-0"));
    }
    s.parse::<i128>().map_err(|_| UnitError::new(RefusalCode::QuantityOverflow, format!("{s} does not fit i128")))
}
