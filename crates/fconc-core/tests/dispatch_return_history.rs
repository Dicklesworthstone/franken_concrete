//! Custody history preserves actual admitted trips without laundering held starts or changed phases.
use fconc_core::conduct::LoadReading;
use fconc_core::dispatch::replan::{self, Status};
use fconc_core::dispatch::returns::{self, prepare};
use fconc_core::dispatch::routes::{Counts, Expanded, Trace};
use fconc_core::dispatch::{Instance, Kind, Load, Pour, Trip};
use fconc_core::econ::{ExactMoney, MonetaryBasis};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::{Amount, Book, OpeningLot, ReturnReason};
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::Rational;
use std::collections::{BTreeMap, BTreeSet};

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn inventory(as_of: i64, occupied: bool) -> Book {
    let opening = if occupied {
        vec![OpeningLot {
            id: "return".into(),
            source_load: "old-load".into(),
            source_ticket: "old-ticket".into(),
            job: "old-job".into(),
            truck: "truck".into(),
            source_mass_ug: 2000,
            amount: Amount { mass_ug: 1000, physical_water_ug: 100 },
            density_kg_m3: Rational::integer(2400),
            density_evidence: "density".into(),
            first_contact: T(-20),
            reading: LoadReading { at: T(0), revolutions: Some(0) },
            fresh_until: T(1000),
            max_revolutions: Some(300),
            freshness_evidence: "freshness".into(),
            reason: ReturnReason::Leftover,
            source_evidence: "source".into(),
            scm_lots: vec![],
            additions: vec![],
            reuse_authority: None,
            carrying_cost: ExactMoney::from_quanta(Rational::integer(10), basis()),
        }]
    } else {
        vec![]
    };
    Book::new(T(as_of), basis(), opening).unwrap()
}

fn expanded(as_of: i64) -> Expanded {
    let timing = |start| {
        (
            Trip {
                id: format!("trip-{start}"),
                plant: "plant".into(),
                truck: "truck".into(),
                batch: T(start),
                depart: T(start + 2),
                discharge: T(start + 13),
                finish: T(start + 16),
                returned: T(start + 30),
            },
            Trace {
                ticket: None,
                route: "route".into(),
                arrived: T(start + 12),
                added_hold: Span(0),
                washed: T(start + 17),
                back: T(start + 27),
            },
        )
    };
    let (first, first_trace) = timing(10);
    let (later, later_trace) = timing(100);
    Expanded {
        instance: Instance {
            as_of: T(as_of),
            resources: BTreeMap::from([
                ("plant".into(), (Kind::Plant, 1)),
                ("truck".into(), (Kind::Truck, 1)),
                ("pump".into(), (Kind::Pump, 1)),
            ]),
            commitments: vec![],
            pours: vec![Pour {
                id: "pour".into(),
                pump: "pump".into(),
                window: Interval::new(T(0), T(200)).unwrap(),
                max_gap_us: None,
                loads: vec![Load { id: "load".into(), volume_yd3: 8, alternatives: vec![first, later] }],
            }],
        },
        traces: vec![vec![vec![first_trace, later_trace]]],
        counts: Counts { generated: 2, ..Counts::default() },
    }
}

fn initial() -> (Instance, returns::History) {
    let source = expanded(0);
    let prepared = prepare(&source, &inventory(0, false), None).unwrap();
    let history = prepared.start(&source.instance, &vec![Some(vec![0])]).unwrap();
    (source.instance, history)
}

#[test]
fn executed_trip_keeps_admission_while_current_stock_blocks_every_new_batch() {
    let (_, history) = initial();
    let current = expanded(20);
    let prepared = prepare(&current, &inventory(20, true), Some(&history)).unwrap();
    let summary = prepared.summary();
    assert_eq!((summary.admitted, summary.withheld), (1, 1));
    assert!(summary.candidates[0].retained_history);
    assert!(!summary.candidates[1].retained_history);
    assert_eq!(summary.candidates[1].refusal, Some(RefusalCode::CapacityDoubleAllocated));
    assert_eq!(summary.custody["truck"].amount.mass_ug, 1000);
    let (qualified, _) = prepared.qualify(current).unwrap();
    assert_eq!(qualified.instance.pours[0].loads[0].alternatives.len(), 1);
    assert_eq!(qualified.instance.pours[0].loads[0].alternatives[0].id, "trip-10");
}

#[test]
fn snapshot_audit_still_refuses_unbound_past_candidates() {
    let error = returns::audit(&expanded(20), &inventory(20, false)).unwrap_err();
    assert_eq!(error.code, RefusalCode::InfeasibleAction);
}

#[test]
fn selected_custody_conflict_cannot_create_an_initial_history_token() {
    let source = expanded(0);
    let prepared = prepare(&source, &inventory(0, true), None).unwrap();
    let error = prepared.start(&source.instance, &vec![Some(vec![0])]).unwrap_err();
    assert_eq!(error.code, RefusalCode::InfeasibleAction);
}

#[test]
fn an_unselected_past_alternative_has_no_historical_permission() {
    let source = expanded(0);
    let prepared = prepare(&source, &inventory(0, false), None).unwrap();
    let history = prepared.start(&source.instance, &vec![Some(vec![1])]).unwrap();
    let prepared = prepare(&expanded(20), &inventory(20, false), Some(&history)).unwrap();
    let candidate = &prepared.summary().candidates[0];
    assert!(!candidate.retained_history);
    assert!(!candidate.admitted);
    assert_eq!(candidate.refusal, Some(RefusalCode::InfeasibleAction));
}

#[test]
fn unchanged_trip_id_cannot_hide_rewritten_elapsed_phase_timing() {
    let (_, history) = initial();
    let mut current = expanded(20);
    current.traces[0][0][0].arrived = T(23);
    let prepared = prepare(&current, &inventory(20, false), Some(&history)).unwrap();
    assert!(!prepared.summary().candidates[0].admitted);
    assert_eq!(prepared.summary().candidates[0].refusal, Some(RefusalCode::InfeasibleAction));
    let (qualified, _) = prepared.qualify(current).unwrap();
    assert_eq!(qualified.instance.pours[0].loads[0].alternatives[0].id, "trip-100");
}

#[test]
fn changed_downstream_trace_cannot_reuse_an_immutable_prepared_verdict() {
    let source = expanded(0);
    let prepared = prepare(&source, &inventory(0, false), None).unwrap();
    let mut changed = expanded(0);
    changed.traces[0][0][0].arrived = T(23);
    let error = prepared.qualify(changed).err().expect("phase mutation must fail");
    assert_eq!(error.code, RefusalCode::InfeasibleAction);
}

#[test]
fn held_future_start_stays_unexecuted_and_public_report_edits_are_ignored() {
    let (old, history) = initial();
    let current = expanded(5);
    let prepared = prepare(&current, &inventory(5, true), Some(&history)).unwrap();
    let (qualified, _) = prepared.qualify(current).unwrap();
    let mut report = replan::replan(&old, &vec![Some(vec![0])], &qualified.instance, T(11), &BTreeSet::new()).unwrap();
    assert_eq!(report.pours[0].status, Status::Held);
    report.as_of = T(999);
    report.frozen.clear();
    report.pours.clear();
    let history = prepared.advance(&report).unwrap();
    let prepared = prepare(&expanded(50), &inventory(50, false), Some(&history)).unwrap();
    assert!(!prepared.summary().candidates[0].retained_history);
    assert!(!prepared.summary().candidates[0].admitted);
    assert!(prepared.summary().candidates[1].admitted);
}

#[test]
fn started_history_survives_withdrawal_and_later_completion() {
    let (old, history) = initial();
    let mut current = expanded(20);
    current.instance.pours[0].loads[0].alternatives.remove(0);
    current.traces[0][0].remove(0);
    let prepared = prepare(&current, &inventory(20, true), Some(&history)).unwrap();
    let (qualified, _) = prepared.qualify(current).unwrap();
    let report = replan::replan(&old, &vec![Some(vec![0])], &qualified.instance, T(20), &BTreeSet::new()).unwrap();
    assert_eq!(report.pours[0].status, Status::Held);
    let history = prepared.advance(&report).unwrap();
    let prepared = prepare(&expanded(50), &inventory(50, true), Some(&history)).unwrap();
    assert!(prepared.summary().candidates[0].retained_history);
    assert!(prepared.summary().candidates[0].admitted);
    assert!(!prepared.summary().candidates[1].admitted);
}

#[test]
fn a_history_token_cannot_advance_backwards() {
    let (old, history) = initial();
    let current = expanded(20);
    let prepared = prepare(&current, &inventory(20, false), Some(&history)).unwrap();
    let report = replan::replan(&old, &vec![Some(vec![0])], &current.instance, T(20), &BTreeSet::new()).unwrap();
    let history = prepared.advance(&report).unwrap();
    let error = prepare(&expanded(10), &inventory(10, false), Some(&history)).err().expect("clock regression");
    assert_eq!(error.code, RefusalCode::InfeasibleAction);
}

#[test]
fn an_unrelated_valid_report_cannot_erase_started_custody_history() {
    let (old, history) = initial();
    let current = expanded(20);
    let prepared = prepare(&current, &inventory(20, false), Some(&history)).unwrap();
    // This is a physically valid report, but it was computed from a different prior selection.
    let unrelated = replan::replan(&old, &vec![None], &current.instance, T(20), &BTreeSet::new()).unwrap();
    let error = prepared.advance(&unrelated).unwrap_err();
    assert_eq!(error.code, RefusalCode::InfeasibleAction);
}

#[test]
fn recovering_a_held_trip_exactly_at_its_start_still_needs_current_custody_admission() {
    let (old, history) = initial();
    let before_start = expanded(5);
    let prepared = prepare(&before_start, &inventory(5, true), Some(&history)).unwrap();
    let (qualified, _) = prepared.qualify(before_start).unwrap();
    let held = replan::replan(&old, &vec![Some(vec![0])], &qualified.instance, T(11), &BTreeSet::new()).unwrap();
    assert_eq!(held.pours[0].status, Status::Held);
    let history = prepared.advance(&held).unwrap();
    let at_start = expanded(10);
    let prepared = prepare(&at_start, &inventory(10, true), Some(&history)).unwrap();
    assert!(!prepared.summary().candidates[0].admitted);
    // The physical kernel alone can recover this assignment at the exact start boundary. Its new
    // progresses flag is future admission, not proof that custody was checked or execution occurred.
    let unconstrained = replan::resume(&held, &at_start.instance, T(10), &BTreeSet::new()).unwrap();
    assert_eq!(unconstrained.pours[0].status, Status::Scheduled);
    let error = prepared.advance(&unconstrained).unwrap_err();
    assert_eq!(error.code, RefusalCode::InfeasibleAction);
}
