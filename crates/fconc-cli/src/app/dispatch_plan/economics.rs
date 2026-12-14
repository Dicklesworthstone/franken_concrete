//! Execution-derived additive loss exposures with explicit dated cash settlements.

use super::super::econ as wire;
use super::{
    CliError, Json, JsonDocument, VerbOutput, execution_drivers, execution_load_limits, execution_tickets, instant, s,
    simulation, string, window,
};
use fconc_core::blake3::hash_domain;
use fconc_core::dispatch::economics::{
    self, Component, Contract, DriverAdmission, ExecutionAdmission, Outcome, PartialPayment, Payment, PostingRecord,
    Terms, Trigger,
};
use fconc_core::dispatch::simulation::LoadKey;
use fconc_core::econ::{CashClass, DatedDiscount, ExactMoney, ExposureState, ExposureTransition};
use fconc_core::time::ConcreteTime as Time;
use fconc_core::units::Rational;
use std::collections::BTreeMap;

fn value(row: &Json, name: &str) -> Result<Rational, CliError> {
    s::rational(s::required(row, name)?, name)
}

fn key(row: &Json) -> Result<LoadKey, CliError> {
    Ok(LoadKey { pour: string(row, "pour")?, load: string(row, "load")? })
}

fn component(value: &str) -> Result<Component, CliError> {
    match value {
        "service" => Ok(Component::Service),
        "returned_material" => Ok(Component::ReturnedMaterial),
        _ => Err(CliError::usage("economic component must be service or returned_material")),
    }
}

fn component_name(component: Component) -> &'static str {
    match component {
        Component::Service => "service",
        Component::ReturnedMaterial => "returned_material",
    }
}

fn class_name(class: CashClass) -> &'static str {
    match class {
        CashClass::Operating => "operating",
        CashClass::Investing => "investing",
        CashClass::DebtFinancing => "debt_financing",
        CashClass::OwnerTransfer => "owner_transfer",
        CashClass::Tax => "tax",
    }
}

fn payment(row: &Json) -> Result<Payment, CliError> {
    s::object(row, "payment", &["id", "pour", "load", "component", "at_us", "quanta", "entity", "class"])?;
    payment_fields(row)
}

fn partial_payment(row: &Json) -> Result<PartialPayment, CliError> {
    s::object(
        row,
        "partial payment",
        &["id", "pour", "load", "component", "at_us", "quanta", "entity", "class", "remaining_quanta"],
    )?;
    Ok(PartialPayment { payment: payment_fields(row)?, remaining_quanta: value(row, "remaining_quanta")? })
}

fn payment_fields(row: &Json) -> Result<Payment, CliError> {
    let class = match string(row, "class")?.as_str() {
        "operating" => CashClass::Operating,
        "investing" => CashClass::Investing,
        "debt_financing" => CashClass::DebtFinancing,
        "owner_transfer" => CashClass::OwnerTransfer,
        "tax" => CashClass::Tax,
        _ => return Err(CliError::usage("unknown cash payment class")),
    };
    Ok(Payment {
        id: s::hash(s::required(row, "id")?, "payment.id")?,
        load: key(row)?,
        component: component(&string(row, "component")?)?,
        at: instant(row, "at_us")?,
        quanta: s::integer(s::required(row, "quanta")?, "payment.quanta")?,
        entity: s::hash(s::required(row, "entity")?, "payment.entity")?,
        class,
    })
}

fn contract(doc: &Json) -> Result<(Contract, Vec<PartialPayment>), CliError> {
    s::object(
        doc,
        "economic contract",
        &["project", "period", "money", "discounts", "terms", "payments", "partial_payments"],
    )?;
    let period = s::required(doc, "period")?;
    s::object(period, "economic period", &["start_us", "end_us"])?;
    let mut terms = BTreeMap::new();
    for row in s::array(s::required(doc, "terms")?, "terms")? {
        s::object(
            row,
            "load terms",
            &[
                "pour",
                "load",
                "promised_by_us",
                "initial_service_quanta",
                "delay_quanta_per_us",
                "unserved_quanta",
                "cancellation_quanta",
                "initial_return_quanta",
                "return_quanta_per_yd3",
            ],
        )?;
        let term = Terms {
            promised_by: instant(row, "promised_by_us")?,
            initial_service_quanta: value(row, "initial_service_quanta")?,
            delay_quanta_per_us: value(row, "delay_quanta_per_us")?,
            unserved_quanta: value(row, "unserved_quanta")?,
            cancellation_quanta: value(row, "cancellation_quanta")?,
            initial_return_quanta: value(row, "initial_return_quanta")?,
            return_quanta_per_yd3: value(row, "return_quanta_per_yd3")?,
        };
        if terms.insert(key(row)?, term).is_some() {
            return Err(CliError::usage("duplicate economic terms for a requested pour/load"));
        }
    }
    let discounts = s::array(s::required(doc, "discounts")?, "discounts")?
        .iter()
        .map(|row| {
            s::object(row, "discount knot", &["at_us", "factor"])?;
            Ok(DatedDiscount::new(instant(row, "at_us")?, value(row, "factor")?)?)
        })
        .collect::<Result<Vec<_>, CliError>>()?;
    let payments =
        s::array(s::required(doc, "payments")?, "payments")?.iter().map(payment).collect::<Result<Vec<_>, _>>()?;
    let partial_payments = doc
        .get("partial_payments")
        .map(|rows| s::array(rows, "partial_payments")?.iter().map(partial_payment).collect::<Result<Vec<_>, _>>())
        .transpose()?
        .unwrap_or_default();
    Ok((
        Contract {
            project: s::hash(s::required(doc, "project")?, "project")?,
            period: window(period, "start_us", "end_us")?,
            basis: wire::monetary_basis(s::required(doc, "money")?)?,
            discounts,
            terms,
            payments,
        },
        partial_payments,
    ))
}

fn clock(value: Option<Time>) -> Json {
    value.map_or(Json::Null, |at| Json::Str(at.0.to_string()))
}

fn trigger(value: Trigger) -> &'static str {
    match value {
        Trigger::Accepted => "Accepted",
        Trigger::Unselected => "Unselected",
        Trigger::BatchStarted => "BatchStarted",
        Trigger::Discharged => "Discharged",
        Trigger::Cancelled => "Cancelled",
        Trigger::Held => "Held",
        Trigger::Retained => "Retained",
        Trigger::Payment => "Payment",
    }
}

fn outcome(value: &Outcome) -> Json {
    Json::obj(vec![
        ("pour", Json::str(&value.load.pour)),
        ("load", Json::str(&value.load.load)),
        ("component", Json::str(component_name(value.component))),
        ("exposure", Json::Str(value.exposure.content_hash().to_hex())),
        ("recognized_at_us", Json::Str(value.recognized_at.0.to_string())),
        ("finalized", Json::Bool(value.finalized)),
        ("finalized_at_us", clock(value.finalized_at)),
        ("final_trigger", value.final_trigger.map_or(Json::Null, |kind| Json::str(trigger(kind)))),
        ("source_event", value.source_event.map_or(Json::Null, |index| Json::Str(index.to_string()))),
    ])
}

fn posting(value: &PostingRecord) -> Result<Json, CliError> {
    let (kind, exposure, amount, cash_ids) = match value.event.transition() {
        ExposureTransition::Recognize { key, value } => ("recognize", key.id(), wire::amount_json(value)?, Vec::new()),
        ExposureTransition::Remeasure { exposure, value } => {
            ("remeasure", *exposure, wire::amount_json(value)?, Vec::new())
        }
        ExposureTransition::Release { exposure } => ("release", *exposure, Json::Null, Vec::new()),
        ExposureTransition::Settle { exposure, cash } => (
            "settle",
            *exposure,
            Json::Null,
            cash.iter().map(|flow| Json::Str(flow.id().content_hash().to_hex())).collect(),
        ),
        ExposureTransition::PartiallySettle { exposure, cash, remaining_value } => (
            "partial_settle",
            *exposure,
            wire::amount_json(remaining_value)?,
            cash.iter().map(|flow| Json::Str(flow.id().content_hash().to_hex())).collect(),
        ),
    };
    Ok(Json::obj(vec![
        ("pour", Json::str(&value.load.pour)),
        ("load", Json::str(&value.load.load)),
        ("component", Json::str(component_name(value.component))),
        ("trigger", Json::str(trigger(value.trigger))),
        ("source_event", value.source_event.map_or(Json::Null, |index| Json::Str(index.to_string()))),
        ("kind", Json::str(kind)),
        ("exposure", Json::Str(exposure.content_hash().to_hex())),
        ("at_us", Json::Str(value.event.dated().at().0.to_string())),
        ("discount", wire::fraction(value.event.dated().factor())),
        (
            "cause",
            Json::obj(vec![
                ("id", Json::Str(value.event.cause().id().to_hex())),
                ("at_us", Json::Str(value.event.cause().at().0.to_string())),
            ]),
        ),
        ("value", amount),
        ("cash_ids", Json::Arr(cash_ids)),
    ]))
}

fn payment_json(value: &Payment) -> Json {
    Json::obj(vec![
        ("id", Json::Str(value.id.to_hex())),
        ("pour", Json::str(&value.load.pour)),
        ("load", Json::str(&value.load.load)),
        ("component", Json::str(component_name(value.component))),
        ("at_us", Json::Str(value.at.0.to_string())),
        ("quanta", Json::Str(value.quanta.to_string())),
        ("entity", Json::Str(value.entity.to_hex())),
        ("class", Json::str(class_name(value.class))),
    ])
}

fn partial_payment_json(value: &PartialPayment) -> Json {
    let Json::Obj(mut fields) = payment_json(&value.payment) else { unreachable!("payment object") };
    fields.push(("remaining_quanta".to_owned(), wire::fraction(value.remaining_quanta)));
    Json::Obj(fields)
}

pub(super) fn run(args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let input = s::load(args).map_err(|mut error| {
        if error.exit == 5 {
            error.exit = 8;
        }
        error
    })?;
    s::object(&input.value, "dispatch economics", &["schema", "simulation", "contract"])?;
    if string(&input.value, "schema")? != "fconc.dispatch.economics.v1" {
        return Err(CliError::usage("expected fconc.dispatch.economics.v1"));
    }
    let (supplied_contract, partial_payments) = contract(s::required(&input.value, "contract")?)?;
    let supplied_simulation = s::required(&input.value, "simulation")?;
    let (prepared, tickets, load_evidence, driver_evidence) = if matches!(
        supplied_simulation.get("schema"),
        Some(Json::Str(schema)) if schema == execution_drivers::INPUT_SCHEMA
    ) {
        let prepared = execution_drivers::prepare(supplied_simulation, &input.digest.to_hex())?;
        let load_qualified = prepared.load_qualified;
        (
            load_qualified.ticketed.simulation,
            Some(load_qualified.ticketed.tickets),
            Some((load_qualified.evidence, load_qualified.supplied)),
            Some(prepared.drivers),
        )
    } else if matches!(
        supplied_simulation.get("schema"),
        Some(Json::Str(schema)) if schema == execution_load_limits::INPUT_SCHEMA
    ) {
        let prepared = execution_load_limits::prepare(supplied_simulation, &input.digest.to_hex())?;
        (
            prepared.ticketed.simulation,
            Some(prepared.ticketed.tickets),
            Some((prepared.evidence, prepared.supplied)),
            None,
        )
    } else if matches!(
        supplied_simulation.get("schema"),
        Some(Json::Str(schema)) if schema == execution_tickets::INPUT_SCHEMA
    ) {
        let prepared = execution_tickets::prepare(supplied_simulation, &input.digest.to_hex())?;
        (prepared.simulation, Some(prepared.tickets), None, None)
    } else {
        (simulation::prepare(supplied_simulation, &input.digest.to_hex())?, None, None, None)
    };
    let admission = match (&tickets, &load_evidence) {
        (Some(tickets), Some((evidence, _))) => ExecutionAdmission::LoadQualified { tickets, evidence },
        (Some(tickets), None) => ExecutionAdmission::Ticketed(tickets),
        (None, None) => ExecutionAdmission::TimingOnly,
        (None, Some(_)) => return Err(CliError::usage("actual load admission requires supplied ticket evidence")),
    };
    let (checked, driver_checks, driver_states) = if let Some(driver_evidence) = &driver_evidence {
        let (Some(tickets), Some((load_evidence, _))) = (&tickets, &load_evidence) else {
            return Err(CliError::usage("actual driver admission requires supplied ticket and load evidence"));
        };
        let report = economics::run_with_drivers(
            &prepared.expanded,
            &prepared.selection,
            &prepared.scenario,
            DriverAdmission { tickets, load_evidence, driver_evidence },
            &supplied_contract,
            &partial_payments,
        )?;
        (report.load_qualified, report.checks, report.drivers)
    } else {
        (
            economics::run_with_partial_payments(
                &prepared.expanded,
                &prepared.selection,
                &prepared.scenario,
                admission,
                &supplied_contract,
                &partial_payments,
            )?,
            Vec::new(),
            Vec::new(),
        )
    };
    let report = checked.economic;
    let (execution, conduct_scope) = match (&tickets, &load_evidence) {
        (Some(tickets), Some((evidence, supplied))) => (
            execution_load_limits::execution_fields(
                &report.physical,
                &prepared.strategy,
                tickets,
                &checked.ticket_checks,
                evidence,
                supplied,
                &checked.load_checks,
            ),
            execution_load_limits::CONDUCT_SCOPE,
        ),
        (Some(tickets), None) => (
            execution_tickets::execution_fields(&report.physical, &prepared.strategy, tickets, &checked.ticket_checks),
            execution_tickets::CONDUCT_SCOPE,
        ),
        (None, None) => (simulation::execution_fields(&report.physical, &prepared.strategy), "TimingAndCapacityOnly"),
        (None, Some(_)) => return Err(CliError::usage("actual load admission requires supplied ticket evidence")),
    };
    let (execution, conduct_scope) = if let Some(evidence) = &driver_evidence {
        (
            execution_drivers::execution_fields(execution, evidence, &driver_checks, &driver_states),
            execution_drivers::CONDUCT_SCOPE,
        )
    } else {
        (execution, conduct_scope)
    };
    let degraded = simulation::degraded(report.physical.stop).or(if prepared.planning_limited {
        Some("The dispatch planner reached its search budget; economic results describe only its supplied execution.")
    } else {
        None
    });
    let totals = report.book.totals();
    let exposures = report
        .book
        .exposures()
        .map(|exposure| wire::exposure_json(&exposure.id().content_hash().to_hex(), exposure))
        .collect::<Result<Vec<_>, _>>()?;
    let open_count = report.book.exposures().filter(|exposure| exposure.state() == ExposureState::Open).count();
    let cash = report.book.cash_flows().map(wire::cash_json).collect::<Result<Vec<_>, _>>()?;
    let mut economic_fields = vec![
        ("planning", prepared.planning),
        ("execution", Json::obj(execution)),
        ("money", wire::basis_json(report.book.basis())),
        ("economic_horizon_us", Json::Str(report.economic_horizon.0.to_string())),
        ("payment_horizon_inclusive", Json::Bool(report.payment_horizon_inclusive)),
        ("exposure_count", Json::Str(exposures.len().to_string())),
        ("open_exposure_count", Json::Str(open_count.to_string())),
        (
            "unresolved_outcome_count",
            Json::Str(report.outcomes.iter().filter(|value| !value.finalized).count().to_string()),
        ),
        ("outcomes", Json::Arr(report.outcomes.iter().map(outcome).collect())),
        ("postings", Json::Arr(report.postings.iter().map(posting).collect::<Result<Vec<_>, _>>()?)),
        ("exposures", Json::Arr(exposures)),
        ("cash_flows", Json::Arr(cash)),
        ("applied_payments", Json::Arr(report.applied_payments.iter().map(payment_json).collect())),
        ("deferred_payments", Json::Arr(report.deferred_payments.iter().map(payment_json).collect())),
        (
            "totals",
            Json::obj(vec![
                ("recognized_pv", wire::amount_json(totals.recognized_pv())?),
                ("remeasurement_pv", wire::amount_json(totals.remeasurement_pv())?),
                ("release_pv", wire::amount_json(totals.release_pv())?),
                ("settlement_residual_pv", wire::amount_json(totals.settlement_residual_pv())?),
                ("actual_cash", wire::amount_json(&ExactMoney::from_money(totals.cash()))?),
                ("actual_cash_pv", wire::amount_json(totals.cash_pv())?),
                ("open_liability_pv", wire::amount_json(totals.open_liability_pv())?),
                ("accounted_pv", wire::amount_json(&totals.accounted_pv()?)?),
                ("reconciliation_residual", wire::amount_json(&totals.reconciliation_residual()?)?),
            ]),
        ),
    ];
    if !partial_payments.is_empty() {
        economic_fields.extend([
            (
                "applied_partial_payments",
                Json::Arr(report.applied_partial_payments.iter().map(partial_payment_json).collect()),
            ),
            (
                "deferred_partial_payments",
                Json::Arr(report.deferred_partial_payments.iter().map(partial_payment_json).collect()),
            ),
        ]);
    }
    let digest =
        hash_domain("fconc.dispatch.economics.report.v1", Json::obj(economic_fields.clone()).encode().as_bytes());
    let mut fields = vec![
        ("schema", Json::str("fconc.dispatch.economics.report.v1")),
        ("scope", Json::str("Sim")),
        ("conduct_scope", Json::str(conduct_scope)),
        ("accounting_scope", Json::str("SuppliedAdditiveLossContracts")),
        ("permission_to_release", Json::Bool(false)),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("result_digest", Json::Str(digest.to_hex())),
        ("result_digest_domain", Json::str("fconc.dispatch.economics.report.v1")),
    ];
    fields.append(&mut economic_fields);
    fields.push(("supplied", input.value));
    fields.push(("limitations", Json::Arr(vec![
        Json::str("Supplied additive loss contracts and initial valuations applied to an internally executed finite route scenario. No revenue, profit, policy score, calibrated consequence law or sealer qualification."),
        Json::str("Every requested load retains its service obligation, including unselected demand. Return exposures begin only when a batch actually acquires material."),
        Json::str("Retained-material valuation does not dispose of concrete or free its truck. Economic finalization does not imply payment; cash comes only from explicit dated full or partial payments after the actual contractual outcome."),
        Json::str("Each partial payment carries an explicit unpaid-loss valuation excluding prior and attached cash. A zero remainder keeps the exposure open. Payment dates within one component must be distinct; future installments do not change earlier postings."),
        Json::str("Rates are exact monetary quanta per microsecond or per cubic yard. Discount factors use the supplied exact piecewise-linear curve; no extrapolation or discount-market inference."),
        Json::str("A partial execution retains unresolved liabilities and defers payments beyond its cash boundary. At an event/work-limit boundary, same-time payments are also deferred."),
    ])));
    Ok((VerbOutput::DispatchEconomics(JsonDocument(Json::obj(fields))), degraded))
}
