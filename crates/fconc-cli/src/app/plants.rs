//! The US cement plants in this build: public records, selected and never estimated (plan §44.13, BD-102).
//!
//! `tools/twin/plant_table.py` builds `archive/twin/plants.json` from the archived MSHA and EPA files, and
//! `tools/twin/test_plant_table.py` checks it against them. This module only selects from it.

use super::{CliError, Options, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/plants.json");
const LIMITATION: &str = "Mill hours are activity, not output, and no plant's clinker or cement output is public. Distances are straight lines over the ground, a lower bound on any road. A kiln that is `observed` reported cement-process CO2 to EPA for 2023; `none reported` is not proof that a plant has none. A `disputed` position is one where MSHA and EPA disagree by more than 5 km, and `position_doubt_m` says by how much. `co2_per_clinker` describes a USGS district or the country and none of the plants. A rise in `co2_by_year_t` can be a new CO2 monitor and not more clinker, and a stack is not always one kiln.";
/// What the short list shows of a plant; `--id` shows the whole record.
const SUMMARY: [&str; 13] = [
    "msha_id",
    "name",
    "operator",
    "state",
    "county",
    "latitude",
    "longitude",
    "position",
    "position_doubt_m",
    "status",
    "shown_as",
    "kiln",
    "co2_2023_t",
];

pub(super) fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("the compiled table has no {key}"))
}

pub(super) fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("the compiled table should hold a list here") };
    items
}

pub(super) fn text(value: &Json) -> &str {
    let Json::Str(text) = value else { panic!("the compiled table should hold text here") };
    text
}

/// Every other plant with its distance in metres, nearest first. The distance is null for two ids in one spot,
/// where one of the two published positions must be wrong; those come first.
fn neighbours(table: &Json, id: &str) -> Vec<Json> {
    let distances = field(table, "distances_m");
    let (ids, rows) = (items(field(distances, "between")), items(field(distances, "rows")));
    let me = ids.iter().position(|other| text(other) == id).expect("every plant is in the distance table");
    let mut found: Vec<(Option<u64>, &str)> = ids
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != me)
        .map(|(other, name)| {
            let metres = match &items(&rows[me.max(other)])[me.min(other)] {
                Json::Null => None,
                metres => Some(text(metres).parse().expect("whole metres")),
            };
            (metres, text(name))
        })
        .collect();
    found.sort_unstable();
    found
        .into_iter()
        .map(|(metres, name)| {
            Json::obj(vec![
                ("msha_id", Json::str(name)),
                ("metres", metres.map_or(Json::Null, |metres| Json::Str(metres.to_string()))),
            ])
        })
        .collect()
}

/// `--state` or `--id` or neither, as both twin tables take them.
pub(super) fn selection<'a>(opts: &'a Options) -> Result<(Option<&'a str>, Option<&'a str>), CliError> {
    let (state, id) = (opts.optional("state"), opts.optional("id"));
    if state.is_some() && id.is_some() {
        return Err(CliError::usage("Give --state or --id, not both"));
    }
    if let Some(state) = state
        && !(state.len() == 2 && state.bytes().all(|byte| byte.is_ascii_uppercase()))
    {
        return Err(CliError::usage("--state takes a two-letter code in capitals, such as TX"));
    }
    Ok((state, id))
}

pub(super) fn plants(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "id"], &[])?;
    let (state, id) = selection(&opts)?;
    let table = Json::parse(TABLE).expect("the compiled plant table is JSON");
    let all = items(field(&table, "plants"));
    let mut selected: Vec<Json> = all
        .iter()
        .filter(|plant| state.is_none_or(|state| text(field(plant, "state")) == state))
        .map(|plant| Json::obj(SUMMARY.iter().map(|key| (*key, field(plant, key).clone())).collect()))
        .collect();
    let mut nearest = Json::Null;
    if let Some(id) = id {
        let plant = all.iter().find(|plant| text(field(plant, "msha_id")) == id).ok_or_else(|| {
            CliError::usage(format!("No plant has MSHA id {id:?}; run fconc twin plants for the ids in this build"))
        })?;
        selected = vec![plant.clone()];
        nearest = Json::Arr(neighbours(&table, id));
    }
    // USGS's districts of the state asked for, or the one that counts this plant's kiln report.
    let holds = |row: &Json, key: &str, value: &str| items(field(row, key)).iter().any(|item| text(item) == value);
    let districts = items(field(&table, "districts")).iter().filter(|row| match id {
        Some(id) => holds(row, "reported_by", id),
        None => state.is_none_or(|state| holds(row, "states", state)),
    });
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(["last_evidence_us", "sources"].map(|key| (key, field(&table, key).clone())));
    output.extend([
        ("plants_in_table", Json::Str(all.len().to_string())),
        ("plants", Json::Arr(selected)),
        ("nearest", nearest),
        ("nation", field(&table, "nation").clone()),
        ("districts", Json::Arr(districts.cloned().collect())),
        ("kilns_closed", field(&table, "kilns_closed").clone()),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::TwinPlants(JsonDocument(Json::obj(output))))
}
