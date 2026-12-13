//! Immutable custody admission for the exact trips retained by the rolling kernel.
use super::{Summary, audit_inner, invalid};
use crate::dispatch::load_limits::{CandidateKey, candidate_key};
use crate::dispatch::replan;
use crate::dispatch::routes::{Expanded, Trace};
use crate::dispatch::{Instance, Selection, Trip};
use crate::returns::Book;
use crate::time::ConcreteTime as Time;
use crate::units::Result;
use std::collections::{BTreeMap, BTreeSet};

type Identity = (String, String, String);

fn identity(pour: &str, load: &str, alternative: &str) -> Identity {
    (pour.into(), load.into(), alternative.into())
}

#[derive(Clone, Debug)]
struct Bound {
    trip: Trip,
    key: CandidateKey,
    pump: String,
    volume: u64,
    arrived: Time,
    washed: Time,
    back: Time,
    admitted: bool,
    fixed: bool,
    progresses: bool,
}

impl Bound {
    fn matches(&self, pour: &str, load: &str, trip: &Trip, trace: &Trace) -> bool {
        self.trip == *trip
            && self.key == candidate_key(pour, load, trip, trace)
            && (self.arrived, self.washed, self.back) == (trace.arrived, trace.washed, trace.back)
    }
}

/// Opaque original custody admission and phase chronology for retained Sim trips.
///
/// Construct through [`Prepared::start`] and continue through [`Prepared::advance`]. Only the rolling
/// kernel's private checkpoint can advance this token. A held future trip never becomes executed merely
/// because its supplied start time elapses. Inventory event continuity is a separate input obligation;
/// this token does not authenticate a newly supplied return book or create a new returned load.
#[derive(Clone, Debug)]
pub struct History {
    as_of: Time,
    trips: BTreeMap<Identity, Bound>,
}

impl History {
    pub(super) fn retained(&self, pour: &str, load: &str, trip: &Trip, trace: &Trace, now: Time) -> Result<bool> {
        if now < self.as_of {
            return Err(invalid("custody history cannot move to an earlier dispatch decision"));
        }
        Ok(self
            .trips
            .get(&identity(pour, load, &trip.id))
            .is_some_and(|old| old.progresses && trip.batch <= now && old.matches(pour, load, trip, trace)))
    }
}

/// A private original-candidate custody assessment, reusable after independent qualification.
///
/// Unlike public summaries, this object cannot be edited to grant admission. It retains exact trip
/// timing and phase traces before ticket/load filters change indices or withdraw candidates.
pub struct Prepared {
    original: Instance,
    candidates: BTreeMap<Identity, Bound>,
    summary: Summary,
    previous: Option<History>,
}

/// Bind a complete original expansion to its current return book and optional verified trip history.
///
/// Current custody filters every new batch. Exact previously admitted progressing trips whose batching
/// began at or before the current decision retain historical admission. Changed historical phases and
/// held starts without execution support are withheld, never retroactively minted as physical history.
pub fn prepare(expanded: &Expanded, book: &Book, previous: Option<&History>) -> Result<Prepared> {
    if previous.is_some_and(|old| expanded.instance.as_of < old.as_of) {
        return Err(invalid("custody history cannot move to an earlier dispatch decision"));
    }
    let summary = audit_inner(expanded, book, previous)?;
    let mut candidates = BTreeMap::new();
    let mut results = summary.candidates.iter();
    for (pour, traces) in expanded.instance.pours.iter().zip(&expanded.traces) {
        for (load, traces) in pour.loads.iter().zip(traces) {
            for (trip, trace) in load.alternatives.iter().zip(traces) {
                let result = results.next().expect("audited aligned candidates");
                candidates.insert(
                    identity(&pour.id, &load.id, &trip.id),
                    Bound {
                        trip: trip.clone(),
                        key: result.key.clone(),
                        pump: pour.pump.clone(),
                        volume: load.volume_yd3,
                        arrived: trace.arrived,
                        washed: trace.washed,
                        back: trace.back,
                        admitted: result.admitted,
                        fixed: false,
                        progresses: false,
                    },
                );
            }
        }
    }
    Ok(Prepared { original: expanded.instance.clone(), candidates, summary, previous: previous.cloned() })
}

impl Prepared {
    /// Original-candidate assessment; editing a clone has no effect on this object's admission.
    #[must_use]
    pub fn summary(&self) -> &Summary {
        &self.summary
    }

    fn structure(&self, input: &Instance) -> Result<()> {
        let old = &self.original;
        if input.as_of != old.as_of
            || input.resources != old.resources
            || input.commitments.len() != old.commitments.len()
            || input.pours.len() != old.pours.len()
        {
            return Err(invalid("custody evidence requires its original decision, resources and order spine"));
        }
        for (a, b) in input.commitments.iter().zip(&old.commitments) {
            if a.resource != b.resource || a.window != b.window || a.slots != b.slots {
                return Err(invalid("custody evidence cannot change the current resource commitments"));
            }
        }
        for (a, b) in input.pours.iter().zip(&old.pours) {
            if a.id != b.id
                || a.pump != b.pump
                || a.window != b.window
                || a.max_gap_us != b.max_gap_us
                || a.loads.len() != b.loads.len()
                || a.loads.iter().zip(&b.loads).any(|(a, b)| a.id != b.id || a.volume_yd3 != b.volume_yd3)
            {
                return Err(invalid("custody evidence cannot change current pour or load declarations"));
            }
        }
        Ok(())
    }

    fn candidate(&self, pour: &str, load: &str, trip: &Trip) -> Result<&Bound> {
        self.candidates
            .get(&identity(pour, load, &trip.id))
            .filter(|bound| bound.trip == *trip)
            .ok_or_else(|| invalid("current candidate is not an unchanged original custody-audited trip"))
    }

    /// Filter a downstream expansion using the immutable original custody assessment.
    ///
    /// Every received trip and trace must remain unchanged; removing or reordering alternatives is allowed.
    /// Ticket evidence attached by intervening checks remains intact. Returned diagnostics cover the received
    /// candidates, while [`Self::summary`] continues to expose all original independent custody decisions.
    pub fn qualify(&self, mut expanded: Expanded) -> Result<(Expanded, Summary)> {
        self.structure(&expanded.instance)?;
        if expanded.traces.len() != expanded.instance.pours.len() {
            return Err(invalid("filtered custody expansion lost aligned pour traces"));
        }
        let mut received = Vec::new();
        for (pour, traces) in expanded.instance.pours.iter_mut().zip(&mut expanded.traces) {
            if traces.len() != pour.loads.len() {
                return Err(invalid("filtered custody expansion lost aligned load traces"));
            }
            for (load, traces) in pour.loads.iter_mut().zip(traces) {
                if traces.len() != load.alternatives.len() {
                    return Err(invalid("filtered custody expansion lost aligned candidate traces"));
                }
                let mut kept = Vec::new();
                let mut kept_traces = Vec::new();
                let mut seen = BTreeSet::new();
                for (trip, trace) in std::mem::take(&mut load.alternatives).into_iter().zip(std::mem::take(traces)) {
                    let bound = self.candidate(&pour.id, &load.id, &trip)?;
                    if !bound.matches(&pour.id, &load.id, &trip, &trace) || !seen.insert(trip.id.clone()) {
                        return Err(invalid("filtered custody expansion changed or repeated original phase evidence"));
                    }
                    received.push(self.summary.for_trip(&pour.id, &load.id, &trip.id).expect("bound audit").clone());
                    if bound.admitted {
                        kept.push(trip);
                        kept_traces.push(trace);
                    }
                }
                load.alternatives = kept;
                *traces = kept_traces;
            }
        }
        let admitted = received.iter().filter(|c| c.admitted).count();
        let summary = Summary {
            as_of: self.summary.as_of,
            custody: self.summary.custody.clone(),
            withheld: received.len() - admitted,
            candidates: received,
            admitted,
        };
        Ok((expanded, summary))
    }

    /// Seal the initial selected timetable only after independent physical replay and custody checks.
    pub fn start(&self, qualified: &Instance, selected: &Selection) -> Result<History> {
        if self.previous.is_some() {
            return Err(invalid("a rolling custody continuation must advance its existing history"));
        }
        self.structure(qualified)?;
        let _physical = replan::route_history(qualified, selected)?;
        let mut trips = BTreeMap::new();
        for (pour, picks) in qualified.pours.iter().zip(selected) {
            for load in &pour.loads {
                for trip in &load.alternatives {
                    let _bound = self.candidate(&pour.id, &load.id, trip)?;
                }
            }
            let Some(picks) = picks else { continue };
            for (load, &pick) in pour.loads.iter().zip(picks) {
                let trip = &load.alternatives[pick];
                let mut bound = self.candidate(&pour.id, &load.id, trip)?.clone();
                if !bound.admitted {
                    return Err(invalid("initial selection contains a custody-withheld candidate"));
                }
                bound.progresses = true;
                trips.insert(identity(&pour.id, &load.id, &trip.id), bound);
            }
        }
        Ok(History { as_of: qualified.as_of, trips })
    }

    /// Continue original admission using the rolling report's private checkpoint, never editable fields.
    ///
    /// Started and completed fixed trips retain their original evidence even if current qualification
    /// withdrew them. A future fixed trip needs current custody admission before becoming a new timetable.
    pub fn advance(&self, report: &replan::Report) -> Result<History> {
        let previous = self.previous.as_ref().ok_or_else(|| invalid("custody continuation requires prior history"))?;
        report.assess(|input, selected, frozen| {
            self.structure(input)?;
            let mut trips = BTreeMap::new();
            let mut started = BTreeSet::new();
            for fixed in frozen {
                let key = identity(&fixed.pour, &fixed.load, &fixed.trip.id);
                let mut old = previous
                    .trips
                    .get(&key)
                    .filter(|bound| {
                        bound.trip == fixed.trip && bound.pump == fixed.pump && bound.volume == fixed.volume_yd3
                    })
                    .ok_or_else(|| invalid("retained trip lost its exact original custody admission"))?
                    .clone();
                if matches!(fixed.reason, replan::FrozenReason::Started | replan::FrozenReason::Completed) {
                    if !old.progresses || fixed.trip.batch > input.as_of || !fixed.progresses() {
                        return Err(invalid("a previously held start cannot become executed custody history"));
                    }
                    started.insert(key.clone());
                }
                old.progresses = fixed.progresses();
                old.fixed = true;
                trips.insert(key, old);
            }
            for (key, old) in &previous.trips {
                if (old.fixed || (old.progresses && old.trip.batch <= input.as_of)) && !trips.contains_key(key) {
                    return Err(invalid("custody continuation omitted immutable prior trip history"));
                }
            }
            for (pour, picks) in input.pours.iter().zip(selected) {
                let Some(picks) = picks else { continue };
                for (load, &pick) in pour.loads.iter().zip(picks) {
                    let trip = &load.alternatives[pick];
                    let key = identity(&pour.id, &load.id, &trip.id);
                    if started.contains(&key) {
                        continue;
                    }
                    let mut bound = self.candidate(&pour.id, &load.id, trip)?.clone();
                    if !bound.admitted {
                        return Err(invalid("revised selection contains a custody-withheld candidate"));
                    }
                    if let Some(old) = trips.get(&key)
                        && (old.key != bound.key
                            || (old.arrived, old.washed, old.back) != (bound.arrived, bound.washed, bound.back))
                    {
                        return Err(invalid("fixed trip changed its original custody phase chronology"));
                    }
                    bound.fixed = trips.contains_key(&key);
                    bound.progresses = true;
                    trips.insert(key, bound);
                }
            }
            Ok(History { as_of: input.as_of, trips })
        })
    }
}
