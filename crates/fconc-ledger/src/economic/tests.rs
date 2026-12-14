use super::*;
use fconc_core::econ::{
    CashClass, CashFlow, CashFlowId, DatedCause, DatedDiscount, ExactMoney, ExposureKey, ExposureTransition,
    LossComponent, PartyOrProject,
};
use fconc_core::money::{Currency, PriceBasis, PriceYear};

fn hash(n: u8) -> ContentHash {
    ContentHash([n; 32])
}

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn opening() -> Opening {
    Opening { anchor: ConcreteTime::from_micros(0), basis: basis() }
}

fn key(n: u8) -> ExposureKey {
    ExposureKey::new(
        hash(n),
        LossComponent::Remediation,
        ConcreteTime::from_micros(0),
        ConcreteTime::from_micros(1000),
        PartyOrProject::Project(hash(20)),
    )
    .unwrap()
}

fn value(major: i128) -> ExactMoney {
    ExactMoney::from_major(Rational::integer(major), basis()).unwrap()
}

fn event(n: u8, at: i64, transition: ExposureTransition) -> Event {
    Event {
        id: hash(n),
        event: EconomicEvent::new(
            DatedDiscount::new(ConcreteTime::from_micros(at), Rational::ONE).unwrap(),
            DatedCause::new(hash(n + 64), ConcreteTime::from_micros(at)),
            transition,
        ),
    }
}

fn recognition() -> Event {
    event(1, 0, ExposureTransition::Recognize { key: key(10), value: value(100) })
}

fn memory(records: &[Record]) -> Journal {
    let mut journal = Journal::new(CellId::MIN);
    for record in records {
        journal
            .append(journal.writer(), Principal::Service(hash(30)), stream(hash(31)), &record.encode().unwrap())
            .unwrap();
    }
    journal
}

fn refused<T>(result: Result<T>, expected: RefusalCode) {
    let error = match result {
        Ok(_) => panic!("expected {expected}"),
        Err(error) => error,
    };
    assert_eq!(error.refusal(), Some(expected), "{error}");
    assert_eq!(error.exit(), expected.exit());
}

#[test]
fn opening_has_literal_golden_bytes_and_every_prefix_is_rejected() {
    let record = Record::Opening(opening());
    let bytes = record.encode().unwrap();
    assert_eq!(bytes, [70, 67, 69, 67, 79, 78, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 234, 7, 3]);
    assert_eq!(Record::decode(&bytes).unwrap(), record);
    for length in 0..bytes.len() {
        refused(Record::decode(&bytes[..length]), RefusalCode::DigestMismatch);
    }
    for index in [7, 8, 17, 18, 21] {
        let mut changed = bytes.clone();
        changed[index] = 255;
        refused(Record::decode(&changed), RefusalCode::DigestMismatch);
    }
    let mut trailing = bytes;
    trailing.push(0);
    refused(Record::decode(&trailing), RefusalCode::DigestMismatch);
}

#[test]
fn all_monetary_axes_and_event_variants_round_trip_without_normalization() {
    let currencies = [Currency::Usd, Currency::Cad, Currency::Mxn, Currency::Eur, Currency::Jpy];
    let years = [
        PriceYear::Nominal { year: 2026 },
        PriceYear::Real { base_year: 2020, deflator: "supplied-CPI-é".into() },
        PriceYear::Unstated,
    ];
    let bases = [
        PriceBasis::MillNet,
        PriceBasis::FobPlant,
        PriceBasis::FobPort,
        PriceBasis::Delivered,
        PriceBasis::NetOfFreight,
        PriceBasis::Landed,
    ];
    for currency in currencies {
        for year in &years {
            for price_basis in bases {
                let money_basis = MonetaryBasis::new(currency, year.clone(), price_basis);
                let records = [
                    Record::Opening(Opening {
                        anchor: ConcreteTime::from_micros(i64::MIN),
                        basis: money_basis.clone(),
                    }),
                    Record::Event(event(
                        1,
                        0,
                        ExposureTransition::Recognize {
                            key: key(10),
                            value: ExactMoney::from_quanta(Rational::new(1, 3).unwrap(), money_basis.clone()),
                        },
                    )),
                    Record::Event(event(
                        2,
                        1,
                        ExposureTransition::Remeasure {
                            exposure: key(10).id(),
                            value: ExactMoney::from_quanta(Rational::new(2, 3).unwrap(), money_basis.clone()),
                        },
                    )),
                    Record::Event(event(
                        3,
                        2,
                        ExposureTransition::Settle {
                            exposure: key(10).id(),
                            cash: [
                                CashClass::Operating,
                                CashClass::Investing,
                                CashClass::DebtFinancing,
                                CashClass::OwnerTransfer,
                                CashClass::Tax,
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(index, class)| {
                                CashFlow::new(
                                    CashFlowId::new(hash(index as u8)),
                                    class,
                                    money_basis.money(index as i128),
                                    DatedDiscount::new(ConcreteTime::from_micros(2), Rational::ONE).unwrap(),
                                    hash(40),
                                    key(10).id(),
                                )
                                .unwrap()
                            })
                            .collect(),
                        },
                    )),
                    Record::Event(event(4, 3, ExposureTransition::Release { exposure: key(11).id() })),
                    Record::Event(event(
                        5,
                        4,
                        ExposureTransition::PartiallySettle {
                            exposure: key(10).id(),
                            remaining_value: ExactMoney::from_quanta(Rational::new(1, 7).unwrap(), money_basis.clone()),
                            cash: vec![
                                CashFlow::new(
                                    CashFlowId::new(hash(50)),
                                    CashClass::Operating,
                                    money_basis.money(3),
                                    DatedDiscount::new(ConcreteTime::from_micros(4), Rational::ONE).unwrap(),
                                    hash(40),
                                    key(10).id(),
                                )
                                .unwrap(),
                            ],
                        },
                    )),
                ];
                for record in records {
                    let encoded = record.encode().unwrap();
                    let decoded = Record::decode(&encoded).unwrap();
                    assert_eq!(decoded, record);
                    assert_eq!(decoded.encode().unwrap(), encoded);
                }
            }
        }
    }
}

#[test]
fn canonical_decoder_rejects_nonreduced_zero_negative_and_oversized_fields() {
    let bytes = Record::Event(recognition()).encode().unwrap();
    // Header, kind, operation id and time precede the first rational (discount factor).
    for (numerator, denominator) in [(2i128, 2i128), (1, 0), (-1, -1), (0, 1)] {
        let mut changed = bytes.clone();
        changed[49..65].copy_from_slice(&numerator.to_le_bytes());
        changed[65..81].copy_from_slice(&denominator.to_le_bytes());
        refused(Record::decode(&changed), RefusalCode::DigestMismatch);
    }
    let mut changed = bytes;
    changed[121] = 255; // Unknown transition tag.
    refused(Record::decode(&changed), RefusalCode::DigestMismatch);

    let cash = CashFlow::new(
        CashFlowId::new(hash(50)),
        CashClass::Operating,
        basis().money(1),
        DatedDiscount::new(ConcreteTime::from_micros(1), Rational::ONE).unwrap(),
        hash(40),
        key(10).id(),
    )
    .unwrap();
    let settle =
        Record::Event(event(2, 1, ExposureTransition::Settle { exposure: key(10).id(), cash: vec![cash.clone()] }));
    let mut encoded = settle.encode().unwrap();
    encoded[154..158].copy_from_slice(&((MAX_CASH + 1) as u32).to_le_bytes());
    refused(Record::decode(&encoded), RefusalCode::DigestMismatch);
    let oversized = Record::Event(event(
        2,
        1,
        ExposureTransition::Settle { exposure: key(10).id(), cash: vec![cash; MAX_CASH + 1] },
    ));
    refused(oversized.encode(), RefusalCode::QuantityOverflow);

    let oversized_text = Record::Opening(Opening {
        anchor: ConcreteTime::from_micros(0),
        basis: MonetaryBasis::new(
            Currency::Usd,
            PriceYear::Real { base_year: 2026, deflator: "a".repeat(MAX_TEXT + 1) },
            PriceBasis::Delivered,
        ),
    });
    refused(oversized_text.encode(), RefusalCode::QuantityOverflow);
}

#[test]
fn bounded_storage_checks_rows_body_and_aggregate_before_advancing_the_writer() {
    use crate::durable::{self, LoadLimits};
    use std::fs;

    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    struct Directory(std::path::PathBuf);
    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let directory = Directory(std::env::temp_dir().join(format!("fconc-economic-limits-{}", std::process::id())));
    fs::create_dir(&directory.0).unwrap();
    let path = directory.0.join("cell");
    let first = Record::Opening(opening()).encode().unwrap();
    let second = Record::Event(recognition()).encode().unwrap();
    let mut writer = DurableJournal::create(&path, CellId::MIN).unwrap();
    for body in [&first, &second] {
        writer.append(writer.writer(), Principal::Service(hash(30)), stream(hash(31)), body).unwrap();
    }
    let expected = writer.checkpoint().unwrap();
    drop(writer);
    let before = fs::read(path.join("HEAD")).unwrap();
    let exact =
        LoadLimits { rows: 2, body_bytes: second.len() as u64, history_bytes: (first.len() + second.len()) as u64 };
    assert_eq!(durable::verified_snapshot_bounded(&path, exact).unwrap().checkpoint(), expected);
    for limits in [
        LoadLimits { rows: 1, ..exact },
        LoadLimits { body_bytes: exact.body_bytes - 1, ..exact },
        LoadLimits { history_bytes: exact.history_bytes - 1, ..exact },
    ] {
        assert_eq!(
            durable::verified_snapshot_bounded(&path, limits).unwrap_err().refusal(),
            Some(RefusalCode::DigestMismatch)
        );
        assert_eq!(
            DurableJournal::open_bounded_validated::<(), StoreError>(&path, limits, |_| Ok(())).unwrap_err().refusal(),
            Some(RefusalCode::DigestMismatch)
        );
        assert_eq!(fs::read(path.join("HEAD")).unwrap(), before);
    }
    assert_eq!(durable::verify(&path).unwrap(), expected, "unrestricted generic API remains valid");
}

#[test]
fn authentic_hashes_do_not_bypass_domain_replay_or_identity_rules() {
    let start = Record::Opening(opening());
    let first = Record::Event(recognition());
    let twice = memory(&[start.clone(), first.clone(), first.clone()]);
    refused(rebuild(&twice, hash(31)), RefusalCode::IdReuse);

    let renamed = Record::Event(event(2, 0, ExposureTransition::Recognize { key: key(10), value: value(100) }));
    let duplicated_exposure = memory(&[start.clone(), first.clone(), renamed]);
    refused(rebuild(&duplicated_exposure, hash(31)), RefusalCode::ExposureDoubleCounted);

    let wrong_basis = Record::Event(event(
        2,
        1,
        ExposureTransition::Remeasure {
            exposure: key(10).id(),
            value: ExactMoney::from_quanta(
                Rational::ONE,
                MonetaryBasis::new(Currency::Cad, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered),
            ),
        },
    ));
    let journal = memory(&[start.clone(), first.clone(), wrong_basis]);
    let before = journal.checkpoint();
    refused(rebuild(&journal, hash(31)), RefusalCode::BasisMismatch);
    assert_eq!(journal.checkpoint(), before);

    refused(rebuild(&memory(&[first]), hash(31)), RefusalCode::DigestMismatch);
    refused(rebuild(&memory(&[start.clone(), start]), hash(31)), RefusalCode::DigestMismatch);
}

#[test]
fn unrelated_world_segment_and_opaque_records_refuse_before_projection_escapes() {
    for alien in
        [Stream { world: WorldKind::Replay, segment: hash(31) }, Stream { world: WorldKind::Sim, segment: hash(32) }]
    {
        let mut journal = memory(&[Record::Opening(opening())]);
        journal
            .append(
                journal.writer(),
                Principal::Service(hash(30)),
                alien,
                &Record::Event(recognition()).encode().unwrap(),
            )
            .unwrap();
        refused(rebuild(&journal, hash(31)), RefusalCode::DigestMismatch);
    }
    let mut journal = memory(&[Record::Opening(opening())]);
    journal.append(journal.writer(), Principal::Service(hash(30)), stream(hash(31)), b"opaque").unwrap();
    refused(rebuild(&journal, hash(31)), RefusalCode::DigestMismatch);
}

fn installment(cash_id: ContentHash, remaining_value: ExactMoney) -> Record {
    let cash = CashFlow::new(
        CashFlowId::new(cash_id),
        CashClass::Operating,
        basis().money(1),
        DatedDiscount::new(ConcreteTime::from_micros(1), Rational::ONE).unwrap(),
        hash(40),
        key(10).id(),
    )
    .unwrap();
    Record::Event(event(
        2,
        1,
        ExposureTransition::PartiallySettle { exposure: key(10).id(), cash: vec![cash], remaining_value },
    ))
}

#[test]
fn partial_settlement_has_a_distinct_canonical_tag_and_checks_its_remaining_value_encoding() {
    let record = installment(hash(50), value(80));
    let bytes = record.encode().unwrap();
    assert_eq!(&bytes[..8], b"FCECON\0\x01");
    assert_eq!(bytes[121], 4, "existing tags 0 through 3 keep their original meanings");
    assert_eq!(&bytes[122..154], key(10).id().content_hash().as_bytes());
    assert_eq!(&bytes[154..170], &80_000_000i128.to_le_bytes());
    assert_eq!(&bytes[170..186], &1i128.to_le_bytes());
    assert_eq!(&bytes[186..195], &[0, 0, 234, 7, 3, 1, 0, 0, 0]);
    assert_eq!(Record::decode(&bytes).unwrap(), record);
    for len in 0..bytes.len() {
        refused(Record::decode(&bytes[..len]), RefusalCode::DigestMismatch);
    }
    let mut changed = bytes.clone();
    changed[154..170].copy_from_slice(&2i128.to_le_bytes());
    changed[170..186].copy_from_slice(&2i128.to_le_bytes());
    refused(Record::decode(&changed), RefusalCode::DigestMismatch);
    let mut changed = bytes.clone();
    changed[191..195].copy_from_slice(&((MAX_CASH + 1) as u32).to_le_bytes());
    refused(Record::decode(&changed), RefusalCode::DigestMismatch);
    let mut changed = bytes;
    changed.push(0);
    refused(Record::decode(&changed), RefusalCode::DigestMismatch);
}

#[test]
fn legacy_full_settlement_keeps_its_literal_version_one_bytes() {
    let exposure = ExposureId::from_content_hash(hash(11));
    let cash = CashFlow::new(
        CashFlowId::new(hash(50)),
        CashClass::Operating,
        basis().money(1),
        DatedDiscount::new(ConcreteTime::from_micros(1), Rational::ONE).unwrap(),
        hash(40),
        exposure,
    )
    .unwrap();
    let record = Record::Event(event(2, 1, ExposureTransition::Settle { exposure, cash: vec![cash] }));
    // Literal legacy FCECON v1 full-settlement layout; adding tag 4 must not rewrite old bytes.
    let golden = concat!(
        "464345434f4e000101020202020202020202020202020202020202020202020202020202020202020201000000000000",
        "000100000000000000000000000000000001000000000000000000000000000000424242424242424242424242424242",
        "42424242424242424242424242424242420100000000000000020b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b",
        "0b0b0b0b0b0b0b0b0b0b0100000032323232323232323232323232323232323232323232323232323232323232320001",
        "0000000000000000000000000000000000ea070301000000000000000100000000000000000000000000000001000000",
        "00000000000000000000000028282828282828282828282828282828282828282828282828282828282828280b0b0b0b",
        "0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b",
    );
    let bytes: Vec<_> =
        (0..golden.len()).step_by(2).map(|at| u8::from_str_radix(&golden[at..at + 2], 16).unwrap()).collect();
    assert_eq!(bytes.len(), 316);
    assert_eq!(record.encode().unwrap(), bytes);
    assert_eq!(Record::decode(&bytes).unwrap(), record);
}

#[test]
fn hash_valid_partial_settlement_with_negative_remaining_loss_is_refused_by_replay() {
    let journal = memory(&[Record::Opening(opening()), Record::Event(recognition()), installment(hash(50), value(-1))]);
    refused(rebuild(&journal, hash(31)), RefusalCode::InfeasibleAction);
}

#[test]
fn partial_settlements_share_the_global_cash_flow_budget_with_full_settlements() {
    let exposure = key(10).id();
    let payment = |index: usize| {
        let mut id = [0; 32];
        id[..8].copy_from_slice(&(index as u64).to_le_bytes());
        CashFlow::new(
            CashFlowId::new(ContentHash(id)),
            CashClass::Operating,
            basis().money(0),
            DatedDiscount::new(ConcreteTime::from_micros(1), Rational::ONE).unwrap(),
            hash(40),
            exposure,
        )
        .unwrap()
    };
    let full_budget = event(
        2,
        1,
        ExposureTransition::PartiallySettle {
            exposure,
            cash: (0..MAX_CASH).map(payment).collect(),
            remaining_value: value(100),
        },
    );
    let mut journal = memory(&[Record::Opening(opening()), Record::Event(recognition()), Record::Event(full_budget)]);
    let projection = rebuild(&journal, hash(31)).unwrap();
    assert_eq!(projection.book().cash_flows().count(), MAX_CASH);
    let extra = event(
        3,
        1,
        ExposureTransition::PartiallySettle { exposure, cash: vec![payment(MAX_CASH)], remaining_value: value(100) },
    );
    let body = Record::Event(extra.clone()).encode().unwrap();
    refused(projection.candidate(&extra, body.len()), RefusalCode::QuantityOverflow);
    let final_cash = event(3, 1, ExposureTransition::Settle { exposure, cash: vec![payment(MAX_CASH)] });
    refused(projection.candidate(&final_cash, body.len()), RefusalCode::QuantityOverflow);
    journal.append(journal.writer(), Principal::Service(hash(30)), stream(hash(31)), &body).unwrap();
    refused(rebuild(&journal, hash(31)), RefusalCode::QuantityOverflow);
}
