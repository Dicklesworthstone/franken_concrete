//! Recorded external determinations (plan P2 §7.3 ADR-CLAIM-11, INV-CLAIM-7; GPR R01): the M0 toy that
//! GATE-DETERM-01 checks.
//!
//! FC records an approval, qualification, acceptance or clearance that a party with that authority issued; it never
//! issues one. [`ModelAssessment`] (FC's own check) and [`ExternalDetermination`] are distinct types, and only
//! [`ExternalDetermination::record`] makes a [`Recorded`] one. Recording needs a verified source (a signature, or a
//! pinned source with `VerifyAgainstSource`) and an issuer that is not an agent or a service (233), so a model's
//! suggestion cannot mint one. A recorded determination applies only to its exact authority scope, subject version,
//! conditions and validity ([`Recorded::applies`], 234): it does not approve another mix, revive an expired approval,
//! create an EPD verification or authorize a dispatch. A revocation changes applicability from its effective time,
//! once it is recorded, and never erases the historically valid record (bitemporal: applicability is read at a valid
//! time as known at a record time). Every rendering carries the eight hard-false flags, which stay false (400).
//!
//! This toy refers to issuers, subjects, conditions, sources and verifications by opaque references. It does not
//! check a signature or run `VerifyAgainstSource`; it records that one exists.

use std::collections::BTreeSet;

use crate::blake3::ContentHash;
use crate::gaterec::json::Json;
use crate::noclaim::NoClaimFlags;
use crate::refusal::RefusalCode;
use crate::time::ConcreteTime;

/// An opaque reference to an issuer, subject version, condition, source or verification record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key(pub ContentHash);

/// Who issued a determination.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Issuer {
    /// A named person with the authority.
    Human(Key),
    /// An agency, owner or qualified body.
    Organization(Key),
    /// A software agent; never an issuer.
    Agent(Key),
    /// A software service; never an issuer.
    Service(Key),
}

/// How the source record was verified.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verification {
    /// The issuer's signature.
    Signature(Key),
    /// A pinned source checked by a `VerifyAgainstSource` act.
    VerifyAgainstSource(Key),
    /// Not verified.
    Unverified,
}

/// What a determination is about, and what a use asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    /// A DOT or owner approval of a material source.
    SourceApproval,
    /// A mix-design approval or submittal acceptance.
    MixApproval,
    /// A third-party EPD verification.
    EpdVerification,
    /// A product qualification.
    Qualification,
    /// Authority to dispatch; no determination grants it.
    Dispatch,
}

/// FC's own check or estimate; never an authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelAssessment {
    /// The check.
    pub check: Key,
    /// Whether it passed.
    pub passed: bool,
    /// The subject version it assessed.
    pub subject_version: Key,
}

/// A revocation, effective from a time and known from a record time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revocation {
    /// The revoking source.
    pub source: Key,
    /// When applicability ends.
    pub effective: ConcreteTime,
    /// When FC recorded it.
    pub recorded: ConcreteTime,
}

/// A determination as received, before it is recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalDetermination {
    /// The issuer.
    pub issuer: Issuer,
    /// What it covers.
    pub scope: Scope,
    /// The exact subject version (a source, a mix version).
    pub subject_version: Key,
    /// Conditions every use must meet.
    pub conditions: BTreeSet<Key>,
    /// First valid instant.
    pub valid_from: ConcreteTime,
    /// First instant it is no longer valid.
    pub valid_to: ConcreteTime,
    /// The source document.
    pub source: Key,
    /// Its verification.
    pub verification: Verification,
}

/// A recorded determination, with any revocations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    determination: ExternalDetermination,
    revocations: Vec<Revocation>,
}

/// A use that asks whether a recorded determination applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    /// What the use needs.
    pub scope: Scope,
    /// The subject version it concerns.
    pub subject_version: Key,
    /// The conditions it meets.
    pub conditions: BTreeSet<Key>,
}

impl ExternalDetermination {
    /// Records the determination: an agent or service issuer, an unverified source or an empty validity refuses 233.
    pub fn record(self) -> Result<Recorded, RefusalCode> {
        let software = matches!(self.issuer, Issuer::Agent(_) | Issuer::Service(_));
        if software || self.verification == Verification::Unverified || self.valid_from >= self.valid_to {
            return Err(RefusalCode::DeterminationUnverified);
        }
        Ok(Recorded { determination: self, revocations: Vec::new() })
    }
}

impl Recorded {
    /// The determination as recorded.
    #[must_use]
    pub const fn determination(&self) -> &ExternalDetermination {
        &self.determination
    }

    /// Records a revocation. The earlier record is kept; applicability changes from the revocation's effective time.
    pub fn revoke(&mut self, revocation: Revocation) {
        self.revocations.push(revocation);
    }

    /// Whether the determination applies to `use_` at valid time `at`, as known at `record`. Another scope, subject
    /// version or unmet condition, a time outside the validity, or a revocation recorded by `record` and effective by
    /// `at`, refuses 234. A `Dispatch` use always refuses: no determination authorizes one.
    pub fn applies(&self, use_: &Use, at: ConcreteTime, record: ConcreteTime) -> Result<(), RefusalCode> {
        let d = &self.determination;
        let revoked = self.revocations.iter().any(|r| r.recorded <= record && r.effective <= at);
        let inside = d.valid_from <= at && at < d.valid_to;
        let matches = use_.scope == d.scope && use_.subject_version == d.subject_version;
        if use_.scope == Scope::Dispatch || !matches || !d.conditions.is_subset(&use_.conditions) || !inside || revoked
        {
            return Err(RefusalCode::DeterminationOutOfScope);
        }
        Ok(())
    }

    /// The rendering: the issuer's act with its exact scope, and the eight hard-false flags.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let d = &self.determination;
        let hex = |k: Key| Json::Str(k.0.to_hex());
        let issuer = match d.issuer {
            Issuer::Human(k) | Issuer::Organization(k) | Issuer::Agent(k) | Issuer::Service(k) => hex(k),
        };
        Json::obj(vec![
            ("issuer", issuer),
            ("scope", Json::Str(format!("{:?}", d.scope))),
            ("subject_version", hex(d.subject_version)),
            ("conditions", Json::Arr(d.conditions.iter().map(|c| hex(*c)).collect())),
            ("valid_from", Json::Str(d.valid_from.0.to_string())),
            ("valid_to", Json::Str(d.valid_to.0.to_string())),
            ("source", hex(d.source)),
            ("revocations", Json::Arr(self.revocations.iter().map(|r| Json::Str(r.effective.0.to_string())).collect())),
            ("issued_by_fc", Json::Bool(false)),
            ("no_claim", NoClaimFlags.to_json()),
        ])
    }
}
