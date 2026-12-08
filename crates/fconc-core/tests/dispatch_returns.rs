//! Returned concrete keeps trucks unavailable to every planner until a recorded terminal handoff.
use fconc_core::conduct::{ClockAnchor, DischargeTerm, LoadReading, TermSource};
use fconc_core::dispatch::load_limits::{self, CandidateEvidence, candidate_key};
use fconc_core::dispatch::returns::{audit, qualify};
use fconc_core::dispatch::routes::{Expanded, LoadRequest, Qualification, Route, Shift, expand};
use fconc_core::dispatch::tickets::{Assessment, Contact, Material, Ticket, Turns};
use fconc_core::dispatch::{Instance, Kind, Pour, plan};
use fconc_core::econ::{ExactMoney, MonetaryBasis};
use fconc_core::ids::{IdMint, RuleEdition};
use fconc_core::load_limits::{
    AuditContext, AuditInput, CheckKind, CheckScope, Constraint, GrossObservation, Limit, Observation, RulePin,
};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::{
    Amount, Authority, Book, Event, Forecast, LotStatus, OpeningLot, Operation, Purpose, ReturnReason, SourceAuthority,
    SplitChild,
};
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::{Rational, exact::Rational as Exact};
use std::collections::BTreeMap;

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn source() -> OpeningLot {
    OpeningLot {
        id: "old-return".into(),
        source_load: "old-load".into(),
        source_ticket: "old-ticket".into(),
        job: "old-job".into(),
        truck: "busy".into(),
        source_mass_ug: 2000,
        amount: Amount { mass_ug: 1000, physical_water_ug: 100 },
        density_kg_m3: Rational::integer(2400),
        density_evidence: "supplied-density".into(),
        first_contact: T(0),
        reading: LoadReading { at: T(0), revolutions: Some(0) },
        fresh_until: T(1000),
        max_revolutions: Some(300),
        freshness_evidence: "supplied-freshness".into(),
        reason: ReturnReason::Leftover,
        source_evidence: "supplied-return-and-custody".into(),
        scm_lots: vec![],
        additions: vec![],
        reuse_authority: Some(SourceAuthority {
            id: "source-authority".into(),
            source_load: "old-load".into(),
            valid: Interval::new(T(0), T(10_000)).unwrap(),
            evidence: "supplied-source-authority".into(),
        }),
        carrying_cost: ExactMoney::from_quanta(Rational::integer(10), basis()),
    }
}

fn book() -> Book {
    Book::new(T(100), basis(), vec![source()]).unwrap()
}

fn expanded(trucks: &[&str], load_names: &[&str], as_of: i64) -> Expanded {
    expand(
        Instance {
            as_of: T(as_of),
            resources: BTreeMap::from([
                ("plant".into(), (Kind::Plant, 1)),
                ("pump".into(), (Kind::Pump, 1)),
                ("busy".into(), (Kind::Truck, 1)),
                ("free".into(), (Kind::Truck, 1)),
            ]),
            commitments: vec![],
            pours: vec![Pour {
                id: "new-order".into(),
                pump: "pump".into(),
                window: Interval::new(T(0), T(1000)).unwrap(),
                max_gap_us: None,
                loads: load_names
                    .iter()
                    .map(|name| LoadRequest {
                        id: (*name).into(),
                        volume_yd3: 8,
                        batching: Span(2),
                        unloading: Span(3),
                        washout: Span(1),
                        site_holds: vec![Span(0)],
                        eligible: trucks
                            .iter()
                            .map(|truck| Qualification { route: "road".into(), truck: (*truck).into(), max_yd3: 9 })
                            .collect(),
                    })
                    .collect(),
            }],
        },
        BTreeMap::from([(
            "road".into(),
            Route { plant: "plant".into(), pump: "pump".into(), outbound: Span(10), inbound: Span(10) },
        )]),
        ["busy", "free"]
            .into_iter()
            .map(|truck| {
                (
                    truck.into(),
                    Shift {
                        plant: "plant".into(),
                        end: T(1000),
                        turnaround: Span(3),
                        starts: vec![T(as_of), T(as_of + 100)],
                    },
                )
            })
            .collect(),
    )
    .unwrap()
}

fn term() -> DischargeTerm {
    let mut mint = IdMint::new(41).unwrap();
    DischargeTerm::new(
        TermSource::Purchaser,
        mint.mint::<RuleEdition>().unwrap(),
        Interval::new(T(0), T(10_000)).unwrap(),
        ClockAnchor::FirstContact,
        Some(10),
        Some(300),
    )
    .unwrap()
}

fn authority(purpose: Purpose, destination: &str) -> Authority {
    Authority {
        id: format!("{purpose:?}-{destination}"),
        source_load: "old-load".into(),
        purpose,
        destination: destination.into(),
        valid: Interval::new(T(0), T(10_000)).unwrap(),
        max_mass_ug: 1000,
        evidence: "supplied-scoped-acceptance".into(),
    }
}

fn accept(book: &mut Book, id: &str, at: i64, operation: Operation) {
    book.apply(Event { id: id.into(), at: T(at), operation }).unwrap().outcome.unwrap();
}

fn reclaim(book: &mut Book, lot: &str, child: &str) {
    accept(
        book,
        child,
        100,
        Operation::Transfer {
            lot: lot.into(),
            child: child.into(),
            purpose: Purpose::Reclaim,
            destination: "reclaimer".into(),
            authority: Some(authority(Purpose::Reclaim, "reclaimer")),
            revolutions: Some(0),
            charge: None,
            wash_water: None,
        },
    );
}

fn observation(value: i128) -> Observation {
    Observation {
        value: Exact::from_integer(value),
        uncertainty: Exact::from_integer(0),
        evidence: Some("supplied-measurement".into()),
    }
}

fn pin() -> RulePin {
    RulePin {
        id: "rule".into(),
        edition: "supplied-edition".into(),
        source: "supplied-rule".into(),
        precedence: vec!["supplied-source-order".into()],
    }
}

fn ticket_and_load(expanded: Expanded, reject_busy: bool) -> (Expanded, load_limits::Summary) {
    ticket_and_load_with_term(expanded, reject_busy, term())
}

fn ticket_and_load_with_term(
    expanded: Expanded,
    reject_busy: bool,
    term: DischargeTerm,
) -> (Expanded, load_limits::Summary) {
    let mut evidence = Vec::new();
    let mut materials = BTreeMap::new();
    for (load, traces) in expanded.instance.pours[0].loads.iter().zip(&expanded.traces[0]) {
        let mut turns = BTreeMap::new();
        for (trip, trace) in load.alternatives.iter().zip(traces) {
            evidence.push(CandidateEvidence {
                key: candidate_key("new-order", &load.id, trip, trace),
                volume_yd3: 8,
                audit: AuditInput {
                    context: AuditContext {
                        vehicle: trip.truck.clone(),
                        route_segments: vec!["segment".into()],
                        at_micros: trip.depart.0,
                        axle_count: Some(2),
                        route_rule: Some(pin()),
                    },
                    gross: GrossObservation {
                        tare: Some(observation(20)),
                        batches: vec![observation(30)],
                        retained: Some(observation(0)),
                        fuel_water: Some(observation(0)),
                    },
                    required_constraints: vec!["gross".into()],
                    constraints: vec![Constraint {
                        id: "gross".into(),
                        kind: CheckKind::Gross,
                        scope: CheckScope::Gross,
                        rule: Some(pin()),
                        limit: Some(Limit::Fixed(Exact::from_integer(if reject_busy && trip.truck == "busy" {
                            40
                        } else {
                            100
                        }))),
                        observation: None,
                        permit: None,
                    }],
                },
            });
            turns.insert(
                (trace.route.clone(), trip.truck.clone(), trip.batch, trace.added_hold),
                Turns { departed: 20, stated_anchor: None, to_assessment: 20 },
            );
        }
        materials.insert(load.id.clone(), Material { contact: Contact::FreshBatchStart, turns });
    }
    load_limits::qualify(
        expanded,
        BTreeMap::from([(
            "new-order".into(),
            Ticket { term, edition: "C94-24".into(), assessment: Assessment::Finish, materials },
        )]),
        BTreeMap::from([("road".into(), vec!["segment".into()])]),
        evidence,
    )
    .unwrap()
}

#[test]
fn completely_occupied_trucks_waitlist_the_whole_pour_in_insertion_repair_and_oracle() {
    let book = book();
    let (qualified, summary) = qualify(expanded(&["busy"], &["first", "second"], 100), &book).unwrap();
    assert_eq!((summary.admitted, summary.withheld), (0, 4));
    assert_eq!(summary.custody["busy"].amount, source().amount);
    assert_eq!(summary.custody["busy"].lots[0].source_load, "old-load");
    assert_eq!(summary.custody["busy"].lots[0].first_contact, T(0));
    assert!(summary.candidates.iter().all(|candidate| candidate.refusal == Some(RefusalCode::CapacityDoubleAllocated)));
    assert_eq!(qualified.counts.generated, 4);
    let plan = plan(&qualified.instance).unwrap();
    assert_eq!(plan.selection, vec![None]);
    assert_eq!(plan.volume_yd3, 0);
    assert_eq!(plan.repair.volume_yd3, 0);
    assert_eq!(plan.optimum.unwrap().volume_yd3, 0);
    assert_eq!(book.occupied_trucks().unwrap()["busy"], 1000);
    assert_eq!(book.lots()["old-return"].status, LotStatus::Returned);
}

#[test]
fn available_truck_is_used_without_changing_route_ids_traces_or_prior_ticket_and_load_audits() {
    let book = book();
    let original = expanded(&["busy", "free"], &["first", "second"], 100);
    let independent = audit(&original, &book).unwrap();
    let (legal, load_report) = ticket_and_load(original, false);
    let first_free = legal.instance.pours[0].loads[0].alternatives[2].clone();
    let first_free_trace = &legal.traces[0][0][2];
    let clocks = (first_free_trace.arrived, first_free_trace.washed, first_free_trace.back);
    let evidence = first_free_trace.ticket.as_ref().unwrap();
    let ticket = (evidence.term, evidence.edition.clone(), evidence.contact, evidence.at, evidence.check);
    let (qualified, summary) = qualify(legal, &book).unwrap();
    assert_eq!((independent.admitted, independent.withheld), (4, 4));
    assert_eq!((summary.admitted, summary.withheld), (4, 4));
    assert_eq!(load_report.candidates.len(), 8);
    assert!(load_report.candidates.iter().all(|candidate| candidate.admitted));
    assert_eq!(load_report.tickets.admitted, 8);
    assert_eq!(qualified.instance.pours[0].loads[0].alternatives[0], first_free);
    let trace = &qualified.traces[0][0][0];
    assert_eq!((trace.arrived, trace.washed, trace.back), clocks);
    let evidence = trace.ticket.as_ref().unwrap();
    assert_eq!((evidence.term, evidence.edition.clone(), evidence.contact, evidence.at, evidence.check), ticket);
    assert!(summary.for_trip("new-order", "first", &first_free.id).unwrap().admitted);
    let plan = plan(&qualified.instance).unwrap();
    assert_eq!(plan.volume_yd3, 16);
    assert_eq!(plan.repair.volume_yd3, 16);
    assert_eq!(plan.optimum.unwrap().volume_yd3, 16);
    for load in &qualified.instance.pours[0].loads {
        assert!(load.alternatives.iter().all(|trip| trip.truck == "free"));
    }
}

#[test]
fn original_custody_reasons_remain_visible_when_load_qualification_independently_refuses_the_same_candidate() {
    let book = book();
    let original = expanded(&["busy", "free"], &["first"], 100);
    let independent = audit(&original, &book).unwrap();
    let (legal, load_report) = ticket_and_load(original, true);
    let (qualified, surviving_custody) = qualify(legal, &book).unwrap();
    assert_eq!((independent.admitted, independent.withheld), (2, 2));
    assert_eq!((surviving_custody.admitted, surviving_custody.withheld), (2, 0));
    assert_eq!(load_report.tickets.admitted, 4);
    for candidate in load_report.candidates.iter().filter(|candidate| candidate.key.truck == "busy") {
        assert_eq!(candidate.load_refusal, Some(RefusalCode::LegalLoadExceeded));
        assert_eq!(
            independent.for_trip("new-order", "first", &candidate.alternative).unwrap().refusal,
            Some(RefusalCode::CapacityDoubleAllocated)
        );
    }
    assert_eq!(qualified.counts.generated, 4);
    assert_eq!(plan(&qualified.instance).unwrap().volume_yd3, 8);
}

#[test]
fn expiry_and_unknown_reuse_authority_never_make_a_truck_available() {
    for quarantined in [false, true] {
        let mut source = source();
        source.fresh_until = T(50);
        if quarantined {
            source.reuse_authority = None;
        }
        let book = Book::new(T(100), basis(), vec![source]).unwrap();
        let summary = audit(&expanded(&["busy"], &["first"], 100), &book).unwrap();
        assert_eq!(summary.withheld, 2);
        let lot = &summary.custody["busy"].lots[0];
        assert_eq!(lot.fresh_until, T(50));
        assert_eq!(lot.status, if quarantined { LotStatus::Quarantined } else { LotStatus::Returned });
    }
}

#[test]
fn partial_terminal_handoff_keeps_all_new_batches_blocked_until_every_active_sibling_is_removed() {
    let mut book = book();
    accept(
        &mut book,
        "partition",
        100,
        Operation::Split {
            lot: "old-return".into(),
            children: vec![
                SplitChild { id: "part-a".into(), amount: Amount { mass_ug: 400, physical_water_ug: 40 } },
                SplitChild { id: "part-b".into(), amount: Amount { mass_ug: 600, physical_water_ug: 60 } },
            ],
        },
    );
    reclaim(&mut book, "part-a", "handoff-a");
    let partial = audit(&expanded(&["busy"], &["first"], 100), &book).unwrap();
    assert_eq!(partial.withheld, 2);
    assert_eq!(partial.custody["busy"].amount.mass_ug, 600);
    assert_eq!(partial.custody["busy"].lots.len(), 1);
    assert_eq!(partial.custody["busy"].lots[0].lot, "part-b");
    reclaim(&mut book, "part-b", "handoff-b");
    let (available, complete) = qualify(expanded(&["busy"], &["first"], 100), &book).unwrap();
    assert!(complete.custody.is_empty());
    assert_eq!((complete.admitted, complete.withheld), (2, 0));
    assert_eq!(plan(&available.instance).unwrap().volume_yd3, 8);
    assert_eq!(book.balance().unwrap().terminal.mass_ug, 1000);
}

#[test]
fn reassignment_stays_occupied_until_a_valid_actual_delivery_then_later_snapshot_can_use_the_truck() {
    let mut book = book();
    accept(
        &mut book,
        "accept-destination",
        100,
        Operation::Reassign {
            lot: "old-return".into(),
            child: "assigned".into(),
            order: "accepted-order".into(),
            authority: Some(authority(Purpose::Reassign, "accepted-order")),
            term: Some(term()),
            stated: None,
            revolutions: Some(0),
            forecast: Forecast {
                to_discharge: Span(10),
                latency: Span::ZERO,
                to_discharge_revs: Some(1),
                latency_revs: Some(0),
            },
        },
    );
    let pending = audit(&expanded(&["busy"], &["first"], 100), &book).unwrap();
    assert_eq!(pending.withheld, 2);
    assert_eq!(pending.custody["busy"].lots[0].status, LotStatus::Reassigned { order: "accepted-order".into() });
    accept(
        &mut book,
        "actual-delivery",
        110,
        Operation::Deliver { lot: "assigned".into(), child: "delivered".into(), revolutions: Some(1) },
    );
    let (available, summary) = qualify(expanded(&["busy"], &["first"], 110), &book).unwrap();
    assert_eq!(summary.withheld, 0);
    assert_eq!(plan(&available.instance).unwrap().volume_yd3, 8);
}

#[test]
fn stale_or_future_inventory_unknown_trucks_wrong_kinds_and_multiple_slots_fail_closed() {
    let book = book();
    for at in [99, 101] {
        assert_eq!(audit(&expanded(&["free"], &["first"], at), &book).unwrap_err().code, RefusalCode::InfeasibleAction);
    }
    for replacement in [None, Some((Kind::Plant, 1)), Some((Kind::Truck, 2))] {
        let mut scenario = expanded(&["free"], &["first"], 100);
        match replacement {
            None => {
                scenario.instance.resources.remove("busy");
            }
            Some(value) => {
                scenario.instance.resources.insert("busy".into(), value);
            }
        }
        assert_eq!(audit(&scenario, &book).unwrap_err().code, RefusalCode::InfeasibleAction);
    }
    let mut terminal_book = book;
    reclaim(&mut terminal_book, "old-return", "all-handed-off");
    let mut missing_terminal_resource = expanded(&["free"], &["first"], 100);
    missing_terminal_resource.instance.resources.remove("busy");
    assert!(terminal_book.occupied_trucks().unwrap().is_empty());
    assert_eq!(audit(&missing_terminal_resource, &terminal_book).unwrap_err().code, RefusalCode::InfeasibleAction);
}

#[test]
fn past_candidates_and_misaligned_traces_are_refused_instead_of_weakening_snapshot_scope() {
    let book = book();
    let mut history = expanded(&["busy"], &["first"], 100);
    history.instance.pours[0].loads[0].alternatives[0].batch = T(99);
    assert_eq!(audit(&history, &book).unwrap_err().code, RefusalCode::InfeasibleAction);
    let mut unaligned = expanded(&["busy"], &["first"], 100);
    unaligned.traces[0][0].pop();
    assert_eq!(audit(&unaligned, &book).unwrap_err().code, RefusalCode::InfeasibleAction);
    let mut undercounted = expanded(&["busy"], &["first"], 100);
    undercounted.counts.generated = 0;
    assert_eq!(audit(&undercounted, &book).unwrap_err().code, RefusalCode::InfeasibleAction);
}

#[test]
fn custody_witness_order_is_deterministic_and_editing_a_report_cannot_authorize_capacity() {
    let first = source();
    let mut second = source();
    second.id = "other-return".into();
    second.source_load = "other-load".into();
    second.truck = "free".into();
    second.reuse_authority.as_mut().unwrap().source_load = "other-load".into();
    let left = Book::new(T(100), basis(), vec![first.clone(), second.clone()]).unwrap();
    let right = Book::new(T(100), basis(), vec![second, first]).unwrap();
    let scenario = expanded(&["busy", "free"], &["first"], 100);
    let original = audit(&scenario, &left).unwrap();
    assert_eq!(original, audit(&scenario, &right).unwrap());
    let mut edited = original.clone();
    edited.custody.clear();
    for row in &mut edited.candidates {
        row.admitted = true;
        row.refusal = None;
        row.custody_truck = None;
    }
    assert_ne!(edited, original);
    let (qualified, recomputed) = qualify(scenario, &left).unwrap();
    assert_eq!(recomputed, original);
    assert_eq!(plan(&qualified.instance).unwrap().volume_yd3, 0);
}

#[test]
fn explicit_empty_inventory_keeps_full_ticket_and_load_checks_and_exact_clock_binding() {
    let book = Book::new(T(100), basis(), vec![]).unwrap();
    let original = expanded(&["busy", "free"], &["first"], 100);
    let custody = audit(&original, &book).unwrap();
    assert!(custody.custody.is_empty());
    assert_eq!((custody.admitted, custody.withheld), (4, 0));
    let (legal, load_report) = ticket_and_load(original, true);
    let (qualified, final_custody) = qualify(legal, &book).unwrap();
    assert_eq!(load_report.candidates.len(), 4);
    assert_eq!(load_report.tickets.admitted, 4);
    assert_eq!((load_report.load_admitted, load_report.load_withheld), (2, 2));
    assert_eq!((final_custody.admitted, final_custody.withheld), (2, 0));
    assert!(qualified.traces[0][0].iter().all(|trace| trace.ticket.is_some()));
    assert!(qualified.instance.pours[0].loads[0].alternatives.iter().all(|trip| trip.truck == "free"));
    assert_eq!(plan(&qualified.instance).unwrap().volume_yd3, 8);

    let mut mint = IdMint::new(42).unwrap();
    let immediate_term = DischargeTerm::new(
        TermSource::Purchaser,
        mint.mint::<RuleEdition>().unwrap(),
        Interval::new(T(0), T(10_000)).unwrap(),
        ClockAnchor::FirstContact,
        Some(0),
        Some(300),
    )
    .unwrap();
    let (late, ticket_report) =
        ticket_and_load_with_term(expanded(&["busy", "free"], &["first"], 100), false, immediate_term);
    assert_eq!(ticket_report.load_admitted, 4);
    assert_eq!(ticket_report.tickets.admitted, 0);
    assert_eq!(ticket_report.tickets.withheld.len(), 4);
    assert!(
        ticket_report.candidates.iter().all(|candidate| candidate.ticket_refusal == Some(RefusalCode::LoadPastSpecAge))
    );
    let (still_withheld, empty_after_tickets) = qualify(late, &book).unwrap();
    assert_eq!((empty_after_tickets.admitted, empty_after_tickets.withheld), (0, 0));
    assert_eq!(plan(&still_withheld.instance).unwrap().volume_yd3, 0);
    for as_of in [99, 101] {
        assert_eq!(
            audit(&expanded(&["free"], &["first"], as_of), &book).unwrap_err().code,
            RefusalCode::InfeasibleAction
        );
    }
}
