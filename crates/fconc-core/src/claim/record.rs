//! One claim as an unchangeable record, and the two acts on it (plan P2 §7.3 ADR-CLAIM-10, §7.4, §11.5; IR-15).
//!
//! [`claim`](crate::claim) computes which class a result may have. A [`Claim`] adds what the result is about, the exact
//! place it was read from or the claims it was made from, who says so, and who may read it. Its id is the BLAKE3 hash
//! of those bytes, so a changed claim is another claim (INV-CLAIM-1). There is no way to set a class: a reading has the
//! class of its acquisition, and [`Claim::derive`] computes every other one with NL-1.
//!
//! - [`Claim::adopt`] is `AdoptForDecision`: somebody with authority decides to use the claim. That changes nothing
//!   about the claim, and [`Claim::may_be_called`] refuses a higher class that rests on it (203, NL-3).
//! - [`Claim::verify_against_source`] is `VerifyAgainstSource`: somebody opens a pinned file at an exact place and
//!   writes down what stands there. That makes a second claim, which names the first and says whether the two agree
//!   (NL-12, 232). The first one stays as it was.
//! - [`independent`] refuses to count one disclosure twice (243, NL-14). A figure in an agency's interface and in its
//!   yearly workbook is one disclosure: the second confirms that the first was read correctly, and no more than that.
//!
//! The bytes are a draft of `FMT-CLAIM-1`, and say so. The draft has no place for a validity support, so a claim that
//! needs one is refused (208). Unmodeled risk, absence class and the four times of a stamp are missing too. A refused
//! claim is no [`Claim`], so nothing can be derived from it (NL-6).

use crate::blake3::{ContentHash, hash_domain};
use crate::claim::{Evidence, EvidenceClassKind, EvidenceOrigin, ExecutionMode, KnowledgeState, TransformKind};
use crate::conf::{Compartment, ConfLabel, RestrictionTag};
use crate::gaterec::json::Json;
use crate::identity::ClusterId;
use crate::refusal::RefusalCode;
use crate::time::ConcreteTime;
use std::collections::BTreeSet;

/// The hash domain of a claim's id.
pub const DOMAIN: &str = "org.frankenconcrete.claim.draft.v1";
/// What the first field of every record says.
pub const FORMAT: &str = "FMT-CLAIM-1/draft";

/// A claim's id: the hash of its canonical bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClaimId(ContentHash);

impl ClaimId {
    /// The digest.
    #[must_use]
    pub const fn digest(self) -> ContentHash {
        self.0
    }
}

/// What a claim is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    /// A facility by its number in EPA's greenhouse-gas reporting program.
    GhgrpFacility(u32),
    /// A file, by its SHA-256.
    File([u8; 32]),
}

/// Which quantity or statement a claim holds: a closed list, so no text can name another (INV-CLAIM-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measurand {
    /// CO2 from cement production that a facility reported for a year (40 CFR 98, subpart H).
    ReportedCo2,
    /// Methane in the same report.
    ReportedMethane,
    /// Nitrous oxide in the same report.
    ReportedNitrousOxide,
    /// The three gases together, as tonnes of CO2 at the weights that the rule gave for that year.
    ReportedCo2Equivalent,
    /// Words that stand in a file.
    Wording,
    /// What somebody takes such words to mean.
    Meaning,
}

impl Measurand {
    const fn name(self) -> &'static str {
        match self {
            Self::ReportedCo2 => "ReportedCo2",
            Self::ReportedMethane => "ReportedMethane",
            Self::ReportedNitrousOxide => "ReportedNitrousOxide",
            Self::ReportedCo2Equivalent => "ReportedCo2Equivalent",
            Self::Wording => "Wording",
            Self::Meaning => "Meaning",
        }
    }

    const fn is_words(self) -> bool {
        matches!(self, Self::Wording | Self::Meaning)
    }
}

/// The value of a claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A mass in whole micrograms (ADR-UNIT-01), so that no rounding hides in it.
    Micrograms(i128),
    /// Words.
    Words(String),
}

/// Who says something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Principal {
    /// A person.
    Human(String),
    /// An agency, a firm or another body.
    Organization(String),
    /// A software agent. What it says alone stays an [`EvidenceClassKind::Assertion`].
    Agent(String),
    /// A program that does the same with the same input every time.
    Program(String),
}

impl Principal {
    const fn parts(&self) -> (&'static str, &String) {
        match self {
            Self::Human(name) => ("Human", name),
            Self::Organization(name) => ("Organization", name),
            Self::Agent(name) => ("Agent", name),
            Self::Program(name) => ("Program", name),
        }
    }

    const fn is_software(&self) -> bool {
        matches!(self, Self::Agent(_) | Self::Program(_))
    }

    fn json(&self) -> Json {
        let (kind, name) = self.parts();
        Json::obj(vec![("kind", Json::str(kind)), ("name", Json::str(name))])
    }
}

/// An exact place in a file whose bytes are pinned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The file's SHA-256, which is what the archive's manifest holds.
    pub sha256: [u8; 32],
    /// Where in the file: a row, a cell, or the words before and after.
    pub locator: String,
}

/// What a claim says and who says it, without the grounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    /// Which world it speaks about.
    pub world: ExecutionMode,
    /// What it is about.
    pub subject: Subject,
    /// The calendar year it covers, where it covers one.
    pub year: Option<u16>,
    /// Which quantity or statement it is.
    pub measurand: Measurand,
    /// The value.
    pub value: Value,
    /// Who says so.
    pub author: Principal,
}

/// How a source was checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Method {
    /// The reviewer opened the file and read the place.
    ReadByReviewer,
    /// The named program found the value or the words at that place, and does so again on every run. Whoever makes the
    /// reading answers for that; `xtask check-claim` and `xtask check-reg-notice` do find theirs again.
    FoundByProgram(String),
}

/// One look at a pinned source, to hold against a claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// What stands there.
    pub value: Value,
    /// Where.
    pub place: Place,
    /// Which disclosure it belongs to; a copy shares it with the original. The caller answers for this: a wrong one
    /// would let a claim and its check pass for two observations.
    pub cluster: ClusterId,
    /// Who may read the source.
    pub label: ConfLabel,
    /// Where the source's statement comes from.
    pub origin: EvidenceOrigin,
    /// How it was read.
    pub method: Method,
    /// Who answers for it.
    pub reviewer: Principal,
    /// The largest difference that still counts as the same figure, in micrograms. Words must be the same.
    pub within: u64,
    /// What stays uncertain, in words.
    pub uncertainty: String,
    /// What the reading does not settle.
    pub caveat: Option<String>,
    /// When it was read.
    pub read_at: ConcreteTime,
}

/// What a [`Reading`] says about the claim that it was held against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assessment {
    /// The claim.
    pub of: ClaimId,
    /// Whether the source says the same.
    pub agrees: bool,
    method: Method,
    reviewer: Principal,
    within: u64,
    uncertainty: String,
    caveat: Option<String>,
}

/// `AdoptForDecision`: a decision to use a claim. It adds authority and no evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adoption {
    claim: ClaimId,
    decision: String,
    principal: Principal,
    as_of: ConcreteTime,
}

impl Adoption {
    /// The adopted claim.
    #[must_use]
    pub const fn claim(&self) -> ClaimId {
        self.claim
    }

    /// The record of the act.
    #[must_use]
    pub fn json(&self) -> Json {
        Json::obj(vec![
            ("act", Json::str("AdoptForDecision")),
            ("claim", Json::Str(self.claim.0.to_hex())),
            ("decision", Json::str(&self.decision)),
            ("principal", self.principal.json()),
            ("as_of_us", Json::Str(self.as_of.micros().to_string())),
        ])
    }
}

/// An unchangeable claim. Every field is behind a getter, and nothing here changes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    id: ClaimId,
    statement: Statement,
    evidence: Evidence,
    inputs: Vec<ClaimId>,
    clusters: BTreeSet<ClusterId>,
    place: Option<Place>,
    label: ConfLabel,
    assessment: Option<Assessment>,
}

fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// The class of a reading: what a program finds again on every run, or a person has read, is an observation of the
/// source. An agent's own reading stays an assertion, and a meaning is never more than somebody's judgment.
#[must_use]
pub const fn reading_class(measurand: Measurand, method: &Method, reviewer: &Principal) -> EvidenceClassKind {
    match (measurand, method, reviewer.is_software()) {
        (Measurand::Meaning, _, false) => EvidenceClassKind::Elicited,
        (Measurand::Meaning, _, true) | (_, Method::ReadByReviewer, true) => EvidenceClassKind::Assertion,
        (_, Method::FoundByProgram(_), _) | (_, Method::ReadByReviewer, false) => EvidenceClassKind::Measured,
    }
}

impl Claim {
    /// A claim read from a place in a pinned file.
    ///
    /// # Errors
    /// 160 for words where a mass belongs, or the reverse; 201 for an agent that claims more than an assertion, and for a
    /// meaning that claims more than a judgment; 204 for a blank author or locator; 208 for a class that needs a
    /// validity support.
    pub fn observe(
        statement: Statement,
        class: EvidenceClassKind,
        origin: EvidenceOrigin,
        available_at: ConcreteTime,
        place: Place,
        cluster: ClusterId,
        label: ConfLabel,
    ) -> Result<Self, RefusalCode> {
        let evidence = Evidence::leaf(class, origin, available_at, None);
        Self::mint(statement, evidence, Vec::new(), BTreeSet::from([cluster]), Some(place), label, None)
    }

    /// A claim made from others. Class, origins, availability, disclosures and readers all come from the inputs.
    ///
    /// # Errors
    /// What [`Evidence::derive`] refuses, and what [`Claim::observe`] refuses in a statement.
    pub fn derive(
        statement: Statement,
        transform: TransformKind,
        inputs: &[&Self],
        available_at: ConcreteTime,
    ) -> Result<Self, RefusalCode> {
        let grounds: Vec<&Evidence> = inputs.iter().map(|input| &input.evidence).collect();
        let evidence =
            Evidence::derive(transform, &grounds, available_at, None).map_err(|error| error.refusal_code())?;
        let clusters = inputs.iter().flat_map(|input| input.clusters.iter().copied()).collect();
        let label = inputs.iter().fold(ConfLabel::public(), |label, input| label.join(&input.label));
        let mut ids: Vec<ClaimId> = Vec::new();
        for input in inputs {
            if !ids.contains(&input.id) {
                ids.push(input.id);
            }
        }
        Self::mint(statement, evidence, ids, clusters, None, label, None)
    }

    fn mint(
        statement: Statement,
        evidence: Evidence,
        inputs: Vec<ClaimId>,
        clusters: BTreeSet<ClusterId>,
        place: Option<Place>,
        label: ConfLabel,
        assessment: Option<Assessment>,
    ) -> Result<Self, RefusalCode> {
        if matches!(statement.value, Value::Words(_)) != statement.measurand.is_words() {
            return Err(RefusalCode::DimensionMismatch);
        }
        if blank(statement.author.parts().1) || place.as_ref().is_some_and(|place| blank(&place.locator)) {
            return Err(RefusalCode::MissingProvenance);
        }
        if !evidence.in_support(None) {
            return Err(RefusalCode::ValidityOutsideSupport);
        }
        // An agent's own word is an assertion, and what words mean is a judgment, however well they were copied.
        let class = evidence.class();
        let boast = matches!(statement.author, Principal::Agent(_)) && class != EvidenceClassKind::Assertion;
        let judged = matches!(statement.measurand, Measurand::Meaning);
        if boast || (judged && !EvidenceClassKind::Elicited.at_least(class)) {
            return Err(RefusalCode::ClassAboveCeiling);
        }
        let mut claim =
            Self { id: ClaimId(ContentHash([0; 32])), statement, evidence, inputs, clusters, place, label, assessment };
        claim.id = ClaimId(hash_domain(DOMAIN, claim.json().encode().as_bytes()));
        Ok(claim)
    }

    /// `VerifyAgainstSource`: a new claim that says what stands in the source, and whether that agrees with this one.
    /// It covers the same subject, year and measurand, and only those may read it who may read both.
    ///
    /// # Errors
    /// 232 without a locator, a method, a reviewer or a word on what stays uncertain; 160 for words against a mass.
    pub fn verify_against_source(&self, reading: Reading) -> Result<Self, RefusalCode> {
        let program = match &reading.method {
            Method::ReadByReviewer => None,
            Method::FoundByProgram(name) => Some(name),
        };
        let said =
            [Some(&reading.place.locator), Some(reading.reviewer.parts().1), Some(&reading.uncertainty), program];
        if said.into_iter().flatten().any(|text| blank(text)) {
            return Err(RefusalCode::VerificationIncomplete);
        }
        let agrees = match (&self.statement.value, &reading.value) {
            (Value::Micrograms(ours), Value::Micrograms(theirs)) => {
                ours.abs_diff(*theirs) <= u128::from(reading.within)
            }
            (Value::Words(ours), Value::Words(theirs)) => ours == theirs,
            _ => return Err(RefusalCode::DimensionMismatch),
        };
        let class = reading_class(self.statement.measurand, &reading.method, &reading.reviewer);
        // The one that found the words says that they stand there. What they mean is the reviewer's own word.
        let author = match program {
            Some(name) if !matches!(self.statement.measurand, Measurand::Meaning) => Principal::Program(name.clone()),
            _ => reading.reviewer.clone(),
        };
        let statement = Statement { value: reading.value, author, ..self.statement.clone() };
        let evidence = Evidence::leaf(class, reading.origin, reading.read_at, None);
        let assessment = Assessment {
            of: self.id,
            agrees,
            method: reading.method,
            reviewer: reading.reviewer,
            within: reading.within,
            uncertainty: reading.uncertainty,
            caveat: reading.caveat,
        };
        let clusters = BTreeSet::from([reading.cluster]);
        Self::mint(
            statement,
            evidence,
            Vec::new(),
            clusters,
            Some(reading.place),
            self.label.join(&reading.label),
            Some(assessment),
        )
    }

    /// `AdoptForDecision`: `principal` decides to use this claim. The claim stays as it is.
    ///
    /// # Errors
    /// 203 for software, which has no authority to give; 204 for a blank name or decision.
    pub fn adopt(&self, decision: &str, principal: Principal, as_of: ConcreteTime) -> Result<Adoption, RefusalCode> {
        if principal.is_software() {
            return Err(RefusalCode::AttestationAsEvidence);
        }
        if blank(decision) || blank(principal.parts().1) {
            return Err(RefusalCode::MissingProvenance);
        }
        Ok(Adoption { claim: self.id, decision: decision.to_owned(), principal, as_of })
    }

    /// Whether somebody may call this claim `class`, given the adoptions they point to.
    ///
    /// # Errors
    /// 203 when the class is too high and an adoption of this claim is offered for it; 201 when it is only too high.
    pub fn may_be_called(&self, class: EvidenceClassKind, adoptions: &[Adoption]) -> Result<(), RefusalCode> {
        if self.evidence.class().at_least(class) {
            Ok(())
        } else if adoptions.iter().any(|adoption| adoption.claim == self.id) {
            Err(RefusalCode::AttestationAsEvidence)
        } else {
            Err(RefusalCode::ClassAboveCeiling)
        }
    }

    /// What an assessment still says once the source has the digest `now` since `since`. `None` for any other claim.
    /// A newer file makes it stale and leaves the record alone (ADR-CLAIM-10).
    #[must_use]
    pub fn standing(&self, now: &[u8; 32], since: ConcreteTime) -> Option<KnowledgeState> {
        let (assessment, place) = (self.assessment.as_ref()?, self.place.as_ref()?);
        Some(match (&place.sha256 == now, assessment.agrees) {
            (false, _) => KnowledgeState::Stale { since },
            (true, true) => KnowledgeState::Known,
            (true, false) => KnowledgeState::Conflicted,
        })
    }

    /// The id.
    #[must_use]
    pub const fn id(&self) -> ClaimId {
        self.id
    }
    /// What is said, and by whom.
    #[must_use]
    pub const fn statement(&self) -> &Statement {
        &self.statement
    }
    /// The grounds: class, transform, origins and availability.
    #[must_use]
    pub const fn evidence(&self) -> &Evidence {
        &self.evidence
    }
    /// The claims it was made from.
    #[must_use]
    pub fn inputs(&self) -> &[ClaimId] {
        &self.inputs
    }
    /// The disclosures under it.
    #[must_use]
    pub const fn clusters(&self) -> &BTreeSet<ClusterId> {
        &self.clusters
    }
    /// Who may read it.
    #[must_use]
    pub const fn label(&self) -> &ConfLabel {
        &self.label
    }
    /// The assessment, when this claim is a verification of another.
    #[must_use]
    pub const fn assessment(&self) -> Option<&Assessment> {
        self.assessment.as_ref()
    }

    /// The canonical record without the id: fixed fields in a fixed order, whole numbers as text.
    #[must_use]
    pub fn json(&self) -> Json {
        let Statement { world, subject, year, measurand, value, author } = &self.statement;
        let (kind, id) = match subject {
            Subject::GhgrpFacility(number) => ("GhgrpFacility", number.to_string()),
            Subject::File(sha256) => ("File", hex(sha256)),
        };
        let value = match value {
            Value::Micrograms(ug) => ("ug", Json::Str(ug.to_string())),
            Value::Words(words) => ("words", Json::str(words)),
        };
        let origins = self.evidence.origins().iter().map(|origin| Json::str(origin.name())).collect();
        Json::obj(vec![
            ("format", Json::str(FORMAT)),
            ("world", Json::str(world_name(*world))),
            ("subject", Json::obj(vec![("kind", Json::str(kind)), ("id", Json::Str(id))])),
            ("year", year.map_or(Json::Null, |year| Json::Str(year.to_string()))),
            ("measurand", Json::str(measurand.name())),
            ("value", Json::obj(vec![value])),
            ("author", author.json()),
            ("class", Json::str(self.evidence.class().name())),
            ("transform", Json::str(transform_name(self.evidence.transform()))),
            ("origins", Json::Arr(origins)),
            ("available_at_us", Json::Str(self.evidence.available_at().micros().to_string())),
            ("inputs", Json::Arr(self.inputs.iter().map(|id| Json::Str(id.0.to_hex())).collect())),
            ("disclosures", Json::Arr(self.clusters.iter().map(|id| Json::Str(id.0.to_hex())).collect())),
            (
                "place",
                self.place.as_ref().map_or(Json::Null, |place| {
                    Json::obj(vec![("sha256", Json::Str(hex(&place.sha256))), ("locator", Json::str(&place.locator))])
                }),
            ),
            ("label", label_json(&self.label)),
            ("assessment", self.assessment.as_ref().map_or(Json::Null, assessment_json)),
        ])
    }
}

/// NL-14: claims whose evidence may be weighed as separate observations.
///
/// # Errors
/// 243 when two of them rest on one disclosure.
pub fn independent(claims: &[&Claim]) -> Result<(), RefusalCode> {
    let mut seen = BTreeSet::new();
    if claims.iter().flat_map(|claim| &claim.clusters).all(|cluster| seen.insert(*cluster)) {
        Ok(())
    } else {
        Err(RefusalCode::ProvenanceClusterDoubleCount)
    }
}

fn hex(bytes: &[u8; 32]) -> String {
    ContentHash(*bytes).to_hex()
}

const fn world_name(world: ExecutionMode) -> &'static str {
    match world {
        ExecutionMode::Sim => "Sim",
        ExecutionMode::Replay => "Replay",
        ExecutionMode::Shadow => "Shadow",
        ExecutionMode::Real => "Real",
    }
}

const fn transform_name(transform: TransformKind) -> &'static str {
    match transform {
        TransformKind::Observation { .. } => "Observation",
        TransformKind::Copy => "Copy",
        TransformKind::ExactConversion => "ExactConversion",
        TransformKind::Arithmetic => "Arithmetic",
        TransformKind::Aggregation => "Aggregation",
        TransformKind::RegulatoryFormula => "RegulatoryFormula",
        TransformKind::EstimatedBridge => "EstimatedBridge",
        TransformKind::Model { validated: true } => "ValidatedModel",
        TransformKind::Model { validated: false } => "Model",
        TransformKind::Transfer => "Transfer",
        TransformKind::Elicitation => "Elicitation",
        TransformKind::Assumption => "Assumption",
        TransformKind::Extraction => "Extraction",
    }
}

fn assessment_json(assessment: &Assessment) -> Json {
    let (method, program) = match &assessment.method {
        Method::ReadByReviewer => ("ReadByReviewer", Json::Null),
        Method::FoundByProgram(name) => ("FoundByProgram", Json::str(name)),
    };
    Json::obj(vec![
        ("act", Json::str("VerifyAgainstSource")),
        ("of", Json::Str(assessment.of.0.to_hex())),
        ("agrees", Json::Bool(assessment.agrees)),
        ("method", Json::str(method)),
        ("program", program),
        ("reviewer", assessment.reviewer.json()),
        ("within_ug", Json::Str(assessment.within.to_string())),
        ("uncertainty", Json::str(&assessment.uncertainty)),
        ("caveat", assessment.caveat.as_deref().map_or(Json::Null, Json::str)),
    ])
}

/// Each compartment and restriction as one line of text; the origins of a label do not change who may read.
fn label_json(label: &ConfLabel) -> Json {
    let compartment = |compartment: &Compartment| match compartment {
        Compartment::Tenant(tenant) => format!("Tenant {}", tenant.0.to_hex()),
        Compartment::Firm(firm) => format!("Firm {}", firm.0.to_hex()),
        Compartment::Desk { firm, desk } => format!("Desk {} {}", firm.0.to_hex(), desk.0.to_hex()),
        Compartment::Customer { firm, desk, customer } => {
            format!("Customer {} {} {:032x}", firm.0.to_hex(), desk.0.to_hex(), customer.raw())
        }
    };
    let restriction = |restriction: &RestrictionTag| match restriction {
        RestrictionTag::Mnpi { issuer, window } => {
            let window = window.interval();
            format!("Mnpi {} {} {}", issuer.0.to_hex(), window.start().micros(), window.end().micros())
        }
        RestrictionTag::Cbi { source } => format!("Cbi {:032x}", source.raw()),
        RestrictionTag::PersonalData => "PersonalData".to_owned(),
        RestrictionTag::Embargo { until } => format!("Embargo {}", until.micros()),
    };
    Json::obj(vec![
        ("compartments", Json::Arr(label.compartments.iter().map(|each| Json::Str(compartment(each))).collect())),
        ("restrictions", Json::Arr(label.restrictions.iter().map(|each| Json::Str(restriction(each))).collect())),
    ])
}
