//! Cement that moved by rail between two regions of the United States (plan §44.31, BD-118): the Surface Transportation
//! Board's public sample of the railroads' waybills.
//!
//! `tools/twin/rail_table.py` adds the sample up in `archive/twin/rail.json`, which is compiled in, and
//! `tools/twin/test_rail_table.py` checks it. This module only selects moves and adds their tons.

use super::plants::{field, items, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/rail.json");
const LIMITATION: &str = "This is a sample of the railroads' waybills, weighted up, and no count: `error` is the standard error of the tons beside it. It covers cement that went by rail, about a fifth of the national total. A move is a load with both regions named and one bill from start to end, which is about a third of the tons. The Board names a region only where at least three stations share the traffic, so a missing move or a null year can hide real cement. `to` is where the cement left the train, which is often a terminal, and trucks may have carried it on to another region. `filled` tons are guessed from a waybill's cars because it gives no tons, and `error` does not cover the guess. A region's tons can come from several plants and terminals, and no row says what one of them shipped. Railroads may disguise what a contract pays, and the Board warns that comparing the bills may mislead: a sampled ton is billed at about a quarter more than the railroads themselves reported (`checks.railroads`), so `prices` are not what a shipper paid.";

/// The region that was asked for, by its code or by how its name starts: up to a comma or a hyphen.
fn region<'a>(table: &'a Json, asked: Option<&str>) -> Result<Option<&'a Json>, CliError> {
    let Some(asked) = asked else { return Ok(None) };
    let meant = |row: &&Json| {
        let rest = text(field(row, "name")).strip_prefix(asked);
        text(field(row, "code")) == asked || rest.is_some_and(|rest| rest.is_empty() || rest.starts_with([',', '-']))
    };
    let found: Vec<&Json> = items(field(table, "regions")).iter().filter(meant).collect();
    match found.as_slice() {
        [one] => Ok(Some(one)),
        [] => {
            Err(CliError::usage(format!("No region is called {asked:?}; fconc twin rail lists them under `regions`")))
        }
        several => {
            let names: Vec<&str> = several.iter().map(|row| text(field(row, "name"))).collect();
            Err(CliError::usage(format!("{asked:?} can be {}; give the code of one", names.join(" or "))))
        }
    }
}

/// What the moves shown add up to in one year; null if the Board names none of them that year.
fn added(moves: &[&Json], year: usize) -> Json {
    let named = moves.iter().filter_map(|row| items(field(row, "years"))[year].get("tons"));
    let tons: Vec<u64> = named.map(|tons| text(tons).parse().expect("the compiled rail table holds tons")).collect();
    if tons.is_empty() { Json::Null } else { Json::Str(tons.iter().sum::<u64>().to_string()) }
}

pub(super) fn rail(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["from", "to"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled rail table is JSON");
    let from = region(&table, opts.optional("from"))?;
    let to = region(&table, opts.optional("to"))?;
    let at = |end: Option<&Json>, row: &Json, key: &str| end.is_none_or(|end| field(end, "code") == field(row, key));
    let moves: Vec<&Json> =
        items(field(&table, "moves")).iter().filter(|row| at(from, row, "from") && at(to, row, "to")).collect();
    let years = items(field(&table, "years"));
    // The list of regions is for finding one; an answer about a region leaves it out.
    let all = from.is_none() && to.is_none();
    let given = |key: &'static str| (key, field(&table, key).clone());
    Ok(VerbOutput::TwinRail(JsonDocument(Json::obj(vec![
        ("scope", Json::str("SampledPublic")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("years"),
        ("from", from.cloned().unwrap_or(Json::Null)),
        ("to", to.cloned().unwrap_or(Json::Null)),
        ("moves_tons", Json::Arr((0..years.len()).map(|year| added(&moves, year)).collect())),
        ("moves", Json::Arr(moves.into_iter().cloned().collect())),
        ("regions", if all { field(&table, "regions").clone() } else { Json::Null }),
        given("totals"),
        given("prices"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
