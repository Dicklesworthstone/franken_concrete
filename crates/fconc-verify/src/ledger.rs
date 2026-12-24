//! A ledger's store, or a backup file of one, read again by code written from `crates/fconc-ledger/CONTRACT.md`.
//!
//! This module calls nothing of the code that writes them. It takes BLAKE3 from `fconc-core`, and from `fconc-ledger`
//! only the types of a checkpoint and of its cell. It reads each row from its byte layout, links the row digests, computes the MMR root
//! from perfect subtrees, checks every object under its own address, and rebuilds the index of rows by world and segment.
//! Nothing is written.

use super::VerifyError;
use fconc_core::blake3::{ContentHash, hash_domain};
use fconc_core::refusal::RefusalCode;
use fconc_ledger::journal::{CellId, Checkpoint};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, TryLockError};
use std::io::{self, BufReader, Read};
use std::path::Path;

/// A BLAKE3 digest.
pub type Hash = [u8; 32];
/// The rebuilt index: for each (world tag, segment), its rows' (sequence, body root, body length) in order.
pub type Index = BTreeMap<(u8, Hash), Vec<(u64, Hash, u64)>>;

const ENTRY: &str = "org.frankenconcrete.journal.entry.v1";
const PARENT: &str = "org.frankenconcrete.mmr.parent.v1";
const FRONTIER: &str = "org.frankenconcrete.mmr.frontier.v1";
const OBJECT: &str = "org.frankenconcrete.cas.object.v1";
const HEAD: &str = "org.frankenconcrete.durable.head.v1";
/// The most bytes of a body in one leaf object.
const LEAF: usize = 4 * 1024 * 1024;
/// The most children of an interior object.
const CHILDREN: usize = 16;
/// The bytes of the longest row, one that an agent wrote.
const ROW: usize = 227;
/// The bytes of a store's `HEAD`. The last 32 are the digest of the others.
const HEAD_BYTES: usize = 129;

fn broken(detail: impl Into<String>) -> VerifyError {
    VerifyError::refused(RefusalCode::DigestMismatch, detail)
}

fn unreadable(path: &Path, why: &io::Error) -> VerifyError {
    VerifyError::io(format!("read {}: {why}", path.display()))
}

/// A failed read of bytes that a checkpoint promises: a file that is missing or too short is a broken ledger.
fn promised(path: &Path, why: &io::Error) -> VerifyError {
    match why.kind() {
        io::ErrorKind::NotFound => broken(format!("{} is missing", path.display())),
        io::ErrorKind::UnexpectedEof => broken(format!("{} ends early", path.display())),
        _ => unreadable(path, why),
    }
}

struct Cursor<'a>(&'a [u8]);

impl Cursor<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let (head, rest) = self.0.split_first_chunk::<N>().ok_or("it ends early")?;
        self.0 = rest;
        Ok(*head)
    }
}

/// One journal row, as plain values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Position in the journal, from 1.
    pub seq: u64,
    /// The ledger's cell.
    pub cell: u64,
    /// The writer's epoch.
    pub epoch: u32,
    /// The author's kind: 0 human, 1 agent, 2 service, 3 sealer.
    pub author: u8,
    /// An agent's three references (model, version, desk), or the one of any other author.
    pub refs: Vec<Hash>,
    /// The segment.
    pub segment: Hash,
    /// The world: 0 Sim, 1 Replay, 2 Shadow, 3 Real.
    pub world: u8,
    /// The body's topmost object.
    pub root: Hash,
    /// The body's length in bytes.
    pub len: u64,
    /// The digest of the row before, zero in the first.
    pub prev: Hash,
}

impl Row {
    /// Reads one whole FCLJ version-1 row. Integers are little-endian.
    ///
    /// # Errors
    /// What is wrong with it, in words.
    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        let mut from = Cursor(bytes);
        if from.take::<5>()? != *b"FCLJ\x01" {
            return Err("it is no FCLJ version-1 row".to_owned());
        }
        let seq = u64::from_le_bytes(from.take()?);
        let cell = u64::from_le_bytes(from.take()?);
        let epoch = u32::from_le_bytes(from.take()?);
        let [author] = from.take()?;
        let references = match author {
            0 | 2 | 3 => 1,
            1 => 3,
            tag => return Err(format!("its author's tag is {tag}")),
        };
        let refs = (0..references).map(|_| from.take()).collect::<Result<Vec<Hash>, String>>()?;
        let segment = from.take()?;
        let [world] = from.take()?;
        if world > 3 {
            return Err(format!("its world's tag is {world}"));
        }
        let (root, len, prev) = (from.take()?, u64::from_le_bytes(from.take()?), from.take()?);
        if !from.0.is_empty() {
            return Err("bytes follow it".to_owned());
        }
        if cell == 0 || epoch == 0 {
            return Err("its cell or its epoch is zero".to_owned());
        }
        Ok(Self { seq, cell, epoch, author, refs, segment, world, root, len, prev })
    }
}

/// The digest that the next row carries.
#[must_use]
pub fn row_digest(row: &[u8]) -> Hash {
    hash_domain(ENTRY, row).0
}

/// The root of a perfect subtree. A parent hashes its left and then its right child.
fn perfect(leaves: &[Hash]) -> Hash {
    if let [one] = leaves {
        return *one;
    }
    let (left, right) = leaves.split_at(leaves.len() / 2);
    hash_domain(PARENT, &[perfect(left), perfect(right)].concat()).0
}

/// The MMR root over the rows' digests: their count, then the peaks from the highest (the oldest rows) to the lowest.
#[must_use]
pub fn mmr_root(leaves: &[Hash]) -> Hash {
    let mut payload = (leaves.len() as u64).to_le_bytes().to_vec();
    let mut rest = leaves;
    for height in (0..usize::BITS).rev() {
        if leaves.len() & (1 << height) != 0 {
            let (peak, lower) = rest.split_at(1 << height);
            payload.extend_from_slice(&perfect(peak));
            rest = lower;
        }
    }
    hash_domain(FRONTIER, &payload).0
}

/// The rows read so far.
struct Chain {
    cell: u64,
    epoch: u32,
    last: Hash,
    digests: Vec<Hash>,
    bodies: Vec<(Hash, u64)>,
    index: Index,
}

impl Chain {
    fn new(cell: CellId) -> Self {
        let (digests, bodies, index) = (Vec::new(), Vec::new(), Index::new());
        Self { cell: cell.get(), epoch: 1, last: [0; 32], digests, bodies, index }
    }

    fn add(&mut self, bytes: &[u8]) -> Result<(), VerifyError> {
        let seq = self.digests.len() as u64 + 1;
        let row = Row::read(bytes).map_err(|why| broken(format!("row {seq}: {why}")))?;
        if row.cell != self.cell || row.seq != seq || row.prev != self.last || row.epoch < self.epoch {
            return Err(broken(format!("row {seq} breaks the order of cell, sequence, previous digest or epoch")));
        }
        self.epoch = row.epoch;
        self.last = row_digest(bytes);
        self.digests.push(self.last);
        self.bodies.push((row.root, row.len));
        self.index.entry((row.world, row.segment)).or_default().push((seq, row.root, row.len));
        Ok(())
    }

    fn ends_at(&self, checkpoint: Checkpoint) -> Result<(), VerifyError> {
        if self.digests.len() as u64 != checkpoint.seq
            || self.last != checkpoint.last.0
            || mmr_root(&self.digests) != checkpoint.root.0
        {
            return Err(broken("the rows do not end at the checkpoint: another count, last digest or MMR root"));
        }
        Ok(())
    }
}

enum Object {
    Leaf(u128),
    Interior(Vec<Hash>),
}

/// Every object that the rows' bodies reach. Each is fetched once, when it is first met: depth first, left to right.
struct Bodies<F> {
    fetch: F,
    known: BTreeMap<Hash, Object>,
    shapes: BTreeSet<(Hash, u128, u128)>,
}

impl<F: FnMut(Hash) -> Result<Vec<u8>, VerifyError>> Bodies<F> {
    fn new(fetch: F) -> Self {
        Self { fetch, known: BTreeMap::new(), shapes: BTreeSet::new() }
    }

    fn read(&mut self, bodies: &[(Hash, u64)]) -> Result<(), VerifyError> {
        for &(root, len) in bodies {
            let mut room = LEAF as u128;
            while room < u128::from(len) {
                room *= CHILDREN as u128;
            }
            self.visit(root, u128::from(len), room)?;
        }
        Ok(())
    }

    /// The object `key` as a part of `len` bytes at the level whose parts have `room` for that many. The length alone
    /// decides the shape.
    fn visit(&mut self, key: Hash, len: u128, room: u128) -> Result<(), VerifyError> {
        if !self.shapes.insert((key, len, room)) {
            return Ok(());
        }
        if !self.known.contains_key(&key) {
            let object = self.open(key)?;
            self.known.insert(key, object);
        }
        let part = room / CHILDREN as u128;
        let children = match &self.known[&key] {
            Object::Leaf(held) if room == LEAF as u128 && *held == len => return Ok(()),
            Object::Interior(children) if room > LEAF as u128 && children.len() as u128 == len.div_ceil(part) => {
                children.clone()
            }
            _ => return Err(broken(format!("object {} has not the shape of its body", ContentHash(key)))),
        };
        let mut left = len;
        for child in children {
            let own = left.min(part);
            self.visit(child, own, part)?;
            left -= own;
        }
        Ok(())
    }

    fn open(&mut self, key: Hash) -> Result<Object, VerifyError> {
        let bytes = (self.fetch)(key)?;
        if hash_domain(OBJECT, &bytes).0 != key {
            return Err(broken(format!("object {} holds other bytes", ContentHash(key))));
        }
        match bytes.split_first() {
            Some((0, payload)) if payload.len() <= LEAF => Ok(Object::Leaf(payload.len() as u128)),
            Some((1, payload))
                if (1..=CHILDREN).contains(&(payload.len() / 32)) && payload.len().is_multiple_of(32) =>
            {
                Ok(Object::Interior(payload.as_chunks::<32>().0.to_vec()))
            }
            _ => Err(broken(format!("object {} is neither a leaf nor an interior", ContentHash(key)))),
        }
    }
}

/// What a whole ledger holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger {
    /// Where its rows end.
    pub checkpoint: Checkpoint,
    /// Its rows by world and segment.
    pub index: Index,
    /// How many objects its bodies are made of.
    pub objects: usize,
}

impl Ledger {
    /// Refuses 239 if this ledger is whole but does not end at the checkpoint that the caller kept.
    fn kept(self, expected: Option<Checkpoint>) -> Result<Self, VerifyError> {
        match expected {
            Some(expected) if expected != self.checkpoint => Err(VerifyError::refused(
                RefusalCode::RestoreFrontierMismatch,
                format!(
                    "it ends at row {} of cell {}, not at the given checkpoint",
                    self.checkpoint.seq, self.checkpoint.cell
                ),
            )),
            _ => Ok(self),
        }
    }
}

/// Rows and objects that are in memory, against the checkpoint they should end at. `object` returns the one that is
/// stored under an address.
///
/// # Errors
/// 222 (exit 8) for the first thing that is missing or wrong.
pub fn verify_rows<R: AsRef<[u8]>>(
    expected: Checkpoint,
    rows: &[R],
    mut object: impl FnMut(Hash) -> Option<Vec<u8>>,
) -> Result<Index, VerifyError> {
    let mut chain = Chain::new(expected.cell);
    for row in rows {
        chain.add(row.as_ref())?;
    }
    chain.ends_at(expected)?;
    let missing = |key| broken(format!("object {} is missing", ContentHash(key)));
    Bodies::new(|key| object(key).ok_or_else(|| missing(key))).read(&chain.bodies)?;
    Ok(chain.index)
}

/// A regular file of at most `most` bytes, which a checkpoint promises.
fn committed(path: &Path, most: usize) -> Result<Vec<u8>, VerifyError> {
    let about = fs::symlink_metadata(path).map_err(|why| promised(path, &why))?;
    if !about.is_file() || about.len() > most as u64 {
        return Err(broken(format!("{} is no file of at most {most} bytes", path.display())));
    }
    let mut bytes = Vec::new();
    let file = File::open(path).map_err(|why| promised(path, &why))?;
    file.take(most as u64).read_to_end(&mut bytes).map_err(|why| promised(path, &why))?;
    Ok(bytes)
}

/// The next frame: a little-endian u32 length, then that many bytes, at most `most`.
fn frame(path: &Path, from: &mut impl Read, most: usize) -> Result<Vec<u8>, VerifyError> {
    let mut length = [0; 4];
    from.read_exact(&mut length).map_err(|why| promised(path, &why))?;
    let length = u32::from_le_bytes(length) as usize;
    if length > most {
        return Err(broken(format!(
            "{} has a frame of {length} bytes, and at most {most} are allowed",
            path.display()
        )));
    }
    let mut bytes = vec![0; length];
    from.read_exact(&mut bytes).map_err(|why| promised(path, &why))?;
    Ok(bytes)
}

/// The cell, sequence, last digest and MMR root, as `HEAD` and a backup file both store them.
fn checkpoint(from: &mut Cursor<'_>) -> Result<Checkpoint, String> {
    let cell = CellId::new(u64::from_le_bytes(from.take()?)).ok_or("its cell is zero")?;
    let seq = u64::from_le_bytes(from.take()?);
    Ok(Checkpoint { cell, seq, last: ContentHash(from.take()?), root: ContentHash(from.take()?) })
}

/// A store's `HEAD`: the checkpoint, the journal's committed length and the writer's epoch.
fn head(bytes: &[u8]) -> Result<(Checkpoint, u64, u32), String> {
    let sum = bytes.len().checked_sub(32).ok_or("it ends early")?;
    if bytes.len() != HEAD_BYTES || hash_domain(HEAD, &bytes[..sum]).0 != bytes[sum..] {
        return Err("its checksum is not that of its bytes".to_owned());
    }
    let mut from = Cursor(&bytes[..sum]);
    if from.take::<5>()? != *b"FCLH\x01" {
        return Err("it is no FCLH version-1 head".to_owned());
    }
    Ok((checkpoint(&mut from)?, u64::from_le_bytes(from.take()?), u32::from_le_bytes(from.take()?)))
}

/// Reads a whole store: its `HEAD`, the rows up to the committed length, and every object they reach.
///
/// # Errors
/// 224 (exit 6) while a writer has the store, 222 (exit 8) for committed bytes that are missing or changed, 240 (exit 6)
/// if everything committed is whole but an interrupted append left something behind, 239 (exit 8) if the store does not
/// end at `expected`, and exit 5 for a file or folder that cannot be read.
pub fn verify_store(store: &Path, expected: Option<Checkpoint>) -> Result<Ledger, VerifyError> {
    let path = store.join("writer.lock");
    // Shared, and held until the end: no writer can start in between.
    let lock = File::open(&path).map_err(|why| unreadable(&path, &why))?;
    lock.try_lock_shared().map_err(|why| match why {
        TryLockError::WouldBlock => {
            VerifyError::refused(RefusalCode::WriterFenced, format!("a writer has {}", store.display()))
        }
        TryLockError::Error(why) => unreadable(&path, &why),
    })?;
    let path = store.join("HEAD");
    let (checkpoint, committed_bytes, epoch) =
        head(&committed(&path, HEAD_BYTES)?).map_err(|why| broken(format!("{}: {why}", path.display())))?;

    let path = store.join("journal");
    let file = File::open(&path).map_err(|why| promised(&path, &why))?;
    let journal_bytes = file.metadata().map_err(|why| unreadable(&path, &why))?.len();
    if journal_bytes < committed_bytes {
        return Err(broken(format!("{} is shorter than HEAD says", path.display())));
    }
    let mut from = BufReader::new(file).take(committed_bytes);
    let mut chain = Chain::new(checkpoint.cell);
    for _ in 0..checkpoint.seq {
        chain.add(&frame(&path, &mut from, ROW)?)?;
    }
    if from.limit() != 0 {
        return Err(broken(format!("{} has committed bytes after its last row", path.display())));
    }
    chain.ends_at(checkpoint)?;
    if epoch < chain.epoch {
        return Err(broken("the writer's epoch in HEAD is older than the last row's"));
    }

    let objects = store.join("objects");
    let mut bodies = Bodies::new(|key| committed(&objects.join(ContentHash(key).to_hex()), LEAF + 1));
    bodies.read(&chain.bodies)?;

    // Everything committed is whole. What else is there, an interrupted append left.
    let reached: BTreeSet<String> = bodies.known.keys().map(|key| ContentHash(*key).to_hex()).collect();
    let mut left = Vec::new();
    for folder in ["staging", "objects"] {
        let path = store.join(folder);
        for entry in fs::read_dir(&path).map_err(|why| unreadable(&path, &why))? {
            let name = entry.map_err(|why| unreadable(&path, &why))?.file_name().to_string_lossy().into_owned();
            if folder == "staging" || !reached.contains(&name) {
                left.push(format!("{folder}/{name}"));
            }
        }
    }
    let path = store.join("HEAD.next");
    if path.try_exists().map_err(|why| unreadable(&path, &why))? {
        left.push("HEAD.next".to_owned());
    }
    if journal_bytes > committed_bytes {
        left.push(format!("{} bytes at the end of journal", journal_bytes - committed_bytes));
    }
    if let Some(first) = left.iter().min() {
        return Err(VerifyError::refused(
            RefusalCode::InterruptedPublishUnrecovered,
            format!("an append was interrupted; it left {} things, such as {first}", left.len()),
        ));
    }
    Ledger { checkpoint, index: chain.index, objects: reached.len() }.kept(expected)
}

/// Reads a whole backup file: the checkpoint in its header, that many rows, and each object where a row first needs it.
///
/// # Errors
/// 222 (exit 8) for a file that is damaged, cut short or continued, or whose name is not the one its checkpoint gives,
/// since a restore would not find it; 239 (exit 8) if it does not end at `expected`; exit 5 if it cannot be read.
pub fn verify_backup(path: &Path, expected: Option<Checkpoint>) -> Result<Ledger, VerifyError> {
    let mut from = BufReader::new(File::open(path).map_err(|why| unreadable(path, &why))?);
    let mut header = [0; 85];
    from.read_exact(&mut header).map_err(|why| promised(path, &why))?;
    let mut fields = Cursor(&header);
    if fields.take::<5>() != Ok(*b"FCLA\x01") {
        return Err(broken(format!("{} is no FCLA version-1 file", path.display())));
    }
    let checkpoint = checkpoint(&mut fields).map_err(|why| broken(format!("{}: {why}", path.display())))?;
    let name = format!("{}-{}-{}-{}.fcla", checkpoint.cell, checkpoint.seq, checkpoint.last, checkpoint.root);
    if path.file_name().is_none_or(|given| given != name.as_str()) {
        return Err(broken(format!("{} should be named {name}; a restore looks for that", path.display())));
    }
    let mut chain = Chain::new(checkpoint.cell);
    for _ in 0..checkpoint.seq {
        chain.add(&frame(path, &mut from, ROW)?)?;
    }
    chain.ends_at(checkpoint)?;
    let mut bodies = Bodies::new(|_| frame(path, &mut from, LEAF + 1));
    bodies.read(&chain.bodies)?;
    let objects = bodies.known.len();
    if from.read(&mut [0]).map_err(|why| unreadable(path, &why))? != 0 {
        return Err(broken(format!("{} goes on after its last object", path.display())));
    }
    Ledger { checkpoint, index: chain.index, objects }.kept(expected)
}
