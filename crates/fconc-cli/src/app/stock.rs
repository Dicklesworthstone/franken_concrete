//! How much cement lay in stock at the end of each month, by district (plan §44.34, BD-121).
//!
//! `tools/twin/stock_table.py` works it out from USGS's yearly counts and monthly reports. The table that it writes,
//! `archive/twin/stock.json`, is compiled in, and `tools/twin/test_stock_table.py` checks it. The program answers the
//! same questions, and `tests/twin_stock.rs` holds both to the same words.

use super::plants::{field, items, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/stock.json");
const LIMITATION: &str = "USGS counts stocks once a year, at its end. The months between are worked out from the clinker made and the cement shipped, and nobody has counted them. What these leave open at the next count (`unexplained`) is spread evenly over the year. If a count is left out, the months on both sides miss it by almost as much as a straight line does (`checks.hidden`), so one month of one year is rough. In a few districts with cold winters the same rise and fall comes back year after year (`season`, `lowest`, `highest`), but an error that comes back each year would look the same, and another way of sharing things out moves it by up to `otherwise` days. The account ends with the last count in the archive: a year further on without one, it was worse than to assume that nothing changed (`checks.ahead`). The stocks are at plants and at terminals assigned to them, some of which are outside the district, and they hold imported cement, which the shipments leave out. So `days` is too high where much imported cement is sold. No row says what one plant held. Masonry cement and what customers store are left out. Whether low stocks make lost clinker cost more sales is not settled (`checks.lost_sales`).";

/// The rows of a list in which each of these keys has the value that was asked for, if one was.
fn rows(table: &Json, list: &str, asked: &[(&str, Option<&str>)]) -> Vec<Json> {
    let fits = |row: &&Json| asked.iter().all(|(key, value)| value.is_none_or(|v| text(field(row, key)) == v));
    items(field(table, list)).iter().filter(fits).cloned().collect()
}

pub(super) fn stock(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["district", "year"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled stock table is JSON");
    let (district, year) = (opts.optional("district"), opts.optional("year"));
    let districts = rows(&table, "districts", &[("name", district)]);
    if districts.is_empty() {
        return Err(CliError::usage(format!(
            "No district is called {:?}; fconc twin stock lists them under `districts`",
            district.unwrap_or_default()
        )));
    }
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
        given("left_out"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
