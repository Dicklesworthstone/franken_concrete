//! The verifier's own reader against stores and backups that `fconc-ledger` wrote, and against the ledger's own checks.

use fconc_core::blake3::{ContentHash, hash_bytes, hash_domain};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::cas::CHUNK_SIZE;
use fconc_ledger::durable::{self, DurableJournal};
use fconc_ledger::journal::{CellId, Checkpoint, Journal, Principal, Stream, WorldKind, replay};
use fconc_verify::VerifyError;
use fconc_verify::ledger::{Ledger, Row, mmr_root, row_digest, verify_backup, verify_rows, verify_store};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A child process holds the locks of its parent's other threads until it starts, so these tests take turns.
static TURN: Mutex<()> = Mutex::new(());

struct Folder {
    path: PathBuf,
    _turn: MutexGuard<'static, ()>,
}

impl Folder {
    fn new(name: &str) -> Self {
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let path = std::env::temp_dir().join(format!("fconc-verify-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self { path, _turn }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn id(name: &str) -> ContentHash {
    hash_bytes(name.as_bytes())
}

fn stream(world: WorldKind, segment: &str) -> Stream {
    Stream { world, segment: id(segment) }
}

/// A store with these bodies, one row each, all in one stream. The writer is replaced before the last row.
fn store(path: &Path, bodies: &[&[u8]]) -> Checkpoint {
    let mut journal = DurableJournal::create(path, CellId::new(7).unwrap()).unwrap();
    for (row, body) in bodies.iter().enumerate() {
        if row + 1 == bodies.len() {
            drop(journal);
            journal = DurableJournal::open(path).unwrap();
        }
        journal.append(journal.writer(), Principal::Human(id("one")), stream(WorldKind::Sim, "s"), body).unwrap();
    }
    journal.checkpoint().unwrap()
}

fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut open = vec![root.to_owned()];
    while let Some(folder) = open.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else {
                found.insert(path.clone(), fs::read(path).unwrap());
            }
        }
    }
    found
}

/// The refusal's number, or 0 without one, and the exit.
fn refused(got: Result<Ledger, VerifyError>) -> (u16, u8) {
    let error = got.expect_err("it must be refused");
    (error.refusal.map_or(0, RefusalCode::number), error.exit)
}

/// What both readers say about a store that must be refused.
fn both(path: &Path) -> (u16, u8) {
    let got = refused(verify_store(path, None));
    let writer = durable::verify(path).expect_err("the ledger's own check must refuse it too");
    assert_eq!(got, (writer.refusal().map_or(0, RefusalCode::number), writer.exit()), "{}: {writer}", path.display());
    got
}

const BROKEN: (u16, u8) = (222, 8);
const INTERRUPTED: (u16, u8) = (240, 6);

#[test]
fn a_store_and_its_backup_hold_the_same_rows_and_reading_changes_neither() {
    let folder = Folder::new("whole");
    let path = folder.at("store");
    let agent = Principal::Agent { model: id("model"), version: id("version"), desk: id("desk") };
    let large = vec![3_u8; 2 * CHUNK_SIZE + 5];
    let rows: [(Principal, Stream, &[u8]); 6] = [
        (Principal::Human(id("one")), stream(WorldKind::Sim, "a"), b"first"),
        (agent, stream(WorldKind::Real, "a"), b""),
        (Principal::Service(id("two")), stream(WorldKind::Sim, "b"), &large),
        (Principal::Sealer(id("three")), stream(WorldKind::Shadow, "a"), b"first"),
        (agent, stream(WorldKind::Sim, "a"), b"last"),
        (agent, stream(WorldKind::Replay, "a"), b"end"),
    ];
    let mut journal = DurableJournal::create(&path, CellId::new(7).unwrap()).unwrap();
    let mut kept = Vec::new();
    for (author, stream, body) in rows {
        kept.push(journal.append(journal.writer(), author, stream, body).unwrap());
        drop(journal);
        journal = DurableJournal::open(&path).unwrap();
    }
    drop(journal);
    let last = kept[5];
    fs::create_dir(folder.at("backups")).unwrap();
    let backup = durable::backup(&path, folder.at("backups")).unwrap();
    let before = files(&folder.path);

    let read = verify_store(&path, Some(last)).unwrap();
    assert_eq!(read.checkpoint, last);
    let lengths = |world: u8, segment: &str| -> Vec<(u64, u64)> {
        read.index[&(world, id(segment).0)].iter().map(|(seq, _, len)| (*seq, *len)).collect()
    };
    assert_eq!(read.index.len(), 5);
    assert_eq!(lengths(0, "a"), [(1, 5), (5, 4)]);
    assert_eq!(lengths(3, "a"), [(2, 0)]);
    assert_eq!(lengths(0, "b"), [(3, 2 * CHUNK_SIZE as u64 + 5)]);
    assert_eq!(lengths(2, "a"), [(4, 5)]);
    assert_eq!(lengths(1, "a"), [(6, 3)]);
    // "first" once, the empty leaf, "last", "end", the large body's two different leaves and its interior.
    assert_eq!(read.objects, 7);
    assert_eq!(verify_backup(&backup.file, Some(last)).unwrap(), read);
    assert_eq!(verify_backup(&backup.file, None).unwrap(), read);

    for older in &kept[..5] {
        assert_eq!(refused(verify_store(&path, Some(*older))), (239, 8));
        assert_eq!(refused(verify_backup(&backup.file, Some(*older))), (239, 8));
    }
    assert_eq!(files(&folder.path), before);

    // The restore looks for a backup by its name.
    let renamed = folder.at("backup.fcla");
    fs::rename(&backup.file, &renamed).unwrap();
    assert_eq!(refused(verify_backup(&renamed, None)), BROKEN);
    assert_eq!(refused(verify_backup(&backup.file, None)), (0, 5));

    let empty = store(&folder.at("empty"), &[]);
    let read = verify_store(&folder.at("empty"), Some(empty)).unwrap();
    assert_eq!((read.checkpoint.seq, read.index.len(), read.objects), (0, 0, 0));
}

#[test]
fn every_changed_byte_and_every_shorter_file_is_refused() {
    let folder = Folder::new("bytes");
    let path = folder.at("store");
    let last = store(&path, &[b"first", b"second"]);
    fs::create_dir(folder.at("backups")).unwrap();
    let backup = durable::backup(&path, folder.at("backups")).unwrap().file;

    let mut parts = vec![path.join("HEAD"), path.join("journal")];
    parts.extend(files(&path.join("objects")).into_keys());
    assert_eq!(parts.len(), 4);
    for part in parts {
        let whole = fs::read(&part).unwrap();
        for at in 0..whole.len() {
            let mut changed = whole.clone();
            changed[at] ^= 1 << (at % 8);
            fs::write(&part, changed).unwrap();
            assert_eq!(both(&path), BROKEN, "byte {at} of {}", part.display());
            fs::write(&part, &whole[..at]).unwrap();
            assert_eq!(both(&path), BROKEN, "{} cut to {at} bytes", part.display());
        }
        fs::remove_file(&part).unwrap();
        assert_eq!(both(&path), BROKEN, "without {}", part.display());
        fs::write(&part, whole).unwrap();
    }
    verify_store(&path, Some(last)).unwrap();

    let whole = fs::read(&backup).unwrap();
    for at in 0..whole.len() {
        let mut changed = whole.clone();
        changed[at] ^= 1 << (at % 8);
        fs::write(&backup, changed).unwrap();
        assert_eq!(refused(verify_backup(&backup, None)), BROKEN, "byte {at} of the backup");
        fs::write(&backup, &whole[..at]).unwrap();
        assert_eq!(refused(verify_backup(&backup, None)), BROKEN, "the backup cut to {at} bytes");
    }
    let mut longer = whole.clone();
    longer.push(0);
    fs::write(&backup, longer).unwrap();
    assert_eq!(refused(verify_backup(&backup, None)), BROKEN);
    fs::write(&backup, whole).unwrap();
    verify_backup(&backup, Some(last)).unwrap();
}

#[test]
fn what_an_interrupted_append_leaves_is_told_from_damage() {
    let folder = Folder::new("left");
    let path = folder.at("store");
    let last = store(&path, &[b"first", b"second"]);
    let stranger = path.join("objects").join(id("no row reaches this").to_hex());
    for left in [path.join("staging/pending"), path.join("staging/other"), path.join("HEAD.next"), stranger] {
        fs::write(&left, b"").unwrap();
        assert_eq!(both(&path), INTERRUPTED, "{}", left.display());
        fs::remove_file(left).unwrap();
    }
    let journal = fs::read(path.join("journal")).unwrap();
    let mut longer = journal.clone();
    longer.push(0);
    fs::write(path.join("journal"), &longer).unwrap();
    assert_eq!(both(&path), INTERRUPTED);

    // The same byte is damage once HEAD counts it. So is a writer's epoch below that of a row.
    let whole = fs::read(path.join("HEAD")).unwrap();
    let forged = |edit: &dyn Fn(&mut Vec<u8>)| {
        let mut head = whole[..97].to_vec();
        edit(&mut head);
        let sum = hash_domain("org.frankenconcrete.durable.head.v1", &head);
        head.extend_from_slice(sum.as_bytes());
        fs::write(path.join("HEAD"), head).unwrap();
    };
    forged(&|head| head[85..93].copy_from_slice(&(longer.len() as u64).to_le_bytes()));
    assert_eq!(both(&path), BROKEN);
    fs::write(path.join("journal"), journal).unwrap();
    forged(&|head| head[93..97].copy_from_slice(&1_u32.to_le_bytes()));
    assert_eq!(both(&path), BROKEN);
    forged(&|_| ());
    verify_store(&path, Some(last)).unwrap();

    let writer = DurableJournal::open(&path).unwrap();
    assert_eq!(both(&path), (224, 6));
    drop(writer);
    verify_store(&path, Some(last)).unwrap();
    fs::remove_file(path.join("writer.lock")).unwrap();
    assert_eq!(both(&path), (0, 5));
}

#[test]
fn a_body_has_only_the_shape_that_its_length_gives() {
    let mut journal = Journal::new(CellId::MIN);
    let body = vec![9; CHUNK_SIZE + 1];
    let author = Principal::Service(id("one"));
    let last = journal.append(journal.writer(), author, stream(WorldKind::Sim, "s"), &body).unwrap();
    let objects: BTreeMap<[u8; 32], Vec<u8>> =
        journal.cas().objects().map(|(key, object)| (key.0, object.to_vec())).collect();
    assert_eq!(objects.len(), 3);
    let object = |key: [u8; 32]| objects.get(&key).cloned();
    let row = journal.rows()[0].clone();
    let read = Row::read(&row).unwrap();
    assert_eq!((read.author, read.world, read.len), (2, 0, body.len() as u64));
    verify_rows(last, &[&row], object).unwrap();

    // A row that claims another length or another object for its body, under a checkpoint made for that very row.
    let leaf =
        |tag: u8, payload: &[u8]| hash_domain("org.frankenconcrete.cas.object.v1", &[&[tag][..], payload].concat()).0;
    let (full, one) = (leaf(0, &body[1..]), leaf(0, &body[..1]));
    for (root, len) in [
        (read.root, read.len + 1),
        (read.root, CHUNK_SIZE as u64),
        (read.root, 0),
        (read.root, u64::MAX),
        (read.root, 17 * CHUNK_SIZE as u64),
        (full, CHUNK_SIZE as u64 + 1),
        (full, 1),
        (one, 2),
        (one, 0),
    ] {
        let mut forged = row.clone();
        let at = forged.len() - 72;
        forged[at..at + 32].copy_from_slice(&root);
        forged[at + 32..at + 40].copy_from_slice(&len.to_le_bytes());
        let digest = row_digest(&forged);
        let checkpoint = Checkpoint { last: ContentHash(digest), root: ContentHash(mmr_root(&[digest])), ..last };
        let refusal = verify_rows(checkpoint, &[&forged], object).unwrap_err().refusal;
        assert_eq!(refusal, Some(RefusalCode::DigestMismatch), "{len} bytes under {}", ContentHash(root));
        assert_eq!(replay(checkpoint, &[&forged], journal.cas()).unwrap_err(), RefusalCode::DigestMismatch);
    }
}

#[test]
fn the_mmr_root_hashes_the_count_and_then_the_peaks_from_the_highest() {
    let pair =
        |left: [u8; 32], right: [u8; 32]| hash_domain("org.frankenconcrete.mmr.parent.v1", &[left, right].concat()).0;
    let mut journal = Journal::new(CellId::MIN);
    for body in 0..7_u8 {
        journal.append(journal.writer(), Principal::Sealer(id("one")), stream(WorldKind::Sim, "s"), &[body]).unwrap();
    }
    let rows: Vec<[u8; 32]> = journal.rows().iter().map(|row| row_digest(row)).collect();
    // 7 = 4 + 2 + 1.
    let peaks = [pair(pair(rows[0], rows[1]), pair(rows[2], rows[3])), pair(rows[4], rows[5]), rows[6]];
    let payload = [&7_u64.to_le_bytes()[..], &peaks.concat()].concat();
    assert_eq!(mmr_root(&rows), hash_domain("org.frankenconcrete.mmr.frontier.v1", &payload).0);
    assert_eq!(mmr_root(&rows), journal.checkpoint().root.0);
}

fn run(arguments: &[&str], exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc-verify")).args(arguments).output().unwrap();
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "{arguments:?}\n{printed}");
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    Json::parse(printed.trim()).unwrap()
}

#[test]
fn the_program_reads_a_store_and_a_backup_against_a_kept_checkpoint() {
    let folder = Folder::new("program");
    let path = folder.at("a store");
    let last = store(&path, &[b"first", b"second"]);
    fs::create_dir(folder.at("backups")).unwrap();
    let backup = durable::backup(&path, folder.at("backups")).unwrap().file;
    let (store, backup) = (path.to_str().unwrap(), backup.to_str().unwrap());
    let (cell, seq, head, root) = (last.cell.to_string(), last.seq.to_string(), last.last.to_hex(), last.root.to_hex());
    for (kind, at) in [("ledger", store), ("backup", backup)] {
        let whole = run(&[kind, at, "--checkpoint", &cell, &seq, &head, &root], 0);
        assert_eq!(whole.get("kind"), Some(&Json::str(kind)));
        assert_eq!(whole.get("checkpoint_matched"), Some(&Json::Bool(true)));
        for (key, value) in [("cell", &cell), ("seq", &seq), ("last", &head), ("root", &root)] {
            assert_eq!(whole.get(key), Some(&Json::str(value)), "{key}");
        }
        assert_eq!(whole.get("objects"), Some(&Json::str("2")));
        let stream = Json::obj(vec![
            ("world", Json::str("Sim")),
            ("segment", Json::Str(id("s").to_hex())),
            ("rows", Json::str("2")),
            ("body_bytes", Json::str("11")),
        ]);
        assert_eq!(whole.get("streams"), Some(&Json::Arr(vec![stream])));
        assert_eq!(run(&[kind, at], 0).get("checkpoint_matched"), Some(&Json::Bool(false)));

        let other = run(&[kind, at, "--checkpoint", &cell, "1", &head, &root], 8);
        assert_eq!(other.get("refusal"), Some(&Json::Str(RefusalCode::RestoreFrontierMismatch.to_string())));
        for wrong in [&["--checkpoint", "0", "2", head.as_str(), root.as_str()][..], &["--checkpoint"], &["more"]] {
            run(&[&[kind, at][..], wrong].concat(), 2);
        }
        run(&[kind, folder.at("nothing").to_str().unwrap()], 5);
    }
}
