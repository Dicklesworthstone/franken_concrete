//! Checked UTC time and pinned civil projections (plan §8.10, §12.4).
//!
//! Civil conversion uses an explicit bounded transition table, never the host timezone, clock or tzdb.
//! Its digest includes the calendar, zone, tzdb edition, interval, offsets and fold/gap rules. Source
//! verification, signatures and registration belong to the caller; a digest alone is not authentication.

use crate::blake3::{ContentHash, hash_bytes};
use crate::ids::{AnchorRef, PlantId, SourceId};
use crate::refusal::RefusalCode;
use std::cmp::Ordering;
use std::fmt;

const MICROS_PER_SECOND: i64 = 1_000_000;
const MICROS_PER_DAY: i64 = 86_400 * MICROS_PER_SECOND;

fn overflow(what: &str) -> crate::units::UnitError {
    crate::units::UnitError::new(RefusalCode::TimeOverflow, format!("{what} overflows i64 microseconds"))
}

/// Exact UTC microseconds since the Unix epoch. Public tuple representation retained for compatibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConcreteTime(pub i64);

impl ConcreteTime {
    /// The Unix epoch, under the original API name.
    pub const EPOCH: Self = Self(0);
    /// The Unix epoch.
    pub const UNIX_EPOCH: Self = Self::EPOCH;
    /// Constructs an instant from its exact persisted value.
    #[must_use]
    pub const fn from_micros(micros: i64) -> Self {
        Self(micros)
    }
    /// Exact microseconds since the Unix epoch.
    #[must_use]
    pub const fn micros(self) -> i64 {
        self.0
    }
    /// Adds an elapsed span, refusing overflow with the existing UnitError contract.
    pub fn checked_add(self, span: Span) -> crate::units::Result<Self> {
        self.0.checked_add(span.0).map(Self).ok_or_else(|| overflow("an instant"))
    }
    /// Subtracts without first negating the span, including i64::MIN.
    pub fn checked_sub(self, span: Span) -> crate::units::Result<Self> {
        self.0.checked_sub(span.0).map(Self).ok_or_else(|| overflow("an instant"))
    }
    /// Signed elapsed span from another instant, under the original API name.
    pub fn since(self, earlier: Self) -> crate::units::Result<Span> {
        self.0.checked_sub(earlier.0).map(Span).ok_or_else(|| overflow("a span"))
    }
    /// Signed elapsed span from another instant.
    pub fn duration_since(self, earlier: Self) -> crate::units::Result<Span> {
        self.since(earlier)
    }
    /// Canonical little-endian bytes.
    #[must_use]
    pub const fn to_le_bytes(self) -> [u8; 8] {
        self.0.to_le_bytes()
    }
    /// Reads exact canonical little-endian bytes.
    #[must_use]
    pub const fn from_le_bytes(bytes: [u8; 8]) -> Self {
        Self(i64::from_le_bytes(bytes))
    }
}

/// Elapsed microseconds. An elapsed day is 86,400 seconds, not a civil operating day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span(pub i64);

impl Span {
    /// A zero elapsed span.
    pub const ZERO: Self = Self(0);
    /// Constructs an exact elapsed span.
    #[must_use]
    pub const fn from_micros(micros: i64) -> Self {
        Self(micros)
    }
    /// Constructs elapsed seconds with checked scaling, under the original API name.
    pub fn from_secs(seconds: i64) -> crate::units::Result<Self> {
        seconds.checked_mul(MICROS_PER_SECOND).map(Self).ok_or_else(|| overflow("a span"))
    }
    /// Constructs elapsed seconds with checked scaling.
    pub fn from_seconds(seconds: i64) -> crate::units::Result<Self> {
        Self::from_secs(seconds)
    }
    /// Constructs elapsed minutes.
    pub fn from_minutes(minutes: i64) -> crate::units::Result<Self> {
        Self(60 * MICROS_PER_SECOND).checked_mul(minutes)
    }
    /// Constructs elapsed hours.
    pub fn from_hours(hours: i64) -> crate::units::Result<Self> {
        Self(3_600 * MICROS_PER_SECOND).checked_mul(hours)
    }
    /// Constructs elapsed 24-hour days; a civil day may have 23 or 25 hours.
    pub fn from_days(days: i64) -> crate::units::Result<Self> {
        days.checked_mul(MICROS_PER_DAY).map(Self).ok_or_else(|| overflow("a span"))
    }
    /// Exact elapsed microseconds.
    #[must_use]
    pub const fn micros(self) -> i64 {
        self.0
    }
    /// Checked addition.
    pub fn checked_add(self, rhs: Self) -> crate::units::Result<Self> {
        self.0.checked_add(rhs.0).map(Self).ok_or_else(|| overflow("a span sum"))
    }
    /// Checked subtraction.
    pub fn checked_sub(self, rhs: Self) -> crate::units::Result<Self> {
        self.0.checked_sub(rhs.0).map(Self).ok_or_else(|| overflow("a span difference"))
    }
    /// Checked multiplication by an integer.
    pub fn checked_mul(self, rhs: i64) -> crate::units::Result<Self> {
        self.0.checked_mul(rhs).map(Self).ok_or_else(|| overflow("a span product"))
    }
}

/// A nonempty half-open interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Interval<T> {
    start: T,
    end: T,
}

impl<T: PartialOrd> Interval<T> {
    /// Validates ordered, comparable bounds.
    pub fn new(start: T, end: T) -> Result<Self, TimeError> {
        match start.partial_cmp(&end) {
            Some(Ordering::Less) => Ok(Self { start, end }),
            Some(_) => Err(TimeError::InvalidInterval),
            None => Err(TimeError::CalendarMismatch),
        }
    }
    /// Tests containment under the half-open convention.
    #[must_use]
    pub fn contains(&self, value: &T) -> bool {
        self.start <= *value && *value < self.end
    }
}
impl<T> Interval<T> {
    /// Inclusive start.
    #[must_use]
    pub const fn start(&self) -> &T {
        &self.start
    }
    /// Exclusive end.
    #[must_use]
    pub const fn end(&self) -> &T {
        &self.end
    }
}

/// The record's validity period, collection time, availability and journal recording time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QuadStamp {
    /// Start of the period the content holds for.
    pub valid_from: ConcreteTime,
    /// End of that period; equal to valid_from for an instant.
    pub valid_to: ConcreteTime,
    /// Source collection/capture time.
    pub collected: ConcreteTime,
    /// Earliest time the record was available to a decision maker.
    pub available: ConcreteTime,
    /// Journal recording time.
    pub recorded: ConcreteTime,
}
impl QuadStamp {
    /// Constructs a validity interval, preserving the existing 169 refusal for reversed bounds.
    pub fn new(
        valid_from: ConcreteTime,
        valid_to: ConcreteTime,
        collected: ConcreteTime,
        available: ConcreteTime,
        recorded: ConcreteTime,
    ) -> crate::units::Result<Self> {
        if valid_to < valid_from {
            return Err(crate::units::UnitError::new(
                RefusalCode::TimeOverflow,
                "a validity period that ends before it starts",
            ));
        }
        Ok(Self { valid_from, valid_to, collected, available, recorded })
    }
    /// Original as-of API: both the decision-time and journal-anchor cutoffs must hold.
    #[must_use]
    pub fn admits(&self, decision: ConcreteTime, anchor: ConcreteTime) -> bool {
        self.available <= decision && self.recorded <= anchor
    }
    /// Alias for the original as-of predicate; a backfill never improves an old information set.
    #[must_use]
    pub fn visible_as_of(self, decision: ConcreteTime, anchor: ConcreteTime) -> bool {
        self.admits(decision, anchor)
    }
    /// Refuses a record unavailable at decision time or not recorded by the anchor.
    pub fn ensure_visible_as_of(self, decision: ConcreteTime, anchor: ConcreteTime) -> crate::units::Result<()> {
        if self.admits(decision, anchor) {
            Ok(())
        } else {
            Err(crate::units::UnitError::new(
                RefusalCode::AvailableAfterDecision,
                "record is unavailable at the decision or not yet recorded at the anchor",
            ))
        }
    }
}

/// Valid-from/recorded projection for records that need only two temporal axes; retain QuadStamp for its full interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BiTime {
    /// Instant the fact concerns.
    pub valid: ConcreteTime,
    /// Journal recording instant.
    pub recorded: ConcreteTime,
}
impl From<QuadStamp> for BiTime {
    fn from(stamp: QuadStamp) -> Self {
        Self { valid: stamp.valid_from, recorded: stamp.recorded }
    }
}

/// Persisted instant together with the journal anchor bounding it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnchoredTime {
    /// Persisted instant.
    pub at: ConcreteTime,
    /// Externally witnessed journal frontier.
    pub anchor: AnchorRef,
}

/// Registry owner of a civil calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CalendarRef {
    /// A site's registered calendar.
    Site(PlantId),
    /// A publisher's stated calendar.
    Publisher(SourceId),
}

/// Validated civil date. Dates from different calendars are incomparable.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CivilDate {
    year: i32,
    month: u8,
    day: u8,
    calendar: CalendarRef,
}
impl CivilDate {
    /// Validates a proleptic Gregorian date. Year zero uses astronomical year numbering.
    pub fn new(year: i32, month: u8, day: u8, calendar: CalendarRef) -> Result<Self, TimeError> {
        validate_date(year, month, day)?;
        Ok(Self { year, month, day, calendar })
    }
    /// Astronomical Gregorian year.
    #[must_use]
    pub const fn year(&self) -> i32 {
        self.year
    }
    /// Month, 1–12.
    #[must_use]
    pub const fn month(&self) -> u8 {
        self.month
    }
    /// Day within its month.
    #[must_use]
    pub const fn day(&self) -> u8 {
        self.day
    }
    /// Calendar whose labels these are.
    #[must_use]
    pub const fn calendar(&self) -> CalendarRef {
        self.calendar
    }
    /// Compares only labels in the same calendar.
    pub fn checked_cmp(&self, other: &Self) -> Result<Ordering, TimeError> {
        self.partial_cmp(other).ok_or(TimeError::CalendarMismatch)
    }
    /// ISO 8601 date label, to be persisted alongside its calendar reference.
    #[must_use]
    pub fn iso_date(&self) -> String {
        format!("{}-{:02}-{:02}", iso_year(self.year), self.month, self.day)
    }
}
impl PartialOrd for CivilDate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (self.calendar == other.calendar)
            .then(|| (self.year, self.month, self.day).cmp(&(other.year, other.month, other.day)))
    }
}

/// Validated civil month, without cross-calendar ordering or elapsed-time arithmetic.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CivilMonth {
    year: i32,
    month: u8,
    calendar: CalendarRef,
}
impl CivilMonth {
    /// Validates the month.
    pub fn new(year: i32, month: u8, calendar: CalendarRef) -> Result<Self, TimeError> {
        validate_date(year, month, 1)?;
        Ok(Self { year, month, calendar })
    }
    /// Astronomical Gregorian year.
    #[must_use]
    pub const fn year(&self) -> i32 {
        self.year
    }
    /// Month, 1–12.
    #[must_use]
    pub const fn month(&self) -> u8 {
        self.month
    }
    /// Calendar whose labels these are.
    #[must_use]
    pub const fn calendar(&self) -> CalendarRef {
        self.calendar
    }
    /// Compares only labels in the same calendar.
    pub fn checked_cmp(&self, other: &Self) -> Result<Ordering, TimeError> {
        self.partial_cmp(other).ok_or(TimeError::CalendarMismatch)
    }
    /// ISO 8601 month label, to be persisted alongside its calendar reference.
    #[must_use]
    pub fn iso_month(&self) -> String {
        format!("{}-{:02}", iso_year(self.year), self.month)
    }
}
impl PartialOrd for CivilMonth {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        (self.calendar == other.calendar).then(|| (self.year, self.month).cmp(&(other.year, other.month)))
    }
}

/// A validated local clock reading, before resolution to UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalDateTime {
    year: i32,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
    microsecond: u32,
}
impl LocalDateTime {
    /// Validates all fields; leap-second labels are refused, never silently normalized.
    pub fn new(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        microsecond: u32,
    ) -> Result<Self, TimeError> {
        validate_date(year, month, day)?;
        if hour > 23 || minute > 59 || second > 59 || microsecond >= 1_000_000 {
            return Err(TimeError::InvalidCivilTime);
        }
        Ok(Self { year, month, day, hour, minute, second, microsecond })
    }
    /// Calendar and clock fields in canonical order.
    #[must_use]
    pub const fn fields(self) -> (i32, u8, u8, u8, u8, u8, u32) {
        (self.year, self.month, self.day, self.hour, self.minute, self.second, self.microsecond)
    }
    fn nominal_micros(self) -> i128 {
        i128::from(days_from_civil(self.year, self.month, self.day)) * i128::from(MICROS_PER_DAY)
            + i128::from(u32::from(self.hour) * 3600 + u32::from(self.minute) * 60 + u32::from(self.second))
                * i128::from(MICROS_PER_SECOND)
            + i128::from(self.microsecond)
    }
    fn from_nominal_micros(micros: i128) -> Result<Self, TimeError> {
        let day = i64::try_from(micros.div_euclid(i128::from(MICROS_PER_DAY))).map_err(|_| TimeError::Overflow)?;
        let within = micros.rem_euclid(i128::from(MICROS_PER_DAY));
        let seconds = (within / i128::from(MICROS_PER_SECOND)) as u32;
        let (year, month, date) = civil_from_days(day)?;
        Self::new(
            year,
            month,
            date,
            (seconds / 3600) as u8,
            (seconds / 60 % 60) as u8,
            (seconds % 60) as u8,
            (within % i128::from(MICROS_PER_SECOND)) as u32,
        )
    }
}

/// Registered rule for repeated clock readings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FoldRule {
    /// Prefer source offset; absent it, select the earlier instant (§8.10).
    Earlier,
    /// Require a source offset when the reading is repeated.
    RequireSourceOffset,
}
/// Registered rule for nonexistent clock readings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GapRule {
    /// Refuse nonexistent local readings.
    Refuse,
    /// Permit a source-stated adjoining offset and preserve its original reading.
    SourceOffset,
}
/// Explicit calendar policies; there is deliberately no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CivilRules {
    /// Repeated-reading policy.
    pub fold: FoldRule,
    /// Nonexistent-reading policy.
    pub gap: GapRule,
}
/// A UTC offset transition; its new offset applies at this instant inclusively.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OffsetTransition {
    /// UTC transition instant.
    pub at: ConcreteTime,
    /// Seconds east of UTC after the transition.
    pub offset_after_seconds: i32,
}
/// Exact reproduction identity of a registered civil table.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CalendarPin {
    /// Site/publisher registry owner.
    pub calendar: CalendarRef,
    /// Stated zone name (never sufficient as a pin alone).
    pub zone: String,
    /// Explicit tzdb edition.
    pub tzdb_version: String,
    /// BLAKE3 digest of the table, support, owner and policies.
    pub table_digest: ContentHash,
}
/// UTC plus its original civil reading and offset, including a source-resolved gap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CivilProjection {
    /// Resolved UTC instant.
    pub utc: ConcreteTime,
    /// Original or projected civil reading.
    pub local: LocalDateTime,
    /// Offset used for this conversion, in seconds east of UTC.
    pub offset_seconds: i32,
    /// Calendar-qualified civil date.
    pub date: CivilDate,
    /// Calendar-qualified civil month.
    pub month: CivilMonth,
    /// Reproduction pin.
    pub pin: CalendarPin,
    /// Whether a source offset resolved a nonexistent reading.
    pub source_resolved_gap: bool,
}
/// Immutable registered civil rules over a bounded UTC interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteCivilTime {
    pin: CalendarPin,
    interval: Interval<ConcreteTime>,
    initial_offset_seconds: i32,
    transitions: Vec<OffsetTransition>,
    rules: CivilRules,
}

impl SiteCivilTime {
    /// Validates support, pins and strictly ordered transitions. There is no host tzdb fallback.
    pub fn new(
        calendar: CalendarRef,
        zone: impl Into<String>,
        tzdb_version: impl Into<String>,
        interval: Interval<ConcreteTime>,
        initial_offset_seconds: i32,
        transitions: Vec<OffsetTransition>,
        rules: CivilRules,
    ) -> Result<Self, TimeError> {
        let zone = zone.into();
        let tzdb_version = tzdb_version.into();
        if zone.is_empty() || tzdb_version.is_empty() || zone.trim() != zone || tzdb_version.trim() != tzdb_version {
            return Err(TimeError::UnpinnedCalendar);
        }
        validate_offset(initial_offset_seconds)?;
        let mut previous = *interval.start();
        for transition in &transitions {
            validate_offset(transition.offset_after_seconds)?;
            if transition.at <= previous || !interval.contains(&transition.at) {
                return Err(TimeError::InvalidTransitionTable);
            }
            previous = transition.at;
        }
        let mut bytes = b"fconc-civil-table-v1\0".to_vec();
        match calendar {
            CalendarRef::Site(id) => {
                bytes.push(0);
                bytes.extend_from_slice(&id.to_le_bytes());
            }
            CalendarRef::Publisher(id) => {
                bytes.push(1);
                bytes.extend_from_slice(&id.to_le_bytes());
            }
        }
        for text in [&zone, &tzdb_version] {
            bytes.extend_from_slice(&(text.len() as u64).to_le_bytes());
            bytes.extend_from_slice(text.as_bytes());
        }
        bytes.extend_from_slice(&interval.start().to_le_bytes());
        bytes.extend_from_slice(&interval.end().to_le_bytes());
        bytes.extend_from_slice(&initial_offset_seconds.to_le_bytes());
        bytes.push(match rules.fold {
            FoldRule::Earlier => 0,
            FoldRule::RequireSourceOffset => 1,
        });
        bytes.push(match rules.gap {
            GapRule::Refuse => 0,
            GapRule::SourceOffset => 1,
        });
        bytes.extend_from_slice(&(transitions.len() as u64).to_le_bytes());
        for transition in &transitions {
            bytes.extend_from_slice(&transition.at.to_le_bytes());
            bytes.extend_from_slice(&transition.offset_after_seconds.to_le_bytes());
        }
        let table_digest = hash_bytes(&bytes);
        Ok(Self {
            pin: CalendarPin { calendar, zone, tzdb_version, table_digest },
            interval,
            initial_offset_seconds,
            transitions,
            rules,
        })
    }

    /// The exact reproduction identity.
    #[must_use]
    pub fn pin(&self) -> &CalendarPin {
        &self.pin
    }

    /// Projects a supported UTC instant, applying a transition's new offset inclusively.
    pub fn project(&self, utc: ConcreteTime) -> Result<CivilProjection, TimeError> {
        let offset = self.offset_at(utc)?;
        let local = LocalDateTime::from_nominal_micros(
            i128::from(utc.micros()) + i128::from(offset) * i128::from(MICROS_PER_SECOND),
        )?;
        self.projection(utc, local, offset, false)
    }

    /// Resolves a local reading under registered policy, preserving its source offset.
    ///
    /// An ordinary/fold source offset must match a table candidate. A gap needs SourceOffset policy
    /// and one of its adjoining offsets. A local reading beyond the table's support never extrapolates.
    pub fn resolve(
        &self,
        local: LocalDateTime,
        source_offset_seconds: Option<i32>,
    ) -> Result<CivilProjection, TimeError> {
        if let Some(offset) = source_offset_seconds {
            validate_offset(offset)?;
        }
        let nominal = local.nominal_micros();
        let mut offsets = vec![self.initial_offset_seconds];
        offsets.extend(self.transitions.iter().map(|t| t.offset_after_seconds));
        offsets.sort_unstable();
        offsets.dedup();
        let mut candidates = Vec::new();
        for offset in offsets {
            let utc = nominal - i128::from(offset) * i128::from(MICROS_PER_SECOND);
            let Ok(micros) = i64::try_from(utc) else {
                continue;
            };
            let utc = ConcreteTime::from_micros(micros);
            if self.offset_at(utc) == Ok(offset) {
                candidates.push((utc, offset));
            }
        }
        candidates.sort_unstable();
        if let Some(stated) = source_offset_seconds {
            if let Some(&(utc, offset)) = candidates.iter().find(|(_, offset)| *offset == stated) {
                return self.projection(utc, local, offset, false);
            }
            if !candidates.is_empty() {
                return Err(TimeError::AmbiguousCivilTime);
            }
        } else if candidates.len() == 1 || (!candidates.is_empty() && self.rules.fold == FoldRule::Earlier) {
            let (utc, offset) = candidates[0];
            return self.projection(utc, local, offset, false);
        } else if !candidates.is_empty() {
            return Err(TimeError::AmbiguousCivilTime);
        }

        let mut before = self.initial_offset_seconds;
        for transition in &self.transitions {
            let after = transition.offset_after_seconds;
            let edge = i128::from(transition.at.micros());
            let start = edge + i128::from(before) * i128::from(MICROS_PER_SECOND);
            let end = edge + i128::from(after) * i128::from(MICROS_PER_SECOND);
            if after > before && nominal >= start && nominal < end {
                let offset = source_offset_seconds.filter(|o| *o == before || *o == after);
                if let (GapRule::SourceOffset, Some(offset)) = (self.rules.gap, offset) {
                    let micros = i64::try_from(nominal - i128::from(offset) * i128::from(MICROS_PER_SECOND))
                        .map_err(|_| TimeError::Overflow)?;
                    let utc = ConcreteTime::from_micros(micros);
                    if !self.interval.contains(&utc) {
                        return Err(TimeError::OutsideCalendarInterval);
                    }
                    return self.projection(utc, local, offset, true);
                }
                return Err(TimeError::AmbiguousCivilTime);
            }
            before = after;
        }
        Err(TimeError::OutsideCalendarInterval)
    }

    fn offset_at(&self, utc: ConcreteTime) -> Result<i32, TimeError> {
        if !self.interval.contains(&utc) {
            return Err(TimeError::OutsideCalendarInterval);
        }
        let index = self.transitions.partition_point(|transition| transition.at <= utc);
        Ok(if index == 0 { self.initial_offset_seconds } else { self.transitions[index - 1].offset_after_seconds })
    }
    fn projection(
        &self,
        utc: ConcreteTime,
        local: LocalDateTime,
        offset_seconds: i32,
        source_resolved_gap: bool,
    ) -> Result<CivilProjection, TimeError> {
        Ok(CivilProjection {
            utc,
            local,
            offset_seconds,
            date: CivilDate::new(local.year, local.month, local.day, self.pin.calendar)?,
            month: CivilMonth::new(local.year, local.month, self.pin.calendar)?,
            pin: self.pin.clone(),
            source_resolved_gap,
        })
    }
}

/// Checked-time, visibility and calendar failures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeError {
    /// Checked arithmetic did not fit i64 microseconds.
    Overflow,
    /// Empty or reversed interval.
    InvalidInterval,
    /// Nonexistent Gregorian date.
    InvalidCivilDate,
    /// Invalid clock field/offset, including unsupported leap-second labels.
    InvalidCivilTime,
    /// Missing/malformed timezone name or tzdb edition.
    UnpinnedCalendar,
    /// Gap, fold or contradictory source offset unresolved by policy.
    AmbiguousCivilTime,
    /// Projection lies outside pinned support.
    OutsideCalendarInterval,
    /// Incomparable civil calendars.
    CalendarMismatch,
    /// Invalid transition ordering or support.
    InvalidTransitionTable,
    /// Record unavailable at decision time or not yet recorded at the anchor.
    Unavailable,
}
impl TimeError {
    /// Registered refusal; malformed/unsupported civil values are support mismatches.
    #[must_use]
    pub const fn refusal(self) -> RefusalCode {
        match self {
            Self::Overflow => RefusalCode::TimeOverflow,
            Self::UnpinnedCalendar => RefusalCode::TzRuleUnpinned,
            Self::AmbiguousCivilTime => RefusalCode::CivilTimeAmbiguous,
            Self::Unavailable => RefusalCode::AvailableAfterDecision,
            Self::InvalidInterval
            | Self::InvalidCivilDate
            | Self::InvalidCivilTime
            | Self::OutsideCalendarInterval
            | Self::CalendarMismatch
            | Self::InvalidTransitionTable => RefusalCode::SupportMismatch,
        }
    }
}
impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.refusal())
    }
}
impl std::error::Error for TimeError {}

fn validate_date(year: i32, month: u8, day: u8) -> Result<(), TimeError> {
    let leap = year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0);
    let days = match month {
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return Err(TimeError::InvalidCivilDate),
    };
    if day == 0 || day > days { Err(TimeError::InvalidCivilDate) } else { Ok(()) }
}
fn validate_offset(offset: i32) -> Result<(), TimeError> {
    if !(-86_399..=86_399).contains(&offset) { Err(TimeError::InvalidCivilTime) } else { Ok(()) }
}
fn iso_year(year: i32) -> String {
    match year {
        0..=9999 => format!("{year:04}"),
        ..0 => format!("-{:06}", -i64::from(year)),
        _ => format!("+{year:06}"),
    }
}

// Gregorian 400-year eras with March as month zero; signed era division is Euclidean.
fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let year = i64::from(year) - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let y = year.rem_euclid(400);
    let month = i64::from(month) + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * month + 2) / 5 + i64::from(day) - 1;
    era * 146_097 + y * 365 + y / 4 - y / 100 + day_of_year - 719_468
}
fn civil_from_days(days: i64) -> Result<(i32, u8, u8), TimeError> {
    let shifted = days.checked_add(719_468).ok_or(TimeError::Overflow)?;
    let era = shifted.div_euclid(146_097);
    let day_in_era = shifted.rem_euclid(146_097);
    let year_in_era = (day_in_era - day_in_era / 1460 + day_in_era / 36_524 - day_in_era / 146_096) / 365;
    let day_of_year = day_in_era - (365 * year_in_era + year_in_era / 4 - year_in_era / 100);
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = march_month + if march_month < 10 { 3 } else { -9 };
    let year = era * 400 + year_in_era + i64::from(month <= 2);
    Ok((i32::try_from(year).map_err(|_| TimeError::Overflow)?, month as u8, day as u8))
}
