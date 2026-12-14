//! Exact comparison of documented required-average floors on a common supplied acceptance scope.
//!
//! This is a Sim calculation, not a probability model, an admitted protocol or a mix qualification.

use super::{
    AcceptanceError, CalculationMode, Cure, FcrBasis, FcrRecord, FcrResult, Psi, SpecimenPopulation,
    required_average_strength,
};
use crate::ids::{ClaimId, MixId, MixVersionId, ProjectId, ProtocolId, RuleEditionId};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime, Span};
use crate::units::exact::Rational;

/// Common population and half-open observation period to which both supplied records apply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonSupport {
    /// Supplied population label; it is not independently verified evidence.
    pub population: String,
    /// Inclusive start of the common support.
    pub start: ConcreteTime,
    /// Exclusive end of the common support.
    pub end: ConcreteTime,
}

/// The complete scope that must match before comparing documented f′cr floors.
/// These supplied identities describe a comparison; they do not pin or admit an acceptance protocol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptanceComparisonScope {
    /// Project identity.
    pub project: ProjectId,
    /// Continuing mix family.
    pub family: MixId,
    /// Supplied protocol identity.
    pub protocol: ProtocolId,
    /// Supplied nonzero protocol version.
    pub protocol_version: u16,
    /// Acceptance criterion edition, kept distinct from the f′cr rule edition.
    pub criterion: RuleEditionId,
    /// Common documented f′cr rule edition.
    pub fcr_rule: RuleEditionId,
    /// Common specified strength.
    pub specified_strength: Psi,
    /// Common nominal break age; the existing toy supports 7, 28, 56 or 90 days.
    pub test_age: Span,
    /// Common age tolerance, below the nominal age.
    pub age_tolerance: Span,
    /// Common specimen geometry, curing regime, laboratory and method.
    pub population: SpecimenPopulation,
    /// Common sampling point, retained explicitly rather than inferred from a laboratory.
    pub sampling_point: String,
    /// Common population and observation period.
    pub support: ComparisonSupport,
}

/// One supplied mix version and its documented dispersion basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptanceMix {
    /// Mix identity; comparison does not alter it or the continuing family.
    pub mix: MixId,
    /// Supplied content identity; the comparison does not authenticate the underlying design body.
    pub version: MixVersionId,
    /// Explicit scope of the supplied record and intended comparison.
    pub scope: AcceptanceComparisonScope,
    /// A documented standard deviation and count are required; no-record routes refuse 111 here.
    pub dispersion: FcrBasis,
}

/// Requested basis for a mix comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparisonAt {
    /// Compare the canonical required-average floors on an identical supplied scope.
    Acceptance,
    /// Mean-only comparisons cannot establish matched acceptance and refuse 111.
    MeanStrength,
}

/// Optional supplied nominal USD price for the same cement mass used by the response assumption.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NominalCementPrice {
    /// Nonnegative nominal USD per pound of cement; no currency or mass conversion is inferred.
    pub usd_per_lb: Rational,
    /// Explicit nominal price year, from 1 through 9999.
    pub year: u16,
    /// Supplied assumption record, not verified market evidence.
    pub evidence: ClaimId,
}

/// A common, explicitly supplied linear response for this comparison's scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CementResponseAssumption {
    /// Positive psi per (pound of cement per yielded cubic yard of concrete).
    pub psi_per_lb_per_yd3: Rational,
    /// Supplied assumption record; response validity is not established by this calculation.
    pub evidence: ClaimId,
    /// Optional price of that same cement, on an explicit nominal USD basis.
    pub price: Option<NominalCementPrice>,
}

impl CementResponseAssumption {
    /// Converts a signed reference-minus-candidate strength reduction using only these supplied assumptions.
    /// The caller must establish a common scope; the result does not establish an actual recipe or savings.
    pub fn equivalent(self, reduction_psi: Rational) -> Result<CementEquivalent, AcceptanceError> {
        if self.psi_per_lb_per_yd3.numerator() <= 0 {
            return Err(unmatched("supplied cement response must be positive on the same psi and lb/yd3 basis"));
        }
        let intensity = reduction_psi.checked_div(self.psi_per_lb_per_yd3)?;
        let cost = if let Some(price) = self.price {
            if price.usd_per_lb.numerator() < 0 || !(1..=9999).contains(&price.year) {
                return Err(unmatched("cement price requires nonnegative nominal USD/lb and an explicit price year"));
            }
            Some(intensity.checked_mul(price.usd_per_lb)?)
        } else {
            None
        };
        Ok(CementEquivalent { assumption: self, reduction_lb_per_yd3: intensity, reduction_usd_per_yd3: cost })
    }
}

/// Equivalent signed intensity and price reductions under an explicit supplied linear response.
/// These are not proposed mix recipes, actual savings, or material-performance predictions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CementEquivalent {
    assumption: CementResponseAssumption,
    reduction_lb_per_yd3: Rational,
    reduction_usd_per_yd3: Option<Rational>,
}

impl CementEquivalent {
    /// Original response and optional nominal price assumptions.
    #[must_use]
    pub const fn assumption(self) -> CementResponseAssumption {
        self.assumption
    }

    /// Reference minus candidate equivalent cement intensity, without rounding or clipping.
    #[must_use]
    pub const fn reduction_lb_per_yd3(self) -> Rational {
        self.reduction_lb_per_yd3
    }

    /// Reference minus candidate equivalent cost under the common price, or absent if no price was supplied.
    #[must_use]
    pub const fn reduction_usd_per_yd3(self) -> Option<Rational> {
        self.reduction_usd_per_yd3
    }
}

/// Exact documented-floor comparison. No acceptance probability is estimated or guaranteed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchedAcceptanceComparison {
    scope: AcceptanceComparisonScope,
    reference: FcrResult,
    candidate: FcrResult,
    required_average_reduction_psi: Rational,
    cement: Option<CementEquivalent>,
}

impl MatchedAcceptanceComparison {
    /// Common supplied scope, after exact equality and validity checks.
    #[must_use]
    pub const fn scope(&self) -> &AcceptanceComparisonScope {
        &self.scope
    }

    /// Complete reference calculation, including both branches, record, sample factor and exact target.
    #[must_use]
    pub const fn reference(&self) -> FcrResult {
        self.reference
    }

    /// Complete candidate calculation; its governing branch may differ from the reference's.
    #[must_use]
    pub const fn candidate(&self) -> FcrResult {
        self.candidate
    }

    /// Reference floor minus candidate floor; negative means the candidate requires a higher target.
    #[must_use]
    pub const fn required_average_reduction_psi(&self) -> Rational {
        self.required_average_reduction_psi
    }

    /// Equivalent quantities under supplied response/price assumptions, never inferred implicitly.
    #[must_use]
    pub const fn cement(&self) -> Option<CementEquivalent> {
        self.cement
    }
}

fn unmatched(detail: &'static str) -> AcceptanceError {
    AcceptanceError::new(RefusalCode::MixChangeUnmatched, detail)
}

fn validate(mix: &AcceptanceMix) -> Result<(), AcceptanceError> {
    let scope = &mix.scope;
    let day = 86_400_000_000_i64;
    if scope.protocol_version == 0 || scope.specified_strength.value().numerator() <= 0 {
        return Err(unmatched(
            "matched comparison requires a nonzero protocol version and positive specified strength",
        ));
    }
    if ![7, 28, 56, 90].iter().any(|days| scope.test_age.micros() == days * day)
        || scope.age_tolerance.micros() < 0
        || scope.age_tolerance.micros() >= scope.test_age.micros()
        || scope.population.cure != Cure::StandardCured
    {
        return Err(unmatched("comparison needs a supported common age/tolerance and standard-cured specimens"));
    }
    if scope.sampling_point.trim().is_empty()
        || scope.sampling_point.len() > 128
        || scope.support.population.trim().is_empty()
        || scope.support.population.len() > 256
        || scope.support.start >= scope.support.end
    {
        return Err(unmatched("comparison needs a sampling point and nonempty common population/time support"));
    }
    if mix.dispersion.rule() != scope.fcr_rule || !matches!(mix.dispersion.record(), FcrRecord::Documented { .. }) {
        return Err(unmatched("each side needs a documented dispersion record under the scope's fcr rule"));
    }
    Ok(())
}

/// Compares canonical f′cr floors with exact arithmetic on identical supplied acceptance scopes.
///
/// Scope mismatch, mean-only requests, no-record routes and contradictory reuse of a dispersion claim
/// refuse 111. Existing sample-count limits, source maturity and formula branches remain those of
/// [`required_average_strength`]. Common scope is necessary for comparison but does not prove equivalent
/// stochastic acceptance probabilities, record admissibility, mix qualification or actual material savings.
pub fn compare_at_acceptance(
    reference: &AcceptanceMix,
    candidate: &AcceptanceMix,
    at: ComparisonAt,
    cement_response: Option<CementResponseAssumption>,
    mode: CalculationMode,
) -> Result<MatchedAcceptanceComparison, AcceptanceError> {
    mode.require_sim()?;
    if at != ComparisonAt::Acceptance {
        return Err(unmatched("mean strength alone cannot establish a matched acceptance comparison"));
    }
    validate(reference)?;
    validate(candidate)?;
    if reference.scope != candidate.scope {
        return Err(unmatched(
            "project, family, protocol, criteria, age, specimens, sampling point and support must match",
        ));
    }
    if let (
        FcrRecord::Documented { record: reference_record, .. },
        FcrRecord::Documented { record: candidate_record, .. },
    ) = (reference.dispersion.record(), candidate.dispersion.record())
        && reference_record == candidate_record
        && reference.dispersion != candidate.dispersion
    {
        return Err(unmatched("one dispersion record identity cannot carry conflicting standard deviations or counts"));
    }
    let reference_result = required_average_strength(reference.scope.specified_strength, reference.dispersion, mode)?;
    let candidate_result = required_average_strength(candidate.scope.specified_strength, candidate.dispersion, mode)?;
    let reduction =
        reference_result.required_average().value().checked_sub(candidate_result.required_average().value())?;
    let cement = cement_response.map(|assumption| assumption.equivalent(reduction)).transpose()?;
    Ok(MatchedAcceptanceComparison {
        scope: reference.scope.clone(),
        reference: reference_result,
        candidate: candidate_result,
        required_average_reduction_psi: reduction,
        cement,
    })
}
