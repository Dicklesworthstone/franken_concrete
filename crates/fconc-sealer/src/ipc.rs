//! Std-only `UnixStream` IPC server and client for `fconc-sealer` (`ADR-GYM-02`, `INV-P1`).
//!
//! Speaks newline-delimited strict JSON over a Unix domain socket. Only the five registered verbs
//! (`status`, `commit`, `quote`, `admit`, `finalize`) exist; any attempt to query hidden seeds, packs,
//! members, or exposure valuations refuses code 601 (`SealedTruthOutsideSealer`, exit 7).

mod durable;

pub use durable::{DurableSealer, OpenError};

use crate::{SealerEngine, SealerError};
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::decode::{parse_exact_i64, parse_strict_json};
use fconc_wire::exchange::ExactInt;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;

/// Maximum accepted request line length (64 KiB) to prevent memory exhaustion over the socket.
pub const MAX_FRAME_BYTES: usize = 64 * 1024;

fn error_json(err: &SealerError) -> Json {
    Json::obj(vec![
        ("ok", Json::Bool(false)),
        ("exit", Json::Int(i128::from(err.exit))),
        ("refusal", Json::Str(err.code.to_string())),
        ("name", Json::str(err.code.name())),
        ("error", Json::str(&err.detail)),
    ])
}

fn req_str<'a>(obj: &'a Json, key: &str) -> Result<&'a str, SealerError> {
    match obj.get(key) {
        Some(Json::Str(s)) => Ok(s.as_str()),
        _ => Err(SealerError::refused(
            RefusalCode::NonCanonicalExactInteger,
            format!("missing or non-string field {key:?}"),
        )),
    }
}

fn opt_hex(obj: &Json, key: &str) -> Result<Option<ContentHash>, SealerError> {
    match obj.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Str(s)) => ContentHash::from_hex(s)
            .map(Some)
            .ok_or_else(|| SealerError::refused(RefusalCode::DigestMismatch, format!("invalid 64-hex digest in {key:?}"))),
        _ => Err(SealerError::refused(RefusalCode::DigestMismatch, format!("{key:?} must be hex string or null"))),
    }
}

fn req_hex(obj: &Json, key: &str) -> Result<ContentHash, SealerError> {
    opt_hex(obj, key)?.ok_or_else(|| {
        SealerError::refused(RefusalCode::DigestMismatch, format!("missing required digest {key:?}"))
    })
}

fn req_i64(obj: &Json, key: &str) -> Result<i64, SealerError> {
    let val = obj.get(key).ok_or_else(|| {
        SealerError::refused(RefusalCode::NonCanonicalExactInteger, format!("missing exact integer {key:?}"))
    })?;
    parse_exact_i64(val, key).map_err(|e| {
        SealerError::refused(e.refusal.unwrap_or(RefusalCode::NonCanonicalExactInteger), e.detail)
    })
}

/// Processes one raw newline-delimited JSON request line against `engine`.
#[must_use]
pub fn handle_request_line(engine: &mut SealerEngine, line: &str) -> String {
    match parse_request(line).and_then(|req| dispatch(engine, &req)) {
        Ok(json) => json.encode(),
        Err(err) => error_json(&err).encode(),
    }
}

fn parse_request(line: &str) -> Result<Json, SealerError> {
    if line.len() > MAX_FRAME_BYTES {
        return Err(SealerError::refused(
            RefusalCode::NonCanonicalExactInteger,
            "request frame exceeds 64 KiB limit",
        ));
    }
    parse_strict_json(line.trim()).map_err(|err| SealerError::refused(
        err.refusal.unwrap_or(RefusalCode::NonCanonicalExactInteger),
        err.detail,
    ))
}

fn check_allowed_keys(req: &Json, allowed: &[&str]) -> Result<(), SealerError> {
    let Json::Obj(pairs) = req else {
        return Err(SealerError::refused(
            RefusalCode::NonCanonicalExactInteger,
            "sealer request must be a JSON object",
        ));
    };
    for (k, _) in pairs {
        if !allowed.contains(&k.as_str()) {
            return Err(SealerError::refused(
                RefusalCode::NonCanonicalExactInteger,
                format!("unexpected request field {k:?}"),
            ));
        }
    }
    Ok(())
}

fn opt_bool(obj: &Json, key: &str) -> Result<bool, SealerError> {
    match obj.get(key) {
        None => Ok(false),
        Some(Json::Bool(b)) => Ok(*b),
        _ => Err(SealerError::refused(
            RefusalCode::NonCanonicalExactInteger,
            format!("field {key:?} must be a JSON boolean"),
        )),
    }
}

fn dispatch(engine: &mut SealerEngine, req: &Json) -> Result<Json, SealerError> {
    let op = req_str(req, "op")?;
    match op {
        "status" => {
            check_allowed_keys(req, &["op"])?;
            Ok(engine.status().to_json())
        }
        "commit" => {
            check_allowed_keys(req, &["op", "campaign_id", "spec_digest", "expected_head"])?;
            let campaign_id = req_str(req, "campaign_id")?;
            let spec_digest = req_hex(req, "spec_digest")?;
            let expected_head = opt_hex(req, "expected_head")?;
            let entry = engine.commit(campaign_id, spec_digest, expected_head)?;
            Ok(Json::obj(vec![
                ("ok", Json::Bool(true)),
                ("transcript_seq", ExactInt(i128::from(entry.seq)).to_json()),
                ("transcript_root", Json::str(&entry.root.to_hex())),
            ]))
        }
        "quote" => {
            check_allowed_keys(req, &["op", "campaign_id", "now_us", "ttl_us", "expected_head"])?;
            let campaign_id = req_str(req, "campaign_id")?;
            let now_us = req_i64(req, "now_us")?;
            let ttl_us = req_i64(req, "ttl_us")?;
            let expected_head = opt_hex(req, "expected_head")?;
            let quote = engine.quote(campaign_id, now_us, ttl_us, expected_head)?;
            Ok(quote.to_json())
        }
        "admit" => {
            check_allowed_keys(
                req,
                &["op", "request_key", "campaign_id", "policy_digest", "quote_id", "now_us", "confirmation", "expected_head"],
            )?;
            let request_key = req_str(req, "request_key")?;
            let campaign_id = req_str(req, "campaign_id")?;
            let policy_digest = req_hex(req, "policy_digest")?;
            let quote_id = req_str(req, "quote_id")?;
            let now_us = req_i64(req, "now_us")?;
            let confirmation = opt_bool(req, "confirmation")?;
            let expected_head = opt_hex(req, "expected_head")?;
            let receipt = engine.admit(crate::AdmitRequest {
                request_key,
                campaign_id,
                policy_digest,
                quote_id,
                now_us,
                confirmation,
                expected_head,
            })?;
            Ok(receipt.to_json())
        }
        "finalize" => {
            check_allowed_keys(req, &["op", "request_key", "admission_key", "expected_head"])?;
            let request_key = req_str(req, "request_key")?;
            let admission_key = req_str(req, "admission_key")?;
            let expected_head = opt_hex(req, "expected_head")?;
            let receipt = engine.finalize(request_key, admission_key, expected_head)?;
            Ok(receipt.to_json())
        }
        // Any non-registered verb (including read_seeds, read_pack, read_valuations, etc.) refuses 601.
        other => Err(SealerError::refused(
            RefusalCode::SealedTruthOutsideSealer,
            format!("unrecognized or forbidden sealer operation {other:?}"),
        )),
    }
}

/// Serves one request on a connected `UnixStream` and closes cleanly.
#[cfg(unix)]
pub fn serve_connection(engine: &mut SealerEngine, stream: &mut std::os::unix::net::UnixStream) -> std::io::Result<()> {
    serve_line(stream, |line| handle_request_line(engine, line))
}

#[cfg(unix)]
fn serve_line(
    stream: &mut std::os::unix::net::UnixStream,
    handle: impl FnOnce(&str) -> String,
) -> std::io::Result<()> {
    // Allow up to MAX_FRAME_BYTES payload plus optional CRLF framing (\r\n) plus 1 sentinel byte to detect oversize.
    let mut limited = stream.try_clone()?.take((MAX_FRAME_BYTES + 3) as u64);
    let mut raw = Vec::new();
    let mut reader = BufReader::new(&mut limited);
    let n = reader.read_until(b'\n', &mut raw)?;
    if n == 0 {
        return Ok(());
    }
    if raw.last() == Some(&b'\n') {
        raw.pop();
        if raw.last() == Some(&b'\r') {
            raw.pop();
        }
    }
    let resp = if raw.len() > MAX_FRAME_BYTES {
        error_json(&SealerError::refused(
            RefusalCode::NonCanonicalExactInteger,
            "request frame exceeds 64 KiB limit",
        ))
        .encode()
    } else {
        match std::str::from_utf8(&raw) {
            Ok(line) => handle(line),
            Err(_) => error_json(&SealerError::refused(
                RefusalCode::NonCanonicalExactInteger,
                "request frame is not valid UTF-8",
            ))
            .encode(),
        }
    };
    stream.write_all(resp.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()
}

/// Sends one JSON request line to a running `fconc-sealer` Unix socket and returns the response line.
#[cfg(unix)]
pub fn send_request(socket_path: &Path, request_json: &str) -> std::io::Result<String> {
    let mut stream = std::os::unix::net::UnixStream::connect(socket_path)?;
    let write_res = stream
        .write_all(request_json.as_bytes())
        .and_then(|()| stream.write_all(b"\n"))
        .and_then(|()| stream.flush());
    let mut reader = BufReader::new(stream);
    let mut resp = String::new();
    let read_res = reader.read_line(&mut resp);
    if !resp.trim().is_empty() {
        return Ok(resp.trim_end().to_owned());
    }
    write_res?;
    read_res?;
    Ok(resp.trim_end().to_owned())
}
