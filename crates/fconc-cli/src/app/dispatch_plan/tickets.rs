//! Forecast qualification for the ticketed route input and its trace in the public Sim result.
use super::{CliError, Json, count, instant, rows, s, string};
use fconc_core::conduct::{AnchorEvent, ClockAnchor, DischargeTerm, TermSource};
use fconc_core::dispatch::tickets::{Assessment, Contact, Evidence, Material, Summary, Ticket, Turns};
use fconc_core::ids::{IdMint, RuleEdition, Source};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{Interval, Span};
use std::collections::BTreeMap;

fn term(reason: impl Into<String>) -> CliError {
    CliError::domain(RefusalCode::DischargeTermUnmet, reason.into())
}
fn optional<T: TryFrom<u64>>(r: &Json, k: &str) -> Result<Option<T>, CliError> {
    match s::required(r, k)? {
        Json::Null => Ok(None),
        v => T::try_from(count(v, k)?).map(Some).map_err(|_| term(format!("{k} exceeds its supported range"))),
    }
}
fn material(r: &Json) -> Result<(String, Material), CliError> {
    s::object(r, "load ticket evidence", &["load", "first_contact", "turn_forecasts"])?;
    let origin = s::required(r, "first_contact")?;
    let contact = match origin {
        Json::Str(label) if label == "batch_start" => Contact::FreshBatchStart,
        Json::Obj(_) => {
            s::object(origin, "fixed first contact", &["at_us"])?;
            Contact::Observed(instant(origin, "at_us")?)
        }
        _ => return Err(term("first_contact requires batch_start or an object with the fixed at_us")),
    };
    let mut turns = BTreeMap::new();
    for v in s::array(s::required(r, "turn_forecasts")?, "turn forecasts")? {
        s::object(
            v,
            "candidate drum forecast",
            &[
                "route",
                "truck",
                "batch_us",
                "added_site_hold_us",
                "departure_revs",
                "stated_anchor_revs",
                "to_assessment_revs",
            ],
        )?;
        let hold = i64::try_from(count(s::required(v, "added_site_hold_us")?, "added_site_hold_us")?)
            .map_err(|_| term("site hold exceeds i64"))?;
        let key = (string(v, "route")?, string(v, "truck")?, instant(v, "batch_us")?, Span(hold));
        let forecast = Turns {
            departed: optional(v, "departure_revs")?.ok_or_else(|| term("forecast needs departure_revs"))?,
            stated_anchor: optional(v, "stated_anchor_revs")?,
            to_assessment: optional(v, "to_assessment_revs")?
                .ok_or_else(|| term("forecast needs to_assessment_revs"))?,
        };
        if turns.insert(key, forecast).is_some() {
            return Err(term("duplicate turn forecast for a candidate"));
        }
    }
    Ok((string(r, "load")?, Material { contact, turns }))
}

pub(super) fn read(doc: &Json) -> Result<BTreeMap<String, Ticket>, CliError> {
    let mut mint = IdMint::new(1)?;
    let mut tickets = BTreeMap::new();
    let source_rows = doc.get("tickets").ok_or_else(|| term("ticketed input requires one ticket per pour"))?;
    for row in s::array(source_rows, "tickets")? {
        s::object(
            row,
            "ticket",
            &[
                "pour",
                "edition",
                "source",
                "anchor",
                "assessment",
                "valid_from_us",
                "valid_until_us",
                "limit_min",
                "limit_revs",
                "materials",
            ],
        )?;
        let source = match string(row, "source")?.as_str() {
            "purchaser" => TermSource::Purchaser,
            "producer-set" => TermSource::ProducerSet,
            "specification" => TermSource::Specification(mint.mint::<Source>()?),
            _ => return Err(term("expected purchaser, producer-set or specification")),
        };
        let clock = match string(row, "anchor")?.as_str() {
            "first-contact" => ClockAnchor::FirstContact,
            "departed" => ClockAnchor::Stated(AnchorEvent::Departed),
            "arrived" => ClockAnchor::Stated(AnchorEvent::Arrived),
            "pour-started" => ClockAnchor::Stated(AnchorEvent::PourStarted),
            _ => return Err(term("unrecognized ticket clock origin")),
        };
        let assessment = match string(row, "assessment")?.as_str() {
            "start" => Assessment::Start,
            "finish" => Assessment::Finish,
            _ => return Err(term("expected start or finish for assessment")),
        };
        let valid = Interval::new(instant(row, "valid_from_us")?, instant(row, "valid_until_us")?)
            .map_err(|_| term("ticket validity must be nonempty"))?;
        let contract = DischargeTerm::new(
            source,
            mint.mint::<RuleEdition>()?,
            valid,
            clock,
            optional(row, "limit_min")?,
            optional(row, "limit_revs")?,
        )
        .map_err(|e| CliError::domain(e.code, e.reason))?;
        let mut materials = BTreeMap::new();
        for (id, m) in rows(row, "materials", material)? {
            if materials.insert(id, m).is_some() {
                return Err(term("duplicate load history in ticket"));
            }
        }
        let ticket = Ticket { term: contract, edition: string(row, "edition")?, assessment, materials };
        if tickets.insert(string(row, "pour")?, ticket).is_some() {
            return Err(term("duplicate ticket for pour"));
        }
    }
    Ok(tickets)
}

fn optional_number<T: ToString>(n: Option<T>) -> Json {
    n.map_or(Json::Null, |n| Json::Str(n.to_string()))
}

pub(super) fn evidence(v: &Evidence) -> Json {
    let source = match v.term.source() {
        TermSource::Purchaser => "purchaser",
        TermSource::ProducerSet => "producer-set",
        TermSource::Specification(_) => "specification",
    };
    let anchor = match v.term.clock() {
        ClockAnchor::FirstContact => "first-contact",
        ClockAnchor::Stated(AnchorEvent::Departed) => "departed",
        ClockAnchor::Stated(AnchorEvent::Arrived) => "arrived",
        ClockAnchor::Stated(AnchorEvent::PourStarted) => "pour-started",
    };
    Json::obj(vec![
        ("edition", Json::str(&v.edition)),
        ("source", Json::str(source)),
        ("anchor", Json::str(anchor)),
        ("valid_from_us", Json::Str(v.term.valid().start().0.to_string())),
        ("valid_until_us", Json::Str(v.term.valid().end().0.to_string())),
        ("limit_min", optional_number(v.term.limit_min())),
        ("limit_revs", optional_number(v.term.limit_revs())),
        (
            "assessment",
            Json::str(match v.assessment {
                Assessment::Start => "start",
                Assessment::Finish => "finish",
            }),
        ),
        ("first_contact_us", Json::Str(v.contact.0.to_string())),
        ("assessment_us", Json::Str(v.at.0.to_string())),
        ("physical_age_us", Json::Str(v.check.physical_age.0.to_string())),
        ("term_age_us", Json::Str(v.check.term_age.0.to_string())),
        ("term_revolutions", optional_number(v.check.term_revolutions)),
        ("remaining_us", optional_number(v.check.remaining_time.map(Span::micros))),
        ("remaining_revolutions", optional_number(v.check.remaining_revolutions)),
    ])
}

pub(super) fn summary(v: &Summary) -> Json {
    let withheld = v
        .withheld
        .iter()
        .map(|w| {
            Json::obj(vec![
                ("pour", Json::str(&w.identity.0)),
                ("load", Json::str(&w.identity.1)),
                ("alternative", Json::str(&w.identity.2)),
                ("refusal", Json::Str(format!("FCONC-REF-{}", w.error.code.number()))),
                ("reason", Json::str(&w.error.detail)),
            ])
        })
        .collect();
    Json::obj(vec![
        ("admitted", Json::Str(v.admitted.to_string())),
        ("overrun_101", Json::Str(v.overrun.to_string())),
        ("unsupported_102", Json::Str(v.unsupported.to_string())),
        ("withheld", Json::Arr(withheld)),
    ])
}
