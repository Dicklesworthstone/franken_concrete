//! Whether MSHA or OSHA looks after safety at each workplace of a site, and which limit on silica dust that brings (plan
//! §23.3 ADR-REG-05, §23.7, BD-035).
//!
//! `fconc_core::jurisdiction` reads the agreement that the two agencies made in 1979; its words come from
//! `archive/twin/agreement.json`, which `tools/twin/agreement_table.py` copies out of OSHA's own page. The limits are
//! those of `fconc reg binding`.

use super::binding::silica;
use super::mill::given;
use super::plants::{field, items, text};
use super::{CliError, Json, JsonDocument, VerbOutput, options, scenario as s};
use fconc_core::jurisdiction::{Activity, Agency, Clause, Facts, JurisdictionClaim, Side, admits, claim};
use fconc_core::status::{IndeterminateReason, Tri};

const TABLE: &str = include_str!("../../../../archive/twin/agreement.json");
const SCHEMA: &str = "fconc.reg.jurisdiction.v1";
const MOST_PLACES: usize = 200;
const FIELDS: [&str; 5] = ["name", "activity", "on_mine_property", "work", "agency_named"];
const LIMITATION: &str = "This reads the agreement of 1979 for the facts that you gave, which nobody has checked. It is no decision of an agency: MSHA and OSHA settle doubtful cases themselves, and can agree on another line for a site. A state can run its own program in place of OSHA's under a plan that OSHA approved. The agreement also lets OSHA act on mine property where MSHA has no rule for a hazard. The limits on dust are federal ones, for general industry and for mines; work on a construction site has a rule of its own.";

/// A place as the file tells it.
struct Place<'a> {
    name: &'a str,
    facts: Facts,
    named: Option<Agency>,
}

/// One of a few words, or none if the field is left out or null.
fn one_of<T: Copy>(row: &Json, key: &str, all: &[T], wire: fn(T) -> &'static str) -> Result<Option<T>, CliError> {
    let Some(value) = given(row, key) else { return Ok(None) };
    let word = s::text(value, key)?;
    all.iter().copied().find(|one| wire(*one) == word).map(Some).ok_or_else(|| {
        let words: Vec<&str> = all.iter().map(|one| wire(*one)).collect();
        CliError::usage(format!("{key} is one of {}, not {word:?}", words.join(", ")))
    })
}

const fn agency(agency: Agency) -> &'static str {
    match agency {
        Agency::Msha => "MSHA",
        Agency::Osha => "OSHA",
        Agency::Indeterminate(_) => "Indeterminate",
    }
}

fn place<'a>(row: &'a Json, before: &[Place]) -> Result<Place<'a>, CliError> {
    // Asked first: whoever gives an owner or an industry code should hear why it does not help.
    if let Json::Obj(fields) = row {
        for (key, _) in fields {
            admits(key).map_err(|code| {
                let why = format!(
                    "{key} says nothing about whose rules count: the agreement of 1979 goes by the work and the place. \
                     Take {key} out and tell the activity, and whether the place lies on mine property"
                );
                CliError::domain(code, why)
            })?;
        }
    }
    s::object(row, "places", &FIELDS)?;
    let name = s::text(s::required(row, "name")?, "name")?;
    if name.is_empty() || name.len() > 200 || name.chars().any(char::is_control) {
        return Err(CliError::usage("name needs 1 to 200 bytes that can be printed"));
    }
    if before.iter().any(|other| other.name == name) {
        return Err(CliError::usage(format!("name {name:?} stands there twice")));
    }
    let activity = one_of(row, "activity", &Activity::ALL, Activity::wire)?;
    let side = one_of(row, "work", &Side::ALL, Side::wire)?;
    if side.is_some() && activity.is_some_and(|kind| kind != Activity::ConcretePlant) {
        return Err(CliError::usage(format!(
            "work tells on which side of a concrete plant's stockpile the place lies; {name:?} is no concrete_plant"
        )));
    }
    let on_mine_property = match given(row, "on_mine_property") {
        None => Tri::Indeterminate(IndeterminateReason::MissingFacts),
        Some(Json::Bool(true)) => Tri::Yes,
        Some(Json::Bool(false)) => Tri::No,
        Some(_) => return Err(CliError::usage("on_mine_property is true, false or null")),
    };
    let named = one_of(row, "agency_named", &[Agency::Msha, Agency::Osha], agency)?;
    Ok(Place { name, facts: Facts { activity, on_mine_property, side }, named })
}

/// What must be told before the agreement decides.
fn needs(facts: Facts) -> &'static str {
    if facts.activity.is_none() {
        "what is done there (activity)"
    } else {
        "whether the place lies on mine property (on_mine_property)"
    }
}

fn words(table: &Json, clause: Clause) -> Json {
    let row = items(field(table, "clauses")).iter().find(|row| text(field(row, "id")) == clause.id());
    let row = row.expect("the compiled table has every clause");
    Json::obj(vec![("clause", field(row, "clause").clone()), ("words", field(row, "words").clone())])
}

fn told(place: &Place, of: JurisdictionClaim, table: &Json) -> Result<Json, CliError> {
    let Facts { activity, on_mine_property, side } = place.facts;
    let agrees = match place.named {
        None => None,
        Some(named) => of.agrees_with(named).map_err(|code| {
            CliError::domain(
                code,
                format!(
                    "{:?} is said to be under {}, but the file does not tell {}",
                    place.name,
                    agency(named),
                    needs(place.facts)
                ),
            )
        })?,
    };
    let reason = match of.agency {
        Agency::Indeterminate(reason) => Some(reason),
        Agency::Msha | Agency::Osha => None,
    };
    // A concrete plant on mine property has a line across it, and whoever asks about the plant as a whole should see it.
    let crossed = activity == Some(Activity::ConcretePlant) && side.is_none() && on_mine_property != Tri::No;
    Ok(Json::obj(vec![
        ("name", Json::str(place.name)),
        ("activity", activity.map_or(Json::Null, |kind| Json::str(kind.wire()))),
        (
            "on_mine_property",
            match on_mine_property {
                Tri::Yes => Json::Bool(true),
                Tri::No => Json::Bool(false),
                Tri::Indeterminate(_) => Json::Null,
            },
        ),
        ("work", side.map_or(Json::Null, |side| Json::str(side.wire()))),
        ("agency", Json::str(agency(of.agency))),
        ("reason", reason.map_or(Json::Null, |reason| Json::str(reason.wire()))),
        (
            "needs",
            if reason == Some(IndeterminateReason::MissingFacts) { Json::str(needs(place.facts)) } else { Json::Null },
        ),
        ("basis", of.basis.map_or(Json::Null, |clause| words(table, clause))),
        ("line", if crossed { words(table, Clause::Stockpile) } else { Json::Null }),
        ("agency_named", place.named.map_or(Json::Null, |named| Json::str(agency(named)))),
        ("agrees", agrees.map_or(Json::Null, Json::Bool)),
    ]))
}

/// `fconc reg jurisdiction`.
pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["facts", "valid", "record"], &[])?;
    let source = s::read(opts.required("facts")?)?;
    let file = &source.value;
    s::object(file, "input", &["schema", "places"])?;
    if s::text(s::required(file, "schema")?, "schema")? != SCHEMA {
        return Err(CliError::usage(format!("schema must be {SCHEMA}")));
    }
    let rows = s::array(s::required(file, "places")?, "places")?;
    if rows.is_empty() || rows.len() > MOST_PLACES {
        return Err(CliError::usage(format!("places needs 1 to {MOST_PLACES} rows")));
    }
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let mut places: Vec<Place> = Vec::with_capacity(rows.len());
    for row in rows {
        places.push(place(row, &places)?);
    }
    let claims: Vec<JurisdictionClaim> = places.iter().map(|place| claim(place.facts)).collect();
    let answers = places.iter().zip(&claims).map(|(place, of)| told(place, *of, &table));
    let answers = answers.collect::<Result<Vec<_>, _>>()?;
    let count =
        |wanted: fn(Agency) -> bool| Json::Str(claims.iter().filter(|of| wanted(of.agency)).count().to_string());
    let (valid, record) = (opts.optional("valid"), opts.optional("record"));
    let mut limits = Vec::new();
    if valid.is_some() || record.is_some() {
        for under in [Agency::Msha, Agency::Osha] {
            let rules = silica(under == Agency::Msha, valid, record)?;
            if claims.iter().any(|of| of.agency == under) {
                limits.push(Json::obj(vec![("agency", Json::str(agency(under))), ("rules", rules)]));
            }
        }
    }
    let or_null = |day: Option<&str>| day.map_or(Json::Null, Json::str);
    let from = field(&table, "source");
    Ok(VerbOutput::RegJurisdiction(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(source.digest.to_hex())),
        ("msha", count(|agency| agency == Agency::Msha)),
        ("osha", count(|agency| agency == Agency::Osha)),
        ("open", count(|agency| matches!(agency, Agency::Indeterminate(_)))),
        ("places", Json::Arr(answers)),
        ("valid", or_null(valid)),
        ("record", or_null(record)),
        ("silica", if valid.is_some() { Json::Arr(limits) } else { Json::Null }),
        (
            "agreement",
            Json::obj(vec![
                ("dated", field(&table, "dated").clone()),
                ("url", field(from, "url").clone()),
                ("sha256", field(from, "sha256").clone()),
            ]),
        ),
        ("credit", field(&table, "credit").clone()),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
