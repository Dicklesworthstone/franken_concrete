//! Supplied measured-load evidence admitted at actual simulated departure.
//!
//! An audit's context is never rewritten to fit execution. Explicit observation availability and
//! freshness declarations, the selected vehicle/route, and nominal loaded-journey permit coverage
//! are checked separately from the unchanged standalone load audit. No future realized delay is
//! used by this gate, and a passing calculation does not authorize operational release.

use super::{LoadKey, tickets};
use crate::dispatch::{invalid, routes::Expanded};
use crate::load_limits::{self as limits, AuditInput, AuditReport, CheckKind, CheckScope, Finding, LoadLimitError};
use crate::refusal::RefusalCode;
use crate::time::ConcreteTime as Time;
use crate::units::{Result, exact::Rational};
use std::collections::{BTreeMap, BTreeSet};

/// Stage-addressed supplied evidence for one original requested load.
#[derive(Clone, Debug)]
pub struct Evidence {
    /// Exact selected route identity to which the supplied audit applies.
    pub route: String,
    /// Indivisible load volume represented by the observations, in whole cubic yards.
    pub volume_yd3: u64,
    /// Supplied observation clock, no earlier than actual batch completion or later than availability.
    pub observed_at: Time,
    /// First time the complete supplied evidence is available to the decision maker.
    pub available_at: Time,
    /// Exclusive end of the declared observation validity interval; no freshness is inferred.
    pub valid_until: Time,
    /// Complete unchanged measured-load audit with its own vehicle, route and decision context.
    pub audit: AuditInput,
}

/// Explicit route mappings and load observations for actual release admission.
#[derive(Clone, Debug, Default)]
pub struct EvidenceSet {
    /// Complete supplied ordered segment sequence for each referenced route.
    pub route_segments: BTreeMap<String, Vec<String>>,
    /// Evidence by original load identity. Missing rows fail closed when release is attempted.
    pub loads: BTreeMap<LoadKey, Evidence>,
}

/// A measured-load decision committed with its owning actual physical event.
#[derive(Clone, Debug)]
pub struct Check {
    /// Original requested load.
    pub load: LoadKey,
    /// Selected truck, independent of the audit's declared vehicle.
    pub truck: String,
    /// Selected route, independent of the evidence's declared route.
    pub route: String,
    /// Actual departure admission clock.
    pub at: Time,
    /// Actual batch-completion event clock; observations cannot predate the completed load.
    pub batch_completed: Time,
    /// Earliest arrival from actual departure plus nominal route duration, excluding future delays.
    pub predicted_arrival: Time,
    /// Index of the committed Departed or Held event that owns this check.
    pub event_index: usize,
    /// Requested whole cubic yards, never used to infer measured mass.
    pub volume_yd3: u64,
    /// Standalone result on the caller's unchanged audit, even if execution binding fails.
    pub audit: Option<AuditReport>,
    /// Standalone malformed-input or arithmetic failure, retained as a refused execution outcome.
    pub audit_error: Option<LoadLimitError>,
    /// Evidence availability, identity, volume and whole-journey findings.
    pub findings: Vec<Finding>,
    /// Both unchanged audit and actual-release binding passed.
    pub admitted: bool,
    /// Explicit refusal when admission failed.
    pub refusal: Option<RefusalCode>,
}

/// Actual physical execution, discharge-ticket checks, and measured-load checks.
#[derive(Debug)]
pub struct Report {
    /// Existing ticketed physical execution and its independent ticket checks.
    pub ticketed: tickets::Report,
    /// At most one measured-load check per selected load, in actual event order.
    pub checks: Vec<Check>,
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn finding(code: &'static str, constraint: Option<&str>, detail: impl Into<String>) -> Finding {
    Finding { code, constraint: constraint.map(str::to_owned), detail: detail.into() }
}

/// Conservative items read by one audit and its binding check.
fn items(evidence: &EvidenceSet, key: &LoadKey, route: &str) -> usize {
    let mut total = 1 + evidence.route_segments.get(route).map_or(0, Vec::len);
    if let Some(entry) = evidence.loads.get(key) {
        let audit = &entry.audit;
        total += audit.constraints.len() * 2
            + audit.required_constraints.len()
            + audit.gross.batches.len()
            + audit.context.route_segments.len();
        if let Some(rule) = &audit.context.route_rule {
            total += rule.precedence.len();
        }
        for constraint in &audit.constraints {
            if let Some(rule) = &constraint.rule {
                total += rule.precedence.len();
            }
            if let Some(permit) = &constraint.permit {
                total += permit.route_segments.len();
            }
        }
    }
    total
}

pub(super) fn work(evidence: &EvidenceSet, key: &LoadKey, route: &str) -> usize {
    let mut total = items(evidence, key, route);
    let segments = evidence.route_segments.get(route).map_or(0, Vec::len);
    if let Some(entry) = evidence.loads.get(key) {
        for constraint in &entry.audit.constraints {
            if let Some(permit) = &constraint.permit {
                // Both the standalone audit and journey binding check route membership.
                total += permit.route_segments.len() * (segments + entry.audit.context.route_segments.len());
            }
        }
    }
    total
}

pub(super) fn validate(expanded: &Expanded, evidence: &EvidenceSet) -> Result<()> {
    if evidence.loads.len() > 256 || evidence.route_segments.len() > 512 {
        return Err(invalid("actual load evidence exceeds 256 loads or 512 route mappings"));
    }
    let keys: BTreeSet<_> = expanded
        .instance
        .pours
        .iter()
        .flat_map(|pour| pour.loads.iter().map(|load| LoadKey { pour: pour.id.clone(), load: load.id.clone() }))
        .collect();
    let mut items = 0usize;
    for (route, segments) in &evidence.route_segments {
        if !nonempty(route) || segments.is_empty() || segments.len() > 512 || segments.iter().any(|s| !nonempty(s)) {
            return Err(invalid("actual release route mappings need 1..=512 nonblank segments"));
        }
        items += segments.len();
    }
    let mut constraints = 0usize;
    for (key, entry) in &evidence.loads {
        if !keys.contains(key) || !nonempty(&entry.route) {
            return Err(invalid("actual load evidence identifies an unknown load or blank route"));
        }
        // Reject resource-exhausting evidence before the physical run. The audit itself retains
        // malformed measurements as explicit per-release failures rather than coercing them.
        let audit = &entry.audit;
        if audit.constraints.len() > limits::MAX_CONSTRAINTS
            || audit.gross.batches.len() > limits::MAX_BATCHES
            || audit.required_constraints.len() > limits::MAX_CONSTRAINTS
            || audit.context.route_segments.len() > 512
        {
            return Err(invalid("actual load audit exceeds its bounded evidence dimensions"));
        }
        constraints += audit.constraints.len();
        items += self::items(evidence, key, &entry.route);
        if constraints > 8192 || items > 32_768 {
            return Err(invalid("actual load evidence exceeds 8192 constraints or 32768 aggregate evidence items"));
        }
    }
    if items > 32_768 {
        return Err(invalid("actual load evidence exceeds 32768 aggregate evidence items"));
    }
    Ok(())
}

/// Execution context supplied only by the physical kernel at its actual release decision.
pub(super) struct Release<'a> {
    pub load: &'a LoadKey,
    pub truck: &'a str,
    pub route: &'a str,
    pub volume_yd3: u64,
    pub at: Time,
    pub batch_completed: Time,
    pub predicted_arrival: Time,
    pub event_index: usize,
}

pub(super) fn check(evidence: &EvidenceSet, release: Release<'_>) -> Check {
    let mut result = Check {
        load: release.load.clone(),
        truck: release.truck.to_owned(),
        route: release.route.to_owned(),
        at: release.at,
        batch_completed: release.batch_completed,
        predicted_arrival: release.predicted_arrival,
        event_index: release.event_index,
        volume_yd3: release.volume_yd3,
        audit: None,
        audit_error: None,
        findings: Vec::new(),
        admitted: false,
        refusal: Some(RefusalCode::LegalLoadExceeded),
    };
    let Some(entry) = evidence.loads.get(release.load) else {
        result.findings.push(finding(
            "missing_actual_load_evidence",
            None,
            "no measured-load evidence was supplied for this load's release",
        ));
        return result;
    };
    match limits::audit(&entry.audit) {
        Ok(report) => result.audit = Some(report),
        Err(error) => result.audit_error = Some(error),
    }
    if entry.observed_at < release.batch_completed
        || entry.observed_at > entry.available_at
        || entry.available_at > release.at
        || release.at >= entry.valid_until
    {
        result.findings.push(finding(
            "observation_unavailable_or_expired",
            None,
            "release requires actual batch completion <= observed_at <= available_at <= actual departure < valid_until",
        ));
    }
    if entry.route != release.route {
        result.findings.push(finding(
            "evidence_route_identity_mismatch",
            None,
            "evidence does not name the selected route",
        ));
    }
    if entry.volume_yd3 != release.volume_yd3 {
        result.findings.push(finding(
            "evidence_volume_mismatch",
            None,
            "evidence does not represent the requested load volume",
        ));
    }
    let audit = &entry.audit;
    if audit.context.vehicle != release.truck {
        result.findings.push(finding("evidence_vehicle_mismatch", None, "audit vehicle is not the selected truck"));
    }
    if audit.context.at_micros != release.at.0 {
        result.findings.push(finding(
            "evidence_departure_mismatch",
            None,
            "audit context is not the actual departure decision",
        ));
    }
    let segments = evidence.route_segments.get(release.route);
    match segments {
        None => result.findings.push(finding(
            "missing_route_segments",
            None,
            "selected route has no complete supplied segment mapping",
        )),
        Some(segments) if audit.context.route_segments != *segments => result.findings.push(finding(
            "evidence_route_mismatch",
            None,
            "audit segment sequence does not match the selected route's complete supplied mapping",
        )),
        _ => {}
    }
    let requested = Rational::from_integer(i128::from(release.volume_yd3));
    let mut invalid_permit = false;
    for constraint in &audit.constraints {
        if constraint.scope == CheckScope::DrumVolume
            && let Some(observation) = &constraint.observation
            && observation.evidence.as_deref().is_some_and(nonempty)
            && let (Ok(lower), Ok(upper)) = (
                observation.value.checked_sub(observation.uncertainty),
                observation.value.checked_add(observation.uncertainty),
            )
            && (requested < lower || requested > upper)
        {
            result.findings.push(finding(
                "drum_volume_mismatch",
                Some(&constraint.id),
                "requested volume lies outside the supplied drum observation envelope",
            ));
        }
        if constraint.kind != CheckKind::Permit {
            continue;
        }
        let Some(permit) = constraint.permit.as_ref().filter(|p| p.evidence.as_deref().is_some_and(nonempty)) else {
            continue;
        };
        let vehicle = nonempty(&permit.vehicle) && permit.vehicle != release.truck;
        let route = segments.is_some_and(|parts| parts.iter().any(|part| !permit.route_segments.contains(part)));
        let time = permit.valid_from_micros > release.at.0
            || permit.valid_until_micros <= release.at.0
            || permit.valid_until_micros < release.predicted_arrival.0;
        if vehicle || route || time {
            invalid_permit = true;
            result.findings.push(finding("permit_journey_invalid", Some(&constraint.id),
                format!("permit does not cover nominal loaded travel from actual release: vehicle={vehicle}, route={route}, interval={time}")));
        }
    }
    result.admitted = result.findings.is_empty()
        && result.audit_error.is_none()
        && result.audit.as_ref().is_some_and(|audit| audit.admissible);
    result.refusal = if result.admitted {
        None
    } else if invalid_permit
        || result.audit.as_ref().is_some_and(|audit| audit.refusal == Some(RefusalCode::LoadPermitInvalid))
    {
        Some(RefusalCode::LoadPermitInvalid)
    } else if let Some(error) = &result.audit_error {
        Some(error.refusal_code())
    } else {
        Some(RefusalCode::LegalLoadExceeded)
    };
    result
}
