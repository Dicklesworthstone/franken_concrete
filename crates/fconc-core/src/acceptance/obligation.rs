use super::{AcceptanceError, CriterionResult, QualityTrigger};
use crate::ids::{ExternalDeterminationId, ProtocolId, TestId};
use crate::refusal::RefusalCode;

/// Follow-up branch; none asserts building acceptance or structural adequacy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    /// Correct a low trend by raising average strength.
    ProcessCorrection,
    /// Review test validity.
    ValidityReview,
    /// Review structural calculations.
    StructuralCalc,
    /// Comparative nondestructive testing.
    ComparativeNdt,
    /// Cores only after a later graph evaluation establishes applicability.
    Cores,
    /// Additional tests.
    AdditionalTests,
    /// Remediation only after a later applicable determination.
    Remediation,
    /// Record closing determination.
    Closure,
    /// Improve field protection and curing.
    ProtectionAndCuring,
    /// Read the registered contract's branch set.
    ContractReview,
}

/// Applicability is separate from completion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applicability {
    /// Cannot be skipped.
    Mandatory,
    /// May be taken or skipped.
    Optional,
    /// Not a current obligation, with reason retained.
    Inapplicable {
        /// Why the initial graph does not require it.
        reason: &'static str,
    },
}

/// Recorded progress, never an acceptance or compliance verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObligationState {
    /// Neither completion nor omission recorded.
    Pending,
    /// Scoped external determination recorded.
    Resolved,
    /// Optional or inapplicable branch explicitly omitted.
    Skipped,
}

/// A reference to an externally issued determination. This M0 algebra checks protocol/branch scope only.
/// Source, issuer, conditions, subject, validity and revocation verification belong to the claim/authority
/// layer; this reference does not authorize production closure or issue a determination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordedDeterminationRef {
    /// Existing externally issued record.
    pub record: ExternalDeterminationId,
    /// Scoped protocol.
    pub protocol: ProtocolId,
    /// Scoped branch.
    pub branch: Branch,
}

/// Minimal immutable-applicability algebra for the M0 branch fixtures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationNode {
    protocol: ProtocolId,
    branch: Branch,
    applicability: Applicability,
    state: ObligationState,
    determination: Option<RecordedDeterminationRef>,
}

impl ObligationNode {
    fn new(protocol: ProtocolId, branch: Branch, applicability: Applicability) -> Self {
        Self { protocol, branch, applicability, state: ObligationState::Pending, determination: None }
    }

    /// Requested branch.
    #[must_use]
    pub const fn branch(&self) -> Branch {
        self.branch
    }
    /// Current applicability including an inapplicability reason.
    #[must_use]
    pub const fn applicability(&self) -> Applicability {
        self.applicability
    }
    /// Recorded progress.
    #[must_use]
    pub const fn state(&self) -> ObligationState {
        self.state
    }
    /// External record, if resolved.
    #[must_use]
    pub const fn determination(&self) -> Option<RecordedDeterminationRef> {
        self.determination
    }

    /// Resolves only with a scoped external reference. Repeating the same reference is idempotent. An
    /// inapplicable/skipped branch or a changed determination needs a later graph record, not mutation here.
    pub fn resolve(&mut self, determination: Option<RecordedDeterminationRef>) -> Result<(), AcceptanceError> {
        let determination = determination.ok_or(AcceptanceError::new(
            RefusalCode::BranchWithoutDetermination,
            "a resolved branch needs an external determination",
        ))?;
        if determination.protocol != self.protocol
            || determination.branch != self.branch
            || self.state == ObligationState::Skipped
            || matches!(self.applicability, Applicability::Inapplicable { .. })
            || self.determination.is_some_and(|existing| existing != determination)
        {
            return Err(AcceptanceError::new(
                RefusalCode::DeterminationOutOfScope,
                "determination does not apply to this protocol, branch or immutable state",
            ));
        }
        self.determination = Some(determination);
        self.state = ObligationState::Resolved;
        Ok(())
    }

    /// Omits an optional/inapplicable branch explicitly; a mandatory obligation refuses 116.
    pub fn skip(&mut self) -> Result<(), AcceptanceError> {
        if self.applicability == Applicability::Mandatory || self.state == ObligationState::Resolved {
            return Err(AcceptanceError::new(
                RefusalCode::ApplicableObligationSkipped,
                "a mandatory or resolved obligation cannot be skipped",
            ));
        }
        self.state = ObligationState::Skipped;
        Ok(())
    }
}

/// Initial M0 obligations. Individual deficiency opens validity review; coring and remediation need a later
/// graph evaluation. A trend alone requests process correction, never investigation or automatic cores.
#[must_use]
pub fn initial_obligations(protocol: ProtocolId, trigger: &QualityTrigger) -> Vec<ObligationNode> {
    let node = |branch, applicability| ObligationNode::new(protocol, branch, applicability);
    match trigger {
        QualityTrigger::StrengthTrendNonconformance { .. } => {
            vec![node(Branch::ProcessCorrection, Applicability::Mandatory)]
        }
        QualityTrigger::IndividualTestDeficiency { .. } => vec![
            node(Branch::ValidityReview, Applicability::Mandatory),
            node(Branch::StructuralCalc, Applicability::Optional),
            node(Branch::ComparativeNdt, Applicability::Optional),
            node(Branch::AdditionalTests, Applicability::Optional),
            node(
                Branch::Cores,
                Applicability::Inapplicable { reason: "confirmed low strength and structural need not established" },
            ),
            node(Branch::Remediation, Applicability::Inapplicable { reason: "remediation need not established" }),
            node(Branch::Closure, Applicability::Optional),
        ],
        QualityTrigger::FieldCureDeficiency { .. } => {
            vec![node(Branch::ProtectionAndCuring, Applicability::Mandatory)]
        }
        QualityTrigger::TestValidityConcern { .. } => vec![node(Branch::ValidityReview, Applicability::Mandatory)],
        QualityTrigger::ContractSpecificTrigger { .. } => vec![node(Branch::ContractReview, Applicability::Mandatory)],
    }
}

/// Connected low-trend episode in one recomputed series snapshot. Overlapping windows form one episode,
/// never one economic consequence per window; exposure recognition belongs to the later economic layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrendEpisode {
    protocol: ProtocolId,
    tests: Vec<TestId>,
    windows: Vec<[TestId; 3]>,
}

impl TrendEpisode {
    /// Source protocol.
    #[must_use]
    pub const fn protocol(&self) -> ProtocolId {
        self.protocol
    }
    /// Unique participating tests in canonical ID order.
    #[must_use]
    pub fn tests(&self) -> &[TestId] {
        &self.tests
    }
    /// Unique contributing windows, preserving their member order.
    #[must_use]
    pub fn windows(&self) -> &[[TestId; 3]] {
        &self.windows
    }
}

/// Connected components of windows sharing tests, within each protocol. Input order and duplicate windows
/// do not change output. A late missing window may merge episodes on rebuild, so this helper makes no claim
/// of permanent case IDs across incomplete snapshots.
#[must_use]
pub fn trend_episodes(results: &[CriterionResult]) -> Vec<TrendEpisode> {
    let mut windows: Vec<_> = results
        .iter()
        .flat_map(|result| {
            result.triggers.iter().filter_map(|trigger| match trigger {
                QualityTrigger::StrengthTrendNonconformance { window } => Some((result.protocol, *window)),
                _ => None,
            })
        })
        .collect();
    windows.sort_unstable();
    windows.dedup();
    let mut episodes: Vec<TrendEpisode> = Vec::new();
    for (protocol, window) in windows {
        let mut episode = TrendEpisode { protocol, tests: window.to_vec(), windows: vec![window] };
        for index in (0..episodes.len()).rev() {
            if episodes[index].protocol == protocol && episodes[index].tests.iter().any(|test| window.contains(test)) {
                let previous = episodes.remove(index);
                episode.tests.extend(previous.tests);
                episode.windows.extend(previous.windows);
            }
        }
        episode.tests.sort_unstable();
        episode.tests.dedup();
        episode.windows.sort_unstable();
        episode.windows.dedup();
        episodes.push(episode);
    }
    episodes.sort_by(|left, right| (left.protocol, &left.tests).cmp(&(right.protocol, &right.tests)));
    episodes
}
