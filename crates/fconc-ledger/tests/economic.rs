//! Durable supplied-Sim exposure lifetimes, exact retries and independent semantic verification.

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::econ::{
    CashClass, CashFlow, CashFlowId, DatedCause, DatedDiscount, EconomicEvent, ExactMoney, ExposureKey, ExposureState,
    ExposureTransition, LossComponent, MonetaryBasis, PartyOrProject,
};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;
use fconc_ledger::durable::{DurableJournal, recover};
use fconc_ledger::economic::{self, EconomicJournal, Event, Opening, Record};
use fconc_ledger::journal::{CellId, Principal, Stream, WorldKind};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct Directory(PathBuf);

impl Directory {
    fn new() -> Self {
        let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("fconc-economic-{}-{id}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn store(&self) -> PathBuf {
        self.0.join("cell")
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn hash(n: u8) -> ContentHash {
    ContentHash([n; 32])
}

fn author() -> Principal {
    Principal::Service(hash_bytes(b"supplied-economic-simulation"))
}

fn segment() -> ContentHash {
    hash_bytes(b"economic-test-segment")
}

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn opening() -> Opening {
    Opening { anchor: ConcreteTime::from_micros(0), basis: basis() }
}

fn key(n: u8, component: LossComponent) -> ExposureKey {
    ExposureKey::new(
        hash(n),
        component,
        ConcreteTime::from_micros(0),
        ConcreteTime::from_micros(2000),
        PartyOrProject::Project(hash(20)),
    )
    .unwrap()
}

fn value(major: i128) -> ExactMoney {
    ExactMoney::from_major(Rational::integer(major), basis()).unwrap()
}

fn dated(at: i64, factor: Rational) -> DatedDiscount {
    DatedDiscount::new(ConcreteTime::from_micros(at), factor).unwrap()
}

fn event(n: u8, at: i64, factor: Rational, transition: ExposureTransition) -> Event {
    Event {
        id: hash(n),
        event: EconomicEvent::new(
            dated(at, factor),
            DatedCause::new(hash(n + 64), ConcreteTime::from_micros(at)),
            transition,
        ),
    }
}

fn events() -> Vec<Event> {
    let repair = key(10, LossComponent::Remediation);
    let warranty = key(11, LossComponent::Warranty);
    let delay = key(12, LossComponent::Delay);
    let factor = Rational::new(10, 11).unwrap();
    let cash = CashFlow::new(
        CashFlowId::new(hash(50)),
        CashClass::Operating,
        basis().money(200 * Currency::Usd.quanta_per_major()),
        dated(1000, factor),
        hash(40),
        repair.id(),
    )
    .unwrap();
    vec![
        event(1, 0, Rational::ONE, ExposureTransition::Recognize { key: repair.clone(), value: value(100) }),
        event(2, 10, Rational::ONE, ExposureTransition::Recognize { key: warranty, value: value(25) }),
        event(3, 20, Rational::ONE, ExposureTransition::Recognize { key: delay.clone(), value: value(10) }),
        event(4, 100, Rational::ONE, ExposureTransition::Remeasure { exposure: repair.id(), value: value(150) }),
        event(5, 200, Rational::ONE, ExposureTransition::Release { exposure: delay.id() }),
        event(6, 1000, factor, ExposureTransition::Settle { exposure: repair.id(), cash: vec![cash] }),
    ]
}

fn refused<T>(result: economic::Result<T>, expected: RefusalCode) {
    let error = match result {
        Ok(_) => panic!("expected refusal {expected}"),
        Err(error) => error,
    };
    assert_eq!(error.refusal(), Some(expected), "{error}");
    assert_eq!(error.exit(), expected.exit());
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, at: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                files.insert(path.strip_prefix(root).unwrap().to_path_buf(), fs::read(path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(root, root, &mut files);
    files
}

#[test]
fn oversized_opaque_history_is_refused_before_loading_a_writer_or_changing_its_epoch() {
    let directory = Directory::new();
    let path = directory.store();
    let mut opaque = DurableJournal::create(&path, CellId::MIN).unwrap();
    opaque
        .append(
            opaque.writer(),
            author(),
            Stream { world: WorldKind::Sim, segment: segment() },
            &Record::Opening(opening()).encode().unwrap(),
        )
        .unwrap();
    // This body is valid for generic CAS storage, but exceeds the economic format's bound.
    let body = vec![42; 4 * 1024 * 1024 + 1];
    let checkpoint =
        opaque.append(opaque.writer(), author(), Stream { world: WorldKind::Sim, segment: segment() }, &body).unwrap();
    drop(opaque);
    assert_eq!(fconc_ledger::durable::verify(&path).unwrap(), checkpoint);
    let before = snapshot(&path);
    refused(economic::verify_store(&path, segment(), None), RefusalCode::DigestMismatch);
    refused(EconomicJournal::open(&path, segment()), RefusalCode::DigestMismatch);
    assert_eq!(snapshot(&path), before);
}

#[test]
fn complete_lifecycle_preserves_open_liability_actual_cash_pv_and_original_receipts_across_restart() {
    let directory = Directory::new();
    let path = directory.store();
    let mut disk = EconomicJournal::create(&path, CellId::MIN, segment(), author(), opening()).unwrap();
    let source = events();
    let mut receipts = Vec::new();
    for event in &source {
        receipts.push(disk.append(disk.writer(), author(), event).unwrap());
    }
    let checkpoint = disk.checkpoint().unwrap();
    assert_eq!(checkpoint.seq, 7);
    assert_eq!(disk.event_count().unwrap(), 6);
    let book = disk.book().unwrap().clone();
    assert_eq!(book.exposure(key(10, LossComponent::Remediation).id()).unwrap().state(), ExposureState::Settled);
    assert_eq!(book.exposure(key(11, LossComponent::Warranty).id()).unwrap().state(), ExposureState::Open);
    assert_eq!(book.exposure(key(12, LossComponent::Delay).id()).unwrap().state(), ExposureState::Released);
    assert_eq!(book.totals().cash_pv().major().unwrap(), Rational::new(2000, 11).unwrap());
    assert_eq!(book.totals().open_liability_pv().major().unwrap(), Rational::integer(25));
    assert_eq!(book.totals().accounted_pv().unwrap().major().unwrap(), Rational::new(2275, 11).unwrap());
    assert_eq!(book.totals().reconciliation_residual().unwrap().quanta(), Rational::ZERO);
    let old_writer = disk.writer();
    drop(disk);

    let before_verify = snapshot(&path);
    let (verified, projection) = economic::verify_store(&path, segment(), Some(checkpoint)).unwrap();
    assert_eq!(verified, checkpoint);
    assert_eq!(projection.book(), &book);
    assert_eq!(snapshot(&path), before_verify, "verification must not advance the epoch or write a projection");
    for receipt in &receipts {
        assert_eq!(projection.receipt(receipt.event_id), Some(*receipt));
    }

    let mut reopened = EconomicJournal::open(&path, segment()).unwrap();
    assert_eq!(reopened.book().unwrap(), &book);
    refused(reopened.append(old_writer, author(), &source[0]), RefusalCode::WriterFenced);
    let before_retries = snapshot(&path);
    for (event, receipt) in source.iter().zip(&receipts) {
        assert_eq!(reopened.append(reopened.writer(), author(), event).unwrap(), *receipt);
    }
    assert_eq!(reopened.checkpoint().unwrap(), checkpoint);
    assert_eq!(reopened.book().unwrap(), &book);
    assert_eq!(snapshot(&path), before_retries);
}

#[test]
fn changed_operation_or_author_and_new_alias_for_old_exposure_leave_every_byte_unchanged() {
    let directory = Directory::new();
    let path = directory.store();
    let mut disk = EconomicJournal::create(&path, CellId::MIN, segment(), author(), opening()).unwrap();
    let first = events().remove(0);
    disk.append(disk.writer(), author(), &first).unwrap();
    let before = snapshot(&path);
    let book = disk.book().unwrap().clone();
    let changed = event(
        1,
        0,
        Rational::ONE,
        ExposureTransition::Recognize { key: key(10, LossComponent::Remediation), value: value(101) },
    );
    refused(disk.append(disk.writer(), author(), &changed), RefusalCode::IdReuse);
    refused(disk.append(disk.writer(), Principal::Human(hash(99)), &first), RefusalCode::IdReuse);

    let renamed = Event { id: hash(2), event: first.event.clone() };
    refused(disk.append(disk.writer(), author(), &renamed), RefusalCode::ExposureDoubleCounted);
    assert_eq!(disk.book().unwrap(), &book);
    assert_eq!(snapshot(&path), before);
}

#[test]
fn basis_time_and_cash_ownership_failures_do_not_publish_partial_events() {
    let directory = Directory::new();
    let path = directory.store();
    let mut disk = EconomicJournal::create(&path, CellId::MIN, segment(), author(), opening()).unwrap();
    let repair = key(10, LossComponent::Remediation).id();
    let source = events();
    disk.append(disk.writer(), author(), &source[0]).unwrap();
    disk.append(disk.writer(), author(), &source[3]).unwrap();
    let before = snapshot(&path);
    let book = disk.book().unwrap().clone();

    let wrong_basis = event(
        7,
        200,
        Rational::ONE,
        ExposureTransition::Remeasure {
            exposure: repair,
            value: ExactMoney::from_quanta(
                Rational::ONE,
                MonetaryBasis::new(Currency::Cad, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered),
            ),
        },
    );
    refused(disk.append(disk.writer(), author(), &wrong_basis), RefusalCode::BasisMismatch);
    let stale = event(8, 99, Rational::ONE, ExposureTransition::Release { exposure: repair });
    refused(disk.append(disk.writer(), author(), &stale), RefusalCode::TimeOverflow);

    let wrong_payment = CashFlow::new(
        CashFlowId::new(hash(51)),
        CashClass::Operating,
        basis().money(10),
        dated(200, Rational::ONE),
        hash(40),
        key(11, LossComponent::Warranty).id(),
    )
    .unwrap();
    let wrong_owner =
        event(9, 200, Rational::ONE, ExposureTransition::Settle { exposure: repair, cash: vec![wrong_payment] });
    refused(disk.append(disk.writer(), author(), &wrong_owner), RefusalCode::ExposureDoubleCounted);
    assert_eq!(disk.book().unwrap(), &book);
    assert_eq!(snapshot(&path), before);
    // Rejected event identities are not reserved; a corrected event can use the same identity.
    let corrected = event(9, 200, Rational::ONE, ExposureTransition::Release { exposure: repair });
    disk.append(disk.writer(), author(), &corrected).unwrap();
    assert_eq!(disk.book().unwrap().exposure(repair).unwrap().state(), ExposureState::Released);
}

#[test]
fn independent_checkpoint_and_mixed_stream_refusals_are_read_only() {
    let directory = Directory::new();
    let path = directory.store();
    let mut disk = EconomicJournal::create(&path, CellId::MIN, segment(), author(), opening()).unwrap();
    let original = disk.checkpoint().unwrap();
    disk.append(disk.writer(), author(), &events()[0]).unwrap();
    drop(disk);
    let before = snapshot(&path);
    refused(economic::verify_store(&path, segment(), Some(original)), RefusalCode::RestoreFrontierMismatch);
    refused(economic::verify_store(&path, hash(99), None), RefusalCode::DigestMismatch);
    refused(EconomicJournal::open(&path, hash(99)), RefusalCode::DigestMismatch);
    assert_eq!(snapshot(&path), before);
}

#[test]
fn valid_generic_journal_hashes_cannot_certify_duplicate_economic_loss() {
    let directory = Directory::new();
    let path = directory.store();
    let mut opaque = DurableJournal::create(&path, CellId::MIN).unwrap();
    let stream = Stream { world: WorldKind::Sim, segment: segment() };
    let first = events().remove(0);
    for record in [
        Record::Opening(opening()),
        Record::Event(first.clone()),
        Record::Event(Event { id: hash(2), event: first.event }),
    ] {
        opaque.append(opaque.writer(), author(), stream, &record.encode().unwrap()).unwrap();
    }
    drop(opaque);
    let before = snapshot(&path);
    refused(economic::verify_store(&path, segment(), None), RefusalCode::ExposureDoubleCounted);
    assert_eq!(snapshot(&path), before);
    refused(EconomicJournal::open(&path, segment()), RefusalCode::ExposureDoubleCounted);
    assert_eq!(snapshot(&path), before, "semantic refusal must precede writer epoch publication");
}

#[test]
fn interrupted_tail_requires_explicit_recovery_and_exact_retry_does_not_duplicate_cash() {
    let directory = Directory::new();
    let path = directory.store();
    let mut disk = EconomicJournal::create(&path, CellId::MIN, segment(), author(), opening()).unwrap();
    let source = events();
    let mut last = None;
    for event in &source {
        last = Some(disk.append(disk.writer(), author(), event).unwrap());
    }
    let last = last.unwrap();
    let book = disk.book().unwrap().clone();
    drop(disk);
    let mut journal = OpenOptions::new().append(true).open(path.join("journal")).unwrap();
    journal.write_all(b"torn-economic-record").unwrap();
    journal.sync_all().unwrap();
    drop(journal);
    refused(economic::verify_store(&path, segment(), None), RefusalCode::InterruptedPublishUnrecovered);
    refused(EconomicJournal::open(&path, segment()), RefusalCode::InterruptedPublishUnrecovered);

    recover(&path, last.checkpoint).unwrap();
    let mut reopened = EconomicJournal::open(&path, segment()).unwrap();
    assert_eq!(reopened.book().unwrap(), &book);
    assert_eq!(reopened.append(reopened.writer(), author(), source.last().unwrap()).unwrap(), last);
    assert_eq!(reopened.checkpoint().unwrap(), last.checkpoint);
    assert_eq!(reopened.book().unwrap().cash_flows().count(), 1);
}

#[test]
fn committed_byte_corruption_cannot_be_recovered_as_an_uncommitted_tail() {
    let directory = Directory::new();
    let path = directory.store();
    let mut disk = EconomicJournal::create(&path, CellId::MIN, segment(), author(), opening()).unwrap();
    disk.append(disk.writer(), author(), &events()[0]).unwrap();
    drop(disk);
    let journal_path = path.join("journal");
    let mut bytes = fs::read(&journal_path).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&journal_path, bytes).unwrap();
    refused(economic::verify_store(&path, segment(), None), RefusalCode::DigestMismatch);
    refused(EconomicJournal::open(&path, segment()), RefusalCode::DigestMismatch);
}

#[test]
fn uncertain_append_hides_projection_and_old_retry_receipts_until_explicit_recovery() {
    let directory = Directory::new();
    let path = directory.store();
    let mut disk = EconomicJournal::create(&path, CellId::MIN, segment(), author(), opening()).unwrap();
    let source = events();
    let original = disk.append(disk.writer(), author(), &source[0]).unwrap();
    let before = disk.book().unwrap().clone();
    fs::write(path.join("staging/pending"), b"injected economic publication obstruction").unwrap();
    refused(disk.append(disk.writer(), author(), &source[1]), RefusalCode::InterruptedPublishUnrecovered);
    refused(disk.book(), RefusalCode::InterruptedPublishUnrecovered);
    refused(disk.event_count(), RefusalCode::InterruptedPublishUnrecovered);
    refused(disk.checkpoint(), RefusalCode::InterruptedPublishUnrecovered);
    refused(disk.append(disk.writer(), author(), &source[0]), RefusalCode::InterruptedPublishUnrecovered);
    drop(disk);
    refused(
        economic::verify_store(&path, segment(), Some(original.checkpoint)),
        RefusalCode::InterruptedPublishUnrecovered,
    );
    recover(&path, original.checkpoint).unwrap();
    let mut reopened = EconomicJournal::open(&path, segment()).unwrap();
    assert_eq!(reopened.book().unwrap(), &before);
    assert_eq!(reopened.append(reopened.writer(), author(), &source[0]).unwrap(), original);
    let next = reopened.append(reopened.writer(), author(), &source[1]).unwrap();
    assert_eq!(next.checkpoint.seq, original.checkpoint.seq + 1);
}

#[test]
fn partial_cash_and_remaining_loss_survive_restart_without_double_payment() {
    let directory = Directory::new();
    let path = directory.store();
    let mut disk = EconomicJournal::create(&path, CellId::MIN, segment(), author(), opening()).unwrap();
    disk.append(disk.writer(), author(), &events()[0]).unwrap();
    let repair = key(10, LossComponent::Remediation).id();
    let cash = |n, amount, at, factor| {
        CashFlow::new(
            CashFlowId::new(hash(n)),
            CashClass::Operating,
            value(amount).to_money().unwrap(),
            dated(at, factor),
            hash(40),
            repair,
        )
        .unwrap()
    };
    let first_cash = cash(51, 30, 250, Rational::new(19, 20).unwrap());
    let partial = |remaining_value| {
        event(
            7,
            500,
            Rational::new(9, 10).unwrap(),
            ExposureTransition::PartiallySettle { exposure: repair, cash: vec![first_cash.clone()], remaining_value },
        )
    };
    let source = partial(value(80));
    let receipt = disk.append(disk.writer(), author(), &source).unwrap();
    let book = disk.book().unwrap().clone();
    assert_eq!(book.exposure(repair).unwrap().state(), ExposureState::Open);
    assert_eq!(book.totals().cash().quanta(), 30_000_000);
    assert_eq!(book.totals().cash_pv().major().unwrap(), Rational::new(57, 2).unwrap());
    assert_eq!(book.totals().open_liability_pv().major().unwrap(), Rational::integer(72));
    assert_eq!(book.totals().reconciliation_residual().unwrap().quanta(), Rational::ZERO);
    let before = snapshot(&path);
    assert_eq!(disk.append(disk.writer(), author(), &source).unwrap(), receipt);
    refused(disk.append(disk.writer(), author(), &partial(value(81))), RefusalCode::IdReuse);
    let invalid = event(
        8,
        600,
        Rational::new(4, 5).unwrap(),
        ExposureTransition::PartiallySettle {
            exposure: repair,
            cash: vec![cash(52, 10, 550, Rational::new(17, 20).unwrap())],
            remaining_value: value(-1),
        },
    );
    refused(disk.append(disk.writer(), author(), &invalid), RefusalCode::InfeasibleAction);
    assert_eq!(disk.book().unwrap(), &book);
    assert_eq!(snapshot(&path), before);
    drop(disk);

    let before = snapshot(&path);
    let (checkpoint, projected) = economic::verify_store(&path, segment(), Some(receipt.checkpoint)).unwrap();
    assert_eq!(checkpoint, receipt.checkpoint);
    assert_eq!(projected.book(), &book);
    assert_eq!(projected.receipt(source.id), Some(receipt));
    assert_eq!(snapshot(&path), before);
    let mut reopened = EconomicJournal::open(&path, segment()).unwrap();
    assert_eq!(reopened.book().unwrap(), &book);
    assert_eq!(reopened.append(reopened.writer(), author(), &source).unwrap(), receipt);
    let duplicated = event(
        8,
        1000,
        Rational::new(4, 5).unwrap(),
        ExposureTransition::Settle { exposure: repair, cash: vec![first_cash] },
    );
    refused(reopened.append(reopened.writer(), author(), &duplicated), RefusalCode::ExposureDoubleCounted);
    let final_event = event(
        8,
        1000,
        Rational::new(4, 5).unwrap(),
        ExposureTransition::Settle { exposure: repair, cash: vec![cash(52, 90, 750, Rational::new(17, 20).unwrap())] },
    );
    let final_receipt = reopened.append(reopened.writer(), author(), &final_event).unwrap();
    let final_book = reopened.book().unwrap().clone();
    assert_eq!(final_book.exposure(repair).unwrap().state(), ExposureState::Settled);
    assert_eq!(final_book.cash_flows().count(), 2);
    assert_eq!(final_book.totals().cash().quanta(), 120_000_000);
    assert_eq!(final_book.totals().accounted_pv().unwrap().major().unwrap(), Rational::integer(105));
    assert_eq!(reopened.append(reopened.writer(), author(), &source).unwrap(), receipt);
    assert_eq!(reopened.checkpoint().unwrap(), final_receipt.checkpoint);
    drop(reopened);
    let (_, projected) = economic::verify_store(&path, segment(), Some(final_receipt.checkpoint)).unwrap();
    assert_eq!(projected.book(), &final_book);
}
