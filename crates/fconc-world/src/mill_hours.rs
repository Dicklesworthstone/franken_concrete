//! When to run a mill that fills a silo, at prices that change by the hour (plan §44.54, BD-141).
//!
//! A mill runs or stands for whole hours. While it runs, `rate` goes into the silo each hour; what is drawn from the
//! silo goes on all the time. Amounts may have any unit as long as it is the same one throughout. Prices are whole
//! cents per MWh and power is in kW, so money is in thousandths of a cent. [`plan`] finds the cheapest hours there are;
//! [`year`] plays a long span of real prices with breakdowns, one [`Way`] of running the mill at a time.
//!
//! `reference/mill_hours.py` is a second implementation of the same rules, and `fconc mill hours` and `fconc mill year`
//! are held to its answers.

use crate::draws::{Stream, between, draw};
use fconc_core::kernel::{KernelCtl, Stopped};

/// More than any plan can cost.
const FAR: i128 = i128::MAX / 4;
/// What a unit costs that the silo lacks for an hour below the amount to keep back.
const SHORT: i128 = 200_000_000;
/// The hour at which the next day's prices are known.
pub const OUT: u8 = 13;
/// How many hours [`year`] plans ahead.
pub const LOOK: usize = 72;
/// The mean of so many past days stands for a day that is not known yet.
pub const LIKE: usize = 14;
/// Percent of the silo that [`year`]'s plans keep back for breakdowns.
pub const BACK: i64 = 30;

/// The mill, its silo and how things stand now.
#[derive(Clone, Copy, Debug)]
pub struct Mill {
    /// What goes into the silo in an hour of running.
    pub rate: i64,
    /// The power it takes, in kW.
    pub kw: i64,
    /// What is in the silo now.
    pub level: i64,
    /// What a plan keeps in the silo for breakdowns.
    pub low: i64,
    /// What the silo holds.
    pub high: i64,
    /// Whether it runs now.
    pub on: bool,
    /// What a start costs, in thousandths of a cent.
    pub start: i64,
}

/// The hours to run, and what they cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// Whether to run, for each hour.
    pub run: Vec<bool>,
    /// Power and starts, in thousandths of a cent, and [`SHORT`] for what the silo lacks.
    pub cost: i128,
}

/// The price that a share of the hours, in percent, does not exceed.
///
/// # Panics
/// Without prices.
#[must_use]
pub fn price_at(prices: &[i64], share: i64) -> i64 {
    let mut sorted = prices.to_vec();
    sorted.sort_unstable();
    let last = i64::try_from(sorted.len()).expect("a plan is short") - 1;
    sorted[usize::try_from(last * share / 100).expect("a share is not negative")]
}

/// The cheapest hours to run, when `drawn` leaves the silo in each and the mill has to stand where `barred` says so.
/// `share` is the percent of the hours that the mill needs in the long run; what is in the silo at the end counts at
/// [`price_at`] that share.
///
/// Of plans that cost the same it takes the one that stands in the last hour, then the one with the fewest hours; going
/// back from there, an hour that stands comes after one that stands, and an hour that runs after one that runs.
///
/// # Panics
/// Without prices, or if `drawn` or `barred` is shorter than they are.
#[must_use]
pub fn plan(mill: &Mill, prices: &[i64], drawn: &[i64], barred: &[bool], share: i64) -> Plan {
    let hours = prices.len();
    let worth = i128::from(price_at(prices, share)) * i128::from(mill.kw);
    let start = i128::from(mill.start);
    let mut stand = vec![FAR; hours + 1];
    let mut run = vec![FAR; hours + 1];
    if mill.on {
        run[0] = 0
    } else {
        stand[0] = 0
    }
    // For each hour and each number of hours run: whether the hour before it ran, if this one stands and if it runs.
    let mut came: Vec<(Vec<bool>, Vec<bool>)> = Vec::with_capacity(hours);
    let mut level = mill.level;
    for (hour, &price) in prices.iter().enumerate() {
        level -= drawn[hour];
        let power = i128::from(price) * i128::from(mill.kw);
        let (mut next_stand, mut next_run) = (vec![FAR; hours + 1], vec![FAR; hours + 1]);
        let (mut from_run, mut stayed) = (vec![false; hours + 1], vec![false; hours + 1]);
        let mut after = level;
        for ran in 0..=hour + 1 {
            let short = i128::from((mill.low - after).max(0)) * SHORT;
            from_run[ran] = run[ran] < stand[ran];
            let least = run[ran].min(stand[ran]);
            if least < FAR {
                next_stand[ran] = least + short;
            }
            if ran > 0 && after <= mill.high && !barred[hour] {
                let begun = stand[ran - 1] + start;
                stayed[ran] = run[ran - 1] <= begun;
                let least = run[ran - 1].min(begun);
                if least < FAR {
                    next_run[ran] = least + power + short;
                }
            }
            after += mill.rate;
        }
        (stand, run) = (next_stand, next_run);
        came.push((from_run, stayed));
    }
    let mut best: Option<(i128, bool, usize, i128)> = None;
    for (on, costs) in [(false, &stand), (true, &run)] {
        let mut left = level;
        for (ran, &cost) in costs.iter().enumerate() {
            if cost < FAR {
                let total = cost * i128::from(mill.rate) - i128::from(left) * worth;
                if best.is_none_or(|(least, ..)| total < least) {
                    best = Some((total, on, ran, cost));
                }
            }
            left += mill.rate;
        }
    }
    let (_, mut on, mut ran, cost) = best.expect("a mill can always stand");
    let mut chosen = vec![false; hours];
    for (hour, (from_run, stayed)) in came.iter().enumerate().rev() {
        chosen[hour] = on;
        if on {
            on = stayed[ran];
            ran -= 1;
        } else {
            on = from_run[ran];
        }
    }
    Plan { run: chosen, cost }
}

/// The hours that a mill runs whose crew looks at no price: until the silo is full, and again when a third is gone or
/// less is left than should be kept back.
///
/// # Panics
/// If `barred` is shorter than `drawn`.
#[must_use]
pub fn until_full(mill: &Mill, drawn: &[i64], barred: &[bool]) -> Vec<bool> {
    let (mut on, mut level) = (mill.on, mill.level);
    let one = |(hour, out): (usize, &i64)| {
        let room = level + mill.rate - out <= mill.high;
        on = !barred[hour] && room && (on || level * 3 <= mill.high * 2 || level < mill.low);
        level += if on { mill.rate - out } else { -out };
        on
    };
    drawn.iter().enumerate().map(one).collect()
}

/// What chosen hours come to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tally {
    /// What is in the silo after each hour. Below zero is what it lacks.
    pub levels: Vec<i64>,
    /// Thousandths of a cent for power, without the starts.
    pub power: i128,
    /// How often the mill starts.
    pub starts: i64,
    /// How many hours it runs.
    pub ran: i64,
}

/// Adds up the hours that `run` names.
#[must_use]
pub fn tally(mill: &Mill, prices: &[i64], drawn: &[i64], run: &[bool]) -> Tally {
    let mut sum = Tally { levels: Vec::with_capacity(run.len()), power: 0, starts: 0, ran: 0 };
    let (mut on, mut level) = (mill.on, mill.level);
    for ((&runs, &price), out) in run.iter().zip(prices).zip(drawn) {
        level -= out;
        if runs {
            level += mill.rate;
            sum.power += i128::from(price) * i128::from(mill.kw);
            sum.ran += 1;
            sum.starts += i64::from(!on);
        }
        on = runs;
        sum.levels.push(level);
    }
    sum
}

/// How a mill is run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Until the silo is full, and again when a third of it is gone. Nobody looks at a price.
    Full,
    /// Every day but for the same hours.
    Timetable,
    /// By a plan made at [`OUT`], when the next day's prices are known. The days after are taken to be like past ones.
    Ahead,
    /// The same, but the days after are known too, as nobody can know them.
    Told,
}

/// A mill of which only what matters for its cost is given.
#[derive(Clone, Copy, Debug)]
pub struct Case {
    /// Percent of the hours that it has to run.
    pub share: i64,
    /// For how many days the full silo lasts.
    pub days: i64,
    /// The power it takes, in kW.
    pub kw: i64,
    /// What a start costs, in thousandths of a cent.
    pub start: i64,
    /// It breaks once in so many hours of running.
    pub gap: i64,
    /// It then stands for so many hours on average.
    pub repair: i64,
}

/// What a span of hours came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Year {
    /// Power and starts, in thousandths of a cent.
    pub spent: i128,
    /// Hours that the mill ran.
    pub ran: i64,
    /// How often it started.
    pub starts: i64,
    /// What could not be drawn because the silo was empty, in hundredths of what the mill makes in an hour.
    pub short: i64,
    /// What the silo holds in the end, in the same unit. It began half full.
    pub level: i64,
    /// Hours played.
    pub hours: i64,
}

/// `a / b` to the nearest whole number, for `b` above 0; halves go up, also below zero.
#[must_use]
pub fn half_up(a: i128, b: i128) -> i128 {
    (2 * a + b).div_euclid(2 * b)
}

fn mean(total: i64, count: i64) -> i64 {
    (2 * total + count).div_euclid(2 * count)
}

/// The mean price at each hour of the day.
fn by_hour(prices: &[i64], clock: &[u8]) -> [i64; 24] {
    let (mut total, mut count) = ([0_i64; 24], [0_i64; 24]);
    for (price, &hour) in prices.iter().zip(clock) {
        if hour < 24 {
            total[usize::from(hour)] += price;
            count[usize::from(hour)] += 1;
        }
    }
    std::array::from_fn(|hour| mean(total[hour], count[hour].max(1)))
}

/// The hours at which a timetable stands: one block a day, where these prices were highest on average. The mill gets 8%
/// more hours than it needs, so that it can make up for breakdowns.
#[must_use]
pub fn standing(prices: &[i64], clock: &[u8], share: i64) -> [bool; 24] {
    let need = usize::try_from((share * 24 * 108 / 10_000 + 1).min(24)).expect("a share is not negative");
    let usual = by_hour(prices, clock);
    let of = |first: usize| (0..24 - need).map(|step| usual[(first + step) % 24]).sum::<i64>();
    let first = (1..24).fold(0, |best, first| if of(first) > of(best) { first } else { best });
    let mut stands = [false; 24];
    for step in 0..24 - need {
        stands[(first + step) % 24] = true;
    }
    stands
}

/// The prices of the hours from `known` to `last` as the past ones suggest them.
fn guess(prices: &[i64], clock: &[u8], known: usize, last: usize) -> Vec<i64> {
    let (mut total, mut count) = ([0_i64; 25], [0_i64; 25]);
    for hour in known.saturating_sub(24 * LIKE)..known {
        total[usize::from(clock[hour])] += prices[hour];
        count[usize::from(clock[hour])] += 1;
    }
    let all = mean(total.iter().sum(), count.iter().sum::<i64>().max(1));
    let like = |&hour: &u8| match count[usize::from(hour)] {
        0 => all,
        n => mean(total[usize::from(hour)], n),
    };
    clock[known..last].iter().map(like).collect()
}

/// Plays the hours from `begin` on. `clock` is the hour of the day of each price: 0 to 23, and 24 on the longest day.
///
/// The silo loses `share` hundredths of what the mill makes in an hour, every hour. The seed alone fixes in which hours
/// a running mill would break and for how long, so all ways meet the same luck. A step of `ctl` is one hour.
///
/// # Errors
/// [`Stopped`] by `ctl`.
///
/// # Panics
/// If `clock` is shorter than `prices` or `begin` is not one of its hours.
pub fn year(
    prices: &[i64],
    clock: &[u8],
    begin: usize,
    way: Way,
    case: &Case,
    seed: u64,
    ctl: &KernelCtl<'_>,
) -> Result<Year, Stopped> {
    let Case { share, days, kw, start, gap, repair } = *case;
    let high = share * 24 * days;
    let mut mill = Mill { rate: 100, kw, level: high / 2, low: high * BACK / 100, high, on: false, start };
    let mut played = Year { spent: 0, ran: 0, starts: 0, short: 0, level: 0, hours: 0 };
    let stands = if way == Way::Timetable { standing(&prices[..begin], &clock[..begin], share) } else { [false; 24] };
    let planned = matches!(way, Way::Ahead | Way::Told);
    let (mut down, mut known) = (0, begin);
    let mut ahead: std::vec::IntoIter<bool> = Vec::new().into_iter();
    for hour in begin..prices.len() {
        ctl.step()?;
        if planned {
            let out = clock[hour] == OUT;
            if out || hour == begin {
                ahead = Vec::new().into_iter();
                let (mut nights, enough) = (0, if out { 2 } else { 1 });
                known = hour + 1;
                while known < prices.len() {
                    nights += i32::from(clock[known] == 0);
                    if nights >= enough {
                        break;
                    }
                    known += 1;
                }
            }
            if down == 0 && ahead.as_slice().is_empty() {
                let last = known.max((hour + LOOK).min(prices.len()));
                let seen = if way == Way::Told {
                    prices[hour..last].to_vec()
                } else {
                    [&prices[hour..known], &guess(prices, clock, known, last)].concat()
                };
                let hours = seen.len();
                ahead = plan(&mill, &seen, &vec![share; hours], &vec![false; hours], share).run.into_iter();
            }
        }
        let broken = down > 0;
        let mut want = if broken {
            down -= 1;
            ahead = Vec::new().into_iter();
            false
        } else {
            match way {
                Way::Full => mill.on || mill.level <= high * 2 / 3,
                Way::Timetable => !stands[usize::from(clock[hour]) % 24] || mill.level < high / 4,
                Way::Ahead | Way::Told => ahead.next().expect("a plan covers the hours until the next one"),
            }
        };
        if mill.level + 100 - share > high {
            want = false;
        } else if !broken && !planned && mill.level < share {
            want = true;
        }
        let entity = u64::try_from(hour).expect("an hour fits");
        if want && between(draw(seed, Stream::Stops, entity, 0), 1, gap) == 1 {
            want = false;
            down = between(draw(seed, Stream::StopLength, entity, 0), 1, 2 * repair - 1) - 1;
            ahead = Vec::new().into_iter();
        }
        if want {
            played.ran += 1;
            played.spent += i128::from(prices[hour]) * i128::from(kw);
            if !mill.on {
                played.starts += 1;
                played.spent += i128::from(start);
            }
            mill.level += 100;
        }
        mill.on = want;
        mill.level -= share;
        if mill.level < 0 {
            played.short -= mill.level;
            mill.level = 0;
        }
    }
    played.level = mill.level;
    played.hours = i64::try_from(prices.len() - begin).expect("a span is short");
    Ok(played)
}
