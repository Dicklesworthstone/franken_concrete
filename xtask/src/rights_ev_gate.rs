//! GATE-RIGHTS-EV-01 (plan §44.6, §44.14; BD-095): `check-rights-ev`.
//!
//! Reads the real `registries/sources.toml` and shows that its evidence exists:
//! - every `[[terms]]` row names a stored page, and the page's SHA-256 is the row's;
//! - every `[[clause]]` quotes words that stand in its page;
//! - every operation that a `[[source]]` row grants beyond Access is granted by a clause the row cites, and every
//!   obligation those clauses impose is on the row;
//! - every source in the capture manifest may be analysed and kept, by the rule of `fconc_core::source_rights`.
//!
//! Not checked: that a page is the publisher's current one, or that a lawyer would read a clause the same way.

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::gaterec::json::Json;
use fconc_core::source_registry::{KEYS, Keys, declared, list, obligation, text};
use fconc_core::source_rights::{LicenceObligations, Operation, RightKind};

use super::{CheckRun, violation};
use crate::lifts::hex;
use crate::sha256::sha256;
use crate::toml::parse;

const UNREAD: (&str, &str, i32) = ("GATE-RIGHTS-EV-01", "RegistryUnreadable", 8);
const TERMS: (&str, &str, i32) = ("GATE-RIGHTS-EV-01", "TermsNotStored", 8);
const CLAUSE: (&str, &str, i32) = ("GATE-RIGHTS-EV-01", "ClauseNotInTerms", 8);
const GRANT: (&str, &str, i32) = ("GATE-RIGHTS-EV-01", "GrantWithoutClause", 8);
const DROPPED: (&str, &str, i32) = ("GATE-RIGHTS-EV-01", "ObligationDropped", 8);
const CAPTURED: (&str, &str, i32) = ("GATE-RIGHTS-EV-01", "CapturedWithoutRights", 8);

/// The registry this gate reads.
pub const REGISTRY: &str = "registries/sources.toml";
/// The captures whose sources must have rights.
pub const MANIFEST: &str = "archive/first-print/MANIFEST.jsonl";
/// Where the terms pages are stored, one folder per digest.
pub const STORE: &str = "archive/terms";
/// The fewest characters, spaces aside, that a quoted clause may have.
const SHORTEST_QUOTE: usize = 30;

/// The words of an HTML page with tags, scripts, styles and every space removed. Two texts that a reader sees as the
/// same then compare equal, however the page is marked up.
#[must_use]
pub fn words(page: &str) -> String {
    let lower = page.to_ascii_lowercase();
    let mut out = String::new();
    let mut at = 0;
    while at < page.len() {
        let tag = page[at..].find('<').map_or(page.len(), |i| at + i);
        let seen = page[at..tag].replace("&nbsp;", " ").replace("&#39;", "'").replace("&amp;", "&");
        out.extend(seen.chars().filter(|c| !c.is_whitespace()));
        let rest = &lower[tag..];
        let blocks = [("<!--", "-->"), ("<script", "</script>"), ("<style", "</style>")];
        let close = blocks.iter().find(|(open, _)| rest.starts_with(open)).map_or(">", |(_, close)| *close);
        at = rest.find(close).map_or(page.len(), |i| tag + i + close.len());
    }
    out
}

/// The gate over the registry's text, the capture manifest's text and a reader of stored files.
#[must_use]
pub fn check_rights_ev(registry: &str, manifest: &str, read: &dyn Fn(&str) -> Option<Vec<u8>>) -> CheckRun {
    let mut run = CheckRun::default();
    let doc = match parse(registry) {
        Ok(doc) => doc,
        Err(e) => {
            run.violations.push(violation(UNREAD, format!("{REGISTRY}: {e}")));
            return run;
        }
    };
    let rows =
        |name: &str| doc.tables.iter().filter(|(n, _)| n == name).map(|(_, keys)| keys.as_slice()).collect::<Vec<_>>();
    let mut fail = |rule, detail: String| run.violations.push(violation(rule, detail));

    // The pages: id -> (digest, words). Only a page that is stored under its own digest gets in.
    let mut pages: BTreeMap<&str, ([u8; 32], String)> = BTreeMap::new();
    for row in rows("terms") {
        let (id, file, sha) = (text(row, "id"), text(row, "file"), text(row, "sha256"));
        let bytes = read(file).unwrap_or_default();
        let digest = sha256(&bytes);
        let named = file.strip_prefix(STORE).and_then(|p| p.strip_prefix('/')).is_some_and(|p| p.starts_with(sha));
        if bytes.is_empty() || hex(&digest) != sha || !named {
            fail(TERMS, format!("terms {id:?}: {file:?} holds {} bytes with SHA-256 {}", bytes.len(), hex(&digest)));
        } else if !text(row, "url").starts_with("https://") || !text(row, "captured_at").ends_with('Z') {
            fail(TERMS, format!("terms {id:?} needs the page's URL and its capture time in UTC"));
        } else if pages.insert(id, (digest, words(&String::from_utf8_lossy(&bytes)))).is_some() {
            fail(TERMS, format!("terms {id:?} is listed twice"));
        }
    }

    // The clauses: id -> row. Only a clause whose words stand in its page gets in.
    let mut clauses: BTreeMap<&str, &Keys> = BTreeMap::new();
    let is_operation = |name: &String| Operation::ALL.iter().any(|o| o.as_str() == name);
    for row in rows("clause") {
        let (id, quote) = (text(row, "id"), words(text(row, "quote")));
        let found = pages.get(text(row, "terms")).is_some_and(|(_, page)| page.contains(&quote));
        let known = list(row, "grants").iter().all(is_operation)
            && list(row, "imposes").iter().all(|o| obligation(o, [0; 32]).is_some());
        if !found || quote.chars().count() < SHORTEST_QUOTE {
            fail(CLAUSE, format!("clause {id:?} does not stand in terms {:?}", text(row, "terms")));
        } else if !known || clauses.insert(id, row).is_some() {
            fail(CLAUSE, format!("clause {id:?} is listed twice, or names an unknown operation or obligation"));
        }
    }

    let mut sources: BTreeMap<&str, LicenceObligations> = BTreeMap::new();
    let mut grants = 0;
    for row in rows("source") {
        let (id, sha) = (text(row, "source_id"), text(row, "terms_sha256"));
        let page = pages.iter().find(|(_, (digest, _))| hex(digest) == sha);
        if page.is_none() && !sha.is_empty() {
            fail(TERMS, format!("{id}: no stored terms page has the SHA-256 {sha:?}"));
        }
        let cited: Vec<&Keys> = list(row, "clauses").iter().filter_map(|c| clauses.get(c.as_str()).copied()).collect();
        if cited.len() != list(row, "clauses").len() {
            fail(CLAUSE, format!("{id} cites a clause that is not listed or does not stand in its terms"));
        }
        if let Some((terms, _)) = page
            && !cited.iter().any(|c| text(c, "terms") == *terms)
        {
            fail(CLAUSE, format!("{id} cites no clause of its own terms {terms:?}"));
        }
        for (key, operation) in KEYS.into_iter().skip(1) {
            if text(row, key).starts_with("Granted") {
                if cited.iter().any(|c| list(c, "grants").iter().any(|g| g == operation.as_str())) {
                    grants += 1;
                } else {
                    fail(GRANT, format!("{id}: no cited clause grants {}", operation.as_str()));
                }
            }
        }
        for duty in cited.iter().flat_map(|c| list(c, "imposes")) {
            if !list(row, "obligations").contains(duty) {
                fail(DROPPED, format!("{id}: its terms impose {duty}, and the row does not say so"));
            }
        }
        match declared(row, page.map(|(_, (digest, _))| *digest)) {
            Ok(rights) => {
                if sources.insert(id, LicenceObligations::from_source(rights)).is_some() {
                    fail(UNREAD, format!("{id} is listed twice"));
                }
            }
            Err(e) => fail(UNREAD, format!("{id:?}: {e}")),
        }
    }

    let labels: BTreeMap<&str, &[String]> =
        rows("label").into_iter().map(|row| (text(row, "label"), list(row, "sources"))).collect();
    let mut captured = BTreeSet::new();
    for (n, line) in manifest.lines().enumerate() {
        match Json::parse(line).ok().as_ref().and_then(|row| row.get("source_id")) {
            Some(Json::Str(id)) => {
                captured.insert(id.clone());
            }
            _ => fail(CAPTURED, format!("{MANIFEST}:{} names no source", n + 1)),
        }
    }
    for name in &captured {
        let own = [name.clone()];
        let ids = labels.get(name.as_str()).copied().unwrap_or(&own);
        let may = |id: &String| {
            sources.get(id.as_str()).is_some_and(|rights| {
                [Operation::InternalAnalysis, Operation::CacheForReuse]
                    .into_iter()
                    .all(|o| matches!(rights.effective(o).kind, RightKind::Granted | RightKind::GrantedWith))
            })
        };
        if ids.is_empty() || !ids.iter().all(may) {
            fail(CAPTURED, format!("{name} is in the archive, and its terms do not let us analyse and keep it"));
        }
    }
    if captured.is_empty() || sources.is_empty() {
        fail(CAPTURED, format!("{} captured sources and {} registered ones", captured.len(), sources.len()));
    }

    run.arith.push(("terms".to_owned(), format!("{} pages stored under their own SHA-256", pages.len())));
    run.arith.push(("clauses".to_owned(), format!("{} quotes found in their pages", clauses.len())));
    run.arith.push((
        "grants".to_owned(),
        format!("{grants} grants beyond Access on {} sources, each with a clause", sources.len()),
    ));
    run.arith.push(("captured".to_owned(), format!("{} archived sources may be analysed and kept", captured.len())));
    run
}
