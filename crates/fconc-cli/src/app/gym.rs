//! The dispatch day of `fconc-world` on the command line (plan §44.10, BD-099).
//!
//! `gym play` plays one day with a built-in dispatcher and shows all of it. `gym compare` sets two dispatchers against
//! each other on the same days. `gym env` lets any program be the dispatcher: one JSON request a line on stdin, one
//! JSON reply a line on stdout, and the usual envelope last. Whole numbers are decimal strings, both ways.

use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_core::units::parse_exact_integer;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use fconc_world::compare::{Both, days as play_days, paired};
use fconc_world::day::{BATCH, CAPACITY, DISPOSE, Day, LIMIT, MAX_GAP, POUR, Point, WASH, YARD};
use fconc_world::play::{Action, Event, Game, Seen};
use fconc_world::policy::{Dispatcher, Nearest, Rolling, play as play_day};
use fconc_world::score::{
    COLD_JOINT, CREW_HOUR, DUMPING, MATERIAL, Money, OVERTIME_HOUR, PRICE, SHIFT, SHORT, TRUCK_HOUR, score,
};
use std::io::{BufRead, Read, Write};

/// Seeds below this one are for tuning a dispatcher; a reported comparison uses the others (plan §44.10).
const FIRST_REPORT_SEED: u64 = 10_000;
/// The most days that one comparison plays.
const MOST_DAYS: u64 = 5_000;
/// The longest request line, in bytes.
const LONGEST_LINE: u64 = 1 << 20;
const LIMITATION: &str = "A toy: the costs are assumptions and no number is evidence about a real plant. Seeds are public, so anyone can look a day up with gym play before dispatching it; a result shows what a dispatcher did, not what it could do without knowing the day.";

type Make = fn() -> Box<dyn Dispatcher>;

fn nearest() -> Box<dyn Dispatcher> {
    Box::new(Nearest)
}

fn rolling() -> Box<dyn Dispatcher> {
    Box::new(Rolling::default())
}

fn dispatcher(name: &str) -> Result<Make, CliError> {
    match name {
        "nearest" => Ok(nearest),
        "rolling" => Ok(rolling),
        _ => Err(CliError::usage(format!("There is no dispatcher {name:?}; this build has nearest and rolling"))),
    }
}

fn whole(source: &str, what: &str) -> Result<u64, CliError> {
    let value = parse_exact_integer(source)
        .map_err(|error| CliError::domain(error.refusal_code(), format!("{what}: {error}")))?;
    u64::try_from(value).map_err(|_| CliError::usage(format!("{what} must be 0 or more and below 2^64")))
}

fn num(value: impl ToString) -> Json {
    Json::Str(value.to_string())
}

fn or_null(value: Option<impl ToString>) -> Json {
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

/// What every day has in common, in the units of the answers.
fn rules() -> Json {
    Json::obj(vec![
        ("units", Json::str("seconds since midnight, metres, half cubic yards, cents")),
        ("truck_holds", num(CAPACITY)),
        ("mean_batch_s", num(BATCH)),
        ("mean_yard_s", num(YARD)),
        ("mean_pour_s", num(POUR)),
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
    ])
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
    let opts = options(args, &["seed", "dispatcher"], &[])?;
    let seed = whole(opts.required("seed")?, "--seed")?;
    let name = opts.optional("dispatcher").unwrap_or("rolling");
    let game = play_day(Day::new(seed), dispatcher(name)?().as_mut())
        .expect("a built-in dispatcher gives only actions that the rules allow");
    let day = game.day();
    let orders = list(&day.orders, |order| {
        let mut fields = place(order.site).to_vec();
        fields.extend([
            ("volume", num(order.volume)),
            ("start", num(order.start)),
            ("called", num(order.called)),
            ("cancelled", or_null(order.cancelled)),
            ("road_m", list(&day.plants, |plant| num(plant.road(order.site)))),
        ]);
        Json::obj(fields)
    });
    let output = vec![
        ("scope", Json::str("ToyFixture")),
        ("seed", num(seed)),
        ("dispatcher", Json::str(name)),
        ("rules", rules()),
        ("opens", num(day.opens)),
        ("closes", num(day.closes)),
        ("plants", list(&day.plants, |plant| Json::obj(place(*plant).to_vec()))),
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
        ("money", money(&score(day, game.log()))),
        ("limitation", Json::str(LIMITATION)),
    ];
    Ok(VerbOutput::GymPlay(JsonDocument(Json::obj(output))))
}

/// Dollars of two dispatchers on the same days: `fconc gym compare`.
pub(super) fn compare(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["days", "from", "first", "second"], &[])?;
    let count = whole(opts.required("days")?, "--days")?;
    let from = opts.optional("from").map_or(Ok(FIRST_REPORT_SEED), |from| whole(from, "--from"))?;
    if !(2..=MOST_DAYS).contains(&count) {
        return Err(CliError::usage(format!("--days takes 2 to {MOST_DAYS}")));
    }
    let end = from.checked_add(count).ok_or_else(|| CliError::usage("--from plus --days must stay below 2^64"))?;
    let names = [opts.optional("first").unwrap_or("nearest"), opts.optional("second").unwrap_or("rolling")];
    let [first, second] = [dispatcher(names[0])?, dispatcher(names[1])?];
    let days =
        play_days(from..end, [&first, &second]).expect("a built-in dispatcher gives only actions that the rules allow");
    let result = paired(&days).expect("two days or more");
    let cents = |value: f64| Json::Str(format!("{value:.2}"));
    let sum = |line: usize, who: usize| days.iter().map(|(_, m)| m[who].lines()[line].1).sum::<i64>();
    let lines = Money::default().lines();
    let output = vec![
        ("scope", Json::str("ToyFixture")),
        ("first", Json::str(names[0])),
        ("second", Json::str(names[1])),
        ("seeds", Json::Arr(vec![num(from), num(end - 1)])),
        ("seeds_are_for", Json::str(if from < FIRST_REPORT_SEED { "tuning" } else { "reporting" })),
        ("days", num(count)),
        ("mean_first", cents(result.first)),
        ("mean_second", cents(result.second)),
        ("mean_difference", cents(result.difference)),
        ("interval_95", result.interval().map_or(Json::Null, |(low, high)| Json::Arr(vec![cents(low), cents(high)]))),
        ("deviation", cents(result.deviation)),
        ("pairing_gain", result.gain.map_or(Json::Null, cents)),
        ("second_worse_on", num(days.iter().filter(|(_, m)| m[1].total() < m[0].total()).count())),
        (
            "lines",
            list(0..lines.len(), |line| {
                Json::Arr(vec![Json::str(lines[line].0), num(sum(line, 0)), num(sum(line, 1))])
            }),
        ),
        ("each_day", list(&days, |(seed, m): &Both| Json::Arr(vec![num(seed), num(m[0].total()), num(m[1].total())]))),
        ("rules", rules()),
        ("limitation", Json::str(LIMITATION)),
    ];
    Ok(VerbOutput::GymCompare(JsonDocument(Json::obj(output))))
}

/// What has been revealed so far, and nothing else.
fn seen(seen: Seen<'_>) -> Json {
    let plants = list(seen.plants().iter().enumerate(), |(number, plant)| {
        let mut fields = place(*plant).to_vec();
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
            ("called", num(order.called)),
            ("cancelled", Json::Bool(order.cancelled)),
            ("sent", num(order.sent)),
            ("poured", num(order.poured)),
            ("wanted", num(order.wanted())),
            ("pouring", or_null(order.pouring)),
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

enum Request {
    Reset(u64),
    Step(Vec<Action>),
}

/// The one key of an object and its value.
fn only<'a>(value: &'a Json, what: &str) -> Result<(&'a str, &'a Json), String> {
    match value {
        Json::Obj(pairs) if pairs.len() == 1 => Ok((&pairs[0].0, &pairs[0].1)),
        _ => Err(format!("{what} is an object with one key")),
    }
}

fn number(value: &Json, key: &str) -> Result<usize, String> {
    let Some(Json::Str(text)) = value.get(key) else { return Err(format!("{key} is missing or not a string")) };
    parse_exact_integer(text)
        .ok()
        .and_then(|number| usize::try_from(number).ok())
        .ok_or_else(|| format!("{key} is not a whole number from 0"))
}

fn action(value: &Json) -> Result<Action, String> {
    let (kind, fields) = only(value, "an action")?;
    let other = match kind {
        "load" => "order",
        "return" => "plant",
        _ => return Err(format!("there is no action {kind:?}; use load or return")),
    };
    if fields.keys().len() != 2 {
        return Err(format!("{kind} takes truck and {other}"));
    }
    let (truck, other) = (number(fields, "truck")?, number(fields, other)?);
    Ok(if kind == "load" { Action::Load { truck, order: other } } else { Action::Return { truck, plant: other } })
}

fn request(line: &str) -> Result<Request, String> {
    let value = Json::parse(line).map_err(|error| format!("not one JSON value: {error}"))?;
    match only(&value, "a request")? {
        ("reset", Json::Str(seed)) => parse_exact_integer(seed)
            .ok()
            .and_then(|seed| u64::try_from(seed).ok())
            .map(Request::Reset)
            .ok_or_else(|| "reset takes a seed from 0 to 2^64 - 1".to_owned()),
        ("step", Json::Arr(actions)) => actions.iter().map(action).collect::<Result<_, _>>().map(Request::Step),
        _ => Err("a request is {\"reset\":\"SEED\"} or {\"step\":[ACTION, ...]}".to_owned()),
    }
}

/// One day that somebody else dispatched.
struct Played {
    seed: u64,
    decisions: u64,
    refused: u64,
    money: Option<Money>,
}

/// Runs to the next decision, or to the end of the day.
fn go_on(game: &mut Game, day: &mut Played) -> (&'static str, Json) {
    if game.advance() {
        return ("seen", seen(game.seen()));
    }
    let earned = score(game.day(), game.log());
    day.money = Some(earned);
    ("done", Json::obj(vec![("seed", num(day.seed)), ("decisions", num(day.decisions)), ("money", money(&earned))]))
}

fn answer(line: &str, game: &mut Option<Game>, days: &mut Vec<Played>) -> (&'static str, Json) {
    match request(line) {
        Err(why) => ("error", Json::Str(why)),
        Ok(Request::Reset(seed)) => {
            days.push(Played { seed, decisions: 0, refused: 0, money: None });
            let day = days.last_mut().expect("one was just added");
            go_on(game.insert(Game::new(Day::new(seed))), day)
        }
        Ok(Request::Step(actions)) => match (game.as_mut(), days.last_mut()) {
            (Some(game), Some(day)) if day.money.is_none() => {
                if let Err(why) = game.act(&actions) {
                    day.refused += 1;
                    return ("refused", Json::Str(why.to_string()));
                }
                day.decisions += 1;
                go_on(game, day)
            }
            _ => ("error", Json::str("no day is being played; send a reset first")),
        },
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
    options(args, &[], &[])?;
    let broken = |error: std::io::Error| CliError { exit: 5, code: None, what: format!("The pipe broke: {error}") };
    let (mut game, mut days) = (None, Vec::new());
    while let Some(line) = next_line(input).map_err(broken)? {
        if line.trim().is_empty() {
            continue;
        }
        let reply = answer(&line, &mut game, &mut days);
        writeln!(output, "{}", Json::obj(vec![reply]).encode()).and_then(|()| output.flush()).map_err(broken)?;
    }
    let played = list(&days, |day| {
        Json::obj(vec![
            ("seed", num(day.seed)),
            ("finished", Json::Bool(day.money.is_some())),
            ("decisions", num(day.decisions)),
            ("refused", num(day.refused)),
            ("money", day.money.as_ref().map_or(Json::Null, money)),
        ])
    });
    Ok(VerbOutput::GymEnv(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ToyFixture")),
        ("days", played),
        ("rules", rules()),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
