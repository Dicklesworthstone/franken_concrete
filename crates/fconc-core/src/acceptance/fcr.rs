use super::{AcceptanceError, CalculationMode};
use crate::ids::{ClaimId, RuleEditionId};
use crate::refusal::RefusalCode;
use crate::units::exact::{ExactError, Rational};
use std::cmp::Ordering;
use std::fmt;

/// Nonnegative exact pounds per square inch; rounding is never implicit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Psi(Rational);

impl Psi {
    /// Checks the sign of an exact strength or standard deviation.
    pub fn new(value: Rational) -> Result<Self, AcceptanceError> {
        if value.numerator() < 0 {
            return Err(AcceptanceError::new(
                RefusalCode::TestAssemblyInvalid,
                "strength and standard deviation cannot be negative",
            ));
        }
        Ok(Self(value))
    }

    /// Constructs integer psi without converting through a float.
    pub fn from_integer(value: i128) -> Result<Self, AcceptanceError> {
        Self::new(Rational::from_integer(value))
    }

    /// Exact psi; noninteger results remain rational until explicitly quantized.
    #[must_use]
    pub const fn value(self) -> Rational {
        self.0
    }

    pub(super) fn mean(values: &[Self]) -> Result<Self, AcceptanceError> {
        if values.is_empty() {
            return Err(AcceptanceError::new(RefusalCode::TestAssemblyInvalid, "a mean needs a result"));
        }
        let count = i128::try_from(values.len()).map_err(|_| {
            AcceptanceError::new(RefusalCode::QuantityOverflow, "result count exceeds exact arithmetic")
        })?;
        // Sort a copy so both evaluation paths have the same arithmetic budget behavior for every input
        // permutation. Sum first to preserve cancellations such as [1/q, (q-1)/q, 1] -> 2/3; a centered
        // accumulator would temporarily need 2/3 - 1/q, whose reduced parts may not fit i128.
        let mut ordered: Vec<_> = values.iter().map(|value| value.0).collect();
        ordered.sort_unstable();
        let divisor = Rational::from_integer(count);
        let direct = ordered
            .iter()
            .try_fold(Rational::from_integer(0), |sum, value| sum.checked_add(*value))
            .and_then(|sum| sum.checked_div(divisor));
        match direct {
            Ok(mean) => return Self::new(mean),
            Err(ExactError::Overflow) => {}
            Err(error) => return Err(error.into()),
        }
        // Center only when the direct path exceeds its budget: three MAX observations have mean MAX,
        // although their sum cannot fit i128. Both paths use canonical exact arithmetic with no rounding.
        // This is a bounded evaluator, not a guarantee for every representable final rational: if both
        // evaluation paths exceed their intermediate reduced-component budget, the operation refuses 172.
        let baseline = ordered[0];
        let mut mean = Rational::from_integer(0);
        for value in ordered {
            mean = mean.checked_add(value.checked_sub(baseline)?.checked_div(divisor)?)?;
        }
        Self::new(baseline.checked_add(mean)?)
    }
}

impl fmt::Display for Psi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} psi", self.0)
    }
}

/// Source record of sample dispersion, or an explicit no-record route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FcrRecord {
    /// An immutable documented dispersion record.
    Documented {
        /// Sample standard deviation in psi.
        standard_deviation: Psi,
        /// Number of observations.
        observations: u16,
        /// Claim identity of the supporting record, not independently verified here.
        record: ClaimId,
    },
    /// The plan's FACT[U] no-record table; Sim only.
    NoRecord,
}

/// A pinned f′cr basis. Invalid or unregistered sample counts cannot produce a floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FcrBasis {
    rule: RuleEditionId,
    record: FcrRecord,
}

impl FcrBasis {
    /// Pins the edition and record. The plan registers k(n) at 15, 20, 25 and ≥30 only; this toy does not
    /// invent an interpolation rule for the intermediate counts.
    pub fn documented(
        rule: RuleEditionId,
        standard_deviation: Psi,
        observations: u16,
        record: ClaimId,
    ) -> Result<Self, AcceptanceError> {
        sample_factor(observations)?;
        Ok(Self { rule, record: FcrRecord::Documented { standard_deviation, observations, record } })
    }

    /// Selects the no-record route explicitly, never as an automatic substitute for missing evidence.
    #[must_use]
    pub const fn no_record(rule: RuleEditionId) -> Self {
        Self { rule, record: FcrRecord::NoRecord }
    }

    /// Pinned edition.
    #[must_use]
    pub const fn rule(self) -> RuleEditionId {
        self.rule
    }

    /// Original record identity, dispersion and count.
    #[must_use]
    pub const fn record(self) -> FcrRecord {
        self.record
    }
}

/// Which published expression governs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FcrBranch {
    /// f′c + 1.34ks.
    ThreeTestAverage,
    /// f′c + 2.33ks − 500, or 0.90f′c + 2.33ks above 5,000.
    IndividualTest,
    /// Both expressions tie.
    Both,
    /// Explicit no-record table.
    NoRecord,
}

/// Exact f′cr results with immutable input basis and toy provenance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FcrResult {
    specified: Psi,
    basis: FcrBasis,
    factor: Option<Rational>,
    three_test_average: Option<Rational>,
    individual_test: Option<Rational>,
    required_average: Psi,
    margin: Psi,
    branch: FcrBranch,
}

impl FcrResult {
    /// Specified f′c.
    #[must_use]
    pub const fn specified(self) -> Psi {
        self.specified
    }
    /// Pinned rule and record.
    #[must_use]
    pub const fn basis(self) -> FcrBasis {
        self.basis
    }
    /// Published factor, absent for the no-record table.
    #[must_use]
    pub const fn sample_factor(self) -> Option<Rational> {
        self.factor
    }
    /// Exact 1.34 expression before taking the maximum.
    #[must_use]
    pub const fn three_test_average_branch(self) -> Option<Rational> {
        self.three_test_average
    }
    /// Exact individual-test expression, including a negative mathematical bound for artificial low inputs.
    #[must_use]
    pub const fn individual_test_branch(self) -> Option<Rational> {
        self.individual_test
    }
    /// Required average, without display rounding.
    #[must_use]
    pub const fn required_average(self) -> Psi {
        self.required_average
    }
    /// Required average minus specified strength.
    #[must_use]
    pub const fn margin(self) -> Psi {
        self.margin
    }
    /// Governing expression, preserving exact ties.
    #[must_use]
    pub const fn branch(self) -> FcrBranch {
        self.branch
    }
    /// Maturity, distinct from a production gate pass.
    #[must_use]
    pub const fn maturity(self) -> &'static str {
        "ToyFixture"
    }
    /// The k(n) and no-record source rows remain unverified.
    #[must_use]
    pub const fn source_status(self) -> &'static str {
        "FACT[U]"
    }
    /// Formula and known-answer provenance.
    #[must_use]
    pub const fn source(self) -> &'static str {
        "plan §20.3; E242/E243; OPEN-QUAL-3"
    }

    /// Equality meets the toy conduct floor; even a fractional shortfall refuses 131. This is not an outcome
    /// guarantee, structural judgment or permission for real work.
    pub fn check_target(self, target: Psi) -> Result<(), AcceptanceError> {
        if target.0.checked_cmp(self.required_average.0)? == Ordering::Less {
            Err(AcceptanceError::new(RefusalCode::FcrBelowFloor, "target is below the exact documented f′cr floor"))
        } else {
            Ok(())
        }
    }
}

fn sample_factor(observations: u16) -> Result<Rational, AcceptanceError> {
    let hundredths = match observations {
        15 => 116,
        20 => 108,
        25 => 103,
        30.. => 100,
        _ => {
            return Err(AcceptanceError::new(
                RefusalCode::SpecFieldUnconfirmed,
                "sample count has no registered k(n); use a supported record or select no-record explicitly",
            ));
        }
    };
    Ok(Rational::new(hundredths, 100)?)
}

/// Computes the exact published f′cr expressions, including both branches above 5,000 psi.
/// The explanatory normal quantile never replaces 1.34. Non-Sim use refuses before arithmetic.
pub fn required_average_strength(
    specified: Psi,
    basis: FcrBasis,
    mode: CalculationMode,
) -> Result<FcrResult, AcceptanceError> {
    mode.require_sim()?;
    if specified.0.numerator() == 0 {
        return Err(AcceptanceError::new(RefusalCode::TestAssemblyInvalid, "specified strength must be positive"));
    }
    let low_branch = specified.0.checked_cmp(Rational::from_integer(5_000))? != Ordering::Greater;
    let (factor, average, individual, required, branch) = match basis.record {
        FcrRecord::Documented { standard_deviation, observations, .. } => {
            let factor = sample_factor(observations)?;
            let adjusted_s = standard_deviation.0.checked_mul(factor)?;
            let average = specified.0.checked_add(adjusted_s.checked_mul(Rational::new(134, 100)?)?)?;
            let tail = adjusted_s.checked_mul(Rational::new(233, 100)?)?;
            let individual = if low_branch {
                specified.0.checked_add(tail)?.checked_sub(Rational::from_integer(500))?
            } else {
                specified.0.checked_mul(Rational::new(90, 100)?)?.checked_add(tail)?
            };
            let branch = match average.checked_cmp(individual)? {
                Ordering::Greater => FcrBranch::ThreeTestAverage,
                Ordering::Less => FcrBranch::IndividualTest,
                Ordering::Equal => FcrBranch::Both,
            };
            let required = if branch == FcrBranch::IndividualTest { individual } else { average };
            (Some(factor), Some(average), Some(individual), required, branch)
        }
        FcrRecord::NoRecord => {
            let required = if specified.0.checked_cmp(Rational::from_integer(3_000))? == Ordering::Less {
                specified.0.checked_add(Rational::from_integer(1_000))?
            } else if low_branch {
                specified.0.checked_add(Rational::from_integer(1_200))?
            } else {
                specified.0.checked_mul(Rational::new(110, 100)?)?.checked_add(Rational::from_integer(700))?
            };
            (None, None, None, required, FcrBranch::NoRecord)
        }
    };
    Ok(FcrResult {
        specified,
        basis,
        factor,
        three_test_average: average,
        individual_test: individual,
        required_average: Psi::new(required)?,
        margin: Psi::new(required.checked_sub(specified.0)?)?,
        branch,
    })
}
