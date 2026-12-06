//! Qualify generated alternatives against an explicitly supplied ticket at proposed departure.
use super::routes::{Expanded, Trace};
use super::{Trip, invalid};
use crate::conduct::{
    AnchorEvent, CheckStage, ClockAnchor, DischargeCheck, DischargeTerm, LoadClock, LoadReading, check_sim_discharge,
};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime as Time, Span};
use crate::units::{Result, UnitError};
use std::collections::BTreeMap;

/// Which concrete discharge event the supplied contract constrains.
#[derive(Clone, Copy)]
pub enum Assessment {
    /// Start of pumping.
    Start,
    /// Completion of this load's discharge.
    Finish,
}

/// First contact follows the material. Existing lots retain their original timestamp when rescheduled.
#[derive(Clone, Copy)]
pub enum Contact {
    /// Fresh batch, with first contact assumed at the supplied batch start.
    FreshBatchStart,
    /// Evidence of a fixed first cement–water contact for this load.
    Observed(Time),
}

/// Candidate identity for a separately supplied drum revolution forecast.
pub type ForecastKey = (String, String, Time, Span);

/// Supplied cumulative and forecast turns for one particular route timing.
pub struct Turns {
    /// Cumulative reading at proposed departure.
    pub departed: u32,
    /// Cumulative at the stated arrival/pour-start anchor when applicable.
    pub stated_anchor: Option<u32>,
    /// Forecast additional turns between departure and the contractual assessment event.
    pub to_assessment: u32,
}

/// Contact and optional drum evidence for a single requested load.
pub struct Material {
    /// First-contact provenance.
    pub contact: Contact,
    /// Complete turn forecasts for individual alternatives using (route, truck, batch, site hold).
    pub turns: BTreeMap<ForecastKey, Turns>,
}

/// Synthetic order term and load evidence.
pub struct Ticket {
    /// Registered conduct type binding source, edition, clock, validity and one or both limits.
    pub term: DischargeTerm,
    /// Supplied dated C94 label associated with the scenario-local rule edition.
    pub edition: String,
    /// Start or finish as stipulated by the scenario.
    pub assessment: Assessment,
    /// Exactly one material history per load identity.
    pub materials: BTreeMap<String, Material>,
}

/// Plan-time evidence. Actual discharge requires actual observations.
pub struct Evidence {
    /// Contractual evaluation event.
    pub assessment: Assessment,
    /// Governing source, validity, edition id, clock and limits.
    pub term: DischargeTerm,
    /// Dated edition label.
    pub edition: String,
    /// First physical cement–water contact of this load.
    pub contact: Time,
    /// Predicted contractual assessment time.
    pub at: Time,
    /// Exact margins and ages from the shared conduct gate.
    pub check: DischargeCheck,
}

/// A timing alternative withheld before capacity planning.
pub struct Withheld {
    /// Order, load and trip identities in the input.
    pub identity: (String, String, String),
    /// Conduct refusal and its candidate-specific explanation.
    pub error: UnitError,
}

/// Number of generated timings admitted or withheld by the ticket forecast.
#[derive(Default)]
pub struct Summary {
    /// Both limits and the term's half-open validity support the planned assessment.
    pub admitted: usize,
    /// FCONC-REF-101, a predicted contractual limit was exceeded.
    pub overrun: usize,
    /// FCONC-REF-102, validity, reading or ordering evidence is insufficient.
    pub unsupported: usize,
    /// Candidate-level explanations for operators.
    pub withheld: Vec<Withheld>,
}

fn term_error(reason: impl Into<String>) -> UnitError {
    UnitError::new(RefusalCode::DischargeTermUnmet, reason)
}

fn check(ticket: &Ticket, contact: Time, turns: Option<&Turns>, trip: &Trip, trace: &Trace) -> Result<Evidence> {
    let at = match ticket.assessment {
        Assessment::Start => trip.discharge,
        Assessment::Finish => trip.finish,
    };
    let reading = LoadReading { at: trip.depart, revolutions: turns.map(|t| t.departed) };
    if let Some(t) = turns {
        if contact == trip.depart && t.departed != 0 {
            return Err(term_error("first-contact and departure turn readings disagree at the same event"));
        }
        match ticket.term.clock() {
            ClockAnchor::FirstContact if t.stated_anchor.is_some_and(|v| v != 0) => {
                return Err(term_error("first-contact turn origin must be zero"));
            }
            ClockAnchor::Stated(AnchorEvent::Departed) if t.stated_anchor.is_some_and(|v| v != t.departed) => {
                return Err(term_error("departure and named-anchor turn readings disagree"));
            }
            _ => {}
        }
    }
    let stated = match ticket.term.clock() {
        ClockAnchor::FirstContact => None,
        ClockAnchor::Stated(AnchorEvent::Departed) => Some((AnchorEvent::Departed, reading)),
        ClockAnchor::Stated(event) => {
            let anchor = if event == AnchorEvent::Arrived { trace.arrived } else { trip.discharge };
            Some((event, LoadReading { at: anchor, revolutions: turns.and_then(|t| t.stated_anchor) }))
        }
    };
    if let (Some((_, r)), Some(t)) = (stated, turns) {
        if r.at == trip.depart && r.revolutions.is_some_and(|v| v != t.departed) {
            return Err(term_error("coincident departure and clock anchor require the same turn reading"));
        }
        if r.at == at
            && r.revolutions.is_some_and(|v| u64::from(v) != u64::from(t.departed) + u64::from(t.to_assessment))
        {
            return Err(term_error("coincident assessment and clock anchor require the same turn reading"));
        }
    }
    // The simulated calendar is already timed at physical departure. It supplies the entire
    // remaining elapsed interval. A live release would require its own measured decision latency.
    let check = check_sim_discharge(
        Some(&ticket.term),
        LoadClock { first_contact: contact, stated },
        reading,
        CheckStage::Release {
            to_discharge: at.since(trip.depart)?,
            latency: Span::ZERO,
            to_discharge_revs: turns.map(|t| t.to_assessment),
            latency_revs: Some(0),
        },
    )
    .map_err(|error| UnitError::new(error.code, error.reason))?;
    Ok(Evidence {
        assessment: ticket.assessment,
        term: ticket.term,
        edition: ticket.edition.clone(),
        contact,
        at,
        check,
    })
}

/// Apply the supplied terms before any insertion, exchange or oracle search. A stale or unsupported
/// candidate cannot enter a complete pour. A missing whole ticket makes the ticketed scenario invalid.
pub fn qualify(mut expanded: Expanded, mut tickets: BTreeMap<String, Ticket>) -> Result<(Expanded, Summary)> {
    if expanded.instance.pours.len() != expanded.traces.len() {
        return Err(invalid("route evidence count does not match the pour count"));
    }
    let mut summary = Summary::default();
    for (p, traces) in expanded.instance.pours.iter_mut().zip(&mut expanded.traces) {
        let mut ticket =
            tickets.remove(&p.id).ok_or_else(|| term_error(format!("missing discharge ticket for pour {}", p.id)))?;
        if !crate::conduct::is_dated_c94_label(&ticket.edition) {
            return Err(term_error("ticket requires a dated C94 edition label"));
        }
        if p.loads.len() != traces.len() {
            return Err(invalid("route evidence count does not match the load count"));
        }
        for (l, records) in p.loads.iter_mut().zip(traces) {
            if l.alternatives.len() != records.len() {
                return Err(invalid("every route alternative requires its timing trace"));
            }
            let mut material = ticket
                .materials
                .remove(&l.id)
                .ok_or_else(|| term_error(format!("missing material history for {}/{}", p.id, l.id)))?;
            let mut admitted = Vec::new();
            let mut evidence = Vec::new();
            for (trip, mut trace) in std::mem::take(&mut l.alternatives).into_iter().zip(std::mem::take(records)) {
                let key = (trace.route.clone(), trip.truck.clone(), trip.batch, trace.added_hold);
                let turns = material.turns.remove(&key);
                let contact = match material.contact {
                    Contact::FreshBatchStart => trip.batch,
                    Contact::Observed(t) => t,
                };
                match check(&ticket, contact, turns.as_ref(), &trip, &trace) {
                    Ok(verified) => {
                        trace.ticket = Some(verified);
                        admitted.push(trip);
                        evidence.push(trace);
                        summary.admitted += 1;
                    }
                    Err(e) if matches!(e.code, RefusalCode::LoadPastSpecAge | RefusalCode::DischargeTermUnmet) => {
                        if e.code == RefusalCode::LoadPastSpecAge {
                            summary.overrun += 1;
                        } else {
                            summary.unsupported += 1;
                        }
                        summary.withheld.push(Withheld { identity: (p.id.clone(), l.id.clone(), trip.id), error: e });
                    }
                    Err(e) => return Err(e),
                }
            }
            if !material.turns.is_empty() {
                return Err(invalid(format!(
                    "revolution forecast identifies no timing alternative for {}/{}",
                    p.id, l.id
                )));
            }
            l.alternatives = admitted;
            *records = evidence;
        }
        if !ticket.materials.is_empty() {
            return Err(invalid("ticket references an unknown load"));
        }
    }
    if !tickets.is_empty() {
        return Err(invalid("ticket references an unknown pour"));
    }
    Ok((expanded, summary))
}
