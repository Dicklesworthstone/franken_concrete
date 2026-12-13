//! Sim-only Nurse–Saul clock and curing applicability of a supplied, mix-specific strength claim (§18.5).
use crate::refusal::RefusalCode;
use crate::units::{Rational, Result, UnitError};

fn invalid(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::OutsideValidityBox, detail)
}

/// Closed validity interval in the units of the named field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    /// Lower inclusive endpoint.
    pub low: Rational,
    /// Upper inclusive endpoint.
    pub high: Rational,
}

impl Range {
    fn valid(self) -> bool {
        self.low <= self.high
    }
    fn contains(self, value: Rational) -> bool {
        self.low <= value && value <= self.high
    }
}

/// Exact normalized Nurse–Saul degree-hour clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    /// Datum temperature in °C.
    pub datum_c: Rational,
    /// Reference curing temperature in °C.
    pub reference_c: Rational,
}

impl Clock {
    fn validate(self) -> Result<()> {
        if self.reference_c <= self.datum_c || self.datum_c <= Rational::new(-27315, 100)? {
            return Err(invalid("clock requires reference above datum and datum above absolute zero"));
        }
        Ok(())
    }
}

/// Supplied evidence of the represented curing conditions for a whole logger interval.
pub struct Curing {
    /// Record reference.
    pub record: String,
    /// Declared curing regime.
    pub regime: String,
    /// Observed internal relative humidity, a fraction.
    pub internal_rh: Rational,
}

/// One piecewise-constant segment since first cement–water contact.
pub struct Exposure {
    /// Inclusive start in UTC microseconds.
    pub start_us: i64,
    /// Exclusive end in UTC microseconds.
    pub end_us: i64,
    /// Logger observation reference.
    pub logger: String,
    /// Represented concrete temperature in °C.
    pub temperature_c: Rational,
    /// Independently supplied curing evidence; a logger alone provides none.
    pub curing: Option<Curing>,
}

/// A supplied fitted hyperbolic strength estimate and its validity box.
pub struct Calibration {
    /// Evidence for this fit and its applicability limits.
    pub evidence: String,
    /// Mix version used in calibration.
    pub mix_version: String,
    /// Clock used to fit the curve.
    pub clock: Clock,
    /// Calibrated dosage water / cementitious mass ratio.
    pub w_cm: Range,
    /// Supported chronological age at evaluation, hours.
    pub age_hours: Range,
    /// Supported equivalent age at evaluation, hours.
    pub equivalent_hours: Range,
    /// Temperature support throughout exposure, °C.
    pub temperature_c: Range,
    /// Sustained curing regime under which the curve was fitted.
    pub regime: String,
    /// Internal RH support throughout exposure.
    pub internal_rh: Range,
    /// Fitted asymptotic strength in psi.
    pub ultimate_psi: Rational,
    /// Fitted positive time constant in equivalent hours.
    pub tau_hours: Rational,
    /// Caller-supplied absolute residual bound in psi across the supported domain.
    pub error_psi: Rational,
}

impl Calibration {
    fn validate(&self) -> Result<()> {
        self.clock.validate()?;
        if self.evidence.trim().is_empty()
            || self.mix_version.trim().is_empty()
            || self.regime.trim().is_empty()
            || !self.w_cm.valid()
            || self.w_cm.low < Rational::ZERO
            || !self.age_hours.valid()
            || self.age_hours.low < Rational::ZERO
            || !self.equivalent_hours.valid()
            || self.equivalent_hours.low < Rational::ZERO
            || !self.temperature_c.valid()
            || self.temperature_c.low < self.clock.datum_c
            || !self.internal_rh.valid()
            || self.internal_rh.low < Rational::ZERO
            || self.internal_rh.high > Rational::ONE
            || self.ultimate_psi <= Rational::ZERO
            || self.tau_hours <= Rational::ZERO
            || self.error_psi < Rational::ZERO
        {
            return Err(invalid("invalid hyperbolic calibration, evidence or validity range"));
        }
        Ok(())
    }
}

/// Thermal accumulation through the end of a represented exposure.
pub struct ClockStep {
    /// Cumulative temperature–datum integral, degree-hours (°C·h).
    pub degree_hours: Rational,
    /// Cumulative equivalent hours at the reference temperature.
    pub equivalent_hours: Rational,
}

/// Whether the supplied observations support the requested simulated strength estimate.
pub enum Applicability {
    /// Central fitted estimate and the supplied residual envelope in psi.
    Supported {
        /// Fitted value.
        psi: Rational,
        /// Fit error envelope restricted to nonnegative strengths.
        bounds_psi: Range,
    },
    /// The clock is retained and the strength estimate is withheld.
    Refused {
        /// Registered reason for withholding the estimate.
        code: RefusalCode,
        /// Specific failed evidence check.
        reason: &'static str,
        /// First offending chronological exposure, when applicable.
        exposure: Option<usize>,
    },
}

/// Audit result for a complete supplied history.
pub struct Audit {
    /// Chronological age in hours.
    pub age_hours: Rational,
    /// Final thermal accumulation.
    pub final_clock: ClockStep,
    /// Prefix accumulations in input order.
    pub trace: Vec<ClockStep>,
    /// Support for the model estimate.
    pub applicability: Applicability,
}

fn refused(code: RefusalCode, reason: &'static str, exposure: Option<usize>) -> Applicability {
    Applicability::Refused { code, reason, exposure }
}

fn evaluate(
    calibration: Option<&Calibration>,
    mix: &str,
    w_cm: Rational,
    clock: Clock,
    age: Rational,
    equivalent: Rational,
    history: &[Exposure],
) -> Result<Applicability> {
    let Some(c) = calibration else {
        return Ok(refused(RefusalCode::MaturityUncalibrated, "MissingCalibration", None));
    };
    c.validate()?;
    if c.mix_version != mix || c.clock != clock || !c.w_cm.contains(w_cm) {
        return Ok(refused(RefusalCode::OutsideValidityBox, "MixClockOrDosageOutsideCalibration", None));
    }
    for (i, e) in history.iter().enumerate() {
        if !c.temperature_c.contains(e.temperature_c) {
            return Ok(refused(RefusalCode::OutsideValidityBox, "TemperatureOutsideCalibration", Some(i)));
        }
        let Some(m) = &e.curing else {
            return Ok(refused(RefusalCode::CuringApplicabilityUnsupported, "MissingCuringEvidence", Some(i)));
        };
        if m.regime != c.regime || !c.internal_rh.contains(m.internal_rh) {
            return Ok(refused(RefusalCode::CuringApplicabilityUnsupported, "CuringOutsideCalibration", Some(i)));
        }
    }
    if !c.age_hours.contains(age) || !c.equivalent_hours.contains(equivalent) {
        return Ok(refused(RefusalCode::OutsideValidityBox, "AgeOutsideCalibration", None));
    }
    let fraction = equivalent.checked_div(c.tau_hours.checked_add(equivalent)?)?;
    let psi = c.ultimate_psi.checked_mul(fraction)?;
    Ok(Applicability::Supported {
        psi,
        bounds_psi: Range {
            low: psi.checked_sub(c.error_psi)?.max(Rational::ZERO),
            high: psi.checked_add(c.error_psi)?,
        },
    })
}

fn hours(start: i64, end: i64) -> Result<Rational> {
    Rational::new(i128::from(end) - i128::from(start), 3_600_000_000)
}

/// Integrate a complete contiguous thermal history, then assess the entire curing history against the fitted claim.
pub fn audit(
    mix: &str,
    w_cm: Rational,
    first_contact_us: i64,
    as_of_us: i64,
    clock: Clock,
    history: &[Exposure],
    calibration: Option<&Calibration>,
) -> Result<Audit> {
    clock.validate()?;
    if mix.trim().is_empty() || w_cm < Rational::ZERO || first_contact_us >= as_of_us {
        return Err(invalid("expected mix identity, nonnegative dosage and positive elapsed time"));
    }
    let divisor = clock.reference_c.checked_sub(clock.datum_c)?;
    let mut cursor = first_contact_us;
    let mut degree_hours = Rational::ZERO;
    let mut trace = Vec::with_capacity(history.len());
    for e in history {
        if e.start_us != cursor
            || e.end_us <= cursor
            || e.end_us > as_of_us
            || e.logger.trim().is_empty()
            || e.temperature_c < clock.datum_c
        {
            return Err(invalid(
                "logger segments must cover the period in order, with identified temperatures at or above the clock datum",
            ));
        }
        if let Some(c) = &e.curing
            && (c.record.trim().is_empty()
                || c.regime.trim().is_empty()
                || !(Rational::ZERO..=Rational::ONE).contains(&c.internal_rh))
        {
            return Err(invalid("invalid curing record, regime or relative humidity"));
        }
        degree_hours = degree_hours
            .checked_add(e.temperature_c.checked_sub(clock.datum_c)?.checked_mul(hours(cursor, e.end_us)?)?)?;
        cursor = e.end_us;
        trace.push(ClockStep { degree_hours, equivalent_hours: degree_hours.checked_div(divisor)? });
    }
    if cursor != as_of_us {
        return Err(invalid("logger history ends before the requested evaluation"));
    }
    let age_hours = hours(first_contact_us, as_of_us)?;
    let final_clock = ClockStep { degree_hours, equivalent_hours: degree_hours.checked_div(divisor)? };
    let applicability = evaluate(calibration, mix, w_cm, clock, age_hours, final_clock.equivalent_hours, history)?;
    Ok(Audit { age_hours, final_clock, trace, applicability })
}
