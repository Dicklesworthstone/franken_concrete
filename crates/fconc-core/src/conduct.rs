//! Explicit order discharge terms (§9.5, §19.5) and read-only Sim checks.
//!
//! Material age is always measured from first contact. A source-stated event can
//! change the contractual clock without making the concrete younger. The caller supplies
//! readings for the same load. Source authentication and waiver admission are outside this slice.

use crate::ids::{RuleEditionId, SourceId};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime, Interval, Span};

/// Whether a supplied synthetic C94 edition label includes its year and optional revision.
pub fn is_dated_c94_label(edition: &str) -> bool {
    edition.strip_prefix("C94-").is_some_and(|suffix| {
        let bytes = suffix.as_bytes();
        matches!(bytes, [a, b] if a.is_ascii_digit() && b.is_ascii_digit())
            || matches!(bytes, [a, b, c] if a.is_ascii_digit() && b.is_ascii_digit() && c.is_ascii_lowercase())
    })
}

/// Party or document establishing the limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermSource {
    /// Purchaser-stated limits.
    Purchaser,
    /// Producer-stated limits when the purchaser is silent.
    ProducerSet,
    /// The governing specification.
    Specification(SourceId),
}

/// Ticket event the source explicitly designates as the origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorEvent {
    /// Departure.
    Departed,
    /// Arrival at the jobsite.
    Arrived,
    /// Start of placement.
    PourStarted,
}

/// Origin of the contractual clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockAnchor {
    /// First cement–water contact.
    FirstContact,
    /// An event named by the source.
    Stated(AnchorEvent),
}

/// Explicit time and/or drum limits, bound to a source, pinned edition and validity interval.
/// ```compile_fail
/// let _: fconc_core::conduct::DischargeTerm = Default::default();
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DischargeTerm {
    source: TermSource,
    edition: RuleEditionId,
    valid: Interval<ConcreteTime>,
    clock: ClockAnchor,
    limit_min: Option<u16>,
    limit_revs: Option<u16>,
}

impl DischargeTerm {
    /// Captures the caller's term. Zero is an explicit immediate limit.
    pub fn new(
        source: TermSource, edition: RuleEditionId, valid: Interval<ConcreteTime>,
        clock: ClockAnchor, limit_min: Option<u16>, limit_revs: Option<u16>,
    ) -> Result<Self, ConductError> {
        if limit_min.is_none() && limit_revs.is_none() {
            return Err(invalid("the order must state a minute limit, revolution limit, or both"));
        }
        Ok(Self { source, edition, valid, clock, limit_min, limit_revs })
    }

    /// The party or specification establishing the term.
    pub const fn source(&self) -> TermSource { self.source }
    /// The caller's registered edition identity.
    pub const fn edition(&self) -> RuleEditionId { self.edition }
    /// Half-open interval in which the term applies.
    pub const fn valid(&self) -> Interval<ConcreteTime> { self.valid }
    /// The term's clock.
    pub const fn clock(&self) -> ClockAnchor { self.clock }
    /// Stated minute limit.
    pub const fn limit_min(&self) -> Option<u16> { self.limit_min }
    /// Stated revolution limit.
    pub const fn limit_revs(&self) -> Option<u16> { self.limit_revs }
}

/// Time and cumulative drum revolutions since first contact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadReading {
    /// Reading time.
    pub at: ConcreteTime,
    /// Cumulative turns attributable to the load, including those before any other anchor.
    pub revolutions: Option<u32>,
}

/// The same first contact follows material through splits and reassignments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadClock {
    /// First cement–water contact in the material genealogy.
    pub first_contact: ConcreteTime,
    /// The designated event reading. At release this may be a forecast inside the
    /// charged horizon. A future event reading must include the effect of latency.
    pub stated: Option<(AnchorEvent, LoadReading)>,
}

/// Stage of the check. At release, the harness latency and the remaining journey are
/// disjoint forecast intervals. Both contribute to the predicted discharge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckStage {
    /// Check actual discharge.
    Discharge,
    /// Check predicted discharge at a proposed release.
    Release {
        /// Time from the end of latency until discharge.
        to_discharge: Span,
        /// Charged decision latency.
        latency: Span,
        /// Predicted turns from the end of latency until discharge.
        to_discharge_revs: Option<u32>,
        /// Predicted turns during latency.
        latency_revs: Option<u32>,
    },
}

/// Exact quantities at the assessed discharge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DischargeCheck {
    /// Elapsed time from first contact.
    pub physical_age: Span,
    /// Elapsed time under the term.
    pub term_age: Span,
    /// Turns under the term when the readings are complete.
    pub term_revolutions: Option<u64>,
    /// Inclusive time margin, if the term limits minutes.
    pub remaining_time: Option<Span>,
    /// Inclusive turn margin, if the term limits revolutions.
    pub remaining_revolutions: Option<u64>,
}

/// A refused calculation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConductError {
    /// Registered refusal.
    pub code: RefusalCode,
    /// Failed precondition.
    pub reason: &'static str,
}

fn invalid(reason: &'static str) -> ConductError {
    ConductError { code: RefusalCode::DischargeTermUnmet, reason }
}

fn time_overflow(_: crate::units::UnitError) -> ConductError {
    ConductError { code: RefusalCode::TimeOverflow, reason: "discharge time exceeds the microsecond representation" }
}

/// Evaluate every declared limit. Equality passes. Insufficient readings, term absence or expiry
/// refuse 102. Predicted overruns refuse 101 and actual overruns refuse 102. This read-only
/// simulation calculation never authorizes release or presumes an operative waiver.
pub fn check_sim_discharge(
    term: Option<&DischargeTerm>, clock: LoadClock, current: LoadReading, stage: CheckStage,
) -> Result<DischargeCheck, ConductError> {
    let term = term.ok_or_else(|| invalid("no discharge term was supplied"))?;
    let origin = match term.clock {
        ClockAnchor::FirstContact => LoadReading { at: clock.first_contact, revolutions: Some(0) },
        ClockAnchor::Stated(event) => clock.stated.filter(|(observed, _)| *observed == event)
            .map(|(_, reading)| reading).ok_or_else(|| invalid("the term's stated anchor has no matching reading"))?,
    };
    if origin.at < clock.first_contact || current.at < clock.first_contact {
        return Err(invalid("load readings cannot precede first cement–water contact"));
    }
    if let (Some(observed), Some(start)) = (current.revolutions, origin.revolutions)
        && ((origin.at <= current.at && start > observed) || (origin.at > current.at && start < observed))
    {
        return Err(invalid("the cumulative drum readings disagree with the order of the load events"));
    }
    let (at, total_turns, overrun) = match stage {
        CheckStage::Discharge => (current.at, current.revolutions.map(u64::from), RefusalCode::DischargeTermUnmet),
        CheckStage::Release { to_discharge, latency, to_discharge_revs, latency_revs } => {
            if to_discharge < Span::ZERO || latency < Span::ZERO {
                return Err(invalid("predicted duration and charged latency must be nonnegative"));
            }
            let at = current.at.checked_add(latency).and_then(|time| time.checked_add(to_discharge)).map_err(time_overflow)?;
            let turns = current.revolutions.zip(latency_revs).zip(to_discharge_revs)
                .map(|((observed, latency), future)| u64::from(observed) + u64::from(latency) + u64::from(future));
            (at, turns, RefusalCode::LoadPastSpecAge)
        }
    };
    if at < origin.at {
        return Err(invalid("the clock's designated event falls after discharge"));
    }
    let turns = total_turns.zip(origin.revolutions).map(|(total, start)| {
        total.checked_sub(u64::from(start)).ok_or_else(|| invalid("the discharge counter fell below its anchor"))
    }).transpose()?;
    if !term.valid.contains(&current.at) || !term.valid.contains(&at) {
        return Err(invalid("the term does not cover the decision and discharge instants"));
    }
    let physical_age = at.since(clock.first_contact).map_err(time_overflow)?;
    let term_age = at.since(origin.at).map_err(time_overflow)?;
    let remaining_revolutions = match term.limit_revs {
        Some(limit) => {
            let turns = turns.ok_or_else(|| invalid("a revolution limit requires complete observed and forecast counts"))?;
            Some(u64::from(limit).checked_sub(turns).ok_or(ConductError { code: overrun, reason: "discharge exceeds the stated revolution limit" })?)
        }
        None => None,
    };
    let remaining_time = match term.limit_min {
        Some(minutes) => {
            let allowed = Span::from_minutes(i64::from(minutes)).map_err(time_overflow)?;
            if term_age > allowed {
                return Err(ConductError { code: overrun, reason: "discharge exceeds the stated time limit" });
            }
            Some(allowed.checked_sub(term_age).map_err(time_overflow)?)
        }
        None => None,
    };
    Ok(DischargeCheck { physical_age, term_age, term_revolutions: turns, remaining_time, remaining_revolutions })
}

#[cfg(test)]
mod tests;
