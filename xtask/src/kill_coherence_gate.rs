//! `GATE-KILL-COHERENCE-01` (plan P6 §36.4, IR-21, IR-28 G01/G09): `check-kill-coherence`.
//!
//! Evaluates `registries/kills.toml` and `registries/gates.toml` across milestones `M0..=M4` (`FX-KILL-COHERENCE-01`):
//! - every `[[kill]]` row parses strictly (never `InsufficientEvidence` as class; valid IR-21 class; registered bound
//!   when `NoMaterialBenefitAtPrecision`; complete §36.4 columns; non-empty `fallback_gates`);
//! - every kill's `reads` gate and `fallback_gates` exist in `registries/gates.toml` at or before the kill's milestone;
//! - no integrity, conservation, known-answer, seal, or registry gate is marked `ie_allowed = true` (§36.2 rule 8);
//! - firing every non-`ie_only` kill in turn leaves a coherent residual product (every fallback gate active and
//!   unquarantined; non-fallback-reused failure classes never have circular `fallback_gates` containing `reads`);
//! - setting every `ie_only` kill record in turn fires nothing, quarantines nothing outside its refused claim, and
//!   keeps its integrity `reads` gate non-`ie_allowed` and fallback gates active;
//! - setting every `ie_allowed = true` gate in turn to `InsufficientEvidence` requires a non-"none" fallback and
//!   never allows an integrity gate to exit via IE.

use std::collections::{BTreeMap, BTreeSet};

use crate::kills::{Kill, parse_kills};
use crate::toml::{self, Value, get};

use super::{CheckRun, milestone, violation};

/// Source inputs hashed into `GATE-KILL-COHERENCE-01`'s `FMT-GATEREC-1` record.
pub const SOURCES: [&str; 2] = ["registries/kills.toml", "registries/gates.toml"];

const COHERENCE: (&str, &str, i32) = ("GATE-KILL-COHERENCE-01", "KillCoherenceViolation", 8);

/// Integrity, conservation, known-answer, seal, accounting, and specification gate prefixes that may NEVER exit with
/// `InsufficientEvidence` (§36.2 rule 8, §41, IR-28 G01).
const NEVER_IE_PREFIXES: [&str; 57] = [
    "GATE-SCOPE-",
    "GATE-CONTRACT-",
    "GATE-REF-",
    "GATE-LIFT-",
    "GATE-UNIT-",
    "GATE-MAIN-STABLE-",
    "GATE-CORE-",
    "GATE-CLOSURE-",
    "GATE-CONS-",
    "GATE-LEDGER-",
    "GATE-CRASH-",
    "GATE-CLAIM-",
    "GATE-FLAGS-",
    "GATE-STACK-",
    "GATE-CONF-LATTICE-",
    "GATE-OT-",
    "GATE-DATA-01",
    "GATE-DATA-AVAIL-",
    "GATE-SEAL-",
    "GATE-ENV-",
    "GATE-WIRE-LOSSLESS-",
    "GATE-SPEC-EXEC-",
    "GATE-MS-DAG-",
    "GATE-KILL-COHERENCE-",
    "GATE-ATLAS-DAG-",
    "GATE-FA-",
    "GATE-PROV-",
    "GATE-REL-DSR-",
    "GATE-QTY-EXACT-",
    "GATE-TZ-",
    "GATE-TICKET-LIMIT-",
    "GATE-FQ-",
    "GATE-SUITE-CONF-",
    "GATE-CAPSULE-",
    "GATE-QUAL-FCR-",
    "GATE-QUAL-CRIT-",
    "GATE-QC-LB-",
    "GATE-QC-PROT-",
    "GATE-QC-RECOMP-",
    "GATE-KILN-SPECIES-",
    "GATE-ANCHOR-",
    "GATE-FCST-01",
    "GATE-FCST-SIZE-",
    "GATE-POST-",
    "GATE-ECON-",
    "GATE-SCORE-",
    "GATE-REG-05",
    "GATE-REG-06",
    "GATE-UU-",
    "GATE-DETERM-",
    "GATE-ID-CONF-",
    "GATE-TWIN-CAPM-",
    "GATE-TWIN-IDENT-",
    "GATE-NUMPROF-",
    "GATE-MAT-BAL-",
    "GATE-SUB-DRIFT-",
    "GATE-DOC-",
];

fn is_integrity_gate(gate_id: &str) -> bool {
    gate_id.starts_with("INT-") || NEVER_IE_PREFIXES.iter().any(|p| gate_id.starts_with(p))
}

struct GateMeta {
    id: String,
    leg: String,
    from: u8,
    until: Option<u8>,
    ie_allowed: bool,
    fallback: String,
    pass_rule: String,
}

impl GateMeta {
    fn in_force(&self, m: u8) -> bool {
        self.from <= m && self.until.is_none_or(|u| m <= u)
    }
}

fn parse_gate_meta(gates_toml: &str) -> Result<Vec<GateMeta>, String> {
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
            Some(_) => return Err(format!("gates.toml: {id}/{leg}: `until` must be string")),
        };
        let ie_allowed = match get(keys, "ie_allowed") {
            Some(Value::Bool(b)) => *b,
            _ => return Err(format!("gates.toml: {id}/{leg}: `ie_allowed` must be bool")),
        };
        let fallback = s("fallback")?;
        let pass_rule = s("pass_rule")?;
        out.push(GateMeta { id, leg, from, until, ie_allowed, fallback, pass_rule });
    }
    Ok(out)
}

fn gate_active_at(gates: &[GateMeta], id: &str, m: u8) -> bool {
    gates.iter().any(|g| g.id == id && g.in_force(m))
}

fn is_reduced_mode_same_gate_kill(kill: &Kill) -> bool {
    // Only explicitly named reduced-scope same-gate fallbacks (KILL-UNIT-1 runtime-only basis checks;
    // KILL-CORE reviewed-plus-exception rows) may name `reads` in `fallback_gates`. All other kills —
    // including precision kills like KILL-FCST-1 — must name an independent fallback gate.
    matches!(kill.id.as_str(), "KILL-UNIT-1" | "KILL-CORE")
}

/// Runs `GATE-KILL-COHERENCE-01` (`FX-KILL-COHERENCE-01`) over `registries/kills.toml` and `registries/gates.toml`.
///
/// # Errors
/// Returns an error if `kills.toml` or `gates.toml` fails strict parsing.
pub fn check_kill_coherence(kills_toml: &str, gates_toml: &str) -> Result<CheckRun, String> {
    let kills = parse_kills(kills_toml)?;
    let gates = parse_gate_meta(gates_toml)?;
    let mut run = CheckRun::default();

    if kills.is_empty() {
        run.violations.push(violation(COHERENCE, "registries/kills.toml defines zero kills".to_owned()));
        return Ok(run);
    }

    let mut gates_by_id: BTreeMap<String, Vec<&GateMeta>> = BTreeMap::new();
    for g in &gates {
        gates_by_id.entry(g.id.clone()).or_default().push(g);
    }

    // 1. Validate every gate's ie_allowed policy against §36.2 rule 8 and simulate every ie_allowed gate set to IE.
    let mut ie_gates_simulated = 0usize;
    for g in &gates {
        if g.ie_allowed {
            ie_gates_simulated += 1;
            if is_integrity_gate(&g.id) {
                run.violations.push(violation(
                    COHERENCE,
                    format!(
                        "{} leg {}: integrity/conservation/registry gate must never set ie_allowed = true (§36.2 rule 8)",
                        g.id, g.leg
                    ),
                ));
            }
            if g.fallback.trim().is_empty() || g.fallback.trim().eq_ignore_ascii_case("none") {
                run.violations.push(violation(
                    COHERENCE,
                    format!(
                        "{} leg {}: ie_allowed = true gate must name a shippable fallback (got {:?})",
                        g.id, g.leg, g.fallback
                    ),
                ));
            }
            if g.pass_rule.trim().is_empty() {
                run.violations.push(violation(
                    COHERENCE,
                    format!("{} leg {}: ie_allowed = true gate needs a registered design in pass_rule", g.id, g.leg),
                ));
            }
        }
    }

    // 2. Simulate firing every non-ie_only kill and setting every ie_only kill record across its active milestones.
    let mut fired_kills_simulated = 0usize;
    let mut ie_only_records_simulated = 0usize;
    for kill in &kills {
        let km = milestone(&kill.milestone)?;
        for (field, val) in [
            ("section", kill.section.as_str()),
            ("trigger", kill.trigger.as_str()),
            ("quarantine", kill.quarantine.as_str()),
            ("fallback", kill.fallback.as_str()),
            ("residual_exit", kill.residual_exit.as_str()),
            ("reentry", kill.reentry.as_str()),
        ] {
            if val.trim().is_empty() {
                run.violations.push(violation(COHERENCE, format!("{}: §36.4 field `{field}` is empty", kill.id)));
            }
        }

        if !gate_active_at(&gates, &kill.reads, km) {
            run.violations.push(violation(
                COHERENCE,
                format!("{}: reads gate {} is not active in registries/gates.toml at M{km}", kill.id, kill.reads),
            ));
        }

        // Check every fallback gate is registered and active at every milestone in km..=4 where `reads` is active.
        let mut fallback_ok = true;
        let active_milestones: Vec<u8> = (km..=4).filter(|&m| gate_active_at(&gates, &kill.reads, m)).collect();
        let check_milestones: Vec<u8> = if active_milestones.is_empty() { vec![km] } else { active_milestones };
        for fg in &kill.fallback_gates {
            for &m in &check_milestones {
                if !gate_active_at(&gates, fg, m) {
                    fallback_ok = false;
                    run.violations.push(violation(
                        COHERENCE,
                        format!("{}: fallback gate {fg} is not active in registries/gates.toml at M{m}", kill.id),
                    ));
                }
            }
        }

        if kill.fallback.trim().eq_ignore_ascii_case("none") {
            run.violations.push(violation(
                COHERENCE,
                format!("{}: kill must name a shippable fallback, never \"none\"", kill.id),
            ));
        }

        if kill.ie_only {
            ie_only_records_simulated += 1;
            // IR-28 G01 / §36.2 rule 8: a kill-only IE record never stands in for an ie_allowed gate verdict,
            // fires no kill, quarantines nothing, and keeps its fallback gates active.
            if gates_by_id
                .get(&kill.reads)
                .is_some_and(|legs| legs.iter().any(|l| l.in_force(km) && l.ie_allowed))
            {
                run.violations.push(violation(
                    COHERENCE,
                    format!(
                        "{}: ie_only kill record must not duplicate an ie_allowed gate ({})",
                        kill.id, kill.reads
                    ),
                ));
            }
            run.step(
                &kill.id,
                format!("ie_only IE record simulated at M{km}: 0 kills fired, fallback_gates={:?} active={fallback_ok}", kill.fallback_gates),
            );
        } else {
            fired_kills_simulated += 1;
            // Non-circular residual exit rule (IR-28 G01): an integrity / implementation / policy / model kill cannot
            // require its own failed/quarantined `reads` gate to pass as a fallback gate.
            let self_in_fallback = kill.fallback_gates.iter().any(|fg| fg == &kill.reads);
            if self_in_fallback && !is_reduced_mode_same_gate_kill(kill) {
                run.violations.push(violation(
                    COHERENCE,
                    format!(
                        "{} ({}): circular residual exit — fallback_gates {:?} cites its own failed gate {}",
                        kill.id, kill.class, kill.fallback_gates, kill.reads
                    ),
                ));
            }
            // Integrity kills (ImplementationDefect / ProhibitedAction) must explicitly quarantine dependent claims.
            if matches!(kill.class.as_str(), "ImplementationDefect" | "ProhibitedAction") {
                let q_low = kill.quarantine.to_ascii_lowercase();
                if !(q_low.contains("claim") || q_low.contains("quarantine") || q_low.contains("receipt") || q_low.contains("root")) {
                    run.violations.push(violation(
                        COHERENCE,
                        format!(
                            "{} ({}): quarantine scope must name the withdrawn claims/receipts/roots (IR-28 G01.3)",
                            kill.id, kill.class
                        ),
                    ));
                }
            }
            run.step(
                &kill.id,
                format!(
                    "fired ({}) at M{km}: reads={} quarantined, fallback_gates={:?} active={fallback_ok}",
                    kill.class, kill.reads, kill.fallback_gates
                ),
            );
        }
    }

    let standing: Vec<String> = kills
        .iter()
        .filter(|k| !k.in_force.is_empty())
        .map(|k| format!("{} {}; quarantine: {}", k.id, k.in_force, k.quarantine))
        .collect();
    run.arith.push(("in force".to_owned(), format!("{} of {} kills: {}", standing.len(), kills.len(), standing.join(" | "))));

    run.step(
        "ie-gates",
        format!("{ie_gates_simulated} ie_allowed gates checked across {} total gate legs", gates.len()),
    );
    run.arith.push((
        "coherence".to_owned(),
        format!(
            "kills simulated: {fired_kills_simulated} fired + {ie_only_records_simulated} ie_only = {} total; ie_allowed gates simulated: {ie_gates_simulated}; total gate legs checked: {}; violations: {}; pass rule: 0",
            kills.len(),
            gates.len(),
            run.violations.len()
        ),
    ));
    Ok(run)
}
