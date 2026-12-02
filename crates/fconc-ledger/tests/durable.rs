//! Durable authority-cell recovery, fencing and independently retained checkpoint regressions.

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::refusal::RefusalCode;
use fconc_ledger::cas::CHUNK_SIZE;
use fconc_ledger::durable::{DurableJournal, StoreError, recover, recovery_plan, restore_verify, verify};
use fconc_ledger::journal::{CellId, Checkpoint, Journal, JournalEntry, Principal, Stream, WorldKind};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("fconc-durable-{}-{id}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn cell(&self) -> PathBuf {
        self.0.join("cell")
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn author() -> Principal {
    Principal::Service(hash_bytes(b"example-dispatcher"))
}

fn stream() -> Stream {
    Stream { world: WorldKind::Sim, segment: hash_bytes(b"toy-plant") }
}

fn assert_refusal<T>(result: Result<T, StoreError>, expected: RefusalCode) {
    let error = match result {
        Ok(_) => panic!("expected refusal {}", expected.number()),
        Err(error) => error,
    };
    assert_eq!(error.refusal(), Some(expected), "{error:?}");
    assert_eq!(error.exit(), expected.exit());
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, at: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        if !at.exists() {
            return;
        }
        for child in fs::read_dir(at).unwrap() {
            let path = child.unwrap().path();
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

fn copy_store(source: &Path, destination: &Path) {
    fs::create_dir(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let path = destination.join(entry.file_name());
        if entry.path().is_dir() {
            copy_store(&entry.path(), &path);
        } else {
            fs::copy(entry.path(), path).unwrap();
        }
    }
}

fn one_entry(path: &Path) -> (Checkpoint, ContentHash) {
    let mut store = DurableJournal::create(path, CellId::MIN).unwrap();
    let checkpoint = store.append(store.writer(), author(), stream(), b"loaded").unwrap();
    let root = JournalEntry::decode(&store.journal().unwrap().rows()[0]).unwrap().body.root;
    (checkpoint, root)
}

fn append_tail(path: &Path, tail: &[u8]) {
    let mut journal = OpenOptions::new().append(true).open(path.join("journal")).unwrap();
    journal.write_all(tail).unwrap();
    journal.sync_all().unwrap();
}

fn assert_archived(path: &Path, bytes: &[u8]) {
    let archived = snapshot(&path.join("orphans"));
    assert!(archived.values().any(|body| body == bytes), "uncommitted bytes were not preserved in orphans");
}

#[test]
fn canonical_rows_checkpoint_and_bodies_survive_reopen() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    let mut disk = DurableJournal::create(&path, CellId::MIN).unwrap();
    let mut memory = Journal::new(CellId::MIN);
    for bytes in [b"loaded".as_slice(), b"delivered".as_slice()] {
        let expected = memory.append(memory.writer(), author(), stream(), bytes).unwrap();
        assert_eq!(disk.append(disk.writer(), author(), stream(), bytes).unwrap(), expected);
    }
    let expected = memory.checkpoint();
    assert_eq!(expected.last.to_hex(), "a169693130c590529a01f775ae50759dd26a40b3998df56f3537bde86664551f");
    assert_eq!(expected.root.to_hex(), "e0e768578ed67bb754f86ad8ea4c19db3856db66bf60d42cbc72f49bb4ea075b");
    drop(disk);

    assert_eq!(verify(&path).unwrap(), expected);
    let reopened = DurableJournal::open(&path).unwrap();
    assert_eq!(reopened.checkpoint().unwrap(), expected);
    assert_eq!(reopened.journal().unwrap().rows(), memory.rows());
    assert_eq!(reopened.journal().unwrap().projection(), memory.projection());
    for (index, (_, body)) in reopened.journal().unwrap().projection().entries(stream()).iter().enumerate() {
        let mut bytes = Vec::new();
        reopened.journal().unwrap().cas().chunks(*body, |chunk| bytes.extend_from_slice(chunk)).unwrap();
        assert_eq!(bytes, [b"loaded".as_slice(), b"delivered".as_slice()][index]);
    }
}

#[test]
fn projections_keep_world_and_segment_partitions_through_restore() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    let mut disk = DurableJournal::create(&path, CellId::new(513).unwrap()).unwrap();
    let mut memory = Journal::new(CellId::new(513).unwrap());
    let segments = [hash_bytes(b"first"), hash_bytes(b"second")];
    let worlds = [WorldKind::Sim, WorldKind::Replay, WorldKind::Shadow, WorldKind::Real];
    let authors = [
        Principal::Human(hash_bytes(b"human")),
        Principal::Agent { model: hash_bytes(b"m"), version: hash_bytes(b"v"), desk: hash_bytes(b"d") },
        author(),
        Principal::Sealer(hash_bytes(b"sealer")),
    ];
    for i in 0..16u64 {
        let stream = Stream { world: worlds[i as usize % 4], segment: segments[i as usize / 4 % 2] };
        let who = authors[i as usize % 4];
        memory.append(memory.writer(), who, stream, &i.to_le_bytes()).unwrap();
        disk.append(disk.writer(), who, stream, &i.to_le_bytes()).unwrap();
    }
    let checkpoint = disk.checkpoint().unwrap();
    assert_eq!(checkpoint, memory.checkpoint());
    drop(disk);
    let backup = directory.0.join("restored");
    copy_store(&path, &backup);
    assert_eq!(restore_verify(&backup, checkpoint).unwrap(), checkpoint);
    let restored = DurableJournal::open(&backup).unwrap();
    assert_eq!(restored.journal().unwrap().projection(), memory.projection());
    assert_eq!(restored.journal().unwrap().rows(), memory.rows());
}

#[test]
fn multi_chunk_repeated_bodies_and_empty_body_remain_exact() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    // Two identical full leaves exercise deduplication without suppressing their repeated output.
    let bytes = vec![19; CHUNK_SIZE * 2 + 17];
    let mut disk = DurableJournal::create(&path, CellId::MIN).unwrap();
    for body in [bytes.as_slice(), b"", bytes.as_slice()] {
        disk.append(disk.writer(), author(), stream(), body).unwrap();
    }
    let checkpoint = disk.checkpoint().unwrap();
    let object_count = fs::read_dir(path.join("objects")).unwrap().count();
    assert_eq!(object_count, 4); // full leaf, final leaf, interior and empty leaf.
    drop(disk);
    assert_eq!(verify(&path).unwrap(), checkpoint);
    let disk = DurableJournal::open(&path).unwrap();
    for (index, (_, body)) in disk.journal().unwrap().projection().entries(stream()).iter().enumerate() {
        let mut actual = Vec::new();
        disk.journal().unwrap().cas().chunks(*body, |part| actual.extend_from_slice(part)).unwrap();
        assert_eq!(actual, if index == 1 { b"" } else { bytes.as_slice() });
    }
}

#[test]
fn reopening_fences_tokens_even_before_the_first_append() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    let disk = DurableJournal::create(&path, CellId::MIN).unwrap();
    let stale = disk.writer();
    let genesis = disk.checkpoint().unwrap();
    drop(disk);
    let mut disk = DurableJournal::open(&path).unwrap();
    assert_ne!(disk.writer(), stale);
    assert_eq!(disk.checkpoint().unwrap(), genesis);
    let before = snapshot(&path);
    assert_refusal(disk.append(stale, author(), stream(), b"must not be published"), RefusalCode::WriterFenced);
    assert_eq!(snapshot(&path), before);
    let second_token = disk.writer();
    let checkpoint = disk.append(second_token, author(), stream(), b"first accepted body").unwrap();
    drop(disk);
    let mut disk = DurableJournal::open(&path).unwrap();
    assert_ne!(disk.writer(), second_token);
    assert_eq!(disk.checkpoint().unwrap(), checkpoint);
    let before = snapshot(&path);
    let foreign = Journal::new(CellId::new(2).unwrap()).writer();
    for token in [stale, second_token, foreign] {
        assert_refusal(disk.append(token, author(), stream(), b"refused"), RefusalCode::WriterFenced);
        assert_eq!(snapshot(&path), before);
    }
}

#[test]
fn creation_never_replaces_an_existing_cell() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    one_entry(&path);
    let before = snapshot(&path);
    assert!(DurableJournal::create(&path, CellId::new(2).unwrap()).is_err());
    assert_eq!(snapshot(&path), before);
}

#[test]
fn verification_and_recovery_preparation_do_not_write() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    let (checkpoint, _) = one_entry(&path);
    let before = snapshot(&path);
    assert_eq!(verify(&path).unwrap(), checkpoint);
    assert_eq!(restore_verify(&path, checkpoint).unwrap(), checkpoint);
    recovery_plan(&path).unwrap();
    assert_eq!(snapshot(&path), before);

    fs::write(path.join("staging/pending"), b"partial publication").unwrap();
    let interrupted = snapshot(&path);
    assert_refusal(verify(&path), RefusalCode::InterruptedPublishUnrecovered);
    recovery_plan(&path).unwrap();
    assert_eq!(snapshot(&path), interrupted);
}

#[test]
fn every_partial_or_complete_uncommitted_frame_is_preserved_without_promotion() {
    let directory = TestDirectory::new();
    let source = directory.cell();
    let (checkpoint, _) = one_entry(&source);
    let committed_bytes = fs::read(source.join("journal")).unwrap();
    let mut memory = Journal::new(CellId::MIN);
    memory.append(memory.writer(), author(), stream(), b"loaded").unwrap();
    memory.append(memory.writer(), author(), stream(), b"loaded").unwrap();
    let row = &memory.rows()[1];
    let mut frame = (row.len() as u32).to_le_bytes().to_vec();
    frame.extend_from_slice(row);
    let mut tails: Vec<_> = (1..=frame.len()).map(|length| frame[..length].to_vec()).collect();
    tails.extend([vec![0, 0, 0, 0], u32::MAX.to_le_bytes().to_vec(), b"unframed suffix".to_vec(), frame.repeat(2)]);
    for (index, tail) in tails.iter().enumerate() {
        let path = directory.0.join(format!("suffix-{index}"));
        copy_store(&source, &path);
        append_tail(&path, tail);
        let before = snapshot(&path);
        assert_refusal(verify(&path), RefusalCode::InterruptedPublishUnrecovered);
        recovery_plan(&path).unwrap();
        assert_eq!(snapshot(&path), before);
        assert_refusal(DurableJournal::open(&path), RefusalCode::InterruptedPublishUnrecovered);
        recover(&path, checkpoint).unwrap();
        assert_eq!(verify(&path).unwrap(), checkpoint);
        assert_eq!(fs::read(path.join("journal")).unwrap(), committed_bytes);
        assert_archived(&path, tail);
    }
}

#[test]
fn recovery_keeps_the_new_head_when_only_a_stale_pending_marker_remains() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    let (old, _) = one_entry(&path);
    let mut disk = DurableJournal::open(&path).unwrap();
    let new = disk.append(disk.writer(), author(), stream(), b"delivered").unwrap();
    drop(disk);
    let marker = b"left after HEAD publication";
    fs::write(path.join("staging/pending"), marker).unwrap();
    let before = snapshot(&path);
    assert_refusal(recover(&path, old), RefusalCode::RestoreFrontierMismatch);
    assert_eq!(snapshot(&path), before);
    recover(&path, new).unwrap();
    assert_eq!(verify(&path).unwrap(), new);
    assert_archived(&path, marker);
    let after = snapshot(&path);
    recover(&path, new).unwrap();
    assert_eq!(verify(&path).unwrap(), new);
    assert_eq!(snapshot(&path), after);
}

#[test]
fn missing_and_corrupt_committed_objects_take_precedence_over_interruption() {
    let directory = TestDirectory::new();
    let source = directory.cell();
    let (checkpoint, root) = one_entry(&source);
    for missing in [false, true] {
        let path = directory.0.join(if missing { "missing" } else { "corrupt" });
        copy_store(&source, &path);
        let object = path.join("objects").join(root.to_hex());
        if missing {
            fs::remove_file(&object).unwrap();
        } else {
            let mut bytes = fs::read(&object).unwrap();
            bytes[1] ^= 1;
            fs::write(&object, bytes).unwrap();
        }
        fs::write(path.join("staging/pending"), b"interrupted").unwrap();
        append_tail(&path, b"partial next row");
        let before = snapshot(&path);
        assert_refusal(verify(&path), RefusalCode::DigestMismatch);
        assert_refusal(recovery_plan(&path), RefusalCode::DigestMismatch);
        assert_refusal(recover(&path, checkpoint), RefusalCode::DigestMismatch);
        assert_refusal(DurableJournal::open(&path), RefusalCode::DigestMismatch);
        assert_eq!(snapshot(&path), before);
    }
}

#[test]
fn missing_interior_child_is_committed_corruption() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    let mut disk = DurableJournal::create(&path, CellId::MIN).unwrap();
    let bytes = vec![31; CHUNK_SIZE + 9];
    disk.append(disk.writer(), author(), stream(), &bytes).unwrap();
    let child = disk.journal().unwrap().cas().objects().find(|(_, object)| object[0] == 0).unwrap().0;
    drop(disk);
    fs::remove_file(path.join("objects").join(child.to_hex())).unwrap();
    assert_refusal(verify(&path), RefusalCode::DigestMismatch);
}

#[test]
fn torn_unreferenced_objects_are_quarantined_without_hiding_committed_data() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    let (checkpoint, _) = one_entry(&path);
    let orphan = b"torn object with an invalid tag";
    let staged = b"partial staged object";
    fs::write(path.join("objects").join(hash_bytes(b"uncommitted root").to_hex()), orphan).unwrap();
    fs::write(path.join("staging").join(hash_bytes(b"staged root").to_hex()), staged).unwrap();
    fs::write(path.join("staging/pending"), b"").unwrap();
    assert_refusal(verify(&path), RefusalCode::InterruptedPublishUnrecovered);
    recover(&path, checkpoint).unwrap();
    assert_eq!(verify(&path).unwrap(), checkpoint);
    assert_archived(&path, orphan);
    assert_archived(&path, staged);
    assert_eq!(fs::read_dir(path.join("objects")).unwrap().count(), 1);
    assert_eq!(fs::read_dir(path.join("staging")).unwrap().count(), 0);
}

#[test]
fn truncating_or_changing_a_committed_frame_is_never_recoverable_tail() {
    let directory = TestDirectory::new();
    let source = directory.cell();
    one_entry(&source);
    let original = fs::read(source.join("journal")).unwrap();
    let cases = [
        original[..original.len() - 1].to_vec(),
        original[..3].to_vec(),
        {
            let mut changed = original.clone();
            changed[0..4].copy_from_slice(&u32::MAX.to_le_bytes());
            changed
        },
        {
            let mut changed = original.clone();
            changed[4 + 26] ^= 1;
            changed
        },
    ];
    for (index, bytes) in cases.iter().enumerate() {
        let path = directory.0.join(format!("damaged-{index}"));
        copy_store(&source, &path);
        fs::write(path.join("journal"), bytes).unwrap();
        assert_refusal(verify(&path), RefusalCode::DigestMismatch);
        assert_refusal(recovery_plan(&path), RefusalCode::DigestMismatch);
    }
}

#[test]
fn malformed_or_torn_head_is_corruption() {
    let directory = TestDirectory::new();
    let source = directory.cell();
    one_entry(&source);
    let original = fs::read(source.join("HEAD")).unwrap();
    let mut changed = original.clone();
    let last = changed.len() - 1;
    changed[last] ^= 1;
    let mut extended = original.clone();
    extended.push(0);
    for (index, bytes) in [changed, original[..last].to_vec(), extended, Vec::new()].iter().enumerate() {
        let path = directory.0.join(format!("head-{index}"));
        copy_store(&source, &path);
        fs::write(path.join("HEAD"), bytes).unwrap();
        assert_refusal(verify(&path), RefusalCode::DigestMismatch);
    }
}

#[test]
fn restore_requires_the_exact_independently_retained_checkpoint() {
    let directory = TestDirectory::new();
    let path = directory.cell();
    let (checkpoint, _) = one_entry(&path);
    let before = snapshot(&path);
    let variants = [
        Checkpoint { cell: CellId::new(2).unwrap(), ..checkpoint },
        Checkpoint { seq: checkpoint.seq + 1, ..checkpoint },
        Checkpoint { last: ContentHash([0; 32]), ..checkpoint },
        Checkpoint { root: ContentHash([0; 32]), ..checkpoint },
        Journal::new(CellId::MIN).checkpoint(),
    ];
    for wrong in variants {
        assert_refusal(restore_verify(&path, wrong), RefusalCode::RestoreFrontierMismatch);
        assert_eq!(snapshot(&path), before);
    }
    let old = directory.0.join("old-backup");
    copy_store(&path, &old);
    let mut disk = DurableJournal::open(&path).unwrap();
    let newer = disk.append(disk.writer(), author(), stream(), b"new event after the backup").unwrap();
    drop(disk);
    assert_refusal(restore_verify(&old, newer), RefusalCode::RestoreFrontierMismatch);
    assert_eq!(restore_verify(&path, newer).unwrap(), newer);
    assert_eq!(restore_verify(&old, checkpoint).unwrap(), checkpoint);
}
