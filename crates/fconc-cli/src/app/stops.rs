//! How real cement kilns stop and start again (plan §44.33, BD-120): two kilns by the hour, and the hours that every
//! kiln stack with a CO2 monitor ran in a year.
//!
//! `tools/twin/stops_table.py` reads the plants' filings to EPA into `archive/twin/stops.json`, which is compiled in,
//! and `tools/twin/test_stops_table.py` checks it. The program answers the same questions, and `tests/twin_stops.rs`
//! holds both to the same words.

use super::plants::{field, items, text};
use super::shock::{half_up, whole};
use super::{CliError, integer, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/stops.json");
const SLUMP: [&str; 2] = ["2009", "2010"];
const LIMITATION: &str = "Two kilns in New York were recorded by the hour, one until 2010 and one until 2018, and both have closed since. Two kilns are no sample of the country's. The record of Glens Falls is from May to September, when it ran far more than in the other months (`checks.shared`), so a yearly overhaul shows in Catskill's record only. All stops of known length that lasted a month or more are from 2009 and 2010, when little cement was sold (`slump`). Glens Falls also stood when its record opens in July 2002, for 731 hours more, and since when is not on record. The record says when a kiln burned no fuel and not why: a breakdown, an overhaul and a full silo look alike. `back` is about the gas in the stack, which is no measure of clinker. The `hours` of a stack are those that its plant reported, and some stacks serve several kilns (`one_kiln`).";

fn number(value: &Json) -> i64 {
    text(value).parse().expect("the compiled stops table holds whole numbers")
}

/// The kiln stacks of one plant with the hours that they ran in each year.
fn stacks(table: &Json, plant: &str) -> Result<Json, CliError> {
    let own = |stack: &&Json| *field(stack, "plant") == Json::str(plant);
    let found: Vec<Json> = items(field(table, "stacks")).iter().filter(own).cloned().collect();
    if found.is_empty() {
        return Err(CliError::usage(format!(
            "No kiln stack with a CO2 monitor belongs to a plant {plant:?}; fconc twin plants lists the plants"
        )));
    }
    Ok(Json::Arr(found))
}

/// How rare a stop of so many hours or more was, and how long the kilns took to come back from one like it.
fn stop(table: &Json, hours: &str) -> Result<Json, CliError> {
    let pair = |stop: &Json| match items(stop) {
        [length, year] => (number(length), SLUMP.contains(&text(year))),
        _ => panic!("the compiled stops table holds pairs here"),
    };
    let lasted: Vec<(i64, bool)> = items(field(table, "lasted")).iter().map(pair).collect();
    let longest = lasted.iter().map(|stop| stop.0).max().unwrap_or_default();
    let given = i64::try_from(integer(hours, "hours")?).ok().filter(|n| (1..=longest).contains(n));
    let hours = given
        .ok_or_else(|| CliError::usage(format!("--hours is from 1 to {longest}, the longest stop in the record")))?;
    let as_long: Vec<bool> = lasted.iter().filter(|stop| stop.0 >= hours).map(|stop| stop.1).collect();
    let many = as_long.len() as i64;
    let recorded: i64 = items(field(table, "kilns")).iter().map(|kiln| number(field(kiln, "hours"))).sum();
    let tenths = half_up(many * 87_600, recorded);
    let like = |row: &&Json| {
        let [low, high] = items(field(row, "stood")) else { panic!("the compiled stops table holds pairs here") };
        number(low) <= hours && (*high == Json::Null || hours <= number(high))
    };
    Ok(Json::obj(vec![
        ("hours", whole(hours)),
        ("as_long", whole(many)),
        ("of", whole(lasted.len() as i64)),
        ("slump", whole(as_long.iter().filter(|&&slump| slump).count() as i64)),
        ("a_year", Json::Str(format!("{}.{}", tenths / 10, tenths % 10))),
        ("back", Json::Arr(items(field(table, "back")).iter().filter(like).cloned().collect())),
    ]))
}

/// What the two kilns did in one year, as far as it is on record.
fn year(table: &Json, asked_for: &str) -> Result<Json, CliError> {
    let records = items(field(table, "records"));
    let found: Vec<Json> = records.iter().filter(|r| text(field(r, "year")) == asked_for).cloned().collect();
    if found.is_empty() {
        let years: Vec<i64> = records.iter().map(|r| number(field(r, "year"))).collect();
        let (first, last) = (years.iter().min().unwrap_or(&0), years.iter().max().unwrap_or(&0));
        return Err(CliError::usage(format!("--year is one of the years on record, {first} to {last}")));
    }
    Ok(Json::Arr(found))
}

pub(super) fn stops(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["plant", "hours", "year"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled stops table is JSON");
    let plant = opts.optional("plant").map(|id| stacks(&table, id)).transpose()?;
    let stop = opts.optional("hours").map(|hours| stop(&table, hours)).transpose()?;
    let year = opts.optional("year").map(|number| year(&table, number)).transpose()?;
    let given = |key: &'static str| (key, field(&table, key).clone());
    Ok(VerbOutput::TwinStops(JsonDocument(Json::obj(vec![
        ("scope", Json::str("TwoKilnsByTheHour")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("kilns"),
        given("lengths"),
        given("again"),
        given("back"),
        ("plant", plant.unwrap_or(Json::Null)),
        ("stop", stop.unwrap_or(Json::Null)),
        ("year", year.unwrap_or(Json::Null)),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
