//! Rolling, supplied-input Sim replanning with immutable trip identities (plan section 19.6).
//!
//! The original selection is replayed before it is trusted. Started, imminent and explicitly frozen
//! trips retain their exact chronology; remaining occupancy is booked once, even when a new
//! qualification or order window prevents completion of the pour. A conflicting fixed occupancy
//! withholds all new dispatch instead of claiming a feasible calendar. The supplied old Sim schedule
//! determines which phases have elapsed; this module does not infer execution from real telemetry.

use super::{Instance, Kind, ReservationBook, Selection, Time, Trip, WaitReason, invalid, occupy, volume};
use crate::refusal::RefusalCode;
use crate::time::Interval;
use crate::units::Result;
use std::collections::{BTreeMap, BTreeSet};

/// Stable order and load identity; an alternative index is never a cross-revision identity.
pub type LoadKey = (String, String);

/// Why an old trip cannot be replaced in this replan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrozenReason {
    /// The truck completed its return by the new decision time.
    Completed,
    /// Batching began at or before the new decision.
    Started,
    /// The caller explicitly fixed this old load assignment.
    Explicit,
    /// Batching is strictly before the declared freeze horizon.
    Imminent,
}

/// Exact retained Sim history or commitment, separate from permission to execute a remaining action.
#[derive(Clone, Debug)]
pub struct FrozenTrip {
    /// Stable pour identity.
    pub pour: String,
    /// Stable load identity within the pour.
    pub load: String,
    /// Pump identity from the original order.
    pub pump: String,
    /// Whole cubic yards carried by the load.
    pub volume_yd3: u64,
    /// Original trip, never reconstructed from the new candidate list.
    pub trip: Trip,
    /// Rule that made this trip immutable.
    pub reason: FrozenReason,
    // Only admitted Sim trips, or trips already started, advance through elapsed phases.
    progresses: bool,
}

impl FrozenTrip {
    /// Whether this retained Sim timetable is allowed to advance through its elapsed phases.
    ///
    /// During a search this describes the complete candidate selection being checked, and in a
    /// report it describes the saved continuation. A future trip in a held pour does not progress.
    /// Started and completed physical history continues to progress even when its pour is held.
    #[must_use]
    pub fn progresses(&self) -> bool {
        self.progresses
    }
}

/// A deterministic joint conduct check on a complete rolling continuation and all retained history.
///
/// `input` contains the original immutable trip for each frozen load, including completed loads that
/// no longer have a current alternative. `selection` contains only whole pours. `frozen` independently
/// retains every fixed load, including loads in held pours; selected frozen trips appear in both and
/// must be counted once. Checks must not retain mutable state between probes or treat insertion order
/// as chronology. The caller must separately establish the original supplied schedule's conduct.
pub trait ReplanConstraint {
    /// Whether this entire continuation is supported by the current conduct evidence.
    ///
    /// False for the frozen-only baseline withholds all new dispatch while preserving physical
    /// history. Malformed evidence returns an error, rather than a false feasibility assertion.
    fn allows(&self, input: &Instance, selection: &Selection, frozen: &[FrozenTrip]) -> Result<bool>;

    /// Conservative work units for one complete check, including all fixed history and evidence.
    /// Each check costs 1..=1,000,000 units against one shared million-unit bound per revision.
    fn work_per_check(&self, input: &Instance) -> usize;
}

/// Why a pour cannot receive a complete revised dispatch plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldReason {
    /// A not-yet-completed fixed trip is no longer an eligible current alternative.
    FrozenAlternativeWithdrawn,
    /// A current alternative reuses the fixed identity with different times or resources.
    FrozenAlternativeChanged,
    /// A fixed, not-yet-completed discharge lies outside the revised customer window.
    FrozenWindowViolation,
    /// New hard occupancy or capacity contradicts an immutable trip's remaining occupancy.
    FrozenCapacityConflict,
    /// Current conduct evidence does not support the immutable/fixed baseline.
    FrozenConductConflict,
    /// The remaining loads cannot be completed around the fixed history in this search.
    NoFeasibleContinuation,
    /// The bounded search ended before finding a complete continuation.
    ContinuationSearchLimit,
    /// A previously held future trip reached its planned start without an admitted continuation.
    FrozenStartUnconfirmed,
}

/// A named hold, with original physical evidence still in the report's frozen list.
#[derive(Clone, Debug)]
pub struct Hold {
    /// Affected load, or none for a complete-pour/global calendar conflict.
    pub load: Option<String>,
    /// Closed explanation class.
    pub reason: HoldReason,
    /// Candidate or resource-specific diagnostic; this is not authority to dispatch.
    pub detail: String,
}

/// Whether a complete itinerary is available after the replan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Every load has a complete itinerary feasible against the current inputs.
    Scheduled,
    /// Every original selected truck has returned by the new decision time.
    Completed,
    /// Immutable history remains but a remaining action or complete continuation is withheld.
    Held,
    /// No load is fixed and this whole pour remains unallocated.
    Waitlisted,
}

/// One current order, in current input order.
#[derive(Clone, Debug)]
pub struct Outcome {
    /// Stable pour identity.
    pub pour: String,
    /// Stable pump identity.
    pub pump: String,
    /// Complete status, distinct from the independent fixed-history list.
    pub status: Status,
    /// One exact trip per ordered load for a complete itinerary; none for Held or Waitlisted.
    pub trips: Option<Vec<Trip>>,
    /// Search result for an unallocated whole pour.
    pub wait: Option<WaitReason>,
    /// Why actions or completion were withheld.
    pub holds: Vec<Hold>,
}

/// A previous tentative load changed or lost its planned itinerary.
#[derive(Clone, Debug)]
pub struct Change {
    /// Stable pour identity.
    pub pour: String,
    /// Stable load identity.
    pub load: String,
    /// Previous tentative assignment.
    pub previous: Trip,
    /// Revised assignment, or none when the whole pour is withheld/waitlisted.
    pub replacement: Option<Trip>,
}

/// A replayed warm start, immutable history and a bounded feasible continuation.
#[derive(Clone, Debug)]
pub struct Report {
    /// New decision time.
    pub as_of: Time,
    /// Old starts strictly before this time are imminent.
    pub freeze_until: Time,
    /// Immutable old trips, sorted by current pour and ordered load.
    pub frozen: Vec<FrozenTrip>,
    /// Current orders, including withheld partial pours and wholly completed history.
    pub pours: Vec<Outcome>,
    /// Differences for the previous tentative loads only.
    pub changes: Vec<Change>,
    /// Whole-pour volume with a complete feasible itinerary, including completed pours.
    pub complete_pour_yd3: u128,
    /// Fixed-load volume whose discharge finished by this decision, including held partial pours.
    pub discharged_yd3: u128,
    /// Previously selected complete itineraries initially retained before bounded exchange.
    pub warm_started_pours: usize,
    /// At least one insertion/exchange ended at its bound; this is not an infeasibility proof.
    pub budget_limited: bool,
    /// The fixed calendar or conduct baseline fails; every new dispatch is withheld.
    pub dispatch_withheld: bool,
    checkpoint: Checkpoint,
}

impl Report {
    /// Preserve prior candidate identities for route regeneration from the private checkpoint only.
    ///
    /// Public reporting fields are not trusted. Held trips retain their identities even when current
    /// qualification removed them; their private progress flag continues to govern physical history.
    #[must_use]
    pub fn route_history(&self) -> super::routes::History {
        let prior = &self.checkpoint;
        history(&prior.input, &prior.selection, &prior.retained)
    }

    /// Assess the actual saved continuation and history, ignoring mutable presentation fields.
    ///
    /// The closure receives only shared references and cannot alter the opaque checkpoint. Frozen
    /// future trips that this revision held have `progresses() == false`. This supports a final
    /// evidence audit or an independently owned continuity token without trusting public report edits.
    pub fn assess<T>(&self, assess: impl FnOnce(&Instance, &Selection, &[FrozenTrip]) -> Result<T>) -> Result<T> {
        let prior = &self.checkpoint;
        assess(&prior.input, &prior.selection, &prior.retained)
    }
}

#[derive(Clone)]
struct Checkpoint {
    input: Instance,
    selection: Selection,
    retained: Vec<FrozenTrip>,
}

impl std::fmt::Debug for Checkpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checkpoint")
            .field("as_of", &self.input.as_of)
            .field("selection", &self.selection)
            .field("retained", &self.retained)
            .finish_non_exhaustive()
    }
}

struct State {
    input: Instance,
    old: Vec<Option<Vec<Trip>>>,
    fixed: Vec<Vec<Option<FrozenReason>>>,
    history: Vec<FrozenTrip>,
    holds: Vec<Vec<Hold>>,
    completed: Vec<bool>,
    blocked: Option<HoldReason>,
}

fn replay_previous(previous: &Instance, selected: &Selection) -> Result<()> {
    previous.validate()?;
    if selected.len() != previous.pours.len() {
        return Err(invalid("previous selection must name every original pour, including waitlisted pours"));
    }
    let mut replay = previous.clone();
    for (p, chosen) in selected.iter().enumerate() {
        let Some(chosen) = chosen else { continue };
        let pour = &previous.pours[p];
        if chosen.len() != pour.loads.len() || chosen.iter().zip(&pour.loads).any(|(t, l)| *t >= l.alternatives.len()) {
            return Err(invalid(format!("previous selection has incomplete or unknown loads for {}", pour.id)));
        }
        for (l, &t) in chosen.iter().enumerate() {
            replay.as_of = replay.as_of.min(pour.loads[l].alternatives[t].batch);
        }
    }
    // Validate the whole supplied timetable, including history before its decision clock.
    // Merely clipping old trips at the decision could conceal conflicting completed trips.
    let mut book = replay.validate()?;
    for (p, chosen) in selected.iter().enumerate() {
        let Some(chosen) = chosen else { continue };
        let pour = &previous.pours[p];
        let mut finish = None;
        for (l, &t) in chosen.iter().enumerate() {
            book = super::place(&book, p, pour, l, t, finish)?.ok_or_else(|| {
                invalid(format!("previous selection fails physical replay at {}/{}", pour.id, pour.loads[l].id))
            })?;
            finish = Some(pour.loads[l].alternatives[t].finish);
        }
    }
    Ok(())
}

fn history(input: &Instance, selected: &Selection, retained: &[FrozenTrip]) -> super::routes::History {
    let mut candidates = BTreeSet::new();
    for (pour, choices) in input.pours.iter().zip(selected) {
        if let Some(choices) = choices {
            for (load, &choice) in pour.loads.iter().zip(choices) {
                candidates.insert((pour.id.clone(), load.id.clone(), load.alternatives[choice].id.clone()));
            }
        }
    }
    candidates.extend(retained.iter().map(|f| (f.pour.clone(), f.load.clone(), f.trip.id.clone())));
    super::routes::History { as_of: input.as_of, candidates }
}

/// Replay an original supplied selection before allowing its past route identities to be regenerated.
///
/// Pass the already ticket/load-qualified instance for a qualified replay. This checks its full physical
/// timetable, not the authenticity or completeness of supplied qualification evidence. Later revisions
/// should obtain their token from [`Report::route_history`], retaining held private checkpoint history.
pub fn route_history(previous: &Instance, selected: &Selection) -> Result<super::routes::History> {
    replay_previous(previous, selected)?;
    Ok(history(previous, selected, &[]))
}

fn hold(reason: HoldReason, load: Option<&str>, detail: impl Into<String>) -> Hold {
    Hold { reason, load: load.map(str::to_owned), detail: detail.into() }
}

impl State {
    fn prepare(
        previous: &Instance,
        selected: &Selection,
        retained: &[FrozenTrip],
        current: &Instance,
        freeze_until: Time,
        explicit: &BTreeSet<LoadKey>,
        acquired: Option<&BTreeMap<LoadKey, Trip>>,
    ) -> Result<(Self, ReservationBook)> {
        if current.as_of < previous.as_of || freeze_until < current.as_of {
            return Err(invalid(
                "replan time must not precede the old decision and freeze horizon must not precede replan",
            ));
        }
        let mut book = current.validate()?;
        let by_id: BTreeMap<_, _> = current.pours.iter().enumerate().map(|(i, p)| (p.id.as_str(), i)).collect();
        let retained_by: BTreeMap<_, _> = retained.iter().map(|f| ((f.pour.clone(), f.load.clone()), f)).collect();
        let mut remaining_explicit = explicit.clone();
        let mut remaining_acquired: BTreeSet<_> = acquired.into_iter().flat_map(|a| a.keys().cloned()).collect();
        let n = current.pours.len();
        let mut state = Self {
            input: current.clone(),
            old: vec![None; n],
            fixed: current.pours.iter().map(|p| vec![None; p.loads.len()]).collect(),
            history: Vec::new(),
            holds: vec![Vec::new(); n],
            completed: vec![false; n],
            blocked: None,
        };
        for (prior, picks) in previous.pours.iter().zip(selected) {
            if picks.is_none() && !retained.iter().any(|f| f.pour == prior.id) {
                continue;
            }
            let &p = by_id.get(prior.id.as_str()).ok_or_else(|| {
                invalid(format!("previously selected pour {} must remain in the current identity spine", prior.id))
            })?;
            let now = &current.pours[p];
            if now.pump != prior.pump
                || now.loads.len() != prior.loads.len()
                || now.loads.iter().zip(&prior.loads).any(|(a, b)| a.id != b.id || a.volume_yd3 != b.volume_yd3)
            {
                return Err(invalid(format!(
                    "replan must preserve pump, ordered load identities and volumes for {}",
                    prior.id
                )));
            }
            let planned: Option<Vec<_>> =
                picks.as_ref().map(|ts| prior.loads.iter().zip(ts).map(|(l, t)| l.alternatives[*t].clone()).collect());
            let mut old: Vec<_> = prior
                .loads
                .iter()
                .enumerate()
                .map(|(l, load)| {
                    if let Some(saved) = retained_by.get(&(prior.id.clone(), load.id.clone())) {
                        Some((saved.trip.clone(), saved.progresses || picks.is_some(), Some(saved.reason)))
                    } else {
                        planned.as_ref().map(|ts| (ts[l].clone(), true, None))
                    }
                })
                .collect();
            if let Some(acquired) = acquired {
                for (load, old) in prior.loads.iter().zip(&mut old) {
                    let Some((trip, progresses, _)) = old else { continue };
                    let key = (prior.id.clone(), load.id.clone());
                    *progresses = match acquired.get(&key) {
                        Some(actual) if actual == &*trip && actual.batch < current.as_of => {
                            remaining_acquired.remove(&key);
                            true
                        }
                        Some(_) => return Err(invalid("Sim acquisition differs from the private trip history")),
                        None if picks.is_some() && trip.batch < current.as_of => {
                            return Err(invalid("a selected past Sim start has no recorded acquisition"));
                        }
                        None => false,
                    };
                }
            }
            state.completed[p] = old
                .iter()
                .all(|t| t.as_ref().is_some_and(|(t, progresses, _)| *progresses && t.returned <= current.as_of));
            for (l, old) in old.iter().enumerate() {
                let Some((trip, progresses, existing)) = old else { continue };
                let key = (prior.id.clone(), prior.loads[l].id.clone());
                let explicit = remaining_explicit.remove(&key);
                let reason = if *progresses && trip.returned <= current.as_of {
                    Some(FrozenReason::Completed)
                } else if *progresses && trip.batch <= current.as_of {
                    Some(FrozenReason::Started)
                } else if existing.is_some() {
                    *existing
                } else if explicit {
                    Some(FrozenReason::Explicit)
                } else if trip.batch < freeze_until {
                    Some(FrozenReason::Imminent)
                } else {
                    None
                };
                let Some(reason) = reason else { continue };
                current.require(&trip.plant, Kind::Plant)?;
                current.require(&trip.truck, Kind::Truck)?;
                state.fixed[p][l] = Some(reason);
                state.history.push(FrozenTrip {
                    pour: prior.id.clone(),
                    load: prior.loads[l].id.clone(),
                    pump: prior.pump.clone(),
                    volume_yd3: prior.loads[l].volume_yd3,
                    trip: trip.clone(),
                    reason,
                    progresses: *progresses,
                });
                if !*progresses && trip.batch < current.as_of {
                    state.holds[p].push(hold(HoldReason::FrozenStartUnconfirmed, Some(&now.loads[l].id),
                        "the prior replan withheld this future trip; elapsed time cannot turn its missed start into physical history"));
                }
                if reason != FrozenReason::Completed {
                    let offered = now.loads[l].alternatives.iter().find(|t| t.id == trip.id);
                    if offered != Some(trip) {
                        let why = if offered.is_some() {
                            HoldReason::FrozenAlternativeChanged
                        } else {
                            HoldReason::FrozenAlternativeWithdrawn
                        };
                        state.holds[p].push(hold(
                            why,
                            Some(&now.loads[l].id),
                            format!("fixed trip {} is not unchanged in the current qualified alternatives", trip.id),
                        ));
                    }
                    if trip.discharge < *now.window.start() || trip.finish > *now.window.end() {
                        state.holds[p].push(hold(
                            HoldReason::FrozenWindowViolation,
                            Some(&now.loads[l].id),
                            "fixed discharge lies outside the revised order window",
                        ));
                    }
                }
                // Frozen alternatives come from the verified prior selection, never from caller edits.
                state.input.pours[p].loads[l].alternatives = vec![trip.clone()];
                let mut next = book.clone();
                for (phase, (resource, start, end)) in [
                    (&trip.plant, trip.batch, trip.depart),
                    (&trip.truck, trip.batch, trip.returned),
                    (&prior.pump, trip.discharge, trip.finish),
                ]
                .into_iter()
                .enumerate()
                {
                    if end <= current.as_of {
                        continue;
                    }
                    let window = Interval::new(start.max(current.as_of), end).expect("nonempty remaining trip phase");
                    match occupy(&mut next, format!("retained:{p}:{l}:{phase}"), resource, window, 1) {
                        Ok(()) => {}
                        Err(error) if error.code == RefusalCode::CapacityDoubleAllocated => {
                            state.blocked = Some(HoldReason::FrozenCapacityConflict);
                            state.holds[p].push(hold(
                                HoldReason::FrozenCapacityConflict,
                                Some(&now.loads[l].id),
                                format!("fixed trip {} conflicts on resource {resource}", trip.id),
                            ));
                        }
                        Err(error) => return Err(error),
                    }
                }
                book = next;
            }
            state.old[p] = planned;
        }
        if !remaining_explicit.is_empty() {
            return Err(invalid("every explicitly frozen load must belong to the verified previous selection"));
        }
        if !remaining_acquired.is_empty() {
            return Err(invalid("Sim acquisition is absent from the private trip history"));
        }
        // Current input order is the registered tie-breaker, even if old orders were reordered.
        state.history.sort_by_key(|f| {
            (
                by_id[f.pour.as_str()],
                current.pours[by_id[f.pour.as_str()]]
                    .loads
                    .iter()
                    .position(|l| l.id == f.load)
                    .expect("preserved load"),
            )
        });
        Ok((state, book))
    }

    fn place(
        &self,
        book: &ReservationBook,
        p: usize,
        l: usize,
        t: usize,
        prior: Option<Time>,
    ) -> Result<Option<ReservationBook>> {
        let pour = &self.input.pours[p];
        let trip = &pour.loads[l].alternatives[t];
        if let Some(finish) = prior {
            let gap = i128::from(trip.discharge.0) - i128::from(finish.0);
            if gap < 0 || pour.max_gap_us.is_some_and(|max| gap > i128::from(max)) {
                return Ok(None);
            }
        }
        if self.fixed[p][l].is_some() {
            // Remaining phases already occupy the shared base book. No second reservation is made.
            return Ok(Some(book.clone()));
        }
        super::place(book, p, pour, l, t, prior)
    }

    fn replay(&self, base: &ReservationBook, selected: &Selection, omit: Option<usize>) -> Result<ReservationBook> {
        let mut book = base.clone();
        for (p, chosen) in selected.iter().enumerate() {
            if omit == Some(p) || self.completed[p] {
                continue;
            }
            let Some(chosen) = chosen else { continue };
            let mut prior = None;
            for (l, &t) in chosen.iter().enumerate() {
                book = self
                    .place(&book, p, l, t, prior)?
                    .ok_or_else(|| invalid("retained replan itinerary failed replay"))?;
                prior = Some(self.input.pours[p].loads[l].alternatives[t].finish);
            }
        }
        Ok(book)
    }

    fn prior_choices(&self, p: usize) -> Option<Vec<usize>> {
        let old = self.old[p].as_ref()?;
        self.input.pours[p]
            .loads
            .iter()
            .zip(old)
            .map(|(l, t)| l.alternatives.iter().position(|candidate| candidate == t))
            .collect()
    }

    fn retained(&self, selected: &Selection) -> Vec<FrozenTrip> {
        let admitted: BTreeSet<_> = self
            .input
            .pours
            .iter()
            .zip(selected)
            .filter_map(|(pour, picks)| picks.as_ref().map(|_| pour.id.as_str()))
            .collect();
        let mut retained = self.history.clone();
        for frozen in &mut retained {
            frozen.progresses = matches!(frozen.reason, FrozenReason::Started | FrozenReason::Completed)
                || admitted.contains(frozen.pour.as_str());
        }
        retained
    }

    fn could_free(&self, target: usize, incumbent: usize, selected: &[usize]) -> bool {
        let a = &self.input.pours[target];
        let b = &self.input.pours[incumbent];
        b.loads.iter().zip(selected).enumerate().any(|(l, (load, &t))| {
            if self.fixed[incumbent][l].is_some() || load.alternatives.len() < 2 {
                return false;
            }
            let old = &load.alternatives[t];
            a.loads.iter().flat_map(|l| &l.alternatives).any(|new| {
                let overlaps = |a: Time, b: Time, c: Time, d: Time| a < d && c < b;
                (old.truck == new.truck && overlaps(old.batch, old.returned, new.batch, new.returned))
                    || (old.plant == new.plant && overlaps(old.batch, old.depart, new.batch, new.depart))
                    || (a.pump == b.pump && overlaps(old.discharge, old.finish, new.discharge, new.finish))
            })
        })
    }
}

struct Constraint<'a> {
    check: Option<&'a dyn ReplanConstraint>,
    cost: usize,
    remaining: usize,
    verified: Option<Selection>,
}

impl<'a> Constraint<'a> {
    fn new(check: Option<&'a dyn ReplanConstraint>, input: &Instance) -> Result<Self> {
        let cost = check.map_or(0, |check| check.work_per_check(input));
        if check.is_some() && !(1..=1_000_000).contains(&cost) {
            return Err(invalid("rolling constraint work must be in 1..=1000000 units per check"));
        }
        Ok(Self { check, cost, remaining: 1_000_000, verified: None })
    }

    fn probe(&mut self, state: &State, selection: &Selection) -> Result<Option<bool>> {
        if self.remaining < self.cost {
            return Ok(None);
        }
        self.remaining -= self.cost;
        let allowed = self.check.map_or(Ok(true), |check| {
            // A future held trip must not inherit the preceding schedule's permission to advance.
            // Use exactly the progress context that this selection would save in its checkpoint.
            check.allows(&state.input, selection, &state.retained(selection))
        })?;
        if allowed {
            self.verified = Some(selection.clone());
        }
        Ok(Some(allowed))
    }

    fn verify(&self, selection: &Selection) -> Result<()> {
        // An accepted complete schedule is already checked. Failed later branches do not invalidate
        // that proof, and cannot force an extra unbudgeted predicate evaluation at the end.
        if self.verified.as_ref() != Some(selection) {
            return Err(invalid("final rolling selection differs from its last successful joint check"));
        }
        Ok(())
    }
}

struct Search<'a, 'c> {
    state: &'a State,
    sequence: Vec<(usize, usize)>,
    order: &'a [Vec<Vec<usize>>],
    selected: &'a Selection,
    constraint: &'a mut Constraint<'c>,
    remaining: usize,
    exhausted: bool,
}

impl Search<'_, '_> {
    fn visit(
        &mut self,
        book: &ReservationBook,
        chosen: &mut Vec<usize>,
        previous: Option<Time>,
    ) -> Result<Option<ReservationBook>> {
        let Some(&(p, l)) = self.sequence.get(chosen.len()) else {
            let mut selection = self.selected.clone();
            for (&(p, l), &t) in self.sequence.iter().zip(chosen.iter()) {
                if l == 0 {
                    selection[p] = Some(Vec::new());
                }
                selection[p].as_mut().expect("complete search pour").push(t);
            }
            return match self.constraint.probe(self.state, &selection)? {
                Some(true) => Ok(Some(book.clone())),
                Some(false) => Ok(None),
                None => {
                    self.exhausted = true;
                    Ok(None)
                }
            };
        };
        let previous = if l == 0 { None } else { previous };
        for &t in &self.order[p][l] {
            if self.remaining == 0 {
                self.exhausted = true;
                break;
            }
            self.remaining -= 1;
            if let Some(next) = self.state.place(book, p, l, t, previous)? {
                chosen.push(t);
                let finish = self.state.input.pours[p].loads[l].alternatives[t].finish;
                if let Some(result) = self.visit(&next, chosen, Some(finish))? {
                    return Ok(Some(result));
                }
                chosen.pop();
                if self.exhausted {
                    break;
                }
            }
        }
        Ok(None)
    }
}

struct Attempt {
    fit: Option<(ReservationBook, Vec<usize>)>,
    exhausted: bool,
}

fn insert(
    state: &State,
    book: &ReservationBook,
    pours: &[usize],
    order: &[Vec<Vec<usize>>],
    budget: &mut usize,
    selected: &Selection,
    constraint: &mut Constraint<'_>,
) -> Result<Attempt> {
    let allowance = (*budget).min(2048);
    let mut search = Search {
        state,
        sequence: pours.iter().flat_map(|&p| (0..state.input.pours[p].loads.len()).map(move |l| (p, l))).collect(),
        order,
        selected,
        constraint,
        remaining: allowance,
        exhausted: false,
    };
    let mut chosen = Vec::new();
    let fit = search.visit(book, &mut chosen, None)?.map(|book| (book, chosen));
    *budget -= allowance - search.remaining;
    Ok(Attempt { fit, exhausted: search.exhausted })
}

/// Revalidate a prior complete schedule, retain physical commitments, then warm-start and repair.
///
/// All previously selected pours retain their pump and ordered load identities/volumes in current.
/// Current alternatives explicitly define current timing/qualification support: withdrawing or changing
/// a frozen alternative holds its pour while retaining the original trip's occupancy and history.
/// Completed trips do not need to remain offered alternatives. New hard commitments describe OTHER
/// work/downtime; callers must not repeat the fixed trips as anonymous commitments.
///
/// Search is deterministic and capped at 32,768 candidate/replay units, with 2,048 per insertion.
/// Returned schedules have no execution authority and are not an optimum or HOS/weight certification.
pub fn replan(
    previous: &Instance,
    selected: &Selection,
    current: &Instance,
    freeze_until: Time,
    explicit_frozen: &BTreeSet<LoadKey>,
) -> Result<Report> {
    replay_previous(previous, selected)?;
    run(previous, selected, &[], current, freeze_until, explicit_frozen, RunMode::default())
}

/// Replan with joint conduct checks on warm starts, insertions and complete exchange combinations.
///
/// The initial selection receives the same physical replay as [`replan`]. The caller establishes its
/// historical conduct evidence separately. Every current probe includes all immutable frozen history,
/// even when its pour is held. A rejected frozen-only baseline retains the history and reports
/// [`HoldReason::FrozenConductConflict`]; it cannot be repaired by waitlisting new work. Search has a
/// separate shared million-unit conduct budget, whose exhaustion reports a search limit.
pub fn replan_with_constraint(
    previous: &Instance,
    selected: &Selection,
    current: &Instance,
    freeze_until: Time,
    explicit_frozen: &BTreeSet<LoadKey>,
    constraint: &dyn ReplanConstraint,
) -> Result<Report> {
    replay_previous(previous, selected)?;
    run(
        previous,
        selected,
        &[],
        current,
        freeze_until,
        explicit_frozen,
        RunMode { check: Some(constraint), acquired: None },
    )
}

/// Continue a verified replan without losing a held partial pour's immutable history.
///
/// The private checkpoint is derived by this module; edits to public report fields cannot alter it.
/// Held future trips never become completed loads merely because their planned clocks have elapsed.
/// A complete current schedule is treated as the next supplied Sim execution timetable. This does not
/// authenticate real execution or provide a persisted checkpoint decoder.
pub fn resume(
    previous: &Report,
    current: &Instance,
    freeze_until: Time,
    explicit_frozen: &BTreeSet<LoadKey>,
) -> Result<Report> {
    let prior = &previous.checkpoint;
    run(
        &prior.input,
        &prior.selection,
        &prior.retained,
        current,
        freeze_until,
        explicit_frozen,
        RunMode::default(),
    )
}

/// Continue an opaque verified checkpoint with the current joint conduct constraint.
///
/// This preserves [`resume`]'s immutable history and unconfirmed-start semantics. The constraint must
/// bind its own historical evidence to the verified checkpoint; editable public report fields are not
/// an authority for either history or assignments. [`Report::assess`] exposes the saved inputs safely.
pub fn resume_with_constraint(
    previous: &Report,
    current: &Instance,
    freeze_until: Time,
    explicit_frozen: &BTreeSet<LoadKey>,
    constraint: &dyn ReplanConstraint,
) -> Result<Report> {
    let prior = &previous.checkpoint;
    run(
        &prior.input,
        &prior.selection,
        &prior.retained,
        current,
        freeze_until,
        explicit_frozen,
        RunMode { check: Some(constraint), acquired: None },
    )
}

#[derive(Default)]
struct RunMode<'a> {
    check: Option<&'a dyn ReplanConstraint>,
    acquired: Option<&'a BTreeMap<LoadKey, Trip>>,
}

// Only the event runner can supply this execution boundary. Pending starts at the current tick
// remain mutable until every reveal has been applied and the complete selection revalidated.
pub(super) fn event_decision(
    previous: Option<&Report>,
    current: &Instance,
    acquired: &BTreeMap<LoadKey, Trip>,
) -> Result<Report> {
    let empty = vec![None; current.pours.len()];
    let (old, selected, retained) = match previous {
        Some(report) => {
            let prior = &report.checkpoint;
            (&prior.input, &prior.selection, prior.retained.as_slice())
        }
        None => (current, &empty, &[][..]),
    };
    run(
        old,
        selected,
        retained,
        current,
        current.as_of,
        &BTreeSet::new(),
        RunMode { check: None, acquired: Some(acquired) },
    )
}

fn run(
    previous: &Instance,
    selected: &Selection,
    retained: &[FrozenTrip],
    current: &Instance,
    freeze_until: Time,
    explicit_frozen: &BTreeSet<LoadKey>,
    mode: RunMode<'_>,
) -> Result<Report> {
    let (mut state, base) =
        State::prepare(previous, selected, retained, current, freeze_until, explicit_frozen, mode.acquired)?;
    let mut constraint = Constraint::new(mode.check, &state.input)?;
    let mut choices = vec![None; current.pours.len()];
    let mut waits = vec![None; current.pours.len()];
    let mut warm_started_pours = 0;
    let mut budget_limited = false;
    let mut budget = 32_768;
    let mut book = base.clone();
    let mut priority: Vec<_> = (0..current.pours.len()).collect();
    priority.sort_by_key(|&p| {
        (
            if state.fixed[p].iter().any(Option::is_some) {
                0
            } else if state.old[p].is_some() {
                1
            } else {
                2
            },
            current.pours[p].max_gap_us.is_none(),
        )
    });
    let order: Vec<Vec<Vec<usize>>> = state
        .input
        .pours
        .iter()
        .enumerate()
        .map(|(p, pour)| {
            pour.loads
                .iter()
                .enumerate()
                .map(|(l, load)| {
                    let mut indices: Vec<_> = (0..load.alternatives.len()).collect();
                    let old = state.old[p].as_ref().map(|v| &v[l]);
                    indices.sort_by_key(|&t| {
                        let trip = &load.alternatives[t];
                        (old != Some(trip), trip.discharge, trip.returned, &trip.id)
                    });
                    indices
                })
                .collect()
        })
        .collect();
    for &p in &priority {
        if state.completed[p] {
            choices[p] = Some(vec![0; current.pours[p].loads.len()]);
        }
    }
    if constraint.probe(&state, &choices)? != Some(true) {
        state.blocked = Some(HoldReason::FrozenConductConflict);
    }
    if state.blocked.is_none() {
        // Retain complete old itineraries before new requests consume their capacity.
        for &p in &priority {
            if state.completed[p] || !state.holds[p].is_empty() {
                continue;
            }
            let Some(old) = state.prior_choices(p) else { continue };
            let mut next = Some(book.clone());
            let mut prior = None;
            for (l, &t) in old.iter().enumerate() {
                let Some(calendar) = next.take() else { break };
                next = state.place(&calendar, p, l, t, prior)?;
                prior = Some(state.input.pours[p].loads[l].alternatives[t].finish);
                budget -= 1;
            }
            if let Some(next) = next {
                let mut candidate = choices.clone();
                candidate[p] = Some(old);
                match constraint.probe(&state, &candidate)? {
                    Some(true) => {
                        book = next;
                        choices = candidate;
                        warm_started_pours += 1;
                    }
                    Some(false) => {}
                    None => {
                        budget_limited = true;
                        waits[p] = Some(WaitReason::SearchLimit);
                    }
                }
            }
        }
        for &p in &priority {
            if choices[p].is_some() || !state.holds[p].is_empty() {
                continue;
            }
            let attempt = insert(&state, &book, &[p], &order, &mut budget, &choices, &mut constraint)?;
            budget_limited |= attempt.exhausted;
            if let Some((next, picks)) = attempt.fit {
                choices[p] = Some(picks);
                book = next;
            } else {
                waits[p] = Some(if attempt.exhausted {
                    WaitReason::SearchLimit
                } else {
                    WaitReason::InfeasibleWithPriorBookings
                });
            }
        }
        // A bounded joint search moves one complete admitted pour while retaining all fixed trips.
        for &target in &priority {
            if choices[target].is_some() || !state.holds[target].is_empty() {
                continue;
            }
            // Earlier repairs can free capacity without requiring another displacement.
            let direct = insert(&state, &book, &[target], &order, &mut budget, &choices, &mut constraint)?;
            budget_limited |= direct.exhausted;
            if let Some((next, picks)) = direct.fit {
                choices[target] = Some(picks);
                waits[target] = None;
                book = next;
                continue;
            }
            if direct.exhausted {
                waits[target] = Some(WaitReason::SearchLimit);
            }
            for &incumbent in &priority {
                let Some(old) = choices[incumbent].as_ref() else { continue };
                let can_reroute = state.input.pours[incumbent]
                    .loads
                    .iter()
                    .enumerate()
                    .any(|(l, load)| state.fixed[incumbent][l].is_none() && load.alternatives.len() > 1);
                if state.completed[incumbent]
                    || !can_reroute
                    || (constraint.check.is_none() && !state.could_free(target, incumbent, old))
                {
                    continue;
                }
                let cost = 1 + choices.iter().flatten().map(Vec::len).sum::<usize>();
                if budget < cost {
                    budget_limited = true;
                    waits[target] = Some(WaitReason::SearchLimit);
                    break;
                }
                budget -= cost;
                let retained = state.replay(&base, &choices, Some(incumbent))?;
                let attempt =
                    insert(&state, &retained, &[target, incumbent], &order, &mut budget, &choices, &mut constraint)?;
                budget_limited |= attempt.exhausted;
                if attempt.exhausted {
                    waits[target] = Some(WaitReason::SearchLimit);
                }
                if let Some((next, mut picks)) = attempt.fit {
                    let replacement = picks.split_off(current.pours[target].loads.len());
                    choices[target] = Some(picks);
                    choices[incumbent] = Some(replacement);
                    waits[target] = None;
                    book = next;
                    break;
                }
            }
        }
        // Verify every complete schedule against the fixed calendar used by search.
        let _verified = state.replay(&base, &choices, None)?;
        constraint.verify(&choices)?;
    }
    let mut outcomes = Vec::new();
    let mut changes = Vec::new();
    let mut complete_pour_yd3 = 0;
    for (p, pour) in state.input.pours.iter().enumerate() {
        let trips: Option<Vec<Trip>> =
            choices[p].as_ref().map(|ts| pour.loads.iter().zip(ts).map(|(l, t)| l.alternatives[*t].clone()).collect());
        let status = if state.completed[p] {
            Status::Completed
        } else if let Some(reason) = state.blocked {
            if state.holds[p].is_empty()
                || (reason == HoldReason::FrozenConductConflict
                    && !state.holds[p].iter().any(|hold| hold.reason == reason))
            {
                state.holds[p].push(hold(
                    reason,
                    None,
                    if reason == HoldReason::FrozenConductConflict {
                        "all new dispatch is withheld because the immutable conduct baseline is not supported"
                    } else {
                        "all new dispatch is withheld because immutable occupancy conflicts with the current hard calendar"
                    },
                ));
            }
            Status::Held
        } else if trips.is_some() {
            Status::Scheduled
        } else if !state.holds[p].is_empty() {
            Status::Held
        } else if state.fixed[p].iter().any(Option::is_some) {
            let reason = if waits[p] == Some(WaitReason::SearchLimit) {
                HoldReason::ContinuationSearchLimit
            } else {
                HoldReason::NoFeasibleContinuation
            };
            state.holds[p].push(hold(
                reason,
                None,
                "no complete continuation was found; fixed physical trips remain reserved",
            ));
            Status::Held
        } else {
            Status::Waitlisted
        };
        if let Some(old) = &state.old[p] {
            for (l, previous) in old.iter().enumerate() {
                let replacement = trips.as_ref().map(|ts| &ts[l]);
                if state.fixed[p][l].is_none() && replacement != Some(previous) {
                    changes.push(Change {
                        pour: pour.id.clone(),
                        load: pour.loads[l].id.clone(),
                        previous: previous.clone(),
                        replacement: replacement.cloned(),
                    });
                }
            }
        }
        if trips.is_some() {
            complete_pour_yd3 += volume(pour);
        }
        outcomes.push(Outcome {
            pour: pour.id.clone(),
            pump: pour.pump.clone(),
            status,
            trips,
            wait: waits[p],
            holds: std::mem::take(&mut state.holds[p]),
        });
    }
    let discharged_yd3 = state
        .history
        .iter()
        .filter(|f| f.progresses && f.trip.finish <= current.as_of)
        .map(|f| u128::from(f.volume_yd3))
        .sum();
    let frozen = state.retained(&choices);
    let checkpoint = Checkpoint { input: state.input, selection: choices, retained: frozen.clone() };
    Ok(Report {
        as_of: current.as_of,
        freeze_until,
        frozen,
        pours: outcomes,
        changes,
        complete_pour_yd3,
        discharged_yd3,
        warm_started_pours,
        budget_limited,
        dispatch_withheld: state.blocked.is_some(),
        checkpoint,
    })
}
