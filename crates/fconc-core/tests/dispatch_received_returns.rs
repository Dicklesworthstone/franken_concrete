//! Newly received and unresolved returned-load observations participate in the actual dispatch custody gate.
use fconc_core::conduct::LoadReading;
use fconc_core::dispatch::returns::{audit, prepare};
use fconc_core::dispatch::routes::{Counts, Expanded, Trace};
use fconc_core::dispatch::{Instance, Kind, Load, Pour, Trip, plan};
use fconc_core::econ::{ExactMoney, MonetaryBasis};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::{Amount, Authority, Book, Event, OpeningLot, Operation, Purpose, ReturnReason};
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::Rational;
use std::collections::BTreeMap;

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn source(truck: &str) -> OpeningLot {
    OpeningLot {
        id: "return".into(),
        source_load: "original-load".into(),
        source_ticket: "original-ticket".into(),
        job: "original-job".into(),
        truck: truck.into(),
        source_mass_ug: 2000,
        amount: Amount { mass_ug: 1000, physical_water_ug: 100 },
        density_kg_m3: Rational::integer(2400),
        density_evidence: "measured-density".into(),
        first_contact: T(0),
        reading: LoadReading { at: T(10), revolutions: Some(10) },
        fresh_until: T(5),
        max_revolutions: Some(5),
        freshness_evidence: "original-limit".into(),
        reason: ReturnReason::PastTerm,
        source_evidence: "measured-arrival".into(),
        scm_lots: vec![],
        additions: vec![],
        reuse_authority: None,
        carrying_cost: ExactMoney::from_quanta(Rational::integer(50), basis()),
    }
}

fn receive(book: &mut Book, source: OpeningLot) -> fconc_core::returns::Application {
    book.apply(Event { id: "receive".into(), at: T(10), operation: Operation::Receive { lot: Box::new(source) } })
        .unwrap()
}

fn reclaim(book: &mut Book) {
    book.apply(Event {
        id: "clear".into(),
        at: T(20),
        operation: Operation::Transfer {
            lot: "return".into(),
            child: "terminal".into(),
            purpose: Purpose::Reclaim,
            destination: "processor".into(),
            authority: Some(Authority {
                id: "permit".into(),
                source_load: "original-load".into(),
                purpose: Purpose::Reclaim,
                destination: "processor".into(),
                valid: Interval::new(T(0), T(1000)).unwrap(),
                max_mass_ug: 1000,
                evidence: "supplied-permit".into(),
            }),
            revolutions: Some(20),
            charge: None,
            wash_water: None,
        },
    })
    .unwrap()
    .outcome
    .unwrap();
}

fn expanded(as_of: i64) -> Expanded {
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
                id: "new-order".into(),
                pump: "pump".into(),
                window: Interval::new(T(0), T(1000)).unwrap(),
                max_gap_us: None,
                loads: vec![Load {
                    id: "new-load".into(),
                    volume_yd3: 8,
                    alternatives: vec![Trip {
                        id: "future".into(),
                        plant: "plant".into(),
                        truck: "truck".into(),
                        batch: T(100),
                        depart: T(102),
                        discharge: T(112),
                        finish: T(115),
                        returned: T(130),
                    }],
                }],
            }],
        },
        traces: vec![vec![vec![Trace {
            ticket: None,
            route: "road".into(),
            arrived: T(112),
            added_hold: Span(0),
            washed: T(116),
            back: T(126),
        }]]],
        counts: Counts { generated: 1, ..Counts::default() },
    }
}

#[test]
fn a_new_expired_return_blocks_future_batching_until_a_complete_handoff() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    assert_eq!(audit(&expanded(0), &book).unwrap().admitted, 1);
    receive(&mut book, source("truck")).outcome.unwrap();
    let report = audit(&expanded(10), &book).unwrap();
    assert_eq!((report.admitted, report.withheld), (0, 1));
    assert_eq!(report.candidates[0].refusal, Some(RefusalCode::CapacityDoubleAllocated));
    assert_eq!(report.custody["truck"].lots[0].source_load, "original-load");
    assert_eq!(report.custody["truck"].lots[0].first_contact, T(0));
    let prepared = prepare(&expanded(10), &book, None).unwrap();
    let (qualified, _) = prepared.qualify(expanded(10)).unwrap();
    assert_eq!(plan(&qualified.instance).unwrap().volume_yd3, 0);
    reclaim(&mut book);
    let prepared = prepare(&expanded(20), &book, None).unwrap();
    let (qualified, _) = prepared.qualify(expanded(20)).unwrap();
    assert_eq!(plan(&qualified.instance).unwrap().volume_yd3, 8);
    assert_eq!(book.balance().unwrap().received.mass_ug, 1000);
    assert_eq!(book.balance().unwrap().terminal.mass_ug, 1000);
}

#[test]
fn failed_receive_is_not_an_empty_inventory_certificate_for_either_gate_api() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    let mut lot = source("truck");
    lot.source_mass_ug = 1;
    assert!(receive(&mut book, lot).outcome.is_err());
    assert!(book.lots().is_empty());
    assert_eq!(book.balance().unwrap().received.mass_ug, 0);
    assert_eq!(audit(&expanded(10), &book).unwrap_err().code, RefusalCode::InfeasibleAction);
    assert_eq!(
        prepare(&expanded(10), &book, None).err().expect("unresolved intake").code,
        RefusalCode::InfeasibleAction
    );
    book.apply(Event { id: "later".into(), at: T(20), operation: Operation::Advance }).unwrap().outcome.unwrap();
    assert_eq!(audit(&expanded(20), &book).unwrap_err().code, RefusalCode::InfeasibleAction);
}

#[test]
fn received_source_trucks_remain_registered_even_after_their_material_is_terminal() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    receive(&mut book, source("unregistered")).outcome.unwrap();
    assert_eq!(audit(&expanded(10), &book).unwrap_err().code, RefusalCode::InfeasibleAction);
    reclaim(&mut book);
    assert!(book.occupied_trucks().unwrap().is_empty());
    assert_eq!(audit(&expanded(20), &book).unwrap_err().code, RefusalCode::InfeasibleAction);
}
