//! Anchors: the state of a cell with the time at which an outside authority signed it (plan §12.2, ADR-LEDGER-05).
//!
//! Whoever holds a store can write all of it again, with other entries and with digests that fit. An anchor makes that
//! visible. It is one line of text with the four parts of a checkpoint; a timestamp authority signs its digest and the
//! time ([`crate::witness`]). Later, [`held`] asks the store for the checkpoint of its first `seq` entries and compares
//! all four parts. Entries that came after the anchor don't matter.

use crate::durable::{StoreError, verified_snapshot};
use crate::journal::{CellId, Checkpoint};
use crate::witness::{self, Stamp, Verifier};
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use std::path::Path;

const SCHEMA: &str = "ledger-anchor/1";
const DAY: i64 = 86_400_000_000;
/// The registered cadence (ADR-LEDGER-05): a ledger's state is to be signed at least once in this many days, so an
/// older anchor is stale unless the caller names another number. The forecast tape grows once a month.
pub const CADENCE_DAYS: u32 = 31;

/// Why a text is no anchor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnchorError {
    /// It is not JSON, or has a key twice (175).
    Json(String),
    /// It is JSON and not the line that this module writes for a checkpoint with entries.
    Form,
}

/// A checkpoint as the line that is signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anchor {
    /// The state of the cell.
    pub checkpoint: Checkpoint,
    /// The line, without a newline.
    pub text: String,
    /// SHA-256 of the line.
    id: [u8; 32],
}

impl Anchor {
    /// The anchor of a checkpoint.
    #[must_use]
    pub fn of(checkpoint: Checkpoint) -> Self {
        let text = Json::obj(vec![
            ("cell", Json::str(&checkpoint.cell.to_string())),
            ("last", Json::str(&checkpoint.last.to_hex())),
            ("root", Json::str(&checkpoint.root.to_hex())),
            ("schema", Json::str(SCHEMA)),
            ("seq", Json::str(&checkpoint.seq.to_string())),
        ])
        .encode();
        let id = sha256(text.as_bytes());
        Self { checkpoint, text, id }
    }

    /// Reads such a line. It must be the very text that [`Anchor::of`] writes, since the signature is over its bytes;
    /// one newline at the end is left out.
    ///
    /// # Errors
    /// Why it is no anchor.
    pub fn read(text: &str) -> Result<Self, AnchorError> {
        let line = text.strip_suffix('\n').unwrap_or(text);
        let value = Json::parse(line).map_err(|error| AnchorError::Json(error.to_string()))?;
        let part = |key: &str| match value.get(key) {
            Some(Json::Str(part)) => Ok(part.as_str()),
            _ => Err(AnchorError::Form),
        };
        let hash = |key: &str| ContentHash::from_hex(part(key)?).ok_or(AnchorError::Form);
        let checkpoint = Checkpoint {
            cell: part("cell")?.parse::<CellId>().map_err(|_| AnchorError::Form)?,
            seq: part("seq")?.parse().map_err(|_| AnchorError::Form)?,
            last: hash("last")?,
            root: hash("root")?,
        };
        if checkpoint.seq == 0 {
            // Every ledger begins with no entries, so this would hold for all.
            return Err(AnchorError::Form);
        }
        let anchor = Self::of(checkpoint);
        // This also finds another schema, a further key, another order, spaces and leading zeros.
        if anchor.text == line { Ok(anchor) } else { Err(AnchorError::Form) }
    }

    /// The digest that the authority signs, in hexadecimal digits.
    #[must_use]
    pub fn digest(&self) -> String {
        ContentHash(self.id).to_hex()
    }

    /// The number that goes with the request and comes back in the answer. It follows from the digest, so nobody has to
    /// keep it, and an answer to an older request for the same state shows that the state existed even then.
    fn nonce(&self) -> u64 {
        let seed = sha256(&[b"fconc ledger anchor\0", &self.id[..]].concat());
        seed[..8].iter().fold(0, |sum, byte| (sum << 8) | u64::from(*byte)) >> 1
    }

    /// The RFC 3161 request, as DER. It holds the digest and nothing else about the ledger.
    #[must_use]
    pub fn request(&self) -> Vec<u8> {
        witness::request(&self.id, self.nonce())
    }

    /// The time in the authority's answer to [`Anchor::request`].
    ///
    /// # Errors
    /// Why the answer shows nothing about this anchor.
    pub fn signed(&self, answer: &[u8], verifier: &mut Verifier) -> Result<Stamp, String> {
        verifier.check(&witness::token(answer)?, &self.id, self.nonce())
    }
}

/// The present state of the store, if its first entries are those of the anchor.
///
/// # Errors
/// 239 if the store is another cell, has fewer entries, or has others in their place; or why the store cannot be read.
pub fn held(store: &Path, anchor: &Anchor) -> Result<Checkpoint, StoreError> {
    let journal = verified_snapshot(store)?;
    // The cell is part of the checkpoint.
    if journal.prefix(anchor.checkpoint.seq) != Some(anchor.checkpoint) {
        return Err(RefusalCode::RestoreFrontierMismatch.into());
    }
    Ok(journal.checkpoint())
}

/// Whole days between the authority's time and `now`, both in microseconds since 1970.
///
/// # Errors
/// 225 if that is more than `most` days; a part of a day counts.
pub fn age(stamp: &Stamp, now: i64, most: Option<u32>) -> Result<i64, RefusalCode> {
    let old = now.saturating_sub(stamp.made);
    if most.is_some_and(|most| i128::from(old) > i128::from(most) * i128::from(DAY)) {
        return Err(RefusalCode::AnchorStale);
    }
    Ok(old.div_euclid(DAY))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::{Journal, Principal, Stream, WorldKind};
    use fconc_core::blake3::hash_bytes;

    fn journal(bodies: &[&[u8]]) -> Journal {
        let mut journal = Journal::new(CellId::MIN);
        let author = Principal::Service(hash_bytes(b"example-dispatcher"));
        let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"toy-plant") };
        for body in bodies {
            journal.append(journal.writer(), author, stream, body).unwrap();
        }
        journal
    }

    #[test]
    fn a_prefix_has_the_checkpoint_that_the_journal_had_then() {
        let bodies: Vec<Vec<u8>> = (0..20_u8).map(|n| vec![n; usize::from(n)]).collect();
        let bodies: Vec<&[u8]> = bodies.iter().map(Vec::as_slice).collect();
        let whole = journal(&bodies);
        for seq in 0..=bodies.len() {
            assert_eq!(whole.prefix(seq as u64), Some(journal(&bodies[..seq]).checkpoint()), "{seq}");
        }
        assert_eq!(whole.prefix(21), None);
        assert_eq!(whole.prefix(u64::MAX), None);
    }

    #[test]
    fn an_anchor_reads_only_the_line_that_it_writes() {
        let anchor = Anchor::of(journal(&[b"loaded", b"delivered"]).checkpoint());
        assert_eq!(Anchor::read(&anchor.text).as_ref(), Ok(&anchor));
        assert_eq!(Anchor::read(&format!("{}\n", anchor.text)).as_ref(), Ok(&anchor));
        for changed in [
            format!("{}\n\n", anchor.text),
            format!(" {}", anchor.text),
            anchor.text.replace(r#""seq":"2""#, r#""seq":"02""#),
            anchor.text.replace(r#""seq":"2""#, r#""seq":2"#),
            anchor.text.replace(r#""seq":"2""#, r#""seq":"0""#),
            anchor.text.replace(r#""seq":"2""#, r#""seq":"-2""#),
            Anchor::of(journal(&[]).checkpoint()).text,
            anchor.text.replace(r#""cell":"1""#, r#""cell":"0""#),
            anchor.text.replace("ledger-anchor/1", "ledger-anchor/2"),
            anchor.text.replace(r#""seq":"2""#, r#""seq":"2","by":"me""#),
            anchor.text.to_uppercase(),
            "[]".to_owned(),
        ] {
            assert_ne!(changed, anchor.text);
            assert_eq!(Anchor::read(&changed), Err(AnchorError::Form), "{changed}");
        }
        for broken in [String::new(), "{".to_owned(), anchor.text.replace(r#""seq":"#, r#""seq":"1","seq":"#)] {
            assert!(matches!(Anchor::read(&broken), Err(AnchorError::Json(_))), "{broken}");
        }
    }

    #[test]
    fn every_state_has_its_own_request() {
        let stories: [&[&[u8]]; 3] = [&[b"loaded"], &[b"loaded", b"delivered"], &[b"loaded", b"returned"]];
        let anchors = stories.map(|bodies| Anchor::of(journal(bodies).checkpoint()));
        for (at, one) in anchors.iter().enumerate() {
            for other in &anchors[at + 1..] {
                assert!(one.digest() != other.digest() && one.nonce() != other.nonce());
                assert_ne!(one.request(), other.request());
            }
        }
    }

    #[test]
    fn an_anchor_is_stale_after_the_days_that_are_allowed() {
        let stamp = Stamp { made: 5 * DAY, latest: 5 * DAY, serial: String::new() };
        assert_eq!(age(&stamp, 5 * DAY, Some(0)), Ok(0));
        assert_eq!(age(&stamp, 5 * DAY + 1, Some(0)), Err(RefusalCode::AnchorStale));
        assert_eq!(age(&stamp, 12 * DAY, Some(7)), Ok(7));
        assert_eq!(age(&stamp, 12 * DAY + 1, Some(7)), Err(RefusalCode::AnchorStale));
        assert_eq!(age(&stamp, 400 * DAY, None), Ok(395));
        assert_eq!(age(&stamp, i64::MAX, Some(u32::MAX)), Ok((i64::MAX - 5 * DAY) / DAY));
        // The plan's exit for it.
        assert_eq!((RefusalCode::AnchorStale.number(), RefusalCode::AnchorStale.exit()), (225, 6));
    }
}
