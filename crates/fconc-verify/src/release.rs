//! DSR release/qualification receipt binding and `FMT-PROV-1` provenance verification
//! (`GATE-REL-DSR-01` parts c/d/e, `GATE-PROV-01`, `ADR-SUB-10`, `ADR-SUB-13`).

use crate::VerifyError;
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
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

/// The gates a release must have passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequiredGates {
    /// The atlas's current milestone, for example `M0`.
    pub milestone: String,
    /// Every gate with a leg in force at that milestone, plus the ones the caller added.
    pub gates: BTreeSet<String>,
}

fn quoted<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.strip_prefix(key)?.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?.split('"').next()
}

fn milestone_number(name: &str) -> Option<u8> {
    name.strip_prefix('M')?.parse().ok()
}

impl RequiredGates {
    /// The current milestone's gates, from the registries this verifier was built with.
    pub fn current() -> Result<Self, VerifyError> {
        Self::from_registries(
            include_str!("../../../registries/atlas.toml"),
            include_str!("../../../registries/gates.toml"),
        )
    }

    /// Reads the milestone from the atlas and the gates in force at it from the gate registry.
    ///
    /// A row without an id or a readable milestone refuses, so a damaged registry cannot shorten the list.
    pub fn from_registries(atlas: &str, gates: &str) -> Result<Self, VerifyError> {
        let milestone = atlas
            .lines()
            .find_map(|line| quoted(line, "current_milestone"))
            .ok_or_else(|| VerifyError::failed("registries/atlas.toml states no current_milestone"))?;
        let number = |name: &str| {
            milestone_number(name)
                .ok_or_else(|| VerifyError::failed(format!("{name:?} in the registries is not a milestone")))
        };
        let now = number(milestone)?;
        let mut required = BTreeSet::new();
        for row in gates.split("\n[[gate]]\n").skip(1) {
            let field = |key: &str| row.lines().find_map(|line| quoted(line, key));
            let (Some(id), Some(from)) = (field("id"), field("from")) else {
                return Err(VerifyError::failed("a row of registries/gates.toml has no `id` or no `from`"));
            };
            let ended = match field("until") {
                Some(until) => number(until)? < now,
                None => false,
            };
            if number(from)? <= now && !ended {
                required.insert(id.to_owned());
            }
        }
        if required.is_empty() {
            return Err(VerifyError::failed(format!("registries/gates.toml has no gate in force at {milestone}")));
        }
        Ok(Self { milestone: milestone.to_owned(), gates: required })
    }
}

/// Verifies a released file against its two receipts (`GATE-REL-DSR-01` c/d/e).
///
/// The file's own SHA-256 must be the release receipt's. The gates needed are the current milestone's, from the
/// registry; `extra_checks` can only add to them. Returns that list.
///
/// Deliberately does NOT inspect `runner` or `authors` provenance values (`ADR-SUB-10`, `GATE-PROV-01`).
pub fn verify_release_binding(
    qual: &QualificationReceipt,
    rel: &ReleaseReceipt,
    artifact: &[u8],
    extra_checks: &[&str],
    revoked_artifact_sha256s: &BTreeSet<String>,
) -> Result<RequiredGates, VerifyError> {
    let actual: String = sha256(artifact).iter().map(|byte| format!("{byte:02x}")).collect();
    for digest in [&rel.artifact_sha256, &actual] {
        if revoked_artifact_sha256s.contains(digest) {
            return Err(VerifyError::refused(
                RefusalCode::WorkflowOrForeignRelease,
                format!("release artifact {digest} is revoked in releases.toml"),
            ));
        }
    }
    if actual != rel.artifact_sha256 {
        return Err(VerifyError::refused(
            RefusalCode::DigestMismatch,
            format!("the released file has SHA-256 {actual}; its receipt records {}", rel.artifact_sha256),
        ));
    }
    let mut required = RequiredGates::current()?;
    required.gates.extend(extra_checks.iter().map(|gate| (*gate).to_owned()));
    let missing: Vec<&str> = required.gates.difference(&qual.passed_gates).map(String::as_str).collect();
    if !missing.is_empty() {
        return Err(VerifyError::refused(
            RefusalCode::RequiredCheckMissing,
            format!(
                "the qualification receipt lacks {} of the {} gates {} needs: {}",
                missing.len(),
                required.gates.len(),
                required.milestone,
                missing.join(", ")
            ),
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
    Ok(required)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fconc_core::blake3::hash_bytes;

    const ARTIFACT: &[u8] = b"abc";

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
            passed_gates: RequiredGates::current().unwrap().gates,
            runner: runner.clone(),
            authors: vec![author.clone()],
        };
        let rel = ReleaseReceipt {
            source_commit: "1150df1".to_owned(),
            toolchain_hash: tc,
            closure_digest: cl,
            numeric_profile_digest: np,
            // FIPS 180-2's digest of "abc".
            artifact_sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned(),
            runner,
            authors: vec![author],
        };
        (qual, rel)
    }

    #[test]
    fn gate_rel_dsr_01_binding_missing_check_and_toolchain_swap() {
        let (qual, rel) = sample_receipts();
        let none_revoked = BTreeSet::new();

        // JSON round-trip preserves both provenance blocks and bindings.
        let qual_rt = QualificationReceipt::decode_json(&qual.to_json().encode()).unwrap();
        let rel_rt = ReleaseReceipt::decode_json(&rel.to_json().encode()).unwrap();
        let required = verify_release_binding(&qual_rt, &rel_rt, ARTIFACT, &[], &none_revoked).unwrap();
        assert_eq!(required.gates, qual.passed_gates);

        // PX-REL-02: a receipt without one of the milestone's gates, or without any, refuses 527 though the caller
        // names no gate; and the caller can add a gate.
        let refused = |qual: &QualificationReceipt, extra: &[&str]| {
            verify_release_binding(qual, &rel_rt, ARTIFACT, extra, &none_revoked).unwrap_err()
        };
        let mut without_seal = qual_rt.clone();
        assert!(without_seal.passed_gates.remove("GATE-SEAL-01"));
        let mut empty = qual_rt.clone();
        empty.passed_gates.clear();
        for (err, names) in [
            (refused(&without_seal, &[]), "GATE-SEAL-01"),
            (refused(&empty, &[]), "GATE-CORE-01"),
            (refused(&qual_rt, &["GATE-NOT-RUN-01"]), "GATE-NOT-RUN-01"),
        ] {
            assert_eq!(err.refusal, Some(RefusalCode::RequiredCheckMissing));
            assert!(err.detail.contains(names), "{}", err.detail);
        }

        // One changed byte in the released file refuses 222.
        assert_eq!(
            verify_release_binding(&qual_rt, &rel_rt, b"abd", &[], &none_revoked).unwrap_err().refusal,
            Some(RefusalCode::DigestMismatch)
        );

        // Planted toolchain swap refuses 528.
        let mut swapped = rel_rt.clone();
        swapped.toolchain_hash = hash_bytes(b"rustc-nightly-swapped");
        assert_eq!(
            verify_release_binding(&qual_rt, &swapped, ARTIFACT, &[], &none_revoked).unwrap_err().refusal,
            Some(RefusalCode::ReleaseBindingMismatch)
        );

        // Revoked artifact digest refuses 526.
        let revoked: BTreeSet<String> = [rel_rt.artifact_sha256.clone()].into_iter().collect();
        assert_eq!(
            verify_release_binding(&qual_rt, &rel_rt, ARTIFACT, &[], &revoked).unwrap_err().refusal,
            Some(RefusalCode::WorkflowOrForeignRelease)
        );

        // Unknown fields, invalid commit hex, and non-64-hex artifact_sha256 are rejected on decode.
        let rel_json = rel.to_json().encode();
        assert!(ReleaseReceipt::decode_json(&rel_json.replace("\"source_commit\":\"1150df1\"", "\"source_commit\":\"not-a-sha\"")).is_err());
        assert!(ReleaseReceipt::decode_json(&rel_json.replace(&rel.artifact_sha256, "shorthex")).is_err());
        assert!(ReleaseReceipt::decode_json(&rel_json.replace("\"authors\":[", "\"bogus\":1,\"authors\":[")).is_err());
    }

    #[test]
    fn required_gates_are_the_legs_in_force_and_a_damaged_registry_refuses() {
        let atlas = "schema_version = 1\ncurrent_milestone = \"M1\"\n";
        let row = |id: &str, rest: &str| format!("\n[[gate]]\nid = \"{id}\"\n{rest}\n");
        let gates = [
            "# One [[gate]] row per leg.\n".to_owned(),
            row("GATE-A-01", "from = \"M0\"\nuntil = \"M0\""),
            row("GATE-A-01", "from = \"M1\""),
            row("GATE-B-01", "from = \"M0\"\nuntil = \"M0\""),
            row("GATE-C-01", "from = \"M2\""),
            row("GATE-D-01", "from = \"M0\"   # from the start"),
        ]
        .concat();
        let found = RequiredGates::from_registries(atlas, &gates).unwrap();
        assert_eq!(found.milestone, "M1");
        assert_eq!(found.gates.into_iter().collect::<Vec<_>>(), ["GATE-A-01", "GATE-D-01"]);
        for (atlas, gates) in [
            ("schema_version = 1\n", gates.clone()),
            ("current_milestone = \"soon\"\n", gates.clone()),
            (atlas, String::new()),
            (atlas, gates.replace("from = \"M2\"", "from = \"later\"")),
            (atlas, gates.replace("id = \"GATE-B-01\"", "name = \"GATE-B-01\"")),
        ] {
            assert_eq!(RequiredGates::from_registries(atlas, &gates).unwrap_err().exit, 8);
        }
    }
}
