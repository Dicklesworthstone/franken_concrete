//! Real ticket/load qualification stays binding through route regeneration and private replan history.

use fconc_core::conduct::{ClockAnchor, DischargeTerm, TermSource};
use fconc_core::dispatch::load_limits::{CandidateEvidence, Summary, candidate_key, qualify};
use fconc_core::dispatch::replan::{FrozenReason, HoldReason, Status, replan, resume, route_history};
use fconc_core::dispatch::routes::{
    Expanded, History, LoadRequest, Qualification, Route, Shift, expand, expand_with_history,
};
use fconc_core::dispatch::tickets::{Assessment, Contact, Material, Ticket, Turns};
use fconc_core::dispatch::{Instance, Kind, Pour, plan};
use fconc_core::ids::{IdMint, RuleEdition};
use fconc_core::load_limits::{
    AuditContext, AuditInput, CheckKind, CheckScope, Constraint, GrossObservation, Limit, Observation, PermitScope,
    RulePin,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::Result;
use fconc_core::units::exact::Rational;
use std::collections::{BTreeMap, BTreeSet};

fn q(value: i128) -> Rational {
    Rational::from_integer(value)
}

fn observed(value: i128) -> Observation {
    Observation { value: q(value), uncertainty: q(0), evidence: Some("supplied-sim-measurement".into()) }
}

fn pin() -> RulePin {
    RulePin {
        id: "sim-limit".into(),
        edition: "1".into(),
        source: "supplied-source".into(),
        precedence: vec!["supplied-table".into()],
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
            tare: Some(observed(28_000)),
            batches: vec![observed(30_000)],
            retained: Some(observed(0)),
            fuel_water: Some(observed(0)),
        },
        required_constraints: vec!["gross".into(), "drum".into(), "permit".into()],
        constraints: vec![
            Constraint {
                id: "gross".into(),
                kind: CheckKind::Gross,
                scope: CheckScope::Gross,
                rule: Some(pin()),
                limit: Some(Limit::Fixed(q(70_000))),
                observation: None,
                permit: None,
            },
            Constraint {
                id: "drum".into(),
                kind: CheckKind::Drum,
                scope: CheckScope::DrumVolume,
                rule: Some(pin()),
                limit: Some(Limit::Fixed(q(9))),
                observation: Some(observed(8)),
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
                    valid_until_micros: 10_000,
                }),
            },
        ],
    }
}

fn load(id: &str) -> LoadRequest {
    LoadRequest {
        id: id.into(),
        volume_yd3: 8,
        batching: Span(2),
        unloading: Span(3),
        washout: Span(1),
        site_holds: vec![Span(0)],
        eligible: vec![Qualification { route: "road".into(), truck: "truck".into(), max_yd3: 9 }],
    }
}

fn pour(id: &str, loads: &[&str]) -> Pour<LoadRequest> {
    Pour {
        id: id.into(),
        pump: "pump".into(),
        window: Interval::new(T(0), T(2000)).unwrap(),
        max_gap_us: None,
        loads: loads.iter().map(|id| load(id)).collect(),
    }
}

struct Scenario {
    input: Instance<LoadRequest>,
    routes: BTreeMap<String, Route>,
    shifts: BTreeMap<String, Shift>,
}

impl Scenario {
    fn expand(self, history: Option<&History>) -> Result<Expanded> {
        match history {
            Some(history) => expand_with_history(self.input, self.routes, self.shifts, history),
            None => expand(self.input, self.routes, self.shifts),
        }
    }
}

fn scenario(as_of: i64, starts: &[i64]) -> Scenario {
    Scenario {
        input: Instance {
            as_of: T(as_of),
            resources: BTreeMap::from([
                ("plant".into(), (Kind::Plant, 1)),
                ("truck".into(), (Kind::Truck, 1)),
                ("pump".into(), (Kind::Pump, 1)),
            ]),
            commitments: vec![],
            pours: vec![pour("order", &["load"])],
        },
        routes: BTreeMap::from([(
            "road".into(),
            Route { plant: "plant".into(), pump: "pump".into(), outbound: Span(4), inbound: Span(5) },
        )]),
        shifts: BTreeMap::from([(
            "truck".into(),
            Shift {
                plant: "plant".into(),
                end: T(10_000),
                turnaround: Span(3),
                starts: starts.iter().copied().map(T).collect(),
            },
        )]),
    }
}

struct Case {
    expanded: Expanded,
    tickets: BTreeMap<String, Ticket>,
    evidence: Vec<CandidateEvidence>,
}

impl Case {
    fn qualify(self) -> (Expanded, Summary) {
        qualify(
            self.expanded,
            self.tickets,
            BTreeMap::from([("road".into(), vec!["segment-a".into(), "segment-b".into()])]),
            self.evidence,
        )
        .unwrap()
    }
}

fn evidence(expanded: Expanded) -> Case {
    let mut tickets = BTreeMap::new();
    let mut entries = Vec::new();
    let mut mint = IdMint::new(19).unwrap();
    for (pour, traces) in expanded.instance.pours.iter().zip(&expanded.traces) {
        let mut materials = BTreeMap::new();
        for (load, traces) in pour.loads.iter().zip(traces) {
            let mut turns = BTreeMap::new();
            for (trip, trace) in load.alternatives.iter().zip(traces) {
                entries.push(CandidateEvidence {
                    key: candidate_key(&pour.id, &load.id, trip, trace),
                    volume_yd3: load.volume_yd3,
                    audit: audit(trip.depart),
                });
                turns.insert(
                    (trace.route.clone(), trip.truck.clone(), trip.batch, trace.added_hold),
                    Turns { departed: 20, stated_anchor: None, to_assessment: 80 },
                );
            }
            materials.insert(load.id.clone(), Material { contact: Contact::FreshBatchStart, turns });
        }
        let term = DischargeTerm::new(
            TermSource::Purchaser,
            mint.mint::<RuleEdition>().unwrap(),
            Interval::new(T(-1), T(10_000)).unwrap(),
            ClockAnchor::FirstContact,
            None,
            Some(100),
        )
        .unwrap();
        tickets.insert(
            pour.id.clone(),
            Ticket { term, edition: "C94-21".into(), assessment: Assessment::Start, materials },
        );
    }
    Case { expanded, tickets, evidence: entries }
}

fn overweight(entry: &mut CandidateEvidence) {
    entry.audit.gross.batches[0].value = q(45_000);
}

#[test]
fn original_history_token_requires_a_valid_complete_physical_selection() {
    let mut input = scenario(0, &[10]);
    input.input.pours.push(pour("competing", &["other"]));
    let (initial, _) = evidence(input.expand(None).unwrap()).qualify();
    let conflict = route_history(&initial.instance, &vec![Some(vec![0]), Some(vec![0])]).unwrap_err();
    assert_eq!(conflict.code, RefusalCode::InfeasibleAction);
    let unknown = route_history(&initial.instance, &vec![Some(vec![1]), None]).unwrap_err();
    assert_eq!(unknown.code, RefusalCode::InfeasibleAction);
    assert!(route_history(&initial.instance, &vec![Some(vec![0]), None]).is_ok());
}

#[test]
fn historical_regeneration_is_scoped_to_full_selected_identity_including_site_hold() {
    let mut input = scenario(0, &[10, 40]);
    input.input.pours[0].loads[0].site_holds = vec![Span(0), Span(2)];
    let (initial, _) = evidence(input.expand(None).unwrap()).qualify();
    let chosen = initial.instance.pours[0].loads[0].alternatives[1].clone();
    let history = route_history(&initial.instance, &vec![Some(vec![1])]).unwrap();
    let mut current = scenario(20, &[40, 10]);
    current.input.pours[0].loads[0].site_holds = vec![Span(2), Span(0)];
    current.input.pours.push(pour("unselected", &["load"]));
    let expanded = current.expand(Some(&history)).unwrap();
    assert_eq!(expanded.instance.as_of, T(20));
    assert_eq!((expanded.counts.generated, expanded.counts.past), (4, 2));
    let retained: Vec<_> =
        expanded.instance.pours[0].loads[0].alternatives.iter().filter(|trip| trip.batch < T(20)).collect();
    assert_eq!(retained, vec![&chosen]);
    assert!(expanded.instance.pours[1].loads[0].alternatives.iter().all(|trip| trip.batch >= T(20)));
    let ordinary = scenario(20, &[10]).expand(None).unwrap();
    assert_eq!((ordinary.counts.generated, ordinary.counts.past), (0, 1));
}

#[test]
fn history_rejects_time_reversal_and_skips_unauthorized_past_arithmetic() {
    let (initial, _) = evidence(scenario(0, &[10]).expand(None).unwrap()).qualify();
    let history = route_history(&initial.instance, &vec![Some(vec![0])]).unwrap();
    let error = scenario(-1, &[10]).expand(Some(&history)).err().unwrap();
    assert_eq!(error.code, RefusalCode::InfeasibleAction);
    let mut unselected = scenario(i64::MAX, &[i64::MAX - 1]);
    unselected.shifts.get_mut("truck").unwrap().end = T(i64::MAX);
    // This discarded historical start would overflow batch completion if evaluated.
    let expanded = unselected.expand(Some(&history)).unwrap();
    assert_eq!((expanded.counts.generated, expanded.counts.past), (0, 1));
}

#[test]
fn revised_overweight_tentative_load_reroutes_using_the_same_qualified_instance() {
    let (initial, initial_audit) = evidence(scenario(0, &[10, 40]).expand(None).unwrap()).qualify();
    let selected = vec![Some(vec![0])];
    let old = initial.instance.pours[0].loads[0].alternatives[0].clone();
    let history = route_history(&initial.instance, &selected).unwrap();
    let mut current = evidence(scenario(5, &[10, 40]).expand(Some(&history)).unwrap());
    overweight(&mut current.evidence[0]);
    let (current, audit) = current.qualify();
    assert_eq!(audit.for_trip("order", "load", &old.id).unwrap().load_refusal, Some(RefusalCode::LegalLoadExceeded));
    assert!(initial_audit.for_trip("order", "load", &old.id).unwrap().admitted);
    let report = replan(&initial.instance, &selected, &current.instance, T(5), &BTreeSet::new()).unwrap();
    assert_eq!(report.pours[0].status, Status::Scheduled);
    assert_eq!(report.pours[0].trips.as_ref().unwrap()[0].batch, T(40));
    assert!(report.frozen.is_empty());
    assert_eq!(report.changes[0].previous, old);
    assert_eq!(report.changes[0].replacement.as_ref().unwrap().batch, T(40));
}

#[test]
fn started_valid_trip_continues_then_completes_without_new_past_dispatch() {
    let (initial, _) = evidence(scenario(0, &[10]).expand(None).unwrap()).qualify();
    let selected = vec![Some(vec![0])];
    let old = initial.instance.pours[0].loads[0].alternatives[0].clone();
    let history = route_history(&initial.instance, &selected).unwrap();
    let (current, audit) = evidence(scenario(15, &[10]).expand(Some(&history)).unwrap()).qualify();
    assert_eq!((audit.admitted, current.instance.as_of), (1, T(15)));
    assert!(plan(&current.instance).unwrap().selection[0].is_none());
    let first = replan(&initial.instance, &selected, &current.instance, T(15), &BTreeSet::new()).unwrap();
    assert_eq!(first.pours[0].status, Status::Scheduled);
    assert_eq!(first.frozen[0].reason, FrozenReason::Started);
    assert_eq!(first.frozen[0].trip, old);
    let (completed, audit) = evidence(scenario(28, &[]).expand(Some(&first.route_history())).unwrap()).qualify();
    assert_eq!(audit.candidates.len(), 0);
    let last = resume(&first, &completed.instance, T(28), &BTreeSet::new()).unwrap();
    assert_eq!(last.pours[0].status, Status::Completed);
    assert_eq!(last.frozen[0].trip, old);
    assert_eq!((last.complete_pour_yd3, last.discharged_yd3), (8, 8));
}

#[test]
fn newly_invalid_started_load_holds_and_keeps_capacity_from_a_competing_order() {
    let (initial, _) = evidence(scenario(0, &[10]).expand(None).unwrap()).qualify();
    let selected = vec![Some(vec![0])];
    let old = initial.instance.pours[0].loads[0].alternatives[0].clone();
    let history = route_history(&initial.instance, &selected).unwrap();
    let mut input = scenario(15, &[10, 20]);
    input.input.pours.push(pour("competing", &["other"]));
    let mut current = evidence(input.expand(Some(&history)).unwrap());
    for entry in &mut current.evidence {
        if entry.key.pour == "order" {
            entry.audit.constraints.push(Constraint {
                id: "binding-tandem".into(),
                kind: CheckKind::Axle,
                scope: CheckScope::AxleGroup { first: 2, last: 3 },
                rule: Some(pin()),
                limit: Some(Limit::Fixed(q(34_000))),
                observation: Some(observed(35_000)),
                permit: None,
            });
        }
    }
    let (current, audit) = current.qualify();
    let check = audit.for_trip("order", "load", &old.id).unwrap();
    assert_eq!(check.load_refusal, Some(RefusalCode::LegalLoadExceeded));
    assert!(check.ticket_admitted);
    let report = replan(&initial.instance, &selected, &current.instance, T(15), &BTreeSet::new()).unwrap();
    assert_eq!(report.pours[0].status, Status::Held);
    assert_eq!(report.pours[0].holds[0].reason, HoldReason::FrozenAlternativeWithdrawn);
    assert_eq!(report.frozen[0].trip, old);
    assert_eq!(report.pours[1].status, Status::Waitlisted);
    assert_eq!(report.complete_pour_yd3, 0);
    assert!(!report.dispatch_withheld);
}

#[test]
fn current_permit_and_ticket_refusals_both_survive_a_frozen_withdrawal() {
    let (initial, _) = evidence(scenario(0, &[10]).expand(None).unwrap()).qualify();
    let selected = vec![Some(vec![0])];
    let old = initial.instance.pours[0].loads[0].alternatives[0].clone();
    let history = route_history(&initial.instance, &selected).unwrap();
    let mut current = evidence(scenario(15, &[10]).expand(Some(&history)).unwrap());
    current.evidence[0].audit.constraints[2].permit.as_mut().unwrap().valid_until_micros = 15;
    current
        .tickets
        .get_mut("order")
        .unwrap()
        .materials
        .get_mut("load")
        .unwrap()
        .turns
        .values_mut()
        .next()
        .unwrap()
        .to_assessment = 81;
    let (current, audit) = current.qualify();
    let row = audit.for_trip("order", "load", &old.id).unwrap();
    assert_eq!(row.load_refusal, Some(RefusalCode::LoadPermitInvalid));
    assert_eq!(row.ticket_refusal, Some(RefusalCode::LoadPastSpecAge));
    let report = replan(&initial.instance, &selected, &current.instance, T(15), &BTreeSet::new()).unwrap();
    assert_eq!(report.pours[0].status, Status::Held);
    assert_eq!(report.frozen[0].trip, old);
    assert_eq!(audit.tickets.withheld.len(), 1);
}

#[test]
fn regenerated_changed_timing_cannot_rewrite_frozen_trip_chronology() {
    let (initial, _) = evidence(scenario(0, &[10]).expand(None).unwrap()).qualify();
    let selected = vec![Some(vec![0])];
    let old = initial.instance.pours[0].loads[0].alternatives[0].clone();
    let history = route_history(&initial.instance, &selected).unwrap();
    let mut input = scenario(15, &[10]);
    input.routes.get_mut("road").unwrap().outbound = Span(5);
    let (current, audit) = evidence(input.expand(Some(&history)).unwrap()).qualify();
    assert_eq!(audit.admitted, 1);
    assert_eq!(current.instance.pours[0].loads[0].alternatives[0].id, old.id);
    assert_ne!(current.instance.pours[0].loads[0].alternatives[0], old);
    let report = replan(&initial.instance, &selected, &current.instance, T(15), &BTreeSet::new()).unwrap();
    assert_eq!(report.pours[0].status, Status::Held);
    assert_eq!(report.pours[0].holds[0].reason, HoldReason::FrozenAlternativeChanged);
    assert_eq!(report.frozen[0].trip, old);
}

#[test]
fn held_partial_pour_recovers_through_qualified_resume_without_losing_started_history() {
    let mut input = scenario(0, &[10, 40]);
    input.input.pours[0].loads = vec![load("first"), load("second")];
    let (initial, _) = evidence(input.expand(None).unwrap()).qualify();
    let selected = vec![Some(vec![0, 1])];
    let old = initial.instance.pours[0].loads[0].alternatives[0].clone();
    let history = route_history(&initial.instance, &selected).unwrap();
    let mut input = scenario(20, &[10, 40]);
    input.input.pours[0].loads = vec![load("first"), load("second")];
    let mut current = evidence(input.expand(Some(&history)).unwrap());
    current.evidence.retain(|entry| entry.key.load != "second");
    let (current, audit) = current.qualify();
    assert!(audit.candidates.iter().filter(|row| row.key.load == "second").all(|row| !row.admitted));
    let held = replan(&initial.instance, &selected, &current.instance, T(20), &BTreeSet::new()).unwrap();
    assert_eq!(held.pours[0].status, Status::Held);
    assert_eq!(held.discharged_yd3, 8);
    assert_eq!(held.frozen[0].trip, old);
    let mut input = scenario(21, &[10, 40]);
    input.input.pours[0].loads = vec![load("first"), load("second")];
    let (current, _) = evidence(input.expand(Some(&held.route_history())).unwrap()).qualify();
    let recovered = resume(&held, &current.instance, T(21), &BTreeSet::new()).unwrap();
    assert_eq!(recovered.pours[0].status, Status::Scheduled);
    assert_eq!(recovered.pours[0].trips.as_ref().unwrap()[0], old);
    assert_eq!(recovered.pours[0].trips.as_ref().unwrap()[1].batch, T(40));
    assert_eq!((recovered.complete_pour_yd3, recovered.discharged_yd3), (16, 8));
}

#[test]
fn withheld_future_start_never_becomes_confirmed_history_when_new_audits_pass() {
    let (initial, _) = evidence(scenario(0, &[10]).expand(None).unwrap()).qualify();
    let selected = vec![Some(vec![0])];
    let history = route_history(&initial.instance, &selected).unwrap();
    let mut current = evidence(scenario(5, &[10]).expand(Some(&history)).unwrap());
    overweight(&mut current.evidence[0]);
    let (current, _) = current.qualify();
    let held = replan(&initial.instance, &selected, &current.instance, T(11), &BTreeSet::new()).unwrap();
    assert_eq!(held.pours[0].status, Status::Held);
    assert_eq!(held.frozen[0].reason, FrozenReason::Imminent);
    let (current, audit) = evidence(scenario(15, &[10]).expand(Some(&held.route_history())).unwrap()).qualify();
    assert_eq!(audit.admitted, 1);
    let still_held = resume(&held, &current.instance, T(15), &BTreeSet::new()).unwrap();
    assert_eq!(still_held.pours[0].status, Status::Held);
    assert!(still_held.pours[0].holds.iter().any(|hold| hold.reason == HoldReason::FrozenStartUnconfirmed));
    assert_eq!(still_held.discharged_yd3, 0);
    let (later, _) = evidence(scenario(100, &[10]).expand(Some(&still_held.route_history())).unwrap()).qualify();
    let expired = resume(&still_held, &later.instance, T(100), &BTreeSet::new()).unwrap();
    assert_eq!(expired.pours[0].status, Status::Held);
    assert_eq!((expired.complete_pour_yd3, expired.discharged_yd3), (0, 0));
}

#[test]
fn public_report_edits_cannot_grant_past_candidate_identities_or_rewind_history_clock() {
    let (initial, _) = evidence(scenario(0, &[10, 20]).expand(None).unwrap()).qualify();
    let selected = vec![Some(vec![0])];
    let chosen = initial.instance.pours[0].loads[0].alternatives[0].clone();
    let forged = initial.instance.pours[0].loads[0].alternatives[1].clone();
    let history = route_history(&initial.instance, &selected).unwrap();
    let (current, _) = evidence(scenario(15, &[10, 20]).expand(Some(&history)).unwrap()).qualify();
    let mut report = replan(&initial.instance, &selected, &current.instance, T(15), &BTreeSet::new()).unwrap();
    report.as_of = T(-1);
    report.frozen[0].trip = forged.clone();
    report.pours[0].trips = Some(vec![forged]);
    let history = report.route_history();
    let expanded = scenario(25, &[20, 10]).expand(Some(&history)).unwrap();
    assert_eq!((expanded.counts.generated, expanded.counts.past), (1, 1));
    assert_eq!(expanded.instance.pours[0].loads[0].alternatives, vec![chosen]);
    assert_eq!(scenario(14, &[10]).expand(Some(&history)).err().unwrap().code, RefusalCode::InfeasibleAction);
}

#[test]
fn history_exception_never_overrides_current_payload_shift_site_or_route_support() {
    let (initial, _) = evidence(scenario(0, &[10]).expand(None).unwrap()).qualify();
    let history = route_history(&initial.instance, &vec![Some(vec![0])]).unwrap();
    for condition in 0..4 {
        let mut input = scenario(15, &[10]);
        match condition {
            0 => input.input.pours[0].loads[0].eligible[0].max_yd3 = 7,
            1 => input.shifts.get_mut("truck").unwrap().end = T(27),
            2 => input.input.pours[0].window = Interval::new(T(0), T(18)).unwrap(),
            3 => input.input.pours[0].loads[0].eligible.clear(),
            _ => unreachable!(),
        }
        let expanded = input.expand(Some(&history)).unwrap();
        assert!(expanded.instance.pours[0].loads[0].alternatives.is_empty());
    }
}
