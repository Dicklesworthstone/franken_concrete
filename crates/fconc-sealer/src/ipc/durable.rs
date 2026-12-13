//! Durable admission, quote consumption and finalization for the private sealer service.

use super::{MAX_FRAME_BYTES, dispatch, error_json, parse_request};
use crate::{SealerConfig, SealerEngine, SealerError, verify_secret_dir_permissions};
use fconc_core::blake3::{hash_bytes, hash_domain};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::durable::{DurableJournal, StoreError};
use fconc_ledger::journal::{CellId, JournalEntry, Principal, Stream, WorldKind};
use std::fmt;
use std::path::Path;

const MAGIC: &[u8; 5] = b"FCSJ\x01";
// Every accepted operation uses small, bounded identifiers and scalar fields.
// A record holds a fixed-width root and response digest, then one accepted request.
const HEADER: usize = MAGIC.len() + 32 + 32;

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
}

impl DurableSealer {
    /// Open or initialize the journal under the verified private secret directory.
    /// Every existing accepted request must reproduce its original receipt and transcript
    /// root under the same key, separation setting and horizon charge.
    pub fn open(secret_dir: &Path, config: SealerConfig) -> Result<Self, OpenError> {
        verify_secret_dir_permissions(secret_dir).map_err(OpenError::Custody)?;
        Self::open_store(secret_dir, config).map_err(OpenError::Store)
    }

    fn open_store(secret_dir: &Path, config: SealerConfig) -> Result<Self, StoreError> {
        let path = secret_dir.join("journal-v1");
        let author = Principal::Sealer(hash_domain("org.frankenconcrete.sealer.identity.v1", &config.sealer_secret));
        let mut settings = config.horizon_max_cost_us.to_le_bytes().to_vec();
        settings.extend_from_slice(config.separation.as_str().as_bytes());
        let stream =
            Stream { world: WorldKind::Sim, segment: hash_domain("org.frankenconcrete.sealer.config.v1", &settings) };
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
            if row.author != author || row.stream != stream || row.body.len > (HEADER + MAX_FRAME_BYTES) as u64 {
                return Err(RefusalCode::DigestMismatch.into());
            }
            let mut body = Vec::with_capacity(row.body.len as usize);
            journal.cas().chunks(row.body, |chunk| body.extend_from_slice(chunk))?;
            replay(&mut engine, &body, row.seq)?;
        }
        Ok(Self { store, engine: Some(engine), stream, author })
    }

    /// Dispatch a request and acknowledge a new transition only after durable publication.
    /// Status, refused requests and already-acknowledged idempotent retries append nothing.
    pub fn handle_request_line(&mut self, line: &str) -> String {
        let Some(engine) = self.engine.as_mut() else { return unavailable() };
        let before = engine.transcript.len();
        let mut req = match parse_request(line) {
            Ok(value) => value,
            Err(err) => return error_json(&err).encode(),
        };
        let reply = match dispatch(engine, &req) {
            Ok(value) => value.encode(),
            Err(err) => return error_json(&err).encode(),
        };
        if engine.transcript.len() == before {
            return reply;
        }

        let mut body = Vec::with_capacity(HEADER + line.len());
        body.extend_from_slice(MAGIC);
        body.extend_from_slice(engine.transcript_root.as_bytes());
        body.extend_from_slice(hash_bytes(reply.as_bytes()).as_bytes());
        body.extend_from_slice(canonical_request(&mut req).as_bytes());
        if self.store.append(self.store.writer(), self.author, self.stream, &body).is_err() {
            self.engine = None;
            return unavailable();
        }
        reply
    }

    /// Serve a single bounded IPC frame. Publication precedes the socket write, so
    /// disconnecting after an admission or finalization does not lose the receipt.
    #[cfg(unix)]
    pub fn serve_connection(&mut self, stream: &mut std::os::unix::net::UnixStream) -> std::io::Result<()> {
        super::serve_line(stream, |line| self.handle_request_line(line))
    }
}

// Accepted requests are flat, closed-schema objects containing only scalar values.
fn canonical_request(req: &mut Json) -> String {
    if let Json::Obj(fields) = req {
        fields.sort_by(|(a, _), (b, _)| a.cmp(b));
    }
    req.encode()
}

fn unavailable() -> String {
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
    let mut req = parse_request(line).map_err(|_| bad)?;
    if canonical_request(&mut req) != line {
        return Err(bad);
    }
    let reply = dispatch(engine, &req).map_err(|_| bad)?;
    if engine.transcript.len() as u64 != seq
        || engine.transcript_root.as_bytes() != root
        || hash_bytes(reply.encode().as_bytes()).as_bytes() != digest
    {
        return Err(bad);
    }
    Ok(())
}
