//! Event-owned acquisitions, reveal boundaries and immutable physical continuation.
use fconc_core::dispatch::replan::{FrozenReason, Status, replan};
use fconc_core::dispatch::simulate::{Budget, Change, Event, Phase, RecordKind, Scenario, Stop, run};
use fconc_core::dispatch::{Commitment, Instance, Kind, Load, Pour, Trip};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use std::collections::{BTreeMap, BTreeSet};

fn interval(start: i64, end: i64) -> Interval<T> {
    Interval::new(T(start), T(end)).unwrap()
}

fn trip(id: &str, truck: &str, start: i64) -> Trip {
    Trip {
        id: id.into(),
        plant: "plant".into(),
        truck: truck.into(),
        batch: T(start),
        depart: T(start + 1),
        discharge: T(start + 2),
        finish: T(start + 4),
        returned: T(start + 6),
    }
}

fn load(id: &str, alternatives: Vec<Trip>) -> Load {
    Load { id: id.into(), volume_yd3: 8, alternatives }
}

fn pour(id: &str, loads: Vec<Load>) -> Pour {
    Pour { id: id.into(), pump: "pump".into(), window: interval(0, 100), max_gap_us: None, loads }
}

fn scenario(pours: Vec<Pour>, until: i64) -> Scenario {
    Scenario {
        initial: Instance {
            as_of: T(0),
            resources: BTreeMap::from([
                ("plant".into(), (Kind::Plant, 1)),
                ("pump".into(), (Kind::Pump, 1)),
                ("A".into(), (Kind::Truck, 1)),
                ("B".into(), (Kind::Truck, 1)),
            ]),
            commitments: vec![],
            pours,
        },
        until: T(until),
        events: vec![],
        budget: Budget::default(),
    }
}

fn cancel(id: &str, at: i64, pour: &str) -> Event {
    Event { id: id.into(), at: T(at), change: Change::CancelUnstarted { pour: pour.into() } }
}

fn block(id: &str, at: i64, resource: &str, end: i64) -> Event {
    Event {
        id: id.into(),
        at: T(at),
        change: Change::BlockResource(Commitment { resource: resource.into(), window: interval(at, end), slots: 1 }),
    }
}

fn tag(kind: &RecordKind) -> &'static str {
    match kind {
        RecordKind::Departed { .. } => "depart",
        RecordKind::DischargeFinished { .. } => "finish",
        RecordKind::Returned { .. } => "return",
        RecordKind::Revealed { .. } => "reveal",
        RecordKind::Replanned { .. } => "decide",
        RecordKind::BatchStarted { .. } => "batch",
        RecordKind::DischargeStarted { .. } => "discharge",
    }
}

#[test]
fn complete_day_releases_the_truck_before_acquiring_its_next_load() {
    let input = scenario(
        vec![
            pour("first", vec![load("one", vec![trip("early", "A", 0)])]),
            pour("second", vec![load("one", vec![trip("later", "A", 6)])]),
        ],
        12,
    );
    let out = run(&input).unwrap();
    assert_eq!(out.stop, Stop::Complete);
    assert_eq!(out.as_of, T(12));
    assert_eq!(out.pending_at, None);
    assert_eq!((out.batched_yd3, out.discharged_yd3, out.returned_yd3), (16, 16, 16));
    assert_eq!(out.decisions.len(), 1, "phase transitions do not rerun the planner");
    assert_eq!(out.loads.iter().map(|l| l.age).collect::<Vec<_>>(), vec![Span(12), Span(6)]);
    assert!(out.loads.iter().all(|l| l.phase == Phase::Returned));
    assert_eq!(
        out.trace.iter().map(|r| (r.at.0, tag(&r.kind))).collect::<Vec<_>>(),
        vec![
            (0, "decide"), (0, "batch"), (1, "depart"), (2, "discharge"), (4, "finish"),
            (6, "return"), (6, "batch"), (7, "depart"), (8, "discharge"), (10, "finish"), (12, "return"),
        ]
    );
    // Independent half-open occupancy enumeration over actual acquired trips.
    for at in 0..=12 {
        for (resource, (_, slots)) in &input.initial.resources {
            let occupied = out.loads.iter().filter(|load| {
                let t = &load.trip;
                (t.plant == *resource && t.batch.0 <= at && at < t.depart.0)
                    || (t.truck == *resource && t.batch.0 <= at && at < t.returned.0)
                    || (load.pump == *resource && t.discharge.0 <= at && at < t.finish.0)
            }).count();
            assert!(occupied as u64 <= *slots, "{resource} double-occupied at {at}");
        }
    }
    let again = run(&input).unwrap();
    assert_eq!(out.trace, again.trace);
    assert_eq!(out.loads, again.loads);
}

#[test]
fn cancellation_at_the_exact_batch_tick_precedes_acquisition_and_preserves_legacy_replan() {
    let mut input = scenario(vec![pour("order", vec![load("one", vec![trip("planned", "A", 5)])])], 20);
    input.events.push(cancel("cancel", 5, "order"));
    let out = run(&input).unwrap();
    assert!(out.loads.is_empty());
    assert_eq!(out.cancelled_pours, vec!["order"]);
    assert_eq!(out.batched_yd3, 0);
    assert!(out.decisions[1].report.frozen.is_empty());
    assert_eq!(out.decisions[1].report.pours[0].status, Status::Waitlisted);
    assert!(!out.trace.iter().any(|r| matches!(r.kind, RecordKind::BatchStarted { .. })));

    let mut current = input.initial.clone();
    current.as_of = T(5);
    current.pours[0].loads[0].alternatives.clear();
    let legacy = replan(&input.initial, &vec![Some(vec![0])], &current, T(5), &BTreeSet::new()).unwrap();
    assert_eq!(legacy.frozen[0].reason, FrozenReason::Started, "the supplied-timetable API remains inclusive");
}

#[test]
fn same_tick_reveals_are_grouped_before_one_decision_and_any_new_acquisition() {
    let mut input = scenario(vec![pour("old", vec![load("one", vec![trip("stale", "A", 5)])])], 12);
    input.events = vec![
        Event {
            id: "new-order".into(),
            at: T(5),
            change: Change::ReleaseOrder(pour("new", vec![load("one", vec![trip("new", "A", 5)])])),
        },
        cancel("cancel-old", 5, "old"),
    ];
    let out = run(&input).unwrap();
    assert_eq!(out.decisions.len(), 2);
    assert_eq!(out.loads.len(), 1);
    assert_eq!(out.loads[0].pour, "new");
    let shared: Vec<_> = out.trace.iter().filter(|r| r.at == T(5)).map(|r| &r.kind).collect();
    assert!(matches!(&shared[..], [
        RecordKind::Revealed { event: first }, RecordKind::Revealed { event: second },
        RecordKind::Replanned { decision: 1 }, RecordKind::BatchStarted { pour, .. },
    ] if first == "new-order" && second == "cancel-old" && pour == "new"));
}

#[test]
fn future_order_information_cannot_change_the_executed_prefix_or_start_in_the_past() {
    let mut full = scenario(vec![pour("known", vec![load("one", vec![trip("known", "A", 0)])])], 20);
    let mut prefix = full.clone();
    prefix.until = T(6);
    full.events.push(Event {
        id: "arrives".into(),
        at: T(7),
        change: Change::ReleaseOrder(pour("later", vec![load("one", vec![trip("past", "A", 5), trip("usable", "A", 8)])])),
    });
    let before = run(&prefix).unwrap();
    let out = run(&full).unwrap();
    assert_eq!(out.trace.iter().filter(|r| r.at <= T(6)).cloned().collect::<Vec<_>>(), before.trace);
    assert_eq!(out.decisions[0].report.pours.len(), 1);
    assert_eq!(out.loads[1].trip.id, "usable");
    assert_eq!(out.loads[1].trip.batch, T(8));
}

#[test]
fn resource_reveal_invalidates_a_pending_start_and_expiry_revalidates_the_replacement() {
    let mut input = scenario(vec![pour("order", vec![load("one", vec![trip("stale", "A", 5), trip("replacement", "A", 10)])])], 20);
    input.events.push(block("downtime", 5, "plant", 10));
    let out = run(&input).unwrap();
    assert_eq!(out.decisions.iter().map(|d| d.at).collect::<Vec<_>>(), vec![T(0), T(5), T(10)]);
    assert_eq!(out.loads.len(), 1);
    assert_eq!(out.loads[0].trip.id, "replacement");
    assert_eq!(out.loads[0].trip.batch, T(10));
    assert_eq!(out.loads[0].age, Span(10));
    assert!(!out.trace.iter().any(|r| r.at == T(5) && matches!(r.kind, RecordKind::BatchStarted { .. })));
}

#[test]
fn expired_conflicting_occupancy_recovers_a_held_partial_pour_without_losing_history() {
    let mut input = scenario(vec![pour("order", vec![
        load("first", vec![trip("acquired", "A", 0)]),
        load("second", vec![trip("future", "B", 4)]),
    ])], 12);
    input.events.push(block("conflicting-observation", 1, "A", 3));
    let out = run(&input).unwrap();
    assert!(out.decisions[1].report.dispatch_withheld);
    assert!(!out.decisions[2].report.dispatch_withheld);
    assert_eq!(out.decisions[2].at, T(3));
    assert_eq!(out.loads.len(), 2);
    assert_eq!(out.loads[0].trip.batch, T(0));
    assert_eq!(out.loads[1].trip.batch, T(4));
    assert_eq!((out.batched_yd3, out.discharged_yd3, out.returned_yd3), (16, 16, 16));
}

#[test]
fn held_pending_work_never_turns_into_physical_history_when_its_start_passes() {
    let mut input = scenario(vec![pour("order", vec![
        load("first", vec![trip("acquired", "A", 0)]),
        load("second", vec![trip("missed", "B", 4)]),
    ])], 20);
    input.events.push(block("long-conflict", 1, "A", 10));
    let out = run(&input).unwrap();
    assert_eq!(out.loads.len(), 1);
    assert_eq!(out.loads[0].load, "first");
    assert_eq!((out.batched_yd3, out.discharged_yd3, out.returned_yd3), (8, 8, 8));
    assert_eq!(out.decisions.last().unwrap().report.pours[0].status, Status::Held);
    assert!(!out.decisions.last().unwrap().report.frozen.iter().any(|f| f.load == "second"));
}

#[test]
fn a_physical_release_recovers_blocked_dispatch_before_the_external_block_expires() {
    let mut first = trip("already-acquired", "A", 0);
    first.depart = T(10);
    first.discharge = T(20);
    first.finish = T(30);
    first.returned = T(40);
    let mut later = trip("sole-start", "B", 12);
    later.plant = "other-plant".into();
    let mut input = scenario(vec![
        pour("first", vec![load("one", vec![first])]),
        pour("independent", vec![load("one", vec![later])]),
    ], 40);
    input.initial.resources.insert("other-plant".into(), (Kind::Plant, 1));
    input.events.push(block("contradictory-plant-occupancy", 5, "plant", 15));
    let out = run(&input).unwrap();
    assert!(out.decisions.iter().find(|d| d.at == T(5)).unwrap().report.dispatch_withheld);
    assert!(!out.decisions.iter().find(|d| d.at == T(10)).unwrap().report.dispatch_withheld);
    assert_eq!(out.loads.len(), 2);
    assert_eq!(out.loads[1].trip.batch, T(12));
    assert_eq!(out.returned_yd3, 16);
}

#[test]
fn cancellation_withdraws_unstarted_siblings_but_does_not_reset_or_erase_an_acquired_load() {
    let mut input = scenario(vec![pour("order", vec![
        load("first", vec![trip("acquired", "A", 0)]),
        load("second", vec![trip("withdrawn", "B", 6)]),
    ])], 20);
    input.events.push(cancel("stop-pending", 1, "order"));
    let out = run(&input).unwrap();
    assert_eq!(out.cancelled_pours, vec!["order"]);
    assert_eq!(out.loads.len(), 1);
    assert_eq!(out.loads[0].trip, input.initial.pours[0].loads[0].alternatives[0]);
    assert_eq!(out.loads[0].age, Span(20));
    assert_eq!(out.loads[0].phase, Phase::Returned);
    assert_eq!(out.discharged_yd3, 8);
}

#[test]
fn record_budget_rolls_back_a_whole_tick_including_releases_and_reveals() {
    let mut input = scenario(vec![
        pour("first", vec![load("one", vec![trip("first", "A", 0)])]),
        pour("second", vec![load("one", vec![trip("second", "A", 6)])]),
    ], 12);
    input.budget.max_records = 1;
    let zero = run(&input).unwrap();
    assert_eq!(zero.stop, Stop::RecordBudget);
    assert_eq!(zero.pending_at, Some(T(0)));
    assert!(zero.trace.is_empty() && zero.decisions.is_empty() && zero.loads.is_empty());

    input.budget.max_records = 6;
    let out = run(&input).unwrap();
    assert_eq!(out.stop, Stop::RecordBudget);
    assert_eq!(out.pending_at, Some(T(6)));
    assert_eq!(out.as_of, T(4));
    assert_eq!(out.trace.len(), 5, "one spare record cannot partially commit return plus acquisition");
    assert_eq!(out.loads.len(), 1);
    assert_eq!(out.loads[0].phase, Phase::Returning);
    assert_eq!(out.loads[0].age, Span(4));
    assert_eq!(out.returned_yd3, 0);
}

#[test]
fn decision_budget_preserves_the_last_complete_tick_before_the_new_information() {
    let mut input = scenario(vec![pour("known", vec![load("one", vec![trip("known", "A", 0)])])], 20);
    input.events.push(cancel("cancel", 6, "known"));
    input.budget.max_decisions = 1;
    let out = run(&input).unwrap();
    assert_eq!(out.stop, Stop::DecisionBudget);
    assert_eq!(out.pending_at, Some(T(6)));
    assert_eq!(out.as_of, T(4));
    assert_eq!(out.returned_yd3, 0, "the same-tick return is also withheld at the atomic boundary");
    assert!(out.cancelled_pours.is_empty());
    assert_eq!(out.decisions.len(), 1);
}

#[test]
fn inclusive_horizon_retains_inflight_work_instead_of_counting_planned_volume_as_delivered() {
    let input = scenario(vec![
        pour("first", vec![load("one", vec![trip("first", "A", 0)])]),
        pour("second", vec![load("one", vec![trip("second", "A", 6)])]),
    ], 6);
    let out = run(&input).unwrap();
    assert_eq!(out.stop, Stop::Complete);
    assert_eq!((out.batched_yd3, out.discharged_yd3, out.returned_yd3), (16, 8, 8));
    assert_eq!(out.loads[1].phase, Phase::Batching);
    assert_eq!(out.loads[1].age, Span::ZERO);
}

#[test]
fn malformed_or_retroactive_reveals_and_reused_identities_refuse() {
    let base = scenario(vec![pour("known", vec![load("one", vec![trip("known", "A", 10)])])], 20);
    let mut input = base.clone();
    input.events = vec![cancel("same", 1, "known"), cancel("same", 2, "known")];
    assert_eq!(run(&input).unwrap_err().code, RefusalCode::InfeasibleAction);
    input.events = vec![cancel("later", 2, "known"), cancel("earlier", 1, "known")];
    assert!(run(&input).is_err());
    input.events = vec![cancel("unknown", 1, "not-yet-known")];
    assert!(run(&input).is_err());
    input.events = vec![Event {
        id: "retroactive".into(), at: T(5),
        change: Change::BlockResource(Commitment { resource: "plant".into(), window: interval(4, 6), slots: 1 }),
    }];
    assert!(run(&input).is_err());
    input.events = vec![cancel("cancel", 1, "known"), Event {
        id: "reuse".into(), at: T(2), change: Change::ReleaseOrder(base.initial.pours[0].clone()),
    }];
    assert!(run(&input).is_err());

    let mut invalid = pour("bad", vec![load("one", vec![trip("zero-duration", "A", 5)])]);
    invalid.loads[0].alternatives[0].depart = T(5);
    input.events = vec![Event { id: "bad-order".into(), at: T(1), change: Change::ReleaseOrder(invalid) }, cancel("hide-bad", 1, "bad")];
    assert!(run(&input).is_err(), "same-tick cancellation cannot launder invalid chronology");
}

#[test]
fn elapsed_age_uses_checked_i64_arithmetic_and_does_not_wrap() {
    let start = i64::MIN;
    let mut input = scenario(vec![], i64::MAX);
    input.initial.as_of = T(start);
    input.initial.pours.push(Pour {
        id: "very-old".into(), pump: "pump".into(), window: interval(start, start + 10), max_gap_us: None,
        loads: vec![load("one", vec![trip("old", "A", start)])],
    });
    assert_eq!(run(&input).unwrap_err().code, RefusalCode::TimeOverflow);
}

#[test]
fn simultaneous_releases_precede_reveals_and_registered_order_priority_is_stable() {
    let mut input = scenario(vec![pour("z-first", vec![load("one", vec![trip("old", "A", 0)])])], 12);
    input.events = vec![
        Event { id: "release-z".into(), at: T(6), change: Change::ReleaseOrder(pour("z-second", vec![load("one", vec![trip("z", "A", 6)])])) },
        Event { id: "release-a".into(), at: T(6), change: Change::ReleaseOrder(pour("a-last", vec![load("one", vec![trip("a", "A", 6)])])) },
    ];
    let out = run(&input).unwrap();
    assert_eq!(out.loads.iter().map(|l| l.pour.as_str()).collect::<Vec<_>>(), vec!["z-first", "z-second"]);
    let shared: Vec<_> = out.trace.iter().filter(|r| r.at == T(6)).map(|r| tag(&r.kind)).collect();
    assert_eq!(shared, vec!["return", "reveal", "reveal", "decide", "batch"]);
}
