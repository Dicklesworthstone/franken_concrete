//! A cell's committed history as one file, and a new cell made from such a file.
//!
//! [`backup`] writes what [`archive::publish`] writes, named after its checkpoint. [`restore`] builds the new cell in a
//! folder beside its place, checks it there, and moves it there whole. So an interrupted restore leaves no store at
//! all, and none that looks damaged. Uncommitted bytes and the `orphans` of the old store are in no backup.

use super::format::Head;
use super::{StoreError, publish_head, sync_dir, verified_snapshot, verify};
use crate::archive::{self, ArchiveError, Restored};
use crate::journal::{Checkpoint, JournalEntry};
use fconc_core::refusal::RefusalCode;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

impl From<ArchiveError> for StoreError {
    fn from(error: ArchiveError) -> Self {
        match error {
            ArchiveError::Io(error) => Self::Io(error),
            ArchiveError::Integrity(code) => Self::Refused(code),
        }
    }
}

/// A backup that is on disk and was read back whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    /// What it holds. A restore asks for all four parts, so they have to be kept somewhere else.
    pub checkpoint: Checkpoint,
    /// The file.
    pub file: PathBuf,
    /// Its size.
    pub bytes: u64,
    /// Whether the same backup was there before.
    pub held_before: bool,
}

/// Copies the committed history of the cell at `store` into one file in `folder`, which has to exist: a folder made
/// here could stand where a disk was not mounted. The store is only read, under a shared lock.
///
/// # Errors
/// 222 for a damaged store or a damaged file of the same name, 224 while a writer holds the store, 240 for an
/// interrupted store, and I/O failures.
pub fn backup(store: impl AsRef<Path>, folder: impl AsRef<Path>) -> Result<Backup, StoreError> {
    let journal = verified_snapshot(store.as_ref())?;
    let folder = folder.as_ref();
    let checkpoint = journal.checkpoint();
    let file = folder.join(archive::file_name(checkpoint));
    let held_before = file.try_exists()?;
    if held_before {
        // The run that wrote it may have failed at this flush.
        sync_dir(folder)?;
    } else {
        archive::publish(folder, &journal)?;
    }
    drop(journal);
    archive::restore(folder, checkpoint)?;
    let bytes = fs::metadata(&file)?.len();
    Ok(Backup { checkpoint, file, bytes, held_before })
}

/// Makes a new cell at `store` from the backup of `expected` in `folder`, and reads it back.
///
/// The caller must have kept `expected` apart from the backup. The new cell's writers go on from the newest writer
/// generation in its history. One cell has one writer: whoever restores must not write to the old store again.
///
/// # Errors
/// 222 for a damaged file, 239 when the folder has backups of this cell and none of this checkpoint, and I/O failures.
/// Something that already stands at `store` is one of these and is left alone. 240 when the new cell is in place and the
/// last flush of its folder failed.
pub fn restore(
    folder: impl AsRef<Path>,
    expected: Checkpoint,
    store: impl AsRef<Path>,
) -> Result<Checkpoint, StoreError> {
    restore_with(folder.as_ref(), expected, store.as_ref(), &mut || Ok(()))
}

/// The folder in which a new cell is built. What is left of it goes when the restore fails.
struct Building(PathBuf);

impl Drop for Building {
    fn drop(&mut self) {
        // After the move nothing has this name any more.
        let _ = fs::remove_dir_all(&self.0);
    }
}

// `step` is called after every write, for the test that fails each of them in turn.
fn restore_with(
    folder: &Path,
    expected: Checkpoint,
    store: &Path,
    step: &mut impl FnMut() -> io::Result<()>,
) -> Result<Checkpoint, StoreError> {
    if store.symlink_metadata().is_ok() {
        let error = io::Error::new(io::ErrorKind::AlreadyExists, "something is there, and a restore replaces nothing");
        return Err(error.into());
    }
    let restored = match archive::restore(folder, expected) {
        Err(ArchiveError::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
            let other = archive::held(folder)?.iter().any(|held| held.cell == expected.cell);
            return Err(if other { RefusalCode::RestoreFrontierMismatch.into() } else { error.into() });
        }
        restored => restored?,
    };
    let name = store.file_name().ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    let parent = store.parent().filter(|parent| !parent.as_os_str().is_empty()).unwrap_or(Path::new("."));
    if parent.canonicalize()?.ancestors().any(|folder| folder.join("HEAD").exists() && folder.join("journal").exists())
    {
        let error =
            io::Error::new(io::ErrorKind::InvalidInput, "the place is inside another store, and would damage it");
        return Err(error.into());
    }
    let mut hidden = OsString::from(".");
    hidden.push(name);
    hidden.push(format!(".restoring-{}", std::process::id()));
    let place = parent.join(hidden);
    // A killed restore leaves its folder, and another process may get the same id: name what is in the way.
    fs::create_dir(&place).map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", place.display())))?;
    let building = Building(place);
    build(&building.0, expected, &restored, step)?;
    drop(restored);
    match verify(&building.0) {
        Ok(actual) if actual == expected => {}
        Ok(_) => return Err(RefusalCode::DigestMismatch.into()),
        // Passed on, 240 would say that the new cell is in place.
        Err(StoreError::Refused(RefusalCode::InterruptedPublishUnrecovered)) => {
            return Err(io::Error::other("the new store has files that the restore did not write").into());
        }
        Err(error) => return Err(error),
    }
    fs::rename(&building.0, store)?;
    step().and_then(|()| sync_dir(parent)).map_err(|error| {
        StoreError::Interrupted(format!("the new store is in place and whole, but its name was not flushed: {error}"))
    })?;
    Ok(expected)
}

fn build(
    path: &Path,
    checkpoint: Checkpoint,
    restored: &Restored,
    step: &mut impl FnMut() -> io::Result<()>,
) -> Result<(), StoreError> {
    let mut write = |file: PathBuf, parts: &[&[u8]]| -> io::Result<()> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(file)?;
        for part in parts {
            file.write_all(part)?;
        }
        file.sync_all()?;
        step()
    };
    write(path.join("writer.lock"), &[])?;
    for folder in ["objects", "staging", "orphans"] {
        fs::create_dir(path.join(folder))?;
    }
    for (key, object) in restored.cas.objects() {
        write(path.join("objects").join(key.to_hex()), &[object])?;
    }
    let mut journal = Vec::new();
    for row in &restored.rows {
        journal.extend_from_slice(&(row.len() as u32).to_le_bytes());
        journal.extend_from_slice(row);
    }
    write(path.join("journal"), &[&journal])?;
    for folder in ["objects", "staging", "orphans"] {
        sync_dir(&path.join(folder))?;
    }
    let epoch = match restored.rows.last() {
        Some(row) => JournalEntry::decode(row)?.epoch,
        None => NonZeroU32::MIN,
    };
    let head = Head { checkpoint, journal_len: journal.len() as u64, epoch };
    publish_head(path, head, &mut |_| step())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::durable::{DurableJournal, restore_verify};
    use crate::journal::{CellId, Principal, Stream, WorldKind};
    use fconc_core::blake3::hash_bytes;

    fn folder(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("fconc-backup-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        path
    }

    /// A cell with a small body, a body of more than one 4 MiB object, and the first body again.
    fn cell(path: &Path) -> Checkpoint {
        let mut journal = DurableJournal::create(path, CellId::MIN).unwrap();
        let author = Principal::Service(hash_bytes(b"backup test"));
        let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"yard") };
        let long: Vec<u8> = (0..1_300_000u32).flat_map(u32::to_le_bytes).collect();
        for body in [b"loaded".as_slice(), long.as_slice(), b"loaded".as_slice()] {
            journal.append(journal.writer(), author, stream, body).unwrap();
        }
        journal.checkpoint().unwrap()
    }

    #[test]
    fn a_restore_that_fails_at_any_write_leaves_nothing_and_can_be_repeated() {
        let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
        let place = folder("steps");
        let (store, backups, new) = (place.join("store"), place.join("backups"), place.join("new"));
        fs::create_dir(&backups).unwrap();
        let checkpoint = cell(&store);
        assert_eq!(backup(&store, &backups).unwrap().checkpoint, checkpoint);
        let names = || fs::read_dir(&place).unwrap().count();
        let before = names();
        let mut failed = 0;
        loop {
            let mut left = failed;
            let result = restore_with(&backups, checkpoint, &new, &mut || {
                if left == 0 {
                    return Err(io::Error::other("planted"));
                }
                left -= 1;
                Ok(())
            });
            match result {
                Ok(restored) => {
                    assert_eq!(restored, checkpoint);
                    break;
                }
                // The last step comes after the move: the store is there and whole, and only its name is not flushed.
                Err(StoreError::Interrupted(_)) => {
                    assert_eq!(restore_verify(&new, checkpoint).unwrap(), checkpoint);
                    fs::remove_dir_all(&new).unwrap();
                }
                Err(StoreError::Io(_)) => assert_eq!(names(), before, "step {failed} left something"),
                Err(error) => panic!("step {failed}: {error}"),
            }
            failed += 1;
        }
        // The lock, the objects of two different bodies, the journal, the four steps of HEAD, and the move.
        let objects = fs::read_dir(new.join("objects")).unwrap().count();
        assert!(objects > 2);
        assert_eq!(failed, 1 + objects + 1 + 4 + 1);

        // The new cell takes appends, and its writer comes after every writer in its history.
        let mut journal = DurableJournal::open(&new).unwrap();
        let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"yard") };
        journal.append(journal.writer(), Principal::Service(hash_bytes(b"later")), stream, b"next").unwrap();
        let rows = journal.journal().unwrap().rows();
        let epochs: Vec<u32> = rows.iter().map(|row| JournalEntry::decode(row).unwrap().epoch.get()).collect();
        assert_eq!(epochs, [1, 1, 1, 2]);
        drop(journal);
        fs::remove_dir_all(place).unwrap();
    }

    #[test]
    fn an_empty_cell_and_an_older_checkpoint_come_back_too() {
        let _guard = crate::FILE_PROCESS_TEST_LOCK.lock().unwrap();
        let place = folder("prefix");
        let (store, new) = (place.join("store"), place.join("new"));
        let empty = DurableJournal::create(&store, CellId::MIN).unwrap().checkpoint().unwrap();
        assert_eq!(backup(&store, &place).unwrap().checkpoint, empty);
        let mut journal = DurableJournal::open(&store).unwrap();
        let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"yard") };
        journal.append(journal.writer(), Principal::Service(hash_bytes(b"one")), stream, b"one").unwrap();
        drop(journal);
        let later = backup(&store, &place).unwrap();
        assert!(!later.held_before && backup(&store, &place).unwrap().held_before);
        assert_eq!(archive::held(&place).unwrap(), [empty, later.checkpoint]);
        assert_eq!(restore(&place, empty, &new).unwrap(), empty);
        assert_eq!(verify(&new).unwrap(), empty);
        // A cell inside another one would make the outer one look interrupted.
        assert!(matches!(restore(&place, empty, new.join("objects/inner")), Err(StoreError::Io(_))));
        assert_eq!(verify(&new).unwrap(), empty);
        fs::remove_dir_all(place).unwrap();
    }
}
