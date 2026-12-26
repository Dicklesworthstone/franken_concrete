//! The same simulated days with fewer and with more trucks (plan §44.43, BD-130).
//!
//! `cargo run --locked -p fconc-world --example fleet_days` prints a row for each of [`keys`], and
//! `archive/twin/fleet/days.csv` holds them. Each is one day with US-sized orders, sites that may be late and one of the
//! built-in dispatchers. `busy` is the percentage of the usual orders and `trucks` how many trucks and drivers there
//! are. Every fleet plays the same days, so a difference between two of them is not luck with the orders. All seeds are
//! tuning days. `tools/twin/fleet_days.py` plays any of the rows again with the Python engine and compares them.

use crate::day::{Day, HOUR, Sizes};
use crate::play::What;
use crate::policy::{BUILT_IN, play};
use crate::score::score;

/// The columns. `cents` is what the day earns before trucks and drivers are paid. `crew_cents` and `joint_cents` are
/// what waiting crews and cold joints took from it, the costs that are only assumed.
pub const COLUMNS: &str = "dispatcher,busy,trucks,seed,cents,crew_cents,joint_cents,paid_s,road_s,half_yards,loads";
const FIRST: u64 = 201;
const LAST: u64 = 400;
const DISPATCHERS: [&str; 3] = ["punctual", "nearest", "rolling"];
const BUSY: [i64; 13] = [12, 20, 35, 50, 70, 85, 100, 115, 130, 150, 175, 200, 240];
/// `rolling` plays only these: it is there to show what planning does.
const FEW: [i64; 2] = [85, 100];
/// The fleets that are tried, in percent of the middle one.
const PARTS: [i64; 9] = [60, 70, 80, 90, 100, 110, 125, 145, 170];
/// A driver who comes is paid for this long at least.
const PAID: i64 = 8 * HOUR;

/// The dispatcher, how busy the day is, the trucks and the seed.
pub type Key = (&'static str, i64, usize, u64);

/// Every day in the order of the file. With `punctual`, about the best fleet has 8 trucks and 0.27 more for each percent
/// of the orders: three plants need some however quiet the day is.
#[must_use]
pub fn keys() -> Vec<Key> {
    let mut out = Vec::new();
    for dispatcher in DISPATCHERS {
        for &busy in if dispatcher == "rolling" { &FEW[..] } else { &BUSY[..] } {
            for part in PARTS {
                let trucks = usize::try_from(((800 + 27 * busy) * part + 5000) / 10_000).expect("a small number");
                out.extend((FIRST..=LAST).map(|seed| (dispatcher, busy, trucks, seed)));
            }
        }
    }
    out
}

/// One row of the file.
#[must_use]
pub fn row((dispatcher, busy, trucks, seed): Key) -> String {
    let day = Day::busy(seed, None, Sizes::Us, busy).staffed(trucks).with_late_sites();
    let (_, make) = BUILT_IN.into_iter().find(|(name, _)| *name == dispatcher).expect("it is built in");
    let game = play(day, make().as_mut()).expect("a built-in dispatcher keeps the rules");
    let day = game.day();
    let money = score(day, game.log());
    let mut until: Vec<i64> = day.trucks.iter().map(|truck| truck.on_duty).collect();
    let (mut began, mut refused) = (vec![0; trucks], vec![false; trucks]);
    let (mut road, mut poured, mut loads) = (0, 0, 0);
    for event in game.log() {
        let truck = event.truck.unwrap_or(0);
        match event.what {
            What::Loading => (began[truck], loads) = (event.at, loads + 1),
            What::Poured => poured += event.volume,
            What::Refused => refused[truck] = true,
            // A truck with refused concrete is empty only once that is disposed of.
            What::Back if refused[truck] => {}
            What::Back | What::Disposed => {
                refused[truck] = false;
                until[truck] = event.at;
                road += event.at - began[truck];
            }
            _ => {}
        }
    }
    let paid: i64 = day.trucks.iter().zip(until).map(|(truck, until)| PAID.max(until - truck.on_duty)).sum();
    let cents = money.total() - money.trucks - money.overtime;
    let (crews, joints) = (-money.crew_waiting, -money.cold_joints);
    format!("{dispatcher},{busy},{trucks},{seed},{cents},{crews},{joints},{paid},{road},{poured},{loads}")
}
