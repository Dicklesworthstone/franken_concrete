//! Bind complete returned-lot replay to fresh-batch dispatch capacity at one supplied decision.
use super::{CliError, Json, TripIdentity, s, string};
use crate::app::load_returns;
use fconc_core::dispatch::{returns as q, routes::Expanded};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::{Book, LotStatus};
use std::collections::BTreeMap;

const LIMITATION: &str = "Supplied Sim return inventory at this decision only. Active returned material withholds every new-batch alternative on its original truck throughout this snapshot; no future cleanup time is inferred. Inventory completeness, source custody and authority are not authenticated. Terminal receipts are supplied handoffs, not modeled blending, new-product quality or field execution. This mode does not bind rolling inventory history, evaluate driver HOS or authorize operational release.";

pub(super) struct PreparedInventory {
    book: Book,
    inventory: Json,
    original: q::Summary,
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

/// Audit the unfiltered expansion so ticket/load failures cannot hide independent occupied custody.
pub(super) fn prepare(expanded: &Expanded, value: &Json, digest: &str) -> Result<PreparedInventory, CliError> {
    let (book, inventory) = load_returns::evaluate(value, digest, "ContainingDispatchInputFile")?;
    let original = q::audit(expanded, &book)?;
    Ok(PreparedInventory { book, inventory, original })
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

/// Recompute the final filter from the book after all original ticket/load evidence has been consumed.
pub(super) fn qualify(
    expanded: Expanded,
    prepared: PreparedInventory,
    load_report: &Json,
) -> Result<(Expanded, Json), CliError> {
    let (expanded, final_custody) = q::qualify(expanded, &prepared.book)?;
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
        ("inventory", prepared.inventory),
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
