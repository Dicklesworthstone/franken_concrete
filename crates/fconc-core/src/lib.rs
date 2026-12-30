//! `fconc-core`: the types every FrankenConcrete crate may name (plan §31.4, crate 1; IR-28 G04).
//!
//! This is the M0 slice that BD-090 needs. It holds no third-party dependency (ADR-PROG-13, ADR-SUB-12).
//!
//! - [`blake3`]: BLAKE3 content hashing, lifted from frankensim's `fs-blake3` (registries/lifts.toml).
//! - [`sha256`]: SHA-256, for digests that other tools state in it; lifted from franken_mining (same registry).
//! - [`det`]: the toolchain pin ([`det::ToolchainPin`]).
//! - [`gaterec`]: the gate record (FMT-GATEREC-1), its JSON-lines run log, and the e2e harness.
//! - [`refusal`]: every refusal code with its exit, effect state and fix, generated from
//!   `registries/refusals.toml` by `xtask gen-refusals` (ADR-GUARD-04; GATE-REF-01).
//! - [`units`]: integer quanta with a checked basis, exact rationals, receipted quantization, basis bridges and the
//!   §8 measures (capacity, plant population, CO₂ basis, strength measurands, moisture) (plan §8; GATE-UNIT-01).
//! - [`money`]: currency/year/basis-aware money, evidenced material prices and dated FX quotes (ADR-UNIT-11).
//! - [`econ`]: exact additive contingent-loss lifecycles, distinct actual cash and pathwise PV reconciliation.
//! - [`time`]: checked UTC arithmetic, the `QuadStamp` as-of rule and pinned civil calendars (ADR-UNIT-12).
//! - [`claim_record`]: one claim as an unchangeable record, with its adoption and its check against a pinned source.
//! - [`acceptance`]: simulation-only f′cr floors, specimen protocols, test criteria and initial obligations.
//!
//! - [`ids`]: typed, canonical IDs and a checked monotone allocator within a ledger-reserved namespace.
//! - [`kernel`]: how much work a long calculation may do, and how it is told to stop (plan §30.6, ADR-SUB-07).
//! - [`units::exact`]: widened rational arithmetic, cause-bound quantization and conserving allocation.
//!
//! The rest of the crate's contract (ledger `receipt`, admitted production decisions) is later work. See `CONTRACT.md`.

// The two lifted files are kept as upstream wrote them (registries/lifts.toml), so rustfmt leaves them alone.
#[rustfmt::skip]
pub mod blake3;
#[rustfmt::skip]
pub mod sha256;
pub mod acceptance;
pub mod adjustment;
/// The economic boundary: one group ledger of classified cash, EnterpriseValue and EquityValue, and their identity.
pub mod boundary;
/// The consequence-cache key: the complete conditional law, trigger counts named as such, and refusal 639.
pub mod cachekey;
/// The twin's capacity estimate: P2's CapacityMeasure enforced on the ingest, export and identify paths.
pub mod capest;
pub mod conduct;
/// Confidentiality as a product label: union join, intersected readers, the Fence's join and `Declassify`.
pub mod conf;

pub mod claim;
// Their files stand in the folder of `claim`, with which they leave this crate at M2 (registries/atlas.toml).
#[path = "claim/day.rs"]
pub mod claim_day;
#[path = "claim/record.rs"]
pub mod claim_record;
pub mod det;
/// Recorded external determinations: scope, revocation, and never issued by FC.
pub mod determ;
pub mod econ;
pub mod gaterec;
/// Complete supplied federal property-carrier duty histories and planned hours-of-service clocks.
pub mod hos;
/// Identity evidence scoring: the plan's one normative formula, per facet, with clusters and contradictions.
pub mod identity;
pub mod ids;
/// How far a federal rule, a law or a standard had got on a day, and what binds because of it (plan §23.3, ADR-REG-01).
pub mod instrument;
/// Whether MSHA or OSHA looks after safety at a workplace, by their agreement of 1979 (plan §23.3, ADR-REG-05).
pub mod jurisdiction;
pub mod kernel;
/// Exact rational CI-10 reconciler noise qualification (`KILL-CONS-1`, `FX-KILL-CONS-01`; plan §12.5).
pub mod kill_cons;
/// Exact carbonate calcination, capture and clinker process CO₂ factors (plan §14).
pub mod kiln;
/// Exact measured-input audits of supplied Sim axle, gross, vehicle, route and permit bounds.
pub mod load_limits;
pub mod money;
pub mod money_bridge;
/// Numeric profiles (`FMT-NUMPROF-1`), determinism classes, and `FX-NUM-PROFILE-01` cross-ISA fixtures (plan §12.4–§12.5).
pub mod numprof;
// Generated from registries/refusals.toml; `xtask check-refusals` compares its bytes with a fresh generation.
#[rustfmt::skip]
pub mod refusal;
pub mod reservation;
/// Conserved returned-concrete lots, inherited material clocks and supplied disposition authority.
pub mod returns;
/// Exact rational verified-gap admission (`ADR-ATLAS-04`, `FCONC-REF-452`; plan §31.6).
pub mod solver;
/// Supplied source clocks, first-print archive coverage and immutable scoped availability assertions.
pub mod source_availability;
/// What each source's terms allow, as `registries/sources.toml` states it.
pub mod source_registry;
/// Per-operation source rights, retained ancestor obligations and independent confidentiality admission.
pub mod source_rights;
/// Three-valued regulatory applicability: Kleene paths, bitemporal conditions, `watch` and enforcement.
pub mod status;
pub mod time;
/// A strict reader for the TOML subset that the registries use.
pub mod toml;
/// Twin identifiability from observation operators alone, apart from prior-relative contraction.
pub mod twin;
pub mod units;
/// The `UnmodeledRisk` wrapper and Good–Turing admission.
pub mod uu;
pub mod water;
/// The exact simplex on whole numbers of any length, for programs that outgrow `solver::lp` on the way.
pub mod wide_lp;

/// Immutable claim limits.
pub mod noclaim;

pub mod yield_audit;
/// Which cause fits a ready-mix plant's differences in cement and water, and what would settle it (plan §12.3).
pub mod yield_causes;

pub mod dispatch;

pub mod maturity;
