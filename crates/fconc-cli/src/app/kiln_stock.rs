//! Whether a cement plant's stock lasts, from today on (plan §44.57, BD-144).
//!
//! `fconc kiln stock` plays the next 365 days of a plant that a file describes: what is in its stores today, whether its
//! kilns run, when their overhauls are planned, and the clinker that has been bought. `fconc_world::kiln_stock` does the days.
//! What is real in them is the table of `fconc kiln year`. `tests/kiln_stock.rs` holds the command to
//! `crates/fconc-world/reference/kiln_stock.py`.

use super::gym::num;
use super::kiln_year::{TABLE, misses, place, plants, record, sales, tons, whole};
use super::mill::{amount, given};
use super::plants::{field, items};
use super::pour::decimal;
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::kernel::{KernelCtl, Stopped};
use fconc_wire::billing::{civil, named, written};
use fconc_world::draws::{Stream, between, draw};
use fconc_world::kiln_stock::{Course, Now, Play, Today};
use fconc_world::kiln_year::{Plant, minutes, scaled};

const SCHEMA: &str = "fconc.kiln.stock.v1";
/// How often the days ahead are played.
const PLAYS: u64 = 1000;
/// How many days are played, today being the first.
const DAYS: usize = 365;
/// Days from one start of the overhaul to the next.
const WEEK: usize = 7;
/// The most deliveries of bought clinker in a file.
const DELIVERIES: usize = 60;
/// The most kilns that a file may have.
const KILNS: usize = 5;
const LIMITATION: &str = "The 365 days from today on for the plant in your file, played 1,000 times from the stock that you gave. Two things in them are real. The kiln stops as one old kiln in New York did from 2003 to 2008, and your plan of sales misses as all plants of a region together missed the same months of the year before. One plant misses by more: one_plant plays the same with what the kilns of single plants made against their region, which has their own stops in it and so is more than their sales missed by. Expect something between the two. So plays_short is how often the stock ran out in these plays, and not the chance that yours will. There is one cement, several kilns stop each for itself, which no record here shows, sales are the same on all days of a month, the mills never fail, bought clinker comes on its day and grinds like your own, and the plan stays as it is whatever happens. short_tons is cement that your own stock could not give; whether that sale is lost, late or met with bought cement is not told. A late overhaul hands on less stock to the time after these days, see left_tons; for a week that is good every year ask kiln year. It is no forecast, and no plant has been held against it.";

/// A number of days, as the calendar's functions take it.
fn count(days: usize) -> i64 {
    i64::try_from(days).expect("a few hundred days")
}

/// A day of the calendar, counted from 1970.
fn day(value: &Json, key: &str) -> Result<i64, CliError> {
    let iso = s::text(value, key)?;
    named(iso).filter(|&day| (2000..2100).contains(&civil(day).0)).ok_or_else(|| {
        CliError::usage(format!("{key} takes a day from 2000-01-01 to 2099-12-31, such as 2027-02-08, not {iso:?}"))
    })
}

/// The plant of the file, its luck, and what it plans.
struct Own {
    today: Today,
    /// Today, counted from 1970.
    first: i64,
    plays: Vec<Play>,
    /// The same with sales that also miss as the output of one plant missed its region's.
    alone: Vec<Play>,
    runs: i64,
    /// The first day of each kiln's overhaul, today being 0.
    overhaul: Vec<Option<i64>>,
    /// Grams of clinker that could be bought as well, for one day that is still to be chosen.
    offered: Option<i64>,
    region: Json,
}

/// For each day played: whether it lies in the next year of the calendar, its month from 0, and the month's days.
fn calendar(first: i64) -> Vec<(usize, usize, i64)> {
    let of = |day: i64| {
        let (year, month, of_month) = civil(day);
        let begins = day - of_month + 1;
        let next = begins + 31;
        let days = next - civil(next).2 + 1 - begins;
        (usize::from(year > civil(first).0), usize::try_from(month - 1).expect("a month"), days)
    };
    (first..first + count(DAYS)).map(of).collect()
}

/// The plays: each kiln with its rate from what it does now on, and the misses of a region's year with those of its next
/// one. `more` are two years in a row by which a plant missed what its region did.
fn plays(
    first: i64,
    kilns: &[(i64, Now)],
    stops: &[(i64, i64)],
    months: &[i64; 12],
    table: &Json,
    more: &[[i64; 2]],
) -> Vec<Play> {
    let follows = |two: &&[Json]| {
        let (before, after) = (items(&two[0]), items(&two[1]));
        before[0] == after[0] && whole(&before[1]) + 1 == whole(&after[1])
    };
    let rows = items(field(table, "sales"));
    let years: Vec<[[i64; 12]; 2]> =
        rows.windows(2).filter(follows).map(|two| [misses(&two[0]), misses(&two[1])]).collect();
    let days = calendar(first);
    let one_of = |seed: u64, which: u64, length: usize| {
        usize::try_from(between(draw(seed, Stream::Size, which, 0), 0, count(length) - 1)).expect("a place in the list")
    };
    let play = |seed: u64| {
        let made = (0..).zip(kilns).map(|(kiln, &(rate, now))| {
            let minute = between(draw(seed, Stream::Stops, kiln, 0), 0, now.minutes(stops) - 1);
            let ran = minutes(&now.rest_of(stops, minute), 0, DAYS);
            ran.into_iter().map(|ran| rate * ran / 1440).collect()
        });
        let (miss, more) = (&years[one_of(seed, 0, years.len())], &more[one_of(seed, 1, more.len())]);
        let want = |&(next, month, days): &(usize, usize, i64)| {
            months[month] * miss[next][month] * more[next] / (1_000_000 * days)
        };
        Play { made: made.collect(), wants: days.iter().map(want).collect() }
    };
    (0..PLAYS).map(play).collect()
}

/// The kilns of the file: grams of clinker on a day without a stop, and what each does now.
fn kilns(kiln: &Json) -> Result<Vec<(i64, Now)>, CliError> {
    s::object(kiln, "kiln", &["tons_per_day", "tons_per_day_each", "runs_percent", "now", "now_each"])?;
    let now = |value: &Json| match value {
        Json::Null => Ok(Now::Unknown),
        value => match s::text(value, "now")? {
            "runs" => Ok(Now::Runs),
            "stands" => Ok(Now::Stands),
            _ => Err(CliError::usage("now takes runs or stands; leave it out if you do not know")),
        },
    };
    let (each, does) = (given(kiln, "tons_per_day_each"), given(kiln, "now_each"));
    let Some(each) = each else {
        if does.is_some() {
            return Err(CliError::usage("now_each goes with tons_per_day_each"));
        }
        let rate = amount(kiln, "tons_per_day", 1, 1, 20_000)? * 100_000;
        return Ok(vec![(rate, now(given(kiln, "now").unwrap_or(&Json::Null))?)]);
    };
    if given(kiln, "tons_per_day").is_some() || given(kiln, "now").is_some() {
        return Err(CliError::usage("kiln takes either tons_per_day with now or tons_per_day_each with now_each"));
    }
    let each = s::array(each, "tons_per_day_each")?;
    if !(2..=KILNS).contains(&each.len()) {
        return Err(CliError::usage(format!("tons_per_day_each takes 2 to {KILNS} kilns, not {}", each.len())));
    }
    let does = does.map(|does| s::array(does, "now_each")).transpose()?;
    if does.is_some_and(|does| does.len() != each.len()) {
        return Err(CliError::usage("now_each takes runs, stands or null for each kiln in tons_per_day_each"));
    }
    let one = |(kiln, rate): (usize, &Json)| {
        let rate = Json::obj(vec![("tons_per_day_each", rate.clone())]);
        let rate = amount(&rate, "tons_per_day_each", 1, 1, 20_000)? * 100_000;
        Ok((rate, now(does.map_or(&Json::Null, |does| &does[kiln]))?))
    };
    each.iter().enumerate().map(one).collect()
}

/// The first day of each kiln's overhaul, today being 0, and its days.
fn overhaul(file: &Json, first: i64, kilns: usize) -> Result<(Vec<Option<i64>>, i64), CliError> {
    let Some(value) = given(file, "overhaul") else { return Ok((vec![None; kilns], 0)) };
    s::object(value, "overhaul", &["days", "starts", "starts_each"])?;
    let days = amount(value, "days", 0, 1, 120)?;
    let start = |value: &Json| {
        let start = day(value, "starts")? - first;
        if start <= -days || start >= count(DAYS) {
            return Err(CliError::usage(
                "starts takes one of the 365 days from today on, or an earlier day if the overhaul still goes on",
            ));
        }
        Ok(start)
    };
    let Some(each) = given(value, "starts_each") else {
        if kilns > 1 {
            return Err(CliError::usage("overhaul takes starts_each with several kilns: a day or null for each"));
        }
        return Ok((vec![Some(start(s::required(value, "starts")?)?)], days));
    };
    let each = s::array(each, "starts_each")?;
    if kilns == 1 || each.len() != kilns || given(value, "starts").is_some() {
        return Err(CliError::usage("starts_each takes a day or null for each kiln in tons_per_day_each"));
    }
    let one = |value: &Json| if matches!(value, Json::Null) { Ok(None) } else { start(value).map(Some) };
    let starts = each.iter().map(one).collect::<Result<Vec<Option<i64>>, CliError>>()?;
    if starts.iter().all(Option::is_none) {
        return Err(CliError::usage("starts_each has no day; leave overhaul out if none is planned"));
    }
    Ok((starts, days))
}

/// The tons that a store holds and has.
fn store(file: &Json, key: &str) -> Result<(i64, i64), CliError> {
    let value = s::required(file, key)?;
    s::object(value, key, &["holds_tons", "has_tons"])?;
    let (holds, has) = (amount(value, "holds_tons", 0, 1, 5_000_000)?, amount(value, "has_tons", 0, 0, 5_000_000)?);
    if has > holds {
        return Err(CliError::usage(format!("{key}: has_tons is {has}, and holds_tons only {holds}")));
    }
    Ok((holds, has))
}

/// The bought clinker by the day on which it comes, in grams.
fn bought(file: &Json, first: i64) -> Result<Vec<(usize, i64)>, CliError> {
    let Some(rows) = given(file, "clinker_bought") else { return Ok(Vec::new()) };
    let rows = s::array(rows, "clinker_bought")?;
    if rows.len() > DELIVERIES {
        return Err(CliError::usage(format!("clinker_bought takes at most {DELIVERIES} rows, not {}", rows.len())));
    }
    let row = |row: &Json| {
        s::object(row, "clinker_bought[]", &["on", "tons"])?;
        let on = usize::try_from(day(s::required(row, "on")?, "on")? - first).ok().filter(|on| *on < DAYS);
        let on = on.ok_or_else(|| CliError::usage("on takes one of the 365 days from today on"))?;
        Ok((on, amount(row, "tons", 0, 1, 5_000_000)? * 1_000_000))
    };
    rows.iter().map(row).collect()
}

impl Own {
    fn read(file: &Json, table: &Json) -> Result<Self, CliError> {
        let all = [
            "schema",
            "today",
            "kiln",
            "overhaul",
            "clinker_store",
            "clinker_bought",
            "clinker_offered",
            "mills",
            "cement_silos",
            "sales",
        ];
        s::object(file, "file", &all)?;
        if s::text(s::required(file, "schema")?, "schema")? != SCHEMA {
            return Err(CliError::usage(format!("schema must be {SCHEMA}")));
        }
        let first = day(s::required(file, "today")?, "today")?;
        let (kiln, mills) = (s::required(file, "kiln")?, s::required(file, "mills")?);
        let kilns = kilns(kiln)?;
        s::object(mills, "mills", &["tons_per_day", "clinker_per_ton"])?;
        let asked = given(kiln, "runs_percent").map(|_| amount(kiln, "runs_percent", 1, 50, 99)).transpose()?;
        let ((clinker_holds, clinker), (cement_holds, cement)) =
            (store(file, "clinker_store")?, store(file, "cement_silos")?);
        let (starts, days) = overhaul(file, first, kilns.len())?;
        let plant = Plant {
            store: clinker_holds * 1_000_000,
            silos: cement_holds * 1000,
            mills: amount(mills, "tons_per_day", 1, 1, 50_000)? * 100,
            factor: amount(mills, "clinker_per_ton", 3, 0, 1)?,
            overhaul: usize::try_from(days).expect("at most 120"),
        };
        if plant.factor < 300 {
            return Err(CliError::usage("clinker_per_ton takes a part from 0.3 to 1"));
        }
        let bought = bought(file, first)?;
        let offered = |value: &Json| {
            s::object(value, "clinker_offered", &["tons"])?;
            amount(value, "tons", 0, 1, 5_000_000)
        };
        let offered = given(file, "clinker_offered").map(offered).transpose()?.map(|tons| tons * 1_000_000);
        let (months, region) = sales(s::required(file, "sales")?, table)?;
        let stops = scaled(&record(table), asked);
        let (ran, stood) = (Now::Runs.minutes(&stops), Now::Stands.minutes(&stops));
        let rows = plants(table);
        let own: Vec<[i64; 2]> = rows.iter().flat_map(|row| row.windows(2)).map(|two| [two[0], two[1]]).collect();
        let ends = (0..DAYS).filter(|&day| day + 1 == DAYS || civil(first + count(day) + 1).2 == 1).collect();
        Ok(Own {
            today: Today { plant, clinker: clinker * 1_000_000, cement: cement * 1000, bought, ends },
            first,
            plays: plays(first, &kilns, &stops, &months, table, &[[1000; 2]]),
            alone: plays(first, &kilns, &stops, &months, table, &own),
            runs: tons(1000 * ran, ran + stood),
            overhaul: starts,
            offered,
            region,
        })
    }

    /// One of the days, as it is written.
    fn on(&self, day: usize) -> Json {
        Json::Str(written(self.first + count(day)))
    }

    /// Tons of cement that were short, in the mean of all plays.
    fn mean(courses: &[Course]) -> i64 {
        tons(tons(courses.iter().map(|course| course.short).sum(), count(courses.len())), 1000)
    }

    /// Tons of clinker that found no room, in the mean of all plays.
    fn no_room(courses: &[Course]) -> i64 {
        tons(courses.iter().map(|course| course.over).sum(), 1_000_000 * count(courses.len()))
    }

    /// In how many plays cement was short, by how much on average, and by how much more than one play in ten.
    fn short(courses: &[Course]) -> Vec<(&'static str, Json)> {
        let mut short: Vec<i64> = courses.iter().map(|course| course.short).collect();
        short.sort_unstable();
        vec![
            ("plays_short", num(short.iter().filter(|&&kilograms| kilograms > 0).count())),
            ("short_tons", num(Self::mean(courses))),
            ("one_in_ten_tons", num(tons(short[place(9, short.len())], 1000))),
        ]
    }

    /// The stock at one of the ends: less in one play of ten, in half of them, and in nine of ten.
    fn stock(courses: &[Course], end: usize) -> [Json; 3] {
        let mut stock: Vec<i64> = courses.iter().map(|course| course.stock[end]).collect();
        stock.sort_unstable();
        [1, 5, 9].map(|tenths| num(tons(stock[place(tenths, stock.len())], 1000)))
    }

    /// The plan of the file, with the stock through its days.
    fn plan(&self, courses: &[Course]) -> Json {
        let mut firsts: Vec<usize> = courses.iter().filter_map(|course| course.first).collect();
        firsts.sort_unstable();
        let by = |plays: usize| firsts.get(plays - 1).map_or(Json::Null, |&day| self.on(day));
        let ends = self.today.ends.iter().enumerate().map(|(end, &day)| {
            let [low, median, high] = Self::stock(courses, end);
            Json::obj(vec![
                ("at_end_of", self.on(day)),
                ("plays_short", num(firsts.partition_point(|&first| first <= day))),
                ("one_in_ten_tons", low),
                ("median_tons", median),
                ("nine_in_ten_tons", high),
            ])
        });
        let mut row = Self::short(courses);
        row.push(("one_in_ten_short_by", by(courses.len() / 10)));
        row.push(("half_short_by", by(courses.len() / 2)));
        row.push(("no_room_tons", num(Self::no_room(courses))));
        row.push(("stock", Json::Arr(ends.collect())));
        Json::obj(row)
    }

    /// One kiln's overhaul from each week on in which all of it still lies within the days, unless it goes on already
    /// or none is planned. The other kilns keep to the plan.
    fn starts(&self, plays: &[Play], kiln: usize, ctl: &KernelCtl<'_>) -> Result<Json, Stopped> {
        let row = |start: usize| {
            let mut starts = self.overhaul.clone();
            starts[kiln] = Some(count(start));
            let courses = self.today.courses(plays, &starts, ctl)?;
            let [_, left, _] = Self::stock(&courses, self.today.ends.len() - 1);
            let mut row = vec![("starts", self.on(start))];
            row.extend(Self::short(&courses));
            row.push(("left_tons", left));
            Ok(Json::obj(row))
        };
        if self.overhaul[kiln].is_none_or(|start| start < 0) {
            return Ok(Json::Arr(Vec::new()));
        }
        let rows = (0..=DAYS - self.today.plant.overhaul).step_by(WEEK).map(row);
        rows.collect::<Result<Vec<Json>, Stopped>>().map(Json::Arr)
    }

    /// [`starts`](Self::starts) of each of several kilns.
    fn moves(&self, plays: &[Play], ctl: &KernelCtl<'_>) -> Result<Json, Stopped> {
        if self.overhaul.len() == 1 {
            return Ok(Json::Null);
        }
        let of = |kiln: usize| Ok(Json::obj(vec![("kiln", num(kiln + 1)), ("starts", self.starts(plays, kiln, ctl)?)]));
        (0..self.overhaul.len()).map(of).collect::<Result<Vec<Json>, Stopped>>().map(Json::Arr)
    }

    /// The plan with the offered clinker as one more delivery, a week later each time.
    fn offers(&self, plays: &[Play], grams: i64, planned: i64, ctl: &KernelCtl<'_>) -> Result<Json, Stopped> {
        let row = |day: usize| {
            let mut today = self.today.clone();
            today.bought.push((day, grams));
            let courses = today.courses(plays, &self.overhaul, ctl)?;
            let [_, left, _] = Self::stock(&courses, self.today.ends.len() - 1);
            let saves = planned - Self::mean(&courses);
            let mut row = vec![("on", self.on(day))];
            row.extend(Self::short(&courses));
            row.push(("saves_tons", num(saves)));
            row.push(("no_room_tons", num(Self::no_room(&courses))));
            row.push(("left_tons", left));
            Ok((day, saves, Json::obj(row)))
        };
        let rows = (0..DAYS).step_by(WEEK).map(row).collect::<Result<Vec<(usize, i64, Json)>, Stopped>>()?;
        let most = rows.iter().map(|row| row.1).max().expect("53 weeks");
        let good = rows.iter().filter(|row| most > 0 && 10 * row.1 >= 9 * most).map(|row| self.on(row.0)).collect();
        Ok(Json::obj(vec![
            ("nearly_as_good", Json::Arr(good)),
            ("arrivals", Json::Arr(rows.into_iter().map(|row| row.2).collect())),
        ]))
    }

    /// The file as it is, without its overhaul, with the overhaul from each week on, and with the offered clinker.
    fn told(&self, plays: &[Play], ctl: &KernelCtl<'_>) -> Result<Vec<(&'static str, Json)>, Stopped> {
        let planned = self.today.courses(plays, &self.overhaul, ctl)?;
        let offered = self.offered.map(|grams| self.offers(plays, grams, Self::mean(&planned), ctl)).transpose()?;
        let none = vec![None; self.overhaul.len()];
        let without = if self.overhaul == none {
            Json::Null
        } else {
            Json::obj(Self::short(&self.today.courses(plays, &none, ctl)?))
        };
        let starts = if none.len() == 1 { self.starts(plays, 0, ctl)? } else { Json::Arr(Vec::new()) };
        Ok(vec![
            ("plan", self.plan(&planned)),
            ("without_overhaul", without),
            ("starts", starts),
            ("moves", self.moves(plays, ctl)?),
            ("offered", offered.unwrap_or(Json::Null)),
        ])
    }
}

/// `fconc kiln stock`: whether a plant's stock lasts, from today on.
pub(super) fn stock(args: &[String], ctl: &KernelCtl<'_>) -> Result<VerbOutput, CliError> {
    let source = s::load(args)?;
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let own = Own::read(&source.value, &table)?;
    let kiln = field(&table, "kiln");
    let real = |key: &'static str| (key, field(kiln, key).clone());
    let mut out = vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(source.digest.to_hex())),
        ("credit", field(&table, "credit").clone()),
        ("today", own.on(0)),
        ("until", own.on(DAYS - 1)),
        ("runs_percent", decimal(own.runs, 1)),
        ("plays", num(PLAYS)),
    ];
    out.extend(own.told(&own.plays, ctl)?);
    out.extend([
        ("one_plant", Json::obj(own.told(&own.alone, ctl)?)),
        ("played_with", Json::obj(vec![("stops_of", field(kiln, "name").clone()), real("from"), real("to")])),
        ("region", own.region.clone()),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::KilnStock(JsonDocument(Json::obj(out))))
}
