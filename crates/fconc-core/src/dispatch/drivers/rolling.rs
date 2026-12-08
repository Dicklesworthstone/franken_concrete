//! Staffed rolling timetables with private, continuous supplied-Sim driver history.
//!
//! A prior admitted timetable supplies the elapsed chronology. New snapshots may change its future
//! suffix, but never its elapsed work/rest, driver basis or immutable started-trip assignments.
//! Historical clocks and bindings come from verified selections and private replan checkpoints.

use super::{
    Assignment, Candidate, CandidateBinding, DriverAudit, DriverClock, DriverPlan, Duty, Identity, Instance,
    MAX_ASSIGNMENTS, MAX_RECORDS, Prepared as Snapshot, SelectedAssignment, Selection, SelectionAudit, Time,
    available_covers, future_driving, hos, identity, invalid, overlay,
};
use crate::dispatch::replan::{self, FrozenReason, FrozenTrip, ReplanConstraint};
use crate::dispatch::routes::Expanded;
use crate::refusal::RefusalCode;
use crate::units::{Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
struct Saved {
    candidate: Candidate,
    pump: String,
    volume: u64,
    fixed: bool,
    progresses: bool,
}

/// Opaque, verified effective clocks and original assignments from one supplied Sim decision.
///
/// There is no public constructor from clocks or rendered reports. This does not authenticate field
/// execution: admitted Sim timetables advance, while held future starts remain unconfirmed.
pub struct History {
    as_of: Time,
    clocks: Vec<DriverClock>,
    saved: BTreeMap<Identity, Saved>,
}

impl History {
    /// Verify both physical capacity and joint staffing before admitting an initial history.
    pub fn start(initial: &Snapshot, qualified: &Instance, selection: &Selection) -> Result<Self> {
        replan::route_history(qualified, selection)?;
        let audit = initial.audit_selection(qualified, selection)?;
        if !audit.admissible {
            return Err(UnitError::new(
                RefusalCode::HosLimit,
                "initial rolling timetable lacks a complete admissible driver schedule",
            ));
        }
        let mut saved = BTreeMap::new();
        for (pour, picks) in qualified.pours.iter().zip(selection) {
            let Some(picks) = picks else { continue };
            for (load, &pick) in pour.loads.iter().zip(picks) {
                let trip = &load.alternatives[pick];
                let key = identity(&pour.id, &load.id, &trip.id);
                let candidate = initial.candidates[initial.identities[&key]].clone();
                saved.insert(
                    key,
                    Saved {
                        candidate,
                        pump: pour.pump.clone(),
                        volume: load.volume_yd3,
                        fixed: false,
                        progresses: true,
                    },
                );
            }
        }
        Ok(Self { as_of: qualified.as_of, clocks: audit.drivers.into_iter().map(|d| d.clock).collect(), saved })
    }
}

/// Current original evidence plus a private prior-history binding, shared by every rolling probe.
pub struct Prepared {
    current: Snapshot,
    previous_as_of: Time,
    saved: BTreeMap<Identity, Saved>,
    cost: usize,
}

fn same_basis(old: &DriverClock, now: &DriverClock) -> bool {
    old.rule == now.rule
        && old.cycle == now.cycle
        && old.carrier_day_origin == now.carrier_day_origin
        && old.records_evidence == now.records_evidence
        && old.reporting_location == now.reporting_location
        && old.ready_mixed == now.ready_mixed
        && old.construction_restart == now.construction_restart
}

fn same_prefix(old: &DriverClock, now: &DriverClock, through: Time) -> bool {
    if old.coverage.start() != now.coverage.start() || through > *old.coverage.end() || through > *now.coverage.end() {
        return false;
    }
    let mut left = 0;
    let mut right = 0;
    let mut cursor = *old.coverage.start();
    while cursor < through {
        let a = &old.segments[left];
        let b = &now.segments[right];
        if a.duty != b.duty || a.max_air_miles != b.max_air_miles || a.evidence != b.evidence {
            return false;
        }
        cursor = (*a.interval.end()).min(*b.interval.end()).min(through);
        if cursor == *a.interval.end() {
            left += 1;
        }
        if cursor == *b.interval.end() {
            right += 1;
        }
    }
    true
}

fn same_binding(old: &Candidate, now: &Candidate) -> bool {
    old.key == now.key
        && old.trip == now.trip
        && old.arrived == now.arrived
        && old.washed == now.washed
        && old.back == now.back
        && old.assignment == now.assignment
}

/// Prepare a new snapshot without dropping elapsed duty or rewriting immutable driver declarations.
///
/// The old verified effective chronology is fixed through the new decision, including elapsed work
/// and rest outside trips. Segment names and equivalent partitioning may change; duty, radius and
/// evidence may not. All old drivers remain; new drivers may join with complete independently supplied
/// clocks. Future availability retains the ordinary explicit `OnDuty` requirement.
pub fn prepare(
    expanded: &Expanded,
    plans: Vec<DriverPlan>,
    assignments: Vec<Assignment>,
    previous: &History,
) -> Result<Prepared> {
    if expanded.instance.as_of < previous.as_of {
        return Err(invalid("rolling driver decision cannot precede its verified history"));
    }
    let old_candidates = previous.saved.iter().map(|(k, v)| (k.clone(), v.candidate.clone())).collect();
    let mut current = super::prepare_inner(expanded, plans, assignments, Some(&old_candidates))?;
    let roster: BTreeMap<_, _> = current.plans.iter().enumerate().map(|(i, p)| (p.clock.driver.as_str(), i)).collect();
    for old in &previous.clocks {
        let index = roster
            .get(old.driver.as_str())
            .ok_or_else(|| invalid(format!("rolling roster removed previously recorded driver {:?}", old.driver)))?;
        let now = &current.plans[*index].clock;
        if !same_basis(old, now) {
            return Err(invalid(format!("rolling driver {:?} changed its established clock basis", old.driver)));
        }
        if !same_prefix(old, now, expanded.instance.as_of) {
            return Err(invalid(format!(
                "rolling driver {:?} changed elapsed duty, radius or evidence, or exceeded prior coverage",
                old.driver
            )));
        }
        if !now.short_haul.starts_with(&old.short_haul)
            || now.short_haul[old.short_haul.len()..].iter().any(|tour| tour.duty_start < previous.as_of)
        {
            return Err(invalid(
                "rolling short-haul evidence must preserve old claims and append newly starting tours",
            ));
        }
    }
    let mut saved = previous.saved.clone();
    for value in saved.values_mut() {
        let assignment = value.candidate.assignment.as_ref().expect("verified selected driver");
        value.candidate.driver = Some(*roster.get(assignment.driver.as_str()).expect("retained roster"));
    }
    // A historical binding needs no new availability for elapsed work. Current future commitments
    // still require covered availability when selected, even if the identity appeared previously.
    for (candidate, binding) in current.candidates.iter_mut().zip(&mut current.bindings) {
        if candidate.trip.batch < current.original.as_of {
            let key = identity(&candidate.key.pour, &candidate.key.load, &candidate.trip.id);
            let old = &saved[&key];
            candidate.assignable = old.progresses && same_binding(&old.candidate, candidate);
            binding.assignable = candidate.assignable;
            binding.refusal = (!candidate.assignable).then_some(RefusalCode::HosLimit);
            binding.reasons = if candidate.assignable {
                Vec::new()
            } else {
                vec!["historical driver binding changed or its prior start was unconfirmed".into()]
            };
        }
    }
    if saved.len() > MAX_ASSIGNMENTS {
        return Err(invalid("rolling driver history exceeds the bounded retained assignment count"));
    }
    let mut possible = vec![BTreeSet::new(); current.plans.len()];
    for candidate in current.candidates.iter().chain(saved.values().map(|s| &s.candidate)) {
        if let Some(driver) = candidate.driver {
            possible[driver].insert((candidate.key.pour.clone(), candidate.key.load.clone()));
        }
    }
    let mut aggregate = 0usize;
    let loads = current.original.pours.iter().map(|pour| pour.loads.len()).sum::<usize>();
    let mut cost = 1 + (current.candidates.len() + saved.len()) * 64 + saved.len() * loads;
    for (plan, loads) in current.plans.iter().zip(possible) {
        let segments = plan.clock.segments.len() + loads.len() * 6;
        if segments > hos::MAX_SEGMENTS {
            return Err(invalid("rolling driver history plus possible phase splits exceeds the HOS record limit"));
        }
        aggregate += segments + plan.available.len() + plan.clock.short_haul.len();
        cost += hos::work_units_for(segments, plan.clock.short_haul.len()) + segments * 24 + loads.len() * 96;
    }
    if aggregate > MAX_RECORDS || cost > 1_000_000 {
        return Err(invalid("rolling driver chronology exceeds its aggregate records or million-unit audit budget"));
    }
    Ok(Prepared { current, previous_as_of: previous.as_of, saved, cost })
}

struct Work<'a> {
    candidate: &'a Candidate,
    fixed: bool,
    started: bool,
    execute: bool,
    selected: bool,
}

fn supports_started(plan: &DriverPlan, candidate: &Candidate, as_of: Time) -> bool {
    let trip = &candidate.trip;
    let phases = [
        ("batch", trip.batch, trip.depart, Duty::OnDuty),
        ("outbound", trip.depart, candidate.arrived, Duty::Driving),
        ("site", candidate.arrived, candidate.washed, Duty::OnDuty),
        ("inbound", candidate.washed, candidate.back, Duty::Driving),
        ("turnaround", candidate.back, trip.returned, Duty::OnDuty),
    ];
    for (name, start, end, duty) in phases {
        let Some(phase) = super::phase(candidate, name, start, end, duty) else { continue };
        let start = start.max(as_of);
        if start >= end {
            continue;
        }
        let first = plan.clock.segments.partition_point(|segment| *segment.interval.end() <= start);
        for segment in &plan.clock.segments[first..] {
            if *segment.interval.start() >= end {
                break;
            }
            let a = start.max(*segment.interval.start());
            let b = end.min(*segment.interval.end());
            let recorded = segment.duty == phase.duty
                && segment.max_air_miles == phase.max_air_miles
                && segment.evidence == phase.evidence;
            let replaceable = segment.duty == Duty::OnDuty && available_covers(&plan.available, a, b);
            if !recorded && !replaceable {
                return false;
            }
        }
    }
    true
}

impl Prepared {
    /// Complete supplied current clocks and their independently evaluated baseline audits.
    #[must_use]
    pub fn baseline(&self) -> &[DriverAudit] {
        &self.current.baseline
    }

    /// Original current candidate bindings before ticket, load or custody filtering.
    #[must_use]
    pub fn candidates(&self) -> &[CandidateBinding] {
        &self.current.bindings
    }

    fn context<'a>(
        &'a self,
        input: &Instance,
        selection: &Selection,
        frozen: &[FrozenTrip],
    ) -> Result<BTreeMap<Identity, Work<'a>>> {
        let original = &self.current.original;
        if input.as_of != original.as_of
            || input.as_of < self.previous_as_of
            || input.resources != original.resources
            || input.commitments.len() != original.commitments.len()
            || input.pours.len() != original.pours.len()
            || selection.len() != input.pours.len()
            || frozen.len() > MAX_ASSIGNMENTS
        {
            return Err(invalid("rolling driver audit is bound to its current snapshot and complete selection"));
        }
        for (a, b) in input.commitments.iter().zip(&original.commitments) {
            if a.resource != b.resource || a.window != b.window || a.slots != b.slots {
                return Err(invalid("rolling driver audit changed fixed resource commitments"));
            }
        }
        let mut work = BTreeMap::new();
        let mut fixed_loads = BTreeMap::new();
        for fixed in frozen {
            let key = identity(&fixed.pour, &fixed.load, &fixed.trip.id);
            let old = self.saved.get(&key).ok_or_else(|| invalid("frozen trip lacks verified driver history"))?;
            if old.candidate.trip != fixed.trip || old.pump != fixed.pump || old.volume != fixed.volume_yd3 {
                return Err(invalid("frozen trip changed its original staffed identity or order context"));
            }
            if fixed_loads.insert((fixed.pour.as_str(), fixed.load.as_str()), key.clone()).is_some() {
                return Err(invalid("rolling driver audit repeated a frozen load"));
            }
            let started = matches!(fixed.reason, FrozenReason::Started | FrozenReason::Completed);
            if started && (!old.progresses || fixed.trip.batch > input.as_of || !fixed.progresses()) {
                return Err(invalid("unconfirmed future driver work cannot become started history"));
            }
            work.insert(
                key,
                Work { candidate: &old.candidate, fixed: true, started, execute: started, selected: false },
            );
        }
        for (key, old) in &self.saved {
            if (old.fixed || (old.progresses && old.candidate.trip.batch <= input.as_of)) && !work.contains_key(key) {
                return Err(invalid("rolling driver audit omitted immutable prior trip history"));
            }
        }
        for ((pour, prior), picks) in input.pours.iter().zip(&original.pours).zip(selection) {
            if pour.id != prior.id
                || pour.pump != prior.pump
                || pour.window != prior.window
                || pour.max_gap_us != prior.max_gap_us
                || pour.loads.len() != prior.loads.len()
                || picks.as_ref().is_some_and(|p| p.len() != pour.loads.len())
            {
                return Err(invalid("rolling driver audit changed current pour identities or constraints"));
            }
            for (index, (load, original_load)) in pour.loads.iter().zip(&prior.loads).enumerate() {
                if load.id != original_load.id || load.volume_yd3 != original_load.volume_yd3 {
                    return Err(invalid("rolling driver audit changed current load identities or volume"));
                }
                let fixed = fixed_loads.get(&(pour.id.as_str(), load.id.as_str()));
                if let Some(key) = fixed {
                    if load.alternatives.len() != 1 || load.alternatives[0] != self.saved[key].candidate.trip {
                        return Err(invalid("frozen driver input must retain exactly its immutable original trip"));
                    }
                } else {
                    let mut seen = BTreeSet::new();
                    for trip in &load.alternatives {
                        let candidate = self.current.candidate(&pour.id, &load.id, trip)?;
                        if !seen.insert(candidate) {
                            return Err(invalid("rolling driver input repeats a current candidate"));
                        }
                    }
                }
                let Some(picks) = picks else { continue };
                let trip = load.alternatives.get(picks[index]).ok_or_else(|| invalid("driver choice is absent"))?;
                let key = identity(&pour.id, &load.id, &trip.id);
                if let Some(value) = work.get_mut(&key) {
                    value.selected = true;
                    // A held missed start stays unconfirmed, even if a caller fabricates a selection.
                    value.execute = value.execute || trip.batch >= input.as_of;
                } else {
                    if trip.batch < input.as_of {
                        return Err(invalid("a past selected driver trip requires immutable frozen history"));
                    }
                    let candidate = &self.current.candidates[self.current.candidate(&pour.id, &load.id, trip)?];
                    work.insert(key, Work { candidate, fixed: false, started: false, execute: true, selected: true });
                }
            }
        }
        if fixed_loads
            .keys()
            .any(|(pour, load)| !input.pours.iter().any(|p| p.id == *pour && p.loads.iter().any(|l| l.id == *load)))
        {
            return Err(invalid("frozen driver history names a load absent from the current identity spine"));
        }
        Ok(work)
    }

    /// Evaluate one complete continuation plus independent fixed history in chronological order.
    ///
    /// Invalid fixed conduct is reported as conflicts while retaining actual started duties. It
    /// cannot erase physical history or become admissible merely because every whole pour waits.
    pub fn audit(&self, input: &Instance, selection: &Selection, frozen: &[FrozenTrip]) -> Result<SelectionAudit> {
        let work = self.context(input, selection, frozen)?;
        let mut per_driver: Vec<Vec<&Work<'_>>> = vec![Vec::new(); self.current.plans.len()];
        let mut conflicts = Vec::new();
        let mut assignments = Vec::new();
        for (key, value) in &work {
            let candidate = value.candidate;
            let Some(assignment) = &candidate.assignment else {
                conflicts.push(format!("{}/{}/{} has no supplied driver assignment", key.0, key.1, key.2));
                continue;
            };
            let driver = candidate.driver.expect("bound driver roster");
            per_driver[driver].push(value);
            if value.selected || value.execute {
                assignments.push(SelectedAssignment {
                    key: candidate.key.clone(),
                    alternative: candidate.trip.id.clone(),
                    driver: assignment.driver.clone(),
                    evidence: assignment.evidence.clone(),
                });
            }
            if value.fixed {
                if let Some(&index) = self.current.identities.get(key) {
                    let now = &self.current.candidates[index];
                    if !same_binding(candidate, now) && candidate.trip.returned > input.as_of {
                        conflicts.push(format!(
                            "fixed driver assignment or phase trace changed for {}/{}/{}",
                            key.0, key.1, key.2
                        ));
                    }
                }
                if value.selected && !value.execute {
                    conflicts.push(format!("fixed trip {}/{}/{} has an unconfirmed past start", key.0, key.1, key.2));
                }
            }
            let needs_availability = value.selected && !value.started;
            if needs_availability
                && !available_covers(
                    &self.current.plans[driver].available,
                    candidate.trip.batch,
                    candidate.trip.returned,
                )
            {
                conflicts.push(format!(
                    "driver {:?} lacks available OnDuty for {}/{}/{}",
                    assignment.driver, key.0, key.1, key.2
                ));
            }
        }
        let mut drivers = Vec::new();
        for (driver, plan) in self.current.plans.iter().enumerate() {
            let mut occupied = per_driver[driver].clone();
            occupied.sort_by_key(|value| (value.candidate.trip.batch, &value.candidate.trip.id));
            let overlap =
                occupied.windows(2).any(|pair| pair[0].candidate.trip.returned > pair[1].candidate.trip.batch);
            if overlap {
                conflicts.push(format!(
                    "driver {:?} has overlapping retained or selected whole-trip duties",
                    plan.clock.driver
                ));
            }
            let baseline = &self.current.baseline[driver];
            if future_driving(&baseline.clock) && !baseline.audit.admissible {
                conflicts.push(format!(
                    "driver {:?} has unestablished or violating fixed future driving",
                    plan.clock.driver
                ));
            }
            let mut executed: Vec<Candidate> = occupied
                .iter()
                .filter(|value| {
                    value.execute
                        && (value.started
                            || available_covers(
                                &plan.available,
                                value.candidate.trip.batch,
                                value.candidate.trip.returned,
                            ))
                })
                .map(|value| value.candidate.clone())
                .collect();
            for (ordinal, candidate) in executed.iter_mut().enumerate() {
                candidate.ordinal = ordinal;
                if candidate.trip.batch < *plan.clock.coverage.start()
                    || candidate.trip.returned > *plan.clock.coverage.end()
                {
                    return Err(invalid("retained driver trip extends outside current complete clock coverage"));
                }
            }
            // Never fabricate a chronology for overlapping proposals. Started physical duties remain
            // available independently of the rejected new work, and every conflict is retained.
            if overlap {
                executed = occupied
                    .iter()
                    .filter(|value| value.started && value.execute)
                    .map(|value| value.candidate.clone())
                    .collect();
                if executed.windows(2).any(|pair| pair[0].trip.returned > pair[1].trip.batch) {
                    return Err(invalid("verified retained driver history contains overlapping physical duties"));
                }
                for (ordinal, candidate) in executed.iter_mut().enumerate() {
                    candidate.ordinal = ordinal;
                }
            }
            for candidate in &executed {
                let key = identity(&candidate.key.pour, &candidate.key.load, &candidate.trip.id);
                let value = &work[&key];
                if value.started && !supports_started(plan, candidate, input.as_of) {
                    conflicts.push(format!(
                        "driver {:?} has conflicting fixed duty or unavailable time during a started trip",
                        plan.clock.driver
                    ));
                }
            }
            let clock = if executed.is_empty() { plan.clock.clone() } else { overlay(&plan.clock, executed.iter()) };
            let audit = hos::audit(&clock)?;
            if !executed.is_empty() && !audit.admissible {
                conflicts
                    .push(format!("driver {:?} does not pass the complete rolling HOS timeline", plan.clock.driver));
            }
            drivers.push(DriverAudit { clock, audit });
        }
        let order: BTreeMap<_, _> = input
            .pours
            .iter()
            .flat_map(|pour| pour.loads.iter().map(move |load| (pour.id.as_str(), load.id.as_str())))
            .enumerate()
            .map(|(index, key)| (key, index))
            .collect();
        assignments.sort_by_key(|binding| order[&(binding.key.pour.as_str(), binding.key.load.as_str())]);
        let admissible = conflicts.is_empty();
        Ok(SelectionAudit {
            admissible,
            refusal: (!admissible).then_some(RefusalCode::HosLimit),
            drivers,
            assignments,
            conflicts,
        })
    }

    /// Audit the actual private report checkpoint, ignoring all editable presentation fields.
    pub fn audit_report(&self, report: &replan::Report) -> Result<SelectionAudit> {
        report.assess(|input, selection, frozen| self.audit(input, selection, frozen))
    }

    /// Preserve effective clocks and original bindings from the private checkpoint for another tick.
    ///
    /// A held fixed-conduct failure still has physical history and can therefore advance. Its audit
    /// stays inadmissible; this operation does not turn withheld work into an admitted dispatch.
    pub fn advance(&self, report: &replan::Report) -> Result<History> {
        report.assess(|input, selection, frozen| {
            let audit = self.audit(input, selection, frozen)?;
            let work = self.context(input, selection, frozen)?;
            if !audit.admissible
                && work
                    .values()
                    .any(|value| value.selected && (!value.fixed || value.candidate.trip.returned > input.as_of))
            {
                return Err(UnitError::new(
                    RefusalCode::HosLimit,
                    "an unsupported selected continuation cannot mint rolling driver history",
                ));
            }
            let mut saved = BTreeMap::new();
            for (key, value) in work {
                let pour = input.pours.iter().find(|p| p.id == key.0).expect("validated pour");
                let load = pour.loads.iter().find(|l| l.id == key.1).expect("validated load");
                saved.insert(
                    key,
                    Saved {
                        candidate: value.candidate.clone(),
                        pump: pour.pump.clone(),
                        volume: load.volume_yd3,
                        fixed: value.fixed,
                        progresses: value.execute,
                    },
                );
            }
            Ok(History { as_of: input.as_of, clocks: audit.drivers.into_iter().map(|d| d.clock).collect(), saved })
        })
    }
}

impl ReplanConstraint for Prepared {
    fn allows(&self, input: &Instance, selection: &Selection, frozen: &[FrozenTrip]) -> Result<bool> {
        Ok(self.audit(input, selection, frozen)?.admissible)
    }

    fn work_per_check(&self, _input: &Instance) -> usize {
        self.cost
    }
}
