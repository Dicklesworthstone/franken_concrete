//! Standalone, std-only sealer engine (`fconc-sealer`, plan §27.8 and §44.7, `ADR-GYM-02`, `GATE-SEAL-01` M0 leg).
//!
//! The engine reads no clock and no file. What the sealer observed for a request (its own clock, and whether the
//! client is another user) comes in as arguments, so a recorded history replays to the same receipts.
//!
//! Private secrets and hidden state cannot be accessed from outside this crate:
//! ```compile_fail
//! use fconc_sealer::{SealerConfig, SealerEngine};
//! let engine = SealerEngine::new(SealerConfig::for_test([7u8; 32], 0));
//! let _leaked = engine.sealer_secret;
//! ```

#[cfg(not(unix))]
compile_error!("fconc-sealer works with Unix sockets, users and permissions");

pub mod ipc;
pub mod separation;

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::exchange::ExactInt;
use separation::Separation;
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

/// The longest a quote may stay open: one hour.
pub const MAX_QUOTE_LIFE_US: i64 = 3_600_000_000;
/// Scored admissions one campaign allows. Every score tells something about the hidden cases, so their number is
/// fixed; the best of 16 candidates of equal worth looks about 1.8 standard errors better than it is. A toy value
/// until GATE-GYM-POWER-01 sizes campaigns.
pub const CAMPAIGN_ADMISSIONS: usize = 16;

/// Configuration for initializing a [`SealerEngine`].
#[derive(Clone)]
pub struct SealerConfig {
    sealer_secret: [u8; 32],
    horizon_max_cost_us: u64,
}

impl fmt::Debug for SealerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SealerConfig")
            .field("sealer_secret", &"[REDACTED]")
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
        horizon_max_cost_us: u64,
    ) -> Result<Self, SealerError> {
        verify_secret_dir_permissions(secret_dir)?;
        Ok(Self { sealer_secret, horizon_max_cost_us })
    }

    /// A configuration without a secret folder, for tests of the engine and its journal.
    #[must_use]
    pub fn for_test(sealer_secret: [u8; 32], horizon_max_cost_us: u64) -> Self {
        Self { sealer_secret, horizon_max_cost_us }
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
    use std::os::unix::fs::PermissionsExt;
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(SealerError::refused(
            RefusalCode::SealedTruthOutsideSealer,
            format!("secret directory mode {mode:04o} exposes group/other permissions; require 0700"),
        ));
    }
    Ok(())
}

/// Enforces `0600` (no group/other access bits, non-symlink regular file) on a private key file, and that it belongs
/// to the user its folder belongs to.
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
    use std::os::unix::fs::PermissionsExt;
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(SealerError::refused(
            RefusalCode::SealedTruthOutsideSealer,
            format!("secret key file mode {mode:04o} exposes group/other permissions; require 0600"),
        ));
    }
    use std::os::unix::fs::MetadataExt;
    let folder = secret_file.parent().and_then(|folder| std::fs::symlink_metadata(folder).ok());
    if folder.is_none_or(|folder| folder.uid() != meta.uid()) {
        return Err(SealerError::refused(
            RefusalCode::SealedTruthOutsideSealer,
            "secret key file belongs to another user than its folder",
        ));
    }
    Ok(())
}

/// Sealer protocol error mapped to a closed refusal code and exit class.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealerError {
    /// Registered refusal code (`519`, `601`, `610`, `618`, `625`, `626`, `627`, `222`, `175`).
    pub code: RefusalCode,
    /// Closed exit class (never 1).
    pub exit: u8,
    /// Diagnostic text (never includes secrets or seeds).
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
    /// Entry kind (`Committed | Quoted | Admitted | Finalized | CampaignClosed`).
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
    /// Issue instant on the sealer's clock (µs).
    pub issued_at_us: i64,
    /// Last instant at which it admits (µs).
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
    /// The pins the client works under now. They must be the campaign's.
    pub pin: CampaignPin,
    /// Quote identifier to consume.
    pub quote_id: &'a str,
    /// The sealer's clock (µs).
    pub now_us: i64,
    /// Whether the sealer found this client to be another user.
    pub separation: Separation,
    /// Whether this admission is confirmation-grade (requires `Separation::Separated`).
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
    /// What the sealer measured about this client's user at admission.
    pub separation: Separation,
    /// No result is released before this instant on the sealer's clock (µs).
    pub deadline_us: i64,
    /// Transcript sequence of this admission.
    pub transcript_seq: u64,
    /// Transcript head root after this admission.
    pub transcript_root: ContentHash,
}

/// The pins a campaign is committed with (`INV-SUB-5`, `FCONC-REF-519`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CampaignPin {
    /// Core crates source/build digest.
    pub core_digest: ContentHash,
    /// Campaign world-pack specification digest.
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

/// Finalization receipt, released at the horizon-max deadline and, in confirmation, after the campaign closed
/// (`PX-GYM-02`, `INV-SUB-5`).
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
    /// Whether the admission was confirmation-grade.
    pub confirmation: bool,
    /// What the sealer measured about the client's user at admission.
    pub separation: Separation,
    /// Transcript sequence of finalization.
    pub transcript_seq: u64,
    /// Transcript head root after finalization.
    pub transcript_root: ContentHash,
    /// The six digests the result rests on (`INV-SUB-5`).
    pub pin_binding: ReceiptPinBinding,
}

/// Public sealer status returned by `status` (never contains secrets or seeds).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealerStatus {
    /// What the sealer measured about the client that asks.
    pub separation: Separation,
    /// Current transcript sequence.
    pub transcript_seq: u64,
    /// Current transcript head root.
    pub transcript_root: ContentHash,
    /// Number of committed campaigns.
    pub committed_campaigns: usize,
    /// Number of finalized receipts.
    pub finalized_receipts: usize,
}

/// One committed campaign.
struct Campaign {
    pin: CampaignPin,
    committed: TranscriptEntry,
    /// Set for good: the hidden cases of a closed campaign may be known, so it never opens again.
    closed: Option<TranscriptEntry>,
    admitted: usize,
    /// Quotes that are open or consumed.
    quotes: BTreeMap<String, QuoteRecord>,
}

/// Standalone sealer state machine holding private secrets, commitments, quotes, and chained transcript.
pub struct SealerEngine {
    sealer_secret: [u8; 32],
    horizon_max_cost_us: u64,
    transcript_root: ContentHash,
    transcript: Vec<TranscriptEntry>,
    campaigns: BTreeMap<String, Campaign>,
    admissions: BTreeMap<String, AdmissionReceipt>,
    finalizations: BTreeMap<String, FinalizationReceipt>,
    finalized_admissions: BTreeMap<String, String>,
    quote_nonce: u64,
    latest_us: i64,
}

impl fmt::Debug for SealerEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SealerEngine")
            .field("sealer_secret", &"[REDACTED]")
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
            horizon_max_cost_us: config.horizon_max_cost_us,
            transcript_root: hash_bytes(b"fconc-transcript-genesis-v1"),
            transcript: Vec::new(),
            campaigns: BTreeMap::new(),
            admissions: BTreeMap::new(),
            finalizations: BTreeMap::new(),
            finalized_admissions: BTreeMap::new(),
            quote_nonce: 0,
            latest_us: 0,
        }
    }

    /// `clock_us`, or the latest instant already in the history when the clock was set back.
    #[must_use]
    pub fn instant(&self, clock_us: i64) -> i64 {
        clock_us.max(self.latest_us)
    }

    /// Public status snapshot (safe to return over the socket) for a client found to be `separation`.
    #[must_use]
    pub fn status(&self, separation: Separation) -> SealerStatus {
        SealerStatus {
            separation,
            transcript_seq: self.transcript.len() as u64,
            transcript_root: self.transcript_root,
            committed_campaigns: self.campaigns.len(),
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
            || !id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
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

    /// Commits a campaign's world pack and pins before quoting or admission. The same commit again returns the first
    /// entry. Another specification under the same name refuses 625, another pin 519.
    pub fn commit(
        &mut self,
        campaign_id: &str,
        pin: CampaignPin,
        expected_head: Option<ContentHash>,
    ) -> Result<TranscriptEntry, SealerError> {
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        if let Some(campaign) = self.campaigns.get(campaign_id) {
            if campaign.pin == pin {
                return Ok(campaign.committed.clone());
            }
            if campaign.pin.spec_digest != pin.spec_digest {
                return Err(SealerError::refused(
                    RefusalCode::RequestKeyDigestChanged,
                    format!("campaign {campaign_id} already committed with a different spec digest"),
                ));
            }
            return Err(pin_moved(campaign_id));
        }
        self.check_head_rollback(expected_head)?;
        let entry = self.append_transcript(
            "Committed",
            vec![
                ("campaign_id", Json::str(campaign_id)),
                ("closure_digest", Json::Str(pin.closure_digest.to_hex())),
                ("core_digest", Json::Str(pin.core_digest.to_hex())),
                ("numeric_profile_digest", Json::Str(pin.numeric_profile_digest.to_hex())),
                ("spec_digest", Json::Str(pin.spec_digest.to_hex())),
            ],
        );
        let committed = entry.clone();
        let campaign = Campaign { pin, committed, closed: None, admitted: 0, quotes: BTreeMap::new() };
        self.campaigns.insert(campaign_id.to_owned(), campaign);
        Ok(entry)
    }

    /// The campaign, if it is committed (else 627) and still open (else 626).
    fn open_campaign(&self, campaign_id: &str) -> Result<&Campaign, SealerError> {
        let campaign = self.campaigns.get(campaign_id).ok_or_else(|| not_committed(campaign_id))?;
        if campaign.closed.is_some() {
            return Err(SealerError::refused(
                RefusalCode::CampaignNotOpen,
                format!("campaign {campaign_id} is closed; commit a new one"),
            ));
        }
        Ok(campaign)
    }

    /// Closes a campaign for good. Its confirmation results may be released from now on, and it takes no more
    /// quotes or admissions: whoever knows results must not choose what is scored on the same hidden cases.
    pub fn close(
        &mut self,
        campaign_id: &str,
        expected_head: Option<ContentHash>,
    ) -> Result<TranscriptEntry, SealerError> {
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        let campaign = self.campaigns.get(campaign_id).ok_or_else(|| not_committed(campaign_id))?;
        if let Some(entry) = &campaign.closed {
            return Ok(entry.clone());
        }
        self.check_head_rollback(expected_head)?;
        let entry = self.append_transcript("CampaignClosed", vec![("campaign_id", Json::str(campaign_id))]);
        if let Some(campaign) = self.campaigns.get_mut(campaign_id) {
            campaign.closed = Some(entry.clone());
        }
        Ok(entry)
    }

    /// Issues a bounded one-shot quote for an open campaign. It holds one of the campaign's scored admissions until
    /// it is consumed or expires.
    pub fn quote(
        &mut self,
        campaign_id: &str,
        now_us: i64,
        ttl_us: i64,
        expected_head: Option<ContentHash>,
    ) -> Result<QuoteRecord, SealerError> {
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        self.check_head_rollback(expected_head)?;
        let campaign = self.open_campaign(campaign_id)?;
        if !(1..=MAX_QUOTE_LIFE_US).contains(&ttl_us) {
            return Err(SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                format!("quote TTL must be 1..={MAX_QUOTE_LIFE_US} µs"),
            ));
        }
        let waiting = campaign.quotes.values().filter(|q| !q.consumed && q.expires_at_us >= now_us).count();
        if campaign.admitted + waiting >= CAMPAIGN_ADMISSIONS {
            return Err(SealerError::refused(
                RefusalCode::CampaignNotOpen,
                format!(
                    "campaign {campaign_id} allows {CAMPAIGN_ADMISSIONS} scored admissions: {} used, {waiting} quoted",
                    campaign.admitted
                ),
            ));
        }
        let expires_at_us = now_us
            .checked_add(ttl_us)
            .ok_or_else(|| SealerError::refused(RefusalCode::QuantityOverflow, "quote expiry overflow"))?;
        self.quote_nonce = self
            .quote_nonce
            .checked_add(1)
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
        self.latest_us = self.latest_us.max(now_us);
        if let Some(campaign) = self.campaigns.get_mut(campaign_id) {
            campaign.quotes.retain(|_, q| q.consumed || q.expires_at_us >= now_us);
            campaign.quotes.insert(quote_id.clone(), rec.clone());
        }
        self.append_transcript(
            "Quoted",
            vec![
                ("campaign_id", Json::str(campaign_id)),
                ("quote_id", Json::Str(quote_id)),
                ("issued_at_us", ExactInt(i128::from(now_us)).to_json()),
                ("expires_at_us", ExactInt(i128::from(expires_at_us)).to_json()),
                ("cost_us", ExactInt(i128::from(rec.cost_us)).to_json()),
            ],
        );
        Ok(rec)
    }

    /// Admits a policy artifact against a valid, unexpired, unconsumed quote (`confirmation` enforces `618`).
    ///
    /// Identical `(request_key, campaign_id, policy_digest, quote_id, confirmation)` retries under the campaign's pins
    /// are idempotent (crash recovery) and need no new proof of the client's user; reusing `request_key` with a
    /// different digest refuses code 625.
    pub fn admit(&mut self, req: AdmitRequest<'_>) -> Result<AdmissionReceipt, SealerError> {
        let AdmitRequest {
            request_key,
            campaign_id,
            policy_digest,
            pin,
            quote_id,
            now_us,
            separation,
            confirmation,
            expected_head,
        } = req;
        Self::validate_identifier(request_key, "request_key", 128)?;
        Self::validate_identifier(campaign_id, "campaign_id", 128)?;
        Self::validate_identifier(quote_id, "quote_id", 2 + 128 + 1 + 20)?;
        if let Some(existing) = self.admissions.get(request_key) {
            if existing.campaign_id == campaign_id
                && existing.policy_digest == policy_digest
                && existing.quote_id == quote_id
                && existing.confirmation == confirmation
            {
                if self.campaigns.get(campaign_id).is_some_and(|campaign| campaign.pin != pin) {
                    return Err(pin_moved(campaign_id));
                }
                return Ok(existing.clone());
            }
            return Err(SealerError::refused(
                RefusalCode::RequestKeyDigestChanged,
                format!(
                    "admission request_key {request_key} already used with different digest, campaign, or confirmation flag"
                ),
            ));
        }
        if confirmation && separation != Separation::Separated {
            return Err(SealerError::refused(
                RefusalCode::SealerSeparationAbsent,
                format!("confirmation refused: the client is not shown to be another user ({})", separation.word()),
            ));
        }
        self.check_head_rollback(expected_head)?;
        let campaign = self.open_campaign(campaign_id)?;
        if campaign.pin != pin {
            return Err(pin_moved(campaign_id));
        }
        let quote = campaign.quotes.get(quote_id).ok_or_else(|| {
            SealerError::refused(
                RefusalCode::ScoredBeforeCommit,
                format!("campaign {campaign_id} holds no quote {quote_id}; it may have expired"),
            )
        })?;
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
        let deadline_us = i64::try_from(quote.cost_us)
            .ok()
            .and_then(|cost| now_us.checked_add(cost))
            .ok_or_else(|| SealerError::refused(RefusalCode::QuantityOverflow, "admission deadline overflow"))?;
        self.latest_us = self.latest_us.max(now_us);
        if let Some(campaign) = self.campaigns.get_mut(campaign_id) {
            campaign.admitted += 1;
            if let Some(quote) = campaign.quotes.get_mut(quote_id) {
                quote.consumed = true;
            }
        }
        let entry = self.append_transcript(
            "Admitted",
            vec![
                ("request_key", Json::str(request_key)),
                ("campaign_id", Json::str(campaign_id)),
                ("policy_digest", Json::Str(policy_digest.to_hex())),
                ("quote_id", Json::str(quote_id)),
                ("now_us", ExactInt(i128::from(now_us)).to_json()),
                ("deadline_us", ExactInt(i128::from(deadline_us)).to_json()),
                ("confirmation", Json::Bool(confirmation)),
                ("separation", Json::str(separation.word())),
            ],
        );
        let receipt = AdmissionReceipt {
            request_key: request_key.to_owned(),
            campaign_id: campaign_id.to_owned(),
            policy_digest,
            quote_id: quote_id.to_owned(),
            confirmation,
            separation,
            deadline_us,
            transcript_seq: entry.seq,
            transcript_root: entry.root,
        };
        self.admissions.insert(request_key.to_owned(), receipt.clone());
        Ok(receipt)
    }

    /// Finalizes a previously admitted policy in the sealer's M0 toy world, releasing a receipt costed at the
    /// horizon maximum. Never leaks the secret or a raw cluster seed.
    ///
    /// Before the admission's deadline, and in confirmation before the campaign closed, it refuses 610 and names
    /// only the deadline: a refusal must not depend on the result.
    pub fn finalize(
        &mut self,
        request_key: &str,
        admission_key: &str,
        now_us: i64,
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
        let campaign = self.campaigns.get(&adm.campaign_id).ok_or_else(|| not_committed(&adm.campaign_id))?;
        if now_us < adm.deadline_us || (adm.confirmation && campaign.closed.is_none()) {
            return Err(SealerError::refused(
                RefusalCode::OutcomeUnreleased,
                format!(
                    "no result before {} µs{}",
                    adm.deadline_us,
                    if adm.confirmation { " and before the campaign closes" } else { "" }
                ),
            ));
        }
        let pin = campaign.pin;
        // Deterministic toy scoring driven by sealed HKDF cluster seed + policy digest; seed stays internal.
        // Discovery results are out while the campaign is open, so a confirmation has hidden cases of its own.
        let cluster = if adm.confirmation { "toy-confirmation-0001" } else { "toy-discovery-0001" };
        let cluster_seed = self.derive_cluster_seed(&adm.campaign_id, cluster);
        let mut score_in = Vec::with_capacity(96);
        score_in.extend_from_slice(b"fconc-m0-toy-score-v1\0");
        score_in.extend_from_slice(cluster_seed.as_bytes());
        score_in.extend_from_slice(adm.policy_digest.as_bytes());
        let score_digest = hash_bytes(&score_in);
        let raw_bytes = score_digest.as_bytes();
        let score_quanta = i128::from(
            i64::from_le_bytes([
                raw_bytes[0],
                raw_bytes[1],
                raw_bytes[2],
                raw_bytes[3],
                raw_bytes[4],
                raw_bytes[5],
                raw_bytes[6],
                raw_bytes[7],
            ]) % 100_000,
        );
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
        let mut commit_in = Vec::with_capacity(64);
        commit_in.extend_from_slice(b"fconc-sealer-seed-commit-v1\0");
        commit_in.extend_from_slice(cluster_seed.as_bytes());
        let pin_binding = ReceiptPinBinding {
            core_digest: pin.core_digest,
            spec_digest: pin.spec_digest,
            artifact_digest: adm.policy_digest,
            seed_commitment: hash_bytes(&commit_in),
            closure_digest: pin.closure_digest,
            numeric_profile_digest: pin.numeric_profile_digest,
        };
        let receipt = FinalizationReceipt {
            request_key: request_key.to_owned(),
            admission_key: admission_key.to_owned(),
            campaign_id: adm.campaign_id,
            policy_digest: adm.policy_digest,
            score_quanta,
            charged_cost_us: self.horizon_max_cost_us,
            confirmation: adm.confirmation,
            separation: adm.separation,
            transcript_seq: entry.seq,
            transcript_root: entry.root,
            pin_binding,
        };
        self.latest_us = self.latest_us.max(now_us);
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

fn not_committed(campaign_id: &str) -> SealerError {
    SealerError::refused(RefusalCode::ScoredBeforeCommit, format!("campaign {campaign_id} has not been committed"))
}

fn pin_moved(campaign_id: &str) -> SealerError {
    SealerError::refused(
        RefusalCode::PinMoveInCampaign,
        format!("a pin differs from what campaign {campaign_id} was committed with; close it and commit a new one"),
    )
}

impl SealerStatus {
    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("ok", Json::Bool(true)),
            ("sealer", Json::str(self.separation.status())),
            ("separation", Json::str(self.separation.word())),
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
            ("issued_at_us", ExactInt(i128::from(self.issued_at_us)).to_json()),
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
            ("sealer", Json::str(self.separation.status())),
            ("separation", Json::str(self.separation.word())),
            ("deadline_us", ExactInt(i128::from(self.deadline_us)).to_json()),
            ("transcript_seq", ExactInt(i128::from(self.transcript_seq)).to_json()),
            ("transcript_root", Json::str(&self.transcript_root.to_hex())),
        ])
    }
}

impl FinalizationReceipt {
    /// Canonical JSON projection.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let pin = &self.pin_binding;
        Json::obj(vec![
            ("ok", Json::Bool(true)),
            ("request_key", Json::str(&self.request_key)),
            ("admission_key", Json::str(&self.admission_key)),
            ("campaign_id", Json::str(&self.campaign_id)),
            ("policy_digest", Json::str(&self.policy_digest.to_hex())),
            ("score_quanta", ExactInt(self.score_quanta).to_json()),
            ("charged_cost_us", ExactInt(i128::from(self.charged_cost_us)).to_json()),
            ("confirmation", Json::Bool(self.confirmation)),
            ("sealer", Json::str(self.separation.status())),
            ("separation", Json::str(self.separation.word())),
            ("transcript_seq", ExactInt(i128::from(self.transcript_seq)).to_json()),
            ("transcript_root", Json::str(&self.transcript_root.to_hex())),
            (
                "pin_binding",
                Json::obj(vec![
                    ("core_digest", Json::str(&pin.core_digest.to_hex())),
                    ("spec_digest", Json::str(&pin.spec_digest.to_hex())),
                    ("artifact_digest", Json::str(&pin.artifact_digest.to_hex())),
                    ("seed_commitment", Json::str(&pin.seed_commitment.to_hex())),
                    ("closure_digest", Json::str(&pin.closure_digest.to_hex())),
                    ("numeric_profile_digest", Json::str(&pin.numeric_profile_digest.to_hex())),
                ]),
            ),
        ])
    }
}
