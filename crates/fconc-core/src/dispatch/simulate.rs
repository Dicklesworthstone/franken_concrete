//! Deterministic event-driven execution of supplied finite timing/capacity scenarios.
//!
//! A plan is tentative until this engine records its batch acquisition. At a shared tick, completed
//! resource phases release first, all reveals apply in transcript order, the controller revalidates,
//! then remaining actions acquire. The event transcript is never made available to the planner ahead
//! of its reveal time. These are supplied Sim timetables, not measured travel or operating authority.

use super::replan::{self, LoadKey};
use super::{Commitment, Instance, Pour, Time, Trip, invalid};
use crate::time::Span;
use crate::units::Result;
use std::collections::{BTreeMap, BTreeSet};

/// Hard ceiling on emitted records, including reveals and controller decisions.
pub const MAX_RECORDS: usize = 16_384;
/// Hard ceiling on controller decisions in one bounded day.
pub const MAX_DECISIONS: usize = 64;
/// Hard ceiling on supplied reveal records, before grouping equal times.
pub const MAX_EVENTS: usize = 256;

/// Separate bounds on trace storage and bounded controller invocations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// Maximum trace records; a tick is committed only when every record fits.
    pub max_records: usize,
    /// Maximum controller decisions; shared-time reveals use one decision.
    pub max_decisions: usize,
}

impl Default for Budget {
    fn default() -> Self {
        Self { max_records: MAX_RECORDS, max_decisions: MAX_DECISIONS }
    }
}

/// Newly known information, applied without rewriting acquired trip histories.
#[derive(Clone)]
pub enum Change {
    /// Append a newly revealed order at the end of the stable priority sequence.
    ReleaseOrder(Pour),
    /// Withdraw all not-yet-acquired loads of this known order. Acquired trips retain their timetable.
    CancelUnstarted {
        /// Existing order identity, retained in every subsequent decision.
        pour: String,
    },
    /// Add known external occupancy. Its interval cannot begin before its reveal time.
    BlockResource(Commitment),
}

/// One uniquely identified reveal in the caller's nondecreasing-time transcript.
#[derive(Clone)]
pub struct Event {
    /// Nonblank unique identity; retries cannot silently apply a reveal twice.
    pub id: String,
    /// First time at which the controller may use this information.
    pub at: Time,
    /// The newly available information.
    pub change: Change,
}

/// One finite supplied day, independent of wall time and any external effect.
#[derive(Clone)]
pub struct Scenario {
    /// Already known orders, calendars and finite alternatives at the starting clock.
    pub initial: Instance,
    /// Inclusive stopping clock. A batch acquired exactly here remains in flight in the result.
    pub until: Time,
    /// Reveals ordered by nondecreasing time; input order breaks ties within a shared tick.
    pub events: Vec<Event>,
    /// Deterministic work/storage limits, never wall-clock timeouts.
    pub budget: Budget,
}

/// Why execution stopped at a completed atomic tick boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Every event through the requested clock was processed; this does not mean every order was served.
    Complete,
    /// The next complete tick would exceed the trace-record budget.
    RecordBudget,
    /// The next tick requires a controller decision beyond the decision budget.
    DecisionBudget,
}

/// Physical phase of a load that the engine actually acquired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Truck and plant bay are occupied by batching.
    Batching,
    /// Plant bay is released; the supplied trip is travelling or waiting for its discharge time.
    Released,
    /// Pump and truck are occupied by discharge.
    Discharging,
    /// Discharge is finished; the truck remains occupied through its supplied return.
    Returning,
    /// Truck has returned. The acquisition and original batch clock remain in history.
    Returned,
}

/// An acquired immutable trip, sampled at the report's committed clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Execution {
    /// Order identity.
    pub pour: String,
    /// Load identity within the order.
    pub load: String,
    /// Original pump identity.
    pub pump: String,
    /// Whole supplied cubic yards.
    pub volume_yd3: u64,
    /// Exact acquired alternative and its immutable chronology.
    pub trip: Trip,
    /// Last physical phase reached.
    pub phase: Phase,
    /// Elapsed time since the original batch acquisition; never reset by a replan or cancellation.
    pub age: Span,
}

/// A trace transition. Load identities refer to the separate immutable execution inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordKind {
    /// The plant bay was released by an acquired load.
    Departed {
        /// Order identity.
        pour: String,
        /// Load identity.
        load: String,
    },
    /// Discharge completed and the pump was released.
    DischargeFinished {
        /// Order identity.
        pour: String,
        /// Load identity.
        load: String,
    },
    /// The truck returned and became available.
    Returned {
        /// Order identity.
        pour: String,
        /// Load identity.
        load: String,
    },
    /// An external reveal was applied, before any acquisition at this tick.
    Revealed {
        /// Original reveal identity.
        event: String,
    },
    /// The complete current instance was revalidated and replanned once.
    Replanned {
        /// Zero-based index in the report's decision list.
        decision: usize,
    },
    /// The engine acquired a selected plant bay and truck for this immutable load.
    BatchStarted {
        /// Order identity.
        pour: String,
        /// Load identity.
        load: String,
        /// Original chosen alternative identity.
        alternative: String,
    },
    /// An already acquired load began its supplied discharge phase.
    DischargeStarted {
        /// Order identity.
        pour: String,
        /// Load identity.
        load: String,
    },
}

/// One transition in the deterministic event tape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// Exact virtual clock.
    pub at: Time,
    /// Typed transition, ordered by phase and then the stable order/load sequence.
    pub kind: RecordKind,
}

/// A controller result at an initial, reveal, occupancy expiry or blocked-phase release tick.
#[derive(Clone, Debug)]
pub struct Decision {
    /// Virtual clock at which the information was available.
    pub at: Time,
    /// Full holds, waitlists, search bounds and private checked continuation.
    pub report: replan::Report,
}

/// Exact bounded execution, including unfinished and withdrawn work.
#[derive(Clone, Debug)]
pub struct Report {
    /// Initial clock, before any reveal or acquisition.
    pub started_at: Time,
    /// Last fully committed tick, or the initial clock when no tick fit the budget.
    pub as_of: Time,
    /// Requested inclusive stopping clock.
    pub until: Time,
    /// Completion or deterministic budget disposition.
    pub stop: Stop,
    /// The first wholly unprocessed tick on budget exhaustion; absent on completion.
    pub pending_at: Option<Time>,
    /// Ordered physical, reveal and decision transitions.
    pub trace: Vec<Record>,
    /// Controller results; their private checkpoints are never caller-supplied.
    pub decisions: Vec<Decision>,
    /// Actual acquisitions in stable order/load sequence, sampled at `as_of`.
    pub loads: Vec<Execution>,
    /// Orders whose unstarted work was withdrawn, independently of any acquired physical volume.
    pub cancelled_pours: Vec<String>,
    /// Actual acquired volume, including in-flight loads.
    pub batched_yd3: u128,
    /// Actual acquired volume whose supplied discharge phase finished.
    pub discharged_yd3: u128,
    /// Actual acquired volume whose truck completed the supplied return.
    pub returned_yd3: u128,
}

#[derive(Clone)]
struct Pending {
    pour: String,
    load: String,
    pump: String,
    volume_yd3: u64,
    trip: Trip,
}

struct State {
    input: Instance,
    latest: Option<replan::Report>,
    pending: Vec<Pending>,
    acquired: BTreeMap<LoadKey, Execution>,
    cancelled: BTreeSet<String>,
    next_event: usize,
}

struct Tick {
    input: Option<Instance>,
    decision: Option<replan::Report>,
    pending: Option<Vec<Pending>>,
    acquired: BTreeMap<LoadKey, Execution>,
    cancelled: BTreeSet<String>,
    next_event: usize,
    records: Vec<Record>,
}

impl Scenario {
    fn validate(&self) -> Result<()> {
        if self.until < self.initial.as_of {
            return Err(invalid("Sim stopping clock precedes its initial clock"));
        }
        if self.events.len() > MAX_EVENTS
            || self.budget.max_records > MAX_RECORDS
            || self.budget.max_decisions > MAX_DECISIONS
        {
            return Err(invalid("Sim exceeds 256 reveals, 16384 records or 64 controller decisions"));
        }
        self.initial.validate()?;
        let mut previous = self.initial.as_of;
        let mut ids = BTreeSet::new();
        for event in &self.events {
            super::unique(&mut ids, &event.id, "reveal")?;
            if event.at < previous || event.at > self.until {
                return Err(invalid("Sim reveals must be time-ordered within the inclusive run interval"));
            }
            previous = event.at;
        }
        Ok(())
    }
}

fn selected(report: &replan::Report) -> Result<Vec<Pending>> {
    report.assess(|input, selection, _| {
        let mut selected = Vec::new();
        for (pour, choices) in input.pours.iter().zip(selection) {
            let Some(choices) = choices else { continue };
            for (load, &choice) in pour.loads.iter().zip(choices) {
                selected.push(Pending {
                    pour: pour.id.clone(),
                    load: load.id.clone(),
                    pump: pour.pump.clone(),
                    volume_yd3: load.volume_yd3,
                    trip: load.alternatives[choice].clone(),
                });
            }
        }
        Ok(selected)
    })
}

fn ordered<'a>(input: &Instance, acquired: &'a BTreeMap<LoadKey, Execution>) -> Vec<&'a Execution> {
    input
        .pours
        .iter()
        .flat_map(|pour| {
            pour.loads.iter().filter_map(move |load| acquired.get(&(pour.id.clone(), load.id.clone())))
        })
        .collect()
}

fn requires_decision(state: &State, events: &[Event], at: Time) -> bool {
    state.latest.is_none()
        || events.get(state.next_event).is_some_and(|event| event.at == at)
        || state.input.commitments.iter().any(|claim| *claim.window.end() == at)
        || (state.latest.as_ref().is_some_and(|report| report.dispatch_withheld)
            && state.acquired.values().any(|load| {
                load.trip.depart == at || load.trip.finish == at || load.trip.returned == at
            }))
}

fn reveal(
    input: &mut Instance,
    acquired: &BTreeMap<LoadKey, Execution>,
    cancelled: &mut BTreeSet<String>,
    event: &Event,
) -> Result<()> {
    match &event.change {
        Change::ReleaseOrder(pour) => {
            if input.pours.iter().any(|known| known.id == pour.id) {
                return Err(invalid("a revealed order cannot reuse an existing or cancelled order identity"));
            }
            input.pours.push(pour.clone());
        }
        Change::CancelUnstarted { pour } => {
            let order = input
                .pours
                .iter_mut()
                .find(|known| known.id == *pour)
                .ok_or_else(|| invalid("cancellation names an order that has not been revealed"))?;
            for load in &mut order.loads {
                match acquired.get(&(pour.clone(), load.id.clone())) {
                    Some(actual) => load.alternatives.retain(|trip| *trip == actual.trip),
                    None => load.alternatives.clear(),
                }
            }
            cancelled.insert(pour.clone());
        }
        Change::BlockResource(claim) => {
            if *claim.window.start() < event.at {
                return Err(invalid("a resource block cannot retrospectively rewrite occupancy before its reveal"));
            }
            input.commitments.push(claim.clone());
        }
    }
    // Check every intermediate reveal too: a later same-tick cancellation cannot launder a malformed
    // order or an oversized accumulated identity spine. Validation never selects or acquires work.
    input.validate()?;
    Ok(())
}

fn phase(trip: &Trip, at: Time) -> Phase {
    if at >= trip.returned {
        Phase::Returned
    } else if at >= trip.finish {
        Phase::Returning
    } else if at >= trip.discharge {
        Phase::Discharging
    } else if at >= trip.depart {
        Phase::Released
    } else {
        Phase::Batching
    }
}

fn tick(state: &State, events: &[Event], at: Time, decision_index: usize) -> Result<Tick> {
    let mut records = Vec::new();
    let physical = ordered(&state.input, &state.acquired);
    // Every release class precedes reveals and acquisitions, including a truck return sharing the
    // next load's batch tick and a plant departure sharing its own discharge-start tick.
    for release in 0..3 {
        for load in &physical {
            let kind = match release {
                0 if load.trip.depart == at => {
                    Some(RecordKind::Departed { pour: load.pour.clone(), load: load.load.clone() })
                }
                1 if load.trip.finish == at => {
                    Some(RecordKind::DischargeFinished { pour: load.pour.clone(), load: load.load.clone() })
                }
                2 if load.trip.returned == at => {
                    Some(RecordKind::Returned { pour: load.pour.clone(), load: load.load.clone() })
                }
                _ => None,
            };
            if let Some(kind) = kind {
                records.push(Record { at, kind });
            }
        }
    }
    let mut next = Tick {
        input: None,
        decision: None,
        pending: None,
        acquired: state.acquired.clone(),
        cancelled: state.cancelled.clone(),
        next_event: state.next_event,
        records,
    };
    if requires_decision(state, events, at) {
        let mut current = state.input.clone();
        current.as_of = at;
        while let Some(event) = events.get(next.next_event).filter(|event| event.at == at) {
            reveal(&mut current, &state.acquired, &mut next.cancelled, event)?;
            next.records.push(Record { at, kind: RecordKind::Revealed { event: event.id.clone() } });
            next.next_event += 1;
        }
        let acquired = state.acquired.iter().map(|(key, load)| (key.clone(), load.trip.clone())).collect();
        let decision = replan::event_decision(state.latest.as_ref(), &current, &acquired)?;
        next.pending = Some(selected(&decision)?);
        next.decision = Some(decision);
        next.input = Some(current);
        next.records.push(Record { at, kind: RecordKind::Replanned { decision: decision_index } });
    }
    // Acquired loads keep their supplied physical chronology even if unstarted siblings are cancelled
    // or revised observations conflict with future occupancy. Those conflicts remain in the decision.
    for load in &physical {
        if load.trip.discharge == at {
            next.records.push(Record {
                at,
                kind: RecordKind::DischargeStarted { pour: load.pour.clone(), load: load.load.clone() },
            });
        }
    }
    for pending in next.pending.as_deref().unwrap_or(&state.pending) {
        let key = (pending.pour.clone(), pending.load.clone());
        if next.acquired.contains_key(&key) || pending.trip.batch != at {
            continue;
        }
        if next.cancelled.contains(&pending.pour) {
            return Err(invalid("a cancelled unstarted load remained selected for acquisition"));
        }
        next.records.push(Record {
            at,
            kind: RecordKind::BatchStarted {
                pour: pending.pour.clone(),
                load: pending.load.clone(),
                alternative: pending.trip.id.clone(),
            },
        });
        next.acquired.insert(
            key,
            Execution {
                pour: pending.pour.clone(),
                load: pending.load.clone(),
                pump: pending.pump.clone(),
                volume_yd3: pending.volume_yd3,
                trip: pending.trip.clone(),
                phase: Phase::Batching,
                age: Span::ZERO,
            },
        );
    }
    for load in next.acquired.values_mut() {
        load.age = at.duration_since(load.trip.batch)?;
        load.phase = phase(&load.trip, at);
    }
    Ok(next)
}

fn next_time(state: &State, events: &[Event], after: Time, until: Time) -> Time {
    let mut next = until;
    let mut offer = |at: Time| {
        if at > after && at < next {
            next = at;
        }
    };
    if let Some(event) = events.get(state.next_event) {
        offer(event.at);
    }
    for load in state.acquired.values() {
        for at in [load.trip.depart, load.trip.discharge, load.trip.finish, load.trip.returned] {
            offer(at);
        }
    }
    for pending in &state.pending {
        if !state.acquired.contains_key(&(pending.pour.clone(), pending.load.clone())) {
            offer(pending.trip.batch);
        }
    }
    for claim in &state.input.commitments {
        offer(*claim.window.end());
    }
    next
}

/// Execute supplied finite alternatives with information revealed only at its registered virtual time.
///
/// The initial tick, each batch of same-time reveals, and each external-occupancy expiry trigger one
/// bounded insertion/repair decision. While fixed occupancy withholds all new work, physical releases
/// also trigger recovery. Other phase ticks reuse the checked continuation.
/// A discarded tentative start never enters the physical queue. Each tick is staged and either fully
/// committed or wholly withheld on budget exhaustion. Malformed inputs fail without a partial report.
/// Acquired trips remain immutable even if new evidence produces a frozen-capacity hold; such a report
/// describes the conflicting supplied timetables and does not certify an operationally feasible world.
pub fn run(scenario: &Scenario) -> Result<Report> {
    scenario.validate()?;
    let mut state = State {
        input: scenario.initial.clone(),
        latest: None,
        pending: Vec::new(),
        acquired: BTreeMap::new(),
        cancelled: BTreeSet::new(),
        next_event: 0,
    };
    let mut result = Report {
        started_at: scenario.initial.as_of,
        as_of: scenario.initial.as_of,
        until: scenario.until,
        stop: Stop::Complete,
        pending_at: None,
        trace: Vec::new(),
        decisions: Vec::new(),
        loads: Vec::new(),
        cancelled_pours: Vec::new(),
        batched_yd3: 0,
        discharged_yd3: 0,
        returned_yd3: 0,
    };
    let mut at = scenario.initial.as_of;
    loop {
        if requires_decision(&state, &scenario.events, at) && result.decisions.len() == scenario.budget.max_decisions {
            result.stop = Stop::DecisionBudget;
            result.pending_at = Some(at);
            break;
        }
        let next = tick(&state, &scenario.events, at, result.decisions.len())?;
        if next.records.len() > scenario.budget.max_records - result.trace.len() {
            result.stop = Stop::RecordBudget;
            result.pending_at = Some(at);
            break;
        }
        if let Some(input) = next.input {
            state.input = input;
        }
        if let Some(report) = next.decision {
            result.decisions.push(Decision { at, report: report.clone() });
            state.latest = Some(report);
        }
        if let Some(pending) = next.pending {
            state.pending = pending;
        }
        state.acquired = next.acquired;
        state.cancelled = next.cancelled;
        state.next_event = next.next_event;
        result.trace.extend(next.records);
        result.as_of = at;
        if at == scenario.until {
            break;
        }
        at = next_time(&state, &scenario.events, at, scenario.until);
    }
    result.loads = ordered(&state.input, &state.acquired).into_iter().cloned().collect();
    result.cancelled_pours = state
        .input
        .pours
        .iter()
        .filter(|pour| state.cancelled.contains(&pour.id))
        .map(|pour| pour.id.clone())
        .collect();
    for load in &result.loads {
        result.batched_yd3 += u128::from(load.volume_yd3);
        if load.trip.finish <= result.as_of {
            result.discharged_yd3 += u128::from(load.volume_yd3);
        }
        if load.trip.returned <= result.as_of {
            result.returned_yd3 += u128::from(load.volume_yd3);
        }
    }
    Ok(result)
}
