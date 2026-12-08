//! Exact audits of supplied Sim load limits (P3B §19.7, ADR-RMX-13/14).
//!
//! Measurements, uncertainty envelopes, rule editions and the required-constraint manifest are caller supplied.
//! This module does not authenticate them, discover route law, establish that the manifest is legally complete,
//! or authorize a vehicle's release. It never accepts latent mass, nominal payload density or enforcement slack.
//! All mass quantities are pounds, spacing is feet, and drum quantities are cubic yards.

use std::collections::{BTreeMap, BTreeSet};

use crate::refusal::RefusalCode;
use crate::units::exact::{ExactError, Rational};

/// Maximum number of supplied constraints or required constraint names.
pub const MAX_CONSTRAINTS: usize = 512;
/// Maximum number of batch-scale observations in one supplied load.
pub const MAX_BATCHES: usize = 1024;

/// An authorized observation and its conservative absolute uncertainty, in the containing field's units.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    /// Recorded value, never sealed physical truth.
    pub value: Rational,
    /// Nonnegative absolute uncertainty; component uncertainties add without assuming independence.
    pub uncertainty: Rational,
    /// Certificate, scale observation or other supplied evidence reference; absent evidence is indeterminate.
    pub evidence: Option<String>,
}

/// Components of recorded gross, including tare exactly once. Missing components are not inferred as zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrossObservation {
    /// Last certified tare, excluding the separately recorded components below.
    pub tare: Option<Observation>,
    /// Batch-scale mass entries; an explicitly empty list declares no batched mass.
    pub batches: Vec<Observation>,
    /// Retained material not already in the certified tare.
    pub retained: Option<Observation>,
    /// Fuel and water not already in the certified tare or batch entries.
    pub fuel_water: Option<Observation>,
}

/// Supplied rule provenance. A citation is a reference, not authenticated legal authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RulePin {
    /// Stable rule identifier.
    pub id: String,
    /// Pinned edition.
    pub edition: String,
    /// Source reference.
    pub source: String,
    /// Explicit source precedence, highest precedence first.
    pub precedence: Vec<String>,
}

/// Supplied vehicle, route and decision context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditContext {
    /// Vehicle identifier used to check scoped permits.
    pub vehicle: String,
    /// Complete route segment list declared by this input.
    pub route_segments: Vec<String>,
    /// Supplied decision time in UTC microseconds.
    pub at_micros: i64,
    /// Declared vehicle axle count; unknown configuration fails closed.
    pub axle_count: Option<u8>,
    /// Supplied route-law edition and precedence; unknown route law fails closed.
    pub route_rule: Option<RulePin>,
}

/// Which physical quantity a constraint bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckScope {
    /// The composed gross observation.
    Gross,
    /// An independently measured consecutive axle group; indices are one-based and inclusive.
    AxleGroup {
        /// First axle.
        first: u8,
        /// Last axle.
        last: u8,
    },
    /// Independently observed drum volume in cubic yards.
    DrumVolume,
}

/// Role of a supplied bound, retained in the audit instead of replacing it with one outer-bridge limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckKind {
    /// Pinned bridge-formula constraint.
    Bridge,
    /// Steer, single, tandem or other axle-group bound.
    Axle,
    /// Gross statutory bound.
    Gross,
    /// Vehicle gross weight rating.
    Gvwr,
    /// Route or bridge posting.
    Posting,
    /// Additional bound conditional on a supplied, valid permit.
    Permit,
    /// Drum volume capacity.
    Drum,
}

/// Explicit convention for exact half-increment ties on nonnegative quantities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TieRule {
    /// Choose the lower multiple.
    HalfDown,
    /// Choose the upper multiple.
    HalfUp,
    /// Choose the even multiple.
    HalfEven,
}

/// How the measured spacing envelope maps to the bridge formula's spacing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpacingConvention {
    /// Preserve both exact endpoints of the measured interval.
    MeasuredInterval,
    /// Round each endpoint down to whole feet, retaining the resulting interval.
    WholeFeetFloor,
    /// Round each endpoint to nearest whole feet with an explicit tie rule.
    WholeFeetNearest(TieRule),
}

/// Bridge rounding is always nearest 500 lb; the tie rule and table edition must also be pinned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BridgeRounding {
    /// Tie convention from the supplied rule.
    pub tie: TieRule,
    /// Supplied table edition governing the calculation.
    pub table_edition: String,
}

/// Measured bridge spacing and its pinned arithmetic policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BridgeRule {
    /// Distance between the first and last axles in this check, in feet.
    pub spacing_ft: Observation,
    /// No default rounding policy is inferred.
    pub rounding: Option<BridgeRounding>,
    /// No default spacing convention is inferred.
    pub spacing_convention: Option<SpacingConvention>,
}

/// A fixed supplied cap or a bridge-formula cap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Limit {
    /// Pounds for mass checks, cubic yards for a drum check.
    Fixed(Rational),
    /// 500 * (L*N/(N-1) + 12*N + 36) lb, followed by the pinned 500-lb rounding.
    Bridge(BridgeRule),
}

/// Supplied permit scope. Validity is half open and every declared route segment must be covered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitScope {
    /// Permit evidence reference.
    pub evidence: Option<String>,
    /// Authorized vehicle identifier.
    pub vehicle: String,
    /// Authorized route segments.
    pub route_segments: Vec<String>,
    /// Inclusive effective time, UTC microseconds.
    pub valid_from_micros: i64,
    /// Exclusive expiration, UTC microseconds.
    pub valid_until_micros: i64,
}

/// One named supplied constraint. All constraints are checked, including those outside the required manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constraint {
    /// Unique identifier, also used by the required-constraint manifest.
    pub id: String,
    /// Bound's role in the supplied rule set.
    pub kind: CheckKind,
    /// Physical quantity being bounded.
    pub scope: CheckScope,
    /// Required source, edition and precedence pins.
    pub rule: Option<RulePin>,
    /// Missing limits are indeterminate and never supply extra capacity.
    pub limit: Option<Limit>,
    /// Required for axle groups and drum volume. Gross checks must use the composed gross instead.
    pub observation: Option<Observation>,
    /// Required only for permit constraints; absent or unevidenced permits cannot increase capacity.
    pub permit: Option<PermitScope>,
}

/// Complete caller-supplied audit input; completeness is relative to this manifest, not to discovered law.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditInput {
    /// Supplied decision context.
    pub context: AuditContext,
    /// Measured and recorded gross components.
    pub gross: GrossObservation,
    /// Nonempty list of constraint identifiers the caller declares necessary.
    pub required_constraints: Vec<String>,
    /// Supplied constraints; missing required names fail closed.
    pub constraints: Vec<Constraint>,
}

/// Closed conservative interval, in the containing field's units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    /// Lower endpoint.
    pub lower: Rational,
    /// Upper endpoint.
    pub upper: Rational,
}

/// Three-valued result for the supplied observations and limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Every possible observed value is within every possible supplied limit.
    Compliant,
    /// A supplied bound is exceeded even at the most favorable uncertainty endpoints.
    NonCompliant,
    /// Required evidence or policy is absent, or uncertainty prevents a definite classification.
    Indeterminate,
}

/// Pinned policy used by a rounding receipt; this is separate from measurement uncertainty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyRounding {
    /// Round down to a lattice multiple.
    Floor,
    /// Round to nearest lattice multiple with the supplied tie convention.
    Nearest(TieRule),
}

/// An exact policy-rounding receipt, including the rule reference that caused it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundingReceipt {
    /// Unrounded input.
    pub input: Rational,
    /// Lattice spacing in the same units.
    pub increment: Rational,
    /// Explicit policy.
    pub policy: PolicyRounding,
    /// Rounded output, retained as an exact rational in the same units.
    pub output: Rational,
    /// Output minus input, exactly.
    pub residual: Rational,
    /// Supplied constraint and rule reference.
    pub cause: String,
}

/// Labelled raw bridge evaluations and the policy receipts that produce the binding interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BridgeEvaluation {
    /// Axles in this particular check.
    pub axle_count: u8,
    /// Original measured spacing envelope.
    pub measured_spacing_ft: Interval,
    /// Envelope after the supplied spacing convention.
    pub applied_spacing_ft: Interval,
    /// Raw formula evaluations; these are not the limits used for admission.
    pub raw_lb: Interval,
    /// Nearest-500-lb limit envelope.
    pub rounded_lb: Interval,
    /// Table edition retained in the trace.
    pub table_edition: String,
    /// Spacing rounding receipts; empty for exact measured intervals.
    pub spacing_rounding: Vec<RoundingReceipt>,
    /// Lower and upper bridge-weight rounding receipts.
    pub weight_rounding: Vec<RoundingReceipt>,
}

/// A stable, explainable finding; no missing fact is filled from a host environment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Stable machine-readable reason.
    pub code: &'static str,
    /// Affected constraint, or None for an input-wide issue.
    pub constraint: Option<String>,
    /// Human-readable explanation.
    pub detail: String,
}

/// One complete constraint result, retained even when another constraint already refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstraintResult {
    /// Constraint identifier.
    pub id: String,
    /// Supplied bound kind.
    pub kind: CheckKind,
    /// Compared physical quantity.
    pub scope: CheckScope,
    /// Three-valued classification.
    pub verdict: Verdict,
    /// 103 for exceeded or indeterminate bounds; 104 for known invalid permit scope.
    pub refusal: Option<RefusalCode>,
    /// Compared observation envelope, if available.
    pub observed: Option<Interval>,
    /// Binding supplied limit envelope, if available.
    pub limit: Option<Interval>,
    /// Full bridge arithmetic trace, where applicable.
    pub bridge: Option<BridgeEvaluation>,
    /// Missing evidence, policy, overlap, or known violation findings.
    pub findings: Vec<Finding>,
}

/// Completed audit of the supplied constraint set. Admissibility is only a Sim arithmetic result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditReport {
    /// Overall classification. A known violation takes precedence over indeterminate checks.
    pub verdict: Verdict,
    /// True only when every supplied check and required input is compliant.
    pub admissible: bool,
    /// An explicit admission refusal, without discarding the detailed audit.
    pub refusal: Option<RefusalCode>,
    /// Composed measured gross interval, if all components have evidence.
    pub gross_lb: Option<Interval>,
    /// Every supplied constraint result in input order.
    pub constraints: Vec<ConstraintResult>,
    /// Missing declared requirements, context, or contradictory physical observations.
    pub findings: Vec<Finding>,
}

/// Invalid shape, impossible physical input or arithmetic that exceeds the exact size budget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadLimitError {
    /// Invalid caller-supplied data; the static detail names the invalid field or relationship.
    InvalidInput(&'static str),
    /// Exact arithmetic cannot represent the reduced result.
    Overflow,
}

impl LoadLimitError {
    /// The fail-closed refusal used by an adapter.
    #[must_use]
    pub const fn refusal_code(&self) -> RefusalCode {
        match self {
            Self::InvalidInput(_) => RefusalCode::LegalLoadExceeded,
            Self::Overflow => RefusalCode::QuantityOverflow,
        }
    }
}

impl std::fmt::Display for LoadLimitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(detail) => write!(f, "invalid supplied load-limit input: {detail}"),
            Self::Overflow => f.write_str("load-limit exact arithmetic exceeds the i128 size budget"),
        }
    }
}

impl std::error::Error for LoadLimitError {}

impl From<ExactError> for LoadLimitError {
    fn from(_: ExactError) -> Self {
        Self::Overflow
    }
}

impl AuditReport {
    /// Refuse a Sim decision unless the complete supplied-input audit is compliant.
    /// This does not authorize production operation or authenticate the supplied manifest and rules.
    pub fn admit_sim(&self) -> Result<(), RefusalCode> {
        if self.admissible && self.verdict == Verdict::Compliant && self.refusal.is_none() {
            Ok(())
        } else {
            Err(self.refusal.unwrap_or(RefusalCode::LegalLoadExceeded))
        }
    }
}

fn q(value: i128) -> Rational {
    Rational::from_integer(value)
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn pinned(rule: Option<&RulePin>) -> bool {
    rule.is_some_and(|r| {
        nonempty(&r.id)
            && nonempty(&r.edition)
            && nonempty(&r.source)
            && !r.precedence.is_empty()
            && r.precedence.iter().all(|v| nonempty(v))
    })
}

fn finding(code: &'static str, constraint: Option<&str>, detail: impl Into<String>) -> Finding {
    Finding { code, constraint: constraint.map(str::to_owned), detail: detail.into() }
}

fn observed_interval(observation: &Observation) -> Result<Interval, LoadLimitError> {
    if observation.value < q(0) || observation.uncertainty < q(0) {
        return Err(LoadLimitError::InvalidInput("observations and uncertainty must be nonnegative"));
    }
    Ok(Interval {
        lower: observation.value.checked_sub(observation.uncertainty)?,
        upper: observation.value.checked_add(observation.uncertainty)?,
    })
}

fn evidenced_interval(
    observation: Option<&Observation>,
    constraint: Option<&str>,
    label: &str,
    findings: &mut Vec<Finding>,
) -> Result<Option<Interval>, LoadLimitError> {
    let Some(observation) = observation else {
        findings.push(finding("missing_observation", constraint, format!("{label} has no supplied observation")));
        return Ok(None);
    };
    let interval = observed_interval(observation)?;
    if !observation.evidence.as_deref().is_some_and(nonempty) {
        findings.push(finding(
            "missing_observation_evidence",
            constraint,
            format!("{label} has no supplied evidence reference"),
        ));
        return Ok(None);
    }
    Ok(Some(interval))
}

fn gross_interval(gross: &GrossObservation, findings: &mut Vec<Finding>) -> Result<Option<Interval>, LoadLimitError> {
    let mut total = Interval { lower: q(0), upper: q(0) };
    let mut complete = true;
    let mut add = |observation: Option<&Observation>, label: &str| -> Result<(), LoadLimitError> {
        if let Some(value) = evidenced_interval(observation, None, label, findings)? {
            total.lower = total.lower.checked_add(value.lower)?;
            total.upper = total.upper.checked_add(value.upper)?;
        } else {
            complete = false;
        }
        Ok(())
    };
    add(gross.tare.as_ref(), "certified tare")?;
    for (index, batch) in gross.batches.iter().enumerate() {
        add(Some(batch), &format!("batch observation {index}"))?;
    }
    add(gross.retained.as_ref(), "retained material")?;
    add(gross.fuel_water.as_ref(), "fuel and water")?;
    Ok(complete.then_some(total))
}

/// Evaluate the unrounded formula exactly. This value is labelled arithmetic, never a legal cap by itself.
pub fn raw_bridge_lb(axle_count: u8, spacing_ft: Rational) -> Result<Rational, LoadLimitError> {
    if !(2..=32).contains(&axle_count) || spacing_ft < q(0) {
        return Err(LoadLimitError::InvalidInput("bridge formula needs 2..=32 axles and nonnegative spacing"));
    }
    let n = q(i128::from(axle_count));
    Ok(spacing_ft
        .checked_mul(n)?
        .checked_div(q(i128::from(axle_count) - 1))?
        .checked_add(q(12).checked_mul(n)?)?
        .checked_add(q(36))?
        .checked_mul(q(500))?)
}

fn round_policy(
    input: Rational,
    increment: Rational,
    policy: PolicyRounding,
    cause: &str,
) -> Result<RoundingReceipt, LoadLimitError> {
    if input < q(0) || increment <= q(0) || !nonempty(cause) {
        return Err(LoadLimitError::InvalidInput("rounding needs nonnegative input, positive increment and a cause"));
    }
    // Both supported policies use integral base-unit lattices (one foot or 500 lb).
    // Split in base units first: multiplying a valid rational denominator by the increment can
    // overflow even when the rounded value and its receipt are representable.
    let step = increment
        .to_integer_exact()
        .map_err(|_| LoadLimitError::InvalidInput("policy rounding requires an integral lattice increment"))?;
    let whole_units = input.numerator() / input.denominator();
    let whole = whole_units / step;
    let lower = q(whole * step); // <= whole_units, so this nonnegative product cannot overflow.
    let remainder = input.checked_sub(lower)?;
    let midpoint = increment.checked_div(q(2))?;
    let round_up = match policy {
        PolicyRounding::Floor => false,
        PolicyRounding::Nearest(tie) => {
            remainder > midpoint
                || (remainder == midpoint
                    && match tie {
                        TieRule::HalfDown => false,
                        TieRule::HalfUp => true,
                        TieRule::HalfEven => whole % 2 != 0,
                    })
        }
    };
    let output = if round_up { lower.checked_add(increment)? } else { lower };
    Ok(RoundingReceipt {
        input,
        increment,
        policy,
        output,
        residual: output.checked_sub(input)?,
        cause: cause.to_owned(),
    })
}

impl RoundingReceipt {
    /// Recompute the pinned policy and verify the output, residual, increment and causing reference.
    pub fn verify(&self) -> Result<(), LoadLimitError> {
        if *self != round_policy(self.input, self.increment, self.policy, &self.cause)? {
            return Err(LoadLimitError::InvalidInput("policy rounding receipt does not reproduce"));
        }
        Ok(())
    }
}

fn bridge_evaluation(
    axle_count: Option<u8>,
    bridge: &BridgeRule,
    constraint: &Constraint,
    findings: &mut Vec<Finding>,
) -> Result<Option<BridgeEvaluation>, LoadLimitError> {
    let spacing = evidenced_interval(Some(&bridge.spacing_ft), Some(&constraint.id), "axle spacing", findings)?;
    let Some(axle_count) = axle_count else {
        findings.push(finding("unknown_axle_configuration", Some(&constraint.id), "bridge axle count is unknown"));
        return Ok(None);
    };
    if axle_count < 2 {
        return Err(LoadLimitError::InvalidInput("a bridge check must span at least two axles"));
    }
    let Some(rounding) = bridge.rounding.as_ref().filter(|r| nonempty(&r.table_edition)) else {
        findings.push(finding(
            "unpinned_bridge_rounding",
            Some(&constraint.id),
            "nearest-500-lb tie rule and table edition must be supplied",
        ));
        return Ok(None);
    };
    let Some(convention) = bridge.spacing_convention else {
        findings.push(finding("unpinned_spacing_convention", Some(&constraint.id), "spacing convention is unknown"));
        return Ok(None);
    };
    let Some(spacing) = spacing else { return Ok(None) };
    if spacing.lower < q(0) {
        return Err(LoadLimitError::InvalidInput("spacing uncertainty extends below zero feet"));
    }
    let cause = format!(
        "{}:{}:{}:{}",
        constraint.id,
        constraint.rule.as_ref().map_or("unverified-rule", |r| r.id.as_str()),
        constraint.rule.as_ref().map_or("unverified-edition", |r| r.edition.as_str()),
        rounding.table_edition,
    );
    let mut spacing_rounding = Vec::new();
    let applied = match convention {
        SpacingConvention::MeasuredInterval => spacing,
        SpacingConvention::WholeFeetFloor | SpacingConvention::WholeFeetNearest(_) => {
            let policy = match convention {
                SpacingConvention::WholeFeetNearest(tie) => PolicyRounding::Nearest(tie),
                _ => PolicyRounding::Floor,
            };
            let lower = round_policy(spacing.lower, q(1), policy, &format!("{cause}:spacing-lower"))?;
            let upper = round_policy(spacing.upper, q(1), policy, &format!("{cause}:spacing-upper"))?;
            let applied = Interval { lower: lower.output, upper: upper.output };
            spacing_rounding.extend([lower, upper]);
            applied
        }
    };
    let raw_lb =
        Interval { lower: raw_bridge_lb(axle_count, applied.lower)?, upper: raw_bridge_lb(axle_count, applied.upper)? };
    let policy = PolicyRounding::Nearest(rounding.tie);
    let lower = round_policy(raw_lb.lower, q(500), policy, &format!("{cause}:weight-lower"))?;
    let upper = round_policy(raw_lb.upper, q(500), policy, &format!("{cause}:weight-upper"))?;
    Ok(Some(BridgeEvaluation {
        axle_count,
        measured_spacing_ft: spacing,
        applied_spacing_ft: applied,
        raw_lb,
        rounded_lb: Interval { lower: lower.output, upper: upper.output },
        table_edition: rounding.table_edition.clone(),
        spacing_rounding,
        weight_rounding: vec![lower, upper],
    }))
}

fn validate(input: &AuditInput) -> Result<(), LoadLimitError> {
    if input.constraints.len() > MAX_CONSTRAINTS
        || input.required_constraints.len() > MAX_CONSTRAINTS
        || input.gross.batches.len() > MAX_BATCHES
        || input.context.route_segments.len() > MAX_CONSTRAINTS
    {
        return Err(LoadLimitError::InvalidInput("audit exceeds its declared input-size limit"));
    }
    if input.context.axle_count.is_some_and(|n| !(1..=32).contains(&n)) {
        return Err(LoadLimitError::InvalidInput("known axle count must lie in 1..=32"));
    }
    let mut names = BTreeSet::new();
    for name in &input.required_constraints {
        if !nonempty(name) || !names.insert(name) {
            return Err(LoadLimitError::InvalidInput("required constraint names must be nonempty and unique"));
        }
    }
    names.clear();
    for constraint in &input.constraints {
        if !nonempty(&constraint.id) || !names.insert(&constraint.id) {
            return Err(LoadLimitError::InvalidInput("constraint identifiers must be nonempty and unique"));
        }
        if let CheckScope::AxleGroup { first, last } = constraint.scope
            && (first == 0 || first > last || last > input.context.axle_count.unwrap_or(32))
        {
            return Err(LoadLimitError::InvalidInput("axle group is outside the declared vehicle configuration"));
        }
        let compatible = match constraint.kind {
            CheckKind::Bridge | CheckKind::Posting | CheckKind::Permit => constraint.scope != CheckScope::DrumVolume,
            CheckKind::Axle => matches!(constraint.scope, CheckScope::AxleGroup { .. }),
            CheckKind::Gross | CheckKind::Gvwr => constraint.scope == CheckScope::Gross,
            CheckKind::Drum => constraint.scope == CheckScope::DrumVolume,
        };
        if !compatible {
            return Err(LoadLimitError::InvalidInput("constraint kind and quantity scope disagree"));
        }
        if constraint.scope == CheckScope::Gross && constraint.observation.is_some() {
            return Err(LoadLimitError::InvalidInput("gross constraints must use the composed gross observation"));
        }
        if constraint.kind != CheckKind::Permit && constraint.permit.is_some() {
            return Err(LoadLimitError::InvalidInput("a permit scope belongs only on a permit constraint"));
        }
        match &constraint.limit {
            Some(Limit::Fixed(value)) if *value < q(0) || constraint.kind == CheckKind::Bridge => {
                return Err(LoadLimitError::InvalidInput("fixed limit is negative or used as a bridge-formula limit"));
            }
            Some(Limit::Bridge(_)) if constraint.kind != CheckKind::Bridge => {
                return Err(LoadLimitError::InvalidInput("bridge formula requires the bridge constraint kind"));
            }
            _ => {}
        }
    }
    Ok(())
}

fn invalid_permit(context: &AuditContext, constraint: &Constraint, findings: &mut Vec<Finding>) -> bool {
    if constraint.kind != CheckKind::Permit {
        return false;
    }
    let Some(permit) = constraint.permit.as_ref().filter(|p| p.evidence.as_deref().is_some_and(nonempty)) else {
        findings.push(finding(
            "missing_permit_evidence",
            Some(&constraint.id),
            "permit scope and evidence are required",
        ));
        return false;
    };
    let vehicle_known = nonempty(&permit.vehicle) && nonempty(&context.vehicle);
    if !vehicle_known {
        findings.push(finding(
            "unknown_permit_vehicle",
            Some(&constraint.id),
            "both the permitted vehicle and the decision vehicle must be supplied before matching",
        ));
    }
    let wrong_vehicle = vehicle_known && permit.vehicle != context.vehicle;
    let expired = context.at_micros < permit.valid_from_micros || context.at_micros >= permit.valid_until_micros;
    let off_route =
        context.route_segments.iter().any(|segment| nonempty(segment) && !permit.route_segments.contains(segment));
    let invalid = wrong_vehicle || expired || off_route;
    if invalid {
        findings.push(finding(
            "invalid_permit_scope",
            Some(&constraint.id),
            format!(
                "permit scope mismatch: vehicle={wrong_vehicle}, outside_validity={expired}, off_route={off_route}"
            ),
        ));
    }
    invalid
}

fn classify(observed: Interval, limit: Interval) -> Verdict {
    if observed.upper <= limit.lower {
        Verdict::Compliant
    } else if observed.lower > limit.upper {
        Verdict::NonCompliant
    } else {
        Verdict::Indeterminate
    }
}

fn check_constraint(
    input: &AuditInput,
    constraint: &Constraint,
    gross_lb: Option<Interval>,
) -> Result<ConstraintResult, LoadLimitError> {
    let mut findings = Vec::new();
    if !pinned(constraint.rule.as_ref()) {
        findings.push(finding(
            "unpinned_rule",
            Some(&constraint.id),
            "rule identifier, edition, source and precedence are required",
        ));
    }
    let observed = match constraint.scope {
        CheckScope::Gross => {
            if gross_lb.is_none() {
                findings.push(finding(
                    "incomplete_gross",
                    Some(&constraint.id),
                    "composed gross observations are incomplete",
                ));
            }
            gross_lb
        }
        _ => evidenced_interval(
            constraint.observation.as_ref(),
            Some(&constraint.id),
            "checked quantity",
            &mut findings,
        )?,
    };
    let mut bridge = None;
    let limit = match &constraint.limit {
        None => {
            findings.push(finding(
                "missing_limit",
                Some(&constraint.id),
                "required limit is unknown; no extra capacity is granted",
            ));
            None
        }
        Some(Limit::Fixed(value)) => Some(Interval { lower: *value, upper: *value }),
        Some(Limit::Bridge(rule)) => {
            let count = match constraint.scope {
                CheckScope::Gross => input.context.axle_count,
                CheckScope::AxleGroup { first, last } => Some(last - first + 1),
                CheckScope::DrumVolume => {
                    return Err(LoadLimitError::InvalidInput("bridge formula cannot bound drum volume"));
                }
            };
            bridge = bridge_evaluation(count, rule, constraint, &mut findings)?;
            bridge.as_ref().map(|b| b.rounded_lb)
        }
    };
    let permit_invalid = invalid_permit(&input.context, constraint, &mut findings);
    let verdict = if permit_invalid {
        Verdict::NonCompliant
    } else if findings.is_empty() {
        match (observed, limit) {
            (Some(observed), Some(limit)) => classify(observed, limit),
            _ => Verdict::Indeterminate,
        }
    } else {
        Verdict::Indeterminate
    };
    if verdict == Verdict::NonCompliant && !permit_invalid {
        findings.push(finding(
            "limit_exceeded",
            Some(&constraint.id),
            "observed lower bound exceeds the entire supplied limit interval",
        ));
    } else if verdict == Verdict::Indeterminate && findings.is_empty() {
        findings.push(finding(
            "uncertainty_overlap",
            Some(&constraint.id),
            "observation and limit uncertainty do not establish compliance or definite excess",
        ));
    }
    let refusal = match verdict {
        Verdict::Compliant => None,
        _ if permit_invalid => Some(RefusalCode::LoadPermitInvalid),
        _ => Some(RefusalCode::LegalLoadExceeded),
    };
    Ok(ConstraintResult {
        id: constraint.id.clone(),
        kind: constraint.kind,
        scope: constraint.scope,
        verdict,
        refusal,
        observed,
        limit,
        bridge,
        findings,
    })
}

fn disjoint(a: Interval, b: Interval) -> bool {
    a.upper < b.lower || b.upper < a.lower
}

fn reconcile_observations(
    axle_count: Option<u8>,
    gross: Option<Interval>,
    constraints: &[ConstraintResult],
    findings: &mut Vec<Finding>,
) -> Result<(), LoadLimitError> {
    let mut groups = BTreeMap::<(u8, u8), Interval>::new();
    for result in constraints {
        let (CheckScope::AxleGroup { first, last }, Some(observed)) = (result.scope, result.observed) else { continue };
        if let Some(previous) = groups.get_mut(&(first, last)) {
            if disjoint(*previous, observed) {
                findings.push(finding(
                    "contradictory_axle_observations",
                    Some(&result.id),
                    "independent observations of the same axle group have disjoint envelopes",
                ));
                continue;
            }
            previous.lower = previous.lower.max(observed.lower);
            previous.upper = previous.upper.min(observed.upper);
        } else {
            groups.insert((first, last), observed);
        }
        if let Some(gross) = gross {
            let is_outer = axle_count.is_some_and(|count| first == 1 && last == count);
            if observed.lower > gross.upper || (is_outer && disjoint(observed, gross)) {
                findings.push(finding(
                    "contradictory_gross_and_axles",
                    Some(&result.id),
                    "axle-group and composed gross observations cannot describe the same load",
                ));
            }
        }
    }
    // Independent single-axle observations must agree with available enclosing groups and with gross
    // when the complete vehicle is covered. Interval addition does not assume statistical independence.
    let sum_singles = |first: u8, last: u8| -> Result<Option<Interval>, LoadLimitError> {
        let mut total = Interval { lower: q(0), upper: q(0) };
        for index in first..=last {
            let Some(single) = groups.get(&(index, index)) else { return Ok(None) };
            total.lower = total.lower.checked_add(single.lower)?;
            total.upper = total.upper.checked_add(single.upper)?;
        }
        Ok(Some(total))
    };
    for (&(first, last), &observed) in &groups {
        if first != last && sum_singles(first, last)?.is_some_and(|sum| disjoint(sum, observed)) {
            findings.push(finding(
                "contradictory_axle_sum",
                None,
                format!("single-axle observations disagree with axle group {first}..={last}"),
            ));
        }
    }
    if let (Some(count), Some(gross)) = (axle_count, gross)
        && sum_singles(1, count)?.is_some_and(|sum| disjoint(sum, gross))
    {
        findings.push(finding(
            "contradictory_gross_and_axle_sum",
            None,
            "the complete set of single-axle observations disagrees with composed gross",
        ));
    }
    if let Some(count) = axle_count
        && !axle_intervals_feasible(count, gross, constraints)?
    {
        findings.push(finding(
            "inconsistent_axle_measurements",
            None,
            "no nonnegative axle-mass distribution satisfies all supplied group and gross observation envelopes",
        ));
    }
    Ok(())
}

type DifferenceEdge = (usize, usize, Rational);

// Each graph uses one physical unit. An interval bounds the difference between two vertex values.
fn add_interval_edges(
    edges: &mut Vec<DifferenceEdge>,
    first: usize,
    last: usize,
    interval: Interval,
) -> Result<(), LoadLimitError> {
    edges.push((first, last, interval.upper));
    edges.push((last, first, interval.lower.checked_neg()?));
    Ok(())
}

// An implicit zero-weight super-source reaches every vertex. No absolute mass or axle position
// is guessed: only consistency of the differences is tested. Negative cycles fail closed.
fn difference_constraints_feasible(vertices: usize, edges: &[DifferenceEdge]) -> Result<bool, LoadLimitError> {
    let mut distances = vec![q(0); vertices];
    for pass in 0..vertices {
        let mut changed = false;
        for &(from, to, weight) in edges {
            let candidate = distances[from].checked_add(weight)?;
            if candidate < distances[to] {
                distances[to] = candidate;
                changed = true;
                if pass + 1 == vertices {
                    return Ok(false);
                }
            }
        }
        if !changed {
            return Ok(true);
        }
    }
    Ok(true)
}

// Prefix masses turn every consecutive group observation into two difference constraints.
// At most 33 vertices and 2*MAX_CONSTRAINTS+34 edges keep this exact check bounded.
fn axle_intervals_feasible(
    axle_count: u8,
    gross: Option<Interval>,
    constraints: &[ConstraintResult],
) -> Result<bool, LoadLimitError> {
    let vertices = usize::from(axle_count) + 1;
    // S_(i-1) <= S_i expresses nonnegative mass on axle i.
    let mut edges: Vec<DifferenceEdge> = (1..vertices).map(|i| (i, i - 1, q(0))).collect();
    if let Some(gross) = gross {
        add_interval_edges(&mut edges, 0, vertices - 1, gross)?;
    }
    for result in constraints {
        if let (CheckScope::AxleGroup { first, last }, Some(observed)) = (result.scope, result.observed) {
            add_interval_edges(&mut edges, usize::from(first - 1), usize::from(last), observed)?;
        }
    }
    difference_constraints_feasible(vertices, &edges)
}

// Axle positions are a separate graph in feet, with one vertex per physical axle.
// Use the original measured spacing envelopes, never the policy-rounded spacing values;
// two individually plausible bridge checks must still describe one possible vehicle layout.
fn reconcile_spacings(input: &AuditInput, findings: &mut Vec<Finding>) -> Result<(), LoadLimitError> {
    let Some(axle_count) = input.context.axle_count else { return Ok(()) };
    let vertices = usize::from(axle_count);
    // Positions are nondecreasing in the declared axle order.
    let mut edges: Vec<DifferenceEdge> = (1..vertices).map(|i| (i, i - 1, q(0))).collect();
    for constraint in &input.constraints {
        let Some(Limit::Bridge(bridge)) = &constraint.limit else { continue };
        if !bridge.spacing_ft.evidence.as_deref().is_some_and(nonempty) {
            continue; // The constraint's own check records the missing evidence and refuses.
        }
        let spacing = observed_interval(&bridge.spacing_ft)?;
        let (first, last) = match constraint.scope {
            CheckScope::Gross => (0, vertices - 1),
            CheckScope::AxleGroup { first, last } => (usize::from(first - 1), usize::from(last - 1)),
            CheckScope::DrumVolume => {
                return Err(LoadLimitError::InvalidInput("bridge spacing cannot describe drum volume"));
            }
        };
        add_interval_edges(&mut edges, first, last, spacing)?;
    }
    if !difference_constraints_feasible(vertices, &edges)? {
        findings.push(finding(
            "inconsistent_axle_spacings",
            None,
            "no nondecreasing axle positions satisfy all original measured bridge spacing envelopes",
        ));
    }
    Ok(())
}

// Every drum check describes the same load volume, even when different rules require the checks.
fn reconcile_drum_observations(constraints: &[ConstraintResult], findings: &mut Vec<Finding>) {
    let mut common: Option<Interval> = None;
    for result in constraints {
        let (CheckScope::DrumVolume, Some(observed)) = (result.scope, result.observed) else { continue };
        if let Some(previous) = common.as_mut() {
            if disjoint(*previous, observed) {
                findings.push(finding(
                    "contradictory_drum_observations",
                    Some(&result.id),
                    "supplied observations of the same load volume have no common uncertainty interval",
                ));
            } else {
                previous.lower = previous.lower.max(observed.lower);
                previous.upper = previous.upper.min(observed.upper);
            }
        } else {
            common = Some(observed);
        }
    }
}

/// Audit every supplied constraint, without production authorization or claims about unlisted law.
///
/// Unknown configuration, route law, required constraints, rule/evidence pins or rounding policy fail closed.
/// Spacing uncertainty is propagated into the limit interval. No enforcement tolerance enters a cap.
/// Mass, original bridge spacing and drum observations must be jointly consistent; contradictions fail closed.
pub fn audit(input: &AuditInput) -> Result<AuditReport, LoadLimitError> {
    validate(input)?;
    let mut findings = Vec::new();
    if input.context.axle_count.is_none() {
        findings.push(finding("unknown_axle_configuration", None, "vehicle axle configuration is unknown"));
    }
    if !nonempty(&input.context.vehicle) {
        findings.push(finding("unknown_vehicle", None, "vehicle identifier is absent"));
    }
    if input.context.route_segments.is_empty() || input.context.route_segments.iter().any(|s| !nonempty(s)) {
        findings.push(finding("unknown_route", None, "a nonempty supplied route segment list is required"));
    }
    if !pinned(input.context.route_rule.as_ref()) {
        findings.push(finding(
            "unknown_route_rule",
            None,
            "route-law identifier, edition, source and precedence are required",
        ));
    }
    if input.required_constraints.is_empty() {
        findings.push(finding("missing_required_manifest", None, "the required-constraint manifest is empty"));
    }
    if input.constraints.is_empty() {
        findings.push(finding("no_constraints", None, "no supplied limit can be checked"));
    }
    let supplied: BTreeSet<&str> = input.constraints.iter().map(|c| c.id.as_str()).collect();
    for required in &input.required_constraints {
        if !supplied.contains(required.as_str()) {
            findings.push(finding(
                "missing_required_constraint",
                Some(required),
                "declared required constraint was not supplied",
            ));
        }
    }
    let gross_lb = gross_interval(&input.gross, &mut findings)?;
    reconcile_spacings(input, &mut findings)?;
    let constraints: Vec<ConstraintResult> = input
        .constraints
        .iter()
        .map(|constraint| check_constraint(input, constraint, gross_lb))
        .collect::<Result<_, _>>()?;
    reconcile_observations(input.context.axle_count, gross_lb, &constraints, &mut findings)?;
    reconcile_drum_observations(&constraints, &mut findings);
    let verdict = if constraints.iter().any(|c| c.verdict == Verdict::NonCompliant) {
        Verdict::NonCompliant
    } else if !findings.is_empty() || constraints.iter().any(|c| c.verdict == Verdict::Indeterminate) {
        Verdict::Indeterminate
    } else {
        Verdict::Compliant
    };
    let admissible = verdict == Verdict::Compliant;
    let refusal = if admissible {
        None
    } else if constraints.iter().any(|c| c.refusal == Some(RefusalCode::LoadPermitInvalid)) {
        Some(RefusalCode::LoadPermitInvalid)
    } else {
        Some(RefusalCode::LegalLoadExceeded)
    };
    Ok(AuditReport { verdict, admissible, refusal, gross_lb, constraints, findings })
}
