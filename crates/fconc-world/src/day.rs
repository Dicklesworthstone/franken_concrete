//! A day before anybody has dispatched a truck: everything the dispatcher's choices cannot change.
//!
//! The means are US averages (MIT CSHub 2023, NRMCA 2023). No US source gives a spread, so the spreads come from Hong
//! Kong and Colombia, and the order sizes from one Saudi plant
//! (`planning/research/R8_ready_mix_operations_sources.md`).

use crate::draws::{Stream, around, between, draw, ends, share};
use crate::ground::Ground;
use crate::think::Pace;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Seconds in an hour.
pub const HOUR: i64 = 3600;
/// Half cubic yards that a truck of the toy holds: 8.5 yd³, the average US load of 2023 (NRMCA).
pub const CAPACITY: i64 = 17;
/// Mean seconds in the loading bay.
pub const BATCH: i64 = 360;
/// Mean seconds in the yard after loading.
pub const YARD: i64 = 660;
/// Mean seconds to discharge [`CAPACITY`]. A larger load takes longer in proportion.
pub const POUR: i64 = 960;
/// Mean seconds to wash at the site.
pub const WASH: i64 = 480;
/// Seconds to empty returned concrete at the plant.
pub const DISPOSE: i64 = 15 * 60;
/// A load is refused when its discharge has not begun this many seconds after its loading began.
pub const LIMIT: i64 = 90 * 60;
/// A longer pause than this inside a pour makes a cold joint.
pub const MAX_GAP: i64 = 45 * 60;
/// On a supplied day, seconds that must be left on average before the site refuses a load ([`Day::serves`]).
pub const SPARE: i64 = 6 * 60;
/// Seconds between two calls to the dispatcher while it could act.
pub const SWEEP: i64 = 300;

/// The shortest and the longest time that a plant stays stopped. Every whole second between them is as likely.
pub(crate) const STOP_LASTS: [i64; 2] = [HOUR / 2, 2 * HOUR];

const OPENS: i64 = 5 * HOUR + HOUR / 2;
const CLOSES: i64 = 20 * HOUR;
const PLANTS: [Point; 3] = [Point { x: -13_000, y: -7_500 }, Point { x: 13_000, y: -7_500 }, Point { x: 0, y: 15_000 }];
const TRUCKS: usize = 35;
/// Sites lie in a square, this many metres each way from the middle. With it, a load from the nearest plant drives
/// 24.6 minutes out and 28.4 back on days 1 to 60, against 25 and 29 in the US (MIT CSHub, 2023).
const REGION: i64 = 34_000;
/// Millionths of the orders, and the volume in half cubic yards that this share does not exceed.
const SIZES: [(i64, i64); 12] = [
    (0, 23),
    (100_000, 38),
    (200_000, 54),
    (300_000, 72),
    (400_000, 94),
    (500_000, 119),
    (600_000, 150),
    (700_000, 190),
    (800_000, 246),
    (900_000, 342),
    (950_000, 400),
    (1_000_000, 400),
];
/// The same for orders that give the average US load in trucks of 10 yd³. The shape is assumed: 1 yd³ and an
/// exponential above it, cut at 200.
const US_SIZES: [(i64, i64); 17] = [
    (0, 2),
    (100_000, 8),
    (200_000, 14),
    (300_000, 22),
    (400_000, 31),
    (500_000, 41),
    (600_000, 53),
    (700_000, 69),
    (800_000, 92),
    (850_000, 108),
    (900_000, 131),
    (930_000, 151),
    (960_000, 182),
    (980_000, 221),
    (990_000, 260),
    (995_000, 299),
    (1_000_000, 400),
];
/// How long after the ordered time a late site is ready, in seconds: an exponential cut at an hour. Its mean is set by
/// 176 measured pours of less than 20 m³: on 37% of them trucks waited more than 10 minutes on average.
const LATE: [(i64, i64); 14] = [
    (0, 0),
    (100_000, 63),
    (200_000, 134),
    (300_000, 214),
    (400_000, 306),
    (500_000, 416),
    (600_000, 550),
    (700_000, 722),
    (800_000, 966),
    (900_000, 1_382),
    (950_000, 1_797),
    (980_000, 2_347),
    (990_000, 2_763),
    (1_000_000, 3_600),
];
/// Seconds after the ordered time at which a late site is ready on average.
pub const LATE_MEAN: i64 = 600;

/// Whose order sizes a day has, and in what trucks they come. Both give the same volume on average.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Sizes {
    /// The orders of one Saudi plant, in trucks of 8.5 yd³ that all leave nearly full.
    #[default]
    Saudi,
    /// More and smaller orders in trucks of 10 yd³, so that a load is the average US one. Both sizes are assumed.
    Us,
}

impl Sizes {
    /// The word for it on the command line and in answers.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Saudi => "saudi",
            Self::Us => "us",
        }
    }

    /// Half cubic yards that a truck holds.
    #[must_use]
    pub fn holds(self) -> i64 {
        match self {
            Self::Saudi => CAPACITY,
            Self::Us => 20,
        }
    }

    fn table(self) -> &'static [(i64, i64)] {
        match self {
            Self::Saudi => &SIZES,
            Self::Us => &US_SIZES,
        }
    }

    /// The fewest and the most orders of a day with three plants.
    fn orders(self) -> [i64; 2] {
        match self {
            Self::Saudi => [10, 17],
            Self::Us => [26, 45],
        }
    }
}

/// A place, in metres east and north of the middle of the region.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Point {
    /// Metres east.
    pub x: i64,
    /// Metres north.
    pub y: i64,
}

/// A plant, and how far each site is from it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plant {
    /// Where it is.
    pub at: Point,
    /// On real ground, the metres by road to each site. Without them a road is 1.3 times as long as a straight line.
    pub roads: Option<Arc<BTreeMap<Point, i64>>>,
}

impl From<Point> for Plant {
    fn from(at: Point) -> Self {
        Self { at, roads: None }
    }
}

impl Plant {
    /// Metres by road to a site.
    ///
    /// # Panics
    ///
    /// On real ground, if the site is not one of its homes.
    #[must_use]
    pub fn road(&self, site: Point) -> i64 {
        if let Some(roads) = &self.roads {
            return *roads.get(&site).expect("the sites of a day on real ground are its homes");
        }
        let (x, y) = (self.at.x - site.x, self.at.y - site.y);
        (x * x + y * y).isqrt() * 130 / 100
    }

    /// Mean seconds to a site: 14 miles take 25 minutes.
    #[must_use]
    pub fn out_mean(&self, site: Point) -> i64 {
        self.road(site) * 1000 / 15_020
    }

    /// Mean seconds back from a site: 14 miles take 29 minutes.
    #[must_use]
    pub fn back_mean(&self, site: Point) -> i64 {
        self.road(site) * 1000 / 12_950
    }
}

/// Mean seconds to discharge `volume` half cubic yards.
#[must_use]
pub fn pour_mean(volume: i64) -> i64 {
    POUR * volume / CAPACITY
}

/// One customer's pour. Its number is its position in [`Day::orders`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    /// What its random numbers are keyed by: normally its number.
    pub key: u64,
    /// The site.
    pub site: Point,
    /// Half cubic yards.
    pub volume: i64,
    /// The time for which it is ordered. The crew is ready then, unless the day has late sites ([`Day::ready`]).
    pub start: i64,
    /// When the dispatcher hears of it.
    pub called: i64,
    /// When the customer cancels, if that happens before the pour is finished.
    pub cancelled: Option<i64>,
}

/// What a supplied day says of itself and its orders, in place of the usual times and rules ([`Day::own`]).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Own {
    /// Mean seconds in the loading bay.
    pub batch: i64,
    /// Mean seconds in the yard after loading.
    pub yard: i64,
    /// Mean seconds to wash at the site.
    pub wash: i64,
    /// What each order says, by its number.
    pub jobs: Vec<Job>,
}

/// What a supplied order says of its pour.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Job {
    /// How fast it pours on average: so many seconds for so many half cubic yards.
    pub pace: [i64; 2],
    /// The site refuses a load when its discharge has not begun this many seconds after its loading began.
    pub limit: i64,
}

/// One truck's shift. The truck's number is its position in [`Day::trucks`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Shift {
    /// The plant where it starts.
    pub plant: usize,
    /// When it starts.
    pub on_duty: i64,
}

/// One time when a plant loads nothing. A load already in the bay is finished.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stop {
    /// The plant.
    pub plant: usize,
    /// First second.
    pub start: i64,
    /// First second when it loads again.
    pub end: i64,
}

/// One phase of a load whose length is drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Leg {
    /// In the loading bay.
    Batch,
    /// In the plant's yard.
    Yard,
    /// Driving to the site.
    Out,
    /// Discharging.
    Pour,
    /// Washing at the site.
    Wash,
    /// Driving to a plant.
    Back,
}

impl Leg {
    /// Its stream, and its spread either way in millionths.
    fn drawn(self) -> (Stream, i64) {
        match self {
            Self::Batch => (Stream::Batch, 540_000),
            Self::Yard => (Stream::Yard, 360_000),
            Self::Out => (Stream::Out, 300_000),
            Self::Pour => (Stream::Pour, 420_000),
            Self::Wash => (Stream::Wash, 670_000),
            Self::Back => (Stream::Back, 300_000),
        }
    }

    /// The shortest and the longest time that can be drawn. Every whole second between them is as likely.
    pub(crate) fn ends(self, mean: i64) -> [i64; 2] {
        ends(mean, self.drawn().1)
    }
}

/// One day.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Day {
    /// The seed of its random numbers.
    pub seed: u64,
    /// `(time, other)`: the day of `seed` up to and including `time`, then the future of the day of `other`.
    pub fork: Option<(i64, u64)>,
    /// Whether phases vary. When false, each takes exactly its mean.
    pub varies: bool,
    /// The first second of the day.
    pub opens: i64,
    /// No truck is sent from this second on.
    pub closes: i64,
    /// The plants. Each has one loading bay.
    pub plants: Vec<Plant>,
    /// The trucks.
    pub trucks: Vec<Shift>,
    /// Half cubic yards that each of them holds.
    pub holds: i64,
    /// The orders.
    pub orders: Vec<Order>,
    /// The plant stops, at most one per plant.
    pub stops: Vec<Stop>,
    /// Whether each site tests the slump of every load and takes only what is within its tolerance
    /// ([`slump`](crate::slump)).
    pub tests: bool,
    /// Whether a site may be ready only some time after the ordered one ([`Day::ready`]).
    pub late: bool,
    /// What each answer of the dispatcher costs in time ([`think`](crate::think)). None while the day waits for it.
    pub thinking: Option<Pace>,
    /// The times and rules of a supplied day. None on a day that is drawn from a seed.
    pub own: Option<Own>,
}

impl Day {
    /// The `Micro-Drum-01` day of a seed: 3 plants, 35 trucks, 10 to 17 orders.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self::sized(seed, None, Sizes::Saudi)
    }

    /// The day of a seed on real ground. For each plant there are as many trucks and orders as on the day of
    /// [`Day::new`], and a site is as likely as homes were built there.
    #[must_use]
    pub fn on(ground: &Ground, seed: u64) -> Self {
        Self::sized(seed, Some(ground), Sizes::Saudi)
    }

    /// The day of a seed with order sizes and trucks of a choice, on real ground or in the toy's square.
    #[must_use]
    pub fn sized(seed: u64, ground: Option<&Ground>, sizes: Sizes) -> Self {
        Self::busy(seed, ground, sizes, 100)
    }

    /// The day of a seed with `busy` percent of the usual orders, like a day of a month in which less or more is built.
    #[must_use]
    pub fn busy(seed: u64, ground: Option<&Ground>, sizes: Sizes, busy: i64) -> Self {
        Self::forked(seed, None, ground, sizes, busy)
    }

    /// The same day with so many trucks. They start at the plants in turn, as on the usual day.
    #[must_use]
    pub fn staffed(self, trucks: usize) -> Self {
        Self { trucks: shifts(trucks, self.plants.len()), ..self }
    }

    /// The same day with sites that test the slump of every load.
    #[must_use]
    pub fn tested(self) -> Self {
        Self { tests: true, ..self }
    }

    /// The same day with sites that are not always ready at the ordered time.
    #[must_use]
    pub fn with_late_sites(self) -> Self {
        Self { late: true, ..self }
    }

    /// The same day with a dispatcher whose thinking takes time.
    #[must_use]
    pub fn with_thinking(self, pace: Pace) -> Self {
        Self { thinking: Some(pace), ..self }
    }

    /// When the crew of an order can begin. A dispatcher is not told before it happens.
    #[must_use]
    pub fn ready(&self, order: usize) -> i64 {
        let Order { key, start, .. } = self.orders[order];
        if !self.late {
            return start;
        }
        if !self.varies {
            return start + LATE_MEAN;
        }
        let by = |seed| start + along(&LATE, draw(seed, Stream::Ready, key, 0));
        let at = by(self.seed);
        match self.fork {
            Some((time, other)) if at > time => by(other).max(time + 1),
            _ => at,
        }
    }

    /// The day of `seed` up to and including `time`, then another future, the one of `other`.
    #[must_use]
    pub fn with_other_future(seed: u64, time: i64, other: u64) -> Self {
        Self::forked(seed, Some((time, other)), None, Sizes::Saudi, 100)
    }

    fn forked(seed: u64, fork: Option<(i64, u64)>, ground: Option<&Ground>, sizes: Sizes, busy: i64) -> Self {
        let plants = ground.map_or_else(|| PLANTS.map(Plant::from).to_vec(), |ground| ground.plants.clone());
        let (count, few) = (plants.len(), PLANTS.len());
        let [least, most] = sizes.orders().map(|orders| orders * count as i64 / few as i64 * busy / 100);
        let orders = between(draw(seed, Stream::Orders, 0, 0), least, most).unsigned_abs();
        Self {
            seed,
            fork,
            varies: true,
            opens: OPENS,
            closes: CLOSES,
            plants,
            trucks: shifts(TRUCKS * count / few, count),
            holds: sizes.holds(),
            orders: (0..orders).map(|key| order(seed, fork, ground, sizes, key)).collect(),
            stops: (0..count).filter_map(|plant| stop(seed, fork, plant)).collect(),
            tests: false,
            late: false,
            thinking: None,
            own: None,
        }
    }

    fn job(&self, order: usize) -> Option<&Job> {
        self.own.as_ref().map(|own| &own.jobs[order])
    }

    /// Mean seconds in the loading bay.
    #[must_use]
    pub fn batch(&self) -> i64 {
        self.own.as_ref().map_or(BATCH, |own| own.batch)
    }

    /// Mean seconds in the yard after loading.
    #[must_use]
    pub fn yard(&self) -> i64 {
        self.own.as_ref().map_or(YARD, |own| own.yard)
    }

    /// Mean seconds to wash at the site.
    #[must_use]
    pub fn wash(&self) -> i64 {
        self.own.as_ref().map_or(WASH, |own| own.wash)
    }

    /// Mean seconds to discharge `volume` half cubic yards at the site of an order.
    #[must_use]
    pub fn pours(&self, order: usize, volume: i64) -> i64 {
        self.job(order).map_or_else(|| pour_mean(volume), |job| job.pace[0] * volume / job.pace[1])
    }

    /// Seconds from the start of loading after which the site of an order refuses a load whose discharge has not begun.
    #[must_use]
    pub fn limit(&self, order: usize) -> i64 {
        self.job(order).map_or(LIMIT, |job| job.limit)
    }

    /// Whether a plant may load for an order. On a supplied day its mean way to the site has to end [`SPARE`] before
    /// the site refuses the load. A drawn day rules no plant out.
    #[must_use]
    pub fn serves(&self, plant: usize, order: usize) -> bool {
        let way = self.batch() + self.yard() + self.plants[plant].out_mean(self.orders[order].site);
        self.own.is_none() || way + SPARE <= self.limit(order)
    }

    /// Mean seconds from the start of loading until a truck stands at the site of an order, from the farthest plant that
    /// may load for it. A dispatcher that plans has to look farther ahead than this. 0 on a drawn day, whose region is
    /// small.
    #[must_use]
    pub fn reach(&self, order: usize) -> i64 {
        let site = self.orders[order].site;
        let ways = (0..self.plants.len()).filter(|plant| self.own.is_some() && self.serves(*plant, order));
        ways.map(|plant| self.batch() + self.yard() + self.plants[plant].out_mean(site)).max().unwrap_or(0)
    }

    /// Seconds that one phase takes. The order, the load's number and the leg fix it, not the truck.
    pub(crate) fn takes(&self, leg: Leg, order: usize, load: u64, mean: i64, begins: i64) -> i64 {
        if !self.varies {
            return mean;
        }
        let (stream, spread) = leg.drawn();
        let of = |seed| draw(seed, stream, self.orders[order].key, load);
        let spent = around(of(self.seed), mean, spread);
        match self.fork {
            Some((time, other)) if begins > time => around(of(other), mean, spread),
            // It was under way at `time`, so only the rest of it can differ.
            Some((time, other)) if begins + spent > time => time + 1 - begins + share(of(other), mean),
            _ => spent,
        }
    }
}

/// Trucks that start at the plants in turn. Those of one plant come half an hour apart, four times, and then again.
fn shifts(trucks: usize, plants: usize) -> Vec<Shift> {
    let first = [0, 1, 2, 3].map(|step| OPENS + step * HOUR / 2);
    (0..trucks).map(|n| Shift { plant: n % plants, on_duty: first[n / plants % 4] }).collect()
}

/// What a table of (parts per million, value) gives a draw, on straight lines between its rows.
fn along(table: &[(i64, i64)], draw: u32) -> i64 {
    let ppm = share(draw, 1_000_000);
    let above = table.iter().position(|(below, _)| ppm < *below).unwrap_or(table.len() - 1);
    let ((q0, v0), (q1, v1)) = (table[above - 1], table[above]);
    v0 + (v1 - v0) * (ppm - q0) / (q1 - q0)
}

fn percent(seed: u64, stream: Stream, entity: u64) -> i64 {
    share(draw(seed, stream, entity, 0), 100)
}

fn order(seed: u64, fork: Option<(i64, u64)>, ground: Option<&Ground>, sizes: Sizes, key: u64) -> Order {
    let now = drawn_order(seed, ground, sizes, key);
    let Some((time, other)) = fork else { return now };
    let then = drawn_order(other, ground, sizes, key);
    if now.called > time {
        // Nobody has heard of it yet, so all of it may differ.
        return if then.called > time { then } else { now };
    }
    let cancelled = match now.cancelled {
        Some(at) if at <= time => Some(at),
        _ => then.cancelled.filter(|at| *at > time),
    };
    Order { cancelled, ..now }
}

fn drawn_order(seed: u64, ground: Option<&Ground>, sizes: Sizes, key: u64) -> Order {
    let of = |stream| draw(seed, stream, key, 0);
    let in_the_square = |stream| between(of(stream), -REGION, REGION);
    let site = match ground {
        Some(ground) => ground.home(of(Stream::SiteX)),
        None => Point { x: in_the_square(Stream::SiteX), y: in_the_square(Stream::SiteY) },
    };
    let volume = along(sizes.table(), of(Stream::Size));
    let latest = (17 * HOUR - pour_mean(volume)).clamp(7 * HOUR, 14 * HOUR);
    let start = between(of(Stream::Start), 7 * HOUR, latest) / 900 * 900;
    let same_day = percent(seed, Stream::SameDay, key) < 20 && start - 2 * HOUR > OPENS;
    let called = if same_day { between(of(Stream::Called), OPENS, start - 2 * HOUR) } else { OPENS };
    let cancelled = (percent(seed, Stream::Cancels, key) < 10)
        .then(|| between(of(Stream::Cancelled), start - 3 * HOUR, start + HOUR).max(called));
    Order { key, site, volume, start, called, cancelled }
}

fn stop(seed: u64, fork: Option<(i64, u64)>, plant: usize) -> Option<Stop> {
    let now = drawn_stop(seed, plant);
    let Some((time, other)) = fork else { return now };
    match now {
        Some(stop) if stop.start <= time && stop.end <= time => now,
        Some(stop) if stop.start <= time => {
            let rest = share(draw(other, Stream::StopLength, plant as u64, 0), HOUR);
            Some(Stop { end: time + 1 + rest, ..stop })
        }
        _ => drawn_stop(other, plant).filter(|stop| stop.start > time),
    }
}

fn drawn_stop(seed: u64, plant: usize) -> Option<Stop> {
    let entity = plant as u64;
    if percent(seed, Stream::Stops, entity) >= 10 {
        return None;
    }
    let start = between(draw(seed, Stream::Stopped, entity, 0), 7 * HOUR, 15 * HOUR);
    let [low, high] = STOP_LASTS;
    Some(Stop { plant, start, end: start + between(draw(seed, Stream::StopLength, entity, 0), low, high) })
}
