//! `forecast import-preledger`: the project's real forecasts, checked and kept in a local cell (plan §10.6; BD-009).

use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_core::sha256::sha256;
use fconc_ledger::preledger::import;
use fconc_ledger::witness::Verifier;
use fconc_wire::output::{ForecastLanes, JsonDocument};
use fconc_wire::verbs::VerbOutput;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// A witness file grows by about a megabyte a month, so the scenarios' limit of 4 MiB would not last a year.
const MAX_BYTES: u64 = 64 << 20;
const LIMITATION: &str = "A forecast that counts was written and signed before its own cutoff. That says nothing about skill, which no lane has shown. For the monthly lanes with a release date, the cutoff follows from the date in the line; that it is the publisher's own date, and that the forecast follows from its input, is checked only by the lane's Python reader. `replayed` is true if this tape is byte for byte the one that reader accepted for this build. Certificates are not checked for revocation.";

fn file(option: &str, path: &str) -> Result<String, CliError> {
    let io = |error: std::io::Error| CliError {
        exit: 5,
        code: None,
        also: Vec::new(),
        what: format!("Cannot read the {option} {path:?}: {error}"),
    };
    let source = File::open(path).map_err(io)?;
    if !source.metadata().map_err(io)?.is_file() {
        return Err(CliError::usage(format!("the {option} {path:?} is not a regular file")));
    }
    let mut bytes = Vec::new();
    source.take(MAX_BYTES + 1).read_to_end(&mut bytes).map_err(io)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(CliError::usage(format!("the {option} {path:?} is larger than 64 MiB")));
    }
    String::from_utf8(bytes).map_err(|_| CliError::usage(format!("the {option} {path:?} is not text")))
}

fn digest(text: &str) -> String {
    sha256(text.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["tape", "witnesses", "store"], &[])?;
    let (tape_path, store) = (options.required("tape")?, options.required("store")?);
    let beside = tape_path.strip_suffix(".jsonl").map(|stem| format!("{stem}.witness.jsonl"));
    let witness_path = options.optional("witnesses").map(str::to_owned).or(beside).ok_or_else(|| {
        CliError::usage("--witnesses is needed for a tape whose name doesn't end in .jsonl".to_owned())
    })?;
    let (tape, witnesses) = (file("tape", tape_path)?, file("witness file", &witness_path)?);
    let done = import(Path::new(store), &tape, &witnesses, &mut Verifier::digicert()).map_err(|error| CliError {
        exit: error.exit(),
        code: error.refusal(),
        also: Vec::new(),
        what: format!("Nothing was imported into {store:?}: {error}"),
    })?;

    let (tape_digest, count) = (digest(&tape), |n: usize| Json::Str(n.to_string()));
    let catalog = ForecastLanes.to_json();
    let replayed = match catalog.get("inputs") {
        Some(Json::Arr(inputs)) => {
            inputs.iter().any(|input| input.get("tape_sha256") == Some(&Json::str(&tape_digest)))
        }
        _ => false,
    };
    let lanes = done.book.lanes().into_iter().map(|(lane, held)| {
        Json::obj(vec![
            ("lane", Json::str(lane)),
            ("registrations", count(held.registrations)),
            ("counted", count(held.counted)),
            ("late", count(held.late)),
            ("unwitnessed", count(held.unwitnessed)),
            ("targets", Json::Arr(held.targets.iter().map(|target| Json::str(target)).collect())),
        ])
    });
    Ok(VerbOutput::ForecastImportPreledger(JsonDocument(Json::obj(vec![
        ("scope", Json::str("LocalForecastCell")),
        ("store", Json::str(store)),
        ("created", Json::Bool(done.created)),
        ("input_digest", Json::Str(tape_digest)),
        ("witness_digest", Json::Str(digest(&witnesses))),
        ("replayed", Json::Bool(replayed)),
        ("added_registrations", count(done.registrations)),
        ("added_timestamps", count(done.timestamps)),
        ("already_held", count(done.known)),
        ("checkpoint", super::ledger::checkpoint_json(done.checkpoint)),
        ("lanes", Json::Arr(lanes.collect())),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
