//! `ConcreteTime` and the bitemporal as-of (ADR-UNIT-12; §8.10).
//!
//! [`ConcreteTime`] is UTC microseconds since the Unix epoch; [`Span`] is elapsed microseconds. All arithmetic is
//! checked: overflow refuses 169, never saturates or wraps. Civil projections (`SiteCivilTime`, tzdb pins, DST
//! fold and gap rules; 237, 238) are GATE-TZ-01's and are not built here.

use crate::refusal::RefusalCode;
use crate::units::{Result, UnitError};

fn overflow(what: &str) -> UnitError {
    UnitError::new(RefusalCode::TimeOverflow, format!("{what} overflows i64 microseconds"))
}

/// Elapsed time, in microseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span(pub i64);

impl Span {
    /// Zero.
    pub const ZERO: Self = Self(0);

    /// `s` seconds.
    ///
    /// # Errors
    /// 169 on overflow.
    pub fn from_secs(s: i64) -> Result<Self> {
        s.checked_mul(1_000_000).map(Self).ok_or_else(|| overflow("a span"))
    }

    /// `d` days of 86,400 s (elapsed days; civil days are a projection).
    ///
    /// # Errors
    /// 169 on overflow.
    pub fn from_days(d: i64) -> Result<Self> {
        d.checked_mul(86_400_000_000).map(Self).ok_or_else(|| overflow("a span"))
    }

    /// `self + o`.
    ///
    /// # Errors
    /// 169 on overflow.
    pub fn checked_add(self, o: Self) -> Result<Self> {
        self.0.checked_add(o.0).map(Self).ok_or_else(|| overflow("a span sum"))
    }
}

/// A UTC instant, in microseconds since 1970-01-01T00:00:00Z.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConcreteTime(pub i64);

impl ConcreteTime {
    /// The epoch.
    pub const EPOCH: Self = Self(0);

    /// `self + d`.
    ///
    /// # Errors
    /// 169 on overflow.
    pub fn checked_add(self, d: Span) -> Result<Self> {
        self.0.checked_add(d.0).map(Self).ok_or_else(|| overflow("an instant"))
    }

    /// `self − d`.
    ///
    /// # Errors
    /// 169 on overflow.
    pub fn checked_sub(self, d: Span) -> Result<Self> {
        self.0.checked_sub(d.0).map(Self).ok_or_else(|| overflow("an instant"))
    }

    /// The span from `earlier` to `self`.
    ///
    /// # Errors
    /// 169 on overflow.
    pub fn since(self, earlier: Self) -> Result<Span> {
        self.0.checked_sub(earlier.0).map(Span).ok_or_else(|| overflow("a span"))
    }
}

/// The four times of a record (E024): when its content holds, when it was collected, when it became available to
/// a decision maker, and when FC recorded it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuadStamp {
    /// Start of the period the content holds for.
    pub valid_from: ConcreteTime,
    /// End of that period (inclusive of `valid_from`; equal for an instant).
    pub valid_to: ConcreteTime,
    /// When the source collected it.
    pub collected: ConcreteTime,
    /// When it was available to a decision maker (a publisher's release).
    pub available: ConcreteTime,
    /// When FC recorded it.
    pub recorded: ConcreteTime,
}

impl QuadStamp {
    /// A stamp.
    ///
    /// # Errors
    /// 169 when `valid_to` precedes `valid_from`.
    pub fn new(valid_from: ConcreteTime, valid_to: ConcreteTime, collected: ConcreteTime, available: ConcreteTime, recorded: ConcreteTime) -> Result<Self> {
        if valid_to < valid_from {
            return Err(UnitError::new(RefusalCode::TimeOverflow, "a validity period that ends before it starts"));
        }
        Ok(Self { valid_from, valid_to, collected, available, recorded })
    }

    /// Whether the as-of view at decision time `t`, replayed from `anchor`, admits this record: `available ≤ t` and
    /// `recorded ≤ anchor`. A backfill recorded after the anchor never improves an earlier information set.
    #[must_use]
    pub fn admits(&self, t: ConcreteTime, anchor: ConcreteTime) -> bool {
        self.available <= t && self.recorded <= anchor
    }
}
