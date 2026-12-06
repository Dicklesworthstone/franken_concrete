//! Piecewise-linear inverse scale calibration on the supported load and time ranges (§19.8).
use super::{Audit, Bounds, Load, Stock, Support, WeighedCement, reconcile};
use crate::refusal::RefusalCode;
use crate::units::{Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

fn invalid(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::BatchToleranceExceeded, detail)
}

/// One checkweight or documented substitution step, in increasing applied-load order.
pub struct CheckPoint {
    /// Independently applied reference mass, lb.
    pub applied_lb: Rational,
    /// Indicated hopper mass at this step, lb.
    pub indicated_lb: Rational,
    /// Referenced substitution/strain evidence if additional reference load was built up.
    pub substitution_ref: Option<String>,
}

/// A calibration issued for one scale with an explicit time-valid error envelope.
pub struct ScaleCurve {
    /// Distinct calibration record.
    pub id: String,
    /// Plant identity.
    pub plant: String,
    /// Instrument under test.
    pub scale: String,
    /// Time the checkweights were observed (UTC µs).
    pub checked_us: i64,
    /// Time this curve became effective. Revisions supersede prior curves prospectively.
    pub valid_from_us: i64,
    /// Exclusive end of validity.
    pub valid_until_us: i64,
    /// Rated scale capacity in pounds.
    pub capacity_lb: Rational,
    /// Total certified reference weights available during the test, lb.
    pub test_weights_lb: Rational,
    /// Absolute error bound in pounds at check time throughout the indicated range.
    pub error_lb: Rational,
    /// Upper bound on growth of absolute error, lb per 86,400-second day.
    pub drift_lb_per_day: Rational,
    /// Ordered indicated/applied reference pairs.
    pub points: Vec<CheckPoint>,
}

impl ScaleCurve {
    fn validate(&self, plant: &str, scale: &str) -> Result<()> {
        if self.id.trim().is_empty()
            || self.plant != plant
            || self.scale != scale
            || self.checked_us > self.valid_from_us
            || self.valid_from_us >= self.valid_until_us
            || self.capacity_lb <= Rational::ZERO
            || self.test_weights_lb > self.capacity_lb
            || self.test_weights_lb < self.capacity_lb.checked_div(Rational::integer(10))?
            || self.error_lb < Rational::ZERO
            || self.drift_lb_per_day < Rational::ZERO
            || self.points.len() < 2
        {
            return Err(invalid(
                "require a scope-matched scale curve, valid times, at least two points, nonnegative error and test weights of at least 10% of capacity",
            ));
        }
        for p in &self.points {
            if p.applied_lb < Rational::ZERO
                || p.applied_lb > self.capacity_lb
                || p.indicated_lb < Rational::ZERO
                || p.substitution_ref.as_ref().is_some_and(|s| s.trim().is_empty())
                || (p.applied_lb > self.test_weights_lb && p.substitution_ref.is_none())
            {
                return Err(invalid("invalid checkweight point or missing evidence for a substitution step"));
            }
        }
        if self.points.windows(2).any(|p| p[0].applied_lb >= p[1].applied_lb || p[0].indicated_lb >= p[1].indicated_lb)
        {
            return Err(invalid("applied and indicated checkweight masses must both increase strictly"));
        }
        Ok(())
    }

    fn estimate(&self, at: i64, indicated: Rational) -> Result<Estimate> {
        if at >= self.valid_until_us {
            return Ok(Estimate::Unverified("Expired"));
        }
        let k = self.points.partition_point(|p| p.indicated_lb < indicated);
        let Some(hi) = self.points.get(k) else {
            return Ok(Estimate::Unverified("OutsideIndicatedRange"));
        };
        let nominal_lb = if hi.indicated_lb == indicated {
            hi.applied_lb
        } else if k == 0 {
            return Ok(Estimate::Unverified("OutsideIndicatedRange"));
        } else {
            let lo = &self.points[k - 1];
            let fraction =
                indicated.checked_sub(lo.indicated_lb)?.checked_div(hi.indicated_lb.checked_sub(lo.indicated_lb)?)?;
            lo.applied_lb.checked_add(fraction.checked_mul(hi.applied_lb.checked_sub(lo.applied_lb)?)?)?
        };
        let elapsed_days = Rational::new(i128::from(at) - i128::from(self.checked_us), 86_400_000_000)?;
        let error = self.error_lb.checked_add(elapsed_days.checked_mul(self.drift_lb_per_day)?)?;
        Ok(Estimate::Supported {
            nominal_lb,
            net_lb: Bounds {
                low: nominal_lb.checked_sub(error)?.max(Rational::ZERO),
                high: nominal_lb.checked_add(error)?,
            },
        })
    }
}

/// Support of one inverse indicated-to-applied-mass lookup.
pub enum Estimate {
    /// Interpolated central mass and declared absolute uncertainty, lb.
    Supported {
        /// Interpolated reference mass before uncertainty.
        nominal_lb: Rational,
        /// Supported cement mass.
        net_lb: Bounds,
    },
    /// Reason the batch has no supported estimate (110).
    Unverified(&'static str),
}

/// Which curve governed this batch, retaining the observed identity and result.
pub struct CalibratedLoad {
    /// Audited load.
    pub load: String,
    /// Effective curve, absent when no curve had taken effect.
    pub curve: Option<String>,
    /// Inferred mass or coverage gap.
    pub estimate: Estimate,
}

/// Conservative period-wide comparisons from supported calibration readings.
pub struct CalibratedPeriod {
    /// Summed mass bounds, allowing common instrument error throughout the period.
    pub cement_lb: Bounds,
    /// Indicated minus inferred cement mass, lb.
    pub indicated_minus_calibrated_lb: Bounds,
    /// Inferred mass less design, lb.
    pub calibrated_minus_design_lb: Bounds,
    /// Silo-accounted use less inferred mass, lb.
    pub stock_minus_calibrated_lb: Bounds,
    /// Independent weighing minus inferred mass if the separate evidence exists.
    pub weighed_minus_calibrated_lb: Option<Bounds>,
}

/// Model result for the additional calibration evidence supplied with an audit.
pub struct CalibrationAudit {
    /// Per-load curve admission.
    pub loads: Vec<CalibratedLoad>,
    /// Period totals require coverage of every load.
    pub period: Option<CalibratedPeriod>,
}

/// Run the ordinary audit and add scope- and time-checked scale inferences without changing any raw evidence.
pub fn reconcile_with_curves(
    support: &Support,
    batch_scale: &str,
    loads: &[Load],
    stock: &Stock,
    weighed: Option<&WeighedCement>,
    curves: &[ScaleCurve],
) -> Result<(Audit, CalibrationAudit)> {
    let audit = reconcile(support, batch_scale, loads, stock, weighed)?;
    let mut starts = BTreeMap::new();
    let mut ids = BTreeSet::new();
    for curve in curves {
        curve.validate(&support.plant, batch_scale)?;
        if starts.insert(curve.valid_from_us, curve).is_some() || !ids.insert(&curve.id) {
            return Err(invalid("calibration identity and effective start must each be unique for the scale"));
        }
    }
    let mut calibrated = Vec::with_capacity(loads.len());
    let mut total = Some(Bounds::point(Rational::ZERO));
    for load in loads {
        // A replacement remains governing after it expires. Never fall back to the superseded curve.
        let curve = starts.range(..=load.batched_us).next_back().map(|(_, &curve)| curve);
        let estimate = match curve {
            Some(c) => c.estimate(load.batched_us, load.components_lb["cement"])?,
            None => Estimate::Unverified("NoEffectiveCurve"),
        };
        total = match (total, &estimate) {
            (Some(sum), Estimate::Supported { net_lb, .. }) => {
                Some(Bounds { low: sum.low.checked_add(net_lb.low)?, high: sum.high.checked_add(net_lb.high)? })
            }
            _ => None,
        };
        calibrated.push(CalibratedLoad { load: load.id.clone(), curve: curve.map(|c| c.id.clone()), estimate });
    }
    let period = if let Some(cement_lb) = total {
        Some(CalibratedPeriod {
            cement_lb,
            indicated_minus_calibrated_lb: Bounds::point(audit.indicated_cement_lb).difference(cement_lb)?,
            calibrated_minus_design_lb: cement_lb.difference(Bounds::point(audit.design_cement_lb))?,
            stock_minus_calibrated_lb: audit.stock_use_lb.difference(cement_lb)?,
            weighed_minus_calibrated_lb: weighed.map(|w| w.net_lb.difference(cement_lb)).transpose()?,
        })
    } else {
        None
    };
    Ok((audit, CalibrationAudit { loads: calibrated, period }))
}
