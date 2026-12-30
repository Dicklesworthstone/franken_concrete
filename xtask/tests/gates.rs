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
use xtask::refusals;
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
    assert!(
        g.iter().filter(|r| r.from == 0).all(|r| !r.ie_allowed),
        "no M0 gate allows InsufficientEvidence (App. H; GATE-GYM-OA-01 probe leg opens at M1)"
    );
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

/// One active registry row for `code`, emitted by `krate` when given.
fn row(code: &str, krate: Option<&str>) -> String {
    let c = krate.map(|k| format!("crate = \"{k}\"\n")).unwrap_or_default();
    format!(
        "[[refusal]]\ncode = \"FCONC-REF-{code}\"\nname = \"N{code}\"\nmeaning = \"m\"\nsection = \"§1\"\n\
         status = \"active\"\nexit = 8\neffect_state = \"NoEffect\"\nfix_hint = \"h\"\n{c}"
    )
}

const GOOD: &str = "# c\n## Inputs\n## Outputs\n## Invariants\n## refusals\n## What it does not claim\n";

fn files(entries: &[(&str, &str)]) -> HashMap<PathBuf, String> {
    entries.iter().map(|(p, t)| (PathBuf::from(p), (*t).to_owned())).collect()
}

#[test]
fn contracts_need_five_headings() {
    let reg = parse_refusals(&row("530", Some("xtask"))).unwrap();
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
    std::fs::write(dir.join("src/lib.rs"), "// emits FCONC-REF-531, FCONC-REF-999 and FCONC-REF-101\n").unwrap();
    let m = Member { name: "fconc-core".to_owned(), dir: dir.clone(), deps: vec![] };
    let reg = parse_refusals(&format!("{}{}", row("531", Some("xtask")), row("101", None))).unwrap();
    let contract = dir.join("CONTRACT.md");
    let read = |p: &Path| if p == contract { Some(GOOD.to_owned()) } else { std::fs::read_to_string(p).ok() };
    let run = check_contracts(&[m], &reg, &read);
    let d: Vec<&str> = run.violations.iter().map(|v| v.detail.as_str()).collect();
    assert_eq!(
        d,
        vec![
            "fconc-core: emits FCONC-REF-101, which registries/refusals.toml gives to no crate",
            "fconc-core: emits FCONC-REF-531, which registries/refusals.toml gives to xtask",
            "fconc-core: emits FCONC-REF-999, which has no row in registries/refusals.toml",
        ]
    );
}

fn forwarding_case(
    tag: &str,
    owner: Option<&str>,
    forwarders: &[&str],
    deps: &[(&str, DepKind, bool)],
    referenced: bool,
) -> CheckRun {
    let source = if referenced { "// FCONC-REF-101\nfn refusal() { RefusalCode::N101; }\n" } else { "// no refusal\n" };
    let mut downstream = crate_on_disk(tag, "fconc-wire", &[("src/lib.rs", source)]);
    downstream.deps = member("unused", deps).deps;
    let members = [member("fconc-core", &[]), member("xtask", &[]), downstream];
    let names = forwarders.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", ");
    let text = format!("{}forwarded_by = [{names}]\n", row("101", owner));
    let reg = parse_refusals(&text).unwrap();
    let read = |p: &Path| {
        if p.file_name().is_some_and(|n| n == "CONTRACT.md") {
            Some(GOOD.to_owned())
        } else {
            std::fs::read_to_string(p).ok()
        }
    };
    check_contracts(&members, &reg, &read)
}

#[test]
fn explicit_refusal_forwarding_keeps_one_owner_and_requires_its_normal_path_edge() {
    let text = format!("{}forwarded_by = [\"fconc-wire\"]\n", row("101", Some("fconc-core")));
    let reg = parse_refusals(&text).unwrap();
    assert_eq!(reg[0].krate.as_deref(), Some("fconc-core"));
    assert_eq!(reg[0].forwarded_by, ["fconc-wire"]);
    let run = forwarding_case(
        "forward-positive",
        Some("fconc-core"),
        &["fconc-wire"],
        &[("fconc-core", DepKind::Normal, true)],
        true,
    );
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert!(run.arith.iter().any(|(_, text)| text == "1 codes in source; 0 unowned; pass rule: 0"));
}

#[test]
fn undeclared_wrong_owner_and_ownerless_forwarding_are_refused() {
    let deps = [("fconc-core", DepKind::Normal, true)];
    for (tag, owner, forwarders, expected) in [
        ("forward-undeclared", Some("fconc-core"), vec![], "gives to fconc-core"),
        ("forward-wrong-owner", Some("xtask"), vec!["fconc-wire"], "no direct normal path dependency on owner xtask"),
        ("forward-ownerless", None, vec!["fconc-wire"], "forwarding declared without an owning crate"),
        ("forward-unknown-owner", Some("fconc-absent"), vec!["fconc-wire"], "owner fconc-absent is not a workspace member"),
    ] {
        let run = forwarding_case(tag, owner, &forwarders, &deps, true);
        assert_eq!(run.verdict(), GateVerdict::Fail, "{tag}");
        assert!(run.violations.iter().any(|v| v.detail.contains(expected)), "{tag}: {:?}", run.violations);
    }
}

#[test]
fn forwarding_declarations_without_a_normal_path_dependency_fail_even_without_source_use() {
    for (tag, deps) in [
        ("forward-no-edge", vec![]),
        ("forward-build-edge", vec![("fconc-core", DepKind::Build, true)]),
        ("forward-dev-edge", vec![("fconc-core", DepKind::Dev, true)]),
        ("forward-registry-edge", vec![("fconc-core", DepKind::Normal, false)]),
        ("forward-other-edge", vec![("xtask", DepKind::Normal, true)]),
    ] {
        let run = forwarding_case(tag, Some("fconc-core"), &["fconc-wire"], &deps, false);
        assert_eq!(run.violations.len(), 1, "{tag}: {:?}", run.violations);
        assert_eq!(run.violations[0].code, "FCONC-REF-531");
        assert!(run.violations[0].detail.contains("no direct normal path dependency on owner fconc-core"));
    }
}

#[test]
fn malformed_forwarding_registry_fields_are_not_silently_ignored() {
    for field in ["\"fconc-wire\"", "true", "7"] {
        let text = format!("{}forwarded_by = {field}\n", row("101", Some("fconc-core")));
        assert!(parse_refusals(&text).unwrap_err().contains("`forwarded_by` must be an array of strings"));
    }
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

/// The registered checks on this repository: `xtask check-all` passes and writes eight verifiable records,
/// byte-identical on a rerun.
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
        (so, se.into_owned())
    };
    let (dir, again) = (out_dir("xtask-check-all"), out_dir("xtask-check-all-again"));
    let ((so, se), _) = (check_all(&dir), check_all(&again));
    assert!(!se.contains("(exit "), "no violation lines: {se}");
    let verb_count = fconc_wire::verbs::ALL.len();
    let classes = include_str!("../../registries/action_classes.toml");
    let class_count = classes.lines().filter(|line| *line == "[[action_class]]").count();
    let registered_verbs = format!(
        "GATE-OT-01 check-ot-verbs: {verb_count} verb rows and {class_count} action classes; 0 pair a reach at or below L2"
    );
    let compiled_routes = format!(
        "GATE-OT-01 check-ot-verbs: {verb_count} of {verb_count} compiled routes (fconc_wire::verbs::ALL) have a registry row"
    );
    for line in [
        "GATE-REF-01 check-refusals: active codes by exit: 2:5 3:276 4:4 5:1 6:24 7:51 8:56 9:2",
        "GATE-REF-01 check-refusals: 2 EffectUnknown codes; 2 exit-9 codes; equal by rule",
        "GATE-REF-01 check-refusals: 419 of 419 active codes named; pass rule: all",
        "GATE-REF-01 check-refusals: 419 of 419 active codes have a fix; pass rule: all",
        "GATE-UNIT-01 check-units: 59 of 59 planted basis errors refused with the expected code; pass rule: all",
        "GATE-UNIT-01 check-units: 12 of 12 positive controls accepted; pass rule: all",
        "GATE-UNIT-01 check-units: plain dimensional units catch 0 of 59; basis checks at run time catch 59; extra catches 59; trigger (0 extra) not met",
        "GATE-UNIT-01 check-units: in force since 2026-12-24, without a trial: Quantity<D, B>",
        "GATE-UNIT-01 check-units: 4 of 4 Exact bridge pairs (8 Exact bridges) bit-exact on 1000000 values each",
        "GATE-QUAL-FCR-01 check-fcr: 14 of 14 f′cr values and branches exact; pass rule: all",
        "GATE-QUAL-FCR-01 check-fcr: 7 of 7 within one 10-psi printed step of the exact formula; 6 of 7 within half a step (outside half a step: s 650: 5014.5 vs printed 5020)",
        "GATE-QUAL-FCR-01 check-fcr: FOIL-ACC-MIN (f′cr − 0.01 psi) refused 131 in 20 of 20; NC-GYM-1 (f′cr) accepted in 20 of 20",
        "GATE-QUAL-FCR-01 check-fcr: 7 of 7 derivations equal the plan's value",
        "GATE-QUAL-CRIT-01 check-criterion: 4 of 4 assembly cases as expected",
        "GATE-QUAL-CRIT-01 check-criterion: 8 of 8 series give exactly the expected triggers and obligations",
        "GATE-QC-LB-01 check-obligations: 4 of 4 M0 fixtures (FX-QC-BRANCH-01..04) pass; pass rule: all",
        "GATE-TZ-01 check-tz: 10 of 10 operating and HOS days at Chicago and Denver have their 23, 24 or 25 elapsed hours",
        "GATE-TZ-01 check-tz: 20 of 20 gap, fold and transition-edge cases as expected",
        "GATE-TZ-01 check-tz: 1152 of 1152 quarter-hour instants project to the independently computed offset",
        "GATE-TZ-01 check-tz: 12 of 12 cases on one zone label across 2006, 2007 pre-edit and 2007 post-edit tables",
        "GATE-TZ-01 check-tz: 2 of 2 sites put a -2.5 t adjustment at 23:30 local on 31 Oct (1 Nov in UTC) in October",
        "GATE-TZ-01 check-tz: 12 of 12 unpinned or malformed tables refuse 237 or 171",
        "GATE-QTY-EXACT-01 check-qty: 12 of 12 FX-QTY-ALLOC-01, -MOIST-01, -PRICE-01, -NEG-01 and FX-WIRE-INT-01 cases exact",
        "GATE-QTY-EXACT-01 check-qty: the strict JSON parser rejects a duplicate key",
        "GATE-QTY-EXACT-01 check-qty: 1000000 of 1000000 seeded allocation, moisture and price chains conserve",
        "GATE-QTY-EXACT-01 check-qty: 0 f64 rounding calls and 0 floating-point lines outside kernels in",
        registered_verbs.as_str(),
        compiled_routes.as_str(),
        "0 carry one of 15 OT protocol names; pass rule: 0",
        "GATE-OT-01 check-ot-crates: 0 network API uses in",
        "GATE-CORE-01 check-core-closure: 2 targets x 7 core crates present (fconc-core, fconc-wire, fconc-ledger, fconc-solve, fconc-world, fconc-sealer, fconc-verify) x 2 closures; 0 external packages reached; 0 reviewed rows, 0 unreached",
        "GATE-CORE-01 check-core-closure: 0 never-admitted, links-key or native-build packages in a core closure",
        "GATE-TICKET-LIMIT-01 check-ticket-limit: 0 default DischargeTerm constructions in",
        "GATE-TICKET-LIMIT-01 check-ticket-limit: 5 of 5 cases: no limit refuses 102",
        "atlas edges over 16 crates; 0 unsatisfiable",
        "GATE-ATLAS-DAG-01 check-atlas-dag: 16 of 16 rows state contract maturity",
        "GATE-FA-02 check-fa-link: 5 FC lock(s) read (Cargo.lock, web/engine/Cargo.lock, web/physics/Cargo.lock, web/physics/column/Cargo.lock, workers/fsim/Cargo.lock)",
        "GATE-CAPSULE-01 check-capsule: 10 of 10 recompute-set scripts",
        "GATE-CLOSURE-01 check-closure: 2 targets x 2 closures (production roots: fconc-cli, fconc-sealer, fconc-verify;",
        "GATE-CLOSURE-01 check-closure: unstable = a resolved feature in registries/unstable_features.toml (nightly-outcome-try)",
        "GATE-FCST-SIZE-01 check-fcst-size: K_i = the smallest k with exact Binomial(10^4, alpha_i) CDF^6 >= 0.99, recomputed: 1/120: K = 111 (P = 0.9909;",
        "GATE-FCST-SIZE-01 check-fcst-size: 12 regime-alpha pairs from seed 1 under python3",
        "in 0 file(s); the site holds each once: true; the golden file matches the encoder: true; pass rule: 0 files outside",
        "GATE-FLAGS-01 check-flags: 2 real fconc-wire envelope(s) (success, refusal), each encoded and parsed again: one flag set true and one flag missing, per flag: 32/32 refused with exit 8",
    ] {
        assert!(so.contains(line), "{line}\n{so}");
    }
    let main_files: usize = load_members(&root())
        .unwrap()
        .iter()
        .filter(|m| m.name.starts_with("fconc-"))
        .map(|m| source_files(&m.dir).len())
        .sum();
    let line = format!("GATE-MAIN-STABLE-01 check-stable: 0 in {main_files} fconc-* source files; pass rule: 0");
    assert!(so.contains(&line), "{line}\n{so}");
    let usage = std::process::Command::new(env!("CARGO_BIN_EXE_xtask")).arg("check-everything").output().unwrap();
    assert_eq!(usage.status.code(), Some(2), "bad usage exits 2 (App. H.7)");
    for (gate, leg, case) in [
        ("GATE-SCOPE-01", "M0-M1", "check-scope"),
        ("GATE-CONTRACT-01", "M0", "check-contracts"),
        ("GATE-CONTRACT-01", "M0", "check-layers"),
        ("GATE-CONTRACT-01", "M0", "check-modules"),
        ("GATE-REF-01", "registry", "check-refusals"),
        ("GATE-REF-01", "envelope", "check-ref-envelope"),
        ("GATE-LIFT-01", "M0", "check-lifts"),
        ("GATE-UNIT-01", "M0", "check-units"),
        ("GATE-MAIN-STABLE-01", "M0", "check-stable"),
        ("GATE-QUAL-FCR-01", "M0", "check-fcr"),
        ("GATE-QUAL-CRIT-01", "M0", "check-criterion"),
        ("GATE-QC-LB-01", "M0", "check-obligations"),
        ("GATE-TZ-01", "M0", "check-tz"),
        ("GATE-QTY-EXACT-01", "M0", "check-qty"),
        ("GATE-OT-01", "M0", "check-ot-verbs"),
        ("GATE-OT-01", "M0", "check-ot-crates"),
        ("GATE-CORE-01", "M0", "check-core-closure"),
        ("GATE-TICKET-LIMIT-01", "M0", "check-ticket-limit"),
        ("GATE-ATLAS-DAG-01", "M0", "check-atlas-dag"),
        ("GATE-FA-02", "M0", "check-fa-link"),
        ("GATE-CAPSULE-01", "M0", "check-capsule"),
        ("GATE-CLOSURE-01", "M0", "check-closure"),
        ("GATE-FCST-SIZE-01", "M0", "check-fcst-size"),
        ("GATE-FLAGS-01", "M0", "check-flags"),
        ("GATE-REG-06", "M0", "check-reg-notice"),
        ("GATE-CONS-01", "M0", "check-cons"),
        ("GATE-POST-01", "M0", "check-post"),
        ("GATE-KILN-SPECIES-01", "M0", "check-kiln"),
        ("GATE-SCORE-01", "M0", "check-score"),
        ("GATE-CLAIM-01", "M0", "check-claim"),
        ("GATE-LEDGER-01", "M0", "check-ledger"),
        ("GATE-CRASH-01", "M0", "check-crash"),
        ("GATE-CONF-LATTICE-01", "M0", "check-conf"),
        ("GATE-REG-05", "M0", "check-reg-tri"),
        ("GATE-UU-01", "M0", "check-uu"),
        ("GATE-DETERM-01", "M0", "check-determ"),
        ("GATE-ID-CONF-01", "M0", "check-id-conf"),
        ("GATE-TWIN-IDENT-01", "M0", "check-twin-ident"),
        ("GATE-QC-PROT-01", "M0", "check-qc-prot"),
        ("GATE-POST-03", "M0", "check-post-03"),
        ("GATE-STACK-01", "M0", "check-stack"),
        ("GATE-ECON-01", "M0", "check-econ"),
        ("INT-AS-001", "M0", "check-runtime-ids"),
        ("GATE-ENV-01", "M0", "check-env"),
        ("GATE-WIRE-LOSSLESS-01", "M0", "check-wire-lossless"),
        ("GATE-FQ-MASS-01", "M0", "check-fq-mass"),
        ("GATE-SUITE-CONF-01", "M0", "check-suite-conf"),
        ("GATE-REL-DSR-01", "M0", "check-rel-dsr"),
        ("GATE-DATA-AVAIL-01", "M0", "check-data-avail"),
        ("GATE-DATA-01", "M0", "check-data-rights"),
        ("GATE-DATA-02", "M0", "check-mirror"),
        ("GATE-PROV-01", "M0", "check-prov"),
        ("GATE-TWIN-CAPM-01", "M0", "check-twin-capm"),
        ("GATE-QC-RECOMP-01", "M0", "check-qc-recomp"),
        ("GATE-DATA-RHO-01", "M0", "check-data-rho"),
        ("GATE-SPEC-EXEC-01", "M0", "check-spec-exec"),
        ("GATE-MS-DAG-01", "M0", "check-ms-dag"),
        ("GATE-KILL-COHERENCE-01", "M0", "check-kill-coherence"),
        ("GATE-NUMPROF-01", "M0", "check-numprof"),
        ("GATE-FQ-IFACE-00", "M0", "check-fq-schema"),
        ("GATE-SEAL-01", "M0", "check-sealer-isolation"),
        ("GATE-TWIN-TABLE-01", "M1", "check-twin-table"),
        ("GATE-TWIN-CLOSE-01", "M1", "check-twin-close"),
        ("GATE-TWIN-TERM-01", "M1", "check-twin-term"),
        ("GATE-SNAP-01", "M1", "check-snap"),
        ("GATE-TWIN-WX-01", "M1", "check-twin-wx"),
        ("GATE-TWIN-HAUL-01", "M1", "check-twin-haul"),
        ("GATE-TWIN-HEAT-01", "M1", "check-twin-heat"),
        ("GATE-TWIN-KILN-01", "M1", "check-twin-kiln"),
        ("GATE-TIME-01", "M1", "check-think-time"),
        ("GATE-MKT-02", "M1", "check-price-replay"),
        ("GATE-CO2-01", "M1", "check-process-co2"),
        ("GATE-REG-03", "M1", "check-jurisdiction"),
        ("GATE-REG-01", "M1", "check-instruments"),
        ("GATE-REG-02", "M1", "check-pending"),
        ("GATE-TWIN-RMX-01", "M1", "check-twin-rmx"),
        ("GATE-TAPE-SETTLE-01", "M1", "check-tape-settle"),
        ("GATE-SOLVE-01", "M1", "check-solve"),
        ("GATE-RIGHTS-EV-01", "M0", "check-rights-ev"),
        ("GATE-REC-KEEP-01", "M0", "check-rec-keep"),
    ] {
        let stem = dir.join(format!("{gate}__{leg}__{case}"));
        assert_records(&stem.with_extension("gaterec.json"), &stem.with_extension("runlog.jsonl"));
        assert!(so.contains(&format!("{gate} {case}: Pass")), "{case}");
        let name = format!("{gate}__{leg}__{case}.gaterec.json");
        let (first, second) = (std::fs::read(dir.join(&name)).unwrap(), std::fs::read(again.join(&name)).unwrap());
        assert_eq!(first, second, "{name}: a rerun on the same tree writes the same record bytes");
    }
}

#[test]
fn e2e_gate_ref_01_registry_leg_positive_and_planted_negative() {
    let text = std::fs::read_to_string(root().join("registries/refusals.toml")).unwrap();
    let on_disk = std::fs::read_to_string(root().join(refusals::GENERATED)).unwrap();
    let planted = text.replacen("fix_hint = \"keep it a module\"\n", "", 1);
    assert_ne!(planted, text, "the planted defect applies");
    let (good, bad) = (refusals::Registry::parse(&text).unwrap(), refusals::Registry::parse(&planted).unwrap());
    let (pos, neg) = (refusals::check_refusals(&good, Some(&on_disk)), refusals::check_refusals(&bad, Some(&on_disk)));
    assert!(pos.violations.is_empty(), "{:?}", pos.violations);
    let d: Vec<&str> = neg.violations.iter().map(|v| v.detail.as_str()).collect();
    assert_eq!(
        d,
        [
            "1 active codes have neither fix_cmd nor fix_hint: 530",
            "crates/fconc-core/src/refusal.rs differs from the registry; run `cargo run -p xtask -- gen-refusals`",
        ]
    );
    let inputs = vec![("repo:registries/refusals.toml".to_owned(), text.into_bytes())];
    let dir = out_dir("gate-ref-01-registry");
    let leg = GateSpec { leg: "registry".to_owned(), ..spec("GATE-REF-01") };
    let pair =
        run_pair(&dir, &leg, |r| feed(r, &inputs, &pos), |r| feed(r, &inputs, &neg)).unwrap_or_else(|e| panic!("{e}"));
    assert_records(&pair.positive.record_path, &pair.positive.log_path);
    assert_records(&pair.negative.record_path, &pair.negative.log_path);
}

/// Every authored name, meaning and hint is marked, so the registry says which entries are not plan text.
#[test]
fn authored_entries_are_marked() {
    let text = std::fs::read_to_string(root().join("registries/refusals.toml")).unwrap();
    assert_eq!(text.matches("\nname_authored = true\n").count(), 40);
    assert_eq!(text.matches("\nmeaning_authored = true\n").count(), 43);
    assert_eq!(text.matches("\nfix_source = \"authored:2026-11-29\"\n").count(), 76);
}

fn registry() -> refusals::Registry {
    refusals::Registry::parse(&std::fs::read_to_string(root().join("registries/refusals.toml")).unwrap()).unwrap()
}

/// A complete three-code registry, as text, for planted-defect tests.
const SMALL: &str = "[[exit]]\ncode = 0\nmeaning = \"OK\"\n[[exit]]\ncode = 3\nmeaning = \"refusal\"\n\
    [[exit]]\ncode = 9\nmeaning = \"unknown\"\n\
    [[effect_state]]\nname = \"NoEffect\"\nwire = \"none\"\n[[effect_state]]\nname = \"PartialRecoverable\"\n\
    wire = \"partial_recoverable\"\n[[effect_state]]\nname = \"EffectUnknown\"\nwire = \"unknown\"\n\
    [[block]]\nfirst = 100\nlast = 199\nmeaning = \"b\"\nsections = \"§1\"\n\
    [[refusal]]\ncode = \"FCONC-REF-101\"\nname = \"Alpha\"\nmeaning = \"see FCONC-REF-102\"\nsection = \"§1\"\n\
    status = \"active\"\nexit = 3\neffect_state = \"NoEffect\"\nfix_cmd = \"fconc alpha fix\"\n\
    [[refusal]]\ncode = \"FCONC-REF-102\"\nname = \"Beta\"\nmeaning = \"m\"\nsection = \"§1\"\n\
    status = \"active\"\nexit = 9\neffect_state = \"EffectUnknown\"\nfix_hint = \"reconcile first\"\n\
    [[refusal]]\ncode = \"FCONC-REF-103\"\nmeaning = \"withdrawn\"\nsection = \"§1\"\nstatus = \"retired\"\n";

#[test]
fn gate_ref_01_registry_leg_passes_a_complete_registry_and_names_each_defect() {
    let good = refusals::Registry::parse(SMALL).unwrap();
    let generated = refusals::generate(&good);
    assert!(!generated.contains("FCONC-REF-102"), "generated text never reads as a code emitted by fconc-core");
    let run = refusals::check_refusals(&good, Some(&generated));
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let defect = |from: &str, to: &str, regenerate: bool| {
        let r = refusals::Registry::parse(&SMALL.replacen(from, to, 1)).unwrap();
        let g = if regenerate { refusals::generate(&r) } else { generated.clone() };
        let run = refusals::check_refusals(&r, Some(&g));
        assert_eq!(run.verdict(), GateVerdict::Fail, "{from} -> {to}");
        run.violations.iter().map(|v| v.detail.clone()).collect::<Vec<_>>().join(" | ")
    };
    let cases = [
        (
            "effect_state = \"EffectUnknown\"",
            "effect_state = \"NoEffect\"",
            "102: exit Some(9) with effect state Some(\"NoEffect\")",
        ),
        ("exit = 3\n", "exit = 9\n", "101: exit Some(9) with effect state Some(\"NoEffect\")"),
        ("exit = 3\n", "exit = 1\n", "101 has exit 1, which is not a refusal exit"),
        ("FCONC-REF-102\"\nname", "FCONC-REF-101\"\nname", "101 is listed twice"),
        ("FCONC-REF-103", "FCONC-REF-203", "203 lies in 0 owner blocks"),
        ("status = \"retired\"\n", "status = \"retired\"\nexit = 3\n", "103 is retired but carries an exit"),
        ("name = \"Beta\"", "name = \"Alpha\"", "102 reuses the name Alpha"),
        ("name = \"Beta\"", "name = \"beta-x\"", "102 has name \"beta-x\", not a CamelCase identifier"),
        ("name = \"Beta\"\n", "", "1 active codes have no name: 102"),
        ("meaning = \"m\"", "meaning = \" \"", "1 active codes do not say when they are refused, or name an exit there: 102"),
        ("meaning = \"m\"", "meaning = \"(exit 9)\"", "1 active codes do not say when they are refused, or name an exit there: 102"),
        ("fix_cmd = \"fconc alpha fix\"", "fix_cmd = \"make mend\"", "101 has a fix_cmd that is not a `fconc` command"),
        ("fix_hint = \"reconcile first\"\n", "", "1 active codes have neither fix_cmd nor fix_hint: 102"),
        ("wire = \"unknown\"", "wire = \"lost\"", "the effect-state table is"),
        ("code = 3\nmeaning", "code = 1\nmeaning", "the exit table lists exit 1"),
        (
            "fix_cmd = \"fconc alpha fix\"",
            "fix_cmd = \"fconc alpha fix\"\nforwarded_by = [\"fconc-wire\"]",
            "101 declares forwarding crates without an owning crate",
        ),
        (
            "status = \"retired\"\n",
            "status = \"retired\"\nforwarded_by = [\"fconc-wire\"]\n",
            "103 is retired but declares forwarding crates",
        ),
        (
            "fix_cmd = \"fconc alpha fix\"",
            "fix_cmd = \"fconc alpha fix\"\ncrate = \"fconc-core\"\nforwarded_by = [\"fconc-core\"]",
            "101: owner fconc-core cannot also be a forwarding crate",
        ),
        (
            "fix_cmd = \"fconc alpha fix\"",
            "fix_cmd = \"fconc alpha fix\"\ncrate = \"fconc-core\"\nforwarded_by = [\"fconc-wire\", \"fconc-wire\"]",
            "101 lists forwarding crate fconc-wire twice",
        ),
        (
            "fix_cmd = \"fconc alpha fix\"",
            "fix_cmd = \"fconc alpha fix\"\ncrate = \"fconc-core\"\nforwarded_by = [\"\"]",
            "101 names an empty forwarding crate",
        ),
    ];
    for (from, to, want) in cases {
        let got = defect(from, to, true);
        assert!(got.contains(want), "{from} -> {to}: {got}");
    }
    let stale = defect("fix_cmd = \"fconc alpha fix\"", "fix_cmd = \"fconc alpha mend\"", false);
    assert!(stale.contains("crates/fconc-core/src/refusal.rs differs from the registry"), "{stale}");
    let missing = refusals::check_refusals(&good, None);
    assert!(missing.violations[0].detail.contains("refusal.rs is missing"));
}

#[test]
fn the_committed_registry_and_generated_enum_agree() {
    let reg = registry();
    let on_disk = std::fs::read_to_string(root().join(refusals::GENERATED)).unwrap();
    assert_eq!(on_disk, refusals::generate(&reg), "run `cargo run -p xtask -- gen-refusals`");
    assert_eq!(reg.entries.len(), 425);
    assert_eq!(reg.entries.iter().filter(|e| e.active).count(), fconc_core::refusal::RefusalCode::ALL.len());
}

/// xtask's own refusal constants agree with the registry and the generated enum.
#[test]
fn xtask_codes_agree_with_the_registry() {
    use fconc_core::refusal::RefusalCode as R;
    let a = atlas();
    let mut extra = vec![member("fconc-extra", &[])];
    let scope = check_scope(&a, &extra);
    extra[0].deps.push(Dep { name: "fconc-cli".to_owned(), kind: DepKind::Normal, path: true });
    let layers = check_layers(&a, &extra);
    let none = |_p: &Path| None;
    let contracts = check_contracts(&extra, &[], &none);
    for (v, r) in [
        (&scope.violations[0], R::CrateCapExceeded),
        (&contracts.violations[0], R::ContractIncomplete),
        (&layers.violations[0], R::LayerViolation),
    ] {
        assert_eq!((v.code.to_owned(), v.name, v.exit), (r.to_string(), r.name(), i32::from(r.exit())));
        assert_eq!(registry().entry(r.number()).and_then(|e| e.krate.clone()).as_deref(), Some("xtask"));
    }
    assert_eq!((R::WipAlarm.exit(), R::WipAlarm.number()), (4, 533));
    assert_eq!(registry().entry(533).and_then(|e| e.krate.clone()).as_deref(), Some("xtask"));
}

fn lift_rows() -> Vec<lifts::Lift> {
    lifts::parse_lifts(&std::fs::read_to_string(root().join("registries/lifts.toml")).unwrap()).unwrap()
}

fn proof_object(repo: &str) -> impl Fn(&str) -> Option<Vec<u8>> {
    let dir = root().join(lifts::PROOFS).join(repo);
    move |id: &str| std::fs::read(dir.join(id)).ok()
}

/// The committed proofs bind each row's file and LICENSE to its commit; a changed byte, a wrong commit or a wrong
/// path is refused.
#[test]
fn lift_proofs_bind_bytes_to_the_commit() {
    let rows = lift_rows();
    assert_eq!(rows.len(), 2);
    for l in &rows {
        let obj = proof_object(&l.source_repo);
        let blob = lifts::blob_from_proof(&obj, &l.commit, &l.path).unwrap();
        assert_eq!(lifts::hex(&xtask::sha256::sha256(&blob)), l.sha256_at_lift, "{}", l.target);
        let lic = lifts::blob_from_proof(&obj, &l.commit, "LICENSE").unwrap();
        assert_eq!(lifts::hex(&xtask::sha256::sha256(&lic)), l.licence_sha256, "{}", l.target);
    }
    let l = &rows[0];
    let obj = proof_object(&l.source_repo);
    let err = |r: Result<Vec<u8>, String>| r.unwrap_err();
    assert!(err(lifts::blob_from_proof(&obj, &"0".repeat(40), &l.path)).contains("the proof has no object"));
    assert!(err(lifts::blob_from_proof(&obj, &l.commit, "crates/no-such/file.rs")).contains("no entry \"no-such\""));
    assert!(err(lifts::blob_from_proof(&obj, &l.commit, "crates")).contains("has mode 40000"));
    let blob_id = {
        let mut id = String::new();
        let tamper = |want: String| {
            let o = proof_object(&l.source_repo);
            move |id: &str| {
                let mut b = o(id)?;
                if id == want {
                    b[0] ^= 1;
                }
                Some(b)
            }
        };
        for f in std::fs::read_dir(root().join(lifts::PROOFS).join(&l.source_repo)).unwrap() {
            let name = f.unwrap().file_name().into_string().unwrap();
            if lifts::blob_from_proof(&tamper(name.clone()), &l.commit, &l.path).is_err_and(|e| e.contains("as a blob"))
            {
                id = name;
            }
        }
        id
    };
    assert_eq!(blob_id.len(), 40, "flipping one byte of the file's blob is detected");
    let tampered = |id: &str| {
        let mut b = obj(id)?;
        if id == l.commit {
            b[7] ^= 1;
        }
        Some(b)
    };
    assert!(err(lifts::blob_from_proof(&tampered, &l.commit, &l.path)).contains("as a commit"));
}

/// GATE-LIFT-01's check on a synthetic row: the positive case passes and each planted defect is named.
#[test]
fn check_lifts_names_each_defect() {
    let (file, licence) = (b"pub fn f() {}\n".to_vec(), b"MIT\n".to_vec());
    let row = lifts::Lift {
        source_repo: "up".to_owned(),
        path: "src/f.rs".to_owned(),
        commit: "a".repeat(40),
        sha256_at_lift: lifts::hex(&xtask::sha256::sha256(&file)),
        licence: "MIT".to_owned(),
        licence_sha256: lifts::hex(&xtask::sha256::sha256(&licence)),
        target: "crates/c/src/f.rs".to_owned(),
        changes: "header".to_owned(),
        guard_tests: vec!["crates/c/tests/f.rs".to_owned()],
    };
    let lifted = format!("{}\npub fn f() {{}}\n", lifts::header(&row));
    let run = |rows: &[lifts::Lift], lifted: &str, guard: &str, extra: &[(String, String)]| {
        let mut files = vec![(rows[0].target.clone(), lifted.to_owned())];
        files.extend_from_slice(extra);
        let read = |p: &str| match p {
            "crates/c/tests/f.rs" => Some(guard.to_owned()),
            _ => files.iter().find(|(f, _)| f == p).map(|(_, t)| t.clone()),
        };
        let up = |_r: &str, _c: &str, p: &str| match p {
            "LICENSE" => Ok(licence.clone()),
            "src/f.rs" => Ok(file.clone()),
            _ => Err(format!("no {p}")),
        };
        lifts::check_lifts(rows, &files, &read, &up)
    };
    let details = |r: CheckRun| r.violations.iter().map(|v| format!("{} {}", v.code, v.detail)).collect::<Vec<_>>();
    let good = run(std::slice::from_ref(&row), &lifted, "#[test]\nfn t() {}", &[]).unwrap();
    assert!(good.violations.is_empty(), "{:?}", good.violations);
    assert_eq!(good.verdict(), GateVerdict::Pass);
    let with = |f: &dyn Fn(&mut lifts::Lift)| {
        let mut r = row.clone();
        f(&mut r);
        details(run(&[r], &lifted, "#[test]\nfn t() {}", &[]).unwrap())
    };
    let wrong = "0".repeat(64);
    assert_eq!(
        with(&|r| r.sha256_at_lift.clone_from(&wrong)),
        [format!(
            "FCONC-REF-516 crates/c/src/f.rs: up src/f.rs @ {} has SHA-256 {}; the row records {wrong}",
            row.commit, row.sha256_at_lift
        )]
    );
    assert!(
        with(&|r| r.licence_sha256.clone_from(&wrong))[0].starts_with("FCONC-REF-516 crates/c/src/f.rs: up LICENSE @")
    );
    assert_eq!(
        with(&|r| r.commit = "A".repeat(40)),
        [
            "FCONC-REF-517 crates/c/src/f.rs: `commit` is not 40 lower-case hex digits".to_owned(),
            format!(
                "FCONC-REF-516 crates/c/src/f.rs: the first line is not the provenance header `{}`",
                lifts::header(&lifts::Lift { commit: "A".repeat(40), ..row.clone() })
            )
        ]
    );
    assert_eq!(with(&|r| r.guard_tests.clear()), ["FCONC-REF-517 crates/c/src/f.rs: the row names no guard test"]);
    let no_test = details(run(std::slice::from_ref(&row), &lifted, "fn t() {}", &[]).unwrap());
    assert_eq!(
        no_test,
        ["FCONC-REF-517 crates/c/src/f.rs: guard test crates/c/tests/f.rs is missing or has no #[test]"]
    );
    let headless = details(run(std::slice::from_ref(&row), "pub fn f() {}\n", "#[test]", &[]).unwrap());
    assert!(headless[0].starts_with("FCONC-REF-516 crates/c/src/f.rs: the first line is not the provenance header"));
    let stray = vec![("crates/c/src/g.rs".to_owned(), "//! Provenance: elsewhere\n".to_owned())];
    let unrecorded = details(run(std::slice::from_ref(&row), &lifted, "#[test]", &stray).unwrap());
    assert_eq!(unrecorded, ["FCONC-REF-516 crates/c/src/g.rs: has a provenance header but no lifts.toml row"]);
    let mut moved = row.clone();
    moved.path = "src/gone.rs".to_owned();
    assert_eq!(run(&[moved], &lifted, "#[test]", &[]).unwrap_err(), "no src/gone.rs");
}

#[test]
fn e2e_gate_lift_01_positive_and_planted_negative() {
    let rows = lift_rows();
    let ms = load_members(&root()).unwrap();
    let files: Vec<(String, String)> = ms
        .iter()
        .flat_map(|m| source_files(&m.dir))
        .map(|p| (p.strip_prefix(root()).unwrap().display().to_string(), std::fs::read_to_string(&p).unwrap()))
        .collect();
    let read = |p: &str| std::fs::read_to_string(root().join(p)).ok();
    let up = |repo: &str, commit: &str, path: &str| lifts::blob_from_proof(&proof_object(repo), commit, path);
    let mut planted = rows.clone();
    planted[1].sha256_at_lift = "0".repeat(64);
    let pos = lifts::check_lifts(&rows, &files, &read, &up).unwrap();
    let neg = lifts::check_lifts(&planted, &files, &read, &up).unwrap();
    assert!(pos.violations.is_empty(), "{:?}", pos.violations);
    assert_eq!(neg.violations.len(), 1);
    assert!(
        neg.violations[0].detail.starts_with("crates/fconc-core/src/sha256.rs: franken_mining crates/fmine-core/src/hash.rs @ ")
    );
    assert_eq!(neg.violations[0].code, "FCONC-REF-516");
    let lb = std::fs::read(root().join("registries/lifts.toml")).unwrap();
    let inputs = vec![("repo:registries/lifts.toml".to_owned(), lb)];
    let dir = out_dir("gate-lift-01");
    let pair = run_pair(&dir, &spec("GATE-LIFT-01"), |r| feed(r, &inputs, &pos), |r| feed(r, &inputs, &neg))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_records(&pair.positive.record_path, &pair.positive.log_path);
    assert_records(&pair.negative.record_path, &pair.negative.log_path);
}

/// The registry's rows as if no kill were in force, to try the triggers.
fn untried_kills() -> Vec<kills::Kill> {
    kill_rows().into_iter().map(|k| kills::Kill { in_force: String::new(), ..k }).collect()
}

fn kill_rows() -> Vec<kills::Kill> {
    kills::parse_kills(&std::fs::read_to_string(root().join(kills::KILLS_TOML)).unwrap()).unwrap()
}

fn bridges_toml() -> String {
    std::fs::read_to_string(root().join(units_gate::BRIDGES_TOML)).unwrap()
}

/// GATE-UNIT-01's corpus: 59 planted errors with unique ids over the plan's families, each refused with its code.
#[test]
fn gate_unit_01_corpus_is_the_planned_size_and_passes() {
    let cases = units_gate::planted();
    assert_eq!(cases.len(), 59, "§8.11: the corpus is 59 so that KILL-UNIT-1 can bound the rate below 4.95%");
    let mut ids: Vec<&str> = cases.iter().map(|c| c.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 59, "ids are unique");
    for family in ["ton", "price", "capacity", "moisture", "specimen", "co2", "population", "water"] {
        assert!(cases.iter().any(|c| c.family == family), "§8.11 names the {family} family");
    }
    for id in ["PE-CAP-02", "PE-CAP-03", "PE-CAP-04"] {
        assert!(ids.contains(&id), "FX-CAP-MEAS-01 is {id}");
    }
    let run = units_gate::check_units(&bridges_toml(), &kill_rows(), 7, 2_000).unwrap();
    assert!(run.violations.is_empty(), "{:#?}", run.violations);
    assert_eq!(run.exit(), 0);
}

/// FX-CAP-MEAS-01 (§8.6): cement-as-clinker, annual-as-rate and short-as-metric refuse 166, 171 and 162.
#[test]
fn fx_cap_meas_01_refuses_each_confusion() {
    let cases = units_gate::planted();
    for (id, code) in [("PE-CAP-02", 166), ("PE-CAP-03", 171), ("PE-CAP-04", 162)] {
        let c = cases.iter().find(|c| c.id == id).unwrap();
        assert_eq!((c.run)().unwrap_err().code.number(), code, "{id}");
    }
}

#[test]
fn bridge_registry_disagreement_is_named() {
    let text = bridges_toml();
    assert_eq!(units_gate::bridge_disagreements(&text).unwrap(), Vec::<String>::new());
    let flipped = text.replacen("usable = false", "usable = true", 1);
    assert_ne!(flipped, text);
    let d = units_gate::bridge_disagreements(&flipped).unwrap();
    assert_eq!(d.len(), 1);
    assert!(d[0].starts_with("subpart-h-st-t: registries/bridges.toml has "), "{}", d[0]);
    let extra = format!("{text}\n[[bridge]]\nid = \"made-up\"\nfrom = \"a\"\nto = \"b\"\nmethod = \"exact\"\nevidence = \"none\"\nusable = true\n");
    assert_eq!(units_gate::bridge_disagreements(&extra).unwrap(), vec!["made-up is in registries/bridges.toml and not in BRIDGES".to_owned()]);
    let dropped = text.replacen("[[bridge]]\nid = \"exact-t-st\"", "[[ghost]]\nid = \"exact-t-st\"", 1);
    assert!(units_gate::bridge_disagreements(&dropped).unwrap_err().contains("unknown table [[ghost]]"));
}

#[test]
fn e2e_gate_unit_01_positive_and_planted_negative() {
    let text = bridges_toml();
    let planted = text.replacen("id = \"mass-ssd-dry\"", "id = \"mass-ssd-dry-renamed\"", 1);
    assert_ne!(planted, text);
    let pos = units_gate::check_units(&text, &kill_rows(), 11, 2_000).unwrap();
    let neg = units_gate::check_units(&planted, &kill_rows(), 11, 2_000).unwrap();
    assert!(pos.violations.is_empty(), "{:?}", pos.violations);
    let d: Vec<&str> = neg.violations.iter().map(|v| v.detail.as_str()).collect();
    assert_eq!(
        d,
        [
            "mass-ssd-dry is in BRIDGES and not in registries/bridges.toml",
            "mass-ssd-dry-renamed is in registries/bridges.toml and not in BRIDGES"
        ]
    );
    assert!(neg.violations.iter().all(|v| (v.code, v.name, v.exit) == ("GATE-UNIT-01", "BridgeRegistryDisagreement", 8)));
    let inputs = vec![("repo:registries/bridges.toml".to_owned(), text.into_bytes())];
    let dir = out_dir("gate-unit-01");
    let pair = run_pair(&dir, &spec("GATE-UNIT-01"), |r| feed(r, &inputs, &pos), |r| feed(r, &inputs, &neg))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_records(&pair.positive.record_path, &pair.positive.log_path);
    assert_records(&pair.negative.record_path, &pair.negative.log_path);
}

#[test]
fn feature_attributes_are_found_in_every_spelling_and_only_there() {
    let text = "//! #![feature(never_type)] in a doc comment is prose\n\
#![forbid(unsafe_code)]\n\
#![feature(never_type)]\n\
  #! [ feature ( let_chains ) ]\n\
#![cfg_attr(docsrs, feature(doc_cfg))]\n\
#[cfg(feature = \"x\")]\n\
let s = \"#![feature(\";\n";
    let found: Vec<usize> = stable::feature_attributes(text).into_iter().map(|(n, _)| n).collect();
    assert_eq!(found, [3, 4, 5]);
}

fn core_sources() -> Vec<(String, String)> {
    source_files(&root().join("crates/fconc-core"))
        .into_iter()
        .map(|p| (p.strip_prefix(root()).unwrap().display().to_string(), std::fs::read_to_string(&p).unwrap()))
        .collect()
}

#[test]
fn check_stable_names_each_defect() {
    let tc = std::fs::read_to_string(root().join("rust-toolchain.toml")).unwrap();
    let pin = fconc_core::det::ToolchainPin::current();
    let files = core_sources();
    let clean = stable::check_stable(&tc, &pin, &files).unwrap();
    assert!(clean.violations.is_empty(), "{:?}", clean.violations);
    let floating = tc.replace("channel = \"1.95.0\"", "channel = \"stable\"");
    assert_ne!(floating, tc);
    let v = stable::check_stable(&floating, &pin, &files).unwrap().violations;
    assert_eq!(v.iter().map(|v| (v.code, v.name, v.exit)).collect::<Vec<_>>(), [("GATE-MAIN-STABLE-01", "ToolchainNotPinned", 8)]);
    let nightly = fconc_core::det::ToolchainPin { channel: fconc_core::det::ToolchainChannel::Nightly, ..pin.clone() };
    let v = stable::check_stable(&tc, &nightly, &files).unwrap().violations;
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].name, "BuiltOffPin");
    assert!(v[0].detail.contains("Nightly"), "{}", v[0].detail);
}

#[test]
fn e2e_gate_main_stable_01_positive_and_planted_negative() {
    let tc = std::fs::read_to_string(root().join("rust-toolchain.toml")).unwrap();
    let pin = fconc_core::det::ToolchainPin::current();
    let files = core_sources();
    let mut planted = files.clone();
    let lib = planted.iter_mut().find(|(p, _)| p == "crates/fconc-core/src/lib.rs").unwrap();
    lib.1 = format!("#![feature(never_type)]\n{}", lib.1);
    let pos = stable::check_stable(&tc, &pin, &files).unwrap();
    let neg = stable::check_stable(&tc, &pin, &planted).unwrap();
    assert!(pos.violations.is_empty(), "{:?}", pos.violations);
    assert_eq!(neg.violations.len(), 1);
    assert_eq!((neg.violations[0].code, neg.violations[0].exit), ("FCONC-REF-515", 8));
    assert_eq!(neg.violations[0].detail, "crates/fconc-core/src/lib.rs:1: #![feature(never_type)]");
    let inputs = vec![("repo:rust-toolchain.toml".to_owned(), tc.into_bytes())];
    let dir = out_dir("gate-main-stable-01");
    let pair = run_pair(&dir, &spec("GATE-MAIN-STABLE-01"), |r| feed(r, &inputs, &pos), |r| feed(r, &inputs, &neg))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_records(&pair.positive.record_path, &pair.positive.log_path);
    assert_records(&pair.negative.record_path, &pair.negative.log_path);
}

#[test]
fn kills_registry_is_strict() {
    let text = std::fs::read_to_string(root().join(kills::KILLS_TOML)).unwrap();
    let rows = kills::parse_kills(&text).unwrap();
    let k = rows.iter().find(|k| k.id == "KILL-UNIT-1").unwrap();
    assert_eq!((k.class.as_str(), k.reads.as_str(), k.residual_exit.as_str()), ("NoMaterialBenefitAtPrecision", "GATE-UNIT-01", "default"));
    assert_eq!(k.fallback_gates, ["GATE-UNIT-01"]);
    for (from, to, why) in [
        ("class = \"NoMaterialBenefitAtPrecision\"", "class = \"InsufficientEvidence\"", "never a kill class"),
        ("class = \"NoMaterialBenefitAtPrecision\"", "class = \"Bad\"", "not an IR-21 FailureClass"),
        ("fallback_gates = [\"GATE-UNIT-01\"]", "fallback_gates = []", "names no gate"),
        ("ie_only = false", "ie_only = \"no\"", "without boolean `ie_only`"),
        ("ie_only = false", "ie_only = true", "cannot be in force"),
        ("\n[[kill]]\n", "\n[[killz]]\n", "unknown table"),
    ] {
        let bad = text.replacen(from, to, 1);
        assert_ne!(bad, text, "{why}");
        let e = kills::parse_kills(&bad).unwrap_err();
        assert!(e.contains(why), "{why}: {e}");
    }
    let unbounded = text.lines().map(|l| if l.starts_with("bound = ") { "bound = \" \"" } else { l }).collect::<Vec<_>>().join("\n");
    assert!(kills::parse_kills(&unbounded).unwrap_err().contains("needs a registered bound"));
    let mute = text.lines().map(|l| if l.starts_with("in_force = ") { "in_force = \" \"" } else { l }).collect::<Vec<_>>().join("\n");
    assert!(kills::parse_kills(&mute).unwrap_err().contains("must say when and why"));
    let twice = format!("{text}\n{}", &text[text.find("\n[[kill]]\n").unwrap() + 1..]);
    assert!(kills::parse_kills(&twice).unwrap_err().contains("KILL-UNIT-1 listed twice"));
}

/// KILL-UNIT-1 no-trip and trip (§8.11; the bead's trip and no-trip tests).
#[test]
fn kill_unit_1_trips_only_at_zero_extra_catches() {
    let rows = untried_kills();
    let row = rows.iter().find(|k| k.id == "KILL-UNIT-1").unwrap();
    let (fired, text) = units_gate::kill_unit_1(row, 59, 58, 59, true);
    assert!(!fired, "one extra catch is just inside the threshold");
    assert!(text.starts_with("not fired: extra catches 1 of 59;"), "{text}");
    let (fired, text) = units_gate::kill_unit_1(row, 59, 59, 59, true);
    assert!(fired);
    for part in [
        "fired: NoMaterialBenefitAtPrecision (0 extra catches in 59 bounds",
        "quarantine: only the claim 'compile-time basis safety'; runtime basis checks stay;",
        "fallback gates GATE-UNIT-01: green; residual exit default: holds;",
        "reentry: a new versioned planted-error corpus",
    ] {
        assert!(text.contains(part), "{part}\n{text}");
    }
    let (_, text) = units_gate::kill_unit_1(row, 59, 59, 59, false);
    assert!(text.contains("fallback gates GATE-UNIT-01: not green; residual exit default: does not hold;"), "{text}");
}

/// The registry says that KILL-UNIT-1 is in force, since the basis was never made a type. The gate's record must say so
/// however many errors the run-time check, which is the fallback, catches.
#[test]
fn kill_unit_1_is_in_force_while_the_basis_is_no_type() {
    let run = units_gate::check_units(&bridges_toml(), &kill_rows(), 7, 200).unwrap();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let get = |name: &str| run.arith.iter().find(|(n, _)| n == name).map(|(_, t)| t.clone()).unwrap();
    let text = get("KILL-UNIT-1 disposition");
    assert!(text.starts_with("in force since 2026-12-24, without a trial: Quantity<D, B>"), "{text}");
    for part in ["quarantine: only the claim 'compile-time basis safety'", "GATE-UNIT-01: green; residual exit default: holds;"] {
        assert!(text.contains(part), "{part}\n{text}");
    }
    assert!(!text.contains("not fired") && !text.contains("NoMaterialBenefitAtPrecision"), "{text}");
    assert!(get("KILL-UNIT-1 trigger").contains("basis checks at run time catch 59;"));
}

/// A trip fixture through the whole gate: a corpus whose every error is dimensional fires the kill and keeps the
/// gate green, so the default residual exit holds. A missing kill row fails the gate.
#[test]
fn e2e_kill_unit_1_trip_fixture_through_the_gate() {
    use fconc_core::units::unit;
    let dim = |id, run| units_gate::Planted { id, family: "dimension", expect: 160, run };
    let corpus = vec![
        dim("TRIP-DIM-01", || unit("kg", "volume").map(|_| ())),
        dim("TRIP-DIM-02", || unit("yd3", "mass").map(|_| ())),
        dim("TRIP-DIM-03", || unit("kWh", "mass").map(|_| ())),
    ];
    let run = units_gate::check_corpus(&bridges_toml(), &untried_kills(), &corpus, &units_gate::controls(), 5, 200).unwrap();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let get = |name: &str| run.arith.iter().find(|(n, _)| n == name).map(|(_, t)| t.clone()).unwrap();
    assert_eq!(get("KILL-UNIT-1 trigger"), "plain dimensional units catch 3 of 3; basis checks at run time catch 3; extra catches 0; trigger (0 extra) met");
    assert!(get("KILL-UNIT-1 disposition").starts_with("fired: NoMaterialBenefitAtPrecision"));
    assert!(get("KILL-UNIT-1 disposition").contains("residual exit default: holds"));
    let none = units_gate::check_units(&bridges_toml(), &[], 5, 200).unwrap();
    assert_eq!(none.violations.iter().map(|v| v.name).collect::<Vec<_>>(), ["KillRowMissing"]);
}

/// GATE-QUAL-FCR-01 compares, not rubber-stamps: a planted wrong known answer, a planted wrong branch and a
/// printed row moved past one step each fail with their own name.
#[test]
fn gate_qual_fcr_01_passes_and_planted_errors_are_named() {
    let cases = acceptance_gate::fcr_cases();
    let run = acceptance_gate::check_fcr(&cases, &acceptance_gate::SNELL_PRINTED);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let mut bad = cases.clone();
    bad[0].fcr = (455_209, 100);
    bad[11].branch = fconc_core::acceptance::FcrBranch::ThreeTestAverage;
    let mut printed = acceptance_gate::SNELL_PRINTED;
    printed[3].1 = 5_030;
    let neg = acceptance_gate::check_fcr(&bad, &printed);
    let got: Vec<(&str, String)> = neg.violations.iter().map(|v| (v.name, v.detail.clone())).collect();
    assert_eq!(got.len(), 3, "{got:?}");
    assert_eq!(got[0], ("KnownAnswerMismatch", "E242-S412: f′cr 4552.08 (ThreeTestAverage), expected 4552.09 (ThreeTestAverage)".to_owned()));
    assert_eq!(got[1], ("KnownAnswerMismatch", "HIGH-S700: f′cr 7031 (IndividualTest), expected 7031 (ThreeTestAverage)".to_owned()));
    assert_eq!(got[2], ("PrintedRowMismatch", "Snell s 650: formula 5014.5 vs printed 5030".to_owned()));
    assert!(neg.violations.iter().all(|v| v.code == "GATE-QUAL-FCR-01" && v.exit == 8));
    record_pair("GATE-QUAL-FCR-01", "gate-qual-fcr-01", &["crates/fconc-core/src/acceptance/fcr.rs"], &run, &neg);
}

/// Writes a positive and a planted-negative record through the gate harness and verifies both re-derive.
fn record_pair(gate: &str, name: &str, sources: &[&str], pos: &CheckRun, neg: &CheckRun) {
    let inputs: Vec<(String, Vec<u8>)> =
        sources.iter().map(|p| (format!("repo:{p}"), std::fs::read(root().join(p)).unwrap())).collect();
    let pair = run_pair(&out_dir(name), &spec(gate), |r| feed(r, &inputs, pos), |r| feed(r, &inputs, neg))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_records(&pair.positive.record_path, &pair.positive.log_path);
    assert_records(&pair.negative.record_path, &pair.negative.log_path);
}

/// The FX-QC-SDINT-01 kernel agrees with SciPy 1.18.1 (chi2.ppf, norm.cdf) far below the stated places.
#[test]
fn sdint_kernel_matches_scipy_reference_values() {
    use fconc_core::acceptance::stats;
    let close = |a: f64, b: f64, tol: f64| assert!((a - b).abs() < tol, "{a} vs {b}");
    close(stats::chi2_quantile(0.05, 29.0), 17.708_366_182_824_58, 1e-9);
    close(stats::chi2_quantile(0.95, 29.0), 42.556_967_804_292_66, 1e-9);
    let (lo, hi) = stats::sigma_given_s(512.0, 30, 0.90);
    close(lo, 422.652_674_541_926_3, 1e-8);
    close(hi, 655.208_786_743_964_5, 1e-8);
    let (lo, hi) = stats::s_given_sigma(512.0, 30, 0.90);
    close(lo, 400.092_314_547_115_3, 1e-8);
    close(hi, 620.235_043_547_549_7, 1e-8);
    close(100.0 * stats::normal_cdf(-1.34), 9.012_267_246_445_244, 1e-10);
    close(100.0 * stats::normal_cdf(-692.96 / 512.0), 8.795_795_208_446_4, 1e-10);
    close(stats::normal_cdf(0.0), 0.5, 1e-15);
    close(stats::normal_cdf(1.34) + stats::normal_cdf(-1.34), 1.0, 1e-15);
    assert!(stats::chi2_quantile(1.0, 29.0).is_nan());
    use fconc_core::units::exact::Rational as Exact;
    let hi = stats::quantize(620.235_043_547_549_7, 2, "sdint:hi").unwrap();
    assert_eq!(hi.output, 62_024);
    hi.verify().unwrap();
    let half = stats::quantize(0.125, 2, "sdint:half").unwrap();
    assert_eq!((half.output, half.residual), (12, Exact::new(-1, 2).unwrap()), "12.5 rounds half-even to 12");
    let neg = stats::quantize(-0.125, 2, "sdint:half").unwrap();
    assert_eq!((neg.output, neg.residual), (-12, Exact::new(1, 2).unwrap()), "sign-symmetric");
    // 0.1 is 3602879701896397/2^55 exactly; its receipt keeps that residual rather than an f64 product's.
    let tenth = stats::quantize(0.1, 1, "sdint:tenth").unwrap();
    assert_eq!(tenth.output, 1);
    assert_eq!(tenth.residual, Exact::new(1, 1).unwrap().checked_sub(Exact::new(36_028_797_018_963_970, 36_028_797_018_963_968).unwrap()).unwrap());
    for (x, places, cause, code) in [(f64::NAN, 2, "c", 172), (1.0, 19, "c", 172), (1e-300, 2, "c", 172), (1.5, 0, " ", 173)] {
        assert_eq!(stats::quantize(x, places, cause).unwrap_err().refusal_code().number(), code, "{x} {places} {cause:?}");
    }
}

/// GATE-QUAL-CRIT-01 compares: a series whose expected trigger is planted wrong is named.
#[test]
fn gate_qual_crit_01_passes_and_a_planted_expectation_is_named() {
    let cases = acceptance_gate::series_cases();
    let run = acceptance_gate::check_criterion(&cases);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let mut bad = cases.clone();
    bad[0].expect = vec![(2, "IndividualTestDeficiency")];
    let neg = acceptance_gate::check_criterion(&bad);
    let got: Vec<(&str, &str)> = neg.violations.iter().map(|v| (v.code, v.name)).collect();
    assert_eq!(got, [("GATE-QUAL-CRIT-01", "CriterionFixtureFailed")]);
    assert!(neg.violations[0].detail.starts_with("BOUNDARY-500-EXACT: triggers [], expected [(2, \"IndividualTestDeficiency\")]"), "{}", neg.violations[0].detail);
    record_pair("GATE-QUAL-CRIT-01", "gate-qual-crit-01", &["crates/fconc-core/src/acceptance/protocol.rs"], &run, &neg);
}

/// GATE-QC-LB-01 (M0) compares: a planted wrong skip refusal and a planted wrong episode size are each named.
#[test]
fn gate_qc_lb_01_passes_and_planted_expectations_are_named() {
    let run = acceptance_gate::check_obligations(&acceptance_gate::LB_PLAN);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let ids: Vec<&str> = run.steps.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(ids, ["FX-QC-BRANCH-01", "FX-QC-BRANCH-02", "FX-QC-BRANCH-03", "FX-QC-BRANCH-04"]);
    let planted = acceptance_gate::LbExpect { skip: 117, episode_tests: 4, ..acceptance_gate::LB_PLAN };
    let neg = acceptance_gate::check_obligations(&planted);
    let got: Vec<&str> = neg.violations.iter().map(|v| v.detail.as_str()).collect();
    assert_eq!(got, [
        "FX-QC-BRANCH-02: skip Some(116), bare resolve Some(871); expected 117 and 871",
        "FX-QC-BRANCH-04: 3 windows -> 1 episodes of [5] tests; expected 3 windows -> 1 episode of 4 tests",
    ]);
    assert!(neg.violations.iter().all(|v| v.code == "GATE-QC-LB-01" && v.name == "BranchFixtureFailed" && v.exit == 8));
    record_pair("GATE-QC-LB-01", "gate-qc-lb-01", &["crates/fconc-core/src/acceptance/obligation.rs"], &run, &neg);
}

/// GATE-TZ-01 compares, not rubber-stamps: an operating day planted with the wrong length and an HOS day planted
/// with the wrong daylight flag are each named, at both sites.
#[test]
fn gate_tz_01_passes_and_planted_day_errors_are_named() {
    use xtask::tz_gate;
    let days = tz_gate::day_cases();
    let run = tz_gate::check_tz(&days);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let mut bad = days.clone();
    bad[0].hours = 24;
    bad[4].dst = (false, false);
    let neg = tz_gate::check_tz(&bad);
    let got: Vec<&str> = neg.violations.iter().map(|v| v.detail.split(':').next().unwrap()).collect();
    assert_eq!(got, [
        "days America/Chicago OPERATING-DAY-SPRING",
        "days America/Chicago HOS-DAY-FALL",
        "days America/Denver OPERATING-DAY-SPRING",
        "days America/Denver HOS-DAY-FALL",
    ]);
    assert!(neg.violations.iter().all(|v| v.code == "GATE-TZ-01" && v.name == "CivilTimeFixtureFailed" && v.exit == 8));
    record_pair("GATE-TZ-01", "gate-tz-01", &["crates/fconc-core/src/time.rs"], &run, &neg);
}

/// The gate's independent oracle is right on its own: known weekdays and day counts, and the US rule dates.
#[test]
fn tz_oracle_known_answers() {
    use xtask::tz_gate::{at, walk_days};
    assert_eq!(walk_days(1970, 1, 1), 0);
    assert_eq!(walk_days(2000, 3, 1), 11_017);
    assert_eq!(walk_days(2026, 11, 30), 20_787);
    assert_eq!(at(2026, 3, 8, 2, 0, -21_600).micros(), 1_772_956_800_000_000, "2026-03-08T08:00Z");
    assert_eq!(at(2026, 11, 1, 2, 0, -18_000).micros(), 1_793_516_400_000_000, "2026-11-01T07:00Z");
}

/// GATE-QTY-EXACT-01 compares: in a ledger source, a planted silent `.round()` and an `f64` are each named, while
/// the same words in a comment, a `#[cfg(test)]` module or a `tests/` file are not; the known answers and 2,000
/// chains pass.
#[test]
fn gate_qty_exact_01_passes_and_planted_rounding_is_named() {
    use xtask::qty_gate;
    let clean = vec![("crates/fconc-ledger/src/journal.rs".to_owned(), "pub fn total(a: i128, b: i128) -> i128 {\n    a + b\n}\n".to_owned())];
    let run = qty_gate::check_qty(2_000, &clean);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let ledger = "// a comment may say x.round() and f64\npub fn total(x: f64) -> i128 {\n    x.round() as i128\n}\n#[cfg(test)]\nmod tests {\n    fn t() -> f64 { 1.5f64.floor() }\n}\n";
    let planted = vec![
        ("crates/fconc-ledger/src/journal.rs".to_owned(), ledger.to_owned()),
        ("crates/fconc-ledger/tests/replay.rs".to_owned(), "fn t(x: f64) -> f64 { x.round() }\n".to_owned()),
    ];
    let neg = qty_gate::check_qty(2_000, &planted);
    let got: Vec<(&str, &str)> = neg.violations.iter().map(|v| (v.name, v.detail.as_str())).collect();
    assert_eq!(got, [
        ("FloatOutsideKernel", "crates/fconc-ledger/src/journal.rs:2: floating point outside a registered kernel (INV-UNIT-2)"),
        ("UnreceiptedRounding", "crates/fconc-ledger/src/journal.rs:3: `.round()` rounds without a QuantizationEvent (173; INV-UNIT-2)"),
    ]);
    assert!(neg.violations.iter().all(|v| v.code == "GATE-QTY-EXACT-01" && v.exit == 8));
    record_pair("GATE-QTY-EXACT-01", "gate-qty-exact-01", &["crates/fconc-core/src/units/exact.rs"], &run, &neg);
}

/// GATE-OT-01 (a) and (c) compare: the registry rows pass; planted rows are named. An L2 reach through an incumbent
/// conduit breaks INV-OT-1, the registry's "None" reach fails closed the same way, a Real world and a compiled route
/// without a row are reachable Real handlers, and a conduit that differs from its action class is an invalid row.
#[test]
fn gate_ot_01_verbs_pass_and_planted_rows_are_named() {
    use xtask::ot_gate;
    let classes = "[[action_class]]\nname = \"read\"\nworlds = [\"Sim\"]\nconduit = \"None\"\n";
    let row = |name: &str, worlds: &str, conduit: &str, reach: &str| {
        format!("[[verb]]\nname = \"{name}\"\naction_class = \"read\"\nworlds = [{worlds}]\nconduit = \"{conduit}\"\not_reach_min_verified = \"{reach}\"\n")
    };
    let good = row("a", "\"Sim\"", "None", "None") + &row("b", "\"Sim\"", "None", "NoReach");
    let run = ot_gate::check_ot_verbs(&good, classes, &["a", "b"]).unwrap();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let bad = good
        + &row("c", "\"Sim\"", "Incumbent:batch_panel", "L2Supervisory")
        + &row("d", "\"Sim\"", "FaDraft", "None")
        + &row("e", "\"Sim\", \"Real\"", "None", "NoReach")
        + &row("f", "\"Sim\"", "Human:qc_manager", "L4Business");
    let neg = ot_gate::check_ot_verbs(&bad, classes, &["a", "b", "g"]).unwrap();
    let got: Vec<(&str, &str)> = neg.violations.iter().map(|v| (v.name, v.detail.as_str())).collect();
    assert_eq!(got, [
        ("ReachConduitViolation", "verb c: reach L2Supervisory with conduit Incumbent:batch_panel (INV-OT-1 allows only None or Human)"),
        ("OtRegistryRowInvalid", "verb c: conduit Incumbent:batch_panel differs from action class read's None"),
        ("ReachConduitViolation", "verb d: reach None with conduit FaDraft (INV-OT-1 allows only None or Human)"),
        ("OtRegistryRowInvalid", "verb d: conduit FaDraft differs from action class read's None"),
        ("RealHandlerReachable", "verb e lists the Real world"),
        ("OtRegistryRowInvalid", "verb e: world Real is not among action class read's worlds"),
        ("OtRegistryRowInvalid", "verb f: conduit Human:qc_manager differs from action class read's None"),
        ("RealHandlerReachable", "compiled route \"g\" has no registry row, so its worlds are undeclared"),
    ]);
    assert!(neg.violations.iter().all(|v| v.code == "GATE-OT-01" && v.exit == 8));
    record_pair("GATE-OT-01", "gate-ot-01-verbs", &["registries/verbs.toml", "registries/action_classes.toml"], &run, &neg);
}

/// GATE-OT-01 (b) and the static egress scan compare: a lock file of workspace crates passes; planted OT packages
/// are named whatever their separators, and a network API in production code is named while the same text in a
/// comment, a `#[cfg(test)]` module or a `tests/` file is not.
#[test]
fn gate_ot_01_crates_pass_and_planted_packages_are_named() {
    use xtask::ot_gate;
    let lock = "version = 4\n\n[[package]]\nname = \"fconc-core\"\nversion = \"0.0.1\"\n";
    assert_eq!(ot_gate::lock_packages(lock), ["fconc-core"]);
    let src = vec![("crates/fconc-core/src/lib.rs".to_owned(), "pub fn f() {}\n".to_owned())];
    let run = ot_gate::check_ot_crates(lock, &src);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let planted_lock = format!(
        "{lock}\n[[package]]\nname = \"tokio-modbus\"\nversion = \"0.16.0\"\n\n[[package]]\nname = \"Opc_Ua\"\nversion = \"0.13.0\"\n\n[metadata]\nname = \"bacnet-ignored\"\n"
    );
    let planted_src = vec![
        ("crates/fconc-ledger/src/sync.rs".to_owned(), "// std::net is mentioned here\nuse std::net::TcpStream;\n#[cfg(test)]\nmod t { use std::net::UdpSocket; }\n".to_owned()),
        ("crates/fconc-ledger/tests/net.rs".to_owned(), "use std::net::TcpListener;\n".to_owned()),
    ];
    let neg = ot_gate::check_ot_crates(&planted_lock, &planted_src);
    let got: Vec<(&str, &str)> = neg.violations.iter().map(|v| (v.name, v.detail.as_str())).collect();
    assert_eq!(got, [
        ("OtCrateInClosure", "Cargo.lock: package tokio-modbus carries the OT protocol name modbus (INV-OT-2)"),
        ("OtCrateInClosure", "Cargo.lock: package Opc_Ua carries the OT protocol name opcua (INV-OT-2)"),
        ("NetworkApiInSource", "crates/fconc-ledger/src/sync.rs:2: `std::net` (a network API in production code)"),
    ]);
    record_pair("GATE-OT-01", "gate-ot-01-crates", &["Cargo.lock"], &run, &neg);

    // The local-socket exception covers the three sealer files and doctor, by name, and Unix sockets only.
    let socket = |path: &str, line: &str| {
        let run = ot_gate::check_ot_crates(lock, &[(path.to_owned(), format!("{line}\n"))]);
        run.violations.into_iter().map(|v| v.detail).collect::<Vec<_>>()
    };
    let unix = "use std::os::unix::net::UnixStream;";
    for named in ot_gate::LOCAL_IPC_FILES {
        assert!(socket(named, unix).is_empty(), "{named}");
        assert_eq!(socket(named, "use std::net::TcpStream;"), [format!("{named}:1: `std::net` (a network API in production code)")]);
    }
    for other in ["crates/fconc-sealer/src/lib.rs", "crates/fconc-core/src/ipc.rs", "crates/fconc-cli/src/app/gym.rs"] {
        assert_eq!(socket(other, unix), [format!("{other}:1: `UnixStream` (a network API in production code)")]);
    }
}

/// GATE-OT-01 (c): a command that opens a network socket, one that ends otherwise than its row allows, a sandbox that
/// lets a socket through and a run of nothing are each named. On Linux the sandbox itself is tried here; the gate's own
/// command then runs every example of the registry in it.
#[test]
fn gate_ot_01_egress_names_a_command_that_opens_a_socket() {
    use xtask::ot_gate::{ENDED_BY_FILTER, Ended, Ran, SANDBOX, check_ot_egress, try_sandbox};
    let ran = |what: &str, ended: Ended| Ran {
        what: what.to_owned(),
        expected: vec![Ended::Exit(0), Ended::Exit(4)],
        ended,
        said: String::new(),
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let trials = if cfg!(target_os = "linux") {
        try_sandbox(root).unwrap()
    } else {
        vec![ran("a local socket", Ended::Exit(0))]
    };
    let run = check_ot_egress(&trials, &[ran("fconc a", Ended::Exit(0)), ran("fconc b", Ended::Exit(4))]);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let bad = [
        ran("fconc a", Ended::Exit(0)),
        ran("fconc calls home", Ended::Signal(ENDED_BY_FILTER)),
        ran("fconc cannot read this", Ended::Exit(2)),
        ran("fconc crashes", Ended::Signal(6)),
    ];
    let neg = check_ot_egress(&[ran("an internet socket", Ended::Exit(1))], &bad);
    let got: Vec<_> = neg.violations.iter().map(|v| (v.name, v.detail.split(':').next().unwrap())).collect();
    assert_eq!(got, [
        ("SandboxDoesNotHold", "an internet socket"),
        ("NetworkSocketOpened", "fconc calls home"),
        ("ExampleNotRun", "fconc cannot read this"),
        ("ExampleNotRun", "fconc crashes"),
    ]);
    assert_eq!(check_ot_egress(&trials, &[]).violations.len(), 1);
    assert_eq!(check_ot_egress(&[], &bad[..1]).violations.len(), 1);
    record_pair("GATE-OT-01", "gate-ot-01-egress", &[SANDBOX], &run, &neg);
}

/// A `cargo metadata` document for GATE-CORE-01 fixtures. Package ids are `name version`; `fconc-*` packages are
/// workspace members, `*_derive` packages are proc macros, and `libsqlite3-sys` has `links = "sqlite3"`. Each package
/// carries its resolved features. Edges are `(from, to, kind)` with kind `None`, `"build"` or `"dev"`.
fn metadata_doc(pkgs: &[(&str, &str, &[&str])], edges: &[(&str, &str, Option<&str>)]) -> String {
    use fconc_core::gaterec::json::Json;
    let id = |n: &str| pkgs.iter().find(|p| p.0 == n).map(|p| format!("{} {}", p.0, p.1)).unwrap();
    let crates_io = "registry+https://github.com/rust-lang/crates.io-index";
    let packages = pkgs
        .iter()
        .map(|(n, v, _)| {
            Json::obj(vec![
                ("id", Json::str(&format!("{n} {v}"))),
                ("name", Json::str(n)),
                ("version", Json::str(v)),
                ("source", if n.starts_with("fconc-") { Json::Null } else { Json::str(crates_io) }),
                ("links", if *n == "libsqlite3-sys" { Json::str("sqlite3") } else { Json::Null }),
                ("manifest_path", Json::str(&format!("/ws/{n}/Cargo.toml"))),
                ("rust_version", if *n == "newer-rust" { Json::str("1.99") } else { Json::Null }),
                (
                    "targets",
                    Json::Arr(vec![Json::obj(vec![(
                        "kind",
                        Json::Arr(vec![Json::str(if n.ends_with("_derive") { "proc-macro" } else { "lib" })]),
                    )])]),
                ),
            ])
        })
        .collect();
    let nodes = pkgs
        .iter()
        .map(|(n, _, features)| {
            let deps = edges
                .iter()
                .filter(|e| e.0 == *n)
                .map(|(_, to, kind)| {
                    let kind = match kind {
                        Some(k) => Json::str(k),
                        None => Json::Null,
                    };
                    Json::obj(vec![
                        ("pkg", Json::str(&id(to))),
                        ("dep_kinds", Json::Arr(vec![Json::obj(vec![("kind", kind)])])),
                    ])
                })
                .collect();
            Json::obj(vec![
                ("id", Json::str(&id(n))),
                ("deps", Json::Arr(deps)),
                ("features", Json::Arr(features.iter().map(|f| Json::str(f)).collect())),
            ])
        })
        .collect();
    let members = pkgs.iter().filter(|p| p.0.starts_with("fconc-")).map(|p| Json::str(&id(p.0))).collect();
    Json::obj(vec![
        ("packages", Json::Arr(packages)),
        ("workspace_members", Json::Arr(members)),
        ("resolve", Json::obj(vec![("nodes", Json::Arr(nodes))])),
    ])
    .encode()
}

/// GATE-CORE-01 compares. A serde closure reached only through fconc-wire, with one Production and one Test row per
/// package, passes. PX-SUB-01 plants under fconc-ledger a runtime (tokio, and mio under it) and a `links` crate with
/// a native build (libsqlite3-sys through cc): each refuses 514 in both closures, and each unreviewed package 525.
/// serde reached from fconc-core is off its row, and a dev dependency appears in the Test closure only. A row no
/// closure reaches, and an expired exception, refuse 525.
#[test]
fn gate_core_01_closure_equals_rows_and_px_sub_01_refuses() {
    use xtask::closure_gate::check_core_closure;
    const T: &str = "x86_64-unknown-linux-gnu";
    let row = |closure: &str, package: &str, checksum: &str, kind: &str, features: &str| {
        format!(
            "[[package]]\nclosure = \"{closure}\"\npackage = \"{package}\"\nversion = \"1.0.228\"\n\
             source = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{checksum}\"\n\
             kind = \"{kind}\"\nfeatures = [{features}]\ntargets = [\"all\"]\npurpose = \"FMT-ENV-1 encoding\"\n\
             reachable_from = [\"fconc-wire\"]\nlicence_spdx = \"MIT OR Apache-2.0\"\nlicence_sha256 = \"00\"\n\
             reviewer = \"fixture\"\nreviewed = \"2026-11-30\"\n\
             command = \"cargo metadata --locked --offline --filter-platform {T}\"\n"
        )
    };
    let mut registry = format!("schema_version = 1\ntargets = [\"{T}\"]\n");
    for closure in ["Production", "Test"] {
        registry += &row(closure, "serde", "aa", "Normal", "\"default\", \"std\"");
        registry += &row(closure, "serde_derive", "bb", "HostProcMacro", "");
    }
    let lock = "version = 4\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.228\"\nchecksum = \"aa\"\n\n\
                [[package]]\nname = \"serde_derive\"\nversion = \"1.0.228\"\nchecksum = \"bb\"\n";
    let pkgs: &[(&str, &str, &[&str])] = &[
        ("fconc-core", "0.0.1", &[]),
        ("fconc-wire", "0.0.1", &[]),
        ("fconc-ledger", "0.0.1", &[]),
        ("serde", "1.0.228", &["default", "std"]),
        ("serde_derive", "1.0.228", &[]),
        ("tokio", "1.48.0", &[]),
        ("mio", "1.1.0", &[]),
        ("rusqlite", "0.37.0", &[]),
        ("libsqlite3-sys", "0.35.0", &[]),
        ("cc", "1.2.0", &[]),
        ("proptest", "1.9.0", &[]),
    ];
    let base: Vec<(&str, &str, Option<&str>)> = vec![
        ("fconc-wire", "fconc-core", None),
        ("fconc-ledger", "fconc-core", None),
        ("fconc-wire", "serde", None),
        ("serde", "serde_derive", None),
    ];
    let cores = ["fconc-core", "fconc-wire", "fconc-ledger"].map(str::to_owned);
    let docs = |edges: &[(&str, &str, Option<&str>)]| vec![(T.to_owned(), metadata_doc(pkgs, edges))];
    let run = check_core_closure(&registry, lock, &cores, 0, &docs(&base)).unwrap();
    assert!(run.violations.is_empty(), "{:?}", run.violations);

    let mut px = base.clone();
    px.extend([
        ("fconc-ledger", "tokio", None),
        ("tokio", "mio", None),
        ("fconc-ledger", "rusqlite", None),
        ("rusqlite", "libsqlite3-sys", None),
        ("libsqlite3-sys", "cc", Some("build")),
        ("fconc-core", "serde", None),
        ("fconc-wire", "proptest", Some("dev")),
    ]);
    let neg = check_core_closure(&registry, lock, &cores, 0, &docs(&px)).unwrap();
    let has = |code: &str, detail: &str| neg.violations.iter().any(|v| v.code == code && v.detail == detail);
    let at = |closure: &str, core: &str, pkg: &str| format!("{T} {closure} closure of {core}: {pkg}");
    for c in ["Production", "Test"] {
        let ledger = |pkg: &str, why: &str| format!("{} {why}", at(c, "fconc-ledger", pkg));
        assert!(has("FCONC-REF-514", &ledger("tokio 1.48.0", "never admitted (tokio; INV-SUB-1)")), "{c}");
        assert!(has("FCONC-REF-514", &ledger("mio 1.1.0", "never admitted (mio; INV-SUB-1)")), "{c}");
        assert!(has("FCONC-REF-514", &ledger("libsqlite3-sys 0.35.0", "has a links key (sqlite3)")), "{c}");
        assert!(has("FCONC-REF-514", &ledger("libsqlite3-sys 0.35.0", "builds native code through cc")), "{c}");
        assert!(has("FCONC-REF-525", &ledger("tokio 1.48.0", "has no reviewed row")), "{c}");
        assert!(has("FCONC-REF-525", &ledger("cc 1.2.0", "has no reviewed row")), "{c}");
        let core_serde = format!("{} is off its row: reached from fconc-core (row [\"fconc-wire\"])", at(c, "fconc-core", "serde 1.0.228"));
        assert!(has("FCONC-REF-525", &core_serde), "{c}");
    }
    assert!(has("FCONC-REF-525", &format!("{} has no reviewed row", at("Test", "fconc-wire", "proptest 1.9.0"))));
    assert!(!neg.violations.iter().any(|v| v.detail.contains("Production closure of fconc-wire: proptest")));
    assert_eq!(neg.violations.iter().filter(|v| v.code == "FCONC-REF-514").count(), 8, "{:?}", neg.violations);
    assert!(neg.violations.iter().all(|v| v.exit == 8));

    let stale = registry.clone() + &row("Production", "itoa", "cc", "Normal", "");
    let details = |r: &xtask::CheckRun| r.violations.iter().map(|v| v.detail.clone()).collect::<Vec<_>>();
    let run2 = check_core_closure(&stale, lock, &cores, 0, &docs(&base)).unwrap();
    assert_eq!(details(&run2), ["row Production itoa 1.0.228 is in no core crate's closure on any registered target"]);
    let expiring = registry.replacen("command = ", "exception_expires = \"M0\"\ncommand = ", 1);
    assert!(check_core_closure(&expiring, lock, &cores, 0, &docs(&base)).unwrap().violations.is_empty());
    let run3 = check_core_closure(&expiring, lock, &cores, 1, &docs(&base)).unwrap();
    assert_eq!(details(&run3), [format!("{} is off its row: exception expired at M0", at("Production", "fconc-wire", "serde 1.0.228"))]);
    record_pair("GATE-CORE-01", "gate-core-01", &["registries/closure.toml", "Cargo.lock"], &run, &neg);
}

/// BD-011's boundaries on planted dependency graphs. An `fs-*` package anywhere under a crate refuses 518. A main crate
/// that reaches an ingest crate, a worker by its path, or a published worker refuses 522. Any crate that links the
/// sealer refuses 523. An ingest crate may use another, and the sealer may use the core.
#[test]
fn bd_011_planted_links_across_closures_are_refused() {
    use xtask::closure_gate::check_closure_boundaries;
    const T: &str = "x86_64-unknown-linux-gnu";
    let pkgs: &[(&str, &str, &[&str])] = &[
        ("fconc-core", "0.0.1", &[]),
        ("fconc-cli", "0.0.1", &[]),
        ("fconc-sealer", "0.0.1", &[]),
        ("fconc-mirror", "0.0.1", &[]),
        ("fconc-ingest", "0.0.1", &[]),
        ("fconc-fsim-worker", "0.1.0", &[]),
        ("worker-matdb", "0.1.0", &[]),
        ("harmless", "1.0.0", &[]),
        ("fs-conduction", "0.1.0", &[]),
    ];
    let base = [
        ("fconc-cli", "fconc-core", None),
        ("fconc-sealer", "fconc-core", None),
        ("fconc-mirror", "fconc-core", None),
        ("fconc-ingest", "fconc-mirror", None),
        ("fconc-cli", "harmless", None),
    ];
    let ingests = ["fconc-mirror", "fconc-ingest"].map(str::to_owned);
    let check = |planted: &[(&str, &str, Option<&str>)]| {
        let edges: Vec<_> = base.iter().chain(planted).copied().collect();
        // The worker stands in this repository and in a workspace of its own.
        let doc = metadata_doc(pkgs, &edges);
        let members = doc.replacen(",\"fconc-fsim-worker 0.1.0\"", "", 1);
        assert_ne!(doc, members, "the worker is no member");
        let run = check_closure_boundaries(&ingests, &[(T.to_owned(), members)]).unwrap();
        run.violations.iter().map(|v| (v.code, v.name, v.exit)).collect::<Vec<_>>()
    };
    let (simulator, crossing, sealer) = (
        ("FCONC-REF-518", "FrankenSimLinked", 8),
        ("FCONC-REF-522", "ClosureCrossing", 8),
        ("FCONC-REF-523", "SealerLinked", 8),
    );
    assert!(check(&[]).is_empty());
    assert_eq!(check(&[("fconc-cli", "fs-conduction", None)]), [simulator]);
    assert_eq!(check(&[("harmless", "fs-conduction", Some("build"))]), [simulator], "under a harmless package");
    for reached in ["fconc-mirror", "fconc-fsim-worker", "worker-matdb"] {
        assert_eq!(check(&[("fconc-cli", reached, None)]), [crossing], "{reached}");
    }
    assert_eq!(check(&[("fconc-cli", "fconc-sealer", None)]), [sealer]);
    assert_eq!(check(&[("fconc-ingest", "fconc-sealer", None)]), [sealer]);
    // A test may reach them: only what ships is held apart here.
    assert!(check(&[("fconc-cli", "fconc-sealer", Some("dev"))]).is_empty());
}

/// INT-AS-001 on planted dependency graphs: a second `asupersync` and another version refuse 510, a source other than
/// the registry 511, a banned feature 512, and a second crate that depends on it 513.
#[test]
fn int_as_001_planted_runtimes_are_refused() {
    use xtask::runtime_gate::{BANNED_FEATURES, CRATES_IO_SOURCE, DOCTOR, check_runtime_ids};
    let call = "pub fn doctor() {\n    fconc_runtime::doctor_probe();\n}\n";
    let files = [(DOCTOR.to_owned(), call.to_owned())];
    let check = |doc: String| {
        let run = check_runtime_ids(&[("x86_64-unknown-linux-gnu".to_owned(), doc)], &files).unwrap();
        run.violations.iter().map(|v| (v.code, v.name)).collect::<Vec<_>>()
    };
    let graph = |version: &str, features: &[&str], second_user: bool| {
        let pkgs: [(&str, &str, &[&str]); 3] =
            [("fconc-core", "0.0.1", &[]), ("fconc-runtime", "0.0.1", &[]), ("asupersync", version, features)];
        let mut edges = vec![("fconc-runtime", "asupersync", None)];
        if second_user {
            edges.push(("fconc-core", "asupersync", None));
        }
        metadata_doc(&pkgs, &edges)
    };
    let good = graph("0.7.0", &["proc-macros"], false);
    assert!(check(good.clone()).is_empty());
    assert_eq!(check(graph("0.7.1", &[], false)), [("FCONC-REF-510", "SecondRuntimeId")]);
    assert_eq!(check(graph("0.7.0", &[], true)), [("FCONC-REF-513", "CxOutsideRuntime")]);
    for banned in BANNED_FEATURES {
        assert_eq!(check(graph("0.7.0", &[banned], false)), [("FCONC-REF-512", "BannedRuntimeFeature")], "{banned}");
    }
    for source in ["git+https://example.org/asupersync?rev=1#1", ""] {
        let planted = good.replace(CRATES_IO_SOURCE, source);
        assert_ne!(planted, good);
        assert_eq!(check(planted), [("FCONC-REF-511", "RuntimeSourceNotRegistry")], "{source:?}");
    }
    // Two copies: the one that `fconc-runtime` uses, and another that nothing here may bring in.
    let one = r#"{"id":"asupersync 0.7.0","#;
    assert!(good.contains(one), "{good}");
    let copy = format!(
        r#"{{"id":"asupersync 0.7.0 (copy)","name":"asupersync","version":"0.7.0","source":"{CRATES_IO_SOURCE}"}},{one}"#
    );
    let twice = check(good.replacen(one, &copy, 1));
    assert!(twice.contains(&("FCONC-REF-510", "SecondRuntimeId")), "{twice:?}");
}

/// GATE-TICKET-LIMIT-01 compares. A conduct-shaped source whose limits come from input passes. Planted defaults are
/// each named: a `Default` derive, a public field, a `Default` impl, a constant term and a literal 90-minute limit.
/// The same text in a comment, a `#[cfg(test)]` module, a `tests.rs` module file or a `tests/` file is not counted.
#[test]
fn gate_ticket_limit_01_passes_and_planted_defaults_are_named() {
    use xtask::ticket_gate;
    let good = "#[derive(Clone, Copy, Debug)]\npub struct DischargeTerm {\n    source: TermSource,\n    limit_min: Option<u16>,\n}\n\
                pub fn f(o: &Opts) -> Result<DischargeTerm, E> {\n    DischargeTerm::new(source, edition, valid,\n        anchor, o.min, Some(o.revs))\n}\n";
    let run = ticket_gate::check_ticket_limit(&[("crates/fconc-core/src/conduct.rs".to_owned(), good.to_owned())]);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    // rustfmt ends a multi-line call with a comma. Such a call still has six arguments, and a literal in it still counts.
    let lines = |minutes: &str| {
        let call = format!("pub fn g(o: &Opts) -> Result<DischargeTerm, E> {{\n    DischargeTerm::new(\n        source,\n        edition,\n        valid,\n        anchor,\n        {minutes},\n        o.revs,\n    )\n}}\n");
        ticket_gate::scan(&[("crates/fconc-cli/src/app/load.rs".to_owned(), call)])
    };
    assert_eq!(lines("o.min"), (1, 1, vec![]));
    let literal = "crates/fconc-cli/src/app/load.rs:2: DischargeTerm::new with a literal minute limit `Some(90)`".to_owned();
    assert_eq!(lines("Some(90)"), (1, 1, vec![literal]));
    let bad = "// impl Default for DischargeTerm, in a comment\n#[derive(Clone, Default)]\npub struct DischargeTerm {\n    pub limit_min: Option<u16>,\n}\n\
               impl Default for DischargeTerm {\n    fn default() -> Self { DischargeTerm::new(TermSource::ProducerSet, e, v, a,\n        Some(90), None).unwrap() }\n}\n\
               pub const C94: DischargeTerm = x;\n#[cfg(test)]\nmod t { fn f() { DischargeTerm::new(s, e, v, a, Some(5), None); } }\n";
    let planted = vec![
        ("crates/fconc-core/src/conduct.rs".to_owned(), bad.to_owned()),
        ("crates/fconc-core/src/conduct/tests.rs".to_owned(), "fn t() { DischargeTerm::new(s, e, v, a, Some(60), Some(100)); }\n".to_owned()),
        ("crates/fconc-cli/tests/cli.rs".to_owned(), "fn t() { let _ = DischargeTerm::default(); }\n".to_owned()),
    ];
    let neg = ticket_gate::check_ticket_limit(&planted);
    let got: Vec<(&str, String)> = neg.violations.iter().map(|v| (v.name, v.detail.clone())).collect();
    let at = "crates/fconc-core/src/conduct.rs";
    let want: Vec<(&str, String)> = [
        format!("{at}:2: `#[derive(Clone, Default)]` derives Default for DischargeTerm"),
        format!("{at}:4: DischargeTerm field `pub limit_min: Option<u16>,` is public, so a struct literal can bypass new"),
        format!("{at}:6: `impl Default for DischargeTerm {{` gives DischargeTerm a default"),
        format!("{at}:10: a constant DischargeTerm"),
        format!("{at}:7: DischargeTerm::new with a literal minute limit `Some(90)`"),
    ]
    .into_iter()
    .map(|d| ("DefaultDischargeTerm", d))
    .collect();
    assert_eq!(got, want);
    assert!(neg.violations.iter().all(|v| v.code == "GATE-TICKET-LIMIT-01" && v.exit == 8));
    assert!(ticket_gate::known_answers().iter().all(|(_, o)| o.is_ok()), "{:?}", ticket_gate::known_answers());
    record_pair("GATE-TICKET-LIMIT-01", "gate-ticket-limit-01", &["crates/fconc-core/src/conduct.rs"], &run, &neg);
}

/// GATE-ATLAS-DAG-01 compares. The committed atlas passes. FX-ATLAS-DAG-01 is the pre-revision atlas, and each of
/// its six old edges refuses 535:
/// - an M0 sealer depending on the M1 world, gym and solve crates;
/// - an M0 ledger check needing the M1 projection (modelled as fconc-verify → fconc-projection);
/// - M1 matdb parity needing the M2 fsim worker;
/// - an M0 MCP wire edge (modelled as fconc-cli → fconc-mcp).
///
/// A row claiming a contract before its own milestone refuses, and so does a row with no maturity.
#[test]
fn gate_atlas_dag_01_passes_and_fx_atlas_dag_01_refuses_each_old_edge() {
    use xtask::atlas_gate::check_atlas_dag;
    let real = std::fs::read_to_string(root().join("registries/atlas.toml")).unwrap();
    let run = check_atlas_dag(&real).unwrap();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let row = |name: &str, layer: &str, m: &str, deps: &str, maturity: Option<&str>| {
        let maturity = maturity.map_or(String::new(), |x| format!("maturity = [{x}]\n"));
        format!("[[crate]]\nname = \"{name}\"\nlayer = \"{layer}\"\nmilestone = \"{m}\"\n{maturity}deps = [{deps}]\nexternal = []\n")
    };
    let rows = [
        row("fconc-core", "core", "M0", "", Some("\"M0:AP\"")),
        row("fconc-wire", "core", "M0", "\"fconc-core\"", Some("\"M0:AP\"")),
        row("fconc-ledger", "core", "M0", "\"fconc-core\"", Some("\"M0:AP\"")),
        row("fconc-materials", "core", "M0", "\"fconc-core\", \"M1:fconc-fsim-worker\"", Some("\"M0:AP\"")),
        row("fconc-solve", "core", "M1", "\"fconc-core\"", Some("\"M1:AP\"")),
        row("fconc-world", "core", "M1", "\"fconc-core\"", Some("\"M1:AP\"")),
        row("fconc-gym", "core", "M1", "\"fconc-core\"", Some("\"M1:AP\"")),
        row("fconc-sealer", "core", "M0", "\"fconc-ledger\", \"fconc-world\", \"fconc-gym\", \"fconc-solve\"", Some("\"M0:AP\"")),
        row("fconc-verify", "core", "M0", "\"fconc-ledger\", \"fconc-projection\"", Some("\"M0:IV\"")),
        row("fconc-projection", "shell", "M1", "\"fconc-ledger\"", Some("\"M1:AP\"")),
        row("fconc-cli", "shell", "M0", "\"fconc-wire\", \"fconc-mcp\"", Some("\"M0:AP\"")),
        row("fconc-fsim-worker", "dev", "M2", "", Some("\"M2:AP\"")),
        row("fconc-mcp", "shell", "M2", "\"fconc-wire\"", Some("\"M2:AP\"")),
    ];
    let old = format!("current_milestone = \"M0\"\n{}", rows.concat());
    let neg = check_atlas_dag(&old).unwrap();
    let got: Vec<&str> = neg.violations.iter().map(|v| v.detail.as_str()).collect();
    assert_eq!(got, [
        "fconc-materials -> fconc-fsim-worker opens at M1: fconc-fsim-worker has no contract there (first AP at M2)",
        "fconc-sealer -> fconc-world opens at M0: fconc-world has no contract there (first AP at M1)",
        "fconc-sealer -> fconc-gym opens at M0: fconc-gym has no contract there (first AP at M1)",
        "fconc-sealer -> fconc-solve opens at M0: fconc-solve has no contract there (first AP at M1)",
        "fconc-verify -> fconc-projection opens at M0: fconc-projection has no contract there (first AP at M1)",
        "fconc-cli -> fconc-mcp opens at M0: fconc-mcp has no contract there (first AP at M2)",
    ]);
    assert!(neg.violations.iter().all(|v| v.code == "FCONC-REF-535" && v.exit == 8));
    let early = format!(
        "current_milestone = \"M0\"\n{}{}",
        row("fconc-solve", "core", "M1", "", Some("\"M0:DI\", \"M1:AP\"")),
        row("fconc-world", "core", "M1", "\"fconc-solve\"", None)
    );
    let got: Vec<String> = check_atlas_dag(&early).unwrap().violations.into_iter().map(|v| v.detail).collect();
    assert_eq!(got, ["fconc-solve states DI at M0, before its row's M1", "fconc-world states no contract maturity"]);
    let disordered = format!("current_milestone = \"M0\"\n{}", row("x", "core", "M0", "", Some("\"M1:AP\", \"M0:DI\"")));
    assert_eq!(check_atlas_dag(&disordered).unwrap_err(), "atlas row x: maturity milestones are not ascending at \"M0:DI\"");
    record_pair("GATE-ATLAS-DAG-01", "gate-atlas-dag-01", &["registries/atlas.toml"], &run, &neg);
}

/// GATE-FA-02 compares. Every lock in the checkout passes. A planted lock with `fa`, `fa-bridge-client` and `FA_core`
/// refuses 500 three times, and the look-alikes `fastrand`, `fallible-iterator` and `fake` do not.
#[test]
fn gate_fa_02_locks_pass_and_planted_fa_packages_refuse() {
    use xtask::fa_gate::{check_fa_link, fc_locks};
    let found = fc_locks(&root());
    assert!(found.contains(&root().join("Cargo.lock")), "{found:?}");
    let locks: Vec<(String, String)> = found
        .iter()
        .map(|p| (p.strip_prefix(root()).unwrap().display().to_string(), std::fs::read_to_string(p).unwrap()))
        .collect();
    let run = check_fa_link(&locks);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let pkg = |n: &str| format!("[[package]]\nname = \"{n}\"\nversion = \"1.0.0\"\n\n");
    let planted = format!(
        "version = 4\n\n{}",
        ["fastrand", "fa", "fallible-iterator", "fa-bridge-client", "fake", "FA_core"].map(pkg).concat()
    );
    let neg = check_fa_link(&[("planted/Cargo.lock".to_owned(), planted)]);
    let why = "franken_accounting is reached only through the subprocess bridge";
    let want: Vec<String> =
        ["fa", "fa-bridge-client", "FA_core"].iter().map(|p| format!("planted/Cargo.lock: package {p}; {why}")).collect();
    assert_eq!(neg.violations.iter().map(|v| v.detail.clone()).collect::<Vec<_>>(), want);
    assert!(neg.violations.iter().all(|v| v.code == "FCONC-REF-500" && v.exit == 8));
    let none = check_fa_link(&[]);
    assert_eq!(none.violations.len(), 1);
    assert_eq!(none.violations[0].code, "GATE-FA-02");
    record_pair("GATE-FA-02", "gate-fa-02", &["Cargo.lock"], &run, &neg);
}

/// GATE-FLAGS-01 compares. The checkout holds the claim-limit names only at the noclaim site (once each) and in its
/// golden file, and two real envelopes refuse every one-flag variant with exit 8. Planted: a literal in another
/// file, a second literal at the site, a golden file reversed and one with a CRLF ending, a missing site, no
/// envelopes, a verifier that admits a set flag, and a verifier that refuses everything.
#[test]
fn gate_flags_01_scan_and_envelope_variants() {
    use fconc_core::gaterec::json::Json;
    use fconc_core::noclaim::NoClaimFlags;
    use xtask::flags_gate::{GOLDEN, NOCLAIM, check_flags, product_verify, sample_envelopes, scanned_files};
    let root = root();
    let files: Vec<(String, Vec<u8>)> = scanned_files(&root)
        .into_iter()
        .map(|p| (p.strip_prefix(&root).unwrap().display().to_string(), std::fs::read(&p).unwrap()))
        .collect();
    assert!(files.iter().any(|f| f.0 == NOCLAIM) && files.iter().any(|f| f.0 == GOLDEN));
    assert!(files.iter().any(|f| f.0 == "xtask/tests/gates.rs") && files.iter().all(|f| !f.0.contains("__pycache__")));
    let envelopes = sample_envelopes();
    let run = check_flags(&files, &envelopes, &product_verify);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert!(run.arith[1].1.contains("32/32 refused with exit 8"), "{:?}", run.arith);
    let names = |r: &CheckRun| r.violations.iter().map(|v| (v.name, v.detail.clone())).collect::<Vec<_>>();

    // A literal elsewhere, built at run time so this file holds none.
    let flag = NoClaimFlags::NAMES[1];
    let mut planted = files.clone();
    planted.push(("crates/fconc-wire/src/planted.rs".to_owned(), format!("let f = \"{flag}\";").into_bytes()));
    let neg = check_flags(&planted, &envelopes, &product_verify);
    assert_eq!(
        names(&neg),
        [(
            "FlagLiteralOutsideNoclaim",
            format!(
                "crates/fconc-wire/src/planted.rs: {flag} x1; the names are literals only in {NOCLAIM} and {GOLDEN}"
            )
        )]
    );

    let edit = |path: &str, f: &dyn Fn(&mut Vec<u8>)| {
        let mut v = files.clone();
        f(&mut v.iter_mut().find(|x| x.0 == path).unwrap().1);
        names(&check_flags(&v, &envelopes, &product_verify))
    };
    let twice = edit(NOCLAIM, &|b| b.extend(format!("// {flag}\n").bytes()));
    assert_eq!(
        twice,
        [(
            "NoclaimSiteChanged",
            format!("{NOCLAIM} holds {flag} 2 times; the single literal site holds each name once")
        )]
    );
    let reordered = edit(GOLDEN, &|b| *b = b.iter().rev().copied().collect());
    assert_eq!((reordered.len(), reordered[0].0), (1, "GoldenDiffers"));
    // One trailing newline is allowed; any other trailing byte is not.
    let crlf = edit(GOLDEN, &|b| {
        assert_eq!(b.pop(), Some(b'\n'));
        b.extend(b"\r\n");
    });
    assert_eq!((crlf.len(), crlf[0].0), (1, "GoldenDiffers"));
    let gone: Vec<_> = files.iter().filter(|f| f.0 != NOCLAIM).cloned().collect();
    assert_eq!(
        names(&check_flags(&gone, &envelopes, &product_verify)),
        [("NoclaimSiteChanged", format!("{NOCLAIM} is not among the scanned files"))]
    );
    assert_eq!(
        names(&check_flags(&files, &[], &product_verify)),
        [("EnvelopeUnreadable", "no envelopes were given, so no variant was checked".to_owned())]
    );

    // A verifier that only counts the flags admits every set flag: 8 per envelope.
    let counts = |j: &Json| match j {
        Json::Obj(f) if f.len() == NoClaimFlags::NAMES.len() => Ok(()),
        _ => Err(8),
    };
    let weak = check_flags(&files, &envelopes, &counts);
    assert_eq!(weak.violations.len(), 16, "{:?}", weak.violations);
    assert!(
        weak.violations.iter().all(|v| v.name == "BadEnvelopeAccepted" && v.detail.ends_with("set true: admitted"))
    );
    assert!(weak.arith[1].1.contains("16/32 refused with exit 8"), "{:?}", weak.arith);

    // A verifier that refuses everything refuses all 32 variants; it fails because it also refuses the encoder's flags.
    let refuse_all = |_: &Json| -> Result<(), u8> { Err(8) };
    let strict = check_flags(&files, &envelopes, &refuse_all);
    assert!(strict.arith[1].1.contains("32/32 refused with exit 8"), "{:?}", strict.arith);
    assert_eq!(strict.violations.iter().map(|v| v.name).collect::<Vec<_>>(), ["EncodedFlagsRefused"; 2]);
    record_pair("GATE-FLAGS-01", "gate-flags-01", &[NOCLAIM, GOLDEN], &run, &neg);
}

/// GATE-FCST-SIZE-01 (M0, simulated lanes) compares. The checkout's script, re-run from seed 1 at both alphas, keeps
/// every regime's fresh null rejections at most K_i, and its receipts agree with the gate's recomputation; the plan's
/// binomial derivation re-derives. Planted receipts name an oversized regime, a mislabelled shortfall, 152 time
/// units, a wrong band, a foreign script digest, a crashed run and a non-JSON receipt.
#[test]
fn gate_fcst_size_01_null_size_and_planted_receipts() {
    use fconc_core::gaterec::json::Json;
    use xtask::fsize_gate::{ALPHAS, SCRIPT, band, check_fcst_size, pass_probability, quote_floats, run_script};
    let root = root();
    let script = std::fs::read(root.join(SCRIPT)).unwrap();
    assert_eq!((band(10_000, 120), band(10_000, 40)), (111, 297));
    for (denom, k, p) in [(120, 111, 0.990_900), (40, 297, 0.990_959), (120, 110, 0.987_485), (40, 281, 0.867_62)] {
        assert!((pass_probability(10_000, denom, k) - p).abs() < 1e-5, "{denom} {k}");
    }
    assert_eq!(quote_floats(r#"{"a":1,"b":-0.5,"c":"x1.5","d":[2e-3,7]}"#), r#"{"a":1,"b":"-0.5","c":"x1.5","d":["2e-3",7]}"#);

    let runs: Vec<_> = ALPHAS.iter().map(|&d| (d, run_script(&root, d))).collect();
    let run = check_fcst_size(&script, "python3", &runs);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert!(run.arith[1].1.starts_with("12 regime-alpha pairs from seed 1"), "{:?}", run.arith);
    assert!(run.arith[0].1.contains("1/120: K = 111 (P = 0.9909;"), "{:?}", run.arith);

    let real = runs[0].1.as_ref().unwrap().1.clone();
    fn set(j: &mut Json, path: &[&str], v: Json) {
        let Json::Obj(pairs) = j else { panic!("not an object at {path:?}") };
        let slot = &mut pairs.iter_mut().find(|(k, _)| k == path[0]).unwrap().1;
        if path.len() == 1 { *slot = v } else { set(slot, &path[1..], v) }
    }
    let plant = |edits: &[(&[&str], Json)]| {
        let mut j = Json::parse(&quote_floats(real.trim())).unwrap();
        for (path, v) in edits {
            set(&mut j, path, v.clone());
        }
        j.encode()
    };
    let one = |code: i32, text: String| check_fcst_size(&script, "python3", &[(120, Ok((code, text)))]);
    let names = |r: &CheckRun| r.violations.iter().map(|v| (v.name, v.detail.clone())).collect::<Vec<_>>();

    let neg = one(4, plant(&[
        (&["regimes", "clustered_seasonal", "fresh_null_rejections"], Json::Int(112)),
        (&["fresh_null_within_band"], Json::Bool(false)),
    ]));
    assert_eq!(names(&neg), [(
        "OversizedUnderNull",
        "alpha 1/120 clustered_seasonal: 112 fresh null rejections in 10000 replications; K = 111".to_owned()
    )]);
    type Edits<'a> = &'a [(&'a [&'a str], Json)];
    let cases: [(Edits, &str); 4] = [
        (&[(&["regimes", "common_factor", "power_shortfall"], Json::Bool(false))], "common_factor: power_shortfall Some(false)"),
        (&[(&["small_t_fixture", "time_units"], Json::Int(152))], "FX-INF-SMALLT-01 reports Some(152) time units"),
        (&[(&["exact_binomial_max"], Json::Int(101))], "band Some(101); the exact binomial gives K = 111"),
        (&[(&["script_sha256"], Json::str("0000"))], "the receipt names script digest Some(\"0000\")"),
    ];
    for (edits, want) in cases {
        let got = names(&one(0, plant(edits)));
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, "ReceiptDisagrees");
        assert!(got[0].1.starts_with(&format!("alpha 1/120: {want}")), "{got:?}");
    }
    let exit4 = names(&one(4, real.clone()));
    assert_eq!(exit4, [("ReceiptDisagrees", "alpha 1/120: exit 4, but the counts say within band true".to_owned())]);
    let crashed = check_fcst_size(&script, "python3", &[(120, Err("exited Some(1): ZeroDivisionError".to_owned()))]);
    assert_eq!(names(&crashed), [("ScriptFailed", "alpha 1/120: exited Some(1): ZeroDivisionError".to_owned())]);
    assert_eq!(names(&one(0, "Traceback".to_owned()))[0].0, "ScriptFailed");
    record_pair("GATE-FCST-SIZE-01", "gate-fcst-size-01", &[SCRIPT], &run, &neg);
}

/// GATE-CAPSULE-01 (reproduction half) compares. All ten recompute-set scripts in the checkout reproduce their
/// pinned 12-significant-digit stdout digests under `python3 -I -S`. A planted index names a missing script, a script that fails, a
/// script whose output changed and one that reproduces; the lint-tools table after it is not read. An index with no
/// recompute rows does not parse.
#[test]
fn gate_capsule_01_scripts_reproduce_and_planted_drift_is_named() {
    use xtask::capsule_gate::{SCRIPTS, canonical, check_capsule, python_version, recompute_set, run_script};
    let index = std::fs::read_to_string(root().join(SCRIPTS).join("RUN_INDEX.md")).unwrap();
    assert_eq!(recompute_set(&index).unwrap().len(), 10);
    let run = check_capsule(&index, &python_version(), |s| run_script(&root(), s)).unwrap();
    // On a changed output, show the script's stdout here so the differing line can be found against the pinned host.
    let changed: Vec<String> = run
        .violations
        .iter()
        .filter(|v| v.name == "OutputChanged")
        .map(|v| {
            let script = v.detail.split(':').next().unwrap_or_default();
            let out = run_script(&root(), script).and_then(Result::ok).unwrap_or_default();
            format!("--- {script} under {} ---\n{}", python_version(), String::from_utf8_lossy(&out))
        })
        .collect();
    assert!(run.violations.is_empty(), "{:?}\n{}", run.violations, changed.join("\n"));
    // sha256("hello\n") starts 5891b5b522d5df08; sha256("hello!\n") starts c8a31cb076b21999.
    let planted = "# Capsule run index\n\n## Recompute set (reproduction is pinned)\n\n\
        | Script | Recomputes | Input | exact | at 12 digits |\n|---|---|---|---|---|\n\
        | `a.py` | a | none | `0000000000000000` | `0000000000000000` |\n\
        | `b.py` | b | none | `ffffffffffffffff` | `5891b5b522d5df08` |\n\
        | `c.py` | c | none | `1111111111111111` | `1111111111111111` |\n\
        | `d.py` | d | `input.json` (sha256 `37d5aeed…`) | `5891B5B522D5DF08` | `5891B5B522D5DF08` |\n\n\
        ## Lint tools (no pinned output)\n\n| `e.py` | widths | `x.md` |\n";
    let fake = |s: &str| match s {
        "a.py" => None,
        "b.py" => Some(Ok(b"hello\n".to_vec())),
        "c.py" => Some(Err("exited exit status: 1: ValueError: boom".to_owned())),
        "d.py" => Some(Ok(b"hello!\n".to_vec())),
        other => panic!("the lint table was read: {other}"),
    };
    let neg = check_capsule(planted, "python3 (fixture)", fake).unwrap();
    let got: Vec<(&str, &str)> = neg.violations.iter().map(|v| (v.name, v.detail.as_str())).collect();
    assert_eq!(got, [
        ("ScriptMissing", "planning/integrate/gpr/scripts/a.py is listed but not in the checkout"),
        ("ScriptFailed", "c.py: exited exit status: 1: ValueError: boom"),
        ("OutputChanged", "d.py: digest at 12 significant digits c8a31cb076b21999, pinned 5891b5b522d5df08"),
    ]);
    assert!(neg.violations.iter().all(|v| v.code == "GATE-CAPSULE-01" && v.exit == 8));
    assert!(neg.arith.iter().any(|(_, l)| l.starts_with("1 of 4 recompute-set scripts")), "{:?}", neg.arith);
    assert!(neg.arith.iter().any(|(_, l)| l.contains("(0 also match the reference host's exact digest)")), "{:?}", neg.arith);
    // The registered tolerance: the three lines a glibc worker printed differently (16th-17th significant digit of
    // erf/erfc values) compare equal at 12 digits; a change in the 11th digit does not.
    let host_pairs: [(&[u8], &[u8]); 3] = [
        (b"P(test<fc) = 8.7957952084464 %", b"P(test<fc) = 8.795795208446402 %"),
        (b"{0: 0.1989016077342887, 1: 0.0004516079607554643}", b"{0: 0.19890160773428867, 1: 0.0004516079607554644}"),
        (b"(4.800000000000001, 0.004070474437559265)", b"(4.800000000000001, 0.004070474437559266)"),
    ];
    for (mac, linux) in host_pairs {
        assert_eq!(canonical(mac), canonical(linux));
    }
    assert_eq!(canonical(b"(4.800000000000001, 0.004070474437559265)"), b"(4.80000000000e0, 4.07047443756e-3)");
    assert_eq!(
        canonical("θ = 1.5 µm, H-3 x2 D0 321/322 3.14.4 1e-05".as_bytes()),
        "θ = 1.50000000000e0 µm, H-3 x2 D0 321/322 3.14000000000e0.4 1.00000000000e-5".as_bytes()
    );
    assert_ne!(canonical(b"8.7957952084464"), canonical(b"8.7957952085464"));
    assert_eq!(recompute_set("# x\n\n## Recompute set\n\nnone yet\n").unwrap_err(), "RUN_INDEX.md: the recompute set has no rows");
    assert!(recompute_set("# x\n").is_err());
    record_pair("GATE-CAPSULE-01", "gate-capsule-01", &["planning/integrate/gpr/scripts/RUN_INDEX.md"], &run, &neg);
}

/// GATE-CLOSURE-01 (M0 production and test legs) compares. The checkout's closures on both registered targets pass.
/// PX-SUB-02 (a dev dependency on asupersync with defaults on, so `nightly-outcome-try` resolves) and PX-SUB-03
/// (frankenlab as a dev dependency) each refuse 524 in the test closure and leave the production closure clean. A
/// crate-level feature attribute, a `RUSTC_BOOTSTRAP` build script and a rust-version past the toolchain each refuse
/// 524 in both closures, and two asupersync identities in the production closure fail.
#[test]
fn gate_closure_01_stable_closures_and_px_sub_02_03_refuse() {
    use xtask::closure_gate::{RELEASE_PLAN, add_release_closure, check_stable_closures, metadata_for, nightly_markers, parse_rows};
    const T: &str = "x86_64-unknown-linux-gnu";
    let root = root();
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    let unstable = read("registries/unstable_features.toml");
    let (targets, _) = parse_rows(&read("registries/closure.toml")).unwrap();
    let docs: Vec<(String, String)> = targets.iter().map(|t| (t.clone(), metadata_for(&root, t).unwrap())).collect();
    let mut run = check_stable_closures(&unstable, "1.95.0", &docs, |m| nightly_markers(std::path::Path::new(m))).unwrap();
    let plan = read(RELEASE_PLAN);
    add_release_closure(&mut run, &plan, &docs).unwrap();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert!(run.arith[0].1.contains("production roots: fconc-cli, fconc-sealer, fconc-verify;"), "{:?}", run.arith);
    assert!(run.arith.last().unwrap().1.starts_with("2 of 2 checked targets are released, each with fconc, fconc-verify;"), "{:?}", run.arith);

    // One change to the plan each, on the Linux target only. A release that builds anything else is named.
    let linux = "--bin fconc-verify --target x86_64-unknown-linux-gnu";
    for (from, to, says) in [
        (linux.to_owned(), format!("{linux} --all-features"), "--all-features is not part of a production build"),
        (linux.to_owned(), linux.replace("fconc-verify", "xtask"), "xtask is not a program of a production root"),
        (linux.to_owned(), "--target x86_64-unknown-linux-gnu".to_owned(), "builds fconc, the plan ships fconc, fconc-verify"),
        (linux.to_owned(), "--bin fconc-verify --target aarch64-apple-darwin".to_owned(), "aarch64-apple-darwin is another target"),
        (linux.to_owned(), "--bin fconc-verify".to_owned(), "does not say --target"),
        (format!("cargo build --locked --release --bin fconc {linux}"), format!("cargo build --release --bin fconc {linux}"), "does not say --locked"),
        (format!("cargo build --locked --release --bin fconc {linux}"), format!("cargo +nightly build --locked --release --bin fconc {linux}"), "does not start with cargo build"),
        (format!("\"CARGO_BUILD_TARGET\": \"{T}\""), "\"RUSTC_BOOTSTRAP\": \"1\"".to_owned(), "sets RUSTC_BOOTSTRAP"),
        (format!("\"CARGO_BUILD_TARGET\": \"{T}\""), "\"CARGO_BUILD_TARGET\": \"wasm32-unknown-unknown\"".to_owned(), "sets CARGO_BUILD_TARGET to another target"),
    ] {
        assert_eq!(plan.matches(&from).count(), 1, "{from}");
        let mut changed = xtask::CheckRun::default();
        add_release_closure(&mut changed, &plan.replace(&from, &to), &docs).unwrap();
        let got: Vec<(&str, &str)> = changed.violations.iter().map(|v| (v.name, v.detail.as_str())).collect();
        assert_eq!(got.len(), 1, "{to}: {got:?}");
        assert!(got[0].0 == "ReleaseBuildsOtherClosure" && got[0].1.contains(T) && got[0].1.contains(says), "{says}: {got:?}");
    }
    // A target whose closures nothing checked, and a checked target that no release builds.
    let mut other = xtask::CheckRun::default();
    add_release_closure(&mut other, &plan, &docs[..1]).unwrap();
    assert!(other.violations.len() == 1 && other.violations[0].detail.contains("no closure of this target is checked"), "{:?}", other.violations);
    let mut fewer = xtask::CheckRun::default();
    add_release_closure(&mut fewer, r#"{"binaries":[],"targets":[]}"#, &docs).unwrap();
    assert_eq!(fewer.violations.len(), 2, "{:?}", fewer.violations);

    let pkgs: &[(&str, &str, &[&str])] = &[
        ("fconc-cli", "0.1.0", &[]),
        ("fconc-core", "0.1.0", &[]),
        ("asupersync", "0.7.0", &["default", "nightly-outcome-try"]),
        ("frankenlab", "0.7.0", &[]),
    ];
    let px = metadata_doc(pkgs, &[
        ("fconc-cli", "fconc-core", None),
        ("fconc-cli", "asupersync", Some("dev")),
        ("fconc-core", "frankenlab", Some("dev")),
    ]);
    let neg = check_stable_closures(&unstable, "1.95.0", &[(T.to_owned(), px)], |_| Vec::new()).unwrap();
    let got: Vec<(&str, &str)> = neg.violations.iter().map(|v| (v.code, v.detail.as_str())).collect();
    assert_eq!(got, [
        ("FCONC-REF-524", "Test closure (x86_64-unknown-linux-gnu): asupersync 0.7.0 resolves unstable feature nightly-outcome-try"),
        (
            "FCONC-REF-524",
            "Test closure (x86_64-unknown-linux-gnu): frankenlab 0.7.0 frankenlab builds only in the lab closure, its own workspace",
        ),
    ]);
    assert!(neg.arith[0].1.contains("2 unstable; pass rule: 0"), "{:?}", neg.arith);

    let pkgs: &[(&str, &str, &[&str])] = &[
        ("fconc-cli", "0.1.0", &[]),
        ("fconc-core", "0.1.0", &[]),
        ("bootstrapped", "1.0.0", &[]),
        ("newer-rust", "1.0.0", &[]),
    ];
    let marked = metadata_doc(pkgs, &[
        ("fconc-cli", "fconc-core", None),
        ("fconc-core", "bootstrapped", None),
        ("fconc-core", "newer-rust", None),
    ]);
    let scan = |m: &str| match m {
        "/ws/fconc-core/Cargo.toml" => vec!["src/lib.rs:3: (planted crate-level feature attribute)".to_owned()],
        "/ws/bootstrapped/Cargo.toml" => vec!["build.rs sets or reads RUSTC_BOOTSTRAP".to_owned()],
        _ => Vec::new(),
    };
    let found = check_stable_closures(&unstable, "1.95.0", &[(T.to_owned(), marked)], scan).unwrap();
    let got: Vec<&str> = found.violations.iter().map(|v| v.detail.as_str()).collect();
    assert_eq!(got.len(), 6, "{got:?}");
    assert_eq!(&got[..3], [
        "Production closure (x86_64-unknown-linux-gnu): bootstrapped 1.0.0 nightly marker build.rs sets or reads RUSTC_BOOTSTRAP",
        "Production closure (x86_64-unknown-linux-gnu): fconc-core 0.1.0 nightly marker src/lib.rs:3: (planted crate-level feature attribute)",
        "Production closure (x86_64-unknown-linux-gnu): newer-rust 1.0.0 declares rust-version 1.99, past the pinned stable 1.95.0",
    ]);
    assert!(got[3..].iter().all(|d| d.starts_with("Test closure")));

    let two = r#"{"packages":[
        {"id":"fconc-cli 0.1.0","name":"fconc-cli","version":"0.1.0","source":null,"manifest_path":"/ws/fconc-cli/Cargo.toml","targets":[]},
        {"id":"asupersync 0.7.0","name":"asupersync","version":"0.7.0","source":"registry+x","manifest_path":"/r/a7/Cargo.toml","targets":[]},
        {"id":"asupersync 0.6.2","name":"asupersync","version":"0.6.2","source":"registry+x","manifest_path":"/r/a6/Cargo.toml","targets":[]}],
        "workspace_members":["fconc-cli 0.1.0"],
        "resolve":{"nodes":[
        {"id":"fconc-cli 0.1.0","deps":[{"pkg":"asupersync 0.7.0","dep_kinds":[{"kind":null}]},{"pkg":"asupersync 0.6.2","dep_kinds":[{"kind":null}]}],"features":[]},
        {"id":"asupersync 0.7.0","deps":[],"features":[]},{"id":"asupersync 0.6.2","deps":[],"features":[]}]}}"#;
    let ids = check_stable_closures(&unstable, "1.95.0", &[(T.to_owned(), two.to_owned())], |_| Vec::new()).unwrap();
    let got: Vec<(&str, &str)> = ids.violations.iter().map(|v| (v.name, v.detail.as_str())).collect();
    assert_eq!(got, [(
        "SecondAsupersyncIdentity",
        "Production closure (x86_64-unknown-linux-gnu) holds 2 asupersync identities: 0.6.2 registry+x; 0.7.0 registry+x",
    )]);
    assert!(check_stable_closures("schema_version = 2\nfeatures = []\n", "1.95.0", &[], |_| Vec::new()).is_err());
    record_pair(
        "GATE-CLOSURE-01",
        "gate-closure-01",
        &["registries/unstable_features.toml", "registries/closure.toml", "rust-toolchain.toml", RELEASE_PLAN],
        &run,
        &neg,
    );
}

/// Registrations on a committed forecast tape, counted as lines, without the reader the gates use.
fn forecast_tape_rows(tape: &str) -> usize {
    std::fs::read_to_string(root().join("archive/forecasts").join(tape)).unwrap().lines().count()
}

/// GATE-ANCHOR-01 (PX-FCST-01): every registration in the committed archive is re-verified and counted only before
/// its cutoff, and the fresh counts equal `lanes.json`; 45 planted backdates (9 tapes x 5 vectors) are uncounted
/// with their vector's verdict, and the 18 controls count. Planted receipts name a counted backdate, the wrong
/// defense, a control that does not count, an inventory that disagrees, a missing plant and a failed script. The Rust
/// verifier counts the same lane by lane; one forecast fewer, or a tape it refuses, is named.
#[test]
fn gate_anchor_01_counted_registrations_and_planted_backdates() {
    use fconc_core::gaterec::json::Json;
    use xtask::anchor_gate::{
        INVENTORY, SCRIPT, check_anchor, check_publication, check_recount, recount, registration_tapes, run_script,
    };
    let inventory = std::fs::read(root().join(INVENTORY)).unwrap();
    let folder = root().join("archive/forecasts");
    let tapes = registration_tapes(&folder).unwrap();
    let names_of = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    let nine = [
        "rl-con-01-wx.jsonl",
        "rl-con-01.jsonl",
        "rl-con-02-wx.jsonl",
        "rl-con-02.jsonl",
        "rl-con-03.jsonl",
        "rl-con-04.jsonl",
        "rl-con-07-rmx.jsonl",
        "rl-con-08.jsonl",
        "rl-con-bid-01.jsonl",
    ];
    assert_eq!(tapes, names_of(&nine), "the three day1 tapes hold test specifications, not registrations");
    let real = run_script(&root()).unwrap();
    let mut run = check_anchor(&inventory, &tapes, "python3", &Ok(real.clone()));
    let second = recount(&folder, &tapes);
    check_recount(&mut run, &inventory, &second);
    check_publication(&mut run, &inventory);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    // One registration per tape line, every one witnessed before its cutoff. The tapes are append-only.
    let rows: usize = tapes.iter().map(|t| forecast_tape_rows(t)).sum();
    assert!(rows >= 392, "{rows} registrations; the first batches alone held 392");
    assert!(
        run.arith[0].1.starts_with(&format!("{rows} of {rows} registrations over 9 lanes")),
        "{:?}",
        run.arith
    );
    assert!(
        run.arith[1].1.starts_with("45 of 45 planted backdates uncounted (9 registration tapes x 5 vectors"),
        "{:?}",
        run.arith
    );
    assert_eq!(run.arith[2].1, "18 of 18 controls counted (own token; on-time fixture token)");

    // Set `key` in the element of array `list` whose lane and vector match.
    fn edit(j: &mut Json, list: &str, lane: &str, vector: &str, key: &str, v: Json) {
        let Json::Obj(top) = j else { panic!("not an object") };
        let Json::Arr(items) = &mut top.iter_mut().find(|(k, _)| k == list).unwrap().1 else { panic!("{list}") };
        let hit = items
            .iter_mut()
            .find(|x| x.get("lane") == Some(&Json::str(lane)) && x.get("vector") == Some(&Json::str(vector)));
        let Some(Json::Obj(fields)) = hit else { panic!("no {lane} {vector}") };
        fields.iter_mut().find(|(k, _)| k == key).unwrap().1 = v;
    }
    let planted = |change: &dyn Fn(&mut Json)| {
        let mut j = Json::parse(real.trim()).unwrap();
        change(&mut j);
        check_anchor(&inventory, &tapes, "python3", &Ok(j.encode()))
    };
    let names = |r: &CheckRun| r.violations.iter().map(|v| (v.name, v.detail.clone())).collect::<Vec<_>>();

    let neg = planted(&|j| {
        edit(j, "plants", "RL-CON-03", "forged-cutoff", "verdict", Json::str("Witnessed"));
        edit(j, "plants", "RL-CON-03", "forged-cutoff", "reason", Json::Null);
    });
    assert_eq!(
        names(&neg)[0],
        ("BackdateCounted", "RL-CON-03 rl-con-03.jsonl forged-cutoff: the planted backdate counts".to_owned())
    );
    let wrong = names(&planted(&|j| edit(j, "plants", "RL-CON-08", "late-token", "verdict", Json::str("Refused"))));
    assert_eq!(wrong.len(), 1, "{wrong:?}");
    assert_eq!(wrong[0].0, "UnexpectedDefense");
    assert!(wrong[0].1.starts_with(
        "RL-CON-08 rl-con-08.jsonl late-token: Some(\"Refused\"), but this vector's defense gives Some(\"Unwitnessed\")"
    ));
    let control = names(&planted(&|j| edit(j, "controls", "RL-CON-01", "own-token", "verdict", Json::str("Refused"))));
    assert_eq!(
        control,
        [("ControlNotCounted", "rl-con-01.jsonl own-token: [Some(\"Refused\")], not one Witnessed".to_owned())]
    );
    // One registration fewer than the inventory says. The tape grows every month, so the numbers come from it.
    let lane = Json::parse(real.trim()).unwrap().get("lanes").and_then(|lanes| lanes.get("RL-CON-03")).cloned().unwrap();
    let number = |key: &str| match lane.get(key) {
        Some(Json::Str(text)) => text.parse::<u64>().unwrap(),
        other => panic!("RL-CON-03 {key}: {other:?}"),
    };
    let (registered, fewer) = (number("registrations"), number("counted") - 1);
    assert!(registered >= 24 && fewer < registered, "{lane:?}");
    let drift = names(&planted(&|j| {
        let Json::Obj(top) = j else { panic!() };
        let Json::Obj(lanes) = &mut top.iter_mut().find(|(k, _)| k == "lanes").unwrap().1 else { panic!() };
        let Json::Obj(c) = &mut lanes.iter_mut().find(|(k, _)| k == "RL-CON-03").unwrap().1 else { panic!() };
        c.iter_mut().find(|(k, _)| k == "counted").unwrap().1 = Json::str(&fewer.to_string());
    }));
    assert_eq!(drift.len(), 1, "{drift:?}");
    assert_eq!(drift[0].0, "InventoryDisagrees");
    assert!(drift[0].1.contains(&format!("\"RL-CON-03\": ({registered}, {fewer})")), "{drift:?}");
    let short = names(&planted(&|j| {
        let Json::Obj(top) = j else { panic!() };
        let Json::Arr(items) = &mut top.iter_mut().find(|(k, _)| k == "plants").unwrap().1 else { panic!() };
        items.retain(|x| {
            x.get("vector") != Some(&Json::str("borrowed-token")) || x.get("lane") != Some(&Json::str("RL-CON-04"))
        });
    }));
    assert!(short.iter().all(|(n, _)| *n == "ReceiptDisagrees"), "{short:?}");
    assert!(
        short[0].1.starts_with(
            "44 plants, not 45 (9 tapes x vectors once each); missing [\"rl-con-04.jsonl borrowed-token\"]"
        ),
        "{short:?}"
    );
    // A registration tape the script skipped (a second RL-CON-07 tape, say) has no plants and no controls.
    let mut ten = tapes.clone();
    ten.push("rl-con-07-rail.jsonl".to_owned());
    let skipped = names(&check_anchor(&inventory, &ten, "python3", &Ok(real.clone())));
    assert_eq!(skipped.iter().filter(|(n, _)| *n == "ControlNotCounted").count(), 2, "{skipped:?}");
    assert!(
        skipped.iter().any(|(n, d)| *n == "ReceiptDisagrees"
            && d.starts_with("45 plants, not 50 (10 tapes x vectors once each); missing [\"rl-con-07-rail.jsonl")),
        "{skipped:?}"
    );
    // Five tapes plant 25, fewer than the plan's 30, even when the receipt agrees with them.
    let five = names(&check_anchor(&inventory, &tapes[..5], "python3", &Ok(real.clone())));
    assert!(five.iter().any(|(_, d)| d == "5 registration tapes give 25 plants, fewer than the plan's 30"), "{five:?}");
    let crashed = check_anchor(&inventory, &tapes, "python3", &Err("exited Some(1): anchor_gate: boom".to_owned()));
    assert_eq!(names(&crashed), [("ScriptFailed", "exited Some(1): anchor_gate: boom".to_owned())]);
    assert_eq!(names(&check_anchor(&inventory, &tapes, "python3", &Ok("Traceback".to_owned())))[0].0, "ScriptFailed");
    let recounted = run.arith.iter().find(|(name, _)| name == "recounted").unwrap();
    assert!(recounted.1.starts_with(&format!("{rows} of {rows} registrations count")), "{recounted:?}");
    let disagreement = |counts| {
        let mut run = CheckRun::default();
        check_recount(&mut run, &inventory, &counts);
        names(&run)
    };
    let mut fewer = second.unwrap();
    fewer.get_mut("RL-CON-08").unwrap().1 -= 1;
    assert_eq!(disagreement(Ok(fewer)).iter().map(|(name, _)| *name).collect::<Vec<_>>(), ["VerifiersDisagree"]);
    // USGS posts no release time: a forecast without an earlier listing that lacked its month is a hindcast.
    let usgs: usize = ["rl-con-01", "rl-con-02", "rl-con-01-wx", "rl-con-02-wx"]
        .iter()
        .map(|tape| forecast_tape_rows(&format!("{tape}.jsonl")))
        .sum();
    let published = run.arith.iter().find(|(name, _)| name == "published").unwrap();
    let lanes = "RL-CON-01, RL-CON-02, RL-CON-01-WX, RL-CON-02-WX";
    assert!(published.1.contains(&format!(" of {usgs} registrations for {lanes} were")), "{published:?}");
    let relisted = |from: &str, to: &str| {
        let text = String::from_utf8(inventory.clone()).unwrap();
        assert!(text.contains(from), "{from}");
        let mut run = CheckRun::default();
        check_publication(&mut run, text.replacen(from, to, 1).as_bytes());
        names(&run)
    };
    let hindcast = relisted("\"WitnessedBeforeAbsentPoll\"", "\"HindcastOnly\"");
    assert_eq!(hindcast.len(), 1, "{hindcast:?}");
    assert!(hindcast[0].0 == "CountedAfterRelease" && hindcast[0].1.starts_with("RL-CON-01 2026-"), "{hindcast:?}");
    let unsorted = relisted("\"registration_timing\"", "\"registration_time\"");
    assert_eq!(unsorted.len(), 1, "{unsorted:?}");
    assert!(unsorted[0].0 == "InventoryDisagrees" && unsorted[0].1.contains(", 0 of them sorted"), "{unsorted:?}");
    let refused = recount(&folder, &["day1.jsonl".to_owned()]);
    assert!(disagreement(refused)[0].1.starts_with("the Rust verifier refuses day1.jsonl: "));
    record_pair("GATE-ANCHOR-01", "gate-anchor-01", &[SCRIPT, INVENTORY], &run, &neg);
}

/// GATE-FCST-01 (P2 §10.7): the three primary lanes and RL-CON-08 are registered with baselines and witnesses, 0
/// late, and each lane's Day-1 record fixes its test, alpha, delta_min, futility rule, re-estimation and size receipt
/// before its earliest cutoff. Planted receipts, receipt files and inventories name each broken leg.
#[test]
fn gate_fcst_01_lanes_registered_and_day1_tests_fixed() {
    use fconc_core::gaterec::json::Json;
    use xtask::fcst_gate::{INVENTORY, SCRIPT, check_fcst, run_script};
    let inventory = std::fs::read(root().join(INVENTORY)).unwrap();
    let read = |p: &str| std::fs::read(root().join(p)).ok();
    let real = run_script(&root()).unwrap();
    let run = check_fcst(&inventory, &read, "python3", &Ok(real.clone()));
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let arith = |name: &str| run.arith.iter().find(|(n, _)| n == name).unwrap().1.clone();
    let n = |lane: &str| {
        let rows = forecast_tape_rows(&format!("{}.jsonl", lane.to_lowercase()));
        format!("{lane} {rows}/{rows}")
    };
    assert!(
        arith("registered").starts_with(&format!(
            "7 of 7 lanes registered with baselines and witnesses (RL-CON-01/02/03 primary, RL-CON-08 activity \
             covariate, RL-CON-BID-01 experimental, RL-CON-01-WX/02-WX second registrations): \
             {}, {}, {}, {}, {}, {}, {} counted",
            n("RL-CON-01"),
            n("RL-CON-02"),
            n("RL-CON-03"),
            n("RL-CON-08"),
            n("RL-CON-BID-01"),
            n("RL-CON-01-WX"),
            n("RL-CON-02-WX")
        )),
        "{run:?}"
    );
    assert!(arith("alpha").starts_with("sum of alpha_i over the primary lanes = 1/120 + 1/120 + 1/120 = 1/40 = FWER"));
    assert!(arith("alpha").contains("1 experimental lane spends 1/120"), "{run:?}");
    assert!(arith("alpha").contains("2 second registrations spend 1/360 each at ledger index 2"), "{run:?}");
    assert!(arith("testspec").starts_with("6 of 6 Day-1 TestSpecs"), "{run:?}");
    assert!(arith("size").starts_with("6 of 6 size receipts hash to their records"), "{run:?}");
    assert!(arith("size").contains("at most 74 against K = 111, 37 against K = 44 (exact-binomial bands"), "{run:?}");
    assert!(arith("witness").starts_with("13 of 13 Day-1 rows (7 records, 6 amendments)"), "{run:?}");

    // Set (Some, adding the key if absent) or remove (None) the value at `path` (object keys, or array indices).
    fn set(j: &mut Json, path: &[&str], v: Option<Json>) {
        let (last, parents) = path.split_last().unwrap();
        let mut at = j;
        for k in parents {
            at = match at {
                Json::Obj(fields) => &mut fields.iter_mut().find(|(n, _)| n == k).unwrap().1,
                Json::Arr(items) => &mut items[k.parse::<usize>().unwrap()],
                _ => panic!("{k}"),
            };
        }
        let Json::Obj(fields) = at else { panic!("{last}") };
        match (v, fields.iter_mut().find(|(n, _)| n == last)) {
            (Some(v), Some(field)) => field.1 = v,
            (Some(v), None) => fields.push(((*last).to_owned(), v)),
            (None, _) => fields.retain(|(n, _)| n != last),
        }
    }
    let planted = |change: &dyn Fn(&mut Json)| {
        let mut j = Json::parse(&xtask::fsize_gate::quote_floats(real.trim())).unwrap();
        change(&mut j);
        check_fcst(&inventory, &read, "python3", &Ok(j.encode()))
    };
    let names = |r: &CheckRun| r.violations.iter().map(|v| (v.name, v.detail.clone())).collect::<Vec<_>>();
    let only = |r: &CheckRun, name: &str, detail: &str| {
        let got = names(r);
        assert!(!got.is_empty() && got.iter().all(|(n, _)| *n == name), "{got:?}");
        assert!(got.iter().any(|(_, d)| d.contains(detail)), "{got:?}");
    };

    let neg = planted(&|j| set(j, &["lanes", "RL-CON-03", "late"], Some(Json::str("1"))));
    only(&neg, "LateRegistration", "RL-CON-03: Some(1) recorded at or after their cutoff");
    only(
        &planted(&|j| set(j, &["lanes", "RL-CON-08", "counted"], Some(Json::str("165")))),
        "RegistrationUncounted",
        "RL-CON-08: Some(165) of 166 counted",
    );
    only(
        &planted(&|j| set(j, &["lanes", "RL-CON-02", "protocols", "mis-null0-persistence-yoy-log-v1"], None)),
        "NoBaseline",
        "RL-CON-02: Some(59) series",
    );
    let alpha = names(&planted(&|j| set(j, &["day1", "RL-CON-01", "testspec", "alpha_i"], Some(Json::str("1/100")))));
    assert!(
        alpha.iter().any(|(n, d)| *n == "AlphaFamilyBroken" && d.contains("summing to 2/75, not 1/40")),
        "{alpha:?}"
    );
    assert!(alpha.iter().any(|(n, d)| *n == "SizeReceiptDisagrees" && d.contains("receipt alpha")), "{alpha:?}");
    // The bid lane may not take the whole of its family's 0.025, nor test in the primary lanes' family.
    let spends = |j: &mut Json| set(j, &["day1", "RL-CON-BID-01", "testspec", "alpha_i"], Some(Json::str("1/40")));
    let greedy = names(&planted(&spends));
    assert!(greedy.iter().any(|(n, d)| *n == "AlphaFamilyBroken" && d.starts_with("RL-CON-BID-01")), "{greedy:?}");
    let family = "primary public lanes RL-CON-01/02/03: FWER 0.025 by Bonferroni (ADR-FCST-05)";
    only(
        &planted(&|j| set(j, &["day1", "RL-CON-BID-01", "testspec", "alpha_family"], Some(Json::str(family)))),
        "AlphaFamilyBroken",
        "is not the experimental lanes' family",
    );
    // A second registration may spend only a third of the first one's level, and only on its own lane's claim.
    let at = |key: &'static str, value: Json| {
        planted(&move |j: &mut Json| set(j, &["day1", "RL-CON-02-WX", "testspec", key], Some(value.clone())))
    };
    for (key, value) in [("alpha_i", Json::str("1/120")), ("alpha_ledger_index", Json::Int(1))] {
        let fresh = names(&at(key, value));
        assert!(
            fresh.iter().any(|(n, d)| *n == "AlphaFamilyBroken"
                && d.starts_with("RL-CON-02-WX: alpha_i and ledger index")),
            "{fresh:?}"
        );
    }
    only(
        &at("alpha_family", Json::str("second_registration on the claim ledger of RL-CON-01")),
        "AlphaFamilyBroken",
        "is not the second_registration lanes' family",
    );
    only(
        &planted(&|j| {
            set(
                j,
                &["day1", "RL-CON-02", "testspec", "test_family", "FixedSingleLook", "analysis_month"],
                Some(Json::Int(12)),
            )
        }),
        "TestSpecIncomplete",
        "RL-CON-02: the Day-1 TestSpec fails: FixedSingleLook at the analysis month",
    );
    only(
        &planted(&|j| set(j, &["day1", "RL-CON-03", "testspec", "futility"], None)),
        "TestSpecIncomplete",
        "futility declared",
    );
    only(
        &planted(&|j| set(j, &["day1", "RL-CON-08", "testspec", "alpha_i"], Some(Json::str("1/120")))),
        "TestSpecIncomplete",
        "RL-CON-08: an activity covariate lane must claim nothing and spend no alpha",
    );
    // A token whose genTime second could end after the cutoff is not in time, whatever the row's flag says.
    only(
        &planted(&|j| {
            set(j, &["day1", "RL-CON-03", "rows", "0", "t_hi"], Some(Json::str("2026-12-13T13:29:59.500000Z")))
        }),
        "Day1NotWitnessedInTime",
        "RL-CON-03 Some(\"record\")",
    );
    only(
        &planted(&|j| set(j, &["day1", "RL-CON-01", "rows", "1", "witness"], Some(Json::str("Unwitnessed")))),
        "Day1NotWitnessedInTime",
        "RL-CON-01 Some(\"amendment\"): Some(\"Unwitnessed\")",
    );
    let missing = names(&planted(&|j| set(j, &["day1", "RL-CON-02"], None)));
    assert!(missing.contains(&("TestSpecIncomplete", "RL-CON-02: no Day-1 record".to_owned())), "{missing:?}");
    assert!(missing.iter().any(|(n, _)| *n == "AlphaFamilyBroken"), "{missing:?}");
    only(
        &planted(&|j| set(j, &["receipts_rerun"], Some(Json::str("2")))),
        "SizeReceiptDisagrees",
        "Some(2) size receipts re-run",
    );

    // A size receipt that differs from the sealed bytes: its digest, and a regime past the band recomputed here.
    let path = "archive/forecasts/day1/RL-CON-02.size.json";
    let tampered = |p: &str| {
        let bytes = read(p)?;
        if p != path {
            return Some(bytes);
        }
        let text = String::from_utf8(bytes).unwrap();
        let at = text.find("\"fresh_null_rejections\":").unwrap() + "\"fresh_null_rejections\":".len();
        let end = at + text[at..].find(',').unwrap();
        Some(format!("{}112{}", &text[..at], &text[end..]).into_bytes())
    };
    let size = names(&check_fcst(&inventory, &tampered, "python3", &Ok(real.clone())));
    assert!(size.iter().all(|(n, _)| *n == "SizeReceiptDisagrees"), "{size:?}");
    assert!(size.iter().any(|(_, d)| d.contains("not the sealed digest")), "{size:?}");
    assert!(size.iter().any(|(_, d)| d.contains("Some(112) fresh null rejections in 10000, band K = 111")), "{size:?}");

    // The inventory must give each lane the role the gate names.
    let demoted = String::from_utf8(inventory.clone()).unwrap().replacen(
        "\"lane\": \"RL-CON-03\",\n      \"role\": \"primary\"",
        "\"lane\": \"RL-CON-03\",\n      \"role\": \"monitor\"",
        1,
    );
    assert_ne!(demoted.as_bytes(), &inventory[..], "the inventory's RL-CON-03 row moved");
    let role = names(&check_fcst(demoted.as_bytes(), &read, "python3", &Ok(real.clone())));
    assert_eq!(
        role,
        [(
            "LaneNotRegistered",
            "RL-CON-03: archive/forecasts/lanes.json gives role Some(\"monitor\"), not primary".to_owned()
        )]
    );
    let crashed = check_fcst(&inventory, &read, "python3", &Err("exited Some(1): fcst_gate: boom".to_owned()));
    assert_eq!(names(&crashed), [("ScriptFailed", "exited Some(1): fcst_gate: boom".to_owned())]);
    record_pair("GATE-FCST-01", "gate-fcst-01", &[SCRIPT, INVENTORY], &run, &neg);
}
/// GATE-REG-06 (P3C §23.9; ADR-REG-06; IR-15): Notice 2026-50 pinned in IRB 2026-36 and read against its source.
/// Planted fixtures, receipts, manifests and pinned bytes name each broken leg; with no `VerifyAgainstSource`
/// record the safe-harbor path stays Unknown and the gate fails.
#[test]
fn gate_reg_06_notice_2026_50_pinned_and_read_against_source() {
    use fconc_core::gaterec::json::Json;
    use xtask::reg_notice_gate::{FIXTURE, MANIFEST, SCRIPT, check_reg_notice, run_script};
    let fixture = std::fs::read(root().join(FIXTURE)).unwrap();
    let manifest = std::fs::read(root().join(MANIFEST)).unwrap();
    let read = |p: &str| std::fs::read(root().join(p)).ok();
    let real = run_script(&root()).unwrap();
    let run = check_reg_notice(&fixture, &manifest, &read, "python3", &Ok(real.clone()));
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let arith = |name: &str| run.arith.iter().find(|(n, _)| n == name).unwrap().1.clone();
    assert!(arith("pinned").starts_with("3 of 3 sources pinned with URL, SHA-256 (recomputed here)"), "{run:?}");
    assert!(arith("pinned").contains("E02 \"Notice 2026-50, page 242.\""), "{run:?}");
    assert!(
        arith("verify")
            .starts_with("VerifyAgainstSource CLM-REG-06-NOTICE-2026-50 on the reading page's digest 893f3f2f401b"),
        "{run:?}"
    );
    assert!(arith("readings").starts_with("19 of 19 readings found verbatim between their section anchors"), "{run:?}");
    assert!(arith("claims").starts_with("19 quotes as claims, each verified against the page"), "{run:?}");
    assert!(arith("claims").ends_with("4 routes as claims about what the words mean, each Assertion"), "{run:?}");
    assert!(
        arith("routes").starts_with(
            "4 routes: SUBPART-RR Primary (2 conditions), IRS-SAFE-HARBOR AlternateVerification (7 conditions), \
             ISO-27916-EOR AlternateVerification (2 conditions), ISO-27914-2026 NotARoute (0 conditions); 11 conditions"
        ),
        "{run:?}"
    );

    // Set (Some, adding the key if absent) or remove (None) the value at `path` (object keys, or array indices).
    fn set(j: &mut Json, path: &[&str], v: Option<Json>) {
        let (last, parents) = path.split_last().unwrap();
        let mut at = j;
        for k in parents {
            at = match at {
                Json::Obj(fields) => &mut fields.iter_mut().find(|(n, _)| n == k).unwrap().1,
                Json::Arr(items) => &mut items[k.parse::<usize>().unwrap()],
                _ => panic!("{k}"),
            };
        }
        let Json::Obj(fields) = at else { panic!("{last}") };
        match (v, fields.iter_mut().find(|(n, _)| n == last)) {
            (Some(v), Some(field)) => field.1 = v,
            (Some(v), None) => fields.push(((*last).to_owned(), v)),
            (None, _) => fields.retain(|(n, _)| n != last),
        }
    }
    let fx = Json::parse(std::str::from_utf8(&fixture).unwrap()).unwrap();
    // The array index of an entry by id.
    let index = |list: &str, id: &str| -> String {
        let Some(Json::Arr(items)) = fx.get(list) else { panic!("{list}") };
        items.iter().position(|x| x.get("id") == Some(&Json::str(id))).unwrap().to_string()
    };
    let (r09, r14, e02) = (index("readings", "R09"), index("readings", "R14"), index("edition_readings", "E02"));
    let (harbor, primary) = (index("routes", "IRS-SAFE-HARBOR"), index("routes", "SUBPART-RR"));
    let with_fixture = |change: &dyn Fn(&mut Json)| {
        let mut j = fx.clone();
        change(&mut j);
        check_reg_notice(j.encode().as_bytes(), &manifest, &read, "python3", &Ok(real.clone()))
    };
    let with_receipt = |change: &dyn Fn(&mut Json)| {
        let mut j = Json::parse(real.trim()).unwrap();
        change(&mut j);
        check_reg_notice(&fixture, &manifest, &read, "python3", &Ok(j.encode()))
    };
    let names = |r: &CheckRun| r.violations.iter().map(|v| (v.name, v.detail.clone())).collect::<Vec<_>>();
    let only = |r: &CheckRun, name: &str, detail: &str| {
        let got = names(r);
        assert!(!got.is_empty() && got.iter().all(|(n, _)| *n == name), "{got:?}");
        assert!(got.iter().any(|(_, d)| d.contains(detail)), "{got:?}");
    };

    // No record: the gate fails, and the safe-harbor path stays Unknown.
    let neg = with_fixture(&|j| set(j, &["verify_against_source"], None));
    assert_eq!(
        names(&neg),
        [("NoVerifyRecord", "no VerifyAgainstSource record, so the safe-harbor path stays Unknown".to_owned())]
    );
    only(
        &with_fixture(&|j| set(j, &["verify_against_source", "method"], Some(Json::str(" ")))),
        "NoVerifyRecord",
        "has no method",
    );
    only(
        &with_fixture(&|j| set(j, &["verify_against_source", "reviewer", "id"], None)),
        "NoVerifyRecord",
        "has no reviewer kind and id",
    );
    only(
        &with_fixture(&|j| {
            let pdf = "cf281b729b65f45607f06d89a3056e21187193f82879c9e0fc3143c401a502e3";
            set(j, &["verify_against_source", "source_digest"], Some(Json::str(pdf)))
        }),
        "NoVerifyRecord",
        "not the pinned reading page's",
    );

    // A misquote is not at its locator, and the route condition that cites it loses its backing.
    let quote = with_fixture(&|j| {
        set(
            j,
            &["readings", &r14, "quote"],
            Some(Json::str("The certification must be made under penalty of perjury.")),
        )
    });
    let got = names(&quote);
    let want = "R14 (Notice 2026-50 §3.02, restating Notice 2026-1 §3.02(3)(B)): here the quote is not between the \
                section anchors, in the receipt found";
    assert!(got.contains(&("QuoteNotAtLocator", want.to_owned())), "{got:?}");
    assert!(
        got.iter().any(|(n, d)| *n == "RouteUnbacked"
            && d.starts_with("IRS-SAFE-HARBOR SH-5: cites")
            && d.ends_with("of which [\"R14\"] are not found readings")),
        "{got:?}"
    );
    assert_eq!(got.len(), 2, "{got:?}");
    // A true quote placed in the wrong section; and a receipt that disagrees with the check's own lookup.
    let section =
        fx.get("readings").and_then(|r| if let Json::Arr(a) = r { a[0].get("section").cloned() } else { None });
    let moved = names(&with_fixture(&|j| set(j, &["readings", &r09, "section"], section.clone())));
    assert!(
        moved.iter().any(|(n, d)| *n == "QuoteNotAtLocator"
            && d.starts_with("R09")
            && d.contains("here the quote is not between the section anchors")),
        "{moved:?}"
    );
    let disagree = names(&with_receipt(&|j| set(j, &["readings", "R09", "in_section"], Some(Json::Bool(false)))));
    assert!(
        disagree.iter().any(|(n, d)| *n == "QuoteNotAtLocator" && d.ends_with("here found, in the receipt not found")),
        "{disagree:?}"
    );
    assert!(
        disagree.iter().any(|(n, d)| *n == "RouteUnbacked" && d.starts_with("IRS-SAFE-HARBOR SH-3")),
        "{disagree:?}"
    );
    only(
        &with_fixture(&|j| set(j, &["span_text_sha256"], Some(Json::str(&"0".repeat(64))))),
        "QuoteNotAtLocator",
        "the notice text hashes to 9a864ff6d93e88ba44b8fb1c7871ffc37f050ee27f70636ec3f2e6c8ef2dd678 here",
    );
    only(
        &with_fixture(&|j| set(j, &["edition_readings", &e02, "quote"], Some(Json::str("Notice 2026-50, page 243.")))),
        "SourceNotPinned",
        "no edition reading locates \"Notice 2026-50, page 242.\"",
    );

    // Classes: a quote is Measured text; an agent's route is an Assertion; a person may raise it to Elicited.
    only(
        &with_fixture(&|j| set(j, &["routes", &harbor, "class"], Some(Json::str("Measured")))),
        "ClassAboveSource",
        "IRS-SAFE-HARBOR is an interpretation read by Some(\"Agent\"), so Assertion, not Some(\"Measured\")",
    );
    only(
        &with_fixture(&|j| set(j, &["routes", &primary, "class"], Some(Json::str("Elicited")))),
        "ClassAboveSource",
        "SUBPART-RR is an interpretation read by Some(\"Agent\")",
    );
    let person = with_fixture(&|j| {
        set(j, &["verify_against_source", "reviewer", "kind"], Some(Json::str("Human")));
        set(j, &["routes", &primary, "class"], Some(Json::str("Elicited")));
    });
    assert!(person.violations.is_empty(), "{:?}", person.violations);
    only(
        &with_fixture(&|j| set(j, &["readings", &r09, "class"], Some(Json::str("Assertion")))),
        "ClassAboveSource",
        "R09 is a verbatim reading, so Measured text, not Some(\"Assertion\")",
    );

    // Routes: ADR-CO2-05's two must be there, and each condition must cite found readings.
    only(
        &with_fixture(&|j| set(j, &["routes", &harbor, "kind"], Some(Json::str("Primary")))),
        "RouteUnbacked",
        "no AlternateVerification route IRS-SAFE-HARBOR (ADR-CO2-05)",
    );
    only(
        &with_fixture(&|j| {
            set(j, &["routes", &harbor, "conditions", "0", "readings"], Some(Json::Arr(vec![Json::str("R99")])))
        }),
        "RouteUnbacked",
        "IRS-SAFE-HARBOR SH-1: cites [\"R99\"], of which [\"R99\"] are not found readings",
    );
    only(
        &with_fixture(&|j| set(j, &["routes", &primary, "conditions"], Some(Json::Arr(Vec::new())))),
        "RouteUnbacked",
        "SUBPART-RR: a Primary route with no conditions",
    );

    // Pins: bytes that differ from the pinned digest, and a manifest row that disagrees with the pin.
    let notice_pdf = concat!(
        "archive/regulatory/2026-12-02/IRS-IRB-2026-36/",
        "f6d832727700908646f5953fb6afd7a82812e5f494dcd5c08363c6742ecbfb60/n-26-50.pdf"
    );
    let tampered = |p: &str| {
        let mut bytes = read(p)?;
        if p == notice_pdf {
            bytes.push(b'\n');
        }
        Some(bytes)
    };
    only(
        &check_reg_notice(&fixture, &manifest, &tampered, "python3", &Ok(real.clone())),
        "SourceNotPinned",
        "source notice_pdf: archive/regulatory/2026-12-02/IRS-IRB-2026-36/f6d8",
    );
    let page = "893f3f2f401b26abc89b268e56eecdda16c3d0d65b49287d7353cc104ea8f18c/2026-36_IRB.html";
    let reworded = |p: &str| {
        let bytes = read(p)?;
        if !p.ends_with(page) {
            return Some(bytes);
        }
        Some(String::from_utf8(bytes).unwrap().replacen("penalties of perjury", "penalty of perjury", 1).into_bytes())
    };
    let gone = names(&check_reg_notice(&fixture, &manifest, &reworded, "python3", &Ok(real.clone())));
    assert!(gone.iter().all(|(n, _)| *n == "SourceNotPinned"), "{gone:?}");
    assert!(
        gone.contains(&("SourceNotPinned", "the reading page is not pinned, so nothing can be read".to_owned())),
        "{gone:?}"
    );
    let moved_row = String::from_utf8(manifest.clone()).unwrap().replacen(
        "2026-12-02T09:53:38.304804Z",
        "2026-12-02T09:53:39.000000Z",
        1,
    );
    assert_ne!(moved_row.as_bytes(), &manifest[..]);
    only(
        &check_reg_notice(&fixture, moved_row.as_bytes(), &read, "python3", &Ok(real.clone())),
        "SourceNotPinned",
        "source reading: archive/regulatory/MANIFEST.jsonl has no row for 893f3f2f",
    );
    let crashed =
        check_reg_notice(&fixture, &manifest, &read, "python3", &Err("exited Some(1): reg_notice: boom".to_owned()));
    assert_eq!(names(&crashed), [("ScriptFailed", "exited Some(1): reg_notice: boom".to_owned())]);
    assert_eq!(
        names(&check_reg_notice(&fixture, &manifest, &read, "python3", &Ok("Traceback".to_owned())))[0].0,
        "ScriptFailed"
    );
    record_pair("GATE-REG-06", "gate-reg-06", &[SCRIPT, FIXTURE, MANIFEST], &run, &neg);
}

/// GATE-CONS-01, M0 leg (P2 §12.5; ADR-CONS-01..03): fconc-ledger's conserved ledger against seeded commits and the
/// CALC, CAPTURE, SCALE, WATER and QTY known answers. The planted record runs the same fuzz on a ledger that accepts
/// every commit, and each unbalanced acceptance is named.
#[test]
fn gate_cons_01_fuzzed_commits_and_known_answers() {
    use fconc_ledger::conservation::{ConservedLedger, Transition, TransitionAudit};
    use xtask::cons_gate::{SEED, SOURCES, check_cons, check_cons_with};
    let run = check_cons(SEED, 20_000);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let arith = |name: &str| run.arith.iter().filter(|(n, _)| n == name).map(|(_, t)| t.clone()).collect::<Vec<_>>();
    assert!(arith("fuzz")[0].starts_with("20000 commits, seed 0xc0a500015eed0001"), "{run:?}");
    assert!(arith("fuzz")[0].contains("unbalanced accepted 0, balanced refused 0"), "{run:?}");
    let known: Vec<&str> =
        run.arith.iter().filter(|(n, _)| n.starts_with("known ")).map(|(_, t)| t.as_str()).collect();
    assert_eq!(known.len(), 7, "{known:?}");
    let known = known.join("\n");
    for want in [
        "560.29 kg CaO + 439.71 kg CO₂ = 1000 kg; carbon 120.003 kg before and after; CO₂/CaO 0.784799, 0.785",
        "the second table gives 120.007 kg carbon and fails",
        "ElementalCarbon 120.003 kg in the gas, then 96.002 kg of it captured, then stored; planted deletion refused 226",
        "a draw on an empty plug both refused 226",
        "physical residual 7 (0.7%), attribution refused 213",
        "the water receipt unlinked refuses 227",
        "150 kg ≤ 0.375 × 400 kg true, ≤ 0.37 × 400 kg false",
    ] {
        assert!(known.contains(want), "{want}\n{known}");
    }
    assert_eq!(arith("not built").len(), 1);
    let lenient = |ledger: &mut ConservedLedger, t: &Transition| {
        ledger.apply(t).or_else(|_| {
            Ok(TransitionAudit { cause: t.cause, species: vec![], elements: vec![], additional_checks: [0; 3] })
        })
    };
    let neg = check_cons_with(SEED, 2_000, &lenient);
    assert!(!neg.violations.is_empty());
    assert!(
        neg.violations
            .iter()
            .all(|v| v.code == "GATE-CONS-01" && v.name == "UnbalancedCommitAccepted" && v.exit == 8),
        "{:?}",
        neg.violations
    );
    let problems = neg.arith.iter().find(|(n, _)| n == "fuzz problems UnbalancedCommitAccepted");
    assert!(problems.is_some_and(|(_, t)| t.ends_with(" in all (first 5 listed)")), "{:?}", neg.arith);
    // A ledger that refuses every commit, and one whose audit drops its element rows: each is named too.
    let strict = |_: &mut ConservedLedger, _: &Transition| {
        Err(fconc_core::units::UnitError::new(fconc_core::refusal::RefusalCode::ConservationViolation, "refuse all"))
    };
    let refused = check_cons_with(SEED, 500, &strict);
    assert!(!refused.violations.is_empty() && refused.violations.iter().all(|v| v.name == "BalancedCommitRefused"));
    let blind = |ledger: &mut ConservedLedger, t: &Transition| {
        ledger.apply(t).map(|mut audit| {
            audit.elements.clear();
            audit
        })
    };
    let blinded = check_cons_with(SEED, 500, &blind);
    assert!(!blinded.violations.is_empty() && blinded.violations.iter().all(|v| v.name == "AuditDisagrees"));
    record_pair("GATE-CONS-01", "gate-cons-01", &SOURCES, &run, &neg);
}

/// GATE-POST-01, M0 toy leg (P4 §27.9, §27.22; IR-14): fconc-core's exposure book against seeded lifecycles per
/// outcome family and the FX-DISC-01 / FX-POST-IDENT-01 known answers. The planted records run the same paths on a
/// book that accepts every event and on a reading that books settlements by the split convention; each is named.
#[test]
fn gate_post_01_identity_and_discount_fixtures() {
    use fconc_core::econ::{EconomicEvent, ExposureBook, ExposureKey, LossComponent, PartyOrProject, PostingKind};
    use fconc_core::units::Rational;
    use xtask::post_gate::{SEED, SOURCES, Snapshot, check_post, check_post_with, snapshot};
    let run = check_post(SEED, 1_000);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let arith = |name: &str| run.arith.iter().find(|(n, _)| n == name).map(|(_, t)| t.clone()).unwrap_or_default();
    assert!(arith("fuzz").starts_with("4 families × 1000 paths, seed 0x905700015eed0001"), "{run:?}");
    assert!(arith("fuzz").contains("valid events refused 0, postings or totals differing from the oracle 0, pathwise"));
    assert!(arith("fuzz twins").contains("totals changed 0"), "{run:?}");
    assert!(arith("fuzz planted").contains("of 16 kinds: accepted 0, refused with another code 0, book changed 0"));
    let known: Vec<&str> =
        run.arith.iter().filter(|(n, _)| n.starts_with("known ")).map(|(_, t)| t.as_str()).collect();
    assert_eq!(known.len(), 4, "{known:?}");
    let known = known.join("\n");
    for want in [
        "book NPV $181.8182 = recognized $100.0000 + settlement residual $81.8182",
        "the split convention 100 + 100/1.1 would give $190.9091, $9.0909 too much",
        "kept as 2000000000/11 quanta",
        "then $200 paid on day 365: NPV $181.8182 each time",
        "both book $181.8182 with the same cash PV",
        "posts 100 + 60 + 40 = 200",
    ] {
        assert!(known.contains(want), "{want}\n{known}");
    }
    assert_eq!(run.arith.iter().filter(|(n, _)| n == "not built").count(), 1);

    // The calibration and monitor fixtures. A Python copy on the same random numbers gave these counts.
    let strata = arith("monitor strata");
    for want in ["whole Calibrated (391100 to 535700", "Miscalibrated (224100 to 391800", "Miscalibrated (518100 to 712300"]
    {
        assert!(strata.contains(want), "{want}\n{strata}");
    }
    assert!(arith("monitor delay").contains("settle last: 38 of 1000 campaigns"), "{run:?}");
    let controls = arith("monitor delay controls");
    assert!(controls.contains("controls: 1000 of 1000 when") && controls.contains("198 of 200 with"), "{controls}");
    let multi = arith("monitor multi");
    assert!(multi.contains("an alarm in 0 of 100 programs") && multi.contains("each family: 89 of 100"), "{multi}");
    // A monitor that reads the outcomes as they come in breaks its budget, and nothing else.
    let mut hasty = xtask::CheckRun::default();
    xtask::post_monitor::legs(&mut hasty, SEED, &xtask::post_monitor::as_they_come_in);
    let names: Vec<&str> = hasty.violations.iter().map(|v| v.name).collect();
    assert_eq!(names, ["FalseAlarmBudgetExceeded"], "{:?}", hasty.violations);

    // A book that accepts every event: each planted invalid event is named.
    let party = PartyOrProject::Project(fconc_core::blake3::hash_bytes(b"planted"));
    let (from, to) = (fconc_core::time::ConcreteTime::from_micros(0), fconc_core::time::ConcreteTime::from_micros(1));
    let stranger = ExposureKey::new(fconc_core::blake3::hash_bytes(b"x"), LossComponent::Delay, from, to, party);
    let stranger = stranger.unwrap().id();
    let lenient = move |book: &mut ExposureBook, e: EconomicEvent| book.apply(e).or(Ok(stranger));
    let neg = check_post_with(SEED, 100, &lenient, &snapshot);
    assert!(!neg.violations.is_empty());
    assert!(
        neg.violations.iter().all(|v| v.code == "GATE-POST-01" && v.name == "InvalidEventAccepted" && v.exit == 8),
        "{:?}",
        neg.violations
    );

    // A reading that books each settlement by the split convention, d(t₁)·(L − m): named by the identity, the oracle,
    // the recognition-date twins and FX-DISC-01.
    let split = |book: &ExposureBook| -> Snapshot {
        let mut s = snapshot(book);
        let mut residual = Rational::ZERO;
        for (_, rows) in s.exposures.values_mut() {
            for k in 1..rows.len() {
                if rows[k].kind == PostingKind::Settle {
                    // The last valuation m = before / d(previous), carried at the settlement's factor.
                    let carried = rows[k].before.checked_mul(rows[k].factor).unwrap();
                    let carried = carried.checked_div(rows[k - 1].factor).unwrap();
                    rows[k].delta = rows[k].cash.checked_sub(carried).unwrap();
                    residual = residual.checked_add(rows[k].delta).unwrap();
                }
            }
        }
        s.totals[3] = residual;
        s
    };
    let neg = check_post_with(SEED, 100, &|book, e| book.apply(e), &split);
    let names: std::collections::BTreeSet<&str> = neg.violations.iter().map(|v| v.name).collect();
    let named =
        ["PathIdentityBroken", "PostingDiffersFromOracle", "RecognitionDateChangedTotals", "KnownAnswerMismatch"];
    assert_eq!(names, named.into_iter().collect(), "each of the four must be named, and nothing else");
    let disc = neg.violations.iter().find(|v| v.name == "KnownAnswerMismatch").map(|v| v.detail.clone());
    assert!(disc.is_some_and(|d| d.contains("FX-DISC-01: NPV $190.9091")), "{:?}", neg.violations);
    record_pair("GATE-POST-01", "gate-post-01", &SOURCES, &run, &neg);
}

/// GATE-KILN-SPECIES-01, M0 leg (P3A §14.4, §14.9; IR-22): Eq. H-3 as P2, P3A and App D state it, against
/// fconc_core::kiln; KAT-KILN-03/04; the element-closure fuzz; the carbon records of the ledger. Five planted records
/// are each named: App D's MgO constant drifting to the molar 1.0919, Eq. H-3 computed on the molar path, a capture that
/// deletes its CO₂, coal reported as biomass, and carbon records that leave out what went into the air.
#[test]
fn gate_kiln_species_01_formula_kats_and_closure() {
    use fconc_core::kiln::{Calcination, CarbonateFeed, ClinkerChemistry, H3Factor};
    use fconc_core::units::Rational;
    use fconc_core::units::measure::Co2Origin;
    use fconc_ledger::conservation::carbon::{CarbonState, report};
    use xtask::kiln_gate::carbon::{RECORDS, check_carbon, check_carbon_with};
    use xtask::kiln_gate::{FORMULA_SOURCES, Kiln, SEED, SOURCES, check_kiln, check_kiln_with};
    let texts: Vec<(&str, String)> =
        FORMULA_SOURCES.iter().map(|p| (*p, std::fs::read_to_string(root().join(p)).unwrap())).collect();
    let mut run = check_kiln(SEED, 1_000, &texts);
    let plan = std::fs::read_to_string(root().join(RECORDS)).unwrap();
    check_carbon(&mut run, SEED, 200, &plan);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "sum 0, runs whose carbon does not add up to the carbon that went in 0",
        "have the fields of P3C §24.4, and SpeciesMass takes its 5 directions",
        "as records: 120.003 kg carbon",
        "43.97 kg CO₂ emitted and 395.74 kg stored, each equal to fconc_core::kiln",
        "parses to one tree: EF_cli = (CaO − ncCaO) × 0.785 + (MgO − ncMgO) × 1.092",
        "CO₂/CaO 0.784799 → 0.785, CO₂/MgO 1.09193 → 1.092",
        "Ca 40.08 gives 0.784771 and fails",
        "Eq. H-3 0.52663 t/t, the molar path 0.52650 t/t",
        "SRM 2686a Eq. H-3 555.63 kg/t; 1 mass-% ncMgO gives 544.71 kg/t, Δ −0.01092 t/t codified, exactly, and \
         −0.010919 t/t molar",
        "the physical path emits 2.354 kg CO₂/t less",
        "feed A 2.038 GJ/t calcite-derived duty, 0.50298 t/t physical calcite CO₂, H-3 CaO term 0.50311",
        "feed B (ncCaO 6.409%) 1.834 GJ/t, 0.45268 physical, 0.45280 regulatory",
        "1000 kg CaCO₃ at extent 1 to 560.29 kg CaO + 439.71 kg CO₂, carbon 120.003 kg",
        "capture 0.9 stores 395.74 kg CO₂ and the stack falls by 395.74 kg",
        "planted impossible inputs of 10 kinds: accepted 0, refused with another code 0",
        "FX-CONS-SCALE-01: 1007 in, 1000 out kept raw",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();
    let calcine = |f: CarbonateFeed, a: Rational, b: Rational, c: Rational| f.calcine_and_capture(a, b, c);
    let real = Kiln { h3: &ClinkerChemistry::h3_factor, model: &ClinkerChemistry::carbonate_model, calcine: &calcine };

    // App D's MgO constant drifts to the molar 1.0919: the formula identity names it, and nothing else fails.
    let mut drifted = texts.clone();
    for (p, t) in &mut drifted {
        if p.ends_with("APP_D_lead.md") {
            *t = t.replace("ncMgO)·1.092", "ncMgO)·1.0919");
        }
    }
    assert_ne!(drifted, texts);
    let neg = check_kiln_with(SEED, 100, &drifted, &real);
    assert_eq!(names(&neg), ["H3FormulaDiverges"].into_iter().collect(), "{:?}", neg.violations);
    assert!(neg.violations[0].detail.contains("APP_D_lead.md:75"), "{:?}", neg.violations);

    // Eq. H-3 computed on the molar path (the two routes mixed, ADR-KILN-06): the fuzz and KA-CON-21 name it.
    let molar = |c: ClinkerChemistry| {
        c.carbonate_model().map(|m| H3Factor { cao_term: m.calcite_co2, mgo_term: m.magnesite_co2, total: m.gross_co2 })
    };
    let neg = check_kiln_with(SEED, 100, &texts, &Kiln { h3: &molar, model: real.model, calcine: real.calcine });
    let want = ["H3FormulaDiverges", "KnownAnswerMismatch"].into_iter().collect();
    assert_eq!(names(&neg), want, "{:?}", neg.violations);

    // A capture that deletes the CO₂ it stores: the oracle, the element closure and FX-KILN-CAPTURE-01 name it.
    let deleting = |f: CarbonateFeed, a: Rational, b: Rational, c: Rational| {
        f.calcine_and_capture(a, b, c)
            .map(|k| Calcination { stored_co2_kg: Rational::ZERO, stored_carbon_kg: Rational::ZERO, ..k })
    };
    let neg = check_kiln_with(SEED, 100, &texts, &Kiln { h3: real.h3, model: real.model, calcine: &deleting });
    let want: std::collections::BTreeSet<&str> =
        ["ElementBalanceBroken", "KilnDiffersFromOracle", "KnownAnswerMismatch"].into_iter().collect();
    assert_eq!(names(&neg), want, "{:?}", neg.violations);

    // Coal reported as biomass, which would flatter every plant: only the gate's own sum by origin can tell.
    let mut green = CheckRun::default();
    check_carbon_with(&mut green, SEED, 20, &plan, &|chemistry, opening, events, accounts, ledger| {
        report(chemistry, opening, events, accounts, ledger).map(|mut told| {
            for flow in told.flows.iter_mut().filter(|flow| flow.origin == Co2Origin::FossilFuel) {
                flow.origin = Co2Origin::BiogenicFuel;
                flow.basis.origin = Co2Origin::BiogenicFuel;
            }
            told
        })
    });
    assert_eq!(names(&green), ["KilnDiffersFromOracle"].into_iter().collect(), "{:?}", green.violations);

    // Carbon records that leave out what went into the air.
    let mut silent = CheckRun::default();
    check_carbon_with(&mut silent, SEED, 20, &plan, &|chemistry, opening, events, accounts, ledger| {
        report(chemistry, opening, events, accounts, ledger).map(|mut told| {
            told.states.retain(|row| row.state != CarbonState::Gas);
            told
        })
    });
    assert_eq!(names(&silent), want, "{:?}", silent.violations);
    record_pair("GATE-KILN-SPECIES-01", "gate-kiln-species-01", &SOURCES, &run, &neg);
}

/// GATE-SCORE-01, M0 leg in part (P2 §10.7; GPR EM-10): forecast_registry's Brier and quantile scores against the
/// proper-score fixtures. Two planted records are each named: a linear (improper) categorical score, and quantile
/// scores halved (the unfactored convention mixed in).
#[test]
fn gate_score_01_brier_propriety_and_crps_convergence() {
    use fconc_core::units::Rational;
    use fconc_ledger::forecast_registry::{
        BinaryForecast, CategoricalForecast, CentralInterval, QuantileForecast, WisForecast,
    };
    use xtask::score_gate::{SEED, SOURCES, Scores, check_score, check_score_with};
    let run = check_score(SEED, 500);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "1326 truths on the 1326-point 3-outcome grid, minimum elsewhere or tied 0",
        "51 truths on the 51-point 2-outcome grid, minimum elsewhere or tied 0",
        "2 × mean pinball at y = 0 is 0.2467282, 0.2359120, 0.2339273 for K = 9, 99, 999, falling to the analytic \
         CRPS 0.2336950",
        "falling to 0.6024414",
        "the same at K = 99, K = 999 and analytic",
        "20 improper registrations of 20 kinds: registered 0, refused with another code 0",
        "from twice the binary Brier score 0; valid forecasts refused 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();

    // A linear score, 1 − p(y): improper, since a vertex beats the truth. Named by propriety and by the oracle.
    let linear = |f: &CategoricalForecast, y: usize| {
        f.brier(y).and_then(|_| Rational::ONE.checked_sub(f.probabilities()[y]))
    };
    let s = Scores {
        quantile: &QuantileForecast::score,
        wis: &WisForecast::score,
        winkler: &CentralInterval::winkler,
        categorical: &linear,
        binary: &BinaryForecast::brier,
    };
    let neg = check_score_with(SEED, 100, &s);
    let want = ["ScoreDiffersFromOracle", "ScoreNotProper"].into_iter().collect();
    assert_eq!(names(&neg), want, "{:?}", neg.violations);

    // Quantile scores halved: the factor-2 convention lost. Named by FX-SCORE-CRPS-01, the oracle and the WIS identity.
    let halved = |f: &QuantileForecast, y: Rational| f.score(y).and_then(|v| v.checked_div(Rational::integer(2)));
    let s = Scores {
        quantile: &halved,
        wis: &WisForecast::score,
        winkler: &CentralInterval::winkler,
        categorical: &CategoricalForecast::brier,
        binary: &BinaryForecast::brier,
    };
    let neg = check_score_with(SEED, 100, &s);
    let want = ["KnownAnswerMismatch", "ScoreDiffersFromOracle"].into_iter().collect();
    assert_eq!(names(&neg), want, "{:?}", neg.violations);
    assert!(neg.violations.iter().any(|v| v.detail.contains("FX-SCORE-CRPS-01")), "{:?}", neg.violations);
    record_pair("GATE-SCORE-01", "gate-score-01", &SOURCES, &run, &neg);
}

/// GATE-CLAIM-01, M0 leg in part (P2 §7, §11.5; GPR EM-05, EM-06; IR-15): the ADR-CLAIM-03 order, NL-1/NL-2 on
/// generated provenance DAGs, NL-9 admission, and the FX-EVID-NL1/FX-ORIGIN known answers against fconc_core::claim.
/// Three planted records are each named: NL-1 as "the weakest input's class" (the rule P2 rejects), Shadow treated as
/// a synthetic target (the one-axis model ADR-CLAIM-09 rejects), and a summary that assumes the UnmodeledRisk wrapper
/// (INV-ENV-1).
#[test]
fn gate_claim_01_no_laundering_on_generated_dags() {
    use fconc_core::claim::{
        AssessedEvidence, EpistemicSummary, Evidence, EvidenceOrigin, EvidenceUse, ExecutionMode, SummaryContext,
        TransformKind,
    };
    use xtask::claim_gate::{Claims, SEED, SOURCES, check_claim, check_claim_with};
    let run = check_claim(SEED, 5_000);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "on 8 classes, 64 pairs and 512 triples, meet equals the greatest lower bound found by search",
        ": 0 breaks; pass rule: 0",
        "NL-1: 5000 DAGs",
        "from xtask's propagation 0, valid derivations refused 0",
        "misjudged 0",
        "accepted or refused outside the broken set 0",
        "accepted 0, refused with another code 0",
        "FX-EVID-NL1-01: mass / density from two Measured leaves is Derived; a planted Measured label refuses 201",
        "admitted at 20 °C inside its 5–35 °C support, refused 208 at 40 °C",
        "a synthetic cylinder cannot calibrate a real sensor (407)",
        "cannot enter a forecast's day-1 information set (206)",
        "INV-ENV-1: ",
        "differing from INV-ENV-1 as P2.md:1469 states it 0; pass rule: 0",
        "gives exactly class_below_modelled_calibrated, world_not_real",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();

    // NL-1 as "the class of the weakest input" alone: every transform's ceiling dropped (a Copy keeps the input class).
    let weakest = |_: TransformKind, inputs: &[&Evidence], at, v| Evidence::derive(TransformKind::Copy, inputs, at, v);
    let evaluate = &EpistemicSummary::evaluate;
    let neg = check_claim_with(SEED, 500, &Claims { derive: &weakest, admit: &Evidence::admit, summary: evaluate });
    let want = ["DerivationDiffersFromOracle", "InvalidDerivationAccepted", "KnownAnswerMismatch"];
    assert!(want.iter().all(|w| names(&neg).contains(w)), "{:?}", neg.violations);
    assert!(neg.violations.iter().any(|v| v.detail.contains("FX-EVID-NL1-01")), "{:?}", neg.violations);

    // Shadow conflated with a synthetic target: synthetic ancestry then calibrates real material in Shadow (NL-9).
    let one_axis = |e: &Evidence, u: &EvidenceUse<'_>| {
        let target = if u.mode == ExecutionMode::Shadow { EvidenceOrigin::Synthetic } else { u.target_origin };
        e.admit(&EvidenceUse { target_origin: target, ..*u })
    };
    // About one use in a thousand is a Shadow use broken by synthetic ancestry alone, so this run is longer.
    let s = Claims { derive: &Evidence::derive, admit: &one_axis, summary: evaluate };
    let neg = check_claim_with(SEED, 20_000, &s);
    let want = ["AdmissionDiffersFromOracle", "KnownAnswerMismatch"].into_iter().collect();
    assert_eq!(names(&neg), want, "{:?}", neg.violations);
    assert!(neg.violations.iter().any(|v| v.detail.contains("FX-ORIGIN-01")), "{:?}", neg.violations);

    // A summary that assumes the UnmodeledRisk wrapper is present: decision-grade without one (INV-ENV-1).
    let assumed = |a: &[AssessedEvidence<'_>], ctx: SummaryContext| {
        EpistemicSummary::evaluate(a, SummaryContext { risk_present: true, ..ctx })
    };
    let s = Claims { derive: &Evidence::derive, admit: &Evidence::admit, summary: &assumed };
    let neg = check_claim_with(SEED, 500, &s);
    assert_eq!(names(&neg), ["SummaryDiffersFromOracle"].into_iter().collect(), "{:?}", neg.violations);
    record_pair("GATE-CLAIM-01", "gate-claim-01", &SOURCES, &run, &neg);
}

/// GATE-CLAIM-01's records (P2 §7.3 ADR-CLAIM-10; NL-3, NL-7, NL-12, NL-14, G-UU, G-ABS): six claims for each of 91 cement
/// plants from EPA's own files, and one for each of 12 without a report, have the ids that the Python reference gave
/// them. A verification that upgrades the claim it checks, an adoption taken as evidence, a decision on a claim that
/// hides what it leaves out, "none found" by nobody who looked, a claim used outside its support, one report counted
/// twice, a changed figure and a measurand as text are named.
#[test]
fn gate_claim_01_records_of_the_cement_plants_and_their_acts() {
    use fconc_core::claim::EvidenceClassKind;
    use fconc_core::claim_record::{Adoption, Claim, Method, Principal, Reading};
    use fconc_core::conf::ConfLabel;
    use fconc_core::time::ConcreteTime;
    use fconc_core::units::exact::Rational;
    use fconc_core::uu::{CheckResult, CombineRule, Key, Outcome, UnmodeledRisk, UuComponent};
    use xtask::claim_gate::SEED;
    use xtask::claim_gate::records::{
        ANSWER, Acts, PLANTS, SOURCE, TABLE, check_graphs, check_kilns, check_names,
    };
    let bytes = |path: &str| std::fs::read(root().join(path)).unwrap();
    let (table, answer, plants) = (bytes(TABLE), bytes(ANSWER), bytes(PLANTS));
    let kilns = |table: &[u8], answer: &[u8], acts: &Acts<'_>| {
        let mut run = CheckRun::default();
        check_kilns(&mut run, table, answer, &plants, acts);
        run
    };
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();
    let run = kilns(&table, &answer, &Acts::REAL);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let said = |name: &str| run.arith.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("{name}")).1.clone();
    assert_eq!(said("kiln claims: the id is the reference's"), "546 tried, 0 wrong; pass rule: 0");
    assert_eq!(said("kiln claims: the id of a plant without a report"), "12 tried, 0 wrong; pass rule: 0");
    assert_eq!(said("kiln claims: the bytes of the records about no plant"), "1 tried, 0 wrong; pass rule: 0");
    assert_eq!(said("kiln claims: the row in EPA's answer says so"), "273 tried, 0 wrong; pass rule: 0");
    assert_eq!(said("acts: one report counted twice refuses 243"), "91 tried, 0 wrong; pass rule: 0");
    assert_eq!(said("acts: a verification with a blank field refuses 232"), "364 tried, 0 wrong; pass rule: 0");
    assert_eq!(said("acts: a claim without its unmodeled risk cannot be adopted (402)"), "91 tried, 0 wrong; pass rule: 0");
    assert_eq!(said("acts: no report makes no zero (207)"), "12 tried, 0 wrong; pass rule: 0");
    assert_eq!(said("acts: only a search may say that there is none (209)"), "4 tried, 0 wrong; pass rule: 0");

    // An agent's own word is recorded as if a program had found it.
    let trusting = |claim: &Claim, reading: Reading| {
        claim.verify_against_source(Reading { method: Method::FoundByProgram("anyone".to_owned()), ..reading })
    };
    let neg = kilns(&table, &answer, &Acts { verify: &trusting, ..Acts::REAL });
    assert_eq!(names(&neg), ["ActMisjudged", "RecordDiffersFromReference"].into_iter().collect(), "{neg:?}");
    // An adoption counts as evidence (NL-3).
    let signed = |claim: &Claim, class: EvidenceClassKind, adoptions: &[Adoption]| {
        if adoptions.is_empty() { claim.may_be_called(class, adoptions) } else { Ok(()) }
    };
    let neg = kilns(&table, &answer, &Acts { may_be_called: &signed, ..Acts::REAL });
    assert_eq!(names(&neg), ["ActMisjudged"].into_iter().collect(), "{neg:?}");
    // A decision that fills in the missing risk by itself (G-UU dropped).
    let quiet = |claim: &Claim, decision: &str, who: Principal, at: ConcreteTime| {
        let robustness = CheckResult { check: Key(claim.id().digest()), outcome: Outcome::Passed };
        let risk =
            UnmodeledRisk::new(vec![UuComponent::NotDecisionRelevant { robustness }], CombineRule::NotCombinable)?;
        let claim = if claim.risk().is_none() { claim.clone().with_risk(risk)? } else { claim.clone() };
        claim.adopt(decision, who, at)
    };
    let neg = kilns(&table, &answer, &Acts { adopt: &quiet, ..Acts::REAL });
    assert_eq!(names(&neg), ["ActMisjudged"].into_iter().collect(), "{neg:?}");
    assert!(neg.violations.iter().all(|v| v.detail.contains("402")), "{neg:?}");
    // Nobody looked, and yet there is none (G-ABS dropped).
    let sure = |claim: &Claim| claim.says_none().or(Ok(Rational::from_integer(1)));
    let neg = kilns(&table, &answer, &Acts { says_none: &sure, ..Acts::REAL });
    assert_eq!(names(&neg), ["ActMisjudged"].into_iter().collect(), "{neg:?}");
    assert!(neg.violations.iter().all(|v| v.detail.contains("209")), "{neg:?}");
    // One figure of EPA's answer changed by a kilogram, in a file of the same shape.
    let changed = String::from_utf8(answer.clone()).unwrap().replacen("\"378153.8\"", "\"378153.801\"", 1);
    assert_ne!(changed.as_bytes(), answer.as_slice());
    let neg = kilns(&table, changed.as_bytes(), &Acts::REAL);
    assert_eq!(names(&neg), ["RecordDiffersFromReference"].into_iter().collect(), "{neg:?}");

    let graphs = |acts: &Acts<'_>| {
        let mut run = CheckRun::default();
        check_graphs(&mut run, SEED, 2_000, acts);
        run
    };
    assert!(graphs(&Acts::REAL).violations.is_empty(), "{:?}", graphs(&Acts::REAL).violations);
    // Any two claims count as independent (NL-14 dropped).
    let apart = |_: &[&Claim]| Ok(());
    let neg = graphs(&Acts { independent: &apart, ..Acts::REAL });
    assert_eq!(names(&neg), ["LineageDiffersFromOracle"].into_iter().collect(), "{neg:?}");
    // The check of a claim forgets who may read the source (NL-7 dropped).
    let open = |claim: &Claim, reading: Reading| {
        claim.verify_against_source(Reading { label: ConfLabel::public(), ..reading })
    };
    let neg = graphs(&Acts { verify: &open, ..Acts::REAL });
    assert_eq!(names(&neg), ["LineageDiffersFromOracle"].into_iter().collect(), "{neg:?}");

    // A claim holds wherever somebody would like to use it (208 dropped).
    let neg = graphs(&Acts { holds_at: &|_, _| Ok(()), ..Acts::REAL });
    assert_eq!(names(&neg), ["LineageDiffersFromOracle"].into_iter().collect(), "{neg:?}");
    assert!(neg.violations.iter().all(|v| v.detail.contains("208")), "{neg:?}");

    let text = |extra: Option<&str>| {
        let mut files = vec![(SOURCE.to_owned(), bytes(SOURCE))];
        files.extend(extra.map(|line| ("crates/a/src/lib.rs".to_owned(), line.as_bytes().to_vec())));
        let mut run = CheckRun::default();
        check_names(&mut run, &files);
        run
    };
    assert!(text(None).violations.is_empty(), "{:?}", text(None).violations);
    let neg = text(Some("pub struct Claim {\n    pub metric_key: String,\n}\n"));
    assert_eq!(names(&neg), ["MeasurandIsText"].into_iter().collect(), "{neg:?}");
    assert!(neg.violations[0].detail.contains("crates/a/src/lib.rs:2"), "{neg:?}");
}

/// GATE-LEDGER-01, M0 leg in part (P2.md:1823; GPR A13; IR-23): the journal, CAS and MMR against `fconc-verify`, which
/// is written from CONTRACT.md, the durable store, the archive and the conserved Sim projection. The planted record is a
/// replay that derives its expected checkpoint from the rows it checks: a stale checkpoint and another cell's
/// checkpoint then get through, and are named.
#[test]
fn gate_ledger_01_rebuilt_projection_matches_and_planted_breaks_exit_8() {
    use xtask::ledger_gate::{SEED, SOURCES, check_ledger, check_ledger_with, self_trusting_replay};
    let run = check_ledger(SEED, 300);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "300 journals, seed",
        "checkpoints differing from fconc-verify's 0, bodies 0, indexes 0, rows not canonical 0",
        "valid journals or stores refused 0",
        "a stale checkpoint ",
        "a forged break in the previous-digest links ",
        "a forged row with a lower epoch ",
        "accepted 0, wrong code 0, accepted by fconc-verify 0",
        "3 durable stores",
        "3 archives published twice and restored; rebuilds differing from the live journal 0",
        "a flipped bit in an archive file ",
        "1 conserved journals",
        "inventory differing 0; planted stores and records refused 222 (exit 8): 7/7",
        "an empty journal checkpoints seq 0",
        "mismatches 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();
    let neg = check_ledger_with(SEED, 300, &self_trusting_replay);
    assert_eq!(names(&neg), ["PlantedBreakAccepted"].into_iter().collect(), "{:?}", neg.violations);
    for what in ["a stale checkpoint was accepted", "another cell's checkpoint was accepted"] {
        assert!(neg.violations.iter().any(|v| v.detail.contains(what)), "{what}: {:?}", neg.violations);
    }
    record_pair("GATE-LEDGER-01", "gate-ledger-01", &SOURCES, &run, &neg);
}

/// GATE-CRASH-01, M0 journal-and-CAS leg in part (P2.md:1835; GPR A20; IR-23): a real writer process killed
/// mid-publish, then classified, recovered and verified. The planted record is a recovery that quarantines nothing:
/// the first interrupted store then fails to verify, and is named. A writer is also killed after each of its steps, and
/// every state that a power failure may leave there is recovered; without any one needed flush, one of them fails.
#[test]
fn gate_crash_01_killed_writer_recovers_to_the_prior_or_new_frontier() {
    use xtask::crash_gate::points::check_points;
    use xtask::crash_gate::{SEED, SOURCES, check_crash, check_crash_with};
    let exe = std::path::Path::new(env!("CARGO_BIN_EXE_xtask"));
    let (mut run, seen) = check_crash(SEED, 60, exe);
    let stops = check_points(&mut run, SEED, 20, exe);
    assert!(run.violations.is_empty(), "{:?}\n{seen}\n{stops}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "60 kills (SIGKILL) of `xtask crash-writer`",
        "(false Corruption), or not by fconc-verify too, 0, frontiers neither the last acknowledged nor its successor 0",
        "recoveries, verifies or reopens refused 0",
        "at least one kill left an interrupted publication: yes",
        "by fconc-verify: refused 0",
        "refused 239 (exit 8): 3/3",
        "at least 23 after each of the 16 kinds of step",
        "recovery is not what the step implies 0; pass rule: at least 20, 0",
        "without an uncommitted byte 0; pass rule: 0",
        "some state fails: 9 of 9; pass rule: all",
    ] {
        assert!(all.contains(want), "{want}\n{all}\n{seen}\n{stops}");
    }
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();
    let (neg, seen) = check_crash_with(SEED, 60, exe, &|_, _| Ok(()));
    assert!(names(&neg).contains("RecoveryFailed"), "{:?}\n{seen}", neg.violations);
    record_pair("GATE-CRASH-01", "gate-crash-01", &SOURCES, &run, &neg);
}

/// GATE-CONF-LATTICE-01 (P2.md:329; ADR-CLAIM-08; GPR EM-07): the product confidentiality label against xtask's
/// bitmask model, a 10^5-pair property test, FX-CONF-JOIN-01 and FX-CONF-FENCE-01. Two planted joins are each named:
/// one that keeps only the left side's restrictions, and MNPI treated as a universal top (the alternative ADR-CLAIM-08
/// rejects, because it drops the desk and tenant compartments).
#[test]
fn gate_conf_lattice_01_union_join_never_adds_a_reader() {
    use fconc_core::conf::{ConfLabel, RestrictionTag};
    use xtask::conf_gate::{Lattice, SEED, SOURCES, check_conf, check_conf_with};
    let run = check_conf(SEED, 20_000);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "joins or orders differing from xtask's bitmask model 0, broken commutativity, associativity, idempotence or \
         least upper bound 0",
        "readers(a ∨ b) ≠ readers(a) ∩ readers(b) 0; restricted_population true on 62 labels",
        "20000 seeded label pairs",
        "joins that add a reader 0, readers differing from the members' intersection 0",
        "each representable with intersected readers: 4/4; an empty intersection represented: true",
        "blank reason refused 408 (exit 7): 4/4; a matching act lowers: true; a raise needs no act: true",
        "fixture mismatches 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();
    let left_only = |a: &ConfLabel, b: &ConfLabel| {
        let mut j = a.join(b);
        if !a.compartments.is_empty() {
            j.restrictions.clone_from(&a.restrictions);
        }
        j
    };
    let neg = check_conf_with(SEED, 2_000, &Lattice { join: &left_only, readers: &ConfLabel::readers });
    for want in ["JoinDiffersFromModel", "LatticeLawBroken", "JoinAddedReader"] {
        assert!(names(&neg).contains(want), "{want}: {:?}", neg.violations);
    }
    let mnpi_top = |a: &ConfLabel, b: &ConfLabel| {
        let j = a.join(b);
        if j.restrictions.iter().any(|r| matches!(r, RestrictionTag::Mnpi { .. })) {
            ConfLabel::of([], j.restrictions.iter().copied())
        } else {
            j
        }
    };
    let neg = check_conf_with(SEED, 2_000, &Lattice { join: &mnpi_top, readers: &ConfLabel::readers });
    for want in ["JoinDiffersFromModel", "JoinAddedReader", "RestrictedPopulationWrong"] {
        assert!(names(&neg).contains(want), "{want}: {:?}", neg.violations);
    }
    record_pair("GATE-CONF-LATTICE-01", "gate-conf-lattice-01", &SOURCES, &run, &neg);
}

/// GATE-REG-05, M0 toy (P3C.md:833; ADR-REG-02; GPR R09): Kleene tables, the exhaustive 3^9 table against a min/max
/// reference, and FX-REG-TRI-01's five cases at two valid dates and two record times. The planted record is the rule
/// ADR-REG-02 withdrew, which grouped repealed paths with unverified ones and never produced No.
#[test]
fn gate_reg_05_kleene_paths_and_the_five_cases() {
    use fconc_core::status::{IndeterminateReason, Tri, binds_of};
    use xtask::reg_gate::{SOURCES, check_reg_tri, check_reg_tri_with};
    let run = check_reg_tri();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "and3 and or3 on all 9 value pairs against min and max, reasons included: mismatches 0",
        "19683 of them the 3 × 3 table (3⁹)",
        "the minimum over conditions: mismatches 0",
        "5 cases × 2 valid dates × 2 record times = 20 bindings against ADR-REG-02's expected values: mismatches 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let never_no = |paths: &[Vec<Tri>]| match binds_of(paths) {
        Tri::No => Tri::Indeterminate(IndeterminateReason::MissingFacts),
        other => other,
    };
    let neg = check_reg_tri_with(&never_no);
    let names: std::collections::BTreeSet<&str> = neg.violations.iter().map(|v| v.name).collect();
    assert_eq!(names, ["KleeneTableMismatch"].into_iter().collect(), "{:?}", neg.violations);
    record_pair("GATE-REG-05", "gate-reg-05", &SOURCES, &run, &neg);
}

/// GATE-UU-01, M0 toy (P2.md:338; ADR-CLAIM-06; OPEN-CLAIM-2): FX-UU-GT-01's expectations and seeded samples,
/// FX-UU-GT-02/03's admissions and FX-UU-COMBO-01's wrapper. Two planted records are named: an admission that ignores
/// the stationarity check, and a renderer that drops the last component.
#[test]
fn gate_uu_01_good_turing_admission_and_the_wrapper() {
    use fconc_core::uu::{GoodTuringAdmission, GtRegistration, Outcome, UnmodeledRisk, admit_missing_mass};
    use xtask::uu_gate::{SEED, SOURCES, Uu, check_uu, check_uu_with};
    let run = check_uu(SEED, 2_000);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "E[GT] 0.044814, E[M0] 0.044370, bias 0.000444",
        "unregistered taxonomy refused 235 (exit 3): 4/4",
        "one draw gives 1 against E[M0] 0.888889; refused 235 below n_min 30: true",
        "all in the rendered wrapper: true; a rendering without any one refused 402 (exit 3): 4/4",
        "236: 3/3; with a passed check accepted: true",
        "UnionBound of ε 1/100 and bound 1/10 = 11/100, of 3/4 and 1/2 = 1 (capped); MaxOf = 1/10",
        "known answers differing 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();
    let lax = |gt: &GoodTuringAdmission, reg: &[GtRegistration]| {
        let mut g = gt.clone();
        g.stationarity.outcome = Outcome::Passed;
        admit_missing_mass(&g, reg)
    };
    let neg = check_uu_with(SEED, 500, &Uu { admit: &lax, render: &UnmodeledRisk::render });
    assert!(names(&neg).contains("AdmissionMisjudged"), "{:?}", neg.violations);
    let terse = |w: &UnmodeledRisk| {
        let mut lines = w.render();
        lines.pop();
        lines
    };
    let neg2 = check_uu_with(SEED, 500, &Uu { admit: &admit_missing_mass, render: &terse });
    assert!(names(&neg2).contains("RenderedWrapperDropsComponent"), "{:?}", neg2.violations);
    record_pair("GATE-UU-01", "gate-uu-01", &SOURCES, &run, &neg);
}

/// GATE-DETERM-01, M0 toy (P2.md:347; ADR-CLAIM-11; INV-CLAIM-7): FX-DETERM-01 on a signed DOT source approval. The
/// planted record launders a model's suggestion by relabelling an agent or service issuer as an organization.
#[test]
fn gate_determ_01_recorded_never_issued() {
    use fconc_core::determ::{ExternalDetermination, Issuer, Recorded};
    use xtask::determ_gate::{Determ, SOURCES, check_determ, check_determ_with};
    let run = check_determ();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "as the issuer's act: true; it applies to its own scope, subject and conditions: true",
        "the expired approval refused 234: 6/6",
        "an unverified source refused 233: 3/3",
        "still as known before the record time: 3/3; the eight flags verified false in every rendering: 2/2",
        "mismatches 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let laundered = |mut d: ExternalDetermination| {
        if let Issuer::Agent(k) | Issuer::Service(k) = d.issuer {
            d.issuer = Issuer::Organization(k);
        }
        d.record()
    };
    let neg = check_determ_with(&Determ { record: &laundered, applies: &Recorded::applies });
    let names: std::collections::BTreeSet<&str> = neg.violations.iter().map(|v| v.name).collect();
    assert_eq!(names, ["DeterminationMisjudged"].into_iter().collect(), "{:?}", neg.violations);
    assert!(neg.violations.iter().any(|v| v.detail.contains("an agent's suggestion")), "{:?}", neg.violations);
    record_pair("GATE-DETERM-01", "gate-determ-01", &SOURCES, &run, &neg);
}

/// GATE-ID-CONF-01 (P2.md:891; ADR-ID-08; GPR EM-22): the identity evidence score against xtask's formula on random
/// sets, and FX-ID-CONF-01..06's worked answers. The planted record counts every copy as its own cluster, the error
/// ADR-ID-08 names ("copies of one disclosure multiplied certainty").
#[test]
fn gate_id_conf_01_identity_evidence_score() {
    use fconc_core::blake3::ContentHash;
    use fconc_core::identity::{ClusterId, Disposition, IdentityEvidence, IdentityFacet, score};
    use fconc_core::time::ConcreteTime;
    use xtask::id_gate::{SEED, SOURCES, check_id_conf, check_id_conf_with};
    let run = check_id_conf(SEED, 20_000);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "scores or states differing from xtask's formula 0;",
        "a stronger supporting item that lowered one 0;",
        "+ DOT id 0.89, + GHGRP id 0.956; an ECHO copy in the GHGRP cluster leaves 0.956",
        "Conflicted at 0.5545; FX-ID-CONF-06: aged 10 y with no disposition Conflicted, c_against 0.42, score 0.5413",
        "lifts it to Known",
        "Link at 10 y 0.933 and at 50 y 0.920 (≥ 0.90); a lone MSHA status record 0.60 at 0 y and 0.22 at 1 y",
        "fixture mismatches 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let independent = |items: &[IdentityEvidence], facet: IdentityFacet, at: ConcreteTime, d: &[Disposition]| {
        let apart: Vec<IdentityEvidence> = items
            .iter()
            .enumerate()
            .map(|(i, e)| IdentityEvidence { cluster: ClusterId(ContentHash([200 - i as u8; 32])), ..*e })
            .collect();
        score(&apart, facet, at, d)
    };
    let neg = check_id_conf_with(SEED, 2_000, &independent);
    let names: std::collections::BTreeSet<&str> = neg.violations.iter().map(|v| v.name).collect();
    assert!(names.contains("ScoreDiffersFromFormula") && names.contains("KnownAnswerMismatch"), "{:?}", neg.violations);
    assert!(neg.violations.iter().any(|v| v.detail.contains("ECHO")), "{:?}", neg.violations);
    record_pair("GATE-ID-CONF-01", "gate-id-conf-01", &SOURCES, &run, &neg);
}

/// GATE-TWIN-IDENT-01, M0 toy (P5B.md:1232; INV-TWIN-7; GPR A02): FX-TWIN-IDENT-01..06. The planted record is the rule
/// P5B amends: variance shrinkage read as identifiability (a posterior under 1% of the diffuse prior's variance
/// upgraded to IdentifiedFunctional), so a tight prior on A's share moves A's status.
#[test]
fn gate_twin_ident_01_identifiability_is_not_contraction() {
    use fconc_core::twin::{DataIdentifiability, GaussianPrior, PosteriorContraction, Problem};
    use fconc_core::units::exact::Rational;
    use xtask::twin_gate::{SOURCES, check_twin_ident, check_twin_ident_with};
    let run = check_twin_ident();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "A + B IdentifiedFunctional, A − B UnidentifiedDirection (-1, 1, 0), A PartiallyIdentifiedSet [800, 1500]",
        "the ±1% share prior narrows A's posterior to sd 20.0 kt, Var(post) against the diffuse prior's Var 0.0016",
        "every status unchanged and every bound scaled exactly: 4/4",
        "and an independent second cluster does not: true",
        "is IdentifiedFunctional with var_ratio 19/20",
        "mismatches 0; pass rule: 0 (6/6 fixtures)",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let shrinkage = |p: &Problem, c: &[Rational], prior: &GaussianPrior| {
        let s = p.identifiability(c).ok()?;
        let post = p.contraction(c, prior).ok()?;
        let sd = PosteriorContraction::value(&post.sd);
        let sd = sd.numerator() as f64 / sd.denominator() as f64;
        if sd * sd / 250_000.0 < 0.01 { Some(DataIdentifiability::IdentifiedFunctional) } else { Some(s) }
    };
    let neg = check_twin_ident_with(&shrinkage);
    let names: std::collections::BTreeSet<&str> = neg.violations.iter().map(|v| v.name).collect();
    assert!(names.contains("StatusMovedByPrior"), "{:?}", neg.violations);
    record_pair("GATE-TWIN-IDENT-01", "gate-twin-ident-01", &SOURCES, &run, &neg);
}

/// GATE-QC-PROT-01, M0 toy algebra (P3B.md:1808; IR-18; GPR D02): FX-QC-AGE-01..03 and the run-out at every registered
/// age. The planted record truncates the run-out at the season end. A second negative, a fixed 28-day run-out (the
/// superseded chain's assumption), is checked here and not recorded.
#[test]
fn gate_qc_prot_01_runout_comes_from_the_protocol() {
    use fconc_core::acceptance::{AcceptanceError, AcceptanceProtocol};
    use fconc_core::time::{ConcreteTime, Span};
    use xtask::qcprot_gate::{DATES, SEED, SOURCES, check_qc_prot, check_qc_prot_with};
    let run = check_qc_prot(SEED, DATES);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "broken 2027-02-28, reported 2027-03-02, horizon 2027-03-02; the test assembles and the criterion evaluates it \
         (single_ok, no trigger) after the season end and inside the horizon: true",
        "horizons by age: 7 d 2026-12-09, 28 d 2026-12-30, 56 d 2027-01-27, 90 d 2027-03-02 (season end 2026-12-01)",
        "exposures truncated 0; horizons other than the later of the protocol's latest report and the season end 0; \
         the latest break accepted and 1 µs later refused 132 (exit 3): 4000/4000",
        "refused 132 (exit 3): at assignment true, at break true",
        "fires IndividualTestDeficiency: true",
        "under the new pin true and when its sample is registered again under it true; under the original protocol \
         the deficiency still fires: true",
        "mismatches 0; pass rule: 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();
    let truncating = |p: &AcceptanceProtocol, c: ConcreteTime, s: ConcreteTime| {
        p.report_horizon(c, s).map(|h| h.min(s)).map_err(AcceptanceError::refusal_code)
    };
    let neg = check_qc_prot_with(SEED, 250, &truncating);
    assert!(names(&neg).contains("ExposureTruncated"), "{:?}", neg.violations);
    let fixed = |p: &AcceptanceProtocol, c: ConcreteTime, s: ConcreteTime| {
        let end = c.checked_add(Span::from_days(28).unwrap()).unwrap().checked_add(p.spec().reporting_lag).unwrap();
        Ok(end.max(s))
    };
    let neg2 = check_qc_prot_with(SEED, 250, &fixed);
    let got = names(&neg2);
    assert!(got.contains("ExposureTruncated") && got.contains("HorizonNotFromProtocol"), "{:?}", neg2.violations);
    record_pair("GATE-QC-PROT-01", "gate-qc-prot-01", &SOURCES, &run, &neg);
}

/// GATE-POST-03, M0 toy (P4.md:1219; IR-14; GPR EM-03, EM-04): FX-EXPO-CHAIN-01, -CLAIM-01 and -PROJ-01 on the
/// exposure book, and FX-CACHE-MUT-01 on the consequence-cache key. The planted record keys money by the retired key
/// (μ, s, N, rule edition, lab-bias member). A second negative, a book that swallows 633, is checked here and not
/// recorded.
#[test]
fn gate_post_03_exposure_identity_and_the_cache_key() {
    use fconc_core::blake3::hash_domain;
    use fconc_core::cachekey::{ConsequenceCacheKey, ConsequenceLaw};
    use fconc_core::econ::{EconomicEvent, ExposureBook};
    use xtask::post03_gate::{SOURCES, check_post_03, check_post_03_with};
    let run = check_post_03();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "3 exposures (one remediation, remeasured 5 times; delay and churn separate, additive); the remediation key \
         again and an overlapping lifetime refused 633 (exit 8) with the book unchanged: 2/2",
        "1 exposure, 3 postings (recognize, remeasure, settle), settled true; the second break's recognition refused \
         633: true",
        "2 exposures, distinct true; a second recognition on one refused 633: true",
        "8 lifecycles (settled and open in each of four families): valid events refused 0",
        "changes the key: 20/20; the trigger-count key moves exactly for the 13 trigger fields: 20/20; the retired \
         key (μ, s, N, rule edition, lab-bias member) is unchanged by 15 of the 20 mutations",
        "get different keys: true",
        "refused 639 (exit 8) and the receipt quarantined: true; the 100× law's own key misses: true",
        "valued under its own full key at 150000: true",
        "refused 639 and quarantined: true; a second value under one full key refused 639 and quarantined: true",
        "mismatches 0 (0 valid events refused); pass rule: 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let names = |r: &CheckRun| r.violations.iter().map(|v| v.name).collect::<std::collections::BTreeSet<&str>>();
    let retired = |l: &ConsequenceLaw| {
        let mut b = Vec::new();
        for v in [l.mean, l.sd, l.lab_bias] {
            b.extend_from_slice(&v.num().to_le_bytes());
            b.extend_from_slice(&v.den().to_le_bytes());
        }
        b.extend_from_slice(&l.tests.to_le_bytes());
        b.extend_from_slice(l.rule_edition.0.as_bytes());
        ConsequenceCacheKey(hash_domain("planted-retired-key", &b))
    };
    let neg = check_post_03_with(&|book, e| book.apply(e), &retired);
    assert!(names(&neg).contains("CacheKeyIncomplete"), "{:?}", neg.violations);
    let swallow = |book: &mut ExposureBook, e: EconomicEvent| match book.apply(e) {
        Err(err) if err.code.number() == 633 => Ok(book.exposures().next().map(|x| x.id()).unwrap()),
        other => other,
    };
    let neg2 = check_post_03_with(&swallow, &ConsequenceLaw::key);
    assert!(names(&neg2).contains("DoubleCountNotRefused"), "{:?}", neg2.violations);
    record_pair("GATE-POST-03", "gate-post-03", &SOURCES, &run, &neg);
}

/// GATE-STACK-01, M0 scan leg (P2.md:1593; ADR-GUARD-02, G-STACK-1): no fconc-wire declaration states a verdict. A
/// clean synthetic file with verdict words only in comments, strings, raw strings and nested comments must pass;
/// the planted record adds `enum Verdict { Compliant, NonCompliant }` and a field `approved`.
#[test]
fn gate_stack_01_no_verdict_types_in_wire() {
    use xtask::stack_gate::{check_stack, wire_files};
    let root = root();
    let paths: Vec<String> =
        wire_files(&root).iter().map(|p| p.strip_prefix(&root).unwrap().display().to_string()).collect();
    let files: Vec<(String, Vec<u8>)> =
        paths.iter().map(|p| (p.clone(), std::fs::read(root.join(p)).unwrap())).collect();
    assert!(files.len() >= 5, "{paths:?}");
    let run = check_stack(&files);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    assert!(all.contains("names stating a verdict (25 words): 0"), "{all}");
    let clean = "/// A compliant mix is approved by its engineer, not by FC.\n\
                 /* nested /* enum Certified { Cleared } */ still a comment */\n\
                 const S: &str = \"enum Verdict { Compliant }\";\n\
                 const R: &str = r#\"struct S { approved: bool }\"#;\n\
                 const Q: char = '\"';\n\
                 pub struct Holder<'a> { pub note: &'a str, pub checked_at: u64 }\n\
                 pub enum CheckOutcome { Pass, Fail(String), Indeterminate { missing: Vec<String> } }\n";
    let mut with_clean = files.clone();
    with_clean.push(("crates/fconc-wire/src/clean.rs".to_owned(), clean.as_bytes().to_vec()));
    let ok = check_stack(&with_clean);
    assert!(ok.violations.is_empty(), "{:?}", ok.violations);
    let planted = "pub enum Verdict { Compliant, NonCompliant }\npub struct Mix { pub approved: bool, pub id: u64 }\n";
    let mut with_planted = with_clean.clone();
    with_planted.push(("crates/fconc-wire/src/planted.rs".to_owned(), planted.as_bytes().to_vec()));
    let neg = check_stack(&with_planted);
    let named: Vec<String> = neg.violations.iter().map(|v| v.detail.clone()).collect();
    assert_eq!(named.len(), 4, "{named:?}");
    for want in ["enum `Verdict`", "variant `Compliant`", "variant `NonCompliant`", "field `approved`"] {
        assert!(named.iter().any(|d| d.contains(want) && d.contains("planted.rs")), "{want}: {named:?}");
    }
    let sources: Vec<&str> = paths.iter().map(String::as_str).collect();
    record_pair("GATE-STACK-01", "gate-stack-01", &sources, &run, &neg);
}

/// GATE-ECON-01, M0 toy (P4.md:1225; ADR-GYM-22; IR-14; GPR EM-19): FX-ECON-BORROW-01, -CONSUME-01, -ATCOST-01,
/// -ENDDRAW-01, -RECON-01 and -ENTITY-01 hold exactly on `fconc_core::boundary`. The planted record values the ledger
/// with the debt outstanding at the horizon left off, so a draw at the window's end raises value: it must fail
/// ENDDRAW-01 and RECON-01 and nothing else. A second negative, every payment counted as value, is checked here
/// and not recorded.
#[test]
fn gate_econ_01_the_economic_boundary() {
    use fconc_core::boundary::{EconomicBoundary, GroupLedger};
    use fconc_core::econ::ExactMoney;
    use fconc_core::refusal::RefusalCode;
    use xtask::econ_gate::{Continuation, SOURCES, check_econ, check_econ_with};
    let run = check_econ();
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "on the curve and a $500 fee: EnterpriseValue -100, EquityValue -100 (each −$500, the fee)",
        "consumed on day 180: EnterpriseValue -20000, EquityValue -20000 (counted once)",
        "sold at cost the same day: operating surplus 0, value 0; sold at cost on day 180: operating surplus 0, value \
         -4000 (the carrying cost)",
        "drawn at the horizon: EnterpriseValue 400, EquityValue 400",
        "on day 180: EnterpriseValue 400, EquityValue 400, group cash 58000 (base 58000), A's cash −$30,000 and B's \
         +$30,000: true",
        "the principal outstanding: EnterpriseValue 700, EquityValue 700; with $3,000 interest instead, \
         EnterpriseValue 700, EquityValue -50, the loan's NPV -750",
        "a payment after the horizon 169: 6/6",
        "mismatches 0; pass rule: 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let code = |e: fconc_core::units::UnitError| e.code;
    type Valued = Result<ExactMoney, RefusalCode>;
    let owed_left_off = move |l: &GroupLedger, b: EconomicBoundary, c: &Continuation| -> Valued {
        let owed = l.terminal(c)?.debt_outstanding.checked_scale(l.horizon().factor()).map_err(code)?;
        l.value(b, c)?.checked_add(&owed).map_err(code)
    };
    let neg = check_econ_with(&owed_left_off);
    let details: Vec<&str> = neg.violations.iter().map(|v| v.detail.as_str()).collect();
    assert!(neg.violations.iter().all(|v| v.name == "BoundaryFixtureFailed"), "{details:?}");
    assert_eq!(details.len(), 3, "{details:?}");
    for want in ["FX-ECON-ENDDRAW-01: EnterpriseValue 750400", "FX-ECON-RECON-01:", "(off-curve loan)"] {
        assert!(details.iter().any(|d| d.contains(want)), "{want}: {details:?}");
    }
    let every_payment = move |l: &GroupLedger, _: EconomicBoundary, c: &Continuation| -> Valued {
        let t = l.terminal(c)?;
        let d = l.horizon().factor();
        t.cash_forward.checked_add(&t.operating_assets).and_then(|x| x.checked_scale(d)).map_err(code)
    };
    let neg2 = check_econ_with(&every_payment);
    assert!(neg2.violations.iter().any(|v| v.detail.contains("FX-ECON-ENDDRAW-01")), "{:?}", neg2.violations);
    record_pair("GATE-ECON-01", "gate-econ-01", &SOURCES, &run, &neg);
}

#[test]
fn int_as_001_runtime_identities_confinement_and_call_site() {
    use xtask::closure_gate::{metadata_for, parse_rows};
    use xtask::runtime_gate::{DOCTOR, check_runtime_ids};
    let root = root();
    let closures = std::fs::read_to_string(root.join("registries/closure.toml")).unwrap();
    let (targets, _) = parse_rows(&closures).unwrap();
    let metadata: Vec<(String, String)> = targets.iter().map(|t| (t.clone(), metadata_for(&root, t).unwrap())).collect();
    let mut files = Vec::new();
    for m in load_members(&root).unwrap().into_iter().filter(|m| m.name.starts_with("fconc-")) {
        for p in source_files(&m.dir) {
            let rel = p.strip_prefix(&root).unwrap().display().to_string();
            files.push((rel, std::fs::read_to_string(&p).unwrap()));
        }
    }
    let pos = check_runtime_ids(&metadata, &files).unwrap();
    assert!(pos.violations.is_empty(), "{:?}", pos.violations);

    // Planted negative: leak `Cx` into fconc-wire production source -> refuses FCONC-REF-513.
    let mut bad_files = files.clone();
    bad_files.push(("crates/fconc-wire/src/planted_leak.rs".to_owned(), "pub fn bad(cx: &Cx) {}\n".to_owned()));
    let neg = check_runtime_ids(&metadata, &bad_files).unwrap();
    assert!(neg.violations.iter().any(|v| v.code == "FCONC-REF-513"), "{:?}", neg.violations);
    // Without the call in `fconc doctor`, or with the call only in a string, nothing reaches the runtime.
    const CALL: &str = "fconc_runtime::doctor_probe()";
    for planted in ["probe()".to_owned(), format!("\"{CALL}\"")] {
        let mut silent = files.clone();
        let doctor = silent.iter_mut().find(|(path, _)| path == DOCTOR).expect("the file of `fconc doctor`");
        assert!(doctor.1.contains(CALL));
        doctor.1 = doctor.1.replace(CALL, &planted);
        let codes: Vec<_> = check_runtime_ids(&metadata, &silent).unwrap().violations.iter().map(|v| v.code).collect();
        assert_eq!(codes, ["FCONC-REF-520"], "{planted}");
    }
    record_pair("INT-AS-001", "int-as-001", &["crates/fconc-runtime/src/lib.rs", DOCTOR], &pos, &neg);
}

#[test]
fn gate_env_01_strict_fmt_env_1_positive_and_planted_negative() {
    use xtask::env_gate::{SOURCES, check_env, check_env_with};
    let root = root();
    let ex_raw = std::fs::read_to_string(root.join("fixtures/env/fx-env-ex-01.json")).unwrap();
    let epi_raw = std::fs::read_to_string(root.join("fixtures/env/fx-env-epi-01.json")).unwrap();
    let pos = check_env(&ex_raw, &epi_raw);
    assert!(pos.violations.is_empty(), "{:?}", pos.violations);
    // Planted negative: permissive decoder that always accepts (admits every corruption).
    let neg = check_env_with(&ex_raw, &epi_raw, &|_| Ok(7));
    assert!(neg.violations.iter().any(|v| v.name == "CorruptedEnvelopeAdmitted"), "{:?}", neg.violations);
    record_pair("GATE-ENV-01", "gate-env-01", &SOURCES, &pos, &neg);
}

#[test]
fn gate_wire_lossless_fq_mass_suite_conf_and_rel_dsr_positive_and_negative() {
    use xtask::rel_dsr_gate::{check_rel_dsr, workflow_files};
    use xtask::wire_gate::{
        FQ_MASS_SOURCES, LOSSLESS_SOURCES, SUITE_CONF_SOURCES, check_fq_mass, check_fq_mass_with, check_suite_conf,
        check_suite_conf_with, check_wire_lossless, check_wire_lossless_with,
    };
    let root = root();

    let wl_pos = check_wire_lossless();
    assert!(wl_pos.violations.is_empty(), "{:?}", wl_pos.violations);
    let wl_neg = check_wire_lossless_with(&|_| Ok(()), &|_| Ok(0));
    assert!(!wl_neg.violations.is_empty());
    record_pair("GATE-WIRE-LOSSLESS-01", "gate-wire-lossless-01", &LOSSLESS_SOURCES, &wl_pos, &wl_neg);

    let fq_pos = check_fq_mass();
    assert!(fq_pos.violations.is_empty(), "{:?}", fq_pos.violations);
    let fq_neg = check_fq_mass_with(&|_, _, _| Ok(()));
    assert!(!fq_neg.violations.is_empty());
    record_pair("GATE-FQ-MASS-01", "gate-fq-mass-01", &FQ_MASS_SOURCES, &fq_pos, &fq_neg);

    let sc_pos = check_suite_conf();
    assert!(sc_pos.violations.is_empty(), "{:?}", sc_pos.violations);
    let sc_neg = check_suite_conf_with(&|_| Ok(()));
    assert!(!sc_neg.violations.is_empty());
    record_pair("GATE-SUITE-CONF-01", "gate-suite-conf-01", &SUITE_CONF_SOURCES, &sc_pos, &sc_neg);

    let rel_src = std::fs::read_to_string(root.join("crates/fconc-verify/src/release.rs")).unwrap();
    let dsr_pos = check_rel_dsr(&workflow_files(&root), Some(&rel_src));
    assert!(dsr_pos.violations.is_empty(), "{:?}", dsr_pos.violations);
    let dsr_neg = check_rel_dsr(&[".github/workflows/ci.yml".to_owned()], Some(&rel_src));
    assert!(dsr_neg.violations.iter().any(|v| v.name == "WorkflowOrForeignRelease"), "{:?}", dsr_neg.violations);
    record_pair("GATE-REL-DSR-01", "gate-rel-dsr-01", &["crates/fconc-verify/src/release.rs"], &dsr_pos, &dsr_neg);
}

#[test]
fn gate_data_avail_data_rights_ref_envelope_and_prov_positive_and_negative() {
    use fconc_core::blake3::hash_bytes;
    use fconc_core::refusal::EffectState;
    use fconc_core::source_availability::FetchOutcome;
    use fconc_core::source_rights::{AuditReport, EffectiveRight, RightKind};
    use xtask::data_avail_gate::{SOURCES as AVAIL_SOURCES, check_data_avail, check_data_avail_with};
    use xtask::data_rights_gate::{SOURCES as RIGHTS_SOURCES, check_data_rights, check_data_rights_with};
    use xtask::prov_gate::check_prov;
    use xtask::ref_envelope_gate::{SOURCES as REF_ENV_SOURCES, check_ref_envelope, check_ref_envelope_with};
    let root = root();

    // 1. GATE-DATA-AVAIL-01: positive + planted negative (classifying HTTP error as TrueZeroRecords).
    let av_pos = check_data_avail();
    assert!(av_pos.violations.is_empty(), "{:?}", av_pos.violations);
    let av_neg = check_data_avail_with(&|resp| {
        if resp.status == 503 {
            Ok(FetchOutcome::TrueZeroRecords { evidence: hash_bytes(b"forged-zero") })
        } else {
            FetchOutcome::classify(resp)
        }
    });
    assert!(av_neg.violations.iter().any(|v| v.detail.contains("FX-DATA-CLOCK-02")), "{:?}", av_neg.violations);
    record_pair("GATE-DATA-AVAIL-01", "gate-data-avail-01", &AVAIL_SOURCES, &av_pos, &av_neg);

    // 2. GATE-DATA-01: positive + planted negative (admitting every request with zero violations).
    let dr_pos = check_data_rights();
    assert!(dr_pos.violations.is_empty(), "{:?}", dr_pos.violations);
    let dr_neg = check_data_rights_with(&|_obs, req| AuditReport {
        operation: req.operation,
        effective: EffectiveRight {
            kind: RightKind::Granted,
            denied: Vec::new(),
            unknown: Vec::new(),
            permissions: Vec::new(),
        },
        violations: Vec::new(),
    });
    assert!(dr_neg.violations.iter().any(|v| v.name == "NegativeControlAdmitted"), "{:?}", dr_neg.violations);
    record_pair("GATE-DATA-01", "gate-data-01", &RIGHTS_SOURCES, &dr_pos, &dr_neg);

    // 3. GATE-REF-01 (envelope leg): positive + planted negative (reporting exit 1 on a refusal code).
    let epi_raw = std::fs::read_to_string(root.join("fixtures/env/fx-env-epi-01.json")).unwrap();
    let ex_raw = std::fs::read_to_string(root.join("fixtures/env/fx-env-ex-01.json")).unwrap();
    let re_pos = check_ref_envelope(&epi_raw, &ex_raw);
    assert!(re_pos.violations.is_empty(), "{:?}", re_pos.violations);
    let re_neg = check_ref_envelope_with(&epi_raw, &ex_raw, &|c| {
        if c.number() == 131 {
            (1, EffectState::NoEffect)
        } else {
            (c.exit(), c.effect_state())
        }
    });
    assert!(re_neg.violations.iter().any(|v| v.name == "ExitOneObserved"), "{:?}", re_neg.violations);
    let re_spec = GateSpec {
        gate: "GATE-REF-01".to_owned(),
        leg: "envelope".to_owned(),
        command: vec!["cargo".into(), "run".into(), "-p".into(), "xtask".into(), "--".into(), "check-ref-envelope".into()],
        toolchain: ToolchainPin::current(),
    };
    let re_inputs: Vec<(String, Vec<u8>)> = REF_ENV_SOURCES
        .iter()
        .map(|p| (format!("repo:{p}"), std::fs::read(root.join(p)).unwrap()))
        .collect();
    let re_pair = run_pair(
        &out_dir("gate-ref-01-envelope"),
        &re_spec,
        |r| feed(r, &re_inputs, &re_pos),
        |r| feed(r, &re_inputs, &re_neg),
    )
    .unwrap();
    assert_records(&re_pair.positive.record_path, &re_pair.positive.log_path);
    assert_records(&re_pair.negative.record_path, &re_pair.negative.log_path);

    // 4. GATE-PROV-01: positive + planted negative (reading AgentProvenance in fconc-wire).
    let mut files = Vec::new();
    for m in load_members(&root).unwrap().into_iter().filter(|m| m.name.starts_with("fconc-")) {
        for p in source_files(&m.dir) {
            let rel = p.strip_prefix(&root).unwrap().display().to_string();
            files.push((rel, std::fs::read_to_string(&p).unwrap()));
        }
    }
    let pr_pos = check_prov(&files);
    assert!(pr_pos.violations.is_empty(), "{:?}", pr_pos.violations);
    let mut bad_files = files.clone();
    bad_files.push((
        "crates/fconc-wire/src/planted_prov.rs".to_owned(),
        "pub fn gate(p: &AgentProvenance) -> bool { p.provider.is_some() }\n".to_owned(),
    ));
    let pr_neg = check_prov(&bad_files);
    assert!(pr_neg.violations.iter().any(|v| v.name == "ProvenanceReadInGateOrCode"), "{:?}", pr_neg.violations);
    record_pair("GATE-PROV-01", "gate-prov-01", &["crates/fconc-verify/src/release.rs"], &pr_pos, &pr_neg);
}

#[test]
fn gate_spec_exec_ms_dag_and_kill_coherence_positive_and_negative() {
    use xtask::kill_coherence_gate::{SOURCES as KC_SOURCES, check_kill_coherence};
    use xtask::ms_dag_gate::{SOURCES as DAG_SOURCES, check_ms_dag};
    use xtask::spec_exec_gate::{SOURCES as SE_SOURCES, check_spec_exec};
    let root = root();

    let verbs_raw = std::fs::read_to_string(root.join("registries/verbs.toml")).unwrap();
    let ex_raw = std::fs::read_to_string(root.join("fixtures/env/fx-env-ex-01.json")).unwrap();
    let epi_raw = std::fs::read_to_string(root.join("fixtures/env/fx-env-epi-01.json")).unwrap();
    let gates_raw = std::fs::read_to_string(root.join("registries/gates.toml")).unwrap();
    let atlas_raw = std::fs::read_to_string(root.join("registries/atlas.toml")).unwrap();
    let kills_raw = std::fs::read_to_string(root.join("registries/kills.toml")).unwrap();

    // 1. GATE-SPEC-EXEC-01: positive + planted negative (drifted output_schema in verbs.toml).
    let se_pos = check_spec_exec(&verbs_raw, &ex_raw, &epi_raw);
    assert!(se_pos.violations.is_empty(), "{:?}", se_pos.violations);
    let bad_verbs = verbs_raw.replacen("FMT-EVIDENCE-DERIVE-OUT-1", "FMT-DRIFTED-999", 1);
    assert_ne!(bad_verbs, verbs_raw);
    let se_neg = check_spec_exec(&bad_verbs, &ex_raw, &epi_raw);
    assert!(se_neg.violations.iter().any(|v| v.name == "VerbRegistryDrift"), "{:?}", se_neg.violations);
    record_pair("GATE-SPEC-EXEC-01", "gate-spec-exec-01", &SE_SOURCES, &se_pos, &se_neg);

    // 2. GATE-MS-DAG-01: positive (10/10 FX-MS-DAG-01 edges refused) + planted negatives (M0 gate citing M1 crate
    // fconc-gym, and a gate-prerequisite cycle).
    let dag_pos = check_ms_dag(&gates_raw, &atlas_raw, &kills_raw, &verbs_raw).unwrap();
    assert!(dag_pos.violations.is_empty(), "{:?}", dag_pos.violations);
    let bad_prereq_gates = format!(
        "{gates_raw}\n\n[[gate]]\nid = \"GATE-PLANTED-M0-GYM\"\nleg = \"M0\"\nfrom = \"M0\"\nsection = \"§41\"\ncommands = []\npass_rule = \"planted\"\nprerequisites = [\"fconc-gym\"]\ndata_clock = \"none\"\nie_allowed = false\nkill = \"none\"\nfallback = \"none\"\n"
    );
    let dag_neg = check_ms_dag(&bad_prereq_gates, &atlas_raw, &kills_raw, &verbs_raw).unwrap();
    assert!(
        dag_neg.violations.iter().any(|v| v.code == "FCONC-REF-535" && v.detail.contains("fconc-gym")),
        "{:?}",
        dag_neg.violations
    );
    let cyclic_gates = format!(
        "{gates_raw}\n\n[[gate]]\nid = \"GATE-CYC-A\"\nleg = \"M0\"\nfrom = \"M0\"\nsection = \"§41\"\ncommands = []\npass_rule = \"a\"\nprerequisites = [\"GATE-CYC-B\"]\ndata_clock = \"none\"\nie_allowed = false\nkill = \"none\"\nfallback = \"none\"\n\n[[gate]]\nid = \"GATE-CYC-B\"\nleg = \"M0\"\nfrom = \"M0\"\nsection = \"§41\"\ncommands = []\npass_rule = \"b\"\nprerequisites = [\"GATE-CYC-A\"]\ndata_clock = \"none\"\nie_allowed = false\nkill = \"none\"\nfallback = \"none\"\n"
    );
    let dag_cyc = check_ms_dag(&cyclic_gates, &atlas_raw, &kills_raw, &verbs_raw).unwrap();
    assert!(dag_cyc.violations.iter().any(|v| v.detail.contains("cycle")), "{:?}", dag_cyc.violations);
    record_pair("GATE-MS-DAG-01", "gate-ms-dag-01", &DAG_SOURCES, &dag_pos, &dag_neg);

    // 3. GATE-KILL-COHERENCE-01: positive + valid non-integrity ie_allowed gate simulation + planted negatives
    // (integrity gate with ie_allowed=true, and circular fallback on KILL-AS).
    let kc_pos = check_kill_coherence(&kills_raw, &gates_raw).unwrap();
    assert!(kc_pos.violations.is_empty(), "{:?}", kc_pos.violations);
    let with_valid_ie = format!(
        "{gates_raw}\n\n[[gate]]\nid = \"GATE-FCST-03\"\nleg = \"M2\"\nfrom = \"M2\"\nsection = \"§10.7\"\ncommands = []\npass_rule = \"registered design: n=24 months, alpha=0.05, margin delta_min, power>=0.80\"\nprerequisites = [\"GATE-FCST-01\"]\ndata_clock = \"Month 24\"\nie_allowed = true\nkill = \"KILL-FCST-1\"\nfallback = \"descriptive proper-score calibration reports and witnessed tape\"\n"
    );
    let kc_ie_ok = check_kill_coherence(&kills_raw, &with_valid_ie).unwrap();
    assert!(kc_ie_ok.violations.is_empty(), "{:?}", kc_ie_ok.violations);
    // Plant ie_allowed = true on GATE-SCOPE-01 (the very first integrity gate row, matching start-of-line key).
    let integrity_ie = gates_raw.replacen("\nie_allowed = false\n", "\nie_allowed = true\n", 1);
    assert_ne!(integrity_ie, gates_raw);
    let kc_neg = check_kill_coherence(&kills_raw, &integrity_ie).unwrap();
    assert!(
        kc_neg.violations.iter().any(|v| v.detail.contains("must never set ie_allowed = true")),
        "{:?}",
        kc_neg.violations
    );
    // Plant a circular fallback on KILL-AS (ImplementationDefect naming its own reads gate INT-AS-001).
    let circular_kills = kills_raw.replacen(
        "fallback_gates = [\"GATE-CLOSURE-01\", \"GATE-MAIN-STABLE-01\"]",
        "fallback_gates = [\"INT-AS-001\"]",
        1,
    );
    assert_ne!(circular_kills, kills_raw);
    let kc_circ = check_kill_coherence(&circular_kills, &gates_raw).unwrap();
    assert!(kc_circ.violations.iter().any(|v| v.detail.contains("circular residual exit")), "{:?}", kc_circ.violations);
    // Regression checks from Pass 1/2 fresh-eyes review:
    // (a) A future precision kill (KILL-FCST-1) naming its own reads gate in fallback_gates IS circular.
    let circular_fcst = format!(
        "{kills_raw}\n\n[[kill]]\nid = \"KILL-FCST-1\"\nsection = \"§10.7\"\nmilestone = \"M2\"\nreads = \"GATE-FCST-03\"\ntrigger = \"no skill gain\"\nclass = \"NoMaterialBenefitAtPrecision\"\nbound = \"DM-HAC p > 0.05 at n=24\"\nquarantine = \"skill claims\"\nfallback = \"descriptive proper-score calibration\"\nfallback_gates = [\"GATE-FCST-03\"]\nresidual_exit = \"default\"\nreentry = \"new registered design\"\nie_only = false\n"
    );
    let kc_fcst_circ = check_kill_coherence(&circular_fcst, &with_valid_ie).unwrap();
    assert!(
        kc_fcst_circ.violations.iter().any(|v| v.detail.contains("circular residual exit")),
        "{:?}",
        kc_fcst_circ.violations
    );
    // (b) A fallback gate retiring at M0 while reads stays active through M4 is caught across km..=4.
    let retiring_fallback_gates = format!(
        "{gates_raw}\n\n[[gate]]\nid = \"GATE-M0-ONLY-FB\"\nleg = \"M0\"\nfrom = \"M0\"\nuntil = \"M0\"\nsection = \"§36.4\"\ncommands = []\npass_rule = \"m0 only\"\nprerequisites = []\ndata_clock = \"none\"\nie_allowed = false\nkill = \"none\"\nfallback = \"none\"\n"
    );
    let retiring_kills = kills_raw.replacen(
        "fallback_gates = [\"GATE-DATA-AVAIL-01\"]",
        "fallback_gates = [\"GATE-M0-ONLY-FB\"]",
        1,
    );
    assert_ne!(retiring_kills, kills_raw);
    let kc_retire = check_kill_coherence(&retiring_kills, &retiring_fallback_gates).unwrap();
    assert!(
        kc_retire.violations.iter().any(|v| v.detail.contains("GATE-M0-ONLY-FB is not active in registries/gates.toml at M1")),
        "{:?}",
        kc_retire.violations
    );
    // (c) Known-answer/exact gates (GATE-QTY-EXACT-01) must never set ie_allowed = true.
    let qty_pos = gates_raw.find("id = \"GATE-QTY-EXACT-01\"").unwrap();
    let qty_tail = gates_raw[qty_pos..].replacen("\nie_allowed = false\n", "\nie_allowed = true\n", 1);
    let qty_ie = format!("{}{qty_tail}", &gates_raw[..qty_pos]);
    let kc_qty_ie = check_kill_coherence(&kills_raw, &qty_ie).unwrap();
    assert!(
        kc_qty_ie.violations.iter().any(|v| v.detail.contains("GATE-QTY-EXACT-01")),
        "{:?}",
        kc_qty_ie.violations
    );
    // (d) Duplicate (id, leg) in gates.toml is rejected by both check_ms_dag and check_kill_coherence.
    let dup_gate = format!(
        "{gates_raw}\n\n[[gate]]\nid = \"GATE-MS-DAG-01\"\nleg = \"M0\"\nfrom = \"M0\"\nsection = \"§41\"\ncommands = []\npass_rule = \"dup\"\nprerequisites = []\ndata_clock = \"none\"\nie_allowed = false\nkill = \"none\"\nfallback = \"none\"\n"
    );
    assert!(check_ms_dag(&dup_gate, &atlas_raw, &kills_raw, &verbs_raw).is_err());
    assert!(check_kill_coherence(&kills_raw, &dup_gate).is_err());
    record_pair("GATE-KILL-COHERENCE-01", "gate-kill-coherence-01", &KC_SOURCES, &kc_pos, &kc_neg);
}

/// GATE-TWIN-CAPM-01, M0 (P5B.md:1223; ADR-UNIT-08; GPR A06; IR-20, IR-22): FX-TWIN-CAPM-01..04 on the twin's ingest,
/// export and identify paths and the registry. The planted record's identify path drops the slot check, so a
/// short-ton total enters the twin as if metric; a second negative exports an annual total at 8,760 calendar hours
/// when no operating calendar is stated, and a third renames a field in P2's block. The last two are checked here and
/// not recorded.
#[test]
fn gate_twin_capm_01_capacity_measure_on_twin_paths() {
    use fconc_core::capest::{CapacityEstimate, IdentifyError, identify, ingest};
    use fconc_core::twin::{DataIdentifiability, Disclosure, Problem};
    use fconc_core::units::measure::PeriodSpec;
    use xtask::twincapm_gate::{Paths, SOURCES, Texts, check_twin_capm, check_twin_capm_with};
    let read = |p: &str| std::fs::read_to_string(root().join(p)).unwrap();
    let (p2, measure, p5b, capest) = (
        read("planning/plan_parts/P2.md"),
        read("crates/fconc-core/src/units/measure.rs"),
        read("planning/plan_parts/P5B.md"),
        read("crates/fconc-core/src/capest.rs"),
    );
    let texts = Texts { p2: &p2, measure: &measure, p5b: &p5b, capest: &capest };
    let run = check_twin_capm(&texts);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "point estimate: true; the cement capacity offered for it refused 166, a permit ceiling offered as nameplate \
         refused 166",
        "with no operating calendar, refused 171; with the source's 8,000 operating hours: 125 t/h",
        "is IdentifiedFunctional: true; the total disclosed in short tons refused 162 before the twin saw it, and a \
         plant bound in short tons refused 162",
        "has 8 fields and the code's 8, the same names in the same order: true",
        "both carry measure: CapacityMeasure: true and true; field types differing from P2's block: source_scope \
         (String in the code, SourceScope in P2)",
        "mismatches 0; pass rule: 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let unchecked = |plants: &[fconc_core::units::measure::Capacity],
                     ds: &[fconc_core::capest::CapacityDisclosure],
                     _: &fconc_core::units::measure::CapacityMeasure,
                     c: &[fconc_core::units::Rational]|
     -> Result<(Problem, DataIdentifiability), IdentifyError> {
        let problem = Problem {
            capacities: plants.iter().map(|p| p.value.into()).collect(),
            disclosures: ds
                .iter()
                .map(|d| Disclosure {
                    coefficients: d.coefficients.iter().map(|x| (*x).into()).collect(),
                    value: d.figure.value.into(),
                    noise_var: d.noise_var.into(),
                    cluster: d.cluster,
                })
                .collect(),
        };
        let exact: Vec<fconc_core::units::exact::Rational> = c.iter().map(|x| (*x).into()).collect();
        let status = problem.identifiability(&exact).map_err(IdentifyError::Twin)?;
        Ok((problem, status))
    };
    let neg = check_twin_capm_with(
        &Paths { ingest: &ingest, export: &CapacityEstimate::export, identify: &unchecked },
        &texts,
    );
    let details: Vec<&str> = neg.violations.iter().map(|v| v.detail.as_str()).collect();
    assert_eq!(details.len(), 1, "{details:?}");
    assert!(details[0].starts_with("FX-TWIN-CAPM-03"), "{details:?}");
    let calendar_hours = |e: &CapacityEstimate, want: &fconc_core::units::measure::CapacityMeasure| {
        let total = matches!(e.measure.reference_period, PeriodSpec::PeriodTotal { .. });
        if total && want.reference_period == PeriodSpec::InstantRate {
            let f = fconc_core::units::Rational::new(1, 8_760).unwrap();
            return Ok((e.lo.checked_mul(f).unwrap(), e.hi.checked_mul(f).unwrap()));
        }
        e.export(want)
    };
    let neg2 = check_twin_capm_with(&Paths { ingest: &ingest, export: &calendar_hours, identify: &identify }, &texts);
    assert!(neg2.violations.iter().any(|v| v.detail.starts_with("FX-TWIN-CAPM-02")), "{:?}", neg2.violations);
    let renamed = p2.replacen("pub operating_calendar: OperatingCalendar", "pub calendar: OperatingCalendar", 1);
    let neg3 = check_twin_capm(&Texts { p2: &renamed, measure: &measure, p5b: &p5b, capest: &capest });
    assert!(neg3.violations.iter().any(|v| v.name == "CapacityMeasureRegistryMismatch"), "{:?}", neg3.violations);
    record_pair("GATE-TWIN-CAPM-01", "gate-twin-capm-01", &SOURCES, &run, &neg);
}

/// GATE-QC-RECOMP-01, M0 toy (P3B.md:1824; IR-18, IR-21, IR-22): the review capsule reproduces every
/// stylized number it covers under superseded_chain and gives each a corrected-contract status; the branch and
/// exposure fixtures pass inside it, and no kill row states a stylized number uncited. The planted record flips one
/// reproduction to NO; further negatives drop an item, fail a fixture and add an uncited kill threshold. Those are
/// checked here and not recorded.
#[test]
fn gate_qc_recomp_01_review_capsule() {
    use xtask::qcrecomp_gate::{KILLS, SOURCES, check_qc_recomp, run_capsule};
    let outcome = run_capsule(&root());
    let kills = std::fs::read_to_string(root().join(KILLS)).unwrap();
    let run = check_qc_recomp("python3", &outcome, &kills);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "stylized numbers reproduced under superseded_chain: 37/37 built (37 items in scope)",
        "every optimum falls or stays: True; survived (supported in the toy)",
        "fixtures inside the recompute: 8/8 pass",
        "pending, not yet recomputed: none",
        "0 uncited",
        "mismatches 0; pass rule: 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let (code, text) = outcome.unwrap();
    for line in ["ITEM\tM*[C=1e+05,ICC=0.3]\t1,137\t1,137\tyes\t", "ITEM\tbreak-even\t\u{2248} $64k\t$64,099\tyes\t",
                 "ITEM\tS7-opt[s=700,C=20000]\t1,075\t1,075\tyes\t", "ITEM\tP4-toy-opt[C=10000]\t686\t686\tyes\t"] {
        assert!(text.contains(line), "{line}");
    }
    let good = "ITEM\tbreak-even\t\u{2248} $64k\t$64,099\tyes";
    let flipped = text.replacen(good, "ITEM\tbreak-even\t\u{2248} $64k\t$64,099\tNO", 1);
    assert_ne!(flipped, text);
    let neg = check_qc_recomp("python3", &Ok((code, flipped.clone())), &kills);
    let names: Vec<&str> = neg.violations.iter().map(|v| v.name).collect();
    assert_eq!(names, ["StylizedNumberNotReproduced"], "{:?}", neg.violations);
    let dropped = text.lines().filter(|l| !l.starts_with("ITEM\tpsi-per-decade\t")).collect::<Vec<_>>().join("\n");
    let neg2 = check_qc_recomp("python3", &Ok((code, dropped)), &kills);
    assert!(neg2.violations.iter().any(|v| v.name == "RecomputeItemMissing"), "{:?}", neg2.violations);
    let failing = text.replacen("  ok  FX-QC-BRANCH-02", "  FAIL FX-QC-BRANCH-02", 1);
    let neg3 = check_qc_recomp("python3", &Ok((1, failing)), &kills);
    assert!(neg3.violations.iter().any(|v| v.name == "RecomputeFixtureFailed"), "{:?}", neg3.violations);
    let planted_kill = format!("{kills}\n[[kill]]\nid = \"KILL-PLANTED\"\nthreshold = \"flips above $64k\"\n");
    let neg4 = check_qc_recomp("python3", &Ok((code, text.clone())), &planted_kill);
    let names4: Vec<&str> = neg4.violations.iter().map(|v| v.name).collect();
    assert_eq!(names4, ["StylizedNumberUncited"], "{:?}", neg4.violations);
    let cited_kill = format!("{planted_kill}note = \"recomputed by GATE-QC-RECOMP-01\"\n");
    assert!(check_qc_recomp("python3", &Ok((code, text)), &cited_kill).violations.is_empty());
    record_pair("GATE-QC-RECOMP-01", "gate-qc-recomp-01", &SOURCES, &run, &neg);
}

#[test]
fn gate_numprof_fq_schema_and_sealer_isolation_positive_and_negative() {
    use xtask::fq_schema_gate::{SOURCES as FQ_SOURCES, check_fq_schema};
    use xtask::numprof_gate::{SOURCES as NP_SOURCES, check_numprof, check_numprof_with};
    use xtask::sealer_gate::{SOURCES as SEAL_SOURCES, SealerFiles, check_sealer_isolation};
    let root = root();

    // 1. GATE-NUMPROF-01 (M0 toy): positive + planted negative (accepting missing profile digest without 241).
    let np_pos = check_numprof();
    assert!(np_pos.violations.is_empty(), "{:?}", np_pos.violations);
    let lax_verify = |_class: fconc_core::numprof::DeterminismClass,
                      prof: Option<&fconc_core::numprof::NumericProfile>,
                      digest: Option<fconc_core::blake3::ContentHash>,
                      target: &str| {
        if digest.is_none() {
            return Ok(fconc_core::numprof::ProfileReplayStatus::BitwisePortable {
                profile_digest: fconc_core::blake3::ContentHash([7u8; 32]),
            });
        }
        fconc_core::numprof::verify_certificate_profile(_class, prof, digest, target)
    };
    let np_neg = check_numprof_with(&lax_verify, &fconc_core::numprof::run_fx_num_profile_01);
    assert!(
        np_neg.violations.iter().any(|v| v.detail.contains("did not refuse 241")),
        "{:?}",
        np_neg.violations
    );
    record_pair("GATE-NUMPROF-01", "gate-numprof-01", &NP_SOURCES, &np_pos, &np_neg);

    // 2. GATE-FQ-IFACE-00 (M0): positive + planted negative (drifted field type -> FCONC-REF-560 Fail)
    //    + warning check (upstream P5A.md plan block move -> exit 4 warning while verdict stays Pass).
    let pin_raw = std::fs::read_to_string(root.join("registries/fq_schema_pin.toml")).unwrap();
    let p5a_raw = std::fs::read_to_string(root.join("planning/plan_parts/P5A.md")).unwrap();
    let fq_pos = check_fq_schema(&pin_raw, &p5a_raw).unwrap();
    assert!(fq_pos.violations.is_empty(), "{:?}", fq_pos.violations);
    let drifted_pin = pin_raw.replacen("\"delivered:SeamMass\"", "\"delivered:MassLb\"", 1);
    assert_ne!(drifted_pin, pin_raw);
    let fq_neg = check_fq_schema(&drifted_pin, &p5a_raw).unwrap();
    assert!(fq_neg.violations.iter().any(|v| v.code == "FCONC-REF-560" && v.exit == 8), "{:?}", fq_neg.violations);
    let moved_p5a = p5a_raw.replacen("pub bridge: UnitBridgeId,", "pub bridge_v2: UnitBridgeId,", 1);
    assert_ne!(moved_p5a, p5a_raw);
    let fq_warn = check_fq_schema(&pin_raw, &moved_p5a).unwrap();
    assert_eq!(fq_warn.exit(), WARN_EXIT, "{:?}", fq_warn.violations);
    assert_eq!(fq_warn.verdict(), GateVerdict::Pass);
    record_pair("GATE-FQ-IFACE-00", "gate-fq-iface-00", &FQ_SOURCES, &fq_pos, &fq_neg);

    // 3. GATE-SEAL-01 (M0 isolation & custody leg): positive on live cargo metadata + planted negative
    //    (non-sealer source referencing `fconc_sealer` -> FCONC-REF-532 LayerViolation).
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let meta_out = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--offline", "--locked", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .output()
        .unwrap();
    assert!(meta_out.status.success(), "{}", String::from_utf8_lossy(&meta_out.stderr));
    let meta_json = String::from_utf8_lossy(&meta_out.stdout).into_owned();
    let members = load_members(&root).unwrap();
    let mut non_sealer_sources = Vec::new();
    for m in members.iter().filter(|m| m.name.starts_with("fconc-") && m.name != "fconc-sealer") {
        for p in source_files(&m.dir) {
            let rel_path = p.strip_prefix(&root).unwrap_or(&p).display().to_string();
            non_sealer_sources.push((rel_path, std::fs::read_to_string(&p).unwrap()));
        }
    }
    let cargo_toml = std::fs::read_to_string(root.join("crates/fconc-sealer/Cargo.toml")).unwrap();
    let lib_rs = std::fs::read_to_string(root.join("crates/fconc-sealer/src/lib.rs")).unwrap();
    let main_rs = std::fs::read_to_string(root.join("crates/fconc-sealer/src/main.rs")).unwrap();
    let battery_rs = std::fs::read_to_string(root.join("crates/fconc-sealer/tests/seal_battery.rs")).unwrap();
    let files = SealerFiles { cargo_toml: &cargo_toml, lib_rs: &lib_rs, main_rs: &main_rs, battery_rs: &battery_rs };
    let seal_pos = check_sealer_isolation(&meta_json, &non_sealer_sources, &files).unwrap();
    assert!(seal_pos.violations.is_empty(), "{:?}", seal_pos.violations);

    let mut breached_sources = non_sealer_sources;
    breached_sources.push(("crates/fconc-cli/src/planted_leak.rs".to_owned(), "use fconc_sealer::SealerEngine;".to_owned()));
    let seal_neg = check_sealer_isolation(&meta_json, &breached_sources, &files).unwrap();
    assert!(
        seal_neg.violations.iter().any(|v| v.code == "FCONC-REF-532" && v.detail.contains("ADR-ATLAS-03")),
        "{:?}",
        seal_neg.violations
    );
    // Also verify missing key-file custody check before secret read fails GATE-SEAL-01.
    let bad_main = main_rs.replacen("verify_secret_file_permissions(&secret_file)", "// removed", 1);
    assert_ne!(bad_main, main_rs);
    let seal_custody_neg = check_sealer_isolation(
        &meta_json,
        &[],
        &SealerFiles { cargo_toml: &cargo_toml, lib_rs: &lib_rs, main_rs: &bad_main, battery_rs: &battery_rs },
    )
    .unwrap();
    assert!(
        seal_custody_neg.violations.iter().any(|v| v.name == "SealerCustodyViolation"),
        "{:?}",
        seal_custody_neg.violations
    );
    record_pair("GATE-SEAL-01", "gate-seal-01", &SEAL_SOURCES, &seal_pos, &seal_neg);
}

/// GATE-CAPSULE-01 complete FMT-CAPSULE-1 ledger (`registries/capsule/`) + ADR-ATLAS-04 (`registries/solvers.toml`):
/// - verifies the real checkout's `manifest.toml` and `conclusions.toml` against all 10 `RUN_INDEX.md` scripts,
///   all 8 GPR disposition SHA-256s, all 12 §36.5 counterexample fixtures, and all 22 required old conclusions;
/// - proves unlisted conclusions, tampered source digests, invalid status/evidence kinds, and uncovered scripts fail;
/// - verifies `registries/solvers.toml` (`ADR-ATLAS-04`) admits only `fconc-solve` production solvers and rejects
///   oracle-only solvers (`HiGHS`, `fsci`, `fnx-algorithms`) in production slots.
#[test]
fn gate_capsule_01_ledger_and_solvers_registry_adr_atlas_04() {
    use xtask::atlas_gate::{SOLVERS_TOML, check_solvers_registry};
    use xtask::capsule_gate::{
        CAPSULE_CONCLUSIONS, CAPSULE_MANIFEST, SCRIPTS, check_capsule_full, check_capsule_ledger, python_version,
        run_script,
    };

    let root = root();
    let index = std::fs::read_to_string(root.join(SCRIPTS).join("RUN_INDEX.md")).unwrap();
    let manifest = std::fs::read_to_string(root.join(CAPSULE_MANIFEST)).unwrap();
    let conclusions = std::fs::read_to_string(root.join(CAPSULE_CONCLUSIONS)).unwrap();
    let read_file = |rel: &str| std::fs::read(root.join(rel)).ok();

    // 1. Positive full GATE-CAPSULE-01 run (reproduction + FMT-CAPSULE-1 ledger).
    let full = check_capsule_full(&index, &manifest, &conclusions, &python_version(), |s| run_script(&root, s), read_file)
        .unwrap();
    assert!(full.violations.is_empty(), "{:?}", full.violations);
    assert!(full.arith.iter().any(|(k, v)| k == "ledger" && v.contains("22/22 required conclusions listed")), "{:?}", full.arith);
    assert!(full.arith.iter().any(|(k, v)| k == "ledger" && v.contains("10/10 RUN_INDEX scripts covered")), "{:?}", full.arith);
    assert!(full.arith.iter().all(|(k, _)| k != "not built"), "{:?}", full.arith);

    // 2. Negative: removing one required conclusion fails CapsuleConclusionUnlisted.
    let missing_one = conclusions.replacen("id = \"CAP-DISC-01\"", "id = \"CAP-OTHER-01\"", 1);
    assert_ne!(missing_one, conclusions);
    let neg_unlisted = check_capsule_ledger(&index, &manifest, &missing_one, read_file).unwrap();
    assert!(
        neg_unlisted.violations.iter().any(|v| v.name == "CapsuleConclusionUnlisted" && v.detail.contains("CAP-DISC-01")),
        "{:?}",
        neg_unlisted.violations
    );

    // 3. Negative: tampering a source SHA-256 fails CapsuleSourceDigestMismatch.
    let bad_sha = conclusions.replacen(
        "source_sha256 = \"ea9f3f3f86f132364cf15d5ff84a4e70f9714ec9b640637c6cb2c36d65ede106\"",
        "source_sha256 = \"0000000000000000000000000000000000000000000000000000000000000000\"",
        1,
    );
    assert_ne!(bad_sha, conclusions);
    let neg_sha = check_capsule_ledger(&index, &manifest, &bad_sha, read_file).unwrap();
    assert!(
        neg_sha.violations.iter().any(|v| v.name == "CapsuleSourceDigestMismatch"),
        "{:?}",
        neg_sha.violations
    );

    // 4. Negative: invalid status or evidence_kind fails CapsuleSchemaInvalid.
    let bad_kind = conclusions.replacen("evidence_kind = \"Deductive\"", "evidence_kind = \"Guesswork\"", 1);
    assert_ne!(bad_kind, conclusions);
    let neg_kind = check_capsule_ledger(&index, &manifest, &bad_kind, read_file).unwrap();
    assert!(
        neg_kind.violations.iter().any(|v| v.name == "CapsuleSchemaInvalid" && v.detail.contains("evidence_kind")),
        "{:?}",
        neg_kind.violations
    );

    // 5. Negative: RUN_INDEX script uncovered by any NumericallyReproduced entry fails CapsuleScriptUncovered.
    let uncovered = conclusions.replacen("script = \"P5A/nums.py\"", "script = \"\"", 1);
    assert_ne!(uncovered, conclusions);
    let neg_uncov = check_capsule_ledger(&index, &manifest, &uncovered, read_file).unwrap();
    assert!(
        neg_uncov.violations.iter().any(|v| v.name == "CapsuleScriptUncovered" && v.detail.contains("P5A/nums.py")),
        "{:?}",
        neg_uncov.violations
    );

    record_pair(
        "GATE-CAPSULE-01",
        "gate-capsule-01-ledger",
        &["planning/integrate/gpr/scripts/RUN_INDEX.md", CAPSULE_MANIFEST, CAPSULE_CONCLUSIONS],
        &full,
        &neg_unlisted,
    );

    // 6. ADR-ATLAS-04: registries/solvers.toml positive + planted oracle-in-production negative.
    let solvers_raw = std::fs::read_to_string(root.join(SOLVERS_TOML)).unwrap();
    let s_pos = check_solvers_registry(&solvers_raw).unwrap();
    assert!(s_pos.violations.is_empty(), "{:?}", s_pos.violations);
    let bad_solver = solvers_raw.replacen("production_solver = \"lifted-integer-network-simplex\"", "production_solver = \"fnx-algorithms\"", 1);
    assert_ne!(bad_solver, solvers_raw);
    let s_neg = check_solvers_registry(&bad_solver).unwrap();
    assert!(
        s_neg.violations.iter().any(|v| v.name == "SolverAdmissionViolation" && v.detail.contains("fnx-algorithms")),
        "{:?}",
        s_neg.violations
    );
    let bad_crate = solvers_raw.replacen("production_crate = \"fconc-solve\"", "production_crate = \"fsci\"", 1);
    assert_ne!(bad_crate, solvers_raw);
    let s_crate_neg = check_solvers_registry(&bad_crate).unwrap();
    assert!(
        s_crate_neg.violations.iter().any(|v| v.name == "SolverAdmissionViolation" && v.detail.contains("fsci")),
        "{:?}",
        s_crate_neg.violations
    );
    // Wire registries/solvers.toml exact max_verified_gap_bps directly through fconc_core::solver::check_verified_gap.
    let doc = xtask::toml::parse(&solvers_raw).unwrap();
    for (_, keys) in doc.tables.iter().filter(|(t, _)| t == "family") {
        let Some(xtask::toml::Value::Str(raw_bps)) = xtask::toml::get(keys, "max_verified_gap_bps") else {
            panic!("missing max_verified_gap_bps");
        };
        let bps = u64::try_from(fconc_core::units::wire::parse_exact(raw_bps).unwrap()).unwrap();
        let bound = fconc_core::solver::max_gap_from_bps(bps).unwrap();
        let exact_bound = fconc_core::units::Rational::integer(10_000);
        let at_bound = fconc_core::units::Rational::integer(10_000 + i128::from(bps));
        fconc_core::solver::check_verified_gap(fconc_core::solver::Sense::Minimize, at_bound, exact_bound, bound).unwrap();
        let over_bound = fconc_core::units::Rational::integer(10_000 + i128::from(bps) + 1);
        let err = fconc_core::solver::check_verified_gap(fconc_core::solver::Sense::Minimize, over_bound, exact_bound, bound)
            .unwrap_err();
        assert_eq!(err.code, fconc_core::refusal::RefusalCode::GapAboveBound);
        assert_eq!(err.code.exit(), 4);
    }
}

/// ADR-ATLAS-04 (plan §44.15, item 6): a family's solver is `built` only if the gate can run it on a known problem, and
/// every other solver is `planned`.
#[test]
fn a_solver_that_does_not_exist_cannot_be_registered_as_built() {
    use xtask::atlas_gate::{SOLVERS_TOML, check_solvers_registry};
    let raw = std::fs::read_to_string(root().join(SOLVERS_TOML)).unwrap();
    let refused = |text: &str| -> Vec<String> {
        let run = check_solvers_registry(text).unwrap();
        assert!(run.violations.iter().all(|v| v.name == "SolverAdmissionViolation" && v.exit == 8), "{:?}", run.violations);
        run.violations.into_iter().map(|v| v.detail).collect()
    };
    assert_eq!(refused(&raw), Vec::<String>::new());
    let count = |text: &str, status: &str| text.lines().filter(|l| *l == format!("status = \"{status}\"")).count();
    assert_eq!((count(&raw, "built"), count(&raw, "planned")), (1, 4));

    let boast = refused(&raw.replace("status = \"planned\"", "status = \"built\""));
    assert_eq!(boast.len(), 4, "{boast:?}");
    for solver in ["pdlp", "bnb", "network-simplex", "repair"] {
        assert!(boast.iter().any(|d| d.contains(solver) && d.contains("no such solver")), "{solver}: {boast:?}");
    }
    let unmarked = refused(&raw.replace("status = \"planned\"\n", ""));
    assert_eq!(unmarked.len(), 4, "{unmarked:?}");
    let unknown = refused(&raw.replacen("status = \"built\"", "status = \"admitted\"", 1));
    assert_eq!(unknown.len(), 1, "{unknown:?}");
}

/// GATE-CORE-01 complete check: core + ingest (`fconc-mirror`, `fconc-ingest`) + release + lab isolation +
/// byte-identical `registries/closure_table.md` (`xtask gen-closure-table`), plus planted table drift (525).
#[test]
fn gate_core_01_full_ingest_release_lab_and_closure_table_parity() {
    use xtask::closure_gate::{
        CLOSURE_TABLE_PATH, check_core_closure_full, metadata_for, parse_rows, render_closure_table,
    };

    let root = root();
    let reg = std::fs::read_to_string(root.join("registries/closure.toml")).unwrap();
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    let table = std::fs::read_to_string(root.join(CLOSURE_TABLE_PATH)).unwrap();
    assert_eq!(table, render_closure_table(&reg).unwrap(), "registries/closure_table.md must match render_closure_table");

    let atlas = Atlas::parse(&std::fs::read_to_string(root.join("registries/atlas.toml")).unwrap()).unwrap();
    let cores: Vec<String> = atlas.crates.iter().filter(|c| c.layer == Layer::Core).map(|c| c.name.clone()).collect();
    let ingests: Vec<String> = atlas.crates.iter().filter(|c| c.layer == Layer::Ingest).map(|c| c.name.clone()).collect();
    let (targets, _) = parse_rows(&reg).unwrap();
    let docs: Vec<(String, String)> = targets.iter().map(|t| (t.clone(), metadata_for(&root, t).unwrap())).collect();

    let pos = check_core_closure_full(&reg, &lock, &cores, &ingests, atlas.current, &docs, Some(&table)).unwrap();
    assert!(pos.violations.is_empty(), "{:?}", pos.violations);
    assert!(
        pos.arith.iter().any(|(k, v)| k == "ingest_release_lab" && v.contains("closure table byte-identical: true")),
        "{:?}",
        pos.arith
    );
    assert!(pos.arith.iter().all(|(k, _)| k != "not built"), "{:?}", pos.arith);

    // Planted negative: drifted closure table refuses FCONC-REF-525 (exit 8).
    let drifted = format!("{table}\n| drifted | x | 0.1.0 | Normal | src | — | all | fconc-core | none |\n");
    let neg_drift = check_core_closure_full(&reg, &lock, &cores, &ingests, atlas.current, &docs, Some(&drifted)).unwrap();
    assert!(
        neg_drift.violations.iter().any(|v| v.code == "FCONC-REF-525" && v.detail.contains("drifted")),
        "{:?}",
        neg_drift.violations
    );
    record_pair(
        "GATE-CORE-01",
        "gate-core-01-full",
        &["registries/closure.toml", CLOSURE_TABLE_PATH, "Cargo.lock"],
        &pos,
        &neg_drift,
    );
}

/// GATE-DATA-RHO-01, M0 in part (P2.md:1198; P5B §33.4; App. D.2; IR-19): the lane planning record re-derives from
/// the Day-1 records, and each audited source's availability builds through fconc_core::source_availability with its
/// evidence pinned. The planted record raises RL-CON-01's label to SkillCandidate; further negatives change an
/// evidence digest and put a gap outside coverage. Those are checked here and not recorded.
#[test]
fn gate_data_rho_01_lane_planning_record() {
    use fconc_core::gaterec::json::Json;
    use xtask::datarho_gate::{LANES, RECORD, check_data_rho, normal_quantile};
    let pins =
        [(0.975, 1.959_963_984_540_053_4), (0.8, 0.841_621_233_572_914_4), (1.0 - 1.0 / 120.0, 2.393_979_799_818_51)];
    for (p, want) in pins {
        assert!((normal_quantile(p) - want).abs() < 1e-8, "{p}: {}", normal_quantile(p));
    }
    let root = root();
    let record = std::fs::read_to_string(root.join(RECORD)).unwrap();
    let lanes = std::fs::read_to_string(root.join(LANES)).unwrap();
    let read = |p: &str| std::fs::read(root.join(p)).ok();
    let run = check_data_rho(&record, &lanes, &read);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let all = run.arith.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
    for want in [
        "RL-CON-01: k 38, n_req 117, n_eff at month 24 33.026-55.953, horizon 86 months",
        "RL-CON-02: k 59, n_req 117, n_eff at month 24 39.404-61.030, horizon 72 months",
        "RL-CON-03: k 6, n_req 117, n_eff at month 24 28.196-31.015, horizon 100 months",
        "DescriptiveOnly{InsufficientEvidence}; archive: Partial 2015-03..2026-10, 2 gaps",
        "DescriptiveOnly{InsufficientEvidence}; archive: Partial 2005-01..2026-08, 1 gaps",
        "RL-CON-01: on past spans the sealed test finds the rule better than a point in 11 of 19, and better than the last three years' range in 0 of 17",
        "RL-CON-02: on past spans the sealed test finds the rule better than a point in 3 of 19, and better than the last three years' range in 0 of 17",
        "sources audited 8; pending (M0 in part) 0: none",
        "mismatches 0; pass rule: 0",
    ] {
        assert!(all.contains(want), "{want}\n{all}");
    }
    let low = "\"label\": \"DescriptiveOnly{InsufficientEvidence}\"";
    let raised = record.replacen(low, "\"label\": \"SkillCandidate\"", 1);
    let neg = check_data_rho(&raised, &lanes, &read);
    let named: Vec<String> = neg.violations.iter().map(|v| format!("{} {}", v.name, v.detail)).collect();
    assert_eq!(named.len(), 1, "{named:?}");
    assert!(named[0].starts_with("LanePlanMismatch RL-CON-01: label"), "{named:?}");
    let digest = record.split("\"sha256\": \"").nth(1).unwrap().split('"').next().unwrap().to_owned();
    let forged = record.replacen(&digest, &"0".repeat(64), 1);
    let neg2 = check_data_rho(&forged, &lanes, &read);
    assert!(neg2.violations.iter().any(|v| v.name == "ArchiveEvidenceMismatch"), "{:?}", neg2.violations);
    // A milder upper bound than the replay's, a replay that is not the one recorded, and an estimate passed off as
    // the stress scenario.
    let replay = "archive/forecasts/data_rho/mis_replay.json";
    let bound = Json::parse(&std::fs::read_to_string(root.join(replay)).unwrap()).unwrap();
    let Some(Json::Arr(rows)) = bound.get("lanes") else { panic!("no lanes") };
    let Some(Json::Str(upper)) = rows[0].get("dependence").and_then(|d| d.get("phi_upper")) else { panic!("no phi") };
    let milder = record.replacen(&format!("\"{upper}\"\n"), "\"0.100\"\n", 1);
    assert_ne!(milder, record);
    let named = |record: &str, read: &dyn Fn(&str) -> Option<Vec<u8>>| {
        check_data_rho(record, &lanes, read).violations.iter().map(|v| v.detail.clone()).collect::<Vec<_>>()
    };
    let faults = named(&milder, &read);
    assert!(faults.len() == 1 && faults[0].starts_with("RL-CON-01: scenarios"), "{faults:?}");
    let other = |p: &str| if p == replay { Some(b"{}".to_vec()) } else { read(p) };
    let faults = named(&record, &other);
    assert!(faults.len() == 2 && faults.iter().all(|f| f.contains("not the recorded one")), "{faults:?}");
    let passed = record.replacen("\"AuthenticVintages\",\n", "\"Stress\",\n", 1);
    assert_ne!(passed, record);
    assert!(named(&passed, &read)[0].starts_with("RL-CON-01: scenarios"), "{:?}", named(&passed, &read));
    let outside = record.replacen("\"2015-04\"", "\"2014-01\"", 1);
    let neg3 = check_data_rho(&outside, &lanes, &read);
    assert!(
        neg3.violations.iter().any(|v| v.name == "ArchiveAvailabilityInvalid" && v.detail.contains("refused 278")),
        "{:?}",
        neg3.violations
    );
    record_pair("GATE-DATA-RHO-01", "gate-data-rho-01", &[RECORD, LANES], &run, &neg);
}
