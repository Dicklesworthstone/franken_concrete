//! Source clocks, first-print coverage and scoped absence records (plan section 33).
//!
//! This bounded, std-only model checks supplied metadata for one source reporting cycle.
//! It never authenticates a publisher, a policy registration, an archive or a cited evidence body.
//! A reporting deadline cannot set a publication clock or retire a source. Failed and empty
//! queries cannot establish a true zero. Historical archive coverage survives source retirement.
//! All times and support bounds are exact UTC microseconds; no calendar or host clock is inferred.

use crate::blake3::{ContentHash, hash_domain};
use crate::gaterec::json::Json;
use crate::refusal::RefusalCode;
use crate::time::ConcreteTime;
use crate::units::{Rational, Result, UnitError};
use std::collections::BTreeMap;

const MAX_RECORDS: usize = 4096;

fn clock_error(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::EmptyResultMisclassified, detail)
}
fn archive_error(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::ArchiveOverclaim, detail)
}
fn assertion_error(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::UnscopedAvailabilityClaim, detail)
}
fn valid_label(value: &str) -> bool {
    !value.is_empty() && value.len() <= 512 && value.trim() == value && !value.chars().any(char::is_control)
}

/// A nonempty half-open UTC support or publication window.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct TimeWindow {
    start: ConcreteTime,
    end: ConcreteTime,
}

impl TimeWindow {
    /// Construct [start, end); equal or reversed bounds refuse 276.
    pub fn new(start: ConcreteTime, end: ConcreteTime) -> Result<Self> {
        if start >= end {
            return Err(clock_error("a source window must have increasing bounds"));
        }
        Ok(Self { start, end })
    }
    /// Inclusive start.
    pub const fn start(self) -> ConcreteTime {
        self.start
    }
    /// Exclusive end.
    pub const fn end(self) -> ConcreteTime {
        self.end
    }
    /// Whether all of the requested support lies within this window.
    pub fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }
    /// Whether the two half-open supports have a nonempty intersection.
    pub fn intersects(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}

/// A supplied publication-delay rule fixed before its reporting deadline.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublicationDelayPolicy {
    registered_at: ConcreteTime,
    reporting_deadline: ConcreteTime,
    window: TimeWindow,
    evidence: ContentHash,
}

impl PublicationDelayPolicy {
    /// Freeze the separate publication window and its evidence reference.
    ///
    /// Registration at or after the reporting deadline refuses 276. The publication window
    /// is supplied independently; coincident timestamps alone do not imply conflated clocks.
    pub fn new(
        registered_at: ConcreteTime,
        reporting_deadline: ConcreteTime,
        window: TimeWindow,
        evidence: ContentHash,
    ) -> Result<Self> {
        if registered_at >= reporting_deadline {
            return Err(clock_error("publication-delay policy must be registered before the reporting deadline"));
        }
        Ok(Self { registered_at, reporting_deadline, window, evidence })
    }
    /// Supplied registration time.
    pub const fn registered_at(&self) -> ConcreteTime {
        self.registered_at
    }
    /// Reporting deadline to which the policy belongs.
    pub const fn reporting_deadline(&self) -> ConcreteTime {
        self.reporting_deadline
    }
    /// Independently supplied publication window.
    pub const fn window(&self) -> TimeWindow {
        self.window
    }
    /// Reference to the policy evidence, not proof of external registration.
    pub const fn evidence(&self) -> ContentHash {
        self.evidence
    }
}

/// Five separate clocks for one source reporting cycle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceClocks {
    regulatory_effective: Option<ConcreteTime>,
    reporting_deadline: Option<ConcreteTime>,
    policy: Option<PublicationDelayPolicy>,
    last_successful_fetch: Option<ConcreteTime>,
    observed_release: Option<ConcreteTime>,
}

impl SourceClocks {
    /// Start a cycle. Publication support can come only from the supplied registered policy.
    pub fn new(
        regulatory_effective: Option<ConcreteTime>,
        reporting_deadline: Option<ConcreteTime>,
        policy: Option<PublicationDelayPolicy>,
    ) -> Result<Self> {
        if let Some(policy) = &policy
            && reporting_deadline != Some(policy.reporting_deadline)
        {
            return Err(clock_error("publication policy and source reporting deadline differ"));
        }
        Ok(Self {
            regulatory_effective,
            reporting_deadline,
            policy,
            last_successful_fetch: None,
            observed_release: None,
        })
    }
    /// Regulatory effective date, independent of publication and fetch times.
    pub const fn regulatory_effective(&self) -> Option<ConcreteTime> {
        self.regulatory_effective
    }
    /// Filing deadline; passing it has no automatic lifecycle effect.
    pub const fn reporting_deadline(&self) -> Option<ConcreteTime> {
        self.reporting_deadline
    }
    /// Publication window, absent when no policy has been supplied.
    pub fn expected_publication(&self) -> Option<TimeWindow> {
        self.policy.as_ref().map(PublicationDelayPolicy::window)
    }
    /// Most recent successful query, including a classified missing or withheld response.
    pub const fn last_successful_fetch(&self) -> Option<ConcreteTime> {
        self.last_successful_fetch
    }
    /// First observed publication time for this cycle; never replaced by a later revision.
    pub const fn observed_release(&self) -> Option<ConcreteTime> {
        self.observed_release
    }
}

/// Raw response facts used to classify an intake attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FetchResponse {
    /// HTTP status, or zero when no response was obtained.
    pub status: u16,
    /// The response reports an API error even if its HTTP status is successful.
    pub api_error: bool,
    /// Whether the complete expected response schema was validated.
    pub schema_valid: bool,
    /// Number of returned records; zero alone is not evidence of a true zero.
    pub records: u64,
    /// Evidence explicitly supporting a true zero for this query, if any.
    pub zero_evidence: Option<ContentHash>,
    /// Explicitly supplied withheld status, distinct from an empty result.
    pub withheld: bool,
}

/// Classified fetch result; these variants never imply repeal or retirement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FetchOutcome {
    /// A positive number of source records.
    Records(u64),
    /// An explicit zero supported by a supplied evidence reference.
    TrueZeroRecords {
        /// Reference supporting the zero, not authentication of its content.
        evidence: ContentHash,
    },
    /// No publication was found by this otherwise successful query.
    NotYetPublished,
    /// Transport, HTTP, API or schema failure.
    QueryOrApiFailure {
        /// Original HTTP status, or zero for no response.
        status: u16,
    },
    /// The source says the requested observations are withheld.
    Withheld,
}

impl FetchOutcome {
    /// Failures take precedence over empty bodies, zero evidence and withheld markers.
    pub fn classify(response: FetchResponse) -> Result<Self> {
        if !(200..300).contains(&response.status) || response.api_error || !response.schema_valid {
            return Ok(Self::QueryOrApiFailure { status: response.status });
        }
        if response.withheld {
            if response.records != 0 || response.zero_evidence.is_some() {
                return Err(clock_error("withheld observations cannot simultaneously be records or a true zero"));
            }
            return Ok(Self::Withheld);
        }
        if response.records > 0 {
            if response.zero_evidence.is_some() {
                return Err(clock_error("a nonempty response cannot simultaneously be a true zero"));
            }
            return Ok(Self::Records(response.records));
        }
        Ok(match response.zero_evidence {
            Some(evidence) => Self::TrueZeroRecords { evidence },
            None => Self::NotYetPublished,
        })
    }
}

/// The bounded lifecycle projection implemented by the source-history model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceLifecycle {
    /// No active unavailability or retirement evidence.
    Active,
    /// A failure, withholding or temporary access problem is present.
    AtRisk,
    /// An explicit retirement event applies at the requested as-of time.
    Retired,
}

/// An immutable event retained in the source history.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AvailabilityEvent {
    /// An actual fetch result with a distinct publisher timestamp.
    Fetch {
        /// Classified intake result.
        outcome: FetchOutcome,
        /// Supplied publication time; never the reporting deadline by default.
        published_at: Option<ConcreteTime>,
    },
    /// The observed publisher time was outside the registered publication window.
    LatePublication,
    /// A usable response recovered a temporarily unavailable source.
    Active,
    /// A separate confirmed temporary unavailability event.
    TemporarilyUnavailable {
        /// Supplied evidence reference.
        evidence: ContentHash,
    },
    /// A confirmed access regression, without a claim that the source ceased to exist.
    AccessRegression {
        /// Supplied evidence reference.
        evidence: ContentHash,
    },
    /// Confirmed discontinuation, supplied separately from a fetch result.
    Discontinued {
        /// Supplied confirmation reference.
        evidence: ContentHash,
    },
    /// Confirmed formal repeal; retirement applies at the effective date.
    FormallyRepealed {
        /// Supplied rule citation.
        rule: String,
        /// Effective date, distinct from the event recording time.
        effective: ConcreteTime,
        /// Supplied confirmation reference.
        evidence: ContentHash,
    },
    /// Explicit application of an expired preregistered publication window.
    PublicationWindowExpired {
        /// The policy that authorized this transition.
        policy_evidence: ContentHash,
    },
}

/// An event and the time it entered this history.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AvailabilityRecord {
    /// Supplied recording/capture instant, in nondecreasing history order.
    pub at: ConcreteTime,
    /// Preserved event.
    pub event: AvailabilityEvent,
}

/// Append-only in-memory history for one source reporting cycle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceHistory {
    clocks: SourceClocks,
    records: Vec<AvailabilityRecord>,
}

impl SourceHistory {
    /// Create an empty history from validated clocks.
    pub fn new(clocks: SourceClocks) -> Self {
        Self { clocks, records: Vec::new() }
    }
    /// Current five-clock snapshot.
    pub fn clocks(&self) -> &SourceClocks {
        &self.clocks
    }
    /// Preserved ordered events, including failures and recovery.
    pub fn records(&self) -> &[AvailabilityRecord] {
        &self.records
    }
    fn before_append(&self, at: ConcreteTime, count: usize) -> Result<()> {
        if self.records.last().is_some_and(|last| at < last.at)
            || self.clocks.policy.as_ref().is_some_and(|policy| at < policy.registered_at)
            || self.records.len().saturating_add(count) > MAX_RECORDS
        {
            return Err(clock_error(
                "history requires ordered times after policy registration and at most 4096 records",
            ));
        }
        Ok(())
    }
    fn permanently_retired(&self, at: ConcreteTime) -> bool {
        self.records.iter().filter(|record| record.at <= at).any(|record| match &record.event {
            AvailabilityEvent::Discontinued { .. } => true,
            AvailabilityEvent::FormallyRepealed { effective, .. } => *effective <= at,
            _ => false,
        })
    }
    /// Project only events known at the requested time; future repeal dates do not act early.
    pub fn lifecycle_at(&self, at: ConcreteTime) -> SourceLifecycle {
        if self.permanently_retired(at) {
            return SourceLifecycle::Retired;
        }
        let mut state = SourceLifecycle::Active;
        for record in self.records.iter().filter(|record| record.at <= at) {
            match &record.event {
                AvailabilityEvent::Fetch {
                    outcome: FetchOutcome::Records(_) | FetchOutcome::TrueZeroRecords { .. },
                    ..
                }
                | AvailabilityEvent::Active => state = SourceLifecycle::Active,
                AvailabilityEvent::Fetch {
                    outcome: FetchOutcome::QueryOrApiFailure { .. } | FetchOutcome::Withheld,
                    ..
                }
                | AvailabilityEvent::TemporarilyUnavailable { .. }
                | AvailabilityEvent::AccessRegression { .. }
                    if state != SourceLifecycle::Retired =>
                {
                    state = SourceLifecycle::AtRisk;
                }
                AvailabilityEvent::PublicationWindowExpired { .. } => state = SourceLifecycle::Retired,
                _ => {}
            }
        }
        state
    }
    /// Append a validated fetch atomically. Records and evidenced zeroes require publication time.
    ///
    /// A failed/missing fetch cannot carry an observed release. Once set, this cycle's release
    /// timestamp is immutable. A later revision belongs to another record/cycle.
    pub fn record_fetch(
        &mut self,
        at: ConcreteTime,
        outcome: FetchOutcome,
        published_at: Option<ConcreteTime>,
    ) -> Result<()> {
        let observed = matches!(outcome, FetchOutcome::Records(_) | FetchOutcome::TrueZeroRecords { .. });
        if matches!(outcome, FetchOutcome::Records(0))
            || observed != published_at.is_some()
            || published_at.is_some_and(|published| published > at)
            || self.clocks.observed_release.zip(published_at).is_some_and(|(old, new)| old != new)
        {
            return Err(clock_error("fetch classification, publication time or immutable release identity disagrees"));
        }
        let late = published_at
            .zip(self.clocks.expected_publication())
            .is_some_and(|(published, window)| published >= window.end);
        let recovered =
            observed && !self.permanently_retired(at) && (late || self.lifecycle_at(at) != SourceLifecycle::Active);
        let count = 1 + usize::from(late) + usize::from(recovered);
        self.before_append(at, count)?;
        self.records.push(AvailabilityRecord { at, event: AvailabilityEvent::Fetch { outcome, published_at } });
        if !matches!(outcome, FetchOutcome::QueryOrApiFailure { .. }) {
            self.clocks.last_successful_fetch = Some(at);
        }
        if let Some(published) = published_at {
            self.clocks.observed_release = Some(published);
        }
        if late {
            self.records.push(AvailabilityRecord { at, event: AvailabilityEvent::LatePublication });
        }
        if recovered {
            self.records.push(AvailabilityRecord { at, event: AvailabilityEvent::Active });
        }
        Ok(())
    }
    /// Record a separate availability event. Fetch, recovery and policy-expiry events have dedicated paths.
    ///
    /// The caller supplies confirmation evidence; this function does not verify that evidence.
    pub fn record_confirmed_event(&mut self, at: ConcreteTime, event: AvailabilityEvent) -> Result<()> {
        match &event {
            AvailabilityEvent::TemporarilyUnavailable { .. }
            | AvailabilityEvent::AccessRegression { .. }
            | AvailabilityEvent::Discontinued { .. } => {}
            AvailabilityEvent::FormallyRepealed { rule, .. } if valid_label(rule) => {}
            _ => {
                return Err(clock_error(
                    "event requires its dedicated fetch/policy path or a nonempty repeal citation",
                ));
            }
        }
        self.before_append(at, 1)?;
        self.records.push(AvailabilityRecord { at, event });
        Ok(())
    }
    /// Explicitly apply a registered publication-window expiry; a deadline alone never suffices.
    ///
    /// A later observed publication can recover from this transition, preserving the expiry record.
    /// Confirmed discontinuation or repeal remains retired even if its historical API still works.
    pub fn expire_publication_window(&mut self, at: ConcreteTime) -> Result<()> {
        let policy = self
            .clocks
            .policy
            .as_ref()
            .ok_or_else(|| clock_error("retirement requires a registered publication-delay policy"))?;
        if at < policy.window.end || self.clocks.observed_release.is_some() {
            return Err(clock_error("publication window has not expired or its release was already observed"));
        }
        let policy_evidence = policy.evidence;
        self.before_append(at, 1)?;
        self.records
            .push(AvailabilityRecord { at, event: AvailabilityEvent::PublicationWindowExpired { policy_evidence } });
        Ok(())
    }
}

/// The coverage category of a supplied audited archive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArchiveKind {
    /// Complete first-print coverage over the bounded support.
    AuthenticVintages {
        /// Explicit supported reporting-time interval.
        coverage: TimeWindow,
    },
    /// Bounded support with explicit nonoverlapping missing intervals.
    Partial {
        /// The outer bound; absence of a listed gap never implies unbounded coverage.
        coverage: TimeWindow,
        /// Canonically ordered missing supports.
        gaps: Vec<TimeWindow>,
    },
    /// Prospective collection only; actual captures are still required for a support claim.
    ProspectiveOnly {
        /// Collection start, not evidence that every subsequent release was captured.
        since: ConcreteTime,
    },
}

/// Audited first-print coverage. Evidence references are retained without claiming authentication.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchiveAvailability {
    kind: ArchiveKind,
    audited_at: ConcreteTime,
    evidence: ContentHash,
}

/// A supplied first-print capture; valid support is distinct from publication and capture time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FirstPrintCapture {
    /// Reporting-time support of the captured observations.
    pub support: TimeWindow,
    /// Declared source publication instant.
    pub published_at: ConcreteTime,
    /// Declared capture instant.
    pub captured_at: ConcreteTime,
    /// Explicit first-print marker. False never supports a first-print claim.
    pub first_print: bool,
    /// Original captured-body reference.
    pub evidence: ContentHash,
}

impl ArchiveAvailability {
    /// Validate bounded archive support and freeze its audit reference.
    ///
    /// Partial gaps must be nonempty, inside coverage and nonoverlapping. Their input order
    /// may differ; storage is sorted deterministically. Invalid support refuses 278.
    pub fn new(mut kind: ArchiveKind, audited_at: ConcreteTime, evidence: ContentHash) -> Result<Self> {
        match &mut kind {
            ArchiveKind::AuthenticVintages { coverage } if coverage.end > audited_at => {
                return Err(archive_error("historical archive support cannot extend beyond its audit"));
            }
            ArchiveKind::ProspectiveOnly { since } if *since > audited_at => {
                return Err(archive_error("prospective collection cannot start after its audit"));
            }
            ArchiveKind::AuthenticVintages { .. } | ArchiveKind::ProspectiveOnly { .. } => {}
            ArchiveKind::Partial { coverage, gaps } => {
                if coverage.end > audited_at {
                    return Err(archive_error("historical archive support cannot extend beyond its audit"));
                }
                if gaps.is_empty() || gaps.len() > MAX_RECORDS || gaps.iter().any(|gap| !coverage.contains(*gap)) {
                    return Err(archive_error("partial archive needs bounded, explicit gaps inside its coverage"));
                }
                gaps.sort();
                if gaps.windows(2).any(|pair| pair[0].intersects(pair[1])) {
                    return Err(archive_error("partial archive gaps cannot overlap"));
                }
            }
        }
        Ok(Self { kind, audited_at, evidence })
    }
    /// Validated archive category and support.
    pub fn kind(&self) -> &ArchiveKind {
        &self.kind
    }
    /// Time of the supplied archive audit.
    pub const fn audited_at(&self) -> ConcreteTime {
        self.audited_at
    }
    /// Supplied audit evidence reference.
    pub const fn evidence(&self) -> ContentHash {
        self.evidence
    }
    /// Require first-print support at an as-of time, refusing out-of-bound or gap claims with 278.
    ///
    /// Prospective collection alone never proves coverage: supply an actual first-print capture
    /// covering the requested support, published no earlier than collection start and captured
    /// by the as-of time. These checks authenticate neither the capture nor its first-print marker.
    pub fn require_first_print(
        &self,
        requested: TimeWindow,
        as_of: ConcreteTime,
        capture: Option<FirstPrintCapture>,
    ) -> Result<()> {
        if self.audited_at > as_of || requested.end > as_of {
            return Err(archive_error("archive audit or requested historical support is later than the as-of time"));
        }
        if capture.is_some_and(|capture| {
            !capture.first_print
                || !capture.support.contains(requested)
                || capture.captured_at < capture.published_at
                || capture.captured_at > as_of
        }) {
            return Err(archive_error("supplied capture is revised, mistimed or does not cover the requested support"));
        }
        let covered = match &self.kind {
            ArchiveKind::AuthenticVintages { coverage } => coverage.contains(requested),
            ArchiveKind::Partial { coverage, gaps } => {
                coverage.contains(requested) && !gaps.iter().any(|gap| gap.intersects(requested))
            }
            ArchiveKind::ProspectiveOnly { since } => capture.is_some_and(|capture| {
                capture.first_print
                    && capture.support.contains(requested)
                    && capture.published_at >= *since
                    && capture.captured_at >= capture.published_at
                    && capture.captured_at <= as_of
            }),
        };
        if covered {
            Ok(())
        } else {
            Err(archive_error("requested first-print support is not covered by this archive"))
        }
    }
}

/// The facet to which a scoped availability statement applies.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum CoverageFacet {
    /// Facility or source identity.
    Identity,
    /// Production capacity.
    Capacity,
    /// Realized production observations.
    RealizedProduction,
    /// Material or trade flows.
    Flows,
    /// Ownership and operating status.
    OwnershipStatus,
}

impl CoverageFacet {
    /// Stable canonical label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Identity => "Identity",
            Self::Capacity => "Capacity",
            Self::RealizedProduction => "RealizedProduction",
            Self::Flows => "Flows",
            Self::OwnershipStatus => "OwnershipStatus",
        }
    }
}

/// A catalog-scoped assertion, never a universal claim about what exists.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AvailabilityClaim {
    /// The named search found no comprehensive series.
    NoComprehensiveSeriesFound,
    /// The named search found this positive number of sparse observations.
    SparseOnly(u64),
    /// The named catalog includes an available series.
    SeriesAvailable,
}

/// Required scope and lineage of an availability assertion.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AvailabilityAssertionSpec {
    /// Source/catalog scope label.
    pub source: String,
    /// The specific coverage facet.
    pub facet: CoverageFacet,
    /// Catalog-scoped claim.
    pub claim: AvailabilityClaim,
    /// Digest of the searched catalog.
    pub catalog_digest: ContentHash,
    /// Search instant.
    pub searched_at: ConcreteTime,
    /// Explicit exclusions; an empty list means no declared exclusions.
    pub exclusions: Vec<String>,
    /// Exact facet coverage fraction in [0, 1].
    pub coverage: Rational,
    /// Previous current assertion for this source and facet, if one exists.
    pub supersedes: Option<ContentHash>,
}

/// Frozen canonical assertion and its identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AvailabilityAssertion {
    spec: AvailabilityAssertionSpec,
    bytes: Vec<u8>,
    digest: ContentHash,
}

impl AvailabilityAssertion {
    /// Immutable source facts, scope and predecessor.
    pub fn spec(&self) -> &AvailabilityAssertionSpec {
        &self.spec
    }
    /// Canonical UTF-8 JSON bytes; all exact counts and times are strings.
    pub fn canonical_bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// Domain-separated BLAKE3 identity of the canonical statement.
    pub const fn digest(&self) -> ContentHash {
        self.digest
    }
}

fn assertion_bytes(spec: &AvailabilityAssertionSpec) -> Vec<u8> {
    let (claim, count) = match spec.claim {
        AvailabilityClaim::NoComprehensiveSeriesFound => ("NoComprehensiveSeriesFound", Json::Null),
        AvailabilityClaim::SparseOnly(n) => ("SparseOnly", Json::str(&n.to_string())),
        AvailabilityClaim::SeriesAvailable => ("SeriesAvailable", Json::Null),
    };
    Json::obj(vec![
        ("schema", Json::str("fconc.source-availability-assertion.v1")),
        ("source", Json::str(&spec.source)),
        ("facet", Json::str(spec.facet.as_str())),
        ("claim", Json::str(claim)),
        ("count", count),
        ("catalog_digest", Json::str(&spec.catalog_digest.to_hex())),
        ("searched_at_us", Json::str(&spec.searched_at.micros().to_string())),
        ("exclusions", Json::Arr(spec.exclusions.iter().map(|value| Json::str(value)).collect())),
        (
            "coverage",
            Json::obj(vec![
                ("numerator", Json::str(&spec.coverage.num().to_string())),
                ("denominator", Json::str(&spec.coverage.den().to_string())),
            ]),
        ),
        ("supersedes", spec.supersedes.map_or(Json::Null, |digest| Json::str(&digest.to_hex()))),
    ])
    .encode()
    .into_bytes()
}

/// Append-only scoped assertion log. Historical bytes never change when the catalog changes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AvailabilityAssertions {
    records: Vec<AvailabilityAssertion>,
    heads: BTreeMap<(String, CoverageFacet), ContentHash>,
}

impl AvailabilityAssertions {
    /// Append a complete statement or return the identity of an exact existing retry.
    ///
    /// Missing/invalid scope, altered predecessor, backward search time or invalid coverage refuses
    /// 277 without modifying history. Supersession is confined to one source and one facet.
    pub fn append(&mut self, spec: AvailabilityAssertionSpec) -> Result<ContentHash> {
        if !valid_label(&spec.source)
            || spec.exclusions.len() > MAX_RECORDS
            || spec.exclusions.iter().any(|value| !valid_label(value))
            || !(Rational::ZERO..=Rational::ONE).contains(&spec.coverage)
            || matches!(spec.claim, AvailabilityClaim::SparseOnly(0))
        {
            return Err(assertion_error(
                "availability assertion needs source/facet scope, explicit exclusions and valid coverage",
            ));
        }
        let bytes = assertion_bytes(&spec);
        let digest = hash_domain("org.frankenconcrete.source-availability.assertion.v1", &bytes);
        if self.records.iter().any(|record| record.digest == digest && record.bytes == bytes) {
            return Ok(digest);
        }
        let key = (spec.source.clone(), spec.facet);
        if spec.supersedes != self.heads.get(&key).copied() || self.records.len() >= MAX_RECORDS {
            return Err(assertion_error("assertion must supersede its current source/facet head within the log limit"));
        }
        if let Some(previous) = spec.supersedes
            && self
                .records
                .iter()
                .find(|record| record.digest == previous)
                .is_some_and(|record| spec.searched_at < record.spec.searched_at)
        {
            return Err(assertion_error("a superseding search cannot precede the search it replaces"));
        }
        self.records.push(AvailabilityAssertion { spec, bytes, digest });
        self.heads.insert(key, digest);
        Ok(digest)
    }
    /// Historical assertions in original append order.
    pub fn records(&self) -> &[AvailabilityAssertion] {
        &self.records
    }
    /// Current assertion for exactly the supplied source and facet.
    pub fn latest(&self, source: &str, facet: CoverageFacet) -> Option<&AvailabilityAssertion> {
        let digest = self.heads.get(&(source.to_owned(), facet))?;
        self.records.iter().find(|record| &record.digest == digest)
    }
}
