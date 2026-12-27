//! Execute a bounded supplied timing scenario while keeping proposed and actual phases separate.

use super::{CliError, Json, JsonDocument, PreparedSnapshot, VerbOutput, count, dispatch, instant};
use super::{prepare_snapshot, s, schedule, string, trip_output, window};
use fconc_core::blake3::hash_domain;
use fconc_core::dispatch::WaitReason;
use fconc_core::dispatch::routes::Expanded;
use fconc_core::dispatch::simulation::{
    self, Actual, Cancellation, Delays, Event, EventKind, HoldReason, LoadKey, LoadReport, Outage, Scenario, Status,
    Stop,
};
use fconc_core::time::{ConcreteTime as Time, Span};
use std::collections::{BTreeMap, BTreeSet};

fn optional_rows<'a>(doc: &'a Json, name: &str) -> Result<&'a [Json], CliError> {
    match doc.get(name) {
        Some(value) => s::array(value, name),
        None => Ok(&[]),
    }
}

fn duration(row: &Json, field: &str) -> Result<Span, CliError> {
    let value = instant(row, field)?.0;
    if value < 0 {
        return Err(CliError::usage(format!("{field} must be a nonnegative duration")));
    }
    Ok(Span(value))
}

fn budget(doc: &Json, name: &str, default: usize) -> Result<usize, CliError> {
    match doc.get(name) {
        None => Ok(default),
        Some(value) => usize::try_from(count(value, name)?)
            .map_err(|_| CliError::usage(format!("{name} must fit the simulation work counter"))),
    }
}

fn scenario(doc: &Json) -> Result<Scenario, CliError> {
    let mut delays = BTreeMap::new();
    for row in optional_rows(doc, "delays")? {
        s::object(row, "delay", &["pour", "load", "batching_us", "outbound_us", "unloading_us", "inbound_us"])?;
        let key = LoadKey { pour: string(row, "pour")?, load: string(row, "load")? };
        let delay = Delays {
            batching: duration(row, "batching_us")?,
            outbound: duration(row, "outbound_us")?,
            unloading: duration(row, "unloading_us")?,
            inbound: duration(row, "inbound_us")?,
        };
        if delays.insert(key, delay).is_some() {
            return Err(CliError::usage("duplicate delayed pour/load identity"));
        }
    }
    let mut outage_ids = BTreeSet::new();
    let mut outages = Vec::new();
    for row in optional_rows(doc, "outages")? {
        s::object(row, "outage", &["id", "resource", "start_us", "end_us"])?;
        let id = string(row, "id")?;
        if !outage_ids.insert(id.clone()) {
            return Err(CliError::usage("duplicate outage id"));
        }
        outages.push(Outage { id, resource: string(row, "resource")?, window: window(row, "start_us", "end_us")? });
    }
    let mut cancelled = BTreeSet::new();
    let mut cancellations = Vec::new();
    for row in optional_rows(doc, "cancellations")? {
        s::object(row, "cancellation", &["pour", "at_us"])?;
        let pour = string(row, "pour")?;
        if !cancelled.insert(pour.clone()) {
            return Err(CliError::usage("duplicate cancelled pour"));
        }
        cancellations.push(Cancellation { pour, at: instant(row, "at_us")? });
    }
    let mut desk_ranks = BTreeMap::new();
    for row in optional_rows(doc, "desk_ranks")? {
        s::object(row, "desk rank", &["pour", "rank"])?;
        let rank = u32::try_from(count(s::required(row, "rank")?, "rank")?)
            .map_err(|_| CliError::usage("desk rank must fit u32"))?;
        if desk_ranks.insert(string(row, "pour")?, rank).is_some() {
            return Err(CliError::usage("duplicate pour desk rank"));
        }
    }
    Ok(Scenario {
        until: instant(doc, "until_us")?,
        delays,
        outages,
        cancellations,
        desk_ranks,
        max_events: budget(doc, "max_events", simulation::MAX_EVENTS)?,
        max_work: budget(doc, "max_work", simulation::MAX_WORK)?,
    })
}

fn clock(value: Option<Time>) -> Json {
    value.map(|time| Json::Str(time.0.to_string())).unwrap_or(Json::Null)
}

fn actual(value: &Actual) -> Json {
    Json::obj(vec![
        ("batch_us", clock(value.batch)),
        ("depart_us", clock(value.depart)),
        ("arrive_site_us", clock(value.arrived)),
        ("discharge_us", clock(value.discharge)),
        ("finish_us", clock(value.finish)),
        ("washout_done_us", clock(value.washed)),
        ("back_at_plant_us", clock(value.back)),
        ("ready_us", clock(value.ready)),
    ])
}

fn status(value: Status) -> &'static str {
    match value {
        Status::Unselected => "Unselected",
        Status::Waiting => "Waiting",
        Status::Batching => "Batching",
        Status::AwaitingRelease => "AwaitingRelease",
        Status::Outbound => "Outbound",
        Status::AtSite => "AtSite",
        Status::Discharging => "Discharging",
        Status::Washout => "Washout",
        Status::AwaitingReturn => "AwaitingReturn",
        Status::Inbound => "Inbound",
        Status::Turnaround => "Turnaround",
        Status::Delivered => "Delivered",
        Status::Retained => "Retained",
        Status::Cancelled => "Cancelled",
        Status::Held => "Held",
        Status::DriverHeld => "DriverHeld",
    }
}

fn reason(value: HoldReason) -> &'static str {
    match value {
        HoldReason::Cancelled => "Cancelled",
        HoldReason::WindowClosed => "WindowClosed",
        HoldReason::ContinuityLost => "ContinuityLost",
        HoldReason::PredecessorUndelivered => "PredecessorUndelivered",
        HoldReason::ExternalCommitment => "ExternalCommitment",
        HoldReason::ReleaseRefused => "ReleaseRefused",
        HoldReason::DischargeRefused => "DischargeRefused",
        HoldReason::DriverRefused => "DriverRefused",
    }
}

fn load(value: &LoadReport) -> Json {
    Json::obj(vec![
        ("pour", Json::str(&value.key.pour)),
        ("load", Json::str(&value.key.load)),
        ("volume_yd3", Json::Str(value.volume_yd3.to_string())),
        ("status", Json::str(status(value.status))),
        ("hold_reason", value.reason.map(|why| Json::str(reason(why))).unwrap_or(Json::Null)),
        (
            "planned",
            value
                .planned
                .as_ref()
                .map(|trip| trip_output(&value.key.load, value.volume_yd3, trip, None))
                .unwrap_or(Json::Null),
        ),
        ("actual", actual(&value.actual)),
    ])
}

fn event_kind(value: EventKind) -> &'static str {
    match value {
        EventKind::BatchStarted => "BatchStarted",
        EventKind::BatchCompleted => "BatchCompleted",
        EventKind::Departed => "Departed",
        EventKind::Arrived => "Arrived",
        EventKind::DischargeStarted => "DischargeStarted",
        EventKind::Discharged => "Discharged",
        EventKind::Washed => "Washed",
        EventKind::ReturnStarted => "ReturnStarted",
        EventKind::Returned => "Returned",
        EventKind::Ready => "Ready",
        EventKind::Retained => "Retained",
        EventKind::Cancelled => "Cancelled",
        EventKind::Held => "Held",
        EventKind::OutageStarted => "OutageStarted",
        EventKind::OutageEnded => "OutageEnded",
        EventKind::OrderCancelled => "OrderCancelled",
    }
}

fn event(sequence: usize, value: &Event) -> Json {
    Json::obj(vec![
        ("sequence", Json::Str(sequence.to_string())),
        ("at_us", Json::Str(value.at.0.to_string())),
        ("kind", Json::str(event_kind(value.kind))),
        ("pour", value.load.as_ref().map(|key| Json::str(&key.pour)).unwrap_or(Json::Null)),
        ("load", value.load.as_ref().map(|key| Json::str(&key.load)).unwrap_or(Json::Null)),
        ("resource", value.resource.as_deref().map(Json::str).unwrap_or(Json::Null)),
        ("detail", value.detail.as_deref().map(Json::str).unwrap_or(Json::Null)),
    ])
}

fn stop(value: Stop) -> &'static str {
    match value {
        Stop::Complete => "Complete",
        Stop::Horizon => "Horizon",
        Stop::Blocked => "Blocked",
        Stop::EventLimit => "EventLimit",
        Stop::WorkLimit => "WorkLimit",
    }
}

/// Shared, strictly decoded route execution inputs and the selected planning result.
pub(super) struct Prepared {
    pub(super) expanded: Expanded,
    pub(super) scenario: Scenario,
    pub(super) strategy: String,
    pub(super) selection: super::Selection,
    pub(super) planning: Json,
    pub(super) planning_limited: bool,
}

pub(super) fn prepare(doc: &Json, input_digest: &str) -> Result<Prepared, CliError> {
    s::object(
        doc,
        "dispatch simulation",
        &[
            "schema",
            "snapshot",
            "strategy",
            "until_us",
            "delays",
            "outages",
            "cancellations",
            "desk_ranks",
            "max_events",
            "max_work",
        ],
    )?;
    if string(doc, "schema")? != "fconc.dispatch.simulate.routes.v1" {
        return Err(CliError::usage("expected fconc.dispatch.simulate.routes.v1"));
    }
    let snapshot = s::required(doc, "snapshot")?;
    if string(snapshot, "schema")? != "fconc.dispatch.routes.v1" {
        return Err(CliError::usage(
            "dispatch simulate requires a fconc.dispatch.routes.v1 snapshot; qualified ticket, load, return and driver checks cannot be downgraded to timing-only execution",
        ));
    }
    let strategy = string(doc, "strategy")?;
    if !matches!(strategy.as_str(), "insertion" | "repair") {
        return Err(CliError::usage("simulation strategy must be insertion or repair"));
    }
    let scenario = scenario(doc)?;
    let PreparedSnapshot { model, generation, .. } = prepare_snapshot(snapshot, input_digest, None, None, None)?;
    let (traces, counts) = generation.ok_or_else(|| CliError::usage("simulation requires route phase traces"))?;
    let expanded = Expanded { instance: model, traces, counts };
    let planning = dispatch::plan(&expanded.instance)?;
    let insertion_limited = planning.wait.iter().any(|reason| matches!(reason, Some(WaitReason::SearchLimit)));
    let (selection, selected_yd3, waits, planning_limited) = if strategy == "repair" {
        (
            &planning.repair.selection,
            planning.repair.volume_yd3,
            None,
            insertion_limited || planning.repair.budget_limited,
        )
    } else {
        (&planning.selection, planning.volume_yd3, Some(planning.wait.as_slice()), insertion_limited)
    };
    let output = Json::obj(vec![
        ("strategy", Json::str(&strategy)),
        ("objective", Json::str("MaximizeWholePourVolumeYd3")),
        ("scheduled_yd3", Json::Str(selected_yd3.to_string())),
        ("budget_limited", Json::Bool(planning_limited)),
        (
            "exact_optimum_yd3",
            planning.optimum.as_ref().map(|best| Json::Str(best.volume_yd3.to_string())).unwrap_or(Json::Null),
        ),
        ("pours", schedule(&expanded.instance, selection, waits, Some(&expanded.traces))),
    ]);
    Ok(Prepared { expanded, scenario, strategy, selection: selection.clone(), planning: output, planning_limited })
}

pub(super) fn degraded(stop: Stop) -> Option<&'static str> {
    match stop {
        Stop::EventLimit => Some("The simulation event budget ended before the supplied horizon or terminal state."),
        Stop::WorkLimit => Some("The simulation work budget ended before the supplied horizon or terminal state."),
        _ => None,
    }
}

pub(super) fn execution_fields(report: &simulation::Report, strategy: &str) -> Vec<(&'static str, Json)> {
    vec![
        (
            "execution_policy",
            Json::obj(vec![
                ("strategy", Json::str(strategy)),
                ("same_tick_precedence", Json::str("ReleaseThenRevealThenValidateThenAcquire")),
                ("queue_order", Json::str("DeskRankThenPourAndLoadIdentity")),
            ]),
        ),
        ("as_of_us", Json::Str(report.as_of.0.to_string())),
        ("until_us", Json::Str(report.until.0.to_string())),
        ("stopped_at_us", Json::Str(report.stopped_at.0.to_string())),
        ("stop", Json::str(stop(report.stop))),
        ("budget_limited", Json::Bool(degraded(report.stop).is_some())),
        ("work", Json::Str(report.work.to_string())),
        (
            "volume_balance",
            Json::obj(vec![
                ("requested_yd3", Json::Str(report.requested_yd3.to_string())),
                ("selected_yd3", Json::Str(report.selected_yd3.to_string())),
                ("delivered_yd3", Json::Str(report.delivered_yd3.to_string())),
                ("retained_yd3", Json::Str(report.retained_yd3.to_string())),
                ("unbatched_yd3", Json::Str(report.unbatched_yd3.to_string())),
            ]),
        ),
        ("loads", Json::Arr(report.loads.iter().map(load).collect())),
        ("events", Json::Arr(report.events.iter().enumerate().map(|(i, value)| event(i, value)).collect())),
    ]
}

pub(super) fn run_input(input: s::ScenarioInput) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let prepared = prepare(&input.value, &input.digest.to_hex())?;
    let report = simulation::simulate(&prepared.expanded, &prepared.selection, &prepared.scenario)?;
    let degraded = degraded(report.stop).or(if prepared.planning_limited {
        Some("The dispatch planner reached its search budget; the simulation describes only the plan that it had by then.")
    } else {
        None
    });
    let execution_fields = execution_fields(&report, &prepared.strategy);
    let result_digest = hash_domain(
        "fconc.dispatch.simulate.routes.report.v1",
        Json::obj(execution_fields.clone()).encode().as_bytes(),
    );
    let mut fields = vec![
        ("schema", Json::str("fconc.dispatch.simulate.routes.report.v1")),
        ("scope", Json::str("Sim")),
        ("conduct_scope", Json::str("TimingAndCapacityOnly")),
        ("permission_to_release", Json::Bool(false)),
        ("execution_model", Json::str("DeterministicSuppliedScenario")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("result_digest", Json::Str(result_digest.to_hex())),
        ("result_digest_domain", Json::str("fconc.dispatch.simulate.routes.report.v1")),
        ("planning", prepared.planning),
    ];
    fields.extend(execution_fields);
    fields.push(("supplied", input.value));
    Ok((VerbOutput::DispatchSimulate(JsonDocument(Json::obj(fields))), degraded))
}
