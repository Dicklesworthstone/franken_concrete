//! Offline source-registry and first-print manifest ingestion verifier (`P5B §33`, `BD-003`).
//!
//! Std-only with zero crate dependencies (`deps = []`, `external = []` in `registries/atlas.toml`).

use std::collections::{BTreeMap, BTreeSet};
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
    /// `[[label]]` rows: the name that a capture of several sources goes by, and those sources.
    pub labels: BTreeMap<String, Vec<String>>,
}

/// The value of `key = "value"`, ignoring a trailing `#` comment.
fn quoted<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let value = line.strip_prefix(key)?.trim_start().strip_prefix('=')?.trim().strip_prefix('"')?;
    let (inner, trailing) = value.split_once('"')?;
    let trailing = trailing.trim();
    (!inner.is_empty() && (trailing.is_empty() || trailing.starts_with('#'))).then_some(inner)
}

impl SourceRegistry {
    /// Parses the `source_id = "..."` lines of `registries/sources.toml`, and its `[[label]]` rows.
    #[must_use]
    pub fn parse_toml(toml_text: &str) -> Self {
        let mut source_ids = BTreeSet::new();
        let mut labels = BTreeMap::new();
        let mut label = None;
        for line in toml_text.lines().map(str::trim) {
            if line.starts_with("[[") {
                label = None;
            } else if let Some(id) = quoted(line, "source_id") {
                source_ids.insert(id.to_owned());
            } else if let Some(name) = quoted(line, "label") {
                label = Some(name.to_owned());
            } else if let Some(name) = &label
                && let Some(list) = line.strip_prefix("sources")
            {
                // A one-line array of strings: every second piece between quotation marks.
                labels.insert(name.clone(), list.split('"').skip(1).step_by(2).map(str::to_owned).collect());
            }
        }
        Self { source_ids, labels }
    }

    /// Requires that `source_id` is a source of `registries/sources.toml`, or a label of sources that all are; else
    /// refuses code 250 (exit 3).
    pub fn require_registered(&self, source_id: &str) -> Result<(), IngestRefusal> {
        let all_known = |ids: &Vec<String>| !ids.is_empty() && ids.iter().all(|id| self.source_ids.contains(id));
        if self.source_ids.contains(source_id) || self.labels.get(source_id).is_some_and(all_known) {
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

/// Summary of one stored `first-print-capture/1` response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedManifestRow {
    /// Source id registered in `registries/sources.toml`.
    pub source_id: String,
    /// Storage location (`repo` or `local`).
    pub store: String,
    /// Repo-relative path, or for a `local` object its place in the object store (`objects/<sha256>/<name>`).
    pub path: String,
    /// Declared byte count.
    pub bytes: u64,
    /// Classified fetch outcome.
    pub outcome: FetchOutcome,
}

/// A verified archive entry distinguishes a stored response from a failed transport observation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifiedObservation {
    /// The response has archived bytes, including malformed API responses.
    Stored(VerifiedManifestRow),
    /// The poll ended before a complete response body arrived.
    TransportFailure {
        /// Registered source that was polled.
        source_id: String,
        /// UTC capture timestamp recorded by the poller.
        captured_at: String,
        /// Diagnostic recorded at capture.
        detail: String,
    },
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_safe_repo_relative_path(path: &str) -> bool {
    if path.is_empty() {
        return false;
    }
    let p = Path::new(path);
    if p.is_absolute() {
        return false;
    }
    p.components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
}

#[derive(Debug)]
enum MiniJson {
    Null,
    Bool,
    UInt(u64),
    OtherNum,
    Str(String),
    Arr,
    Obj(Vec<(String, MiniJson)>),
}

impl MiniJson {
    fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_u64(&self) -> Option<u64> {
        match self {
            Self::UInt(n) => Some(*n),
            _ => None,
        }
    }
}

const MAX_JSON_DEPTH: usize = 64;

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
    line_no: usize,
    depth: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str, line_no: usize) -> Self {
        Self { bytes: input.as_bytes(), pos: 0, line_no, depth: 0 }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\r' | b'\n') {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn malformed(&self, msg: &str) -> IngestRefusal {
        IngestRefusal::new(272, 8, format!("line {}: malformed manifest JSON: {msg}", self.line_no))
    }

    fn parse_str(&mut self) -> Result<String, IngestRefusal> {
        if self.peek() != Some(b'"') {
            return Err(self.malformed("expected '\"'"));
        }
        self.pos += 1;
        let mut out = String::new();
        while let Some(b) = self.peek() {
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.peek().ok_or_else(|| self.malformed("unterminated escape"))?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                // High surrogate must be followed immediately by \u<low surrogate>.
                                if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                    return Err(self.malformed("unpaired high UTF-16 surrogate in \\u escape"));
                                }
                                self.pos += 2;
                                let low = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return Err(self.malformed("invalid low UTF-16 surrogate in \\u escape"));
                                }
                                let scalar = 0x10000 + (((code - 0xD800) << 10) | (low - 0xDC00));
                                let ch = char::from_u32(scalar)
                                    .ok_or_else(|| self.malformed("invalid Unicode scalar from surrogate pair"))?;
                                out.push(ch);
                            } else if (0xDC00..=0xDFFF).contains(&code) {
                                return Err(self.malformed("unpaired low UTF-16 surrogate in \\u escape"));
                            } else {
                                let ch = char::from_u32(code)
                                    .ok_or_else(|| self.malformed("invalid Unicode scalar in \\u escape"))?;
                                out.push(ch);
                            }
                        }
                        _ => return Err(self.malformed("unknown JSON escape")),
                    }
                }
                b if b < 0x20 => return Err(self.malformed("unescaped control character in string")),
                b if b < 0x80 => out.push(char::from(b)),
                _ => {
                    // Multi-byte UTF-8 sequence starting at self.pos - 1.
                    let start = self.pos - 1;
                    let rest = std::str::from_utf8(&self.bytes[start..])
                        .map_err(|_| self.malformed("invalid UTF-8 in string"))?;
                    let ch = rest.chars().next().ok_or_else(|| self.malformed("truncated UTF-8"))?;
                    out.push(ch);
                    self.pos = start + ch.len_utf8();
                }
            }
        }
        Err(self.malformed("unterminated string"))
    }

    fn parse_value(&mut self) -> Result<MiniJson, IngestRefusal> {
        self.skip_ws();
        let b = self.peek().ok_or_else(|| self.malformed("unexpected end of input"))?;
        match b {
            b'"' => self.parse_str().map(MiniJson::Str),
            b'{' => self.parse_obj(),
            b'[' => {
                if self.depth >= MAX_JSON_DEPTH {
                    return Err(self.malformed("JSON nesting depth exceeds 64"));
                }
                self.depth += 1;
                self.pos += 1;
                self.skip_ws();
                if self.peek() == Some(b']') {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(MiniJson::Arr);
                }
                loop {
                    let _ = self.parse_value()?;
                    self.skip_ws();
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            self.depth -= 1;
                            return Ok(MiniJson::Arr);
                        }
                        _ => return Err(self.malformed("expected ',' or ']' in array")),
                    }
                }
            }
            b't' => self.expect_lit(b"true").map(|()| MiniJson::Bool),
            b'f' => self.expect_lit(b"false").map(|()| MiniJson::Bool),
            b'n' => self.expect_lit(b"null").map(|()| MiniJson::Null),
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => Err(self.malformed("unexpected JSON token")),
        }
    }

    fn expect_lit(&mut self, lit: &[u8]) -> Result<(), IngestRefusal> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(self.malformed("invalid JSON literal"))
        }
    }

    fn parse_hex4(&mut self) -> Result<u32, IngestRefusal> {
        if self.pos + 4 > self.bytes.len() {
            return Err(self.malformed("truncated \\u escape"));
        }
        let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
            .map_err(|_| self.malformed("invalid \\u UTF-8"))?;
        let code = u32::from_str_radix(hex, 16).map_err(|_| self.malformed("invalid \\u hex"))?;
        self.pos += 4;
        Ok(code)
    }

    fn parse_num(&mut self) -> Result<MiniJson, IngestRefusal> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let digit_start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.pos == digit_start {
            return Err(self.malformed("invalid number"));
        }
        if self.bytes[digit_start] == b'0' && self.pos - digit_start > 1 {
            return Err(self.malformed("leading zero in JSON number"));
        }
        let mut is_float = false;
        if self.peek() == Some(b'.') {
            is_float = true;
            self.pos += 1;
            let frac_start = self.pos;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
            if self.pos == frac_start {
                return Err(self.malformed("invalid fractional number"));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let exp_start = self.pos;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.pos += 1;
            }
            if self.pos == exp_start {
                return Err(self.malformed("invalid exponent"));
            }
        }
        let slice = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| self.malformed("invalid number UTF-8"))?;
        if !is_float && !slice.starts_with('-')
            && let Ok(n) = slice.parse::<u64>()
        {
            return Ok(MiniJson::UInt(n));
        }
        Ok(MiniJson::OtherNum)
    }

    fn parse_obj(&mut self) -> Result<MiniJson, IngestRefusal> {
        if self.depth >= MAX_JSON_DEPTH {
            return Err(self.malformed("JSON nesting depth exceeds 64"));
        }
        self.depth += 1;
        self.pos += 1;
        self.skip_ws();
        let mut pairs = Vec::new();
        let mut seen = BTreeSet::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(MiniJson::Obj(pairs));
        }
        loop {
            self.skip_ws();
            let key = self.parse_str()?;
            if !seen.insert(key.clone()) {
                return Err(IngestRefusal::new(
                    175,
                    3,
                    format!("line {}: duplicate JSON key {key:?} in manifest row", self.line_no),
                ));
            }
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(self.malformed("expected ':' after object key"));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            pairs.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(MiniJson::Obj(pairs));
                }
                _ => return Err(self.malformed("expected ',' or '}' in object")),
            }
        }
    }

    fn parse_root_obj(mut self) -> Result<MiniJson, IngestRefusal> {
        let val = self.parse_value()?;
        self.skip_ws();
        if self.pos != self.bytes.len() {
            return Err(self.malformed("trailing bytes after JSON object"));
        }
        if !matches!(val, MiniJson::Obj(_)) {
            return Err(self.malformed("manifest line must be a JSON object"));
        }
        Ok(val)
    }
}

/// Returns the stored response rows after validating every `first-print-capture/1` row in `manifest_text` against `registry` and `repo_root`.
///
/// - Malformed JSON lines refuse code 272 (exit 8); duplicate keys refuse code 175 (exit 3).
/// - Unknown `source_id` -> refuses code 250 (exit 3).
/// - Invalid `store`, path traversal outside `repo_root`, missing repo-stored file, or mismatched byte size ->
///   refuses code 272 (exit 8, `INV-DATA-5`).
/// - `Records` with `bytes == 0` or unproven `TrueZeroRecords` -> refuses code 276 (exit 3, `INV-DATA-6`).
pub fn verify_manifest_rows(
    manifest_text: &str,
    registry: &SourceRegistry,
    repo_root: &Path,
) -> Result<Vec<VerifiedManifestRow>, IngestRefusal> {
    Ok(verify_capture_observations(manifest_text, registry, repo_root)?
        .into_iter()
        .filter_map(|observation| match observation {
            VerifiedObservation::Stored(row) => Some(row),
            VerifiedObservation::TransportFailure { .. } => None,
        })
        .collect())
}

/// Reads both stored responses and failed poll observations in manifest order. An unstored poll
/// must carry its failure diagnostic and capture clock and must not name an archived object.
pub fn verify_capture_observations(
    manifest_text: &str,
    registry: &SourceRegistry,
    repo_root: &Path,
) -> Result<Vec<VerifiedObservation>, IngestRefusal> {
    let mut rows = Vec::new();
    for (idx, raw_line) in manifest_text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let line_no = idx + 1;
        let obj = JsonParser::new(line, line_no).parse_root_obj()?;
        let schema = obj
            .get("schema")
            .and_then(MiniJson::as_str)
            .ok_or_else(|| IngestRefusal::new(272, 8, format!("line {line_no}: missing schema")))?;
        if !matches!(schema, "first-print-capture/1" | "first-print-derived/1") {
            return Err(IngestRefusal::new(
                272,
                8,
                format!("line {line_no}: unrecognized manifest schema {schema:?}"),
            ));
        }
        let source_id = obj
            .get("source_id")
            .and_then(MiniJson::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| IngestRefusal::new(250, 3, format!("line {line_no}: missing source_id")))?
            .to_owned();
        registry.require_registered(&source_id)?;

        if schema == "first-print-capture/1" && matches!(obj.get("store"), Some(MiniJson::Null)) {
            if obj.get("fetch_outcome").and_then(MiniJson::as_str) != Some("QueryOrApiFailure") {
                return Err(IngestRefusal::new(276, 3, format!("line {line_no}: no response object for claimed outcome")));
            }
            if ["path", "bytes", "sha256", "blake3"].iter().any(|key| !matches!(obj.get(key), None | Some(MiniJson::Null))) {
                return Err(IngestRefusal::new(272, 8, format!("line {line_no}: unstored poll claims archived bytes")));
            }
            let detail = obj.get("detail").and_then(MiniJson::as_str).filter(|s| !s.trim().is_empty())
                .ok_or_else(|| IngestRefusal::new(276, 3, format!("line {line_no}: poll failure has no diagnostic")))?;
            let captured_at = obj.get("captured_at").and_then(MiniJson::as_str).filter(|s| !s.trim().is_empty())
                .ok_or_else(|| IngestRefusal::new(273, 3, format!("line {line_no}: missing poll observation time")))?;
            if obj.get("captured_unix_us").and_then(MiniJson::as_u64).is_none()
                || ["valid_period", "published_at"].iter().any(|key| !matches!(obj.get(key), None | Some(MiniJson::Null)))
            {
                return Err(IngestRefusal::new(273, 3, format!("line {line_no}: failed poll must carry an observation clock only, without a release period or publication time")));
            }
            rows.push(VerifiedObservation::TransportFailure {
                source_id,
                captured_at: captured_at.to_owned(),
                detail: detail.to_owned(),
            });
            continue;
        }

        let bytes = obj
            .get("bytes")
            .and_then(MiniJson::as_u64)
            .ok_or_else(|| IngestRefusal::new(272, 8, format!("line {line_no}: missing non-negative bytes")))?;
        if let Some(sha_val) = obj.get("sha256")
            && !matches!(sha_val, MiniJson::Null)
            && !sha_val.as_str().is_some_and(is_hex64)
        {
            return Err(IngestRefusal::new(
                272,
                8,
                format!("line {line_no}: invalid 64-hex sha256 digest"),
            ));
        }
        let store = obj
            .get("store")
            .and_then(MiniJson::as_str)
            .ok_or_else(|| IngestRefusal::new(272, 8, format!("line {line_no}: missing store")))?
            .to_owned();
        if !matches!(store.as_str(), "repo" | "local") {
            return Err(IngestRefusal::new(
                272,
                8,
                format!("line {line_no}: invalid store {store:?} (must be \"repo\" or \"local\")"),
            ));
        }
        let path = obj
            .get("path")
            .and_then(MiniJson::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| IngestRefusal::new(272, 8, format!("line {line_no}: missing path")))?
            .to_owned();
        if store == "repo" {
            if !is_safe_repo_relative_path(&path) {
                return Err(IngestRefusal::new(
                    272,
                    8,
                    format!("line {line_no}: repo path {path:?} escapes repository root"),
                ));
            }
            let full = repo_root.join(&path);
            let meta = std::fs::metadata(&full).map_err(|_| {
                IngestRefusal::new(272, 8, format!("line {line_no}: missing archived object {path:?}"))
            })?;
            if meta.len() != bytes {
                return Err(IngestRefusal::new(
                    272,
                    8,
                    format!("line {line_no}: archived object {path:?} length {} != manifest {bytes}", meta.len()),
                ));
            }
        }
        if schema == "first-print-derived/1" {
            // Derived rows must still carry a valid sha256 and non-empty derived_from parent map.
            if !obj.get("sha256").and_then(MiniJson::as_str).is_some_and(is_hex64) {
                return Err(IngestRefusal::new(
                    272,
                    8,
                    format!("line {line_no}: first-print-derived/1 requires valid 64-hex sha256"),
                ));
            }
            let Some(MiniJson::Obj(parents)) = obj.get("derived_from") else {
                return Err(IngestRefusal::new(
                    272,
                    8,
                    format!("line {line_no}: first-print-derived/1 requires derived_from object"),
                ));
            };
            if parents.is_empty()
                || parents.iter().any(|(_, v)| !v.as_str().is_some_and(is_hex64))
            {
                return Err(IngestRefusal::new(
                    272,
                    8,
                    format!("line {line_no}: first-print-derived/1 derived_from entries must map to 64-hex digests"),
                ));
            }
            continue;
        }

        let outcome_s = obj
            .get("fetch_outcome")
            .and_then(MiniJson::as_str)
            .ok_or_else(|| IngestRefusal::new(276, 3, format!("line {line_no}: missing fetch_outcome")))?;
        let outcome = FetchOutcome::parse(outcome_s)
            .ok_or_else(|| IngestRefusal::new(276, 3, format!("line {line_no}: unknown fetch_outcome {outcome_s:?}")))?;
        if outcome == FetchOutcome::Records && bytes == 0 {
            return Err(IngestRefusal::new(
                276,
                3,
                format!("line {line_no}: empty body (0 bytes) cannot be classified as Records"),
            ));
        }
        if outcome == FetchOutcome::TrueZeroRecords {
            let ev = obj.get("evidence_sha256").and_then(MiniJson::as_str);
            if !ev.is_some_and(is_hex64) {
                return Err(IngestRefusal::new(
                    276,
                    3,
                    format!("line {line_no}: TrueZeroRecords requires valid 64-hex evidence_sha256"),
                ));
            }
        }
        rows.push(VerifiedObservation::Stored(VerifiedManifestRow { source_id, store, path, bytes, outcome }));
    }
    Ok(rows)
}
