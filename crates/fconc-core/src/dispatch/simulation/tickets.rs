//! Explicit discharge terms applied to actual supplied-Sim execution events.
//!
//! Stage-addressed observations become readings only when that stage is reached. Release uses a
//! separately supplied revolution forecast and the executor's earliest nominal remaining route;
//! realized future delays and actual arrival/discharge observations never become release forecasts.

use super::{Actual, LoadKey, Report as PhysicalReport};
use crate::conduct::{
    AnchorEvent, CheckStage, ClockAnchor, ConductError, DischargeCheck, DischargeTerm, LoadClock, LoadReading,
    check_sim_discharge, is_dated_c94_label,
};
use crate::dispatch::{
    invalid,
    routes::Expanded,
    tickets::{Assessment, Contact},
};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime as Time, Span};
use crate::units::{Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

/// Exactly one explicit ticket for every original requested load, including unselected orders.
pub type TicketSet = BTreeMap<LoadKey, Ticket>;

/// A start-assessed term with independent actual observations and release prediction inputs.
#[derive(Clone)]
pub struct Ticket {
    /// Source, edition identity, validity, clock anchor and explicit limits.
    pub term: DischargeTerm,
    /// Dated synthetic edition label; no current-edition lookup or default is inferred.
    pub edition: String,
    /// This execution slice accepts start assessment only; finish assessment explicitly refuses.
    pub assessment: Assessment,
    /// Fresh contact binds to actual batch start; an observed contact never moves.
    pub contact: Contact,
    /// Actual cumulative observations, consumed only at their corresponding execution stages.
    pub readings: Option<Readings>,
    /// Explicit remaining-turn prediction used only at actual release admission.
    pub release_forecast: Option<ReleaseForecast>,
}

/// Cumulative drum revolutions since first cement-water contact at actual lifecycle events.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Readings {
    /// Observation at the actual departure decision.
    pub departure_revs: u32,
    /// Observation when the actual arrival event occurs.
    pub arrival_revs: u32,
    /// Observation at an otherwise feasible actual pump admission decision.
    pub discharge_revs: u32,
}

/// Forecast values are never actual arrival or discharge readings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReleaseForecast {
    /// Predicted additional turns from departure decision through discharge start.
    pub to_discharge_revs: u32,
    /// Forecast cumulative reading at a source-stated future anchor, if needed by the term.
    pub stated_anchor_revs: Option<u32>,
}

/// The physical admission decision that owns a check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    /// Actual release decision using an explicitly labeled prediction of discharge start.
    Release,
    /// Actual discharge start decision after sequence, site hold and pump availability.
    Discharge,
}

/// Earliest nominal future clocks and explicitly supplied turn forecasts at release.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Prediction {
    /// Actual release time plus the selected route's nominal outbound duration.
    pub arrived: Time,
    /// Nominal arrival, customer opening and selected site hold; excludes future queues and delays.
    pub discharge: Time,
    /// Explicit predicted additional revolutions; never the future actual observation.
    pub to_discharge_revs: Option<u32>,
    /// Explicit forecast anchor reading; never a future actual observation.
    pub stated_anchor_revs: Option<u32>,
}

/// One gate result tied to the physical event that committed its decision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Check {
    /// Original material/load identity.
    pub load: LoadKey,
    /// Release or actual discharge admission.
    pub stage: Stage,
    /// Actual decision time.
    pub at: Time,
    /// Index of the owning Departed, DischargeStarted or Held event in the physical report.
    pub event_index: usize,
    /// Immutable physical contact and the applicable contractual anchor. Future release anchors
    /// are predictions explicitly identified by `stage` and `prediction`.
    pub clock: LoadClock,
    /// Actual current-stage reading; never a forecast or a later observation.
    pub reading: LoadReading,
    /// Predicted start at release, actual start at discharge; never a future completion.
    pub assessment_at: Time,
    /// Present only at release; omitted at actual discharge.
    pub prediction: Option<Prediction>,
    /// Shared conduct-checker result, including registered 101/102 refusals.
    pub result: std::result::Result<DischargeCheck, ConductError>,
}

/// The physical execution and all gate decisions committed by its emitted event prefix.
#[derive(Debug)]
pub struct Report {
    /// Actual lifecycle and conservation accounting, including all retained material.
    pub physical: PhysicalReport,
    /// At most two committed checks per selected load, in event order.
    pub checks: Vec<Check>,
}

fn error(reason: &'static str) -> ConductError {
    ConductError { code: RefusalCode::DischargeTermUnmet, reason }
}

fn invalid_term(reason: &'static str) -> UnitError {
    UnitError::new(RefusalCode::DischargeTermUnmet, reason)
}

pub(super) fn validate(expanded: &Expanded, tickets: &TicketSet) -> Result<()> {
    let mut expected = BTreeSet::new();
    for pour in &expanded.instance.pours {
        for load in &pour.loads {
            let key = LoadKey { pour: pour.id.clone(), load: load.id.clone() };
            let ticket = tickets.get(&key).ok_or_else(|| invalid_term("missing actual-execution discharge ticket"))?;
            expected.insert(key);
            if !is_dated_c94_label(&ticket.edition) {
                return Err(invalid_term("actual-execution ticket requires a dated C94 edition label"));
            }
            if matches!(ticket.assessment, Assessment::Finish) {
                return Err(invalid_term("actual-execution tickets require explicit discharge-start assessment"));
            }
            if ticket.term.limit_revs().is_some() && (ticket.readings.is_none() || ticket.release_forecast.is_none()) {
                return Err(invalid_term(
                    "revolution-limited execution requires actual stage readings and a separate release forecast",
                ));
            }
            if let Some(readings) = ticket.readings {
                if readings.departure_revs > readings.arrival_revs || readings.arrival_revs > readings.discharge_revs {
                    return Err(invalid_term("actual cumulative stage readings must be monotone"));
                }
            }
            if let Some(forecast) = ticket.release_forecast {
                let readings = ticket
                    .readings
                    .ok_or_else(|| invalid_term("a release turn forecast requires an actual departure reading"))?;
                let total = u64::from(readings.departure_revs) + u64::from(forecast.to_discharge_revs);
                match ticket.term.clock() {
                    ClockAnchor::FirstContact if forecast.stated_anchor_revs.is_some_and(|value| value != 0) => {
                        return Err(invalid_term("first-contact turn origin must be zero"));
                    }
                    ClockAnchor::Stated(AnchorEvent::Departed)
                        if forecast.stated_anchor_revs.is_some_and(|value| value != readings.departure_revs) =>
                    {
                        return Err(invalid_term(
                            "release forecast departure anchor disagrees with the actual departure reading",
                        ));
                    }
                    ClockAnchor::Stated(AnchorEvent::Arrived | AnchorEvent::PourStarted) => {
                        if ticket.term.limit_revs().is_some() && forecast.stated_anchor_revs.is_none() {
                            return Err(invalid_term(
                                "a revolution-limited future clock anchor requires a separate forecast reading",
                            ));
                        }
                        if let Some(anchor) = forecast.stated_anchor_revs {
                            if anchor < readings.departure_revs || u64::from(anchor) > total {
                                return Err(invalid_term(
                                    "forecast anchor count must lie within the release prediction",
                                ));
                            }
                            if ticket.term.clock() == ClockAnchor::Stated(AnchorEvent::PourStarted)
                                && u64::from(anchor) != total
                            {
                                return Err(invalid_term(
                                    "forecast discharge-start anchor must equal the predicted assessment reading",
                                ));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    if tickets.keys().any(|key| !expected.contains(key)) {
        return Err(invalid("actual-execution ticket references an unknown load"));
    }
    Ok(())
}

fn first_contact(ticket: &Ticket, batch: Time) -> Time {
    match ticket.contact {
        Contact::FreshBatchStart => batch,
        Contact::Observed(at) => at,
    }
}

fn same_instant(left: LoadReading, right: LoadReading) -> std::result::Result<(), ConductError> {
    if left.at == right.at && left.revolutions.zip(right.revolutions).is_some_and(|(a, b)| a != b) {
        return Err(error("coincident actual or forecast events require the same cumulative turn reading"));
    }
    Ok(())
}

pub(super) fn release(
    ticket: &Ticket,
    load: LoadKey,
    batch: Time,
    at: Time,
    arrived: Time,
    discharge: Time,
    event_index: usize,
) -> Result<Check> {
    let contact = first_contact(ticket, batch);
    let reading = LoadReading { at, revolutions: ticket.readings.map(|r| r.departure_revs) };
    let forecast = ticket.release_forecast;
    let stated = match ticket.term.clock() {
        ClockAnchor::FirstContact => None,
        ClockAnchor::Stated(AnchorEvent::Departed) => Some((AnchorEvent::Departed, reading)),
        ClockAnchor::Stated(event) => Some((
            event,
            LoadReading {
                at: if event == AnchorEvent::Arrived { arrived } else { discharge },
                revolutions: forecast.and_then(|f| f.stated_anchor_revs),
            },
        )),
    };
    let clock = LoadClock { first_contact: contact, stated };
    let prediction = Prediction {
        arrived,
        discharge,
        to_discharge_revs: forecast.map(|f| f.to_discharge_revs),
        stated_anchor_revs: forecast.and_then(|f| f.stated_anchor_revs),
    };
    let stage = CheckStage::Release {
        to_discharge: discharge.since(at)?,
        latency: Span::ZERO,
        to_discharge_revs: prediction.to_discharge_revs,
        latency_revs: Some(0),
    };
    let result = (|| {
        same_instant(LoadReading { at: contact, revolutions: Some(0) }, reading)?;
        if discharge == at && prediction.to_discharge_revs.is_some_and(|turns| turns != 0) {
            return Err(error("a zero-duration release prediction cannot accumulate additional revolutions"));
        }
        if let Some((_, anchor)) = stated {
            same_instant(reading, anchor)?;
            if anchor.at == discharge {
                if let (Some(origin), Some(extra), Some(value)) =
                    (reading.revolutions, prediction.to_discharge_revs, anchor.revolutions)
                {
                    if u64::from(origin) + u64::from(extra) != u64::from(value) {
                        return Err(error("coincident forecast anchor and assessment require the same turn reading"));
                    }
                }
            }
        }
        check_sim_discharge(Some(&ticket.term), clock, reading, stage)
    })();
    Ok(Check {
        load,
        stage: Stage::Release,
        at,
        event_index,
        clock,
        reading,
        assessment_at: discharge,
        prediction: Some(prediction),
        result,
    })
}

pub(super) fn discharge(ticket: &Ticket, load: LoadKey, actual: &Actual, at: Time, event_index: usize) -> Check {
    let contact = first_contact(ticket, actual.batch.expect("batched actual discharge attempt"));
    let departure = LoadReading {
        at: actual.depart.expect("departed actual discharge attempt"),
        revolutions: ticket.readings.map(|r| r.departure_revs),
    };
    let arrival = LoadReading {
        at: actual.arrived.expect("arrived actual discharge attempt"),
        revolutions: ticket.readings.map(|r| r.arrival_revs),
    };
    let reading = LoadReading { at, revolutions: ticket.readings.map(|r| r.discharge_revs) };
    let stated = match ticket.term.clock() {
        ClockAnchor::FirstContact => None,
        ClockAnchor::Stated(AnchorEvent::Departed) => Some((AnchorEvent::Departed, departure)),
        ClockAnchor::Stated(AnchorEvent::Arrived) => Some((AnchorEvent::Arrived, arrival)),
        ClockAnchor::Stated(AnchorEvent::PourStarted) => Some((AnchorEvent::PourStarted, reading)),
    };
    let clock = LoadClock { first_contact: contact, stated };
    let result = (|| {
        same_instant(departure, arrival)?;
        same_instant(arrival, reading)?;
        for observed in [departure, arrival, reading] {
            same_instant(LoadReading { at: contact, revolutions: Some(0) }, observed)?;
        }
        check_sim_discharge(Some(&ticket.term), clock, reading, CheckStage::Discharge)
    })();
    Check {
        load,
        stage: Stage::Discharge,
        at,
        event_index,
        clock,
        reading,
        assessment_at: at,
        prediction: None,
        result,
    }
}
