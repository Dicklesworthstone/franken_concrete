//! What air inspectors recorded at each US cement plant: EPA's public records, selected and never estimated (plan
//! §44.17, BD-106).
//!
//! `tools/twin/air_table.py` builds `archive/twin/air.json` from EPA's ICIS-Air file, and `tools/twin/test_air_table.py`
//! checks it against that. This module only selects from it.

use super::plants::{field, items, selection, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/air.json");
const LIMITATION: &str = "These are the records that EPA, the states and local agencies entered. A violation here is what an agency recorded, not what a court found, and an order may have been settled without admitting anything. Agencies differ in what they test and report, so more records can mean closer watching and not a worse plant. Entries before about 2002 are sparse. EPA gives the result of a stack test but not what was measured. A penalty belongs to its whole case: `sources_in_case` says how many sources, cement plants or not, show the same one, and `nation` counts it once. A plant without a record is not a plant without emissions.";
/// What the short list shows of a plant; `--id` shows the whole record.
const SUMMARY: [&str; 6] = ["msha_id", "name", "state", "evaluations", "test_results", "high_priority"];

pub(super) fn air(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "id"], &[])?;
    let (state, id) = selection(&opts)?;
    let table = Json::parse(TABLE).expect("the compiled table of air records is JSON");
    let all = items(field(&table, "plants"));
    let (mut rules, names) = (Json::Null, field(&table, "rules"));
    let shown: Vec<Json> = if let Some(id) = id {
        let plant = all.iter().find(|plant| text(field(plant, "msha_id")) == id).ok_or_else(|| {
            CliError::usage(format!("No plant has MSHA id {id:?}; run fconc twin air for the ids in this build"))
        })?;
        // The names of the rules that this plant is under.
        let named = items(field(plant, "rules")).iter().map(|code| (text(code), field(names, text(code)).clone()));
        rules = Json::obj(named.collect());
        vec![plant.clone()]
    } else {
        all.iter()
            .filter(|plant| state.is_none_or(|state| text(field(plant, "state")) == state))
            .map(|plant| Json::obj(SUMMARY.iter().map(|key| (*key, field(plant, key).clone())).collect()))
            .collect()
    };
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(["last_evidence_us", "credit", "sources", "nation"].map(|key| (key, field(&table, key).clone())));
    output.extend([("rules", rules), ("plants", Json::Arr(shown)), ("limitation", Json::str(LIMITATION))]);
    Ok(VerbOutput::TwinAir(JsonDocument(Json::obj(output))))
}
