//! Typed canonical identity (plan §9.3–§9.5).
//!
//! An [`IdMint`] allocates monotonically within a ledger-assigned namespace. Its state must be committed with
//! the records that use the IDs. The core cannot assign globally unique namespaces or validate a restored
//! frontier: those are the single-writer ledger's responsibilities. External identifiers are not mint inputs.
//!
//! Entity kinds cannot be mixed accidentally:
//! ```compile_fail
//! use fconc_core::ids::{IdMint, Plant, Sample, SampleId};
//! let mut mint = IdMint::new(1).unwrap();
//! let plant = mint.mint::<Plant>().unwrap();
//! let sample: SampleId = plant;
//! ```

use crate::blake3::{ContentHash, hash_bytes};
use crate::refusal::RefusalCode;
use std::fmt;
use std::marker::PhantomData;

mod sealed {
    pub trait Sealed {}
}

/// A registered entity kind. Downstream code cannot invent an unregistered kind.
pub trait IdKind: sealed::Sealed + Copy + Eq + Ord + std::hash::Hash + fmt::Debug {
    /// A stable descriptive name; not an external identifier.
    const NAME: &'static str;
}

/// A typed, 128-bit identifier: a nonzero namespace followed by a nonzero sequence, each 64 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id<K: IdKind> {
    raw: u128,
    kind: PhantomData<K>,
}

impl<K: IdKind> Id<K> {
    /// Raw canonical value for persistence. This does not erase the kind in a record schema.
    #[must_use]
    pub const fn raw(self) -> u128 {
        self.raw
    }

    /// Ledger-assigned namespace.
    #[must_use]
    pub const fn namespace(self) -> u64 {
        (self.raw >> 64) as u64
    }

    /// Sequence within that namespace; shared by all entity kinds.
    #[must_use]
    pub const fn sequence(self) -> u64 {
        self.raw as u64
    }

    /// Canonical little-endian representation for a field whose schema supplies the kind.
    #[must_use]
    pub const fn to_le_bytes(self) -> [u8; 16] {
        self.raw.to_le_bytes()
    }

    /// Reads an existing canonical record; this is not a mint or an external-ID conversion.
    ///
    /// The caller must establish the record's provenance and kind before decoding it.
    pub fn from_persisted_bytes(bytes: [u8; 16]) -> Result<Self, IdError> {
        let raw = u128::from_le_bytes(bytes);
        if raw >> 64 == 0 || raw as u64 == 0 {
            return Err(IdError::InvalidEncoding);
        }
        Ok(Self { raw, kind: PhantomData })
    }
}

impl<K: IdKind> fmt::Display for Id<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{:032x}", K::NAME, self.raw)
    }
}

/// A failed canonical-ID operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdError {
    /// Namespace zero is reserved and cannot identify a ledger cell.
    InvalidNamespace,
    /// No sequence remains. Wrapping would reuse an ID.
    Exhausted,
    /// A persisted ID has a reserved namespace or sequence.
    InvalidEncoding,
}

impl IdError {
    /// The attempted wrap is the registered ID-reuse refusal; malformed records are decoding errors.
    #[must_use]
    pub const fn refusal(self) -> Option<RefusalCode> {
        match self {
            Self::Exhausted => Some(RefusalCode::IdReuse),
            Self::InvalidNamespace | Self::InvalidEncoding => None,
        }
    }
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for IdError {}

/// The single-writer allocator state. Deliberately neither `Clone` nor `Copy`.
#[derive(Debug)]
pub struct IdMint {
    namespace: u64,
    last_issued: u64,
}

impl IdMint {
    /// Starts a namespace reserved by the ledger. Never call twice for the same reserved namespace.
    pub fn new(namespace: u64) -> Result<Self, IdError> {
        Self::resume(namespace, 0)
    }

    /// Resumes the ledger's durable high-water mark, not an arbitrary earlier checkpoint.
    ///
    /// The storage owner must fence previous writers and verify this frontier. This primitive does not claim
    /// durable or process-global uniqueness without that protocol.
    pub fn resume(namespace: u64, last_issued: u64) -> Result<Self, IdError> {
        if namespace == 0 {
            return Err(IdError::InvalidNamespace);
        }
        Ok(Self { namespace, last_issued })
    }

    /// Allocates the next ID without wrapping; an error leaves the frontier unchanged.
    pub fn mint<K: IdKind>(&mut self) -> Result<Id<K>, IdError> {
        let sequence = self.last_issued.checked_add(1).ok_or(IdError::Exhausted)?;
        self.last_issued = sequence;
        Ok(Id { raw: (u128::from(self.namespace) << 64) | u128::from(sequence), kind: PhantomData })
    }

    /// State the ledger must persist atomically with the corresponding events.
    #[must_use]
    pub const fn frontier(&self) -> (u64, u64) {
        (self.namespace, self.last_issued)
    }

    /// Transfers the mint to a terminal continuation without resetting or cloning its frontier.
    #[must_use]
    pub fn into_continuation(self) -> Self {
        self
    }
}

macro_rules! kinds {
    ($($kind:ident, $alias:ident, $name:literal;)+) => {$(
        #[doc = concat!("The `", $name, "` entity kind.")]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $kind {}
        impl sealed::Sealed for $kind {}
        impl IdKind for $kind { const NAME: &'static str = $name; }
        #[doc = concat!("Canonical ID of a `", $name, "` entity.")]
        pub type $alias = Id<$kind>;
    )+};
}

kinds! {
    Plant, PlantId, "plant";
    Facility, FacilityId, "facility";
    KilnLine, KilnLineId, "kiln-line";
    Mill, MillId, "mill";
    Silo, SiloId, "silo";
    Terminal, TerminalId, "terminal";
    Truck, TruckId, "truck";
    Driver, DriverId, "driver";
    Customer, CustomerId, "customer";
    Project, ProjectId, "project";
    Quote, QuoteId, "quote";
    Order, OrderId, "order";
    Load, LoadId, "load";
    Batch, BatchId, "batch";
    Ticket, TicketId, "ticket";
    Mix, MixId, "mix";
    Sample, SampleId, "sample";
    Specimen, SpecimenId, "specimen";
    Test, TestId, "test";
    CementLot, CementLotId, "cement-lot";
    ScmLot, ScmLotId, "scm-lot";
    Lot, LotId, "lot";
    Invoice, InvoiceId, "invoice";
    Lab, LabId, "lab";
    RuleEdition, RuleEditionId, "rule-edition";
    Source, SourceId, "source";
    Claim, ClaimId, "claim";
    Bridge, BridgeId, "bridge";
    Element, ElementId, "element";
    Event, EventId, "event";
    Protocol, ProtocolId, "protocol";
    GraphEdition, GraphEditionId, "graph-edition";
    ExternalDetermination, ExternalDeterminationId, "external-determination";
}

impl From<CementLotId> for LotId {
    fn from(id: CementLotId) -> Self {
        Self { raw: id.raw, kind: PhantomData }
    }
}

impl From<ScmLotId> for LotId {
    fn from(id: ScmLotId) -> Self {
        Self { raw: id.raw, kind: PhantomData }
    }
}

/// Content identity of the canonical mix-design body (ADR-ID-03); unrelated to tenant mix codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MixVersionId(ContentHash);

impl MixVersionId {
    /// Hashes the caller's canonical design body. Canonical schema validation belongs to the wire layer.
    #[must_use]
    pub fn from_canonical_body(bytes: &[u8]) -> Self {
        Self(hash_bytes(bytes))
    }

    /// The BLAKE3 content identity.
    #[must_use]
    pub const fn digest(self) -> ContentHash {
        self.0
    }

    /// Reads a digest from an existing canonical mix-version record.
    #[must_use]
    pub const fn from_persisted_digest(digest: ContentHash) -> Self {
        Self(digest)
    }
}

/// CAS root of one FMT-CERT-1 certificate (§12.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CertificateRef {
    /// Certificate's content-addressed root.
    pub root: ContentHash,
}

/// An externally witnessed journal frontier and its Merkle mountain range root (§12.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnchorRef {
    /// Journal sequence bounded by the anchor.
    pub frontier: u64,
    /// MMR root at that frontier; a reference does not itself prove the witness.
    pub root: ContentHash,
}
