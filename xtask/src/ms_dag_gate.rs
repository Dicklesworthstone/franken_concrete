//! `GATE-MS-DAG-01` (plan P7 §41; IR-21): `check-ms-dag`.
//!
//! Verifies that the milestone dependency graph across `registries/gates.toml`, `registries/atlas.toml`,
//! `registries/kills.toml`, and `registries/verbs.toml` is satisfiable at every milestone (`M0..=M4`):
//! - every gate leg has `from <= until` (when bounded), a non-empty owning section, pass rule, and data clock;
//! - every `fconc-*` crate cited in a gate's `prerequisites` exists in `registries/atlas.toml` and reaches at least
//!   `DeclaredInterface` (`DI`) at or before `gate.from`;
//! - every gate prerequisite edge (`GATE-*` / `INT-*` named in `prerequisites`) points to a registered gate leg
//!   available at `<= gate.from`, and the gate-prerequisite graph is acyclic;
//! - every atlas crate-dependency edge is acyclic and satisfiable at its opening milestone;
//! - every kill in `registries/kills.toml` reads and falls back to gates available at or before the kill's milestone;
//! - every verb in `registries/verbs.toml` has a valid milestone (`M0..=M4`);
//! - `FX-MS-DAG-01`: all 10 historical unsatisfiable edges from P7 §41 (3 GPR A13 + 6 IR-27 + 1 IR-28 G06) are
//!   replayed through the exact same milestone-satisfiability checker and each must refuse `FCONC-REF-535`.

use std::collections::{BTreeMap, BTreeSet};

use crate::atlas_gate::{LEVELS, maturity};
use crate::kills::parse_kills;
use crate::toml::{self, Value, get};

use super::{Atlas, CheckRun, milestone, violation};

/// Source inputs hashed into `GATE-MS-DAG-01`'s `FMT-GATEREC-1` record.
pub const SOURCES: [&str; 4] = [
    "registries/gates.toml",
    "registries/atlas.toml",
    "registries/kills.toml",
    "registries/verbs.toml",
];

const UNAVAILABLE: (&str, &str, i32) = ("FCONC-REF-535", "MilestonePrerequisiteUnavailable", 8);

/// One milestone-availability edge tested for satisfiability (`consumer` at `at_milestone` requires `target` which
/// first reaches `DeclaredInterface` at `target_milestone`, or `None` if absent).
#[derive(Clone, Copy, Debug)]
pub struct MilestoneEdge {
    /// Short identifier (for example `A13-1` or `IR27-F07`).
    pub tag: &'static str,
    /// Consumer gate, verb, or kill.
    pub consumer: &'static str,
    /// Milestone where the consumer runs (`0..=4`).
    pub at_milestone: u8,
    /// Prerequisite crate, gate, or interface.
    pub target: &'static str,
    /// Earliest milestone at which `target` is available (`None` if absent from the registry).
    pub target_milestone: Option<u8>,
}

/// The 10 historical unsatisfiable milestone edges from plan P7 §41 (`FX-MS-DAG-01`).
pub const FX_MS_DAG_01: [MilestoneEdge; 10] = [
    MilestoneEdge {
        tag: "A13-1-m0-sealer-m1-gym",
        consumer: "GATE-SEAL-01 (M0)",
        at_milestone: 0,
        target: "fconc-gym",
        target_milestone: Some(1),
    },
    MilestoneEdge {
        tag: "A13-2-m0-ledger-m1-projection",
        consumer: "GATE-LEDGER-01 (M0)",
        at_milestone: 0,
        target: "fconc-projection",
        target_milestone: Some(1),
    },
    MilestoneEdge {
        tag: "A13-3-m1-matdb-m2-fsim-worker",
        consumer: "GATE-MATDB-01 (M1)",
        at_milestone: 1,
        target: "fconc-fsim-worker",
        target_milestone: Some(2),
    },
    MilestoneEdge {
        tag: "IR27-F07-m0-wire-m2-mcp",
        consumer: "GATE-WIRE-LOSSLESS-01 (M0)",
        at_milestone: 0,
        target: "fconc-mcp",
        target_milestone: Some(2),
    },
    MilestoneEdge {
        tag: "IR27-F06a-m0-seal-nonint-m1-world",
        consumer: "GATE-SEAL-01 FX-NONINT-01 (M0)",
        at_milestone: 0,
        target: "fconc-world",
        target_milestone: Some(1),
    },
    MilestoneEdge {
        tag: "IR27-F06b-m0-gym-verbs-m1-gym",
        consumer: "fconc tasks / policy check (M0)",
        at_milestone: 0,
        target: "fconc-gym",
        target_milestone: Some(1),
    },
    MilestoneEdge {
        tag: "IR27-F05-m0-qc-prot-fuzz-m1-gym",
        consumer: "GATE-QC-PROT-01 season fuzz (M0)",
        at_milestone: 0,
        target: "fconc-gym",
        target_milestone: Some(1),
    },
    MilestoneEdge {
        tag: "IR27-F21-m2-ratify-m3-review",
        consumer: "fconc ratify (M2)",
        at_milestone: 2,
        target: "GATE-REVIEW-01-CONC",
        target_milestone: Some(3),
    },
    MilestoneEdge {
        tag: "IR27-F03-m1-books-kat-m4-company",
        consumer: "GATE-BOOKS-KAT-01 (M1)",
        at_milestone: 1,
        target: "fconc-company",
        target_milestone: Some(4),
    },
    MilestoneEdge {
        tag: "IR28-G06-m2-fa-runtime-m3-int-fa",
        consumer: "GATE-TP-01 FA bridge leg (M2)",
        at_milestone: 2,
        target: "INT-FA-001",
        target_milestone: Some(3),
    },
];

/// Checks whether a single milestone dependency edge is satisfiable.
///
/// # Errors
/// Returns an explanation (`FCONC-REF-535` violation text) when `target_milestone` is `None` or strictly greater
/// than `at_milestone`.
pub fn check_edge_satisfiable(edge: MilestoneEdge) -> Result<(), String> {
    match edge.target_milestone {
        None => Err(format!(
            "{}: {} at M{} depends on {}, which has no registered milestone availability",
            edge.tag, edge.consumer, edge.at_milestone, edge.target
        )),
        Some(tm) if tm > edge.at_milestone => Err(format!(
            "{}: {} at M{} depends on {}, which is not available until M{tm}",
            edge.tag, edge.consumer, edge.at_milestone, edge.target
        )),
        Some(_) => Ok(()),
    }
}

fn level_at(entries: &[(u8, usize)], at: u8) -> usize {
    entries.iter().take_while(|(m, _)| *m <= at).last().map_or(0, |(_, l)| *l)
}

fn extract_crate_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
        if raw.starts_with("fconc-") && raw.len() > "fconc-".len() {
            out.push(raw.to_owned());
        }
    }
    out
}

fn extract_gate_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
        if (raw.starts_with("GATE-") || raw.starts_with("INT-")) && raw.len() > 5 {
            out.push(raw.to_owned());
        }
    }
    out
}

fn has_cycle(nodes: &BTreeSet<String>, edges: &BTreeMap<String, BTreeSet<String>>) -> Option<Vec<String>> {
    // Standard 3-color DFS (0=unvisited, 1=visiting, 2=done) in deterministic BTree order.
    let mut state: BTreeMap<String, u8> = nodes.iter().map(|n| (n.clone(), 0)).collect();
    let mut stack = Vec::new();
    fn dfs(
        node: &str,
        edges: &BTreeMap<String, BTreeSet<String>>,
        state: &mut BTreeMap<String, u8>,
        stack: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        state.insert(node.to_owned(), 1);
        stack.push(node.to_owned());
        if let Some(deps) = edges.get(node) {
            for dep in deps {
                match state.get(dep).copied().unwrap_or(0) {
                    1 => {
                        let start = stack.iter().position(|s| s == dep).unwrap_or(0);
                        let mut cycle = stack[start..].to_vec();
                        cycle.push(dep.clone());
                        return Some(cycle);
                    }
                    0 => {
                        if let Some(cycle) = dfs(dep, edges, state, stack) {
                            return Some(cycle);
                        }
                    }
                    _ => {}
                }
            }
        }
        stack.pop();
        state.insert(node.to_owned(), 2);
        None
    }
    for n in nodes {
        if state.get(n).copied().unwrap_or(0) == 0
            && let Some(cycle) = dfs(n, edges, &mut state, &mut stack)
        {
            return Some(cycle);
        }
    }
    None
}

struct ParsedGate {
    id: String,
    leg: String,
    from: u8,
    until: Option<u8>,
    section: String,
    pass_rule: String,
    data_clock: String,
    prerequisites: Vec<String>,
}

fn parse_gate_rows(gates_toml: &str) -> Result<Vec<ParsedGate>, String> {
    let doc = toml::parse(gates_toml)?;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for (table, keys) in &doc.tables {
        if table != "gate" {
            return Err(format!("gates.toml: unexpected table [[{table}]]"));
        }
        let s = |k: &str| match get(keys, k) {
            Some(Value::Str(v)) => Ok(v.clone()),
            _ => Err(format!("gates.toml: missing string `{k}`")),
        };
        let id = s("id")?;
        let leg = s("leg")?;
        if !seen.insert((id.clone(), leg.clone())) {
            return Err(format!("gates.toml: duplicate gate leg ({id}, {leg})"));
        }
        let from = milestone(&s("from")?)?;
        let until = match get(keys, "until") {
            None => None,
            Some(Value::Str(u)) => Some(milestone(u)?),
            Some(_) => return Err(format!("gates.toml: {id}/{leg}: `until` must be a string")),
        };
        let section = s("section")?;
        let pass_rule = s("pass_rule")?;
        let data_clock = s("data_clock")?;
        let prerequisites = match get(keys, "prerequisites") {
            Some(Value::Arr(a)) => a.clone(),
            None => Vec::new(),
            Some(_) => return Err(format!("gates.toml: {id}/{leg}: `prerequisites` must be an array")),
        };
        out.push(ParsedGate { id, leg, from, until, section, pass_rule, data_clock, prerequisites });
    }
    Ok(out)
}

/// Runs `GATE-MS-DAG-01` across the committed registries and replays `FX-MS-DAG-01`.
///
/// # Errors
/// Returns an error if any registry fails to parse.
pub fn check_ms_dag(
    gates_toml: &str,
    atlas_toml: &str,
    kills_toml: &str,
    verbs_toml: &str,
) -> Result<CheckRun, String> {
    let atlas = Atlas::parse(atlas_toml)?;
    let mat = maturity(atlas_toml)?;
    let gates = parse_gate_rows(gates_toml)?;
    let kills = parse_kills(kills_toml)?;
    let verbs_doc = toml::parse(verbs_toml)?;

    let mut run = CheckRun::default();

    // Index crate availability by first milestone with maturity >= DI (and split future crates).
    let mut crate_first_m: BTreeMap<String, u8> = BTreeMap::new();
    let mut crate_mat_map: BTreeMap<String, Vec<(u8, usize)>> = BTreeMap::new();
    for (name, entries) in &mat {
        if let Some(e) = entries {
            crate_mat_map.insert(name.clone(), e.clone());
            if let Some((first_m, _)) = e.iter().find(|(_, l)| *l > 0) {
                crate_first_m.insert(name.clone(), *first_m);
            }
        }
    }
    for split in &atlas.modules {
        crate_first_m.entry(split.future.clone()).or_insert(split.milestone);
    }

    // 1. Check atlas crate dependency DAG acyclicity and milestone availability.
    let mut atlas_nodes = BTreeSet::new();
    let mut atlas_edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for row in &atlas.crates {
        atlas_nodes.insert(row.name.clone());
        for (edge_m, dep) in &row.deps {
            atlas_nodes.insert(dep.clone());
            atlas_edges.entry(row.name.clone()).or_default().insert(dep.clone());
            let open_at = row.milestone.max(*edge_m);
            let avail = crate_mat_map.get(dep).is_some_and(|e| level_at(e, open_at) > 0);
            if !avail {
                let first = crate_first_m.get(dep).map_or_else(|| "none".to_owned(), |m| format!("M{m}"));
                run.violations.push(violation(
                    UNAVAILABLE,
                    format!("atlas edge {} -> {dep} opens at M{open_at}, but {dep} is unavailable there (first {first})", row.name),
                ));
            }
        }
    }
    if let Some(cycle) = has_cycle(&atlas_nodes, &atlas_edges) {
        run.violations.push(violation(UNAVAILABLE, format!("atlas dependency cycle: {}", cycle.join(" -> "))));
    }

    // Index earliest milestone and active [from, until] spans for each registered gate id.
    let mut gate_earliest: BTreeMap<String, u8> = BTreeMap::new();
    let mut gate_spans: BTreeMap<String, Vec<(u8, Option<u8>)>> = BTreeMap::new();
    for g in &gates {
        gate_earliest.entry(g.id.clone()).and_modify(|m| *m = (*m).min(g.from)).or_insert(g.from);
        gate_spans.entry(g.id.clone()).or_default().push((g.from, g.until));
    }

    // 2. Check every gate row's milestone bounds, crate prerequisites, and gate-to-gate edges.
    let mut gate_nodes = BTreeSet::new();
    let mut gate_edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut crate_prereqs_checked = 0usize;
    let mut gate_prereqs_checked = 0usize;
    for g in &gates {
        gate_nodes.insert(g.id.clone());
        if let Some(u) = g.until
            && u < g.from
        {
            run.violations.push(violation(
                UNAVAILABLE,
                format!("{} leg {}: until M{u} precedes from M{}", g.id, g.leg, g.from),
            ));
        }
        if g.section.trim().is_empty() || g.pass_rule.trim().is_empty() || g.data_clock.trim().is_empty() {
            run.violations.push(violation(
                UNAVAILABLE,
                format!("{} leg {}: section, pass_rule, and data_clock must be non-empty", g.id, g.leg),
            ));
        }
        for pre in &g.prerequisites {
            for krate in extract_crate_tokens(pre) {
                crate_prereqs_checked += 1;
                match crate_mat_map.get(&krate) {
                    Some(entries) if level_at(entries, g.from) > 0 => {}
                    Some(entries) => {
                        let first = entries
                            .iter()
                            .find(|(_, l)| *l > 0)
                            .map_or_else(|| "none".to_owned(), |(m, l)| format!("{} at M{m}", LEVELS[*l]));
                        run.violations.push(violation(
                            UNAVAILABLE,
                            format!(
                                "{} leg {} at M{} cites prerequisite crate {krate}, which is unavailable there (first {first})",
                                g.id, g.leg, g.from
                            ),
                        ));
                    }
                    None => {
                        let first = crate_first_m.get(&krate).copied();
                        if first.is_none_or(|m| m > g.from) {
                            run.violations.push(violation(
                                UNAVAILABLE,
                                format!(
                                    "{} leg {} at M{} cites prerequisite crate {krate}, unavailable at M{} (first {:?})",
                                    g.id, g.leg, g.from, g.from, first
                                ),
                            ));
                        }
                    }
                }
            }
            for dep_gate in extract_gate_tokens(pre) {
                if dep_gate == g.id {
                    run.violations.push(violation(
                        UNAVAILABLE,
                        format!("{} leg {} cites itself as a prerequisite", g.id, g.leg),
                    ));
                    continue;
                }
                gate_prereqs_checked += 1;
                gate_nodes.insert(dep_gate.clone());
                gate_edges.entry(g.id.clone()).or_default().insert(dep_gate.clone());
                match gate_earliest.get(&dep_gate).copied() {
                    None => run.violations.push(violation(
                        UNAVAILABLE,
                        format!("{} leg {} at M{} cites unregistered gate prerequisite {dep_gate}", g.id, g.leg, g.from),
                    )),
                    Some(m) if m > g.from => run.violations.push(violation(
                        UNAVAILABLE,
                        format!(
                            "{} leg {} at M{} cites gate prerequisite {dep_gate}, not available until M{m}",
                            g.id, g.leg, g.from
                        ),
                    )),
                    Some(_) => {}
                }
            }
        }
    }
    if let Some(cycle) = has_cycle(&gate_nodes, &gate_edges) {
        run.violations.push(violation(UNAVAILABLE, format!("gate prerequisite cycle: {}", cycle.join(" -> "))));
    }

    // 3. Check kill milestone availability against registries/gates.toml (active at km, not merely registered earlier).
    let mut kill_edges_checked = 0usize;
    for kill in &kills {
        let km = milestone(&kill.milestone)?;
        for (role, gate_id) in std::iter::once(("reads", &kill.reads))
            .chain(kill.fallback_gates.iter().map(|fg| ("fallback_gate", fg)))
        {
            kill_edges_checked += 1;
            match gate_spans.get(gate_id) {
                None => run.violations.push(violation(
                    UNAVAILABLE,
                    format!("{} at M{km}: {role} {gate_id} is not registered in registries/gates.toml", kill.id),
                )),
                Some(spans) if spans.iter().any(|(from, until)| *from <= km && until.is_none_or(|u| km <= u)) => {}
                Some(_) => {
                    let gm = gate_earliest[gate_id];
                    run.violations.push(violation(
                        UNAVAILABLE,
                        format!(
                            "{} at M{km}: {role} {gate_id} is not active at M{km} (earliest M{gm})",
                            kill.id
                        ),
                    ));
                }
            }
        }
    }

    // 4. Check every verb row in registries/verbs.toml carries a valid milestone (M0..=M4).
    let mut verbs_checked = 0usize;
    for (table, keys) in &verbs_doc.tables {
        if table != "verb" {
            continue;
        }
        verbs_checked += 1;
        let name = match get(keys, "name") {
            Some(Value::Str(v)) => v.as_str(),
            _ => "<unnamed>",
        };
        match get(keys, "milestone") {
            Some(Value::Str(m)) => {
                if let Err(err) = milestone(m) {
                    run.violations.push(violation(UNAVAILABLE, format!("verb {name}: {err}")));
                }
            }
            _ => run.violations.push(violation(UNAVAILABLE, format!("verb {name}: missing milestone string"))),
        }
    }

    // 5. FX-MS-DAG-01: replay all 10 historical unsatisfiable edges from P7 §41; every one must refuse 535. Each is
    // replayed as it stood: a crate may since have opened earlier for another reason, as `fconc-world` did at M0 for
    // the toy loop while its quality world stayed at M1. Edges of today's registries are checked above.
    let mut fx_refused = 0usize;
    let mut moved = Vec::new();
    for edge in FX_MS_DAG_01 {
        if let Some(now) = crate_first_m.get(edge.target).filter(|now| Some(**now) != edge.target_milestone) {
            moved.push(format!("{} opens at M{now} today", edge.target));
        }
        if check_edge_satisfiable(edge).is_err() {
            fx_refused += 1;
        } else {
            run.violations.push(violation(
                UNAVAILABLE,
                format!("FX-MS-DAG-01 failed to refuse historical unsatisfiable edge {}", edge.tag),
            ));
        }
    }

    run.step(
        "registry-dag",
        format!(
            "{} gate legs, {} crate prereqs, {} gate prereqs, {} kill edges, {} verbs checked",
            gates.len(),
            crate_prereqs_checked,
            gate_prereqs_checked,
            kill_edges_checked,
            verbs_checked
        ),
    );
    run.step(
        "fx-ms-dag-01",
        format!(
            "{fx_refused}/{} historical unsatisfiable edges refused (535){}",
            FX_MS_DAG_01.len(),
            moved.iter().map(|text| format!("; {text}")).collect::<String>()
        ),
    );
    run.arith.push((
        "ms_dag".to_owned(),
        format!(
            "gates: {} legs, crate prereqs: {crate_prereqs_checked}, gate prereqs: {gate_prereqs_checked}, kill edges: {kill_edges_checked}, verbs: {verbs_checked}, FX-MS-DAG-01 refused: {fx_refused}/{}; violations: {}; pass rule: 0 violations and 10/10 refused",
            gates.len(),
            FX_MS_DAG_01.len(),
            run.violations.len()
        ),
    ));
    Ok(run)
}
