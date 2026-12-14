use super::{AcceptanceError, CalculationMode, ObligationNode, Psi, initial_obligations};
use crate::ids::{
    ClaimId, ExternalDeterminationId, GraphEditionId, LabId, MixId, ProjectId, ProtocolId, RuleEditionId, SampleId,
    SpecimenId, TestId,
};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime, Span};
use crate::units::exact::Rational;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

const DAY_MICROS: i64 = 86_400_000_000;

/// Cylinder geometry is part of the test measurand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecimenSize {
    /// Six-inch diameter by twelve-inch cylinder; at least two valid specimens form a test.
    Cyl6x12,
    /// Four-inch diameter by eight-inch cylinder; at least three valid specimens form a test.
    Cyl4x8,
}

impl SpecimenSize {
    fn minimum(self) -> usize {
        match self {
            Self::Cyl6x12 => 2,
            Self::Cyl4x8 => 3,
        }
    }
}

/// Curing regime is part of the measurand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cure {
    /// Standard-cured acceptance specimens.
    StandardCured,
    /// Field-cured companions, requiring a separate field-cure rule.
    FieldCured,
}

/// Specimen population and laboratory method pinned before observations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecimenPopulation {
    /// Cylinder size.
    pub size: SpecimenSize,
    /// Curing regime.
    pub cure: Cure,
    /// Assigned laboratory.
    pub lab: LabId,
    /// Laboratory procedure edition.
    pub method: RuleEditionId,
}

/// Series identity; changing a mix version or name does not restart the series.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeriesKey {
    /// Project.
    pub project: ProjectId,
    /// Continuing mix family.
    pub family: MixId,
    /// Specified strength class in psi.
    pub specified_strength: Psi,
}

/// Grounds under which a specimen may be invalidated in this toy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvalidationReason {
    /// Specimen damaged before the intended test.
    DamagedSpecimen,
    /// Documented geometry or preparation defect.
    MalformedSpecimen,
    /// Documented sampling, curing or testing procedure deviation.
    ProcedureDeviation,
}

/// Complete immutable toy-protocol inputs. Evidence/authority references are recorded, not verified here;
/// production admission requires the later claim and authority layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolSpec {
    /// Protocol identity.
    pub id: ProtocolId,
    /// Explicit nonzero version.
    pub version: u16,
    /// ACI 318-19 §26.12.3.1 edition identity for this toy evaluator.
    pub criterion: RuleEditionId,
    /// Investigation graph edition.
    pub graph: GraphEditionId,
    /// Externally recorded approval, never issued by this module.
    pub approval: ExternalDeterminationId,
    /// Continuing test series.
    pub series: SeriesKey,
    /// Nominal age: 7, 28, 56 or 90 elapsed days in M0 fixtures.
    pub test_age: Span,
    /// Explicit allowed deviation from the nominal break age.
    pub age_tolerance: Span,
    /// Toy bound on reporting delay after the latest allowed break.
    pub reporting_lag: Span,
    /// Pinned geometry, cure, lab and method.
    pub population: SpecimenPopulation,
    /// Invalidation reasons registered before results.
    pub invalidation_reasons: Vec<InvalidationReason>,
    /// Pin time.
    pub pinned_at: ConcreteTime,
}

/// An immutable validated protocol; a new version cannot reinterpret existing tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptanceProtocol {
    spec: ProtocolSpec,
}

impl AcceptanceProtocol {
    /// Validates a complete toy protocol. Chronology is checked again at assembly; a protocol pinned at or
    /// after the first break refuses 860.
    pub fn pin(spec: ProtocolSpec, mode: CalculationMode) -> Result<Self, AcceptanceError> {
        mode.require_sim()?;
        if spec.version == 0 || spec.series.specified_strength.value().numerator() <= 0 {
            return Err(AcceptanceError::new(
                RefusalCode::AcceptanceProtocolRetroactive,
                "a protocol needs a nonzero version and positive specified strength",
            ));
        }
        if ![7, 28, 56, 90].iter().any(|days| spec.test_age.micros() == days * DAY_MICROS)
            || spec.age_tolerance.micros() < 0
            || spec.age_tolerance.micros() >= spec.test_age.micros()
            || spec.reporting_lag.micros() < 0
        {
            return Err(AcceptanceError::new(
                RefusalCode::AgeNotProtocolAge,
                "toy protocol needs a registered age, nonnegative tolerance below that age, and nonnegative lag",
            ));
        }
        for (index, reason) in spec.invalidation_reasons.iter().enumerate() {
            if spec.invalidation_reasons[..index].contains(reason) {
                return Err(AcceptanceError::new(
                    RefusalCode::TestPlanUnregistered,
                    "an invalidation reason is registered more than once",
                ));
            }
        }
        Ok(Self { spec })
    }

    /// Immutable protocol inputs and provenance references.
    #[must_use]
    pub const fn spec(&self) -> &ProtocolSpec {
        &self.spec
    }

    /// Latest test-report horizon, never truncated at season end. Later cash settlement and investigation
    /// obligations require their own continuation; this function claims only the test/report clock.
    pub fn report_horizon(
        &self,
        last_contact: ConcreteTime,
        season_end: ConcreteTime,
    ) -> Result<ConcreteTime, AcceptanceError> {
        let horizon = last_contact
            .checked_add(self.spec.test_age)
            .and_then(|time| time.checked_add(self.spec.age_tolerance))
            .and_then(|time| time.checked_add(self.spec.reporting_lag))
            .map_err(|_| AcceptanceError::new(RefusalCode::TimeOverflow, "test-report horizon overflows"))?;
        Ok(horizon.max(season_end))
    }
}

/// Role assigned before results; reserves and companions never enter a mean post hoc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecimenRole {
    /// Every valid assigned result contributes.
    Acceptance,
    /// Reserve, outside this test's mean.
    Reserve,
    /// Registered contingency, outside this test's mean.
    Contingency,
    /// Companion, outside this test's mean.
    Companion,
}

/// One immutable specimen assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecimenAssignment {
    /// Specimen identity.
    pub specimen: SpecimenId,
    /// Assigned age; acceptance roles must use the protocol's age.
    pub age: Span,
    /// Preassigned role.
    pub role: SpecimenRole,
    /// Geometry, cure, lab and method.
    pub population: SpecimenPopulation,
}

/// Full assignment set registered when a sample is cast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestPlanSpec {
    /// Test identity; deterministic tie-break for identical sample timestamps.
    pub test: TestId,
    /// One source sample for all assignments.
    pub sample: SampleId,
    /// First cement-water contact, from which elapsed age is measured.
    pub first_contact_at: ConcreteTime,
    /// Sample/cast time; controls series order, not arrival time.
    pub sampled_at: ConcreteTime,
    /// Assignment time, no later than sampling.
    pub registered_at: ConcreteTime,
    /// Full assignment set including reserves and companions.
    pub assignments: Vec<SpecimenAssignment>,
}

/// Immutable assignment set bound to the complete protocol used at registration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestPlan {
    protocol: AcceptanceProtocol,
    spec: TestPlanSpec,
}

impl TestPlan {
    /// Registers all assignments before results. Assembly later requires every acceptance specimen's result
    /// or documented invalidation; it cannot discard the lowest valid result.
    pub fn register(protocol: &AcceptanceProtocol, spec: TestPlanSpec) -> Result<Self, AcceptanceError> {
        if spec.first_contact_at > spec.sampled_at || spec.registered_at > spec.sampled_at {
            return Err(AcceptanceError::new(
                RefusalCode::SpecimenSelectionPostHoc,
                "first contact cannot follow sampling, and assignments must be registered by sampling",
            ));
        }
        if protocol.spec.pinned_at > spec.registered_at {
            return Err(AcceptanceError::new(
                RefusalCode::AcceptanceProtocolRetroactive,
                "protocol must be pinned before assignments are registered",
            ));
        }
        let mut seen = BTreeSet::new();
        let mut count = 0;
        for assignment in &spec.assignments {
            if !seen.insert(assignment.specimen) {
                return Err(AcceptanceError::new(RefusalCode::SpecimenSelectionPostHoc, "duplicate specimen identity"));
            }
            if assignment.role != SpecimenRole::Acceptance {
                continue;
            }
            count += 1;
            if assignment.age != protocol.spec.test_age {
                return Err(AcceptanceError::new(RefusalCode::AgeNotProtocolAge, "assignment has another test age"));
            }
            if assignment.population.size != protocol.spec.population.size
                || assignment.population.cure != protocol.spec.population.cure
            {
                return Err(AcceptanceError::new(
                    RefusalCode::MeasurandMismatch,
                    "specimen geometry or cure differs from the protocol",
                ));
            }
            if assignment.population.lab != protocol.spec.population.lab
                || assignment.population.method != protocol.spec.population.method
            {
                return Err(AcceptanceError::new(
                    RefusalCode::TestPlanUnregistered,
                    "laboratory or method is outside the pinned protocol",
                ));
            }
        }
        if count < protocol.spec.population.size.minimum() {
            return Err(AcceptanceError::new(
                RefusalCode::TestAssemblyInvalid,
                "too few assigned acceptance specimens for this geometry",
            ));
        }
        Ok(Self { protocol: protocol.clone(), spec })
    }

    /// Unchanged full assignment record.
    #[must_use]
    pub const fn spec(&self) -> &TestPlanSpec {
        &self.spec
    }

    /// Computes an exact mean and preserves all supplied observations. Missing acceptance specimens,
    /// replacements, duplicates and off-procedure exclusions refuse 106.
    pub fn assemble(&self, results: Vec<SpecimenResult>) -> Result<StrengthTest, AcceptanceError> {
        let mut by_id = BTreeMap::new();
        for result in &results {
            if by_id.insert(result.specimen, result).is_some()
                || !self.spec.assignments.iter().any(|a| a.specimen == result.specimen)
            {
                return Err(AcceptanceError::new(
                    RefusalCode::SpecimenSelectionPostHoc,
                    "a result is duplicated or its specimen was never assigned",
                ));
            }
            if result.broken_at < self.spec.sampled_at || result.reported_at < result.broken_at {
                return Err(AcceptanceError::new(
                    RefusalCode::TestAssemblyInvalid,
                    "break and report timestamps contradict sample chronology",
                ));
            }
            if self.protocol.spec.pinned_at >= result.broken_at {
                return Err(AcceptanceError::new(
                    RefusalCode::AcceptanceProtocolRetroactive,
                    "the protocol was not pinned before the first result",
                ));
            }
        }
        let mut strengths = Vec::new();
        for assignment in &self.spec.assignments {
            if assignment.role != SpecimenRole::Acceptance {
                continue;
            }
            let result = by_id.get(&assignment.specimen).ok_or(AcceptanceError::new(
                RefusalCode::SpecimenSelectionPostHoc,
                "an assigned acceptance specimen has neither a result nor recorded invalidation",
            ))?;
            match result.disposition {
                SpecimenDisposition::Measured(strength) => {
                    let age = result.broken_at.duration_since(self.spec.first_contact_at).map_err(|_| {
                        AcceptanceError::new(RefusalCode::TimeOverflow, "specimen elapsed age overflows")
                    })?;
                    let difference = i128::from(age.micros()) - i128::from(self.protocol.spec.test_age.micros());
                    if difference.abs() > i128::from(self.protocol.spec.age_tolerance.micros()) {
                        return Err(AcceptanceError::new(
                            RefusalCode::AgeNotProtocolAge,
                            "actual break age is outside the pinned tolerance",
                        ));
                    }
                    strengths.push(strength);
                }
                SpecimenDisposition::Invalidated(record) => {
                    if record.specimen != assignment.specimen
                        || record.protocol != self.protocol.spec.id
                        || !self.protocol.spec.invalidation_reasons.contains(&record.reason)
                    {
                        return Err(AcceptanceError::new(
                            RefusalCode::SpecimenSelectionPostHoc,
                            "invalidation is outside the registered reason, specimen or protocol",
                        ));
                    }
                }
            }
        }
        if strengths.len() < self.protocol.spec.population.size.minimum() {
            return Err(AcceptanceError::new(
                RefusalCode::TestAssemblyInvalid,
                "too few valid specimens remain after documented invalidation",
            ));
        }
        let mean = Psi::mean(&strengths)?;
        Ok(StrengthTest { plan: self.clone(), results, mean })
    }
}

/// A retained exclusion record rather than erasure of a specimen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidationRecord {
    /// Scoped specimen.
    pub specimen: SpecimenId,
    /// Scoped protocol.
    pub protocol: ProtocolId,
    /// Pre-registered reason.
    pub reason: InvalidationReason,
    /// Evidence of damage or procedural defect.
    pub evidence: ClaimId,
    /// External authority record, not issued or verified by this toy library.
    pub determination: ExternalDeterminationId,
}

/// Either a measured result or a retained invalidation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecimenDisposition {
    /// Valid result, always included for an acceptance role.
    Measured(Psi),
    /// Documented invalidation under the pinned procedure.
    Invalidated(InvalidationRecord),
}

/// One specimen observation, with separate break and report times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecimenResult {
    /// Assigned specimen identity.
    pub specimen: SpecimenId,
    /// Break or invalidation event time.
    pub broken_at: ConcreteTime,
    /// Report arrival; never used to order the series.
    pub reported_at: ConcreteTime,
    /// Observation or exclusion record.
    pub disposition: SpecimenDisposition,
}

/// A validated test. Only the assignment-aware assembler constructs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StrengthTest {
    plan: TestPlan,
    results: Vec<SpecimenResult>,
    mean: Psi,
}

impl StrengthTest {
    /// Test identity.
    #[must_use]
    pub const fn id(&self) -> TestId {
        self.plan.spec.test
    }
    /// Immutable assignment and protocol record.
    #[must_use]
    pub const fn plan(&self) -> &TestPlan {
        &self.plan
    }
    /// All supplied observations, including invalidated and non-acceptance specimens.
    #[must_use]
    pub fn specimen_results(&self) -> &[SpecimenResult] {
        &self.results
    }
    /// Exact mean of all valid preassigned acceptance results.
    #[must_use]
    pub const fn mean(&self) -> Psi {
        self.mean
    }
}

/// Distinct quality outcomes; no trigger automatically implies coring or rejection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QualityTrigger {
    /// Three-test average below f′c: process correction only.
    StrengthTrendNonconformance {
        /// Consecutive tests in sample-time order.
        window: [TestId; 3],
    },
    /// Single test below its criterion: validity review and investigation.
    IndividualTestDeficiency {
        /// Deficient test.
        test: TestId,
    },
    /// A separate companion rule's result, not generated by the standard-cured evaluator.
    FieldCureDeficiency {
        /// Field-cured test.
        field: TestId,
        /// Standard-cured companion.
        standard: TestId,
    },
    /// Sampling, curing or laboratory validity concern.
    TestValidityConcern {
        /// Test requiring review.
        test: TestId,
        /// Kind of concern.
        reason: InvalidationReason,
    },
    /// Separately registered contract condition.
    ContractSpecificTrigger {
        /// Contract clause claim.
        clause: ClaimId,
    },
}

/// Mathematical criterion results with protocol identity and specific follow-up obligations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CriterionResult {
    /// Test identity.
    pub test: TestId,
    /// Protocol identity.
    pub protocol: ProtocolId,
    /// Exact mean.
    pub mean: Psi,
    /// Mean of this and two preceding tests; absent before three tests.
    pub running_avg3: Option<Psi>,
    /// Whether the individual inequality holds, not a structural/compliance verdict.
    pub single_ok: bool,
    /// Whether the rolling inequality holds, absent before three tests.
    pub avg_ok: Option<bool>,
    /// Every fired trigger, keeping trend and individual deficiencies distinct.
    pub triggers: Vec<QualityTrigger>,
    /// Initial obligations; no automatic cores or financial consequences.
    pub obligations: Vec<ObligationNode>,
}

/// Recomputes a current series by sample time, with preassigned test-ID tie-breaks. Late reports enter their
/// original place. Different protocols, duplicate tests/samples/specimens and changed protocols refuse.
/// Completeness against an append-only history belongs to the ledger; this pure function checks its inputs.
pub fn evaluate_criterion(
    protocol: &AcceptanceProtocol,
    tests: &[StrengthTest],
) -> Result<Vec<CriterionResult>, AcceptanceError> {
    if protocol.spec.population.cure != Cure::StandardCured {
        return Err(AcceptanceError::new(
            RefusalCode::MeasurandMismatch,
            "field-cured results need a separate companion rule, not the standard-cured criterion",
        ));
    }
    let mut seen_tests = BTreeSet::new();
    let mut seen_samples = BTreeSet::new();
    let mut seen_specimens = BTreeSet::new();
    for test in tests {
        if test.plan.protocol.spec.series != protocol.spec.series
            || !seen_tests.insert(test.id())
            || !seen_samples.insert(test.plan.spec.sample)
        {
            return Err(AcceptanceError::new(
                RefusalCode::AcceptanceSeriesBroken,
                "series identity differs, or a test/sample would be counted twice",
            ));
        }
        if test.plan.protocol != *protocol {
            return Err(AcceptanceError::new(
                RefusalCode::AcceptanceProtocolRetroactive,
                "an assembled test cannot be reinterpreted under a changed protocol",
            ));
        }
        for assignment in &test.plan.spec.assignments {
            if !seen_specimens.insert(assignment.specimen) {
                return Err(AcceptanceError::new(
                    RefusalCode::SpecimenSelectionPostHoc,
                    "one specimen cannot be assigned to multiple tests, samples or roles",
                ));
            }
        }
    }
    let mut ordered: Vec<&StrengthTest> = tests.iter().collect();
    ordered.sort_by_key(|test| (test.plan.spec.sampled_at, test.id()));
    let specified = protocol.spec.series.specified_strength.value();
    let threshold = individual_test_threshold(protocol.spec.series.specified_strength)?;
    let mut output = Vec::with_capacity(ordered.len());
    for (index, test) in ordered.iter().enumerate() {
        let single_ok = test.mean.value().checked_cmp(threshold)? != Ordering::Less;
        let mut triggers = Vec::new();
        if !single_ok {
            triggers.push(QualityTrigger::IndividualTestDeficiency { test: test.id() });
        }
        let (running_avg3, avg_ok) = if index >= 2 {
            let window = &ordered[index - 2..=index];
            let average = Psi::mean(&[window[0].mean, window[1].mean, window[2].mean])?;
            let ok = average.value().checked_cmp(specified)? != Ordering::Less;
            if !ok {
                triggers.push(QualityTrigger::StrengthTrendNonconformance {
                    window: [window[0].id(), window[1].id(), window[2].id()],
                });
            }
            (Some(average), Some(ok))
        } else {
            (None, None)
        };
        let obligations = triggers.iter().flat_map(|trigger| initial_obligations(protocol.spec.id, trigger)).collect();
        output.push(CriterionResult {
            test: test.id(),
            protocol: protocol.spec.id,
            mean: test.mean,
            running_avg3,
            single_ok,
            avg_ok,
            triggers,
            obligations,
        });
    }
    Ok(output)
}

// The finite-law calculator uses the same individual criterion as specimen-based evaluation. This remains
// a mathematical threshold, including for artificial low specified strengths, never an acceptance verdict.
pub(super) fn individual_test_threshold(specified: Psi) -> Result<Rational, AcceptanceError> {
    let specified = specified.value();
    Ok(if specified.checked_cmp(Rational::from_integer(5_000))? != Ordering::Greater {
        specified.checked_sub(Rational::from_integer(500))?
    } else {
        specified.checked_mul(Rational::new(9, 10)?)?
    })
}
