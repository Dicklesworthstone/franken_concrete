//! `load` against the numbers its sources print, against `reference/load.py`, and at the edge of what was measured.

use fconc_world::day::Day;
use fconc_world::load::{Known, Load, Setting, Unknown, loads, slump, temperature, yield_stress};
use fconc_world::policy::{Dispatcher, Nearest, Rolling, play};
use std::process::Command;

const COLD: Setting = Setting { rpm: 4, retarder: false, air: Some(20), concrete: Some(60) };
const HOT: Setting = Setting { rpm: 4, retarder: true, air: Some(95), concrete: Some(86) };

fn dispatchers() -> [(&'static str, Box<dyn Dispatcher>); 2] {
    [("nearest", Box::new(Nearest)), ("rolling", Box::new(Rolling::default()))]
}

fn day(seed: u64, dispatcher: &mut dyn Dispatcher, setting: &Setting) -> Vec<Load> {
    let game = play(Day::new(seed), dispatcher).expect("both dispatchers keep the rules");
    loads(seed, game.log(), setting)
}

fn reference(args: &[&str]) -> String {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/reference/load.py");
    let out = Command::new("python3").args(["-I", script]).args(args).output().expect("python3 runs");
    assert!(out.status.success(), "load.py {args:?} failed:\n{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("load.py prints text")
}

/// Every ticket and reading, under settings that reach each source and each reason for not knowing.
#[test]
fn tickets_and_readings_equal_the_reference() {
    let settings: [(Setting, &[&str]); 5] = [
        (Setting::default(), &[]),
        (COLD, &["air=20", "concrete=60"]),
        (HOT, &["air=95", "concrete=86", "retarder=yes"]),
        (Setting { rpm: 15, air: Some(60), concrete: Some(70), ..COLD }, &["rpm=15", "air=60", "concrete=70"]),
        (Setting { rpm: 5, air: Some(-7), concrete: Some(41), ..COLD }, &["rpm=5", "air=-7", "concrete=41"]),
    ];
    for (setting, words) in settings {
        for (name, mut dispatcher) in dispatchers() {
            let ours: String = day(1, dispatcher.as_mut(), &setting).iter().map(ToString::to_string).collect();
            let expected = reference(&[&["lines", "1", name][..], words].concat());
            assert!(expected.lines().count() > 200, "{name}: a day has dozens of loads");
            for (one, other) in ours.lines().zip(expected.lines()) {
                assert_eq!(one, other, "{name}, {words:?}");
            }
            assert_eq!(ours.len(), expected.len(), "{name}, {words:?}");
        }
    }
}

#[test]
fn eight_more_days_have_equal_digests() {
    let mut ours = String::new();
    for seed in 2..10 {
        for (name, mut dispatcher) in dispatchers() {
            let day = day(seed, dispatcher.as_mut(), &COLD);
            let mut hash = 0xCBF2_9CE4_8422_2325_u64;
            for byte in day.iter().flat_map(|load| load.to_string().into_bytes()) {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3);
            }
            ours += &format!("{seed} {name} {} {hash:016x}\n", day.len());
        }
    }
    assert_eq!(ours, reference(&["digests", "2", "8", "air=20", "concrete=60"]));
}

#[test]
fn printed_numbers_come_back() {
    // WA-RD 831.1, table 7-4: 98 mm after 5 minutes, then 83, 60, 41 and 10.
    let measured = [(300, 98), (900, 83), (3600, 60), (5400, 41), (7200, 10)];
    for (at, mm) in measured {
        assert_eq!(slump(&Setting::default(), 98_000, at), Ok(1000 * mm));
    }
    // ACI 306R-88: "0.25 (50 - 20) = 7.5 F". With every temperature doubled, 115 °F is 100 °F after an hour in 40 °F.
    let doubled = Setting { air: Some(40), concrete: Some(115), ..COLD };
    assert_eq!(temperature(&doubled, 4000, 3600), Ok(100_000));
    // FHWA/TX-89+1117-2, fig. 5.21: 1.25, 3.25 and 6 °F at 30, 60 and 90 minutes.
    for (minutes, rise) in [(30, 1_250), (60, 3_250), (90, 6_000)] {
        assert_eq!(temperature(&HOT, 60 * minutes, 0), Ok(86_000 + rise));
    }
    // NISTIR 6094, eq. 19, by hand: 2400 / 347 × (300 − 200) + 212 = 903.643 Pa.
    assert_eq!(yield_stress(Ok(200_000), 2_400_000), Ok(903_642));
}

/// FX-TWIN-LOAD-01.
#[test]
fn what_nobody_measured_is_unknown() {
    let plain = Setting::default();
    let at = |air, concrete| Setting { air: Some(air), concrete: Some(concrete), ..plain };
    let cases: [(Known, Unknown); 11] = [
        (slump(&plain, 98_000, 7201), Unknown::Late),
        (slump(&plain, 98_000, 299), Unknown::Early),
        (slump(&Setting { rpm: 15, ..plain }, 98_000, 5401), Unknown::Late),
        (slump(&Setting { rpm: 6, ..plain }, 98_000, 1800), Unknown::Speed),
        (temperature(&at(60, 86), 3600, 3300), Unknown::Air),
        (temperature(&at(95, 80), 3600, 3300), Unknown::Concrete),
        (temperature(&at(95, 86), 5401, 5100), Unknown::Late),
        (temperature(&at(95, 86), 899, 600), Unknown::Early),
        (temperature(&plain, 3600, 3300), Unknown::NotGiven),
        (yield_stress(Ok(100_000), 2_400_000), Unknown::Stiff),
        (yield_stress(Err(Unknown::Late), 2_400_000), Unknown::Slump),
    ];
    for (found, why) in cases {
        assert_eq!(found, Err(why));
    }
}

#[test]
fn a_dispatcher_changes_only_the_times() {
    let [near, rolling] = dispatchers().map(|(_, mut dispatcher)| day(3, dispatcher.as_mut(), &COLD));
    let (mut met, mut moved, mut alike) = (0, 0, 0);
    for one in &near {
        let same = |other: &&Load| (other.order, other.number, other.volume) == (one.order, one.number, one.volume);
        let Some(other) = rolling.iter().find(same) else { continue };
        met += 1;
        moved += usize::from(one.readings != other.readings);
        assert_eq!((one.weighed, one.density, one.first_slump), (other.weighed, other.density, other.first_slump));
        // Whenever both have turned equally long since batching, their concrete is the same.
        for r in &one.readings {
            let Some(s) = other.readings.iter().find(|s| (s.age, s.turns) == (r.age, r.turns)) else { continue };
            alike += 1;
            assert_eq!((r.slump, r.temperature, r.yield_stress), (s.slump, s.temperature, s.yield_stress));
        }
    }
    assert!(met > 40 && moved > 0 && alike > 200, "{met} loads met, {moved} at other times, {alike} equal ages");
}

#[test]
fn one_seed_gives_the_same_bytes_twice() {
    let text = || -> String { day(4, &mut Nearest, &HOT).iter().map(ToString::to_string).collect() };
    let first = text();
    assert!(first.lines().count() > 200);
    assert_eq!(first, text());
}
