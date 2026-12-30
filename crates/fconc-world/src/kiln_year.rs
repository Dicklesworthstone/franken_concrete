//! A cement plant's year, day by day, with one overhaul of each kiln (plan §44.55, BD-142).
//!
//! The kilns make clinker into a store, the mills grind it into the cement silos, and sales leave these. Clinker is in
//! grams, cement in kilograms and the kilns' hours in minutes. A year has 365 days.
//!
//! A [`Play`] is one year that comes again and again, so the first pass of [`Plant::year`] only fills the stores as
//! that year would. Each kiln stops as a real one did, and each month's sales miss the plan as those of a real region
//! missed the same month of the year before. All starts of the overhaul meet the same plays. [`Search`] looks for the
//! weeks in which several kilns should stand.
//!
//! `reference/kiln_year.py` is a second implementation of the same rules, and `fconc kiln year` is held to its answers.

use crate::draws::{Stream, between, draw};
use fconc_core::kernel::{KernelCtl, Stopped};
use std::collections::BTreeMap;

/// Days in a year.
pub const YEAR: usize = 365;
/// Days from one start of an overhaul that is tried to the next.
pub const WEEK: usize = 7;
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

/// The plant without its kilns.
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
    /// Days that the overhaul of a kiln takes.
    pub overhaul: usize,
}

/// One year's luck.
#[derive(Clone, Debug)]
pub struct Play {
    /// Grams of clinker of each kiln on each day of two years, if it had no overhaul.
    pub made: Vec<Vec<i64>>,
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
    /// [`year`](Self::year) for each of `plays`. A step of `ctl` is one play.
    ///
    /// # Errors
    /// [`Stopped`] by `ctl`.
    ///
    /// # Panics
    /// As [`year`](Self::year).
    pub fn years(&self, plays: &[Play], starts: Option<&[usize]>, ctl: &KernelCtl<'_>) -> Result<Vec<Year>, Stopped> {
        plays.iter().map(|play| ctl.step().map(|()| self.year(play, starts))).collect()
    }

    /// Grams of clinker that all kilns make on each day of two years.
    fn made(&self, play: &Play, starts: Option<&[usize]>) -> Vec<i64> {
        assert!(starts.is_none_or(|starts| starts.len() == play.made.len()), "a start for each kiln");
        let mut all = vec![0; 2 * YEAR];
        for (kiln, made) in play.made.iter().enumerate() {
            assert!(made.len() == 2 * YEAR, "two years of clinker");
            let start = starts.map(|starts| starts[kiln]);
            for (day, (all, made)) in all.iter_mut().zip(made).enumerate() {
                let stands = start.is_some_and(|start| (day % YEAR + YEAR - start) % YEAR < self.overhaul);
                *all += if stands { 0 } else { *made };
            }
        }
        all
    }

    /// The second pass of a play, with each kiln's overhaul from its day of `starts` on in each year, or without any.
    ///
    /// # Panics
    /// If `play` does not hold two years of each kiln's clinker and one of sales, or `starts` not a day for each kiln.
    #[must_use]
    pub fn year(&self, play: &Play, starts: Option<&[usize]>) -> Year {
        assert!(play.wants.len() == YEAR, "a year of sales");
        let (mut clinker, mut cement) = (self.store / 2, self.silos / 2);
        let mut found = Year { short: 0, over: 0, ends: Vec::with_capacity(DAYS.len()) };
        for (day, made) in self.made(play, starts).into_iter().enumerate() {
            let date = day % YEAR;
            if day == YEAR {
                (found.short, found.over) = (0, 0);
            }
            clinker += made;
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

/// A search for the days on which the overhauls of several kilns should begin. What was played once is not played again.
///
/// Fewer kilograms short are better, then fewer grams of clinker not made, then the earlier days.
pub struct Search<'a> {
    plant: &'a Plant,
    plays: &'a [Play],
    ctl: &'a KernelCtl<'a>,
    known: BTreeMap<Vec<usize>, (i64, i64)>,
}

impl<'a> Search<'a> {
    /// Nothing is played yet.
    #[must_use]
    pub fn new(plant: &'a Plant, plays: &'a [Play], ctl: &'a KernelCtl<'a>) -> Self {
        Self { plant, plays, ctl, known: BTreeMap::new() }
    }

    fn cost(&mut self, starts: &[usize]) -> Result<(i64, i64), Stopped> {
        if let Some(&cost) = self.known.get(starts) {
            return Ok(cost);
        }
        let years = self.plant.years(self.plays, Some(starts), self.ctl)?;
        let cost = (years.iter().map(|year| year.short).sum(), years.iter().map(|year| year.over).sum());
        self.known.insert(starts.to_vec(), cost);
        Ok(cost)
    }

    /// The best of `among`, each of which has a day for each kiln.
    ///
    /// # Errors
    /// [`Stopped`] by the search's `ctl`.
    ///
    /// # Panics
    /// If `among` is empty, or as [`Plant::year`].
    pub fn best(&mut self, among: impl IntoIterator<Item = Vec<usize>>) -> Result<Vec<usize>, Stopped> {
        let mut best: Option<((i64, i64), Vec<usize>)> = None;
        for starts in among {
            let new = (self.cost(&starts)?, starts);
            if best.as_ref().is_none_or(|best| new < *best) {
                best = Some(new);
            }
        }
        Ok(best.expect("something to choose from").1)
    }

    /// From `starts` on, one kiln after the other goes to its best week until none has a better one. That need not be
    /// the best of all: where the search begins matters.
    ///
    /// # Errors
    /// [`Stopped`] by the search's `ctl`.
    ///
    /// # Panics
    /// As [`Plant::year`].
    pub fn descend(&mut self, mut starts: Vec<usize>) -> Result<Vec<usize>, Stopped> {
        loop {
            let before = starts.clone();
            for kiln in 0..starts.len() {
                let days = std::iter::once(starts[kiln]).chain((0..YEAR - 1).step_by(WEEK));
                let moved: Vec<Vec<usize>> = days
                    .map(|day| {
                        let mut other = starts.clone();
                        other[kiln] = day;
                        other
                    })
                    .collect();
                starts = self.best(moved)?;
            }
            if starts == before {
                return Ok(starts);
            }
        }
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

/// `count` years of kilns that make `rates` grams of clinker in a day without a stop, and of sales that are planned at
/// `months` kilograms. Each kiln goes on from a stop of its own. `misses` are what real months came to, in thousandths
/// of the same month a year before. `more` are years by which a plant missed what its region did, in thousandths; 1000
/// alone leaves the misses as they are.
///
/// # Panics
/// Without stops, misses or `more`.
#[must_use]
pub fn plays(
    rates: &[i64],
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
        let made = (0..).zip(rates).map(|(kiln, rate)| {
            let ran = minutes(stops, one_of(seed, Stream::Stops, kiln, stops.len()), 2 * YEAR);
            ran.into_iter().map(|ran| rate * ran / DAY).collect()
        });
        let miss = &misses[one_of(seed, Stream::Size, 0, misses.len())];
        let more = more[one_of(seed, Stream::Size, 1, more.len())];
        let wants = (0..YEAR).map(|day| month_of(day).0).map(|m| months[m] * miss[m] * more / (1_000_000 * DAYS[m]));
        Play { made: made.collect(), wants: wants.collect() }
    };
    (0..count).map(play).collect()
}
