//! FMT-CAS-1 in-memory object store. Leaves hold up to 4 MiB. Interior objects hold
//! ordered groups of up to sixteen child digests. Object tags separate leaves from interiors.
use fconc_core::blake3::{ContentHash, DomainHasher};
use fconc_core::refusal::RefusalCode;
use std::collections::{BTreeMap, BTreeSet};

/// Maximum payload of a leaf.
pub const CHUNK_SIZE: usize = 4 * 1024 * 1024;
const FANOUT: usize = 16;

/// Typed reference to a Merkle body.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CasRef {
    /// Digest of the topmost object, including its type tag.
    pub root: ContentHash,
    /// Exact unencoded body length in bytes.
    pub len: u64,
}

/// Immutable content-addressed objects. A cell's journal is the authority for reachable roots.
#[derive(Debug, Default)]
pub struct Cas {
    objects: BTreeMap<ContentHash, Vec<u8>>,
}

fn digest(tag: u8, payload: &[u8]) -> ContentHash {
    let mut h = DomainHasher::new("org.frankenconcrete.cas.object.v1");
    h.update(&[tag]);
    h.update(payload);
    h.finalize()
}

impl Cas {
    /// Visit each reachable object once, with children before their parent.
    pub(crate) fn publication_order(&self, body: CasRef) -> Result<Vec<ContentHash>, RefusalCode> {
        self.verify(body)?;
        fn visit(cas: &Cas, key: ContentHash, seen: &mut BTreeSet<ContentHash>, out: &mut Vec<ContentHash>) {
            if !seen.insert(key) { return; }
            let object = &cas.objects[&key];
            if object[0] == 1 {
                for child in object[1..].chunks_exact(32) {
                    visit(cas, ContentHash::from_slice(child).expect("verified child"), seen, out);
                }
            }
            out.push(key);
        }
        let mut out = Vec::new();
        visit(self, body.root, &mut BTreeSet::new(), &mut out);
        Ok(out)
    }

    fn store(&mut self, tag: u8, payload: &[u8]) -> ContentHash {
        let key = digest(tag, payload);
        self.objects.entry(key).or_insert_with(|| {
            let mut object = Vec::with_capacity(1 + payload.len());
            object.push(tag);
            object.extend_from_slice(payload);
            object
        });
        key
    }

    /// Publish leaves, then successive interior levels. Empty input has one empty leaf.
    pub fn put(&mut self, bytes: &[u8]) -> CasRef {
        let mut level: Vec<_> = bytes.chunks(CHUNK_SIZE).map(|part| self.store(0, part)).collect();
        if level.is_empty() {
            level.push(self.store(0, &[]));
        }
        while level.len() > 1 {
            level = level.chunks(FANOUT).map(|children| {
                let mut refs = Vec::with_capacity(children.len() * 32);
                for child in children {
                    refs.extend_from_slice(child.as_bytes());
                }
                self.store(1, &refs)
            }).collect();
        }
        CasRef { root: level[0], len: bytes.len() as u64 }
    }

    pub(crate) fn encoded(&self, key: ContentHash) -> Option<&[u8]> {
        self.objects.get(&key).map(Vec::as_slice)
    }

    /// Iterate encoded objects for transport, ordered by digest.
    pub fn objects(&self) -> impl Iterator<Item = (ContentHash, &[u8])> {
        self.objects.iter().map(|(k, v)| (*k, v.as_slice()))
    }

    /// Admit an encoded object under its claimed address. Child reachability is checked at replay.
    pub fn import(&mut self, key: ContentHash, object: &[u8]) -> Result<(), RefusalCode> {
        let (&tag, payload) = object.split_first().ok_or(RefusalCode::DigestMismatch)?;
        let valid = match tag {
            0 => payload.len() <= CHUNK_SIZE,
            1 => !payload.is_empty() && payload.len() <= FANOUT * 32 && payload.len().is_multiple_of(32),
            _ => false,
        };
        if !valid || digest(tag, payload) != key {
            return Err(RefusalCode::DigestMismatch);
        }
        self.objects.entry(key).or_insert_with(|| object.to_vec());
        Ok(())
    }

    /// Verify every reachable object and its expected shape, visiting repeated subtrees once.
    pub fn verify(&self, body: CasRef) -> Result<(), RefusalCode> {
        self.walk(body, Some(&mut BTreeSet::new()), &mut |_| {})
    }

    /// Stream verified chunks in order. A missing or invalid subtree is detected before the first callback.
    pub fn chunks(&self, body: CasRef, mut visit: impl FnMut(&[u8])) -> Result<(), RefusalCode> {
        self.verify(body)?;
        self.walk(body, None, &mut visit)
    }

    fn walk(&self, body: CasRef, seen: Option<&mut BTreeSet<(ContentHash, u128, u128)>>, visit: &mut impl FnMut(&[u8])) -> Result<(), RefusalCode> {
        let mut capacity = CHUNK_SIZE as u128;
        while capacity < u128::from(body.len) {
            capacity *= FANOUT as u128;
        }
        self.walk_node(body.root, u128::from(body.len), capacity, seen, visit)
    }

    fn walk_node(&self, key: ContentHash, len: u128, capacity: u128, mut seen: Option<&mut BTreeSet<(ContentHash, u128, u128)>>, visit: &mut impl FnMut(&[u8])) -> Result<(), RefusalCode> {
        if let Some(cache) = &mut seen && !cache.insert((key, len, capacity)) {
            return Ok(());
        }
        let object = self.objects.get(&key).ok_or(RefusalCode::DigestMismatch)?;
        let (&tag, payload) = object.split_first().ok_or(RefusalCode::DigestMismatch)?;
        // Stored bytes are immutable and content-verified at both insertion points.
        if capacity == CHUNK_SIZE as u128 {
            if tag != 0 || payload.len() as u128 != len {
                return Err(RefusalCode::DigestMismatch);
            }
            visit(payload);
        } else {
            let child_capacity = capacity / FANOUT as u128;
            if tag != 1 || payload.len() as u128 != 32 * len.div_ceil(child_capacity) {
                return Err(RefusalCode::DigestMismatch);
            }
            let mut remaining = len;
            for chunk in payload.chunks_exact(32) {
                let child = ContentHash::from_slice(chunk).ok_or(RefusalCode::DigestMismatch)?;
                let child_len = remaining.min(child_capacity);
                self.walk_node(child, child_len, child_capacity, seen.as_deref_mut(), visit)?;
                remaining -= child_len;
            }
        }
        Ok(())
    }
}
