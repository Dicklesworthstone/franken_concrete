//! Two dispatchers on the same days.

use crate::day::Day;
use crate::play::Refused;
use crate::policy::{Dispatcher, play};
use crate::score::{Money, score};
use std::cmp::Ordering;
use std::fmt;

/// One day's money under each of two dispatchers.
pub type Both = (u64, [Money; 2]);

/// Hundredths of a cent, or of a plain number for [`Paired::gain`]: an exact figure rounded once, half to even.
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

/// Plays the days `seeds` with both dispatchers. `make` returns fresh ones, so that no day remembers another.
///
/// # Errors
///
/// The first action that the rules do not allow, from either.
pub fn days(
    seeds: impl IntoIterator<Item = u64>,
    make: [&dyn Fn() -> Box<dyn Dispatcher>; 2],
) -> Result<Vec<Both>, Refused> {
    let mut out = Vec::new();
    for seed in seeds {
        let mut money = [Money::default(); 2];
        for (money, make) in money.iter_mut().zip(make) {
            let game = play(Day::new(seed), make().as_mut())?;
            *money = score(game.day(), game.log());
        }
        out.push((seed, money));
    }
    Ok(out)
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
