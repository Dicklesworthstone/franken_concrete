//! Driver clocks constrain the complete schedule, across truck identities and every solver path.
use fconc_core::dispatch::drivers::{self, Assignment, DriverPlan};
use fconc_core::dispatch::load_limits::candidate_key;
use fconc_core::dispatch::routes::{Counts, Expanded, Trace};
use fconc_core::dispatch::{self, Instance, Kind, Load, Pour, ScheduleConstraint, Trip};
use fconc_core::hos::{self, Cycle, DriverClock, Duty, FindingKind, RulePin, Segment};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::Rational;
use std::collections::{BTreeMap, BTreeSet};

const MINUTE: i64 = 60_000_000;

fn at(minutes: i64) -> T {
    T(minutes * MINUTE)
}

fn interval(start: i64, end: i64) -> Interval<T> {
    Interval::new(at(start), at(end)).unwrap()
}

fn segment(id: &str, start: i64, end: i64, duty: Duty) -> Segment {
    Segment {
        id: id.into(),
        interval: interval(start, end),
        duty,
        max_air_miles: Some(Rational::from_integer(0)),
        evidence: format!("record-{id}"),
    }
}

fn driver(id: &str) -> DriverPlan {
    let coverage = interval(-34 * 60, 24 * 60);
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
            records_evidence: Some("complete supplied driver records".into()),
            reporting_location: "plant".into(),
            segments: vec![
                segment("observed-rest", -34 * 60, 0, Duty::OffDuty),
                segment("staffed-availability", 0, 24 * 60, Duty::OnDuty),
            ],
            short_haul: vec![],
            ready_mixed: Some(true),
            construction_restart: None,
        },
        available: vec![interval(0, 24 * 60)],
    }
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
            window: interval(0, 24 * 60),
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

fn assignment(input: &Expanded, pour: usize, alternative: usize, name: &str) -> Assignment {
    let p = &input.instance.pours[pour];
    let l = &p.loads[0];
    Assignment {
        key: candidate_key(&p.id, &l.id, &l.alternatives[alternative], &input.traces[pour][0][alternative]),
        driver: name.into(),
        max_air_miles: Some(Rational::from_integer(40)),
        evidence: format!("assignment-{pour}-{alternative}-{name}"),
    }
}

#[test]
fn shared_driver_cannot_serve_overlapping_trips_on_different_trucks() {
    let input = expanded(vec![vec![route("a", "A", 0, 20, 20)], vec![route("b", "B", 0, 20, 20)]]);
    let guard = drivers::prepare(
        &input,
        vec![driver("alice")],
        vec![assignment(&input, 0, 0, "alice"), assignment(&input, 1, 0, "alice")],
    )
    .unwrap();
    assert_eq!(dispatch::plan(&input.instance).unwrap().volume_yd3, 14);
    let joint = guard.audit_selection(&input.instance, &vec![Some(vec![0]), Some(vec![0])]).unwrap();
    assert!(!joint.admissible);
    assert!(joint.conflicts.iter().any(|reason| reason.contains("overlapping")));
    let out = guard.plan(&input.instance).unwrap();
    assert_eq!(out.volume_yd3, 7);
    assert_eq!(out.repair.volume_yd3, 7);
    assert_eq!(out.optimum.unwrap().volume_yd3, 7);
}

#[test]
fn cumulative_hos_requires_joint_audit_and_exchange_can_reroute_a_driver() {
    let input = expanded(vec![
        vec![route("alice-first", "A", 0, 180, 180), route("bob-first", "C", 0, 180, 180)],
        vec![route("alice-later", "B", 7 * 60, 180, 180)],
    ]);
    let guard = drivers::prepare(
        &input,
        vec![driver("alice"), driver("bob")],
        vec![assignment(&input, 0, 0, "alice"), assignment(&input, 0, 1, "bob"), assignment(&input, 1, 0, "alice")],
    )
    .unwrap();
    assert!(guard.allows(&input.instance, &vec![Some(vec![0]), None]).unwrap());
    assert!(guard.allows(&input.instance, &vec![None, Some(vec![0])]).unwrap());
    let joint = guard.audit_selection(&input.instance, &vec![Some(vec![0]), Some(vec![0])]).unwrap();
    assert!(!joint.admissible);
    assert!(joint.drivers[0].audit.findings.iter().any(|f| f.kind == FindingKind::DrivingLimit && !f.historical));
    let out = guard.plan(&input.instance).unwrap();
    assert_eq!(out.selection, [Some(vec![0]), None]);
    assert_eq!(out.repair.selection, [Some(vec![1]), Some(vec![0])]);
    assert_eq!(out.repair.volume_yd3, 14);
    assert_eq!(out.optimum.unwrap().volume_yd3, 14);
    assert!(guard.allows(&input.instance, &out.repair.selection).unwrap());
}

#[test]
fn exact_route_phases_preserve_on_duty_gaps_and_report_the_actual_evaluated_clock() {
    let input = expanded(vec![vec![route("trip|4:load|outbound", "A", 60, 60, 30)]]);
    let mut alice = driver("alice");
    alice.clock.segments[1].id = "trip|6:pour-0|4:load|outbound".into();
    let binding = assignment(&input, 0, 0, "alice");
    let expected_key = binding.key.clone();
    let guard = drivers::prepare(&input, vec![alice], vec![binding]).unwrap();
    let checked = guard.audit_selection(&input.instance, &vec![Some(vec![0])]).unwrap();
    assert!(checked.admissible);
    assert_eq!(checked.assignments[0].key, expected_key);
    let supplied = &checked.drivers[0];
    assert_eq!(supplied.audit, hos::audit(&supplied.clock).unwrap());
    assert_eq!(supplied.audit.at_decision.driving, Span::ZERO);
    assert_eq!(supplied.audit.at_end.driving, Span(90 * MINUTE));
    let driving: Vec<_> =
        supplied.clock.segments.iter().filter(|s| s.duty == Duty::Driving).map(|s| s.interval).collect();
    assert_eq!(driving, [interval(61, 121), interval(122, 152)]);
    assert_eq!(supplied.clock.segments.first().unwrap().interval, interval(-34 * 60, 0));
    assert!(
        supplied
            .clock
            .segments
            .iter()
            .filter(|s| *s.interval.start() >= at(0))
            .all(|s| matches!(s.duty, Duty::OnDuty | Duty::Driving))
    );
    assert!(supplied.clock.segments.windows(2).all(|pair| pair[0].interval.end() == pair[1].interval.start()));
    assert_eq!(
        supplied.clock.segments.iter().map(|s| &s.id).collect::<BTreeSet<_>>().len(),
        supplied.clock.segments.len()
    );
}

#[test]
fn availability_uses_the_full_union_but_does_not_fill_a_gap() {
    let input = expanded(vec![vec![route("work", "A", 0, 60, 60)]]);
    let mut adjacent = driver("alice");
    adjacent.available = vec![interval(60, 24 * 60), interval(0, 60)];
    let guard = drivers::prepare(&input, vec![adjacent], vec![assignment(&input, 0, 0, "alice")]).unwrap();
    assert_eq!(guard.plan(&input.instance).unwrap().volume_yd3, 7);
    let mut gap = driver("alice");
    gap.available = vec![interval(0, 60), interval(61, 24 * 60)];
    let guard = drivers::prepare(&input, vec![gap], vec![assignment(&input, 0, 0, "alice")]).unwrap();
    assert!(!guard.candidates()[0].assignable);
    assert_eq!(guard.candidates()[0].refusal, Some(RefusalCode::HosLimit));
    assert_eq!(guard.plan(&input.instance).unwrap().volume_yd3, 0);
}

#[test]
fn availability_cannot_erase_rest_unknown_time_or_fixed_driving() {
    let input = expanded(vec![vec![route("work", "A", 0, 20, 20)]]);
    for duty in [Duty::OffDuty, Duty::Sleeper, Duty::Driving, Duty::Unknown] {
        let mut alice = driver("alice");
        alice.clock.segments[1].duty = duty;
        let error = drivers::prepare(&input, vec![alice], vec![assignment(&input, 0, 0, "alice")]).err().unwrap();
        assert_eq!(error.code, RefusalCode::InfeasibleAction);
    }
    let mut historical = driver("alice");
    historical.available = vec![interval(-1, 1)];
    assert!(drivers::prepare(&input, vec![historical], vec![]).is_err());
    let mut overlap = driver("alice");
    overlap.available = vec![interval(0, 60), interval(30, 90)];
    assert!(drivers::prepare(&input, vec![overlap], vec![]).is_err());
}

#[test]
fn unused_unknown_roster_is_reported_and_only_its_assigned_candidates_are_withheld() {
    let input = expanded(vec![vec![route("unknown-work", "A", 0, 20, 20)], vec![route("known-work", "B", 0, 20, 20)]]);
    let mut unknown = driver("unknown");
    unknown.clock.rule = None;
    unknown.clock.cycle = None;
    unknown.clock.carrier_day_origin = None;
    unknown.clock.records_evidence = None;
    let guard = drivers::prepare(
        &input,
        vec![unknown, driver("known")],
        vec![assignment(&input, 0, 0, "unknown"), assignment(&input, 1, 0, "known")],
    )
    .unwrap();
    assert!(!guard.baseline()[1].audit.admissible);
    assert!(!guard.baseline()[1].audit.findings.is_empty());
    assert!(guard.allows(&input.instance, &vec![None, None]).unwrap());
    let out = guard.plan(&input.instance).unwrap();
    assert_eq!(out.selection, [None, Some(vec![0])]);
    assert_eq!(out.optimum.unwrap().volume_yd3, 7);
    let audited = guard.audit_selection(&input.instance, &out.selection).unwrap();
    assert!(audited.admissible);
    assert!(!audited.drivers[1].audit.admissible);
}

#[test]
fn violating_fixed_future_driving_refuses_even_an_all_wait_schedule() {
    let input = expanded(vec![vec![route("unrequested", "A", 16 * 60, 20, 20)]]);
    let mut alice = driver("alice");
    alice.clock.segments = vec![
        segment("rest", -34 * 60, 0, Duty::OffDuty),
        segment("fixed-work", 0, 15 * 60, Duty::Driving),
        segment("available", 15 * 60, 24 * 60, Duty::OnDuty),
    ];
    alice.available = vec![interval(15 * 60, 24 * 60)];
    let guard = drivers::prepare(&input, vec![alice], vec![]).unwrap();
    let audit = guard.audit_selection(&input.instance, &vec![None]).unwrap();
    assert!(!audit.admissible);
    assert_eq!(guard.plan(&input.instance).err().unwrap().code, RefusalCode::HosLimit);
}

#[test]
fn original_identity_survives_filtering_and_even_unselected_mutations_refuse() {
    let input = expanded(vec![vec![route("missing", "A", 0, 20, 20), route("bound", "B", 60, 20, 20)]]);
    let guard = drivers::prepare(&input, vec![driver("alice")], vec![assignment(&input, 0, 1, "alice")]).unwrap();
    assert!(!guard.candidates()[0].assignable);
    let mut filtered = input.instance.clone();
    filtered.pours[0].loads[0].alternatives.remove(0);
    let out = guard.plan(&filtered).unwrap();
    assert_eq!(out.selection, [Some(vec![0])]);
    let audited = guard.audit_selection(&filtered, &out.selection).unwrap();
    assert_eq!(audited.assignments[0].alternative, "bound");
    assert_eq!(audited.assignments[0].key, guard.candidates()[1].key);
    let mut changed = filtered.clone();
    changed.pours[0].loads[0].alternatives[0].depart.0 += 1;
    assert_eq!(guard.audit_selection(&changed, &vec![None]).unwrap_err().code, RefusalCode::InfeasibleAction);
    changed = filtered.clone();
    changed.pours[0].loads[0].volume_yd3 += 1;
    assert!(guard.audit_selection(&changed, &vec![None]).is_err());
    changed = filtered.clone();
    let repeated = changed.pours[0].loads[0].alternatives[0].clone();
    changed.pours[0].loads[0].alternatives.push(repeated);
    assert!(guard.audit_selection(&changed, &vec![None]).is_err());
}

#[test]
fn duplicate_unmatched_or_unsupported_binding_data_cannot_hide_behind_later_filters() {
    let input = expanded(vec![vec![route("work", "A", 0, 20, 20)]]);
    let binding = assignment(&input, 0, 0, "alice");
    assert!(drivers::prepare(&input, vec![driver("alice")], vec![binding.clone(), binding.clone()]).is_err());
    let mut changed = binding.clone();
    changed.key.route = "unmatched-route".into();
    assert!(drivers::prepare(&input, vec![driver("alice")], vec![changed]).is_err());
    let mut changed = binding.clone();
    changed.driver = "not-a-truck-alias".into();
    assert!(drivers::prepare(&input, vec![driver("alice")], vec![changed]).is_err());
    let mut changed = binding.clone();
    changed.max_air_miles = Some(Rational::from_integer(-1));
    assert!(drivers::prepare(&input, vec![driver("alice")], vec![changed]).is_err());
    let mut changed = binding;
    changed.evidence = "  ".into();
    assert!(drivers::prepare(&input, vec![driver("alice")], vec![changed]).is_err());
}

#[test]
fn complete_clocks_are_merged_by_time_when_insertion_priority_runs_late_work_first() {
    let mut input = expanded(vec![vec![route("late", "A", 10 * 60, 20, 20)], vec![route("early", "B", 60, 20, 20)]]);
    input.instance.pours[0].max_gap_us = Some(0);
    let guard = drivers::prepare(
        &input,
        vec![driver("alice")],
        vec![assignment(&input, 0, 0, "alice"), assignment(&input, 1, 0, "alice")],
    )
    .unwrap();
    let out = guard.plan(&input.instance).unwrap();
    assert_eq!(out.selection, [Some(vec![0]), Some(vec![0])]);
    let checked = guard.audit_selection(&input.instance, &out.selection).unwrap();
    let driving: Vec<_> = checked.drivers[0]
        .clock
        .segments
        .iter()
        .filter(|s| s.duty == Duty::Driving)
        .map(|s| *s.interval.start())
        .collect();
    assert_eq!(driving, [at(61), at(82), at(601), at(622)]);
    assert_eq!(checked.drivers[0].audit.at_end.driving, Span(80 * MINUTE));
}

#[test]
fn adjacent_whole_trip_assignments_share_an_endpoint_without_double_booking() {
    let input = expanded(vec![vec![route("first", "A", 0, 20, 20)], vec![route("next", "B", 43, 20, 20)]]);
    let guard = drivers::prepare(
        &input,
        vec![driver("alice")],
        vec![assignment(&input, 0, 0, "alice"), assignment(&input, 1, 0, "alice")],
    )
    .unwrap();
    assert_eq!(guard.plan(&input.instance).unwrap().volume_yd3, 14);
    assert!(guard.audit_selection(&input.instance, &vec![Some(vec![0]), Some(vec![0])]).unwrap().admissible);
}

#[test]
fn malformed_selection_shapes_refuse_without_indexing_or_inventing_partial_pours() {
    let input = expanded(vec![vec![route("work", "A", 0, 20, 20)]]);
    let guard = drivers::prepare(&input, vec![driver("alice")], vec![assignment(&input, 0, 0, "alice")]).unwrap();
    for selection in [vec![], vec![Some(vec![])], vec![Some(vec![1])], vec![Some(vec![0, 0])]] {
        assert_eq!(guard.audit_selection(&input.instance, &selection).unwrap_err().code, RefusalCode::InfeasibleAction);
    }
}

#[test]
fn zero_duration_route_travel_remains_on_duty_without_fabricated_driving() {
    let input = expanded(vec![vec![route("onsite", "A", 0, 0, 0)]]);
    let guard = drivers::prepare(&input, vec![driver("alice")], vec![assignment(&input, 0, 0, "alice")]).unwrap();
    let audit = guard.audit_selection(&input.instance, &vec![Some(vec![0])]).unwrap();
    assert!(audit.admissible);
    assert_eq!(audit.drivers[0].audit.at_end.driving, Span::ZERO);
    assert!(!audit.drivers[0].clock.segments.iter().any(|s| s.duty == Duty::Driving));
}

#[test]
fn long_valid_source_identities_do_not_overflow_derived_hos_record_identity_limits() {
    let mut input = expanded(vec![vec![route("work", "A", 0, 20, 20)]]);
    input.instance.pours[0].id = "p".repeat(1024);
    input.instance.pours[0].loads[0].id = "l".repeat(1024);
    input.instance.pours[0].loads[0].alternatives[0].id = "t".repeat(1024);
    let mut alice = driver("alice");
    alice.clock.segments[0].id = "r".repeat(1024);
    alice.clock.segments[1].id = "a".repeat(1024);
    let key = assignment(&input, 0, 0, "alice");
    let guard = drivers::prepare(&input, vec![alice], vec![key.clone()]).unwrap();
    let audited = guard.audit_selection(&input.instance, &vec![Some(vec![0])]).unwrap();
    assert!(audited.admissible);
    assert_eq!(audited.assignments[0].key, key.key);
    assert_eq!(audited.assignments[0].alternative, "t".repeat(1024));
    assert!(audited.drivers[0].clock.segments.iter().all(|segment| segment.id.len() <= 1024));
}

#[test]
fn inserting_driving_into_available_other_work_cannot_erase_a_required_break_before_fixed_driving() {
    let input = expanded(vec![vec![route("during-break", "A", 8 * 60, 10, 10)]]);
    let mut alice = driver("alice");
    alice.clock.segments = vec![
        segment("rest", -34 * 60, 0, Duty::OffDuty),
        segment("fixed-first", 0, 8 * 60, Duty::Driving),
        segment("staffed-break", 8 * 60, 8 * 60 + 30, Duty::OnDuty),
        segment("fixed-later", 8 * 60 + 30, 9 * 60, Duty::Driving),
        segment("other-work", 9 * 60, 24 * 60, Duty::OnDuty),
    ];
    alice.available = vec![interval(8 * 60, 8 * 60 + 30)];
    let guard = drivers::prepare(&input, vec![alice], vec![assignment(&input, 0, 0, "alice")]).unwrap();
    assert!(guard.baseline()[0].audit.admissible);
    assert!(guard.allows(&input.instance, &vec![None]).unwrap());
    let attempted = guard.audit_selection(&input.instance, &vec![Some(vec![0])]).unwrap();
    assert!(!attempted.admissible);
    assert!(
        attempted.drivers[0]
            .audit
            .findings
            .iter()
            .any(|finding| { finding.kind == FindingKind::BreakRequired && finding.at >= at(8 * 60 + 30) })
    );
    assert_eq!(guard.plan(&input.instance).unwrap().volume_yd3, 0);
}
