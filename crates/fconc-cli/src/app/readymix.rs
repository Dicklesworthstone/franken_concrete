//! Where concrete is mixed: places with a ready-mix code and a permit in force, from EPA's registry (plan §44.27,
//! BD-114).
//!
//! `tools/twin/readymix_table.py` builds `archive/twin/readymix.json`, and `tools/twin/test_readymix_table.py` counts it
//! again. This module only selects from it, and never adds the places up to a total for the country.

use super::plants::{field, items, selection, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/readymix.json");
const LIMITATION: &str = "This is a list of places, not a count of US ready-mix plants: some plants are missing and some that are here have closed. A place is listed if EPA shows a ready-mix industry code on a permit in force, an entry in operation or an active toxics report. States pass on their permits unequally. Kansas and Louisiana have several places for each establishment that Census counts, because old entries stay open and each portable plant has its own; Wisconsin and Arkansas have a small part of theirs. `states` shows both numbers for each. Some places make blocks, precast pieces or sidewalks, because the code is what the plant or its state wrote down. A null position is one that EPA lacks, puts in another state or gives twice, more than 10 km apart.";

/// Five digits that begin like the counties of a state in the table, and that state.
fn state_of<'a>(county: &str, places: &'a [Json]) -> Option<&'a str> {
    if county.len() != 5 || !county.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let same = |place: &&Json| matches!(&items(place)[1], Json::Str(own) if own[..2] == county[..2]);
    places.iter().find(same).map(|place| text(&items(place)[0]))
}

pub(super) fn readymix(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "county"], &[])?;
    let (state, _) = selection(&opts)?;
    let county = opts.optional("county");
    let table = Json::parse(TABLE).expect("the compiled table of ready-mix places is JSON");
    let (states, places) = (items(field(&table, "states")), items(field(&table, "places")));
    let state = match (state, county) {
        (Some(_), Some(_)) => return Err(CliError::usage("Give --state or --county, not both")),
        (state, None) => state,
        (None, Some(county)) => Some(state_of(county, places).ok_or_else(|| {
            CliError::usage(format!("{county:?} is not the five-digit code of a county, such as 48201"))
        })?),
    };
    let shown: Vec<Json> =
        states.iter().filter(|row| state.is_none_or(|state| text(field(row, "state")) == state)).cloned().collect();
    if shown.is_empty() {
        return Err(CliError::usage("The table has the 50 states, DC and PR; fconc twin readymix lists them"));
    }
    let listed = state.map_or(Json::Null, |state| {
        let wanted = |place: &&Json| {
            let row = items(place);
            text(&row[0]) == state && county.is_none_or(|county| row[1] == Json::str(county))
        };
        Json::Arr(places.iter().filter(wanted).cloned().collect())
    });
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(["last_evidence_us", "credit", "sources", "checks"].map(|key| (key, field(&table, key).clone())));
    output.extend([
        ("states", Json::Arr(shown)),
        ("columns", field(&table, "columns").clone()),
        ("places", listed),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::TwinReadymix(JsonDocument(Json::obj(output))))
}
