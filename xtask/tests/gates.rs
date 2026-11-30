//! Tests for check-scope (GATE-SCOPE-01), check-contracts and check-layers (GATE-CONTRACT-01).
//!
//! Pure-function tests use synthetic workspaces. The e2e tests run each gate's positive case on this repository
//! and its negative case on the same workspace with one planted defect, through `run_pair` (BD-090), and then run
//! the real `xtask check-all` binary. Records are written under Cargo's per-test temp dir.

use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::harness::{GateSpec, run_pair};
use fconc_core::gaterec::{GateRun, GateVerdict, verify};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use xtask::*;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn atlas() -> Atlas {
    Atlas::parse(&std::fs::read_to_string(root().join("registries/atlas.toml")).unwrap()).unwrap()
}

fn member(name: &str, deps: &[(&str, DepKind, bool)]) -> Member {
    Member {
        name: name.to_owned(),
        dir: PathBuf::from(format!("/ws/{name}")),
        deps: deps.iter().map(|(n, k, p)| Dep { name: (*n).to_owned(), kind: *k, path: *p }).collect(),
    }
}

fn codes(run: &CheckRun) -> Vec<&'static str> {
    run.violations.iter().map(|v| v.code).collect()
}

#[test]
fn the_atlas_holds_the_plans_crates() {
    let a = atlas();
    assert_eq!(a.current, 0);
    let count = |l: Layer| a.crates.iter().filter(|r| r.layer == l).count();
    assert_eq!((count(Layer::Core), count(Layer::Shell), count(Layer::Ingest), count(Layer::Dev)), (9, 3, 2, 2));
    assert!(a.row("fconc-core").unwrap().deps.is_empty(), "fconc-core depends on std only");
    assert!(a.row("fconc-sealer").unwrap().deps.contains(&(1, "fconc-world".to_owned())));
    assert!(a.crates.iter().all(|r| r.deps.iter().all(|(_, d)| d != "xtask" && d != "fconc-labtests")));
    assert!(a.crates.iter().all(|r| r.deps.iter().all(|(_, d)| d != "fconc-sealer")), "nothing reaches the sealer");
    let split: Vec<(&str, &str)> = a.modules.iter().map(|m| (m.module.as_str(), m.future.as_str())).collect();
    assert_eq!(split.len(), 7);
    assert!(split.contains(&("claim", "fconc-claim")) && split.contains(&("company", "fconc-company")));
}

#[test]
fn the_gate_registry_picks_the_leg_in_force() {
    let g = parse_gates(&std::fs::read_to_string(root().join("registries/gates.toml")).unwrap()).unwrap();
    assert_eq!(leg_in_force(&g, "GATE-SCOPE-01", "check-scope", 0).unwrap().leg, "M0-M1");
    assert_eq!(leg_in_force(&g, "GATE-SCOPE-01", "check-scope", 1).unwrap().leg, "M0-M1");
    assert_eq!(leg_in_force(&g, "GATE-SCOPE-01", "check-scope", 2).unwrap().leg, "after-M1");
    for c in ["check-contracts", "check-layers", "check-modules"] {
        assert_eq!(leg_in_force(&g, "GATE-CONTRACT-01", c, 4).unwrap().leg, "M0");
    }
    assert!(g.iter().all(|r| !r.ie_allowed), "neither gate allows InsufficientEvidence (App. H)");
    let e = leg_in_force(&g, "GATE-SCOPE-01", "check-layers", 0).unwrap_err();
    assert!(e.contains("no leg of GATE-SCOPE-01 produced by check-layers"), "{e}");
    let one = "[[gate]]\nid = \"G-X\"\nleg = \"a\"\nfrom = \"M0\"\nsection = \"s\"\ncommands = [\"c\"]\n\
               pass_rule = \"p\"\ndata_clock = \"d\"\nie_allowed = false\nkill = \"k\"\nfallback = \"f\"\n";
    let two = parse_gates(&format!("{one}{}", one.replace("leg = \"a\"", "leg = \"b\""))).unwrap();
    assert!(leg_in_force(&two, "G-X", "c", 0).unwrap_err().contains("2 legs"));
    assert!(parse_gates(&format!("{one}{one}")).unwrap_err().contains("listed twice"));
    assert!(parse_gates(&one.replace("ie_allowed = false\n", "")).unwrap_err().contains("ie_allowed"));
}

/// Writes `files` under a fresh crate directory and returns it as a member.
fn crate_on_disk(tag: &str, name: &str, files: &[(&str, &str)]) -> Member {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{tag}-{}", std::process::id())).join(name);
    for (p, t) in files {
        let f = dir.join(p);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, t).unwrap();
    }
    Member { name: name.to_owned(), dir, deps: vec![] }
}

#[test]
fn modules_that_leave_are_not_used_from_code_that_stays() {
    let a = atlas();
    let read = |p: &Path| std::fs::read_to_string(p).ok();
    let clean = crate_on_disk(
        "modules-clean",
        "fconc-core",
        &[
            (
                "src/lib.rs",
                "//! → a multibyte arrow before a path: crate::det\npub mod claim;\npub mod det;\npub mod gaterec;\n",
            ),
            ("src/claim.rs", "use crate::det::ToolchainPin;\nuse super::gaterec;\n"),
            ("src/claim/inner.rs", "use crate::claim::Thing;\n"),
            (
                "src/gaterec.rs",
                "use fconc_claim::x;\nuse other::claim::y;\nfn claimed() {}\nmod sub { use super::claim_like; }\n",
            ),
            ("src/gaterec/harness.rs", "use super::claim::z; // gaterec::claim, not the top-level module\n"),
        ],
    );
    let run = check_modules(&a, &[clean], &read);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert!(
        run.arith[0].1.starts_with("7 modules leave a crate; 8 (module, file) pairs scanned; 0 uses"),
        "{:?}",
        run.arith
    );

    let dirty = crate_on_disk(
        "modules-dirty",
        "fconc-core",
        &[
            ("src/lib.rs", "pub mod claim;\npub mod det;\npub use claim::Thing;\n"),
            ("src/claim.rs", ""),
            ("src/det.rs", "use crate::{gaterec::{GateRun, json}, claim::{A, B}};\n"),
            ("src/gaterec.rs", "use super::claim;\n"),
            ("src/gaterec/harness.rs", "fn f() { crate::claim::go() }\n"),
        ],
    );
    let run = check_modules(&a, &[dirty], &read);
    let d: Vec<String> = run.violations.iter().map(|v| v.detail.clone()).collect();
    let tail = "uses module claim, which leaves for fconc-claim at M2; move the code into it or keep it out";
    let want: Vec<String> = ["src/det.rs", "src/gaterec/harness.rs", "src/gaterec.rs", "src/lib.rs"]
        .iter()
        .map(|f| format!("fconc-core: {f} {tail}"))
        .collect();
    assert_eq!(d, want);
    assert!(run.violations.iter().all(|v| v.code == "FCONC-REF-532" && v.exit == 8));
}

#[test]
fn wip_alarm_counts_main_crates_in_the_window_and_only_warns() {
    let a = atlas();
    let dirs: Vec<(String, String)> = a.crates.iter().map(|r| (r.name.clone(), format!("crates/{}", r.name))).collect();
    let head = 1_800_000_000;
    let mains: Vec<&str> =
        a.crates.iter().filter(|r| matches!(r.layer, Layer::Core | Layer::Shell)).map(|r| r.name.as_str()).collect();
    let commit = |age_days: i64, crates: &[&str]| Commit {
        unix: head - age_days * 86_400,
        paths: crates.iter().map(|c| format!("crates/{c}/src/lib.rs")).collect(),
    };
    let calm = [
        commit(1, &mains[..4]),
        commit(13, &mains[4..8]),
        commit(20, &mains[8..]),
        commit(0, &["fconc-mirror", "xtask"]),
    ];
    let run = check_wip(&a, &dirs, &calm, head);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert!(run.arith.iter().any(|(_, t)| t == "8 main crates changed; cap 8; within"), "{:?}", run.arith);

    let busy = [commit(1, &mains[..4]), commit(13, &mains[4..9])];
    let run = check_wip(&a, &dirs, &busy, head);
    assert_eq!(run.violations.len(), 1);
    assert_eq!((run.violations[0].code, run.violations[0].exit), ("FCONC-REF-533", 4));
    assert_eq!(run.exit(), 4);
    assert_eq!(run.verdict(), GateVerdict::Pass, "a WIP alarm warns and never fails");
    let edge = [commit(14, &mains)];
    assert!(check_wip(&a, &dirs, &edge, head).violations.is_empty(), "the window is (head - 14 days, head]");
}

/// `load_commits` on a real repository built here with fixed commit times.
#[test]
fn wip_reads_git_history_up_to_head() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("wip-git-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str], when: i64| {
        let st = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false"])
            .args(args)
            .env("GIT_AUTHOR_DATE", format!("@{when} +0000"))
            .env("GIT_COMMITTER_DATE", format!("@{when} +0000"))
            .output()
            .unwrap();
        assert!(st.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&st.stderr));
    };
    git(&["init", "-q"], 0);
    let t0 = 1_700_000_000;
    let history = [
        (t0, "crates/fconc-core/a.rs"),
        (t0 + 20 * 86_400, "crates/fconc-wire/b.rs"),
        (t0 + 21 * 86_400, "crates/fconc-ledger/c.rs"),
    ];
    for (i, (when, path)) in history.iter().enumerate() {
        let f = dir.join(path);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, format!("{i}")).unwrap();
        git(&["add", "-A"], *when);
        git(&["commit", "-q", "-m", &format!("c{i}")], *when);
    }
    let (commits, head) = load_commits(&dir).unwrap();
    assert_eq!(head, t0 + 21 * 86_400);
    assert_eq!(commits.len(), 2, "{commits:?}");
    assert_eq!(commits[0].paths, ["crates/fconc-ledger/c.rs"]);
    let dirs: Vec<(String, String)> =
        ["fconc-core", "fconc-wire", "fconc-ledger"].map(|c| (c.to_owned(), format!("crates/{c}"))).to_vec();
    let run = check_wip(&atlas(), &dirs, &commits, head);
    assert!(run.arith.iter().any(|(_, t)| t == "2 main crates changed; cap 8; within"), "{:?}", run.arith);
}

#[test]
fn scope_counts_layers_and_refuses_breaches() {
    let a = atlas();
    let all: Vec<Member> = a.crates.iter().map(|r| member(&r.name, &[])).collect();
    let run = check_scope(&a, &all);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert!(run.arith.iter().any(|(_, t)| t.starts_with("main = core 9 + shell 3 = 12; cap 12")));

    let mut extra = all.clone();
    extra.push(member("fconc-extra", &[]));
    let run = check_scope(&a, &extra);
    assert_eq!(codes(&run), vec!["FCONC-REF-530"]);
    assert_eq!(run.exit(), 8);

    let wider = format!(
        "{}\n[[crate]]\nname = \"fconc-extra\"\nlayer = \"core\"\nmilestone = \"M1\"\ndeps = []\nexternal = []\n\
         [[crate]]\nname = \"fconc-third-ingest\"\nlayer = \"ingest\"\nmilestone = \"M0\"\ndeps = []\nexternal = []\n\
         [[crate]]\nname = \"fconc-claim\"\nlayer = \"core\"\nmilestone = \"M2\"\ndeps = []\nexternal = []\n",
        std::fs::read_to_string(root().join("registries/atlas.toml")).unwrap()
    );
    let w = Atlas::parse(&wider).unwrap();
    let mut over = all.clone();
    over.push(member("fconc-extra", &[]));
    over.push(member("fconc-third-ingest", &[]));
    let run = check_scope(&w, &over);
    let d: Vec<&str> = run.violations.iter().map(|v| v.detail.as_str()).collect();
    assert_eq!(d, vec!["13 main crates; the cap through M1 is 12", "3 ingest crates; the cap is 2"]);
    let run = check_scope(&w, &[member("fconc-claim", &[])]);
    assert_eq!(run.violations[0].detail, "fconc-claim is an M2 crate; through M1 only M0 and M1 crates may exist");
}

#[test]
fn layers_follow_the_dependency_law() {
    let a = atlas();
    let ok = [
        member("fconc-core", &[("fconc-labtests", DepKind::Dev, true)]),
        member("fconc-ledger", &[("fconc-core", DepKind::Normal, true), ("fconc-wire", DepKind::Build, true)]),
        member("xtask", &[("fconc-core", DepKind::Normal, true)]),
    ];
    assert!(check_layers(&a, &ok).violations.is_empty());
    let bad = [
        member("fconc-core", &[("fconc-cli", DepKind::Normal, true)]),
        member("fconc-sealer", &[("fconc-world", DepKind::Normal, true)]),
        member("fconc-wire", &[("serde", DepKind::Normal, false)]),
        member("fconc-unknown", &[("fconc-core", DepKind::Normal, true)]),
    ];
    let run = check_layers(&a, &bad);
    assert_eq!(codes(&run), vec!["FCONC-REF-532"; 4]);
    assert_eq!(
        run.violations[1].detail,
        "fconc-sealer -> fconc-world (workspace) is not allowed by registries/atlas.toml at M0"
    );
    let mut m1 = a.clone();
    m1.current = 1;
    assert!(check_layers(&m1, &bad[1..2]).violations.is_empty(), "the sealer's world edge opens at M1");
}

const GOOD: &str = "# c\n## Inputs\n## Outputs\n## Invariants\n## refusals\n## What it does not claim\n";

fn files(entries: &[(&str, &str)]) -> HashMap<PathBuf, String> {
    entries.iter().map(|(p, t)| (PathBuf::from(p), (*t).to_owned())).collect()
}

#[test]
fn contracts_need_five_headings() {
    let reg = parse_refusals("[[refusal]]\ncode = \"FCONC-REF-530\"\ncrate = \"xtask\"\n").unwrap();
    let ms = [member("xtask", &[])];
    let fs = files(&[("/ws/xtask/CONTRACT.md", GOOD)]);
    let read = |p: &Path| fs.get(p).cloned();
    assert!(check_contracts(&ms, &reg, &read).violations.is_empty());

    let fs = files(&[("/ws/xtask/CONTRACT.md", &GOOD.replace("## Invariants\n", ""))]);
    let read = |p: &Path| fs.get(p).cloned();
    let run = check_contracts(&ms, &reg, &read);
    assert_eq!(run.violations[0].detail, "xtask: CONTRACT.md lacks [\"Invariants\"]");
    assert_eq!(run.violations[0].code, "FCONC-REF-531");

    let run = check_contracts(&ms, &reg, &|_p: &Path| None);
    assert_eq!(run.violations[0].detail, "xtask: no CONTRACT.md");
}

#[test]
fn refusal_codes_are_found_exactly() {
    assert_eq!(
        refusal_codes("a FCONC-REF-530 b FCONC-REF-530 FCONC-REF-5310 FCONC-REF-53 FCONC-REF-012"),
        vec!["FCONC-REF-530", "FCONC-REF-012"]
    );
}

#[test]
fn unregistered_or_misowned_refusals_are_refused() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("xtask-refusals-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/lib.rs"), "// emits FCONC-REF-531 and FCONC-REF-999\n").unwrap();
    let m = Member { name: "fconc-core".to_owned(), dir: dir.clone(), deps: vec![] };
    let reg = parse_refusals("[[refusal]]\ncode = \"FCONC-REF-531\"\ncrate = \"xtask\"\n").unwrap();
    let contract = dir.join("CONTRACT.md");
    let read = |p: &Path| if p == contract { Some(GOOD.to_owned()) } else { std::fs::read_to_string(p).ok() };
    let run = check_contracts(&[m], &reg, &read);
    let d: Vec<&str> = run.violations.iter().map(|v| v.detail.as_str()).collect();
    assert_eq!(
        d,
        vec![
            "fconc-core: emits FCONC-REF-531, which registries/refusals.toml gives to xtask",
            "fconc-core: emits FCONC-REF-999, which has no row in registries/refusals.toml",
        ]
    );
}

#[test]
fn metadata_is_read() {
    let j = r#"{"packages":[{"name":"b","manifest_path":"/w/b/Cargo.toml","dependencies":[
        {"name":"a","kind":null,"path":"/w/a"},{"name":"serde","kind":"build"},{"name":"t","kind":"dev","path":"/w/t"}]},
        {"name":"a","manifest_path":"/w/a/Cargo.toml","dependencies":[]}],"workspace_members":[]}"#;
    let ms = members_from_metadata(j).unwrap();
    assert_eq!(ms.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(ms[1].deps[0], Dep { name: "a".to_owned(), kind: DepKind::Normal, path: true });
    assert_eq!(ms[1].deps[1], Dep { name: "serde".to_owned(), kind: DepKind::Build, path: false });
    assert_eq!(ms[1].deps[2].kind, DepKind::Dev);
}

fn spec(gate: &str) -> GateSpec {
    GateSpec {
        gate: gate.to_owned(),
        leg: "M0".to_owned(),
        command: ["cargo", "test", "-p", "xtask", "--test", "gates"].map(str::to_owned).to_vec(),
        toolchain: ToolchainPin::current(),
    }
}

fn out_dir(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn feed(run: &mut GateRun, inputs: &[(String, Vec<u8>)], check: &CheckRun) -> GateVerdict {
    for (n, b) in inputs {
        run.input(n, b, 0);
    }
    for (n, d) in &check.steps {
        run.step(n, d);
    }
    for v in &check.violations {
        run.step(v.code, &v.detail);
    }
    for (n, t) in &check.arith {
        run.arith(n, t);
    }
    check.verdict()
}

fn assert_records(rec: &Path, log: &Path) {
    let (r, l) = (std::fs::read(rec).unwrap(), std::fs::read(log).unwrap());
    verify(&r, &l).unwrap_or_else(|e| panic!("{}: {e}", rec.display()));
}

#[test]
fn e2e_gate_scope_01_positive_and_planted_negative() {
    let (a, ms) = (atlas(), load_members(&root()).unwrap());
    let mut planted = ms.clone();
    planted.push(member("fconc-extra", &[]));
    let ab = std::fs::read(root().join("registries/atlas.toml")).unwrap();
    let inputs = vec![("repo:registries/atlas.toml".to_owned(), ab)];
    let (pos, neg) = (check_scope(&a, &ms), check_scope(&a, &planted));
    assert_eq!(neg.violations.len(), 1);
    assert_eq!(neg.violations[0].detail, "fconc-extra is not in registries/atlas.toml");
    let dir = out_dir("gate-scope-01");
    let pair = run_pair(&dir, &spec("GATE-SCOPE-01"), |r| feed(r, &inputs, &pos), |r| feed(r, &inputs, &neg))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_records(&pair.positive.record_path, &pair.positive.log_path);
    assert_records(&pair.negative.record_path, &pair.negative.log_path);
}

#[test]
fn e2e_gate_contract_01_positive_and_planted_negatives() {
    let (a, ms) = (atlas(), load_members(&root()).unwrap());
    let reg = parse_refusals(&std::fs::read_to_string(root().join("registries/refusals.toml")).unwrap()).unwrap();
    let real = |p: &Path| std::fs::read_to_string(p).ok();
    let core_contract = root().join("crates/fconc-core/CONTRACT.md");
    let gutted = |p: &Path| {
        let t = std::fs::read_to_string(p).ok()?;
        Some(if p == core_contract { t.replace("## Refusals", "## Errors") } else { t })
    };
    let (pos, neg) = (check_contracts(&ms, &reg, &real), check_contracts(&ms, &reg, &gutted));
    assert_eq!(neg.violations.len(), 1);
    assert_eq!(neg.violations[0].detail, "fconc-core: CONTRACT.md lacks [\"Refusals\"]");
    let dir = out_dir("gate-contract-01-contracts");
    run_pair(&dir, &spec("GATE-CONTRACT-01"), |r| feed(r, &[], &pos), |r| feed(r, &[], &neg))
        .unwrap_or_else(|e| panic!("{e}"));

    let mut up = ms.clone();
    let core = up.iter_mut().find(|m| m.name == "fconc-core").unwrap();
    core.deps.push(Dep { name: "fconc-cli".to_owned(), kind: DepKind::Normal, path: true });
    let (pos, neg) = (check_layers(&a, &ms), check_layers(&a, &up));
    assert_eq!(neg.violations.len(), 1);
    let dir = out_dir("gate-contract-01-layers");
    run_pair(&dir, &spec("GATE-CONTRACT-01"), |r| feed(r, &[], &pos), |r| feed(r, &[], &neg))
        .unwrap_or_else(|e| panic!("{e}"));

    let read = |p: &Path| std::fs::read_to_string(p).ok();
    let planted = crate_on_disk("e2e-modules", "fconc-core", &[("src/lib.rs", "pub mod claim;\npub use claim::X;\n")]);
    let (pos, neg) = (check_modules(&a, &ms, &read), check_modules(&a, &[planted], &read));
    assert!(pos.violations.is_empty(), "{:?}", pos.violations);
    assert_eq!(neg.violations.len(), 1);
    let dir = out_dir("gate-contract-01-modules");
    run_pair(&dir, &spec("GATE-CONTRACT-01"), |r| feed(r, &[], &pos), |r| feed(r, &[], &neg))
        .unwrap_or_else(|e| panic!("{e}"));
}

/// The registered check itself: `xtask check-all` on this repository passes and writes three verifiable records.
#[test]
fn e2e_xtask_check_all_binary() {
    let check_all = |dir: &Path| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["check-all", "--records"])
            .arg(dir)
            .output()
            .unwrap();
        let (so, se) = (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr));
        eprintln!("{so}{se}");
        assert_eq!(out.status.code(), Some(0));
        so
    };
    let (dir, again) = (out_dir("xtask-check-all"), out_dir("xtask-check-all-again"));
    let (so, _) = (check_all(&dir), check_all(&again));
    let usage = std::process::Command::new(env!("CARGO_BIN_EXE_xtask")).arg("check-everything").output().unwrap();
    assert_eq!(usage.status.code(), Some(2), "bad usage exits 2 (App. H.7)");
    for (gate, leg, case) in [
        ("GATE-SCOPE-01", "M0-M1", "check-scope"),
        ("GATE-CONTRACT-01", "M0", "check-contracts"),
        ("GATE-CONTRACT-01", "M0", "check-layers"),
        ("GATE-CONTRACT-01", "M0", "check-modules"),
    ] {
        let stem = dir.join(format!("{gate}__{leg}__{case}"));
        assert_records(&stem.with_extension("gaterec.json"), &stem.with_extension("runlog.jsonl"));
        assert!(so.contains(&format!("{gate} {case}: Pass")), "{case}");
        let name = format!("{gate}__{leg}__{case}.gaterec.json");
        let (first, second) = (std::fs::read(dir.join(&name)).unwrap(), std::fs::read(again.join(&name)).unwrap());
        assert_eq!(first, second, "{name}: a rerun on the same tree writes the same record bytes");
    }
}
