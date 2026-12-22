//! Two dispatchers on the same days.

use crate::day::Day;
use crate::play::Refused;
use crate::policy::{Dispatcher, play};
use crate::score::{Money, score};

/// One day's money under each of two dispatchers.
pub type Both = (u64, [Money; 2]);

/// What two dispatchers earned on the same days. All money is in cents a day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paired {
    /// How many days.
    pub days: usize,
    /// Mean of the first dispatcher.
    pub first: f64,
    /// Mean of the second.
    pub second: f64,
    /// Mean of second minus first.
    pub difference: f64,
    /// Standard deviation of that difference from day to day.
    pub deviation: f64,
    /// How many times larger the variance would be if the two had played different days. None when the two always
    /// differ by the same amount.
    pub gain: Option<f64>,
}

impl Paired {
    /// The approximate 95% interval of the mean difference: 1.96 standard errors each way, for 30 days or more.
    #[must_use]
    pub fn interval(&self) -> Option<(f64, f64)> {
        let half = 1.96 * self.deviation / (self.days as f64).sqrt();
        (self.days >= 30).then_some((self.difference - half, self.difference + half))
    }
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

/// Mean and variance (over n − 1).
fn moments(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    (mean, values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / (n - 1.0))
}

/// The paired comparison. None for fewer than two days.
#[must_use]
pub fn paired(days: &[Both]) -> Option<Paired> {
    if days.len() < 2 {
        return None;
    }
    let of = |pick: &dyn Fn(&[Money; 2]) -> i64| -> Vec<f64> { days.iter().map(|(_, m)| pick(m) as f64).collect() };
    let (first, var_first) = moments(&of(&|m| m[0].total()));
    let (second, var_second) = moments(&of(&|m| m[1].total()));
    let (difference, var) = moments(&of(&|m| m[1].total() - m[0].total()));
    let gain = (var > 0.0).then(|| (var_first + var_second) / var);
    Some(Paired { days: days.len(), first, second, difference, deviation: var.sqrt(), gain })
}
