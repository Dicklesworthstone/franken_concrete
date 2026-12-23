//! GATE-HEAD-GREEN-01 and GATE-REC-KEEP-01 (plan §44.14): one clean case each, then one planted break at a time.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::harness::GateSpec;
use fconc_core::gaterec::json::Json;
use xtask::head_gate::{
    COMMIT_INPUT, STEPS, check_head_green, check_rec_keep, closed_gates, python_step, python_steps,
};
use xtask::{CheckRun, GateRow, Violation, load_members, write_record};

const COMMIT: &str = "aaaaaaaaaabbbbbbbbbbccccccccccdddddddddd";
const OTHER: &str = "1111111111222222222233333333334444444444";

fn names(run: &CheckRun) -> Vec<&'static str> {
    run.violations.iter().map(|v| v.name).collect()
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn row(name: &str, exit: &str, passed: &str, failed: &str) -> Json {
    Json::obj(vec![
        ("name", Json::str(name)),
        ("outcome", Json::str("Ran")),
        ("exit", Json::str(exit)),
        ("passed", Json::str(passed)),
        ("failed", Json::str(failed)),
        ("log_sha256", Json::str("00")),
    ])
}

fn not_run(name: &str) -> Json {
    let reason = Json::str("rch: refused, all workers at capacity");
    Json::obj(vec![("name", Json::str(name)), ("outcome", Json::str("NotRun")), ("reason", reason)])
}

/// The row of a real run in which the sealer did not compile.
fn sealer_row() -> Json {
    let text = include_str!("../../fixtures/head_green/sealer_does_not_compile.json");
    Json::parse(text.trim()).unwrap().get("row").expect("a row").clone()
}

/// A run in which every step is green, with `put` rows replacing those of the same name.
fn run_json(commit: &str, packages: &[(String, bool)], python: &[String], put: &[Json]) -> String {
    let mut rows: Vec<Json> = STEPS.iter().map(|s| row(s, "0", "0", "0")).collect();
    rows.extend(packages.iter().map(|(p, has)| row(&format!("test-{p}"), "0", if *has { "7" } else { "0" }, "0")));
    rows.extend(python.iter().map(|step| row(step, "0", "3", "0")));
    for new in put {
        let old = rows.iter_mut().find(|r| r.get("name") == new.get("name")).expect("a known step");
        *old = new.clone();
    }
    Json::obj(vec![("commit", Json::str(commit)), ("steps", Json::Arr(rows))]).encode()
}

fn packages() -> Vec<(String, bool)> {
    [("fconc-core", true), ("fconc-sealer", true), ("fconc-empty", false)].map(|(p, t)| (p.to_owned(), t)).to_vec()
}

fn python() -> Vec<String> {
    vec![python_step("tools/week1/test_capture.py").expect("a test file")]
}

fn judge(put: &[Json]) -> CheckRun {
    check_head_green(&run_json(COMMIT, &packages(), &python(), put), COMMIT, &packages(), &python())
}

#[test]
fn a_run_with_every_step_green_passes() {
    let run = judge(&[]);
    assert_eq!(run.violations, []);
    let text: Vec<&str> = run.arith.iter().map(|(_, t)| t.as_str()).collect();
    let all = STEPS.len() + packages().len() + python().len();
    assert_eq!(text[0], format!("{all} of {all} steps green at {COMMIT}; {all} required; pass rule: all"));
    assert_eq!(
        text[1],
        "17 tests passed; 2 of 3 packages and 1 Python files have tests; pass rule: each runs at least 1"
    );
}

#[test]
fn only_test_files_are_steps() {
    assert_eq!(
        python_step("crates/fconc-world/reference/test_load.py").as_deref(),
        Some("py-crates.fconc-world.reference.test_load")
    );
    for other in ["tools/week1/capture.py", "tools/test_notes.md", "tools/week1/latest.py", "test_x/run.py"] {
        assert_eq!(python_step(other), None, "{other}");
    }
}

#[test]
fn each_planted_break_is_named_once() {
    // FX-HEAD-GREEN-01: the sealer as merge 276b06a left it does not compile, so cargo exits 101 and no test runs.
    let refused = "NotRun: rch: refused, all workers at capacity";
    let cases = [
        (sealer_row(), "StepFailed", "exit 101, 0 passed, 0 failed"),
        (row("test-fconc-core", "101", "647", "1"), "StepFailed", "exit 101, 647 passed, 1 failed"),
        (row("test-fconc-core", "0", "647", "1"), "StepFailed", "exit 0, 647 passed, 1 failed"),
        (row("clippy", "", "0", "0"), "StepFailed", "exit , 0 passed, 0 failed"),
        (row("check-all", "8", "0", "0"), "StepFailed", "exit 8, 0 passed, 0 failed"),
        (row("test-fconc-core", "0", "0", "0"), "NoTestRan", "exit 0, but none of its tests ran"),
        (row("py-tools.week1.test_capture", "0", "0", "0"), "NoTestRan", "exit 0, but none of its tests ran"),
        (not_run("check-all"), "StepNotRun", refused),
        (not_run("test-fconc-sealer"), "StepNotRun", refused),
    ];
    for (planted, name, detail) in cases {
        let Some(Json::Str(step)) = planted.get("name").cloned() else { panic!() };
        let run = judge(&[planted]);
        let found: Vec<(&str, &str)> = run.violations.iter().map(|v| (v.name, v.detail.as_str())).collect();
        assert_eq!(found, [(name, format!("{step}: {detail}").as_str())]);
        assert_eq!(run.exit(), 8);
    }
}

#[test]
fn a_missing_or_repeated_step_fails() {
    // A step that the tool stopped listing, and one listed twice so that a green copy could hide a red one.
    for step in ["build", "test-fconc-sealer", "py-tools.week1.test_capture"] {
        for copies in [0, 2] {
            let text = run_json(COMMIT, &packages(), &python(), &[]);
            let Some(Json::Arr(mut rows)) = Json::parse(&text).unwrap().get("steps").cloned() else { panic!() };
            let own = rows.iter().find(|r| r.get("name") == Some(&Json::str(step))).unwrap().clone();
            rows.retain(|r| *r != own);
            rows.extend(vec![own; copies]);
            let doc = Json::obj(vec![("commit", Json::str(COMMIT)), ("steps", Json::Arr(rows))]);
            let run = check_head_green(&doc.encode(), COMMIT, &packages(), &python());
            assert_eq!(names(&run), ["StepMissing"]);
            assert_eq!(run.violations[0].detail, format!("step {step} is listed {copies} times, not once"));
        }
    }
}

#[test]
fn a_run_of_another_commit_or_an_unreadable_run_fails() {
    let green = |commit: &str| run_json(commit, &packages(), &python(), &[]);
    let at = |text: &str, commit: &str| names(&check_head_green(text, commit, &packages(), &python()));
    assert_eq!(at(&green(OTHER), COMMIT), ["WrongCommit"]);
    assert_eq!(at(&green("aaaaaaa"), "aaaaaaa"), ["WrongCommit"], "a short id names no single commit");
    assert_eq!(at("{\"commit\":", COMMIT), ["RunUnreadable"]);
    assert_eq!(at("{}", COMMIT), ["RunUnreadable"]);
}

fn gate(id: &str, leg: &str, from: u8) -> GateRow {
    let commands = vec!["check-x".to_owned()];
    GateRow { id: id.to_owned(), leg: leg.to_owned(), from, until: None, commands, ie_allowed: false }
}

fn bead(id: &str, title: &str, status: &str) -> String {
    Json::obj(vec![("id", Json::str(id)), ("status", Json::str(status)), ("title", Json::str(title))]).encode()
}

/// The two files `write_record` makes for leg M0 of GATE-A-01, keyed as `check-rec-keep` reads them.
fn kept(test: &str, folder: &str, commit: Option<&str>, fails: bool) -> BTreeMap<String, Vec<u8>> {
    let dir = scratch(&format!("rec-keep-{test}"));
    let spec = GateSpec {
        gate: "GATE-A-01".to_owned(),
        leg: "M0".to_owned(),
        command: vec!["check-x".to_owned()],
        toolchain: ToolchainPin::current(),
    };
    let mut run = CheckRun::default();
    if fails {
        run.violations.push(Violation { code: "GATE-A-01", name: "Planted", exit: 8, detail: "a break".to_owned() });
    }
    let inputs: Vec<(String, Vec<u8>)> =
        commit.iter().map(|c| (COMMIT_INPUT.to_owned(), c.as_bytes().to_vec())).collect();
    let out = write_record(&dir, &spec, "check-x", &inputs, &run).unwrap();
    [out.record_path, out.log_path]
        .map(|p| (format!("{folder}/{}", p.file_name().unwrap().to_str().unwrap()), std::fs::read(&p).unwrap()))
        .into()
}

#[test]
fn closed_gate_beads_are_read_from_the_tracker() {
    let issues = [
        bead("b.1", "GATE-A-01: M0: a rule", "closed"),
        bead("b.2", "GATE-B-01 (toy): M0: a rule", "closed"),
        bead("b.3", "GATE-C-01: still open", "in_progress"),
        bead("b.4", "KILL-A-01: not a gate", "closed"),
        bead("b.5", "GATE-D-01: retired", "closed"),
    ]
    .join("\n");
    let gates = closed_gates(&issues, &["b.5".to_owned()]).unwrap();
    assert_eq!(gates.into_iter().collect::<Vec<_>>(), ["GATE-A-01", "GATE-B-01"]);
    assert_eq!(closed_gates("{\"id\":\"b.1\"}", &[]).unwrap_err(), "line 1: no id, title or status");
}

#[test]
fn every_closed_gate_needs_a_kept_passing_record() {
    let issues = bead("b.1", "GATE-A-01: a rule", "closed");
    let gates = [gate("GATE-A-01", "M0", 0), gate("GATE-A-01", "later", 1), gate("GATE-B-01", "M0", 0)];
    let check = |issues: &str, m: u8, files: &BTreeMap<String, Vec<u8>>| check_rec_keep(issues, &[], &gates, m, files);
    let good = kept("closed", COMMIT, Some(COMMIT), false);

    let run = check(&issues, 0, &good);
    assert_eq!(run.violations, []);
    assert_eq!(run.arith[0].1, "1 of 1 closed gate beads have a kept passing record; pass rule: all");

    let none = ["ClosedGateWithoutRecord"];
    assert_eq!(names(&check(&issues, 0, &BTreeMap::new())), none);
    assert_eq!(names(&check(&issues, 1, &good)), none, "the leg that began at M1 has none");
    let unregistered = bead("b.9", "GATE-Z-01: no row", "closed");
    assert_eq!(names(&check(&unregistered, 0, &good)), none);
    let red = kept("closed-red", COMMIT, Some(COMMIT), true);
    assert_eq!(names(&check(&issues, 0, &red)), none, "a failing record closes nothing");
    assert_eq!(names(&check("not json", 0, &good)), ["TrackerUnreadable"]);
}

/// FX-REC-KEEP-01: a deleted, edited or wrong-commit record fails, and so does its run log.
#[test]
fn a_deleted_edited_or_misfiled_record_fails() {
    let issues = bead("b.1", "GATE-A-01: a rule", "closed");
    let gates = [gate("GATE-A-01", "M0", 0)];
    let check = |files: &BTreeMap<String, Vec<u8>>| names(&check_rec_keep(&issues, &[], &gates, 0, files));
    let good = kept("fixture", COMMIT, Some(COMMIT), false);
    let path = |end: &str| good.keys().find(|k| k.ends_with(end)).unwrap().clone();
    let (record, log) = (path(".gaterec.json"), path(".runlog.jsonl"));
    let broken = ["RecordDoesNotRecompute", "ClosedGateWithoutRecord"];

    for gone in [&record, &log] {
        let mut files = good.clone();
        files.remove(gone);
        assert_eq!(check(&files), broken, "without {gone}");
    }
    for changed in [&record, &log] {
        for at in [good[changed].len() / 3, good[changed].len() - 3] {
            let mut files = good.clone();
            files.get_mut(changed).unwrap()[at] ^= 1;
            assert_eq!(check(&files), broken, "{changed} byte {at}");
        }
    }
    let misfiled = ["RecordOfAnotherCommit", "ClosedGateWithoutRecord"];
    assert_eq!(check(&kept("moved", OTHER, Some(COMMIT), false)), misfiled);
    assert_eq!(check(&kept("unnamed", COMMIT, None, false)), misfiled, "a record that names no commit");
    // A failing record relabelled as a pass does not recompute.
    let mut forged = kept("forged", COMMIT, Some(COMMIT), true);
    let text = String::from_utf8(forged[&record].clone()).unwrap();
    assert!(text.contains("Fail"), "{text}");
    forged.insert(record.clone(), text.replace("Fail", "Pass").into_bytes());
    assert_eq!(check(&forged), broken);
}

/// The registered command on this workspace's real packages: a green run passes, and the planted sealer fails.
#[test]
fn e2e_check_head_green_binary() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let packages: Vec<(String, bool)> = load_members(root).unwrap().into_iter().map(|m| (m.name, true)).collect();
    let python = python_steps(root);
    for step in ["crates.fconc-world.reference.test_load", "tools.test_quick_types", "tools.week1.test_capture"] {
        assert!(python.contains(&format!("py-{step}")), "{step}: {python:?}");
    }
    let xtask = |name: &str, put: &[Json], more: &[&str]| {
        let dir = scratch(name);
        std::fs::write(dir.join("run.json"), run_json(COMMIT, &packages, &python, put)).unwrap();
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["check-head-green", "--run", dir.join("run.json").to_str().unwrap()])
            .args(["--records", dir.to_str().unwrap()])
            .args(more)
            .output()
            .unwrap();
        (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned(), dir)
    };
    let (code, stderr, dir) = xtask("head-green-ok", &[], &["--commit", COMMIT]);
    assert_eq!((code, stderr.as_str()), (Some(0), ""));
    let read = |end: &str| std::fs::read(dir.join(format!("GATE-HEAD-GREEN-01__M0__check-head-green.{end}"))).unwrap();
    let record = fconc_core::gaterec::verify(&read("gaterec.json"), &read("runlog.jsonl")).unwrap();
    assert!(record.inputs.iter().any(|i| i.name == COMMIT_INPUT));

    let (code, stderr, _) = xtask("head-green-sealer", &[sealer_row()], &["--commit", COMMIT]);
    assert_eq!(code, Some(8));
    let line = "GATE-HEAD-GREEN-01 StepFailed (exit 8): test-fconc-sealer: exit 101, 0 passed, 0 failed\n";
    assert_eq!(stderr, line);
    // Without a full commit id nothing is judged.
    for more in [&[][..], &["--commit"], &["--commit", "aaaaaaa"]] {
        assert_eq!(xtask("head-green-no-commit", &[], more).0, Some(5));
    }
}
