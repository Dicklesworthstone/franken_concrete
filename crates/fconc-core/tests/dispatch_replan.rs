//! Rolling Sim dispatch: independent calendar checks, disruptions and preserved load identities.
use fconc_core::dispatch::replan::{FrozenReason, HoldReason, Status, replan, resume};
use fconc_core::dispatch::{Commitment, Instance, Kind, Load, Pour, Trip, WaitReason};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval};
use std::collections::{BTreeMap, BTreeSet};

fn window(a: i64, b: i64) -> Interval<T> {
    Interval::new(T(a), T(b)).unwrap()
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
fn load(id: &str, trips: Vec<Trip>) -> Load {
    Load { id: id.into(), volume_yd3: 8, alternatives: trips }
}
fn pour(id: &str, gap: Option<u64>, loads: Vec<Load>) -> Pour {
    Pour { id: id.into(), pump: "pump".into(), window: window(0, 200), max_gap_us: gap, loads }
}
fn instance(pours: Vec<Pour>) -> Instance {
    Instance {
        as_of: T(0),
        resources: BTreeMap::from([
            ("plant".into(), (Kind::Plant, 1)),
            ("alternate".into(), (Kind::Plant, 1)),
            ("pump".into(), (Kind::Pump, 1)),
            ("A".into(), (Kind::Truck, 1)),
            ("B".into(), (Kind::Truck, 1)),
        ]),
        commitments: vec![],
        pours,
    }
}
fn empty() -> BTreeSet<(String, String)> {
    BTreeSet::new()
}

#[test]
fn started_load_survives_outage_and_remaining_continuous_load_changes_plant() {
    let previous = instance(vec![pour(
        "deck",
        Some(0),
        vec![load("first", vec![trip("departed", "A", 0)]), load("second", vec![trip("original", "B", 2)])],
    )]);
    let mut current = previous.clone();
    current.as_of = T(1);
    current.commitments.push(Commitment { resource: "plant".into(), window: window(2, 3), slots: 1 });
    let mut alternate = trip("replacement", "B", 2);
    alternate.plant = "alternate".into();
    current.pours[0].loads[1].alternatives.push(alternate.clone());
    current.pours.push(pour(
        "new",
        None,
        vec![load("one", vec![trip("too-early", "A", 1), trip("after-return", "A", 6)])],
    ));
    let out = replan(&previous, &vec![Some(vec![0, 0])], &current, T(1), &empty()).unwrap();
    assert!(!out.dispatch_withheld);
    assert_eq!(out.frozen.len(), 1);
    assert_eq!(out.frozen[0].reason, FrozenReason::Started);
    assert_eq!(out.frozen[0].trip, previous.pours[0].loads[0].alternatives[0]);
    assert_eq!(out.pours[0].status, Status::Scheduled);
    let deck = out.pours[0].trips.as_ref().unwrap();
    assert_eq!(deck[0], out.frozen[0].trip);
    assert_eq!(deck[1], alternate);
    assert_eq!(deck[0].finish, deck[1].discharge);
    assert_eq!(out.pours[1].trips.as_ref().unwrap()[0].id, "after-return");
    assert_eq!(out.complete_pour_yd3, 24);
    assert_eq!(out.changes.len(), 1);
    assert_eq!(out.changes[0].load, "second");
}

#[test]
fn warm_start_preserves_a_valid_later_assignment_and_uses_stable_identities() {
    let previous = instance(vec![pour(
        "existing",
        None,
        vec![load("one", vec![trip("earlier", "A", 5), trip("chosen", "A", 20)])],
    )]);
    let mut current = previous.clone();
    current.as_of = T(1);
    current.pours[0].loads[0].alternatives.reverse();
    let out = replan(&previous, &vec![Some(vec![1])], &current, T(1), &empty()).unwrap();
    assert_eq!(out.pours[0].trips.as_ref().unwrap()[0].id, "chosen");
    assert_eq!(out.warm_started_pours, 1);
    assert!(out.frozen.is_empty());
    assert!(out.changes.is_empty());
}

#[test]
fn bounded_exchange_moves_a_tentative_warm_start_without_dropping_the_order() {
    let previous =
        instance(vec![pour("existing", None, vec![load("one", vec![trip("old", "A", 10), trip("later", "A", 20)])])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    current.pours.insert(0, pour("urgent", None, vec![load("one", vec![trip("only", "A", 10)])]));
    let out = replan(&previous, &vec![Some(vec![0])], &current, T(1), &empty()).unwrap();
    assert_eq!(out.warm_started_pours, 1);
    assert_eq!(out.complete_pour_yd3, 16);
    assert_eq!(out.pours[0].trips.as_ref().unwrap()[0].id, "only");
    assert_eq!(out.pours[1].trips.as_ref().unwrap()[0].id, "later");
    assert_eq!(out.changes.len(), 1);
    assert_eq!(out.changes[0].pour, "existing");
    assert_eq!(out.changes[0].previous.id, "old");
    assert_eq!(out.changes[0].replacement.as_ref().unwrap().id, "later");

    let explicit = BTreeSet::from([("existing".into(), "one".into())]);
    let held = replan(&previous, &vec![Some(vec![0])], &current, T(1), &explicit).unwrap();
    assert_eq!(held.frozen[0].reason, FrozenReason::Explicit);
    assert_eq!(held.pours[0].status, Status::Waitlisted);
    assert_eq!(held.pours[1].trips.as_ref().unwrap()[0].id, "old");
    assert_eq!(held.complete_pour_yd3, 8);
}

#[test]
fn freeze_horizon_is_half_open_and_withdrawn_frozen_work_keeps_its_capacity() {
    let previous = instance(vec![pour("existing", None, vec![load("one", vec![trip("old", "A", 10)])])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    current.pours[0].loads[0].alternatives = vec![trip("replacement", "A", 20)];
    current.pours.push(pour("new", None, vec![load("one", vec![trip("competing", "A", 10)])]));
    let mutable = replan(&previous, &vec![Some(vec![0])], &current, T(10), &empty()).unwrap();
    assert!(mutable.frozen.is_empty());
    assert_eq!(mutable.complete_pour_yd3, 16);
    let fixed = replan(&previous, &vec![Some(vec![0])], &current, T(11), &empty()).unwrap();
    assert_eq!(fixed.frozen[0].reason, FrozenReason::Imminent);
    assert_eq!(fixed.frozen[0].trip.id, "old");
    assert_eq!(fixed.pours[0].status, Status::Held);
    assert_eq!(fixed.pours[0].holds[0].reason, HoldReason::FrozenAlternativeWithdrawn);
    assert!(fixed.pours[0].trips.is_none());
    assert_eq!(fixed.pours[1].status, Status::Waitlisted);
    assert_eq!(fixed.complete_pour_yd3, 0);
    assert!(!fixed.dispatch_withheld);
}

#[test]
fn changed_started_trip_cannot_rewrite_the_physical_history() {
    let previous = instance(vec![pour("existing", None, vec![load("one", vec![trip("same-id", "A", 0)])])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    current.pours[0].loads[0].alternatives[0] = trip("same-id", "B", 20);
    current.pours.push(pour("new", None, vec![load("one", vec![trip("competes-with-physical-A", "A", 1)])]));
    let out = replan(&previous, &vec![Some(vec![0])], &current, T(1), &empty()).unwrap();
    assert_eq!(out.frozen[0].trip, previous.pours[0].loads[0].alternatives[0]);
    assert_eq!(out.pours[0].holds[0].reason, HoldReason::FrozenAlternativeChanged);
    assert_eq!(out.pours[0].status, Status::Held);
    assert_eq!(out.pours[1].status, Status::Waitlisted);
    assert!(out.changes.is_empty());
}

#[test]
fn fixed_occupancy_conflict_withholds_new_dispatch_without_inventing_capacity() {
    let previous = instance(vec![pour("started", None, vec![load("one", vec![trip("old", "A", 0)])])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    current.commitments.push(Commitment { resource: "A".into(), window: window(1, 3), slots: 1 });
    current.pours.push(pour("later", None, vec![load("one", vec![trip("otherwise-feasible", "B", 20)])]));
    let out = replan(&previous, &vec![Some(vec![0])], &current, T(1), &empty()).unwrap();
    assert!(out.dispatch_withheld);
    assert_eq!(out.frozen.len(), 1);
    assert_eq!(out.pours[0].holds[0].reason, HoldReason::FrozenCapacityConflict);
    assert!(out.pours.iter().all(|p| p.status == Status::Held && p.trips.is_none()));
    assert_eq!(out.complete_pour_yd3, 0);
}

#[test]
fn completed_history_does_not_need_current_alternatives_or_reserve_past_capacity() {
    let previous = instance(vec![pour("done", None, vec![load("one", vec![trip("old", "A", 0)])])]);
    let mut current = previous.clone();
    current.as_of = T(6);
    current.pours[0].loads[0].alternatives.clear();
    current.pours[0].window = window(50, 100);
    current.pours.push(pour("new", None, vec![load("one", vec![trip("at-return-boundary", "A", 6)])]));
    let out = replan(&previous, &vec![Some(vec![0])], &current, T(6), &empty()).unwrap();
    assert_eq!(out.pours[0].status, Status::Completed);
    assert_eq!(out.frozen[0].reason, FrozenReason::Completed);
    assert_eq!(out.pours[0].trips.as_ref().unwrap()[0].id, "old");
    assert_eq!(out.pours[1].status, Status::Scheduled);
    assert_eq!(out.discharged_yd3, 8);
    assert_eq!(out.complete_pour_yd3, 16);
}

#[test]
fn a_partial_pour_has_history_and_a_hold_when_no_complete_continuation_exists() {
    let previous = instance(vec![pour(
        "partial",
        Some(20),
        vec![load("first", vec![trip("old", "A", 0)]), load("next", vec![trip("later", "B", 10)])],
    )]);
    let mut current = previous.clone();
    current.as_of = T(4);
    current.pours[0].loads[1].alternatives.clear();
    let out = replan(&previous, &vec![Some(vec![0, 0])], &current, T(4), &empty()).unwrap();
    assert_eq!(out.pours[0].status, Status::Held);
    assert_eq!(out.pours[0].holds[0].reason, HoldReason::NoFeasibleContinuation);
    assert!(out.pours[0].trips.is_none());
    assert_eq!(out.frozen[0].trip.finish, T(4));
    assert_eq!(out.discharged_yd3, 8);
    assert_eq!(out.complete_pour_yd3, 0);
}

#[test]
fn successive_replans_retain_in_flight_history_and_do_not_double_book_it() {
    let mut previous = instance(vec![pour("ongoing", None, vec![load("one", vec![trip("old", "A", 0)])])]);
    // A caller may supply an admitted timetable whose first trip was already in flight.
    previous.as_of = T(1);
    let mut current = previous.clone();
    current.as_of = T(2);
    let first = replan(&previous, &vec![Some(vec![0])], &current, T(2), &empty()).unwrap();
    assert_eq!(first.pours[0].status, Status::Scheduled);
    current.as_of = T(3);
    current.pours.push(pour("next", None, vec![load("one", vec![trip("overlap", "A", 3), trip("boundary", "A", 6)])]));
    let second = resume(&first, &current, T(3), &empty()).unwrap();
    assert_eq!(second.frozen.len(), 1);
    assert_eq!(second.frozen[0].trip, first.frozen[0].trip);
    assert_eq!(second.pours[0].status, Status::Scheduled);
    assert_eq!(second.pours[1].trips.as_ref().unwrap()[0].id, "boundary");
    assert_eq!(second.complete_pour_yd3, 16);
    current.as_of = T(6);
    current.pours[0].loads[0].alternatives.clear();
    let third = resume(&second, &current, T(6), &empty()).unwrap();
    assert_eq!(third.pours[0].status, Status::Completed);
    assert_eq!(third.frozen[0].reason, FrozenReason::Completed);
    assert_eq!(third.frozen[1].reason, FrozenReason::Started);
    assert_eq!(third.discharged_yd3, 8);
    assert_eq!(third.complete_pour_yd3, 16);
}

#[test]
fn a_held_partial_pour_can_recover_on_the_next_tick_without_losing_its_first_load() {
    let previous = instance(vec![pour(
        "partial",
        Some(20),
        vec![load("first", vec![trip("old", "A", 0)]), load("next", vec![trip("later", "B", 10)])],
    )]);
    let mut current = previous.clone();
    current.as_of = T(1);
    current.pours[0].loads[1].alternatives.clear();
    let mut first = replan(&previous, &vec![Some(vec![0, 0])], &current, T(1), &empty()).unwrap();
    assert_eq!(first.pours[0].status, Status::Held);
    assert!(first.pours[0].trips.is_none());
    // Presentation fields are not a way to mutate the controller's retained physical history.
    first.frozen.clear();
    first.pours.clear();
    first.as_of = T(999);
    current.as_of = T(2);
    current.pours[0].loads[1].alternatives = vec![trip("recovered", "B", 10)];
    current.pours.push(pour("other", None, vec![load("one", vec![trip("collision", "A", 2), trip("free", "A", 6)])]));
    let second = resume(&first, &current, T(2), &empty()).unwrap();
    assert_eq!(second.frozen.len(), 1);
    assert_eq!(second.frozen[0].trip, previous.pours[0].loads[0].alternatives[0]);
    assert_eq!(second.pours[0].status, Status::Scheduled);
    assert_eq!(second.pours[0].trips.as_ref().unwrap()[1].id, "recovered");
    assert_eq!(second.pours[1].trips.as_ref().unwrap()[0].id, "free");
    assert_eq!(second.complete_pour_yd3, 24);
}

#[test]
fn a_held_future_trip_does_not_become_completed_history_when_its_clocks_pass() {
    let previous = instance(vec![pour("future", None, vec![load("one", vec![trip("old", "A", 10)])])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    current.pours[0].loads[0].alternatives.clear();
    let first = replan(&previous, &vec![Some(vec![0])], &current, T(11), &empty()).unwrap();
    assert_eq!(first.pours[0].status, Status::Held);
    assert_eq!(first.frozen[0].reason, FrozenReason::Imminent);
    current.as_of = T(20);
    current.pours[0].loads[0].alternatives = previous.pours[0].loads[0].alternatives.clone();
    let second = resume(&first, &current, T(20), &empty()).unwrap();
    assert_eq!(second.frozen[0].reason, FrozenReason::Imminent);
    assert_eq!(second.pours[0].status, Status::Held);
    assert!(second.pours[0].holds.iter().any(|h| h.reason == HoldReason::FrozenStartUnconfirmed));
    assert_eq!(second.complete_pour_yd3, 0);
    assert_eq!(second.discharged_yd3, 0);
    assert!(!second.dispatch_withheld);
}

#[test]
fn revised_window_cannot_move_a_started_discharge() {
    let previous = instance(vec![pour("started", None, vec![load("one", vec![trip("old", "A", 0)])])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    current.pours[0].window = window(3, 100);
    let out = replan(&previous, &vec![Some(vec![0])], &current, T(1), &empty()).unwrap();
    assert_eq!(out.pours[0].status, Status::Held);
    assert_eq!(out.pours[0].holds[0].reason, HoldReason::FrozenWindowViolation);
    assert_eq!(out.frozen[0].trip.discharge, T(2));
}

#[test]
fn invalid_prior_selection_and_identity_rewrites_are_refused_before_replanning() {
    let previous = instance(vec![pour("old", None, vec![load("one", vec![trip("x", "A", 0)])])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    for bad in [vec![], vec![Some(vec![])], vec![Some(vec![99])]] {
        assert_eq!(replan(&previous, &bad, &current, T(1), &empty()).unwrap_err().code, RefusalCode::InfeasibleAction);
    }
    let selected = vec![Some(vec![0])];
    current.pours[0].loads[0].volume_yd3 += 1;
    assert_eq!(replan(&previous, &selected, &current, T(1), &empty()).unwrap_err().code, RefusalCode::InfeasibleAction);
    current = previous.clone();
    current.as_of = T(1);
    current.pours.clear();
    assert_eq!(replan(&previous, &selected, &current, T(1), &empty()).unwrap_err().code, RefusalCode::InfeasibleAction);
    current = previous.clone();
    let unknown = BTreeSet::from([("old".into(), "unknown".into())]);
    assert_eq!(replan(&previous, &selected, &current, T(0), &unknown).unwrap_err().code, RefusalCode::InfeasibleAction);
    let mut conflict = previous.clone();
    conflict.pours.push(pour("also", None, vec![load("one", vec![trip("y", "A", 0)])]));
    assert_eq!(
        replan(&conflict, &vec![Some(vec![0]), Some(vec![0])], &conflict, T(0), &empty()).unwrap_err().code,
        RefusalCode::InfeasibleAction
    );
}

#[test]
fn search_truncation_is_a_continuation_limit_not_proved_infeasibility() {
    let previous = instance(vec![pour(
        "large",
        None,
        (0..6).map(|i| load(&i.to_string(), vec![trip("old", "A", i * 10)])).collect(),
    )]);
    let mut current = previous.clone();
    current.as_of = T(1);
    for i in 1..6 {
        current.pours[0].loads[i].alternatives =
            (0..8).map(|j| trip(&j.to_string(), "A", if i == 5 { 210 } else { i as i64 * 10 })).collect();
    }
    let out = replan(&previous, &vec![Some(vec![0; 6])], &current, T(1), &empty()).unwrap();
    assert!(out.budget_limited);
    assert_eq!(out.pours[0].status, Status::Held);
    assert_eq!(out.pours[0].wait, Some(WaitReason::SearchLimit));
    assert_eq!(out.pours[0].holds[0].reason, HoldReason::ContinuationSearchLimit);
    assert_eq!(out.frozen.len(), 1);
    assert_eq!(out.complete_pour_yd3, 0);
}

#[test]
fn generated_replans_pass_an_independent_per_tick_capacity_check() {
    let previous = instance(vec![pour("started", None, vec![load("one", vec![trip("fixed", "A", 0)])])]);
    for seed in 0..32 {
        let mut current = previous.clone();
        current.as_of = T(1);
        for p in 0..3 {
            current.pours.push(pour(
                &format!("new-{p}"),
                None,
                vec![load(
                    "one",
                    (0..3)
                        .map(|k| {
                            trip(
                                &format!("alt-{k}"),
                                if (p + k) % 2 == 0 { "A" } else { "B" },
                                (seed + p * 5 + k * 7) % 22,
                            )
                        })
                        .collect(),
                )],
            ));
        }
        let out = replan(&previous, &vec![Some(vec![0])], &current, T(1), &empty()).unwrap();
        assert!(!out.dispatch_withheld);
        assert_eq!(out.frozen[0].trip, previous.pours[0].loads[0].alternatives[0]);
        assert!(out.complete_pour_yd3 >= 8);
        // Count each selected trip once: frozen trips already appear in the complete itinerary.
        let mut occupied = BTreeSet::new();
        for (p, outcome) in current.pours.iter().zip(&out.pours) {
            let Some(trips) = &outcome.trips else { continue };
            assert_eq!(trips.len(), p.loads.len());
            for t in trips {
                for (resource, begin, end) in
                    [(&t.plant, t.batch, t.depart), (&t.truck, t.batch, t.returned), (&p.pump, t.discharge, t.finish)]
                {
                    for tick in begin.0.max(current.as_of.0)..end.0 {
                        assert!(
                            occupied.insert((resource.clone(), tick)),
                            "seed {seed}, overlap on {resource} at {tick}"
                        );
                    }
                }
            }
        }
        let repeated = replan(&previous, &vec![Some(vec![0])], &current, T(1), &empty()).unwrap();
        assert_eq!(format!("{out:?}"), format!("{repeated:?}"));
    }
}
