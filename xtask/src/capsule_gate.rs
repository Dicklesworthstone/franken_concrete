//! GATE-CAPSULE-01 (plan §36.5; IR-22; GPR R16): `check-capsule`.
//!
//! Two machine-checked halves run together in [`check_capsule_full`]:
//! 1. **Reproduction half** ([`check_capsule`]): every script in the recompute set of
//!    `planning/integrate/gpr/scripts/RUN_INDEX.md` is re-run under `python3 -I -S`. A missing script, a failed run
//!    or a changed 12-significant-digit stdout digest fails the gate.
//! 2. **Conclusion ledger half** ([`check_capsule_ledger`]): `registries/capsule/manifest.toml` and
//!    `registries/capsule/conclusions.toml` (`FMT-CAPSULE-1`) pin every GPR disposition document, every §36.5
//!    counterexample fixture, every `RUN_INDEX.md` script, and every audited old conclusion (`changed`, `survived`,
//!    or `unsupported`) with its closed §36.5 evidence kind and verified SHA-256 source digest. An unlisted
//!    conclusion, invalid status/evidence kind, uncovered script, or drifted source digest fails the gate.
//!
//! **Registered tolerance.** Some scripts print a float's full repr, and its last bit depends on the host's libm:
//! glibc and Apple libm differ in `erf` and `exp`. So each row pins two digests (sha256 of stdout, first 16 hex
//! digits): the reference host's exact digest, and the digest of stdout with every decimal float rewritten at
//! [`SIG_DIGITS`] significant digits ([`canonical`]). The second must match; the first is reported.

use std::collections::{BTreeMap, BTreeSet};

use super::lifts::hex;
use super::sha256::sha256;
use super::toml::{self, Value, get};
use super::{CheckRun, violation};

const MISSING: (&str, &str, i32) = ("GATE-CAPSULE-01", "ScriptMissing", 8);
const FAILED: (&str, &str, i32) = ("GATE-CAPSULE-01", "ScriptFailed", 8);
const CHANGED: (&str, &str, i32) = ("GATE-CAPSULE-01", "OutputChanged", 8);
const SCHEMA: (&str, &str, i32) = ("GATE-CAPSULE-01", "CapsuleSchemaInvalid", 8);
const DIGEST: (&str, &str, i32) = ("GATE-CAPSULE-01", "CapsuleSourceDigestMismatch", 8);
const UNLISTED: (&str, &str, i32) = ("GATE-CAPSULE-01", "CapsuleConclusionUnlisted", 8);
const UNCOVERED: (&str, &str, i32) = ("GATE-CAPSULE-01", "CapsuleScriptUncovered", 8);

/// Where the run index and the scripts live, relative to the checkout.
pub const SCRIPTS: &str = "planning/integrate/gpr/scripts";

/// Capsule manifest path (`FMT-CAPSULE-1`).
pub const CAPSULE_MANIFEST: &str = "registries/capsule/manifest.toml";

/// Capsule conclusion ledger path (`FMT-CAPSULE-1`).
pub const CAPSULE_CONCLUSIONS: &str = "registries/capsule/conclusions.toml";

/// Closed §36.5 evidence kinds.
pub const EVIDENCE_KINDS: [&str; 5] = [
    "SourceSupported",
    "Deductive",
    "NumericallyReproduced",
    "ExperimentallyObserved",
    "TargetValidated",
];

/// Closed §36.5 old-conclusion disposition statuses.
pub const CONCLUSION_STATUSES: [&str; 3] = ["changed", "survived", "unsupported"];

/// Required GPR disposition parts pinned in `registries/capsule/manifest.toml`.
pub const REQUIRED_DISPOSITION_PARTS: [&str; 8] = ["LEAD", "P2", "P3A", "P3B", "P3C", "P4", "P5A", "P5B"];

/// Required §36.5 counterexample fixtures and audited GPR old conclusions that MUST appear in
/// `registries/capsule/conclusions.toml`; omitting any fails `GATE-CAPSULE-01` (`CapsuleConclusionUnlisted`).
pub const REQUIRED_CAPSULE_IDS: [&str; 22] = [
    "CAP-POST-IDENT-01",
    "CAP-DISC-01",
    "CAP-ALIAS-01",
    "CAP-SCORE-FLOOR-01",
    "CAP-QC-BRANCH-01",
    "CAP-TWIN-CONF-01",
    "CAP-TWIN-IDENT-01",
    "CAP-H3-NCMGO-01",
    "CAP-CALC-SPLIT-01",
    "CAP-YIELD-BRIDGE-01",
    "CAP-CHLORIDE-AGING-01",
    "CAP-DOE-COHORT-01",
    "CAP-CP-BOUNDS-01",
    "CAP-EM24-SIGMA-INTERVALS-01",
    "CAP-C081-ANYTIME-01",
    "CAP-ID-CONF-06-01",
    "CAP-CAPNUMS-01",
    "CAP-GHGRP-RY2023-01",
    "CAP-WIRE-EXACT-01",
    "CAP-QC-RECOMP-OLD-CHAIN-01",
    "CAP-SURVIVAL-ARCHIVE-01",
    "CAP-RIDER-SUPERSEDED-01",
];

/// Required §36.5 counterexample fixture tags that must appear on conclusion rows.
pub const REQUIRED_FIXTURES: [&str; 12] = [
    "FX-POST-IDENT-01",
    "FX-DISC-01",
    "FX-ALIAS-01",
    "FX-SCORE-FLOOR-01",
    "FX-QC-BRANCH-01",
    "FX-TWIN-CONF-01",
    "FX-TWIN-IDENT-01",
    "KA-B6-CO2-01",
    "KA-CON-28",
    "FX-MAT-CHLORIDE-01",
    "FX-DOE-COHORT-01",
    "FX-CP-BOUNDS-01",
];

/// The significant digits a float in a script's stdout is compared at.
pub const SIG_DIGITS: usize = 12;

/// A recompute-set row: the script under [`SCRIPTS`], its exact stdout digest on the reference host, and the
/// digest of its [`canonical`] stdout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pinned {
    /// Path under [`SCRIPTS`].
    pub script: String,
    /// The reference host's exact digest (reported, not required).
    pub exact: String,
    /// The digest at [`SIG_DIGITS`] significant digits (required).
    pub twelve: String,
}

fn digest16(bytes: &[u8]) -> String {
    hex(&sha256(bytes))[..16].to_owned()
}

fn digest64(bytes: &[u8]) -> String {
    hex(&sha256(bytes))
}

fn hex16(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn hex64_lower(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The rows of the run index's "Recompute set" table: the first backticked cell is the script, the last two its
/// exact and 12-digit digests.
///
/// # Errors
/// No "## Recompute set" section, a row without a script and two 16-hex-digit digests, or no rows at all.
pub fn recompute_set(index: &str) -> Result<Vec<Pinned>, String> {
    let start = index.find("\n## Recompute set").ok_or("RUN_INDEX.md: no \"## Recompute set\" section")?;
    let section = &index[start + 1..];
    let section = section[3..].find("\n## ").map_or(section, |e| &section[..e + 3]);
    let mut rows = Vec::new();
    for line in section.lines().filter(|l| l.starts_with("| `")) {
        let ticks: Vec<&str> = line.split('`').skip(1).step_by(2).collect();
        match ticks.as_slice() {
            [script, .., exact, twelve] if hex16(exact) && hex16(twelve) => rows.push(Pinned {
                script: (*script).to_owned(),
                exact: exact.to_ascii_lowercase(),
                twelve: twelve.to_ascii_lowercase(),
            }),
            _ => return Err(format!("RUN_INDEX.md: row {line:?} has no script and two 16-hex-digit digests")),
        }
    }
    if rows.is_empty() {
        return Err("RUN_INDEX.md: the recompute set has no rows".to_owned());
    }
    Ok(rows)
}

/// `stdout` with every decimal float token (digits, then `.digits` and/or an exponent) rewritten as `{:.11e}`, which
/// is correctly rounded on every host. A digit run that follows a letter, digit, `.` or `_` is left alone, and so are
/// integers and non-finite values.
#[must_use]
pub fn canonical(stdout: &[u8]) -> Vec<u8> {
    let b = stdout;
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let blocked = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'.' || b[i - 1] == b'_');
        if !b[i].is_ascii_digit() || blocked {
            out.push(b[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        let mut float = false;
        if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            float = true;
        }
        if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
            let mut j = i + 1;
            if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
                j += 1;
            }
            if j < b.len() && b[j].is_ascii_digit() {
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                i = j;
                float = true;
            }
        }
        let tok = &b[start..i];
        let value = std::str::from_utf8(tok).ok().and_then(|t| t.parse::<f64>().ok()).filter(|v| float && v.is_finite());
        match value {
            Some(v) => out.extend_from_slice(format!("{v:.prec$e}", prec = SIG_DIGITS - 1).as_bytes()),
            None => out.extend_from_slice(tok),
        }
    }
    out
}

/// What one script run gave: `None` when the script is not in the checkout, `Some(Err)` when it could not run or
/// exited non-zero, `Some(Ok(stdout))` otherwise.
pub type Outcome = Option<Result<Vec<u8>, String>>;

/// GATE-CAPSULE-01's reproduction half over the run index and a runner that executes one script by its path under
/// [`SCRIPTS`]. `python` names the interpreter for the arithmetic line.
///
/// # Errors
/// The run index does not parse.
pub fn check_capsule(index: &str, python: &str, mut run: impl FnMut(&str) -> Outcome) -> Result<CheckRun, String> {
    let set = recompute_set(index)?;
    let mut out = CheckRun::default();
    let (mut same, mut exact) = (0, 0);
    for p in &set {
        match run(&p.script) {
            None => out
                .violations
                .push(violation(MISSING, format!("{SCRIPTS}/{} is listed but not in the checkout", p.script))),
            Some(Err(e)) => out.violations.push(violation(FAILED, format!("{}: {e}", p.script))),
            Some(Ok(stdout)) => {
                let (got, got12) = (digest16(&stdout), digest16(&canonical(&stdout)));
                if got12 == p.twelve {
                    same += 1;
                } else {
                    out.violations.push(violation(
                        CHANGED,
                        format!("{}: digest at {SIG_DIGITS} significant digits {got12}, pinned {}", p.script, p.twelve),
                    ));
                }
                if got == p.exact {
                    exact += 1;
                }
                out.step(&p.script, format!("{} stdout bytes; exact {got}, at {SIG_DIGITS} digits {got12}", stdout.len()));
            }
        }
    }
    out.arith.push((
        "reproduce".to_owned(),
        format!(
            "{same} of {} recompute-set scripts in {SCRIPTS}/RUN_INDEX.md reproduce their pinned stdout digest at {SIG_DIGITS} significant digits under {python} -I -S ({exact} also match the reference host's exact digest); pass rule: all",
            set.len()
        ),
    ));
    Ok(out)
}

fn str_field<'a>(keys: &'a [(String, Value)], key: &str) -> Option<&'a str> {
    match get(keys, key) {
        Some(Value::Str(s)) => Some(s.as_str()),
        _ => None,
    }
}

/// Validates `registries/capsule/manifest.toml` and `registries/capsule/conclusions.toml` (`FMT-CAPSULE-1`) against
/// `RUN_INDEX.md` and actual workspace file bytes returned by `read_file`.
///
/// # Errors
/// Returns an error if `index`, `manifest_toml`, or `conclusions_toml` fails strict TOML/index parsing.
pub fn check_capsule_ledger(
    index: &str,
    manifest_toml: &str,
    conclusions_toml: &str,
    mut read_file: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Result<CheckRun, String> {
    let set = recompute_set(index)?;
    let pinned_by_script: BTreeMap<&str, &str> =
        set.iter().map(|p| (p.script.as_str(), p.twelve.as_str())).collect();

    let manifest = toml::parse(manifest_toml)?;
    let conclusions = toml::parse(conclusions_toml)?;
    let mut out = CheckRun::default();

    // 1. Validate manifest top-level fields and closed vocabularies.
    if str_field(&manifest.top, "schema") != Some("FMT-CAPSULE-1") {
        out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: schema must be \"FMT-CAPSULE-1\"")));
    }
    if !matches!(get(&manifest.top, "schema_version"), Some(Value::Int(1))) {
        out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: schema_version must be 1")));
    }
    if str_field(&manifest.top, "conclusions") != Some(CAPSULE_CONCLUSIONS) {
        out.violations.push(violation(
            SCHEMA,
            format!("{CAPSULE_MANIFEST}: conclusions must be \"{CAPSULE_CONCLUSIONS}\""),
        ));
    }
    match get(&manifest.top, "evidence_kinds") {
        Some(Value::Arr(kinds))
            if kinds.len() == EVIDENCE_KINDS.len()
                && kinds.iter().zip(EVIDENCE_KINDS).all(|(a, b)| a == b) => {}
        _ => out.violations.push(violation(
            SCHEMA,
            format!("{CAPSULE_MANIFEST}: evidence_kinds must match the 5 closed §36.5 kinds"),
        )),
    }
    match get(&manifest.top, "statuses") {
        Some(Value::Arr(st))
            if st.len() == CONCLUSION_STATUSES.len()
                && st.iter().zip(CONCLUSION_STATUSES).all(|(a, b)| a == b) => {}
        _ => out.violations.push(violation(
            SCHEMA,
            format!("{CAPSULE_MANIFEST}: statuses must be [\"changed\", \"survived\", \"unsupported\"]"),
        )),
    }
    if let (Some(ri_path), Some(ri_sha)) =
        (str_field(&manifest.top, "run_index"), str_field(&manifest.top, "run_index_sha256"))
    {
        let expected_index = format!("{SCRIPTS}/RUN_INDEX.md");
        if ri_path != expected_index {
            out.violations.push(violation(
                SCHEMA,
                format!("{CAPSULE_MANIFEST}: run_index must be {expected_index:?}, got {ri_path:?}"),
            ));
        }
        if !hex64_lower(ri_sha) {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: invalid run_index_sha256 {ri_sha:?}")));
        } else {
            match read_file(ri_path) {
                None => out.violations.push(violation(DIGEST, format!("{CAPSULE_MANIFEST}: missing {ri_path}"))),
                Some(bytes) => {
                    let actual = digest64(&bytes);
                    if actual != ri_sha {
                        out.violations.push(violation(
                            DIGEST,
                            format!("{CAPSULE_MANIFEST}: {ri_path} sha256 {actual} != pinned {ri_sha}"),
                        ));
                    }
                }
            }
        }
    } else {
        out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: missing run_index or run_index_sha256")));
    }

    // 2. Verify all 8 GPR disposition files in manifest.toml.
    let mut seen_parts = BTreeSet::new();
    let mut seen_disp_paths = BTreeSet::new();
    for (table, keys) in &manifest.tables {
        if table != "disposition" {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: unexpected table [[{table}]]")));
            continue;
        }
        let Some(part) = str_field(keys, "part") else {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: disposition row missing `part`")));
            continue;
        };
        let Some(path) = str_field(keys, "path") else {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: disposition {part} missing `path`")));
            continue;
        };
        let Some(sha) = str_field(keys, "sha256") else {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: disposition {part} missing `sha256`")));
            continue;
        };
        if !seen_parts.insert(part.to_owned()) {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: duplicate disposition part {part}")));
        }
        if !seen_disp_paths.insert(path.to_owned()) {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: duplicate disposition path {path}")));
        }
        if !hex64_lower(sha) {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_MANIFEST}: disposition {part} bad sha256 {sha:?}")));
            continue;
        }
        match read_file(path) {
            None => out.violations.push(violation(DIGEST, format!("{CAPSULE_MANIFEST}: missing {path}"))),
            Some(bytes) => {
                let actual = digest64(&bytes);
                if actual != sha {
                    out.violations.push(violation(
                        DIGEST,
                        format!("{CAPSULE_MANIFEST}: {path} sha256 {actual} != pinned {sha}"),
                    ));
                }
            }
        }
    }
    for req_part in REQUIRED_DISPOSITION_PARTS {
        if !seen_parts.contains(req_part) {
            out.violations.push(violation(
                UNLISTED,
                format!("{CAPSULE_MANIFEST}: missing required GPR disposition part {req_part}"),
            ));
        }
    }

    // 3. Validate conclusions.toml rows, source SHA-256s, script digests, and required coverage.
    if str_field(&conclusions.top, "schema") != Some("FMT-CAPSULE-1") {
        out.violations.push(violation(SCHEMA, format!("{CAPSULE_CONCLUSIONS}: schema must be \"FMT-CAPSULE-1\"")));
    }
    if !matches!(get(&conclusions.top, "schema_version"), Some(Value::Int(1))) {
        out.violations.push(violation(SCHEMA, format!("{CAPSULE_CONCLUSIONS}: schema_version must be 1")));
    }
    let mut seen_ids = BTreeSet::new();
    let mut seen_fixtures = BTreeSet::new();
    let mut covered_scripts = BTreeSet::new();
    let mut status_counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut total_rows = 0usize;

    for (table, keys) in &conclusions.tables {
        if table != "conclusion" {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_CONCLUSIONS}: unexpected table [[{table}]]")));
            continue;
        }
        total_rows += 1;
        let id = str_field(keys, "id").unwrap_or("<missing>");
        if id == "<missing>" || id.trim().is_empty() {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_CONCLUSIONS}: row without non-empty `id`")));
            continue;
        }
        if !seen_ids.insert(id.to_owned()) {
            out.violations.push(violation(SCHEMA, format!("{CAPSULE_CONCLUSIONS}: duplicate conclusion id {id}")));
        }

        for req in ["section", "old_conclusion", "revised_claim", "fixture", "expected_output", "source"] {
            if str_field(keys, req).is_none_or(|v| v.trim().is_empty()) {
                out.violations.push(violation(SCHEMA, format!("{id}: missing non-empty `{req}`")));
            }
        }
        if let Some(fx) = str_field(keys, "fixture") {
            seen_fixtures.insert(fx.to_owned());
        }

        match str_field(keys, "status") {
            Some(s) if CONCLUSION_STATUSES.contains(&s) => {
                *status_counts.entry(s).or_default() += 1;
            }
            other => out.violations.push(violation(
                SCHEMA,
                format!("{id}: status {other:?} not in {CONCLUSION_STATUSES:?}"),
            )),
        }

        let kind = str_field(keys, "evidence_kind");
        match kind {
            Some(k) if EVIDENCE_KINDS.contains(&k) => {}
            other => out.violations.push(violation(
                SCHEMA,
                format!("{id}: evidence_kind {other:?} not in {EVIDENCE_KINDS:?}"),
            )),
        }

        match (str_field(keys, "source"), str_field(keys, "source_sha256")) {
            (Some(src), Some(sha)) if hex64_lower(sha) => match read_file(src) {
                None => out.violations.push(violation(DIGEST, format!("{id}: source {src} missing"))),
                Some(bytes) => {
                    let actual = digest64(&bytes);
                    if actual != sha {
                        out.violations.push(violation(
                            DIGEST,
                            format!("{id}: source {src} sha256 {actual} != pinned {sha}"),
                        ));
                    }
                }
            },
            _ => out.violations.push(violation(SCHEMA, format!("{id}: missing source or 64-hex source_sha256"))),
        }

        let script = str_field(keys, "script").unwrap_or("");
        let script_digest = str_field(keys, "script_digest_12").unwrap_or("");
        if script.is_empty() && !script_digest.is_empty() {
            out.violations.push(violation(
                SCHEMA,
                format!("{id}: script_digest_12 must be empty when script is empty"),
            ));
        }
        if kind == Some("NumericallyReproduced") && (script.is_empty() || script_digest.is_empty()) {
            out.violations.push(violation(
                SCHEMA,
                format!("{id}: NumericallyReproduced entry must name a RUN_INDEX script and script_digest_12"),
            ));
        }
        if !script.is_empty() {
            if let Some(src) = str_field(keys, "source") {
                let prefix = format!("{SCRIPTS}/");
                if let Some(rel_script) = src.strip_prefix(&prefix)
                    && rel_script != script
                {
                    out.violations.push(violation(
                        SCHEMA,
                        format!("{id}: source {src:?} does not match script {script:?}"),
                    ));
                }
            }
            match pinned_by_script.get(script) {
                None => out.violations.push(violation(
                    SCHEMA,
                    format!("{id}: script {script:?} is not in RUN_INDEX.md recompute set"),
                )),
                Some(pinned12) => {
                    if script_digest != *pinned12 {
                        out.violations.push(violation(
                            DIGEST,
                            format!("{id}: script {script} digest {script_digest:?} != RUN_INDEX pinned {pinned12:?}"),
                        ));
                    } else if kind == Some("NumericallyReproduced") {
                        covered_scripts.insert(script.to_owned());
                    }
                }
            }
        }
    }

    for req_id in REQUIRED_CAPSULE_IDS {
        if !seen_ids.contains(req_id) {
            out.violations.push(violation(
                UNLISTED,
                format!("{CAPSULE_CONCLUSIONS}: required old conclusion {req_id} is unlisted"),
            ));
        }
    }
    for req_fx in REQUIRED_FIXTURES {
        if !seen_fixtures.contains(req_fx) {
            out.violations.push(violation(
                UNLISTED,
                format!("{CAPSULE_CONCLUSIONS}: required §36.5 counterexample fixture {req_fx} is unlisted"),
            ));
        }
    }
    for p in &set {
        if !covered_scripts.contains(&p.script) {
            out.violations.push(violation(
                UNCOVERED,
                format!("{CAPSULE_CONCLUSIONS}: RUN_INDEX.md script {} has no NumericallyReproduced conclusion row", p.script),
            ));
        }
    }

    let changed = status_counts.get("changed").copied().unwrap_or(0);
    let survived = status_counts.get("survived").copied().unwrap_or(0);
    let unsupported = status_counts.get("unsupported").copied().unwrap_or(0);
    out.step(
        "capsule-ledger",
        format!(
            "{total_rows} conclusions verified ({changed} changed, {survived} survived, {unsupported} unsupported); {}/{} §36.5 fixtures; {}/{} RUN_INDEX scripts; {}/{} dispositions",
            REQUIRED_FIXTURES.iter().filter(|f| seen_fixtures.contains(**f)).count(),
            REQUIRED_FIXTURES.len(),
            covered_scripts.len(),
            set.len(),
            seen_parts.len(),
            REQUIRED_DISPOSITION_PARTS.len()
        ),
    );
    out.arith.push((
        "ledger".to_owned(),
        format!(
            "FMT-CAPSULE-1 ledger: {total_rows} conclusions ({changed} changed, {survived} survived, {unsupported} unsupported), {}/{} required conclusions listed, {}/{} §36.5 fixtures covered, {}/{} RUN_INDEX scripts covered, {}/{} GPR dispositions pinned; violations: {}; pass rule: 0",
            REQUIRED_CAPSULE_IDS.iter().filter(|id| seen_ids.contains(**id)).count(),
            REQUIRED_CAPSULE_IDS.len(),
            REQUIRED_FIXTURES.iter().filter(|f| seen_fixtures.contains(**f)).count(),
            REQUIRED_FIXTURES.len(),
            covered_scripts.len(),
            set.len(),
            seen_parts.len(),
            REQUIRED_DISPOSITION_PARTS.len(),
            out.violations.len()
        ),
    ));
    Ok(out)
}

/// Complete `GATE-CAPSULE-01` run combining script reproduction ([`check_capsule`]) and `FMT-CAPSULE-1` conclusion
/// ledger verification ([`check_capsule_ledger`]).
///
/// # Errors
/// Returns an error if the run index or capsule registries fail parsing.
pub fn check_capsule_full(
    index: &str,
    manifest_toml: &str,
    conclusions_toml: &str,
    python: &str,
    run: impl FnMut(&str) -> Outcome,
    read_file: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Result<CheckRun, String> {
    let mut repro = check_capsule(index, python, run)?;
    let ledger = check_capsule_ledger(index, manifest_toml, conclusions_toml, read_file)?;
    repro.steps.extend(ledger.steps);
    repro.arith.extend(ledger.arith);
    repro.violations.extend(ledger.violations);
    Ok(repro)
}

/// Runs `python3 -I -S <root>/<SCRIPTS>/<script>` from `root` and returns its outcome.
#[must_use]
pub fn run_script(root: &std::path::Path, script: &str) -> Outcome {
    let path = root.join(SCRIPTS).join(script);
    if !path.is_file() {
        return None;
    }
    let out = match std::process::Command::new("python3").args(["-I", "-S"]).arg(&path).current_dir(root).output() {
        Ok(o) => o,
        Err(e) => return Some(Err(format!("python3 could not start: {e}"))),
    };
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Some(Err(format!("exited {}: {}", out.status, err.lines().last().unwrap_or(""))));
    }
    Some(Ok(out.stdout))
}

/// The interpreter's version, as `python3 X.Y.Z`, or `python3 (version unknown)`.
#[must_use]
pub fn python_version() -> String {
    std::process::Command::new("python3")
        .args(["-I", "-S", "-c", "import sys; print(sys.version.split()[0])"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map_or_else(|| "python3 (version unknown)".to_owned(), |o| format!("python3 {}", String::from_utf8_lossy(&o.stdout).trim()))
}
