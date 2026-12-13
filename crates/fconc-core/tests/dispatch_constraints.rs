//! Joint schedule checks must constrain insertion, exchanges and the independent finite oracle.
use fconc_core::dispatch::{
    Instance, Kind, Load, Pour, ScheduleConstraint, Selection, Trip, WaitReason, plan, plan_with_constraint,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval};
use fconc_core::units::{Result, UnitError};
use std::collections::BTreeMap;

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
    let mut resources = BTreeMap::from([("plant".into(), (Kind::Plant, 4))]);
    for p in &pours {
        resources.insert(p.pump.clone(), (Kind::Pump, 1));
        for t in p.loads.iter().flat_map(|l| &l.alternatives) {
            resources.insert(t.truck.clone(), (Kind::Truck, 1));
        }
    }
    Instance { as_of: T(0), resources, commitments: vec![], pours }
}

// A small independent shared-driver model. Production HOS has its own richer duty/history rules.
struct Drivers {
    budget: i64,
}
impl ScheduleConstraint for Drivers {
    fn allows(&self, input: &Instance, selection: &Selection) -> Result<bool> {
        assert_eq!(selection.len(), input.pours.len());
        let mut duties: BTreeMap<&str, Vec<(i64, i64)>> = BTreeMap::new();
        for (p, picks) in input.pours.iter().zip(selection) {
            if let Some(picks) = picks {
                assert_eq!(picks.len(), p.loads.len(), "a callback must never see a partial pour");
                for (l, &choice) in p.loads.iter().zip(picks) {
                    let t = &l.alternatives[choice];
                    duties.entry(&t.id).or_default().push((t.batch.0, t.returned.0));
                }
            }
        }
        Ok(duties.values_mut().all(|work| {
            work.sort_unstable();
            work.iter().map(|&(lo, hi)| hi - lo).sum::<i64>() <= self.budget
                && work.windows(2).all(|pair| pair[0].1 <= pair[1].0)
        }))
    }
    fn work_per_check(&self, input: &Instance) -> usize {
        1 + input.pours.iter().map(|p| p.loads.len()).sum::<usize>() * 16
    }
}

#[test]
fn insertion_backtracks_after_a_joint_refusal_and_oracle_obeys_the_same_constraint() {
    let model = input(vec![
        pour("early", vec![trip("alice", "A", 0)]),
        pour("later", vec![trip("alice", "B", 10), trip("bob", "B", 10)]),
    ]);
    let out = plan_with_constraint(&model, &Drivers { budget: 10 }).unwrap();
    assert_eq!(out.selection, [Some(vec![0]), Some(vec![1])]);
    assert_eq!(out.volume_yd3, 14);
    assert_eq!(out.repair.selection, out.selection);
    let optimum = out.optimum.unwrap();
    assert_eq!(optimum.volume_yd3, 14);
    assert_eq!(optimum.selection, out.selection);
}

#[test]
fn whole_pour_exchange_can_free_driver_hours_without_any_physical_resource_conflict() {
    let model = input(vec![
        pour("promised", vec![trip("alice", "A", 0), trip("bob", "A", 0)]),
        pour("new", vec![trip("alice", "B", 10)]),
    ]);
    let out = plan_with_constraint(&model, &Drivers { budget: 10 }).unwrap();
    assert_eq!(out.selection, [Some(vec![0]), None]);
    assert_eq!(out.wait[1], Some(WaitReason::InfeasibleWithPriorBookings));
    assert_eq!(out.repair.selection, [Some(vec![1]), Some(vec![0])]);
    assert_eq!(out.repair.volume_yd3, 14);
    assert_eq!(out.repair.exchanges.len(), 1);
    assert_eq!(out.repair.exchanges[0].rerouted, Some(0));
    assert_eq!(out.optimum.unwrap().volume_yd3, 14);
}

#[test]
fn shared_driver_cannot_occupy_different_trucks_at_the_same_time() {
    let model = input(vec![pour("a", vec![trip("alice", "A", 0)]), pour("b", vec![trip("alice", "B", 0)])]);
    assert_eq!(plan(&model).unwrap().volume_yd3, 14);
    let out = plan_with_constraint(&model, &Drivers { budget: 100 }).unwrap();
    assert_eq!(out.volume_yd3, 7);
    assert_eq!(out.repair.volume_yd3, 7);
    assert_eq!(out.optimum.unwrap().volume_yd3, 7);
}

#[test]
fn whole_pours_are_checked_together_even_when_priority_is_not_chronological() {
    let mut first = pour("late", vec![trip("alice", "A", 20)]);
    first.max_gap_us = Some(100);
    first.loads.push(Load { id: "second".into(), volume_yd3: 6, alternatives: vec![trip("alice", "A", 30)] });
    let model = input(vec![first, pour("early", vec![trip("alice", "B", 0)])]);
    let out = plan_with_constraint(&model, &Drivers { budget: 18 }).unwrap();
    assert_eq!(out.selection, [Some(vec![0, 0]), Some(vec![0])]);
    assert_eq!(out.volume_yd3, 20);
}

struct Expensive;
impl ScheduleConstraint for Expensive {
    fn allows(&self, _: &Instance, _: &Selection) -> Result<bool> {
        Ok(true)
    }
    fn work_per_check(&self, _: &Instance) -> usize {
        500_001
    }
}

#[test]
fn joint_work_budget_reports_search_limit_without_a_false_exact_benchmark() {
    let model = input(vec![pour("work", vec![trip("alice", "A", 0)])]);
    let out = plan_with_constraint(&model, &Expensive).unwrap();
    assert_eq!(out.selection, [None]);
    assert_eq!(out.wait, [Some(WaitReason::SearchLimit)]);
    assert!(out.repair.budget_limited);
    assert!(out.optimum.is_none());
}

struct Refuse {
    malformed: bool,
}
impl ScheduleConstraint for Refuse {
    fn allows(&self, _: &Instance, _: &Selection) -> Result<bool> {
        if self.malformed { Err(UnitError::new(RefusalCode::HosLimit, "missing history")) } else { Ok(false) }
    }
    fn work_per_check(&self, _: &Instance) -> usize {
        1
    }
}

#[test]
fn invalid_fixed_work_and_malformed_evidence_cannot_be_hidden_by_waitlisting_everything() {
    let model = input(vec![pour("work", vec![trip("alice", "A", 0)])]);
    assert_eq!(
        plan_with_constraint(&model, &Refuse { malformed: false }).err().unwrap().code,
        RefusalCode::InfeasibleAction
    );
    assert_eq!(plan_with_constraint(&model, &Refuse { malformed: true }).err().unwrap().code, RefusalCode::HosLimit);
}

#[test]
fn exact_joint_oracle_matches_an_independent_tick_and_cumulative_work_enumeration() {
    for seed in 0..20 {
        let model = input(
            (0..4)
                .map(|p| {
                    pour(
                        &p.to_string(),
                        vec![
                            trip("alice", &format!("truck-{p}"), (seed + p * 3) % 13),
                            trip("bob", &format!("truck-{p}"), (seed * 2 + p * 5) % 15),
                        ],
                    )
                })
                .collect(),
        );
        let mut best = 0;
        for mut code in 0..81 {
            let mut occupied = [[false; 32]; 2];
            let mut work = [0; 2];
            let mut count = 0;
            let mut fits = true;
            for p in &model.pours {
                let digit = code % 3;
                code /= 3;
                if digit == 0 {
                    continue;
                }
                let driver = digit - 1;
                let t = &p.loads[0].alternatives[driver];
                count += 1;
                for tick in t.batch.0..t.returned.0 {
                    if std::mem::replace(&mut occupied[driver][tick as usize], true) {
                        fits = false;
                    }
                    work[driver] += 1;
                }
            }
            if fits && work.iter().all(|&n| n <= 12) {
                best = best.max(count * 7);
            }
        }
        let guard = Drivers { budget: 12 };
        let out = plan_with_constraint(&model, &guard).unwrap();
        assert!(guard.allows(&model, &out.selection).unwrap());
        assert!(guard.allows(&model, &out.repair.selection).unwrap());
        assert!(out.volume_yd3 <= out.repair.volume_yd3);
        let optimum = out.optimum.unwrap();
        assert_eq!(optimum.volume_yd3, best);
        assert!(out.repair.volume_yd3 <= best);
        assert!(guard.allows(&model, &optimum.selection).unwrap());
    }
}
