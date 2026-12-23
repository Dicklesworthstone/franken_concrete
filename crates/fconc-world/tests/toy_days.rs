//! Two toy days that can be solved exactly: GATE-DSP-CEIL-01, criteria (a) to (d) (plan §44.21 and §44.22, BD-108).
//!
//! One plant, a few trucks, one pour or two, time in slots. A trip takes 2, 4 or 6 slots, at odds of 5, 3 and 2 in ten,
//! and nobody knows which until the truck arrives. The crew places a load in 2 slots, and the empty truck is back 2 slots
//! later. A slot costs 100 when the crew has nothing to place, and 40 for each loaded truck that waits.
//!
//! The *surprise* of a slot is its cost plus an estimate of what the rest of the day costs, minus the exact expectation
//! of that sum just before. It averages zero for every dispatcher without foresight, whatever the estimate is. So a
//! solver that knows every trip and pays for its surprises is a floor on the cost of every honest dispatcher.
//!
//! `planning/integrate/reality_check/dispatch_ceiling.py` says the same in Python, and the numbers of the fixed days
//! below come from it. The costs are invented: nothing here is evidence about a real plant.

use fconc_world::draws::{Stream, draw, share};
use std::collections::{HashMap, HashSet};

const TRIPS: [u8; 3] = [2, 4, 6];
const ODDS: [f64; 3] = [0.5, 0.3, 0.2];
const IDLE: f64 = 100.0;
const WAIT: f64 = 40.0;

/// One pour with ten loads and four trucks. The other pour is over before it begins.
const ONE: [Pour; 2] = [Pour::new(3, 10), Pour::new(0, 0)];
/// Two pours with four loads each, three trucks between them.
const TWO: [Pour; 2] = [Pour::new(3, 4), Pour::new(6, 4)];

/// What an honest dispatcher knows of a pour at the start of a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Pour {
    /// Slots until the crew wants the first load.
    until: u8,
    /// Loads that have not left the plant.
    unsent: u8,
    /// Trucks on the road, by how many slots ago they left.
    road: [u8; 6],
    /// Loaded trucks waiting at the site.
    line: u8,
    /// Slots until the load being placed is done.
    placing: u8,
    /// Empty trucks on their way: those just freed, and those freed a slot before.
    back: [u8; 2],
}

impl Pour {
    const fn new(until: u8, unsent: u8) -> Self {
        Self { until, unsent, road: [0; 6], line: 0, placing: 0, back: [0; 2] }
    }

    fn on_the_road(&self) -> u8 {
        self.road.iter().sum()
    }

    fn done(&self) -> bool {
        self.unsent + self.on_the_road() + self.line + self.placing == 0
    }

    fn busy(&self) -> u8 {
        self.on_the_road() + self.line + u8::from(self.placing > 0) + self.back[0] + self.back[1]
    }

    /// The slot in which `sent` trucks leave and `arrive` get there, with `road` still on their way: cost, next state.
    fn after(&self, sent: u8, arrive: u8, road: [u8; 6]) -> (f64, Self) {
        let (mut line, mut placing, mut freed) = (self.line + arrive, self.placing, 0);
        if placing > 0 {
            placing -= 1;
            freed = u8::from(placing == 0);
        }
        if self.until == 0 && placing == 0 && line > 0 {
            line -= 1;
            placing = 2;
        }
        let next = Self {
            until: self.until.saturating_sub(1),
            unsent: self.unsent - sent,
            road,
            line,
            placing,
            back: [freed, self.back[0]],
        };
        let idle = self.until == 0 && placing == 0 && next.unsent + next.on_the_road() > 0;
        (WAIT * f64::from(line) + if idle { IDLE } else { 0.0 }, next)
    }
}

/// How many trucks may leave now for each pour. When nothing else would ever happen, somebody has to leave.
fn choices(pours: &[Pour; 2], fleet: u8) -> Vec<[u8; 2]> {
    let busy = pours[0].busy() + pours[1].busy();
    let free = fleet - busy;
    let moves = busy > 0 || pours.iter().any(|pour| pour.until > 0);
    let mut all = Vec::new();
    for one in 0..=free.min(pours[0].unsent) {
        for other in 0..=(free - one).min(pours[1].unsent) {
            if moves || one + other > 0 {
                all.push([one, other]);
            }
        }
    }
    all
}

/// Every way a slot can go for a pour: chance, cost, next state. Trucks that left together are counted together.
fn ways(pour: &Pour, sent: u8, odds: [f64; 3]) -> Vec<(f64, f64, Pour)> {
    let mut road = pour.road;
    road[0] += sent;
    let longer = |slots: usize| (0..3).filter(|n| usize::from(TRIPS[*n]) > slots).map(|n| odds[n]).sum::<f64>();
    let mut all = vec![(1.0, 0, [0_u8; 6])];
    for (gone, trucks) in road.into_iter().enumerate().filter(|(_, trucks)| *trucks > 0) {
        let ends = 1.0 - longer(gone + 1) / longer(gone);
        let mut next = Vec::new();
        for (chance, arrive, still) in all {
            for here in 0..=trucks {
                let rest = trucks - here;
                let picks = (0..here).fold(1.0, |c, n| c * f64::from(trucks - n) / f64::from(n + 1));
                let part = picks * ends.powi(i32::from(here)) * (1.0 - ends).powi(i32::from(rest));
                if part > 0.0 {
                    let mut still = still;
                    if rest > 0 {
                        still[gone + 1] += rest;
                    }
                    next.push((chance * part, arrive + here, still));
                }
            }
        }
        all = next;
    }
    let slot = |(chance, arrive, still)| {
        let (cost, next) = pour.after(sent, arrive, still);
        (chance, cost, next)
    };
    all.into_iter().map(slot).collect()
}

/// The same slot truck by truck, as the simulator moves them: each trip on its own, given that it has not ended yet.
fn truck_by_truck(pour: &Pour, sent: u8) -> Vec<(f64, f64, Pour)> {
    let mut trucks: Vec<u8> = vec![0; usize::from(sent)];
    for (gone, count) in (0_u8..).zip(pour.road) {
        trucks.extend((0..count).map(|_| gone));
    }
    let mut all = vec![(1.0, 0, [0_u8; 6])];
    for gone in trucks {
        let possible: Vec<usize> = (0..3).filter(|n| TRIPS[*n] > gone).collect();
        let whole: f64 = possible.iter().map(|n| ODDS[*n]).sum();
        let mut next = Vec::new();
        for (chance, arrive, still) in all {
            for n in &possible {
                let mut now = (chance * ODDS[*n] / whole, arrive, still);
                if TRIPS[*n] == gone + 1 {
                    now.1 += 1;
                } else {
                    now.2[usize::from(gone + 1)] += 1;
                }
                next.push(now);
            }
        }
        all = next;
    }
    let slot = |(chance, arrive, still)| {
        let (cost, next) = pour.after(sent, arrive, still);
        (chance, cost, next)
    };
    all.into_iter().map(slot).collect()
}

/// Where an estimate of the rest of a day comes from.
#[derive(Clone, Copy, PartialEq)]
enum By {
    /// The best there is for this pour alone.
    Best,
    /// What the rolling rule goes on to pay.
    Rolling,
    /// A guess that nobody worked out.
    Guess,
}

/// An estimate of what a pour still costs when it has the fleet for itself and pays rent for each truck and slot until
/// the slot `end`.
struct Estimate {
    by: By,
    fleet: u8,
    rent: f64,
    end: u8,
    odds: [f64; 3],
    values: HashMap<(Pour, u8), f64>,
    means: HashMap<(Pour, u8, u8), f64>,
}

impl Estimate {
    fn new(by: By, fleet: u8) -> Self {
        Self { by, fleet, rent: 0.0, end: 0, odds: ODDS, values: HashMap::new(), means: HashMap::new() }
    }

    fn with_rent(fleet: u8, rent: f64, end: u8) -> Self {
        Self { rent, end, ..Self::new(By::Best, fleet) }
    }

    /// How many trucks may leave. While rent runs a pour may wait with none, because the others may have them.
    fn may_send(&self, pour: &Pour, slot: u8) -> std::ops::RangeInclusive<u8> {
        let (busy, must) = (pour.busy(), slot >= self.end && pour.until == 0);
        u8::from(must && busy == 0)..=(self.fleet - busy).min(pour.unsent)
    }

    fn value(&mut self, pour: &Pour, slot: u8) -> f64 {
        let slot = slot.min(self.end);
        if pour.done() && (slot == self.end || pour.busy() == 0) {
            return 0.0;
        }
        if let Some(known) = self.values.get(&(*pour, slot)) {
            return *known;
        }
        let value = match self.by {
            By::Best => {
                let rent = if slot < self.end { self.rent } else { 0.0 };
                self.may_send(pour, slot)
                    .map(|sent| rent * f64::from(pour.busy() + sent) + self.mean(pour, slot, sent))
                    .fold(f64::INFINITY, f64::min)
            }
            By::Rolling => self.mean(pour, slot, rolling(self.fleet, pour, &[])),
            By::Guess => 45.0 * f64::from(pour.unsent) + 25.0 * f64::from(pour.on_the_road()),
        };
        self.values.insert((*pour, slot), value);
        value
    }

    /// The exact expectation of a slot's cost and the value of where it leads.
    fn mean(&mut self, pour: &Pour, slot: u8, sent: u8) -> f64 {
        let key = (*pour, slot.min(self.end), sent);
        if let Some(known) = self.means.get(&key) {
            return *known;
        }
        let all = ways(pour, sent, self.odds);
        let mean = all.iter().map(|(chance, cost, next)| chance * (cost + self.value(next, slot + 1))).sum();
        self.means.insert(key, mean);
        mean
    }

    /// The surprise of a slot that went one way.
    fn surprise(&mut self, pour: &Pour, slot: u8, sent: u8, (cost, next): (f64, &Pour)) -> f64 {
        cost + self.value(next, slot + 1) - self.mean(pour, slot, sent)
    }

    /// What the pours cost together, by this estimate alone: each by itself, with the rent of the whole fleet given back.
    fn apart(&mut self, pours: &[Pour; 2], slot: u8) -> f64 {
        let back = self.rent * f64::from(self.fleet) * f64::from(self.end.saturating_sub(slot));
        self.value(&pours[0], slot) + self.value(&pours[1], slot) - back
    }
}

/// The least that a dispatcher without foresight can expect to pay.
fn optimum(pours: [Pour; 2], fleet: u8, known: &mut HashMap<[Pour; 2], f64>) -> f64 {
    if pours[0].done() && pours[1].done() {
        return 0.0;
    }
    if let Some(value) = known.get(&pours) {
        return *value;
    }
    let mut least = f64::INFINITY;
    for [one, other] in choices(&pours, fleet) {
        let mut mean = 0.0;
        for (chance, cost, next) in ways(&pours[0], one, ODDS) {
            for (also, too, then) in ways(&pours[1], other, ODDS) {
                mean += chance * also * (cost + too + optimum([next, then], fleet, known));
            }
        }
        least = least.min(mean);
    }
    known.insert(pours, least);
    least
}

/// A pour whose trips are known: for each truck on the road, how long ago it left and how long it takes.
type Known = (Pour, [(u8, u8); 4]);
/// How many trucks go out now, from the fleet, the pour and the trips.
type Rule = fn(u8, &Pour, &[u8]) -> u8;

/// A solver that knows every trip in advance and pays `weight` times its surprises.
struct Foresight<'a> {
    trips: [&'a [u8]; 2],
    fleet: u8,
    weight: f64,
    estimate: &'a mut Estimate,
    known: HashMap<([Known; 2], u8), f64>,
    /// How many more states it may open. After that it takes the best bound it can prove.
    left: usize,
}

impl Foresight<'_> {
    fn slot(&mut self, side: usize, (pour, road): &Known, slot: u8, sent: u8) -> (f64, Known) {
        let next_load = self.trips[side].len() - usize::from(pour.unsent);
        let leaving = self.trips[side][next_load..].iter().take(usize::from(sent)).map(|trip| (0, *trip));
        let mut trucks: Vec<(u8, u8)> = road.iter().copied().filter(|(_, trip)| *trip > 0).chain(leaving).collect();
        for truck in &mut trucks {
            truck.0 += 1;
        }
        let before = trucks.len();
        trucks.retain(|(gone, trip)| gone < trip);
        trucks.sort_unstable();
        let (mut counts, mut still) = ([0; 6], [(0, 0); 4]);
        for (place, truck) in still.iter_mut().zip(&trucks) {
            *place = *truck;
            counts[usize::from(truck.0)] += 1;
        }
        let (cost, next) = pour.after(sent, (before - trucks.len()) as u8, counts);
        let paid = match self.weight {
            0.0 => cost,
            weight => cost - weight * self.estimate.surprise(pour, slot, sent, (cost, &next)),
        };
        (paid, (next, still))
    }

    /// The cheapest rest of the day. Out of states, it is a floor under that.
    ///
    /// Without its surprise a slot costs its expectation less the value it leads to. Along any path those add up to the
    /// value at the start and what each choice loses against the best one. That loss is never below zero when the
    /// estimate is [`By::Best`], and with rent it is at least the rent of the trucks in use, taken off again.
    fn rest(&mut self, pours: [Known; 2], slot: u8) -> f64 {
        let plain = pours.map(|(pour, _)| pour);
        if plain[0].done() && plain[1].done() {
            return 0.0;
        }
        let key = (pours, slot.min(self.estimate.end));
        if let Some(value) = self.known.get(&key) {
            return *value;
        }
        if self.left == 0 {
            assert!(self.weight == 0.0 || self.estimate.by == By::Best, "no bound is proven for this estimate");
            return if self.weight == 0.0 { 0.0 } else { self.weight * self.estimate.apart(&plain, slot) };
        }
        self.left -= 1;
        let mut least = f64::INFINITY;
        for [one, other] in choices(&plain, self.fleet) {
            let (first, next) = self.slot(0, &pours[0], slot, one);
            let (second, then) = self.slot(1, &pours[1], slot, other);
            least = least.min(first + second + self.rest([next, then], slot + 1));
        }
        self.known.insert(key, least);
        least
    }
}

/// The cheapest day for somebody who knows every trip and pays `weight` times the surprises, opening `most` states.
fn foresight(pours: [Pour; 2], trips: [&[u8]; 2], estimate: &mut Estimate, weight: f64, most: usize) -> f64 {
    let fleet = estimate.fleet;
    let mut solver = Foresight { trips, fleet, weight, estimate, known: HashMap::new(), left: most };
    solver.rest(pours.map(|pour| (pour, [(0, 0); 4])), 0)
}

/// As many trucks as asked for, or as near as the rules allow.
fn near(fleet: u8, pour: &Pour, wanted: i32) -> u8 {
    let all = Estimate::new(By::Best, fleet).may_send(pour, 0);
    u8::try_from(wanted.clamp(i32::from(*all.start()), i32::from(*all.end()))).expect("a few trucks")
}

/// Loads on the road, in line and being placed.
fn under_way(pour: &Pour) -> i32 {
    i32::from(pour.on_the_road() + pour.line) + i32::from(pour.placing > 0)
}

/// Keeps three loads under way.
fn rolling(fleet: u8, pour: &Pour, _: &[u8]) -> u8 {
    near(fleet, pour, 3 - under_way(pour))
}

/// Sends whatever it has.
fn greedy(fleet: u8, pour: &Pour, _: &[u8]) -> u8 {
    near(fleet, pour, i32::from(fleet))
}

/// FX-DSP-PEEK-01: looks up the next trip, and sends slow ones early and quick ones late.
fn peeking(fleet: u8, pour: &Pour, trips: &[u8]) -> u8 {
    let goal = |trip: &u8| 3 + i32::from(*trip) / 2 - 2;
    let ready = (0..).zip(trips).take_while(|(sent, trip)| under_way(pour) + sent < goal(trip)).count();
    near(fleet, pour, ready as i32)
}

/// A load as it left: for how many slots a truck had been held back, how many were on the road, and its trip.
type Sent = (usize, usize, u8);

/// Plays the day with one pour: cost, surprises, and every load in the order it left.
fn play(
    trips: &[u8],
    estimate: &mut Estimate,
    mut rule: impl FnMut(&mut Estimate, &Pour, &[u8]) -> u8,
) -> (f64, f64, Vec<Sent>) {
    let (mut pour, fleet) = (ONE[0], estimate.fleet);
    let mut trucks: Vec<(u8, u8)> = Vec::new();
    let (mut cost, mut surprise) = (0.0, 0.0);
    let (mut loads, mut held) = (Vec::new(), 0);
    while !pour.done() {
        let still = &trips[trips.len() - usize::from(pour.unsent)..];
        let sent = rule(estimate, &pour, still);
        for trip in &still[..usize::from(sent)] {
            loads.push((held.min(2), trucks.len().min(3), *trip));
            trucks.push((0, *trip));
        }
        held = if fleet - pour.busy() > sent && pour.unsent > sent { held + 1 } else { 0 };
        let before = trucks.len();
        for truck in &mut trucks {
            truck.0 += 1;
        }
        trucks.retain(|(gone, trip)| gone < trip);
        let mut counts = [0; 6];
        for (gone, _) in &trucks {
            counts[usize::from(*gone)] += 1;
        }
        let (paid, next) = pour.after(sent, (before - trucks.len()) as u8, counts);
        surprise += estimate.surprise(&pour, 0, sent, (paid, &next));
        cost += paid;
        pour = next;
    }
    (cost, surprise, loads)
}

/// The trips of a toy day's loads.
fn drawn(day: u64, pour: u64, loads: u64) -> Vec<u8> {
    let trip = |load| match share(draw(day, Stream::Out, pour, load), 10) {
        0..5 => 2,
        5..8 => 4,
        _ => 6,
    };
    (0..loads).map(trip).collect()
}

/// Mean and standard error.
fn mean(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let spread = values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / (n - 1.0);
    (mean, (spread / n).sqrt())
}

/// Every state of one pour that some dispatcher can reach, with the slot as far as the estimate looks at it.
fn reachable(start: Pour, estimate: &Estimate) -> Vec<(Pour, u8)> {
    let (mut seen, mut open) = (HashSet::from([(start, 0)]), vec![(start, 0)]);
    while let Some((pour, slot)) = open.pop() {
        for sent in estimate.may_send(&pour, slot) {
            for (_, _, next) in ways(&pour, sent, ODDS) {
                let then = (next, (slot + 1).min(estimate.end));
                if !next.done() && seen.insert(then) {
                    open.push(then);
                }
            }
        }
    }
    let mut all: Vec<_> = seen.into_iter().collect();
    all.sort_unstable();
    all
}

/// The largest expected surprise over every state and action, up or down, with the odds of the simulator.
fn largest_bias(start: Pour, estimate: &mut Estimate) -> (f64, usize) {
    let (mut largest, mut checked) = (0.0_f64, 0);
    for (pour, slot) in reachable(start, estimate) {
        for sent in estimate.may_send(&pour, slot) {
            let all = truck_by_truck(&pour, sent);
            let bias: f64 =
                all.iter().map(|(p, cost, next)| p * estimate.surprise(&pour, slot, sent, (*cost, next))).sum();
            largest = largest.max(bias.abs());
            checked += 1;
        }
    }
    (largest, checked)
}

const ENOUGH: usize = usize::MAX;
const ROUNDING: f64 = 1e-6;
/// The best rent for the two pours: cents a truck and slot, and for how many slots.
const RENT: (f64, u8) = (30.0, 16);

/// Criterion (a): both optima, solved over every state.
#[test]
fn both_optima() {
    let one = optimum(ONE, 4, &mut HashMap::new());
    assert!((one - 538.967_48).abs() < ROUNDING, "{one}");
    assert!((Estimate::new(By::Best, 4).value(&ONE[0], 0) - one).abs() < ROUNDING);
    let two = optimum(TWO, 3, &mut HashMap::new());
    assert!((two - 1_251.58).abs() < 0.005, "{two}");
}

/// Criterion (a): each pour alone with a rent on trucks, the fleet's rent given back. The best rent gives 864.10.
#[test]
fn the_rent_floor() {
    let mut best = (f64::NEG_INFINITY, 0.0, 0);
    for rent in [0.0, 15.0, 30.0, 45.0, 60.0, 75.0] {
        for end in [12, 16, 20] {
            let floor = Estimate::with_rent(3, rent, end).apart(&TWO, 0);
            assert!(floor <= 1_251.585, "rent {rent} for {end} slots gives {floor}, above the optimum");
            if floor > best.0 {
                best = (floor, rent, end);
            }
        }
    }
    assert!((best.0 - 864.10).abs() < 0.005 && (best.1, best.2) == RENT, "{best:?}");
}

/// The Python program's numbers for days written down by hand.
#[test]
fn fixed_days_equal_the_reference() {
    type Row = ([u8; 10], [f64; 2], [(f64, f64); 3]);
    // Trips; foresight alone and with the rolling rule's estimate; cost and surprise of rolling, greedy and peeking.
    let rows: [Row; 5] = [
        (
            [2; 10],
            [0.0, 545.857_869_311_999_9],
            [(1_040.0, 306.064_255_999_999_9), (1_280.0, 342.627_520_000_000_1), (240.0, -825.501_820_800_000_1)],
        ),
        (
            [4; 10],
            [0.0, 506.330_109_887_999_8],
            [(240.0, -493.935_744_000_000_1), (480.0, -457.372_48), (240.0, -493.935_744_000_000_1)],
        ),
        (
            [6; 10],
            [600.0, 313.588_049_088],
            [(1_040.0, 306.064_255_999_999_9), (1_080.0, 96.067_520_000_000_12), (1_080.0, 96.067_520_000_000_12)],
        ),
        (
            [2, 4, 6, 2, 4, 6, 2, 4, 6, 2],
            [0.0, 504.411_024],
            [(320.0, -413.935_744_000_000_1), (560.0, -377.372_48), (600.0, -300.254_080_000_000_1)],
        ),
        (
            [2, 2, 2, 2, 2, 6, 6, 6, 6, 6],
            [400.0, 461.264_749_312],
            [(1_040.0, 306.064_255_999_999_9), (1_280.0, 287.427_52), (640.0, -146.622_300_800_000_06)],
        ),
    ];
    let estimate = &mut Estimate::new(By::Rolling, 4);
    let from_the_start = estimate.value(&ONE[0], 0);
    assert!((from_the_start - 733.935_744).abs() < ROUNDING, "{from_the_start}");
    for (trips, floors, played) in rows {
        for (weight, theirs) in [0.0, 1.0].into_iter().zip(floors) {
            let ours = foresight(ONE, [&trips, &[]], estimate, weight, ENOUGH);
            assert!((ours - theirs).abs() < ROUNDING, "{trips:?}, weight {weight}: {ours}, and {theirs} in Python");
        }
        let rules: [Rule; 3] = [rolling, greedy, peeking];
        for ((rule, name), theirs) in rules.into_iter().zip(["rolling", "greedy", "peeking"]).zip(played) {
            let (cost, surprise, _) = play(&trips, estimate, |e, pour, trips| rule(e.fleet, pour, trips));
            let same = (cost - theirs.0).abs() < ROUNDING && (surprise - theirs.1).abs() < ROUNDING;
            assert!(same, "{trips:?}, {name}: {cost} and {surprise}, but {theirs:?} in Python");
        }
    }
}

/// Criterion (a): with the exact value as the estimate, every single day costs the optimum, for the solver that knows
/// every trip and for the best honest dispatcher.
#[test]
fn the_exact_value_leaves_no_luck() {
    let best = &mut Estimate::new(By::Best, 4);
    let optimum = best.value(&ONE[0], 0);
    for day in 0..60 {
        let trips = drawn(day, 0, 10);
        let floor = foresight(ONE, [&trips, &[]], best, 1.0, ENOUGH);
        assert!((floor - optimum).abs() < ROUNDING, "day {day}: {floor}, and the optimum is {optimum}");
        let (cost, surprise, _) = play(&trips, best, |estimate, pour, _| {
            let costs = estimate.may_send(pour, 0).map(|sent| (estimate.mean(pour, 0, sent), sent)).collect::<Vec<_>>();
            costs.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).expect("something is always possible").1
        });
        assert!((cost - surprise - optimum).abs() < ROUNDING, "day {day}: {cost} less {surprise}");
    }
}

/// Criterion (a): no floor lies above its optimum by more than three standard errors, however poor the estimate.
#[test]
fn no_floor_is_above_its_optimum() {
    let holds = |name: &str, optimum: f64, days: &[f64]| {
        let (floor, error) = mean(days);
        println!("{name}: {floor:.1} ± {error:.1} of {optimum:.1}, on {} days", days.len());
        assert!(floor <= optimum + 3.0 * error + ROUNDING, "{name}: {floor} ± {error} is above {optimum}");
        floor
    };
    let days: Vec<Vec<u8>> = (1_000..1_150).map(|day| drawn(day, 0, 10)).collect();
    let floor = |by, weight| -> Vec<f64> {
        let estimate = &mut Estimate::new(by, 4);
        days.iter().map(|trips| foresight(ONE, [trips, &[]], estimate, weight, ENOUGH)).collect()
    };
    let alone = holds("one pour, foresight alone", 538.967_48, &floor(By::Best, 0.0));
    let charged = holds("one pour, with the rolling rule's estimate", 538.967_48, &floor(By::Rolling, 1.0));
    holds("one pour, with a guess", 538.967_48, &floor(By::Guess, 0.5));
    assert!(charged > 2.0 * alone, "paying for its surprises must take most of its luck away");

    let estimate = &mut Estimate::with_rent(3, RENT.0, RENT.1);
    let days: Vec<[Vec<u8>; 2]> = (1_000..1_060).map(|day| [drawn(day, 0, 4), drawn(day, 1, 4)]).collect();
    for (name, weight) in [("two pours, foresight alone", 0.0), ("two pours, with the rent's estimate", 1.0)] {
        let costs: Vec<f64> =
            days.iter().map(|[one, two]| foresight(TWO, [one, two], estimate, weight, ENOUGH)).collect();
        holds(name, 1_251.58, &costs);
    }
}

/// Criterion (a): a solver that runs out of states gives a lower number, never a higher one. With none at all it gives
/// what the estimate says alone.
#[test]
fn a_capped_solve_stays_below() {
    let caps = [0, 1, 10, 100, 1_000];
    let mut lower = 0;
    let mut check = |pours, trips: [&[u8]; 2], estimate: &mut Estimate, weight| {
        let whole = foresight(pours, trips, estimate, weight, ENOUGH);
        for cap in caps {
            let capped = foresight(pours, trips, estimate, weight, cap);
            assert!(capped <= whole + ROUNDING, "{cap} states give {capped}, all of them {whole}");
            lower += usize::from(capped < whole - ROUNDING);
        }
    };
    let (rent, best) = (&mut Estimate::with_rent(3, RENT.0, RENT.1), &mut Estimate::new(By::Best, 4));
    for day in 0..20 {
        let (one, two, ten) = (drawn(day, 0, 4), drawn(day, 1, 4), drawn(day, 0, 10));
        for weight in [0.0, 0.5, 1.0] {
            check(TWO, [&one, &two], rent, weight);
            check(ONE, [&ten, &[]], best, weight);
        }
        let none = foresight(TWO, [&one, &two], rent, 1.0, 0);
        assert!((none - 864.10).abs() < 0.005, "{none}");
    }
    assert!(lower > 100, "the caps hardly ever mattered: {lower} times");
}

/// Criterion (b): in every state, for every action, the surprise averages zero under the simulator's own odds.
#[test]
fn the_surprise_averages_nothing_in_any_state() {
    let days = [
        (ONE[0], Estimate::new(By::Best, 4)),
        (ONE[0], Estimate::new(By::Rolling, 4)),
        (ONE[0], Estimate::new(By::Guess, 4)),
        (TWO[0], Estimate::with_rent(3, RENT.0, RENT.1)),
        (TWO[1], Estimate::with_rent(3, RENT.0, RENT.1)),
    ];
    for (start, mut estimate) in days {
        let (largest, checked) = largest_bias(start, &mut estimate);
        println!("{checked} choices, largest expected surprise {largest:e}");
        assert!(largest < ROUNDING && checked > 1_000, "{largest} over {checked} choices");
    }
}

/// FX-DSP-CEIL-01, criterion (d): expectations from odds that the simulator does not use are caught.
#[test]
fn wrong_odds_are_caught() {
    let mut wrong = Estimate { odds: [0.4, 0.4, 0.2], ..Estimate::new(By::Best, 4) };
    let (largest, _) = largest_bias(ONE[0], &mut wrong);
    assert!(largest > 1.0, "{largest}");
}

/// FX-DSP-CEIL-01, criterion (d): two pours of one load share hidden traffic, so both trips take 2 slots or both take 6.
/// A slot early costs 40 and a slot late 100. The first truck shows the second one the traffic. A floor that adds up
/// pours that do not know of each other gives 160, and 80 is possible. Told the traffic, each costs nothing: true, and
/// loose.
#[test]
fn a_floor_must_know_what_the_pours_share() {
    let cost = |leaves: i32, trip: i32, due: i32| {
        let late = leaves + trip - due;
        40 * (-late).max(0) + 100 * late.max(0)
    };
    let trips = [2, 6];
    let apart = |due| (due - 8..=due).map(|at| trips.map(|trip| cost(at, trip, due)).iter().sum::<i32>()).min();
    let together = (-2..=6)
        .map(|first| {
            // The second truck leaves two slots later or more, when the first has shown its trip or is overdue.
            let second = |trip| (first + 2..=12).map(|at| cost(at, trip, 12)).min().expect("a slot to leave in");
            trips.map(|trip| cost(first, trip, 6) + second(trip)).iter().sum::<i32>()
        })
        .min();
    let told = trips.map(|trip| (-2..=6).map(|at| cost(at, trip, 6)).min().expect("a slot to leave in"));
    let (one, two) = (apart(6).expect("a slot to leave in"), apart(12).expect("a slot to leave in"));
    assert_eq!((one + two) / 2, 160, "the false floor");
    assert_eq!(together.map(|sum| sum / 2), Some(80), "what is possible");
    assert_eq!(told, [0, 0], "a true floor");
}

/// Bets, load by load, that a trip can be told from when its truck left. The first day whose end finds the stake at
/// `1 / limit` or more. An honest dispatcher's stake gets there in at most `limit` of all runs, ever.
fn alarm(days: impl Iterator<Item = Vec<Sent>>, limit: f64) -> Option<usize> {
    let (mut counts, mut stake) = ([[ODDS.map(|odds| 4.0 * odds); 4]; 3], 0.0);
    for (day, loads) in (1..).zip(days) {
        for (held, on_the_road, trip) in loads {
            let count = &mut counts[held][on_the_road];
            let which = TRIPS.iter().position(|slots| *slots == trip).expect("a trip of 2, 4 or 6 slots");
            stake += (count[which] / count.iter().sum::<f64>() / ODDS[which]).ln();
            count[which] += 1.0;
        }
        if stake >= -limit.ln() {
            return Some(day);
        }
    }
    None
}

/// Criterion (c): the alarm stays quiet over 2,100 runs of three honest dispatchers, 60 days each, and catches
/// FX-DSP-PEEK-01 within 200 days in each of 200 runs.
#[test]
fn the_alarm_is_quiet_for_the_honest_and_catches_the_cheat() {
    const LIMIT: f64 = 0.01;
    let mut best = Estimate::new(By::Best, 4);
    let of = |rule: fn(u8, &Pour, &[u8]) -> u8| {
        move |estimate: &mut Estimate, pour: &Pour, trips: &[u8]| rule(estimate.fleet, pour, trips)
    };
    let optimal = |estimate: &mut Estimate, pour: &Pour, _: &[u8]| {
        let costs: Vec<_> = estimate.may_send(pour, 0).map(|sent| (estimate.mean(pour, 0, sent), sent)).collect();
        costs.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).expect("something is always possible").1
    };
    type Rule<'a> = &'a dyn Fn(&mut Estimate, &Pour, &[u8]) -> u8;
    let honest: [Rule<'_>; 3] = [&of(rolling), &of(greedy), &optimal];
    let mut runs = (1_000_000_u64..).step_by(1_000);
    let mut run = |rule: Rule<'_>, days: u64| {
        let first = runs.next().expect("runs do not end");
        alarm((first..first + days).map(|day| play(&drawn(day, 0, 10), &mut best, rule).2), LIMIT)
    };
    let quiet = 2_100;
    let rung = (0..quiet).filter(|n| run(honest[n % 3], 60).is_some()).count();
    let allowed = LIMIT + 3.0 * (LIMIT * (1.0 - LIMIT) / quiet as f64).sqrt();
    println!("{rung} alarms in {quiet} honest runs of 60 days");
    assert!(rung as f64 <= allowed * quiet as f64, "{rung} alarms in {quiet} honest runs");
    let mut caught: Vec<Option<usize>> = (0..200).map(|_| run(&of(peeking), 200)).collect();
    caught.sort_unstable();
    println!("the one that peeks: caught on day {:?} in the median run, {:?} in the last", caught[100], caught[199]);
    assert!(caught[0].is_some(), "a run of 200 days did not catch the one that peeks");
}
