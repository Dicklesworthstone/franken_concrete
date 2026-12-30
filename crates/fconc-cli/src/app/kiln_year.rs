//! When a cement plant's kilns should have their yearly overhaul (plan §44.55, BD-142).
//!
//! `fconc kiln year` plays the year of a plant that a file describes, with every week of the year as the start of the
//! overhaul, and with several kilns also in turn and at separate times. `fconc_world::kiln_year` does the days. `tools/twin/kiln_year_table.py` builds what is real in them, which
//! is compiled in: how a kiln ran and stopped, and how far a region's sales were from those of the year before.
//! `tests/kiln_year.rs` holds the command to `crates/fconc-world/reference/kiln_year.py`.

use super::gym::num;
use super::mill::{amount, given};
use super::plants::{field, items, text};
use super::pour::decimal;
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::kernel::{KernelCtl, Stopped};
use fconc_world::kiln_year::{Plant, Play, Search, WEEK, YEAR, Year, month_of, plays, scaled};

pub(super) const TABLE: &str = include_str!("../../../../archive/twin/kiln_year.json");
const SCHEMA: &str = "fconc.kiln.year.v1";
/// How many years are played.
const PLAYS: i64 = 200;
/// The most kilns that a file may have.
const KILNS: usize = 5;
/// Percent of the clinker store that the file gives.
const STORES: [i64; 4] = [50, 100, 200, 300];
/// Thousandths of a year's sales by which a start may be worse than the best and still count as nearly as good.
const NEAR: i64 = 5;
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const LIMITATION: &str = "A plant as your file describes it, played for 200 made-up years. Two things in them are real. The kiln stops as one old kiln in New York did from 2003 to 2008, and your plan of sales misses as all plants of a region together missed the same months of the year before. One plant misses by more: one_plant plays the same with what the kilns of single plants made against their region, which has their own stops in it and so is more than their sales missed by. Expect something between the two. Each played year comes again and again, so a year of good sales meets the stores that such years leave behind. There is one cement, each kiln has one overhaul a year, sales are the same on all days of a month, and the mills never fail. Several kilns stop each for itself, which no record here shows, and all share the stores and the mills; ways lays their overhauls together, in turn and apart, and everything else has them all stand together. Frost, prices, the free weeks of a repair crew, what two overhauls cost more than one, bought clinker and cement from abroad are left out. short_tons is cement that your own stock could not give; whether that sale is lost, late or met with bought cement is not told. It is no forecast, and no plant has been held against it. Real kilns do not always stand when this says: those of Michigan make the least clinker in April. With a larger store such a date costs little, see stores, but whether that is their reason is not known.";

/// `MM-DD` of a day of the year, and back.
fn date(day: usize) -> String {
    let (month, of_month) = month_of(day);
    format!("{:02}-{:02}", month + 1, of_month + 1)
}

fn day(date_given: &str) -> Result<usize, CliError> {
    (0..YEAR)
        .find(|&day| date(day) == date_given)
        .ok_or_else(|| CliError::usage("starts takes a month and a day of a year without a leap day, such as 02-16"))
}

/// Whole tons of kilograms or grams.
pub(super) fn tons(sum: i64, unit: i64) -> i64 {
    (2 * sum + unit) / (2 * unit)
}

/// The place in a sorted list below which `tenths` tenths of the plays lie.
pub(super) fn place(tenths: usize, length: usize) -> usize {
    match tenths {
        1 => length / 10,
        5 => (length - 1) / 2,
        _ => length * 9 / 10 - 1,
    }
}

/// The plant of the file, its luck, and what it wants to know.
struct Own {
    plant: Plant,
    plays: Vec<Play>,
    /// The same with sales that also miss as the output of one plant missed its region's.
    alone: Vec<Play>,
    /// Kilograms of cement that the plan sells in a year.
    planned: i64,
    runs: i64,
    kilns: usize,
    mine: Option<usize>,
    /// The file's start for each of several kilns.
    each: Option<Vec<usize>>,
    region: Json,
}

pub(super) fn whole(value: &Json) -> i64 {
    text(value).parse().expect("the compiled table has whole numbers here")
}

/// Kilograms by month, and the row of the region whose season was asked for.
pub(super) fn sales(value: &Json, table: &Json) -> Result<([i64; 12], Json), CliError> {
    s::object(value, "sales", &["months", "like", "year_tons"])?;
    let mut out = [0; 12];
    if let Some(months) = given(value, "months") {
        if given(value, "like").is_some() || given(value, "year_tons").is_some() {
            return Err(CliError::usage("sales takes either months or like with year_tons"));
        }
        let months = s::array(months, "months")?;
        if months.len() != 12 {
            return Err(CliError::usage(format!("months takes 12 numbers, January first, not {}", months.len())));
        }
        for (slot, month) in out.iter_mut().zip(months) {
            let one = Json::obj(vec![("months", month.clone())]);
            *slot = amount(&one, "months", 0, 0, 5_000_000)? * 1000;
        }
        if out.iter().sum::<i64>() == 0 {
            return Err(CliError::usage("months must sell something"));
        }
        return Ok((out, Json::Null));
    }
    let like = s::text(s::required(value, "like")?, "like")?;
    let regions = items(field(table, "regions"));
    let Some(region) = regions.iter().find(|region| text(field(region, "name")) == like) else {
        let names: Vec<&str> = regions.iter().map(|region| text(field(region, "name"))).collect();
        return Err(CliError::usage(format!("like is one of: {}", names.join("; "))));
    };
    let year = amount(value, "year_tons", 0, 1, 20_000_000)? * 1000;
    let mut left = year;
    let mut rests = Vec::new();
    for (month, (slot, share)) in out.iter_mut().zip(items(field(region, "share_ppm"))).enumerate() {
        let part = year * whole(share);
        *slot = part / 1_000_000;
        left -= *slot;
        rests.push((-(part % 1_000_000), month));
    }
    rests.sort_unstable();
    for (_, month) in rests.into_iter().take(usize::try_from(left).expect("less than one for each month")) {
        out[month] += 1;
    }
    let shown = ["name", "years", "kilns_make_least"].map(|key| (key, field(region, key).clone()));
    Ok((out, Json::obj(shown.to_vec())))
}

/// Hours that the kiln of the record ran and then stood, in their order.
pub(super) fn record(table: &Json) -> Vec<(i64, i64)> {
    let stops = items(field(field(table, "kiln"), "stops"));
    stops.iter().map(|pair| (whole(&items(pair)[0]), whole(&items(pair)[1]))).collect()
}

/// What the months of a region's year came to, in thousandths of the same month a year before.
pub(super) fn misses(row: &Json) -> [i64; 12] {
    let mut parts = text(&items(row)[2]).split(' ');
    std::array::from_fn(|_| parts.next().and_then(|part| part.parse().ok()).expect("twelve numbers"))
}

/// Years in a row of single plants against their region, in thousandths.
pub(super) fn plants(table: &Json) -> Vec<Vec<i64>> {
    let year = |part: &str| part.parse::<i64>().expect("the table has whole numbers");
    items(field(table, "plants")).iter().map(|row| text(row).split(' ').map(year).collect()).collect()
}

impl Own {
    fn read(file: &Json, table: &Json) -> Result<Self, CliError> {
        s::object(file, "file", &["schema", "kiln", "overhaul", "clinker_store", "mills", "cement_silos", "sales"])?;
        if s::text(s::required(file, "schema")?, "schema")? != SCHEMA {
            return Err(CliError::usage(format!("schema must be {SCHEMA}")));
        }
        let part = |key: &'static str, fields: &[&'static str]| -> Result<&Json, CliError> {
            let value = s::required(file, key)?;
            s::object(value, key, fields)?;
            Ok(value)
        };
        let kiln = part("kiln", &["tons_per_day", "tons_per_day_each", "runs_percent"])?;
        let overhaul = part("overhaul", &["days", "starts", "starts_each"])?;
        let store = part("clinker_store", &["holds_tons"])?;
        let mills = part("mills", &["tons_per_day", "clinker_per_ton"])?;
        let silos = part("cement_silos", &["holds_tons"])?;
        let rates = if let Some(each) = given(kiln, "tons_per_day_each") {
            if given(kiln, "tons_per_day").is_some() {
                return Err(CliError::usage("kiln takes either tons_per_day or tons_per_day_each"));
            }
            let each = s::array(each, "tons_per_day_each")?;
            if !(2..=KILNS).contains(&each.len()) {
                let why = format!("tons_per_day_each takes 2 to {KILNS} kilns, not {}", each.len());
                return Err(CliError::usage(why));
            }
            let rate = |one: &Json| {
                let one = Json::obj(vec![("tons_per_day_each", one.clone())]);
                Ok(amount(&one, "tons_per_day_each", 1, 1, 20_000)? * 100_000)
            };
            each.iter().map(rate).collect::<Result<Vec<i64>, CliError>>()?
        } else {
            vec![amount(kiln, "tons_per_day", 1, 1, 20_000)? * 100_000]
        };
        let asked = given(kiln, "runs_percent").map(|_| amount(kiln, "runs_percent", 1, 50, 99)).transpose()?;
        let days = amount(overhaul, "days", 0, 1, 120)?;
        let plant = Plant {
            store: amount(store, "holds_tons", 0, 1, 5_000_000)? * 1_000_000,
            silos: amount(silos, "holds_tons", 0, 1, 5_000_000)? * 1000,
            mills: amount(mills, "tons_per_day", 1, 1, 50_000)? * 100,
            factor: amount(mills, "clinker_per_ton", 3, 0, 1)?,
            overhaul: usize::try_from(days).expect("at most 120"),
        };
        if plant.factor < 300 {
            return Err(CliError::usage("clinker_per_ton takes a part from 0.3 to 1"));
        }
        let mine = given(overhaul, "starts").map(|value| s::text(value, "starts").and_then(day)).transpose()?;
        let mut each = mine.map(|start| vec![start; rates.len()]);
        if let Some(starts) = given(overhaul, "starts_each") {
            if mine.is_some() {
                return Err(CliError::usage("overhaul takes either starts or starts_each"));
            }
            let starts = s::array(starts, "starts_each")?;
            if rates.len() == 1 || starts.len() != rates.len() {
                let why = "starts_each takes a date for each kiln in tons_per_day_each";
                return Err(CliError::usage(format!("{why}, not {}", starts.len())));
            }
            let starts = starts.iter().map(|value| s::text(value, "starts_each").and_then(day));
            each = Some(starts.collect::<Result<Vec<usize>, CliError>>()?);
        }
        let (months, region) = sales(s::required(file, "sales")?, table)?;
        let stops = scaled(&record(table), asked);
        let misses: Vec<[i64; 12]> = items(field(table, "sales")).iter().map(misses).collect();
        let ran: i64 = stops.iter().map(|pair| pair.0).sum();
        let stood: i64 = stops.iter().map(|pair| pair.1).sum();
        Ok(Own {
            plant,
            plays: plays(&rates, &stops, &months, &misses, &[1000], PLAYS.unsigned_abs()),
            alone: plays(&rates, &stops, &months, &misses, &plants(table).concat(), PLAYS.unsigned_abs()),
            planned: months.iter().sum(),
            runs: tons(1000 * ran, ran + stood),
            kilns: rates.len(),
            mine,
            each,
            region,
        })
    }

    /// All kilns begin on one day.
    fn together(&self, start: usize) -> Vec<usize> {
        vec![start; self.kilns]
    }

    /// What is short with other clinker stores, at one start and at the file's.
    fn stores(&self, plays: &[Play], best: usize, ctl: &KernelCtl<'_>) -> Result<Json, Stopped> {
        let row = |part: i64| {
            let plant = Plant { store: self.plant.store * part / 100, ..self.plant };
            let years = plant.years(plays, Some(&self.together(best)), ctl)?;
            let mine = self.mine.map(|start| plant.years(plays, Some(&self.together(start)), ctl)).transpose()?;
            let mine = mine.map(|years| num(Self::short(&years)));
            Ok(Json::obj(vec![
                ("holds_tons", num(plant.store / 1_000_000)),
                ("short_tons", num(Self::short(&years))),
                ("yours_short_tons", mine.unwrap_or(Json::Null)),
                ("not_made_tons", num(Self::not_made(&years))),
            ]))
        };
        STORES.into_iter().map(row).collect::<Result<Vec<Json>, Stopped>>().map(Json::Arr)
    }

    /// What is short in the mean of all years if the kiln has no overhaul.
    fn without(&self, plays: &[Play], ctl: &KernelCtl<'_>) -> Result<Json, Stopped> {
        Ok(num(Self::short(&self.plant.years(plays, None, ctl)?)))
    }

    /// The mean of a year's short tons.
    fn short(years: &[Year]) -> i64 {
        tons(tons(years.iter().map(|year| year.short).sum(), PLAYS), 1000)
    }

    /// The mean of a year's clinker that was not made, in tons.
    fn not_made(years: &[Year]) -> i64 {
        tons(years.iter().map(|year| year.over).sum(), 1_000_000 * PLAYS)
    }

    fn row(starts: Json, years: &[Year]) -> Vec<(&'static str, Json)> {
        let mut short: Vec<i64> = years.iter().map(|year| year.short).collect();
        short.sort_unstable();
        vec![
            ("starts", starts),
            ("short_tons", num(Self::short(years))),
            ("one_in_ten_tons", num(tons(short[place(9, short.len())], 1000))),
            ("not_made_tons", num(Self::not_made(years))),
        ]
    }

    /// A start with the stock through its year.
    fn told(&self, start: usize, years: &[Year]) -> Json {
        let stock = MONTHS.iter().enumerate().map(|(month, name)| {
            let mut ends: Vec<i64> = years.iter().map(|year| year.ends[month]).collect();
            ends.sort_unstable();
            let days = |tenths: usize| {
                let end = ends[place(tenths, ends.len())];
                decimal(tons(10 * i64::try_from(YEAR).expect("small") * end, self.planned), 1)
            };
            Json::obj(vec![
                ("end_of", Json::str(name)),
                ("one_in_ten", days(1)),
                ("median", days(5)),
                ("nine_in_ten", days(9)),
            ])
        });
        let mut row = Self::row(Json::Str(date(start)), years);
        row.push(("years_short", num(years.iter().filter(|year| year.short > 0).count())));
        row.push(("stock_days", Json::Arr(stock.collect())));
        Json::obj(row)
    }

    /// The best weeks for the overhauls of several kilns in four ways, `together` first, and the file's own.
    fn ways(&self, together: usize, ctl: &KernelCtl<'_>) -> Result<Json, Stopped> {
        if self.kilns == 1 {
            return Ok(Json::Null);
        }
        let mut search = Search::new(&self.plant, &self.plays, ctl);
        let laid = |later: usize| -> Vec<Vec<usize>> {
            let of = |week: usize| (0..self.kilns).map(|kiln| (week + kiln * later / self.kilns) % YEAR).collect();
            (0..YEAR - 1).step_by(WEEK).map(of).collect()
        };
        let turn = search.best(laid(self.kilns * self.plant.overhaul))?;
        let spread = search.best(laid(YEAR))?;
        let together = self.together(together);
        let free = [together.clone(), search.descend(turn.clone())?, search.descend(spread.clone())?];
        let free = search.best(free)?;
        let mut ways =
            vec![("together", together), ("in turn", turn), ("spread evenly", spread), ("each at its best", free)];
        ways.extend(self.each.clone().map(|starts| ("yours", starts)));
        let told = |(way, starts): (&'static str, Vec<usize>)| {
            let years = self.plant.years(&self.plays, Some(&starts), ctl)?;
            let alone = self.plant.years(&self.alone, Some(&starts), ctl)?;
            let mut row = vec![("way", Json::str(way))];
            row.extend(Self::row(Json::Arr(starts.into_iter().map(|start| Json::Str(date(start))).collect()), &years));
            row.push(("one_plant_short_tons", num(Self::short(&alone))));
            Ok(Json::obj(row))
        };
        ways.into_iter().map(told).collect::<Result<Vec<Json>, Stopped>>().map(Json::Arr)
    }

    /// Tons of clinker that the kilns make in a year if no full store stops them.
    fn makes(&self, start: usize) -> i64 {
        let stands = |date: usize| (date + YEAR - start) % YEAR < self.plant.overhaul;
        let of = |play: &Play| -> i64 {
            let year = |made: &Vec<i64>| -> i64 {
                made[YEAR..].iter().enumerate().filter(|(date, _)| !stands(*date)).map(|(_, made)| made).sum()
            };
            play.made.iter().map(year).sum()
        };
        tons(self.plays.iter().map(of).sum(), 1_000_000 * PLAYS)
    }
}

/// `fconc kiln year`: when a plant's kilns should have their overhaul.
pub(super) fn year(args: &[String], ctl: &KernelCtl<'_>) -> Result<VerbOutput, CliError> {
    let source = s::load(args)?;
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let own = Own::read(&source.value, &table)?;
    let years = |start: usize| own.plant.years(&own.plays, Some(&own.together(start)), ctl);
    let found = (0..YEAR - 1).step_by(WEEK).map(|start| Ok((start, years(start)?)));
    let found = found.collect::<Result<Vec<(usize, Vec<Year>)>, Stopped>>()?;
    let lost = |years: &[Year]| {
        (years.iter().map(|year| year.short).sum::<i64>(), years.iter().map(|year| year.over).sum::<i64>())
    };
    let (best, best_years) = found.iter().min_by_key(|(start, years)| (lost(years), *start)).expect("52 weeks");
    let limit = lost(best_years).0 + PLAYS * own.planned * NEAR / 1000;
    let near = found.iter().filter(|(_, years)| lost(years).0 <= limit).map(|(start, _)| Json::Str(date(*start)));
    let mine = own.mine.map(|start| years(start).map(|years| own.told(start, &years))).transpose()?;
    let alone = vec![
        ("without_overhaul_short_tons", own.without(&own.alone, ctl)?),
        ("stores", own.stores(&own.alone, *best, ctl)?),
    ];
    let week = |start: usize, years: &Vec<Year>| Own::row(Json::Str(date(start)), years);
    let kiln = field(&table, "kiln");
    let real = |key: &'static str| (key, field(kiln, key).clone());
    Ok(VerbOutput::KilnYear(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(source.digest.to_hex())),
        ("credit", field(&table, "credit").clone()),
        ("runs_percent", decimal(own.runs, 1)),
        ("kiln_makes_tons", num(own.makes(*best))),
        ("sales_need_tons", num(tons(own.planned * own.plant.factor, 1_000_000))),
        ("best", own.told(*best, best_years)),
        ("yours", mine.unwrap_or(Json::Null)),
        ("nearly_as_good", Json::Arr(near.collect())),
        ("without_overhaul_short_tons", own.without(&own.plays, ctl)?),
        ("stores", own.stores(&own.plays, *best, ctl)?),
        ("one_plant", Json::obj(alone)),
        ("starts", Json::Arr(found.iter().map(|(start, years)| Json::obj(week(*start, years))).collect())),
        ("ways", own.ways(*best, ctl)?),
        (
            "played_with",
            Json::obj(vec![
                ("years", num(PLAYS)),
                ("stops_of", field(kiln, "name").clone()),
                real("from"),
                real("to"),
                real("ran_hours"),
                real("stood_hours"),
                real("overhauls"),
                ("years_of_sales", num(items(field(&table, "sales")).len())),
                ("years_of_plants", num(plants(&table).concat().len())),
            ]),
        ),
        ("region", own.region.clone()),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
