//! `GATE-REL-DSR-01` (M0 repo-hygiene and verifier-presence leg, plan §30.11, `ADR-SUB-13`, `INV-SUB-9`, `PX-REL-01`):
//! `check-rel-dsr`.
//!
//! Enforces that zero files exist under `.github/workflows/` (refusing code 526 if any GitHub Actions
//! workflow is present) and confirms that the standalone offline verifier `crates/fconc-verify/src/release.rs`
//! defines qualification/release binding and `FMT-PROV-1` provenance types.

use std::path::Path;

use super::{CheckRun, violation};

const WORKFLOW: (&str, &str, i32) = ("GATE-REL-DSR-01", "WorkflowOrForeignRelease", 8);
const VERIFIER: (&str, &str, i32) = ("GATE-REL-DSR-01", "ReleaseVerifierMissing", 8);

/// Recursively collects sorted repo-relative paths (files or symlinks) under `.github/workflows` (empty when absent).
#[must_use]
pub fn workflow_files(root: &Path) -> Vec<String> {
    let dir = root.join(".github/workflows");
    let Ok(dir_meta) = std::fs::symlink_metadata(&dir) else {
        return Vec::new();
    };
    if dir_meta.file_type().is_symlink() || !dir_meta.is_dir() {
        return vec![dir.strip_prefix(root).unwrap_or(&dir).display().to_string()];
    }
    let mut out = Vec::new();
    let mut stack = vec![dir];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
            if meta.file_type().is_symlink() {
                out.push(p.strip_prefix(root).unwrap_or(&p).display().to_string());
            } else if meta.is_dir() {
                stack.push(p);
            } else {
                out.push(p.strip_prefix(root).unwrap_or(&p).display().to_string());
            }
        }
    }
    out.sort();
    out
}

/// Runs `GATE-REL-DSR-01` M0 repo-hygiene leg over the discovered `.github/workflows` paths and
/// `crates/fconc-verify/src/release.rs` contents.
#[must_use]
pub fn check_rel_dsr(workflows: &[String], release_verifier_src: Option<&str>) -> CheckRun {
    let mut run = CheckRun::default();
    for wf in workflows {
        run.violations.push(violation(
            WORKFLOW,
            format!("{wf}: GitHub Actions workflow forbidden by ADR-SUB-13 / INV-SUB-9 (use dsr)"),
        ));
    }
    let required_symbols = [
        "pub struct QualificationReceipt",
        "pub struct ReleaseReceipt",
        "pub struct AgentProvenance",
        "pub fn verify_release_binding",
    ];
    let mut present_symbols = 0usize;
    match release_verifier_src {
        None => run.violations.push(violation(
            VERIFIER,
            "crates/fconc-verify/src/release.rs is missing".to_owned(),
        )),
        Some(src) => {
            for sym in required_symbols {
                if src.contains(sym) {
                    present_symbols += 1;
                } else {
                    run.violations.push(violation(
                        VERIFIER,
                        format!("crates/fconc-verify/src/release.rs lacks {sym:?}"),
                    ));
                }
            }
        }
    }
    run.step("workflows", format!("{} file(s) under .github/workflows/", workflows.len()));
    run.step("verifier", format!("{present_symbols}/{} DSR release-binding symbols present", required_symbols.len()));
    run.arith.push((
        "hygiene".to_owned(),
        format!(
            "{} files under .github/workflows/ (pass rule: 0; ADR-SUB-13 / PX-REL-01 refuses code 526); {present_symbols}/{} fconc-verify release-binding symbols present",
            workflows.len(),
            required_symbols.len()
        ),
    ));
    run.arith.push((
        "not built".to_owned(),
        "live dsr build/sign/tag/release execution and minisign verification are deferred to release cutting; offline QualificationReceipt/ReleaseReceipt/revocation binding is verified in fconc-verify unit tests".to_owned(),
    ));
    run
}
