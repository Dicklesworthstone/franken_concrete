//! The engine keeps its rules on 10,000 random small days per property and on every case of a small exhaustive set
//! (GATE-DSP-INVAR-01, plan §44.9). A failure is shrunk to its smallest day before it is reported.

use fconc_core::dispatch::{Commitment, Instance, Kind, Load, Pour, Trip, plan};
use fconc_core::gaterec::json::Json;
use fconc_core::time::{ConcreteTime, Interval};
use fconc_world::ceiling::{TWELFTHS, bad_luck, ceiling};
use fconc_world::day::{BATCH, CAPACITY, DISPOSE, Day, HOUR, Job, Order, Own, Plant, Point, SPARE, Shift, Sizes, Stop};
use fconc_world::ground::Ground;
use fconc_world::play::{Action, Event, Game, Phase, Seen, What};
use fconc_world::policy::{Dispatcher, Nearest, Punctual, Rolling, play, spent};
use fconc_world::score::score;
use fconc_world::slump;
use fconc_world::think::Pace;
use std::collections::{BTreeMap, BTreeSet};

const SCENARIOS: u64 = 10_000;

// ------------------------------------------------------------------------------------------- random small days
/// SplitMix64: the tests' own numbers, so that they don't lean on the draws under test.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: i64) -> i64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 1) as i64 % n
    }

    fn one_in(&mut self, n: i64) -> bool {
        self.below(n) == 0
    }

    fn point(&mut self) -> Point {
        Point { x: self.below(30_001) - 15_000, y: self.below(30_001) - 15_000 }
    }
}

/// Up to 3 plants, 6 trucks and 4 orders. Every other day keeps all times on a 10-minute grid and every phase at its
/// mean, so that many things happen in the same second.
fn scenario(seed: u64) -> Day {
    let mut rng = Rng(seed);
    let varies = seed.is_multiple_of(2);
    let grid = if varies { 1 } else { 600 };
    let opens = 600 * rng.below(60);
    let at = |rng: &mut Rng, from: i64, span: i64| from + rng.below(span / grid + 1) * grid;
    let plants: Vec<_> = (0..=rng.below(3)).map(|_| rng.point()).collect();
    let trucks = (0..=rng.below(6))
        .map(|_| Shift { plant: rng.below(plants.len() as i64) as usize, on_duty: at(&mut rng, opens, HOUR) })
        .collect();
    let orders = (0..=rng.below(4))
        .map(|key| {
            let called = if rng.one_in(3) { at(&mut rng, opens, 2 * HOUR) } else { opens };
            let start = at(&mut rng, called, 3 * HOUR);
            let cancelled = rng.one_in(3).then(|| at(&mut rng, called, 4 * HOUR));
            Order { key: key as u64, site: rng.point(), volume: 1 + rng.below(80), start, called, cancelled }
        })
        .collect();
    let stops = (0..plants.len())
        .filter_map(|plant| {
            let start = at(&mut rng, opens, 4 * HOUR);
            rng.one_in(2).then(|| Stop { plant, start, end: start + grid + at(&mut rng, 0, HOUR) })
        })
        .collect();
    let closes = at(&mut rng, opens + HOUR, 7 * HOUR);
    let plants = plants.into_iter().map(Plant::from).collect();
    let holds = CAPACITY;
    Day {
        seed,
        fork: None,
        varies,
        opens,
        closes,
        plants,
        trucks,
        orders,
        stops,
        tests: false,
        late: false,
        thinking: None,
        holds,
        own: None,
    }
}

// ------------------------------------------------------------------------------------------- dispatchers for tests
/// Sends every idle truck to the first order that wants concrete.
struct Eager;

impl Dispatcher for Eager {
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action> {
        let mut wants: Vec<_> = seen.orders().map(|(number, order)| (number, order.wanted())).collect();
        let mut actions = Vec::new();
        for (truck, state) in seen.trucks().iter().enumerate() {
            let Some((order, left)) = wants.iter_mut().find(|(_, left)| *left > 0) else { break };
            if state.phase == Phase::Idle && seen.now() < seen.closes() {
                actions.push(Action::Load { truck, order: *order });
                *left -= seen.holds();
            }
        }
        actions
    }
}

/// Does anything the rules allow.
struct Random(Rng);

impl Dispatcher for Random {
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action> {
        let rng = &mut self.0;
        let mut wants: Vec<_> = seen.orders().map(|(number, order)| (number, order.wanted())).collect();
        let mut actions = Vec::new();
        for (truck, state) in seen.trucks().iter().enumerate() {
            wants.retain(|(_, left)| *left > 0);
            if state.phase == Phase::Leaving && !rng.one_in(3) {
                actions.push(Action::Return { truck, plant: rng.below(seen.plants().len() as i64) as usize });
            }
            if state.phase == Phase::Idle && seen.now() < seen.closes() && !wants.is_empty() && rng.one_in(2) {
                let pick = rng.below(wants.len() as i64) as usize;
                actions.push(Action::Load { truck, order: wants[pick].0 });
                wants[pick].1 -= seen.holds();
            }
        }
        actions
    }
}

fn dispatcher(seed: u64) -> Box<dyn Dispatcher> {
    match seed / 2 % 4 {
        0 => Box::new(Nearest),
        1 if (seed / 8).is_multiple_of(2) => Box::new(Rolling::default()),
        1 => Box::new(Punctual::default()),
        2 => Box::new(Eager),
        _ => Box::new(Random(Rng(seed))),
    }
}

fn played(day: &Day) -> Game {
    play(day.clone(), dispatcher(day.seed).as_mut()).expect("every dispatcher here keeps the rules")
}

// ------------------------------------------------------------------------------------------- the auditor
/// Reads a finished day's log against the rules, without the engine's state.
fn audit(day: &Day, log: &[Event]) -> Result<(), String> {
    let mut last: Vec<Option<Event>> = vec![None; day.trucks.len()];
    let mut sent_at = vec![0; day.trucks.len()];
    let mut batched = vec![0; day.trucks.len()];
    let mut loaded = vec![0; day.trucks.len()];
    let mut first = vec![0; day.trucks.len()]; // the slump after five minutes
    let mut to_empty = vec![false; day.trucks.len()];
    let mut bay_free = vec![day.opens; day.plants.len()];
    let mut site_free: Vec<_> = (0..day.orders.len()).map(|order| day.ready(order)).collect();
    let mut told = vec![false; day.orders.len()]; // that the late crew is ready
    let mut given = vec![0; day.orders.len()];
    let mut poured = vec![0; day.orders.len()];
    let mut cancelled: Vec<Option<i64>> = vec![None; day.orders.len()];
    let mut clock = day.opens;
    for event in log {
        let wrong = |why: &str| Err(format!("{why}: {event}"));
        if event.at < clock {
            return wrong("the clock went back");
        }
        clock = event.at;
        let (Some(truck), Some(order)) = (event.truck, event.order) else {
            let order = event.order.unwrap_or(0);
            match event.what {
                What::Cancelled => cancelled[order] = Some(event.at),
                What::Ready => {
                    let late = event.at == day.ready(order) && event.at > day.orders[order].start;
                    if !late || told[order] || cancelled[order].is_some() {
                        return wrong("no site became ready then");
                    }
                    told[order] = true;
                }
                _ => {}
            }
            continue;
        };
        let before = last[truck];
        let previous = before.map(|event| event.what);
        let since = event.at - before.map_or(0, |event| event.at);
        let site = day.orders[order].site;
        let turning = event.at - loaded[truck];
        // When the site could look at this truck's load.
        let turn = before.map_or(0, |before| match before.what {
            What::Watered => before.at + slump::MIXING,
            _ => before.at.max(site_free[order]),
        });
        let mut mean = None;
        let allowed = match event.what {
            What::Sent => {
                !to_empty[truck] && matches!(previous, None | Some(What::Unsent | What::Back | What::Disposed))
            }
            What::Unsent | What::Loading => previous == Some(What::Sent),
            What::Loaded => {
                mean = Some(day.batch());
                previous == Some(What::Loading)
            }
            What::Left => {
                mean = Some(day.yard());
                previous == Some(What::Loaded)
            }
            What::Arrived => {
                mean = Some(day.plants[before.and_then(|event| event.plant).unwrap_or(0)].out_mean(site));
                previous == Some(What::Left)
            }
            What::Watered => previous == Some(What::Arrived),
            What::Pouring => matches!(previous, Some(What::Arrived | What::Watered)),
            What::Poured => {
                mean = Some(day.pours(order, event.volume));
                previous == Some(What::Pouring)
            }
            What::Washed => {
                mean = Some(day.wash());
                previous == Some(What::Poured)
            }
            What::Refused => {
                let in_yard = previous == Some(What::Loaded);
                in_yard && cancelled[order].is_some() || matches!(previous, Some(What::Arrived | What::Watered))
            }
            What::Returning => {
                // At once, or when somebody has thought about it.
                let in_time = day.thinking.map_or(since == 0, |pace| since >= pace.seconds(0));
                in_time && matches!(previous, Some(What::Washed | What::Refused))
            }
            What::Back => {
                mean = Some(day.plants[event.plant.expect("a plant")].back_mean(site));
                previous == Some(What::Returning)
            }
            What::Disposed => {
                mean = Some(DISPOSE);
                matches!(previous, Some(What::Back | What::Refused))
            }
            What::Called | What::Cancelled | What::Ready | What::Stopped | What::Resumed => false,
        };
        if !allowed {
            return wrong(&format!("a truck cannot do this after {previous:?}"));
        }
        if !day.varies && mean.is_some_and(|mean| mean != since) {
            return wrong(&format!("this phase takes {mean:?} s, not {since}"));
        }
        if event.what != What::Sent
            && before.is_some_and(|before| (before.order, before.load) != (event.order, event.load))
        {
            return wrong("the truck changed its load on the way");
        }
        match event.what {
            What::Sent => {
                let known = &day.orders[order];
                given[order] += event.volume;
                sent_at[truck] = event.at;
                if event.at < known.called || event.at >= day.closes || cancelled[order].is_some() {
                    return wrong("this order could not be served then");
                }
                if event.at < day.trucks[truck].on_duty {
                    return wrong("the driver's shift had not begun");
                }
                if given[order] > known.volume || !(1..=day.holds).contains(&event.volume) {
                    return wrong("wrong volume");
                }
            }
            What::Unsent => given[order] -= event.volume,
            What::Loading => {
                let plant = event.plant.expect("a plant");
                let mut starts = sent_at[truck].max(bay_free[plant]);
                for stop in day.stops.iter().filter(|stop| stop.plant == plant) {
                    if (stop.start..stop.end).contains(&starts) {
                        starts = stop.end;
                    }
                }
                if event.at != starts {
                    return wrong(&format!("the bay could take this truck at {starts}"));
                }
                batched[truck] = event.at;
                bay_free[plant] = i64::MAX; // until it is loaded
            }
            What::Loaded => {
                let plant = event.plant.expect("a plant");
                bay_free[plant] = event.at;
                loaded[truck] = event.at;
                first[truck] = slump::first(day, plant, order, event.load.expect("a load"));
            }
            What::Watered => {
                if event.at != turn {
                    return wrong(&format!("the site could test this load at {turn}"));
                }
                let old = event.at - batched[truck] > day.limit(order);
                if !day.tests || old || cancelled[order].is_some() || !slump::stiff(first[truck], turning) {
                    return wrong("this load wanted no water");
                }
                first[truck] = slump::after_water(day, order, event.load.expect("a load"), first[truck], turning);
                site_free[order] = i64::MAX; // until the load is poured or refused
            }
            What::Pouring => {
                if event.at != turn {
                    return wrong(&format!("the site could take this truck at {turn}"));
                }
                let off = day.tests && !slump::fits(first[truck], turning);
                if event.at - batched[truck] > day.limit(order) || cancelled[order].is_some() || off {
                    return wrong("this load had to be refused");
                }
                site_free[order] = i64::MAX;
            }
            What::Poured => {
                site_free[order] = event.at;
                poured[order] += event.volume;
            }
            What::Disposed => to_empty[truck] = false,
            What::Refused => {
                to_empty[truck] = true;
                given[order] -= event.volume;
                if cancelled[order].is_none() {
                    let wants_water = previous == Some(What::Arrived) && slump::stiff(first[truck], turning);
                    let off = day.tests && !wants_water && !slump::fits(first[truck], turning);
                    if event.at - batched[truck] <= day.limit(order) && !off {
                        return wrong("this load was good");
                    }
                    if event.at != turn {
                        return wrong(&format!("the site could refuse this load at {turn}"));
                    }
                }
                if previous == Some(What::Watered) {
                    site_free[order] = event.at;
                }
            }
            _ => {}
        }
        last[truck] = Some(*event);
    }
    for (truck, last) in last.iter().enumerate() {
        if !last.is_none_or(|event| matches!(event.what, What::Unsent | What::Back | What::Disposed)) {
            return Err(format!("truck {truck} never came home"));
        }
    }
    if let Some(truck) = to_empty.iter().position(|full| *full) {
        return Err(format!("truck {truck} still holds refused concrete"));
    }
    for (order, told) in told.iter().enumerate() {
        let ready = day.ready(order);
        if *told != (ready > day.orders[order].start && cancelled[order].is_none_or(|at| at > ready)) {
            return Err(format!("the site of order {order} is ready at {ready}, and the log says otherwise"));
        }
    }
    if given != poured {
        return Err(format!("given to trucks and not refused: {given:?}; poured: {poured:?}"));
    }
    Ok(())
}

/// The most loads that the finite engine takes at once.
const AT_ONCE: usize = 256;

/// The finite engine's own capacity code, asked whether the realized day fits: one bay a plant, one load a truck, one
/// pour a site, and every pour of an order in its order. A day with too many loads is shown to it in pairs of parts:
/// everything has one slot, so uses that clash do so in a pair.
fn finite_engine_accepts(day: &Day, log: &[Event]) -> Result<(), String> {
    let time = |seconds: i64| ConcreteTime(seconds * 1_000_000);
    let mut resources = BTreeMap::new();
    resources.extend((0..day.plants.len()).map(|n| (format!("plant {n}"), (Kind::Plant, 1))));
    resources.extend((0..day.trucks.len()).map(|n| (format!("truck {n}"), (Kind::Truck, 1))));
    resources.extend((0..day.orders.len()).map(|n| (format!("pump {n}"), (Kind::Pump, 1))));
    let mut open: BTreeMap<usize, Trip> = BTreeMap::new();
    let mut refused = BTreeSet::new();
    let mut commitments = Vec::new();
    let mut loads: BTreeMap<usize, BTreeMap<ConcreteTime, Load>> = BTreeMap::new();
    for event in log {
        let (Some(truck), Some(order)) = (event.truck, event.order) else { continue };
        let at = time(event.at);
        match event.what {
            What::Loading => {
                let plant = format!("plant {}", event.plant.expect("a plant"));
                let trip = Trip {
                    id: "as played".into(),
                    plant,
                    truck: format!("truck {truck}"),
                    batch: at,
                    depart: at,
                    discharge: at,
                    finish: at,
                    returned: at,
                };
                open.insert(truck, trip);
            }
            What::Loaded => open.get_mut(&truck).expect("loading").depart = at,
            What::Pouring => open.get_mut(&truck).expect("loading").discharge = at,
            What::Poured => open.get_mut(&truck).expect("loading").finish = at,
            What::Refused => {
                refused.insert(truck);
            }
            What::Back if !refused.contains(&truck) => {
                let mut trip = open.remove(&truck).expect("loading");
                trip.returned = at;
                let id = format!("load {}", event.load.expect("a load"));
                let load = Load { id, volume_yd3: event.volume.unsigned_abs(), alternatives: vec![trip] };
                loads.entry(order).or_default().insert(load.alternatives[0].discharge, load);
            }
            What::Disposed => {
                refused.remove(&truck);
                let trip = open.remove(&truck).expect("loading");
                for (resource, end) in [(trip.plant, trip.depart), (trip.truck, at)] {
                    let window = Interval::new(trip.batch, end).expect("it takes time");
                    commitments.push((order, Commitment { resource, window, slots: 1 }));
                }
            }
            _ => {}
        }
    }
    let window = |order: usize| Interval::new(time(day.orders[order].start), time(1_000_000)).expect("not empty");
    let long = loads.values().map(BTreeMap::len).sum::<usize>() > AT_ONCE;
    let pairs: &[[usize; 2]] = if long { &[[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]] } else { &[[0, 1]] };
    let parts = if long { 4 } else { 2 };
    for pair in pairs {
        let mine = |order: usize| pair.contains(&(order % parts));
        let pours = loads.iter().filter(|(order, _)| mine(**order)).map(|(order, loads)| Pour {
            id: format!("order {order}"),
            pump: format!("pump {order}"),
            window: window(*order),
            max_gap_us: None,
            loads: loads.values().cloned().collect(),
        });
        let input = Instance {
            as_of: time(day.opens),
            resources: resources.clone(),
            commitments: commitments.iter().filter(|(order, _)| mine(*order)).map(|(_, held)| held.clone()).collect(),
            pours: pours.collect(),
        };
        let report = plan(&input).map_err(|refused| format!("the finite engine: {refused}"))?;
        if !report.selection.iter().all(Option::is_some) {
            return Err("the finite engine finds two uses of one thing at one time".into());
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------- shrinking
/// The smallest day that still fails, by leaving out one thing at a time.
fn shrink(mut day: Day, fails: &dyn Fn(&Day) -> bool) -> Day {
    loop {
        let mut smaller = Vec::new();
        for n in 0..day.orders.len() {
            let mut less = day.clone();
            less.orders.remove(n);
            if let Some(own) = &mut less.own {
                own.jobs.remove(n);
            }
            smaller.push(less);
            if day.orders[n].volume > CAPACITY {
                let mut less = day.clone();
                less.orders[n].volume -= CAPACITY;
                smaller.push(less);
            }
            if day.orders[n].cancelled.is_some() {
                let mut less = day.clone();
                less.orders[n].cancelled = None;
                smaller.push(less);
            }
        }
        for n in 0..day.trucks.len() {
            let mut less = day.clone();
            less.trucks.remove(n);
            smaller.push(less);
        }
        for n in 0..day.stops.len() {
            let mut less = day.clone();
            less.stops.remove(n);
            smaller.push(less);
        }
        if day.tests {
            smaller.push(Day { tests: false, ..day.clone() });
        }
        if day.late {
            smaller.push(Day { late: false, ..day.clone() });
        }
        if day.thinking.is_some() {
            smaller.push(Day { thinking: None, ..day.clone() });
        }
        let Some(next) = smaller.into_iter().find(|less| fails(less)) else { return day };
        day = next;
    }
}

/// Checks a property on every day, and reports the smallest failure.
fn holds(days: impl Iterator<Item = Day>, property: &dyn Fn(&Day) -> Result<(), String>) {
    for day in days {
        if property(&day).is_err() {
            let least = shrink(day, &|day| property(day).is_err());
            panic!("{}\n{least:#?}", property(&least).expect_err("it still fails"));
        }
    }
}

// ------------------------------------------------------------------------------------------- the five properties
/// Conservation, and everything else that a log can show: the auditor accepts it, and so does the finite engine.
fn lawful(day: &Day) -> Result<(), String> {
    let mut game = Game::new(day.clone());
    let mut dispatcher = dispatcher(day.seed);
    while game.advance() {
        let actions = dispatcher.decide(game.seen());
        let seconds = spent(&game, dispatcher.as_ref(), &actions);
        game.answer(&actions, seconds).map_err(|refused| refused.to_string())?;
        // At every decision, what was ordered is poured, on its way, or still wanted.
        for (number, order) in game.seen().orders() {
            let busy =
                [Phase::InLine, Phase::Loading, Phase::InTheYard, Phase::DrivingOut, Phase::Waiting, Phase::Pouring];
            let on_its_way: i64 = (game.seen().trucks().iter())
                .filter(|truck| busy.contains(&truck.phase))
                .filter_map(|truck| truck.load.filter(|load| load.order == number))
                .map(|load| load.volume)
                .sum();
            if order.sent != order.poured + on_its_way
                || (!order.cancelled && order.sent + order.wanted() != order.volume)
            {
                return Err(format!("order {number} at {}: {on_its_way} on its way, {order:?}", game.seen().now()));
            }
        }
    }
    audit(day, game.log())?;
    finite_engine_accepts(day, game.log())
}

/// A day ends with every load delivered, or cancelled, or with no truck free before the plants closed.
fn progresses(day: &Day) -> Result<(), String> {
    let game = play(day.clone(), &mut Eager).map_err(|refused| refused.to_string())?;
    let last = |of: &dyn Fn(&Event) -> bool| game.log().iter().rfind(|event| of(event)).map(|event| event.at);
    for (number, _) in game.seen().orders().filter(|(_, order)| order.wanted() > 0) {
        let gives_back = |what| matches!(what, What::Called | What::Refused | What::Unsent);
        let wanting = last(&|event| event.order == Some(number) && gives_back(event.what)).unwrap_or(day.opens);
        for (truck, shift) in day.trucks.iter().enumerate() {
            let free = last(&|event| event.truck == Some(truck)).unwrap_or(shift.on_duty);
            if wanting.max(free) < day.closes {
                return Err(format!(
                    "order {number} wants concrete from {wanting} on, and truck {truck} is free from {free}"
                ));
            }
        }
    }
    Ok(())
}

/// Nobody earns more than the ceiling once every drawn time is put at its mean. Returns what is left below it.
fn below_the_ceiling(day: &Day) -> Result<i64, String> {
    let game = played(day);
    let (top, luck) = (ceiling(day), bad_luck(day, game.log()));
    let left = top - luck - TWELFTHS * score(day, game.log()).total();
    if left < 0 { Err(format!("{left} twelfths of a cent left below {top}, with bad luck {luck}")) } else { Ok(left) }
}

/// Moving every clock by the same amount moves every event by that amount.
fn shifts(day: &Day) -> Result<(), String> {
    let by = 12_345;
    let mut moved = day.clone();
    moved.opens += by;
    moved.closes += by;
    moved.trucks.iter_mut().for_each(|truck| truck.on_duty += by);
    for order in &mut moved.orders {
        order.called += by;
        order.start += by;
        order.cancelled = order.cancelled.map(|at| at + by);
    }
    for stop in &mut moved.stops {
        stop.start += by;
        stop.end += by;
    }
    let mut log = played(&moved).log().to_vec();
    log.iter_mut().for_each(|event| event.at -= by);
    if log == played(day).log() { Ok(()) } else { Err("the moved day went another way".into()) }
}

/// Other numbers for the trucks and the orders change nothing but the numbers. The recorded actions are played again,
/// because a dispatcher may break ties by number and the engine may not.
fn renames(day: &Day) -> Result<(), String> {
    let (trucks, orders) = (day.trucks.len(), day.orders.len());
    let (truck_name, order_name) = (|n: usize| trucks - 1 - n, |n: usize| orders - 1 - n);
    let mut renamed = day.clone();
    renamed.trucks.reverse();
    renamed.orders.reverse();
    if let Some(own) = &mut renamed.own {
        own.jobs.reverse();
    }
    let (mut game, mut twin) = (Game::new(day.clone()), Game::new(renamed));
    let mut dispatcher = dispatcher(day.seed);
    while game.advance() {
        let actions = dispatcher.decide(game.seen());
        let other: Vec<_> = (actions.iter())
            .map(|action| match *action {
                Action::Load { truck, order } => Action::Load { truck: truck_name(truck), order: order_name(order) },
                Action::Return { truck, plant } => Action::Return { truck: truck_name(truck), plant },
            })
            .collect();
        if !twin.advance() || twin.seen().now() != game.seen().now() {
            return Err(format!("the renamed day has no decision at {}", game.seen().now()));
        }
        let seconds = spent(&game, dispatcher.as_ref(), &actions);
        let lapsed = game.answer(&actions, seconds).map_err(|refused| refused.to_string())?;
        let others = twin.answer(&other, seconds).map_err(|refused| format!("renamed: {refused}"))?;
        if others != lapsed.into_iter().map(truck_name).collect::<Vec<_>>() {
            return Err(format!("other loads lapsed on the renamed day before {}", game.seen().now()));
        }
    }
    if twin.advance() {
        return Err("the renamed day goes on".into());
    }
    let mut names = twin.log().to_vec();
    for event in &mut names {
        event.truck = event.truck.map(truck_name);
        event.order = event.order.map(order_name);
    }
    let mut log = game.log().to_vec();
    log.sort_unstable();
    names.sort_unstable();
    if log == names { Ok(()) } else { Err("the renamed day went another way".into()) }
}

/// The same day up to and including `time`. Nothing after it needs to agree.
fn with_other_future(day: &Day, time: i64, rng: &mut Rng) -> Day {
    let mut twin = day.clone();
    twin.fork = Some((time, day.seed + 1));
    for order in &mut twin.orders {
        if order.called > time {
            let called = time + 1 + rng.below(2 * HOUR);
            let (site, volume, start) = (rng.point(), 1 + rng.below(80), called + rng.below(2 * HOUR));
            *order = Order { key: order.key, site, volume, start, called, cancelled: None };
        }
        if order.cancelled.is_none_or(|at| at > time) {
            order.cancelled = rng.one_in(2).then(|| order.called.max(time + 1) + rng.below(HOUR));
        }
    }
    twin.stops.retain(|stop| stop.start <= time);
    for stop in twin.stops.iter_mut().filter(|stop| stop.end > time) {
        stop.end = time + 1 + rng.below(HOUR);
    }
    for plant in 0..twin.plants.len() {
        if !twin.stops.iter().any(|stop| stop.plant == plant) && rng.one_in(2) {
            let start = time + 1 + rng.below(HOUR);
            twin.stops.push(Stop { plant, start, end: start + 1 + rng.below(HOUR) });
        }
    }
    twin
}

/// The moment from which the two futures of a day differ.
fn parting(day: &Day) -> i64 {
    day.opens + Rng(day.seed ^ 0xF0).below(5 * HOUR)
}

fn until(log: &[Event], time: i64) -> &[Event] {
    &log[..log.partition_point(|event| event.at <= time)]
}

/// Two days that agree on everything up to a moment are played alike up to that moment, under `make`'s dispatchers.
fn no_foresight(day: &Day, make: &dyn Fn(&Day) -> Box<dyn Dispatcher>) -> Result<bool, String> {
    let time = parting(day);
    let twin = with_other_future(day, time, &mut Rng(day.seed ^ 0xF1));
    let (one, other) = (play(day.clone(), make(day).as_mut()), play(twin.clone(), make(&twin).as_mut()));
    let (one, other) = (one.map_err(|e| e.to_string())?, other.map_err(|e| e.to_string())?);
    if until(one.log(), time) != until(other.log(), time) {
        return Err(format!("the two futures part after {time}, but the days differ before"));
    }
    Ok(one.log() != other.log())
}

fn varying() -> impl Iterator<Item = Day> {
    (0..SCENARIOS).map(|seed| Day { varies: true, ..scenario(seed) })
}

#[test]
fn conservation_and_every_rule_the_log_shows() {
    holds((0..SCENARIOS).map(scenario), &lawful);
}

#[test]
fn progress() {
    holds((0..SCENARIOS).map(scenario), &progresses);
}

#[test]
fn time_shift() {
    holds((0..SCENARIOS).map(scenario), &shifts);
}

#[test]
fn renaming() {
    holds((0..SCENARIOS).map(scenario), &renames);
}

#[test]
fn no_foresight_and_the_futures_do_differ() {
    holds(varying(), &|day| no_foresight(day, &|day| dispatcher(day.seed)).map(|_| ()));
    let differ = varying().take(1_000).filter(|day| no_foresight(day, &|day| dispatcher(day.seed)) == Ok(true)).count();
    assert!(differ > 700, "only {differ} of 1,000 pairs differ at all, so the test sees little");
}

/// A third of these orders are cancelled, and a quarter of the days have a dispatcher that does anything it may.
#[test]
fn no_dispatcher_beats_the_ceiling() {
    holds((0..SCENARIOS).map(scenario), &|day| below_the_ceiling(day).map(|_| ()));
    for seed in 0..60 {
        let left = below_the_ceiling(&Day::new(seed)).unwrap_or_else(|why| panic!("day {seed}: {why}"));
        assert!(left > 0, "day {seed}: nobody runs a full day without waiting");
    }
}

/// The mean of what no dispatcher could know is zero: within 4 standard errors, over the days on which times are drawn.
fn averages_nothing(days: impl Iterator<Item = Day>) {
    let luck: Vec<f64> = days.map(|day| bad_luck(&day, played(&day).log()) as f64).collect();
    let n = luck.len() as f64;
    let mean = luck.iter().sum::<f64>() / n;
    let error = (luck.iter().map(|luck| (luck - mean).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt();
    assert!(error > 0.0 && mean.abs() < 4.0 * error, "{mean} twelfths of a cent a day, standard error {error}");
}

#[test]
fn bad_luck_averages_nothing() {
    averages_nothing(varying());
}

/// Sites that test the slump change what is poured and when, and none of the rules (plan §44.29).
#[test]
fn every_rule_holds_where_sites_test_the_slump() {
    let days = || (0..SCENARIOS).map(|seed| scenario(seed).tested());
    for property in [lawful, progresses, shifts, renames] {
        holds(days(), &property);
    }
    holds(varying().map(Day::tested), &|day| no_foresight(day, &|day| dispatcher(day.seed)).map(|_| ()));
    holds(days(), &|day| below_the_ceiling(day).map(|_| ()));
    averages_nothing(varying().map(Day::tested));
    let watered = days().take(1_000).filter(|day| played(day).log().iter().any(|event| event.what == What::Watered));
    let watered = watered.count();
    assert!(watered > 50, "only {watered} of 1,000 days have a load that gets water, so the test sees little");
}

/// Trucks of 10 yd³ (plan §44.10) carry other loads, under the same rules.
#[test]
fn every_rule_holds_with_larger_trucks() {
    let days = || (0..SCENARIOS).map(|seed| Day { holds: Sizes::Us.holds(), ..scenario(seed) });
    for property in [lawful, progresses, shifts, renames] {
        holds(days(), &property);
    }
    holds(days(), &|day| below_the_ceiling(day).map(|_| ()));
    let larger = days().take(1_000).filter(|day| played(day).log().iter().any(|event| event.volume > CAPACITY)).count();
    assert!(larger > 500, "only {larger} of 1,000 days have a load that the toy's trucks don't hold");
    for seed in 0..12 {
        let day = Day::sized(seed, None, Sizes::Us);
        lawful(&day).unwrap_or_else(|why| panic!("day {seed} with US-sized orders: {why}"));
        below_the_ceiling(&day).unwrap_or_else(|why| panic!("day {seed} with US-sized orders: {why}"));
    }
}

/// The same day with times, pours and limits of its own, as a supplied day has them.
fn supplied(day: Day) -> Day {
    let mut rng = Rng(day.seed ^ 0x0B);
    // A file gives whole minutes. With less a phase could take no time at all, which the checker does not allow.
    let grid = if day.varies { 60 } else { 600 };
    let mut time = |most: i64| grid * (1 + rng.below(most / grid));
    let [batch, yard, wash] = [time(1_200), time(1_800), time(1_200)];
    let jobs =
        day.orders.iter().map(|_| Job { limit: time(9_000), pace: [HOUR / 2, time(120 * grid) / grid] }).collect();
    Day { own: Some(Own { batch, yard, wash, jobs }), ..day }
}

/// A supplied day has its own times, paces and limits (plan §44.53), under the same rules. The two dispatchers that plan
/// load for no order at a plant whose way leaves too little of its limit, and others may.
#[test]
fn every_rule_holds_on_supplied_days() {
    let days = || (0..SCENARIOS).map(|seed| supplied(scenario(seed)));
    for property in [lawful, progresses, shifts, renames] {
        holds(days(), &property);
    }
    holds(varying().map(supplied), &|day| no_foresight(day, &|day| dispatcher(day.seed)).map(|_| ()));
    let (mut ruled_out, mut old) = (0, 0);
    for day in days().take(2_000) {
        for mut plans in [Box::new(Rolling::default()) as Box<dyn Dispatcher>, Box::new(Punctual::default())] {
            let game = play(day.clone(), plans.as_mut()).expect("it keeps the rules");
            for event in game.log().iter().filter(|event| event.what == What::Loading) {
                let (plant, order) = (event.plant.expect("a plant"), event.order.expect("an order"));
                let way = day.batch() + day.yard() + day.plants[plant].out_mean(day.orders[order].site);
                assert!(way + SPARE <= day.limit(order), "{event} takes {way} s on average: {day:#?}");
            }
            old += usize::from(game.log().iter().any(|event| event.what == What::Refused));
        }
        let far = |order: usize| (0..day.plants.len()).any(|plant| !day.serves(plant, order));
        ruled_out += usize::from((0..day.orders.len()).any(far));
    }
    assert!(ruled_out > 1_000, "on only {ruled_out} of 2,000 days a plant is too far for an order");
    assert!(old > 100, "only {old} of 4,000 plays have a refused load, so the limits test little");
}

/// Sites that are not always ready at the ordered time (plan §44.10) change when is poured, and none of the rules.
#[test]
fn every_rule_holds_where_sites_are_late() {
    let days = || (0..SCENARIOS).map(|seed| scenario(seed).with_late_sites());
    for property in [lawful, progresses, shifts, renames] {
        holds(days(), &property);
    }
    holds(varying().map(Day::with_late_sites), &|day| no_foresight(day, &|day| dispatcher(day.seed)).map(|_| ()));
    holds(days(), &|day| below_the_ceiling(day).map(|_| ()));
    holds(days().map(Day::tested), &lawful);
    averages_nothing(varying().map(Day::with_late_sites));
    let waits = |day: &Day| {
        let log = played(day).log().to_vec();
        let ready: BTreeMap<_, _> =
            log.iter().filter(|event| event.what == What::Ready).map(|event| (event.order, event.at)).collect();
        log.iter().any(|event| event.what == What::Pouring && ready.get(&event.order) == Some(&event.at))
    };
    let waited = days().take(1_000).filter(waits).count();
    assert!(waited > 200, "only {waited} of 1,000 days have a truck that waits for its site, so the test sees little");
    for seed in 0..12 {
        let day = Day::sized(seed, None, Sizes::Us).with_late_sites();
        lawful(&day).unwrap_or_else(|why| panic!("day {seed} with late sites: {why}"));
        below_the_ceiling(&day).unwrap_or_else(|why| panic!("day {seed} with late sites: {why}"));
    }
}

/// A dispatcher whose thinking takes time (plan §28.6) finds the same rules, and learns nothing in advance by it.
#[test]
fn every_rule_holds_while_the_dispatcher_thinks() {
    for (n, pace) in Pace::ALL.into_iter().enumerate() {
        let mine = move |day: &Day| day.seed % 3 == n as u64;
        let days = || (0..SCENARIOS).map(scenario).filter(mine).map(|day| day.with_thinking(pace));
        for property in [lawful, shifts, renames] {
            holds(days(), &property);
        }
        holds(days(), &|day| below_the_ceiling(day).map(|_| ()));
        holds(days().map(Day::with_late_sites).map(Day::tested), &lawful);
        holds(varying().filter(mine).map(|day| day.with_thinking(pace)), &|day| {
            no_foresight(day, &|day| dispatcher(day.seed)).map(|_| ())
        });
    }
    let thought = (0..SCENARIOS).map(|seed| played(&scenario(seed).with_thinking(Pace::Double)).thought());
    let (slowed, lapsed) = thought.fold((0, 0), |(slowed, lapsed), thought| {
        (slowed + u64::from(thought.seconds > 0), lapsed + u64::from(thought.lapsed > 0))
    });
    assert!(slowed > SCENARIOS / 2, "only {slowed} days have a decision");
    assert!(lapsed > SCENARIOS / 250, "a load lapsed on only {lapsed} days, so the test sees little");
}

/// The seeded full-size day is under the same rules, and its other-future twin agrees with it up to the parting. After
/// that they differ, unless the day was over by then (day 59 has 12 orders, all served by 15:23).
#[test]
fn full_days_keep_the_rules() {
    let mut parted = 0;
    for seed in 0..60 {
        let day = Day::new(seed);
        let game = played(&day);
        audit(&day, game.log()).unwrap_or_else(|why| panic!("day {seed}: {why}"));
        finite_engine_accepts(&day, game.log()).unwrap_or_else(|why| panic!("day {seed}: {why}"));
        let time = 8 * HOUR + 1_000 * seed as i64 % (9 * HOUR);
        let twin = played(&Day::with_other_future(seed, time, seed + 1_000));
        assert_eq!(until(game.log(), time), until(twin.log(), time), "day {seed} until {time}");
        if game.log().last().is_some_and(|event| event.at > time) {
            assert_ne!(game.log(), twin.log(), "day {seed}: the other future is the same");
            parted += 1;
        }
    }
    assert!(parted > 50, "only {parted} of 60 days were still running at the parting, so the test sees little");
}

/// Seven real plants with 81 trucks and real roads (plan §44.28): the same rules, and the same ceiling.
#[test]
fn days_on_real_ground_keep_the_rules() {
    let table = Json::parse(include_str!("../../../archive/twin/ground.json")).expect("JSON");
    let ground = Ground::read(&table).expect("plants, homes and roads");
    for seed in 0..12 {
        let day = Day::on(&ground, seed);
        for property in [lawful, progresses, shifts, renames] {
            property(&day).unwrap_or_else(|why| panic!("day {seed} on real ground: {why}"));
        }
        let left = below_the_ceiling(&day).unwrap_or_else(|why| panic!("day {seed} on real ground: {why}"));
        assert!(left > 0, "day {seed}: nobody runs a full day without waiting");
    }
    a_clash_on_a_long_day_is_found(&Day::on(&ground, 0));
}

/// One second of overlap between two orders in one bay, for each pair of the parts in which the finite engine sees a
/// long day.
fn a_clash_on_a_long_day_is_found(day: &Day) {
    let log = play(day.clone(), &mut Nearest).expect("keeps the rules").log().to_vec();
    assert!(log.iter().filter(|event| event.what == What::Poured).count() > AT_ONCE, "this day is not long");
    assert_eq!(finite_engine_accepts(day, &log), Ok(()));
    let mut seen = BTreeSet::new();
    for (n, event) in log.iter().enumerate().filter(|(_, event)| event.what == What::Loading) {
        // The bay's last load left it in this very second.
        let last = log[..n].iter().rfind(|last| last.what == What::Loaded && last.plant == event.plant);
        let Some(last) = last.filter(|last| last.at == event.at) else { continue };
        let [one, other] = [last, event].map(|event| event.order.expect("an order") % 4);
        if one != other && seen.insert([one.min(other), one.max(other)]) {
            let mut overlap = log.clone();
            overlap[n].at -= 1;
            assert!(finite_engine_accepts(day, &overlap).is_err(), "the finite engine misses {last} and {event}");
        }
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
}

// ------------------------------------------------------------------------------------------- every small case
/// Every day with one plant, 1 or 2 trucks, 1 or 2 orders, at most 3 loads, at most one stop and one cancellation,
/// with every time on a 5-point grid.
fn small_days() -> impl Iterator<Item = Day> {
    const GRID: [i64; 5] = [0, 900, 1_800, 2_700, 3_600];
    let stops: Vec<_> = std::iter::once(None)
        .chain((0..5).flat_map(|a| (a + 1..5).map(move |b| Some(Stop { plant: 0, start: GRID[a], end: GRID[b] }))))
        .collect();
    let trucks = [vec![0], vec![1_800], vec![0, 0], vec![0, 1_800], vec![1_800, 0], vec![1_800, 1_800]];
    let loads = [vec![1], vec![2], vec![3], vec![1, 1], vec![1, 2], vec![2, 1]];
    let mut days = Vec::new();
    for loads in &loads {
        let starts = if loads.len() == 1 { 5 } else { 25 };
        for (start, trucks) in (0..starts).flat_map(|start| trucks.iter().map(move |trucks| (start, trucks))) {
            for (stop, cancelled) in stops.iter().flat_map(|stop| (0..6).map(move |c| (stop, GRID.get(c).copied()))) {
                let order = |n: usize| Order {
                    key: n as u64,
                    site: Point { x: 8_000 * (n as i64 + 1), y: 0 },
                    volume: loads[n] * CAPACITY,
                    start: GRID[if n == 0 { start % 5 } else { start / 5 }],
                    called: 0,
                    cancelled: cancelled.filter(|_| n == 0),
                };
                days.push(Day {
                    seed: 0,
                    fork: None,
                    varies: false,
                    opens: 0,
                    closes: 4 * HOUR,
                    plants: vec![Plant::from(Point { x: 0, y: 0 })],
                    trucks: trucks.iter().map(|on_duty| Shift { plant: 0, on_duty: *on_duty }).collect(),
                    orders: (0..loads.len()).map(order).collect(),
                    stops: stop.iter().copied().collect(),
                    tests: false,
                    late: false,
                    thinking: None,
                    holds: CAPACITY,
                    own: None,
                });
            }
        }
    }
    days.into_iter()
}

/// The days' seeds only choose the dispatcher here.
fn small_days_for(dispatcher: u64) -> impl Iterator<Item = Day> {
    small_days().map(move |day| Day { seed: 2 * dispatcher, ..day })
}

#[test]
fn every_small_case_nearest() {
    holds(small_days_for(0), &|day| lawful(day).and_then(|()| renames(day)));
}

#[test]
fn every_small_case_rolling() {
    holds(small_days_for(1), &|day| lawful(day).and_then(|()| renames(day)));
}

#[test]
fn every_small_case_punctual() {
    assert!(small_days_for(5).all(|day| day.seed / 2 % 4 == 1 && day.seed / 8 % 2 == 1));
    holds(small_days_for(5), &|day| lawful(day).and_then(|()| renames(day)));
}

#[test]
fn every_small_case_eager() {
    assert_eq!(small_days().count(), (3 * 5 + 3 * 25) * 6 * 11 * 6);
    holds(small_days_for(2), &|day| lawful(day).and_then(|()| renames(day)).and_then(|()| progresses(day)));
}

#[test]
fn every_small_case_stays_below_the_ceiling() {
    for dispatcher in [0, 1, 2, 5] {
        holds(small_days_for(dispatcher), &|day| below_the_ceiling(day).map(|_| ()));
    }
}

#[test]
fn every_small_case_where_sites_test_the_slump() {
    for dispatcher in [0, 1, 2, 5] {
        holds(small_days_for(dispatcher).map(Day::tested), &|day| {
            lawful(day).and_then(|()| renames(day)).and_then(|()| below_the_ceiling(day).map(|_| ()))
        });
    }
}

// ------------------------------------------------------------------------------------------- what the old engine did
fn one_plant(trucks: usize, orders: Vec<Order>, stops: Vec<Stop>) -> Day {
    Day {
        seed: 0,
        fork: None,
        varies: false,
        opens: 0,
        closes: 10 * HOUR,
        plants: [0, 50_000].map(|x| Plant::from(Point { x, y: 0 })).to_vec(),
        trucks: vec![Shift { plant: 0, on_duty: 0 }; trucks],
        orders,
        stops,
        tests: false,
        late: false,
        thinking: None,
        holds: CAPACITY,
        own: None,
    }
}

fn order(x: i64, loads: i64, start: i64) -> Order {
    Order { key: 0, site: Point { x, y: 0 }, volume: loads * CAPACITY, start, called: 0, cancelled: None }
}

fn times(game: &Game, what: What, order: usize) -> Vec<i64> {
    game.log().iter().filter(|event| event.what == what && event.order == Some(order)).map(|event| event.at).collect()
}

/// FX-DSP-FIT-02: a stop that nobody knows of yet holds nothing back.
#[test]
fn fx_dsp_fit_02_a_stop_ahead_holds_nothing_back() {
    let free = play(one_plant(1, vec![order(9_000, 1, 0)], vec![]), &mut Eager).expect("keeps the rules");
    let stop = Stop { plant: 0, start: BATCH - 1, end: 5 * HOUR };
    let stopped = play(one_plant(1, vec![order(9_000, 1, 0)], vec![stop]), &mut Eager).expect("keeps the rules");
    assert_eq!(times(&stopped, What::Loading, 0), [0]);
    assert_eq!(times(&stopped, What::Poured, 0), times(&free, What::Poured, 0));
}

/// FX-DSP-FIT-03: one plant's stop does not hold back an order that another plant serves.
#[test]
fn fx_dsp_fit_03_trouble_at_one_plant_stays_there() {
    let mut day = one_plant(1, vec![order(5_000, 1, 0), order(45_000, 1, 0)], vec![]);
    day.trucks.push(Shift { plant: 1, on_duty: 0 });
    let calm = play(day.clone(), &mut Nearest).expect("keeps the rules");
    day.stops = vec![Stop { plant: 0, start: 0, end: 5 * HOUR }];
    let stopped = play(day, &mut Nearest).expect("keeps the rules");
    assert_eq!(times(&stopped, What::Loading, 0), [5 * HOUR]);
    assert_eq!(times(&stopped, What::Poured, 1), times(&calm, What::Poured, 1));
}

/// FX-DSP-FIT-04: a truck whose load is refused is emptied, at a cost, and carries the next load.
#[test]
fn fx_dsp_fit_04_refused_concrete_does_not_keep_its_truck() {
    // The crew is ready long after the first load is too old.
    let game = play(one_plant(1, vec![order(9_000, 1, 3 * HOUR)], vec![]), &mut Eager).expect("keeps the rules");
    let (refused, poured) = (times(&game, What::Refused, 0), times(&game, What::Poured, 0));
    assert_eq!((refused.len(), poured.len()), (1, 1), "{:#?}", game.log());
    assert!(times(&game, What::Disposed, 0)[0] <= times(&game, What::Loading, 0)[1]);
    let money = score(game.day(), game.log());
    assert_eq!(money.dumping, -(CAPACITY * 3_000 / 2));
    assert_eq!(money.materials, -2 * (CAPACITY * 11_200 / 2));
    assert_eq!(money.sales, CAPACITY * 18_500 / 2);
}

/// FX-DSP-FIT-05: a refused list of actions changes nothing, whatever else is on it, and the day goes on.
#[test]
fn fx_dsp_fit_05_a_refused_action_changes_nothing() {
    let mut game = Game::new(one_plant(2, vec![order(9_000, 1, 0)], vec![]));
    assert!(game.advance());
    let load = |truck, order| Action::Load { truck, order };
    for bad in [
        vec![load(0, 0), load(1, 0)], // one load is wanted
        vec![load(0, 0), load(0, 0)],
        vec![load(0, 0), load(9, 0)],
        vec![load(0, 1)],
        vec![load(0, 0), Action::Return { truck: 1, plant: 0 }],
    ] {
        let before = (game.log().to_vec(), game.seen().trucks().to_vec());
        game.act(&bad).expect_err("this list is not allowed");
        assert_eq!(before, (game.log().to_vec(), game.seen().trucks().to_vec()));
    }
    game.act(&[load(1, 0)]).expect("a good list still works");
    while game.advance() {
        game.act(&[]).expect("waiting is always allowed");
    }
    assert_eq!(times(&game, What::Poured, 0).len(), 1);
}

// ------------------------------------------------------------------------------------------- the tests' own tests
/// Leaves out orders that will be cancelled, which only the day itself can tell.
struct Peeks(Day);

impl Dispatcher for Peeks {
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action> {
        let mut actions = Eager.decide(seen);
        actions.retain(
            |action| !matches!(action, Action::Load { order, .. } if self.0.orders[*order].cancelled.is_some()),
        );
        actions
    }
}

#[test]
fn a_dispatcher_that_peeks_is_caught() {
    let caught = varying().take(1_000).filter(|day| no_foresight(day, &|day| Box::new(Peeks(day.clone()))).is_err());
    let caught = caught.count();
    assert!(caught > 100, "only {caught} of 1,000 days show it");
}

#[test]
fn the_auditor_and_the_finite_engine_refuse_changed_logs() {
    let day = Day { varies: false, ..one_plant(2, vec![order(9_000, 4, 0)], vec![]) };
    refuse_changed_logs(&day);
    // The same where the site tests the slump, on a day with a load that gets water.
    let gets_water = |day: &Day| {
        let game = play(day.clone(), &mut Eager).expect("keeps the rules");
        game.log().iter().any(|event| event.what == What::Watered)
    };
    let tested = (0..1_000).map(|seed| Day { seed, ..day.clone() }.tested()).find(gets_water);
    refuse_changed_logs(&tested.expect("one of a thousand days"));
}

fn refuse_changed_logs(day: &Day) {
    let log = play(day.clone(), &mut Eager).expect("keeps the rules").log().to_vec();
    assert_eq!(audit(day, &log), Ok(()));
    assert_eq!(finite_engine_accepts(day, &log), Ok(()));
    for (n, event) in log.iter().enumerate().filter(|(_, event)| event.truck.is_some()) {
        let mut without = log.clone();
        without.remove(n);
        assert!(audit(day, &without).is_err(), "the auditor misses the loss of {event}");
        if event.what == What::Sent {
            continue; // the dispatcher may send it when it likes
        }
        let mut late = log.clone();
        late[n].at += 1;
        late.sort_by_key(|event| event.at);
        assert!(audit(day, &late).is_err(), "the auditor misses a second's delay of {event}");
    }
    // Two trucks in one bay at once.
    let second = log.iter().rposition(|event| event.what == What::Loading && event.load == Some(1)).expect("two loads");
    let mut overlap = log.clone();
    overlap[second].at -= 1;
    assert!(finite_engine_accepts(day, &overlap).is_err());
}

#[test]
fn a_failure_is_shrunk_to_its_smallest_day() {
    // "No truck waits for the bay" is false as soon as two trucks are sent at once.
    let waits = |day: &Day| {
        let game = play(day.clone(), &mut Eager).expect("keeps the rules");
        let at = |what, truck| game.log().iter().find(|event| event.what == what && event.truck == Some(truck));
        (0..day.trucks.len()).any(|truck| {
            at(What::Sent, truck).is_some_and(|sent| at(What::Loading, truck).is_none_or(|e| e.at > sent.at))
        })
    };
    let day = (0..).map(scenario).find(|day| day.orders.len() == 4 && day.trucks.len() == 6 && waits(day));
    let least = shrink(day.expect("one of them"), &waits);
    let loads: i64 = least.orders.iter().map(|order| (order.volume + CAPACITY - 1) / CAPACITY).sum();
    assert!(least.trucks.len() <= 2 && loads <= 2, "{least:#?}");
}
