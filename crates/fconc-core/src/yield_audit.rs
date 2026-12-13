//! Exact read-only batch yield and period cement reconciliation (§§12.2–12.5, 18.6).
pub mod calibration;

use crate::refusal::RefusalCode;
use crate::units::{Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

fn invalid(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::OutsideValidityBox, detail)
}

/// Closed measurement support in pounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// Inclusive lower endpoint.
    pub low: Rational,
    /// Inclusive upper endpoint.
    pub high: Rational,
}

impl Bounds {
    /// An exactly reported amount.
    pub fn point(value: Rational) -> Self {
        Self { low: value, high: value }
    }

    fn validate_mass(self) -> Result<()> {
        if self.low < Rational::ZERO || self.high < self.low {
            return Err(invalid("mass support requires 0 <= low <= high"));
        }
        Ok(())
    }

    fn difference(self, rhs: Self) -> Result<Self> {
        Ok(Self { low: self.low.checked_sub(rhs.high)?, high: self.high.checked_sub(rhs.low)? })
    }

    /// Resolve the direction only when the entire support establishes it.
    pub fn direction(self) -> Direction {
        if self.low > Rational::ZERO {
            Direction::Above
        } else if self.high < Rational::ZERO {
            Direction::Below
        } else if self == Self::point(Rational::ZERO) {
            Direction::Equal
        } else {
            Direction::NonIdentifiable
        }
    }
}

/// Signed comparison against the explicitly named reference.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    /// Every supported difference is positive.
    Above,
    /// Every supported difference is negative.
    Below,
    /// A point measurement exactly matches the reference.
    Equal,
    /// The support permits several outcomes.
    NonIdentifiable,
}

/// One plant, cement silo and half-open observation period, in UTC microseconds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Support {
    /// Plant identity.
    pub plant: String,
    /// Silo supplying the cement component.
    pub silo: String,
    /// Inclusive start.
    pub start_us: i64,
    /// Exclusive end.
    pub end_us: i64,
}

/// Supplied observations for a load at the same batching stage.
pub struct Load {
    /// Unique load identity.
    pub id: String,
    /// Batch timestamp.
    pub batched_us: i64,
    /// Loaded truck weight, lb.
    pub gross_lb: Rational,
    /// Empty truck weight on the same basis, lb.
    pub tare_lb: Rational,
    /// Indicated component masses, including exactly one `cement` supplied by the period silo.
    pub components_lb: BTreeMap<String, Rational>,
    /// Design cement quantity for this complete load, lb.
    pub design_cement_lb: Rational,
    /// Ticketed volume, yd³.
    pub ticketed_yd3: Rational,
    /// Fresh unit weight observed for this load, lb/ft³.
    pub measured_pcf: Rational,
    /// Comparison unit weight, lb/ft³, applied to the same truck net mass.
    pub reference_pcf: Rational,
}

/// Raw period inventory and external flows. Stock surveys can have uncertain mass.
pub struct Stock {
    /// Starting silo mass, lb.
    pub opening_lb: Bounds,
    /// Total weighed deliveries into the silo, lb.
    pub receipts_lb: Rational,
    /// Ending silo mass, lb.
    pub closing_lb: Bounds,
    /// Cement removed for uses outside the named batches, lb.
    pub other_withdrawals_lb: Rational,
}

/// Independent weighing of actual cement entering the named loads.
pub struct WeighedCement {
    /// Evidence reference for the independent measurement.
    pub evidence: String,
    /// Independent instrument identity.
    pub instrument: String,
    /// Measurement support, which must exactly match the audited stock period.
    pub support: Support,
    /// Covered load identifiers. Each audited load must appear exactly once.
    pub load_ids: Vec<String>,
    /// Total cement entering those loads, lb.
    pub net_lb: Bounds,
}

/// Per-load mass, density and ticket comparisons. All results are exact.
pub struct LoadYield {
    /// Loaded truck weight less tare, lb.
    pub batch_lb: Rational,
    /// Sum of all indicated components, lb.
    pub indicated_components_lb: Rational,
    /// Net truck mass less the indicated component sum, lb.
    pub mass_residual_lb: Rational,
    /// Net mass divided by the observed unit weight, yd³.
    pub measured_yd3: Rational,
    /// Same mass divided by the comparison unit weight, yd³.
    pub reference_yd3: Rational,
    /// Reference-density yield less measured yield, yd³.
    pub density_difference_yd3: Rational,
    /// Ticket volume less measured yield, yd³. An overyield is negative.
    pub ticket_shortage_yd3: Rational,
    /// Measured yield divided by ticketed volume.
    pub relative_yield: Rational,
}

impl Load {
    /// Derive both yields without equating a volumetric shortage to a mass loss.
    pub fn yield_comparison(&self) -> Result<LoadYield> {
        if self.id.trim().is_empty()
            || self.tare_lb < Rational::ZERO
            || self.gross_lb <= self.tare_lb
            || self.ticketed_yd3 <= Rational::ZERO
            || self.measured_pcf <= Rational::ZERO
            || self.reference_pcf <= Rational::ZERO
            || self.design_cement_lb < Rational::ZERO
        {
            return Err(invalid(
                "load requires an id, positive net mass, ticket volume and densities, and nonnegative tare and design cement",
            ));
        }
        if !self.components_lb.contains_key("cement")
            || self.components_lb.iter().any(|(id, lbs)| id.trim().is_empty() || *lbs < Rational::ZERO)
        {
            return Err(invalid("named nonnegative component masses including cement are required"));
        }
        let indicated_components_lb = self.components_lb.values().try_fold(Rational::ZERO, |a, &b| a.checked_add(b))?;
        let batch_lb = self.gross_lb.checked_sub(self.tare_lb)?;
        let yd3 = |pcf| batch_lb.checked_div(pcf)?.checked_div(Rational::integer(27));
        let measured_yd3 = yd3(self.measured_pcf)?;
        let reference_yd3 = yd3(self.reference_pcf)?;
        Ok(LoadYield {
            batch_lb,
            indicated_components_lb,
            mass_residual_lb: batch_lb.checked_sub(indicated_components_lb)?,
            measured_yd3,
            reference_yd3,
            density_difference_yd3: reference_yd3.checked_sub(measured_yd3)?,
            ticket_shortage_yd3: self.ticketed_yd3.checked_sub(measured_yd3)?,
            relative_yield: measured_yd3.checked_div(self.ticketed_yd3)?,
        })
    }
}

/// Comparisons available only with independent, scope-matched weighed cement.
pub struct Separated {
    /// Batch scale indication less independent cement mass, lb.
    pub indication_minus_weighed_lb: Bounds,
    /// Independent cement mass less design quantity, lb.
    pub weighed_minus_design_lb: Bounds,
    /// Stock-accounted cement use less independently weighed cement, lb.
    pub stock_minus_weighed_lb: Bounds,
}

/// Plant-period audit. No observation is rewritten to eliminate a residual.
pub struct Audit {
    /// Per-load comparisons in input order.
    pub yields: Vec<LoadYield>,
    /// Sum of per-load indicated cement, lb.
    pub indicated_cement_lb: Rational,
    /// Sum of per-load design cement, lb.
    pub design_cement_lb: Rational,
    /// Indicated cement less design cement, lb.
    pub indicated_minus_design_lb: Rational,
    /// Opening + receipts − closing − other withdrawals, lb.
    pub stock_use_lb: Bounds,
    /// Stock-accounted use less indicated cement, lb.
    pub stock_minus_indicated_lb: Bounds,
    /// Independently supported comparisons, if evidence was supplied.
    pub separated: Option<Separated>,
}

/// Reconcile one plant/silo/scale period on its supplied measurements.
pub fn reconcile(
    support: &Support,
    batch_scale: &str,
    loads: &[Load],
    stock: &Stock,
    weighed: Option<&WeighedCement>,
) -> Result<Audit> {
    if support.plant.trim().is_empty()
        || support.silo.trim().is_empty()
        || support.end_us <= support.start_us
        || batch_scale.trim().is_empty()
        || loads.is_empty()
    {
        return Err(invalid("specify plant, silo, batch scale, a nonempty period and one or more loads"));
    }
    stock.opening_lb.validate_mass()?;
    stock.closing_lb.validate_mass()?;
    if stock.receipts_lb < Rational::ZERO || stock.other_withdrawals_lb < Rational::ZERO {
        return Err(invalid("negative receipts or other withdrawals"));
    }

    let mut ids = BTreeSet::new();
    let mut yields = Vec::with_capacity(loads.len());
    let mut indicated_cement_lb = Rational::ZERO;
    let mut design_cement_lb = Rational::ZERO;
    for load in loads {
        if !ids.insert(load.id.as_str()) || !(support.start_us..support.end_us).contains(&load.batched_us) {
            return Err(invalid("duplicate load or batch time outside the period"));
        }
        yields.push(load.yield_comparison()?);
        indicated_cement_lb = indicated_cement_lb.checked_add(load.components_lb["cement"])?;
        design_cement_lb = design_cement_lb.checked_add(load.design_cement_lb)?;
    }
    let net_in = stock.receipts_lb.checked_sub(stock.other_withdrawals_lb)?;
    let stock_use_lb = Bounds {
        low: stock.opening_lb.low.checked_add(net_in)?.checked_sub(stock.closing_lb.high)?,
        high: stock.opening_lb.high.checked_add(net_in)?.checked_sub(stock.closing_lb.low)?,
    };
    let indicated = Bounds::point(indicated_cement_lb);
    let separated = if let Some(w) = weighed {
        let covered: BTreeSet<_> = w.load_ids.iter().map(String::as_str).collect();
        if w.support != *support
            || w.evidence.trim().is_empty()
            || w.instrument.trim().is_empty()
            || w.instrument.trim() == batch_scale.trim()
            || covered != ids
            || covered.len() != w.load_ids.len()
        {
            return Err(invalid(
                "independent weighing requires a distinct instrument, evidence reference, and the exact period and loads",
            ));
        }
        w.net_lb.validate_mass()?;
        Some(Separated {
            indication_minus_weighed_lb: indicated.difference(w.net_lb)?,
            weighed_minus_design_lb: w.net_lb.difference(Bounds::point(design_cement_lb))?,
            stock_minus_weighed_lb: stock_use_lb.difference(w.net_lb)?,
        })
    } else {
        None
    };
    Ok(Audit {
        yields,
        indicated_cement_lb,
        design_cement_lb,
        indicated_minus_design_lb: indicated_cement_lb.checked_sub(design_cement_lb)?,
        stock_use_lb,
        stock_minus_indicated_lb: stock_use_lb.difference(indicated)?,
        separated,
    })
}
