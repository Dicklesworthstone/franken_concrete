//! Import a pinned, verified Week-1 forecast tape and rebuild it entirely in memory.
//! Usage: cargo run -p fconc-ledger --example replay_preledger -- TAPE EXPECTED_SHA256
use fconc_core::blake3::{hash_bytes, hash_domain};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::cas::Cas;
use fconc_ledger::journal::{CellId, Journal, Principal, Stream, WorldKind, replay};
use std::path::Path;
use std::process::{Command, ExitCode};

fn member<'a>(row: &'a Json, field: &str) -> Result<&'a str, String> {
    match row.get(field) {
        Some(Json::Str(text)) => Ok(text),
        _ => Err(format!("missing string field {field}")),
    }
}

fn rebuild(source: &[u8], expected_sha256: &str) -> Result<Json, String> {
    if source.is_empty() {
        return Err("verified tape is empty".into());
    }
    let mut journal = Journal::new(CellId::MIN);
    let author = Principal::Service(hash_domain("org.frankenconcrete.principal.service.v1", b"week1-tape-import"));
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
            other => return Err(format!("unsupported registration status {other}")),
        }
        let segment = Json::Arr(["lane", "series", "learning_protocol"].iter()
            .map(|key| member(p, key).map(Json::str))
            .collect::<Result<Vec<_>, _>>()?).encode();
        // The import is Replay. The original Shadow world, recorded time and claims stay in the body.
        let stream = Stream { world: WorldKind::Replay,
            segment: hash_domain("org.frankenconcrete.preledger.segment.v1", segment.as_bytes()) };
        journal.append(journal.writer(), author, stream, line).map_err(refusal)?;
        streams.push(stream);
    }

    let checkpoint = journal.checkpoint();
    let mut imported = Cas::default();
    for (key, object) in journal.cas().objects() {
        imported.import(key, object).map_err(refusal)?;
    }
    let rebuilt = replay(checkpoint, journal.rows(), &imported).map_err(refusal)?;
    let mut next = std::collections::BTreeMap::new();
    for (index, (stream, original)) in streams.iter().zip(source.split_inclusive(|b| *b == b'\n')).enumerate() {
        let offset = next.entry(*stream).or_insert(0);
        let (seq, body) = rebuilt.entries(*stream).get(*offset).ok_or("missing replayed row")?;
        *offset += 1;
        let mut remainder = Some(original);
        imported.chunks(*body, |part| { remainder = remainder.and_then(|bytes| bytes.strip_prefix(part)); }).map_err(refusal)?;
        if *seq != index as u64 + 1 || remainder != Some(&[]) {
            return Err("replayed tape differs from verified source".into());
        }
    }

    Ok(Json::obj(vec![
        ("expected_tape_sha256", Json::str(expected_sha256)),
        ("store", Json::str("InMemory")), ("import_world", Json::str("Replay")),
        ("rows", Json::str(&checkpoint.seq.to_string())),
        ("unwitnessed", Json::str(&unwitnessed.to_string())), ("late", Json::str(&late.to_string())),
        ("skill_count", Json::str("0")), ("tape_blake3", Json::str(&hash_bytes(source).to_hex())),
        ("journal_head", Json::str(&checkpoint.last.to_hex())), ("mmr_root", Json::str(&checkpoint.root.to_hex())),
    ]))
}

fn refusal(err: RefusalCode) -> String { format!("{err:?}") }

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: replay_preledger TAPE EXPECTED_SHA256");
        return ExitCode::from(2);
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/week1/export_verified_preledger.py");
    let verified = match Command::new("python3").arg("-I").arg(script).args(&args).output() {
        Ok(child) => child,
        Err(err) => { eprintln!("starting Week-1 verifier: {err}"); return ExitCode::from(4); }
    };
    if !verified.status.success() {
        eprint!("{}", String::from_utf8_lossy(&verified.stderr));
        return ExitCode::from(match verified.status.code() { Some(2) => 2, Some(3) => 3, _ => 8 });
    }
    match rebuild(&verified.stdout, &args[1].to_string_lossy()) {
        Ok(report) => { println!("{}", report.encode()); ExitCode::SUCCESS }
        Err(err) => { eprintln!("replay failed: {err}"); ExitCode::from(8) }
    }
}
