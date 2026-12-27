//! Which company controlled each US cement plant, and since when (plan §44.49, BD-136).
//!
//! `tools/twin/owners_table.py` reads MSHA's history of controllers and operators, puts it beside the sales that the
//! U.S. Geological Survey tells of, and writes `archive/twin/owners.json`, which is compiled in. The program answers
//! the same questions, and `tests/twin_owners.rs` holds both to the same answers. Days are compared as they are
//! written, year first.

use super::binding::date;
use super::plants::{field, items, text};
use super::shock::whole;
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_core::ids::{IdMint, Source};
use fconc_core::time::CalendarRef;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

const TABLE: &str = include_str!("../../../../archive/twin/owners.json");
const LIMITATION: &str = "This is who stood behind the operator of a plant by MSHA's records of mine safety. It is no register of shares or titles, and it says nothing about market power. Four things to expect. (1) Late days: of 146 changes of owner in the sales of plants and companies that USGS tells of, 101 stand within 31 days of its time and 8 nowhere; of 13 in the sales of a partner's share, 9 nowhere (`record`). After Cemex bought Southdown at the end of September 2000, eight of the twelve plants stand under Southdown until some time in 2001 or 2002; Evansville stands under Scancem 17 months too long, and Argos's plants under Summit a year too early. (2) New names over old ones: a company bears the name that it has today or had last. LaSalle stands under Eagle Materials from the beginning, though Eagle was split off from Centex in 2004, and operators called Amrize had another name before 2025. (3) One owner where there were two: half of Ash Grove's plant at Midlothian was another company's until 2003, half of LaSalle until 2004, half of Hawaiian Cement until 1997, and a quarter of the Kosmos plant Buzzi's until 2020; MSHA has the partner alone, and at Hawaiian Cement it has MDU also before 1995, when MDU owned nothing of it. A plant that was leased stands under the company that ran it (Medley 1988 to 1994). (4) Not always the company at the top: three plants stand under Cimenteries CBR until 1999 and 2000, which was Heidelberg's, Thomaston under C D N - USA until 2007, though USGS has it as Cementos Portland's in 1999, and Catskill and Hagerstown under St Lawrence Cement until the end of 2007, though most of it was Holcim's. Nothing before 1994 was compared with USGS. Victorville has two numbers since 2007, for its kiln and for its mills, and counts as two plants. `plant_to` is mostly the day on which MSHA wrote a plant off, sometimes years after it closed. Where the controller was a person, the name is left out.";

/// The first three fields of a plant, by which every list names it.
const NAMED: [&str; 3] = ["msha_id", "name", "state"];
const SPELL: [&str; 4] = ["from", "to", "controller", "operator"];
/// What stands for a controller who was a person.
const PERSON: &str = "(a person)";

/// Whether a day lies between two that may be open.
fn covers(first: &Json, last: &Json, day: &str) -> bool {
    let known = |end: &Json| if let Json::Str(end) = end { Some(end.clone()) } else { None };
    known(first).is_none_or(|first| first.as_str() <= day) && known(last).is_none_or(|last| day <= last.as_str())
}

fn named(plant: &Json) -> Vec<(&'static str, Json)> {
    NAMED.map(|key| (key, field(plant, key).clone())).to_vec()
}

/// The companies behind a name of MSHA's: the name itself, unless the table knows better.
fn behind<'a>(table: &'a Json, controller: &'a str) -> Vec<&'a str> {
    field(table, "companies")
        .get(controller)
        .map_or_else(|| vec![controller], |names| items(names).iter().map(text).collect())
}

/// A spell of the table as an object.
fn spelled(table: &Json, spell: &Json) -> Vec<(&'static str, Json)> {
    let companies = behind(table, text(&items(spell)[2])).into_iter().map(Json::str).collect();
    let told = SPELL.into_iter().zip(items(spell).iter().cloned());
    told.chain([("companies", Json::Arr(companies))]).collect()
}

/// Who controlled which plants on a day, the company with most plants first.
fn on(table: &Json, day: &str) -> Json {
    // Two persons are two owners, though neither is named; so a person's entry also has the plant.
    let mut holders: BTreeMap<(&str, &str), Vec<Json>> = BTreeMap::new();
    let mut shared = Vec::new();
    let mut standing = 0;
    let plants = items(field(table, "plants")).iter();
    for plant in plants.filter(|plant| covers(field(plant, "plant_from"), field(plant, "plant_to"), day)) {
        standing += 1;
        let spells = items(field(plant, "spells")).iter().map(items);
        let held: BTreeSet<&str> = spells
            .filter(|spell| covers(&spell[0], &spell[1], day))
            .flat_map(|spell| behind(table, text(&spell[2])))
            .collect();
        for company in &held {
            let at = Json::Arr(NAMED.map(|key| field(plant, key).clone()).to_vec());
            let whose = if *company == PERSON { text(field(plant, "msha_id")) } else { "" };
            holders.entry((*company, whose)).or_default().push(at);
        }
        if held.len() > 1 {
            let companies = Json::Arr(held.into_iter().map(Json::str).collect());
            shared.push(Json::obj([named(plant), vec![("companies", companies)]].concat()));
        }
    }
    let mut holders: Vec<((&str, &str), Vec<Json>)> = holders.into_iter().collect();
    // The map gave them in the order of their names, which stays among companies with as many plants.
    holders.sort_by_key(|(_, at)| Reverse(at.len()));
    let company = |((name, _), at): ((&str, &str), Vec<Json>)| {
        Json::obj(vec![("company", Json::str(name)), ("plants", whole(at.len() as i64)), ("at", Json::Arr(at))])
    };
    Json::obj(vec![
        ("day", Json::str(day)),
        ("plants", whole(standing)),
        ("companies", Json::Arr(holders.into_iter().map(company).collect())),
        ("shared", Json::Arr(shared)),
    ])
}

/// One plant with its spells, and the sales that USGS tells of there beside MSHA's days.
fn one(table: &Json, id: &str) -> Result<(Json, Json), CliError> {
    let Some(plant) = items(field(table, "plants")).iter().find(|plant| text(field(plant, "msha_id")) == id) else {
        let why = field(table, "no_plant").get(id).map_or_else(
            || "fconc twin owners and fconc twin plants list the plants".to_owned(),
            |why| format!("it was left out of this table: {}", text(why)),
        );
        return Err(CliError::usage(format!("MSHA's number {id:?} is no cement plant here; {why}")));
    };
    let Json::Obj(fields) = plant else { panic!("the compiled table of owners holds plants as objects") };
    let shown = fields.iter().map(|(key, value)| {
        let spells = || Json::Arr(items(value).iter().map(|spell| Json::obj(spelled(table, spell))).collect());
        (key.clone(), if key == "spells" { spells() } else { value.clone() })
    });
    let mut sales = Vec::new();
    for deal in items(field(field(table, "checks"), "deals")) {
        for at in items(field(deal, "plants")).iter().filter(|at| text(field(at, "msha_id")) == id) {
            let told = ["what", "part", "from", "to", "usgs", "done"].map(|key| (key, field(deal, key).clone()));
            let found = ["msha_has", "days", "there_before"].map(|key| (key, field(at, key).clone()));
            sales.push(Json::obj(told.into_iter().chain(found).collect()));
        }
    }
    Ok((Json::Obj(shown.collect()), Json::Arr(sales)))
}

/// Every spell in which a company with these letters in its name controlled or ran a plant.
fn held(table: &Json, sought: &str) -> Result<Json, CliError> {
    let small = sought.to_lowercase();
    if small.trim().chars().count() < 3 {
        return Err(CliError::usage("--company takes at least three letters of a name"));
    }
    let mut found = Vec::new();
    for plant in items(field(table, "plants")) {
        for spell in items(field(plant, "spells")) {
            let (controller, operator) = (text(&items(spell)[2]), text(&items(spell)[3]));
            let mut names = behind(table, controller).into_iter().chain([controller, operator]);
            if names.any(|name| name.to_lowercase().contains(&small)) {
                found.push(Json::obj([named(plant), spelled(table, spell)].concat()));
            }
        }
    }
    if found.is_empty() {
        return Err(CliError::usage(format!(
            "No company in this table has {sought:?} in its name; names are those of today, so try a later one"
        )));
    }
    Ok(Json::Arr(found))
}

pub(super) fn owners(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["as-of", "id", "company"], &[])?;
    let (day, id, company) = (opts.optional("as-of"), opts.optional("id"), opts.optional("company"));
    if [day, id, company].into_iter().flatten().count() > 1 {
        return Err(CliError::usage("Give one of --as-of, --id and --company"));
    }
    let table = Json::parse(TABLE).expect("the compiled table of owners is JSON");
    let (since, through) = (text(field(&table, "since")), text(field(&table, "through")));
    let day = day.unwrap_or(through);
    let source = IdMint::new(1).and_then(|mut mint| mint.mint::<Source>()).expect("one source has a number");
    if date(CalendarRef::Publisher(source), day).is_none() || day < since || through < day {
        return Err(CliError::usage(format!("--as-of is a day from {since} to {through}, written like {since}")));
    }
    let (plant, sales) = id.map(|id| one(&table, id)).transpose()?.unwrap_or((Json::Null, Json::Null));
    let held = company.map(|company| held(&table, company)).transpose()?;
    let asked_for_a_day = id.is_none() && held.is_none();
    let checks = field(&table, "checks");
    let given = |key: &'static str| (key, field(&table, key).clone());
    Ok(VerbOutput::TwinOwners(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ControllerByMineSafetyRecords")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("since"),
        given("through"),
        ("on", if asked_for_a_day { on(&table, day) } else { Json::Null }),
        ("plant", plant),
        ("sales", sales),
        ("held", held.unwrap_or(Json::Null)),
        ("record", field(checks, "sums").clone()),
        ("counts", if asked_for_a_day { field(checks, "counts").clone() } else { Json::Null }),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
