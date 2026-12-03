//! Offline source-registry and first-print manifest ingestion verifier (`P5B §33`, `BD-003`).
//!
//! Std-only with zero crate dependencies (`deps = []`, `external = []` in `registries/atlas.toml`).

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

/// Typed fetch classification (`P5B §33.4`, `INV-DATA-6`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FetchOutcome {
    /// Non-empty publisher payload parsed as valid records.
    Records,
    /// Proven true zero records accompanied by publisher evidence.
    TrueZeroRecords,
    /// Period not yet published by the publisher.
    NotYetPublished,
    /// HTTP/API error or malformed payload (never promoted to `TrueZeroRecords`).
    QueryOrApiFailure,
    /// Withheld by publisher.
    Withheld,
}

impl FetchOutcome {
    /// Parses wire string from `MANIFEST.jsonl`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "Records" => Some(Self::Records),
            "TrueZeroRecords" => Some(Self::TrueZeroRecords),
            "NotYetPublished" => Some(Self::NotYetPublished),
            "QueryOrApiFailure" => Some(Self::QueryOrApiFailure),
            "Withheld" => Some(Self::Withheld),
            _ => None,
        }
    }
}

/// Refusal emitted by offline ingestion verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IngestRefusal {
    /// Registered `FCONC-REF-nnn` number (`250`, `272`, `276`).
    pub code: u16,
    /// Closed CLI exit class (`3` or `8`).
    pub exit: u8,
    /// Diagnostic explanation.
    pub detail: String,
}

impl IngestRefusal {
    /// Constructs an ingest refusal.
    #[must_use]
    pub fn new(code: u16, exit: u8, detail: impl Into<String>) -> Self {
        Self { code, exit, detail: detail.into() }
    }
}

impl fmt::Display for IngestRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FCONC-REF-{:03} (exit {}): {}", self.code, self.exit, self.detail)
    }
}

impl std::error::Error for IngestRefusal {}

/// Parsed `registries/sources.toml` source-id index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRegistry {
    /// Registered `source_id` values.
    pub source_ids: BTreeSet<String>,
}

impl SourceRegistry {
    /// Parses `source_id = "..."` rows from `registries/sources.toml`.
    #[must_use]
    pub fn parse_toml(toml_text: &str) -> Self {
        let mut source_ids = BTreeSet::new();
        for line in toml_text.lines().map(str::trim) {
            if let Some(rest) = line.strip_prefix("source_id")
                && let Some(eq) = rest.trim_start().strip_prefix('=')
            {
                let val = eq.trim();
                if let Some(inner) = val.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
                    && !inner.is_empty()
                {
                    source_ids.insert(inner.to_owned());
                }
            }
        }
        Self { source_ids }
    }

    /// Requires that `source_id` exists in `registries/sources.toml`; else refuses code 250 (exit 3).
    pub fn require_registered(&self, source_id: &str) -> Result<(), IngestRefusal> {
        if self.source_ids.contains(source_id) {
            Ok(())
        } else {
            Err(IngestRefusal::new(
                250,
                3,
                format!("source_id {source_id:?} is absent from registries/sources.toml"),
            ))
        }
    }
}

/// Summary of one validated `first-print-capture/1` manifest row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedManifestRow {
    /// Source id registered in `registries/sources.toml`.
    pub source_id: String,
    /// Storage location (`repo` or `local`).
    pub store: String,
    /// Repo-relative or `$BIG_SCRATCH`-prefixed path.
    pub path: String,
    /// Declared byte count.
    pub bytes: u64,
    /// Classified fetch outcome.
    pub outcome: FetchOutcome,
}

fn extract_json_str(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":");
    let start = line.find(&needle)? + needle.len();
    let rest = line[start..].trim_start();
    let after_quote = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut escaped = false;
    for ch in after_quote.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn extract_json_u64(line: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\":");
    let start = line.find(&needle)? + needle.len();
    let rest = line[start..].trim_start();
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() { None } else { digits.parse().ok() }
}

/// Validates every `first-print-capture/1` row in `manifest_text` against `registry` and `repo_root`.
///
/// - Unknown `source_id` -> refuses code 250 (exit 3).
/// - Missing repo-stored file or mismatched byte size -> refuses code 272 (exit 8, `INV-DATA-5`).
/// - `Records` with `bytes == 0` or unproven `TrueZeroRecords` -> refuses code 276 (exit 3, `INV-DATA-6`).
pub fn verify_manifest_rows(
    manifest_text: &str,
    registry: &SourceRegistry,
    repo_root: &Path,
) -> Result<Vec<VerifiedManifestRow>, IngestRefusal> {
    let mut rows = Vec::new();
    for (idx, raw_line) in manifest_text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let Some(schema) = extract_json_str(line, "schema") else { continue };
        if schema != "first-print-capture/1" {
            continue;
        }
        let source_id = extract_json_str(line, "source_id")
            .ok_or_else(|| IngestRefusal::new(250, 3, format!("line {}: missing source_id", idx + 1)))?;
        registry.require_registered(&source_id)?;

        let outcome_s = extract_json_str(line, "fetch_outcome")
            .ok_or_else(|| IngestRefusal::new(276, 3, format!("line {}: missing fetch_outcome", idx + 1)))?;
        let outcome = FetchOutcome::parse(&outcome_s)
            .ok_or_else(|| IngestRefusal::new(276, 3, format!("line {}: unknown fetch_outcome {outcome_s:?}", idx + 1)))?;
        let bytes = extract_json_u64(line, "bytes")
            .ok_or_else(|| IngestRefusal::new(272, 8, format!("line {}: missing bytes", idx + 1)))?;
        if outcome == FetchOutcome::Records && bytes == 0 {
            return Err(IngestRefusal::new(
                276,
                3,
                format!("line {}: empty body (0 bytes) cannot be classified as Records", idx + 1),
            ));
        }
        if outcome == FetchOutcome::TrueZeroRecords && extract_json_str(line, "evidence_sha256").is_none() {
            return Err(IngestRefusal::new(
                276,
                3,
                format!("line {}: TrueZeroRecords requires explicit evidence_sha256", idx + 1),
            ));
        }
        let store = extract_json_str(line, "store")
            .ok_or_else(|| IngestRefusal::new(272, 8, format!("line {}: missing store", idx + 1)))?;
        let path = extract_json_str(line, "path")
            .ok_or_else(|| IngestRefusal::new(272, 8, format!("line {}: missing path", idx + 1)))?;
        if store == "repo" {
            let full = repo_root.join(&path);
            let meta = std::fs::metadata(&full).map_err(|_| {
                IngestRefusal::new(272, 8, format!("line {}: missing archived object {path:?}", idx + 1))
            })?;
            if meta.len() != bytes {
                return Err(IngestRefusal::new(
                    272,
                    8,
                    format!("line {}: archived object {path:?} length {} != manifest {bytes}", idx + 1, meta.len()),
                ));
            }
        }
        rows.push(VerifiedManifestRow { source_id, store, path, bytes, outcome });
    }
    Ok(rows)
}
