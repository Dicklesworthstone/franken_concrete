//! The agreement of 1979 between MSHA and OSHA, read here and by `tools/twin/agreement_table.py` (BD-035).

use fconc_core::gaterec::json::Json;
use fconc_core::jurisdiction::{Activity, Agency, Clause, Facts, NO_FACTS, Side, admits, claim};
use fconc_core::refusal::RefusalCode;
use fconc_core::status::{IndeterminateReason, Tri};

const ANSWERS: &str = include_str!("../../../fixtures/regulatory/jurisdiction_answers.json");
const UNKNOWN: Tri = Tri::Indeterminate(IndeterminateReason::MissingFacts);
const MISSING: Agency = Agency::Indeterminate(IndeterminateReason::MissingFacts);
const OPEN: Agency = Agency::Indeterminate(IndeterminateReason::Classification);

fn word(row: &Json, key: &str) -> Option<String> {
    match row.get(key).unwrap() {
        Json::Null => None,
        Json::Str(text) => Some(text.clone()),
        other => panic!("{key}: {other:?}"),
    }
}

/// Every combination of work, place and side of the stockpile, against the other program's reading.
#[test]
fn both_readings_of_the_agreement_agree() {
    let Json::Arr(rows) = Json::parse(ANSWERS).unwrap() else { panic!("a list") };
    assert_eq!(rows.len(), (Activity::ALL.len() + 1) * 3 * (Side::ALL.len() + 1));
    let mut seen = Vec::new();
    for row in &rows {
        let activity =
            word(row, "activity").map(|word| Activity::ALL.into_iter().find(|kind| kind.wire() == word).unwrap());
        let side = word(row, "work").map(|word| Side::ALL.into_iter().find(|side| side.wire() == word).unwrap());
        let on_mine_property = match row.get("on_mine_property").unwrap() {
            Json::Bool(true) => Tri::Yes,
            Json::Bool(false) => Tri::No,
            _ => UNKNOWN,
        };
        let facts = Facts { activity, on_mine_property, side };
        assert!(!seen.contains(&facts), "{facts:?} is there twice");
        seen.push(facts);
        let wanted = match word(row, "agency").as_deref() {
            Some("MSHA") => Agency::Msha,
            Some("OSHA") => Agency::Osha,
            Some("missing") => MISSING,
            Some("undecided") => OPEN,
            other => panic!("{other:?}"),
        };
        let found = claim(facts);
        assert_eq!(found.agency, wanted, "{facts:?}");
        assert_eq!(found.basis.map(Clause::id).map(str::to_owned), word(row, "clause"), "{facts:?}");
    }
}

#[test]
fn an_owner_or_an_industry_code_is_no_fact() {
    for field in NO_FACTS {
        assert_eq!(admits(field), Err(RefusalCode::JurisdictionFromOwnerOrNaics), "{field}");
    }
    for field in ["name", "activity", "on_mine_property", "work"] {
        assert_eq!(admits(field), Ok(()), "{field}");
    }
}

#[test]
fn an_agency_that_somebody_names_needs_facts() {
    let at = |activity, on_mine_property| claim(Facts { activity, on_mine_property, side: None });
    let plant = at(Some(Activity::ConcretePlant), Tri::Yes);
    assert_eq!(plant.agrees_with(Agency::Osha), Ok(Some(true)));
    assert_eq!(plant.agrees_with(Agency::Msha), Ok(Some(false)));
    // The agreement does not say, so nobody is wrong.
    assert_eq!(at(Some(Activity::CementTerminal), Tri::Yes).agrees_with(Agency::Msha), Ok(None));
    for bare in [at(None, Tri::Yes), at(Some(Activity::CementTerminal), UNKNOWN)] {
        assert_eq!(bare.agrees_with(Agency::Msha), Err(RefusalCode::JurisdictionWithoutBoundary));
    }
}
