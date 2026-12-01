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
