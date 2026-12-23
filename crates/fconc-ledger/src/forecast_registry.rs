//! Exact proper-score arithmetic (plan section 10.3, ADR-FCST-03).
//!
//! The constructors validate complete, immutable numeric forecast specifications. They do not
//! timestamp or register a forecast, authenticate a resolution, or establish forecast skill.
//! A registry must separately bind the target's measurand, units, support, source and vintage.
//!
//! Quantile, interval and WIS scores have the target's units; Brier and log scores are dimensionless.
//! Quantile/interval/WIS/Brier outputs are exact reduced rationals. Genuine unclipped log scores return
//! `-ln(p_obs)` in `f64` (returning `+inf` when a realized outcome was assigned probability 0); registering
//! any probability floor or clipping rule refuses `FCONC-REF-244` (`ImproperScore`; `FX-SCORE-FLOOR-01`).
//! A finite quantile grid is a QuantileScore, never CRPS.

use fconc_core::refusal::RefusalCode;
use fconc_core::units::{Rational, Result, UnitError};

pub mod calibration;
pub mod scorecard;

fn improper(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::ImproperScore, detail)
}

fn open_probability(value: Rational, name: &str) -> Result<()> {
    if value <= Rational::ZERO || value >= Rational::ONE {
        return Err(improper(name));
    }
    Ok(())
}

fn probability(value: Rational) -> Result<()> {
    if value < Rational::ZERO || value > Rational::ONE {
        return Err(improper("probabilities must lie in [0, 1]"));
    }
    Ok(())
}

/// Evaluate a nonnegative weighted distance without requiring an unweighted span to fit.
///
/// When the span crosses the signed-i128 boundary, applying the coefficient first permits
/// representable scores such as one half of the distance from i128::MIN to zero.
fn weighted_distance(high: Rational, low: Rational, weight: Rational) -> Result<Rational> {
    if weight == Rational::ZERO || high == low {
        return Ok(Rational::ZERO);
    }
    match high.checked_sub(low) {
        Ok(distance) => distance.checked_mul(weight),
        Err(error) if error.code == RefusalCode::QuantityOverflow => {
            high.checked_mul(weight)?.checked_sub(low.checked_mul(weight)?)
        }
        Err(error) => Err(error),
    }
}

fn divided_distance(
    high: Rational,
    low: Rational,
    numerator: Rational,
    denominator: Rational,
) -> Result<Rational> {
    if numerator == Rational::ZERO || high == low {
        return Ok(Rational::ZERO);
    }
    match numerator.checked_div(denominator) {
        Ok(weight) => weighted_distance(high, low, weight),
        Err(error) if error.code == RefusalCode::QuantityOverflow => {
            weighted_distance(high, low, numerator)?.checked_div(denominator)
        }
        Err(error) => Err(error),
    }
}

fn pinball(
    level: Rational,
    value: Rational,
    outcome: Rational,
    weight: Rational,
) -> Result<Rational> {
    if weight == Rational::ZERO || value == outcome {
        return Ok(Rational::ZERO);
    }
    let (high, low, probability) = if outcome > value {
        (outcome, value, level)
    } else {
        (value, outcome, Rational::ONE.checked_sub(level)?)
    };
    // The weight need not be normalized. Prefer cancellation in the coefficient, but if that
    // fraction exceeds the size budget, an outcome distance may cancel it instead.
    match probability.checked_mul(weight) {
        Ok(coefficient) => weighted_distance(high, low, coefficient),
        Err(error) if error.code == RefusalCode::QuantityOverflow => {
            weighted_distance(high, low, probability)?.checked_mul(weight)
        }
        Err(error) => Err(error),
    }
}

/// One quantile and its explicitly selected, unnormalized scoring weight.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Quantile {
    /// Probability level, strictly between zero and one.
    pub level: Rational,
    /// Forecast value in the target's declared units.
    pub value: Rational,
    /// Nonnegative weight. Zero weights are allowed, but a complete score needs a positive weight.
    pub weight: Rational,
}

/// A validated quantile grid. Stored levels, values and weights cannot be changed after construction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuantileForecast {
    quantiles: Vec<Quantile>,
}

impl QuantileForecast {
    /// Validate a nonempty grid with increasing levels and nondecreasing forecast values.
    ///
    /// Weights remain exactly as supplied; they are never normalized.
    ///
    /// # Errors
    /// 244 for invalid levels, crossed quantiles, negative weights or a grid with no positive weight.
    pub fn new(quantiles: Vec<Quantile>) -> Result<Self> {
        if quantiles.is_empty() {
            return Err(improper("a quantile score needs a nonempty grid"));
        }
        for quantile in &quantiles {
            open_probability(quantile.level, "quantile levels must lie strictly between zero and one")?;
            if quantile.weight < Rational::ZERO {
                return Err(improper("quantile weights cannot be negative"));
            }
        }
        if !quantiles.iter().any(|quantile| quantile.weight > Rational::ZERO) {
            return Err(improper("a quantile score needs at least one positive weight"));
        }
        for pair in quantiles.windows(2) {
            if pair[0].level >= pair[1].level {
                return Err(improper("quantile levels must be strictly increasing"));
            }
            if pair[0].value > pair[1].value {
                return Err(improper("forecast quantiles cannot cross"));
            }
        }
        Ok(Self { quantiles })
    }

    /// The immutable grid in its declared order.
    pub fn quantiles(&self) -> &[Quantile] {
        &self.quantiles
    }

    /// Sum the weighted pinball losses at every declared level.
    ///
    /// For an error e = outcome - quantile, pinball is level * e when e is nonnegative,
    /// and (1 - level) * (-e) otherwise. There is no implicit division by the grid size.
    ///
    /// # Errors
    /// 172 if exact arithmetic exceeds the reduced-rational size budget.
    pub fn score(&self, outcome: Rational) -> Result<Rational> {
        self.quantiles.iter().try_fold(Rational::ZERO, |sum, quantile| {
            sum.checked_add(pinball(quantile.level, quantile.value, outcome, quantile.weight)?)
        })
    }
}

/// A central prediction interval with an explicit tail probability alpha.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CentralInterval {
    alpha: Rational,
    lower: Rational,
    upper: Rational,
}

impl CentralInterval {
    /// Construct a central interval. Its nominal coverage is 1 - alpha.
    ///
    /// Equal bounds are valid for a degenerate predictive distribution.
    ///
    /// # Errors
    /// 244 if alpha is outside (0, 1) or the lower bound exceeds the upper bound.
    pub fn new(alpha: Rational, lower: Rational, upper: Rational) -> Result<Self> {
        open_probability(alpha, "an interval score requires alpha strictly between zero and one")?;
        if lower > upper {
            return Err(improper("an interval's lower bound cannot exceed its upper bound"));
        }
        Ok(Self { alpha, lower, upper })
    }

    /// Registered tail probability.
    pub const fn alpha(&self) -> Rational {
        self.alpha
    }

    /// Lower forecast quantile.
    pub const fn lower(&self) -> Rational {
        self.lower
    }

    /// Upper forecast quantile.
    pub const fn upper(&self) -> Rational {
        self.upper
    }

    /// The Winkler interval score: width plus 2 / alpha times the distance outside the interval.
    ///
    /// Both endpoints lie inside the interval, so their tail penalty is zero.
    ///
    /// # Errors
    /// 172 if exact arithmetic exceeds the reduced-rational size budget.
    pub fn winkler(&self, outcome: Rational) -> Result<Rational> {
        let width = self.upper.checked_sub(self.lower)?;
        let outside = if outcome < self.lower {
            self.lower.checked_sub(outcome)?
        } else if outcome > self.upper {
            outcome.checked_sub(self.upper)?
        } else {
            return Ok(width);
        };
        width.checked_add(outside.checked_div(self.alpha)?.checked_mul(Rational::integer(2))?)
    }
}

/// A median and nested central intervals for the conventional weighted interval score.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WisForecast {
    median: Rational,
    intervals: Vec<CentralInterval>,
}

impl WisForecast {
    /// Validate a median and at least one central interval.
    ///
    /// Alphas must be strictly increasing: intervals move from wider nominal coverage to narrower.
    /// Every interval must contain the median, and narrower intervals cannot extend outside wider ones.
    ///
    /// # Errors
    /// 244 for empty, duplicate, unordered or incoherent intervals.
    pub fn new(median: Rational, intervals: Vec<CentralInterval>) -> Result<Self> {
        if intervals.is_empty() {
            return Err(improper("WIS requires a median and at least one interval with an explicit alpha"));
        }
        if intervals.iter().any(|interval| median < interval.lower || median > interval.upper) {
            return Err(improper("every central interval must contain the median"));
        }
        for pair in intervals.windows(2) {
            if pair[0].alpha >= pair[1].alpha {
                return Err(improper("WIS alphas must be strictly increasing"));
            }
            if pair[0].lower > pair[1].lower || pair[0].upper < pair[1].upper {
                return Err(improper("WIS central intervals must be nested"));
            }
        }
        Ok(Self { median, intervals })
    }

    /// The immutable forecast median.
    pub const fn median(&self) -> Rational {
        self.median
    }

    /// The immutable intervals, in increasing-alpha order.
    pub fn intervals(&self) -> &[CentralInterval] {
        &self.intervals
    }

    /// Compute [0.5 * absolute median error + sum(alpha / 2 * Winkler)] / (K + 0.5).
    ///
    /// The expanded form is [absolute median error + sum(alpha * width + 2 * tail distance)]
    /// / (2K + 1). It avoids constructing an enormous 2 / alpha penalty only to cancel it again.
    ///
    /// # Errors
    /// 172 if exact arithmetic exceeds the reduced-rational size budget.
    pub fn score(&self, outcome: Rational) -> Result<Rational> {
        let count = i128::try_from(self.intervals.len())
            .ok()
            .and_then(|n| n.checked_mul(2))
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| UnitError::new(RefusalCode::QuantityOverflow, "too many WIS intervals"))?;
        let divisor = Rational::integer(count);
        let mut sum = divided_distance(
            self.median.max(outcome), self.median.min(outcome), Rational::ONE, divisor,
        )?;
        for interval in &self.intervals {
            sum = sum.checked_add(divided_distance(
                interval.upper, interval.lower, interval.alpha, divisor,
            )?)?;
            let outside = if outcome < interval.lower {
                Some((interval.lower, outcome))
            } else if outcome > interval.upper {
                Some((outcome, interval.upper))
            } else {
                None
            };
            if let Some((high, low)) = outside {
                sum = sum.checked_add(divided_distance(high, low, Rational::integer(2), divisor)?)?;
            }
        }
        Ok(sum)
    }
}

/// A probability for a binary event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BinaryForecast {
    probability: Rational,
}

impl BinaryForecast {
    /// Validate the event probability, including exact zero and one.
    ///
    /// # Errors
    /// 244 if probability is outside [0, 1].
    pub fn new(probability_of_event: Rational) -> Result<Self> {
        probability(probability_of_event)?;
        Ok(Self { probability: probability_of_event })
    }

    /// The immutable probability of a true outcome.
    pub const fn probability(&self) -> Rational {
        self.probability
    }

    /// Binary Brier loss (probability - indicator) squared, on the [0, 1] scale.
    ///
    /// # Errors
    /// 172 if exact arithmetic exceeds the reduced-rational size budget.
    pub fn brier(&self, outcome: bool) -> Result<Rational> {
        let observed = if outcome { Rational::ONE } else { Rational::ZERO };
        let error = self.probability.checked_sub(observed)?;
        error.checked_mul(error)
    }
}

pub use crate::log_score::LogScoreRule;

/// A complete categorical distribution with an exact probability sum of one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CategoricalForecast {
    probabilities: Vec<Rational>,
}

impl CategoricalForecast {
    /// Validate at least two probabilities. They are never clipped or silently renormalized.
    ///
    /// # Errors
    /// 244 for invalid probabilities or a sum other than one; 172 for unrepresentable exact arithmetic.
    pub fn new(probabilities: Vec<Rational>) -> Result<Self> {
        if probabilities.len() < 2 {
            return Err(improper("a categorical distribution needs at least two outcomes"));
        }
        let sum = probabilities.iter().try_fold(Rational::ZERO, |sum, &value| {
            probability(value)?;
            sum.checked_add(value)
        })?;
        if sum != Rational::ONE {
            return Err(improper("categorical probabilities must sum to exactly one"));
        }
        Ok(Self { probabilities })
    }

    /// Immutable category probabilities in their declared category order.
    pub fn probabilities(&self) -> &[Rational] {
        &self.probabilities
    }

    /// Sum the squared errors over every category, on the [0, 2] scale.
    ///
    /// The outcome is a zero-based category index. This is a sum, not a mean; for two categories
    /// it is twice the binary Brier convention. Category order is part of the caller's target binding.
    ///
    /// # Errors
    /// 244 for an unknown category; 172 for unrepresentable exact arithmetic.
    pub fn brier(&self, outcome: usize) -> Result<Rational> {
        if outcome >= self.probabilities.len() {
            return Err(improper("the observed category is outside the declared outcome set"));
        }
        self.probabilities.iter().enumerate().try_fold(Rational::ZERO, |sum, (index, probability)| {
            let observed = if index == outcome { Rational::ONE } else { Rational::ZERO };
            let error = probability.checked_sub(observed)?;
            sum.checked_add(error.checked_mul(error)?)
        })
    }
}
