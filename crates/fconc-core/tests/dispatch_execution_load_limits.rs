//! Actual measured-load admission, nominal forecasts, custody and committed event prefixes.
use fconc_core::conduct::{ClockAnchor, DischargeTerm, TermSource};
use fconc_core::dispatch::routes::{Expanded, LoadRequest, Qualification, Route, Shift, expand};
use fconc_core::dispatch::simulation::load_limits::{Evidence, EvidenceSet, Report};
use fconc_core::dispatch::simulation::tickets::{Ticket, TicketSet};
use fconc_core::dispatch::simulation::{
    Cancellation, Delays, EventKind, HoldReason, LoadKey, MAX_EVENTS, MAX_WORK, Scenario, Status,
    simulate_with_load_limits,
};
use fconc_core::dispatch::tickets::{Assessment, Contact};
use fconc_core::dispatch::{Instance, Kind, Pour, Selection};
use fconc_core::ids::{IdMint, RuleEdition};
use fconc_core::load_limits::{
    AuditContext, AuditInput, BridgeRounding, BridgeRule, CheckKind, CheckScope, Constraint, GrossObservation, Limit,
    Observation, PermitScope, RulePin, SpacingConvention, TieRule,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::exact::Rational;
use std::collections::BTreeMap;
const MINUTE: i64 = 60_000_000;
fn key(pour: &str, load: &str) -> LoadKey {
    LoadKey { pour: pour.into(), load: load.into() }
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

fn fixture(specs: &[(&str, &str, &str, i64, i64)]) -> (Expanded, Selection) {
    let mut resources = BTreeMap::from([("P".into(), (Kind::Plant, 1)), ("S".into(), (Kind::Pump, 1))]);
    let mut shifts = BTreeMap::<String, Shift>::new();
    let mut pours = Vec::<Pour<LoadRequest>>::new();
    let mut starts = BTreeMap::new();
    for &(pour, load, truck, start, hold) in specs {
        resources.insert(truck.into(), (Kind::Truck, 1));
        let shift = shifts.entry(truck.into()).or_insert_with(|| Shift {
            plant: "P".into(),
            end: T(100),
            turnaround: Span(1),
            starts: Vec::new(),
        });
        if !shift.starts.contains(&T(start)) {
            shift.starts.push(T(start));
        }
        let position = pours.iter().position(|p| p.id == pour).unwrap_or_else(|| {
            pours.push(Pour {
                id: pour.into(),
                pump: "S".into(),
                window: Interval::new(T(0), T(60)).unwrap(),
                max_gap_us: None,
                loads: Vec::new(),
            });
            pours.len() - 1
        });
        pours[position].loads.push(LoadRequest {
            id: load.into(),
            volume_yd3: 8,
            batching: Span(2),
            unloading: Span(4),
            washout: Span(1),
            site_holds: vec![Span(hold)],
            eligible: vec![Qualification { route: "road".into(), truck: truck.into(), max_yd3: 10 }],
        });
        starts.insert(key(pour, load), T(start));
    }
    let input = Instance { as_of: T(0), resources, commitments: Vec::new(), pours };
    let routes = BTreeMap::from([(
        "road".into(),
        Route { plant: "P".into(), pump: "S".into(), outbound: Span(2), inbound: Span(3) },
    )]);
    let expanded = expand(input, routes, shifts).unwrap();
    let selected = expanded
        .instance
        .pours
        .iter()
        .map(|pour| {
            Some(
                pour.loads
                    .iter()
                    .map(|load| {
                        load.alternatives
                            .iter()
                            .position(|trip| trip.batch == starts[&key(&pour.id, &load.id)])
                            .unwrap()
                    })
                    .collect(),
            )
        })
        .collect();
    (expanded, selected)
}

fn term(anchor: ClockAnchor, minutes: Option<u16>, revolutions: Option<u16>) -> DischargeTerm {
    let mut mint = IdMint::new(91).unwrap();
    DischargeTerm::new(
        TermSource::Purchaser,
        mint.mint::<RuleEdition>().unwrap(),
        Interval::new(T(-2 * MINUTE), T(10 * MINUTE)).unwrap(),
        anchor,
        minutes,
        revolutions,
    )
    .unwrap()
}

fn tickets(expanded: &Expanded) -> TicketSet {
    expanded
        .instance
        .pours
        .iter()
        .flat_map(|pour| {
            pour.loads.iter().map(|load| {
                (
                    key(&pour.id, &load.id),
                    Ticket {
                        term: term(ClockAnchor::FirstContact, Some(1), None),
                        edition: "C94-26d".into(),
                        assessment: Assessment::Start,
                        contact: Contact::FreshBatchStart,
                        readings: None,
                        release_forecast: None,
                    },
                )
            })
        })
        .collect()
}

fn q(value: i128) -> Rational {
    Rational::from_integer(value)
}

fn observation(value: i128, uncertainty: i128) -> Observation {
    Observation { value: q(value), uncertainty: q(uncertainty), evidence: Some("supplied-sim-reading".into()) }
}

fn pin() -> RulePin {
    RulePin {
        id: "supplied-rule".into(),
        edition: "sim-1".into(),
        source: "supplied-source".into(),
        precedence: vec!["supplied-statute".into(), "supplied-table".into()],
    }
}

fn audit(at: T) -> AuditInput {
    let segments = vec!["segment-a".into(), "segment-b".into()];
    AuditInput {
        context: AuditContext {
            vehicle: "truck".into(),
            route_segments: segments.clone(),
            at_micros: at.0,
            axle_count: Some(4),
            route_rule: Some(pin()),
        },
        gross: GrossObservation {
            tare: Some(observation(28_000, 0)),
            batches: vec![observation(30_000, 50)],
            retained: Some(observation(0, 0)),
            fuel_water: Some(observation(0, 0)),
        },
        required_constraints: vec!["bridge".into(), "drum".into(), "permit".into()],
        constraints: vec![
            Constraint {
                id: "bridge".into(),
                kind: CheckKind::Bridge,
                scope: CheckScope::Gross,
                rule: Some(pin()),
                limit: Some(Limit::Bridge(BridgeRule {
                    spacing_ft: observation(25, 0),
                    rounding: Some(BridgeRounding { tie: TieRule::HalfUp, table_edition: "sim-table".into() }),
                    spacing_convention: Some(SpacingConvention::MeasuredInterval),
                })),
                observation: None,
                permit: None,
            },
            Constraint {
                id: "drum".into(),
                kind: CheckKind::Drum,
                scope: CheckScope::DrumVolume,
                rule: Some(pin()),
                limit: Some(Limit::Fixed(q(9))),
                observation: Some(observation(8, 0)),
                permit: None,
            },
            Constraint {
                id: "permit".into(),
                kind: CheckKind::Permit,
                scope: CheckScope::Gross,
                rule: Some(pin()),
                limit: Some(Limit::Fixed(q(70_000))),
                observation: None,
                permit: Some(PermitScope {
                    evidence: Some("supplied-permit".into()),
                    vehicle: "truck".into(),
                    route_segments: segments,
                    valid_from_micros: 0,
                    valid_until_micros: 1000,
                }),
            },
        ],
    }
}

fn evidence(expanded: &Expanded, selected: &Selection) -> EvidenceSet {
    let mut loads = BTreeMap::new();
    for (p, pour) in expanded.instance.pours.iter().enumerate() {
        for (l, load) in pour.loads.iter().enumerate() {
            let trip = &load.alternatives[selected[p].as_ref().unwrap()[l]];
            let mut input = audit(trip.depart);
            input.context.vehicle = trip.truck.clone();
            input.constraints[2].permit.as_mut().unwrap().vehicle = trip.truck.clone();
            loads.insert(
                key(&pour.id, &load.id),
                Evidence {
                    route: "road".into(),
                    volume_yd3: 8,
                    observed_at: trip.depart,
                    available_at: trip.depart,
                    valid_until: T(100),
                    audit: input,
                },
            );
        }
    }
    EvidenceSet {
        route_segments: BTreeMap::from([("road".into(), vec!["segment-a".into(), "segment-b".into()])]),
        loads,
    }
}
fn one() -> (Expanded, Selection, TicketSet, EvidenceSet) {
    let (expanded, selected) = fixture(&[("order", "load", "A", 0, 0)]);
    let terms = tickets(&expanded);
    let supplied = evidence(&expanded, &selected);
    (expanded, selected, terms, supplied)
}
fn entry(evidence: &mut EvidenceSet) -> &mut Evidence {
    evidence.loads.get_mut(&key("order", "load")).unwrap()
}
fn causal(report: &Report) {
    let physical = &report.ticketed.physical;
    assert_eq!(physical.requested_yd3, physical.delivered_yd3 + physical.retained_yd3 + physical.unbatched_yd3);
    for check in &report.checks {
        let event = &physical.events[check.event_index];
        assert_eq!(event.load.as_ref(), Some(&check.load));
        assert_eq!(event.at, check.at);
        assert!(matches!(event.kind, EventKind::Departed | EventKind::Held));
        if !check.admitted {
            assert_eq!(event.kind, EventKind::Held);
        }
    }
}
#[test]
fn permit_equality_covers_nominal_journey_and_preserves_actual_clocks() {
    let (expanded, selected, terms, mut supplied) = one();
    entry(&mut supplied).audit.constraints[2].permit.as_mut().unwrap().valid_until_micros = 4;
    let report = simulate_with_load_limits(&expanded, &selected, &scenario(), &terms, &supplied).unwrap();
    causal(&report);
    assert_eq!(report.ticketed.physical.delivered_yd3, 8);
    assert_eq!(report.checks.len(), 1);
    assert!(report.checks[0].admitted);
    assert_eq!(report.checks[0].at, T(2));
    assert_eq!(report.checks[0].predicted_arrival, T(4));
}
#[test]
fn actual_batch_delay_expires_journey_permit_and_retains_material() {
    let (expanded, selected, terms, mut supplied) = one();
    let row = entry(&mut supplied);
    row.audit.context.at_micros = 3;
    row.observed_at = T(3);
    row.available_at = T(3);
    row.audit.constraints[2].permit.as_mut().unwrap().valid_until_micros = 4;
    let mut assumptions = scenario();
    assumptions.delays.insert(key("order", "load"), Delays { batching: Span(1), ..Delays::default() });
    let report = simulate_with_load_limits(&expanded, &selected, &assumptions, &terms, &supplied).unwrap();
    causal(&report);
    assert_eq!(report.checks[0].refusal, Some(RefusalCode::LoadPermitInvalid));
    assert!(report.checks[0].audit.as_ref().unwrap().admissible, "point audit passes but journey fails");
    assert!(report.ticketed.checks[0].result.is_ok(), "ticket and load checks remain independent");
    assert_eq!(report.ticketed.physical.loads[0].status, Status::Retained);
    assert_eq!(report.ticketed.physical.loads[0].actual.depart, None);
    assert_eq!(report.ticketed.physical.retained_yd3, 8);
    assert_eq!(report.ticketed.physical.delivered_yd3, 0);
}
#[test]
fn audit_context_is_never_rewritten_to_match_delayed_release() {
    let (expanded, selected, terms, supplied) = one();
    let mut assumptions = scenario();
    assumptions.delays.insert(key("order", "load"), Delays { batching: Span(1), ..Delays::default() });
    let report = simulate_with_load_limits(&expanded, &selected, &assumptions, &terms, &supplied).unwrap();
    assert_eq!(report.checks[0].refusal, Some(RefusalCode::LegalLoadExceeded));
    assert!(report.checks[0].findings.iter().any(|f| f.code == "evidence_departure_mismatch"));
    assert_eq!(supplied.loads[&key("order", "load")].audit.context.at_micros, 2);
    assert_eq!(report.ticketed.physical.loads[0].actual.ready, None);
}
#[test]
fn future_realized_travel_delay_never_changes_release_admission() {
    let (expanded, selected, terms, mut supplied) = one();
    entry(&mut supplied).audit.constraints[2].permit.as_mut().unwrap().valid_until_micros = 4;
    let base = simulate_with_load_limits(&expanded, &selected, &scenario(), &terms, &supplied).unwrap();
    let mut assumptions = scenario();
    assumptions.delays.insert(key("order", "load"), Delays { outbound: Span(20), ..Delays::default() });
    let delayed = simulate_with_load_limits(&expanded, &selected, &assumptions, &terms, &supplied).unwrap();
    assert_eq!(base.checks[0].admitted, delayed.checks[0].admitted);
    assert_eq!(base.checks[0].predicted_arrival, delayed.checks[0].predicted_arrival);
    assert_eq!(delayed.ticketed.physical.loads[0].actual.arrived, Some(T(24)));
}
#[test]
fn missing_unavailable_expired_and_misbound_observations_fail_closed() {
    let (expanded, selected, terms, original) = one();
    for variant in 0..8 {
        let mut supplied = original.clone();
        match variant {
            0 => {
                supplied.loads.clear();
            }
            1 => {
                entry(&mut supplied).available_at = T(3);
            }
            2 => {
                entry(&mut supplied).valid_until = T(2);
            }
            3 => {
                entry(&mut supplied).observed_at = T(1);
            }
            4 => {
                entry(&mut supplied).audit.context.vehicle = "another-truck".into();
            }
            5 => {
                entry(&mut supplied).route = "another-route".into();
            }
            6 => {
                entry(&mut supplied).volume_yd3 = 7;
            }
            7 => {
                entry(&mut supplied).audit.context.route_segments.reverse();
            }
            _ => unreachable!(),
        }
        let report = simulate_with_load_limits(&expanded, &selected, &scenario(), &terms, &supplied).unwrap();
        causal(&report);
        assert!(!report.checks[0].admitted, "variant {variant}");
        assert_eq!(report.ticketed.physical.delivered_yd3, 0);
        assert_eq!(report.ticketed.physical.retained_yd3, 8);
    }
}
#[test]
fn measured_uncertainty_and_axle_subgroup_are_independent_constraints() {
    let (expanded, selected, terms, original) = one();
    for axle in [false, true] {
        let mut supplied = original.clone();
        let input = &mut entry(&mut supplied).audit;
        if axle {
            input.required_constraints.push("tandem".into());
            input.constraints.push(Constraint {
                id: "tandem".into(),
                kind: CheckKind::Axle,
                scope: CheckScope::AxleGroup { first: 2, last: 3 },
                rule: Some(pin()),
                limit: Some(Limit::Fixed(q(34_000))),
                observation: Some(observation(34_001, 0)),
                permit: None,
            });
        } else {
            input.gross.batches[0] = observation(30_600, 50);
        }
        let report = simulate_with_load_limits(&expanded, &selected, &scenario(), &terms, &supplied).unwrap();
        assert_eq!(report.checks[0].refusal, Some(RefusalCode::LegalLoadExceeded));
        assert!(!report.checks[0].audit.as_ref().unwrap().admissible);
        assert_eq!(report.ticketed.physical.delivered_yd3, 0);
    }
}
#[test]
fn held_truck_never_becomes_available_to_another_selected_load() {
    let (expanded, selected) = fixture(&[("first", "load", "A", 0, 0), ("next", "load", "A", 13, 0)]);
    let terms = tickets(&expanded);
    let mut supplied = evidence(&expanded, &selected);
    supplied.loads.get_mut(&key("first", "load")).unwrap().valid_until = T(2);
    let report = simulate_with_load_limits(&expanded, &selected, &scenario(), &terms, &supplied).unwrap();
    causal(&report);
    assert_eq!(report.ticketed.physical.retained_yd3, 8);
    assert_eq!(report.ticketed.physical.unbatched_yd3, 8);
    assert_eq!(report.ticketed.physical.loads[1].actual.batch, None);
    assert_eq!(report.checks.len(), 1);
}
#[test]
fn same_tick_cancellation_and_budget_prefixes_never_create_uncommitted_checks() {
    let (expanded, selected, terms, supplied) = one();
    let mut assumptions = scenario();
    assumptions.cancellations.push(Cancellation { pour: "order".into(), at: T(2) });
    let cancelled = simulate_with_load_limits(&expanded, &selected, &assumptions, &terms, &supplied).unwrap();
    assert!(cancelled.checks.is_empty());
    assert!(cancelled.ticketed.checks.is_empty());
    for events in 1..=12 {
        let mut assumptions = scenario();
        assumptions.max_events = events;
        let report = simulate_with_load_limits(&expanded, &selected, &assumptions, &terms, &supplied).unwrap();
        causal(&report);
    }
    for work in (1..=250).step_by(7) {
        let mut assumptions = scenario();
        assumptions.max_work = work;
        let report = simulate_with_load_limits(&expanded, &selected, &assumptions, &terms, &supplied).unwrap();
        causal(&report);
    }
}
#[test]
fn a_refused_predecessor_cannot_discharge_a_later_load_in_the_same_pour() {
    let (expanded, selected) = fixture(&[("order", "first", "A", 0, 0), ("order", "second", "B", 6, 0)]);
    let terms = tickets(&expanded);
    let mut supplied = evidence(&expanded, &selected);
    supplied.loads.get_mut(&key("order", "first")).unwrap().valid_until = T(2);
    let report = simulate_with_load_limits(&expanded, &selected, &scenario(), &terms, &supplied).unwrap();
    causal(&report);
    let later = report.ticketed.physical.loads.iter().find(|l| l.key.load == "second").unwrap();
    assert_eq!(later.reason, Some(HoldReason::PredecessorUndelivered));
    assert_eq!(later.actual.batch, None);
}
