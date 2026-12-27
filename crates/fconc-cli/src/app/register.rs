//! `forecast register`: a forecast of your own on one of the project's public lanes (plan §33.7; BD-009).
//!
//! The command never reads a clock and never uses the network. It prints what has to be signed; whoever runs it sends
//! that to the timestamp authority and hands the answers back.

use super::scenario::bytes;
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use fconc_ledger::preledger::{Book, ImportError, Standing, import, read};
use fconc_ledger::register::{AUTHORITY_URL, Draft, RegisterError, draft, utc};
use fconc_ledger::witness::{Verifier, to_base64};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::path::Path;

/// Sends every request in the answer (saved as `answer.json`) and keeps what comes back where `--tokens` finds it.
const HOW: &str = r#"mkdir -p tokens; jq -r '.data.forecasts[] | .digest + " " + .request' answer.json | while read digest request; do printf %s "$request" | base64 -d | curl -fsS -H 'Content-Type: application/timestamp-query' --data-binary @- http://timestamp.digicert.com -o "tokens/$digest.tsr"; done"#;
const LIMITATION: &str = "Counted means that the forecast was signed before its cutoff. It says nothing about skill, and it enters no test of the project's: a skill test must be sealed before the first figure that it uses, at the lane's next share of the allowed error. recorded_at, the data and the program behind the forecast are the file's own word. Where `release.on_tape` is false, so is the day on which the figures come out, and with it the cutoff. The program does not know what time it is. Certificates are not checked for revocation. When the figures are out, `forecast results` scores those in a ledger that count.";

fn refused(error: RegisterError) -> CliError {
    match error {
        RegisterError::Form(what) => CliError::usage(what),
        RegisterError::Refused(code, what) => CliError::domain(code, what),
    }
}

/// The witness lines for the answers that `folder` holds, each with its newline.
fn signatures(folder: &str, draft: &Draft, verifier: &mut Verifier) -> Result<String, CliError> {
    let mut found = String::new();
    for line in &draft.lines {
        let path = format!("{folder}/{}.tsr", line.digest);
        if !Path::new(&path).exists() {
            continue;
        }
        let witness = line.witness(&bytes("tokens", &path)?, verifier).map_err(|what| {
            CliError::domain(
                RefusalCode::DigestMismatch,
                format!("{path:?} is no timestamp of {}: {what}", line.series),
            )
        })?;
        found.push_str(&witness);
        found.push('\n');
    }
    if found.is_empty() {
        return Err(CliError::usage(format!(
            "--tokens {folder:?} holds no answer for these forecasts. The authority's answer for each belongs in a file \
             named after its digest, {}.tsr for the first; a changed forecast has another digest",
            draft.lines[0].digest
        )));
    }
    Ok(found)
}

fn row(line: &fconc_ledger::register::Line, book: &Book) -> Json {
    let standing = match book.standing(&line.digest) {
        Some(Standing::Counted) => "Counted",
        Some(Standing::Late) => "Late",
        _ => "Unwitnessed",
    };
    Json::obj(vec![
        ("series", Json::str(&line.series)),
        ("digest", Json::str(&line.digest)),
        ("standing", Json::str(standing)),
        ("signed_by", book.signed_by(&line.digest).map_or(Json::Null, |at| Json::str(&utc(at)))),
        ("request", Json::str(&to_base64(&line.request()))),
        ("line", Json::str(&line.text)),
    ])
}

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["lane", "period", "artifact", "tokens", "store"], &[])?;
    let (lane, period) = (options.required("lane")?, options.required("period")?);
    let given = bytes("artifact", options.required("artifact")?)?;
    let text = std::str::from_utf8(&given).map_err(|_| CliError::usage("--artifact must contain UTF-8 JSON"))?;
    let value = Json::parse(text).map_err(|error| {
        CliError::domain(RefusalCode::NonCanonicalExactInteger, format!("Invalid --artifact JSON: {error}"))
    })?;
    let draft = draft(&value, lane, period).map_err(refused)?;

    let mut verifier = Verifier::digicert();
    let tape: String = draft.lines.iter().map(|line| format!("{}\n", line.text)).collect();
    let witnesses = match options.optional("tokens") {
        Some(folder) => signatures(folder, &draft, &mut verifier)?,
        None => String::new(),
    };
    let failed = |error: ImportError| CliError {
        exit: error.exit(),
        code: error.refusal(),
        also: Vec::new(),
        what: format!("Nothing was registered: {error}"),
    };
    let count = |n: usize| Json::Str(n.to_string());
    let (book, kept) = match options.optional("store") {
        None => (read(&tape, &witnesses, &mut verifier).map_err(failed)?, Json::Null),
        Some(store) => {
            let done = import(Path::new(store), &tape, &witnesses, &mut verifier).map_err(failed)?;
            let kept = Json::obj(vec![
                ("store", Json::str(store)),
                ("created", Json::Bool(done.created)),
                ("added_registrations", count(done.registrations)),
                ("added_timestamps", count(done.timestamps)),
                ("already_held", count(done.known)),
                ("checkpoint", super::ledger::checkpoint_json(done.checkpoint)),
            ]);
            (done.book, kept)
        }
    };

    let standing =
        |wanted: Standing| count(draft.lines.iter().filter(|line| book.standing(&line.digest) == Some(wanted)).count());
    let term = |key: &str| draft.terms.get(key).cloned().unwrap_or(Json::Null);
    let terms = ["basis", "measurand", "resolution", "score", "levels", "unit", "cutoff_rule"];
    let release = draft.release.map_or(Json::Null, |release| {
        Json::obj(vec![("at", Json::str(&utc(release.at))), ("on_tape", Json::Bool(release.on_tape))])
    });
    let digest: String = sha256(&given).iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(VerbOutput::ForecastRegister(JsonDocument(Json::obj(vec![
        ("scope", Json::str("OwnForecastOnAPublicLane")),
        ("lane", Json::str(lane)),
        ("period", Json::str(period)),
        ("cutoff", Json::str(&utc(draft.cutoff))),
        ("release", release),
        ("terms", Json::obj(terms.iter().map(|key| (*key, term(key))).collect())),
        ("input_digest", Json::Str(digest)),
        (
            "next",
            Json::obj(vec![
                ("period", Json::str(&draft.next.0)),
                ("cutoff", draft.next.1.map_or(Json::Null, |at| Json::str(&utc(at)))),
            ]),
        ),
        ("counted", standing(Standing::Counted)),
        ("late", standing(Standing::Late)),
        ("unwitnessed", standing(Standing::Unwitnessed)),
        ("forecasts", Json::Arr(draft.lines.iter().map(|line| row(line, &book)).collect())),
        ("authority", Json::obj(vec![("url", Json::str(AUTHORITY_URL)), ("how", Json::str(HOW))])),
        ("kept", kept),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
