//! Std-only `UnixStream` IPC server and client for `fconc-sealer` (`ADR-GYM-02`, `INV-P1`; plan §44.7).
//!
//! Speaks newline-delimited strict JSON over a Unix domain socket, one request a connection. The verbs are
//! `challenge`, `status`, `commit`, `quote`, `admit`, `finalize` and `close`; any attempt to query hidden seeds, packs,
//! members, or exposure valuations refuses code 601 (`SealedTruthOutsideSealer`, exit 7).
//!
//! No request carries a time or says who the client is: the sealer reads its own clock and measures the rest
//! ([`crate::separation`]). Each client is served on its own thread and has [`CLIENT_LIMIT`] in all, so one that says
//! nothing delays nobody else.

mod durable;

pub use durable::{DurableSealer, OpenError};

use crate::separation::Separation;
use crate::{CampaignPin, SealerEngine, SealerError};
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::decode::{parse_exact_i64, parse_strict_json};
use fconc_wire::exchange::ExactInt;
use std::io::{BufRead, BufReader, Error, ErrorKind, Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Maximum accepted request line length (64 KiB) to prevent memory exhaustion over the socket.
pub const MAX_FRAME_BYTES: usize = 64 * 1024;
/// The time one client has, from its connection to its whole request, however it spreads its bytes.
pub const CLIENT_LIMIT: Duration = Duration::from_secs(5);
/// Clients served at once. When all places are taken, the next client waits until one is free.
pub const CLIENTS: usize = 64;

/// What the sealer observed for one request. It is recorded with the request, so a replay gives the same receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observed {
    /// The sealer's clock (µs since 1970).
    pub now_us: i64,
    /// Whether the client is another user.
    pub separation: Separation,
}

/// The most of a refusal's text that is sent. A refusal can repeat words of the request, and an answer must fit into
/// the system's buffer for the socket, or a client that reads slowly holds its place long after its time.
const DETAIL: usize = 512;

fn error_json(err: &SealerError) -> Json {
    Json::obj(vec![
        ("ok", Json::Bool(false)),
        ("exit", Json::Int(i128::from(err.exit))),
        ("refusal", Json::Str(err.code.to_string())),
        ("name", Json::str(err.code.name())),
        ("error", Json::str(&err.detail[..err.detail.floor_char_boundary(DETAIL)])),
    ])
}

fn malformed(detail: impl Into<String>) -> SealerError {
    SealerError::refused(RefusalCode::NonCanonicalExactInteger, detail)
}

fn opt_str<'a>(obj: &'a Json, key: &str) -> Result<Option<&'a str>, SealerError> {
    match obj.get(key) {
        None => Ok(None),
        Some(Json::Str(s)) => Ok(Some(s.as_str())),
        _ => Err(malformed(format!("field {key:?} must be a string"))),
    }
}

/// Whether `text` is what the sealer writes for a random number: `len` hexadecimal digits in lower case.
fn is_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The token of a request, if it has one. Only the form of a real token is taken: the request is recorded with it, and
/// a record must stay as small as the journal's reader expects.
fn opt_token(req: &Json) -> Result<Option<&str>, SealerError> {
    match opt_str(req, "token")? {
        Some(token) if !is_hex(token, 64) => Err(malformed("field \"token\" must be 64 lowercase hexadecimal digits")),
        token => Ok(token),
    }
}

fn req_str<'a>(obj: &'a Json, key: &str) -> Result<&'a str, SealerError> {
    opt_str(obj, key)?.ok_or_else(|| malformed(format!("missing field {key:?}")))
}

fn opt_hex(obj: &Json, key: &str) -> Result<Option<ContentHash>, SealerError> {
    match obj.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Str(s)) => ContentHash::from_hex(s).map(Some).ok_or_else(|| {
            SealerError::refused(RefusalCode::DigestMismatch, format!("invalid 64-hex digest in {key:?}"))
        }),
        _ => Err(SealerError::refused(RefusalCode::DigestMismatch, format!("{key:?} must be hex string or null"))),
    }
}

fn req_hex(obj: &Json, key: &str) -> Result<ContentHash, SealerError> {
    opt_hex(obj, key)?
        .ok_or_else(|| SealerError::refused(RefusalCode::DigestMismatch, format!("missing required digest {key:?}")))
}

fn req_i64(obj: &Json, key: &str) -> Result<i64, SealerError> {
    let val = obj.get(key).ok_or_else(|| malformed(format!("missing exact integer {key:?}")))?;
    parse_exact_i64(val, key)
        .map_err(|e| SealerError::refused(e.refusal.unwrap_or(RefusalCode::NonCanonicalExactInteger), e.detail))
}

fn opt_bool(obj: &Json, key: &str) -> Result<bool, SealerError> {
    match obj.get(key) {
        None => Ok(false),
        Some(Json::Bool(b)) => Ok(*b),
        _ => Err(malformed(format!("field {key:?} must be a JSON boolean"))),
    }
}

fn parse_request(line: &str) -> Result<Json, SealerError> {
    if line.len() > MAX_FRAME_BYTES {
        return Err(malformed("request frame exceeds 64 KiB limit"));
    }
    parse_strict_json(line.trim())
        .map_err(|e| SealerError::refused(e.refusal.unwrap_or(RefusalCode::NonCanonicalExactInteger), e.detail))
}

fn check_allowed_keys(req: &Json, allowed: &[&[&str]]) -> Result<(), SealerError> {
    let Json::Obj(pairs) = req else { return Err(malformed("sealer request must be a JSON object")) };
    match pairs.iter().find(|(key, _)| key != "op" && !allowed.iter().any(|keys| keys.contains(&key.as_str()))) {
        Some((key, _)) => Err(malformed(format!("unexpected request field {key:?}"))),
        None => Ok(()),
    }
}

/// The four pins a campaign is committed with and each admission repeats.
const PINS: [&str; 4] = ["spec_digest", "core_digest", "closure_digest", "numeric_profile_digest"];

fn pin(req: &Json) -> Result<CampaignPin, SealerError> {
    let [spec, core, closure, numeric] = PINS;
    Ok(CampaignPin {
        spec_digest: req_hex(req, spec)?,
        core_digest: req_hex(req, core)?,
        closure_digest: req_hex(req, closure)?,
        numeric_profile_digest: req_hex(req, numeric)?,
    })
}

fn dispatch(engine: &mut SealerEngine, req: &Json, seen: Observed) -> Result<Json, SealerError> {
    let entry_json = |entry: crate::TranscriptEntry| {
        Json::obj(vec![
            ("ok", Json::Bool(true)),
            ("transcript_seq", ExactInt(i128::from(entry.seq)).to_json()),
            ("transcript_root", Json::str(&entry.root.to_hex())),
        ])
    };
    match req_str(req, "op")? {
        "status" => {
            check_allowed_keys(req, &[&["token"]])?;
            Ok(engine.status(seen.separation).to_json())
        }
        "commit" => {
            check_allowed_keys(req, &[&["campaign_id", "expected_head"], &PINS])?;
            engine.commit(req_str(req, "campaign_id")?, pin(req)?, opt_hex(req, "expected_head")?).map(entry_json)
        }
        "quote" => {
            check_allowed_keys(req, &[&["campaign_id", "ttl_us", "expected_head"]])?;
            let (campaign_id, ttl_us) = (req_str(req, "campaign_id")?, req_i64(req, "ttl_us")?);
            Ok(engine.quote(campaign_id, seen.now_us, ttl_us, opt_hex(req, "expected_head")?)?.to_json())
        }
        "admit" => {
            let own =
                ["request_key", "campaign_id", "policy_digest", "quote_id", "confirmation", "token", "expected_head"];
            check_allowed_keys(req, &[&own, &PINS])?;
            let receipt = engine.admit(crate::AdmitRequest {
                request_key: req_str(req, "request_key")?,
                campaign_id: req_str(req, "campaign_id")?,
                policy_digest: req_hex(req, "policy_digest")?,
                pin: pin(req)?,
                quote_id: req_str(req, "quote_id")?,
                now_us: seen.now_us,
                separation: seen.separation,
                confirmation: opt_bool(req, "confirmation")?,
                expected_head: opt_hex(req, "expected_head")?,
            })?;
            Ok(receipt.to_json())
        }
        "finalize" => {
            check_allowed_keys(req, &[&["request_key", "admission_key", "expected_head"]])?;
            let (request_key, admission_key) = (req_str(req, "request_key")?, req_str(req, "admission_key")?);
            let expected_head = opt_hex(req, "expected_head")?;
            Ok(engine.finalize(request_key, admission_key, seen.now_us, expected_head)?.to_json())
        }
        "close" => {
            check_allowed_keys(req, &[&["campaign_id", "expected_head"]])?;
            engine.close(req_str(req, "campaign_id")?, opt_hex(req, "expected_head")?).map(entry_json)
        }
        // Any non-registered verb (including read_seeds, read_pack, read_valuations, etc.) refuses 601.
        other => Err(SealerError::refused(
            RefusalCode::SealedTruthOutsideSealer,
            format!("unrecognized or forbidden sealer operation {other:?}"),
        )),
    }
}

/// The places for clients, and a signal when one is free.
struct Places(Mutex<usize>, Condvar);

/// One client's place. It is given back when dropped, however the client's thread ends.
struct Place(Arc<Places>);

impl Place {
    fn take(places: &Arc<Places>) -> Self {
        let mut taken = places.0.lock().unwrap_or_else(PoisonError::into_inner);
        while *taken >= CLIENTS {
            taken = places.1.wait(taken).unwrap_or_else(PoisonError::into_inner);
        }
        *taken += 1;
        Self(Arc::clone(places))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        *self.0.0.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        self.0.1.notify_one();
    }
}

/// Serves clients until accepting one fails, and returns that failure.
///
/// Requests change the state one after another; only waiting for a client's bytes happens side by side. A client
/// that does not finish its request in time is dropped, and a failed response is logged: the journal still holds
/// the receipt for a retry.
pub fn serve(listener: &UnixListener, service: DurableSealer) -> Error {
    let service = Arc::new(Mutex::new(service));
    let places = Arc::new(Places(Mutex::new(0), Condvar::new()));
    loop {
        let place = Place::take(&places);
        let mut stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return e,
        };
        let service = Arc::clone(&service);
        let client = std::thread::Builder::new().name("client".to_owned()).spawn(move || {
            let _place = place;
            // A poisoned lock means that a request stopped half way, so the state is not to be trusted.
            let handle = |line: &str| service.lock().map_or_else(|_| durable::unavailable(), |mut s| s.answer(line));
            if let Err(e) = serve_line(&mut stream, handle) {
                eprintln!("sealer connection closed without a complete response: {e}");
            }
        });
        if let Err(e) = client {
            eprintln!("sealer could not serve a client: {e}");
        }
    }
}

/// Sets a time limit on the socket. macOS refuses that once the other end has closed, and then nothing can wait.
fn limit(set: std::io::Result<()>) -> std::io::Result<()> {
    set.or_else(|e| if e.kind() == ErrorKind::InvalidInput { Ok(()) } else { Err(e) })
}

/// Reads up to the first line end, the end of the stream, or one byte more than a frame may hold.
fn read_frame(stream: &mut UnixStream, until: Instant) -> std::io::Result<Vec<u8>> {
    let mut raw = Vec::new();
    let mut part = [0u8; 4096];
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Error::new(ErrorKind::TimedOut, "the client did not finish its request in time"));
        }
        limit(stream.set_read_timeout(Some(left)))?;
        let got = match stream.read(&mut part) {
            Ok(got) => &part[..got],
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if let Some(end) = got.iter().position(|b| *b == b'\n') {
            raw.extend_from_slice(&got[..end]);
            if raw.last() == Some(&b'\r') {
                raw.pop();
            }
            return Ok(raw);
        }
        raw.extend_from_slice(got);
        if got.is_empty() || raw.len() > MAX_FRAME_BYTES {
            return Ok(raw);
        }
    }
}

fn serve_line(stream: &mut UnixStream, handle: impl FnOnce(&str) -> String) -> std::io::Result<()> {
    let until = Instant::now() + CLIENT_LIMIT;
    let raw = read_frame(stream, until)?;
    if raw.is_empty() {
        return Ok(());
    }
    let resp = if raw.len() > MAX_FRAME_BYTES {
        error_json(&malformed("request frame exceeds 64 KiB limit")).encode()
    } else {
        match std::str::from_utf8(&raw) {
            Ok(line) => handle(line),
            Err(_) => error_json(&malformed("request frame is not valid UTF-8")).encode(),
        }
    };
    limit(stream.set_write_timeout(Some(CLIENT_LIMIT)))?;
    stream.write_all(resp.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()
}

/// Sends one JSON request line to a running `fconc-sealer` Unix socket and returns the response line.
pub fn send_request(socket_path: &Path, request_json: &str) -> std::io::Result<String> {
    let mut stream = UnixStream::connect(socket_path)?;
    let write_res =
        stream.write_all(request_json.as_bytes()).and_then(|()| stream.write_all(b"\n")).and_then(|()| stream.flush());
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

/// The folder beside the sealer's socket in which clients answer challenges.
#[must_use]
pub fn drop_dir(socket_path: &Path) -> PathBuf {
    socket_path.with_file_name("drop")
}

/// An answered challenge: the token for one request. The file goes when this is dropped.
#[derive(Debug)]
pub struct Proof {
    /// Goes into the `token` of one `status` or `admit` request.
    pub token: String,
    path: PathBuf,
}

impl Drop for Proof {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Asks the sealer for a challenge and creates the file it names, as this process's user.
///
/// # Errors
/// When the sealer does not answer, answers something else, or the file cannot be created.
pub fn prove(socket_path: &Path) -> std::io::Result<Proof> {
    let reply = send_request(socket_path, r#"{"op":"challenge"}"#)?;
    let odd = || Error::new(ErrorKind::InvalidData, format!("not a challenge: {reply}"));
    let asked = parse_strict_json(&reply).map_err(|_| odd())?;
    let (Ok(file), Ok(content), Ok(token)) =
        (req_str(&asked, "file"), req_str(&asked, "content"), req_str(&asked, "token"))
    else {
        return Err(odd());
    };
    // Whoever answers on the socket must not choose where this process writes, or what: only a new file with random
    // digits for a name and for its content, in a real folder beside the socket.
    if !file.strip_prefix("proof-").is_some_and(|name| is_hex(name, 32)) || !is_hex(content, 64) || !is_hex(token, 64) {
        return Err(odd());
    }
    let folder = drop_dir(socket_path);
    if !std::fs::symlink_metadata(&folder)?.is_dir() {
        return Err(Error::new(ErrorKind::NotADirectory, format!("{folder:?} is not a folder")));
    }
    let path = folder.join(file);
    let mut made = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o644).open(&path)?;
    let proof = Proof { token: token.to_owned(), path };
    // The sealer must be able to read it, whatever this process's own mask is.
    made.set_permissions(std::fs::Permissions::from_mode(0o644))?;
    made.write_all(content.as_bytes())?;
    Ok(proof)
}
