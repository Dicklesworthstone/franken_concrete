//! GATE-ATLAS-DAG-01 (plan §31.8; ADR-ATLAS-06): `check-atlas-dag`. Every atlas row states its contract maturity
//! per milestone as `maturity = ["M<n>:<level>", ...]`. Levels are `DI` (DeclaredInterface), `TF` (ToyFixture),
//! `IV` (IndependentVerifier), `AP` (AdmittedProduction) and `none`. Each entry holds from its milestone until the
//! next one, and the level is `none` before the first entry.
//!
//! An edge `A → B` opens at the later of A's milestone and the edge's own. B must have a row and at least
//! `DeclaredInterface` there, or the edge is unsatisfiable (535). A row that states a level before its own milestone
//! also refuses 535, because nothing exists there to depend on.

use crate::toml::{self, Value, get};

use super::{Atlas, CheckRun, milestone, violation};

const UNAVAILABLE: (&str, &str, i32) = ("FCONC-REF-535", "MilestonePrerequisiteUnavailable", 8);
const SOLVER_REG: (&str, &str, i32) = ("GATE-ATLAS-DAG-01", "SolverAdmissionViolation", 8);

/// Solver admission registry path (`ADR-ATLAS-04`; plan P5A §31.3, §31.6; BD-060).
pub const SOLVERS_TOML: &str = "registries/solvers.toml";

/// Required problem families from plan P5A §31.6.
pub const REQUIRED_SOLVER_FAMILIES: [&str; 5] = [
    "raw-mix-and-mix-proportioning",
    "fc2-campaign",
    "silos-vessels-beds-siting",
    "replenishment-and-national-flow",
    "fc1-dispatch",
];

/// Oracle-only solvers forbidden from production slots (`ADR-ATLAS-04`, R-02).
pub const ORACLE_ONLY_SOLVERS: [&str; 3] = ["HiGHS", "fsci", "fnx-algorithms"];

/// The solvers that exist, each with a run on a problem whose answer is known. A registry row may say `built` only
/// for one of these, so the registry cannot admit a solver that nobody has written.
const BUILT_SOLVERS: [(&str, KnownProblem); 1] =
    [("exact-rational-two-phase-simplex", simplex_solves_a_known_problem)];

/// Solves a problem whose answer is known, or says what came out instead.
type KnownProblem = fn() -> Result<(), String>;

/// Minimize 2x + 3y with x + y ≥ 4 and x ≤ 3: the optimum is x = 3, y = 1, cost 9.
fn simplex_solves_a_known_problem() -> Result<(), String> {
    use fconc_core::solver::lp::{Certificate, Program, Row};
    use fconc_core::units::Rational;
    let r = Rational::integer;
    let program = Program {
        cost: vec![r(2), r(3)],
        rows: vec![
            Row { a: vec![r(-1), r(-1)], limit: r(-4) },
            Row { a: vec![r(1), r(0)], limit: r(3) },
        ],
    };
    match program.solve(100).map_err(|e| format!("{e:?}"))? {
        Certificate::Optimal { point, cost, .. } if point == [r(3), r(1)] && cost == r(9) => Ok(()),
        other => Err(format!("{other:?}")),
    }
}

/// A row's maturity entries: `(from milestone, index into LEVELS)`, ascending.
pub type Maturity = Vec<(u8, usize)>;

/// The maturity levels in order.
pub const LEVELS: [&str; 5] = ["none", "DI", "TF", "IV", "AP"];

/// `(crate, [(from milestone, level)])` from each `[[crate]]` row's `maturity` array, in row order.
///
/// # Errors
/// A line outside the TOML subset, or a maturity entry that is not `M<n>:<level>` with ascending milestones.
pub fn maturity(text: &str) -> Result<Vec<(String, Option<Maturity>)>, String> {
    let doc = toml::parse(text)?;
    let mut out = Vec::new();
    for (_, keys) in doc.tables.iter().filter(|(t, _)| t == "crate") {
        let Some(Value::Str(name)) = get(keys, "name") else { continue };
        let entries = match get(keys, "maturity") {
            Some(Value::Arr(a)) => {
                let mut v: Maturity = Vec::new();
                for e in a {
                    let (m, l) = e.split_once(':').ok_or_else(|| format!("atlas row {name}: maturity entry {e:?} is not M<n>:<level>"))?;
                    let level = LEVELS.iter().position(|x| *x == l).ok_or_else(|| format!("atlas row {name}: unknown maturity level {l:?}"))?;
                    let m = milestone(m)?;
                    if v.last().is_some_and(|(p, _)| *p >= m) {
                        return Err(format!("atlas row {name}: maturity milestones are not ascending at {e:?}"));
                    }
                    v.push((m, level));
                }
                Some(v)
            }
            _ => None,
        };
        out.push((name.clone(), entries));
    }
    Ok(out)
}

fn level_at(entries: &[(u8, usize)], at: u8) -> usize {
    entries.iter().take_while(|(m, _)| *m <= at).last().map_or(0, |(_, l)| *l)
}

/// GATE-ATLAS-DAG-01 over the atlas text.
///
/// # Errors
/// The atlas or its maturity column does not parse.
pub fn check_atlas_dag(text: &str) -> Result<CheckRun, String> {
    let atlas = Atlas::parse(text)?;
    let mat = maturity(text)?;
    let mut run = CheckRun::default();
    let entries = |name: &str| mat.iter().find(|(n, _)| n == name).and_then(|(_, e)| e.as_deref());
    let mut stated = 0;
    for row in &atlas.crates {
        let Some(e) = entries(&row.name) else {
            run.violations.push(violation(UNAVAILABLE, format!("{} states no contract maturity", row.name)));
            continue;
        };
        stated += 1;
        for (m, l) in e.iter().filter(|(m, l)| *m < row.milestone && *l > 0) {
            run.violations.push(violation(
                UNAVAILABLE,
                format!("{} states {} at M{m}, before its row's M{}", row.name, LEVELS[*l], row.milestone),
            ));
        }
        let by = (0..=4).map(|m| LEVELS[level_at(e, m)]).collect::<Vec<_>>().join(" ");
        run.step(&row.name, format!("from M{}; M0-M4: {by}", row.milestone));
    }
    let (mut edges, mut unsatisfiable) = (0, 0);
    for row in &atlas.crates {
        for (em, dep) in &row.deps {
            edges += 1;
            let at = row.milestone.max(*em);
            let why = match (atlas.crates.iter().find(|r| &r.name == dep), entries(dep)) {
                (None, _) => Some(format!("{dep} has no atlas row")),
                (Some(_), None) => Some(format!("{dep} states no contract maturity")),
                (Some(_), Some(e)) if level_at(e, at) == 0 => Some(match e.iter().find(|(_, l)| *l > 0) {
                    Some((first, l)) => format!("{dep} has no contract there (first {} at M{first})", LEVELS[*l]),
                    None => format!("{dep} has no contract at any milestone"),
                }),
                _ => None,
            };
            if let Some(why) = why {
                unsatisfiable += 1;
                run.violations.push(violation(UNAVAILABLE, format!("{} -> {dep} opens at M{at}: {why}", row.name)));
            }
        }
    }
    let counts = (0..=4)
        .map(|m| {
            let n = atlas.crates.iter().filter(|r| entries(&r.name).is_some_and(|e| level_at(e, m) > 0)).count();
            format!("M{m} {n}")
        })
        .collect::<Vec<_>>()
        .join(", ");
    run.arith.push((
        "edges".to_owned(),
        format!(
            "{edges} atlas edges over {} crates; {unsatisfiable} unsatisfiable (the target is below DeclaredInterface where the edge opens); pass rule: 0",
            atlas.crates.len()
        ),
    ));
    run.arith.push((
        "maturity".to_owned(),
        format!(
            "{stated} of {} rows state contract maturity; crates with a contract by milestone: {counts}; the plan table's module-level entries (such as fconc-wire's fa_intent at DI) are not encoded",
            atlas.crates.len()
        ),
    ));
    Ok(run)
}

fn solver_str<'a>(keys: &'a [(String, Value)], k: &str) -> Option<&'a str> {
    match get(keys, k) {
        Some(Value::Str(v)) => Some(v.as_str()),
        _ => None,
    }
}

/// Validates `registries/solvers.toml` (`ADR-ATLAS-04`, plan P5A §31.3 & §31.6; BD-060):
/// - every required §31.6 problem family is registered once;
/// - every production solver resides in `fconc-solve` and never names an oracle-only solver (`HiGHS`, `fsci`, `fnx-algorithms`);
/// - every family says whether its solver is `built` or `planned`, and a `built` one solves its known problem here;
/// - every `max_verified_gap_bps` is a canonical non-negative exact base-10 integer string (`INV-UNIT-5`).
///
/// # Errors
/// Returns an error if `registries/solvers.toml` fails strict TOML parsing.
pub fn check_solvers_registry(text: &str) -> Result<CheckRun, String> {
    let doc = toml::parse(text)?;
    let mut run = CheckRun::default();

    let s = solver_str;
    if s(&doc.top, "schema") != Some("FMT-SOLVERS-1") {
        run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: schema must be \"FMT-SOLVERS-1\"")));
    }
    if !matches!(get(&doc.top, "schema_version"), Some(Value::Int(1))) {
        run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: schema_version must be 1")));
    }
    let oracle_only: Vec<String> = match get(&doc.top, "oracle_only_solvers") {
        Some(Value::Arr(v)) => v.clone(),
        _ => {
            run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: missing oracle_only_solvers array")));
            Vec::new()
        }
    };
    for req_oracle in ORACLE_ONLY_SOLVERS {
        if !oracle_only.iter().any(|o| o == req_oracle) {
            run.violations.push(violation(
                SOLVER_REG,
                format!("{SOLVERS_TOML}: oracle_only_solvers must include {req_oracle} (ADR-ATLAS-04)"),
            ));
        }
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut built = Vec::new();
    for (table, keys) in &doc.tables {
        if table != "family" {
            run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: unexpected table [[{table}]]")));
            continue;
        }
        let id = s(keys, "id").unwrap_or("<missing>");
        if id == "<missing>" || id.trim().is_empty() {
            run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: [[family]] missing id")));
            continue;
        }
        if !seen.insert(id.to_owned()) {
            run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: duplicate family {id}")));
        }
        let prod_crate = s(keys, "production_crate").unwrap_or("");
        let prod_solver = s(keys, "production_solver").unwrap_or("");
        if prod_crate != "fconc-solve" {
            run.violations.push(violation(
                SOLVER_REG,
                format!("{SOLVERS_TOML}: family {id} production_crate must be \"fconc-solve\", got {prod_crate:?}"),
            ));
        }
        if prod_solver.trim().is_empty() {
            run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: family {id} empty production_solver")));
        }
        match s(keys, "status") {
            Some("planned") => {}
            Some("built") => match BUILT_SOLVERS.iter().find(|(name, _)| *name == prod_solver) {
                None => run.violations.push(violation(
                    SOLVER_REG,
                    format!("{SOLVERS_TOML}: family {id} says {prod_solver:?} is built, and there is no such solver"),
                )),
                Some((name, known_problem)) => match known_problem() {
                    Ok(()) => built.push(format!("{id} by {name}")),
                    Err(e) => run.violations.push(violation(
                        SOLVER_REG,
                        format!("{SOLVERS_TOML}: family {id}: {name} got its known problem wrong: {e}"),
                    )),
                },
            },
            other => run.violations.push(violation(
                SOLVER_REG,
                format!("{SOLVERS_TOML}: family {id} status must be \"built\" or \"planned\", got {other:?}"),
            )),
        }
        let prod_low = prod_solver.to_ascii_lowercase();
        let mut forbidden_set = std::collections::BTreeSet::new();
        for f in ORACLE_ONLY_SOLVERS {
            forbidden_set.insert(f.to_owned());
        }
        for f in &oracle_only {
            forbidden_set.insert(f.clone());
        }
        for forbidden in &forbidden_set {
            if prod_low.contains(&forbidden.to_ascii_lowercase())
                || prod_crate.eq_ignore_ascii_case(forbidden)
            {
                run.violations.push(violation(
                    SOLVER_REG,
                    format!(
                        "{SOLVERS_TOML}: family {id} puts oracle-only solver {forbidden} in production slot (ADR-ATLAS-04)"
                    ),
                ));
            }
        }
        if s(keys, "section").is_none_or(|v| v.trim().is_empty()) {
            run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: family {id} missing section")));
        }
        if s(keys, "certificate_kind").is_none_or(|v| v.trim().is_empty()) {
            run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: family {id} missing certificate_kind")));
        }
        match get(keys, "oracles") {
            Some(Value::Arr(oracles)) if !oracles.is_empty() => {
                let mut seen_oracles = std::collections::BTreeSet::new();
                for o in oracles {
                    if o.is_empty() || o.trim() != o || !seen_oracles.insert(o.as_str()) {
                        run.violations.push(violation(
                            SOLVER_REG,
                            format!("{SOLVERS_TOML}: family {id} has blank, untrimmed, or duplicate oracle {o:?}"),
                        ));
                    }
                }
            }
            _ => run.violations.push(violation(
                SOLVER_REG,
                format!("{SOLVERS_TOML}: family {id} must list at least one oracle"),
            )),
        }
        if s(keys, "gate").is_none_or(|g| g.trim().is_empty()) {
            run.violations.push(violation(SOLVER_REG, format!("{SOLVERS_TOML}: family {id} missing gate")));
        }
        match s(keys, "max_verified_gap_bps") {
            Some(raw) => match fconc_core::units::wire::parse_exact(raw) {
                Ok(n) if n >= 0 => {}
                _ => run.violations.push(violation(
                    SOLVER_REG,
                    format!("{SOLVERS_TOML}: family {id} invalid non-negative exact max_verified_gap_bps {raw:?}"),
                )),
            },
            None => run.violations.push(violation(
                SOLVER_REG,
                format!("{SOLVERS_TOML}: family {id} missing string max_verified_gap_bps"),
            )),
        }
    }
    for req in REQUIRED_SOLVER_FAMILIES {
        if !seen.contains(req) {
            run.violations.push(violation(
                SOLVER_REG,
                format!("{SOLVERS_TOML}: required §31.6 problem family {req} missing"),
            ));
        }
    }
    run.step(
        "solvers",
        format!(
            "{} problem families validated against ADR-ATLAS-04 ({} oracle-only solvers segregated)",
            seen.len(),
            oracle_only.len()
        ),
    );
    run.arith.push((
        "solvers".to_owned(),
        format!(
            "ADR-ATLAS-04 registries/solvers.toml: {}/{} required families registered; {} with a built solver, run here on a known problem ({}); the rest planned; {} oracle-only solvers kept out of production; violations: {}; pass rule: 0",
            REQUIRED_SOLVER_FAMILIES.iter().filter(|f| seen.contains(**f)).count(),
            REQUIRED_SOLVER_FAMILIES.len(),
            built.len(),
            built.join(", "),
            oracle_only.len(),
            run.violations.len()
        ),
    ));
    Ok(run)
}
