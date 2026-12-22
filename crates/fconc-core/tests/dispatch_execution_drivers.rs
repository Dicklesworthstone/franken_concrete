//! Actual driver occupancy, causal HOS admission, stranded custody and bounded prefixes.

use fconc_core::conduct::{ClockAnchor, DischargeTerm, TermSource};
use fconc_core::dispatch::routes::{Expanded, LoadRequest, Qualification, Route, Shift, expand};
use fconc_core::dispatch::simulation::drivers::{Assignment, Driver, EvidenceSet, Report, Stage};
use fconc_core::dispatch::simulation::load_limits::{Evidence as LoadEvidence, EvidenceSet as LoadEvidenceSet};
use fconc_core::dispatch::simulation::tickets::{Ticket, TicketSet};
use fconc_core::dispatch::simulation::{
    Cancellation, Delays, EventKind, HoldReason, LoadKey, MAX_EVENTS, MAX_WORK, Outage, Scenario, Status, Stop,
    simulate_with_drivers,
};
use fconc_core::dispatch::tickets::{Assessment, Contact};
use fconc_core::dispatch::{Instance, Kind, Pour, Selection};
use fconc_core::hos::{Cycle, DriverClock, Duty, FindingKind, RulePin as HosRule, Segment, ShortHaul};
use fconc_core::ids::{IdMint, RuleEdition};
use fconc_core::load_limits::{
    AuditContext, AuditInput, CheckKind, CheckScope, Constraint, GrossObservation, Limit, Observation, RulePin,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::{Rational, exact::Rational as Exact};
use std::collections::BTreeMap;

const HOUR: i64 = 3_600_000_000;
/// `pour` names the only load of a pour, and `pour/load` one of several.
fn key(name: &str) -> LoadKey {
    let (pour, load) = name.split_once('/').unwrap_or((name, "load"));
    LoadKey { pour: pour.into(), load: load.into() }
}
fn interval(start: i64, end: i64) -> Interval<T> {
    Interval::new(T(start), T(end)).unwrap()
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

fn driver(window_left: i64) -> Driver {
    let shift = -14 * HOUR + window_left;
    let part = |id: &str, start, end, duty| Segment {
        id: id.into(),
        interval: interval(start, end),
        duty,
        max_air_miles: Some(Rational::ZERO),
        evidence: "supplied-record".into(),
    };
    Driver {
        history: DriverClock {
            driver: "driver".into(),
            as_of: T(0),
            coverage: interval(-48 * HOUR, 0),
            rule: Some(HosRule {
                id: "federal".into(),
                source: "supplied-2025-source".into(),
                edition: "2025".into(),
                valid: interval(-48 * HOUR, 24 * HOUR),
            }),
            cycle: Some(Cycle::SixtyInSeven),
            carrier_day_origin: Some(T(0)),
            records_evidence: Some("complete-history".into()),
            reporting_location: "plant".into(),
            segments: vec![part("rest", -48 * HOUR, shift, Duty::OffDuty), part("work", shift, 0, Duty::OnDuty)],
            short_haul: Vec::new(),
            ready_mixed: Some(true),
            construction_restart: None,
        },
        staffed_until: T(100),
        standby_max_air_miles: Some(Rational::ZERO),
        evidence: "staffed-on-duty".into(),
    }
}

fn load_audit(truck: &str, at: T) -> AuditInput {
    let reading = |mass| Observation {
        value: Exact::from_integer(mass),
        uncertainty: Exact::from_integer(0),
        evidence: Some("observed-scale".into()),
    };
    let rule = || RulePin {
        id: "gross".into(),
        edition: "supplied-sim".into(),
        source: "supplied-source".into(),
        precedence: vec!["supplied-statute".into()],
    };
    AuditInput {
        context: AuditContext {
            vehicle: truck.into(),
            route_segments: vec!["segment".into()],
            at_micros: at.0,
            axle_count: Some(5),
            route_rule: Some(rule()),
        },
        gross: GrossObservation {
            tare: Some(reading(28_000)),
            batches: vec![reading(30_000)],
            retained: Some(reading(0)),
            fuel_water: Some(reading(0)),
        },
        required_constraints: vec!["gross".into()],
        constraints: vec![Constraint {
            id: "gross".into(),
            kind: CheckKind::Gross,
            scope: CheckScope::Gross,
            rule: Some(rule()),
            limit: Some(Limit::Fixed(Exact::from_integer(80_000))),
            observation: None,
            permit: None,
        }],
    }
}

struct Input {
    expanded: Expanded,
    selected: Selection,
    tickets: TicketSet,
    loads: LoadEvidenceSet,
    drivers: EvidenceSet,
}
impl Input {
    fn new(specs: &[(&str, &str, i64)], window_left: i64) -> Self {
        Self::with_pumps(specs, window_left, false)
    }
    fn with_pumps(specs: &[(&str, &str, i64)], window_left: i64, independent_pumps: bool) -> Self {
        let mut resources = BTreeMap::from([("P".into(), (Kind::Plant, 1)), ("S".into(), (Kind::Pump, 1))]);
        let mut routes = BTreeMap::new();
        let mut shifts = BTreeMap::<String, Shift>::new();
        let mut pours = Vec::<Pour<LoadRequest>>::new();
        let mut starts = BTreeMap::new();
        for &(name, truck, start) in specs {
            let LoadKey { pour, load } = key(name);
            let (pump, route) = if independent_pumps {
                (format!("pump-{pour}"), format!("road-{pour}"))
            } else {
                ("S".to_owned(), "road".to_owned())
            };
            resources.insert(truck.into(), (Kind::Truck, 1));
            resources.insert(pump.clone(), (Kind::Pump, 1));
            routes.insert(
                route.clone(),
                Route { plant: "P".into(), pump: pump.clone(), outbound: Span(2), inbound: Span(3) },
            );
            shifts
                .entry(truck.into())
                .or_insert_with(|| Shift { plant: "P".into(), end: T(100), turnaround: Span(1), starts: Vec::new() })
                .starts
                .push(T(start));
            let request = LoadRequest {
                id: load,
                volume_yd3: 8,
                batching: Span(2),
                unloading: Span(4),
                washout: Span(1),
                site_holds: vec![Span(0)],
                eligible: vec![Qualification { route, truck: truck.into(), max_yd3: 8 }],
            };
            if let Some(known) = pours.iter_mut().find(|known| known.id == pour) {
                known.loads.push(request);
            } else {
                pours.push(Pour { id: pour, pump, window: interval(0, 60), max_gap_us: None, loads: vec![request] });
            }
            starts.insert(key(name), T(start));
        }
        let route_segments = routes.keys().map(|route| (route.clone(), vec!["segment".into()])).collect();
        let expanded =
            expand(Instance { as_of: T(0), resources, commitments: Vec::new(), pours }, routes, shifts).unwrap();
        let selected: Selection = expanded
            .instance
            .pours
            .iter()
            .map(|pour| {
                Some(
                    pour.loads
                        .iter()
                        .map(|load| {
                            let key = LoadKey { pour: pour.id.clone(), load: load.id.clone() };
                            load.alternatives.iter().position(|trip| trip.batch == starts[&key]).unwrap()
                        })
                        .collect(),
                )
            })
            .collect();
        let mut mint = IdMint::new(843).unwrap();
        let term = DischargeTerm::new(
            TermSource::Purchaser,
            mint.mint::<RuleEdition>().unwrap(),
            interval(-HOUR, HOUR),
            ClockAnchor::FirstContact,
            Some(60),
            None,
        )
        .unwrap();
        let mut tickets = BTreeMap::new();
        let mut loads = BTreeMap::new();
        let mut assignments = BTreeMap::new();
        let mut every = Vec::new();
        for (p, pour) in expanded.instance.pours.iter().enumerate() {
            for (l, load) in pour.loads.iter().enumerate() {
                every.push((p, l, LoadKey { pour: pour.id.clone(), load: load.id.clone() }));
            }
        }
        for (p, l, key) in every {
            let choice = selected[p].as_ref().unwrap()[l];
            let trip = &expanded.instance.pours[p].loads[l].alternatives[choice];
            let route = &expanded.traces[p][l][choice].route;
            tickets.insert(
                key.clone(),
                Ticket {
                    term: term.clone(),
                    edition: "C94-21".into(),
                    assessment: Assessment::Start,
                    contact: Contact::FreshBatchStart,
                    readings: None,
                    release_forecast: None,
                },
            );
            loads.insert(
                key.clone(),
                LoadEvidence {
                    route: route.clone(),
                    volume_yd3: 8,
                    observed_at: trip.depart,
                    available_at: trip.depart,
                    valid_until: T(100),
                    audit: load_audit(&trip.truck, trip.depart),
                },
            );
            assignments.insert(
                key,
                Assignment {
                    driver: "driver".into(),
                    truck: trip.truck.clone(),
                    route: route.clone(),
                    max_air_miles: Some(Rational::from_integer(10)),
                    evidence: "assigned-driver-radius".into(),
                },
            );
        }
        Self {
            expanded,
            selected,
            tickets,
            loads: LoadEvidenceSet { route_segments, loads },
            drivers: EvidenceSet { drivers: vec![driver(window_left)], assignments },
        }
    }
    fn one(window_left: i64) -> Self {
        Self::new(&[("order", "A", 0)], window_left)
    }
    fn retime(&mut self, pour: &str, at: i64) {
        let evidence = self.loads.loads.get_mut(&key(pour)).unwrap();
        evidence.observed_at = T(at);
        evidence.available_at = T(at);
        evidence.audit.context.at_micros = at;
    }
    fn run(&self, scenario: &Scenario) -> Report {
        simulate_with_drivers(&self.expanded, &self.selected, scenario, &self.tickets, &self.loads, &self.drivers)
            .unwrap()
    }
}

fn causal(report: &Report) {
    let physical = &report.load_qualified.ticketed.physical;
    assert_eq!(physical.requested_yd3, physical.delivered_yd3 + physical.retained_yd3 + physical.unbatched_yd3);
    for check in &report.checks {
        let event = &physical.events[check.event_index];
        assert_eq!(event.at, check.at);
        assert_eq!(event.load.as_ref(), Some(&check.load));
        assert!(matches!(
            event.kind,
            EventKind::BatchStarted | EventKind::Departed | EventKind::ReturnStarted | EventKind::Held
        ));
        if !check.admitted {
            assert_eq!(event.kind, EventKind::Held);
        }
        if let Some(clock) = &check.clock {
            assert_eq!(clock.as_of, check.at);
            assert_eq!(*clock.coverage.end(), check.predicted_driving_end);
        }
    }
    for state in &report.drivers {
        assert_eq!(state.observed_clock.as_of, physical.stopped_at);
        assert_eq!(*state.observed_clock.coverage.end(), physical.stopped_at);
        assert!(state.observed_clock.segments.iter().all(|segment| *segment.interval.end() <= physical.stopped_at));
    }
}

#[test]
fn batching_delay_consumes_the_actual_window_without_reusing_planned_admission() {
    let mut input = Input::one(8);
    input.retime("order", 7);
    let mut scene = scenario();
    scene.delays.insert(key("order"), Delays { batching: Span(5), ..Delays::default() });
    let result = input.run(&scene);
    causal(&result);
    assert!(result.checks[0].admitted);
    let release = &result.checks[1];
    assert_eq!(release.stage, Stage::Release);
    assert_eq!(release.at, T(7));
    assert_eq!(release.predicted_driving_end, T(9));
    assert_eq!(release.refusal, Some(RefusalCode::HosLimit));
    assert!(release.audit.as_ref().unwrap().findings.iter().any(|f| f.kind == FindingKind::WindowLimit));
    assert!(result.load_qualified.checks[0].admitted);
    assert!(result.load_qualified.ticketed.checks[0].result.is_ok());
    let physical = &result.load_qualified.ticketed.physical;
    assert_eq!(physical.retained_yd3, 8);
    assert_eq!(physical.delivered_yd3, 0);
    assert_eq!(physical.loads[0].status, Status::Retained);
    assert_eq!(physical.loads[0].actual.depart, None);
    assert_eq!(physical.loads[0].actual.ready, None);
    assert_eq!(result.drivers[0].occupied_by, Some(key("order")));
}

#[test]
fn exact_driving_window_boundary_passes_and_one_tick_beyond_refuses_return() {
    let equal = Input::one(12).run(&scenario());
    causal(&equal);
    assert!(equal.checks.iter().all(|check| check.admitted));
    assert_eq!(equal.checks[2].stage, Stage::Return);
    assert_eq!(equal.checks[2].predicted_driving_end, T(12));
    assert_eq!(equal.load_qualified.ticketed.physical.loads[0].actual.ready, Some(T(13)));
    let late = Input::one(11).run(&scenario());
    causal(&late);
    assert_eq!(late.checks[2].refusal, Some(RefusalCode::HosLimit));
    let load = &late.load_qualified.ticketed.physical.loads[0];
    assert_eq!(load.status, Status::DriverHeld);
    assert_eq!(load.actual.back, None);
    assert_eq!(load.actual.ready, None);
    assert_eq!(late.load_qualified.ticketed.physical.delivered_yd3, 8);
}

#[test]
fn delayed_site_work_cannot_start_an_illegal_return_or_teleport_a_truck_home() {
    let input = Input::one(12);
    let mut scene = scenario();
    scene.delays.insert(key("order"), Delays { unloading: Span(5), ..Delays::default() });
    let result = input.run(&scene);
    causal(&result);
    assert!(result.checks[1].admitted);
    assert_eq!(result.checks[2].at, T(14));
    assert!(!result.checks[2].admitted);
    let physical = &result.load_qualified.ticketed.physical;
    assert_eq!(physical.delivered_yd3, 8);
    assert_eq!(physical.retained_yd3, 0);
    assert_eq!(physical.loads[0].actual.washed, Some(T(14)));
    assert!(
        !physical
            .events
            .iter()
            .any(|event| matches!(event.kind, EventKind::ReturnStarted | EventKind::Returned | EventKind::Ready))
    );
    assert_eq!(result.drivers[0].occupied_by, Some(key("order")));
}

#[test]
fn cancelled_loaded_material_stays_at_the_site_when_return_driving_is_refused() {
    let input = Input::one(6);
    let mut scene = scenario();
    scene.cancellations.push(Cancellation { pour: "order".into(), at: T(4) });
    let result = input.run(&scene);
    causal(&result);
    let physical = &result.load_qualified.ticketed.physical;
    assert_eq!(physical.loads[0].status, Status::DriverHeld);
    assert_eq!(physical.loads[0].actual.arrived, Some(T(4)));
    assert_eq!(physical.loads[0].actual.back, None);
    assert_eq!(physical.loads[0].actual.finish, None);
    assert_eq!(physical.retained_yd3, 8);
    assert_eq!(result.checks.last().unwrap().refusal, Some(RefusalCode::HosLimit));
    assert_eq!(result.checks.last().unwrap().stage, Stage::Return);
}

#[test]
fn one_driver_cannot_batch_two_trucks_and_is_reused_only_after_actual_ready() {
    let mut input = Input::new(&[("alpha", "A", 0), ("beta", "B", 4)], HOUR);
    input.retime("beta", 15);
    let result = input.run(&scenario());
    causal(&result);
    let physical = &result.load_qualified.ticketed.physical;
    assert_eq!(physical.loads[0].actual.ready, Some(T(13)));
    assert_eq!(physical.loads[1].actual.batch, Some(T(13)));
    assert_eq!(physical.loads[1].actual.depart, Some(T(15)));
    assert_eq!(physical.delivered_yd3, 16);
    assert_eq!(result.drivers[0].occupied_by, None);
}

/// One driver has both loads of a pour, on two trucks. Taking the second load first would strand the driver at the site,
/// waiting for a first load that nobody is left to drive (plan §44.15).
#[test]
fn a_shared_driver_takes_the_load_the_customer_needs_first_whatever_the_ids() {
    for (first, second) in [("order/a", "order/b"), ("order/b", "order/a")] {
        let mut input = Input::new(&[(first, "A", 0), (second, "B", 4)], HOUR);
        input.retime(first, 22);
        input.retime(second, 35);
        let mut assumptions = scenario();
        assumptions.outages.push(Outage { id: "stop".into(), resource: "P".into(), window: interval(0, 20) });
        let result = input.run(&assumptions);
        causal(&result);
        let physical = &result.load_qualified.ticketed.physical;
        let batch: BTreeMap<_, _> = physical.loads.iter().map(|load| (load.key.clone(), load.actual.batch)).collect();
        assert_eq!((batch[&key(first)], batch[&key(second)]), (Some(T(20)), Some(T(33))), "{first}, {second}");
        assert_eq!(physical.delivered_yd3, 16);
        assert_eq!(result.drivers[0].occupied_by, None);
    }
}

#[test]
fn retained_concrete_keeps_the_driver_busy_even_when_another_truck_is_free() {
    let mut input = Input::new(&[("alpha", "A", 0), ("beta", "B", 4)], HOUR);
    input.loads.loads.get_mut(&key("alpha")).unwrap().audit.constraints[0].limit =
        Some(Limit::Fixed(Exact::from_integer(1)));
    let result = input.run(&scenario());
    causal(&result);
    let physical = &result.load_qualified.ticketed.physical;
    assert_eq!(physical.retained_yd3, 8);
    assert_eq!(physical.unbatched_yd3, 8);
    assert_eq!(physical.loads[1].actual.batch, None);
    assert_eq!(result.drivers[0].occupied_by, Some(key("alpha")));
    assert!(result.checks.iter().all(|check| check.load == key("alpha")));
}

#[test]
fn missing_misbound_or_unknown_driver_evidence_prevents_batching() {
    for case in 0..3 {
        let mut input = Input::one(HOUR);
        match case {
            0 => {
                input.drivers.assignments.clear();
            }
            1 => input.drivers.assignments.get_mut(&key("order")).unwrap().truck = "wrong-truck".into(),
            _ => input.drivers.drivers[0].history.rule = None,
        }
        let result = input.run(&scenario());
        causal(&result);
        assert_eq!(result.checks.len(), 1);
        assert_eq!(result.checks[0].refusal, Some(RefusalCode::HosLimit));
        assert_eq!(result.load_qualified.ticketed.physical.loads[0].reason, Some(HoldReason::DriverRefused));
        assert_eq!(result.load_qualified.ticketed.physical.unbatched_yd3, 8);
        assert!(result.load_qualified.ticketed.checks.is_empty());
        assert!(result.load_qualified.checks.is_empty());
    }
}

#[test]
fn release_checks_do_not_see_future_realized_travel_delays_or_outages() {
    let input = Input::one(HOUR);
    let baseline = input.run(&scenario());
    let mut scene = scenario();
    scene.delays.insert(key("order"), Delays { outbound: Span(10), inbound: Span(7), ..Delays::default() });
    scene.outages.push(Outage { id: "future-stop".into(), resource: "A".into(), window: interval(5, 12) });
    let changed = input.run(&scene);
    causal(&changed);
    for index in 0..2 {
        assert_eq!(baseline.checks[index].clock, changed.checks[index].clock);
        assert_eq!(baseline.checks[index].audit, changed.checks[index].audit);
        assert_eq!(baseline.checks[index].predicted_driving_end, changed.checks[index].predicted_driving_end);
    }
    assert_ne!(
        baseline.load_qualified.ticketed.physical.loads[0].actual.arrived,
        changed.load_qualified.ticketed.physical.loads[0].actual.arrived
    );
}

#[test]
fn elapsed_truck_outage_is_on_duty_not_invented_driving_or_off_duty() {
    let input = Input::one(HOUR);
    let mut scene = scenario();
    scene.until = T(5);
    scene.outages.push(Outage { id: "stopped".into(), resource: "A".into(), window: interval(3, 7) });
    let result = input.run(&scene);
    causal(&result);
    let observed = &result.drivers[0].observed_clock;
    let driving: i64 = observed
        .segments
        .iter()
        .filter(|segment| segment.duty == Duty::Driving)
        .map(|segment| segment.interval.end().0 - segment.interval.start().0)
        .sum();
    assert_eq!(driving, 1);
    assert!(observed.segments.iter().any(|segment| segment.interval == interval(3, 5) && segment.duty == Duty::OnDuty));
    assert_eq!(result.load_qualified.ticketed.physical.loads[0].actual.arrived, None);
}

#[test]
fn future_short_haul_claims_cannot_waive_a_break_but_do_not_poison_ordinary_admission() {
    for prior_driving in [false, true] {
        let mut input = Input::one(6 * HOUR);
        let history = &mut input.drivers.drivers[0].history;
        if prior_driving {
            history.segments[1].duty = Duty::Driving;
        }
        history.short_haul.push(ShortHaul {
            duty_start: T(-8 * HOUR),
            returned_at: Some(T(4)),
            released_at: Some(T(4)),
            return_location: Some("plant".into()),
            records_evidence: Some("future-return-claim".into()),
        });
        let result = input.run(&scenario());
        causal(&result);
        assert_eq!(result.checks[0].ignored_short_haul_starts, vec![T(-8 * HOUR)]);
        assert!(result.checks[0].clock.as_ref().unwrap().short_haul.is_empty());
        assert_eq!(result.checks[0].admitted, !prior_driving);
        if prior_driving {
            assert!(
                result.checks[0]
                    .audit
                    .as_ref()
                    .unwrap()
                    .findings
                    .iter()
                    .any(|finding| finding.kind == FindingKind::BreakRequired)
            );
        }
    }
}

#[test]
fn all_event_prefixes_and_small_work_limits_keep_checks_and_custody_causal() {
    let input = Input::one(HOUR);
    let full = input.run(&scenario());
    let events = &full.load_qualified.ticketed.physical.events;
    for limit in 1..events.len() {
        let mut scene = scenario();
        scene.max_events = limit;
        let prefix = input.run(&scene);
        causal(&prefix);
        let physical = &prefix.load_qualified.ticketed.physical;
        assert_eq!(physical.stop, Stop::EventLimit);
        assert_eq!(physical.events, events[..physical.events.len()]);
        assert!(physical.events.len() <= limit);
    }
    for limit in [1, 40, 1000, full.load_qualified.ticketed.physical.work - 1] {
        let mut scene = scenario();
        scene.max_work = limit;
        let prefix = input.run(&scene);
        causal(&prefix);
        assert_eq!(prefix.load_qualified.ticketed.physical.stop, Stop::WorkLimit);
        assert!(prefix.load_qualified.ticketed.physical.work <= limit);
    }
}

#[test]
fn future_history_and_unregistered_driver_bindings_refuse_before_execution() {
    let mut input = Input::one(HOUR);
    input.drivers.drivers[0].history.coverage = interval(-48 * HOUR, 1);
    let error = simulate_with_drivers(
        &input.expanded,
        &input.selected,
        &scenario(),
        &input.tickets,
        &input.loads,
        &input.drivers,
    )
    .unwrap_err();
    assert_eq!(error.refusal_code(), RefusalCode::InfeasibleAction);
    let mut input = Input::one(HOUR);
    input.drivers.assignments.get_mut(&key("order")).unwrap().driver = "unregistered".into();
    let error = simulate_with_drivers(
        &input.expanded,
        &input.selected,
        &scenario(),
        &input.tickets,
        &input.loads,
        &input.drivers,
    )
    .unwrap_err();
    assert_eq!(error.refusal_code(), RefusalCode::InfeasibleAction);
}

#[test]
fn simultaneous_trucks_share_one_driver_even_when_plant_and_pump_have_spare_capacity() {
    let mut input = Input::with_pumps(&[("alpha", "A", 0), ("beta", "B", 0)], HOUR, true);
    input.expanded.instance.resources.get_mut("P").unwrap().1 = 2;
    input.retime("beta", 15);
    let shared = input.run(&scenario());
    causal(&shared);
    let physical = &shared.load_qualified.ticketed.physical;
    assert_eq!(physical.loads[0].actual.batch, Some(T(0)));
    assert_eq!(physical.loads[0].actual.ready, Some(T(13)));
    assert_eq!(physical.loads[1].actual.batch, Some(T(13)));
    assert_eq!(physical.delivered_yd3, 16);
    assert_eq!(shared.checks.iter().filter(|check| check.at == T(0)).count(), 1);

    // The same resources and simultaneous selected trips really can run concurrently when
    // a distinct supported driver is supplied; plant or pump capacity did not serialize them.
    let mut second_driver = input.drivers.drivers[0].clone();
    second_driver.history.driver = "other-driver".into();
    input.drivers.drivers.push(second_driver);
    input.drivers.assignments.get_mut(&key("beta")).unwrap().driver = "other-driver".into();
    input.retime("beta", 2);
    let independent = input.run(&scenario());
    causal(&independent);
    let physical = &independent.load_qualified.ticketed.physical;
    assert!(physical.loads.iter().all(|load| load.actual.batch == Some(T(0))));
    assert!(physical.loads.iter().all(|load| load.actual.ready == Some(T(13))));
    assert_eq!(physical.delivered_yd3, 16);
    assert!(independent.drivers.iter().all(|driver| driver.occupied_by.is_none()));
}

#[test]
fn refused_return_keeps_the_driver_with_the_stranded_truck_and_blocks_another_truck() {
    let input = Input::new(&[("alpha", "A", 0), ("beta", "B", 4)], 11);
    let result = input.run(&scenario());
    causal(&result);
    let physical = &result.load_qualified.ticketed.physical;
    let stranded = &physical.loads[0];
    assert_eq!(stranded.status, Status::DriverHeld);
    assert_eq!(stranded.actual.finish, Some(T(8)));
    assert_eq!(stranded.actual.washed, Some(T(9)));
    assert_eq!(stranded.actual.back, None);
    assert_eq!(stranded.actual.ready, None);
    assert_eq!(physical.loads[1].actual.batch, None);
    assert_eq!(physical.delivered_yd3, 8);
    assert_eq!(physical.unbatched_yd3, 8);
    assert_eq!(result.drivers[0].occupied_by, Some(key("alpha")));
    assert!(result.checks.iter().all(|check| check.load == key("alpha")));
    assert_eq!(result.checks.last().unwrap().stage, Stage::Return);
    assert!(!result.checks.last().unwrap().admitted);
    assert!(!physical.events.iter().any(|event| {
        event.load.as_ref() == Some(&key("alpha"))
            && matches!(event.kind, EventKind::ReturnStarted | EventKind::Returned | EventKind::Ready)
    }));
}
