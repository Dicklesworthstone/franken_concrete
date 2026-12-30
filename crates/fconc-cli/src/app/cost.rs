//! What US plants spent to make a ton of cement and a yard of concrete (plan §44.59, BD-146).
//!
//! `tools/twin/cost_table.py` reads the Economic Census and USGS's yearbooks. The table that it writes,
//! `archive/twin/cost.json`, is compiled in, and `tools/twin/test_cost_table.py` checks it. The program answers the same
//! questions, and `tests/twin_cost.rs` holds both to the same words.

use super::plants::{field, items, text};
use super::stock::rows;
use super::{CliError, integer, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/cost.json");
const MOST_TONS: u128 = 1_000_000_000;
const LIMITATION: &str = "The means of two industries in 2022, the last year that the Economic Census has counted, in dollars of that year. No row says what one plant spends. Sales are at the plant's gate, and materials are with the freight to the plant. `left` is not profit: the head office, interest and income taxes still come out of it. Census asks for sales without delivery, yet the pay of the ready-mix producers' own drivers is among the costs, so what is left of a yard may be told too low. Dollars a ton come by two ways that are 7.2% apart, and the truth need not lie between them. `not_made` takes it that a lost ton saves its materials, fuels and electricity and nothing else, and that the price stays as it is; some materials are supplies that a plant buys anyway, and a customer whose ton comes from another plant of the same owner is not lost. Null is a number that Census withheld because it would show one company's. Census filled in part of the numbers itself (`estimated`), some with the mean of the industry, so states look more alike than they are. For 2017 only shares of sales are told, because that year's count fails all three `checks`.";

/// `tons` times a price that the table prints in cents, in whole dollars, half a dollar up.
fn dollars(tons: i128, price: &str) -> Json {
    let cents: i128 = price.replace('.', "").parse().expect("the compiled cost table prints cents");
    Json::Str(((tons * cents + 50) / 100).to_string())
}

/// What so many tons save and lose, by both ways.
fn asked(not_made: &Json, tons: &str) -> Result<Json, CliError> {
    let count = integer(tons, "tons-not-made")?;
    if count == 0 || count > MOST_TONS {
        return Err(CliError::usage(format!("--tons-not-made is from 1 to {MOST_TONS}")));
    }
    let count = i128::try_from(count).expect("a thousand million fits");
    let times = |key: &str| Json::Arr(items(field(not_made, key)).iter().map(|x| dollars(count, text(x))).collect());
    Ok(Json::obj(vec![
        ("tons", Json::str(tons)),
        ("saves_usd", times("saves_usd_per_t")),
        ("loses_usd", times("loses_usd_per_t")),
    ]))
}

pub(super) fn cost(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "tons-not-made"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled cost table is JSON");
    let state = opts.optional("state");
    let states = rows(&table, "states", &[("state", state)]);
    if states.is_empty() {
        return Err(CliError::usage(format!(
            "Census has no cement plant and no ready-mix producer in {:?}; fconc twin cost lists the states",
            state.unwrap_or_default()
        )));
    }
    let given = |key: &'static str| (key, field(&table, key).clone());
    let not_made = field(&table, "not_made");
    let asked = match opts.optional("tons-not-made") {
        Some(tons) => asked(not_made, tons)?,
        None => Json::Null,
    };
    let lost = |key: &'static str| (key, field(not_made, key).clone());
    let not_made =
        Json::obj(vec![lost("price_usd_per_t"), lost("saves_usd_per_t"), lost("loses_usd_per_t"), ("asked", asked)]);
    Ok(VerbOutput::TwinCost(JsonDocument(Json::obj(vec![
        ("scope", Json::str("MeanOfAnIndustry")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("year"),
        given("cement"),
        ("not_made", not_made),
        given("concrete"),
        ("states", Json::Arr(states)),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
