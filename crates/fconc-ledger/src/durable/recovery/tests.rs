use super::*;
use crate::durable::{DurableJournal, verify};
use crate::journal::{CellId, Principal, Stream, WorldKind};
use fconc_core::blake3::hash_bytes;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
const TAIL: &[u8] = b"uncommitted journal suffix\0\x7f";

struct Fixture {
    path: PathBuf,
    checkpoint: Checkpoint,
    committed: Vec<u8>,
    head: Vec<u8>,
    originals: Vec<(PathBuf, Vec<u8>)>,
}

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "fconc-recovery-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let mut writer = DurableJournal::create(&path, CellId::MIN).unwrap();
        let author = Principal::Service(hash_bytes(b"recovery-source"));
        let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"recovery-stream") };
        let checkpoint = writer.append(writer.writer(), author, stream, b"committed body").unwrap();
        drop(writer);
        let committed = fs::read(path.join("journal")).unwrap();
        let head = fs::read(path.join("HEAD")).unwrap();
        let originals = vec![
            (PathBuf::from("objects").join(hash_bytes(b"uncommitted root").to_hex()), vec![99, 1, 2, 0, 3]),
            (PathBuf::from("staging").join(hash_bytes(b"staged root").to_hex()), b"partly written node".to_vec()),
            (PathBuf::from("staging/pending"), b"pending transaction".to_vec()),
            (PathBuf::from("HEAD.next"), b"partial alternate HEAD".to_vec()),
        ];
        for (relative, bytes) in &originals {
            fs::write(path.join(relative), bytes).unwrap();
        }
        let mut journal = OpenOptions::new().append(true).open(path.join("journal")).unwrap();
        journal.write_all(TAIL).unwrap();
        journal.sync_all().unwrap();
        Self { path, checkpoint, committed, head, originals }
    }

    fn assert_retained(&self) {
        let archived = complete_archive_files(&self.path);
        for (relative, bytes) in &self.originals {
            let original = self.path.join(relative);
            if original.exists() {
                assert_eq!(&fs::read(original).unwrap(), bytes);
            } else {
                assert!(archived.values().any(|copy| copy == bytes), "lost {}", relative.display());
            }
        }
        let journal = fs::read(self.path.join("journal")).unwrap();
        let mut untrimmed = self.committed.clone();
        untrimmed.extend_from_slice(TAIL);
        assert!(journal == self.committed || journal == untrimmed, "damaged committed journal");
        if journal == self.committed {
            assert!(archived.values().any(|copy| copy == TAIL));
        }
        assert_eq!(fs::read(self.path.join("HEAD")).unwrap(), self.head);
    }

    fn assert_fully_archived(&self) {
        let archived = complete_archive_files(&self.path);
        for (relative, bytes) in &self.originals {
            assert!(archived.values().any(|copy| copy == bytes), "no receipted archive of {}", relative.display());
        }
        assert!(archived.values().any(|copy| copy == TAIL), "no receipted archive of the exact suffix");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, at: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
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

// Only count finalized copies under an archive with its hash-bound receipt.
// Unreceipted temporary files cannot justify removing the source bytes.
fn complete_archive_files(path: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(path.join("orphans")).unwrap() {
        let archive = entry.unwrap().path();
        let receipt_path = archive.join("receipt");
        if !receipt_path.is_file() {
            continue;
        }
        let receipt = fs::read(receipt_path).unwrap();
        let digest = hash_domain("org.frankenconcrete.durable.recovery.v1", &receipt);
        assert_eq!(archive.file_name().unwrap(), digest.to_hex().as_str());
        for child in fs::read_dir(&archive).unwrap() {
            let child = child.unwrap();
            let name = child.file_name();
            if name.to_str().is_some_and(|name| name.len() == 8 && name.bytes().all(|byte| byte.is_ascii_digit())) {
                files.insert(child.path(), fs::read(child.path()).unwrap());
            }
        }
    }
    files
}

#[test]
fn every_recovery_boundary_preserves_committed_state_and_all_uncommitted_evidence() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let reference = Fixture::new();
    let mut boundaries = Vec::new();
    recover_with(&reference.path, reference.checkpoint, &mut |point| {
        boundaries.push(point);
        Ok(())
    })
    .unwrap();
    assert!(boundaries.contains(&Boundary::JournalTruncated));
    assert!(boundaries.contains(&Boundary::CopyRenamed));
    assert!(boundaries.contains(&Boundary::ReceiptRenamed));
    assert!(boundaries.contains(&Boundary::OriginalRemoved));
    reference.assert_fully_archived();

    for stop in 0..boundaries.len() {
        let fixture = Fixture::new();
        let mut step = 0;
        let mut archive_synced = false;
        let mut archive_durable = false;
        let error = recover_with(&fixture.path, fixture.checkpoint, &mut |point| {
            if point == Boundary::ArchiveDirectorySynced {
                archive_synced = true;
            }
            if point == Boundary::ArchiveParentSynced && archive_synced {
                archive_durable = true;
            }
            if matches!(point, Boundary::JournalTruncated | Boundary::OriginalRemoved) {
                assert!(archive_durable, "original changed before its archive was durable");
                fixture.assert_fully_archived();
            }
            let hit = step == stop;
            step += 1;
            if hit { Err(io::Error::other("injected recovery interruption")) } else { Ok(()) }
        })
        .unwrap_err();
        assert_eq!(error.refusal(), Some(RefusalCode::InterruptedPublishUnrecovered), "boundary {stop}");
        assert_eq!(error.exit(), 6);
        fixture.assert_retained();
        let plan = recovery_plan(&fixture.path).unwrap_or_else(|error| panic!("boundary {stop}: {error}"));
        assert_eq!(plan.checkpoint, fixture.checkpoint);

        recover(&fixture.path, fixture.checkpoint).unwrap_or_else(|error| panic!("retry at {stop}: {error}"));
        assert_eq!(verify(&fixture.path).unwrap(), fixture.checkpoint);
        assert_eq!(fs::read(fixture.path.join("journal")).unwrap(), fixture.committed);
        assert_eq!(fs::read(fixture.path.join("HEAD")).unwrap(), fixture.head);
        fixture.assert_fully_archived();

        let clean = snapshot(&fixture.path);
        let repeated = recover(&fixture.path, fixture.checkpoint).unwrap();
        assert_eq!(repeated.receipt, None);
        assert_eq!(snapshot(&fixture.path), clean);
    }
}

#[test]
fn damaged_archive_from_an_interrupted_attempt_never_authorizes_removing_originals() {
    let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
    let fixture = Fixture::new();
    let error = recover_with(&fixture.path, fixture.checkpoint, &mut |point| {
        if point == Boundary::CopyRenamed { Err(io::Error::other("stop before archive receipt")) } else { Ok(()) }
    })
    .unwrap_err();
    assert_eq!(error.refusal(), Some(RefusalCode::InterruptedPublishUnrecovered));
    let archive = fs::read_dir(fixture.path.join("orphans")).unwrap().next().unwrap().unwrap().path();
    fs::write(archive.join("00000000"), b"damaged partial archive").unwrap();
    let before = snapshot(&fixture.path);
    let error = recover(&fixture.path, fixture.checkpoint).unwrap_err();
    assert_eq!(error.refusal(), Some(RefusalCode::DigestMismatch));
    assert_eq!(error.exit(), 8);
    assert_eq!(snapshot(&fixture.path), before);
    fixture.assert_retained();
}
