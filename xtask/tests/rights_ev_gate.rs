//! GATE-RIGHTS-EV-01 over the real registry, and FX-RIGHTS-EV-01: each kind of false evidence is refused by name.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use xtask::rights_ev_gate::{MANIFEST, REGISTRY, check_rights_ev, words};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_owned()
}

fn file(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap()
}

fn read(path: &str) -> Option<Vec<u8>> {
    std::fs::read(root().join(path)).ok()
}

fn names(run: &xtask::CheckRun) -> BTreeSet<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

/// The names of the violations when `from` is replaced once by `to` in the real registry.
fn after(from: &str, to: &str) -> BTreeSet<&'static str> {
    let registry = file(REGISTRY);
    assert!(registry.contains(from), "{from:?} is not in the registry");
    let run = check_rights_ev(&registry.replacen(from, to, 1), &file(MANIFEST), &read);
    assert_eq!(run.exit(), 8);
    run.violations.iter().map(|v| v.name).collect()
}

#[test]
fn the_real_registry_passes() {
    let registry = file(REGISTRY);
    let run = check_rights_ev(&registry, &file(MANIFEST), &read);
    assert!(run.violations.is_empty(), "{:#?}", run.violations);
    // Counted here from the lines of the file: every use that a row grants, but not that it may be read at all.
    let sources = registry.lines().filter(|line| *line == "[[source]]").count();
    let granted = |line: &&str| line.contains(" = \"Granted") && !line.starts_with("access = ");
    let grants = registry.lines().filter(granted).count();
    assert!(sources >= 30 && grants >= 238, "{grants} grants, {sources} sources");
    let counted = format!("{grants} grants beyond Access on {sources} sources");
    assert!(run.arith.iter().any(|(_, line)| line.starts_with(&counted)), "{counted}: {:?}", run.arith);
}

#[test]
fn fx_rights_ev_01_the_registry_before_this_gate_fails() {
    // The registry as it stood at b4231ae: 12 digests of empty input and 6 typed patterns, none of them stored.
    let old = file("fixtures/rights/sources-b4231ae.toml");
    let run = check_rights_ev(&old, &file(MANIFEST), &read);
    let missing = |sha: &str| {
        run.violations.iter().filter(|v| v.name == "TermsNotStored" && v.detail.contains(&format!("{sha:?}"))).count()
    };
    assert_eq!(missing("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"), 12);
    assert_eq!(run.violations.iter().filter(|v| v.name == "TermsNotStored").count(), 18);
    for name in ["TermsNotStored", "GrantWithoutClause", "CapturedWithoutRights"] {
        assert!(names(&run).contains(name), "{name}: {:?}", run.violations);
    }
}

#[test]
fn fx_rights_ev_01_false_evidence_is_refused() {
    let usgs = "d5c4ab8befe6da8d29f0fc01d4c90963eed3240e495620947fe0c9f0471ae2aa";
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let pattern = "a1b2c3d4e5f60718293a4b5c6d7e8f901234567890abcdef1234567890abcdef";
    let registry = file(REGISTRY);
    let source = format!("terms_sha256 = \"{usgs}\"");
    for false_digest in [empty, pattern] {
        // On a source row, and then everywhere, so that the terms row agrees with it.
        assert!(after(&source, &format!("terms_sha256 = \"{false_digest}\"")).contains("TermsNotStored"));
        let everywhere = registry.replace(usgs, false_digest);
        for stored in [None, Some(Vec::new()), read(&format!("archive/terms/{usgs}/page.html"))] {
            let reader = |path: &str| if path.contains(false_digest) { stored.clone() } else { read(path) };
            assert!(names(&check_rights_ev(&everywhere, &file(MANIFEST), &reader)).contains("TermsNotStored"));
        }
    }
    // The page was deleted, or one byte of it changed.
    let gone = |path: &str| if path.contains(usgs) { None } else { read(path) };
    assert!(names(&check_rights_ev(&registry, &file(MANIFEST), &gone)).contains("TermsNotStored"));
    let changed = |path: &str| {
        let mut page = read(path)?;
        if path.contains(usgs) {
            page[100] ^= 1;
        }
        Some(page)
    };
    assert!(names(&check_rights_ev(&registry, &file(MANIFEST), &changed)).contains("TermsNotStored"));
}

#[test]
fn a_grant_needs_a_clause_and_a_clause_needs_its_page() {
    assert!(
        after("in the U.S. Public Domain\"", "in the public domain of every country\"").contains("ClauseNotInTerms")
    );
    let long = "USGS-authored or produced data and information are considered to be in the U.S. Public Domain";
    assert!(after(long, "U.S. Public Domain").contains("ClauseNotInTerms"), "a quote too short to mean anything");
    assert!(after("clauses = [\"USGS-PD\", ", "clauses = [\"USGS-XX\", ").contains("ClauseNotInTerms"));
    // Statistics Canada's clause about its own information says nothing of works adapted from it.
    let cut =
        after("clauses = [\"STATCAN-INFORMATION\", \"STATCAN-VALUE-ADDED\", ", "clauses = [\"STATCAN-INFORMATION\", ");
    assert_eq!(cut, BTreeSet::from(["GrantWithoutClause"]));
    // Its rule against identifying a business may not fall off the row.
    let dropped = after("\"KeepNotice\", \"ContractualUse\"]", "\"KeepNotice\"]");
    assert_eq!(dropped, BTreeSet::from(["ObligationDropped"]));
}

#[test]
fn an_archived_source_needs_the_right_to_analyse_and_keep_it() {
    assert!(after("source_id = \"CEN-08\"", "source_id = \"CEN-09\"").contains("CapturedWithoutRights"));
    assert!(after("\"BLS-08\", \"BLS-14\"]", "\"BLS-08\", \"BLS-99\"]").contains("CapturedWithoutRights"));
    assert!(
        after("internal_analysis = \"Granted\"", "internal_analysis = \"Unknown\"").contains("CapturedWithoutRights")
    );
    // Without a stored page, a permissive row grants nothing beyond Access.
    let no_terms = after(
        "terms_sha256 = \"2685b1be3496e19121d043a54eefa8d3ff8a654495b0a3df08c5b6f83e290153\"",
        "terms_sha256 = \"\"",
    );
    assert_eq!(no_terms, BTreeSet::from(["CapturedWithoutRights"]));
}

#[test]
fn a_page_is_read_as_a_reader_sees_it() {
    let page =
        "<p>You are\n free <a href=\"x\">to&nbsp;use</a> it.</p><SCRIPT>if (a > b) free()</SCRIPT><!-- not > this -->.";
    assert_eq!(words(page), "Youarefreetouseit..");
    assert_eq!(words("no closing <b"), "noclosing");
}
