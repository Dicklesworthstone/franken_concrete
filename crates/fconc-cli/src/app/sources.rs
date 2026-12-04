//! Supplied source-rights audit: one immutable ancestry, explicit use context, no ingestion effects.

use super::{CliError, scenario::*};
use fconc_core::blake3::{ContentHash, hash_domain};
use fconc_core::conf::{Compartment, ConfLabel, FirmRef, RestrictionTag, TenantRef};
use fconc_core::gaterec::json::Json;
use fconc_core::ids::{IdMint, Source, SourceId};
use fconc_core::source_rights::{
    EffectiveRight, InheritedObligation, LicenceObligations, Obligation, Operation, PermissionGrant, Purpose, Right,
    RightsError, SourceKey, SourceRights, UseRequest, WorkKind,
};
use fconc_core::time::ConcreteTime;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn audit(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = load(args)?;
    let value = &input.value;
    object(value, "source audit", &["schema", "sources", "output_work_kind", "request"])?;
    if text(required(value, "schema")?, "schema")? != "fconc.sources.rights.v1" {
        return Err(CliError::usage("schema must be fconc.sources.rights.v1"));
    }
    let sources = array(required(value, "sources")?, "sources")?;
    // These are deterministic fixture identities only, never real catalog admission.
    let mut names = BTreeSet::new();
    for source in sources {
        names.insert(text(required(source, "source")?, "source")?.to_owned());
    }
    let mut mint = IdMint::new(1)?;
    let mut ids = BTreeMap::new();
    for name in names {
        ids.insert(name, mint.mint::<Source>()?);
    }
    let mut leaves = Vec::new();
    for source in sources {
        object(source, "source", &["source", "matrix", "work_kind", "terms_sha256", "conf", "matdb_pack"])?;
        let key = source_key(required(source, "source")?)?;
        let kind = work_kind(required(source, "work_kind")?)?;
        let terms = optional_digest(required(source, "terms_sha256")?, "terms_sha256")?;
        let matrix_value = required(source, "matrix")?;
        let Json::Obj(entries) = matrix_value else {
            return Err(CliError::usage("matrix must be an operation-to-right object"));
        };
        let mut matrix = BTreeMap::new();
        for (name, value) in entries {
            matrix.insert(operation(name)?, right(value)?);
        }
        let conf = confidentiality(required(source, "conf")?, &ids)?;
        let matdb_pack = match source.get("matdb_pack") {
            Some(flag) => boolean(flag, "matdb_pack")?,
            None => false,
        };
        let rights = SourceRights::new(key, matrix, kind, terms, conf).map_err(domain)?.with_matdb_pack(matdb_pack);
        leaves.push(LicenceObligations::from_source(rights));
    }
    let kind = work_kind(required(value, "output_work_kind")?)?;
    let refs: Vec<_> = leaves.iter().collect();
    let ancestry = LicenceObligations::derive(&refs, kind).map_err(domain)?;
    let request = use_request(required(value, "request")?, &ids)?;
    let report = ancestry.audit(&request);
    let rights = Operation::ALL
        .iter()
        .map(|operation| {
            Json::obj(vec![
                ("operation", Json::str(operation.as_str())),
                ("effective", effective(&ancestry.effective(*operation))),
            ])
        })
        .collect();
    let obligations = ancestry.obligations().iter().map(inherited_json).collect();
    let violations = report
        .violations
        .iter()
        .map(|violation| {
            Json::obj(vec![
                ("source", violation.source.as_ref().map_or(Json::Null, |s| Json::str(s.as_str()))),
                ("code", Json::str(&violation.code.to_string())),
                ("detail", Json::str(&violation.detail)),
            ])
        })
        .collect();
    Ok(VerbOutput::SourcesAudit(JsonDocument(Json::obj(vec![
        ("schema", Json::str("fconc.sources.rights.audit.v1")),
        ("scope", Json::str("SuppliedMetadataAudit")),
        ("provenance_status", Json::str("SuppliedUnverified")),
        ("input_digest", Json::str(&input.digest.to_hex())),
        ("input_digest_algorithm", Json::str("BLAKE3")),
        ("writes_performed", Json::Bool(false)),
        ("source_count", Json::str(&ancestry.sources().len().to_string())),
        ("sources", required(value, "sources")?.clone()),
        ("request", required(value, "request")?.clone()),
        ("output_work_kind", Json::str(kind.as_str())),
        ("requested_operation", Json::str(request.operation.as_str())),
        ("admitted", Json::Bool(report.admitted())),
        ("effective_right", effective(&report.effective)),
        ("operation_rights", Json::Arr(rights)),
        ("obligations", Json::Arr(obligations)),
        ("violations", Json::Arr(violations)),
        (
            "limitations",
            Json::Arr(vec![
                Json::str(
                    "Admission is a calculation over supplied metadata, not verification of terms, grants, identity or complete ancestry.",
                ),
                Json::str(
                    "A successful audit command can report admitted=false. No source access, cache, export or publication is performed.",
                ),
                Json::str(
                    "Confidentiality labels are synthetic scoped references; no authority or declassification is conferred.",
                ),
            ]),
        ),
    ]))))
}

fn domain(error: RightsError) -> CliError {
    CliError::domain(error.refusal_code(), error.detail)
}

fn source_key(value: &Json) -> Result<SourceKey, CliError> {
    SourceKey::new(text(value, "source")?).map_err(domain)
}

fn operation(value: &str) -> Result<Operation, CliError> {
    Operation::ALL
        .iter()
        .copied()
        .find(|operation| operation.as_str() == value)
        .ok_or_else(|| CliError::usage(format!("Unknown source operation {value:?}")))
}

fn work_kind(value: &Json) -> Result<WorkKind, CliError> {
    match text(value, "work_kind")? {
        "SourceMaterial" => Ok(WorkKind::SourceMaterial),
        "Database" => Ok(WorkKind::Database),
        "DerivedDatabase" => Ok(WorkKind::DerivedDatabase),
        "CollectiveDatabase" => Ok(WorkKind::CollectiveDatabase),
        "ProducedWork" => Ok(WorkKind::ProducedWork),
        value => Err(CliError::usage(format!("Unknown work kind {value:?}"))),
    }
}

fn digest(value: &Json, context: &str) -> Result<[u8; 32], CliError> {
    let raw = text(value, context)?;
    if raw.len() != 64 || !raw.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err(CliError::usage(format!("{context} needs 64 lowercase hexadecimal digits")));
    }
    Ok(ContentHash::from_hex(raw).expect("checked hexadecimal").0)
}

fn optional_digest(value: &Json, context: &str) -> Result<Option<[u8; 32]>, CliError> {
    if value == &Json::Null { Ok(None) } else { digest(value, context).map(Some) }
}

fn unsigned(value: &Json, context: &str) -> Result<u64, CliError> {
    u64::try_from(integer(value, context)?)
        .map_err(|_| CliError::usage(format!("{context} must be a nonnegative u64 decimal string")))
}

fn boolean(value: &Json, context: &str) -> Result<bool, CliError> {
    match value {
        Json::Bool(value) => Ok(*value),
        _ => Err(CliError::usage(format!("{context} must be a boolean"))),
    }
}

fn right(value: &Json) -> Result<Right, CliError> {
    if let Json::Str(name) = value {
        return match name.as_str() {
            "Granted" => Ok(Right::Granted),
            "Unknown" => Ok(Right::Unknown),
            _ => Err(CliError::usage("a right string must be Granted or Unknown; other rights require an object")),
        };
    }
    let kind = text(required(value, "kind")?, "right.kind")?;
    match kind {
        "Granted" | "Unknown" => {
            object(value, "right", &["kind"])?;
            Ok(if kind == "Granted" { Right::Granted } else { Right::Unknown })
        }
        "GrantedWith" => {
            object(value, "right", &["kind", "obligations"])?;
            Ok(Right::GrantedWith(obligation_set(required(value, "obligations")?)?))
        }
        "RequiresPermission" => {
            object(value, "right", &["kind", "grant"])?;
            Ok(Right::RequiresPermission { grant: optional_digest(required(value, "grant")?, "grant")? })
        }
        "Denied" => {
            object(value, "right", &["kind", "basis"])?;
            Ok(Right::Denied { basis: text(required(value, "basis")?, "basis")?.to_owned() })
        }
        _ => Err(CliError::usage(format!("Unknown right {kind:?}"))),
    }
}

fn obligation_set(value: &Json) -> Result<BTreeSet<Obligation>, CliError> {
    array(value, "obligations")?.iter().map(obligation).collect()
}

fn obligation(value: &Json) -> Result<Obligation, CliError> {
    let kind = text(required(value, "kind")?, "obligation.kind")?;
    match kind {
        "Attribution" => {
            object(value, "Attribution", &["kind", "notice"])?;
            Ok(Obligation::Attribution { notice: digest(required(value, "notice")?, "notice")? })
        }
        "ShareAlike" => {
            object(value, "ShareAlike", &["kind", "licence", "scope"])?;
            Ok(Obligation::ShareAlike {
                licence: text(required(value, "licence")?, "licence")?.to_owned(),
                scope: work_kind(required(value, "scope")?)?,
            })
        }
        "NonCommercialPurpose" | "NoSharedAdaptation" => {
            object(value, "obligation", &["kind"])?;
            Ok(if kind == "NonCommercialPurpose" {
                Obligation::NonCommercialPurpose
            } else {
                Obligation::NoSharedAdaptation
            })
        }
        "CacheLimit" => {
            object(value, "CacheLimit", &["kind", "max_age_us"])?;
            Ok(Obligation::CacheLimit { max_age_us: unsigned(required(value, "max_age_us")?, "max_age_us")? })
        }
        "KeyHolderOnly" => {
            object(value, "KeyHolderOnly", &["kind", "env"])?;
            Ok(Obligation::KeyHolderOnly { env: text(required(value, "env")?, "env")?.to_owned() })
        }
        "ContractualUse" => {
            object(value, "ContractualUse", &["kind", "contract"])?;
            Ok(Obligation::ContractualUse { contract: digest(required(value, "contract")?, "contract")? })
        }
        "KeepNotice" => {
            object(value, "KeepNotice", &["kind", "text"])?;
            Ok(Obligation::KeepNotice { text: digest(required(value, "text")?, "text")? })
        }
        _ => Err(CliError::usage(format!("Unknown obligation {kind:?}"))),
    }
}

fn inherited(value: &Json) -> Result<InheritedObligation, CliError> {
    object(value, "inherited obligation", &["source", "obligation"])?;
    Ok(InheritedObligation {
        source: source_key(required(value, "source")?)?,
        obligation: obligation(required(value, "obligation")?)?,
    })
}

fn labels(value: Option<&Json>, context: &str) -> Result<BTreeSet<String>, CliError> {
    let Some(value) = value else { return Ok(BTreeSet::new()) };
    array(value, context)?
        .iter()
        .map(|value| {
            let name = text(value, context)?;
            if name.is_empty() || name.len() > 512 || name.trim() != name || name.chars().any(char::is_control) {
                return Err(CliError::usage(format!("{context} needs nonempty trimmed labels without controls")));
            }
            Ok(name.to_owned())
        })
        .collect()
}

fn confidentiality(value: &Json, ids: &BTreeMap<String, SourceId>) -> Result<ConfLabel, CliError> {
    if value == &Json::str("Public") {
        return Ok(ConfLabel::public());
    }
    object(value, "conf", &["tenants", "firms", "cbi_sources", "personal_data", "embargo_until_us"])?;
    let mut result = ConfLabel::public();
    for name in labels(value.get("tenants"), "tenants")? {
        result.compartments.insert(Compartment::Tenant(TenantRef(hash_domain(
            "org.frankenconcrete.source-audit.tenant.v1",
            name.as_bytes(),
        ))));
    }
    for name in labels(value.get("firms"), "firms")? {
        result.compartments.insert(Compartment::Firm(FirmRef(hash_domain(
            "org.frankenconcrete.source-audit.firm.v1",
            name.as_bytes(),
        ))));
    }
    for name in labels(value.get("cbi_sources"), "cbi_sources")? {
        let source = *ids.get(&name).ok_or_else(|| CliError::usage(format!("Unknown CBI source {name:?}")))?;
        result.restrictions.insert(RestrictionTag::Cbi { source });
    }
    if let Some(flag) = value.get("personal_data")
        && boolean(flag, "personal_data")?
    {
        result.restrictions.insert(RestrictionTag::PersonalData);
    }
    if let Some(until) = value.get("embargo_until_us")
        && until != &Json::Null
    {
        let micros = i64::try_from(integer(until, "embargo_until_us")?)
            .map_err(|_| CliError::usage("embargo_until_us exceeds i64"))?;
        result.restrictions.insert(RestrictionTag::Embargo { until: ConcreteTime::from_micros(micros) });
    }
    Ok(result)
}

fn use_request(value: &Json, ids: &BTreeMap<String, SourceId>) -> Result<UseRequest, CliError> {
    object(
        value,
        "request",
        &[
            "operation",
            "purpose",
            "destination",
            "output_licence",
            "notice",
            "grants",
            "cache_age_us",
            "available_credentials",
            "accepted_contracts",
            "shared_adaptation",
        ],
    )?;
    let mut request = UseRequest::new(operation(text(required(value, "operation")?, "operation")?)?);
    request.purpose = match text(required(value, "purpose")?, "purpose")? {
        "NonCommercial" => Purpose::NonCommercial,
        "Commercial" => Purpose::Commercial,
        value => return Err(CliError::usage(format!("Unknown purpose {value:?}"))),
    };
    request.destination = confidentiality(required(value, "destination")?, ids)?;
    if let Some(licence) = value.get("output_licence")
        && licence != &Json::Null
    {
        request.output_licence = Some(text(licence, "output_licence")?.to_owned());
    }
    if let Some(notice) = value.get("notice") {
        request.notice = array(notice, "notice")?.iter().map(inherited).collect::<Result<_, _>>()?;
    }
    if let Some(grants) = value.get("grants") {
        for grant in array(grants, "grants")? {
            object(grant, "grant", &["reference", "source", "operation", "terms_sha256", "waived_obligations"])?;
            request.grants.push(PermissionGrant {
                reference: digest(required(grant, "reference")?, "reference")?,
                source: source_key(required(grant, "source")?)?,
                operation: operation(text(required(grant, "operation")?, "operation")?)?,
                terms_sha256: digest(required(grant, "terms_sha256")?, "terms_sha256")?,
                waived_obligations: obligation_set(required(grant, "waived_obligations")?)?,
            });
        }
    }
    if let Some(age) = value.get("cache_age_us")
        && age != &Json::Null
    {
        request.cache_age_us = Some(unsigned(age, "cache_age_us")?);
    }
    request.available_credentials = labels(value.get("available_credentials"), "available_credentials")?;
    if let Some(contracts) = value.get("accepted_contracts") {
        request.accepted_contracts = array(contracts, "accepted_contracts")?
            .iter()
            .map(|value| digest(value, "accepted_contracts"))
            .collect::<Result<_, _>>()?;
    }
    if let Some(shared) = value.get("shared_adaptation") {
        request.shared_adaptation = boolean(shared, "shared_adaptation")?;
    }
    Ok(request)
}

fn hex(bytes: &[u8; 32]) -> Json {
    Json::str(&ContentHash(*bytes).to_hex())
}

fn effective(right: &EffectiveRight) -> Json {
    Json::obj(vec![
        ("kind", Json::str(right.kind.as_str())),
        ("denied_sources", Json::Arr(right.denied.iter().map(|s| Json::str(s.as_str())).collect())),
        ("unknown_sources", Json::Arr(right.unknown.iter().map(|s| Json::str(s.as_str())).collect())),
        (
            "permissions",
            Json::Arr(
                right
                    .permissions
                    .iter()
                    .map(|p| {
                        Json::obj(vec![
                            ("source", Json::str(p.source.as_str())),
                            ("operation", Json::str(p.operation.as_str())),
                            ("grant", p.grant.as_ref().map_or(Json::Null, hex)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

fn inherited_json(value: &InheritedObligation) -> Json {
    Json::obj(vec![("source", Json::str(value.source.as_str())), ("obligation", obligation_json(&value.obligation))])
}

fn obligation_json(value: &Obligation) -> Json {
    match value {
        Obligation::Attribution { notice } => {
            Json::obj(vec![("kind", Json::str("Attribution")), ("notice", hex(notice))])
        }
        Obligation::ShareAlike { licence, scope } => Json::obj(vec![
            ("kind", Json::str("ShareAlike")),
            ("licence", Json::str(licence)),
            ("scope", Json::str(scope.as_str())),
        ]),
        Obligation::NonCommercialPurpose => Json::obj(vec![("kind", Json::str("NonCommercialPurpose"))]),
        Obligation::NoSharedAdaptation => Json::obj(vec![("kind", Json::str("NoSharedAdaptation"))]),
        Obligation::CacheLimit { max_age_us } => {
            Json::obj(vec![("kind", Json::str("CacheLimit")), ("max_age_us", Json::str(&max_age_us.to_string()))])
        }
        Obligation::KeyHolderOnly { env } => {
            Json::obj(vec![("kind", Json::str("KeyHolderOnly")), ("env", Json::str(env))])
        }
        Obligation::ContractualUse { contract } => {
            Json::obj(vec![("kind", Json::str("ContractualUse")), ("contract", hex(contract))])
        }
        Obligation::KeepNotice { text } => Json::obj(vec![("kind", Json::str("KeepNotice")), ("text", hex(text))]),
    }
}
