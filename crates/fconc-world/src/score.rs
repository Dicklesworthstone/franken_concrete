//! A day in dollars, from the event log alone. Every rate is an assumption, printed with the result.

use crate::day::{Day, HOUR, MAX_GAP};
use crate::play::{Event, What};

/// Cents a cubic yard poured: $185, the owner's illustrative base case.
pub const PRICE: i64 = 18_500;
/// Cents of materials a cubic yard batched: $112, the same base case.
pub const MATERIAL: i64 = 11_200;
/// Cents a truck hour with its driver: $78, the same base case.
pub const TRUCK_HOUR: i64 = 7_800;
/// Cents more for a driver hour beyond [`SHIFT`]: half of the truck hour, assumed.
pub const OVERTIME_HOUR: i64 = 3_900;
/// Cents an hour that a crew stands waiting: $600, assumed.
pub const CREW_HOUR: i64 = 60_000;
/// Cents a cold joint: $2,500, assumed.
pub const COLD_JOINT: i64 = 250_000;
/// Cents a cubic yard of refused concrete: $30, assumed.
pub const DUMPING: i64 = 3_000;
/// Cents a cubic yard that was ordered, not cancelled and never poured: $100, assumed.
pub const SHORT: i64 = 10_000;
/// Seconds of a driver's shift before overtime.
pub const SHIFT: i64 = 10 * HOUR;

/// Cents by line. Costs are negative.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Money {
    /// Concrete poured.
    pub sales: i64,
    /// Concrete batched.
    pub materials: i64,
    /// Trucks and drivers, from the start of loading until the truck is empty at a plant again.
    pub trucks: i64,
    /// Driver hours beyond the shift.
    pub overtime: i64,
    /// Crews waiting for concrete.
    pub crew_waiting: i64,
    /// Pauses long enough for a cold joint.
    pub cold_joints: i64,
    /// Refused concrete.
    pub dumping: i64,
    /// Concrete that was ordered and never came.
    pub short: i64,
}

impl Money {
    /// The lines, with their names.
    #[must_use]
    pub fn lines(&self) -> [(&'static str, i64); 8] {
        [
            ("sales", self.sales),
            ("materials", self.materials),
            ("trucks", self.trucks),
            ("overtime", self.overtime),
            ("crew_waiting", self.crew_waiting),
            ("cold_joints", self.cold_joints),
            ("dumping", self.dumping),
            ("short", self.short),
        ]
    }

    /// Cents earned that day.
    #[must_use]
    pub fn total(&self) -> i64 {
        self.lines().iter().map(|(_, cents)| cents).sum()
    }
}

/// The money of one finished day.
#[must_use]
pub fn score(day: &Day, log: &[Event]) -> Money {
    let mut money = Money::default();
    let mut began = vec![0; day.trucks.len()];
    let mut refused = vec![false; day.trucks.len()];
    let mut free: Vec<Option<i64>> = vec![None; day.orders.len()];
    // A crew that is not ready itself waits for nobody.
    let mut ready: Vec<i64> = day.orders.iter().map(|order| order.start).collect();
    let mut poured = vec![0; day.orders.len()];
    let mut cancelled = vec![false; day.orders.len()];
    for event in log {
        let (truck, order) = (event.truck.unwrap_or(0), event.order.unwrap_or(0));
        match event.what {
            What::Loading => {
                began[truck] = event.at;
                money.materials -= event.volume * MATERIAL / 2;
            }
            What::Pouring => {
                let idle = event.at - free[order].unwrap_or(ready[order]);
                money.crew_waiting -= idle * CREW_HOUR / HOUR;
                if free[order].is_some() && idle > MAX_GAP {
                    money.cold_joints -= COLD_JOINT;
                }
            }
            What::Poured => {
                free[order] = Some(event.at);
                poured[order] += event.volume;
                money.sales += event.volume * PRICE / 2;
            }
            What::Refused => {
                refused[truck] = true;
                money.dumping -= event.volume * DUMPING / 2;
            }
            What::Cancelled => cancelled[order] = true,
            What::Ready => ready[order] = event.at,
            // A truck with refused concrete still has to be emptied.
            What::Back if refused[truck] => {}
            What::Back | What::Disposed => {
                refused[truck] = false;
                money.trucks -= (event.at - began[truck]) * TRUCK_HOUR / HOUR;
                let late = event.at - began[truck].max(day.trucks[truck].on_duty + SHIFT);
                money.overtime -= late.max(0) * OVERTIME_HOUR / HOUR;
            }
            _ => {}
        }
    }
    for (number, order) in day.orders.iter().enumerate() {
        if !cancelled[number] {
            money.short -= (order.volume - poured[number]) * SHORT / 2;
        }
    }
    money
}
