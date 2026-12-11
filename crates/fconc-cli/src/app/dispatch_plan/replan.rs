//! Replay rolling revisions without accepting caller-authored internal checkpoints.
mod qualified;

use super::{CliError, Instance, Json, JsonDocument, Selection, VerbOutput, instant, s, string};
use fconc_core::dispatch::WaitReason;
use fconc_core::dispatch::replan::{self, FrozenReason, HoldReason, LoadKey, Report, Status};
use std::collections::{BTreeMap, BTreeSet};

const MAX_REVISIONS: usize = 32;

fn snapshot(doc: &Json) -> Result<Instance, CliError> {
    s::object(doc, "dispatch snapshot", &["schema", "as_of_us", "resources", "commitments", "pours"])?;
    if string(doc, "schema")? != "fconc.dispatch.plan.v1" {
        return Err(CliError::usage("each snapshot must use fconc.dispatch.plan.v1 finite trip alternatives"));
    }
    super::instance(doc, super::load)
}

fn selection(doc: &Json, initial: &Instance) -> Result<Selection, CliError> {
    let mut pours = BTreeMap::new();
    for row in s::array(doc, "selection")? {
        s::object(row, "selection", &["pour", "trips"])?;
        let name = string(row, "pour")?;
        if pours.insert(name, s::required(row, "trips")?).is_some() {
            return Err(CliError::usage("selection must not repeat a pour"));
        }
    }
    let mut selected = Vec::new();
    for pour in &initial.pours {
        let trips = pours.remove(&pour.id).ok_or_else(|| {
            CliError::usage(format!("selection must include pour {:?}, using null trips if waitlisted", pour.id))
        })?;
        if matches!(trips, Json::Null) {
            selected.push(None);
            continue;
        }
        let mut loads = BTreeMap::new();
        for row in s::array(trips, "selected trips")? {
            s::object(row, "selected trip", &["load", "alternative"])?;
            if loads.insert(string(row, "load")?, string(row, "alternative")?).is_some() {
                return Err(CliError::usage("selection must not repeat a load within a pour"));
            }
        }
        let mut choices = Vec::new();
        for load in &pour.loads {
            let name = loads
                .remove(&load.id)
                .ok_or_else(|| CliError::usage(format!("selected pour {:?} is missing load {:?}", pour.id, load.id)))?;
            let index = load.alternatives.iter().position(|t| t.id == name).ok_or_else(|| {
                CliError::usage(format!("unknown original alternative {name:?} for {:?}/{:?}", pour.id, load.id))
            })?;
            choices.push(index);
        }
        if !loads.is_empty() {
            return Err(CliError::usage("selection names a load outside its original pour"));
        }
        selected.push(Some(choices));
    }
    if !pours.is_empty() {
        return Err(CliError::usage("selection names a pour outside the original snapshot"));
    }
    Ok(selected)
}

fn frozen(doc: &Json) -> Result<BTreeSet<LoadKey>, CliError> {
    let mut fixed = BTreeSet::new();
    for row in s::array(s::required(doc, "frozen")?, "frozen")? {
        s::object(row, "frozen load", &["pour", "load"])?;
        if !fixed.insert((string(row, "pour")?, string(row, "load")?)) {
            return Err(CliError::usage("explicitly frozen loads must not be repeated"));
        }
    }
    Ok(fixed)
}

fn frozen_reason(reason: FrozenReason) -> &'static str {
    match reason {
        FrozenReason::Completed => "Completed",
        FrozenReason::Started => "Started",
        FrozenReason::Explicit => "Explicit",
        FrozenReason::Imminent => "Imminent",
    }
}

fn hold_reason(reason: HoldReason) -> &'static str {
    match reason {
        HoldReason::FrozenAlternativeWithdrawn => "FrozenAlternativeWithdrawn",
        HoldReason::FrozenAlternativeChanged => "FrozenAlternativeChanged",
        HoldReason::FrozenWindowViolation => "FrozenWindowViolation",
        HoldReason::FrozenCapacityConflict => "FrozenCapacityConflict",
        HoldReason::FrozenConductConflict => "FrozenConductConflict",
        HoldReason::NoFeasibleContinuation => "NoFeasibleContinuation",
        HoldReason::ContinuationSearchLimit => "ContinuationSearchLimit",
        HoldReason::FrozenStartUnconfirmed => "FrozenStartUnconfirmed",
    }
}

pub(super) fn report(id: &str, result: &Report, current: &Instance) -> Json {
    let pours = result
        .pours
        .iter()
        .zip(&current.pours)
        .map(|(outcome, pour)| {
            let trips = outcome
                .trips
                .as_ref()
                .map(|trips| {
                    Json::Arr(
                        trips
                            .iter()
                            .zip(&pour.loads)
                            .map(|(trip, load)| super::trip_output(&load.id, load.volume_yd3, trip, None))
                            .collect(),
                    )
                })
                .unwrap_or(Json::Null);
            let holds = outcome
                .holds
                .iter()
                .map(|hold| {
                    Json::obj(vec![
                        ("load", hold.load.as_ref().map(|s| Json::str(s)).unwrap_or(Json::Null)),
                        ("reason", Json::str(hold_reason(hold.reason))),
                        ("detail", Json::str(&hold.detail)),
                    ])
                })
                .collect();
            Json::obj(vec![
                ("pour", Json::str(&outcome.pour)),
                ("pump", Json::str(&outcome.pump)),
                (
                    "status",
                    Json::str(match outcome.status {
                        Status::Scheduled => "Scheduled",
                        Status::Completed => "Completed",
                        Status::Held => "Held",
                        Status::Waitlisted => "Waitlisted",
                    }),
                ),
                ("trips", trips),
                (
                    "wait_reason",
                    outcome
                        .wait
                        .map(|reason| {
                            Json::str(match reason {
                                WaitReason::InfeasibleWithPriorBookings => "InfeasibleWithPriorBookings",
                                WaitReason::SearchLimit => "SearchLimit",
                            })
                        })
                        .unwrap_or(Json::Null),
                ),
                ("holds", Json::Arr(holds)),
            ])
        })
        .collect();
    let history = result
        .frozen
        .iter()
        .map(|frozen| {
            Json::obj(vec![
                ("pour", Json::str(&frozen.pour)),
                ("pump", Json::str(&frozen.pump)),
                ("reason", Json::str(frozen_reason(frozen.reason))),
                ("trip", super::trip_output(&frozen.load, frozen.volume_yd3, &frozen.trip, None)),
            ])
        })
        .collect();
    let loads: BTreeMap<_, _> = current
        .pours
        .iter()
        .flat_map(|p| p.loads.iter().map(move |l| ((p.id.as_str(), l.id.as_str()), l.volume_yd3)))
        .collect();
    let changes = result
        .changes
        .iter()
        .map(|change| {
            let volume = loads[&(change.pour.as_str(), change.load.as_str())];
            Json::obj(vec![
                ("pour", Json::str(&change.pour)),
                ("load", Json::str(&change.load)),
                ("previous", super::trip_output(&change.load, volume, &change.previous, None)),
                (
                    "replacement",
                    change
                        .replacement
                        .as_ref()
                        .map(|trip| super::trip_output(&change.load, volume, trip, None))
                        .unwrap_or(Json::Null),
                ),
            ])
        })
        .collect();
    Json::obj(vec![
        ("id", Json::str(id)),
        ("as_of_us", Json::Str(result.as_of.0.to_string())),
        ("freeze_until_us", Json::Str(result.freeze_until.0.to_string())),
        ("complete_pour_yd3", Json::Str(result.complete_pour_yd3.to_string())),
        ("discharged_yd3", Json::Str(result.discharged_yd3.to_string())),
        ("warm_started_pours", Json::Str(result.warm_started_pours.to_string())),
        ("budget_limited", Json::Bool(result.budget_limited)),
        ("dispatch_withheld", Json::Bool(result.dispatch_withheld)),
        ("frozen", Json::Arr(history)),
        ("pours", Json::Arr(pours)),
        ("changes", Json::Arr(changes)),
    ])
}

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let doc = &input.value;
    s::object(doc, "dispatch replan", &["schema", "initial", "selection", "revisions"])?;
    if string(doc, "schema")? == "fconc.dispatch.qualified-replan.v1" {
        return qualified::run(doc, &input.digest.to_hex());
    }
    if string(doc, "schema")? != "fconc.dispatch.replan.v1" {
        return Err(CliError::usage("expected fconc.dispatch.replan.v1 or fconc.dispatch.qualified-replan.v1"));
    }
    let initial = snapshot(s::required(doc, "initial")?)?;
    let selected = selection(s::required(doc, "selection")?, &initial)?;
    let revisions = s::array(s::required(doc, "revisions")?, "revisions")?;
    if revisions.is_empty() || revisions.len() > MAX_REVISIONS {
        return Err(CliError::usage(format!("expected 1..={MAX_REVISIONS} dispatch revisions")));
    }
    let mut ids = BTreeSet::new();
    let mut previous = None;
    let mut reports = Vec::new();
    for revision in revisions {
        s::object(revision, "revision", &["id", "scenario", "freeze_until_us", "frozen"])?;
        let id = string(revision, "id")?;
        if id.trim().is_empty() || !ids.insert(id.clone()) {
            return Err(CliError::usage("revision ids must be nonempty and unique"));
        }
        let current = snapshot(s::required(revision, "scenario")?)?;
        let freeze_until = instant(revision, "freeze_until_us")?;
        let fixed = frozen(revision)?;
        let next = match previous.as_ref() {
            None => replan::replan(&initial, &selected, &current, freeze_until, &fixed)?,
            Some(prior) => replan::resume(prior, &current, freeze_until, &fixed)?,
        };
        reports.push(report(&id, &next, &current));
        previous = Some(next);
    }
    Ok(VerbOutput::DispatchReplan(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("history_basis", Json::str("SuppliedSimTimetable")),
        ("conduct_scope", Json::str("TimingAndCapacityOnly")),
        ("initial_as_of_us", Json::Str(initial.as_of.0.to_string())),
        ("initial_pours", super::schedule(&initial, &selected, None, None)),
        ("revisions", Json::Arr(reports)),
    ]))))
}
