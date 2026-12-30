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

    /// The value for a silo of `level` less `down`. Below zero it lacks something, `times` over.
    fn below(&self, rows: &[i64], value: usize, level: usize, down: usize, times: i64) -> i64 {
        match level.checked_sub(down) {
            Some(left) => rows[left],
            None => rows[0] + self.lack[value] * times * i64::try_from(down - level).expect("a silo is small"),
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
    let mut lack = vec![0; 3 + 2 * count];
    lack[COST] = mill.lost * unit / 100;
    lack[SHORT] = unit * ONE / 100;
    let sizes = Sizes {
        values: lack.len(),
        masks: 1 << count,
        levels: small(high / unit) + 1,
        step: small(mill.share / unit),
        gain: small((100 - mill.share) / unit),
        length: small(2 * mill.repair - 1),
        lack,
    };
    let Sizes { values, masks, levels, step, gain, length, .. } = sizes;
    let times = 2 * mill.repair - 1;
    let content = |level: usize| i64::try_from(level).expect("a silo is small") * unit;
    let cheapest = periods.iter().map(|period| period.energy).min().expect("a tariff has a period");

    // What is left at the end is worth the energy that it would take in the cheapest period.
    let mut now = vec![0; 2 * values * masks * levels];
    for (place, cost) in now[..2 * masks * levels].iter_mut().enumerate() {
        *cost = -(content(place % levels) * cheapest / 100);
    }
    let stands = |now: &[i64]| -> Rows {
        now.chunks_exact(2 * levels).flat_map(|states| states[..levels].iter().copied()).collect()
    };
    // later[k]: a mill that stands k + 1 hours from now, up to the end of the year. After it nothing more is drawn.
    let mut later = VecDeque::from([stands(&now)]);
    // The sum of `later` over a repair that begins now, each hour with what the silo has lost till then.
    let mut sums: Rows = later[0].iter().map(|value| value * times).collect();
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
        let mut broken = vec![0; sums.len()];
        for value in 0..values {
            for mask in 0..masks {
                let row = sizes.row(value, mask);
                let [next, sum, old] = [&later[0], &sums, &later[gone]].map(|rows| &rows[row..row + levels]);
                for level in 0..levels {
                    broken[row + level] = sizes.below(next, value, level, step, 1)
                        + sizes.below(sum, value, level, step, times)
                        - sizes.below(old, value, level, step * (gone + 1), 1);
                }
            }
        }
        sums = broken;

        let bit = 1 << period;
        let Period { energy, month: charge } = periods[period];
        let mut new = vec![0; now.len()];
        for mask in 0..masks {
            let unpaid = mask & bit == 0;
            for on in [false, true] {
                let more = |value: usize| match value {
                    COST => energy + if on { 0 } else { mill.start } + if unpaid { charge } else { 0 },
                    STARTS => i64::from(!on) * ONE,
                    SHORT => 0,
                    _ if value == 3 + period => ONE,
                    _ if value == 3 + count + period => i64::from(unpaid) * ONE,
                    _ => 0,
                };
                let chosen = sizes.state(0, mask, on);
                for value in 0..values {
                    let (row, to) = (sizes.row(value, mask), sizes.state(value, mask, on));
                    let runs = &now[sizes.state(value, mask | bit, true)..][..levels];
                    let next = &later[0][row..row + levels];
                    let extra = more(value);
                    for level in 0..levels {
                        let stand = sizes.below(next, value, level, step, 1);
                        // Once in `gap` hours it breaks, and then every length of the repair is equally likely.
                        let run = || {
                            let good = (runs[level + gain] + extra) * times * (mill.gap - 1);
                            (good + sums[row + level]).div_euclid(mill.gap * times)
                        };
                        if value == COST {
                            wants[chosen + level] = level + gain < levels
                                && match rule {
                                    Rule::Best => run() < stand,
                                    Rule::UntilFull => on || content(level) <= high * 2 / 3,
                                    Rule::NeverIn(dear) => period != dear && (on || content(level) <= high * 9 / 10),
                                };
                        }
                        new[to + level] = if wants[chosen + level] { run() } else { stand };
                    }
                }
            }
        }
        now = new;
        later.push_front(stands(&now));
        later.truncate(length + 1);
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
