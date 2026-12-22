//! Known-answer physical shifts and boundary refusals for the bounded supplied-Sim executor.
use fconc_core::dispatch::routes::{Expanded, LoadRequest, Qualification, Route, Shift, expand};
use fconc_core::dispatch::simulation::{
    Cancellation, Delays, EventKind, HoldReason, LoadKey, Outage, Scenario, Status, Stop, MAX_EVENTS, MAX_WORK,
    simulate,
};
use fconc_core::dispatch::{Commitment, Instance, Kind, Pour, Selection};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use std::collections::BTreeMap;

type Spec<'a> = (&'a str, &'a str, &'a str, i64, u64, i64);

fn key(pour: &str, load: &str) -> LoadKey {
    LoadKey { pour: pour.into(), load: load.into() }
}

fn scenario(until: i64) -> Scenario {
    Scenario {
        until: T(until), delays: BTreeMap::new(), outages: Vec::new(), cancellations: Vec::new(),
        desk_ranks: BTreeMap::new(), max_events: MAX_EVENTS, max_work: MAX_WORK,
    }
}

fn fixture(specs: &[Spec<'_>]) -> (Expanded, Selection) {
    let mut resources = BTreeMap::from([
        ("P".into(), (Kind::Plant, 1)), ("S".into(), (Kind::Pump, 1)),
    ]);
    let mut shifts = BTreeMap::<String, Shift>::new();
    let mut pours = Vec::<Pour<LoadRequest>>::new();
    let mut starts = BTreeMap::new();
    for &(pour, load, truck, start, volume, hold) in specs {
        resources.insert(truck.into(), (Kind::Truck, 1));
        let shift = shifts.entry(truck.into()).or_insert_with(|| Shift {
            plant: "P".into(), end: T(100), turnaround: Span(1), starts: Vec::new(),
        });
        if !shift.starts.contains(&T(start)) { shift.starts.push(T(start)); }
        let position = pours.iter().position(|p| p.id == pour).unwrap_or_else(|| {
            pours.push(Pour { id: pour.into(), pump: "S".into(), window: Interval::new(T(0), T(60)).unwrap(),
                max_gap_us: None, loads: Vec::new() });
            pours.len() - 1
        });
        pours[position].loads.push(LoadRequest {
            id: load.into(), volume_yd3: volume, batching: Span(2), unloading: Span(4), washout: Span(1),
            site_holds: vec![Span(hold)],
            eligible: vec![Qualification { route: "road".into(), truck: truck.into(), max_yd3: 10 }],
        });
        starts.insert(key(pour, load), T(start));
    }
    let input = Instance { as_of: T(0), resources, commitments: Vec::new(), pours };
    let routes = BTreeMap::from([("road".into(), Route {
        plant: "P".into(), pump: "S".into(), outbound: Span(2), inbound: Span(3),
    })]);
    let expanded = expand(input, routes, shifts).unwrap();
    let selection = expanded.instance.pours.iter().map(|pour| Some(pour.loads.iter().map(|load| {
        load.alternatives.iter().position(|trip| trip.batch == starts[&key(&pour.id, &load.id)]).unwrap()
    }).collect())).collect();
    (expanded, selection)
}

fn outage(id: &str, resource: &str, start: i64, end: i64) -> Outage {
    Outage { id: id.into(), resource: resource.into(), window: Interval::new(T(start), T(end)).unwrap() }
}

#[test]
fn known_shift_queues_by_desk_rank_and_releases_capacity_at_actual_completions() {
    let (expanded, selected) = fixture(&[
        ("alpha", "load", "A", 0, 8, 0),
        ("beta", "load", "B", 2, 7, 2),
        ("gamma", "load", "C", 4, 6, 4),
    ]);
    let mut assumptions = scenario(60);
    assumptions.delays.insert(key("alpha", "load"), Delays { outbound: Span(4), ..Delays::default() });
    assumptions.outages.push(outage("plant-down", "P", 2, 5));
    assumptions.desk_ranks = BTreeMap::from([("alpha".into(), 2), ("beta".into(), 1), ("gamma".into(), 0)]);
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!((report.stop, report.stopped_at), (Stop::Complete, T(26)));
    assert_eq!((report.requested_yd3, report.delivered_yd3, report.retained_yd3, report.unbatched_yd3), (21, 21, 0, 0));
    let by_id: BTreeMap<_, _> = report.loads.iter().map(|load| (load.key.pour.as_str(), &load.actual)).collect();
    assert_eq!((by_id["alpha"].discharge, by_id["alpha"].finish, by_id["alpha"].ready), (Some(T(8)), Some(T(12)), Some(T(17))));
    assert_eq!((by_id["gamma"].batch, by_id["gamma"].discharge, by_id["gamma"].ready), (Some(T(5)), Some(T(13)), Some(T(22))));
    assert_eq!((by_id["beta"].batch, by_id["beta"].discharge, by_id["beta"].ready), (Some(T(7)), Some(T(17)), Some(T(26))));
    let at_two: Vec<_> = report.events.iter().filter(|event| event.at == T(2)).map(|event| event.kind).collect();
    assert_eq!(at_two, vec![EventKind::Departed, EventKind::OutageStarted]);
    let at_five: Vec<_> = report.events.iter().filter(|event| event.at == T(5)).map(|event| event.kind).collect();
    assert_eq!(at_five, vec![EventKind::OutageEnded, EventKind::BatchStarted]);
}

#[test]
fn input_permutations_do_not_change_execution_transcript_or_physical_state() {
    let specs = [("alpha", "load", "A", 0, 8, 0), ("beta", "load", "B", 2, 7, 2)];
    let (expanded, selected) = fixture(&specs);
    let mut assumptions = scenario(60);
    assumptions.outages = vec![outage("plant", "P", 2, 5), outage("pump", "S", 7, 9)];
    let first = simulate(&expanded, &selected, &assumptions).unwrap();
    let (mut reordered, mut selected) = fixture(&specs);
    reordered.instance.pours.reverse();
    reordered.traces.reverse();
    selected.reverse();
    assumptions.outages.reverse();
    let second = simulate(&reordered, &selected, &assumptions).unwrap();
    assert_eq!(first.events, second.events);
    assert_eq!(first.loads, second.loads);
    assert_eq!((first.stop, first.work), (second.stop, second.work));
}

#[test]
fn a_reused_truck_waits_for_actual_return_and_turnaround() {
    let (expanded, selected) = fixture(&[
        ("first", "load", "A", 0, 8, 0), ("next", "load", "A", 13, 7, 0),
    ]);
    let mut assumptions = scenario(60);
    assumptions.delays.insert(key("first", "load"), Delays { outbound: Span(5), ..Delays::default() });
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!(report.loads[0].actual.ready, Some(T(18)));
    assert_eq!(report.loads[1].planned.as_ref().unwrap().batch, T(13));
    assert_eq!(report.loads[1].actual.batch, Some(T(18)));
    assert_eq!((report.stopped_at, report.delivered_yd3), (T(31), 15));
    let at_eighteen: Vec<_> = report.events.iter().filter(|event| event.at == T(18)).map(|event| event.kind).collect();
    assert_eq!(at_eighteen, vec![EventKind::Ready, EventKind::BatchStarted]);
}

#[test]
fn cancellation_returns_undelivered_material_without_releasing_truck_custody() {
    let (expanded, selected) = fixture(&[
        ("first", "load", "A", 0, 8, 0), ("next", "load", "A", 13, 7, 0),
    ]);
    let mut assumptions = scenario(60);
    assumptions.cancellations.push(Cancellation { pour: "first".into(), at: T(3) });
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    let first = &report.loads[0];
    assert_eq!((first.status, first.reason), (Status::Retained, Some(HoldReason::Cancelled)));
    assert_eq!((first.actual.arrived, first.actual.back, first.actual.ready), (Some(T(4)), Some(T(7)), None));
    assert_eq!((first.actual.discharge, first.actual.finish, first.actual.washed), (None, None, None));
    assert_eq!(report.loads[1].actual.batch, None);
    assert_eq!((report.delivered_yd3, report.retained_yd3, report.unbatched_yd3), (0, 8, 7));
    assert!(report.events.iter().any(|event| event.kind == EventKind::Retained && event.at == T(8)));
}

#[test]
fn cancellation_precedes_same_tick_acquisition_but_does_not_undo_started_discharge() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 8, 0)]);
    let mut assumptions = scenario(60);
    assumptions.cancellations.push(Cancellation { pour: "order".into(), at: T(0) });
    let cancelled = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!((cancelled.loads[0].status, cancelled.unbatched_yd3), (Status::Cancelled, 8));
    assert!(cancelled.events.iter().all(|event| event.kind != EventKind::BatchStarted));
    assumptions.cancellations[0].at = T(6);
    let started = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!((started.loads[0].status, started.loads[0].actual.finish), (Status::Delivered, Some(T(8))));
    assumptions.cancellations[0].at = T(8);
    let simultaneous = simulate(&expanded, &selected, &assumptions).unwrap();
    let at_eight: Vec<_> = simultaneous.events.iter().filter(|event| event.at == T(8)).map(|event| event.kind).collect();
    assert_eq!(at_eight, vec![EventKind::Discharged, EventKind::OrderCancelled]);
    assert_eq!(simultaneous.delivered_yd3, 8);
}

#[test]
fn cancelling_during_batching_finishes_that_work_and_keeps_material_at_plant() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 8, 0)]);
    let mut assumptions = scenario(60);
    assumptions.cancellations.push(Cancellation { pour: "order".into(), at: T(1) });
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!(report.loads[0].actual.batch, Some(T(0)));
    assert_eq!((report.loads[0].actual.depart, report.loads[0].actual.back), (None, Some(T(2))));
    assert_eq!((report.loads[0].status, report.stopped_at, report.retained_yd3), (Status::Retained, T(3), 8));
}

#[test]
fn overlapping_outages_pause_actual_work_once_per_elapsed_interval() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 8, 0)]);
    let mut assumptions = scenario(60);
    assumptions.outages = vec![outage("plant", "P", 1, 4), outage("truck", "A", 3, 6), outage("pump", "S", 10, 12)];
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    let actual = &report.loads[0].actual;
    assert_eq!((actual.depart, actual.arrived, actual.discharge, actual.finish, actual.ready),
        (Some(T(7)), Some(T(9)), Some(T(9)), Some(T(15)), Some(T(20))));
    assert_eq!(report.delivered_yd3, 8);
}

#[test]
fn zero_length_travel_and_cleanup_drain_causally_before_reusing_truck() {
    let (mut expanded, mut selected) = fixture(&[
        ("z-first", "load", "A", 0, 8, 0), ("a-next", "load", "A", 13, 7, 0),
    ]);
    for (p, start) in [0, 3].into_iter().enumerate() {
        let choice = selected[p].as_ref().unwrap()[0];
        let mut trip = expanded.instance.pours[p].loads[0].alternatives[choice].clone();
        trip.batch = T(start); trip.depart = T(start + 2); trip.discharge = T(start + 2);
        trip.finish = T(start + 3); trip.returned = T(start + 3);
        let mut trace = expanded.traces[p][0].remove(choice);
        trace.arrived = trip.depart; trace.washed = trip.finish; trace.back = trip.finish;
        expanded.instance.pours[p].loads[0].alternatives = vec![trip];
        expanded.traces[p][0] = vec![trace];
        selected[p] = Some(vec![0]);
    }
    let report = simulate(&expanded, &selected, &scenario(60)).unwrap();
    let at_three: Vec<_> = report.events.iter().filter(|event| event.at == T(3)).map(|event| event.kind).collect();
    assert_eq!(at_three, vec![EventKind::Discharged, EventKind::Washed, EventKind::Returned, EventKind::Ready, EventKind::BatchStarted]);
    assert_eq!((report.stopped_at, report.delivered_yd3), (T(6), 15));
}

#[test]
fn original_load_sequence_controls_pump_access_even_when_identity_order_differs() {
    let (mut expanded, selected) = fixture(&[
        ("order", "z-first", "A", 0, 8, 0), ("order", "a-second", "B", 2, 7, 2),
    ]);
    expanded.instance.pours[0].max_gap_us = Some(0);
    let mut assumptions = scenario(60);
    assumptions.delays.insert(key("order", "z-first"), Delays { outbound: Span(5), ..Delays::default() });
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!(report.loads[0].key.load, "a-second");
    assert_eq!((report.loads[1].actual.finish, report.loads[0].actual.discharge), (Some(T(13)), Some(T(13))));
    assert_eq!(report.delivered_yd3, 15);
    assumptions.delays.clear();
    assumptions.delays.insert(key("order", "a-second"), Delays { outbound: Span(10), ..Delays::default() });
    let broken = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!(broken.loads[0].reason, Some(HoldReason::ContinuityLost));
    assert_eq!((broken.delivered_yd3, broken.retained_yd3), (8, 7));
}

/// FX-DSP-FIT-01 (plan §44.15): the plant is closed until 20, so both loads of one truck wait at once. The truck must
/// take the load the customer needs first, whatever the loads are called.
#[test]
fn fx_dsp_fit_01_one_truck_delivers_both_loads_after_an_outage_whatever_their_ids() {
    for (first, second) in [("a", "b"), ("b", "a")] {
        let (expanded, selected) = fixture(&[("alpha", first, "A", 0, 8, 0), ("alpha", second, "A", 15, 7, 0)]);
        let mut assumptions = scenario(60);
        assumptions.outages.push(outage("stop", "P", 0, 20));
        let report = simulate(&expanded, &selected, &assumptions).unwrap();
        assert_eq!((report.delivered_yd3, report.retained_yd3, report.unbatched_yd3), (15, 0, 0), "{first}, {second}");
        assert_eq!((report.stop, report.stopped_at), (Stop::Complete, T(46)));
        let actual: BTreeMap<_, _> = report.loads.iter().map(|load| (load.key.load.as_str(), &load.actual)).collect();
        let clocks = |load: &str| (actual[load].batch, actual[load].finish, actual[load].ready);
        assert_eq!(clocks(first), (Some(T(20)), Some(T(28)), Some(T(33))));
        assert_eq!(clocks(second), (Some(T(33)), Some(T(41)), Some(T(46))));
    }
}

/// Two customers share the truck here, so the order comes from the planned pour starts and not from one pour.
#[test]
fn a_truck_shared_by_two_pours_keeps_its_planned_order_after_an_outage() {
    for (first, second) in [("alpha", "beta"), ("beta", "alpha")] {
        let (expanded, selected) = fixture(&[(first, "load", "A", 0, 8, 0), (second, "load", "A", 15, 7, 0)]);
        let mut assumptions = scenario(60);
        assumptions.outages.push(outage("stop", "P", 0, 20));
        let report = simulate(&expanded, &selected, &assumptions).unwrap();
        let batch: BTreeMap<_, _> =
            report.loads.iter().map(|load| (load.key.pour.as_str(), load.actual.batch)).collect();
        assert_eq!((batch[first], batch[second]), (Some(T(20)), Some(T(33))), "{first}, {second}");
        assert_eq!(report.delivered_yd3, 15);
    }
}

#[test]
fn a_doomed_predecessor_holds_the_unbatched_suffix_before_any_acquisition() {
    let (mut expanded, selected) = fixture(&[
        ("order", "z-first", "A", 0, 8, 0), ("order", "a-second", "B", 2, 7, 2),
    ]);
    expanded.instance.pours[0].window = Interval::new(T(0), T(12)).unwrap();
    let mut assumptions = scenario(60);
    assumptions.delays.insert(key("order", "z-first"), Delays { outbound: Span(20), ..Delays::default() });
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!(report.loads[1].reason, Some(HoldReason::WindowClosed));
    assert_eq!(report.loads[0].reason, Some(HoldReason::PredecessorUndelivered));
    assert_eq!((report.retained_yd3, report.unbatched_yd3), (0, 15));
    assert!(report.events.iter().all(|event| event.kind != EventKind::BatchStarted));
}

#[test]
fn hard_commitments_are_never_overlapped_by_delayed_phase_or_retained_custody() {
    let (mut expanded, selected) = fixture(&[("order", "load", "A", 0, 8, 0)]);
    expanded.instance.commitments.push(Commitment { resource: "P".into(), window: Interval::new(T(3), T(5)).unwrap(), slots: 1 });
    let mut assumptions = scenario(60);
    assumptions.delays.insert(key("order", "load"), Delays { batching: Span(2), ..Delays::default() });
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!(report.loads[0].actual.batch, Some(T(5)));
    expanded.instance.commitments.clear();
    expanded.instance.commitments.push(Commitment { resource: "A".into(), window: Interval::new(T(20), T(30)).unwrap(), slots: 1 });
    assumptions.delays.clear();
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!((report.loads[0].actual.batch, report.loads[0].actual.ready), (Some(T(30)), Some(T(43))));
}

#[test]
fn multiple_plant_bays_respect_future_hard_capacity_peaks() {
    let (mut expanded, selected) = fixture(&[
        ("alpha", "load", "A", 0, 8, 0),
        ("beta", "load", "B", 0, 7, 4),
        ("gamma", "load", "C", 2, 6, 6),
    ]);
    expanded.instance.resources.insert("P".into(), (Kind::Plant, 2));
    expanded.instance.commitments.push(Commitment {
        resource: "P".into(), window: Interval::new(T(3), T(5)).unwrap(), slots: 1,
    });
    let mut assumptions = scenario(60);
    assumptions.delays.insert(key("alpha", "load"), Delays { batching: Span(3), ..Delays::default() });
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!(report.loads[0].actual.batch, Some(T(0)));
    assert_eq!(report.loads[1].actual.batch, Some(T(0)));
    // At 2 there is currently one free bay, but admitting C would exceed capacity at 3.
    assert_eq!((report.loads[2].actual.batch, report.loads[2].actual.depart), (Some(T(5)), Some(T(7))));
    assert_eq!(report.delivered_yd3, 21);
}

#[test]
fn horizon_and_each_event_budget_preserve_material_and_never_invent_completions() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 8, 0)]);
    let full = simulate(&expanded, &selected, &scenario(60)).unwrap();
    let report = simulate(&expanded, &selected, &scenario(5)).unwrap();
    assert_eq!((report.stop, report.stopped_at, report.loads[0].status), (Stop::Horizon, T(5), Status::Discharging));
    assert_eq!((report.delivered_yd3, report.retained_yd3, report.loads[0].actual.finish), (0, 8, None));
    for limit in 1..8 {
        let mut assumptions = scenario(60);
        assumptions.max_events = limit;
        let report = simulate(&expanded, &selected, &assumptions).unwrap();
        assert_eq!((report.stop, report.events.len()), (Stop::EventLimit, limit));
        assert_eq!(report.events.as_slice(), &full.events[..limit]);
        assert_eq!(report.requested_yd3, report.delivered_yd3 + report.retained_yd3 + report.unbatched_yd3);
        assert_eq!(report.loads[0].actual.finish.is_some(), report.events.iter().any(|event| event.kind == EventKind::Discharged));
        assert_eq!(report.loads[0].actual.ready.is_some(), report.events.iter().any(|event| event.kind == EventKind::Ready));
    }
    let mut assumptions = scenario(60);
    assumptions.max_work = 1;
    let report = simulate(&expanded, &selected, &assumptions).unwrap();
    assert_eq!((report.stop, report.stopped_at, report.unbatched_yd3), (Stop::WorkLimit, T(0), 8));
    assert!(report.events.is_empty());
}

#[test]
fn every_work_cutoff_retains_an_exact_event_prefix_and_matching_actual_clocks() {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 8, 0)]);
    for cancelled in [false, true] {
        let mut assumptions = scenario(60);
        if cancelled {
            assumptions.outages.push(outage("plant", "P", 1, 2));
            assumptions.cancellations.push(Cancellation { pour: "order".into(), at: T(3) });
        }
        let full = simulate(&expanded, &selected, &assumptions).unwrap();
        for limit in 1..full.work {
            assumptions.max_work = limit;
            let report = simulate(&expanded, &selected, &assumptions).unwrap();
            assert_eq!(report.stop, Stop::WorkLimit);
            assert_eq!(report.events.as_slice(), &full.events[..report.events.len()]);
            assert_eq!(report.requested_yd3, report.delivered_yd3 + report.retained_yd3 + report.unbatched_yd3);
            let actual = &report.loads[0].actual;
            for (clock, kind) in [
                (actual.batch, EventKind::BatchStarted), (actual.depart, EventKind::Departed),
                (actual.arrived, EventKind::Arrived), (actual.discharge, EventKind::DischargeStarted),
                (actual.finish, EventKind::Discharged), (actual.washed, EventKind::Washed),
                (actual.back, EventKind::Returned), (actual.ready, EventKind::Ready),
            ] {
                assert_eq!(clock, report.events.iter().find(|event| event.kind == kind).map(|event| event.at));
            }
        }
    }
}

#[test]
fn malformed_public_expansions_and_historical_starts_refuse_before_execution() {
    let specs = [("order", "load", "A", 0, 8, 0)];
    let (mut expanded, selected) = fixture(&specs);
    expanded.traces.clear();
    assert_eq!(simulate(&expanded, &selected, &scenario(60)).unwrap_err().code, RefusalCode::InfeasibleAction);
    let (mut expanded, selected) = fixture(&specs);
    expanded.traces[0][0][0].arrived = T(1);
    assert_eq!(simulate(&expanded, &selected, &scenario(60)).unwrap_err().code, RefusalCode::InfeasibleAction);
    let (mut expanded, selected) = fixture(&specs);
    expanded.instance.as_of = T(1);
    assert_eq!(simulate(&expanded, &selected, &scenario(60)).unwrap_err().code, RefusalCode::InfeasibleAction);
    let (expanded, selected) = fixture(&specs);
    let mut assumptions = scenario(60);
    assumptions.delays.insert(key("order", "load"), Delays { inbound: Span(-1), ..Delays::default() });
    assert_eq!(simulate(&expanded, &selected, &assumptions).unwrap_err().code, RefusalCode::InfeasibleAction);
    assumptions.delays.insert(key("order", "load"), Delays { batching: Span(i64::MAX), ..Delays::default() });
    assert_eq!(simulate(&expanded, &selected, &assumptions).unwrap_err().code, RefusalCode::TimeOverflow);
    assumptions.delays.clear();
    assumptions.cancellations = vec![Cancellation { pour: "order".into(), at: T(1) }, Cancellation { pour: "order".into(), at: T(2) }];
    assert_eq!(simulate(&expanded, &selected, &assumptions).unwrap_err().code, RefusalCode::InfeasibleAction);
    assert_eq!(simulate(&expanded, &vec![Some(vec![usize::MAX])], &scenario(60)).unwrap_err().code, RefusalCode::InfeasibleAction);
}

#[test]
fn forecast_ticket_evidence_cannot_be_silently_treated_as_actual_conduct() {
    use fconc_core::conduct::{ClockAnchor, DischargeTerm, TermSource};
    use fconc_core::dispatch::tickets::{Assessment, Contact, Material, Ticket, qualify};
    use fconc_core::ids::{IdMint, RuleEdition};
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 8, 0)]);
    let mut mint = IdMint::new(1).unwrap();
    let term = DischargeTerm::new(TermSource::Purchaser, mint.mint::<RuleEdition>().unwrap(),
        Interval::new(T(0), T(100)).unwrap(), ClockAnchor::FirstContact, Some(1), None).unwrap();
    let tickets = BTreeMap::from([("order".into(), Ticket {
        term, edition: "C94-21".into(), assessment: Assessment::Finish,
        materials: BTreeMap::from([("load".into(), Material { contact: Contact::FreshBatchStart, turns: BTreeMap::new() })]),
    })]);
    let (qualified, summary) = qualify(expanded, tickets).unwrap();
    assert_eq!(summary.admitted, 1);
    assert_eq!(simulate(&qualified, &selected, &scenario(60)).unwrap_err().code, RefusalCode::InfeasibleAction);
}
