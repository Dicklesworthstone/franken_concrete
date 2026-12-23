//! The calibration report against the numbers that the plan prints, and what it refuses. `fconc-cli`'s tests compare it
//! with the Python reference, and `xtask check-post` measures how often its alarm goes off.

use fconc_core::refusal::RefusalCode;
use fconc_ledger::forecast_registry::calibration::{
    CERTAIN, Cell, Judged, Method, MonitorSpec, Period, Promise, START, Stratum, Unusable, Verdict, report,
};

fn promise(strata: &[&str], least: usize) -> Promise {
    Promise {
        level: 800_000,
        confidence: 900_000,
        least_periods: least,
        independent_periods: false,
        strata: strata.iter().map(|name| Stratum { name: (*name).into(), least_periods: least }).collect(),
        monitor: None,
        claim: None,
    }
}

fn spec() -> MonitorSpec {
    MonitorSpec {
        filtration: "all earlier periods".into(),
        increments: "the share held, less the promised one".into(),
        budget: 10_000,
        instance: 1,
        restart: "the next instance".into(),
    }
}

/// One period after the other, none overlapping.
fn periods(rows: &[&[Cell]]) -> Vec<Period> {
    (0..)
        .zip(rows)
        .map(|(n, cells)| Period { issued_us: 10 * n, resolved_us: Some(10 * n + 10), cells: cells.to_vec() })
        .collect()
}

fn cell(stratum: usize, held: u64, of: u64) -> Cell {
    Cell { stratum, held, of }
}

/// `held` of `n` periods with one outcome each.
fn singles(held: usize, n: usize) -> Vec<Period> {
    let rows: Vec<[Cell; 1]> = (0..n).map(|at| [cell(0, u64::from(at < held), 1)]).collect();
    periods(&rows.iter().map(<[Cell; 1]>::as_slice).collect::<Vec<_>>())
}

fn code(result: Result<impl Sized, Unusable>) -> Option<u16> {
    result.err().expect("a refusal").code.map(RefusalCode::number)
}

#[test]
fn the_plans_intervals_for_twenty_outcomes() {
    // Plan P3A: 16 of 20 leaves 0.599 to 0.929 at 90%, and 17 of 20 leaves 0.656 to 0.958.
    for (held, low, high) in [(16, 599_000, 929_000), (17, 656_000, 958_000)] {
        let found = report(&promise(&[], 20), &singles(held, 20)).unwrap();
        let Judged { verdict, method, interval, .. } = found.whole;
        assert_eq!((verdict, method), (Verdict::Calibrated, Method::ClopperPearson));
        assert!((interval.0 - low).abs() <= 600 && (interval.1 - high).abs() <= 600, "{held}: {interval:?}");
    }
}

#[test]
fn few_outcomes_settle_nothing_and_five_misses_do() {
    let verdict = |held, n| report(&promise(&[], 20), &singles(held, n)).unwrap().verdict;
    assert_eq!(verdict(0, 0), Verdict::InsufficientEvidence);
    assert_eq!(verdict(8, 10), Verdict::InsufficientEvidence);
    assert_eq!(verdict(0, 5), Verdict::Miscalibrated);
    assert_eq!(report(&promise(&[], 20), &singles(0, 0)).unwrap().whole.interval, (0, 1_000_000));
    // The largest report: the exact arithmetic runs on numbers of some 20,000 bits.
    let whole = report(&promise(&[], 20), &singles(819, 1_024)).unwrap().whole;
    assert_eq!(whole.verdict, Verdict::Calibrated);
    assert!(whole.interval.1 - whole.interval.0 < 45_000, "{:?}", whole.interval);
}

#[test]
fn right_on_average_and_wrong_in_one_stratum_is_miscalibrated() {
    let rows: Vec<[Cell; 2]> = (0..90).map(|n| [cell(0, 19 - n % 2, 20), cell(1, 13 + n % 2, 20)]).collect();
    let rows: Vec<&[Cell]> = rows.iter().map(<[Cell; 2]>::as_slice).collect();
    let found = report(&promise(&["mild", "hot"], 20), &periods(&rows)).unwrap();
    assert_eq!(found.whole.verdict, Verdict::Calibrated);
    assert_eq!(found.strata[1].verdict, Verdict::Miscalibrated);
    assert!(found.strata[1].interval.1 < 800_000, "{:?}", found.strata[1]);
    assert_eq!(found.verdict, Verdict::Miscalibrated);
}

#[test]
fn the_whole_counts_where_each_stratum_is_too_thin() {
    let rows: Vec<[Cell; 1]> = (0..96).map(|n| [cell(n % 4, 74 - n as u64 % 5, 100)]).collect();
    let rows: Vec<&[Cell]> = rows.iter().map(<[Cell; 1]>::as_slice).collect();
    let found = report(&promise(&["winter", "spring", "summer", "autumn"], 20), &periods(&rows)).unwrap();
    assert!(found.strata.iter().all(|row| row.verdict == Verdict::Calibrated), "{:?}", found.strata);
    assert_eq!((found.whole.verdict, found.verdict), (Verdict::Miscalibrated, Verdict::Miscalibrated));
}

#[test]
fn what_follows_an_open_period_does_not_count() {
    let mut rows = singles(30, 30);
    rows[25].resolved_us = None;
    let mut asked = promise(&[], 20);
    asked.monitor = Some(spec());
    assert_eq!(code(report(&asked, &rows)), Some(217), "the periods after it were forecast without its outcome");
    asked.independent_periods = true;
    let found = report(&asked, &rows).unwrap();
    assert_eq!((found.whole.periods, found.whole.open, found.whole.held), (25, 5, 25));
    assert_eq!(found.monitor.unwrap().periods, 25);
}

#[test]
fn a_monitor_needs_all_its_parts() {
    let rows = singles(16, 20);
    let with = |change: &dyn Fn(&mut MonitorSpec)| {
        let mut asked = promise(&[], 20);
        let mut monitor = spec();
        change(&mut monitor);
        asked.monitor = Some(monitor);
        report(&asked, &rows)
    };
    let alarm = with(&|_| ()).unwrap().monitor.unwrap();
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
}

#[test]
fn an_overstated_claim_is_refused() {
    let claimed = |claim, held, n| {
        let mut asked = promise(&[], 20);
        asked.claim = Some(claim);
        report(&asked, &singles(held, n)).map(|found| found.verdict)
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
    assert!(changed(&|rows| rows[4].cells.push(cell(0, 1, 1))), "a stratum twice");
    assert!(refused(&promise(&["a", "a"], 20), &good), "two strata of one name");
    assert!(refused(&promise(&[""], 20), &good), "a stratum without a name");
    assert!(refused(&Promise { level: 1_000_000, ..promise(&[], 20) }, &good), "a certain forecast");
    assert!(refused(&promise(&[], 20), &singles(1, 1_025)), "too many periods");
}
