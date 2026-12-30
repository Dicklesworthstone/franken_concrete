//! The first closed loop and its engine (plan §44.9, §44.10, §44.14).
//!
//! GATE-LOOP-01 (BD-099), `check-gym-loop`: two dispatchers play the 200 reported days of `fconc-world`, twice, and one
//! of them plays them against itself. The gate compares the runs, matches the length of every phase that both
//! dispatchers drew, and adds up each day's cents from its event log with its own code. Its record holds the reported
//! comparison and one digest over every log.
//!
//! GATE-DSP-INVAR-01 (BD-098), `check-day-rules`: runs `crates/fconc-world/tests/rules.rs` and requires each of
//! [`RULES`] by name, so a test that was renamed, ignored or filtered out fails the gate.
//!
//! GATE-TWIN-LOAD-01 (plan §44.24, BD-110), `check-twin-load`: the same for `crates/fconc-world/tests/loads.rs` and
//! [`LOADS`], on the concrete of each load.
//!
//! GATE-DSP-CEIL-01 (plan §44.21, BD-108), `check-day-ceiling`: requires each of [`TOY_DAYS`] by name, on days small
//! enough to solve exactly. On the 200 reported days it holds every profit against the ceiling, and requires that
//! luck averages out. Nothing is fitted there: the expectations are those of the generator itself.
//!
//! Not checked here: that the days resemble a real plant's. The costs are assumptions and the days are `ToyFixture`.

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

use fconc_core::kernel::KernelCtl;
use fconc_world::ceiling::{TWELFTHS, bad_luck, ceiling};
use fconc_world::compare::{Both, days as play_both, each, paired, reach};
use fconc_world::day::{Day, HOUR, MAX_GAP};
use fconc_world::play::{Event, Game, What};
use fconc_world::policy::{BUILT_IN, Dispatcher, Nearest, Rolling, play};
use fconc_world::score::{
    COLD_JOINT, CREW_HOUR, DUMPING, MATERIAL, Money, OVERTIME_HOUR, PRICE, SHIFT, SHORT, TRUCK_HOUR, score,
};

use super::{CheckRun, violation};
use crate::{lifts::hex, sha256::sha256};

const MISSING: (&str, &str, i32) = ("GATE-LOOP-01", "ReportedDaysMissing", 8);
const RERUN: (&str, &str, i32) = ("GATE-LOOP-01", "RerunDiffers", 8);
const ITSELF: (&str, &str, i32) = ("GATE-LOOP-01", "DiffersFromItself", 8);
const DRAWS: (&str, &str, i32) = ("GATE-LOOP-01", "ChoicesChangedTheWorld", 8);
const MONEY: (&str, &str, i32) = ("GATE-LOOP-01", "MoneyNotInTheLog", 8);
const BROKEN: (&str, &str, i32) = ("GATE-LOOP-01", "DayNotPlayed", 8);
const NOT_RUN: (&str, &str, i32) = ("GATE-DSP-INVAR-01", "RuleNotChecked", 8);
const LOAD_NOT_RUN: (&str, &str, i32) = ("GATE-TWIN-LOAD-01", "LoadNotChecked", 8);
const TOY_NOT_RUN: (&str, &str, i32) = ("GATE-DSP-CEIL-01", "ToyDayNotChecked", 8);
const NO_DAYS: (&str, &str, i32) = ("GATE-DSP-CEIL-01", "ReportedDaysMissing", 8);
const ABOVE: (&str, &str, i32) = ("GATE-DSP-CEIL-01", "AboveTheCeiling", 8);
const LEANS: (&str, &str, i32) = ("GATE-DSP-CEIL-01", "LuckDoesNotAverageOut", 8);

/// The days a comparison reports. Nothing is tuned on them (§44.10).
pub const REPORTED: Range<u64> = 10_000..10_200;

/// One dispatcher's finished day.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    /// The day as the seed made it.
    pub day: Day,
    /// Every event.
    pub log: Vec<Event>,
    /// What `fconc_world::score` makes of it.
    pub money: Money,
}

/// Plays each day with the nearest plant and with the rolling controller.
///
/// # Errors
///
/// The day and the first action that the rules do not allow.
pub fn play_days(seeds: Range<u64>) -> Result<Vec<[Played; 2]>, String> {
    let one = |seed: u64, dispatcher: &mut dyn Dispatcher| -> Result<Played, String> {
        let game = play(Day::new(seed), dispatcher).map_err(|why| format!("day {seed}: {why}"))?;
        Ok(Played { day: game.day().clone(), log: game.log().to_vec(), money: score(game.day(), game.log()) })
    };
    seeds.map(|seed| Ok([one(seed, &mut Nearest)?, one(seed, &mut Rolling::default())?])).collect()
}

/// Plays each day with the rolling controller against itself.
///
/// # Errors
///
/// The first action that the rules do not allow.
pub fn play_itself(seeds: Range<u64>) -> Result<Vec<Both>, String> {
    let rolling = || -> Box<dyn Dispatcher> { Box::new(Rolling::default()) };
    play_both(seeds, [&rolling, &rolling]).map_err(|why| why.to_string())
}

/// Seconds of loading, yard work, pouring and washing, by order, load, phase and poured volume.
fn lengths(log: &[Event]) -> BTreeMap<(usize, u64, &'static str, i64), i64> {
    let mut last: BTreeMap<usize, Event> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for event in log {
        let (Some(truck), Some(order), Some(load)) = (event.truck, event.order, event.load) else { continue };
        let Some(before) = last.insert(truck, *event) else { continue };
        let (phase, volume) = match (before.what, event.what) {
            (What::Loading, What::Loaded) => ("loading", 0),
            (What::Loaded, What::Left) => ("yard", 0),
            (What::Pouring, What::Poured) => ("pour", event.volume),
            (What::Poured, What::Washed) => ("wash", 0),
            _ => continue,
        };
        out.insert((order, load, phase, volume), event.at - before.at);
    }
    out
}

/// A day's cents, added up by kind, by truck and by order. `fconc_world::score` walks the log once instead.
fn cents(day: &Day, log: &[Event]) -> i64 {
    let volume = |what| log.iter().filter(|event| event.what == what).map(|event| event.volume).sum::<i64>();
    let mut total = volume(What::Poured) * (PRICE / 2)
        - volume(What::Loading) * (MATERIAL / 2)
        - volume(What::Refused) * (DUMPING / 2);
    for (number, truck) in day.trucks.iter().enumerate() {
        let own: Vec<&Event> = log.iter().filter(|event| event.truck == Some(number)).collect();
        for (n, start) in own.iter().enumerate().filter(|(_, event)| event.what == What::Loading) {
            // The trip ends when the truck is empty at a plant: back, or after refused concrete is emptied.
            let trip = own[n..].iter().take_while(|event| event.what != What::Sent);
            let Some(end) = trip.filter(|event| matches!(event.what, What::Back | What::Disposed)).last() else {
                continue;
            };
            total -= (end.at - start.at) * TRUCK_HOUR / HOUR;
            total -= (end.at - start.at.max(truck.on_duty + SHIFT)).max(0) * OVERTIME_HOUR / HOUR;
        }
    }
    for (number, order) in day.orders.iter().enumerate() {
        let of = |what| log.iter().filter(move |event| event.what == what && event.order == Some(number));
        let ends: Vec<i64> = of(What::Poured).map(|event| event.at).collect();
        for (n, pour) in of(What::Pouring).enumerate() {
            let free = if n == 0 { order.start } else { ends.get(n - 1).copied().unwrap_or(pour.at) };
            total -= (pour.at - free) * CREW_HOUR / HOUR;
            total -= if n > 0 && pour.at - free > MAX_GAP { COLD_JOINT } else { 0 };
        }
        if of(What::Cancelled).next().is_none() {
            total -= (order.volume - of(What::Poured).map(|event| event.volume).sum::<i64>()) * (SHORT / 2);
        }
    }
    total
}

/// GATE-LOOP-01 over the days, the same days played again, and one dispatcher against itself.
#[must_use]
pub fn check_gym_loop(days: &[[Played; 2]], again: &[[Played; 2]], itself: &[Both]) -> CheckRun {
    let mut run = CheckRun::default();
    let seeds: Vec<u64> = days.iter().map(|[first, _]| first.day.seed).collect();
    if !REPORTED.eq(seeds.iter().copied()) {
        let detail = format!("{} days were played; the report is of {REPORTED:?}", seeds.len());
        run.violations.push(violation(MISSING, detail));
    }
    if days != again {
        let at = days.iter().zip(again).position(|(one, other)| one != other);
        let detail = format!("{} days, then {}; first difference: {:?}", days.len(), again.len(), at.map(|n| seeds[n]));
        run.violations.push(violation(RERUN, detail));
    }
    let apart: Vec<u64> = itself.iter().filter(|(_, m)| m[0] != m[1]).map(|(seed, _)| *seed).collect();
    if itself.len() != days.len() || !apart.is_empty() {
        let detail = format!("{} of {} days compared; days with a difference: {apart:?}", itself.len(), days.len());
        run.violations.push(violation(ITSELF, detail));
    }
    let mut matched = 0;
    for [first, second] in days {
        let seed = first.day.seed;
        if first.day != second.day {
            run.violations.push(violation(DRAWS, format!("day {seed}: the two dispatchers met different days")));
        }
        let (one, other) = (lengths(&first.log), lengths(&second.log));
        let both: Vec<_> = one.iter().filter_map(|(key, took)| Some((key, took, other.get(key)?))).collect();
        matched += both.len();
        if let Some((key, one, other)) = both.into_iter().find(|(_, one, other)| one != other) {
            run.violations.push(violation(DRAWS, format!("day {seed}, {key:?}: {one} s and {other} s")));
        }
        for played in [first, second] {
            let (total, summed) = (played.money.total(), cents(&played.day, &played.log));
            if total != summed {
                run.violations
                    .push(violation(MONEY, format!("day {seed}: {total} cents, but the log adds to {summed}")));
            }
        }
    }
    // Every load has four such phases, so almost all of them must have been matched.
    let loads: usize =
        days.iter().map(|[first, _]| first.log.iter().filter(|event| event.what == What::Poured).count()).sum();
    if matched < 3 * loads || loads == 0 {
        run.violations.push(violation(DRAWS, format!("only {matched} phases of {loads} poured loads were compared")));
    }
    run.arith.push(("draws".to_owned(), format!("{matched} phases drawn for both dispatchers, {loads} loads poured")));
    let lines: String =
        days.iter().flatten().flat_map(|played| &played.log).map(|event| format!("{event}\n")).collect();
    run.arith.push((
        "logs".to_owned(),
        format!("{} events, sha256 {}", lines.lines().count(), hex(&sha256(lines.as_bytes()))),
    ));
    let both: Vec<Both> = days.iter().map(|[a, b]| (a.day.seed, [a.money, b.money])).collect();
    if let Some(result) = paired(&both) {
        let interval = result.interval.map_or("none".to_owned(), |[low, high]| format!("{low} to {high}"));
        run.arith.push((
            "comparison".to_owned(),
            format!(
                "cents a day over {} days: nearest {}, rolling {}, rolling minus nearest {} \
                 (95% interval {interval}, deviation {}), pairing gain {}",
                result.days,
                result.first,
                result.second,
                result.difference,
                result.deviation,
                result.gain.map_or("none".to_owned(), |gain| gain.to_string()),
            ),
        ));
    }
    run
}

/// The whole of GATE-LOOP-01: plays, plays again, and checks. `clock` gives seconds, for the run time of a day.
#[must_use]
pub fn play_and_check(clock: &dyn Fn() -> f64) -> CheckRun {
    let began = clock();
    let days = match play_days(REPORTED) {
        Ok(days) => days,
        Err(why) => return CheckRun { violations: vec![violation(BROKEN, why)], ..CheckRun::default() },
    };
    let took = clock() - began;
    let mut run = match (play_days(REPORTED), play_itself(REPORTED)) {
        (Ok(again), Ok(itself)) => check_gym_loop(&days, &again, &itself),
        (Err(why), _) | (_, Err(why)) => CheckRun { violations: vec![violation(BROKEN, why)], ..CheckRun::default() },
    };
    let each = took / (2.0 * days.len() as f64);
    run.arith.push(("time".to_owned(), format!("{:.1} ms for one dispatcher's day, in this build", 1_000.0 * each)));
    run
}

/// The tests of `crates/fconc-world/tests/rules.rs` that GATE-DSP-INVAR-01 needs: the five properties on 10,000 random
/// days, every small case under four dispatchers, the four limits of the finite engines, and the checks of the
/// checkers.
pub const RULES: [&str; 22] = [
    "conservation_and_every_rule_the_log_shows",
    "progress",
    "time_shift",
    "renaming",
    "no_foresight_and_the_futures_do_differ",
    "every_rule_holds_where_sites_test_the_slump",
    "every_rule_holds_with_larger_trucks",
    "every_rule_holds_where_sites_are_late",
    "every_rule_holds_on_supplied_days",
    "every_rule_holds_while_the_dispatcher_thinks",
    "full_days_keep_the_rules",
    "every_small_case_nearest",
    "every_small_case_rolling",
    "every_small_case_punctual",
    "every_small_case_eager",
    "fx_dsp_fit_02_a_stop_ahead_holds_nothing_back",
    "fx_dsp_fit_03_trouble_at_one_plant_stays_there",
    "fx_dsp_fit_04_refused_concrete_does_not_keep_its_truck",
    "fx_dsp_fit_05_a_refused_action_changes_nothing",
    "a_dispatcher_that_peeks_is_caught",
    "the_auditor_and_the_finite_engine_refuse_changed_logs",
    "a_failure_is_shrunk_to_its_smallest_day",
];

/// The tests of `crates/fconc-world/tests/loads.rs` that GATE-TWIN-LOAD-01 needs: equal output from the Python
/// reference, the numbers the sources print, FX-TWIN-LOAD-01, the dispatcher's lack of influence, and a rerun.
pub const LOADS: [&str; 6] = [
    "tickets_and_readings_equal_the_reference",
    "eight_more_days_have_equal_digests",
    "printed_numbers_come_back",
    "what_nobody_measured_is_unknown",
    "a_dispatcher_changes_only_the_times",
    "one_seed_gives_the_same_bytes_twice",
];

/// The tests of `crates/fconc-world/tests/toy_days.rs` that GATE-DSP-CEIL-01 needs: both optima, the rent floor, the
/// Python reference, floors under their optima, the capped solve, no bias in any state, the alarm, FX-DSP-PEEK-01 and
/// FX-DSP-CEIL-01.
pub const TOY_DAYS: [&str; 10] = [
    "both_optima",
    "the_rent_floor",
    "fixed_days_equal_the_reference",
    "the_exact_value_leaves_no_luck",
    "no_floor_is_above_its_optimum",
    "a_capped_solve_stays_below",
    "the_surprise_averages_nothing_in_any_state",
    "wrong_odds_are_caught",
    "a_floor_must_know_what_the_pours_share",
    "the_alarm_is_quiet_for_the_honest_and_catches_the_cheat",
];

/// One day against its ceiling: what every built-in dispatcher made of it.
#[derive(Clone, Copy, Debug)]
pub struct Limited {
    /// The day.
    pub seed: u64,
    /// Its ceiling, in twelfths of a cent.
    pub ceiling: i64,
    /// Money, and bad luck in twelfths of a cent, in the order of `fconc_world::policy::BUILT_IN`.
    pub each: [(Money, i64); BUILT_IN.len()],
}

/// Plays each day with every built-in dispatcher, and keeps the money and the limits.
///
/// # Errors
///
/// The first action that the rules do not allow.
pub fn play_limits(seeds: Range<u64>) -> Result<Vec<Limited>, String> {
    let [(_, nearest), (_, rolling), (_, punctual)] = BUILT_IN;
    let keep = |games: [&Game; 3]| {
        let day = games[0].day();
        let each = games.map(|game| (score(day, game.log()), bad_luck(day, game.log())));
        Limited { seed: day.seed, ceiling: ceiling(day), each }
    };
    each(seeds.map(Day::new), [&nearest, &rolling, &punctual], keep, &KernelCtl::free()).map_err(|why| why.to_string())
}

/// GATE-DSP-CEIL-01 over what the test run printed, and the reported days.
#[must_use]
pub fn check_day_ceiling(printed: &Result<String, String>, played: &Result<Vec<Limited>, String>) -> CheckRun {
    let mut run = check_named(TOY_NOT_RUN, "toy days", &TOY_DAYS, printed);
    let played = match played {
        Ok(played) => played,
        Err(why) => {
            run.violations.push(violation(NO_DAYS, why.clone()));
            return run;
        }
    };
    if !REPORTED.eq(played.iter().map(|day| day.seed)) {
        let detail = format!("{} days were played; the report is of {REPORTED:?}", played.len());
        run.violations.push(violation(NO_DAYS, detail));
        return run;
    }
    for Limited { seed, ceiling, each } in played {
        for ((name, _), (money, luck)) in BUILT_IN.iter().zip(each) {
            let over = TWELFTHS * money.total() + luck - ceiling;
            if over > 0 {
                let detail =
                    format!("day {seed}, {name}: {over} twelfths of a cent, with every drawn time at its mean");
                run.violations.push(violation(ABOVE, detail));
            }
        }
    }
    let n = played.len() as i128;
    let top: i128 = played.iter().map(|day| i128::from(day.ceiling)).sum();
    for (who, (name, _)) in BUILT_IN.iter().enumerate() {
        let earned: i128 = played.iter().map(|day| i128::from(day.each[who].0.total())).sum();
        if i128::from(TWELFTHS) * earned > top {
            let detail = format!("{name}: {earned} cents in all, and the ceilings add up to {top} twelfths of a cent");
            run.violations.push(violation(ABOVE, detail));
        }
        // |mean| ≤ 3 standard errors, squared and cleared of fractions.
        let luck: Vec<i128> = played.iter().map(|day| i128::from(day.each[who].1)).collect();
        let (sum, squares) = (luck.iter().sum::<i128>(), luck.iter().map(|x| x * x).sum::<i128>());
        let spread = n * squares - sum * sum;
        if sum * sum * (n - 1) > 9 * spread {
            let detail = format!("{name}: {sum} twelfths of a cent over {n} days, more than 3 standard errors from 0");
            run.violations.push(violation(LEANS, detail));
        }
    }
    // How far each of the others goes from the first one to the ceiling.
    let mut said = String::new();
    for (who, (name, _)) in BUILT_IN.iter().enumerate().skip(1) {
        let pair = |day: &Limited| {
            let [(first, bad), (second, worse)] = [day.each[0], day.each[who]];
            ((day.seed, [first, second]), (day.ceiling, [bad, worse]))
        };
        let (days, limits): (Vec<_>, Vec<_>) = played.iter().map(pair).unzip();
        let Some(found) = reach(&days, &limits) else { continue };
        if said.is_empty() {
            let (first, luck) = (BUILT_IN[0].0, found.bad_luck[0]);
            said = format!("cents a day over {n} days: ceiling {}, bad luck of {first} {luck}", found.ceiling);
        }
        let share = found.share.map_or("none".to_owned(), |share| format!("{share}%"));
        said += &format!(
            "; {name} goes {share} of the way from {} to it, with bad luck {}",
            BUILT_IN[0].0, found.bad_luck[1]
        );
    }
    run.arith.push(("ceiling".to_owned(), format!("{said}. The ceiling leaves out all waiting, so it is loose")));
    run
}

/// Runs one test file of `fconc-world`: everything it printed, whether it passed or not.
///
/// # Errors
///
/// When cargo cannot start.
pub fn run_tests(root: &Path, file: &str) -> Result<String, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let args = ["test", "--locked", "-j", "1", "-p", "fconc-world", "--test", file];
    let out = std::process::Command::new(cargo).args(args).current_dir(root).output();
    let out = out.map_err(|e| format!("cargo could not start: {e}"))?;
    Ok(format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

/// GATE-DSP-INVAR-01 over what the test run printed.
#[must_use]
pub fn check_day_rules(printed: &Result<String, String>) -> CheckRun {
    check_named(NOT_RUN, "rules", &RULES, printed)
}

/// GATE-TWIN-LOAD-01 over what the test run printed.
#[must_use]
pub fn check_twin_load(printed: &Result<String, String>) -> CheckRun {
    check_named(LOAD_NOT_RUN, "loads", &LOADS, printed)
}

/// Requires `test NAME ... ok` for every name.
pub(crate) fn check_named(
    missing: (&'static str, &'static str, i32),
    what: &str,
    names: &[&'static str],
    printed: &Result<String, String>,
) -> CheckRun {
    let mut run = CheckRun::default();
    let text = match printed {
        Ok(text) => text,
        Err(why) => {
            run.violations.push(violation(missing, why.clone()));
            return run;
        }
    };
    for name in names {
        let said = text.lines().find_map(|line| line.strip_prefix(&format!("test {name} ... ")[..]));
        match said {
            Some("ok") => run.step(name, "ok"),
            _ => run.violations.push(violation(missing, format!("{name}: {}", said.unwrap_or("not in the output")))),
        }
    }
    let passed = names.len() - run.violations.len();
    run.arith.push((what.to_owned(), format!("{passed} of {} passed; pass rule: all", names.len())));
    run
}
