//! Durable, exactly replayable supplied-Sim economic exposures (plan §§12, 27.9).
//!
//! This dedicated stream retains its immutable monetary/clock opening and complete economic
//! events, not a trusted balance snapshot. Every append and rebuild re-executes the existing
//! [`ExposureBook`] rules. A successful event identity has one canonical payload and author;
//! exact retries recover its original checkpoint without appending a row, even after reopening.
//! No exposure or valuation is obtained from the sealer and no economic observation is admitted.

mod codec;

use crate::durable::{DurableJournal, LoadLimits, StoreError};
use crate::journal::{CellId, Checkpoint, Journal, JournalEntry, Principal, Stream, WorldKind, Writer};
use crate::mmr::Frontier;
use fconc_core::blake3::{ContentHash, hash_domain};
use fconc_core::econ::{EconomicEvent, ExposureBook, ExposureId, ExposureTransition, MonetaryBasis};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::{Rational, UnitError};
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

const MAGIC: &[u8; 8] = b"FCECON\0\x01";
const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_HISTORY_BYTES: usize = 16 * 1024 * 1024;
const MAX_EVENTS: usize = 4096;
const MAX_CASH: usize = 4096;
const MAX_TEXT: usize = 256;
const LOAD_LIMITS: LoadLimits =
    LoadLimits { rows: (MAX_EVENTS + 1) as u64, body_bytes: MAX_BYTES as u64, history_bytes: MAX_HISTORY_BYTES as u64 };

/// Immutable basis for a dedicated supplied-Sim exposure stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    /// Anchor whose discount factor is exactly one.
    pub anchor: ConcreteTime,
    /// Full monetary basis, including currency, price year/deflator and delivery basis.
    pub basis: MonetaryBasis,
}

impl Opening {
    fn book(&self) -> ExposureBook {
        ExposureBook::new(self.anchor, self.basis.clone())
    }
}

/// Stable caller-supplied operation identity and its complete economic transition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// An immutable operation identity, distinct from exposure, payment and causal identities.
    pub id: ContentHash,
    /// Exact dated operands replayed against the prior book before publication.
    pub event: EconomicEvent,
}

/// A bounded canonical version-1 economic body. One is decoded, applied and dropped at a time, so its size on the stack
/// costs less than an allocation for each.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum Record {
    /// Exactly one opening, first in the dedicated stream.
    Opening(Opening),
    /// Exactly one accepted economic operation; retries do not produce another record.
    Event(Event),
}

impl Record {
    /// Encode fixed-width little-endian integers, explicit enum tags and reduced rationals.
    /// This preserves operands; state-dependent validation belongs to append or rebuild.
    pub fn encode(&self) -> Result<Vec<u8>> {
        codec::encode(self)
    }

    /// Decode a complete body. Unknown versions/tags, noncanonical fractions, oversized
    /// collections/strings and trailing bytes refuse 222 rather than being repaired.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        codec::decode(bytes)
    }
}

/// Domain validation remains distinct from byte-integrity, fencing and publication errors.
#[derive(Debug)]
pub enum Error {
    /// Economic identity, date, monetary basis or exact-arithmetic refusal.
    Domain(UnitError),
    /// Durable I/O, byte-integrity, writer fencing or uncertain publication.
    Store(StoreError),
}

impl Error {
    /// Governed refusal, when the error is not foundation I/O.
    pub fn refusal(&self) -> Option<RefusalCode> {
        match self {
            Self::Domain(error) => Some(error.code),
            Self::Store(error) => error.refusal(),
        }
    }

    /// Existing closed exit class of the underlying error.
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

/// Result of a supplied-Sim economic persistence operation.
pub type Result<T> = std::result::Result<T, Error>;

fn corrupt() -> Error {
    RefusalCode::DigestMismatch.into()
}

fn budget() -> Error {
    UnitError::new(
        RefusalCode::QuantityOverflow,
        "economic stream exceeds 4096 events, 4096 total cash flows, 256-byte text, 4 MiB per record or 16 MiB history",
    )
    .into()
}

fn stream(segment: ContentHash) -> Stream {
    Stream { world: WorldKind::Sim, segment }
}

fn event_digest(bytes: &[u8]) -> ContentHash {
    hash_domain("org.frankenconcrete.economic.event.v1", bytes)
}

fn check_book(book: &ExposureBook) -> Result<()> {
    if book.totals().reconciliation_residual()?.quanta() != Rational::ZERO {
        return Err(corrupt());
    }
    Ok(())
}

/// Durable acknowledgment of the original publication, returned unchanged on an exact retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublishedEvent {
    /// Stable operation identity.
    pub event_id: ContentHash,
    /// Economic identity affected by this operation.
    pub exposure_id: ExposureId,
    /// Original acknowledged prefix, which can precede the stream's current checkpoint on retry.
    pub checkpoint: Checkpoint,
}

#[derive(Clone, Debug)]
struct Applied {
    digest: ContentHash,
    author: Principal,
    receipt: PublishedEvent,
}

/// A complete checked economic projection and its retained operation acknowledgments.
#[derive(Clone, Debug)]
pub struct Projection {
    book: ExposureBook,
    events: BTreeMap<ContentHash, Applied>,
    history_bytes: usize,
}

impl Projection {
    /// Recomputed balances, lifetimes, dated cash and reconciliation terms.
    pub const fn book(&self) -> &ExposureBook {
        &self.book
    }

    /// Number of distinct accepted operations, excluding the opening.
    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    /// Original acknowledgment for a known operation, reconstructed from its verified journal prefix.
    pub fn receipt(&self, id: ContentHash) -> Option<PublishedEvent> {
        self.events.get(&id).map(|event| event.receipt)
    }

    fn candidate(&self, event: &Event, body_bytes: usize) -> Result<(ExposureBook, ExposureId)> {
        if self.events.len() >= MAX_EVENTS
            || self.history_bytes.checked_add(body_bytes).is_none_or(|total| total > MAX_HISTORY_BYTES)
        {
            return Err(budget());
        }
        let added = match event.event.transition() {
            ExposureTransition::Settle { cash, .. } | ExposureTransition::PartiallySettle { cash, .. } => cash.len(),
            _ => 0,
        };
        if added > MAX_CASH || self.book.cash_flows().count() > MAX_CASH - added {
            return Err(budget());
        }
        let mut candidate = self.book.clone();
        let exposure = candidate.apply(event.event.clone())?;
        check_book(&candidate)?;
        Ok((candidate, exposure))
    }
}

/// Independently check journal/CAS/MMR integrity and replay every economic operation.
///
/// Mixed worlds/segments, opaque bodies, missing/repeated openings and duplicate persisted
/// operation identities refuse. Valid journal hashes cannot override economic domain checks.
/// No partial projection is returned when a late record fails.
pub fn rebuild(journal: &Journal, segment: ContentHash) -> Result<Projection> {
    if journal.rows().is_empty() || journal.rows().len() > MAX_EVENTS + 1 {
        return Err(corrupt());
    }
    let mut history_bytes = 0u64;
    for row in journal.rows() {
        let entry = JournalEntry::decode(row)?;
        history_bytes = history_bytes.checked_add(entry.body.len).ok_or_else(corrupt)?;
        if entry.body.len > MAX_BYTES as u64 || history_bytes > MAX_HISTORY_BYTES as u64 {
            return Err(corrupt());
        }
    }
    let checked = crate::journal::replay(journal.checkpoint(), journal.rows(), journal.cas())?;
    if checked.entries(stream(segment)).len() != journal.rows().len() {
        return Err(corrupt());
    }
    let mut projection: Option<Projection> = None;
    let mut frontier = Frontier::default();
    for row in journal.rows() {
        let entry = JournalEntry::decode(row)?;
        let mut bytes = Vec::with_capacity(entry.body.len as usize);
        journal.cas().chunks(entry.body, |chunk| bytes.extend_from_slice(chunk))?;
        let last = hash_domain("org.frankenconcrete.journal.entry.v1", row);
        frontier.push(last);
        let checkpoint = Checkpoint { cell: entry.cell, seq: entry.seq, last, root: frontier.root(entry.seq) };
        match Record::decode(&bytes)? {
            Record::Opening(opening) if projection.is_none() && entry.seq == 1 => {
                projection =
                    Some(Projection { book: opening.book(), events: BTreeMap::new(), history_bytes: bytes.len() });
            }
            Record::Event(event) => {
                let projection = projection.as_mut().ok_or_else(corrupt)?;
                if projection.events.contains_key(&event.id) {
                    return Err(RefusalCode::IdReuse.into());
                }
                let (book, exposure_id) = projection.candidate(&event, bytes.len())?;
                let receipt = PublishedEvent { event_id: event.id, exposure_id, checkpoint };
                projection
                    .events
                    .insert(event.id, Applied { digest: event_digest(&bytes), author: entry.author, receipt });
                projection.book = book;
                projection.history_bytes += bytes.len();
            }
            Record::Opening(_) => return Err(corrupt()),
        }
    }
    let projection = projection.ok_or_else(corrupt)?;
    check_book(projection.book())?;
    Ok(projection)
}

/// Read-only verification of one locked durable snapshot, optionally bound to an independently
/// retained exact checkpoint. This does not advance the writer epoch or mutate the store.
pub fn verify_store(
    path: impl AsRef<Path>,
    segment: ContentHash,
    expected: Option<Checkpoint>,
) -> Result<(Checkpoint, Projection)> {
    let journal = crate::durable::verified_snapshot_bounded(path.as_ref(), LOAD_LIMITS)?;
    let checkpoint = journal.checkpoint();
    if expected.is_some_and(|expected| expected != checkpoint) {
        return Err(RefusalCode::RestoreFrontierMismatch.into());
    }
    let projection = rebuild(&journal, segment)?;
    Ok((checkpoint, projection))
}

/// Exclusively locked durable supplied-Sim economic stream.
///
/// The domain projection is installed only after durable acknowledgment. An uncertain append
/// disables projection reads and retries until explicit recovery and reopening, preserving the
/// storage backend's conservative handling of an already-published head.
#[derive(Debug)]
pub struct EconomicJournal {
    store: DurableJournal,
    segment: ContentHash,
    projection: Projection,
}

impl EconomicJournal {
    /// Encode the opening before creating a new directory, then durably publish it. An existing
    /// path refuses. A failed initialization is retained for inspection, not overwritten.
    pub fn create(
        path: impl AsRef<Path>,
        cell: CellId,
        segment: ContentHash,
        author: Principal,
        opening: Opening,
    ) -> Result<Self> {
        let body = codec::encode_opening(&opening)?;
        let projection = Projection { book: opening.book(), events: BTreeMap::new(), history_bytes: body.len() };
        let mut store = DurableJournal::create(path, cell)?;
        store.append(store.writer(), author, stream(segment), &body)?;
        Ok(Self { store, segment, projection })
    }

    /// Check the complete store and replay every event under an exclusive lock before publishing
    /// a new writer epoch. A resource, integrity, stream or economic refusal changes no bytes.
    pub fn open(path: impl AsRef<Path>, segment: ContentHash) -> Result<Self> {
        let (store, projection) =
            DurableJournal::open_bounded_validated(path.as_ref(), LOAD_LIMITS, |journal| rebuild(journal, segment))?;
        Ok(Self { store, segment, projection })
    }

    /// Current writer generation; retained tokens from earlier opens are fenced.
    pub fn writer(&self) -> Writer {
        self.store.writer()
    }

    /// Current acknowledged frontier; refuses 240 after any uncertain publication.
    pub fn checkpoint(&self) -> Result<Checkpoint> {
        Ok(self.store.checkpoint()?)
    }

    /// Only the clean, acknowledged economic state is readable.
    pub fn book(&self) -> Result<&ExposureBook> {
        self.store.journal()?;
        Ok(self.projection.book())
    }

    /// Distinct acknowledged operation count, excluding the opening.
    pub fn event_count(&self) -> Result<usize> {
        self.store.journal()?;
        Ok(self.projection.event_count())
    }

    /// Publish one complete operation or recover its original receipt on an exact retry.
    ///
    /// Fencing and clean-state checks precede retries. Reusing an identity with changed operands
    /// or author refuses 231. Economic refusal/overflow leaves every durable byte and balance
    /// unchanged. Source/principal identities are retained, not authenticated by this API.
    pub fn append(&mut self, writer: Writer, author: Principal, event: &Event) -> Result<PublishedEvent> {
        self.store.journal()?;
        if writer != self.store.writer() {
            return Err(RefusalCode::WriterFenced.into());
        }
        let body = codec::encode_event(event)?;
        let digest = event_digest(&body);
        if let Some(original) = self.projection.events.get(&event.id) {
            if original.digest == digest && original.author == author {
                return Ok(original.receipt);
            }
            return Err(RefusalCode::IdReuse.into());
        }
        let (book, exposure_id) = self.projection.candidate(event, body.len())?;
        let checkpoint = self.store.append(writer, author, stream(self.segment), &body)?;
        let receipt = PublishedEvent { event_id: event.id, exposure_id, checkpoint };
        self.projection.events.insert(event.id, Applied { digest, author, receipt });
        self.projection.book = book;
        self.projection.history_bytes += body.len();
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests;
