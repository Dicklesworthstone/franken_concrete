//! What a mill's electricity costs in a year on a tariff with charges for the highest load, and how to run it for less
//! (plan §44.56, BD-143).
//!
//! Each hour of the year lies in one period of the tariff. A period has a price of its energy and a charge for the
//! highest load that it saw in a month. The rest of the plant is taken to draw the same all the time. Then a mill adds
//! its whole power to a period's highest load as soon as it runs one hour in it, and the rest of that month is free of
//! the charge.
//!
//! The mill breaks at random. For every hour of the year, every content of the silo, whether the mill runs and which
//! charges of the month are paid already, [`work_out`] finds what the rest of the year costs on average, from the last
//! hour to the first. Nothing is drawn at random, and no other rule costs less than [`Rule::Best`].
//!
//! The silo's content is in hundredths of what the mill makes in an hour, so it loses `share` in each hour. Money is in
//! thousandths of a cent, counts and hours are in millionths. Averages are rounded down in each hour, so
//! `reference/mill_bill.py`, which does the same with other code, gets the same numbers.

use fconc_core::kernel::{KernelCtl, Stopped};
use std::collections::VecDeque;

/// One whole of a count or an hour.
pub const ONE: i64 = 1_000_000;

/// The mill and its silo.
#[derive(Clone, Copy, Debug)]
pub struct Mill {
    /// Percent of the hours that it has to run.
    pub share: i64,
    /// For how many days the full silo lasts.
    pub days: i64,
    /// What a start costs.
    pub start: i64,
    /// It breaks once in so many hours of running.
    pub gap: i64,
    /// It then stands for 1 to twice so many hours less one, all equally likely.
    pub repair: i64,
    /// What an hour of its output costs that is lacking.
    pub lost: i64,
}

impl Mill {
    /// What the silo holds.
    #[must_use]
    pub const fn high(&self) -> i64 {
        self.share * 24 * self.days
    }

    /// The silo's content is always a multiple of this.
    #[must_use]
    pub const fn unit(&self) -> i64 {
        let (mut a, mut b) = (100, self.share);
        while b > 0 {
            let rest = a % b;
            a = b;
            b = rest;
        }
        a
    }
}

/// A period of the tariff, for this mill.
#[derive(Clone, Copy, Debug)]
pub struct Period {
    /// Energy for an hour of running.
    pub energy: i64,
    /// The charge that a month's first hour of running brings.
    pub month: i64,
}

/// An hour of the year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hour {
    /// Which of the periods.
    pub period: usize,
    /// The month, from 1 to 12.
    pub month: u8,
}

/// How the mill is run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Until the silo is full, and again when a third of it is gone.
    UntilFull,
    /// Never in this period. In all others the silo is kept nearly full.
    NeverIn(usize),
    /// So that the rest of the year costs the least on average.
    Best,
}

/// What a year comes to on average.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mean {
    /// Everything, less what the silo's content is worth in the end.
    pub cost: i64,
    /// Starts, in millionths.
    pub starts: i64,
    /// Hours of the mill's output that were lacking, in millionths.
    pub short: i64,
    /// Hours of running in each period, in millionths.
    pub hours: Vec<i64>,
    /// Months in which each period's charge is due, in millionths.
    pub months: Vec<i64>,
}

/// The places of the values in the lists below; the hours and the months of each period come after these.
const COST: usize = 0;
const STARTS: usize = 1;
const SHORT: usize = 2;

/// The sizes of everything.
struct Sizes {
    /// How many values are followed.
    values: usize,
    masks: usize,
    /// How many contents the silo can have, in steps of the unit.
    levels: usize,
    /// What it loses in an hour, and what it gains if the mill runs.
    step: usize,
    gain: usize,
    /// The longest repair.
    length: usize,
    /// It breaks once in so many hours of running, and then every length of the repair is equally likely.
    gap: i64,
    times: i64,
    /// What each value grows by for a unit that the silo lacks.
    lack: Vec<i64>,
}

/// The values of a standing mill at one hour: for each value and set of paid charges a row over the silo's contents.
type Rows = Vec<i64>;

impl Sizes {
    fn row(&self, value: usize, mask: usize) -> usize {
        (value * self.masks + mask) * self.levels
    }

    /// Where a running or standing mill's values begin.
    fn state(&self, value: usize, mask: usize, on: bool) -> usize {
        2 * self.row(value, mask) + if on { self.levels } else { 0 }
    }

    /// What an hour of running leads to, for each content of the silo that is `wanted`. `runs` are the values of a
    /// running mill an hour later, from the content that this hour adds; `sums` are those of a repair; `extra` is this
    /// hour's own.
    fn run(&self, runs: &[i64], sums: &[i64], extra: i64, wanted: impl Fn(usize) -> bool, out: &mut [i64]) {
        let (often, every) = (self.times * (self.gap - 1), self.times * self.gap);
        for (level, ((out, run), sum)) in out.iter_mut().zip(runs).zip(sums).enumerate() {
            if wanted(level) {
                *out = ((run + extra) * often + sum).div_euclid(every);
            }
        }
    }

    /// Seen from the month before, nothing of a month is paid.
    fn forget(&self, rows: &mut [i64], width: usize) {
        for value in rows.chunks_exact_mut(self.masks * width) {
            let (unpaid, others) = value.split_at_mut(width);
            for other in others.chunks_exact_mut(width) {
                other.copy_from_slice(unpaid);
            }
        }
    }
}

/// A row for a silo that has `down` steps less. Below zero it lacks something, and each step adds `lack`.
fn less(rows: &[i64], lack: i64, down: usize, out: &mut [i64]) {
    let empty = down.min(rows.len());
    for (level, out) in out[..empty].iter_mut().enumerate() {
        *out = rows[0] + lack * i64::try_from(down - level).expect("a silo is small");
    }
    out[empty..].copy_from_slice(&rows[..rows.len() - empty]);
}

/// The values of a mill that runs where it `wants` to and stands elsewhere.
fn choose(wants: &[bool], run: &[i64], stand: &[i64], new: &mut [i64]) {
    for (((new, wants), run), stand) in new.iter_mut().zip(wants).zip(run).zip(stand) {
        *new = if *wants { *run } else { *stand };
    }
}

/// The mean of a year, and for each hour asked the contents of the silo with which a standing mill begins to run.
pub type Worked = (Mean, Vec<Vec<(usize, usize)>>);

/// The mean of a year that begins with a mill that stands and a silo that is half full. For each of `asked`, an hour and
/// a set of paid charges (one bit for each period), it also tells with which contents of the silo a standing mill begins
/// to run: the first and the last of each unbroken range. A step of `ctl` is one hour.
///
/// # Errors
/// [`Stopped`] by `ctl`.
///
/// # Panics
/// Without hours, or if one has a period that is not there.
pub fn work_out(
    mill: &Mill,
    hours: &[Hour],
    periods: &[Period],
    rule: Rule,
    asked: &[(usize, usize)],
    ctl: &KernelCtl<'_>,
) -> Result<Worked, Stopped> {
    let small = |n: i64| usize::try_from(n).expect("a silo is small");
    let (unit, high) = (mill.unit(), mill.high());
    let count = periods.len();
    let times = 2 * mill.repair - 1;
    let mut lack = vec![0; 3 + 2 * count];
    lack[COST] = mill.lost * unit / 100;
    lack[SHORT] = unit * ONE / 100;
    let sizes = Sizes {
        values: lack.len(),
        masks: 1 << count,
        levels: small(high / unit) + 1,
        step: small(mill.share / unit),
        gain: small((100 - mill.share) / unit),
        length: small(times),
        gap: mill.gap,
        times,
        lack,
    };
    let Sizes { values, masks, levels, step, gain, length, .. } = sizes;
    let content = |level: usize| i64::try_from(level).expect("a silo is small") * unit;
    let cheapest = periods.iter().map(|period| period.energy).min().expect("a tariff has a period");

    // What is left at the end is worth the energy that it would take in the cheapest period.
    let mut now = vec![0; 2 * values * masks * levels];
    let mut new = now.clone();
    for (place, cost) in now[..2 * masks * levels].iter_mut().enumerate() {
        *cost = -(content(place % levels) * cheapest / 100);
    }
    let stands = |now: &[i64], rows: &mut [i64]| {
        for (row, states) in rows.chunks_exact_mut(levels).zip(now.chunks_exact(2 * levels)) {
            row.copy_from_slice(&states[..levels]);
        }
    };
    let mut stand: Rows = vec![0; values * masks * levels];
    stands(&now, &mut stand);
    // later[k]: a mill that stands k + 1 hours from now, up to the end of the year. After it nothing more is drawn.
    let mut later = VecDeque::from([stand.clone()]);
    // The sum of `later` over a repair that begins now, each hour with what the silo has lost till then.
    let mut sums: Rows = stand.iter().map(|value| value * times).collect();
    let mut broken = sums.clone();
    let (mut run, mut old) = (vec![0; levels], vec![0; levels]);
    let mut found = vec![Vec::new(); asked.len()];
    let mut wants = vec![false; 2 * masks * levels];

    for (at, &Hour { period, month }) in hours.iter().enumerate().rev() {
        ctl.step()?;
        if hours.get(at + 1).is_some_and(|next| next.month != month) {
            sizes.forget(&mut now, 2 * levels);
            sizes.forget(&mut sums, levels);
            for rows in &mut later {
                sizes.forget(rows, levels);
            }
        }
        // The hour after the longest repair leaves the sum. Behind the end of the year it is the end itself.
        let last = later.len() - 1;
        let gone = if last >= length { length } else { last };
        for place in 0..values * masks {
            let (row, lack) = (place * levels..(place + 1) * levels, sizes.lack[place / masks]);
            // A mill that stands in this hour, or one whose repair begins in it.
            less(&later[0][row.clone()], lack, step, &mut stand[row.clone()]);
            less(&sums[row.clone()], lack * times, step, &mut broken[row.clone()]);
            less(&later[gone][row.clone()], lack, step * (gone + 1), &mut old);
            for ((broken, stand), old) in broken[row.clone()].iter_mut().zip(&stand[row]).zip(&old) {
                *broken += stand - old;
            }
        }
        std::mem::swap(&mut sums, &mut broken);

        let bit = 1 << period;
        let Period { energy, month: charge } = periods[period];
        for mask in 0..masks {
            let unpaid = i64::from(mask & bit == 0);
            let (off, on) = wants[sizes.state(0, mask, false)..][..2 * levels].split_at_mut(levels);
            for value in 0..values {
                let row = sizes.row(value, mask);
                let (stand, sums) = (&stand[row..][..levels], &sums[row..][..levels]);
                let runs = &now[sizes.state(value, mask | bit, true)..][gain.min(levels)..levels];
                let (new_off, new_on) = new[2 * row..][..2 * levels].split_at_mut(levels);
                // What an hour of running adds, and what a start does.
                let (extra, start) = match value {
                    COST => (energy + unpaid * charge, mill.start),
                    STARTS => (0, ONE),
                    _ if value == 3 + period => (ONE, 0),
                    _ if value == 3 + count + period => (unpaid * ONE, 0),
                    _ => (0, 0),
                };
                if value > STARTS {
                    // Whether the mill ran before makes no difference to what running leads to.
                    sizes.run(runs, sums, extra, |level| off[level] || on[level], &mut run);
                    choose(off, &run, stand, new_off);
                    choose(on, &run, stand, new_on);
                    continue;
                }
                for (ran, extra, wants, new) in
                    [(false, extra + start, &mut *off, new_off), (true, extra, &mut *on, new_on)]
                {
                    let least = value == COST && rule == Rule::Best;
                    if value == COST {
                        for (level, wants) in wants.iter_mut().enumerate() {
                            *wants = level + gain < levels
                                && match rule {
                                    Rule::Best => true,
                                    Rule::UntilFull => ran || content(level) <= high * 2 / 3,
                                    Rule::NeverIn(dear) => period != dear && (ran || content(level) <= high * 9 / 10),
                                };
                        }
                    }
                    sizes.run(runs, sums, extra, |level| wants[level], &mut run);
                    if least {
                        for ((wants, run), stand) in wants.iter_mut().zip(&run).zip(stand) {
                            *wants &= run < stand;
                        }
                    }
                    choose(wants, &run, stand, new);
                }
            }
        }
        std::mem::swap(&mut now, &mut new);
        let mut rows = if later.len() > length { later.pop_back().expect("it has hours") } else { stand.clone() };
        stands(&now, &mut rows);
        later.push_front(rows);
        for (found, (_, mask)) in found.iter_mut().zip(asked).filter(|(_, (hour, _))| *hour == at) {
            let begins = sizes.state(0, *mask, false);
            let wants = &wants[begins..begins + levels];
            let first = |&level: &usize| wants[level] && (level == 0 || !wants[level - 1]);
            let last = |&level: &usize| wants[level] && (level + 1 == levels || !wants[level + 1]);
            *found = (0..levels).filter(first).zip((0..levels).filter(last)).collect();
        }
    }
    let half = small(high / 2 / unit);
    let told = |value: usize| now[sizes.state(value, 0, false) + half];
    let mean = Mean {
        cost: told(COST),
        starts: told(STARTS),
        short: told(SHORT),
        hours: (0..count).map(|period| told(3 + period)).collect(),
        months: (0..count).map(|period| told(3 + count + period)).collect(),
    };
    Ok((mean, found))
}
