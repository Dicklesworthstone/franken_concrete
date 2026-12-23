//! GATE-TWIN-WX-01 (plan §44.25; BD-112): `check-twin-wx`.
//!
//! [`BUILDER`] rebuilds the weather table from the archived hours, and [`TESTS`] plants the mistakes of
//! `FX-TWIN-WX-01`. The gate runs both, checks that the file they agree on is the one the CLI compiles in, and then
//! reads the hours itself with `fconc-world`: every station's file has the digest that the table gives it, holds a
//! whole year and has as many readings as the table says. The evaporation of one station's year must equal that of
//! [`REFERENCE`], a second program.
//!
//! Not checked here: NOAA's own files are too large for the repository. Two tests make the same hours from them, and
//! run only where they are at hand; the record says how many were skipped. The comparison with a published chart is in
//! `crates/fconc-world/tests/weather.rs`.

use std::collections::BTreeSet;

use fconc_core::gaterec::json::Json;
use fconc_world::weather::{Hour, Year};

use super::{CheckRun, violation};
use crate::plants_gate::{list as rows, rebuilt_and_tested, text};
use crate::{lifts::hex, sha256::sha256};

const GATE: &str = "GATE-TWIN-WX-01";
const ROWS: (&str, &str, i32) = (GATE, "WeatherRowsWrong", 8);
const HOURS: (&str, &str, i32) = (GATE, "HoursNotTheTables", 8);
const DRYING: (&str, &str, i32) = (GATE, "EvaporationDiffers", 8);

/// Rebuilds the table; with `--check` it compares and writes nothing.
pub const BUILDER: &str = "tools/twin/weather_table.py";
/// The table's tests.
pub const TESTS: &str = "tools/twin/test_weather_table.py";
/// The table that `fconc twin weather` compiles in.
pub const TABLE: &str = "archive/twin/weather.json";
/// The hours of each station, a file each.
pub const HOURLY: &str = "archive/twin/weather";
/// The second program that computes evaporation.
pub const REFERENCE: &str = "crates/fconc-world/reference/weather.py";
/// The station with the highest reading of the year, 46.7 °C: Barstow-Daggett in the Mojave, near two plants.
pub const HOTTEST: &str = "USW00023161";
/// The concrete's temperature in the comparison, in °F.
pub const CONCRETE_F: &str = "85";
/// The tests [`TESTS`] holds, less the two that need NOAA's files.
pub const TESTS_NEEDED: usize = 12;

/// The gate over what the scripts printed, the table's bytes and the files of [`HOURLY`] as (name, bytes). `dried` is
/// what [`REFERENCE`] printed for the year of [`HOTTEST`].
#[must_use]
pub fn check_twin_wx(
    rebuild: &Result<String, String>,
    tests: &Result<String, String>,
    dried: &Result<String, String>,
    table: &[u8],
    files: &[(String, Vec<u8>)],
) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, TABLE, TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let (plants, stations) = (rows(&doc, "plants"), rows(&doc, "stations"));
    let ids: BTreeSet<&str> = plants.iter().map(|plant| text(plant, "msha_id")).collect();
    let used: BTreeSet<&str> = plants.iter().map(|plant| text(plant, "station")).collect();
    let listed: BTreeSet<&str> = stations.iter().map(|station| text(station, "station")).collect();
    let counted = format!("{} plants, {} distinct, at {} stations", plants.len(), ids.len(), stations.len());
    if plants.is_empty() || ids.len() != plants.len() || used != listed || listed.len() != stations.len() {
        run.violations.push(violation(ROWS, format!("{counted}; {} stations are used", used.len())));
    }
    run.arith.push(("rows".to_owned(), format!("{counted}; pass rule: each plant once, each station once and used")));

    let mut wrong = Vec::new();
    let mut readings = 0;
    for station in stations {
        let name = text(station, "station");
        let file = files.iter().find(|(file, _)| file.strip_suffix(".txt") == Some(name));
        let held = file.filter(|(_, bytes)| hex(&sha256(bytes)) == text(station, "hourly_sha256"));
        let Some(hours) = held.and_then(|(_, bytes)| std::str::from_utf8(bytes).ok()) else {
            wrong.push(format!("{name} has no file with its digest"));
            continue;
        };
        match counts(hours) {
            Ok(found) if ["temperature_h", "dew_point_h", "wind_h"].map(|key| text(station, key)) == found => {
                readings += found.iter().filter_map(|count| count.parse::<usize>().ok()).sum::<usize>();
            }
            found => wrong.push(format!("{name}: {found:?}")),
        }
    }
    if files.len() != stations.len() || !wrong.is_empty() {
        let detail = format!("{} files for {} stations; wrong: {wrong:?}", files.len(), stations.len());
        run.violations.push(violation(HOURS, detail));
    }
    let held = format!(
        "{readings} readings in {} files; pass rule: each file's digest and counts are the table's",
        files.len()
    );
    run.arith.push(("hours".to_owned(), held));

    let ours = files.iter().find(|(file, _)| file.strip_suffix(".txt") == Some(HOTTEST));
    match (ours.map(|(_, bytes)| evaporation(&String::from_utf8_lossy(bytes))), dried) {
        (Some(Ok(ours)), Ok(reference)) if ours == *reference && !ours.is_empty() => run.arith.push((
            "evaporation".to_owned(),
            format!(
                "{} hours at {HOTTEST}, concrete at {CONCRETE_F} F; pass rule: equal to {REFERENCE}",
                ours.lines().count()
            ),
        )),
        (Some(Ok(ours)), Ok(reference)) => {
            let first = ours.lines().zip(reference.lines()).position(|(ours, theirs)| ours != theirs);
            run.violations.push(violation(DRYING, format!("the first different hour of {HOTTEST} is {first:?}")));
        }
        (ours, reference) => {
            let why = format!("{:?}; {:?}", ours.map(|ours| ours.err()), reference.as_ref().err());
            run.violations.push(violation(DRYING, format!("no comparison at {HOTTEST}: {why}")));
        }
    }
    run
}

/// How many hours of a file have a temperature, a dew point and a wind.
fn counts(hours: &str) -> Result<[String; 3], String> {
    let year = Year::parse(hours)?;
    let mut found = [0_usize; 3];
    for hour in days(&year, hours) {
        for (count, value) in found.iter_mut().zip([hour.temperature, hour.dew_point, hour.wind]) {
            *count += usize::from(value.is_some());
        }
    }
    Ok(found.map(|count| count.to_string()))
}

/// The evaporation in each hour of a file, a line each, as [`REFERENCE`] prints it.
fn evaporation(hours: &str) -> Result<String, String> {
    let year = Year::parse(hours)?;
    let concrete = 1000 * CONCRETE_F.parse::<i64>().map_err(|error| error.to_string())?;
    let line = |lost: Option<i64>| lost.map_or_else(|| "-\n".to_owned(), |lost| format!("{lost}\n"));
    Ok(days(&year, hours).map(|hour| line(hour.evaporation(concrete))).collect())
}

/// Every hour of a file, by its own dates.
fn days(year: &Year, hours: &str) -> impl Iterator<Item = Hour> {
    hours.lines().filter_map(move |line| year.day(line.split(' ').next()?, 0)).flatten()
}
