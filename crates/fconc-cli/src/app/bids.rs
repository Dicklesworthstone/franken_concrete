//! What California's highway agency agreed to pay for concrete in place, 1993 to 2026 (plan §44.17, BD-106): awarded
//! bids, selected and never estimated here.
//!
//! `tools/twin/bids_table.py` builds `archive/twin/bids.json` from the rows of Caltrans's contract cost pages, and
//! `tools/twin/test_bids_table.py` checks it against them. This module only selects from it.

use super::plants::{field, items, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/bids.json");
const LIMITATION: &str = "These are winning bids for concrete in place on California's state highways. A price pays for forms, placing, finishing and the contractor's margin as well as the concrete, so it is no price of ready-mix concrete, and bidders may shift money between the items of one contract. Quantities are what the agency expected before the work, not what was placed. Small jobs cost far more per cubic yard than large ones, so compare like sizes. The items within a group change over the years, so follow one item to see a trend. Only items bought by volume are here: piles, barriers and precast pieces are not, nor are items that the agency's list no longer names, except the old concrete pavement. Entries stay as the agency published them even where a unit must be wrong, which can move an average; the median hardly moves. Dollars are not adjusted for inflation.";
/// What the list of all items shows of each; `--item` adds the years and the recent bids.
const SUMMARY: [&str; 4] = ["code", "name", "group", "bids"];

pub(super) fn bids(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["item"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled table of bids is JSON");
    let all = items(field(&table, "items"));
    let code = opts.values.get("item");
    let shown: Vec<Json> = if let Some(code) = code {
        let found: Vec<Json> = all.iter().filter(|item| text(field(item, "code")) == code).cloned().collect();
        if found.is_empty() {
            return Err(CliError::usage(format!("The table has no item {code:?}; fconc twin bids lists them")));
        }
        found
    } else {
        let short = |item: &Json| Json::obj(SUMMARY.iter().map(|key| (*key, field(item, key).clone())).collect());
        all.iter().map(short).collect()
    };
    // The figures over all items, which one item is not compared with.
    let overall = |key: &str| if code.is_some() { Json::Null } else { field(&table, key).clone() };
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(
        ["last_evidence_us", "credit", "source", "first_bid", "last_bid", "bids", "left_out", "recent_from"]
            .map(|key| (key, field(&table, key).clone())),
    );
    output.extend([
        ("groups", overall("groups")),
        ("sizes", overall("sizes")),
        ("items", Json::Arr(shown)),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::TwinBids(JsonDocument(Json::obj(output))))
}
