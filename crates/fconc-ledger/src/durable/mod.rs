//! Durable, exclusively locked authority cells with root-last publication.
//!
//! A checksummed HEAD selects the only committed journal prefix. Interrupted
//! writes require explicit recovery; a valid-looking journal tail is never
//! automatically promoted. A backup is one file, and a restore makes a new cell from it.
//! These local-filesystem APIs do not authenticate
//! principals, provide distributed leases, replay certificates, or send effects.
mod backup;
mod format;
mod recovery;

pub use backup::{Backup, backup, restore};
pub use recovery::{
    Boundary as RecoveryBoundary, RecoveryPlan, RecoveryReport, recover, recover_with, recovery_plan,
};

use crate::cas::{CHUNK_SIZE, Cas, CasRef};
use crate::journal::{CellId, Checkpoint, Journal, JournalEntry, Principal, Stream, Writer};
use fconc_core::blake3::ContentHash;
use fconc_core::refusal::RefusalCode;
use format::{HEAD_SIZE, Head};
use std::collections::BTreeSet;
use std::fmt;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

/// A domain refusal, a foundation I/O error, or an interrupted publication.
#[derive(Debug)]
pub enum StoreError {
    /// Integrity, stale-writer, restore or unrecovered-publication refusal.
    Refused(RefusalCode),
    /// Filesystem failure before a publication was attempted.
    Io(io::Error),
    /// Publication may have advanced HEAD. Recover and inspect before retrying.
    Interrupted(String),
}

impl StoreError {
    /// Canonical refusal, if the error is governed by a domain rule.
    pub fn refusal(&self) -> Option<RefusalCode> {
        match self {
            Self::Refused(code) => Some(*code),
            Self::Interrupted(_) => Some(RefusalCode::InterruptedPublishUnrecovered),
            Self::Io(_) => None,
        }
    }

    /// Canonical process exit class.
    pub fn exit(&self) -> u8 {
        self.refusal().map_or(5, |code| code.exit())
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(code) => write!(f, "{code:?}"),
            Self::Io(error) => write!(f, "ledger I/O: {error}"),
            Self::Interrupted(reason) => write!(f, "publication interrupted: {reason}; recover and inspect the committed checkpoint before retrying"),
        }
    }
}
impl std::error::Error for StoreError {}
impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self { Self::Io(error) }
}
impl From<RefusalCode> for StoreError {
    fn from(code: RefusalCode) -> Self { Self::Refused(code) }
}

fn corrupt() -> StoreError { StoreError::Refused(RefusalCode::DigestMismatch) }
fn interrupted() -> StoreError { RefusalCode::InterruptedPublishUnrecovered.into() }

// Domain readers can refuse oversized histories before materializing their CAS bodies.
// The generic journal remains unrestricted; these limits apply only when requested.
#[derive(Clone, Copy)]
pub(crate) struct LoadLimits {
    pub(crate) rows: u64,
    pub(crate) body_bytes: u64,
    pub(crate) history_bytes: u64,
}

/// One live writer for a cell. The OS lock remains held until this value is dropped.
#[derive(Debug)]
pub struct DurableJournal {
    path: PathBuf,
    _lock: File,
    journal: Journal,
    head: Head,
    poisoned: bool,
}

impl DurableJournal {
    /// Initialize a new directory. Existing paths are never replaced.
    ///
    /// The parent must exist. Initialization must finish successfully before the
    /// directory is usable. A failed initialization retains its files for inspection.
    pub fn create(path: impl AsRef<Path>, cell: CellId) -> Result<Self, StoreError> {
        let path = path.as_ref();
        fs::create_dir(path)?;
        let lock = OpenOptions::new().read(true).write(true).create_new(true).open(path.join("writer.lock"))?;
        lock.try_lock().map_err(lock_error)?;
        lock.sync_all()?;
        for directory in ["objects", "staging", "orphans"] {
            fs::create_dir(path.join(directory))?;
            sync_dir(&path.join(directory))?;
        }
        File::create(path.join("journal"))?.sync_all()?;
        let journal = Journal::new(cell);
        let head = Head { checkpoint: journal.checkpoint(), journal_len: 0, epoch: NonZeroU32::MIN };
        publish_head(path, head, &mut |_| Ok(()))?;
        sync_dir(path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")))?;
        Ok(Self { path: path.to_owned(), _lock: lock, journal, head, poisoned: false })
    }

    /// Verify a clean store and durably advance its writer epoch before issuing a token.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        Self::open_impl(path.as_ref(), None)
    }

    // Keep the exclusive lock through domain validation and epoch publication. A rejected
    // projection cannot leave a changed HEAD or race another writer between the two steps.
    pub(crate) fn open_bounded_validated<T, E>(
        path: &Path,
        limits: LoadLimits,
        validate: impl FnOnce(&Journal) -> Result<T, E>,
    ) -> Result<(Self, T), E>
    where
        E: From<StoreError>,
    {
        let lock = lock_store(path, true)?;
        let Loaded { mut head, mut journal } = load_with_limits(path, Some(limits))?;
        if !scan(path, &head, &journal)?.is_clean() { return Err(interrupted().into()); }
        let projection = validate(&journal)?;
        head.epoch = head.epoch.checked_add(1).ok_or(StoreError::Refused(RefusalCode::WriterFenced))?;
        journal.rotate_writer().map_err(StoreError::from)?;
        publish_head(path, head, &mut |_| Ok(()))?;
        let store = Self { path: path.to_owned(), _lock: lock, journal, head, poisoned: false };
        Ok((store, projection))
    }

    fn open_impl(path: &Path, limits: Option<LoadLimits>) -> Result<Self, StoreError> {
        let lock = lock_store(path, true)?;
        let Loaded { mut head, mut journal } = load_with_limits(path, limits)?;
        if !scan(path, &head, &journal)?.is_clean() { return Err(interrupted()); }
        head.epoch = head.epoch.checked_add(1).ok_or(RefusalCode::WriterFenced)?;
        journal.rotate_writer()?;
        publish_head(path, head, &mut |_| Ok(()))?;
        Ok(Self { path: path.to_owned(), _lock: lock, journal, head, poisoned: false })
    }

    /// Current generation; stale tokens are refused before memory or filesystem mutation.
    pub fn writer(&self) -> Writer { self.journal.writer() }

    /// The visible checkpoint. A failed publication disables this handle until it is reopened.
    pub fn checkpoint(&self) -> Result<Checkpoint, StoreError> {
        self.journal().map(Journal::checkpoint)
    }

    /// Verified committed rows, bodies and projection belonging to this writer.
    pub fn journal(&self) -> Result<&Journal, StoreError> {
        if self.poisoned { Err(interrupted()) } else { Ok(&self.journal) }
    }

    /// Flush body objects, append the row, then atomically publish the committed head.
    ///
    /// Any failure after preparation poisons this handle. An interrupted result
    /// can already be committed on disk; explicit recovery preserves that HEAD,
    /// and callers must inspect it instead of blindly retrying the append.
    pub fn append(&mut self, writer: Writer, author: Principal, stream: Stream, bytes: &[u8]) -> Result<Checkpoint, StoreError> {
        self.append_with(writer, author, stream, bytes, &mut |_| Ok(()))
    }

    /// [`Self::append`] that calls `observe` right after each step, for tests that stop a writer there.
    ///
    /// An error from `observe` interrupts the publication as a failing disk would.
    pub fn append_with(&mut self, writer: Writer, author: Principal, stream: Stream, bytes: &[u8], observe: &mut impl FnMut(Boundary) -> io::Result<()>) -> Result<Checkpoint, StoreError> {
        if self.poisoned { return Err(interrupted()); }
        let entry = self.journal.prepare(writer, author, stream, bytes)?;
        let row = entry.encode();
        let journal_len = self.head.journal_len.checked_add(4 + row.len() as u64).ok_or_else(corrupt)?;
        let head = Head { checkpoint: self.journal.prepared_checkpoint(&entry), journal_len, epoch: self.head.epoch };
        self.poisoned = true;
        match self.publish(&entry, &row, head, observe) {
            Ok(()) => {
                let checkpoint = self.journal.commit(entry);
                debug_assert_eq!(checkpoint, head.checkpoint);
                self.head = head;
                self.poisoned = false;
                Ok(checkpoint)
            }
            Err(StoreError::Io(error)) => Err(StoreError::Interrupted(error.to_string())),
            Err(error) => Err(error),
        }
    }

    fn publish(&self, entry: &JournalEntry, row: &[u8], head: Head, observe: &mut impl FnMut(Boundary) -> io::Result<()>) -> Result<(), StoreError> {
        let staging = self.path.join("staging");
        let objects = self.path.join("objects");
        let pending = staging.join("pending");
        let mut marker = OpenOptions::new().write(true).create_new(true).open(&pending)?;
        marker.write_all(row)?;
        observe(Boundary::PendingWritten)?;
        marker.sync_all()?;
        observe(Boundary::PendingSynced)?;
        sync_dir(&staging)?;
        observe(Boundary::StagingDirectorySynced)?;

        // This order is topological, never digest order. Shared children are written once.
        let mut staged = Vec::new();
        for key in self.journal.cas().publication_order(entry.body)? {
            let object = self.journal.cas().encoded(key).expect("verified publication object");
            let name = key.to_hex();
            let destination = objects.join(&name);
            if destination.try_exists()? {
                if read_bounded(&destination, CHUNK_SIZE + 1)? != object { return Err(corrupt()); }
                continue;
            }
            let temporary = staging.join(&name);
            let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary)?;
            file.write_all(object)?;
            observe(Boundary::ObjectWritten)?;
            file.sync_all()?;
            observe(Boundary::ObjectSynced)?;
            staged.push((temporary, destination));
        }
        sync_dir(&staging)?;
        observe(Boundary::StagingDirectorySynced)?;
        for (temporary, destination) in staged {
            fs::rename(temporary, destination)?;
            observe(Boundary::ObjectRenamed)?;
        }
        sync_dir(&objects)?;
        observe(Boundary::ObjectsDirectorySynced)?;
        sync_dir(&staging)?;
        observe(Boundary::StagingDirectorySynced)?;

        let mut file = OpenOptions::new().append(true).open(self.path.join("journal"))?;
        if file.metadata()?.len() != self.head.journal_len { return Err(interrupted()); }
        file.write_all(&(row.len() as u32).to_le_bytes())?;
        observe(Boundary::FrameLengthWritten)?;
        file.write_all(row)?;
        observe(Boundary::JournalWritten)?;
        file.sync_all()?;
        observe(Boundary::JournalSynced)?;
        publish_head(&self.path, head, observe)?;
        fs::remove_file(pending)?;
        observe(Boundary::PendingRemoved)?;
        sync_dir(&staging)?;
        observe(Boundary::StagingDirectorySynced)?;
        Ok(())
    }
}

/// Verify a clean store without modifying its epoch, journal, objects or files.
pub fn verify(path: impl AsRef<Path>) -> Result<Checkpoint, StoreError> {
    Ok(verified_snapshot(path.as_ref())?.checkpoint())
}

// Keep the verified, in-memory bytes together so a domain verifier never needs to
// reopen a path that another writer could already have changed.
pub(crate) fn verified_snapshot(path: &Path) -> Result<Journal, StoreError> {
    verified_snapshot_impl(path, None)
}

pub(crate) fn verified_snapshot_bounded(path: &Path, limits: LoadLimits) -> Result<Journal, StoreError> {
    verified_snapshot_impl(path, Some(limits))
}

fn verified_snapshot_impl(path: &Path, limits: Option<LoadLimits>) -> Result<Journal, StoreError> {
    let _lock = lock_store(path, false)?;
    let Loaded { head, journal } = load_with_limits(path, limits)?;
    if !scan(path, &head, &journal)?.is_clean() {
        return Err(interrupted());
    }
    Ok(journal)
}

/// Verify all committed bytes and compare against an independently retained checkpoint.
///
/// This verifies the journal, CAS and MMR. It does not execute domain certificates
/// or reconcile any newer external system.
pub fn restore_verify(path: impl AsRef<Path>, expected: Checkpoint) -> Result<Checkpoint, StoreError> {
    let actual = verify(path)?;
    if actual != expected { return Err(RefusalCode::RestoreFrontierMismatch.into()); }
    Ok(actual)
}

fn lock_error(error: TryLockError) -> StoreError {
    match error {
        TryLockError::WouldBlock => RefusalCode::WriterFenced.into(),
        TryLockError::Error(error) => StoreError::Io(error),
    }
}

fn lock_store(path: &Path, exclusive: bool) -> Result<File, StoreError> {
    let file = OpenOptions::new().read(true).write(exclusive).open(path.join("writer.lock"))?;
    if exclusive { file.try_lock() } else { file.try_lock_shared() }.map_err(lock_error)?;
    Ok(file)
}

fn sync_dir(path: &Path) -> io::Result<()> { File::open(path)?.sync_all() }

fn read_bounded(path: &Path, max: usize) -> Result<Vec<u8>, StoreError> {
    let metadata = fs::symlink_metadata(path).map_err(committed_io)?;
    if !metadata.is_file() || metadata.len() > max as u64 { return Err(corrupt()); }
    let mut bytes = Vec::new();
    File::open(path).map_err(committed_io)?.take(max as u64 + 1).read_to_end(&mut bytes).map_err(committed_io)?;
    if bytes.len() > max { return Err(corrupt()); }
    Ok(bytes)
}

fn committed_io(error: io::Error) -> StoreError {
    match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::UnexpectedEof => corrupt(),
        _ => StoreError::Io(error),
    }
}

/// The steps of an append. Each is named for what has just been done.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Boundary {
    /// `staging/pending` holds the row.
    PendingWritten,
    /// That file is flushed.
    PendingSynced,
    /// The names in `staging` are flushed. This comes four times: before and after the new objects are written, after
    /// they have moved, and after `pending` is removed.
    StagingDirectorySynced,
    /// A new object is written in `staging`.
    ObjectWritten,
    /// That object is flushed.
    ObjectSynced,
    /// An object has moved to `objects`.
    ObjectRenamed,
    /// The names in `objects` are flushed.
    ObjectsDirectorySynced,
    /// The journal has the row's length.
    FrameLengthWritten,
    /// The journal has the row.
    JournalWritten,
    /// The journal is flushed.
    JournalSynced,
    /// `HEAD.next` is written.
    HeadWritten,
    /// `HEAD.next` is flushed.
    HeadSynced,
    /// `HEAD.next` has replaced `HEAD`: from here on the append counts.
    HeadRenamed,
    /// The names in the cell's folder are flushed: from here on the append also survives a power failure.
    HeadDirectorySynced,
    /// `staging/pending` is gone.
    PendingRemoved,
}

fn publish_head(path: &Path, head: Head, observe: &mut impl FnMut(Boundary) -> io::Result<()>) -> Result<(), StoreError> {
    let temporary = path.join("HEAD.next");
    let mut file = OpenOptions::new().write(true).create_new(true).open(&temporary)?;
    file.write_all(&head.encode())?;
    observe(Boundary::HeadWritten)?;
    file.sync_all()?;
    observe(Boundary::HeadSynced)?;
    fs::rename(temporary, path.join("HEAD"))?;
    observe(Boundary::HeadRenamed)?;
    sync_dir(path)?;
    observe(Boundary::HeadDirectorySynced)?;
    Ok(())
}

struct Loaded {
    head: Head,
    journal: Journal,
}

fn load(path: &Path) -> Result<Loaded, StoreError> {
    load_with_limits(path, None)
}

fn load_with_limits(path: &Path, limits: Option<LoadLimits>) -> Result<Loaded, StoreError> {
    let head = Head::decode(&read_bounded(&path.join("HEAD"), HEAD_SIZE)?)?;
    if let Some(limits) = limits {
        if head.checkpoint.seq > limits.rows { return Err(corrupt()); }
        // Every accepted row is at most 227 bytes, plus its four-byte frame length.
        // Bound the committed file span before reading rows or allocating body storage.
        let max_journal_bytes = head.checkpoint.seq.checked_mul(231).ok_or_else(corrupt)?;
        if head.journal_len > max_journal_bytes { return Err(corrupt()); }
    }
    let mut file = File::open(path.join("journal")).map_err(committed_io)?;
    if file.metadata()?.len() < head.journal_len { return Err(corrupt()); }
    let mut remaining = head.journal_len;
    let mut rows = Vec::new();
    let mut cas = Cas::default();
    let mut seen = BTreeSet::new();
    let mut history_bytes = 0u64;
    for _ in 0..head.checkpoint.seq {
        let mut length = [0; 4];
        file.read_exact(&mut length).map_err(committed_io)?;
        let length = u32::from_le_bytes(length) as usize;
        if !matches!(length, 163 | 227) { return Err(corrupt()); }
        remaining = remaining.checked_sub(4 + length as u64).ok_or_else(corrupt)?;
        let mut row = vec![0; length];
        file.read_exact(&mut row).map_err(committed_io)?;
        let entry = JournalEntry::decode(&row)?;
        if let Some(limits) = limits {
            history_bytes = history_bytes.checked_add(entry.body.len).ok_or_else(corrupt)?;
            if entry.body.len > limits.body_bytes || history_bytes > limits.history_bytes {
                return Err(corrupt());
            }
        }
        load_body(path, entry.body, &mut cas, &mut seen)?;
        rows.push(row);
    }
    if remaining != 0 { return Err(corrupt()); }
    let journal = Journal::restore(head.checkpoint, rows, cas, head.epoch)?;
    Ok(Loaded { head, journal })
}

fn load_body(path: &Path, body: CasRef, cas: &mut Cas, seen: &mut BTreeSet<(ContentHash, u128, u128)>) -> Result<(), StoreError> {
    let mut capacity = CHUNK_SIZE as u128;
    while capacity < u128::from(body.len) { capacity *= 16; }
    load_node(path, body.root, u128::from(body.len), capacity, cas, seen)
}

fn load_node(path: &Path, key: ContentHash, len: u128, capacity: u128, cas: &mut Cas, seen: &mut BTreeSet<(ContentHash, u128, u128)>) -> Result<(), StoreError> {
    if !seen.insert((key, len, capacity)) { return Ok(()); }
    if cas.encoded(key).is_none() {
        let bytes = read_bounded(&path.join("objects").join(key.to_hex()), CHUNK_SIZE + 1)?;
        cas.import(key, &bytes)?;
    }
    let object = cas.encoded(key).expect("imported object");
    let (&tag, payload) = object.split_first().ok_or_else(corrupt)?;
    if capacity == CHUNK_SIZE as u128 {
        if tag != 0 || payload.len() as u128 != len { return Err(corrupt()); }
    } else {
        let child_capacity = capacity / 16;
        if tag != 1 || payload.len() as u128 != 32 * len.div_ceil(child_capacity) { return Err(corrupt()); }
        let children: Vec<_> = payload.chunks_exact(32).map(|bytes| ContentHash::from_slice(bytes).expect("verified child width")).collect();
        let mut remaining = len;
        for child in children {
            let child_len = remaining.min(child_capacity);
            load_node(path, child, child_len, child_capacity, cas, seen)?;
            remaining -= child_len;
        }
    }
    Ok(())
}

struct Dirty {
    files: Vec<PathBuf>,
    tail_bytes: u64,
}

impl Dirty {
    fn is_clean(&self) -> bool { self.files.is_empty() && self.tail_bytes == 0 }
}

fn scan(path: &Path, head: &Head, journal: &Journal) -> Result<Dirty, StoreError> {
    let reachable: BTreeSet<_> = journal.cas().objects().map(|(key, _)| key.to_hex()).collect();
    let mut files = Vec::new();
    for folder in ["staging", "objects"] {
        for entry in fs::read_dir(path.join(folder))? {
            let entry = entry?;
            if folder == "objects" && entry.file_name().to_str().is_some_and(|name| reachable.contains(name)) { continue; }
            files.push(Path::new(folder).join(entry.file_name()));
        }
    }
    if path.join("HEAD.next").try_exists()? { files.push(PathBuf::from("HEAD.next")); }
    files.sort();
    let tail_bytes = fs::metadata(path.join("journal"))?.len().checked_sub(head.journal_len).ok_or_else(corrupt)?;
    Ok(Dirty { files, tail_bytes })
}

#[cfg(test)]
mod tests;
