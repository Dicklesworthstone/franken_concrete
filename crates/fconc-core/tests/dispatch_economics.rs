//! Independent lifecycle and discounted-cash answers for economic consequences of actual dispatch.

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::dispatch::economics::{self, Component, Contract, Payment, Report, Terms};
use fconc_core::dispatch::routes::{Expanded, LoadRequest, Qualification, Route, Shift, expand};
use fconc_core::dispatch::simulation::{
    Cancellation, Delays, EventKind, LoadKey, MAX_EVENTS, MAX_WORK, Scenario, Status, Stop,
};
use fconc_core::dispatch::{Instance, Kind, Pour, Selection};
use fconc_core::econ::{CashClass, DatedDiscount, EconomicEvent, Exposure, ExposureId, ExposureState};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::Rational;
use std::collections::BTreeMap;

type Spec<'a> = (&'a str, &'a str, &'a str, i64, u64, i64);

fn hash(text: &str) -> ContentHash {
    hash_bytes(text.as_bytes())
}

fn q(numerator: i128, denominator: i128) -> Rational {
    Rational::new(numerator, denominator).unwrap()
}

fn key(pour: &str, load: &str) -> LoadKey {
    LoadKey { pour: pour.into(), load: load.into() }
}

fn scenario(until: i64) -> Scenario {
    Scenario {
        until: T(until),
        delays: BTreeMap::new(),
        outages: Vec::new(),
        cancellations: Vec::new(),
        desk_ranks: BTreeMap::new(),
        max_events: MAX_EVENTS,
        max_work: MAX_WORK,
    }
}

fn fixture(specs: &[Spec<'_>]) -> (Expanded, Selection) {
    let mut resources = BTreeMap::from([("P".into(), (Kind::Plant, 1)), ("S".into(), (Kind::Pump, 1))]);
    let mut shifts = BTreeMap::<String, Shift>::new();
    let mut pours = Vec::<Pour<LoadRequest>>::new();
    let mut starts = BTreeMap::new();
    for &(pour, load, truck, start, volume, hold) in specs {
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
            volume_yd3: volume,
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
    let selection = expanded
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
    (expanded, selection)
}

fn one() -> (Expanded, Selection) {
    fixture(&[("order", "load", "A", 0, 8, 0)])
}

fn terms(promised_by: i64) -> Terms {
    Terms {
        promised_by: T(promised_by),
        initial_service_quanta: q(100, 1),
        delay_quanta_per_us: q(3, 1),
        unserved_quanta: q(40, 1),
        cancellation_quanta: q(10, 1),
        initial_return_quanta: q(5, 1),
        return_quanta_per_yd3: q(2, 1),
    }
}

fn knot(at: i64, factor: Rational) -> DatedDiscount {
    DatedDiscount::new(T(at), factor).unwrap()
}

fn contract(expanded: &Expanded) -> Contract {
    Contract {
        project: hash("economic-project"),
        period: Interval::new(T(0), T(100)).unwrap(),
        basis: fconc_core::econ::MonetaryBasis::new(
            Currency::Usd,
            PriceYear::Nominal { year: 2026 },
            PriceBasis::Delivered,
        ),
        discounts: vec![knot(0, Rational::ONE), knot(100, Rational::ONE)],
        terms: expanded
            .instance
            .pours
            .iter()
            .flat_map(|pour| pour.loads.iter().map(move |load| (key(&pour.id, &load.id), terms(8))))
            .collect(),
        payments: Vec::new(),
    }
}

fn payment(id: &str, component: Component, at: i64, quanta: i128) -> Payment {
    Payment {
        id: hash(id),
        load: key("order", "load"),
        component,
        at: T(at),
        quanta,
        entity: hash("producer-entity"),
        class: CashClass::Operating,
    }
}

fn delayed() -> Scenario {
    let mut value = scenario(60);
    value.delays.insert(key("order", "load"), Delays { outbound: Span(4), ..Delays::default() });
    value
}

fn exposure<'a>(report: &'a Report, load: &LoadKey, component: Component) -> &'a Exposure {
    let outcome =
        report.outcomes.iter().find(|outcome| outcome.load == *load && outcome.component == component).unwrap();
    report.book.exposure(outcome.exposure).unwrap()
}

fn service_ids(report: &Report) -> BTreeMap<LoadKey, ExposureId> {
    report
        .outcomes
        .iter()
        .filter(|outcome| outcome.component == Component::Service)
        .map(|outcome| (outcome.load.clone(), outcome.exposure))
        .collect()
}

fn prefix(report: &Report, at: T) -> Vec<EconomicEvent> {
    report
        .postings
        .iter()
        .filter(|posting| posting.event.dated().at() <= at)
        .map(|posting| posting.event.clone())
        .collect()
}

fn reconciles(report: &Report) {
    assert_eq!(report.book.totals().reconciliation_residual().unwrap().quanta(), Rational::ZERO);
}

#[test]
fn actual_delivery_delay_remeasures_one_service_exposure_without_inventing_cash() {
    let (expanded, selected) = one();
    let report = economics::run(&expanded, &selected, &delayed(), &contract(&expanded)).unwrap();
    assert_eq!(report.physical.loads[0].actual.finish, Some(T(12)));
    assert_eq!(report.physical.loads[0].planned.as_ref().unwrap().finish, T(8));
    let service = exposure(&report, &key("order", "load"), Component::Service);
    assert_eq!(service.state(), ExposureState::Open);
    assert_eq!(service.value().quanta(), q(12, 1), "four actual late microseconds at three quanta each");
    assert_eq!(exposure(&report, &key("order", "load"), Component::ReturnedMaterial).state(), ExposureState::Released);
    assert_eq!(report.book.totals().recognized_pv().quanta(), q(105, 1));
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(12, 1));
    assert_eq!(report.book.totals().cash().quanta(), 0);
    assert_eq!(report.book.cash_flows().count(), 0);
    reconciles(&report);
}

#[test]
fn retained_cancellation_prices_service_and_material_once_at_their_actual_events() {
    let (expanded, selected) = one();
    let mut sim = scenario(60);
    sim.cancellations.push(Cancellation { pour: "order".into(), at: T(3) });
    let report = economics::run(&expanded, &selected, &sim, &contract(&expanded)).unwrap();
    assert_eq!(report.physical.loads[0].status, Status::Retained);
    assert_eq!(report.physical.loads[0].actual.finish, None);
    assert_eq!(report.physical.retained_yd3, 8);
    assert_eq!(exposure(&report, &key("order", "load"), Component::Service).value().quanta(), q(10, 1));
    assert_eq!(exposure(&report, &key("order", "load"), Component::ReturnedMaterial).value().quanta(), q(16, 1));
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(26, 1));
    assert_eq!(report.book.totals().cash().quanta(), 0);
    assert!(report.outcomes.iter().all(|outcome| outcome.finalized));
    reconciles(&report);
}

#[test]
fn on_time_delivery_releases_both_liabilities_without_settlement() {
    let (expanded, selected) = one();
    let report = economics::run(&expanded, &selected, &scenario(60), &contract(&expanded)).unwrap();
    assert_eq!(report.physical.delivered_yd3, 8);
    assert!(report.book.exposures().all(|exposure| exposure.state() == ExposureState::Released));
    assert_eq!(report.book.totals().release_pv().quanta(), q(-105, 1));
    assert_eq!(report.book.totals().open_liability_pv().quanta(), Rational::ZERO);
    assert_eq!(report.book.totals().cash().quanta(), 0);
    reconciles(&report);
}

#[test]
fn declining_every_order_keeps_the_entire_requested_service_cost() {
    let (expanded, mut selected) = fixture(&[("alpha", "load", "A", 0, 8, 0), ("beta", "load", "B", 2, 7, 2)]);
    selected.fill(None);
    let report = economics::run(&expanded, &selected, &scenario(60), &contract(&expanded)).unwrap();
    assert_eq!((report.physical.requested_yd3, report.physical.unbatched_yd3), (15, 15));
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(80, 1));
    assert_eq!(service_ids(&report).len(), 2);
    assert!(report.outcomes.iter().all(|outcome| outcome.component == Component::Service && outcome.finalized));
    assert_eq!(report.book.totals().cash().quanta(), 0);
    reconciles(&report);
}

#[test]
fn exposure_identity_survives_actual_delay_array_reordering_and_partial_horizons() {
    let (expanded, selected) = fixture(&[("alpha", "load", "A", 0, 8, 0), ("beta", "load", "B", 2, 7, 2)]);
    let prices = contract(&expanded);
    let baseline = economics::run(&expanded, &selected, &scenario(60), &prices).unwrap();
    let mut changed = scenario(60);
    changed.delays.insert(key("alpha", "load"), Delays { outbound: Span(4), ..Delays::default() });
    let delayed = economics::run(&expanded, &selected, &changed, &prices).unwrap();
    changed.until = T(9);
    let partial = economics::run(&expanded, &selected, &changed, &prices).unwrap();
    let (mut reordered, mut reordered_selection) =
        fixture(&[("alpha", "load", "A", 0, 8, 0), ("beta", "load", "B", 2, 7, 2)]);
    reordered.instance.pours.reverse();
    reordered.traces.reverse();
    reordered_selection.reverse();
    let shuffled = economics::run(&reordered, &reordered_selection, &scenario(60), &prices).unwrap();
    let all_ids = |report: &Report| report.book.exposures().map(|exposure| exposure.id()).collect::<Vec<_>>();
    for report in [&delayed, &partial, &shuffled] {
        assert_eq!(service_ids(&baseline), service_ids(report));
        assert_eq!(all_ids(&baseline), all_ids(report), "return custody retains the same identity too");
        reconciles(report);
    }
    assert_eq!(baseline.book, shuffled.book);
    assert_eq!(prefix(&baseline, T(100)), prefix(&shuffled, T(100)));
}

#[test]
fn future_physical_outcomes_cannot_change_an_earlier_economic_posting() {
    let (expanded, selected) = one();
    let prices = contract(&expanded);
    let normal = economics::run(&expanded, &selected, &scenario(60), &prices).unwrap();
    let later = economics::run(&expanded, &selected, &delayed(), &prices).unwrap();
    assert_eq!(prefix(&normal, T(2)), prefix(&later, T(2)));
    assert_eq!(prefix(&later, T(2)).len(), 2, "only initial service and actual batch-custody recognition");
    let mut short = delayed();
    short.until = T(3);
    let partial = economics::run(&expanded, &selected, &short, &prices).unwrap();
    assert_eq!(prefix(&later, T(3)), prefix(&partial, T(3)));
    assert!(partial.outcomes.iter().all(|outcome| !outcome.finalized));
}

#[test]
fn discount_interpolation_keeps_fractional_quanta_and_exact_reconciliation() {
    let (expanded, selected) = one();
    let mut prices = contract(&expanded);
    prices.discounts = vec![knot(0, Rational::ONE), knot(20, q(1, 2)), knot(100, q(1, 2))];
    let report = economics::run(&expanded, &selected, &delayed(), &prices).unwrap();
    let service = exposure(&report, &key("order", "load"), Component::Service);
    assert_eq!(service.valued_at().at(), T(12));
    assert_eq!(service.valued_at().factor(), q(7, 10));
    assert_eq!(service.liability_pv().quanta(), q(42, 5));
    assert_eq!(report.book.totals().accounted_pv().unwrap().quanta(), q(42, 5));
    reconciles(&report);
}

#[test]
fn explicitly_dated_cash_settles_at_its_own_discount_and_preserves_the_residual() {
    let (expanded, selected) = one();
    let mut prices = contract(&expanded);
    prices.discounts = vec![knot(0, Rational::ONE), knot(20, q(1, 2)), knot(100, q(1, 2))];
    prices.payments.push(payment("actual-invoice", Component::Service, 20, 15));
    let report = economics::run(&expanded, &selected, &delayed(), &prices).unwrap();
    assert_eq!(report.physical.stopped_at, T(17));
    assert_eq!(report.economic_horizon, T(60));
    assert_eq!(report.applied_payments.len(), 1);
    assert!(report.deferred_payments.is_empty());
    assert_eq!(report.book.totals().cash().quanta(), 15);
    assert_eq!(report.book.totals().cash_pv().quanta(), q(15, 2));
    assert_eq!(report.book.totals().settlement_residual_pv().quanta(), q(-9, 10));
    assert_eq!(report.book.totals().open_liability_pv().quanta(), Rational::ZERO);
    let cash = report.book.cash_flows().next().unwrap();
    assert_eq!(cash.paid().at(), T(20));
    assert_eq!(cash.paid().factor(), q(1, 2));
    assert_eq!(exposure(&report, &key("order", "load"), Component::Service).state(), ExposureState::Settled);
    reconciles(&report);

    // A completed load's payment can precede another load's batch and final charge.
    let (expanded, selected) = fixture(&[("alpha", "load", "A", 0, 8, 0), ("beta", "load", "B", 13, 7, 0)]);
    let mut prices = contract(&expanded);
    prices.terms.get_mut(&key("alpha", "load")).unwrap().promised_by = T(4);
    let mut cash = payment("interleaved", Component::Service, 10, 12);
    cash.load = key("alpha", "load");
    prices.payments.push(cash);
    let report = economics::run(&expanded, &selected, &scenario(60), &prices).unwrap();
    assert_eq!(report.book.totals().cash().quanta(), 12);
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(39, 1));
    assert_eq!(exposure(&report, &key("alpha", "load"), Component::Service).state(), ExposureState::Settled);
    assert_eq!(exposure(&report, &key("beta", "load"), Component::Service).state(), ExposureState::Open);
    reconciles(&report);
}

#[test]
fn a_partial_physical_prefix_keeps_open_marks_and_defers_future_cash() {
    let (expanded, selected) = one();
    let mut prices = contract(&expanded);
    prices.payments.push(payment("future-invoice", Component::Service, 20, 15));
    let mut sim = delayed();
    sim.until = T(10);
    let report = economics::run(&expanded, &selected, &sim, &prices).unwrap();
    assert_eq!(report.physical.stop, Stop::Horizon);
    assert_eq!(report.physical.loads[0].actual.finish, None);
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(105, 1));
    assert_eq!(report.book.totals().cash().quanta(), 0);
    assert!(report.applied_payments.is_empty());
    assert_eq!(report.deferred_payments.len(), 1);
    assert!(report.outcomes.iter().all(|outcome| !outcome.finalized));
    reconciles(&report);
}

#[test]
fn event_budget_cutoff_never_spends_cash_at_a_wholly_unfinished_tick() {
    let (expanded, selected) = one();
    let mut prices = contract(&expanded);
    prices.payments.push(payment("same-tick-invoice", Component::Service, 12, 12));
    let mut sim = delayed();
    sim.max_events = 4;
    let report = economics::run(&expanded, &selected, &sim, &prices).unwrap();
    assert_eq!(report.physical.stop, Stop::EventLimit);
    assert_eq!(report.physical.stopped_at, T(12));
    assert_eq!(report.physical.loads[0].actual.finish, None);
    assert!(!report.payment_horizon_inclusive);
    assert_eq!(report.deferred_payments.len(), 1);
    assert_eq!(report.book.totals().cash().quanta(), 0);
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(105, 1));
    reconciles(&report);
}

#[test]
fn premature_or_released_component_payments_refuse_instead_of_forcing_finality() {
    let (expanded, selected) = one();
    let mut prices = contract(&expanded);
    prices.payments.push(payment("early", Component::Service, 11, 12));
    assert!(economics::run(&expanded, &selected, &delayed(), &prices).is_err());
    prices.payments = vec![payment("released", Component::ReturnedMaterial, 20, 5)];
    assert!(economics::run(&expanded, &selected, &delayed(), &prices).is_err());
}

#[test]
fn reused_cash_ids_and_multiple_settlements_of_one_component_refuse() {
    let (expanded, selected) = one();
    let mut sim = scenario(60);
    sim.cancellations.push(Cancellation { pour: "order".into(), at: T(3) });
    let mut prices = contract(&expanded);
    prices.payments =
        vec![payment("same-id", Component::Service, 20, 10), payment("same-id", Component::ReturnedMaterial, 20, 16)];
    assert!(economics::run(&expanded, &selected, &sim, &prices).is_err());
    prices.payments =
        vec![payment("first-id", Component::Service, 20, 5), payment("second-id", Component::Service, 21, 5)];
    assert!(economics::run(&expanded, &selected, &sim, &prices).is_err());
}

#[test]
fn every_requested_load_requires_terms_in_the_declared_economic_period() {
    let (expanded, selected) = one();
    let mut prices = contract(&expanded);
    prices.terms.clear();
    assert!(economics::run(&expanded, &selected, &scenario(60), &prices).is_err());
    let prices = contract(&expanded);
    let mut extra = prices.clone();
    extra.terms.insert(key("unknown", "load"), terms(8));
    assert!(economics::run(&expanded, &selected, &scenario(60), &extra).is_err());
    let mut wrong_period = prices;
    wrong_period.period = Interval::new(T(1), T(100)).unwrap();
    assert!(economics::run(&expanded, &selected, &scenario(60), &wrong_period).is_err());
}

#[test]
fn negative_rates_estimates_and_actual_payments_are_never_silently_clamped() {
    let (expanded, selected) = one();
    for field in 0..6 {
        let mut prices = contract(&expanded);
        let terms = prices.terms.get_mut(&key("order", "load")).unwrap();
        let value = match field {
            0 => &mut terms.initial_service_quanta,
            1 => &mut terms.delay_quanta_per_us,
            2 => &mut terms.unserved_quanta,
            3 => &mut terms.cancellation_quanta,
            4 => &mut terms.initial_return_quanta,
            _ => &mut terms.return_quanta_per_yd3,
        };
        *value = q(-1, 1);
        assert!(economics::run(&expanded, &selected, &scenario(60), &prices).is_err(), "field {field}");
    }
    let mut prices = contract(&expanded);
    prices.payments.push(payment("negative-cash", Component::Service, 20, -1));
    assert!(economics::run(&expanded, &selected, &delayed(), &prices).is_err());
}

#[test]
fn discount_curves_require_a_unique_normalized_anchor_and_complete_coverage() {
    let (expanded, selected) = one();
    for discounts in [
        vec![knot(1, Rational::ONE), knot(100, Rational::ONE)],
        vec![knot(0, q(2, 1)), knot(100, Rational::ONE)],
        vec![knot(0, Rational::ONE), knot(0, Rational::ONE), knot(100, Rational::ONE)],
        vec![knot(0, Rational::ONE), knot(10, Rational::ONE)],
        vec![knot(0, Rational::ONE), knot(100, Rational::ONE), knot(20, Rational::ONE)],
    ] {
        let mut prices = contract(&expanded);
        prices.discounts = discounts;
        assert!(economics::run(&expanded, &selected, &delayed(), &prices).is_err());
    }
}

#[test]
fn fractional_rates_and_increasing_discount_curves_stay_exact() {
    let (expanded, selected) = one();
    let mut prices = contract(&expanded);
    prices.terms.get_mut(&key("order", "load")).unwrap().delay_quanta_per_us = q(1, 3);
    prices.discounts = vec![knot(0, Rational::ONE), knot(20, q(3, 2)), knot(100, q(3, 2))];
    let report = economics::run(&expanded, &selected, &delayed(), &prices).unwrap();
    let service = exposure(&report, &key("order", "load"), Component::Service);
    assert_eq!(service.value().quanta(), q(4, 3));
    assert_eq!(service.valued_at().factor(), q(13, 10));
    assert_eq!(service.liability_pv().quanta(), q(26, 15));
    reconciles(&report);
}

#[test]
fn cancellation_during_batching_finalizes_at_retention_without_a_load_hold_event() {
    let (expanded, selected) = one();
    let mut sim = scenario(60);
    sim.cancellations.push(Cancellation { pour: "order".into(), at: T(1) });
    let report = economics::run(&expanded, &selected, &sim, &contract(&expanded)).unwrap();
    let actual = &report.physical.loads[0].actual;
    assert_eq!((actual.batch, actual.depart, actual.back, actual.finish), (Some(T(0)), None, Some(T(2)), None));
    assert_eq!((report.physical.loads[0].status, report.physical.stopped_at), (Status::Retained, T(3)));
    assert!(!report.physical.events.iter().any(|event| {
        event.load.as_ref() == Some(&key("order", "load"))
            && matches!(event.kind, EventKind::Held | EventKind::Cancelled)
    }));
    assert_eq!(exposure(&report, &key("order", "load"), Component::Service).value().quanta(), q(10, 1));
    assert_eq!(exposure(&report, &key("order", "load"), Component::ReturnedMaterial).value().quanta(), q(16, 1));
    for outcome in &report.outcomes {
        assert!(outcome.finalized);
        assert_eq!(outcome.finalized_at, Some(T(3)));
        assert_eq!(report.physical.events[outcome.source_event.unwrap()].kind, EventKind::Retained);
    }
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(26, 1));
    assert_eq!(report.book.totals().cash().quanta(), 0);
    reconciles(&report);
}

#[test]
fn cancellation_after_discharge_started_preserves_delivery_and_releases_both_risks() {
    let (expanded, selected) = one();
    let mut sim = scenario(60);
    sim.cancellations.push(Cancellation { pour: "order".into(), at: T(5) });
    let report = economics::run(&expanded, &selected, &sim, &contract(&expanded)).unwrap();
    assert_eq!(report.physical.loads[0].actual.discharge, Some(T(4)));
    assert_eq!(report.physical.loads[0].actual.finish, Some(T(8)));
    assert_eq!((report.physical.delivered_yd3, report.physical.retained_yd3), (8, 0));
    assert!(report.physical.events.iter().any(|event| event.kind == EventKind::OrderCancelled && event.at == T(5)));
    assert!(report.book.exposures().all(|exposure| exposure.state() == ExposureState::Released));
    for outcome in &report.outcomes {
        assert!(outcome.finalized);
        assert_eq!(outcome.finalized_at, Some(T(8)));
        assert_eq!(report.physical.events[outcome.source_event.unwrap()].kind, EventKind::Discharged);
    }
    assert_eq!(report.book.totals().release_pv().quanta(), q(-105, 1));
    assert_eq!(report.book.totals().open_liability_pv().quanta(), Rational::ZERO);
    assert_eq!(report.book.totals().cash().quanta(), 0);
    reconciles(&report);
}

fn execution_tickets(
    expanded: &Expanded,
    contact: fconc_core::dispatch::tickets::Contact,
) -> fconc_core::dispatch::simulation::tickets::TicketSet {
    use fconc_core::conduct::{ClockAnchor, DischargeTerm, TermSource};
    use fconc_core::dispatch::simulation::tickets::Ticket;
    use fconc_core::dispatch::tickets::Assessment;
    use fconc_core::ids::{IdMint, RuleEdition};
    let mut mint = IdMint::new(1).unwrap();
    let edition = mint.mint::<RuleEdition>().unwrap();
    let term = DischargeTerm::new(
        TermSource::Purchaser,
        edition,
        Interval::new(T(0), T(100)).unwrap(),
        ClockAnchor::FirstContact,
        Some(1),
        None,
    )
    .unwrap();
    let mut tickets = BTreeMap::new();
    for pour in &expanded.instance.pours {
        for load in &pour.loads {
            tickets.insert(
                key(&pour.id, &load.id),
                Ticket {
                    term,
                    edition: "C94-21".into(),
                    assessment: Assessment::Start,
                    contact,
                    readings: None,
                    release_forecast: None,
                },
            );
        }
    }
    tickets
}

#[test]
fn ticket_release_refusal_prices_only_actual_unserved_and_retained_outcomes() {
    use fconc_core::dispatch::simulation::tickets::Stage;
    use fconc_core::dispatch::tickets::Contact;
    let (expanded, selected) = one();
    // Nominal discharge at 4 is exactly one minute after fixed first contact.
    let tickets = execution_tickets(&expanded, Contact::Observed(T(-59_999_996)));
    let mut sim = scenario(60);
    sim.delays.insert(key("order", "load"), Delays { batching: Span(1), ..Delays::default() });
    let checked = economics::run_with_tickets(&expanded, &selected, &sim, &tickets, &contract(&expanded)).unwrap();
    let report = &checked.economic;
    assert_eq!(checked.checks.len(), 1);
    let check = &checked.checks[0];
    assert_eq!(check.stage, Stage::Release);
    assert_eq!(check.result.unwrap_err().code, fconc_core::refusal::RefusalCode::LoadPastSpecAge);
    let source = &report.physical.events[check.event_index];
    assert_eq!((source.kind, source.at), (EventKind::Held, T(3)));
    assert_eq!((report.physical.delivered_yd3, report.physical.retained_yd3), (0, 8));
    assert_eq!(report.physical.loads[0].actual.depart, None);
    assert_eq!(report.physical.loads[0].actual.ready, None);
    let service = report.outcomes.iter().find(|v| v.component == Component::Service).unwrap();
    assert_eq!(service.source_event, Some(check.event_index));
    assert_eq!(service.finalized_at, Some(T(3)));
    let material = report.outcomes.iter().find(|v| v.component == Component::ReturnedMaterial).unwrap();
    assert_eq!(report.physical.events[material.source_event.unwrap()].kind, EventKind::Retained);
    assert_eq!(exposure(report, &key("order", "load"), Component::Service).value().quanta(), q(40, 1));
    assert_eq!(exposure(report, &key("order", "load"), Component::ReturnedMaterial).value().quanta(), q(16, 1));
    assert_eq!(report.book.exposures().count(), 2, "no extra loss component is created for refusing a gate");
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(56, 1));
    assert_eq!(report.book.totals().cash().quanta(), 0);
    reconciles(report);
}

#[test]
fn actual_lateness_after_a_valid_release_preserves_material_and_economic_identity() {
    use fconc_core::dispatch::simulation::tickets::Stage;
    use fconc_core::dispatch::tickets::Contact;
    let (expanded, selected) = one();
    let tickets = execution_tickets(&expanded, Contact::Observed(T(-59_999_996)));
    let mut sim = scenario(60);
    sim.delays.insert(key("order", "load"), Delays { outbound: Span(1), ..Delays::default() });
    let checked = economics::run_with_tickets(&expanded, &selected, &sim, &tickets, &contract(&expanded)).unwrap();
    let report = &checked.economic;
    assert_eq!(checked.checks.len(), 2);
    assert_eq!(checked.checks[0].stage, Stage::Release);
    assert_eq!(checked.checks[0].assessment_at, T(4), "realized delay must not leak into the release forecast");
    assert!(checked.checks[0].result.is_ok());
    assert_eq!(checked.checks[1].stage, Stage::Discharge);
    assert_eq!(checked.checks[1].at, T(5));
    assert_eq!(checked.checks[1].result.unwrap_err().code, fconc_core::refusal::RefusalCode::DischargeTermUnmet);
    assert!(!report.physical.events.iter().any(|event| event.kind == EventKind::Discharged));
    assert_eq!(report.physical.loads[0].status, Status::Retained);
    assert_eq!(report.physical.loads[0].actual.finish, None);
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(56, 1));
    let service = report.outcomes.iter().find(|v| v.component == Component::Service).unwrap();
    assert_eq!(service.source_event, Some(checked.checks[1].event_index));
    reconciles(report);
}

#[test]
fn an_actual_pump_queue_keeps_rejected_volume_out_of_delivered_outcomes() {
    use fconc_core::dispatch::simulation::tickets::Stage;
    use fconc_core::dispatch::tickets::Contact;
    let (expanded, selected) = fixture(&[("alpha", "load", "A", 0, 8, 0), ("beta", "load", "B", 2, 7, 2)]);
    let mut tickets = execution_tickets(&expanded, Contact::FreshBatchStart);
    tickets.get_mut(&key("beta", "load")).unwrap().contact = Contact::Observed(T(-59_999_990));
    let mut sim = scenario(60);
    sim.delays.insert(key("alpha", "load"), Delays { outbound: Span(4), ..Delays::default() });
    let checked = economics::run_with_tickets(&expanded, &selected, &sim, &tickets, &contract(&expanded)).unwrap();
    let report = &checked.economic;
    let checks: Vec<_> = checked.checks.iter().filter(|check| check.load == key("beta", "load")).collect();
    assert_eq!(checks.len(), 2);
    assert!(checks[0].result.is_ok());
    assert_eq!(checks[0].assessment_at, T(8));
    assert_eq!((checks[1].stage, checks[1].at), (Stage::Discharge, T(12)));
    assert!(checks[1].result.is_err());
    assert_eq!((report.physical.delivered_yd3, report.physical.retained_yd3), (8, 7));
    assert_eq!(exposure(report, &key("alpha", "load"), Component::Service).value().quanta(), q(12, 1));
    assert_eq!(exposure(report, &key("beta", "load"), Component::Service).value().quanta(), q(40, 1));
    assert_eq!(exposure(report, &key("beta", "load"), Component::ReturnedMaterial).value().quanta(), q(14, 1));
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(66, 1));
    reconciles(report);
}

#[test]
fn successful_checks_do_not_create_extra_exposures_or_change_contractual_postings() {
    use fconc_core::dispatch::tickets::Contact;
    let (expanded, selected) = one();
    let sim = scenario(60);
    let economic_contract = contract(&expanded);
    let plain = economics::run(&expanded, &selected, &sim, &economic_contract).unwrap();
    let checked = economics::run_with_tickets(
        &expanded,
        &selected,
        &sim,
        &execution_tickets(&expanded, Contact::FreshBatchStart),
        &economic_contract,
    )
    .unwrap();
    assert_eq!(checked.checks.len(), 2);
    assert!(checked.checks.iter().all(|check| check.result.is_ok()));
    assert_eq!(plain.physical.delivered_yd3, checked.economic.physical.delivered_yd3);
    assert_eq!(service_ids(&plain), service_ids(&checked.economic));
    assert_eq!(
        plain.postings.iter().map(|p| p.event.clone()).collect::<Vec<_>>(),
        checked.economic.postings.iter().map(|p| p.event.clone()).collect::<Vec<_>>()
    );
    assert_eq!(plain.book.exposures().count(), checked.economic.book.exposures().count());
    reconciles(&checked.economic);
}

#[test]
fn a_cutoff_after_refusal_keeps_material_unresolved_and_same_tick_cash_deferred() {
    use fconc_core::dispatch::tickets::Contact;
    let (expanded, selected) = one();
    let tickets = execution_tickets(&expanded, Contact::Observed(T(-59_999_996)));
    let mut sim = scenario(60);
    sim.delays.insert(key("order", "load"), Delays { batching: Span(1), ..Delays::default() });
    let mut economic_contract = contract(&expanded);
    let full = economics::run_with_tickets(&expanded, &selected, &sim, &tickets, &economic_contract).unwrap();
    let check = &full.checks[0];
    sim.max_events = check.event_index + 1;
    economic_contract.payments.push(payment("same-tick-held-service", Component::Service, check.at.0, 40));
    let partial = economics::run_with_tickets(&expanded, &selected, &sim, &tickets, &economic_contract).unwrap();
    let report = &partial.economic;
    assert_eq!(report.physical.stop, Stop::EventLimit);
    assert_eq!(partial.checks.len(), 1);
    assert!(partial.checks[0].result.is_err());
    assert_eq!(report.physical.retained_yd3, 8);
    assert!(!report.physical.events.iter().any(|event| event.kind == EventKind::Retained));
    let material = report.outcomes.iter().find(|v| v.component == Component::ReturnedMaterial).unwrap();
    assert!(!material.finalized);
    assert_eq!(exposure(report, &key("order", "load"), Component::ReturnedMaterial).value().quanta(), q(5, 1));
    assert_eq!(report.book.totals().open_liability_pv().quanta(), q(45, 1));
    assert_eq!(report.deferred_payments.len(), 1);
    assert!(report.applied_payments.is_empty());
    assert_eq!(report.book.totals().cash().quanta(), 0);
    reconciles(report);
}

#[test]
fn settling_a_ticket_refusal_never_clears_the_concrete_from_its_truck() {
    use fconc_core::dispatch::tickets::Contact;
    let (expanded, selected) = one();
    let tickets = execution_tickets(&expanded, Contact::Observed(T(-59_999_996)));
    let mut sim = scenario(60);
    sim.delays.insert(key("order", "load"), Delays { batching: Span(1), ..Delays::default() });
    let mut economic_contract = contract(&expanded);
    economic_contract.payments = vec![
        payment("held-service-paid", Component::Service, 5, 40),
        payment("held-material-paid", Component::ReturnedMaterial, 5, 16),
    ];
    let checked = economics::run_with_tickets(&expanded, &selected, &sim, &tickets, &economic_contract).unwrap();
    let report = &checked.economic;
    assert_eq!(report.book.totals().cash().quanta(), 56);
    assert_eq!(report.book.totals().open_liability_pv().quanta(), Rational::ZERO);
    assert_eq!(report.applied_payments.len(), 2);
    assert_eq!(report.physical.loads[0].status, Status::Retained);
    assert_eq!(report.physical.loads[0].actual.ready, None);
    assert_eq!(report.physical.retained_yd3, 8);
    reconciles(report);
}

#[test]
fn economic_prices_cannot_change_or_bypass_ticket_admission() {
    use fconc_core::dispatch::tickets::Contact;
    let (expanded, selected) = one();
    let tickets = execution_tickets(&expanded, Contact::Observed(T(-59_999_996)));
    let mut sim = scenario(60);
    sim.delays.insert(key("order", "load"), Delays { outbound: Span(1), ..Delays::default() });
    let cheap = contract(&expanded);
    let mut expensive = cheap.clone();
    expensive.terms.get_mut(&key("order", "load")).unwrap().unserved_quanta = q(4_000_000, 1);
    expensive.terms.get_mut(&key("order", "load")).unwrap().return_quanta_per_yd3 = q(200_000, 1);
    let a = economics::run_with_tickets(&expanded, &selected, &sim, &tickets, &cheap).unwrap();
    let b = economics::run_with_tickets(&expanded, &selected, &sim, &tickets, &expensive).unwrap();
    assert_eq!(a.economic.physical.events, b.economic.physical.events);
    assert_eq!(service_ids(&a.economic), service_ids(&b.economic));
    assert_eq!(a.checks.len(), b.checks.len());
    for (left, right) in a.checks.iter().zip(&b.checks) {
        assert_eq!(
            (left.stage, left.at, left.event_index, left.result),
            (right.stage, right.at, right.event_index, right.result)
        );
    }
    assert_ne!(a.economic.book.totals().open_liability_pv(), b.economic.book.totals().open_liability_pv());
    reconciles(&a.economic);
    reconciles(&b.economic);
}

#[test]
fn missing_ticket_evidence_cannot_be_replaced_by_a_priced_unserved_outcome() {
    let (expanded, selected) = one();
    let result =
        economics::run_with_tickets(&expanded, &selected, &scenario(60), &BTreeMap::new(), &contract(&expanded));
    assert_eq!(result.unwrap_err().code, fconc_core::refusal::RefusalCode::DischargeTermUnmet);
}
