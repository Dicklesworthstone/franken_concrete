//! The ceiling by hand and against `reference/ceiling.py`. `tests/rules.rs` holds every small day against it.

use fconc_core::kernel::{By, KernelCtl, Never, Stopped, WorkBudget};
use fconc_world::ceiling::{TWELFTHS, bad_luck, ceiling};
use fconc_world::compare::{Ended, Hundredths, each, earned, limits, paired, reach};
use fconc_world::day::{BATCH, CAPACITY, Day, HOUR, Order, POUR, Point, YARD};
use fconc_world::policy::{BUILT_IN, Nearest, play};
use fconc_world::score::{Money, SHORT, score};
use std::fmt::Write as _;
use std::process::Command;

/// The plants of [`Day::new`], and one order.
fn one_order(site: Point, volume: i64, cancelled: Option<i64>) -> Day {
    let order = Order { key: 0, site, volume, start: 9 * HOUR, called: 0, cancelled };
    Day { orders: vec![order], ..Day::new(1) }
}

const NEAR: Point = Point { x: -9_000, y: 4_000 };

/// 8.5 yd³ to a site 15,827 m by road from its nearest plant: 1,053 s out and 1,222 s back on average.
///
/// The shortest and the longest time of each leg add up to twice its mean. Half a second costs 13 twelfths of a cent. The
/// margin is 8.5 × $73 = 62,050 cents, and one cent for the score's rounding.
#[test]
fn one_load_by_hand() {
    let day = one_order(NEAR, CAPACITY, None);
    assert_eq!(day.plants.iter().map(|plant| plant.road(NEAR)).collect::<Vec<_>>(), [15_827, 32_271, 18_475]);
    assert_eq!((day.plants[0].out_mean(NEAR), day.plants[0].back_mean(NEAR)), (1_053, 1_222));
    let halves = (165 + 554) + (422 + 897) + (737 + 1_368) + (556 + 1_363) + (158 + 801) + (855 + 1_588);
    assert_eq!(ceiling(&day), 12 * (62_050 + 1) - 13 * halves);
}

/// Its truck starts at the opening and arrives in the second when the crew is ready, with every time at its mean.
#[test]
fn a_day_without_any_waiting_lands_on_it() {
    let mut day = Day { varies: false, stops: Vec::new(), ..one_order(NEAR, CAPACITY, None) };
    for truck in &mut day.trucks {
        truck.on_duty = day.opens;
    }
    day.orders[0].called = day.opens;
    day.orders[0].start = day.opens + BATCH + YARD + day.plants[0].out_mean(NEAR);
    let game = play(day, &mut Nearest).expect("nearest keeps the rules");
    let earned = TWELFTHS * score(game.day(), game.log()).total();
    let left = ceiling(game.day()) - bad_luck(game.day(), game.log()) - earned;
    assert!((0..=TWELFTHS).contains(&left), "{left} twelfths of a cent for one load");
}

/// Half a yard at the far corner costs more to bring than to leave out.
#[test]
fn an_order_worth_less_than_its_trip_is_left_out() {
    let day = one_order(Point { x: 34_000, y: 34_000 }, 1, None);
    assert_eq!(ceiling(&day), -TWELFTHS * SHORT / 2);
}

#[test]
fn a_cancelled_order_pays_only_for_pours_that_could_begin() {
    let start = 9 * HOUR;
    let of = |cancelled| ceiling(&one_order(NEAR, 20 * CAPACITY + 5, cancelled));
    let one = ceiling(&one_order(NEAR, CAPACITY, None));
    let part = ceiling(&one_order(NEAR, 5, None));
    let shortest = POUR * 58 / 100;
    assert_eq!(of(Some(start - 1)), 0);
    assert_eq!(of(Some(start)), one + part);
    assert_eq!(of(Some(start + shortest - 1)), one + part);
    assert_eq!(of(Some(start + shortest)), 2 * one + part);
    assert_eq!(of(None), 20 * one + part);
}

/// The day, its ceiling, then profit and bad luck of each dispatcher.
#[test]
fn twelve_days_equal_the_reference() {
    let mut ours = String::new();
    for seed in 2..14 {
        write!(ours, "{seed} {}", ceiling(&Day::new(seed))).expect("a string takes text");
        for (_, make) in BUILT_IN {
            let game = play(Day::new(seed), make().as_mut()).expect("every dispatcher keeps the rules");
            let (cents, luck) = (score(game.day(), game.log()).total(), bad_luck(game.day(), game.log()));
            write!(ours, " {cents} {luck}").expect("a string takes text");
        }
        ours.push('\n');
    }
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/reference/ceiling.py");
    let out = Command::new("python3").args(["-I", script, "days", "2", "12"]).output().expect("python3 runs");
    assert!(out.status.success(), "ceiling.py failed:\n{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(ours, String::from_utf8(out.stdout).expect("ceiling.py prints text"));
}

/// Two days with ceilings of 100 and 200 cents. With times at their means the first dispatcher earns 10 and 20 cents,
/// the second 40 and 80: 90 of the 270 cents between the first and the ceiling.
#[test]
fn the_share_by_hand() {
    let cents = |sales| Money { sales, ..Money::default() };
    let days = [(1, [cents(7), cents(41)]), (2, [cents(20), cents(75)])];
    let limits = [(1_200, [36, -12]), (2_400, [0, 60])];
    let found = reach(&days, &limits).expect("two days");
    assert_eq!(found.ceiling, Hundredths(15_000));
    assert_eq!(found.bad_luck, [Hundredths(150), Hundredths(200)]);
    assert_eq!(found.share, Some(Hundredths(3_333)));
    let turned = [(1, [cents(41), cents(7)]), (2, [cents(75), cents(20)])];
    assert_eq!(reach(&turned, &limits.map(|(top, [a, b])| (top, [b, a]))).expect("two days").share, None);
    assert_eq!((reach(&[], &[]), reach(&days, &limits[..1])), (None, None));
}

/// Looking ahead is worth something, and nobody reaches the ceiling.
#[test]
fn both_dispatchers_stay_below_the_ceiling_on_average() {
    let [(_, nearest), (_, rolling), _] = BUILT_IN;
    let played =
        each((1..41).map(Day::new), [&nearest, &rolling], |games| (earned(games), limits(games)), &KernelCtl::free())
            .expect("both dispatchers keep the rules");
    let (days, limits): (Vec<_>, Vec<_>) = played.into_iter().unzip();
    let share = reach(&days, &limits).expect("forty days").share.expect("looking ahead earns more");
    assert!(Hundredths(0) < share && share < Hundredths(10_000), "{share}%");
}

/// Three days with two dispatchers are six steps, and five give nothing.
#[test]
fn a_stopped_comparison_tells_nothing() {
    let [(_, nearest), (_, rolling), _] = BUILT_IN;
    let compared = |most| {
        let ctl = KernelCtl::new(WorkBudget::steps(most), &Never);
        each((1..4).map(Day::new), [&nearest, &rolling], |games| earned(games).0, &ctl)
    };
    assert_eq!(compared(6), Ok(vec![1, 2, 3]));
    assert_eq!(compared(5), Err(Ended::Stopped(Stopped { done: 5, by: By::Budget })));
}

/// A plan that is right about time earns more than the same plan that is not, and stays below the ceiling too.
#[test]
fn being_right_about_time_goes_further() {
    let [_, (_, rolling), (_, punctual)] = BUILT_IN;
    let played =
        each((1..41).map(Day::new), [&rolling, &punctual], |games| (earned(games), limits(games)), &KernelCtl::free())
            .expect("both dispatchers keep the rules");
    let (days, limits): (Vec<_>, Vec<_>) = played.into_iter().unzip();
    let share = reach(&days, &limits).expect("forty days").share.expect("a better plan earns more");
    assert!(share < Hundredths(10_000), "{share}%");
    let found = paired(&days).expect("forty days");
    assert!(found.interval.is_some_and(|[low, _]| low > Hundredths(0)), "{found:?}");
}
