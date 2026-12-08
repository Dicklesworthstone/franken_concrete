//! Staffed revisions preserve cumulative duty, immutable assignments and held physical history.
use fconc_core::dispatch::drivers::{self, Assignment, DriverAudit, DriverPlan, rolling};
use fconc_core::dispatch::load_limits::candidate_key;
use fconc_core::dispatch::replan::{self, FrozenReason, Status};
use fconc_core::dispatch::routes::{Counts, Expanded, Trace};
use fconc_core::dispatch::{Instance, Kind, Load, Pour, Selection, Trip};
use fconc_core::hos::{Cycle, DriverClock, Duty, FindingKind, RulePin, Segment};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::Rational;
use std::collections::{BTreeMap, BTreeSet};

const MINUTE: i64 = 60_000_000;

fn at(minutes: i64) -> T {
    T(minutes * MINUTE)
}

fn span(start: i64, end: i64) -> Interval<T> {
    Interval::new(at(start), at(end)).unwrap()
}

fn segment(id: &str, start: i64, end: i64, duty: Duty) -> Segment {
    Segment {
        id: id.into(),
        interval: span(start, end),
        duty,
        max_air_miles: Some(Rational::from_integer(0)),
        evidence: format!("record-{id}"),
    }
}

fn driver(id: &str) -> DriverPlan {
    let coverage = span(-34 * 60, 24 * 60);
    DriverPlan {
        clock: DriverClock {
            driver: id.into(),
            as_of: at(0),
            coverage,
            rule: Some(RulePin {
                id: "federal-property".into(),
                source: "49 CFR Part 395 supplied source".into(),
                edition: "2025".into(),
                valid: coverage,
            }),
            cycle: Some(Cycle::SixtyInSeven),
            carrier_day_origin: Some(at(0)),
            records_evidence: Some("complete driver records".into()),
            reporting_location: "plant".into(),
            segments: vec![segment("rest", -34 * 60, 0, Duty::OffDuty), segment("staffed", 0, 24 * 60, Duty::OnDuty)],
            short_haul: vec![],
            ready_mixed: Some(true),
            construction_restart: None,
        },
        available: vec![coverage_with_start(at(0), coverage)],
    }
}

fn coverage_with_start(start: T, coverage: Interval<T>) -> Interval<T> {
    Interval::new(start, *coverage.end()).unwrap()
}

fn next_plan(audit: &DriverAudit, time: i64) -> DriverPlan {
    let mut clock = audit.clock.clone();
    clock.as_of = at(time);
    clock.segments.retain(|s| *s.interval.start() < at(time));
    for (i, segment) in clock.segments.iter_mut().enumerate() {
        segment.interval = Interval::new(*segment.interval.start(), (*segment.interval.end()).min(at(time))).unwrap();
        segment.id = format!("retained-{i}");
    }
    let mut staffed = segment("staffed", time, 24 * 60, Duty::OnDuty);
    staffed.interval = coverage_with_start(at(time), clock.coverage);
    clock.segments.push(staffed);
    DriverPlan { available: vec![coverage_with_start(at(time), clock.coverage)], clock }
}

fn route(id: &str, truck: &str, start: i64, outbound: i64, inbound: i64) -> (Trip, Trace) {
    let depart = start + 1;
    let arrived = depart + outbound;
    let finish = arrived + 1;
    let back = finish + inbound;
    (
        Trip {
            id: id.into(),
            plant: "plant".into(),
            truck: truck.into(),
            batch: at(start),
            depart: at(depart),
            discharge: at(arrived),
            finish: at(finish),
            returned: at(back + 1),
        },
        Trace {
            ticket: None,
            route: format!("route-{id}"),
            arrived: at(arrived),
            added_hold: Span::ZERO,
            washed: at(finish),
            back: at(back),
        },
    )
}

fn expanded(requests: Vec<Vec<(Trip, Trace)>>) -> Expanded {
    let mut resources = BTreeMap::from([("plant".into(), (Kind::Plant, 8))]);
    let mut pours = Vec::new();
    let mut traces = Vec::new();
    let mut generated = 0;
    for (index, alternatives) in requests.into_iter().enumerate() {
        let pump = format!("pump-{index}");
        resources.insert(pump.clone(), (Kind::Pump, 1));
        for (trip, _) in &alternatives {
            resources.insert(trip.truck.clone(), (Kind::Truck, 1));
        }
        generated += alternatives.len();
        let (alternatives, evidence): (Vec<_>, Vec<_>) = alternatives.into_iter().unzip();
        pours.push(Pour {
            id: format!("pour-{index}"),
            pump,
            window: span(0, 24 * 60),
            max_gap_us: None,
            loads: vec![Load { id: "load".into(), volume_yd3: 7, alternatives }],
        });
        traces.push(vec![evidence]);
    }
    Expanded {
        instance: Instance { as_of: at(0), resources, commitments: vec![], pours },
        traces,
        counts: Counts { generated, ..Counts::default() },
    }
}

fn duplicate(input: &Expanded, time: i64) -> Expanded {
    let mut instance = input.instance.clone();
    instance.as_of = at(time);
    Expanded {
        instance,
        traces: input
            .traces
            .iter()
            .map(|pour| {
                pour.iter()
                    .map(|load| {
                        load.iter()
                            .map(|t| Trace {
                                ticket: None,
                                route: t.route.clone(),
                                arrived: t.arrived,
                                added_hold: t.added_hold,
                                washed: t.washed,
                                back: t.back,
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect(),
        counts: Counts { generated: input.counts.generated, ..Counts::default() },
    }
}

fn assignment(input: &Expanded, pour: usize, load: usize, alternative: usize, name: &str) -> Assignment {
    let p = &input.instance.pours[pour];
    let l = &p.loads[load];
    Assignment {
        key: candidate_key(&p.id, &l.id, &l.alternatives[alternative], &input.traces[pour][load][alternative]),
        driver: name.into(),
        max_air_miles: Some(Rational::from_integer(40)),
        evidence: format!("assignment-{pour}-{load}-{alternative}-{name}"),
    }
}

fn replan(
    initial: &Expanded,
    selected: &Selection,
    current: &Expanded,
    guard: &rolling::Prepared,
    freeze: i64,
) -> replan::Report {
    replan::replan_with_constraint(&initial.instance, selected, &current.instance, at(freeze), &BTreeSet::new(), guard)
        .unwrap()
}

#[test]
fn initial_overlap_cannot_create_a_driver_history() {
    let input = expanded(vec![vec![route("a", "A", 0, 20, 20)], vec![route("b", "B", 0, 20, 20)]]);
    let initial = drivers::prepare(
        &input,
        vec![driver("alice")],
        vec![assignment(&input, 0, 0, 0, "alice"), assignment(&input, 1, 0, 0, "alice")],
    )
    .unwrap();
    let error = rolling::History::start(&initial, &input.instance, &vec![Some(vec![0]), Some(vec![0])]).err().unwrap();
    assert_eq!(error.code, RefusalCode::HosLimit);
}

#[test]
fn elapsed_duty_radius_evidence_and_basis_cannot_be_reset() {
    let input = expanded(vec![vec![route("a", "A", 0, 20, 20)]]);
    let binding = assignment(&input, 0, 0, 0, "alice");
    let initial = drivers::prepare(&input, vec![driver("alice")], vec![binding.clone()]).unwrap();
    let selected = vec![Some(vec![0])];
    let audit = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let current = duplicate(&input, 30);
    for mutation in 0..5 {
        let mut plan = next_plan(&audit.drivers[0], 30);
        let driven = plan.clock.segments.iter_mut().find(|s| s.duty == Duty::Driving).unwrap();
        match mutation {
            0 => driven.duty = Duty::OffDuty,
            1 => driven.max_air_miles = Some(Rational::from_integer(0)),
            2 => driven.evidence = "rewritten record".into(),
            3 => plan.clock.carrier_day_origin = Some(at(1)),
            _ => plan.clock.records_evidence = Some("replacement source".into()),
        }
        let error = rolling::prepare(&current, vec![plan], vec![binding.clone()], &history).err().unwrap();
        assert_eq!(error.code, RefusalCode::InfeasibleAction);
    }
}

#[test]
fn equivalent_prefix_partition_is_accepted_and_future_tentative_work_can_move() {
    let input = expanded(vec![vec![route("a", "A", 60, 20, 20)]]);
    let binding = assignment(&input, 0, 0, 0, "alice");
    let initial = drivers::prepare(&input, vec![driver("alice")], vec![binding.clone()]).unwrap();
    let selected = vec![Some(vec![0])];
    let audited = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let current = duplicate(&input, 30);
    let mut alice = next_plan(&audited.drivers[0], 30);
    let mut rest = alice.clock.segments[0].clone();
    let first = *rest.interval.start();
    rest.id = "rest-second".into();
    rest.interval = span(-60, 0);
    alice.clock.segments[0].interval = Interval::new(first, at(-60)).unwrap();
    alice.clock.segments.insert(1, rest);
    let mut bob = driver("bob");
    bob.clock.as_of = at(30);
    bob.available = vec![span(30, 24 * 60)];
    let guard =
        rolling::prepare(&current, vec![alice, bob], vec![assignment(&current, 0, 0, 0, "bob")], &history).unwrap();
    let report = replan(&input, &selected, &current, &guard, 30);
    assert_eq!(report.pours[0].status, Status::Scheduled);
    let result = guard.audit_report(&report).unwrap();
    assert!(result.admissible);
    assert_eq!(result.assignments[0].driver, "bob");
    assert!(result.drivers[0].clock.segments.iter().all(|s| s.duty != Duty::Driving));
}

#[test]
fn previously_recorded_drivers_cannot_disappear_and_time_cannot_outgrow_coverage() {
    let input = expanded(vec![vec![route("a", "A", 60, 20, 20)]]);
    let initial = drivers::prepare(&input, vec![driver("alice")], vec![]).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &vec![None]).unwrap();
    let current = duplicate(&input, 30);
    assert!(rolling::prepare(&current, vec![], vec![], &history).is_err());
    let mut future = duplicate(&input, 24 * 60 + 1);
    future.instance.pours[0].loads[0].alternatives.clear();
    future.traces[0][0].clear();
    let mut alice = driver("alice");
    alice.clock.as_of = future.instance.as_of;
    alice.clock.coverage = span(-34 * 60, 25 * 60);
    alice.clock.segments[1].interval = span(0, 25 * 60);
    alice.available = vec![];
    assert!(rolling::prepare(&future, vec![alice], vec![], &history).is_err());
}

#[test]
fn accumulated_hours_survive_a_completed_trip_and_withhold_a_new_trip() {
    let input = expanded(vec![vec![route("early", "A", 0, 180, 180)], vec![route("late", "B", 7 * 60, 180, 180)]]);
    let bindings = vec![assignment(&input, 0, 0, 0, "alice"), assignment(&input, 1, 0, 0, "alice")];
    let initial = drivers::prepare(&input, vec![driver("alice")], bindings.clone()).unwrap();
    let selected = vec![Some(vec![0]), None];
    let audit = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let current = duplicate(&input, 400);
    let guard = rolling::prepare(&current, vec![next_plan(&audit.drivers[0], 400)], bindings, &history).unwrap();
    let report = replan(&input, &selected, &current, &guard, 400);
    assert_eq!(report.pours[0].status, Status::Completed);
    assert_eq!(report.pours[1].status, Status::Waitlisted);
    let evaluated = guard.audit_report(&report).unwrap();
    assert!(evaluated.admissible);
    assert_eq!(evaluated.drivers[0].audit.at_decision.driving, Span(360 * MINUTE));
    report
        .assess(|instance, _, frozen| {
            let failed = guard.audit(instance, &vec![Some(vec![0]), Some(vec![0])], frozen)?;
            assert!(!failed.admissible);
            assert!(failed.drivers[0].audit.findings.iter().any(|f| f.kind == FindingKind::DrivingLimit));
            Ok(())
        })
        .unwrap();
}

fn partial_pour() -> Expanded {
    let mut input = expanded(vec![vec![route("first", "A", 0, 20, 20)], vec![route("second", "B", 60, 20, 20)]]);
    let mut second = input.instance.pours.pop().unwrap().loads.remove(0);
    second.id = "second-load".into();
    input.instance.pours[0].loads.push(second);
    let second_trace = input.traces.pop().unwrap().remove(0);
    input.traces[0].push(second_trace);
    input
}

#[test]
fn held_partial_pour_preserves_started_driving_and_its_remaining_occupation() {
    let input = partial_pour();
    let first = assignment(&input, 0, 0, 0, "alice");
    let second = assignment(&input, 0, 1, 0, "alice");
    let initial = drivers::prepare(&input, vec![driver("alice")], vec![first.clone(), second]).unwrap();
    let selected = vec![Some(vec![0, 0])];
    let audit = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let mut current = duplicate(&input, 10);
    current.instance.pours[0].loads[1].alternatives.clear();
    current.traces[0][1].clear();
    let guard = rolling::prepare(&current, vec![next_plan(&audit.drivers[0], 10)], vec![first], &history).unwrap();
    let report = replan(&input, &selected, &current, &guard, 10);
    assert_eq!(report.pours[0].status, Status::Held);
    assert_eq!(report.frozen.len(), 1);
    let checked = guard.audit_report(&report).unwrap();
    assert!(checked.admissible);
    assert_eq!(checked.assignments.len(), 1);
    assert_eq!(checked.drivers[0].audit.at_end.driving, Span(40 * MINUTE));
    let history = guard.advance(&report).unwrap();
    let mut later = duplicate(&current, 50);
    later.instance.pours[0].loads[0].alternatives.clear();
    later.traces[0][0].clear();
    let next = rolling::prepare(&later, vec![next_plan(&checked.drivers[0], 50)], vec![], &history).unwrap();
    let resumed = replan::resume_with_constraint(&report, &later.instance, at(50), &BTreeSet::new(), &next).unwrap();
    assert_eq!(resumed.pours[0].status, Status::Held);
    assert_eq!(resumed.frozen[0].reason, FrozenReason::Completed);
    assert_eq!(next.audit_report(&resumed).unwrap().drivers[0].audit.at_decision.driving, Span(40 * MINUTE));
}

#[test]
fn a_held_future_start_never_turns_into_driving_when_time_passes() {
    let input = expanded(vec![vec![route("future", "A", 60, 20, 20)]]);
    let binding = assignment(&input, 0, 0, 0, "alice");
    let initial = drivers::prepare(&input, vec![driver("alice")], vec![binding]).unwrap();
    let selected = vec![Some(vec![0])];
    let audit = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let mut current = duplicate(&input, 30);
    current.instance.pours[0].loads[0].alternatives.clear();
    current.traces[0][0].clear();
    let guard = rolling::prepare(&current, vec![next_plan(&audit.drivers[0], 30)], vec![], &history).unwrap();
    let report = replan(&input, &selected, &current, &guard, 90);
    assert_eq!(report.pours[0].status, Status::Held);
    assert!(!report.frozen[0].progresses());
    let checked = guard.audit_report(&report).unwrap();
    assert!(checked.drivers[0].clock.segments.iter().all(|s| s.duty != Duty::Driving));
    let history = guard.advance(&report).unwrap();
    let later = duplicate(&current, 120);
    let next = rolling::prepare(&later, vec![next_plan(&checked.drivers[0], 120)], vec![], &history).unwrap();
    let resumed = replan::resume_with_constraint(&report, &later.instance, at(120), &BTreeSet::new(), &next).unwrap();
    assert_eq!(resumed.pours[0].status, Status::Held);
    assert!(!resumed.frozen[0].progresses());
    assert!(next.audit_report(&resumed).unwrap().drivers[0].clock.segments.iter().all(|s| s.duty != Duty::Driving));
}

#[test]
fn frozen_driver_or_phase_rewrites_withhold_continuation_but_preserve_original() {
    for changed_phase in [false, true] {
        let mut input = expanded(vec![vec![route("future", "A", 60, 20, 20)]]);
        input.instance.pours[0].loads[0].alternatives[0].discharge = at(90);
        input.instance.pours[0].loads[0].alternatives[0].finish = at(91);
        input.instance.pours[0].loads[0].alternatives[0].returned = at(112);
        input.traces[0][0][0].washed = at(91);
        input.traces[0][0][0].back = at(111);
        let old = assignment(&input, 0, 0, 0, "alice");
        let initial = drivers::prepare(&input, vec![driver("alice"), driver("bob")], vec![old.clone()]).unwrap();
        let selected = vec![Some(vec![0])];
        let audit = initial.audit_selection(&input.instance, &selected).unwrap();
        let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
        let mut current = duplicate(&input, 30);
        let binding = if changed_phase {
            current.traces[0][0][0].arrived = at(85);
            old
        } else {
            assignment(&current, 0, 0, 0, "bob")
        };
        let guard = rolling::prepare(
            &current,
            audit.drivers.iter().map(|d| next_plan(d, 30)).collect(),
            vec![binding],
            &history,
        )
        .unwrap();
        let report = replan(&input, &selected, &current, &guard, 90);
        assert!(report.dispatch_withheld);
        assert_eq!(report.pours[0].status, Status::Held);
        let checked = guard.audit_report(&report).unwrap();
        assert!(!checked.admissible);
        assert!(checked.conflicts.iter().any(|c| c.contains("assignment or phase trace changed")));
        guard.advance(&report).unwrap();
    }
}

#[test]
fn public_report_mutations_do_not_forge_clock_or_assignment_history() {
    let input = expanded(vec![vec![route("a", "A", 0, 20, 20)]]);
    let binding = assignment(&input, 0, 0, 0, "alice");
    let initial = drivers::prepare(&input, vec![driver("alice")], vec![binding.clone()]).unwrap();
    let selected = vec![Some(vec![0])];
    let audited = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let current = duplicate(&input, 10);
    let guard = rolling::prepare(&current, vec![next_plan(&audited.drivers[0], 10)], vec![binding], &history).unwrap();
    let mut report = replan(&input, &selected, &current, &guard, 10);
    let expected = guard.audit_report(&report).unwrap();
    report.as_of = at(1000);
    report.frozen.clear();
    report.pours.clear();
    report.dispatch_withheld = true;
    assert_eq!(guard.audit_report(&report).unwrap(), expected);
    let history = guard.advance(&report).unwrap();
    let mut later = duplicate(&current, 50);
    later.instance.pours[0].loads[0].alternatives.clear();
    later.traces[0][0].clear();
    let next = rolling::prepare(&later, vec![next_plan(&expected.drivers[0], 50)], vec![], &history).unwrap();
    let result = replan::resume_with_constraint(&report, &later.instance, at(50), &BTreeSet::new(), &next).unwrap();
    assert_eq!(result.pours[0].status, Status::Completed);
}

#[test]
fn constraint_rejects_driver_overlap_with_held_started_work_on_another_truck() {
    let input = expanded(vec![vec![route("early", "A", 0, 40, 40)], vec![route("late", "B", 30, 20, 20)]]);
    let bindings = vec![assignment(&input, 0, 0, 0, "alice"), assignment(&input, 1, 0, 0, "alice")];
    let initial = drivers::prepare(&input, vec![driver("alice")], bindings.clone()).unwrap();
    let selected = vec![Some(vec![0]), None];
    let audited = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let mut current = duplicate(&input, 10);
    current.instance.pours[0].loads[0].alternatives.clear();
    current.traces[0][0].clear();
    let guard =
        rolling::prepare(&current, vec![next_plan(&audited.drivers[0], 10)], vec![bindings[1].clone()], &history)
            .unwrap();
    let report = replan(&input, &selected, &current, &guard, 10);
    assert_eq!(report.pours[0].status, Status::Held);
    assert_eq!(report.pours[1].status, Status::Waitlisted);
    let audit = guard.audit_report(&report).unwrap();
    assert!(audit.admissible);
    assert_eq!(audit.drivers[0].audit.at_end.driving, Span(80 * MINUTE));
}

#[test]
fn unsupported_unconstrained_schedule_cannot_mint_new_history() {
    let input = expanded(vec![vec![route("a", "A", 60, 20, 20)], vec![route("b", "B", 60, 20, 20)]]);
    let bindings = vec![assignment(&input, 0, 0, 0, "alice"), assignment(&input, 1, 0, 0, "alice")];
    let initial = drivers::prepare(&input, vec![driver("alice")], bindings.clone()).unwrap();
    let selected = vec![None, None];
    let audited = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let current = duplicate(&input, 30);
    let guard = rolling::prepare(&current, vec![next_plan(&audited.drivers[0], 30)], bindings, &history).unwrap();
    let report = replan::replan(&input.instance, &selected, &current.instance, at(30), &BTreeSet::new()).unwrap();
    assert!(!guard.audit_report(&report).unwrap().admissible);
    assert_eq!(guard.advance(&report).err().unwrap().code, RefusalCode::HosLimit);
}

#[test]
fn a_held_start_recovered_at_its_exact_tick_still_requires_available_time() {
    let input = expanded(vec![vec![route("future", "A", 60, 20, 20)]]);
    let binding = assignment(&input, 0, 0, 0, "alice");
    let initial = drivers::prepare(&input, vec![driver("alice")], vec![binding.clone()]).unwrap();
    let selected = vec![Some(vec![0])];
    let audited = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let mut current = duplicate(&input, 30);
    current.instance.pours[0].loads[0].alternatives.clear();
    current.traces[0][0].clear();
    let guard = rolling::prepare(&current, vec![next_plan(&audited.drivers[0], 30)], vec![], &history).unwrap();
    let held = replan(&input, &selected, &current, &guard, 90);
    let audited = guard.audit_report(&held).unwrap();
    let history = guard.advance(&held).unwrap();
    let at_start = duplicate(&input, 60);
    let mut plan = next_plan(&audited.drivers[0], 60);
    plan.available.clear();
    let next = rolling::prepare(&at_start, vec![plan], vec![binding], &history).unwrap();
    let result = replan::resume_with_constraint(&held, &at_start.instance, at(60), &BTreeSet::new(), &next).unwrap();
    assert_eq!(result.pours[0].status, Status::Held);
    assert_eq!(result.frozen[0].reason, FrozenReason::Imminent);
    assert!(!result.frozen[0].progresses());
    assert!(next.audit_report(&result).unwrap().drivers[0].clock.segments.iter().all(|s| s.duty != Duty::Driving));
}

#[test]
fn started_trip_cannot_erase_unrelated_fixed_future_driving() {
    let input = expanded(vec![vec![route("a", "A", 0, 20, 20)]]);
    let binding = assignment(&input, 0, 0, 0, "alice");
    let initial = drivers::prepare(&input, vec![driver("alice")], vec![binding.clone()]).unwrap();
    let selected = vec![Some(vec![0])];
    let audited = initial.audit_selection(&input.instance, &selected).unwrap();
    let history = rolling::History::start(&initial, &input.instance, &selected).unwrap();
    let current = duplicate(&input, 10);
    let mut plan = next_plan(&audited.drivers[0], 10);
    plan.clock.segments.pop();
    plan.clock.segments.extend([
        segment("staffed", 10, 21, Duty::OnDuty),
        segment("unrelated-work", 21, 22, Duty::Driving),
        segment("later-staffed", 22, 24 * 60, Duty::OnDuty),
    ]);
    plan.available = vec![span(10, 21), span(22, 24 * 60)];
    let guard = rolling::prepare(&current, vec![plan], vec![binding], &history).unwrap();
    let report = replan(&input, &selected, &current, &guard, 10);
    assert!(report.dispatch_withheld);
    assert_eq!(report.pours[0].status, Status::Held);
    let audit = guard.audit_report(&report).unwrap();
    assert!(!audit.admissible);
    assert!(audit.conflicts.iter().any(|c| c.contains("conflicting fixed duty")));
    let site = audit.drivers[0].clock.segments.iter().find(|s| *s.interval.start() == at(21)).unwrap();
    assert_eq!(site.duty, Duty::OnDuty);
    assert_eq!(audit.drivers[0].audit.at_end.driving, Span(40 * MINUTE));
    guard.advance(&report).unwrap();
}
