//! `registries/kills.toml` (plan §36.4, §38; IR-21): one `[[kill]]` row per kill, with every column of the §36.4
//! failure-disposition table. The reader is strict: every field is required, the class is one of the IR-21 classes
//! and never `InsufficientEvidence` (IR-28 G01), and an id appears once.
//!
//! Rows are added by the bead that builds each kill. Today `check-units` reads KILL-UNIT-1's row. The coherence
//! check over all rows (GATE-KILL-COHERENCE-01) is not built.

use super::toml::{self, Value, get};

/// The registry path.
pub const KILLS_TOML: &str = "registries/kills.toml";

/// The IR-21 failure classes a kill row may carry. `InsufficientEvidence` is a gate verdict, not a kill class.
pub const CLASSES: [&str; 8] = [
    "ImplementationDefect",
    "MissingAccess",
    "ModelInvalid",
    "NoMaterialBenefitAtPrecision",
    "EconomicallyDominated",
    "BudgetExceeded",
    "PolicyIneligible",
    "ProhibitedAction",
];

/// One kill row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kill {
    /// `KILL-…`.
    pub id: String,
    /// The owning section.
    pub section: String,
    /// The milestone it is tested at.
    pub milestone: String,
    /// The gate whose record it reads.
    pub reads: String,
    /// The trigger, as the plan states it.
    pub trigger: String,
    /// The `FailureClass`.
    pub class: String,
    /// For `NoMaterialBenefitAtPrecision`, the registered equivalence or futility bound (§36.4); else empty.
    pub bound: String,
    /// The capabilities and claims withdrawn, and no others.
    pub quarantine: String,
    /// What still ships.
    pub fallback: String,
    /// The gates the fallback depends on.
    pub fallback_gates: Vec<String>,
    /// `default` (IR-28 G01) or the named criteria.
    pub residual_exit: String,
    /// The new versioned qualification that reopens the question.
    pub reentry: String,
    /// Whether the kill only ever records an IE verdict (§36.2 rule 8).
    pub ie_only: bool,
}

/// Parses `registries/kills.toml`.
///
/// # Errors
/// An unknown table, a missing or mistyped field, an unknown or `InsufficientEvidence` class, a
/// `NoMaterialBenefitAtPrecision` row without a bound, a row with no fallback gate, or a repeated id.
pub fn parse_kills(text: &str) -> Result<Vec<Kill>, String> {
    let doc = toml::parse(text)?;
    let mut rows: Vec<Kill> = Vec::new();
    for (table, keys) in &doc.tables {
        if table != "kill" {
            return Err(format!("kills: unknown table [[{table}]]"));
        }
        let s = |k: &str| match get(keys, k) {
            Some(Value::Str(x)) => Ok(x.clone()),
            _ => Err(format!("kills: a [[kill]] row without string `{k}`")),
        };
        let row = Kill {
            id: s("id")?,
            section: s("section")?,
            milestone: s("milestone")?,
            reads: s("reads")?,
            trigger: s("trigger")?,
            class: s("class")?,
            bound: s("bound")?,
            quarantine: s("quarantine")?,
            fallback: s("fallback")?,
            fallback_gates: match get(keys, "fallback_gates") {
                Some(Value::Arr(v)) => v.clone(),
                _ => return Err("kills: a [[kill]] row without array `fallback_gates`".to_owned()),
            },
            residual_exit: s("residual_exit")?,
            reentry: s("reentry")?,
            ie_only: match get(keys, "ie_only") {
                Some(Value::Bool(b)) => *b,
                _ => return Err("kills: a [[kill]] row without boolean `ie_only`".to_owned()),
            },
        };
        let id = &row.id;
        if row.class == "InsufficientEvidence" {
            return Err(format!("kills: {id}: InsufficientEvidence is a gate verdict, never a kill class (IR-28 G01)"));
        }
        if !CLASSES.contains(&row.class.as_str()) {
            return Err(format!("kills: {id}: class {:?} is not an IR-21 FailureClass", row.class));
        }
        if row.class == "NoMaterialBenefitAtPrecision" && row.bound.trim().is_empty() {
            return Err(format!("kills: {id}: NoMaterialBenefitAtPrecision needs a registered bound (§36.4)"));
        }
        if row.fallback_gates.is_empty() {
            return Err(format!("kills: {id}: the fallback names no gate, so the default residual exit cannot hold"));
        }
        if rows.iter().any(|r| r.id == row.id) {
            return Err(format!("kills: {id} listed twice"));
        }
        rows.push(row);
    }
    Ok(rows)
}
