//! Standalone offline verifier binary (`fconc-verify`, plan §31.4, `M0:IV`).

mod economic;

use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::conservation::persistence::verify_store;
use fconc_ledger::journal::{CellId, Checkpoint};
use fconc_verify::minisign::PublicKey;
use fconc_verify::release::{QualificationReceipt, ReleaseReceipt, verify_release_binding};
use fconc_verify::{VerifyError, verify_envelope_str, verify_gate_record, verify_ledger_store};
use std::collections::BTreeSet;
use std::process::ExitCode;

fn usage(detail: &str) -> VerifyError {
    VerifyError { refusal: None, exit: 2, detail: detail.to_owned() }
}

fn hash_arg(raw: &str) -> Result<ContentHash, VerifyError> {
    ContentHash::from_hex(raw).ok_or_else(|| usage("expected a 64-digit hexadecimal digest"))
}

fn verify_conserved(path: &str, segment: &str, rest: &[&str]) -> Result<Json, VerifyError> {
    let segment = hash_arg(segment)?;
    let expected = match rest {
        [] => None,
        ["--checkpoint", cell, seq, last, root] => Some(Checkpoint {
            cell: cell.parse::<CellId>().map_err(|_| usage("expected a nonzero u64 cell"))?,
            seq: seq.parse().map_err(|_| usage("expected a u64 sequence"))?,
            last: hash_arg(last)?,
            root: hash_arg(root)?,
        }),
        _ => return Err(usage("expected conserved PATH SEGMENT [--checkpoint CELL SEQ LAST ROOT]")),
    };
    let (checkpoint, stocks) = verify_store(path, segment, expected).map_err(|err| VerifyError {
        refusal: err.refusal(),
        exit: err.exit(),
        detail: err.to_string(),
    })?;
    let inventory = stocks
        .into_iter()
        .map(|stock| {
            Json::obj(vec![
                ("compartment", Json::Str(stock.key.compartment)),
                ("species", Json::Str(stock.key.species)),
                ("unit", Json::str("mol")),
                ("numerator", Json::Str(stock.moles.num().to_string())),
                ("denominator", Json::Str(stock.moles.den().to_string())),
            ])
        })
        .collect();
    Ok(Json::obj(vec![
        ("verified", Json::Bool(true)),
        ("kind", Json::str("conserved")),
        ("world", Json::str("Sim")),
        ("segment", Json::Str(segment.to_hex())),
        ("checkpoint_matched", Json::Bool(expected.is_some())),
        ("cell", Json::Str(checkpoint.cell.to_string())),
        ("seq", Json::Str(checkpoint.seq.to_string())),
        ("last", Json::Str(checkpoint.last.to_hex())),
        ("root", Json::Str(checkpoint.root.to_hex())),
        ("inventory", Json::Arr(inventory)),
    ]))
}

fn run(args: &[String]) -> Result<Json, VerifyError> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["economic", path, segment, rest @ ..] => economic::verify(path, segment, rest),
        ["conserved", path, segment, rest @ ..] => verify_conserved(path, segment, rest),
        ["ledger", path] => {
            let cp = verify_ledger_store(path)?;
            Ok(Json::obj(vec![
                ("verified", Json::Bool(true)),
                ("kind", Json::str("ledger")),
                ("cell", Json::Str(cp.cell.get().to_string())),
                ("seq", Json::Str(cp.seq.to_string())),
                ("last", Json::str(&cp.last.to_hex())),
                ("root", Json::str(&cp.root.to_hex())),
            ]))
        }
        ["envelope", path] => {
            let raw = std::fs::read_to_string(path).map_err(|e| VerifyError::io(format!("read {path}: {e}")))?;
            let decoded = verify_envelope_str(&raw)?;
            Ok(Json::obj(vec![
                ("verified", Json::Bool(true)),
                ("kind", Json::str("envelope")),
                ("verb", Json::str(&decoded.verb)),
                ("status", Json::str(&decoded.status)),
                ("exit", Json::Int(i128::from(decoded.exit))),
                ("weakest_class", Json::str(&decoded.epistemic.weakest_class)),
            ]))
        }
        ["gaterec", rec_path, log_path] => {
            let rec = std::fs::read(rec_path).map_err(|e| VerifyError::io(format!("read {rec_path}: {e}")))?;
            let log = std::fs::read(log_path).map_err(|e| VerifyError::io(format!("read {log_path}: {e}")))?;
            let verified = verify_gate_record(&rec, &log)?;
            Ok(Json::obj(vec![
                ("verified", Json::Bool(true)),
                ("kind", Json::str("gaterec")),
                ("gate", Json::str(&verified.gate)),
                ("leg", Json::str(&verified.leg)),
                ("verdict", Json::str(verified.verdict.kind())),
                ("digest", Json::str(&verified.digest().to_hex())),
            ]))
        }
        ["signature", key_path, signature_path, file_path] => {
            let bytes = |path: &str| std::fs::read(path).map_err(|e| VerifyError::io(format!("read {path}: {e}")));
            // Nobody signs the first comment. A byte in it that is not UTF-8 changes nothing.
            let text = |path: &str| bytes(path).map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
            let key = PublicKey::read(&text(key_path)?).map_err(|why| VerifyError::failed(format!("{key_path}: {why}")))?;
            let signature = text(signature_path)?;
            let file = bytes(file_path)?;
            let comment = key
                .verify(&signature, &file)
                .map_err(|why| VerifyError::refused(RefusalCode::WorkflowOrForeignRelease, format!("{signature_path}: {why}")))?;
            Ok(Json::obj(vec![
                ("verified", Json::Bool(true)),
                ("kind", Json::str("signature")),
                ("key", Json::Str(key.number())),
                ("trusted_comment", Json::Str(comment)),
            ]))
        }
        ["release", qual_path, rel_path, artifact_path, rest @ ..] => {
            let q_raw = std::fs::read_to_string(qual_path).map_err(|e| VerifyError::io(format!("read {qual_path}: {e}")))?;
            let r_raw = std::fs::read_to_string(rel_path).map_err(|e| VerifyError::io(format!("read {rel_path}: {e}")))?;
            let qual = QualificationReceipt::decode_json(&q_raw)?;
            let rel = ReleaseReceipt::decode_json(&r_raw)?;
            let artifact =
                std::fs::read(artifact_path).map_err(|e| VerifyError::io(format!("read {artifact_path}: {e}")))?;
            let mut revoked = BTreeSet::new();
            let mut extra: Vec<&str> = Vec::new();
            let mut idx = 0;
            while idx < rest.len() {
                if rest[idx] == "--revocations" {
                    idx += 1;
                    let Some(rev_path) = rest.get(idx) else {
                        return Err(VerifyError {
                            refusal: None,
                            exit: 2,
                            detail: "--revocations requires a file path".to_owned(),
                        });
                    };
                    let rev_raw = std::fs::read_to_string(rev_path)
                        .map_err(|e| VerifyError::io(format!("read {rev_path}: {e}")))?;
                    for (line_idx, raw_line) in rev_raw.lines().enumerate() {
                        let line = raw_line.trim();
                        if line.is_empty() || line.starts_with('#') {
                            continue;
                        }
                        if line.len() != 64 || !line.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
                            return Err(VerifyError::failed(format!(
                                "{rev_path}:{}: malformed SHA-256 revocation digest {line:?} (expected 64 lowercase hex chars)",
                                line_idx + 1
                            )));
                        }
                        revoked.insert(line.to_owned());
                    }
                } else if rest[idx].starts_with('-') {
                    return Err(VerifyError {
                        refusal: None,
                        exit: 2,
                        detail: format!("unrecognized flag {:?}", rest[idx]),
                    });
                } else {
                    extra.push(rest[idx]);
                }
                idx += 1;
            }
            let required = verify_release_binding(&qual, &rel, &artifact, &extra, &revoked)?;
            Ok(Json::obj(vec![
                ("verified", Json::Bool(true)),
                ("kind", Json::str("release")),
                ("source_commit", Json::str(&rel.source_commit)),
                ("artifact_sha256", Json::str(&rel.artifact_sha256)),
                ("milestone", Json::str(&required.milestone)),
                ("gates_required", Json::Str(required.gates.len().to_string())),
            ]))
        }
        _ => Err(VerifyError {
            refusal: None,
            exit: 2,
            detail: "usage: fconc-verify <ledger PATH | conserved PATH SEGMENT [--checkpoint CELL SEQ LAST ROOT] | economic PATH SEGMENT [--checkpoint CELL SEQ LAST ROOT] | envelope PATH | gaterec RECORD LOG | release QUAL REL FILE [--revocations FILE] [EXTRA_GATE...] | signature KEY SIGNATURE FILE>".to_owned(),
        }),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(json) => {
            println!("{}", json.encode());
            ExitCode::from(0)
        }
        Err(err) => {
            let out = Json::obj(vec![
                ("verified", Json::Bool(false)),
                ("exit", Json::Int(i128::from(err.exit))),
                ("refusal", err.refusal.map_or(Json::Null, |c| Json::Str(c.to_string()))),
                ("error", Json::str(&err.detail)),
            ]);
            println!("{}", out.encode());
            ExitCode::from(err.exit)
        }
    }
}
