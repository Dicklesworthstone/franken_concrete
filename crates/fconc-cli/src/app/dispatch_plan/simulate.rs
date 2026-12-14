//! Execute supplied finite dispatch scenarios with an event-owned simulation clock.

use super::{CliError, Json, JsonDocument, VerbOutput, count, instant, s, string};
use fconc_core::blake3::hash_bytes;
use fconc_core::dispatch::simulate::{self, Budget, Change, Event, Phase, Record, RecordKind, Scenario, Stop};

fn size(row: &Json, field: &str) -> Result<usize, CliError> {
    usize::try_from(count(s::required(row, field)?, field)?)
        .map_err(|_| CliError::usage(format!("{field} must fit the platform's work counter")))
}

fn event(row: &Json) -> Result<Event, CliError> {
    let change = match string(row, "kind")?.as_str() {
        "release_order" => {
            s::object(row, "release_order event", &["id", "at_us", "kind", "order"])?;
            Change::ReleaseOrder(super::pour(s::required(row, "order")?, super::load)?)
        }
        "cancel_unstarted" => {
            s::object(row, "cancel_unstarted event", &["id", "at_us", "kind", "pour"])?;
            Change::CancelUnstarted { pour: string(row, "pour")? }
        }
        "block_resource" => {
            s::object(row, "block_resource event", &["id", "at_us", "kind", "commitment"])?;
            Change::BlockResource(super::commitment(s::required(row, "commitment")?)?)
        }
        _ => {
            return Err(CliError::usage(
                "simulation event kind must be release_order, cancel_unstarted or block_resource",
            ));
        }
    };
    Ok(Event { id: string(row, "id")?, at: instant(row, "at_us")?, change })
}

fn scenario(doc: &Json) -> Result<Scenario, CliError> {
    s::object(doc, "dispatch simulation", &["schema", "initial", "until_us", "events", "budget"])?;
    if string(doc, "schema")? != "fconc.dispatch.simulate.v1" {
        return Err(CliError::usage("expected fconc.dispatch.simulate.v1"));
    }
    let initial = s::required(doc, "initial")?;
    s::object(initial, "initial dispatch snapshot", &["schema", "as_of_us", "resources", "commitments", "pours"])?;
    if string(initial, "schema")? != "fconc.dispatch.plan.v1" {
        return Err(CliError::usage("simulation initial state must use finite fconc.dispatch.plan.v1 alternatives"));
    }
    let budget = s::required(doc, "budget")?;
    s::object(budget, "simulation budget", &["max_records", "max_decisions"])?;
    Ok(Scenario {
        initial: super::instance(initial, super::load)?,
        until: instant(doc, "until_us")?,
        events: super::rows(doc, "events", event)?,
        budget: Budget { max_records: size(budget, "max_records")?, max_decisions: size(budget, "max_decisions")? },
    })
}

fn phase(phase: Phase) -> &'static str {
    match phase {
        Phase::Batching => "Batching",
        Phase::Released => "Released",
        Phase::Discharging => "Discharging",
        Phase::Returning => "Returning",
        Phase::Returned => "Returned",
    }
}

fn record(record: &Record, index: usize) -> Json {
    let mut fields = vec![("sequence", Json::Str(index.to_string())), ("at_us", Json::Str(record.at.0.to_string()))];
    let (name, load) = match &record.kind {
        RecordKind::Departed { pour, load } => ("Departed", Some((pour, load))),
        RecordKind::DischargeFinished { pour, load } => ("DischargeFinished", Some((pour, load))),
        RecordKind::Returned { pour, load } => ("Returned", Some((pour, load))),
        RecordKind::Revealed { event } => {
            fields.push(("event", Json::str(event)));
            ("Revealed", None)
        }
        RecordKind::Replanned { decision } => {
            fields.push(("decision", Json::Str(decision.to_string())));
            ("Replanned", None)
        }
        RecordKind::BatchStarted { pour, load, alternative } => {
            fields.push(("alternative", Json::str(alternative)));
            ("BatchStarted", Some((pour, load)))
        }
        RecordKind::DischargeStarted { pour, load } => ("DischargeStarted", Some((pour, load))),
    };
    fields.push(("kind", Json::str(name)));
    if let Some((pour, load)) = load {
        fields.push(("pour", Json::str(pour)));
        fields.push(("load", Json::str(load)));
    }
    Json::obj(fields)
}

pub(super) fn run(args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let input = s::load(args).map_err(|mut error| {
        if error.exit == 5 {
            error.exit = 8;
        }
        error
    })?;
    if matches!(input.value.get("schema"), Some(Json::Str(schema)) if schema == "fconc.dispatch.simulate.routes.v1") {
        return super::simulation::run_input(input);
    }
    if matches!(input.value.get("schema"), Some(Json::Str(schema)) if schema == super::execution_tickets::INPUT_SCHEMA)
    {
        return super::execution_tickets::run_input(input);
    }
    if matches!(input.value.get("schema"), Some(Json::Str(schema)) if schema == super::execution_load_limits::INPUT_SCHEMA)
    {
        return super::execution_load_limits::run_input(input);
    }
    if matches!(input.value.get("schema"), Some(Json::Str(schema)) if schema == super::execution_drivers::INPUT_SCHEMA)
    {
        return super::execution_drivers::run_input(input);
    }
    let scenario = scenario(&input.value)?;
    let result = simulate::run(&scenario)?;
    let trace = Json::Arr(result.trace.iter().enumerate().map(|(i, row)| record(row, i)).collect());
    let mut digest_bytes = b"fconc-dispatch-trace-v1\0".to_vec();
    digest_bytes.extend_from_slice(trace.encode().as_bytes());
    let trace_digest = hash_bytes(&digest_bytes).to_hex();
    let mut decisions = Vec::new();
    for (index, decision) in result.decisions.iter().enumerate() {
        decisions.push(
            decision.report.assess(|model, _, _| {
                Ok(super::replan::report(&format!("decision:{index}"), &decision.report, model))
            })?,
        );
    }
    let executions = result
        .loads
        .iter()
        .map(|execution| {
            Json::obj(vec![
                ("pour", Json::str(&execution.pour)),
                ("pump", Json::str(&execution.pump)),
                ("phase", Json::str(phase(execution.phase))),
                ("elapsed_since_batch_us", Json::Str(execution.age.0.to_string())),
                ("trip", super::trip_output(&execution.load, execution.volume_yd3, &execution.trip, None)),
            ])
        })
        .collect();
    let stop = match result.stop {
        Stop::Complete => "Complete",
        Stop::RecordBudget => "RecordBudget",
        Stop::DecisionBudget => "DecisionBudget",
    };
    let degraded = match result.stop {
        Stop::Complete => None,
        Stop::RecordBudget => Some("The record budget ended simulation before the next complete event tick."),
        Stop::DecisionBudget => Some("The decision budget ended simulation before the next complete event tick."),
    };
    let output = Json::obj(vec![
        ("schema", Json::str("fconc.dispatch.simulation-report.v1")),
        ("scope", Json::str("Sim")),
        ("conduct_scope", Json::str("TimingAndCapacityOnly")),
        ("permission_to_release", Json::Bool(false)),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("started_at_us", Json::Str(result.started_at.0.to_string())),
        ("as_of_us", Json::Str(result.as_of.0.to_string())),
        ("until_us", Json::Str(result.until.0.to_string())),
        ("stop", Json::str(stop)),
        ("pending_at_us", result.pending_at.map_or(Json::Null, |at| Json::Str(at.0.to_string()))),
        (
            "work",
            Json::obj(vec![
                ("records", Json::Str(result.trace.len().to_string())),
                ("max_records", Json::Str(scenario.budget.max_records.to_string())),
                ("decisions", Json::Str(result.decisions.len().to_string())),
                ("max_decisions", Json::Str(scenario.budget.max_decisions.to_string())),
            ]),
        ),
        ("batched_yd3", Json::Str(result.batched_yd3.to_string())),
        ("discharged_yd3", Json::Str(result.discharged_yd3.to_string())),
        ("returned_yd3", Json::Str(result.returned_yd3.to_string())),
        ("cancelled_pours", Json::Arr(result.cancelled_pours.iter().map(|pour| Json::str(pour)).collect())),
        ("executions", Json::Arr(executions)),
        ("decisions", Json::Arr(decisions)),
        ("trace", trace),
        ("trace_digest", Json::Str(trace_digest)),
        ("trace_digest_algorithm", Json::str("BLAKE3:fconc-dispatch-trace-v1")),
        (
            "limitations",
            Json::Arr(vec![
                Json::str(
                    "A supplied finite timing/capacity simulation with one native dispatcher; no authenticated execution, traffic model, quality model or sealed policy qualification.",
                ),
                Json::str(
                    "Only release_order events reveal new orders. Same-time event input order is the explicit reveal tie-break.",
                ),
                Json::str(
                    "cancel_unstarted withdraws unstarted work only. Acquired trips continue their original supplied phases; returned-concrete disposition is not modeled.",
                ),
                Json::str(
                    "Discharged and returned volumes count simulated phase events. A complete simulation clock does not imply every requested pour was served.",
                ),
                Json::str(
                    "Batch time is a scheduling clock, not evidence of cement-water contact, material genealogy or a discharge-term admission.",
                ),
            ]),
        ),
    ]);
    Ok((VerbOutput::DispatchSimulate(JsonDocument(output)), degraded))
}
