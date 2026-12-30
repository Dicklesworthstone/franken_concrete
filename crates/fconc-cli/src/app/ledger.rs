//! Integrity checks, anchors, recovery, backup and restore of local durable authority cells.

use super::scenario::bytes;
use super::{CliError, Options, integer, options};
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::anchor::{self, Anchor, AnchorError};
use fconc_ledger::archive::{file_name, held};
use fconc_ledger::durable::{StoreError, backup, recover, recovery_plan, restore, restore_verify, verify};
use fconc_ledger::journal::{CellId, Checkpoint};
use fconc_ledger::register::{AUTHORITY_URL, from_utc, utc};
use fconc_ledger::witness::{Verifier, to_base64};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::fmt::Write as _;
use std::path::Path;

const LIMITATION: &str = "Local journal, CAS and MMR integrity only; no certificate execution, principal authentication, external-anchor verification or operational authority.";

const BACKUP_LIMITATION: &str = "One checkpoint of one cell: later appends need another backup. It is neither encrypted nor signed, and it leaves out uncommitted bytes and the archives of recoveries.";
const RESTORE_LIMITATION: &str = "The committed history that was backed up, and nothing that came later. Do not write to the old store again: one cell has one writer, and two histories of it cannot be joined.";

const ANCHOR_LIMITATION: &str = "A signed anchor shows that exactly these entries, in this order, existed when the authority signed it. It says nothing about whether they are true, who wrote them, what came later, or whether another ledger was kept beside this one. Keep the anchor and the authority's answer apart from the ledger. The program does not know what time it is; `--as-of` is your word. Certificates are not checked for revocation.";
/// A shell line that sends the request of an answer (saved as `answer.json`) to the authority, and keeps the line and
/// what comes back in a new folder, so that no older proof is written over.
fn how(state: Checkpoint) -> String {
    let folder = format!("anchor-{}-{}", state.cell, state.seq);
    format!(
        "mkdir {folder} && jq -r .data.anchor.text answer.json > {folder}/anchor.txt && jq -r .data.anchor.request \
         answer.json | base64 -d | curl -fsS -H 'Content-Type: application/timestamp-query' --data-binary @- \
         {AUTHORITY_URL} -o {folder}/anchor.tsr"
    )
}

/// What an earlier anchor shows about the store, which stands at `now`.
struct Earlier {
    anchor: Anchor,
    signed_by: i64,
    age_days: Option<i64>,
    /// How old it may be; `None` if no time was given to judge it at.
    within_days: Option<u32>,
    now: Checkpoint,
}

/// Holds the store against the anchor in `file` and the authority's answer in `token`.
fn earlier(store: &str, file: &str, token: &str, options: &Options) -> Result<Earlier, CliError> {
    let given = bytes("anchor", file)?;
    let text = std::str::from_utf8(&given).map_err(|_| CliError::usage("--anchor must contain UTF-8 JSON"))?;
    let anchor = Anchor::read(text).map_err(|error| match error {
        AnchorError::Json(what) => {
            CliError::domain(RefusalCode::NonCanonicalExactInteger, format!("Invalid --anchor JSON: {what}"))
        }
        AnchorError::Form => CliError::usage(format!(
            "--anchor {file:?} is not a line that this command prints as `anchor.text`, byte for byte and with nothing \
             after it but one newline"
        )),
    })?;
    let most = options.optional("within").map(|days| {
        u32::try_from(integer(days, "within")?).map_err(|_| CliError::usage("--within is a number of days"))
    });
    let own = most.transpose()?;
    let as_of = options
        .optional("as-of")
        .map(|at| from_utc(at).ok_or_else(|| CliError::usage("--as-of is a time like 2027-01-31T00:00:00Z")));
    let as_of = as_of.transpose()?;
    if own.is_some() && as_of.is_none() {
        return Err(CliError::usage("--within needs --as-of, since the program does not know what time it is"));
    }
    let stamp = anchor.signed(&bytes("token", token)?, &mut Verifier::digicert()).map_err(|what| {
        CliError::domain(
            RefusalCode::DigestMismatch,
            format!("{token:?} is no timestamp of this anchor; the ledger was not looked at: {what}"),
        )
    })?;
    if as_of.is_some_and(|at| at < stamp.made) {
        let made = utc(stamp.made);
        return Err(CliError::usage(format!("--as-of lies before the anchor was signed, at {made}")));
    }
    // A store that is not the signed one matters more than an old signature.
    let now = anchor::held(Path::new(store), &anchor).map_err(|error| {
        if error.refusal() != Some(RefusalCode::RestoreFrontierMismatch) {
            return failure(store, error);
        }
        let Checkpoint { cell, seq, .. } = anchor.checkpoint;
        CliError::domain(
            RefusalCode::RestoreFrontierMismatch,
            format!(
                "Ledger store {store:?} does not begin with the {seq} entries of cell {cell} that were signed on {}: \
                 it is another ledger, entries are gone, or others stand in their place",
                utc(stamp.made)
            ),
        )
    })?;
    let within = own.unwrap_or(anchor::CADENCE_DAYS);
    let age_days = as_of.map(|at| anchor::age(&stamp, at, Some(within))).transpose().map_err(|code| {
        CliError::domain(
            code,
            format!(
                "The ledger holds what was signed on {}, and that is more than {within} days before {}{}. Sign its \
                 present state: the same command without --anchor gives the request",
                utc(stamp.made),
                options.optional("as-of").unwrap_or_default(),
                if own.is_none() { " (the registered cadence; --within allows another number)" } else { "" }
            ),
        )
    })?;
    let within_days = as_of.map(|_| within);
    Ok(Earlier { anchor, signed_by: stamp.latest, age_days, within_days, now })
}

pub(super) fn anchored(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["store", "anchor", "token", "as-of", "within"], &[])?;
    let store = options.required("store")?;
    let earlier = match (options.optional("anchor"), options.optional("token")) {
        (Some(file), Some(token)) => Some(earlier(store, file, token, &options)?),
        (None, None) if options.optional("as-of").is_none() && options.optional("within").is_none() => None,
        (None, None) => return Err(CliError::usage("--as-of and --within need --anchor and --token")),
        _ => {
            return Err(CliError::usage("--anchor and --token go together: the line and the authority's answer to it"));
        }
    };
    let checkpoint = match &earlier {
        Some(earlier) => earlier.now,
        None => verify(store).map_err(|error| failure(store, error))?,
    };
    if checkpoint.seq == 0 {
        return Err(CliError::usage(format!("Ledger store {store:?} has no entries yet, so there is nothing to sign")));
    }
    let next = Anchor::of(checkpoint);
    let held = earlier.map_or(Json::Null, |earlier| {
        Json::obj(vec![
            ("digest", Json::Str(earlier.anchor.digest())),
            ("signed_by", Json::Str(utc(earlier.signed_by))),
            ("checkpoint", checkpoint_json(earlier.anchor.checkpoint)),
            ("entries_since", Json::Str((checkpoint.seq - earlier.anchor.checkpoint.seq).to_string())),
            ("age_days", earlier.age_days.map_or(Json::Null, |days| Json::Str(days.to_string()))),
            ("within_days", earlier.within_days.map_or(Json::Null, |days| Json::Str(days.to_string()))),
        ])
    });
    Ok(VerbOutput::LedgerAnchor(JsonDocument(Json::obj(vec![
        ("scope", Json::str("LocalLedgerAnchor")),
        ("store", Json::str(store)),
        ("writes_performed", Json::Bool(false)),
        ("checkpoint", checkpoint_json(checkpoint)),
        (
            "anchor",
            Json::obj(vec![
                ("text", Json::str(&next.text)),
                ("digest", Json::Str(next.digest())),
                ("request", Json::Str(to_base64(&next.request()))),
            ]),
        ),
        ("authority", Json::obj(vec![("url", Json::str(AUTHORITY_URL)), ("how", Json::Str(how(checkpoint)))])),
        ("held", held),
        ("limitation", Json::str(ANCHOR_LIMITATION)),
    ]))))
}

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
        also: Vec::new(),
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
        also: Vec::new(),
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
            also: Vec::new(),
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
        also: Vec::new(),
        what: format!("Cannot inspect ledger store {path:?}: {error}. This diagnostic performs no durable writes."),
    }
}
