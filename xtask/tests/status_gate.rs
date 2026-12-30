//! GATE-REG-01 and GATE-REG-02 over the compiled table, and each way they must fail.

use std::path::Path;

use xtask::CheckRun;
use xtask::status_gate::{CASES, TABLE, check_instruments, check_pending};

fn changed(path: &str, [from, to]: [&str; 2]) -> String {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join(path)).unwrap();
    assert!(text.contains(from), "{from}");
    text.replacen(from, to, 1)
}

fn names(run: &CheckRun) -> Vec<&'static str> {
    assert_eq!(run.exit(), if run.violations.is_empty() { 0 } else { 8 }, "{:?}", run.violations);
    let mut names: Vec<_> = run.violations.iter().map(|violation| violation.name).collect();
    names.dedup();
    names
}

/// What the first gate finds after one change to the table and one to the typed cases.
fn cases(table: [&str; 2], typed: [&str; 2]) -> Vec<&'static str> {
    names(&check_instruments(&changed(TABLE, table), &changed(CASES, typed)))
}

/// What the second gate finds after one change to the table.
fn pending(table: [&str; 2]) -> Vec<&'static str> {
    names(&check_pending(&changed(TABLE, table)))
}

const SAME: [&str; 2] = ["", ""];

#[test]
fn the_table_as_it_is_passes_both() {
    assert_eq!(cases(SAME, SAME), [""; 0]);
    assert_eq!(pending(SAME), [""; 0]);
    let run = check_instruments(&changed(TABLE, SAME), &changed(CASES, SAME));
    assert!(run.steps.iter().any(|(_, text)| text.starts_with("72 answers")), "{:?}", run.steps);
}

#[test]
fn a_wrong_stage_day_or_case_is_noticed() {
    // The day that MSHA took back in April 2026 stands again.
    assert_eq!(cases(["\"from\": \"never\"", "\"from\": \"2026-04-08\""], SAME), ["CaseDiffers"]);
    assert_eq!(cases(SAME, ["\"Voluntary\"", "\"Effective\""]), ["CaseDiffers"]);
    assert_eq!(cases(SAME, ["\"id\": \"workplace-silica\"", "\"id\": \"silica\""]), ["CaseDiffers"]);
    assert_eq!(cases(SAME, ["\"2025-01-01\", ", ""]), ["CaseDiffers", "CasesMissing"]);
}

#[test]
fn a_table_that_cannot_be_read_is_no_pass() {
    assert_eq!(cases(["\"instruments\"", "\"rows\""], SAME), ["TableUnread"]);
    assert_eq!(cases(SAME, ["\"cases\"", "\"rows\""]), ["TableUnread"]);
    assert_eq!(pending(["{", ""]), ["TableUnread"]);
}

#[test]
fn a_proposal_that_was_entered_as_a_fact_is_noticed() {
    let facts = "   \"id\": \"subpart-rr\",\n   \"what\": \"EPA takes reports of storage under 40 CFR 98 subpart RR\",\n   \"facts\": [\n";
    let ended =
        r#"{"known": "2025-09-16", "says": "outside", "value": "2025-09-16", "doc": "2025-17923", "quote": "-"},"#;
    assert_eq!(pending([facts, &format!("{facts}{ended}")]), ["PendingBinds"]);
}

#[test]
fn a_proposal_that_is_not_watched_is_noticed() {
    // As if another document had proposed it.
    assert_eq!(pending(["\"doc\": \"2025-17923\"", "\"doc\": \"2025-17924\""]), ["PendingUnwatched"]);
}
