//! Registered transcendental log-score kernel (`INV-UNIT-2`, plan §10.3, `ADR-FCST-03`, `FX-SCORE-FLOOR-01`).
//!
//! Isolated in its own kernel file registered in `xtask::qty_gate::KERNELS` so `forecast_registry.rs` remains
//! 100% exact rational arithmetic. Never clips or floors probabilities: assigning probability `0` to a realized
//! event yields `+inf`, preserving strict propriety.

use crate::forecast_registry::{BinaryForecast, CategoricalForecast};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::{Rational, Result, UnitError};

fn improper(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::ImproperScore, detail)
}

fn probability(value: Rational) -> Result<()> {
    if value < Rational::ZERO || value > Rational::ONE {
        return Err(improper("probability must lie in [0, 1]"));
    }
    Ok(())
}

fn rational_to_f64(value: Rational) -> f64 {
    (value.num() as f64) / (value.den() as f64)
}

fn neg_ln_prob(p: Rational) -> f64 {
    if p == Rational::ZERO {
        f64::INFINITY
    } else {
        -rational_to_f64(p).ln()
    }
}

fn expected_log_term(truth: Rational, forecast: Rational) -> f64 {
    if truth == Rational::ZERO {
        0.0
    } else if forecast == Rational::ZERO {
        f64::INFINITY
    } else {
        -rational_to_f64(truth) * rational_to_f64(forecast).ln()
    }
}

/// Registration guard for log-score rules (`ADR-FCST-03`, `FX-SCORE-FLOOR-01`).
///
/// Any probability floor or clip destroys strict propriety and refuses code 244 (`ImproperScore`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogScoreRule {
    _private: (),
}

impl LogScoreRule {
    /// Registers the genuine unclipped log-score rule; refuses code 244 if any floor or clip is requested.
    pub fn register(probability_floor: Option<Rational>) -> Result<Self> {
        if let Some(floor) = probability_floor {
            return Err(improper(&format!(
                "log score cannot register probability floor {floor}: clipped/floored log score is improper"
            )));
        }
        Ok(Self { _private: () })
    }
}

impl BinaryForecast {
    /// Genuine unclipped negative log-likelihood `-ln(p_obs)` (plan §10.3, `ADR-FCST-03`, `FX-SCORE-FLOOR-01`).
    ///
    /// Never floors or clips probabilities: assigning probability `0` to the realized outcome scores `+inf`.
    #[must_use]
    pub fn log_score(&self, outcome: bool) -> f64 {
        let p = self.probability();
        let p_obs = if outcome {
            p
        } else {
            Rational::ONE.checked_sub(p).expect("probability in [0, 1]")
        };
        neg_ln_prob(p_obs)
    }

    /// Expected genuine unclipped log score under true event probability `truth`.
    ///
    /// Uses `0 * ln(0) = 0`; any strictly positive truth probability assigned forecast probability `0` yields `+inf`.
    pub fn expected_log_score(&self, truth: Rational) -> Result<f64> {
        probability(truth)?;
        let one_minus_t = Rational::ONE.checked_sub(truth)?;
        let q = self.probability();
        let one_minus_q = Rational::ONE.checked_sub(q)?;
        Ok(expected_log_term(truth, q) + expected_log_term(one_minus_t, one_minus_q))
    }
}

impl CategoricalForecast {
    /// Genuine unclipped categorical log score `-ln(p[outcome])` (`ADR-FCST-03`, `FX-SCORE-PROPER-01`).
    ///
    /// Assigning probability `0` to the realized category scores `+inf` (never clipped).
    pub fn log_score(&self, outcome: usize) -> Result<f64> {
        let Some(&p) = self.probabilities().get(outcome) else {
            return Err(improper("the observed category is outside the declared outcome set"));
        };
        Ok(neg_ln_prob(p))
    }

    /// Expected genuine unclipped log score under categorical `truth`.
    pub fn expected_log_score(&self, truth: &Self) -> Result<f64> {
        if self.probabilities().len() != truth.probabilities().len() {
            return Err(improper("truth and forecast category counts differ"));
        }
        let mut total = 0.0_f64;
        for (&t, &q) in truth.probabilities().iter().zip(self.probabilities().iter()) {
            total += expected_log_term(t, q);
        }
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx_score_floor_01_genuine_log_score_and_floor_refusal() {
        let floor = Rational::new(5, 100).unwrap();
        assert_eq!(LogScoreRule::register(Some(floor)).unwrap_err().code, RefusalCode::ImproperScore);
        assert!(LogScoreRule::register(None).is_ok());

        let truth = Rational::new(99, 100).unwrap();
        let honest = BinaryForecast::new(truth).unwrap();
        let overconf = BinaryForecast::new(Rational::new(999, 1000).unwrap()).unwrap();
        let certain = BinaryForecast::new(Rational::ONE).unwrap();

        let e_honest = honest.expected_log_score(truth).unwrap();
        let e_overconf = overconf.expected_log_score(truth).unwrap();
        let e_certain = certain.expected_log_score(truth).unwrap();
        assert!((e_honest - 0.0560015).abs() < 1e-6, "got {e_honest}");
        assert!((e_overconf - 0.0700680).abs() < 1e-6, "got {e_overconf}");
        assert!(e_honest < e_overconf);
        assert!(e_certain.is_infinite() && e_certain.is_sign_positive());
        assert!(certain.log_score(false).is_infinite());
    }
}
