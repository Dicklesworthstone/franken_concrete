//! GATE-CO2-01 (plan §24.9, BD-035): `check-process-co2`.
//!
//! The plan works out by hand what the stone of two clinkers gives off (KA-B6-CO2-01 and -02), and what a plant gives
//! off at the usual 525 kg a tonne (KA-B6-CO2-03, KAT-CON-24). The gate does the same sums in whole numbers and holds
//! two pieces of code to them: `fconc_core::kiln::ClinkerChemistry` and `fconc_world::kiln_carbon`, the code behind
//! `fconc kiln carbon`, with the ratios that its table read out of the text of 40 CFR 98. Eight more analyses, each with
//! one oxide changed by a point, show that every oxide counts and with which sign.
//!
//! All of it is mass of CO2 from stone. Not checked here: the fuels, for which `crates/fconc-cli/tests/kiln_carbon.rs`
//! has a second implementation, and that any plant's clinker is like these.

use fconc_core::gaterec::json::Json;
use fconc_core::kiln::{ClinkerChemistry, OxidePartition};
use fconc_core::units::{Rational, Result};
use fconc_world::kiln_carbon::{Lot, Rule, by_factor};

use super::{CheckRun, violation};

/// The table that `fconc kiln carbon` is compiled with.
pub const TABLE: &str = "archive/twin/carbon.json";
/// The code under test.
pub const SOURCES: [&str; 2] = ["crates/fconc-core/src/kiln.rs", "crates/fconc-world/src/kiln_carbon.rs"];

const UNREAD: (&str, &str, i32) = ("GATE-CO2-01", "RuleUnread", 8);
const FACTOR: (&str, &str, i32) = ("GATE-CO2-01", "FactorDiffers", 8);
const TONS: (&str, &str, i32) = ("GATE-CO2-01", "TonsDiffer", 8);
const PLAN: (&str, &str, i32) = ("GATE-CO2-01", "PlanDiffers", 8);

/// Tenths of a percent of CaO, uncalcined CaO, MgO and uncalcined MgO in the plan's two clinkers.
const ANALYSES: [[i128; 4]; 2] = [[655, 5, 15, 0], [650, 0, 20, 0]];
/// What the plan prints for them, for 525 kg a tonne, and for each tonne of KAT-CON-24's cement: ten thousandths.
const PRINTED: [i128; 4] = [5266, 5321, 5250, 4358];

/// Millionths of a tonne of CO2 for each tonne of clinker.
fn by_hand([cao, left_cao, mgo, left_mgo]: [i128; 4]) -> i128 {
    785 * (cao - left_cao) + 1092 * (mgo - left_mgo)
}

fn millionths(number: i128) -> Result<Rational> {
    Rational::new(number, 1_000_000)
}

/// The factor by fconc-core, which takes percentages and tells carbonate that is left from oxide that never was one.
fn of_the_core([cao, left_cao, mgo, left_mgo]: [i128; 4]) -> Result<Rational> {
    let part =
        |all: i128, left: i128| OxidePartition::new(Rational::new(all, 10)?, Rational::ZERO, Rational::new(left, 10)?);
    Ok(ClinkerChemistry::new(part(cao, left_cao)?, part(mgo, left_mgo)?)?.h3_factor()?.total)
}

/// The factor by the command's code, and the CO2 of 2,205 short tons.
fn of_the_command(rule: &Rule, analysis: [i128; 4]) -> Result<(Rational, Rational)> {
    let mut oxides = [None; 4];
    for (oxide, tenths) in oxides.iter_mut().zip(analysis) {
        *oxide = Some(Rational::new(tenths, 1_000)?);
    }
    let lot = Lot { tons: Rational::integer(2_205), oxides };
    Ok((rule.factor(&lot)?, rule.stone(&[lot])?.co2))
}

/// The gate over the text of [`TABLE`].
#[must_use]
pub fn check_process_co2(table: &str) -> CheckRun {
    let mut run = CheckRun::default();
    let table = Json::parse(table).ok();
    let Some(rule) = table.as_ref().and_then(|table| Rule::read(table.get("rule")?)) else {
        run.violations.push(violation(UNREAD, format!("{TABLE} has no rule that can be read")));
        return run;
    };

    let mut analyses = ANALYSES.to_vec();
    for analysis in ANALYSES {
        for oxide in 0..4 {
            let mut other = analysis;
            other[oxide] += 10;
            analyses.push(other);
        }
    }
    for analysis in &analyses {
        let hand = by_hand(*analysis);
        let (factor, tons) = (millionths(hand), millionths(2_000 * hand));
        let core = of_the_core(*analysis);
        let command = of_the_command(&rule, *analysis);
        if core != factor || command.as_ref().map(|found| found.0) != factor.as_ref().copied() {
            let what = format!("{analysis:?}: {hand} millionths by hand, {core:?} by fconc-core, {command:?}");
            run.violations.push(violation(FACTOR, what));
        } else if command.as_ref().map(|found| found.1) != tons.as_ref().copied() {
            let what = format!("{analysis:?}: 2,205 short tons are 2,000 t, but gave {command:?}");
            run.violations.push(violation(TONS, what));
        }
    }
    run.step("factors", format!("{} analyses alike by hand, by fconc-core and by the command", analyses.len()));

    // KA-B6-CO2-03 and KAT-CON-24.
    let usual = Rational::integer(525);
    let (each, plant) = (by_factor(Rational::ONE, usual), by_factor(Rational::integer(830_000), usual));
    if each != millionths(525_000) || plant != Ok(Rational::integer(435_750)) {
        run.violations.push(violation(TONS, format!("at 525 kg a tonne: {each:?} and {plant:?}")));
    }
    let found = [by_hand(ANALYSES[0]), by_hand(ANALYSES[1]), 525_000, 435_750];
    for (found, printed) in found.iter().zip(PRINTED) {
        if (found - printed * 100).abs() > 100 {
            run.violations.push(violation(PLAN, format!("{found} millionths, but the plan prints 0.{printed}")));
        }
    }
    run.step("the plan's numbers", format!("{} within 0.0001 t/t", found.len()));
    run.arith.push((
        "CO2 of the stone, t/t".to_owned(),
        "0.785 x (0.655 - 0.005) + 1.092 x 0.015 = 0.52663; 0.785 x 0.650 + 1.092 x 0.020 = 0.53209; 830,000 t x 0.525 \
         = 435,750 t"
            .to_owned(),
    ));
    run
}
