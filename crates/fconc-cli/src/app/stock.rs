//! How much cement lay in stock at the end of each month, by district (plan §44.34, BD-121).
//!
//! `tools/twin/stock_table.py` works it out from USGS's yearly counts and monthly reports. The table that it writes,
//! `archive/twin/stock.json`, is compiled in, and `tools/twin/test_stock_table.py` checks it. The program answers the
//! same questions, and `tests/twin_stock.rs` holds both to the same words.

use super::plants::{field, items, text};
use super::shock::{half_up, whole};
use super::{CliError, integer, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/stock.json");
const LIMITATION: &str = "USGS counts stocks once a year, at its end. The months between are worked out from the clinker made and the cement shipped, and nobody has counted them. What these leave open at the next count (`unexplained`) is spread evenly over the year. If a count is left out, the months on both sides miss it by almost as much as a straight line does (`checks.hidden`), so one month of one year is rough. In a few districts with cold winters the same rise and fall comes back year after year (`season`, `lowest`, `highest`), but an error that comes back each year would look the same, and another way of sharing things out moves it by up to `otherwise` days. The account ends with the last count in the archive: a year further on without one, it was worse than to assume that nothing changed (`checks.ahead`). The stocks are at plants and at terminals assigned to them, some of which are outside the district, and they hold imported cement, which the shipments leave out. So `days` is too high where much imported cement is sold. No row says what one plant held. Masonry cement and what customers store are left out. Whether low stocks make lost clinker cost more sales is not settled (`checks.lost_sales`). `stopped` is no forecast: shipments and all else stay as they were, so the whole loss comes out of the stock, while in the past about half as much as was lost was shipped less, and more may come from elsewhere. A kiln is taken to have made an equal share of what its district made that month, though USGS's number of kilns has some in it that stood all year. `least` is a worked-out month too, and the most extreme one, so a few days under it mean little.";

/// The rows of a list in which each of these keys has the value that was asked for, if one was.
pub(super) fn rows(table: &Json, list: &str, asked: &[(&str, Option<&str>)]) -> Vec<Json> {
    let fits = |row: &&Json| asked.iter().all(|(key, value)| value.is_none_or(|v| text(field(row, key)) == v));
    items(field(table, list)).iter().filter(fits).cloned().collect()
}

fn number(value: &Json) -> i64 {
    text(value).parse().expect("the compiled stock table holds whole numbers here")
}

/// A number that the table holds with decimals, without its point.
fn digits(value: &Json) -> i64 {
    text(value).replace('.', "").parse().expect("the compiled stock table holds decimals here")
}

/// The stock of a real year if some of the district's kilns had stood still in some of its months.
fn stopped(table: &Json, district: &str, kilns: &str, from: &str, months: &str) -> Result<Json, CliError> {
    let asked = from.split_once('-').and_then(|(year, month)| {
        let first = (1..=12_i64).find(|n| format!("{n:02}") == month)?;
        let of_that = |row: &&Json| text(field(row, "district")) == district && text(field(row, "year")) == year;
        items(field(table, "years")).iter().find(of_that).map(|row| (row, first))
    });
    let Some((row, first)) = asked else {
        return Err(CliError::usage(format!(
            "--from is a month such as 2023-03, of a year that fconc twin stock --district {district:?} lists"
        )));
    };
    let within = |given: &str, name: &str, most: i64| {
        let found = i64::try_from(integer(given, name)?).ok().filter(|n| (1..=most).contains(n));
        found.ok_or_else(|| CliError::usage(format!("--{name} is from 1 to {most} here")))
    };
    let of = number(field(row, "kilns"));
    let (kilns, months) = (within(kilns, "kilns", of)?, within(months, "months", 13 - first)?);
    // What a district grinds from others' clinker would still have come, so a kiln's own yield is the usual one at most.
    let usual = digits(field(field(field(table, "checks"), "cement_per_clinker"), "median"));
    let (ratio, shipped) = (digits(field(row, "cement_per_clinker")).min(usual), number(field(row, "shipped")));
    let days_of_the_year = if number(field(row, "year")) % 4 == 0 { 366 } else { 365 };
    let least = items(field(table, "districts")).iter().find(|d| text(field(d, "name")) == district);
    let least = least.map(|d| digits(&items(field(d, "least"))[0])).expect("every district has a lowest stock");
    let (before, made) = (items(field(row, "stock")), items(field(row, "clinker_made")));
    let (mut stock, mut days) = (vec![before[0].clone()], vec![items(field(row, "days"))[0].clone()]);
    let (mut clinker, mut cement, mut under, mut empty) = (0, 0, Json::Null, Json::Null);
    let ends = &items(field(table, "ends"))[1..];
    for (((month, end), held), made) in (1..).zip(ends).zip(&before[1..]).zip(made) {
        if (first..first + months).contains(&month) {
            clinker += number(made) * kilns;
        }
        cement = half_up(clinker * ratio, of * 1000);
        let left = number(held) - cement;
        let tenths = half_up(left * days_of_the_year * 10, shipped);
        if tenths < least && under == Json::Null {
            under = end.clone();
        }
        if left <= 0 && empty == Json::Null {
            empty = end.clone();
        }
        stock.push(whole(left));
        let sign = if tenths < 0 { "-" } else { "" };
        days.push(Json::Str(format!("{sign}{}.{}", tenths.abs() / 10, tenths.abs() % 10)));
    }
    Ok(Json::obj(vec![
        ("kilns", whole(kilns)),
        ("of", whole(of)),
        ("from", Json::str(from)),
        ("months", whole(months)),
        ("clinker_lost", whole(half_up(clinker, of))),
        ("cement_lost", whole(cement)),
        ("stock", Json::Arr(stock)),
        ("days", Json::Arr(days)),
        ("under_least", under),
        ("empty", empty),
    ]))
}

pub(super) fn stock(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["district", "year", "kilns", "from", "months"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled stock table is JSON");
    let (district, year) = (opts.optional("district"), opts.optional("year"));
    let districts = rows(&table, "districts", &[("name", district)]);
    if districts.is_empty() {
        return Err(CliError::usage(format!(
            "No district is called {:?}; fconc twin stock lists them under `districts`",
            district.unwrap_or_default()
        )));
    }
    let (kilns, from, months) = (opts.optional("kilns"), opts.optional("from"), opts.optional("months"));
    let still = match (district, kilns, from) {
        (Some(name), Some(kilns), Some(from)) if year.is_none() => {
            Some(stopped(&table, name, kilns, from, months.unwrap_or("1"))?)
        }
        (_, None, None) if months.is_none() => None,
        _ => {
            return Err(CliError::usage(
                "--kilns goes with --district and --from, --months with --kilns, and --year with none of them",
            ));
        }
    };
    let year = year.or(from.and_then(|from| from.split_once('-')).map(|(year, _)| year));
    let years = rows(&table, "years", &[("district", district), ("year", year)]);
    if years.is_empty() {
        let known: Vec<&str> = items(field(&table, "years")).iter().map(|row| text(field(row, "year"))).collect();
        let (first, last) = (known.iter().min().unwrap_or(&""), known.iter().max().unwrap_or(&""));
        return Err(CliError::usage(format!(
            "--year is from {first} to {last}, and not one that `left_out` lists for the district"
        )));
    }
    let given = |key: &'static str| (key, field(&table, key).clone());
    let asked = district.is_some() || year.is_some();
    Ok(VerbOutput::TwinStock(JsonDocument(Json::obj(vec![
        ("scope", Json::str("StocksBetweenYearlyCounts")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("ends"),
        ("districts", Json::Arr(districts)),
        ("years", if asked { Json::Arr(years) } else { Json::Null }),
        ("stopped", still.unwrap_or(Json::Null)),
        given("left_out"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
