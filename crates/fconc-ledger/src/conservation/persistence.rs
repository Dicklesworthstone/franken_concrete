//! Canonical modeled conservation records and a typed durable Sim projection.
//!
//! The immutable opening and every subsequent transition are stored as versioned little-endian
//! bodies in a dedicated Sim stream. This adapter adds domain replay to the existing CAS/journal/
//! MMR integrity checks; it does not change the opaque journal API, authenticate provenance,
//! publish operational effects or admit chemistry. Observations remain independent audit inputs.
//!
//! Each body is at most 4 MiB, each vector/map at most 4096 entries, and each UTF-8 string at
//! most 256 bytes. The header is FCCONS, NUL, version 1, then one record-kind byte. Lengths are
//! u32 for collections and u16 for strings; exact values are reduced signed-i128 numerator and
//! positive-i128 denominator pairs. Formula maps use Element order, reaction maps string order.

mod decode;
mod encode;

use super::{Chemistry, ConservedLedger, Reaction, Species, Stock, Transition, TransitionAudit};
use crate::durable::{DurableJournal, StoreError};
use crate::journal::{CellId, Checkpoint, Journal, Principal, Stream, WorldKind, Writer};
use fconc_core::blake3::ContentHash;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::UnitError;
use std::fmt;
use std::path::Path;

const MAGIC: &[u8; 8] = b"FCCONS\0\x01";
const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_ITEMS: usize = 4096;
const MAX_TEXT: usize = 256;

/// Immutable chemistry definitions and opening assertion for one dedicated Sim stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// Supplied complete formulas.
    pub species: Vec<Species>,
    /// Supplied reactions, each checked against every participating element.
    pub reactions: Vec<Reaction>,
    /// Supplied starting molecular stocks.
    pub inventory: Vec<Stock>,
}

impl Opening {
    fn ledger(&self) -> Result<ConservedLedger> {
        let chemistry = Chemistry::new(self.species.clone(), self.reactions.clone())?;
        Ok(ConservedLedger::new(chemistry, self.inventory.clone())?)
    }
}

/// A version-1 canonical conserved-domain body. Vector order is explicit and retained.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    /// Exactly one opening, first in its dedicated Sim stream.
    Opening(Opening),
    /// One model transition whose complete domain is checked during append and replay.
    Transition(Transition),
}

impl Record {
    /// Encode a bounded canonical body using fixed little-endian integers and reduced rationals.
    ///
    /// This codec preserves structure; semantic validation requires the stream's prior state.
    /// Oversized values refuse 172. Maps encode in strict key order.
    pub fn encode(&self) -> Result<Vec<u8>> {
        encode::record(self)
    }

    /// Decode one complete body, rejecting unknown versions/tags, reordered or repeated map keys,
    /// non-reduced rationals, trailing bytes and size/count violations with refusal 222.
    ///
    /// A structurally valid transition still requires domain replay before publication.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        decode::record(bytes)
    }
}

/// Domain validation and durable publication remain distinguishable errors.
#[derive(Debug)]
pub enum Error {
    /// Conservation, identity, provenance, basis or exact-arithmetic refusal.
    Domain(UnitError),
    /// Byte integrity, fencing, I/O or uncertain durable publication.
    Store(StoreError),
}

impl Error {
    /// Stable refusal code, if this is a governed refusal rather than foundation I/O.
    pub fn refusal(&self) -> Option<RefusalCode> {
        match self {
            Self::Domain(error) => Some(error.code),
            Self::Store(error) => error.refusal(),
        }
    }

    /// Canonical process exit class.
    pub fn exit(&self) -> u8 {
        match self {
            Self::Domain(error) => error.code.exit(),
            Self::Store(error) => error.exit(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(error) => write!(f, "{error}"),
            Self::Store(error) => write!(f, "{error}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<UnitError> for Error {
    fn from(error: UnitError) -> Self {
        Self::Domain(error)
    }
}
impl From<StoreError> for Error {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}
impl From<RefusalCode> for Error {
    fn from(code: RefusalCode) -> Self {
        Self::Store(StoreError::Refused(code))
    }
}

/// Result of a canonical conserved-domain operation.
pub type Result<T> = std::result::Result<T, Error>;

fn corrupt() -> Error {
    RefusalCode::DigestMismatch.into()
}

fn budget() -> Error {
    UnitError::new(RefusalCode::QuantityOverflow, "conserved record exceeds its declared encoding budget").into()
}

fn stream(segment: ContentHash) -> Stream {
    Stream { world: WorldKind::Sim, segment }
}

/// Independently rebuild one committed conserved Sim projection from verified journal/CAS bodies.
///
/// Exactly one opening must precede every transition. The journal is dedicated to this Sim stream;
/// a different world/segment or an unrelated opaque row is refused, never silently skipped.
/// Integrity failures refuse 222; domain violations retain their original conservation refusal.
pub fn rebuild(journal: &Journal, segment: ContentHash) -> Result<ConservedLedger> {
    if journal.rows().is_empty() || journal.rows().len() > MAX_ITEMS + 1 {
        return Err(corrupt());
    }
    let projection = crate::journal::replay(journal.checkpoint(), journal.rows(), journal.cas())?;
    let entries = projection.entries(stream(segment));
    if entries.len() != journal.rows().len() {
        return Err(corrupt());
    }
    let mut ledger = None;
    for (_, reference) in entries {
        if reference.len > MAX_BYTES as u64 {
            return Err(corrupt());
        }
        let mut bytes = Vec::with_capacity(reference.len as usize);
        journal.cas().chunks(*reference, |chunk| bytes.extend_from_slice(chunk))?;
        match Record::decode(&bytes)? {
            Record::Opening(opening) if ledger.is_none() => ledger = Some(opening.ledger()?),
            Record::Transition(transition) => {
                ledger.as_mut().ok_or_else(corrupt)?.apply(&transition)?;
            }
            Record::Opening(_) => return Err(corrupt()),
        }
    }
    ledger.ok_or_else(corrupt)
}

/// Verify a clean durable snapshot and replay the complete dedicated Sim inventory without
/// advancing its writer epoch. An optional independently held checkpoint binds all four
/// frontier fields. A mismatch refuses 239 before domain replay.
pub fn verify_store(
    path: impl AsRef<Path>,
    segment: ContentHash,
    expected: Option<Checkpoint>,
) -> Result<(Checkpoint, Vec<Stock>)> {
    let journal = crate::durable::verified_snapshot(path.as_ref())?;
    let checkpoint = journal.checkpoint();
    if expected.is_some_and(|expected| expected != checkpoint) {
        return Err(RefusalCode::RestoreFrontierMismatch.into());
    }
    let ledger = rebuild(&journal, segment)?;
    Ok((checkpoint, ledger.inventory()))
}

/// Successful durable event, pairing its acknowledged checkpoint with checked balances.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedTransition {
    /// Checkpoint returned by the existing root-last durable publisher.
    pub checkpoint: Checkpoint,
    /// Domain checks that were completed before publication began.
    pub audit: TransitionAudit,
}

/// A live exclusively locked Sim journal with a domain-validated in-memory projection.
///
/// The generic durable publisher remains unchanged. If it reports an uncertain append, this
/// adapter also disables projection reads until explicit recovery and a successful reopen.
#[derive(Debug)]
pub struct ConservedJournal {
    store: DurableJournal,
    segment: ContentHash,
    ledger: ConservedLedger,
}

impl ConservedJournal {
    /// Validate and encode the opening before creating a new durable directory, then publish it.
    ///
    /// The directory must not exist. After an I/O/interruption error, inspect and recover any
    /// retained store before retrying. Principal and evidence references are not authenticated.
    pub fn create(
        path: impl AsRef<Path>,
        cell: CellId,
        segment: ContentHash,
        author: Principal,
        opening: Opening,
    ) -> Result<Self> {
        let ledger = opening.ledger()?;
        let body = Record::Opening(opening).encode()?;
        let mut store = DurableJournal::create(path, cell)?;
        store.append(store.writer(), author, stream(segment), &body)?;
        Ok(Self { store, segment, ledger })
    }

    /// Acquire a fresh durable writer epoch, verify the store and replay the complete Sim stream.
    /// The epoch advances before domain replay, so a failed replay may still fence old tokens.
    /// Such a domain failure leaves the committed domain checkpoint unchanged.
    pub fn open(path: impl AsRef<Path>, segment: ContentHash) -> Result<Self> {
        let store = DurableJournal::open(path)?;
        let ledger = rebuild(store.journal()?, segment)?;
        Ok(Self { store, segment, ledger })
    }

    /// The current generation token; stale tokens are still rejected by the durable publisher.
    pub fn writer(&self) -> Writer {
        self.store.writer()
    }

    /// A clean acknowledged checkpoint; an uncertain append refuses 240.
    pub fn checkpoint(&self) -> Result<Checkpoint> {
        Ok(self.store.checkpoint()?)
    }

    /// Domain inventory at the acknowledged checkpoint; never returns a stale projection after
    /// an uncertain append, even when the physical HEAD may already have advanced.
    pub fn inventory(&self) -> Result<Vec<Stock>> {
        self.store.journal()?;
        Ok(self.ledger.inventory())
    }

    /// Check every domain balance before durable append; install the candidate only after ACK.
    ///
    /// A model refusal leaves journal/CAS/checkpoint and projection untouched. A durable failure
    /// keeps the existing fencing/recovery semantics; retry requires inspecting its outcome.
    pub fn append(
        &mut self,
        writer: Writer,
        author: Principal,
        transition: &Transition,
    ) -> Result<PublishedTransition> {
        let rows = self.store.journal()?.rows().len();
        if writer != self.store.writer() {
            return Err(RefusalCode::WriterFenced.into());
        }
        if rows > MAX_ITEMS {
            return Err(UnitError::new(
                RefusalCode::QuantityOverflow,
                format!("conserved journal reached its {MAX_ITEMS}-transition publication budget"),
            )
            .into());
        }
        let mut candidate = self.ledger.clone();
        let audit = candidate.apply(transition)?;
        let body = Record::Transition(transition.clone()).encode()?;
        let checkpoint = self.store.append(writer, author, stream(self.segment), &body)?;
        self.ledger = candidate;
        Ok(PublishedTransition { checkpoint, audit })
    }
}

#[cfg(test)]
mod tests;
