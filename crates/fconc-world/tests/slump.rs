//! Days whose sites test the slump of every load (plan §44.29, BD-116): the engine and the concrete equal the Python
//! reference, and what is poured is what a site may take. `tests/rules.rs` holds such days to every rule of the engine.

use fconc_core::gaterec::json::Json;
use fconc_world::day::Day;
use fconc_world::ground::Ground;
use fconc_world::load::{Load, Setting, TARGET_UM, TOLERANCE_UM, loads};
use fconc_world::play::{Game, What};
use fconc_world::policy::{Dispatcher, Nearest, Rolling, play};
use fconc_world::score::score;
use std::process::Command;

const GROUND: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../archive/twin/ground.json");

fn dispatchers() -> [(&'static str, Box<dyn Dispatcher>); 2] {
    [("nearest", Box::new(Nearest)), ("rolling", Box::new(Rolling::default()))]
}

fn played(day: Day, dispatcher: &mut dyn Dispatcher) -> Game {
    play(day.tested(), dispatcher).expect("both dispatchers keep the rules")
}

fn concrete(game: &Game) -> Vec<Load> {
    loads(game.day(), game.log(), &Setting::default())
}

fn reference(script: &str, args: &[&str]) -> String {
    let script = format!("{}/reference/{script}", env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3").args(["-I", &script]).args(args).output().expect("python3 runs");
    assert!(out.status.success(), "{script} {args:?} failed:\n{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("it prints text")
}

/// FNV-1a, 64 bits.
fn digest(text: &str) -> String {
    let mix = |hash: u64, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3);
    let hash = text.bytes().fold(0xCBF2_9CE4_8422_2325, mix);
    format!("{hash:016x}")
}

fn log(game: &Game) -> String {
    game.log().iter().map(|event| format!("{event}\n")).collect()
}

fn tickets(game: &Game) -> String {
    concrete(game).iter().map(ToString::to_string).collect()
}

fn same_lines(ours: &str, expected: &str, what: &str) {
    for (one, other) in ours.lines().zip(expected.lines()) {
        assert_eq!(one, other, "{what}");
    }
    assert!(ours.lines().count() > 200, "{what}: a day has dozens of loads");
}

/// Line by line, so that a difference shows where the two part.
#[test]
fn one_day_and_its_concrete_equal_the_reference() {
    for (name, mut dispatcher) in dispatchers() {
        let game = played(Day::new(1), dispatcher.as_mut());
        let expected = reference("day.py", &["test", "play", "1", name]);
        same_lines(&log(&game), &expected, name);
        assert_eq!(expected.lines().count(), game.log().len() + 1, "{name}: its last line is the money");
        let expected = reference("load.py", &["test", "lines", "1", name]);
        same_lines(&tickets(&game), &expected, name);
        assert_eq!(tickets(&game).len(), expected.len(), "{name}");
    }
}

#[test]
fn twelve_more_days_have_equal_digests() {
    let (mut days, mut concrete) = (String::new(), String::new());
    for seed in 2..14 {
        for (name, mut dispatcher) in dispatchers() {
            let game = played(Day::new(seed), dispatcher.as_mut());
            let cents = score(game.day(), game.log()).total();
            days += &format!("{seed} {name} {cents} {}\n", digest(&log(&game)));
            let count = game.log().iter().filter(|event| event.what == What::Loaded).count();
            concrete += &format!("{seed} {name} {count} {}\n", digest(&tickets(&game)));
        }
    }
    assert_eq!(days, reference("day.py", &["test", "digests", "2", "12"]));
    assert_eq!(concrete, reference("load.py", &["test", "digests", "2", "12"]));
}

#[test]
fn days_with_another_future_and_on_real_ground_are_equal_too() {
    for (name, mut dispatcher) in dispatchers() {
        let game = played(Day::with_other_future(3, 39_600, 8), dispatcher.as_mut());
        let expected = reference("day.py", &["test", "fork", "3", "39600", "8", name]);
        assert_eq!(digest(&log(&game)), expected.trim(), "{name}, day 3 until 39600, then day 8");
    }
    let table = Json::parse(&std::fs::read_to_string(GROUND).expect("it is in the repository")).expect("JSON");
    let game = played(Day::on(&Ground::read(&table).expect("plants, homes and roads"), 2), &mut Nearest);
    let expected = reference("day.py", &["on", GROUND, "test", "play", "2", "nearest"]);
    same_lines(&log(&game), &expected, "nearest on real ground");
}

/// What a site pours is within an inch of 4 in, and a load that got water shows it on its ticket.
#[test]
fn only_what_fits_is_poured() {
    let (mut poured, mut watered, mut wet) = (0, 0, 0);
    for seed in 1..25 {
        let game = played(Day::new(seed), &mut Nearest);
        for load in concrete(&game) {
            let last = load.readings.last().expect("a reading at the end of loading");
            let slump = last.slump.expect("every load's end was measured");
            if last.what == Some(What::Pouring) {
                poured += 1;
                assert_eq!(load.in_tolerance(), Some(true), "day {seed}: {load}");
            } else if slump > TARGET_UM + TOLERANCE_UM {
                wet += 1;
            }
            let water = load.readings.iter().any(|reading| reading.what == Some(What::Watered));
            assert_eq!(water, load.water_added > 0, "day {seed}: {load}");
            watered += usize::from(water);
        }
    }
    assert!(poured > 1_500 && watered > 100 && wet > 10, "{poured} poured, {watered} with water, {wet} too wet");
}

/// The same loads with a retarder would contradict the log, in which the sites tested them without.
#[test]
#[should_panic(expected = "the sites tested another concrete")]
fn another_concrete_than_the_tested_one_is_refused() {
    let game = played(Day::new(1), &mut Nearest);
    let _ = loads(game.day(), game.log(), &Setting { retarder: true, ..Setting::default() });
}
