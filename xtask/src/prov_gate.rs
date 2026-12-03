//! `GATE-PROV-01` (plan P5A §30.7, §30.11; `ADR-SUB-10`, `FMT-PROV-1`): `check-prov`.
//!
//! Verifies that:
//! 1. `crates/fconc-verify/src/release.rs` defines `AgentProvenance` (`FMT-PROV-1`) and binds both `runner` and
//!    `authors` provenance records on `QualificationReceipt` and `ReleaseReceipt`.
//! 2. Zero production admission, scoring, or verification readers across `crates/fconc-*/src/` branch on
//!    `AgentProvenance` (`provider`, `model`, `class`, `session_id`), and `verify_release_binding` does not read
//!    `runner` or `authors` (`ADR-SUB-10`).

use crate::qty_gate::production_lines;

use super::{CheckRun, violation};

const SCHEMA: (&str, &str, i32) = ("GATE-PROV-01", "ProvenanceRecordMissing", 8);
const READER: (&str, &str, i32) = ("GATE-PROV-01", "ProvenanceReadInGateOrCode", 8);

const RELEASE_FILE: &str = "crates/fconc-verify/src/release.rs";

fn strip_string_literals(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_str = false;
    let mut escaped = false;
    for ch in line.chars() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
            out.push(' ');
        } else if ch == '"' {
            in_str = true;
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

fn has_ident(code: &str, target: &str) -> bool {
    code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|t| t == target)
}

/// Runs `GATE-PROV-01` over `(repo_rel_path, source_text)` workspace Rust files.
#[must_use]
pub fn check_prov(files: &[(String, String)]) -> CheckRun {
    let mut run = CheckRun::default();

    // 1. Check release.rs embeds dual provenance records (runner + authors) and verify_release_binding never reads them.
    let release_src = files.iter().find(|(p, _)| p == RELEASE_FILE).map(|(_, s)| s.as_str());
    let mut dual_ok = false;
    let mut binding_clean = false;
    match release_src {
        None => run.violations.push(violation(SCHEMA, format!("{RELEASE_FILE} is missing"))),
        Some(src) => {
            let required = [
                "pub enum AgentClass",
                "pub struct AgentProvenance",
                "pub runner: AgentProvenance",
                "pub authors: Vec<AgentProvenance>",
            ];
            let mut missing = Vec::new();
            for pat in required {
                if !src.contains(pat) {
                    missing.push(pat);
                }
            }
            // Both QualificationReceipt and ReleaseReceipt must carry runner and authors (2 occurrences each).
            let runner_fields = src.matches("pub runner: AgentProvenance").count();
            let author_fields = src.matches("pub authors: Vec<AgentProvenance>").count();
            if !missing.is_empty() || runner_fields < 2 || author_fields < 2 {
                run.violations.push(violation(
                    SCHEMA,
                    format!(
                        "{RELEASE_FILE}: missing FMT-PROV-1 dual provenance fields (missing={missing:?}, runner_fields={runner_fields}, author_fields={author_fields})"
                    ),
                ));
            } else {
                dual_ok = true;
            }

            // Inspect verify_release_binding body (production lines only): must not access `.runner` or `.authors`.
            if let Some(start) = src.find("pub fn verify_release_binding") {
                let tail = &src[start..];
                let body = tail.split("#[cfg(test)]").next().unwrap_or(tail);
                let mut leaked = false;
                for (offset, line) in body.lines().enumerate() {
                    let trimmed = line.trim_start();
                    if trimmed.starts_with("//") {
                        continue;
                    }
                    let code = strip_string_literals(line);
                    if code.contains(".runner") || code.contains(".authors") || has_ident(&code, "AgentClass") {
                        leaked = true;
                        run.violations.push(violation(
                            READER,
                            format!("{RELEASE_FILE}: verify_release_binding+{offset} reads AgentProvenance (forbidden by ADR-SUB-10)"),
                        ));
                    }
                }
                binding_clean = !leaked;
            } else {
                run.violations.push(violation(SCHEMA, format!("{RELEASE_FILE} lacks pub fn verify_release_binding")));
            }
        }
    }

    // 2. Scan every other production fconc-* source file: 0 readers of AgentProvenance or AgentClass.
    let mut scanned = 0usize;
    let mut foreign_readers = 0usize;
    for (path, text) in files.iter().filter(|(p, _)| p.starts_with("crates/fconc-") && p.contains("/src/")) {
        scanned += 1;
        if path == RELEASE_FILE {
            continue;
        }
        for (line_no, line) in production_lines(text) {
            let code = strip_string_literals(line);
            if has_ident(&code, "AgentProvenance")
                || has_ident(&code, "AgentClass")
                || code.contains(".runner.")
                || code.contains(".authors")
            {
                foreign_readers += 1;
                run.violations.push(violation(
                    READER,
                    format!("{path}:{line_no}: production code reads AgentProvenance/AgentClass (ADR-SUB-10 forbids gating on provenance)"),
                ));
            }
        }
    }

    run.step("schema", format!("dual_provenance={dual_ok}, binding_clean={binding_clean}"));
    run.step("readers", format!("{scanned} fconc-* production files scanned, {foreign_readers} reader(s)"));
    run.arith.push((
        "provenance".to_owned(),
        format!(
            "FMT-PROV-1 dual provenance (runner + authors) on QualificationReceipt and ReleaseReceipt={dual_ok}; verify_release_binding provenance-blind={binding_clean}; {foreign_readers} production readers of AgentProvenance/AgentClass across {scanned} fconc-* src files; pass rule: true, true, 0"
        ),
    ));
    run
}
