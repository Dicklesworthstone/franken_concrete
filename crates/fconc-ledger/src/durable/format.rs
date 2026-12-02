//! Private, fixed-width durable head encoding. The journal/CAS encodings remain unchanged.
use super::{StoreError, corrupt};
use crate::journal::{CellId, Checkpoint};
use fconc_core::blake3::{ContentHash, hash_domain};
use std::num::NonZeroU32;

const MAGIC: &[u8; 5] = b"FCLH\x01";
pub(super) const HEAD_SIZE: usize = 129;
const CONTEXT: &str = "org.frankenconcrete.durable.head.v1";

#[derive(Clone, Copy, Debug)]
pub(super) struct Head {
    pub checkpoint: Checkpoint,
    pub journal_len: u64,
    pub epoch: NonZeroU32,
}

impl Head {
    pub fn encode(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEAD_SIZE);
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&self.checkpoint.cell.get().to_le_bytes());
        bytes.extend_from_slice(&self.checkpoint.seq.to_le_bytes());
        bytes.extend_from_slice(self.checkpoint.last.as_bytes());
        bytes.extend_from_slice(self.checkpoint.root.as_bytes());
        bytes.extend_from_slice(&self.journal_len.to_le_bytes());
        bytes.extend_from_slice(&self.epoch.get().to_le_bytes());
        let digest = hash_domain(CONTEXT, &bytes);
        bytes.extend_from_slice(digest.as_bytes());
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, StoreError> {
        if bytes.len() != HEAD_SIZE || &bytes[..5] != MAGIC
            || hash_domain(CONTEXT, &bytes[..97]).as_bytes() != &bytes[97..]
        {
            return Err(corrupt());
        }
        let u64_at = |offset| u64::from_le_bytes(bytes[offset..offset + 8].try_into().expect("fixed width"));
        let cell = CellId::new(u64_at(5)).ok_or_else(corrupt)?;
        let seq = u64_at(13);
        let last = ContentHash::from_slice(&bytes[21..53]).ok_or_else(corrupt)?;
        let root = ContentHash::from_slice(&bytes[53..85]).ok_or_else(corrupt)?;
        let journal_len = u64_at(85);
        let epoch = NonZeroU32::new(u32::from_le_bytes(bytes[93..97].try_into().expect("fixed width")))
            .ok_or_else(corrupt)?;
        // Current canonical rows are 163 or 227 bytes, plus the four-byte frame length.
        if journal_len < seq.checked_mul(167).ok_or_else(corrupt)?
            || journal_len > seq.checked_mul(231).ok_or_else(corrupt)?
        {
            return Err(corrupt());
        }
        Ok(Self { checkpoint: Checkpoint { cell, seq, last, root }, journal_len, epoch })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Journal;

    #[test]
    fn head_bytes_are_fixed_width_little_endian_and_checksummed() {
        let checkpoint = Journal::new(CellId::new(513).unwrap()).checkpoint();
        let head = Head { checkpoint, journal_len: 0, epoch: NonZeroU32::new(258).unwrap() };
        let bytes = head.encode();
        assert_eq!(bytes.len(), HEAD_SIZE);
        assert_eq!(&bytes[..21], b"FCLH\x01\x01\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0");
        assert_eq!(&bytes[93..97], &[2, 1, 0, 0]);
        assert_eq!(Head::decode(&bytes).unwrap().checkpoint, checkpoint);
        for index in 0..bytes.len() {
            let mut broken = bytes.clone();
            broken[index] ^= 1;
            assert!(Head::decode(&broken).is_err(), "byte {index}");
        }
        for length in 0..bytes.len() {
            assert!(Head::decode(&bytes[..length]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0);
        assert!(Head::decode(&trailing).is_err());
    }
}
