//! GATE-LOOP-01 on the 200 reported days, GATE-DSP-INVAR-01 on a test run's output, and each way they must fail.

use fconc_world::play::What;
use xtask::loop_gate::{
    LOADS, REPORTED, RULES, TOY_DAYS, check_day_ceiling, check_day_rules, check_gym_loop, check_twin_load, play_days,
    play_itself, play_limits,
};

fn failures(run: &xtask::CheckRun) -> Vec<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

#[test]
fn the_reported_days_pass_and_every_planted_failure_is_named() {
    let days = play_days(REPORTED).unwrap();
    let itself = play_itself(REPORTED).unwrap();
    let run = check_gym_loop(&days, &days, &itself);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);

    // One day short, in the run and in its repeat.
    let run = check_gym_loop(&days[1..], &days[1..], &itself[1..]);
    assert_eq!(failures(&run), ["ReportedDaysMissing"]);

    // One second of one event differs in the repeat.
    let mut again = days.clone();
    again[7][1].log[40].at += 1;
    let run = check_gym_loop(&days, &again, &itself);
    assert_eq!(failures(&run), ["RerunDiffers"]);
    assert!(run.violations[0].detail.contains("Some(10007)"), "{}", run.violations[0].detail);

    // One cent between a dispatcher and itself, on one day.
    let mut apart = itself.clone();
    apart[3].1[1].trucks -= 1;
    let run = check_gym_loop(&days, &days, &apart);
    assert_eq!(failures(&run), ["DiffersFromItself"]);
    assert!(run.violations[0].detail.contains("[10003]"), "{}", run.violations[0].detail);

    // The second dispatcher meets an order one minute later than the first does.
    let mut other = days.clone();
    other[5][1].day.orders[0].called += 60;
    assert_eq!(failures(&check_gym_loop(&other, &other, &itself)), ["ChoicesChangedTheWorld"]);

    // A wash that took a second longer under the second dispatcher: no money hangs on it, only the draw.
    let mut slower = days.clone();
    let log = &mut slower[9][1].log;
    log.iter_mut().find(|event| event.what == What::Washed && event.load == Some(0)).unwrap().at += 1;
    let run = check_gym_loop(&slower, &slower, &itself);
    assert_eq!(failures(&run), ["ChoicesChangedTheWorld"]);
    assert!(run.violations[0].detail.contains("day 10009") && run.violations[0].detail.contains("wash"));

    // A cent that no event explains, and an event that no cent explains.
    let mut rich = days.clone();
    rich[11][0].money.sales += 1;
    assert_eq!(failures(&check_gym_loop(&rich, &rich, &itself)), ["MoneyNotInTheLog"]);
    let mut unpaid = days.clone();
    let log = &mut unpaid[12][0].log;
    let back = log.iter().rposition(|event| event.what == What::Back).unwrap();
    log[back].at += 3_600;
    assert_eq!(failures(&check_gym_loop(&unpaid, &unpaid, &itself)), ["MoneyNotInTheLog"]);

    // No day at all.
    let run = check_gym_loop(&[], &[], &[]);
    assert_eq!(failures(&run), ["ReportedDaysMissing", "ChoicesChangedTheWorld"]);
}

#[test]
fn a_rule_that_failed_was_ignored_or_never_ran_is_named() {
    let printed: String = RULES.iter().map(|rule| format!("test {rule} ... ok\n")).collect();
    let run = check_day_rules(&Ok(printed.clone()));
    assert!(run.violations.is_empty(), "{:?}", run.violations);

    let failed = printed.replace("test progress ... ok", "test progress ... FAILED");
    let ignored = printed.replace("test renaming ... ok", "test renaming ... ignored");
    let renamed = printed.replace("test time_shift ... ok", "test time_shift_and_more ... ok");
    for (output, rule) in [(failed, "progress: FAILED"), (ignored, "renaming: ignored"), (renamed, "time_shift: not")] {
        let run = check_day_rules(&Ok(output));
        assert_eq!(failures(&run), ["RuleNotChecked"]);
        assert!(run.violations[0].detail.starts_with(rule), "{}", run.violations[0].detail);
    }
    assert_eq!(failures(&check_day_rules(&Ok("running 0 tests\n".to_owned()))).len(), RULES.len());
    assert_eq!(failures(&check_day_rules(&Err("cargo could not start".to_owned()))), ["RuleNotChecked"]);
}

#[test]
fn a_load_test_that_failed_or_never_ran_is_named() {
    let printed: String = LOADS.iter().map(|name| format!("test {name} ... ok\n")).collect();
    let run = check_twin_load(&Ok(printed.clone()));
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let failed = printed.replace("test printed_numbers_come_back ... ok", "test printed_numbers_come_back ... FAILED");
    let run = check_twin_load(&Ok(failed));
    assert_eq!(failures(&run), ["LoadNotChecked"]);
    assert!(run.violations[0].detail.starts_with("printed_numbers_come_back: FAILED"));
    assert_eq!(failures(&check_twin_load(&Ok("running 0 tests\n".to_owned()))).len(), LOADS.len());

    // The names are those of the test file, so a renamed test cannot leave the gate waiting for one that is gone.
    let source = include_str!("../../crates/fconc-world/tests/loads.rs");
    for name in LOADS {
        assert!(source.contains(&format!("#[test]\nfn {name}() {{")), "{name}");
    }
}

#[test]
fn a_profit_above_the_ceiling_and_luck_that_leans_are_named() {
    let names: String = TOY_DAYS.iter().map(|name| format!("test {name} ... ok\n")).collect();
    let printed = Ok(names.clone());
    let played = play_limits(REPORTED);
    let run = check_day_ceiling(&printed, &played);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let (_, said) = run.arith.iter().find(|(name, _)| name == "ceiling").expect("the ceiling is in the record");
    // The numbers that `reference/ceiling.py` gives for these days.
    assert!(said.contains("ceiling 5398127.59,") && said.contains("rolling goes 48.23% of"), "{said}");
    assert!(said.contains("punctual goes 69.15% of"), "{said}");

    let days = played.expect("every dispatcher keeps the rules");
    let mut above = days.clone();
    above[7].ceiling = 0;
    assert_eq!(failures(&check_day_ceiling(&printed, &Ok(above))), ["AboveTheCeiling"; 3]);
    // A constant 200 dollars of bad luck a day, as if every mean were too short. The ceiling rises with it.
    let mut leaning = days.clone();
    for day in &mut leaning {
        day.ceiling += 240_000;
        for (_, luck) in &mut day.each {
            *luck += 240_000;
        }
    }
    assert_eq!(failures(&check_day_ceiling(&printed, &Ok(leaning))), ["LuckDoesNotAverageOut"; 3]);
    let short = days[1..].to_vec();
    assert_eq!(failures(&check_day_ceiling(&printed, &Ok(short))), ["ReportedDaysMissing"]);
    assert_eq!(failures(&check_day_ceiling(&printed, &Err("day 3".to_owned()))), ["ReportedDaysMissing"]);

    let failed = names.replace("test both_optima ... ok", "test both_optima ... FAILED");
    assert_eq!(failures(&check_day_ceiling(&Ok(failed), &Ok(days))), ["ToyDayNotChecked"]);
    let source = include_str!("../../crates/fconc-world/tests/toy_days.rs");
    for name in TOY_DAYS {
        assert!(source.contains(&format!("fn {name}()")), "{name}");
    }
}
