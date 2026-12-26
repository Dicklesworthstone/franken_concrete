//! The Rust engine and `reference/day.py` play the same days to the same log, to the second and the cent.

use fconc_world::day::{Day, Sizes};
use fconc_world::play::{Event, What};
use fconc_world::policy::{BUILT_IN, Dispatcher, play};
use fconc_world::score::score;
use std::fmt::Write as _;
use std::process::Command;

/// FNV-1a, 64 bits, over the log's lines.
fn digest(log: &[Event]) -> String {
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    for event in log {
        for byte in format!("{event}\n").bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3);
        }
    }
    format!("{hash:016x}")
}

fn dispatchers() -> [(&'static str, Box<dyn Dispatcher>); 3] {
    BUILT_IN.map(|(name, make)| (name, make()))
}

fn reference(args: &[&str]) -> String {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/reference/day.py");
    let out = Command::new("python3").args(["-I", script]).args(args).output().expect("python3 runs");
    assert!(out.status.success(), "day.py {args:?} failed:\n{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("day.py prints text")
}

/// Every event of one day, so that a difference shows where the two part.
#[test]
fn one_day_is_equal_line_by_line() {
    for (name, mut dispatcher) in dispatchers() {
        let game = play(Day::new(1), dispatcher.as_mut()).expect("every dispatcher keeps the rules");
        let expected = reference(&["play", "1", name]);
        let mut lines = expected.lines();
        for event in game.log() {
            assert_eq!(Some(event.to_string().as_str()), lines.next(), "{name}, day 1");
        }
        assert!(lines.next().is_some_and(|money| money.starts_with('{')), "{name}: the reference has more events");
    }
}

/// 40 more days by digest and total, every dispatcher.
#[test]
fn forty_days_have_equal_digests_and_money() {
    let mut ours = String::new();
    for seed in 2..42 {
        for (name, mut dispatcher) in dispatchers() {
            let game = play(Day::new(seed), dispatcher.as_mut()).expect("every dispatcher keeps the rules");
            let cents = score(game.day(), game.log()).total();
            writeln!(ours, "{seed} {name} {cents} {}", digest(game.log())).expect("a string takes text");
        }
    }
    assert_eq!(ours, reference(&["digests", "2", "40"]));
}

/// The same day up to a second, then another: the reference makes the same twin.
#[test]
fn a_day_with_another_future_is_equal_too() {
    for (time, other) in [(27_000, 7), (39_600, 8), (54_321, 9)] {
        for (name, mut dispatcher) in dispatchers() {
            let game = play(Day::with_other_future(3, time, other), dispatcher.as_mut()).expect("keeps the rules");
            let expected = reference(&["fork", "3", &time.to_string(), &other.to_string(), name]);
            assert_eq!(digest(game.log()), expected.trim(), "{name}, day 3 until {time}, then day {other}");
        }
    }
}

/// Days with late sites, alone, with US-sized orders, with the slump test, and with another future: equal digests and
/// money.
#[test]
fn days_with_late_sites_are_equal_too() {
    let kinds = [
        (Sizes::Saudi, false, &["late"][..]),
        (Sizes::Us, false, &["us", "late"][..]),
        (Sizes::Saudi, true, &["test", "late"][..]),
    ];
    for (sizes, tests, words) in kinds {
        let (mut ours, mut late) = (String::new(), 0);
        for seed in 1..16 {
            for (name, mut dispatcher) in dispatchers() {
                let day = Day { tests, late: true, ..Day::sized(seed, None, sizes) };
                let game = play(day, dispatcher.as_mut()).expect("every dispatcher keeps the rules");
                let cents = score(game.day(), game.log()).total();
                writeln!(ours, "{seed} {name} {cents} {}", digest(game.log())).expect("a string takes text");
                late += game.log().iter().filter(|event| event.what == What::Ready).count();
            }
        }
        assert_eq!(ours, reference(&[words, &["digests", "1", "15"]].concat()));
        assert!(late > 300, "only {late} sites were late");
    }
    for (time, other) in [(27_000, 7), (39_600, 8), (54_321, 9)] {
        for (name, mut dispatcher) in dispatchers() {
            let day = Day::with_other_future(3, time, other).with_late_sites();
            let game = play(day, dispatcher.as_mut()).expect("keeps the rules");
            let expected = reference(&["late", "fork", "3", &time.to_string(), &other.to_string(), name]);
            assert_eq!(digest(game.log()), expected.trim(), "{name}, day 3 until {time}, then day {other}");
        }
    }
}

/// Quiet and busy days with few and with many trucks: equal digests and money.
#[test]
fn days_with_other_fleets_and_demand_are_equal_too() {
    for (busy, trucks) in [(30, 8), (100, 17), (180, 50)] {
        let mut ours = String::new();
        for seed in 1..6 {
            for (name, mut dispatcher) in dispatchers() {
                let day = Day::busy(seed, None, Sizes::Us, busy).staffed(trucks).with_late_sites();
                assert_eq!(day.trucks.len(), trucks);
                let game = play(day, dispatcher.as_mut()).expect("every dispatcher keeps the rules");
                let cents = score(game.day(), game.log()).total();
                writeln!(ours, "{seed} {name} {cents} {}", digest(game.log())).expect("a string takes text");
            }
        }
        let (busy, trucks) = (busy.to_string(), trucks.to_string());
        assert_eq!(ours, reference(&["us", "late", "busy", &busy, "trucks", &trucks, "digests", "1", "5"]));
    }
    let usual = Day::sized(7, None, Sizes::Us);
    assert_eq!(Day::busy(7, None, Sizes::Us, 100), usual);
    assert_eq!(usual.clone().staffed(35), usual);
}

/// Days with US-sized orders in 10-yard trucks: equal digests and money, and loads near the average US one.
#[test]
fn us_sized_days_are_equal_too() {
    let (mut ours, mut loads, mut volume) = (String::new(), 0, 0);
    for seed in 1..31 {
        for (name, mut dispatcher) in dispatchers() {
            let day = Day::sized(seed, None, Sizes::Us);
            let game = play(day, dispatcher.as_mut()).expect("every dispatcher keeps the rules");
            let cents = score(game.day(), game.log()).total();
            writeln!(ours, "{seed} {name} {cents} {}", digest(game.log())).expect("a string takes text");
            for event in game.log().iter().filter(|event| event.what == What::Loaded) {
                (loads, volume) = (loads + 1, volume + event.volume);
            }
        }
    }
    assert_eq!(ours, reference(&["us", "digests", "1", "30"]));
    let mean = volume as f64 / 2.0 / f64::from(loads);
    assert!((mean - 8.5).abs() < 0.2, "{mean} yd3 a load, and 8.5 in the US in 2023");
}
