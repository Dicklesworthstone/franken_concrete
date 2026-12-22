//! Driver occupancy and causal duty clocks for actual supplied-Sim route execution.
//!
//! Initial histories end at the scenario decision. Explicit staffed availability continues as
//! on-duty time, never automatic rest. Committed physical phases replace that continuation; future
//! realized delays and outages never enter a next-driving admission forecast.

use super::{Job, LoadKey, Outage, load_limits};
use crate::dispatch::{invalid, routes::Expanded};
use crate::hos::{self, DriverClock, Duty, Segment};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime as Time, Interval};
use crate::units::{Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

/// One complete observed history and an explicit staffed-on-duty continuation.
#[derive(Clone, Debug)]
pub struct Driver {
    /// Complete history ending exactly at the original dispatch decision, with no planned segments.
    pub history: DriverClock,
    /// Exclusive end of declared staffed availability. This is not an automatic off-duty record.
    pub staffed_until: Time,
    /// Supplied radius while staffed but not occupied by a route; absent does not imply zero radius.
    pub standby_max_air_miles: Option<Rational>,
    /// Supplied support for the staffed continuation; not an authentication claim.
    pub evidence: String,
}

/// One stable driver assignment to an original requested load and selected physical route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    /// Exact driver identity, independent of truck identity.
    pub driver: String,
    /// Exact selected truck; a different selected alternative cannot reuse this assignment.
    pub truck: String,
    /// Exact selected route.
    pub route: String,
    /// Supplied upper geodesic radius for every phase of this assignment.
    pub max_air_miles: Option<Rational>,
    /// Assignment and radius evidence reference.
    pub evidence: String,
}

/// Initial clocks and stage-independent identities for actual driver admission.
#[derive(Clone, Debug, Default)]
pub struct EvidenceSet {
    /// Unique exact driver identities, normalized by identity in outputs.
    pub drivers: Vec<Driver>,
    /// Original pour/load bindings. Missing rows refuse before batching instead of inventing a driver.
    pub assignments: BTreeMap<LoadKey, Assignment>,
}

/// Physical action to which one causal driver check belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Driver acquisition with batching; the prediction includes nominal batching before outbound driving.
    Batch,
    /// Actual loaded departure after batching and all same-tick reveals.
    Release,
    /// Actual return-driving start after site service or a refused delivery.
    Return,
}

/// One independently evaluated driver predicate, committed only with its owning physical event.
#[derive(Clone, Debug)]
pub struct Check {
    /// Original requested load.
    pub load: LoadKey,
    /// Supplied driver, absent when no assignment exists.
    pub driver: Option<String>,
    /// Actual selected truck.
    pub truck: String,
    /// Actual selected route.
    pub route: String,
    /// Action being admitted.
    pub stage: Stage,
    /// Actual decision time, never a proposed schedule clock.
    pub at: Time,
    /// Start of the nominal next driving leg; may follow nominal batching at initial acquisition.
    pub predicted_driving_start: Time,
    /// End of the nominal next driving leg, excluding future realized delay and outages.
    pub predicted_driving_end: Time,
    /// Index of the committed BatchStarted, Departed, ReturnStarted or Held event.
    pub event_index: usize,
    /// Exact observed prefix plus clearly delimited nominal next-leg prediction supplied to the auditor.
    pub clock: Option<DriverClock>,
    /// Shared fixed-profile HOS audit, including independent ordinary-rule and exception outcomes.
    pub audit: Option<hos::Audit>,
    /// A malformed or overflowing effective clock is retained as a failed admission.
    pub audit_error: Option<UnitError>,
    /// Independent binding and availability failures; these do not rewrite the audit.
    pub findings: Vec<String>,
    /// Initial future return/release claims excluded from the effective clock, never promoted to observations.
    pub ignored_short_haul_starts: Vec<Time>,
    /// Both binding/availability and the independently audited next driving leg passed.
    pub admitted: bool,
    /// HosLimit when actual admission could not be established.
    pub refusal: Option<RefusalCode>,
}

/// Observed driver state at the reported stopping clock, without an invented future audit.
#[derive(Clone, Debug)]
pub struct State {
    /// Exact driver identity.
    pub driver: String,
    /// Current physical assignment. Held material or a refused return does not release this driver.
    pub occupied_by: Option<LoadKey>,
    /// Original history plus only elapsed staffed time and committed execution phases.
    pub observed_clock: DriverClock,
    /// Future initial short-haul declarations excluded from observed-clock eligibility.
    pub ignored_short_haul_starts: Vec<Time>,
}

/// Existing ticket/load-qualified execution plus actual driver checks and observed driver states.
#[derive(Debug)]
pub struct Report {
    /// Unchanged physical, ticket and measured-load results.
    pub load_qualified: load_limits::Report,
    /// Causal driver checks in committed event order, at most three per selected load.
    pub checks: Vec<Check>,
    /// Actual observed states in exact driver-id order; no future planned duty becomes a fact.
    pub drivers: Vec<State>,
}

fn label(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 1024
}

fn driver<'a>(evidence: &'a EvidenceSet, identity: &str) -> Option<&'a Driver> {
    evidence.drivers.iter().find(|driver| driver.history.driver == identity)
}

fn record_bound(evidence: &EvidenceSet, driver: &Driver, outages: usize) -> usize {
    let loads = evidence.assignments.values().filter(|assignment| assignment.driver == driver.history.driver).count();
    driver.history.segments.len() + loads * 6 + outages * 2 + 8
}

pub(super) fn validate(expanded: &Expanded, evidence: &EvidenceSet, outages: usize) -> Result<()> {
    if evidence.drivers.len() > 128 || evidence.assignments.len() > 256 {
        return Err(invalid("actual driver evidence exceeds 128 drivers or 256 load assignments"));
    }
    let known: BTreeSet<_> = expanded
        .instance
        .pours
        .iter()
        .flat_map(|pour| pour.loads.iter().map(|load| LoadKey { pour: pour.id.clone(), load: load.id.clone() }))
        .collect();
    let mut ids = BTreeSet::new();
    let mut records = 0usize;
    for entry in &evidence.drivers {
        let history = &entry.history;
        if history.as_of != expanded.instance.as_of || *history.coverage.end() != history.as_of {
            return Err(invalid("actual driver histories must end exactly at the original dispatch decision"));
        }
        if !ids.insert(history.driver.clone()) || entry.staffed_until <= history.as_of || !label(&entry.evidence) {
            return Err(invalid("actual drivers require unique identities, positive staffed support and evidence"));
        }
        if entry.standby_max_air_miles.is_some_and(|radius| radius < Rational::ZERO) {
            return Err(invalid("standby radius cannot be negative"));
        }
        hos::audit(history)?;
        records += history.segments.len() + history.short_haul.len();
        if record_bound(evidence, entry, outages) > hos::MAX_SEGMENTS {
            return Err(invalid("actual driver history and possible phase/outage splits exceed the HOS record bound"));
        }
    }
    if records > 8192 {
        return Err(invalid("actual driver evidence exceeds 8192 aggregate history and exception records"));
    }
    for (key, assignment) in &evidence.assignments {
        if !known.contains(key) || !ids.contains(&assignment.driver) {
            return Err(invalid("actual driver assignment names an unknown load or driver"));
        }
        if !label(&assignment.truck)
            || !label(&assignment.route)
            || !label(&assignment.evidence)
            || assignment.max_air_miles.is_some_and(|radius| radius < Rational::ZERO)
        {
            return Err(invalid("actual driver assignment needs exact truck/route, evidence and a nonnegative radius"));
        }
    }
    Ok(())
}

pub(super) fn work(evidence: &EvidenceSet, key: &LoadKey, outages: usize) -> usize {
    let overhead = 1 + evidence.assignments.len() * 8 + outages * 4;
    let Some(assignment) = evidence.assignments.get(key) else { return overhead };
    let Some(entry) = driver(evidence, &assignment.driver) else { return overhead };
    let records = record_bound(evidence, entry, outages);
    let loads = evidence.assignments.values().filter(|binding| binding.driver == assignment.driver).count();
    overhead
        + records.saturating_mul(loads + outages + 1)
        + hos::work_units_for(records, entry.history.short_haul.len())
}

/// Whether the driver of `next` is out with a load, or has an earlier one to take first.
pub(super) fn busy(evidence: &EvidenceSet, next: &Job, jobs: &[Job]) -> bool {
    let Some(assignment) = evidence.assignments.get(&next.report.key) else { return false };
    jobs.iter().any(|job| {
        super::comes_before(job, next.turn)
            && evidence.assignments.get(&job.report.key).is_some_and(|other| other.driver == assignment.driver)
    })
}

fn ignored(entry: &Driver) -> Vec<Time> {
    let initial = entry.history.as_of;
    let mut starts: Vec<_> = entry
        .history
        .short_haul
        .iter()
        .filter(|claim| {
            claim.returned_at.is_some_and(|at| at > initial) || claim.released_at.is_some_and(|at| at > initial)
        })
        .map(|claim| claim.duty_start)
        .collect();
    starts.sort();
    starts
}

fn append(clock: &mut DriverClock, start: Time, end: Time, duty: Duty, radius: Option<Rational>, evidence: &str) {
    if start == end {
        return;
    }
    clock.segments.push(Segment {
        id: format!("execution-duty:{}", clock.segments.len()),
        interval: Interval::new(start, end).expect("ordered elapsed or predicted duty interval"),
        duty,
        max_air_miles: radius,
        evidence: evidence.to_owned(),
    });
}

fn observed(evidence: &EvidenceSet, entry: &Driver, jobs: &[Job], outages: &[Outage], at: Time) -> DriverClock {
    let initial = entry.history.as_of;
    let mut clock = entry.history.clone();
    clock.as_of = at;
    clock.coverage = Interval::new(*clock.coverage.start(), at).expect("nonempty initial observed history");
    let ignored = ignored(entry);
    clock.short_haul.retain(|claim| !ignored.contains(&claim.duty_start));
    for (index, record) in clock.segments.iter_mut().enumerate() {
        record.id = format!("execution-history:{index}");
    }
    let assigned: Vec<_> = jobs
        .iter()
        .filter_map(|job| {
            let binding = evidence.assignments.get(&job.report.key)?;
            (binding.driver == clock.driver && job.report.actual.batch.is_some()).then_some((job, binding))
        })
        .collect();
    let mut boundaries = vec![initial, at];
    let mut boundary = |time: Time| {
        if initial < time && time < at {
            boundaries.push(time);
        }
    };
    boundary(entry.staffed_until);
    for (job, _) in &assigned {
        let actual = &job.report.actual;
        for time in [actual.batch, actual.depart, actual.arrived, job.return_started, actual.back, actual.ready]
            .into_iter()
            .flatten()
        {
            boundary(time);
        }
    }
    for outage in outages {
        boundary(*outage.window.start());
        boundary(*outage.window.end());
    }
    boundaries.sort();
    boundaries.dedup();
    for pair in boundaries.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        let active = assigned.iter().find(|(job, _)| {
            job.report.actual.batch.is_some_and(|batch| batch <= start)
                && job.report.actual.ready.is_none_or(|ready| start < ready)
        });
        if let Some((job, binding)) = active {
            let actual = &job.report.actual;
            let driving = (actual.depart.is_some_and(|depart| depart <= start)
                && actual.arrived.is_none_or(|arrived| start < arrived))
                || (job.return_started.is_some_and(|depart| depart <= start)
                    && actual.back.is_none_or(|back| start < back));
            let paused =
                outages.iter().any(|outage| outage.resource == binding.truck && outage.window.contains(&start));
            let duty = if driving && !paused { Duty::Driving } else { Duty::OnDuty };
            append(&mut clock, start, end, duty, binding.max_air_miles, &binding.evidence);
        } else {
            let duty = if start < entry.staffed_until { Duty::OnDuty } else { Duty::Unknown };
            append(&mut clock, start, end, duty, entry.standby_max_air_miles, &entry.evidence);
        }
    }
    clock
}

pub(super) struct Request<'a> {
    pub job: &'a Job,
    pub stage: Stage,
    pub at: Time,
    pub predicted_start: Time,
    pub predicted_end: Time,
    pub event_index: usize,
}

pub(super) fn check(evidence: &EvidenceSet, jobs: &[Job], outages: &[Outage], request: Request<'_>) -> Check {
    let job = request.job;
    let trip = job.report.planned.as_ref().expect("selected driver action");
    let mut result = Check {
        load: job.report.key.clone(),
        driver: None,
        truck: trip.truck.clone(),
        route: job.route.clone(),
        stage: request.stage,
        at: request.at,
        predicted_driving_start: request.predicted_start,
        predicted_driving_end: request.predicted_end,
        event_index: request.event_index,
        clock: None,
        audit: None,
        audit_error: None,
        findings: Vec::new(),
        ignored_short_haul_starts: Vec::new(),
        admitted: false,
        refusal: Some(RefusalCode::HosLimit),
    };
    let Some(assignment) = evidence.assignments.get(&job.report.key) else {
        result.findings.push("no supplied driver assignment for this original pour/load".into());
        return result;
    };
    result.driver = Some(assignment.driver.clone());
    if assignment.truck != trip.truck || assignment.route != job.route {
        result.findings.push("driver assignment does not bind the actual selected truck and route".into());
    }
    let entry = driver(evidence, &assignment.driver).expect("validated exact driver assignment");
    if request.at >= entry.staffed_until || request.predicted_end > entry.staffed_until {
        result
            .findings
            .push("actual decision and whole nominal next driving leg exceed supplied staffed availability".into());
    }
    let mut clock = observed(evidence, entry, jobs, outages, request.at);
    result.ignored_short_haul_starts = ignored(entry);
    append(
        &mut clock,
        request.at,
        request.predicted_start,
        Duty::OnDuty,
        assignment.max_air_miles,
        &assignment.evidence,
    );
    append(
        &mut clock,
        request.predicted_start,
        request.predicted_end,
        Duty::Driving,
        assignment.max_air_miles,
        &assignment.evidence,
    );
    clock.coverage = Interval::new(*clock.coverage.start(), request.predicted_end)
        .expect("nonempty history with nonnegative prediction");
    match hos::audit(&clock) {
        Ok(audit) => result.audit = Some(audit),
        Err(error) => result.audit_error = Some(error),
    }
    result.clock = Some(clock);
    result.admitted = result.findings.is_empty() && result.audit.as_ref().is_some_and(|audit| audit.admissible);
    result.refusal = (!result.admitted).then_some(RefusalCode::HosLimit);
    result
}

pub(super) fn states(evidence: &EvidenceSet, jobs: &[Job], outages: &[Outage], at: Time) -> Vec<State> {
    let mut entries: Vec<_> = evidence.drivers.iter().collect();
    entries.sort_by(|left, right| left.history.driver.cmp(&right.history.driver));
    entries
        .into_iter()
        .map(|entry| {
            let occupied_by = jobs
                .iter()
                .find(|job| {
                    super::occupies_truck(job)
                        && evidence
                            .assignments
                            .get(&job.report.key)
                            .is_some_and(|assignment| assignment.driver == entry.history.driver)
                })
                .map(|job| job.report.key.clone());
            State {
                driver: entry.history.driver.clone(),
                occupied_by,
                observed_clock: observed(evidence, entry, jobs, outages, at),
                ignored_short_haul_starts: ignored(entry),
            }
        })
        .collect()
}
