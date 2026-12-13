//! Exact supplied federal property-carrier hours-of-service clocks (plan ADR-RMX-05).
//!
//! This module evaluates a complete supplied history and planned suffix. It does not authenticate
//! records, discover a governing jurisdiction, implement split-sleeper/adverse-condition extensions,
//! or authorize field operation. Federal clock thresholds are fixed, not user configuration.

use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime as Time, Interval, Span};
use crate::units::Rational;

mod evaluate;
pub use evaluate::{audit, work_units, work_units_for};

/// Supported annual edition of the fixed federal property-carrier profile.
///
/// The implemented provisions are 49 CFR 395.1, 395.2 and 395.3, 2025 annual edition:
/// <https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol5/xhtml/CFR-2025-title49-vol5-part395.html>.
/// Other editions remain unknown rather than inheriting these rules silently.
pub const SUPPORTED_EDITION: &str = "2025";

/// Maximum complete duty-status intervals for one bounded audit.
pub const MAX_SEGMENTS: usize = 4096;
/// Maximum separately supplied short-haul tour declarations.
pub const MAX_TOURS: usize = 128;

/// The two ordinary federal property-carrier cumulative-duty cycles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cycle {
    /// 60 on-duty hours in seven carrier-designated consecutive 24-hour days.
    SixtyInSeven,
    /// 70 on-duty hours in eight carrier-designated consecutive 24-hour days.
    SeventyInEight,
}

/// A supplied edition and effective support for the fixed federal property-carrier rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RulePin {
    /// Stable supplied rule identity.
    pub id: String,
    /// Source reference for 49 CFR 395.1, 395.2 and 395.3.
    pub source: String,
    /// Explicit supplied edition; never inferred from the system date.
    pub edition: String,
    /// Half-open effective support; must cover the complete planned assessment.
    pub valid: Interval<Time>,
}

/// Location class needed only for the specific ready-mixed waiting provision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitLocation {
    /// With the vehicle at a jobsite.
    Jobsite,
    /// With the vehicle at a terminal.
    Terminal,
    /// Other or unestablished location; ordinary non-driving break rules still apply.
    Other,
}

/// Complete recorded or proposed duty state for an interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duty {
    /// Released from duty; may contribute to an uninterrupted qualifying rest.
    OffDuty,
    /// Sleeper berth, used only as consecutive ordinary rest; no split-sleeper extension.
    Sleeper,
    /// Driving a property-carrying commercial motor vehicle.
    Driving,
    /// On duty without driving, including other work and staffed availability.
    OnDuty,
    /// Waiting with the vehicle; the specific ready-mix exception has additional conditions.
    Waiting {
        /// Jobsite, terminal, or other/unknown location.
        location: WaitLocation,
        /// Whether another work activity is performed during the interval.
        other_work: bool,
    },
    /// An explicit unsupported interval, never silently filled as off-duty.
    Unknown,
}

/// One explicit duty interval, with an optional supplied maximum geodesic radius.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    /// Unique record identity within this complete clock.
    pub id: String,
    /// Positive half-open interval; all segments exactly partition coverage in time order.
    pub interval: Interval<Time>,
    /// Recorded or proposed status.
    pub duty: Duty,
    /// Supplied upper geodesic radius in air-miles from the normal reporting location.
    /// Required for every on-duty interval in a claimed short-haul/construction support.
    pub max_air_miles: Option<Rational>,
    /// Record or proposal evidence reference, not an authentication claim.
    pub evidence: String,
}

/// Supplied release and record evidence for one claimed 150-air-mile short-haul tour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortHaul {
    /// Actual first on-duty instant after the qualifying daily rest; cannot redefine an old clock.
    pub duty_start: Time,
    /// Return to the normal reporting location; absent means unestablished.
    pub returned_at: Option<Time>,
    /// Release from duty after returning, covered by the complete timeline.
    pub released_at: Option<Time>,
    /// Must equal the clock's exact normal reporting location.
    pub return_location: Option<String>,
    /// Supplied support for the required retained time records.
    pub records_evidence: Option<String>,
}

/// Explicit qualification facts for the construction-materials 24-hour cycle restart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstructionRestart {
    /// Supplied scope and eligibility evidence.
    pub evidence: String,
    /// Effective scope for the complete supplied chronology used by this audit,
    /// including the off-duty support of any claimed 24-hour restart.
    pub valid: Interval<Time>,
    /// Driver is used primarily in the defined construction transport.
    pub primarily_construction: Option<bool>,
    /// Transport is to/from active construction sites.
    pub active_sites: Option<bool>,
    /// No transported hazardous-material quantity requires placarding.
    pub no_placarded_hazmat: Option<bool>,
    /// Explicit source-pinned applicable radius, within the statutory 50..=75 air-mile range.
    pub radius_limit_air_miles: Option<Rational>,
    /// Source for the applicable federal or authorized intrastate radius.
    pub radius_rule: Option<String>,
}

/// One driver's complete history plus planned suffix on a supplied legal and carrier-day basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverClock {
    /// Exact driver identity, independent of truck identity.
    pub driver: String,
    /// Current decision; coverage at/after this point is a supplied plan, not observed execution.
    pub as_of: Time,
    /// Complete interval partitioned by `segments`; unknown history is never zero-filled.
    pub coverage: Interval<Time>,
    /// Explicit ordinary federal property-carrier rule pin; absent remains unknown.
    pub rule: Option<RulePin>,
    /// Carrier's established 60/7 or 70/8 cycle; absent remains unknown.
    pub cycle: Option<Cycle>,
    /// One carrier-designated 24-hour boundary, defining all equal-duration day buckets.
    /// It is not a generic civil-midnight/DST projection.
    pub carrier_day_origin: Option<Time>,
    /// Supplied completeness/source declaration for the covered records.
    pub records_evidence: Option<String>,
    /// Exact normal work-reporting location used by radius and return claims.
    pub reporting_location: String,
    /// Complete known or explicitly unknown chronology, including other work and breaks.
    pub segments: Vec<Segment>,
    /// Independently evaluated 150-air-mile short-haul claims; an invalid claim cannot waive ordinary rules.
    pub short_haul: Vec<ShortHaul>,
    /// Explicit ready-mixed delivery-vehicle declaration for the specific waiting provision.
    pub ready_mixed: Option<bool>,
    /// Optional construction-materials cycle restart with separately evidenced eligibility facts.
    pub construction_restart: Option<ConstructionRestart>,
}

/// Why a supplied clock is not established or a driving interval exceeds a fixed rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindingKind {
    /// Missing effective source pin.
    RuleUnknown,
    /// Supplied rule does not cover the planned interval.
    RuleOutsideSupport,
    /// Required record coverage or evidence is unknown.
    HistoryUnknown,
    /// No established ordinary cycle or designated day boundary.
    CycleUnknown,
    /// No fully covered ten-hour uninterrupted off-duty/sleeper rest before driving.
    DailyRestUnknown,
    /// More than eleven accumulated driving hours in one daily window.
    DrivingLimit,
    /// Driving extends beyond the fourteen-hour elapsed duty window.
    WindowLimit,
    /// More than eight accumulated driving hours without thirty consecutive non-driving minutes.
    BreakRequired,
    /// Driving occurs after exhausting the 60/7 or 70/8 on-duty allowance.
    CycleLimit,
}

/// A retained finding with exact time support and a historical/planned distinction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Failed or unestablished rule.
    pub kind: FindingKind,
    /// Start of its half-open support (or the decision point for a missing declaration).
    pub at: Time,
    /// End of support; equal to `at` only for a point declaration finding.
    pub until: Time,
    /// Whether the entire finding precedes `as_of`.
    pub historical: bool,
    /// Exact evaluated duration where the finding is quantitative.
    pub observed: Option<Span>,
    /// Fixed applicable duration where the finding is quantitative.
    pub limit: Option<Span>,
    /// Human-readable explanation that does not assert authenticated legality.
    pub detail: String,
}

/// Separately reported eligibility of a supplied exception or special waiting interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExceptionAudit {
    /// `ShortHaul150`, `ConstructionRestart24`, or `ReadyMixWaiting30`.
    pub kind: String,
    /// Claimed tour, rest support or waiting interval start.
    pub at: Time,
    /// Claimed interval end.
    pub until: Time,
    /// All supported conditions were established from supplied data.
    pub eligible: bool,
    /// Reasons for an ineligible/unknown claim; ordinary rules remain independent.
    pub reasons: Vec<String>,
}

/// Ordinary-rule clock arithmetic at a decision or at the end of the complete supplied timeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockState {
    /// Exact evaluation instant.
    pub at: Time,
    /// First duty after the most recent observed/proposed complete daily rest, if established.
    pub shift_start: Option<Time>,
    /// Daily driving consumed since that daily rest.
    pub driving: Span,
    /// Driving since the last thirty-minute consecutive non-driving interruption.
    pub driving_since_break: Span,
    /// Remaining eleven-hour driving allowance; absent when prior rest is unknown.
    pub driving_left: Option<Span>,
    /// Remaining fourteen-hour elapsed driving window; absent when prior rest is unknown.
    pub window_left: Option<Span>,
    /// On-duty time in the applicable carrier-day cycle after any established restart.
    pub cycle_on_duty: Option<Span>,
    /// Remaining 60/70-hour allowance, absent when history/cycle support is incomplete.
    pub cycle_left: Option<Span>,
}

/// Complete supplied-clock audit; a passing result never grants operational release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Audit {
    /// Exact driver identity.
    pub driver: String,
    /// Current decision clock.
    pub as_of: Time,
    /// End of the supplied chronology.
    pub evaluated_through: Time,
    /// All planned driving and required support passed the supported fixed rules.
    pub admissible: bool,
    /// `HosLimit` whenever planned admission is not established.
    pub refusal: Option<RefusalCode>,
    /// Historical findings remain visible without permanently poisoning later lawful work after reset.
    pub findings: Vec<Finding>,
    /// Explicit independent eligibility evaluations, including unsuccessful exemption claims.
    pub exceptions: Vec<ExceptionAudit>,
    /// Arithmetic using only chronology at/before the decision.
    pub at_decision: ClockState,
    /// Arithmetic after the complete planned suffix, clearly distinct from observed execution.
    pub at_end: ClockState,
}
