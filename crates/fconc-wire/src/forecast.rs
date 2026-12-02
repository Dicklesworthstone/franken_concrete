//! Lossless proper-score results. Validation and scoring belong to the ledger's forecast registry.

use crate::Json;
use fconc_core::units::Rational;

fn rational(value: Rational, unit: &str) -> Json {
    crate::quality::rational(value.into(), unit)
}

/// One declared quantile, including its explicit scoring weight.
#[derive(Clone, Copy, Debug)]
pub struct QuantilePoint {
    /// Quantile probability in (0, 1).
    pub level: Rational,
    /// Prediction in the declared target unit.
    pub value: Rational,
    /// Nonnegative pinball-loss weight; weights are not normalized.
    pub weight: Rational,
}

/// A central interval and its explicit miscoverage probability.
#[derive(Clone, Copy, Debug)]
pub struct Interval {
    /// Miscoverage probability in (0, 1).
    pub alpha: Rational,
    /// Lower prediction in the declared target unit.
    pub lower: Rational,
    /// Upper prediction in the declared target unit.
    pub upper: Rational,
}

impl Interval {
    fn to_json(self, unit: &str) -> Json {
        Json::obj(vec![
            ("alpha", rational(self.alpha, "ratio")),
            ("lower", rational(self.lower, unit)),
            ("upper", rational(self.upper, unit)),
        ])
    }
}

/// The complete hypothetical forecast and outcome, after canonical scorer validation.
/// This wire record carries no registration, witness or authority identity.
#[derive(Clone, Debug)]
pub enum Forecast {
    /// A finite set of quantiles, scored as a weighted sum of pinball losses.
    Quantile {
        /// Ordered declared quantiles and weights.
        points: Vec<QuantilePoint>,
        /// Hypothetical observed value.
        outcome: Rational,
        /// Common declared target unit; no unit conversion is performed.
        unit: String,
    },
    /// One central interval with an explicit alpha, scored by the Winkler rule.
    Winkler {
        /// The complete interval specification.
        interval: Interval,
        /// Hypothetical observed value.
        outcome: Rational,
        /// Common declared target unit.
        unit: String,
    },
    /// A median and nested central intervals, scored by the weighted interval rule.
    Wis {
        /// Median forecast.
        median: Rational,
        /// Central intervals in increasing-alpha order.
        intervals: Vec<Interval>,
        /// Hypothetical observed value.
        outcome: Rational,
        /// Common declared target unit.
        unit: String,
    },
    /// A binary probability scored by squared error.
    Binary {
        /// Probability of the true outcome.
        probability: Rational,
        /// Hypothetical binary outcome.
        outcome: bool,
    },
    /// A categorical distribution scored by summed squared error across all classes.
    Categorical {
        /// Probabilities in explicit class-index order.
        probabilities: Vec<Rational>,
        /// Zero-based index of the hypothetical observed class.
        outcome: usize,
    },
}

/// Validated forecast metadata and the exact result produced by the canonical ledger scorer.
#[derive(Clone, Debug)]
pub struct ScoreOutput {
    /// Full forecast and outcome used in the calculation.
    pub forecast: Forecast,
    /// Exact, unrounded proper score; lower is better.
    pub score: Rational,
}

impl ScoreOutput {
    /// Encode every forecast operand and the score without converting exact values through floating point.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let (rule, unit, forecast, outcome, normalization) = match &self.forecast {
            Forecast::Quantile { points, outcome, unit } => (
                "QuantileScore",
                unit.as_str(),
                Json::obj(vec![(
                    "quantiles",
                    Json::Arr(
                        points
                            .iter()
                            .map(|point| {
                                Json::obj(vec![
                                    ("level", rational(point.level, "ratio")),
                                    ("value", rational(point.value, unit)),
                                    ("weight", rational(point.weight, "ratio")),
                                ])
                            })
                            .collect(),
                    ),
                )]),
                rational(*outcome, unit),
                "WeightedSum; weights are not normalized; this finite grid is not CRPS",
            ),
            Forecast::Winkler { interval, outcome, unit } => (
                "Winkler",
                unit.as_str(),
                interval.to_json(unit),
                rational(*outcome, unit),
                "Interval width plus 2/alpha times the distance outside the interval",
            ),
            Forecast::Wis { median, intervals, outcome, unit } => (
                "WIS",
                unit.as_str(),
                Json::obj(vec![
                    ("median", rational(*median, unit)),
                    ("intervals", Json::Arr(intervals.iter().map(|interval| interval.to_json(unit)).collect())),
                ]),
                rational(*outcome, unit),
                "(0.5*absolute_error + sum(alpha/2*Winkler))/(K+0.5); K is the interval count",
            ),
            Forecast::Binary { probability, outcome } => (
                "BinaryBrier",
                "ratio",
                Json::obj(vec![("probability", rational(*probability, "ratio"))]),
                Json::Bool(*outcome),
                "Squared binary error (p-y)^2, with y equal to 0 or 1",
            ),
            Forecast::Categorical { probabilities, outcome } => (
                "CategoricalBrier",
                "ratio",
                Json::obj(vec![(
                    "probabilities",
                    Json::Arr(probabilities.iter().map(|probability| rational(*probability, "ratio")).collect()),
                )]),
                Json::Str(outcome.to_string()),
                "Sum of squared errors across all classes, not their mean",
            ),
        };
        Json::obj(vec![
            ("scope", Json::str("SimToy")),
            ("maturity", Json::str("ToyFixture")),
            ("source", Json::str("plan §10.3 ADR-FCST-03; exact proper-score arithmetic")),
            ("rule", Json::str(rule)),
            ("target_unit", Json::str(unit)),
            ("forecast", forecast),
            ("outcome", outcome),
            ("score", rational(self.score, unit)),
            ("normalization", Json::str(normalization)),
            ("direction", Json::str("LowerIsBetter")),
            (
                "limitation",
                Json::str(
                    "Hypothetical inputs and declared units only; no forecast registration, witness, observed resolution, calibration or skill claim.",
                ),
            ),
        ])
    }
}
