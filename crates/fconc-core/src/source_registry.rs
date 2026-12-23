//! What each source's terms allow, as `registries/sources.toml` states it (plan §33.4, §44.6; BD-095, BD-106).
//!
//! `xtask check-rights-ev` reads the rows with the functions here and checks the evidence behind them: that each terms
//! page is stored under its digest, that each quote stands in its page, and that each grant cites a quote. [`Registry`]
//! holds the same rows for a program that answers from them. It reads text only, so it repeats what the registry
//! states and checks no page.

use std::collections::{BTreeMap, BTreeSet};

use crate::blake3::ContentHash;
use crate::conf::ConfLabel;
use crate::source_rights::{
    LicenceObligations, Obligation, Operation, Right, RightKind, SourceKey, SourceRights, WorkKind,
};
use crate::toml::{Value, get, parse};

/// The registry's key for each operation.
pub const KEYS: [(&str, Operation); 9] = [
    ("access", Operation::Access),
    ("internal_analysis", Operation::InternalAnalysis),
    ("commercial_analysis", Operation::CommercialAnalysis),
    ("adaptation", Operation::Adaptation),
    ("cache_for_reuse", Operation::CacheForReuse),
    ("redistribute_source", Operation::RedistributeSource),
    ("publish_produced_work", Operation::PublishProducedWork),
    ("redistribute_database", Operation::RedistributeDatabase),
    ("redistribute_derived_database", Operation::RedistributeDerivedDatabase),
];

/// The keys of one `[[table]]` row.
pub type Keys = [(String, Value)];

/// The text under `key`, or nothing.
#[must_use]
pub fn text<'a>(keys: &'a Keys, key: &str) -> &'a str {
    match get(keys, key) {
        Some(Value::Str(v)) => v,
        _ => "",
    }
}

/// The list under `key`, or an empty one.
#[must_use]
pub fn list<'a>(keys: &'a Keys, key: &str) -> &'a [String] {
    match get(keys, key) {
        Some(Value::Arr(v)) => v,
        _ => &[],
    }
}

/// An obligation by its name in the registry. `terms` stands for the notice or contract it points to.
#[must_use]
pub fn obligation(name: &str, terms: [u8; 32]) -> Option<Obligation> {
    Some(match name {
        "Attribution" => Obligation::Attribution { notice: terms },
        "KeepNotice" => Obligation::KeepNotice { text: terms },
        "ContractualUse" => Obligation::ContractualUse { contract: terms },
        "ShareAlikeOdbl" => Obligation::ShareAlike { licence: "ODbL-1.0".to_owned(), scope: WorkKind::DerivedDatabase },
        "NonCommercialPurpose" => Obligation::NonCommercialPurpose,
        "NoSharedAdaptation" => Obligation::NoSharedAdaptation,
        _ => return None,
    })
}

/// A `[[source]]` row as [`crate::source_rights`] reads it. `stored` is the digest of its terms, if the page is stored.
///
/// # Errors
/// What in the row is not a value the registry may hold.
pub fn declared(row: &Keys, stored: Option<[u8; 32]>) -> Result<SourceRights, String> {
    let terms = stored.unwrap_or_default();
    let duties: Option<BTreeSet<Obligation>> = list(row, "obligations").iter().map(|o| obligation(o, terms)).collect();
    let duties = duties.ok_or_else(|| format!("unknown obligation in {:?}", list(row, "obligations")))?;
    let mut matrix = BTreeMap::new();
    for (key, operation) in KEYS {
        let right = match text(row, key) {
            "Granted" => Right::Granted,
            "GrantedWithObligation" if !duties.is_empty() => Right::GrantedWith(duties.clone()),
            "RequiresPermission" => Right::RequiresPermission { grant: None },
            "Unknown" => Right::Unknown,
            "Denied" => Right::Denied { basis: text(row, "spdx_or_terms").to_owned() },
            other => return Err(format!("{key} is {other:?}")),
        };
        matrix.insert(operation, right);
    }
    let kind = match text(row, "work_kind") {
        "SourceMaterial" => WorkKind::SourceMaterial,
        "Database" => WorkKind::Database,
        other => return Err(format!("work_kind is {other:?}")),
    };
    let key = SourceKey::new(text(row, "source_id")).map_err(|e| e.to_string())?;
    SourceRights::new(key, matrix, kind, stored, ConfLabel::public()).map_err(|e| e.to_string())
}

/// Microseconds since 1970-01-01T00:00:00Z of a `YYYY-MM-DDTHH:MM:SS[.ffffff]Z` stamp.
#[must_use]
pub fn micros(stamp: &str) -> Option<i64> {
    let s = stamp.strip_suffix('Z')?;
    let (date, time) = s.split_once('T')?;
    let mut d = date.splitn(3, '-').map(str::parse::<i64>);
    let (y, m, day) = (d.next()?.ok()?, d.next()?.ok()?, d.next()?.ok()?);
    let (hms, frac) = time.split_once('.').unwrap_or((time, ""));
    let mut t = hms.splitn(3, ':').map(str::parse::<i64>);
    let (hh, mm, ss) = (t.next()?.ok()?, t.next()?.ok()?, t.next()?.ok()?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&day) || hh > 23 || mm > 59 || ss > 59 || frac.len() > 6 {
        return None;
    }
    let us: i64 = if frac.is_empty() { 0 } else { format!("{frac:0<6}").parse().ok()? };
    // Days from civil (proleptic Gregorian), after H. Hinnant.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + day - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(((days * 86_400 + hh * 3_600 + mm * 60 + ss) * 1_000_000) + us)
}

/// A publisher's terms page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terms {
    /// Who published it.
    pub publisher: String,
    /// Its address.
    pub url: String,
    /// When it was read, in UTC.
    pub captured_at: String,
    /// Where the repository keeps it.
    pub file: String,
    /// The SHA-256 of that file.
    pub sha256: [u8; 32],
}

/// A sentence quoted from a terms page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clause {
    /// The page's id in [`Registry::terms`].
    pub terms: String,
    /// The publisher's words.
    pub quote: String,
    /// The operations it grants.
    pub grants: Vec<String>,
    /// The obligations it imposes.
    pub imposes: Vec<String>,
}

/// One source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRow {
    /// The family of data it belongs to.
    pub family: String,
    /// How open its licence is, by the plan's tiers (§33.4).
    pub tier: String,
    /// Its terms in a few words.
    pub summary: String,
    /// The obligations that come with it, by name.
    pub obligations: Vec<String>,
    /// The ids of the clauses it cites.
    pub clauses: Vec<String>,
    /// What may be done with it.
    pub rights: SourceRights,
}

impl SourceRow {
    /// What its terms say about one operation. `GrantedWith` only if this operation is the one with the obligations.
    #[must_use]
    pub fn right(&self, operation: Operation) -> RightKind {
        let met = LicenceObligations::from_source(self.rights.clone()).effective(operation).kind;
        match self.rights.matrix().get(&operation) {
            Some(Right::Granted) if met == RightKind::GrantedWith => RightKind::Granted,
            _ => met,
        }
    }
}

/// The whole registry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registry {
    /// Terms pages by id.
    pub terms: BTreeMap<String, Terms>,
    /// Quoted clauses by id.
    pub clauses: BTreeMap<String, Clause>,
    /// Sources by id.
    pub sources: BTreeMap<String, SourceRow>,
    /// The name that a capture of several sources goes by, and those sources.
    pub labels: BTreeMap<String, Vec<String>>,
}

impl Registry {
    /// Reads the registry's text.
    ///
    /// # Errors
    /// The first row that cannot be read, or that cites a page or clause which is not listed.
    pub fn parse(toml: &str) -> Result<Self, String> {
        let doc = parse(toml)?;
        let mut out = Self::default();
        let rows = |name: &'static str| {
            doc.tables.iter().filter(move |(table, _)| table == name).map(|(_, keys)| keys.as_slice())
        };
        let digest = |hex: &str| ContentHash::from_hex(hex).map(|hash| hash.0);
        for row in rows("terms") {
            let sha256 =
                digest(text(row, "sha256")).ok_or_else(|| format!("terms {:?}: no digest", text(row, "id")))?;
            let own = |key: &str| text(row, key).to_owned();
            let page = Terms {
                publisher: own("publisher"),
                url: own("url"),
                captured_at: own("captured_at"),
                file: own("file"),
                sha256,
            };
            out.terms.insert(own("id"), page);
        }
        for row in rows("clause") {
            let own = |key: &str| text(row, key).to_owned();
            if !out.terms.contains_key(text(row, "terms")) {
                return Err(format!("clause {:?} quotes a page that is not listed", text(row, "id")));
            }
            let clause = Clause {
                terms: own("terms"),
                quote: own("quote"),
                grants: list(row, "grants").to_vec(),
                imposes: list(row, "imposes").to_vec(),
            };
            out.clauses.insert(own("id"), clause);
        }
        for row in rows("source") {
            let id = text(row, "source_id");
            let sha = digest(text(row, "terms_sha256"));
            if sha.is_some_and(|sha| out.terms.values().all(|page| page.sha256 != sha)) {
                return Err(format!("{id}: its terms are not listed"));
            }
            if let Some(clause) = list(row, "clauses").iter().find(|clause| !out.clauses.contains_key(*clause)) {
                return Err(format!("{id} cites {clause:?}, which is not listed"));
            }
            let source = SourceRow {
                family: text(row, "family").to_owned(),
                tier: text(row, "tier").to_owned(),
                summary: text(row, "spdx_or_terms").to_owned(),
                obligations: list(row, "obligations").to_vec(),
                clauses: list(row, "clauses").to_vec(),
                rights: declared(row, sha).map_err(|e| format!("{id}: {e}"))?,
            };
            if out.sources.insert(id.to_owned(), source).is_some() {
                return Err(format!("{id} is listed twice"));
            }
        }
        for row in rows("label") {
            let sources = list(row, "sources");
            if sources.is_empty() || !sources.iter().all(|id| out.sources.contains_key(id)) {
                return Err(format!("label {:?} names a source that is not listed", text(row, "label")));
            }
            out.labels.insert(text(row, "label").to_owned(), sources.to_vec());
        }
        Ok(out)
    }

    /// The ids that `name` stands for: a source itself, or each source of a label. None for an unknown name.
    #[must_use]
    pub fn named(&self, name: &str) -> Option<Vec<&str>> {
        if let Some((id, _)) = self.sources.get_key_value(name) {
            return Some(vec![id]);
        }
        self.labels.get(name).map(|ids| ids.iter().map(String::as_str).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL: &str = include_str!("../../../registries/sources.toml");

    #[test]
    fn the_real_registry_reads_and_its_labels_resolve() {
        let registry = Registry::parse(REAL).unwrap();
        assert!(registry.sources.len() >= 28 && registry.clauses.len() >= 25 && registry.terms.len() >= 13);
        assert_eq!(registry.named("BLS-01..08,14").unwrap().len(), 9);
        assert_eq!(registry.named("USGS-14"), Some(vec!["USGS-14"]));
        assert_eq!(registry.named("USGS-999"), None);
        let bids = &registry.sources["DOT-CA-BIDS"];
        assert_eq!(bids.right(Operation::Access), RightKind::Granted);
        assert_eq!(bids.right(Operation::PublishProducedWork), RightKind::GrantedWith);
        assert_eq!(registry.sources["DOT-TN"].right(Operation::CommercialAnalysis), RightKind::Unknown);
    }

    #[test]
    fn a_row_that_cites_what_is_not_there_is_refused() {
        let cut = |from: &str, to: &str| {
            assert!(REAL.contains(from), "{from}");
            Registry::parse(&REAL.replacen(from, to, 1)).unwrap_err()
        };
        assert!(cut("clauses = [\"CALTRANS-PD\"]", "clauses = [\"CALTRANS-XX\"]").contains("CALTRANS-XX"));
        assert!(cut("access = \"Granted\"", "access = \"Perhaps\"").contains("Perhaps"));
        assert!(cut("sources = [\"BLS-01\"", "sources = [\"BLS-99\"").contains("BLS-01..08,14"));
        assert!(cut("terms = \"USC-17-105\"", "terms = \"USC-17-999\"").contains("USC-105"));
    }

    #[test]
    fn a_stamp_becomes_microseconds() {
        assert_eq!(micros("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(micros("2027-01-01T00:00:00.000001Z"), Some(1_798_761_600_000_001));
        assert_eq!(micros("2026-11-28"), None);
    }
}
