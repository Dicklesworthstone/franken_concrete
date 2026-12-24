//! Independent, std-only offline verifier for FrankenConcrete (`M0:IV`, plan §§12, 30.11).
//!
//! Verifies:
//! - Durable journal, CAS, and MMR stores without modifying any byte on disk (`fconc_ledger::durable::verify`).
//! - `FMT-GATEREC-1` gate records recomputed byte-for-byte from their JSON-lines run logs (`FX-GATEREC-01`),
//!   including batch 100+ certificate replay (`GATE-LEDGER-01`).
//! - `FMT-ENV-1` envelopes via `fconc_wire::decode::decode_envelope`.
//! - A released file against its DSR qualification and release receipts (`GATE-REL-DSR-01` parts c/d/e): the file's
//!   SHA-256 (222), the current milestone's gates (527), equal bindings (528), the revocation list (526), and
//!   non-gating `FMT-PROV-1` provenance records.
//! - The Minisign signature of any file, with a public key that the caller trusts (526).

pub mod minisign;
pub mod release;

use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::{GateRecord, verify as verify_gaterec_pair};
use fconc_core::refusal::RefusalCode;
use fconc_ledger::durable::{StoreError, restore_verify, verify as verify_durable_store};
use fconc_ledger::journal::Checkpoint;
use fconc_wire::decode::{DecodedEnvelope, WireDecodeError, decode_envelope};
use std::fmt;
use std::path::Path;

/// Failure returned by offline verification; always maps to a closed exit class (never 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyError {
    /// Registered refusal code when applicable.
    pub refusal: Option<RefusalCode>,
    /// Closed CLI exit class (`3`, `5`, `6`, or `8`).
    pub exit: u8,
    /// Human- and agent-readable diagnostic.
    pub detail: String,
}

impl VerifyError {
    /// Refusal-backed verification failure.
    #[must_use]
    pub fn refused(code: RefusalCode, detail: impl Into<String>) -> Self {
        Self { refusal: Some(code), exit: code.exit(), detail: detail.into() }
    }

    /// Exit-8 verification failure without a narrower code.
    #[must_use]
    pub fn failed(detail: impl Into<String>) -> Self {
        Self { refusal: None, exit: 8, detail: detail.into() }
    }

    /// Exit-5 I/O or environment failure.
    #[must_use]
    pub fn io(detail: impl Into<String>) -> Self {
        Self { refusal: None, exit: 5, detail: detail.into() }
    }
}

impl fmt::Display for VerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.refusal {
            Some(code) => write!(f, "{code} (exit {}): {}", self.exit, self.detail),
            None => write!(f, "verification failed (exit {}): {}", self.exit, self.detail),
        }
    }
}

impl std::error::Error for VerifyError {}

impl From<StoreError> for VerifyError {
    fn from(err: StoreError) -> Self {
        Self { refusal: err.refusal(), exit: err.exit(), detail: err.to_string() }
    }
}

impl From<WireDecodeError> for VerifyError {
    fn from(err: WireDecodeError) -> Self {
        Self { refusal: err.refusal, exit: err.exit, detail: err.detail }
    }
}

/// Offline read-only verification of a local durable ledger store (journal chain, CAS, MMR, no uncommitted tail).
pub fn verify_ledger_store(path: impl AsRef<Path>) -> Result<Checkpoint, VerifyError> {
    verify_durable_store(path.as_ref()).map_err(VerifyError::from)
}

/// Offline read-only verification of a restored durable store against a retained [`Checkpoint`].
pub fn verify_restored_store(path: impl AsRef<Path>, expected: Checkpoint) -> Result<Checkpoint, VerifyError> {
    restore_verify(path.as_ref(), expected).map_err(VerifyError::from)
}

/// Offline verification that a `FMT-GATEREC-1` record recomputes byte-identically from its JSON-lines run log.
pub fn verify_gate_record(record_bytes: &[u8], log_bytes: &[u8]) -> Result<GateRecord, VerifyError> {
    verify_gaterec_pair(record_bytes, log_bytes)
        .map_err(|err| VerifyError::refused(RefusalCode::DigestMismatch, err.to_string()))
}

/// Batch offline verification of N `(record_bytes, log_bytes)` certificates/gate records (`GATE-LEDGER-01`).
///
/// Returns every verified record's BLAKE3 digest in input order; fails closed on the first corrupted entry.
pub fn verify_certificate_batch(pairs: &[(&[u8], &[u8])]) -> Result<Vec<ContentHash>, VerifyError> {
    let mut digests = Vec::with_capacity(pairs.len());
    for (idx, (rec, log)) in pairs.iter().enumerate() {
        let verified = verify_gate_record(rec, log).map_err(|mut err| {
            err.detail = format!("certificate[{idx}]: {}", err.detail);
            err
        })?;
        digests.push(verified.digest());
    }
    Ok(digests)
}

/// Offline strict verification of a `FMT-ENV-1` wire envelope.
pub fn verify_envelope_str(raw: &str) -> Result<DecodedEnvelope, VerifyError> {
    decode_envelope(raw).map_err(VerifyError::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fconc_core::blake3::hash_bytes;
    use fconc_core::det::{ToolchainChannel, ToolchainPin};
    use fconc_core::gaterec::{GateRun, GateVerdict};
    use fconc_ledger::durable::DurableJournal;
    use fconc_ledger::journal::{CellId, Principal, Stream, WorldKind};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn offline_batch_replays_100_certificates_and_catches_single_byte_tamper() {
        let pin = ToolchainPin {
            channel: ToolchainChannel::Stable,
            version: "1.95.0".to_owned(),
            target: "aarch64-apple-darwin".to_owned(),
        };
        let mut owned = Vec::with_capacity(100);
        for i in 0..100u64 {
            let mut run = GateRun::start(
                "GATE-LEDGER-01",
                &format!("cert-{i:03}"),
                &["fconc-verify".to_owned(), "gaterec".to_owned()],
                pin.clone(),
            )
            .unwrap();
            run.input("payload", format!("certificate-body-{i}").as_bytes(), 1_796_000_000_000_000);
            run.seed("replicate", i);
            run.step("replay", "verified deterministically");
            let finished = run.finish(GateVerdict::Pass).unwrap();
            owned.push((finished.record_bytes, finished.log));
        }
        let refs: Vec<(&[u8], &[u8])> = owned.iter().map(|(r, l)| (r.as_slice(), l.as_slice())).collect();
        let digests = verify_certificate_batch(&refs).expect("100 certificates must replay cleanly");
        assert_eq!(digests.len(), 100);

        // Tamper a single byte in certificate 73's log -> must refuse DigestMismatch (222).
        let mut bad_log = owned[73].1.clone();
        bad_log[0] = b' ';
        let mut bad_refs = refs;
        bad_refs[73] = (owned[73].0.as_slice(), bad_log.as_slice());
        let err = verify_certificate_batch(&bad_refs).unwrap_err();
        assert_eq!(err.refusal, Some(RefusalCode::DigestMismatch));
        assert_eq!(err.exit, 8);
    }

    #[test]
    fn offline_ledger_store_verification() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("fconc-verify-ledger-{unique}"));
        let cell = CellId::new(7).unwrap();
        let cp = {
            let mut store = DurableJournal::create(&dir, cell).unwrap();
            let writer = store.writer();
            let p = Principal::Human(hash_bytes(b"verifier-human-1"));
            let s = Stream { world: WorldKind::Sim, segment: hash_bytes(b"verifier-segment-1") };
            store.append(writer, p, s, b"entry-one").unwrap();
            store.append(writer, p, s, b"entry-two").unwrap();
            store.checkpoint().unwrap()
        };
        let verified = verify_ledger_store(&dir).expect("clean store must verify offline");
        assert_eq!(verified, cp);
        let restored = verify_restored_store(&dir, cp).expect("restored checkpoint must match");
        assert_eq!(restored, cp);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
