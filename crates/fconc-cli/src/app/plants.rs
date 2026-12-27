//! The US cement plants in this build: public records, selected and never estimated (plan §44.13, BD-102).
//!
//! `tools/twin/plant_table.py` builds `archive/twin/plants.json` from the archived MSHA and EPA files, and
//! `tools/twin/test_plant_table.py` checks it against them. This module only selects from it.

use super::{CliError, Options, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

pub(super) const TABLE: &str = include_str!("../../../../archive/twin/plants.json");
/// Each kiln's CO2 held against EPA's workbook, and each plant without a kiln report (`tools/twin/kiln_claims.py`;
/// `xtask check-claim` rebuilds the ids).
pub(super) const CLAIMS: &str = include_str!("../../../../archive/twin/kiln_claims.json");
const LIMITATION: &str = "Mill hours are activity, not output, and no plant's clinker or cement output is public. Distances are straight lines over the ground between the points in `stands`, a lower bound on any road. `stands` is where EPA's registry of sites puts the plant, mostly its center, or MSHA's point where EPA has no site; `latitude` and `longitude` are always MSHA's. A kiln that is `observed` reported cement-process CO2 to EPA for 2023; `none reported` is not proof that a plant has none. A `disputed` position is one where MSHA and EPA disagree by more than 5 km, and `position_doubt_m` says by how much. `co2_per_clinker` describes a USGS district or the country and none of the plants. A rise in `co2_by_year_t` can be a new CO2 monitor and not more clinker, and a stack is not always one kiln.";
/// What the short list shows of a plant; `--id` shows the whole record.
const SUMMARY: [&str; 14] = [
    "msha_id",
    "name",
    "operator",
    "state",
    "county",
    "latitude",
    "longitude",
    "position",
    "position_doubt_m",
    "stands",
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
/// where one of the two published positions must be wrong; those come first. No pair of this build is so near.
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

/// What EPA's published workbook says beside the plant's kiln report for 2023: the three gases together, as CO2. Null
/// for a plant without a report. With it comes the time at which the workbook was read.
fn workbook_check(claims: &Json, plant: &Json) -> Option<(Json, i64)> {
    let id = field(plant, "epa").get("E-GGRT").map(|site| text(field(site, "id")));
    let kiln = items(field(claims, "kilns")).iter().find(|kiln| Some(text(field(kiln, "ghgrp_id"))) == id)?;
    let (ids, workbook) = (items(field(kiln, "claims")), field(field(claims, "sources"), "EPA-GHGRP-SUM"));
    let check = Json::obj(vec![
        ("agrees", field(kiln, "agrees").clone()),
        ("workbook_co2e_t", field(kiln, "workbook_t").clone()),
        ("workbook_row", field(kiln, "workbook_row").clone()),
        ("workbook_sha256", field(workbook, "sha256").clone()),
        ("claim", ids[3].clone()),
        ("assessment", ids[4].clone()),
        ("caveat", field(claims, "caveat").clone()),
    ]);
    Some((check, text(field(workbook, "read_at_us")).parse().expect("whole microseconds")))
}

/// How good the search was that found no kiln report for this plant. Null for a plant that sent one.
fn kiln_search(claims: &Json, id: &str) -> Json {
    let none = field(claims, "none_found");
    let claim = items(field(none, "plants")).iter().map(items).find(|pair| text(&pair[0]) == id).map(|pair| &pair[1]);
    claim.map_or(Json::Null, |claim| {
        Json::obj(vec![
            ("plants_found", field(none, "found").clone()),
            ("usgs_plants", field(none, "usgs_plants").clone()),
            ("share_found", field(none, "q").clone()),
            ("claim", claim.clone()),
        ])
    })
}

/// `--state` or `--id` or neither, as both twin tables take them.
pub(super) fn selection(opts: &Options) -> Result<(Option<&str>, Option<&str>), CliError> {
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
    let mut last_evidence: i64 = text(field(&table, "last_evidence_us")).parse().expect("whole microseconds");
    if let Some(id) = id {
        let plant = all.iter().find(|plant| text(field(plant, "msha_id")) == id).ok_or_else(|| {
            CliError::usage(format!("No plant has MSHA id {id:?}; run fconc twin plants for the ids in this build"))
        })?;
        let mut shown = plant.clone();
        let claims = Json::parse(CLAIMS).expect("the compiled kiln claims are JSON");
        let (check, read_at) = workbook_check(&claims, plant).unwrap_or((Json::Null, last_evidence));
        last_evidence = last_evidence.max(read_at);
        if let Json::Obj(fields) = &mut shown {
            fields.push(("co2_2023_check".to_owned(), check));
            fields.push(("kiln_search".to_owned(), kiln_search(&claims, id)));
        }
        selected = vec![shown];
        nearest = Json::Arr(neighbours(&table, id));
    }
    // USGS's districts of the state asked for, or the one that counts this plant's kiln report.
    let holds = |row: &Json, key: &str, value: &str| items(field(row, key)).iter().any(|item| text(item) == value);
    let districts = items(field(&table, "districts")).iter().filter(|row| match id {
        Some(id) => holds(row, "reported_by", id),
        None => state.is_none_or(|state| holds(row, "states", state)),
    });
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend([
        ("last_evidence_us", Json::Str(last_evidence.to_string())),
        ("sources", field(&table, "sources").clone()),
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
