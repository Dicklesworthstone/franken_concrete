//! The dispatch day of `fconc-world` on the command line (plan §44.10, BD-099).
//!
//! `gym play` plays one day with a built-in dispatcher and shows all of it. `gym loads` shows the concrete of every
//! load of that day (plan §44.24, BD-110). `gym compare` sets two dispatchers against each other on the same days.
//! `gym env` lets any program be the dispatcher: one JSON request a line on stdin, one JSON reply a line on stdout, and
//! the usual envelope last. Whole numbers are decimal strings, both ways.
//!
//! With `--ground` a day has real plants, sites and roads (plan §44.28, BD-115). `tools/twin/ground_table.py` builds
//! `archive/twin/ground.json`, which is compiled in. With `--slump-test` its sites take only concrete with about the
//! ordered slump (plan §44.29, BD-116). With `--orders us` orders are as large as US loads suggest, and with
//! `--late-sites yes` a site is not always ready at the ordered time (plan §44.10, BD-099). With `--think-time yes` the
//! world goes on while a dispatcher thinks (plan §28.6, BD-031).

use super::plants::{field, items, text};
use super::{CliError, Options, options, tickets, weather};
use fconc_core::gaterec::json::Json;
use fconc_core::kernel::KernelCtl;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::parse_exact_integer;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use fconc_world::alarm::{Alarm, LIMIT as ALARM_LIMIT, START};
use fconc_world::ceiling::{TWELFTHS, bad_luck, ceiling};
use fconc_world::compare::{Both, Ended, Hundredths, each as play_each, earned, limits, paired, reach};
use fconc_world::day::{BATCH, DISPOSE, Day, LATE_MEAN, LIMIT, MAX_GAP, Point, Sizes, WASH, YARD, pour_mean};
use fconc_world::ground::Ground;
use fconc_world::load::{
    EVERY, Known, Load, MIX, Reading, Setting, TARGET_UM, TOLERANCE_UM, Unknown, loads as read_loads,
};
use fconc_world::play::{Event, Game, Seen, Thought, What};
use fconc_world::policy::{BUILT_IN, Dispatcher, Make, Slow, allowing, play as play_day};
use fconc_world::score::{
    COLD_JOINT, CREW_HOUR, DUMPING, MATERIAL, Money, OVERTIME_HOUR, PRICE, SHIFT, SHORT, TRUCK_HOUR, score,
};
use fconc_world::slump::{HELD, MIXING};
use fconc_world::think::{Pace, Request, TOKEN_BYTES, Wrong, read as read_request, step, tokens};
use std::collections::BTreeSet;
use std::io::{BufRead, Read, Write};

/// Seeds below this one are for tuning a dispatcher; a reported comparison uses the others (plan §44.10).
const FIRST_REPORT_SEED: u64 = 10_000;
/// The most days that one comparison plays.
const MOST_DAYS: u64 = 5_000;
/// The longest request line, in bytes.
const LONGEST_LINE: u64 = 1 << 20;
/// The most tokens that a dispatcher of a comparison thinks before each answer.
const MOST_TOKENS: i64 = 100_000;
const LIMITATION: &str = "A toy: the costs are assumptions and no number is evidence about a real plant. Seeds are public, so anyone can look a day up with gym play before dispatching it; a result shows what a dispatcher did, not what it could do without knowing the day.";

const GROUND: &str = include_str!("../../../../archive/twin/ground.json");
const GROUND_LIMITATION: &str = "The map is real and the rest is a toy. The plants are one operator's, but its orders, trucks, times and costs are not known: those here are assumptions, and no number is evidence about that operator. A road is the shortest way along the streets, without one-way rules, forbidden turns or traffic. Sites lie where homes were built since 2020, by Census's estimate for each block group, so shops, roads and other work are missing. Seeds are public, so anyone can look a day up with gym play before dispatching it; a result shows what a dispatcher did, not what it could do without knowing the day.";

const SLUMP_LIMITATION: &str = " The sites know one concrete, which lost slump more slowly than the others of the same study. With its retarder or its faster drums they would refuse more loads, up to many times as many, so the share of refused loads is not a forecast.";

const US_LIMITATION: &str = " The order sizes are assumed: they give the average US load of 2023, 8.5 cubic yards, in trucks that hold 10, but no US source that was found says how large orders are.";

const THINK_LIMITATION: &str = " What an answer costs in time is assumed: 30 seconds and 0.05 seconds for each token, one token for every 4 bytes of the text that is sent. No model was timed, and a program that keeps its reasoning to itself pays for its actions alone.";

const LATE_LIMITATION: &str = " How late a site is ready is one assumed curve for every site. Its mean is set by measured pours in Hong Kong of 1999 and 2000; no US measurement was found that says why trucks wait.";

/// What the days are played on, the toy's square or real ground with the table it was read from, whether the sites test
/// the slump and whether they may be late, whose order sizes they have, and what thinking costs.
struct Map {
    ground: Option<(Json, Ground)>,
    tests: bool,
    late: bool,
    sizes: Sizes,
    thinking: Option<Pace>,
}

impl Map {
    fn read(opts: &Options) -> Result<Self, CliError> {
        let sizes = match opts.optional("orders") {
            None | Some("saudi") => Sizes::Saudi,
            Some("us") => Sizes::Us,
            Some(_) => return Err(CliError::usage("--orders takes saudi or us")),
        };
        let tests = yes(opts.optional("slump-test"), "--slump-test")?;
        let late = yes(opts.optional("late-sites"), "--late-sites")?;
        let thinking = pace(opts.optional("think-time"))?;
        Ok(Self { ground: Self::ground(opts.optional("ground"))?, tests, late, sizes, thinking })
    }

    fn ground(name: Option<&str>) -> Result<Option<(Json, Ground)>, CliError> {
        let Some(name) = name else { return Ok(None) };
        let table = Json::parse(GROUND).expect("the compiled ground is JSON");
        let own = text(field(&table, "name"));
        if name != own {
            return Err(CliError::usage(format!("There is no ground {name:?}; this build has {own}")));
        }
        let ground = Ground::read(&table).expect("the compiled ground has plants, homes and a road between each two");
        Ok(Some((table, ground)))
    }

    fn day(&self, seed: u64) -> Day {
        let ground = self.ground.as_ref().map(|(_, ground)| ground);
        Day { tests: self.tests, late: self.late, thinking: self.thinking, ..Day::sized(seed, ground, self.sizes) }
    }

    /// Where the real ground comes from, with its plants in the order of their numbers. Null for the toy's.
    fn shown(&self) -> Json {
        let Some((table, _)) = &self.ground else { return Json::Null };
        let plant =
            |plant: &Json| Json::obj(["epa_id", "address", "zip"].map(|key| (key, field(plant, key).clone())).to_vec());
        let mut fields = ["name", "county", "new_homes", "new_homes_margin", "last_evidence_us", "credit", "checks"]
            .map(|key| (key, field(table, key).clone()))
            .to_vec();
        fields.push(("plants", list(items(field(table, "plants")), plant)));
        Json::obj(fields)
    }

    fn limitation(&self) -> Json {
        let map = if self.ground.is_some() { GROUND_LIMITATION } else { LIMITATION };
        let slump = if self.tests { SLUMP_LIMITATION } else { "" };
        Json::Str(format!("{map}{slump}{}", self.sites_limitation()))
    }

    /// What is assumed about the orders and their sites.
    fn sites_limitation(&self) -> String {
        let sizes = if self.sizes == Sizes::Us { US_LIMITATION } else { "" };
        let late = if self.late { LATE_LIMITATION } else { "" };
        [sizes, late, if self.thinking.is_some() { THINK_LIMITATION } else { "" }].concat()
    }

    /// What thinking costs, for the rules of an answer.
    fn think_time(&self) -> Vec<(&'static str, Json)> {
        let mut rules = vec![("think_time", Json::str(self.thinking.map_or("no", Pace::word)))];
        if let Some(pace) = self.thinking {
            rules.extend([
                ("answer_ms", num(pace.answer_ms())),
                ("token_ms", num(pace.token_ms())),
                ("bytes_a_token", num(TOKEN_BYTES)),
            ]);
        }
        rules
    }
}

/// What `--think-time` says. Its words choose among the world's rules; how long an answer took is nobody's to say.
fn pace(word: Option<&str>) -> Result<Option<Pace>, CliError> {
    match word {
        None | Some("no") => Ok(None),
        Some(word) if word.starts_with(|first: char| first.is_ascii_digit()) => Err(CliError::domain(
            RefusalCode::CallerDeclaredLatency,
            "--think-time takes no, half, yes or double: the world counts the time of an answer, and nobody tells it",
        )),
        Some(word) => Pace::ALL
            .into_iter()
            .find(|pace| pace.word() == word)
            .map(Some)
            .ok_or_else(|| CliError::usage("--think-time takes no, half, yes or double")),
    }
}

/// What ended the play of many days: only the control can, for the built-in dispatchers keep the rules.
pub(super) fn stopped(end: Ended) -> CliError {
    match end {
        Ended::Stopped(stopped) => stopped.into(),
        Ended::Refused(why) => panic!("a built-in dispatcher asked for what the rules do not allow: {why}"),
    }
}

pub(super) fn dispatcher(name: &str) -> Result<Make, CliError> {
    BUILT_IN.iter().find(|(known, _)| *known == name).map(|(_, make)| *make).ok_or_else(|| {
        let known = BUILT_IN.map(|(known, _)| known).join(", ");
        CliError::usage(format!("There is no dispatcher {name:?}; this build has {known}"))
    })
}

fn whole(source: &str, what: &str) -> Result<u64, CliError> {
    let value = parse_exact_integer(source)
        .map_err(|error| CliError::domain(error.refusal_code(), format!("{what}: {error}")))?;
    u64::try_from(value).map_err(|_| CliError::usage(format!("{what} must be 0 or more and below 2^64")))
}

/// An option that is yes or no, and no when it is absent.
pub(super) fn yes(value: Option<&str>, what: &str) -> Result<bool, CliError> {
    match value {
        None | Some("no") => Ok(false),
        Some("yes") => Ok(true),
        Some(_) => Err(CliError::usage(format!("{what} takes yes or no"))),
    }
}

pub(super) fn num(value: impl ToString) -> Json {
    Json::Str(value.to_string())
}

pub(super) fn or_null(value: Option<impl ToString>) -> Json {
    value.map_or(Json::Null, num)
}

fn list<T>(values: impl IntoIterator<Item = T>, each: impl FnMut(T) -> Json) -> Json {
    Json::Arr(values.into_iter().map(each).collect())
}

fn money(money: &Money) -> Json {
    let mut lines: Vec<_> = money.lines().iter().map(|(name, cents)| (*name, num(cents))).collect();
    lines.push(("total", num(money.total())));
    Json::obj(lines)
}

/// A finished day's money, and the most that anybody could have earned on it (plan §44.21). Both extra numbers are whole
/// cents: the ceiling rounded up and the bad luck down, so that total plus bad luck stays at or below the ceiling. Where
/// thinking takes time, what it came to follows.
fn result(game: &Game) -> Vec<(&'static str, Json)> {
    let (day, log) = (game.day(), game.log());
    let mut fields = vec![
        ("money", money(&score(day, log))),
        ("ceiling", num(-(-ceiling(day)).div_euclid(TWELFTHS))),
        ("bad_luck", num(bad_luck(day, log).div_euclid(TWELFTHS))),
    ];
    if day.thinking.is_some() {
        let Thought { answers, seconds, lapsed } = game.thought();
        let thinking = vec![("answers", num(answers)), ("seconds", num(seconds)), ("lapsed", num(lapsed))];
        fields.push(("thinking", Json::obj(thinking)));
    }
    fields
}

/// What every day has in common, in the units of the answers.
fn rules(map: &Map) -> Json {
    let mut rules = vec![
        ("units", Json::str("seconds since midnight, metres, half cubic yards, cents")),
        ("orders", Json::str(map.sizes.word())),
        ("truck_holds", num(map.sizes.holds())),
        ("mean_batch_s", num(BATCH)),
        ("mean_yard_s", num(YARD)),
        ("mean_pour_s", num(pour_mean(map.sizes.holds()))),
        ("mean_wash_s", num(WASH)),
        ("dispose_s", num(DISPOSE)),
        ("refused_after_s", num(LIMIT)),
        ("cold_joint_after_s", num(MAX_GAP)),
        ("overtime_after_s", num(SHIFT)),
        ("price_yd3", num(PRICE)),
        ("material_yd3", num(MATERIAL)),
        ("truck_hour", num(TRUCK_HOUR)),
        ("overtime_hour", num(OVERTIME_HOUR)),
        ("crew_hour", num(CREW_HOUR)),
        ("cold_joint", num(COLD_JOINT)),
        ("dumping_yd3", num(DUMPING)),
        ("short_yd3", num(SHORT)),
        ("slump_test", Json::Bool(map.tests)),
        ("late_sites", Json::Bool(map.late)),
    ];
    rules.extend(map.think_time());
    if map.late {
        rules.push(("mean_late_s", num(LATE_MEAN)));
    }
    if map.tests {
        rules.extend([
            ("slump_um", num(TARGET_UM)),
            ("slump_tolerance_um", num(TOLERANCE_UM)),
            ("water_mixing_s", num(MIXING)),
        ]);
    }
    Json::obj(rules)
}

fn place(at: Point) -> [(&'static str, Json); 2] {
    [("x", num(at.x)), ("y", num(at.y))]
}

fn event(event: &Event) -> Json {
    Json::Arr(vec![
        num(event.at),
        Json::str(event.what.word()),
        or_null(event.truck),
        or_null(event.order),
        or_null(event.load),
        or_null(event.plant),
        num(event.volume),
    ])
}

/// One finished day: `fconc gym play`.
pub(super) fn play(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts =
        options(args, &["seed", "dispatcher", "ground", "slump-test", "late-sites", "orders", "think-time"], &[])?;
    let map = Map::read(&opts)?;
    let seed = whole(opts.required("seed")?, "--seed")?;
    let name = opts.optional("dispatcher").unwrap_or("rolling");
    let game = play_day(map.day(seed), dispatcher(name)?().as_mut())
        .expect("a built-in dispatcher gives only actions that the rules allow");
    let day = game.day();
    let orders = list(day.orders.iter().enumerate(), |(number, order)| {
        let mut fields = place(order.site).to_vec();
        fields.extend([
            ("volume", num(order.volume)),
            ("start", num(order.start)),
            ("ready", num(day.ready(number))),
            ("called", num(order.called)),
            ("cancelled", or_null(order.cancelled)),
            ("road_m", list(&day.plants, |plant| num(plant.road(order.site)))),
        ]);
        Json::obj(fields)
    });
    let mut output = vec![
        ("scope", Json::str("ToyFixture")),
        ("ground", map.shown()),
        ("seed", num(seed)),
        ("dispatcher", Json::str(name)),
        ("rules", rules(&map)),
        ("opens", num(day.opens)),
        ("closes", num(day.closes)),
        ("plants", list(&day.plants, |plant| Json::obj(place(plant.at).to_vec()))),
        (
            "trucks",
            list(&day.trucks, |truck| Json::obj(vec![("plant", num(truck.plant)), ("on_duty", num(truck.on_duty))])),
        ),
        ("orders", orders),
        (
            "stops",
            list(&day.stops, |stop| {
                Json::obj(vec![("plant", num(stop.plant)), ("start", num(stop.start)), ("end", num(stop.end))])
            }),
        ),
        ("log", list(game.log(), event)),
        ("limitation", map.limitation()),
    ];
    output.extend(result(&game));
    Ok(VerbOutput::GymPlay(JsonDocument(Json::obj(output))))
}

/// A whole number between two others, or the default when the option is absent.
pub(super) fn within(source: Option<&str>, what: &str, low: i64, high: i64) -> Result<Option<i64>, CliError> {
    let Some(source) = source else { return Ok(None) };
    let value = parse_exact_integer(source)
        .map_err(|error| CliError::domain(error.refusal_code(), format!("{what}: {error}")))?;
    let found = i64::try_from(value).ok().filter(|value| (low..=high).contains(value));
    found.map(Some).ok_or_else(|| CliError::usage(format!("{what} takes a whole number from {low} to {high}")))
}

fn known(value: Known) -> Json {
    value.map_or_else(|why| Json::obj(vec![("unknown", Json::str(why.word()))]), num)
}

fn reading(at: &Reading) -> Json {
    Json::Arr(vec![
        num(at.at),
        at.what.map_or(Json::Null, |what| Json::str(what.word())),
        num(at.age),
        num(at.turns),
        known(at.slump),
        known(at.temperature),
        known(at.yield_stress),
    ])
}

/// Where each number of `gym loads` comes from: the field, the source, and what it covers.
const LOAD_SOURCES: [(&str, &str, &str); 8] = [
    (
        "air, with --hours",
        "NOAA NCEI, Global Historical Climatology Network hourly (GHCNh), 2023",
        "The station that fconc twin weather gives the plant. Each load meets the reading of the full hour nearest the end of its loading.",
    ),
    (
        "slump",
        "WA-RD 831.1 (WSDOT, 2014), table 7-4, p. 268",
        "One plant's Class 4000 concrete in a truck mixer, the mean of two tests: 5 to 120 minutes at 4 or 8 turns a minute, 5 to 90 at 15. Straight lines between the measured minutes.",
    ),
    (
        "temperature, air up to 40 F",
        "ACI 306R-88, eq. 3-6, p. 306R-7",
        "Drop in an hour in a revolving drum: a quarter of the difference between the concrete at the job and the air.",
    ),
    (
        "temperature, air above 90 F",
        "FHWA/TX-89+1117-2, fig. 5.21, p. 177",
        "Mean rise of 19 truck loads until 30, 60 and 90 minutes after batching; first reading 81 to 90 F.",
    ),
    (
        "yield_stress",
        "NISTIR 6094 (1998), eq. 19, p. 44",
        "Slumps above 100 mm. It misses the report's own mixtures by 162 Pa on average.",
    ),
    (
        "weights asked for",
        "NRMCA Member National and Regional LCA Benchmark, V3.0 (Athena, 2019), table B5, p. 74",
        "The Pacific Northwest's average 4000 psi concrete. The slump study's own mix is not printed.",
    ),
    (
        "weights shown, first slump",
        "generated",
        "Drawn evenly inside the tolerances of ASTM C94/C94M-20: cement and water 1%, aggregate 2%, slump 1 in.",
    ),
    ("times", "generated", "The day's event log, as in gym play."),
];
/// The sources of a day whose sites test the slump.
const SITE_SOURCES: [(&str, &str, &str); 4] = [
    (
        "slump after the site's water",
        "FHWA/TX-88+1117-1, figures 4.1 to 4.4, pp. 45-48, and tables 3.1 to 3.4, pp. 32-35",
        "One of 18 gains measured in truck mixers at 90 to 99 F, drawn for each load: 0.35 to 2.8 in for a gallon in each cubic yard, 1.35 on average. From then on the load is taken to lose slump as if it had always had that much.",
    ),
    (
        "water_added",
        "NRMCA, CIP 26 (2014), p. 1; ASTM C94/C94M-20, 12.7",
        "A rule of thumb: 10 lb in each cubic yard for an inch, once, and no more than the plant kept back; then 30 turns of the drum.",
    ),
    ("water kept back at the plant", "assumed", "5% of the mix's water, 15 lb in each cubic yard."),
    (
        "first slump",
        "generated",
        "What gives 4 in after the mean way to the site, and up to 1 in off that, drawn evenly.",
    ),
];
const LOAD_LIMITATION: &str = "A toy day with measured concrete. One mix and one plant's slump tests. The first slump is drawn around the ordered 4 in; a plant can batch wetter to arrive on target, so the share of loads out of tolerance is not a forecast. No water is added on site, and no strength is claimed.";
const LOAD_SITE_LIMITATION: &str = "A toy day with measured concrete. One mix and one plant's slump tests. The plant aims at 4 in for the mean way out, and a site adds water to a stiff load once. That a site refuses every load that is off, and that slump is lost in proportion to what there is, are assumptions, and no strength is claimed.";
const LOAD_MAP_LIMITATION: &str = " With --hours the air was measured near a real plant; the day's own orders are still made up, and without --ground its plants and roads too.";

const LOAD_OPTIONS: &[&str] = &[
    "seed",
    "dispatcher",
    "drum-rpm",
    "retarder",
    "air-f",
    "plant",
    "day",
    "hours",
    "concrete-f",
    "ground",
    "slump-test",
    "late-sites",
    "orders",
    "think-time",
    "events",
];

/// The concrete of every load of one day: `fconc gym loads`.
pub(super) fn loads(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, LOAD_OPTIONS, &[])?;
    let map = Map::read(&opts)?;
    let seed = whole(opts.required("seed")?, "--seed")?;
    let name = opts.optional("dispatcher").unwrap_or("rolling");
    let steady = within(opts.optional("air-f"), "--air-f", -60, 130)?;
    let measured = match (opts.optional("plant"), opts.optional("day"), opts.optional("hours")) {
        (None, None, None) => None,
        (Some(plant), Some(date), Some(path)) => Some((plant, date, weather::day(plant, date, path)?)),
        _ => return Err(CliError::usage("--plant, --day and --hours are given together or not at all")),
    };
    let air = match (steady, &measured) {
        (None, None) => [None; 24],
        (Some(air), None) => [Some(1000 * air); 24],
        (None, Some((_, _, day))) => day.hours.map(|hour| hour.air()),
        (Some(_), Some(_)) => return Err(CliError::usage("Give --air-f or a measured day, not both")),
    };
    let setting = Setting {
        rpm: within(opts.optional("drum-rpm"), "--drum-rpm", 1, 30)?.unwrap_or(4),
        retarder: yes(opts.optional("retarder"), "--retarder")?,
        air,
        concrete: within(opts.optional("concrete-f"), "--concrete-f", 32, 120)?,
    };
    if (steady.is_none() && measured.is_none()) != setting.concrete.is_none() {
        return Err(CliError::usage("--concrete-f goes with --air-f or with a measured day, and they with it"));
    }
    if map.tests && (setting.rpm, setting.retarder) != (4, false) {
        return Err(CliError::usage("--slump-test yes goes with 4 drum turns a minute and no retarder"));
    }
    let events = yes(opts.optional("events"), "--events")?;
    let game = play_day(map.day(seed), dispatcher(name)?().as_mut())
        .expect("a built-in dispatcher gives only actions that the rules allow");
    let day = read_loads(game.day(), game.log(), &setting);
    let count = |wanted: Option<bool>| num(day.iter().filter(|load| load.in_tolerance() == wanted).count());
    let refused = |load: &&Load| load.readings.last().is_some_and(|last| last.what == Some(What::Refused));
    let load = |load: &Load| {
        Json::obj(vec![
            ("order", num(load.order)),
            ("load", num(load.number)),
            ("truck", num(load.truck)),
            ("volume", num(load.volume)),
            ("wanted", list(load.wanted, num)),
            ("weighed", list(load.weighed, num)),
            ("density", num(load.density)),
            ("water_left", num(load.water_left)),
            ("water_added", num(load.water_added)),
            ("air", or_null(load.air)),
            ("in_tolerance", load.in_tolerance().map_or(Json::Null, Json::Bool)),
            ("readings", list(&load.readings, reading)),
        ])
    };
    let load_limits =
        if map.tests { format!("{LOAD_SITE_LIMITATION}{SLUMP_LIMITATION}") } else { LOAD_LIMITATION.to_owned() };
    let reasons = [
        Unknown::Early,
        Unknown::Late,
        Unknown::Speed,
        Unknown::NotGiven,
        Unknown::Air,
        Unknown::Concrete,
        Unknown::Slump,
        Unknown::Stiff,
    ];
    let mut output = vec![
        ("scope", Json::str("ToyFixture")),
        ("ground", map.shown()),
        ("seed", num(seed)),
        ("dispatcher", Json::str(name)),
        (
            "setting",
            Json::obj(vec![
                ("drum_rpm", num(setting.rpm)),
                ("retarder", Json::Bool(setting.retarder)),
                ("air_f", or_null(steady)),
                (
                    "air_measured",
                    measured.as_ref().map_or(Json::Null, |(plant, date, day)| {
                        Json::obj(vec![
                            ("plant", Json::str(plant)),
                            ("date", Json::str(date)),
                            ("station", Json::str(&day.station)),
                            ("utc_offset_h", num(day.offset)),
                        ])
                    }),
                ),
                ("concrete_f", or_null(setting.concrete)),
                ("target_slump_um", num(TARGET_UM)),
                ("slump_tolerance_um", num(TOLERANCE_UM)),
                ("reading_every_s", num(EVERY)),
                ("orders", Json::str(map.sizes.word())),
                ("slump_test", Json::Bool(map.tests)),
                ("late_sites", Json::Bool(map.late)),
                ("think_time", Json::str(map.thinking.map_or("no", Pace::word))),
                ("water_kept_back_yd3", num(if map.tests { HELD } else { 0 })),
            ]),
        ),
        ("materials", list(MIX, |(name, _, _)| Json::str(name))),
        (
            "summary",
            Json::obj(vec![
                ("loads", num(day.len())),
                ("in_tolerance", count(Some(true))),
                ("out_of_tolerance", count(Some(false))),
                ("unknown_or_refused", count(None)),
                ("refused", num(day.iter().filter(refused).count())),
            ]),
        ),
        ("loads", list(&day, load)),
        ("reasons", Json::obj(reasons.map(|why| (why.word(), Json::str(why.reason()))).to_vec())),
        (
            "sources",
            list(
                LOAD_SOURCES.iter().chain(if map.tests { &SITE_SOURCES[..] } else { &[] }),
                |(what, source, covers)| {
                    Json::obj(vec![
                        ("for", Json::str(what)),
                        ("source", Json::str(source)),
                        ("covers", Json::str(covers)),
                    ])
                },
            ),
        ),
        ("limitation", Json::Str(format!("{load_limits}{LOAD_MAP_LIMITATION}{}", map.sites_limitation()))),
    ];
    if let Some((_, _, day)) = &measured {
        output.push(("input_digest", Json::Str(day.digest.to_hex())));
    }
    if events {
        output.push(("load_events", tickets::events(game.day(), game.log(), &day)?.to_json()));
    }
    Ok(VerbOutput::GymLoads(JsonDocument(Json::obj(output))))
}

const COMPARE_OPTIONS: &[&str] = &[
    "days",
    "from",
    "first",
    "second",
    "first-tokens",
    "second-tokens",
    "first-allows",
    "second-allows",
    "ground",
    "slump-test",
    "late-sites",
    "orders",
    "think-time",
];

/// How one side of a comparison is made for each day. With `ahead` it knows how long its own answers take.
fn side(name: &str, make: Make, count: i64, ahead: Option<Pace>) -> impl Fn() -> Box<dyn Dispatcher> {
    move || ahead.and_then(|pace| allowing(name, pace, count)).unwrap_or_else(|| Box::new(Slow(make(), count)))
}

/// Dollars of two dispatchers on the same days: `fconc gym compare`.
pub(super) fn compare(args: &[String], ctl: &KernelCtl<'_>) -> Result<VerbOutput, CliError> {
    let opts = options(args, COMPARE_OPTIONS, &[])?;
    let map = Map::read(&opts)?;
    let count = whole(opts.required("days")?, "--days")?;
    let from = opts.optional("from").map_or(Ok(FIRST_REPORT_SEED), |from| whole(from, "--from"))?;
    if !(2..=MOST_DAYS).contains(&count) {
        return Err(CliError::usage(format!("--days takes 2 to {MOST_DAYS}")));
    }
    let end = from.checked_add(count).ok_or_else(|| CliError::usage("--from plus --days must stay below 2^64"))?;
    let names = [opts.optional("first").unwrap_or("nearest"), opts.optional("second").unwrap_or("rolling")];
    let [first, second] = [dispatcher(names[0])?, dispatcher(names[1])?];
    let thoughts = |option: &str| {
        let what = format!("--{option}");
        within(opts.optional(option), &what, 0, MOST_TOKENS).map(|count| count.unwrap_or(0))
    };
    let thoughts = [thoughts("first-tokens")?, thoughts("second-tokens")?];
    if thoughts != [0, 0] && map.thinking.is_none() {
        return Err(CliError::usage("--first-tokens and --second-tokens cost nothing without --think-time"));
    }
    let allows = [
        yes(opts.optional("first-allows"), "--first-allows")?,
        yes(opts.optional("second-allows"), "--second-allows")?,
    ];
    if allows != [false, false] && map.thinking.is_none() {
        return Err(CliError::usage("--first-allows and --second-allows change nothing without --think-time"));
    }
    if (0..2).any(|who| allows[who] && names[who] == "nearest") {
        return Err(CliError::usage(
            "nearest goes by the clock and plans nothing, so it cannot allow for its thinking",
        ));
    }
    let ahead = allows.map(|allows| map.thinking.filter(|_| allows));
    let first = side(names[0], first, thoughts[0], ahead[0]);
    let second = side(names[1], second, thoughts[1], ahead[1]);
    let seeds = (from..end).map(|seed| map.day(seed));
    let keep = |games: [&Game; 2]| ((earned(games), limits(games)), games.map(Game::thought));
    let played = play_each(seeds, [&first, &second], keep, ctl).map_err(stopped)?;
    let (played, thought): (Vec<_>, Vec<[Thought; 2]>) = played.into_iter().unzip();
    let (days, limits): (Vec<Both>, Vec<_>) = played.into_iter().unzip();
    let result = paired(&days).expect("two days or more, each of ordinary money");
    let reach = reach(&days, &limits).expect("as many limits as days");
    let sum = |line: usize, who: usize| days.iter().map(|(_, m)| m[who].lines()[line].1).sum::<i64>();
    let lines = Money::default().lines();
    let mut output = vec![
        ("scope", Json::str("ToyFixture")),
        ("ground", map.shown()),
        ("first", Json::str(names[0])),
        ("second", Json::str(names[1])),
        ("seeds", Json::Arr(vec![num(from), num(end - 1)])),
        ("seeds_are_for", Json::str(if from < FIRST_REPORT_SEED { "tuning" } else { "reporting" })),
        ("days", num(count)),
        ("mean_first", num(result.first)),
        ("mean_second", num(result.second)),
        ("mean_difference", num(result.difference)),
        ("interval_95", result.interval.map_or(Json::Null, |ends| list(ends, num))),
        ("deviation", num(result.deviation)),
        ("pairing_gain", result.gain.map_or(Json::Null, num)),
        ("mean_ceiling", num(reach.ceiling)),
        ("mean_bad_luck", list(reach.bad_luck, num)),
        ("share_of_the_way", or_null(reach.share)),
        ("second_worse_on", num(days.iter().filter(|(_, m)| m[1].total() < m[0].total()).count())),
        (
            "lines",
            list(0..lines.len(), |line| {
                Json::Arr(vec![Json::str(lines[line].0), num(sum(line, 0)), num(sum(line, 1))])
            }),
        ),
        ("each_day", list(&days, |(seed, m): &Both| Json::Arr(vec![num(seed), num(m[0].total()), num(m[1].total())]))),
        ("rules", rules(&map)),
        ("limitation", map.limitation()),
    ];
    if map.thinking.is_some() {
        let both =
            |of: &dyn Fn(&Thought) -> i64| list([0, 1], |who| num(thought.iter().map(|t| of(&t[who])).sum::<i64>()));
        let thinking = vec![
            ("tokens", list(thoughts, num)),
            ("allows", list(allows, Json::Bool)),
            ("answers", both(&|t| t.answers)),
            ("seconds", both(&|t| t.seconds)),
            ("lapsed", both(&|t| t.lapsed)),
        ];
        output.push(("thinking", Json::obj(thinking)));
    }
    Ok(VerbOutput::GymCompare(JsonDocument(Json::obj(output))))
}

/// What has been revealed so far, and nothing else.
fn seen(seen: Seen<'_>) -> Json {
    let plants = list(seen.plants().iter().enumerate(), |(number, plant)| {
        let mut fields = place(plant.at).to_vec();
        fields.extend([("stopped", Json::Bool(seen.stopped(number))), ("line", list(seen.line(number), num))]);
        Json::obj(fields)
    });
    let trucks = list(seen.trucks(), |truck| {
        let load = truck.load.map_or(Json::Null, |load| {
            Json::obj(vec![
                ("order", num(load.order)),
                ("number", num(load.number)),
                ("volume", num(load.volume)),
                ("batched", or_null(load.batched)),
            ])
        });
        Json::obj(vec![
            ("phase", Json::str(truck.phase.word())),
            ("since", num(truck.since)),
            ("plant", num(truck.plant)),
            ("on_duty", num(truck.on_duty)),
            ("full", Json::Bool(truck.full)),
            ("load", load),
        ])
    });
    let orders = list(seen.orders(), |(number, order)| {
        let mut fields = vec![("order", num(number))];
        fields.extend(place(order.site));
        fields.extend([
            ("volume", num(order.volume)),
            ("start", num(order.start)),
            ("ready", Json::Bool(order.ready)),
            ("called", num(order.called)),
            ("cancelled", Json::Bool(order.cancelled)),
            ("sent", num(order.sent)),
            ("poured", num(order.poured)),
            ("wanted", num(order.wanted())),
            ("pouring", or_null(order.pouring)),
            ("road_m", list(seen.plants(), |plant| num(plant.road(order.site)))),
        ]);
        Json::obj(fields)
    });
    Json::obj(vec![
        ("now", num(seen.now())),
        ("closes", num(seen.closes())),
        ("plants", plants),
        ("trucks", trucks),
        ("orders", orders),
    ])
}

/// One day that somebody else dispatched.
struct Played {
    seed: u64,
    decisions: u64,
    refused: u64,
    /// Whether this session had played the seed before, so that its times were known.
    repeat: bool,
    /// How it ended: none while it is being played.
    result: Option<Vec<(&'static str, Json)>>,
}

/// Runs to the next decision, or to the end of the day. A view tells how long the last answer took, and the trucks that it
/// did not send any more, where thinking takes time.
fn go_on(game: &mut Game, day: &mut Played, seconds: i64, lapsed: &[usize]) -> (&'static str, Json) {
    if game.advance() {
        let mut view = seen(game.seen());
        if let (Json::Obj(fields), true) = (&mut view, game.day().thinking.is_some()) {
            let last = vec![("seconds", num(seconds)), ("lapsed", list(lapsed, num))];
            fields.push(("last_answer".to_owned(), Json::obj(last)));
        }
        return ("seen", view);
    }
    let ended = result(game);
    day.result = Some(ended.clone());
    let mut done = vec![("seed", num(day.seed)), ("decisions", num(day.decisions))];
    done.extend(ended);
    ("done", Json::obj(done))
}

/// Everything that one run of `gym env` has played.
struct Session {
    map: Map,
    game: Option<Game>,
    days: Vec<Played>,
    seeds: BTreeSet<u64>,
    alarm: Alarm,
    /// How many days the alarm has watched.
    watched: u64,
}

impl Session {
    fn new(map: Map) -> Self {
        Self { map, game: None, days: Vec::new(), seeds: BTreeSet::new(), alarm: Alarm::default(), watched: 0 }
    }

    fn answer(&mut self, line: &str) -> (&'static str, Json) {
        match read_request(line) {
            Err(why @ Wrong::TimeDeclared(_)) => {
                ("error", Json::Str(format!("{}: {why}", RefusalCode::CallerDeclaredLatency)))
            }
            Err(why) => ("error", Json::Str(why.to_string())),
            Ok(Request::Reset(seed)) => {
                self.settle();
                let repeat = !self.seeds.insert(seed);
                self.days.push(Played { seed, decisions: 0, refused: 0, repeat, result: None });
                let day = self.days.last_mut().expect("one was just added");
                go_on(self.game.insert(Game::new(self.map.day(seed))), day, 0, &[])
            }
            Ok(Request::Step { thoughts: Some(_), .. }) if self.map.thinking.is_none() => {
                ("error", Json::str("thoughts count only with --think-time, so leave them out"))
            }
            Ok(Request::Step { actions, thoughts }) => match (self.game.as_mut(), self.days.last_mut()) {
                (Some(game), Some(day)) if day.result.is_none() => {
                    let count = tokens(&step(&actions)) + tokens(&thoughts.unwrap_or_default());
                    let before = game.thought().seconds;
                    match game.answer(&actions, self.map.thinking.map_or(0, |pace| pace.seconds(count))) {
                        Err(why) => {
                            day.refused += 1;
                            ("refused", Json::Str(why.to_string()))
                        }
                        Ok(lapsed) => {
                            day.decisions += 1;
                            let seconds = game.thought().seconds - before;
                            go_on(game, day, seconds, &lapsed)
                        }
                    }
                }
                _ => ("error", Json::str("no day is being played; send a reset first")),
            },
        }
    }

    /// Shows the last day to the alarm, unless its times were known from playing it before.
    ///
    /// A day that was given up runs on without orders and counts too. If it did not, whoever gives up the right days
    /// could move the stake.
    fn settle(&mut self) {
        let (Some(mut game), Some(day)) = (self.game.take(), self.days.last()) else { return };
        if day.repeat {
            return;
        }
        loop {
            game.act(&[]).expect("waiting is always allowed");
            if !game.advance() {
                break;
            }
        }
        self.alarm.watch(game.day(), game.log());
        self.watched += 1;
    }

    /// The stake in multiples of what it began with, rounded down.
    fn alarm(&self) -> Json {
        let times = |stake: i128| num(Hundredths(100 * stake / START));
        Json::obj(vec![
            ("days", num(self.watched)),
            ("stake", times(self.alarm.stake())),
            ("highest", times(self.alarm.highest())),
            ("fires_at", num(ALARM_LIMIT / START)),
            ("fired", Json::Bool(self.alarm.fired())),
        ])
    }
}

/// Reads one line of at most [`LONGEST_LINE`] bytes. None at the end of the input.
fn next_line(input: &mut impl BufRead) -> std::io::Result<Option<String>> {
    let mut line = String::new();
    let read = input.by_ref().take(LONGEST_LINE).read_line(&mut line)?;
    if read as u64 == LONGEST_LINE && !line.ends_with('\n') {
        return Err(std::io::Error::other("a request line is longer than 1 MiB"));
    }
    Ok((read > 0).then_some(line))
}

/// Answers requests until the input ends: `fconc gym env`.
pub(super) fn env(args: &[String], input: &mut impl BufRead, output: &mut impl Write) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["ground", "slump-test", "late-sites", "orders", "think-time"], &[])?;
    let mut session = Session::new(Map::read(&opts)?);
    let broken = |error: std::io::Error| CliError {
        exit: 5,
        code: None,
        also: Vec::new(),
        what: format!("The pipe broke: {error}"),
    };
    while let Some(line) = next_line(input).map_err(broken)? {
        if line.trim().is_empty() {
            continue;
        }
        let reply = session.answer(&line);
        writeln!(output, "{}", Json::obj(vec![reply]).encode()).and_then(|()| output.flush()).map_err(broken)?;
    }
    session.settle();
    let (alarm, ground, limitation) = (session.alarm(), session.map.shown(), session.map.limitation());
    let (rules, thinking) = (rules(&session.map), session.map.thinking);
    let played = list(session.days, |day| {
        let mut fields = vec![
            ("seed", num(day.seed)),
            ("finished", Json::Bool(day.result.is_some())),
            ("decisions", num(day.decisions)),
            ("refused", num(day.refused)),
            ("repeat", Json::Bool(day.repeat)),
        ];
        fields.extend(day.result.unwrap_or_else(|| {
            let mut nothing = ["money", "ceiling", "bad_luck"].map(|key| (key, Json::Null)).to_vec();
            nothing.extend(thinking.map(|_| ("thinking", Json::Null)));
            nothing
        }));
        Json::obj(fields)
    });
    Ok(VerbOutput::GymEnv(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ToyFixture")),
        ("ground", ground),
        ("days", played),
        ("alarm", alarm),
        ("rules", rules),
        ("limitation", limitation),
    ]))))
}
