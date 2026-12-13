//! Whole-pour insertion and an exhaustive small-instance oracle over supplied Sim trips (plan §19.6).
//! A truck is occupied through return, a plant bay through departure, and a pump through discharge.

/// Shared driver assignments and complete joint hours-of-service histories for generated routes.
pub mod drivers;
/// Exact supplied contract consequences derived from actual dispatch execution.
pub mod economics;
/// Measured-load and complete-journey qualification of original ticketed route candidates.
pub mod load_limits;
mod repair;
pub mod replan;
/// Event-driven execution of bounded, supplied timing/capacity Sim scenarios.
pub mod simulate;
/// Supplied returned-inventory custody qualification for fresh dispatch snapshots.
pub mod returns;
pub mod routes;
/// Deterministic execution of finite supplied route scenarios, with actual lifecycle events.
pub mod simulation;
pub mod tickets;
pub use repair::{Exchange, Repair};

use crate::refusal::RefusalCode;
use crate::reservation::{Allocation, Event, Holder, Operation, ReservationBook};
use crate::time::{ConcreteTime as Time, Interval};
use crate::units::{Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

/// Resource class used to validate the three independently occupied trip phases.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// A plant's interchangeable batching bays.
    Plant,
    /// One identified mixer truck.
    Truck,
    /// One identified site pump.
    Pump,
}

/// A hard occupancy observed at the decision, including work already in progress.
#[derive(Clone)]
pub struct Commitment {
    /// Identity of the occupied resource.
    pub resource: String,
    /// Full service interval, which can straddle the decision.
    pub window: Interval<Time>,
    /// Simultaneous capacity taken during the interval.
    pub slots: u64,
}

/// A fully timed alternative for a single load. Route and qualification evidence are supplied assumptions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Trip {
    /// Scenario identity, unique within this load.
    pub id: String,
    /// Qualified batching plant.
    pub plant: String,
    /// Qualified mixer truck returning to service after this trip.
    pub truck: String,
    /// Start of batching and truck occupation.
    pub batch: Time,
    /// Plant bay released.
    pub depart: Time,
    /// Pump occupation starts.
    pub discharge: Time,
    /// Pump released.
    pub finish: Time,
    /// Truck available for another trip.
    pub returned: Time,
}

/// A requested load in the customer's discharge sequence.
#[derive(Clone)]
pub struct Load {
    /// Identity within this pour.
    pub id: String,
    /// Whole cubic yards delivered by any alternative for this load.
    pub volume_yd3: u64,
    /// Candidate trips with their own plant, truck and absolute phase times.
    pub alternatives: Vec<Trip>,
}

/// A tender that must be scheduled completely, in the stated load order.
#[derive(Clone)]
pub struct Pour<L = Load> {
    /// Stable customer-order identity.
    pub id: String,
    /// Shared site pump.
    pub pump: String,
    /// All discharges must fit inside this interval.
    pub window: Interval<Time>,
    /// Maximum idle microseconds between consecutive discharges; absent for a non-continuous pour.
    pub max_gap_us: Option<u64>,
    /// Customer's required discharge sequence.
    pub loads: Vec<L>,
}

/// Complete finite dispatch decision instance.
#[derive(Clone)]
pub struct Instance<L = Load> {
    /// Decision time.
    pub as_of: Time,
    /// Resource identity, physical class and slot capacity.
    pub resources: BTreeMap<String, (Kind, u64)>,
    /// Hard capacity the planner must preserve.
    pub commitments: Vec<Commitment>,
    /// Stable priority within continuous and ordinary tenders.
    pub pours: Vec<Pour<L>>,
}

/// An index into each ordered load's alternatives. A missing selection waitlists the whole pour.
pub type Selection = Vec<Option<Vec<usize>>>;

/// A deterministic feasibility check on a complete tentative schedule, including fixed external work.
///
/// Checks run only after whole pour itineraries have been assembled. Insertion order is not time order;
/// implementations must evaluate the selected duties together and must not retain state between probes.
/// Returning false withholds that combination. Malformed evidence must return an error instead.
pub trait ScheduleConstraint {
    /// Evaluate the entire supplied selection, including any fixed duties represented by this constraint.
    fn allows(&self, input: &Instance, selection: &Selection) -> Result<bool>;

    /// Conservative work units for one check, including all baseline and selected records visited.
    /// The planner budgets these independently from capacity probes, and includes them in the oracle bound.
    fn work_per_check(&self, input: &Instance) -> usize;
}

struct Constraint<'a> {
    check: Option<&'a dyn ScheduleConstraint>,
    cost: usize,
    remaining: usize,
}

impl Constraint<'_> {
    fn allows(&self, input: &Instance, selection: &Selection) -> Result<bool> {
        self.check.map_or(Ok(true), |check| check.allows(input, selection))
    }

    fn probe(&mut self, input: &Instance, selection: &Selection) -> Result<Option<bool>> {
        if self.remaining < self.cost {
            return Ok(None);
        }
        self.remaining -= self.cost;
        self.allows(input, selection).map(Some)
    }
}

/// Why insertion left a whole pour unallocated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitReason {
    /// No feasible combination for this pour given previously inserted pours and frozen capacity.
    InfeasibleWithPriorBookings,
    /// The bounded insertion search ended before all alternatives could be checked.
    SearchLimit,
}

/// Exact benchmark for the supplied finite alternatives.
pub struct Optimum {
    /// Best all-or-nothing plan found by enumerating every combination.
    pub selection: Selection,
    /// Cubic yards served.
    pub volume_yd3: u128,
    /// Number of combinations in the finite search space, including waitlisting.
    pub combinations: u64,
}

/// A feasible insertion schedule and its optional exact small-instance benchmark.
pub struct Report {
    /// Chosen alternatives, indexed in original input order.
    pub selection: Selection,
    /// Waitlist reason per pour, absent for accepted pours.
    pub wait: Vec<Option<WaitReason>>,
    /// Total served volume of complete pours.
    pub volume_yd3: u128,
    /// Bounded rerouting benchmark that retains every initially admitted pour.
    pub repair: Repair,
    /// None when the precomputed enumeration work bound exceeds the small-instance budget.
    pub optimum: Option<Optimum>,
}

fn invalid(message: impl Into<String>) -> UnitError {
    UnitError::new(RefusalCode::InfeasibleAction, message)
}

fn unique(names: &mut BTreeSet<String>, id: &str, kind: &str) -> Result<()> {
    if id.trim().is_empty() || !names.insert(id.into()) {
        return Err(invalid(format!("{kind} requires a nonblank unique id: {id:?}")));
    }
    Ok(())
}

fn occupy(book: &mut ReservationBook, id: String, resource: &str, interval: Interval<Time>, slots: u64) -> Result<()> {
    let allocation = Allocation {
        id: id.clone(),
        service: interval,
        slots: BTreeMap::from([(resource.to_owned(), slots)]),
        cancellable: false,
        holder: Holder::Order(id.clone()),
    };
    book.apply(Event { id, at: book.clock(), operation: Operation::Book(allocation) })?;
    Ok(())
}

impl Instance {
    fn validate(&self) -> Result<ReservationBook> {
        if self.commitments.len() > 512 || self.resources.len() > 512 || self.pours.len() > 128 {
            return Err(invalid("dispatch instance exceeds 512 resources, 512 commitments or 128 pours"));
        }
        for (kind, slots) in self.resources.values() {
            if *kind != Kind::Plant && *slots != 1 {
                return Err(invalid("each identified truck and pump has one slot"));
            }
        }
        let capacity = self.resources.iter().map(|(r, (_, n))| (r.clone(), *n)).collect();
        let mut book = ReservationBook::new(self.as_of, capacity)?;
        for (i, claim) in self.commitments.iter().enumerate() {
            let cap = self.resources.get(&claim.resource).ok_or_else(|| invalid("unknown committed resource"))?.1;
            if claim.slots == 0 || claim.slots > cap {
                return Err(invalid("invalid frozen slot count"));
            }
            if *claim.window.end() > self.as_of {
                let start = self.as_of.max(*claim.window.start());
                let remaining = Interval::new(start, *claim.window.end()).expect("nonempty future occupancy");
                occupy(&mut book, format!("frozen:{i}"), &claim.resource, remaining, claim.slots)?;
            }
        }
        let mut pours = BTreeSet::new();
        let mut total_loads = 0;
        let mut total_trips = 0;
        for p in &self.pours {
            unique(&mut pours, &p.id, "pour")?;
            self.require(&p.pump, Kind::Pump)?;
            if p.loads.is_empty() || p.loads.len() > 64 {
                return Err(invalid("each pour requires 1..=64 loads"));
            }
            total_loads += p.loads.len();
            let mut loads = BTreeSet::new();
            for l in &p.loads {
                unique(&mut loads, &l.id, "load")?;
                if l.volume_yd3 == 0 {
                    return Err(invalid("load volume must be positive"));
                }
                total_trips += l.alternatives.len();
                if total_loads > 256 || total_trips > 2048 {
                    return Err(invalid("dispatch instance exceeds 256 loads or 2048 alternatives"));
                }
                let mut choices = BTreeSet::new();
                for t in &l.alternatives {
                    unique(&mut choices, &t.id, "alternative")?;
                    self.require(&t.plant, Kind::Plant)?;
                    self.require(&t.truck, Kind::Truck)?;
                    if !(t.batch < t.depart
                        && t.depart <= t.discharge
                        && t.discharge < t.finish
                        && t.finish <= t.returned)
                    {
                        return Err(invalid(format!("invalid trip chronology for {}/{}/{}", p.id, l.id, t.id)));
                    }
                }
            }
        }
        Ok(book)
    }
}

impl<L> Instance<L> {
    fn require(&self, id: &str, kind: Kind) -> Result<()> {
        if self.resources.get(id).is_some_and(|(k, _)| *k == kind) {
            Ok(())
        } else {
            Err(invalid(format!("expected a registered {kind:?} named {id:?}")))
        }
    }
}

fn place(
    book: &ReservationBook,
    pour_index: usize,
    pour: &Pour,
    load: usize,
    candidate: usize,
    previous: Option<Time>,
) -> Result<Option<ReservationBook>> {
    let trip = &pour.loads[load].alternatives[candidate];
    if trip.batch < book.clock() || trip.discharge < *pour.window.start() || trip.finish > *pour.window.end() {
        return Ok(None);
    }
    if let Some(finish) = previous {
        let gap = i128::from(trip.discharge.0) - i128::from(finish.0);
        if gap < 0 || pour.max_gap_us.is_some_and(|max| gap > i128::from(max)) {
            return Ok(None);
        }
    }
    let phases = [
        (&trip.plant, trip.batch, trip.depart),
        (&trip.truck, trip.batch, trip.returned),
        (&pour.pump, trip.discharge, trip.finish),
    ];
    let mut next = book.clone();
    for (phase, (resource, start, end)) in phases.into_iter().enumerate() {
        let window = Interval::new(start, end).expect("validated positive trip phase");
        match occupy(&mut next, format!("trip:{pour_index}:{load}:{phase}"), resource, window, 1) {
            Ok(()) => {}
            Err(e) if e.code == RefusalCode::CapacityDoubleAllocated => return Ok(None),
            Err(e) => return Err(e),
        }
    }
    Ok(Some(next))
}

// A joint search can restore one displaced tender while admitting another. Each new pour starts
// its own continuity chain; the book is shared by all of the loads searched so far.
struct Insertion<'a, 'c> {
    input: &'a Instance,
    sequence: Vec<(usize, usize)>,
    order: &'a [Vec<Vec<usize>>],
    retained: &'a Selection,
    constraint: &'a mut Constraint<'c>,
    budget: usize,
    exhausted: bool,
}

impl Insertion<'_, '_> {
    fn search(
        &mut self,
        book: &ReservationBook,
        chosen: &mut Vec<usize>,
        previous: Option<Time>,
    ) -> Result<Option<ReservationBook>> {
        if self.constraint.remaining < self.constraint.cost {
            self.exhausted = true;
            return Ok(None);
        }
        let Some(&(p, load)) = self.sequence.get(chosen.len()) else {
            let mut selection = self.retained.clone();
            for (&(p, load), &candidate) in self.sequence.iter().zip(chosen.iter()) {
                if load == 0 {
                    selection[p] = Some(Vec::new());
                }
                selection[p].as_mut().expect("each searched pour begins with its first load").push(candidate);
            }
            return match self.constraint.probe(self.input, &selection)? {
                Some(true) => Ok(Some(book.clone())),
                Some(false) => Ok(None),
                None => {
                    self.exhausted = true;
                    Ok(None)
                }
            };
        };
        let pour = &self.input.pours[p];
        let previous = if load == 0 { None } else { previous };
        for &candidate in &self.order[p][load] {
            if self.budget == 0 {
                self.exhausted = true;
                break;
            }
            self.budget -= 1;
            if let Some(next) = place(book, p, pour, load, candidate, previous)? {
                chosen.push(candidate);
                let finish = pour.loads[load].alternatives[candidate].finish;
                if let Some(finished) = self.search(&next, chosen, Some(finish))? {
                    return Ok(Some(finished));
                }
                chosen.pop();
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
    input: &Instance,
    book: &ReservationBook,
    pours: &[usize],
    order: &[Vec<Vec<usize>>],
    remaining: &mut usize,
    retained: &Selection,
    constraint: &mut Constraint<'_>,
) -> Result<Attempt> {
    let sequence = pours.iter().flat_map(|&p| (0..input.pours[p].loads.len()).map(move |l| (p, l))).collect();
    let budget = (*remaining).min(2_048);
    let mut search = Insertion { input, sequence, order, retained, constraint, budget, exhausted: false };
    let mut chosen = Vec::new();
    let fit = search.search(book, &mut chosen, None)?.map(|book| (book, chosen));
    *remaining -= budget - search.budget;
    Ok(Attempt { fit, exhausted: search.exhausted })
}

fn volume(pour: &Pour) -> u128 {
    pour.loads.iter().map(|l| u128::from(l.volume_yd3)).sum()
}

// A radix per pour: zero waits, the other digits select a Cartesian product of trip alternatives.
// This enumeration is independent of the insertion traversal and its candidate ordering.
fn oracle(input: &Instance, frozen: &ReservationBook, constraint: &Constraint<'_>) -> Result<Option<Optimum>> {
    let mut radices = Vec::new();
    let mut combinations = 1u64;
    let loads: usize = input.pours.iter().map(|p| p.loads.len()).sum();
    for p in &input.pours {
        let mut choices = if p.loads.iter().any(|l| l.alternatives.is_empty()) { 0u64 } else { 1u64 };
        for l in &p.loads {
            choices = choices.saturating_mul(l.alternatives.len() as u64);
        }
        let radix = choices.saturating_add(1);
        combinations = combinations.saturating_mul(radix);
        radices.push(radix);
    }
    let effort = combinations.saturating_mul(
        (loads.max(1) as u64)
            .saturating_mul((1 + input.commitments.len() + 3 * loads) as u64)
            .saturating_add(constraint.cost as u64),
    );
    if effort > 1_000_000 {
        return Ok(None);
    }
    let mut best = Optimum { selection: vec![None; input.pours.len()], volume_yd3: 0, combinations };
    for mut code in 1..combinations {
        let mut book = frozen.clone();
        let mut selected = vec![None; input.pours.len()];
        let mut served = 0;
        let mut feasible = true;
        for (p, pour) in input.pours.iter().enumerate() {
            let digit = code % radices[p];
            code /= radices[p];
            if digit == 0 {
                continue;
            }
            let mut trip_code = digit - 1;
            let mut chain = Vec::new();
            let mut previous = None;
            for (l, load) in pour.loads.iter().enumerate() {
                let n = load.alternatives.len() as u64;
                let t = (trip_code % n) as usize;
                trip_code /= n;
                let Some(next) = place(&book, p, pour, l, t, previous)? else {
                    feasible = false;
                    break;
                };
                book = next;
                previous = Some(load.alternatives[t].finish);
                chain.push(t);
            }
            if !feasible {
                break;
            }
            served += volume(pour);
            selected[p] = Some(chain);
        }
        if feasible && served > best.volume_yd3 && constraint.allows(input, &selected)? {
            best.volume_yd3 = served;
            best.selection = selected;
        }
    }
    Ok(Some(best))
}

/// Insert continuous pours first and backtrack within each pour to find its first complete feasible chain.
/// The exhaustive oracle maximizes completed cubic yards over exactly the same supplied alternatives.
pub fn plan(input: &Instance) -> Result<Report> {
    plan_checked(input, None)
}

/// Plan with a joint schedule constraint applied to insertion, whole-pour repair and exact enumeration.
/// The empty selection must satisfy the constraint: a fixed invalid itinerary cannot be repaired by
/// pretending that waitlisting new work fixes it. The constraint has a separate million-unit work budget;
/// exhausted checks report search limits, never proven infeasibility.
pub fn plan_with_constraint(input: &Instance, constraint: &dyn ScheduleConstraint) -> Result<Report> {
    plan_checked(input, Some(constraint))
}

fn plan_checked(input: &Instance, check: Option<&dyn ScheduleConstraint>) -> Result<Report> {
    let frozen = input.validate()?;
    let cost = check.map_or(0, |check| check.work_per_check(input));
    if check.is_some() && !(1..=1_000_000).contains(&cost) {
        return Err(invalid("schedule constraint work must be in 1..=1000000 units per check"));
    }
    let mut constraint = Constraint { check, cost, remaining: 1_000_000 };
    let mut book = frozen.clone();
    let mut priority: Vec<_> = (0..input.pours.len()).collect();
    priority.sort_by_key(|i| input.pours[*i].max_gap_us.is_none());
    let mut selection = vec![None; input.pours.len()];
    if constraint.probe(input, &selection)? != Some(true) {
        return Err(invalid("fixed schedule violates the supplied joint constraint"));
    }
    let mut wait = vec![None; input.pours.len()];
    let mut volume_yd3 = 0;
    let mut total_budget = 16_384;
    let order: Vec<_> = input
        .pours
        .iter()
        .map(|pour| {
            pour.loads
                .iter()
                .map(|l| {
                    let mut ids: Vec<_> = (0..l.alternatives.len()).collect();
                    ids.sort_by_key(|i| {
                        let t = &l.alternatives[*i];
                        (t.discharge, t.returned, &t.id)
                    });
                    ids
                })
                .collect()
        })
        .collect();
    for &p in &priority {
        let attempt = insert(input, &book, &[p], &order, &mut total_budget, &selection, &mut constraint)?;
        if let Some((next, chosen)) = attempt.fit {
            volume_yd3 += volume(&input.pours[p]);
            selection[p] = Some(chosen);
            book = next;
        } else {
            wait[p] =
                Some(if attempt.exhausted { WaitReason::SearchLimit } else { WaitReason::InfeasibleWithPriorBookings });
        }
    }
    let repair = repair::improve(input, &frozen, book, &priority, &order, &selection, &mut constraint)?;
    Ok(Report { selection, wait, volume_yd3, repair, optimum: oracle(input, &frozen, &constraint)? })
}
