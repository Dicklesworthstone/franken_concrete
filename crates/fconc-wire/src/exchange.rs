//! Suite exchange codec and schema conformance (`FMT-SUITE-1`, `GATE-WIRE-LOSSLESS-01`, `GATE-SUITE-CONF-01`; P5A §35.10).
//!
//! Exact integers cross JSON boundaries solely as canonical base-10 strings (`ExactInt`), never as JSON numbers.
//! Suite schemas declare semantic versions, compatibility classes, digests, and are strictly runtime-free
//! (no `Cx`, region, scheduler, or handle types — code 513) and `MassLb`-free (code 569).

use crate::Json;
use crate::decode::{WireDecodeError, parse_exact_i128, parse_strict_json};
use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::wire::format_exact;

/// An exact signed 128-bit integer that crosses JSON only as a canonical decimal string (ADR-UNIT-14 / ADR-SURF-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExactInt(pub i128);

impl ExactInt {
    /// Encodes as a canonical decimal JSON string.
    #[must_use]
    pub fn to_json(self) -> Json {
        Json::Str(format_exact(self.0))
    }

    /// Decodes from a canonical decimal JSON string; refuses JSON numbers, `-0`, `+`, whitespace, leading zeros, or
    /// duplicate keys with code 175, and values outside `i128` with code 172.
    pub fn from_json(value: &Json, field: &str) -> Result<Self, WireDecodeError> {
        parse_exact_i128(value, field).map(Self)
    }

    /// Encodes as a standalone JSON string payload.
    #[must_use]
    pub fn encode_json(self) -> String {
        self.to_json().encode()
    }

    /// Decodes from a standalone JSON value string.
    pub fn decode_json(raw: &str, field: &str) -> Result<Self, WireDecodeError> {
        let parsed = parse_strict_json(raw)?;
        Self::from_json(&parsed, field)
    }
}

/// Compatibility classification required on every suite schema (`FMT-SUITE-1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Compat {
    /// Backward-compatible addition.
    Backward,
    /// Forward-compatible evolution.
    Forward,
    /// Both backward and forward compatible.
    Full,
    /// Breaking change requiring an explicit migration reference.
    Breaking,
}

impl Compat {
    /// Canonical wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Backward => "Backward",
            Self::Forward => "Forward",
            Self::Full => "Full",
            Self::Breaking => "Breaking",
        }
    }

    /// Parses a wire compatibility string.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Backward" => Some(Self::Backward),
            "Forward" => Some(Self::Forward),
            "Full" => Some(Self::Full),
            "Breaking" => Some(Self::Breaking),
            _ => None,
        }
    }
}

/// A declared field in a `SuiteSchema` (`FMT-SUITE-1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaField {
    /// Wire field name.
    pub name: String,
    /// Declared type token (e.g., `Mass`, `ExactInt`, `ConcreteTime`, `Ratio`, `String`).
    pub ty: String,
}

/// One registered suite exchange schema (`FMT-SUITE-1`, P5A §35.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteSchema {
    /// Concept identifier (e.g., `AggCustodyReceipt`, `FMT-ENV-1`, `QuadStamp`).
    pub concept: String,
    /// Semantic version (`major.minor.patch`).
    pub version: String,
    /// Declared compatibility class (`None` refuses code 575).
    pub compat: Option<Compat>,
    /// Required when `compat == Some(Compat::Breaking)`.
    pub migration: Option<String>,
    /// Ordered field specifications.
    pub fields: Vec<SchemaField>,
    /// Whether the schema claims to be runtime-free.
    pub runtime_free: bool,
}

/// Runtime/handle tokens forbidden in any suite schema (`INV-SUB-4`, code 513, `FX-SUITE-CONF-03`).
const FORBIDDEN_RUNTIME_TOKENS: [&str; 6] = [
    "Cx",
    "RegionId",
    "Scope",
    "Scheduler",
    "RuntimeHandle",
    "asupersync",
];

/// Retired mass representation tokens forbidden in any suite schema (code 569, `FX-SUITE-CONF-02`, case-insensitive).
const FORBIDDEN_MASS_TOKENS: [&str; 2] = ["masslb", "mass_lb"];

fn is_valid_semver(v: &str) -> bool {
    let mut parts = v.split('.');
    let Some(major) = parts.next() else { return false };
    let Some(minor) = parts.next() else { return false };
    let Some(patch) = parts.next() else { return false };
    if parts.next().is_some() {
        return false;
    }
    [major, minor, patch]
        .iter()
        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && (p.len() == 1 || !p.starts_with('0')))
}

impl SuiteSchema {
    /// Validates a suite schema against `GATE-SUITE-CONF-01` rules (`FX-SUITE-CONF-01..03`).
    pub fn validate(&self) -> Result<ContentHash, WireDecodeError> {
        if self.concept.trim().is_empty() || !is_valid_semver(&self.version) {
            return Err(WireDecodeError::verification(format!(
                "suite schema concept must be non-empty and version must be canonical major.minor.patch, got {}@{}",
                self.concept, self.version
            )));
        }
        let compat = self.compat.ok_or_else(|| {
            WireDecodeError::refused(
                RefusalCode::SchemaCompatUndeclared,
                format!("schema {}@{} has no declared compatibility class", self.concept, self.version),
            )
        })?;
        if compat == Compat::Breaking && self.migration.as_deref().is_none_or(str::is_empty) {
            return Err(WireDecodeError::refused(
                RefusalCode::SchemaCompatUndeclared,
                format!("breaking schema {}@{} requires an explicit migration reference", self.concept, self.version),
            ));
        }
        if !self.runtime_free {
            return Err(WireDecodeError::refused(
                RefusalCode::CxOutsideRuntime,
                format!("schema {}@{} is not marked runtime_free", self.concept, self.version),
            ));
        }
        let mut seen_fields = std::collections::BTreeSet::new();
        for field in &self.fields {
            if field.name.trim().is_empty() || field.ty.trim().is_empty() {
                return Err(WireDecodeError::verification(format!(
                    "schema {} field name and type must be non-empty",
                    self.concept
                )));
            }
            if !seen_fields.insert(field.name.as_str()) {
                return Err(WireDecodeError::verification(format!(
                    "schema {} declares duplicate field {:?}",
                    self.concept, field.name
                )));
            }
            let lower_ty = field.ty.to_ascii_lowercase();
            let lower_name = field.name.to_ascii_lowercase();
            if FORBIDDEN_MASS_TOKENS.iter().any(|tok| lower_ty.contains(tok) || lower_name.contains(tok)) {
                return Err(WireDecodeError::refused(
                    RefusalCode::RetiredMassRepresentation,
                    format!("schema {} field `{}: {}` uses retired MassLb representation", self.concept, field.name, field.ty),
                ));
            }
            if FORBIDDEN_RUNTIME_TOKENS.iter().any(|tok| contains_type_token(&field.ty, tok)) {
                return Err(WireDecodeError::refused(
                    RefusalCode::CxOutsideRuntime,
                    format!("schema {} field `{}: {}` references runtime type outside fconc-runtime", self.concept, field.name, field.ty),
                ));
            }
        }
        Ok(self.digest())
    }

    /// Strictly decodes a `SuiteSchema` from canonical JSON.
    pub fn decode_json(raw: &str) -> Result<Self, WireDecodeError> {
        let parsed = parse_strict_json(raw)?;
        let Json::Obj(pairs) = &parsed else {
            return Err(WireDecodeError::verification("SuiteSchema must be a JSON object"));
        };
        const KEYS: [&str; 6] = ["concept", "version", "compat", "migration", "runtime_free", "fields"];
        for (k, _) in pairs {
            if !KEYS.contains(&k.as_str()) {
                return Err(WireDecodeError::verification(format!("SuiteSchema: unexpected key {k:?}")));
            }
        }
        let req_str = |key: &str| match parsed.get(key) {
            Some(Json::Str(s)) => Ok(s.clone()),
            _ => Err(WireDecodeError::verification(format!("SuiteSchema: missing string {key:?}"))),
        };
        let concept = req_str("concept")?;
        let version = req_str("version")?;
        let compat = match parsed.get("compat") {
            Some(Json::Null) => None,
            Some(Json::Str(s)) => Some(
                Compat::parse(s)
                    .ok_or_else(|| WireDecodeError::verification(format!("SuiteSchema: unknown compat {s:?}")))?,
            ),
            _ => return Err(WireDecodeError::verification("SuiteSchema: missing compat")),
        };
        let migration = match parsed.get("migration") {
            Some(Json::Null) => None,
            Some(Json::Str(s)) => Some(s.clone()),
            _ => return Err(WireDecodeError::verification("SuiteSchema: missing migration")),
        };
        let runtime_free = match parsed.get("runtime_free") {
            Some(Json::Bool(b)) => *b,
            _ => return Err(WireDecodeError::verification("SuiteSchema: missing boolean runtime_free")),
        };
        let Json::Arr(raw_fields) = parsed
            .get("fields")
            .ok_or_else(|| WireDecodeError::verification("SuiteSchema: missing fields array"))?
        else {
            return Err(WireDecodeError::verification("SuiteSchema.fields must be an array"));
        };
        let mut fields = Vec::with_capacity(raw_fields.len());
        for (idx, item) in raw_fields.iter().enumerate() {
            let Json::Obj(fpairs) = item else {
                return Err(WireDecodeError::verification(format!(
                    "SuiteSchema.fields[{idx}] must be a JSON object"
                )));
            };
            if fpairs.len() != 2 || fpairs.iter().any(|(k, _)| !matches!(k.as_str(), "name" | "type")) {
                return Err(WireDecodeError::verification(format!(
                    "SuiteSchema.fields[{idx}] must contain only \"name\" and \"type\""
                )));
            }
            let (Some(Json::Str(name)), Some(Json::Str(ty))) = (item.get("name"), item.get("type")) else {
                return Err(WireDecodeError::verification(format!(
                    "SuiteSchema.fields[{idx}] requires string name and type"
                )));
            };
            fields.push(SchemaField { name: name.clone(), ty: ty.clone() });
        }
        Ok(Self { concept, version, compat, migration, fields, runtime_free })
    }

    /// Canonical JSON projection of the schema (deterministic, byte-identical across platforms).
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("concept", Json::str(&self.concept)),
            ("version", Json::str(&self.version)),
            ("compat", self.compat.map_or(Json::Null, |c| Json::str(c.as_str()))),
            ("migration", self.migration.as_deref().map_or(Json::Null, Json::str)),
            ("runtime_free", Json::Bool(self.runtime_free)),
            (
                "fields",
                Json::Arr(
                    self.fields
                        .iter()
                        .map(|f| Json::obj(vec![("name", Json::str(&f.name)), ("type", Json::str(&f.ty))]))
                        .collect(),
                ),
            ),
        ])
    }

    /// BLAKE3 digest of the canonical schema JSON bytes.
    #[must_use]
    pub fn digest(&self) -> ContentHash {
        hash_bytes(self.to_json().encode().as_bytes())
    }
}

fn contains_type_token(ty: &str, token: &str) -> bool {
    ty.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|part| part == token)
}

/// The `FX-WIRE-INT-01` + `FX-WIRE-MCP-01` lossless integer test vectors (P2 §8.3; P5A §35.10).
pub const FX_WIRE_MCP_01_VALUES: [(&str, i128); 8] = [
    ("js_max_safe_plus_1", 9_007_199_254_740_993),
    ("u64_max_plus_1", 18_446_744_073_709_551_616),
    ("i128_min", i128::MIN),
    ("i128_max", i128::MAX),
    ("neg_one_ug", -1),
    ("one_short_ton_ug", 907_184_740_000),
    ("billion_short_tons_ug", 907_184_740_000_000_000_000),
    ("neg_billion_short_tons_ug", -907_184_740_000_000_000_000),
];

/// The `FX-WIRE-MCP-02` forbidden exact-integer encodings; every entry must refuse code 175.
pub const FX_WIRE_MCP_02_BAD_STRINGS: [&str; 6] = ["+1", "1e3", " 1", "-0", "007", "1.0"];

/// Builds the canonical `FX-WIRE-MCP-01` lossless payload object for CLI/JS round-trip verification.
#[must_use]
pub fn fx_wire_mcp_01_payload() -> Json {
    Json::obj(
        FX_WIRE_MCP_01_VALUES
            .iter()
            .map(|(name, val)| (*name, ExactInt(*val).to_json()))
            .collect(),
    )
}

/// Verifies a decoded `FX-WIRE-MCP-01` payload (after crossing an external hop such as JavaScript `JSON.parse`/`stringify`).
pub fn verify_fx_wire_mcp_01_payload(raw_json: &str) -> Result<(), WireDecodeError> {
    let parsed = parse_strict_json(raw_json)?;
    let Json::Obj(pairs) = &parsed else {
        return Err(WireDecodeError::verification("FX-WIRE-MCP-01 payload must be a JSON object"));
    };
    if pairs.len() != FX_WIRE_MCP_01_VALUES.len() {
        return Err(WireDecodeError::verification("FX-WIRE-MCP-01 field count mismatch"));
    }
    for ((k, v), (want_k, want_v)) in pairs.iter().zip(FX_WIRE_MCP_01_VALUES.iter()) {
        if k != want_k {
            return Err(WireDecodeError::verification(format!("expected key {want_k:?}, got {k:?}")));
        }
        let decoded = ExactInt::from_json(v, k)?;
        if decoded.0 != *want_v {
            return Err(WireDecodeError::refused(
                RefusalCode::NonCanonicalExactInteger,
                format!("key {k}: expected {want_v}, got {}", decoded.0),
            ));
        }
    }
    Ok(())
}

/// Canonical M0 suite schemas for `FX-SUITE-CONF-01` (FC side).
#[must_use]
pub fn m0_suite_schemas() -> Vec<SuiteSchema> {
    vec![
        SuiteSchema {
            concept: "AggCustodyReceipt".to_owned(),
            version: "1.0.0".to_owned(),
            compat: Some(Compat::Full),
            migration: None,
            runtime_free: true,
            fields: vec![
                SchemaField { name: "receipt_id".to_owned(), ty: "String".to_owned() },
                SchemaField { name: "mass_ug".to_owned(), ty: "ExactInt".to_owned() },
                SchemaField { name: "source_unit".to_owned(), ty: "TonUnit".to_owned() },
                SchemaField { name: "occurred_at_us".to_owned(), ty: "ExactInt".to_owned() },
            ],
        },
        SuiteSchema {
            concept: "ClaimWithUncertainty".to_owned(),
            version: "1.0.0".to_owned(),
            compat: Some(Compat::Backward),
            migration: None,
            runtime_free: true,
            fields: vec![
                SchemaField { name: "claim_id".to_owned(), ty: "ClaimId".to_owned() },
                SchemaField { name: "weakest_class".to_owned(), ty: "EvidenceClassKind".to_owned() },
                SchemaField { name: "threshold_q".to_owned(), ty: "ExactInt".to_owned() },
            ],
        },
        SuiteSchema {
            concept: "LicenceObligationSet".to_owned(),
            version: "1.0.0".to_owned(),
            compat: Some(Compat::Full),
            migration: None,
            runtime_free: true,
            fields: vec![
                SchemaField { name: "source_id".to_owned(), ty: "String".to_owned() },
                SchemaField { name: "cite_publisher".to_owned(), ty: "bool".to_owned() },
                SchemaField { name: "redistribute_allowed".to_owned(), ty: "bool".to_owned() },
            ],
        },
        SuiteSchema {
            concept: "VerificationEnvelope".to_owned(),
            version: "1.1.0".to_owned(),
            compat: Some(Compat::Full),
            migration: None,
            runtime_free: true,
            fields: vec![
                SchemaField { name: "v".to_owned(), ty: "u8".to_owned() },
                SchemaField { name: "exit".to_owned(), ty: "u8".to_owned() },
                SchemaField { name: "as_of".to_owned(), ty: "ExactInt".to_owned() },
            ],
        },
        SuiteSchema {
            concept: "QuadStamp".to_owned(),
            version: "1.0.0".to_owned(),
            compat: Some(Compat::Full),
            migration: None,
            runtime_free: true,
            fields: vec![
                SchemaField { name: "valid_period".to_owned(), ty: "String".to_owned() },
                SchemaField { name: "published_at_us".to_owned(), ty: "ExactInt".to_owned() },
                SchemaField { name: "refreshed_at_us".to_owned(), ty: "ExactInt".to_owned() },
                SchemaField { name: "recorded_at_us".to_owned(), ty: "ExactInt".to_owned() },
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx_wire_mcp_01_and_02_lossless_and_refusals() {
        let encoded = fx_wire_mcp_01_payload().encode();
        verify_fx_wire_mcp_01_payload(&encoded).expect("FX-WIRE-MCP-01 must round-trip cleanly");

        // Negative control: 2^53 + 1 sent as a JSON number refuses 175.
        let bad_num = encoded.replace("\"9007199254740993\"", "9007199254740993");
        let err = verify_fx_wire_mcp_01_payload(&bad_num).unwrap_err();
        assert_eq!(err.refusal, Some(RefusalCode::NonCanonicalExactInteger));
        assert_eq!(err.exit, 3);

        // FX-WIRE-MCP-02: bad string encodings all refuse 175.
        for bad in FX_WIRE_MCP_02_BAD_STRINGS {
            let err = ExactInt::from_json(&Json::str(bad), "test").unwrap_err();
            assert_eq!(err.refusal, Some(RefusalCode::NonCanonicalExactInteger), "case {bad:?}");
            assert_eq!(err.exit, 3);
        }

        // Duplicate key at depth 3 refuses 175.
        let dup3 = r#"{"a":{"b":{"c":"1","c":"2"}}}"#;
        let err = parse_strict_json(dup3).unwrap_err();
        assert_eq!(err.refusal, Some(RefusalCode::NonCanonicalExactInteger));
        assert_eq!(err.exit, 3);
    }

    #[test]
    fn fx_suite_conf_01_02_03() {
        for schema in m0_suite_schemas() {
            let digest = schema.validate().expect("M0 suite schema must validate");
            assert_eq!(digest, schema.digest());
        }

        // FX-SUITE-CONF-02a: MassLb fails with 569.
        let mass_lb = SuiteSchema {
            concept: "BadSeam".to_owned(),
            version: "1.0.0".to_owned(),
            compat: Some(Compat::Full),
            migration: None,
            runtime_free: true,
            fields: vec![SchemaField { name: "weight".to_owned(), ty: "MassLb".to_owned() }],
        };
        assert_eq!(mass_lb.validate().unwrap_err().refusal, Some(RefusalCode::RetiredMassRepresentation));

        // FX-SUITE-CONF-02b: missing compat fails with 575.
        let no_compat = SuiteSchema {
            concept: "NoCompat".to_owned(),
            version: "1.0.0".to_owned(),
            compat: None,
            migration: None,
            runtime_free: true,
            fields: vec![],
        };
        assert_eq!(no_compat.validate().unwrap_err().refusal, Some(RefusalCode::SchemaCompatUndeclared));

        // FX-SUITE-CONF-03: Cx in schema fails with 513.
        let has_cx = SuiteSchema {
            concept: "LeakySchema".to_owned(),
            version: "1.0.0".to_owned(),
            compat: Some(Compat::Full),
            migration: None,
            runtime_free: true,
            fields: vec![SchemaField { name: "ctx".to_owned(), ty: "Option<Cx>".to_owned() }],
        };
        assert_eq!(has_cx.validate().unwrap_err().refusal, Some(RefusalCode::CxOutsideRuntime));
    }
}
