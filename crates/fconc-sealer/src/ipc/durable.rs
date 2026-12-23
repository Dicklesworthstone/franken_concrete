//! Durable admission, quote consumption and finalization for the private sealer service.

use super::{
    MAX_FRAME_BYTES, Observed, check_allowed_keys, dispatch, error_json, opt_str, parse_request, req_i64, req_str,
};
use crate::separation::{CHALLENGE_LIFE, Proofs, Separation};
use crate::{SealerConfig, SealerEngine, SealerError};
use fconc_core::blake3::{hash_bytes, hash_domain};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::durable::{DurableJournal, StoreError};
use fconc_ledger::journal::{CellId, JournalEntry, Principal, Stream, WorldKind};
use fconc_wire::decode::parse_strict_json;
use fconc_wire::exchange::ExactInt;
use std::fmt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

// Version 2: a record holds what the sealer observed as well as the request. Version 1 took both from the client.
const MAGIC: &[u8; 5] = b"FCSJ\x02";
// Every accepted operation uses small, bounded identifiers and scalar fields.
// A record holds a fixed-width root and response digest, then the observation and one accepted request.
const HEADER: usize = MAGIC.len() + 32 + 32;
const OBSERVATION: usize = 256;

/// Failure to open or replay the private service journal.
#[derive(Debug)]
pub enum OpenError {
    /// Directory custody refused.
    Custody(SealerError),
    /// Storage failure, writer conflict or committed record mismatch.
    Store(StoreError),
}

impl OpenError {
    /// Governed exit class for the standalone process.
    #[must_use]
    pub fn exit(&self) -> u8 {
        match self {
            Self::Custody(e) => e.exit,
            Self::Store(e) => e.exit(),
        }
    }
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Custody(e) => e.fmt(f),
            Self::Store(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for OpenError {}

/// A single-writer Sim service restored from private accepted request records.
///
/// An append failure disables the engine, including its status surface. A client can
/// then inspect and recover the committed prefix before retrying a lost response.
pub struct DurableSealer {
    store: DurableJournal,
    engine: Option<SealerEngine>,
    stream: Stream,
    author: Principal,
    proofs: Proofs,
}

impl DurableSealer {
    /// Open or initialize the journal under the verified private secret directory, and the folder `drop_dir` in
    /// which clients answer challenges. Every existing accepted request must reproduce its original receipt and
    /// transcript root under the same key and horizon charge, and what was observed then.
    pub fn open(secret_dir: &Path, drop_dir: &Path, config: SealerConfig) -> Result<Self, OpenError> {
        let proofs = Proofs::new(secret_dir, drop_dir).map_err(OpenError::Custody)?;
        Self::open_store(secret_dir, config, proofs).map_err(OpenError::Store)
    }

    fn open_store(secret_dir: &Path, config: SealerConfig, proofs: Proofs) -> Result<Self, StoreError> {
        let path = secret_dir.join("journal-v1");
        let author = Principal::Sealer(hash_domain("org.frankenconcrete.sealer.identity.v1", &config.sealer_secret));
        let settings = config.horizon_max_cost_us.to_le_bytes();
        let stream =
            Stream { world: WorldKind::Sim, segment: hash_domain("org.frankenconcrete.sealer.config.v2", &settings) };
        let mut engine = SealerEngine::new(config);
        // Local sealer journal. The author binds the actual key; the cell number is
        // local to this service and does not allocate a global authority namespace.
        let cell = CellId::MIN;
        let store = match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_dir() => DurableJournal::open(&path)?,
            Ok(_) => return Err(RefusalCode::DigestMismatch.into()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => DurableJournal::create(&path, cell)?,
            Err(err) => return Err(err.into()),
        };
        let journal = store.journal()?;
        if journal.checkpoint().cell != cell {
            return Err(RefusalCode::DigestMismatch.into());
        }
        for bytes in journal.rows() {
            let row = JournalEntry::decode(bytes)?;
            if row.author != author
                || row.stream != stream
                || row.body.len > (HEADER + OBSERVATION + MAX_FRAME_BYTES) as u64
            {
                return Err(RefusalCode::DigestMismatch.into());
            }
            let mut body = Vec::with_capacity(row.body.len as usize);
            journal.cas().chunks(row.body, |chunk| body.extend_from_slice(chunk))?;
            replay(&mut engine, &body, row.seq)?;
        }
        Ok(Self { store, engine: Some(engine), stream, author, proofs })
    }

    /// What the sealer sees for itself: its clock, never behind its own history, and the client's user.
    fn observe(&mut self, req: &Json) -> Result<Observed, SealerError> {
        let clock = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_micros());
        let clock = i64::try_from(clock).unwrap_or(i64::MAX);
        let now_us = self.engine.as_ref().map_or(clock, |engine| engine.instant(clock));
        Ok(Observed { now_us, separation: self.proofs.measure(opt_str(req, "token")?) })
    }

    /// A new challenge. It changes no history, so it is not recorded, and a restart forgets it.
    fn challenge(&mut self, req: &Json) -> Result<Json, SealerError> {
        check_allowed_keys(req, &[])?;
        let made = self.proofs.challenge().map_err(|e| {
            SealerError::refused(RefusalCode::SealerSeparationAbsent, format!("no challenge without random bytes: {e}"))
        })?;
        Ok(Json::obj(vec![
            ("ok", Json::Bool(true)),
            ("file", Json::Str(made.file)),
            ("content", Json::Str(made.content)),
            ("token", Json::Str(made.token)),
            ("expires_in_us", ExactInt(CHALLENGE_LIFE.as_micros() as i128).to_json()),
        ]))
    }

    /// Dispatch a request and acknowledge a new transition only after durable publication.
    /// Status, challenges, refused requests and already-acknowledged idempotent retries append nothing.
    pub fn answer(&mut self, line: &str) -> String {
        if self.engine.is_none() {
            return unavailable();
        }
        let mut req = match parse_request(line) {
            Ok(value) => value,
            Err(err) => return error_json(&err).encode(),
        };
        if req.get("op") == Some(&Json::str("challenge")) {
            return self.challenge(&req).unwrap_or_else(|err| error_json(&err)).encode();
        }
        let seen = match self.observe(&req) {
            Ok(seen) => seen,
            Err(err) => return error_json(&err).encode(),
        };
        let Some(engine) = self.engine.as_mut() else { return unavailable() };
        let before = engine.transcript.len();
        let reply = match dispatch(engine, &req, seen) {
            Ok(value) => value.encode(),
            Err(err) => return error_json(&err).encode(),
        };
        if engine.transcript.len() == before {
            return reply;
        }

        let mut body = Vec::with_capacity(HEADER + OBSERVATION + line.len());
        body.extend_from_slice(MAGIC);
        body.extend_from_slice(engine.transcript_root.as_bytes());
        body.extend_from_slice(hash_bytes(reply.as_bytes()).as_bytes());
        sort_fields(&mut req);
        body.extend_from_slice(record(seen, req).encode().as_bytes());
        if self.store.append(self.store.writer(), self.author, self.stream, &body).is_err() {
            self.engine = None;
            return unavailable();
        }
        reply
    }

    /// Serve a single bounded IPC frame. Publication precedes the socket write, so
    /// disconnecting after an admission or finalization does not lose the receipt.
    pub fn serve_connection(&mut self, stream: &mut std::os::unix::net::UnixStream) -> std::io::Result<()> {
        super::serve_line(stream, |line| self.answer(line))
    }
}

// Accepted requests are flat, closed-schema objects containing only scalar values.
fn sort_fields(req: &mut Json) {
    if let Json::Obj(fields) = req {
        fields.sort_by(|(a, _), (b, _)| a.cmp(b));
    }
}

fn record(seen: Observed, req: Json) -> Json {
    Json::obj(vec![
        ("now_us", ExactInt(i128::from(seen.now_us)).to_json()),
        ("request", req),
        ("separation", Json::str(seen.separation.word())),
    ])
}

pub(super) fn unavailable() -> String {
    error_json(&SealerError::refused(
        RefusalCode::InterruptedPublishUnrecovered,
        "sealer publication failed; verify the committed journal and recover before retrying",
    ))
    .encode()
}

fn replay(engine: &mut SealerEngine, body: &[u8], seq: u64) -> Result<(), RefusalCode> {
    let bad = RefusalCode::DigestMismatch;
    if body.len() <= HEADER || !body.starts_with(MAGIC) {
        return Err(bad);
    }
    let root = &body[MAGIC.len()..MAGIC.len() + 32];
    let digest = &body[MAGIC.len() + 32..HEADER];
    let line = std::str::from_utf8(&body[HEADER..]).map_err(|_| bad)?;
    let held = parse_strict_json(line).map_err(|_| bad)?;
    let mut req = held.get("request").cloned().ok_or(bad)?;
    let separation = req_str(&held, "separation").ok().and_then(Separation::from_word).ok_or(bad)?;
    let seen = Observed { now_us: req_i64(&held, "now_us").map_err(|_| bad)?, separation };
    sort_fields(&mut req);
    if record(seen, req.clone()).encode() != line || engine.instant(seen.now_us) != seen.now_us {
        return Err(bad);
    }
    let reply = dispatch(engine, &req, seen).map_err(|_| bad)?;
    if engine.transcript.len() as u64 != seq
        || engine.transcript_root.as_bytes() != root
        || hash_bytes(reply.encode().as_bytes()).as_bytes() != digest
    {
        return Err(bad);
    }
    Ok(())
}
