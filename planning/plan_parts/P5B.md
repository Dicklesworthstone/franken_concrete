## 33. The public-data lane: sources, mirrors, first-print archive, per-operation source rights, confidentiality and CBI

### 33.1 Ownership, scope and verified base rates

The public-data lane (`fconc-mirror` and `fconc-ingest`, permanently isolated in the `ingest` closure; Spine §S8,
ADJ §3) owns the capture, cryptographic snapshotting, licence screening, confidentiality typing, first-print
archiving and pre-publication forecast tape for all US and Canadian public datasets. It serves three program
decisions: (1) preserving decaying federal and provincial records before access regimes close (`ADR-DATA-04`); (2)
supplying licence-clean, provenance-complete exchange files (`FMT-SNAP-1`) into `main` without ever linking network
or ingestion code into the scored core (`INV-P4`, `INV-P7`); and (3) operating Track 2 (`CementSpine-0`), the Day-1
prospective public forecast tape that starts the calendar clock for real-world scoring (`ADJ R-07`, `C080`
VERIFIED).

Verified base rates across the 198-row US and Canadian catalog (`planning/research/R6_public_data_catalog.csv`,
audited by `planning/brenner/deliverables/scripts/b5_empirical_probes.py`; FACT):

- **Catalog census.** 198 datasets across 14 source families (`Appendix E`): 188 verified live or by SHA-256 sample
  (`verified=Y`), 10 unverified gaps (`verified=N`, `R6:31`); 95 facility/point, 98 aggregate/regional, 5
  counts-only.
- **No comprehensive, freely accessible plant-level cement or clinker production series was found in the audited
  198-row catalog as of 2026-11-28** (`E298`, `C031` VERIFIED for that catalog; scope: the US and Canadian public
  sources of `R6_public_data_catalog.csv`; exclusions: paid ACA data and individual owner filings, permits and
  grant records outside the catalog) (GPR R17, A17; IR-20). USGS publishes districts only (`E225`); GHGRP Subpart H
  clinker and cement production are CBI (`E275`) and RY2024 is unpublished (`E273`); MSHA metal/nonmetal operators
  do not report tonnage (`COAL_PRODUCTION = 0` in all 1,853 active cement rows, `E281`, `E302`); StatCan cement
  tonnage ended in 2017–2018 (`E319`); the ACA *Plant Information Summary* is paid (`E325`). The statement is an
  `AvailabilityAssertion` (`ADR-DATA-08`), not a claim that no public plant observation exists: sparse dated plant
  observations in owner filings or records enter through the normal evidence contract (`ADR-TWIN-03`), and permits
  or grants give permitted or planned capacity, never realized output.
- **Active 2025–2027 access decay** (`E269–E273`, `E315–E318`, FACT): Census Data API requires a key since
  2026-05-12 (unkeyed requests redirect HTTP 302); `bls.gov` returns HTTP 403 to generic clients (BLS API v1/v2 and
  FRED succeed); HIFLD Open terminated 2025-08-26; legacy USGS NWIS WaterServices shuts permanently 2027-02-22
  (throttled now, outages from Jan 2027); Overture Maps deletes releases after ~60 days; GHGRP Subpart H RY2024
  returns `[]`, and Subpart H faces proposed removal (`90 FR 44591`). The RY2025 **reporting deadline** is
  2027-03-10 (`91 FR 65112`; FACT[U] (GPR Part VII: EPA GHGRP and the 2026-10-14 Federal Register rule)). It is a
  filing deadline, not a release date, so an empty `[]` after it is `NotYetPublished` until the registered
  publication window closes (`ADR-DATA-07`, `INV-DATA-6`; GPR A17).
- **First prints cannot be reconstructed from latest pulls** (`C080` VERIFIED, `P02/ppi_statcan_rho.out`): every
  Jan–Sep 2026 StatCan `23-10-0216` point carries `releaseTime = 2026-11-27T08:30`; BLS PPI revises for 4 months
  (`footnote P`, `E228`); Census C30 revises two prior months; USGS MIS posts ~75 days after month end with no
  release calendar and carries prior-month revisions (`E209`, `E329`). Each source therefore carries an
  `ArchiveAvailability` record (P2 §10.7 owns the gate; GPR EM-11; IR-19): authentic archived vintages are used
  where they exist, and a missing archive narrows the evidence label without halting the lane.
- **Licence and disclosure constraints** (`E310`, `E318`, `E326`, `C036–C037` VERIFIED): 138 US federal
  public-domain rows (`T1`), 22 open-attribution/CC0 rows (`T2-OPEN`), 30 unratified
  public-record/provincial/directory rows (`T2-REVIEW`), 2 ODbL share-alike rows (`T3`: OSM, Overture
  buildings/transport), and 6 restricted/paid/copyright rows (`T4`, including EC3 which bans commercial use,
  caching for reuse and redistribution). QCEW suppresses 298/309 cement and 1,828/2,111 ready-mix (86.6%) private
  county rows (`E310`). Because FrankenSim's `matdb` compiler checks only `redistribution = permitted` and admitted
  two `CC BY-NC-ND 4.0` packs (`C036`), FrankenConcrete owns its own licence screen (`C037`). The five tiers are a
  catalog summary computed from a per-operation rights matrix and an accumulated obligation set; confidentiality is
  tracked separately in P2 §7's `ConfLabel` (`ADR-DATA-02`, `INV-DATA-2`; GPR A16; IR-15).
- **Real-lane power reality** (`ADJ R-07`, `X4 A2–A4`, `C028–C029`, `C076–C081`): public lanes cannot confirm
  company-level management skill inside 24–36 months (`C028` VERIFIED, `C029` PARTIALLY_SUPPORTED). `RL-CON-01`
  (USGS T1a+T4) and `RL-CON-02` (USGS `T2a+T2b` combined) are the highest-density public physical lanes, but
  `n_eff` estimates rest on `T = 8` YoY months and MUST be reported as intervals (`RL-CON-01`: `73–165` per 24
  months; `RL-CON-02`: `104–244`, recession stress `40–60`; `X4` Appendix A `x4_checks.py`, `P02` `C077`:
  `30–311/yr`, mid `84/yr`). `n_eff` is a descriptive and planning equivalent only; confirmatory inference is
  covariance-aware (HAC, block bootstrap, Diebold–Mariano or Giacomini–White on the loss-differential vector;
  IR-19). Scoring USGS `T2a` alone fails because Type IL conversion cut `T2a`'s share from 46.1% (Jan 2025) to
  41.2% (Aug 2026), yielding a spurious `r = −0.3045` vs `T1a`; summing `T2a + T2b` restores `r_MoM = +0.9954` and
  `r_YoY = +0.9337` (`b5_verify_twin_and_lanes.py`).

### 33.2 Verdicts on method

| Candidate | Verdict | Role in FrankenConcrete | Anchors |
|---|---|---|---|
| Public-data mirror & twin as sole M0–M1 wedge (`H-B5-A`, `bb-ooq`) | **KILL** | Killed as sole wedge (cannot test dispatch/overdesign/refractory exploits or power skill inside 12 mo); its mirror and ledger discipline survive in Track 2. | B5 T2–T3; X4 §4; ADJ §5 |
| Defer public mirror & tape to M2/M4 (`H-B5-B`, `bb-ykn`) | **DOWNGRADE** | Rejected for data lane: M2 start forfeits >55% of 24-month USGS resolutions (`21.5 → 9.5` mo) and loses pre-sunset federal endpoints. | B5 T1, T3; X4 A3; ADJ R-07 |
| Dual-track `CementSpine-0` mirror + Day-1 tape (`H-B5-E`, `bb-3kl`) | **SURVIVE (amended)** | Adopted as Track 2: Week-1 CAS mirror, permanent `ingest` closure, per-operation rights firewall (tiers a summary column), pre-ledger Day-1 tape, interval `n_eff`, `GATE-DATA-RHO-01`. | ADJ R-07, A-11; X4 A2–A4; C049, C080 |
| Split ER/capacity compile out of M0–M1 (`H-B5-D`, `bb-d40` / `D′`) | **OPEN (time-boxed)** | Armed via `KILL-WEDGE-SPLIT` (2-week Month-4 time-box): if FRS+MSHA census exceeds it, ER/capacity move to M2 while mirror, types and tape stay in M0. | ADJ §5, A-11; X4 §4 |
| Rely on `matdb` compiler for licence screening | **KILL** | Replaced by `fconc-materials::licence_screen` + the `fconc-ingest` provenance-DAG firewall over per-operation `SourceRights` and `LicenceObligations` (`ADR-DATA-02`); tiers `T1`–`T4` are a summary column. | C036–C037 VERIFIED; B5 ADR-DATA-01 |
| Letting & SCM source-event tape (`IW-11`) | **ADOPT (bounded)** | Adds `RL-CON-BID-01`, `RL-CON-AML-01`, `RL-CON-ASH-01` to Day-1 tape with 12-month `n_eff < 30` drop falsifier. | IW-11; E304, E324; R6:310 |
| Latest-vintage pull / `T2a`-only / pooled `RL-CON-01+02` | **KILL** | Forbidden by `INV-DATA-1..4`: first-print archive mandatory, `T2a+T2b` combined mandatory, never pool correlated lanes without measured covariance. | C078, C080, C087; B5 T3; X4 §3 |
| One-chain licence taint (`CleanT1 < … < TenantPrivate`) | **AMEND** | Replaced by an accumulated obligation set plus a per-operation rights matrix; confidentiality moves to `ConfLabel`; Unknown rights stay Unknown; NC is a purpose restriction, so internal commercial analysis is not "internal Sim" (`INV-DATA-2`). | GPR A16; IR-15, IR-20; C036–C037 |
| Ten-year first-print preflight at Month 3 | **AMEND** | `ArchiveAvailability` per source; authentic vintages where they exist, revised series only as exploratory sensitivity, witnessed prospective evaluation from Day 1 (`GATE-DATA-RHO-01`, owned by P2 §10.7). | GPR EM-11; IR-19; C080 |
| Empty array after a filing deadline read as retirement | **KILL** | Forbidden: five separate source clocks plus a typed `FetchOutcome`; retirement only on a confirmed event or a registered publication-delay policy (`ADR-DATA-07`, `INV-DATA-6`). | GPR A17, R18; E269–E273 |
| Unscoped negative availability claims | **KILL** | Every "not available" statement is an `AvailabilityAssertion` scoped to facet, catalog digest, search date and exclusions (`ADR-DATA-08`, `INV-DATA-7`). | GPR R17; E298; C031 |

### 33.3 Decisions

- **`ADR-DATA-01` — Permanent two-crate `ingest` closure (`fconc-mirror`, `fconc-ingest`) with file-exchange
  boundary.** `fconc-mirror` (non-agent capture binary) and `fconc-ingest` (parsers, licence firewall, ER linker,
  lane normalizer) live permanently outside `main` (Spine §S8; X2 premise 5; ADJ §3). Separating `ingest` provides
  a credential, network and trust boundary from M0 onward even if `H-FSQL-GIT` converges `fsqlite` onto `asupersync
  =0.7.0`. Data crosses into `main` strictly as signed, content-addressed `FMT-SNAP-1` exchange bundles verified
  offline by `fconc-verify`.
- **`ADR-DATA-02` — Per-operation rights matrix and accumulated obligations, summarized as tiers `T1`, `T2-OPEN` /
  `T2-REVIEW`, `T3-ODBL`, `T4-RESTRICTED`, with a custom screen (GPR A16; IR-15, IR-20).** Every ingested byte
  stream receives an immutable `SourceRights` record at mirror capture from `registries/sources.toml`: a right
  (`Granted`, `GrantedWith{obligations}`, `Denied`, `RequiresPermission` or `Unknown`) for each of nine operations
  (access, internal analysis, commercial analysis, adaptation, caching for reuse, source redistribution,
  produced-work publication, database redistribution, derived-database redistribution) and the work kind the terms
  distinguish (database, derived database, collective database, produced work). Derived artifacts carry
  `LicenceObligations`: the union of every ancestor's obligations, which is never dropped, and a per-operation meet
  of rights. Confidentiality is not a licence obligation; it travels in P2 §7's product `ConfLabel` (IR-15). Why:
  a one-chain maximum loses independent obligations, since one output can need attribution, carry ODbL terms and
  be contractually restricted at once. The tiers remain the catalog's summary column (Appendix F) and no guard
  reads them. `T1` (138 US federal PD rows) and verified `T2-OPEN` (22 Canadian/CC0 rows) grant redistribution
  with generated `NOTICE` attribution. `T2-REVIEW` (30 state/provincial/association rows) holds `Unknown` for every
  operation beyond access and internal analysis until `terms_sha256` is ratified. `T3-ODBL` (2 rows: OSM, Overture
  buildings/transport) attaches `ShareAlike{ODbL-1.0, DerivedDatabase}`, so it can never join a non-ODbL derived
  database; a produced work reaches its own ODbL produced-work analysis rather than an undifferentiated ban
  (FACT[U] (GPR A16: ODbL 1.0; Overture attribution guidance)). `T4-RESTRICTED` (6 rows, notably EC3, ACA, ACAA,
  NRMCA EPD, CAC) takes each source's own grant per operation: EC3's terms deny caching for reuse and
  redistribution (`E318`), but "paid" or "restricted" does not imply no-cache in general (`E326`, `C036–C037`).
  NonCommercial is a purpose restriction: commercial optimization run internally is still commercial, so a
  `CC BY-NC-ND` source is refused for commercial analysis unless a separate recorded permission covers it, and
  "internal Sim" is no exemption. NoDerivatives forbids sharing adapted material, not every private adaptation
  (FACT[U] (GPR A16: CC BY-NC-ND 4.0 legal code)). Unknown rights stay `Unknown`; they are never replaced by a more
  restrictive but unrelated label. Nothing here is legal advice (`ADJ R-04`).
- **`ADR-DATA-03` — First-print CAS archive with separated reporting, refresh and availability timestamps, plus
  `ArchiveAvailability`.** Every capture records raw bytes, BLAKE3/SHA-256 digest, HTTP `Last-Modified` / `ETag`
  (`refreshed_at`), publisher data period (`valid_period`), publisher posting timestamp (`published_at`), and
  capture time (`recorded_at`), satisfying `E297` ("keep reporting dates separate from database-refresh dates") and
  `C080`. Missing snapshots refuse with `FCONC-REF-272` (exit 8) and NEVER substitute in-code stand-ins (mining
  Round-7 lesson, `E041–E042`). Each source also carries an `ArchiveAvailability` (`AuthenticVintages{from,
  archive}`, `Partial{gaps}` or `ProspectiveOnly{since}`) from a dated per-source audit with hashed evidence. P5B
  §33.4 owns the type and P2 §10 reads it without a copy (GPR EM-11; IR-19). Authentic vintages may
  come from the publisher's dated release files or a third-party vintage archive whose provenance is hashed; a
  revised series is never relabelled as a first print. Newly captured vintages keep their original hashes and
  information cutoff.
- **`ADR-DATA-04` — Access-shift hardening for 2025–2027 endpoint churn.** `registries/sources.toml` codifies
  operational rules: Census API keys read from per-operator env `FCONC_CENSUS_KEY` with bulk `www2.census.gov` CSVs
  as keyless primary (`E315`); BLS read only via `api.bls.gov` v1/v2 or official FRED mirrors (`E317`); HIFLD
  banned live and tagged `HindcastOnly` (`E317`); `USGS-18` legacy NWIS marked `Forbidden` in favor of `USGS-17`
  Water Data OGC API before the 2027-02-22 shutdown (`E316`); Overture mirrored before 60-day expiry (`E317`);
  MSHA/ECHO/FRS polled weekly and the USGS cement page polled daily (`E329`).
  *In force on 2026-12-27:* Census files are fetched without a key and producer prices through `api.bls.gov`. The
  check on the captured files allows no address of NWIS or HIFLD, and none with a user name or a key in it. Overture
  is not used, so nothing of it expires. The forecast lanes' calendar says what is polled and when.
- **`ADR-DATA-05` — Typed confidentiality, disclosure suppression and CBI preservation.** Disclosure-suppressed
  cells (`QCEW` `"N"`, `CBP` noise flags `G`/`H`, Economic Census `(D)`, USGS `"W"`, StatCan `..`/`x`/null, EIA
  MECS `"W"`) and statutory CBI fields (`GHGRP` clinker/cement tonnage and emission factors, STB confidential
  waybill, USACE terminal WCSC) MUST decode into `KnowledgeState::Redacted` or `NotObservable` with
  `AbsenceClass::MissingNotAtRandom` (`E275`, `E310`). Imputing any suppressed or CBI cell into an `Observed`
  numeric field is a domain-law refusal (`FCONC-REF-258`).
- **`ADR-DATA-06` — Day-1 pre-ledger forecast tape (`RL-CON-01..08` plus `IW-11` letting/SCM lanes).** Because
  `fconc-ledger` closes at M0 (Month 3), prospective registration starts in Week 1 via a deterministic JSONL
  pre-ledger (`FMT-PRELEDGER-1`, §10.5; IR-08: lane, target period, predictive quantiles, forecaster version
  digest, input snapshot digests, SHA-256 and external timestamp witness per `E087`, `X4 A3`), imported losslessly
  into `fconc-ledger` at M0. Day-1 forecasters are scripted statistical models; agent forecasters of any family
  register the same way (IR-13). Every lane separates national-cycle and share estimands (`C078`, `C087`),
  reports `n_eff` per forecaster version as an interval and as a planning equivalent only (`ADJ R-07`; IR-19), and
  commits one preregistered test with α-split FWER (`X4 A4`). Fixed-`n` single look is the default; another
  preregistered design is admitted when it wins on expected time-to-decision at equal validity, and the `~2.1×`
  anytime-valid factor is `C081`'s measured fixture result with its exact setup, not a theorem (GPR EM-26; IR-19).
  A `LearningProtocol` separates build version, forecasting protocol, update rule and estimand: a
  documentation-only build change keeps the evidence, and an unregistered target or model change resets it (P2 §10;
  IR-19).
- **`ADR-DATA-07` — Five source clocks and a typed availability-event classifier (GPR A17, R18; IR-20).** Every
  source carries `SourceClocks`: regulatory-effective, reporting-deadline, expected-publication window,
  last-successful-fetch and observed-release. Every fetch yields a `FetchOutcome` (`Records`, `TrueZeroRecords`
  with evidence, `NotYetPublished`, `QueryOrApiFailure`, `Withheld`), and every lifecycle change is one
  `AvailabilityEvent` (`TemporarilyUnavailable`, `LatePublication`, `AccessRegression`, `Discontinued`,
  `FormallyRepealed{rule, effective}`). The expected-publication window comes from a `PublicationDelayPolicy`
  registered before the reporting deadline, estimated from archived deadline→release intervals (`OPEN-DATA-PUBLAG`).
  Why: the plan's own GHGRP model has a 10–17-month publication lag, so an empty array just after the 2027-03-10
  filing deadline is evidence of nothing; a query or API failure is not a true zero; and a postponed release is
  neither a repeal nor a physics failure. Retirement follows only a confirmed `Discontinued` or `FormallyRepealed`
  event, or expiry of the registered window. **Registered clock (P3C X13):** `EPA-09` (GHGRP Subpart H) carries
  `reporting_deadline = 2027-03-10` for RY2025 (P3C §23.1; `91 FR 65112`, interim final rule of 2026-10-14). That
  date fills only the reporting-deadline clock. It is never copied into `expected_publication`, never a retirement
  or repeal date, and never a lane cutoff (`FX-DATA-CLOCK-05`, `FCONC-REF-276`).
- **`ADR-DATA-08` — Scoped availability assertions and per-facet coverage statistics (GPR R17; IR-20).** A negative
  data-availability claim is an `AvailabilityAssertion {facet, claim, catalog_digest, searched_at, exclusions}`.
  Facets are separate: identities, capacity, realized production, flows and ownership/status. Each facet keeps its
  own coverage statistic, such as linked plants over the census, plants with a verified capacity disclosure, or
  plant-periods with a verified production observation. A catalog update appends a superseding assertion and never
  rewrites historical evidence. Why: a finite audited catalog supports "no comprehensive free series found as of
  <date>", not "no public observation exists"; sparse dated disclosures remain useful validation anchors when their
  selection bias and definition mismatch are recorded rather than ignored.

### 33.4 Types and interfaces (`DESIGN`)

Types live in `fconc-wire::exchange` (records and snapshots) and `fconc-ledger::forecast_registry` (the
data-lane fields of P2 §10.4's one `LaneStatus`, IR-08), with zero `Cx` and std-only (`INV-P5`).

```rust
// DESIGN — fconc-wire::exchange (FMT-SNAP-1, FMT-PRELEDGER-1); LaneStatus fields in fconc-ledger::forecast_registry
pub enum LicenceTier { T1PublicDomain, T2OpenAttribution, T2ReviewPending, T3ShareAlikeOdbl, T4Restricted }
// ^ catalog summary only, computed from SourceRights for Appendix F; no guard reads it (GPR A16)

pub enum Operation {                            // per-operation rights (GPR A16; IR-20); FMT-SUITE-1 versioned
    Access, InternalAnalysis, CommercialAnalysis, Adaptation, CacheForReuse, RedistributeSource,
    PublishProducedWork, RedistributeDatabase, RedistributeDerivedDatabase,
}
pub enum WorkKind { SourceMaterial, Database, DerivedDatabase, CollectiveDatabase, ProducedWork }
pub enum Right {                        // per-operation meet: Denied < Unknown < RequiresPermission < Granted*
    Granted, GrantedWith(BTreeSet<Obligation>), RequiresPermission { grant: Option<PermissionGrantId> },
    Unknown,                                    // never silently replaced by Denied or by a tier label
    Denied { basis: TermsLocator },
}
pub enum Obligation {                           // accumulated as a set over every ancestor; never dropped
    Attribution { notice: Digest32 }, ShareAlike { licence: SpdxId, scope: WorkKind }, NonCommercialPurpose,
    NoSharedAdaptation, CacheLimit { max_age: Span }, KeyHolderOnly { env: String },
    ContractualUse { contract: Digest32 }, KeepNotice { text: Digest32 },
}
pub struct SourceRights { pub matrix: BTreeMap<Operation, Right>, pub work_kind: WorkKind,
                          pub terms_sha256: Option<[u8; 32]> } // Unknown beyond Access until terms are hashed
pub struct LicenceObligations {                 // replaces the one-chain LicenceTaint (retired, GPR A16)
    pub obligations: BTreeSet<(SourceId, Obligation)>, // union over provenance ancestors
    pub rights: BTreeMap<Operation, Right>,            // meet over provenance ancestors
}   // confidentiality is NOT here: P2 §7's product ConfLabel {compartments, restrictions, provenance} (IR-15)

pub struct SourceClocks {                       // five separate clocks (GPR A17; IR-20)
    pub regulatory_effective: Option<ConcreteTime>, // a final rule's effective date
    pub reporting_deadline: Option<ConcreteTime>,   // e.g. GHGRP RY2025 2027-03-10 (FACT[U], GPR Part VII)
    pub expected_publication: Option<Window>,       // from a PublicationDelayPolicy registered before the deadline
    pub last_successful_fetch: Option<ConcreteTime>,
    pub observed_release: Option<ConcreteTime>,
}
pub enum FetchOutcome { Records(u64), TrueZeroRecords { evidence: Digest32 }, NotYetPublished,
                        QueryOrApiFailure { status: u16 }, Withheld }
pub enum AvailabilityEvent { TemporarilyUnavailable, LatePublication, AccessRegression, Discontinued,
                             FormallyRepealed { rule: FrCitation, effective: ConcreteTime } }
pub enum ArchiveAvailability {                  // per source (GPR EM-11; IR-19); P2 §10 reads it, no copy
    AuthenticVintages { from: PeriodSpan, archive: ArchiveSource }, Partial { gaps: Vec<PeriodSpan> },
    ProspectiveOnly { since: ConcreteTime },
}                                               // audit date and hashed evidence: SourceEntry.archive_audit
pub struct AvailabilityAssertion {              // scoped negative claims (GPR R17; IR-20)
    pub facet: CoverageFacet,                   // Identity | Capacity | RealizedProduction | Flows | OwnershipStatus
    pub claim: AvailabilityClaim,               // NoComprehensiveSeriesFound | SparseOnly { n } | SeriesAvailable
    pub catalog_digest: Digest32, pub searched_at: ConcreteTime, pub exclusions: Vec<String>,
    pub coverage: Ratio,                        // facet coverage statistic, e.g. linked plants / census
    pub supersedes: Option<Digest32>,           // append-only; never rewrites historical evidence
}

pub struct SourceEntry {
    pub source_id: SourceId,                    // e.g. "USGS-01", "EPA-09", "CA-10"
    pub family: SourceFamily,                   // 14 families matching R6_public_data_catalog.csv
    pub tier: LicenceTier,                      // summary column, derived from `rights`
    pub spdx_or_terms: String,                  // checked by fconc-materials::licence_screen (C037)
    pub rights: SourceRights,                   // replaces commercial_ok / derivative_ok / cache_for_reuse_ok
    pub clocks: SourceClocks,
    pub archive: ArchiveAvailability,
    pub archive_audit: (ConcreteTime, Digest32), // when and on what hashed evidence the archive was audited
    pub status: SourceLifecycle,                // Active | AtRisk | Deprecated | Forbidden | HindcastOnly | Retired
    pub credential_env: Option<String>,         // per-operator key env var; never committed
}

pub struct SnapshotRecord {                     // FMT-SNAP-1 wire exchange record (ingest -> main)
    pub snapshot_id: Digest32,                  // BLAKE3 of canonical metadata + raw_sha256
    pub source_id: SourceId,
    pub provenance_cluster: ProvenanceClusterId, // one original disclosure, however many distributors (GPR A04)
    pub raw_sha256: [u8; 32],
    pub raw_bytes_len: u64,
    pub valid_period: PeriodSpan,               // publisher's reporting period (E297)
    pub published_at: Option<ConcreteTime>,     // publisher's first-print timestamp
    pub refreshed_at: Option<ConcreteTime>,     // HTTP Last-Modified / file refresh time (E297)
    pub recorded_at: ConcreteTime,              // mirror capture time
    pub is_first_print: bool,                   // true iff captured before first revision
    pub fetch: FetchOutcome,                    // an empty body is classified, never assumed zero
    pub obligations: LicenceObligations,
    pub conf: ConfLabel,                        // P2 §7 (IR-15)
    pub external_witness: Option<TimestampWitness>, // RFC-3161 / transparency log proof (E087)
}

pub enum CellValue<T> {
    Observed(T),
    Preliminary { value: T, revision_window_months: u8 }, // e.g. BLS PPI 4 mo (E228)
    Suppressed { code: String, state: KnowledgeState },   // QCEW "N", USGS "W", StatCan "x" -> Redacted
    CbiWithheld { rule_ref: String },                     // 40 CFR 98.86 -> NotObservable (E275)
}

// The data-lane fields of P2 §10.4's `LaneStatus` (IR-08). P2 owns the type and its other fields (lane,
// protocol, archive, rho_basis, n_eff_planning, n_req, alpha_i, test, test_family, delta_min, counted, late,
// next_cutoff, verdict, futility, size_receipt; the Day-1 registration fixes futility, the FutilityRule or None,
// and size_receipt, the FX-INF-NULL-01 run; IR-28 G09); §33.4 owns these, carried in the same struct. No wrapper
// type exists (IR-27 F13).
//  pub estimand_part: EstimandPart,      // NationalCycle | DistrictShare | ItemPrice | SourceEvent
//  pub forecaster_version: Digest32,     // n_eff tracked per version (X4 A3)
//  pub k_units: u32,
//  pub rho_d_ci: IntervalF64,            // measured on loss differentials, not raw rho_e (C077/X4 A2)
//  pub phi_d_ci: IntervalF64,            // serial AR(1) CI; data set named by rho_basis
//  pub mde_24m_sd: IntervalF64,
//  pub source_state: SourceLifecycle,    // AtRisk / Retired on a lane source never edits verdict
```

### 33.5 Invariants and guards

- **`INV-DATA-1` (Register-before-resolve & first-print integrity, `INV-P4`, `C080`):** Every real-lane
  registration MUST satisfy `recorded_at < outcome.published_at`, cite only input `SnapshotRecord` digests with
  `published_at < recorded_at`, and carry an external timestamp witness (`GATE-ANCHOR-01`). Backfills are tagged
  `HindcastOnly` and barred from skill receipts.
- **`INV-DATA-2` (Accumulated obligations and per-operation rights, `G-DATA-LIC`, `G-DATA-ODBL`, `G-DATA-PRIV`;
  GPR A16; IR-20):** Across every provenance edge, `LicenceObligations.obligations` is the union of the ancestors'
  obligation sets and `rights` is the per-operation meet of their rights (`Denied < Unknown < RequiresPermission <
  Granted`). An operation runs only if its met right is `Granted` or `GrantedWith`, or `RequiresPermission` with a
  recorded grant; `Unknown` refuses that operation (`FCONC-REF-275`) and nothing else. An export tagged
  `PublicFixture` or `GymBundle` needs `RedistributeSource` or `RedistributeDatabase` (or
  `RedistributeDerivedDatabase` for derived databases) granted for every ancestor, and must carry every inherited
  obligation in its `NOTICE` (`FCONC-REF-274`). A `ShareAlike{ODbL}` ancestor blocks a non-ODbL derived-database
  export (`FCONC-REF-254`) but is evaluated for produced works under `PublishProducedWork`. Confidentiality flows
  are checked separately against P2 §7's `ConfLabel`, so a `Tenant(t)` compartment refuses a public export with
  P2's `FCONC-REF-211` (a `Cbi{source}` field exposed: P2's `212`) whatever the licence says (`C037`, `E318`,
  `E326`); 255 is the licence branch only. A `Denied` or ungranted right on a data-lane source refuses 253. The
  matdb lane uses these types unchanged (P5A ADR-MATDB-05), and a matdb pack's rights refusal, whether `Denied`,
  `Unknown` or ungranted, is P5A's 548 (§32.8, `MatdbRightNotPermitted`), never 253 or 275. `Operation`, `Right`,
  `WorkKind`, `SourceRights` and `LicenceObligations` form one versioned suite schema (P5A FMT-SUITE-1), so any
  change to them, such as a tenth operation, declares its compatibility class (`Backward | Forward | Full |
  Breaking`) and a migration for a Breaking change, or fails P5A's `FCONC-REF-575` (P5A request 10).
- **`INV-DATA-3` (No suppression or CBI laundering, `G-DATA-CBI`):** Any source cell flagged suppressed or CBI MUST
  enter the ledger as `CellValue::Suppressed` or `CbiWithheld`; downstream readers MUST NOT coerce it to
  `Observed(0.0)` or an imputed point (`E275`, `E310`).
- **`INV-DATA-4` (Measurand and pooling discipline):** USGS destination lanes MUST sum `T2a + T2b` (`T2a`-only is
  forbidden, `B5 T3`); BLS PPI scores the six `WPU` series only (never double-counting `PCU` near-duplicates `r ≥
  0.998` or "final" re-resolutions, `C080`); `RL-CON-01` and `RL-CON-02` (`r_YoY = 0.934`) and cross-border
  `RL-CON-07` are NEVER pooled without a registered measured cross-lane loss-differential covariance (`C078`,
  `C087`).
- **`INV-DATA-5` (No silent stand-in fallback):** If a required snapshot is absent from CAS, ingestion and
  verification MUST refuse with `FCONC-REF-272` (exit 8) naming every missing `source_id` and vintage
  (`E041–E042`).
- **`INV-DATA-6` (Clocks are separate; an empty result is classified, `G-DATA-CLOCK`; GPR A17; IR-20):** A
  `QueryOrApiFailure` or `NotYetPublished` fetch never becomes `TrueZeroRecords`, `Discontinued` or
  `FormallyRepealed`, and no lifecycle change is inferred from a reporting deadline (`FCONC-REF-276`). Retirement
  needs a confirmed `Discontinued` or `FormallyRepealed` event, or expiry of the `PublicationDelayPolicy` window
  registered before the deadline. A formal repeal retires a source prospectively; its archived vintages stay usable
  as `HindcastOnly` or historical baselines.
- **`INV-DATA-7` (Scoped negative availability, `G-DATA-AVAIL`; GPR R17; IR-20):** Every renderer, verb or receipt
  that states a datum is unavailable cites an `AvailabilityAssertion` with facet, catalog digest, search date and
  exclusions, or refuses (`FCONC-REF-277`). Assertions are append-only: a catalog update supersedes and never
  rewrites history.
- **`INV-DATA-8` (Archive honesty, P2 §10.7; GPR EM-11; IR-19):** No preflight, `LaneStatus` or receipt claims
  first-print support for a period that its source's `ArchiveAvailability` does not cover, gaps included
  (`FCONC-REF-278`), and revised series are used only as `ExploratoryRevised` sensitivity, never for confirmation
  (P2's `FCONC-REF-219`).

### 33.6 Refusals (`FCONC-REF-250..259`, `270..279`; Spine §S10)

Block `260–269` is unassigned (IR-13); `279` is free. All codes are generated from `registries/refusals.toml` via
`xtask gen-refusals`, each with exactly one effect state and one exit mapping (IR-22).

| Code | Name | Exit | Trigger | Fix hint |
|---|---|---:|---|---|
| `FCONC-REF-250` | `UnknownSourceId` | 3 | `source_id` absent from `registries/sources.toml`. | Register source metadata and its `SourceRights` in `registries/sources.toml`. |
| `FCONC-REF-251` | `ForbiddenOrRetiredEndpoint` | 3 | Attempt to fetch `Forbidden` (`USGS-18` NWIS) or `HindcastOnly` (`TRN-13` HIFLD) source live. | Switch to designated successor (`USGS-17`, `TRN-11`) or pass `--hindcast-cas`. |
| `FCONC-REF-252` | *Withdrawn; never emitted* | — | Reserved so the code is not reused. An export from a `T2-REVIEW` source before `terms_sha256` ratification meets an `Unknown` redistribution right, which is `FCONC-REF-275`; no guard reads a tier (IR-27 F11; one condition, one code; IR-22). | Emit 275; hash the source terms in `registries/sources.toml`, or exclude the source from the export. |
| `FCONC-REF-253` | `LicenceScreenFailed` | 3 | For a non-matdb data-lane source, the met right for the requested operation is `Denied`, or `RequiresPermission` with no recorded grant, e.g. `CommercialAnalysis` on EC3's free tier (`E318`; GPR A16). A matdb pack's rights refusal is P5A's `FCONC-REF-548`, and an `Unknown` right is `FCONC-REF-275` (IR-27 F09). | Record a separate permission grant or substitute a source that grants the operation; a private layer does not make commercial use non-commercial. |
| `FCONC-REF-254` | `OdblContamination` | 3 | A non-ODbL derived-database export joins a `ShareAlike{ODbL}` leaf (OSM/Overture buildings) (B5 kept; GPR A16). | Emit an ODbL derived database via `--overlay-odbl`, or publish a produced work under `PublishProducedWork` with its ODbL notice. |
| `FCONC-REF-255` | `RestrictedSourceLeak` | 7 | A grant denies `CacheForReuse` or redistribution for an ancestor and the digest flows into a public/gym bundle or reuse cache (EC3 terms, `E318`; B5 kept). The licence branch only: a `ConfLabel` flow (`Tenant(t)`, `Cbi{source}`) is P2's `FCONC-REF-211` or `212` (IR-27 F10). | Purge the digest from bundle/cache; keep the source in its permitted uncached human/private cross-check. |
| `FCONC-REF-256` | `MissingOperatorCredential` | 5 | Keyed endpoint (`CEN-04`, `MSHA-10`, `EIA-09`, `TRD-04`) called without operator env var. | Set per-operator key env var (e.g. `FCONC_CENSUS_KEY`) or use keyless bulk CSV primary. |
| `FCONC-REF-257` | `NonFirstPrintForSkillLane` | 3 | Revised vintage supplied to a first-print skill lane (`C080`). | Supply `is_first_print = true` snapshot or tag request `HindcastOnly`. |
| `FCONC-REF-258` | `SuppressedOrCbiImputed` | 3 | Suppressed (`QCEW "N"`, `USGS "W"`) or CBI (`GHGRP` clinker) cell written as `Observed` (B5 kept). | Preserve `CellValue::Suppressed`/`CbiWithheld` and model via latent posterior (§34). |
| `FCONC-REF-259` | `InvalidMeasurandOrPooling` | 3 | `T2a`-only destination score, `WPU+PCU` double count, or unmeasured cross-lane pooling (`C078`, `B5 T3`). | Use `T2a+T2b`, WPU-only, and register separate national/share estimands. |
| `FCONC-REF-270` | `LateForecastRegistration` | 3 | `recorded_at >= outcome.published_at` or past cutoff (`M+45d` MIS, `T−2d` PPI/C30/StatCan). | Register before cutoff; classify late submissions `HindcastOnly`. |
| `FCONC-REF-271` | `MissingExternalWitness` | 8 | Skill-lane registration lacks verifiable external timestamp witness (`E087`). | Attach RFC-3161 or transparency-log witness before ledger commit. |
| `FCONC-REF-272` | `SnapshotMissingFromCas` | 8 | Required CAS digest missing; stand-in substitution forbidden (`E041–E042`). | Run `fconc mirror sync --source <id>` and verify SHA-256 against manifest. |
| `FCONC-REF-273` | `DateBasisConflation` | 3 | Ingest record omits or equates `valid_period` and `refreshed_at` (`E297`). | Populate distinct reporting period and file/HTTP refresh timestamps. |
| `FCONC-REF-274` | `ObligationDropped` | 8 | An export or derived artifact lacks an obligation inherited from an ancestor (attribution, share-alike notice, NC purpose, contractual use; GPR A16). | Regenerate `NOTICE` and obligations from the provenance DAG (`fconc mirror verify --snapshot <d>`). |
| `FCONC-REF-275` | `RightUnknownForOperation` | 3 | The met right for the requested operation is `Unknown` (unhashed terms, e.g. Kinable 2014, CEMHYD3D; GPR A16). | Hash the primary terms into CAS and set the right, or choose an operation the terms grant. |
| `FCONC-REF-276` | `EmptyResultMisclassified` | 3 | A `QueryOrApiFailure` or `NotYetPublished` fetch is recorded as a true zero, a retirement or a repeal, or a lifecycle change is inferred from a reporting deadline, or a reporting deadline is written into another clock (GPR A17; P3C X13). | Classify the `FetchOutcome`; wait for the registered publication window or a confirmed `AvailabilityEvent`. |
| `FCONC-REF-277` | `UnscopedAvailabilityClaim` | 3 | A negative availability statement lacks facet, catalog digest, search date or exclusions (GPR R17). | Cite `fconc mirror availability --facet <f>`, or restate as "not found in catalog <digest> as of <date>". |
| `FCONC-REF-278` | `ArchiveOverclaim` | 3 | A preflight, `LaneStatus` or receipt claims first-print support outside the source's `ArchiveAvailability`, gaps included (GPR EM-11; IR-19). The plan's one code for this; P2 cites it and keeps 215 free. A revision-contaminated backtest entering a skill count is P2's `FCONC-REF-219`. | Narrow the evidence label to the archived span or prospective; keep revised data `ExploratoryRevised` (`rho_basis = RevisedExploratory`). |

### 33.7 Verbs (`fconc <noun> <verb>`)

- `fconc mirror sync --source <id|core-t1-t2> [--dry-run]` — non-agent operator command (`fconc-mirror`) fetching
  raw bytes, hashing SHA-256/BLAKE3, recording separated dates, and writing `FMT-SNAP-1` to CAS.
- `fconc mirror verify [--snapshot <digest> | --all]` — std-only offline check (`fconc-verify`) validating raw
  bytes, the obligation union and per-operation rights meet, `NOTICE` attribution, `FetchOutcome` classification
  and zero calls to `Forbidden` endpoints.
- `fconc mirror catalog [--family <fam>] [--tier <T1..T4>] [--json]` — reads `registries/sources.toml` (all 198
  rows).
- `fconc mirror rights --source <id> --op <operation> [--json]` — returns the met `Right` and the full obligation
  set for a source or snapshot ancestry (GPR A16).
- `fconc mirror clocks --source <id> [--json]` — returns the five `SourceClocks`, the last `FetchOutcome`, the
  registered `PublicationDelayPolicy` and the `AvailabilityEvent` history (GPR A17).
- `fconc mirror availability --facet <identity|capacity|production|flows|status> [--json]` — returns the current
  `AvailabilityAssertion` with catalog digest, search date, exclusions and coverage, plus superseded ones (GPR R17).
- `fconc ingest normalize --snapshot <digest> --into <exchange_out>` — parses raw bytes into typed `CellValue`
  exchange records (`T2a+T2b` combined, suppression/CBI preserved, `LicenceObligations` and `ConfLabel` attached).
- `fconc forecast register --lane <RL-CON-*> --period <YYYY-MM> --artifact <file>` — commits predictive quantiles
  and forecaster version digest with external timestamp witness before cutoff (pre-ledger JSONL in Week 1–M0;
  `fconc-ledger` from M0).
  - *As built (BD-009, 2026-12-26):* for anybody's forecast on a public lane. The lane's own terms fix the measurand,
    the resolution, the score and the cutoff. The command prints an RFC 3161 request for each forecast and takes the
    authority's answers from a folder (`--tokens`), because no crate of the main closure opens a connection. `--store`
    keeps the lines in a cell beside the project's own.
- `fconc forecast score --lane <RL-CON-*> --snapshot <digest>` — scores registered forecasts against the verified
  first-print snapshot with the registration's proper score, never clipped pointwise: the log score for densities,
  `QuantileScore` for finite quantile sets, `WIS` for central intervals at registered α's, CRPS only when
  integrated over a full predictive distribution, and
  Brier for events; it also emits P2 §10's `CalibrationReport` (coverage with intervals, PIT method, dependence
  diagnostics; verdict `InsufficientEvidence | Calibrated | Miscalibrated`) (IR-19).
  - *As built (BD-009, 2026-12-26):* three commands share this. `forecast score` stays the calculator for numbers that
    the caller gives. `forecast results --store DIR [--lane] [--period]` scores the forecasts that a ledger holds. It
    takes no snapshot digest: the figures are the project's own settlements of the first prints, compiled in, and each
    names its snapshot. `forecast calibration` gives the report on coverage.
- `fconc forecast lanes [--json]` — emits a `LaneStatus` row per lane and forecaster version (IR-08): P2's
  fields (`archive`, `rho_basis`, `n_eff_planning` interval, `n_req`, `alpha_i`, `test`, `test_family`, `counted`,
  `verdict`) and §33.4's (`estimand_part`, `forecaster_version`, `k_units`, `rho_d_ci`, `phi_d_ci`, `mde_24m_sd`,
  `source_state`), in one JSON shape.

### 33.8 Agent visibility, envelope contract and world permissions

Every data-lane read and forecast verb returns `FMT-ENV-1` exactly as P4 §29.5 defines it (its `Envelope` struct;
IR-28 G05), with P4's lane fields and no others. This section does not restate the envelope; it names only what
the data lane puts in it:
- at the top level beside `data`: `obligations` (the met rights for the call's operation), `conf` (the
  `ConfLabel`) and `warnings[]` (e.g. `AT_RISK` or `LATE_PUBLICATION` on `RL-CON-06`, `PRELIMINARY` on BLS PPI,
  `NOT_YET_PUBLISHED` on an empty release);
- inside `data`: the call's `snapshot_digests[]`;
- inside `epistemic` (P2 §11.3): the eight hard-false flags as the one ZST at `epistemic.no_claim` (`§S13.2`),
  the evidence class at `epistemic.weakest_class` and the knowledge states at `epistemic.states`. There is no
  top-level `evidence_class` or `knowledge_state`;
- when blocked: `refusal` is P2's `RefusalBody` plus P4's `RefusalExplanation`, and `exit` sits only at the top
  level;
- machine-actionable `next_actions[]` (e.g. `fconc mirror verify --snapshot <d>`, `fconc mirror clocks --source
  <id>` or `fconc forecast lanes --json`).

**One wire convention (P4 round-2 query):** every `warnings[]` code is UPPER_SNAKE and registered in
`registries/warnings.toml`. A data-lane code names the typed state it reports:
`AT_RISK` reports `SourceLifecycle::AtRisk`, `LATE_PUBLICATION` reports `AvailabilityEvent::LatePublication`,
`PRELIMINARY` reports `CellValue::Preliminary`, and `NOT_YET_PUBLISHED` reports `FetchOutcome::NotYetPublished`.
CamelCase names are Rust variants, never warning codes.

| World | What an agent sees | Permitted verbs | Prohibited actions |
|---|---|---|---|
| **Sim** | Only compiled fixtures whose met rights grant redistribution for every ancestor, with all obligations carried in `NOTICE`; zero live network access. | `mirror catalog`, `mirror rights`, `mirror availability`, `forecast lanes` (read-only). | Live HTTP fetch (`fconc-mirror` runs as non-agent operator only); reading roots whose rights are `Denied` or `Unknown` for the operation, or whose `ConfLabel` excludes the reader. |
| **Replay** | Frozen `FMT-SNAP-1` bundles filtered strictly by `published_at <= t_dec` (`INV-016` pattern). | `ingest normalize` (offline), `forecast register --hindcast-only`. | Peeking at snapshots with `published_at > t_dec`; promoting `HindcastOnly` scores. |
| **Shadow** | First-print public archive plus operator-authorized tenant feeds isolated in a `Tenant(t)` `ConfLabel` compartment. | `forecast register`, `forecast score`, `forecast lanes`, `mirror clocks`. | Exporting `Tenant(t)`-labelled digests, or digests whose grant denies redistribution, into shared fixtures; mutating raw CAS. |
| **Real** | Closed in this program (IR-11). The row defines the contract for later: verified `FMT-SNAP-1` exchange files and external-witnessed forecast receipts only. | Read-only diligence queries and registered forecast reporting (`DescriptiveOnly` until `GATE-FCST-03`). | Issuing real pricing advice (`INV-P8`), acting on unratified `T2-REVIEW` exports, or claiming unpowered public skill. |

### 33.9 Real-lane slate, gates and kill criteria

**Public real-lane slate (`RL-CON-01..08` plus `IW-11` letting/SCM lanes; DESIGN + ESTIMATE intervals):**

| Lane | First-print measurand | Cutoff / lag | Estimand split & pooling | 24m `n_eff` interval (Est. / Stress) | Status / role |
|---|---|---|---|---|---|
| `RL-CON-01` | USGS MIS T1a (19 origin) + T4 clinker YoY log-dev (`m_eff = 1.63`, `B5 T3`) | M+45d / ~75d (`E329`) | National vs district share (`C078`); **never pooled with `RL-CON-02`** (`r = 0.934`) | **73–165** (`X4 C1`, `P02` 30–311/yr mid 84) / stress **60** | `DescriptiveOnly{InsufficientEvidence}` at preflight (LB 73 < `n_req` 117); primary-lane registration kept; re-classified only by `GATE-DATA-RHO-01` / `GATE-FCST-SIZE-01` |
| `RL-CON-02` | USGS MIS **`T2a + T2b` combined** (58 destinations) YoY log-dev | M+45d / ~75d | National vs destination share; `T2a`-only banned (`B5 T3`) | **104–244** (`X4 C1`) / stress **40** | `DescriptiveOnly{InsufficientEvidence}` at preflight (LB 104 < 117); primary lane + twin spatial check; re-classified only by `GATE-DATA-RHO-01` / `GATE-FCST-SIZE-01` |
| `RL-CON-03` | BLS PPI 6 WPU series (`1322, 1331–1335`) first-print MoM (`E228`) | T−2d / ~14d | WPU only; never PCU or 4-mo final re-resolutions (`C080`) | **42–95** (`B5 T3`, `C079`) | `DescriptiveOnly{InsufficientEvidence}` at preflight (LB 42 < 117); primary price-index lane; M24 MDE at `α_i` ≈ 0.32–0.70 SD (`C079`'s M24 0.28–0.61 at α 0.025, rescaled by (2.394 + 0.842)/(1.960 + 0.842) = 1.155; registration from M3, so conservative) |
| `RL-CON-04` | Census C30 (7 non-aggregate categories; total dropped, `C079`) first-print SAAR | T−2d / ~30d | Dollars, not tons; heavy revisions (`C080`) | **16–31** (`B5 T3`, `C079`) | Demand covariate monitor (`DescriptiveOnly`) |
| `RL-CON-05` | Issuers (Amrize FACT; Eagle/Cemex/Titan `FACT[U]`) quarterly tons & $/t | T−2d / 29–35d | HTML-parsed (`E325`); M&A scope flags (`E221`) | **9–17/yr**; 15–64 yr to `δ=0.2` (`C028` VERIFIED) | **Calibration report only** (never skill claim) |
| `RL-CON-06` | US GHGRP Subpart H (91) + ECCC (15) annual facility CO₂ | 30d pre-rel / 10–17m | Annual; US arm faces repeal (`E269–E273`) | **3–17/yr** (`R6:621`) | **Calibration only · `AtRisk`** (`KILL-DATA-GHGRP`) |
| `RL-CON-07` | StatCan `23-10-0216` rail (E/W) + `16-10-0048` RMX (4 prov) | T−2d / 44–58d | Never pooled cross-border (`ρ_US-CA` OPEN, `R6:635`) | **20–36/yr** (`C079`, `B5 T3`) | Canadian monitor (`DescriptiveOnly`) |
| `RL-CON-08` | MSHA ProdQ subunit-30 mill hours (83 active Facility IDs) | Q+15d / weekly zip | Activity covariate only; **never tonnage** (`E281`, `R²=0.295`) | **65–114** (`B5 T3`) | Outage / activity covariate lane |
| `RL-CON-BID-01` | State DOT concrete bid tabs (Caltrans 3.48M rows, TxDOT 24m, FDOT; `IW-11`) | Pre-letting / rolling | Installed bid price (includes placement+margin, `R6:310`) | Unknown (OPEN; `DescriptiveOnly` if `<30` at 12m, EM-28) | Experimental public pricing lane (`IW-11`) |
| `RL-CON-AML-01` | Dated additions/removals on DOT approved-source lists (`E324`; `IW-11`) | T−7d / dated PDF/HTML | Plant/terminal approval events (Caltrans/IDOT/Penn/NY/MTO) | Unknown (OPEN; `DescriptiveOnly` if `<30` at 12m, EM-28) | Experimental terminal/SCM event tape (`IW-11`) |
| `RL-CON-ASH-01` | EIA-923 Schedule 8A plant fly-ash sales + EIA-860M retirements (`E304`; `IW-11`) | 30d pre-rel / annual+mo | 119 selling plants (`10,931.2` thousand short tons), quality `NotObservable` | Unknown (OPEN; `DescriptiveOnly` if `<30` at 12m, EM-28) | Experimental SCM supply-risk tape (`IW-11`) |

**Up-front gates and kill criteria (exact arithmetic cited):**

`GATE-DATA-RHO-01`, `GATE-FCST-01`, `GATE-FCST-03` and `KILL-FCST-1` are owned and registered by P2 §10.7; this
section restates them in the revised IR-19 form and adds the data-lane gates.

- **`GATE-DATA-01` (M0 — Licence, Rights & CBI Firewall; GPR A16; IR-20):** 0 public/gym exports whose met rights
  fail to grant redistribution for every ancestor; 0 dropped obligations; 0 imputed suppressed/CBI cells; 50/50
  planted negative controls refused (`b5_empirical_probes.py` §4D, deterministic pass 1.00 / defect 0.00). The
  rights fixtures pass 5/5:
  - `FX-DATA-RIGHTS-01`: one output mixing `USGS-01` (PD), `CA-10` (StatCan attribution), `IND-11` (OSM ODbL)
    and a contractual row retains all four obligations;
  - `FX-DATA-RIGHTS-02`: `CommercialAnalysis` on a `CC BY-NC-ND` matdb pack refuses P5A's `FCONC-REF-548` with no
    recorded permission and runs with one; marking the run "internal Sim" changes nothing; the same operation on
    a data-lane source whose terms deny it (EC3 free tier, `E318`) refuses `FCONC-REF-253`;
  - `FX-DATA-RIGHTS-03`: an OSM-derived route distance in a produced report reaches the `PublishProducedWork`
    analysis with its ODbL notice, while the same join into a `T1` derived database refuses `FCONC-REF-254`;
  - `FX-DATA-RIGHTS-04`: caching is decided per source and operation, so EC3 is not cached (`E318`) while a paid
    source whose grant permits caching is;
  - `FX-DATA-RIGHTS-05`: a source with no hashed terms holds `Unknown`, refuses `FCONC-REF-275` rather than `255`,
    and is never relabelled `T4`.

  The union and meet laws are tested exhaustively on small domains (IR-15 pattern). Failure arms
  **`KILL-DATA-LIC`**: quarantine CAS roots, tombstone derived outputs, ship synthetic-only fixtures.
- **`GATE-DATA-02` (M0 Week 1 — First-Print Mirror & Decay Hardening):** 100% of core `T1`/`T2-OPEN` sources
  captured with SHA-256 and separated `valid_period`/`refreshed_at`, each with a classified `FetchOutcome`; 0 calls
  to `USGS-18` NWIS or live HIFLD; missing-snapshot probe refuses with `FCONC-REF-272` (exit 8).
- **`GATE-DATA-AVAIL-01` (M0 — Source Clocks & Scoped Availability; GPR A17, R17, R18; IR-20):** The fixtures pass
  7/7:
  - `FX-DATA-CLOCK-01`: a release missing before its registered expected-publication window closes stays
    `NotYetPublished`; no repeal or retirement fires;
  - `FX-DATA-CLOCK-02`: an empty array returned with an HTTP, API or schema error classifies `QueryOrApiFailure`,
    never `TrueZeroRecords`;
  - `FX-DATA-CLOCK-03`: a delayed release followed by recovery records `LatePublication` and then `Active`, keeps
    both events, and counts the late vintage under `INV-DATA-1`;
  - `FX-DATA-CLOCK-04`: a formal repeal with a still-accessible historical API retires the source prospectively,
    and its archived vintages stay usable as `HindcastOnly` baselines;
  - `FX-DATA-CLOCK-05`: `EPA-09`'s registered `reporting_deadline = 2027-03-10` (P3C §23.1) leaves
    `expected_publication` to the `PublicationDelayPolicy`; a planted record that copies the deadline into
    `expected_publication`, or retires or freezes `RL-CON-06` on that date, refuses `FCONC-REF-276`;
  - `FX-DATA-AVAIL-01`: an unscoped "no plant output exists" refuses `FCONC-REF-277`, and the scoped form passes;
  - `FX-DATA-AVAIL-02`: a catalog update (a new owner filing) appends a superseding assertion and changes the facet
    coverage, while every historical evidence digest stays byte-identical.
- **`GATE-DATA-RHO-01` (M0 Month 3 — Archive-Aware Dependence & Power Preflight; P2 §10.7 owns it; GPR EM-11;
  IR-19):** For `RL-CON-01/02/03`:
  1. audit each source's `ArchiveAvailability`, gaps included;
  2. estimate `ρ̂_d` and `φ̂_d` on loss differentials of a registered scripted reference forecaster over authentic
     archived vintages where they exist (`rho_basis = AuthenticVintages`; `C077`, `X4 A2`);
  3. use revised series only as dependence sensitivity (`rho_basis = RevisedExploratory`; backtests labelled
     `ExploratoryRevised`), never to confirm;
  4. run prospective witnessed first-print evaluation from Day 1;
  5. at Month 3, register conservative covariance scenarios (stress `ρ_d = 0.30–0.35`, `φ_d = 0.30`;
     `OPEN-DATA-RHO`), `n_req` and its planned horizon from the scenario lower bound, and the planning label.
     These are planning quantities only and none of them can change the efficacy test. The nuisance
     re-estimation dates (Month 12 and Month 18) are part of the Day-1 registration (P2 GATE-FCST-01).

  The efficacy test itself is fixed in each lane's Day-1 registration (`GATE-FCST-01`; IR-27 F17), before
  Month 3: its `TestSpec` (one robust covariance-aware test, HAC or block-bootstrap Diebold–Mariano or
  Giacomini–White, on the loss-differential vector), its `TestFamily`, the Bonferroni/closed-test `α_i`
  (`α_lane = 0.025/3 = 0.00833`, which holds FWER ≤ 0.025, where three unsplit tests would give
  `1 − 0.975³ = 0.0731`; `X4 C2`) and the futility and equivalence bound `δ_min`. `GATE-DATA-RHO-01` reads them
  and never re-chooses them. The former ten-year first-print prerequisite is struck: a missing archive narrows
  `rho_basis` and the evidence label and never halts the lane (`INV-DATA-8`). P2's `FX-ARCH-01..03` test the
  gate's rules.
  `FX-DATA-ARCHIVE-01` runs the source side on the real lane sources: a source with no old-vintage archive starts
  an honest prospective lane, and a planted ten-year first-print claim for it refuses `FCONC-REF-278`; the audits
  for USGS MIS (no release calendar, `E329`), BLS PPI (four-month revision window, `E228`) and Census C30 (two
  prior months revised, `RL-CON-04`) each record availability and gaps from hashed evidence, and a planted claim
  across a gap inside an authentic archive also refuses 278. `H-000` falsifier (3) reads the **lower confidence
  bound** of projected 24-month `n_eff`, a planning equivalent (`ADJ §5`, §9). A lane whose lower bound misses
  `n_req` (117 at `α_i`; §10.7 owns the rule, IR-04) is labelled `DescriptiveOnly{InsufficientEvidence}`. That
  is a planning label, not a fired kill (IR-28 G01, G09): the lane keeps its registration and its tape, and it
  still reaches its Month-24 analysis (`GATE-FCST-03`). H-000 falsifier (3) separately asks whether any lane's
  lower bound reaches 80 (BET-3).
- **`GATE-FCST-01` (M0 Week 1–Month 3 — Day-1 Tape Live; P2 §10.7):** `RL-CON-01/02/03/08` plus `IW-11`
  experimental lanes registered via `FMT-PRELEDGER-1` with external timestamp witnesses (`E087`) and 0 late
  submissions; imported cleanly into `fconc-ledger` at M0. Each Day-1 registration fixes the lane's efficacy test
  (`TestSpec`, `TestFamily`, `α_i`, `δ_min`; IR-27 F17). The three `IW-11` lanes (`RL-CON-BID-01`,
  `RL-CON-AML-01`, `RL-CON-ASH-01`) form a second `TestFamily`, "IW-11 experimental", separate from the three
  primary lanes' (IR-28 G09): FWER ≤ 0.025 by Bonferroni, so each is registered at
  `α_i = 0.025/3 = 0.00833`, and every `IW-11` skill claim prints its family and that FWER beside the
  primary family's (P2 ADR-FCST-05). Neither family borrows α from the other. Each lane's skill claim has one
  `ClaimKey` ledger whose Day-1 level is α₁ = 0.00833. A registration after Day 1 (a new or revised
  `LearningProtocol`, or a kill's reentry) spends α_i = 2α₁/[i(i+1)], so α₂ = α₁/3 = 0.00278, never fresh α
  (IR-28 D1, D2). Every skill claim prints its i and α_i.
- **`GATE-FCST-03` (M4 Month 24 — Public Real-Lane Skill Adjudication; P2 §10.7):** At least one pre-committed
  primary lane shows positive proper-score skill over seasonal naive (CRPS for full predictive distributions,
  `QuantileScore` for quantile sets, each as registered) by its registered covariance-aware test at
  `α_lane = 0.00833`. The planning size is fixed-`n` `n_req = 117` at `δ = 0.3σ`, `power = 0.80` (`X4 C2`);
  another preregistered design is admitted under IR-19, and `C081`'s `~2.1×` is a measured fixture result; nothing
  is chosen after seeing. Outcomes are typed (IR-21): an underpowered miss is an IE verdict (no kill; IR-28 G01,
  G09), so public lanes stay descriptive calibration monitors with the tape running; an interval that lies
  entirely below `δ_min` supports `NoMaterialBenefitAtPrecision` and fires `KILL-FCST-1`; real skill claims
  require tenant lanes (`C082–C083`).
- **`KILL-DATA-GHGRP` (GPR A17; IR-20, IR-21):** Fires only on a confirmed `FormallyRepealed` event (a final EPA
  Subpart-H removal rule in effect, `90 FR 44591` proposed) or `Discontinued` event, or on expiry of the RY2025
  `PublicationDelayPolicy` window registered before the 2027-03-10 reporting deadline (`E271`; FACT[U] (GPR Part
  VII)). It never fires at the deadline itself or on an empty `[]` inside the window (`NotYetPublished`), and never
  on `QueryOrApiFailure`. On window expiry, `RL-CON-06`'s US arm is suspended as `LatePublication` and the twin
  freezes GHGRP operators at RY2023. On repeal or discontinuation it retires prospectively. Either way, RY2019–2023
  GHGRP stays the historical baseline; active-status evidence shifts to MSHA weekly, NEI triennial, Title V/CEDRI,
  DOT lists and SEC filings; and capacity intervals age by state evolution with regime/change-point uncertainty and
  observed closure and commissioning evidence. The former `+10 pp/yr` widening (`τ = 10 yr`) survives only as the
  named stress convention `AgingStress::LinearWiden10ppYr`, run as a conservative scenario whose decision
  consequences are reported, never as a calibrated uncertainty claim.
- **`KILL-WEDGE-SPLIT` (`ADJ A-11`, Month 4 2-week time-box):** Governs `H-B5-D`: if FRS+MSHA entity resolution
  exceeds 2 weeks in Month 4, defer ER and capacity compilation to M2 (`D′`) while keeping mirror, `fconc-core`
  types, Day-1 tape, and `GATE-DATA-RHO-01` on the M0–M1 critical path. It is a resource decision, not a statistical
  finding (`BudgetExceeded`). When it fires (IR-28 G07.3):
  - `GATE-TWIN-ER-01`, `GATE-TWIN-ER-02` and `GATE-TWIN-CAP-01` (first pass) move from M1's exit list to M2's
    (§41.3, tagged "M1, or M2 under `KILL-WEDGE-SPLIT`" in §41.2), and M1 exits on the kill's residual exit;
  - the twin forecaster's first registered forecast, t0, moves to about Month 12, so `GATE-TWIN-LANE-01` records an
    IE verdict at both M3 and M4 (§34.9), and the twin stays scenario-only (806) for the whole program.
- **`KILL-IW11-LANES` (Month 12; GPR EM-28; IR-21):** An `IW-11` experimental lane (`RL-CON-BID-01`,
  `RL-CON-AML-01`, `RL-CON-ASH-01`) with `n_eff < 30` after 12 months records an IE verdict (no kill; IR-28 G01).
  It is a kill-only IE record (`ie_only`; P6 §36.2 rule 8), because the Month-12 check neither confirms nor
  excludes the trigger. The lane becomes `DescriptiveOnly{InsufficientEvidence}`, its skill claim stays refused,
  and its tape keeps running.
  - A retirement under the lane's interim futility rule (conditional power at `δ_min`, P2 ADR-FCST-06) is also an
    IE verdict, but it is `GATE-FCST-03`'s own IE result in the IW-11 family, as for the primary lanes (P2 §10.7).
  - So is an interval at the registered analysis that includes both 0 and `δ_min`.
  - The kill fires only on a decided result: at the lane's registered analysis, its equivalence bound shows skill
    over last-letting/prior-year medians below its material threshold (`NoMaterialBenefitAtPrecision`, `IW-11`).
    That lane is then dropped from skill claims.

  Each lane's test runs at `α_i = 0.00833` in the "IW-11 experimental" family (FWER ≤ 0.025; `GATE-FCST-01`;
  IR-28 G09). Its cost-capped capture continues as an event tape.
- **Program bet (`HYPOTHESIS`):** **`BET-DATA-1`** (alias `BET-B5-2`, M0 with an M3 prospective check): full-cycle
  loss-differential `ρ̂_d` on deseasonalized YoY USGS `RL-CON-01`/`RL-CON-02` keeps the 24-month `n_eff` lower
  confidence bound `≥ 80`. `GATE-DATA-RHO-01` tests it on authentic archived vintages where `ArchiveAvailability`
  supports them; revised-series results only make it exploratory; otherwise it is decided prospectively from 12
  witnessed first-print months (GPR EM-11). Those 12 months count from the Day-1 tape (Week 1), not from the twin's
  t0 (IR-28 G07.4). A first print lands about 75 days after its reference month ends (`E329`), and the first scored
  month is the latest one still before its M+45d cutoff, so the 12th lands 12.0–13.0 months after Day 1 (median
  12.5, `python3 -I`, uniform over Day 1's place in the month; by Month 12 only about 1.5% of the time).
  Twelve first prints cannot reliably exist at the M2 review, so the bet is decided at M3. IR-27 F23's t0 clock
  (earliest decision about t0 + 14 months) applies to the twin lane only (`GATE-TWIN-LANE-01`, §34.9).

**Kill dispositions (IR-21; GPR EM-28, R18).** Each kill names its class, quarantine scope, the fallback that may
ship, residual exit criteria and reentry evidence. Reentry is a new versioned qualification and never deletes the
failure record. Foundational integrity kills never demote to warnings. The rules of IR-28 G01 hold for every kill
in §33 and §34:
- A fired kill is terminal under §36.4's default residual exit: the disposition is recorded, the quarantine is in
  force, and the gates the fallback depends on are green. A row names stricter criteria only where it says so. A
  residual exit is never the failed gate's own pass rule, nor the negation of the trigger.
- An integrity kill (seal, exploit, determinism, conservation or known-answer breach) exits only when no claim that
  depends on the breached invariant survives: every such claim is quarantined, and `GATE-KILL-COHERENCE-01` is
  green for that state.
- No kill fires with class `InsufficientEvidence`. A kill condition met only by inconclusive evidence is an IE
  verdict (no kill): the claim stays refused, the named fallback ships, and nothing else is quarantined.
- Each IE verdict names where it lives (IR-28 G02; P6 §36.2 rule 8). It is either the IE result of the gate the
  kill reads, which needs `ie_allowed` and a registered design, or a kill-only IE record, marked `ie_only`.

| Kill | `FailureClass` | Capability effect (quarantine scope) | Fallback that ships | Residual exit criteria | Reentry evidence |
|---|---|---|---|---|---|
| `KILL-DATA-LIC` | `ImplementationDefect` (a leak) or `ProhibitedAction` (a planted exploit succeeds); foundational | Affected CAS roots and every derived output and bundle downstream of them | Synthetic-only fixtures; unaffected roots keep shipping | Integrity kill (IR-28 G01.3): the breach is recorded; the affected roots, every output and bundle derived from them and every claim that cites them are quarantined, so no dependent claim survives; `GATE-KILL-COHERENCE-01` is green for that state; the synthetic-only fixtures carry no third-party rights, and the unaffected roots stay on the mirror with `GATE-DATA-02` green | A fresh `GATE-DATA-01` pass on a new planted set: 0 leaks, 0 dropped obligations, 50/50 controls, `FX-DATA-RIGHTS-01..05` 5/5 |
| `KILL-DATA-GHGRP` | `MissingAccess` (`LatePublication`, `Discontinued` or `FormallyRepealed`) | `RL-CON-06` US arm; GHGRP-fed twin operators frozen at RY2023 | ECCC arm; MSHA/NEI/Title V/DOT/SEC status evidence; historical baseline; `AgingStress` scenarios | Default (§36.4): the event and disposition are recorded, the US arm is suspended (`LatePublication`) or retired, the GHGRP-fed operators are frozen at RY2023, and the fallback sources are mirrored (`GATE-DATA-02` green) with their `SourceRights` rows evidenced from hashed terms | A new GHGRP or successor release captured as a first print and re-qualified; after `LatePublication`, the late release itself; after repeal or discontinuation, a successor only |
| `KILL-FCST-1` (P2 §10.7, which this row mirrors; per primary lane; trigger: `GATE-FCST-03` decides against the lane, or a `Miscalibrated` stratum or a witness, pipeline or integrity breach at any time) | Read from the evidence, as §10.7 states, and never `InsufficientEvidence` (IR-28 G01, G09): `NoMaterialBenefitAtPrecision` when `GATE-FCST-03`'s skill interval lies entirely below `δ_min`; `ModelInvalid` on a `Miscalibrated` stratum; `ImplementationDefect` or `ProhibitedAction` on a witness, pipeline or integrity breach (an integrity kill). IE verdicts (no kill): the Month-18 re-estimation leaving no primary lane `SkillCandidate` (the planning label `DescriptiveOnly{InsufficientEvidence}`), a `GATE-FCST-03` interval that includes both 0 and `δ_min` at the lane's analysis month, and a retirement under the lane's registered futility rule (P2 ADR-FCST-06). As P2 §10.7 places them, the Month-18 label is `GATE-DATA-RHO-01`'s report label, the straddle and the retirement are `GATE-FCST-03`'s own IE results, and the kill has no kill-only IE record. In those, skill claims stay refused, the fallback ships, nothing else is quarantined, and the Day-1 lanes still reach their Month-24 analysis | That lane's public skill claims only; the integrity branch adds every skill, calibration or monitor claim built on the breached registrations, whose resolutions are uncounted | Descriptive proper-score calibration reports, monitors and the prospective tape, which keeps accruing | Default (§36.4), with the fallback's gates named: the tape stays witnessed with 0 late registrations (`GATE-FCST-01`), and P2's `GATE-CAL-01` reports and the monitors keep running. On the integrity branch (IR-28 G01.3), no claim that depends on the breached registrations survives, and `GATE-KILL-COHERENCE-01` is green | A new registration under a new or the same `LearningProtocol` on fresh prospective data, spending the lane's next α_i on its `ClaimKey` ledger (α₂ = α₁/3; P2 ADR-FCST-05; IR-28 D2), never fresh α; the failed record is kept (P2 `FX-KILL-FCST-01`) |
| `KILL-WEDGE-SPLIT` | `BudgetExceeded` (resource decision) | ER and capacity compile in M0–M1 | M2 (`D′`) compile; mirror, types, tape and `GATE-DATA-RHO-01` stay on the M0–M1 path | M1 exits with the mirror, the types, the Day-1 tape and `GATE-DATA-RHO-01` green; `GATE-TWIN-ER-01`, `-ER-02` and `-CAP-01` (first pass) move to §41.3 (IR-28 G07.3); `GATE-TWIN-LANE-01` then records IE at M3 and M4 | `GATE-TWIN-ER-01` pass at M2 |
| `KILL-IW11-LANES` | `NoMaterialBenefitAtPrecision` (the equivalence bound at the registered analysis, in the "IW-11 experimental" family at `α_i = 0.00833`). IE verdicts (no kill): `n_eff < 30` at Month 12 makes the lane `DescriptiveOnly{InsufficientEvidence}` with its skill claim refused, a kill-only IE record (`ie_only`); a retirement under its interim futility rule (P2 ADR-FCST-06) or a straddling interval at the registered analysis is `GATE-FCST-03`'s own IE (IW-11 family) | That lane's skill claims | `DescriptiveOnly` event tape | Default (§36.4): the disposition is recorded, that lane's skill claims are quarantined, and its event tape stays witnessed (`GATE-FCST-01`) | A new registered lane version, spending the lane's next α_i on its `ClaimKey` ledger (α₂ = α₁/3 = 0.00278; IR-28 D2), never fresh α. After the IE verdict, the lane's registered analysis once `n_eff ≥ 30`, on the same ledger |

### 33.10 OPEN items

| ID | Unresolved item | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| `OPEN-DATA-RHO` | Per-source `ArchiveAvailability` audit and loss-differential `(ρ̂_d, φ̂_d)` for `RL-CON-01/02/03` from authentic archived vintages where they exist (`C077`, `X4 A2`; GPR EM-11) | Stats/Data lead | M0 (Mo 3) | Assume stress `ρ_d = 0.30–0.35`, `φ_d = 0.30`; label `rho_basis = Stress`; withhold `SkillCandidate` status until `GATE-DATA-RHO-01` passes; the tape keeps running. Answered 2026-12-24 for `RL-CON-01/02` from 258 USGS reports as issued (§44.8): `ρ̂_d` 0.072 and 0.116, `φ̂_d` 0.533 and 0.378. `RL-CON-03` stays on the default. |
| `OPEN-DATA-GHGRP` | Final EPA action on Subpart-H removal (`90 FR 44591`) and RY2024/RY2025 publication after the 2027-03-10 reporting deadline (`E269–E273`; GPR A17) | Data lead | M2 (Mo 12) | Treat RY2023 as last official vintage; tag `RL-CON-06` `AtRisk`; `KILL-DATA-GHGRP` fires only on a confirmed event or window expiry. |
| `OPEN-DATA-PUBLAG` | Historical GHGRP deadline→release intervals (RY2019–RY2023, from archived release dates) that fix the RY2025 `PublicationDelayPolicy` window (GPR A17) | Data lead | M0 (Mo 3), before 2027-03-10 | Answered 2026-12-22 from RY2017–RY2023: the window is 2027-09-11 to 2027-10-19 (`archive/regulatory/EPA-09-RY2025/`; §44.3). No retirement on publication delay before it ends. |
| `OPEN-DATA-RIGHTS` | Populate the nine-operation `SourceRights` matrix and work kind for all 198 rows and the F.2 benchmarks from hashed primary terms (GPR A16) | Data lead | M0 (Mo 3) | Every operation not evidenced by hashed terms is `Unknown` and refuses (`FCONC-REF-275`); `T1` US federal PD rows grant redistribution with publisher citation (`E326`). |
| `OPEN-DATA-TX` | TxDOT Material Producer List dashboard URL and bulk exportability (`E324`, largest US cement state) | Data lead | M1 (Mo 6) | Use MSHA/FRS/NEI/SEC for TX plants; tag TX terminal coverage `Incomplete` (P2 §9.6 `IdentityEvidence` identity-link score `< 0.70`, a heuristic until calibrated). |
| `OPEN-DATA-TB23` | Verify `CC BY 4.0` licence at Mendeley source for Tzanetos–Blondin 263 Quebec instances (`E338`, `X4 L22`) | Data lead | M0 (Mo 3) | Hold in `T2ReviewPending` (ingest-only, no fixture redistribution) until primary licence text is hashed into CAS. |
| `OPEN-DATA-KINABLE` | Licence terms of Kinable et al. (2014) ready-mix dispatch instances (`E338`) | Data lead | M0 (Mo 3) | Rights `Unknown` for every operation beyond access (not relabelled `T4`, GPR A16): no redistribution or commercial analysis (`FCONC-REF-275`); run synthetic + ratified `T2` replay only. |
| `OPEN-DATA-CA-RHO` | Cross-border US–Canada loss-differential correlation `ρ_US-CA` and StatCan/NRCan tonnage reinstatement (`R6:635`, `R6:849`) | Stats/Data lead | M1 (Mo 6) | Never pool `RL-CON-07` with US lanes; rely on rail carloadings (`CA-10`) and MSM dollars (`CA-01`). |
| `OPEN-DATA-UNVER` | Live verification of the 10 `verified=N` catalog rows (`CEN-11/13/14/15/16`, `BLS-15`, `EIA-10`, `TRD-05`, `TRN-02/05`) | Data lead | M1 (Mo 6) | `registries/sources.toml` lists only sources that were fetched and hashed, so these rows are barred by their absence. `CEN-15` has been fetched since; nine are left. |

### 33.11 What this subsystem does not claim

The public-data lane does **not** claim: (1) a comprehensive plant-level cement or clinker production series from
free public sources, none being found in the audited catalog as of 2026-11-28, nor that no sparse public plant
observation exists (`E298`, `C031`; GPR R17); (2) realized transaction $/t or $/yd³ prices from BLS PPI or DOT
installed bid tabs (`E227`, `R6:310`); (3) fly-ash ASTM C618 quality or harvested-landfill volumes from EIA-923
Schedule 8A (`E304`); (4) company-level management skill from public forecast lanes (`C028`, `C029`); (5) legal
advice on third-party licences or FOIA copies (`EPA-15`), the rights matrix being an engineering control; (6) that a
reporting deadline, an empty array or an API failure shows a source's repeal or retirement (GPR A17); (7)
first-print support for any period its `ArchiveAvailability` does not cover (GPR EM-11); or (8) any of the eight
hard-false compliance, acceptance, qualification, verification, sign-off, clearance or execution claims (`§S13.2`).

## 34. The national network twin (FC-5): identity, capacity posterior, delivered cost, demand, imports and roles

### 34.1 Ownership, scope and verified base rates

The national network twin (flagship **FC-5**, Spine §S12) owns the dated US and Canadian cementitious asset spine,
multi-source latent capacity and flow posterior, multimodal delivered-cost graph, county demand proxies, import
entry layer, and sealed market-truth generator for FC-1/FC-2/FC-4/FC-5. Per Spine §S8, its code is modularized
across existing crates without creating extra top-level crates: schema and IDs in `fconc-core::ids`, wire records
in `fconc-wire::exchange` (`FMT-TWIN-1`), ER and compilation in `fconc-ingest`, rebuildable spatial/asset queries
in `fconc-projection`, flow solvers in `fconc-solve::{netsimplex, siting, bnb}`, market simulation in
`fconc-world::market`, and sealed `WorldDraw` sampling exclusively inside `fconc-sealer` (`INV-P1`).

Verified base rates and structural constraints (**FACT** unless labeled):

- **Reconciling disagreeing US plant counts (`E299`, `E203`, `E225`, `E274`, `E300`, `E311`):** MYB 2023 T5 records
  93 active clinker plants including PR (86 dry, 7 wet, 126 kilns; excl. PR: 104,000 kt capacity, 76,789 kt
  clinker, utilization 73.9% as published (`E226`; T5 cell U26), 73.8% from the rounded figures); MYB 2023 T3
  records 101 cement plants (122,000 kt grinding, 87,800 kt
  production, `R6:720`); GHGRP RY2023 Subpart H records 91 facilities (`65,269,611 t` CO₂ as published
  (gas/characterization per P3C §24.1); largest: Holcim Ste. Genevieve at `2,960,358.3 t`); MSHA SIC 324100 holds
  201 IDs (`96` Active [83 Facility, 11 Surface, 2 Underground], `2` Idled, `1` Intermittent, `102` Abandoned;
  11,965 employees across 33 states + PR); NEI 2023 holds 105 NAICS-327310 facilities (`97` with Hg > 0); MCS
  2026 cites "97 plants" including grinding-only (`E203`). Canada adds 15 ECCC GHGRP cement plants (`10.31 Mt` CO₂
  in 2024 vs `11.01 Mt` in 2023, `E321`). The ten
  largest MSHA controllers hold 78/96 active cement IDs (`E301`, `C045`). MYB T5 rows are districts: the 93 is an
  aggregate plant count, not 93 public plant-level records (P2 §8.7 `PlantPopulation`; GPR A06).
- **Measured entity-resolution gaps (`E307`, `E312–E313`, `C032` VERIFIED):** ECHO NAICS-327310 returns 324
  facilities, of which 242 lack GHG IDs and 50 also carry ready-mix `327320`; 19/91 GHGRP Subpart-H IDs are absent
  from ECHO's 327310 `GHGIDs`, including Ste. Genevieve (`RegistryID 110017697429`, empty `GHGIDs`, `GHGFlag = N`).
  MSHA shares no key with EPA (`63/84` active/idled/intermittent Facility IDs lie ≤2 km and `73/84` ≤5 km of
  NEI-327310). Key joins are strong where keys exist: TRI→FRS `108/108`, NEI→TRI `95/105` (`90` match RY2024
  TRIFIDs). Both the `EPA-FRS/` sample directory and multi-year GHGRP vintages are absent locally (`X4 premise 5`,
  `ADJ §5`), so the FRS join and multi-year peak-CO₂ estimator are `TARGET`s until live M0/M2 ingestion.
- **Why single-year CO₂ inversion and MSHA hours fail for plant capacity (`b5_district_co2_check.py`, `ADJ §5`):**
  Across 18 mapped MYB districts, `Subpart-H CO₂ / MYB clinker` spans **0.715–0.974 t/t** (`1.36×`), and
  **0.784–0.974 t/t** (`1.24×`) across the 14 exact plant-count-matched districts (MO precalciner `0.784` vs MI
  long kilns `0.974`). Four of 91 facilities report `CH₄ = 0, N₂O = 0` (40 CFR 98.83 CEMS vs non-CEMS reporting
  boundary; Argos PR reports `CO₂ = 0.0`). Single-year raking confounds capacity with relative utilization and
  carbon intensity (`Ĉ_i = C_i·(u_i/ū_d)·(e_i/ē_d)`): against GCC's 5 disclosed plants (`3,574,000 st = 3,242.3
  kt`, `E218–E219`, `REPORT` with unstated clinker-vs-cement basis), flat inversion has **33.0% MAE** and district
  raking has **25.6% MAE** on an assumed `0.85×` cement basis (**6.8% MAE** if disclosed as clinker directly, `X4
  C5`). These "MAE" figures are unweighted means of per-plant absolute percentage errors (MAPE): the 6.8% case is
  the mean of 1.8/11.9/13.1/4.7/2.3% (`X4 L6`; DERIVATION: 33.8/5 = 6.76%), the metric `GATE-TWIN-CAP-01` now
  defines (GPR A05). MSHA subunit-30 mill hours vs GHGRP CO₂ across 55 geo-matched facilities has `R² = 0.295`
  (`0.68–9.22 t/h`, `13.6×` spread; `b5_empirical_probes.py` §2).
- **Ready-mix, SCMs, imports and modal freight (`E207`, `E211`, `E226`, `E304–E305`, `E309–E310`, `E331–E335`):**
  Ready-mix is countable (`CBP 6,356`, `QCEW 5,893`, `DR ~6,800` REPORT), but no public source lists it whole (`OSHA
  ITA 1,139`, 86.6% QCEW county suppression, `C033`). §44.27 lists 8,677 places from EPA's permits, with gaps and
  closed plants. EIA-923 Schedule 8A has 527 fly-ash rows, 216 numeric, 206 nonzero, and **119 selling plants**
  (`10,931.2` sold of `31,205.2` thousand short tons; FGD gypsum `12,367.0` sold of `17,108.6`). MYB 2023 T10 splits
  customer shipments `98.8 Mt` truck / `6.69 Mt` rail / `1.69 Mt` barge (`107 Mt` total) and plant→terminal moves
  `15.4 Mt` rail / `14.2 Mt` truck / `8.76 Mt` barge (`38.4 Mt`). Net import reliance is 21% (`23 Mt` cement + `0.66
  Mt` clinker across 35 customs districts; Turkey 32%, Canada 20%, Vietnam 13%, Greece 9%; `1.6 Mt` YTD 2026
  un-surveyed independent importers). Structural IO priors: FRR demand elasticity `−0.89` to `−2.03`, import
  elasticity `2.47` (`SE 1.64`), capacity kink `87%`, 75% of domestic cement shipped `<110 mi`; Miller–Osborne
  `$0.46/t-mile` (study dollars, dollar-year `OPEN`).
- **Compute and fidelity boundary (`R5:171–173`, `IW-02`):** National per-load simulation generates `~3.0M` events
  per working day (`~169 GB`/replicate-year, `DERIVATION`). FC-5 therefore runs **plant-day flows nationally**,
  reserving per-load fidelity for metro worlds (FC-1).

### 34.2 Verdicts on method

| Candidate | Verdict | Role in FrankenConcrete | Anchors |
|---|---|---|---|
| Single-year CO₂ raking or MSHA hours → plant tons | **KILL** | Forbidden: 1.24–1.36× intensity spread, 25.6–33.0% GCC error on cement basis, MSHA `R² = 0.295`. | B5 T2; X4 L5–L9; ADJ §5; C031 |
| NAICS-327310 query as plant universe | **KILL** | Forbidden: admits 242 non-GHG/RMX rows while dropping 19/91 kilns incl. Ste. Genevieve. | E307; R6:97–100 |
| Multi-source latent posterior + identifiability map (`IW-02`) | **ADOPT (TARGET)** | Replaces bare point raking: lifted EnSRF over scope-aware public observation operators, with a rendering guard on three separate fields (`DataIdentifiability`, `PosteriorContraction`, `EmpiricalCalibration`); untested until RY2019–2023 & FRS ingest. | IW-02; ADJ §5; X4 A7; C034; GPR A02, A04; IR-20 |
| Variance shrinkage `Var(post)/Var(prior)` as "identifiability" | **AMEND** | Kept only as the prior-relative `PosteriorContraction` diagnostic; it can never set or upgrade `DataIdentifiability` (`INV-TWIN-7`). | GPR A02; IR-20 |
| Exact equality of every world to every public aggregate | **AMEND** | Three-way split: exact identities per world; scope-aware observation operators with error models and reconciliation residuals; exact control totals only when scopes are provably compatible (`ADR-TWIN-07`). | GPR A04; IR-20; E204 |
| Six-list Chapman `N̂` per stratum | **AMEND** | Population unit defined first; predeclared multiple-systems log-linear model with list interactions, or a justified two-list design; partial-identification fallback (`ADR-TWIN-05`). | GPR A03; IR-20; C033 |
| Duplicated asset-confidence formula in §34 | **KILL** | Deleted; the single `IdentityEvidence` model lives in P2 §9.6, with provenance clusters and per-facet freshness (`ADR-TWIN-01`). | GPR A01, EM-22; IR-20 |
| Policy-rank correlation `> 0.95` as the collapse trigger | **AMEND** | Rank correlation is reported but never decisive; collapse needs a decision-relevance `ReductionTest` on regret, tail, feasibility and decision class (`KILL-TWIN-COLLAPSE`). | GPR A24; IR-20 |
| Passive twin over sparse data only | **AMEND → ADOPT** | `CAP-OBSERVE`: the `EvidencePlan` planner compares act now, robust action and measure first, and books predicted vs realized VOI (`ADR-TWIN-08`). | GPR A25, Part V #3, D24; IR-25 |
| Binomial ER gate (`≥86/91`) | **KILL → CENSUS** | Replaced by census verification: every facility typed `Linked` or `Unresolved{reason}`, 0 unexplained `Unresolved`; link correctness is adjudicated, and any population error claim carries Clopper–Pearson bounds with recall and abstention (`GATE-TWIN-ER-02`). | X4 A8; ADJ §5; GPR EM-25 |
| NRMCA ready-mix volume (`377M yd³`) as obs operator | **KILL** | Forbidden: derived from USGS cement shipments, so admitting it double-counts USGS. | E256; IW-02 |
| Multi-adaptive FC-5 seats / self-play promotion | **KILL** | One adaptive seat + separately identified frozen `RivalPolicy` seats from `CON-MS-22`, or scenario-only; `ResearchMultiSeat` never promotes. | ADJ R-06, A-10; Spine §S12; C046 |

### 34.3 Decisions

- **`ADR-TWIN-01` — Bitemporal confidence-scored asset spine (`Tier A–F`) and `fquarry-*` seam.** Every physical
  facility carries an immutable `AssetId` (e.g. `FC-US-CLK-0042`), `AssetTier` (`A_Clinker`, `B_Grinding`,
  `C_Terminal`, `D_RmxSample`, `E_ScmSource`, `F_Products`), bitemporal validity (`valid_from..valid_to`,
  `recorded_at`), append-only `DatedAlias` history (never overwriting former names such as Holcim→Amrize or
  Giant→Heidelberg, `E214`, `DR:159`), and `SiteParentId` linking co-located kiln-feed quarries, kilns, terminals
  and ready-mix yards while keeping separate permit records (`R6:480`). Construction-aggregates quarries stay in
  `franken_aggregates` (`fquarry-*`) linked by `SiteParentId` and content hash (`E002`, `§35`). **Identity
  confidence is not defined here** (GPR A01, EM-22; IR-20). The twin consumes the single `IdentityEvidence` model
  that P2 §9.6 owns (ADR-ID-08) and keeps no copy of its formula: per-facet scores (`Link`, `Existence`,
  `OperatingStatus`, `Capacity`, `Controller`) with per-item decay by the original observation's age, one count
  per provenance cluster, contradicting evidence that lowers the score or sets `Conflicted`, and `Heuristic`
  semantics until P2's `GATE-ID-CAL-01` passes. The former §34 formula, with its wrong parentheses, is deleted: it
  made stale evidence raise confidence and created confidence from no evidence. `FX-TWIN-CONF-01` keeps it as a
  twin-side capsule counterexample beside P2's `FX-ID-CONF-01..06` (IR-22): at initial 0.78 and age = τ it gave
  0.9190665, and with no evidence 0.6321206 (DERIVATION, GPR Part VII). Under §9.6 the same two items (MSHA id
  `0.6·1.0`, NEI ≤ 1 km plus a name `0.5·0.9`) give a Link score of 0.78 at age 0; the id item does not decay, so
  at the NEI item's τ = 10 y the score is 0.666 and never rises with age (DERIVATION: `1 − 0.4·(1 − 0.45/e)`);
  no evidence gives exactly 0. A downstream registry that copies another's identity shares its provenance cluster
  and adds no independent confirmation: counting a copy of the NEI item as a second item would wrongly lift 0.78
  to 0.879 (DERIVATION: `1 − 0.4·0.55²`). An old positive link keeps the site identity valid while the
  `OperatingStatus` facet goes `Stale` on its own clock. Tier A follows §9.6: Link score `≥ 0.90` from `≥ 2`
  independent provenance clusters with no `Conflicted` facet, and a use that needs status also needs
  `OperatingStatus` not `Stale` (`R6:515–521`). The threshold and weights stay ASSUMED until `GATE-ID-CAL-01`
  calibrates them on held-out adjudicated public hard pairs, the sample that `GATE-TWIN-ER-02` also scores for
  link accuracy. Tenant alias fixtures (P2 `GATE-ID-ER-01`) calibrate only the tenant population.
- **`ADR-TWIN-02` — Multi-key + geographic 12-step ER pipeline with census adjudication.** Identity resolution
  anchors on MSHA `Mines.zip` (`SIC 324100`, 201 IDs incl. 102 Abandoned for survivorship) plus
  `ControllerOperatorHistory` (`E300–E302`), joined through EPA FRS national combined → ECHO Exporter → GHGRP
  `PUB_DIM_FACILITY.frs_id` (recovering the 19/91 ECHO drops including Ste. Genevieve, `E307`) → NEI EIS ↔ TRI →
  ICIS-Air/NPDES → geodesic MSHA matching (`≤5 km` + county/name tokens) → SEC CIK (~25 controller aliases) → state
  DOT approved-source lists (Caltrans AML, IDOT, PennDOT B15, NYSDOT 701, FDOT, Ontario MTO DSM 9.25.40; TxDOT
  `OPEN-DATA-TX`) for Tier B/C → EIA-923 8A + EIA-860M for Tier E → ECCC GHGRP ↔ NPRI for Canada (`R6:463–476`).
  Types and golden fixtures land in M0; full census compilation runs in M1 under `KILL-WEDGE-SPLIT` (`ADJ A-11`,
  moving to M2 if the Month-4 2-week box is exceeded). Each joined key records its provenance cluster (an ECHO or
  GHGRP row that carries FRS's id inherits FRS's cluster), so the census counts independent corroboration, not rows
  (GPR EM-22).
- **`ADR-TWIN-03` — Multi-source capacity and flow posterior with identifiability map (`IW-02`, `ADJ §5`, `X4
  A7`).** No bare `f64` plant capacity or output exists in `fconc-core`. Plant clinker capacity, monthly
  clinker/cement output, kiln availability, terminal throughput and inter-district flows are latent states
  conditioned via a lifted ensemble smoother (EnSRF per `E029`) on typed `AggregateObs` operators: (i) multi-year
  RY2019–2023 GHGRP Subpart-H peak CO₂ stratified by 40 CFR 98.83 `CemsMode` (`CombinedSubpartH` vs
  `ProcessOnlySubpartH`); (ii) MYB T5/T3 district capacity, utilization and T10 carrier splits; (iii) monthly USGS
  MIS `T1a+T4` and `T2a+T2b`; (iv) MSHA subunit-30 hours strictly as a `Covariate` operator (never tonnage); (v)
  issuer quarterly sums over controller-mapped plants with `excl_trading` scope flags (`E221`); (vi) ECCC 15-plant
  CO₂ (`E321`); and (vii) audited primary-filing disclosures in CAS with a verified `CapacityMeasure` (P2 §8.7:
  product, capacity kind, reference period, operating calendar, units incl. `MetricTonne` vs `ShortTon`, source
  scope; GPR A06). Every operator is scope-aware with an error model (`ADR-TWIN-07`). Shared instruments in tenant
  telemetry (one scale or moisture probe feeding many batches) enter as shared error terms. Their observation-error
  model is the measurement-system record that P3B §19.8 exports to the twin (its *Export to the twin* item,
  ADR-RMX-17: `ScaleCalibration` curve over the used range, time-valid error envelope, drift process, range of
  validity, load-cell configuration, maintenance events; GPR D24). The twin consumes it unchanged and keeps no
  second measurement model, and a sensor update never rewrites the originally observed evidence (P3B INV-RMX-8).
  **Identifiability is three separate fields** (GPR A02; IR-20):
  1. `DataIdentifiability` (`IdentifiedFunctional`, `PartiallyIdentifiedSet`, `UnidentifiedDirection`) is assessed
     from the observation operators and likelihood alone: the rank and nullspace of the linearized operator Jacobian
     and the feasible set under exact identities;
  2. `PosteriorContraction` is the prior-relative ratio `Var(post)/Var(prior)` with the prior family's digest, a
     diagnostic only (the former `≤0.1 / ≤0.5 / >0.5` bands survive as its display bands);
  3. `EmpiricalCalibration` is held-out coverage and proper scores from P2 §10's `CalibrationReport`, with the
     population it applies to, or `InsufficientEvidence`.

  Narrowing a prior never changes `DataIdentifiability` (`INV-TWIN-7`). A well-identified district sum is shown
  even when the plant split inside it is an `UnidentifiedDirection`, and a plant point estimate never gains
  identified status by tightening assumptions. Renderers print a bare point only for an `IdentifiedFunctional` that
  is `Calibrated` or for a verified disclosure; otherwise they print the identified set or interval with all three
  fields, or refuse (`FCONC-REF-801`). Evidence classes follow `C034` under IR-15's NL-1 ceiling. `Measured` applies
  only to a verified `DisclosedAudited` observation for its own plant-period. `Derived` applies only where a
  district total pins a single plant and the plant and district observation scopes are shown equal (GPR A04).
  Model outputs are at most `ModelledCalibrated`, and `ModelledUncalibrated` until `TwinAdmission`. **Sparse plant
  observations** (GPR R17): a credible dated plant observation from an owner filing or record enters through the
  normal evidence contract with its selection mechanism and definition mismatch recorded. It improves its own
  plant's local estimate and those it constrains through identities; it never upgrades other plants to measured
  status, and it is neither discarded as worthless nor treated as a representative sample.
- **`ADR-TWIN-04` — Multimodal delivered-cost distances, imports and county demand proxy (M2).** Delivered cost is
  `c_od = h_orig + Σ_m r_m·d_od,m + transload + h_dest` solved via `fconc-solve::netsimplex` (lifted integer
  network simplex, `ADJ R-02`) over TIGER roads (Overture transport isolated in `T3` overlay), NTAD rail
  (`TRN-11`) with the STB PUWS 2024 STCC 324 shape, USACE waterways/locks (`TRN-03/04`) + `USGS-17` OGC river
  stage, and 35 customs districts mapped to Tier C port terminals. Import flows explicitly carry the un-surveyed
  independent-importer residual (`1.6 Mt` YTD 2026, `E211`) and flag white-cement entries `<$125/t` as
  misregistered gray (`R6:715`).
  Rates calibrate to MYB 2023 T10 mode shares (`E226`) and FRR/Miller–Osborne priors (`E333–E335`). Monthly USGS
  `T2a+T2b` state demand allocates to counties via `w_c ∝ a·BPS_c + b·QCEW_NAICS23_c + c·NBI_deck_c +
  d·lane_miles_c`, fit on 2016–2021 with zero NRMCA inputs (`E256`). Because the county vector is normalized to the
  observed state total, state-level agreement says nothing about the weights: many wrong county vectors share one
  sum (GPR A05; IR-20). The output is therefore labelled **model-based disaggregation** unless it passes against an
  independent county target with its own observation process (`GATE-TWIN-COUNTY-01`). Candidate targets are
  held-out tenant deliveries by destination county (Shadow), DOT project concrete quantities by project county from
  the letting tabs behind `RL-CON-BID-01` (a sector-partial target, scored as such), and audited project material
  quantities (`OPEN-TWIN-COUNTY`). Out-of-sample 2022–2025 scoring stays for the state aggregates and the proxy
  inputs, reported separately.
- **`ADR-TWIN-05` — Tier D ready-mix multiple-systems estimation on a defined population unit (`C033`,
  `R6:558–570`; GPR A03; IR-20).** Tier D combines six lists: `L1` ECHO 327320/SIC 3273, `L2` OSHA ITA 1,139, `L3`
  NPDES stormwater SIC 3273, `L4` NRMCA directories, `L5` Overture Places `CDLA-Permissive-2.0`, `L6` SEC plant
  lists. They are stratified by state × urbanicity across ~150 PPS counties. The estimand is fixed before the
  estimator: an `RmxFrame` declares the population unit (a physically distinct ready-mix batching site, with
  portable plants flagged; `OPEN-TWIN-RMXUNIT`), reference date, status universe, each list's inclusion rule and the
  unit it actually counts (permit, reporting establishment, directory listing, place, issuer plant), the
  entity-resolution uncertainty of list matching, and the PPS sampling weights. The estimator is a predeclared
  log-linear multiple-systems model over the `2⁶ − 1 = 63` observable capture histories per stratum, with
  list-interaction terms chosen by a registered rule (model averaging over decomposable models with a heterogeneity
  term). A two-list Chapman design `N̂ = (n₁+1)(n₂+1)/(m+1) − 1` is admitted only with a written argument for
  conditional list independence plus sensitivity analyses. Where `N̂` is too sensitive to dependence, the
  partial-identification fallback reports bounds on `N` under a declared maximum list-dependence odds ratio.
  CBP (`6,356`) and QCEW (`5,893`) count establishments, not yards, so they are auxiliary checks rather than truth,
  and their gap is a prompt to define the unit, not a total to force. Why Chapman alone fails (DERIVATION, two lists
  of 100 from a true `N = 200`): overlap 50 (independent) gives `N̂ = 199.0`; positive dependence (overlap 70) gives
  142.7, a 29% undercount; negative dependence (overlap 30) gives 328.1, a 64% overcount. Overlap tables and model
  choices are published per stratum (`fconc twin rmx-frame`). Unsampled counties carry synthetic nodes tagged
  `RmxSynthetic` that are barred from real-asset exports (`FCONC-REF-805`).
- **`ADR-TWIN-06` — Twin role progression, sealed posterior truth (`IW-02`) and single-seat Fence (`R-06`,
  `A-10`).** FC-5 escalates by milestone: **M0–M1** (`CementSpine-0`) tabular observation spine + covariate feed;
  **M2** multimodal delivered-cost and outage/import/ash-retirement scenario twin (`GATE-TWIN-FLOW-01`); **M3**
  antitrust-walled FC-5 gym world. In M3+, `fconc-sealer` calls `fconc twin draw` to sample hidden network states
  (`WorldDraw`) from the posterior. Every sealed world satisfies the exact physical and accounting identities. It
  reproduces each admitted observation operator within that operator's error model (rounding included, `E204`),
  matches exact control totals only where scopes are provably compatible, and carries the `ReconciliationReport`
  that explains source disagreements (`ADR-TWIN-07`; GPR A04; IR-20). It varies freely only where the data
  identify nothing (`IW-02`). Any reduction of the ensemble (a posterior-mean network, a medoid, a few worlds)
  passes the decision-relevance `ReductionTest` first and keeps an uncertainty envelope of representative stress
  worlds (`KILL-TWIN-COLLAPSE`, `GATE-TWIN-COLLAPSE-01`; GPR A24). Promotional runs admit **one adaptive producer
  seat** against separately identified, frozen `RivalPolicy` artifacts drawn from `CON-MS-22` (`RivalConduct`);
  multi-adaptive runs (`ResearchMultiSeat`) never promote. The Fence (`G-TWIN-FENCE`) enforces zero shared rival
  state, zero non-public rival inputs, direction-gated `D-FENCE-RRU`, and fail-closed blocking on anti-competitive
  reaction-attributed gains until `OPEN-FENCE-01` is ruled (`A-10`). Per `C046` (REJECTED), the Fence is strictly
  an engineering safeguard (`H003`), never a claim of legal equivalence or competition-law clearance (`§S13.2`).
- **`ADR-TWIN-07` — Three-way constraint split and a source reconciliation report (GPR A04; IR-20).** Constraints
  are typed `ConstraintKind`:
  1. **exact physical and accounting identities**, enforced on every sampled world: plant mass balance
     (production + receipts + inventory draw = shipments + losses), district sums of plant latents, and
     import/export accounting;
  2. **scope-aware observation operators**, each declaring coverage population (PR in or out, grinding-only in or
     out, the 91-facility GHGRP vs 93-plant MYB bases), time basis, import/trading treatment, revision vintage,
     reporting population, an observation-error model and cross-source covariance, and each yielding a
     reconciliation residual;
  3. **exact control totals**, admitted only with a `ScopeCompatProof` that the scopes match mathematically
     (`FCONC-REF-813`).

  One raw report arriving through two distributors shares one provenance cluster and is fitted once
  (`INV-TWIN-6`). Disagreeing authoritative reports produce a `ReconciliationReport` (`Consistent`,
  `ExplainedResidual{cause}`, `UnexplainedConflict`). The fit never silently widens uncertainty or perturbs latent
  values until every table agrees (`FCONC-REF-814`). Why: physics can conserve exactly while two reported totals
  disagree for valid reasons, and forcing equality makes the system infeasible or pushes compensating errors into
  unobserved plants. The twin's job is to explain the disagreement.
- **`ADR-TWIN-08` — `CAP-OBSERVE`: the observability and evidence-acquisition planner (CAP-OBSERVE is registered by
  P01; home here with P4 §27; GPR A25, Part V #3, D24; IR-25).** An `EvidencePlan` turns nonidentification into a
  product output. For one registered decision it shows which combinations of plant output, inventory, route cost,
  supplier reliability or material performance stay unresolved (the `UnidentifiedDirection` and
  `PartiallyIdentifiedSet` fields). It then compares three arms under the same objective and constraints, using the
  decision's IR-14 `EvaluationEstimator` boundary:
  - **act now**, the best policy under the current posterior;
  - **robust action**, minimax regret over the identified set or a registered uncertainty set;
  - **measure first**, for each `EvidenceOption`: preposterior expected value of sample information minus
    measurement cost, minus the value lost during the measurement delay, with model discrepancy and observation
    error explicit.

  Options span the public twin and tenant operations: a targeted plant disclosure, permitted disclosure, rail
  movement observation, shipment or targeted reconciliation, field inspection, and the D24 measurement-system
  options (checkweight, moisture grab, moisture-sensor calibration, stockpile survey, draw-down experiment, batch
  sample, independent cylinder split, supplier assay). P3B's measurement candidates are admitted as options too
  (P3B X10): a scale calibration curve (`ScaleCalibration`, §19.8), a moisture-probe calibration, a gross-weight
  observation (measured gross ± U, ADR-RMX-13) and maturity sensors (logger observations under a
  `MaturityCalibration`), each priced with its predicted reduction in decision-relevant uncertainty, cost and
  delay, as P3B §19.11's reconciler emits them. Each option is feasible only if App F's rights matrix and
  P2 §7's `ConfLabel` permit the access. An option whose observation is already ingested through any distributor
  (same provenance cluster), or whose information row lies in the span of admitted operators, scores zero
  information and is refused as a purchase (`FCONC-REF-818`) unless it is a registered replication of the
  original. Predicted VOI is registered and witnessed before acquisition. Realized VOI (the decision change and the
  realized regret change, against known truth in Sim) is booked afterwards in the `VoiLedger` without editing the
  prediction (`FCONC-REF-819`), so the acquisition policy itself is scored and improves.

  A realized VOI is a per-act valuation, so it never crosses the seal (IR-28 G03; P4 G-POST-1):
  - each per-plan `VoiRealized` row is `evaluation_only` (P4 K-2), in every world;
  - an agent reads realized VOI only as a `VoiFamilyAggregate`, released after close and over at least k
    exposures (k is P4's OPEN-GYM-14);
  - no aggregate is released for a restored or forked run, or for one with fewer than k exposures;
  - each family keeps a cumulative release ledger, which refuses any aggregate whose difference from one already
    released isolates fewer than k exposures (P3C ADR-FENCE-08's mechanism, extended to sealer-only valuations).

  In observational use on real data (Shadow; Real is closed, IR-11), the calibration of predicted information gain
  is assessed separately from any business effect, and causal business-effect claims wait for a suitable
  registered study. P3B's
  `EvidencePurchase` (§20.8, `CAP-MATLAB`) is the quality-lane instance of an `EvidenceOption`. P4's
  `GATE-GYM-VOI-01` (§27.22, with K-9) is the gym's scoring of this `EvidencePlan`: paired sealed-world
  decision-value gain per dollar and per day against equal-cost random acquisition (regret is a diagnostic only;
  IR-27 F22), with predicted against realized VOI in a `CalibrationReport`,
  and P4 refuses a re-bought cluster with this section's 818. Why: the platform
  becomes an active system for making the industry more observable, not a passive optimizer over sparse data, and
  an extra measurement is sometimes worth more than another optimization pass.

### 34.4 Types and interfaces (`DESIGN`)

```rust
// DESIGN — fconc-core::twin & fconc-wire::exchange (FMT-TWIN-1)
pub enum AssetTier { AClinker, BGrinding, CTerminal, DRmxSample, EScmSource, FProducts }
// Capacity basis is measure.basis, P2 §8.7's CapacitySource {DisclosedAudited, PermitCeiling, PosteriorEnSrf,
// DistrictSharePrior, Unidentified}; PosteriorEnSrf is the twin's EnSRF posterior. P5B's own CapacityBasis enum
// is retired so that one type carries the basis (GPR A06).
pub enum CemsMode { CombinedSubpartH, ProcessOnlySubpartH, Unknown }
// IdentifiabilityClass {Identified, Constrained, PriorDominated} is retired (GPR A02): three fields replace it.

pub enum DataIdentifiability {                  // from observation operators + likelihood only (IR-20)
    IdentifiedFunctional { functional: FunctionalId },                  // e.g. a district sum
    PartiallyIdentifiedSet { bounds: IntervalQ, set_digest: Digest32 },  // feasible set under exact identities
    UnidentifiedDirection { nullspace: Vec<DirectionId> },              // e.g. plant A − plant B in one total
}
pub struct PosteriorContraction { pub var_ratio: Ratio, pub prior_family: Digest32 } // diagnostic only
// It carries every field P2's CalibrationFlag needs, so `epistemic.calibration` is computed from it variant for
// variant, with `n_units` dropped (P4 §29.5; IR-28 G05). `report` is the P2 §10 CalibrationReport + population.
pub enum EmpiricalCalibration { NotAssessed,                            // no calibration run yet
                                InsufficientEvidence { report: CasRef, n_units: u32 }, // independent units,
                                                                        // never n_eff (246)
                                Calibrated { report: CasRef },
                                Miscalibrated { report: CasRef, strata: Vec<StratumId> } }

pub struct CapacityEstimate {                   // NEVER a bare f64 (field structure checked against P2 §8.7)
    pub measure: CapacityMeasure,               // P2 §8.7 owns it: product, capacity kind, reference period,
                                                // operating calendar, mass/time units, source scope,
                                                // uncertainty semantics, evidence basis (GPR A06)
    pub interval: IntervalQ<MassRate>,          // in the measure's units; never an implicit "tpy"
    pub interval_semantics: IntervalSemantics,  // PosteriorCredible | IdentifiedSet | Frequentist | Disclosed
    pub posterior_digest: Option<Digest32>,     // posterior provenance, kept apart from the definition
    pub identifiability: DataIdentifiability,
    pub contraction: PosteriorContraction,
    pub calibration: EmpiricalCalibration,
    pub evidence_class: EvidenceClass,          // IR-15 NL-1 ceiling; Derived needs plant/district scope equality
    pub vintage_span: (u16, u16),
}

pub enum ConstraintKind {                       // GPR A04; IR-20
    ExactIdentity { law: IdentityLaw },         // enforced on every world
    Observation(ObservationOperator),           // scope-aware, error model, residual
    ExactControlTotal { op: ObservationOperator, compat: ScopeCompatProof }, // only with a proof
}
pub struct ObservationOperator {
    pub source: SourceId, pub provenance_cluster: ProvenanceClusterId, // one raw report is fitted once
    pub coverage: CoverageScope,                // population; PR in/out; grinding-only in/out
    pub time_basis: TimeBasis, pub import_trading: ImportTradingTreatment, pub vintage: RevisionVintage,
    pub error: ObsErrorModel,                   // rounding, reporting, revision, shared-instrument terms (D24)
    pub cross_cov: Vec<(OperatorId, CovTerm)>,
}
pub struct ReconciliationReport { pub residuals: Vec<NamedResidual>,
    pub verdict: ReconcileVerdict }             // Consistent | ExplainedResidual { cause } | UnexplainedConflict

pub struct RmxFrame {                           // GPR A03: define the unit before choosing the estimator
    pub unit: PopulationUnit, pub reference_date: ConcreteTime, pub status_universe: StatusUniverse,
    pub lists: Vec<ListSpec>,                   // inclusion rule, unit counted, ER-uncertainty model
    pub pps_weights: Vec<(StratumId, Ratio)>,
    pub model: MseModel,                        // LogLinear { interactions } | TwoList { justification }
    pub fallback: PartialIdBounds,              // bounds on N under a declared max dependence odds ratio
}

pub struct ReductionTest {                      // GPR A24: required before any ensemble collapse
    pub decision_class: DecisionClassId, pub draws: u32,
    pub expected_regret: IntervalQ<Money>,      // reduced-model decision vs full-ensemble optimum
    pub tail_gap: IntervalQ<Money>,             // CVaR from the realized loss distribution (IR-14)
    pub infeasible_draws: u32, pub mean_state_admissible: bool,
    pub rank_corr: Ratio,                       // reported, never decisive alone
    pub stress_worlds: Vec<u16>,                // retained uncertainty envelope
}

pub struct EvidencePlan {                       // CAP-OBSERVE (GPR A25, Part V #3, D24; IR-25)
    pub decision: DecisionRef, pub objective: EstimatorRef, // IR-14 estimator; same constraints for all arms
    pub act_now: ArmValue, pub robust_action: ArmValue,
    pub measure_first: Vec<(EvidenceOption, ArmValue)>,
    pub predicted: VoiForecast,                 // registered and witnessed before acquisition
    pub realized: Option<VoiRealized>,          // appended later in the VoiLedger; never edits `predicted`;
                                                // set only in the sealer's copy: every agent-reachable copy
                                                // carries None (G-POST-1; IR-28 G03)
}
pub struct VoiRealized {                        // P4 K-2 access class: evaluation_only, in every world (IR-28 G03)
    pub plan: DecisionRef,                      // one per-plan row; never in an agent-reachable type, envelope or log
    pub decision_changed: bool,                 // the decision change the purchase caused
    pub regret_change: Option<Money>,           // Sim: realized regret change against known truth, from the
                                                // paired CRN replay without the purchase (P4 K-9)
    pub info_gain: Ratio,                       // realized information gain on the targeted functional
    pub replay: Option<Digest32>,               // the K-9 paired replay (Sim)
}
pub struct VoiFamilyAggregate {                 // the only realized-VOI shape an agent reads (`observe ledger`)
    pub family: FamilyDigest, pub exposures: u32, // released only after close and over >= k exposures (OPEN-GYM-14)
    pub predicted_total: Money, pub realized_total: Money,
    pub calibration: CasRef,                    // the information-gain CalibrationReport (GATE-OBS-02)
    pub release_seq: u32,                       // its place in the family's cumulative release ledger
}
pub struct EvidenceOption {
    pub kind: EvidenceKind,                     // PlantDisclosure | RailMovement | Checkweight | MoistureGrab |
                                                // StockpileSurvey | DrawDown | CylinderSplit | SupplierAssay | ...
    pub informs: Vec<DirectionId>,              // the unidentified directions or functionals it targets
    pub cost: Money, pub delay: Span,
    pub access: RightsCheck,                    // App F rights matrix + P2 §7 ConfLabel
    pub discrepancy: DiscrepancyModel,
    pub origin_cluster: Option<ProvenanceClusterId>, // already-ingested original -> zero information
}

pub struct AssetRecord {
    pub asset_id: AssetId,                      // e.g. FC-US-CLK-0042 (immutable)
    pub tier: AssetTier,
    pub site_parent_id: Option<SiteParentId>,   // links co-located fquarry-* quarry, kiln, terminal, RMX
    pub canonical_name: String,
    pub aliases: Vec<DatedAlias>,               // append-only (DR:159)
    pub location: GeoClaim,                     // lat, lon, precision_m, fips, usgs_district, faf6_zone
    pub status: DatedStatus,                    // Active | Idle | Intermittent | Closed | Planned
    pub controller: DatedEntityRef,             // MSHA ControllerOperatorHistory -> SEC CIK
    pub clinker_capacity: Option<CapacityEstimate>,
    pub cement_capacity: Option<CapacityEstimate>,
    pub cems_mode: CemsMode,
    pub external_ids: ExternalIdSet,            // msha[], frs, ghgrp, eis, tri, air[], npdes[], eia, dot[], cik, eccc
    pub identity: IdLink,                       // P2 §9.6: Vec<IdentityEvidence> + per-facet FacetScore (Link,
                                                // Existence, OperatingStatus, Capacity, Controller; Stale per
                                                // facet); no formula here (GPR A01, EM-22)
    pub valid_time: ValidityWindow,
    pub recorded_at: ConcreteTime,
    pub evidence: Vec<EvidenceItem>,
}

pub struct WorldDraw {                          // minted ONLY by fconc-sealer (INV-P1, IW-02)
    pub posterior_digest: Digest32,
    pub member_index: u16,                      // orthogonal-array / posterior member
    pub oa_axes: Vec<(TruthAxisId, u8)>,        // includes CON-MS-22 RivalConduct, CON-MS-25 JurisdictionFacts
    pub identities_ok: bool,                    // every ExactIdentity holds in this world (GPR A04)
    pub reconciliation: Digest32,               // ReconciliationReport for its observation operators
    pub obligations: LicenceObligations,        // redistribution granted for every ancestor (INV-DATA-2)
    pub conf: ConfLabel,                        // P2 §7; Public for gym worlds
}
```

### 34.5 Invariants and guards

- **`INV-TWIN-1` (Identifiability rendering guard, `G-TWIN-ID`; GPR A02; IR-20):** No renderer, CLI verb or export
  may emit a bare point estimate unless the quantity is an `IdentifiedFunctional` whose `EmpiricalCalibration` is
  `Calibrated`, or a verified disclosure for its own plant-period. A `PartiallyIdentifiedSet` renders its identified
  set and prior-family interval; an `UnidentifiedDirection` or `CapacitySource::Unidentified` asset renders the
  identified functional it belongs to (e.g. the district sum) and its interval. Every rendering carries all three
  fields; anything else refuses with `FCONC-REF-801` (`IW-02`, `E018` pattern). `PosteriorContraction` alone never
  licenses a point.
- **`INV-TWIN-2` (Identities exact, observations reconciled, no circularity, `G-TWIN-AGG`, `G-TWIN-CIRC`,
  `G-TWIN-RECON`; GPR A04; IR-20):** Every posterior `WorldDraw` MUST satisfy every `ExactIdentity`. It reproduces
  admitted USGS `T1a/T4`, `T2a+T2b` and MYB T5/T10 observations within their operators' error models (published
  rounding, `E204`, included). It holds exact control totals only under a `ScopeCompatProof` (`FCONC-REF-813`), and
  records every disagreement in its `ReconciliationReport` (`FCONC-REF-814`). NRMCA ready-mix volume (`E256`) is
  barred from the observation operator registry (`FCONC-REF-804`).
- **`INV-TWIN-3` (Sealer isolation of posterior draws, `INV-P1`):** `fconc twin draw` is executable ONLY under the
  `fconc-sealer` OS user; agents see posterior summaries and the three identifiability fields
  (`DataIdentifiability`, `PosteriorContraction`, `EmpiricalCalibration`), never the hidden `WorldDraw`
  assigned to a confirmation episode (`FCONC-REF-808`).
- **`INV-TWIN-4` (Synthetic ready-mix non-laundering):** Tier D `RmxSynthetic` nodes and capture–recapture `N̂`
  strata MUST NEVER be exported as `Observed` real-world facility records (`FCONC-REF-805`).
- **`INV-TWIN-5` (Single adaptive seat & Fence isolation, `INV-P8`, `G-TWIN-FENCE`):** FC-5 promotional runs allow
  at most one adaptive producer seat; rival seats run frozen `RivalPolicy` artifacts with zero shared state or
  non-public rival inputs; real-world pricing advice to real parties is unconditionally refused (`FCONC-REF-809`).
- **`INV-TWIN-6` (One original observation counts once, `G-TWIN-PROV`; GPR A01, A04, A25, EM-22):** Identity
  evidence, observation operators and `EvidencePlan` options key on `ProvenanceClusterId`. Copies of one disclosure
  through several distributors or registries never add independent evidence, never enter a fit twice and never
  earn VOI (P2's `FCONC-REF-243`; `FCONC-REF-818`).
- **`INV-TWIN-7` (Priors never change identifiability; GPR A02):** `DataIdentifiability` is a function of the
  observation operators, exact identities and likelihood only. A narrower prior, a reparameterization or a
  duplicated observation leaves it unchanged; a change refuses with `FCONC-REF-812` (exit 8).
- **`INV-TWIN-8` (Decision-relevant reduction, `G-TWIN-REDUCE`; GPR A24):** No reduced model (posterior mean,
  medoid, subset) replaces the ensemble for a decision class unless its `ReductionTest` passes, and every reduction
  keeps its stress-world envelope (`FCONC-REF-817`).
- **`INV-TWIN-9` (Predicted before realized VOI, `G-OBS-VOI`; GPR A25):** An `EvidencePlan`'s predicted VOI is
  registered and witnessed before the acquisition; realized VOI is appended later and never edits it; information-gain
  calibration and business effect are reported separately (`FCONC-REF-819`). Realized VOI is an `evaluation_only`
  row that an agent reads only as a per-family aggregate after close (§34.3; IR-28 G03).
- **`INV-TWIN-10` (County outputs carry their validation status; GPR A05):** County demand renders as
  `ModelBasedDisaggregation` unless it has passed `GATE-TWIN-COUNTY-01` against an independent county target; a
  state-sum match never labels a county vector validated (`FCONC-REF-816`).
- **`INV-TWIN-11` (Releases over restricted populations use P3C's one auditor; P3C X12, ADR-FENCE-08; IR-15):** A
  twin or data-lane aggregate whose inputs have a `ConfLabel` with `restricted_population()` true (P2 §7.4) is
  released only after P3C's `audit_release` passes against that population's append-only `ReleaseLedger`. Examples
  are a Shadow district or company total that includes `Tenant(t)` telemetry, and a district sum next to a
  publisher-withheld USGS `"W"` cell, which the data lane carries as a `Cbi{source}` restriction. The auditor
  allows registered templates only (716). It runs the span check after subtracting admitted public tables (714),
  the registered (n, k)-dominance rule (715) and the tenant scope (711). P5B keeps no second auditor.
  `FCONC-REF-803` stays the refusal for a direct request for a `"W"` cell, and the ledger also refuses the
  differencing route (a national total minus the other districts released across several requests).

### 34.6 Refusals (`FCONC-REF-800..821`; Spine §S10 block `800–849`)

| Code | Name | Exit | Trigger | Fix hint |
|---|---|---:|---|---|
| `FCONC-REF-800` | `PlantOutputNotPublicFact` | 3 | Caller requests `Measured` plant clinker/cement output for an undisclosed facility (`C031`). | Query `fconc twin identify --asset <id>` for the three identifiability fields and the interval. |
| `FCONC-REF-801` | `NonIdentifiedBarePoint` (was `PriorDominatedBarePoint`) | 3 | Attempt to render/export a bare point for a latent that is not a `Calibrated` `IdentifiedFunctional` or a verified disclosure (`IW-02`; GPR A02). | Request `--with-intervals` (identified set + three fields) or aggregate to the identified functional (district support, `USGS` T1a/T5). |
| `FCONC-REF-802` | `CbiDerivedAsObserved` | 3 | Exporting a GHGRP/CO₂-derived capacity or output with `EvidenceClass::Measured` (`E275`). | Retain the twin posterior's `CapacitySource::PosteriorEnSrf` basis (P2 §8.7) and `Derived`/`ModelledUncalibrated` class. |
| `FCONC-REF-803` | `DistrictWithheldCell` | 3 | Query requests un-masked numeric output for a USGS `"W"` district (e.g. PR clinker, `R6:587`). | Handle `KnowledgeState::Redacted` explicitly or query a multi-district sum, which passes P3C's `audit_release` (`INV-TWIN-11`). |
| `FCONC-REF-804` | `CircularObservationOperator` | 3 | Registering NRMCA volume (`E256`) or a USGS-derived series as an independent twin operator. | Remove derived series from operator registry; retain primary USGS MIS/MYB only. |
| `FCONC-REF-805` | `SyntheticRmxAsRealAsset` | 3 | Exporting an unsampled `RmxSynthetic` node without `synthetic = true` stratum provenance (`C033`). | Filter to verified PPS sample counties or include `RmxSynthetic` stratum tag. |
| `FCONC-REF-806` | `UnadmittedTwinForConfirmation` | 7 | Seeding confirmation worlds from a posterior lacking `TwinAdmission` (`GATE-TWIN-LANE-01`). | Pass 12-month first-print `TwinAdmission` under the lane's registered score (P2 §10.5) or run scenario-only (`--scenario-only`). |
| `FCONC-REF-807` | `UnresolvedCensusPlant` | 8 | Tier A compile emits an unexplained `Unresolved` GHGRP/MSHA/MYB discrepancy (`X4 A8`). | Inspect `fconc twin reconcile` and record explicit `Unresolved{reason}` disposition. |
| `FCONC-REF-808` | `SealerOnlyWorldDraw` | 7 | Non-sealer caller invokes `fconc twin draw` for a confirmation run (`INV-P1`). | Invoke through `fconc-sealer` confirmation service; use `twin scenario` for discovery. |
| `FCONC-REF-809` | `TwinFenceOrPricingAdvice` | 7 | Multi-adaptive promotional request or real-party pricing recommendation on FC-5 (`INV-P8`). | Use one adaptive seat with frozen `RivalPolicy` or mark `ResearchMultiSeat` (non-promotional). |
| `FCONC-REF-810` | *Withdrawn; never emitted* | — | Reserved so the code is not reused. A capacity disclosure that lacks an explicit clinker-vs-cement product or capacity kind at ingest (`E219`) is P2's `FCONC-REF-166` `CapacityBasisUnstated`; a missing ton basis is P2's `FCONC-REF-162` (IR-27 F12; IR-26 L3; one condition, one code; IR-22). | Emit 166 at ingest; populate a full P2 §8.7 `CapacityMeasure` from the primary CAS filing. |
| `FCONC-REF-811` | *Withdrawn; never emitted* | — | Reserved so the code is not reused. A capacity used across product or kind is P2's `FCONC-REF-166` `CapacityBasisUnstated`; across period, calendar or scope, P2's `FCONC-REF-171` `SupportMismatch`; an unstated ton basis, P2's `FCONC-REF-162` (P2 retired 174 under IR-26 L3; one condition, one code; IR-22). | Emit 166, 171 or 162; convert through P2 §8.7 `CapacityMeasure` with an explicit operating calendar. |
| `FCONC-REF-812` | `IdentifiabilityChangedByPrior` | 8 | `DataIdentifiability` differs between two fits that differ only in prior, parameterization or duplicated observations (GPR A02). | Recompute status from the operators and likelihood; report the prior effect in `PosteriorContraction`. |
| `FCONC-REF-813` | `ScopeIncompatibleControlTotal` | 3 | A published total admitted as an exact control without a `ScopeCompatProof` (GPR A04). | Admit it as a scope-aware `ObservationOperator` with an error model and residual. |
| `FCONC-REF-814` | `SilentReconciliation` | 8 | A fit perturbed latents or widened uncertainty to force source agreement without a `ReconciliationReport` residual (GPR A04). | Re-fit with named residuals; inspect `fconc twin residuals`. |
| `FCONC-REF-815` | *Withdrawn; never emitted* | — | Reserved so the code is not reused. Counting or fitting one `ProvenanceClusterId` twice, for identity or for any twin operator, is P2's `FCONC-REF-243` `ProvenanceClusterDoubleCount` (NL-14; IR-22). | Emit 243; collapse to the original disclosure and keep distributor copies as locators only. |
| `FCONC-REF-816` | `CountyAllocationAsValidated` | 3 | A county demand vector labelled validated or observed with no independent county target (GPR A05). | Label `ModelBasedDisaggregation`, or run `GATE-TWIN-COUNTY-01` against a registered target. |
| `FCONC-REF-817` | `CollapseWithoutReductionTest` | 8 | A posterior-mean or reduced network used for a decision class without a passing `ReductionTest` or without its stress worlds (GPR A24). | Run `fconc twin reduce --decision-class <id>`; keep the stress-world envelope. |
| `FCONC-REF-818` | `RedundantEvidencePurchase` | 3 | An `EvidenceOption` would re-buy an observation already ingested (same provenance cluster) or one in the span of admitted operators (GPR A25). | Choose an option that informs an unidentified direction, or register it as an explicit replication study. |
| `FCONC-REF-819` | `VoiUnregistered` | 3 | Realized VOI claimed without a predicted VOI registered and witnessed before acquisition, or the prediction edited afterwards (GPR A25). | Register the `EvidencePlan` first (`fconc observe plan`); append the realized observation with `fconc observe record`. |
| `FCONC-REF-820` | `MultiListEstimatorUnderspecified` | 3 | A Tier D estimate run without a declared population unit, reference date, status universe, list inclusion rules or registered model (GPR A03). | Declare the `RmxFrame`, then run the registered multiple-systems model or the partial-identification bounds. |
| `FCONC-REF-821` | `ErAccuracyOverclaim` | 3 | An ER report claims a population false-merge bound tighter than its one-sided 95% Clopper–Pearson upper bound, or omits recall or abstention counts (GPR EM-25). | Report counts and CP intervals by hard-case family; restate the bound the sample supports. |

### 34.7 Verbs (`fconc twin <verb>`)

- `fconc twin build --vintage <YYYY-MM> [--tiers A,B,C,E]` — executes ER compilation (`fconc-ingest`), updates
  `fconc-projection`, and emits `FMT-TWIN-1` with census report.
- `fconc twin reconcile --vintage <YYYY-MM> [--json]` — audits every GHGRP/MSHA/NEI/MYB facility into `Linked` or
  `Unresolved{reason}` (Ste. Genevieve regression always checked).
- `fconc twin fit --vintage <YYYY-MM> --ensemble-n <N>` — fits the multi-source capacity and flow posterior and
  writes the three-field identifiability map, the `ReconciliationReport` and the `TwinClosure` KAT report.
- `fconc twin identify --asset <AssetId> [--json]` — read verb returning `AssetRecord` (with `IdentityEvidence` and
  per-facet freshness), `CapacityEstimate` with its `CapacityMeasure` and interval semantics,
  `DataIdentifiability`, `PosteriorContraction`, `EmpiricalCalibration`, and full evidence array.
- `fconc twin residuals --vintage <YYYY-MM> [--json]` — the source `ReconciliationReport`: named residuals,
  scope differences and cross-source covariance per operator pair (GPR A04).
- `fconc twin rmx-frame --stratum <id> [--json]` — the declared `RmxFrame`, the 63-history overlap table, the
  registered model, `N̂` with intervals and the partial-identification bounds (GPR A03).
- `fconc twin reduce --decision-class <id> --posterior <digest>` — runs the `ReductionTest` (regret, tail,
  feasibility, mean-state admissibility, rank correlation) and names the stress worlds it retains (GPR A24).
- `fconc observe plan --decision <DecisionRef> [--budget <money>] [--horizon <span>] [--json]` — `CAP-OBSERVE`:
  emits the `EvidencePlan` (act now vs robust action vs measure first, ranked options with cost, delay, access and
  predicted VOI) and registers the prediction with a witness (GPR A25).
- `fconc observe record --plan <id> --snapshot <digest>` — appends the realized observation to the `VoiLedger`,
  never editing the prediction. The realized VOI row that follows is booked as an `evaluation_only`
  `VoiRealized` (by the sealer in Sim, P4 K-9) and is never returned to the caller (IR-28 G03).
- `fconc observe ledger [--json]` — the caller's predicted VOI per plan and option kind; realized VOI only as
  `VoiFamilyAggregate`s after close, over at least k exposures and through the family's release ledger (§34.3),
  never per plan and never for a restored or forked run; the information-gain `CalibrationReport`; and
  business-effect results kept in a separate column.
- `fconc twin route --from <AssetId|CustomsDist> --to <CountyFips> [--mode road|rail|water|auto]` — M2+
  delivered-cost distance and mode breakdown (`fconc-solve::netsimplex`), warning if `T3` ODbL overlay is
  requested.
- `fconc twin scenario --shock <outage|ash_retirement|river_stage|import_freight> --params <file>` — M2+
  counterfactual scenario run returning conservation-checked district flows (read-only; never emits promotion
  receipts).
- `fconc twin draw --posterior <digest> --n <K> --for <FC-1..FC-5>` — **sealer-only** verb (`fconc-sealer`,
  `INV-P1`) sampling sealed `WorldDraw` members for gym evaluation.

### 34.8 Agent visibility, envelope contract and world permissions

All `fconc twin` and `fconc observe` verbs return `FMT-ENV-1` exactly as P4 §29.5 defines it (its `Envelope`
struct; IR-28 G05), with P4's lane fields. This section names only what the twin puts in it:
- at the top level beside `data`, as P4 §29.5 lists them: `obligations`, `conf`, the three identifiability
  fields (`data_identifiability`, `posterior_contraction`, `empirical_calibration`) and `warnings[]` (`AT_RISK`
  for a GHGRP-fed operator whose source is `SourceLifecycle::AtRisk`, `UNIDENTIFIED_DIRECTION`, `PARTIAL_SET`,
  `CONTRACTION_ONLY`, `CALIBRATION_INSUFFICIENT`, `RECONCILIATION_RESIDUAL` and `MODEL_BASED_DISAGGREGATION`);
- inside `data`: the `posterior_digest`;
- inside `epistemic`: the eight hard-false flags at `epistemic.no_claim` (`§S13.2`), the evidence class at
  `epistemic.weakest_class`, and `epistemic.calibration`, which is computed from `empirical_calibration` and never
  copied (§34.4). There is no top-level `evidence_class`;
- when blocked: P2's `RefusalBody` plus P4's `RefusalExplanation`, with `exit` only at the top level;
- `next_actions[]`. Examples: `fconc twin identify --asset <id>` on `FCONC-REF-800/801`; `fconc observe plan
  --decision <id>` when an unidentified direction is decision-relevant.

| World | What an agent sees | Permitted verbs | Prohibited actions |
|---|---|---|---|
| **Sim** | Public-data-consistent market observations, asset locations, identifiability maps (three fields) and own-seat state. | `twin identify`, `twin route`, `twin scenario`, `twin residuals`, `twin reduce`, `observe plan` / `record` / `ledger` (on discovery snapshots; the sealer books realized VOI against known truth as `evaluation_only` rows, and `observe ledger` returns per-family aggregates only, after close; IR-28 G03). | Calling `twin draw` (`FCONC-REF-808`), reading rival seat state or hidden plant splits, reading a per-plan realized VOI, self-play promotion. |
| **Replay** | Historical bitemporal `AssetRecord` and `AggregateObs` slices strictly `recorded_at <= t_dec`. | `twin identify --as-of`, `twin reconcile --as-of`, `twin scenario`. | Using post-`t_dec` M&A ownership spells or revised MYB totals in historical backtests. |
| **Shadow** | Public twin fused with tenant-owned private plant/terminal telemetry in a `Tenant(t)` `ConfLabel` compartment behind the `Desk{firm, desk}` wall (`R-10`), with measurement-system error terms (D24). | `twin identify`, `twin route`, `twin scenario` (tenant-scoped); `observe plan` / `record` (predicted VOI registered; information-gain calibration only). | Cross-tenant pooling, leaking `Tenant(t)`-labelled capacity into public twin exports (P2's `FCONC-REF-211`; IR-27 F10), claiming a causal business effect from realized VOI. |
| **Real** | Closed in this program (IR-11). The row defines the contract for later: audited `AssetRecord` census, labelled intervals with all three identifiability fields, and `TwinAdmission` scorecard. | Read-only diligence (`twin identify`, `twin reconcile`, `twin route`). | Pricing recommendations to real parties (`FCONC-REF-809`), citing unidentified or partially identified latents as measured facts. |

### 34.9 Gates, closure known-answer tests and kill criteria

- **`GATE-TWIN-ER-01` (M1, or M2 under `KILL-WEDGE-SPLIT` — Census ER Gate; `X4 A8`, `ADJ §5`; GPR A06):** Census
  (not binomial) over all 91 GHGRP RY2023 Subpart-H facilities, all 99 active, idled or intermittent MSHA ids with
  primary SIC 324100 (84 typed Facility, 13 Surface and 2 Underground: MSHA types an integrated plant by its
  quarry), and the **93 MYB 2023 T5 clinker plants**. The 93 is an aggregate inventory: MYB's district control
  records are enumerated separately, and the aggregate table supplies no 93 plant-level public records. Every record
  resolves to `Linked{frs, msha, ≥2 independent provenance clusters}` or `Unresolved{reason}` with **0 unexplained
  `Unresolved`**, and the linked plant list reconciles to the 93-plant count district by district. Ste. Genevieve
  (`1007563` / `110017697429`) MUST link via FRS (`E307`). Every Tier A link is adjudicated by a named reviewer.
  That is a census of the population at that vintage, so it reports exact counts, not a sampled bound. Failure arms
  **`KILL-TWIN-ER`**.
- **`GATE-TWIN-ER-02` (M1 hard pairs, or M2 under `KILL-WEDGE-SPLIT`; M2 representative sample — Public Link Accuracy;
  GPR EM-25, EM-22, A01; IR-20):** A held-out adjudicated public sample, scored before any weight or threshold is
  tuned. At M1 it holds `≥ 200` hard pairs, stratified as `≥ 30` per hard-case family (adjacent plants, shared
  corporate names, co-located terminals, site splits, name changes, acquisitions). At M2 it grows into the sample of
  P2's `GATE-ID-CAL-01` (`≥ 600` pairs, `≥ 100` per family), plus a separate representative random sample of
  operational links. Both are reported. Per family it prints true links, accepted links, false merges, missed links,
  abstentions and one-sided 95% Clopper–Pearson bounds, counting clustered aliases as one independent case. Pass
  (TARGET):
  - observed false merges `≤ 1/200`, an acceptance tolerance and not a population guarantee;
  - one-sided 95% recall lower bound `≥ 0.85` (e.g. 190/200 gives 0.9167);
  - abstention `≤ 10%`, so a matcher that accepts nothing cannot pass.

  Claims are bounded by the sample (DERIVATION): 0/200 supports only `≤ 1.487%` (`1 − 0.05^{1/200}`); 1/200
  supports only `≤ 2.350%`; a `≤ 0.5%` claim needs `≥ 598` zero-error independent cases
  (`ln 0.05 / ln 0.995 = 597.65`). An overclaim refuses `FCONC-REF-821`. The calibration verdict is
  `GATE-ID-CAL-01`'s (P2 §9.7: a `CalibrationReport` over score deciles); this gate scores link accuracy on the
  same pairs, and until that verdict is `Calibrated` the score is labelled `Heuristic`. Duplicate-cluster probes
  must not raise the score, and strong contradictory coordinates or ids must lower it or open a conflict. Failure
  arms **`KILL-TWIN-ER`** for the affected tiers.
- **`GATE-TWIN-CAP-01` (M1 first pass, or M2 under `KILL-WEDGE-SPLIT`; M2 held-out — Held-Out Capacity Posterior
  Gate; `X4 A7`; GPR A05, A06, R17):** Whole companies and vintages are reserved before any prior or weight is
  tuned. Leave-one-company-out evaluation runs **before any disclosure override** across `≥ 3` companies whose
  audited primary filings are in CAS with a verified `CapacityMeasure` (excluding unverified `REPORT` row `E218`).
  - **Metric.** "MAE ≤ 20%" means plant-level MAPE: the unweighted mean over held-out disclosed plants of
    `|ĉ_p − c_p| / c_p` in one `CapacityMeasure`, the metric of X4's 25.6% single-year baseline. Capacity-weighted
    WAPE `Σ|ĉ − c| / Σc` is reported beside it.
  - **Intervals.** Company-cluster intervals, printing the number of independent companies, the disclosed plants
    and the disclosure-selection mechanism.
  - **Correlated failure.** A company-wide systematic bias fails the gate: any held-out company whose signed mean
    percentage error exceeds `±20%` fails it whatever the pooled MAPE.
  - **Coverage.** The 90%-interval coverage verdict is P2's `CalibrationReport` computed on the independent unit
    the cluster design names (held-out companies, or plant clusters within them), with cluster-robust or
    exact-cluster intervals. n_eff never enters it (P2's 246; IR-19). The verdict rule is ADR-FCST-07's:
    `Calibrated` when the coverage interval contains 0.90 at the registered minimum count, `Miscalibrated` when it
    excludes 0.90, otherwise `InsufficientEvidence`. The registered minimum is 50 independent units, the count at
    which an observed 0.90 gives a two-sided 90% Clopper–Pearson interval inside `[0.80, 0.98]` (45/50 gives
    0.801–0.960; 36/40 gives 0.786–0.965; DERIVATION). With fewer units, coverage is `InsufficientEvidence` and
    the gate decides on the MAPE and bias rules alone.
  - **Sparse anchors.** Withheld sparse plant observations (GPR R17) score predictive calibration separately from
    aggregate fits.

  Until passed, the default ships **`KILL-TWIN-CAP`**'s fallback: MYB district control totals plus `Unidentified`
  undisclosed plants. Its records (IR-28 G01):
  - a pass;
  - with 3 or more reserved companies, any MAPE or bias failure, or a `Miscalibrated` coverage verdict, fires
    `KILL-TWIN-CAP` (`ModelInvalid`). The MAPE and bias rules are fixed thresholds on the held-out companies'
    point errors, not tests, so they need no power register and have no IE outcome. A pass reads the same
    companies and thresholds, so every run on 3 or more companies ends in a pass or this kill;
  - fewer than 3 reserved companies with a verified `CapacityMeasure` (`OPEN-TWIN-BASIS`) means the gate cannot run,
    so it records `NotRun{too_few_units}` (IR-28 D5, G08), not an IE verdict. The record is terminal: the
    plant-level capacity claim stays refused (fail-closed), the fallback ships, and nothing is quarantined;
  - with fewer than 50 independent units, the coverage leg records `NotRun{too_few_units}` (IR-28 D5), and the
    gate decides on the MAPE and bias rules. The `CalibrationReport`'s own coverage verdict stays
    `InsufficientEvidence` (ADR-FCST-07's rule), so the posterior carries no calibration claim.
- **`GATE-TWIN-CAPM-01` (M0 — CapacityMeasure Discipline; GPR A06; IR-20):** P2's `FX-CAP-MEAS-01` (in
  `GATE-UNIT-01`) run on the twin's own paths (ingest, posterior export, `twin identify`, sealed worlds), plus the
  registry check. 4/4 fixtures:
  - `FX-TWIN-CAPM-01`: a cement capacity used as clinker capacity refuses P2's `FCONC-REF-166`;
  - `FX-TWIN-CAPM-02`: a calendar-year total used as an instantaneous rate, with no operating calendar, refuses
    P2's `FCONC-REF-171`;
  - `FX-TWIN-CAPM-03`: a short-ton figure silently treated as metric tonnes refuses P2's `FCONC-REF-162`;
  - `FX-TWIN-CAPM-04`: a generated-registry check (IR-22) shows that `CapacityEstimate.measure` matches P2 §8.7's
    `CapacityMeasure` field for field.
- **`GATE-TWIN-IDENT-01` (M0 toy, M1 real operators — Identifiability Is Not Contraction; GPR A02; IR-20):** 6/6
  fixtures. In each, `DataIdentifiability` is unchanged by the prior variation, and the interval or feasible set
  under every prior family is printed:
  - `FX-TWIN-IDENT-01`, two plants and one total: an exact district total `T = 2,000 kt` over plants A and B. The
    sum is `IdentifiedFunctional`, `A − B` is an `UnidentifiedDirection`, and each plant is a
    `PartiallyIdentifiedSet` `[max(0, T − cap_B), min(cap_A, T)]`. A ±1% prior on A's share drives
    `PosteriorContraction` toward 0 and changes no status.
  - `FX-TWIN-IDENT-02`: strongly correlated priors (`ρ_AB = −0.99`) leave the status unchanged.
  - `FX-TWIN-IDENT-03`: rescaling parameters (kt ↔ short tons; shares ↔ levels) leaves the status unchanged.
  - `FX-TWIN-IDENT-04`: three defensible priors (uniform share, capacity-proportional, CO₂-proportional) give one
    feasible set and three printed intervals.
  - `FX-TWIN-IDENT-05`: the same total through two distributors (one provenance cluster) is fitted once, and the
    posterior is unchanged.
  - `FX-TWIN-IDENT-06`: a plant with an informative audited prior and its own disclosure operator is
    `IdentifiedFunctional` while `var_ratio ≈ 0.95`.

  A planted status change by prior refuses `FCONC-REF-812`.
- **`GATE-TWIN-RECON-01` (M1 — Constraint Split & Reconciliation; GPR A04; IR-20):** 5/5 fixtures plus planted
  refusals:
  - `FX-TWIN-RECON-01`: incompatible-but-plausible totals (the MYB 93-plant basis vs the 91-facility GHGRP basis,
    PR in or out) give `ExplainedResidual{CoverageScope}`, neither infeasibility nor compensation in unobserved
    plants;
  - `FX-TWIN-RECON-02`: physical mass balance holds in every world while two reported totals disagree;
  - `FX-TWIN-RECON-03`: one raw report through two distributors is fitted once, and a planted double fit refuses
    P2's `FCONC-REF-243`;
  - `FX-TWIN-RECON-04`: a first print and its cross-year revision enter as two vintages of one operator with a
    revision-error model, not as two observations;
  - `FX-TWIN-RECON-05`: an operator covering 14 of 18 districts admits only its covered scope, and its use as a
    national exact control refuses `FCONC-REF-813`.

  A planted silent reconciliation refuses `FCONC-REF-814`.
- **`GATE-TWIN-MSE-01` (M1 simulation, M2 real strata — Ready-Mix Multiple-Systems Validity; GPR A03; IR-20):** A
  registered simulation runs `≥ 1,000` replicates per scenario family: positive and negative list dependence,
  structural non-capture groups (e.g. portable plants absent from NPDES permits), duplicates, false merges, company
  clustering and small overlaps. Pass: the registered estimator's nominal-90% interval covers the true plant count
  in `≥ 85%` of replicates in every family (Monte Carlo SE ≈ 0.0095 at 0.90). Otherwise the partial-identification
  bounds, which must cover in `≥ 95%`, are what ships for that stratum class. Fit to the observed intersections is
  never a pass criterion. `FX-TWIN-MSE-01` is the two-list known answer from `ADR-TWIN-05` (overlaps 50/70/30 give
  `N̂` 199.0/142.7/328.1 at true 200). A run without a declared `RmxFrame` refuses `FCONC-REF-820`. The overlap table
  and model choices are published per stratum.
- **`GATE-TWIN-CLOSE-01` (M1/M2 — Cross-Source Closure KATs, `IW-02`):** Every twin version MUST pass deterministic
  closure checks, including the national RY2023 CO₂ balance (GHGRP Subpart H RY2023 as published
  (gas/characterization per P3C §24.1): `65,269.6 kt CO₂ / 76,789 kt MYB clinker = 0.850 t/t`;
  subtracting `0.527 t/t` Eq. H-3 process CO₂ [`E268`] leaves `0.323 t/t` combustion CO₂, equivalent to `~3.3–3.7
  GJ/t` at Table C-1 factors, within `E351`'s precalciner range; caveats on 91 vs 93 bases recorded). The balance is
  an observation-operator closure with a named scope residual (91 GHGRP facilities vs 93 MYB plants, PR
  treatment), never an exact identity (GPR A04).
- **`GATE-TWIN-AGG-01` & `GATE-TWIN-ID-01` (M2 — Posterior Integrity, `IW-02`; GPR A02, A04):** 100% of sampled
  `WorldDraw` members satisfy every `ExactIdentity`. Every admitted USGS/MYB observation operator passes a posterior
  predictive residual check within its error model (published rounding included, `E204`), and exact control totals
  hold only under a `ScopeCompatProof`. Across 50 planted renderer probes, 0 non-identified latents render as bare
  numbers, and every rendering carries the three identifiability fields.
- **`GATE-TWIN-COUNTY-01` (M2 — Independent County Target; GPR A05; IR-20; data-conditional, IR-28 G08):** The
  county gate scores against a registered independent county target with its own observation process
  (`OPEN-TWIN-COUNTY`). It passes when the allocation beats population-share and lane-mile baselines on county WAPE
  with state-cluster intervals.
  `FX-TWIN-COUNTY-01`: a deliberately wrong within-state allocation (weights permuted across counties inside each
  state) that matches every state sum exactly MUST fail. Without a target, county output stays
  `ModelBasedDisaggregation` (`INV-TWIN-10`, `FCONC-REF-816`).
  - **No target.** If no target is registered by the M2 review (`OPEN-TWIN-COUNTY`'s default), the record is
    `NotRun{no_target}`. That record is terminal for M2: the county-validity claim stays refused (fail-closed), and
    the `ModelBasedDisaggregation` label is the fallback.
  - **The test, with a target.** It is an intersection–union test: the allocation must beat both baselines. For
    each, the state-cluster paired lower bound of the county-WAPE improvement must be > 0 at one-sided
    α₁ = 0.025. The claim's ledger spends α_i = 2α₁/[i(i+1)], so α₂ = 0.00833 and the total is 0.05 (IR-28
    G02.3, D1).
  - **Power register** (FMT-POWER-1; IR-28 G02; `ie_allowed`). It is registered with the target, before any county
    score is seen: n is the target's states (the clusters) and counties; α is as above, in the internal family "county
    validity"; the margin `δ_county` is the material WAPE improvement; and the design power at `δ_county` is stated.
    The record prints the achieved n and the design power.
  - **Outcomes.** A pass licenses validated county output. `KILL-TWIN-COUNTY` fires on a decided loss (below). Any
    other result is an IE verdict (no kill): county output stays `ModelBasedDisaggregation`, and nothing else is
    quarantined. A run below its registered n continues to n, or the kill fires (`BudgetExceeded`).
- **`GATE-TWIN-FLOW-01` (M2 — Multimodal Flow & Demand Validation):** Delivered-cost FC-5 reproduces MYB 2023 T10
  national customer and plant→terminal mode shares within `±5 pp` (`E226`), conserves monthly USGS `T2a+T2b` state
  totals within `±2%`, and scores the 2022–2025 out-of-sample state aggregates and proxy inputs. County validity is
  judged separately by `GATE-TWIN-COUNTY-01` (GPR A05). Failure arms **`KILL-TWIN-FLOW`** (freeze FC-5 at tabular
  observation spine + scenario table without multimodal routing).
- **`GATE-TWIN-LANE-01` (`TwinAdmission`, M3, `IW-02`; IR-19; IR-28 G07):** A twin posterior may seed FC-5
  confirmation worlds ONLY after beating seasonal naive on both `RL-CON-01` and `RL-CON-02` over 12
  first-publication months, by the lane's registered proper score (P2 §10.5; `QuantileScore` for these lanes'
  quantile sets) under a covariance-aware test. The gate cannot be an M2 exit; it is an M3 exit (Month 18).
  - **The clock.** The 12 months count from t0, the twin forecaster's first registered forecast (BD-034, at M1),
    not from the Day-1 tape. A first print lands about 75 days after its reference month ends (`E329`), so the 12th
    scored first print lands about t0 + 12 months for nowcasts and t0 + 14.5 for one-month-ahead forecasts.
  - **The horizon.** Both twin lanes, `RL-CON-01` and `RL-CON-02`, are registered at t0 as one-month-ahead
    forecasts, and only that horizon is scored. The twin registers no nowcast lane. The 12th scored first print on
    each lane therefore lands about t0 + 14.5 months, and the earliest decision is about t0 + 14 months (IR-27
    F23). With t0 in Month 5–6, after the Month-4 ER time-box, that is Month 19.5–20.5. The M3 review (Month 18)
    therefore holds fewer than 12 unless t0 lands by about Month 3.5, and otherwise the M4 review is the first
    that can decide.
  - **The deciding date** is the M3 review. If fewer than 12 scored first prints exist then, or the result is
    underpowered, the record is an IE verdict (no kill): terminal for the M3 exit (§41; IR-27 F27), the twin stays
    scenario-only (`FCONC-REF-806`), and nothing is quarantined. The gate reruns once, at the M4 review, on the
    claim's ledger (IR-28 G02.3); no other look is taken in the program.
  - **The test.** `TestSpec` (one HAC or block-bootstrap Diebold–Mariano test on the loss-differential vector, the
    form §33.9 registers for the Day-1 lanes) and `δ_min` are registered with the twin forecaster at t0. The test is
    an intersection–union test: the twin must beat seasonal naive on both lanes, each at one-sided α = 0.025 at M3.
    The family is "twin admission". It is internal and separate from the public-lane Bonferroni family (`α_lane =
    0.00833`, `GATE-FCST-03`), and a `TwinAdmission` claims no public skill. Each lane's ledger spends α_i =
    2α₁/[i(i+1)] with α₁ = 0.025 (IR-28 D1): 0.025 at M3 and 0.00833 at M4, 0.05 in total. The M4 look scores every
    first print since t0, so it overlaps the M3 data, and the spending holds whatever their dependence.
  - **Power register** (FMT-POWER-1; IR-28 G02; `ie_allowed`; normal approximation, DERIVATION, `python3 -I`,
    optimistic for a HAC test at small T). The design is T = 12 first prints per lane, α as above, and the planning
    effect δ = 0.3σ of the loss differential, fixed at t0. Per-lane power at T = 12 and α = 0.025 is 0.18. Joint IUT
    power lies between 0.03 (independent lanes) and 0.18 (identical lanes); at r = 0.934 it is near the top. At M4, T
    ≈ 16 and α_2 = 0.00833 give 0.12 per lane. Per-lane power 0.80 at T = 12 needs δ ≈ 0.81σ. So the gate admits only
    a large twin advantage, and an IE verdict is the expected record otherwise. The record prints the achieved T and
    the design power.
  - **Under `KILL-WEDGE-SPLIT`** (§33.9), t0 is about Month 12, and 12 one-month-ahead first prints accrue only at
    about Month 26.5. The gate then records an IE verdict at both M3 and M4, and the twin stays scenario-only for the
    whole program (IR-28 G07.3).
  - **A decided loss.** If, with the design met, either lane's interval lies entirely below `δ_min`,
    `KILL-TWIN-LANE` fires (`NoMaterialBenefitAtPrecision`).
- **`GATE-TWIN-COLLAPSE-01` (M2 fixtures; applied to every collapse from M3 — Decision-Relevant Reduction; GPR A24;
  IR-20):** A `ReductionTest` must pass these fixtures, and reduced-model decisions are validated against the full
  ensemble on held-out scenarios:
  - `FX-TWIN-COLLAPSE-01`, high rank correlation with a rare severe shortage: 200 draws and five policies worth
    (10.0, 9.8, 9.5, 9.0, 8.5) $M, where in 4 draws (2%) a terminal outage costs P1 a 20 $M shortage. The mean
    Spearman correlation of draw rankings with the mean-network ranking is 0.98 > 0.95, so the old trigger fires,
    and the mean network picks P1. But `E[V]` is 9.6 for P1 vs 9.8 for P2 (regret 0.2 $M, 2.04%); the lower-5%
    tail mean of value is 2.0 vs 9.8; and P1 is infeasible (unmet demand) in 4/200 draws (DERIVATION). The test
    MUST refuse collapse and retain the 4 shortage draws as stress worlds.
  - `FX-TWIN-COLLAPSE-02`, the positive control: rankings identical in every draw, regret and tail-gap upper bounds
    inside tolerance, and an admissible mean state, so collapse is allowed with a stress envelope retained.
  - `FX-TWIN-COLLAPSE-03`, an inadmissible mean state: a kiln on/off state with posterior 0.5 averages to a
    half-running kiln below its minimum stable rate, so the mean network is rejected for the medoid draw plus
    stress worlds.

  A planted collapse without a passing test refuses `FCONC-REF-817`.
- **`GATE-OBS-01` (M2 — `CAP-OBSERVE` Decision Value in Sim; GPR A25, Part V #3; IR-25):** In sealed Sim worlds with
  known latent truth, across three registered decision classes (an FC-1 moisture/scale residual diagnosis, FC-2
  inventory before an outage, an FC-5 plant-split shortage), the `EvidencePlan`-selected option yields a larger
  held-out decision-value gain per dollar and per day than equal-cost random acquisition. The test is paired and
  preregistered over `≥ 200` sealed seeds (TARGET). Regret is reported beside it as a diagnostic and gates nothing
  (IR-27 F22). P4's `GATE-GYM-VOI-01` runs the same test for the quality-lane purchase arm (lab bias, strength,
  scale bias, supplier reliability; `≥ 80` clusters), so the two gates share one statistic and split the decision
  classes. This section owns that statistic (IR-28 G09). The plan also selects act now where no option's value
  exceeds its cost plus delay (`FX-OBS-ACTNOW-01`).
  - **The statistic.** It is an intersection–union test over (decision class × metric), with two metrics, gain
    per dollar and gain per day. Here that is 3 × 2 = 6 contrasts; `GATE-GYM-VOI-01` applies the same rule to its
    own classes. The gate passes iff each contrast's paired lower bound at one-sided α = 0.05 is > 0. No contrast
    is pooled, and no any-of rule is used.
  - **Seeds.** The `≥ 200` seeds are a floor. A preflight sizes them for the weakest class, at the registered
    advantage `Δ_obs` (`OPEN-OBS-2`), which is fixed before any pilot (IR-28 G02.4). It follows P4 §27.15's
    conventions: the pilot SD at its 90% upper bound × 1.2465, and each of the K = 6 contrasts sized at power
    1 − 0.20/6 = 0.967, so the joint power is ≥ 0.80.
  - **Power register** (FMT-POWER-1; IR-28 G02; `ie_allowed`). The design is the preflight's seeds per class, α = 0.05
    per contrast in the family "CAP-OBSERVE decision value", the margin `Δ_obs`, and a joint design power ≥ 0.80. The
    claim's ledger spends α_i = 2α₁/[i(i+1)] with α₁ = 0.05, the first-run level IR-28 G09 sets: a rerun spends α₂ =
    0.0167, and the total is 0.10. `GATE-GYM-VOI-01` uses the same α₁ (IR-28 D1). The record prints the achieved seeds
    and the design power.
  - **Outcomes.** These are the same partition `GATE-GYM-VOI-01` uses (P4 §27.22):
    - The gate passes when every contrast's lower bound is > 0, which licenses the decision-value claim.
    - With the design met, `KILL-OBS-1` fires when a contrast's lower bound is ≤ 0 and its upper bound (at the
      same α) lies below `Δ_obs` (`NoMaterialBenefitAtPrecision`), or below 0 (`EconomicallyDominated`).
    - A run that cannot reach its registered seeds continues to them, or the kill fires (`BudgetExceeded`).
    - Any other result is an IE verdict (no kill). The decision-value claim stays refused, so `EvidencePlan` makes
      no $ VOI purchase recommendation and ranks options by information on decision-relevant directions
      (`OPEN-OBS-1`'s default form). The $ VOI model keeps running and is still scored: predicted VOI is
      registered and witnessed, and realized VOI is booked (IR-28 D3). The identifiability map and the act-now vs
      robust-action comparison ship, and nothing else is quarantined.
- **`GATE-OBS-02` (M3 — VOI Calibration in Shadow; GPR A25; IR-19):** Predicted information gain (posterior variance
  reduction or log-score gain on the targeted functional) is compared with realized gain over every executed plan in
  a `CalibrationReport`. It is a report gate (P6 §36.2 rule 8, "Labels that are not a gate's verdict"): it passes
  when the `CalibrationReport` is produced to its registered specification, so it needs no `ie_allowed` entry. The
  report's own verdict, per option kind, is three-valued (P2 ADR-FCST-07):
  - an `InsufficientEvidence` value inside the report is the report's verdict on that option kind, never the
    gate's record, and that kind's calibration claim stays refused;
  - `Miscalibrated` suspends option ranking for that option kind.

  Business effect is reported in a separate column, and causal business-effect claims wait for a registered study.
- **`GATE-OBS-03` (M1 — No Re-buying the Same Observation; GPR A25; IR-20):** 3/3 fixtures:
  - `FX-OBS-REDUNDANT-01`: an option that re-buys a USGS MIS figure through a third-party mirror (same provenance
    cluster) scores zero information and refuses `FCONC-REF-818`;
  - `FX-OBS-REDUNDANT-02`: an option whose information row lies in the span of admitted operators (a district
    total already pinned) scores zero;
  - `FX-OBS-ACTNOW-01`: with every option's EVSI below cost plus delay, the plan returns act now.
- **`GATE-PERF-TWIN-01` (M2):** District-localized EnSRF fit completes within registered M2 CPU budget (`R-03`), and
  `fconc-solve::netsimplex` solves national plant-day flows within P5A's H-NS-SCALE-B (§31.8: warm-started
  multi-product national solve, 4.3 × 10⁴ nodes, 1.25 × 10⁶ arcs, `≤ 60 s`). The `≤ 1 s` at `10⁴` nodes and
  `10⁵` arcs (`R5:681`, `IW-14`) is H-NS-SCALE-A, a single-core lifted network-simplex budget, never the national
  one.
- **Additional kill criteria (`IW-02` falsifiers F1 & F3; GPR A24, EM-28):**
  - **`KILL-TWIN-DEMOTE`** (an IE verdict, no kill, under IR-28 G01.4; the id is kept and never reused): on
    2016–2025 vintages, more than 80% of Tier-A plant-output functionals are `UnidentifiedDirection`, or
    `PartiallyIdentifiedSet` with set width above the decision tolerance of every registered decision class. The
    demotion then removes only the unsupported plant-level claims. FC-5 keeps its district- and route-level
    identified functionals, scenario worlds and `EvidencePlan` targeting. It is a
    finding that the data do not identify plant splits, so the plant-level claims are neither confirmed nor
    excluded. Its record is a kill-only IE record (`ie_only`; P6 §36.2 rule 8), never a gate's verdict:
    `GATE-TWIN-IDENT-01` is a 6/6 fixture gate that passes or fails, and no gate here has an IE outcome. The
    record fires nothing: the plant-level claims stay refused, the fallback ships, and nothing else is
    quarantined. No modelling content
    is removed: the plant-level posterior stays fitted and scored, so new disclosures can identify it (IR-28 D3).
  - **`KILL-TWIN-COLLAPSE`**: for one decision class at a time, collapse to the posterior-mean (or medoid) network
    plus the physics/conduct misspecification axes (`CON-MS-01..25`) only when its `ReductionTest` passes. That
    means an expected-regret upper bound and a tail-gap (CVaR, realized-loss distribution, IR-14) upper bound
    within the registered tolerance (TARGET: 1% of the decision's objective scale), 0 infeasible draws, an
    admissible mean state and held-out decision agreement. Rank correlation `> 0.95` is reported and never
    sufficient, and the stress worlds stay.
  - **`KILL-OBS-1`** is armed per arm: by `GATE-OBS-01` for the twin decision classes, and by P4's
    `GATE-GYM-VOI-01` for the quality-lane purchase arm. It fires when that arm's gate fails with the design met:
    a contrast's lower bound is ≤ 0 and its upper bound lies below `Δ_obs` (`NoMaterialBenefitAtPrecision`), or
    below 0 (`EconomicallyDominated`), or the run cannot reach its registered seeds (`BudgetExceeded`). It
    quarantines that arm's ranking only. An inconclusive result is the gate's IE verdict, never this kill (IR-28
    G01.4, G09).
  - **`KILL-TWIN-COUNTY`** (new, IR-28 G08): `GATE-TWIN-COUNTY-01` runs against a registered target with its
    design met and loses. Against either baseline, the upper bound of the county-WAPE improvement lies below
    `δ_county` (`NoMaterialBenefitAtPrecision`) or below 0 (`ModelInvalid`: a naive baseline allocates better).
    It also fires as `BudgetExceeded` on a run short of its n, and as `ImplementationDefect` when
    `FX-TWIN-COUNTY-01`'s permuted allocation is not failed (a known-answer breach).
  - **`KILL-TWIN-LANE`** (new, IR-28 G01): `GATE-TWIN-LANE-01` is decided against the twin. With the design met,
    either lane's interval lies entirely below `δ_min` (`NoMaterialBenefitAtPrecision`).
- **Program bets (`HYPOTHESIS`):** **`BET-TWIN-1`** (alias `BET-B5-3`, M1/M2): multi-year RY2019–2023 peak-CO₂
  CEMS-stratified EnSRF reduces held-out disclosed-plant capacity MAPE (as `GATE-TWIN-CAP-01` defines it) below
  `20%`, from the 25.6% single-year baseline (falsified by `GATE-TWIN-CAP-01`). **`BET-TWIN-2`** (alias `BET-B5-4`,
  M2): tabular `CementSpine-0` upgrades to M2 multimodal FC-5 with zero breaking schema migrations to `AssetId`,
  `AssetRecord` or `CapacityEstimate` (the GPR A06 restructure lands before the M0 freeze). **`BET-OBS-1`** (M2):
  on the FC-5 plant-split decision class, `EvidencePlan` acquisition beats equal-cost random acquisition on
  decision-value gain per dollar (falsified by `GATE-OBS-01`). The bet reads one of the gate's six contrasts, the
  plant-split class's gain per dollar, while the gate's verdict needs all six. The 2× ratio is reported,
  not gated: an LB > 0 test cannot falsify "≥ 2×", and no ratio test is registered.

**Kill dispositions (IR-21; GPR EM-28, R18; IR-28 G01 as stated in §33.9).** Reentry is a new versioned
qualification and never deletes the failure record.

| Kill | `FailureClass` | Capability effect (quarantine scope) | Fallback that ships | Residual exit criteria | Reentry evidence |
|---|---|---|---|---|---|
| `KILL-TWIN-ER` | `MissingAccess` (FRS full file absent) or `ImplementationDefect` (ER pipeline) | Tier A plant-level links and every output keyed on them | MYB district controls + `Unidentified` plant capacities; census report with reasons | Default (§36.4): the disposition and the census report with reasons are recorded, the Tier A links and their outputs are quarantined, and the fallback's gates (`GATE-TWIN-CAPM-01`, `GATE-TWIN-IDENT-01`) are green. On `ImplementationDefect` a known answer failed (Ste. Genevieve, the 93-plant reconciliation), so no output keyed on an affected link survives and `GATE-KILL-COHERENCE-01` is green (IR-28 G01.3) | New `GATE-TWIN-ER-01`/`-02` pass on a later vintage: 0 unexplained `Unresolved`, Ste. Genevieve linked, the `GATE-TWIN-ER-02` pass rules |
| `KILL-TWIN-CAP` | `ModelInvalid` (any MAPE or bias failure on 3 or more reserved companies: the thresholds are fixed, not tests, so there is no power register and no IE; or `Miscalibrated` coverage). Not a kill: fewer than 3 reserved companies records `NotRun{too_few_units}` (IR-28 D5), and so does the coverage leg on `< 50` independent units, where the gate decides on MAPE and bias | Plant-level capacity points for undisclosed plants | MYB district totals + `Unidentified` undisclosed plants; verified disclosures stay `Measured` for their own plant-period | Default (§36.4): the disposition is recorded, the undisclosed plants' points are quarantined, and the fallback's gates (`GATE-TWIN-CAPM-01`, `GATE-TWIN-IDENT-01`) are green | New held-out run on reserved companies and vintages that meets MAPE `≤ 20%`, no company bias beyond `±20%` and coverage not `Miscalibrated` |
| `KILL-TWIN-FLOW` | `ModelInvalid` | Multimodal routing outputs | Tabular observation spine + scenario table | Default (§36.4): the disposition is recorded, the routing outputs are quarantined, and the tabular spine's gates (`GATE-TWIN-CLOSE-01`, `GATE-TWIN-AGG-01`) are green | New `GATE-TWIN-FLOW-01` pass: T10 `±5 pp` and `T2a+T2b` `±2%` |
| `KILL-TWIN-DEMOTE` (IE verdict, no kill; IR-28 G01.4; IE record only, `ie_only`) | None: a kill-only IE record (P6 §36.2 rule 8), not a gate's verdict; the data do not identify plant splits | Unsupported plant-level output claims stay refused; nothing else is quarantined, and the plant-level posterior stays fitted and scored (IR-28 D3) | District/route functionals, scenario worlds, `EvidencePlan` targets | Terminal as an IE verdict: the verdict is recorded, and the fallback's gate (`GATE-TWIN-IDENT-01`) is green | New disclosures or operators; re-run `GATE-TWIN-IDENT-01` and the fit; the claims reopen when the identified share is above 20% at decision tolerance |
| `KILL-TWIN-COLLAPSE` | `NoMaterialBenefitAtPrecision` of the full ensemble for that decision class (an equivalence bound) | Full-ensemble evaluation for that decision class only | Reduced network + `CON-MS` axes + retained stress worlds | Default (§36.4): the passing `ReductionTest` and disposition are recorded, the class runs on the reduced network, and `GATE-TWIN-COLLAPSE-01`'s fixtures are green with the stress worlds retained | A failing `ReductionTest` on new data restores the ensemble at once |
| `KILL-OBS-1` (armed per arm: `GATE-OBS-01` for the twin classes, P4's `GATE-GYM-VOI-01` for the quality-lane arm) | `NoMaterialBenefitAtPrecision` (with the design met, a contrast's lower bound is ≤ 0 and its upper bound lies below the registered advantage `Δ_obs`, `OPEN-OBS-2`), `EconomicallyDominated` (that upper bound below 0) or `BudgetExceeded` (a run short of its seeds). IE is the gate's verdict, never this kill (IR-28 G09) | That arm's `EvidencePlan` option ranking | Identifiability map plus the act-now vs robust-action comparison | Default (§36.4): the disposition is recorded, that arm's `EvidencePlan` ranking is quarantined, and the act-now vs robust-action comparison ships with `GATE-OBS-03` and `GATE-TWIN-AGG-01` green | New registered planner version, spending from the claim's ledger (IR-28 G02.3) |
| `KILL-TWIN-COUNTY` (new; IR-28 G08) | `NoMaterialBenefitAtPrecision` (an upper bound below `δ_county`), `ModelInvalid` (below 0), `BudgetExceeded` (a run short of its n), or `ImplementationDefect` (`FX-TWIN-COUNTY-01` not failed: a known-answer breach) | County-validity claims; on `ImplementationDefect`, every county output the gate scored | County output labelled `ModelBasedDisaggregation` (`INV-TWIN-10`, `FCONC-REF-816`); state aggregates and proxy inputs scored by `GATE-TWIN-FLOW-01` | Default (§36.4): the disposition is recorded, 816 is in force, and `GATE-TWIN-FLOW-01`'s state-total legs are green. On `ImplementationDefect`, no county claim survives and `GATE-KILL-COHERENCE-01` is green (IR-28 G01.3) | A new registered allocation version passes against the target, or a new target, on the claim's ledger |
| `KILL-TWIN-LANE` (new; IR-28 G01) | `NoMaterialBenefitAtPrecision` (with the design met, a lane's interval lies entirely below `δ_min`). IE is the gate's verdict, never this kill (IR-28 G07) | `TwinAdmission` for that forecaster version | Scenario-only twin (`FCONC-REF-806`; `--scenario-only`), the same fallback as the gate's IE verdict | Default (§36.4): the disposition is recorded, 806 is in force, and `GATE-TWIN-AGG-01` is green for the scenario-only twin | A new twin forecaster version registered with a fresh t0 and scored on later first prints, spending the same claim's ledger (α_i = 2α₁/[i(i+1)]; IR-28 D1, D2), never fresh α |

### 34.10 OPEN items

| ID | Unresolved item | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| `OPEN-TWIN-FRS` | Full-file EPA FRS national combined join (`EPA-FRS/` sample empty, `X4 premise 5`) and reconciliation of 93/91/84/97 clinker universe | Data lead | M1 (Mo 6) | Hold `GATE-TWIN-ER-01` open; trigger `KILL-WEDGE-SPLIT` if census exceeds Month-4 2-week box (`A-11`). |
| `OPEN-TWIN-PEAKCO2` | RY2019–2023 multi-year GHGRP Subpart-H harvest (`EPA-GHGRP/` holds RY2023 only, `X4 A7`) and retired-kiln over-statement guard | Data lead | M1 (Mo 6) | Default to `KILL-TWIN-CAP` (district MYB totals + `Unidentified` plants) until multi-year held-out gate passes. |
| `OPEN-TWIN-BASIS` | Primary SEC 10-K/20-F CAS archive of ≥3 companies' plant capacities with explicit clinker/cement and tonne/short-ton basis (`X4 L7`) | Research/Data lead | M1 (Mo 6) | Bar `E218` (`REPORT`) from `GATE-TWIN-CAP-01`; mark undisclosed/untyped capacities `Unidentified`. |
| `OPEN-DATA-MO-USD` | Dollar-year of Miller–Osborne `$0.46/t-mile` (`E334–E335`) and missing DR workbook inputs (`E200`) | Research lead | M1 (Mo 6) | Carry `±2×` freight prior interval calibrated to MYB T10 (`E226`); flag underdetermined DR inputs. |
| `OPEN-TWIN-EQBM` | Spatial Bertrand–Nash / joint-profit diagnostic benchmark solver for M3 FC-5 (`X4 §5.6`) | Modeling lead | M3 (Mo 18) | Run FC-5 with direction-gated `D-FENCE-RRU` and baseline-path replay contrast (`R-06`, `A-10`); omit Δ where undefined. |
| `OPEN-TWIN-LPMS` | USACE LPMS (`TRN-05`, unreachable) and WCSC commodity code 5220 verification (`TRN-02`, `R6:851`) | Data lead | M2 (Mo 12) | Model barge transit with USACE Waterways/Locks (`TRN-04`) + `USGS-17` stage + MYB T10 barge shares (`E226`). |
| `OPEN-TWIN-COUNTY` | An independent county cement-demand target with its own observation process: held-out tenant deliveries by county, DOT project concrete quantities by project county, or audited project quantities (GPR A05). Registered with it, before any county score is seen: `GATE-TWIN-COUNTY-01`'s design (its states and counties, α, the margin `δ_county` and the design power; IR-28 G02) | Data lead | M2 (Mo 12) | County output labelled `ModelBasedDisaggregation` (`INV-TWIN-10`); only state aggregates and proxy inputs are scored; `GATE-TWIN-COUNTY-01` records `NotRun{no_target}` (IR-28 G08). |
| `OPEN-TWIN-RMXUNIT` | Ready-mix population unit (fixed vs portable batching sites; yard vs plant), status universe and each list's counted unit (GPR A03) | Data lead | M1 (Mo 6) | Tier D reports partial-identification bounds only; no point `N̂` per stratum (`FCONC-REF-820`). |
| `OPEN-TWIN-HARDPAIRS` | Hard-pair adjudication protocol, reviewers and the representative operational sample for `GATE-TWIN-ER-02`, shared with P2's `GATE-ID-CAL-01` (GPR EM-25, A01) | Data lead | M1 (Mo 6) | `IdentityEvidence` stays a labelled heuristic; no population false-merge bound beyond the Clopper–Pearson bound of what was adjudicated. |
| `OPEN-OBS-1` | Cost, delay and access model for `EvidenceOption` kinds (disclosure requests, rail observations, checkweights, moisture grabs, stockpile surveys, cylinder splits) (GPR A25, D24) | Modeling lead | M2 (Mo 12) | `EvidencePlan` ranks options by information on decision-relevant directions only, with no $ VOI and no purchase recommendation. |
| `OPEN-OBS-2` | `GATE-OBS-01`'s registered advantage `Δ_obs`: the smallest material decision-value gain over equal-cost random acquisition, per dollar and per day, for each decision class, set from business materiality (IR-28 G02.5, G09) | Modeling lead | M1 (Mo 6), before the preflight or any pilot seed | Without it, `KILL-OBS-1` cannot fire `NoMaterialBenefitAtPrecision` (only `EconomicallyDominated` or `BudgetExceeded`); the preflight sizes the seeds at a planning effect of 0.3 SD of the paired gain; a null result is an IE verdict. |
| `OPEN-FENCE-01` | Owner/counsel ruling on blocking reaction-attributed price gains in multi-firm worlds (`ADJ R-06`, `A-10`, owned in §22) | Owner + counsel | M2 (Mo 12) | **Fail closed** (`A-10`): block promotion on anti-competitive reaction-attributed gains; allow pro-competitive cost cuts. |

### 34.11 What this subsystem does not claim

The national network twin does **not** claim: (1) complete plant-level census of US ready-mix yards or leased
terminals (`C033`, `E224`); (2) observed plant-level clinker or cement tonnage where only district totals or CO₂
exist (`C031`, `C034`), while a verified sparse disclosure is measured for its own plant-period only (GPR R17); (3)
that geographic proximity implies a contractual supply relationship (`DR:194`); (4) confidential rail/barge contract
freight rates (`TRN-06`, `R6:650`); (5) that the Fence confers antitrust legality or reproduces legal cases (`C046`
REJECTED; `competition_law_clearance_claim = false`); (6) that posterior contraction is identifiability, or that the
`IdentityEvidence` score is a calibrated probability before P2's `GATE-ID-CAL-01` (GPR A01, A02); (7) that county
allocations matched to state sums are county observations (GPR A05); (8) exact agreement with every public table,
since disagreements are reconciled and explained instead (GPR A04); (9) that predicted VOI is a causal business
effect (GPR A25); or (10) any of the eight hard-false flags (`§S13.2`).

## Appendix E. Public-data catalog, US and Canada

**Canonical machine source:** `planning/research/R6_public_data_catalog.csv` (**198 rows**, 22 columns: `source_id`
through `sample_sha256`; accessed and verified `2026-11-28`, `E008`, `R6:5`). At M0, `registries/sources.toml` is
generated directly from this CSV (`R6:854`). All 28 saved files across 21 non-empty directories under
`planning/research/R6_samples/` were re-hashed (`shasum -a 256`) and parsed strictly read-only with `python3 -I`
(`MOR_CASE:580–581`); 10 directories (`BTS-FAF`, `CA-CIMT`, `DOE-OCED`, `DOT-APL`, `EPA-FRS`, `FED-REG`,
`FHWA-NBI`, `NOAA-GHCN`, `USACE-WCSC`, `USGS-NWIS`) are empty and were verified live except as marked `N`.

### E.1 Master catalog summary by source family (198 rows; FACT)

| Family | ID range | Rows (`Y`/`N`) | Granularity | Latest observation (2026-11-28) | Primary `fconc_use` | Key operational trap |
|---|---|---:|---|---|---|---|
| **USGS** | `USGS-01..18` | 18 (18/0) | Regional (19 orig, 58 dest, 35 ports); gauges | MIS Aug 2026 (posted 2026-11-13); MYB 2023 (2025-06-05); MCS 2026 (2025e) | `real_lane`, `national_twin`, `gym_calibration` | No plant list in MYB (`E225`); no MIS release calendar (`E329`); `USGS-18` NWIS shuts 2027-02-22 (`E316`); `T2a`-only trap (`B5 T3`); `1.6 Mt` un-surveyed imports (`E211`). |
| **Census** | `CEN-01..16` | 16 (11/5) | County/state/port aggregates | AIES 2024; CBP 2023; EC 2022; C30 Sep 2026; BPS Oct 2026; Trade Sep 2026 | `national_twin`, `real_lane`, `gym_calibration` | API requires key since 2026-05-12 (`E315`); CBP 327310 has 7 county rows + G/H noise (`R6:785`); C30 is dollars with 2-mo revisions (`C080`). |
| **BLS** | `BLS-01..18` | 18 (17/1) | National index; county QCEW | PPI Oct 2026 P (`WPU1322` −0.40%, `1333` +2.40%, `1334` +9.90%); QCEW 2026Q1; OEWS May 2025 | `real_lane`, `gym_calibration`, `national_twin` | `bls.gov` 403 (`E317`); 4-mo PPI revisions (`E228`); `PCU32731032731011` nonexistent (`R6:778`); QCEW suppresses 86.6% of RMX counties (`E310`). |
| **EPA** | `EPA-01..26` | 26 (26/0) | Facility / unit / permit / rule | FRS 2026-11-04; ECHO/ICIS/NPDES 2026-11-22; GHGRP RY2023 (91); NEI 2023; TRI RY2024 | `entity_resolution`, `national_twin`, `regulatory_evidence` | GHGRP clinker CBI (`E275`), RY2024 `[]` (`E273`, `NotYetPublished`), RY2025 reporting deadline 2027-03-10, a filing deadline and not a release date (`E271`; GPR A17), Subpart H proposed repeal (`E269`); 19/91 absent from ECHO 327310 (`E307`); LEC label 404 (`E286`). |
| **MSHA** | `MSHA-01..11` | 11 (11/0) | Mine / facility / subunit | `Mines.zip` 2026-11-27 (201 SIC 324100 IDs); ProdQ 2026 Q3 | `entity_resolution`, `national_twin`, `real_lane` | `COAL_PRODUCTION = 0` for all cement rows (`E281`); hours covariate only (`R² = 0.295`); no shared EPA key (`E312`); DOL API v4 needs key (`E317`). |
| **OSHA** | `OSHA-01..04` | 4 (4/0) | Establishment (≥20 emp) | ITA 300A CY2024 (40 cement, 1,139 RMX); CY2025 posted | `entity_resolution`, `national_twin`, `regulatory_evidence` | Only 40 cement establishments (kilns under MSHA per 1979 MOU, `E280–E281`); ≥20 emp threshold omits small yards (`E309`). |
| **EIA** | `EIA-01..10` | 10 (9/1) | Power plant / state / NAICS | EIA-923 monthly Sep 2026; 2025 Final Sched 8A; EIA-860M Oct 2026; MECS 2022 | `national_twin`, `real_lane`, `gym_calibration` | Sched 8A reports fly-ash tonnage (`10,931.2 kt` sold by 119 plants) but NO ASTM C618 quality (`E304–E305`); EIA's own terms put all its data in the public domain (§44.6). |
| **SCM** | `SCM-01` | 1 (1/0) | National survey | ACAA 2024 CCP Survey (63.6 Mt CCP, 14.6 Mt concrete fly ash) | `gym_calibration` | Image-only copyrighted PDF (`T4`); national aggregate only (`R6:292`). |
| **Trade** | `TRD-01..05` | 5 (4/1) | HTS code / customs district | HTS 2026 Rev. 23 (2026-11-10: 2523/2618/2621 NTR Free); DataWeb Sep 2026 | `national_twin`, `regulatory_evidence` | Sec. 232/IEEPA surcharges sit in Ch. 99 (`FACT[U]`, `E323`); DataWeb API requires Login.gov token; AD/CVD orders `TRD-05` unverified (`N`). |
| **Transport** | `TRN-01..15` | 15 (13/2) | Link / port / lock / station | NTAD rail 2026-10-20; WCSC CY2024; PUWS 2024; FAF6 2026-07-31; GHCN 2026-11-27 | `national_twin`, `gym_calibration` | HIFLD ended 2025-08-26 (`E317`); PUWS geography/revenue masked (`R6:299`); FAF SCTG 31 lumps cement/glass/lime (`R6:300`); LPMS unreachable (`TRN-05`, `N`). |
| **FHWA & DOT** | `DOT-01..15` | 15 (15/0) | Bridge / plant / terminal / bid | NBI 2025 (624,193 rows); Caltrans AML 2026-11-23; IDOT 2026-11-13; bid tabs live | `national_twin`, `entity_resolution`, `real_lane` | Hidden Tier B/C terminal registry (`E324`), but TxDOT moved to dashboard (`OPEN-DATA-TX`); bid tabs include placement+margin (`R6:310`); BABA excludes §70917(c) cement (`E283`). |
| **SEC EDGAR** | `SEC-01..10` | 10 (10/0) | Issuer / segment / HTML table | Q3 2026 10-Q/6-K (Amrize, CRH, Eagle, Cemex, Titan, Knife River, Smith-Midland) | `national_twin`, `real_lane`, `gym_calibration` | Cement tons and $/t are NOT XBRL tags — require HTML parsing (`E325`); `excl. trading` & M&A breaks (`E221`); issuer lane calibration-only (`C028`). |
| **Industry & Other** | `IND-01..20` | 20 (20/0) | Facility / EPD / state policy | EC3 live; NRMCA EPD v4; Overture `2026-11-18.0`; OSM; NY/CO/MN/OR/WA Buy Clean | `gym_calibration`, `regulatory_evidence`, `national_twin` | Mixed tiers: EC3 `T4` bans caching/commercial (`E318`), ACA paid (`E325`), OSM/Overture bldgs `T3` ODbL (`E326`), DOE IDP page stale (`E291`), Buy Clean CA excludes concrete (`E286`). |
| **Canada** | `CA-01..29` | 29 (29/0) | Province / division / facility | StatCan `23-10-0216` Sep 2026 (264,366 t rail); MSM Sep 2026; ECCC GHGRP 2024 (15 plants); NPRI 2025; MTO DSM Oct 2026 | `national_twin`, `real_lane`, `entity_resolution` | StatCan cement tonnage ended 2017–2018 (`16-10-0042` mislabelled "CURRENT", `E319`); NRCan 2025p has no cement row (`E319`); ON MSM cement suppressed (`E322`). |

### E.2 Top-15 verified sample anchors and digest corrections (FACT)

Every hash below matches `MOR_CASE` Part C re-verification (`MOR_CASE:580`). Additional saved samples reside in
`R6_samples/{ECCC-GHGRP,ECCC-NPRI,OSHA-ITA,OSM-OVERPASS,USITC-HTS}` (`R6:427–442`).

| CSV ID | Saved sample path (`planning/research/R6_samples/...`) | SHA-256 prefix | Verified anchor / digest erratum |
|---|---|---|---|
| `USGS-01..04` | `USGS-MIS/mis-202608-cemen.xlsx` | `1b3039d2` | Aug 2026 domestic `8,055,614 t`, grand total `9,865,324 t`, clinker `6,916,796 t`. **Erratum (`E209`):** lives in sheet `T1AP1` (2026), not `T1AP2` (2025) as `R6:362` wrote. |
| `USGS-05..09` | `USGS-MYB/myb1-2023-cemen-ERT.xlsx` | `607779ae` | T5: 93 clinker plants (86 dry, 7 wet), 126 kilns, `104,000 kt` cap, `76,789 kt` prod, 73.9% util as published (`E226`, cell U26; 73.8% from the rounded figures); T10 carrier split (`E225–E226`); no plant list. |
| `MSHA-01` | `MSHA-MINES/msha_mines_primary_sic_cement_20261127.csv` | `0755a41d` | 201 SIC `324100` IDs: 96 Active (all with lat/lon, 11,965 emp), 2 Idled, 1 Intermittent, 102 Abandoned (`E300–E301`). |
| `MSHA-02` | `MSHA-PRODQ/msha_prodq_active_cement_2025_2026.psv` | `afb0dea8` | 1,853 rows (2025Q1–2026Q3); `COAL_PRODUCTION = 0` in every row (`E281`); subunits: 665 mill, 665 office, 495 quarry. |
| `EPA-09..10` | `EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json` | `37d5aeed` | 364 rows (91 facilities × 4 gases); `65,269,611 t` CO₂ as published (gas/characterization per P3C §24.1); Ste. Genevieve `2,960,358.3 t`; RY2024 (`4f53cda1`) = `[]` (`E273–E274`). |
| `EPA-04` | `EPA-ECHO/echo_327310_full.csv` | `3c7c5500` | 324 facilities, 242 no GHG ID, 50 also `327320` RMX; only 72/91 GHGRP linked; Ste. Genevieve `GHGIDs` empty (`E307`). |
| `EPA-16` | `EPA-NEI/nei2023_facility_naics327310_NOX_SO2_Hg.csv` | `e1652e1d` | 105 EIS facilities; 97 report Hg > 0 (`2,985.9 lb` total); 95 carry TRI ID (`E311`). |
| `EPA-18` | `EPA-TRI/tri_basic_2024_primary_naics327310.csv` | `21e7ebfd` | 108 TRIFIDs, 977 chemical rows; 108/108 carry FRS ID, 107/108 in ECHO 327310 (`E313`). |
| `EIA-02` | `EIA-923-S8/eia923_2025_sched8A_flyash_fgdgypsum.tsv` | `115ecc9c` | In thousand short tons: fly ash `31,205.2` total, `10,931.2` sold by 119 plants; FGD gypsum `12,367.0` sold. **Erratum (`E305`):** 527 rows = 216 numeric, 206 nonzero. |
| `BLS-01..13` | `BLS-PPI/bls_ppi_v1_2025_2026.json` | `f009300b` | Oct 2026 P: `WPU1322` `356.434` (−0.40%), `WPU1333` `394.843` (+2.40%), `WPU1334` +9.90%; `PCU32731032731011` absent (`E228`). |
| `CEN-02..03` | `CEN-CBP/cbp23st_naics3273_allLFO.csv` (+ `cbp23co...csv`) | `5c5ccfbf` | Estabs: `327310` 168 (7 county rows, `13d596bf`), `327320` 6,356, `327331` 614, `327332` 126, `327390` 1,820 (`E308–E309`). |
| `BLS-16..17` | `BLS-QCEW/qcew_2026q1_industry_327320.csv` (+ `327310`) | `f2202710` | `327320`: 5,893 units, 102,494 jobs, `$1,485/wk`, 86.6% suppressed; `327310` (`e34b28f2`): 478 units, 298/309 suppressed (`E308–E310`). |
| `CEN-08` | `CEN-C30/release.xlsx` | `973ceaea` | Sep 2026p total construction `$2,186,145M` SAAR (−2.7% y/y); Aug/Jul revised (`E227`, `C080`). |
| `SEC-04` | `SEC-EDGAR/amrize_10q_q3_2026_volume_price_excerpt.txt` | `d83cc0ec` | Q3 2026: `6.8 Mt` (−4.2%) at `$172.85/t` (+1.7%), excl. trading (`E221`); XBRL companyfacts (`e8cfcfc7`) lacks tons & $/t (`E325`). |
| `CA-10` | `STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json` | `278e4dde` | Sep 2026 rail cement `264,366 t` (East `116,275 t`, West `148,091 t`), `releaseTime 2026-11-27T08:30` (`E320`, `C080`). |

### E.3 Production-field verification and NAICS activity crosswalk (`E297`, `R6:654–668`)

Each "No" below is scoped to the named field of the named source in this catalog as of 2026-11-28, recorded as an
`AvailabilityAssertion` (`ADR-DATA-08`; GPR R17). It is not a statement that no public plant observation exists
anywhere.

| Source | Published field | Contains cement output? | Basis / caveat |
|---|---|---|---|
| USGS MIS (`USGS-01..03`) | Shipments & clinker prod | **Yes** (district) | Metric tonnes; preliminary; excludes `1.6 Mt` independent imports (`E209–E211`). |
| USGS MYB T3/T5 (`USGS-06..07`) | Production & capacity | **Yes** (district) | Annual; excludes PR in US totals; no plant breakdown (`E225–E226`). |
| MSHA ProdQ (`MSHA-02`) | `COAL_PRODUCTION` | **No** (`0` in all rows) | MNM operators report hours/employees only (`E281`, `E302`). |
| EPA GHGRP (`EPA-09`) | Clinker / cement tonnage | **No** (CBI withheld) | Statutory CBI under 76 FR 30782 / 78 FR 71904 (`E275`); gas totals only. |
| StatCan MSM (`CA-01`) | Manufacturing sales | **No** (CAD dollars) | Revenue dollars; Ontario cement suppressed (`E322`). |
| StatCan `23-10-0216` (`CA-10`) | Rail carloadings | **Partly** (rail tonnes) | Covers rail only, including transit and exports (`E320`). |
| QCEW / CBP (`BLS-16`, `CEN-02`) | Employment / units | **No** | Headcount and establishment counts only (`E308–E309`). |
| EIA-923 Sched 8A (`EIA-02`) | Fly ash & FGD gypsum sold | **Yes, for SCMs** | Thousand short tons sold/landfilled by plant; no ASTM C618 quality (`E304`). |
| SEC 10-Q/20-F (`SEC-04..08`) | Segment tons sold | **Yes** (segment) | HTML tables only; excludes trading; regional/NA scope (`E221`, `E325`). |

**NAICS crosswalk (`R6:195–196`, `DR:184`):** Core manufacturing codes are `327310` Cement, `327320` Ready-Mix,
`327331` Block/Brick, `327332` Pipe, and `327390` Other Concrete Products (FACT). Adjacent chain activities cross
outside 3273 and require explicit activity crosswalks (`FACT[U]` / `DESIGN`): dry packaged mixes (`327390` or
`3255`), cement distribution terminals (`4233` wholesale or `4931` warehousing), concrete hauling (`4842`), and
concrete recycling (`5629` or `2123`).

### E.4 Reporting dates vs refresh dates, series breaks and survivorship (`E297`, `R6:670–694`)

- **Separated timestamps (FACT):** USGS MIS Aug 2026 (`valid_period = 2026-08`) posted `2026-11-13` with data
  through `2026-11-02`; MSHA quarterly hours (`2026Q3`) refresh every Friday (`2026-11-27`); EPA FRS page reads
  `2026-04-30` while zip files carry `Last-Modified 2026-11-04`; NEI 2023 (`valid_period = 2023`) files are dated
  `2026-07-21/22` with no `"final"` flag; StatCan `16-10-0042` carries `archiveStatus = "CURRENT"` yet ended
  `2017-03` (`E319`); DOE's IDP page still reads `"Awarded"` despite the `2025-05-30` terminations (`E288–E291`).
  `fconc-mirror` trusts raw file bytes and timestamps, never web-page labels (`INV-DATA-3`, `FCONC-REF-273`), and
  keeps the five source clocks apart: regulatory-effective, reporting-deadline, expected-publication,
  last-successful-fetch and observed-release (`ADR-DATA-07`, `INV-DATA-6`; GPR A17).
- **Series breaks and rebrands (`R6:681–688`, FACT):** `ASM → AIES` (from data year 2023); `FAF5.7.1 → FAF6` (new
  zone system, 2026-07-31); `NBI → SNBI` (2026–27); `NWIS → USGS Water Data OGC API` (2027-02-22); StatCan permits
  `34-10-0066 → 0285 → 0292`; NAICS 2017 basis in CBP/AIES; corporate identities Holcim US → Amrize (spin
  2025-06-23, CIK `2035989`, file still `holcim-20260930.htm`), Giant → Heidelberg (2025-04-01), Summit → Quikrete
  (2025-02-10), PCA → ACA (May 2025, `E214`, `E325`).
- **Survivorship (`E329`, FACT):** MSHA retains 102 Abandoned cement IDs for closure history; ECHO's
  `FacActiveFlag` returns `Y` for every sampled row, so closures MUST be evidenced by MSHA status dates or FRS
  history.

### E.5 Unverified catalog gaps (`verified=N`, 10 rows; `OPEN-DATA-UNVER`)

| CSV ID | Dataset | Method | Fail-closed status until fetched |
|---|---|---|---|
| `CEN-11` | Census International Trade API — exports (Schedule B 2523) | `memory-unverified` | Keyed endpoint (`FCONC_CENSUS_KEY`); barred from twin balance until verified. |
| `CEN-13` | Commodity Flow Survey 2022 (SCTG 31) | `search-snippet` | Superseded by FAF6 benchmark (`TRN-10`); loose cross-check only. |
| `CEN-14` | Annual Survey of Manufactures (historical) | `memory-unverified` | Superseded by AIES (`CEN-01`); `HindcastOnly` once fetched. |
| `CEN-15` | TIGER/Line shapefiles (counties, roads, places) | `memory-unverified` | Primary `T1` road graph for M2 (`ADR-TWIN-04`). Fetched and registered since; the gym drives on its streets of one county. |
| `CEN-16` | County population and housing unit estimates | `memory-unverified` | Auxiliary demand denominator; barred until fetched and hashed. |
| `BLS-15` | Regional ready-mix PPI series (e.g. `WPU13330101B`) | `search-snippet` | Series IDs unconfirmed against BLS API; excluded from `RL-CON-03`. |
| `EIA-10` | Weekly on-highway diesel retail price | `memory-unverified` | Truck freight-rate covariate for M2; fetch via EIA API v2 (`EIA-09`). |
| `TRD-05` | AD/CVD orders on gray portland cement & clinker | `memory-unverified` | Trade-remedy overlay; check Federal Register/ACCESS before M2 import model. |
| `TRN-02` | USACE WCSC commodity code list (`5220` cement/concrete) | `search-snippet` | Archived code list only; verify against live WCSC CY2024 (`OPEN-TWIN-LPMS`). |
| `TRN-05` | USACE Lock Performance Monitoring System (LPMS) | `fetched-page(failed)` | Timed out; omit lock-delay series and use `TRN-04` + `USGS-17` (`OPEN-TWIN-LPMS`). |

## Appendix F. Licensing and confidentiality register

Nothing in this appendix is legal advice (`ADJ R-04`). It records observed licence texts, access terms, statutory
confidentiality rules and the fail-closed engineering controls enforced by `fconc-mirror`, `fconc-ingest`,
`fconc-materials::licence_screen` and `fconc-verify`.

### F.1 Public-data licence tiers (`T1`–`T4`, a summary column that no guard reads; exact 198-row partition of `R6_public_data_catalog.csv`, FACT)

The tiers are the catalog's **summary column**. The normative object is each source's per-operation rights matrix
and obligation set (F.5; `ADR-DATA-02`, `INV-DATA-2`; GPR A16), and no guard reads a tier. Confidentiality is a
separate axis (F.3, P2 §7 `ConfLabel`).

| Tier | Rows | Source IDs / families | Observed terms | Redistribution / gym rule | Guard & refusal |
|---|---:|---|---|---|---|
| **T1 — Public Domain** | **138** | `USGS-01..18` (18), `CEN-01..16` (16), `BLS-01..18` (18), `EPA-01..14,16..26` (25), `MSHA-01..11` (11), `OSHA-01..04` (4), `EIA-01..10` (10), `TRD-01..05` (5), `TRN-01..12,14..15` (14), `DOT-02..04` (3), `SEC-01..10` (10), `IND-09..10,13..14` (4) | US federal public domain; cite publisher (`E326`). | **Permitted** in raw CAS snapshots, derived twins and public fixtures with publisher attribution. | `G-DATA-LIC` (`FCONC-REF-250`) |
| **T2-OPEN — Open Attribution / CC0** | **22** | `CA-01..15` (15, Statistics Canada Open Licence), `CA-16..18,27,29` (5, OGL-Canada 2.0), `CA-19` (1, Canada.ca terms), `DOT-01` (1, NBI CC0 DataHub) | Statistics Canada Open Licence (forbids linking its data to identify a business; §44.6), Open Government Licence – Canada 2.0, Canada.ca terms, CC0 (`E326`). | **Permitted** with machine-generated `NOTICE` attribution bundle. | `G-DATA-ATTR` (`FCONC-REF-250`) |
| **T2-REVIEW — Unratified Public Record / Provincial / Directory** | **30** | `DOT-05..15` (11 state DOT AML/bid tabs), `IND-01,02,04,05,15..20` (10 NRMCA/NPCA/PCI dirs & state Buy Clean), `CA-20..26` (7 ON/QC/BC/AB registries & MTO DSM), `EPA-15` (1 EIP FOIA copy), `TRN-13` (1 HIFLD archive, varies by agency) | `"public record"`, `"no licence stated"`, provincial terms, `"not stated (FOIA)"`, or `"varies"`. | **Ingest-only** until primary terms text is fetched and `terms_sha256` ratified in `registries/sources.toml`. | `G-DATA-LIC` (`FCONC-REF-275`, exit 3; 252 withdrawn) |
| **T3-ODBL — Share-Alike** | **2** | `IND-11` (OSM Overpass, `ODbL 1.0`), `IND-12` (Overture Maps: Places `CDLA-Permissive-2.0`; Buildings & Transport `ODbL 1.0`) | ODbL 1.0 share-alike for derived databases (`E317`, `E326`). | **Never merged** into a non-ODbL derived database or fixture; an ODbL derived database ships only as the isolated `--overlay-odbl` layer. A produced work (a map, a route-distance table in a report) goes to its own ODbL produced-work analysis with notice (GPR A16). (Overture Places `CDLA-Permissive-2.0` split to `T2-OPEN` on ingest.) | `G-DATA-ODBL` (`FCONC-REF-254`, exit 3) |
| **T4-RESTRICTED — Paid / Copyright / Contract ToS** | **6** | `IND-06` (EC3 API/DB), `IND-07,08` (ACA Plant Info Summary & Market Intel), `IND-03` (NRMCA EPD v4), `SCM-01` (ACAA CCP PDF), `CA-28` (CAC) | EC3 bans commercial use & caching on free tier and resale/redistribution on all tiers (`E318`); ACA paid (`E325`); copyrighted PDFs (`E326`). | **Never redistributed or linked into public/gym bundles.** Caching and commercial analysis follow each source's own grant (EC3: denied, `E318`); "paid" or "restricted" alone implies neither (GPR A16). Human/private L3 calibration cross-check where access is granted. | `G-DATA-PRIV` (`FCONC-REF-255`, exit 7, for a denied cache or redistribution; `FCONC-REF-253` for a denied analysis; `FCONC-REF-275` where a right is `Unknown`) |

### F.2 External benchmarks, tools and the `matdb` licence screen

| Asset / Corpus | Observed licence & anchor | Screen verdict | Engineering rule (`DESIGN`) |
|---|---|---|---|
| UCI Concrete Compressive Strength (1,030 rows) | `CC BY 4.0` (`E339`, verified at UCI) | `T2-OPEN` | Admitted to public calibration fixtures with `NOTICE` attribution. |
| Meta BOxCrete (`SustainableConcrete`, 123 mixes) | `MIT` (`E340`, R7 GitHub check; re-check rate-limited) | `T2-OPEN` | Verify `LICENSE` SHA-256 at M0 mirror sync; admitted with attribution. |
| VCCTL (`jwbullard/VCCTL`) | `MIT`-style (`E341`, R7 check); legacy NIST CEMHYD3D `OPEN` | `T2-OPEN` (VCCTL) | Dev oracle / calibration only; CEMHYD3D held until public-domain status verified. |
| Tzanetos–Blondin (2023) 263 Quebec RMX instances | `CC BY 4.0` per R7; Mendeley fetch returned chrome (`E338`, `X4 L22`) | **`T2-REVIEW`** | Held ingest-only (`OPEN-DATA-TB23`) until primary licence text is hashed into CAS. |
| Kinable et al. (2014) RMX dispatch instances | Licence text not found (`E338`) | **Rights `Unknown`** beyond access (was `T4`; GPR A16) | Fail-closed per operation (`OPEN-DATA-KINABLE`, `FCONC-REF-275`); never redistributed. |
| Life-365 / TxDOT ConcreteWorks / CEMDATA18 | Life-365 All Rights Reserved (terms `OPEN`); ConcreteWorks EULA (`FACT[U]`); CEMDATA18 free download (`FACT[U]`, `E342`) | Life-365: `RedistributeSource` **`Denied`**; ConcreteWorks and CEMDATA18: **`Unknown`** until the terms are hashed | Never redistributed or linked; verify terms before any dev-oracle cross-check. |
| FrankenSim `matdb seed-v1` (873 packs) | Compiler checks only `redistribution = permitted` + non-empty text; admitted 2 `CC BY-NC-ND 4.0` packs (`C036–C037` VERIFIED) | **Custom screen required** | `fconc-materials::licence_screen` evaluates each pack's rights matrix per operation (P5A's `FCONC-REF-548`, exit 3; IR-27 F09). NC packs are refused for `CommercialAnalysis` (internal commercial optimization included; "internal Sim" is no exemption) unless a separate permission is recorded. ND packs may be adapted privately but never shared as adapted material (GPR A16). |
| Franken suite (`asupersync`, the suite roots, `matdb`) | The owner's own projects; the rider in their LICENSE text (`C005`, `E119–E123`) places no condition on this program | not screened: the owner's own | No tier and no gate (IR-13). Suite code enters as pinned lifts, workers or Data (§30, §32). |

### F.3 Confidentiality, statutory CBI, disclosure suppression and vertical firewalls

| Class | Sources & legal / operational basis | Representation (`fconc-core`) | Handling & guard (`DESIGN`) |
|---|---|---|---|
| **Statutory CBI (EPA)** | GHGRP Subpart H monthly/annual clinker (`98.86(a)(1)`, `(b)(16)`), clinker/CKD EFs (`(b)(17)–(18)`), cement output (`76 FR 30782`, `79 FR 63750`, `78 FR 71904`; `E275`) | `CellValue::CbiWithheld` → `KnowledgeState::NotObservable` | Never inferred as `Observed` (`FCONC-REF-258`); plant capacity modelled only as `CapacitySource::PosteriorEnSrf` (P2 §8.7) or `Unidentified` (`FCONC-REF-802`). |
| **Statutory / Regulatory Restricted Freight** | STB Confidential Carload Waybill Sample (`TRN-06`); USACE terminal-level WCSC & LPMS commodity detail (`R6:650`) | `NotObservable` (public lane uses masked PUWS & port aggregates) | Never requested or cached in public twin; calibrate solely to masked distribution shapes and MYB T10 splits (`E226`). |
| **Statistical Disclosure Suppression** | BLS QCEW `"N"` (`298/309` cement, `1,828/2,111` [86.6%] RMX counties, `E310`); Census CBP `G`/`H` noise & omitted counties (`R6:649`); Economic Census `(D)`; USGS `"W"` (PR clinker); StatCan `..`/`x`/null (ON cement, `E322`); EIA MECS `"W"` | `CellValue::Suppressed` → `KnowledgeState::Redacted` (`MissingNotAtRandom`) | Imputation into `Observed` refused (`FCONC-REF-258`); district `"W"` queries refused unless masked (`FCONC-REF-803`); RMX modelled via Tier D capture–recapture (`ADR-TWIN-05`). |
| **Non-Collection** | MSHA MNM production (`COAL_PRODUCTION = 0` in all 1,853 cement rows, `E281`, `E302`); EIA-923 fly-ash ASTM C618 quality (`E304`) | `KnowledgeState::NotObservable` | Documented as structural absence; MSHA hours restricted to `Covariate` operator (`R² = 0.295`). |
| **Operator API Keys** | Census (`E315`), DOL API v4 (`MSHA-10`, `OSHA-04`; ToS prohibits sharing, `R6:645`), EIA v2 (`EIA-09`), BLS v2, USITC DataWeb (Login.gov), NOAA CDO v2 | Per-operator env vars in `SourceEntry::credential_env` | Never committed, logged, bundled in CAS, or shared across accounts; absent key refuses cleanly (`FCONC-REF-256`, exit 5). |
| **Tenant Private, MNPI & Vertical Desk Firewall** | Tenant dispatch/batch/QC Shadow feeds (`OPEN-AUTH-2`), private plant/pricing records, FC-4 cement-vs-RMX vertical desks (`ADJ R-10`, `NL-7`) | P2 §7's product `ConfLabel { compartments, restrictions, provenance }`: compartments `Tenant(t)`, `Firm(f)`, `Desk{f, d}` and `Customer{f, d, c}`; restriction tags `Mnpi{issuer, window}`, `Cbi{source}`, `PersonalData` and `Embargo` (IR-15); never a licence obligation (GPR A16) | A join takes the set union of compartments and restrictions, so readers are intersected and a join never adds a reader (`E019`; IR-15); `Declassify` is a separate audited act; cross-desk leakage blocked in FC-4; any `Tenant(t)`-labelled digest in a public/gym export refuses with P2's `FCONC-REF-211` `ConfidentialityDowngrade` (exit 7), and an exposed `Cbi{source}` field with P2's `FCONC-REF-212`; never with the licence code 255 (IR-27 F10). |

### F.4 Verification summary

- `GATE-DATA-01` (M0) executes 50 planted negative controls against `G-DATA-LIC`, `G-DATA-ODBL`, `G-DATA-PRIV`,
  `G-DATA-CBI`, and `fconc-materials::licence_screen` (`FCONC-REF-253..255`, `258`; 252 withdrawn; matdb packs:
  P5A's `548`; `ConfLabel` flows: P2's `211`, `212`), plus the rights fixtures `FX-DATA-RIGHTS-01..05`
  (`FCONC-REF-274`, `275`).
- `GATE-DATA-AVAIL-01` (M0) executes the clock and availability fixtures (`FCONC-REF-276`, `277`).
- `fconc mirror verify --all` re-hashes raw CAS bytes offline (`fconc-verify`), verifies that every ancestor of a
  `PublicFixture` or `GymBundle` grants the export's redistribution operation and that no `ConfLabel` restriction
  excludes the public reader, and regenerates `NOTICE` from the full accumulated obligation set.

### F.5 Per-operation rights matrix (DESIGN defaults by tier; per-source overrides in `registries/sources.toml`)

`G` = granted; `G+o` = granted with obligations (attribution, share-alike or notice) carried to every descendant;
`D` = denied by the terms; `P` = needs a recorded permission; `U` = unknown until terms are hashed, which refuses
that operation only (GPR A16). A source's own hashed terms override its tier default. The matdb lane reads this same
matrix, and its refusals are P5A's 548 (§32.8; IR-27 F09): the NC/ND column's `D`, `U` and ungranted `P` cells refuse
548, while the other columns' `D` or ungranted `P` refuse 253 and their `U` refuses 275. The operation set is a
versioned suite schema (P5A FMT-SUITE-1), so adding or splitting a row is a declared compatibility class with a
migration. Nothing here is legal advice.

| Operation | T1 (US federal PD) | T2-OPEN (StatCan, OGL-Canada, CC0, CC BY) | T2-REVIEW | T3-ODBL | T4 (EC3 example) | NC/ND pack (matdb `CC BY-NC-ND`) |
|---|---|---|---|---|---|---|
| Access | G | G | G | G | G (key holder) | G |
| InternalAnalysis (non-commercial purpose) | G | G | G | G | G (free tier: "research and pilots", `E318`) | G |
| CommercialAnalysis (incl. internal optimization) | G | G+o | U | G | D on free tier (`E318`); P on a licensed tier | P (NC is a purpose restriction) |
| Adaptation | G | G+o | U | G (share-alike applies if shared) | U | G privately; never shared (ND) |
| CacheForReuse | G | G | U | G | D (`E318`) | G (non-commercial purpose only) |
| RedistributeSource | G+o (publisher citation) | G+o | U | G+o (ODbL) | D | G+o unmodified, non-commercial only |
| PublishProducedWork | G+o | G+o | U | G+o (ODbL produced-work notice) | U | U |
| RedistributeDatabase | G+o | G+o | U | G+o (ODbL only) | D | G+o unmodified, non-commercial only |
| RedistributeDerivedDatabase | G+o | G+o | U | G+o (ODbL share-alike only) | D | D (ND) |

```PART-REGISTERS
ADR-DATA-01 | Permanent two-crate ingest closure (fconc-mirror, fconc-ingest) with file-exchange boundary | §33.3
ADR-DATA-02 | Per-operation SourceRights + LicenceObligations are the control; tiers T1-T4 a summary column (A16) | §33.3
ADR-DATA-03 | First-print CAS archive, separated timestamps, per-source ArchiveAvailability (P5B owns; P2 reads; EM-11) | §33.3
ADR-DATA-04 | Access-shift hardening for 2025-2027 Census/BLS/HIFLD/NWIS/Overture/GHGRP decay | §33.3
ADR-DATA-05 | Typed CellValue preservation for disclosure suppression and statutory CBI | §33.3
ADR-DATA-06 | Day-1 pre-ledger forecast tape (RL-CON-01..08 plus IW-11), witness, α-split, LearningProtocol | §33.3
ADR-DATA-07 | Five source clocks, typed FetchOutcome and AvailabilityEvent; retirement only on confirmed event (A17) | §33.3
ADR-DATA-08 | Scoped AvailabilityAssertion and per-facet coverage statistics for negative claims (R17) | §33.3
ADR-TWIN-01 | Bitemporal asset spine (Tier A-F), DatedAlias, SiteParentId seam; cites P2 §9.6 IdentityEvidence | §34.3
ADR-TWIN-02 | Multi-key plus geographic 12-step ER pipeline with census verification and provenance clusters | §34.3
ADR-TWIN-03 | EnSRF capacity/flow posterior, three-field identifiability, sparse observations, no bare f64 | §34.3
ADR-TWIN-04 | Multimodal delivered cost, imports; county demand is model-based disaggregation absent target | §34.3
ADR-TWIN-05 | Tier D ready-mix multiple-systems model on a defined population unit, PI fallback, RmxSynthetic | §34.3
ADR-TWIN-06 | Staged FC-5 roles, sealer-only WorldDraw under the constraint split, reduction test, one-seat Fence | §34.3
ADR-TWIN-07 | Three-way constraint split (identities / scope-aware operators / exact controls) + ReconciliationReport | §34.3
ADR-TWIN-08 | CAP-OBSERVE EvidencePlan: act now vs robust action vs measure first, predicted vs realized VOI | §34.3
INV-DATA-1 | Register-before-resolve and first-print external-witness integrity on real lanes | §33.5
INV-DATA-2 | Obligations accumulate as a set and rights meet per operation; ConfLabel checked separately (A16) | §33.5
INV-DATA-3 | No suppression or statutory CBI coercion into Observed numeric fields | §33.5
INV-DATA-4 | Mandatory T2a+T2b destination sum, WPU-only PPI and no unmeasured cross-lane pooling | §33.5
INV-DATA-5 | Zero silent stand-in substitution on missing CAS snapshots | §33.5
INV-DATA-6 | Clocks separate; empty result classified; no retirement from a deadline or API failure (A17) | §33.5
INV-DATA-7 | Negative availability statements cite a scoped, append-only AvailabilityAssertion (R17) | §33.5
INV-DATA-8 | No first-print claim outside ArchiveAvailability, gaps included (278); revised series exploratory only (219) | §33.5
INV-TWIN-1 | Bare point only for a Calibrated IdentifiedFunctional or verified disclosure; three fields shown | §34.5
INV-TWIN-2 | Exact identities per world, observations within error models, controls only with scope proof | §34.5
INV-TWIN-3 | Sealer-only execution boundary for fconc twin draw confirmation sampling | §34.5
INV-TWIN-4 | Bar RmxSynthetic stratum nodes from Observed real-asset exports | §34.5
INV-TWIN-5 | Single adaptive seat per FC-5 promotional run and unconditional refusal of real pricing advice | §34.5
INV-TWIN-6 | One original observation (provenance cluster) counts once in identity, fits and VOI | §34.5
INV-TWIN-7 | DataIdentifiability depends on operators and likelihood only; priors never change it (A02) | §34.5
INV-TWIN-8 | No reduced model replaces the ensemble without a passing ReductionTest; stress worlds kept (A24) | §34.5
INV-TWIN-9 | Predicted VOI registered before acquisition; realized never edits it; gain vs effect apart (A25) | §34.5
INV-TWIN-10 | County output is ModelBasedDisaggregation unless GATE-TWIN-COUNTY-01 passed (A05) | §34.5
INV-TWIN-11 | Aggregates over restricted populations pass P3C audit_release on one ReleaseLedger; no 2nd auditor | §34.5
G-DATA-LIC | Verifies source_id membership, lifecycle status, met per-operation rights and ratified terms_sha256 | §33.5
G-DATA-ATTR | Emits generated NOTICE from the full accumulated obligation set of every ancestor | §33.7, App. F
G-DATA-ODBL | Rejects non-ODbL derived-database exports with a ShareAlike ODbL ancestor; routes produced works | §33.5
G-DATA-PRIV | Blocks operations a source's grant denies (EC3 caching) and ConfLabel-restricted flows from bundles | §33.5
G-DATA-CBI | Enforces CellValue::Suppressed and CbiWithheld preservation at ingest and query | §33.5
G-DATA-CLOCK | Enforces separate source clocks and FetchOutcome classification before lifecycle changes | §33.5
G-DATA-AVAIL | Enforces scoped AvailabilityAssertion citations on negative availability statements | §33.5
G-TWIN-ID | Blocks bare numeric rendering unless Calibrated IdentifiedFunctional or verified disclosure | §34.5
G-TWIN-AGG | Verifies identities on every draw and operator residuals within error models | §34.5
G-TWIN-CIRC | Rejects USGS-derived series (NRMCA volume) from twin observation operator registry | §34.5
G-TWIN-FENCE | Enforces single adaptive seat, frozen CON-MS-22 rivals and fail-closed reaction blocking | §34.5
G-TWIN-RECON | Requires ScopeCompatProof for exact controls and a ReconciliationReport for every conflict | §34.5
G-TWIN-PROV | Keys evidence, operators and evidence options on ProvenanceClusterId | §34.5
G-TWIN-REDUCE | Requires a passing ReductionTest and retained stress worlds before any ensemble collapse | §34.5
G-OBS-VOI | Requires witnessed predicted VOI before acquisition; appends realized VOI | §34.5
FMT-SNAP-1 | Content-addressed ingest-to-main snapshot exchange: separated dates, FetchOutcome, obligations, ConfLabel | §33.4
FMT-TWIN-1 | Versioned bitemporal AssetRecord and CapacityEstimate (CapacityMeasure, three fields) exchange format | §34.4
FCONC-REF-250 | UnknownSourceId (exit 3): source_id absent from registries/sources.toml | §33.6
FCONC-REF-251 | ForbiddenOrRetiredEndpoint (exit 3): live call to Forbidden NWIS or retired HIFLD | §33.6
FCONC-REF-252 | Withdrawn, never emitted; see FCONC-REF-275 (unratified T2-REVIEW export = Unknown right; IR-27 F11) | §33.6
FCONC-REF-253 | LicenceScreenFailed (exit 3): non-matdb data-lane source's met right Denied or ungranted (matdb: P5A 548) | §33.6
FCONC-REF-254 | OdblContamination (exit 3): ODbL leaf joined into a non-ODbL derived-database export | §33.6
FCONC-REF-255 | RestrictedSourceLeak (exit 7): grant denies cache/redistribution (licence only; ConfLabel: P2 211/212) | §33.6
FCONC-REF-256 | MissingOperatorCredential (exit 5): keyed API invoked without operator env var | §33.6
FCONC-REF-257 | NonFirstPrintForSkillLane (exit 3): revised vintage supplied to first-print skill lane | §33.6
FCONC-REF-258 | SuppressedOrCbiImputed (exit 3): suppressed or CBI cell written as Observed | §33.6
FCONC-REF-259 | InvalidMeasurandOrPooling (exit 3): T2a-only, WPU+PCU double count or unmeasured pooling | §33.6
FCONC-REF-270 | LateForecastRegistration (exit 3): registration at or after publication/cutoff | §33.6
FCONC-REF-271 | MissingExternalWitness (exit 8): skill-lane registration without external timestamp proof | §33.6
FCONC-REF-272 | SnapshotMissingFromCas (exit 8): required CAS digest absent; stand-in refused | §33.6
FCONC-REF-273 | DateBasisConflation (exit 3): missing or equated valid_period and refreshed_at | §33.6
FCONC-REF-274 | ObligationDropped (exit 8): export lacks an obligation inherited from an ancestor | §33.6
FCONC-REF-275 | RightUnknownForOperation (exit 3): met right for the requested operation is Unknown | §33.6
FCONC-REF-276 | EmptyResultMisclassified (exit 3): failure/unpublished read as zero or retirement; deadline misused | §33.6
FCONC-REF-277 | UnscopedAvailabilityClaim (exit 3): negative availability lacks facet, catalog, date, exclusions | §33.6
FCONC-REF-278 | ArchiveOverclaim (exit 3): first-print claim outside ArchiveAvailability, gaps included; plan-wide code | §33.6
FCONC-REF-800 | PlantOutputNotPublicFact (exit 3): Measured plant output requested for undisclosed site | §34.6
FCONC-REF-801 | NonIdentifiedBarePoint (exit 3; was PriorDominatedBarePoint): bare point for non-identified latent | §34.6
FCONC-REF-802 | CbiDerivedAsObserved (exit 3): CO2/CBI-derived capacity tagged EvidenceClass::Measured | §34.6
FCONC-REF-803 | DistrictWithheldCell (exit 3): unmasked value requested for USGS W-withheld district | §34.6
FCONC-REF-804 | CircularObservationOperator (exit 3): NRMCA or derived series admitted as twin operator | §34.6
FCONC-REF-805 | SyntheticRmxAsRealAsset (exit 3): RmxSynthetic node exported without synthetic stratum tag | §34.6
FCONC-REF-806 | UnadmittedTwinForConfirmation (exit 7): posterior lacks TwinAdmission for gym seeding | §34.6
FCONC-REF-807 | UnresolvedCensusPlant (exit 8): Tier A ER compile leaves unexplained Unresolved facility | §34.6
FCONC-REF-808 | SealerOnlyWorldDraw (exit 7): non-sealer caller invokes fconc twin draw | §34.6
FCONC-REF-809 | TwinFenceOrPricingAdvice (exit 7): multi-adaptive promotion or real-party pricing advice | §34.6
FCONC-REF-810 | Withdrawn, never emitted: emit P2 166 at ingest (missing product or kind; IR-27 F12; reserved against reuse) | §34.6
FCONC-REF-811 | Withdrawn, never emitted: capacity mismatch is P2 166 / 171 / 162 (reserved against reuse) | §34.6
FCONC-REF-812 | IdentifiabilityChangedByPrior (exit 8): status differs only by prior/parameterization/duplicate | §34.6
FCONC-REF-813 | ScopeIncompatibleControlTotal (exit 3): exact control admitted without ScopeCompatProof | §34.6
FCONC-REF-814 | SilentReconciliation (exit 8): latents perturbed to force agreement without residual record | §34.6
FCONC-REF-815 | Withdrawn, never emitted: provenance double count is P2 FCONC-REF-243 (reserved against reuse) | §34.6
FCONC-REF-816 | CountyAllocationAsValidated (exit 3): county vector labelled validated with no county target | §34.6
FCONC-REF-817 | CollapseWithoutReductionTest (exit 8): reduced network used without passing ReductionTest | §34.6
FCONC-REF-818 | RedundantEvidencePurchase (exit 3): option re-buys an ingested or span-redundant observation | §34.6
FCONC-REF-819 | VoiUnregistered (exit 3): realized VOI without witnessed prior prediction, or prediction edited | §34.6
FCONC-REF-820 | MultiListEstimatorUnderspecified (exit 3): Tier D estimate without declared RmxFrame/model | §34.6
FCONC-REF-821 | ErAccuracyOverclaim (exit 3): ER bound tighter than CP upper bound, or no recall/abstention | §34.6
GATE-DATA-01 | M0 licence/rights/CBI firewall: 0 leaks, 0 dropped obligations, 50/50 controls, FX-DATA-RIGHTS 5/5 | §33.9
GATE-DATA-02 | M0 Week-1 mirror gate: core T1/T2 hashed, separated dates, FetchOutcome, 0 NWIS/HIFLD calls | §33.9
GATE-DATA-AVAIL-01 | M0 source-clock and scoped-availability fixtures FX-DATA-CLOCK-01..05, FX-DATA-AVAIL-01..02 | §33.9
GATE-TWIN-ER-01 | M1/M2 census ER gate over 91 GHGRP and 99 MSHA records and 93 MYB T5 clinker plants; 0 unexplained Unresolved | §34.9
GATE-TWIN-ER-02 | M1/M2 public link accuracy on GATE-ID-CAL-01's pairs: CP bounds, recall LB ≥0.85, abstention ≤10% | §34.9
GATE-TWIN-CAP-01 | M1/M2 held-out company capacity gate: MAPE ≤20%, company bias ±20%, coverage on ≥50 independent units; <3 companies or <50 units records NotRun{too_few_units} (D5) | §34.9
GATE-TWIN-CAPM-01 | M0 P2 FX-CAP-MEAS-01 cases on twin paths (166, 171, 162) plus §8.7 registry match | §34.9
GATE-TWIN-IDENT-01 | M0/M1 identifiability fixtures: two plants one total; priors never change status (6/6) | §34.9
GATE-TWIN-RECON-01 | M1 constraint-split and reconciliation fixtures FX-TWIN-RECON-01..05 | §34.9
GATE-TWIN-MSE-01 | M1/M2 multiple-systems simulation: nominal-90% coverage ≥85% per family or PI bounds ship | §34.9
GATE-TWIN-CLOSE-01 | M1/M2 cross-source TwinClosure KATs (0.850 t/t CO2/clinker - 0.527 = 0.323 combustion) | §34.9
GATE-TWIN-AGG-01 | M2 posterior integrity: identities on every draw, operator residuals within error models | §34.9
GATE-TWIN-ID-01 | M2 rendering gate: 0 non-identified bare numbers across 50 probes; three fields shown | §34.9
GATE-TWIN-COUNTY-01 | M2 independent county-target gate (data-conditional, NotRun{no_target}); IUT vs both baselines; wrong within-state allocation must fail | §34.9
GATE-TWIN-FLOW-01 | M2 multimodal delivered-cost gate: MYB T10 ±5 pp, USGS T2a+T2b ±2%, OOS state aggregates | §34.9
GATE-TWIN-LANE-01 | TwinAdmission gate (M3, rerun M4): IUT, both lanes beat seasonal naive at one-sided 0.025 over 12 one-month-ahead first prints from t0; IE if short | §34.9
GATE-TWIN-COLLAPSE-01 | M2 ReductionTest fixtures (rare-shortage, positive control, inadmissible mean); M3+ use | §34.9
GATE-OBS-01 | M2 CAP-OBSERVE Sim gate: IUT, each (class x metric) paired gain LB > 0 at α 0.05 vs equal-cost random; may end IE | §34.9
GATE-OBS-02 | M3 Shadow VOI calibration: predicted vs realized information gain CalibrationReport; a report gate, passes when the report is produced (P6 rule 8) | §34.9
GATE-OBS-03 | M1 no-re-buy fixtures: same provenance cluster or span-redundant option scores zero; act-now case | §34.9
GATE-PERF-TWIN-01 | M2 EnSRF CPU budget; national plant-day flows within P5A H-NS-SCALE-B (≤60 s, 4.3e4 nodes) | §34.9
KILL-DATA-LIC | GATE-DATA-01 leak or dropped obligation -> quarantine CAS roots, synthetic-only fixtures; integrity kill | §33.9
KILL-DATA-GHGRP | Confirmed repeal/discontinuation or registered window expiry (never the deadline) -> freeze RY2023 | §33.9
KILL-WEDGE-SPLIT | Month-4 2-wk time-box exceeded on FRS+MSHA census -> defer ER/cap compile to M2 (BudgetExceeded); twin scenario-only | §33.9
KILL-IW11-LANES | IW-11 lane dropped from skill claims on its equivalence bound; n_eff <30 at Month 12: IE record only (ie_only); a futility retirement is GATE-FCST-03's IE | §33.9
KILL-TWIN-ER | GATE-TWIN-ER-01/-02 fails -> district MYB controls + Unidentified plant capacities | §34.9
KILL-TWIN-CAP | GATE-TWIN-CAP-01 fails (ModelInvalid) -> district MYB totals + Unidentified undisclosed plants | §34.9
KILL-TWIN-FLOW | GATE-TWIN-FLOW-01 fails -> freeze FC-5 at tabular spine without multimodal routing | §34.9
KILL-TWIN-DEMOTE | IE record only (ie_only), no kill (IR-28 G01.4): >80% Tier A plant functionals unidentified -> unsupported claims stay refused | §34.9
KILL-TWIN-COLLAPSE | Collapse per decision class only after a passing ReductionTest; rank corr never sufficient | §34.9
KILL-OBS-1 | per arm, GATE-OBS-01 or P4 GATE-GYM-VOI-01 decided loss (NoMaterialBenefit vs Δ_obs, EconomicallyDominated) -> no ranking for that arm | §34.9
KILL-TWIN-COUNTY | GATE-TWIN-COUNTY-01 decided loss vs a baseline or known-answer breach -> ModelBasedDisaggregation county output | §34.9
KILL-TWIN-LANE | GATE-TWIN-LANE-01 decided loss (a lane below δ_min) -> scenario-only twin (806) | §34.9
OPEN-DATA-RHO | Per-source ArchiveAvailability and (rho_d, phi_d) from authentic vintages (Stats/Data, M0, stress) | §33.10
OPEN-DATA-GHGRP | EPA Subpart-H repeal & RY2024/25 release after the 2027-03-10 deadline (Data, M2, RY2023) | §33.10
OPEN-DATA-PUBLAG | GHGRP deadline-to-release history fixing the RY2025 PublicationDelayPolicy (Data, M0) | §33.10
OPEN-DATA-RIGHTS | Nine-operation SourceRights for 198 rows and benchmarks (Data, M0, Unknown refuses) | §33.10
OPEN-DATA-TX | TxDOT MPL Dashboard exportability (Data, M1, TX terminals Incomplete <0.70) | §33.10
OPEN-DATA-TB23 | Primary Mendeley CC BY 4.0 check for Tzanetos-Blondin 263 instances (Data, M0, T2-REVIEW) | §33.10
OPEN-DATA-KINABLE | Licence terms of Kinable 2014 dispatch benchmark (Data, M0, rights Unknown, not T4) | §33.10
OPEN-DATA-CA-RHO | Cross-border US-Canada rho and StatCan tonnage status (Stats/Data, M1, never pool) | §33.10
OPEN-DATA-UNVER | Live verification of 10 verified=N catalog rows (Data, M1, barred by absence from the registry) | §33.10
OPEN-TWIN-FRS | Full-file EPA FRS join & 93/91/84/97 clinker reconciliation (Data, M1, KILL-WEDGE-SPLIT) | §34.10
OPEN-TWIN-PEAKCO2 | Multi-year RY2019-23 GHGRP harvest & retired-kiln guard (Data, M1, KILL-TWIN-CAP) | §34.10
OPEN-TWIN-BASIS | Primary SEC CAS filings for >=3 basis-typed capacities (Research, M1, Unidentified) | §34.10
OPEN-DATA-MO-USD | Miller-Osborne $0.46/t-mile dollar-year & DR workbook (Research, M1, +/-2x prior) | §34.10
OPEN-TWIN-EQBM | Spatial Bertrand-Nash / joint-profit diagnostic benchmark for M3 FC-5 (Modeling, M3, omit Δ) | §34.10
OPEN-TWIN-LPMS | USACE LPMS & WCSC code 5220 verification (Data, M2, TRN-04 + USGS-17 fallback) | §34.10
OPEN-TWIN-COUNTY | Independent county demand target and GATE-TWIN-COUNTY-01's design (Data, M2, ModelBasedDisaggregation label, NotRun{no_target}) | §34.10
OPEN-TWIN-RMXUNIT | Ready-mix population unit, status universe and list units (Data, M1, PI bounds only) | §34.10
OPEN-TWIN-HARDPAIRS | Hard-pair adjudication protocol and representative sample (Data, M1, heuristic label) | §34.10
OPEN-OBS-1 | Cost, delay and access model for EvidenceOption kinds (Modeling, M2, information-only ranking) | §34.10
OPEN-OBS-2 | GATE-OBS-01's registered advantage Δ_obs per class and metric (Modeling, M1, no NoMaterialBenefit kill without it) | §34.10
BET-DATA-1 | Full-cycle loss-differential rho_d keeps RL-CON-01/02 24m n_eff LCB >=80 (M0 archive-aware; else M3, 12 first prints from the Day-1 tape) | §33.9
BET-TWIN-1 | Multi-year peak-CO2 CEMS-stratified EnSRF cuts held-out capacity MAPE below 20% (M1/M2) | §34.9
BET-TWIN-2 | Tabular CementSpine-0 upgrades to M2 multimodal FC-5 with zero schema breaks (M2) | §34.9
BET-OBS-1 | EvidencePlan beats equal-cost random on value gain per $ (GATE-OBS-01); 2x ratio reported, not gated (M2) | §34.9
FX-DATA-RIGHTS-01 | Mixed USGS/OGL/ODbL/contract output keeps all four obligations | §33.9
FX-DATA-RIGHTS-02 | NC-ND matdb pack refuses 548 for CommercialAnalysis without permission; data-lane denial 253 | §33.9
FX-DATA-RIGHTS-03 | OSM-derived produced work reaches ODbL produced-work analysis; derived-DB join refuses 254 | §33.9
FX-DATA-RIGHTS-04 | Cache permission per source and operation (EC3 denied; permitting paid source cached) | §33.9
FX-DATA-RIGHTS-05 | Unhashed terms stay Unknown, refuse 275, never relabelled T4 | §33.9
FX-DATA-CLOCK-01 | Missing release before registered window stays NotYetPublished; no repeal | §33.9
FX-DATA-CLOCK-02 | Empty array with API/HTTP/schema error is QueryOrApiFailure, never a true zero | §33.9
FX-DATA-CLOCK-03 | Delayed release then recovery: LatePublication then Active, both kept | §33.9
FX-DATA-CLOCK-04 | Formal repeal with accessible history: prospective retirement, HindcastOnly vintages | §33.9
FX-DATA-CLOCK-05 | 2027-03-10 is EPA-09's reporting deadline only; copying it to another clock refuses 276 | §33.9
FX-DATA-AVAIL-01 | Unscoped "no plant output exists" refuses 277; scoped assertion passes | §33.9
FX-DATA-AVAIL-02 | Catalog update supersedes assertion; historical evidence digests unchanged | §33.9
FX-DATA-ARCHIVE-01 | No-archive source runs prospective; MIS/PPI/C30 audits record gaps; overclaims refuse 278 | §33.9
FX-TWIN-CONF-01 | Capsule counterexample: superseded formula gives 0.9190665 (0.78, age=tau) and 0.6321206 (none) | §34.3
FX-TWIN-CAPM-01 | Cement capacity used as clinker capacity on a twin path refuses P2 166 | §34.9
FX-TWIN-CAPM-02 | Calendar-year total used as instantaneous rate on a twin path refuses P2 171 | §34.9
FX-TWIN-CAPM-03 | Short ton silently treated as metric tonne on a twin path refuses P2 162 | §34.9
FX-TWIN-CAPM-04 | CapacityEstimate.measure matches P2 §8.7 CapacityMeasure field for field | §34.9
FX-TWIN-IDENT-01 | Two plants, one total: sum identified, difference unidentified; prior narrowing changes no status | §34.9
FX-TWIN-IDENT-02 | Strongly correlated priors leave DataIdentifiability unchanged | §34.9
FX-TWIN-IDENT-03 | Parameter rescaling leaves DataIdentifiability unchanged | §34.9
FX-TWIN-IDENT-04 | Three defensible priors: one feasible set, three printed intervals | §34.9
FX-TWIN-IDENT-05 | Duplicated observation (one cluster) fitted once; posterior unchanged | §34.9
FX-TWIN-IDENT-06 | Informative audited prior plus disclosure: IdentifiedFunctional at var_ratio ~0.95 | §34.9
FX-TWIN-RECON-01 | MYB 93 vs GHGRP 91 basis conflict gives ExplainedResidual, not infeasibility | §34.9
FX-TWIN-RECON-02 | Mass balance holds per world while two reported totals disagree | §34.9
FX-TWIN-RECON-03 | One raw report via two distributors fitted once; double fit refuses P2 243 | §34.9
FX-TWIN-RECON-04 | First print and revision are two vintages of one operator, not two observations | §34.9
FX-TWIN-RECON-05 | Partial-coverage operator admits its scope only; national exact control refuses 813 | §34.9
FX-TWIN-MSE-01 | Two-list Chapman known answer: true 200, overlaps 50/70/30 give 199.0/142.7/328.1 | §34.9
FX-TWIN-COUNTY-01 | Wrong within-state county allocation matching every state sum must fail the county gate | §34.9
FX-TWIN-COLLAPSE-01 | Rank corr 0.98 but 2% shortage draws: regret 0.2 $M, tail 2.0 vs 9.8; collapse refused | §34.9
FX-TWIN-COLLAPSE-02 | Positive control: identical rankings, tolerances met, admissible mean; collapse allowed | §34.9
FX-TWIN-COLLAPSE-03 | Inadmissible mean state (half-running kiln) rejected for medoid plus stress worlds | §34.9
FX-OBS-REDUNDANT-01 | Re-buying a USGS figure via a mirror (same cluster) scores zero and refuses 818 | §34.9
FX-OBS-REDUNDANT-02 | Option in the span of admitted operators scores zero information | §34.9
FX-OBS-ACTNOW-01 | All options' EVSI below cost plus delay: the plan returns act now | §34.9
RL-CON-01 | USGS MIS T1a (19 origin) + T4 clinker YoY log-deviation lane (never pooled with RL-CON-02) | §33.9
RL-CON-02 | USGS MIS T2a+T2b combined (58 destinations) YoY log-deviation lane (T2a-only banned) | §33.9
RL-CON-03 | BLS PPI 6 WPU series (1322, 1331-1335) first-print MoM lane (WPU-only) | §33.9
RL-CON-04 | Census C30 7 non-aggregate construction spending categories first-print SAAR monitor | §33.9
RL-CON-05 | Quarterly public cement issuer tons & $/t lane (calibration report only, never skill) | §33.9
RL-CON-06 | Annual GHGRP Subpart H (91 US) + ECCC (15 CA) facility CO2 lane (calibration only, AtRisk) | §33.9
RL-CON-07 | StatCan 23-10-0216 rail cement + 16-10-0048 RMX Canadian monthly monitor (never pooled US) | §33.9
RL-CON-08 | MSHA ProdQ subunit-30 mill hours quarterly activity covariate lane (never tonnage) | §33.9
RL-CON-BID-01 | Experimental DOT concrete bid-tab letting lane (IW-11; 12-mo n_eff >=30 falsifier) | §33.9
RL-CON-AML-01 | Experimental DOT approved-source plant/terminal event tape (IW-11; 12-mo falsifier) | §33.9
RL-CON-ASH-01 | Experimental EIA-923 8A fly-ash & EIA-860M retirement tape (IW-11; 12-mo falsifier) | §33.9
```
