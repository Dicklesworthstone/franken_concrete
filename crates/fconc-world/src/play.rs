//! The day engine. It stops whenever the dispatcher could do something, and shows it only what has happened.

use crate::day::{DISPOSE, Day, Leg, Plant, Point, SWEEP};
use crate::slump;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
use std::fmt;

/// What a truck is doing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    /// Its shift has not begun.
    OffDuty,
    /// Empty at its plant: it can be sent.
    Idle,
    /// Sent, waiting for the loading bay.
    InLine,
    /// In the loading bay.
    Loading,
    /// Loaded, being washed down and checked in the yard.
    InTheYard,
    /// On its way to the site.
    DrivingOut,
    /// Loaded, waiting at the site.
    Waiting,
    /// Discharging.
    Pouring,
    /// Washing at the site.
    Washing,
    /// Ready to leave the site: the dispatcher chooses the plant.
    Leaving,
    /// On its way to a plant.
    DrivingBack,
    /// Emptying refused concrete at the plant.
    Disposing,
}

impl Phase {
    /// The word for it in answers.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::OffDuty => "off_duty",
            Self::Idle => "idle",
            Self::InLine => "in_line",
            Self::Loading => "loading",
            Self::InTheYard => "in_the_yard",
            Self::DrivingOut => "driving_out",
            Self::Waiting => "waiting",
            Self::Pouring => "pouring",
            Self::Washing => "washing",
            Self::Leaving => "leaving",
            Self::DrivingBack => "driving_back",
            Self::Disposing => "disposing",
        }
    }
}

/// The load a truck was last sent with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Load {
    /// The order's number.
    pub order: usize,
    /// Its number within the order, from 0, in the order of sending.
    pub number: u64,
    /// Half cubic yards.
    pub volume: i64,
    /// When loading began.
    pub batched: Option<i64>,
}

/// One truck, as the dispatcher sees it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Truck {
    /// What it is doing.
    pub phase: Phase,
    /// Since when.
    pub since: i64,
    /// Where it is, or the plant it last left or is driving to.
    pub plant: usize,
    /// When its shift begins.
    pub on_duty: i64,
    /// Its last load, kept until the next.
    pub load: Option<Load>,
    /// Whether that load's concrete is still in the drum.
    pub full: bool,
    /// When its loading ended.
    loaded: i64,
    /// Its slump after five minutes, where sites test it.
    first: i64,
    /// When the water that the site gave it is mixed in.
    mixed: Option<i64>,
}

/// One order, as the dispatcher sees it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Site {
    /// Where.
    pub site: Point,
    /// Half cubic yards ordered.
    pub volume: i64,
    /// The time for which it is ordered.
    pub start: i64,
    /// Whether the crew can begin. A late site has not told anybody when it will.
    pub ready: bool,
    /// When the order came in.
    pub called: i64,
    /// Whether the customer has cancelled the rest.
    pub cancelled: bool,
    /// Half cubic yards given to trucks and not refused, the poured part included.
    pub sent: i64,
    /// Half cubic yards poured.
    pub poured: i64,
    /// The truck that is discharging.
    pub pouring: Option<usize>,
    loads: u64,
    known: bool,
    queue: VecDeque<usize>,
}

impl Site {
    /// Half cubic yards that no truck has been given yet.
    #[must_use]
    pub fn wanted(&self) -> i64 {
        if self.known && !self.cancelled { self.volume - self.sent } else { 0 }
    }
}

/// What happened.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum What {
    /// An order came in.
    Called,
    /// A customer cancelled the rest of an order.
    Cancelled,
    /// A site that was not ready at the ordered time is ready now.
    Ready,
    /// A plant stopped loading.
    Stopped,
    /// It loads again.
    Resumed,
    /// The dispatcher gave a truck a load.
    Sent,
    /// The order was cancelled while the truck was still in line.
    Unsent,
    /// Loading began.
    Loading,
    /// The truck left the bay.
    Loaded,
    /// It left the plant.
    Left,
    /// It reached the site.
    Arrived,
    /// The site found it too stiff and has water mixed in.
    Watered,
    /// Discharge began.
    Pouring,
    /// Discharge ended.
    Poured,
    /// The load will not be poured: too old, off the ordered slump, or the order was cancelled.
    Refused,
    /// The truck is ready to leave the site.
    Washed,
    /// It left the site.
    Returning,
    /// It reached a plant.
    Back,
    /// Its refused concrete is emptied.
    Disposed,
}

impl What {
    /// The word used in the log.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Called => "called",
            Self::Cancelled => "cancelled",
            Self::Ready => "ready",
            Self::Stopped => "stopped",
            Self::Resumed => "resumed",
            Self::Sent => "sent",
            Self::Unsent => "unsent",
            Self::Loading => "loading",
            Self::Loaded => "loaded",
            Self::Left => "left",
            Self::Arrived => "arrived",
            Self::Watered => "watered",
            Self::Pouring => "pouring",
            Self::Poured => "poured",
            Self::Refused => "refused",
            Self::Washed => "washed",
            Self::Returning => "returning",
            Self::Back => "back",
            Self::Disposed => "disposed",
        }
    }
}

/// One line of the log.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Event {
    /// When.
    pub at: i64,
    /// What.
    pub what: What,
    /// The truck's number.
    pub truck: Option<usize>,
    /// The order's number.
    pub order: Option<usize>,
    /// The load's number within the order.
    pub load: Option<u64>,
    /// The plant, where one is involved.
    pub plant: Option<usize>,
    /// The load's half cubic yards.
    pub volume: i64,
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let or_dash = |number: Option<u64>| number.map_or_else(|| "-".to_owned(), |n| n.to_string());
        let place = |number: Option<usize>| or_dash(number.map(|n| n as u64));
        write!(
            f,
            "{} {} {} {} {} {} {}",
            self.at,
            self.what.word(),
            place(self.truck),
            place(self.order),
            or_dash(self.load),
            place(self.plant),
            self.volume
        )
    }
}

/// One order to one truck.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    /// Loads an idle truck at the plant where it stands, for an order that still needs concrete.
    Load {
        /// The truck.
        truck: usize,
        /// The order.
        order: usize,
    },
    /// Sends a truck that is ready to leave a site to a plant. Without it, it goes back where it came from.
    Return {
        /// The truck.
        truck: usize,
        /// The plant.
        plant: usize,
    },
}

/// Why a list of actions was refused. Nothing changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refused {
    /// There is no such truck.
    NoTruck(usize),
    /// One truck was given two orders.
    TwoOrders(usize),
    /// Only an idle truck can be loaded.
    NotIdle(usize),
    /// Only a truck that is ready to leave a site can be sent to a plant.
    NotLeaving(usize),
    /// The order is unknown, cancelled, or has all the loads it needs.
    NotWanted(usize),
    /// There is no such plant.
    NoPlant(usize),
    /// No truck is loaded any more today.
    Closed,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTruck(n) => write!(f, "there is no truck {n}"),
            Self::TwoOrders(n) => write!(f, "truck {n} was given two orders"),
            Self::NotIdle(n) => write!(f, "truck {n} is not idle at a plant"),
            Self::NotLeaving(n) => write!(f, "truck {n} is not ready to leave a site"),
            Self::NotWanted(n) => write!(f, "order {n} needs no more concrete"),
            Self::NoPlant(n) => write!(f, "there is no plant {n}"),
            Self::Closed => write!(f, "the plants are closed"),
        }
    }
}

impl std::error::Error for Refused {}

/// Events of the same second happen in this order.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Due {
    Loaded,
    Left,
    Arrived,
    Poured,
    Washed,
    Back,
    Disposed,
    Resumed,
    OnDuty,
    Called,
    Cancelled,
    Stopped,
    /// A sweep, or water that is mixed in: nothing happens by itself, but the engine and the dispatcher look again.
    Look,
    Ready,
}

/// When, what, the load it is about, and the truck, order or plant. The load comes before the truck, so that a
/// truck's number decides nothing.
type Future = (i64, Due, usize, u64, usize);

/// What a dispatcher's thinking came to so far.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Thought {
    /// Answers that were carried out.
    pub answers: i64,
    /// Seconds that they took, those of refused answers included.
    pub seconds: i64,
    /// Loads that were not sent, because the order was called off or the plants closed in the meantime.
    pub lapsed: i64,
}

/// A day being played: call [`Game::advance`] until it returns false, and [`Game::act`] or [`Game::answer`] after each.
#[derive(Clone, Debug)]
pub struct Game {
    day: Day,
    now: i64,
    trucks: Vec<Truck>,
    sites: Vec<Site>,
    bays: Vec<Option<usize>>,
    lines: Vec<VecDeque<usize>>,
    stopped: Vec<bool>,
    future: BinaryHeap<Reverse<Future>>,
    log: Vec<Event>,
    /// Whether anything happened while the dispatcher was thinking, so that it is asked again at once.
    passed: bool,
    /// Seconds of refused answers, which the next one pays for.
    owed: i64,
    thought: Thought,
}

/// What a dispatcher may see: everything that has happened, and nothing that has not.
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a>(&'a Game);

impl<'a> Seen<'a> {
    /// The time.
    #[must_use]
    pub fn now(self) -> i64 {
        self.0.now
    }

    /// When the plants stop loading for the day.
    #[must_use]
    pub fn closes(self) -> i64 {
        self.0.day.closes
    }

    /// Half cubic yards that a truck holds.
    #[must_use]
    pub fn holds(self) -> i64 {
        self.0.day.holds
    }

    /// Where the plants are.
    #[must_use]
    pub fn plants(self) -> &'a [Plant] {
        &self.0.day.plants
    }

    /// Mean seconds that a load spends in the loading bay, in the yard after it, and washing at the site.
    #[must_use]
    pub fn means(self) -> [i64; 3] {
        [self.0.day.batch(), self.0.day.yard(), self.0.day.wash()]
    }

    /// Mean seconds to discharge `volume` half cubic yards at the site of an order.
    #[must_use]
    pub fn pours(self, order: usize, volume: i64) -> i64 {
        self.0.day.pours(order, volume)
    }

    /// Whether a plant may load for an order ([`Day::serves`]).
    #[must_use]
    pub fn serves(self, plant: usize, order: usize) -> bool {
        self.0.day.serves(plant, order)
    }

    /// Mean seconds from the start of loading to the site from the farthest plant that may load ([`Day::reach`]).
    #[must_use]
    pub fn reach(self, order: usize) -> i64 {
        self.0.day.reach(order)
    }

    /// Whether a plant has stopped loading.
    #[must_use]
    pub fn stopped(self, plant: usize) -> bool {
        self.0.stopped[plant]
    }

    /// Since when a plant has loaded nothing, if it has stopped.
    #[must_use]
    pub fn stopped_since(self, plant: usize) -> Option<i64> {
        let stop = |event: &&Event| event.what == What::Stopped && event.plant == Some(plant);
        self.0.stopped[plant].then(|| self.0.log.iter().rev().find(stop).map_or(self.0.now, |event| event.at))
    }

    /// The trucks waiting for a plant's bay, first in line first.
    pub fn line(self, plant: usize) -> impl Iterator<Item = usize> + 'a {
        self.0.lines[plant].iter().copied()
    }

    /// Every truck, by number.
    #[must_use]
    pub fn trucks(self) -> &'a [Truck] {
        &self.0.trucks
    }

    /// The orders that have come in, with their numbers.
    pub fn orders(self) -> impl Iterator<Item = (usize, &'a Site)> {
        self.0.sites.iter().enumerate().filter(|(_, site)| site.known)
    }

    /// The site of a truck's last load.
    #[must_use]
    pub fn site_of(self, truck: &Truck) -> Option<Point> {
        truck.load.map(|load| self.0.sites[load.order].site)
    }
}

impl Game {
    /// A day at its first second.
    #[must_use]
    pub fn new(day: Day) -> Self {
        let truck = |shift: &crate::day::Shift| Truck {
            phase: Phase::OffDuty,
            since: day.opens,
            plant: shift.plant,
            on_duty: shift.on_duty,
            load: None,
            full: false,
            loaded: 0,
            first: 0,
            mixed: None,
        };
        let site = |order: &crate::day::Order| Site {
            site: order.site,
            volume: order.volume,
            start: order.start,
            ready: false,
            called: order.called,
            cancelled: false,
            sent: 0,
            poured: 0,
            pouring: None,
            loads: 0,
            known: false,
            queue: VecDeque::new(),
        };
        let mut game = Self {
            now: day.opens,
            trucks: day.trucks.iter().map(truck).collect(),
            sites: day.orders.iter().map(site).collect(),
            bays: vec![None; day.plants.len()],
            lines: vec![VecDeque::new(); day.plants.len()],
            stopped: vec![false; day.plants.len()],
            future: BinaryHeap::new(),
            log: Vec::new(),
            passed: false,
            owed: 0,
            thought: Thought::default(),
            day,
        };
        for number in 0..game.trucks.len() {
            game.later(game.trucks[number].on_duty, Due::OnDuty, number);
        }
        for number in 0..game.day.orders.len() {
            let (called, ready, cancelled) =
                (game.day.orders[number].called, game.day.ready(number), game.day.orders[number].cancelled);
            game.later(called, Due::Called, number);
            game.later(ready, Due::Ready, number);
            if let Some(at) = cancelled {
                game.later(at, Due::Cancelled, number);
            }
        }
        for stop in game.day.stops.clone() {
            game.later(stop.start, Due::Stopped, stop.plant);
            game.later(stop.end, Due::Resumed, stop.plant);
        }
        let mut at = game.day.opens;
        while at < game.day.closes {
            game.later(at, Due::Look, 0);
            at += SWEEP;
        }
        game
    }

    /// The day being played. A dispatcher must not be given this: it holds the future.
    #[must_use]
    pub fn day(&self) -> &Day {
        &self.day
    }

    /// What has happened so far.
    #[must_use]
    pub fn log(&self) -> &[Event] {
        &self.log
    }

    /// What the dispatcher may see now.
    #[must_use]
    pub fn seen(&self) -> Seen<'_> {
        Seen(self)
    }

    /// What the dispatcher's thinking came to so far.
    #[must_use]
    pub fn thought(&self) -> Thought {
        self.thought
    }

    /// Runs to the next moment when the dispatcher could do something. False at the end of the day.
    pub fn advance(&mut self) -> bool {
        if std::mem::take(&mut self.passed) && self.could_act() {
            return true;
        }
        while self.next_second(i64::MAX) {
            if self.could_act() {
                return true;
            }
        }
        false
    }

    /// Runs the next second in which something happens. False if there is none until `last`.
    fn next_second(&mut self, last: i64) -> bool {
        let Some(Reverse((next, ..))) = self.future.peek().copied().filter(|Reverse((at, ..))| *at <= last) else {
            return false;
        };
        self.now = next;
        while let Some(Reverse((at, due, _, _, who))) = self.future.peek().copied() {
            if at != self.now {
                break;
            }
            self.future.pop();
            self.happen(due, who);
        }
        self.start_everything();
        true
    }

    fn could_act(&self) -> bool {
        let any = |phase| self.trucks.iter().any(|truck| truck.phase == phase);
        any(Phase::Leaving)
            || (self.now < self.day.closes && any(Phase::Idle) && self.sites.iter().any(|site| site.wanted() > 0))
    }

    /// Carries out the dispatcher's actions, in their order. All of them are checked before any is carried out.
    /// A truck that is ready to leave a site and is not mentioned goes back where it came from.
    ///
    /// # Errors
    ///
    /// The first action that the rules do not allow. Nothing has changed then, and the dispatcher may try again.
    pub fn act(&mut self, actions: &[Action]) -> Result<(), Refused> {
        self.answer(actions, 0).map(|_| ())
    }

    /// The same `spent` seconds later. Until then the world goes on. The actions are checked against what the dispatcher
    /// saw. Returns the trucks whose loads lapsed: their order was called off in the meantime, or the plants closed. A
    /// truck that became ready to leave a site in the meantime waits, and the dispatcher is asked about it next.
    ///
    /// # Errors
    ///
    /// The first action that the rules do not allow. Nothing has changed then, and the dispatcher may try again. The next
    /// answer takes these seconds too.
    pub fn answer(&mut self, actions: &[Action], spent: i64) -> Result<Vec<usize>, Refused> {
        let spent = self.owed + spent;
        if let Err(why) = self.check(actions) {
            self.owed = spent;
            return Err(why);
        }
        self.owed = 0;
        let asked = self.now;
        if spent > 0 {
            while self.next_second(asked + spent) {
                self.passed = true;
            }
            self.now = asked + spent;
        }
        let mut lapsed = Vec::new();
        for action in actions {
            match *action {
                Action::Return { truck, plant } => self.drive_back(truck, plant),
                Action::Load { truck, order } => {
                    if self.now < self.day.closes && self.sites[order].wanted() > 0 {
                        self.send(truck, order);
                    } else {
                        lapsed.push(truck);
                    }
                }
            }
        }
        for number in 0..self.trucks.len() {
            let Truck { phase, since, plant, .. } = self.trucks[number];
            if phase == Phase::Leaving && since <= asked {
                self.drive_back(number, plant);
            }
        }
        self.start_everything();
        self.thought.answers += 1;
        self.thought.seconds += spent;
        self.thought.lapsed += lapsed.len() as i64;
        Ok(lapsed)
    }

    fn check(&self, actions: &[Action]) -> Result<(), Refused> {
        let mut used = BTreeSet::new();
        let mut left = BTreeMap::new();
        for action in actions {
            let (Action::Load { truck: number, .. } | Action::Return { truck: number, .. }) = *action;
            let truck = self.trucks.get(number).ok_or(Refused::NoTruck(number))?;
            if !used.insert(number) {
                return Err(Refused::TwoOrders(number));
            }
            match *action {
                Action::Load { order, .. } => {
                    if truck.phase != Phase::Idle {
                        return Err(Refused::NotIdle(number));
                    }
                    if self.now >= self.day.closes {
                        return Err(Refused::Closed);
                    }
                    let left = left.entry(order).or_insert_with(|| self.sites.get(order).map_or(0, Site::wanted));
                    if *left <= 0 {
                        return Err(Refused::NotWanted(order));
                    }
                    *left -= self.day.holds;
                }
                Action::Return { plant, .. } => {
                    if truck.phase != Phase::Leaving {
                        return Err(Refused::NotLeaving(number));
                    }
                    if plant >= self.day.plants.len() {
                        return Err(Refused::NoPlant(plant));
                    }
                }
            }
        }
        Ok(())
    }

    fn later(&mut self, at: i64, due: Due, who: usize) {
        self.future.push(Reverse((at, due, 0, 0, who)));
    }

    /// The load that a busy truck is about.
    fn load(&self, truck: usize) -> Load {
        self.trucks[truck].load.expect("a truck that is neither off duty nor idle has a load")
    }

    fn ends(&mut self, truck: usize, due: Due, spent: i64) {
        let load = self.load(truck);
        self.future.push(Reverse((self.now + spent, due, load.order, load.number, truck)));
    }

    /// Draws how long a phase of this truck's load takes.
    fn takes(&self, truck: usize, leg: Leg, mean: i64) -> i64 {
        let load = self.load(truck);
        self.day.takes(leg, load.order, load.number, mean, self.now)
    }

    fn set(&mut self, truck: usize, phase: Phase) {
        self.trucks[truck].phase = phase;
        self.trucks[truck].since = self.now;
    }

    fn note(&mut self, what: What, truck: usize, plant: Option<usize>) {
        let load = self.load(truck);
        self.log.push(Event {
            at: self.now,
            what,
            truck: Some(truck),
            order: Some(load.order),
            load: Some(load.number),
            plant,
            volume: load.volume,
        });
    }

    fn note_plain(&mut self, what: What, order: Option<usize>, plant: Option<usize>) {
        self.log.push(Event { at: self.now, what, truck: None, order, load: None, plant, volume: 0 });
    }

    fn send(&mut self, truck: usize, order: usize) {
        let site = &mut self.sites[order];
        let volume = site.wanted().min(self.day.holds);
        self.trucks[truck].load = Some(Load { order, number: site.loads, volume, batched: None });
        site.loads += 1;
        site.sent += volume;
        self.set(truck, Phase::InLine);
        let plant = self.trucks[truck].plant;
        self.lines[plant].push_back(truck);
        self.note(What::Sent, truck, Some(plant));
    }

    fn drive_back(&mut self, truck: usize, plant: usize) {
        self.trucks[truck].plant = plant;
        self.set(truck, Phase::DrivingBack);
        self.note(What::Returning, truck, Some(plant));
        let mean = self.day.plants[plant].back_mean(self.sites[self.load(truck).order].site);
        self.ends(truck, Due::Back, self.takes(truck, Leg::Back, mean));
    }

    /// Fills free bays and starts pours, wherever something is waiting.
    fn start_everything(&mut self) {
        for plant in 0..self.lines.len() {
            if self.bays[plant].is_some() || self.stopped[plant] {
                continue;
            }
            let Some(truck) = self.lines[plant].pop_front() else { continue };
            self.bays[plant] = Some(truck);
            let batched = Some(self.now);
            self.trucks[truck].load = Some(Load { batched, ..self.load(truck) });
            self.trucks[truck].full = true;
            self.set(truck, Phase::Loading);
            self.note(What::Loading, truck, Some(plant));
            self.ends(truck, Due::Loaded, self.takes(truck, Leg::Batch, self.day.batch()));
        }
        for order in 0..self.sites.len() {
            self.pour(order);
        }
    }

    fn pour(&mut self, order: usize) {
        while self.sites[order].pouring.is_none() && (self.sites[order].cancelled || self.sites[order].ready) {
            let Some(truck) = self.sites[order].queue.front().copied() else { return };
            let load = self.load(truck);
            let Some(taken) = self.takes_it(truck, load) else { return };
            self.sites[order].queue.pop_front();
            if !taken {
                self.sites[order].sent -= load.volume;
                self.note(What::Refused, truck, None);
                self.set(truck, Phase::Leaving);
                continue;
            }
            self.sites[order].pouring = Some(truck);
            self.set(truck, Phase::Pouring);
            self.note(What::Pouring, truck, None);
            self.ends(truck, Due::Poured, self.takes(truck, Leg::Pour, self.day.pours(order, load.volume)));
        }
    }

    /// Whether the site pours this truck's load now. None while water is being mixed into it.
    fn takes_it(&mut self, truck: usize, load: Load) -> Option<bool> {
        if self.sites[load.order].cancelled {
            return Some(false);
        }
        let Truck { loaded, first, mixed, .. } = self.trucks[truck];
        if mixed.is_some_and(|at| self.now < at) {
            return None;
        }
        if load.batched.is_some_and(|began| self.now - began > self.day.limit(load.order)) {
            return Some(false);
        }
        if !self.day.tests {
            return Some(true);
        }
        let turning = self.now - loaded;
        if mixed.is_none() && slump::stiff(first, turning) {
            self.trucks[truck].first = slump::after_water(&self.day, load.order, load.number, first, turning);
            self.trucks[truck].mixed = Some(self.now + slump::MIXING);
            self.later(self.now + slump::MIXING, Due::Look, 0);
            self.note(What::Watered, truck, None);
            return None;
        }
        Some(slump::fits(first, turning))
    }

    fn happen(&mut self, due: Due, who: usize) {
        match due {
            Due::Look => {}
            Due::Ready => {
                self.sites[who].ready = true;
                // A site that is ready on time says nothing.
                if self.now > self.sites[who].start && !self.sites[who].cancelled {
                    self.note_plain(What::Ready, Some(who), None);
                }
            }
            Due::OnDuty => self.set(who, Phase::Idle),
            Due::Called => {
                self.sites[who].known = true;
                self.note_plain(What::Called, Some(who), None);
            }
            Due::Cancelled => self.cancel(who),
            Due::Stopped => {
                self.stopped[who] = true;
                self.note_plain(What::Stopped, None, Some(who));
            }
            Due::Resumed => {
                self.stopped[who] = false;
                self.note_plain(What::Resumed, None, Some(who));
            }
            Due::Loaded => {
                let plant = self.trucks[who].plant;
                self.bays[plant] = None;
                self.set(who, Phase::InTheYard);
                self.note(What::Loaded, who, Some(plant));
                let load = self.load(who);
                self.trucks[who].loaded = self.now;
                self.trucks[who].mixed = None;
                if self.day.tests {
                    self.trucks[who].first = slump::first(&self.day, plant, load.order, load.number);
                }
                self.ends(who, Due::Left, self.takes(who, Leg::Yard, self.day.yard()));
            }
            Due::Left => self.leave(who),
            Due::Arrived => {
                self.set(who, Phase::Waiting);
                self.note(What::Arrived, who, None);
                let order = self.load(who).order;
                self.sites[order].queue.push_back(who);
            }
            Due::Poured => {
                let load = self.load(who);
                self.sites[load.order].poured += load.volume;
                self.sites[load.order].pouring = None;
                self.trucks[who].full = false;
                self.set(who, Phase::Washing);
                self.note(What::Poured, who, None);
                self.ends(who, Due::Washed, self.takes(who, Leg::Wash, self.day.wash()));
            }
            Due::Washed => {
                self.set(who, Phase::Leaving);
                self.note(What::Washed, who, None);
            }
            Due::Back => {
                self.note(What::Back, who, Some(self.trucks[who].plant));
                if self.trucks[who].full {
                    self.set(who, Phase::Disposing);
                    self.ends(who, Due::Disposed, DISPOSE);
                } else {
                    self.set(who, Phase::Idle);
                }
            }
            Due::Disposed => {
                self.note(What::Disposed, who, Some(self.trucks[who].plant));
                self.trucks[who].full = false;
                self.set(who, Phase::Idle);
            }
        }
    }

    /// The customer cancels what is left of an order. Nothing has been batched for a truck that is still in line, so
    /// it is free again.
    fn cancel(&mut self, order: usize) {
        if self.sites[order].poured >= self.sites[order].volume {
            return;
        }
        self.sites[order].cancelled = true;
        self.note_plain(What::Cancelled, Some(order), None);
        for plant in 0..self.lines.len() {
            let (gone, kept): (VecDeque<_>, VecDeque<_>) =
                self.lines[plant].iter().copied().partition(|truck| self.load(*truck).order == order);
            self.lines[plant] = kept;
            for truck in gone {
                self.sites[order].sent -= self.load(truck).volume;
                self.note(What::Unsent, truck, Some(plant));
                self.set(truck, Phase::Idle);
            }
        }
    }

    /// A load whose order was cancelled never leaves the plant, and its concrete is emptied there.
    fn leave(&mut self, truck: usize) {
        let load = self.load(truck);
        let plant = self.trucks[truck].plant;
        if self.sites[load.order].cancelled {
            self.sites[load.order].sent -= load.volume;
            self.note(What::Refused, truck, None);
            self.set(truck, Phase::Disposing);
            self.ends(truck, Due::Disposed, DISPOSE);
            return;
        }
        self.set(truck, Phase::DrivingOut);
        self.note(What::Left, truck, Some(plant));
        let mean = self.day.plants[plant].out_mean(self.sites[load.order].site);
        self.ends(truck, Due::Arrived, self.takes(truck, Leg::Out, mean));
    }
}
