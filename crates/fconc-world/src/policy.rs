//! Dispatchers: the nearest-plant floor (BL-C0), the rolling repair controller (BL-C3) of plan §27.11, and the same
//! controller with a plan that is right about time (§44.22).

use crate::day::{DISPOSE, Day, HOUR, Leg, Plant, Point, STOP_LASTS};
use crate::play::{Action, Game, Phase, Refused, Seen, Truck};
use crate::score::{CREW_HOUR, TRUCK_HOUR};
use crate::think::{self, Pace};
use std::collections::BTreeMap;

/// Somebody who decides what trucks do.
pub trait Dispatcher {
    /// Chooses actions from what has been revealed. An empty list waits.
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action>;

    /// Tokens that it thinks before each answer, on a day where thinking takes time.
    fn thoughts(&self) -> i64 {
        0
    }
}

/// A dispatcher that decides as another one does, after thinking so many tokens each time.
pub struct Slow(pub Box<dyn Dispatcher>, pub i64);

impl Dispatcher for Slow {
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action> {
        self.0.decide(seen)
    }

    fn thoughts(&self) -> i64 {
        self.1
    }
}

/// Makes a dispatcher that remembers nothing yet.
pub type Make = fn() -> Box<dyn Dispatcher>;

/// The built-in dispatchers, by the names that `fconc gym` knows them by.
pub const BUILT_IN: [(&str, Make); 3] = [
    ("nearest", || Box::new(Nearest)),
    ("rolling", || Box::new(Rolling::default())),
    ("punctual", || Box::new(Punctual::default())),
];

/// The built-in planner of this name, thinking `thoughts` tokens before each answer and knowing how long that takes.
/// `None` for `nearest`, which looks at the clock alone and plans nothing.
#[must_use]
pub fn allowing(name: &str, pace: Pace, thoughts: i64) -> Option<Box<dyn Dispatcher>> {
    let delay = pace.seconds(think::tokens(&think::step(&[])) + thoughts);
    let planner: Box<dyn Dispatcher> = match name {
        "rolling" => Box::new(Rolling { delay, ..Rolling::default() }),
        "punctual" => Box::new(Punctual { delay, ..Punctual::default() }),
        _ => return None,
    };
    Some(Box::new(Slow(planner, thoughts)))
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
        let seconds = spent(&game, dispatcher, &actions);
        game.answer(&actions, seconds)?;
    }
    Ok(game)
}

/// Seconds that this answer of a dispatcher takes on this day. None are charged while the day waits for it.
pub fn spent(game: &Game, dispatcher: &dyn Dispatcher, actions: &[Action]) -> i64 {
    let tokens = || think::tokens(&think::step(actions)) + dispatcher.thoughts();
    game.day().thinking.map_or(0, |pace| pace.seconds(tokens()))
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
        let [batch, yard, _] = seen.means();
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
            let lead = batch + yard + plants[plant].out_mean(order.site);
            let mut due = order.start + order.sent / holds * seen.pours(number, holds) - lead;
            let mut left = order.wanted();
            while left > 0 && now >= due && now < seen.closes() {
                let Some((_, truck)) = idle[plant].pop() else { break };
                actions.push(Action::Load { truck, order: number });
                left -= holds;
                due += seen.pours(number, holds);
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
    /// Seconds that it expects each of its answers to take. It plans from when this one takes effect, and it also sends
    /// what would have to start before the next one does.
    pub delay: i64,
}

impl Default for Rolling {
    fn default() -> Self {
        Self { look: 3 * HOUR, early: 6 * 60, stop: 45 * 60, delay: 0 }
    }
}

/// [`Rolling`] with a plan that is right about time.
///
/// The load that must start first is planned first, not the one that is due first: a far site's load starts long before
/// a near one's that is due earlier. A truck, a batch or a stop that lasts longer than usual is expected to last some
/// time more, and not to end this second. And a load that will only just be in time is charged for the chance that it
/// comes late.
#[derive(Clone, Copy, Debug)]
pub struct Punctual {
    /// Seconds ahead that it plans.
    pub look: i64,
    /// Seconds by which it wants a truck at the site before it is needed.
    pub early: i64,
    /// Seconds that it expects each of its answers to take, as in [`Rolling`].
    pub delay: i64,
}

impl Default for Punctual {
    fn default() -> Self {
        Self { look: 3 * HOUR, early: 6 * 60, delay: 0 }
    }
}

/// When something ends on average that takes `low` to `high`, all equally likely, and has not ended yet.
fn left_over(now: i64, since: i64, [low, high]: [i64; 2]) -> i64 {
    if now - since < low { since + (low + high) / 2 } else { now.max((now + since + high) / 2) }
}

/// Expected seconds late with this much slack, if the arrival is up to `width` off either way, all equally likely.
fn lateness(slack: i64, width: i64) -> i64 {
    if slack.abs() >= width { (-slack).max(0) } else { (width - slack).pow(2) / (4 * width) }
}

/// What a plan expects of the times that nobody knows yet.
#[derive(Clone, Copy)]
enum Guess {
    /// Every phase takes its mean, what is overdue ends now, and a stopped plant loads again after these seconds.
    Means(i64),
    /// What is left on average of anything that has not ended, and the chance that a load comes late.
    Odds,
}

impl Guess {
    /// When a phase ends.
    fn end(self, now: i64, since: i64, leg: Leg, mean: i64) -> i64 {
        match self {
            Self::Means(_) => now.max(since + mean),
            Self::Odds => left_over(now, since, leg.ends(mean)),
        }
    }

    /// When a plant loads again that stopped at `since`.
    fn resumes(self, now: i64, since: i64) -> i64 {
        match self {
            Self::Means(stop) => now + stop,
            // Only a supplied day has longer stops. Such a one is expected to last as long again as it has lasted.
            Self::Odds if now - since >= STOP_LASTS[1] => 2 * now - since,
            Self::Odds => left_over(now, since, STOP_LASTS),
        }
    }

    /// Seconds late to charge a load for that has `slack` seconds left after a trip of `lead`.
    fn late(self, slack: i64, lead: i64) -> i64 {
        match self {
            Self::Means(_) => (-slack).max(0),
            Self::Odds => lateness(slack, lead / 3),
        }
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
    /// When the answer takes effect. Nothing can start before.
    then: i64,
    /// When each plant's bay is free.
    bay: Vec<i64>,
    /// Loads on their way, by order: when each should arrive, how long it should pour, and its truck.
    arriving: BTreeMap<usize, Vec<(i64, i64, usize)>>,
    free: Vec<Free>,
}

impl Plan {
    fn new(seen: Seen<'_>, guess: Guess, then: i64) -> Self {
        let (now, plants) = (seen.now(), seen.plants());
        let free = |plant| seen.stopped_since(plant).map_or(then, |since| guess.resumes(now, since).max(then));
        let bay = (0..plants.len()).map(free).collect();
        let mut plan = Self { then, bay, arriving: BTreeMap::new(), free: Vec::new() };
        for (number, truck) in seen.trucks().iter().enumerate() {
            plan.add(seen, guess, number, truck);
        }
        for free in &mut plan.free {
            free.when = free.when.max(then);
        }
        let [batch, yard, _] = seen.means();
        for (plant, at_plant) in plants.iter().enumerate() {
            for number in seen.line(plant) {
                plan.bay[plant] += batch;
                let truck = &seen.trucks()[number];
                if let (Some(load), Some(site)) = (truck.load, seen.site_of(truck)) {
                    let at = plan.bay[plant] + yard + at_plant.out_mean(site);
                    let pour = seen.pours(load.order, load.volume);
                    plan.arriving.entry(load.order).or_default().push((at, pour, number));
                }
            }
        }
        plan
    }

    fn add(&mut self, seen: Seen<'_>, guess: Guess, number: usize, truck: &Truck) {
        let (now, [batch, yard, wash]) = (seen.now(), seen.means());
        let ends = |leg: Leg, mean: i64| guess.end(now, truck.since, leg, mean);
        let mut free = |when, place| self.free.push(Free { truck: number, when, place });
        let here = Place::Plant(truck.plant);
        let (Some(load), Some(site)) = (truck.load, seen.site_of(truck)) else {
            // It has not carried anything today.
            return free(if truck.phase == Phase::OffDuty { truck.on_duty } else { now }, here);
        };
        let plant = &seen.plants()[truck.plant];
        let (out, pour) = (plant.out_mean(site), seen.pours(load.order, load.volume));
        let arrives = match truck.phase {
            Phase::OffDuty => return free(truck.on_duty, here),
            Phase::Idle => return free(now, here),
            Phase::DrivingBack => {
                let emptying = if truck.full { DISPOSE } else { 0 };
                return free(ends(Leg::Back, plant.back_mean(site)) + emptying, here);
            }
            Phase::Disposing => return free(now.max(truck.since + DISPOSE), here),
            Phase::Washing => return free(ends(Leg::Wash, wash), Place::Site(site)),
            Phase::Leaving => return free(now, Place::Site(site)),
            Phase::Pouring => return free(ends(Leg::Pour, pour) + wash, Place::Site(site)),
            Phase::InLine => return, // the line is added after the trucks
            Phase::Loading => {
                let loaded = ends(Leg::Batch, batch);
                self.bay[truck.plant] = self.bay[truck.plant].max(loaded);
                loaded + yard + out
            }
            Phase::InTheYard => ends(Leg::Yard, yard) + out,
            Phase::DrivingOut => ends(Leg::Out, out),
            Phase::Waiting => now,
        };
        self.arriving.entry(load.order).or_default().push((arrives, pour, number));
    }

    /// The loads still to send that are due by `until`, as (when the site needs it, order). It also adds the trucks
    /// that come free after the pours they are on their way to.
    fn wants(&mut self, seen: Seen<'_>, guess: Guess, until: i64) -> Vec<(i64, usize)> {
        let (mut wants, [_, _, wash]) = (Vec::new(), seen.means());
        for (number, order) in seen.orders() {
            let mut at = self.then.max(order.start);
            if let Some(truck) = order.pouring.map(|truck| &seen.trucks()[truck]) {
                let mean = truck.load.map_or(0, |load| seen.pours(number, load.volume));
                at = at.max(guess.end(seen.now(), truck.since, Leg::Pour, mean));
            }
            let mut coming = self.arriving.remove(&number).unwrap_or_default();
            coming.sort_unstable();
            for (arrives, pour, truck) in coming {
                at = at.max(arrives) + pour;
                self.free.push(Free { truck, when: at + wash, place: Place::Site(order.site) });
            }
            let mut left = order.wanted();
            while left > 0 && at <= until {
                wants.push((at, number));
                at += seen.pours(number, left.min(seen.holds()));
                left -= seen.holds();
            }
        }
        match guess {
            Guess::Means(_) => wants.sort_unstable(),
            Guess::Odds => wants.sort_by_cached_key(|(due, order)| {
                let site = seen.orders().find(|(number, _)| number == order).map(|(_, order)| order.site);
                let out = site.and_then(|site| seen.plants().iter().map(|plant| plant.out_mean(site)).min());
                (due - out.unwrap_or(0), *due, *order)
            }),
        }
        wants
    }
}

impl Dispatcher for Rolling {
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action> {
        planned(seen, Guess::Means(self.stop), self.look, self.early, self.delay)
    }
}

impl Dispatcher for Punctual {
    fn decide(&mut self, seen: Seen<'_>) -> Vec<Action> {
        planned(seen, Guess::Odds, self.look, self.early, self.delay)
    }
}

/// Plans every load due in the next `look` seconds and returns what must start now. If a supplied order is so far away
/// that this is too short, it looks an hour beyond the longest way.
fn planned(seen: Seen<'_>, guess: Guess, look: i64, early: i64, delay: i64) -> Vec<Action> {
    let (now, plants, [batch, yard, wash]) = (seen.now(), seen.plants(), seen.means());
    let latest = now + 2 * delay; // what starts later can wait for the next answer
    let wanted = seen.orders().filter(|(_, order)| order.wanted() > 0);
    let look = wanted.map(|(number, _)| seen.reach(number) + early + HOUR).fold(look, i64::max);
    let mut plan = Plan::new(seen, guess, now + delay);
    let wants = plan.wants(seen, guess, now + look);
    let sites: BTreeMap<usize, Point> = seen.orders().map(|(number, order)| (number, order.site)).collect();
    // The way back to each plant from where a truck comes free, looked up once.
    let ways = |place: Place| match place {
        Place::Plant(_) => Vec::new(),
        Place::Site(site) => plants.iter().map(|plant| plant.back_mean(site)).collect(),
    };
    let mut back_from: Vec<Vec<i64>> = plan.free.iter().map(|free| ways(free.place)).collect();
    let (mut actions, mut going) = (Vec::new(), BTreeMap::new());
    // A load that starts later than that even from the farthest plant leads to no action. After the last one that might
    // start, the plan only goes on until every truck that is leaving a site knows its way.
    let farthest = |site: Point| plants.iter().map(|plant| plant.out_mean(site)).max().unwrap_or(0);
    let last = wants.iter().rposition(|(due, order)| due - batch - yard - farthest(sites[order]) - early <= latest);
    let leaving = seen.trucks().iter().filter(|truck| truck.phase == Phase::Leaving).count();
    for (number, (due, order)) in wants.into_iter().enumerate() {
        if going.len() == leaving && last.is_none_or(|last| number > last) {
            break;
        }
        let site = sites[&order];
        // What a load from each plant costs at least: the way there and back, and the delay that its bay causes. The
        // plants are tried from the lowest of these up, until none can cost less than the best truck found.
        let serving = (0..plants.len()).filter(|plant| seen.serves(*plant, order));
        let mut choices: Vec<_> = serving
            .map(|plant| {
                let (lead, back) = (batch + yard + plants[plant].out_mean(site), plants[plant].back_mean(site));
                let start = plan.bay[plant].max(due - lead - early);
                let late = guess.late(due - start - lead, lead);
                ((lead + back) * TRUCK_HOUR + late * CREW_HOUR, plant, lead, back)
            })
            .collect();
        choices.sort_unstable();
        let mut best: Option<(Key, usize, i64, i64)> = None;
        for (bound, plant, lead, back) in choices {
            if best.as_ref().is_some_and(|((least, ..), ..)| *least < bound) {
                break;
            }
            for (at, free) in plan.free.iter().enumerate() {
                let there = match free.place {
                    Place::Plant(here) if here != plant => continue,
                    Place::Plant(_) => free.when,
                    Place::Site(_) => free.when + back_from[at][plant],
                };
                let start = there.max(plan.bay[plant]).max(due - lead - early);
                let late = guess.late(due - start - lead, lead);
                let drive = lead + back + there - free.when;
                let key = (drive * TRUCK_HOUR + late * CREW_HOUR, -there, free.truck, plant);
                if best.as_ref().is_none_or(|(least, ..)| key < *least) {
                    best = Some((key, at, start, lead));
                }
            }
        }
        // No truck at all, or on a supplied day none that may load for this order.
        let Some(((_, _, truck, plant), at, start, lead)) = best else { continue };
        match seen.trucks()[truck].phase {
            Phase::Idle if start <= latest && now < seen.closes() => actions.push(Action::Load { truck, order }),
            Phase::Leaving => {
                going.entry(truck).or_insert(plant);
            }
            _ => {}
        }
        plan.bay[plant] = start + batch; // `start` is never before the bay is free
        let washed = due.max(start + lead) + seen.pours(order, seen.holds()) + wash;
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
