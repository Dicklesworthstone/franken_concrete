//! Standalone, std-only sealer engine (`fconc-sealer`, plan §27.8, `ADR-GYM-02`, `GATE-SEAL-01` M0 leg).
//!
//! Private secrets and hidden state cannot be accessed from outside this crate:
//! ```compile_fail
//! use fconc_sealer::{SealerConfig, SealerEngine};
//! let engine = SealerEngine::new(SealerConfig::for_test([7u8; 32], true));
//! let _leaked = engine.sealer_secret;
//! ```

pub mod ipc;

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::exchange::ExactInt;
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

/// Whether OS-user separation between agent and sealer is proven (`fconc doctor`: `separated | absent`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeparationStatus {
    /// Separate OS user and `0700` secret directory custody verified.
    Separated,
    /// Running without proven separate-OS-user isolation (confirmation refuses code 618).
    Absent,
}

impl SeparationStatus {
    /// Wire spelling printed by `fconc doctor` (`separated | absent`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Separated => "separated",
            Self::Absent => "absent",
        }
    }
}

/// Configuration for initializing a [`SealerEngine`].
#[derive(Clone)]
pub struct SealerConfig {
    sealer_secret: [u8; 32],
    canary: String,
    separation: SeparationStatus,
    horizon_max_cost_us: u64,
}

impl fmt::Debug for SealerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SealerConfig")
            .field("sealer_secret", &"[REDACTED]")
            .field("canary", &"[REDACTED]")
            .field("separation", &self.separation)
            .field("horizon_max_cost_us", &self.horizon_max_cost_us)
            .finish()
    }
}

impl SealerConfig {
    /// Constructs a sealer config after verifying secret directory custody permissions (`0700` on Unix).
    ///
    /// # Errors
    /// Refuses code 601 (`SealedTruthOutsideSealer`, exit 7) if `secret_dir` has group/other permissions.
    pub fn from_secret_dir(
        secret_dir: &Path,
        sealer_secret: [u8; 32],
        canary: impl Into<String>,
        separation: SeparationStatus,
        horizon_max_cost_us: u64,
    ) -> Result<Self, SealerError> {
        verify_secret_dir_permissions(secret_dir)?;
        Ok(Self {
            sealer_secret,
            canary: canary.into(),
            separation,
            horizon_max_cost_us,
        })
    }

    /// Deterministic in-memory config for M0 unit/battery tests.
    #[must_use]
    pub fn for_test(sealer_secret: [u8; 32], separated: bool) -> Self {
        Self {
            sealer_secret,
            canary: "CANARY-SEAL-SECRET-NEVER-LEAK-9F8E7D6C".to_owned(),
            separation: if separated { SeparationStatus::Separated } else { SeparationStatus::Absent },
            horizon_max_cost_us: 300_000_000,
        }
    }
}

/// Enforces `0700` (no group/other access bits, non-symlink directory) on the sealer's private secret directory on Unix.
pub fn verify_secret_dir_permissions(secret_dir: &Path) -> Result<(), SealerError> {
    let meta = std::fs::symlink_metadata(secret_dir).map_err(|err| {
        SealerError::refused(
            RefusalCode::SealedTruthOutsideSealer,
            format!("secret directory {:?} unreadable: {err}", secret_dir),
        )
    })?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(SealerError::refused(
            RefusalCode::SealedTruthOutsideSealer,
            "secret path must be a real directory (not a symlink)",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            return Err(SealerError::refused(
                RefusalCode::SealedTruthOutsideSealer,
                format!("secret directory mode {mode:04o} exposes group/other permissions; require 0700"),
            ));
        }
    }
    Ok(())
}

/// Enforces `0600` (no group/other access bits, non-symlink regular file) on a private key file inside `secret_dir`.
pub fn verify_secret_file_permissions(secret_file: &Path) -> Result<(), SealerError> {
    let meta = std::fs::symlink_metadata(secret_file).map_err(|err| {
        SealerError::refused(
            RefusalCode::SealedTruthOutsideSealer,
            format!("secret key file {:?} unreadable: {err}", secret_file),
        )
    })?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(SealerError::refused(
            RefusalCode::SealedTruthOutsideSealer,
            "secret key path must be a regular file (not a symlink)",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            return Err(SealerError::refused(
                RefusalCode::SealedTruthOutsideSealer,
                format!("secret key file mode {mode:04o} exposes group/other permissions; require 0600"),
            ));
        }
    }
    Ok(())
}

/// Sealer protocol error mapped to a closed refusal code and exit class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealerError {
    /// Registered refusal code (`519`, `601`, `618`, `625`, `627`, `222`, `175`).
    pub code: RefusalCode,
    /// Closed exit class (never 1).
    pub exit: u8,
    /// Diagnostic text (never includes secrets, seeds, or canaries).
    pub detail: String,
}

impl SealerError {
    /// Constructs a refusal-backed sealer error.
    #[must_use]
    pub fn refused(code: RefusalCode, detail: impl Into<String>) -> Self {
        Self { code, exit: code.exit(), detail: detail.into() }
    }
}

impl fmt::Display for SealerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}): {}", self.code, self.exit, self.detail)
    }
}

impl std::error::Error for SealerError {}

/// One chained entry in `FMT-TRANSCRIPT-1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscriptEntry {
    /// Monotonic 1-based sequence number.
    pub seq: u64,
    /// Entry kind (`Committed | Quoted | Admitted | Finalized`).
    pub kind: String,
    /// Canonical entry payload digest.
    pub entry_digest: ContentHash,
    /// Chained root: `BLAKE3(prev_root || "\0" || seq || "\0" || kind || "\0" || entry_digest)`.
    pub root: ContentHash,
}

/// Issued quote record for one campaign admission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuoteRecord {
    /// Unique quote identifier.
    pub quote_id: String,
    /// Campaign id bound to this quote.
    pub campaign_id: String,
    /// Issue instant in simulated µs.
    pub issued_at_us: i64,
    /// Expiry instant in simulated µs.
    pub expires_at_us: i64,
    /// Horizon-max charged cost in µs (fixed regardless of wall-clock run time).
    pub cost_us: u64,
    /// Whether this one-shot quote has been consumed.
    pub consumed: bool,
}

/// Admission parameters for [`SealerEngine::admit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdmitRequest<'a> {
    /// Caller-supplied idempotency key.
    pub request_key: &'a str,
    /// Campaign identifier.
    pub campaign_id: &'a str,
    /// Policy artifact digest.
    pub policy_digest: ContentHash,
    /// Quote identifier to consume.
    pub quote_id: &'a str,
    /// Current simulated instant (µs).
    pub now_us: i64,
    /// Whether this admission is confirmation-grade (requires `SeparationStatus::Separated`).
    pub confirmation: bool,
    /// Optional expected transcript head for rollback detection.
    pub expected_head: Option<ContentHash>,
}

/// Idempotent admission receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmissionReceipt {
    /// Caller-supplied idempotency key.
    pub request_key: String,
    /// Campaign identifier.
    pub campaign_id: String,
    /// Policy artifact digest admitted for scoring.
    pub policy_digest: ContentHash,
    /// Quote id consumed by this admission.
    pub quote_id: String,
    /// Whether this admission is confirmation-grade (immutable on idempotent retries).
    pub confirmation: bool,
    /// Transcript sequence of this admission.
    pub transcript_seq: u64,
    /// Transcript head root after this admission.
    pub transcript_root: ContentHash,
}

/// Frozen campaign pins bound to an open confirmation campaign (`INV-SUB-5`, `FCONC-REF-519`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampaignPin {
    /// Core crates source/build digest.
    pub core_digest: ContentHash,
    /// Campaign world-pack specification digest (must match the committed campaign spec digest).
    pub spec_digest: ContentHash,
    /// Reviewed closure digest.
    pub closure_digest: ContentHash,
    /// Numeric-profile digest (`GATE-NUMPROF-01`).
    pub numeric_profile_digest: ContentHash,
}

/// Complete six-digest binding emitted on sealer receipts (`INV-SUB-5`, plan §30.8).
///
/// `seed_commitment` is a one-way domain-separated BLAKE3 hash of the private cluster seed; the raw seed
/// never leaves `fconc-sealer`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReceiptPinBinding {
    /// Core crates digest.
    pub core_digest: ContentHash,
    /// World-pack specification digest.
    pub spec_digest: ContentHash,
    /// Scored policy artifact digest.
    pub artifact_digest: ContentHash,
    /// One-way commitment to the private cluster seed (never the raw seed).
    pub seed_commitment: ContentHash,
    /// Closure digest.
    pub closure_digest: ContentHash,
    /// Numeric-profile digest.
    pub numeric_profile_digest: ContentHash,
}

/// Finalization receipt released at horizon-max costed deadline (`PX-GYM-02`, `INV-SUB-5`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalizationReceipt {
    /// Caller-supplied finalization key.
    pub request_key: String,
    /// Admission key that was finalized.
    pub admission_key: String,
    /// Campaign identifier.
    pub campaign_id: String,
    /// Policy artifact digest scored.
    pub policy_digest: ContentHash,
    /// Deterministic toy-world score (exact integer quanta; sealed seed never leaves sealer).
    pub score_quanta: i128,
    /// Fixed horizon-max deadline cost in µs.
    pub charged_cost_us: u64,
    /// Transcript sequence of finalization.
    pub transcript_seq: u64,
    /// Transcript head root after finalization.
    pub transcript_root: ContentHash,
    /// Optional six-digest `INV-SUB-5` pin binding when the campaign has a bound [`CampaignPin`].
    pub pin_binding: Option<ReceiptPinBinding>,
}

/// Public sealer status returned by `status` (never contains secrets, seeds, or canaries).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealerStatus {
    /// `separated` or `absent`.
    pub separation: SeparationStatus,
    /// Current transcript sequence.
    pub transcript_seq: u64,
    /// Current transcript head root.
    pub transcript_root: ContentHash,
    /// Number of committed campaigns.
    pub committed_campaigns: usize,
    /// Number of finalized receipts.
    pub finalized_receipts: usize,
}

/// Standalone sealer state machine holding private secrets, commitments, quotes, and chained transcript.
pub struct SealerEngine {
    sealer_secret: [u8; 32],
    canary: String,
    separation: SeparationStatus,
    horizon_max_cost_us: u64,
    transcript_root: ContentHash,
    transcript: Vec<TranscriptEntry>,
    commits: BTreeMap<String, (ContentHash, TranscriptEntry)>,
    open_pins: BTreeMap<String, (CampaignPin, TranscriptEntry)>,
    quotes: BTreeMap<String, QuoteRecord>,
    admissions: BTreeMap<String, AdmissionReceipt>,
    finalizations: BTreeMap<String, FinalizationReceipt>,
    finalized_admissions: BTreeMap<String, String>,
    quote_nonce: u64,
}

impl fmt::Debug for SealerEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SealerEngine")
            .field("sealer_secret", &"[REDACTED]")
            .field("canary", &"[REDACTED]")
            .field("separation", &self.separation)
            .field("transcript_seq", &(self.transcript.len() as u64))
            .field("transcript_root", &self.transcript_root.to_hex())
            .finish()
    }
}

impl SealerEngine {
    /// Creates a new sealer engine with genesis transcript root.
    #[must_use]
    pub fn new(config: SealerConfig) -> Self {
        Self {
            sealer_secret: config.sealer_secret,
            canary: config.canary,
            separation: config.separation,
            horizon_max_cost_us: config.horizon_max_cost_us,
            transcript_root: hash_bytes(b"fconc-transcript-genesis-v1"),
            transcript: Vec::new(),
            commits: BTreeMap::new(),
            open_pins: BTreeMap::new(),
            quotes: BTreeMap::new(),
            admissions: BTreeMap::new(),
            finalizations: BTreeMap::new(),
            finalized_admissions: BTreeMap::new(),
            quote_nonce: 0,
        }
    }

    /// Public status snapshot (safe to return over the socket).
    #[must_use]
    pub fn status(&self) -> SealerStatus {
        SealerStatus {
            separation: self.separation,
            transcript_seq: self.transcript.len() as u64,
            transcript_root: self.transcript_root,
            committed_campaigns: self.commits.len(),
            finalized_receipts: self.finalizations.len(),
        }
    }

    /// Derives a private cluster seed using `sealer_secret` (`BLAKE3("fconc-sealer-hkdf-v1\0" || secret || ...)`).
    /// Deliberately crate-private: no public wire API returns raw cluster seeds.
    fn derive_cluster_seed(&self, campaign_id: &str, cluster_id: &str) -> ContentHash {
        let mut buf = Vec::with_capacity(64 + campaign_id.len() + cluster_id.len());
        buf.extend_from_slice(b"fconc-sealer-hkdf-v1\0");
        buf.extend_from_slice(&self.sealer_secret);
        buf.push(0);
        buf.extend_from_slice(campaign_id.as_bytes());
        buf.push(0);
        buf.extend_from_slice(cluster_id.as_bytes());
        hash_bytes(&buf)
    }

    fn validate_identifier(id: &str, label: &str, max_len: usize) -> Result<(), SealerError> {
        if id.is_empty()
            || id.len() > max_len
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
        {
            return Err(SealerError::refused(
                RefusalCode::NonCanonicalExactInteger,
                format!("invalid {label}: must match [A-Za-z0-9._:-]{{1,{max_len}}}"),
            ));
        }
        Ok(())
    }

    fn check_head_rollback(&self, expected_head: Option<ContentHash>) -> Result<(), SealerError> {
        if let Some(expected) = expected_head
            && expected != self.transcript_root
        {
            return Err(SealerError::refused(
                RefusalCode::DigestMismatch,
                "transcript head mismatch or rollback attempt rejected",
            ));
        }
        Ok(())
    }

    fn append_transcript(&mut self, kind: &str, fields: Vec<(&str, Json)>) -> TranscriptEntry {
        let seq = (self.transcript.len() as u64) + 1;
        let entry_digest = hash_bytes(Json::obj(fields).encode().as_bytes());
        let mut chain = Vec::with_capacity(96 + kind.len());
        chain.extend_from_slice(self.transcript_root.as_bytes());
        chain.push(0);
        chain.extend_from_slice(&seq.to_le_bytes());
        chain.push(0);
        chain.extend_from_slice(kind.as_bytes());
        chain.push(0);
        chain.extend_from_slice(entry_digest.as_bytes());
        let root = hash_bytes(&chain);
        self.transcript_root = root;
        let entry = TranscriptEntry { seq, kind: kind.to_owned(), entry_digest, root };
        self.transcript.push(entry.clone());
        entry
    }

    /// Commits a campaign's world-pack specification before quoting or admission.
    pub fn commit(
        &mut self,
        campaign_id: &str,
        spec_digest: ContentHash,
        expected_head: Option<ContentHash>,
    ) -> Result<TranscriptEntry, SealerError> {
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        if let Some((existing_digest, existing_entry)) = self.commits.get(campaign_id) {
            if *existing_digest == spec_digest {
                return Ok(existing_entry.clone());
            }
            return Err(SealerError::refused(
                RefusalCode::RequestKeyDigestChanged,
                format!("campaign {campaign_id} already committed with a different spec digest"),
            ));
        }
        self.check_head_rollback(expected_head)?;
        let entry = self.append_transcript("Committed", vec![
            ("campaign_id", Json::str(campaign_id)),
            ("spec_digest", Json::Str(spec_digest.to_hex())),
        ]);
        self.commits.insert(campaign_id.to_owned(), (spec_digest, entry.clone()));
        Ok(entry)
    }

    /// Binds immutable [`CampaignPin`] digests to an open confirmation campaign (`INV-SUB-5`, `FCONC-REF-519`).
    ///
    /// Re-binding identical pins is idempotent. Attempting to move any pin digest while the campaign remains open
    /// refuses `FCONC-REF-519` (`PinMoveInCampaign`, exit 6) until the campaign is explicitly closed or voided via
    /// [`close_campaign`](Self::close_campaign).
    pub fn bind_campaign_pin(
        &mut self,
        campaign_id: &str,
        pin: CampaignPin,
        expected_head: Option<ContentHash>,
    ) -> Result<TranscriptEntry, SealerError> {
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        let Some((committed_spec, _)) = self.commits.get(campaign_id) else {
            return Err(SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                format!("campaign {campaign_id} must be committed before binding pins"),
            ));
        };
        if pin.spec_digest != *committed_spec {
            return Err(SealerError::refused(
                RefusalCode::PinMoveInCampaign,
                format!("campaign {campaign_id} spec_digest disagrees with committed spec digest"),
            ));
        }
        if let Some((existing_pin, existing_entry)) = self.open_pins.get(campaign_id) {
            if *existing_pin == pin {
                return Ok(existing_entry.clone());
            }
            return Err(SealerError::refused(
                RefusalCode::PinMoveInCampaign,
                format!("pin moved during open confirmation campaign {campaign_id}; close or void it first"),
            ));
        }
        self.check_head_rollback(expected_head)?;
        let entry = self.append_transcript("PinBound", vec![
            ("campaign_id", Json::str(campaign_id)),
            ("closure_digest", Json::Str(pin.closure_digest.to_hex())),
            ("core_digest", Json::Str(pin.core_digest.to_hex())),
            ("numeric_profile_digest", Json::Str(pin.numeric_profile_digest.to_hex())),
            ("spec_digest", Json::Str(pin.spec_digest.to_hex())),
        ]);
        self.open_pins.insert(campaign_id.to_owned(), (pin, entry.clone()));
        Ok(entry)
    }

    /// Verifies that the supplied `current` pin matches the frozen pin of an open confirmation campaign,
    /// refusing `FCONC-REF-519` (`PinMoveInCampaign`, exit 6) if any digest drifted.
    pub fn verify_campaign_pin(&self, campaign_id: &str, current: &CampaignPin) -> Result<(), SealerError> {
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        if let Some((bound, _)) = self.open_pins.get(campaign_id)
            && bound != current
        {
            return Err(SealerError::refused(
                RefusalCode::PinMoveInCampaign,
                format!("pin drift detected during open confirmation campaign {campaign_id}"),
            ));
        }
        Ok(())
    }

    /// Closes or voids an open confirmation campaign so future campaigns may bind updated pins.
    pub fn close_campaign(
        &mut self,
        campaign_id: &str,
        expected_head: Option<ContentHash>,
    ) -> Result<TranscriptEntry, SealerError> {
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        self.check_head_rollback(expected_head)?;
        self.open_pins.remove(campaign_id);
        Ok(self.append_transcript("CampaignClosed", vec![("campaign_id", Json::str(campaign_id))]))
    }

    /// Issues a bounded one-shot quote for a committed campaign.
    pub fn quote(
        &mut self,
        campaign_id: &str,
        now_us: i64,
        ttl_us: i64,
        expected_head: Option<ContentHash>,
    ) -> Result<QuoteRecord, SealerError> {
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        self.check_head_rollback(expected_head)?;
        if !self.commits.contains_key(campaign_id) {
            return Err(SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                format!("campaign {campaign_id} has not been committed"),
            ));
        }
        if ttl_us <= 0 {
            return Err(SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                "quote TTL must be positive",
            ));
        }
        let expires_at_us = now_us
            .checked_add(ttl_us)
            .ok_or_else(|| SealerError::refused(RefusalCode::QuantityOverflow, "quote expiry overflow"))?;
        self.quote_nonce = self.quote_nonce.checked_add(1)
            .ok_or_else(|| SealerError::refused(RefusalCode::QuantityOverflow, "quote sequence exhausted"))?;
        let quote_id = format!("Q-{}-{:06}", campaign_id, self.quote_nonce);
        let rec = QuoteRecord {
            quote_id: quote_id.clone(),
            campaign_id: campaign_id.to_owned(),
            issued_at_us: now_us,
            expires_at_us,
            cost_us: self.horizon_max_cost_us,
            consumed: false,
        };
        self.quotes.insert(quote_id.clone(), rec.clone());
        self.append_transcript("Quoted", vec![
            ("campaign_id", Json::str(campaign_id)),
            ("quote_id", Json::Str(quote_id)),
            ("issued_at_us", ExactInt(i128::from(now_us)).to_json()),
            ("expires_at_us", ExactInt(i128::from(expires_at_us)).to_json()),
            ("cost_us", ExactInt(i128::from(rec.cost_us)).to_json()),
        ]);
        Ok(rec)
    }

    /// Admits a policy artifact against a valid, unexpired, unconsumed quote (`confirmation` enforces `618`).
    ///
    /// Identical `(request_key, campaign_id, policy_digest, quote_id)` retries are idempotent (crash recovery);
    /// reusing `request_key` with a different digest refuses code 625.
    pub fn admit(&mut self, req: AdmitRequest<'_>) -> Result<AdmissionReceipt, SealerError> {
        let AdmitRequest {
            request_key,
            campaign_id,
            policy_digest,
            quote_id,
            now_us,
            confirmation,
            expected_head,
        } = req;
        Self::validate_identifier(request_key, "request_key", 128)?;
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        Self::validate_identifier(quote_id, "quote_id", 2 + 128 + 1 + 20)?;
        if confirmation && self.separation != SeparationStatus::Separated {
            return Err(SealerError::refused(
                RefusalCode::SealerSeparationAbsent,
                "confirmation admission refused: separate-OS-user sealer isolation is absent",
            ));
        }
        if let Some(existing) = self.admissions.get(request_key) {
            if existing.campaign_id == campaign_id
                && existing.policy_digest == policy_digest
                && existing.quote_id == quote_id
                && existing.confirmation == confirmation
            {
                return Ok(existing.clone());
            }
            return Err(SealerError::refused(
                RefusalCode::RequestKeyDigestChanged,
                format!("admission request_key {request_key} already used with different digest, campaign, or confirmation flag"),
            ));
        }
        self.check_head_rollback(expected_head)?;
        if !self.commits.contains_key(campaign_id) {
            return Err(SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                format!("campaign {campaign_id} is not committed"),
            ));
        }
        let quote = self.quotes.get_mut(quote_id).ok_or_else(|| {
            SealerError::refused(RefusalCode::ScoredBeforeCommit, format!("unknown quote {quote_id}"))
        })?;
        if quote.campaign_id != campaign_id {
            return Err(SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                "quote belongs to a different campaign",
            ));
        }
        if quote.consumed {
            return Err(SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                format!("quote {quote_id} has already been consumed"),
            ));
        }
        if now_us < quote.issued_at_us || now_us > quote.expires_at_us {
            return Err(SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                format!("quote {quote_id} is outside its validity interval"),
            ));
        }
        quote.consumed = true;
        let entry = self.append_transcript(
            "Admitted",
            vec![
                ("request_key", Json::str(request_key)),
                ("campaign_id", Json::str(campaign_id)),
                ("policy_digest", Json::Str(policy_digest.to_hex())),
                ("quote_id", Json::str(quote_id)),
                ("now_us", ExactInt(i128::from(now_us)).to_json()),
                ("confirmation", Json::Bool(confirmation)),
            ],
        );
        let receipt = AdmissionReceipt {
            request_key: request_key.to_owned(),
            campaign_id: campaign_id.to_owned(),
            policy_digest,
            quote_id: quote_id.to_owned(),
            confirmation,
            transcript_seq: entry.seq,
            transcript_root: entry.root,
        };
        self.admissions.insert(request_key.to_owned(), receipt.clone());
        Ok(receipt)
    }

    /// Finalizes a previously admitted policy in the sealer's M0 toy world, releasing a receipt costed at the
    /// horizon maximum. Never leaks the secret, canary, or raw cluster seed.
    pub fn finalize(
        &mut self,
        request_key: &str,
        admission_key: &str,
        expected_head: Option<ContentHash>,
    ) -> Result<FinalizationReceipt, SealerError> {
        Self::validate_identifier(request_key, "request_key", 128)?;
        Self::validate_identifier(admission_key, "admission_key", 128)?;
        if let Some(existing) = self.finalizations.get(request_key) {
            if existing.admission_key == admission_key {
                return Ok(existing.clone());
            }
            return Err(SealerError::refused(
                RefusalCode::RequestKeyDigestChanged,
                format!("finalization request_key {request_key} reused for a different admission"),
            ));
        }
        if let Some(prior_fin_key) = self.finalized_admissions.get(admission_key) {
            return Err(SealerError::refused(
                RefusalCode::RequestKeyDigestChanged,
                format!("admission_key {admission_key} was already finalized under request_key {prior_fin_key}"),
            ));
        }
        self.check_head_rollback(expected_head)?;
        let adm = self.admissions.get(admission_key).cloned().ok_or_else(|| {
            SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                format!("cannot finalize unadmitted key {admission_key}"),
            )
        })?;
        // Deterministic toy scoring driven by sealed HKDF cluster seed + policy digest; seed stays internal.
        let cluster_seed = self.derive_cluster_seed(&adm.campaign_id, "toy-cluster-0001");
        let mut score_in = Vec::with_capacity(96);
        score_in.extend_from_slice(b"fconc-m0-toy-score-v1\0");
        score_in.extend_from_slice(cluster_seed.as_bytes());
        score_in.extend_from_slice(adm.policy_digest.as_bytes());
        let score_digest = hash_bytes(&score_in);
        let raw_bytes = score_digest.as_bytes();
        let score_quanta = i128::from(i64::from_le_bytes([
            raw_bytes[0],
            raw_bytes[1],
            raw_bytes[2],
            raw_bytes[3],
            raw_bytes[4],
            raw_bytes[5],
            raw_bytes[6],
            raw_bytes[7],
        ]) % 100_000);
        let entry = self.append_transcript(
            "Finalized",
            vec![
                ("request_key", Json::str(request_key)),
                ("admission_key", Json::str(admission_key)),
                ("campaign_id", Json::str(&adm.campaign_id)),
                ("policy_digest", Json::Str(adm.policy_digest.to_hex())),
                ("score_quanta", ExactInt(score_quanta).to_json()),
                ("charged_cost_us", ExactInt(i128::from(self.horizon_max_cost_us)).to_json()),
            ],
        );
        let pin_binding = self.open_pins.get(&adm.campaign_id).map(|(pin, _)| {
            let mut commit_in = Vec::with_capacity(64);
            commit_in.extend_from_slice(b"fconc-sealer-seed-commit-v1\0");
            commit_in.extend_from_slice(cluster_seed.as_bytes());
            ReceiptPinBinding {
                core_digest: pin.core_digest,
                spec_digest: pin.spec_digest,
                artifact_digest: adm.policy_digest,
                seed_commitment: hash_bytes(&commit_in),
                closure_digest: pin.closure_digest,
                numeric_profile_digest: pin.numeric_profile_digest,
            }
        });
        let receipt = FinalizationReceipt {
            request_key: request_key.to_owned(),
            admission_key: admission_key.to_owned(),
            campaign_id: adm.campaign_id,
            policy_digest: adm.policy_digest,
            score_quanta,
            charged_cost_us: self.horizon_max_cost_us,
            transcript_seq: entry.seq,
            transcript_root: entry.root,
            pin_binding,
        };
        // Ensure canary never leaks into serialized receipts (defense in depth).
        debug_assert!(!receipt.to_json().encode().contains(&self.canary));
        self.finalized_admissions.insert(admission_key.to_owned(), request_key.to_owned());
        self.finalizations.insert(request_key.to_owned(), receipt.clone());
        Ok(receipt)
    }

    /// Recomputes the entire transcript hash chain from genesis and confirms it matches `self.transcript_root`.
    #[must_use]
    pub fn verify_transcript_chain(&self) -> bool {
        let mut root = hash_bytes(b"fconc-transcript-genesis-v1");
        for (idx, entry) in self.transcript.iter().enumerate() {
            let expected_seq = (idx as u64) + 1;
            if entry.seq != expected_seq {
                return false;
            }
            let mut chain = Vec::with_capacity(96 + entry.kind.len());
            chain.extend_from_slice(root.as_bytes());
            chain.push(0);
            chain.extend_from_slice(&entry.seq.to_le_bytes());
            chain.push(0);
            chain.extend_from_slice(entry.kind.as_bytes());
            chain.push(0);
            chain.extend_from_slice(entry.entry_digest.as_bytes());
            root = hash_bytes(&chain);
            if root != entry.root {
                return false;
            }
        }
        root == self.transcript_root
    }
}

impl SealerStatus {
    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("ok", Json::Bool(true)),
            ("sealer", Json::str(self.separation.as_str())),
            ("transcript_seq", ExactInt(i128::from(self.transcript_seq)).to_json()),
            ("transcript_root", Json::str(&self.transcript_root.to_hex())),
            ("committed_campaigns", ExactInt(self.committed_campaigns as i128).to_json()),
            ("finalized_receipts", ExactInt(self.finalized_receipts as i128).to_json()),
        ])
    }
}

impl QuoteRecord {
    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("ok", Json::Bool(true)),
            ("quote_id", Json::str(&self.quote_id)),
            ("campaign_id", Json::str(&self.campaign_id)),
            ("expires_at_us", ExactInt(i128::from(self.expires_at_us)).to_json()),
            ("cost_us", ExactInt(i128::from(self.cost_us)).to_json()),
        ])
    }
}

impl AdmissionReceipt {
    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("ok", Json::Bool(true)),
            ("request_key", Json::str(&self.request_key)),
            ("campaign_id", Json::str(&self.campaign_id)),
            ("policy_digest", Json::str(&self.policy_digest.to_hex())),
            ("quote_id", Json::str(&self.quote_id)),
            ("confirmation", Json::Bool(self.confirmation)),
            ("transcript_seq", ExactInt(i128::from(self.transcript_seq)).to_json()),
            ("transcript_root", Json::str(&self.transcript_root.to_hex())),
        ])
    }
}

impl FinalizationReceipt {
    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let mut fields = vec![
            ("ok", Json::Bool(true)),
            ("request_key", Json::str(&self.request_key)),
            ("admission_key", Json::str(&self.admission_key)),
            ("campaign_id", Json::str(&self.campaign_id)),
            ("policy_digest", Json::str(&self.policy_digest.to_hex())),
            ("score_quanta", ExactInt(self.score_quanta).to_json()),
            ("charged_cost_us", ExactInt(i128::from(self.charged_cost_us)).to_json()),
            ("transcript_seq", ExactInt(i128::from(self.transcript_seq)).to_json()),
            ("transcript_root", Json::str(&self.transcript_root.to_hex())),
        ];
        if let Some(pin) = self.pin_binding {
            fields.push((
                "pin_binding",
                Json::obj(vec![
                    ("core_digest", Json::str(&pin.core_digest.to_hex())),
                    ("spec_digest", Json::str(&pin.spec_digest.to_hex())),
                    ("artifact_digest", Json::str(&pin.artifact_digest.to_hex())),
                    ("seed_commitment", Json::str(&pin.seed_commitment.to_hex())),
                    ("closure_digest", Json::str(&pin.closure_digest.to_hex())),
                    ("numeric_profile_digest", Json::str(&pin.numeric_profile_digest.to_hex())),
                ]),
            ));
        }
        Json::obj(fields)
    }
}
