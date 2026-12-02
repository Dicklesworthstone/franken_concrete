//! Incremental Merkle mountain range, with peaks indexed by height.
use fconc_core::blake3::{ContentHash, DomainHasher};

#[derive(Clone, Default, Debug)]
pub(crate) struct Frontier(Vec<Option<ContentHash>>);

impl Frontier {
    pub(crate) fn push(&mut self, mut leaf: ContentHash) {
        for slot in &mut self.0 {
            match slot.take() {
                None => {
                    *slot = Some(leaf);
                    return;
                }
                Some(left) => {
                    let mut h = DomainHasher::new("org.frankenconcrete.mmr.parent.v1");
                    h.update(left.as_bytes());
                    h.update(leaf.as_bytes());
                    leaf = h.finalize();
                }
            }
        }
        self.0.push(Some(leaf));
    }

    pub(crate) fn root(&self, size: u64) -> ContentHash {
        let mut h = DomainHasher::new("org.frankenconcrete.mmr.frontier.v1");
        h.update(&size.to_le_bytes());
        // Length determines the occupied heights; iterate left-to-right in insertion order.
        for peak in self.0.iter().rev().flatten() {
            h.update(peak.as_bytes());
        }
        h.finalize()
    }
}
