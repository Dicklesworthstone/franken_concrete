//! GATE-DATA-02, in part (plan §33.9, §44.8; BD-003): `check-mirror`.
//!
//! Every source that the project captured in its first week needs an archived file with a digest, a classified answer
//! and two dates kept apart: the period it covers and the publisher's last change. The manifest holds the second, and
//! the first for some files; [`SCRIPT`] reads it from the others into [`PERIODS`]. The gate runs that script and its
//! [`TESTS`], then goes through the manifest itself. It also looks for the two services that the plan forbids, NWIS and
//! HIFLD, in every captured address and every Python tool, and in the addresses for a user name or a key: the manifest is
//! public, so what a person needs to log in must never get into it.
//!
//! EPA's interface to the greenhouse-gas reports gives no date, so `EPA-09` has none. The workbooks that EPA released
//! with the same reports have one and stand in its place; where they are at hand, a test compares the 91 cement plants.
//!
//! Not checked here: that a missing file is refused with 272, which `crates/fconc-cli/tests/mirror.rs` tests.

use std::collections::BTreeMap;

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};
use crate::plants_gate::{rebuilt_and_tested, text};

const GATE: &str = "GATE-DATA-02";
const UNREADABLE: (&str, &str, i32) = (GATE, "ManifestUnreadable", 8);
const UNCLASSIFIED: (&str, &str, i32) = (GATE, "AnswerNotClassified", 8);
const UNDATED: (&str, &str, i32) = (GATE, "SourceWithoutBothDates", 8);
const FORBIDDEN: (&str, &str, i32) = (GATE, "ForbiddenService", 8);
const KEYED: (&str, &str, i32) = (GATE, "KeyInAddress", 8);

/// Reads the periods; with `--check` it compares and writes nothing.
pub const SCRIPT: &str = "tools/week1/periods.py";
/// Its tests.
pub const TESTS: &str = "tools/week1/test_periods.py";
/// The tests [`TESTS`] holds, less the one that needs the object store.
pub const TESTS_NEEDED: usize = 6;
/// The periods that the manifest doesn't give, one line for each file.
pub const PERIODS: &str = "archive/first-print/periods.jsonl";
/// The capture manifest.
pub const MANIFEST: &str = "archive/first-print/MANIFEST.jsonl";
/// The sources of the first week, by their names in the manifest. The last stands for `EPA-09`.
pub const CORE: [&str; 13] = [
    "USGS-14",
    "BLS-01..08,14",
    "CEN-08",
    "CA-01",
    "CA-02",
    "CA-10",
    "MSHA-01",
    "MSHA-02",
    "EPA-01",
    "EPA-16",
    "EIA-01",
    "EIA-02",
    "EPA-GHGRP-SUM",
];
/// The answers a fetch can have (plan §33.4).
const OUTCOMES: [&str; 5] = ["Records", "TrueZeroRecords", "NotYetPublished", "QueryOrApiFailure", "Withheld"];
const SERVICES: [&str; 2] = ["nwis", "hifld"];
/// Parts of the names under which services take a person's key.
const KEYS: [&str; 6] = ["key", "token", "secret", "password", "signature", "credential"];

fn parsed(body: &[u8]) -> Result<Vec<Json>, String> {
    let body = std::str::from_utf8(body).map_err(|e| e.to_string())?;
    let line = |(n, line): (usize, &str)| Json::parse(line).map_err(|e| format!("line {}: {e}", n + 1));
    body.lines().enumerate().map(line).collect()
}

/// A value that says something: not absent, null or empty.
fn given<'a>(row: &'a Json, key: &str) -> Option<&'a Json> {
    row.get(key).filter(|value| !matches!(value, Json::Null) && **value != Json::str(""))
}

/// What in an address looks like somebody's key: the name before it, never the key.
fn keyed(address: &str) -> Option<String> {
    let (_, rest) = address.split_once("://")?;
    if rest.split(['/', '?', '#']).next().is_some_and(|host| host.contains('@')) {
        return Some("a user name".to_owned());
    }
    let query = rest.split_once('?')?.1;
    let mut names = query.split('&').map(|pair| pair.split('=').next().unwrap_or(pair).to_ascii_lowercase());
    names.find(|name| KEYS.iter().any(|key| name.contains(key)))
}

/// The gate over what the two scripts printed, the period table, the manifest and the tools as `(path, text)`.
#[must_use]
pub fn check_mirror(
    rebuild: &Result<String, String>,
    tests: &Result<String, String>,
    periods: &[u8],
    manifest: &[u8],
    tools: &[(String, String)],
) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, PERIODS, TESTS_NEEDED, rebuild, tests, periods);
    let (rows, lines) = match (parsed(manifest), parsed(periods)) {
        (Ok(rows), Ok(lines)) => (rows, lines),
        (rows, lines) => {
            let why = [rows.err(), lines.err()].into_iter().flatten().collect::<Vec<_>>().join("; ");
            run.violations.push(violation(UNREADABLE, why));
            return run;
        }
    };
    let read: BTreeMap<&str, &Json> =
        lines.iter().filter_map(|line| Some((text(line, "sha256"), given(line, "covers")?))).collect();
    let fetched: Vec<&Json> = rows.iter().filter(|row| text(row, "schema") == "first-print-capture/1").collect();
    for row in &fetched {
        let said = text(row, "fetch_outcome");
        if !OUTCOMES.contains(&said) {
            let detail = format!("{} of {}: {said:?}", text(row, "source_id"), text(row, "captured_at"));
            run.violations.push(violation(UNCLASSIFIED, detail));
        }
    }
    // The digest of a file with both dates, which must not be one date under two names.
    let dated = |row: &Json| {
        let digest = text(row, "sha256");
        let covers = given(row, "valid_period").or_else(|| read.get(digest).copied())?;
        let changed = given(row, "refreshed_at").or_else(|| given(row, "last_modified"))?;
        (digest.len() == 64 && text(row, "fetch_outcome") == "Records" && covers != changed)
            .then(|| format!("{} covers {}, changed {}", &digest[..12], covers.encode(), changed.encode()))
    };
    let mut complete = 0;
    for source in CORE {
        let own = fetched.iter().filter(|row| text(row, "source_id") == source);
        if let Some(found) = own.filter_map(|row| dated(row)).next_back() {
            run.step(source, found);
            complete += 1;
        } else {
            run.violations.push(violation(UNDATED, source.to_owned()));
        }
    }
    for row in &fetched {
        for name in ["url", "final_url"].into_iter().filter_map(|key| keyed(text(row, key))) {
            let detail = format!("{} of {}: {name}", text(row, "source_id"), text(row, "captured_at"));
            run.violations.push(violation(KEYED, detail));
        }
    }
    let addresses = fetched.iter().flat_map(|row| ["url", "final_url"].map(|key| (MANIFEST, text(row, key))));
    let scripts = tools.iter().map(|(path, body)| (path.as_str(), body.as_str()));
    for (path, body) in addresses.chain(scripts) {
        let body = body.to_ascii_lowercase();
        for service in SERVICES.into_iter().filter(|service| body.contains(service)) {
            run.violations.push(violation(FORBIDDEN, format!("{path} names {service}")));
        }
    }
    run.arith.push((
        "sources".to_owned(),
        format!("{complete} of {} have a hashed file with both dates; pass rule: all", CORE.len()),
    ));
    run.arith.push((
        "answers".to_owned(),
        format!(
            "{} fetches, {} tools searched for NWIS and HIFLD; no address may hold a key",
            fetched.len(),
            tools.len()
        ),
    ));
    run
}
