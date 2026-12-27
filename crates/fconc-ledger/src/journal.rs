//! Canonical entry encoding, writer fencing and replay of one authority cell.
use crate::cas::{Cas, CasRef};
use crate::mmr::Frontier;
use fconc_core::blake3::{ContentHash, hash_domain};
use fconc_core::refusal::RefusalCode;
use std::collections::BTreeMap;
use std::num::{NonZeroU32, NonZeroU64};

/// Authority cell identifier with zero reserved.
pub type CellId = NonZeroU64;
/// Identity of a registered segment definition.
pub type SegmentKey = ContentHash;

/// Execution mode of an entry. This label conveys no operational permission.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum WorldKind {
    /// Simulated world.
    Sim = 0,
    /// Recorded replay.
    Replay = 1,
    /// Shadow execution.
    Shadow = 2,
    /// Real world.
    Real = 3,
}

/// Identity references supplied by the caller's authority layer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Principal {
    /// Human identity.
    Human(ContentHash),
    /// Agent with distinct model, version and desk identities.
    Agent {
        /// Model reference.
        model: ContentHash,
        /// Version reference.
        version: ContentHash,
        /// Desk reference.
        desk: ContentHash,
    },
    /// Service identity.
    Service(ContentHash),
    /// Sealer identity.
    Sealer(ContentHash),
}

/// Journal storage key within a cell.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Stream {
    /// Mode of execution.
    pub world: WorldKind,
    /// Registered segment.
    pub segment: SegmentKey,
}

/// One committed row with explicit integer widths and variant tags.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JournalEntry {
    /// One-based sequence.
    pub seq: u64,
    /// Authority cell.
    pub cell: CellId,
    /// Writer generation.
    pub epoch: NonZeroU32,
    /// Author identity.
    pub author: Principal,
    /// Segment and world.
    pub stream: Stream,
    /// Published body.
    pub body: CasRef,
    /// Digest of the preceding entry, all zero for the first.
    pub prev: ContentHash,
}

const MAGIC: &[u8; 5] = b"FCLJ\x01";
const GENESIS: ContentHash = ContentHash([0; 32]);

impl JournalEntry {
    /// Encode a whole entry as a versioned little-endian byte string.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(230);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&self.seq.to_le_bytes());
        out.extend_from_slice(&self.cell.get().to_le_bytes());
        out.extend_from_slice(&self.epoch.get().to_le_bytes());
        match self.author {
            Principal::Human(id) => { out.push(0); out.extend_from_slice(id.as_bytes()); }
            Principal::Agent { model, version, desk } => {
                out.push(1);
                for id in [model, version, desk] { out.extend_from_slice(id.as_bytes()); }
            }
            Principal::Service(id) => { out.push(2); out.extend_from_slice(id.as_bytes()); }
            Principal::Sealer(id) => { out.push(3); out.extend_from_slice(id.as_bytes()); }
        }
        out.extend_from_slice(self.stream.segment.as_bytes());
        out.push(self.stream.world as u8);
        out.extend_from_slice(self.body.root.as_bytes());
        out.extend_from_slice(&self.body.len.to_le_bytes());
        out.extend_from_slice(self.prev.as_bytes());
        out
    }

    /// Decode one whole row. Unknown versions/tags, zero cell/epoch/sequence and trailing bytes fail.
    pub fn decode(mut bytes: &[u8]) -> Result<Self, RefusalCode> {
        fn take<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N], RefusalCode> {
            let (value, rest) = bytes.split_first_chunk::<N>().ok_or(RefusalCode::DigestMismatch)?;
            *bytes = rest;
            Ok(*value)
        }
        if &take(&mut bytes)? != MAGIC {
            return Err(RefusalCode::DigestMismatch);
        }
        let seq = u64::from_le_bytes(take(&mut bytes)?);
        let cell = NonZeroU64::new(u64::from_le_bytes(take(&mut bytes)?)).ok_or(RefusalCode::DigestMismatch)?;
        let epoch = NonZeroU32::new(u32::from_le_bytes(take(&mut bytes)?)).ok_or(RefusalCode::DigestMismatch)?;
        let author = match take::<1>(&mut bytes)?[0] {
            0 => Principal::Human(ContentHash(take(&mut bytes)?)),
            1 => Principal::Agent { model: ContentHash(take(&mut bytes)?), version: ContentHash(take(&mut bytes)?), desk: ContentHash(take(&mut bytes)?) },
            2 => Principal::Service(ContentHash(take(&mut bytes)?)),
            3 => Principal::Sealer(ContentHash(take(&mut bytes)?)),
            _ => return Err(RefusalCode::DigestMismatch),
        };
        let segment = ContentHash(take(&mut bytes)?);
        let world = match take::<1>(&mut bytes)?[0] {
            0 => WorldKind::Sim, 1 => WorldKind::Replay, 2 => WorldKind::Shadow, 3 => WorldKind::Real,
            _ => return Err(RefusalCode::DigestMismatch),
        };
        let root = ContentHash(take(&mut bytes)?);
        let len = u64::from_le_bytes(take(&mut bytes)?);
        let prev = ContentHash(take(&mut bytes)?);
        if seq == 0 || !bytes.is_empty() { return Err(RefusalCode::DigestMismatch); }
        Ok(Self { seq, cell, epoch, author, stream: Stream { segment, world }, body: CasRef { root, len }, prev })
    }
}

/// Identity of a committed prefix. A separately held trusted copy can detect rollback.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Checkpoint {
    /// Cell of this prefix.
    pub cell: CellId,
    /// Number of committed entries.
    pub seq: u64,
    /// Digest of the last encoded entry.
    pub last: ContentHash,
    /// MMR root including prefix length.
    pub root: ContentHash,
}

/// Index of one cell's entries, partitioned by segment and world.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Projection(BTreeMap<Stream, Vec<(u64, CasRef)>>);

impl Projection {
    /// Ordered sequence numbers and body references.
    pub fn entries(&self, stream: Stream) -> &[(u64, CasRef)] {
        self.0.get(&stream).map_or(&[], Vec::as_slice)
    }

    fn apply(&mut self, entry: &JournalEntry) {
        self.0.entry(entry.stream).or_default().push((entry.seq, entry.body));
    }
}

/// In-process writer token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Writer {
    cell: CellId,
    epoch: NonZeroU32,
}

/// Owns committed bytes and the only mutation path for one in-memory cell.
#[derive(Debug)]
pub struct Journal {
    writer: Writer,
    cas: Cas,
    rows: Vec<Vec<u8>>,
    last: ContentHash,
    frontier: Frontier,
    projection: Projection,
}

fn entry_hash(bytes: &[u8]) -> ContentHash {
    hash_domain("org.frankenconcrete.journal.entry.v1", bytes)
}

impl Journal {
    /// Create a fresh in-memory cell in a namespace assigned by the caller.
    pub fn new(cell: CellId) -> Self {
        Self { writer: Writer { cell, epoch: NonZeroU32::MIN }, cas: Cas::default(), rows: Vec::new(),
            last: GENESIS, frontier: Frontier::default(), projection: Projection::default() }
    }
    /// Current writer token.
    pub fn writer(&self) -> Writer { self.writer }

    /// Fence every previously issued token for this cell.
    pub fn rotate_writer(&mut self) -> Result<Writer, RefusalCode> {
        self.writer.epoch = self.writer.epoch.checked_add(1).ok_or(RefusalCode::WriterFenced)?;
        Ok(self.writer)
    }

    /// Advance the chain, MMR and projection in one exclusive operation.
    pub fn append(&mut self, writer: Writer, author: Principal, stream: Stream, bytes: &[u8]) -> Result<Checkpoint, RefusalCode> {
        let entry = self.prepare(writer, author, stream, bytes)?;
        Ok(self.commit(entry))
    }

    // Preparing a body does not advance the visible journal, MMR or projection.
    pub(crate) fn prepare(&mut self, writer: Writer, author: Principal, stream: Stream, bytes: &[u8]) -> Result<JournalEntry, RefusalCode> {
        if writer != self.writer { return Err(RefusalCode::WriterFenced); }
        let seq = (self.rows.len() as u64).checked_add(1).ok_or(RefusalCode::WriterFenced)?;
        let body = self.cas.put(bytes);
        Ok(JournalEntry { seq, cell: writer.cell, epoch: writer.epoch, author, stream, body, prev: self.last })
    }

    pub(crate) fn prepared_checkpoint(&self, entry: &JournalEntry) -> Checkpoint {
        let last = entry_hash(&entry.encode());
        let mut frontier = self.frontier.clone();
        frontier.push(last);
        Checkpoint { cell: self.writer.cell, seq: entry.seq, last, root: frontier.root(entry.seq) }
    }

    pub(crate) fn commit(&mut self, entry: JournalEntry) -> Checkpoint {
        debug_assert_eq!(entry.seq, self.rows.len() as u64 + 1);
        debug_assert_eq!(entry.prev, self.last);
        let row = entry.encode();
        self.last = entry_hash(&row);
        self.frontier.push(self.last);
        self.projection.apply(&entry);
        self.rows.push(row);
        self.checkpoint()
    }

    pub(crate) fn restore(expected: Checkpoint, rows: Vec<Vec<u8>>, cas: Cas, epoch: NonZeroU32) -> Result<Self, RefusalCode> {
        let projection = replay(expected, &rows, &cas)?;
        let mut frontier = Frontier::default();
        for row in &rows {
            if JournalEntry::decode(row)?.epoch > epoch { return Err(RefusalCode::DigestMismatch); }
            frontier.push(entry_hash(row));
        }
        Ok(Self { writer: Writer { cell: expected.cell, epoch }, cas, rows, last: expected.last, frontier, projection })
    }

    /// Current committed prefix. The checkpoint carries no external witness.
    pub fn checkpoint(&self) -> Checkpoint {
        let seq = self.rows.len() as u64;
        Checkpoint { cell: self.writer.cell, seq, last: self.last, root: self.frontier.root(seq) }
    }
    /// The checkpoint that the first `seq` entries had, or nothing if there are fewer.
    pub fn prefix(&self, seq: u64) -> Option<Checkpoint> {
        let rows = self.rows.get(..usize::try_from(seq).ok()?)?;
        let (mut last, mut frontier) = (GENESIS, Frontier::default());
        for row in rows {
            last = entry_hash(row);
            frontier.push(last);
        }
        Some(Checkpoint { cell: self.writer.cell, seq, last, root: frontier.root(seq) })
    }
    /// Committed encoded rows in append order.
    pub fn rows(&self) -> &[Vec<u8>] { &self.rows }
    /// Content-addressed objects.
    pub fn cas(&self) -> &Cas { &self.cas }
    /// Writer-maintained index.
    pub fn projection(&self) -> &Projection { &self.projection }
}

/// Rebuild the index from records and imported bodies, requiring agreement with an expected prefix.
/// All validation finishes before the caller can observe a rebuilt projection.
pub fn replay<B: AsRef<[u8]>>(expected: Checkpoint, rows: &[B], cas: &Cas) -> Result<Projection, RefusalCode> {
    if rows.len() as u64 != expected.seq { return Err(RefusalCode::DigestMismatch); }
    let mut projection = Projection::default();
    let mut frontier = Frontier::default();
    let mut prev = GENESIS;
    let mut epoch = NonZeroU32::MIN;
    for (index, row) in rows.iter().enumerate() {
        let bytes = row.as_ref();
        let entry = JournalEntry::decode(bytes)?;
        if entry.cell != expected.cell || entry.seq != index as u64 + 1 || entry.prev != prev || entry.epoch < epoch {
            return Err(RefusalCode::DigestMismatch);
        }
        cas.verify(entry.body)?;
        projection.apply(&entry);
        epoch = entry.epoch;
        prev = entry_hash(bytes);
        frontier.push(prev);
    }
    if prev != expected.last || frontier.root(expected.seq) != expected.root { return Err(RefusalCode::DigestMismatch); }
    Ok(projection)
}
