//! Per-operation `SourceRights`, provenance-DAG `LicenceObligations`, confidentiality separation, and CBI
//! firewall (`P5B §33.4–§33.5`, `ADR-DATA-02`, `ADR-DATA-05`, `GATE-DATA-01`, `BD-003`).
//!
//! Std-only with zero crate dependencies (`deps = []`, `external = []` in `registries/atlas.toml`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The nine per-operation source rights (`P5B §33.4`, `FMT-SUITE-1` versioned).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operation {
    /// Reading or downloading the source.
    Access,
    /// Internal research/modelling use.
    InternalAnalysis,
    /// Commercial analysis use.
    CommercialAnalysis,
    /// Creating derivative adaptations.
    Adaptation,
    /// Caching source bytes for reuse (`FX-DATA-RIGHTS-04`).
    CacheForReuse,
    /// Redistributing original source bytes.
    RedistributeSource,
    /// Publishing a produced work derived from the source (`FX-DATA-RIGHTS-03`).
    PublishProducedWork,
    /// Redistributing an unmodified database.
    RedistributeDatabase,
    /// Redistributing a derived database (`INV-DATA-2` ODbL ShareAlike boundary).
    RedistributeDerivedDatabase,
}

impl Operation {
    /// All nine operations in canonical order.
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
}

/// Work classification for ShareAlike / produced-work boundaries (`P5B §33.4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkKind {
    /// Raw source material.
    SourceMaterial,
    /// Database.
    Database,
    /// Derived database (triggers ODbL ShareAlike).
    DerivedDatabase,
    /// Collective database.
    CollectiveDatabase,
    /// Produced work (evaluated under `PublishProducedWork`, not `RedistributeDerivedDatabase`).
    ProducedWork,
}

/// Accumulated obligations that travel across every provenance edge and are never dropped (`INV-DATA-2`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Obligation {
    /// Must cite publisher / attribution text in `NOTICE`.
    Attribution {
        /// Digest or stable locator of the required attribution notice.
        notice: String,
    },
    /// Share-alike copyleft obligation (e.g., `ODbL-1.0` scoped to `DerivedDatabase`).
    ShareAlike {
        /// SPDX licence identifier.
        licence: String,
        /// Triggering work kind scope.
        scope: WorkKind,
    },
    /// Non-commercial restriction.
    NonCommercialPurpose,
    /// No sharing of derivative adaptations.
    NoSharedAdaptation,
    /// Bounded cache retention window in seconds.
    CacheLimitSeconds(u64),
    /// Per-operator API key restriction.
    KeyHolderOnly {
        /// Environment variable name holding operator key.
        env: String,
    },
    /// Contractual use notice.
    ContractualUse {
        /// Digest or locator of governing contract.
        contract: String,
    },
    /// Keep copyright/licence notice intact.
    KeepNotice {
        /// Digest or locator of notice text.
        text: String,
    },
}

/// Per-operation right lattice (`Denied < Unknown < RequiresPermission(None) < RequiresPermission(Some) < GrantedWith < Granted`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Right {
    /// Unconditionally granted.
    Granted,
    /// Granted subject to accumulating obligations.
    GrantedWith(BTreeSet<Obligation>),
    /// Requires an explicit permission grant id (`None` = ungranted).
    RequiresPermission {
        /// Recorded permission grant identifier, if obtained.
        grant: Option<String>,
    },
    /// Unreviewed / unhashed primary terms; never silently replaced by `Denied` (code 275).
    Unknown,
    /// Explicitly denied by governing terms.
    Denied {
        /// Terms locator explaining the denial.
        basis: String,
    },
}

impl Right {
    fn rank(&self) -> u8 {
        match self {
            Self::Denied { .. } => 0,
            Self::Unknown => 1,
            Self::RequiresPermission { grant: None } => 2,
            Self::RequiresPermission { grant: Some(_) } => 3,
            Self::GrantedWith(_) => 4,
            Self::Granted => 5,
        }
    }

    /// Per-operation lattice meet across provenance ancestors (`Denied < Unknown < RequiresPermission < Granted*`).
    /// Strictly commutative and associative across equal-rank variants.
    #[must_use]
    pub fn meet(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::GrantedWith(a), Self::GrantedWith(b)) => {
                let mut merged = a.clone();
                merged.extend(b.iter().cloned());
                Self::GrantedWith(merged)
            }
            (Self::Denied { basis: a }, Self::Denied { basis: b }) => {
                if a <= b {
                    Self::Denied { basis: a.clone() }
                } else {
                    Self::Denied { basis: b.clone() }
                }
            }
            (Self::RequiresPermission { grant: Some(a) }, Self::RequiresPermission { grant: Some(b) }) => {
                if a <= b {
                    Self::RequiresPermission { grant: Some(a.clone()) }
                } else {
                    Self::RequiresPermission { grant: Some(b.clone()) }
                }
            }
            (a, b) if a.rank() < b.rank() => a.clone(),
            (_, b) => b.clone(),
        }
    }
}

/// Immutable per-source rights record (`P5B §33.4`, `ADR-DATA-02`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRights {
    /// Registered source identifier.
    pub source_id: String,
    /// Work classification.
    pub work_kind: WorkKind,
    /// SHA-256 hex digest of hashed primary terms; `None` forces every operation beyond `Access` to `Unknown`.
    pub terms_sha256: Option<String>,
    /// Whether this source is a matdb pack (routes rights refusals to code 548 per `IR-27 F09`).
    pub is_matdb: bool,
    /// Per-operation rights matrix.
    pub matrix: BTreeMap<Operation, Right>,
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl SourceRights {
    /// Normalizes the matrix: if `terms_sha256` is absent or not a valid 64-hex digest, every permissive
    /// operation beyond `Access` becomes `Right::Unknown`, while explicit `Right::Denied` remains `Denied`
    /// (`Denied < Unknown`, never upgraded to `Unknown`).
    #[must_use]
    pub fn normalized_matrix(&self) -> BTreeMap<Operation, Right> {
        let terms_hashed = self.terms_sha256.as_deref().is_some_and(is_hex64);
        let mut out = BTreeMap::new();
        for op in Operation::ALL {
            let declared = self.matrix.get(&op).cloned().unwrap_or(Right::Unknown);
            let right = if !terms_hashed && op != Operation::Access {
                match declared {
                    Right::Denied { .. } => declared,
                    _ => Right::Unknown,
                }
            } else {
                declared
            };
            out.insert(op, right);
        }
        out
    }

    /// Converts a single source's rights into a root [`LicenceObligations`] node.
    #[must_use]
    pub fn to_obligations(&self) -> LicenceObligations {
        let matrix = self.normalized_matrix();
        let mut obligations = BTreeSet::new();
        let mut matdb_blocked_ops = BTreeSet::new();
        for (&op, right) in &matrix {
            if let Right::GrantedWith(obs) = right {
                for ob in obs {
                    obligations.insert((self.source_id.clone(), ob.clone()));
                }
            }
            if self.is_matdb
                && !matches!(
                    right,
                    Right::Granted | Right::GrantedWith(_) | Right::RequiresPermission { grant: Some(_) }
                )
            {
                matdb_blocked_ops.insert(op);
            }
        }
        if self.is_matdb {
            if obligations.iter().any(|(_, ob)| matches!(ob, Obligation::NonCommercialPurpose)) {
                matdb_blocked_ops.insert(Operation::CommercialAnalysis);
            }
            if obligations.iter().any(|(_, ob)| matches!(ob, Obligation::NoSharedAdaptation)) {
                matdb_blocked_ops.insert(Operation::RedistributeDerivedDatabase);
            }
        }
        let mut matdb_sources = BTreeSet::new();
        if self.is_matdb {
            matdb_sources.insert(self.source_id.clone());
        }
        LicenceObligations { obligations, rights: matrix, matdb_sources, matdb_blocked_ops }
    }
}

/// Accumulated provenance-DAG licence obligations and met per-operation rights (`INV-DATA-2`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenceObligations {
    /// Union of `(source_id, Obligation)` over every provenance ancestor (never dropped).
    pub obligations: BTreeSet<(String, Obligation)>,
    /// Per-operation meet of rights across every provenance ancestor.
    pub rights: BTreeMap<Operation, Right>,
    /// Ancestor source ids originating from matdb packs (`IR-27 F09`).
    pub matdb_sources: BTreeSet<String>,
    /// Operations explicitly blocked by at least one matdb ancestor (routes only those ops to code 548).
    pub matdb_blocked_ops: BTreeSet<Operation>,
}

impl LicenceObligations {
    /// Joins two provenance ancestors: unions all obligations and takes the per-operation meet of rights.
    #[must_use]
    pub fn join(&self, other: &Self) -> Self {
        let mut obligations = self.obligations.clone();
        obligations.extend(other.obligations.iter().cloned());
        let mut rights = BTreeMap::new();
        for op in Operation::ALL {
            let a = self.rights.get(&op).cloned().unwrap_or(Right::Unknown);
            let b = other.rights.get(&op).cloned().unwrap_or(Right::Unknown);
            rights.insert(op, a.meet(&b));
        }
        let mut matdb_sources = self.matdb_sources.clone();
        matdb_sources.extend(other.matdb_sources.iter().cloned());
        let mut matdb_blocked_ops = self.matdb_blocked_ops.clone();
        matdb_blocked_ops.extend(other.matdb_blocked_ops.iter().copied());
        Self { obligations, rights, matdb_sources, matdb_blocked_ops }
    }

    /// Joins a non-empty slice of ancestor `LicenceObligations`.
    #[must_use]
    pub fn join_all(ancestors: &[Self]) -> Option<Self> {
        let (first, rest) = ancestors.split_first()?;
        Some(rest.iter().fold(first.clone(), |acc, next| acc.join(next)))
    }

    /// Returns the set of ancestor `source_id`s that require attribution or notice retention in `NOTICE`.
    #[must_use]
    pub fn required_notice_sources(&self) -> BTreeSet<String> {
        self.obligations
            .iter()
            .filter(|(_, ob)| {
                matches!(ob, Obligation::Attribution { .. } | Obligation::KeepNotice { .. } | Obligation::ShareAlike { .. })
            })
            .map(|(sid, _)| sid.clone())
            .collect()
    }
}

/// Separate confidentiality label (`P2 §7.4`, `IR-27 F10`); checked independently of licence rights.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfLabel {
    /// Tenant compartments carried by this artifact (any non-empty set blocks public/gym export with `211`).
    pub tenants: BTreeSet<String>,
    /// Statutory CBI sources carried by this artifact (any non-empty set blocks public/gym export with `212`).
    pub cbi_sources: BTreeSet<String>,
}

impl ConfLabel {
    /// Public (no tenant or CBI compartments).
    #[must_use]
    pub fn public() -> Self {
        Self { tenants: BTreeSet::new(), cbi_sources: BTreeSet::new() }
    }

    /// Product join of two confidentiality labels.
    #[must_use]
    pub fn join(&self, other: &Self) -> Self {
        let mut tenants = self.tenants.clone();
        tenants.extend(other.tenants.iter().cloned());
        let mut cbi_sources = self.cbi_sources.clone();
        cbi_sources.extend(other.cbi_sources.iter().cloned());
        Self { tenants, cbi_sources }
    }
}

/// Target export context evaluated by the provenance-DAG firewall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportTarget {
    /// Internal non-redistributed analysis or cache.
    Internal,
    /// Public fixture or gym bundle (`PublicFixture` / `GymBundle`).
    PublicOrGymExport {
        /// Target work kind (`ProducedWork` vs `DerivedDatabase`).
        work_kind: WorkKind,
        /// Whether the export itself is licensed under ODbL-1.0.
        output_is_odbl: bool,
    },
}

/// Firewall refusal with exact registered `FCONC-REF-nnn` number and closed exit class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirewallRefusal {
    /// Registered `FCONC-REF-nnn` code number (`211`, `212`, `250`, `253`, `254`, `258`, `272`, `274`, `275`, `276`, `548`).
    pub code: u16,
    /// Closed CLI exit class (`3`, `7`, or `8`).
    pub exit: u8,
    /// Diagnostic explanation.
    pub detail: String,
}

impl FirewallRefusal {
    /// Creates a firewall refusal.
    #[must_use]
    pub fn new(code: u16, exit: u8, detail: impl Into<String>) -> Self {
        Self { code, exit, detail: detail.into() }
    }
}

impl fmt::Display for FirewallRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FCONC-REF-{:03} (exit {}): {}", self.code, self.exit, self.detail)
    }
}

impl std::error::Error for FirewallRefusal {}

/// Evaluates an operation against met [`LicenceObligations`] and [`ConfLabel`] (`INV-DATA-2`, `GATE-DATA-01`).
pub fn check_firewall(
    obligations: &LicenceObligations,
    conf: &ConfLabel,
    op: Operation,
    target: ExportTarget,
    notice_sources: &BTreeSet<String>,
) -> Result<(), FirewallRefusal> {
    // 1. Confidentiality branch runs independently of licence rights (IR-27 F10: 211 Tenant, 212 CBI).
    if matches!(target, ExportTarget::PublicOrGymExport { .. }) {
        if !conf.tenants.is_empty() {
            return Err(FirewallRefusal::new(
                211,
                7,
                format!("tenant compartment(s) {:?} cannot cross into a public/gym export", conf.tenants),
            ));
        }
        if !conf.cbi_sources.is_empty() {
            return Err(FirewallRefusal::new(
                212,
                7,
                format!("CBI source compartment(s) {:?} cannot cross into a public/gym export", conf.cbi_sources),
            ));
        }
    }

    // 2. Per-operation right check. Only operations actually blocked by a matdb ancestor route to 548 (IR-27 F09).
    let right = obligations.rights.get(&op).cloned().unwrap_or(Right::Unknown);
    let op_blocked_by_matdb = obligations.matdb_blocked_ops.contains(&op);
    match right {
        Right::Granted | Right::GrantedWith(_) | Right::RequiresPermission { grant: Some(_) } => {}
        Right::Unknown => {
            if op_blocked_by_matdb {
                return Err(FirewallRefusal::new(
                    548,
                    3,
                    format!("matdb pack right for {op:?} is Unknown (unhashed terms)"),
                ));
            }
            return Err(FirewallRefusal::new(
                275,
                3,
                format!("source right for {op:?} is Unknown (terms unhashed or unreviewed)"),
            ));
        }
        Right::RequiresPermission { grant: None } => {
            let code = if op_blocked_by_matdb { 548 } else { 253 };
            return Err(FirewallRefusal::new(
                code,
                3,
                format!("operation {op:?} requires an explicit permission grant"),
            ));
        }
        Right::Denied { basis } => {
            let code = if op_blocked_by_matdb { 548 } else { 253 };
            return Err(FirewallRefusal::new(
                code,
                3,
                format!("operation {op:?} denied by terms ({basis})"),
            ));
        }
    }

    // 2b. Inherited purpose & shared-adaptation obligations cannot be bypassed by a permissive matrix entry.
    if op == Operation::CommercialAnalysis
        && obligations.obligations.iter().any(|(_, ob)| matches!(ob, Obligation::NonCommercialPurpose))
    {
        let code = if op_blocked_by_matdb { 548 } else { 253 };
        return Err(FirewallRefusal::new(
            code,
            3,
            "ancestor NonCommercialPurpose obligation blocks CommercialAnalysis",
        ));
    }
    let sharing_derived = op == Operation::RedistributeDerivedDatabase
        || matches!(target, ExportTarget::PublicOrGymExport { work_kind: WorkKind::DerivedDatabase, .. });
    if sharing_derived
        && obligations.obligations.iter().any(|(_, ob)| matches!(ob, Obligation::NoSharedAdaptation))
    {
        let code = if obligations.matdb_blocked_ops.contains(&Operation::RedistributeDerivedDatabase) {
            548
        } else {
            253
        };
        return Err(FirewallRefusal::new(
            code,
            3,
            "ancestor NoSharedAdaptation obligation blocks derived-database sharing",
        ));
    }

    // 3. Export-specific ShareAlike and NOTICE preservation checks (INV-DATA-2).
    if let ExportTarget::PublicOrGymExport { work_kind, output_is_odbl } = target {
        let blocking_sharealike = obligations.obligations.iter().find_map(|(_, ob)| match ob {
            Obligation::ShareAlike { licence, scope } if *scope == work_kind => {
                if licence.starts_with("ODbL") && output_is_odbl {
                    None
                } else {
                    Some(licence.as_str())
                }
            }
            _ => None,
        });
        if let Some(licence) = blocking_sharealike {
            return Err(FirewallRefusal::new(
                254,
                3,
                format!(
                    "ShareAlike ({licence}) ancestor blocks non-compliant {work_kind:?} export (match ShareAlike licence or use PublishProducedWork)"
                ),
            ));
        }
        let required = obligations.required_notice_sources();
        let missing: Vec<&String> = required.difference(notice_sources).collect();
        if !missing.is_empty() {
            return Err(FirewallRefusal::new(
                274,
                8,
                format!("export NOTICE dropped required ancestor attribution(s): {missing:?}"),
            ));
        }
    }

    Ok(())
}

/// Typed source cell preserving disclosure suppression and statutory CBI (`INV-DATA-3`, `ADR-DATA-05`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CellValue<T> {
    /// Directly observed value.
    Observed(T),
    /// Preliminary publisher value still inside its revision window (e.g., BLS PPI 4 months).
    Preliminary {
        /// Preliminary value.
        value: T,
        /// Revision window length in months.
        revision_window_months: u8,
    },
    /// Disclosure-suppressed cell (e.g., QCEW `"N"`, USGS `"W"`, StatCan `"x"`).
    Suppressed {
        /// Publisher suppression flag code.
        code: String,
    },
    /// Statutory Confidential Business Information withheld (e.g., `40 CFR 98.86` GHGRP clinker tonnage).
    CbiWithheld {
        /// Governing regulatory citation.
        rule_ref: String,
    },
}

impl<T> CellValue<T> {
    /// Extracts an observed value; refuses code 258 (`SuppressedOrCbiImputed`, exit 3) if the cell is
    /// suppressed or CBI withheld (`INV-DATA-3`).
    pub fn require_observed(&self) -> Result<&T, FirewallRefusal> {
        match self {
            Self::Observed(v) | Self::Preliminary { value: v, .. } => Ok(v),
            Self::Suppressed { code } => Err(FirewallRefusal::new(
                258,
                3,
                format!("suppressed cell ({code:?}) cannot be coerced to Observed"),
            )),
            Self::CbiWithheld { rule_ref } => Err(FirewallRefusal::new(
                258,
                3,
                format!("CBI-withheld cell ({rule_ref:?}) cannot be coerced to Observed"),
            )),
        }
    }
}
