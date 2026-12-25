//! The weather at the US cement plants in this build: a year of measured hours, selected and never estimated (plan
//! §44.25, BD-112).
//!
//! `tools/twin/weather_table.py` builds `archive/twin/weather.json` and the hourly files beside it from NOAA's station
//! network. The table is compiled in. An hourly file is read from disk, and must have the digest that the table gives.

use super::gym::{num, or_null, within};
use super::plants::{self, field, items, selection, text};
use super::{CliError, options, scenario};
use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use fconc_world::weather::{Hour, LIKELIER, UNLIKELY, Year};

const TABLE: &str = include_str!("../../../../archive/twin/weather.json");
const LIMITATION: &str = "A station is not the plant: `metres` says how far away it stands, and the ground between them can differ. One year is not a climate. Hours are in the station's standard time all year. There is no sunshine and no rain here. `evaporation` is calculated from the reading and not measured: Menzel's equation knows neither sun nor shade, and it wants the wind half a metre above the concrete. A station measures it about 10 m up, where it is usually stronger, so the rate is more likely too high than too low.";
/// What the short list shows of a station; `--id` shows the whole record.
const SUMMARY: [&str; 7] = ["station", "name", "latitude", "longitude", "elevation_m", "utc_offset_h", "longest_gap_h"];

/// One day of a plant's station, by the station's standard time.
pub(super) struct Day {
    pub station: String,
    pub offset: i64,
    pub digest: ContentHash,
    pub hours: [Hour; 24],
}

/// A month at a plant's station: the mean temperature in tenths of °C and the mean wind in tenths of a metre a second.
pub(super) struct Month {
    pub station: String,
    pub air: i64,
    pub wind: i64,
}

/// The station of plant `id` in the table.
fn station(table: &Json, id: &str) -> Result<Json, CliError> {
    let of = |list: &str, key: &str, value: &str| -> Option<Json> {
        items(field(table, list)).iter().find(|row| text(field(row, key)) == value).cloned()
    };
    let plant = of("plants", "msha_id", id).ok_or_else(|| {
        CliError::usage(match field(table, "without").get(id) {
            Some(why) => format!("Plant {id} has no station. {}", text(why)),
            None => format!("No plant has MSHA id {id:?}; run fconc twin weather for the ids in this build"),
        })
    })?;
    Ok(of("stations", "station", text(field(&plant, "station"))).expect("a plant's station is in the table"))
}

/// Month 1 to 12 of the table's year at the station of plant `id`.
pub(super) fn month(id: &str, month: i64) -> Result<Month, CliError> {
    let table = Json::parse(TABLE).expect("the compiled weather table is JSON");
    let station = station(&table, id)?;
    let at = usize::try_from(month - 1).expect("a month from 1 to 12");
    let row = &items(field(&station, "months"))[at];
    let tenths = |key: &str| text(field(row, key)).replace('.', "").parse().expect("tenths in the weather table");
    Ok(Month { station: text(field(&station, "station")).to_owned(), air: tenths("mean_c"), wind: tenths("wind_m_s") })
}

/// Reads the day `date` at the station of plant `id` from the hourly file at `path`.
pub(super) fn day(id: &str, date: &str, path: &str) -> Result<Day, CliError> {
    let table = Json::parse(TABLE).expect("the compiled weather table is JSON");
    let station = station(&table, id)?;
    let name = text(field(&station, "station"));
    let bytes = scenario::bytes("hours", path)?;
    let found: String = sha256(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
    let wanted = text(field(&station, "hourly_sha256"));
    if found != wanted {
        let why = format!("{path:?} has SHA-256 {found}; plant {id} needs archive/twin/weather/{name}.txt, {wanted}");
        return Err(CliError::domain(RefusalCode::DigestMismatch, why));
    }
    let year = std::str::from_utf8(&bytes).ok().and_then(|hours| Year::parse(hours).ok());
    let offset = text(field(&station, "utc_offset_h")).parse().expect("whole hours");
    let hours = year.expect("the file whose digest the table holds is whole").day(date, offset);
    let hours = hours.ok_or_else(|| {
        CliError::usage(format!("--day takes a day of {}, such as 2023-07-16", text(field(&table, "year"))))
    })?;
    Ok(Day { station: name.to_owned(), offset, digest: hash_bytes(&bytes), hours })
}

/// Tenths, with their decimal.
fn tenths(value: i64) -> Json {
    let size = value.unsigned_abs();
    Json::Str(format!("{}{}.{}", if value < 0 { "-" } else { "" }, size / 10, size % 10))
}

/// The hours of `day`, and how fast concrete at `concrete` °F would dry in each.
fn shown(date: &str, day: &Day, concrete: Option<i64>) -> Json {
    let dried = day.hours.map(|hour| concrete.and_then(|concrete| hour.evaporation(1000 * concrete)));
    let rows = day.hours.iter().zip(dried).enumerate().map(|(at, (hour, dried))| {
        Json::Arr(vec![
            num(at),
            hour.temperature.map_or(Json::Null, tenths),
            hour.dew_point.map_or(Json::Null, tenths),
            hour.wind.map_or(Json::Null, tenths),
            dried.map_or(Json::Null, |dried| {
                let thousandths = (dried + 500) / 1000;
                Json::Str(format!("{}.{:03}", thousandths / 1000, thousandths % 1000))
            }),
        ])
    });
    let rows = rows.collect();
    let count = |wanted: fn(i64) -> bool| {
        or_null(concrete.map(|_| dried.iter().filter(|dried| dried.is_some_and(wanted)).count()))
    };
    Json::obj(vec![
        ("date", Json::str(date)),
        ("station", Json::str(&day.station)),
        ("utc_offset_h", num(day.offset)),
        ("input_digest", Json::Str(day.digest.to_hex())),
        ("concrete_f", or_null(concrete)),
        ("hours", Json::Arr(rows)),
        ("cracks_likelier_h", count(|dried| dried > LIKELIER)),
        ("cracks_unlikely_h", count(|dried| dried < UNLIKELY)),
    ])
}

/// The plants, their stations and, when asked, one day hour by hour: `fconc twin weather`.
pub(super) fn weather(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "id", "day", "hours", "concrete-f"], &[])?;
    let (state, id) = selection(&opts)?;
    let concrete = within(opts.optional("concrete-f"), "--concrete-f", 32, 120)?;
    let table = Json::parse(TABLE).expect("the compiled weather table is JSON");
    let sites = Json::parse(plants::TABLE).expect("the compiled plant table is JSON");
    let sites = items(field(&sites, "plants")).iter().filter(|site| match (id, state) {
        (Some(id), _) => text(field(site, "msha_id")) == id,
        (None, Some(state)) => text(field(site, "state")) == state,
        (None, None) => true,
    });
    let mut used = Vec::new();
    let mut shown_plants = Vec::new();
    for site in sites {
        let id = text(field(site, "msha_id"));
        let row = items(field(&table, "plants")).iter().find(|row| text(field(row, "msha_id")) == id);
        used.extend(row.map(|row| text(field(row, "station"))));
        let cell = |key: &str| row.map_or(Json::Null, |row| field(row, key).clone());
        shown_plants.push(Json::obj(vec![
            ("msha_id", Json::str(id)),
            ("name", field(site, "name").clone()),
            ("state", field(site, "state").clone()),
            ("station", cell("station")),
            ("metres", cell("metres")),
            ("nearer_incomplete", cell("nearer_incomplete")),
            ("no_station_because", field(&table, "without").get(id).cloned().unwrap_or(Json::Null)),
        ]));
    }
    if let Some(id) = id
        && shown_plants.is_empty()
    {
        let why = format!("No plant has MSHA id {id:?}; run fconc twin weather for the ids in this build");
        return Err(CliError::usage(why));
    }
    let day = match (id, opts.optional("day"), opts.optional("hours")) {
        (_, None, None) if concrete.is_none() => Json::Null,
        (Some(id), Some(date), Some(path)) => shown(date, &day(id, date, path)?, concrete),
        _ => return Err(CliError::usage("--day needs --id and --hours, and --concrete-f needs --day")),
    };
    let stations =
        items(field(&table, "stations")).iter().filter(|station| used.contains(&text(field(station, "station"))));
    let stations = stations.map(|station| match id {
        Some(_) => station.clone(),
        None => Json::obj(SUMMARY.iter().map(|key| (*key, field(station, key).clone())).collect()),
    });
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(["last_evidence_us", "credit", "source", "year"].map(|key| (key, field(&table, key).clone())));
    output.extend([
        ("plants", Json::Arr(shown_plants)),
        ("stations", Json::Arr(stations.collect())),
        ("day", day),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::TwinWeather(JsonDocument(Json::obj(output))))
}
