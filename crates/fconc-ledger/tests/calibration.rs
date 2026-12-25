//! The calibration report against the numbers that the plan prints, and what it refuses. `fconc-cli`'s tests compare it
//! with the Python reference, and `xtask check-post` measures how often its alarm goes off.

use fconc_core::refusal::RefusalCode;
use fconc_ledger::forecast_registry::calibration::{
    CERTAIN, Cell, Fault, Judged, Losses, MAX_LAGS, MAX_LOSS, MAX_PERIODS, Method, MonitorSpec, Period, Promise, START,
    Stratum, Unusable, Verdict, Watch, report,
};

/// An 80% range.
fn promise(strata: &[&str], least: usize) -> Promise {
    Promise {
        quantiles: Vec::new(),
        level: 800_000,
        confidence: 900_000,
        least_periods: least,
        independent_periods: false,
        strata: strata.iter().map(|name| Stratum { name: (*name).into(), least_periods: least }).collect(),
        lags: None,
        support: None,
        monitors: Vec::new(),
        claim: None,
    }
}

/// The same range by its two ends, with the middle.
fn quantiles() -> Promise {
    Promise { quantiles: vec![100_000, 500_000, 900_000], ..promise(&[], 20) }
}

fn spec(watches: Watch, instance: i128) -> MonitorSpec {
    MonitorSpec {
        watches,
        filtration: "all earlier periods".into(),
        increments: "the share seen, less the promised one".into(),
        budget: 10_000,
        instance,
        restart: "the next instance".into(),
    }
}

/// One period after the other, none overlapping.
fn periods(rows: impl IntoIterator<Item = Vec<Cell>>) -> Vec<Period> {
    (0..).zip(rows).map(|(n, cells)| Period { issued_us: 10 * n, resolved_us: Some(10 * n + 10), cells }).collect()
}

/// `held` of `n` periods with one outcome each.
fn singles(held: usize, n: usize) -> Vec<Period> {
    periods((0..n).map(|at| vec![Cell::range(0, u64::from(at < held), 1)]))
}

/// Outcomes below the three quantiles, and at or below them.
fn lines(of: u64, under: [u64; 3], up_to: [u64; 3]) -> Cell {
    let lines = [0, 1, 2].map(|n| [under[n], up_to[n]]).to_vec();
    Cell { stratum: 0, of, held: up_to[2] - under[0], lines, losses: None }
}

fn code(result: Result<impl Sized, Unusable>) -> Option<u16> {
    result.err().expect("a refusal").code.map(RefusalCode::number)
}

#[test]
fn the_plans_intervals_for_twenty_outcomes() {
    // Plan P3A: 16 of 20 leaves 0.599 to 0.929 at 90%, and 17 of 20 leaves 0.656 to 0.958.
    for (held, low, high) in [(16, 599_000, 929_000), (17, 656_000, 958_000)] {
        let found = report(&promise(&[], 20), &singles(held, 20)).unwrap();
        let Judged { verdict, method, range, .. } = found.whole;
        assert_eq!((verdict, method), (Verdict::Calibrated, Method::ClopperPearson));
        let (from, to) = range.interval.expect("one share fits");
        assert!((from - low).abs() <= 600 && (to - high).abs() <= 600, "{held}: {from} to {to}");
    }
}

#[test]
fn few_outcomes_settle_nothing_and_five_misses_do() {
    let verdict = |held, n| report(&promise(&[], 20), &singles(held, n)).unwrap().verdict;
    assert_eq!(verdict(0, 0), Verdict::InsufficientEvidence);
    assert_eq!(verdict(8, 10), Verdict::InsufficientEvidence);
    assert_eq!(verdict(0, 5), Verdict::Miscalibrated);
    assert_eq!(report(&promise(&[], 20), &singles(0, 0)).unwrap().whole.range.interval, Some((0, 1_000_000)));
    // The largest report: the exact arithmetic runs on numbers of some 20,000 bits.
    let whole = report(&promise(&[], 20), &singles(819, 1_024)).unwrap().whole;
    assert_eq!(whole.verdict, Verdict::Calibrated);
    let (low, high) = whole.range.interval.expect("one share fits");
    assert!(high - low < 45_000, "{low} to {high}");
}

#[test]
fn right_on_average_and_wrong_in_one_stratum_is_miscalibrated() {
    let rows = periods((0..90).map(|n| vec![Cell::range(0, 19 - n % 2, 20), Cell::range(1, 13 + n % 2, 20)]));
    let found = report(&promise(&["mild", "hot"], 20), &rows).unwrap();
    assert_eq!(found.whole.verdict, Verdict::Calibrated);
    let faults = [&found.strata[0], &found.strata[1]].map(|row| row.range.fault);
    assert_eq!(faults, [Some(Fault::TooWide), Some(Fault::TooNarrow)]);
    assert!(found.strata[1].range.interval.is_some_and(|(_, high)| high < 800_000), "{:?}", found.strata[1]);
    assert_eq!(found.verdict, Verdict::Miscalibrated);
}

#[test]
fn the_whole_counts_where_each_stratum_is_too_thin() {
    let rows = periods((0..96).map(|n| vec![Cell::range(n % 4, [70, 84, 66, 88, 72][n % 5], 100)]));
    let found = report(&promise(&["winter", "spring", "summer", "autumn"], 20), &rows).unwrap();
    assert!(found.strata.iter().all(|row| row.verdict == Verdict::Calibrated), "{:?}", found.strata);
    assert_eq!((found.whole.verdict, found.verdict), (Verdict::Miscalibrated, Verdict::Miscalibrated));
}

#[test]
fn quantiles_show_that_all_forecasts_are_too_high() {
    // Of 20 outcomes 4 lie below the lowest quantile and none above the highest: the range holds 80%, as promised.
    let rows = periods((0..90).map(|_| vec![lines(20, [4, 14, 20], [4, 14, 20])]));
    let asked = Promise { monitors: vec![spec(Watch::Range, 1), spec(Watch::Side, 2)], ..quantiles() };
    let found = report(&asked, &rows).unwrap();
    assert_eq!((found.verdict, found.whole.range.fault), (Verdict::Miscalibrated, None));
    assert_eq!(found.whole.range.verdict, Verdict::Calibrated);
    assert!(found.whole.quantiles.iter().all(|line| line.fault == Some(Fault::TooHigh)), "{:?}", found.whole);
    let fired = [found.monitors[0].fired.is_some(), found.monitors[1].fired.is_some()];
    assert_eq!(fired, [false, true], "only the monitor of the side can see it");
    // An outcome on the quantile counts as at it: 2 below and 14 at or below leave room for 10 of 20.
    let rows = periods((0..90).map(|_| vec![lines(20, [2, 2, 18], [2, 14, 18])]));
    assert_eq!(report(&quantiles(), &rows).unwrap().verdict, Verdict::Calibrated);
}

#[test]
fn a_right_forecast_in_steps_is_not_called_too_wide() {
    // The outcomes 0 to 9 are equally likely, and 0, 4 and 8 are the quantiles. So 90% lie in the range with its ends
    // and 70% strictly inside: the promised 80% is between the two.
    let asked = Promise { monitors: vec![spec(Watch::Range, 1)], ..quantiles() };
    let told = |under, up_to| report(&asked, &periods((0..150).map(|_| vec![lines(10, under, up_to)]))).unwrap();
    let right = told([0, 4, 8], [1, 5, 9]);
    assert_eq!((right.verdict, right.monitors[0].fired), (Verdict::Calibrated, None));
    assert_eq!((right.whole.range.under, right.whole.range.up_to), (1_050, 1_350));
    for (under, up_to, fault) in [([0, 4, 10], [1, 5, 10], Fault::TooWide), ([2, 4, 8], [3, 5, 9], Fault::TooNarrow)] {
        let wrong = told(under, up_to);
        assert_eq!((wrong.whole.range.fault, wrong.monitors[0].fired.is_some()), (Some(fault), true));
    }
    // Both ends in one place, which half of the outcomes hit: nothing is strictly inside.
    let point = told([2, 2, 2], [7, 7, 7]).whole.range;
    assert_eq!((point.under, point.up_to, point.fault), (0, 750, Some(Fault::TooNarrow)));
}

#[test]
fn a_share_that_changed_leaves_no_interval() {
    let rows = periods((0..240).map(|n| vec![Cell::range(0, if n < 120 { 17 } else { 4 }, 20)]));
    let range = report(&promise(&[], 20), &rows).unwrap().whole.range;
    assert_eq!((range.verdict, range.fault, range.interval), (Verdict::Miscalibrated, Some(Fault::Unsteady), None));
}

#[test]
fn losses_by_hand() {
    // Four periods of two forecasts. The baseline loses 1, 3, 1 and 3 more a forecast, so the mean is 2.
    // With one lag: 2 × 4 × 1 + 2 × 1 × (−3) = 2, over 4 × 4 × 2 = 32, which is 1/16. Its root is 0.25.
    let cell = |gain: i128| Cell {
        losses: Some(Losses { width: 6 * CERTAIN, loss: 2 * CERTAIN, baseline_loss: (2 + 2 * gain) * CERTAIN }),
        ..Cell::range(0, 2, 2)
    };
    let rows = periods([1, 3, 1, 3].map(|gain| vec![cell(gain)]));
    let asked = Promise { lags: Some(1), ..promise(&[], 20) };
    let score = report(&asked, &rows).unwrap().whole.score.expect("the cells have losses");
    let means = Losses { width: 3 * CERTAIN, loss: CERTAIN, baseline_loss: 3 * CERTAIN };
    assert_eq!((score.means, score.difference, score.standard_error), (means, 2 * CERTAIN, Some(CERTAIN / 4)));
    let short = report(&asked, &rows[..2]).unwrap().whole.score.expect("the cells have losses");
    assert_eq!((short.difference, short.standard_error), (2 * CERTAIN, None), "too few periods for an error");
    assert_eq!(report(&asked, &[]).unwrap().whole.score, None);
    assert_eq!(code(report(&promise(&[], 20), &rows)), None, "losses without a baseline");
    let bare = singles(1, 2);
    assert_eq!(code(report(&asked, &bare)), None, "a baseline without losses");

    // The largest sums: half of the periods gain all that is allowed, and then half lose it.
    let far = |gains: bool| Cell {
        losses: Some(Losses {
            width: 0,
            loss: if gains { 0 } else { 2 * MAX_LOSS },
            baseline_loss: if gains { 2 * MAX_LOSS } else { 0 },
        }),
        ..Cell::range(0, 2, 2)
    };
    let rows = periods((0..MAX_PERIODS).map(|n| vec![far(n < MAX_PERIODS / 2)]));
    let with = |lags| report(&Promise { lags: Some(lags), ..promise(&[], 20) }, &rows);
    let score = with(MAX_LAGS).unwrap().whole.score.expect("the cells have losses");
    assert_eq!((score.difference, score.standard_error), (0, Some(322_803_764_705_141)));
    assert_eq!(code(with(MAX_LAGS + 1)), None, "more lags than the sums can hold");
}

#[test]
fn support_is_the_share_of_outcomes_with_a_forecast() {
    let with = |asked, forecast| {
        report(&Promise { support: Some((asked, forecast)), ..promise(&[], 20) }, &singles(16, 20))
            .map(|found| found.support)
    };
    assert_eq!(with(40, 30), Ok(Some(750_000)));
    for (asked, forecast) in [(40, 19), (30, 40), (0, 0)] {
        assert_eq!(code(with(asked, forecast)), None, "{forecast} of {asked}");
    }
}

#[test]
fn what_follows_an_open_period_does_not_count() {
    let mut rows = singles(30, 30);
    rows[25].resolved_us = None;
    let mut asked = Promise { monitors: vec![spec(Watch::Range, 1)], ..promise(&[], 20) };
    assert_eq!(code(report(&asked, &rows)), Some(217), "the periods after it were forecast without its outcome");
    asked.independent_periods = true;
    let found = report(&asked, &rows).unwrap();
    assert_eq!((found.whole.periods, found.whole.open, found.whole.range.under), (25, 5, 25));
    assert_eq!(found.monitors[0].periods, 25);
}

#[test]
fn a_monitor_needs_all_its_parts() {
    let rows = singles(16, 20);
    let with = |change: &dyn Fn(&mut MonitorSpec)| {
        let mut monitor = spec(Watch::Range, 1);
        change(&mut monitor);
        report(&Promise { monitors: vec![monitor], ..promise(&[], 20) }, &rows)
    };
    let alarm = with(&|_| ()).unwrap().monitors[0];
    assert_eq!((alarm.budget, alarm.fired), (CERTAIN / 200, None), "the first instance gets half of 0.01");
    assert!(alarm.highest >= START);
    let changes: [&dyn Fn(&mut MonitorSpec); 6] = [
        &|m| m.filtration.clear(),
        &|m| m.increments = " ".into(),
        &|m| m.restart.clear(),
        &|m| m.budget = 0,
        &|m| m.instance = 0,
        &|m| (m.budget, m.instance) = (1, 100), // a share of 1 in 10 billion
    ];
    for change in changes {
        assert_eq!(code(with(change)), Some(248));
    }
    assert_eq!(code(with(&|m| m.watches = Watch::Side)), None, "a range has no side");
    let two = |second: MonitorSpec| {
        code(report(&Promise { monitors: vec![spec(Watch::Range, 1), second], ..promise(&[], 20) }, &rows))
    };
    assert_eq!(two(spec(Watch::Range, 1)), Some(248), "one budget spent twice");
    assert_eq!(two(MonitorSpec { budget: 20_000, ..spec(Watch::Range, 2) }), Some(248), "two budgets of one program");
}

#[test]
fn an_overstated_claim_is_refused() {
    let claimed = |claim, held, n| {
        report(&Promise { claim: Some(claim), ..promise(&[], 20) }, &singles(held, n)).map(|found| found.verdict)
    };
    assert_eq!(claimed(Verdict::Calibrated, 16, 20), Ok(Verdict::Calibrated));
    assert_eq!(claimed(Verdict::InsufficientEvidence, 16, 20), Ok(Verdict::Calibrated));
    assert_eq!(code(claimed(Verdict::Calibrated, 8, 10)), Some(247), "too few outcomes");
    assert_eq!(code(claimed(Verdict::Calibrated, 0, 20)), Some(247));
    assert_eq!(code(claimed(Verdict::Miscalibrated, 16, 20)), Some(247));
}

#[test]
fn a_document_of_the_wrong_shape_has_no_code() {
    let good = singles(16, 20);
    let refused = |asked: &Promise, rows: &[Period]| code(report(asked, rows)).is_none();
    let changed = |change: &dyn Fn(&mut Vec<Period>)| {
        let mut rows = good.clone();
        change(&mut rows);
        refused(&promise(&[], 20), &rows)
    };
    assert!(changed(&|rows| rows.swap(3, 4)), "out of order");
    assert!(changed(&|rows| rows[4].issued_us = rows[3].issued_us), "two at one time");
    assert!(changed(&|rows| rows[4].resolved_us = Some(rows[4].issued_us)), "known at once");
    assert!(changed(&|rows| rows[4].cells.clear()), "no outcomes");
    assert!(changed(&|rows| rows[4].cells[0].of = 0), "no outcomes in a stratum");
    assert!(changed(&|rows| rows[4].cells[0].held = 2), "more held than there are");
    assert!(changed(&|rows| rows[4].cells[0].stratum = 1), "an unknown stratum");
    assert!(changed(&|rows| rows[4].cells.push(Cell::range(0, 1, 1))), "a stratum twice");
    assert!(refused(&promise(&["a", "a"], 20), &good), "two strata of one name");
    assert!(refused(&promise(&[""], 20), &good), "a stratum without a name");
    assert!(refused(&Promise { level: 1_000_000, ..promise(&[], 20) }, &good), "a certain forecast");
    assert!(refused(&promise(&[], 20), &singles(1, 1_025)), "too many periods");
    assert!(refused(&quantiles(), &good), "no counts for the quantiles");
    let one = |cell| refused(&quantiles(), &periods([vec![cell]]));
    assert!(report(&quantiles(), &periods([vec![lines(9, [1, 5, 8], [1, 5, 8])]])).is_ok(), "the cell as it should be");
    assert!(one(lines(9, [1, 5, 4], [1, 5, 8])), "fewer below a higher quantile");
    assert!(one(lines(9, [1, 5, 8], [1, 4, 8])), "fewer at or below than below");
    assert!(one(lines(7, [1, 5, 8], [1, 5, 8])), "more below than there are");
    assert!(one(Cell { held: 3, ..lines(9, [1, 5, 8], [1, 5, 8]) }), "another number held");
    let levels = |levels: &[i128]| {
        let asked = Promise { quantiles: levels.to_vec(), ..quantiles() };
        refused(&asked, &periods([vec![lines(9, [1, 5, 8], [1, 5, 8])]]))
    };
    assert!(levels(&[100_000, 900_000, 500_000]), "levels out of order");
    assert!(levels(&[50_000, 500_000, 900_000]), "a range of 85% that says 80%");
}
