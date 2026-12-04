//! Per-operation source rights with immutable ancestor retention (BD-003, plan section 33).
//!
//! This is a supplied-metadata admission calculation. Catalogue identifiers, terms digests,
//! permission references, credentials, purposes and destination labels are declarations, not
//! authenticated licences or operational authority. It performs no network, cache or export.
//!
//! Every derivation retains complete source records, unions source-tagged obligations and joins
//! confidentiality labels. A conflicting record for the same catalogue key refuses. Rights are
//! met separately for each requested operation; denial of an unrelated operation is not a veto.
//! Beyond Access, absent terms make an otherwise permissive right Unknown. Explicit Denied
//! records remain Denied. A permission cannot repair an Unknown or Denied right.
//!
//! Confidentiality is checked independently. Notices retain every inherited obligation even
//! when a recorded, exactly scoped permission waives a purpose or shared-adaptation restriction.

use crate::conf::{ConfLabel, RestrictionTag};
use crate::refusal::RefusalCode;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Maximum source ancestors or obligations in one bounded admission calculation.
pub const MAX_ITEMS: usize = 4096;

/// A supplied catalogue identifier, distinct from a ledger-admitted canonical SourceId.
///
/// The catalogue's strings, such as USGS-01, have not been resolved into globally admitted IDs.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceKey(String);

impl SourceKey {
    /// Validate a nonempty ASCII catalogue key of at most 128 bytes.
    pub fn new(value: impl Into<String>) -> Result<Self, RightsError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 128
            || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(RightsError::new(RefusalCode::UnknownSourceId, "invalid supplied catalogue source key"));
        }
        Ok(Self(value))
    }

    /// Original catalogue spelling, without canonical identity claims.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SourceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// The nine independently governed operations in the plan's source-rights contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operation {
    /// Obtain source material.
    Access,
    /// Analyze for an internal purpose.
    InternalAnalysis,
    /// Analyze for a commercial purpose, including internal simulation.
    CommercialAnalysis,
    /// Adapt material privately; sharing is a separate operation.
    Adaptation,
    /// Retain material for subsequent reuse.
    CacheForReuse,
    /// Share unchanged source material.
    RedistributeSource,
    /// Publish a produced work.
    PublishProducedWork,
    /// Redistribute a database or collective database.
    RedistributeDatabase,
    /// Redistribute a derived database.
    RedistributeDerivedDatabase,
}

impl Operation {
    /// Every operation, in schema order.
    pub const ALL: [Self; 9] = [
        Self::Access,
        Self::InternalAnalysis,
        Self::CommercialAnalysis,
        Self::Adaptation,
        Self::CacheForReuse,
        Self::RedistributeSource,
        Self::PublishProducedWork,
        Self::RedistributeDatabase,
        Self::RedistributeDerivedDatabase,
    ];

    /// Stable schema spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Access => "Access",
            Self::InternalAnalysis => "InternalAnalysis",
            Self::CommercialAnalysis => "CommercialAnalysis",
            Self::Adaptation => "Adaptation",
            Self::CacheForReuse => "CacheForReuse",
            Self::RedistributeSource => "RedistributeSource",
            Self::PublishProducedWork => "PublishProducedWork",
            Self::RedistributeDatabase => "RedistributeDatabase",
            Self::RedistributeDerivedDatabase => "RedistributeDerivedDatabase",
        }
    }

    /// Whether this operation communicates material outside its current holders.
    #[must_use]
    pub const fn is_sharing(self) -> bool {
        matches!(
            self,
            Self::RedistributeSource
                | Self::PublishProducedWork
                | Self::RedistributeDatabase
                | Self::RedistributeDerivedDatabase
        )
    }
}

/// The kind of material whose rights are being assessed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkKind {
    /// Original source material.
    SourceMaterial,
    /// A database.
    Database,
    /// A database derived from one or more sources.
    DerivedDatabase,
    /// A collection of independent databases.
    CollectiveDatabase,
    /// A report, chart or other produced work.
    ProducedWork,
}

impl WorkKind {
    /// Stable schema spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SourceMaterial => "SourceMaterial",
            Self::Database => "Database",
            Self::DerivedDatabase => "DerivedDatabase",
            Self::CollectiveDatabase => "CollectiveDatabase",
            Self::ProducedWork => "ProducedWork",
        }
    }
}

/// An obligation retained with the identity of the ancestor that imposed it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Obligation {
    /// Preserve the identified attribution notice.
    Attribution {
        /// Supplied SHA-256 reference of the notice.
        notice: [u8; 32],
    },
    /// Publish this kind of work under the stated licence.
    ShareAlike {
        /// Exact declared licence identifier, for example ODbL-1.0.
        licence: String,
        /// Kind of work to which this obligation applies.
        scope: WorkKind,
    },
    /// A commercial purpose requires an explicitly scoped permission.
    NonCommercialPurpose,
    /// Sharing adapted material requires an explicitly scoped permission.
    NoSharedAdaptation,
    /// Cached material may not exceed the declared age.
    CacheLimit {
        /// Inclusive maximum age in microseconds.
        max_age_us: u64,
    },
    /// Access requires a declared operator credential.
    KeyHolderOnly {
        /// Credential environment-variable name; no value is read or exposed here.
        env: String,
    },
    /// Use requires acknowledgment of the named contractual terms.
    ContractualUse {
        /// Supplied SHA-256 reference of the contract.
        contract: [u8; 32],
    },
    /// Preserve a notice independently of attribution.
    KeepNotice {
        /// Supplied SHA-256 reference of its text.
        text: [u8; 32],
    },
}

/// A source's declaration for exactly one operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Right {
    /// Declared granted without additional obligations.
    Granted,
    /// Declared granted subject to obligations.
    GrantedWith(BTreeSet<Obligation>),
    /// Requires the exact source/operation/terms-scoped supplied permission.
    RequiresPermission {
        /// Reference of the permission; absent means no permission has been recorded.
        grant: Option<[u8; 32]>,
    },
    /// The terms have not established this operation's right.
    Unknown,
    /// The terms explicitly deny this operation.
    Denied {
        /// Nonempty locator or description of the denying terms.
        basis: String,
    },
}

/// Immutable declaration for one original catalogue source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRights {
    source: SourceKey,
    matrix: BTreeMap<Operation, Right>,
    work_kind: WorkKind,
    terms_sha256: Option<[u8; 32]>,
    conf: ConfLabel,
    is_matdb_pack: bool,
}

impl SourceRights {
    /// Validate a declaration. Omitted operations become Unknown; no tier supplies a default.
    pub fn new(
        source: SourceKey,
        mut matrix: BTreeMap<Operation, Right>,
        work_kind: WorkKind,
        terms_sha256: Option<[u8; 32]>,
        conf: ConfLabel,
    ) -> Result<Self, RightsError> {
        let mut obligations = BTreeSet::new();
        for right in matrix.values() {
            match right {
                Right::GrantedWith(items) => {
                    for obligation in items {
                        validate_obligation(obligation)?;
                        obligations.insert(obligation.clone());
                    }
                }
                Right::Denied { basis } if !valid_text(basis, 1024) => {
                    return Err(RightsError::new(RefusalCode::LicenceScreenFailed, "denial needs a terms locator"));
                }
                _ => {}
            }
        }
        if obligations.len() > MAX_ITEMS
            || conf.compartments.len() > MAX_ITEMS
            || conf.restrictions.len() > MAX_ITEMS
            || conf.provenance.len() > MAX_ITEMS
        {
            return Err(budget());
        }
        for operation in Operation::ALL {
            matrix.entry(operation).or_insert(Right::Unknown);
        }
        Ok(Self { source, matrix, work_kind, terms_sha256, conf, is_matdb_pack: false })
    }

    /// Mark whether this source is a matdb pack (routes all rights refusals to `FCONC-REF-548` per `IR-27 F09`).
    #[must_use]
    pub const fn with_matdb_pack(mut self, is_matdb_pack: bool) -> Self {
        self.is_matdb_pack = is_matdb_pack;
        self
    }

    /// Whether this source is a matdb pack (`IR-27 F09`).
    #[must_use]
    pub const fn is_matdb_pack(&self) -> bool {
        self.is_matdb_pack
    }

    /// Catalogue identity retained by every derived object.
    #[must_use]
    pub const fn source(&self) -> &SourceKey {
        &self.source
    }

    /// Complete nine-operation matrix as declared, before the terms-digest restriction.
    #[must_use]
    pub const fn matrix(&self) -> &BTreeMap<Operation, Right> {
        &self.matrix
    }

    /// Original material's declared kind.
    #[must_use]
    pub const fn work_kind(&self) -> WorkKind {
        self.work_kind
    }

    /// Original terms reference; its presence does not authenticate the terms.
    #[must_use]
    pub const fn terms_sha256(&self) -> Option<[u8; 32]> {
        self.terms_sha256
    }

    /// Confidentiality labels retained independently of licence rights.
    #[must_use]
    pub const fn conf(&self) -> &ConfLabel {
        &self.conf
    }

    fn effective_kind(&self, operation: Operation) -> RightKind {
        let right = &self.matrix[&operation];
        if matches!(right, Right::Denied { .. }) {
            return RightKind::Denied;
        }
        if operation != Operation::Access && self.terms_sha256.is_none() {
            return RightKind::Unknown;
        }
        match right {
            Right::Granted => RightKind::Granted,
            Right::GrantedWith(items) if items.is_empty() => RightKind::Granted,
            Right::GrantedWith(_) => RightKind::GrantedWith,
            Right::RequiresPermission { .. } => RightKind::RequiresPermission,
            Right::Unknown => RightKind::Unknown,
            Right::Denied { .. } => RightKind::Denied,
        }
    }
}

/// A retained obligation is keyed by both source and obligation, never only by notice bytes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InheritedObligation {
    /// Original source imposing the obligation.
    pub source: SourceKey,
    /// Its unchanged obligation.
    pub obligation: Obligation,
}

/// The permission order; GrantedWith and Granted have the same permission rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightKind {
    /// At least one source explicitly denies the operation.
    Denied,
    /// No denial, but at least one source has unknown rights or missing terms.
    Unknown,
    /// Every source is known, but one or more require an exactly scoped permission.
    RequiresPermission,
    /// All source rights are granted, with inherited obligations.
    GrantedWith,
    /// All source rights are granted, without inherited obligations.
    Granted,
}

impl RightKind {
    /// Stable schema spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Denied => "Denied",
            Self::Unknown => "Unknown",
            Self::RequiresPermission => "RequiresPermission",
            Self::GrantedWith => "GrantedWith",
            Self::Granted => "Granted",
        }
    }
}

/// One retained permission requirement; two ancestors never collapse into one grant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionRequirement {
    /// The source requiring permission.
    pub source: SourceKey,
    /// Operation for which that permission is required.
    pub operation: Operation,
    /// Required permission reference, if any has been recorded.
    pub grant: Option<[u8; 32]>,
}

/// The per-operation meet with every limiting ancestor retained.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveRight {
    /// Met permission class, before checking declared permissions and obligations.
    pub kind: RightKind,
    /// Every RequiresPermission ancestor, including ones whose missing terms also yield Unknown.
    pub permissions: Vec<PermissionRequirement>,
    /// All sources that explicitly deny this operation.
    pub denied: Vec<SourceKey>,
    /// All sources whose effective right for this operation is Unknown.
    pub unknown: Vec<SourceKey>,
}

/// A derived object whose ancestors, obligations and confidentiality cannot be edited away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenceObligations {
    sources: BTreeMap<SourceKey, SourceRights>,
    obligations: BTreeSet<InheritedObligation>,
    conf: ConfLabel,
    work_kind: WorkKind,
}

impl LicenceObligations {
    /// Start with one validated original source.
    #[must_use]
    pub fn from_source(source: SourceRights) -> Self {
        let mut obligations = BTreeSet::new();
        for right in source.matrix.values() {
            if let Right::GrantedWith(items) = right {
                obligations.extend(
                    items
                        .iter()
                        .cloned()
                        .map(|obligation| InheritedObligation { source: source.source.clone(), obligation }),
                );
            }
        }
        Self {
            conf: source.conf.clone(),
            work_kind: source.work_kind,
            sources: BTreeMap::from([(source.source.clone(), source)]),
            obligations,
        }
    }

    /// Derive an object from complete immutable inputs, preserving transitive ancestry.
    ///
    /// Identical repeated ancestors are idempotent. Conflicting declarations under the same
    /// source key refuse 222 before a derived object exists. Empty ancestry refuses 204.
    pub fn derive(inputs: &[&Self], work_kind: WorkKind) -> Result<Self, RightsError> {
        if inputs.is_empty() {
            return Err(RightsError::new(RefusalCode::MissingProvenance, "derivation needs source ancestry"));
        }
        if inputs.len() > MAX_ITEMS {
            return Err(budget());
        }
        let mut sources = BTreeMap::new();
        let mut obligations = BTreeSet::new();
        let mut conf = ConfLabel::public();
        for input in inputs {
            for (key, source) in &input.sources {
                match sources.get(key) {
                    Some(existing) if existing != source => {
                        return Err(RightsError::new(
                            RefusalCode::DigestMismatch,
                            format!("conflicting declarations for source {key}"),
                        ));
                    }
                    Some(_) => {}
                    None => {
                        sources.insert(key.clone(), source.clone());
                    }
                }
            }
            obligations.extend(input.obligations.iter().cloned());
            conf = conf.join(&input.conf);
            if sources.len() > MAX_ITEMS
                || obligations.len() > MAX_ITEMS
                || conf.compartments.len() > MAX_ITEMS
                || conf.restrictions.len() > MAX_ITEMS
                || conf.provenance.len() > MAX_ITEMS
            {
                return Err(budget());
            }
        }
        Ok(Self { sources, obligations, conf, work_kind })
    }

    /// Complete original source records; no mutation path is exposed.
    #[must_use]
    pub const fn sources(&self) -> &BTreeMap<SourceKey, SourceRights> {
        &self.sources
    }

    /// Full source-tagged obligation union, including obligations irrelevant to a particular use.
    #[must_use]
    pub const fn obligations(&self) -> &BTreeSet<InheritedObligation> {
        &self.obligations
    }

    /// Product-label join of all original confidentiality labels.
    #[must_use]
    pub const fn conf(&self) -> &ConfLabel {
        &self.conf
    }

    /// The derived object's declared work kind.
    #[must_use]
    pub const fn work_kind(&self) -> WorkKind {
        self.work_kind
    }

    /// Compute one operation's meet without checking unrelated operation rights.
    #[must_use]
    pub fn effective(&self, operation: Operation) -> EffectiveRight {
        let mut permissions = Vec::new();
        let mut denied = Vec::new();
        let mut unknown = Vec::new();
        for (key, source) in &self.sources {
            if let Right::RequiresPermission { grant } = &source.matrix[&operation] {
                permissions.push(PermissionRequirement { source: key.clone(), operation, grant: *grant });
            }
            match source.effective_kind(operation) {
                RightKind::Denied => denied.push(key.clone()),
                RightKind::Unknown => unknown.push(key.clone()),
                _ => {}
            }
        }
        let kind = if !denied.is_empty() {
            RightKind::Denied
        } else if !unknown.is_empty() {
            RightKind::Unknown
        } else if !permissions.is_empty() {
            RightKind::RequiresPermission
        } else if self.obligations.is_empty() {
            RightKind::Granted
        } else {
            RightKind::GrantedWith
        };
        EffectiveRight { kind, permissions, denied, unknown }
    }

    /// Audit all ancestors and retain every violation; no operation or publication is performed.
    #[must_use]
    pub fn audit(&self, request: &UseRequest) -> AuditReport {
        let mut report = AuditReport {
            operation: request.operation,
            effective: self.effective(request.operation),
            violations: Vec::new(),
        };
        if request.grants.len() > MAX_ITEMS || request.notice.len() > MAX_ITEMS {
            report.push(None, RefusalCode::QuantityOverflow, "request exceeds its declared item budget");
            return report;
        }
        if request.operation == Operation::InternalAnalysis && request.purpose == Purpose::Commercial {
            let code = if self.sources.values().all(SourceRights::is_matdb_pack) {
                RefusalCode::MatdbRightNotPermitted
            } else {
                RefusalCode::LicenceScreenFailed
            };
            report.push(
                None,
                code,
                "commercial analysis, including internal simulation, must request CommercialAnalysis",
            );
        }
        let conflicts = grant_conflicts(&request.grants);
        for (source, operation, _) in &conflicts {
            if *operation == request.operation {
                report.push(Some(source), RefusalCode::DigestMismatch, "conflicting declarations for permission");
            }
        }
        if !self.operation_matches_kind(request.operation) {
            let code = if self.sources.values().all(SourceRights::is_matdb_pack) {
                RefusalCode::MatdbRightNotPermitted
            } else {
                RefusalCode::LicenceScreenFailed
            };
            report.push(
                None,
                code,
                "sharing operation does not match the output work kind",
            );
        }
        for (key, source) in &self.sources {
            match source.effective_kind(request.operation) {
                RightKind::Denied => {
                    let code = if source.is_matdb_pack {
                        RefusalCode::MatdbRightNotPermitted
                    } else {
                        RefusalCode::LicenceScreenFailed
                    };
                    report.push(Some(key), code, "source terms deny this operation");
                }
                RightKind::Unknown => {
                    let code = if source.is_matdb_pack {
                        RefusalCode::MatdbRightNotPermitted
                    } else {
                        RefusalCode::RightUnknownForOperation
                    };
                    report.push(
                        Some(key),
                        code,
                        "right is unknown or the requested operation lacks a terms digest",
                    );
                }
                RightKind::RequiresPermission => {
                    let permission = match &source.matrix[&request.operation] {
                        Right::RequiresPermission { grant: Some(reference) } => request.grants.iter().any(|g| {
                            g.reference == *reference && matching_grant(g, source, request.operation, &conflicts)
                        }),
                        _ => false,
                    };
                    if !permission {
                        let code = if source.is_matdb_pack {
                            RefusalCode::MatdbRightNotPermitted
                        } else {
                            RefusalCode::LicenceScreenFailed
                        };
                        report.push(
                            Some(key),
                            code,
                            "required permission is absent or has different source, operation or terms",
                        );
                    }
                }
                _ => {}
            }
            let missing_cbi = source.conf.restrictions.iter().any(|tag| {
                matches!(tag, RestrictionTag::Cbi { .. }) && !request.destination.restrictions.contains(tag)
            });
            if missing_cbi {
                report.push(Some(key), RefusalCode::CbiField, "destination would expose a source CBI restriction");
            }
            let missing_other = !source.conf.compartments.is_subset(&request.destination.compartments)
                || source.conf.restrictions.iter().any(|tag| {
                    !matches!(tag, RestrictionTag::Cbi { .. }) && !request.destination.restrictions.contains(tag)
                });
            if missing_other {
                report.push(
                    Some(key),
                    RefusalCode::ConfidentialityDowngrade,
                    "destination omits an inherited compartment or restriction",
                );
            }
        }
        for inherited in &self.obligations {
            if request.operation.is_sharing() && !request.notice.contains(inherited) {
                report.push(
                    Some(&inherited.source),
                    RefusalCode::ObligationDropped,
                    "publication notice omits an inherited source-tagged obligation",
                );
            }
            self.check_obligation(inherited, request, &conflicts, &mut report);
        }
        report
    }

    fn operation_matches_kind(&self, operation: Operation) -> bool {
        match operation {
            Operation::RedistributeSource => self.work_kind == WorkKind::SourceMaterial,
            Operation::PublishProducedWork => self.work_kind == WorkKind::ProducedWork,
            Operation::RedistributeDatabase => {
                matches!(self.work_kind, WorkKind::Database | WorkKind::CollectiveDatabase)
            }
            Operation::RedistributeDerivedDatabase => self.work_kind == WorkKind::DerivedDatabase,
            _ => true,
        }
    }

    fn check_obligation(
        &self,
        inherited: &InheritedObligation,
        request: &UseRequest,
        conflicts: &BTreeSet<GrantKey>,
        report: &mut AuditReport,
    ) {
        let source = &self.sources[&inherited.source];
        let waived = || {
            request.grants.iter().any(|g| {
                matching_grant(g, source, request.operation, conflicts)
                    && g.waived_obligations.contains(&inherited.obligation)
            })
        };
        let rights_code = |fallback: RefusalCode| {
            if source.is_matdb_pack { RefusalCode::MatdbRightNotPermitted } else { fallback }
        };
        let failure = match &inherited.obligation {
            Obligation::NonCommercialPurpose
                if (request.purpose == Purpose::Commercial || request.operation == Operation::CommercialAnalysis)
                    && !waived() =>
            {
                Some((rights_code(RefusalCode::LicenceScreenFailed), "commercial purpose lacks an explicit permission"))
            }
            Obligation::NoSharedAdaptation
                if request.operation.is_sharing()
                    && (request.shared_adaptation || self.work_kind == WorkKind::DerivedDatabase)
                    && !waived() =>
            {
                Some((rights_code(RefusalCode::LicenceScreenFailed), "sharing adapted material lacks an explicit permission"))
            }
            Obligation::ShareAlike { licence, scope }
                if request.operation.is_sharing()
                    && self.work_kind == *scope
                    && request.output_licence.as_ref() != Some(licence) =>
            {
                let code = if source.is_matdb_pack {
                    RefusalCode::MatdbRightNotPermitted
                } else if licence == "ODbL-1.0" && *scope == WorkKind::DerivedDatabase {
                    RefusalCode::OdblContamination
                } else {
                    RefusalCode::LicenceScreenFailed
                };
                Some((code, "output licence does not satisfy the inherited share-alike scope"))
            }
            Obligation::CacheLimit { max_age_us }
                if request.operation == Operation::CacheForReuse
                    && request.cache_age_us.is_none_or(|age| age > *max_age_us) =>
            {
                Some((rights_code(RefusalCode::LicenceScreenFailed), "cache age is absent or exceeds the declared maximum"))
            }
            Obligation::KeyHolderOnly { env }
                if request.operation == Operation::Access && !request.available_credentials.contains(env) =>
            {
                Some((RefusalCode::MissingOperatorCredential, "required operator credential is not declared"))
            }
            Obligation::ContractualUse { contract } if !request.accepted_contracts.contains(contract) => {
                Some((rights_code(RefusalCode::LicenceScreenFailed), "required contract has not been acknowledged"))
            }
            _ => None,
        };
        if let Some((code, detail)) = failure {
            report.push(Some(&inherited.source), code, detail);
        }
    }
}

/// The declared purpose, independent of whether the calculation is internal or simulated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// A declared noncommercial use.
    NonCommercial,
    /// Any declared commercial use.
    Commercial,
}

impl Purpose {
    /// Stable schema spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NonCommercial => "NonCommercial",
            Self::Commercial => "Commercial",
        }
    }
}

/// A supplied permission declaration, not an authenticated authority record.
///
/// It binds one exact source, operation and terms digest. Only explicitly listed
/// NonCommercialPurpose and NoSharedAdaptation obligations can be waived. Notices,
/// share-alike obligations, cache limits, credentials and contracts remain enforced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionGrant {
    /// Supplied permission-document reference.
    pub reference: [u8; 32],
    /// Source whose permission this declaration covers.
    pub source: SourceKey,
    /// The single operation this declaration covers.
    pub operation: Operation,
    /// The exact terms to which this permission applies.
    pub terms_sha256: [u8; 32],
    /// Explicit purpose/shared-adaptation exceptions; the original obligations are still retained.
    pub waived_obligations: BTreeSet<Obligation>,
}

/// Complete supplied context for one audit. No credential values are needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseRequest {
    /// The requested operation.
    pub operation: Operation,
    /// Actual declared purpose; internal use is not automatically noncommercial.
    pub purpose: Purpose,
    /// Label of the intended recipient or execution context.
    pub destination: ConfLabel,
    /// Output licence for scope-specific share-alike checks.
    pub output_licence: Option<String>,
    /// Source-tagged obligations the publication's notice preserves.
    pub notice: BTreeSet<InheritedObligation>,
    /// Supplied, unverified permission declarations.
    pub grants: Vec<PermissionGrant>,
    /// Stated cached age in microseconds.
    pub cache_age_us: Option<u64>,
    /// Names of declared available operator credentials, never their values.
    pub available_credentials: BTreeSet<String>,
    /// Contract references acknowledged for this use.
    pub accepted_contracts: BTreeSet<[u8; 32]>,
    /// Whether sharing involves adapted material beyond a declared DerivedDatabase.
    pub shared_adaptation: bool,
}

impl UseRequest {
    /// Start a hypothetical noncommercial request with a Public destination and no evidence.
    ///
    /// Callers must set the actual purpose and destination explicitly. An empty notice, absent
    /// permission, unknown cache age and absent credentials never satisfy their corresponding checks.
    #[must_use]
    pub fn new(operation: Operation) -> Self {
        Self {
            operation,
            purpose: Purpose::NonCommercial,
            destination: ConfLabel::public(),
            output_licence: None,
            notice: BTreeSet::new(),
            grants: Vec::new(),
            cache_age_us: None,
            available_credentials: BTreeSet::new(),
            accepted_contracts: BTreeSet::new(),
            shared_adaptation: false,
        }
    }
}

/// One blocked source or inconsistent request, retained alongside other failures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// The ancestor involved, or None for an output/request-wide problem.
    pub source: Option<SourceKey>,
    /// Exact registered refusal.
    pub code: RefusalCode,
    /// Human-readable explanation without any credential value.
    pub detail: String,
}

/// The met right and every discovered reason the requested use cannot be admitted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditReport {
    /// The one requested operation.
    pub operation: Operation,
    /// Per-operation source-rights meet, before context-dependent checks.
    pub effective: EffectiveRight,
    /// All discovered violations in deterministic source/obligation order.
    pub violations: Vec<Violation>,
}

impl AuditReport {
    /// Whether supplied metadata passed every implemented check; not legal or execution authority.
    #[must_use]
    pub fn admitted(&self) -> bool {
        self.violations.is_empty()
    }

    fn push(&mut self, source: Option<&SourceKey>, code: RefusalCode, detail: &str) {
        self.violations.push(Violation { source: source.cloned(), code, detail: detail.to_owned() });
    }
}

/// A data cell that distinguishes directly observed values from statistically suppressed or
/// CBI-withheld entries (§33.6, §34).
///
/// Suppressed and CBI-withheld cells can never be written or imputed as `Observed` (`FCONC-REF-258`, exit 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CellValue<T> {
    /// Directly observed value.
    Observed(T),
    /// Statistically suppressed cell (for example Census/USGS disclosure avoidance `"(D)"`).
    Suppressed {
        /// Non-empty suppression marker or reason.
        reason: String,
    },
    /// Confidential Business Information withheld by the source authority.
    CbiWithheld {
        /// Non-empty CBI tag or source locator.
        tag: String,
    },
}

impl<T> CellValue<T> {
    /// Extracts the observed value, or refuses `FCONC-REF-258` (`SuppressedOrCbiImputed`, exit 3)
    /// when the cell is suppressed or CBI-withheld.
    pub fn require_observed(&self) -> Result<&T, RightsError> {
        match self {
            Self::Observed(value) => Ok(value),
            Self::Suppressed { reason } => Err(RightsError::new(
                RefusalCode::SuppressedOrCbiImputed,
                format!("suppressed cell cannot be written or imputed as Observed ({reason})"),
            )),
            Self::CbiWithheld { tag } => Err(RightsError::new(
                RefusalCode::SuppressedOrCbiImputed,
                format!("CBI-withheld cell cannot be written or imputed as Observed ({tag})"),
            )),
        }
    }
}

/// Invalid source records or derivations; audit denials instead appear in AuditReport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RightsError {
    /// Registered refusal.
    pub code: RefusalCode,
    /// Context for the refusal.
    pub detail: String,
}

impl RightsError {
    fn new(code: RefusalCode, detail: impl Into<String>) -> Self {
        Self { code, detail: detail.into() }
    }

    /// Stable refusal for callers such as the CLI envelope.
    #[must_use]
    pub const fn refusal_code(&self) -> RefusalCode {
        self.code
    }
}

impl fmt::Display for RightsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for RightsError {}

type GrantKey = (SourceKey, Operation, [u8; 32]);

fn grant_conflicts(grants: &[PermissionGrant]) -> BTreeSet<GrantKey> {
    let mut seen = BTreeMap::new();
    let mut conflicts = BTreeSet::new();
    for grant in grants {
        let key = (grant.source.clone(), grant.operation, grant.reference);
        if seen.get(&key).is_some_and(|previous| *previous != grant) {
            conflicts.insert(key);
        } else {
            seen.insert(key, grant);
        }
    }
    conflicts
}

fn matching_grant(
    grant: &PermissionGrant,
    source: &SourceRights,
    operation: Operation,
    conflicts: &BTreeSet<GrantKey>,
) -> bool {
    grant.source == source.source
        && grant.operation == operation
        && source.terms_sha256 == Some(grant.terms_sha256)
        && !conflicts.contains(&(grant.source.clone(), grant.operation, grant.reference))
}

fn valid_text(value: &str, limit: usize) -> bool {
    !value.is_empty() && value.len() <= limit && value.trim() == value && !value.chars().any(char::is_control)
}

fn validate_obligation(obligation: &Obligation) -> Result<(), RightsError> {
    let valid = match obligation {
        Obligation::ShareAlike { licence, .. } => valid_text(licence, 128),
        Obligation::KeyHolderOnly { env } => {
            let mut bytes = env.bytes();
            env.len() <= 128
                && bytes.next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
                && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
        }
        _ => true,
    };
    if valid { Ok(()) } else { Err(RightsError::new(RefusalCode::LicenceScreenFailed, "malformed source obligation")) }
}

fn budget() -> RightsError {
    RightsError::new(RefusalCode::QuantityOverflow, "source-rights calculation exceeds its declared item budget")
}
