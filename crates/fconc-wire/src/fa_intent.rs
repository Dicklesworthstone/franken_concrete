//! FrankenAccounting (`fa`) intent, idempotency-key, and outcome exchange types (P5A §35.4, §35.6).
//!
//! Declared at DI maturity in `fconc-wire` so both `FMT-ENV-1`'s `fa{}` block and future `fconc-ledger`
//! / `fconc-runtime::fa_bridge` share one Cx-free set of definitions without circular dependencies.

use crate::Json;
use crate::decode::{WireDecodeError, parse_exact_i64, parse_strict_json};
use crate::exchange::ExactInt;
use fconc_core::blake3::ContentHash;
use fconc_core::time::Span;
use std::fmt;

/// Fieldless wire state name for the `fa{}` envelope block (P5A §35.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaIntentStateKind {
    /// Intent prepared locally.
    Prepared,
    /// Intent staged in outbox.
    Staged,
    /// Outbox row committed before dispatch.
    Committed,
    /// Dispatched to FA subprocess.
    Submitted,
    /// Posted cleanly by FA.
    Posted,
    /// Refused by FA accounting law or validation.
    Refused,
    /// Outcome unknown; requires `fconc effect reconcile <key>`.
    Unknown,
    /// Reconciled against FA's recorded outcome.
    Reconciled,
}

impl FaIntentStateKind {
    /// Canonical wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Prepared => "Prepared",
            Self::Staged => "Staged",
            Self::Committed => "Committed",
            Self::Submitted => "Submitted",
            Self::Posted => "Posted",
            Self::Refused => "Refused",
            Self::Unknown => "Unknown",
            Self::Reconciled => "Reconciled",
        }
    }
}

/// Commit certainty from translating an FA subprocess exit (ADR-FAB-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommitState {
    /// Guaranteed not committed by FA.
    NotCommitted,
    /// Confirmed committed by FA.
    Committed,
    /// Outcome unknown; must reconcile before any retry.
    Unknown,
}

/// Retry policy from translating an FA exit (ADR-FAB-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Retry {
    /// Never retry with these bytes.
    Never,
    /// Retry only after an operator resolves an environment/approval fault.
    AfterOperatorFix,
    /// Retry after backoff up to `max` attempts.
    AfterBackoff {
        /// Maximum bounded retry attempts.
        max: u16,
    },
    /// Must run `fconc effect reconcile <key>` before any retry.
    ReconcileFirst,
}

/// Accounting slot identity (ADR-FAB-02, without `:g<gen>:p<part>`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SlotKey {
    /// Book identifier.
    pub book: String,
    /// Slot kind (e.g., `delivery`, `accrual`).
    pub slot_kind: String,
    /// Site or market scope.
    pub scope: String,
    /// Accounting family.
    pub family: String,
    /// Reporting period (e.g., `2026-12`).
    pub period: String,
}

impl SlotKey {
    fn validate_segment(seg: &str, name: &str) -> Result<(), WireDecodeError> {
        if seg.is_empty() || seg.contains(':') || seg.bytes().any(|b| b.is_ascii_whitespace()) {
            return Err(WireDecodeError::verification(format!(
                "SlotKey.{name} must be non-empty without ':' or whitespace, got {seg:?}"
            )));
        }
        Ok(())
    }

    /// Validates all segments.
    pub fn validate(&self) -> Result<(), WireDecodeError> {
        Self::validate_segment(&self.book, "book")?;
        Self::validate_segment(&self.slot_kind, "slot_kind")?;
        Self::validate_segment(&self.scope, "scope")?;
        Self::validate_segment(&self.family, "family")?;
        Self::validate_segment(&self.period, "period")
    }

    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("book", Json::str(&self.book)),
            ("slot_kind", Json::str(&self.slot_kind)),
            ("scope", Json::str(&self.scope)),
            ("family", Json::str(&self.family)),
            ("period", Json::str(&self.period)),
        ])
    }
}

/// The canonical FA idempotency key (ADR-FAB-02):
/// `fconc1:<book>:<slot_kind>:<site|market>:<family>:<period>:g<gen>:p<part>`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IdemKey {
    /// Target accounting slot.
    pub slot: SlotKey,
    /// Monotonic generation number.
    pub generation: u32,
    /// Partition index within the generation.
    pub part: u16,
}

impl IdemKey {
    /// Parses the canonical `fconc1:...` string representation.
    pub fn parse(raw: &str) -> Result<Self, WireDecodeError> {
        let parts: Vec<&str> = raw.split(':').collect();
        if parts.len() != 8 || parts[0] != "fconc1" {
            return Err(WireDecodeError::verification(format!(
                "IdemKey must have 8 ':'-separated segments starting with fconc1, got {raw:?}"
            )));
        }
        let gen_s = parts[6]
            .strip_prefix('g')
            .ok_or_else(|| WireDecodeError::verification("IdemKey generation segment must start with 'g'"))?;
        let part_s = parts[7]
            .strip_prefix('p')
            .ok_or_else(|| WireDecodeError::verification("IdemKey part segment must start with 'p'"))?;
        let is_canonical_uint = |s: &str| {
            !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s.len() == 1 || !s.starts_with('0'))
        };
        if !is_canonical_uint(gen_s) {
            return Err(WireDecodeError::verification(format!(
                "IdemKey generation must be canonical non-negative decimal digits without '+' or leading zeros, got {gen_s:?}"
            )));
        }
        if !is_canonical_uint(part_s) {
            return Err(WireDecodeError::verification(format!(
                "IdemKey part must be canonical non-negative decimal digits without '+' or leading zeros, got {part_s:?}"
            )));
        }
        let generation = gen_s
            .parse::<u32>()
            .map_err(|_| WireDecodeError::verification("invalid IdemKey generation integer"))?;
        let part = part_s
            .parse::<u16>()
            .map_err(|_| WireDecodeError::verification("invalid IdemKey part integer"))?;
        let slot = SlotKey {
            book: parts[1].to_owned(),
            slot_kind: parts[2].to_owned(),
            scope: parts[3].to_owned(),
            family: parts[4].to_owned(),
            period: parts[5].to_owned(),
        };
        slot.validate()?;
        Ok(Self { slot, generation, part })
    }
}

impl fmt::Display for IdemKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "fconc1:{}:{}:{}:{}:{}:g{}:p{}",
            self.slot.book,
            self.slot.slot_kind,
            self.slot.scope,
            self.slot.family,
            self.slot.period,
            self.generation,
            self.part
        )
    }
}

/// An FA law or refusal code verbatim (e.g., `"FA-REF-001"`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FaCode(pub String);

/// Reference to FA's recorded outcome bytes by BLAKE3 digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FaReceiptRef {
    /// Digest of FA's recorded outcome payload.
    pub recorded_outcome: ContentHash,
}

/// Environment fault categories for FA exit 4 (§35.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnvKind {
    /// Key file permission failure.
    KeyPermissions,
    /// Registry mismatch or missing registry.
    Registry,
    /// Target book not present.
    NoBook,
    /// Toolchain mismatch.
    Toolchain,
    /// FA daemon unreachable.
    DaemonUnreachable,
}

/// Failure classifications for FA subprocess translation (§35.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaFailureKind {
    /// Environment fault.
    Env(EnvKind),
    /// Bridge defect (malformed intent / usage exit 2).
    BridgeDefect,
    /// FA foundation fault (exit 5).
    Foundation,
    /// Idempotency payload mismatch (`FA-REF-032` / code 509).
    IdempotencyConflict,
    /// Retryable conflict.
    Conflict,
    /// Approval went stale (`FA-REF-022`).
    StaleApproval,
    /// Safety / SoD / period lock refusal (exit 7).
    Safety,
}

/// Books-side view of an FA submission outcome (P5A §35.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FaOutcome {
    /// Confirmed committed in FA with receipt digest.
    Committed {
        /// Digest of FA's recorded outcome.
        receipt: FaReceiptRef,
    },
    /// Refused by FA accounting law.
    LawRefusal {
        /// Verbatim FA code.
        fa_code: FaCode,
        /// Target accounting cell.
        cell: SlotKey,
    },
    /// Retryable failure with bounded backoff span.
    Retryable {
        /// Classified failure kind.
        kind: FaFailureKind,
        /// Backoff span before retry.
        after: Span,
    },
    /// Non-retryable failure requiring fix or operator intervention.
    NonRetryable {
        /// Classified failure kind.
        kind: FaFailureKind,
    },
    /// Unknown outcome (key carried by enclosing row/block).
    Unknown,
}

impl FaOutcome {
    /// Canonical JSON projection (tagged by `kind`, exact `Span` as canonical decimal string).
    #[must_use]
    pub fn to_json(&self) -> Json {
        match self {
            Self::Committed { receipt } => Json::obj(vec![
                ("kind", Json::str("Committed")),
                ("recorded_outcome", Json::str(&receipt.recorded_outcome.to_hex())),
            ]),
            Self::LawRefusal { fa_code, cell } => Json::obj(vec![
                ("kind", Json::str("LawRefusal")),
                ("fa_code", Json::str(&fa_code.0)),
                ("cell", cell.to_json()),
            ]),
            Self::Retryable { kind, after } => Json::obj(vec![
                ("kind", Json::str("Retryable")),
                ("failure", Json::Str(format!("{kind:?}"))),
                ("after_us", ExactInt(i128::from(after.micros())).to_json()),
            ]),
            Self::NonRetryable { kind } => Json::obj(vec![
                ("kind", Json::str("NonRetryable")),
                ("failure", Json::Str(format!("{kind:?}"))),
            ]),
            Self::Unknown => Json::obj(vec![("kind", Json::str("Unknown"))]),
        }
    }

    /// Verifies that a serialized `Retryable` outcome encodes exact keys `["kind", "failure", "after_us"]`,
    /// `kind="Retryable"`, non-empty `failure`, and non-negative `after_us` as a canonical decimal string.
    pub fn verify_retryable_json(raw: &str) -> Result<Span, WireDecodeError> {
        let parsed = parse_strict_json(raw)?;
        let Json::Obj(pairs) = &parsed else {
            return Err(WireDecodeError::verification("FaOutcome must be a JSON object"));
        };
        for (k, _) in pairs {
            if !matches!(k.as_str(), "kind" | "failure" | "after_us") {
                return Err(WireDecodeError::verification(format!("FaOutcome: unexpected key {k:?}")));
            }
        }
        if parsed.get("kind") != Some(&Json::str("Retryable")) {
            return Err(WireDecodeError::verification("FaOutcome.kind must be \"Retryable\""));
        }
        match parsed.get("failure") {
            Some(Json::Str(s)) if !s.is_empty() => {}
            _ => return Err(WireDecodeError::verification("FaOutcome.failure must be a non-empty string")),
        }
        let us = parse_exact_i64(
            parsed.get("after_us").ok_or_else(|| WireDecodeError::verification("missing after_us"))?,
            "after_us",
        )?;
        if us < 0 {
            return Err(WireDecodeError::verification("Retryable after_us backoff cannot be negative"));
        }
        Ok(Span::from_micros(us))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fconc_core::blake3::hash_bytes;

    #[test]
    fn idem_key_round_trip_and_outcome_json() {
        let key = IdemKey {
            slot: SlotKey {
                book: "main".to_owned(),
                slot_kind: "delivery".to_owned(),
                scope: "plant-01".to_owned(),
                family: "rmx".to_owned(),
                period: "2026-12".to_owned(),
            },
            generation: 3,
            part: 1,
        };
        let rendered = key.to_string();
        assert_eq!(rendered, "fconc1:main:delivery:plant-01:rmx:2026-12:g3:p1");
        assert_eq!(IdemKey::parse(&rendered).unwrap(), key);
        assert!(IdemKey::parse("bad:key").is_err());

        let committed = FaOutcome::Committed { receipt: FaReceiptRef { recorded_outcome: hash_bytes(b"ok") } };
        assert_eq!(committed.to_json().get("kind"), Some(&Json::str("Committed")));

        let retry = FaOutcome::Retryable { kind: FaFailureKind::Conflict, after: Span::from_micros(5_000_000) };
        let encoded = retry.to_json().encode();
        assert_eq!(FaOutcome::verify_retryable_json(&encoded).unwrap(), Span::from_micros(5_000_000));
    }
}
