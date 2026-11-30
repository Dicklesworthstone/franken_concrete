//! Evidence derivation and admission for plan §7 and §11.
//!
//! Acquisition class, transform ceiling, provenance origin, availability and validity are independent axes.
//! This module evaluates those axes; it does not authenticate an observation, verify a source, issue an
//! external determination, or freeze FMT-CLAIM-1. In particular, [`Evidence::leaf`] takes explicitly declared
//! acquisition metadata. A caller must authenticate that metadata before treating it as observed evidence.
//! A hypothetical class calculation cannot turn its command-line inputs into trusted observations.
//!
//! Full immutable claim bodies, source verification, confidentiality, unmodeled-risk records and calibrated
//! report admission are later layers. The existing minted `ids::ClaimId` is not a content hash and is not used
//! as one here. All calculations are std-only and use exact quantities and supplied times, never a host clock.

use crate::blake3::ContentHash;
use crate::refusal::RefusalCode;
use crate::time::ConcreteTime;
use crate::units::exact::Rational;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The fieldless acquisition/derivation class (ADR-CLAIM-03).
///
/// This deliberately has no `Ord`: uncalibrated models, transfers and elicitation are incomparable. Their
/// greatest common lower bound is `Assumed`, not whichever variant happens to be declared first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EvidenceClassKind {
    /// An observation under its declared acquisition method.
    Measured,
    /// Arithmetic, aggregation or a registered formula applied to evidence.
    Derived,
    /// A validated model, usable only within its validation support.
    ModelledCalibrated,
    /// A model without admitted calibration.
    ModelledUncalibrated,
    /// Evidence transferred under an applicability argument.
    Transferred,
    /// Elicited expert judgment.
    Elicited,
    /// An explicit assumption.
    Assumed,
    /// Unverified text, extraction or an agent assertion.
    Assertion,
}

impl EvidenceClassKind {
    /// Every class, in a stable display order; this is not a total evidence ordering.
    pub const ALL: [Self; 8] = [
        Self::Measured,
        Self::Derived,
        Self::ModelledCalibrated,
        Self::ModelledUncalibrated,
        Self::Transferred,
        Self::Elicited,
        Self::Assumed,
        Self::Assertion,
    ];

    /// The canonical fieldless wire spelling.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Measured => "Measured",
            Self::Derived => "Derived",
            Self::ModelledCalibrated => "ModelledCalibrated",
            Self::ModelledUncalibrated => "ModelledUncalibrated",
            Self::Transferred => "Transferred",
            Self::Elicited => "Elicited",
            Self::Assumed => "Assumed",
            Self::Assertion => "Assertion",
        }
    }

    /// Parses only canonical names, not aliases such as `Modelled`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|class| class.name() == name)
    }

    fn level(self) -> u8 {
        match self {
            Self::Measured => 5,
            Self::Derived => 4,
            Self::ModelledCalibrated => 3,
            Self::ModelledUncalibrated | Self::Transferred | Self::Elicited => 2,
            Self::Assumed => 1,
            Self::Assertion => 0,
        }
    }

    /// Greatest lower bound in the partial order, including incomparable classes.
    #[must_use]
    pub fn meet(self, other: Self) -> Self {
        if self == other {
            self
        } else if self.level() == other.level() {
            Self::Assumed
        } else if self.level() < other.level() {
            self
        } else {
            other
        }
    }

    /// Whether this class is at least the required class in the partial order.
    #[must_use]
    pub fn at_least(self, required: Self) -> bool {
        self.meet(required) == required
    }
}

impl fmt::Display for EvidenceClassKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The epistemic operation, independent of the strength of its inputs (NL-1).
///
/// An `Observation` class is declared acquisition metadata, not a request to authenticate it. Source
/// verification is deliberately absent: it must mint a new reading of a pinned source, not upgrade an
/// existing assertion by applying a permissive transform to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformKind {
    /// An observation under a method's acquisition class.
    Observation {
        /// The method's declared acquisition class.
        class: EvidenceClassKind,
    },
    /// A copy preserving the input's class.
    Copy,
    /// An exact registered unit conversion preserving acquisition class.
    ExactConversion,
    /// Arithmetic, such as measured mass divided by measured density.
    Arithmetic,
    /// An aggregation; additive-support checks belong to the quantity operation.
    Aggregation,
    /// A pinned regulatory formula, not a compliance determination.
    RegulatoryFormula,
    /// An estimated bridge whose supporting evidence must be among the inputs.
    EstimatedBridge,
    /// A model; validation support is checked separately at admission.
    Model {
        /// Whether a validation is declared for the model's supplied support.
        validated: bool,
    },
    /// Transfer into a declared applicability domain.
    Transfer,
    /// Expert elicitation.
    Elicitation,
    /// Explicit assumption.
    Assumption,
    /// Unverified extraction, including LLM or OCR output.
    Extraction,
}

impl TransformKind {
    /// Upper class bound. A bound alone never proves that the operation is admissible.
    #[must_use]
    pub const fn ceiling(self) -> EvidenceClassKind {
        match self {
            Self::Observation { class } => class,
            Self::Copy | Self::ExactConversion => EvidenceClassKind::Measured,
            Self::Arithmetic | Self::Aggregation | Self::RegulatoryFormula | Self::EstimatedBridge => {
                EvidenceClassKind::Derived
            }
            Self::Model { validated: true } => EvidenceClassKind::ModelledCalibrated,
            Self::Model { validated: false } => EvidenceClassKind::ModelledUncalibrated,
            Self::Transfer => EvidenceClassKind::Transferred,
            Self::Elicitation => EvidenceClassKind::Elicited,
            Self::Assumption => EvidenceClassKind::Assumed,
            Self::Extraction => EvidenceClassKind::Assertion,
        }
    }
}

/// Which term of NL-1 binds a derivation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassConstraint {
    /// The transform ceiling is the lower class.
    TransformCeiling,
    /// The input meet is the lower class.
    InputEvidence,
    /// Both terms have the same class.
    Both,
    /// Incomparable terms meet at a class lower than either.
    IncomparableMeet,
}

/// The computed NL-1 result. Fields are read-only so a caller cannot plant a stronger class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DerivedClass {
    class: EvidenceClassKind,
    ceiling: EvidenceClassKind,
    weakest_input: EvidenceClassKind,
    binding: ClassConstraint,
}

impl DerivedClass {
    /// The output class after both constraints have been applied.
    #[must_use]
    pub const fn class(self) -> EvidenceClassKind {
        self.class
    }
    /// The operation's class ceiling.
    #[must_use]
    pub const fn ceiling(self) -> EvidenceClassKind {
        self.ceiling
    }
    /// Greatest lower bound of all input classes.
    #[must_use]
    pub const fn weakest_input(self) -> EvidenceClassKind {
        self.weakest_input
    }
    /// Explanation of which constraint binds.
    #[must_use]
    pub const fn binding(self) -> ClassConstraint {
        self.binding
    }

    /// Checks a proposed stored label against the computed class. Weaker labels are conservative; labels
    /// above or incomparable with the computed bound refuse 201.
    pub fn check_declared(self, declared: EvidenceClassKind) -> Result<(), ClaimError> {
        if self.class.at_least(declared) {
            Ok(())
        } else {
            Err(ClaimError::new(RefusalCode::ClassAboveCeiling, "declared class exceeds the NL-1 meet"))
        }
    }
}

/// Computes `meet(ceiling(transform), meet(inputs))`. An empty input list has no evidence and refuses 200;
/// a leaf observation is constructed separately. This function evaluates hypothetical metadata only.
pub fn derive_class(transform: TransformKind, inputs: &[EvidenceClassKind]) -> Result<DerivedClass, ClaimError> {
    let weakest_input = inputs
        .iter()
        .copied()
        .reduce(EvidenceClassKind::meet)
        .ok_or(ClaimError::new(RefusalCode::MissingEvidenceClass, "a derivation needs at least one evidence input"))?;
    let ceiling = transform.ceiling();
    let class = ceiling.meet(weakest_input);
    let binding = if ceiling == weakest_input {
        ClassConstraint::Both
    } else if class == ceiling {
        ClassConstraint::TransformCeiling
    } else if class == weakest_input {
        ClassConstraint::InputEvidence
    } else {
        ClassConstraint::IncomparableMeet
    };
    Ok(DerivedClass { class, ceiling, weakest_input, binding })
}

/// Execution mode controls effects; it does not determine observation origin (ADR-CLAIM-09).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionMode {
    /// Synthetic execution.
    Sim,
    /// Replayed records of an earlier period.
    Replay,
    /// Read-only observation of real processes.
    Shadow,
    /// Real use; this type supplies no permission to perform an effect.
    Real,
}

/// Where evidence originates. Order is canonical presentation order, not a quality ranking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceOrigin {
    /// A synthetic world outcome.
    Synthetic,
    /// An observed public record.
    ObservedPublic,
    /// An observed tenant record.
    ObservedTenant,
    /// An experiment's observation.
    Experiment,
    /// A historical observation retaining its original availability.
    HistoricalObservation,
    /// Inference about an action that was not taken.
    CounterfactualInference,
}

impl EvidenceOrigin {
    /// Canonical wire spelling.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Synthetic => "Synthetic",
            Self::ObservedPublic => "ObservedPublic",
            Self::ObservedTenant => "ObservedTenant",
            Self::Experiment => "Experiment",
            Self::HistoricalObservation => "HistoricalObservation",
            Self::CounterfactualInference => "CounterfactualInference",
        }
    }

    /// Whether this origin represents an observation rather than a synthetic or counterfactual result.
    #[must_use]
    pub const fn is_observed(self) -> bool {
        matches!(self, Self::ObservedPublic | Self::ObservedTenant | Self::Experiment | Self::HistoricalObservation)
    }
}

/// Identity of a declared calibration/applicability domain, not an untyped name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SupportId(ContentHash);

impl SupportId {
    /// Uses an existing domain record's digest. Source and scope registration belong to its owner.
    #[must_use]
    pub const fn from_digest(digest: ContentHash) -> Self {
        Self(digest)
    }
    /// The referenced domain record.
    #[must_use]
    pub const fn digest(self) -> ContentHash {
        self.0
    }
}

/// Closed numeric axes and units for this M0 support evaluator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SupportAxis {
    /// Curing temperature in degrees Celsius.
    CuringTemperatureCelsius,
    /// Elapsed specimen age in exact 24-hour days.
    SpecimenAgeDays,
    /// Water to cementitious mass ratio on the registered support's basis.
    WaterCementitiousRatio,
    /// Relative humidity as a fraction, not percent.
    RelativeHumidity,
}

/// A closed exact interval along one support axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportRange {
    low: Rational,
    high: Rational,
}

impl SupportRange {
    /// Rejects reversed bounds; a singleton domain is allowed.
    pub fn new(low: Rational, high: Rational) -> Result<Self, ClaimError> {
        if low > high {
            return Err(ClaimError::new(RefusalCode::ValidityOutsideSupport, "support interval is reversed"));
        }
        Ok(Self { low, high })
    }
    /// Inclusive lower bound in the axis's declared unit.
    #[must_use]
    pub const fn low(self) -> Rational {
        self.low
    }
    /// Inclusive upper bound in the axis's declared unit.
    #[must_use]
    pub const fn high(self) -> Rational {
        self.high
    }
    /// Exact membership, with no rounding or epsilon.
    #[must_use]
    pub fn contains(self, value: Rational) -> bool {
        self.low <= value && value <= self.high
    }
}

/// Declared applicability support. A scope identity and every bounded axis must match on use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValiditySupport {
    scope: SupportId,
    ranges: BTreeMap<SupportAxis, SupportRange>,
}

impl ValiditySupport {
    /// Builds a support with unique axes. An empty range list means a scope-only domain; it is not global.
    pub fn new(scope: SupportId, ranges: &[(SupportAxis, SupportRange)]) -> Result<Self, ClaimError> {
        let mut unique = BTreeMap::new();
        for &(axis, range) in ranges {
            if unique.insert(axis, range).is_some() {
                return Err(ClaimError::new(RefusalCode::ValidityOutsideSupport, "support axis appears twice"));
            }
        }
        Ok(Self { scope, ranges: unique })
    }
    /// Referenced applicability domain.
    #[must_use]
    pub const fn scope(&self) -> SupportId {
        self.scope
    }
    /// Checks every required axis. Missing coordinates never act as wildcards.
    #[must_use]
    pub fn contains(&self, point: &SupportPoint) -> bool {
        self.scope == point.scope
            && self
                .ranges
                .iter()
                .all(|(axis, range)| point.coordinates.get(axis).is_some_and(|coordinate| range.contains(*coordinate)))
    }
}

/// Typed coordinates of a requested use; no arbitrary string keys or floating-point values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportPoint {
    scope: SupportId,
    coordinates: BTreeMap<SupportAxis, Rational>,
}

impl SupportPoint {
    /// Builds an unambiguous point, refusing duplicate axes.
    pub fn new(scope: SupportId, coordinates: &[(SupportAxis, Rational)]) -> Result<Self, ClaimError> {
        let mut unique = BTreeMap::new();
        for &(axis, value) in coordinates {
            if unique.insert(axis, value).is_some() {
                return Err(ClaimError::new(RefusalCode::ValidityOutsideSupport, "use coordinate appears twice"));
            }
        }
        Ok(Self { scope, coordinates: unique })
    }
}

/// Immutable evidence metadata. Derived values retain all ancestral origins, support constraints and the
/// latest input availability. Re-copying metadata cannot remove a restriction or backdate an observation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    class: EvidenceClassKind,
    transform: TransformKind,
    origins: BTreeSet<EvidenceOrigin>,
    available_at: ConcreteTime,
    validity: Vec<ValiditySupport>,
    missing_support: bool,
}

impl Evidence {
    /// Declares input metadata. This constructor does not authenticate a source, calibrate an instrument,
    /// verify a free-text assertion, or authorize a decision. Untrusted agent inputs must use `Assertion`.
    #[must_use]
    pub fn leaf(
        class: EvidenceClassKind,
        origin: EvidenceOrigin,
        available_at: ConcreteTime,
        validity: Option<ValiditySupport>,
    ) -> Self {
        let missing_support = matches!(class, EvidenceClassKind::ModelledCalibrated | EvidenceClassKind::Transferred)
            && validity.is_none();
        Self {
            class,
            transform: TransformKind::Observation { class },
            origins: BTreeSet::from([origin]),
            available_at,
            validity: validity.into_iter().collect(),
            missing_support,
        }
    }

    /// Derives metadata using NL-1. `available_at` is the operation's own declared availability; it cannot
    /// backdate any input. A validated model, estimated bridge or transfer requires an explicit support.
    /// Every ancestor's support is retained, so a broader child support never widens an input's domain.
    pub fn derive(
        transform: TransformKind,
        inputs: &[&Self],
        available_at: ConcreteTime,
        validity: Option<ValiditySupport>,
    ) -> Result<Self, ClaimError> {
        let classes: Vec<_> = inputs.iter().map(|input| input.class).collect();
        let result = derive_class(transform, &classes)?;
        if matches!(transform, TransformKind::Observation { .. }) {
            return Err(ClaimError::new(
                RefusalCode::ClassAboveCeiling,
                "a derivation cannot declare a fresh observation; use source acquisition",
            ));
        }
        if matches!(
            transform,
            TransformKind::Model { validated: true } | TransformKind::EstimatedBridge | TransformKind::Transfer
        ) && validity.is_none()
        {
            return Err(ClaimError::new(
                RefusalCode::ValidityOutsideSupport,
                "this transform needs its own explicit applicability support",
            ));
        }
        let mut origins = BTreeSet::new();
        let mut constraints = Vec::new();
        let mut available_at = available_at;
        for input in inputs {
            origins.extend(input.origins.iter().copied());
            available_at = available_at.max(input.available_at);
            for constraint in &input.validity {
                if !constraints.contains(constraint) {
                    constraints.push(constraint.clone());
                }
            }
        }
        if let Some(validity) = validity
            && !constraints.contains(&validity)
        {
            constraints.push(validity);
        }
        Ok(Self {
            class: result.class,
            transform,
            origins,
            available_at,
            validity: constraints,
            missing_support: inputs.iter().any(|input| input.missing_support),
        })
    }

    /// Computed acquisition/derivation class, independent of execution mode.
    #[must_use]
    pub const fn class(&self) -> EvidenceClassKind {
        self.class
    }
    /// The operation producing this metadata.
    #[must_use]
    pub const fn transform(&self) -> TransformKind {
        self.transform
    }
    /// All ancestral origins, including synthetic inputs hidden behind a later arithmetic operation.
    #[must_use]
    pub fn origins(&self) -> &BTreeSet<EvidenceOrigin> {
        &self.origins
    }
    /// Earliest declared availability after folding every ancestor.
    #[must_use]
    pub const fn available_at(&self) -> ConcreteTime {
        self.available_at
    }
    /// Every support constraint is checked; an absent point cannot satisfy a restricted domain.
    #[must_use]
    pub fn in_support(&self, point: Option<&SupportPoint>) -> bool {
        !self.missing_support
            && (self.validity.is_empty()
                || point.is_some_and(|point| self.validity.iter().all(|constraint| constraint.contains(point))))
    }

    /// Checks supplied metadata for a requested use. This is a necessary admission check, not source
    /// authentication or execution permission. Synthetic results cannot upgrade observed claims even in Sim;
    /// observed records remain observed when ingested in Shadow or Replay.
    pub fn admit(&self, use_at: &EvidenceUse<'_>) -> Result<(), ClaimError> {
        if !self.in_support(use_at.support) {
            return Err(ClaimError::new(
                RefusalCode::ValidityOutsideSupport,
                "requested use is outside an input or transform support",
            ));
        }
        if use_at.target_origin.is_observed() && self.origins.contains(&EvidenceOrigin::Synthetic) {
            return Err(ClaimError::new(
                RefusalCode::SyntheticToObserved,
                "synthetic ancestry cannot resolve, calibrate or upgrade an observed claim",
            ));
        }
        if self.origins.contains(&EvidenceOrigin::CounterfactualInference)
            && (use_at.mode != ExecutionMode::Sim || use_at.target_origin.is_observed())
        {
            return Err(ClaimError::new(
                RefusalCode::CounterfactualNotObservable,
                "an unchosen counterfactual cannot be treated as an observation outside Sim",
            ));
        }
        if self.available_at > use_at.information_cutoff {
            return Err(ClaimError::new(
                RefusalCode::AvailableAfterDecision,
                "evidence was not available at the requested information cutoff",
            ));
        }
        if use_at.purpose == EvidencePurpose::Decision && self.class == EvidenceClassKind::Assertion {
            return Err(ClaimError::new(
                RefusalCode::AssertionAsLeaf,
                "an unverified assertion cannot be a decision input",
            ));
        }
        Ok(())
    }
}

/// The use for which metadata admission is requested.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidencePurpose {
    /// Calibration of a target model or parameter.
    Calibration,
    /// Resolution of a registered claim; measurand/support/vintage matching is additionally required.
    Resolution,
    /// A decision input; passing metadata checks is not a decision-grade verdict.
    Decision,
}

/// Explicit context for validity, origin and information-set admission.
#[derive(Clone, Copy, Debug)]
pub struct EvidenceUse<'a> {
    /// Execution mode, kept separate from origin.
    pub mode: ExecutionMode,
    /// Requested operation.
    pub purpose: EvidencePurpose,
    /// Origin of the target being resolved, calibrated or informed.
    pub target_origin: EvidenceOrigin,
    /// Evidence later than this instant cannot enter the use's information set.
    pub information_cutoff: ConcreteTime,
    /// Requested scope and exact domain coordinates.
    pub support: Option<&'a SupportPoint>,
}

/// Typed reason a quantity is not observable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotObsWhy {
    /// No source in the admitted public catalog.
    NoPublicSource,
    /// The source has not published the observation.
    Unpublished,
    /// The source does not contain this field.
    NoField,
    /// The observation measures another quantity.
    WrongMeasurand,
    /// The request is outside the observation's support.
    OutsideSupport,
}

/// Typed reason evidence is withheld.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedactWhy {
    /// The source intentionally withholds a cell or record.
    WithheldBySource,
    /// The reader is outside a confidentiality compartment.
    Confidential,
    /// An embargo has not expired.
    Embargoed,
}

/// Typed reason a determination is indeterminate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndetWhy {
    /// The available evidence cannot distinguish causal explanations.
    NonIdentifiable,
    /// A substitute dataset does not answer the requested question.
    SubstituteData,
    /// A required upstream result is pending.
    UpstreamPending,
    /// Necessary facts are missing.
    MissingFacts,
    /// The classification is unresolved.
    Classification,
}

/// Knowledge states are successful results, not aliases for zero or false (ADR-CLAIM-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnowledgeState {
    /// A known quantity under its evidence contract.
    Known,
    /// An estimate with its limitations retained.
    Estimated,
    /// No usable quantity is available.
    Unknown,
    /// Inputs conflict.
    Conflicted,
    /// A prior assessment has become stale.
    Stale {
        /// When it became stale.
        since: ConcreteTime,
    },
    /// The observation cannot be obtained under the declared scope.
    NotObservable(NotObsWhy),
    /// A value is withheld.
    Redacted(RedactWhy),
    /// Evidence does not identify one answer.
    Indeterminate(IndetWhy),
    /// This quantity does not apply.
    NotApplicable,
}

impl KnowledgeState {
    /// The variant name. Fielded states need their payload as well when encoded on the wire.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Known => "Known",
            Self::Estimated => "Estimated",
            Self::Unknown => "Unknown",
            Self::Conflicted => "Conflicted",
            Self::Stale { .. } => "Stale",
            Self::NotObservable(_) => "NotObservable",
            Self::Redacted(_) => "Redacted",
            Self::Indeterminate(_) => "Indeterminate",
            Self::NotApplicable => "NotApplicable",
        }
    }
    /// Whether a numeric rendering is allowed. `Known` does not imply universal validity or authority.
    #[must_use]
    pub const fn permits_number(self) -> bool {
        matches!(self, Self::Known | Self::Estimated)
    }
    /// Enforces G-EXEC before rendering a value as a usable number.
    pub fn require_number(self) -> Result<(), ClaimError> {
        if self.permits_number() {
            Ok(())
        } else {
            Err(ClaimError::new(
                RefusalCode::NotObservableAsNumber,
                "render the knowledge state instead of a numeric value",
            ))
        }
    }
}

/// The outcome supplied by a calibration assessment for the stratum of this use.
///
/// This is an input to the metadata fold, not a `CalibrationReport` or its authenticated admission. Wire
/// encoders for assessed reports must additionally retain their report and stratum references.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalibrationStatus {
    /// No calibration assessment is supplied.
    NotAssessed,
    /// Assessment did not establish calibration.
    InsufficientEvidence,
    /// The supplied assessment is calibrated in this use's stratum.
    Calibrated,
    /// The supplied assessment is miscalibrated in this use's stratum.
    Miscalibrated,
}

impl CalibrationStatus {
    /// Canonical variant name, with report payloads supplied by the report layer where required.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NotAssessed => "NotAssessed",
            Self::InsufficientEvidence => "InsufficientEvidence",
            Self::Calibrated => "Calibrated",
            Self::Miscalibrated => "Miscalibrated",
        }
    }
}

/// One dated assessment's metadata for the envelope fold. It does not modify its immutable input evidence.
#[derive(Clone, Copy, Debug)]
pub struct AssessedEvidence<'a> {
    evidence: &'a Evidence,
    state: KnowledgeState,
    calibration: CalibrationStatus,
    validity_ok: bool,
}

impl<'a> AssessedEvidence<'a> {
    /// Computes applicability from the actual support constraints, rather than taking a Boolean label.
    #[must_use]
    pub fn new(
        evidence: &'a Evidence,
        state: KnowledgeState,
        calibration: CalibrationStatus,
        support: Option<&SupportPoint>,
    ) -> Self {
        Self { evidence, state, calibration, validity_ok: evidence.in_support(support) }
    }
}

/// Meaning of an epistemic grade; the read-only calculators use `Descriptive`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryUse {
    /// Descriptive metadata, never a receipt or an operational decision grade.
    Descriptive,
    /// A Sim receipt, whose synthetic ancestry is appropriate to that use.
    SimReceipt,
    /// Real decision information; this metadata grade supplies no execution permission.
    RealDecision,
}

/// Context already established by the owning command/receipt pipeline before folding its evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SummaryContext {
    /// Effects mode; source origin is read from the evidence itself.
    pub mode: ExecutionMode,
    /// What this grade will be used for.
    pub use_kind: SummaryUse,
    /// Whether any upstream or command refusal fired. Refusals are absorbing.
    pub refusal_fired: bool,
    /// True only after the caller validates exactly one complete combined UnmodeledRisk wrapper. The
    /// fold does not create or admit a wrapper; all current descriptive calculator commands pass false.
    pub risk_present: bool,
}

/// Every failing INV-ENV-1 condition, in the normative declaration order (ADR-GUARD-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// An upstream or command refusal fired.
    RefusalFired,
    /// An input state does not allow a usable numeric result, or no input exists.
    ClaimNotKnownOrEstimated,
    /// No validated combined unmodeled-risk wrapper is present.
    UnmodeledRiskMissing,
    /// The evidence meet is below ModelledCalibrated.
    ClassBelowModelledCalibrated,
    /// A required validity support is not met.
    OutsideValiditySupport,
    /// Synthetic ancestry is inappropriate for the requested use.
    SyntheticOrigin,
    /// At least one input is miscalibrated in this use's stratum.
    MiscalibratedInStratum,
    /// The execution mode does not fit this use, including a descriptive-only result.
    WorldNotReal,
}

impl Reason {
    /// Canonical snake-case wire name; these names are registered exceptions to variant spelling.
    #[must_use]
    pub const fn wire(self) -> &'static str {
        match self {
            Self::RefusalFired => "refusal_fired",
            Self::ClaimNotKnownOrEstimated => "claim_not_known_or_estimated",
            Self::UnmodeledRiskMissing => "unmodeled_risk_missing",
            Self::ClassBelowModelledCalibrated => "class_below_modelled_calibrated",
            Self::OutsideValiditySupport => "outside_validity_support",
            Self::SyntheticOrigin => "synthetic_origin",
            Self::MiscalibratedInStratum => "miscalibrated_in_stratum",
            Self::WorldNotReal => "world_not_real",
        }
    }
}

/// A computed envelope summary. No caller can independently assign its grade or strongest/weakest class.
/// Admission of sources, model validation, risk and calibration reports remains a prerequisite; this fold
/// only combines their supplied metadata. Its grade is never an execution permission or determination.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpistemicSummary {
    weakest_class: EvidenceClassKind,
    origins: BTreeSet<EvidenceOrigin>,
    validity_ok: bool,
    states: Vec<KnowledgeState>,
    calibration: CalibrationStatus,
    reasons: Vec<Reason>,
}

impl EpistemicSummary {
    /// Folds all inputs and emits all failing conditions once, in declaration order.
    #[must_use]
    pub fn evaluate(inputs: &[AssessedEvidence<'_>], context: SummaryContext) -> Self {
        let weakest_class = inputs
            .iter()
            .map(|input| input.evidence.class)
            .reduce(EvidenceClassKind::meet)
            .unwrap_or(EvidenceClassKind::Assertion);
        let origins: BTreeSet<_> = inputs.iter().flat_map(|input| input.evidence.origins.iter().copied()).collect();
        let validity_ok = inputs.iter().all(|input| input.validity_ok);
        let states: Vec<_> = inputs.iter().map(|input| input.state).collect();
        let calibration = if inputs.iter().any(|input| input.calibration == CalibrationStatus::Miscalibrated) {
            CalibrationStatus::Miscalibrated
        } else if inputs.is_empty() || inputs.iter().any(|input| input.calibration == CalibrationStatus::NotAssessed) {
            CalibrationStatus::NotAssessed
        } else if inputs.iter().any(|input| input.calibration == CalibrationStatus::InsufficientEvidence) {
            CalibrationStatus::InsufficientEvidence
        } else {
            CalibrationStatus::Calibrated
        };
        let sim_receipt = context.mode == ExecutionMode::Sim && context.use_kind == SummaryUse::SimReceipt;
        let world_fits =
            sim_receipt || (context.mode == ExecutionMode::Real && context.use_kind == SummaryUse::RealDecision);
        let failures = [
            (context.refusal_fired, Reason::RefusalFired),
            (inputs.is_empty() || states.iter().any(|state| !state.permits_number()), Reason::ClaimNotKnownOrEstimated),
            (!context.risk_present, Reason::UnmodeledRiskMissing),
            (!weakest_class.at_least(EvidenceClassKind::ModelledCalibrated), Reason::ClassBelowModelledCalibrated),
            (!validity_ok, Reason::OutsideValiditySupport),
            (origins.contains(&EvidenceOrigin::Synthetic) && !sim_receipt, Reason::SyntheticOrigin),
            (calibration == CalibrationStatus::Miscalibrated, Reason::MiscalibratedInStratum),
            (!world_fits, Reason::WorldNotReal),
        ];
        let reasons = failures.into_iter().filter_map(|(failed, reason)| failed.then_some(reason)).collect();
        Self { weakest_class, origins, validity_ok, states, calibration, reasons }
    }
    /// Whether every metadata condition passed. This never grants execution permission.
    #[must_use]
    pub fn decision_grade(&self) -> bool {
        self.reasons.is_empty()
    }
    /// Greatest lower bound of all inputs; no inputs yields Assertion, never Measured.
    #[must_use]
    pub const fn weakest_class(&self) -> EvidenceClassKind {
        self.weakest_class
    }
    /// The union of every input's ancestral origins.
    #[must_use]
    pub fn origins(&self) -> &BTreeSet<EvidenceOrigin> {
        &self.origins
    }
    /// Whether all input and transform supports contain their supplied use points.
    #[must_use]
    pub const fn validity_ok(&self) -> bool {
        self.validity_ok
    }
    /// The assessed states, in input order.
    #[must_use]
    pub fn states(&self) -> &[KnowledgeState] {
        &self.states
    }
    /// Conservative fold of supplied calibration assessments in the use's stratum.
    #[must_use]
    pub const fn calibration(&self) -> CalibrationStatus {
        self.calibration
    }
    /// All failing conditions, with no duplicates, in normative order.
    #[must_use]
    pub fn reasons(&self) -> &[Reason] {
        &self.reasons
    }
}

/// A metadata admission/derivation failure carrying an existing registered refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClaimError {
    code: RefusalCode,
    detail: &'static str,
}

impl ClaimError {
    const fn new(code: RefusalCode, detail: &'static str) -> Self {
        Self { code, detail }
    }
    /// The registered refusal and its exit semantics.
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

impl fmt::Display for ClaimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for ClaimError {}
