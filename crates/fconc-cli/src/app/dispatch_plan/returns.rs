//! Bind complete returned-lot replay to fresh-batch dispatch capacity at one supplied decision.
use super::{CliError, Json, TripIdentity, instant, s, string};
use crate::app::load_returns;
use fconc_core::dispatch::{Instance, Selection, replan, returns as q, routes::Expanded};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::LotStatus;
use fconc_core::time::ConcreteTime as Time;
use std::collections::BTreeMap;

const LIMITATION: &str = "Supplied Sim return inventory only. Active returned material withholds every new-batch alternative on its original truck throughout this snapshot; no future cleanup time is inferred. Rolling replay pins the opening inventory and prior event prefix, and preserves exact previously admitted progressing trip history. Additional returned loads require explicit conserved receive events; changing the opening inventory is not intake. Inventory completeness, source custody and authority are not authenticated. Terminal receipts are supplied handoffs, not modeled blending, new-product quality or field execution. This custody assessment does not evaluate driver HOS or authorize operational release.";

pub(super) struct PreparedInventory {
    inventory: Json,
    original: q::Summary,
    source: q::Prepared,
    supplied: Json,
    continuity: Json,
}

/// Private inventory prefix and exact trip admission advanced together after each verified revision.
pub(super) struct History {
    core: q::History,
    supplied: Json,
    observed: Time,
}

fn canonical(value: &Json) -> Json {
    match value {
        Json::Obj(fields) => {
            let mut fields: Vec<_> = fields.iter().map(|(key, value)| (key.clone(), canonical(value))).collect();
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            Json::Obj(fields)
        }
        Json::Arr(values) => Json::Arr(values.iter().map(canonical).collect()),
        _ => value.clone(),
    }
}

impl History {
    fn verify(&self, value: &Json, now: Time) -> Result<usize, CliError> {
        if now < self.observed {
            return Err(invalid("returned-inventory history cannot move to an earlier dispatch decision"));
        }
        for field in ["schema", "as_of_us", "money", "opening_lots"] {
            if s::required(value, field)? != s::required(&self.supplied, field)? {
                return Err(invalid(format!("rolling returned inventory must retain its original {field}")));
            }
        }
        let old = s::array(s::required(&self.supplied, "events")?, "prior returned events")?;
        let current = s::array(s::required(value, "events")?, "returned events")?;
        if !current.starts_with(old) {
            return Err(invalid("rolling returned inventory must retain the complete ordered event prefix"));
        }
        for event in &current[old.len()..] {
            if instant(event, "at_us")? < self.observed {
                return Err(invalid("new return events cannot precede the prior dispatch observation"));
            }
        }
        Ok(old.len())
    }
}

impl PreparedInventory {
    /// Bind the initial supplied timetable to the exact opening inventory and event history.
    pub(super) fn start(&self, model: &Instance, selection: &Selection) -> Result<History, CliError> {
        Ok(History {
            core: self.source.start(model, selection)?,
            supplied: self.supplied.clone(),
            observed: self.original.as_of,
        })
    }

    /// Carry continuity from the rolling report's opaque checkpoint, ignoring mutable output fields.
    pub(super) fn advance(&self, report: &replan::Report) -> Result<History, CliError> {
        Ok(History {
            core: self.source.advance(report)?,
            supplied: self.supplied.clone(),
            observed: self.original.as_of,
        })
    }
}

fn invalid(detail: impl Into<String>) -> CliError {
    CliError::domain(RefusalCode::InfeasibleAction, detail)
}

fn number(value: impl ToString) -> Json {
    Json::Str(value.to_string())
}

fn reference(pour: &str, load: &str, alternative: &str) -> Json {
    Json::obj(vec![("pour", Json::str(pour)), ("load", Json::str(load)), ("alternative", Json::str(alternative))])
}

fn boolean(value: &Json, key: &str) -> Result<bool, CliError> {
    match s::required(value, key)? {
        Json::Bool(value) => Ok(*value),
        _ => Err(invalid("candidate qualification lost its boolean verdict")),
    }
}

/// Extend a validated inventory prefix before auditing current candidates and retained Sim history.
pub(super) fn prepare_rolling(
    expanded: &Expanded,
    value: &Json,
    digest: &str,
    previous: Option<&History>,
) -> Result<PreparedInventory, CliError> {
    let supplied = canonical(value);
    let retained_events = previous.map(|old| old.verify(&supplied, expanded.instance.as_of)).transpose()?;
    let (book, inventory) = load_returns::evaluate(value, digest, "ContainingDispatchInputFile")?;
    let source = q::prepare(expanded, &book, previous.map(|old| &old.core))?;
    let original = source.summary().clone();
    let continuity = Json::obj(vec![
        (
            "basis",
            Json::str(if previous.is_some() { "AppendOnlySuppliedReturnReplay" } else { "InitialSuppliedInventory" }),
        ),
        ("previous_observed_us", previous.map_or(Json::Null, |old| number(old.observed.0))),
        ("retained_events", retained_events.map_or(Json::Null, number)),
        ("opening_intake", Json::str("FixedForReplay")),
        ("subsequent_intake", Json::str("ExplicitConservedReceiveEvents")),
    ]);
    Ok(PreparedInventory { inventory, original, source, supplied, continuity })
}

fn lot(value: &q::LotCustody) -> Result<Json, CliError> {
    let status = match &value.status {
        LotStatus::Returned => Json::obj(vec![("kind", Json::str("Returned"))]),
        LotStatus::Quarantined => Json::obj(vec![("kind", Json::str("Quarantined"))]),
        LotStatus::Reassigned { order } => {
            Json::obj(vec![("kind", Json::str("Reassigned")), ("order", Json::str(order))])
        }
        _ => return Err(invalid("truck custody witness contains an inactive material ancestor or handoff")),
    };
    Ok(Json::obj(vec![
        ("lot", Json::str(&value.lot)),
        ("root", Json::str(&value.root)),
        ("source_load", Json::str(&value.source_load)),
        ("source_ticket", Json::str(&value.source_ticket)),
        ("job", Json::str(&value.job)),
        ("mass_ug", number(value.amount.mass_ug)),
        ("physical_water_ug", number(value.amount.physical_water_ug)),
        ("first_contact_us", number(value.first_contact.0)),
        ("fresh_until_us", number(value.fresh_until.0)),
        (
            "reading",
            Json::obj(vec![
                ("at_us", number(value.reading.at.0)),
                ("revolutions", value.reading.revolutions.map_or(Json::Null, number)),
            ]),
        ),
        ("status", status),
    ]))
}

fn truck(value: &q::TruckCustody) -> Result<Json, CliError> {
    Ok(Json::obj(vec![
        ("truck", Json::str(&value.truck)),
        ("mass_ug", number(value.amount.mass_ug)),
        ("physical_water_ug", number(value.amount.physical_water_ug)),
        ("lots", Json::Arr(value.lots.iter().map(lot).collect::<Result<_, _>>()?)),
    ]))
}

/// Preserve the private original assessment for subsequent initial-selection or revision checkpointing.
pub(super) fn qualify_ref(
    expanded: Expanded,
    prepared: &PreparedInventory,
    load_report: &Json,
) -> Result<(Expanded, Json), CliError> {
    let (expanded, final_custody) = prepared.source.qualify(expanded)?;
    let mut load_results = BTreeMap::<TripIdentity, &Json>::new();
    // This is an internally generated, core-bounded report rather than a caller-supplied input array.
    let Json::Arr(original_candidates) = s::required(load_report, "candidates")? else {
        return Err(invalid("load qualification lost its original candidate array"));
    };
    for result in original_candidates {
        let identity = s::required(result, "identity")?;
        let key = (string(identity, "pour")?, string(identity, "load")?, string(identity, "alternative")?);
        if load_results.insert(key, result).is_some() {
            return Err(invalid("load qualification repeated an original candidate identity"));
        }
    }
    let mut admitted = 0_usize;
    let mut candidates = Vec::new();
    for custody in &prepared.original.candidates {
        let key = (custody.key.pour.clone(), custody.key.load.clone(), custody.alternative.clone());
        let load =
            load_results.remove(&key).ok_or_else(|| invalid("custody candidate lost its original load audit"))?;
        let load_admitted = boolean(load, "load_admitted")?;
        let ticket_admitted = boolean(load, "ticket_admitted")?;
        let accepted = custody.admitted && load_admitted && ticket_admitted;
        admitted += usize::from(accepted);
        let custody_refusal = custody.refusal.map_or(Json::Null, |code| Json::Str(code.to_string()));
        let prior_refusal = s::required(load, "refusal")?;
        let refusal = if prior_refusal == &Json::Null { custody_refusal.clone() } else { prior_refusal.clone() };
        candidates.push(Json::obj(vec![
            ("identity", reference(&custody.key.pour, &custody.key.load, &custody.alternative)),
            ("candidate", s::required(load, "candidate")?.clone()),
            ("retained_history", Json::Bool(custody.retained_history)),
            ("custody_admitted", Json::Bool(custody.admitted)),
            ("load_admitted", Json::Bool(load_admitted)),
            ("ticket_admitted", Json::Bool(ticket_admitted)),
            ("admitted", Json::Bool(accepted)),
            ("custody_refusal", custody_refusal),
            ("refusal", refusal),
            ("custody_truck", custody.custody_truck.as_ref().map_or(Json::Null, |id| Json::str(id))),
        ]));
    }
    if !load_results.is_empty() || admitted != final_custody.admitted {
        return Err(invalid("combined custody qualification disagrees with the filtered dispatch candidates"));
    }
    let trucks = prepared.original.custody.values().map(truck).collect::<Result<_, _>>()?;
    let output = Json::obj(vec![
        ("evaluation", Json::str("CompletedCustodyAudit")),
        ("scope", Json::str("SuppliedReturnCustodyAtDecision")),
        ("permission_to_release", Json::Bool(false)),
        ("as_of_us", number(prepared.original.as_of.0)),
        ("generated", number(candidates.len())),
        ("custody_admitted", number(prepared.original.admitted)),
        ("custody_withheld", number(prepared.original.withheld)),
        ("admitted", number(admitted)),
        ("withheld", number(candidates.len() - admitted)),
        ("candidates", Json::Arr(candidates)),
        ("trucks", Json::Arr(trucks)),
        ("inventory", prepared.inventory.clone()),
        ("continuity", prepared.continuity.clone()),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok((expanded, output))
}

/// Preserve the same stable natural audit reference on selected insertion, repair and oracle trips.
pub(super) fn link_schedule(mut schedule: Json) -> Json {
    if let Json::Arr(pours) = &mut schedule {
        for pour in pours {
            let Json::Obj(fields) = pour else { continue };
            let Some((_, Json::Arr(trips))) = fields.iter_mut().find(|(name, _)| name.as_str() == "trips") else {
                continue;
            };
            for trip in trips {
                let Some(reference) = trip.get("load_audit_ref").cloned() else { continue };
                if let Json::Obj(fields) = trip {
                    fields.push(("return_audit_ref".into(), reference));
                }
            }
        }
    }
    schedule
}
