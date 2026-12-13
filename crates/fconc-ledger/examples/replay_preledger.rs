//! Import a pinned, verified Week-1 forecast tape; optionally persist the replay and restore its exact lines.
//! Usage: cargo run -p fconc-ledger --example replay_preledger -- TAPE EXPECTED_SHA256 [--witness-sha256 PIN] [--publish DIR]
//! Restore to stdout: replay_preledger --restore DIR ROWS JOURNAL_HEAD MMR_ROOT
use fconc_core::blake3::{ContentHash, hash_bytes, hash_domain};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::journal::{CellId, Checkpoint, Journal, JournalEntry, Principal, Stream, WorldKind, replay};
use fconc_ledger::{archive, cas::Cas};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, ExitCode};

fn member<'a>(row: &'a Json, field: &str) -> Result<&'a str, String> {
    match row.get(field) {
        Some(Json::Str(text)) => Ok(text),
        _ => Err(format!("missing string field {field}")),
    }
}

enum ImportError {
    Replay(String),
    Archive(archive::ArchiveError),
}

impl From<String> for ImportError {
    fn from(message: String) -> Self {
        Self::Replay(message)
    }
}
impl From<&str> for ImportError {
    fn from(message: &str) -> Self {
        Self::Replay(message.to_owned())
    }
}
impl From<archive::ArchiveError> for ImportError {
    fn from(error: archive::ArchiveError) -> Self {
        Self::Archive(error)
    }
}

fn importer() -> Principal {
    Principal::Service(hash_domain("org.frankenconcrete.principal.service.v1", b"week1-tape-import"))
}

fn witness_stream() -> Stream {
    Stream { world: WorldKind::Replay, segment: hash_domain("org.frankenconcrete.preledger.witness.v1", b"sidecar") }
}

struct Witnesses<'a> {
    bytes: &'a [u8],
    pin: &'a str,
    records: String,
    on_time: String,
}

fn split_export<'a>(export: &'a [u8], pin: Option<&'a str>) -> Result<(&'a [u8], Option<Witnesses<'a>>), ImportError> {
    let Some(pin) = pin else { return Ok((export, None)) };
    let end = export.iter().position(|b| *b == b'\n').ok_or("missing witness header")?;
    let text = std::str::from_utf8(&export[..end]).map_err(|err| err.to_string())?;
    let header = Json::parse(text).map_err(|err| err.to_string())?;
    let size = member(&header, "witness_bytes")?.parse::<usize>().map_err(|err| err.to_string())?;
    let (bytes, tape) = export[end + 1..].split_at_checked(size).ok_or("truncated witness sidecar")?;
    let witnesses = Witnesses {
        bytes,
        pin,
        records: member(&header, "witness_records")?.to_owned(),
        on_time: member(&header, "witnessed_before_cutoff")?.to_owned(),
    };
    Ok((tape, Some(witnesses)))
}

fn rebuild(export: &[u8], expected_sha256: &str, witness_pin: Option<&str>, directory: Option<&Path>) -> Result<Json, ImportError> {
    let (source, witnesses) = split_export(export, witness_pin)?;
    if source.is_empty() {
        return Err("verified tape is empty".into());
    }
    let mut journal = Journal::new(CellId::MIN);
    let author = importer();
    let mut streams = Vec::new();
    let mut late = 0_i128;
    let mut unwitnessed = 0_i128;
    for line in source.split_inclusive(|byte| *byte == b'\n') {
        let text = std::str::from_utf8(line).map_err(|err| err.to_string())?;
        let row = Json::parse(text).map_err(|err| err.to_string())?;
        let p = row.get("registration").ok_or("missing registration")?;
        match member(p, "counted")? {
            "Unwitnessed" => unwitnessed += 1,
            "Late" => late += 1,
            other => return Err(format!("unsupported registration status {other}").into()),
        }
        let segment = Json::Arr(
            ["lane", "series", "learning_protocol"]
                .iter()
                .map(|key| member(p, key).map(Json::str))
                .collect::<Result<Vec<_>, _>>()?,
        )
        .encode();
        // The import is Replay. The original Shadow world, recorded time and claims stay in the body.
        let stream = Stream {
            world: WorldKind::Replay,
            segment: hash_domain("org.frankenconcrete.preledger.segment.v1", segment.as_bytes()),
        };
        journal.append(journal.writer(), author, stream, line).map_err(refusal)?;
        streams.push(stream);
    }

    if let Some(evidence) = &witnesses {
        journal.append(journal.writer(), author, witness_stream(), evidence.bytes).map_err(refusal)?;
        streams.push(witness_stream());
    }
    let checkpoint = journal.checkpoint();
    let mut imported = Cas::default();
    for (key, object) in journal.cas().objects() {
        imported.import(key, object).map_err(refusal)?;
    }
    let rebuilt = replay(checkpoint, journal.rows(), &imported).map_err(refusal)?;
    let mut next = std::collections::BTreeMap::new();
    let originals = source.split_inclusive(|b| *b == b'\n').chain(witnesses.iter().map(|e| e.bytes));
    for (index, (stream, original)) in streams.iter().zip(originals).enumerate() {
        let offset = next.entry(*stream).or_insert(0);
        let (seq, body) = rebuilt.entries(*stream).get(*offset).ok_or("missing replayed row")?;
        *offset += 1;
        let mut remainder = Some(original);
        imported
            .chunks(*body, |part| {
                remainder = remainder.and_then(|bytes| bytes.strip_prefix(part));
            })
            .map_err(refusal)?;
        if *seq != index as u64 + 1 || remainder != Some(&[]) {
            return Err("replayed tape differs from verified source".into());
        }
    }

    let store = if let Some(directory) = directory {
        archive::publish(directory, &journal)?;
        "ImmutableArchive"
    } else {
        "InMemory"
    };
    let mut report = vec![
        ("expected_tape_sha256", Json::str(expected_sha256)),
        ("store", Json::str(store)),
        ("import_world", Json::str("Replay")),
        ("rows", Json::str(&checkpoint.seq.to_string())),
        ("unwitnessed", Json::str(&unwitnessed.to_string())),
        ("late", Json::str(&late.to_string())),
        ("skill_count", Json::str("0")),
        ("tape_blake3", Json::str(&hash_bytes(source).to_hex())),
        ("journal_head", Json::str(&checkpoint.last.to_hex())),
        ("mmr_root", Json::str(&checkpoint.root.to_hex())),
    ];
    if let Some(evidence) = witnesses {
        report.extend([
            ("registrations", Json::str(&(unwitnessed + late).to_string())),
            ("witness_sha256", Json::str(evidence.pin)),
            ("witness_records", Json::str(&evidence.records)),
            ("witnessed_before_cutoff", Json::str(&evidence.on_time)),
        ]);
    }
    Ok(Json::obj(report))
}

fn refusal(err: RefusalCode) -> String {
    format!("{err:?}")
}

fn archive_error(error: archive::ArchiveError) -> ExitCode {
    eprintln!("archive: {error}");
    match error {
        archive::ArchiveError::Integrity(code) => ExitCode::from(code.exit()),
        archive::ArchiveError::Io(_) => ExitCode::from(4),
    }
}

fn restore(args: &[OsString], witnesses_only: bool) -> Result<(), archive::ArchiveError> {
    let usage = || io::Error::new(io::ErrorKind::InvalidInput, "invalid expected checkpoint");
    let seq = args[1].to_str().and_then(|s| s.parse().ok()).ok_or_else(usage)?;
    let digest = |s: &OsString| s.to_str().and_then(ContentHash::from_hex).ok_or_else(usage);
    let checkpoint = Checkpoint { cell: CellId::MIN, seq, last: digest(&args[2])?, root: digest(&args[3])? };
    let archive = archive::restore(Path::new(&args[0]), checkpoint)?;
    let mut bodies = Vec::new();
    for row in &archive.rows {
        let entry = JournalEntry::decode(row)?;
        if entry.author != importer() || entry.stream.world != WorldKind::Replay {
            return Err(RefusalCode::DigestMismatch.into());
        }
        if (entry.stream == witness_stream()) == witnesses_only {
            bodies.push(entry.body);
        }
    }
    if witnesses_only && bodies.len() != 1 {
        return Err(RefusalCode::DigestMismatch.into());
    }
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for body in bodies {
        let mut written = Ok(());
        archive.cas.chunks(body, |part| {
            if written.is_ok() {
                written = stdout.write_all(part);
            }
        })?;
        written?;
    }
    stdout.flush()?;
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|s| s == "--restore" || s == "--restore-witness") && args.len() == 5 {
        return match restore(&args[1..], args[0] == "--restore-witness") {
            Ok(()) => ExitCode::SUCCESS,
            Err(archive::ArchiveError::Io(e)) if e.kind() == io::ErrorKind::InvalidInput => {
                eprintln!("{e}");
                ExitCode::from(2)
            }
            Err(e) => archive_error(e),
        };
    }
    let usage = || {
        eprintln!("usage: replay_preledger TAPE EXPECTED_SHA256 [--witness-sha256 PIN] [--publish DIR]\n       replay_preledger --restore|--restore-witness DIR ROWS JOURNAL_HEAD MMR_ROOT");
        ExitCode::from(2)
    };
    let [tape, expected, options @ ..] = args.as_slice() else { return usage() };
    if tape == "--restore" || tape == "--restore-witness" {
        return usage();
    }
    let mut directory = None;
    let mut witness_pin = None;
    for option in options.chunks(2) {
        match option {
            [flag, dir] if flag == "--publish" && directory.is_none() => directory = Some(Path::new(dir)),
            [flag, pin] if flag == "--witness-sha256" && witness_pin.is_none() => {
                let Some(pin) = pin.to_str() else { return usage() };
                witness_pin = Some(pin);
            }
            _ => return usage(),
        }
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/week1/export_verified_preledger.py");
    let mut verifier = Command::new("python3");
    verifier.arg("-I").arg(script).arg(tape).arg(expected);
    if let Some(pin) = witness_pin {
        verifier.arg("--witness-sha256").arg(pin);
    }
    let verified = match verifier.output() {
        Ok(child) => child,
        Err(err) => {
            eprintln!("starting Week-1 verifier: {err}");
            return ExitCode::from(4);
        }
    };
    if !verified.status.success() {
        eprint!("{}", String::from_utf8_lossy(&verified.stderr));
        return ExitCode::from(match verified.status.code() {
            Some(2) => 2,
            Some(3) => 3,
            _ => 8,
        });
    }
    match rebuild(&verified.stdout, &expected.to_string_lossy(), witness_pin, directory) {
        Ok(report) => {
            println!("{}", report.encode());
            ExitCode::SUCCESS
        }
        Err(ImportError::Archive(e)) => archive_error(e),
        Err(ImportError::Replay(message)) => {
            eprintln!("replay failed: {message}");
            ExitCode::from(8)
        }
    }
}
