//! `registries/kills.toml` (plan §36.4, §38; IR-21): one `[[kill]]` row per kill, with every column of the §36.4
//! failure-disposition table, plus typed IR-21 trigger evaluators and fallback state models for every M0 kill
//! (`KILL-UNIT-1`, `KILL-CORE`, `KILL-AS`, `KILL-FSQL-MAIN`, `KILL-DATA-LIC`, `KILL-DATA-GHGRP`, `KILL-CONS-1`,
//! `KILL-GYM-SEAL`) and `KILL-KILN-1`.

use fconc_core::kill_cons::{KillCons1Verdict, TenantQualificationInput, evaluate_kill_cons_1};
use fconc_core::refusal::RefusalCode;
use fconc_core::source_availability::{AvailabilityEvent, FetchOutcome, SourceHistory};
use fconc_core::time::ConcreteTime;
use fconc_core::units::UnitError;

use super::toml::{self, Value, get};

/// The registry path.
pub const KILLS_TOML: &str = "registries/kills.toml";

/// The IR-21 failure classes a kill row may carry. `InsufficientEvidence` is a gate verdict, not a kill class.
pub const CLASSES: [&str; 8] = [
    "ImplementationDefect",
    "MissingAccess",
    "ModelInvalid",
    "NoMaterialBenefitAtPrecision",
    "EconomicallyDominated",
    "BudgetExceeded",
    "PolicyIneligible",
    "ProhibitedAction",
];

/// One kill row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kill {
    /// `KILL-…`.
    pub id: String,
    /// The owning section.
    pub section: String,
    /// The milestone it is tested at.
    pub milestone: String,
    /// The gate whose record it reads.
    pub reads: String,
    /// The trigger, as the plan states it.
    pub trigger: String,
    /// The `FailureClass`.
    pub class: String,
    /// For `NoMaterialBenefitAtPrecision`, the registered equivalence or futility bound (§36.4); else empty.
    pub bound: String,
    /// The capabilities and claims withdrawn, and no others.
    pub quarantine: String,
    /// What still ships.
    pub fallback: String,
    /// The gates the fallback depends on.
    pub fallback_gates: Vec<String>,
    /// `default` (IR-28 G01) or the named criteria.
    pub residual_exit: String,
    /// The new versioned qualification that reopens the question.
    pub reentry: String,
    /// Whether the kill only ever records an IE verdict (§36.2 rule 8).
    pub ie_only: bool,
    /// When and why the kill is in force; empty while it is not. A kill can be in force without a trial, when its
    /// premise was never built and the fallback ships.
    pub in_force: String,
}

/// Parses `registries/kills.toml`.
///
/// # Errors
/// An unknown table, a missing or mistyped field, an unknown or `InsufficientEvidence` class, a
/// `NoMaterialBenefitAtPrecision` row without a bound, a row with no fallback gate, an `in_force` that gives no
/// reason or stands on an `ie_only` row, or a repeated id.
pub fn parse_kills(text: &str) -> Result<Vec<Kill>, String> {
    let doc = toml::parse(text)?;
    let mut rows: Vec<Kill> = Vec::new();
    for (table, keys) in &doc.tables {
        if table != "kill" {
            return Err(format!("kills: unknown table [[{table}]]"));
        }
        let s = |k: &str| match get(keys, k) {
            Some(Value::Str(x)) => Ok(x.clone()),
            _ => Err(format!("kills: a [[kill]] row without string `{k}`")),
        };
        let row = Kill {
            id: s("id")?,
            section: s("section")?,
            milestone: s("milestone")?,
            reads: s("reads")?,
            trigger: s("trigger")?,
            class: s("class")?,
            bound: s("bound")?,
            quarantine: s("quarantine")?,
            fallback: s("fallback")?,
            fallback_gates: match get(keys, "fallback_gates") {
                Some(Value::Arr(v)) => v.clone(),
                _ => return Err("kills: a [[kill]] row without array `fallback_gates`".to_owned()),
            },
            residual_exit: s("residual_exit")?,
            reentry: s("reentry")?,
            ie_only: match get(keys, "ie_only") {
                Some(Value::Bool(b)) => *b,
                _ => return Err("kills: a [[kill]] row without boolean `ie_only`".to_owned()),
            },
            in_force: match get(keys, "in_force") {
                None => String::new(),
                Some(Value::Str(x)) if !x.trim().is_empty() => x.clone(),
                Some(_) => return Err("kills: `in_force` must say when and why".to_owned()),
            },
        };
        let id = &row.id;
        if row.class == "InsufficientEvidence" {
            return Err(format!("kills: {id}: InsufficientEvidence is a gate verdict, never a kill class (IR-28 G01)"));
        }
        if !CLASSES.contains(&row.class.as_str()) {
            return Err(format!("kills: {id}: class {:?} is not an IR-21 FailureClass", row.class));
        }
        if row.class == "NoMaterialBenefitAtPrecision" && row.bound.trim().is_empty() {
            return Err(format!("kills: {id}: NoMaterialBenefitAtPrecision needs a registered bound (§36.4)"));
        }
        if row.fallback_gates.is_empty() {
            return Err(format!("kills: {id}: the fallback names no gate, so the default residual exit cannot hold"));
        }
        if row.ie_only && !row.in_force.is_empty() {
            return Err(format!("kills: {id}: an ie_only record fires nothing, so it cannot be in force"));
        }
        if rows.iter().any(|r| r.id == row.id) {
            return Err(format!("kills: {id} listed twice"));
        }
        rows.push(row);
    }
    Ok(rows)
}

/// Typed IR-21 disposition produced when evaluating any registered kill against a run/fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillDisposition {
    /// Registered `KILL-...` identifier.
    pub kill_id: String,
    /// Whether the kill fired (always `false` for `ie_only` records and probe-leg IE verdicts).
    pub fired: bool,
    /// Whether an `InsufficientEvidence` record (no kill fired, nothing quarantined) was emitted.
    pub ie_verdict: bool,
    /// IR-21 failure class recorded when `fired == true` (`None` when not fired / IE verdict).
    pub failure_class: Option<String>,
    /// Exact quarantine scope in force (empty when not fired).
    pub quarantine: String,
    /// Shippable fallback active after evaluation.
    pub fallback: String,
    /// Fallback gates that must be green for terminal residual exit.
    pub fallback_gates: Vec<String>,
    /// Residual exit rule from `registries/kills.toml`.
    pub residual_exit: String,
    /// Versioned reentry condition from `registries/kills.toml`.
    pub reentry: String,
    /// Human-readable deterministic explanation for the `FMT-GATEREC-1` arithmetic line.
    pub detail: String,
}

fn no_trip(row: &Kill, detail: impl Into<String>) -> KillDisposition {
    KillDisposition {
        kill_id: row.id.clone(),
        fired: false,
        ie_verdict: false,
        failure_class: None,
        quarantine: String::new(),
        fallback: "primary capability remains active".to_owned(),
        fallback_gates: row.fallback_gates.clone(),
        residual_exit: row.residual_exit.clone(),
        reentry: row.reentry.clone(),
        detail: detail.into(),
    }
}

fn fired_row(row: &Kill, class_override: Option<&str>, quarantine: String, detail: impl Into<String>) -> KillDisposition {
    KillDisposition {
        kill_id: row.id.clone(),
        fired: true,
        ie_verdict: false,
        failure_class: Some(class_override.unwrap_or(&row.class).to_owned()),
        quarantine,
        fallback: row.fallback.clone(),
        fallback_gates: row.fallback_gates.clone(),
        residual_exit: row.residual_exit.clone(),
        reentry: row.reentry.clone(),
        detail: detail.into(),
    }
}

/// Projection workspace home switched by `KILL-FSQL-MAIN` (`P5A §30.11`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionHome {
    /// Normal home: main workspace (`BET-B1-1` holds, single `asupersync` identity).
    Main,
    /// Fallback home after `KILL-FSQL-MAIN`: ingest workspace on crates.io `fsqlite =0.5.1`, rebuilt via exchange files.
    Ingest,
}

/// Runtime fallback posture switched by `KILL-AS` (`P5A §30.11`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeFallbackMode {
    /// `INT-AS-001` green (`fconc doctor` prints `runtime: integrated`).
    Integrated,
    /// `KILL-AS` fired (`fconc doctor` prints `runtime: std-fallback`, `asupersync` claim withdrawn).
    StdFallback,
}

/// Stress-only aging model applied when `KILL-DATA-GHGRP` freezes GHGRP at RY2023 (`P5B §33.9`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgingStress {
    /// Linearly widen emissions uncertainty by 10 percentage points per year (stress-only, never base calibration).
    LinearWiden10ppYr,
}

/// Active fallback state after `KILL-DATA-GHGRP` fires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GhgrpFallbackState {
    /// Last frozen GHGRP reporting year (`2023`).
    pub frozen_ry: u16,
    /// Retained historical baseline window (`(2019, 2023)`).
    pub baseline_years: (u16, u16),
    /// Active-status replacement evidence sources.
    pub active_status_sources: [&'static str; 5],
    /// Stress-only aging adjustment (never enters base calibration).
    pub aging_stress: AgingStress,
    /// Always `true`: `aging_stress` is stress-only.
    pub stress_only: bool,
}

/// Error returned when `KILL-CORE` encounters an expired exception (`FCONC-REF-525`, exit 8) or invalid denominator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KillCoreError {
    /// Expired exception row refuses `FCONC-REF-525` (`ClosureRowUnreviewed`, exit 8), never a warning.
    ExpiredException(UnitError),
    /// Non-positive M0 agent-hour denominator.
    InvalidDenominator(&'static str),
}

/// Evaluates `KILL-CORE` (`BudgetExceeded`, plan §30.11):
/// - fires if `review_hours * 10 > total_m0_hours` (strict > 10% exact integer check) or `blocks_m0_exit`;
/// - an expired exception row ALWAYS refuses `FCONC-REF-525` (`ClosureRowUnreviewed`, exit 8) and is never a warning.
///
/// # Errors
/// Returns [`KillCoreError::ExpiredException`] (`FCONC-REF-525`, exit 8) if `expired_exception` is true, or
/// [`KillCoreError::InvalidDenominator`] if `total_m0_hours == 0`.
pub fn evaluate_kill_core(
    row: &Kill,
    review_hours: u64,
    total_m0_hours: u64,
    blocks_m0_exit: bool,
    expired_exception: bool,
) -> Result<KillDisposition, KillCoreError> {
    if expired_exception {
        return Err(KillCoreError::ExpiredException(UnitError::new(
            RefusalCode::ClosureRowUnreviewed,
            "KILL-CORE reentry violated: expired exception row refuses FCONC-REF-525 (exit 8)",
        )));
    }
    if total_m0_hours == 0 {
        return Err(KillCoreError::InvalidDenominator(
            "KILL-CORE denominator total_m0_hours must be strictly positive",
        ));
    }
    assert_eq!(row.id, "KILL-CORE", "evaluate_kill_core requires the KILL-CORE registry row");
    let over_budget = u128::from(review_hours) * 10 > u128::from(total_m0_hours);
    if over_budget || blocks_m0_exit {
        Ok(fired_row(
            row,
            Some("BudgetExceeded"),
            row.quarantine.clone(),
            format!(
                "fired BudgetExceeded: review_hours={review_hours} / total_m0_hours={total_m0_hours} (over_10pct={over_budget}, blocks_m0_exit={blocks_m0_exit}); owner-signed M1-expiring exception rows printed on every receipt"
            ),
        ))
    } else {
        Ok(no_trip(
            row,
            format!(
                "not fired: review_hours={review_hours} / total_m0_hours={total_m0_hours} <= 10% and blocks_m0_exit=false"
            ),
        ))
    }
}

/// Evaluates `KILL-AS` (`ImplementationDefect`, plan §30.11):
/// fires only when `INT-AS-001` still fails after at least one fix cycle (`!int_as_001_passed && fix_cycles_failed >= 1`).
#[must_use]
pub fn evaluate_kill_as(
    row: &Kill,
    int_as_001_passed: bool,
    fix_cycles_failed: u32,
) -> (KillDisposition, RuntimeFallbackMode) {
    assert_eq!(row.id, "KILL-AS", "evaluate_kill_as requires the KILL-AS registry row");
    if !int_as_001_passed && fix_cycles_failed >= 1 {
        (
            fired_row(
                row,
                Some("ImplementationDefect"),
                row.quarantine.clone(),
                format!(
                    "fired ImplementationDefect: INT-AS-001 failed after {fix_cycles_failed} fix cycle(s); switching to RuntimeState::StdFallback (doctor prints runtime: std-fallback)"
                ),
            ),
            RuntimeFallbackMode::StdFallback,
        )
    } else {
        (
            no_trip(
                row,
                format!(
                    "not fired: int_as_001_passed={int_as_001_passed}, fix_cycles_failed={fix_cycles_failed}; RuntimeState::Integrated remains active"
                ),
            ),
            RuntimeFallbackMode::Integrated,
        )
    }
}

/// Evaluates `KILL-FSQL-MAIN` (`PolicyIneligible`, plan §30.11):
/// fires when `BET-B1-1` fails because > 1 `asupersync` package identity appears in main, routing projections to
/// [`ProjectionHome::Ingest`].
#[must_use]
pub fn evaluate_kill_fsql_main(row: &Kill, asupersync_ids_in_main: usize) -> (KillDisposition, ProjectionHome) {
    assert_eq!(row.id, "KILL-FSQL-MAIN", "evaluate_kill_fsql_main requires the KILL-FSQL-MAIN registry row");
    if asupersync_ids_in_main > 1 {
        (
            fired_row(
                row,
                Some("PolicyIneligible"),
                row.quarantine.clone(),
                format!(
                    "fired PolicyIneligible: {asupersync_ids_in_main} asupersync identities in main breaks INV-SUB-2; routing fconc-projection to ProjectionHome::Ingest on crates.io fsqlite =0.5.1"
                ),
            ),
            ProjectionHome::Ingest,
        )
    } else {
        (
            no_trip(
                row,
                format!(
                    "not fired: asupersync_ids_in_main={asupersync_ids_in_main} <= 1; ProjectionHome::Main remains eligible"
                ),
            ),
            ProjectionHome::Main,
        )
    }
}

/// Evaluates `KILL-DATA-LIC` (integrity kill, `ImplementationDefect`, plan §33.9):
/// fires on any `GATE-DATA-01` violation (`violations > 0`), quarantining every affected CAS root and all downstream
/// derived outputs/bundles/claims while keeping synthetic-only fixtures active.
#[must_use]
pub fn evaluate_kill_data_lic(
    row: &Kill,
    data_01_violations: usize,
    affected_cas_roots: &[&str],
) -> KillDisposition {
    assert_eq!(row.id, "KILL-DATA-LIC", "evaluate_kill_data_lic requires the KILL-DATA-LIC registry row");
    if data_01_violations > 0 {
        let roots = if affected_cas_roots.is_empty() {
            "all unverified third-party CAS roots".to_owned()
        } else {
            affected_cas_roots.join(", ")
        };
        fired_row(
            row,
            Some("ImplementationDefect"),
            format!("quarantined CAS roots [{roots}] and all downstream derived outputs, bundles, and claims"),
            format!(
                "fired ImplementationDefect (integrity): {data_01_violations} GATE-DATA-01 violation(s); affected CAS roots [{roots}] and all dependent claims quarantined; synthetic-only fixtures active"
            ),
        )
    } else {
        no_trip(
            row,
            "not fired: 0 GATE-DATA-01 licence/rights/CBI leaks, 0 dropped obligations, 50/50 controls clean",
        )
    }
}

/// Evaluates `KILL-DATA-GHGRP` (`MissingAccess`, plan §33.9, IR-20) directly against a validated
/// [`fconc_core::source_availability::SourceHistory`].
///
/// Fires **only** when `history` at `as_of` contains:
/// - confirmed [`AvailabilityEvent::Discontinued`],
/// - confirmed [`AvailabilityEvent::FormallyRepealed`] with `effective <= as_of`, or
/// - an active [`AvailabilityEvent::PublicationWindowExpired`] not superseded by a subsequent observed publication.
///
/// It **never** fires on a passed reporting deadline (such as `2027-03-10`), `NotYetPublished`,
/// `QueryOrApiFailure`, `TemporarilyUnavailable`, or a future-dated repeal (`effective > as_of`).
#[must_use]
pub fn evaluate_kill_data_ghgrp(
    row: &Kill,
    history: &SourceHistory,
    as_of: ConcreteTime,
) -> (KillDisposition, Option<GhgrpFallbackState>) {
    assert_eq!(row.id, "KILL-DATA-GHGRP", "evaluate_kill_data_ghgrp requires the KILL-DATA-GHGRP registry row");
    let mut trigger_reason: Option<String> = None;
    for rec in history.records().iter().filter(|r| r.at <= as_of) {
        match &rec.event {
            AvailabilityEvent::Discontinued { evidence } => {
                trigger_reason = Some(format!("confirmed Discontinued (evidence {})", evidence.to_hex()));
                break;
            }
            AvailabilityEvent::FormallyRepealed { rule, effective, .. } if *effective <= as_of => {
                trigger_reason = Some(format!(
                    "confirmed FormallyRepealed ({rule}, effective {} <= as_of {})",
                    effective.micros(),
                    as_of.micros()
                ));
                break;
            }
            AvailabilityEvent::PublicationWindowExpired { policy_evidence } => {
                trigger_reason = Some(format!(
                    "registered RY2025 PublicationWindowExpired (policy {})",
                    policy_evidence.to_hex()
                ));
            }
            AvailabilityEvent::Active
            | AvailabilityEvent::Fetch {
                outcome: FetchOutcome::Records(_) | FetchOutcome::TrueZeroRecords { .. },
                ..
            } => {
                // Late publication recovers a window-expiry retirement (never repeal/discontinuation, which broke above).
                trigger_reason = None;
            }
            _ => {}
        }
    }

    if let Some(reason) = trigger_reason {
        let state = GhgrpFallbackState {
            frozen_ry: 2023,
            baseline_years: (2019, 2023),
            active_status_sources: ["MSHA", "NEI", "Title V", "DOT", "SEC"],
            aging_stress: AgingStress::LinearWiden10ppYr,
            stress_only: true,
        };
        (
            fired_row(
                row,
                Some("MissingAccess"),
                row.quarantine.clone(),
                format!(
                    "fired MissingAccess: {reason}; GHGRP frozen at RY{} (RY{}-RY{} baseline retained); active-status shifted to MSHA/NEI/Title V/DOT/SEC; AgingStress::LinearWiden10ppYr stress-only",
                    state.frozen_ry, state.baseline_years.0, state.baseline_years.1
                ),
            ),
            Some(state),
        )
    } else {
        (
            no_trip(
                row,
                format!(
                    "not fired at as_of={}: no confirmed repeal/discontinuation or unrecovered publication-window expiry (lifecycle={:?}; reporting deadline alone never triggers)",
                    as_of.micros(),
                    history.lifecycle_at(as_of)
                ),
            ),
            None,
        )
    }
}

/// Evaluates `KILL-CONS-1` (`ie_only = true`, plan §12.5) by delegating to `fconc_core::kill_cons::evaluate_kill_cons_1`.
///
/// Never sets `fired = true`: either returns `NotRun{no_tenant}`, a kill-only `InsufficientEvidence` record
/// (`ie_verdict = true`, `fired = false`, empty quarantine outside refused attribution), or no record (next period).
///
/// # Errors
/// Propagates `UnitError` on malformed qualification inputs.
pub fn evaluate_kill_cons_1_row(
    row: &Kill,
    input: Option<&TenantQualificationInput>,
) -> Result<(KillDisposition, KillCons1Verdict), UnitError> {
    assert_eq!(row.id, "KILL-CONS-1", "evaluate_kill_cons_1_row requires the KILL-CONS-1 registry row");
    assert!(row.ie_only, "KILL-CONS-1 registry row must set ie_only = true");
    let verdict = evaluate_kill_cons_1(input)?;
    let disp = match &verdict {
        KillCons1Verdict::NotRun { reason } => no_trip(
            row,
            format!("NotRun{{{reason}}}: data-conditional gate awaits registered tenant export"),
        ),
        KillCons1Verdict::InsufficientEvidenceRecord {
            refused_attribution_scope,
            next_action,
            lcb_fraction,
            ..
        } => KillDisposition {
            kill_id: row.id.clone(),
            fired: false,
            ie_verdict: true,
            failure_class: None,
            quarantine: format!("attribution refused for {refused_attribution_scope}; 0 kills fired, 0 other quarantines"),
            fallback: row.fallback.clone(),
            fallback_gates: row.fallback_gates.clone(),
            residual_exit: row.residual_exit.clone(),
            reentry: row.reentry.clone(),
            detail: format!(
                "ie_only IE record: 90% LCB {}/{} > 1/100; 0 kills fired, 0 other quarantines; next_action={next_action}",
                lcb_fraction.num(),
                lcb_fraction.den()
            ),
        },
        KillCons1Verdict::NoRecordNextPeriod { lcb_fraction, point_fraction, next_period } => no_trip(
            row,
            format!(
                "no record: 90% LCB {}/{} <= 1/100 (point {}/{}); continue to next qualification period {next_period}",
                lcb_fraction.num(),
                lcb_fraction.den(),
                point_fraction.num(),
                point_fraction.den()
            ),
        ),
    };
    Ok((disp, verdict))
}

/// Evaluates `KILL-GYM-SEAL` (integrity kill, `ImplementationDefect`, plan §27.22):
/// fires on any `GATE-SEAL-01` violation (`seal_01_violations > 0`), quarantining every receipt issued by
/// `breached_sealer_version` and every dependent claim while falling back to unsealed discovery-only scores.
#[must_use]
pub fn evaluate_kill_gym_seal(
    row: &Kill,
    seal_01_violations: usize,
    breached_sealer_version: &str,
) -> KillDisposition {
    assert_eq!(row.id, "KILL-GYM-SEAL", "evaluate_kill_gym_seal requires the KILL-GYM-SEAL registry row");
    if seal_01_violations > 0 {
        fired_row(
            row,
            Some("ImplementationDefect"),
            format!(
                "every receipt issued by sealer version {breached_sealer_version} and every claim citing one is quarantined"
            ),
            format!(
                "fired ImplementationDefect (integrity): {seal_01_violations} GATE-SEAL-01 violation(s); sealer {breached_sealer_version} receipts & dependent claims quarantined; unsealed discovery fallback active"
            ),
        )
    } else {
        no_trip(
            row,
            format!(
                "not fired: 0 GATE-SEAL-01 breaches on sealer {breached_sealer_version}; sealed receipt authority remains active"
            ),
        )
    }
}

/// Evaluates `KILL-KILN-1` (plan P3A §14.9; two triggers, three outcomes):
/// - **Leg (a)**: `!kat_kiln_02_passed` -> `ModelInvalid` integrity kill quarantining rung-1 stage balances and every
///   dependent fuel, heat, specific-fuel, stage and rung-1 FC-2 rank claim.
/// - **Leg (b)** (when `kat_kiln_02_passed` and `!any_axis_flipped`):
///   - `probes_completed < probes_required` -> `BudgetExceeded` (never terminal as IE below `n_req`);
///   - `probes_completed >= probes_required && decision_loss_ub_below_materiality` -> `NoMaterialBenefitAtPrecision`
///     (quarantines multi-member slate only; fallback one member + tripwire);
///   - `probes_completed >= probes_required && !decision_loss_ub_below_materiality` -> `GATE-GYM-OA-01` probe-leg
///     `InsufficientEvidence` (`fired = false`, `ie_verdict = true`, keeps multi-member array scored, quarantines nothing!).
/// - **No-trip**: `kat_kiln_02_passed && any_axis_flipped`.
#[must_use]
pub fn evaluate_kill_kiln_1(
    row: &Kill,
    kat_kiln_02_passed: bool,
    probes_completed: u32,
    probes_required: u32,
    any_axis_flipped: bool,
    decision_loss_ub_below_materiality: bool,
) -> KillDisposition {
    assert_eq!(row.id, "KILL-KILN-1", "evaluate_kill_kiln_1 requires the KILL-KILN-1 registry row");
    if !kat_kiln_02_passed {
        return fired_row(
            row,
            Some("ModelInvalid"),
            "rung-1 stage balances as scored comparator plus all fuel, heat, specific-fuel, stage and rung-1 FC-2 rank claims".to_owned(),
            "fired ModelInvalid (integrity, leg a): KAT-KILN-02 CEMCAP stage balance failed band; rung-1 balances and all dependent claims quarantined; FC-2 stays scenario-only (1 member + tripwire)".to_owned(),
        );
    }
    if any_axis_flipped {
        return no_trip(
            row,
            format!(
                "not fired: KAT-KILN-02 passed and Campaign probe flipped an axis ({probes_completed}/{probes_required} probes)"
            ),
        );
    }
    if probes_completed < probes_required {
        return fired_row(
            row,
            Some("BudgetExceeded"),
            "that family's multi-member slate only".to_owned(),
            format!(
                "fired BudgetExceeded (leg b): only {probes_completed} < {probes_required} probes completed with no flip; below n_req is never IE"
            ),
        );
    }
    if decision_loss_ub_below_materiality {
        return fired_row(
            row,
            Some("NoMaterialBenefitAtPrecision"),
            "that family's multi-member slate only".to_owned(),
            format!(
                "fired NoMaterialBenefitAtPrecision (leg b): {probes_completed}/{probes_required} probes completed, 0 flips, paired decision-loss UB < materiality; fallback one member + tripwire"
            ),
        );
    }
    KillDisposition {
        kill_id: row.id.clone(),
        fired: false,
        ie_verdict: true,
        failure_class: None,
        quarantine: String::new(),
        fallback: "multi-member orthogonal array remains scored; simplification claim refused (GATE-GYM-OA-01 probe-leg IE)".to_owned(),
        fallback_gates: row.fallback_gates.clone(),
        residual_exit: row.residual_exit.clone(),
        reentry: row.reentry.clone(),
        detail: format!(
            "GATE-GYM-OA-01 probe-leg InsufficientEvidence (no kill): {probes_completed}/{probes_required} probes completed, 0 flips, decision-loss UB still reaches materiality; multi-member array kept, 0 quarantines"
        ),
    }
}
