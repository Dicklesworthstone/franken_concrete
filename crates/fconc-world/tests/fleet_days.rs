//! `archive/twin/fleet/days.csv` holds what this engine plays (plan §44.43, BD-130).

use fconc_world::fleet::{COLUMNS, keys, row};
use std::collections::BTreeMap;

const DAYS: &str = include_str!("../../../archive/twin/fleet/days.csv");

/// The file has every day of the program and no other, and a sample of them is played again.
#[test]
fn the_file_holds_the_days_that_the_engine_plays() {
    let mut lines = DAYS.lines();
    assert_eq!(lines.next(), Some(COLUMNS));
    let (lines, keys): (Vec<&str>, _) = (lines.collect(), keys());
    assert_eq!(lines.len(), keys.len());
    for (line, (dispatcher, busy, trucks, seed)) in lines.iter().zip(&keys) {
        let day = format!("{dispatcher},{busy},{trucks},{seed},");
        assert!(line.starts_with(&day), "{line} is not day {day}");
    }
    let mut levels = BTreeMap::new();
    for (line, key) in lines.iter().zip(keys).step_by(311) {
        assert_eq!(*line, row(key));
        *levels.entry((key.0, key.1)).or_insert(0) += 1;
    }
    assert_eq!(levels.len(), 28, "every dispatcher and level of demand is in the sample: {levels:?}");
}

/// Days without work pay every driver for one shift, and trucks that never leave are not out.
#[test]
fn an_idle_driver_is_paid_for_a_shift() {
    let day = |trucks| -> Vec<i64> {
        row(("punctual", 20, trucks, 201)).split(',').skip(1).map(|cell| cell.parse().unwrap()).collect()
    };
    let (few, many) = (day(8), day(60));
    let [paid, road, poured] = [6, 7, 8];
    assert!(few[paid] >= 8 * 8 * 3600 && many[paid] >= 60 * 8 * 3600);
    assert!(many[road] < many[paid] / 4, "{many:?}");
    assert!(many[poured] >= few[poured], "more trucks pour no less");
}
