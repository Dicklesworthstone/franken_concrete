//! The twin's capacity estimate (plan P5B §34.4, ADR-UNIT-08; GPR A06; IR-20): the M0 toy that GATE-TWIN-CAPM-01
//! checks on the twin's own paths.
//!
//! A [`CapacityEstimate`] is never a bare number. It carries P2 §8.7's one [`CapacityMeasure`] (`units::measure`;
//! P5B's own capacity basis is retired in its favour) and an interval in that measure's units, with:
//! - its [`IntervalSemantics`];
//! - the twin's three fields kept apart: [`DataIdentifiability`], an optional [`PosteriorContraction`] (none for a
//!   disclosed figure or an identified set, which have no prior), and [`EmpiricalCalibration`];
//! - the posterior's provenance, apart from the capacity's definition;
//! - the vintage span.
//!
//! Three twin paths take capacities, and each checks the measure where a figure enters or leaves:
//! - [`ingest`]: a disclosed figure entering a plant's slot must stand where the slot requires
//!   (`Capacity::require`): another product or kind refuses 166, another ton basis 162, and another reference
//!   period, operating calendar or source scope 171.
//! - [`CapacityEstimate::export`]: an estimate leaving for a consumer's measure. A period total becomes an
//!   instantaneous rate only through the source's own stated operating calendar (rate = total ÷ the operating hours
//!   in the period); with `NotStated` it refuses 171. Every other difference goes through `Capacity::require`.
//! - [`identify`]: plant bounds and disclosures entering a [`Problem`]. Each must stand where the slot requires, so a
//!   short-ton figure in a metric slot refuses 162 and is never silently scaled; the identifiability then comes from
//!   the twin.
//!
//! Not built: the EnSRF posterior, sealed worlds, FMT-TWIN-1's exchange format, the rendering guard, and the
//! estimate's `evidence_class`, whose `EvidenceClass` lives in `claim`, which leaves fconc-core at M2. The interval
//! is a pair of exact rationals in the measure's units, not P5B's `IntervalQ<MassRate>`.

use crate::blake3::ContentHash;
use crate::refusal::RefusalCode;
use crate::twin::{DataIdentifiability, Disclosure, PosteriorContraction, Problem, TwinError};
use crate::units::Rational;
use crate::units::measure::{Capacity, CapacityMeasure, OperatingCalendar, PeriodSpec, TimeUnit};

/// What an estimate's interval means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalSemantics {
    /// A posterior credible interval.
    PosteriorCredible,
    /// The exact identified set.
    IdentifiedSet,
    /// A frequentist interval.
    Frequentist,
    /// A disclosed figure, as disclosed.
    Disclosed,
}

/// How the estimate's coverage has been assessed against held-out truth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmpiricalCalibration {
    /// No calibration run yet.
    NotAssessed,
    /// Too few independent units (never `n_eff`).
    InsufficientEvidence {
        /// The calibration report.
        report: ContentHash,
        /// Independent units.
        n_units: u32,
    },
    /// Calibrated.
    Calibrated {
        /// The calibration report.
        report: ContentHash,
    },
    /// Miscalibrated in these strata.
    Miscalibrated {
        /// The calibration report.
        report: ContentHash,
        /// The strata.
        strata: Vec<ContentHash>,
    },
}

/// A capacity estimate: an interval in its measure's units, never a bare number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityEstimate {
    /// P2 §8.7's measure.
    pub measure: CapacityMeasure,
    /// Lower end, in `measure.units`.
    pub lo: Rational,
    /// Upper end, in `measure.units`.
    pub hi: Rational,
    /// What the interval means.
    pub interval_semantics: IntervalSemantics,
    /// Posterior provenance, kept apart from the definition.
    pub posterior_digest: Option<ContentHash>,
    /// What the data alone say.
    pub identifiability: DataIdentifiability,
    /// The prior-relative diagnostic, when there is a prior.
    pub contraction: Option<PosteriorContraction>,
    /// The coverage assessment.
    pub calibration: EmpiricalCalibration,
    /// First and last vintage year of the evidence.
    pub vintage_span: (u16, u16),
}

fn require(value: Rational, measure: &CapacityMeasure, want: &CapacityMeasure) -> Result<(), RefusalCode> {
    Capacity { value, measure: measure.clone() }.require(want).map_err(|e| e.code)
}

/// A disclosed figure entering a plant's slot, as a disclosed point estimate.
///
/// # Errors
/// 166, 162 or 171 when the figure cannot stand where `slot` requires.
pub fn ingest(figure: &Capacity, slot: &CapacityMeasure, vintage: u16) -> Result<CapacityEstimate, RefusalCode> {
    require(figure.value, &figure.measure, slot)?;
    Ok(CapacityEstimate {
        measure: figure.measure.clone(),
        lo: figure.value,
        hi: figure.value,
        interval_semantics: IntervalSemantics::Disclosed,
        posterior_digest: None,
        identifiability: DataIdentifiability::IdentifiedFunctional,
        contraction: None,
        calibration: EmpiricalCalibration::NotAssessed,
        vintage_span: (vintage, vintage),
    })
}

const fn hours(per: TimeUnit) -> i128 {
    match per {
        TimeUnit::Hour => 1,
        TimeUnit::Day => 24,
        TimeUnit::Year => 8_760,
    }
}

impl CapacityEstimate {
    /// The interval in `want`'s units. A period total becomes an instantaneous rate only through the source's stated
    /// operating calendar: rate per hour = total ÷ (hours per year × days ÷ 365), then scaled to `want`'s time unit.
    ///
    /// # Errors
    /// 171 for a period total offered as a rate with no operating calendar; otherwise as `Capacity::require`.
    pub fn export(&self, want: &CapacityMeasure) -> Result<(Rational, Rational), RefusalCode> {
        let m = &self.measure;
        let PeriodSpec::PeriodTotal { days } = m.reference_period else {
            require(self.lo, m, want)?;
            return Ok((self.lo, self.hi));
        };
        if want.reference_period != PeriodSpec::InstantRate {
            require(self.lo, m, want)?;
            return Ok((self.lo, self.hi));
        }
        let OperatingCalendar::HoursPerYear(h) = m.operating_calendar else {
            return Err(RefusalCode::SupportMismatch);
        };
        let mut rate = m.clone();
        rate.reference_period = PeriodSpec::InstantRate;
        rate.units.per = want.units.per;
        require(self.lo, &rate, want)?;
        // Operating hours in the period, then per `want`'s time unit.
        let factor =
            Rational::new(365 * hours(want.units.per), i128::from(h) * i128::from(days)).map_err(|e| e.code)?;
        let lo = self.lo.checked_mul(factor).map_err(|e| e.code)?;
        let hi = self.hi.checked_mul(factor).map_err(|e| e.code)?;
        Ok((lo, hi))
    }
}

/// A disclosure about plant capacities in the slot's measure: `Σ coefficients·x = figure.value`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityDisclosure {
    /// One coefficient per plant.
    pub coefficients: Vec<Rational>,
    /// The disclosed figure, with its measure.
    pub figure: Capacity,
    /// Noise variance in the figure's units squared; 0 for an exact identity.
    pub noise_var: Rational,
    /// The original disclosure's provenance cluster.
    pub cluster: ContentHash,
}

/// Why a capacity could not be identified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentifyError {
    /// A figure cannot stand where the slot requires (166, 162 or 171).
    Measure(RefusalCode),
    /// The twin could not assess the problem.
    Twin(TwinError),
}

/// Plant bounds and disclosures entering the twin, every figure in the slot's measure; then the functional's
/// identifiability from the twin.
///
/// # Errors
/// [`IdentifyError::Measure`] for a figure that cannot stand where `slot` requires, before the twin sees anything;
/// [`IdentifyError::Twin`] from the twin.
pub fn identify(
    plants: &[Capacity],
    disclosures: &[CapacityDisclosure],
    slot: &CapacityMeasure,
    functional: &[Rational],
) -> Result<(Problem, DataIdentifiability), IdentifyError> {
    for p in plants {
        require(p.value, &p.measure, slot).map_err(IdentifyError::Measure)?;
    }
    for d in disclosures {
        require(d.figure.value, &d.figure.measure, slot).map_err(IdentifyError::Measure)?;
    }
    let problem = Problem {
        capacities: plants.iter().map(|p| p.value.into()).collect(),
        disclosures: disclosures
            .iter()
            .map(|d| Disclosure {
                coefficients: d.coefficients.iter().map(|c| (*c).into()).collect(),
                value: d.figure.value.into(),
                noise_var: d.noise_var.into(),
                cluster: d.cluster,
            })
            .collect(),
    };
    let exact: Vec<crate::units::exact::Rational> = functional.iter().map(|c| (*c).into()).collect();
    let status = problem.identifiability(&exact).map_err(IdentifyError::Twin)?;
    Ok((problem, status))
}
