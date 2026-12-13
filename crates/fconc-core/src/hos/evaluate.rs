//! Bounded exact event sweep for the supplied federal property-carrier profile.

use super::{
    Audit, ClockState, Cycle, DriverClock, Duty, ExceptionAudit, Finding, FindingKind, MAX_SEGMENTS, MAX_TOURS,
    SUPPORTED_EDITION, Segment, ShortHaul, WaitLocation,
};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime as Time, Span};
use crate::units::{Rational, Result, UnitError};
use std::collections::BTreeSet;

const MINUTE: i64 = 60_000_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
const MAX_COVERAGE: i64 = 64 * DAY;
const DAILY_REST: i64 = 10 * HOUR;
const DAILY_DRIVING: i64 = 11 * HOUR;
const DUTY_WINDOW: i64 = 14 * HOUR;
const BREAK_DRIVING: i64 = 8 * HOUR;
const BREAK_LENGTH: i64 = 30 * MINUTE;
const ORDINARY_RESTART: i64 = 34 * HOUR;
const CONSTRUCTION_RESTART: i64 = 24 * HOUR;

/// Conservative deterministic logical-work charge for a complete clock audit.
///
/// The audit uses prefix sums and binary searches, with at most 65 carrier-day boundaries in
/// the supported 64-day coverage. The charge includes bounded chronology/radius passes, tour
/// lookup, event splitting and finding ordering; it does not represent elapsed CPU time.
pub fn work_units(clock: &DriverClock) -> usize {
    work_units_for(clock.segments.len(), clock.short_haul.len())
}

/// Charge an audit before constructing a tentative timeline, using its maximum record counts.
///
/// Counts outside the admitted input bounds still saturate safely. Callers can reserve for
/// proposed interval splits without cloning fabricated duty records.
pub fn work_units_for(segments: usize, tours: usize) -> usize {
    let width = segments.saturating_add(1);
    let log = if width <= 1 { 0 } else { usize::BITS as usize - (width - 1).leading_zeros() as usize };
    segments
        .saturating_add(65)
        .saturating_mul(log.saturating_mul(2).saturating_add(16))
        .saturating_add(tours.saturating_mul(log.saturating_add(16)))
        .saturating_add(512)
}

fn invalid(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::InfeasibleAction, detail)
}

fn text(value: &str, name: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 1024 {
        return Err(invalid(&format!("{name} must contain 1..=1024 nonblank bytes")));
    }
    Ok(())
}

fn optional_text(value: &Option<String>, name: &str) -> Result<()> {
    if let Some(value) = value {
        text(value, name)?;
    }
    Ok(())
}

fn is_duty(status: Duty) -> bool {
    matches!(status, Duty::Driving | Duty::OnDuty | Duty::Waiting { .. })
}

fn is_rest(status: Duty) -> bool {
    matches!(status, Duty::OffDuty | Duty::Sleeper)
}

fn validate(clock: &DriverClock) -> Result<()> {
    text(&clock.driver, "driver")?;
    text(&clock.reporting_location, "reporting location")?;
    optional_text(&clock.records_evidence, "records evidence")?;
    let start = clock.coverage.start().0;
    let end = clock.coverage.end().0;
    let length = end as i128 - start as i128;
    if length <= 0 || length > MAX_COVERAGE as i128 {
        return Err(invalid("clock coverage must be positive and at most 64 elapsed days"));
    }
    if clock.as_of.0 < start || clock.as_of.0 > end {
        return Err(invalid("decision time must lie within supplied coverage"));
    }
    if clock.segments.is_empty() || clock.segments.len() > MAX_SEGMENTS {
        return Err(invalid("clock requires 1..=4096 complete duty segments"));
    }
    if clock.short_haul.len() > MAX_TOURS {
        return Err(invalid("clock permits at most 128 short-haul claims"));
    }
    if let Some(rule) = &clock.rule {
        text(&rule.id, "rule identity")?;
        text(&rule.source, "rule source")?;
        text(&rule.edition, "rule edition")?;
        if rule.valid.start() >= rule.valid.end() {
            return Err(invalid("rule effective support must be positive"));
        }
    }
    let mut next = start;
    let mut ids = BTreeSet::new();
    for segment in &clock.segments {
        text(&segment.id, "segment identity")?;
        text(&segment.evidence, "segment evidence")?;
        if !ids.insert(segment.id.as_str()) {
            return Err(invalid("segment identities must be unique"));
        }
        if segment.interval.start().0 != next
            || segment.interval.end() <= segment.interval.start()
            || segment.interval.end().0 > end
        {
            return Err(invalid("segments must exactly partition coverage in chronological order"));
        }
        if segment.max_air_miles.is_some_and(|radius| radius < Rational::ZERO) {
            return Err(invalid("supplied geodesic radius cannot be negative"));
        }
        next = segment.interval.end().0;
    }
    if next != end {
        return Err(invalid("segments must cover the complete declared interval"));
    }
    let mut starts = BTreeSet::new();
    for claim in &clock.short_haul {
        optional_text(&claim.return_location, "return location")?;
        optional_text(&claim.records_evidence, "short-haul records evidence")?;
        if !starts.insert(claim.duty_start) {
            return Err(invalid("short-haul duty-start declarations must be unique"));
        }
    }
    if let Some(claim) = &clock.construction_restart {
        text(&claim.evidence, "construction qualification evidence")?;
        optional_text(&claim.radius_rule, "construction radius rule")?;
        if claim.valid.start() >= claim.valid.end() {
            return Err(invalid("construction qualification support must be positive"));
        }
        if claim.radius_limit_air_miles.is_some_and(|radius| radius < Rational::ZERO) {
            return Err(invalid("construction radius limit cannot be negative"));
        }
    }
    Ok(())
}

struct Prefix<'a> {
    segments: &'a [Segment],
    duty: Vec<i64>,
    unknown: Vec<i64>,
}

impl<'a> Prefix<'a> {
    fn new(segments: &'a [Segment]) -> Self {
        let mut duty = Vec::with_capacity(segments.len() + 1);
        let mut unknown = Vec::with_capacity(segments.len() + 1);
        duty.push(0);
        unknown.push(0);
        for segment in segments {
            let duration = segment.interval.end().0 - segment.interval.start().0;
            duty.push(duty[duty.len() - 1] + if is_duty(segment.duty) { duration } else { 0 });
            unknown.push(unknown[unknown.len() - 1] + if segment.duty == Duty::Unknown { duration } else { 0 });
        }
        Self { segments, duty, unknown }
    }

    fn through(&self, at: i128, unknown: bool) -> i64 {
        let index = self.segments.partition_point(|segment| segment.interval.end().0 as i128 <= at);
        let values = if unknown { &self.unknown } else { &self.duty };
        let mut total = values[index];
        if let Some(segment) = self.segments.get(index) {
            let start = segment.interval.start().0 as i128;
            if at > start && if unknown { segment.duty == Duty::Unknown } else { is_duty(segment.duty) } {
                total += (at - start) as i64;
            }
        }
        total
    }

    fn between(&self, start: i128, end: i128, unknown: bool) -> i64 {
        self.through(end, unknown) - self.through(start, unknown)
    }
}

#[derive(Clone)]
struct Tour {
    start: i64,
    end: i64,
    known_start: bool,
    unknown: bool,
    radius: Option<Rational>,
    missing_radius: bool,
}

fn tours(clock: &DriverClock) -> Vec<Tour> {
    let mut result = Vec::new();
    let mut current: Option<Tour> = None;
    let mut rest = 0;
    let mut rested = false;
    for segment in &clock.segments {
        let duration = segment.interval.end().0 - segment.interval.start().0;
        if is_rest(segment.duty) {
            rest += duration;
            if rest >= DAILY_REST {
                if let Some(tour) = current.take() {
                    result.push(tour);
                }
                rested = true;
            }
        } else if segment.duty == Duty::Unknown {
            if let Some(tour) = &mut current {
                tour.unknown = true;
            }
            rest = 0;
            rested = false;
        } else {
            rest = 0;
            let tour = current.get_or_insert_with(|| Tour {
                start: segment.interval.start().0,
                end: segment.interval.end().0,
                known_start: rested,
                unknown: false,
                radius: None,
                missing_radius: false,
            });
            rested = false;
            tour.end = segment.interval.end().0;
            match segment.max_air_miles {
                None => tour.missing_radius = true,
                Some(radius) => tour.radius = Some(tour.radius.map_or(radius, |old| old.max(radius))),
            }
        }
    }
    if let Some(tour) = current {
        result.push(tour);
    }
    result
}

fn short_haul_claim(clock: &DriverClock, claim: &ShortHaul, tour: Option<&Tour>, maximum: Rational) -> ExceptionAudit {
    let mut reasons = Vec::new();
    let end = claim.released_at.map_or(claim.duty_start.0, |at| at.0);
    if let Some(tour) = tour {
        if !tour.known_start || tour.unknown {
            reasons.push("complete qualifying daily rest and whole-tour history are not established".into());
        }
        if tour.missing_radius || tour.radius.is_none_or(|radius| radius > maximum) {
            reasons.push("whole-tour radius is missing or exceeds 150 air-miles".into());
        }
        if claim.released_at.is_none_or(|release| release.0 != tour.end) {
            reasons.push("release must equal the final on-duty end of the complete daily tour".into());
        }
        if tour.end as i128 - tour.start as i128 > DUTY_WINDOW as i128 {
            reasons.push("return and release exceed the 14-hour tour window".into());
        }
    } else {
        reasons.push("claimed duty start does not match a complete computed daily tour".into());
    }
    match (claim.returned_at, claim.released_at) {
        (Some(returned), Some(released))
            if returned >= claim.duty_start && returned <= released && released.0 <= clock.coverage.end().0 => {}
        _ => reasons.push("return and release chronology is not established within supplied coverage".into()),
    }
    if claim.return_location.as_deref() != Some(clock.reporting_location.as_str()) {
        reasons.push("return to the exact normal reporting location is not established".into());
    }
    if claim.records_evidence.is_none() || clock.records_evidence.is_none() {
        reasons.push("required time-record support is not supplied".into());
    }
    ExceptionAudit {
        kind: "ShortHaul150".into(),
        at: claim.duty_start,
        until: Time(end.max(claim.duty_start.0)),
        eligible: reasons.is_empty(),
        reasons,
    }
}

fn construction(clock: &DriverClock, through: i64) -> Result<Option<ExceptionAudit>> {
    let Some(claim) = &clock.construction_restart else {
        return Ok(None);
    };
    let mut reasons = Vec::new();
    if claim.primarily_construction != Some(true) {
        reasons.push("primary use in defined construction-material transport is not established".into());
    }
    if claim.active_sites != Some(true) {
        reasons.push("transport to or from active construction sites is not established".into());
    }
    if claim.no_placarded_hazmat != Some(true) {
        reasons.push("absence of placard-requiring hazardous material is not established".into());
    }
    let minimum = Rational::new(50, 1)?;
    let maximum = Rational::new(75, 1)?;
    let limit = claim.radius_limit_air_miles;
    if limit.is_none_or(|value| value < minimum || value > maximum) || claim.radius_rule.is_none() {
        reasons.push("an applicable source-pinned 50..=75 air-mile radius is not established".into());
    }
    if clock.records_evidence.is_none() {
        reasons.push("complete records evidence is not supplied".into());
    }
    let mut scope_missing = false;
    let mut radius_missing = false;
    let mut history_unknown = false;
    if claim.valid.start() > clock.coverage.start() || claim.valid.end().0 < through {
        reasons.push("construction eligibility must cover the assessed chronology including restart rest".into());
    }
    for segment in &clock.segments {
        if segment.interval.start().0 >= through {
            break;
        }
        history_unknown |= segment.duty == Duty::Unknown;
        if is_duty(segment.duty) {
            scope_missing |= segment.interval.start() < claim.valid.start()
                || segment.interval.end().0.min(through) > claim.valid.end().0;
            radius_missing |= segment.max_air_miles.is_none()
                || limit.is_none()
                || segment.max_air_miles.zip(limit).is_some_and(|(radius, bound)| radius > bound);
        }
    }
    if scope_missing {
        reasons.push("construction eligibility does not cover all supplied on-duty support".into());
    }
    if radius_missing {
        reasons.push("construction radius does not cover all supplied on-duty support".into());
    }
    if history_unknown {
        reasons.push("construction support contains unknown duty status".into());
    }
    Ok(Some(ExceptionAudit {
        kind: "ConstructionRestart24".into(),
        at: *clock.coverage.start(),
        until: Time(through),
        eligible: reasons.is_empty(),
        reasons,
    }))
}

fn waiting_exceptions(clock: &DriverClock, output: &mut Vec<ExceptionAudit>) {
    let mut index = 0;
    while index < clock.segments.len() {
        let segment = &clock.segments[index];
        let Duty::Waiting { location, other_work } = segment.duty else {
            index += 1;
            continue;
        };
        let start = segment.interval.start().0;
        let qualified_status = location != WaitLocation::Other && !other_work;
        let mut end = segment.interval.end().0;
        index += 1;
        while index < clock.segments.len() {
            let next = &clock.segments[index];
            let Duty::Waiting { location: next_location, other_work: next_work } = next.duty else {
                break;
            };
            if (next_location != WaitLocation::Other && !next_work) != qualified_status {
                break;
            }
            end = next.interval.end().0;
            index += 1;
        }
        let mut reasons = Vec::new();
        if clock.ready_mixed != Some(true) {
            reasons.push("ready-mixed delivery-vehicle qualification is not established".into());
        }
        if !qualified_status {
            reasons.push("special waiting provision requires jobsite/terminal waiting with no other work".into());
        }
        if end - start < BREAK_LENGTH {
            reasons.push("waiting interval is shorter than 30 consecutive minutes".into());
        }
        output.push(ExceptionAudit {
            kind: "ReadyMixWaiting30".into(),
            at: Time(start),
            until: Time(end),
            eligible: reasons.is_empty(),
            reasons,
        });
    }
}

#[derive(Clone, Default)]
struct Running {
    daily_known: bool,
    shift_start: Option<i64>,
    driving: i64,
    since_break: i64,
    non_driving: i64,
    rest: i64,
    rest_start: Option<i64>,
    restart: Option<i64>,
}

fn cycle_shape(cycle: Cycle) -> (i128, i64) {
    match cycle {
        Cycle::SixtyInSeven => (7, 60 * HOUR),
        Cycle::SeventyInEight => (8, 70 * HOUR),
    }
}

fn day_start(clock: &DriverClock, at: i64) -> Option<i128> {
    let origin = clock.carrier_day_origin?.0 as i128;
    Some(origin + (at as i128 - origin).div_euclid(DAY as i128) * DAY as i128)
}

fn cycle_value(
    clock: &DriverClock,
    prefix: &Prefix<'_>,
    state: &Running,
    bucket_at: i64,
    through: i64,
) -> Option<(i64, i64)> {
    let (days, limit) = cycle_shape(clock.cycle?);
    let bucket = day_start(clock, bucket_at)?;
    let mut cutoff = bucket - (days - 1) * DAY as i128;
    if let Some(restart) = state.restart {
        cutoff = cutoff.max(restart as i128);
    }
    if clock.records_evidence.is_none()
        || cutoff < clock.coverage.start().0 as i128
        || prefix.between(cutoff, through as i128, true) != 0
    {
        return None;
    }
    Some((prefix.between(cutoff, through as i128, false), limit))
}

fn snapshot(clock: &DriverClock, prefix: &Prefix<'_>, state: &Running, at: i64) -> ClockState {
    let cycle = cycle_value(clock, prefix, state, at, at);
    ClockState {
        at: Time(at),
        shift_start: state.shift_start.map(Time),
        driving: Span(state.driving),
        driving_since_break: Span(state.since_break),
        driving_left: state.daily_known.then_some(Span((DAILY_DRIVING - state.driving).max(0))),
        window_left: state
            .daily_known
            .then(|| Span(state.shift_start.map_or(DUTY_WINDOW, |start| (DUTY_WINDOW - (at - start)).max(0)))),
        cycle_on_duty: cycle.map(|(used, _)| Span(used)),
        cycle_left: cycle.map(|(used, limit)| Span((limit - used).max(0))),
    }
}

fn finding(
    clock: &DriverClock,
    kind: FindingKind,
    start: i64,
    end: i64,
    observed: Option<i64>,
    limit: Option<i64>,
    detail: &str,
) -> Finding {
    Finding {
        kind,
        at: Time(start),
        until: Time(end),
        historical: start < clock.as_of.0 && end <= clock.as_of.0,
        observed: observed.map(Span),
        limit: limit.map(Span),
        detail: detail.into(),
    }
}

fn exceeded(
    clock: &DriverClock,
    output: &mut Vec<Finding>,
    kind: FindingKind,
    interval: (i64, i64),
    consumed: i64,
    limit: i64,
    detail: &str,
) {
    if consumed > limit {
        let (start, end) = interval;
        let violation_start = end - (consumed - limit).min(end - start);
        output.push(finding(clock, kind, violation_start, end, Some(consumed), Some(limit), detail));
    }
}

fn drive(
    clock: &DriverClock,
    prefix: &Prefix<'_>,
    state: &mut Running,
    start: i64,
    end: i64,
    short_haul: bool,
    findings: &mut Vec<Finding>,
) {
    let duration = end - start;
    state.non_driving = 0;
    state.rest = 0;
    state.rest_start = None;
    state.shift_start.get_or_insert(start);
    state.driving += duration;
    state.since_break += duration;
    if !state.daily_known {
        findings.push(finding(
            clock,
            FindingKind::DailyRestUnknown,
            start,
            end,
            None,
            Some(DAILY_REST),
            "driving lacks a fully covered ten-hour uninterrupted qualifying daily rest",
        ));
    } else {
        exceeded(
            clock,
            findings,
            FindingKind::DrivingLimit,
            (start, end),
            state.driving,
            DAILY_DRIVING,
            "driving exceeds eleven accumulated hours since the daily rest",
        );
        exceeded(
            clock,
            findings,
            FindingKind::WindowLimit,
            (start, end),
            end - state.shift_start.expect("driving establishes a shift"),
            DUTY_WINDOW,
            "driving extends beyond fourteen elapsed hours from the first duty",
        );
    }
    if !short_haul {
        exceeded(
            clock,
            findings,
            FindingKind::BreakRequired,
            (start, end),
            state.since_break,
            BREAK_DRIVING,
            "driving exceeds eight accumulated hours without thirty consecutive non-driving minutes",
        );
    }
    match cycle_value(clock, prefix, state, start, end) {
        Some((used, limit)) => exceeded(
            clock,
            findings,
            FindingKind::CycleLimit,
            (start, end),
            used,
            limit,
            "driving exhausts the applicable carrier-designated 60/7 or 70/8 on-duty cycle",
        ),
        None => findings.push(finding(
            clock,
            FindingKind::HistoryUnknown,
            start,
            end,
            None,
            None,
            "cycle history requires complete carrier-day coverage or an already completed qualified restart",
        )),
    }
}

fn non_driving(state: &mut Running, status: Duty, start: i64, end: i64, construction: bool) {
    let duration = end - start;
    state.non_driving += duration;
    if state.non_driving >= BREAK_LENGTH {
        state.since_break = 0;
    }
    if is_rest(status) {
        let rest_start = *state.rest_start.get_or_insert(start);
        state.rest += duration;
        if state.rest >= DAILY_REST {
            state.daily_known = true;
            state.shift_start = None;
            state.driving = 0;
            state.since_break = 0;
        }
        if state.rest >= ORDINARY_RESTART || (construction && state.rest >= CONSTRUCTION_RESTART) {
            state.restart = Some(rest_start);
        }
    } else {
        state.rest = 0;
        state.rest_start = None;
        state.shift_start.get_or_insert(start);
    }
}

/// Evaluate one complete supplied driver history and planned suffix under the pinned profile.
///
/// Structural errors return an error with refusal 606. Missing history/rules and exceeded driving
/// limits return a complete audit with refusal 105. Historical violations remain visible; admission
/// considers only planned support. Unknown history is never treated as off-duty. Thresholds are
/// exact microseconds, cycle windows use carrier-designated 24-hour days, and only already completed
/// rest contributes to a decision snapshot. Split-sleeper and adverse-condition extensions are not
/// implemented. A passing supplied-data audit does not authenticate facts or authorize dispatch.
pub fn audit(clock: &DriverClock) -> Result<Audit> {
    validate(clock)?;
    let prefix = Prefix::new(&clock.segments);
    let computed_tours = tours(clock);
    let mut exceptions = Vec::new();
    let mut eligible_tours = BTreeSet::new();
    let maximum_radius = Rational::new(150, 1)?;
    for claim in &clock.short_haul {
        let index = computed_tours.partition_point(|tour| tour.start < claim.duty_start.0);
        let tour = computed_tours.get(index).filter(|tour| tour.start == claim.duty_start.0);
        let assessment = short_haul_claim(clock, claim, tour, maximum_radius);
        if assessment.eligible {
            eligible_tours.insert(claim.duty_start.0);
        }
        exceptions.push(assessment);
    }
    let observed_construction = construction(clock, clock.as_of.0)?.is_some_and(|assessment| assessment.eligible);
    let construction_assessment = construction(clock, clock.coverage.end().0)?;
    let construction_eligible = construction_assessment.as_ref().is_some_and(|assessment| assessment.eligible);
    if let Some(assessment) = construction_assessment {
        exceptions.push(assessment);
    }
    waiting_exceptions(clock, &mut exceptions);
    exceptions.sort_by(|a, b| (a.at, a.until, &a.kind).cmp(&(b.at, b.until, &b.kind)));

    let mut findings = Vec::new();
    let from = clock.as_of.0;
    let through = clock.coverage.end().0;
    match &clock.rule {
        None => findings.push(finding(
            clock,
            FindingKind::RuleUnknown,
            from,
            through,
            None,
            None,
            "an explicit federal property-carrier source/edition pin is required",
        )),
        Some(rule) => {
            if rule.edition != SUPPORTED_EDITION {
                findings.push(finding(
                    clock,
                    FindingKind::RuleUnknown,
                    from,
                    through,
                    None,
                    None,
                    "only the explicitly supplied 2025 federal property-carrier edition is supported",
                ));
            }
            if rule.valid.start().0 > from
                || rule.valid.end().0 < through
                || (from == through && !rule.valid.contains(&clock.as_of))
            {
                findings.push(finding(
                    clock,
                    FindingKind::RuleOutsideSupport,
                    from,
                    through,
                    None,
                    None,
                    "supplied rule effective support does not cover the planned assessment",
                ));
            }
        }
    }
    if clock.cycle.is_none() || clock.carrier_day_origin.is_none() {
        findings.push(finding(
            clock,
            FindingKind::CycleUnknown,
            from,
            through,
            None,
            None,
            "the carrier's cumulative-duty cycle and designated 24-hour day boundary must be supplied",
        ));
    }
    if clock.records_evidence.is_none() {
        findings.push(finding(
            clock,
            FindingKind::HistoryUnknown,
            from,
            through,
            None,
            None,
            "complete record-source evidence must be supplied",
        ));
    }

    let mut running = Running::default();
    let mut observed_restart = None;
    let mut at_decision = (clock.as_of == *clock.coverage.start()).then(|| snapshot(clock, &prefix, &running, from));
    let mut tour_index = 0;
    for segment in &clock.segments {
        let mut start = segment.interval.start().0;
        while start < segment.interval.end().0 {
            let mut end = segment.interval.end().0;
            if start < from && from < end {
                end = from;
            }
            if segment.duty == Duty::Driving
                && let Some(day) = day_start(clock, start)
            {
                let next_day = day + DAY as i128;
                if next_day < end as i128 {
                    end = next_day as i64;
                }
            }
            while tour_index + 1 < computed_tours.len() && computed_tours[tour_index + 1].start <= start {
                tour_index += 1;
            }
            match segment.duty {
                Duty::Unknown => {
                    running.daily_known = false;
                    running.shift_start = None;
                    running.driving = 0;
                    running.since_break = 0;
                    running.non_driving = 0;
                    running.rest = 0;
                    running.rest_start = None;
                    findings.push(finding(
                        clock,
                        FindingKind::HistoryUnknown,
                        start,
                        end,
                        None,
                        None,
                        "explicit unknown duty status cannot establish driving, rest, break or cycle support",
                    ));
                }
                Duty::Driving => {
                    let waived = computed_tours.get(tour_index).is_some_and(|tour| {
                        start >= tour.start && end <= tour.end && eligible_tours.contains(&tour.start)
                    });
                    drive(clock, &prefix, &mut running, start, end, waived, &mut findings);
                }
                status => non_driving(&mut running, status, start, end, construction_eligible),
            }
            if end <= from
                && (running.rest >= ORDINARY_RESTART || (observed_construction && running.rest >= CONSTRUCTION_RESTART))
            {
                observed_restart = running.rest_start;
            }
            if end == from {
                let mut observed = running.clone();
                observed.restart = observed_restart;
                at_decision = Some(snapshot(clock, &prefix, &observed, from));
            }
            start = end;
        }
    }
    let at_end = snapshot(clock, &prefix, &running, through);
    findings.sort_by_key(|item| (item.at, item.until, item.kind as u8));
    let admissible = findings.iter().all(|item| item.historical);
    Ok(Audit {
        driver: clock.driver.clone(),
        as_of: clock.as_of,
        evaluated_through: *clock.coverage.end(),
        admissible,
        refusal: (!admissible).then_some(RefusalCode::HosLimit),
        findings,
        exceptions,
        at_decision: at_decision.expect("validated coverage contains and splits at the decision"),
        at_end,
    })
}
