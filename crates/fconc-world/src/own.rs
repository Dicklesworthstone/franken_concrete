//! A supplied day, played with many draws of how long things take: what becomes of each order (plan §44.53, BD-140).
//!
//! `reference/day.py` works out the same figures from its own logs, and `crates/fconc-cli/tests/gym_day.rs` requires
//! equal ones.

use crate::day::{Day, Shift};
use crate::play::{Event, What};
use std::collections::{BTreeMap, BTreeSet};

/// What became of one order.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Outcome {
    /// Seconds from the crew's being ready to the first pour. None if nothing was poured.
    pub late: Option<i64>,
    /// Seconds that the crew waited in all. A crew whose concrete never comes, or not all of it, waits until the plants
    /// close.
    pub wait: i64,
    /// The longest pause inside the pour, in seconds. A pour that is never finished pauses until the plants close.
    pub gap: i64,
    /// Loads that the site refused.
    pub refused: usize,
    /// Half cubic yards that were never poured.
    pub short: i64,
    /// When the last of the concrete was poured. None if some never was.
    pub ends: Option<i64>,
}

/// What became of each order of a finished day, by its number.
#[must_use]
pub fn outcomes(day: &Day, log: &[Event]) -> Vec<Outcome> {
    let mut ready: Vec<i64> = day.orders.iter().map(|order| order.start).collect();
    let mut out: Vec<Outcome> =
        day.orders.iter().map(|order| Outcome { short: order.volume, ..Outcome::default() }).collect();
    for event in log {
        let Some(order) = event.order else { continue };
        let found = &mut out[order];
        match event.what {
            What::Ready => ready[order] = event.at,
            What::Refused => found.refused += 1,
            What::Poured => {
                found.ends = Some(event.at);
                found.short -= event.volume;
            }
            What::Pouring => {
                let idle = event.at - found.ends.unwrap_or(ready[order]);
                found.wait += idle;
                if found.ends.is_none() {
                    found.late = Some(idle);
                } else {
                    found.gap = found.gap.max(idle);
                }
            }
            _ => {}
        }
    }
    for (found, ready) in out.iter_mut().zip(ready).filter(|(found, _)| found.short > 0) {
        let poured = found.ends.take();
        let idle = (day.closes - poured.unwrap_or(ready)).max(0);
        found.wait += idle;
        if poured.is_some() {
            found.gap = found.gap.max(idle);
        }
    }
    out
}

/// How much the trucks of a finished day were out, from the start of loading until they stood empty at a plant.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TrucksOut {
    /// Seconds of all trucks together.
    pub spent: i64,
    /// The most that were out at once.
    pub most: usize,
    /// When the last one was home. None if none went out.
    pub last: Option<i64>,
}

/// How much the trucks were out.
#[must_use]
pub fn trucks_out(log: &[Event]) -> TrucksOut {
    let (mut found, mut out, mut full) = (TrucksOut::default(), BTreeMap::new(), BTreeSet::new());
    for event in log {
        let Some(truck) = event.truck else { continue };
        let home = match event.what {
            What::Loading => {
                out.insert(truck, event.at);
                found.most = found.most.max(out.len());
                false
            }
            What::Refused => {
                full.insert(truck);
                false
            }
            What::Back => !full.contains(&truck),
            What::Disposed => true,
            _ => false,
        };
        if home {
            full.remove(&truck);
            found.spent += out.remove(&truck).map_or(0, |began| event.at - began);
            found.last = Some(event.at);
        }
    }
    found
}

/// The least of `values` that at least `percent` of 100 of them do not exceed. None, for never, is above every number.
///
/// # Panics
///
/// Without a value, or for a percentage outside of 1 to 100.
#[must_use]
pub fn rank(mut values: Vec<Option<i64>>, percent: usize) -> Option<i64> {
    assert!(!values.is_empty() && (1..=100).contains(&percent), "a rank needs values and 1 to 100 percent");
    values.sort_unstable_by_key(|value| (value.is_none(), value.unwrap_or(0)));
    values[(percent * values.len()).div_ceil(100) - 1]
}

/// So many trucks in place of the listed ones, over the same shifts as nearly in proportion as whole trucks allow. Of
/// two shifts with an equal claim to a truck the one listed first gets it.
#[must_use]
pub fn shared(shifts: &[(Shift, usize)], total: usize) -> Vec<usize> {
    let every: usize = shifts.iter().map(|(_, count)| count).sum();
    let mut counts: Vec<usize> = shifts.iter().map(|(_, count)| count * total / every.max(1)).collect();
    let mut claims: Vec<usize> = (0..shifts.len()).collect();
    claims.sort_by_key(|at| (std::cmp::Reverse(shifts[*at].1 * total % every.max(1)), *at));
    let missing = total.saturating_sub(counts.iter().sum());
    for at in claims.into_iter().take(missing) {
        counts[at] += 1;
    }
    counts
}
