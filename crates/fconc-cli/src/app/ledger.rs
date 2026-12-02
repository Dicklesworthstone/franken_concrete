//! Read-only integrity checks and recovery preparation for local durable authority cells.

use super::{CliError, Options, integer, options};
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_ledger::durable::{StoreError, recovery_plan, restore_verify, verify};
use fconc_ledger::journal::{CellId, Checkpoint};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::fmt::Write as _;
use std::path::Path;

const LIMITATION: &str = "Local journal, CAS and MMR integrity only; no certificate execution, principal authentication, external-anchor verification or operational authority.";

pub(super) fn check(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["store"], &[])?;
    let path = options.required("store")?;
    let checkpoint = verify(path).map_err(|error| failure(path, error))?;
    Ok(VerbOutput::LedgerVerify(JsonDocument(checked(path, checkpoint, None))))
}

pub(super) fn restore(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["store", "cell", "seq", "last", "root"], &[])?;
    let path = options.required("store")?;
    // Parsing every expected component happens before opening the store.
    let expected = checkpoint(&options)?;
    let actual = restore_verify(path, expected).map_err(|error| failure(path, error))?;
    Ok(VerbOutput::LedgerRestoreVerify(JsonDocument(checked(path, actual, Some(expected)))))
}

pub(super) fn preview(args: &[String]) -> Result<VerbOutput, CliError> {
    // Deliberately no --apply option: this read-only envelope cannot describe a mutation.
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
        ("apply_via", Json::str("Rust API fconc_ledger::durable::recover(path, expected_checkpoint)")),
        (
            "recovery_scope",
            Json::str(
                "Explicit Rust API recovery rechecks the complete expected checkpoint under the writer lock, archives uncommitted bytes with a receipt, and preserves the committed prefix. This CLI only previews.",
            ),
        ),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}

fn checked(path: &str, checkpoint: Checkpoint, expected: Option<Checkpoint>) -> Json {
    Json::obj(vec![
        ("scope", Json::str("LocalLedgerIntegrity")),
        ("store", Json::str(path)),
        ("store_state", Json::str("Clean")),
        ("writes_performed", Json::Bool(false)),
        ("checkpoint", checkpoint_json(checkpoint)),
        ("expected_checkpoint", expected.map_or(Json::Null, checkpoint_json)),
        (
            "checks",
            Json::Arr(
                ["committed_journal_chain", "referenced_cas_objects", "mmr_frontier", "no_uncommitted_bytes"]
                    .iter()
                    .map(|check| Json::str(check))
                    .collect(),
            ),
        ),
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

fn checkpoint_json(checkpoint: Checkpoint) -> Json {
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
