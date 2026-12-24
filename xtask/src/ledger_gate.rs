//! GATE-LEDGER-01, M0 leg in part (plan P2.md:1823; GPR A13; IR-23): the journal, CAS and MMR that hold every
//! tape and Sim record, rebuilt by a verifier that xtask writes from `crates/fconc-ledger/CONTRACT.md`.
//!
//! The plan's M0 leg: a dropped and rebuilt projection matches, a planted hash-chain break exits 8, and 100
//! registered certificates replay byte-identically on both ISAs, with `fconc-verify`'s in-memory rebuild as the
//! projection rebuild. This gate checks the first two against `fconc_ledger`:
//!
//! - xtask's verifier. It decodes each row from the contract's byte layout (FCLJ v1), chains the entry digests,
//!   computes the MMR root from perfect subtrees (the module folds an incremental frontier), reads every body back
//!   from the exported CAS objects with the contract's tree shape, and builds its own (world, segment) index. It
//!   shares only BLAKE3's derive-key function with the module.
//! - Seeded journals: random cells, principals of all four kinds, the four worlds, three segments, empty, repeated
//!   and 4 MiB-boundary bodies, and writer rotations. After every append the module's checkpoint must equal the
//!   verifier's. Each row must re-encode to its own bytes and be 163 or 227 bytes long. The projection rebuilt from
//!   an export/import (`journal::replay` on a fresh CAS), the durable store (create, append, reopen,
//!   `durable::verify`, `restore_verify`), and the archive (`archive::publish`, `restore`) must each equal the live
//!   one, and the durable store's checkpoints the in-memory journal's.
//! - Planted breaks, each refused 222 (exit 8) by the module and refused by the verifier: a flipped bit, a dropped
//!   row, swapped rows, a trailing byte, a stale checkpoint, another cell's checkpoint, a missing object, and four
//!   forgeries whose digest chain and checkpoint are recomputed (a lower epoch, a sequence gap, a row from another
//!   cell, a broken previous-digest link). A tampered object refuses 222 at import; a fenced writer token refuses
//!   224 (exit 6) before anything is stored; a rolled-back durable checkpoint refuses 239 (exit 8); a flipped bit in
//!   a durable row, a durable object or an archive file refuses 222 (exit 8).
//! - The conserved Sim projection (`conservation::persistence`): GATE-CONS-01's seeded commits are appended to a
//!   durable conserved journal and applied to a live ledger, which must accept and refuse alike. After each reopen,
//!   the rebuilt ledger must equal the live one. Every record must decode to itself and re-encode to its own bytes.
//!   Five planted stores (an opaque row, two openings, a transition first, a Replay-world row, another segment) and
//!   two planted records (a trailing byte, version 2) each refuse 222.
//!
//! The 100 registered certificates are `check-certificates`' part (`cert_gate`). Not built: the second ISA (this gate
//! runs on one machine), `fconc-verify` itself (the verifier here is xtask's), and the M1 fsqlite projection.

use std::collections::BTreeMap;
use std::fs;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fconc_core::blake3::{ContentHash, hash_domain};
use fconc_core::refusal::RefusalCode;
use fconc_ledger::archive::{self, ArchiveError};
use fconc_ledger::cas::{CHUNK_SIZE, Cas, CasRef};
use fconc_ledger::conservation::persistence::{self, ConservedJournal, Opening, Record};
use fconc_ledger::conservation::{Chemistry, ConservedLedger};
use fconc_ledger::durable::{self, DurableJournal, StoreError};
use fconc_ledger::journal::{self, Checkpoint, Journal, JournalEntry, Principal, Projection, Stream, WorldKind};

use super::cons_gate::{self, Key};
use super::units_gate::Rng;
use super::{CheckRun, violation};

const CHECKPOINT: (&str, &str, i32) = ("GATE-LEDGER-01", "CheckpointDiffersFromVerifier", 8);
const BODY: (&str, &str, i32) = ("GATE-LEDGER-01", "BodyDiffersFromVerifier", 8);
const PROJECTION: (&str, &str, i32) = ("GATE-LEDGER-01", "ProjectionDiffersFromVerifier", 8);
const CANONICAL: (&str, &str, i32) = ("GATE-LEDGER-01", "RowNotCanonical", 8);
const REFUSED: (&str, &str, i32) = ("GATE-LEDGER-01", "ValidStoreRefused", 8);
const ACCEPTED: (&str, &str, i32) = ("GATE-LEDGER-01", "PlantedBreakAccepted", 8);
const CODE: (&str, &str, i32) = ("GATE-LEDGER-01", "WrongRefusalCode", 8);
const VERIFIER: (&str, &str, i32) = ("GATE-LEDGER-01", "VerifierAcceptedPlant", 8);
const STORAGE: (&str, &str, i32) = ("GATE-LEDGER-01", "StorageRebuildDiffers", 8);
const CONSERVED: (&str, &str, i32) = ("GATE-LEDGER-01", "ConservedRebuildDiffers", 8);
const KNOWN: (&str, &str, i32) = ("GATE-LEDGER-01", "KnownAnswerMismatch", 8);
// Refusals compared by number, with their exits.
const DIGEST_MISMATCH: (u16, u8) = (222, 8);
const WRITER_FENCED: (u16, u8) = (224, 6);
const FRONTIER_MISMATCH: (u16, u8) = (239, 8);

/// The pass rule's seeded journals.
pub const JOURNALS: u32 = 2_000;
/// The fixed seed, so a rerun writes the same record.
pub const SEED: u64 = 0x1ED6_E001_5EED_0001;
/// The code whose behaviour this gate checks, and the contract its verifier is written from.
pub const SOURCES: [&str; 11] = [
    "crates/fconc-ledger/CONTRACT.md",
    "crates/fconc-ledger/src/journal.rs",
    "crates/fconc-ledger/src/cas.rs",
    "crates/fconc-ledger/src/mmr.rs",
    "crates/fconc-ledger/src/archive.rs",
    "crates/fconc-ledger/src/durable/mod.rs",
    "crates/fconc-ledger/src/durable/format.rs",
    "crates/fconc-ledger/src/durable/recovery.rs",
    "crates/fconc-ledger/src/conservation/persistence.rs",
    "crates/fconc-ledger/src/conservation/persistence/encode.rs",
    "crates/fconc-ledger/src/conservation/persistence/decode.rs",
];

/// Each journal with this index modulus also goes through the durable store and the archive.
const STORED_EVERY: u32 = 100;
/// Seeded commits per conserved journal, reopened after every `REOPEN_EVERY`.
const CONSERVED_COMMITS: u64 = 150;
const REOPEN_EVERY: u64 = 50;

/// The in-memory replay under test.
pub type ReplayFn = dyn Fn(Checkpoint, &[Vec<u8>], &Cas) -> Result<Projection, RefusalCode>;

// ---------------------------------------------------------------------------------------------------------------
// xtask's verifier: CONTRACT.md's layout, written without the module's code.

const ENTRY: &str = "org.frankenconcrete.journal.entry.v1";
const PARENT: &str = "org.frankenconcrete.mmr.parent.v1";
const FRONTIER: &str = "org.frankenconcrete.mmr.frontier.v1";
const OBJECT: &str = "org.frankenconcrete.cas.object.v1";
const FANOUT: usize = 16;

pub(crate) type H = [u8; 32];
/// Forged rows and the checkpoint xtask computes over them.
type Forged = (Vec<Vec<u8>>, Checkpoint);
/// One row a planted conserved store is built from.
type StoredRow<'a> = (Stream, &'a [u8]);
pub(crate) type Objects = BTreeMap<H, Vec<u8>>;
/// The verifier's index: (world tag, segment) to (sequence, body root, body length) in order.
pub(crate) type Index = BTreeMap<(u8, H), Vec<(u64, H, u64)>>;

/// One journal row as CONTRACT.md lays it out.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    seq: u64,
    cell: u64,
    epoch: u32,
    author: u8,
    refs: Vec<H>,
    segment: H,
    world: u8,
    root: H,
    len: u64,
    prev: H,
}

/// A checkpoint as plain values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cp {
    cell: u64,
    seq: u64,
    last: H,
    root: H,
}

pub(crate) fn cp(c: Checkpoint) -> Cp {
    Cp { cell: c.cell.get(), seq: c.seq, last: c.last.0, root: c.root.0 }
}

fn checkpoint(c: Cp) -> Option<Checkpoint> {
    Some(Checkpoint {
        cell: NonZeroU64::new(c.cell)?,
        seq: c.seq,
        last: ContentHash(c.last),
        root: ContentHash(c.root),
    })
}

struct Cursor<'a>(&'a [u8]);

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.0.len() < n {
            return Err("the row ends early".to_owned());
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    fn arr<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let mut a = [0; N];
        a.copy_from_slice(self.take(N)?);
        Ok(a)
    }
}

/// FCLJ v1: magic and version, sequence, cell, epoch, author tag and references, segment, world tag, body root,
/// body length and previous digest; integers little-endian; the whole row consumed.
fn parse(bytes: &[u8]) -> Result<Row, String> {
    let mut c = Cursor(bytes);
    if c.take(5)? != b"FCLJ\x01" {
        return Err("not an FCLJ version-1 row".to_owned());
    }
    let seq = u64::from_le_bytes(c.arr()?);
    let cell = u64::from_le_bytes(c.arr()?);
    let epoch = u32::from_le_bytes(c.arr()?);
    let author = c.arr::<1>()?[0];
    let n = match author {
        0 | 2 | 3 => 1,
        1 => 3,
        tag => return Err(format!("author tag {tag}")),
    };
    let refs = (0..n).map(|_| c.arr()).collect::<Result<Vec<H>, String>>()?;
    let segment = c.arr()?;
    let world = c.arr::<1>()?[0];
    if world > 3 {
        return Err(format!("world tag {world}"));
    }
    let root = c.arr()?;
    let len = u64::from_le_bytes(c.arr()?);
    let prev = c.arr()?;
    if !c.0.is_empty() {
        return Err("bytes after the row".to_owned());
    }
    if cell == 0 || epoch == 0 {
        return Err("a zero cell or epoch".to_owned());
    }
    Ok(Row { seq, cell, epoch, author, refs, segment, world, root, len, prev })
}

fn encode(r: &Row) -> Vec<u8> {
    let mut out = b"FCLJ\x01".to_vec();
    out.extend_from_slice(&r.seq.to_le_bytes());
    out.extend_from_slice(&r.cell.to_le_bytes());
    out.extend_from_slice(&r.epoch.to_le_bytes());
    out.push(r.author);
    for id in &r.refs {
        out.extend_from_slice(id);
    }
    out.extend_from_slice(&r.segment);
    out.push(r.world);
    out.extend_from_slice(&r.root);
    out.extend_from_slice(&r.len.to_le_bytes());
    out.extend_from_slice(&r.prev);
    out
}

fn digest(row: &[u8]) -> H {
    hash_domain(ENTRY, row).0
}

/// The root of a perfect subtree: parents hash the left then the right digest.
fn perfect(leaves: &[H]) -> H {
    if let [one] = leaves {
        return *one;
    }
    let (l, r) = leaves.split_at(leaves.len() / 2);
    let mut both = [0_u8; 64];
    both[..32].copy_from_slice(&perfect(l));
    both[32..].copy_from_slice(&perfect(r));
    hash_domain(PARENT, &both).0
}

/// The frontier: the entry count, then the peaks from the highest (leftmost leaves) to the lowest.
fn mmr_root(leaves: &[H]) -> H {
    let n = leaves.len() as u64;
    let mut payload = n.to_le_bytes().to_vec();
    let mut start = 0;
    for height in (0..64).rev() {
        if n & (1 << height) != 0 {
            let size = 1_usize << height;
            payload.extend_from_slice(&perfect(&leaves[start..start + size]));
            start += size;
        }
    }
    hash_domain(FRONTIER, &payload).0
}

fn object_key(object: &[u8]) -> H {
    hash_domain(OBJECT, object).0
}

fn leaf_key(payload: &[u8]) -> H {
    let mut object = Vec::with_capacity(payload.len() + 1);
    object.push(0);
    object.extend_from_slice(payload);
    object_key(&object)
}

/// Leaves of 4 MiB (the last shorter, empty content one empty leaf), then levels of up to 16 children grouped
/// from the left until one root remains.
fn body_root(bytes: &[u8]) -> H {
    let mut level: Vec<H> =
        if bytes.is_empty() { vec![leaf_key(&[])] } else { bytes.chunks(CHUNK_SIZE).map(leaf_key).collect() };
    while level.len() > 1 {
        level = level
            .chunks(FANOUT)
            .map(|group| {
                let mut object = vec![1];
                for key in group {
                    object.extend_from_slice(key);
                }
                object_key(&object)
            })
            .collect();
    }
    level[0]
}

/// Each exported object, checked against its address once.
pub(crate) fn objects(cas: &Cas) -> Result<Objects, String> {
    let mut out = Objects::new();
    for (key, object) in cas.objects() {
        if object_key(object) != key.0 {
            return Err(format!("object {key} is not stored under its own address"));
        }
        out.insert(key.0, object.to_vec());
    }
    Ok(out)
}

/// A body's bytes, read with the exact tree shape its claimed length determines.
fn read_body(objects: &Objects, root: H, len: u64) -> Result<Vec<u8>, String> {
    let chunk = CHUNK_SIZE as u128;
    let mut capacity = chunk;
    while capacity < u128::from(len) {
        capacity *= FANOUT as u128;
    }
    let mut out = Vec::new();
    node(objects, root, u128::from(len), capacity, &mut out)?;
    Ok(out)
}

fn node(objects: &Objects, key: H, len: u128, capacity: u128, out: &mut Vec<u8>) -> Result<(), String> {
    let object = objects.get(&key).ok_or("a reachable object is missing")?;
    let (&tag, payload) = object.split_first().ok_or("an empty object")?;
    if capacity == CHUNK_SIZE as u128 {
        if tag != 0 || payload.len() as u128 != len {
            return Err("a leaf has the wrong tag or length".to_owned());
        }
        out.extend_from_slice(payload);
        return Ok(());
    }
    let child = capacity / FANOUT as u128;
    if tag != 1 || payload.len() as u128 != 32 * len.div_ceil(child) {
        return Err("an interior has the wrong tag or child count".to_owned());
    }
    for (i, key) in payload.chunks_exact(32).enumerate() {
        let start = i as u128 * child;
        let mut k = [0; 32];
        k.copy_from_slice(key);
        node(objects, k, child.min(len - start), child, out)?;
    }
    Ok(())
}

/// xtask's replay: every row parsed, chained, in its cell and sequence, with non-decreasing epochs and a readable
/// body; then the last digest and the MMR root against the expected checkpoint.
pub(crate) fn verify(expected: Cp, rows: &[Vec<u8>], objects: &Objects) -> Result<Index, String> {
    if rows.len() as u64 != expected.seq {
        return Err(format!("{} rows for a checkpoint of {}", rows.len(), expected.seq));
    }
    let (mut index, mut leaves, mut prev, mut epoch) = (Index::new(), Vec::new(), [0; 32], 1);
    for (i, bytes) in rows.iter().enumerate() {
        let r = parse(bytes).map_err(|e| format!("row {}: {e}", i + 1))?;
        if r.cell != expected.cell || r.seq != i as u64 + 1 || r.prev != prev || r.epoch < epoch {
            return Err(format!("row {} breaks the cell, sequence, previous digest or epoch order", i + 1));
        }
        read_body(objects, r.root, r.len).map_err(|e| format!("row {}: {e}", i + 1))?;
        epoch = r.epoch;
        prev = digest(bytes);
        leaves.push(prev);
        index.entry((r.world, r.segment)).or_default().push((r.seq, r.root, r.len));
    }
    if prev != expected.last || mmr_root(&leaves) != expected.root {
        return Err("the last digest or the MMR root differs from the checkpoint".to_owned());
    }
    Ok(index)
}

/// The checkpoint xtask computes over `rows`, for `cell`.
pub(crate) fn own_checkpoint(cell: u64, rows: &[Vec<u8>]) -> Cp {
    let leaves: Vec<H> = rows.iter().map(|r| digest(r)).collect();
    Cp { cell, seq: rows.len() as u64, last: leaves.last().copied().unwrap_or([0; 32]), root: mmr_root(&leaves) }
}

/// The planted negative: a replay that checks the rows against a checkpoint it derives from those same rows (cell
/// from the first row), instead of the independently held one it is given.
pub fn self_trusting_replay(given: Checkpoint, rows: &[Vec<u8>], cas: &Cas) -> Result<Projection, RefusalCode> {
    let cell = rows.first().and_then(|r| parse(r).ok()).map_or(given.cell.get(), |r| r.cell);
    let own = checkpoint(own_checkpoint(cell, rows)).unwrap_or(given);
    journal::replay(own, rows, cas)
}

fn world(tag: u8) -> WorldKind {
    match tag {
        0 => WorldKind::Sim,
        1 => WorldKind::Replay,
        2 => WorldKind::Shadow,
        _ => WorldKind::Real,
    }
}

/// The module's projection, read through `entries`, equals the verifier's index and holds every row.
fn same_index(index: &Index, p: &Projection, rows: usize) -> bool {
    let mut n = 0;
    for ((w, segment), want) in index {
        let got: Vec<(u64, H, u64)> = p
            .entries(Stream { world: world(*w), segment: ContentHash(*segment) })
            .iter()
            .map(|(seq, r)| (*seq, r.root.0, r.len))
            .collect();
        if got != *want {
            return false;
        }
        n += want.len();
    }
    n == rows
}

// ---------------------------------------------------------------------------------------------------------------
// A busy writer lock.

/// Busy-lock retries taken so far in this process (each 5 ms), for the printed account.
pub(crate) static BUSY_RETRIES: AtomicU64 = AtomicU64::new(0);

/// `f`, retried while it reports a busy writer lock (224), for up to one second. A test binary forks processes from
/// other threads, and a forked child shares the lock's file description until it execs, so a lock this run just
/// released can look held for a few milliseconds. Only a lock held for longer than a second counts.
pub(crate) fn settled<T, E>(mut f: impl FnMut() -> Result<T, E>, busy: impl Fn(&E) -> bool) -> Result<T, E> {
    for _ in 0..200 {
        match f() {
            Err(e) if busy(&e) => {
                BUSY_RETRIES.fetch_add(1, Ordering::Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            other => return other,
        }
    }
    f()
}

/// A durable store's refusal 224: its writer lock is held.
pub(crate) fn store_busy(e: &StoreError) -> bool {
    e.refusal().map(RefusalCode::number) == Some(WRITER_FENCED.0)
}

fn persist_busy(e: &persistence::Error) -> bool {
    e.refusal().map(RefusalCode::number) == Some(WRITER_FENCED.0)
}

// ---------------------------------------------------------------------------------------------------------------
// Scratch storage for the durable and archive legs.

/// A directory this run creates under the system temp directory and removes when dropped.
pub(crate) struct Scratch(pub(crate) PathBuf);

impl Scratch {
    pub(crate) fn new() -> Result<Self, String> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("fconc-gate-ledger-{}-{n}", std::process::id()));
        fs::create_dir(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target).map_err(|e| format!("{}: {e}", target.display()))?;
        }
    }
    Ok(())
}

pub(crate) fn flip(path: &Path, at: usize, bit: u8) -> Result<(), String> {
    let mut bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let i = at % bytes.len().max(1);
    if let Some(b) = bytes.get_mut(i) {
        *b ^= 1 << (bit % 8);
    }
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

// ---------------------------------------------------------------------------------------------------------------
// The fuzz.

#[derive(Default)]
struct Tally {
    journals: u32,
    rows: u64,
    bytes: u64,
    objects: u64,
    max_rows: usize,
    rotations: u32,
    fenced: u32,
    big: u32,
    plants: BTreeMap<&'static str, [u32; 2]>,
    stores: u32,
    archives: u32,
    disk: BTreeMap<&'static str, [u32; 2]>,
    conserved: [u64; 4],
    accepted_per_journal: Vec<u64>,
    conserved_plants: [u32; 2],
    problems: Vec<((&'static str, &'static str, i32), String)>,
    counts: BTreeMap<&'static str, u32>,
}

impl Tally {
    fn problem(&mut self, kind: (&'static str, &'static str, i32), detail: String) {
        let n = self.counts.entry(kind.1).or_default();
        *n += 1;
        if *n <= 5 {
            self.problems.push((kind, detail));
        }
    }

    fn n(&self, kind: (&str, &str, i32)) -> u32 {
        self.counts.get(kind.1).copied().unwrap_or(0)
    }

    /// One refusal outcome against its expected (code, exit). Returns whether it was refused as expected.
    fn expect(&mut self, what: &str, got: Option<(u16, u8)>, want: (u16, u8)) -> bool {
        match got {
            None => {
                self.problem(ACCEPTED, format!("{what} was accepted"));
                false
            }
            Some(g) if g != want => {
                self.problem(CODE, format!("{what} refused {} (exit {}), not {} (exit {})", g.0, g.1, want.0, want.1));
                false
            }
            Some(_) => true,
        }
    }

    /// One planted in-memory replay: the module must refuse 222 (exit 8), and xtask's verifier must refuse.
    fn plant(
        &mut self,
        c: &Ctx<'_>,
        what: &'static str,
        expected: Checkpoint,
        rows: &[Vec<u8>],
        cas: &Cas,
        objects: &Objects,
    ) {
        let got = (c.replay)(expected, rows, cas).err().map(|code| (code.number(), code.exit()));
        let ok = self.expect(&format!("journal {}: {what}", c.j), got, DIGEST_MISMATCH);
        self.plants.entry(what).or_default()[usize::from(ok)] += 1;
        if verify(cp(expected), rows, objects).is_ok() {
            self.problem(VERIFIER, format!("journal {}: xtask's verifier accepted {what}", c.j));
        }
    }
}

fn store_code(e: &StoreError) -> Option<(u16, u8)> {
    Some((e.refusal().map_or(0, RefusalCode::number), e.exit()))
}

fn h(rng: &mut Rng) -> ContentHash {
    let mut b = [0_u8; 32];
    for part in b.chunks_exact_mut(8) {
        part.copy_from_slice(&rng.next_u64().to_le_bytes());
    }
    ContentHash(b)
}

pub(crate) fn bytes(rng: &mut Rng, n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n + 8);
    while out.len() < n {
        out.extend_from_slice(&rng.next_u64().to_le_bytes());
    }
    out.truncate(n);
    out
}

fn principal(rng: &mut Rng) -> Principal {
    match rng.range(0, 3) {
        0 => Principal::Human(h(rng)),
        1 => Principal::Agent { model: h(rng), version: h(rng), desk: h(rng) },
        2 => Principal::Service(h(rng)),
        _ => Principal::Sealer(h(rng)),
    }
}

enum Step {
    Append(Principal, Stream, Vec<u8>),
    Rotate,
}

/// One built journal, the steps that built it and its checkpoint after each append.
struct Built {
    cell: NonZeroU64,
    journal: Journal,
    steps: Vec<Step>,
    cps: Vec<Checkpoint>,
    bodies: Vec<Vec<u8>>,
}

struct Ctx<'a> {
    replay: &'a ReplayFn,
    j: u32,
}

fn build(rng: &mut Rng, c: &Ctx<'_>, t: &mut Tally) -> Built {
    let cell = NonZeroU64::new(rng.range(1, 1 << 40) as u64).unwrap_or(NonZeroU64::MIN);
    let mut journal = Journal::new(cell);
    let segments = [h(rng), h(rng), h(rng)];
    let (mut steps, mut cps, mut bodies, mut leaves) = (Vec::new(), Vec::new(), Vec::<Vec<u8>>::new(), Vec::new());
    let mut writer = journal.writer();
    for i in 0..rng.range(0, 32) {
        if rng.range(0, 11) == 0 {
            let stale = writer;
            match journal.rotate_writer() {
                Ok(w) => writer = w,
                Err(code) => t.problem(REFUSED, format!("journal {}: rotation refused {}", c.j, code.number())),
            }
            steps.push(Step::Rotate);
            t.rotations += 1;
            let (before, objects) = (journal.checkpoint(), journal.cas().objects().count());
            let stream = Stream { world: WorldKind::Sim, segment: segments[0] };
            let got = journal.append(stale, principal(rng), stream, b"stale").err().map(|e| (e.number(), e.exit()));
            t.expect(&format!("journal {}: an append with a fenced writer token", c.j), got, WRITER_FENCED);
            if journal.checkpoint() != before || journal.cas().objects().count() != objects {
                t.problem(ACCEPTED, format!("journal {}: a fenced append stored an object or moved the head", c.j));
            }
            t.fenced += 1;
        }
        let author = principal(rng);
        let stream = Stream { world: world(rng.range(0, 3) as u8), segment: segments[rng.range(0, 2) as usize] };
        let body = match (c.j, i) {
            (1, 0) => vec![1; CHUNK_SIZE],
            (2, 0) => vec![2; CHUNK_SIZE + 1],
            (3, 0) => vec![3; 2 * CHUNK_SIZE + 17],
            _ => match rng.range(0, 19) {
                0 => vec![],
                1 if !bodies.is_empty() => bodies[rng.range(0, bodies.len() as i128 - 1) as usize].clone(),
                _ => {
                    let n = rng.range(1, 300) as usize;
                    bytes(rng, n)
                }
            },
        };
        if body.len() >= CHUNK_SIZE {
            t.big += 1;
        }
        match journal.append(writer, author, stream, &body) {
            Ok(got) => {
                leaves.push(digest(journal.rows().last().map_or(&[][..], Vec::as_slice)));
                let mine = Cp {
                    cell: cell.get(),
                    seq: leaves.len() as u64,
                    last: leaves.last().copied().unwrap_or([0; 32]),
                    root: mmr_root(&leaves),
                };
                if cp(got) != mine {
                    t.problem(CHECKPOINT, format!("journal {}: the checkpoint after append {i} differs", c.j));
                }
                cps.push(got);
                bodies.push(body.clone());
                steps.push(Step::Append(author, stream, body));
            }
            Err(code) => t.problem(REFUSED, format!("journal {}: append {i} refused {}", c.j, code.number())),
        }
    }
    Built { cell, journal, steps, cps, bodies }
}

/// One seeded journal: built, rebuilt, planted, and (every `STORED_EVERY`) stored.
fn journal_case(rng: &mut Rng, c: &Ctx<'_>, t: &mut Tally, dir: &Path) {
    let b = build(rng, c, t);
    let rows = b.journal.rows().to_vec();
    t.journals += 1;
    t.rows += rows.len() as u64;
    t.bytes += b.bodies.iter().map(|x| x.len() as u64).sum::<u64>();
    t.max_rows = t.max_rows.max(rows.len());
    let objects = match objects(b.journal.cas()) {
        Ok(o) => o,
        Err(e) => return t.problem(BODY, format!("journal {}: {e}", c.j)),
    };
    t.objects += objects.len() as u64;
    let expected = own_checkpoint(b.cell.get(), &rows);
    if cp(b.journal.checkpoint()) != expected {
        t.problem(CHECKPOINT, format!("journal {}: the final checkpoint differs from xtask's", c.j));
    }
    match verify(expected, &rows, &objects) {
        Ok(index) if !same_index(&index, b.journal.projection(), rows.len()) => {
            t.problem(PROJECTION, format!("journal {}: the module's index differs from xtask's", c.j));
        }
        Ok(_) => {}
        Err(e) => t.problem(CHECKPOINT, format!("journal {}: xtask's verifier refused the module's journal: {e}", c.j)),
    }
    for (k, row) in rows.iter().enumerate() {
        if JournalEntry::decode(row).map(|e| e.encode()).as_ref() != Ok(row) {
            t.problem(CANONICAL, format!("journal {}: row {} does not decode and re-encode to itself", c.j, k + 1));
        }
        let Ok(r) = parse(row) else { continue };
        if encode(&r) != *row {
            t.problem(KNOWN, format!("journal {}: xtask's encoder does not reproduce row {}", c.j, k + 1));
        }
        if !matches!((row.len(), r.author), (163, 0 | 2 | 3) | (227, 1)) {
            t.problem(KNOWN, format!("journal {}: row {} is {} bytes (CONTRACT: 163 or 227)", c.j, k + 1, row.len()));
        }
        let body = &b.bodies[k];
        let read = read_body(&objects, r.root, r.len);
        if r.root != body_root(body) || r.len != body.len() as u64 || read.as_ref() != Ok(body) {
            t.problem(BODY, format!("journal {}: row {}'s body differs from xtask's tree", c.j, k + 1));
        }
    }
    // Dropped and rebuilt: export every object, import into a fresh store, replay against the checkpoint.
    let mut fresh = Cas::default();
    for (key, object) in b.journal.cas().objects() {
        if let Err(code) = fresh.import(key, object) {
            t.problem(REFUSED, format!("journal {}: an exported object refused {} at import", c.j, code.number()));
        }
    }
    match (c.replay)(b.journal.checkpoint(), &rows, &fresh) {
        Ok(p) if p != *b.journal.projection() => {
            t.problem(STORAGE, format!("journal {}: the rebuilt projection differs from the live one", c.j));
        }
        Ok(_) => {}
        Err(code) => t.problem(REFUSED, format!("journal {}: the exported journal refused {}", c.j, code.number())),
    }
    for (k, body) in b.bodies.iter().enumerate() {
        let Ok(e) = JournalEntry::decode(&rows[k]) else { continue };
        let mut streamed = Vec::new();
        if fresh.chunks(e.body, |part| streamed.extend_from_slice(part)).is_err() || streamed != *body {
            t.problem(BODY, format!("journal {}: row {}'s streamed chunks differ from its body", c.j, k + 1));
        }
    }
    if rows.len() >= 2 {
        plants(rng, c, t, &b, &rows, &fresh, &objects);
    }
    if c.j.is_multiple_of(STORED_EVERY) {
        if let Err(e) = durable_leg(rng, c, t, dir, &b) {
            t.problem(REFUSED, format!("journal {}: durable store: {e}", c.j));
        }
        if let Err(e) = archive_leg(rng, c, t, dir, &b) {
            t.problem(REFUSED, format!("journal {}: archive: {e}", c.j));
        }
    }
}

/// Re-link every row's previous digest (except at `keep`) and return the rows with xtask's checkpoint over them.
fn rechain(mut parsed: Vec<Row>, cell: u64, keep: Option<usize>) -> (Vec<Vec<u8>>, Cp) {
    let mut prev = [0; 32];
    let mut out = Vec::new();
    for (i, r) in parsed.iter_mut().enumerate() {
        if keep != Some(i) {
            r.prev = prev;
        }
        let bytes = encode(r);
        prev = digest(&bytes);
        out.push(bytes);
    }
    let c = own_checkpoint(cell, &out);
    (out, c)
}

fn plants(rng: &mut Rng, c: &Ctx<'_>, t: &mut Tally, b: &Built, rows: &[Vec<u8>], cas: &Cas, objects: &Objects) {
    let n = rows.len();
    let truth = b.journal.checkpoint();
    let k = rng.range(0, n as i128 - 2) as usize;
    let mut r = rows.to_vec();
    let at = rng.range(0, r[k].len() as i128 - 1) as usize;
    r[k][at] ^= 1 << rng.range(0, 7);
    t.plant(c, "a flipped bit in a row", truth, &r, cas, objects);
    let mut r = rows.to_vec();
    r.remove(k);
    t.plant(c, "a dropped row", truth, &r, cas, objects);
    let mut r = rows.to_vec();
    r.swap(k, k + 1);
    t.plant(c, "two adjacent rows swapped", truth, &r, cas, objects);
    let mut r = rows.to_vec();
    r[k].push(0);
    t.plant(c, "a trailing byte on a row", truth, &r, cas, objects);
    t.plant(c, "a stale checkpoint", b.cps[k], rows, cas, objects);
    if let Some(other) = b.cell.checked_add(1) {
        t.plant(c, "another cell's checkpoint", Checkpoint { cell: other, ..truth }, rows, cas, objects);
    }
    let keys: Vec<H> = objects.keys().copied().collect();
    let gone = keys[rng.range(0, keys.len() as i128 - 1) as usize];
    let mut less = Cas::default();
    for (key, object) in objects.iter().filter(|(key, _)| **key != gone) {
        let _ = less.import(ContentHash(*key), object);
    }
    let mut fewer = objects.clone();
    fewer.remove(&gone);
    t.plant(c, "a missing body object", truth, rows, &less, &fewer);
    // Forgeries: the digest chain and the checkpoint recomputed, so only the replay's own rules can refuse them.
    let Ok(parsed) = rows.iter().map(|r| parse(r)).collect::<Result<Vec<Row>, String>>() else { return };
    let cell = b.cell.get();
    let forge = |edit: &dyn Fn(&mut Vec<Row>), keep: Option<usize>| {
        let mut p = parsed.clone();
        edit(&mut p);
        let (r, own) = rechain(p, cell, keep);
        checkpoint(own).map(|own| (r, own))
    };
    let forged: [(&'static str, Option<Forged>); 4] = [
        (
            "a forged row with a lower epoch",
            forge(&|p| p[k].epoch = p[k + 1].epoch.saturating_add(1).max(p[k].epoch), None),
        ),
        ("a forged sequence gap", forge(&|p| p[k].seq = k as u64 + 2, None)),
        ("a forged row from another cell", forge(&|p| p[k].cell = p[k].cell.wrapping_add(1).max(1), None)),
        ("a forged break in the previous-digest links", forge(&|p| p[k + 1].prev = [0xA5; 32], Some(k + 1))),
    ];
    for (what, f) in forged {
        match f {
            Some((r, own)) => t.plant(c, what, own, &r, cas, objects),
            None => t.problem(KNOWN, format!("journal {}: xtask could not forge {what}", c.j)),
        }
    }
    // A tampered object offered under its old address.
    let (key, object) = (keys[rng.range(0, keys.len() as i128 - 1) as usize], &objects[&keys[0]]);
    let mut bad = objects.get(&key).unwrap_or(object).clone();
    let i = rng.range(0, bad.len() as i128 - 1) as usize;
    bad[i] ^= 1 << rng.range(0, 7);
    let got = Cas::default().import(ContentHash(key), &bad).err().map(|e| (e.number(), e.exit()));
    let ok = t.expect(&format!("journal {}: a tampered object at import", c.j), got, DIGEST_MISMATCH);
    t.plants.entry("a tampered object at import").or_default()[usize::from(ok)] += 1;
}

fn store_err(what: &'static str) -> impl Fn(StoreError) -> String {
    move |e| format!("{what}: {e}")
}

fn archive_err(what: &'static str) -> impl Fn(ArchiveError) -> String {
    move |e| format!("{what}: {e}")
}

/// The same appends through the durable store: equal checkpoints, a clean verify and reopen, a rolled-back checkpoint
/// refused 239, and a flipped bit in a copied row or object refused 222.
fn durable_leg(rng: &mut Rng, c: &Ctx<'_>, t: &mut Tally, dir: &Path, b: &Built) -> Result<(), String> {
    let path = dir.join(format!("cell-{}", c.j));
    let mut d = DurableJournal::create(&path, b.cell).map_err(store_err("create"))?;
    let mut at = 0;
    for step in &b.steps {
        match step {
            Step::Rotate => {
                drop(d);
                d = settled(|| DurableJournal::open(&path), store_busy).map_err(store_err("reopen"))?;
            }
            Step::Append(author, stream, body) => {
                let got = d.append(d.writer(), *author, *stream, body).map_err(store_err("append"))?;
                if b.cps.get(at) != Some(&got) {
                    t.problem(STORAGE, format!("journal {}: the durable checkpoint after append {at} differs", c.j));
                }
                at += 1;
            }
        }
    }
    let last = d.checkpoint().map_err(store_err("checkpoint"))?;
    drop(d);
    t.stores += 1;
    let verified = settled(|| durable::verify(&path), store_busy).map_err(store_err("verify"))?;
    settled(|| durable::restore_verify(&path, last), store_busy).map_err(store_err("restore_verify"))?;
    if verified != last || last != b.journal.checkpoint() {
        t.problem(STORAGE, format!("journal {}: the durable store's checkpoint differs from the journal's", c.j));
    }
    if b.cps.len() > 1 {
        let got = settled(|| durable::restore_verify(&path, b.cps[0]), store_busy).err().as_ref().and_then(store_code);
        let ok = t.expect(&format!("journal {}: a rolled-back durable checkpoint", c.j), got, FRONTIER_MISMATCH);
        t.disk.entry("a rolled-back durable checkpoint").or_default()[usize::from(ok)] += 1;
    }
    let d = settled(|| DurableJournal::open(&path), store_busy).map_err(store_err("reopen"))?;
    let live = d.journal().map_err(store_err("journal"))?;
    if live.rows() != b.journal.rows() || live.projection() != b.journal.projection() || live.checkpoint() != last {
        t.problem(STORAGE, format!("journal {}: the reopened store's rows or projection differ", c.j));
    }
    drop(d);
    if b.journal.rows().is_empty() {
        return Ok(());
    }
    // A flipped bit inside one framed row of a copy (frames are a 4-byte length then the row).
    let copy = dir.join(format!("cell-{}-row", c.j));
    copy_tree(&path, &copy)?;
    let rows = b.journal.rows();
    let k = rng.range(0, rows.len() as i128 - 1) as usize;
    let offset: usize = rows[..k].iter().map(|r| 4 + r.len()).sum::<usize>() + 4;
    flip(&copy.join("journal"), offset + rng.range(0, rows[k].len() as i128 - 1) as usize, rng.range(0, 7) as u8)?;
    let got = settled(|| durable::verify(&copy), store_busy).err().as_ref().and_then(store_code);
    let ok = t.expect(&format!("journal {}: a flipped bit in a durable row", c.j), got, DIGEST_MISMATCH);
    t.disk.entry("a flipped bit in a durable row").or_default()[usize::from(ok)] += 1;
    // A flipped bit in one stored object of another copy.
    let copy = dir.join(format!("cell-{}-object", c.j));
    copy_tree(&path, &copy)?;
    let keys: Vec<ContentHash> = b.journal.cas().objects().map(|(k, _)| k).collect();
    let key = keys[rng.range(0, keys.len() as i128 - 1) as usize];
    flip(&copy.join("objects").join(key.to_hex()), rng.range(0, 1 << 20) as usize, rng.range(0, 7) as u8)?;
    let got = settled(|| durable::verify(&copy), store_busy).err().as_ref().and_then(store_code);
    let ok = t.expect(&format!("journal {}: a flipped bit in a durable object", c.j), got, DIGEST_MISMATCH);
    t.disk.entry("a flipped bit in a durable object").or_default()[usize::from(ok)] += 1;
    Ok(())
}

/// Publish and restore through the archive; a flipped bit in a copy of the archive file refuses 222.
fn archive_leg(rng: &mut Rng, c: &Ctx<'_>, t: &mut Tally, dir: &Path, b: &Built) -> Result<(), String> {
    let place = dir.join(format!("archive-{}", c.j));
    fs::create_dir(&place).map_err(|err| err.to_string())?;
    let published = archive::publish(&place, &b.journal).map_err(archive_err("publish"))?;
    let again = archive::publish(&place, &b.journal).map_err(archive_err("publish again"))?;
    let restored = archive::restore(&place, published).map_err(archive_err("restore"))?;
    t.archives += 1;
    if published != b.journal.checkpoint()
        || again != published
        || restored.rows != b.journal.rows()
        || restored.projection != *b.journal.projection()
        || !restored.cas.objects().eq(b.journal.cas().objects())
    {
        t.problem(STORAGE, format!("journal {}: the restored archive differs from the journal", c.j));
    }
    let name = archive::file_name(published);
    let mut bytes = fs::read(place.join(&name)).map_err(|err| err.to_string())?;
    let i = rng.range(0, bytes.len() as i128 - 1) as usize;
    bytes[i] ^= 1 << rng.range(0, 7);
    let tampered = dir.join(format!("archive-{}-flipped", c.j));
    fs::create_dir(&tampered).map_err(|err| err.to_string())?;
    fs::write(tampered.join(&name), bytes).map_err(|err| err.to_string())?;
    let got = match archive::restore(&tampered, published) {
        Ok(_) => None,
        Err(ArchiveError::Integrity(code)) => Some((code.number(), code.exit())),
        Err(ArchiveError::Io(err)) => {
            t.problem(CODE, format!("journal {}: a flipped archive bit gave an I/O error, not 222: {err}", c.j));
            return Ok(());
        }
    };
    let ok = t.expect(&format!("journal {}: a flipped bit in an archive file", c.j), got, DIGEST_MISMATCH);
    t.disk.entry("a flipped bit in an archive file").or_default()[usize::from(ok)] += 1;
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// The conserved Sim projection.

fn persist_code(e: &persistence::Error) -> Option<(u16, u8)> {
    Some((e.refusal().map_or(0, RefusalCode::number), e.exit()))
}

/// GATE-CONS-01's seeded commits through a durable conserved journal and a live ledger, reopened and rebuilt.
fn conserved_leg(rng: &mut Rng, t: &mut Tally, k: u64, dir: &Path) -> Result<(), String> {
    let (species, reactions) = cons_gate::registry();
    let chem = Chemistry::new(species.clone(), reactions.clone()).map_err(|e| e.to_string())?;
    let (stocks, mut inv) = cons_gate::opening(rng)?;
    let mut live = ConservedLedger::new(chem, stocks.clone()).map_err(|e| e.to_string())?;
    let (segment, author) = (h(rng), Principal::Service(h(rng)));
    let cell = NonZeroU64::new(k + 1).unwrap_or(NonZeroU64::MIN);
    let path = dir.join(format!("conserved-{k}"));
    let opening = Opening { species, reactions, inventory: stocks };
    let mut store = ConservedJournal::create(&path, cell, segment, author, opening).map_err(|e| e.to_string())?;
    t.conserved[0] += 1;
    let mut accepted = 0;
    for n in 0..CONSERVED_COMMITS {
        if n > 0 && n % REOPEN_EVERY == 0 {
            drop(store);
            store = reopened(t, k, &path, segment, &live)?;
        }
        let (tr, closing) = cons_gate::seeded(rng, &inv, k * 1_000 + n)?;
        let record = Record::Transition(tr.clone());
        let round = record.encode().and_then(|b| Ok((Record::decode(&b)?, b)));
        if !matches!(&round, Ok((back, b)) if *back == record && back.encode().as_ref().ok() == Some(b)) {
            t.problem(CONSERVED, format!("conserved journal {k}: commit {n}'s record does not round-trip"));
        }
        let before = store.checkpoint().map_err(|e| e.to_string())?;
        let mut candidate = live.clone();
        let want = candidate.apply(&tr);
        match (want, store.append(store.writer(), author, &tr)) {
            (Ok(audit), Ok(published)) => {
                if published.audit != audit {
                    t.problem(
                        CONSERVED,
                        format!("conserved journal {k}: commit {n}'s audit differs from the live one"),
                    );
                }
                live = candidate;
                for &(key, v) in &closing {
                    let key: Key = key;
                    if v == 0 {
                        inv.remove(&key)
                    } else {
                        inv.insert(key, v)
                    };
                }
                // The generator draws the next commit against `inv`, so it must track the live ledger exactly.
                if cons_gate::nonzero(&live.inventory()).as_ref() != Some(&inv) {
                    t.problem(CONSERVED, format!("conserved journal {k}: xtask's inventory drifted after commit {n}"));
                }
                t.conserved[1] += 1;
                accepted += 1;
            }
            (Err(w), Err(g)) => {
                if g.refusal().map(RefusalCode::number) != Some(w.code.number()) {
                    t.problem(
                        CODE,
                        format!("conserved journal {k}: commit {n} refused {g}, the live ledger {}", w.code.number()),
                    );
                }
                if store.checkpoint().map_err(|e| e.to_string())? != before {
                    t.problem(CONSERVED, format!("conserved journal {k}: refused commit {n} moved the checkpoint"));
                }
                t.conserved[2] += 1;
            }
            (Ok(_), Err(g)) => {
                t.problem(CONSERVED, format!("conserved journal {k}: commit {n} refused {g}, live accepts"))
            }
            (Err(w), Ok(_)) => {
                t.problem(
                    CONSERVED,
                    format!("conserved journal {k}: commit {n} accepted, live refuses {}", w.code.number()),
                );
                return Ok(());
            }
        }
    }
    drop(store);
    t.accepted_per_journal.push(accepted);
    reopened(t, k, &path, segment, &live).map(drop)
}

/// The store rebuilt twice from its bytes (the bare durable journal, then the conserved adapter) against `live`.
fn reopened(
    t: &mut Tally,
    k: u64,
    path: &Path,
    segment: ContentHash,
    live: &ConservedLedger,
) -> Result<ConservedJournal, String> {
    let d = settled(|| DurableJournal::open(path), store_busy).map_err(|e| e.to_string())?;
    let rebuilt = persistence::rebuild(d.journal().map_err(|e| e.to_string())?, segment).map_err(|e| e.to_string())?;
    drop(d);
    let store = settled(|| ConservedJournal::open(path, segment), persist_busy).map_err(|e| e.to_string())?;
    if rebuilt != *live || store.inventory().map_err(|e| e.to_string())? != live.inventory() {
        t.problem(CONSERVED, format!("conserved journal {k}: the rebuilt ledger differs from the live one"));
    }
    t.conserved[3] += 1;
    Ok(store)
}

/// Five planted conserved stores and two planted records, each refused 222 (exit 8).
fn conserved_plants(rng: &mut Rng, t: &mut Tally, dir: &Path) -> Result<(), String> {
    let (species, reactions) = cons_gate::registry();
    let (stocks, _) = cons_gate::opening(rng)?;
    let opening =
        Record::Opening(Opening { species, reactions, inventory: stocks }).encode().map_err(|e| e.to_string())?;
    let (tr, _) = cons_gate::seeded(rng, &BTreeMap::new(), 999_999)?;
    let transition = Record::Transition(tr).encode().map_err(|e| e.to_string())?;
    let (segment, other, author) = (h(rng), h(rng), Principal::Service(h(rng)));
    let sim = Stream { world: WorldKind::Sim, segment };
    let replay = Stream { world: WorldKind::Replay, segment };
    let cases: [(&str, Vec<StoredRow<'_>>, ContentHash); 5] = [
        ("an opaque row after the opening", vec![(sim, &opening), (sim, b"not a conserved record")], segment),
        ("a second opening", vec![(sim, &opening), (sim, &opening)], segment),
        ("a transition before any opening", vec![(sim, &transition)], segment),
        ("a Replay-world row in the stream", vec![(sim, &opening), (replay, &transition)], segment),
        ("the store opened for another segment", vec![(sim, &opening)], other),
    ];
    for (i, (what, rows, open_as)) in cases.into_iter().enumerate() {
        let path = dir.join(format!("conserved-plant-{i}"));
        let mut d = DurableJournal::create(&path, NonZeroU64::MIN).map_err(|e| e.to_string())?;
        for (stream, body) in rows {
            d.append(d.writer(), author, stream, body).map_err(|e| e.to_string())?;
        }
        drop(d);
        let got =
            settled(|| ConservedJournal::open(&path, open_as), persist_busy).err().as_ref().and_then(persist_code);
        let ok = t.expect(&format!("conserved plant: {what}"), got, DIGEST_MISMATCH);
        t.conserved_plants[usize::from(ok)] += 1;
    }
    let mut long = transition.clone();
    long.push(0);
    let mut v2 = transition;
    v2[7] = 2;
    for (what, b) in [("a record with a trailing byte", long), ("a version-2 record", v2)] {
        let got = Record::decode(&b).err().as_ref().and_then(persist_code);
        let ok = t.expect(&format!("conserved plant: {what}"), got, DIGEST_MISMATCH);
        t.conserved_plants[usize::from(ok)] += 1;
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// Known answers from CONTRACT.md.

fn known(t: &mut Tally, lines: &mut Vec<String>) {
    let cell = NonZeroU64::MIN;
    let empty = cp(Journal::new(cell).checkpoint());
    let want = Cp { cell: 1, seq: 0, last: [0; 32], root: hash_domain(FRONTIER, &0_u64.to_le_bytes()).0 };
    if empty != want {
        t.problem(KNOWN, "an empty journal's checkpoint is not (seq 0, zero digest, frontier of count 0)".to_owned());
    }
    lines.push(
        "an empty journal checkpoints seq 0, an all-zero last digest and the frontier hash of count 0".to_owned(),
    );
    let body = Cas::default().put(&[]);
    if body != (CasRef { root: ContentHash(leaf_key(&[])), len: 0 }) {
        t.problem(KNOWN, "empty content is not one empty leaf".to_owned());
    }
    lines.push("empty content is one empty leaf, the object 0x00 under org.frankenconcrete.cas.object.v1".to_owned());
}

// ---------------------------------------------------------------------------------------------------------------
// The check.

/// GATE-LEDGER-01's M0 leg in part, on `journals` seeded journals.
#[must_use]
pub fn check_ledger(seed: u64, journals: u32) -> CheckRun {
    check_ledger_with(seed, journals, &|c, rows, cas| journal::replay(c, rows, cas))
}

/// [`check_ledger`] with the in-memory replay made through `replay`.
#[must_use]
pub fn check_ledger_with(seed: u64, journals: u32, replay: &ReplayFn) -> CheckRun {
    let mut run = CheckRun::default();
    let scratch = match Scratch::new() {
        Ok(s) => s,
        Err(e) => {
            run.violations.push(violation(REFUSED, format!("no scratch directory: {e}")));
            return run;
        }
    };
    let mut t = Tally::default();
    let mut lines = Vec::new();
    known(&mut t, &mut lines);
    run.steps.push(("fuzz".to_owned(), format!("{journals} seeded journals against xtask's verifier")));
    let mut rng = Rng(seed);
    for j in 0..journals {
        journal_case(&mut rng, &Ctx { replay, j }, &mut t, &scratch.0);
    }
    run.steps.push(("conserved".to_owned(), "GATE-CONS-01's commits through a durable conserved journal".to_owned()));
    let mut draws = Rng(seed.rotate_left(32));
    for k in 0..u64::from((journals / 500).max(1)) {
        if let Err(e) = conserved_leg(&mut draws, &mut t, k, &scratch.0) {
            t.problem(REFUSED, format!("conserved journal {k}: {e}"));
        }
    }
    if let Err(e) = conserved_plants(&mut draws, &mut t, &scratch.0) {
        t.problem(REFUSED, format!("conserved plants: {e}"));
    }
    let summary = |m: &BTreeMap<&str, [u32; 2]>| {
        m.iter().map(|(what, [miss, hit])| format!("{what} {hit}/{}", hit + miss)).collect::<Vec<_>>().join("; ")
    };
    run.arith.push((
        "fuzz".to_owned(),
        format!(
            "{} journals, seed {seed:#018x}: {} rows (at most {} in one), {} body bytes in {} objects, {} bodies of \
             4 MiB or more, {} writer rotations: checkpoints differing from xtask's verifier {}, bodies {}, indexes \
             {}, rows not canonical {}, valid journals or stores refused {}; pass rule: all 0",
            t.journals,
            t.rows,
            t.max_rows,
            t.bytes,
            t.objects,
            t.big,
            t.rotations,
            t.n(CHECKPOINT),
            t.n(BODY),
            t.n(PROJECTION),
            t.n(CANONICAL),
            t.n(REFUSED)
        ),
    ));
    run.arith.push((
        "planted".to_owned(),
        format!(
            "planted breaks refused 222 (exit 8) by the module, of planted: {}; fenced writer appends refused 224 \
             (exit 6) before any object is stored: {}; accepted {}, wrong code {}, accepted by xtask's verifier {}; \
             pass rule: all 0",
            summary(&t.plants),
            t.fenced,
            t.n(ACCEPTED),
            t.n(CODE),
            t.n(VERIFIER)
        ),
    ));
    run.arith.push((
        "storage".to_owned(),
        format!(
            "every {STORED_EVERY}th journal stored: {} durable stores with checkpoints equal to the in-memory \
             journal's after every append, a clean verify, restore_verify and reopen; {} archives published twice \
             and restored; rebuilds differing from the live journal {}; on disk: {}; pass rule: 0 differing, every \
             plant refused",
            t.stores,
            t.archives,
            t.n(STORAGE),
            summary(&t.disk)
        ),
    ));
    run.arith.push((
        "conserved".to_owned(),
        format!(
            "{} conserved journals, {} GATE-CONS-01 commits ({} accepted, by journal {:?}, and {} refused by both the \
             store and the live ledger), {} reopens rebuilt twice: rebuilt ledgers, audits, records or xtask's tracked \
             inventory differing {}; planted stores and records refused 222 (exit 8): {}/{}; pass rule: 0 differing, \
             7/7",
            t.conserved[0],
            t.conserved[1] + t.conserved[2],
            t.conserved[1],
            t.accepted_per_journal,
            t.conserved[2],
            t.conserved[3],
            t.n(CONSERVED),
            t.conserved_plants[1],
            t.conserved_plants[0] + t.conserved_plants[1]
        ),
    ));
    run.arith.push(("known".to_owned(), format!("{}; mismatches {}; pass rule: 0", lines.join("; "), t.n(KNOWN))));
    for (kind, detail) in t.problems {
        run.violations.push(violation(kind, detail));
    }
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_verifier_reproduces_contract_shapes() {
        let leaves: Vec<H> = (0..7_u8).map(|i| [i; 32]).collect();
        // 7 = 4 + 2 + 1: three peaks, highest first.
        let mut payload = 7_u64.to_le_bytes().to_vec();
        for peak in [perfect(&leaves[..4]), perfect(&leaves[4..6]), leaves[6]] {
            payload.extend_from_slice(&peak);
        }
        assert_eq!(mmr_root(&leaves), hash_domain(FRONTIER, &payload).0);
        let mut j = Journal::new(NonZeroU64::MIN);
        let s = Stream { world: WorldKind::Sim, segment: ContentHash([9; 32]) };
        for i in 0..7_u8 {
            j.append(j.writer(), Principal::Service(ContentHash([i; 32])), s, &[i]).unwrap();
        }
        assert_eq!(cp(j.checkpoint()), own_checkpoint(1, j.rows()));
        let o = objects(j.cas()).unwrap();
        assert!(verify(own_checkpoint(1, j.rows()), j.rows(), &o).is_ok());
        assert_eq!(body_root(&[5; 3]), Cas::default().put(&[5; 3]).root.0);
    }
}
