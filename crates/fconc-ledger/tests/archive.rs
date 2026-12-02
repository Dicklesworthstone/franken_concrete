//! Durable immutable prefix publication, restore, and damaged storage.
use fconc_core::blake3::hash_bytes;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::archive::{ArchiveError, file_name, publish, restore};
use fconc_ledger::cas::CHUNK_SIZE;
use fconc_ledger::journal::{CellId, Journal, Principal, Stream, WorldKind};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        static ID: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "fconc-archive-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn stream() -> Stream {
    Stream { world: WorldKind::Sim, segment: hash_bytes(b"toy-plant") }
}
fn append(journal: &mut Journal, payload: &[u8]) {
    journal.append(journal.writer(), Principal::Service(hash_bytes(b"example-dispatcher")), stream(), payload).unwrap();
}

#[test]
fn known_checkpoint_and_shared_objects_survive_cold_restore() {
    let dir = Dir::new();
    let mut journal = Journal::new(CellId::MIN);
    append(&mut journal, b"loaded");
    append(&mut journal, b"delivered");
    let prefix = publish(&dir.0, &journal).unwrap();
    assert_eq!(
        &file_name(prefix),
        "1-2-a169693130c590529a01f775ae50759dd26a40b3998df56f3537bde86664551f-e0e768578ed67bb754f86ad8ea4c19db3856db66bf60d42cbc72f49bb4ea075b.fcla"
    );
    let payload = vec![7; CHUNK_SIZE + 1];
    append(&mut journal, &payload);
    append(&mut journal, &payload);
    let expected = publish(&dir.0, &journal).unwrap();
    let expected_rows = journal.rows().to_owned();
    let distinct_objects = journal.cas().objects().count();
    drop(journal);
    let old = restore(&dir.0, prefix).unwrap();
    assert_eq!(old.rows.len(), 2);
    let restored = restore(&dir.0, expected).unwrap();
    assert_eq!(restored.rows, expected_rows);
    assert_eq!(restored.cas.objects().count(), distinct_objects);
    let entries = restored.projection.entries(stream());
    assert_eq!(entries[2].1, entries[3].1);
    let mut actual = Vec::new();
    restored.cas.chunks(entries[2].1, |chunk| actual.extend_from_slice(chunk)).unwrap();
    assert_eq!(actual, payload);
}

#[test]
fn private_stage_is_never_a_published_prefix_and_concurrent_retry_keeps_one_file() {
    let dir = Dir::new();
    let mut journal = Journal::new(CellId::MIN);
    append(&mut journal, b"loaded");
    let old = publish(&dir.0, &journal).unwrap();
    append(&mut journal, b"delivered");
    let expected = journal.checkpoint();
    fs::write(dir.0.join(".fcla-stage-1-0"), b"FCLA\x01").unwrap();
    assert!(matches!(restore(&dir.0, expected), Err(ArchiveError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound));
    assert_eq!(restore(&dir.0, old).unwrap().rows.len(), 1);
    std::thread::scope(|s| {
        let other = s.spawn(|| publish(&dir.0, &journal).unwrap());
        assert_eq!(publish(&dir.0, &journal).unwrap(), expected);
        assert_eq!(other.join().unwrap(), expected);
    });
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 3);
}

#[test]
fn corrupt_published_data_is_never_replaced_or_partially_restored() {
    let dir = Dir::new();
    let mut journal = Journal::new(CellId::MIN);
    append(&mut journal, b"loaded");
    let expected = publish(&dir.0, &journal).unwrap();
    let path = dir.0.join(file_name(expected));
    let good = fs::read(&path).unwrap();
    let mut extra = good.clone();
    extra.push(0);
    let mut wrong_header = good.clone();
    wrong_header[4] += 1;
    let mut bad_object = good.clone();
    *bad_object.last_mut().unwrap() ^= 1;
    let mut bad_row = good.clone();
    // First row starts after 85-byte header and u32 length; alter only the service identity.
    bad_row[89 + 26] ^= 1;
    for damaged in [Vec::new(), good[..good.len() - 1].into(), wrong_header, bad_row, bad_object, extra] {
        fs::write(&path, &damaged).unwrap();
        assert!(matches!(restore(&dir.0, expected), Err(ArchiveError::Integrity(RefusalCode::DigestMismatch))));
        assert!(matches!(publish(&dir.0, &journal), Err(ArchiveError::Integrity(RefusalCode::DigestMismatch))));
        assert_eq!(fs::read(&path).unwrap(), damaged);
    }
}
