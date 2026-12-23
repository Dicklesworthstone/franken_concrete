//! A ceiling on what any dispatcher can expect to earn on a day (plan §44.21, BD-108).
//!
//! Nobody knows a load's times when it is sent: each is drawn for that load alone, around a known mean. [`bad_luck`] is
//! what the drawn times cost beyond their means. It averages zero for every dispatcher that knows no draw in advance.
//! Profit plus bad luck is what the day would have earned with every drawn time at its mean, and it is at most
//! [`ceiling`] on every day and for every dispatcher:
//!
//! - a load earns its margin only when it is poured, and an order is poured in full loads and at most one part load;
//! - its truck needs at least the mean times with the nearest plant both ways, because waiting only adds to them;
//! - a load that would lose money is better left out, for the charge for concrete that never came;
//! - of a cancelled order, only the loads pay whose pour could begin before the cancellation, each full pour taking at
//!   least the shortest time that can be drawn. This uses the hour of the cancellation, which no dispatcher knows;
//! - overtime, an idle crew, cold joints, refused concrete, lines at a plant and the size of the fleet cost nothing.
//!
//! So an honest dispatcher earns at most the mean ceiling on average. Perhaps nobody can earn that much.
//! `reference/ceiling.py` computes both numbers a second time.

use crate::day::{BATCH, CAPACITY, Day, HOUR, Leg, Order, Plant, Point, WASH, YARD, pour_mean};
use crate::play::{Event, What};
use crate::score::{MATERIAL, PRICE, SHORT, TRUCK_HOUR};

/// Both results are in twelfths of a cent, because half a second of a truck costs 13 of them.
pub const TWELFTHS: i64 = 12;

const HALF_SECOND: i64 = TRUCK_HOUR * TWELFTHS / (2 * HOUR);
const _: () = assert!(HALF_SECOND * 2 * HOUR == TRUCK_HOUR * TWELFTHS, "half a second costs a whole number");

/// Twice the mean of what is drawn for a leg, which is a whole number of seconds.
fn twice(leg: Leg, mean: i64) -> i64 {
    leg.ends(mean).iter().sum()
}

/// The most that one order can earn, with every drawn time at its mean.
fn most(day: &Day, order: &Order) -> i64 {
    let near = |leg: Leg, mean: fn(&Plant, Point) -> i64| {
        day.plants.iter().map(|plant| twice(leg, mean(plant, order.site))).min().unwrap_or(0)
    };
    let trip = twice(Leg::Batch, BATCH)
        + twice(Leg::Yard, YARD)
        + near(Leg::Out, Plant::out_mean)
        + twice(Leg::Wash, WASH)
        + near(Leg::Back, Plant::back_mean);
    // The score rounds the cost of a truck down to a cent, so each load may keep up to one cent more.
    let gain = |volume: i64| {
        TWELFTHS * (volume * (PRICE - MATERIAL) / 2 + 1) - HALF_SECOND * (trip + twice(Leg::Pour, pour_mean(volume)))
    };
    let (mut full, part) = (order.volume / CAPACITY, order.volume % CAPACITY);
    let mut short = SHORT / 2 * TWELFTHS;
    if let Some(at) = order.cancelled {
        if at < order.start {
            return 0;
        }
        let [shortest, _] = Leg::Pour.ends(pour_mean(CAPACITY));
        full = full.min(1 + (at - order.start) / shortest);
        short = 0;
    }
    let best = |volume: i64| if volume == 0 { 0 } else { gain(volume).max(-short * volume) };
    full * best(CAPACITY) + best(part)
}

/// The most that any dispatcher can earn on this day with every drawn time at its mean, in twelfths of a cent.
///
/// It holds for days with one future. A day made by [`Day::with_other_future`] can pour faster than any draw.
#[must_use]
pub fn ceiling(day: &Day) -> i64 {
    day.orders.iter().map(|order| most(day, order)).sum()
}

/// What the drawn times of every truck cost beyond their means, in twelfths of a cent. It is below zero on a lucky day.
#[must_use]
pub fn bad_luck(day: &Day, log: &[Event]) -> i64 {
    let mut total = 0;
    // When a truck's drawn time began, and twice its mean. Whatever the truck does next is the end of it.
    let mut under_way: Vec<Option<(i64, i64)>> = vec![None; day.trucks.len()];
    for event in log {
        let Some(truck) = event.truck else { continue };
        if let Some((since, twice_mean)) = under_way[truck].take() {
            total += HALF_SECOND * (2 * (event.at - since) - twice_mean);
        }
        let road = |mean: fn(&Plant, Point) -> i64| match (event.plant, event.order) {
            (Some(plant), Some(order)) => mean(&day.plants[plant], day.orders[order].site),
            _ => unreachable!("a truck on the road has a plant and an order"),
        };
        let drawn = match event.what {
            What::Loading => Some((Leg::Batch, BATCH)),
            What::Loaded => Some((Leg::Yard, YARD)),
            What::Left => Some((Leg::Out, road(Plant::out_mean))),
            What::Pouring => Some((Leg::Pour, pour_mean(event.volume))),
            What::Poured => Some((Leg::Wash, WASH)),
            What::Returning => Some((Leg::Back, road(Plant::back_mean))),
            _ => None,
        };
        under_way[truck] = drawn.map(|(leg, mean)| (event.at, twice(leg, mean)));
    }
    total
}
