//! The two gates of plan §44.2 and §44.14 (BD-091).
//!
//! `check-head-green` (`GATE-HEAD-GREEN-01`) judges the `run.json` that `tools/head_green.py` writes: every required
//! step ran at the named commit and exited 0, and every package that has tests, and every Python test file, ran at
//! least one. (`tools/week1/test_ppi_edition.py` exited 0 for weeks without running any of its four.)
//!
//! `check-rec-keep` (`GATE-REC-KEEP-01`) reads `archive/gate-records/<commit>/`: every closed gate bead has a passing
//! record there, for each of its legs in force, that recomputes from its run log and names that commit.
//!
//! What a pass does not show: that `head_green.py` ran the commands it lists (its logs are kept beside `run.json` for
//! that), or that a record's input digests match the commit, which needs git history and is not checked here.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::gaterec::{GateRecord, GateVerdict, verify};

use super::{CheckRun, GateRow, violation};

/// Where kept records live, one folder per commit.
pub const KEPT: &str = "archive/gate-records";
/// The closed gate beads, one JSON object a line. `planning/tools/beads/counts.py` writes the file from the bead
/// tracker and `tools/head_green.py` refuses a commit where it is stale; build machines never get `.beads/` itself.
pub const CLOSED: &str = "planning/integrate/beads/closed_gates.jsonl";
/// The input every record made with `--commit` carries: the commit id's bytes.
pub const COMMIT_INPUT: &str = "commit";
/// Folders whose `test_*.py` files are steps of the run, at any depth. `workers/` has a job of its own.
pub const PYTHON: [&str; 3] = ["crates", "planning", "tools"];
/// Steps every run needs, besides one `test-<package>` per package and one `py-<path>` per Python test file.
pub const STEPS: [&str; 13] = [
    "build",
    "clippy",
    "check-all",
    "check-gym-loop",
    "check-day-rules",
    "check-twin-load",
    "check-day-ceiling",
    "check-ot-egress",
    "check-certificates",
    "check-robot-docs",
    "readme-examples",
    "generated-files",
    "forecast-lanes",
];

const UNREADABLE: (&str, &str, i32) = ("GATE-HEAD-GREEN-01", "RunUnreadable", 8);
const OTHER_COMMIT: (&str, &str, i32) = ("GATE-HEAD-GREEN-01", "WrongCommit", 8);
const MISSING: (&str, &str, i32) = ("GATE-HEAD-GREEN-01", "StepMissing", 8);
const NOT_RUN: (&str, &str, i32) = ("GATE-HEAD-GREEN-01", "StepNotRun", 8);
const FAILED: (&str, &str, i32) = ("GATE-HEAD-GREEN-01", "StepFailed", 8);
const UNTESTED: (&str, &str, i32) = ("GATE-HEAD-GREEN-01", "NoTestRan", 8);

const NO_RECORD: (&str, &str, i32) = ("GATE-REC-KEEP-01", "ClosedGateWithoutRecord", 8);
const BROKEN: (&str, &str, i32) = ("GATE-REC-KEEP-01", "RecordDoesNotRecompute", 8);
const MISFILED: (&str, &str, i32) = ("GATE-REC-KEEP-01", "RecordOfAnotherCommit", 8);
const TRACKER: (&str, &str, i32) = ("GATE-REC-KEEP-01", "TrackerUnreadable", 8);

/// Whether `s` is a full git commit id.
#[must_use]
pub fn is_commit(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn text<'a>(row: &'a Json, key: &str) -> &'a str {
    match row.get(key) {
        Some(Json::Str(s)) => s,
        _ => "",
    }
}

/// The step that runs a Python test file, given its path from the root: `py-tools.week1.test_capture`.
#[must_use]
pub fn python_step(path: &str) -> Option<String> {
    let stem = path.strip_suffix(".py")?;
    let name = stem.rsplit('/').next()?;
    name.starts_with("test_").then(|| format!("py-{}", stem.replace('/', ".")))
}

/// The steps of all Python test files under `root`, by [`python_step`], in the order of their paths.
#[must_use]
pub fn python_steps(root: &Path) -> Vec<String> {
    let mut steps = Vec::new();
    let mut folders: Vec<PathBuf> = PYTHON.iter().map(|top| root.join(top)).collect();
    while let Some(folder) = folders.pop() {
        for path in std::fs::read_dir(&folder).into_iter().flatten().flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                folders.push(path);
            } else if let Ok(path) = path.strip_prefix(root) {
                steps.extend(python_step(&path.display().to_string()));
            }
        }
    }
    steps.sort();
    steps
}

/// `GATE-HEAD-GREEN-01` over the text of a `run.json`. `packages` lists every workspace package and whether its
/// sources hold a `#[test]`; `python` lists the steps of the Python test files, by [`python_step`].
#[must_use]
pub fn check_head_green(run_json: &str, commit: &str, packages: &[(String, bool)], python: &[String]) -> CheckRun {
    let mut run = CheckRun::default();
    let doc = match Json::parse(run_json) {
        Ok(doc) => doc,
        Err(e) => {
            run.violations.push(violation(UNREADABLE, format!("run.json: {e}")));
            return run;
        }
    };
    let Some(Json::Arr(rows)) = doc.get("steps") else {
        run.violations.push(violation(UNREADABLE, "run.json has no `steps` array".to_owned()));
        return run;
    };
    let ran_at = text(&doc, "commit");
    if !is_commit(commit) || ran_at != commit {
        run.violations.push(violation(OTHER_COMMIT, format!("the run names commit `{ran_at}`, not `{commit}`")));
    }
    let tested: BTreeMap<&str, bool> = packages.iter().map(|(p, has)| (p.as_str(), *has)).collect();
    let required: BTreeSet<String> = STEPS
        .iter()
        .map(|s| (*s).to_owned())
        .chain(packages.iter().map(|(p, _)| format!("test-{p}")))
        .chain(python.iter().cloned())
        .collect();
    for name in &required {
        let n = rows.iter().filter(|r| text(r, "name") == name).count();
        if n != 1 {
            run.violations.push(violation(MISSING, format!("step {name} is listed {n} times, not once")));
        }
    }
    let (mut green, mut total) = (0, 0u64);
    for row in rows {
        let (name, outcome, exit) = (text(row, "name"), text(row, "outcome"), text(row, "exit"));
        run.step(name, format!("{outcome} exit {exit} log {}", text(row, "log_sha256")));
        if outcome != "Ran" {
            run.violations.push(violation(NOT_RUN, format!("{name}: {outcome}: {}", text(row, "reason"))));
            continue;
        }
        let count = |key: &str| text(row, key).parse::<u64>().ok();
        let (passed, failed) = (count("passed"), count("failed"));
        if exit != "0" || failed != Some(0) {
            run.violations.push(violation(
                FAILED,
                format!("{name}: exit {exit}, {} passed, {} failed", text(row, "passed"), text(row, "failed")),
            ));
            continue;
        }
        let package = name.strip_prefix("test-").and_then(|p| tested.get(p));
        let has_tests = package == Some(&true) || python.iter().any(|step| step == name);
        if has_tests && passed.unwrap_or(0) == 0 {
            let detail = format!("{name}: exit 0, but none of its tests ran");
            run.violations.push(violation(UNTESTED, detail));
            continue;
        }
        green += 1;
        total += passed.unwrap_or(0);
    }
    run.arith.push((
        "steps".to_owned(),
        format!("{green} of {} steps green at {commit}; {} required; pass rule: all", rows.len(), required.len()),
    ));
    run.arith.push((
        "tests".to_owned(),
        format!(
            "{total} tests passed; {} of {} packages and {} Python files have tests; pass rule: each runs at least 1",
            packages.iter().filter(|(_, has)| *has).count(),
            packages.len(),
            python.len()
        ),
    ));
    run
}

/// The gate ids of the closed gate beads among the lines of `issues`, without the bead ids in `retired`.
///
/// # Errors
/// A line that is not a JSON object with `id`, `title` and `status`.
pub fn closed_gates(issues: &str, retired: &[String]) -> Result<BTreeSet<String>, String> {
    let mut out = BTreeSet::new();
    for (n, line) in issues.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let bead = Json::parse(line).map_err(|e| format!("line {}: {e}", n + 1))?;
        let (id, title, status) = (text(&bead, "id"), text(&bead, "title"), text(&bead, "status"));
        if id.is_empty() || title.is_empty() || status.is_empty() {
            return Err(format!("line {}: no id, title or status", n + 1));
        }
        if status == "closed" && title.starts_with("GATE-") && !retired.iter().any(|r| r == id) {
            let end = title.find([' ', ':']).unwrap_or(title.len());
            out.insert(title[..end].to_owned());
        }
    }
    Ok(out)
}

/// `GATE-REC-KEEP-01`. `files` holds every file under [`KEPT`] as `(path below it, bytes)`; `m` is the current
/// milestone. A gate that was closed by a fired kill has no passing record and would fail here; none exists yet.
#[must_use]
pub fn check_rec_keep(
    issues: &str,
    retired: &[String],
    gates: &[GateRow],
    m: u8,
    files: &BTreeMap<String, Vec<u8>>,
) -> CheckRun {
    const RECORD: &str = ".gaterec.json";
    const LOG: &str = ".runlog.jsonl";
    let mut run = CheckRun::default();
    let closed = match closed_gates(issues, retired) {
        Ok(closed) => closed,
        Err(e) => {
            run.violations.push(violation(TRACKER, format!("{CLOSED}: {e}")));
            return run;
        }
    };
    let mut good: Vec<(GateRecord, &str)> = Vec::new();
    let mut records = 0;
    for (path, bytes) in files {
        let commit = path.split('/').next().unwrap_or("");
        let Some(stem) = path.strip_suffix(RECORD) else {
            let orphan = path.strip_suffix(LOG).is_none_or(|s| !files.contains_key(&format!("{s}{RECORD}")));
            if orphan {
                run.violations.push(violation(BROKEN, format!("{path}: no record beside it")));
            }
            continue;
        };
        records += 1;
        let Some(log) = files.get(&format!("{stem}{LOG}")) else {
            run.violations.push(violation(BROKEN, format!("{path}: its run log is missing")));
            continue;
        };
        match verify(bytes, log) {
            Err(e) => run.violations.push(violation(BROKEN, format!("{path}: {e}"))),
            Ok(record) => {
                let named = record.inputs.iter().find(|i| i.name == COMMIT_INPUT).map(|i| i.blake3);
                if is_commit(commit) && named == Some(hash_bytes(commit.as_bytes())) {
                    good.push((record, commit));
                } else {
                    run.violations.push(violation(MISFILED, format!("{path}: the record does not name this commit")));
                }
            }
        }
    }
    let mut covered = 0;
    for gate in &closed {
        let legs: Vec<&GateRow> = gates.iter().filter(|r| r.id == *gate && r.in_force(m)).collect();
        let unkept: Vec<&str> = legs
            .iter()
            .filter(|row| {
                !good.iter().any(|(r, _)| r.gate == row.id && r.leg == row.leg && r.verdict == GateVerdict::Pass)
            })
            .map(|row| row.leg.as_str())
            .collect();
        if legs.is_empty() {
            run.violations.push(violation(NO_RECORD, format!("{gate}: no leg in force in registries/gates.toml")));
        } else if !unkept.is_empty() {
            let legs = unkept.join(", ");
            run.violations.push(violation(NO_RECORD, format!("{gate}: no kept passing record for leg {legs}")));
        } else {
            covered += 1;
        }
    }
    let commits: BTreeSet<&str> = good.iter().map(|(_, c)| *c).collect();
    run.step("kept", format!("{records} records at {} commits", commits.len()));
    run.arith.push((
        "closed".to_owned(),
        format!("{covered} of {} closed gate beads have a kept passing record; pass rule: all", closed.len()),
    ));
    run.arith.push((
        "recompute".to_owned(),
        format!("{} of {records} kept records recompute and name their commit; pass rule: all", good.len()),
    ));
    run
}
