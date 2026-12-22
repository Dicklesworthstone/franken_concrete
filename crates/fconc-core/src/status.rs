//! Three-valued regulatory applicability (plan P3C §23.3 ADR-REG-02, §23.4, INV-REG-1..4; GPR R09): the M0 toy of
//! `fconc-core::status` that GATE-REG-05 checks.
//!
//! An obligation binds through typed dependency paths. Each path is the Kleene AND of its conditions, and the paths
//! are ORed: any definitely true path gives [`Tri::Yes`], every path definitely false gives [`Tri::No`], and anything
//! else is [`Tri::Indeterminate`] with a closed [`IndeterminateReason`]. Each condition is evaluated from the inputs
//! known at a record time, at a valid date, and the inputs stay distinct:
//!
//! - a repeal or vacatur makes the condition false from its effective date;
//! - a verified judicial stay makes it false within its period, and an unverified one Indeterminate
//!   (`stay_scope_unverified`);
//! - absent or unverified evidence (no hashed source, no approved verification plan) is Indeterminate
//!   (`missing_facts`), never false;
//! - an effective or final stage makes it true from its start, and false before it;
//! - a stage that ends it (vacated, repealed, withdrawn, superseded, voluntary) makes it false from that stage's date,
//!   and changes nothing before it;
//! - a planned or proposed stage never changes the condition: it enters `watch` (INV-REG-3).
//!
//! A surviving accrued duty is its own path ([`PathKind::AccruedDuty`]), false outside its period. An enforcement
//! pause sets [`Enforcement::Paused`] and is never an input to `binds`.
//!
//! This toy folds the plan's `StatusFact` validity into each input's own date, takes a stay's scope as its period, and
//! refers to instruments, sources and clauses by opaque references. It does not hold the instrument registry, the
//! bitemporal fact store, jurisdiction claims, obligation classes or `EvidenceState` (those are M1, P3C §23).

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::blake3::ContentHash;
use crate::time::{CivilDate, ConcreteTime};

/// Why a three-valued result is undetermined (P3C §23.4; IR-28 G04). Closed, and snake_case on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IndeterminateReason {
    /// A required status or jurisdiction fact is absent.
    MissingFacts,
    /// Registered sources disagree and no precedence rule resolves them.
    ConflictingSources,
    /// A stay or pause whose scope is not verified.
    StayScopeUnverified,
    /// The obligation's class awaits owner or counsel review.
    ClassReview,
    /// A CEMS substitute-data window.
    SubstituteData,
    /// The governing edition is undated or unpinned.
    Edition,
    /// A product or class determination is pending.
    Classification,
    /// A CRN interval straddles ±τ.
    IntervalStraddles,
    /// The static-Nash reference is not unique or not computed.
    ReferenceNotComputed,
    /// EPDs differ in PCR, boundary or functional unit.
    InputsIncomparable,
    /// Fewer than 20 tail draws.
    FewTailDraws,
}

impl IndeterminateReason {
    /// Every reason, in declaration order.
    pub const ALL: [Self; 11] = [
        Self::MissingFacts,
        Self::ConflictingSources,
        Self::StayScopeUnverified,
        Self::ClassReview,
        Self::SubstituteData,
        Self::Edition,
        Self::Classification,
        Self::IntervalStraddles,
        Self::ReferenceNotComputed,
        Self::InputsIncomparable,
        Self::FewTailDraws,
    ];

    /// The wire spelling.
    #[must_use]
    pub const fn wire(self) -> &'static str {
        match self {
            Self::MissingFacts => "missing_facts",
            Self::ConflictingSources => "conflicting_sources",
            Self::StayScopeUnverified => "stay_scope_unverified",
            Self::ClassReview => "class_review",
            Self::SubstituteData => "substitute_data",
            Self::Edition => "edition",
            Self::Classification => "classification",
            Self::IntervalStraddles => "interval_straddles",
            Self::ReferenceNotComputed => "reference_not_computed",
            Self::InputsIncomparable => "inputs_incomparable",
            Self::FewTailDraws => "few_tail_draws",
        }
    }
}

/// A Kleene three-valued result.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tri {
    /// Definitely true.
    Yes,
    /// Definitely false.
    No,
    /// Undetermined, and why.
    Indeterminate(IndeterminateReason),
}

/// Kleene strong AND: `and3(No, x) = No`, `and3(Yes, x) = x`, symmetric. Of two Indeterminates, the first's reason.
#[must_use]
pub const fn and3(a: Tri, b: Tri) -> Tri {
    match (a, b) {
        (Tri::No, _) | (_, Tri::No) => Tri::No,
        (Tri::Yes, x) | (x, Tri::Yes) => x,
        (Tri::Indeterminate(r), Tri::Indeterminate(_)) => Tri::Indeterminate(r),
    }
}

/// Kleene strong OR: `or3(Yes, x) = Yes`, `or3(No, x) = x`, symmetric. Of two Indeterminates, the first's reason.
#[must_use]
pub const fn or3(a: Tri, b: Tri) -> Tri {
    match (a, b) {
        (Tri::Yes, _) | (_, Tri::Yes) => Tri::Yes,
        (Tri::No, x) | (x, Tri::No) => x,
        (Tri::Indeterminate(r), Tri::Indeterminate(_)) => Tri::Indeterminate(r),
    }
}

/// `binds` from path values that are already conditions' values: the OR over paths of the AND over each path's
/// conditions. A path with no conditions is Indeterminate (`missing_facts`), and so is an obligation with no path.
#[must_use]
pub fn binds_of(paths: &[Vec<Tri>]) -> Tri {
    let missing = Tri::Indeterminate(IndeterminateReason::MissingFacts);
    let path = |c: &Vec<Tri>| c.iter().copied().reduce(and3).unwrap_or(missing);
    paths.iter().map(path).reduce(or3).unwrap_or(missing)
}

/// A reference to a legal instrument, source document, clause, permit or verification route.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstrumentRef(pub ContentHash);

/// The legal stage of an instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LegalStage {
    /// Announced, not proposed.
    Planned,
    /// Proposed, not final.
    Proposed,
    /// Final, as of its date.
    Final,
    /// In effect from its date.
    Effective,
    /// Vacated by a court.
    Vacated,
    /// Repealed.
    Repealed,
    /// Withdrawn before taking effect.
    Withdrawn,
    /// Superseded by another instrument.
    Superseded,
    /// A voluntary program; binds nothing.
    Voluntary,
}

/// Why evidence for a condition is absent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Absent {
    /// No hashed source document.
    NoHashedSource,
    /// No approved verification plan.
    NoVerificationPlan,
}

/// One input to a condition, kept distinct from every other kind (GPR R09; 129).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CondInput {
    /// The instrument reached a stage on a date.
    Stage {
        /// The stage.
        stage: LegalStage,
        /// Its first valid date.
        from: CivilDate,
    },
    /// Repealed from an effective date.
    Repeal {
        /// The effective date.
        effective: CivilDate,
    },
    /// Vacated from an effective date.
    Vacatur {
        /// The effective date.
        effective: CivilDate,
    },
    /// A judicial stay over a half-open period, open-ended when `to` is `None`.
    Stay {
        /// First stayed date.
        from: CivilDate,
        /// First date no longer stayed.
        to: Option<CivilDate>,
        /// Whether the stay's scope has been verified to cover this condition.
        verified: bool,
    },
    /// Evidence the condition needs is absent.
    EvidenceAbsent(Absent),
}

/// An input as known from a record time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    /// The input.
    pub input: CondInput,
    /// When it was recorded.
    pub recorded: ConcreteTime,
}

/// One condition on an instrument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    /// The instrument.
    pub instrument: InstrumentRef,
    /// Its inputs, each with its record time.
    pub inputs: Vec<Known>,
}

fn before(a: &CivilDate, b: &CivilDate) -> Option<bool> {
    a.partial_cmp(b).map(|o| o == Ordering::Less)
}

impl Condition {
    /// The condition at `valid`, from the inputs recorded at or before `record`. A date in another calendar than
    /// `valid` cannot be compared and makes the condition Indeterminate (`missing_facts`).
    #[must_use]
    pub fn at(&self, valid: &CivilDate, record: ConcreteTime) -> Tri {
        let missing = Tri::Indeterminate(IndeterminateReason::MissingFacts);
        // `Some(true)` when `d` is on or before `valid`.
        let reached = |d: &CivilDate| before(valid, d).map(|b| !b);
        let (mut no, mut unverified, mut absent, mut incomparable, mut proposed) = (false, false, false, false, false);
        // Every stage that is not planned or proposed.
        let mut stages: Vec<(ConcreteTime, LegalStage, &CivilDate)> = Vec::new();
        for k in self.inputs.iter().filter(|k| k.recorded <= record) {
            match &k.input {
                CondInput::Repeal { effective } | CondInput::Vacatur { effective } => match reached(effective) {
                    Some(r) => no |= r,
                    None => incomparable = true,
                },
                CondInput::Stay { from, to, verified } => {
                    let inside = reached(from).zip(to.as_ref().map_or(Some(true), |t| before(valid, t)));
                    match inside {
                        Some((true, true)) if *verified => no = true,
                        Some((true, true)) => unverified = true,
                        Some(_) => {}
                        None => incomparable = true,
                    }
                }
                CondInput::EvidenceAbsent(_) => absent = true,
                CondInput::Stage { stage: LegalStage::Planned | LegalStage::Proposed, .. } => proposed = true,
                CondInput::Stage { stage, from } => stages.push((k.recorded, *stage, from)),
            }
        }
        if no {
            return Tri::No;
        }
        if incomparable {
            return missing;
        }
        if unverified {
            return Tri::Indeterminate(IndeterminateReason::StayScopeUnverified);
        }
        if absent {
            return missing;
        }
        // The latest recorded stage governs (on a tie, the later in the list), but one that ends the instrument counts
        // only from its own date. Until then the stage recorded before it still governs.
        stages.sort_by_key(|(recorded, ..)| *recorded);
        for &(_, stage, from) in stages.iter().rev() {
            let in_force = matches!(stage, LegalStage::Effective | LegalStage::Final);
            match reached(from) {
                Some(true) if in_force => return Tri::Yes,
                Some(true) => return Tri::No,
                Some(false) if in_force => return Tri::No,
                Some(false) => {}
                None => return missing,
            }
        }
        // Only planned or proposed: not in force (INV-REG-3). No stage that says when it started: a missing fact.
        if proposed { Tri::No } else { missing }
    }

    /// Instruments whose planned or proposed stage is known at `record`: they enter `watch`, never `binds`.
    fn watched(&self, record: ConcreteTime) -> Option<InstrumentRef> {
        self.inputs
            .iter()
            .any(|k| {
                k.recorded <= record
                    && matches!(k.input, CondInput::Stage { stage: LegalStage::Planned | LegalStage::Proposed, .. })
            })
            .then_some(self.instrument)
    }
}

/// How a path keeps an obligation alive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathKind {
    /// The primary instrument.
    Primary,
    /// A savings clause.
    SavingsClause(InstrumentRef),
    /// A duty accrued over a half-open period, which survives a later repeal. False outside the period.
    AccruedDuty {
        /// First date of the period.
        from: CivilDate,
        /// First date after it.
        to: CivilDate,
    },
    /// A permit term that incorporates the requirement.
    IncorporatedPermitTerm(InstrumentRef),
    /// An alternate verification route.
    AlternateVerification(InstrumentRef),
}

/// One dependency path: the AND of its conditions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DependencyPath {
    /// The kind.
    pub kind: PathKind,
    /// The conditions.
    pub conditions: Vec<Condition>,
}

impl DependencyPath {
    /// The path at `valid` as known at `record`. A path with no conditions is Indeterminate (`missing_facts`).
    #[must_use]
    pub fn at(&self, valid: &CivilDate, record: ConcreteTime) -> Tri {
        if let PathKind::AccruedDuty { from, to } = &self.kind {
            match (before(valid, from), before(valid, to)) {
                (Some(false), Some(true)) => {}
                (Some(_), Some(_)) => return Tri::No,
                _ => return Tri::Indeterminate(IndeterminateReason::MissingFacts),
            }
        }
        let values: Vec<Tri> = self.conditions.iter().map(|c| c.at(valid, record)).collect();
        binds_of(&[values])
    }
}

/// Enforcement status; never an input to `binds`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enforcement {
    /// Enforced.
    Active,
    /// Paused by a source document.
    Paused(InstrumentRef),
}

/// A recorded enforcement pause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pause {
    /// The source document.
    pub source: InstrumentRef,
    /// First paused date.
    pub from: CivilDate,
    /// When it was recorded.
    pub recorded: ConcreteTime,
}

/// An obligation's dependency paths and its recorded enforcement pauses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obligation {
    /// The paths, ORed.
    pub paths: Vec<DependencyPath>,
    /// Pauses; they set `enforcement` only.
    pub pauses: Vec<Pause>,
}

/// What binds at a valid date as known at a record time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    /// The Kleene OR over paths.
    pub binds: Tri,
    /// Each path's kind and value.
    pub paths: Vec<(PathKind, Tri)>,
    /// Enforcement, separate from `binds`.
    pub enforcement: Enforcement,
    /// Instruments with a planned or proposed stage.
    pub watch: BTreeSet<InstrumentRef>,
}

impl Obligation {
    /// The binding at `valid` as known at `record` (INV-REG-1: a pure function of the obligation and both times).
    #[must_use]
    pub fn binding_at(&self, valid: &CivilDate, record: ConcreteTime) -> Binding {
        let paths: Vec<(PathKind, Tri)> = self.paths.iter().map(|p| (p.kind.clone(), p.at(valid, record))).collect();
        let values: Vec<Vec<Tri>> = paths.iter().map(|(_, v)| vec![*v]).collect();
        let pause = self.pauses.iter().find(|p| p.recorded <= record && before(valid, &p.from) == Some(false));
        Binding {
            binds: binds_of(&values),
            paths,
            enforcement: pause.map_or(Enforcement::Active, |p| Enforcement::Paused(p.source)),
            watch: self.paths.iter().flat_map(|p| &p.conditions).filter_map(|c| c.watched(record)).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kleene_tables() {
        let i = Tri::Indeterminate(IndeterminateReason::MissingFacts);
        assert_eq!(and3(Tri::No, i), Tri::No);
        assert_eq!(and3(Tri::Yes, i), i);
        assert_eq!(or3(Tri::Yes, i), Tri::Yes);
        assert_eq!(or3(Tri::No, i), i);
        assert_eq!(binds_of(&[vec![Tri::No], vec![Tri::No]]), Tri::No);
        assert_eq!(binds_of(&[vec![Tri::No], vec![i, Tri::Yes]]), i);
        assert_eq!(binds_of(&[]), i);
    }
}
