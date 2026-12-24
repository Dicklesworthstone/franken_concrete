//! The alarm by hand, against `reference/alarm.py`, and on a dispatcher that reads the draws.

use fconc_world::alarm::{Alarm, Bet, LIMIT, START, bets};
use fconc_world::day::{BATCH, CAPACITY, Day, POUR, YARD};
use fconc_world::draws::{Stream, around, draw};
use fconc_world::play::{Action, Event, Phase, Seen, What};
use fconc_world::policy::{BUILT_IN, Dispatcher, Rolling, play};
use std::fmt::Write as _;
use std::process::Command;

const UNIT: i128 = 1_000_000;

/// `Nearest`, but it knows how long every trip will take before it sends the truck.
struct Peeks {
    seed: u64,
}

impl Dispatcher for Peeks {
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action> {
        let (now, plants) = (seen.now(), seen.plants());
        let mut idle: Vec<_> =
            seen.trucks().iter().enumerate().filter(|(_, truck)| truck.phase == Phase::Idle).collect();
        idle.sort_by_key(|(number, truck)| (truck.since, *number));
        let mut idle: Vec<(usize, usize)> = idle.into_iter().map(|(number, truck)| (truck.plant, number)).collect();
        let mut actions = Vec::new();
        for (number, order) in seen.orders() {
            let plant = (0..plants.len()).min_by_key(|plant| plants[*plant].road(order.site)).expect("three plants");
            let out = plants[plant].out_mean(order.site);
            let (mut load, mut left) = (order.sent / CAPACITY, order.wanted());
            while left > 0 && now < seen.closes() {
                let drawn = |stream, mean, spread| {
                    around(draw(self.seed, stream, number as u64, load.unsigned_abs()), mean, spread)
                };
                let trip = drawn(Stream::Batch, BATCH, 540_000)
                    + drawn(Stream::Yard, YARD, 360_000)
                    + drawn(Stream::Out, out, 300_000);
                if now < order.start + load * POUR - trip {
                    break;
                }
                let Some(place) = idle.iter().position(|(at, _)| *at == plant) else { break };
                let (_, truck) = idle.remove(place);
                actions.push(Action::Load { truck, order: number });
                (load, left) = (load + 1, left - CAPACITY);
            }
        }
        actions
    }
}

fn log(seed: u64, dispatcher: &mut dyn Dispatcher) -> (Day, Vec<Event>) {
    let game = play(Day::new(seed), dispatcher).expect("the dispatcher keeps the rules");
    (game.day().clone(), game.log().to_vec())
}

/// The first bet risks nothing, since nothing was won yet. It would have won 1, so the next risks one part in 10 + 1.
#[test]
fn two_bets_by_hand() {
    let mut alarm = Alarm::default();
    alarm.settle(Bet { lean: UNIT, slow: 30, most: 30 });
    assert_eq!(alarm.stake(), START);
    alarm.settle(Bet { lean: -UNIT / 2, slow: -20, most: 40 });
    let second = START * (UNIT * UNIT + 90_909 * 250_000) / (UNIT * UNIT);
    assert_eq!(alarm.stake(), second);
    alarm.settle(Bet { lean: UNIT, slow: -30, most: 30 });
    let share = 1_250_000 * UNIT / (10 * UNIT + 1_062_500);
    assert_eq!(alarm.stake(), second * (UNIT * UNIT - share * UNIT) / (UNIT * UNIT));
    assert_eq!((alarm.highest(), alarm.fired()), (second, false));
}

#[test]
fn the_stake_stays_between_nothing_and_the_cut() {
    let mut alarm = Alarm::default();
    for _ in 0..2_000 {
        alarm.settle(Bet { lean: UNIT, slow: 1, most: 1 });
    }
    assert_eq!((alarm.stake(), alarm.fired()), (START * START, true));
    for _ in 0..2_000 {
        alarm.settle(Bet { lean: UNIT, slow: -1, most: 1 });
        assert!(alarm.stake() >= 0);
    }
    assert!(alarm.stake() < START, "a stake that keeps losing is lost");
    assert!(alarm.fired(), "it has fired once and stays so");
}

/// A log that ends in any second gives the same leans, in the same order, as the whole log.
#[test]
fn no_bet_looks_at_anything_later() {
    let leans = |found: Vec<Bet>| found.into_iter().map(|bet| (bet.lean, bet.most)).collect::<Vec<_>>();
    for dispatcher in [&mut Rolling::default() as &mut dyn Dispatcher, &mut Peeks { seed: 3 }] {
        let (day, log) = log(3, dispatcher);
        let whole = leans(bets(&day, &log));
        assert!(whole.len() > 100);
        for end in (0..log.len()).step_by(41) {
            let begun = log[..end].iter().filter(|event| matches!(event.what, What::Sent | What::Pouring)).count();
            assert_eq!(leans(bets(&day, &log[..end])), whole[..begun], "the first {end} events");
        }
    }
}

/// The stakes of every dispatcher after each of twelve days.
#[test]
fn twelve_days_equal_the_reference() {
    let mut ours = String::new();
    let mut alarms = BUILT_IN.map(|(name, make)| (name, make, Alarm::default()));
    for seed in 2..14 {
        write!(ours, "{seed}").expect("a string takes text");
        for (_, make, alarm) in &mut alarms {
            let (day, events) = log(seed, make().as_mut());
            alarm.watch(&day, &events);
            write!(ours, " {}", alarm.stake()).expect("a string takes text");
        }
        ours.push('\n');
    }
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/reference/alarm.py");
    let out = Command::new("python3").args(["-I", script, "days", "2", "12"]).output().expect("python3 runs");
    assert!(out.status.success(), "alarm.py failed:\n{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(ours, String::from_utf8(out.stdout).expect("alarm.py prints text"));
    for (name, _, alarm) in &alarms {
        assert!(!alarm.fired(), "{name} knows no draw");
    }
}

#[test]
fn a_dispatcher_that_reads_the_trips_is_caught_within_ten_days() {
    let mut alarm = Alarm::default();
    for seed in 1..11 {
        let (day, events) = log(seed, &mut Peeks { seed });
        alarm.watch(&day, &events);
    }
    assert!(alarm.fired(), "its highest stake was {} of {LIMIT}", alarm.highest());
}
