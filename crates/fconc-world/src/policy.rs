//! Dispatchers: the nearest-plant floor (BL-C0) and the rolling repair controller (BL-C3) of plan §27.11.

use crate::day::{BATCH, DISPOSE, Day, HOUR, Plant, Point, WASH, YARD, pour_mean};
use crate::play::{Action, Game, Phase, Refused, Seen, Truck};
use crate::score::{CREW_HOUR, TRUCK_HOUR};
use std::collections::BTreeMap;

/// Somebody who decides what trucks do.
pub trait Dispatcher {
    /// Chooses actions from what has been revealed. An empty list waits.
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action>;
}

/// Plays a whole day.
///
/// # Errors
///
/// The first action of the dispatcher that the rules do not allow.
pub fn play(day: Day, dispatcher: &mut dyn Dispatcher) -> Result<Game, Refused> {
    let mut game = Game::new(day);
    while game.advance() {
        let actions = dispatcher.decide(game.seen());
        game.act(&actions)?;
    }
    Ok(game)
}

/// The plant nearest a site, the lowest number on a tie.
fn nearest_plant(plants: &[Plant], site: Point) -> usize {
    (0..plants.len()).min_by_key(|plant| (plants[*plant].road(site), *plant)).unwrap_or(0)
}

/// BL-C0: the plant nearest the site, orders first come first served, on the clock the customer asked for.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nearest;

impl Dispatcher for Nearest {
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action> {
        let (now, plants, holds) = (seen.now(), seen.plants(), seen.holds());
        let mut idle = vec![Vec::new(); plants.len()];
        for (number, truck) in seen.trucks().iter().enumerate() {
            if truck.phase == Phase::Idle {
                idle[truck.plant].push((truck.since, number));
            }
        }
        for trucks in &mut idle {
            trucks.sort_unstable();
            trucks.reverse(); // the longest idle is taken from the end
        }
        let mut orders: Vec<_> = seen.orders().collect();
        orders.sort_by_key(|(number, order)| (order.called, *number));
        let mut actions = Vec::new();
        for (number, order) in orders {
            let plant = nearest_plant(plants, order.site);
            let lead = BATCH + YARD + plants[plant].out_mean(order.site);
            let mut due = order.start + order.sent / holds * pour_mean(holds) - lead;
            let mut left = order.wanted();
            while left > 0 && now >= due && now < seen.closes() {
                let Some((_, truck)) = idle[plant].pop() else { break };
                actions.push(Action::Load { truck, order: number });
                left -= holds;
                due += pour_mean(holds);
            }
        }
        actions
    }
}

/// BL-C3: at each decision it plans every load due in the next hours on expected durations, and starts only what must
/// start now. Trucks at a site are planned back to the plant where the plan needs them.
#[derive(Clone, Copy, Debug)]
pub struct Rolling {
    /// Seconds ahead that it plans.
    pub look: i64,
    /// Seconds by which it wants a truck at the site before it is needed.
    pub early: i64,
    /// Seconds it expects a stopped plant to stay stopped.
    pub stop: i64,
}

impl Default for Rolling {
    fn default() -> Self {
        Self { look: 3 * HOUR, early: 6 * 60, stop: 45 * 60 }
    }
}

#[derive(Clone, Copy)]
enum Place {
    Plant(usize),
    Site(Point),
}

/// Cost in cents times seconds an hour, when the truck reaches the plant (later first), truck, plant.
type Key = (i64, i64, usize, usize);

/// Where and when the plan has a truck free.
#[derive(Clone, Copy)]
struct Free {
    truck: usize,
    when: i64,
    place: Place,
}

/// Where everything stands, on expected durations.
struct Plan {
    /// When each plant's bay is free.
    bay: Vec<i64>,
    /// Loads on their way, by order: when each should arrive, how long it should pour, and its truck.
    arriving: BTreeMap<usize, Vec<(i64, i64, usize)>>,
    free: Vec<Free>,
}

impl Plan {
    fn new(seen: Seen<'_>, stop: i64) -> Self {
        let (now, plants) = (seen.now(), seen.plants());
        let bay = (0..plants.len()).map(|plant| if seen.stopped(plant) { now + stop } else { now }).collect();
        let mut plan = Self { bay, arriving: BTreeMap::new(), free: Vec::new() };
        for (number, truck) in seen.trucks().iter().enumerate() {
            plan.add(now, plants, number, truck, seen.site_of(truck));
        }
        for (plant, at_plant) in plants.iter().enumerate() {
            for number in seen.line(plant) {
                plan.bay[plant] += BATCH;
                let truck = &seen.trucks()[number];
                if let (Some(load), Some(site)) = (truck.load, seen.site_of(truck)) {
                    let at = plan.bay[plant] + YARD + at_plant.out_mean(site);
                    plan.arriving.entry(load.order).or_default().push((at, pour_mean(load.volume), number));
                }
            }
        }
        plan
    }

    fn add(&mut self, now: i64, plants: &[Plant], number: usize, truck: &Truck, site: Option<Point>) {
        let ends = |mean: i64| now.max(truck.since + mean);
        let mut free = |when, place| self.free.push(Free { truck: number, when, place });
        let here = Place::Plant(truck.plant);
        let (Some(load), Some(site)) = (truck.load, site) else {
            // It has not carried anything today.
            return free(if truck.phase == Phase::OffDuty { truck.on_duty } else { now }, here);
        };
        let plant = &plants[truck.plant];
        let out = plant.out_mean(site);
        let arrives = match truck.phase {
            Phase::OffDuty => return free(truck.on_duty, here),
            Phase::Idle => return free(now, here),
            Phase::DrivingBack => {
                let emptying = if truck.full { DISPOSE } else { 0 };
                return free(ends(plant.back_mean(site)) + emptying, here);
            }
            Phase::Disposing => return free(ends(DISPOSE), here),
            Phase::Washing => return free(ends(WASH), Place::Site(site)),
            Phase::Leaving => return free(now, Place::Site(site)),
            Phase::Pouring => return free(ends(pour_mean(load.volume)) + WASH, Place::Site(site)),
            Phase::InLine => return, // the line is added after the trucks
            Phase::Loading => {
                self.bay[truck.plant] = self.bay[truck.plant].max(ends(BATCH));
                ends(BATCH) + YARD + out
            }
            Phase::InTheYard => ends(YARD) + out,
            Phase::DrivingOut => ends(out),
            Phase::Waiting => now,
        };
        self.arriving.entry(load.order).or_default().push((arrives, pour_mean(load.volume), number));
    }

    /// The loads still to send that are due by `until`, as (when the site needs it, order). It also adds the trucks
    /// that come free after the pours they are on their way to.
    fn wants(&mut self, seen: Seen<'_>, until: i64) -> Vec<(i64, usize)> {
        let mut wants = Vec::new();
        for (number, order) in seen.orders() {
            let mut at = seen.now().max(order.start);
            if let Some(truck) = order.pouring.map(|truck| &seen.trucks()[truck]) {
                at = at.max(truck.since + truck.load.map_or(0, |load| pour_mean(load.volume)));
            }
            let mut coming = self.arriving.remove(&number).unwrap_or_default();
            coming.sort_unstable();
            for (arrives, pour, truck) in coming {
                at = at.max(arrives) + pour;
                self.free.push(Free { truck, when: at + WASH, place: Place::Site(order.site) });
            }
            let mut left = order.wanted();
            while left > 0 && at <= until {
                wants.push((at, number));
                at += pour_mean(left.min(seen.holds()));
                left -= seen.holds();
            }
        }
        wants.sort_unstable();
        wants
    }
}

impl Dispatcher for Rolling {
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action> {
        let (now, plants) = (seen.now(), seen.plants());
        let mut plan = Plan::new(seen, self.stop);
        let wants = plan.wants(seen, now + self.look);
        let sites: BTreeMap<usize, Point> = seen.orders().map(|(number, order)| (number, order.site)).collect();
        // The way back to each plant from where a truck comes free, looked up once.
        let ways = |place: Place| match place {
            Place::Plant(_) => Vec::new(),
            Place::Site(site) => plants.iter().map(|plant| plant.back_mean(site)).collect(),
        };
        let mut back_from: Vec<Vec<i64>> = plan.free.iter().map(|free| ways(free.place)).collect();
        let (mut actions, mut going) = (Vec::new(), BTreeMap::new());
        for (due, order) in wants {
            let site = sites[&order];
            let legs: Vec<_> = plants.iter().map(|plant| (plant.out_mean(site), plant.back_mean(site))).collect();
            let mut best: Option<(Key, usize, i64, i64)> = None;
            for (at, free) in plan.free.iter().enumerate() {
                let choices = match free.place {
                    Place::Plant(plant) => plant..plant + 1,
                    Place::Site(_) => 0..plants.len(),
                };
                for plant in choices {
                    let there = match free.place {
                        Place::Plant(_) => free.when,
                        Place::Site(_) => free.when + back_from[at][plant],
                    };
                    let (out, back) = legs[plant];
                    let lead = BATCH + YARD + out;
                    let start = there.max(plan.bay[plant]).max(due - lead - self.early);
                    let late = (start + lead - due).max(0);
                    let drive = lead + back + there - free.when;
                    let key = (drive * TRUCK_HOUR + late * CREW_HOUR, -there, free.truck, plant);
                    if best.as_ref().is_none_or(|(least, ..)| key < *least) {
                        best = Some((key, at, start, lead));
                    }
                }
            }
            let Some(((_, _, truck, plant), at, start, lead)) = best else { break };
            match seen.trucks()[truck].phase {
                Phase::Idle if start <= now && now < seen.closes() => actions.push(Action::Load { truck, order }),
                Phase::Leaving => {
                    going.entry(truck).or_insert(plant);
                }
                _ => {}
            }
            plan.bay[plant] = start + BATCH; // `start` is never before the bay is free
            let washed = due.max(start + lead) + pour_mean(seen.holds()) + WASH;
            plan.free[at] = Free { truck, when: washed, place: Place::Site(site) };
            back_from[at] = ways(plan.free[at].place);
        }
        for (truck, state) in seen.trucks().iter().enumerate() {
            if state.phase == Phase::Leaving {
                let home = seen.site_of(state).map_or(state.plant, |site| nearest_plant(plants, site));
                actions.push(Action::Return { truck, plant: going.get(&truck).copied().unwrap_or(home) });
            }
        }
        actions
    }
}
