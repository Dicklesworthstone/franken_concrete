//! Lossless projections of supplied material history, observations and exact effects.
use super::{CliError, Json};
use fconc_core::conduct::{AnchorEvent, ClockAnchor, DischargeCheck, DischargeTerm, LoadReading, TermSource};
use fconc_core::ids::RuleEditionId;
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::{
    Amount, Application, Authority, Balance, Book, Event, IntakeReceipt, JobCharge, Lot, LotStatus, Operation, Purpose,
    Receipt, WaterReceipt,
};
use fconc_core::units::Rational;
use std::collections::BTreeMap;

fn number(value: impl ToString) -> Json {
    Json::Str(value.to_string())
}

fn optional_number(value: Option<impl ToString>) -> Json {
    value.map_or(Json::Null, number)
}

fn exact(value: Rational) -> Json {
    Json::obj(vec![("numerator", number(value.num())), ("denominator", number(value.den()))])
}

fn amount(value: Amount) -> Json {
    Json::obj(vec![("mass_ug", number(value.mass_ug)), ("physical_water_ug", number(value.physical_water_ug))])
}

fn purpose(value: Purpose) -> &'static str {
    match value {
        Purpose::Reassign => "Reassign",
        Purpose::FreshReuse => "FreshReuse",
        Purpose::Stabilize => "Stabilize",
        Purpose::SecondaryProduct => "SecondaryProduct",
        Purpose::Reclaim => "Reclaim",
        Purpose::Disposal => "Disposal",
        Purpose::WashWater => "WashWater",
    }
}

fn anchor(value: AnchorEvent) -> &'static str {
    match value {
        AnchorEvent::Departed => "departed",
        AnchorEvent::Arrived => "arrived",
        AnchorEvent::PourStarted => "pour-started",
    }
}

fn term(value: DischargeTerm, labels: &BTreeMap<RuleEditionId, (String, String)>) -> Result<Json, CliError> {
    let (source_ref, edition) = labels.get(&value.edition()).ok_or_else(|| {
        CliError::domain(RefusalCode::InfeasibleAction, "stored return assignment has no supplied term identity")
    })?;
    let source = match value.source() {
        TermSource::Purchaser => "purchaser",
        TermSource::ProducerSet => "producer-set",
        TermSource::Specification(_) => "specification",
    };
    let clock = match value.clock() {
        ClockAnchor::FirstContact => "first-contact",
        ClockAnchor::Stated(event) => anchor(event),
    };
    Ok(Json::obj(vec![
        ("source", Json::str(source)),
        ("source_ref", Json::str(source_ref)),
        ("edition", Json::str(edition)),
        ("anchor", Json::str(clock)),
        ("valid_from_us", number(value.valid().start().0)),
        ("valid_until_us", number(value.valid().end().0)),
        ("limit_min", optional_number(value.limit_min())),
        ("limit_revs", optional_number(value.limit_revs())),
    ]))
}

fn reading(value: LoadReading) -> Json {
    Json::obj(vec![("at_us", number(value.at.0)), ("revolutions", optional_number(value.revolutions))])
}

fn stated(value: Option<(AnchorEvent, LoadReading)>) -> Json {
    value.map_or(Json::Null, |(event, value)| {
        Json::obj(vec![
            ("event", Json::str(anchor(event))),
            ("at_us", number(value.at.0)),
            ("revolutions", optional_number(value.revolutions)),
        ])
    })
}

pub(super) fn authority(value: &Authority) -> Json {
    Json::obj(vec![
        ("id", Json::str(&value.id)),
        ("source_load", Json::str(&value.source_load)),
        ("purpose", Json::str(purpose(value.purpose))),
        ("destination", Json::str(&value.destination)),
        ("valid_from_us", number(value.valid.start().0)),
        ("valid_until_us", number(value.valid.end().0)),
        ("max_mass_ug", number(value.max_mass_ug)),
        ("evidence", Json::str(&value.evidence)),
    ])
}

pub(super) fn charge(value: &JobCharge) -> Json {
    Json::obj(vec![
        ("event", Json::str(&value.event)),
        ("source_load", Json::str(&value.source_load)),
        ("job", Json::str(&value.charge.job)),
        ("quanta", number(value.charge.amount.quanta())),
        ("evidence", Json::str(&value.charge.evidence)),
    ])
}

pub(super) fn water(value: &WaterReceipt) -> Json {
    Json::obj(vec![
        ("child", Json::str(&value.child)),
        ("event", Json::str(&value.event)),
        ("source_load", Json::str(&value.source_load)),
        ("job", Json::str(&value.job)),
        ("at_us", number(value.at.0)),
        ("physical_water_ug", number(value.physical_water_ug)),
        ("inflow_evidence", Json::str(&value.inflow_evidence)),
        ("destination", Json::str(&value.destination)),
        ("authority", Json::str(&value.authority)),
        ("output_kind", Json::str("SuppliedWaterHandoff")),
    ])
}

fn discharge(value: DischargeCheck) -> Json {
    Json::obj(vec![
        ("physical_age_us", number(value.physical_age.0)),
        ("term_age_us", number(value.term_age.0)),
        ("term_revolutions", optional_number(value.term_revolutions)),
        ("remaining_us", optional_number(value.remaining_time.map(|span| span.0))),
        ("remaining_revolutions", optional_number(value.remaining_revolutions)),
    ])
}

fn intake(value: &IntakeReceipt) -> Json {
    Json::obj(vec![
        ("lot", Json::str(&value.lot)),
        ("source_load", Json::str(&value.source_load)),
        ("truck", Json::str(&value.truck)),
        ("job", Json::str(&value.job)),
        ("amount", amount(value.amount)),
        ("carrying_cost_quanta", exact(value.carrying_cost.quanta())),
    ])
}

fn receipt(value: &Receipt) -> Json {
    Json::obj(vec![
        ("event", Json::str(&value.event)),
        ("at_us", number(value.at.0)),
        ("consumed", Json::Arr(value.consumed.iter().map(|id| Json::str(id)).collect())),
        ("created", Json::Arr(value.created.iter().map(|id| Json::str(id)).collect())),
        ("received", value.received.as_ref().map_or(Json::Null, intake)),
        ("discharge", value.discharge.map_or(Json::Null, discharge)),
        ("charge", value.charge.as_ref().map_or(Json::Null, charge)),
        ("wash_water", value.wash_water.as_ref().map_or(Json::Null, water)),
    ])
}

pub(super) fn event(value: &Event, application: &Application) -> Json {
    let kind = match &value.operation {
        Operation::Advance => "advance",
        Operation::Receive { .. } => "receive",
        Operation::Observe { .. } => "observe",
        Operation::Split { .. } => "split",
        Operation::Quarantine { .. } => "quarantine",
        Operation::Reassign { .. } => "reassign",
        Operation::Deliver { .. } => "deliver",
        Operation::Transfer { .. } => "transfer",
    };
    let (outcome, refusal, reason, result) = match &application.outcome {
        Ok(value) => ("Recorded", Json::Null, Json::Null, receipt(value)),
        Err(error) => ("Refused", Json::Str(error.code.to_string()), Json::str(&error.detail), Json::Null),
    };
    Json::obj(vec![
        ("id", Json::str(&value.id)),
        ("kind", Json::str(kind)),
        ("at_us", number(value.at.0)),
        ("replayed", Json::Bool(application.replayed)),
        ("observed_at_us", number(application.observed_at.0)),
        (
            "observation",
            application.observation.as_ref().map_or(Json::Null, |(lot, value)| {
                Json::obj(vec![("lot", Json::str(lot)), ("reading", reading(*value))])
            }),
        ),
        ("outcome", Json::str(outcome)),
        ("refusal", refusal),
        ("reason", reason),
        ("receipt", result),
    ])
}

pub(super) fn lot(
    book: &Book,
    value: &Lot,
    labels: &BTreeMap<RuleEditionId, (String, String)>,
) -> Result<Json, CliError> {
    let status = match &value.status {
        LotStatus::Returned => Json::obj(vec![("kind", Json::str("Returned"))]),
        LotStatus::Quarantined => Json::obj(vec![("kind", Json::str("Quarantined"))]),
        LotStatus::Reassigned { order } => {
            Json::obj(vec![("kind", Json::str("Reassigned")), ("order", Json::str(order))])
        }
        LotStatus::Delivered { order } => {
            Json::obj(vec![("kind", Json::str("Delivered")), ("order", Json::str(order))])
        }
        LotStatus::Transferred { purpose: use_kind, destination } => Json::obj(vec![
            ("kind", Json::str("Transferred")),
            ("purpose", Json::str(purpose(*use_kind))),
            ("destination", Json::str(destination)),
            ("output_kind", Json::str("SuppliedMaterialHandoffContribution")),
        ]),
        LotStatus::Consumed { event } => Json::obj(vec![("kind", Json::str("Consumed")), ("event", Json::str(event))]),
    };
    let assignment = value
        .assignment
        .as_ref()
        .map(|assignment| -> Result<Json, CliError> {
            Ok(Json::obj(vec![
                ("order", Json::str(&assignment.order)),
                ("authority", authority(&assignment.authority)),
                ("term", term(assignment.term, labels)?),
                ("stated_anchor", stated(assignment.stated)),
            ]))
        })
        .transpose()?;
    Ok(Json::obj(vec![
        ("id", Json::str(&value.id)),
        ("root", Json::str(&value.root)),
        ("parent", value.parent.as_ref().map_or(Json::Null, |id| Json::str(id))),
        ("created_by", value.created_by.as_ref().map_or(Json::Null, |id| Json::str(id))),
        ("created_at_us", number(value.created_at.0)),
        ("mass_ug", number(value.amount.mass_ug)),
        ("physical_water_ug", number(value.amount.physical_water_ug)),
        ("volume_m3", exact(book.volume_m3(&value.id)?)),
        ("first_contact_us", number(value.first_contact.0)),
        ("fresh_until_us", number(value.fresh_until.0)),
        ("physical_age_at_observation_us", number(book.age(&value.id)?.0)),
        ("reading", reading(value.reading)),
        ("carrying_cost_quanta", exact(value.carrying_cost.quanta())),
        ("status", status),
        ("assignment", assignment.unwrap_or(Json::Null)),
    ]))
}

fn residual(opening: i128, received: i128, active: i128, terminal: i128) -> Result<i128, CliError> {
    opening
        .checked_add(received)
        .and_then(|value| value.checked_sub(active))
        .and_then(|value| value.checked_sub(terminal))
        .ok_or_else(|| CliError::domain(RefusalCode::QuantityOverflow, "return balance residual exceeds i128"))
}

pub(super) fn balance(value: &Balance) -> Result<Json, CliError> {
    let carrying = value
        .opening_cost
        .checked_add(&value.received_cost)?
        .checked_sub(&value.active_cost)?
        .checked_sub(&value.terminal_cost)?;
    let mut fields = vec![
        ("opening", amount(value.opening)),
        ("received", amount(value.received)),
        ("active", amount(value.active)),
        ("terminal", amount(value.terminal)),
        (
            "concrete_mass_residual_ug",
            number(residual(
                value.opening.mass_ug,
                value.received.mass_ug,
                value.active.mass_ug,
                value.terminal.mass_ug,
            )?),
        ),
        (
            "contained_water_residual_ug",
            number(residual(
                value.opening.physical_water_ug,
                value.received.physical_water_ug,
                value.active.physical_water_ug,
                value.terminal.physical_water_ug,
            )?),
        ),
        ("opening_carrying_cost_quanta", exact(value.opening_cost.quanta())),
        ("received_carrying_cost_quanta", exact(value.received_cost.quanta())),
        ("active_carrying_cost_quanta", exact(value.active_cost.quanta())),
        ("terminal_carrying_cost_quanta", exact(value.terminal_cost.quanta())),
        ("carrying_cost_residual_quanta", exact(carrying.quanta())),
        ("wash_water_in_ug", number(value.wash_water_in_ug)),
        ("wash_water_out_ug", number(value.wash_water_out_ug)),
        ("wash_water_residual_ug", number(residual(value.wash_water_in_ug, 0, 0, value.wash_water_out_ug)?)),
        ("incurred_cost_quanta", exact(value.incurred_cost.quanta())),
    ];
    if value.cost_totals_rounded {
        fields.push(("cost_totals_rounded", Json::Bool(true)));
    }
    Ok(Json::obj(fields))
}
