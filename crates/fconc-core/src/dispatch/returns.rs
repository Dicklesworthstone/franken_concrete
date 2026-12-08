//! Snapshot truck-custody qualification for new batching on supplied route alternatives.
//!
//! An active returned lot occupies its original truck through expiry, quarantine and reassignment.
//! A snapshot supplies no future cleanup time: every new batch on that truck remains withheld.
//! Run [`audit`] on the original expansion to retain independent custody reasons, then run the existing
//! ticket/load qualifiers, and finally [`qualify`] their surviving expansion. All scheduling paths must
//! consume that final instance. This module neither authenticates inventory completeness nor authorizes
//! release or models blending. The separate opaque [`History`] binds retained rolling trips to their
//! original admission and phase timing; current custody never retroactively changes an executed trip.

mod history;
pub use history::{History, Prepared, prepare};

use super::load_limits::{CandidateKey, candidate_key};
use super::routes::Expanded;
use super::{Kind, invalid};
use crate::conduct::LoadReading;
use crate::refusal::RefusalCode;
use crate::returns::{Amount, Book, LotStatus};
use crate::time::ConcreteTime as Time;
use crate::units::{Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

/// One active descendant establishing supplied material custody of its original truck.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LotCustody {
    /// Current active concrete lot, never a consumed ancestor or terminal stream.
    pub lot: String,
    /// Opening lot preserving immutable source declarations.
    pub root: String,
    /// Original source load, distinct from a requested fresh dispatch load.
    pub source_load: String,
    /// Original supplied ticket reference, not a new load's discharge term.
    pub source_ticket: String,
    /// Original return-cost job.
    pub job: String,
    /// Wet concrete and contained physical water remaining on the truck.
    pub amount: Amount,
    /// Inherited first material contact; no new batch clock is fabricated.
    pub first_contact: Time,
    /// Inherited fresh-use deadline; crossing it does not release custody.
    pub fresh_until: Time,
    /// Latest valid supplied material-turn observation.
    pub reading: LoadReading,
    /// Returned, quarantined or reassigned status at the decision.
    pub status: LotStatus,
}

/// Custody witness stored once for a truck rather than copied into every candidate result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TruckCustody {
    /// Exact registered one-slot dispatch truck identity.
    pub truck: String,
    /// Sum across active returned descendants, excluding consumed ancestors and terminal handoffs.
    pub amount: Amount,
    /// Deterministic lot-id order, with the original material and source identities retained.
    pub lots: Vec<LotCustody>,
}

/// Independent supplied-custody result for an original named timing alternative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateResult {
    /// Natural route/truck/start/hold identity, unchanged by qualification.
    pub key: CandidateKey,
    /// Original generated alternative id, independent of filtered array positions.
    pub alternative: String,
    /// Exact previously admitted, progressing trip whose batch has already begun in the supplied Sim history.
    pub retained_history: bool,
    /// Passed this custody check only; ticket, load and all other checks remain independent.
    pub admitted: bool,
    /// Occupied supplied truck capacity refuses 866.
    pub refusal: Option<RefusalCode>,
    /// Key of the shared truck witness when active returned inventory excludes this alternative.
    pub custody_truck: Option<String>,
}

/// Snapshot custody evidence for every candidate received by this audit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// Exact common return-book and dispatch decision clock.
    pub as_of: Time,
    /// Only occupied trucks, ordered by exact registered truck identity.
    pub custody: BTreeMap<String, TruckCustody>,
    /// Results in received pour/load/alternative order; use original audit for all generated candidates.
    pub candidates: Vec<CandidateResult>,
    /// Received candidates with no supplied active return-custody conflict.
    pub admitted: usize,
    /// Received candidates excluded by active return custody.
    pub withheld: usize,
}

impl Summary {
    /// Find an original candidate independently of later alternative-index remapping.
    #[must_use]
    pub fn for_trip(&self, pour: &str, load: &str, alternative: &str) -> Option<&CandidateResult> {
        self.candidates.iter().find(|candidate| {
            candidate.key.pour == pour && candidate.key.load == load && candidate.alternative == alternative
        })
    }
}

fn add_amount(left: Amount, right: Amount) -> Result<Amount> {
    let overflow = || UnitError::new(RefusalCode::QuantityOverflow, "truck return custody exceeds i128 micrograms");
    Ok(Amount {
        mass_ug: left.mass_ug.checked_add(right.mass_ug).ok_or_else(overflow)?,
        physical_water_ug: left.physical_water_ug.checked_add(right.physical_water_ug).ok_or_else(overflow)?,
    })
}

fn custody(expanded: &Expanded, book: &Book) -> Result<BTreeMap<String, TruckCustody>> {
    if book.clock() != expanded.instance.as_of {
        return Err(invalid("returned inventory and dispatch must have exactly the same decision clock"));
    }
    book.check_intake_history()?;
    // Bind every declared source truck, including a terminal source, before asserting
    // that a supplied inventory has no active custody. Unknown resources are not aliases.
    for opening in book.sources() {
        if expanded.instance.resources.get(&opening.truck) != Some(&(Kind::Truck, 1)) {
            return Err(invalid(format!(
                "returned source truck {:?} is not an exact registered one-slot dispatch truck",
                opening.truck
            )));
        }
    }
    let mut result = BTreeMap::<String, TruckCustody>::new();
    for lot in book.lots().values() {
        if !matches!(lot.status, LotStatus::Returned | LotStatus::Quarantined | LotStatus::Reassigned { .. }) {
            continue;
        }
        let source = book.source(&lot.root).ok_or_else(|| invalid("active returned lot lost its source root"))?;
        let witness = result.entry(source.truck.clone()).or_insert_with(|| TruckCustody {
            truck: source.truck.clone(),
            amount: Amount { mass_ug: 0, physical_water_ug: 0 },
            lots: Vec::new(),
        });
        witness.amount = add_amount(witness.amount, lot.amount)?;
        witness.lots.push(LotCustody {
            lot: lot.id.clone(),
            root: lot.root.clone(),
            source_load: source.source_load.clone(),
            source_ticket: source.source_ticket.clone(),
            job: source.job.clone(),
            amount: lot.amount,
            first_contact: lot.first_contact,
            fresh_until: lot.fresh_until,
            reading: lot.reading,
            status: lot.status.clone(),
        });
    }
    Ok(result)
}

/// Audit all received future candidates without changing either the route expansion or return inventory.
///
/// Evaluate the original expansion here before ticket/load filtering when a complete independent custody
/// report is required. Missing/mismatched clocks, resources, trace shapes or natural keys refuse 606.
/// Any pre-decision batch start refuses 606: this snapshot API grants no verified-history exception.
pub fn audit(expanded: &Expanded, book: &Book) -> Result<Summary> {
    audit_inner(expanded, book, None)
}

fn audit_inner(expanded: &Expanded, book: &Book, history: Option<&History>) -> Result<Summary> {
    expanded.instance.validate()?;
    let custody = custody(expanded, book)?;
    if expanded.instance.pours.len() != expanded.traces.len() {
        return Err(invalid("custody audit requires matching route evidence for every pour"));
    }
    let mut candidates = Vec::new();
    let mut keys = BTreeSet::new();
    for (pour, pour_traces) in expanded.instance.pours.iter().zip(&expanded.traces) {
        if pour.loads.len() != pour_traces.len() {
            return Err(invalid("custody audit requires matching route evidence for every load"));
        }
        for (load, traces) in pour.loads.iter().zip(pour_traces) {
            if load.alternatives.len() != traces.len() {
                return Err(invalid("custody audit requires an aligned route trace for every candidate"));
            }
            for (trip, trace) in load.alternatives.iter().zip(traces) {
                let retained_history = match history {
                    Some(history) => history.retained(&pour.id, &load.id, trip, trace, expanded.instance.as_of)?,
                    None => false,
                };
                if trip.batch < expanded.instance.as_of && history.is_none() {
                    return Err(invalid(
                        "return custody qualification supports new batching only; past history requires a separate bound replay",
                    ));
                }
                if trace.route.trim().is_empty()
                    || trace.added_hold.0 < 0
                    || trace.arrived < trip.depart
                    || trace.arrived > trip.discharge
                    || trace.washed < trip.finish
                    || trace.back < trace.washed
                    || trace.back > trip.returned
                {
                    return Err(invalid("custody audit received an inconsistent route timing trace"));
                }
                let key = candidate_key(&pour.id, &load.id, trip, trace);
                if !keys.insert(key.clone()) {
                    return Err(invalid("custody audit received duplicate natural candidate identities"));
                }
                let unconfirmed = trip.batch < expanded.instance.as_of && !retained_history;
                let occupied = !retained_history && custody.contains_key(&trip.truck);
                candidates.push(CandidateResult {
                    key,
                    alternative: trip.id.clone(),
                    retained_history,
                    admitted: !occupied && !unconfirmed,
                    refusal: if unconfirmed {
                        Some(RefusalCode::InfeasibleAction)
                    } else {
                        occupied.then_some(RefusalCode::CapacityDoubleAllocated)
                    },
                    custody_truck: occupied.then(|| trip.truck.clone()),
                });
            }
        }
    }
    if candidates.len() > expanded.counts.generated {
        return Err(invalid("custody candidate count exceeds the original route generation count"));
    }
    let admitted = candidates.iter().filter(|candidate| candidate.admitted).count();
    Ok(Summary { as_of: book.clock(), custody, withheld: candidates.len() - admitted, candidates, admitted })
}

/// Independently recompute custody and retain only future alternatives whose trucks have no active return stock.
///
/// Run after the existing ticket/load qualifiers so their complete original evidence is still consumed.
/// Existing traces, attached ticket checks, trip ids and generation diagnostics are preserved. This function
/// never accepts a caller-edited [`Summary`] as permission and never mutates the supplied return book.
pub fn qualify(mut expanded: Expanded, book: &Book) -> Result<(Expanded, Summary)> {
    let summary = audit(&expanded, book)?;
    for (pour, pour_traces) in expanded.instance.pours.iter_mut().zip(&mut expanded.traces) {
        for (load, traces) in pour.loads.iter_mut().zip(pour_traces) {
            let mut retained = Vec::new();
            let mut retained_traces = Vec::new();
            for (trip, trace) in std::mem::take(&mut load.alternatives).into_iter().zip(std::mem::take(traces)) {
                if !summary.custody.contains_key(&trip.truck) {
                    retained.push(trip);
                    retained_traces.push(trace);
                }
            }
            load.alternatives = retained;
            *traces = retained_traces;
        }
    }
    Ok((expanded, summary))
}
