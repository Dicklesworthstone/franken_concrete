//! Exact discounted-loss identities, economic identity and atomic lifecycle refusals.

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::econ::{
    CashClass, CashFlow, CashFlowId, DatedCause, DatedDiscount, EconomicEvent, ExactMoney, ExposureBook, ExposureId,
    ExposureKey, ExposureState, ExposureTransition, LossComponent, MonetaryBasis, PartyOrProject, PostingKind,
};
use fconc_core::money::{Currency, Money, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;

fn hash(label: &str) -> ContentHash {
    hash_bytes(label.as_bytes())
}

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn ratio(numerator: i128, denominator: i128) -> Rational {
    Rational::new(numerator, denominator).unwrap()
}

fn value(major: i128) -> ExactMoney {
    ExactMoney::from_major(Rational::integer(major), basis()).unwrap()
}

fn dated(at: i64, factor: Rational) -> DatedDiscount {
    DatedDiscount::new(ConcreteTime::from_micros(at), factor).unwrap()
}

fn key(component: LossComponent, project: &str) -> ExposureKey {
    ExposureKey::new(
        hash("mix-v1"),
        component,
        ConcreteTime::from_micros(0),
        ConcreteTime::from_micros(100),
        PartyOrProject::Project(hash(project)),
    )
    .unwrap()
}

fn event(at: i64, factor: Rational, cause: &str, transition: ExposureTransition) -> EconomicEvent {
    EconomicEvent::new(dated(at, factor), DatedCause::new(hash(cause), ConcreteTime::from_micros(at)), transition)
}

fn payment(id: &str, exposure: ExposureId, major: i128, at: i64, factor: Rational) -> CashFlow {
    CashFlow::new(
        CashFlowId::new(hash(id)),
        CashClass::Operating,
        value(major).to_money().unwrap(),
        dated(at, factor),
        hash("plant-entity"),
        exposure,
    )
    .unwrap()
}

fn recognize(book: &mut ExposureBook, key: ExposureKey, amount: i128, at: i64, factor: Rational) -> ExposureId {
    book.apply(event(
        at,
        factor,
        &format!("recognize-{at}-{:?}", key.component()),
        ExposureTransition::Recognize { key, value: value(amount) },
    ))
    .unwrap()
}

fn refusal(book: &mut ExposureBook, event: EconomicEvent, code: RefusalCode) {
    let before = book.clone();
    let error = book.apply(event).unwrap_err();
    assert_eq!(error.refusal_code(), code, "{error}");
    assert_eq!(*book, before, "every registry and total must survive a refused event unchanged");
}

fn major(amount: &ExactMoney) -> Rational {
    amount.major().unwrap()
}

#[test]
fn fx_disc_01_is_exact_2000_over_11_and_marks_never_become_cash() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let id = recognize(&mut book, key(LossComponent::Remediation, "project-a"), 100, 0, Rational::ONE);
    assert_eq!(book.totals().cash().quanta(), 0);
    assert_eq!(book.cash_flows().count(), 0);
    book.apply(event(
        10,
        ratio(10, 11),
        "actual-payment",
        ExposureTransition::Settle { exposure: id, cash: vec![payment("payment-1", id, 200, 10, ratio(10, 11))] },
    ))
    .unwrap();
    let totals = book.totals();
    assert_eq!(major(totals.recognized_pv()), Rational::integer(100));
    assert_eq!(major(totals.settlement_residual_pv()), ratio(900, 11));
    assert_eq!(major(totals.cash_pv()), ratio(2000, 11));
    assert_eq!(totals.cash_pv().quanta(), ratio(2_000_000_000, 11));
    assert_eq!(totals.cash_pv().to_money().unwrap_err().refusal_code(), RefusalCode::QuantizationUnreceipted);
    assert_eq!(totals.cash().quanta(), 200_000_000);
    assert_eq!(totals.open_liability_pv().quanta(), Rational::ZERO);
    assert_eq!(totals.reconciliation_residual().unwrap().quanta(), Rational::ZERO);
    // The old $100 now + $100 later convention would have produced the wrong 2100/11.
    assert_ne!(major(totals.accounted_pv().as_ref().unwrap()), ratio(2100, 11));
    assert_eq!(book.exposure(id).unwrap().state(), ExposureState::Settled);
    assert_eq!(book.cash_flows().count(), 1);
}

#[test]
fn recognition_date_without_new_information_does_not_change_npv() {
    let economic_key = key(LossComponent::Remediation, "project-a");
    let mut early = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let mut later = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let early_id = recognize(&mut early, economic_key.clone(), 100, 0, Rational::ONE);
    early
        .apply(event(
            10,
            ratio(10, 11),
            "time-passes",
            ExposureTransition::Remeasure { exposure: early_id, value: value(110) },
        ))
        .unwrap();
    let later_id = recognize(&mut later, economic_key, 110, 10, ratio(10, 11));
    assert_eq!(early_id, later_id, "recognition date is not part of economic identity");
    assert_eq!(early.totals().remeasurement_pv().quanta(), Rational::ZERO);
    assert_eq!(early.totals().open_liability_pv(), later.totals().open_liability_pv());
    for book in [&mut early, &mut later] {
        book.apply(event(
            20,
            ratio(100, 121),
            "payment",
            ExposureTransition::Settle {
                exposure: early_id,
                cash: vec![payment("payment", early_id, 200, 20, ratio(100, 121))],
            },
        ))
        .unwrap();
    }
    assert_eq!(early.totals().cash_pv(), later.totals().cash_pv());
    assert_eq!(major(early.totals().cash_pv()), ratio(20_000, 121));
    assert_eq!(early.totals().accounted_pv().unwrap(), later.totals().accounted_pv().unwrap());
}

#[test]
fn multi_project_chain_keeps_release_cash_and_open_liability_separate() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let repair_a = recognize(&mut book, key(LossComponent::Remediation, "project-a"), 100, 0, Rational::ONE);
    let delay = recognize(&mut book, key(LossComponent::Delay, "project-a"), 50, 0, Rational::ONE);
    let warranty = recognize(&mut book, key(LossComponent::Warranty, "project-a"), 25, 0, Rational::ONE);
    let repair_b = recognize(&mut book, key(LossComponent::Remediation, "project-b"), 80, 0, Rational::ONE);
    assert_ne!(repair_a, repair_b);
    for (id, amount) in [(repair_a, 150), (repair_b, 100)] {
        book.apply(event(
            5,
            ratio(20, 21),
            "low-breaks",
            ExposureTransition::Remeasure { exposure: id, value: value(amount) },
        ))
        .unwrap();
    }
    book.apply(event(5, ratio(20, 21), "schedule-recovered", ExposureTransition::Release { exposure: delay })).unwrap();
    assert_eq!(book.totals().cash().quanta(), 0, "neither low breaks nor release is payment");
    for (id, amount, cash_id) in [(repair_a, 200, "repair-a-paid"), (repair_b, 90, "repair-b-paid")] {
        book.apply(event(
            10,
            ratio(10, 11),
            cash_id,
            ExposureTransition::Settle { exposure: id, cash: vec![payment(cash_id, id, amount, 10, ratio(10, 11))] },
        ))
        .unwrap();
    }
    let totals = book.totals();
    assert_eq!(major(totals.recognized_pv()), Rational::integer(255));
    assert_eq!(major(totals.remeasurement_pv()), ratio(1220, 21));
    assert_eq!(major(totals.release_pv()), Rational::integer(-50));
    assert_eq!(major(totals.settlement_residual_pv()), ratio(5900, 231));
    assert_eq!(major(totals.cash_pv()), ratio(2900, 11));
    assert_eq!(major(totals.open_liability_pv()), Rational::integer(25));
    assert_eq!(major(&totals.accounted_pv().unwrap()), ratio(3175, 11));
    assert_eq!(totals.reconciliation_residual().unwrap().quanta(), Rational::ZERO);
    assert_eq!(book.exposure(warranty).unwrap().state(), ExposureState::Open);
    assert_eq!(book.exposure(delay).unwrap().state(), ExposureState::Released);
    let history = book.exposure(repair_a).unwrap().history();
    assert_eq!(history.len(), 3);
    assert_eq!(history[1].kind(), PostingKind::Remeasure);
    assert_eq!(history[1].cause().id(), hash("low-breaks"));
    assert_eq!(history[1].cause().at(), ConcreteTime::from_micros(5));
    assert!(history[1].cash_ids().is_empty());
}

#[test]
fn several_actual_payment_dates_are_discounted_independently() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let id = recognize(&mut book, key(LossComponent::Remediation, "project"), 100, 0, Rational::ONE);
    book.apply(event(
        20,
        ratio(100, 121),
        "final-invoice",
        ExposureTransition::Settle {
            exposure: id,
            cash: vec![payment("first", id, 110, 10, ratio(10, 11)), payment("last", id, 121, 20, ratio(100, 121))],
        },
    ))
    .unwrap();
    assert_eq!(major(book.totals().cash_pv()), Rational::integer(200));
    assert_eq!(book.totals().cash().quanta(), 231_000_000);
    assert_eq!(major(book.totals().settlement_residual_pv()), Rational::integer(100));
}

#[test]
fn duplicate_overlapping_and_closed_lifetimes_refuse_but_disjoint_scopes_work() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let original = key(LossComponent::Remediation, "project");
    let id = recognize(&mut book, original.clone(), 100, 0, Rational::ONE);
    refusal(
        &mut book,
        event(
            0,
            Rational::ONE,
            "second-break",
            ExposureTransition::Recognize { key: original.clone(), value: value(50) },
        ),
        RefusalCode::ExposureDoubleCounted,
    );
    let overlap = ExposureKey::new(
        hash("mix-v1"),
        LossComponent::Remediation,
        ConcreteTime::from_micros(50),
        ConcreteTime::from_micros(150),
        PartyOrProject::Project(hash("project")),
    )
    .unwrap();
    refusal(
        &mut book,
        event(0, Rational::ONE, "changed-period", ExposureTransition::Recognize { key: overlap, value: value(50) }),
        RefusalCode::ExposureDoubleCounted,
    );
    let adjacent = ExposureKey::new(
        hash("mix-v1"),
        LossComponent::Remediation,
        ConcreteTime::from_micros(100),
        ConcreteTime::from_micros(200),
        PartyOrProject::Project(hash("project")),
    )
    .unwrap();
    recognize(&mut book, adjacent, 20, 0, Rational::ONE);
    recognize(&mut book, key(LossComponent::Delay, "project"), 20, 0, Rational::ONE);
    recognize(&mut book, key(LossComponent::Remediation, "another-project"), 20, 0, Rational::ONE);
    book.apply(event(1, Rational::ONE, "released", ExposureTransition::Release { exposure: id })).unwrap();
    refusal(
        &mut book,
        event(1, Rational::ONE, "reopen", ExposureTransition::Recognize { key: original, value: value(10) }),
        RefusalCode::ExposureDoubleCounted,
    );
    refusal(
        &mut book,
        event(1, Rational::ONE, "remeasure-closed", ExposureTransition::Remeasure { exposure: id, value: value(10) }),
        RefusalCode::InfeasibleAction,
    );
}

#[test]
fn discount_causal_and_chronology_refusals_are_atomic() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    refusal(
        &mut book,
        event(
            0,
            ratio(9, 10),
            "bad-anchor",
            ExposureTransition::Recognize { key: key(LossComponent::Remediation, "project"), value: value(100) },
        ),
        RefusalCode::BasisMismatch,
    );
    let id = recognize(&mut book, key(LossComponent::Remediation, "project"), 100, 0, Rational::ONE);
    let remeasure = || ExposureTransition::Remeasure { exposure: id, value: value(120) };
    refusal(
        &mut book,
        EconomicEvent::new(
            dated(2, Rational::ONE),
            DatedCause::new(hash("future"), ConcreteTime::from_micros(3)),
            remeasure(),
        ),
        RefusalCode::InfeasibleAction,
    );
    book.apply(event(2, ratio(10, 11), "new-evidence", remeasure())).unwrap();
    refusal(&mut book, event(2, ratio(9, 10), "wrong-factor", remeasure()), RefusalCode::BasisMismatch);
    refusal(&mut book, event(1, Rational::ONE, "backdated", remeasure()), RefusalCode::TimeOverflow);
    refusal(&mut book, event(3, ratio(10, 11), "new-evidence", remeasure()), RefusalCode::InfeasibleAction);
    assert_eq!(
        DatedDiscount::new(ConcreteTime::EPOCH, Rational::ZERO).unwrap_err().refusal_code(),
        RefusalCode::InfeasibleAction
    );
    assert_eq!(
        ExposureKey::new(
            hash("subject"),
            LossComponent::Delay,
            ConcreteTime::EPOCH,
            ConcreteTime::EPOCH,
            PartyOrProject::Party(hash("party"))
        )
        .unwrap_err()
        .refusal_code(),
        RefusalCode::TimeOverflow
    );
}

#[test]
fn actual_cash_cannot_be_reused_misattributed_or_paid_in_the_future() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let a = recognize(&mut book, key(LossComponent::Remediation, "a"), 100, 0, Rational::ONE);
    let b = recognize(&mut book, key(LossComponent::Remediation, "b"), 100, 0, Rational::ONE);
    let cash = payment("same-payment", a, 110, 1, ratio(10, 11));
    refusal(
        &mut book,
        event(
            1,
            ratio(10, 11),
            "duplicate-list",
            ExposureTransition::Settle { exposure: a, cash: vec![cash.clone(), cash.clone()] },
        ),
        RefusalCode::ExposureDoubleCounted,
    );
    refusal(
        &mut book,
        event(1, ratio(10, 11), "wrong-exposure", ExposureTransition::Settle { exposure: b, cash: vec![cash.clone()] }),
        RefusalCode::ExposureDoubleCounted,
    );
    refusal(
        &mut book,
        event(0, Rational::ONE, "future-pay", ExposureTransition::Settle { exposure: a, cash: vec![cash.clone()] }),
        RefusalCode::TimeOverflow,
    );
    book.apply(event(1, ratio(10, 11), "paid", ExposureTransition::Settle { exposure: a, cash: vec![cash.clone()] }))
        .unwrap();
    refusal(
        &mut book,
        event(1, ratio(10, 11), "paid-again", ExposureTransition::Settle { exposure: a, cash: vec![cash] }),
        RefusalCode::ExposureDoubleCounted,
    );
    refusal(
        &mut book,
        event(
            1,
            ratio(10, 11),
            "reuse-across",
            ExposureTransition::Settle { exposure: b, cash: vec![payment("same-payment", b, 110, 1, ratio(10, 11))] },
        ),
        RefusalCode::ExposureDoubleCounted,
    );
    refusal(
        &mut book,
        event(1, ratio(10, 11), "empty", ExposureTransition::Settle { exposure: b, cash: Vec::new() }),
        RefusalCode::InfeasibleAction,
    );
}

#[test]
fn all_money_axes_and_lattice_boundaries_remain_checked() {
    let bad_bases = [
        MonetaryBasis::new(Currency::Cad, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered),
        MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2025 }, PriceBasis::Delivered),
        MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::FobPlant),
    ];
    for wrong in bad_bases {
        let bad_value = ExactMoney::from_major(Rational::integer(100), wrong.clone()).unwrap();
        assert_eq!(value(1).checked_add(&bad_value).unwrap_err().refusal_code(), RefusalCode::BasisMismatch);
        let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
        let id = recognize(&mut book, key(LossComponent::Remediation, "a"), 100, 0, Rational::ONE);
        refusal(
            &mut book,
            event(1, Rational::ONE, "bad-value", ExposureTransition::Remeasure { exposure: id, value: bad_value }),
            RefusalCode::BasisMismatch,
        );
        let cash = CashFlow::new(
            CashFlowId::new(hash("cash")),
            CashClass::Operating,
            wrong.money(1),
            dated(1, Rational::ONE),
            hash("entity"),
            id,
        )
        .unwrap();
        refusal(
            &mut book,
            event(1, Rational::ONE, "bad-cash", ExposureTransition::Settle { exposure: id, cash: vec![cash] }),
            RefusalCode::BasisMismatch,
        );
    }
    let fine = ExactMoney::from_quanta(ratio(1, 3), basis());
    assert_eq!(fine.to_money().unwrap_err().refusal_code(), RefusalCode::QuantizationUnreceipted);
    assert_eq!(fine.checked_scale(Rational::integer(3)).unwrap().to_money().unwrap().quanta(), 1);
}

#[test]
fn overflow_after_full_event_validation_cannot_publish_partial_state() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let first = key(LossComponent::Remediation, "a");
    book.apply(event(
        0,
        Rational::ONE,
        "huge",
        ExposureTransition::Recognize {
            key: first,
            value: ExactMoney::from_quanta(Rational::integer(i128::MAX), basis()),
        },
    ))
    .unwrap();
    refusal(
        &mut book,
        event(
            1,
            Rational::ONE,
            "one-more",
            ExposureTransition::Recognize {
                key: key(LossComponent::Remediation, "b"),
                value: ExactMoney::from_quanta(Rational::ONE, basis()),
            },
        ),
        RefusalCode::QuantityOverflow,
    );

    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let id = recognize(&mut book, key(LossComponent::Remediation, "a"), 0, 0, Rational::ONE);
    let make = |label, quanta| {
        CashFlow::new(
            CashFlowId::new(hash(label)),
            CashClass::Operating,
            Money::from_quanta(quanta, Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered),
            dated(1, Rational::ONE),
            hash("entity"),
            id,
        )
        .unwrap()
    };
    refusal(
        &mut book,
        event(
            1,
            Rational::ONE,
            "overflow",
            ExposureTransition::Settle { exposure: id, cash: vec![make("cash-a", i128::MAX), make("cash-b", 1)] },
        ),
        RefusalCode::QuantityOverflow,
    );
    assert_eq!(book.cash_flows().count(), 0);
    assert_eq!(book.last_at(), ConcreteTime::EPOCH);
}

#[test]
fn ten_thousand_supplied_paths_reconcile_with_varying_dates_and_overlapping_components() {
    // Deterministic fixture paths, not an RNG or a calibration/confirmation claim.
    for seed in 0..10_000_i64 {
        let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
        let a = recognize(&mut book, key(LossComponent::Remediation, "a"), i128::from(seed % 137), 0, Rational::ONE);
        let b = recognize(&mut book, key(LossComponent::Delay, "a"), i128::from(seed % 53), 0, Rational::ONE);
        let open = i128::from(seed % 31);
        recognize(&mut book, key(LossComponent::Warranty, "a"), open, 0, Rational::ONE);
        let remeasure_at = 1 + seed % 13;
        let paid_at = remeasure_at + 1 + seed % 17;
        let remeasure_factor = ratio(100, i128::from(100 + remeasure_at));
        let payment_factor = ratio(100, i128::from(100 + paid_at));
        book.apply(event(
            remeasure_at,
            remeasure_factor,
            "new-evidence",
            ExposureTransition::Remeasure { exposure: a, value: value(i128::from(seed % 211)) },
        ))
        .unwrap();
        book.apply(event(remeasure_at, remeasure_factor, "delay-avoided", ExposureTransition::Release { exposure: b }))
            .unwrap();
        let cash = i128::from(seed % 257);
        book.apply(event(
            paid_at,
            payment_factor,
            "settled",
            ExposureTransition::Settle {
                exposure: a,
                cash: vec![payment("payment", a, cash, paid_at, payment_factor)],
            },
        ))
        .unwrap();
        let expected_cash = Rational::integer(cash).checked_mul(payment_factor).unwrap();
        let expected_total = expected_cash.checked_add(Rational::integer(open)).unwrap();
        assert_eq!(major(book.totals().cash_pv()), expected_cash, "path {seed}");
        assert_eq!(major(&book.totals().accounted_pv().unwrap()), expected_total, "path {seed}");
        assert_eq!(book.totals().reconciliation_residual().unwrap().quanta(), Rational::ZERO, "path {seed}");
    }
}

#[test]
fn partial_settlement_preserves_one_loss_and_values_each_cash_date_separately() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let id = recognize(&mut book, key(LossComponent::Remediation, "project"), 100, 0, Rational::ONE);
    let returned = book
        .apply(event(
            10,
            ratio(9, 10),
            "first-invoice",
            ExposureTransition::PartiallySettle {
                exposure: id,
                cash: vec![payment("deposit", id, 30, 5, ratio(19, 20))],
                remaining_value: value(80),
            },
        ))
        .unwrap();
    assert_eq!(returned, id);
    assert_eq!(book.exposures().count(), 1);
    let exposure = book.exposure(id).unwrap();
    assert_eq!(exposure.state(), ExposureState::Open);
    assert_eq!(major(exposure.value()), Rational::integer(80));
    assert_eq!(major(exposure.liability_pv()), Rational::integer(72));
    assert_eq!(exposure.history()[1].kind(), PostingKind::PartiallySettle);
    assert_eq!(major(exposure.history()[1].delta_pv()), ratio(1, 2));
    assert_eq!(exposure.history()[1].cash_ids(), [CashFlowId::new(hash("deposit"))]);
    assert_eq!(major(book.totals().cash_pv()), ratio(57, 2));
    assert_eq!(major(&book.totals().accounted_pv().unwrap()), ratio(201, 2));
    assert_eq!(book.totals().reconciliation_residual().unwrap().quanta(), Rational::ZERO);

    book.apply(event(
        20,
        ratio(4, 5),
        "last-invoice",
        ExposureTransition::Settle { exposure: id, cash: vec![payment("balance", id, 90, 15, ratio(17, 20))] },
    ))
    .unwrap();
    assert_eq!(book.exposure(id).unwrap().state(), ExposureState::Settled);
    assert_eq!(book.exposures().count(), 1);
    assert_eq!(book.cash_flows().count(), 2);
    assert_eq!(book.totals().cash().quanta(), 120_000_000);
    assert_eq!(major(book.totals().cash_pv()), Rational::integer(105));
    assert_eq!(major(book.totals().settlement_residual_pv()), Rational::integer(5));
    assert_eq!(book.totals().open_liability_pv().quanta(), Rational::ZERO);
    assert_eq!(book.totals().reconciliation_residual().unwrap().quanta(), Rational::ZERO);
}

#[test]
fn zero_remaining_estimate_is_open_until_explicit_closure_and_release_keeps_paid_cash() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let id = recognize(&mut book, key(LossComponent::Remediation, "project"), 100, 0, Rational::ONE);
    book.apply(event(
        10,
        Rational::ONE,
        "first-payment",
        ExposureTransition::PartiallySettle {
            exposure: id,
            cash: vec![payment("deposit", id, 30, 10, Rational::ONE)],
            remaining_value: value(0),
        },
    ))
    .unwrap();
    assert_eq!(book.exposure(id).unwrap().state(), ExposureState::Open);
    assert_eq!(book.totals().open_liability_pv().quanta(), Rational::ZERO);
    book.apply(event(
        20,
        Rational::ONE,
        "new-damage",
        ExposureTransition::Remeasure { exposure: id, value: value(20) },
    ))
    .unwrap();
    assert_eq!(major(&book.totals().accounted_pv().unwrap()), Rational::integer(50));
    book.apply(event(30, Rational::ONE, "warranty-ended", ExposureTransition::Release { exposure: id })).unwrap();
    assert_eq!(book.exposure(id).unwrap().state(), ExposureState::Released);
    assert_eq!(book.totals().cash().quanta(), 30_000_000);
    assert_eq!(major(&book.totals().accounted_pv().unwrap()), Rational::integer(30));
    assert_eq!(book.totals().reconciliation_residual().unwrap().quanta(), Rational::ZERO);
    refusal(
        &mut book,
        event(
            30,
            Rational::ONE,
            "cannot-reopen",
            ExposureTransition::PartiallySettle {
                exposure: id,
                cash: vec![payment("new-cash", id, 1, 30, Rational::ONE)],
                remaining_value: value(1),
            },
        ),
        RefusalCode::ExposureDoubleCounted,
    );
}

#[test]
fn partial_settlement_cash_and_remainder_refusals_are_atomic() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let id = recognize(&mut book, key(LossComponent::Remediation, "project"), 100, 0, Rational::ONE);
    let deposit = payment("deposit", id, 30, 5, ratio(19, 20));
    let partial = |cash, remaining_value| {
        event(10, ratio(9, 10), "invoice", ExposureTransition::PartiallySettle { exposure: id, cash, remaining_value })
    };
    refusal(&mut book, partial(Vec::new(), value(80)), RefusalCode::InfeasibleAction);
    refusal(&mut book, partial(vec![deposit.clone()], value(-1)), RefusalCode::InfeasibleAction);
    for wrong_basis in [
        MonetaryBasis::new(Currency::Cad, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered),
        MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2025 }, PriceBasis::Delivered),
        MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::FobPlant),
    ] {
        refusal(
            &mut book,
            partial(vec![deposit.clone()], ExactMoney::from_quanta(Rational::ONE, wrong_basis)),
            RefusalCode::BasisMismatch,
        );
    }
    refusal(&mut book, partial(vec![deposit.clone(), deposit.clone()], value(80)), RefusalCode::ExposureDoubleCounted);
    let stranger = key(LossComponent::Remediation, "other").id();
    refusal(
        &mut book,
        partial(vec![payment("wrong-owner", stranger, 30, 5, ratio(19, 20))], value(80)),
        RefusalCode::ExposureDoubleCounted,
    );
    refusal(
        &mut book,
        partial(vec![payment("future", id, 30, 11, ratio(9, 10))], value(80)),
        RefusalCode::TimeOverflow,
    );
    refusal(
        &mut book,
        partial(vec![payment("conflicting-factor", id, 30, 10, Rational::ONE)], value(80)),
        RefusalCode::BasisMismatch,
    );
    book.apply(partial(vec![deposit.clone()], value(80))).unwrap();
    refusal(&mut book, partial(vec![deposit.clone()], value(80)), RefusalCode::ExposureDoubleCounted);
    refusal(
        &mut book,
        event(10, ratio(9, 10), "double-final", ExposureTransition::Settle { exposure: id, cash: vec![deposit] }),
        RefusalCode::ExposureDoubleCounted,
    );
    refusal(
        &mut book,
        partial(vec![payment("unbooked-past", id, 1, 9, ratio(9, 10))], value(80)),
        RefusalCode::TimeOverflow,
    );
}

#[test]
fn partial_settlement_overflow_does_not_reserve_cash_or_discount_records() {
    let mut book = ExposureBook::new(ConcreteTime::EPOCH, basis());
    let id = recognize(&mut book, key(LossComponent::Remediation, "project"), 1, 0, Rational::ONE);
    refusal(
        &mut book,
        event(
            10,
            Rational::integer(2),
            "invoice",
            ExposureTransition::PartiallySettle {
                exposure: id,
                cash: vec![payment("deposit", id, 10, 5, Rational::ONE)],
                remaining_value: ExactMoney::from_quanta(Rational::integer(i128::MAX), basis()),
            },
        ),
        RefusalCode::QuantityOverflow,
    );
    book.apply(event(
        10,
        Rational::integer(3),
        "invoice",
        ExposureTransition::PartiallySettle {
            exposure: id,
            cash: vec![payment("deposit", id, 10, 5, Rational::integer(4))],
            remaining_value: value(2),
        },
    ))
    .unwrap();
    assert_eq!(major(book.totals().cash_pv()), Rational::integer(40));
    assert_eq!(major(book.totals().open_liability_pv()), Rational::integer(6));
    assert_eq!(major(&book.totals().accounted_pv().unwrap()), Rational::integer(46));
    assert_eq!(book.totals().reconciliation_residual().unwrap().quanta(), Rational::ZERO);
}

#[test]
fn varying_interim_loss_estimates_do_not_change_fully_settled_cash_value() {
    for estimate in 0..200 {
        let mut staged = ExposureBook::new(ConcreteTime::EPOCH, basis());
        let id = recognize(&mut staged, key(LossComponent::Remediation, "project"), 100, 0, Rational::ONE);
        let mut single = staged.clone();
        let deposit = payment("deposit", id, 30, 5, ratio(19, 20));
        let progress = payment("progress", id, 40, 12, ratio(22, 25));
        let balance = payment("balance", id, 50, 18, ratio(41, 50));
        staged
            .apply(event(
                10,
                ratio(9, 10),
                "partial",
                ExposureTransition::PartiallySettle {
                    exposure: id,
                    cash: vec![deposit.clone()],
                    remaining_value: value(estimate),
                },
            ))
            .unwrap();
        staged
            .apply(event(
                15,
                ratio(17, 20),
                "second-partial",
                ExposureTransition::PartiallySettle {
                    exposure: id,
                    cash: vec![progress.clone()],
                    remaining_value: value(estimate + 3),
                },
            ))
            .unwrap();
        staged
            .apply(event(
                20,
                ratio(4, 5),
                "final",
                ExposureTransition::Settle { exposure: id, cash: vec![balance.clone()] },
            ))
            .unwrap();
        single
            .apply(event(
                20,
                ratio(4, 5),
                "final",
                ExposureTransition::Settle { exposure: id, cash: vec![deposit, progress, balance] },
            ))
            .unwrap();
        assert_eq!(staged.totals(), single.totals());
        assert_eq!(major(&staged.totals().accounted_pv().unwrap()), ratio(1047, 10));
    }
}
