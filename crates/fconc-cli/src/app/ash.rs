//! The fly ash of the US power plants in this build: public records, selected and never estimated (plan §44.17,
//! BD-106).
//!
//! `tools/twin/ash_table.py` builds `archive/twin/ash.json` from EIA's Form EIA-923 and EPA's facility registry, and
//! `tools/twin/test_ash_table.py` checks it against them. This module only selects from it.

use super::plants::{field, items, selection, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/ash.json");
const LIMITATION: &str = "`sold` is ash sold for any use. EIA does not ask whether it went into concrete, whether it met ASTM C618 or who bought it, and one year says nothing about the next. A null `main_coal` means the plant burned no coal that year: its ash is from what it did burn (oil, petroleum coke, wood, paper-mill liquor or waste), or it is coal ash of earlier years. Plants below EIA's reporting size are not asked. Positions are EPA's; `metres_from_inventory` and a plant's notes say where EPA contradicts itself.";
/// What the short list shows of a plant; `--id` shows the whole record.
const SUMMARY: [&str; 9] = ["eia_id", "name", "state", "county", "latitude", "longitude", "main_coal", "sold", "total"];

pub(super) fn ash(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "id"], &[])?;
    let (state, id) = selection(&opts)?;
    let table = Json::parse(TABLE).expect("the compiled ash table is JSON");
    let all = items(field(&table, "plants"));
    let chosen = id.map(|id| {
        all.iter().find(|plant| text(field(plant, "eia_id")) == id).ok_or_else(|| {
            CliError::usage(format!("No plant has EIA id {id:?}; run fconc twin ash for the ids in this build"))
        })
    });
    let chosen = chosen.transpose()?;
    // One plant is shown with its own state's totals.
    let state = chosen.map_or(state, |plant| Some(text(field(plant, "state"))));
    let of_state = |key: &str| -> Vec<&Json> {
        let rows = items(field(&table, key)).iter();
        rows.filter(|row| state.is_none_or(|state| text(field(row, "state")) == state)).collect()
    };
    let shown = match chosen {
        Some(plant) => vec![plant.clone()],
        None => of_state("plants")
            .into_iter()
            .map(|plant| Json::obj(SUMMARY.iter().map(|key| (*key, field(plant, key).clone())).collect()))
            .collect(),
    };
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(
        ["last_evidence_us", "credit", "sources", "year", "unit", "asked", "national"]
            .map(|key| (key, field(&table, key).clone())),
    );
    output.extend([
        ("states", Json::Arr(of_state("states").into_iter().cloned().collect())),
        ("plants_in_table", Json::Str(all.len().to_string())),
        ("plants", Json::Arr(shown)),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::TwinAsh(JsonDocument(Json::obj(output))))
}
