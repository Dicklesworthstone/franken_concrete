//! New returned loads enter through conserved identified receipts without rewriting the opening boundary.
use fconc_core::conduct::LoadReading;
use fconc_core::econ::{ExactMoney, MonetaryBasis};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::{
    Addition, Amount, Authority, Book, Event, LotStatus, OpeningLot, Operation, Purpose, ReturnReason, SourceAuthority,
};
use fconc_core::time::{ConcreteTime as T, Interval};
use fconc_core::units::Rational;

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn amount(mass: i128, water: i128) -> Amount {
    Amount { mass_ug: mass, physical_water_ug: water }
}

fn cost(quanta: i128) -> ExactMoney {
    ExactMoney::from_quanta(Rational::integer(quanta), basis())
}

fn source(id: &str, load: &str, truck: &str, at: i64) -> OpeningLot {
    OpeningLot {
        id: id.into(),
        source_load: load.into(),
        source_ticket: format!("ticket-{load}"),
        job: format!("job-{load}"),
        truck: truck.into(),
        source_mass_ug: 2000,
        amount: amount(1000, 100),
        density_kg_m3: Rational::integer(2400),
        density_evidence: "measured-density".into(),
        first_contact: T(0),
        reading: LoadReading { at: T(at), revolutions: Some(10) },
        fresh_until: T(1000),
        max_revolutions: Some(300),
        freshness_evidence: "original-material-ceiling".into(),
        reason: ReturnReason::Leftover,
        source_evidence: "measured-retained-material".into(),
        scm_lots: vec!["original-scm".into()],
        additions: vec![Addition {
            id: format!("included-water-{load}"),
            at: T(at),
            amount: amount(10, 10),
            evidence: "already-contained-water".into(),
        }],
        reuse_authority: Some(SourceAuthority {
            id: format!("source-permission-{load}"),
            source_load: load.into(),
            valid: Interval::new(T(0), T(10_000)).unwrap(),
            evidence: "source-permission".into(),
        }),
        carrying_cost: cost(50),
    }
}

fn receive(id: &str, at: i64, lot: OpeningLot) -> Event {
    Event { id: id.into(), at: T(at), operation: Operation::Receive { lot: Box::new(lot) } }
}

fn advance(book: &mut Book, id: &str, at: i64) {
    book.apply(Event { id: id.into(), at: T(at), operation: Operation::Advance }).unwrap().outcome.unwrap();
}

fn transfer(book: &mut Book, id: &str, lot: &str, child: &str, at: i64, purpose: Purpose) -> Event {
    let root = book.source(&book.lots()[lot].root).unwrap();
    Event {
        id: id.into(),
        at: T(at),
        operation: Operation::Transfer {
            lot: lot.into(),
            child: child.into(),
            purpose,
            destination: "receiver".into(),
            authority: Some(Authority {
                id: format!("permit-{id}"),
                source_load: root.source_load.clone(),
                purpose,
                destination: "receiver".into(),
                valid: Interval::new(T(0), T(10_000)).unwrap(),
                max_mass_ug: 2000,
                evidence: "receiver-permit".into(),
            }),
            revolutions: Some(20),
            charge: None,
            wash_water: None,
        },
    }
}

#[test]
fn received_load_has_its_own_inflow_and_preserves_all_original_source_evidence() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    let declaration = source("returned", "load-1", "truck", 10);
    let receipt = book.apply(receive("capture", 10, declaration.clone())).unwrap().outcome.unwrap();
    assert!(receipt.consumed.is_empty());
    assert_eq!(receipt.created, ["returned"]);
    let intake = receipt.received.unwrap();
    assert_eq!(
        (intake.lot.as_str(), intake.source_load.as_str(), intake.truck.as_str()),
        ("returned", "load-1", "truck")
    );
    assert_eq!(intake.job, "job-load-1");
    assert_eq!(intake.amount, amount(1000, 100));
    assert_eq!(intake.carrying_cost, cost(50));
    assert!(book.opening().is_empty());
    assert_eq!(book.received()["returned"], declaration);
    assert_eq!(book.source("returned"), Some(&declaration));
    assert_eq!(book.sources().count(), 1);
    let lot = &book.lots()["returned"];
    assert_eq!(lot.parent, None);
    assert_eq!(lot.created_by.as_deref(), Some("capture"));
    assert_eq!((lot.created_at, lot.first_contact, lot.fresh_until), (T(10), T(0), T(1000)));
    assert_eq!(lot.reading, declaration.reading);
    assert_eq!(book.age("returned").unwrap().0, 10);
    let balances = book.balance().unwrap();
    assert_eq!(balances.opening, amount(0, 0));
    assert_eq!(balances.received, amount(1000, 100));
    assert_eq!(balances.active, balances.received);
    assert_eq!(balances.terminal, amount(0, 0));
    assert_eq!(balances.opening_cost, cost(0));
    assert_eq!(balances.received_cost, cost(50));
    assert_eq!(balances.active_cost, cost(50));
    assert_eq!(balances.incurred_cost, cost(0));
    book.check_intake_history().unwrap();
}

#[test]
fn new_intake_never_rewrites_opening_mass_water_or_cost() {
    let original = source("opening", "old-load", "old-truck", 1);
    let mut book = Book::new(T(1), basis(), vec![original.clone()]).unwrap();
    book.apply(receive("new-return", 10, source("new", "new-load", "new-truck", 10))).unwrap().outcome.unwrap();
    assert_eq!(book.opening().len(), 1);
    assert_eq!(book.opening()["opening"], original);
    let balances = book.balance().unwrap();
    assert_eq!(balances.opening, amount(1000, 100));
    assert_eq!(balances.received, amount(1000, 100));
    assert_eq!(balances.active, amount(2000, 200));
    assert_eq!(balances.opening_cost, cost(50));
    assert_eq!(balances.received_cost, cost(50));
    assert_eq!(balances.active_cost, cost(100));
}

#[test]
fn exact_retries_do_not_duplicate_source_quantity_cost_or_event_effects() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    let event = receive("capture", 10, source("returned", "load", "truck", 10));
    let first = book.apply(event.clone()).unwrap();
    let balance = book.balance().unwrap();
    advance(&mut book, "later-observation", 20);
    let retry = book.apply(event).unwrap();
    assert!(retry.replayed);
    assert_eq!(retry.observed_at, T(20));
    assert_eq!(retry.outcome, first.outcome);
    assert_eq!(book.received().len(), 1);
    assert_eq!(book.balance().unwrap(), balance);
    assert!(!book.has_failed_receives());
}

#[test]
fn event_id_cannot_be_reused_for_a_different_received_source() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    book.apply(receive("capture", 10, source("returned", "load", "truck", 10))).unwrap().outcome.unwrap();
    let error = book.apply(receive("capture", 10, source("other", "other-load", "other-truck", 10))).unwrap_err();
    assert_eq!(error.code, RefusalCode::IdReuse);
    assert_eq!(book.received().len(), 1);
    assert_eq!(book.balance().unwrap().received, amount(1000, 100));
}

#[test]
fn a_source_load_cannot_be_received_again_through_a_new_lot_or_truck_alias() {
    for from_opening in [false, true] {
        let original = source("root", "load", "truck", 1);
        let mut book = Book::new(T(1), basis(), if from_opening { vec![original.clone()] } else { vec![] }).unwrap();
        if !from_opening {
            book.apply(receive("first", 1, original)).unwrap().outcome.unwrap();
        }
        let before = book.balance().unwrap();
        let rejected = book.apply(receive("second", 10, source("alias", "load", "other-truck", 10))).unwrap();
        assert_eq!(rejected.outcome.unwrap_err().code, RefusalCode::IdReuse);
        assert_eq!(book.balance().unwrap(), before);
        assert!(!book.lots().contains_key("alias"));
        assert!(book.has_failed_receives());
        assert_eq!(book.check_intake_history().unwrap_err().code, RefusalCode::InfeasibleAction);
    }
}

#[test]
fn terminal_handoff_does_not_restore_a_source_load_intake_allowance() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    book.apply(receive("first", 10, source("returned", "load", "truck", 10))).unwrap().outcome.unwrap();
    let reclaim = transfer(&mut book, "reclaim", "returned", "terminal", 20, Purpose::Reclaim);
    book.apply(reclaim).unwrap().outcome.unwrap();
    assert!(book.occupied_trucks().unwrap().is_empty());
    let error =
        book.apply(receive("recapture", 30, source("new-alias", "load", "truck", 30))).unwrap().outcome.unwrap_err();
    assert_eq!(error.code, RefusalCode::IdReuse);
    let balances = book.balance().unwrap();
    assert_eq!(balances.received, amount(1000, 100));
    assert_eq!(balances.terminal, amount(1000, 100));
    assert_eq!(balances.active, amount(0, 0));
}

#[test]
fn uncleared_expired_stock_blocks_a_different_source_on_the_same_truck() {
    let mut original = source("old", "old-load", "truck", 1);
    original.fresh_until = T(2);
    let mut book = Book::new(T(1), basis(), vec![original]).unwrap();
    let error = book
        .apply(receive("mix-unmodeled-loads", 10, source("new", "new-load", "truck", 10)))
        .unwrap()
        .outcome
        .unwrap_err();
    assert_eq!(error.code, RefusalCode::CapacityDoubleAllocated);
    assert_eq!(book.lots().len(), 1);
    assert_eq!(book.balance().unwrap().received, amount(0, 0));
    assert_eq!(book.occupied_trucks().unwrap()["truck"], 1000);
}

#[test]
fn a_cleared_truck_can_receive_a_new_load_with_an_independent_original_clock() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    book.apply(receive("first", 10, source("old", "old-load", "truck", 10))).unwrap().outcome.unwrap();
    let reclaim = transfer(&mut book, "reclaim", "old", "old-terminal", 20, Purpose::Reclaim);
    book.apply(reclaim).unwrap().outcome.unwrap();
    let mut new = source("new", "new-load", "truck", 30);
    new.first_contact = T(25);
    new.reading.revolutions = Some(2);
    book.apply(receive("second", 30, new)).unwrap().outcome.unwrap();
    book.apply(Event {
        id: "new-observation".into(),
        at: T(31),
        operation: Operation::Observe { lot: "new".into(), revolutions: 3 },
    })
    .unwrap()
    .outcome
    .unwrap();
    assert_eq!(book.lots()["new"].first_contact, T(25));
    assert_eq!(book.lots()["new"].reading.revolutions, Some(3));
    assert_eq!(book.lots()["old-terminal"].first_contact, T(0));
    assert_eq!(book.lots()["old-terminal"].reading.revolutions, Some(20));
    assert_eq!(book.received().len(), 2);
    let balances = book.balance().unwrap();
    assert_eq!(balances.received, amount(2000, 200));
    assert_eq!(balances.active, amount(1000, 100));
    assert_eq!(balances.terminal, amount(1000, 100));
    assert_eq!(balances.received_cost, cost(100));
    assert_eq!(balances.active_cost, cost(50));
    assert_eq!(balances.terminal_cost, cost(50));
    book.check_intake_history().unwrap();
}

#[test]
fn expired_material_is_received_but_its_original_age_still_blocks_fresh_reuse() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    let mut lot = source("expired", "load", "truck", 10);
    lot.fresh_until = T(5);
    book.apply(receive("physical-return", 10, lot)).unwrap().outcome.unwrap();
    assert_eq!(book.age("expired").unwrap().0, 10);
    let fresh = transfer(&mut book, "fresh-reuse", "expired", "must-not-exist", 11, Purpose::FreshReuse);
    assert_eq!(book.apply(fresh).unwrap().outcome.unwrap_err().code, RefusalCode::LoadPastSpecAge);
    assert!(!book.lots().contains_key("must-not-exist"));
    assert_eq!(book.balance().unwrap().active, amount(1000, 100));
    assert_eq!(book.balance().unwrap().terminal, amount(0, 0));
    assert!(!book.has_failed_receives());
    book.check_intake_history().unwrap();
}

#[test]
fn missing_reuse_authority_records_quarantined_custody_instead_of_losing_the_return() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    let mut lot = source("quarantined", "load", "truck", 10);
    lot.reuse_authority = None;
    book.apply(receive("physical-return", 10, lot)).unwrap().outcome.unwrap();
    assert_eq!(book.lots()["quarantined"].status, LotStatus::Quarantined);
    assert_eq!(book.occupied_trucks().unwrap()["truck"], 1000);
    let reclaim = transfer(&mut book, "cleanup", "quarantined", "terminal", 20, Purpose::Reclaim);
    book.apply(reclaim).unwrap().outcome.unwrap();
    assert!(book.occupied_trucks().unwrap().is_empty());
}

#[test]
fn refused_receives_leave_no_partial_material_or_quota_but_block_completeness_claims() {
    for invalid_water in [false, true] {
        let mut book = Book::new(T(0), basis(), vec![]).unwrap();
        let mut lot = source("bad", "load", "truck", 10);
        if invalid_water {
            lot.amount.physical_water_ug = 1001;
        } else {
            lot.source_mass_ug = 999;
        }
        let event = receive("invalid-receipt", 10, lot);
        let first = book.apply(event.clone()).unwrap();
        assert_eq!(first.outcome.as_ref().unwrap_err().code, RefusalCode::ConservationViolation);
        assert_eq!(book.clock(), T(10));
        assert!(book.opening().is_empty());
        assert!(book.received().is_empty());
        assert!(book.lots().is_empty());
        assert_eq!(book.balance().unwrap().received, amount(0, 0));
        assert!(book.has_failed_receives());
        assert_eq!(book.check_intake_history().unwrap_err().code, RefusalCode::InfeasibleAction);
        let retry = book.apply(event).unwrap();
        assert!(retry.replayed);
        assert_eq!(retry.outcome, first.outcome);
        advance(&mut book, "later", 20);
        assert!(book.has_failed_receives());
        // Refusal did not spend an intake allowance, but a later accepted observation cannot erase
        // the earlier unresolved one. The invalid proposed transcript must be corrected explicitly.
        book.apply(receive("corrected", 20, source("good", "load", "truck", 20))).unwrap().outcome.unwrap();
        assert_eq!(book.balance().unwrap().received, amount(1000, 100));
        assert!(book.check_intake_history().is_err());
    }
}

#[test]
fn source_chronology_and_included_additions_are_checked_at_the_receipt_time() {
    for future_reading in [false, true] {
        let mut book = Book::new(T(0), basis(), vec![]).unwrap();
        let mut lot = source("invalid", "load", "truck", 10);
        if future_reading {
            lot.reading.at = T(11);
        } else {
            lot.additions[0].at = T(11);
        }
        let error = book.apply(receive("capture", 10, lot)).unwrap().outcome.unwrap_err();
        assert_eq!(
            error.code,
            if future_reading { RefusalCode::DischargeTermUnmet } else { RefusalCode::InfeasibleAction }
        );
        assert!(book.received().is_empty());
        assert!(book.lots().is_empty());
        assert!(book.has_failed_receives());
    }
}

#[test]
fn received_root_cannot_reuse_a_terminal_child_identity() {
    let mut book = Book::new(T(0), basis(), vec![]).unwrap();
    book.apply(receive("first", 10, source("old", "old-load", "truck", 10))).unwrap().outcome.unwrap();
    let reclaim = transfer(&mut book, "cleanup", "old", "occupied-name", 20, Purpose::Reclaim);
    book.apply(reclaim).unwrap().outcome.unwrap();
    let error = book
        .apply(receive("alias", 30, source("occupied-name", "new-load", "truck", 30)))
        .unwrap()
        .outcome
        .unwrap_err();
    assert_eq!(error.code, RefusalCode::IdReuse);
    assert_eq!(book.received().len(), 1);
    assert_eq!(book.balance().unwrap().terminal, amount(1000, 100));
}

#[test]
fn backdated_receive_is_recorded_as_unresolved_and_cannot_mint_material() {
    let mut book = Book::new(T(20), basis(), vec![]).unwrap();
    let error = book
        .apply(receive("late-old-receipt", 10, source("return", "load", "truck", 10)))
        .unwrap()
        .outcome
        .unwrap_err();
    assert_eq!(error.code, RefusalCode::TimeOverflow);
    assert_eq!(book.clock(), T(20));
    assert!(book.received().is_empty());
    assert!(book.check_intake_history().is_err());
}

#[test]
fn the_source_provenance_bound_counts_opening_and_received_roots_together() {
    let opening = (0..fconc_core::returns::MAX_SOURCE_LOTS - 1)
        .map(|i| source(&format!("root-{i}"), &format!("load-{i}"), &format!("truck-{i}"), 1))
        .collect();
    let mut book = Book::new(T(1), basis(), opening).unwrap();
    book.apply(receive("last-source", 10, source("last", "last-load", "last-truck", 10))).unwrap().outcome.unwrap();
    assert_eq!(book.sources().count(), fconc_core::returns::MAX_SOURCE_LOTS);
    let before = book.balance().unwrap();
    let error = book
        .apply(receive("over-limit", 20, source("extra", "extra-load", "extra-truck", 20)))
        .unwrap()
        .outcome
        .unwrap_err();
    assert_eq!(error.code, RefusalCode::InfeasibleAction);
    assert!(!book.lots().contains_key("extra"));
    assert_eq!(book.balance().unwrap(), before);
    assert!(book.has_failed_receives());
}
