//! A cement plant's year, day by day, with one overhaul of its kiln (plan §44.55, BD-142).
//!
//! The kiln makes clinker into a store, the mills grind it into the cement silos, and sales leave these. Clinker is in
//! grams, cement in kilograms and the kiln's hours in minutes. A year has 365 days.
//!
//! A [`Play`] is one year that comes again and again, so the first pass of [`Plant::year`] only fills the stores as
//! that year would. The kiln stops as a real one did, and each month's sales miss the plan as those of a real region
//! missed the same month of the year before. All starts of the overhaul meet the same plays.
//!
//! `reference/kiln_year.py` is a second implementation of the same rules, and `fconc kiln year` is held to its answers.

use crate::draws::{Stream, between, draw};

/// Days in a year.
pub const YEAR: usize = 365;
/// Days of each month.
pub const DAYS: [i64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
/// Minutes in a day.
const DAY: i64 = 1440;

/// The month, from 0, and the day in it, from 0, of a day of the year.
///
/// # Panics
/// If `day` is not below [`YEAR`].
#[must_use]
pub fn month_of(day: usize) -> (usize, i64) {
    let mut left = i64::try_from(day).expect("a day of the year");
    for (month, days) in DAYS.into_iter().enumerate() {
        if left < days {
            return (month, left);
        }
        left -= days;
    }
    panic!("a year has {YEAR} days, not {day} and more")
}

/// The plant without its kiln.
#[derive(Clone, Copy, Debug)]
pub struct Plant {
    /// Grams of clinker that the store holds.
    pub store: i64,
    /// Kilograms of cement that the silos hold.
    pub silos: i64,
    /// Kilograms of cement that the mills grind in a day.
    pub mills: i64,
    /// Grams of clinker in a kilogram of cement.
    pub factor: i64,
    /// Days that the overhaul takes.
    pub overhaul: usize,
}

/// One year's luck.
#[derive(Clone, Debug)]
pub struct Play {
    /// Grams of clinker on each day of two years, if the kiln had no overhaul.
    pub made: Vec<i64>,
    /// Kilograms of cement that are wanted on each day of a year.
    pub wants: Vec<i64>,
}

/// What came of a play.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Year {
    /// Kilograms of cement that were wanted and not there.
    pub short: i64,
    /// Grams of clinker that were not made because the store was full.
    pub over: i64,
    /// Kilograms of cement, with the clinker as cement, in stock at the end of each month.
    pub ends: Vec<i64>,
}

impl Plant {
    /// The second pass of a play, with the overhaul from day `start` of each year on, or without one.
    ///
    /// # Panics
    /// If `play` does not hold two years of clinker and one of sales.
    #[must_use]
    pub fn year(&self, play: &Play, start: Option<usize>) -> Year {
        assert!(play.made.len() == 2 * YEAR && play.wants.len() == YEAR, "two years of clinker and one of sales");
        let (mut clinker, mut cement) = (self.store / 2, self.silos / 2);
        let mut found = Year { short: 0, over: 0, ends: Vec::with_capacity(DAYS.len()) };
        for (day, &made) in play.made.iter().enumerate() {
            let date = day % YEAR;
            if day == YEAR {
                (found.short, found.over) = (0, 0);
            }
            let stands = start.is_some_and(|start| (date + YEAR - start) % YEAR < self.overhaul);
            clinker += if stands { 0 } else { made };
            let wants = play.wants[date];
            let ground = self.mills.min(self.silos - cement + wants).min(clinker / self.factor);
            clinker -= ground * self.factor;
            if clinker > self.store {
                found.over += clinker - self.store;
                clinker = self.store;
            }
            cement += ground;
            let sold = cement.min(wants);
            cement -= sold;
            found.short += wants - sold;
            let (month, of_month) = month_of(date);
            if day >= YEAR && of_month + 1 == DAYS[month] {
                found.ends.push(cement + clinker / self.factor);
            }
        }
        found
    }
}

/// The record's runs and stops in minutes. With `runs` in tenths of a percent, all stops are stretched or shortened
/// alike until the kiln runs for that part of the time.
#[must_use]
pub fn scaled(hours: &[(i64, i64)], runs: Option<i64>) -> Vec<(i64, i64)> {
    let ran: i64 = hours.iter().map(|pair| pair.0).sum();
    let stood: i64 = hours.iter().map(|pair| pair.1).sum();
    let (up, down) = runs.map_or((1, 1), |runs| (ran * (1000 - runs), stood * runs));
    hours.iter().map(|&(run, stop)| (run * 60, (2 * stop * 60 * up + down) / (2 * down))).collect()
}

/// Minutes that the kiln runs on each of `days` days, when the first begins with the run before stop `first`.
///
/// # Panics
/// Without stops.
#[must_use]
pub fn minutes(stops: &[(i64, i64)], first: usize, days: usize) -> Vec<i64> {
    let mut ring = stops.iter().copied().cycle().skip(first);
    let (mut run, mut stop) = (0, 0);
    let mut one = || {
        let (mut left, mut ran) = (DAY, 0);
        while left > 0 {
            if run > 0 {
                let part = left.min(run);
                (run, left, ran) = (run - part, left - part, ran + part);
            } else if stop > 0 {
                let part = left.min(stop);
                (stop, left) = (stop - part, left - part);
            } else {
                (run, stop) = ring.next().expect("a record has stops");
            }
        }
        ran
    };
    (0..days).map(|_| one()).collect()
}

/// `count` years of a kiln that makes `rate` grams of clinker in a day without a stop, and of sales that are planned
/// at `months` kilograms. `misses` are what real months came to, in thousandths of the same month a year before. `more`
/// are years by which a plant missed what its region did, in thousandths; 1000 alone leaves the misses as they are.
///
/// # Panics
/// Without stops, misses or `more`.
#[must_use]
pub fn plays(
    rate: i64,
    stops: &[(i64, i64)],
    months: &[i64; 12],
    misses: &[[i64; 12]],
    more: &[i64],
    count: u64,
) -> Vec<Play> {
    let one_of = |seed: u64, stream: Stream, which: u64, length: usize| {
        let last = i64::try_from(length).expect("a short list") - 1;
        usize::try_from(between(draw(seed, stream, which, 0), 0, last)).expect("a place in the list")
    };
    let play = |seed: u64| {
        let ran = minutes(stops, one_of(seed, Stream::Stops, 0, stops.len()), 2 * YEAR);
        let miss = &misses[one_of(seed, Stream::Size, 0, misses.len())];
        let more = more[one_of(seed, Stream::Size, 1, more.len())];
        let wants = (0..YEAR).map(|day| month_of(day).0).map(|m| months[m] * miss[m] * more / (1_000_000 * DAYS[m]));
        Play { made: ran.into_iter().map(|ran| rate * ran / DAY).collect(), wants: wants.collect() }
    };
    (0..count).map(play).collect()
}
