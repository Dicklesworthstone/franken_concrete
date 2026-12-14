//! Exact acceptance arithmetic for the M0 toy fixtures (plan §20.3, §20.7 and §20.9).
//!
//! This module computes mathematical criteria. It never issues a building acceptance, structural adequacy or
//! compliance verdict. Protocols and calculations are limited to CalculationMode::Sim: source tables,
//! tolerances and investigation rules have not been admitted for real decisions.
//!
//! It includes the f′cr floor, immutable specimen assignments, exact test means, sample-ordered criteria,
//! overlapping trend episodes, initial obligations and a bounded individual-test investigation graph with
//! distinct in-place core arithmetic. [`stats`] holds the `f64` kernels behind the explanatory
//! standard-deviation intervals (FX-QC-SDINT-01). Sealed consequence draws, cash exposures and
//! source/authority verification are later work.

mod case;
mod fcr;
mod matched;
mod obligation;
mod probability;
mod protocol;
pub mod season;
pub mod stats;

pub use case::{
    CoreAssessment, CoreDisposition, CoreObservation, ElementEvidence, FollowUpDisposition, InvestigationNode,
    InvestigationScope, InvestigationStatus, ScopedDetermination, StrengthInvestigation, StructuralFinding,
    ValidityFinding,
};
pub use fcr::{FcrBasis, FcrBranch, FcrRecord, FcrResult, Psi, required_average_strength};
pub use matched::{
    AcceptanceComparisonScope, AcceptanceMix, CementEquivalent, CementResponseAssumption, ComparisonAt,
    ComparisonSupport, MatchedAcceptanceComparison, NominalCementPrice, compare_at_acceptance,
};
pub use obligation::{
    Applicability, Branch, ObligationNode, ObligationState, RecordedDeterminationRef, TrendEpisode,
    initial_obligations, trend_episodes,
};
pub use probability::{
    FiniteJointLaw, FiniteRiskTarget, JointDependence, JointPathThreshold, JointTestPath, MAX_JOINT_PATHS,
    MAX_PATH_TEST_VALUES, MAX_SERIES_TESTS, MatchedRiskComparison, RiskBinding, RiskMatchRequest, RiskMix,
    SeriesProbabilities, match_acceptance_risk,
};
pub use protocol::{
    AcceptanceProtocol, CriterionResult, Cure, InvalidationReason, InvalidationRecord, ProtocolSpec, QualityTrigger,
    SeriesKey, SpecimenAssignment, SpecimenDisposition, SpecimenPopulation, SpecimenResult, SpecimenRole, SpecimenSize,
    StrengthTest, TestPlan, TestPlanSpec, evaluate_criterion,
};

use crate::refusal::RefusalCode;
use crate::units::exact::ExactError;
use std::fmt;

/// Requested mode. M0 acceptance fixtures are admitted only in Sim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalculationMode {
    /// Synthetic toy calculations.
    Sim,
    /// Replaying observations; not admitted by this implementation.
    Replay,
    /// Observational shadow use; not admitted by this implementation.
    Shadow,
    /// A real decision; not admitted by this implementation.
    Real,
}

impl CalculationMode {
    fn require_sim(self) -> Result<(), AcceptanceError> {
        if self == Self::Sim {
            Ok(())
        } else {
            Err(AcceptanceError::new(
                RefusalCode::TypedVerdictForbidden,
                "M0 acceptance arithmetic is a ToyFixture admitted only in Sim",
            ))
        }
    }
}

/// A failed input or protocol operation carrying the registry's refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcceptanceError {
    code: RefusalCode,
    detail: &'static str,
}

impl AcceptanceError {
    const fn new(code: RefusalCode, detail: &'static str) -> Self {
        Self { code, detail }
    }

    /// Registered refusal, including exit class and remedy.
    #[must_use]
    pub const fn refusal_code(self) -> RefusalCode {
        self.code
    }

    /// Concrete failed precondition.
    #[must_use]
    pub const fn detail(self) -> &'static str {
        self.detail
    }
}

impl fmt::Display for AcceptanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for AcceptanceError {}

impl From<ExactError> for AcceptanceError {
    fn from(error: ExactError) -> Self {
        Self::new(error.refusal_code(), "exact acceptance arithmetic failed")
    }
}
