//! GATE-POST-01's calibration and monitor fixtures (plan P4 §27.22; IR-19; GPR EM-27), run against
//! `fconc_ledger::forecast_registry::calibration`.
//!
//! A made-up campaign is a row of clusters, each a project of one to four exposures. An exposure loses its whole cap or
//! nothing, and all are valued at half of it, which is right when the chance is even. Half of the projects have one
//! fate for all their exposures. The plan's increment, Σ(loss − value) over the caps, is then the share that was lost,
//! less one half.
//!
//! - FX-MON-STRATA-01: losses at 35% in one stratum and 65% in the other. The valuations are right on average, and the
//!   report must still call them miscalibrated.
//! - FX-MON-DELAY-01: right valuations, but losses are settled only after every project without one. At a budget of 5%
//!   at most 5% of the campaigns may set off the alarm.
//! - FX-MON-MULTI-01: programs of 100 right families that share one budget of 5%. At most 5% of the programs may see
//!   any alarm.
//!
//! Each count has a control that must fail the same rule, so that a monitor that never fires does not pass: the
//! campaigns of FX-MON-DELAY-01 read in the order in which their outcomes came in, 100 families with 5% each, and
//! valuations that are wrong.

use fconc_ledger::forecast_registry::calibration::{
    Cell, Judged, MonitorSpec, Period, Promise, Stratum, Verdict, Watch, alarms, report,
};

use super::units_gate::Rng;
use super::{CheckRun, violation};

const FLAG: (&str, &str, i32) = ("GATE-POST-01", "StratumBiasNotFlagged", 8);
const ALARMS: (&str, &str, i32) = ("GATE-POST-01", "FalseAlarmBudgetExceeded", 8);
const CONTROL: (&str, &str, i32) = ("GATE-POST-01", "MonitorControlNotCaught", 8);

const CAMPAIGNS: u32 = 1_000;
const WRONG: u32 = 200;
const PROGRAMS: u32 = 100;
const FAMILIES: i128 = 100;

/// How a campaign's periods are handed to the monitor.
pub type Order<'a> = &'a dyn Fn(Vec<Period>) -> Vec<Period>;

/// A campaign. `chance` gives how many of 1,000 exposures of a cluster lose their cap; `strata` is 1 or 2.
fn campaign(rng: &mut Rng, clusters: i64, strata: usize, late: bool, chance: impl Fn(usize) -> i128) -> Vec<Period> {
    (0..clusters)
        .zip((0..strata).cycle())
        .map(|(n, stratum)| {
            let size = rng.range(1, 4);
            let together = rng.range(0, 1) == 0;
            let fate = rng.range(1, 1_000) <= chance(stratum);
            let mut held = 0;
            for _ in 0..size {
                let lost = if together { fate } else { rng.range(1, 1_000) <= chance(stratum) };
                held += u64::from(lost);
            }
            let wait = match (late, held) {
                (false, _) => 10,
                (true, 0) => 5,
                (true, _) => 20 * clusters,
            };
            let cells = vec![Cell::range(stratum, held, size.unsigned_abs() as u64)];
            Period { issued_us: 10 * n, resolved_us: Some(10 * n + wait), cells }
        })
        .collect()
}

/// The mistake that the monitor must not make: the same campaign in the order in which its outcomes came in.
#[must_use]
pub fn as_they_come_in(mut periods: Vec<Period>) -> Vec<Period> {
    periods.sort_by_key(|period| (period.resolved_us, period.issued_us));
    for (n, period) in (0..).zip(&mut periods) {
        (period.issued_us, period.resolved_us) = (10 * n, Some(10 * n + 10));
    }
    periods
}

/// Valuations at half the cap, with the monitor `instance` of a program whose budget is `budget` millionths.
fn promise(strata: &[&str], budget: i128, instance: i128) -> Promise {
    Promise {
        quantiles: Vec::new(),
        level: 500_000,
        confidence: 900_000,
        least_periods: 20,
        independent_periods: true,
        strata: strata.iter().map(|name| Stratum { name: (*name).to_owned(), least_periods: 20 }).collect(),
        lags: None,
        support: None,
        monitors: vec![MonitorSpec {
            watches: Watch::Range,
            filtration: "the clusters settled when this one is admitted".to_owned(),
            increments: "the share of the caps that was lost, less one half".to_owned(),
            budget,
            instance,
            restart: "a corrected valuation is the next instance".to_owned(),
        }],
        claim: None,
    }
}

fn fires(budget: i128, instance: i128, periods: &[Period]) -> Result<bool, String> {
    alarms(&promise(&[], budget, instance), periods)
        .map(|states| states.iter().any(|state| state.fired.is_some()))
        .map_err(|error| error.to_string())
}

/// Runs the three fixtures and their controls. `order` hands each campaign to the monitor; the gate leaves it as it is.
pub fn legs(run: &mut CheckRun, seed: u64, order: Order<'_>) {
    if let Err(error) = strata(run, seed).and_then(|()| delay(run, seed, order)).and_then(|()| multi(run, seed, order))
    {
        run.violations.push(violation(CONTROL, format!("the monitor fixtures could not run: {error}")));
    }
}

fn strata(run: &mut CheckRun, seed: u64) -> Result<(), String> {
    let periods = campaign(&mut Rng(seed ^ 1), 400, 2, false, |stratum| [350, 650][stratum]);
    let found =
        report(&promise(&["a", "b"], 10_000, 1), &periods).map_err(|error| format!("FX-MON-STRATA-01: {error}"))?;
    let row = |row: &Judged| match row.range.interval {
        Some((low, high)) => format!("{} ({low} to {high} millionths)", row.verdict.word()),
        None => format!("{} (no one share fits)", row.verdict.word()),
    };
    let line = format!(
        "FX-MON-STRATA-01: 400 clusters valued at 500000 millionths of their caps, losing 350000 and 650000 in the two \
         strata: whole {}, strata {} and {}, report {}; pass rule: the whole alone is Calibrated, the report \
         Miscalibrated",
        row(&found.whole),
        row(&found.strata[0]),
        row(&found.strata[1]),
        found.verdict.word()
    );
    if (found.whole.verdict, found.verdict) != (Verdict::Calibrated, Verdict::Miscalibrated) {
        run.violations.push(violation(FLAG, line.clone()));
    }
    run.arith.push(("monitor strata".to_owned(), line));
    Ok(())
}

fn delay(run: &mut CheckRun, seed: u64, order: Order<'_>) -> Result<(), String> {
    let mut rng = Rng(seed ^ 2);
    let (mut honest, mut control, mut wrong) = (0, 0, 0);
    for _ in 0..CAMPAIGNS {
        let periods = campaign(&mut rng, 80, 1, true, |_| 500);
        honest += u32::from(fires(100_000, 1, &order(periods.clone()))?);
        control += u32::from(fires(100_000, 1, &as_they_come_in(periods))?);
    }
    for _ in 0..WRONG {
        let periods = campaign(&mut rng, 80, 1, false, |_| 750);
        wrong += u32::from(fires(20_000, 1, &order(periods))?);
    }
    let most = CAMPAIGNS / 20;
    let line = format!(
        "FX-MON-DELAY-01: right valuations whose losses settle last: {honest} of {CAMPAIGNS} campaigns set off an alarm \
         with a budget of 5%; pass rule: at most {most}"
    );
    if honest > most {
        run.violations.push(violation(ALARMS, line.clone()));
    }
    run.arith.push(("monitor delay".to_owned(), line));
    let line = format!(
        "controls: {control} of {CAMPAIGNS} when the same campaigns are read as their outcomes come in, which must be \
         more than {most}; {wrong} of {WRONG} with losses at 75% of the caps and a budget of 1%, which must be at \
         least {}",
        WRONG * 3 / 4
    );
    if control <= most || wrong < WRONG * 3 / 4 {
        run.violations.push(violation(CONTROL, line.clone()));
    }
    run.arith.push(("monitor delay controls".to_owned(), line));
    Ok(())
}

fn multi(run: &mut CheckRun, seed: u64, order: Order<'_>) -> Result<(), String> {
    let mut rng = Rng(seed ^ 3);
    let (mut shared, mut apart) = (0, 0);
    for _ in 0..PROGRAMS {
        let (mut one, mut any) = (false, false);
        for family in 1..=FAMILIES {
            let periods = campaign(&mut rng, 40, 1, false, |_| 500);
            any |= fires(100_000, 1, &periods)?;
            one |= fires(50_000, family, &order(periods))?;
        }
        shared += u32::from(one);
        apart += u32::from(any);
    }
    let most = PROGRAMS / 20;
    let line = format!(
        "FX-MON-MULTI-01: {FAMILIES} right families share a budget of 5%: an alarm in {shared} of {PROGRAMS} programs; \
         pass rule: at most {most}. Control, 5% for each family: {apart} of {PROGRAMS}, which must be more"
    );
    if shared > most {
        run.violations.push(violation(ALARMS, line.clone()));
    }
    if apart <= most {
        run.violations.push(violation(CONTROL, line.clone()));
    }
    run.arith.push(("monitor multi".to_owned(), line));
    Ok(())
}
