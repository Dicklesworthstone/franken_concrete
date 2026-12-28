//! Where cement comes ashore in the US, and which ships lay there in 2023 (plan §44.58, BD-145).
//!
//! `tools/twin/docks_table.py` builds `archive/twin/docks.json` from the Corps of Engineers' list of docks, a year of
//! ship tracks and customs' tons, and `tools/twin/test_docks_table.py` checks it. This module only selects from it.

use super::plants::{field, items, selection, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/docks.json");
const LIMITATION: &str = "The tracks do not say what a ship carried or whether it was unloaded. `cement_ships` counts only those that surely came for cement, so at a dock that takes other goods too it is too low, and beside the tons that customs counted it shows a part. Barges send nothing and are missing, and so is a ship that no receiver heard. A call belongs to the listed dock nearest to the ship. What silos hold and how fast a ship is unloaded come from the Corps of Engineers' surveys, most without a date and some decades old; null means that they do not say. The ships landed far less in an hour than these surveys say; tons_an_hour has what nine of them did. A dock is missing if neither the Corps' words nor its owner's name nor ships built for cement point to it, so no district's docks are complete. NOAA publishes the tracks for coastal and ocean planning, not for navigation.";
/// What the list shows of a dock; `--id` shows the whole record.
const SUMMARY: [&str; 15] = [
    "id",
    "name",
    "state",
    "town",
    "latitude",
    "longitude",
    "depth_ft",
    "district",
    "known_by",
    "takes",
    "silos_hold",
    "unloads_an_hour",
    "cargo_ships",
    "cement_ships",
    "hours_at_the_dock",
];

pub(super) fn docks(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "id"], &[])?;
    let (state, id) = selection(&opts)?;
    let table = Json::parse(TABLE).expect("the compiled table of docks is JSON");
    let all = items(field(&table, "docks"));
    let shown: Vec<Json> = match id {
        Some(id) => vec![
            all.iter()
                .find(|dock| text(field(dock, "id")) == id)
                .ok_or_else(|| CliError::usage(format!("No dock has id {id:?}; run fconc twin docks for the ids")))?
                .clone(),
        ],
        None => all
            .iter()
            .filter(|dock| state.is_none_or(|state| text(field(dock, "state")) == state))
            .map(|dock| Json::obj(SUMMARY.iter().map(|key| (*key, field(dock, key).clone())).collect()))
            .collect(),
    };
    // A customs district is shown with every dock that it has, also those in another state.
    let districts = items(field(&table, "districts"))
        .iter()
        .filter(|district| shown.iter().any(|dock| field(dock, "district") == field(district, "name")))
        .cloned()
        .collect();
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(
        ["last_evidence_us", "credit", "sources", "year", "ships"].map(|key| (key, field(&table, key).clone())),
    );
    output.extend([
        ("docks_in_table", Json::Str(all.len().to_string())),
        ("docks", Json::Arr(shown)),
        ("districts", Json::Arr(districts)),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::TwinDocks(JsonDocument(Json::obj(output))))
}
