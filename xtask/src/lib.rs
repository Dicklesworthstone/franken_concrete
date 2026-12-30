//! `xtask`: FrankenConcrete's governance checks (plan §31.5). Dev only; no production crate depends on it.
//!
//! Each check is a pure function from the workspace, the registries and the files it reads to a [`CheckRun`]:
//! the steps it took, its arithmetic and any violations. [`write_record`] runs it through the BD-090 harness, so
//! every check writes a gate record (FMT-GATEREC-1). A violation carries its `FCONC-REF` code and exit class.
//!
//! - [`check_scope`]: GATE-SCOPE-01 (530). Every workspace crate is in the atlas and allowed through M1; main
//!   (core + shell) ≤ 12 and ingest ≤ 2; dev crates are not counted.
//! - [`check_contracts`]: GATE-CONTRACT-01's contract leg (531). Every crate's `CONTRACT.md` has the five headings,
//!   and every `FCONC-REF` code in a crate's source is owned there or explicitly registered for forwarding
//!   through a normal path dependency on its owner in `registries/refusals.toml`.
//! - [`check_layers`]: GATE-CONTRACT-01's dependency leg (532). Every dependency edge is one the atlas allows at the
//!   current milestone.
//! - [`check_modules`]: GATE-CONTRACT-01's module leg (532; ADR-ATLAS-02). No module that stays in its crate uses a
//!   module the atlas says will leave it, so each split stays a file move.
//! - [`check_wip`]: GATE-SCOPE-01's after-M1 leg (533, exit 4, a warning). At most 8 main crates changed in the 14
//!   days up to the HEAD commit.
//!
//! `registries/gates.toml` (FMT-GATE-1) says which leg of each gate is in force at the atlas's milestone; see
//! [`GateRow::in_force`].

pub mod kills;
pub mod lifts;
pub mod refusals;
pub mod sha1;
pub use fconc_core::sha256;
pub mod stable;
pub mod acceptance_gate;
pub mod tz_gate;
pub mod qty_gate;
pub mod ot_gate;
pub mod cert_gate;
pub mod closure_gate;
pub mod ticket_gate;
pub mod atlas_gate;
pub mod fa_gate;
pub mod flags_gate;
pub mod head_gate;
pub mod fq_schema_gate;
pub mod capsule_gate;
pub mod carbon_gate;
pub mod jurisdiction_gate;
pub mod status_gate;
pub mod fsize_gate;
pub mod id_gate;
pub mod anchor_gate;
pub mod fcst_gate;
pub mod reg_notice_gate;
pub mod claim_gate;
pub mod conf_gate;
pub mod ledger_gate;
pub mod cons_gate;
pub mod crash_gate;
pub mod data_avail_gate;
pub mod data_rights_gate;
pub mod datarho_gate;
pub mod docs_gate;
pub mod determ_gate;
pub mod econ_gate;
pub mod env_gate;
pub mod kiln_gate;
pub mod kill_coherence_gate;
pub mod mirror_gate;
pub mod ms_dag_gate;
pub mod numprof_gate;
pub mod post03_gate;
pub mod close_gate;
pub mod plants_gate;
pub mod snap_gate;
pub mod terminals_gate;
pub mod fsim_gate;
pub mod haul_gate;
pub mod readymix_gate;
pub mod solve_gate;
pub mod weather_gate;
pub mod post_gate;
pub mod price_gate;
pub mod post_monitor;
pub mod prov_gate;
pub mod qcprot_gate;
pub mod qcrecomp_gate;
pub mod ref_envelope_gate;
pub mod reg_gate;
pub mod rel_dsr_gate;
pub mod rights_ev_gate;
pub mod runtime_gate;
pub mod score_gate;
pub mod sealer_gate;
pub mod spec_exec_gate;
pub mod stack_gate;
pub mod tape_gate;
pub mod think_gate;
pub mod loop_gate;
pub mod settle_gate;
pub use fconc_core::toml;
pub mod twin_gate;
pub mod twincapm_gate;
pub mod units_gate;
pub mod uu_gate;
pub mod wire_gate;

use fconc_core::gaterec::harness::{CaseOutcome, GateSpec, HarnessError, run_case};
use fconc_core::gaterec::json::Json;
use fconc_core::gaterec::{GateRun, GateVerdict};
use std::path::{Path, PathBuf};
use toml::{Value, get};

/// A layer of the dependency law (ADR-ATLAS-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// Everything a score depends on; std only.
    Core,
    /// asupersync, serving agents and humans.
    Shell,
    /// The public-data edge.
    Ingest,
    /// Governance checks and lab tests; never a production dependency.
    Dev,
}

/// One atlas row (FMT-ATLAS-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtlasRow {
    /// Crate name.
    pub name: String,
    /// Its layer.
    pub layer: Layer,
    /// The milestone it may first exist at (0 for M0).
    pub milestone: u8,
    /// Workspace crates it may depend on, each with the milestone the edge opens at.
    pub deps: Vec<(u8, String)>,
    /// Third-party crates it may depend on.
    pub external: Vec<String>,
}

/// A module that will leave its crate (spine §S8 `→ crate, unlock`; ADR-ATLAS-02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitModule {
    /// The crate it is written in.
    pub krate: String,
    /// The module's name under `src/`.
    pub module: String,
    /// The crate it becomes.
    pub future: String,
    /// The milestone it splits at.
    pub milestone: u8,
}

/// The crate atlas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Atlas {
    /// The milestone the program is in (0 for M0).
    pub current: u8,
    /// Its rows.
    pub crates: Vec<AtlasRow>,
    /// The modules that will split out.
    pub modules: Vec<SplitModule>,
}

fn milestone(s: &str) -> Result<u8, String> {
    s.strip_prefix('M').and_then(|d| d.parse::<u8>().ok()).filter(|m| *m <= 4).ok_or(format!("bad milestone {s:?}"))
}

fn req_str(keys: &[(String, Value)], k: &str, what: &str) -> Result<String, String> {
    match get(keys, k) {
        Some(Value::Str(s)) => Ok(s.clone()),
        _ => Err(format!("{what}: `{k}` must be a string")),
    }
}

fn req_arr(keys: &[(String, Value)], k: &str, what: &str) -> Result<Vec<String>, String> {
    match get(keys, k) {
        Some(Value::Arr(a)) => Ok(a.clone()),
        _ => Err(format!("{what}: `{k}` must be an array of strings")),
    }
}

impl Atlas {
    /// Parses `registries/atlas.toml`.
    ///
    /// # Errors
    /// A line outside the TOML subset, or a row with a missing or malformed field.
    pub fn parse(text: &str) -> Result<Self, String> {
        let doc = toml::parse(text)?;
        let current = milestone(&req_str(&doc.top, "current_milestone", "atlas")?)?;
        let mut crates = Vec::new();
        let mut modules = Vec::new();
        for (table, keys) in &doc.tables {
            if table == "module" {
                let module = req_str(keys, "module", "atlas module")?;
                let what = format!("atlas module {module}");
                modules.push(SplitModule {
                    krate: req_str(keys, "crate", &what)?,
                    future: req_str(keys, "future", &what)?,
                    milestone: milestone(&req_str(keys, "milestone", &what)?)?,
                    module,
                });
                continue;
            }
            if table != "crate" {
                return Err(format!("atlas: unknown table [[{table}]]"));
            }
            let name = req_str(keys, "name", "atlas row")?;
            let what = format!("atlas row {name}");
            let layer = match req_str(keys, "layer", &what)?.as_str() {
                "core" => Layer::Core,
                "shell" => Layer::Shell,
                "ingest" => Layer::Ingest,
                "dev" => Layer::Dev,
                other => return Err(format!("{what}: unknown layer {other:?}")),
            };
            let deps = req_arr(keys, "deps", &what)?
                .into_iter()
                .map(|d| match d.split_once(':') {
                    Some((m, c)) => Ok((milestone(m)?, c.to_owned())),
                    None => Ok((0, d)),
                })
                .collect::<Result<Vec<_>, String>>()?;
            if crates.iter().any(|r: &AtlasRow| r.name == name) {
                return Err(format!("atlas: {name} listed twice"));
            }
            crates.push(AtlasRow {
                milestone: milestone(&req_str(keys, "milestone", &what)?)?,
                external: req_arr(keys, "external", &what)?,
                name,
                layer,
                deps,
            });
        }
        for m in &modules {
            if !crates.iter().any(|r: &AtlasRow| r.name == m.krate) {
                return Err(format!("atlas: module {} names unknown crate {}", m.module, m.krate));
            }
        }
        Ok(Self { current, crates, modules })
    }

    /// The row for `name`.
    #[must_use]
    pub fn row(&self, name: &str) -> Option<&AtlasRow> {
        self.crates.iter().find(|r| r.name == name)
    }
}

/// One registered refusal (`registries/refusals.toml`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusalRow {
    /// `FCONC-REF-nnn`.
    pub code: String,
    /// The single crate that owns and originates it, once one does.
    pub krate: Option<String>,
    /// Downstream crates explicitly allowed to forward it through a normal path dependency on its owner.
    pub forwarded_by: Vec<String>,
    /// Its `RefusalCode` variant name; a retired code has none.
    pub name: Option<String>,
}

/// Parses `registries/refusals.toml` into its code-to-crate rows (the full registry is [`refusals::Registry`]).
///
/// # Errors
/// What [`refusals::Registry::parse`] refuses, or a code listed twice.
pub fn parse_refusals(text: &str) -> Result<Vec<RefusalRow>, String> {
    let reg = refusals::Registry::parse(text)?;
    let mut rows: Vec<RefusalRow> = Vec::new();
    for e in reg.entries {
        let code = format!("FCONC-REF-{:03}", e.number);
        if rows.iter().any(|r| r.code == code) {
            return Err(format!("refusals: {code} listed twice"));
        }
        rows.push(RefusalRow { code, krate: e.krate, forwarded_by: e.forwarded_by, name: e.name });
    }
    Ok(rows)
}

/// How a dependency is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepKind {
    /// `[dependencies]`.
    Normal,
    /// `[build-dependencies]`.
    Build,
    /// `[dev-dependencies]`: tests only; the dependency law does not apply.
    Dev,
}

/// One dependency of a workspace crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dep {
    /// The dependency's package name.
    pub name: String,
    /// How it is used.
    pub kind: DepKind,
    /// Whether it is a path dependency (a workspace crate) rather than a third-party one.
    pub path: bool,
}

/// One workspace crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// Package name.
    pub name: String,
    /// Its directory.
    pub dir: PathBuf,
    /// Its dependencies.
    pub deps: Vec<Dep>,
}

/// Reads the workspace from `cargo metadata --format-version 1 --no-deps` output.
///
/// # Errors
/// Output that is not the expected JSON.
pub fn members_from_metadata(json: &str) -> Result<Vec<Member>, String> {
    let v = Json::parse(json).map_err(|e| format!("cargo metadata: {e}"))?;
    let Some(Json::Arr(pkgs)) = v.get("packages") else {
        return Err("cargo metadata: no packages array".to_owned());
    };
    let s = |j: &Json, k: &str| match j.get(k) {
        Some(Json::Str(x)) => Ok(x.clone()),
        _ => Err(format!("cargo metadata: missing string {k}")),
    };
    let mut out = Vec::new();
    for p in pkgs {
        let manifest = PathBuf::from(s(p, "manifest_path")?);
        let dir = manifest.parent().ok_or("cargo metadata: manifest without a directory")?.to_path_buf();
        let mut deps = Vec::new();
        if let Some(Json::Arr(ds)) = p.get("dependencies") {
            for d in ds {
                let kind = match d.get("kind") {
                    Some(Json::Str(k)) if k == "dev" => DepKind::Dev,
                    Some(Json::Str(k)) if k == "build" => DepKind::Build,
                    _ => DepKind::Normal,
                };
                deps.push(Dep { name: s(d, "name")?, kind, path: matches!(d.get("path"), Some(Json::Str(_))) });
            }
        }
        out.push(Member { name: s(p, "name")?, dir, deps });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// Runs `cargo metadata` for the workspace at `root` and reads its members.
///
/// # Errors
/// When cargo cannot run or its output does not parse.
pub fn load_members(root: &Path) -> Result<Vec<Member>, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--no-deps", "--offline", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!("cargo metadata failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    members_from_metadata(&String::from_utf8_lossy(&out.stdout))
}

/// A rule broken, with its refusal code and exit class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// `FCONC-REF-nnn`.
    pub code: &'static str,
    /// The refusal's name.
    pub name: &'static str,
    /// Its exit class.
    pub exit: i32,
    /// What exactly is wrong.
    pub detail: String,
}

/// What a check did and found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckRun {
    /// `(name, detail)` per step, in order.
    pub steps: Vec<(String, String)>,
    /// `(name, text)` per line of arithmetic.
    pub arith: Vec<(String, String)>,
    /// Every violation found.
    pub violations: Vec<Violation>,
    /// Why the part that decides the gate could not run here. What did run must still hold.
    pub not_run: Option<String>,
}

impl CheckRun {
    fn step(&mut self, name: &str, detail: impl Into<String>) {
        self.steps.push((name.to_owned(), detail.into()));
    }

    /// The exit class of the run: the largest violation's, 4 when the deciding part did not run, else 0.
    #[must_use]
    pub fn exit(&self) -> i32 {
        let part_missing = if self.not_run.is_some() { WARN_EXIT } else { 0 };
        self.violations.iter().map(|v| v.exit).fold(part_missing, i32::max)
    }

    /// The gate verdict: `Fail` when any violation is above the warning class (exit 4, H.7 "Degraded"), `NotRun` when
    /// the deciding part did not run, else `Pass`. A WIP alarm warns and never fails (§31.8).
    #[must_use]
    pub fn verdict(&self) -> GateVerdict {
        match &self.not_run {
            _ if self.violations.iter().any(|v| v.exit != WARN_EXIT) => GateVerdict::Fail,
            Some(reason) => GateVerdict::NotRun { reason: reason.clone() },
            None => GateVerdict::Pass,
        }
    }
}

/// The warning exit class (plan App. H.7: "Degraded: partial, with the reasons listed").
pub const WARN_EXIT: i32 = 4;

const CRATE_CAP: (&str, &str, i32) = ("FCONC-REF-530", "CrateCapExceeded", 8);
const CONTRACT_INCOMPLETE: (&str, &str, i32) = ("FCONC-REF-531", "ContractIncomplete", 8);
const LAYER_VIOLATION: (&str, &str, i32) = ("FCONC-REF-532", "LayerViolation", 8);
const WIP_ALARM: (&str, &str, i32) = ("FCONC-REF-533", "WipAlarm", WARN_EXIT);

fn violation(r: (&'static str, &'static str, i32), detail: String) -> Violation {
    Violation { code: r.0, name: r.1, exit: r.2, detail }
}

/// The main-crate cap through M1 (9 core + 3 shell; spine §S8, ADJ R-07).
pub const MAIN_CAP: usize = 12;
/// The ingest-crate cap through M1.
pub const INGEST_CAP: usize = 2;

/// GATE-SCOPE-01, M0–M1 leg: every crate in the atlas and allowed through M1; main ≤ 12; ingest ≤ 2.
#[must_use]
pub fn check_scope(atlas: &Atlas, members: &[Member]) -> CheckRun {
    let mut run = CheckRun::default();
    let (mut core, mut shell, mut ingest, mut dev) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for m in members {
        let Some(row) = atlas.row(&m.name) else {
            run.violations.push(violation(CRATE_CAP, format!("{} is not in registries/atlas.toml", m.name)));
            run.step(&m.name, "not in the atlas");
            continue;
        };
        if row.milestone > 1 && atlas.current <= 1 {
            run.violations.push(violation(
                CRATE_CAP,
                format!("{} is an M{} crate; through M1 only M0 and M1 crates may exist", m.name, row.milestone),
            ));
        }
        run.step(&m.name, format!("{:?} layer, from M{}", row.layer, row.milestone));
        match row.layer {
            Layer::Core => core.push(m.name.as_str()),
            Layer::Shell => shell.push(m.name.as_str()),
            Layer::Ingest => ingest.push(m.name.as_str()),
            Layer::Dev => dev.push(m.name.as_str()),
        }
    }
    let main = core.len() + shell.len();
    run.arith.push((
        "main".to_owned(),
        format!(
            "main = core {} + shell {} = {main}; cap {MAIN_CAP}; {}",
            core.len(),
            shell.len(),
            verdict(main <= MAIN_CAP)
        ),
    ));
    run.arith.push((
        "ingest".to_owned(),
        format!("ingest = {}; cap {INGEST_CAP}; {}", ingest.len(), verdict(ingest.len() <= INGEST_CAP)),
    ));
    run.arith.push((
        "dev".to_owned(),
        format!("dev crates not counted: {}", if dev.is_empty() { "none".to_owned() } else { dev.join(", ") }),
    ));
    if main > MAIN_CAP {
        run.violations.push(violation(CRATE_CAP, format!("{main} main crates; the cap through M1 is {MAIN_CAP}")));
    }
    if ingest.len() > INGEST_CAP {
        run.violations.push(violation(CRATE_CAP, format!("{} ingest crates; the cap is {INGEST_CAP}", ingest.len())));
    }
    run
}

fn verdict(ok: bool) -> &'static str {
    if ok { "within" } else { "EXCEEDED" }
}

/// The five headings every `CONTRACT.md` carries (ADR-ATLAS-05; spine §S4 item 2), as level-2 headings.
pub const CONTRACT_HEADINGS: [&str; 5] = ["Inputs", "Outputs", "Invariants", "Refusals", "What it does not claim"];

/// `FCONC-REF-nnn` codes in a text, in order of first appearance.
#[must_use]
pub fn refusal_codes(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let b = text.as_bytes();
    let pat = b"FCONC-REF-";
    let mut i = 0;
    while i + pat.len() + 3 <= b.len() {
        if &b[i..i + pat.len()] == pat {
            let d = &b[i + pat.len()..i + pat.len() + 3];
            let next_is_digit = b.get(i + pat.len() + 3).is_some_and(u8::is_ascii_digit);
            if d.iter().all(u8::is_ascii_digit) && !next_is_digit {
                let code = String::from_utf8_lossy(&b[i..i + pat.len() + 3]).into_owned();
                if !out.contains(&code) {
                    out.push(code);
                }
            }
            i += pat.len();
        } else {
            i += 1;
        }
    }
    out
}

/// Every `RefusalCode::Name` path in `text`, in order of first appearance: how code emits a refusal through the
/// generated enum rather than a literal.
#[must_use]
pub fn refusal_variants(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let pat = "RefusalCode::";
    let mut rest = text;
    while let Some(k) = rest.find(pat) {
        rest = &rest[k + pat.len()..];
        let n = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
        let name = &rest[..n];
        if name.starts_with(|c: char| c.is_ascii_uppercase()) && !out.iter().any(|o| o == name) {
            out.push(name.to_owned());
        }
    }
    out
}

/// The Rust source files a crate emits refusals from: `build.rs` and everything under `src/`, sorted.
#[must_use]
pub fn source_files(dir: &Path) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(&dir.join("src"), &mut out);
    if dir.join("build.rs").is_file() {
        out.push(dir.join("build.rs"));
    }
    out.sort();
    out
}

/// GATE-CONTRACT-01, contract leg: the five headings in every crate's `CONTRACT.md`, and every `FCONC-REF` code
/// in its source owned there or explicitly registered for forwarding through a normal path dependency on
/// its owner. Every declared forwarding edge is validated, even without a source reference.
/// `read` returns a file's text, or `None` when it is missing.
pub fn check_contracts(
    members: &[Member],
    refusals: &[RefusalRow],
    read: &dyn Fn(&Path) -> Option<String>,
) -> CheckRun {
    let mut run = CheckRun::default();
    let (mut codes_seen, mut bad_contracts, mut unowned) = (0usize, 0usize, 0usize);
    let mut valid_forwards = Vec::new();
    for r in refusals.iter().filter(|r| !r.forwarded_by.is_empty()) {
        let Some(owner) = r.krate.as_deref() else {
            run.violations.push(violation(
                CONTRACT_INCOMPLETE,
                format!("{}: forwarding declared without an owning crate", r.code),
            ));
            continue;
        };
        if !members.iter().any(|m| m.name == owner) {
            run.violations.push(violation(
                CONTRACT_INCOMPLETE,
                format!("{}: forwarding owner {owner} is not a workspace member", r.code),
            ));
            continue;
        }
        for (index, forwarder) in r.forwarded_by.iter().enumerate() {
            let problem = if forwarder == owner {
                Some("the owner cannot also be a forwarding crate".to_owned())
            } else if r.forwarded_by[..index].contains(forwarder) {
                Some("forwarding crate listed twice".to_owned())
            } else {
                match members.iter().find(|m| &m.name == forwarder) {
                    None => Some("forwarding crate is not a workspace member".to_owned()),
                    Some(m)
                        if !m.deps.iter().any(|d| d.name == owner && d.kind == DepKind::Normal && d.path) =>
                    {
                        Some(format!("no direct normal path dependency on owner {owner}"))
                    }
                    Some(_) => None,
                }
            };
            if let Some(problem) = problem {
                run.violations.push(violation(
                    CONTRACT_INCOMPLETE,
                    format!("{forwarder}: invalid forwarding of {}: {problem}", r.code),
                ));
            } else {
                valid_forwards.push((r.code.as_str(), forwarder.as_str()));
            }
        }
    }
    for m in members {
        let path = m.dir.join("CONTRACT.md");
        match read(&path) {
            None => {
                bad_contracts += 1;
                run.step(&format!("{} CONTRACT.md", m.name), "missing");
                run.violations.push(violation(CONTRACT_INCOMPLETE, format!("{}: no CONTRACT.md", m.name)));
            }
            Some(text) => {
                let headings: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("## ")).map(str::trim).collect();
                let missing: Vec<&str> = CONTRACT_HEADINGS
                    .iter()
                    .copied()
                    .filter(|h| !headings.iter().any(|x| x.eq_ignore_ascii_case(h)))
                    .collect();
                run.step(
                    &format!("{} CONTRACT.md", m.name),
                    if missing.is_empty() { "five headings".to_owned() } else { format!("missing {missing:?}") },
                );
                if !missing.is_empty() {
                    bad_contracts += 1;
                    run.violations
                        .push(violation(CONTRACT_INCOMPLETE, format!("{}: CONTRACT.md lacks {missing:?}", m.name)));
                }
            }
        }
        let mut codes: Vec<String> = Vec::new();
        for f in source_files(&m.dir) {
            let text = read(&f).unwrap_or_default();
            let mut found = refusal_codes(&text);
            // The generated enum names every variant; it defines the codes and emits none.
            if !f.ends_with(refusals::GENERATED) {
                for v in refusal_variants(&text) {
                    if let Some(r) = refusals.iter().find(|r| r.name.as_deref() == Some(v.as_str())) {
                        found.push(r.code.clone());
                    }
                }
            }
            for c in found {
                if !codes.contains(&c) {
                    codes.push(c);
                }
            }
        }
        codes.sort();
        codes_seen += codes.len();
        for c in &codes {
            let owner = refusals.iter().find(|r| &r.code == c);
            if valid_forwards.contains(&(c.as_str(), m.name.as_str())) {
                continue;
            }
            if owner.is_none_or(|r| r.krate.as_deref() != Some(m.name.as_str())) {
                unowned += 1;
            }
            match owner {
                Some(r) if r.krate.as_deref() == Some(m.name.as_str()) => {}
                Some(RefusalRow { krate: None, .. }) => run.violations.push(violation(
                    CONTRACT_INCOMPLETE,
                    format!("{}: emits {c}, which registries/refusals.toml gives to no crate", m.name),
                )),
                Some(r) => run.violations.push(violation(
                    CONTRACT_INCOMPLETE,
                    format!(
                        "{}: emits {c}, which registries/refusals.toml gives to {}",
                        m.name,
                        r.krate.as_deref().unwrap_or("")
                    ),
                )),
                None => run.violations.push(violation(
                    CONTRACT_INCOMPLETE,
                    format!("{}: emits {c}, which has no row in registries/refusals.toml", m.name),
                )),
            }
        }
        run.step(
            &format!("{} refusals", m.name),
            if codes.is_empty() { "none in source".to_owned() } else { codes.join(", ") },
        );
    }
    run.arith.push((
        "contracts".to_owned(),
        format!("{} crates; {bad_contracts} without the five headings; pass rule: 0", members.len()),
    ));
    run.arith.push(("refusals".to_owned(), format!("{codes_seen} codes in source; {unowned} unowned; pass rule: 0")));
    run
}

/// GATE-CONTRACT-01, dependency leg: every normal and build edge is one the atlas allows at the current milestone.
#[must_use]
pub fn check_layers(atlas: &Atlas, members: &[Member]) -> CheckRun {
    let mut run = CheckRun::default();
    let mut edges = 0usize;
    for m in members {
        let row = atlas.row(&m.name);
        for d in m.deps.iter().filter(|d| d.kind != DepKind::Dev) {
            edges += 1;
            let allowed = match row {
                None => false,
                Some(r) if d.path => r.deps.iter().any(|(from, c)| c == &d.name && *from <= atlas.current),
                Some(r) => r.external.iter().any(|c| c == &d.name),
            };
            let kind = if d.path { "workspace" } else { "third-party" };
            run.step(
                &format!("{} -> {}", m.name, d.name),
                format!("{kind} {:?} edge; {}", d.kind, if allowed { "allowed" } else { "NOT ALLOWED" }),
            );
            if !allowed {
                run.violations.push(violation(
                    LAYER_VIOLATION,
                    format!(
                        "{} -> {} ({kind}) is not allowed by registries/atlas.toml at M{}",
                        m.name, d.name, atlas.current
                    ),
                ));
            }
        }
    }
    run.arith.push((
        "edges".to_owned(),
        format!("{edges} normal and build edges; {} not allowed; pass rule: 0", run.violations.len()),
    ));
    run
}

/// Writes one check's gate record (case `tree`) into `dir` through the BD-090 harness. Each input is
/// `(name, bytes)`; files of the checked-out tree are recorded with capture time 0, because the digest, not a
/// clock, identifies them (INV-LEDGER-4).
///
/// # Errors
/// Any harness error.
pub fn write_record(
    dir: &Path,
    spec: &GateSpec,
    case: &str,
    inputs: &[(String, Vec<u8>)],
    check: &CheckRun,
) -> Result<CaseOutcome, HarnessError> {
    run_case(dir, spec, case, |run: &mut GateRun| {
        for (name, bytes) in inputs {
            run.input(name, bytes, 0);
        }
        for (name, detail) in &check.steps {
            run.step(name, detail);
        }
        for v in &check.violations {
            run.step(v.code, &format!("{}: {}", v.name, v.detail));
        }
        for (name, text) in &check.arith {
            run.arith(name, text);
        }
        check.verdict()
    })
}

/// Whether `text` uses the path `head::name` (or a `head::{…}` group naming `name`) for any head in `heads`, and
/// in a crate root also a bare `name::` path. Comments count: a doc link into a module that leaves breaks too.
fn uses_module(text: &str, name: &str, heads: &[&str], root: bool) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let b = text.as_bytes();
    let starts_path = |i: usize| i == 0 || !(ident(b[i - 1] as char) || b[i - 1] == b':');
    let at_name = |rest: &str| rest.strip_prefix(name).is_some_and(|r| !r.starts_with(ident));
    for (i, _) in text.match_indices("::") {
        let before = &text[..i];
        let head_start = before.char_indices().rev().find(|(_, c)| !ident(*c)).map_or(0, |(j, c)| j + c.len_utf8());
        let head = &before[head_start..];
        let rest = &text[i + 2..];
        if heads.contains(&head) && starts_path(head_start) {
            if at_name(rest) {
                return true;
            }
            if let Some(group) = rest.strip_prefix('{')
                && top_level_items(group).iter().any(|item| at_name(item.trim_start()))
            {
                return true;
            }
        }
        if root && head == name && starts_path(head_start) {
            return true;
        }
    }
    false
}

/// GATE-CONTRACT-01, module leg (ADR-ATLAS-02): no file that stays in a crate uses a module the atlas says will
/// leave it, because after the split the new crate depends on its old host and the host cannot depend back.
/// `read` returns a file's text, or `None` when it is missing.
pub fn check_modules(atlas: &Atlas, members: &[Member], read: &dyn Fn(&Path) -> Option<String>) -> CheckRun {
    let mut run = CheckRun::default();
    let mut checked = 0usize;
    for m in members {
        let leaving: Vec<&SplitModule> = atlas.modules.iter().filter(|s| s.krate == m.name).collect();
        if leaving.is_empty() {
            continue;
        }
        let src = m.dir.join("src");
        for s in &leaving {
            let own_file = src.join(format!("{}.rs", s.module));
            let own_dir = src.join(&s.module);
            for f in source_files(&m.dir) {
                if f == own_file || f.starts_with(&own_dir) {
                    continue;
                }
                checked += 1;
                let text = read(&f).unwrap_or_default();
                let root = f == src.join("lib.rs") || f == src.join("main.rs");
                let top = f.parent() == Some(src.as_path());
                let mut heads = vec!["crate"];
                if top {
                    heads.extend(["self", "super"]);
                }
                let text: String = if root {
                    text.lines().filter(|l| !is_mod_decl(l, &s.module)).collect::<Vec<_>>().join("\n")
                } else {
                    text
                };
                if uses_module(&text, &s.module, &heads, root) {
                    let rel = f.strip_prefix(&m.dir).unwrap_or(&f).display().to_string();
                    run.step(&format!("{} {rel}", m.name), format!("uses {}, which leaves", s.module));
                    run.violations.push(violation(
                        LAYER_VIOLATION,
                        format!(
                            "{}: {rel} uses module {}, which leaves for {} at M{}; move the code into it or keep it out",
                            m.name, s.module, s.future, s.milestone
                        ),
                    ));
                }
            }
            run.step(&format!("{} {}", m.name, s.module), format!("leaves for {} at M{}", s.future, s.milestone));
        }
    }
    run.arith.push((
        "modules".to_owned(),
        format!(
            "{} modules leave a crate; {checked} (module, file) pairs scanned; {} uses from outside; pass rule: 0",
            atlas.modules.len(),
            run.violations.len()
        ),
    ));
    run
}

/// The comma-separated items of a `{…}` group up to its closing brace, splitting only at depth 0.
fn top_level_items(group: &str) -> Vec<&str> {
    let (mut depth, mut start, mut items) = (0usize, 0usize, Vec::new());
    for (i, c) in group.char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 0 => {
                items.push(&group[start..i]);
                return items;
            }
            '}' => depth -= 1,
            ',' if depth == 0 => {
                items.push(&group[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    items.push(&group[start..]);
    items
}

fn is_mod_decl(line: &str, module: &str) -> bool {
    let l = line.trim();
    let l = l.strip_prefix("pub ").unwrap_or(l);
    let l = l.strip_prefix("pub(crate) ").unwrap_or(l);
    l == format!("mod {module};") || l == format!("mod {module} {{")
}

/// The after-M1 WIP limit: main crates changed in the window.
pub const WIP_CAP: usize = 8;
/// The WIP window, in seconds (14 days).
pub const WIP_WINDOW_SECS: i64 = 14 * 86_400;

/// One commit: its committer time and the repository-relative paths it changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    /// Committer time, Unix seconds.
    pub unix: i64,
    /// Paths it changed, relative to the repository root.
    pub paths: Vec<String>,
}

/// GATE-SCOPE-01, after-M1 leg: main crates with commits in the 14 days up to `head_unix` (the HEAD commit's time,
/// not the wall clock, so the record is a function of the repository). `dirs` maps each crate to its
/// repository-relative directory. More than 8 warns with 533 (exit 4); it never fails the gate.
#[must_use]
pub fn check_wip(atlas: &Atlas, dirs: &[(String, String)], commits: &[Commit], head_unix: i64) -> CheckRun {
    let mut run = CheckRun::default();
    let since = head_unix - WIP_WINDOW_SECS;
    let in_window: Vec<&Commit> = commits.iter().filter(|c| c.unix > since && c.unix <= head_unix).collect();
    let mut active: Vec<&str> = Vec::new();
    for (name, dir) in dirs {
        let main = atlas.row(name).is_some_and(|r| matches!(r.layer, Layer::Core | Layer::Shell));
        let prefix = format!("{}/", dir.trim_end_matches('/'));
        let n = in_window.iter().filter(|c| c.paths.iter().any(|p| p.starts_with(&prefix))).count();
        if main && n > 0 {
            active.push(name);
        }
        run.step(name, format!("{n} commits in the window{}", if main { "" } else { "; not a main crate" }));
    }
    run.arith.push((
        "window".to_owned(),
        format!("({since}, {head_unix}] = the 14 days up to HEAD; {} commits in it", in_window.len()),
    ));
    run.arith.push((
        "wip".to_owned(),
        format!("{} main crates changed; cap {WIP_CAP}; {}", active.len(), verdict(active.len() <= WIP_CAP)),
    ));
    if active.len() > WIP_CAP {
        run.violations.push(violation(
            WIP_ALARM,
            format!("{} main crates changed in 14 days (cap {WIP_CAP}): {}", active.len(), active.join(", ")),
        ));
    }
    run
}

/// Reads the commits of the 14 days up to HEAD, and HEAD's time, with `git log`.
///
/// # Errors
/// When git cannot run or its output does not parse.
pub fn load_commits(root: &Path) -> Result<(Vec<Commit>, i64), String> {
    let git = |args: &[&str]| -> Result<String, String> {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .map_err(|e| format!("git: {e}"))?;
        if !out.status.success() {
            return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let head: i64 = git(&["log", "-1", "--format=%ct", "HEAD"])?.trim().parse().map_err(|e| format!("git: {e}"))?;
    let since = format!("--since=@{}", head - WIP_WINDOW_SECS);
    let log = git(&["log", "--no-renames", "--format=%x01%ct", "--name-only", &since, "HEAD"])?;
    let mut commits = Vec::new();
    for chunk in log.split('\u{1}').skip(1) {
        let mut lines = chunk.lines();
        let unix = lines.next().unwrap_or("").trim().parse().map_err(|e| format!("git log: {e}"))?;
        commits.push(Commit { unix, paths: lines.filter(|l| !l.is_empty()).map(str::to_owned).collect() });
    }
    Ok((commits, head))
}

/// One leg of a gate (FMT-GATE-1; plan App. H.1, §41).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateRow {
    /// Gate id.
    pub id: String,
    /// Leg name, as written into the record.
    pub leg: String,
    /// First milestone the leg is in force.
    pub from: u8,
    /// Last milestone it is in force, if it ends.
    pub until: Option<u8>,
    /// The xtask checks that produce it.
    pub commands: Vec<String>,
    /// Whether an `InsufficientEvidence` verdict is terminal for it.
    pub ie_allowed: bool,
}

impl GateRow {
    /// Whether the leg is in force at milestone `m`.
    #[must_use]
    pub fn in_force(&self, m: u8) -> bool {
        self.from <= m && self.until.is_none_or(|u| m <= u)
    }
}

/// Parses `registries/gates.toml`. Every row needs `id`, `leg`, `from`, `section`, `commands`, `pass_rule`,
/// `data_clock`, `ie_allowed`, `kill` and `fallback`; `until` is optional.
///
/// # Errors
/// A line outside the subset, a missing field, or two rows for one gate and leg.
pub fn parse_gates(text: &str) -> Result<Vec<GateRow>, String> {
    let doc = toml::parse(text)?;
    let mut rows: Vec<GateRow> = Vec::new();
    for (table, keys) in &doc.tables {
        if table != "gate" {
            return Err(format!("gates: unknown table [[{table}]]"));
        }
        let id = req_str(keys, "id", "gate row")?;
        let leg = req_str(keys, "leg", &id)?;
        let what = format!("gate {id} leg {leg}");
        for k in ["section", "pass_rule", "data_clock", "kill", "fallback"] {
            req_str(keys, k, &what)?;
        }
        let ie_allowed = match get(keys, "ie_allowed") {
            Some(Value::Bool(b)) => *b,
            _ => return Err(format!("{what}: `ie_allowed` must be true or false")),
        };
        let until = match get(keys, "until") {
            None => None,
            Some(Value::Str(u)) => Some(milestone(u)?),
            Some(_) => return Err(format!("{what}: `until` must be a string")),
        };
        if rows.iter().any(|r| r.id == id && r.leg == leg) {
            return Err(format!("gates: {what} listed twice"));
        }
        rows.push(GateRow {
            from: milestone(&req_str(keys, "from", &what)?)?,
            commands: req_arr(keys, "commands", &what)?,
            until,
            ie_allowed,
            id,
            leg,
        });
    }
    Ok(rows)
}

/// The leg of `gate` that `command` produces at milestone `m`.
///
/// # Errors
/// When no leg, or more than one, is in force.
pub fn leg_in_force<'a>(rows: &'a [GateRow], gate: &str, command: &str, m: u8) -> Result<&'a GateRow, String> {
    let hits: Vec<&GateRow> =
        rows.iter().filter(|r| r.id == gate && r.in_force(m) && r.commands.iter().any(|c| c == command)).collect();
    match hits.as_slice() {
        [one] => Ok(one),
        [] => Err(format!("registries/gates.toml: no leg of {gate} produced by {command} is in force at M{m}")),
        _ => Err(format!(
            "registries/gates.toml: {} legs of {gate} produced by {command} are in force at M{m}",
            hits.len()
        )),
    }
}
