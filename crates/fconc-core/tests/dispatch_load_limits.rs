//! Measured-load and ticket composition preserves whole-pour planning and original candidate evidence.

use fconc_core::conduct::{ClockAnchor, DischargeTerm, TermSource};
use fconc_core::dispatch::load_limits::{CandidateEvidence, MAX_TOTAL_CONSTRAINTS, candidate_key, qualify};
use fconc_core::dispatch::routes::{Expanded, LoadRequest, Qualification, Route, Shift, expand};
use fconc_core::dispatch::tickets::{Assessment, Contact, Material, Ticket, Turns};
use fconc_core::dispatch::{Commitment, Instance, Kind, Pour, plan};
use fconc_core::ids::{IdMint, RuleEdition};
use fconc_core::load_limits::{
    AuditContext, AuditInput, BridgeRounding, BridgeRule, CheckKind, CheckScope, Constraint, GrossObservation, Limit,
    Observation, PermitScope, RulePin, SpacingConvention, TieRule, Verdict,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::exact::Rational;
use std::collections::BTreeMap;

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

struct Case {
    expanded: Expanded,
    tickets: BTreeMap<String, Ticket>,
    segments: BTreeMap<String, Vec<String>>,
    evidence: Vec<CandidateEvidence>,
}

fn setup(loads: &[&str], starts: &[i64], outbound: i64) -> Case {
    let input = Instance {
        as_of: T(0),
        resources: BTreeMap::from([
            ("plant".into(), (Kind::Plant, 1)),
            ("truck".into(), (Kind::Truck, 1)),
            ("pump".into(), (Kind::Pump, 1)),
        ]),
        commitments: vec![],
        pours: vec![Pour {
            id: "order".into(),
            pump: "pump".into(),
            window: Interval::new(T(10), T(400)).unwrap(),
            max_gap_us: None,
            loads: loads
                .iter()
                .map(|id| LoadRequest {
                    id: (*id).into(),
                    volume_yd3: 8,
                    batching: Span(2),
                    unloading: Span(3),
                    washout: Span(1),
                    site_holds: vec![Span(0)],
                    eligible: vec![Qualification { route: "road".into(), truck: "truck".into(), max_yd3: 9 }],
                })
                .collect(),
        }],
    };
    let routes = BTreeMap::from([(
        "road".into(),
        Route { plant: "plant".into(), pump: "pump".into(), outbound: Span(outbound), inbound: Span(5) },
    )]);
    let shifts = BTreeMap::from([(
        "truck".into(),
        Shift {
            plant: "plant".into(),
            end: T(1000),
            turnaround: Span(3),
            starts: starts.iter().copied().map(T).collect(),
        },
    )]);
    let expanded = expand(input, routes, shifts).unwrap();
    let mut evidence = Vec::new();
    let mut materials = BTreeMap::new();
    for (load, traces) in expanded.instance.pours[0].loads.iter().zip(&expanded.traces[0]) {
        let mut turns = BTreeMap::new();
        for (trip, trace) in load.alternatives.iter().zip(traces) {
            evidence.push(CandidateEvidence {
                key: candidate_key("order", &load.id, trip, trace),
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
    let mut mint = IdMint::new(1).unwrap();
    let term = DischargeTerm::new(
        TermSource::Purchaser,
        mint.mint::<RuleEdition>().unwrap(),
        Interval::new(T(-1), T(2000)).unwrap(),
        ClockAnchor::FirstContact,
        None,
        Some(100),
    )
    .unwrap();
    Case {
        expanded,
        tickets: BTreeMap::from([(
            "order".into(),
            Ticket { term, edition: "C94-21".into(), assessment: Assessment::Start, materials },
        )]),
        segments: BTreeMap::from([("road".into(), vec!["segment-a".into(), "segment-b".into()])]),
        evidence,
    }
}

fn permit(entry: &mut CandidateEvidence) -> &mut PermitScope {
    entry.audit.constraints[2].permit.as_mut().unwrap()
}

#[test]
fn earlier_overweight_candidate_is_removed_without_orphaning_its_turn_forecast() {
    let mut case = setup(&["load"], &[0, 20], 4);
    let early_id = case.expanded.instance.pours[0].loads[0].alternatives[0].id.clone();
    let later_id = case.expanded.instance.pours[0].loads[0].alternatives[1].id.clone();
    case.evidence[0].audit.gross.batches[0].value = q(30_600);
    let (qualified, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    assert_eq!(
        (summary.candidates.len(), summary.load_admitted, summary.tickets.admitted, summary.admitted),
        (2, 1, 2, 1)
    );
    assert_eq!(
        summary.for_trip("order", "load", &early_id).unwrap().load_refusal,
        Some(RefusalCode::LegalLoadExceeded)
    );
    let surviving = &qualified.instance.pours[0].loads[0].alternatives[0];
    assert_eq!(surviving.id, later_id);
    assert_eq!(surviving.batch, T(20));
    let evidence = summary.for_trip("order", "load", &surviving.id).unwrap();
    assert_eq!(evidence.key.batch, T(20));
    assert!(evidence.admitted);
    assert!(qualified.traces[0][0][0].ticket.is_some());
    let plan = plan(&qualified.instance).unwrap();
    assert_eq!((plan.volume_yd3, plan.repair.volume_yd3, plan.optimum.unwrap().volume_yd3), (8, 8, 8));
}

#[test]
fn one_unqualified_required_load_waitlists_the_whole_pour_in_every_search() {
    let mut case = setup(&["first", "second"], &[0, 30], 4);
    assert_eq!(plan(&case.expanded.instance).unwrap().volume_yd3, 16);
    case.evidence.retain(|entry| entry.key.load == "first");
    let (qualified, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    assert_eq!((summary.candidates.len(), summary.load_admitted, summary.load_withheld), (4, 2, 2));
    assert!(
        summary
            .candidates
            .iter()
            .filter(|c| c.key.load == "second")
            .all(|c| c.refusal == Some(RefusalCode::LegalLoadExceeded))
    );
    assert!(qualified.instance.pours[0].loads[1].alternatives.is_empty());
    let plan = plan(&qualified.instance).unwrap();
    assert!(plan.selection[0].is_none());
    assert_eq!((plan.volume_yd3, plan.repair.volume_yd3, plan.optimum.unwrap().volume_yd3), (0, 0, 0));
}

#[test]
fn lower_tandem_limit_binds_even_when_the_outer_bridge_passes() {
    let mut case = setup(&["load"], &[0], 4);
    case.evidence[0].audit.constraints.push(Constraint {
        id: "tandem".into(),
        kind: CheckKind::Axle,
        scope: CheckScope::AxleGroup { first: 2, last: 3 },
        rule: Some(pin()),
        limit: Some(Limit::Fixed(q(34_000))),
        observation: Some(observation(35_000, 50)),
        permit: None,
    });
    let (qualified, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    let report = summary.candidates[0].audit.as_ref().unwrap();
    assert_eq!(report.constraints[0].verdict, Verdict::Compliant);
    assert_eq!(report.constraints[3].verdict, Verdict::NonCompliant);
    assert_eq!(summary.candidates[0].load_refusal, Some(RefusalCode::LegalLoadExceeded));
    assert!(qualified.instance.pours[0].loads[0].alternatives.is_empty());
}

#[test]
fn supplied_volume_vehicle_route_time_and_drum_bindings_are_not_rewritten() {
    for (case_number, code) in [
        "evidence_volume_mismatch",
        "evidence_vehicle_mismatch",
        "evidence_route_mismatch",
        "evidence_departure_mismatch",
        "drum_volume_mismatch",
    ]
    .into_iter()
    .enumerate()
    {
        let mut case = setup(&["load"], &[0, 20], 4);
        let entry = &mut case.evidence[0];
        match case_number {
            0 => entry.volume_yd3 = 7,
            1 => {
                entry.audit.context.vehicle = "other-truck".into();
                permit(entry).vehicle = "other-truck".into();
            }
            2 => entry.audit.context.route_segments.reverse(),
            3 => entry.audit.context.at_micros += 1,
            _ => entry.audit.constraints[1].observation.as_mut().unwrap().value = q(9),
        }
        let original = entry.audit.clone();
        let (qualified, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
        let failed = &summary.candidates[0];
        // The standalone report still describes the caller's unmodified, independently valid audit.
        assert!(failed.audit.as_ref().unwrap().admissible);
        assert!(failed.findings.iter().any(|f| f.code == code));
        assert!(!failed.load_admitted);
        assert_eq!(qualified.instance.pours[0].loads[0].alternatives.len(), 1);
        assert_eq!(qualified.instance.pours[0].loads[0].alternatives[0].batch, T(20));
        assert!(fconc_core::load_limits::audit(&original).unwrap().admissible);
    }
}

#[test]
fn missing_route_mapping_and_unknown_configuration_withhold_candidates() {
    let mut case = setup(&["load"], &[0], 4);
    case.segments.clear();
    let (_, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    assert!(summary.candidates[0].audit.as_ref().unwrap().admissible);
    assert!(summary.candidates[0].findings.iter().any(|f| f.code == "missing_route_segments"));
    assert_eq!(summary.candidates[0].refusal, Some(RefusalCode::LegalLoadExceeded));
    let mut case = setup(&["load"], &[0], 4);
    case.evidence[0].audit.context.axle_count = None;
    let (_, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    assert_eq!(summary.candidates[0].audit.as_ref().unwrap().verdict, Verdict::Indeterminate);
    assert_eq!(summary.candidates[0].load_refusal, Some(RefusalCode::LegalLoadExceeded));
}

#[test]
fn permits_cover_the_loaded_journey_and_expiry_exactly_at_arrival_passes() {
    let mut case = setup(&["load"], &[0], 4);
    let arrival = case.expanded.traces[0][0][0].arrived.0;
    let departure = case.expanded.instance.pours[0].loads[0].alternatives[0].depart.0;
    permit(&mut case.evidence[0]).valid_from_micros = departure;
    permit(&mut case.evidence[0]).valid_until_micros = arrival;
    let (_, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    assert!(summary.candidates[0].admitted);

    let mut case = setup(&["load"], &[0], 4);
    permit(&mut case.evidence[0]).valid_until_micros = arrival - 1;
    let (_, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    let candidate = &summary.candidates[0];
    assert!(candidate.audit.as_ref().unwrap().admissible); // Valid at departure, expired during travel.
    assert_eq!(candidate.load_refusal, Some(RefusalCode::LoadPermitInvalid));
    assert!(candidate.findings.iter().any(|f| f.code == "permit_journey_invalid"));
}

#[test]
fn zero_outbound_still_requires_a_permit_valid_at_the_actual_departure() {
    let mut case = setup(&["load"], &[0], 0);
    let departure = case.expanded.instance.pours[0].loads[0].alternatives[0].depart.0;
    case.evidence[0].audit.context.at_micros = departure - 1;
    permit(&mut case.evidence[0]).valid_until_micros = departure;
    let (_, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    let candidate = &summary.candidates[0];
    assert!(candidate.audit.as_ref().unwrap().admissible);
    assert_eq!(candidate.departure, candidate.arrival);
    assert!(candidate.findings.iter().any(|f| f.code == "evidence_departure_mismatch"));
    assert!(candidate.findings.iter().any(|f| f.code == "permit_journey_invalid"));
    assert_eq!(candidate.load_refusal, Some(RefusalCode::LoadPermitInvalid));
}

#[test]
fn both_ticket_and_load_refusals_survive_for_the_same_original_candidate() {
    let mut case = setup(&["load"], &[0, 20], 4);
    case.evidence[0].audit.gross.batches[0].value = q(30_600);
    case.tickets
        .get_mut("order")
        .unwrap()
        .materials
        .get_mut("load")
        .unwrap()
        .turns
        .get_mut(&("road".into(), "truck".into(), T(0), Span(0)))
        .unwrap()
        .to_assessment = 81;
    let (qualified, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    assert_eq!(
        (summary.candidates.len(), summary.tickets.overrun, summary.load_withheld, summary.admitted),
        (2, 1, 1, 1)
    );
    let candidate = &summary.candidates[0];
    assert_eq!(candidate.audit.as_ref().unwrap().verdict, Verdict::NonCompliant);
    assert_eq!(candidate.load_refusal, Some(RefusalCode::LegalLoadExceeded));
    assert_eq!(candidate.ticket_refusal, Some(RefusalCode::LoadPastSpecAge));
    assert!(!candidate.admitted);
    assert_eq!(qualified.instance.pours[0].loads[0].alternatives[0].batch, T(20));
}

#[test]
fn unknown_and_duplicate_candidate_evidence_refuse_instead_of_selecting_one() {
    let mut case = setup(&["load"], &[0], 4);
    case.evidence.push(case.evidence[0].clone());
    assert_eq!(
        qualify(case.expanded, case.tickets, case.segments, case.evidence).err().unwrap().code,
        RefusalCode::InfeasibleAction
    );
    let mut case = setup(&["load"], &[0], 4);
    let mut extra = case.evidence[0].clone();
    extra.key.batch = T(999);
    case.evidence.push(extra);
    assert_eq!(
        qualify(case.expanded, case.tickets, case.segments, case.evidence).err().unwrap().code,
        RefusalCode::InfeasibleAction
    );
}

#[test]
fn aggregate_constraint_budget_is_checked_before_expanding_per_candidate_audits() {
    let mut case = setup(&["load"], &(0..17).collect::<Vec<_>>(), 4);
    for entry in &mut case.evidence {
        for index in 0..509 {
            entry.audit.constraints.push(Constraint {
                id: format!("additional-bound-{index}"),
                kind: CheckKind::Gross,
                scope: CheckScope::Gross,
                rule: Some(pin()),
                limit: Some(Limit::Fixed(q(80_000))),
                observation: None,
                permit: None,
            });
        }
    }
    assert!(case.evidence.iter().map(|e| e.audit.constraints.len()).sum::<usize>() > MAX_TOTAL_CONSTRAINTS);
    let error = qualify(case.expanded, case.tickets, case.segments, case.evidence).err().unwrap();
    assert_eq!(error.code, RefusalCode::InfeasibleAction);
    assert!(error.detail.contains("8192 aggregate constraints"));
}

#[test]
fn existing_capacity_and_complete_pour_searches_cannot_reinstate_a_failed_trip() {
    let mut case = setup(&["load"], &[0, 30], 4);
    case.expanded.instance.commitments.push(Commitment {
        resource: "truck".into(),
        window: Interval::new(T(30), T(60)).unwrap(),
        slots: 1,
    });
    assert_eq!(plan(&case.expanded.instance).unwrap().volume_yd3, 8); // The early trip fits.
    case.evidence[0].audit.gross.batches[0].value = q(30_600);
    let (qualified, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    assert_eq!(summary.admitted, 1); // The remaining legal trip still conflicts with frozen capacity.
    assert_eq!(qualified.instance.commitments.len(), 1);
    let plan = plan(&qualified.instance).unwrap();
    assert_eq!((plan.volume_yd3, plan.repair.volume_yd3, plan.optimum.unwrap().volume_yd3), (0, 0, 0));
}

#[test]
fn malformed_candidate_audits_are_retained_as_refusals_without_discarding_other_results() {
    let mut case = setup(&["load"], &[0, 20], 4);
    case.evidence[0].audit.gross.batches[0].uncertainty = q(-1);
    let (qualified, summary) = qualify(case.expanded, case.tickets, case.segments, case.evidence).unwrap();
    assert!(summary.candidates[0].audit.is_none());
    assert!(summary.candidates[0].audit_error.is_some());
    assert!(summary.candidates[0].findings.iter().any(|f| f.code == "audit_error"));
    assert_eq!(summary.candidates[0].load_refusal, Some(RefusalCode::LegalLoadExceeded));
    assert_eq!(summary.candidates.len(), 2);
    assert_eq!(qualified.instance.pours[0].loads[0].alternatives[0].batch, T(20));
}
