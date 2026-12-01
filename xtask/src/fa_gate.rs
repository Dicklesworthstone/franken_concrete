//! GATE-FA-02 (plan §35.8; INV-FAB-1): `check-fa-link`. franken_accounting is reached only through the subprocess
//! bridge, so no FC lock may resolve a package named `fa`, `fa-*` or `fa_*` (FCONC-REF-500 FaLinkRefused).
//!
//! The plan reads the lock through `cargo metadata`. This reads every `Cargo.lock` in the checkout directly, which
//! lists every package any target or feature can resolve, so it is at least as strict.

use std::path::{Path, PathBuf};

use super::ot_gate::lock_packages;
use super::{CheckRun, violation};

const FA_LINK: (&str, &str, i32) = ("FCONC-REF-500", "FaLinkRefused", 8);
const NO_LOCK: (&str, &str, i32) = ("GATE-FA-02", "NoLockFound", 8);

/// Whether a lock package name is a franken_accounting package (`fa`, `fa-*`, `fa_*`, any case).
#[must_use]
pub fn fa_package(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n == "fa" || n.starts_with("fa-") || n.starts_with("fa_")
}

/// Every `Cargo.lock` under `root`, sorted. Directories named `target` or starting with `.` are skipped.
#[must_use]
pub fn fc_locks(root: &Path) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if p.is_dir() {
                if !name.starts_with('.') && name != "target" {
                    walk(&p, out);
                }
            } else if name == "Cargo.lock" {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out.sort();
    out
}

/// GATE-FA-02 over `(path, text)` locks.
#[must_use]
pub fn check_fa_link(locks: &[(String, String)]) -> CheckRun {
    let mut run = CheckRun::default();
    let mut total = 0;
    for (path, text) in locks {
        let packages = lock_packages(text);
        total += packages.len();
        for p in packages.iter().filter(|p| fa_package(p)) {
            run.violations
                .push(violation(FA_LINK, format!("{path}: package {p}; franken_accounting is reached only through the subprocess bridge")));
        }
        run.step(path, format!("{} packages", packages.len()));
    }
    let paths = locks.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>().join(", ");
    run.arith.push((
        "fa".to_owned(),
        format!(
            "{} FC lock(s) read ({paths}): {total} packages, {} named fa, fa-* or fa_*; pass rule: 0",
            locks.len(),
            run.violations.len()
        ),
    ));
    if locks.is_empty() {
        run.violations.push(violation(NO_LOCK, "no Cargo.lock found, so the check has nothing to read".to_owned()));
    }
    run
}
