//! A cement plant from today's stock on, day by day (plan §44.57, BD-144).
//!
//! [`kiln_year`](crate::kiln_year) plays a year that comes again and again, and so finds a week for the overhaul of
//! every year. This plays the next days once, from what is in stock today, with the kiln as it is now and with the
//! clinker that has been bought. The rules of a day and the units are the same: clinker in grams, cement in kilograms,
//! the kiln's hours in minutes.
//!
//! `reference/kiln_stock.py` is a second implementation, and `fconc kiln stock` is held to its answers.

use crate::kiln_year::Plant;

/// What the kiln does at the start of today.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Now {
    /// It runs.
    Runs,
    /// It stands.
    Stands,
    /// Not told.
    Unknown,
}

impl Now {
    /// The minutes of a run and of the stop after it in which the kiln did this.
    const fn of(self, (run, stop): (i64, i64)) -> (i64, i64) {
        match self {
            Now::Runs => (run, 0),
            Now::Stands => (0, stop),
            Now::Unknown => (run, stop),
        }
    }

    /// All minutes of a record in which the kiln did this.
    #[must_use]
    pub fn minutes(self, stops: &[(i64, i64)]) -> i64 {
        stops.iter().map(|&pair| self.of(pair)).map(|(run, stop)| run + stop).sum()
    }

    /// The record from one of these minutes on: what is left of that run and stop, then all of them in turn.
    ///
    /// # Panics
    /// If the record has no such minute.
    #[must_use]
    pub fn rest_of(self, stops: &[(i64, i64)], minute: i64) -> Vec<(i64, i64)> {
        let mut left = minute;
        for (at, &(run, stop)) in stops.iter().enumerate() {
            let (ran, stood) = self.of((run, stop));
            if left < ran + stood {
                let mut ring = vec![if left < ran { (run - left, stop) } else { (0, stop - (left - ran)) }];
                ring.extend_from_slice(&stops[at + 1..]);
                ring.extend_from_slice(&stops[..=at]);
                return ring;
            }
            left -= ran + stood;
        }
        panic!("the record has fewer than {minute} such minutes")
    }
}

/// The plant today, and what its plan holds.
#[derive(Clone, Debug)]
pub struct Today {
    /// Its stores, its mills and the days of its overhaul.
    pub plant: Plant,
    /// Grams of clinker in the store.
    pub clinker: i64,
    /// Kilograms of cement in the silos.
    pub cement: i64,
    /// The days, today being 0, on which bought clinker comes, with its grams.
    pub bought: Vec<(usize, i64)>,
    /// The days at whose end the stock is asked for, in their order.
    pub ends: Vec<usize>,
}

/// The days to come, played once.
#[derive(Clone, Debug)]
pub struct Play {
    /// Grams of clinker on each day, if the kiln had no overhaul.
    pub made: Vec<i64>,
    /// Kilograms of cement that are wanted on each day.
    pub wants: Vec<i64>,
}

/// What came of a play.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Course {
    /// Kilograms of cement that were wanted and not there.
    pub short: i64,
    /// The first day on which some was not there.
    pub first: Option<usize>,
    /// Grams of clinker for which the store had no room.
    pub over: i64,
    /// Kilograms of cement, with the clinker as cement, in stock at the end of each day asked for.
    pub stock: Vec<i64>,
}

impl Today {
    /// The days of a play, with an overhaul from day `start` on, or without one. An overhaul that is under way began
    /// before day 0.
    #[must_use]
    pub fn course(&self, play: &Play, start: Option<i64>) -> Course {
        let (mut clinker, mut cement) = (self.clinker, self.cement);
        let mut found = Course { short: 0, first: None, over: 0, stock: Vec::with_capacity(self.ends.len()) };
        let lasts = i64::try_from(self.plant.overhaul).expect("the days of an overhaul");
        let stands = start.map_or(0..0, |start| start..start + lasts);
        for (day, (&made, &wants)) in play.made.iter().zip(&play.wants).enumerate() {
            if !stands.contains(&i64::try_from(day).expect("a day")) {
                clinker += made;
            }
            clinker += self.bought.iter().filter(|(on, _)| *on == day).map(|(_, grams)| grams).sum::<i64>();
            let room = self.plant.silos - cement + wants;
            let ground = self.plant.mills.min(room).min(clinker / self.plant.factor);
            clinker -= ground * self.plant.factor;
            if clinker > self.plant.store {
                found.over += clinker - self.plant.store;
                clinker = self.plant.store;
            }
            cement += ground;
            let sold = cement.min(wants);
            cement -= sold;
            if sold < wants {
                found.short += wants - sold;
                found.first = found.first.or(Some(day));
            }
            if self.ends.contains(&day) {
                found.stock.push(cement + clinker / self.plant.factor);
            }
        }
        found
    }
}
