//! Read-only recovery preparation and receipt-backed quarantine.
use super::{Dirty, Head, StoreError, load, lock_store, scan, sync_dir};
use crate::journal::Checkpoint;
use fconc_core::blake3::{ContentHash, DomainHasher, hash_domain};
use fconc_core::refusal::RefusalCode;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// A verified committed prefix and the uncommitted bytes awaiting quarantine.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecoveryPlan {
    /// The checkpoint that recovery must preserve.
    pub checkpoint: Checkpoint,
    /// Committed journal length, excluding any interrupted suffix.
    pub committed_journal_bytes: u64,
    /// Number of uncommitted journal bytes.
    pub tail_bytes: u64,
    /// Relative filenames to archive. These are not interpreted as committed objects.
    pub orphan_files: Vec<PathBuf>,
}

impl RecoveryPlan {
    /// Whether the verified cell has no interrupted publication to recover.
    pub fn is_clean(&self) -> bool {
        self.tail_bytes == 0 && self.orphan_files.is_empty()
    }
}

/// Recovery's durable receipt and the committed prefix it preserved.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecoveryReport {
    /// Identical to the checkpoint prepared by the caller.
    pub checkpoint: Checkpoint,
    /// Receipt digest naming the archive directory, or None for a clean cell.
    pub receipt: Option<ContentHash>,
    /// Number of quarantined files, excluding the journal suffix.
    pub archived_files: usize,
    /// Exact journal suffix length retained in the archive before truncation.
    pub archived_journal_bytes: u64,
}

/// Verify the committed prefix and list interruptions without changing any file or epoch.
pub fn recovery_plan(path: impl AsRef<Path>) -> Result<RecoveryPlan, StoreError> {
    let path = path.as_ref();
    let _lock = lock_store(path, false)?;
    let loaded = load(path)?;
    let dirty = scan(path, &loaded.head, &loaded.journal)?;
    Ok(RecoveryPlan {
        checkpoint: loaded.head.checkpoint,
        committed_journal_bytes: loaded.head.journal_len,
        tail_bytes: dirty.tail_bytes,
        orphan_files: dirty.files,
    })
}

/// Quarantine uncommitted bytes, preserving the exact prepared checkpoint.
///
/// A valid suffix is never promoted. Committed corruption is checked first and
/// cannot be repaired by this operation. Each archive copy and its receipt are
/// flushed before the original is removed; interrupted recovery is safe to retry.
pub fn recover(path: impl AsRef<Path>, expected: Checkpoint) -> Result<RecoveryReport, StoreError> {
    recover_with(path.as_ref(), expected, &mut |_| Ok(()))
}

/// [`recover`] that calls `observe` right after each step, for tests that stop it there.
///
/// An error from `observe` interrupts the recovery as a failing disk would.
pub fn recover_with(
    path: &Path,
    expected: Checkpoint,
    observe: &mut impl FnMut(Boundary) -> io::Result<()>,
) -> Result<RecoveryReport, StoreError> {
    let _lock = lock_store(path, true)?;
    let loaded = load(path)?;
    if loaded.head.checkpoint != expected {
        return Err(RefusalCode::RestoreFrontierMismatch.into());
    }
    let dirty = scan(path, &loaded.head, &loaded.journal)?;
    if dirty.is_clean() {
        return Ok(RecoveryReport {
            checkpoint: expected,
            receipt: None,
            archived_files: 0,
            archived_journal_bytes: 0,
        });
    }
    let result = quarantine(path, loaded.head, &dirty, observe);
    match result {
        Err(StoreError::Io(error)) => Err(StoreError::Interrupted(format!("recovery: {error}"))),
        result => result,
    }
}

struct ArchiveEntry {
    relative: PathBuf,
    offset: u64,
    len: u64,
    digest: ContentHash,
}

/// The steps of a recovery. Each is named for what has just been done.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Boundary {
    /// The archive's folder is made in `orphans`.
    ArchiveCreated,
    /// The names in `orphans` are flushed, once before and once after the archive is filled.
    ArchiveParentSynced,
    /// A copy of uncommitted bytes is written in the archive.
    CopyWritten,
    /// That copy is flushed.
    CopySynced,
    /// The copy has its final name.
    CopyRenamed,
    /// The receipt is written.
    ReceiptWritten,
    /// The receipt is flushed.
    ReceiptSynced,
    /// The receipt has its final name.
    ReceiptRenamed,
    /// The names in the archive are flushed.
    ArchiveDirectorySynced,
    /// The journal is cut back to its committed length.
    JournalTruncated,
    /// The journal is flushed.
    JournalSynced,
    /// An uncommitted file is removed.
    OriginalRemoved,
    /// The names in `objects` are flushed.
    ObjectsDirectorySynced,
    /// The names in `staging` are flushed.
    StagingDirectorySynced,
    /// The names in the cell's folder are flushed.
    CellDirectorySynced,
}

fn quarantine(
    path: &Path,
    head: Head,
    dirty: &Dirty,
    observe: &mut impl FnMut(Boundary) -> io::Result<()>,
) -> Result<RecoveryReport, StoreError> {
    let mut entries = Vec::new();
    for relative in &dirty.files {
        let full = path.join(relative);
        let metadata = fs::symlink_metadata(&full)?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "recovery only archives regular files; inspect the unexpected directory or symlink",
            )
            .into());
        }
        let len = metadata.len();
        entries.push(ArchiveEntry { relative: relative.clone(), offset: 0, len, digest: digest_range(&full, 0, len)? });
    }
    if dirty.tail_bytes != 0 {
        entries.push(ArchiveEntry {
            relative: PathBuf::from("journal"),
            offset: head.journal_len,
            len: dirty.tail_bytes,
            digest: digest_range(&path.join("journal"), head.journal_len, dirty.tail_bytes)?,
        });
    }

    // Each relative name is length-prefixed, followed by source offset, length and
    // digest. Archive files are numbered, so a filename cannot escape the archive.
    let mut receipt = b"FCLR\x01".to_vec();
    receipt.extend_from_slice(&head.encode());
    receipt.extend_from_slice(&(entries.len() as u64).to_le_bytes());
    for entry in &entries {
        let name = entry.relative.as_os_str().as_encoded_bytes();
        receipt.extend_from_slice(&(name.len() as u64).to_le_bytes());
        receipt.extend_from_slice(name);
        receipt.extend_from_slice(&entry.offset.to_le_bytes());
        receipt.extend_from_slice(&entry.len.to_le_bytes());
        receipt.extend_from_slice(entry.digest.as_bytes());
    }
    let digest = hash_domain("org.frankenconcrete.durable.recovery.v1", &receipt);
    let orphans = path.join("orphans");
    let archive = orphans.join(digest.to_hex());
    match fs::create_dir(&archive) {
        Ok(()) => {
            observe(Boundary::ArchiveCreated)?;
            sync_dir(&orphans)?;
            observe(Boundary::ArchiveParentSynced)?;
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if !fs::symlink_metadata(&archive)?.is_dir() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "recovery archive is not a directory").into());
            }
        }
        Err(error) => return Err(error.into()),
    }
    for (index, entry) in entries.iter().enumerate() {
        let destination = archive.join(format!("{index:08}"));
        if destination.try_exists()? {
            if fs::metadata(&destination)?.len() != entry.len
                || digest_range(&destination, 0, entry.len)? != entry.digest
            {
                return Err(RefusalCode::DigestMismatch.into());
            }
            continue;
        }
        let temporary = archive.join(format!("{index:08}.next"));
        let mut output = File::create(&temporary)?;
        let mut source = File::open(path.join(&entry.relative))?;
        source.seek(SeekFrom::Start(entry.offset))?;
        if io::copy(&mut source.take(entry.len), &mut output)? != entry.len {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "source changed during recovery").into());
        }
        observe(Boundary::CopyWritten)?;
        output.sync_all()?;
        observe(Boundary::CopySynced)?;
        if digest_range(&temporary, 0, entry.len)? != entry.digest {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "source changed during recovery").into());
        }
        fs::rename(temporary, destination)?;
        observe(Boundary::CopyRenamed)?;
    }
    let receipt_path = archive.join("receipt");
    if receipt_path.try_exists()? {
        if fs::read(&receipt_path)? != receipt {
            return Err(RefusalCode::DigestMismatch.into());
        }
    } else {
        let temporary = archive.join("receipt.next");
        let mut file = File::create(&temporary)?;
        file.write_all(&receipt)?;
        observe(Boundary::ReceiptWritten)?;
        file.sync_all()?;
        observe(Boundary::ReceiptSynced)?;
        fs::rename(temporary, receipt_path)?;
        observe(Boundary::ReceiptRenamed)?;
    }
    // No original is removed until every archive object and its receipt are durable.
    sync_dir(&archive)?;
    observe(Boundary::ArchiveDirectorySynced)?;
    sync_dir(&orphans)?;
    observe(Boundary::ArchiveParentSynced)?;

    if dirty.tail_bytes != 0 {
        let file = OpenOptions::new().write(true).open(path.join("journal"))?;
        file.set_len(head.journal_len)?;
        observe(Boundary::JournalTruncated)?;
        file.sync_all()?;
        observe(Boundary::JournalSynced)?;
    }
    for relative in &dirty.files {
        fs::remove_file(path.join(relative))?;
        observe(Boundary::OriginalRemoved)?;
    }
    sync_dir(&path.join("objects"))?;
    observe(Boundary::ObjectsDirectorySynced)?;
    sync_dir(&path.join("staging"))?;
    observe(Boundary::StagingDirectorySynced)?;
    sync_dir(path)?;
    observe(Boundary::CellDirectorySynced)?;
    Ok(RecoveryReport {
        checkpoint: head.checkpoint,
        receipt: Some(digest),
        archived_files: dirty.files.len(),
        archived_journal_bytes: dirty.tail_bytes,
    })
}

fn digest_range(path: &Path, offset: u64, len: u64) -> io::Result<ContentHash> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut remaining = len;
    let mut hasher = DomainHasher::new("org.frankenconcrete.durable.orphan.v1");
    let mut buffer = [0; 64 * 1024];
    while remaining != 0 {
        let take = remaining.min(buffer.len() as u64) as usize;
        file.read_exact(&mut buffer[..take])?;
        hasher.update(&buffer[..take]);
        remaining -= take as u64;
    }
    Ok(hasher.finalize())
}

#[cfg(test)]
mod tests;
