//! What becomes of a supplied day, worked out by hand (plan §44.53, BD-140). `crates/fconc-cli/tests/gym_day.rs` holds
//! whole days to the Python reference.

use fconc_world::day::Shift;
use fconc_world::day::{Day, Order, Point};
use fconc_world::own::{Outcome, TrucksOut, outcomes, rank, shared, trucks_out};
use fconc_world::play::{Event, What};

fn event(at: i64, what: What, truck: usize, order: usize, load: u64, volume: i64) -> Event {
    Event { at, what, truck: Some(truck), order: Some(order), load: Some(load), plant: None, volume }
}

/// Three orders for 1,000, and plants that close at 5,000. Order 0 wants 35 half yards: load 0 pours from 1,100 to
/// 1,500, load 1 is refused, load 2 pours from 2,300 to 2,600. Order 1 gets nothing. Order 2 wants 30 and gets 20, from
/// 1,200 to 1,700. Both that lack concrete wait for it until 5,000.
#[test]
fn waits_gaps_and_what_is_left_over() {
    let order =
        |key: u64, volume| Order { key, site: Point { x: 0, y: 0 }, volume, start: 1_000, called: 0, cancelled: None };
    let day = Day { orders: vec![order(0, 35), order(1, 10), order(2, 30)], closes: 5_000, ..Day::new(1) };
    let log = [
        event(100, What::Loading, 0, 0, 0, 20),
        event(200, What::Loading, 1, 0, 1, 20),
        event(300, What::Loading, 2, 2, 0, 20),
        event(1_100, What::Pouring, 0, 0, 0, 20),
        event(1_200, What::Pouring, 2, 2, 0, 20),
        event(1_500, What::Poured, 0, 0, 0, 20),
        event(1_600, What::Refused, 1, 0, 1, 20),
        event(1_700, What::Back, 0, 0, 0, 0),
        event(1_700, What::Poured, 2, 2, 0, 20),
        event(1_800, What::Loading, 0, 0, 2, 15),
        event(1_900, What::Back, 1, 0, 1, 20),
        event(2_000, What::Disposed, 1, 0, 1, 0),
        event(2_100, What::Back, 2, 2, 0, 0),
        event(2_300, What::Pouring, 0, 0, 2, 15),
        event(2_600, What::Poured, 0, 0, 2, 15),
        event(2_900, What::Back, 0, 0, 2, 0),
    ];
    let found = outcomes(&day, &log);
    let first = Outcome { late: Some(100), wait: 900, gap: 800, refused: 1, short: 0, ends: Some(2_600) };
    let nothing = Outcome { late: None, wait: 4_000, gap: 0, refused: 0, short: 10, ends: None };
    let broken_off = Outcome { late: Some(200), wait: 200 + 3_300, gap: 3_300, refused: 0, short: 10, ends: None };
    assert_eq!(found, [first, nothing, broken_off]);
    // The refused truck is out until its concrete is gone.
    let spent = 1_600 + 1_800 + 1_100 + 1_800;
    assert_eq!(trucks_out(&log), TrucksOut { spent, most: 3, last: Some(2_900) });
    assert_eq!(trucks_out(&[]), TrucksOut::default());

    // The crew of a late site waits from the time when it is ready.
    let ready = Event { at: 1_040, what: What::Ready, truck: None, order: Some(0), load: None, plant: None, volume: 0 };
    let late: Vec<Event> = std::iter::once(ready).chain(log).collect();
    let first = Outcome { late: Some(60), wait: 860, ..first };
    assert_eq!(outcomes(&day, &late)[0], first);
}

#[test]
fn a_rank_is_the_least_value_that_so_many_days_do_not_exceed() {
    let days: Vec<Option<i64>> = (1..=10).rev().map(Some).collect();
    assert_eq!(
        [1, 10, 11, 50, 90, 91, 100].map(|percent| rank(days.clone(), percent)),
        [1, 1, 2, 5, 9, 10, 10].map(Some)
    );
    // Two days in ten on which it never happened: nine in ten have no answer, eight in ten have.
    let never: Vec<Option<i64>> = days.into_iter().map(|day| day.filter(|day| *day <= 8)).collect();
    assert_eq!([80, 81, 90].map(|percent| rank(never.clone(), percent)), [Some(8), None, None]);
}

#[test]
fn trucks_are_shared_in_proportion() {
    let rows: Vec<(Shift, usize)> = [4, 4, 4, 3].map(|count| (Shift { plant: 0, on_duty: 0 }, count)).to_vec();
    assert_eq!(shared(&rows, 15), [4, 4, 4, 3]);
    // 9 of 15: 2.4, 2.4, 2.4 and 1.8. The last row has the best claim to one more, then the first.
    assert_eq!(shared(&rows, 9), [3, 2, 2, 2]);
    assert_eq!(shared(&rows, 1), [1, 0, 0, 0]);
    for total in 0..60 {
        assert_eq!(shared(&rows, total).iter().sum::<usize>(), total);
    }
}
