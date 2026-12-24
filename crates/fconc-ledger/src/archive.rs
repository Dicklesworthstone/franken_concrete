//! Immutable journal checkpoints on a local filesystem with atomic hard links, or renames, and directory fsync.
use crate::cas::{CHUNK_SIZE, Cas};
use crate::journal::{Checkpoint, Journal, JournalEntry, Projection, replay};
use fconc_core::blake3::ContentHash;
use fconc_core::refusal::RefusalCode;
use std::collections::BTreeSet;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const MAGIC: &[u8; 5] = b"FCLA\x01";
// FCLJ v1 with the widest principal (Agent).
const MAX_ROW: usize = 5 + 8 + 8 + 4 + 1 + 96 + 32 + 1 + 32 + 8 + 32;

/// Local storage errors are distinct from an archive that fails integrity verification.
#[derive(Debug)]
pub enum ArchiveError {
    /// A filesystem operation failed.
    Io(io::Error),
    /// A frame, checkpoint or reachable object did not verify.
    Integrity(RefusalCode),
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "{err}"),
            Self::Integrity(code) => write!(f, "FCONC-REF-{}: {}", code.number(), code.name()),
        }
    }
}

impl std::error::Error for ArchiveError {}
impl From<io::Error> for ArchiveError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
impl From<RefusalCode> for ArchiveError {
    fn from(code: RefusalCode) -> Self {
        Self::Integrity(code)
    }
}
type Result<T> = std::result::Result<T, ArchiveError>;

fn mismatch() -> ArchiveError {
    RefusalCode::DigestMismatch.into()
}

/// The name of the published file, derived solely from the externally supplied checkpoint.
pub fn file_name(checkpoint: Checkpoint) -> String {
    format!("{}-{}-{}-{}.fcla", checkpoint.cell, checkpoint.seq, checkpoint.last, checkpoint.root)
}

/// The checkpoints that the files in this directory are named after, in order. Only names are read here; a file is
/// checked when it is restored.
pub fn held(directory: &Path) -> Result<Vec<Checkpoint>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(directory)? {
        found.extend(entry?.file_name().to_str().and_then(named));
    }
    found.sort_by_key(|c| (c.cell, c.seq, c.last, c.root));
    Ok(found)
}

fn named(name: &str) -> Option<Checkpoint> {
    let mut parts = name.strip_suffix(".fcla")?.split('-');
    let checkpoint = Checkpoint {
        cell: parts.next()?.parse().ok()?,
        seq: parts.next()?.parse().ok()?,
        last: ContentHash::from_hex(parts.next()?)?,
        root: ContentHash::from_hex(parts.next()?)?,
    };
    (file_name(checkpoint) == name).then_some(checkpoint)
}

fn header(c: Checkpoint) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&c.cell.get().to_le_bytes());
    out.extend_from_slice(&c.seq.to_le_bytes());
    out.extend_from_slice(c.last.as_bytes());
    out.extend_from_slice(c.root.as_bytes());
    out
}

fn write_frame(w: &mut impl Write, bytes: &[u8]) -> Result<()> {
    let len = u32::try_from(bytes.len()).map_err(|_| mismatch())?;
    w.write_all(&len.to_le_bytes())?;
    w.write_all(bytes)?;
    Ok(())
}

fn read_exact(r: &mut impl Read, buf: &mut [u8]) -> Result<()> {
    r.read_exact(buf).map_err(|e| if e.kind() == io::ErrorKind::UnexpectedEof { mismatch() } else { e.into() })
}

fn read_frame(r: &mut impl Read, max: usize) -> Result<Vec<u8>> {
    let mut len = [0; 4];
    read_exact(r, &mut len)?;
    let len = u32::from_le_bytes(len) as usize;
    if len == 0 || len > max {
        return Err(mismatch());
    }
    let mut bytes = vec![0; len];
    read_exact(r, &mut bytes)?;
    Ok(bytes)
}

// Each address is implied by an authenticated journal root or interior object. In first-reference
// order, depth first and left to right, transport each distinct reachable object exactly once.
fn visit_objects(
    mut roots: Vec<ContentHash>,
    mut visit: impl FnMut(ContentHash, &mut Vec<ContentHash>) -> Result<()>,
) -> Result<()> {
    let mut seen = BTreeSet::new();
    roots.reverse();
    while let Some(key) = roots.pop() {
        if seen.insert(key) {
            visit(key, &mut roots)?;
        }
    }
    Ok(())
}

fn children(object: &[u8], stack: &mut Vec<ContentHash>) {
    // The object either originated in Cas::put or just passed Cas::import.
    if object[0] == 1 {
        stack.extend(object[1..].chunks_exact(32).rev().map(|chunk| ContentHash::from_slice(chunk).unwrap()));
    }
}

fn encode(writer: &mut impl Write, journal: &Journal) -> Result<()> {
    writer.write_all(&header(journal.checkpoint()))?;
    let mut roots = Vec::new();
    for row in journal.rows() {
        roots.push(JournalEntry::decode(row)?.body.root);
        write_frame(writer, row)?;
    }
    visit_objects(roots, |key, stack| {
        let obj = journal.cas().encoded(key).ok_or_else(mismatch)?;
        write_frame(writer, obj)?;
        children(obj, stack);
        Ok(())
    })
}

struct Staging(PathBuf);
impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn create_stage(directory: &Path) -> Result<(Staging, File)> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!(".fcla-stage-{}-{id}", std::process::id()));
        match OpenOptions::new().create_new(true).write(true).open(&path) {
            Ok(file) => return Ok((Staging(path), file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err.into()),
        }
    }
}

/// Gives the finished file its name, and never replaces another. exFAT and FAT disks have no hard links, so there it is
/// moved, once nothing has that name. Another process that is moving the same checkpoint moves the same bytes.
fn place(stage: &Path, name: &Path, link: impl Fn(&Path, &Path) -> io::Result<()>) -> io::Result<()> {
    match link(stage, name) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => {
            if name.try_exists()? {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            fs::rename(stage, name)
        }
        done => done,
    }
}

/// Publish a sealed prefix into an existing directory. A retry verifies an existing publication.
/// A failed final directory sync is safe to retry with the same journal.
pub fn publish(directory: &Path, journal: &Journal) -> Result<Checkpoint> {
    publish_observed(directory, journal, |_| {})
}

// The crash fixture exits a child process at each durability boundary of the actual publisher.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Boundary {
    StagingCreated,
    FileSynced,
    Linked,
    DirectorySynced,
}

fn publish_observed(directory: &Path, journal: &Journal, reached: impl Fn(Boundary)) -> Result<Checkpoint> {
    let checkpoint = journal.checkpoint();
    let final_path = directory.join(file_name(checkpoint));
    let (stage, file) = create_stage(directory)?;
    reached(Boundary::StagingCreated);
    let mut writer = BufWriter::new(file);
    encode(&mut writer, journal)?;
    writer.flush()?;
    writer.get_ref().sync_all()?;
    drop(writer);
    reached(Boundary::FileSynced);
    // No overwrite, including when another process publishes this checkpoint concurrently.
    match place(&stage.0, &final_path, |stage, name| fs::hard_link(stage, name)) {
        Ok(()) => (),
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
            restore(directory, checkpoint)?;
        }
        Err(err) => return Err(err.into()),
    }
    reached(Boundary::Linked);
    File::open(directory)?.sync_all()?;
    reached(Boundary::DirectorySynced);
    Ok(checkpoint)
}

/// Restored objects and the rebuilt read-only index. No writer token is issued.
#[derive(Debug)]
pub struct Restored {
    /// Canonical journal rows in their verified sequence.
    pub rows: Vec<Vec<u8>>,
    /// Rebuilt and verified segment index.
    pub projection: Projection,
    /// Verified store of all and only reachable objects.
    pub cas: Cas,
}

/// Reopen an immutable published prefix. The caller supplies its independently retained checkpoint.
pub fn restore(directory: &Path, expected: Checkpoint) -> Result<Restored> {
    let mut reader = BufReader::new(File::open(directory.join(file_name(expected)))?);
    let expected_header = header(expected);
    let mut actual = vec![0; expected_header.len()];
    read_exact(&mut reader, &mut actual)?;
    if actual != expected_header {
        return Err(mismatch());
    }

    let mut roots = Vec::new();
    let mut rows = Vec::new();
    for _ in 0..expected.seq {
        let row = read_frame(&mut reader, MAX_ROW)?;
        roots.push(JournalEntry::decode(&row)?.body.root);
        rows.push(row);
    }
    let mut cas = Cas::default();
    visit_objects(roots, |key, stack| {
        let object = read_frame(&mut reader, CHUNK_SIZE + 1)?;
        cas.import(key, &object)?;
        children(&object, stack);
        Ok(())
    })?;
    if reader.read(&mut [0])? != 0 {
        return Err(mismatch());
    }
    let projection = replay(expected, &rows, &cas)?;
    Ok(Restored { rows, projection, cas })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::{CellId, Principal, Stream, WorldKind};
    use fconc_core::blake3::hash_bytes;
    use std::process::Command;

    #[test]
    fn a_disk_without_hard_links_gets_the_file_by_a_move_that_replaces_nothing() {
        let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("fconc-archive-place-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let (stage, name) = (dir.join("stage"), dir.join("name"));
        // What macOS says on exFAT and what Linux says on FAT.
        for kind in [io::ErrorKind::Unsupported, io::ErrorKind::PermissionDenied] {
            fs::write(&stage, b"new").unwrap();
            place(&stage, &name, |_, _| Err(kind.into())).unwrap();
            assert!(!stage.exists());
            assert_eq!(fs::read(&name).unwrap(), b"new");
            fs::write(&stage, b"other").unwrap();
            let refused = place(&stage, &name, |_, _| Err(kind.into())).unwrap_err();
            assert_eq!(refused.kind(), io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read(&name).unwrap(), b"new");
            fs::remove_file(&name).unwrap();
        }
        let checkpoint = Journal::new(CellId::MIN).checkpoint();
        for other in [file_name(checkpoint), format!("0{}", file_name(checkpoint)), "1-0-00-00.fcla".to_owned()] {
            fs::write(dir.join(other), b"").unwrap();
        }
        assert_eq!(held(&dir).unwrap(), [checkpoint], "only the canonical name counts");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn exit_at_publication_boundaries() {
        let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
        let mut journal = Journal::new(CellId::MIN);
        let stream = Stream { world: WorldKind::Replay, segment: hash_bytes(b"crash-test") };
        let cp = journal.append(journal.writer(), Principal::Service(hash_bytes(b"import")), stream, b"test").unwrap();
        const PHASE: &str = "FCONC_ARCHIVE_TEST_PHASE";
        const DIR: &str = "FCONC_ARCHIVE_TEST_DIRECTORY";
        if let (Some(phase), Some(dir)) = (std::env::var_os(PHASE), std::env::var_os(DIR)) {
            publish_observed(Path::new(&dir), &journal, |point| {
                if phase.to_str() == Some(format!("{point:?}").as_str()) {
                    std::process::exit(71);
                }
            })
            .unwrap();
            panic!("expected a crash at the requested boundary");
        }
        for point in [Boundary::StagingCreated, Boundary::FileSynced, Boundary::Linked, Boundary::DirectorySynced] {
            let phase = format!("{point:?}");
            let dir = std::env::temp_dir().join(format!("fconc-archive-crash-{}-{phase}", std::process::id()));
            fs::create_dir(&dir).unwrap();
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "archive::tests::exit_at_publication_boundaries"])
                .env(DIR, &dir)
                .env(PHASE, &phase)
                .output()
                .unwrap()
                .status;
            assert_eq!(status.code(), Some(71));
            match point {
                Boundary::StagingCreated | Boundary::FileSynced => {
                    assert!(
                        matches!(restore(&dir, cp), Err(ArchiveError::Io(e)) if e.kind() == io::ErrorKind::NotFound)
                    );
                }
                Boundary::Linked | Boundary::DirectorySynced => {
                    assert_eq!(restore(&dir, cp).unwrap().rows, journal.rows());
                }
            }
            assert_eq!(publish(&dir, &journal).unwrap(), cp);
            fs::remove_dir_all(dir).unwrap();
        }
    }
}
