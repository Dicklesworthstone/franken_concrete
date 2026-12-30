//! `fconc gym day` (plan §44.53, BD-140): a day of your own plants, trucks and orders, played many times over.
//!
//! The engine and the dispatchers are those of the drawn days. Here the file says what there is to do, and the seeds
//! draw only how long each thing takes. `crates/fconc-world/reference/day.py` reads the same file and works out the
//! same figures, and `tests/gym_day.rs` requires equal ones.

use super::gym::{dispatcher, num, or_null, stopped, within, yes};
use super::shock::half_up;
use super::{CliError, options, scenario as s};
use fconc_core::gaterec::json::Json;
use fconc_core::kernel::KernelCtl;
use fconc_core::refusal::RefusalCode;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use fconc_world::compare::each as play_each;
use fconc_world::day::{BATCH, Day, HOUR, Job, LATE_MEAN, Order, Own, Plant, Point, SPARE, Shift, Stop, WASH, YARD};
use fconc_world::day::{CAPACITY, POUR};
use fconc_world::own::{Outcome, TrucksOut, outcomes, rank, shared, trucks_out};
use fconc_world::play::{Event, Game, What};
use std::collections::BTreeMap;
use std::sync::Arc;

const LIMITATION: &str = "A simulation of the day that you described, not a forecast that anybody has checked against real days. How much a load, a drive, a pour or a wash varies comes from measured deliveries in Hong Kong and Colombia, because no US source gives it: every time between the shortest and the longest is taken as equally likely, whatever the hour, so rush hours, weather, breakdowns, cancellations and late orders are not in it unless you put them in. Each plant has one loading bay. An empty truck that stands at a plant is never driven to another one. The dispatcher is a program. It knows only what has happened so far: a stop takes it by surprise, planned or not, and it does not know your longest_gap_minutes. A person may do better or worse. No drivers' hours of service and no legal weights are counted. Nothing is sent to anybody.";
const LATE_LIMITATION: &str = " How late a site is ready is one assumed curve for every site, 10 minutes on average.";

const MOST_DAYS: i64 = 1_000;
const MOST_PLANTS: usize = 20;
const MOST_TRUCKS: usize = 200;
const MOST_ORDERS: usize = 250;
const MOST_LOADS: i64 = 800;
/// Percent of the listed trucks that `--fleets yes` tries.
const FLEETS: [usize; 7] = [60, 70, 80, 90, 100, 110, 120];

/// The day as the file gives it.
struct Supplied {
    plants: Vec<String>,
    shifts: Vec<(Shift, usize)>,
    orders: Vec<String>,
    /// The longest pause that an order allows, in seconds.
    gaps: Vec<Option<i64>>,
    /// With mean times, and without its trucks.
    day: Day,
}

fn text<'a>(value: &'a Json, key: &str) -> Result<&'a str, CliError> {
    let text = s::text(s::required(value, key)?, key)?;
    if text.trim().is_empty() { Err(CliError::usage(format!("{key} must not be empty"))) } else { Ok(text) }
}

/// A field that may be left out or null.
fn given<'a>(value: &'a Json, key: &str) -> Option<&'a Json> {
    value.get(key).filter(|value| **value != Json::Null)
}

fn whole(value: &Json, key: &str, low: i64, high: i64) -> Result<i64, CliError> {
    let found = i64::try_from(s::integer(value, key)?).ok().filter(|found| (low..=high).contains(found));
    found.ok_or_else(|| CliError::usage(format!("{key} takes a whole number from {low} to {high}")))
}

/// Seconds of a number of minutes, or the usual ones without it.
fn minutes(value: &Json, key: &str, usual: i64) -> Result<i64, CliError> {
    given(value, key).map_or(Ok(usual), |found| Ok(60 * whole(found, key, 1, 120)?))
}

/// Seconds since midnight of a time like "07:30". "25:30" is half past one of the next day.
fn clock(value: &Json, key: &str) -> Result<i64, CliError> {
    let word = text(value, key)?;
    let digits = |part: &str| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit());
    let two = |part: &str| digits(part).then(|| part.parse::<i64>().ok()).flatten();
    let found = word.split_once(':').and_then(|(hours, minutes)| Some((two(hours)?, two(minutes)?)));
    match found {
        Some((hours, minutes)) if hours < 48 && minutes < 60 => Ok(hours * HOUR + minutes * 60),
        _ => Err(CliError::usage(format!(
            "{key} must be a time like \"07:30\", up to \"47:59\" for a pour that goes past midnight, not {word:?}"
        ))),
    }
}

/// Half cubic yards of a number like "7.5".
fn half_yards(value: &Json, key: &str, most: i64) -> Result<i64, CliError> {
    let found = s::rational(s::required(value, key)?, key)?;
    let halves = match found.den() {
        1 => found.num().checked_mul(2),
        2 => Some(found.num()),
        _ => None,
    };
    let halves = halves.and_then(|halves| i64::try_from(halves).ok()).filter(|halves| (1..=2 * most).contains(halves));
    halves.ok_or_else(|| CliError::usage(format!("{key} takes cubic yards in steps of 0.5, from 0.5 to {most}")))
}

fn listed<'a>(value: &'a Json, key: &str, most: usize) -> Result<&'a [Json], CliError> {
    let rows = s::array(s::required(value, key)?, key)?;
    if rows.is_empty() || rows.len() > most {
        return Err(CliError::usage(format!("{key} takes 1 to {most} rows, not {}", rows.len())));
    }
    Ok(rows)
}

fn names(rows: &[Json], what: &str) -> Result<Vec<String>, CliError> {
    let mut names: Vec<String> = Vec::new();
    for row in rows {
        let name = text(row, "id")?.to_owned();
        if names.contains(&name) {
            return Err(CliError::domain(RefusalCode::IdReuse, format!("{what} has {name:?} twice")));
        }
        names.push(name);
    }
    Ok(names)
}

impl Supplied {
    fn read(file: &Json) -> Result<Self, CliError> {
        let fields = [
            "schema",
            "truck_holds_yd3",
            "closes",
            "load_minutes",
            "yard_minutes",
            "wash_minutes",
            "plants",
            "trucks",
            "orders",
            "stops",
        ];
        s::object(file, "day", &fields)?;
        if text(file, "schema")? != "fconc.gym.day.v1" {
            return Err(CliError::usage("schema must be fconc.gym.day.v1"));
        }
        let rows = listed(file, "plants", MOST_PLANTS)?;
        for row in rows {
            s::object(row, "plants[]", &["id"])?;
        }
        let plants = names(rows, "plants")?;
        let plant = |row: &Json| {
            let name = text(row, "plant")?;
            let found = plants.iter().position(|known| known == name);
            found.ok_or_else(|| CliError::usage(format!("{name:?} is not one of the plants")))
        };
        let mut shifts = Vec::new();
        for row in listed(file, "trucks", MOST_TRUCKS)? {
            s::object(row, "trucks[]", &["plant", "count", "on_duty"])?;
            let count = whole(s::required(row, "count")?, "count", 1, MOST_TRUCKS as i64)?;
            shifts.push((Shift { plant: plant(row)?, on_duty: clock(row, "on_duty")? }, count as usize));
        }
        let trucks: usize = shifts.iter().map(|(_, count)| count).sum();
        if trucks > MOST_TRUCKS {
            return Err(CliError::usage(format!("There are {trucks} trucks, and at most {MOST_TRUCKS} are played")));
        }
        let opens = shifts.iter().map(|(shift, _)| shift.on_duty).min().unwrap_or(0);
        let closes = clock(file, "closes")?;
        if closes <= opens {
            return Err(CliError::usage("closes must be later than the first shift's on_duty"));
        }
        let holds = half_yards(file, "truck_holds_yd3", 20)?;
        let rows = listed(file, "orders", MOST_ORDERS)?;
        let ids = names(rows, "orders")?;
        let mut roads = vec![BTreeMap::new(); plants.len()];
        let (mut orders, mut jobs, mut gaps, mut loads) = (Vec::new(), Vec::new(), Vec::new(), 0);
        for (number, (row, id)) in rows.iter().zip(&ids).enumerate() {
            let job = Self::order(row, id, &plants, opens, number)?;
            for (roads, metres) in roads.iter_mut().zip(job.roads) {
                roads.insert(job.order.site, metres);
            }
            loads += (job.order.volume + holds - 1) / holds;
            orders.push(job.order);
            jobs.push(job.job);
            gaps.push(job.gap);
        }
        if loads > MOST_LOADS {
            return Err(CliError::usage(format!("The day has {loads} loads, and at most {MOST_LOADS} are played")));
        }
        let (mut stops, mut stopped) = (Vec::new(), Vec::new());
        for row in given(file, "stops").map_or(Ok(&[][..]), |rows| s::array(rows, "stops"))? {
            s::object(row, "stops[]", &["plant", "from", "to"])?;
            let (plant, start, end) = (plant(row)?, clock(row, "from")?, clock(row, "to")?);
            if end <= start {
                return Err(CliError::usage("A stop must end after it begins"));
            }
            if stopped.contains(&plant) {
                return Err(CliError::usage("A plant can stop once a day"));
            }
            stopped.push(plant);
            // What was before the first shift does not matter.
            if end > opens {
                stops.push(Stop { plant, start: start.max(opens), end });
            }
        }
        let own = Own {
            batch: minutes(file, "load_minutes", BATCH)?,
            yard: minutes(file, "yard_minutes", YARD)?,
            wash: minutes(file, "wash_minutes", WASH)?,
            jobs,
        };
        let at = Point { x: 0, y: 0 };
        let day = Day {
            seed: 0,
            fork: None,
            varies: false,
            opens,
            closes,
            plants: roads.into_iter().map(|roads| Plant { at, roads: Some(Arc::new(roads)) }).collect(),
            trucks: Vec::new(),
            holds,
            orders,
            stops,
            tests: false,
            late: false,
            thinking: None,
            own: Some(own),
        };
        let supplied = Self { plants, shifts, orders: ids, gaps, day };
        for (number, id) in supplied.orders.iter().enumerate() {
            let day = &supplied.day;
            let serves = (0..supplied.plants.len()).filter(|plant| day.serves(*plant, number));
            let way = |plant: usize| day.batch() + day.yard() + day.plants[plant].out_mean(day.orders[number].site);
            let Some(shortest) = serves.map(way).min() else {
                let limit = day.limit(number) / 60;
                return Err(CliError::domain(
                    RefusalCode::LoadPastSpecAge,
                    format!(
                        "No plant can reach {id:?} in time: its limit is {limit} minutes from the start of loading, and loading, the yard and the drive take longer or leave less than {} minutes",
                        SPARE / 60
                    ),
                ));
            };
            if day.orders[number].start - shortest >= closes {
                return Err(CliError::usage(format!(
                    "To pour {id:?} at its start, its first load would have to be loaded when the plants are closed"
                )));
            }
        }
        Ok(supplied)
    }

    fn order(row: &Json, id: &str, plants: &[String], opens: i64, number: usize) -> Result<Read, CliError> {
        let fields = [
            "id",
            "start",
            "called",
            "yd3",
            "yd3_an_hour",
            "begin_within_minutes",
            "longest_gap_minutes",
            "drive_minutes",
        ];
        s::object(row, "orders[]", &fields)?;
        let Some(limit) = given(row, "begin_within_minutes") else {
            return Err(CliError::domain(
                RefusalCode::DischargeTermUnmet,
                format!(
                    "{id:?} does not say within how many minutes of loading its discharge must begin (begin_within_minutes); no limit is assumed"
                ),
            ));
        };
        let limit = 60 * whole(limit, "begin_within_minutes", 1, 600)?;
        let start = clock(row, "start")?;
        let called = given(row, "called").map_or(Ok(opens), |_| clock(row, "called"))?.max(opens);
        if called > start {
            return Err(CliError::usage(format!(
                "{id:?} must start at the first shift's on_duty or later, and be called before it starts"
            )));
        }
        let pace = match given(row, "yd3_an_hour") {
            Some(yards) => [HOUR / 2, whole(yards, "yd3_an_hour", 1, 400)?],
            None => [POUR, CAPACITY],
        };
        let gap = given(row, "longest_gap_minutes").map(|gap| whole(gap, "longest_gap_minutes", 1, 600)).transpose()?;
        let ways = s::required(row, "drive_minutes")?;
        s::object(ways, "drive_minutes", &plants.iter().map(String::as_str).collect::<Vec<_>>())?;
        let mut roads = Vec::new();
        for plant in plants {
            let Some(drive) = ways.get(plant) else {
                return Err(CliError::usage(format!("{id:?} has no drive_minutes from {plant:?}")));
            };
            // The engine drives metres: 15.02 a second out. Rounded up, they take the very seconds that were given.
            roads.push((60 * whole(drive, "drive_minutes", 1, 300)? * 15_020 + 999) / 1_000);
        }
        // The point is only a name for the place: its ways are supplied.
        let site = Point { x: number as i64, y: 0 };
        let volume = half_yards(row, "yd3", 5_000)?;
        Ok(Read {
            order: Order { key: number as u64, site, volume, start, called, cancelled: None },
            job: Job { pace, limit },
            gap: gap.map(|minutes| 60 * minutes),
            roads,
        })
    }

    /// The plants that may not load for an order because they are too far for its limit.
    fn far(&self, order: usize) -> Vec<Json> {
        let far = (0..self.plants.len()).filter(|plant| !self.day.serves(*plant, order));
        far.map(|plant| Json::str(&self.plants[plant])).collect()
    }

    /// The day with so many trucks in each shift. `seed` draws its times; without one everything takes its mean.
    fn with(&self, counts: &[usize], seed: Option<u64>, late: bool) -> Day {
        let shifts = self.shifts.iter().zip(counts);
        let trucks = shifts.flat_map(|((shift, _), count)| std::iter::repeat_n(*shift, *count)).collect();
        Day { trucks, late, varies: seed.is_some(), seed: seed.unwrap_or(0), ..self.day.clone() }
    }
}

/// An order as the file gives it.
struct Read {
    order: Order,
    job: Job,
    gap: Option<i64>,
    roads: Vec<i64>,
}

/// One play of the day.
struct Played {
    orders: Vec<Outcome>,
    trucks: TrucksOut,
    /// When each load began to load, by its order and its number.
    loading: BTreeMap<(usize, u64), i64>,
}

fn played(game: &Game) -> Played {
    let log = game.log();
    let loading = log.iter().filter(|event| event.what == What::Loading);
    let loading = loading.filter_map(|event| Some(((event.order?, event.load?), event.at))).collect();
    Played { orders: outcomes(game.day(), log), trucks: trucks_out(log), loading }
}

fn hours_minutes(at: i64) -> Json {
    // A minute that has begun counts, as on a wall clock.
    Json::Str(format!("{:02}:{:02}", at / HOUR, at % HOUR / 60))
}

fn yards(halves: i64) -> Json {
    Json::Str(format!("{}{}", halves / 2, if halves % 2 == 0 { "" } else { ".5" }))
}

/// Tenths of a sum over days, for each day: hours of seconds with `unit` 3600, yards of halves with 2.
fn a_day(sum: i64, days: usize, unit: i64) -> Json {
    let tenths = half_up(10 * sum, unit * days as i64);
    Json::Str(format!("{}.{}", tenths / 10, tenths % 10))
}

/// What half of the days and nine in ten of them do not exceed.
fn ranks(values: Vec<Option<i64>>, show: impl Fn(i64) -> Json) -> Json {
    let at = |percent| rank(values.clone(), percent).map_or(Json::Null, &show);
    Json::obj(vec![("half_of_days", at(50)), ("nine_in_ten_days", at(90))])
}

fn whole_minutes(seconds: i64) -> Json {
    num(half_up(seconds, 60))
}

/// Whether the pour paused for longer than its order allows. No order without a `longest_gap_minutes` does.
fn too_long(gap: Option<i64>, outcome: &Outcome) -> bool {
    gap.is_some_and(|gap| outcome.gap > gap)
}

fn order(supplied: &Supplied, number: usize, average: &Outcome, plays: &[Played]) -> Json {
    let (day, gap) = (&supplied.day, supplied.gaps[number]);
    let order = &day.orders[number];
    let of = |pick: &dyn Fn(&Outcome) -> Option<i64>| plays.iter().map(|one| pick(&one.orders[number])).collect();
    let days = |test: &dyn Fn(&Outcome) -> bool| num(plays.iter().filter(|one| test(&one.orders[number])).count());
    Json::obj(vec![
        ("id", Json::str(&supplied.orders[number])),
        ("start", hours_minutes(order.start)),
        ("yd3", yards(order.volume)),
        ("loads", num((order.volume + day.holds - 1) / day.holds)),
        ("plants_too_far", Json::Arr(supplied.far(number))),
        (
            "with_mean_times",
            Json::obj(vec![
                ("first_pour_late_minutes", average.late.map_or(Json::Null, whole_minutes)),
                ("crew_waits_minutes", whole_minutes(average.wait)),
                ("longest_gap_minutes", whole_minutes(average.gap)),
                ("ends", average.ends.map_or(Json::Null, hours_minutes)),
                ("yd3_not_poured", yards(average.short)),
            ]),
        ),
        ("first_pour_late_minutes", ranks(of(&|one| one.late), whole_minutes)),
        ("crew_waits_minutes", ranks(of(&|one| Some(one.wait)), whole_minutes)),
        ("ends", ranks(of(&|one| one.ends), hours_minutes)),
        ("days_gap_too_long", gap.map_or(Json::Null, |_| days(&|one| too_long(gap, one)))),
        ("days_load_refused", days(&|one| one.refused > 0)),
        ("days_not_all_poured", days(&|one| one.short > 0)),
    ])
}

/// The loads of the day with mean times, in the order of their loading, and when else each began to load.
fn timetable(supplied: &Supplied, day: &Day, log: &[Event], plays: &[Played]) -> Json {
    let row = |event: &Event| {
        let (truck, order, load) = (event.truck?, event.order?, event.load?);
        let time = |what: What| {
            let mine = |other: &&Event| (other.what, other.order, other.load) == (what, event.order, event.load);
            log.iter().find(mine).map_or(Json::Null, |found| hours_minutes(found.at))
        };
        let loading = plays.iter().map(|one| one.loading.get(&(order, load)).copied()).collect::<Vec<_>>();
        let end = |percent| rank(loading.clone(), percent).map_or(Json::Null, hours_minutes);
        // Trucks are counted at the plant where their shift starts.
        let home = day.trucks[truck].plant;
        let number = day.trucks[..=truck].iter().filter(|other| other.plant == home).count();
        Some(Json::obj(vec![
            ("order", Json::str(&supplied.orders[order])),
            ("load", num(load + 1)),
            ("yd3", yards(event.volume)),
            ("plant", event.plant.map_or(Json::Null, |plant| Json::str(&supplied.plants[plant]))),
            ("truck", Json::Str(format!("{} {number}", supplied.plants[home]))),
            ("loads", hours_minutes(event.at)),
            ("leaves", time(What::Left)),
            ("arrives", time(What::Arrived)),
            ("pours", time(What::Pouring)),
            ("poured", time(What::Poured)),
            ("back", time(What::Back)),
            ("loads_from", end(10)),
            ("loads_to", end(90)),
        ]))
    };
    Json::Arr(log.iter().filter(|event| event.what == What::Loading).filter_map(row).collect())
}

/// The whole day over all plays.
fn all(supplied: &Supplied, plays: &[Played]) -> Vec<(&'static str, Json)> {
    let days = plays.len();
    let waits: Vec<i64> = plays.iter().map(|one| one.orders.iter().map(|order| order.wait).sum()).collect();
    let with = |test: &dyn Fn(usize, &Outcome) -> bool| {
        let any = |one: &&Played| one.orders.iter().enumerate().any(|(number, order)| test(number, order));
        num(plays.iter().filter(any).count())
    };
    let nine = |pick: &dyn Fn(&Played) -> Option<i64>| rank(plays.iter().map(pick).collect(), 90);
    vec![
        ("crews_wait_hours_a_day", a_day(waits.iter().sum(), days, HOUR)),
        ("crews_wait_minutes", ranks(waits.iter().copied().map(Some).collect(), whole_minutes)),
        ("days_gap_too_long", with(&|number, order| too_long(supplied.gaps[number], order))),
        ("days_load_refused", with(&|_, order| order.refused > 0)),
        ("days_not_all_poured", with(&|_, order| order.short > 0)),
        (
            "yd3_not_poured_a_day",
            a_day(plays.iter().flat_map(|one| &one.orders).map(|order| order.short).sum(), days, 2),
        ),
        ("truck_hours_a_day", a_day(plays.iter().map(|one| one.trucks.spent).sum(), days, HOUR)),
        ("most_trucks_out", or_null(nine(&|one| Some(one.trucks.most as i64)))),
        ("last_truck_home", nine(&|one| one.trucks.last).map_or(Json::Null, hours_minutes)),
    ]
}

/// `fconc gym day`.
pub(super) fn run(args: &[String], ctl: &KernelCtl<'_>) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["input", "days", "dispatcher", "late-sites", "fleets"], &[])?;
    let source = s::read(opts.required("input")?)?;
    let name = opts.optional("dispatcher").unwrap_or("punctual");
    let make = dispatcher(name)?;
    let days = within(opts.optional("days"), "--days", 10, MOST_DAYS)?.unwrap_or(100) as u64;
    let late = yes(opts.optional("late-sites"), "--late-sites")?;
    let fleets = yes(opts.optional("fleets"), "--fleets")?;
    let supplied = Supplied::read(&source.value)?;
    let counts: Vec<usize> = supplied.shifts.iter().map(|(_, count)| *count).collect();
    let trucks: usize = counts.iter().sum();
    let plays = |counts: &[usize]| -> Result<Vec<Played>, CliError> {
        let days = (0..days).map(|seed| supplied.with(counts, Some(seed), late));
        play_each(days, [&make], |[game]| played(game), ctl).map_err(stopped)
    };
    let average = supplied.with(&counts, None, late);
    let once = play_each([average.clone()], [&make], |[game]| (played(game), game.log().to_vec()), ctl);
    let (calm, log) = once.map_err(stopped)?.pop().expect("one day");
    let every = plays(&counts)?;
    let day = &supplied.day;
    let orders = (0..supplied.orders.len()).map(|number| order(&supplied, number, &calm.orders[number], &every));
    let mut whole_day = vec![
        ("yd3", yards(day.orders.iter().map(|order| order.volume).sum())),
        ("loads", num(day.orders.iter().map(|order| (order.volume + day.holds - 1) / day.holds).sum::<i64>())),
        ("trucks", num(trucks)),
    ];
    whole_day.extend(all(&supplied, &every));
    let mut others = Vec::new();
    if fleets {
        let mut totals = FLEETS.map(|percent| ((trucks * percent + 50) / 100).max(1)).to_vec();
        totals.dedup();
        for total in totals {
            let counts = shared(&supplied.shifts, total);
            let mut row = vec![("trucks", num(total)), ("of_each_row", Json::Arr(counts.iter().map(num).collect()))];
            let other = (total != trucks).then(|| plays(&counts)).transpose()?;
            row.extend(all(&supplied, other.as_ref().unwrap_or(&every)));
            others.push(Json::obj(row));
        }
    }
    let mut means = vec![
        ("load_minutes", num(day.batch() / 60)),
        ("yard_minutes", num(day.yard() / 60)),
        ("wash_minutes", num(day.wash() / 60)),
    ];
    if late {
        means.push(("site_late_minutes", num(LATE_MEAN / 60)));
    }
    let limitation = format!("{LIMITATION}{}", if late { LATE_LIMITATION } else { "" });
    Ok(VerbOutput::GymDay(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(source.digest.to_hex())),
        ("dispatcher", Json::str(name)),
        ("days", num(days)),
        ("late_sites", Json::Bool(late)),
        ("means", Json::obj(means)),
        ("day", Json::obj(whole_day)),
        ("orders", Json::Arr(orders.collect())),
        ("timetable", timetable(&supplied, &average, &log, &every)),
        ("fleets", if fleets { Json::Arr(others) } else { Json::Null }),
        ("limitation", Json::Str(limitation)),
    ]))))
}
