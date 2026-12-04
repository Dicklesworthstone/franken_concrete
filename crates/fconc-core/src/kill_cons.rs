//! `KILL-CONS-1` / `FX-KILL-CONS-01` (plan P2 §12.5; IR-21, IR-27 F24, IR-28 G01/G08):
//! exact rational evaluation of CI-10 leakage-reconciler noise qualification.
//!
//! Zero floating-point operations: every ratio and threshold comparison uses exact [`Rational`].
//! `KILL-CONS-1` is a kill-only `InsufficientEvidence` record (`ie_only = true`): it NEVER fires
//! a kill, NEVER quarantines another capability, and refuses (`FCONC-REF-409`, exit 3) any attempt
//! to label an inconclusive / IE outcome as "no value" without an equivalence bound.

use crate::refusal::RefusalCode;
use crate::units::{Rational, Result, UnitError};

/// Registered noise threshold: 1% (`1/100`) of monthly cement usage (§12.5).
#[must_use]
pub fn noise_threshold() -> Rational {
    Rational::new(1, 100).expect("1/100 is valid")
}

/// Registered qualification input for one `(tenant, plant, period)` CI-10 reconciler window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TenantQualificationInput {
    /// Tenant identifier (non-empty).
    pub tenant: String,
    /// Plant identifier (non-empty).
    pub plant: String,
    /// Registered qualification period label (for example `"2026-Q3"`).
    pub period: String,
    /// Next qualification period to name when the 90% LCB does not exceed 1%.
    pub next_period: String,
    /// Monthly cement usage in positive exact units (numerator > 0).
    pub monthly_cement_usage: Rational,
    /// Point estimate of CI-10 residual noise in the same units (>= 0).
    pub noise_point_estimate: Rational,
    /// One-sided 90% lower confidence bound of CI-10 residual noise in the same units (>= 0, <= point estimate).
    pub noise_lcb_90: Rational,
    /// Concrete separating measurement to name in `next_actions` when attribution stays refused.
    pub separating_measurement: String,
}

/// Terminal outcome of `FX-KILL-CONS-01` (`KILL-CONS-1`, `ie_only = true`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KillCons1Verdict {
    /// Data-conditional gate outcome when no tenant export is supplied (`IR-27 F24`, `IR-28 G08`).
    NotRun {
        /// Always `"no_tenant"` when no tenant qualification export exists.
        reason: &'static str,
    },
    /// Kill-only `InsufficientEvidence` record: 90% LCB > 1% of monthly cement usage.
    /// Fires 0 kills, quarantines 0 other capabilities, keeps attribution refused for `(tenant, plant, period)`,
    /// and ships the money chain plus raw unattributed residual claims with `next_actions`.
    InsufficientEvidenceRecord {
        /// Always `true`: this is a kill-only IE record, never a fired kill.
        ie_only: bool,
        /// Number of kills fired (always `0`).
        kills_fired: u32,
        /// Number of unrelated capabilities quarantined (always `0`).
        other_quarantines: u32,
        /// Exact `noise_lcb_90 / monthly_cement_usage` fraction.
        lcb_fraction: Rational,
        /// Exact `noise_point_estimate / monthly_cement_usage` fraction.
        point_fraction: Rational,
        /// Attribution scope that remains refused.
        refused_attribution_scope: String,
        /// Shippable fallback capabilities that remain active.
        shipped_fallback: &'static str,
        /// Separating measurement surfaced in `next_actions`.
        next_action: String,
    },
    /// 90% LCB <= 1% of monthly cement usage (including point estimate > 1% whose 90% LCB <= 1%):
    /// records nothing and names the next qualification period.
    NoRecordNextPeriod {
        /// Exact `noise_lcb_90 / monthly_cement_usage` fraction.
        lcb_fraction: Rational,
        /// Exact `noise_point_estimate / monthly_cement_usage` fraction.
        point_fraction: Rational,
        /// Next qualification period to evaluate.
        next_period: String,
    },
}

fn valid_label(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && !s.chars().any(char::is_control)
}

/// Evaluates `KILL-CONS-1` (`FX-KILL-CONS-01`) over an optional tenant qualification window.
///
/// - `None` -> [`KillCons1Verdict::NotRun`] with `reason: "no_tenant"`.
/// - `Some(input)` with `noise_lcb_90 / monthly_cement_usage > 1/100` -> [`KillCons1Verdict::InsufficientEvidenceRecord`]
///   (`kills_fired = 0`, `other_quarantines = 0`, attribution refused, money chain + raw residual fallback).
/// - `Some(input)` with `noise_lcb_90 / monthly_cement_usage <= 1/100` -> [`KillCons1Verdict::NoRecordNextPeriod`].
///
/// # Errors
/// Returns `FCONC-REF-172` (`QuantityOverflow`) or `FCONC-REF-171` (`SupportMismatch`) if inputs are invalid
/// (blank/untrimmed/control labels, non-positive usage, negative noise, or `noise_lcb_90 > noise_point_estimate`).
pub fn evaluate_kill_cons_1(input: Option<&TenantQualificationInput>) -> Result<KillCons1Verdict> {
    let Some(inp) = input else {
        return Ok(KillCons1Verdict::NotRun { reason: "no_tenant" });
    };
    if !valid_label(&inp.tenant)
        || !valid_label(&inp.plant)
        || !valid_label(&inp.period)
        || !valid_label(&inp.next_period)
        || !valid_label(&inp.separating_measurement)
    {
        return Err(UnitError::new(
            RefusalCode::SupportMismatch,
            "tenant, plant, period, next_period, and separating_measurement must be non-empty, trimmed, and control-free",
        ));
    }
    if inp.monthly_cement_usage <= Rational::ZERO {
        return Err(UnitError::new(
            RefusalCode::SupportMismatch,
            "monthly cement usage must be strictly positive",
        ));
    }
    if inp.noise_lcb_90 < Rational::ZERO || inp.noise_point_estimate < Rational::ZERO {
        return Err(UnitError::new(
            RefusalCode::SupportMismatch,
            "CI-10 noise estimates must be non-negative",
        ));
    }
    if inp.noise_lcb_90 > inp.noise_point_estimate {
        return Err(UnitError::new(
            RefusalCode::SupportMismatch,
            "90% lower confidence bound cannot exceed the point estimate",
        ));
    }

    let lcb_fraction = inp.noise_lcb_90.checked_div(inp.monthly_cement_usage)?;
    let point_fraction = inp.noise_point_estimate.checked_div(inp.monthly_cement_usage)?;
    if lcb_fraction > noise_threshold() {
        Ok(KillCons1Verdict::InsufficientEvidenceRecord {
            ie_only: true,
            kills_fired: 0,
            other_quarantines: 0,
            lcb_fraction,
            point_fraction,
            refused_attribution_scope: format!("tenant={}, plant={}, period={}", inp.tenant, inp.plant, inp.period),
            shipped_fallback: "money chain plus raw unattributed residual claims; GATE-CONS-01 and INV-CONS-1 stay binding",
            next_action: format!(
                "add separating measurement ({}) before re-qualifying attribution in {}",
                inp.separating_measurement, inp.next_period
            ),
        })
    } else {
        Ok(KillCons1Verdict::NoRecordNextPeriod {
            lcb_fraction,
            point_fraction,
            next_period: inp.next_period.clone(),
        })
    }
}

/// Conclusion a downstream receipt attempts to write about the leakage reconciler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReconcilerReceiptClaim {
    /// Attribution remains refused pending separating measurement (legal under IE / inconclusive).
    AttributionRefusedPendingEvidence,
    /// Money chain and raw unattributed residuals ship without attributing cause (legal under IE / inconclusive).
    RawResidualAndMoneyChainOnly,
    /// Asserts the reconciler has "no value" / "no benefit" (refused with `FCONC-REF-409` on IE / inconclusive!).
    NoValueWithoutEquivalenceBound,
}

/// Checks whether a receipt claim is permitted given a [`KillCons1Verdict`].
///
/// Asserting [`ReconcilerReceiptClaim::NoValueWithoutEquivalenceBound`] on an inconclusive,
/// `NotRun`, or `InsufficientEvidenceRecord` outcome refuses **`FCONC-REF-409` (`NoValueFromInconclusive`, exit 3)**
/// (plan §11.6, §12.5, GPR EM-28).
///
/// # Errors
/// Returns `UnitError` carrying [`RefusalCode::NoValueFromInconclusive`] (`FCONC-REF-409`, exit 3).
pub fn assert_reconciler_conclusion(verdict: &KillCons1Verdict, claim: ReconcilerReceiptClaim) -> Result<()> {
    if matches!(claim, ReconcilerReceiptClaim::NoValueWithoutEquivalenceBound) {
        let why = match verdict {
            KillCons1Verdict::NotRun { reason } => {
                format!("cannot assert 'no value' from NotRun{{{reason}}} without a registered equivalence bound")
            }
            KillCons1Verdict::InsufficientEvidenceRecord { refused_attribution_scope, .. } => format!(
                "cannot assert 'no value' from KILL-CONS-1 InsufficientEvidenceRecord ({refused_attribution_scope}); report the IR-21 FailureClass or IE verdict"
            ),
            KillCons1Verdict::NoRecordNextPeriod { next_period, .. } => format!(
                "cannot assert 'no value' from an inconclusive qualification window (next period {next_period}) without an equivalence bound"
            ),
        };
        return Err(UnitError::new(RefusalCode::NoValueFromInconclusive, why));
    }
    Ok(())
}
