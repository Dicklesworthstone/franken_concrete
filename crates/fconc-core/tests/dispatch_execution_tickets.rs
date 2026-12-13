//! Actual release/discharge conduct, custody and bounded-prefix regressions.
use fconc_core::conduct::{AnchorEvent, ClockAnchor, DischargeTerm, TermSource};
use fconc_core::dispatch::routes::{Expanded, LoadRequest, Qualification, Route, Shift, expand};
use fconc_core::dispatch::simulation::tickets::{Readings, ReleaseForecast, Stage, Ticket, TicketSet};
use fconc_core::dispatch::simulation::{
    Cancellation, Delays, EventKind, HoldReason, LoadKey, MAX_EVENTS, MAX_WORK, Outage, Scenario, Status, Stop,
    simulate, simulate_with_tickets,
};
use fconc_core::dispatch::tickets::{Assessment, Contact};
use fconc_core::dispatch::{Instance, Kind, Pour, Selection};
use fconc_core::ids::{IdMint, RuleEdition};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use std::collections::BTreeMap;

const MINUTE: i64 = 60_000_000;

fn key(pour: &str, load: &str) -> LoadKey {
    LoadKey { pour: pour.into(), load: load.into() }
}

fn scenario() -> Scenario {
    Scenario {
        until: T(60),
        delays: BTreeMap::new(),
        outages: Vec::new(),
        cancellations: Vec::new(),
        desk_ranks: BTreeMap::new(),
        max_events: MAX_EVENTS,
        max_work: MAX_WORK,
    }
}

fn fixture(specs: &[(&str, &str, &str, i64, i64)]) -> (Expanded, Selection) {
    let mut resources = BTreeMap::from([("P".into(), (Kind::Plant, 1)), ("S".into(), (Kind::Pump, 1))]);
    let mut shifts = BTreeMap::<String, Shift>::new();
    let mut pours = Vec::<Pour<LoadRequest>>::new();
    let mut starts = BTreeMap::new();
    for &(pour, load, truck, start, hold) in specs {
        resources.insert(truck.into(), (Kind::Truck, 1));
        let shift = shifts.entry(truck.into()).or_insert_with(|| Shift {
            plant: "P".into(),
            end: T(100),
            turnaround: Span(1),
            starts: Vec::new(),
        });
        if !shift.starts.contains(&T(start)) {
            shift.starts.push(T(start));
        }
        let position = pours.iter().position(|p| p.id == pour).unwrap_or_else(|| {
            pours.push(Pour {
                id: pour.into(),
                pump: "S".into(),
                window: Interval::new(T(0), T(60)).unwrap(),
                max_gap_us: None,
                loads: Vec::new(),
            });
            pours.len() - 1
        });
        pours[position].loads.push(LoadRequest {
            id: load.into(),
            volume_yd3: 8,
            batching: Span(2),
            unloading: Span(4),
            washout: Span(1),
            site_holds: vec![Span(hold)],
            eligible: vec![Qualification { route: "road".into(), truck: truck.into(), max_yd3: 10 }],
        });
        starts.insert(key(pour, load), T(start));
    }
    let input = Instance { as_of: T(0), resources, commitments: Vec::new(), pours };
    let routes = BTreeMap::from([(
        "road".into(),
        Route { plant: "P".into(), pump: "S".into(), outbound: Span(2), inbound: Span(3) },
    )]);
    let expanded = expand(input, routes, shifts).unwrap();
    let selected = expanded
        .instance
        .pours
        .iter()
        .map(|pour| {
            Some(
                pour.loads
                    .iter()
                    .map(|load| {
                        load.alternatives
                            .iter()
                            .position(|trip| trip.batch == starts[&key(&pour.id, &load.id)])
                            .unwrap()
                    })
                    .collect(),
            )
        })
        .collect();
    (expanded, selected)
}

fn term(anchor: ClockAnchor, minutes: Option<u16>, revolutions: Option<u16>) -> DischargeTerm {
    let mut mint = IdMint::new(91).unwrap();
    DischargeTerm::new(
        TermSource::Purchaser,
        mint.mint::<RuleEdition>().unwrap(),
        Interval::new(T(-2 * MINUTE), T(10 * MINUTE)).unwrap(),
        anchor,
        minutes,
        revolutions,
    )
    .unwrap()
}

fn tickets(expanded: &Expanded) -> TicketSet {
    expanded
        .instance
        .pours
        .iter()
        .flat_map(|pour| {
            pour.loads.iter().map(|load| {
                (
                    key(&pour.id, &load.id),
                    Ticket {
                        term: term(ClockAnchor::FirstContact, Some(1), None),
                        edition: "C94-26d".into(),
                        assessment: Assessment::Start,
                        contact: Contact::FreshBatchStart,
                        readings: None,
                        release_forecast: None,
                    },
                )
            })
        })
        .collect()
}

fn observed_boundary(tickets: &mut TicketSet, pour: &str, load: &str) {
    tickets.get_mut(&key(pour, load)).unwrap().contact = Contact::Observed(T(4 - MINUTE));
}

fn outage(id: &str, resource: &str, from: i64, to: i64) -> Outage {
    Outage { id: id.into(), resource: resource.into(), window: Interval::new(T(from), T(to)).unwrap() }
}

#[test]
fn actual_batching_delay_refuses_101_before_departure_and_retains_truck() {
    let (expanded, selected) = fixture(&[("first", "load", "A", 0, 0), ("next", "load", "A", 13, 0)]);
    let mut terms = tickets(&expanded);
    observed_boundary(&mut terms, "first", "load");
    let mut assumptions = scenario();
    assumptions.delays.insert(key("first", "load"), Delays { batching: Span(1), ..Delays::default() });
    let report = simulate_with_tickets(&expanded, &selected, &assumptions, &terms).unwrap();
    let load = &report.physical.loads[0];
    assert_eq!((load.status, load.reason), (Status::Retained, Some(HoldReason::ReleaseRefused)));
    assert_eq!(
        (load.actual.batch, load.actual.depart, load.actual.arrived, load.actual.discharge, load.actual.finish),
        (Some(T(0)), None, None, None, None)
    );
    assert_eq!((load.actual.back, load.actual.ready), (Some(T(3)), None));
    assert_eq!(report.physical.loads[1].actual.batch, None);
    assert_eq!((report.physical.delivered_yd3, report.physical.retained_yd3, report.physical.unbatched_yd3), (0, 8, 8));
    assert_eq!(report.checks.len(), 1);
    let check = &report.checks[0];
    assert_eq!((check.stage, check.at, check.assessment_at), (Stage::Release, T(3), T(5)));
    assert_eq!(check.result.unwrap_err().code, RefusalCode::LoadPastSpecAge);
    assert_eq!(report.physical.events[check.event_index].kind, EventKind::Held);
    assert!(
        report.physical.events.iter().all(|event| !matches!(event.kind, EventKind::Departed | EventKind::Discharged))
    );
}

#[test]
fn pump_queue_rechecks_actual_start_with_102_and_returns_material() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let mut terms = tickets(&expanded);
    observed_boundary(&mut terms, "order", "load");
    let mut assumptions = scenario();
    assumptions.outages.push(outage("pump", "S", 4, 6));
    let report = simulate_with_tickets(&expanded, &selected, &assumptions, &terms).unwrap();
    assert_eq!(report.checks.len(), 2);
    assert_eq!((report.checks[0].at, report.checks[0].assessment_at), (T(2), T(4)));
    assert_eq!(report.checks[0].result.unwrap().remaining_time, Some(Span::ZERO));
    let check = &report.checks[1];
    assert_eq!((check.stage, check.at, check.assessment_at, check.prediction), (Stage::Discharge, T(6), T(6), None));
    assert_eq!(check.result.unwrap_err().code, RefusalCode::DischargeTermUnmet);
    assert_eq!(report.physical.events[check.event_index].kind, EventKind::Held);
    let load = &report.physical.loads[0];
    assert_eq!((load.status, load.reason), (Status::Retained, Some(HoldReason::DischargeRefused)));
    assert_eq!(
        (load.actual.arrived, load.actual.discharge, load.actual.finish, load.actual.washed, load.actual.back),
        (Some(T(4)), None, None, None, Some(T(9)))
    );
    assert_eq!((report.physical.delivered_yd3, report.physical.retained_yd3), (0, 8));
}

#[test]
fn actual_future_delay_does_not_leak_into_release_prediction() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let mut terms = tickets(&expanded);
    observed_boundary(&mut terms, "order", "load");
    let plain = simulate_with_tickets(&expanded, &selected, &scenario(), &terms).unwrap();
    let mut delayed = scenario();
    delayed.delays.insert(key("order", "load"), Delays { outbound: Span(2), ..Delays::default() });
    let delayed = simulate_with_tickets(&expanded, &selected, &delayed, &terms).unwrap();
    assert_eq!(plain.checks[0], delayed.checks[0]);
    assert_eq!((plain.physical.delivered_yd3, delayed.physical.delivered_yd3), (8, 0));
    assert_eq!(delayed.checks[1].result.unwrap_err().code, RefusalCode::DischargeTermUnmet);
}

#[test]
fn all_clock_anchors_use_actual_stage_counts_and_preserve_physical_age() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 1)]);
    for (anchor, limit, forecast_anchor, term_age) in [
        (ClockAnchor::FirstContact, 30, None, 5),
        (ClockAnchor::Stated(AnchorEvent::Departed), 20, Some(10), 3),
        (ClockAnchor::Stated(AnchorEvent::Arrived), 10, Some(20), 1),
        (ClockAnchor::Stated(AnchorEvent::PourStarted), 0, Some(30), 0),
    ] {
        let mut terms = tickets(&expanded);
        let ticket = terms.get_mut(&key("order", "load")).unwrap();
        ticket.term = term(anchor, Some(1), Some(limit));
        ticket.readings = Some(Readings { departure_revs: 10, arrival_revs: 20, discharge_revs: 30 });
        ticket.release_forecast = Some(ReleaseForecast { to_discharge_revs: 20, stated_anchor_revs: forecast_anchor });
        let report = simulate_with_tickets(&expanded, &selected, &scenario(), &terms).unwrap();
        assert_eq!(report.physical.delivered_yd3, 8);
        assert_eq!(report.checks.len(), 2);
        for check in &report.checks {
            let result = check.result.unwrap();
            assert_eq!(
                (result.physical_age, result.term_age, result.remaining_revolutions),
                (Span(5), Span(term_age), Some(0))
            );
        }
        assert_eq!(report.checks[0].reading.revolutions, Some(10));
        assert_eq!(report.checks[1].reading.revolutions, Some(30));
        assert!(report.checks[1].prediction.is_none());
    }
}

#[test]
fn actual_revolutions_cannot_be_replaced_by_smaller_release_forecasts() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 1)]);
    let mut terms = tickets(&expanded);
    let ticket = terms.get_mut(&key("order", "load")).unwrap();
    ticket.term = term(ClockAnchor::FirstContact, None, Some(30));
    ticket.readings = Some(Readings { departure_revs: 10, arrival_revs: 20, discharge_revs: 31 });
    ticket.release_forecast = Some(ReleaseForecast { to_discharge_revs: 20, stated_anchor_revs: None });
    let report = simulate_with_tickets(&expanded, &selected, &scenario(), &terms).unwrap();
    assert_eq!(report.checks[0].result.unwrap().remaining_revolutions, Some(0));
    assert_eq!(report.checks[1].result.unwrap_err().code, RefusalCode::DischargeTermUnmet);
    assert_eq!((report.physical.delivered_yd3, report.physical.retained_yd3), (0, 8));
    assert!(report.physical.events.iter().all(|event| event.kind != EventKind::DischargeStarted));
}

#[test]
fn a_future_source_anchor_is_replaced_by_its_actual_event_and_reading() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 1)]);
    let mut terms = tickets(&expanded);
    let ticket = terms.get_mut(&key("order", "load")).unwrap();
    ticket.term = term(ClockAnchor::Stated(AnchorEvent::Arrived), Some(1), Some(20));
    ticket.readings = Some(Readings { departure_revs: 10, arrival_revs: 30, discharge_revs: 40 });
    ticket.release_forecast = Some(ReleaseForecast { to_discharge_revs: 30, stated_anchor_revs: Some(20) });
    let mut assumptions = scenario();
    assumptions.delays.insert(key("order", "load"), Delays { outbound: Span(2), ..Delays::default() });
    let report = simulate_with_tickets(&expanded, &selected, &assumptions, &terms).unwrap();
    let forecast_anchor = report.checks[0].clock.stated.unwrap().1;
    let actual_anchor = report.checks[1].clock.stated.unwrap().1;
    assert_eq!((forecast_anchor.at, forecast_anchor.revolutions), (T(4), Some(20)));
    assert_eq!((actual_anchor.at, actual_anchor.revolutions), (T(6), Some(30)));
    assert_eq!(report.checks[0].result.unwrap().term_revolutions, Some(20));
    assert_eq!(report.checks[1].result.unwrap().term_revolutions, Some(10));
    assert_eq!(report.physical.loads[0].actual.discharge, Some(T(7)));
    assert_eq!(report.physical.delivered_yd3, 8);
}

#[test]
fn forecast_revolution_overrun_is_101_at_release() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 1)]);
    let mut terms = tickets(&expanded);
    let ticket = terms.get_mut(&key("order", "load")).unwrap();
    ticket.term = term(ClockAnchor::FirstContact, None, Some(30));
    ticket.readings = Some(Readings { departure_revs: 10, arrival_revs: 20, discharge_revs: 30 });
    ticket.release_forecast = Some(ReleaseForecast { to_discharge_revs: 21, stated_anchor_revs: None });
    let report = simulate_with_tickets(&expanded, &selected, &scenario(), &terms).unwrap();
    assert_eq!(report.checks.len(), 1);
    assert_eq!(report.checks[0].result.unwrap_err().code, RefusalCode::LoadPastSpecAge);
    assert_eq!(report.physical.loads[0].actual.depart, None);
}

#[test]
fn fresh_contact_uses_actual_batch_and_observed_contact_never_moves() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let mut assumptions = scenario();
    assumptions.outages.push(outage("plant", "P", 0, 5));
    let fresh = simulate_with_tickets(&expanded, &selected, &assumptions, &tickets(&expanded)).unwrap();
    assert_eq!(fresh.physical.loads[0].actual.batch, Some(T(5)));
    assert!(fresh.checks.iter().all(|check| check.clock.first_contact == T(5)));
    assert_eq!(fresh.checks[1].result.unwrap().physical_age, Span(4));
    let mut terms = tickets(&expanded);
    terms.get_mut(&key("order", "load")).unwrap().contact = Contact::Observed(T(-7));
    let observed = simulate_with_tickets(&expanded, &selected, &assumptions, &terms).unwrap();
    assert!(observed.checks.iter().all(|check| check.clock.first_contact == T(-7)));
    assert_eq!(observed.checks[1].result.unwrap().physical_age, Span(16));
}

#[test]
fn cancellation_at_batch_completion_precedes_any_release_check_or_travel() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    for at in [1, 2] {
        let mut assumptions = scenario();
        assumptions.cancellations.push(Cancellation { pour: "order".into(), at: T(at) });
        let report = simulate_with_tickets(&expanded, &selected, &assumptions, &tickets(&expanded)).unwrap();
        assert!(report.checks.is_empty());
        assert!(report.physical.events.iter().all(|event| event.kind != EventKind::Departed));
        assert_eq!((report.physical.loads[0].status, report.physical.retained_yd3), (Status::Retained, 8));
        assert_eq!(report.physical.loads[0].actual.back, Some(T(2)));
        if at == 2 {
            let at_two: Vec<_> =
                report.physical.events.iter().filter(|event| event.at == T(2)).map(|event| event.kind).collect();
            assert_eq!(
                at_two,
                vec![EventKind::BatchCompleted, EventKind::OrderCancelled, EventKind::Held, EventKind::Returned]
            );
        }
    }
}

#[test]
fn truck_outage_at_batch_completion_delays_gate_after_plant_release() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let mut assumptions = scenario();
    assumptions.outages.push(outage("truck", "A", 2, 5));
    let report = simulate_with_tickets(&expanded, &selected, &assumptions, &tickets(&expanded)).unwrap();
    assert_eq!(report.physical.loads[0].actual.depart, Some(T(5)));
    assert_eq!(report.checks[0].at, T(5));
    let at_two: Vec<_> =
        report.physical.events.iter().filter(|event| event.at == T(2)).map(|event| event.kind).collect();
    assert_eq!(at_two, vec![EventKind::BatchCompleted, EventKind::OutageStarted]);
    let at_five: Vec<_> =
        report.physical.events.iter().filter(|event| event.at == T(5)).map(|event| event.kind).collect();
    assert_eq!(at_five, vec![EventKind::OutageEnded, EventKind::Departed]);
}

#[test]
fn a_gate_failure_blocks_the_suffix_even_across_an_outbound_intermediate_load() {
    let (expanded, selected) =
        fixture(&[("order", "first", "A", 0, 0), ("order", "second", "B", 4, 0), ("order", "third", "C", 8, 0)]);
    let mut terms = tickets(&expanded);
    observed_boundary(&mut terms, "order", "first");
    let mut assumptions = scenario();
    assumptions.delays.insert(key("order", "first"), Delays { outbound: Span(4), ..Delays::default() });
    assumptions.delays.insert(key("order", "second"), Delays { outbound: Span(2), ..Delays::default() });
    let report = simulate_with_tickets(&expanded, &selected, &assumptions, &terms).unwrap();
    let loads: BTreeMap<_, _> = report.physical.loads.iter().map(|load| (load.key.load.as_str(), load)).collect();
    assert_eq!(loads["first"].reason, Some(HoldReason::DischargeRefused));
    assert_eq!(loads["first"].actual.arrived, Some(T(8)));
    assert_eq!(loads["second"].actual.arrived, Some(T(10)));
    assert_eq!(loads["second"].reason, Some(HoldReason::PredecessorUndelivered));
    assert_eq!(loads["third"].actual.batch, None);
    assert_eq!(loads["third"].reason, Some(HoldReason::PredecessorUndelivered));
    assert_eq!((report.physical.retained_yd3, report.physical.unbatched_yd3), (16, 8));
    assert!(report.physical.events.iter().all(|event| event.kind != EventKind::DischargeStarted));
}

#[test]
fn malformed_or_missing_ticket_evidence_refuses_before_execution() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 1)]);
    let assert_refusal = |terms: &TicketSet, code| {
        assert_eq!(simulate_with_tickets(&expanded, &selected, &scenario(), terms).unwrap_err().code, code);
    };
    assert_refusal(&TicketSet::new(), RefusalCode::DischargeTermUnmet);
    let mut terms = tickets(&expanded);
    terms.insert(key("unknown", "load"), terms[&key("order", "load")].clone());
    assert_refusal(&terms, RefusalCode::InfeasibleAction);
    terms = tickets(&expanded);
    terms.get_mut(&key("order", "load")).unwrap().assessment = Assessment::Finish;
    assert_refusal(&terms, RefusalCode::DischargeTermUnmet);
    terms = tickets(&expanded);
    terms.get_mut(&key("order", "load")).unwrap().edition = "C94".into();
    assert_refusal(&terms, RefusalCode::DischargeTermUnmet);
    terms = tickets(&expanded);
    terms.get_mut(&key("order", "load")).unwrap().term = term(ClockAnchor::FirstContact, None, Some(30));
    assert_refusal(&terms, RefusalCode::DischargeTermUnmet);
    let ticket = terms.get_mut(&key("order", "load")).unwrap();
    ticket.readings = Some(Readings { departure_revs: 10, arrival_revs: 20, discharge_revs: 19 });
    ticket.release_forecast = Some(ReleaseForecast { to_discharge_revs: 10, stated_anchor_revs: None });
    assert_refusal(&terms, RefusalCode::DischargeTermUnmet);
}

#[test]
fn even_unselected_requested_loads_require_explicit_ticket_coverage() {
    let (expanded, _) = fixture(&[("order", "load", "A", 0, 0)]);
    let selected = vec![None];
    assert_eq!(
        simulate_with_tickets(&expanded, &selected, &scenario(), &TicketSet::new()).unwrap_err().code,
        RefusalCode::DischargeTermUnmet
    );
    let report = simulate_with_tickets(&expanded, &selected, &scenario(), &tickets(&expanded)).unwrap();
    assert_eq!((report.physical.unbatched_yd3, report.physical.selected_yd3), (8, 0));
    assert!(report.checks.is_empty());
}

#[test]
fn coincident_arrival_and_discharge_must_have_equal_actual_counts() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let mut terms = tickets(&expanded);
    let ticket = terms.get_mut(&key("order", "load")).unwrap();
    ticket.term = term(ClockAnchor::FirstContact, None, Some(30));
    ticket.readings = Some(Readings { departure_revs: 10, arrival_revs: 20, discharge_revs: 21 });
    ticket.release_forecast = Some(ReleaseForecast { to_discharge_revs: 10, stated_anchor_revs: None });
    let report = simulate_with_tickets(&expanded, &selected, &scenario(), &terms).unwrap();
    assert!(report.checks[0].result.is_ok());
    assert_eq!(report.checks[1].result.unwrap_err().code, RefusalCode::DischargeTermUnmet);
    assert_eq!(report.physical.loads[0].actual.discharge, None);
}

#[test]
fn zero_duration_prediction_cannot_accumulate_forecast_turns() {
    let (mut expanded, mut selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let choice = selected[0].as_ref().unwrap()[0];
    let mut trip = expanded.instance.pours[0].loads[0].alternatives[choice].clone();
    let mut trace = expanded.traces[0][0].remove(choice);
    trip.discharge = trip.depart;
    trip.finish = T(6);
    trip.returned = T(11);
    trace.arrived = trip.depart;
    trace.washed = T(7);
    trace.back = T(10);
    expanded.instance.pours[0].loads[0].alternatives = vec![trip];
    expanded.traces[0][0] = vec![trace];
    selected[0] = Some(vec![0]);
    let mut terms = tickets(&expanded);
    let ticket = terms.get_mut(&key("order", "load")).unwrap();
    ticket.term = term(ClockAnchor::FirstContact, None, Some(30));
    ticket.readings = Some(Readings { departure_revs: 10, arrival_revs: 10, discharge_revs: 10 });
    ticket.release_forecast = Some(ReleaseForecast { to_discharge_revs: 1, stated_anchor_revs: None });
    let refused = simulate_with_tickets(&expanded, &selected, &scenario(), &terms).unwrap();
    assert_eq!(refused.checks[0].result.unwrap_err().code, RefusalCode::DischargeTermUnmet);
    assert_eq!(refused.physical.loads[0].actual.depart, None);
    terms.get_mut(&key("order", "load")).unwrap().release_forecast.as_mut().unwrap().to_discharge_revs = 0;
    let accepted = simulate_with_tickets(&expanded, &selected, &scenario(), &terms).unwrap();
    assert_eq!(accepted.physical.delivered_yd3, 8);
    assert_eq!(accepted.checks[1].at, T(2));
}

#[test]
fn half_open_term_expiry_is_rechecked_at_actual_discharge() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let mut terms = tickets(&expanded);
    let ticket = terms.get_mut(&key("order", "load")).unwrap();
    let template = ticket.term;
    ticket.term = DischargeTerm::new(
        template.source(),
        template.edition(),
        Interval::new(T(0), T(5)).unwrap(),
        template.clock(),
        Some(1),
        None,
    )
    .unwrap();
    let mut assumptions = scenario();
    assumptions.delays.insert(key("order", "load"), Delays { outbound: Span(1), ..Delays::default() });
    let report = simulate_with_tickets(&expanded, &selected, &assumptions, &terms).unwrap();
    assert!(report.checks[0].result.is_ok());
    assert_eq!(report.checks[1].at, T(5));
    assert_eq!(report.checks[1].result.unwrap_err().code, RefusalCode::DischargeTermUnmet);
    assert_eq!(report.physical.retained_yd3, 8);
}

#[test]
fn every_event_and_work_prefix_commits_only_owned_checks_and_actual_clocks() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let mut terms = tickets(&expanded);
    observed_boundary(&mut terms, "order", "load");
    let mut assumptions = scenario();
    assumptions.outages.push(outage("pump", "S", 4, 6));
    let full = simulate_with_tickets(&expanded, &selected, &assumptions, &terms).unwrap();
    for budget in 1..=full.physical.events.len() {
        let mut bounded = assumptions.clone();
        bounded.max_events = budget;
        let prefix = simulate_with_tickets(&expanded, &selected, &bounded, &terms).unwrap();
        assert_prefix(&prefix, &full);
        if budget < full.physical.events.len() {
            assert_eq!(prefix.physical.stop, Stop::EventLimit);
        }
    }
    for budget in 1..=full.physical.work {
        let mut bounded = assumptions.clone();
        bounded.max_work = budget;
        let prefix = simulate_with_tickets(&expanded, &selected, &bounded, &terms).unwrap();
        assert_prefix(&prefix, &full);
    }
}

fn assert_prefix(
    prefix: &fconc_core::dispatch::simulation::tickets::Report,
    full: &fconc_core::dispatch::simulation::tickets::Report,
) {
    let physical = &prefix.physical;
    assert_eq!(physical.events, full.physical.events[..physical.events.len()]);
    assert_eq!(prefix.checks, full.checks[..prefix.checks.len()]);
    assert_eq!(physical.requested_yd3, physical.delivered_yd3 + physical.retained_yd3 + physical.unbatched_yd3);
    for check in &prefix.checks {
        let event = &physical.events[check.event_index];
        assert_eq!((event.at, event.load.as_ref()), (check.at, Some(&check.load)));
        assert_eq!(
            event.kind,
            if check.result.is_err() {
                EventKind::Held
            } else if check.stage == Stage::Release {
                EventKind::Departed
            } else {
                EventKind::DischargeStarted
            }
        );
    }
    for load in &physical.loads {
        for (clock, kind) in [
            (load.actual.batch, EventKind::BatchStarted),
            (load.actual.depart, EventKind::Departed),
            (load.actual.arrived, EventKind::Arrived),
            (load.actual.discharge, EventKind::DischargeStarted),
            (load.actual.finish, EventKind::Discharged),
            (load.actual.back, EventKind::Returned),
        ] {
            assert_eq!(
                clock,
                physical
                    .events
                    .iter()
                    .find(|event| event.load.as_ref() == Some(&load.key) && event.kind == kind)
                    .map(|event| event.at)
            );
        }
    }
}

#[test]
fn legacy_timing_mode_retains_its_original_event_tape() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let legacy = simulate(&expanded, &selected, &scenario()).unwrap();
    assert_eq!(
        legacy.events.iter().map(|event| (event.at, event.kind)).collect::<Vec<_>>(),
        vec![
            (T(0), EventKind::BatchStarted),
            (T(2), EventKind::Departed),
            (T(4), EventKind::Arrived),
            (T(4), EventKind::DischargeStarted),
            (T(8), EventKind::Discharged),
            (T(9), EventKind::Washed),
            (T(12), EventKind::Returned),
            (T(13), EventKind::Ready),
        ]
    );
    let ticketed = simulate_with_tickets(&expanded, &selected, &scenario(), &tickets(&expanded)).unwrap();
    assert_eq!(ticketed.physical.loads, legacy.loads);
    assert_eq!(
        ticketed
            .physical
            .events
            .iter()
            .filter(|event| event.kind != EventKind::BatchCompleted)
            .map(|event| (event.at, event.kind))
            .collect::<Vec<_>>(),
        legacy.events.iter().map(|event| (event.at, event.kind)).collect::<Vec<_>>()
    );
    assert_eq!(ticketed.checks.len(), 2);
}
