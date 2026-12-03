//! DSR release/qualification receipt binding and `FMT-PROV-1` provenance verification
//! (`GATE-REL-DSR-01` parts c/d/e, `GATE-PROV-01`, `ADR-SUB-10`, `ADR-SUB-13`).

use crate::VerifyError;
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::decode::parse_strict_json;
use std::collections::BTreeSet;

/// Actor class recorded in `FMT-PROV-1` (`ADR-SUB-10`). Purely descriptive; never gates admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AgentClass {
    /// AI coding or evaluation agent.
    Agent,
    /// Human operator or reviewer.
    Human,
    /// Scripted deterministic baseline.
    ScriptedBaseline,
    /// Provenance not declared by the caller.
    Undeclared,
}

impl AgentClass {
    /// Canonical wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "Agent",
            Self::Human => "Human",
            Self::ScriptedBaseline => "ScriptedBaseline",
            Self::Undeclared => "Undeclared",
        }
    }

    /// Parses canonical wire name.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Agent" => Some(Self::Agent),
            "Human" => Some(Self::Human),
            "ScriptedBaseline" => Some(Self::ScriptedBaseline),
            "Undeclared" => Some(Self::Undeclared),
            _ => None,
        }
    }
}

/// Descriptive provenance record (`FMT-PROV-1`, P5A §30.7).
///
/// Recorded on receipts so outcomes compare across families and versions. Admission, scoring, and release
/// verification MUST NEVER branch on `provider`, `model`, or `class` (`ADR-SUB-10`, `GATE-PROV-01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentProvenance {
    /// Actor class.
    pub class: AgentClass,
    /// Optional provider string (e.g., `"anthropic"`, `"openai"`, `"google"`).
    pub provider: Option<String>,
    /// Optional model identifier.
    pub model: Option<String>,
    /// Optional session or commit correlation id.
    pub session_id: Option<String>,
}

impl AgentProvenance {
    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("class", Json::str(self.class.as_str())),
            ("provider", self.provider.as_deref().map_or(Json::Null, Json::str)),
            ("model", self.model.as_deref().map_or(Json::Null, Json::str)),
            ("session_id", self.session_id.as_deref().map_or(Json::Null, Json::str)),
        ])
    }

    /// Structural decode only (never inspects values for gating); rejects unknown keys.
    pub fn from_json(value: &Json, path: &str) -> Result<Self, VerifyError> {
        let Json::Obj(pairs) = value else {
            return Err(VerifyError::failed(format!("{path}: expected AgentProvenance object")));
        };
        const PROV_KEYS: [&str; 4] = ["class", "provider", "model", "session_id"];
        for (k, _) in pairs {
            if !PROV_KEYS.contains(&k.as_str()) {
                return Err(VerifyError::failed(format!("{path}: unexpected key {k:?}")));
            }
        }
        let class_s = match value.get("class") {
            Some(Json::Str(s)) => s.as_str(),
            _ => return Err(VerifyError::failed(format!("{path}.class: expected string"))),
        };
        let class = AgentClass::parse(class_s)
            .ok_or_else(|| VerifyError::failed(format!("{path}.class: unknown AgentClass {class_s:?}")))?;
        let opt_str = |key: &str| -> Result<Option<String>, VerifyError> {
            match value.get(key) {
                Some(Json::Null) | None => Ok(None),
                Some(Json::Str(s)) => Ok(Some(s.clone())),
                _ => Err(VerifyError::failed(format!("{path}.{key}: expected string or null"))),
            }
        };
        Ok(Self {
            class,
            provider: opt_str("provider")?,
            model: opt_str("model")?,
            session_id: opt_str("session_id")?,
        })
    }
}

/// Qualification receipt produced for a commit before release (`GATE-REL-DSR-01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualificationReceipt {
    /// Git commit SHA (hex).
    pub source_commit: String,
    /// Pinned toolchain digest (hex).
    pub toolchain_hash: ContentHash,
    /// Production closure digest (hex).
    pub closure_digest: ContentHash,
    /// Numeric profile digest (hex).
    pub numeric_profile_digest: ContentHash,
    /// Gates that produced passing DSR required-check receipts.
    pub passed_gates: BTreeSet<String>,
    /// Runner provenance (descriptive only).
    pub runner: AgentProvenance,
    /// Author provenances (descriptive only).
    pub authors: Vec<AgentProvenance>,
}

/// Release receipt produced by DSR for one built artifact (`GATE-REL-DSR-01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseReceipt {
    /// Git commit SHA (must equal qualification receipt).
    pub source_commit: String,
    /// Pinned toolchain digest (must equal qualification receipt; swap refuses 528).
    pub toolchain_hash: ContentHash,
    /// Production closure digest (must equal qualification receipt; swap refuses 528).
    pub closure_digest: ContentHash,
    /// Numeric profile digest (must equal qualification receipt; swap refuses 528).
    pub numeric_profile_digest: ContentHash,
    /// Released artifact SHA-256 hex digest.
    pub artifact_sha256: String,
    /// Runner provenance (descriptive only).
    pub runner: AgentProvenance,
    /// Author provenances (descriptive only).
    pub authors: Vec<AgentProvenance>,
}

fn require_hex64(value: Option<&Json>, field: &str) -> Result<ContentHash, VerifyError> {
    match value {
        Some(Json::Str(s)) => ContentHash::from_hex(s)
            .ok_or_else(|| VerifyError::failed(format!("{field}: expected 64-char hex digest"))),
        _ => Err(VerifyError::failed(format!("{field}: expected hex digest string"))),
    }
}

fn require_sha256_hex(value: Option<&Json>, field: &str) -> Result<String, VerifyError> {
    match value {
        Some(Json::Str(s))
            if s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) =>
        {
            Ok(s.clone())
        }
        _ => Err(VerifyError::failed(format!("{field}: expected 64-char lowercase hex SHA-256"))),
    }
}

fn require_commit_hex(value: Option<&Json>, field: &str) -> Result<String, VerifyError> {
    match value {
        Some(Json::Str(s))
            if (7..=40).contains(&s.len())
                && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) =>
        {
            Ok(s.clone())
        }
        _ => Err(VerifyError::failed(format!("{field}: expected 7..=40 lowercase hex commit SHA"))),
    }
}

fn check_allowed_obj_keys(parsed: &Json, allowed: &[&str], label: &str) -> Result<(), VerifyError> {
    let Json::Obj(pairs) = parsed else {
        return Err(VerifyError::failed(format!("{label} must be a JSON object")));
    };
    for (k, _) in pairs {
        if !allowed.contains(&k.as_str()) {
            return Err(VerifyError::failed(format!("{label}: unexpected key {k:?}")));
        }
    }
    Ok(())
}

fn parse_authors(value: Option<&Json>, field: &str) -> Result<Vec<AgentProvenance>, VerifyError> {
    let Some(Json::Arr(items)) = value else {
        return Err(VerifyError::failed(format!("{field}: expected authors array")));
    };
    let mut out = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        out.push(AgentProvenance::from_json(item, &format!("{field}[{i}]"))?);
    }
    Ok(out)
}

impl QualificationReceipt {
    /// Encodes as canonical JSON.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("source_commit", Json::str(&self.source_commit)),
            ("toolchain_hash", Json::str(&self.toolchain_hash.to_hex())),
            ("closure_digest", Json::str(&self.closure_digest.to_hex())),
            ("numeric_profile_digest", Json::str(&self.numeric_profile_digest.to_hex())),
            ("passed_gates", Json::Arr(self.passed_gates.iter().map(|g| Json::str(g)).collect())),
            ("runner", self.runner.to_json()),
            ("authors", Json::Arr(self.authors.iter().map(AgentProvenance::to_json).collect())),
        ])
    }

    /// Strictly decodes from JSON text.
    pub fn decode_json(raw: &str) -> Result<Self, VerifyError> {
        let parsed = parse_strict_json(raw)?;
        check_allowed_obj_keys(
            &parsed,
            &[
                "source_commit",
                "toolchain_hash",
                "closure_digest",
                "numeric_profile_digest",
                "passed_gates",
                "runner",
                "authors",
            ],
            "QualificationReceipt",
        )?;
        let passed_gates = match parsed.get("passed_gates") {
            Some(Json::Arr(items)) => {
                let mut set = BTreeSet::new();
                for item in items {
                    match item {
                        Json::Str(s) if !s.is_empty() => {
                            set.insert(s.clone());
                        }
                        _ => return Err(VerifyError::failed("passed_gates entries must be non-empty strings")),
                    }
                }
                set
            }
            _ => return Err(VerifyError::failed("missing passed_gates array")),
        };
        Ok(Self {
            source_commit: require_commit_hex(parsed.get("source_commit"), "source_commit")?,
            toolchain_hash: require_hex64(parsed.get("toolchain_hash"), "toolchain_hash")?,
            closure_digest: require_hex64(parsed.get("closure_digest"), "closure_digest")?,
            numeric_profile_digest: require_hex64(parsed.get("numeric_profile_digest"), "numeric_profile_digest")?,
            passed_gates,
            runner: AgentProvenance::from_json(
                parsed.get("runner").ok_or_else(|| VerifyError::failed("missing runner provenance"))?,
                "runner",
            )?,
            authors: parse_authors(parsed.get("authors"), "authors")?,
        })
    }
}

impl ReleaseReceipt {
    /// Encodes as canonical JSON.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("source_commit", Json::str(&self.source_commit)),
            ("toolchain_hash", Json::str(&self.toolchain_hash.to_hex())),
            ("closure_digest", Json::str(&self.closure_digest.to_hex())),
            ("numeric_profile_digest", Json::str(&self.numeric_profile_digest.to_hex())),
            ("artifact_sha256", Json::str(&self.artifact_sha256)),
            ("runner", self.runner.to_json()),
            ("authors", Json::Arr(self.authors.iter().map(AgentProvenance::to_json).collect())),
        ])
    }

    /// Strictly decodes from JSON text.
    pub fn decode_json(raw: &str) -> Result<Self, VerifyError> {
        let parsed = parse_strict_json(raw)?;
        check_allowed_obj_keys(
            &parsed,
            &[
                "source_commit",
                "toolchain_hash",
                "closure_digest",
                "numeric_profile_digest",
                "artifact_sha256",
                "runner",
                "authors",
            ],
            "ReleaseReceipt",
        )?;
        Ok(Self {
            source_commit: require_commit_hex(parsed.get("source_commit"), "source_commit")?,
            toolchain_hash: require_hex64(parsed.get("toolchain_hash"), "toolchain_hash")?,
            closure_digest: require_hex64(parsed.get("closure_digest"), "closure_digest")?,
            numeric_profile_digest: require_hex64(parsed.get("numeric_profile_digest"), "numeric_profile_digest")?,
            artifact_sha256: require_sha256_hex(parsed.get("artifact_sha256"), "artifact_sha256")?,
            runner: AgentProvenance::from_json(
                parsed.get("runner").ok_or_else(|| VerifyError::failed("missing runner provenance"))?,
                "runner",
            )?,
            authors: parse_authors(parsed.get("authors"), "authors")?,
        })
    }
}

/// Verifies qualification-to-release binding, required checks, and revocations (`GATE-REL-DSR-01` c/d/e).
///
/// Deliberately does NOT inspect `runner` or `authors` provenance values (`ADR-SUB-10`, `GATE-PROV-01`).
pub fn verify_release_binding(
    qual: &QualificationReceipt,
    rel: &ReleaseReceipt,
    required_checks: &[&str],
    revoked_artifact_sha256s: &BTreeSet<String>,
) -> Result<(), VerifyError> {
    if revoked_artifact_sha256s.contains(&rel.artifact_sha256) {
        return Err(VerifyError::refused(
            RefusalCode::WorkflowOrForeignRelease,
            format!("release artifact {} is revoked in releases.toml", rel.artifact_sha256),
        ));
    }
    let missing: Vec<&str> = required_checks
        .iter()
        .copied()
        .filter(|gate| !qual.passed_gates.contains(*gate))
        .collect();
    if !missing.is_empty() {
        return Err(VerifyError::refused(
            RefusalCode::RequiredCheckMissing,
            format!("missing required foundational checks in qualification receipt: {}", missing.join(", ")),
        ));
    }
    if qual.source_commit != rel.source_commit
        || qual.toolchain_hash != rel.toolchain_hash
        || qual.closure_digest != rel.closure_digest
        || qual.numeric_profile_digest != rel.numeric_profile_digest
    {
        return Err(VerifyError::refused(
            RefusalCode::ReleaseBindingMismatch,
            "qualification and release receipts bind different source_commit, toolchain_hash, closure_digest, or numeric_profile_digest",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fconc_core::blake3::hash_bytes;

    fn sample_receipts() -> (QualificationReceipt, ReleaseReceipt) {
        let tc = hash_bytes(b"rustc-1.95.0");
        let cl = hash_bytes(b"closure-v1");
        let np = hash_bytes(b"numprof-v1");
        let runner = AgentProvenance {
            class: AgentClass::Agent,
            provider: Some("anthropic".to_owned()),
            model: Some("claude-opus".to_owned()),
            session_id: Some("sess-1".to_owned()),
        };
        let author = AgentProvenance {
            class: AgentClass::Agent,
            provider: Some("google".to_owned()),
            model: Some("gemini".to_owned()),
            session_id: Some("sess-2".to_owned()),
        };
        let qual = QualificationReceipt {
            source_commit: "1150df1".to_owned(),
            toolchain_hash: tc,
            closure_digest: cl,
            numeric_profile_digest: np,
            passed_gates: ["GATE-CORE-01", "GATE-ENV-01", "GATE-WIRE-LOSSLESS-01"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            runner: runner.clone(),
            authors: vec![author.clone()],
        };
        let rel = ReleaseReceipt {
            source_commit: "1150df1".to_owned(),
            toolchain_hash: tc,
            closure_digest: cl,
            numeric_profile_digest: np,
            artifact_sha256: "deadbeef".repeat(8),
            runner,
            authors: vec![author],
        };
        (qual, rel)
    }

    #[test]
    fn gate_rel_dsr_01_binding_missing_check_and_toolchain_swap() {
        let (qual, rel) = sample_receipts();
        let req = ["GATE-CORE-01", "GATE-ENV-01", "GATE-WIRE-LOSSLESS-01"];
        let none_revoked = BTreeSet::new();

        // JSON round-trip preserves both provenance blocks and bindings.
        let qual_rt = QualificationReceipt::decode_json(&qual.to_json().encode()).unwrap();
        let rel_rt = ReleaseReceipt::decode_json(&rel.to_json().encode()).unwrap();
        verify_release_binding(&qual_rt, &rel_rt, &req, &none_revoked).expect("valid pair must verify");

        // PX-REL-02: missing required check refuses 527.
        let mut missing_req = req.to_vec();
        missing_req.push("GATE-SEAL-01");
        assert_eq!(
            verify_release_binding(&qual_rt, &rel_rt, &missing_req, &none_revoked).unwrap_err().refusal,
            Some(RefusalCode::RequiredCheckMissing)
        );

        // Planted toolchain swap refuses 528.
        let mut swapped = rel_rt.clone();
        swapped.toolchain_hash = hash_bytes(b"rustc-nightly-swapped");
        assert_eq!(
            verify_release_binding(&qual_rt, &swapped, &req, &none_revoked).unwrap_err().refusal,
            Some(RefusalCode::ReleaseBindingMismatch)
        );

        // Revoked artifact digest refuses 526.
        let revoked: BTreeSet<String> = [rel_rt.artifact_sha256.clone()].into_iter().collect();
        assert_eq!(
            verify_release_binding(&qual_rt, &rel_rt, &req, &revoked).unwrap_err().refusal,
            Some(RefusalCode::WorkflowOrForeignRelease)
        );

        // Unknown fields, invalid commit hex, and non-64-hex artifact_sha256 are rejected on decode.
        let rel_json = rel.to_json().encode();
        assert!(ReleaseReceipt::decode_json(&rel_json.replace("\"source_commit\":\"1150df1\"", "\"source_commit\":\"not-a-sha\"")).is_err());
        assert!(ReleaseReceipt::decode_json(&rel_json.replace(&rel.artifact_sha256, "shorthex")).is_err());
        assert!(ReleaseReceipt::decode_json(&rel_json.replace("\"authors\":[", "\"bogus\":1,\"authors\":[")).is_err());
    }
}
