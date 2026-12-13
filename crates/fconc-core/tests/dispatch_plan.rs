//! Independent finite-schedule checks for whole-pour insertion and exact enumeration.
use fconc_core::dispatch::{Commitment, Instance, Kind, Load, Pour, Trip, WaitReason, plan};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval};
use std::collections::BTreeMap;

fn window(start: i64, end: i64) -> Interval<T> {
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
fn load(id: &str, volume: u64, alternatives: Vec<Trip>) -> Load {
    Load { id: id.into(), volume_yd3: volume, alternatives }
}
fn pour(id: &str, gap: Option<u64>, loads: Vec<Load>) -> Pour {
    Pour { id: id.into(), pump: "pump".into(), window: window(0, 200), max_gap_us: gap, loads }
}
fn instance(pours: Vec<Pour>) -> Instance {
    Instance {
        as_of: T(0),
        resources: BTreeMap::from([
            ("plant".into(), (Kind::Plant, 1)),
            ("pump".into(), (Kind::Pump, 1)),
            ("A".into(), (Kind::Truck, 1)),
            ("B".into(), (Kind::Truck, 1)),
        ]),
        commitments: vec![],
        pours,
    }
}

#[test]
fn backtracks_to_a_complete_continuous_pour_and_rolls_back_failed_tenders() {
    let input = instance(vec![
        pour("incomplete", Some(0), vec![load("1", 7, vec![trip("first", "A", 0)]), load("2", 8, vec![])]),
        pour(
            "promised",
            Some(0),
            vec![
                load("1", 8, vec![trip("greedy", "A", 0), trip("aligns", "A", 10)]),
                load("2", 6, vec![trip("follow", "B", 12)]),
            ],
        ),
        pour("early", None, vec![load("1", 7, vec![trip("first", "A", 0)])]),
    ]);
    let out = plan(&input).unwrap();
    assert_eq!(out.selection, [None, Some(vec![1, 0]), Some(vec![0])]);
    assert_eq!(out.wait[0], Some(WaitReason::InfeasibleWithPriorBookings));
    assert_eq!(out.volume_yd3, 21);
    assert_eq!(out.optimum.unwrap().volume_yd3, 21);
}

#[test]
fn truck_return_site_window_and_frozen_occupancy_use_distinct_half_open_boundaries() {
    let mut input = instance(vec![
        pour("a", None, vec![load("1", 7, vec![trip("x", "A", 1)])]),
        pour("b", None, vec![load("1", 6, vec![trip("early", "A", 5), trip("back", "A", 7)])]),
    ]);
    input.as_of = T(1);
    input.commitments.push(Commitment { resource: "A".into(), window: window(-10, 1), slots: 1 });
    let out = plan(&input).unwrap();
    assert_eq!(out.selection, [Some(vec![0]), Some(vec![1])]);
    input.commitments[0].window = window(-10, 2);
    input.pours[1].window = window(0, 10);
    let out = plan(&input).unwrap();
    assert_eq!(out.selection, [None, Some(vec![0])]);
    input.commitments.push(Commitment { resource: "A".into(), window: window(1, 3), slots: 1 });
    assert_eq!(plan(&input).err().unwrap().code, RefusalCode::CapacityDoubleAllocated);
}

#[test]
fn truncated_search_never_reports_infeasibility_or_an_exact_bound() {
    // Eight choices fit each early load. None reaches the last load's customer window.
    let loads = (0..6)
        .map(|i| {
            load(
                &i.to_string(),
                1,
                (0..8).map(|j| trip(&j.to_string(), "A", if i == 5 { 210 } else { 10 * i })).collect(),
            )
        })
        .collect();
    let out = plan(&instance(vec![pour("search", None, loads)])).unwrap();
    assert_eq!(out.volume_yd3, 0);
    assert_eq!(out.selection, [None]);
    assert_eq!(out.wait, [Some(WaitReason::SearchLimit)]);
    assert!(out.optimum.is_none());
    assert!(out.repair.budget_limited);
    assert!(out.repair.exchanges.is_empty());
    assert_eq!(out.repair.volume_yd3, 0);
}

#[test]
fn exhaustive_schedule_matches_independent_per_tick_capacity_oracle() {
    // Four single-load tenders, each with two choices plus waiting. Evaluate all 3^4 schedules
    // independently by marking integer ticks occupied for batching, truck circulation and pumping.
    for seed in 0..32 {
        let input = instance(
            (0..4)
                .map(|i| {
                    let times = [(seed + 3 * i) % 11, (seed * 3 + 2 * i + 3) % 12];
                    let opts = times
                        .into_iter()
                        .enumerate()
                        .map(|(j, t)| trip(&j.to_string(), if (i + j) % 2 == 0 { "A" } else { "B" }, t as i64))
                        .collect();
                    pour(&i.to_string(), None, vec![load("one", i as u64 + 3, opts)])
                })
                .collect(),
        );
        let evaluate = |picks: &[Option<Vec<usize>>]| -> Option<u128> {
            let mut occupancy = [[false; 24]; 4];
            let mut volume = 0;
            for (i, selection) in picks.iter().enumerate() {
                let Some(selected) = selection else { continue };
                let l = &input.pours[i].loads[0];
                let t = &l.alternatives[selected[0]];
                for (r, lo, hi) in [
                    (0, t.batch, t.depart),
                    (1, t.discharge, t.finish),
                    (if t.truck == "A" { 2 } else { 3 }, t.batch, t.returned),
                ] {
                    for tick in lo.0..hi.0 {
                        if std::mem::replace(&mut occupancy[r][tick as usize], true) {
                            return None;
                        }
                    }
                }
                volume += u128::from(l.volume_yd3);
            }
            Some(volume)
        };
        let mut best = 0;
        for mut n in 0..81 {
            let picks: Vec<_> = (0..4)
                .map(|_| {
                    let d = n % 3;
                    n /= 3;
                    if d == 0 { None } else { Some(vec![d - 1]) }
                })
                .collect();
            best = best.max(evaluate(&picks).unwrap_or(0))
        }
        let actual = plan(&input).unwrap();
        assert_eq!(evaluate(&actual.selection), Some(actual.volume_yd3));
        assert_eq!(evaluate(&actual.repair.selection), Some(actual.repair.volume_yd3));
        assert!(actual.volume_yd3 <= actual.repair.volume_yd3 && actual.repair.volume_yd3 <= best);
        for (prior, final_route) in actual.selection.iter().zip(&actual.repair.selection) {
            assert!(prior.is_none() || final_route.is_some());
        }
        let optimum = actual.optimum.unwrap();
        assert_eq!(optimum.combinations, 81);
        assert_eq!(optimum.volume_yd3, best);
        assert_eq!(evaluate(&optimum.selection), Some(best));
    }
}

#[test]
fn joint_probe_backtracks_on_target_and_retains_frozen_and_promised_work() {
    let incumbent =
        pour("promised", Some(0), vec![load("l", 8, vec![trip("immediate", "A", 0), trip("later", "A", 6)])]);
    let mut long = trip("tempting", "A", 0);
    long.returned = T(13);
    let mut short = trip("fits-both", "A", 0);
    short.discharge = T(3);
    short.finish = T(5);
    let target = pour("new", None, vec![load("l", 7, vec![long, short])]);
    let mut input = instance(vec![incumbent, target]);
    let out = plan(&input).unwrap();
    assert_eq!(out.selection, [Some(vec![0]), None]);
    assert_eq!(out.repair.selection, [Some(vec![1]), Some(vec![1])]);
    assert_eq!(out.repair.volume_yd3, 15);
    assert_eq!(out.repair.exchanges.len(), 1);
    assert_eq!(out.repair.exchanges[0].admitted, 1);
    assert_eq!(out.repair.exchanges[0].rerouted, Some(0));

    input.commitments.push(Commitment { resource: "A".into(), window: window(6, 7), slots: 1 });
    let out = plan(&input).unwrap();
    assert_eq!(out.repair.selection, out.selection);
    assert_eq!(out.repair.volume_yd3, 8);
    assert!(out.repair.exchanges.is_empty());
}
