//! Two dispatchers on the same days, against each other and against the ceiling.

use crate::ceiling::{TWELFTHS, bad_luck, ceiling};
use crate::day::Day;
use crate::play::{Game, Refused};
use crate::policy::{Dispatcher, play};
use crate::score::{Money, score};
use fconc_core::kernel::{KernelCtl, Stopped};
use std::cmp::Ordering;
use std::fmt;

/// Why the days were not all played.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ended {
    /// A dispatcher asked for something that the rules do not allow.
    Refused(Refused),
    /// The control of the calculation stopped it.
    Stopped(Stopped),
}

impl fmt::Display for Ended {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(why) => why.fmt(f),
            Self::Stopped(why) => why.fmt(f),
        }
    }
}

impl std::error::Error for Ended {}

/// One day's money under each of two dispatchers.
pub type Both = (u64, [Money; 2]);

/// One day's ceiling, and the bad luck of two dispatchers on it: twelfths of a cent, all three.
pub type Limits = (i64, [i64; 2]);

/// Hundredths of a cent, of a percent for [`Reach::share`], or of a plain number for [`Paired::gain`]: an exact figure
/// rounded once, half to even.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hundredths(pub i128);

impl fmt::Display for Hundredths {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let size = self.0.unsigned_abs();
        write!(f, "{}{}.{:02}", if self.0 < 0 { "-" } else { "" }, size / 100, size % 100)
    }
}

/// What two dispatchers earned on the same days. All money is in cents a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paired {
    /// How many days.
    pub days: usize,
    /// Mean of the first dispatcher.
    pub first: Hundredths,
    /// Mean of the second.
    pub second: Hundredths,
    /// Mean of second minus first.
    pub difference: Hundredths,
    /// The approximate 95% interval of the mean difference: 1.96 standard errors each way. None below 30 days.
    pub interval: Option<[Hundredths; 2]>,
    /// Standard deviation of that difference from day to day.
    pub deviation: Hundredths,
    /// How many times larger the variance would be if the two had played different days. None when the two always
    /// differ by the same amount.
    pub gain: Option<Hundredths>,
}

/// How two dispatchers did against the ceiling of the same days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach {
    /// Mean ceiling, in cents a day. No dispatcher that knows no draw in advance can earn more on average.
    pub ceiling: Hundredths,
    /// What the drawn times cost each of them beyond their means, in cents a day.
    pub bad_luck: [Hundredths; 2],
    /// The part of the way from the first dispatcher up to the ceiling that the second one goes, in percent, with every
    /// drawn time at its mean. The best possible dispatcher is at or below the ceiling, so of the way up to that one the
    /// second goes at least as far. None unless the second earns more than the first.
    pub share: Option<Hundredths>,
}

/// Plays each of `days` with every dispatcher, and keeps what `keep` takes from the finished games. `make` returns
/// fresh dispatchers, so that no day remembers another. A step of `ctl` is one day with one dispatcher.
///
/// # Errors
///
/// The first action that the rules do not allow, from any of them, or the stop by `ctl`.
pub fn each<T, const N: usize>(
    days: impl IntoIterator<Item = Day>,
    make: [&dyn Fn() -> Box<dyn Dispatcher>; N],
    mut keep: impl FnMut([&Game; N]) -> T,
    ctl: &KernelCtl<'_>,
) -> Result<Vec<T>, Ended> {
    let mut out = Vec::new();
    for day in days {
        let games = make.iter().map(|make| {
            ctl.step().map_err(Ended::Stopped)?;
            play(day.clone(), make().as_mut()).map_err(Ended::Refused)
        });
        let games = games.collect::<Result<Vec<_>, _>>()?;
        out.push(keep(std::array::from_fn(|who| &games[who])));
    }
    Ok(out)
}

/// The money of the same day, played twice.
#[must_use]
pub fn earned(games: [&Game; 2]) -> Both {
    (games[0].day().seed, games.map(|game| score(game.day(), game.log())))
}

/// The ceiling and the bad luck of the same day, played twice.
#[must_use]
pub fn limits(games: [&Game; 2]) -> Limits {
    (ceiling(games[0].day()), games.map(|game| bad_luck(game.day(), game.log())))
}

/// Plays the days `seeds` with both dispatchers for their money alone.
///
/// # Errors
///
/// The first action that the rules do not allow, from either.
pub fn days(
    seeds: impl IntoIterator<Item = u64>,
    make: [&dyn Fn() -> Box<dyn Dispatcher>; 2],
) -> Result<Vec<Both>, Ended> {
    each(seeds.into_iter().map(Day::new), make, earned, &KernelCtl::free())
}

/// Two dispatchers against the ceiling. `limits` are of the same days as `days`. None without days.
#[must_use]
pub fn reach(days: &[Both], limits: &[Limits]) -> Option<Reach> {
    let n = i128::try_from(days.len()).ok().filter(|n| *n > 0 && days.len() == limits.len())?;
    let twelfths = i128::from(TWELFTHS);
    let mean = |sum: i128| nearest(100 * sum, twelfths * n);
    let top: i128 = limits.iter().map(|(ceiling, _)| i128::from(*ceiling)).sum();
    let luck = [0, 1].map(|who: usize| limits.iter().map(|(_, luck)| i128::from(luck[who])).sum::<i128>());
    let [first, second] =
        [0, 1].map(|who| twelfths * days.iter().map(|(_, m)| i128::from(m[who].total())).sum::<i128>() + luck[who]);
    Some(Reach {
        ceiling: mean(top),
        bad_luck: luck.map(mean),
        share: (second > first && top > first).then(|| nearest(100 * 100 * (second - first), top - first)),
    })
}

/// `over / under`, rounded half to even. `under` is above zero.
fn nearest(over: i128, under: i128) -> Hundredths {
    let (whole, rest) = (over.div_euclid(under), over.rem_euclid(under));
    let up = match rest.cmp(&(under - rest)) {
        Ordering::Less => false,
        Ordering::Equal => whole % 2 != 0,
        Ordering::Greater => true,
    };
    Hundredths(whole + i128::from(up))
}

/// The sum of `values`, and n(n − 1) times their variance over n − 1: whole numbers both.
fn moments(values: &[i128]) -> Option<(i128, i128)> {
    let n = i128::try_from(values.len()).ok()?;
    let sum = values.iter().try_fold(0_i128, |sum, value| sum.checked_add(*value))?;
    let squares = values.iter().try_fold(0_i128, |sum, value| sum.checked_add(value.checked_mul(*value)?))?;
    Some((sum, n.checked_mul(squares)?.checked_sub(sum.checked_mul(sum)?)?))
}

/// The paired comparison, in whole numbers up to its last step. A square root is taken to a thousandth of the last
/// digit shown. None for fewer than two days, and for money past what an `i128` can square: above 60 million dollars
/// a day, for 5,000 days.
#[must_use]
pub fn paired(days: &[Both]) -> Option<Paired> {
    const FINER: i128 = 1_000;
    let n = i128::try_from(days.len()).ok().filter(|n| *n >= 2)?;
    let of = |pick: &dyn Fn(&[Money; 2]) -> i128| moments(&days.iter().map(|(_, m)| pick(m)).collect::<Vec<_>>());
    let [one, two] = [0, 1].map(|who: usize| move |m: &[Money; 2]| i128::from(m[who].total()));
    let ((first, spread_first), (second, spread_second)) = (of(&one)?, of(&two)?);
    let (difference, spread) = of(&|m| two(m) - one(m))?;
    let mean = |sum: i128| nearest(100 * sum, n);
    // 1.96 standard errors are 196 √(spread / (n²(n − 1))) hundredths of a cent.
    let reach = spread.checked_mul(196 * 196 * FINER * FINER)?.checked_div(n - 1)?.isqrt();
    let end = |reach: i128| nearest(100 * FINER * difference + reach, FINER * n);
    let deviation = spread.checked_mul(100 * 100 * FINER * FINER)?.checked_div(n * (n - 1))?.isqrt();
    let gain = match spread {
        0 => None,
        _ => Some(nearest(spread_first.checked_add(spread_second)?.checked_mul(100)?, spread)),
    };
    Some(Paired {
        days: days.len(),
        first: mean(first),
        second: mean(second),
        difference: mean(difference),
        interval: (n >= 30).then(|| [end(-reach), end(reach)]),
        deviation: nearest(deviation, FINER),
        gain,
    })
}
