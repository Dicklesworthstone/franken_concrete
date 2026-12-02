//! Create a fresh local cell, commit two synthetic events, reopen it and verify its retained checkpoint.
//! Usage: cargo run --locked -p fconc-ledger --example durable_journal -- NEW_DIRECTORY
use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use fconc_ledger::durable::{DurableJournal, StoreError, restore_verify};
use fconc_ledger::journal::{CellId, Principal, Stream, WorldKind};
use std::path::Path;
use std::process::ExitCode;

fn demonstrate(path: &Path) -> Result<Json, StoreError> {
    let mut journal = DurableJournal::create(path, CellId::MIN)?;
    let author = Principal::Service(hash_bytes(b"example-dispatcher"));
    let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"toy-plant") };
    journal.append(journal.writer(), author, stream, b"loaded")?;
    let checkpoint = journal.append(journal.writer(), author, stream, b"delivered")?;
    drop(journal);

    // The independently retained checkpoint is supplied to verification, never inferred from the store.
    restore_verify(path, checkpoint)?;
    let reopened = DurableJournal::open(path)?;
    let rows = reopened.journal()?.projection().entries(stream).len();
    Ok(Json::obj(vec![
        ("store", Json::str("DurableLocal")),
        ("world", Json::str("Sim")),
        ("origin", Json::str("Synthetic")),
        ("evidence_class", Json::str("Assumed")),
        ("cell", Json::str(&checkpoint.cell.to_string())),
        ("seq", Json::str(&checkpoint.seq.to_string())),
        ("last", Json::str(&checkpoint.last.to_hex())),
        ("root", Json::str(&checkpoint.root.to_hex())),
        ("reopened_rows", Json::str(&rows.to_string())),
        ("no_claim", NoClaimFlags.to_json()),
    ]))
}

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments.len() != 1 {
        eprintln!("usage: durable_journal NEW_DIRECTORY (parent must exist; an existing directory is refused)");
        return ExitCode::from(2);
    }
    match demonstrate(Path::new(&arguments[0])) {
        Ok(result) => { println!("{}", result.encode()); ExitCode::SUCCESS }
        Err(error) => { eprintln!("{error}"); ExitCode::from(error.exit()) }
    }
}
