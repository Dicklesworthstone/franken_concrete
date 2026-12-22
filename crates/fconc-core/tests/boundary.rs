//! A group cannot repay more debt principal than it has drawn (plan §44.15, item 5; P4 §27.9).
use fconc_core::blake3::ContentHash;
use fconc_core::boundary::{CashEvent, EconomicBoundary, Entity, Flow, GroupLedger};
use fconc_core::econ::{DatedDiscount, MonetaryBasis};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;
use std::collections::BTreeMap;

const DAY: i64 = 86_400_000_000;
const PARENT: Entity = Entity(ContentHash([1; 32]));
const SUBSIDIARY: Entity = Entity(ContentHash([2; 32]));

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn dated(day: i64) -> DatedDiscount {
    DatedDiscount::new(ConcreteTime(day * DAY), Rational::ONE).unwrap()
}

fn ledger() -> GroupLedger {
    GroupLedger::new(ConcreteTime(0), dated(100), basis()).unwrap()
}

fn cash(day: i64, entity: Entity, flow: Flow, quanta: i128) -> CashEvent {
    CashEvent { dated: dated(day), entity, flow, amount: basis().money(quanta) }
}

fn debt(ledger: &GroupLedger) -> Rational {
    ledger.terminal(&BTreeMap::new()).unwrap().debt_outstanding.quanta()
}

#[test]
fn repaying_more_than_was_drawn_refuses_606_and_changes_nothing() {
    let mut group = ledger();
    group.record_cash(cash(1, PARENT, Flow::DebtDraw, 500)).unwrap();
    group.record_cash(cash(2, PARENT, Flow::DebtRepay, -200)).unwrap();
    let equity = group.value(EconomicBoundary::EquityValue, &BTreeMap::new()).unwrap();
    assert_eq!(group.record_cash(cash(3, PARENT, Flow::DebtRepay, -301)), Err(RefusalCode::InfeasibleAction));
    assert_eq!(debt(&group), Rational::integer(300));
    assert_eq!(group.value(EconomicBoundary::EquityValue, &BTreeMap::new()).unwrap(), equity);
    group.record_cash(cash(2, PARENT, Flow::Operating, 1)).expect("the refused payment did not move the last date");
    group.record_cash(cash(3, PARENT, Flow::DebtRepay, -300)).unwrap();
    assert_eq!(debt(&group), Rational::ZERO);
    assert_eq!(group.record_cash(cash(4, PARENT, Flow::DebtRepay, -1)), Err(RefusalCode::InfeasibleAction));
}

#[test]
fn a_repayment_with_no_draw_refuses_and_interest_does_not_reduce_principal() {
    assert_eq!(ledger().record_cash(cash(1, PARENT, Flow::DebtRepay, -1)), Err(RefusalCode::InfeasibleAction));
    let mut group = ledger();
    group.record_cash(cash(1, PARENT, Flow::DebtDraw, 500)).unwrap();
    group.record_cash(cash(2, PARENT, Flow::Interest, -40)).unwrap();
    group.record_cash(cash(3, PARENT, Flow::DebtRepay, -500)).unwrap();
    assert_eq!(debt(&group), Rational::ZERO);
}

/// The ledger holds the group's principal, so one member may repay what another drew.
#[test]
fn principal_is_the_groups_and_a_later_draw_allows_a_later_repayment() {
    let mut group = ledger();
    group.record_cash(cash(1, SUBSIDIARY, Flow::DebtDraw, 100)).unwrap();
    group.record_cash(cash(2, PARENT, Flow::DebtRepay, -100)).unwrap();
    assert_eq!(group.record_cash(cash(3, PARENT, Flow::DebtRepay, -50)), Err(RefusalCode::InfeasibleAction));
    group.record_cash(cash(3, PARENT, Flow::DebtDraw, 50)).unwrap();
    group.record_cash(cash(3, PARENT, Flow::DebtRepay, -50)).unwrap();
    assert_eq!(debt(&group), Rational::ZERO);
}
