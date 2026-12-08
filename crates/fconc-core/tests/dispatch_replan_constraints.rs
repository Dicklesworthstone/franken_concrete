//! Rolling joint checks preserve immutable work and constrain every complete continuation.
use fconc_core::dispatch::replan::{
    FrozenReason, FrozenTrip, HoldReason, ReplanConstraint, Status, replan_with_constraint, resume_with_constraint,
};
use fconc_core::dispatch::{Instance, Kind, Load, Pour, Selection, Trip, WaitReason};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval};
use fconc_core::units::{Result, UnitError};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

fn trip(driver: &str, truck: &str, start: i64) -> Trip {
    Trip {
        id: driver.into(),
        plant: "plant".into(),
        truck: truck.into(),
        batch: T(start),
        depart: T(start + 1),
        discharge: T(start + 2),
        finish: T(start + 4),
        returned: T(start + 6),
    }
}

fn pour(id: &str, alternatives: Vec<Trip>) -> Pour {
    Pour {
        id: id.into(),
        pump: format!("pump-{id}"),
        window: Interval::new(T(0), T(200)).unwrap(),
        max_gap_us: None,
        loads: vec![Load { id: "load".into(), volume_yd3: 7, alternatives }],
    }
}

fn input(pours: Vec<Pour>) -> Instance {
    let mut resources = BTreeMap::from([("plant".into(), (Kind::Plant, 8))]);
    for p in &pours {
        resources.insert(p.pump.clone(), (Kind::Pump, 1));
        for t in p.loads.iter().flat_map(|l| &l.alternatives) {
            resources.insert(t.truck.clone(), (Kind::Truck, 1));
        }
    }
    Instance { as_of: T(0), resources, commitments: vec![], pours }
}

fn no_frozen() -> BTreeSet<(String, String)> {
    BTreeSet::new()
}

// An independent finite duty model for exercising the generic continuation constraint. Real driver
// clocks and supplied federal rule evidence are evaluated by dispatch::drivers and hos instead.
struct Drivers {
    max_work: i64,
}

impl ReplanConstraint for Drivers {
    fn allows(&self, input: &Instance, selection: &Selection, frozen: &[FrozenTrip]) -> Result<bool> {
        assert_eq!(input.pours.len(), selection.len());
        let mut seen = BTreeSet::new();
        let mut duties: BTreeMap<String, Vec<(i64, i64)>> = BTreeMap::new();
        let mut add = |pour: &str, load: &str, trip: &Trip| {
            if seen.insert((pour.to_owned(), load.to_owned(), trip.id.clone())) {
                duties.entry(trip.id.clone()).or_default().push((trip.batch.0, trip.returned.0));
            }
        };
        for f in frozen {
            add(&f.pour, &f.load, &f.trip);
        }
        for (pour, picks) in input.pours.iter().zip(selection) {
            if let Some(picks) = picks {
                assert_eq!(picks.len(), pour.loads.len(), "the constraint must never see a partial pour");
                for (load, &t) in pour.loads.iter().zip(picks) {
                    add(&pour.id, &load.id, &load.alternatives[t]);
                }
            }
        }
        Ok(duties.values_mut().all(|work| {
            work.sort_unstable();
            work.iter().map(|&(lo, hi)| hi - lo).sum::<i64>() <= self.max_work
                && work.windows(2).all(|pair| pair[0].1 <= pair[1].0)
        }))
    }

    fn work_per_check(&self, input: &Instance) -> usize {
        1 + input.pours.iter().map(|p| p.loads.len()).sum::<usize>() * 32
    }
}

#[test]
fn insertion_backtracks_after_a_complete_joint_refusal() {
    let previous = input(vec![
        pour("early", vec![trip("alice", "A", 5)]),
        pour("later", vec![trip("alice", "B", 15), trip("bob", "B", 15)]),
    ]);
    let mut current = previous.clone();
    current.as_of = T(1);
    let guard = Drivers { max_work: 10 };
    let out = replan_with_constraint(&previous, &vec![None, None], &current, T(1), &no_frozen(), &guard).unwrap();
    assert_eq!(out.complete_pour_yd3, 14);
    assert_eq!(out.pours[1].trips.as_ref().unwrap()[0].id, "bob");
    assert!(out.assess(|input, selected, frozen| guard.allows(input, selected, frozen)).unwrap());
}

#[test]
fn warm_start_is_rechecked_against_current_joint_evidence() {
    let previous = input(vec![
        pour("promised-a", vec![trip("alice", "A", 10)]),
        pour("promised-b", vec![trip("alice", "B", 20), trip("bob", "B", 20)]),
    ]);
    let mut current = previous.clone();
    current.as_of = T(1);
    let out = replan_with_constraint(
        &previous,
        &vec![Some(vec![0]), Some(vec![0])],
        &current,
        T(1),
        &no_frozen(),
        &Drivers { max_work: 10 },
    )
    .unwrap();
    assert_eq!(out.warm_started_pours, 1);
    assert_eq!(out.complete_pour_yd3, 14);
    assert_eq!(out.pours[1].trips.as_ref().unwrap()[0].id, "bob");
    assert_eq!(out.changes.len(), 1);
    assert_eq!(out.changes[0].previous.id, "alice");
    assert_eq!(out.changes[0].replacement.as_ref().unwrap().id, "bob");
}

#[test]
fn exchange_can_free_driver_hours_without_a_physical_resource_conflict() {
    let previous = input(vec![
        pour("promised", vec![trip("alice", "A", 10), trip("bob", "A", 10)]),
        pour("new", vec![trip("alice", "B", 20)]),
    ]);
    let mut current = previous.clone();
    current.as_of = T(1);
    let out = replan_with_constraint(
        &previous,
        &vec![Some(vec![0]), None],
        &current,
        T(1),
        &no_frozen(),
        &Drivers { max_work: 10 },
    )
    .unwrap();
    assert_eq!(out.complete_pour_yd3, 14);
    assert_eq!(out.warm_started_pours, 1);
    assert_eq!(out.pours[0].trips.as_ref().unwrap()[0].id, "bob");
    assert_eq!(out.pours[1].trips.as_ref().unwrap()[0].id, "alice");
    assert_eq!(out.changes[0].replacement.as_ref().unwrap().id, "bob");
}

#[test]
fn different_trucks_cannot_double_book_the_same_driver() {
    let previous =
        input(vec![pour("first", vec![trip("alice", "A", 10)]), pour("second", vec![trip("alice", "B", 10)])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    let out =
        replan_with_constraint(&previous, &vec![None, None], &current, T(1), &no_frozen(), &Drivers { max_work: 100 })
            .unwrap();
    assert_eq!(out.complete_pour_yd3, 7);
    assert_eq!(out.pours[1].status, Status::Waitlisted);
    assert_eq!(out.pours[1].wait, Some(WaitReason::InfeasibleWithPriorBookings));
}

#[test]
fn fixed_duties_of_a_held_partial_pour_still_constrain_new_work() {
    let mut partial = pour("partial", vec![trip("alice", "A", 0)]);
    partial.loads.push(Load { id: "later".into(), volume_yd3: 7, alternatives: vec![trip("bob", "B", 10)] });
    let previous = input(vec![partial, pour("new", vec![trip("alice", "C", 6), trip("bob", "C", 6)])]);
    let mut current = previous.clone();
    current.as_of = T(2);
    current.pours[0].loads[1].alternatives.clear();
    let out = replan_with_constraint(
        &previous,
        &vec![Some(vec![0, 0]), None],
        &current,
        T(2),
        &no_frozen(),
        &Drivers { max_work: 10 },
    )
    .unwrap();
    assert!(!out.dispatch_withheld);
    assert_eq!(out.pours[0].status, Status::Held);
    assert!(out.pours[0].trips.is_none());
    assert_eq!(out.frozen.len(), 1);
    assert_eq!(out.frozen[0].reason, FrozenReason::Started);
    assert_eq!(out.pours[1].trips.as_ref().unwrap()[0].id, "bob");
    assert_eq!(out.complete_pour_yd3, 7);
}

#[test]
fn a_rejected_frozen_baseline_withholds_new_dispatch_and_preserves_physical_history() {
    let previous = input(vec![pour("in-flight", vec![trip("alice", "A", 0)]), pour("new", vec![trip("bob", "B", 10)])]);
    let mut current = previous.clone();
    current.as_of = T(4);
    let out = replan_with_constraint(
        &previous,
        &vec![Some(vec![0]), None],
        &current,
        T(4),
        &no_frozen(),
        &Drivers { max_work: 5 },
    )
    .unwrap();
    assert!(out.dispatch_withheld);
    assert_eq!(out.frozen.len(), 1);
    assert_eq!(out.frozen[0].trip, previous.pours[0].loads[0].alternatives[0]);
    assert_eq!(out.discharged_yd3, 7);
    assert_eq!(out.complete_pour_yd3, 0);
    assert!(out.pours.iter().all(|p| p.status == Status::Held && p.trips.is_none()));
    assert!(out.pours.iter().all(|p| p.holds.iter().any(|h| h.reason == HoldReason::FrozenConductConflict)));
    assert!(out.assess(|_, _, frozen| Ok(frozen[0].progresses())).unwrap());
}

#[test]
fn completed_fixed_trips_are_counted_once_and_keep_their_original_identity() {
    let previous = input(vec![pour("done", vec![trip("alice", "A", 0)]), pour("next", vec![trip("alice", "B", 10)])]);
    let mut current = previous.clone();
    current.as_of = T(6);
    current.pours[0].loads[0].alternatives.clear();
    let out = replan_with_constraint(
        &previous,
        &vec![Some(vec![0]), None],
        &current,
        T(6),
        &no_frozen(),
        &Drivers { max_work: 12 },
    )
    .unwrap();
    assert_eq!(out.pours[0].status, Status::Completed);
    assert_eq!(out.pours[1].status, Status::Scheduled);
    assert_eq!(out.frozen[0].reason, FrozenReason::Completed);
    assert_eq!(out.complete_pour_yd3, 14);
}

struct Expensive {
    cost: usize,
    calls: Cell<usize>,
}

impl ReplanConstraint for Expensive {
    fn allows(&self, _: &Instance, _: &Selection, _: &[FrozenTrip]) -> Result<bool> {
        self.calls.set(self.calls.get() + 1);
        Ok(true)
    }

    fn work_per_check(&self, _: &Instance) -> usize {
        self.cost
    }
}

#[test]
fn exhausted_joint_budget_reports_a_search_limit_without_unbudgeted_checks() {
    let previous = input(vec![pour("work", vec![trip("alice", "A", 10)])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    let guard = Expensive { cost: 500_001, calls: Cell::new(0) };
    let out = replan_with_constraint(&previous, &vec![None], &current, T(1), &no_frozen(), &guard).unwrap();
    assert_eq!(guard.calls.get(), 1);
    assert!(out.budget_limited);
    assert!(!out.dispatch_withheld);
    assert_eq!(out.pours[0].wait, Some(WaitReason::SearchLimit));
    assert_eq!(out.pours[0].status, Status::Waitlisted);
    assert_eq!(out.complete_pour_yd3, 0);
}

#[test]
fn exhausted_search_keeps_the_last_verified_complete_selection() {
    let previous = input(vec![pour("first", vec![trip("alice", "A", 10)]), pour("second", vec![trip("bob", "B", 20)])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    let guard = Expensive { cost: 333_334, calls: Cell::new(0) };
    let out = replan_with_constraint(&previous, &vec![None, None], &current, T(1), &no_frozen(), &guard).unwrap();
    assert_eq!(guard.calls.get(), 2);
    assert!(out.budget_limited);
    assert_eq!(out.pours[0].status, Status::Scheduled);
    assert_eq!(out.pours[1].wait, Some(WaitReason::SearchLimit));
    assert_eq!(out.complete_pour_yd3, 7);
    assert_eq!(out.assess(|_, selected, _| Ok(selected.clone())).unwrap(), [Some(vec![0]), None]);
}

struct Malformed {
    only_selected: bool,
}

impl ReplanConstraint for Malformed {
    fn allows(&self, _: &Instance, selection: &Selection, _: &[FrozenTrip]) -> Result<bool> {
        if !self.only_selected || selection.iter().any(Option::is_some) {
            Err(UnitError::new(RefusalCode::HosLimit, "missing duty history"))
        } else {
            Ok(true)
        }
    }

    fn work_per_check(&self, _: &Instance) -> usize {
        1
    }
}

struct CandidateProgress;

impl ReplanConstraint for CandidateProgress {
    fn allows(&self, input: &Instance, selected: &Selection, frozen: &[FrozenTrip]) -> Result<bool> {
        for f in frozen {
            let p = input.pours.iter().position(|p| p.id == f.pour).unwrap();
            // A future trip's execution permission must come from the proposed continuation, not
            // from the previously admitted timetable. This predicate would reject the old context.
            if f.progresses() != selected[p].is_some() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn work_per_check(&self, _: &Instance) -> usize {
        1
    }
}

#[test]
fn every_probe_and_final_assessment_use_the_same_candidate_progress_context() {
    let previous = input(vec![pour("future", vec![trip("alice", "A", 10)])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    let guard = CandidateProgress;
    let out = replan_with_constraint(&previous, &vec![Some(vec![0])], &current, T(11), &no_frozen(), &guard).unwrap();
    assert!(!out.dispatch_withheld);
    assert_eq!(out.pours[0].status, Status::Scheduled);
    assert!(out.frozen[0].progresses());
    assert!(out.assess(|input, selected, frozen| guard.allows(input, selected, frozen)).unwrap());
}

#[test]
fn malformed_evidence_propagates_and_invalid_work_costs_refuse() {
    let previous = input(vec![pour("work", vec![trip("alice", "A", 10)])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    for only_selected in [false, true] {
        let error =
            replan_with_constraint(&previous, &vec![None], &current, T(1), &no_frozen(), &Malformed { only_selected })
                .unwrap_err();
        assert_eq!(error.code, RefusalCode::HosLimit);
    }
    for cost in [0, 1_000_001] {
        let guard = Expensive { cost, calls: Cell::new(0) };
        let error = replan_with_constraint(&previous, &vec![None], &current, T(1), &no_frozen(), &guard).unwrap_err();
        assert_eq!(error.code, RefusalCode::InfeasibleAction);
        assert_eq!(guard.calls.get(), 0);
    }
}

#[test]
fn report_edits_cannot_forge_progress_or_erase_held_history_on_resume() {
    let previous = input(vec![pour("future", vec![trip("alice", "A", 10)])]);
    let mut current = previous.clone();
    current.as_of = T(1);
    let mut first = replan_with_constraint(
        &previous,
        &vec![Some(vec![0])],
        &current,
        T(11),
        &no_frozen(),
        &Drivers { max_work: 5 },
    )
    .unwrap();
    assert_eq!(first.frozen[0].reason, FrozenReason::Imminent);
    first.frozen.clear();
    first.pours.clear();
    first.as_of = T(999);
    first.dispatch_withheld = false;
    first
        .assess(|saved, selected, frozen| {
            assert_eq!(saved.as_of, T(1));
            assert_eq!(selected, &vec![None]);
            assert_eq!(frozen.len(), 1);
            assert!(!frozen[0].progresses());
            Ok(())
        })
        .unwrap();
    current.as_of = T(20);
    let second = resume_with_constraint(&first, &current, T(20), &no_frozen(), &Drivers { max_work: 100 }).unwrap();
    assert_eq!(second.frozen.len(), 1);
    assert_eq!(second.frozen[0].reason, FrozenReason::Imminent);
    assert_eq!(second.pours[0].status, Status::Held);
    assert!(second.pours[0].holds.iter().any(|h| h.reason == HoldReason::FrozenStartUnconfirmed));
    assert_eq!(second.discharged_yd3, 0);
    assert!(!second.assess(|_, _, frozen| Ok(frozen[0].progresses())).unwrap());
}

#[test]
fn generated_continuations_obey_independent_per_tick_driver_and_resource_checks() {
    for seed in 0..24 {
        let previous = input(vec![pour("started", vec![trip("alice", "original", 0)])]);
        let mut pours = previous.pours.clone();
        for p in 0..3 {
            pours.push(pour(
                &format!("new-{p}"),
                vec![
                    trip("alice", &format!("truck-{p}"), 1 + (seed + p * 5) % 20),
                    trip("bob", &format!("truck-{p}"), 1 + (seed * 2 + p * 3) % 20),
                ],
            ));
        }
        let mut current = input(pours);
        current.as_of = T(1);
        let guard = Drivers { max_work: 12 };
        let out =
            replan_with_constraint(&previous, &vec![Some(vec![0])], &current, T(1), &no_frozen(), &guard).unwrap();
        assert!(!out.dispatch_withheld);
        let mut used = BTreeSet::new();
        let mut occupied: BTreeMap<(String, i64), usize> = BTreeMap::new();
        let mut driver_ticks = [[false; 32]; 2];
        let mut work = [0; 2];
        let mut add = |pour: &str, pump: &str, load: &str, trip: &Trip| {
            if !used.insert((pour.to_owned(), load.to_owned(), trip.id.clone())) {
                return;
            }
            let driver = usize::from(trip.id == "bob");
            for tick in trip.batch.0..trip.returned.0 {
                assert!(!std::mem::replace(&mut driver_ticks[driver][tick as usize], true), "seed {seed}");
                work[driver] += 1;
            }
            for (resource, begin, end) in [
                (trip.plant.as_str(), trip.batch, trip.depart),
                (trip.truck.as_str(), trip.batch, trip.returned),
                (pump, trip.discharge, trip.finish),
            ] {
                for tick in begin.0.max(1)..end.0 {
                    let count = occupied.entry((resource.to_owned(), tick)).or_default();
                    *count += 1;
                    assert!(*count as u64 <= current.resources[resource].1, "seed {seed}, {resource}/{tick}");
                }
            }
        };
        for f in &out.frozen {
            add(&f.pour, &f.pump, &f.load, &f.trip);
        }
        for (pour, outcome) in current.pours.iter().zip(&out.pours) {
            if let Some(trips) = &outcome.trips {
                for (load, trip) in pour.loads.iter().zip(trips) {
                    add(&pour.id, &pour.pump, &load.id, trip);
                }
            }
        }
        assert!(work.iter().all(|&ticks| ticks <= 12));
        assert!(out.assess(|input, selected, frozen| guard.allows(input, selected, frozen)).unwrap());
        let again =
            replan_with_constraint(&previous, &vec![Some(vec![0])], &current, T(1), &no_frozen(), &guard).unwrap();
        assert_eq!(format!("{out:?}"), format!("{again:?}"));
    }
}
