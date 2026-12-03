//! Strict, zero-dependency `FMT-ENV-1` envelope and epistemic decoder (plan §11.3–§11.4, §29.5; IR-26 L1).
//!
//! Enforces:
//! - Duplicate object keys at any depth refuse [`RefusalCode::NonCanonicalExactInteger`] (code 175, exit 3).
//! - Exact integers cross JSON as canonical decimal strings (`-?(0|[1-9][0-9]*)`, never `-0`, `+`, whitespace,
//!   leading zeros, exponents, or JSON numbers); violations refuse 175, overflow refuses 172.
//! - Every normative field has exactly one location (IR-26 L1): top-level `flags`, `epistemic.{world,next_actions,
//!   refusal,exit,effect_state,flags}`, and `refusal.{exit,effect_state}` are rejected on decode.
//! - Exit 1 is never admitted; exit 9 holds if and only if `effect_state.state == "unknown"`;
//!   `partial_recoverable` is admitted only with code 240.
//! - `epistemic.no_claim` must pass [`NoClaimFlags::verify`] (all 8 flags present and false, else code 400).

use crate::Json;
use fconc_core::claim::{EvidenceClassKind, EvidenceOrigin};
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::{EffectState, RefusalCode};
use fconc_core::units::wire::parse_exact;
use std::fmt;

/// The 14 normative top-level keys of `FMT-ENV-1` in wire order.
pub const ENVELOPE_KEYS: [&str; 14] = [
    "v",
    "contract_version",
    "verb",
    "status",
    "exit",
    "world",
    "anchor",
    "data",
    "epistemic",
    "effect_state",
    "refusal",
    "next_actions",
    "receipts",
    "x-fconc-untrusted",
];

/// Optional lane extension keys admitted beside `data` on data-lane / twin / observe verbs (P2 §11.3; P4 §29.5).
pub const LANE_EXTENSION_KEYS: [&str; 6] = [
    "obligations",
    "conf",
    "data_identifiability",
    "posterior_contraction",
    "empirical_calibration",
    "warnings",
];

/// Optional named extension blocks admitted at top level in order (P4 §29.5).
pub const EXTENSION_KEYS: [&str; 5] = ["provenance", "substrate", "seam", "fa", "gym"];

/// The 12 normative keys of `Epistemic` in struct order (P2 §11.3).
pub const EPISTEMIC_KEYS: [&str; 12] = [
    "decision_grade",
    "weakest_class",
    "origins",
    "validity_ok",
    "states",
    "uu",
    "calibration",
    "families",
    "absence",
    "determinations",
    "non_decision_reasons",
    "no_claim",
];

/// The 12 normative keys of `refusal` in wire order (P2 §11.3 + P4 §29.5).
pub const REFUSAL_KEYS: [&str; 12] = [
    "code",
    "name",
    "fix_cmd",
    "also_failed",
    "retryable",
    "what",
    "where",
    "why",
    "requires_input",
    "fix_hint",
    "alternatives",
    "docs",
];

/// Closed wire names for `EvidenceOrigin` (single-source-of-truth parity with `fconc_core::claim::EvidenceOrigin`).
const EVIDENCE_ORIGINS: [&str; 6] = [
    EvidenceOrigin::Synthetic.name(),
    EvidenceOrigin::ObservedPublic.name(),
    EvidenceOrigin::ObservedTenant.name(),
    EvidenceOrigin::Experiment.name(),
    EvidenceOrigin::HistoricalObservation.name(),
    EvidenceOrigin::CounterfactualInference.name(),
];

/// Closed wire names for `Reason` in declaration order (P2 §11.3, INV-ENV-1).
const REASONS: [&str; 8] = [
    "refusal_fired",
    "claim_not_known_or_estimated",
    "unmodeled_risk_missing",
    "class_below_modelled_calibrated",
    "outside_validity_support",
    "synthetic_origin",
    "miscalibrated_in_stratum",
    "world_not_real",
];

/// Closed wire names for `CalibrationFlag` `kind` tag.
const CALIBRATION_KINDS: [&str; 4] = [
    "NotAssessed",
    "InsufficientEvidence",
    "Calibrated",
    "Miscalibrated",
];

/// Closed wire names for `WorldKind` (parity with `fconc_core::claim::ExecutionMode`).
const WORLD_KINDS: [&str; 4] = ["Sim", "Replay", "Shadow", "Real"];

/// Closed wire names for `UuComponent` `kind` tag (parity with `fconc_core::uu::UuComponent`).
const UU_COMPONENT_KINDS: [&str; 6] = [
    "RefClass",
    "MissingMass",
    "StressBound",
    "SetValued",
    "FlipMargin",
    "NotDecisionRelevant",
];

/// Closed wire names for `CombineRule` (parity with `fconc_core::uu::CombineRule`).
const UU_COMBINE_RULES: [&str; 4] = ["UnionBound", "MaxOf", "JointWorstCase", "NotCombinable"];

/// Closed wire exit classes (never 1).
const VALID_EXITS: [u8; 10] = [0, 2, 3, 4, 5, 6, 7, 8, 9, 10];

/// Why decoding a `FMT-ENV-1` envelope or fragment failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireDecodeError {
    /// Registered refusal code when the failure maps to one (175, 172, 400), or `None` for exit-8 schema errors.
    pub refusal: Option<RefusalCode>,
    /// Closed CLI exit class for this failure (3 or 8; never 1).
    pub exit: u8,
    /// Human- and agent-readable path/reason.
    pub detail: String,
}

impl WireDecodeError {
    /// A refusal-backed decode failure (e.g. 175 for duplicate key / non-canonical exact int, 400 for flags).
    #[must_use]
    pub fn refused(code: RefusalCode, detail: impl Into<String>) -> Self {
        Self { refusal: Some(code), exit: code.exit(), detail: detail.into() }
    }

    /// A schema or second-location verification failure (exit 8).
    #[must_use]
    pub fn verification(detail: impl Into<String>) -> Self {
        Self { refusal: None, exit: 8, detail: detail.into() }
    }
}

impl fmt::Display for WireDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.refusal {
            Some(code) => write!(f, "{code} (exit {}): {}", self.exit, self.detail),
            None => write!(f, "envelope verification failed (exit {}): {}", self.exit, self.detail),
        }
    }
}

impl std::error::Error for WireDecodeError {}

/// A validated `FMT-ENV-1` envelope decoded from JSON bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedEnvelope {
    /// Envelope schema version (`1`).
    pub v: u8,
    /// Contract semantic version (`"1.1.0"`).
    pub contract_version: String,
    /// Registered verb name.
    pub verb: String,
    /// Top-level status (`ok | degraded | refused | failed`).
    pub status: String,
    /// Closed exit class (never 1).
    pub exit: u8,
    /// World kind (`Sim | Shadow | Real`).
    pub world_kind: String,
    /// Top-level `effect_state.state`.
    pub effect_state: EffectState,
    /// Top-level `refusal.code` when `refusal` is non-null.
    pub refusal_code: Option<RefusalCode>,
    /// Validated `epistemic` block.
    pub epistemic: DecodedEpistemic,
    /// Number of `next_actions` entries.
    pub next_actions_count: usize,
    /// Number of `receipts` entries.
    pub receipts_count: usize,
    /// Original parsed JSON tree (duplicate-free, exact-integer validated).
    pub raw: Json,
}

/// A validated `Epistemic` block decoded from `FMT-ENV-1` or `FX-ENV-EPI-01`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedEpistemic {
    /// Whether `decision_grade` is true.
    pub decision_grade: bool,
    /// Validated `EvidenceClassKind` name.
    pub weakest_class: String,
    /// Validated `EvidenceOrigin` names.
    pub origins: Vec<String>,
    /// Whether `validity_ok` is true.
    pub validity_ok: bool,
    /// Validated `CalibrationFlag` kind.
    pub calibration_kind: String,
    /// Validated `non_decision_reasons` in declaration order.
    pub non_decision_reasons: Vec<String>,
    /// Proof that all eight `no_claim` flags were present and false.
    pub no_claim: NoClaimFlags,
}

/// Parses strict JSON, mapping duplicate keys to `NonCanonicalExactInteger` (175, exit 3) and syntax errors to exit 8.
pub fn parse_strict_json(input: &str) -> Result<Json, WireDecodeError> {
    Json::parse(input).map_err(|err| {
        if err.msg == "duplicate key" {
            WireDecodeError::refused(RefusalCode::NonCanonicalExactInteger, format!("duplicate JSON key at byte {}", err.pos))
        } else {
            WireDecodeError::verification(format!("malformed JSON ({err})"))
        }
    })
}

/// Parses a JSON value as a canonical decimal-string `i128` (never a JSON number; ADR-UNIT-14 / ADR-SURF-06).
pub fn parse_exact_i128(value: &Json, field: &str) -> Result<i128, WireDecodeError> {
    match value {
        Json::Str(s) => parse_exact(s).map_err(|e| WireDecodeError::refused(e.code, format!("{field}: {}", e.detail))),
        Json::Int(_) => Err(WireDecodeError::refused(
            RefusalCode::NonCanonicalExactInteger,
            format!("{field}: exact integer must be a canonical decimal string, not a JSON number"),
        )),
        _ => Err(WireDecodeError::refused(
            RefusalCode::NonCanonicalExactInteger,
            format!("{field}: expected canonical decimal string"),
        )),
    }
}

/// Parses a JSON value as a canonical decimal-string `i64` (overflow refuses code 172).
pub fn parse_exact_i64(value: &Json, field: &str) -> Result<i64, WireDecodeError> {
    let v = parse_exact_i128(value, field)?;
    i64::try_from(v).map_err(|_| {
        WireDecodeError::refused(
            RefusalCode::QuantityOverflow,
            format!("{field}: {v} overflows i64"),
        )
    })
}

/// Parses a JSON value as a canonical decimal-string `u64` (negative refuses 175, overflow refuses 172).
pub fn parse_exact_u64(value: &Json, field: &str) -> Result<u64, WireDecodeError> {
    let v = parse_exact_i128(value, field)?;
    if v < 0 {
        return Err(WireDecodeError::refused(
            RefusalCode::NonCanonicalExactInteger,
            format!("{field}: unsigned integer cannot be negative ({v})"),
        ));
    }
    u64::try_from(v).map_err(|_| {
        WireDecodeError::refused(
            RefusalCode::QuantityOverflow,
            format!("{field}: {v} overflows u64"),
        )
    })
}

/// Parses a JSON value as a canonical decimal-string `u32` (negative refuses 175, overflow refuses 172).
pub fn parse_exact_u32(value: &Json, field: &str) -> Result<u32, WireDecodeError> {
    let v = parse_exact_i128(value, field)?;
    if v < 0 {
        return Err(WireDecodeError::refused(
            RefusalCode::NonCanonicalExactInteger,
            format!("{field}: unsigned integer cannot be negative ({v})"),
        ));
    }
    u32::try_from(v).map_err(|_| {
        WireDecodeError::refused(
            RefusalCode::QuantityOverflow,
            format!("{field}: {v} overflows u32"),
        )
    })
}

/// Parses a JSON value as a canonical decimal-string `u16` (negative refuses 175, overflow refuses 172).
pub fn parse_exact_u16(value: &Json, field: &str) -> Result<u16, WireDecodeError> {
    let v = parse_exact_i128(value, field)?;
    if v < 0 {
        return Err(WireDecodeError::refused(
            RefusalCode::NonCanonicalExactInteger,
            format!("{field}: unsigned integer cannot be negative ({v})"),
        ));
    }
    u16::try_from(v).map_err(|_| {
        WireDecodeError::refused(
            RefusalCode::QuantityOverflow,
            format!("{field}: {v} overflows u16"),
        )
    })
}

/// Checks whether `s` is a valid `RegistryRef` (`registries/<name>.toml#<fragment>`).
#[must_use]
pub fn is_valid_registry_ref(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("registries/") else { return false };
    let Some((file, frag)) = rest.split_once('#') else { return false };
    file.ends_with(".toml")
        && file.len() > ".toml".len()
        && !frag.is_empty()
        && !file.contains(':')
        && !file.contains("..")
}

fn require_obj<'a>(value: &'a Json, path: &str) -> Result<&'a [(String, Json)], WireDecodeError> {
    match value {
        Json::Obj(pairs) => Ok(pairs),
        _ => Err(WireDecodeError::verification(format!("{path}: expected JSON object"))),
    }
}

fn require_str<'a>(value: &'a Json, path: &str) -> Result<&'a str, WireDecodeError> {
    match value {
        Json::Str(s) => Ok(s.as_str()),
        _ => Err(WireDecodeError::verification(format!("{path}: expected string"))),
    }
}

fn require_bool(value: &Json, path: &str) -> Result<bool, WireDecodeError> {
    match value {
        Json::Bool(b) => Ok(*b),
        _ => Err(WireDecodeError::verification(format!("{path}: expected boolean"))),
    }
}

fn require_arr<'a>(value: &'a Json, path: &str) -> Result<&'a [Json], WireDecodeError> {
    match value {
        Json::Arr(items) => Ok(items),
        _ => Err(WireDecodeError::verification(format!("{path}: expected array"))),
    }
}

fn require_exact_keys(
    pairs: &[(String, Json)],
    expected: &[&str],
    path: &str,
) -> Result<(), WireDecodeError> {
    if pairs.len() != expected.len() {
        let got: Vec<&str> = pairs.iter().map(|(k, _)| k.as_str()).collect();
        return Err(WireDecodeError::verification(format!(
            "{path}: expected keys {expected:?}, got {got:?}"
        )));
    }
    for ((k, _), want) in pairs.iter().zip(expected.iter()) {
        if k != want {
            return Err(WireDecodeError::verification(format!(
                "{path}: expected key {want:?} in wire order, got {k:?}"
            )));
        }
    }
    Ok(())
}

fn get_field<'a>(pairs: &'a [(String, Json)], key: &str, path: &str) -> Result<&'a Json, WireDecodeError> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or_else(|| WireDecodeError::verification(format!("{path}: missing required field {key:?}")))
}

fn parse_refusal_code_str(s: &str, path: &str) -> Result<RefusalCode, WireDecodeError> {
    let rest = s
        .strip_prefix("FCONC-REF-")
        .ok_or_else(|| WireDecodeError::verification(format!("{path}: {s:?} must start with FCONC-REF-")))?;
    if rest.len() != 3 || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return Err(WireDecodeError::verification(format!("{path}: {s:?} must have 3 digits")));
    }
    let num: u16 = rest
        .parse()
        .map_err(|_| WireDecodeError::verification(format!("{path}: invalid refusal code {s:?}")))?;
    RefusalCode::from_number(num)
        .ok_or_else(|| WireDecodeError::verification(format!("{path}: unregistered refusal code {s:?}")))
}

fn decode_action(value: &Json, path: &str) -> Result<(), WireDecodeError> {
    let pairs = require_obj(value, path)?;
    require_exact_keys(pairs, &["verb", "argv", "why", "unlocks"], path)?;
    let verb = require_str(&pairs[0].1, &format!("{path}.verb"))?;
    if verb.is_empty() {
        return Err(WireDecodeError::verification(format!("{path}.verb must be non-empty")));
    }
    for (i, arg) in require_arr(&pairs[1].1, &format!("{path}.argv"))?.iter().enumerate() {
        require_str(arg, &format!("{path}.argv[{i}]"))?;
    }
    let why = require_str(&pairs[2].1, &format!("{path}.why"))?;
    if why.is_empty() {
        return Err(WireDecodeError::verification(format!("{path}.why must be non-empty")));
    }
    for (i, u) in require_arr(&pairs[3].1, &format!("{path}.unlocks"))?.iter().enumerate() {
        require_str(u, &format!("{path}.unlocks[{i}]"))?;
    }
    Ok(())
}

fn decode_fix_cmd(value: &Json, path: &str) -> Result<(), WireDecodeError> {
    if matches!(value, Json::Null) {
        return Ok(());
    }
    let pairs = require_obj(value, path)?;
    require_exact_keys(pairs, &["verb", "argv"], path)?;
    let verb = require_str(&pairs[0].1, &format!("{path}.verb"))?;
    if verb.is_empty() {
        return Err(WireDecodeError::verification(format!("{path}.verb must be non-empty")));
    }
    for (i, arg) in require_arr(&pairs[1].1, &format!("{path}.argv"))?.iter().enumerate() {
        require_str(arg, &format!("{path}.argv[{i}]"))?;
    }
    Ok(())
}

fn decode_uu(value: &Json, path: &str) -> Result<bool, WireDecodeError> {
    if matches!(value, Json::Null) {
        return Ok(false);
    }
    let pairs = require_obj(value, path)?;
    require_exact_keys(pairs, &["components", "combine"], path)?;
    let comps = require_arr(&pairs[0].1, &format!("{path}.components"))?;
    if comps.is_empty() {
        return Err(WireDecodeError::refused(
            RefusalCode::UuMissing,
            format!("{path}.components must contain at least one UuComponent"),
        ));
    }
    for (i, comp) in comps.iter().enumerate() {
        let cp = format!("{path}.components[{i}]");
        let cpairs = require_obj(comp, &cp)?;
        let kind = require_str(get_field(cpairs, "kind", &cp)?, &format!("{cp}.kind"))?;
        if !UU_COMPONENT_KINDS.contains(&kind) {
            return Err(WireDecodeError::verification(format!(
                "{cp}.kind: invalid UuComponent kind {kind:?}"
            )));
        }
        if kind == "FlipMargin" {
            let flips = require_obj(get_field(cpairs, "flips_if", &cp)?, &format!("{cp}.flips_if"))?;
            require_exact_keys(flips, &["input", "threshold_q", "decision"], &format!("{cp}.flips_if"))?;
            require_str(&flips[0].1, &format!("{cp}.flips_if.input"))?;
            let _ = parse_exact_i128(&flips[1].1, &format!("{cp}.flips_if.threshold_q"))?;
            require_str(&flips[2].1, &format!("{cp}.flips_if.decision"))?;
        }
    }
    let combine = require_str(&pairs[1].1, &format!("{path}.combine"))?;
    if !UU_COMBINE_RULES.contains(&combine) {
        return Err(WireDecodeError::verification(format!(
            "{path}.combine: invalid CombineRule {combine:?}"
        )));
    }
    Ok(true)
}

fn decode_determinations(value: &Json, path: &str) -> Result<(), WireDecodeError> {
    let arr = require_arr(value, path)?;
    for (i, item) in arr.iter().enumerate() {
        let ip = format!("{path}[{i}]");
        let pairs = require_obj(item, &ip)?;
        let kind = require_str(get_field(pairs, "kind", &ip)?, &format!("{ip}.kind"))?;
        if matches!(kind, "Model" | "External" | "Rule" | "Measurement") {
            // Newtype enum variants carry their payload strictly under `value` (ADR-GUARD-07).
            require_exact_keys(pairs, &["kind", "value"], &ip)?;
            if matches!(pairs[1].1, Json::Null) {
                return Err(WireDecodeError::verification(format!("{ip}.value must be non-null")));
            }
        } else if pairs.iter().any(|(k, _)| k == "0") {
            return Err(WireDecodeError::verification(format!(
                "{ip}: tuple-indexed newtype payload \"0\" is forbidden; use \"value\""
            )));
        }
    }
    Ok(())
}

/// Strictly decodes an `Epistemic` JSON object (enforcing ADR-GUARD-06, ADR-GUARD-07, INV-ENV-1/2, IR-26 L1).
pub fn decode_epistemic(value: &Json) -> Result<DecodedEpistemic, WireDecodeError> {
    let pairs = require_obj(value, "epistemic")?;
    for (k, _) in pairs {
        if matches!(k.as_str(), "world" | "next_actions" | "refusal" | "exit" | "effect_state" | "flags") {
            return Err(WireDecodeError::verification(format!(
                "epistemic.{k}: forbidden second-location field inside epistemic (IR-26 L1)"
            )));
        }
    }
    require_exact_keys(pairs, &EPISTEMIC_KEYS, "epistemic")?;

    let decision_grade = require_bool(&pairs[0].1, "epistemic.decision_grade")?;
    let weakest_class = require_str(&pairs[1].1, "epistemic.weakest_class")?;
    let parsed_class = EvidenceClassKind::from_name(weakest_class).ok_or_else(|| {
        WireDecodeError::verification(format!(
            "epistemic.weakest_class: invalid EvidenceClassKind {weakest_class:?}"
        ))
    })?;
    let origins_arr = require_arr(&pairs[2].1, "epistemic.origins")?;
    let mut origins = Vec::with_capacity(origins_arr.len());
    for (i, item) in origins_arr.iter().enumerate() {
        let s = require_str(item, &format!("epistemic.origins[{i}]"))?;
        if !EVIDENCE_ORIGINS.contains(&s) {
            return Err(WireDecodeError::verification(format!(
                "epistemic.origins[{i}]: invalid EvidenceOrigin {s:?}"
            )));
        }
        origins.push(s.to_owned());
    }
    let validity_ok = require_bool(&pairs[3].1, "epistemic.validity_ok")?;
    let states = require_arr(&pairs[4].1, "epistemic.states")?;
    for (i, item) in states.iter().enumerate() {
        match item {
            Json::Str(s) if !s.is_empty() => {}
            Json::Obj(sp) if !sp.is_empty() => {}
            _ => {
                return Err(WireDecodeError::verification(format!(
                    "epistemic.states[{i}]: expected non-empty string or object"
                )));
            }
        }
    }
    let uu_present = decode_uu(&pairs[5].1, "epistemic.uu")?;

    let cal_pairs = require_obj(&pairs[6].1, "epistemic.calibration")?;
    let cal_kind = require_str(get_field(cal_pairs, "kind", "epistemic.calibration")?, "epistemic.calibration.kind")?;
    if !CALIBRATION_KINDS.contains(&cal_kind) {
        return Err(WireDecodeError::verification(format!(
            "epistemic.calibration.kind: invalid CalibrationFlag {cal_kind:?}"
        )));
    }

    let _families = require_arr(&pairs[7].1, "epistemic.families")?;
    let _absence = require_arr(&pairs[8].1, "epistemic.absence")?;
    decode_determinations(&pairs[9].1, "epistemic.determinations")?;

    let reasons_arr = require_arr(&pairs[10].1, "epistemic.non_decision_reasons")?;
    let mut non_decision_reasons = Vec::with_capacity(reasons_arr.len());
    let mut last_rank: Option<usize> = None;
    for (i, item) in reasons_arr.iter().enumerate() {
        let s = require_str(item, &format!("epistemic.non_decision_reasons[{i}]"))?;
        let Some(rank) = REASONS.iter().position(|r| *r == s) else {
            return Err(WireDecodeError::verification(format!(
                "epistemic.non_decision_reasons[{i}]: invalid snake_case Reason {s:?}"
            )));
        };
        if let Some(prev) = last_rank
            && rank <= prev
        {
            return Err(WireDecodeError::verification(format!(
                "epistemic.non_decision_reasons[{i}]: reasons must be unique and in Reason declaration order"
            )));
        }
        last_rank = Some(rank);
        non_decision_reasons.push(s.to_owned());
    }

    // Bidirectional INV-ENV-1 cross-field epistemic invariants (parity with fconc_core::claim::EpistemicSummary).
    let has_reason = |r: &str| non_decision_reasons.iter().any(|x| x == r);
    if !states.is_empty() && !has_reason("claim_not_known_or_estimated") {
        return Err(WireDecodeError::verification(
            "epistemic: non-empty states requires \"claim_not_known_or_estimated\" in non_decision_reasons (INV-ENV-1)",
        ));
    }
    if uu_present == has_reason("unmodeled_risk_missing") {
        return Err(WireDecodeError::verification(
            "epistemic: \"unmodeled_risk_missing\" must appear iff uu is null (INV-ENV-1)",
        ));
    }
    if validity_ok == has_reason("outside_validity_support") {
        return Err(WireDecodeError::verification(
            "epistemic: \"outside_validity_support\" must appear iff validity_ok is false (INV-ENV-1)",
        ));
    }
    if parsed_class.at_least(EvidenceClassKind::ModelledCalibrated) == has_reason("class_below_modelled_calibrated") {
        return Err(WireDecodeError::verification(format!(
            "epistemic: \"class_below_modelled_calibrated\" must appear iff weakest_class ({weakest_class:?}) < ModelledCalibrated (INV-ENV-1)"
        )));
    }
    if (cal_kind == "Miscalibrated") != has_reason("miscalibrated_in_stratum") {
        return Err(WireDecodeError::verification(
            "epistemic: \"miscalibrated_in_stratum\" must appear iff calibration.kind == \"Miscalibrated\" (INV-ENV-1)",
        ));
    }
    if !origins.iter().any(|o| o == "Synthetic") && has_reason("synthetic_origin") {
        return Err(WireDecodeError::verification(
            "epistemic: \"synthetic_origin\" cannot appear when origins does not contain \"Synthetic\" (INV-ENV-1)",
        ));
    }
    if decision_grade != non_decision_reasons.is_empty() {
        return Err(WireDecodeError::verification(
            "epistemic: decision_grade must equal non_decision_reasons.is_empty() (INV-ENV-1)",
        ));
    }

    let no_claim = NoClaimFlags::verify(&pairs[11].1).map_err(|code| {
        WireDecodeError::refused(code, "epistemic.no_claim: all eight claim limits must be present and false")
    })?;

    Ok(DecodedEpistemic {
        decision_grade,
        weakest_class: weakest_class.to_owned(),
        origins,
        validity_ok,
        calibration_kind: cal_kind.to_owned(),
        non_decision_reasons,
        no_claim,
    })
}

/// Strictly decodes a standalone `FX-ENV-EPI-01` fragment (`{"epistemic": ...}`).
pub fn decode_epistemic_fragment(input: &str) -> Result<DecodedEpistemic, WireDecodeError> {
    let root = parse_strict_json(input)?;
    let pairs = require_obj(&root, "fragment")?;
    for (k, _) in pairs {
        if k == "flags" {
            return Err(WireDecodeError::verification(
                "top-level `flags` object is forbidden; claim limits live only at epistemic.no_claim",
            ));
        }
    }
    require_exact_keys(pairs, &["epistemic"], "fragment")?;
    decode_epistemic(&pairs[0].1)
}

/// Strictly decodes a `refusal` block, enforcing IR-26 L1 (no `exit` or `effect_state` inside `refusal`).
pub fn decode_refusal_block(value: &Json) -> Result<RefusalCode, WireDecodeError> {
    let pairs = require_obj(value, "refusal")?;
    for (k, _) in pairs {
        if matches!(k.as_str(), "exit" | "effect_state") {
            return Err(WireDecodeError::verification(format!(
                "refusal.{k}: forbidden second-location field inside refusal (IR-26 L1)"
            )));
        }
    }
    require_exact_keys(pairs, &REFUSAL_KEYS, "refusal")?;
    let code = parse_refusal_code_str(require_str(&pairs[0].1, "refusal.code")?, "refusal.code")?;
    let name = require_str(&pairs[1].1, "refusal.name")?;
    if name != code.name() {
        return Err(WireDecodeError::verification(format!(
            "refusal.name: {name:?} does not match registered name {:?} for {code}",
            code.name()
        )));
    }
    decode_fix_cmd(&pairs[2].1, "refusal.fix_cmd")?;
    for (i, item) in require_arr(&pairs[3].1, "refusal.also_failed")?.iter().enumerate() {
        let s = require_str(item, &format!("refusal.also_failed[{i}]"))?;
        let _ = parse_refusal_code_str(s, &format!("refusal.also_failed[{i}]"))?;
    }
    let _ = require_bool(&pairs[4].1, "refusal.retryable")?;
    let what = require_str(&pairs[5].1, "refusal.what")?;
    if what.is_empty() {
        return Err(WireDecodeError::verification("refusal.what must be non-empty"));
    }
    if !matches!(pairs[6].1, Json::Null) {
        let _ = require_str(&pairs[6].1, "refusal.where")?;
    }
    let why = require_str(&pairs[7].1, "refusal.why")?;
    if !is_valid_registry_ref(why) {
        return Err(WireDecodeError::verification(format!(
            "refusal.why: {why:?} must be a RegistryRef (registries/<file>.toml#<fragment>)"
        )));
    }
    for (i, item) in require_arr(&pairs[8].1, "refusal.requires_input")?.iter().enumerate() {
        let _ = require_str(item, &format!("refusal.requires_input[{i}]"))?;
    }
    if !matches!(pairs[9].1, Json::Null) {
        let _ = require_str(&pairs[9].1, "refusal.fix_hint")?;
    }
    for (i, alt) in require_arr(&pairs[10].1, "refusal.alternatives")?.iter().enumerate() {
        decode_action(alt, &format!("refusal.alternatives[{i}]"))?;
    }
    let docs = require_str(&pairs[11].1, "refusal.docs")?;
    if docs.is_empty() {
        return Err(WireDecodeError::verification("refusal.docs must be non-empty"));
    }
    Ok(code)
}

fn validate_data_perishability(data: &Json) -> Result<(), WireDecodeError> {
    let Some(perish) = data.get("perishability") else { return Ok(()) };
    let pairs = require_obj(perish, "data.perishability")?;
    for key in ["age_s", "limit_s", "remaining_s"] {
        if let Some(val) = perish.get(key) {
            let _ = parse_exact_i64(val, &format!("data.perishability.{key}"))?;
        }
    }
    if let Some(src) = perish.get("limit_source") {
        let spairs = require_obj(src, "data.perishability.limit_source")?;
        let kind = require_str(
            get_field(spairs, "kind", "data.perishability.limit_source")?,
            "data.perishability.limit_source.kind",
        )?;
        if kind.is_empty() {
            return Err(WireDecodeError::verification("data.perishability.limit_source.kind must be non-empty"));
        }
    }
    let _ = pairs;
    Ok(())
}

/// Strictly decodes and validates a complete `FMT-ENV-1` envelope from raw JSON text.
pub fn decode_envelope(input: &str) -> Result<DecodedEnvelope, WireDecodeError> {
    let raw = parse_strict_json(input)?;
    let pairs = require_obj(&raw, "envelope")?;

    // Reject banned legacy top-level keys explicitly before order checking.
    for (k, _) in pairs {
        if k == "flags" {
            return Err(WireDecodeError::verification(
                "top-level `flags` object is forbidden; claim limits live only at epistemic.no_claim",
            ));
        }
    }

    // Check that all 14 normative keys appear in exact wire order; allow registered lane/extension keys only.
    let mut norm_idx = 0usize;
    for (k, _) in pairs {
        if norm_idx < ENVELOPE_KEYS.len() && k == ENVELOPE_KEYS[norm_idx] {
            norm_idx += 1;
        } else if LANE_EXTENSION_KEYS.contains(&k.as_str()) || EXTENSION_KEYS.contains(&k.as_str()) {
            // Allowed extension block; cannot substitute for any normative key.
        } else if ENVELOPE_KEYS.contains(&k.as_str()) {
            return Err(WireDecodeError::verification(format!(
                "envelope: normative key {k:?} is out of wire order (expected {:?})",
                ENVELOPE_KEYS.get(norm_idx)
            )));
        } else {
            return Err(WireDecodeError::verification(format!(
                "envelope: unrecognized top-level field {k:?}"
            )));
        }
    }
    if norm_idx != ENVELOPE_KEYS.len() {
        return Err(WireDecodeError::verification(format!(
            "envelope: missing normative field {:?}",
            ENVELOPE_KEYS[norm_idx]
        )));
    }

    let v_val = get_field(pairs, "v", "envelope")?;
    let v = match v_val {
        Json::Int(1) => 1u8,
        _ => return Err(WireDecodeError::verification("envelope.v must be integer 1")),
    };
    let contract_version = require_str(get_field(pairs, "contract_version", "envelope")?, "envelope.contract_version")?;
    if contract_version != "1.1.0" {
        return Err(WireDecodeError::verification(format!(
            "envelope.contract_version must be \"1.1.0\", got {contract_version:?}"
        )));
    }
    let verb = require_str(get_field(pairs, "verb", "envelope")?, "envelope.verb")?;
    if verb.is_empty() {
        return Err(WireDecodeError::verification("envelope.verb must be non-empty"));
    }
    let status = require_str(get_field(pairs, "status", "envelope")?, "envelope.status")?;
    if !matches!(status, "ok" | "degraded" | "refused" | "failed") {
        return Err(WireDecodeError::verification(format!("envelope.status: invalid status {status:?}")));
    }
    let exit_raw = match get_field(pairs, "exit", "envelope")? {
        Json::Int(n) => u8::try_from(*n).map_err(|_| WireDecodeError::verification("envelope.exit out of u8 range"))?,
        _ => return Err(WireDecodeError::verification("envelope.exit must be a JSON integer")),
    };
    if exit_raw == 1 || !VALID_EXITS.contains(&exit_raw) {
        return Err(WireDecodeError::verification(format!(
            "envelope.exit: {exit_raw} is outside the closed exit classes (exit 1 is forbidden)"
        )));
    }

    // World block
    let world_pairs = require_obj(get_field(pairs, "world", "envelope")?, "world")?;
    require_exact_keys(world_pairs, &["kind", "instance", "tenant", "campaign", "effects_real", "clock"], "world")?;
    let world_kind = require_str(&world_pairs[0].1, "world.kind")?;
    if !WORLD_KINDS.contains(&world_kind) {
        return Err(WireDecodeError::verification(format!("world.kind: invalid WorldKind {world_kind:?}")));
    }
    let instance = require_str(&world_pairs[1].1, "world.instance")?;
    if instance.is_empty() {
        return Err(WireDecodeError::verification("world.instance must be non-empty"));
    }
    if !matches!(world_pairs[2].1, Json::Null) {
        let _ = require_str(&world_pairs[2].1, "world.tenant")?;
    }
    if !matches!(world_pairs[3].1, Json::Null) {
        let _ = require_str(&world_pairs[3].1, "world.campaign")?;
    }
    let effects_real = require_bool(&world_pairs[4].1, "world.effects_real")?;
    if world_kind != "Real" && effects_real {
        return Err(WireDecodeError::verification("world.effects_real must be false outside Real world"));
    }
    let clock_pairs = require_obj(&world_pairs[5].1, "world.clock")?;
    require_exact_keys(clock_pairs, &["now", "mode", "charged_us", "charge_rule"], "world.clock")?;
    let _ = parse_exact_i64(&clock_pairs[0].1, "world.clock.now")?;
    let clock_mode = require_str(&clock_pairs[1].1, "world.clock.mode")?;
    if !matches!(clock_mode, "paced" | "wall") {
        return Err(WireDecodeError::verification(format!("world.clock.mode: invalid mode {clock_mode:?}")));
    }
    let _ = parse_exact_u64(&clock_pairs[2].1, "world.clock.charged_us")?;
    let charge_rule = require_str(&clock_pairs[3].1, "world.clock.charge_rule")?;
    if !is_valid_registry_ref(charge_rule) {
        return Err(WireDecodeError::verification(format!(
            "world.clock.charge_rule: {charge_rule:?} must be a RegistryRef"
        )));
    }

    // Anchor block
    let anchor_pairs = require_obj(get_field(pairs, "anchor", "envelope")?, "anchor")?;
    require_exact_keys(anchor_pairs, &["as_of", "build", "data_hash", "freshness", "stale_parents"], "anchor")?;
    let _ = parse_exact_i64(&anchor_pairs[0].1, "anchor.as_of")?;
    let build = require_str(&anchor_pairs[1].1, "anchor.build")?;
    if build.is_empty() {
        return Err(WireDecodeError::verification("anchor.build must be non-empty"));
    }
    let data_hash = require_str(&anchor_pairs[2].1, "anchor.data_hash")?;
    if data_hash.is_empty() {
        return Err(WireDecodeError::verification("anchor.data_hash must be non-empty"));
    }
    let freshness = require_str(&anchor_pairs[3].1, "anchor.freshness")?;
    let stale_parents = require_arr(&anchor_pairs[4].1, "anchor.stale_parents")?;
    for (i, sp) in stale_parents.iter().enumerate() {
        let _ = require_str(sp, &format!("anchor.stale_parents[{i}]"))?;
    }
    match freshness {
        "current" if !stale_parents.is_empty() => {
            return Err(WireDecodeError::verification(
                "anchor.freshness=\"current\" requires empty stale_parents",
            ));
        }
        "stale" if stale_parents.is_empty() => {
            return Err(WireDecodeError::verification(
                "anchor.freshness=\"stale\" requires non-empty stale_parents",
            ));
        }
        "current" | "stale" => {}
        _ => return Err(WireDecodeError::verification(format!("anchor.freshness: invalid {freshness:?}"))),
    }

    // Data block (perishability exact-int + tagged limit_source check when present)
    let data = get_field(pairs, "data", "envelope")?;
    validate_data_perishability(data)?;

    // Epistemic block
    let epistemic = decode_epistemic(get_field(pairs, "epistemic", "envelope")?)?;

    // Effect state block
    let eff_pairs = require_obj(get_field(pairs, "effect_state", "envelope")?, "effect_state")?;
    require_exact_keys(eff_pairs, &["occurrence", "state"], "effect_state")?;
    if !matches!(eff_pairs[0].1, Json::Null) {
        let _ = require_str(&eff_pairs[0].1, "effect_state.occurrence")?;
    }
    let effect_state = match require_str(&eff_pairs[1].1, "effect_state.state")? {
        "none" => EffectState::NoEffect,
        "partial_recoverable" => EffectState::PartialRecoverable,
        "unknown" => EffectState::EffectUnknown,
        other => {
            return Err(WireDecodeError::verification(format!(
                "effect_state.state: invalid wire name {other:?}"
            )));
        }
    };

    // Refusal block
    let refusal_val = get_field(pairs, "refusal", "envelope")?;
    let refusal_code = if matches!(refusal_val, Json::Null) {
        None
    } else {
        Some(decode_refusal_block(refusal_val)?)
    };

    // Cross-field invariants: status, exit, refusal, effect_state
    if (exit_raw == 9) != (effect_state == EffectState::EffectUnknown) {
        return Err(WireDecodeError::verification(format!(
            "exit 9 must hold if and only if effect_state.state == \"unknown\" (got exit={exit_raw}, state={})",
            effect_state.wire()
        )));
    }
    if effect_state == EffectState::PartialRecoverable
        && refusal_code.map(RefusalCode::number) != Some(240)
    {
        return Err(WireDecodeError::verification(
            "effect_state.state=\"partial_recoverable\" is admitted only for refusal code 240",
        ));
    }
    match status {
        "ok" => {
            if exit_raw != 0 || refusal_code.is_some() {
                return Err(WireDecodeError::verification("status=\"ok\" requires exit=0 and refusal=null"));
            }
        }
        "degraded" => {
            if exit_raw != 4 || refusal_code.is_some() {
                return Err(WireDecodeError::verification("status=\"degraded\" requires exit=4 and refusal=null"));
            }
        }
        "refused" => {
            let Some(code) = refusal_code else {
                return Err(WireDecodeError::verification("status=\"refused\" requires a non-null refusal block"));
            };
            if exit_raw == 0 {
                return Err(WireDecodeError::verification("status=\"refused\" cannot have exit=0"));
            }
            if code.exit() != exit_raw {
                return Err(WireDecodeError::verification(format!(
                    "envelope.exit={exit_raw} disagrees with {code} registered exit {}",
                    code.exit()
                )));
            }
            if code.effect_state() != effect_state {
                return Err(WireDecodeError::verification(format!(
                    "effect_state={} disagrees with {code} registered effect_state {}",
                    effect_state.wire(),
                    code.effect_state().wire()
                )));
            }
        }
        "failed" => {
            if exit_raw == 0 || refusal_code.is_some() {
                return Err(WireDecodeError::verification("status=\"failed\" requires non-zero exit and refusal=null"));
            }
        }
        _ => unreachable!(),
    }

    // Envelope-level INV-ENV-1 cross-checks between world, refusal, and epistemic.
    if refusal_code.is_some() != epistemic.non_decision_reasons.iter().any(|r| r == "refusal_fired") {
        return Err(WireDecodeError::verification(
            "envelope: \"refusal_fired\" must appear in epistemic.non_decision_reasons iff refusal is non-null (INV-ENV-1)",
        ));
    }
    if world_kind == "Real"
        && epistemic.origins.iter().any(|o| o == "Synthetic")
        && !epistemic.non_decision_reasons.iter().any(|r| r == "synthetic_origin")
    {
        return Err(WireDecodeError::verification(
            "envelope: Synthetic origin in Real world requires \"synthetic_origin\" in epistemic.non_decision_reasons (INV-ENV-1)",
        ));
    }
    if matches!(world_kind, "Shadow" | "Replay")
        && !epistemic.non_decision_reasons.iter().any(|r| r == "world_not_real")
    {
        return Err(WireDecodeError::verification(format!(
            "envelope: world.kind={world_kind:?} requires \"world_not_real\" in epistemic.non_decision_reasons (INV-ENV-1)"
        )));
    }

    // next_actions
    let next_actions = require_arr(get_field(pairs, "next_actions", "envelope")?, "next_actions")?;
    for (i, action) in next_actions.iter().enumerate() {
        decode_action(action, &format!("next_actions[{i}]"))?;
    }

    // receipts
    let receipts = require_arr(get_field(pairs, "receipts", "envelope")?, "receipts")?;
    for (i, receipt) in receipts.iter().enumerate() {
        let _ = require_obj(receipt, &format!("receipts[{i}]"))?;
    }

    // x-fconc-untrusted
    let _ = require_obj(get_field(pairs, "x-fconc-untrusted", "envelope")?, "x-fconc-untrusted")?;

    Ok(DecodedEnvelope {
        v,
        contract_version: contract_version.to_owned(),
        verb: verb.to_owned(),
        status: status.to_owned(),
        exit: exit_raw,
        world_kind: world_kind.to_owned(),
        effect_state,
        refusal_code,
        epistemic,
        next_actions_count: next_actions.len(),
        receipts_count: receipts.len(),
        raw,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::Envelope;
    use crate::output::JsonDocument;
    use crate::verbs::VerbOutput;

    #[test]
    fn emitted_envelopes_decode_cleanly() {
        let env = Envelope::success(
            VerbOutput::Capabilities(JsonDocument(Json::obj(vec![("ok", Json::Bool(true))]))),
            "build-hash",
            b"capabilities",
        );
        let decoded = decode_envelope(&env.encode()).expect("emitted envelope must decode");
        assert_eq!(decoded.exit, 0);
        assert_eq!(decoded.status, "ok");
    }
}
