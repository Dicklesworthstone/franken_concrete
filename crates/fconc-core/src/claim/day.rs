//! What a claim is worth on one day, and whether it may be used for something (plan P2 §7.3 ADR-CLAIM-07, §11.3
//! ADR-GUARD-05).
//!
//! A [`Claim`] never changes. Checks against the source, newer claims, calibrations and decisions come later, each with
//! its own time. [`ClaimAssessment::on`] puts together what of that was known by a day, and
//! [`ClaimAssessment::digest`] is what a decision keeps of what it saw. Nobody can set a colour or a state: both follow
//! from the claim and the records (NL-2).
//!
//! [`may_be_used`] asks every guard about one use. [`Refused`] puts the failures into the order that the plan fixes:
//! the first is the refusal and the others are told beside it, so one input has one code.

use crate::blake3::{ContentHash, hash_domain};
use crate::claim::{CalibrationStatus, EvidenceClassKind, EvidenceOrigin, KnowledgeState, SupportPoint};
use crate::claim_record::{Adoption, Claim, ClaimId, Measurand, Value};
use crate::conf::ConfLabel;
use crate::gaterec::json::Json;
use crate::refusal::RefusalCode;
use crate::time::ConcreteTime;

/// The hash domain of an assessment's digest.
pub const DOMAIN: &str = "org.frankenconcrete.claim-assessment.v1";

/// What was written down about claims after they were made. Only what was known by the day asked for counts.
#[derive(Clone, Copy, Debug, Default)]
pub struct Records<'a> {
    /// Later claims: checks of a claim against its source, and claims that take the place of another.
    pub claims: &'a [&'a Claim],
    /// Decisions to use a claim.
    pub adoptions: &'a [Adoption],
    /// How claims did against outcomes, and when that was found.
    pub calibrations: &'a [(ClaimId, CalibrationStatus, ConcreteTime)],
}

/// A claim as it stood on one day (plan P2 §7.4). It is computed and never set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimAssessment {
    claim: ClaimId,
    as_of: ConcreteTime,
    colour: Option<EvidenceClassKind>,
    state: KnowledgeState,
    calibration: CalibrationStatus,
    authority: Vec<Adoption>,
}

/// From when a claim could be known: it was available and somebody had recorded it.
fn known_from(claim: &Claim) -> ConcreteTime {
    let stamp = claim.statement().stamp;
    stamp.available.max(stamp.recorded)
}

/// When a claim was adopted, which the act tells only in its record.
fn adopted_at(adoption: &Adoption) -> Option<ConcreteTime> {
    match adoption.json().get("as_of_us") {
        Some(Json::Str(at)) => at.parse().ok().map(ConcreteTime::from_micros),
        _ => None,
    }
}

impl ClaimAssessment {
    /// The claim as it stood at `day`.
    ///
    /// Its state is `Stale` once a newer claim has taken its place, `Conflicted` while the last check found something
    /// else in the source, `Unknown` when it says that nothing was found, `Known` for something observed or computed
    /// from that, and `Estimated` for everything else.
    ///
    /// # Errors
    /// 206 for a claim that nobody could have known by then.
    pub fn on(claim: &Claim, day: ConcreteTime, records: &Records<'_>) -> Result<Self, RefusalCode> {
        claim.visible_as_of(day, day)?;
        let (id, class) = (claim.id(), claim.evidence().class());
        let later = || records.claims.iter().filter(move |record| known_from(record) <= day);
        let replaced = later().filter(|record| record.replaces() == Some(id)).map(|record| known_from(record)).min();
        // Of two checks at one moment, the one that disagrees counts.
        let check = later()
            .filter_map(|record| record.assessment().map(|found| (known_from(record), found)))
            .filter(|(_, found)| found.of == id)
            .map(|(at, found)| (at, !found.agrees))
            .max();
        let state = if let Some(since) = replaced {
            KnowledgeState::Stale { since }
        } else if matches!(check, Some((_, true))) {
            KnowledgeState::Conflicted
        } else if matches!(claim.statement().value, Value::Absent(_)) {
            KnowledgeState::Unknown
        } else if class.at_least(EvidenceClassKind::Derived) {
            KnowledgeState::Known
        } else {
            KnowledgeState::Estimated
        };
        let calibration = records
            .calibrations
            .iter()
            .filter(|(of, _, at)| *of == id && *at <= day)
            .max_by_key(|(_, _, at)| *at)
            .map_or(CalibrationStatus::NotAssessed, |(_, status, _)| *status);
        let colour = state.permits_number().then(|| {
            if calibration == CalibrationStatus::Miscalibrated {
                class.meet(EvidenceClassKind::ModelledUncalibrated)
            } else {
                class
            }
        });
        let adopted = |adoption: &&Adoption| adoption.claim() == id && adopted_at(adoption).is_some_and(|at| at <= day);
        let authority = records.adoptions.iter().filter(adopted).cloned().collect();
        Ok(Self { claim: id, as_of: day, colour, state, calibration, authority })
    }

    /// The claim.
    #[must_use]
    pub const fn claim(&self) -> ClaimId {
        self.claim
    }

    /// The time for which this holds.
    #[must_use]
    pub const fn as_of(&self) -> ConcreteTime {
        self.as_of
    }

    /// The class under which the value may be shown: never above the claim's own, lower once the claim did badly
    /// against outcomes, and none while its state permits no number.
    #[must_use]
    pub const fn colour(&self) -> Option<EvidenceClassKind> {
        self.colour
    }

    /// What is known.
    #[must_use]
    pub const fn state(&self) -> KnowledgeState {
        self.state
    }

    /// How the claim did against outcomes.
    #[must_use]
    pub const fn calibration(&self) -> CalibrationStatus {
        self.calibration
    }

    /// Who had decided to use it.
    #[must_use]
    pub fn authority(&self) -> &[Adoption] {
        &self.authority
    }

    /// The canonical record.
    #[must_use]
    pub fn json(&self) -> Json {
        let since = match self.state {
            KnowledgeState::Stale { since } => Json::Str(since.micros().to_string()),
            _ => Json::Null,
        };
        Json::obj(vec![
            ("claim", Json::Str(self.claim.digest().to_hex())),
            ("as_of_us", Json::Str(self.as_of.micros().to_string())),
            ("colour", self.colour.map_or(Json::Null, |class| Json::str(class.name()))),
            ("state", Json::str(self.state.name())),
            ("stale_since_us", since),
            ("calibration", Json::str(self.calibration.name())),
            ("authority", Json::Arr(self.authority.iter().map(Adoption::json).collect())),
        ])
    }

    /// The hash of [`ClaimAssessment::json`]: what a decision writes down of what it saw.
    #[must_use]
    pub fn digest(&self) -> ContentHash {
        hash_domain(DOMAIN, self.json().encode().as_bytes())
    }
}

/// The guards in their fixed order (ADR-GUARD-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Guard {
    /// Dimension, basis and checked arithmetic.
    Basis,
    /// A sum needs quantities that add up, over the same support.
    Support,
    /// The quantity asked for is the one that the claim is about.
    Measurand,
    /// Where the claim holds, where it comes from, and when it could be known.
    Origin,
    /// "None found" says what the search was worth.
    Absence,
    /// A claim that a decision rests on says what its model leaves out.
    Unmodeled,
    /// Nobody reads a result who may not read what it was made from.
    Confidentiality,
    /// What is not known is no number.
    State,
    /// Balances close, and nothing is spread over causes without a measurement.
    Conservation,
    /// Software issues no verdict of its own.
    Verdict,
    /// The eight limits stay as they are.
    Flags,
}

impl Guard {
    /// All of them, in order.
    pub const ORDER: [Self; 11] = [
        Self::Basis,
        Self::Support,
        Self::Measurand,
        Self::Origin,
        Self::Absence,
        Self::Unmodeled,
        Self::Confidentiality,
        Self::State,
        Self::Conservation,
        Self::Verdict,
        Self::Flags,
    ];

    /// The plan's name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Basis => "G-BASIS-1",
            Self::Support => "G-SUPPORT",
            Self::Measurand => "G-MEAS-1",
            Self::Origin => "G-ORIGIN",
            Self::Absence => "G-ABS",
            Self::Unmodeled => "G-UU",
            Self::Confidentiality => "G-CONF",
            Self::State => "G-EXEC",
            Self::Conservation => "G-CONS",
            Self::Verdict => "G-STACK-1",
            Self::Flags => "flags",
        }
    }

    /// The guard that refuses with `code`, or none.
    #[must_use]
    pub const fn of(code: RefusalCode) -> Option<Self> {
        Some(match code.number() {
            160..=163 | 165 | 166 | 169 | 170 | 172 | 173 | 175 | 237 | 238 => Self::Basis,
            168 | 171 => Self::Support,
            164 | 405 => Self::Measurand,
            201 | 206 | 208 | 407 => Self::Origin,
            209 => Self::Absence,
            235 | 236 | 402 => Self::Unmodeled,
            211 | 212 | 408 => Self::Confidentiality,
            207 => Self::State,
            213 | 226 | 227 => Self::Conservation,
            401 => Self::Verdict,
            400 => Self::Flags,
            _ => return None,
        })
    }
}

/// Everything that failed for one input: the refusal, and the rest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    code: RefusalCode,
    also: Vec<RefusalCode>,
}

impl Refused {
    /// Puts failures into the order of the guards, each code once; within a guard, and for codes that no guard raises
    /// and that come last, by number. In which order they were found makes no difference. `None` when nothing failed.
    #[must_use]
    pub fn of(found: impl IntoIterator<Item = RefusalCode>) -> Option<Self> {
        let mut found: Vec<RefusalCode> = found.into_iter().collect();
        found.sort_by_key(|code| (Guard::of(*code).is_none(), Guard::of(*code), code.number()));
        found.dedup();
        let mut found = found.into_iter();
        let code = found.next()?;
        Some(Self { code, also: found.collect() })
    }

    /// The refusal.
    #[must_use]
    pub const fn code(&self) -> RefusalCode {
        self.code
    }

    /// What else failed, in order.
    #[must_use]
    pub fn also(&self) -> &[RefusalCode] {
        &self.also
    }
}

/// What somebody wants to do with a claim.
#[derive(Clone, Copy, Debug)]
pub struct Use<'a> {
    /// The quantity for which they take it.
    pub measurand: Measurand,
    /// Whether they decide something by its value.
    pub decide: bool,
    /// Whether it is to tell something about the real world.
    pub observed: bool,
    /// Where it has to hold.
    pub point: Option<&'a SupportPoint>,
    /// Who will read the result.
    pub readers: &'a ConfLabel,
}

const fn is_words(measurand: Measurand) -> bool {
    matches!(measurand, Measurand::Wording | Measurand::Meaning)
}

/// Whether a quantity is one of the world. Every other one is what somebody reported or wrote.
const fn is_world(measurand: Measurand) -> bool {
    matches!(measurand, Measurand::KilnCo2)
}

/// Whether a claim may be used at `day` in the way that `wanted` says, and how it stood then.
///
/// This is about evidence. It gives nobody permission to act.
///
/// # Errors
/// Every failure, in the order of the guards: 160 for words taken as a quantity or the reverse; 164 and 405 for another
/// quantity, the second when one of the two is what was reported and the other what was; 206 before the claim could be
/// known; 208 outside its support; 407 for a synthetic claim about the real world; 209 for "none found" without a search
/// that could have found something; 402 for a decision on a claim that does not say what it leaves out; 211 for readers
/// who may not read it; 207 for a decision on something that is not known; and 202 for one on an assertion.
pub fn may_be_used(
    claim: &Claim,
    day: ConcreteTime,
    records: &Records<'_>,
    wanted: &Use<'_>,
) -> Result<ClaimAssessment, Refused> {
    let statement = claim.statement();
    let (is, asked) = (statement.measurand, wanted.measurand);
    let seen = ClaimAssessment::on(claim, day, records);
    let synthetic = claim.evidence().origins().contains(&EvidenceOrigin::Synthetic);
    let checks = [
        (is_words(is) != is_words(asked), RefusalCode::DimensionMismatch),
        (is != asked && is_world(is) == is_world(asked), RefusalCode::MeasurandMismatch),
        (is_world(is) != is_world(asked), RefusalCode::MeasurandFamilyCrossing),
        (claim.holds_at(wanted.point).is_err(), RefusalCode::ValidityOutsideSupport),
        (wanted.observed && synthetic, RefusalCode::SyntheticToObserved),
        (matches!(statement.value, Value::Absent(_)) && claim.says_none().is_err(), RefusalCode::AbsenceUntyped),
        (wanted.decide && claim.risk().is_none(), RefusalCode::UuMissing),
        (!claim.label().flows_to(wanted.readers), RefusalCode::ConfidentialityDowngrade),
        (
            wanted.decide && seen.as_ref().is_ok_and(|seen| !seen.state().permits_number()),
            RefusalCode::NotObservableAsNumber,
        ),
        (wanted.decide && claim.evidence().class() == EvidenceClassKind::Assertion, RefusalCode::AssertionAsLeaf),
    ];
    let failed = checks.into_iter().filter_map(|(failed, code)| failed.then_some(code));
    match (Refused::of(failed.chain(seen.as_ref().err().copied())), seen) {
        (None, Ok(seen)) => Ok(seen),
        (Some(refused), _) => Err(refused),
        (None, Err(code)) => Err(Refused { code, also: Vec::new() }),
    }
}
