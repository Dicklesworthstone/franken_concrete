//! An alarm for a dispatcher that knows draws in advance (plan §44.21, use 3; BD-108).
//!
//! A stake starts at [`START`] and is bet once for each load sent and once for each pour begun. Every bet is on times
//! that nobody can know yet, and is fixed by what the event log shows up to that second:
//!
//! - **the trip.** Was this load sent earlier than the dispatcher's loads so far, measured against the second at which
//!   the site can take it on mean times? Then bet that its batch, yard and drive will be slow; if later, that they will
//!   be fast. A dispatcher that knows the trip sends slow loads early.
//! - **the pour.** Is the next truck expected later than usual after this pour's mean end? Then bet that the pour will
//!   be slow. A dispatcher that knows the pours spaces its trucks by them.
//!
//! The drawn times do not depend on anything that happened before their truck was sent or their pour began, and they
//! are as often slow as fast. So the stake of a dispatcher that knows no draw does not grow on average, whatever it
//! does, and with a chance of at most 1 in 100 it ever reaches [`LIMIT`] (Ville's inequality). This holds because the
//! bets are settled in the order in which their times began, and no bet looks at anything later. Rounding only ever
//! takes from the stake.
//!
//! The alarm sees foresight that shows in the timing of loads. It does not see one that is used in another way.
//! `reference/alarm.py` computes the same stake a second time.

use crate::day::{BATCH, Day, Leg, YARD, pour_mean};
use crate::play::{Event, What};
use std::collections::BTreeMap;

/// What the stake begins with.
pub const START: i128 = 1_000_000_000_000;
/// A stake that at most 1 honest dispatcher in 100 ever reaches.
pub const LIMIT: i128 = 100 * START;
/// The stake is cut off here, which only takes from it and keeps every product below 2^127.
const MOST: i128 = START * START;
/// Leans, gains and shares are millionths.
const UNIT: i128 = 1_000_000;
/// Seconds away from the usual for a lean of 1.
const FULL: i128 = 600;
/// Bets of weight 1 that the share starts with, so that it begins small.
const CAUTION: i128 = 10;

/// One bet: how far it leans towards a slow time, and how slow the time was.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bet {
    /// From -1 to 1, in millionths.
    pub lean: i128,
    /// Twice the seconds beyond the mean.
    pub slow: i128,
    /// The most that `slow` could have been.
    pub most: i128,
}

/// The stake of one dispatcher, carried from day to day.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Alarm {
    stake: i128,
    highest: i128,
    won: i128,
    size: i128,
}

impl Default for Alarm {
    fn default() -> Self {
        Self { stake: START, highest: START, won: 0, size: 0 }
    }
}

impl Alarm {
    /// The stake now.
    #[must_use]
    pub fn stake(&self) -> i128 {
        self.stake
    }

    /// The highest stake so far.
    #[must_use]
    pub fn highest(&self) -> i128 {
        self.highest
    }

    /// Whether the stake has ever reached [`LIMIT`].
    #[must_use]
    pub fn fired(&self) -> bool {
        self.highest >= LIMIT
    }

    /// Settles one bet. The part of the stake that it risks follows what the bets before it would have won.
    pub fn settle(&mut self, bet: Bet) {
        let share = (self.won.max(0) * UNIT / (CAUTION * UNIT + self.size)).min(UNIT / 2);
        let gain = (bet.lean * bet.slow).div_euclid(bet.most).clamp(-UNIT, UNIT);
        self.stake = (self.stake * (UNIT * UNIT + share * gain) / (UNIT * UNIT)).min(MOST);
        self.highest = self.highest.max(self.stake);
        self.won += gain;
        self.size += gain * gain / UNIT;
    }

    /// Settles all bets of one day.
    pub fn watch(&mut self, day: &Day, log: &[Event]) {
        for bet in bets(day, log) {
            self.settle(bet);
        }
    }
}

/// Count and sum of what was seen so far on this day, for each order and for all together.
#[derive(Default)]
struct Usual {
    all: (i128, i128),
    of: BTreeMap<usize, (i128, i128)>,
}

impl Usual {
    /// How far `value` is from the mean of the order's earlier ones, or of all earlier ones; and remembers it.
    fn lean(&mut self, order: usize, value: i64) -> i128 {
        let value = i128::from(value);
        let own = self.of.entry(order).or_default();
        let (count, total) = if own.0 > 0 { *own } else { self.all };
        for seen in [own, &mut self.all] {
            seen.0 += 1;
            seen.1 += value;
        }
        if count == 0 {
            return 0;
        }
        ((value * count - total) * UNIT).div_euclid(FULL * count).clamp(-UNIT, UNIT)
    }
}

/// A loaded truck that has not begun to pour.
#[derive(Clone, Copy)]
struct Trip {
    /// The last thing that happened to it, and when.
    last: What,
    since: i64,
    plant: usize,
    order: usize,
    volume: i64,
    /// Its bet's place in the list.
    bet: usize,
}

/// The bets of one day, in the order in which their times began.
#[must_use]
pub fn bets(day: &Day, log: &[Event]) -> Vec<Bet> {
    let width = |leg: Leg, mean: i64| {
        let [low, high] = leg.ends(mean);
        i128::from(high - low)
    };
    let beyond = |leg: Leg, mean: i64, spent: i64| i128::from(2 * spent - leg.ends(mean).iter().sum::<i64>());
    let road = |plant: usize, order: usize| day.plants[plant].out_mean(day.orders[order].site);
    // When a truck will reach its site on mean times, never before now.
    let arrives = |trip: &Trip, now: i64| {
        let out = road(trip.plant, trip.order);
        match trip.last {
            What::Sent => now + BATCH + YARD + out,
            What::Loading => now.max(trip.since + BATCH + YARD + out),
            What::Loaded => now.max(trip.since + YARD + out),
            What::Left => now.max(trip.since + out),
            _ => now,
        }
    };
    let mut found: Vec<Bet> = Vec::new();
    let mut trips: Vec<Option<Trip>> = vec![None; day.trucks.len()];
    // By order: when its pour began, the volume, and its bet's place.
    let mut pours: BTreeMap<usize, (i64, i64, usize)> = BTreeMap::new();
    let (mut of_trips, mut of_pours) = (Usual::default(), Usual::default());
    for event in log {
        let (Some(truck), Some(order)) = (event.truck, event.order) else { continue };
        let at = event.at;
        match event.what {
            What::Sent => {
                let plant = event.plant.expect("a truck is sent from a plant");
                let mut free = at.max(day.orders[order].start);
                if let Some((since, volume, _)) = pours.get(&order) {
                    free = free.max(since + pour_mean(*volume));
                }
                let mut coming: Vec<(i64, i64)> = trips
                    .iter()
                    .flatten()
                    .filter(|trip| trip.order == order)
                    .map(|trip| (arrives(trip, at), pour_mean(trip.volume)))
                    .collect();
                coming.sort_unstable();
                for (reaches, pour) in coming {
                    free = free.max(reaches) + pour;
                }
                let out = road(plant, order);
                let lean = of_trips.lean(order, free - at - (BATCH + YARD + out));
                let most = width(Leg::Batch, BATCH) + width(Leg::Yard, YARD) + width(Leg::Out, out);
                trips[truck] =
                    Some(Trip { last: What::Sent, since: at, plant, order, volume: event.volume, bet: found.len() });
                found.push(Bet { lean, slow: 0, most });
            }
            What::Loading | What::Loaded | What::Left | What::Arrived | What::Unsent | What::Refused => {
                let Some(trip) = trips[truck].as_mut() else { continue };
                let spent = at - trip.since;
                // Nobody drives to an order that was cancelled while the truck was in the yard, so its drive counts
                // as neither slow nor fast. Whether that happens does not depend on the drive.
                found[trip.bet].slow += match trip.last {
                    What::Loading => beyond(Leg::Batch, BATCH, spent),
                    What::Loaded => beyond(Leg::Yard, YARD, spent),
                    What::Left => beyond(Leg::Out, road(trip.plant, order), spent),
                    _ => 0,
                };
                (trip.last, trip.since) = (event.what, at);
                if matches!(event.what, What::Unsent | What::Refused) {
                    trips[truck] = None;
                }
            }
            What::Pouring => {
                trips[truck] = None;
                let mean = pour_mean(event.volume);
                let next =
                    trips.iter().flatten().filter(|trip| trip.order == order).map(|trip| arrives(trip, at)).min();
                let lean = next.map_or(0, |next| of_pours.lean(order, next - at - mean));
                pours.insert(order, (at, event.volume, found.len()));
                found.push(Bet { lean, slow: 0, most: width(Leg::Pour, mean) });
            }
            What::Poured => {
                if let Some((since, volume, bet)) = pours.remove(&order) {
                    found[bet].slow = beyond(Leg::Pour, pour_mean(volume), at - since);
                }
            }
            _ => {}
        }
    }
    found
}
