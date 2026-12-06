//! Qualified route expansion, complete-clock arithmetic and work limits.
use fconc_core::dispatch::routes::{LoadRequest, Qualification, Route, Shift, expand};
use fconc_core::dispatch::{Instance, Kind, Pour, plan};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use std::collections::BTreeMap;

fn setup() -> (Instance<LoadRequest>, BTreeMap<String, Route>, BTreeMap<String, Shift>) {
    let request = LoadRequest {
        id: "load".into(),
        volume_yd3: 7,
        batching: Span(2),
        unloading: Span(3),
        washout: Span(1),
        site_holds: vec![Span(0)],
        eligible: vec![Qualification { route: "road".into(), truck: "truck".into(), max_yd3: 8 }],
    };
    let order = Pour {
        id: "order".into(),
        pump: "pump".into(),
        window: Interval::new(T(10), T(40)).unwrap(),
        max_gap_us: None,
        loads: vec![request],
    };
    let input = Instance {
        as_of: T(0),
        resources: BTreeMap::from([
            ("plant".into(), (Kind::Plant, 1)),
            ("pump".into(), (Kind::Pump, 1)),
            ("truck".into(), (Kind::Truck, 1)),
        ]),
        commitments: vec![],
        pours: vec![order],
    };
    let routes = BTreeMap::from([(
        "road".into(),
        Route { plant: "plant".into(), pump: "pump".into(), outbound: Span(4), inbound: Span(5) },
    )]);
    let shifts = BTreeMap::from([(
        "truck".into(),
        Shift { plant: "plant".into(), end: T(50), turnaround: Span(3), starts: vec![T(0), T(20)] },
    )]);
    (input, routes, shifts)
}

#[test]
fn early_arrival_waits_for_opening_and_turnaround_keeps_the_truck_busy_after_return() {
    let (mut input, routes, shifts) = setup();
    let (mut another, _, _) = setup();
    let mut next = another.pours.pop().unwrap();
    next.id = "second".into();
    input.pours.push(next);
    let expanded = expand(input, routes, shifts).unwrap();
    let t = &expanded.instance.pours[0].loads[0].alternatives[0];
    let d = &expanded.traces[0][0][0];
    assert_eq!(
        (t.batch, t.depart, d.arrived, t.discharge, t.finish, d.washed, d.back, t.returned),
        (T(0), T(2), T(6), T(10), T(13), T(14), T(19), T(22))
    );
    let report = plan(&expanded.instance).unwrap();
    assert_eq!(report.volume_yd3, 7); // Start 20 is after plant arrival but before truck readiness at 22.
    assert_eq!(report.optimum.unwrap().volume_yd3, 7);
}
#[test]
fn shift_end_is_inclusive_and_overflow_and_mismatched_route_refuse() {
    let (input, routes, mut shifts) = setup();
    shifts.get_mut("truck").unwrap().end = T(22);
    let expanded = expand(input, routes, shifts).unwrap();
    assert_eq!(expanded.counts.generated, 1);
    assert_eq!(expanded.counts.shift, 1);
    let (input, routes, mut shifts) = setup();
    let s = shifts.get_mut("truck").unwrap();
    s.end = T(i64::MAX);
    s.starts = vec![T(i64::MAX - 1)];
    assert_eq!(expand(input, routes, shifts).err().unwrap().code, RefusalCode::TimeOverflow);
    let (mut input, routes, mut shifts) = setup();
    input.resources.insert("distant".into(), (Kind::Plant, 1));
    shifts.get_mut("truck").unwrap().plant = "distant".into();
    assert_eq!(expand(input, routes, shifts).err().unwrap().code, RefusalCode::InfeasibleAction);
}

#[test]
fn expansion_refuses_excessive_input_work_and_materialized_candidates_without_truncation() {
    let (mut input, routes, mut shifts) = setup();
    shifts.get_mut("truck").unwrap().starts = (0..512).map(T).collect();
    input.pours[0].loads[0].site_holds = (0..32).map(Span).collect();
    for i in 1..5 {
        let (mut temp, _, _) = setup();
        let mut p = temp.pours.pop().unwrap();
        p.id = i.to_string();
        p.loads[0].site_holds = (0..32).map(Span).collect();
        input.pours.push(p);
    }
    // Exercise the offered-combination bound even though every payload fails before materialization.
    for p in &mut input.pours {
        p.loads[0].eligible[0].max_yd3 = 1;
    }
    let err = expand(input, routes, shifts).err().unwrap();
    assert_eq!(err.code, RefusalCode::InfeasibleAction);
    assert!(err.detail.contains("65536"));
    let (mut input, routes, mut shifts) = setup();
    input.pours[0].window = Interval::new(T(0), T(1000)).unwrap();
    input.pours[0].loads[0].site_holds = (0..32).map(Span).collect();
    let s = shifts.get_mut("truck").unwrap();
    s.starts = (0..100).map(T).collect();
    s.end = T(1000);
    let err = expand(input, routes, shifts).err().unwrap();
    assert_eq!(err.code, RefusalCode::InfeasibleAction);
    assert!(err.detail.contains("2048"));
}

fn ticket(
    anchor: fconc_core::conduct::ClockAnchor,
    assessment: fconc_core::dispatch::tickets::Assessment,
    contact: fconc_core::dispatch::tickets::Contact,
    limit_min: Option<u16>,
    limit_revs: Option<u16>,
    until: i64,
) -> BTreeMap<String, fconc_core::dispatch::tickets::Ticket> {
    use fconc_core::conduct::{DischargeTerm, TermSource};
    use fconc_core::dispatch::tickets::{Material, Ticket};
    use fconc_core::ids::{IdMint, RuleEdition};
    let mut mint = IdMint::new(1).unwrap();
    let term = DischargeTerm::new(
        TermSource::Purchaser,
        mint.mint::<RuleEdition>().unwrap(),
        Interval::new(T(-99_000_000), T(until)).unwrap(),
        anchor,
        limit_min,
        limit_revs,
    )
    .unwrap();
    BTreeMap::from([(
        "order".into(),
        Ticket {
            edition: "C94-21".into(),
            term,
            assessment,
            materials: BTreeMap::from([("load".into(), Material { contact, turns: BTreeMap::new() })]),
        },
    )])
}

#[test]
fn changing_contract_clock_never_changes_physical_material_age_and_valid_until_is_exclusive() {
    use fconc_core::conduct::{AnchorEvent, ClockAnchor};
    use fconc_core::dispatch::tickets::{Assessment, Contact, qualify};
    let observed = Contact::Observed(T(-60_000_000));
    let run = |anchor, when, limit, until| {
        let (input, routes, shifts) = setup();
        qualify(expand(input, routes, shifts).unwrap(), ticket(anchor, when, observed, Some(limit), None, until))
            .unwrap()
    };
    let (e, s) = run(ClockAnchor::Stated(AnchorEvent::PourStarted), Assessment::Start, 0, 100);
    assert_eq!(s.admitted, 2);
    let proof = e.traces[0][0][0].ticket.as_ref().unwrap();
    assert_eq!(proof.check.physical_age, Span(60_000_010));
    assert_eq!(proof.check.term_age, Span(0));
    let (_, s) = run(ClockAnchor::FirstContact, Assessment::Start, 1, 100);
    assert_eq!(s.overrun, 2);
    let (_, s) = run(ClockAnchor::Stated(AnchorEvent::PourStarted), Assessment::Finish, 0, 29);
    assert_eq!((s.overrun, s.unsupported), (1, 1)); // 29 is precisely outside the validity interval.
}

#[test]
fn declared_turn_limit_requires_matching_candidate_specific_evidence() {
    use fconc_core::conduct::{AnchorEvent, ClockAnchor};
    use fconc_core::dispatch::tickets::{Assessment, Contact, Turns, qualify};
    let (input, routes, shifts) = setup();
    let mut tickets = ticket(
        ClockAnchor::Stated(AnchorEvent::Arrived),
        Assessment::Start,
        Contact::FreshBatchStart,
        None,
        Some(0),
        100,
    );
    let history = tickets.get_mut("order").unwrap().materials.get_mut("load").unwrap();
    // At batch 20, arrival and discharge are coincident. Both readings must be 50 turns.
    history.turns.insert(
        ("road".into(), "truck".into(), T(20), Span(0)),
        Turns { departed: 20, stated_anchor: Some(50), to_assessment: 30 },
    );
    let (e, s) = qualify(expand(input, routes, shifts).unwrap(), tickets).unwrap();
    assert_eq!((s.admitted, s.unsupported, s.overrun), (1, 1, 0));
    assert_eq!(e.instance.pours[0].loads[0].alternatives[0].batch, T(20));
    assert_eq!(e.traces[0][0][0].ticket.as_ref().unwrap().check.remaining_revolutions, Some(0));
    assert_eq!(s.withheld[0].error.code, RefusalCode::DischargeTermUnmet);
}

#[test]
fn ticketed_scenario_rejects_missing_order_history_and_unmatched_turn_forecasts() {
    use fconc_core::conduct::ClockAnchor;
    use fconc_core::dispatch::tickets::{Assessment, Contact, Turns, qualify};
    let expand_case = || {
        let (input, routes, shifts) = setup();
        expand(input, routes, shifts).unwrap()
    };
    assert_eq!(qualify(expand_case(), BTreeMap::new()).err().unwrap().code, RefusalCode::DischargeTermUnmet);
    let mut incomplete = expand_case();
    incomplete.traces.clear();
    assert_eq!(qualify(incomplete, BTreeMap::new()).err().unwrap().code, RefusalCode::InfeasibleAction);
    let mut tickets =
        ticket(ClockAnchor::FirstContact, Assessment::Start, Contact::FreshBatchStart, Some(5), None, 100);
    tickets.get_mut("order").unwrap().materials.get_mut("load").unwrap().turns.insert(
        ("road".into(), "truck".into(), T(99), Span(0)),
        Turns { departed: 0, stated_anchor: None, to_assessment: 0 },
    );
    assert_eq!(qualify(expand_case(), tickets).err().unwrap().code, RefusalCode::InfeasibleAction);
}
