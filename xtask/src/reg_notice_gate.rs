//! GATE-REG-06 (plan P3C §23.9; ADR-REG-06; ADR-CO2-05; P2 ADR-CLAIM-10; IR-15): `check-reg-notice`.
//!
//! "FX-REG-NOTICE-01 holds the IRB 2026-36 locator, sha256 and fetch time, plus a `VerifyAgainstSource` record
//! (IR-15). Until that record exists, the safe-harbor path is Unknown and S11 resolves through Subpart RR alone."
//!
//! [`FIXTURE`] pins IRS Notice 2026-50 in three files: the IRB 2026-36 HTML page (the reading source), the bulletin
//! PDF and the notice PDF. It records a `VerifyAgainstSource` reading: verbatim quotes, each located by two anchors
//! that bound its section, and the §45Q verification routes whose conditions rest on them. [`SCRIPT`] re-hashes the
//! files, finds each quote and prints one receipt. It decides nothing. This check holds the pass rule:
//! - Pinned: each source has a URL, path, SHA-256 and fetch time. Its bytes hash to the SHA-256, recomputed here.
//!   [`MANIFEST`]'s row for that digest agrees on URL, path, fetch time and length. The reading page carries the
//!   bulletin's issue and the notice's page once each.
//! - Recorded: the `VerifyAgainstSource` record names its claim, source digest (the reading page's), locator,
//!   method, reviewer, uncertainty and caveat.
//! - Read: every quote lies between its section anchors, both in the receipt and in this check's own normaliser
//!   ([`normalise`]). The notice text's digest is the same in the fixture, the receipt and here.
//! - Classes: a quote is `Measured` text, and a route is an interpretation, so `Assertion`, or `Elicited` when a
//!   person reviewed it. Neither counts as a determination (ADR-CLAIM-10/11).
//! - Routes: ADR-CO2-05's two, [`ROUTES`], are present. Every condition cites readings that were found.
//! - Claims: once all of that holds, the record goes through `fconc_core::claim_record`. Each quote becomes the
//!   reviewer's claim and is verified against the page, where this check found it; each route becomes a claim about
//!   what the words mean. The record may give none of them a higher class than that.
//!
//! Not checked here: what the routes mean, which only counsel can settle; the regulatory registry and `binding_at`
//! that would evaluate them (GATE-REG-01/02, M1); and the live page, which `reg_notice.py --refetch` checks by hand.

use super::lifts::hex;
use super::sha256::sha256;
use super::{CheckRun, violation};
use fconc_core::blake3::{ContentHash, hash_domain};
use fconc_core::claim::{EvidenceClassKind, EvidenceOrigin, ExecutionMode};
use fconc_core::claim_record::{
    Claim, Measurand, Method, Place, Principal, Reading, Statement, Subject, Value, reading_class,
};
use fconc_core::conf::ConfLabel;
use fconc_core::gaterec::json::Json;
use fconc_core::identity::ClusterId;
use fconc_core::source_registry::micros;
use fconc_core::time::{ConcreteTime, QuadStamp};
use std::collections::BTreeSet;

const FAILED: (&str, &str, i32) = ("GATE-REG-06", "ScriptFailed", 8);
const PIN: (&str, &str, i32) = ("GATE-REG-06", "SourceNotPinned", 8);
const RECORD: (&str, &str, i32) = ("GATE-REG-06", "NoVerifyRecord", 8);
const QUOTE: (&str, &str, i32) = ("GATE-REG-06", "QuoteNotAtLocator", 8);
const CLASS: (&str, &str, i32) = ("GATE-REG-06", "ClassAboveSource", 8);
const ROUTE: (&str, &str, i32) = ("GATE-REG-06", "RouteUnbacked", 8);

/// The script, relative to the checkout.
pub const SCRIPT: &str = "tools/week1/reg_notice.py";
/// FX-REG-NOTICE-01.
pub const FIXTURE: &str = "archive/regulatory/FX-REG-NOTICE-01.json";
/// One row per captured file.
pub const MANIFEST: &str = "archive/regulatory/MANIFEST.jsonl";
/// ADR-CO2-05: "The credit binds through Subpart RR or the IRS safe-harbor route."
pub const ROUTES: [(&str, &str); 2] = [("SUBPART-RR", "Primary"), ("IRS-SAFE-HARBOR", "AlternateVerification")];
/// What the edition readings must locate: the bulletin's issue and the notice's page in it.
pub const EDITION: [&str; 2] = ["Internal Revenue Bulletin: 2026-36", "Notice 2026-50, page 242."];
/// The `VerifyAgainstSource` fields (P2 ADR-CLAIM-10).
const VAS_FIELDS: [&str; 6] = ["claim", "source_digest", "locator", "method", "uncertainty", "caveat"];

/// Runs [`SCRIPT`]; its stdout on exit 0.
pub fn run_script(root: &std::path::Path) -> Result<String, String> {
    super::anchor_gate::run_python(root, SCRIPT)
}

/// The paths of the files the fixture pins (for the gate record's inputs); empty if it does not parse.
#[must_use]
pub fn pinned_paths(fixture: &[u8]) -> Vec<String> {
    let Ok(j) =
        std::str::from_utf8(fixture).map_err(|e| e.to_string()).and_then(|s| Json::parse(s).map_err(|e| e.to_string()))
    else {
        return Vec::new();
    };
    arr(&j, "sources").iter().filter_map(|s| text(s, "path").map(str::to_owned)).collect()
}

fn text<'a>(j: &'a Json, k: &str) -> Option<&'a str> {
    match j.get(k) {
        Some(Json::Str(s)) => Some(s),
        _ => None,
    }
}

fn arr<'a>(j: &'a Json, k: &str) -> &'a [Json] {
    match j.get(k) {
        Some(Json::Arr(v)) => v,
        _ => &[],
    }
}

fn filled<'a>(j: &'a Json, k: &str) -> Option<&'a str> {
    text(j, k).filter(|s| !s.trim().is_empty())
}

/// Where a dropped element (`<script>`, `<style>`, a comment) starting at `rest` ends, if it is closed.
fn dropped_end(rest: &str) -> Option<usize> {
    if rest.starts_with("<!--") {
        return rest.find("-->").map(|k| k + 3);
    }
    for name in ["script", "style"] {
        let open = format!("<{name}");
        let next = rest.as_bytes().get(open.len()).copied();
        if rest.starts_with(&open) && !next.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_') {
            let close = format!("</{name}");
            let mut from = 0;
            while let Some(k) = rest[from..].find(&close) {
                let after = from + k + close.len();
                let tail = rest[after..].trim_start_matches(|c: char| c.is_whitespace());
                if tail.starts_with('>') {
                    return Some(rest.len() - tail.len() + 1);
                }
                from = after;
            }
        }
    }
    None
}

fn entity(s: &str) -> Option<(char, usize)> {
    let end = s.find(';')?;
    let name = &s[1..end];
    let c = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix(['x', 'X']) {
                Some(h) if !h.is_empty() && h.bytes().all(|b| b.is_ascii_hexdigit()) => u32::from_str_radix(h, 16).ok(),
                Some(_) => return None,
                None if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => digits.parse().ok(),
                None => return None,
            };
            // An out-of-range or surrogate code stays as written.
            match code.and_then(char::from_u32) {
                Some(c) => c,
                None => return Some(('\u{0}', 0)),
            }
        }
    };
    Some((c, end + 1))
}

/// The visible text of an HTML page as `reg_notice.normalise` defines it, implemented separately: `<script>` and
/// `<style>` elements and comments dropped, every tag a space, `&amp; &lt; &gt; &quot; &apos; &nbsp;` and numeric
/// references decoded (any other entity stays as written), and each whitespace run one space.
#[must_use]
pub fn normalise(html: &str) -> String {
    let lower = html.to_ascii_lowercase(); // byte offsets are unchanged
    let mut stripped = String::with_capacity(html.len());
    let mut i = 0;
    while i < html.len() {
        if html.as_bytes()[i] == b'<' {
            let end = dropped_end(&lower[i..]).or_else(|| lower[i..].find('>').map(|k| k + 1));
            if let Some(k) = end {
                stripped.push(' ');
                i += k;
                continue;
            }
        }
        let c = html[i..].chars().next().unwrap_or(' ');
        stripped.push(c);
        i += c.len_utf8();
    }
    let mut decoded = String::with_capacity(stripped.len());
    let mut i = 0;
    while i < stripped.len() {
        let rest = &stripped[i..];
        if rest.starts_with('&')
            && let Some((c, len)) = entity(rest).filter(|&(_, len)| len > 0)
        {
            decoded.push(c);
            i += len;
            continue;
        }
        let c = rest.chars().next().unwrap_or(' ');
        decoded.push(c);
        i += c.len_utf8();
    }
    // Python's str.split() also splits on U+001C..U+001F.
    decoded.split(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)).filter(|w| !w.is_empty()).fold(
        String::with_capacity(decoded.len()),
        |mut out, w| {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(w);
            out
        },
    )
}

/// The notice's span: from its opening anchor, which must occur once, to the first closing anchor after it.
fn span<'a>(text: &'a str, from: &str, to: &str) -> Result<&'a str, String> {
    let n = text.matches(from).count();
    if n != 1 || from.is_empty() {
        return Err(format!("the span's opening anchor occurs {n} times, not once: {from:?}"));
    }
    let i = text.find(from).unwrap_or(0);
    let j = text[i + from.len()..].find(to).ok_or(format!("no closing anchor after the opening one: {to:?}"))?;
    Ok(&text[i..i + from.len() + j + to.len()])
}

/// Whether `quote` lies between `after` (which must occur once in the notice) and the first `before` after it.
fn in_section(notice: &str, after: &str, before: &str, quote: &str) -> Result<(), String> {
    let n = notice.matches(after).count();
    if n != 1 || after.is_empty() {
        return Err(format!("section anchor occurs {n} times in the notice: {after:?}"));
    }
    let lo = notice.find(after).unwrap_or(0) + after.len();
    let hi = notice[lo..].find(before).ok_or(format!("no section end after its start: {before:?}"))? + lo;
    if quote.is_empty() || !notice[lo..hi].contains(quote) {
        return Err("the quote is not between the section anchors".into());
    }
    Ok(())
}

/// The record as claims (ADR-CLAIM-10): how many quotes and routes have the class that the record gives them.
fn as_claims(fx: &Json, page: &str, read_at: Option<ConcreteTime>) -> Result<(usize, usize), String> {
    let read_at = read_at.ok_or("no time at which the page was fetched")?;
    let sha256 = ContentHash::from_hex(page).ok_or("the page has no digest")?.0;
    let act = fx.get("verify_against_source").ok_or("no VerifyAgainstSource record")?;
    let said = |key: &str| text(act, key).unwrap_or("").to_owned();
    let reviewer = act.get("reviewer").ok_or("no reviewer")?;
    let name = text(reviewer, "id").unwrap_or("").to_owned();
    let reviewer = match text(reviewer, "kind") {
        Some("Agent") => Principal::Agent(name),
        Some("Human") => Principal::Human(name),
        other => return Err(format!("a reviewer of kind {other:?}")),
    };
    let cluster = ClusterId(hash_domain("org.frankenconcrete.disclosure.v1", b"IRS Notice 2026-50"));
    let claim = |measurand, words: &str, locator: String| {
        let class = reading_class(measurand, &Method::ReadByReviewer, &reviewer);
        let statement = Statement {
            world: ExecutionMode::Replay,
            subject: Subject::File(sha256),
            // What the page says on the day it was read; it covers no other period.
            stamp: QuadStamp {
                valid_from: read_at,
                valid_to: read_at,
                collected: read_at,
                available: read_at,
                recorded: read_at,
            },
            measurand,
            value: Value::Words(words.to_owned()),
            author: reviewer.clone(),
        };
        let place = Place { sha256, locator };
        Claim::observe(statement, class, EvidenceOrigin::ObservedPublic, place, cluster, ConfLabel::public(), None)
    };
    let readings = arr(fx, "readings");
    for reading in readings {
        let id = text(reading, "id").unwrap_or("?");
        let anchor = |key: &str| reading.get("section").and_then(|section| text(section, key)).unwrap_or("");
        let locator = format!("after {:?} and before {:?}", anchor("after"), anchor("before"));
        let quote = text(reading, "quote").unwrap_or("");
        let verified = claim(Measurand::Wording, quote, locator.clone())
            .and_then(|claim| {
                claim.verify_against_source(Reading {
                    value: Value::Words(quote.to_owned()),
                    place: Place { sha256, locator },
                    cluster,
                    label: ConfLabel::public(),
                    origin: EvidenceOrigin::ObservedPublic,
                    method: Method::FoundByProgram("xtask check-reg-notice".to_owned()),
                    reviewer: reviewer.clone(),
                    within: 0,
                    uncertainty: said("uncertainty"),
                    caveat: Some(said("caveat")),
                    read_at,
                })
            })
            .map_err(|code| format!("{id}: {code}"))?;
        let class = verified.evidence().class().name();
        if Some(class) != text(reading, "class") {
            return Err(format!("{id} is {class} here and {:?} there", text(reading, "class")));
        }
    }
    let routes = arr(fx, "routes");
    for route in routes {
        let id = text(route, "id").unwrap_or("?");
        let meaning = claim(Measurand::Meaning, text(route, "notice_effect").unwrap_or(""), id.to_owned())
            .map_err(|code| format!("{id}: {code}"))?;
        // A record may call its reading of the words less than it is, and never more.
        let class = text(route, "class").and_then(EvidenceClassKind::from_name).ok_or(format!("{id} has no class"))?;
        meaning.may_be_called(class, &[]).map_err(|code| format!("{id} as {}: {code}", class.name()))?;
    }
    Ok((readings.len(), routes.len()))
}

/// GATE-REG-06 over the fixture, the capture manifest, the pinned files (`read`, relative to the checkout) and the
/// receipt [`SCRIPT`] printed under `python`.
#[must_use]
pub fn check_reg_notice(
    fixture: &[u8],
    manifest: &[u8],
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    python: &str,
    outcome: &Result<String, String>,
) -> CheckRun {
    let mut run = CheckRun::default();
    let receipt = match outcome {
        Err(e) => {
            run.violations.push(violation(FAILED, e.clone()));
            return run;
        }
        Ok(s) => match Json::parse(s.trim()) {
            Ok(j) if text(&j, "schema") == Some("reg-notice/1") && text(&j, "fixture") == Some("FX-REG-NOTICE-01") => j,
            Ok(_) => {
                run.violations
                    .push(violation(FAILED, "the receipt is not a reg-notice/1 FX-REG-NOTICE-01 receipt".into()));
                return run;
            }
            Err(e) => {
                run.violations.push(violation(FAILED, format!("the receipt is not JSON: {e}")));
                return run;
            }
        },
    };
    let fx = match std::str::from_utf8(fixture)
        .map_err(|e| e.to_string())
        .and_then(|s| Json::parse(s).map_err(|e| e.to_string()))
    {
        Ok(j)
            if text(&j, "schema") == Some("reg-fixture/1")
                && text(&j, "id") == Some("FX-REG-NOTICE-01")
                && text(&j, "gate") == Some("GATE-REG-06") =>
        {
            j
        }
        Ok(_) => {
            run.violations
                .push(violation(PIN, format!("{FIXTURE} is not the reg-fixture/1 FX-REG-NOTICE-01 for GATE-REG-06")));
            return run;
        }
        Err(e) => {
            run.violations.push(violation(PIN, format!("{FIXTURE}: {e}")));
            return run;
        }
    };
    let rows: Vec<Json> = String::from_utf8_lossy(manifest)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| Json::parse(l).ok())
        .collect();

    // Pinned: every source re-hashed here and matched to its manifest row.
    let sources = arr(&fx, "sources");
    let (mut pinned, mut reading_page, mut reading_digest) = (Vec::new(), None, None);
    let mut read_at = None;
    for src in sources {
        let role = text(src, "role").unwrap_or("?");
        let fields: Vec<&str> =
            ["url", "path", "sha256", "fetched_at"].into_iter().filter(|k| filled(src, k).is_none()).collect();
        if !fields.is_empty() {
            run.violations.push(violation(PIN, format!("source {role}: no {}", fields.join(", "))));
            continue;
        }
        let (url, path, digest, at) = (
            text(src, "url").unwrap_or(""),
            text(src, "path").unwrap_or(""),
            text(src, "sha256").unwrap_or(""),
            text(src, "fetched_at").unwrap_or(""),
        );
        let Some(bytes) = read(path) else {
            run.violations.push(violation(PIN, format!("source {role}: {path} is missing")));
            continue;
        };
        let actual = hex(&sha256(&bytes));
        if actual != digest {
            run.violations
                .push(violation(PIN, format!("source {role}: {path} hashes to {actual}, not the pinned {digest}")));
            continue;
        }
        let row = rows.iter().find(|r| text(r, "sha256") == Some(digest));
        let agrees = row.is_some_and(|r| {
            text(r, "url") == Some(url)
                && text(r, "path") == Some(path)
                && text(r, "captured_at") == Some(at)
                && matches!(r.get("bytes"), Some(Json::Int(n)) if *n == bytes.len() as i128)
        });
        if !agrees {
            run.violations.push(violation(
                PIN,
                format!("source {role}: {MANIFEST} has no row for {digest} with its URL, path, fetch time and length"),
            ));
            continue;
        }
        if text(src, "role") == Some("reading") {
            reading_page = Some(String::from_utf8_lossy(&bytes).into_owned());
            reading_digest = Some(digest.to_owned());
            read_at = micros(at).map(ConcreteTime::from_micros);
        }
        pinned.push(format!("{role} {}… ({} bytes, fetched {at})", &digest[..12], bytes.len()));
    }
    for role in ["reading", "bulletin_pdf"] {
        if !sources.iter().any(|s| text(s, "role") == Some(role)) {
            run.violations.push(violation(PIN, format!("no {role} source is pinned")));
        }
    }
    let receipt_sources: Vec<(&str, &str)> =
        arr(&receipt, "sources").iter().filter_map(|s| Some((text(s, "role")?, text(s, "sha256")?))).collect();
    for src in sources {
        let pair = (text(src, "role").unwrap_or(""), text(src, "sha256").unwrap_or(""));
        if !receipt_sources.contains(&pair) {
            run.violations.push(violation(
                PIN,
                format!("the receipt hashed source {} to something other than {}", pair.0, pair.1),
            ));
        }
    }
    let Some(page) = reading_page else {
        run.violations.push(violation(PIN, "the reading page is not pinned, so nothing can be read".into()));
        return run;
    };
    let full = normalise(&page);

    // The edition: the bulletin's issue and the notice's page, each once on the page.
    let edition = arr(&fx, "edition_readings");
    let receipt_edition = receipt.get("edition_readings");
    let mut located = Vec::new();
    for want in EDITION {
        match edition.iter().find(|e| text(e, "quote").is_some_and(|q| q.contains(want))) {
            None => run.violations.push(violation(PIN, format!("no edition reading locates {want:?}"))),
            Some(e) => {
                let (id, quote) = (text(e, "id").unwrap_or("?"), text(e, "quote").unwrap_or(""));
                let here = full.matches(quote).count();
                let there = receipt_edition.and_then(|r| r.get(id)).and_then(|r| text(r, "occurrences_in_bulletin"));
                if here != 1 || there != Some("1") {
                    run.violations.push(violation(
                        QUOTE,
                        format!("{id} {quote:?} occurs {here} times here and {there:?} times in the receipt, not once"),
                    ));
                } else {
                    located.push(format!("{id} {quote:?}"));
                }
            }
        }
    }

    // Recorded: the VerifyAgainstSource record.
    let mut reviewer_kind = None;
    match fx.get("verify_against_source") {
        None => run
            .violations
            .push(violation(RECORD, "no VerifyAgainstSource record, so the safe-harbor path stays Unknown".into())),
        Some(vas) => {
            let missing: Vec<&str> = VAS_FIELDS.into_iter().filter(|k| filled(vas, k).is_none()).collect();
            let reviewer = vas.get("reviewer");
            reviewer_kind = reviewer.and_then(|r| filled(r, "kind"));
            if !missing.is_empty() || reviewer_kind.is_none() || reviewer.and_then(|r| filled(r, "id")).is_none() {
                let mut gaps = missing.join(", ");
                if reviewer_kind.is_none() || reviewer.and_then(|r| filled(r, "id")).is_none() {
                    gaps.push_str(if gaps.is_empty() { "reviewer kind and id" } else { ", reviewer kind and id" });
                }
                run.violations.push(violation(RECORD, format!("the VerifyAgainstSource record has no {gaps}")));
            }
            if text(vas, "source_digest") != reading_digest.as_deref() {
                run.violations.push(violation(
                    RECORD,
                    format!(
                        "the record reads digest {:?}, not the pinned reading page's {:?}",
                        text(vas, "source_digest"),
                        reading_digest
                    ),
                ));
            }
        }
    }

    // Read: every quote between its section anchors, here and in the receipt; one notice text everywhere.
    let span_anchors = fx.get("span").map(|s| (text(s, "from").unwrap_or(""), text(s, "to").unwrap_or("")));
    let notice = match span_anchors.map(|(from, to)| span(&full, from, to)) {
        Some(Ok(n)) => n,
        Some(Err(e)) => {
            run.violations.push(violation(QUOTE, e));
            return run;
        }
        None => {
            run.violations.push(violation(QUOTE, "the fixture names no span".into()));
            return run;
        }
    };
    let here = hex(&sha256(notice.as_bytes()));
    let script = receipt.get("span").and_then(|s| text(s, "text_sha256"));
    let pinned_text = text(&fx, "span_text_sha256");
    if script != Some(here.as_str()) || pinned_text != Some(here.as_str()) {
        run.violations.push(violation(
            QUOTE,
            format!(
                "the notice text hashes to {here} here, {script:?} in the receipt and {pinned_text:?} in the fixture"
            ),
        ));
    }
    let readings = arr(&fx, "readings");
    let receipt_readings = receipt.get("readings");
    let mut found: BTreeSet<&str> = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for r in readings {
        let id = text(r, "id").unwrap_or("?");
        if !ids.insert(id) {
            run.violations.push(violation(ROUTE, format!("reading id {id} is used twice")));
        }
        let section = r.get("section");
        let (after, before) = (
            section.and_then(|s| text(s, "after")).unwrap_or(""),
            section.and_then(|s| text(s, "before")).unwrap_or(""),
        );
        let quote = text(r, "quote").unwrap_or("");
        let mine = in_section(notice, after, before, quote);
        let theirs =
            receipt_readings.and_then(|x| x.get(id)).map(|x| matches!(x.get("in_section"), Some(Json::Bool(true))));
        match (&mine, theirs) {
            (Ok(()), Some(true)) => {
                found.insert(id);
            }
            _ => run.violations.push(violation(
                QUOTE,
                format!(
                    "{id} ({}): here {}, in the receipt {}",
                    text(r, "label").unwrap_or(""),
                    mine.as_ref().err().map_or("found", String::as_str),
                    match theirs {
                        Some(true) => "found",
                        Some(false) => "not found",
                        None => "absent",
                    }
                ),
            )),
        }
        if text(r, "class") != Some("Measured") {
            run.violations.push(violation(
                CLASS,
                format!("{id} is a verbatim reading, so Measured text, not {:?}", text(r, "class")),
            ));
        }
    }
    for e in edition {
        if text(e, "class") != Some("Measured") {
            run.violations.push(violation(
                CLASS,
                format!(
                    "{} is a verbatim reading, so Measured text, not {:?}",
                    text(e, "id").unwrap_or("?"),
                    text(e, "class")
                ),
            ));
        }
    }
    if readings.is_empty() {
        run.violations.push(violation(QUOTE, "the record holds no readings".into()));
    }

    // Routes: ADR-CO2-05's two present; every condition backed; interpretation classes only.
    let allowed: &[&str] = if reviewer_kind == Some("Agent") { &["Assertion"] } else { &["Assertion", "Elicited"] };
    let routes = arr(&fx, "routes");
    for (id, kind) in ROUTES {
        if !routes.iter().any(|r| text(r, "id") == Some(id) && text(r, "kind") == Some(kind)) {
            run.violations.push(violation(ROUTE, format!("no {kind} route {id} (ADR-CO2-05)")));
        }
    }
    let (mut conditions, mut route_ids, mut summary) = (0, BTreeSet::new(), Vec::new());
    for r in routes {
        let id = text(r, "id").unwrap_or("?");
        let kind = text(r, "kind").unwrap_or("?");
        if !route_ids.insert(id) {
            run.violations.push(violation(ROUTE, format!("route id {id} is used twice")));
        }
        if !["Primary", "AlternateVerification", "NotARoute"].contains(&kind) {
            run.violations.push(violation(
                ROUTE,
                format!("{id}: kind {kind:?} is not Primary, AlternateVerification or NotARoute"),
            ));
        }
        let class = text(r, "class");
        if !class.is_some_and(|c| allowed.contains(&c)) {
            run.violations.push(violation(
                CLASS,
                format!(
                    "{id} is an interpretation read by {reviewer_kind:?}, so {}, not {class:?}",
                    allowed.join(" or ")
                ),
            ));
        }
        if filled(r, "notice_effect").is_none() {
            run.violations.push(violation(ROUTE, format!("{id}: no notice_effect says what the notice does to it")));
        }
        let conds = arr(r, "conditions");
        if conds.is_empty() && kind != "NotARoute" {
            run.violations.push(violation(ROUTE, format!("{id}: a {kind} route with no conditions")));
        }
        for c in conds {
            conditions += 1;
            let cid = text(c, "id").unwrap_or("?");
            let cites: Vec<&str> = arr(c, "readings")
                .iter()
                .filter_map(|x| if let Json::Str(s) = x { Some(s.as_str()) } else { None })
                .collect();
            let unbacked: Vec<&str> = cites.iter().copied().filter(|x| !found.contains(x)).collect();
            if cites.is_empty() || !unbacked.is_empty() {
                run.violations.push(violation(
                    ROUTE,
                    format!("{id} {cid}: cites {cites:?}, of which {unbacked:?} are not found readings"),
                ));
            }
            if filled(c, "text").is_none() || filled(c, "input").is_none() {
                run.violations.push(violation(ROUTE, format!("{id} {cid}: no text or no input")));
            }
        }
        summary.push(format!("{id} {kind} ({} conditions)", conds.len()));
    }

    run.arith.push((
        "pinned".to_owned(),
        format!(
            "{} of {} sources pinned with URL, SHA-256 (recomputed here) and fetch time, each matching its {MANIFEST} row: {}; edition located once each: {}",
            pinned.len(),
            sources.len(),
            pinned.join("; "),
            located.join(", ")
        ),
    ));
    if run.violations.is_empty() {
        match as_claims(&fx, reading_digest.as_deref().unwrap_or(""), read_at) {
            Ok((quotes, meanings)) => run.arith.push((
                "claims".to_owned(),
                format!(
                    "{quotes} quotes as claims, each verified against the page by this check (FoundByProgram) and so \
                     Measured; {meanings} routes as claims about what the words mean, each {}",
                    allowed.join(" or ")
                ),
            )),
            Err(why) => run.violations.push(violation(CLASS, format!("the record as claims: {why}"))),
        }
    }
    if let Some(vas) = fx.get("verify_against_source") {
        let digest: String = reading_digest.unwrap_or_default().chars().take(12).collect();
        run.arith.push((
            "verify".to_owned(),
            format!(
                "VerifyAgainstSource {} on the reading page's digest {digest}…; reviewer {} {}; method, uncertainty and caveat stated",
                text(vas, "claim").unwrap_or("?"),
                reviewer_kind.unwrap_or("?"),
                vas.get("reviewer").and_then(|r| text(r, "id")).unwrap_or("?")
            ),
        ));
    }
    run.arith.push((
        "readings".to_owned(),
        format!(
            "{} of {} readings found verbatim between their section anchors by {SCRIPT} under {python} -I -S and by this check's own normaliser; notice text sha256 {here} ({} chars), the same in the fixture, the receipt and here",
            found.len(),
            readings.len(),
            notice.chars().count()
        ),
    ));
    run.arith.push((
        "routes".to_owned(),
        format!(
            "{} routes: {}; {conditions} conditions, each citing found readings; every reading Measured, every route {} (reviewer {})",
            routes.len(),
            summary.join(", "),
            allowed.join(" or "),
            reviewer_kind.unwrap_or("?")
        ),
    ));
    run.arith.push((
        "not built".to_owned(),
        "the regulatory registry and binding_at (P3C §23.4) that would evaluate these paths, so no S11 binding is computed here (GATE-REG-01/02, M1); counsel or owner review of the routes, which stay Assertion until then; fixtures for the facts the conditions need (the EPA's e-GGRT launch date per reporting year, MRV plan approvals), Notice 2026-1 and T.D. 9944; the re-fetch (reg_notice.py --refetch) runs by hand, not in CI".to_owned(),
    ));
    run
}

#[cfg(test)]
mod tests {
    use super::{in_section, normalise, span};

    #[test]
    fn normalise_matches_the_scripts_definition() {
        let html = "<html><head><style>p {x: 1}</style><script>var a = '<p>';</script></head><body>\
            <p>A&amp;B&#039;s\n\n<em>safe</em>&nbsp;harbor</p><!-- note --><p>27914:2026&#x2014;Carbon \
            &mdash; &lt;tag&gt; &amp;lt; &#xD800; &#99999999999;</p><SCRIPT type=x>hidden</SCRIPT >\
            <scripts>shown</scripts></body></html>";
        assert_eq!(
            normalise(html),
            "A&B's safe harbor 27914:2026—Carbon &mdash; <tag> &lt; &#xD800; &#99999999999; shown"
        );
        assert_eq!(normalise("a < b and <unclosed"), "a < b and <unclosed");
        assert_eq!(normalise("x\u{1f}y\u{a0}z"), "x y z");
    }

    #[test]
    fn spans_and_sections() {
        let t = "intro A body one B body two C end";
        let n = span(t, "A", "C").expect("span");
        assert_eq!(n, "A body one B body two C");
        assert!(span(t, "body", "C").is_err());
        assert!(span(t, "A", "Z").is_err());
        assert!(in_section(n, "A", "B", "one").is_ok());
        assert!(in_section(n, "A", "B", "two").is_err());
        assert!(in_section(n, "body", "B", "one").is_err());
        assert!(in_section(n, "A", "B", "").is_err());
    }
}
