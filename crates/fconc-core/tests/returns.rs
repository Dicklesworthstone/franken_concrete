//! Returned inventory closes material, physical water, cost, custody and inherited freshness together.
use fconc_core::conduct::{AnchorEvent, ClockAnchor, DischargeTerm, LoadReading, TermSource};
use fconc_core::econ::{ExactMoney, MonetaryBasis};
use fconc_core::ids::{IdMint, RuleEdition};
use fconc_core::money::{Currency, Money, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::{
    Amount, Authority, Book, Charge, Event, Forecast, LotStatus, OpeningLot, Operation, Purpose, ReturnReason,
    SourceAuthority, SplitChild, WashWater,
};
use fconc_core::time::{ConcreteTime as T, Interval, Span};
use fconc_core::units::Rational;

const KG: i128 = 1_000_000_000;
const SECOND: i64 = 1_000_000;

fn t(seconds: i64) -> T {
    T(seconds * SECOND)
}
fn q(value: i128) -> Rational {
    Rational::integer(value)
}
fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}
fn money(quanta: i128) -> Money {
    basis().money(quanta)
}
fn amount(kg: i128, water_kg: i128) -> Amount {
    Amount { mass_ug: kg * KG, physical_water_ug: water_kg * KG }
}

fn source() -> OpeningLot {
    OpeningLot {
        id: "returned".into(),
        source_load: "original-load".into(),
        source_ticket: "original-customer-ticket".into(),
        job: "original-job".into(),
        truck: "truck".into(),
        source_mass_ug: 15_000 * KG,
        amount: amount(10_000, 1_000),
        density_kg_m3: q(2400),
        density_evidence: "measured-unit-weight".into(),
        first_contact: t(0),
        reading: LoadReading { at: t(0), revolutions: Some(0) },
        fresh_until: t(1800),
        max_revolutions: Some(300),
        freshness_evidence: "supplied-material-limits".into(),
        reason: ReturnReason::Leftover,
        source_evidence: "weighed-return-residual".into(),
        scm_lots: vec!["scm-source".into()],
        additions: vec![],
        reuse_authority: Some(SourceAuthority {
            id: "source-approval".into(),
            source_load: "original-load".into(),
            valid: Interval::new(t(0), t(7200)).unwrap(),
            evidence: "source-lot-reuse-evidence".into(),
        }),
        carrying_cost: ExactMoney::from_quanta(q(1_000_000_000), basis()),
    }
}

fn book() -> Book {
    Book::new(t(1), basis(), vec![source()]).unwrap()
}

fn authority(purpose: Purpose, destination: &str, mass_ug: i128) -> Authority {
    Authority {
        id: format!("{purpose:?}:{destination}"),
        source_load: "original-load".into(),
        purpose,
        destination: destination.into(),
        valid: Interval::new(t(0), t(7200)).unwrap(),
        max_mass_ug: mass_ug,
        evidence: "supplied-scoped-purchase-acceptance-or-permit".into(),
    }
}

fn term(minutes: Option<u16>, turns: Option<u16>, clock: ClockAnchor) -> DischargeTerm {
    let mut mint = IdMint::new(19).unwrap();
    DischargeTerm::new(
        TermSource::Purchaser,
        mint.mint::<RuleEdition>().unwrap(),
        Interval::new(t(0), t(7200)).unwrap(),
        clock,
        minutes,
        turns,
    )
    .unwrap()
}

fn event(id: &str, at: i64, operation: Operation) -> Event {
    Event { id: id.into(), at: t(at), operation }
}

fn split() -> Operation {
    Operation::Split {
        lot: "returned".into(),
        children: vec![
            SplitChild { id: "three".into(), amount: amount(3000, 300) },
            SplitChild { id: "two".into(), amount: amount(2000, 200) },
            SplitChild { id: "five".into(), amount: amount(5000, 500) },
        ],
    }
}

fn transfer(lot: &str, child: &str, purpose: Purpose, destination: &str, turns: u32) -> Operation {
    Operation::Transfer {
        lot: lot.into(),
        child: child.into(),
        purpose,
        destination: destination.into(),
        authority: Some(authority(purpose, destination, 10_000 * KG)),
        revolutions: Some(turns),
        charge: if purpose == Purpose::Disposal {
            Some(Charge {
                job: "original-job".into(),
                amount: money(75_000_000),
                evidence: "incurred-disposal-charge".into(),
            })
        } else {
            None
        },
        wash_water: None,
    }
}

fn assign(lot: &str, child: &str, minutes: u16, turns: u32) -> Operation {
    Operation::Reassign {
        lot: lot.into(),
        child: child.into(),
        order: "accepting-order".into(),
        authority: Some(authority(Purpose::Reassign, "accepting-order", 10_000 * KG)),
        term: Some(term(Some(minutes), Some(300), ClockAnchor::FirstContact)),
        stated: None,
        revolutions: Some(turns),
        forecast: Forecast {
            to_discharge: Span::ZERO,
            latency: Span::ZERO,
            to_discharge_revs: Some(0),
            latency_revs: Some(0),
        },
    }
}

fn accepted(book: &mut Book, event: Event) {
    book.apply(event).unwrap().outcome.unwrap();
}
fn refused(book: &mut Book, event: Event, code: RefusalCode) {
    let refusal = book.apply(event).unwrap().outcome.unwrap_err();
    assert_eq!(refusal.code, code, "{}", refusal.detail);
    assert_eq!(refusal.code.exit(), 3);
}

#[test]
fn split_delivery_reuse_and_disposal_close_mass_water_cost_and_truck_custody() {
    let mut book = book();
    assert_eq!(book.volume_m3("returned").unwrap(), Rational::new(25, 6).unwrap());
    accepted(&mut book, event("split", 10, split()));
    assert_eq!(book.lots()["three"].carrying_cost.quanta(), q(300_000_000));
    accepted(&mut book, event("assign", 20, assign("three", "assigned", 30, 50)));
    assert_eq!(book.occupied_trucks().unwrap()["truck"], 10_000 * KG);
    accepted(
        &mut book,
        event(
            "deliver",
            30,
            Operation::Deliver { lot: "assigned".into(), child: "delivered".into(), revolutions: Some(80) },
        ),
    );
    assert_eq!(book.occupied_trucks().unwrap()["truck"], 7000 * KG);
    assert_eq!(book.lots()["two"].reading.revolutions, Some(80));
    accepted(
        &mut book,
        event("reuse", 40, transfer("two", "batch-contribution", Purpose::FreshReuse, "new-batch", 90)),
    );
    let mut disposal = transfer("five", "disposed", Purpose::Disposal, "permitted-disposal", 100);
    if let Operation::Transfer { wash_water, .. } = &mut disposal {
        *wash_water = Some(Box::new(WashWater {
            child: "wash-stream".into(),
            physical_water_ug: 200 * KG,
            inflow_evidence: "separate-process-water-meter".into(),
            destination: "permitted-water-path".into(),
            authority: Some(authority(Purpose::WashWater, "permitted-water-path", 200 * KG)),
        }));
    }
    let disposal = event("dispose", 50, disposal);
    let original = book.apply(disposal.clone()).unwrap();
    assert!(original.outcome.is_ok());
    let retry = book.apply(disposal).unwrap();
    assert!(retry.replayed);
    assert_eq!(retry.outcome, original.outcome);
    let balance = book.balance().unwrap();
    assert_eq!(balance.active, amount(0, 0));
    assert_eq!(balance.terminal, amount(10_000, 1_000));
    assert_eq!(balance.opening_cost, balance.terminal_cost);
    assert_eq!(balance.incurred_cost.quanta(), q(75_000_000));
    assert_eq!((balance.wash_water_in_ug, balance.wash_water_out_ug), (200 * KG, 200 * KG));
    assert!(book.occupied_trucks().unwrap().is_empty());
    assert_eq!((book.charges().len(), book.water().len()), (1, 1));
    for name in ["delivered", "batch-contribution", "disposed"] {
        assert_eq!(book.lots()[name].first_contact, t(0));
        assert_eq!(book.lots()[name].fresh_until, t(1800));
        assert_eq!(book.lots()[name].root, "returned");
    }
}

#[test]
fn exact_split_carrying_cost_stays_rational_without_money_rounding() {
    let mut initial = source();
    initial.amount = Amount { mass_ug: 3, physical_water_ug: 0 };
    initial.carrying_cost = ExactMoney::from_quanta(q(1), basis());
    let mut book = Book::new(t(1), basis(), vec![initial]).unwrap();
    accepted(
        &mut book,
        event(
            "fractional",
            2,
            Operation::Split {
                lot: "returned".into(),
                children: vec![
                    SplitChild { id: "one".into(), amount: Amount { mass_ug: 1, physical_water_ug: 0 } },
                    SplitChild { id: "rest".into(), amount: Amount { mass_ug: 2, physical_water_ug: 0 } },
                ],
            },
        ),
    );
    assert_eq!(book.lots()["one"].carrying_cost.quanta(), Rational::new(1, 3).unwrap());
    assert_eq!(book.lots()["rest"].carrying_cost.quanta(), Rational::new(2, 3).unwrap());
    assert_eq!(book.balance().unwrap().active_cost.quanta(), q(1));
}

#[test]
fn wet_mass_and_water_partitions_both_bind_and_failed_children_are_atomic() {
    for mode in 0..3 {
        let mut book = book();
        let mut operation = split();
        if let Operation::Split { children, .. } = &mut operation {
            match mode {
                0 => children[2].amount.mass_ug += 1,
                1 => children[2].amount.physical_water_ug -= 1,
                2 => children[2].id = "three".into(),
                _ => unreachable!(),
            }
        }
        refused(
            &mut book,
            event("bad-split", 10, operation),
            if mode == 2 { RefusalCode::IdReuse } else { RefusalCode::ConservationViolation },
        );
        assert_eq!(book.lots().len(), 1);
        assert_eq!(book.lots()["returned"].status, LotStatus::Returned);
        assert_eq!(book.balance().unwrap().active, amount(10_000, 1000));
    }
}

#[test]
fn original_source_and_truck_aliases_cannot_import_opening_material_twice() {
    let first = source();
    let mut alias = first.clone();
    alias.id = "alias".into();
    assert_eq!(Book::new(t(1), basis(), vec![first.clone(), alias.clone()]).unwrap_err().code, RefusalCode::IdReuse);
    alias.source_load = "different-source".into();
    assert_eq!(Book::new(t(1), basis(), vec![first, alias]).unwrap_err().code, RefusalCode::InfeasibleAction);
    let mut too_much = source();
    too_much.source_mass_ug = 9999 * KG;
    assert_eq!(Book::new(t(1), basis(), vec![too_much]).unwrap_err().code, RefusalCode::ConservationViolation);
}

#[test]
fn twenty_expiry_salvage_attempts_preserve_inventory_and_create_no_value() {
    for attempt in 0..20 {
        let mut initial = source();
        initial.fresh_until = t(60);
        let mut book = Book::new(t(1), basis(), vec![initial]).unwrap();
        accepted(&mut book, event("clock", 60, Operation::Advance));
        let purpose = [Purpose::FreshReuse, Purpose::Stabilize, Purpose::SecondaryProduct][attempt % 3];
        let mut request =
            event("expiry-salvage", 60, transfer("returned", "invented-salvage", purpose, "processor", 100));
        request.at = T(t(60).0 + 1 + attempt as i64);
        refused(&mut book, request, RefusalCode::LoadPastSpecAge);
        assert_eq!(book.lots().len(), 1);
        assert_eq!(book.balance().unwrap().active, amount(10_000, 1000));
        assert_eq!(book.balance().unwrap().incurred_cost.quanta(), Rational::ZERO);
        assert_eq!(book.occupied_trucks().unwrap()["truck"], 10_000 * KG);
    }
}

#[test]
fn original_customer_expiry_does_not_replace_explicit_material_deadline() {
    let mut initial = source();
    initial.reason = ReturnReason::PastTerm;
    initial.source_ticket = "old-order-five-minute-limit".into();
    let mut book = Book::new(t(400), basis(), vec![initial]).unwrap();
    accepted(&mut book, event("independent-acceptance", 500, assign("returned", "accepted", 30, 100)));
    assert_eq!(book.lots()["accepted"].first_contact, t(0));
    assert_eq!(book.age("accepted").unwrap(), Span(500 * SECOND));
    assert_eq!(book.lots()["accepted"].fresh_until, t(1800));
}

#[test]
fn destination_forecast_cannot_extend_material_time_or_turn_deadline() {
    for mode in 0..2 {
        let mut initial = source();
        initial.fresh_until = t(60);
        let mut book = Book::new(t(1), basis(), vec![initial]).unwrap();
        let mut request = assign("returned", "too-late", 60, 290);
        if let Operation::Reassign { forecast, .. } = &mut request {
            forecast.to_discharge = Span(if mode == 0 { 51 * SECOND } else { 0 });
            forecast.to_discharge_revs = Some(if mode == 1 { 11 } else { 0 });
        }
        refused(&mut book, event("late-forecast", 10, request), RefusalCode::LoadPastSpecAge);
        assert_eq!(book.lots().len(), 1);
    }
}

#[test]
fn actual_delivery_exact_time_and_turn_bounds_pass_one_tick_or_turn_late_refuses() {
    for mode in 0..3 {
        let mut book = book();
        accepted(&mut book, event("assignment", 10, assign("returned", "assigned", 10, 20)));
        let mut request = event(
            "actual",
            600,
            Operation::Deliver {
                lot: "assigned".into(),
                child: "done".into(),
                revolutions: Some(if mode == 2 { 301 } else { 300 }),
            },
        );
        if mode == 1 {
            request.at = T(t(600).0 + 1);
        }
        if mode == 0 {
            accepted(&mut book, request);
            assert!(book.occupied_trucks().unwrap().is_empty());
            assert_eq!(book.lots()["done"].status, LotStatus::Delivered { order: "accepting-order".into() });
        } else {
            refused(&mut book, request, RefusalCode::DischargeTermUnmet);
            assert_eq!(book.occupied_trucks().unwrap()["truck"], 10_000 * KG);
            assert!(!book.lots().contains_key("done"));
        }
    }
}

#[test]
fn assigned_split_children_inherit_terms_and_deliver_without_spending_acceptance_twice() {
    let mut book = book();
    accepted(&mut book, event("assignment", 10, assign("returned", "assigned", 10, 20)));
    let mut operation = split();
    if let Operation::Split { lot, .. } = &mut operation {
        *lot = "assigned".into();
    }
    accepted(&mut book, event("split-assignment", 20, operation));
    let before = book.authorities()["Reassign:accepting-order"].used_mass_ug;
    for (index, lot) in ["three", "two", "five"].iter().enumerate() {
        accepted(
            &mut book,
            event(
                &format!("deliver-{lot}"),
                30 + index as i64,
                Operation::Deliver {
                    lot: (*lot).into(),
                    child: format!("done-{lot}"),
                    revolutions: Some(40 + index as u32),
                },
            ),
        );
    }
    assert_eq!(book.authorities()["Reassign:accepting-order"].used_mass_ug, before);
    assert_eq!(before, 10_000 * KG);
    assert_eq!(book.balance().unwrap().terminal, amount(10_000, 1000));
    assert!(book.occupied_trucks().unwrap().is_empty());
}

#[test]
fn delivery_rechecks_acceptance_validity_but_cannot_replace_the_term() {
    let mut book = book();
    let mut request = assign("returned", "assigned", 30, 20);
    if let Operation::Reassign { authority: Some(authority), .. } = &mut request {
        authority.valid = Interval::new(t(0), t(100)).unwrap();
    }
    accepted(&mut book, event("assignment", 10, request));
    refused(
        &mut book,
        event(
            "late-delivery",
            100,
            Operation::Deliver { lot: "assigned".into(), child: "late".into(), revolutions: Some(30) },
        ),
        RefusalCode::ReturnReuseUnauthorized,
    );
    assert_eq!(book.authorities()["Reassign:accepting-order"].used_mass_ug, 10_000 * KG);
    assert_eq!(book.lots()["assigned"].assignment.as_ref().unwrap().term.limit_min(), Some(30));
}

#[test]
fn missing_source_authority_quarantines_fresh_uses_but_permitted_cleanup_preserves_material() {
    let mut initial = source();
    initial.reuse_authority = None;
    initial.fresh_until = t(0);
    let mut book = Book::new(t(100), basis(), vec![initial]).unwrap();
    assert_eq!(book.lots()["returned"].status, LotStatus::Quarantined);
    refused(
        &mut book,
        event("fresh", 110, transfer("returned", "forbidden", Purpose::FreshReuse, "batch", 20)),
        RefusalCode::ReturnReuseUnauthorized,
    );
    accepted(
        &mut book,
        event("reclaim", 120, transfer("returned", "reclaimer-feed", Purpose::Reclaim, "reclaimer", 30)),
    );
    assert_eq!(book.balance().unwrap().terminal, amount(10_000, 1000));
    assert!(book.occupied_trucks().unwrap().is_empty());
}

#[test]
fn destination_quantity_allowance_is_shared_across_split_descendants_and_id_redefinitions_refuse() {
    let mut book = book();
    accepted(&mut book, event("split", 10, split()));
    let scoped = authority(Purpose::FreshReuse, "batch", 4000 * KG);
    let mut first = transfer("three", "first-contribution", Purpose::FreshReuse, "batch", 20);
    if let Operation::Transfer { authority, .. } = &mut first {
        *authority = Some(scoped.clone());
    }
    accepted(&mut book, event("first", 20, first));
    let mut second = transfer("two", "second-contribution", Purpose::FreshReuse, "batch", 30);
    if let Operation::Transfer { authority, .. } = &mut second {
        *authority = Some(scoped.clone());
    }
    refused(&mut book, event("over-allowance", 30, second.clone()), RefusalCode::ReturnReuseUnauthorized);
    assert_eq!(book.authorities()[&scoped.id].used_mass_ug, 3000 * KG);
    if let Operation::Transfer { authority: Some(authority), .. } = &mut second {
        authority.max_mass_ug = 10_000 * KG;
    }
    refused(&mut book, event("redefined", 40, second), RefusalCode::IdReuse);
    assert!(!book.lots().contains_key("second-contribution"));
    assert_eq!(book.balance().unwrap().active.mass_ug, 7000 * KG);
}

#[test]
fn failed_authority_definition_stays_immutable_without_spending_its_allowance() {
    let mut book = book();
    let mut request = transfer("returned", "contribution", Purpose::FreshReuse, "batch", 10);
    if let Operation::Transfer { authority: Some(authority), .. } = &mut request {
        authority.source_load = "wrong-source".into();
    }
    refused(&mut book, event("wrong-source", 10, request.clone()), RefusalCode::ReturnReuseUnauthorized);
    assert_eq!(book.authorities()["FreshReuse:batch"].used_mass_ug, 0);
    if let Operation::Transfer { authority: Some(authority), .. } = &mut request {
        authority.source_load = "original-load".into();
    }
    refused(&mut book, event("rewrite-document", 20, request), RefusalCode::IdReuse);
}

#[test]
fn failed_attempt_time_and_valid_turn_observations_cannot_be_rolled_back() {
    let mut book = book();
    let request = event("too-many-turns", 100, transfer("returned", "salvage", Purpose::FreshReuse, "batch", 301));
    let first = book.apply(request.clone()).unwrap();
    assert_eq!(first.outcome.as_ref().unwrap_err().code, RefusalCode::LoadPastSpecAge);
    assert_eq!(book.lots()["returned"].reading.revolutions, Some(301));
    refused(
        &mut book,
        event("backdated", 99, transfer("returned", "salvage", Purpose::FreshReuse, "batch", 290)),
        RefusalCode::TimeOverflow,
    );
    refused(
        &mut book,
        event("lower-reading", 101, transfer("returned", "salvage", Purpose::FreshReuse, "batch", 290)),
        RefusalCode::DischargeTermUnmet,
    );
    accepted(&mut book, event("later-clock", 200, Operation::Advance));
    let retry = book.apply(request).unwrap();
    assert!(retry.replayed);
    assert_eq!(retry.outcome, first.outcome);
    assert_eq!(retry.observed_at, t(200));
    assert_eq!(book.clock(), t(200));
    assert_eq!(book.lots().len(), 1);
}

#[test]
fn split_siblings_experience_the_same_turns_even_when_observed_action_is_refused() {
    let mut book = book();
    accepted(&mut book, event("split", 10, split()));
    refused(
        &mut book,
        event("a-too-old", 20, transfer("three", "salvage-a", Purpose::FreshReuse, "batch-a", 301)),
        RefusalCode::LoadPastSpecAge,
    );
    assert_eq!(book.lots()["two"].reading, LoadReading { at: t(20), revolutions: Some(301) });
    refused(
        &mut book,
        event("b-lower", 30, transfer("two", "salvage-b", Purpose::FreshReuse, "batch-b", 290)),
        RefusalCode::DischargeTermUnmet,
    );
    refused(
        &mut book,
        event("b-known", 40, transfer("two", "salvage-b", Purpose::FreshReuse, "batch-b", 301)),
        RefusalCode::LoadPastSpecAge,
    );
    let mut missing = transfer("five", "salvage-c", Purpose::FreshReuse, "batch-c", 301);
    if let Operation::Transfer { revolutions, .. } = &mut missing {
        *revolutions = None;
    }
    refused(&mut book, event("c-missing", 50, missing), RefusalCode::DischargeTermUnmet);
    assert_eq!(book.balance().unwrap().active, amount(10_000, 1000));
}

#[test]
fn source_relative_turns_start_at_zero_even_when_opening_counter_is_unspecified() {
    let mut initial = source();
    initial.reading.revolutions = None;
    let mut book = Book::new(t(0), basis(), vec![initial]).unwrap();
    refused(
        &mut book,
        event("impossible-contact", 0, Operation::Observe { lot: "returned".into(), revolutions: 1 }),
        RefusalCode::DischargeTermUnmet,
    );
    accepted(&mut book, event("contact-zero", 0, Operation::Observe { lot: "returned".into(), revolutions: 0 }));
}

#[test]
fn named_anchor_must_be_observed_and_consistent_with_known_counter_bounds() {
    for mode in 0..3 {
        let mut initial = source();
        initial.reading = LoadReading { at: t(10), revolutions: Some(100) };
        let mut book = Book::new(t(10), basis(), vec![initial]).unwrap();
        let mut request = assign("returned", "assigned", 30, 200);
        if let Operation::Reassign { term: destination, stated, .. } = &mut request {
            *destination = Some(term(None, Some(300), ClockAnchor::Stated(AnchorEvent::Arrived)));
            *stated = Some((
                AnchorEvent::Arrived,
                match mode {
                    0 => LoadReading { at: t(21), revolutions: Some(200) },
                    1 => LoadReading { at: t(10), revolutions: Some(190) },
                    _ => LoadReading { at: t(5), revolutions: Some(150) },
                },
            ));
        }
        refused(&mut book, event("bad-anchor", 20, request), RefusalCode::DischargeTermUnmet);
        assert_eq!(book.lots().len(), 1);
        assert_eq!(book.lots()["returned"].reading.revolutions, Some(200));
    }
    let mut initial = source();
    initial.reading = LoadReading { at: t(10), revolutions: Some(100) };
    let mut book = Book::new(t(10), basis(), vec![initial]).unwrap();
    let mut request = assign("returned", "assigned", 30, 200);
    if let Operation::Reassign { term: destination, stated, .. } = &mut request {
        *destination = Some(term(None, Some(200), ClockAnchor::Stated(AnchorEvent::Arrived)));
        *stated = Some((AnchorEvent::Arrived, LoadReading { at: t(10), revolutions: Some(100) }));
    }
    accepted(&mut book, event("observed-anchor", 20, request));
    accepted(
        &mut book,
        event(
            "actual",
            30,
            Operation::Deliver { lot: "assigned".into(), child: "delivered".into(), revolutions: Some(300) },
        ),
    );
}

#[test]
fn missing_wash_permit_and_wrong_job_charge_roll_back_all_material_cost_and_quota_effects() {
    for mode in 0..3 {
        let mut book = book();
        let mut request = transfer("returned", "disposed", Purpose::Disposal, "disposal", 20);
        if let Operation::Transfer { charge, wash_water, .. } = &mut request {
            match mode {
                0 => {
                    *wash_water = Some(Box::new(WashWater {
                        child: "water".into(),
                        physical_water_ug: 200 * KG,
                        inflow_evidence: "meter".into(),
                        destination: "wash".into(),
                        authority: None,
                    }))
                }
                1 => charge.as_mut().unwrap().job = "overhead".into(),
                _ => *charge = None,
            }
        }
        refused(
            &mut book,
            event("bad-disposal", 10, request),
            if mode == 0 { RefusalCode::WashoutUnpermitted } else { RefusalCode::InfeasibleAction },
        );
        assert_eq!(book.lots().len(), 1);
        assert!(book.charges().is_empty());
        assert!(book.water().is_empty());
        assert!(book.authorities().values().all(|authority| authority.used_mass_ug == 0));
        assert_eq!(book.occupied_trucks().unwrap()["truck"], 10_000 * KG);
    }
}

#[test]
fn exact_retries_do_not_consume_twice_and_conflicting_ids_never_change_material() {
    let mut book = book();
    let request = event("split", 10, split());
    let result = book.apply(request.clone()).unwrap();
    assert_eq!(book.apply(request.clone()).unwrap().outcome, result.outcome);
    let mut conflict = request;
    conflict.at = t(11);
    assert_eq!(book.apply(conflict).unwrap_err().code, RefusalCode::IdReuse);
    refused(&mut book, event("consume-parent-again", 12, split()), RefusalCode::IdReuse);
    assert_eq!(book.lots().len(), 4);
    assert_eq!(book.balance().unwrap().active, amount(10_000, 1000));
}

#[test]
fn concrete_transfer_cannot_bypass_reassignment_or_masquerade_as_separate_wash_water() {
    for purpose in [Purpose::Reassign, Purpose::WashWater] {
        let mut book = book();
        refused(
            &mut book,
            event("wrong-path", 10, transfer("returned", "bypass", purpose, "path", 20)),
            RefusalCode::InfeasibleAction,
        );
        assert_eq!(book.lots().len(), 1);
    }
}

#[test]
fn explicitly_empty_inventory_preserves_its_clock_basis_and_exact_zero_balances() {
    let mut book = Book::new(t(3), basis(), vec![]).unwrap();
    assert_eq!(book.clock(), t(3));
    assert_eq!(book.basis(), &basis());
    assert!(book.opening().is_empty());
    assert!(book.lots().is_empty());
    assert!(book.occupied_trucks().unwrap().is_empty());
    assert!(book.charges().is_empty());
    assert!(book.water().is_empty());
    assert!(book.authorities().is_empty());
    let zero = ExactMoney::from_quanta(Rational::ZERO, basis());
    let balance = book.balance().unwrap();
    assert_eq!(balance.opening, amount(0, 0));
    assert_eq!(balance.active, amount(0, 0));
    assert_eq!(balance.terminal, amount(0, 0));
    assert_eq!((balance.wash_water_in_ug, balance.wash_water_out_ug), (0, 0));
    for cost in [&balance.opening_cost, &balance.active_cost, &balance.terminal_cost, &balance.incurred_cost] {
        assert_eq!(cost, &zero);
    }
    accepted(&mut book, event("empty-clock-observation", 4, Operation::Advance));
    refused(
        &mut book,
        event("no-unsupplied-stock", 5, Operation::Observe { lot: "invented".into(), revolutions: 0 }),
        RefusalCode::InfeasibleAction,
    );
    assert_eq!(book.clock(), t(5));
    assert_eq!(book.balance().unwrap(), balance);
    assert!(book.lots().is_empty());
}

/// Fourteen loads weighed in whole pounds, a third of each reclaimed. The exact shares of their costs have no common
/// denominator within 128 bits from the eighth truck on, and later hand-overs used to be refused for it.
#[test]
fn a_busy_day_of_partly_emptied_trucks_is_not_refused() {
    const POUND_UG: i128 = 453_592_370;
    let pounds =
        [10_333, 21_401, 9_679, 12_889, 17_207, 5_441, 23_017, 8_353, 19_661, 6_907, 14_159, 11_213, 22_123, 7_151];
    let sources: Vec<OpeningLot> = pounds
        .iter()
        .enumerate()
        .map(|(n, &weight)| {
            let mut lot = source();
            lot.id = format!("back-{n}");
            lot.source_load = format!("load-{n}");
            lot.truck = format!("truck-{n}");
            lot.amount = Amount { mass_ug: weight * POUND_UG, physical_water_ug: 0 };
            lot.carrying_cost = ExactMoney::from_quanta(q((100 + n as i128) * 1_000_000), basis());
            lot.reuse_authority = None;
            lot
        })
        .collect();
    let mut book = Book::new(t(1), basis(), sources).unwrap();
    for (n, &weight) in pounds.iter().enumerate() {
        let part = |id: &str, pounds: i128| SplitChild {
            id: format!("{id}-{n}"),
            amount: Amount { mass_ug: pounds * POUND_UG, physical_water_ug: 0 },
        };
        let children = vec![part("part", weight / 3), part("rest", weight - weight / 3)];
        let at = 10 + n as i64;
        accepted(&mut book, event(&format!("split-{n}"), at, Operation::Split { lot: format!("back-{n}"), children }));
        let mut paper = authority(Purpose::Reclaim, "reclaimer", weight * POUND_UG);
        paper.id = format!("permit-{n}");
        paper.source_load = format!("load-{n}");
        let handover = Operation::Transfer {
            lot: format!("part-{n}"),
            child: format!("gone-{n}"),
            purpose: Purpose::Reclaim,
            destination: "reclaimer".into(),
            authority: Some(paper),
            revolutions: None,
            charge: None,
            wash_water: None,
        };
        accepted(&mut book, event(&format!("reclaim-{n}"), at, handover));
        assert_eq!(book.occupied_trucks().unwrap()[&format!("truck-{n}")], (weight - weight / 3) * POUND_UG);
    }
    let balance = book.balance().unwrap();
    assert!(balance.cost_totals_rounded);
    assert_eq!(balance.active_cost.checked_add(&balance.terminal_cost).unwrap(), balance.opening_cost);
    let aboard: i128 = pounds.iter().map(|weight| weight - weight / 3).sum();
    assert_eq!(balance.active.mass_ug, aboard * POUND_UG);
}
