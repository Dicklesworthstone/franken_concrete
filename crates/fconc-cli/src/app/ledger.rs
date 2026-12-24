//! Integrity checks, recovery, backup and restore of local durable authority cells.

use super::{CliError, Options, integer, options};
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_ledger::archive::{file_name, held};
use fconc_ledger::durable::{StoreError, backup, recover, recovery_plan, restore, restore_verify, verify};
use fconc_ledger::journal::{CellId, Checkpoint};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::fmt::Write as _;
use std::path::Path;

const LIMITATION: &str = "Local journal, CAS and MMR integrity only; no certificate execution, principal authentication, external-anchor verification or operational authority.";

const BACKUP_LIMITATION: &str = "One checkpoint of one cell: later appends need another backup. It is neither encrypted nor signed, and it leaves out uncommitted bytes and the archives of recoveries.";
const RESTORE_LIMITATION: &str = "The committed history that was backed up, and nothing that came later. Do not write to the old store again: one cell has one writer, and two histories of it cannot be joined.";

pub(super) fn check(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["store"], &[])?;
    let path = options.required("store")?;
    let checkpoint = verify(path).map_err(|error| failure(path, error))?;
    Ok(VerbOutput::LedgerVerify(JsonDocument(checked(path, checkpoint, None))))
}

pub(super) fn restore_verified(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["store", "cell", "seq", "last", "root"], &[])?;
    let path = options.required("store")?;
    // Parsing every expected component happens before opening the store.
    let expected = checkpoint(&options)?;
    let actual = restore_verify(path, expected).map_err(|error| failure(path, error))?;
    Ok(VerbOutput::LedgerRestoreVerify(JsonDocument(checked(path, actual, Some(expected)))))
}

pub(super) fn preview(args: &[String]) -> Result<VerbOutput, CliError> {
    // Deliberately no --apply option: a preview never writes. `apply` below is its own command.
    let options = options(args, &["store"], &[])?;
    let path = options.required("store")?;
    let plan = recovery_plan(path).map_err(|error| failure(path, error))?;
    let clean = plan.is_clean();
    Ok(VerbOutput::LedgerRecover(JsonDocument(Json::obj(vec![
        ("scope", Json::str("LocalLedgerIntegrity")),
        ("store", Json::str(path)),
        ("store_state", Json::str(if clean { "Clean" } else { "InterruptedPublish" })),
        ("preview_only", Json::Bool(true)),
        ("writes_performed", Json::Bool(false)),
        ("checkpoint", checkpoint_json(plan.checkpoint)),
        ("committed_journal_bytes", Json::Str(plan.committed_journal_bytes.to_string())),
        ("tail_bytes", Json::Str(plan.tail_bytes.to_string())),
        ("orphan_files", Json::Arr(plan.orphan_files.iter().map(|path| path_json(path)).collect())),
        ("path_encoding", Json::Str(format!("{} OsStr encoded bytes; hex is lossless", std::env::consts::OS))),
        ("needs_recovery", Json::Bool(!clean)),
        ("apply_via", Json::str("fconc ledger recover-apply with this store and all four parts of this checkpoint")),
        (
            "recovery_scope",
            Json::str(
                "Recovery rechecks the complete expected checkpoint under the writer lock, archives uncommitted bytes with a receipt, and preserves the committed prefix. This command only previews it.",
            ),
        ),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}

pub(super) fn apply(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["store", "cell", "seq", "last", "root"], &[])?;
    let path = options.required("store")?;
    // Parsing every expected component happens before opening the store.
    let expected = checkpoint(&options)?;
    let report = recover(path, expected).map_err(|error| CliError {
        exit: error.exit(),
        code: error.refusal(),
        what: format!(
            "Cannot recover ledger store {path:?}: {error}. No uncommitted byte is removed before its archived copy \
             and receipt are on disk; run fconc ledger recover to see what is left, then try again."
        ),
    })?;
    let receipt = report.receipt.map(|digest| digest.to_hex());
    Ok(VerbOutput::LedgerRecoverApply(JsonDocument(Json::obj(vec![
        ("scope", Json::str("LocalLedgerIntegrity")),
        ("store", Json::str(path)),
        ("store_state", Json::str("Clean")),
        ("writes_performed", Json::Bool(receipt.is_some())),
        ("checkpoint", checkpoint_json(report.checkpoint)),
        ("archive", receipt.as_ref().map_or(Json::Null, |digest| Json::Str(format!("orphans/{digest}")))),
        ("receipt", receipt.map_or(Json::Null, Json::Str)),
        ("archived_files", Json::Str(report.archived_files.to_string())),
        ("archived_journal_bytes", Json::Str(report.archived_journal_bytes.to_string())),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}

pub(super) fn back_up(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["store", "to"], &[])?;
    let (store, folder) = (options.required("store")?, options.required("to")?);
    // A copy inside the store would go with it.
    if let (Ok(inner), Ok(outer)) = (Path::new(folder).canonicalize(), Path::new(store).canonicalize())
        && inner.starts_with(&outer)
    {
        return Err(CliError::usage("--to is inside the store, and would be lost with it; name a folder elsewhere"));
    }
    let made = backup(store, folder).map_err(|error| CliError {
        exit: error.exit(),
        code: error.refusal(),
        what: format!(
            "Cannot back up ledger store {store:?} to {folder:?}: {error}. The store is unchanged. The folder must \
             exist: a folder made here could stand where a disk is not mounted. If a finished file is there, a second \
             run checks it."
        ),
    })?;
    Ok(VerbOutput::LedgerBackup(JsonDocument(Json::obj(vec![
        ("scope", Json::str("LocalLedgerBackup")),
        ("store", Json::str(store)),
        ("file", Json::Str(Path::new(folder).join(file_name(made.checkpoint)).to_string_lossy().into_owned())),
        ("bytes", Json::Str(made.bytes.to_string())),
        ("writes_performed", Json::Bool(!made.held_before)),
        ("same_disk", same_disk(store, folder).map_or(Json::Null, Json::Bool)),
        ("checkpoint", checkpoint_json(made.checkpoint)),
        ("checks", Json::Arr(["store_verified", "file_read_back"].iter().map(|check| Json::str(check)).collect())),
        (
            "keep",
            Json::str(
                "Write down all four parts of the checkpoint in another place. fconc ledger restore asks for them.",
            ),
        ),
        ("limitation", Json::str(BACKUP_LIMITATION)),
    ]))))
}

/// Whether both paths are on one mounted disk, where the system tells it.
fn same_disk(one: &str, other: &str) -> Option<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        Some(std::fs::metadata(one).ok()?.dev() == std::fs::metadata(other).ok()?.dev())
    }
    #[cfg(not(unix))]
    {
        let _ = (one, other);
        None
    }
}

pub(super) fn restored(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["from", "store", "cell", "seq", "last", "root"], &[])?;
    let (folder, store) = (options.required("from")?, options.required("store")?);
    // Parsing every expected component happens before opening the folder.
    let expected = checkpoint(&options)?;
    let actual = restore(folder, expected, store).map_err(|error| {
        let others: Vec<String> = held(Path::new(folder))
            .unwrap_or_default()
            .iter()
            .filter(|other| other.cell == expected.cell && **other != expected)
            .map(|other| other.seq.to_string())
            .collect();
        let others = if others.is_empty() {
            "no other backup of this cell".to_owned()
        } else {
            format!("backups of this cell at sequence {}", others.join(", "))
        };
        let left = if matches!(error, StoreError::Interrupted(_)) {
            "Check the new store with fconc ledger restore-verify"
        } else {
            "No store was made or changed"
        };
        CliError {
            exit: error.exit(),
            code: error.refusal(),
            what: format!(
                "Cannot restore cell {} at sequence {} from {folder:?} to {store:?}: {error}. The folder has {others}. \
                 {left}.",
                expected.cell, expected.seq
            ),
        }
    })?;
    Ok(VerbOutput::LedgerRestore(JsonDocument(Json::obj(vec![
        ("scope", Json::str("LocalLedgerBackup")),
        ("folder", Json::str(folder)),
        ("store", Json::str(store)),
        ("store_state", Json::str("Clean")),
        ("writes_performed", Json::Bool(true)),
        ("checkpoint", checkpoint_json(actual)),
        ("expected_checkpoint", checkpoint_json(expected)),
        ("checks", checks()),
        ("limitation", Json::str(RESTORE_LIMITATION)),
    ]))))
}

fn checks() -> Json {
    let checks = ["committed_journal_chain", "referenced_cas_objects", "mmr_frontier", "no_uncommitted_bytes"];
    Json::Arr(checks.iter().map(|check| Json::str(check)).collect())
}

fn checked(path: &str, checkpoint: Checkpoint, expected: Option<Checkpoint>) -> Json {
    Json::obj(vec![
        ("scope", Json::str("LocalLedgerIntegrity")),
        ("store", Json::str(path)),
        ("store_state", Json::str("Clean")),
        ("writes_performed", Json::Bool(false)),
        ("checkpoint", checkpoint_json(checkpoint)),
        ("expected_checkpoint", expected.map_or(Json::Null, checkpoint_json)),
        ("checks", checks()),
        ("limitation", Json::str(LIMITATION)),
    ])
}

fn checkpoint(options: &Options) -> Result<Checkpoint, CliError> {
    let cell = u64::try_from(integer(options.required("cell")?, "cell")?)
        .ok()
        .and_then(CellId::new)
        .ok_or_else(|| CliError::usage("--cell must be a nonzero u64 decimal integer"))?;
    let seq = u64::try_from(integer(options.required("seq")?, "seq")?)
        .map_err(|_| CliError::usage("--seq exceeds the u64 sequence range"))?;
    let hash = |name| {
        ContentHash::from_hex(options.required(name)?)
            .ok_or_else(|| CliError::usage(format!("--{name} requires exactly 64 hexadecimal digits")))
    };
    Ok(Checkpoint { cell, seq, last: hash("last")?, root: hash("root")? })
}

pub(super) fn checkpoint_json(checkpoint: Checkpoint) -> Json {
    Json::obj(vec![
        ("cell", Json::Str(checkpoint.cell.get().to_string())),
        ("seq", Json::Str(checkpoint.seq.to_string())),
        ("last", Json::Str(checkpoint.last.to_hex())),
        ("root", Json::Str(checkpoint.root.to_hex())),
    ])
}

fn path_json(path: &Path) -> Json {
    // A staged filename need not be UTF-8. Never silently replace bytes with U+FFFD.
    let bytes = path.as_os_str().as_encoded_bytes();
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(hex, "{byte:02x}");
    }
    Json::obj(vec![
        ("relative_path", path.to_str().map_or(Json::Null, Json::str)),
        ("encoded_path_hex", Json::Str(hex)),
    ])
}

fn failure(path: &str, error: StoreError) -> CliError {
    CliError {
        exit: error.exit(),
        code: error.refusal(),
        what: format!("Cannot inspect ledger store {path:?}: {error}. This diagnostic performs no durable writes."),
    }
}
