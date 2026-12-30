//! When to run a cement plant's mills by the hour's price of electricity (plan §44.54, BD-141).
//!
//! `fconc mill hours` finds the cheapest hours for the mill, silo and prices of a file. `fconc mill year` runs a mill
//! on two years of California's prices, four ways. `tools/twin/power_table.py` builds the prices, which are compiled
//! in, and works out the answers of `mill year` with `crates/fconc-world/reference/mill_hours.py`;
//! `tests/mill_hours.rs` holds both commands to that program.

use super::gym::{num, or_null, within};
use super::plants::{field, items, text};
use super::pour::decimal;
use super::{CliError, options, scenario as s};
use fconc_core::gaterec::json::Json;
use fconc_core::kernel::{KernelCtl, Stopped};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use fconc_world::mill_hours::{BACK, Case, LIKE, LOOK, Mill, OUT, Tally, Way, Year, half_up, plan, price_at};
use fconc_world::mill_hours::{standing, tally, until_full, year as played};

const TABLE: &str = include_str!("../../../../archive/twin/power.json");
const VALUED: [&str; 7] =
    ["area", "busy-percent", "silo-days", "mill-kw", "start-usd", "stops-apart-hours", "stop-hours"];
/// How often each way is played, each time with other breakdowns.
const PLAYS: u64 = 5;
const MOST_HOURS: usize = 168;
/// Thousandths of a cent in a dollar.
const USD: i64 = 100_000;
const WAYS: [(&str, Way); 4] =
    [("until_full", Way::Full), ("timetable", Way::Timetable), ("planned", Way::Ahead), ("all_known", Way::Told)];
const HOURS_LIMITATION: &str = "The cheapest hours for the numbers in your file, if they come true. A charge for the highest load of the month is not in it: if your bill has one, the plan may raise it by running several mills at once, so count that yourself. Prices must hold everything that changes by the hour; what is the same in every hour changes nothing. The mill runs or stands for whole hours and always makes the same amount with the same power. A raw mill that dries with the kiln's gas cannot run while the kiln stands, and a mill that has stood may need time before its product is right again: put hours in which it must stand into the file, and put the rest into what a start costs. Nothing is sent to a mill.";
const YEAR_LIMITATION: &str = "A mill that nobody has, on prices that were really made. The prices are California's wholesale prices of energy, the day before. A plant pays more than that: charges for the wires, taxes, and often one for the highest load of the month, and most plants do not buy at these prices at all. So the dollars per MWh are not a bill, and the saving is a smaller part of a whole bill than it is of these prices. Other years and other states have other prices; these two areas have much solar power at noon. Breakdowns come at random with the numbers you give; the usual ones are assumed. What is drawn from the silo is the same in every hour. No plant has been held against it.";

/// A number of the file as whole units of its last place: at most `places` decimals.
pub(super) fn amount(value: &Json, key: &str, places: u32, low: i64, high: i64) -> Result<i64, CliError> {
    let unit = 10_i64.pow(places);
    let found = s::rational(s::required(value, key)?, key)?;
    let scaled = found.num().checked_mul(i128::from(unit)).filter(|scaled| scaled % found.den() == 0);
    let scaled = scaled.and_then(|scaled| i64::try_from(scaled / found.den()).ok());
    scaled.filter(|scaled| (low * unit..=high * unit).contains(scaled)).ok_or_else(|| {
        let kind =
            if places == 0 { "a whole number".into() } else { format!("a number with at most {places} decimals") };
        CliError::usage(format!("{key} takes {kind} from {low} to {high}"))
    })
}

fn yes_or_no(value: &Json, key: &str) -> Result<bool, CliError> {
    match value {
        Json::Bool(found) => Ok(*found),
        _ => Err(CliError::usage(format!("{key} is true or false"))),
    }
}

/// A field that may be left out or null.
pub(super) fn given<'a>(value: &'a Json, key: &str) -> Option<&'a Json> {
    value.get(key).filter(|value| **value != Json::Null)
}

/// The mill, its silo and its hours as the file gives them. Tons are in tenths, prices in cents.
struct Supplied {
    mill: Mill,
    names: Vec<String>,
    prices: Vec<i64>,
    drawn: Vec<i64>,
    barred: Vec<bool>,
}

impl Supplied {
    fn read(file: &Json) -> Result<Self, CliError> {
        s::object(file, "file", &["schema", "mill", "silo", "hours"])?;
        if s::text(s::required(file, "schema")?, "schema")? != "fconc.mill.hours.v1" {
            return Err(CliError::usage("schema must be fconc.mill.hours.v1"));
        }
        let (mill, silo) = (s::required(file, "mill")?, s::required(file, "silo")?);
        s::object(mill, "mill", &["tons_per_hour", "power_kw", "start_usd", "runs_now"])?;
        s::object(silo, "silo", &["holds_tons", "in_it_tons", "keep_tons"])?;
        let start = given(mill, "start_usd").map_or(Ok(0), |_| amount(mill, "start_usd", 0, 0, 100_000))?;
        let high = amount(silo, "holds_tons", 1, 1, 1_000_000)?;
        let mill = Mill {
            rate: amount(mill, "tons_per_hour", 1, 1, 5000)?,
            kw: amount(mill, "power_kw", 0, 1, 100_000)?,
            level: amount(silo, "in_it_tons", 1, 0, 1_000_000)?,
            low: amount(silo, "keep_tons", 1, 0, 1_000_000)?,
            high,
            on: yes_or_no(s::required(mill, "runs_now")?, "runs_now")?,
            start: start * USD,
        };
        if mill.level > high || mill.low > high {
            return Err(CliError::usage("in_it_tons and keep_tons must not be more than holds_tons"));
        }
        let rows = s::array(s::required(file, "hours")?, "hours")?;
        if rows.is_empty() || rows.len() > MOST_HOURS {
            return Err(CliError::usage(format!("hours takes 1 to {MOST_HOURS} rows, not {}", rows.len())));
        }
        let mut supplied =
            Supplied { mill, names: Vec::new(), prices: Vec::new(), drawn: Vec::new(), barred: Vec::new() };
        for row in rows {
            s::object(row, "hours[]", &["starts", "price_usd_per_mwh", "drawn_tons", "must_stand"])?;
            supplied.names.push(s::text(s::required(row, "starts")?, "starts")?.to_owned());
            supplied.prices.push(amount(row, "price_usd_per_mwh", 2, -100_000, 100_000)?);
            supplied.drawn.push(amount(row, "drawn_tons", 1, 0, 100_000)?);
            supplied.barred.push(given(row, "must_stand").map_or(Ok(false), |value| yes_or_no(value, "must_stand"))?);
        }
        Ok(supplied)
    }

    /// What one way of running comes to.
    fn told(&self, tally: &Tally) -> Json {
        let below = tally.levels.iter().filter(|&&level| level < self.mill.low).count();
        let started = i128::from(tally.starts) * i128::from(self.mill.start);
        Json::obj(vec![
            ("run_hours", num(tally.ran)),
            ("starts", num(tally.starts)),
            ("energy_usd", decimal(small(half_up(tally.power, 1000)), 2)),
            ("total_usd", decimal(small(half_up(tally.power + started, 1000)), 2)),
            ("ends_with_tons", decimal(self.ends_with(tally), 1)),
            ("least_tons", decimal(tally.levels.iter().copied().min().unwrap_or(self.mill.level), 1)),
            ("hours_below_keep", num(below)),
        ])
    }

    fn ends_with(&self, tally: &Tally) -> i64 {
        tally.levels.last().copied().unwrap_or(self.mill.level)
    }
}

fn small(n: i128) -> i64 {
    i64::try_from(n).expect("the limits on the input keep every sum small")
}

/// `fconc mill hours`: when to run a mill of one's own.
pub(super) fn hours(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = s::load(args)?;
    let own = Supplied::read(&source.value)?;
    let Supplied { mill, names, prices, drawn, barred } = &own;
    let count = i64::try_from(prices.len()).expect("a short list");
    let needed = half_up(100 * i128::from(drawn.iter().sum::<i64>()), i128::from(mill.rate * count));
    let share = small(needed.min(100));
    let worth = price_at(prices, share);
    let best = plan(mill, prices, drawn, barred, share);
    let mine = tally(mill, prices, drawn, &best.run);
    let other = tally(mill, prices, drawn, &until_full(mill, drawn, barred));
    let cheaper = other.power - mine.power + i128::from(other.starts - mine.starts) * i128::from(mill.start);
    let fuller = i128::from(own.ends_with(&other) - own.ends_with(&mine));
    let rate = i128::from(mill.rate);
    let saves = half_up(cheaper * rate - fuller * i128::from(worth) * i128::from(mill.kw), 1000 * rate);
    let rows =
        names.iter().zip(prices).zip(best.run.iter().zip(&mine.levels)).map(|((name, &price), (&run, &level))| {
            Json::obj(vec![
                ("starts", Json::str(name)),
                ("price_usd_per_mwh", decimal(price, 2)),
                ("run", Json::Bool(run)),
                ("tons_after", decimal(level, 1)),
            ])
        });
    Ok(VerbOutput::MillHours(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(source.digest.to_hex())),
        ("busy_percent", num(share)),
        ("left_counts_at_usd_per_mwh", decimal(worth, 2)),
        ("plan", own.told(&mine)),
        ("until_full", own.told(&other)),
        ("saves_usd", decimal(small(saves), 2)),
        ("runs_empty_at", or_null(mine.levels.iter().position(|&level| level < 0).map(|hour| &names[hour]))),
        ("hours", Json::Arr(rows.collect())),
        ("limitation", Json::str(HOURS_LIMITATION)),
    ]))))
}

/// The prices of an area, the hour of the day of each, and where the told days begin.
fn prices_of(table: &Json, area: &str) -> (Vec<i64>, Vec<u8>, usize) {
    let from = text(field(field(table, "sources"), "told_from"));
    let (mut prices, mut clock, mut begin) = (Vec::new(), Vec::new(), 0);
    for row in items(field(table, "days")) {
        let [place, day, told] = items(row) else { panic!("a day has an area, a date and its prices") };
        if text(place) != area {
            continue;
        }
        if text(day) == from {
            begin = prices.len();
        }
        for (hour, price) in (0_u8..).zip(text(told).split(' ')) {
            prices.push(price.parse().expect("a price is in whole cents"));
            clock.push(hour);
        }
    }
    (prices, clock, begin)
}

/// A way's plays: hundred-thousandths of a cent, with the silo's change at the mean price, and hundredths of an hour
/// of the mill's work that were delivered.
fn sums(plays: &[Year], case: &Case, mean: i64) -> (i128, i128) {
    let half = case.share * 24 * case.days / 2;
    let of = |play: &Year| {
        let refill = i128::from(half - play.level) * i128::from(case.kw) * i128::from(mean);
        (play.spent * 100 + refill, i128::from(case.share * play.hours - play.short))
    };
    plays.iter().map(of).fold((0, 0), |all, one| (all.0 + one.0, all.1 + one.1))
}

/// What `mill year` says about one mill.
fn told(table: &Json, opts: &super::Options, ctl: &KernelCtl<'_>) -> Result<Json, CliError> {
    let area = opts.optional("area").unwrap_or("south");
    if !["south", "north"].contains(&area) {
        return Err(CliError::usage("--area is one of south, north"));
    }
    let of = |name: &'static str, low: i64, high: i64, usual: i64| {
        within(opts.optional(name), &format!("--{name}"), low, high).map(|found| found.unwrap_or(usual))
    };
    let start_usd = of("start-usd", 0, 100_000, 200)?;
    let case = Case {
        share: of("busy-percent", 20, 95, 75)?,
        days: of("silo-days", 1, 14, 3)?,
        kw: of("mill-kw", 100, 50_000, 6000)?,
        start: start_usd * USD,
        gap: of("stops-apart-hours", 10, 10_000, 100)?,
        repair: of("stop-hours", 1, 72, 6)?,
    };
    let (prices, clock, begin) = prices_of(table, area);
    let after = &prices[begin..];
    let hours = i64::try_from(after.len()).expect("two years");
    let mean = small(half_up(i128::from(after.iter().sum::<i64>()), i128::from(hours)));
    let plays = i64::try_from(PLAYS).expect("a few");
    let (span, kw) = (i128::from(hours * plays), i128::from(case.kw));
    let mut first = None;
    let mut rows = Vec::new();
    for (name, way) in WAYS {
        let years = (0..PLAYS).map(|seed| played(&prices, &clock, begin, way, &case, seed, ctl));
        let years = years.collect::<Result<Vec<Year>, Stopped>>()?;
        let (spent, drawn) = sums(&years, &case, mean);
        let (full, full_drawn) = *first.get_or_insert((spent, drawn));
        let against = half_up(1000 * (spent * full_drawn - full * drawn), full * drawn);
        let starts = years.iter().map(|play| i128::from(play.starts)).sum::<i128>();
        let short = years.iter().map(|play| i128::from(play.short)).sum::<i128>();
        rows.push(Json::obj(vec![
            ("way", Json::str(name)),
            ("usd_per_mwh", decimal(small(half_up(spent, drawn * kw)), 2)),
            ("against_until_full_percent", decimal(small(against), 1)),
            ("usd_a_year", num(half_up(spent * 8760, 10_000_000 * span))),
            ("starts_a_year", num(half_up(starts * 8760, span))),
            ("not_delivered_percent", decimal(small(half_up(10_000 * short, i128::from(case.share) * span)), 2)),
        ]));
    }
    let stands = standing(&prices[..begin], &clock[..begin], case.share);
    let stands = (0..24).zip(stands).filter(|(_, stands)| *stands).map(|(hour, _): (i64, bool)| num(hour));
    Ok(Json::obj(vec![
        ("area", Json::str(area)),
        ("busy_percent", num(case.share)),
        ("silo_days", num(case.days)),
        ("mill_kw", num(case.kw)),
        ("start_usd", num(start_usd)),
        ("stops_apart_hours", num(case.gap)),
        ("stop_hours", num(case.repair)),
        ("hours", num(hours)),
        ("plays", num(plays)),
        ("mean_price_usd_per_mwh", decimal(mean, 2)),
        ("timetable_stands", Json::Arr(stands.collect())),
        ("ways", Json::Arr(rows)),
    ]))
}

/// `fconc mill year`: what running a mill by the prices would have saved.
pub(super) fn year(args: &[String], ctl: &KernelCtl<'_>) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let told = told(&table, &opts, ctl)?;
    let given = |key: &'static str| (key, field(&table, key).clone());
    Ok(VerbOutput::MillYear(JsonDocument(Json::obj(vec![
        ("scope", Json::str("MillOnPastPrices")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("areas"),
        (
            "plans",
            Json::obj(vec![
                ("made_at_hour", num(OUT)),
                ("look_hours", num(LOOK)),
                ("unknown_days_like_the_past", num(LIKE)),
                ("keep_back_percent", num(BACK)),
            ]),
        ),
        ("told", told),
        given("by_year"),
        ("limitation", Json::str(YEAR_LIMITATION)),
    ]))))
}
