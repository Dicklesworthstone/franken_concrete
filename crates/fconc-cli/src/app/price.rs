//! What a ton of cement sold for before delivery, by district and year (plan §44.35, BD-122).
//!
//! `tools/twin/price_table.py` reads USGS's yearbooks. The table that it writes, `archive/twin/price.json`, is compiled
//! in, and `tools/twin/test_price_table.py` checks it. The program answers the same questions, and
//! `tests/twin_price.rs` holds both to the same words.

use super::plants::{field, items, text};
use super::stock::rows;
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/price.json");
const LIMITATION: &str = "`price` is a mean over all customers and kinds of portland and blended cement, white and bagged cement too, in dollars of the year. It leaves out delivery, so nobody could buy at it on a site. USGS calls it an indicator, good to half a dollar or a dollar at best. A district is where the plant or terminal stands that sold the cement, not where it was used. Imported cement is in it, at the terminal's price, where USGS could tell the district, and no row says what one plant charged. The last year has been printed once only: USGS changed 12 of 376 prices by more than 1% when it printed them again (`checks.revised`). `at_odds` lists rows in which USGS's numbers contradict each other. `freight_from_sea` has the rates and the faults of fconc twin route: grain's rates for trucks and barges, and no charge of a terminal. That districts far from a seaport were dearer in the mean of all years (`checks.sea`) was seen in this table before it was tested, was weak while the kilns were full, and does not prove that imports hold prices down.";

pub(super) fn price(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["district", "year"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled price table is JSON");
    let (district, year) = (opts.optional("district"), opts.optional("year"));
    let districts = rows(&table, "districts", &[("name", district)]);
    if districts.is_empty() {
        return Err(CliError::usage(format!(
            "No district is called {:?}; fconc twin price lists them under `districts`",
            district.unwrap_or_default()
        )));
    }
    let years: Vec<&str> = items(field(&table, "nation")).iter().map(|row| text(field(row, "year"))).collect();
    let (first, last) = (years.first().copied().unwrap_or(""), years.last().copied().unwrap_or(""));
    if year.is_some_and(|year| !years.contains(&year)) {
        return Err(CliError::usage(format!("--year is from {first} to {last}")));
    }
    // Without a question, the last year of every district.
    let year = if district.is_none() { year.or(Some(last)) } else { year };
    let found = rows(&table, "rows", &[("district", district), ("year", year)]);
    let given = |key: &'static str| (key, field(&table, key).clone());
    Ok(VerbOutput::TwinPrice(JsonDocument(Json::obj(vec![
        ("scope", Json::str("MeanValueBeforeDelivery")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        ("districts", Json::Arr(districts)),
        given("nation"),
        ("rows", Json::Arr(found)),
        given("at_odds"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
