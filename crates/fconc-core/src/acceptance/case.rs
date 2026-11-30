//! A complete, bounded Sim investigation for an individual deficient strength test (plan §20.9).
//!
//! The toy graph records outside findings; it never makes an engineering determination. Its path is validity,
//! structural calculation, conditional cores, any explicitly required additional testing/remediation, then
//! closure. Comparative NDT is optional and cannot replace a mandatory branch. Every transition is atomic and
//! scoped to the protocol version, graph, deficient test and element. Production source/authority admission,
//! economic exposures, other trigger families and an arbitrary graph-edition interpreter remain later work.

use super::{
    AcceptanceError, AcceptanceProtocol, Applicability, Branch, CalculationMode, ObligationState, Psi, StrengthTest,
    evaluate_criterion,
};
use crate::ids::{ClaimId, ElementId, ExternalDeterminationId, GraphEditionId, ProtocolId, SpecimenId, TestId};
use crate::refusal::RefusalCode;
use crate::units::exact::Rational;
use std::cmp::Ordering;

/// Full scope of one toy investigation. A protocol alone cannot identify a particular case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvestigationScope {
    /// Pinned protocol identity.
    pub protocol: ProtocolId,
    /// Pinned protocol version.
    pub protocol_version: u16,
    /// Pinned investigation graph identity, recorded but not independently admitted here.
    pub graph: GraphEditionId,
    /// Individual deficient test that opened this investigation.
    pub test: TestId,
    /// Investigated element; never inferred from the specimen alone.
    pub element: ElementId,
}

/// An outside determination recorded for this toy. Construction validates completeness, not authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedDetermination {
    record: ExternalDeterminationId,
    scope: InvestigationScope,
    branch: Branch,
    evidence: Vec<ClaimId>,
    rationale: String,
}

impl ScopedDetermination {
    /// Retains an explicit nonempty rationale and evidence references. Issuer, signatures, validity and
    /// revocation require the later authority layer; this token cannot authorize a real decision.
    pub fn record(
        record: ExternalDeterminationId,
        scope: InvestigationScope,
        branch: Branch,
        evidence: Vec<ClaimId>,
        rationale: String,
    ) -> Result<Self, AcceptanceError> {
        if evidence.is_empty() || rationale.trim().is_empty() {
            return Err(AcceptanceError::new(
                RefusalCode::BranchWithoutDetermination,
                "a recorded determination needs evidence and a nonempty rationale",
            ));
        }
        for (index, claim) in evidence.iter().enumerate() {
            if evidence[..index].contains(claim) {
                return Err(scope_error("a determination repeats an evidence reference"));
            }
        }
        Ok(Self { record, scope, branch, evidence, rationale })
    }

    /// Outside record identity.
    #[must_use]
    pub const fn id(&self) -> ExternalDeterminationId {
        self.record
    }
    /// Complete subject scope.
    #[must_use]
    pub const fn scope(&self) -> InvestigationScope {
        self.scope
    }
    /// Branch for which the determination was issued.
    #[must_use]
    pub const fn branch(&self) -> Branch {
        self.branch
    }
    /// Retained supporting references, not independently verified here.
    #[must_use]
    pub fn evidence(&self) -> &[ClaimId] {
        &self.evidence
    }
    /// The outside author's rationale, preserved verbatim.
    #[must_use]
    pub fn rationale(&self) -> &str {
        &self.rationale
    }
}

/// An explicitly element-scoped calculation or follow-up evidence reference. This is a separate input from
/// acceptance-specimen observations; its source and claimed measurand still require external verification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElementEvidence {
    /// Subject of the calculation or follow-up.
    pub element: ElementId,
    /// Supporting claim, also required in the branch determination's evidence list.
    pub claim: ClaimId,
}

/// A distinct in-place core observation, never an acceptance cylinder or a `StrengthTest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoreObservation {
    /// Physical core identity.
    pub specimen: SpecimenId,
    /// Exact measured strength.
    pub strength: Psi,
    /// Report supporting this observation.
    pub evidence: ClaimId,
}

/// Immutable exact arithmetic for one three-core set. Boolean inequalities do not decide structural adequacy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreAssessment {
    scope: InvestigationScope,
    specified: Psi,
    cores: [CoreObservation; 3],
    mean: Psi,
    minimum: Psi,
    mean_threshold: Psi,
    minimum_threshold: Psi,
    mean_meets_threshold: bool,
    minimum_meets_threshold: bool,
}

impl CoreAssessment {
    /// Applies the plan's 85% mean and 75% individual inequalities to exactly three distinct in-place cores.
    /// Additional cores require a separately recorded follow-up; they cannot silently replace this set.
    pub fn evaluate(
        scope: InvestigationScope,
        specified: Psi,
        cores: [CoreObservation; 3],
        mode: CalculationMode,
    ) -> Result<Self, AcceptanceError> {
        mode.require_sim()?;
        if specified.value().numerator() == 0 {
            return Err(AcceptanceError::new(RefusalCode::TestAssemblyInvalid, "specified strength must be positive"));
        }
        for (index, core) in cores.iter().enumerate() {
            if cores[..index].iter().any(|previous| previous.specimen == core.specimen) {
                return Err(AcceptanceError::new(
                    RefusalCode::TestAssemblyInvalid,
                    "three distinct physical cores are required; a core cannot be counted twice",
                ));
            }
        }
        let strengths = cores.map(|core| core.strength);
        let mean = Psi::mean(&strengths)?;
        let mut minimum = strengths[0];
        for strength in &strengths[1..] {
            if strength.value().checked_cmp(minimum.value())? == Ordering::Less {
                minimum = *strength;
            }
        }
        let mean_threshold = Psi::new(specified.value().checked_mul(Rational::new(17, 20)?)?)?;
        let minimum_threshold = Psi::new(specified.value().checked_mul(Rational::new(3, 4)?)?)?;
        let mean_meets_threshold = mean.value().checked_cmp(mean_threshold.value())? != Ordering::Less;
        let minimum_meets_threshold = minimum.value().checked_cmp(minimum_threshold.value())? != Ordering::Less;
        Ok(Self {
            scope,
            specified,
            cores,
            mean,
            minimum,
            mean_threshold,
            minimum_threshold,
            mean_meets_threshold,
            minimum_meets_threshold,
        })
    }

    /// Protocol, graph, test and element to which this calculation belongs.
    #[must_use]
    pub const fn scope(&self) -> InvestigationScope {
        self.scope
    }
    /// Specified strength used for the arithmetic.
    #[must_use]
    pub const fn specified_strength(&self) -> Psi {
        self.specified
    }
    /// Complete retained set, including every low observation.
    #[must_use]
    pub const fn cores(&self) -> &[CoreObservation; 3] {
        &self.cores
    }
    /// Exact mean.
    #[must_use]
    pub const fn mean(&self) -> Psi {
        self.mean
    }
    /// Lowest observed core strength.
    #[must_use]
    pub const fn minimum(&self) -> Psi {
        self.minimum
    }
    /// Exact 0.85 f′c boundary.
    #[must_use]
    pub const fn mean_threshold(&self) -> Psi {
        self.mean_threshold
    }
    /// Exact 0.75 f′c boundary.
    #[must_use]
    pub const fn minimum_threshold(&self) -> Psi {
        self.minimum_threshold
    }
    /// Inclusive mean inequality only, never an engineering verdict.
    #[must_use]
    pub const fn mean_meets_threshold(&self) -> bool {
        self.mean_meets_threshold
    }
    /// Inclusive minimum inequality only, never an engineering verdict.
    #[must_use]
    pub const fn minimum_meets_threshold(&self) -> bool {
        self.minimum_meets_threshold
    }
}

/// Recorded validity finding. Invalidating the test here does not delete or rewrite its specimens or result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidityFinding {
    /// The outside review confirms the reported low test.
    LowStrengthConfirmed,
    /// An outside determination invalidates the test; the original result stays retained.
    TestInvalidated,
}

/// An outside calculation finding, never inferred by this module from a cylinder or core strength.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructuralFinding {
    /// Calculation-supported no-core route (FX-QC-BRANCH-03).
    AdequacyNotSignificantlyReduced,
    /// The toy graph now requires the conditional cores branch.
    SignificantlyReduced,
}

/// Outside disposition after considering the core set. Even passing arithmetic needs a determination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreDisposition {
    /// No further branch is required by the recorded authority finding; explicit closure still follows.
    NoFurtherAction,
    /// Erratic or other results require a separately recorded follow-up.
    AdditionalTestsRequired,
    /// The outside finding establishes a remediation obligation; low arithmetic alone never does so.
    RemediationRequired,
}

/// Recorded disposition of the additional-testing branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FollowUpDisposition {
    /// The outside finding permits proceeding to explicit closure.
    NoFurtherAction,
    /// The outside finding requires remediation before closure.
    RemediationRequired,
}

/// Procedure status only; `Closed` never means accepted, compliant or structurally adequate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvestigationStatus {
    /// At least the closing determination remains outstanding.
    Open,
    /// All mandatory branches and the explicit closing determination were recorded.
    Closed,
}

/// Read-only snapshot of an investigation branch. Callers cannot replace nodes inside the graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvestigationNode {
    branch: Branch,
    applicability: Applicability,
    state: ObligationState,
    determination: Option<ScopedDetermination>,
}

impl InvestigationNode {
    /// Branch name.
    #[must_use]
    pub const fn branch(&self) -> Branch {
        self.branch
    }
    /// Derived applicability, retaining a reason for every inapplicable branch.
    #[must_use]
    pub const fn applicability(&self) -> Applicability {
        self.applicability
    }
    /// Recorded progress.
    #[must_use]
    pub const fn state(&self) -> ObligationState {
        self.state
    }
    /// Scoped outside record for a resolved branch.
    #[must_use]
    pub const fn determination(&self) -> Option<&ScopedDetermination> {
        self.determination.as_ref()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Recorded<T> {
    finding: T,
    determination: ScopedDetermination,
}

/// Bounded Sim-only graph for one individual deficient test and element. No mutable node, outcome or
/// determination is exposed. New information is recorded by a checked method, not by overwriting a finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StrengthInvestigation {
    scope: InvestigationScope,
    specified: Psi,
    original_test: StrengthTest,
    validity: Option<Recorded<ValidityFinding>>,
    structural: Option<Recorded<(StructuralFinding, ElementEvidence)>>,
    ndt: Option<ScopedDetermination>,
    ndt_skipped: bool,
    core: Option<Recorded<(CoreAssessment, CoreDisposition)>>,
    additional: Option<Recorded<(FollowUpDisposition, ElementEvidence)>>,
    remediation: Option<ScopedDetermination>,
    closure: Option<ScopedDetermination>,
}

impl StrengthInvestigation {
    /// Re-evaluates a validated, immutable acceptance test before opening the individual-deficiency graph.
    /// A passing individual test, including a trend-only failure, cannot be relabelled as an investigation.
    pub fn open(
        protocol: &AcceptanceProtocol,
        test: &StrengthTest,
        element: ElementId,
        mode: CalculationMode,
    ) -> Result<Self, AcceptanceError> {
        mode.require_sim()?;
        let result = evaluate_criterion(protocol, std::slice::from_ref(test))?;
        if result[0].single_ok {
            return Err(AcceptanceError::new(
                RefusalCode::TestAssemblyInvalid,
                "this graph requires an individual deficient test; a trend alone is process correction",
            ));
        }
        Ok(Self {
            scope: InvestigationScope {
                protocol: protocol.spec().id,
                protocol_version: protocol.spec().version,
                graph: protocol.spec().graph,
                test: test.id(),
                element,
            },
            specified: protocol.spec().series.specified_strength,
            original_test: test.clone(),
            validity: None,
            structural: None,
            ndt: None,
            ndt_skipped: false,
            core: None,
            additional: None,
            remediation: None,
            closure: None,
        })
    }

    /// Complete immutable scope.
    #[must_use]
    pub const fn scope(&self) -> InvestigationScope {
        self.scope
    }
    /// Original observed test, retained even when the validity finding invalidates it.
    #[must_use]
    pub const fn original_test(&self) -> &StrengthTest {
        &self.original_test
    }
    /// Specified strength governing the core arithmetic.
    #[must_use]
    pub const fn specified_strength(&self) -> Psi {
        self.specified
    }
    /// Procedural status, never a structural/acceptance verdict.
    #[must_use]
    pub const fn status(&self) -> InvestigationStatus {
        if self.closure.is_some() { InvestigationStatus::Closed } else { InvestigationStatus::Open }
    }
    /// Recorded validity finding.
    #[must_use]
    pub fn validity_finding(&self) -> Option<ValidityFinding> {
        self.validity.as_ref().map(|record| record.finding)
    }
    /// Recorded structural finding.
    #[must_use]
    pub fn structural_finding(&self) -> Option<StructuralFinding> {
        self.structural.as_ref().map(|record| record.finding.0)
    }
    /// Retained core arithmetic, if this branch has been completed.
    #[must_use]
    pub fn core_assessment(&self) -> Option<&CoreAssessment> {
        self.core.as_ref().map(|record| &record.finding.0)
    }
    /// Recorded core disposition; never deduced from arithmetic alone.
    #[must_use]
    pub fn core_disposition(&self) -> Option<CoreDisposition> {
        self.core.as_ref().map(|record| record.finding.1)
    }
    /// Recorded additional-testing disposition.
    #[must_use]
    pub fn follow_up_disposition(&self) -> Option<FollowUpDisposition> {
        self.additional.as_ref().map(|record| record.finding.0)
    }

    /// Records the mandatory validity review. Repeating the identical finding is idempotent, including after
    /// closure. Replacing a finding requires a separate later investigation record, not mutation here.
    pub fn record_validity(
        &mut self,
        finding: ValidityFinding,
        determination: Option<ScopedDetermination>,
    ) -> Result<(), AcceptanceError> {
        let determination = self.check_determination(Branch::ValidityReview, determination)?;
        let record = Recorded { finding, determination };
        if let Some(existing) = &self.validity {
            return same_record(existing, &record);
        }
        self.require_open()?;
        self.validity = Some(record);
        Ok(())
    }

    /// Records an element-scoped calculation after low strength is confirmed. A no-reduction finding permits
    /// the no-core route. A significant-reduction finding makes cores mandatory in this toy graph.
    pub fn record_structural(
        &mut self,
        finding: StructuralFinding,
        evidence: ElementEvidence,
        determination: Option<ScopedDetermination>,
    ) -> Result<(), AcceptanceError> {
        let determination = self.check_determination(Branch::StructuralCalc, determination)?;
        self.check_element_evidence(evidence, &determination)?;
        let record = Recorded { finding: (finding, evidence), determination };
        if let Some(existing) = &self.structural {
            return same_record(existing, &record);
        }
        self.require_open()?;
        self.require_branch(Branch::StructuralCalc)?;
        self.structural = Some(record);
        Ok(())
    }

    /// Records optional comparative NDT. It cannot satisfy the calculation or cores obligation.
    pub fn record_comparative_ndt(
        &mut self,
        evidence: ElementEvidence,
        determination: Option<ScopedDetermination>,
    ) -> Result<(), AcceptanceError> {
        let determination = self.check_determination(Branch::ComparativeNdt, determination)?;
        self.check_element_evidence(evidence, &determination)?;
        if let Some(existing) = &self.ndt {
            return same_record(existing, &determination);
        }
        self.require_open()?;
        self.require_branch(Branch::ComparativeNdt)?;
        if self.ndt_skipped {
            return Err(scope_error("an explicitly skipped NDT branch cannot be rewritten"));
        }
        self.ndt = Some(determination);
        Ok(())
    }

    /// Retains the entire core set and the outside disposition. It refuses a changed scope, changed f′c,
    /// acceptance-specimen reuse or a determination that does not cite every core's report.
    pub fn record_cores(
        &mut self,
        assessment: CoreAssessment,
        disposition: CoreDisposition,
        determination: Option<ScopedDetermination>,
    ) -> Result<(), AcceptanceError> {
        let determination = self.check_determination(Branch::Cores, determination)?;
        if assessment.scope != self.scope || assessment.specified != self.specified {
            return Err(scope_error("core set belongs to another case or specified-strength basis"));
        }
        for core in &assessment.cores {
            if self.original_test.plan().spec().assignments.iter().any(|assigned| assigned.specimen == core.specimen) {
                return Err(AcceptanceError::new(
                    RefusalCode::MeasurandMismatch,
                    "an assigned acceptance specimen cannot be reused as an in-place core",
                ));
            }
            if !determination.evidence.contains(&core.evidence) {
                return Err(scope_error("core determination omits a retained core report"));
            }
        }
        let record = Recorded { finding: (assessment, disposition), determination };
        if let Some(existing) = &self.core {
            return same_record(existing, &record);
        }
        self.require_open()?;
        self.require_branch(Branch::Cores)?;
        self.core = Some(record);
        Ok(())
    }

    /// Completes the explicitly required additional-testing branch using a retained element finding. This
    /// never discards or replaces the first core set, including its low or erratic results.
    pub fn record_additional_tests(
        &mut self,
        disposition: FollowUpDisposition,
        evidence: ElementEvidence,
        determination: Option<ScopedDetermination>,
    ) -> Result<(), AcceptanceError> {
        let determination = self.check_determination(Branch::AdditionalTests, determination)?;
        self.check_element_evidence(evidence, &determination)?;
        let record = Recorded { finding: (disposition, evidence), determination };
        if let Some(existing) = &self.additional {
            return same_record(existing, &record);
        }
        self.require_open()?;
        self.require_branch(Branch::AdditionalTests)?;
        self.additional = Some(record);
        Ok(())
    }

    /// Records completion of a remediation obligation established by an outside disposition. A low core
    /// arithmetic result by itself never creates or resolves this branch.
    pub fn record_remediation(
        &mut self,
        evidence: ElementEvidence,
        determination: Option<ScopedDetermination>,
    ) -> Result<(), AcceptanceError> {
        let determination = self.check_determination(Branch::Remediation, determination)?;
        self.check_element_evidence(evidence, &determination)?;
        if let Some(existing) = &self.remediation {
            return same_record(existing, &determination);
        }
        self.require_open()?;
        self.require_branch(Branch::Remediation)?;
        self.remediation = Some(determination);
        Ok(())
    }

    /// Explicitly omits the optional comparative-NDT branch. Mandatory branches refuse 116. Inapplicable
    /// branches already carry their reason and cannot be pre-skipped to evade a later obligation.
    pub fn skip(&mut self, branch: Branch) -> Result<(), AcceptanceError> {
        let node = self.node(branch)?;
        if node.applicability == Applicability::Mandatory || node.state == ObligationState::Resolved {
            return Err(AcceptanceError::new(
                RefusalCode::ApplicableObligationSkipped,
                "a mandatory or completed investigation branch cannot be skipped",
            ));
        }
        if node.applicability != Applicability::Optional || branch != Branch::ComparativeNdt {
            return Err(scope_error("inapplicability is recorded by the graph, not a permanent permission to skip"));
        }
        if self.ndt_skipped {
            return Ok(());
        }
        self.require_open()?;
        self.ndt_skipped = true;
        Ok(())
    }

    /// Closes only after every other applicable mandatory node resolves and an explicit closing determination
    /// is recorded. This is completion of the Sim procedure, never acceptance or structural certification.
    pub fn close(&mut self, determination: Option<ScopedDetermination>) -> Result<(), AcceptanceError> {
        let determination = self.check_determination(Branch::Closure, determination)?;
        if let Some(existing) = &self.closure {
            return same_record(existing, &determination);
        }
        if self.nodes().iter().any(|node| {
            node.branch != Branch::Closure
                && node.applicability == Applicability::Mandatory
                && node.state != ObligationState::Resolved
        }) {
            return Err(AcceptanceError::new(
                RefusalCode::ApplicableObligationSkipped,
                "closure would skip an outstanding mandatory investigation branch",
            ));
        }
        self.closure = Some(determination);
        Ok(())
    }

    /// Canonical branch order and current applicability. Callers receive snapshots, not mutable graph nodes.
    #[must_use]
    pub fn nodes(&self) -> Vec<InvestigationNode> {
        let confirmed = self.validity_finding() == Some(ValidityFinding::LowStrengthConfirmed);
        let cores_required = self.structural_finding() == Some(StructuralFinding::SignificantlyReduced);
        let additional_required = self.core_disposition() == Some(CoreDisposition::AdditionalTestsRequired);
        let remediation_required = self.core_disposition() == Some(CoreDisposition::RemediationRequired)
            || self.follow_up_disposition() == Some(FollowUpDisposition::RemediationRequired);
        let absent = |reason| Applicability::Inapplicable { reason };
        let node = |branch, applicability, determination: Option<&ScopedDetermination>, skipped| InvestigationNode {
            branch,
            applicability,
            state: if determination.is_some() {
                ObligationState::Resolved
            } else if skipped {
                ObligationState::Skipped
            } else {
                ObligationState::Pending
            },
            determination: determination.cloned(),
        };
        vec![
            node(
                Branch::ValidityReview,
                Applicability::Mandatory,
                self.validity.as_ref().map(|record| &record.determination),
                false,
            ),
            node(
                Branch::StructuralCalc,
                if confirmed { Applicability::Mandatory } else { absent("valid low strength has not been confirmed") },
                self.structural.as_ref().map(|record| &record.determination),
                false,
            ),
            node(
                Branch::ComparativeNdt,
                if confirmed { Applicability::Optional } else { absent("valid low strength has not been confirmed") },
                self.ndt.as_ref(),
                self.ndt_skipped,
            ),
            node(
                Branch::Cores,
                if cores_required {
                    Applicability::Mandatory
                } else {
                    absent("confirmed low strength and significantly reduced structural adequacy not both established")
                },
                self.core.as_ref().map(|record| &record.determination),
                false,
            ),
            node(
                Branch::AdditionalTests,
                if additional_required {
                    Applicability::Mandatory
                } else {
                    absent("no recorded disposition requires additional testing")
                },
                self.additional.as_ref().map(|record| &record.determination),
                false,
            ),
            node(
                Branch::Remediation,
                if remediation_required {
                    Applicability::Mandatory
                } else {
                    absent("no recorded disposition requires remediation")
                },
                self.remediation.as_ref(),
                false,
            ),
            node(Branch::Closure, Applicability::Mandatory, self.closure.as_ref(), false),
        ]
    }

    fn node(&self, branch: Branch) -> Result<InvestigationNode, AcceptanceError> {
        self.nodes().into_iter().find(|node| node.branch == branch).ok_or(scope_error("branch is not in this graph"))
    }

    fn require_open(&self) -> Result<(), AcceptanceError> {
        if self.closure.is_some() {
            Err(scope_error("a closed investigation is immutable; use a later separately recorded case"))
        } else {
            Ok(())
        }
    }

    fn require_branch(&self, branch: Branch) -> Result<(), AcceptanceError> {
        if matches!(self.node(branch)?.applicability, Applicability::Inapplicable { .. }) {
            Err(scope_error("the branch is not applicable under the recorded findings"))
        } else {
            Ok(())
        }
    }

    fn check_element_evidence(
        &self,
        evidence: ElementEvidence,
        determination: &ScopedDetermination,
    ) -> Result<(), AcceptanceError> {
        if evidence.element != self.scope.element || !determination.evidence.contains(&evidence.claim) {
            Err(scope_error("element evidence is outside the case or absent from the determination"))
        } else {
            Ok(())
        }
    }

    fn check_determination(
        &self,
        branch: Branch,
        determination: Option<ScopedDetermination>,
    ) -> Result<ScopedDetermination, AcceptanceError> {
        let determination = determination.ok_or(AcceptanceError::new(
            RefusalCode::BranchWithoutDetermination,
            "a resolved investigation branch needs an outside determination",
        ))?;
        if determination.scope != self.scope || determination.branch != branch {
            return Err(scope_error(
                "determination belongs to another protocol, version, graph, test, element or branch",
            ));
        }
        if self
            .nodes()
            .iter()
            .filter_map(|node| node.determination.as_ref())
            .any(|existing| existing.record == determination.record && existing != &determination)
        {
            return Err(scope_error("an outside determination identity cannot be rebound to another record"));
        }
        Ok(determination)
    }
}

fn scope_error(detail: &'static str) -> AcceptanceError {
    AcceptanceError::new(RefusalCode::DeterminationOutOfScope, detail)
}

fn same_record<T: PartialEq>(existing: &T, proposed: &T) -> Result<(), AcceptanceError> {
    if existing == proposed {
        Ok(())
    } else {
        Err(scope_error("a recorded finding is immutable; a conflicting replacement needs a separate later record"))
    }
}
