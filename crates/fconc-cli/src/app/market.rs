//! Where US cement goes, what is made and what is imported (plan §44.17, BD-106): the U.S. Geological Survey's monthly
//! survey, selected and never estimated here.
//!
//! `tools/twin/market_table.py` builds `archive/twin/market.json` from the archived workbook, and
//! `tools/twin/test_market_table.py` checks it against that. This module only selects from it.

use super::plants::{field, items, selection, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/market.json");
const LIMITATION: &str = "This is what cement makers and importers told USGS they shipped, and it is preliminary: USGS revises it. Importers that take no part in the survey brought in another 1.9 million tons in 2025 by USGS's own estimate, many into southern Texas, so a state's figure can be below what it used. Rows named in `estimated` hold USGS's estimates for companies that did not answer. Clinker is shown by district because USGS shows no single plant. Imports are counted where they cleared customs, which need not be where they were used, and include clinker. `usd_per_t` is value with freight and insurance to the port, before duties, and is no selling price.";
/// What the list of all states shows of each; `--state` adds the months.
const SUMMARY: [&str; 5] = ["state", "estimated", "ytd", "ytd_a_year_before", "change_pct"];

/// The rows of a list that belong to `state`, or all of them. A district of several states belongs to each.
fn rows(of: &Json, key: &str, state: Option<&str>) -> Vec<Json> {
    let belongs = |row: &&Json| {
        let Some(state) = state else { return true };
        match row.get("states") {
            Some(states) => items(states).iter().any(|one| text(one) == state),
            None => matches!(field(row, "state"), Json::Str(one) if one == state),
        }
    };
    items(field(of, key)).iter().filter(belongs).cloned().collect()
}

pub(super) fn market(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state"], &[])?;
    let (state, _) = selection(&opts)?;
    let table = Json::parse(TABLE).expect("the compiled market table is JSON");
    let mut states = rows(&table, "states", state);
    if let Some(state) = state {
        if states.is_empty() && rows(field(&table, "imports"), "by_customs_district", Some(state)).is_empty() {
            return Err(CliError::usage(format!("USGS names no destination or customs district in {state:?}")));
        }
    } else {
        let short = |row: &Json| Json::obj(SUMMARY.iter().map(|key| (*key, field(row, key).clone())).collect());
        states = states.iter().map(short).collect();
    }
    // A table of imports: its customs districts and, unless one state was asked for, the national figures.
    let imports = |key: &str| {
        let all = field(&table, key);
        let mut shown = Vec::new();
        if state.is_none() {
            shown.extend(["month", "ytd", "by_country"].map(|key| (key, field(all, key).clone())));
        }
        shown.push(("by_customs_district", Json::Arr(rows(all, "by_customs_district", state))));
        Json::obj(shown)
    };
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(
        ["last_evidence_us", "credit", "sources", "edition", "unit", "months", "nation"]
            .map(|key| (key, field(&table, key).clone())),
    );
    output.extend([
        ("states", Json::Arr(states)),
        ("destinations", state.map_or(Json::Null, |_| Json::Arr(rows(&table, "destinations", state)))),
        ("clinker_made", Json::Arr(rows(&table, "clinker_made", state))),
        ("shipped_from", Json::Arr(rows(&table, "shipped_from", state))),
        ("imports", imports("imports")),
        ("clinker_imports", imports("clinker_imports")),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::TwinMarket(JsonDocument(Json::obj(output))))
}
