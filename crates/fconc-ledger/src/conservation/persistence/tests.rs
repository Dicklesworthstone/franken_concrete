use super::*;
use crate::conservation::*;
use fconc_core::blake3::hash_bytes;
use fconc_core::units::balance::Element;
use fconc_core::units::{HeatingValue, Rational};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn hash(n: u8) -> ContentHash {
    ContentHash([n; 32])
}

fn key(compartment: &str, species: &str) -> StockKey {
    StockKey { compartment: compartment.into(), species: species.into() }
}

fn stock(compartment: &str, species: &str, moles: i128) -> Stock {
    Stock { key: key(compartment, species), moles: Rational::integer(moles) }
}

fn opening() -> Opening {
    use Element::{C, Ca, O};
    Opening {
        species: vec![
            Species { id: "CaCO3".into(), atoms: [(Ca, 1), (C, 1), (O, 3)].into() },
            Species { id: "CaO".into(), atoms: [(Ca, 1), (O, 1)].into() },
            Species { id: "CO2".into(), atoms: [(C, 1), (O, 2)].into() },
        ],
        reactions: vec![Reaction {
            id: "calcination".into(),
            enthalpy_claim: hash(10),
            stoichiometry: [("CaCO3".into(), -1), ("CaO".into(), 1), ("CO2".into(), 1)].into(),
        }],
        inventory: vec![stock("kiln", "CaCO3", 2)],
    }
}

fn energy(quanta: i128) -> EnergyAmount {
    EnergyAmount { quanta, basis: HeatingValue::Higher }
}

fn complete_transition() -> Transition {
    Transition {
        cause: hash(1),
        flows: vec![BoundaryFlow {
            key: key("kiln", "CaCO3"),
            boundary: "quarry".into(),
            direction: Direction::Input,
            moles: Rational::ONE,
            evidence: hash(11),
        }],
        transfers: vec![Transfer {
            species: "CO2".into(),
            from: "kiln".into(),
            to: "Gas".into(),
            moles: Rational::integer(3),
        }],
        reactions: vec![ReactionExtent {
            reaction: "calcination".into(),
            compartment: "kiln".into(),
            moles: Rational::integer(3),
        }],
        closing: vec![
            stock("kiln", "CaCO3", 0),
            stock("kiln", "CaO", 3),
            stock("kiln", "CO2", 0),
            stock("Gas", "CO2", 3),
        ],
        energy: vec![EnergyBalance {
            key: "kiln".into(),
            basis: HeatingValue::Higher,
            opening: energy(10),
            inputs: vec![energy(30)],
            outputs: vec![energy(20)],
            closing: energy(20),
        }],
        deliveries: vec![DeliveryReconciliation {
            load: "load-1".into(),
            ticketed: 100,
            rejected: 10,
            returned: 20,
            delivered: 70,
        }],
        journals: vec![BalancedJournalEntry {
            id: "entry-1".into(),
            currency: "USD".into(),
            price_year: 2026,
            postings: vec![
                Posting { account: "inventory".into(), debit: 100, credit: 0 },
                Posting { account: "payable".into(), debit: 0, credit: 100 },
            ],
        }],
    }
}

fn transfer_to_storage() -> Transition {
    Transition {
        cause: hash(2),
        flows: vec![],
        reactions: vec![],
        energy: vec![],
        deliveries: vec![],
        journals: vec![],
        transfers: vec![Transfer {
            species: "CO2".into(),
            from: "Gas".into(),
            to: "Stored".into(),
            moles: Rational::integer(3),
        }],
        closing: vec![stock("Gas", "CO2", 0), stock("Stored", "CO2", 3)],
    }
}

fn author() -> Principal {
    Principal::Service(hash_bytes(b"conserved-test-principal"))
}

fn segment() -> ContentHash {
    hash_bytes(b"conserved-test-segment")
}

fn memory(records: &[Record]) -> Journal {
    let mut journal = Journal::new(CellId::MIN);
    for record in records {
        journal.append(journal.writer(), author(), stream(segment()), &record.encode().unwrap()).unwrap();
    }
    journal
}

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        Self(std::env::temp_dir().join(format!(
            "fconc-conserved-{}-{}-{stamp}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        )))
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn canonical_opening_has_a_fixed_golden_version_and_roundtrips_every_transition_field() {
    let empty = Record::Opening(Opening { species: vec![], reactions: vec![], inventory: vec![] });
    let mut golden = b"FCCONS\0\x01".to_vec();
    golden.extend_from_slice(&[0; 13]); // Opening tag + three u32 vector counts.
    assert_eq!(empty.encode().unwrap(), golden);
    assert_eq!(Record::decode(&golden).unwrap(), empty);
    for record in [Record::Opening(opening()), Record::Transition(complete_transition())] {
        let bytes = record.encode().unwrap();
        assert_eq!(Record::decode(&bytes).unwrap(), record);
        assert_eq!(Record::decode(&bytes).unwrap().encode().unwrap(), bytes);
        for length in 0..bytes.len() {
            assert_eq!(
                Record::decode(&bytes[..length]).unwrap_err().refusal(),
                Some(RefusalCode::DigestMismatch),
                "prefix {length}"
            );
        }
    }
}

#[test]
fn codec_refuses_oversized_counts_text_versions_trailing_bytes_and_nonreduced_rationals() {
    let record = Record::Opening(opening());
    let bytes = record.encode().unwrap();
    let mut changed = bytes.clone();
    changed[7] = 2;
    assert_eq!(Record::decode(&changed).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    changed = bytes.clone();
    changed[8] = 99;
    assert_eq!(Record::decode(&changed).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    changed = bytes.clone();
    changed.push(0);
    assert_eq!(Record::decode(&changed).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    changed = bytes.clone();
    changed[9..13].copy_from_slice(&4097u32.to_le_bytes());
    assert_eq!(Record::decode(&changed).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    changed = bytes;
    let tail = changed.len() - 32;
    changed[tail..tail + 16].copy_from_slice(&2i128.to_le_bytes());
    changed[tail + 16..].copy_from_slice(&2i128.to_le_bytes());
    assert_eq!(Record::decode(&changed).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    assert_eq!(Record::decode(&vec![0; MAX_BYTES + 1]).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    let mut huge = opening();
    huge.species[0].id = "x".repeat(MAX_TEXT + 1);
    assert_eq!(Record::Opening(huge).encode().unwrap_err().refusal(), Some(RefusalCode::QuantityOverflow));
    let mut huge = opening();
    huge.inventory = vec![stock("a", "CO2", 0); MAX_ITEMS + 1];
    assert_eq!(Record::Opening(huge).encode().unwrap_err().refusal(), Some(RefusalCode::QuantityOverflow));
}

#[test]
fn reordered_or_duplicate_formula_map_entries_have_no_alternate_canonical_encoding() {
    let record = Record::Opening(Opening {
        species: vec![Species { id: "CO2".into(), atoms: [(Element::C, 1), (Element::O, 2)].into() }],
        reactions: vec![],
        inventory: vec![],
    });
    let bytes = record.encode().unwrap();
    assert_eq!(bytes[22], 1); // C tag: header 8 + kind 1 + count 4 + text 5 + map count 4.
    assert_eq!(bytes[27], 3); // O follows C in the declared Element ordering.
    let mut reordered = bytes.clone();
    reordered[22..27].copy_from_slice(&bytes[27..32]);
    reordered[27..32].copy_from_slice(&bytes[22..27]);
    assert_eq!(Record::decode(&reordered).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    let mut duplicate = bytes;
    duplicate[27] = duplicate[22];
    assert_eq!(Record::decode(&duplicate).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
}

#[test]
fn independent_rebuild_rechecks_domains_after_valid_cas_journal_and_mmr_integrity() {
    let good = memory(&[Record::Opening(opening()), Record::Transition(complete_transition())]);
    let rebuilt = rebuild(&good, segment()).unwrap();
    assert_eq!(
        rebuilt.inventory().iter().find(|value| value.key == key("Gas", "CO2")).unwrap().moles,
        Rational::integer(3)
    );
    let mut invalid = complete_transition();
    invalid.closing[3].moles = Rational::ZERO;
    let bad = memory(&[Record::Opening(opening()), Record::Transition(invalid)]);
    crate::journal::replay(bad.checkpoint(), bad.rows(), bad.cas()).unwrap();
    assert_eq!(rebuild(&bad, segment()).unwrap_err().refusal(), Some(RefusalCode::ConservationViolation));
}

#[test]
fn rebuild_rejects_missing_or_repeated_openings_opaque_rows_and_wrong_world_or_segment() {
    let missing = memory(&[Record::Transition(complete_transition())]);
    assert_eq!(rebuild(&missing, segment()).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    let repeated = memory(&[Record::Opening(opening()), Record::Opening(opening())]);
    assert_eq!(rebuild(&repeated, segment()).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    for target in [stream(segment()), Stream { world: WorldKind::Real, segment: segment() }, stream(hash(40))] {
        let mut journal = memory(&[Record::Opening(opening())]);
        journal.append(journal.writer(), author(), target, b"unrelated opaque row").unwrap();
        assert_eq!(rebuild(&journal, segment()).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    }
}

#[test]
fn durable_append_reopens_to_exact_inventory_and_preserves_writer_fencing() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let mut journal = ConservedJournal::create(&fixture.0, CellId::MIN, segment(), author(), opening()).unwrap();
    let old_writer = journal.writer();
    let published = journal.append(old_writer, author(), &complete_transition()).unwrap();
    assert_eq!(published.checkpoint.seq, 2);
    assert_eq!(published.audit.additional_checks, [1, 1, 1]);
    let before = journal.inventory().unwrap();
    assert_eq!(verify_store(&fixture.0, segment(), None).unwrap_err().refusal(), Some(RefusalCode::WriterFenced));
    drop(journal);
    let head = fs::read(fixture.0.join("HEAD")).unwrap();
    assert_eq!(verify_store(&fixture.0, segment(), None).unwrap(), (published.checkpoint, before.clone()));
    assert_eq!(
        verify_store(&fixture.0, segment(), Some(published.checkpoint)).unwrap(),
        (published.checkpoint, before.clone()),
    );
    let stale = Checkpoint { seq: 1, ..published.checkpoint };
    assert_eq!(
        verify_store(&fixture.0, segment(), Some(stale)).unwrap_err().refusal(),
        Some(RefusalCode::RestoreFrontierMismatch)
    );
    assert_eq!(verify_store(&fixture.0, hash(99), None).unwrap_err().refusal(), Some(RefusalCode::DigestMismatch));
    assert_eq!(fs::read(fixture.0.join("HEAD")).unwrap(), head);
    let mut reopened = ConservedJournal::open(&fixture.0, segment()).unwrap();
    assert_eq!(reopened.inventory().unwrap(), before);
    assert_eq!(reopened.checkpoint().unwrap(), published.checkpoint);
    let stale = reopened.append(old_writer, author(), &transfer_to_storage()).unwrap_err();
    assert_eq!(stale.refusal(), Some(RefusalCode::WriterFenced));
    let mut invalid = transfer_to_storage();
    invalid.closing.clear();
    assert_eq!(reopened.append(old_writer, author(), &invalid).unwrap_err().refusal(), Some(RefusalCode::WriterFenced),);
    assert_eq!(reopened.inventory().unwrap(), before);
    assert_eq!(reopened.checkpoint().unwrap(), published.checkpoint);
    let result = reopened.append(reopened.writer(), author(), &transfer_to_storage()).unwrap();
    assert_eq!(result.checkpoint.seq, 3);
    drop(reopened);
    let reopened = ConservedJournal::open(&fixture.0, segment()).unwrap();
    assert_eq!(
        reopened.inventory().unwrap().iter().find(|value| value.key == key("Stored", "CO2")).unwrap().moles,
        Rational::integer(3)
    );
}

#[test]
fn bad_opening_creates_no_directory_and_bad_transition_changes_no_durable_bytes() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let mut invalid = opening();
    invalid.species[0].atoms.clear();
    assert_eq!(
        ConservedJournal::create(&fixture.0, CellId::MIN, segment(), author(), invalid).unwrap_err().refusal(),
        Some(RefusalCode::ConservationViolation),
    );
    assert!(!fixture.0.exists());
    let mut journal = ConservedJournal::create(&fixture.0, CellId::MIN, segment(), author(), opening()).unwrap();
    let before = journal.inventory().unwrap();
    let checkpoint = journal.checkpoint().unwrap();
    let head = fs::read(fixture.0.join("HEAD")).unwrap();
    let rows = fs::read(fixture.0.join("journal")).unwrap();
    let objects = fs::read_dir(fixture.0.join("objects")).unwrap().count();
    let mut invalid = complete_transition();
    invalid.journals[0].postings[1].credit = 99; // Last domain check fails after valid material checks.
    assert_eq!(
        journal.append(journal.writer(), author(), &invalid).unwrap_err().refusal(),
        Some(RefusalCode::ConservationViolation)
    );
    assert_eq!(journal.inventory().unwrap(), before);
    assert_eq!(journal.checkpoint().unwrap(), checkpoint);
    assert_eq!(fs::read(fixture.0.join("HEAD")).unwrap(), head);
    assert_eq!(fs::read(fixture.0.join("journal")).unwrap(), rows);
    assert_eq!(fs::read_dir(fixture.0.join("objects")).unwrap().count(), objects);
    journal.append(journal.writer(), author(), &complete_transition()).unwrap();
}

#[test]
fn uncertain_append_disables_projection_and_checkpoint_until_reopen() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let mut journal = ConservedJournal::create(&fixture.0, CellId::MIN, segment(), author(), opening()).unwrap();
    let before = journal.inventory().unwrap();
    let checkpoint = journal.checkpoint().unwrap();
    // Obstruct the first publication write without changing its already committed prefix.
    fs::write(fixture.0.join("staging/pending"), b"injected publication obstruction").unwrap();
    assert_eq!(
        journal.append(journal.writer(), author(), &complete_transition()).unwrap_err().refusal(),
        Some(RefusalCode::InterruptedPublishUnrecovered)
    );
    assert_eq!(journal.inventory().unwrap_err().refusal(), Some(RefusalCode::InterruptedPublishUnrecovered));
    assert_eq!(journal.checkpoint().unwrap_err().refusal(), Some(RefusalCode::InterruptedPublishUnrecovered));
    assert_eq!(
        journal.append(journal.writer(), author(), &complete_transition()).unwrap_err().refusal(),
        Some(RefusalCode::InterruptedPublishUnrecovered)
    );
    drop(journal);
    assert_eq!(
        ConservedJournal::open(&fixture.0, segment()).unwrap_err().refusal(),
        Some(RefusalCode::InterruptedPublishUnrecovered)
    );
    assert_eq!(
        verify_store(&fixture.0, segment(), Some(checkpoint)).unwrap_err().refusal(),
        Some(RefusalCode::InterruptedPublishUnrecovered)
    );
    let plan = crate::durable::recovery_plan(&fixture.0).unwrap();
    assert_eq!(plan.checkpoint, checkpoint);
    let recovery = crate::durable::recover(&fixture.0, plan.checkpoint).unwrap();
    assert!(recovery.receipt.is_some());
    assert_eq!(recovery.archived_files, 1);
    let reopened = ConservedJournal::open(&fixture.0, segment()).unwrap();
    assert_eq!(reopened.inventory().unwrap(), before);
    assert_eq!(reopened.checkpoint().unwrap(), checkpoint);
}

#[test]
fn domain_tampering_through_opaque_api_is_refused_on_typed_reopen() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let journal = ConservedJournal::create(&fixture.0, CellId::MIN, segment(), author(), opening()).unwrap();
    drop(journal);
    let mut opaque = DurableJournal::open(&fixture.0).unwrap();
    let mut bad = complete_transition();
    bad.closing[3].moles = Rational::ZERO;
    let bytes = Record::Transition(bad).encode().unwrap();
    opaque.append(opaque.writer(), author(), stream(segment()), &bytes).unwrap();
    drop(opaque);
    let checkpoint = crate::durable::verify(&fixture.0).unwrap();
    let head = fs::read(fixture.0.join("HEAD")).unwrap();
    assert_eq!(
        verify_store(&fixture.0, segment(), Some(checkpoint)).unwrap_err().refusal(),
        Some(RefusalCode::ConservationViolation),
    );
    assert_eq!(fs::read(fixture.0.join("HEAD")).unwrap(), head);
    assert_eq!(
        ConservedJournal::open(&fixture.0, segment()).unwrap_err().refusal(),
        Some(RefusalCode::ConservationViolation),
    );
}

#[test]
fn full_transition_budget_refuses_before_publication_and_reopens_its_last_accepted_prefix() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let mut initial = opening();
    initial.inventory.push(stock("Gas", "CO2", 3));
    let mut journal = ConservedJournal::create(&fixture.0, CellId::MIN, segment(), author(), initial).unwrap();
    let writer = journal.writer();
    for sequence in 1..=MAX_ITEMS {
        let (from, to) = if sequence % 2 == 1 { ("Gas", "Stored") } else { ("Stored", "Gas") };
        let mut transition = transfer_to_storage();
        transition.cause = ContentHash([0; 32]);
        transition.cause.0[..8].copy_from_slice(&(sequence as u64).to_le_bytes());
        transition.transfers[0].from = from.into();
        transition.transfers[0].to = to.into();
        transition.closing = vec![stock(from, "CO2", 0), stock(to, "CO2", 3)];
        journal.append(writer, author(), &transition).unwrap();
    }
    let checkpoint = journal.checkpoint().unwrap();
    assert_eq!(checkpoint.seq, (MAX_ITEMS + 1) as u64);
    let inventory = journal.inventory().unwrap();
    let committed_bytes = fs::read(fixture.0.join("journal")).unwrap();
    let head = fs::read(fixture.0.join("HEAD")).unwrap();

    // This transfer has a new cause and otherwise valid stocks; publication capacity alone refuses it.
    let mut extra = transfer_to_storage();
    extra.cause = ContentHash([255; 32]);
    assert_eq!(journal.append(writer, author(), &extra).unwrap_err().refusal(), Some(RefusalCode::QuantityOverflow),);
    assert_eq!(journal.checkpoint().unwrap(), checkpoint);
    assert_eq!(journal.inventory().unwrap(), inventory);
    assert_eq!(fs::read(fixture.0.join("journal")).unwrap(), committed_bytes);
    assert_eq!(fs::read(fixture.0.join("HEAD")).unwrap(), head);
    drop(journal);

    // Restore verification also rejects any uncommitted body, staging file or journal suffix.
    crate::durable::restore_verify(&fixture.0, checkpoint).unwrap();
    let reopened = ConservedJournal::open(&fixture.0, segment()).unwrap();
    assert_eq!(reopened.checkpoint().unwrap(), checkpoint);
    assert_eq!(reopened.inventory().unwrap(), inventory);
}
