//! A bounded discrete-event execution companion to route expansion.
//!
//! Proposed clocks are never execution evidence. Actual phase starts schedule completion events
//! using supplied durations, delays and outage calendars. Only those events advance the lifecycle.
//! Optional explicit tickets gate actual release and discharge start. This remains supplied Sim,
//! not a sealed traffic world or a live release controller.

/// Actual driver occupancy and next-driving HOS admission from observed execution prefixes.
pub mod drivers;
/// Measured-load admission at actual release, with explicit observation availability.
pub mod load_limits;
pub mod tickets;

use super::{Selection, Trip, invalid, routes::Expanded};
use crate::time::{ConcreteTime as Time, Interval, Span};
use crate::units::Result;
use std::collections::{BTreeMap, BTreeSet};

/// Hard ceiling on emitted simulation events.
pub const MAX_EVENTS: usize = 16_384;
/// Hard ceiling on conservative simulation work units, excluding bounded input validation.
pub const MAX_WORK: usize = 2_000_000;

/// A load identity independent of input array position.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LoadKey {
    /// Customer order identity.
    pub pour: String,
    /// Load identity within the order.
    pub load: String,
}

/// Nonnegative additional service/travel durations. Omitted load records mean zero delay.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Delays {
    /// Additional plant service.
    pub batching: Span,
    /// Additional loaded travel.
    pub outbound: Span,
    /// Additional pump service.
    pub unloading: Span,
    /// Additional return travel.
    pub inbound: Span,
}

impl Default for Delays {
    fn default() -> Self {
        Self { batching: Span::ZERO, outbound: Span::ZERO, unloading: Span::ZERO, inbound: Span::ZERO }
    }
}

/// A supplied full-resource outage. Work requiring this resource pauses; occupation is retained.
#[derive(Clone, Debug)]
pub struct Outage {
    /// Unique event identity.
    pub id: String,
    /// A registered plant, truck or pump.
    pub resource: String,
    /// Half-open unavailability interval.
    pub window: Interval<Time>,
}

/// A revealed cancellation of a whole customer order.
#[derive(Clone, Debug)]
pub struct Cancellation {
    /// Customer order identity.
    pub pour: String,
    /// Reveal time, no earlier than the scenario decision.
    pub at: Time,
}

/// Complete explicit assumptions for one bounded execution.
#[derive(Clone, Debug)]
pub struct Scenario {
    /// Inclusive final event time; no phase completes merely because this clock is reached.
    pub until: Time,
    /// Additional physical durations by original load identity.
    pub delays: BTreeMap<LoadKey, Delays>,
    /// Explicit full-resource outage calendar, bounded to 512 entries.
    pub outages: Vec<Outage>,
    /// At most one cancellation per order.
    pub cancellations: Vec<Cancellation>,
    /// Supplied ascending desk rank by order. Omitted orders have rank zero; identity breaks ties.
    pub desk_ranks: BTreeMap<String, u32>,
    /// Positive event budget, no greater than [`MAX_EVENTS`].
    pub max_events: usize,
    /// Positive conservative work budget, no greater than [`MAX_WORK`].
    pub max_work: usize,
}

/// Why the executor returned. All variants retain the complete state reached so far.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop {
    /// Every selected load reached a terminal lifecycle state.
    Complete,
    /// The next event lies beyond the supplied horizon.
    Horizon,
    /// Unfinished work has no future transition under the supplied finite scenario.
    Blocked,
    /// No further event could be emitted within the budget.
    EventLimit,
    /// No further bounded operation could be performed within the budget.
    WorkLimit,
}

/// Actual lifecycle state, independent of proposed timestamps.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    /// The supplied selection waitlisted this load's whole order.
    Unselected,
    /// Selected, but no concrete has been batched.
    Waiting,
    /// Plant and truck occupied; batching has started.
    Batching,
    /// Batch completed and plant released; truck and material await actual ticketed release.
    AwaitingRelease,
    /// Loaded truck traveling to the site.
    Outbound,
    /// Loaded truck at the site, waiting for sequence, opening, hold or pump.
    AtSite,
    /// Discharge has started; truck and pump remain occupied.
    Discharging,
    /// Delivered truck completing supplied site washout.
    Washout,
    /// Site work completed or delivery refused; driver-qualified execution awaits return-driving admission.
    AwaitingReturn,
    /// Truck returning to its plant, possibly still carrying undelivered concrete.
    Inbound,
    /// Truck at its plant, completing the supplied turnaround.
    Turnaround,
    /// Discharge and return/turnaround completed; truck released.
    Delivered,
    /// Undelivered concrete remains on the returned truck; custody is not released.
    Retained,
    /// Cancellation prevented any batching.
    Cancelled,
    /// A timing, sequence or commitment condition prevented any batching.
    Held,
    /// Driver admission refused after batching; truck, driver and any material remain at their actual location.
    DriverHeld,
}

/// A concrete reason for withholding further work.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HoldReason {
    /// Cancellation was revealed before this load's discharge began.
    Cancelled,
    /// Discharge cannot finish inside the customer's supplied window.
    WindowClosed,
    /// The maximum idle gap following the previous actual discharge cannot be maintained.
    ContinuityLost,
    /// A required earlier load is no longer deliverable.
    PredecessorUndelivered,
    /// Future hard truck occupancy prevents a promise of uninterrupted custody.
    ExternalCommitment,
    /// The explicit ticket refused the actual release admission decision.
    ReleaseRefused,
    /// The explicit ticket refused actual discharge start after site and pump eligibility.
    DischargeRefused,
    /// The supplied driver identity, staffed availability or observed HOS clock did not admit the action.
    DriverRefused,
}

/// Actual clocks are populated only by corresponding lifecycle events.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Actual {
    /// Batching began and concrete entered this truck's custody.
    pub batch: Option<Time>,
    /// Loaded travel began; ticketed execution may wait after batching completes.
    pub depart: Option<Time>,
    /// Loaded travel completed at the site.
    pub arrived: Option<Time>,
    /// Pump acquisition and actual discharge start.
    pub discharge: Option<Time>,
    /// Actual discharge completion; the only event that counts delivered volume.
    pub finish: Option<Time>,
    /// Supplied site washout completed after delivery.
    pub washed: Option<Time>,
    /// Actual return to the home plant, or retained material confirmed at its original plant.
    pub back: Option<Time>,
    /// Return and turnaround completed with no retained concrete; truck released.
    pub ready: Option<Time>,
}

/// One original load and the physical state actually reached.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadReport {
    /// Stable original identity.
    pub key: LoadKey,
    /// Indivisible requested load volume.
    pub volume_yd3: u64,
    /// Original selected trip, unchanged; absent for unselected orders.
    pub planned: Option<Trip>,
    /// Actual state at the stopping point.
    pub status: Status,
    /// Applicable withheld-work reason, retained through return.
    pub reason: Option<HoldReason>,
    /// Events that have actually happened, never forecast completions.
    pub actual: Actual,
}

/// Observable event categories, in execution order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventKind {
    /// Plant and truck acquired; concrete enters custody.
    BatchStarted,
    /// Ticketed batch completed and plant released before reveals and release admission.
    BatchCompleted,
    /// Loaded travel began; legacy timing-only mode also releases the plant with this event.
    Departed,
    /// Loaded journey completed.
    Arrived,
    /// Site pump acquired.
    DischargeStarted,
    /// Discharge completed and pump released.
    Discharged,
    /// Delivered truck's site washout completed.
    Washed,
    /// Driver-qualified return driving actually began after its independent HOS admission.
    ReturnStarted,
    /// Truck physically reached the home plant.
    Returned,
    /// Delivered truck completed turnaround and was released.
    Ready,
    /// Returned undelivered material remains in truck custody.
    Retained,
    /// An unbatched load was cancelled.
    Cancelled,
    /// Work was withheld; a batched load begins its return without discharge.
    Held,
    /// Resource outage was revealed.
    OutageStarted,
    /// Resource outage ended before new acquisitions at this tick.
    OutageEnded,
    /// Customer cancellation was revealed before new acquisitions at this tick.
    OrderCancelled,
}

/// One emitted physical transition or supplied reveal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Event {
    /// Actual event clock.
    pub at: Time,
    /// Transition category.
    pub kind: EventKind,
    /// Original load, absent for calendar/order reveals.
    pub load: Option<LoadKey>,
    /// Resource identity where the transition has one primary resource.
    pub resource: Option<String>,
    /// Supplied outage/order identity or a stable hold-reason name.
    pub detail: Option<String>,
}

/// Complete deterministic output. Requested volume is delivered + retained + unbatched.
#[derive(Debug)]
pub struct Report {
    /// Original scenario decision.
    pub as_of: Time,
    /// Requested inclusive execution horizon.
    pub until: Time,
    /// Last execution clock reached; may precede the horizon. No missing event is implied by this clock.
    pub stopped_at: Time,
    /// Completion or bounded stopping condition.
    pub stop: Stop,
    /// Ordered actual transitions, including supplied reveals.
    pub events: Vec<Event>,
    /// Loads in ascending supplied desk rank, then original order and load identity.
    pub loads: Vec<LoadReport>,
    /// All requested whole cubic yards, including waitlisted orders.
    pub requested_yd3: u128,
    /// Whole cubic yards admitted by the supplied selection.
    pub selected_yd3: u128,
    /// Whole cubic yards whose actual discharge completion occurred.
    pub delivered_yd3: u128,
    /// Batched but not discharged, including en-route, queued and returned material.
    pub retained_yd3: u128,
    /// All requested material that has never been batched.
    pub unbatched_yd3: u128,
    /// Conservative simulation work charged, excluding bounded input validation.
    pub work: usize,
}

#[derive(Clone, Copy, Default)]
struct Durations {
    batch: i64,
    outbound: i64,
    unloading: i64,
    washout: i64,
    inbound: i64,
    turnaround: i64,
    hold: i64,
}

struct Job {
    report: LoadReport,
    pour: usize,
    ordinal: usize,
    rank: u32,
    previous: Option<usize>,
    /// Place in the planned order of pour starts, which a truck and a driver follow.
    turn: usize,
    durations: Durations,
    nominal_batch: i64,
    nominal_outbound: i64,
    nominal_inbound: i64,
    route: String,
    batch_completed: Option<Time>,
    return_started: Option<Time>,
    due: Option<Time>,
    site_ready: Option<Time>,
    truck_barrier: Time,
}

#[derive(Clone)]
struct Reveal {
    at: Time,
    class: u8,
    rank: u32,
    identity: String,
    event: Event,
    cancel: Option<usize>,
}

struct Engine<'a> {
    expanded: &'a Expanded,
    scenario: &'a Scenario,
    tickets: Option<&'a tickets::TicketSet>,
    checks: Vec<tickets::Check>,
    load_evidence: Option<&'a load_limits::EvidenceSet>,
    load_checks: Vec<load_limits::Check>,
    driver_evidence: Option<&'a drivers::EvidenceSet>,
    driver_checks: Vec<drivers::Check>,
    jobs: Vec<Job>,
    validation_order: Vec<usize>,
    reveals: Vec<Reveal>,
    next_reveal: usize,
    cancelled: BTreeSet<usize>,
    events: Vec<Event>,
    now: Time,
    work: usize,
    stopped: Option<Stop>,
}

fn reason_name(reason: HoldReason) -> &'static str {
    match reason {
        HoldReason::Cancelled => "Cancelled",
        HoldReason::WindowClosed => "WindowClosed",
        HoldReason::ContinuityLost => "ContinuityLost",
        HoldReason::PredecessorUndelivered => "PredecessorUndelivered",
        HoldReason::ExternalCommitment => "ExternalCommitment",
        HoldReason::ReleaseRefused => "ReleaseRefused",
        HoldReason::DischargeRefused => "DischargeRefused",
        HoldReason::DriverRefused => "DriverRefused",
    }
}

fn terminal(status: Status) -> bool {
    matches!(
        status,
        Status::Unselected
            | Status::Delivered
            | Status::Retained
            | Status::Cancelled
            | Status::Held
            | Status::DriverHeld
    )
}

fn occupies_truck(job: &Job) -> bool {
    job.report.actual.batch.is_some() && job.report.actual.ready.is_none()
}

/// Whether `job` has, or must be given first, a truck or driver that the load at `turn` also wants.
fn comes_before(job: &Job, turn: usize) -> bool {
    occupies_truck(job) || (job.report.status == Status::Waiting && job.turn < turn)
}

fn duration(later: Time, earlier: Time, extra: Span) -> Result<i64> {
    Ok(later.since(earlier)?.checked_add(extra)?.0)
}

fn validate(expanded: &Expanded, selected: &Selection, scenario: &Scenario) -> Result<()> {
    // This physically replays exactly the supplied selection; it does not rerun insertion or the oracle.
    super::replan::route_history(&expanded.instance, selected)?;
    let input = &expanded.instance;
    if scenario.until < input.as_of
        || scenario.max_events == 0
        || scenario.max_events > MAX_EVENTS
        || scenario.max_work == 0
        || scenario.max_work > MAX_WORK
        || scenario.outages.len() > 512
        || scenario.cancellations.len() > 128
        || scenario.delays.len() > 256
        || scenario.desk_ranks.len() > 128
    {
        return Err(invalid("simulation requires an ordered horizon and positive bounded budgets and scenario inputs"));
    }
    if expanded.traces.len() != input.pours.len() {
        return Err(invalid("simulation route trace pour shape does not match the instance"));
    }
    let mut keys = BTreeSet::new();
    let mut pours = BTreeSet::new();
    for (p, (pour, traces)) in input.pours.iter().zip(&expanded.traces).enumerate() {
        pours.insert(pour.id.clone());
        if traces.len() != pour.loads.len() {
            return Err(invalid("simulation route trace load shape does not match the instance"));
        }
        for (l, (load, traces)) in pour.loads.iter().zip(traces).enumerate() {
            keys.insert(LoadKey { pour: pour.id.clone(), load: load.id.clone() });
            if selected[p].as_ref().is_some_and(|picks| load.alternatives[picks[l]].batch < input.as_of) {
                return Err(invalid("simulation cannot start a selected historical trip without actual initial state"));
            }
            if traces.len() != load.alternatives.len() {
                return Err(invalid("simulation route trace alternative shape does not match the instance"));
            }
            for (trip, trace) in load.alternatives.iter().zip(traces) {
                if trace.ticket.is_some() {
                    return Err(invalid("timing-and-capacity simulation refuses forecast-qualified ticket evidence"));
                }
                if trace.route.trim().is_empty()
                    || trace.added_hold < Span::ZERO
                    || trace.arrived < trip.depart
                    || trace.arrived > trip.discharge
                    || trace.washed < trip.finish
                    || trace.back < trace.washed
                    || trip.returned < trace.back
                    || trace.arrived.max(*pour.window.start()).checked_add(trace.added_hold)? != trip.discharge
                {
                    return Err(invalid("simulation requires consistent nonnegative route trace chronology"));
                }
                for (later, earlier) in [
                    (trip.depart, trip.batch),
                    (trace.arrived, trip.depart),
                    (trip.finish, trip.discharge),
                    (trace.washed, trip.finish),
                    (trace.back, trace.washed),
                    (trip.returned, trace.back),
                ] {
                    later.since(earlier)?;
                }
            }
        }
    }
    for (key, delay) in &scenario.delays {
        if !keys.contains(key)
            || [delay.batching, delay.outbound, delay.unloading, delay.inbound].iter().any(|d| *d < Span::ZERO)
        {
            return Err(invalid("simulation delays require a known load and nonnegative durations"));
        }
    }
    let mut ids = BTreeSet::new();
    for outage in &scenario.outages {
        if outage.id.trim().is_empty()
            || !ids.insert(outage.id.clone())
            || !input.resources.contains_key(&outage.resource)
        {
            return Err(invalid("simulation outages require unique nonblank identities and registered resources"));
        }
    }
    let mut cancelled = BTreeSet::new();
    for cancellation in &scenario.cancellations {
        if !pours.contains(&cancellation.pour)
            || !cancelled.insert(cancellation.pour.clone())
            || cancellation.at < input.as_of
        {
            return Err(invalid("simulation cancellations require a known unique order and a nonhistorical time"));
        }
    }
    if scenario.desk_ranks.keys().any(|pour| !pours.contains(pour)) {
        return Err(invalid("simulation desk ranks require known order identities"));
    }
    Ok(())
}

impl<'a> Engine<'a> {
    fn new(
        expanded: &'a Expanded,
        selected: &Selection,
        scenario: &'a Scenario,
        tickets: Option<&'a tickets::TicketSet>,
        load_evidence: Option<&'a load_limits::EvidenceSet>,
        driver_evidence: Option<&'a drivers::EvidenceSet>,
    ) -> Result<Self> {
        validate(expanded, selected, scenario)?;
        if let Some(tickets) = tickets {
            self::tickets::validate(expanded, tickets)?;
        }
        if let Some(evidence) = load_evidence {
            load_limits::validate(expanded, evidence)?;
        }
        if let Some(evidence) = driver_evidence {
            drivers::validate(expanded, evidence, scenario.outages.len())?;
        }
        let input = &expanded.instance;
        let mut jobs = Vec::new();
        for (p, pour) in input.pours.iter().enumerate() {
            for (l, load) in pour.loads.iter().enumerate() {
                let key = LoadKey { pour: pour.id.clone(), load: load.id.clone() };
                let choice = selected[p].as_ref().map(|picks| picks[l]);
                let planned = choice.map(|c| load.alternatives[c].clone());
                let mut durations = Durations::default();
                let mut nominal_batch = 0;
                let mut nominal_outbound = 0;
                let mut nominal_inbound = 0;
                let mut truck_barrier = input.as_of;
                if let (Some(trip), Some(c)) = (&planned, choice) {
                    let trace = &expanded.traces[p][l][c];
                    let delay = scenario.delays.get(&key).copied().unwrap_or_default();
                    nominal_batch = duration(trip.depart, trip.batch, Span::ZERO)?;
                    nominal_outbound = duration(trace.arrived, trip.depart, Span::ZERO)?;
                    nominal_inbound = duration(trace.back, trace.washed, Span::ZERO)?;
                    durations = Durations {
                        batch: duration(trip.depart, trip.batch, delay.batching)?,
                        outbound: duration(trace.arrived, trip.depart, delay.outbound)?,
                        unloading: duration(trip.finish, trip.discharge, delay.unloading)?,
                        washout: duration(trace.washed, trip.finish, Span::ZERO)?,
                        inbound: duration(trace.back, trace.washed, delay.inbound)?,
                        turnaround: duration(trip.returned, trace.back, Span::ZERO)?,
                        hold: trace.added_hold.0,
                    };
                    // A retained load has no supplied future custody release. Never promise that a
                    // new trip will vacate a truck before a separate hard external commitment.
                    truck_barrier = input
                        .commitments
                        .iter()
                        .filter(|claim| claim.resource == trip.truck)
                        .map(|claim| *claim.window.end())
                        .fold(input.as_of, Time::max);
                }
                jobs.push(Job {
                    report: LoadReport {
                        key,
                        volume_yd3: load.volume_yd3,
                        status: if planned.is_some() { Status::Waiting } else { Status::Unselected },
                        reason: None,
                        actual: Actual::default(),
                        planned,
                    },
                    pour: p,
                    ordinal: l,
                    rank: scenario.desk_ranks.get(&pour.id).copied().unwrap_or(0),
                    previous: None,
                    turn: 0,
                    durations,
                    nominal_batch,
                    nominal_outbound,
                    nominal_inbound,
                    route: choice.map(|c| expanded.traces[p][l][c].route.clone()).unwrap_or_default(),
                    batch_completed: None,
                    return_started: None,
                    due: None,
                    site_ready: None,
                    truck_barrier,
                });
            }
        }
        jobs.sort_by(|a, b| (a.rank, &a.report.key).cmp(&(b.rank, &b.report.key)));
        let positions: BTreeMap<_, _> = jobs.iter().enumerate().map(|(i, j)| ((j.pour, j.ordinal), i)).collect();
        for job in &mut jobs {
            job.previous = job.ordinal.checked_sub(1).map(|l| positions[&(job.pour, l)]);
        }
        // A pump serves a pour's loads in order. If a truck or driver took its loads in any other order, two loads
        // could wait for each other. Planned pour starts rise along a pour, so this one order agrees with every pour,
        // and the first unfinished load in it never waits for a later one.
        let mut planned: Vec<_> = (0..jobs.len()).filter(|&i| jobs[i].report.planned.is_some()).collect();
        planned.sort_by_key(|&i| {
            let (job, trip) = (&jobs[i], jobs[i].report.planned.as_ref().expect("selected load"));
            (trip.discharge, trip.finish, job.rank, job.report.key.pour.clone(), job.ordinal)
        });
        for (turn, i) in planned.into_iter().enumerate() {
            jobs[i].turn = turn;
        }
        let mut validation_order: Vec<_> = (0..jobs.len()).collect();
        validation_order.sort_by(|&a, &b| {
            (jobs[a].rank, &jobs[a].report.key.pour, jobs[a].ordinal).cmp(&(
                jobs[b].rank,
                &jobs[b].report.key.pour,
                jobs[b].ordinal,
            ))
        });
        let mut reveals = Vec::new();
        for outage in &scenario.outages {
            for (at, class, kind) in [
                (*outage.window.end(), 0, EventKind::OutageEnded),
                ((*outage.window.start()).max(input.as_of), 1, EventKind::OutageStarted),
            ] {
                if *outage.window.end() <= input.as_of {
                    continue;
                }
                reveals.push(Reveal {
                    at,
                    class,
                    rank: 0,
                    identity: outage.id.clone(),
                    cancel: None,
                    event: Event {
                        at,
                        kind,
                        load: None,
                        resource: Some(outage.resource.clone()),
                        detail: Some(outage.id.clone()),
                    },
                });
            }
        }
        for cancellation in &scenario.cancellations {
            let p = input.pours.iter().position(|pour| pour.id == cancellation.pour).expect("validated order");
            reveals.push(Reveal {
                at: cancellation.at,
                class: 1,
                rank: scenario.desk_ranks.get(&cancellation.pour).copied().unwrap_or(0),
                identity: cancellation.pour.clone(),
                cancel: Some(p),
                event: Event {
                    at: cancellation.at,
                    kind: EventKind::OrderCancelled,
                    load: None,
                    resource: None,
                    detail: Some(cancellation.pour.clone()),
                },
            });
        }
        reveals.sort_by(|a, b| {
            (a.at, a.class, a.rank, &a.identity, a.cancel.is_some()).cmp(&(
                b.at,
                b.class,
                b.rank,
                &b.identity,
                b.cancel.is_some(),
            ))
        });
        Ok(Self {
            expanded,
            scenario,
            tickets,
            checks: Vec::new(),
            load_evidence,
            load_checks: Vec::new(),
            driver_evidence,
            driver_checks: Vec::new(),
            jobs,
            validation_order,
            reveals,
            next_reveal: 0,
            cancelled: BTreeSet::new(),
            events: Vec::new(),
            now: input.as_of,
            work: 0,
            stopped: None,
        })
    }

    fn charge(&mut self, units: usize) -> bool {
        if self.stopped.is_some() {
            return false;
        }
        if self.scenario.max_work - self.work < units {
            self.stopped = Some(Stop::WorkLimit);
            return false;
        }
        self.work += units;
        true
    }

    fn emit(&mut self, event: Event) -> bool {
        if self.stopped.is_some() {
            return false;
        }
        if self.events.len() == self.scenario.max_events {
            self.stopped = Some(Stop::EventLimit);
            return false;
        }
        self.events.push(event);
        true
    }

    fn load_event(&mut self, i: usize, kind: EventKind, resource: Option<String>, reason: Option<HoldReason>) -> bool {
        self.emit(Event {
            at: self.now,
            kind,
            load: Some(self.jobs[i].report.key.clone()),
            resource,
            detail: reason.map(|r| reason_name(r).to_owned()),
        })
    }

    fn truck(&self, i: usize) -> &str {
        &self.jobs[i].report.planned.as_ref().expect("selected load").truck
    }

    fn plant(&self, i: usize) -> &str {
        &self.jobs[i].report.planned.as_ref().expect("selected load").plant
    }

    fn pump(&self, i: usize) -> &str {
        &self.expanded.instance.pours[self.jobs[i].pour].pump
    }

    fn closed(&self, resource: &str) -> bool {
        self.scenario.outages.iter().any(|o| o.resource == resource && o.window.contains(&self.now))
    }

    // Exact service completion under the supplied calendar. This schedules a future event; it
    // does not record completion, expose an observation, or promote any ticket forecast to fact.
    fn due(&mut self, i: usize, status: Status, start: Time, duration: i64) -> Result<Option<Time>> {
        if !self.charge(1 + self.scenario.outages.len()) {
            return Ok(None);
        }
        if duration == 0 {
            return Ok(Some(start));
        }
        let truck = self.truck(i);
        let extra = match status {
            Status::Batching => Some(self.plant(i)),
            Status::Discharging => Some(self.pump(i)),
            _ => None,
        };
        let mut windows: Vec<_> = self
            .scenario
            .outages
            .iter()
            .filter(|o| o.resource == truck || extra.is_some_and(|r| o.resource == r))
            .map(|o| (*o.window.start(), *o.window.end()))
            .collect();
        windows.sort_unstable();
        let mut cursor = start;
        let mut remaining = duration;
        for (begin, end) in windows {
            if end <= cursor {
                continue;
            }
            if begin > cursor {
                let available = i128::from(begin.0) - i128::from(cursor.0);
                if available >= i128::from(remaining) {
                    return cursor.checked_add(Span(remaining)).map(Some);
                }
                remaining -= i64::try_from(available).expect("less than the positive remaining span");
            }
            cursor = cursor.max(end);
        }
        cursor.checked_add(Span(remaining)).map(Some)
    }

    fn fits(&mut self, resource: &str, start: Time, end: Time) -> bool {
        if !self.charge(1 + self.jobs.len() + self.expanded.instance.commitments.len() + self.scenario.outages.len()) {
            return false;
        }
        if self.closed(resource) {
            return false;
        }
        let (_, capacity) = self.expanded.instance.resources[resource];
        let mut boundaries = BTreeMap::<Time, i128>::new();
        boundaries.insert(start, 1);
        boundaries.insert(end, -1);
        let mut add = |from: Time, to: Time, slots: u64| {
            let from = from.max(start);
            let to = to.min(end);
            if from < to {
                *boundaries.entry(from).or_default() += i128::from(slots);
                *boundaries.entry(to).or_default() -= i128::from(slots);
            }
        };
        for claim in &self.expanded.instance.commitments {
            if claim.resource == resource {
                add(*claim.window.start(), *claim.window.end(), claim.slots);
            }
        }
        for (i, job) in self.jobs.iter().enumerate() {
            match job.report.status {
                Status::Batching if self.plant(i) == resource => add(self.now, job.due.expect("batch event"), 1),
                Status::Discharging if self.pump(i) == resource => add(self.now, job.due.expect("discharge event"), 1),
                _ => {}
            }
        }
        let mut occupied = 0;
        for delta in boundaries.values() {
            occupied += delta;
            if occupied > i128::from(capacity) {
                return false;
            }
        }
        true
    }

    fn complete_one(&mut self, i: usize) -> Result<bool> {
        if !self.charge(1) {
            return Ok(false);
        }
        if self.jobs[i].due != Some(self.now) {
            return Ok(false);
        }
        let status = self.jobs[i].report.status;
        let d = self.jobs[i].durations;
        let cancelled_batch = status == Status::Batching && self.jobs[i].report.reason.is_some();
        let (next, duration, kind) = match status {
            Status::Batching if self.tickets.is_some() => (Status::AwaitingRelease, 0, EventKind::BatchCompleted),
            Status::Batching if cancelled_batch => (Status::Turnaround, d.turnaround, EventKind::Returned),
            Status::Batching => (Status::Outbound, d.outbound, EventKind::Departed),
            Status::AwaitingRelease if self.jobs[i].report.reason.is_some() => {
                (Status::Turnaround, d.turnaround, EventKind::Returned)
            }
            Status::Outbound => (Status::AtSite, 0, EventKind::Arrived),
            Status::Discharging => (Status::Washout, d.washout, EventKind::Discharged),
            Status::Washout if self.driver_evidence.is_some() => (Status::AwaitingReturn, 0, EventKind::Washed),
            Status::Washout => (Status::Inbound, d.inbound, EventKind::Washed),
            Status::Inbound => (Status::Turnaround, d.turnaround, EventKind::Returned),
            Status::Turnaround if self.jobs[i].report.actual.finish.is_some() => {
                (Status::Delivered, 0, EventKind::Ready)
            }
            Status::Turnaround => (Status::Retained, 0, EventKind::Retained),
            _ => return Err(invalid("simulation internal completion has no active physical phase")),
        };
        let due = if matches!(
            next,
            Status::AwaitingRelease | Status::AwaitingReturn | Status::AtSite | Status::Delivered | Status::Retained
        ) {
            None
        } else {
            let Some(due) = self.due(i, next, self.now, duration)? else {
                return Ok(false);
            };
            Some(due)
        };
        let site_ready = if next == Status::AtSite {
            let opening = *self.expanded.instance.pours[self.jobs[i].pour].window.start();
            Some(self.now.max(opening).checked_add(Span(d.hold))?)
        } else {
            None
        };
        let resource = match status {
            Status::Batching => Some(self.plant(i).to_owned()),
            Status::Discharging => Some(self.pump(i).to_owned()),
            _ => Some(self.truck(i).to_owned()),
        };
        if !self.load_event(i, kind, resource, self.jobs[i].report.reason) {
            return Ok(false);
        }
        let job = &mut self.jobs[i];
        match status {
            Status::Batching if next == Status::AwaitingRelease => job.batch_completed = Some(self.now),
            Status::Batching if cancelled_batch => job.report.actual.back = Some(self.now),
            Status::Batching => job.report.actual.depart = Some(self.now),
            Status::AwaitingRelease => job.report.actual.back = Some(self.now),
            Status::Outbound => job.report.actual.arrived = Some(self.now),
            Status::Discharging => job.report.actual.finish = Some(self.now),
            Status::Washout => {
                job.report.actual.washed = Some(self.now);
                if next == Status::Inbound {
                    job.return_started = Some(self.now);
                }
            }
            Status::Inbound => job.report.actual.back = Some(self.now),
            Status::Turnaround if next == Status::Delivered => job.report.actual.ready = Some(self.now),
            _ => {}
        }
        job.report.status = next;
        job.due = due;
        job.site_ready = site_ready;
        Ok(true)
    }

    fn completions(&mut self) -> Result<()> {
        // Zero-duration travel, washout and turnaround produce causal successors at this same tick.
        loop {
            let mut progressed = false;
            for i in 0..self.jobs.len() {
                progressed |= self.complete_one(i)?;
                if self.stopped.is_some() {
                    return Ok(());
                }
            }
            if !progressed {
                return Ok(());
            }
        }
    }

    fn reveals(&mut self) {
        while self.next_reveal < self.reveals.len() && self.reveals[self.next_reveal].at == self.now {
            if !self.charge(1) {
                return;
            }
            let reveal = self.reveals[self.next_reveal].clone();
            if !self.emit(reveal.event) {
                return;
            }
            if let Some(p) = reveal.cancel {
                self.cancelled.insert(p);
                for job in &mut self.jobs {
                    if job.pour == p
                        && matches!(
                            job.report.status,
                            Status::Batching | Status::AwaitingRelease | Status::Outbound | Status::AtSite
                        )
                    {
                        job.report.reason = Some(HoldReason::Cancelled);
                    }
                }
            }
            self.next_reveal += 1;
        }
    }

    fn predecessor_failed(&self, i: usize) -> bool {
        let mut previous = self.jobs[i].previous;
        while let Some(index) = previous {
            let previous_job = &self.jobs[index];
            let report = &previous_job.report;
            if report.actual.finish.is_none()
                && (report.reason.is_some()
                    || matches!(report.status, Status::Held | Status::Cancelled | Status::Retained))
            {
                return true;
            }
            // Preserve legacy timing-only work and behavior. Ticket gates can fail while an
            // intervening successor is already outbound; the whole original prefix must then
            // prevent a later unbatched suffix from acquiring custody in this same tick.
            if self.tickets.is_none() {
                return false;
            }
            previous = previous_job.previous;
        }
        false
    }

    fn hold(&mut self, i: usize, reason: HoldReason) -> Result<()> {
        let at_site = self.jobs[i].report.status == Status::AtSite;
        let at_plant = self.jobs[i].report.status == Status::AwaitingRelease;
        let due = if at_site && self.driver_evidence.is_none() {
            let Some(due) = self.due(i, Status::Inbound, self.now, self.jobs[i].durations.inbound)? else {
                return Ok(());
            };
            Some(due)
        } else if at_plant {
            Some(self.now)
        } else {
            None
        };
        let kind = if !at_site && !at_plant && reason == HoldReason::Cancelled {
            EventKind::Cancelled
        } else {
            EventKind::Held
        };
        let resource = (at_site || at_plant).then(|| self.truck(i).to_owned());
        if !self.load_event(i, kind, resource, Some(reason)) {
            return Ok(());
        }
        let job = &mut self.jobs[i];
        job.report.reason = Some(reason);
        job.report.status = if at_site && self.driver_evidence.is_some() {
            Status::AwaitingReturn
        } else if at_site {
            job.return_started = Some(self.now);
            Status::Inbound
        } else if at_plant {
            Status::AwaitingRelease
        } else if reason == HoldReason::Cancelled {
            Status::Cancelled
        } else {
            Status::Held
        };
        job.due = due;
        Ok(())
    }

    fn earliest_finish(&mut self, i: usize) -> Result<Option<Time>> {
        let job = &self.jobs[i];
        let durations = job.durations;
        let pour = &self.expanded.instance.pours[job.pour];
        let opening = *pour.window.start();
        let earliest = if job.report.status == Status::Waiting {
            let start =
                self.now.max(job.truck_barrier).max(job.report.planned.as_ref().expect("selected waiting load").batch);
            let Some(depart) = self.due(i, Status::Batching, start, durations.batch)? else {
                return Ok(None);
            };
            let Some(arrive) = self.due(i, Status::Outbound, depart, durations.outbound)? else {
                return Ok(None);
            };
            arrive.max(opening).checked_add(Span(durations.hold))?
        } else if job.report.status == Status::AwaitingRelease {
            let Some(arrive) = self.due(i, Status::Outbound, self.now, durations.outbound)? else {
                return Ok(None);
            };
            arrive.max(opening).checked_add(Span(durations.hold))?
        } else {
            self.now.max(job.site_ready.expect("arrived load has a site-ready clock"))
        };
        self.due(i, Status::Discharging, earliest, durations.unloading)
    }

    fn validate_pending(&mut self) -> Result<()> {
        // Walk sequence order as well as stable acquisition order so a held predecessor propagates
        // through the entire suffix before any new batch can start in this tick.
        for position in 0..self.validation_order.len() {
            let i = self.validation_order[position];
            if !self.charge(1) {
                return Ok(());
            }
            let status = self.jobs[i].report.status;
            if !matches!(status, Status::Waiting | Status::AwaitingRelease | Status::AtSite) {
                continue;
            }
            if self.tickets.is_some() && !self.charge(self.jobs.len()) {
                return Ok(());
            }
            let p = self.jobs[i].pour;
            let close = *self.expanded.instance.pours[p].window.end();
            let mut reason = if self.cancelled.contains(&p) {
                Some(HoldReason::Cancelled)
            } else if self.predecessor_failed(i) {
                Some(HoldReason::PredecessorUndelivered)
            } else if self.now >= close {
                Some(if status == Status::Waiting && self.jobs[i].truck_barrier >= close {
                    HoldReason::ExternalCommitment
                } else {
                    HoldReason::WindowClosed
                })
            } else if let Some(previous) = self.jobs[i].previous {
                let gap = self.jobs[previous]
                    .report
                    .actual
                    .finish
                    .map(|finish| i128::from(self.now.0) - i128::from(finish.0));
                if gap
                    .zip(self.expanded.instance.pours[p].max_gap_us)
                    .is_some_and(|(gap, limit)| gap > i128::from(limit))
                {
                    Some(HoldReason::ContinuityLost)
                } else {
                    None
                }
            } else {
                None
            };
            if reason.is_none() {
                let Some(finish) = self.earliest_finish(i)? else {
                    return Ok(());
                };
                if finish > close {
                    reason = Some(if status == Status::Waiting && self.jobs[i].truck_barrier >= close {
                        HoldReason::ExternalCommitment
                    } else {
                        HoldReason::WindowClosed
                    });
                }
            }
            if let Some(reason) = reason {
                self.hold(i, reason)?;
            }
            if self.stopped.is_some() {
                return Ok(());
            }
        }
        Ok(())
    }

    fn acquire_batch(&mut self, i: usize) -> Result<()> {
        let trip = self.jobs[i].report.planned.as_ref().expect("selected waiting load");
        if self.now < trip.batch || self.now < self.jobs[i].truck_barrier {
            return Ok(());
        }
        let truck = trip.truck.clone();
        let plant = trip.plant.clone();
        let turn = self.jobs[i].turn;
        if !self.charge(self.jobs.len() + self.scenario.outages.len() + 1) {
            return Ok(());
        }
        if self.closed(&truck)
            || self
                .jobs
                .iter()
                .any(|job| comes_before(job, turn) && job.report.planned.as_ref().is_some_and(|t| t.truck == truck))
        {
            return Ok(());
        }
        if let Some(evidence) = self.driver_evidence {
            if !self.charge(self.jobs.len() * 16 + 1) {
                return Ok(());
            }
            if drivers::busy(evidence, &self.jobs[i], &self.jobs) {
                return Ok(());
            }
        }
        let Some(due) = self.due(i, Status::Batching, self.now, self.jobs[i].durations.batch)? else {
            return Ok(());
        };
        if !self.fits(&plant, self.now, due) {
            return Ok(());
        }
        let driver_check = if self.driver_evidence.is_some() {
            let depart = self.now.checked_add(Span(self.jobs[i].nominal_batch))?;
            let arrived = depart.checked_add(Span(self.jobs[i].nominal_outbound))?;
            let Some(check) = self.driver_check(i, drivers::Stage::Batch, depart, arrived) else {
                return Ok(());
            };
            if !check.admitted {
                self.refuse_driver(i, check);
                return Ok(());
            }
            Some(check)
        } else {
            None
        };
        if !self.load_event(i, EventKind::BatchStarted, Some(plant), None) {
            return Ok(());
        }
        if let Some(check) = driver_check {
            self.driver_checks.push(check);
        }
        let job = &mut self.jobs[i];
        job.report.status = Status::Batching;
        job.report.actual.batch = Some(self.now);
        job.due = Some(due);
        Ok(())
    }

    fn acquire_pump(&mut self, i: usize) -> Result<()> {
        if self.jobs[i].site_ready.is_none_or(|ready| ready > self.now) {
            return Ok(());
        }
        if self.jobs[i].previous.is_some_and(|previous| self.jobs[previous].report.actual.finish.is_none()) {
            return Ok(());
        }
        let Some(due) = self.due(i, Status::Discharging, self.now, self.jobs[i].durations.unloading)? else {
            return Ok(());
        };
        let pump = self.pump(i).to_owned();
        if self.closed(self.truck(i)) || !self.fits(&pump, self.now, due) {
            return Ok(());
        }
        let check = if let Some(tickets) = self.tickets {
            if !self.charge(1) {
                return Ok(());
            }
            let job = &self.jobs[i];
            Some(self::tickets::discharge(
                &tickets[&job.report.key],
                job.report.key.clone(),
                &job.report.actual,
                self.now,
                self.events.len(),
            ))
        } else {
            None
        };
        if check.as_ref().is_some_and(|check| check.result.is_err()) {
            return self.refuse_ticket(i, HoldReason::DischargeRefused, check.expect("failed check"));
        }
        if !self.load_event(i, EventKind::DischargeStarted, Some(pump), None) {
            return Ok(());
        }
        if let Some(check) = check {
            self.checks.push(check);
        }
        let job = &mut self.jobs[i];
        job.report.status = Status::Discharging;
        job.report.actual.discharge = Some(self.now);
        job.due = Some(due);
        Ok(())
    }

    fn refuse_ticket(&mut self, i: usize, reason: HoldReason, check: tickets::Check) -> Result<()> {
        let event_index = self.events.len();
        self.hold(i, reason)?;
        // A proof is committed only if its Held event survived both work and event budgets.
        if self.events.len() > event_index {
            self.checks.push(check);
        }
        Ok(())
    }

    fn driver_check(
        &mut self,
        i: usize,
        stage: drivers::Stage,
        predicted_start: Time,
        predicted_end: Time,
    ) -> Option<drivers::Check> {
        let evidence = self.driver_evidence.expect("driver-qualified action");
        if !self.charge(drivers::work(evidence, &self.jobs[i].report.key, self.scenario.outages.len())) {
            return None;
        }
        Some(drivers::check(
            evidence,
            &self.jobs,
            &self.scenario.outages,
            drivers::Request {
                job: &self.jobs[i],
                stage,
                at: self.now,
                predicted_start,
                predicted_end,
                event_index: self.events.len(),
            },
        ))
    }

    fn refuse_driver(&mut self, i: usize, check: drivers::Check) {
        let batched = self.jobs[i].report.actual.batch.is_some();
        let resource = batched.then(|| self.truck(i).to_owned());
        if !self.load_event(i, EventKind::Held, resource, Some(HoldReason::DriverRefused)) {
            return;
        }
        self.driver_checks.push(check);
        let job = &mut self.jobs[i];
        job.report.reason = Some(HoldReason::DriverRefused);
        job.report.status = if batched { Status::DriverHeld } else { Status::Held };
        job.due = None;
    }

    fn acquire_release(&mut self, i: usize) -> Result<()> {
        if self.jobs[i].report.reason.is_some() || self.jobs[i].due.is_some() {
            return Ok(());
        }
        if !self.charge(1 + self.scenario.outages.len()) {
            return Ok(());
        }
        if self.closed(self.truck(i)) {
            return Ok(());
        }
        let job = &self.jobs[i];
        let tickets = self.tickets.expect("only ticketed batches await release");
        let arrived = self.now.checked_add(Span(job.nominal_outbound))?;
        let opening = *self.expanded.instance.pours[job.pour].window.start();
        let discharge = arrived.max(opening).checked_add(Span(job.durations.hold))?;
        let check = self::tickets::release(
            &tickets[&job.report.key],
            job.report.key.clone(),
            job.report.actual.batch.expect("completed batch"),
            self.now,
            arrived,
            discharge,
            self.events.len(),
        )?;
        let load_check = if let Some(evidence) = self.load_evidence {
            let work = load_limits::work(evidence, &job.report.key, &job.route);
            if !self.charge(work) {
                return Ok(());
            }
            let job = &self.jobs[i];
            Some(load_limits::check(
                evidence,
                load_limits::Release {
                    load: &job.report.key,
                    truck: self.truck(i),
                    route: &job.route,
                    volume_yd3: job.report.volume_yd3,
                    at: self.now,
                    batch_completed: job.batch_completed.expect("actual completed batch event"),
                    predicted_arrival: arrived,
                    event_index: self.events.len(),
                },
            ))
        } else {
            None
        };
        let driver_check = if self.driver_evidence.is_some() {
            let Some(check) = self.driver_check(i, drivers::Stage::Release, self.now, arrived) else {
                return Ok(());
            };
            Some(check)
        } else {
            None
        };
        if check.result.is_err()
            || load_check.as_ref().is_some_and(|check| !check.admitted)
            || driver_check.as_ref().is_some_and(|check| !check.admitted)
        {
            let event_index = self.events.len();
            self.refuse_ticket(i, HoldReason::ReleaseRefused, check)?;
            if self.events.len() > event_index
                && let Some(load_check) = load_check
            {
                self.load_checks.push(load_check);
            }
            if self.events.len() > event_index
                && let Some(driver_check) = driver_check
            {
                self.driver_checks.push(driver_check);
            }
            return Ok(());
        }
        let Some(due) = self.due(i, Status::Outbound, self.now, self.jobs[i].durations.outbound)? else {
            return Ok(());
        };
        if !self.load_event(i, EventKind::Departed, Some(self.truck(i).to_owned()), None) {
            return Ok(());
        }
        self.checks.push(check);
        if let Some(load_check) = load_check {
            self.load_checks.push(load_check);
        }
        if let Some(driver_check) = driver_check {
            self.driver_checks.push(driver_check);
        }
        let job = &mut self.jobs[i];
        job.report.status = Status::Outbound;
        job.report.actual.depart = Some(self.now);
        job.due = Some(due);
        Ok(())
    }

    fn acquire_return(&mut self, i: usize) -> Result<()> {
        if !self.charge(1 + self.scenario.outages.len()) || self.closed(self.truck(i)) {
            return Ok(());
        }
        let predicted_end = self.now.checked_add(Span(self.jobs[i].nominal_inbound))?;
        let Some(check) = self.driver_check(i, drivers::Stage::Return, self.now, predicted_end) else {
            return Ok(());
        };
        if !check.admitted {
            self.refuse_driver(i, check);
            return Ok(());
        }
        let Some(due) = self.due(i, Status::Inbound, self.now, self.jobs[i].durations.inbound)? else {
            return Ok(());
        };
        if !self.load_event(i, EventKind::ReturnStarted, Some(self.truck(i).to_owned()), self.jobs[i].report.reason) {
            return Ok(());
        }
        self.driver_checks.push(check);
        let job = &mut self.jobs[i];
        job.return_started = Some(self.now);
        job.report.status = Status::Inbound;
        job.due = Some(due);
        Ok(())
    }

    fn acquisitions(&mut self) -> Result<()> {
        for position in 0..self.jobs.len() {
            // Ticket failures can arise during acquisitions. Respect original load sequence so
            // failure propagates before any suffix load acquires new resources in this pass.
            let i = if self.tickets.is_some() { self.validation_order[position] } else { position };
            if !self.charge(1) {
                return Ok(());
            }
            if self.tickets.is_some()
                && matches!(self.jobs[i].report.status, Status::Waiting | Status::AwaitingRelease | Status::AtSite)
            {
                if !self.charge(self.jobs.len()) {
                    return Ok(());
                }
                if self.predecessor_failed(i) {
                    self.hold(i, HoldReason::PredecessorUndelivered)?;
                    if self.stopped.is_some() {
                        return Ok(());
                    }
                    continue;
                }
            }
            match self.jobs[i].report.status {
                Status::Waiting => self.acquire_batch(i)?,
                Status::AwaitingRelease => self.acquire_release(i)?,
                Status::AtSite => self.acquire_pump(i)?,
                Status::AwaitingReturn => self.acquire_return(i)?,
                _ => {}
            }
            if self.stopped.is_some() {
                return Ok(());
            }
        }
        Ok(())
    }

    fn next_tick(&mut self) -> Option<Time> {
        if !self.charge(1 + self.jobs.len() * 4 + self.expanded.instance.commitments.len() * 2) {
            return None;
        }
        let mut next = self.reveals.get(self.next_reveal).map(|r| r.at);
        let mut add = |at: Time| {
            if at > self.now {
                next = Some(next.map_or(at, |old| old.min(at)));
            }
        };
        for job in &self.jobs {
            if let Some(due) = job.due {
                if due == self.now {
                    return Some(self.now);
                }
                add(due);
            }
            if job.report.status == Status::Waiting {
                add(job.report.planned.as_ref().expect("selected waiting load").batch);
                add(job.truck_barrier);
            }
            if job.report.status == Status::AtSite
                && let Some(ready) = job.site_ready
            {
                add(ready);
            }
            if matches!(job.report.status, Status::Waiting | Status::AwaitingRelease | Status::AtSite) {
                let pour = &self.expanded.instance.pours[job.pour];
                add(*pour.window.end());
                if let Some(previous) = job.previous
                    && let (Some(finish), Some(gap)) = (self.jobs[previous].report.actual.finish, pour.max_gap_us)
                    && let Ok(at) = i64::try_from(i128::from(finish.0) + i128::from(gap) + 1)
                {
                    add(Time(at));
                }
            }
        }
        for claim in &self.expanded.instance.commitments {
            add(*claim.window.start());
            add(*claim.window.end());
        }
        next
    }

    fn run(mut self) -> Result<drivers::Report> {
        let stop = loop {
            self.completions()?;
            if let Some(stop) = self.stopped {
                break stop;
            }
            self.reveals();
            if let Some(stop) = self.stopped {
                break stop;
            }
            self.validate_pending()?;
            if let Some(stop) = self.stopped {
                break stop;
            }
            // A held site load can have a zero-length return/turnaround. Drain those completions
            // before any newly freed capacity is considered for another action.
            self.completions()?;
            if let Some(stop) = self.stopped {
                break stop;
            }
            self.acquisitions()?;
            if let Some(stop) = self.stopped {
                break stop;
            }
            if self.jobs.iter().all(|job| terminal(job.report.status)) {
                break Stop::Complete;
            }
            let next = self.next_tick();
            if let Some(stop) = self.stopped {
                break stop;
            }
            match next {
                Some(at) if at <= self.scenario.until => self.now = at,
                Some(_) => {
                    self.now = self.scenario.until;
                    break Stop::Horizon;
                }
                None => break Stop::Blocked,
            }
        };
        let driver_states = self
            .driver_evidence
            .map_or_else(Vec::new, |evidence| drivers::states(evidence, &self.jobs, &self.scenario.outages, self.now));
        let mut report = Report {
            as_of: self.expanded.instance.as_of,
            until: self.scenario.until,
            stopped_at: self.now,
            stop,
            events: self.events,
            loads: self.jobs.into_iter().map(|job| job.report).collect(),
            requested_yd3: 0,
            selected_yd3: 0,
            delivered_yd3: 0,
            retained_yd3: 0,
            unbatched_yd3: 0,
            work: self.work,
        };
        for load in &report.loads {
            let volume = u128::from(load.volume_yd3);
            report.requested_yd3 += volume;
            if load.planned.is_some() {
                report.selected_yd3 += volume;
            }
            if load.actual.finish.is_some() {
                report.delivered_yd3 += volume;
            } else if load.actual.batch.is_some() {
                report.retained_yd3 += volume;
            } else {
                report.unbatched_yd3 += volume;
            }
        }
        Ok(drivers::Report {
            load_qualified: load_limits::Report {
                ticketed: tickets::Report { physical: report, checks: self.checks },
                checks: self.load_checks,
            },
            checks: self.driver_checks,
            drivers: driver_states,
        })
    }
}

/// Execute a physically verified finite selection under explicit supplied timing/capacity assumptions.
///
/// Qualified ticket traces refuse: forecast evidence is not an actual release/discharge check. No
/// ticket, legal-load, HOS, chemistry or authority claim follows from this timing-only execution.
/// Outage calendars are fully supplied simulation inputs, not a sealed policy observation interface.
/// External truck commitments are conservatively honored through their latest end before batching.
/// Returned undelivered material remains in truck custody; no implicit cleanup or disposal exists.
pub fn simulate(expanded: &Expanded, selected: &Selection, scenario: &Scenario) -> Result<Report> {
    Ok(Engine::new(expanded, selected, scenario, None, None, None)?.run()?.load_qualified.ticketed.physical)
}

/// Execute with explicit start-assessed discharge terms at actual release and pump admission.
///
/// Missing or malformed ticket inputs refuse before execution. Fresh first contact binds to the
/// actual batch start; an observed contact remains unchanged. Release predicts only the selected
/// nominal remaining route, customer opening and selected site hold with separate turn forecasts.
/// Actual delays, outages, queues and stage observations are assessed again at discharge start.
/// Failed admissions emit Held and retain material/truck custody through physical return. Checks
/// appear only with their owning committed physical event; bounded prefixes create no future fact.
/// This supplied-Sim checker does not confer live release authority, HOS or legal-load qualification.
pub fn simulate_with_tickets(
    expanded: &Expanded,
    selected: &Selection,
    scenario: &Scenario,
    tickets: &tickets::TicketSet,
) -> Result<tickets::Report> {
    Ok(Engine::new(expanded, selected, scenario, Some(tickets), None, None)?.run()?.load_qualified.ticketed)
}

/// Execute ticketed routes with independent measured-load admission at actual departure.
///
/// Supplied observation availability, selected truck/route/volume, unchanged audit decision context,
/// and permit coverage of the nominal outbound journey must all pass. No future realized duration
/// enters the release prediction. Refusals preserve material custody at the plant; each check is
/// emitted only with its owning physical event. Missing evidence fails closed at attempted release.
/// This remains supplied Sim data, without authenticated sources, driver HOS or operational authority.
pub fn simulate_with_load_limits(
    expanded: &Expanded,
    selected: &Selection,
    scenario: &Scenario,
    tickets: &tickets::TicketSet,
    evidence: &load_limits::EvidenceSet,
) -> Result<load_limits::Report> {
    Ok(Engine::new(expanded, selected, scenario, Some(tickets), Some(evidence), None)?.run()?.load_qualified)
}

/// Execute with independent driver acquisition, actual duty prefixes and next-driving HOS gates.
///
/// Initial histories end at the dispatch decision. Staffed gaps are on-duty, never invented rest;
/// actual driving and elapsed truck outages reconstruct the observed prefix. Only nominal next-leg
/// driving is forecast at batching, release and return. Unknown future short-haul return/release
/// declarations cannot waive ordinary rules. Drivers remain occupied with retained trucks, and a
/// refused return strands the truck at its actual location without fabricating Returned or Ready.
/// Ticket and load checks remain independent. Every driver check belongs to a committed event;
/// this supplied-Sim calculation does not authenticate records or authorize real dispatch.
pub fn simulate_with_drivers(
    expanded: &Expanded,
    selected: &Selection,
    scenario: &Scenario,
    tickets: &tickets::TicketSet,
    load_evidence: &load_limits::EvidenceSet,
    driver_evidence: &drivers::EvidenceSet,
) -> Result<drivers::Report> {
    Engine::new(expanded, selected, scenario, Some(tickets), Some(load_evidence), Some(driver_evidence))?.run()
}
