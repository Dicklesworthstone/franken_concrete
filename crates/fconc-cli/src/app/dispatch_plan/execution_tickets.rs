//! Explicit ticket terms and independent actual-event readings for physical route execution.

use super::{CliError, Json, JsonDocument, VerbOutput, count, instant, s, simulation, string};
use fconc_core::blake3::hash_domain;
use fconc_core::conduct::{AnchorEvent, ClockAnchor, DischargeTerm, LoadClock, LoadReading, TermSource};
use fconc_core::dispatch::simulation::LoadKey;
use fconc_core::dispatch::simulation::tickets::{
    Check, Prediction, Readings, ReleaseForecast, Stage, Ticket, TicketSet,
};
use fconc_core::dispatch::tickets::{Assessment, Contact};
use fconc_core::ids::{IdMint, RuleEdition, Source};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::Interval;
use std::collections::BTreeMap;

pub(super) const INPUT_SCHEMA: &str = "fconc.dispatch.simulate.ticketed.v1";
const OUTPUT_SCHEMA: &str = "fconc.dispatch.simulate.ticketed.report.v1";
pub(super) const CONDUCT_SCOPE: &str = "TimingCapacityAndSuppliedDischargeTerms";

pub(super) struct Prepared {
    pub(super) simulation: simulation::Prepared,
    pub(super) tickets: TicketSet,
}

fn invalid(detail: impl Into<String>) -> CliError {
    CliError::domain(RefusalCode::DischargeTermUnmet, detail.into())
}

fn optional<T: TryFrom<u64>>(row: &Json, name: &str) -> Result<Option<T>, CliError> {
    match s::required(row, name)? {
        Json::Null => Ok(None),
        value => T::try_from(count(value, name)?)
            .map(Some)
            .map_err(|_| invalid(format!("{name} exceeds its supported range"))),
    }
}

fn counter(row: &Json, name: &str) -> Result<u32, CliError> {
    optional(row, name)?.ok_or_else(|| invalid(format!("{name} requires an explicit counter")))
}

fn readings(value: &Json) -> Result<Option<Readings>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    s::object(value, "actual event readings", &["departure_revs", "arrival_revs", "discharge_revs"])?;
    Ok(Some(Readings {
        departure_revs: counter(value, "departure_revs")?,
        arrival_revs: counter(value, "arrival_revs")?,
        discharge_revs: counter(value, "discharge_revs")?,
    }))
}

fn forecast(value: &Json) -> Result<Option<ReleaseForecast>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    s::object(value, "release turn forecast", &["to_discharge_revs", "stated_anchor_revs"])?;
    Ok(Some(ReleaseForecast {
        to_discharge_revs: counter(value, "to_discharge_revs")?,
        stated_anchor_revs: optional(value, "stated_anchor_revs")?,
    }))
}

fn contact(value: &Json) -> Result<Contact, CliError> {
    match value {
        Json::Str(label) if label == "batch_start" => Ok(Contact::FreshBatchStart),
        Json::Obj(_) => {
            s::object(value, "fixed first contact", &["at_us"])?;
            Ok(Contact::Observed(instant(value, "at_us")?))
        }
        _ => Err(invalid("first_contact requires batch_start or a fixed at_us object")),
    }
}

fn ticket(row: &Json, mint: &mut IdMint) -> Result<Ticket, CliError> {
    let source = match string(row, "source")?.as_str() {
        "purchaser" => TermSource::Purchaser,
        "producer-set" => TermSource::ProducerSet,
        "specification" => TermSource::Specification(mint.mint::<Source>()?),
        _ => return Err(invalid("ticket source must be purchaser, producer-set or specification")),
    };
    let clock = match string(row, "anchor")?.as_str() {
        "first-contact" => ClockAnchor::FirstContact,
        "departed" => ClockAnchor::Stated(AnchorEvent::Departed),
        "arrived" => ClockAnchor::Stated(AnchorEvent::Arrived),
        "pour-started" => ClockAnchor::Stated(AnchorEvent::PourStarted),
        _ => return Err(invalid("unrecognized ticket clock origin")),
    };
    let assessment = match string(row, "assessment")?.as_str() {
        "start" => Assessment::Start,
        "finish" => Assessment::Finish,
        _ => return Err(invalid("assessment must name start or finish; only start is executable in this mode")),
    };
    let valid = Interval::new(instant(row, "valid_from_us")?, instant(row, "valid_until_us")?)
        .map_err(|_| invalid("ticket validity must be nonempty"))?;
    let term = DischargeTerm::new(
        source,
        mint.mint::<RuleEdition>()?,
        valid,
        clock,
        optional(row, "limit_min")?,
        optional(row, "limit_revs")?,
    )
    .map_err(|error| CliError::domain(error.code, error.reason))?;
    Ok(Ticket {
        term,
        edition: string(row, "edition")?,
        assessment,
        contact: contact(s::required(row, "first_contact")?)?,
        readings: readings(s::required(row, "readings")?)?,
        release_forecast: forecast(s::required(row, "release_forecast")?)?,
    })
}

pub(super) fn prepare(doc: &Json, input_digest: &str) -> Result<Prepared, CliError> {
    s::object(doc, "ticketed route simulation", &["schema", "simulation", "tickets"])?;
    if string(doc, "schema")? != INPUT_SCHEMA {
        return Err(CliError::usage(format!("expected {INPUT_SCHEMA}")));
    }
    let simulation = simulation::prepare(s::required(doc, "simulation")?, input_digest)?;
    let mut rows = BTreeMap::new();
    for row in s::array(s::required(doc, "tickets")?, "execution tickets")? {
        s::object(
            row,
            "execution ticket",
            &[
                "pour",
                "load",
                "edition",
                "source",
                "anchor",
                "assessment",
                "valid_from_us",
                "valid_until_us",
                "limit_min",
                "limit_revs",
                "first_contact",
                "readings",
                "release_forecast",
            ],
        )?;
        let key = LoadKey { pour: string(row, "pour")?, load: string(row, "load")? };
        if rows.insert(key, row).is_some() {
            return Err(CliError::usage("duplicate execution ticket for a pour/load"));
        }
    }
    // Scenario-local edition/source IDs follow stable load identity, never input row order.
    let mut mint = IdMint::new(1)?;
    let tickets =
        rows.into_iter().map(|(key, row)| Ok((key, ticket(row, &mut mint)?))).collect::<Result<_, CliError>>()?;
    Ok(Prepared { simulation, tickets })
}

fn number(value: Option<impl ToString>) -> Json {
    value.map_or(Json::Null, |number| Json::Str(number.to_string()))
}

fn event_name(value: AnchorEvent) -> &'static str {
    match value {
        AnchorEvent::Departed => "departed",
        AnchorEvent::Arrived => "arrived",
        AnchorEvent::PourStarted => "pour-started",
    }
}

fn reading(value: LoadReading) -> Json {
    Json::obj(vec![("at_us", Json::Str(value.at.0.to_string())), ("revolutions", number(value.revolutions))])
}

fn clock(value: LoadClock) -> Json {
    Json::obj(vec![
        ("first_contact_us", Json::Str(value.first_contact.0.to_string())),
        (
            "stated",
            value.stated.map_or(Json::Null, |(event, value)| {
                Json::obj(vec![("event", Json::str(event_name(event))), ("reading", reading(value))])
            }),
        ),
    ])
}

fn prediction(value: &Prediction) -> Json {
    Json::obj(vec![
        ("arrival_us", Json::Str(value.arrived.0.to_string())),
        ("discharge_us", Json::Str(value.discharge.0.to_string())),
        ("to_discharge_revs", number(value.to_discharge_revs)),
        ("stated_anchor_revs", number(value.stated_anchor_revs)),
    ])
}

fn check(value: &Check) -> Json {
    let (accepted, margins, refusal, reason) = match value.result {
        Ok(result) => (
            true,
            Json::obj(vec![
                ("physical_age_us", Json::Str(result.physical_age.0.to_string())),
                ("term_age_us", Json::Str(result.term_age.0.to_string())),
                ("term_revolutions", number(result.term_revolutions)),
                ("remaining_us", number(result.remaining_time.map(|value| value.0))),
                ("remaining_revolutions", number(result.remaining_revolutions)),
            ]),
            Json::Null,
            Json::Null,
        ),
        Err(error) => {
            (false, Json::Null, Json::Str(format!("FCONC-REF-{}", error.code.number())), Json::str(error.reason))
        }
    };
    Json::obj(vec![
        ("pour", Json::str(&value.load.pour)),
        ("load", Json::str(&value.load.load)),
        (
            "stage",
            Json::str(match value.stage {
                Stage::Release => "Release",
                Stage::Discharge => "Discharge",
            }),
        ),
        ("at_us", Json::Str(value.at.0.to_string())),
        ("source_event", Json::Str(value.event_index.to_string())),
        ("clock", clock(value.clock)),
        ("reading", reading(value.reading)),
        ("assessment_us", Json::Str(value.assessment_at.0.to_string())),
        ("prediction", value.prediction.as_ref().map_or(Json::Null, prediction)),
        ("accepted", Json::Bool(accepted)),
        ("margins", margins),
        ("refusal", refusal),
        ("reason", reason),
    ])
}

fn declaration(key: &LoadKey, ticket: &Ticket) -> Json {
    let source = match ticket.term.source() {
        TermSource::Purchaser => "purchaser",
        TermSource::ProducerSet => "producer-set",
        TermSource::Specification(_) => "specification",
    };
    let anchor = match ticket.term.clock() {
        ClockAnchor::FirstContact => "first-contact",
        ClockAnchor::Stated(event) => event_name(event),
    };
    Json::obj(vec![
        ("pour", Json::str(&key.pour)),
        ("load", Json::str(&key.load)),
        ("edition", Json::str(&ticket.edition)),
        ("source", Json::str(source)),
        ("anchor", Json::str(anchor)),
        (
            "assessment",
            Json::str(match ticket.assessment {
                Assessment::Start => "start",
                Assessment::Finish => "finish",
            }),
        ),
        ("valid_from_us", Json::Str(ticket.term.valid().start().0.to_string())),
        ("valid_until_us", Json::Str(ticket.term.valid().end().0.to_string())),
        ("limit_min", number(ticket.term.limit_min())),
        ("limit_revs", number(ticket.term.limit_revs())),
        (
            "first_contact",
            match ticket.contact {
                Contact::FreshBatchStart => Json::str("batch_start"),
                Contact::Observed(at) => Json::obj(vec![("at_us", Json::Str(at.0.to_string()))]),
            },
        ),
        (
            "readings",
            ticket.readings.as_ref().map_or(Json::Null, |value| {
                Json::obj(vec![
                    ("departure_revs", Json::Str(value.departure_revs.to_string())),
                    ("arrival_revs", Json::Str(value.arrival_revs.to_string())),
                    ("discharge_revs", Json::Str(value.discharge_revs.to_string())),
                ])
            }),
        ),
        (
            "release_forecast",
            ticket.release_forecast.as_ref().map_or(Json::Null, |value| {
                Json::obj(vec![
                    ("to_discharge_revs", Json::Str(value.to_discharge_revs.to_string())),
                    ("stated_anchor_revs", number(value.stated_anchor_revs)),
                ])
            }),
        ),
    ])
}

fn conduct_fields(tickets: &TicketSet, checks: &[Check]) -> Vec<(&'static str, Json)> {
    vec![
        ("conduct_scope", Json::str(CONDUCT_SCOPE)),
        ("ticket_assessment", Json::str("DischargeStartOnly")),
        ("release_prediction", Json::str("NominalRouteFromActualReleaseWithoutFutureRealizedDisruptions")),
        ("ticket_contracts", Json::Arr(tickets.iter().map(|(key, ticket)| declaration(key, ticket)).collect())),
        ("ticket_checks", Json::Arr(checks.iter().map(check).collect())),
    ]
}

pub(super) fn execution_fields(
    report: &fconc_core::dispatch::simulation::Report,
    strategy: &str,
    tickets: &TicketSet,
    checks: &[Check],
) -> Vec<(&'static str, Json)> {
    let mut fields = simulation::execution_fields(report, strategy);
    let policy = fields.iter_mut().find(|(name, _)| *name == "execution_policy").expect("physical execution policy");
    policy.1 = Json::obj(vec![
        ("strategy", Json::str(strategy)),
        ("same_tick_precedence", Json::str("CompleteThenRevealThenValidateThenCompleteThenAcquire")),
        ("queue_order", Json::str("DeskRankThenPourAndOriginalLoadSequence")),
    ]);
    fields.extend(conduct_fields(tickets, checks));
    fields
}

pub(super) fn run_input(input: s::ScenarioInput) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let prepared = prepare(&input.value, &input.digest.to_hex())?;
    let route = prepared.simulation;
    let report = fconc_core::dispatch::simulation::simulate_with_tickets(
        &route.expanded,
        &route.selection,
        &route.scenario,
        &prepared.tickets,
    )?;
    let degraded = simulation::degraded(report.physical.stop).or(if route.planning_limited {
        Some("The dispatch planner reached its search budget; ticketed results describe only its supplied execution.")
    } else {
        None
    });
    let execution = execution_fields(&report.physical, &route.strategy, &prepared.tickets, &report.checks);
    let digest = hash_domain(OUTPUT_SCHEMA, Json::obj(execution.clone()).encode().as_bytes());
    let mut fields = vec![
        ("schema", Json::str(OUTPUT_SCHEMA)),
        ("scope", Json::str("Sim")),
        ("permission_to_release", Json::Bool(false)),
        ("execution_model", Json::str("DeterministicSuppliedScenario")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("result_digest", Json::Str(digest.to_hex())),
        ("result_digest_domain", Json::str(OUTPUT_SCHEMA)),
        ("planning", route.planning),
    ];
    fields.extend(execution);
    fields.push(("supplied", input.value));
    Ok((VerbOutput::DispatchSimulate(JsonDocument(Json::obj(fields))), degraded))
}
