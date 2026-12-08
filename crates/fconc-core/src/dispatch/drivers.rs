//! Bind explicit driver availability and complete duty clocks to joint route selections.
//!
//! Prepare against the original expansion before ticket, load or return qualification. Later filters
//! may remove alternatives, but cannot rewrite their identities or timing. Every scheduling path uses
//! the same complete-selection constraint, including the exchange search and finite oracle.
//!
//! Availability is staffed, on-duty time. Selected trips replace only those explicit baseline portions;
//! no gap becomes off-duty, no fixed work is erased, and no truck identity stands in for a driver.

use super::load_limits::{CandidateKey, candidate_key};
use super::routes::Expanded;
use super::{Instance, Report, ScheduleConstraint, Selection, Trip, invalid, plan_with_constraint};
use crate::hos::{self, DriverClock, Duty, Segment};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime as Time, Interval};
use crate::units::{Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

pub mod rolling;

/// Maximum roster size in one finite joint decision.
pub const MAX_DRIVERS: usize = 128;
/// Aggregate baseline status, availability and exception records across the complete roster.
pub const MAX_RECORDS: usize = 8192;
/// Maximum explicitly supplied original-candidate assignments.
pub const MAX_ASSIGNMENTS: usize = 2048;

/// A driver's immutable supplied chronology and explicitly replaceable staffed availability.
#[derive(Clone, Debug)]
pub struct DriverPlan {
    /// Complete history and planned suffix, including all fixed future work and rest.
    pub clock: DriverClock,
    /// Future intervals covered entirely by baseline `OnDuty`; adjacent spans may form one opening.
    pub available: Vec<Interval<Time>>,
}

/// One supplied driver binding for one natural route/truck/start/hold timing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    /// Original generated candidate identity, independent of filtered alternative indices.
    pub key: CandidateKey,
    /// Exact registered driver identity, independent of the truck.
    pub driver: String,
    /// Maximum supplied radius throughout all trip phases from this driver's reporting location.
    pub max_air_miles: Option<Rational>,
    /// Supplied assignment and radius evidence; not an authentication claim.
    pub evidence: String,
}

/// Original candidate binding result, independent of later ticket, load and return filtering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateBinding {
    /// Original natural timing identity.
    pub key: CandidateKey,
    /// Original generated trip id.
    pub alternative: String,
    /// Supplied driver, absent when this candidate has no assignment.
    pub driver: Option<String>,
    /// Driver binding and full availability exist; HOS still requires a complete selected schedule.
    pub assignable: bool,
    /// Missing assignment or availability withholds the candidate with `HosLimit`.
    pub refusal: Option<RefusalCode>,
    /// Explicit binding or availability reasons; this is not a standalone HOS admission.
    pub reasons: Vec<String>,
}

/// A selected stable assignment identity linked to the driver's complete schedule audit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedAssignment {
    /// Natural route timing key retained through every qualifier.
    pub key: CandidateKey,
    /// Original generated trip id.
    pub alternative: String,
    /// Driver whose reconstructed chronology was audited.
    pub driver: String,
    /// Original supplied binding evidence.
    pub evidence: String,
}

/// The exact chronology and the audit computed from that chronology, kept together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverAudit {
    /// Baseline or reconstructed complete duty timeline actually evaluated.
    pub clock: DriverClock,
    /// Evaluation of exactly `clock`.
    pub audit: hos::Audit,
}

/// Driver-only assessment of an entire selection; physical capacity remains independently checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionAudit {
    /// Every selected assignment fits availability without overlap and passes its complete HOS audit.
    pub admissible: bool,
    /// `HosLimit` whenever joint driver admission is not established.
    pub refusal: Option<RefusalCode>,
    /// Exact driver-id order, including unused baseline audits with their original unknown findings.
    pub drivers: Vec<DriverAudit>,
    /// Selected bindings in supplied pour/load order; missing bindings instead produce conflicts.
    pub assignments: Vec<SelectedAssignment>,
    /// Missing bindings, insufficient availability, fixed violations or overlapping driver work.
    pub conflicts: Vec<String>,
}

type Identity = (String, String, String);

#[derive(Clone)]
struct Candidate {
    ordinal: usize,
    key: CandidateKey,
    trip: Trip,
    arrived: Time,
    washed: Time,
    back: Time,
    assignment: Option<Assignment>,
    driver: Option<usize>,
    assignable: bool,
}

/// Immutable original evidence shared by insertion, repair and exact enumeration.
pub struct Prepared {
    original: Instance,
    plans: Vec<DriverPlan>,
    baseline: Vec<DriverAudit>,
    bindings: Vec<CandidateBinding>,
    candidates: Vec<Candidate>,
    identities: BTreeMap<Identity, usize>,
    fixed_invalid: bool,
    cost: usize,
}

fn interval(start: Time, end: Time) -> Interval<Time> {
    Interval::new(start, end).expect("ordered positive supplied or split interval")
}

fn identity(pour: &str, load: &str, trip: &str) -> Identity {
    (pour.to_owned(), load.to_owned(), trip.to_owned())
}

fn future_driving(clock: &DriverClock) -> bool {
    clock.segments.iter().any(|s| s.duty == Duty::Driving && *s.interval.end() > clock.as_of)
}

fn available_covers(available: &[Interval<Time>], start: Time, end: Time) -> bool {
    let after = available.partition_point(|span| *span.start() <= start);
    after > 0 && end <= *available[after - 1].end()
}

fn normalize_available(plan: &mut DriverPlan) -> Result<()> {
    plan.available.sort_by_key(|span| *span.start());
    let mut normalized: Vec<Interval<Time>> = Vec::new();
    for span in &plan.available {
        if *span.start() < plan.clock.as_of || *span.end() > *plan.clock.coverage.end() {
            return Err(invalid("driver availability must lie in the complete future duty coverage"));
        }
        let mut cursor = *span.start();
        for segment in &plan.clock.segments {
            if *segment.interval.end() <= cursor {
                continue;
            }
            if *segment.interval.start() > cursor || segment.duty != Duty::OnDuty {
                return Err(invalid("driver availability can replace only explicitly covered baseline OnDuty"));
            }
            cursor = (*segment.interval.end()).min(*span.end());
            if cursor == *span.end() {
                break;
            }
        }
        if cursor != *span.end() {
            return Err(invalid("driver availability lacks complete baseline OnDuty coverage"));
        }
        if let Some(previous) = normalized.last_mut() {
            if span.start() < previous.end() {
                return Err(invalid("driver availability intervals must not overlap or repeat"));
            }
            if span.start() == previous.end() {
                *previous = interval(*previous.start(), *span.end());
                continue;
            }
        }
        normalized.push(*span);
    }
    plan.available = normalized;
    Ok(())
}

fn original_candidates(
    expanded: &Expanded,
    history: Option<&BTreeMap<Identity, Candidate>>,
) -> Result<(Vec<Candidate>, BTreeMap<Identity, usize>)> {
    if expanded.instance.pours.len() != expanded.traces.len() {
        return Err(invalid("driver binding requires original route evidence for every pour"));
    }
    let mut candidates = Vec::new();
    let mut identities = BTreeMap::new();
    let mut keys = BTreeSet::new();
    for (pour, traces) in expanded.instance.pours.iter().zip(&expanded.traces) {
        if pour.loads.len() != traces.len() {
            return Err(invalid("driver binding requires original route evidence for every load"));
        }
        for (load, traces) in pour.loads.iter().zip(traces) {
            if load.alternatives.len() != traces.len() {
                return Err(invalid("driver binding requires an aligned trace for every original candidate"));
            }
            for (trip, trace) in load.alternatives.iter().zip(traces) {
                if trace.route.trim().is_empty()
                    || trace.added_hold.0 < 0
                    || trace.arrived < trip.depart
                    || trace.arrived > trip.discharge
                    || trace.washed < trip.finish
                    || trace.back < trace.washed
                    || trace.back > trip.returned
                {
                    return Err(invalid("driver assignment requires a consistent new-batch route timing trace"));
                }
                let key = candidate_key(&pour.id, &load.id, trip, trace);
                if trip.batch < expanded.instance.as_of
                    && !history.is_some_and(|history| {
                        history.get(&identity(&pour.id, &load.id, &trip.id)).is_some_and(|old| old.key == key)
                    })
                {
                    return Err(invalid("past driver candidates require a verified retained route identity"));
                }
                if !keys.insert(key.clone()) {
                    return Err(invalid("driver binding received duplicate natural candidate identities"));
                }
                let index = candidates.len();
                identities.insert(identity(&pour.id, &load.id, &trip.id), index);
                candidates.push(Candidate {
                    ordinal: index,
                    key,
                    trip: trip.clone(),
                    arrived: trace.arrived,
                    washed: trace.washed,
                    back: trace.back,
                    assignment: None,
                    driver: None,
                    assignable: false,
                });
            }
        }
    }
    if candidates.len() > expanded.counts.generated {
        return Err(invalid("driver candidate count exceeds the original generated count"));
    }
    Ok((candidates, identities))
}

/// Validate all original binding evidence before any other qualifier removes alternatives.
///
/// Missing assignments or availability are retained as candidate refusals. Duplicate/unmatched
/// declarations, malformed clocks and changed decision times refuse atomically. Baseline findings
/// remain inspectable; fixed future driving that already fails HOS makes planning refuse `HosLimit`.
/// The planner's separate million-unit joint-work budget may refuse a roster whose worst-case audit
/// alone exceeds that bound, or report a search limit when too few further joint probes remain.
pub fn prepare(expanded: &Expanded, drivers: Vec<DriverPlan>, assignments: Vec<Assignment>) -> Result<Prepared> {
    prepare_inner(expanded, drivers, assignments, None)
}

fn prepare_inner(
    expanded: &Expanded,
    mut drivers: Vec<DriverPlan>,
    assignments: Vec<Assignment>,
    history: Option<&BTreeMap<Identity, Candidate>>,
) -> Result<Prepared> {
    expanded.instance.validate()?;
    if drivers.len() > MAX_DRIVERS || assignments.len() > MAX_ASSIGNMENTS {
        return Err(invalid("driver decision exceeds 128 drivers or 2048 assignments"));
    }
    let records = drivers.iter().try_fold(0usize, |total, p| {
        total.checked_add(p.clock.segments.len() + p.clock.short_haul.len() + p.available.len())
    });
    if records.is_none_or(|count| count > MAX_RECORDS) {
        return Err(invalid("driver decision exceeds 8192 aggregate status, availability and exception records"));
    }
    drivers.sort_by(|a, b| a.clock.driver.cmp(&b.clock.driver));
    let mut driver_ids = BTreeMap::new();
    let mut baseline = Vec::new();
    for (index, plan) in drivers.iter_mut().enumerate() {
        if plan.clock.as_of != expanded.instance.as_of
            || plan.clock.driver.trim().is_empty()
            || driver_ids.insert(plan.clock.driver.clone(), index).is_some()
        {
            return Err(invalid("driver clocks require unique exact identities and the dispatch decision time"));
        }
        let audit = hos::audit(&plan.clock)?;
        normalize_available(plan)?;
        baseline.push(DriverAudit { clock: plan.clock.clone(), audit });
    }
    let (mut candidates, identities) = original_candidates(expanded, history)?;
    let keys: BTreeMap<_, _> = candidates.iter().enumerate().map(|(i, c)| (c.key.clone(), i)).collect();
    let mut driver_loads = vec![BTreeSet::new(); drivers.len()];
    for assignment in assignments {
        let index = *keys.get(&assignment.key).ok_or_else(|| invalid("unmatched original driver assignment"))?;
        let candidate = &mut candidates[index];
        if candidate.assignment.is_some() || assignment.evidence.trim().is_empty() || assignment.evidence.len() > 1024 {
            return Err(invalid("driver assignments must be unique and carry 1..=1024 nonblank evidence bytes"));
        }
        let driver = *driver_ids
            .get(&assignment.driver)
            .ok_or_else(|| invalid("driver assignment names an unregistered exact driver identity"))?;
        if assignment.max_air_miles.is_some_and(|radius| radius.numerator() < 0) {
            return Err(invalid("driver assignment radius must be nonnegative"));
        }
        candidate.assignable =
            available_covers(&drivers[driver].available, candidate.trip.batch, candidate.trip.returned);
        driver_loads[driver].insert((candidate.key.pour.clone(), candidate.key.load.clone()));
        candidate.assignment = Some(assignment);
        candidate.driver = Some(driver);
    }
    for (plan, loads) in drivers.iter().zip(&driver_loads) {
        if plan.clock.segments.len() + loads.len() * 6 > hos::MAX_SEGMENTS {
            return Err(invalid("driver baseline plus bounded possible trip splits exceeds the HOS interval limit"));
        }
    }
    let bindings = candidates
        .iter()
        .map(|candidate| {
            let reasons = if candidate.assignment.is_none() {
                vec!["candidate has no supplied driver assignment".to_owned()]
            } else if !candidate.assignable {
                vec!["complete batch-through-return interval is not explicitly available OnDuty".to_owned()]
            } else {
                Vec::new()
            };
            CandidateBinding {
                key: candidate.key.clone(),
                alternative: candidate.trip.id.clone(),
                driver: candidate.assignment.as_ref().map(|a| a.driver.clone()),
                assignable: candidate.assignable,
                refusal: (!candidate.assignable).then_some(RefusalCode::HosLimit),
                reasons,
            }
        })
        .collect();
    let fixed_invalid = baseline.iter().any(|driver| future_driving(&driver.clock) && !driver.audit.admissible);
    // Charge the full immutable roster and candidate mapping, even when a probe assigns nobody.
    // Six potential split boundaries per selected load bound the reconstructed timeline size.
    let cost = 1
        + candidates.len() * 8
        + drivers
            .iter()
            .zip(&driver_loads)
            .map(|(plan, loads)| {
                let segments = plan.clock.segments.len() + loads.len() * 6;
                hos::work_units_for(segments, plan.clock.short_haul.len())
            })
            .sum::<usize>();
    Ok(Prepared {
        original: expanded.instance.clone(),
        plans: drivers,
        baseline,
        bindings,
        candidates,
        identities,
        fixed_invalid,
        cost,
    })
}

impl Prepared {
    /// Complete unchanged baseline clocks and their audits, including unknown unused drivers.
    #[must_use]
    pub fn baseline(&self) -> &[DriverAudit] {
        &self.baseline
    }

    /// Original candidate results before downstream filtering; assignment alone is not HOS admission.
    #[must_use]
    pub fn candidates(&self) -> &[CandidateBinding] {
        &self.bindings
    }

    fn candidate(&self, pour: &str, load: &str, trip: &Trip) -> Result<usize> {
        let index = *self
            .identities
            .get(&identity(pour, load, &trip.id))
            .ok_or_else(|| invalid("current candidate was not in the prepared original route expansion"))?;
        if self.candidates[index].trip != *trip {
            return Err(invalid("current candidate changed immutable prepared route or phase timing"));
        }
        Ok(index)
    }

    fn check_input(&self, input: &Instance) -> Result<()> {
        if input.as_of != self.original.as_of
            || input.resources != self.original.resources
            || input.commitments.len() != self.original.commitments.len()
            || input.pours.len() != self.original.pours.len()
        {
            return Err(invalid("prepared driver evidence requires unchanged dispatch decision and resources"));
        }
        for (now, old) in input.commitments.iter().zip(&self.original.commitments) {
            if now.resource != old.resource || now.window != old.window || now.slots != old.slots {
                return Err(invalid("prepared driver evidence cannot change fixed resource commitments"));
            }
        }
        for (now, old) in input.pours.iter().zip(&self.original.pours) {
            if now.id != old.id
                || now.pump != old.pump
                || now.window != old.window
                || now.max_gap_us != old.max_gap_us
                || now.loads.len() != old.loads.len()
            {
                return Err(invalid("prepared driver evidence requires unchanged pour identities and constraints"));
            }
            for (load, old_load) in now.loads.iter().zip(&old.loads) {
                if load.id != old_load.id || load.volume_yd3 != old_load.volume_yd3 {
                    return Err(invalid("prepared driver evidence requires unchanged load identities and volumes"));
                }
                let mut seen = BTreeSet::new();
                for trip in &load.alternatives {
                    let candidate = self.candidate(&now.id, &load.id, trip)?;
                    if !seen.insert(candidate) {
                        return Err(invalid("filtered route candidates must not repeat an original timing"));
                    }
                }
            }
        }
        Ok(())
    }

    /// Audit all selected duties together in chronological order for each exact driver.
    ///
    /// This checks driver evidence only, not physical truck/plant/pump capacity. Current alternatives
    /// are all validated, including unselected ones. A conflict leaves that driver's baseline audit
    /// intact instead of fabricating a merged chronology for overlapping or unavailable assignments.
    pub fn audit_selection(&self, input: &Instance, selection: &Selection) -> Result<SelectionAudit> {
        self.check_input(input)?;
        if selection.len() != input.pours.len() {
            return Err(invalid("driver selection must contain one complete choice or wait per pour"));
        }
        let mut selected = vec![Vec::new(); self.plans.len()];
        let mut blocked = vec![false; self.plans.len()];
        let mut assignments = Vec::new();
        let mut conflicts = Vec::new();
        for (pour, picks) in input.pours.iter().zip(selection) {
            let Some(picks) = picks else { continue };
            if picks.len() != pour.loads.len() {
                return Err(invalid("driver audit cannot accept a partial pour selection"));
            }
            for (load, &pick) in pour.loads.iter().zip(picks) {
                let trip = load.alternatives.get(pick).ok_or_else(|| invalid("driver selection index is absent"))?;
                let index = self.candidate(&pour.id, &load.id, trip)?;
                let candidate = &self.candidates[index];
                let Some(assignment) = &candidate.assignment else {
                    conflicts.push(format!("{}/{}/{} has no supplied driver assignment", pour.id, load.id, trip.id));
                    continue;
                };
                let driver = candidate.driver.expect("prepared assigned driver");
                assignments.push(SelectedAssignment {
                    key: candidate.key.clone(),
                    alternative: trip.id.clone(),
                    driver: assignment.driver.clone(),
                    evidence: assignment.evidence.clone(),
                });
                selected[driver].push(index);
                if !candidate.assignable {
                    blocked[driver] = true;
                    conflicts.push(format!(
                        "driver {:?} lacks complete available OnDuty for {}/{}/{}",
                        assignment.driver, pour.id, load.id, trip.id
                    ));
                }
            }
        }
        let mut drivers = Vec::with_capacity(self.plans.len());
        for (driver, plan) in self.plans.iter().enumerate() {
            let work = &mut selected[driver];
            work.sort_by_key(|&i| (self.candidates[i].trip.batch, i));
            for pair in work.windows(2) {
                if self.candidates[pair[0]].trip.returned > self.candidates[pair[1]].trip.batch {
                    blocked[driver] = true;
                    conflicts.push(format!("driver {:?} is assigned overlapping whole-trip duties", plan.clock.driver));
                }
            }
            let baseline = &self.baseline[driver];
            if future_driving(&baseline.clock) && !baseline.audit.admissible {
                conflicts.push(format!(
                    "driver {:?} has unestablished or violating fixed future driving",
                    plan.clock.driver
                ));
            }
            if blocked[driver] || work.is_empty() {
                drivers.push(baseline.clone());
            } else {
                let clock = overlay(&plan.clock, work.iter().map(|&i| &self.candidates[i]));
                let audit = hos::audit(&clock)?;
                if !audit.admissible {
                    conflicts.push(format!(
                        "driver {:?} does not pass the complete selected HOS timeline",
                        plan.clock.driver
                    ));
                }
                drivers.push(DriverAudit { clock, audit });
            }
        }
        let admissible = conflicts.is_empty();
        Ok(SelectionAudit {
            admissible,
            refusal: (!admissible).then_some(RefusalCode::HosLimit),
            drivers,
            assignments,
            conflicts,
        })
    }

    /// Run insertion, bounded exchanges and the exact finite benchmark with this joint driver guard.
    pub fn plan(&self, input: &Instance) -> Result<Report> {
        plan_with_constraint(input, self)
    }
}

impl ScheduleConstraint for Prepared {
    fn allows(&self, input: &Instance, selection: &Selection) -> Result<bool> {
        let audit = self.audit_selection(input, selection)?;
        if self.fixed_invalid {
            return Err(UnitError::new(
                RefusalCode::HosLimit,
                "fixed future driver work lacks admissible HOS support even when every requested pour waits",
            ));
        }
        Ok(audit.admissible)
    }

    fn work_per_check(&self, _input: &Instance) -> usize {
        self.cost
    }
}

fn phase(candidate: &Candidate, name: &str, start: Time, end: Time, duty: Duty) -> Option<Segment> {
    if start == end {
        return None;
    }
    let assignment = candidate.assignment.as_ref().expect("selected assigned candidate");
    Some(Segment {
        id: format!("dispatch-trip:{}:{name}", candidate.ordinal),
        interval: interval(start, end),
        duty,
        max_air_miles: assignment.max_air_miles,
        evidence: assignment.evidence.clone(),
    })
}

fn overlay<'a>(baseline: &DriverClock, selected: impl Iterator<Item = &'a Candidate>) -> DriverClock {
    let mut replacements = Vec::new();
    for candidate in selected {
        let trip = &candidate.trip;
        replacements.extend(
            [
                phase(candidate, "batch", trip.batch, trip.depart, Duty::OnDuty),
                phase(candidate, "outbound", trip.depart, candidate.arrived, Duty::Driving),
                phase(candidate, "site", candidate.arrived, candidate.washed, Duty::OnDuty),
                phase(candidate, "inbound", candidate.washed, candidate.back, Duty::Driving),
                phase(candidate, "turnaround", candidate.back, trip.returned, Duty::OnDuty),
            ]
            .into_iter()
            .flatten(),
        );
    }
    let mut result = baseline.clone();
    result.segments.clear();
    let mut original = 0;
    let mut replacement = 0;
    let mut cursor = *baseline.coverage.start();
    while cursor < *baseline.coverage.end() {
        while *baseline.segments[original].interval.end() <= cursor {
            original += 1;
        }
        if replacement < replacements.len() && *replacements[replacement].interval.start() == cursor {
            let part = replacements[replacement].clone();
            cursor = *part.interval.end();
            result.segments.push(part);
            replacement += 1;
        } else {
            let source = &baseline.segments[original];
            let end = if replacement < replacements.len() {
                (*source.interval.end()).min(*replacements[replacement].interval.start())
            } else {
                *source.interval.end()
            };
            let mut part = source.clone();
            part.id = format!("dispatch-baseline:{original}:{}:{}", cursor.0, end.0);
            part.interval = interval(cursor, end);
            result.segments.push(part);
            cursor = end;
        }
    }
    result
}
