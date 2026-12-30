//! GATE-SOLVE-01 (plan P5A §31.8; BD-020): `check-solve`.
//!
//! [`BUILDER`] draws the problems of [`PROBLEMS`], and [`TESTS`] checks it on mixes worked out by hand. The gate runs
//! both, solves every problem with the program's own solver and compares:
//!
//! - A raw mix or concrete goes through the program's own rows. HiGHS answered rows that the Python script wrote out by
//!   itself. So the two agree only where rows and solver are both right.
//! - The six families of hard problems have answers that a simplex on Python's fractions proved. They must come out
//!   exactly. HiGHS computes in rounded numbers and misses some of them; the record says how many.
//!
//! No answer counts without its proof: the multipliers or the direction are checked against the original rows, for
//! "impossible" and "without end" as for a least cost. That check, not the agreement with HiGHS, is what makes an
//! answer exact.

use std::collections::BTreeMap;

use fconc_core::gaterec::json::Json;
use fconc_core::kernel::{KernelCtl, Never, WorkBudget};
use fconc_core::solver::lp::mix::{Kind, Material, Mix};
use fconc_core::solver::lp::rawmix::{Assay, Band, Blend, Lot, MODULI, Member};
use fconc_core::solver::lp::{Program, Row, SolveOutcome};
use fconc_core::units::Rational as R;
use fconc_core::wide_lp::{self, Long, Proof};

use super::{CheckRun, violation};
use crate::plants_gate::{list, rebuilt_and_tested, text};

const GATE: &str = "GATE-SOLVE-01";
const MIX: (&str, &str, i32) = (GATE, "MixAnswerDiffers", 8);
const FAMILY: (&str, &str, i32) = (GATE, "FamilyAnswerDiffers", 8);
const COUNT: (&str, &str, i32) = (GATE, "ProblemsMissing", 8);

/// Draws the problems; with `--check` it compares and writes nothing.
pub const BUILDER: &str = "tools/recomp/solver_oracle.py";
/// The simplex on fractions that it uses.
pub const FRACTIONS: &str = "tools/recomp/wide_lp.py";
/// The script's tests.
pub const TESTS: &str = "tools/recomp/test_solver_oracle.py";
/// The problems with the answers of both.
pub const PROBLEMS: &str = "fixtures/solver/oracle.json";
/// The tests [`TESTS`] holds, less the one that needs SciPy.
pub const TESTS_NEEDED: usize = 7;
/// So many raw mixes and concretes with a least cost.
pub const MIXES: usize = 100;
/// The families of plan §31.8, and how many problems each needs.
pub const FAMILIES: [&str; 6] =
    ["infeasible", "unbounded", "degenerate", "ill-conditioned", "zero-objective", "tiny-pivot"];
/// The problems that a family needs.
pub const EACH: usize = 20;
const PIVOTS: u32 = 2048;

/// The gate over what the scripts printed and the bytes of [`PROBLEMS`].
#[must_use]
pub fn check_solve(rebuild: &Result<String, String>, tests: &Result<String, String>, problems: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, PROBLEMS, TESTS_NEEDED, rebuild, tests, problems);
    let doc = Json::parse(&String::from_utf8_lossy(problems)).unwrap_or(Json::Null);

    let (mut met, mut none, mut wrong) = (0, 0, Vec::new());
    for problem in list(&doc, "mixes") {
        match mix_agrees(problem) {
            Ok(true) => met += 1,
            Ok(false) => none += 1,
            Err(why) => wrong.push(format!("{} {}: {why}", text(problem, "command"), text(problem, "draw"))),
        }
    }
    let sum = format!("{met} with a least cost and {none} without a recipe agree with {}", text(&doc, "oracle"));
    let rule = format!("pass rule: all, and at least {MIXES} with a least cost, each within 10^-9 of it");
    run.arith.push(("mixes".to_owned(), format!("{sum}, {} do not; {rule}", wrong.len())));
    if met < MIXES || none == 0 {
        run.violations.push(violation(COUNT, sum));
    }
    report(&mut run, MIX, wrong);

    let (mut counts, mut missed, mut wrong) = (BTreeMap::new(), 0, Vec::new());
    for problem in list(&doc, "families") {
        match family_agrees(problem) {
            Ok(rounded_too) => {
                *counts.entry(text(problem, "family")).or_insert(0) += 1;
                missed += usize::from(!rounded_too);
            }
            Err(why) => wrong.push(format!("{}: {why}", text(problem, "name"))),
        }
    }
    let per: Vec<String> =
        FAMILIES.iter().map(|family| format!("{family} {}", counts.get(family).copied().unwrap_or(0))).collect();
    let rule = format!("pass rule: every one exact and proved, at least {EACH} of each");
    let sum = format!("{}; {} differ; {rule}; HiGHS misses {missed}", per.join(", "), wrong.len());
    if FAMILIES.iter().any(|family| counts.get(family).copied().unwrap_or(0) < EACH) {
        run.violations.push(violation(COUNT, sum.clone()));
    }
    run.arith.push(("families".to_owned(), sum));
    report(&mut run, FAMILY, wrong);
    run
}

fn report(run: &mut CheckRun, name: (&'static str, &'static str, i32), wrong: Vec<String>) {
    if !wrong.is_empty() {
        let shown = wrong.iter().take(3).cloned().collect::<Vec<_>>().join("; ");
        run.violations.push(violation(name, format!("{} problems: {shown}", wrong.len())));
    }
}

/// Whether the program and HiGHS find the same: `true` for a least cost, `false` for no recipe.
fn mix_agrees(problem: &Json) -> Result<bool, String> {
    let input = problem.get("input").ok_or("no input")?;
    let (program, proof) = match text(problem, "command") {
        "rawmix solve" => {
            let blend = blend(input)?;
            let (_, program) = blend.constraints().map_err(told)?;
            let outcome = wide_lp::blend(&blend, PIVOTS).map_err(told)?;
            (program, complete(outcome)?.proof)
        }
        "mix solve" => {
            let (_, program) = mix(input)?.constraints().map_err(told)?;
            let proof = Proof::from(&complete(wide_lp::solve(&program, PIVOTS).map_err(told)?)?);
            (program, proof)
        }
        other => return Err(format!("{other:?} is no command of this gate")),
    };
    wide_lp::verify_long(&program, &proof).map_err(told)?;
    let highs = problem.get("highs").ok_or("no answer of HiGHS")?;
    match (&proof, text(highs, "kind")) {
        (Proof::Optimal { cost, .. }, "Optimal") if near(cost, text(highs, "cost"))? => Ok(true),
        (Proof::Infeasible { .. }, "Infeasible") => Ok(false),
        (_, kind) => Err(format!("{} and not {kind} {}", said(&proof), text(highs, "cost"))),
    }
}

/// Solves a problem in both ways of counting and compares with the proved answer. Whether HiGHS has it too.
fn family_agrees(problem: &Json) -> Result<bool, String> {
    let numbers = |values: &[Json]| values.iter().map(number).collect::<Result<Vec<R>, String>>();
    let rows = list(problem, "rows").iter().map(|row| -> Result<Row, String> {
        let limit = number(row.get("limit").ok_or("a row without a limit")?)?;
        Ok(Row { a: numbers(list(row, "a"))?, limit })
    });
    let program = Program { cost: numbers(list(problem, "cost"))?, rows: rows.collect::<Result<_, String>>()? };
    let ctl = KernelCtl::new(WorkBudget::steps(PIVOTS.into()), &Never);
    let long = complete(wide_lp::solve_long(&program, &ctl).map_err(told)?)?;
    let short = Proof::from(&complete(wide_lp::solve(&program, PIVOTS).map_err(told)?)?);
    if short != long {
        return Err(format!("{} in one way of counting and {} in the other", said(&short), said(&long)));
    }
    wide_lp::verify_long(&program, &long).map_err(told)?;
    let known = match (&long, text(problem, "kind")) {
        (Proof::Optimal { cost, .. }, "Optimal") => {
            *cost == Long::from(number(problem.get("least_cost").ok_or("no least cost")?)?)
        }
        (Proof::Infeasible { .. }, "Infeasible") | (Proof::Unbounded { .. }, "Unbounded") => true,
        _ => false,
    };
    if !known {
        let least = problem.get("least_cost").map(Json::encode).unwrap_or_default();
        return Err(format!("{} and not {} {least}", said(&long), text(problem, "kind")));
    }
    let highs = problem.get("highs").ok_or("no answer of HiGHS")?;
    let word = text(highs, "kind") == text(problem, "kind");
    Ok(word
        && match &long {
            Proof::Optimal { cost, .. } => near(cost, text(highs, "cost"))?,
            _ => true,
        })
}

fn told(error: fconc_core::units::UnitError) -> String {
    format!("{}: {}", error.code, error.detail)
}

fn complete<T>(outcome: SolveOutcome<T>) -> Result<T, String> {
    match outcome {
        SolveOutcome::Complete(answer) => Ok(answer),
        SolveOutcome::Budget(_) => Err(format!("no end within {PIVOTS} steps")),
    }
}

fn said(proof: &Proof) -> String {
    match proof {
        Proof::Optimal { cost, .. } => format!("a least cost of {}", cost.decimal(12)),
        Proof::Infeasible { .. } => "no point".to_owned(),
        Proof::Unbounded { .. } => "costs that fall without end".to_owned(),
    }
}

/// Whether the two differ by at most 10⁻⁹ of the second.
fn near(cost: &Long, highs: &str) -> Result<bool, String> {
    let highs = R::parse_decimal(highs).map_err(told)?;
    let exact = R::parse_decimal(&cost.decimal(15)).map_err(told)?;
    let size = |value: R| if value < R::ZERO { value.checked_neg() } else { Ok(value) };
    let apart = size(exact.checked_sub(highs).map_err(told)?).map_err(told)?;
    let scaled = apart.checked_mul(R::integer(1_000_000_000)).map_err(told)?;
    Ok(scaled <= size(highs).map_err(told)?)
}

/// A decimal, or two whole numbers with a stroke between.
fn number(value: &Json) -> Result<R, String> {
    let Json::Str(words) = value else { return Err(format!("{} is not a number in quotes", value.encode())) };
    let Some((above, below)) = words.split_once('/') else { return R::parse_decimal(words).map_err(told) };
    let whole = |part: &str| part.parse::<i128>().map_err(|error| format!("{words}: {error}"));
    R::new(whole(above)?, whole(below)?).map_err(told)
}

fn field(object: &Json, name: &str) -> Result<R, String> {
    number(object.get(name).ok_or_else(|| format!("no {name}"))?)
}

fn blend(d: &Json) -> Result<Blend, String> {
    let windows = d.get("windows").ok_or("no windows")?;
    let window = |name: &str| windows.get(name).ok_or_else(|| format!("no window for {name}"));
    let band = |name: &str| -> Result<Band, String> {
        Ok(Band { low: field(window(name)?, "low")?, high: field(window(name)?, "high")? })
    };
    let floor = |name: &str| field(window(name)?, "min_denominator_pct");
    let [lsf, sm, am] = MODULI;
    let lots = list(d, "lots").iter().map(|lot| -> Result<Lot, String> {
        Ok(Lot {
            id: text(lot, "id").into(),
            tonnes: field(lot, "available_dry_t")?,
            cost: field(lot, "usd_per_dry_t")?,
            custody: text(lot, "custody").into(),
            loi_ref: text(lot, "loi_ref").into(),
        })
    });
    let assay = |a: &Json| -> Result<(String, Assay), String> {
        let [cao, sio2, al2o3, fe2o3] = ["cao", "sio2", "al2o3", "fe2o3"].map(|oxide| field(a, oxide));
        Ok((text(a, "lot").to_owned(), Assay { cao: cao?, sio2: sio2?, al2o3: al2o3?, fe2o3: fe2o3? }))
    };
    let members = list(d, "members").iter().map(|member| -> Result<Member, String> {
        let assays = list(member, "assays").iter().map(assay).collect::<Result<_, String>>()?;
        Ok(Member { id: text(member, "id").into(), support: text(member, "support").into(), assays })
    });
    Ok(Blend {
        tonnes: field(d, "dry_tonnes")?,
        windows: [band(lsf)?, band(sm)?, band(am)?],
        floor_pct: [floor(lsf)?, floor(sm)?, floor(am)?],
        lots: lots.collect::<Result<_, String>>()?,
        members: members.collect::<Result<_, String>>()?,
    })
}

fn mix(d: &Json) -> Result<Mix, String> {
    let materials = list(d, "materials").iter().map(|m| -> Result<Material, String> {
        let kind = match text(m, "kind") {
            "Cement" => Kind::Cement,
            "Scm" => Kind::Scm,
            "Aggregate" => Kind::Aggregate { moisture: field(m, "moisture")?, absorption: field(m, "absorption")? },
            other => return Err(format!("{other:?} is no kind of these problems")),
        };
        Ok(Material {
            id: text(m, "id").into(),
            source: text(m, "source").into(),
            kind,
            density_kg_m3: field(m, "density_kg_m3")?,
            minimum_dry_kg: field(m, "minimum_dry_kg")?,
            available_dry_kg: field(m, "available_dry_kg")?,
            usd_per_dry_kg: field(m, "usd_per_dry_kg")?,
        })
    });
    Ok(Mix {
        volume_m3: field(d, "volume_m3")?,
        air_fraction: field(d, "air_fraction")?,
        dosage_water_kg: field(d, "dosage_water_kg")?,
        water_density_kg_m3: field(d, "water_density_kg_m3")?,
        water_usd_per_kg: field(d, "water_usd_per_kg")?,
        minimum_cementitious_kg: field(d, "minimum_cementitious_kg")?,
        max_water_cementitious_ratio: field(d, "max_water_cementitious_ratio")?,
        max_scm_fraction: field(d, "max_scm_fraction")?,
        materials: materials.collect::<Result<_, String>>()?,
    })
}
