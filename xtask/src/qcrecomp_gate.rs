//! GATE-QC-RECOMP-01, M0 toy (plan P3B §20.14; IR-18, IR-21, IR-22; GPR D01, EM-01, EM-03, EM-24): the
//! review capsule `tools/recomp/qc_recomp.py`, run under `python3 -I -S`.
//!
//! The capsule reproduces every stylized number it covers from its source model under the `superseded_chain`
//! flag, to its printed rounding:
//! - the §20.3 M* table and ≈ 310 psi per decade (B6 T1b, X7's ICC);
//! - the ≈ $64k break-even and the $4.59M / $712k / $117k rationalizing costs (B6 T1c, T1d);
//! - the gate-binding optima 1,075 / 450 / 550 psi (B3 S7, its seeded draws replayed);
//! - the ≈ 1,594 / 1,726 psi outcome-gate margins (B6 T1a; a stdlib Monte Carlo, within ±25 psi);
//! - P4 §27.9's toy optima 444 / 686 / 882 psi (C089's rule B);
//! - KILL-QUAL-1's flip margin ("flips upward above $64k"), per registered ICC member;
//! - the EM-24 ranges (the confidence set for σ and the sampling interval of s, with their margin and cement
//!   ranges), then recomputed under registered dependence (ICC in clusters of 10, AR(1));
//! - the §20.3 30-test failure probabilities under lab bias and AR(1).
//!
//! It then recomputes each under the corrected contract's toy exposure algebra (typed triggers, one exposure per trend
//! episode and per project claim, process correction at declared toy price ratios) and gives it a status: changed,
//! survived or unsupported. FX-QC-BRANCH-01…04 and the toy's FX-EXPO-CHAIN-01, -CLAIM-01 and -PROJ-01 run inside it.
//!
//! The gate fails when:
//! - the capsule does not run;
//! - a covered number is not reproduced;
//! - an item is missing or carries no status;
//! - a fixture fails;
//! - a kill row in `registries/kills.toml` states a stylized number ([`STYLIZED`]) without citing GATE-QC-RECOMP-01.
//!
//! Not built: the same citation check on promotion receipts and DecisionCards, which do not exist yet, and the M1
//! leg on `Micro-Drum-01`.

use std::path::Path;

use super::{CheckRun, violation};

type Kind = (&'static str, &'static str, i32);

const FAILED: Kind = ("GATE-QC-RECOMP-01", "CapsuleFailed", 8);
const NOT_REPRODUCED: Kind = ("GATE-QC-RECOMP-01", "StylizedNumberNotReproduced", 8);
const NO_STATUS: Kind = ("GATE-QC-RECOMP-01", "RecomputeStatusMissing", 8);
const MISSING: Kind = ("GATE-QC-RECOMP-01", "RecomputeItemMissing", 8);
const FIXTURE: Kind = ("GATE-QC-RECOMP-01", "RecomputeFixtureFailed", 8);
const UNCITED: Kind = ("GATE-QC-RECOMP-01", "StylizedNumberUncited", 8);

/// The kill registry, scanned for stylized numbers.
pub const KILLS: &str = "registries/kills.toml";

/// Stylized numbers, with their units, that may appear in a kill threshold only beside a GATE-QC-RECOMP-01
/// citation.
pub const STYLIZED: [&str; 15] = [
    "$64k",
    "$4.59M",
    "$712k",
    "$117k",
    "1,594 psi",
    "1,726 psi",
    "1,617 psi",
    "1,742 psi",
    "1,075 psi",
    "444 psi",
    "686 psi",
    "882 psi",
    "310 psi per decade",
    "1,003 psi",
    "1,322 psi",
];

/// The capsule script, relative to the checkout.
pub const SCRIPT: &str = "tools/recomp/qc_recomp.py";

/// The capsule and the source models it reproduces.
pub const SOURCES: [&str; 5] = [
    SCRIPT,
    "planning/brenner/deliverables/scripts/b6_acceptance_gate.py",
    "planning/brenner/deliverables/scripts/b3_gym_arith.py",
    ".mor/run-20261128T204029Z/repro/P03/t2_lag_vs_horizon.py",
    "planning/brenner/analyses/X7_cc1_on_B2.md",
];

/// Every item in the recompute scope, by the capsule's id: the gate fails if one is missing.
pub const ITEMS: [&str; 37] = [
    "margin-cost",
    "fcr-floors",
    "season-spend",
    "M*[C=1e+04,ICC=0.0]",
    "M*[C=1e+04,ICC=0.1]",
    "M*[C=1e+04,ICC=0.2]",
    "M*[C=1e+04,ICC=0.3]",
    "M*[C=1e+05,ICC=0.0]",
    "M*[C=1e+05,ICC=0.1]",
    "M*[C=1e+05,ICC=0.2]",
    "M*[C=1e+05,ICC=0.3]",
    "M*[C=1e+06,ICC=0.0]",
    "M*[C=1e+06,ICC=0.1]",
    "M*[C=1e+06,ICC=0.2]",
    "M*[C=1e+06,ICC=0.3]",
    "hypothesis-20.3",
    "psi-per-decade",
    "bias-one-for-one",
    "break-even",
    "rationalizing-C[b=0]",
    "rationalizing-C[b=250]",
    "rationalizing-C[b=500]",
    "S7-opt[s=700,C=20000]",
    "S7-opt[s=412,C=5000]",
    "S7-opt[s=512,C=5000]",
    "gate-min-margin[K=80]",
    "gate-min-margin[K=242]",
    "P4-toy-opt[C=2500]",
    "P4-toy-opt[C=10000]",
    "P4-toy-opt[C=40000]",
    "KILL-QUAL-1-flip",
    "EM-24-sigma-CI",
    "EM-24-s-sampling",
    "30-test-p-bias[f'c+1.34s]",
    "30-test-p-AR1[f'c+1.34s]",
    "30-test-p-bias[f'cr]",
    "30-test-p-AR1[f'cr]",
];

/// Runs the capsule under `python3 -I -S` from `root`: its exit code and stdout, whatever the exit.
///
/// # Errors
/// The script is missing or `python3` cannot start.
pub fn run_capsule(root: &Path) -> Result<(i32, String), String> {
    let path = root.join(SCRIPT);
    if !path.is_file() {
        return Err(format!("{SCRIPT} is missing"));
    }
    let out = std::process::Command::new("python3")
        .args(["-I", "-S"])
        .arg(&path)
        .current_dir(root)
        .output()
        .map_err(|e| format!("python3 could not start: {e}"))?;
    let code = out.status.code().unwrap_or(-1);
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    if code != 0
        && let Some(last) = String::from_utf8_lossy(&out.stderr).lines().last()
    {
        text.push_str(&format!("\nstderr: {last}\n"));
    }
    Ok((code, text))
}

/// One `ITEM` line: id, printed, superseded, reproduced, corrected, status.
struct Row<'a> {
    id: &'a str,
    printed: &'a str,
    superseded: &'a str,
    reproduced: &'a str,
    corrected: &'a str,
    status: &'a str,
}

fn rows(stdout: &str) -> Vec<Row<'_>> {
    stdout
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.strip_prefix("ITEM\t")?.split('\t').collect();
            (f.len() == 6).then(|| Row {
                id: f[0],
                printed: f[1],
                superseded: f[2],
                reproduced: f[3],
                corrected: f[4],
                status: f[5],
            })
        })
        .collect()
}

/// Kill rows (each [[kill]] table's text) that state a stylized number without citing GATE-QC-RECOMP-01.
fn uncited(kills: &str) -> (usize, usize, Vec<String>) {
    let (mut rows, mut cited, mut bad) = (0usize, 0usize, Vec::new());
    for row in kills.split("[[kill]]").skip(1) {
        rows += 1;
        let id = row.lines().find_map(|l| l.trim().strip_prefix("id = ")).unwrap_or("?").trim_matches('"');
        let found: Vec<&str> = STYLIZED.iter().copied().filter(|s| row.contains(s)).collect();
        if found.is_empty() {
            continue;
        }
        if row.contains("GATE-QC-RECOMP-01") {
            cited += 1;
        } else {
            bad.push(format!("{id}: states {found:?} without citing GATE-QC-RECOMP-01"));
        }
    }
    (rows, cited, bad)
}

/// Judges a capsule run and the kill registry. `python` names the interpreter for the record.
#[must_use]
pub fn check_qc_recomp(python: &str, outcome: &Result<(i32, String), String>, kills: &str) -> CheckRun {
    let mut run = CheckRun::default();
    run.steps.push(("capsule".to_owned(), format!("{SCRIPT} under {python} -I -S")));
    run.steps.push(("citations".to_owned(), format!("{KILLS}; promotion receipts and DecisionCards: none exist")));
    let (kill_rows, cited, uncited_rows) = uncited(kills);
    for detail in &uncited_rows {
        run.violations.push(violation(UNCITED, detail.clone()));
    }
    let (code, stdout) = match outcome {
        Ok((c, s)) => (*c, s.as_str()),
        Err(e) => {
            run.violations.push(violation(FAILED, e.clone()));
            return run;
        }
    };
    let found = rows(stdout);
    let mut problems = uncited_rows.len();
    for id in ITEMS {
        if !found.iter().any(|r| r.id == id) {
            run.violations.push(violation(MISSING, format!("{id}: no ITEM line")));
            problems += 1;
        }
    }
    let (mut reproduced, mut built) = (0usize, 0usize);
    let mut tally = std::collections::BTreeMap::<&str, usize>::new();
    let mut pending = Vec::new();
    for r in &found {
        let head = r.status.split_whitespace().next().unwrap_or("");
        *tally.entry(head).or_default() += 1;
        if head == "pending" {
            pending.push(format!("{} ({})", r.id, r.printed));
            continue;
        }
        built += 1;
        if r.reproduced == "yes" {
            reproduced += 1;
        } else {
            let detail = format!("{}: printed {}, superseded model gives {}", r.id, r.printed, r.superseded);
            run.violations.push(violation(NOT_REPRODUCED, detail));
            problems += 1;
        }
        if !matches!(head, "survived" | "changed" | "unsupported") || r.corrected.is_empty() {
            run.violations.push(violation(NO_STATUS, format!("{}: status {:?}", r.id, r.status)));
            problems += 1;
        }
    }
    let fixtures: Vec<&str> = stdout.lines().filter(|l| l.starts_with("  ok ") || l.starts_with("  FAIL")).collect();
    let failed: Vec<&str> = fixtures.iter().copied().filter(|l| l.starts_with("  FAIL")).collect();
    for f in &failed {
        run.violations.push(violation(FIXTURE, f.trim().to_owned()));
        problems += 1;
    }
    if fixtures.is_empty() {
        run.violations.push(violation(FIXTURE, "no fixture ran inside the recompute".to_owned()));
        problems += 1;
    }
    if code != 0 && problems == 0 {
        run.violations.push(violation(FAILED, format!("the capsule exited {code}")));
        problems += 1;
    }
    let statuses: Vec<String> = tally.iter().map(|(k, v)| format!("{k} {v}")).collect();
    run.arith.push((
        "reproduced".to_owned(),
        format!(
            "stylized numbers reproduced under superseded_chain: {reproduced}/{built} built ({} items in scope); \
             statuses: {}",
            ITEMS.len(),
            statuses.join(", ")
        ),
    ));
    let hypothesis = found.iter().find(|r| r.id == "hypothesis-20.3");
    if let Some(h) = hypothesis {
        run.arith.push(("hypothesis".to_owned(), format!("P3B §20.3 hypothesis: {}; {}", h.corrected, h.status)));
    }
    run.arith.push((
        "fixtures".to_owned(),
        format!("fixtures inside the recompute: {}/{} pass", fixtures.len() - failed.len(), fixtures.len()),
    ));
    run.arith.push((
        "pending".to_owned(),
        format!(
            "pending, not yet recomputed: {}",
            if pending.is_empty() { "none".to_owned() } else { pending.join("; ") }
        ),
    ));
    run.arith.push((
        "citations".to_owned(),
        format!(
            "{KILLS}: {kill_rows} kill rows, {cited} citing GATE-QC-RECOMP-01 beside a stylized number, {} uncited",
            uncited_rows.len()
        ),
    ));
    run.arith.push(("known".to_owned(), format!("mismatches {problems}; pass rule: 0")));
    run
}
