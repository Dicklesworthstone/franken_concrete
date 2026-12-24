//! GATE-CORE-01 (plan §30.11; INV-SUB-1, ADR-SUB-12): `check-core-closure`. For each target registered in
//! `registries/closure.toml`, it reads `cargo metadata --locked --offline --filter-platform <triple>` and walks each
//! core crate's production closure (normal and build edges) and test closure (the crate's own dev edges too).
//!
//! Every package outside the workspace must match a reviewed FMT-CLOSURE-1 row on closure, package, version, source,
//! `Cargo.lock` checksum, kind, resolved features, target and reaching core crate, and the row's exception must not
//! have expired. A mismatch refuses 525, and so does a row that no closure reaches, because the closure must *equal*
//! its rows. A never-admitted package (§30.8), a `links` key or a native build refuses 514 whatever its row says.
//!
//! GATE-CLOSURE-01 (`check-closure`, [`check_stable_closures`]) reads the same metadata for the production closure
//! of the shell roots and the test closure of the whole workspace, and refuses an unstable feature in either (524).
//! [`add_release_closure`] then holds the release's build commands to that production closure.

use fconc_core::gaterec::json::Json;

use crate::toml::{self, Value, get};

use super::{CheckRun, milestone, violation};

const UNREVIEWED: (&str, &str, i32) = ("FCONC-REF-525", "ClosureRowUnreviewed", 8);
const FORBIDDEN: (&str, &str, i32) = ("FCONC-REF-514", "CoreClosureViolation", 8);
const FS_LINKED: (&str, &str, i32) = ("FCONC-REF-518", "FrankenSimLinked", 8);
const CROSSING: (&str, &str, i32) = ("FCONC-REF-522", "ClosureCrossing", 8);
const SEALER_LINKED: (&str, &str, i32) = ("FCONC-REF-523", "SealerLinked", 8);

/// Never admitted to a core closure (INV-SUB-1): the runtime, SQL, MCP and TUI suites, data-parallel and linear
/// algebra crates, and network or async-runtime crates. A name matches exactly or as a `-`/`_` prefix.
pub const NEVER: [&str; 23] = [
    "asupersync", "fsqlite", "fastmcp", "ftui", "rayon", "tokio", "nalgebra", "async-std", "smol", "mio", "hyper",
    "reqwest", "ureq", "socket2", "h2", "rustls", "native-tls", "openssl", "curl", "isahc", "actix", "async-io",
    "polling",
];
/// Build dependencies that mean a native build.
pub const NATIVE_BUILD: [&str; 5] = ["cc", "cmake", "pkg-config", "bindgen", "vcpkg"];
/// The qualification closures checked at M0.
pub const CLOSURES: [&str; 2] = ["Production", "Test"];

#[derive(Debug)]
struct Pkg {
    id: String,
    name: String,
    version: String,
    source: String,
    links: Option<String>,
    proc_macro: bool,
    workspace: bool,
    manifest_path: String,
    rust_version: Option<String>,
    /// The names of its programs.
    bins: Vec<String>,
}

#[derive(Debug)]
struct Edge {
    to: String,
    normal: bool,
    build: bool,
    dev: bool,
}

#[derive(Debug)]
struct Node {
    id: String,
    edges: Vec<Edge>,
    features: Vec<String>,
}

/// The parts of one `cargo metadata` document the check reads.
#[derive(Debug)]
pub struct Metadata {
    pkgs: Vec<Pkg>,
    nodes: Vec<Node>,
}

fn js<'a>(j: &'a Json, k: &str) -> Option<&'a str> {
    match j.get(k) {
        Some(Json::Str(s)) => Some(s),
        _ => None,
    }
}

fn ja<'a>(j: &'a Json, k: &str) -> &'a [Json] {
    match j.get(k) {
        Some(Json::Arr(a)) => a,
        _ => &[],
    }
}

/// Whether a target of `cargo metadata` is of this kind.
fn is_kind(target: &Json, kind: &str) -> bool {
    ja(target, "kind").iter().any(|k| matches!(k, Json::Str(s) if s == kind))
}

/// Parses `cargo metadata --format-version 1` output with its resolve graph.
///
/// # Errors
/// Output that is not that JSON, or has no resolve graph.
pub fn parse_metadata(json: &str) -> Result<Metadata, String> {
    let v = Json::parse(json).map_err(|e| format!("cargo metadata: {e}"))?;
    let members: Vec<&str> = ja(&v, "workspace_members").iter().filter_map(|m| if let Json::Str(s) = m { Some(s.as_str()) } else { None }).collect();
    let mut pkgs = Vec::new();
    for p in ja(&v, "packages") {
        let id = js(p, "id").ok_or("cargo metadata: package without id")?.to_owned();
        pkgs.push(Pkg {
            workspace: members.contains(&id.as_str()),
            name: js(p, "name").ok_or("cargo metadata: package without name")?.to_owned(),
            version: js(p, "version").ok_or("cargo metadata: package without version")?.to_owned(),
            source: js(p, "source").unwrap_or_default().to_owned(),
            links: js(p, "links").map(str::to_owned),
            manifest_path: js(p, "manifest_path").unwrap_or_default().to_owned(),
            rust_version: js(p, "rust_version").map(str::to_owned),
            proc_macro: ja(p, "targets").iter().any(|t| is_kind(t, "proc-macro")),
            bins: ja(p, "targets").iter().filter(|t| is_kind(t, "bin")).filter_map(|t| js(t, "name")).map(str::to_owned).collect(),
            id,
        });
    }
    let resolve = v.get("resolve").filter(|r| !matches!(r, Json::Null)).ok_or("cargo metadata: no resolve graph")?;
    let mut nodes = Vec::new();
    for n in ja(resolve, "nodes") {
        let id = js(n, "id").ok_or("cargo metadata: node without id")?.to_owned();
        let mut edges = Vec::new();
        for d in ja(n, "deps") {
            let kinds: Vec<Option<&str>> = ja(d, "dep_kinds").iter().map(|k| js(k, "kind")).collect();
            edges.push(Edge {
                to: js(d, "pkg").ok_or("cargo metadata: dep without pkg")?.to_owned(),
                normal: kinds.contains(&None),
                build: kinds.contains(&Some("build")),
                dev: kinds.contains(&Some("dev")),
            });
        }
        let mut features: Vec<String> = ja(n, "features").iter().filter_map(|f| if let Json::Str(s) = f { Some(s.clone()) } else { None }).collect();
        features.sort();
        nodes.push(Node { id, edges, features });
    }
    Ok(Metadata { pkgs, nodes })
}

impl Metadata {
    fn pkg(&self, id: &str) -> Option<&Pkg> {
        self.pkgs.iter().find(|p| p.id == id)
    }

    fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Returns `(id, version, source, resolved_features)` for every package with the exact name `name`.
    #[must_use]
    pub fn packages_named(&self, name: &str) -> Vec<(String, String, String, Vec<String>)> {
        let mut out = Vec::new();
        for p in self.pkgs.iter().filter(|p| p.name == name) {
            let feats = self.node(&p.id).map(|n| n.features.clone()).unwrap_or_default();
            out.push((p.id.clone(), p.version.clone(), p.source.clone(), feats));
        }
        out.sort();
        out
    }

    /// Returns sorted names of workspace packages that directly depend (normal or build) on `pkg_id`.
    #[must_use]
    pub fn workspace_dependents_of(&self, pkg_id: &str) -> Vec<String> {
        let mut out = Vec::new();
        for p in self.pkgs.iter().filter(|p| p.workspace) {
            if let Some(n) = self.node(&p.id)
                && n.edges.iter().any(|e| (e.normal || e.build) && e.to == pkg_id)
            {
                out.push(p.name.clone());
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// `(package id, reached through a normal path)` for every package in `root`'s closure, `root` excluded.
    fn walk(&self, root: &str, test: bool) -> Vec<(String, bool)> {
        let mut seen: Vec<(String, bool)> = Vec::new();
        let mut stack: Vec<(String, bool)> = Vec::new();
        if let Some(node) = self.node(root) {
            for e in &node.edges {
                if e.normal || (test && e.dev) {
                    stack.push((e.to.clone(), false));
                }
                if e.build {
                    stack.push((e.to.clone(), true));
                }
            }
        }
        while let Some((id, host)) = stack.pop() {
            if id == root || seen.contains(&(id.clone(), host)) {
                continue;
            }
            if let Some(node) = self.node(&id) {
                for e in &node.edges {
                    if e.normal {
                        stack.push((e.to.clone(), host));
                    }
                    if e.build {
                        stack.push((e.to.clone(), true));
                    }
                }
            }
            seen.push((id, host));
        }
        let mut out: Vec<(String, bool)> = Vec::new();
        for (id, host) in seen {
            match out.iter_mut().find(|(i, _)| *i == id) {
                Some((_, normal)) => *normal |= !host,
                None => out.push((id, !host)),
            }
        }
        out.sort();
        out
    }
}

/// One FMT-CLOSURE-1 row.
#[derive(Clone, Debug)]
pub struct Row {
    closure: String,
    package: String,
    version: String,
    source: String,
    checksum: String,
    kind: String,
    features: Vec<String>,
    targets: Vec<String>,
    reachable_from: Vec<String>,
    expires: Option<u8>,
}

/// The registered targets and the rows of `registries/closure.toml`.
///
/// # Errors
/// A line outside the TOML subset, or a row missing a field.
pub fn parse_rows(text: &str) -> Result<(Vec<String>, Vec<Row>), String> {
    let doc = toml::parse(text)?;
    let arr = |keys: &[(String, Value)], k: &str, what: &str| match get(keys, k) {
        Some(Value::Arr(a)) => Ok(a.clone()),
        _ => Err(format!("{what}: missing array {k}")),
    };
    let st = |keys: &[(String, Value)], k: &str, what: &str| match get(keys, k) {
        Some(Value::Str(s)) => Ok(s.clone()),
        _ => Err(format!("{what}: missing string {k}")),
    };
    let targets = arr(&doc.top, "targets", "closure.toml")?;
    let mut rows = Vec::new();
    for (_, keys) in doc.tables.iter().filter(|(t, _)| t == "package") {
        let what = format!("closure row {}", st(keys, "package", "closure row")?);
        for k in ["purpose", "licence_spdx", "licence_sha256", "reviewer", "reviewed", "command"] {
            st(keys, k, &what)?;
        }
        let mut features = arr(keys, "features", &what)?;
        features.sort();
        rows.push(Row {
            closure: st(keys, "closure", &what)?,
            package: st(keys, "package", &what)?,
            version: st(keys, "version", &what)?,
            source: st(keys, "source", &what)?,
            checksum: st(keys, "checksum", &what)?,
            kind: st(keys, "kind", &what)?,
            features,
            targets: arr(keys, "targets", &what)?,
            reachable_from: arr(keys, "reachable_from", &what)?,
            expires: match get(keys, "exception_expires") {
                Some(Value::Str(m)) => Some(milestone(m)?),
                _ => None,
            },
        });
    }
    Ok((targets, rows))
}

/// `(name, version) -> checksum` from a `Cargo.lock`.
#[must_use]
pub fn lock_checksums(text: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let (mut name, mut version) = (String::new(), String::new());
    for line in text.lines().map(str::trim) {
        let val = |p: &str| line.strip_prefix(p).and_then(|r| r.strip_suffix('"')).map(str::to_owned);
        if line == "[[package]]" {
            (name, version) = (String::new(), String::new());
        } else if let Some(v) = val("name = \"") {
            name = v;
        } else if let Some(v) = val("version = \"") {
            version = v;
        } else if let Some(v) = val("checksum = \"") {
            out.push((name.clone(), version.clone(), v));
        }
    }
    out
}

/// Runs `cargo metadata --format-version 1 --locked --offline --filter-platform <triple>` for the workspace at
/// `root`.
///
/// # Errors
/// When cargo cannot run or fails.
pub fn metadata_for(root: &std::path::Path, triple: &str) -> Result<String, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--locked", "--offline", "--filter-platform", triple])
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .output()
        .map_err(|e| format!("cargo metadata --filter-platform {triple}: {e}"))?;
    if !out.status.success() {
        return Err(format!("cargo metadata --filter-platform {triple} failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn never(name: &str) -> Option<&'static str> {
    NEVER.iter().copied().find(|n| name == *n || name.starts_with(&format!("{n}-")) || name.starts_with(&format!("{n}_")))
}

/// GATE-CORE-01 over the registry text, the lock file, the core crates (atlas layer `core` members) and one
/// `cargo metadata` document per registered target, given as `(triple, json)`.
///
/// # Errors
/// The registry or a metadata document does not parse, or a target in the registry has no document.
pub fn check_core_closure(
    registry: &str,
    lock: &str,
    cores: &[String],
    current: u8,
    metadata: &[(String, String)],
) -> Result<CheckRun, String> {
    let (targets, rows) = parse_rows(registry)?;
    let sums = lock_checksums(lock);
    let mut run = CheckRun::default();
    let mut used = vec![false; rows.len()];
    let (mut forbidden, mut external) = (0, Vec::<String>::new());
    for t in &targets {
        let json = &metadata.iter().find(|(m, _)| m == t).ok_or_else(|| format!("no cargo metadata for target {t}"))?.1;
        let m = parse_metadata(json)?;
        for core in cores {
            let Some(root) = m.pkgs.iter().find(|p| p.workspace && &p.name == core) else { continue };
            for closure in CLOSURES {
                let reached = m.walk(&root.id, closure == "Test");
                let (mut ws, mut ext) = (0, 0);
                for (id, normal) in &reached {
                    let p = m.pkg(id).ok_or_else(|| format!("cargo metadata: node {id} has no package"))?;
                    if p.workspace {
                        ws += 1;
                        continue;
                    }
                    ext += 1;
                    let at = format!("{t} {closure} closure of {core}: {} {}", p.name, p.version);
                    if !external.contains(&p.name) {
                        external.push(p.name.clone());
                    }
                    let native = m.node(id).and_then(|node| {
                        node.edges.iter().filter(|e| e.build).find_map(|e| m.pkg(&e.to).map(|b| b.name.as_str()).filter(|b| NATIVE_BUILD.contains(b)))
                    });
                    for why in [
                        never(&p.name).map(|n| format!("never admitted ({n}; INV-SUB-1)")),
                        p.links.as_ref().map(|l| format!("has a links key ({l})")),
                        native.map(|b| format!("builds native code through {b}")),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        forbidden += 1;
                        run.violations.push(violation(FORBIDDEN, format!("{at} {why}")));
                    }
                    let kind = if p.proc_macro { "HostProcMacro" } else if *normal { "Normal" } else { "Build" };
                    let features = m.node(id).map(|n| n.features.clone()).unwrap_or_default();
                    let checksum = sums.iter().find(|(n, v, _)| *n == p.name && *v == p.version).map(|s| s.2.as_str()).unwrap_or("");
                    let Some(i) = rows.iter().position(|r| r.closure == closure && r.package == p.name && r.version == p.version) else {
                        run.violations.push(violation(UNREVIEWED, format!("{at} has no reviewed row")));
                        continue;
                    };
                    used[i] = true;
                    let r = &rows[i];
                    let mut off = Vec::new();
                    if r.source != p.source {
                        off.push(format!("source {} (row {})", p.source, r.source));
                    }
                    if r.checksum != checksum {
                        off.push(format!("checksum {checksum:?} (row {:?})", r.checksum));
                    }
                    if r.kind != kind {
                        off.push(format!("kind {kind} (row {})", r.kind));
                    }
                    if r.features != features {
                        off.push(format!("features {features:?} (row {:?})", r.features));
                    }
                    if !r.targets.iter().any(|x| x == "all" || x == t) {
                        off.push(format!("target {t} (row {:?})", r.targets));
                    }
                    if !r.reachable_from.contains(core) {
                        off.push(format!("reached from {core} (row {:?})", r.reachable_from));
                    }
                    if r.expires.is_some_and(|e| e < current) {
                        off.push(format!("exception expired at M{}", r.expires.unwrap_or_default()));
                    }
                    if !off.is_empty() {
                        run.violations.push(violation(UNREVIEWED, format!("{at} is off its row: {}", off.join("; "))));
                    }
                }
                run.step(&format!("{t} {closure} {core}"), format!("{ws} workspace and {ext} external packages"));
            }
        }
    }
    for (r, _) in rows.iter().zip(&used).filter(|(_, u)| !**u) {
        run.violations.push(violation(
            UNREVIEWED,
            format!("row {} {} {} is in no core crate's closure on any registered target", r.closure, r.package, r.version),
        ));
    }
    let present: Vec<&String> = cores.iter().filter(|c| run.steps.iter().any(|(s, _)| s.ends_with(&format!(" {c}")))).collect();
    run.arith.push((
        "closures".to_owned(),
        format!(
            "{} targets x {} core crates present ({}) x {} closures; {} external packages reached{}; {} reviewed rows, {} unreached; pass rule: every package on a matching row and every row reached",
            targets.len(),
            present.len(),
            present.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "),
            CLOSURES.len(),
            external.len(),
            if external.is_empty() { String::new() } else { format!(" ({})", external.join(", ")) },
            rows.len(),
            used.iter().filter(|u| !**u).count()
        ),
    ));
    run.arith.push((
        "forbidden".to_owned(),
        format!("{forbidden} never-admitted, links-key or native-build packages in a core closure; pass rule: 0"),
    ));
    Ok(run)
}

/// Generated Markdown closure table path (`ADR-SUB-12`, `GATE-CORE-01`).
pub const CLOSURE_TABLE_PATH: &str = "registries/closure_table.md";

/// Deterministically renders the human-readable Markdown closure table from `registries/closure.toml`
/// (`xtask gen-closure-table`, plan §30.3 ADR-SUB-12, §30.11 GATE-CORE-01).
///
/// # Errors
/// Returns an error if `registries/closure.toml` fails strict parsing.
pub fn render_closure_table(registry: &str) -> Result<String, String> {
    let (targets, mut rows) = parse_rows(registry)?;
    rows.sort_by(|a, b| {
        (&a.closure, &a.package, &a.version).cmp(&(&b.closure, &b.package, &b.version))
    });
    let mut out = String::new();
    out.push_str(
        "<!-- @generated by `xtask gen-closure-table` from `registries/closure.toml` (FMT-CLOSURE-1; ADR-SUB-12; GATE-CORE-01). Do not edit by hand. -->\n",
    );
    out.push_str("# Reviewed Core & Ingest Closure Table (FMT-CLOSURE-1)\n\n");
    out.push_str("- **Schema version:** `1`\n");
    let target_list: Vec<String> = targets.iter().map(|t| format!("`{t}`")).collect();
    out.push_str(&format!("- **Registered targets:** {}\n", target_list.join(", ")));
    out.push_str(
        "- **Checked closures:** `Production`, `Test`, `Release`, `Ingest` (with `Lab` / `frankenlab` isolated from core and ingest)\n",
    );
    out.push_str(&format!("- **Reviewed external package rows:** `{}`\n\n", rows.len()));
    out.push_str("| Closure | Package | Version | Kind | Source | Features | Targets | Reachable From | Exception Expires |\n");
    out.push_str("|---|---|---|---|---|---|---|---|---|\n");
    if rows.is_empty() {
        out.push_str("| *(none — all core and ingest closures are std-only at M0)* | — | — | — | — | — | — | — | — |\n");
    } else {
        let cell = |s: &str| s.replace('|', "\\|");
        for r in &rows {
            let feats = if r.features.is_empty() { "—".to_owned() } else { r.features.join(", ") };
            let tgs = r.targets.join(", ");
            let from = r.reachable_from.join(", ");
            let exp = r.expires.map_or_else(|| "none".to_owned(), |m| format!("M{m}"));
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                cell(&r.closure),
                cell(&r.package),
                cell(&r.version),
                cell(&r.kind),
                cell(&r.source),
                cell(&feats),
                cell(&tgs),
                cell(&from),
                cell(&exp)
            ));
        }
    }
    Ok(out)
}

fn is_franken_sim_pkg(name: &str) -> bool {
    name.starts_with("fs-") || name.starts_with("fs_")
}

/// A package of another closure: an ingest crate, any package in this repository or beside it that is no member of the
/// workspace (`fconc-fsim-worker`, the website's crates), or a published one with a telling name.
fn is_crossed_closure_pkg(p: &Pkg, ingests: &[String]) -> bool {
    let name = p.name.as_str();
    ingests.iter().any(|i| i == name)
        || (p.source.is_empty() && !p.workspace)
        || name == "mcp"
        || name == "oracle"
        || name.starts_with("fconc-mcp")
        || name.starts_with("mcp-")
        || name.starts_with("worker-")
        || name.starts_with("fconc-worker")
        || name.starts_with("oracle-")
        || name.starts_with("fconc-oracle")
}

/// Checks `BD-011` cross-closure isolation invariants across every registered target's resolved graph:
/// - `FCONC-REF-518` (`FrankenSimLinked`, exit 8): no `fs-*` package in any FC closure other than `worker-fsim`.
/// - `FCONC-REF-522` (`ClosureCrossing`, exit 8): no main workspace crate depends on an ingest, mcp, worker, or oracle crate.
/// - `FCONC-REF-523` (`SealerLinked`, exit 8): no non-sealer workspace crate's closure contains `fconc-sealer`.
///
/// # Errors
/// Returns an error if any metadata document fails to parse.
pub fn check_closure_boundaries(ingests: &[String], metadata: &[(String, String)]) -> Result<CheckRun, String> {
    let mut run = CheckRun::default();
    let (mut fs_hits, mut crossing_hits, mut sealer_hits) = (0usize, 0usize, 0usize);
    for (triple, json) in metadata {
        let m = parse_metadata(json)?;
        for root in m.pkgs.iter().filter(|p| p.workspace) {
            let is_main = !ingests.contains(&root.name)
                && root.name != "fconc-sealer"
                && root.name != "xtask"
                && !root.name.starts_with("worker-");
            for (id, _) in m.walk(&root.id, false) {
                let Some(p) = m.pkg(&id) else { continue };
                if root.name != "worker-fsim" && is_franken_sim_pkg(&p.name) {
                    fs_hits += 1;
                    run.violations.push(violation(
                        FS_LINKED,
                        format!("{triple} closure of {} links FrankenSim package {} {} (only worker-fsim may link fs-*)", root.name, p.name, p.version),
                    ));
                }
                if is_main && is_crossed_closure_pkg(p, ingests) {
                    crossing_hits += 1;
                    run.violations.push(violation(
                        CROSSING,
                        format!("{triple} main crate {} reaches isolated closure package {} {}", root.name, p.name, p.version),
                    ));
                }
                if root.name != "fconc-sealer" && p.name == "fconc-sealer" {
                    sealer_hits += 1;
                    run.violations.push(violation(
                        SEALER_LINKED,
                        format!("{triple} agent-facing/non-sealer crate {} links fconc-sealer {}", root.name, p.version),
                    ));
                }
            }
        }
    }
    run.step(
        "closure-boundaries",
        format!("fs-* leaks={fs_hits}, closure crossings={crossing_hits}, sealer links={sealer_hits}"),
    );
    run.arith.push((
        "boundaries".to_owned(),
        format!(
            "FCONC-REF-518 fs-* links: {fs_hits}; FCONC-REF-522 main->ingest/mcp/worker/oracle crossings: {crossing_hits}; FCONC-REF-523 non-sealer->fconc-sealer links: {sealer_hits}; pass rule: 0 each"
        ),
    ));
    Ok(run)
}

/// Complete `GATE-CORE-01` check:
/// - core crate `Production` & `Test` closures across all registered targets ([`check_core_closure`]);
/// - ingest crate (`fconc-mirror`, `fconc-ingest`) `Ingest` closure across all registered targets;
/// - release closure roots (`PRODUCTION_ROOTS`) & lab isolation (zero core/ingest crate reaches `fconc-labtests` or `frankenlab`);
/// - byte-identical parity of `registries/closure_table.md` against [`render_closure_table`].
///
/// # Errors
/// Returns an error if `registry` or any metadata document fails to parse.
pub fn check_core_closure_full(
    registry: &str,
    lock: &str,
    cores: &[String],
    ingests: &[String],
    current: u8,
    metadata: &[(String, String)],
    table_on_disk: Option<&str>,
) -> Result<CheckRun, String> {
    let mut run = check_core_closure(registry, lock, cores, current, metadata)?;
    let (targets, rows) = parse_rows(registry)?;
    let expected_table = render_closure_table(registry)?;

    // 1. Verify ingest closures (normal/build + dev), cross-closure boundaries (518/522/523), and lab isolation.
    let sums = lock_checksums(lock);
    let mut ingest_used = vec![false; rows.len()];
    let mut ingest_checked = 0usize;
    let mut ingest_ext = 0usize;
    let mut ingest_forbidden = 0usize;
    let mut lab_leaks = 0usize;
    let mut release_checked = 0usize;
    for t in &targets {
        let json = &metadata
            .iter()
            .find(|(m, _)| m == t)
            .ok_or_else(|| format!("no cargo metadata for target {t}"))?
            .1;
        let m = parse_metadata(json)?;

        // Release closure: production roots must never reach frankenlab or fconc-labtests.
        for root_name in PRODUCTION_ROOTS {
            let Some(root) = m.pkgs.iter().find(|p| p.workspace && p.name == root_name) else {
                continue;
            };
            release_checked += 1;
            for (id, _) in m.walk(&root.id, false) {
                if let Some(p) = m.pkg(&id)
                    && (p.name == LAB_ONLY || p.name == "fconc-labtests")
                {
                    lab_leaks += 1;
                    run.violations.push(violation(
                        FORBIDDEN,
                        format!("{t} Release closure of {root_name} reaches lab-only package {}", p.name),
                    ));
                }
            }
        }

        // Core crates must never reach fconc-labtests or frankenlab even in Test closure.
        for core in cores {
            let Some(root) = m.pkgs.iter().find(|p| p.workspace && &p.name == core) else { continue };
            for (id, _) in m.walk(&root.id, true) {
                if let Some(p) = m.pkg(&id)
                    && (p.name == LAB_ONLY || p.name == "fconc-labtests")
                {
                    lab_leaks += 1;
                    run.violations.push(violation(
                        FORBIDDEN,
                        format!("{t} Test closure of core crate {core} reaches lab-only package {}", p.name),
                    ));
                }
            }
        }

        // Ingest closure: every ingest crate present in the workspace.
        for ing in ingests {
            let Some(root) = m.pkgs.iter().find(|p| p.workspace && &p.name == ing) else { continue };
            for closure in CLOSURES {
                ingest_checked += 1;
                let reached = m.walk(&root.id, closure == "Test");
                let mut ext_here = 0usize;
                for (id, normal) in &reached {
                    let p = m.pkg(id).ok_or_else(|| format!("cargo metadata: node {id} has no package"))?;
                    if p.name == LAB_ONLY || p.name == "fconc-labtests" {
                        lab_leaks += 1;
                        run.violations.push(violation(
                            FORBIDDEN,
                            format!("{t} Ingest/{closure} closure of {ing} reaches lab-only package {}", p.name),
                        ));
                    }
                    if p.workspace {
                        continue;
                    }
                    ext_here += 1;
                    ingest_ext += 1;
                    let at = format!("{t} Ingest/{closure} closure of {ing}: {} {}", p.name, p.version);
                    let native = m.node(id).and_then(|node| {
                        node.edges
                            .iter()
                            .filter(|e| e.build)
                            .find_map(|e| m.pkg(&e.to).map(|b| b.name.as_str()).filter(|b| NATIVE_BUILD.contains(b)))
                    });
                    for why in [
                        never(&p.name).map(|n| format!("never admitted ({n}; INV-SUB-1)")),
                        p.links.as_ref().map(|l| format!("has a links key ({l})")),
                        native.map(|b| format!("builds native code through {b}")),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        ingest_forbidden += 1;
                        run.violations.push(violation(FORBIDDEN, format!("{at} {why}")));
                    }
                    let kind = if p.proc_macro {
                        "HostProcMacro"
                    } else if *normal {
                        "Normal"
                    } else {
                        "Build"
                    };
                    let features = m.node(id).map(|n| n.features.clone()).unwrap_or_default();
                    let checksum = sums
                        .iter()
                        .find(|(n, v, _)| *n == p.name && *v == p.version)
                        .map(|s| s.2.as_str())
                        .unwrap_or("");
                    let Some(i) = rows.iter().position(|r| {
                        r.closure == "Ingest" && r.package == p.name && r.version == p.version
                    }) else {
                        run.violations.push(violation(UNREVIEWED, format!("{at} has no reviewed Ingest row")));
                        continue;
                    };
                    ingest_used[i] = true;
                    let r = &rows[i];
                    let mut off = Vec::new();
                    if r.source != p.source {
                        off.push(format!("source {} (row {})", p.source, r.source));
                    }
                    if r.checksum != checksum {
                        off.push(format!("checksum {checksum:?} (row {:?})", r.checksum));
                    }
                    if r.kind != kind {
                        off.push(format!("kind {kind} (row {})", r.kind));
                    }
                    if r.features != features {
                        off.push(format!("features {features:?} (row {:?})", r.features));
                    }
                    if !r.targets.iter().any(|x| x == "all" || x == t) {
                        off.push(format!("target {t} (row {:?})", r.targets));
                    }
                    if !r.reachable_from.contains(ing) {
                        off.push(format!("reached from {ing} (row {:?})", r.reachable_from));
                    }
                    if r.expires.is_some_and(|e| e < current) {
                        off.push(format!("exception expired at M{}", r.expires.unwrap_or_default()));
                    }
                    if !off.is_empty() {
                        run.violations.push(violation(UNREVIEWED, format!("{at} is off its row: {}", off.join("; "))));
                    }
                }
                run.step(&format!("{t} Ingest/{closure} {ing}"), format!("{ext_here} external packages"));
            }
        }
    }
    // Remove spurious unused-row violations from check_core_closure for rows explicitly reached by Ingest,
    // and clarify message for genuinely unreached Ingest rows.
    for (r, used_in_ingest) in rows.iter().zip(&ingest_used) {
        if r.closure == "Ingest" {
            let needle = format!(
                "row {} {} {} is in no core crate's closure on any registered target",
                r.closure, r.package, r.version
            );
            if *used_in_ingest {
                run.violations.retain(|v| v.detail != needle);
            } else {
                for v in &mut run.violations {
                    if v.detail == needle {
                        v.detail = format!(
                            "row {} {} {} is in no ingest crate's closure on any registered target",
                            r.closure, r.package, r.version
                        );
                    }
                }
            }
        }
    }

    // 1b. Enforce BD-011 cross-closure boundary refusals (518, 522, 523).
    let boundaries = check_closure_boundaries(ingests, metadata)?;
    run.violations.extend(boundaries.violations);
    run.steps.extend(boundaries.steps);
    run.arith.extend(boundaries.arith);

    // 2. Verify generated closure table byte-for-byte (ADR-SUB-12 / GATE-CORE-01).
    let table_ok = match table_on_disk {
        None => {
            run.violations.push(violation(
                UNREVIEWED,
                format!("{CLOSURE_TABLE_PATH} is missing; run `cargo run -p xtask -- gen-closure-table`"),
            ));
            false
        }
        Some(actual) if actual != expected_table => {
            run.violations.push(violation(
                UNREVIEWED,
                format!(
                    "{CLOSURE_TABLE_PATH} drifted from registries/closure.toml; run `cargo run -p xtask -- gen-closure-table`"
                ),
            ));
            false
        }
        Some(_) => true,
    };
    run.step("closure-table", format!("{CLOSURE_TABLE_PATH} byte-identical={table_ok}"));
    run.arith.push((
        "ingest_release_lab".to_owned(),
        format!(
            "ingest crate-closures checked: {ingest_checked} ({ingest_ext} external, {ingest_forbidden} forbidden); release roots checked: {release_checked}; lab-only leaks: {lab_leaks}; closure table byte-identical: {table_ok}; pass rule: 0 violations and table exact"
        ),
    ));
    Ok(run)
}

// GATE-CLOSURE-01 (plan §30.5, §30.11; ADR-SUB-11; GPR A11): `check-closure`, the M0 production, test and release legs.

const UNSTABLE: (&str, &str, i32) = ("FCONC-REF-524", "UnstableFeatureInStableClosure", 8);
const SECOND_ID: (&str, &str, i32) = ("GATE-CLOSURE-01", "SecondAsupersyncIdentity", 8);

/// The production closure's roots (§30.5), where present in the workspace.
pub const PRODUCTION_ROOTS: [&str; 3] = ["fconc-cli", "fconc-sealer", "fconc-verify"];
/// Builds only in the lab closure, its own workspace (§30.5; PX-SUB-03): never in a production or test closure.
pub const LAB_ONLY: &str = "frankenlab";

/// The feature names in `registries/unstable_features.toml` (`schema_version = 1`, `features = [...]`).
///
/// # Errors
/// A line outside the TOML subset, another schema version, or no `features` array.
pub fn unstable_features(text: &str) -> Result<Vec<String>, String> {
    let doc = toml::parse(text)?;
    if !matches!(get(&doc.top, "schema_version"), Some(Value::Int(1))) {
        return Err("unstable_features.toml: schema_version must be 1".to_owned());
    }
    match get(&doc.top, "features") {
        Some(Value::Arr(a)) => Ok(a.clone()),
        _ => Err("unstable_features.toml: missing array features".to_owned()),
    }
}

/// `(major, minor, patch)` from `1.95`, `1.95.0` or `1.95.0-nightly`; a missing part reads as 0.
fn version_triple(v: &str) -> Option<(u32, u32, u32)> {
    let core = v.split(['-', '+']).next()?;
    let mut parts = core.split('.').map(str::parse::<u32>);
    let major = parts.next()?.ok()?;
    let minor = parts.next().unwrap_or(Ok(0)).ok()?;
    let patch = parts.next().unwrap_or(Ok(0)).ok()?;
    Some((major, minor, patch))
}

/// The nightly markers in one package's sources: a line that starts a crate-level feature attribute in a `.rs` file
/// under `src/`, or a `build.rs` that sets `RUSTC_BOOTSTRAP` (defensive `rerun-if-env-changed`, `env_remove`, and
/// read-only `env::var_os`/`env::var` probes in stable crates like `proc-macro2`/`anyhow`/`thiserror` do not enable
/// unstable features on a stable toolchain). Paths are relative to the package directory.
#[must_use]
pub fn nightly_markers(manifest_path: &std::path::Path) -> Vec<String> {
    let Some(dir) = manifest_path.parent() else { return vec!["no package directory".to_owned()] };
    let mut out = Vec::new();
    let attr = ["#!", "[feature("].concat();
    let src_dir = dir.join("src");
    for f in super::source_files(dir).into_iter().filter(|p| p.starts_with(&src_dir)) {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let rel = f.strip_prefix(dir).unwrap_or(&f).display().to_string();
        for (i, line) in text.lines().enumerate().filter(|(_, l)| l.trim_start().starts_with(&attr)) {
            out.push(format!("{rel}:{}: {}", i + 1, line.trim()));
        }
    }
    if let Ok(text) = std::fs::read_to_string(dir.join("build.rs"))
        && text.lines().any(|line| {
            let trimmed = line.trim();
            if trimmed.starts_with("//") || !trimmed.contains("RUSTC_BOOTSTRAP") {
                return false;
            }
            let defensive_only = trimmed.contains("rerun-if-env-changed=RUSTC_BOOTSTRAP")
                || trimmed.contains("env_remove(\"RUSTC_BOOTSTRAP\")")
                || ((trimmed.contains("var_os(\"RUSTC_BOOTSTRAP\")") || trimmed.contains("var(\"RUSTC_BOOTSTRAP\")"))
                    && !trimmed.contains("set_var")
                    && !trimmed.contains("rustc-env")
                    && !trimmed.contains(".env("));
            !defensive_only
        })
    {
        out.push("build.rs sets RUSTC_BOOTSTRAP".to_owned());
    }
    out
}

/// GATE-CLOSURE-01's M0 legs. For each `(triple, cargo metadata json)`: the production closure of the
/// [`PRODUCTION_ROOTS`] present (normal and build edges) and the test closure of every workspace member (its own dev
/// edges too). A package in either refuses 524 when it resolves a feature in `unstable` (the registry text), is
/// [`LAB_ONLY`], declares a `rust-version` past `stable` (the pinned toolchain), or has a nightly marker by `scan`,
/// which is given the package's manifest path. A production closure with two asupersync identities also fails.
///
/// # Errors
/// The registry, the toolchain version or a metadata document does not parse.
pub fn check_stable_closures(
    unstable: &str,
    stable: &str,
    metadata: &[(String, String)],
    scan: impl Fn(&str) -> Vec<String>,
) -> Result<CheckRun, String> {
    let features = unstable_features(unstable)?;
    let pinned = version_triple(stable).ok_or_else(|| format!("toolchain version {stable:?} does not parse"))?;
    let mut run = CheckRun::default();
    let mut cache: Vec<(String, Vec<String>)> = Vec::new();
    let (mut pairs, mut bad, mut most_ids) = (0, 0, 0);
    let mut roots_seen: Vec<String> = Vec::new();
    for (triple, json) in metadata {
        let md = parse_metadata(json)?;
        for (closure, test) in [("Production", false), ("Test", true)] {
            let roots: Vec<&Pkg> =
                md.pkgs.iter().filter(|p| p.workspace && (test || PRODUCTION_ROOTS.contains(&p.name.as_str()))).collect();
            let mut ids: Vec<String> = roots.iter().map(|p| p.id.clone()).collect();
            for r in &roots {
                for (id, _) in md.walk(&r.id, test) {
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
            }
            ids.sort();
            if !test {
                roots_seen = roots.iter().map(|p| p.name.clone()).collect();
            }
            let (mut here, mut asup) = (0, Vec::<String>::new());
            for id in &ids {
                let Some(p) = md.pkg(id) else { continue };
                let label = format!("{closure} closure ({triple}): {} {}", p.name, p.version);
                let mut why: Vec<String> = Vec::new();
                for f in md.node(id).map_or(&[][..], |n| n.features.as_slice()).iter().filter(|f| features.contains(*f)) {
                    why.push(format!("resolves unstable feature {f}"));
                }
                if p.name == LAB_ONLY {
                    why.push("frankenlab builds only in the lab closure, its own workspace".to_owned());
                }
                if let Some(rv) = &p.rust_version
                    && version_triple(rv).is_some_and(|v| v > pinned)
                {
                    why.push(format!("declares rust-version {rv}, past the pinned stable {stable}"));
                }
                let markers = match cache.iter().find(|(m, _)| *m == p.manifest_path) {
                    Some((_, found)) => found.clone(),
                    None => {
                        let found = scan(&p.manifest_path);
                        cache.push((p.manifest_path.clone(), found.clone()));
                        found
                    }
                };
                why.extend(markers.into_iter().map(|m| format!("nightly marker {m}")));
                if !why.is_empty() {
                    here += 1;
                }
                for w in why {
                    run.violations.push(violation(UNSTABLE, format!("{label} {w}")));
                }
                if p.name == "asupersync" && !asup.contains(&format!("{} {}", p.version, p.source)) {
                    asup.push(format!("{} {}", p.version, p.source));
                }
            }
            if !test && asup.len() > 1 {
                run.violations.push(violation(
                    SECOND_ID,
                    format!("Production closure ({triple}) holds {} asupersync identities: {}", asup.len(), asup.join("; ")),
                ));
            }
            most_ids = most_ids.max(asup.len());
            pairs += ids.len();
            bad += here;
            run.step(&format!("{closure} {triple}"), format!("{} packages from {} roots; {here} unstable", ids.len(), roots.len()));
        }
    }
    let roots = if roots_seen.is_empty() { "none present".to_owned() } else { roots_seen.join(", ") };
    run.arith.push((
        "unstable".to_owned(),
        format!(
            "{} targets x 2 closures (production roots: {roots}; test: every workspace member with its dev edges); {pairs} package-closure pairs, {bad} unstable; pass rule: 0",
            metadata.len()
        ),
    ));
    run.arith.push((
        "rule".to_owned(),
        format!(
            "unstable = a resolved feature in registries/unstable_features.toml ({}), frankenlab, a rust-version past {stable}, or a crate-level feature attribute or RUSTC_BOOTSTRAP in a reached package's sources; asupersync identities in a production closure: at most {most_ids} (pass rule: at most 1)",
            features.join(", ")
        ),
    ));
    run.arith.push((
        "not built".to_owned(),
        "the lab closure (frankenlab trace replay) is not checked; production and test row equality is GATE-CORE-01's for core crates only; feature attributes behind cfg_attr are not evaluated".to_owned(),
    ));
    Ok(run)
}

const RELEASE: (&str, &str, i32) = ("GATE-CLOSURE-01", "ReleaseBuildsOtherClosure", 8);
/// What a release builds. `tools/release.py plan` compares this file with `dsr`'s own dry run.
pub const RELEASE_PLAN: &str = "release/dsr/plan.json";
/// The only environment a release build may set: nothing here can choose another toolchain, feature or source.
const RELEASE_ENV: [&str; 3] = ["CARGO_BUILD_TARGET", "CARGO_INCREMENTAL", "MACOSX_DEPLOYMENT_TARGET"];

/// The programs a release command builds, if it is `cargo build --locked --release`, `--bin` and `--target triple`.
fn release_bins(command: &str, triple: &str) -> Result<Vec<String>, String> {
    let mut words = command.split_whitespace();
    if (words.next(), words.next()) != (Some("cargo"), Some("build")) {
        return Err("does not start with cargo build".to_owned());
    }
    let (mut bins, mut said) = (Vec::new(), Vec::new());
    while let Some(word) = words.next() {
        match word {
            "--locked" | "--release" => said.push(word),
            "--bin" => bins.push(words.next().unwrap_or_default().to_owned()),
            "--target" => {
                let to = words.next().unwrap_or_default();
                if to != triple {
                    return Err(format!("{to} is another target"));
                }
                said.push(word);
            }
            other => return Err(format!("{other} is not part of a production build")),
        }
    }
    match ["--locked", "--release", "--target"].iter().find(|w| !said.contains(*w)) {
        Some(missing) => Err(format!("does not say {missing}")),
        None => Ok(bins),
    }
}

/// GATE-CLOSURE-01's release leg, added to the `run` of [`check_stable_closures`] over the same `metadata`. The plan
/// (the text of [`RELEASE_PLAN`]) must build every checked target once and no other, with a command that builds only
/// programs of [`PRODUCTION_ROOTS`] and adds nothing. Then a release resolves only what the production closure of the
/// same commit resolves, and that closure is already checked.
///
/// # Errors
/// The plan or a metadata document does not parse, or a target lacks its triple or command.
pub fn add_release_closure(run: &mut CheckRun, plan: &str, metadata: &[(String, String)]) -> Result<(), String> {
    let plan = Json::parse(plan).map_err(|e| format!("{RELEASE_PLAN}: {e}"))?;
    let ships: Vec<&str> = ja(&plan, "binaries").iter().filter_map(|b| if let Json::Str(s) = b { Some(s.as_str()) } else { None }).collect();
    let mut wrong: Vec<String> = Vec::new();
    let mut released: Vec<&str> = Vec::new();
    for target in ja(&plan, "targets") {
        let triple = js(target, "target_triple").ok_or_else(|| format!("{RELEASE_PLAN}: a target without target_triple"))?;
        let command = js(target, "build_cmd").ok_or_else(|| format!("{RELEASE_PLAN}: {triple} has no build_cmd"))?;
        if released.contains(&triple) {
            wrong.push(format!("{triple}: released twice"));
            continue;
        }
        released.push(triple);
        let Some((_, json)) = metadata.iter().find(|(t, _)| t == triple) else {
            wrong.push(format!("{triple}: no closure of this target is checked"));
            continue;
        };
        let md = parse_metadata(json)?;
        let of_a_root = |bin: &str| md.pkgs.iter().any(|p| p.workspace && PRODUCTION_ROOTS.contains(&p.name.as_str()) && p.bins.iter().any(|b| b == bin));
        match release_bins(command, triple) {
            Err(why) => wrong.push(format!("{triple}: {why}")),
            Ok(bins) => match bins.iter().find(|b| !of_a_root(b)) {
                Some(bin) => wrong.push(format!("{triple}: {bin} is not a program of a production root")),
                None if bins != ships => wrong.push(format!("{triple}: builds {}, the plan ships {}", bins.join(", "), ships.join(", "))),
                None => {}
            },
        }
        if let Some(Json::Obj(env)) = target.get("env") {
            for (name, value) in env {
                if !RELEASE_ENV.contains(&name.as_str()) {
                    wrong.push(format!("{triple}: sets {name}"));
                } else if name == "CARGO_BUILD_TARGET" && !matches!(value, Json::Str(v) if v == triple) {
                    wrong.push(format!("{triple}: sets {name} to another target"));
                }
            }
        }
    }
    for (triple, _) in metadata.iter().filter(|(t, _)| !released.contains(&t.as_str())) {
        wrong.push(format!("{triple}: checked, but no release builds it"));
    }
    let both = metadata.iter().filter(|(t, _)| released.contains(&t.as_str())).count();
    run.step("Release", format!("{} targets in {RELEASE_PLAN}; {} differ from the production closure", released.len(), wrong.len()));
    run.arith.push((
        "release".to_owned(),
        format!(
            "{both} of {} checked targets are released, each with {}; {} ways to differ from the production closure; pass rule: 0",
            metadata.len(),
            ships.join(", "),
            wrong.len()
        ),
    ));
    run.violations.extend(wrong.into_iter().map(|w| violation(RELEASE, format!("Release closure ({RELEASE_PLAN}): {w}"))));
    Ok(())
}
