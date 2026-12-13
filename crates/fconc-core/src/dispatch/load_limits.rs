//! Bind supplied measured-load audits to every original route candidate before ticket filtering.
//!
//! The returned finite instance is the only instance insertion, exchange and the small oracle should use.
//! All original candidates retain their load and ticket outcomes, including candidates refused by both.
//! These checks compose supplied Sim evidence; they do not authenticate observations or authorize release.

use super::routes::{Expanded, Trace};
use super::tickets::{self, Ticket};
use super::{Trip, invalid};
use crate::load_limits::{self as limits, AuditInput, AuditReport, CheckKind, CheckScope, Finding, LoadLimitError};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime as Time, Span};
use crate::units::Result;
use crate::units::exact::Rational;
use std::collections::{BTreeMap, BTreeSet};

/// Maximum total constraints audited across all candidates, rather than 2048 independent 512-item budgets.
pub const MAX_TOTAL_CONSTRAINTS: usize = 8192;
/// Aggregate budget for supplied constraints, observations, requirements, route segments and source pins.
pub const MAX_EVIDENCE_ITEMS: usize = 32_768;

/// Stable identity of one original generated route timing; array indices are not evidence identities.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CandidateKey {
    /// Pour identity.
    pub pour: String,
    /// Load identity within the pour.
    pub load: String,
    /// Route identity.
    pub route: String,
    /// Truck identity.
    pub truck: String,
    /// Absolute batch start.
    pub batch: Time,
    /// Additional site waiting supplied by the route expansion.
    pub added_hold: Span,
}

/// A complete supplied audit expressly associated with a requested load volume and original candidate.
#[derive(Clone, Debug)]
pub struct CandidateEvidence {
    /// Candidate being measured or forecast by the supplied evidence.
    pub key: CandidateKey,
    /// Whole cubic yards represented by this evidence, which must equal the requested load volume.
    pub volume_yd3: u64,
    /// Unmodified caller-supplied audit, including its own vehicle, route and decision time.
    pub audit: AuditInput,
}

/// Both qualifications of one original timing, retained whether either check withholds it.
#[derive(Clone, Debug)]
pub struct CandidateResult {
    /// Stable natural candidate identity.
    pub key: CandidateKey,
    /// Original generated trip identifier, stable when other alternatives are removed.
    pub alternative: String,
    /// Requested indivisible volume.
    pub requested_volume_yd3: u64,
    /// Declared volume of the supplied evidence, absent when no evidence matched.
    pub supplied_volume_yd3: Option<u64>,
    /// Candidate's actual planned departure, not a rewritten audit context.
    pub departure: Time,
    /// End of loaded outbound travel, before site waiting.
    pub arrival: Time,
    /// Complete standalone audit result, including every constraint and original finding.
    pub audit: Option<AuditReport>,
    /// Explicit malformed-input or arithmetic failure when a full audit could not be produced.
    pub audit_error: Option<LoadLimitError>,
    /// Candidate-binding and whole-journey findings, separate from the standalone audit findings.
    pub findings: Vec<Finding>,
    /// Both the standalone audit and its candidate binding passed.
    pub load_admitted: bool,
    /// Load or binding refusal, independent of the ticket result.
    pub load_refusal: Option<RefusalCode>,
    /// The original candidate passed its supplied discharge ticket.
    pub ticket_admitted: bool,
    /// Ticket refusal, even when the load audit independently refused the same candidate.
    pub ticket_refusal: Option<RefusalCode>,
    /// The candidate survives both qualifications into the returned finite instance.
    pub admitted: bool,
    /// Load refusal takes precedence in this convenience field; both separate refusals remain available.
    pub refusal: Option<RefusalCode>,
}

/// Qualification of every original candidate, before any scheduling or alternative-index remapping.
pub struct Summary {
    /// Candidate results in original pour/load/alternative order, including all withheld timings.
    pub candidates: Vec<CandidateResult>,
    /// Unmodified ticket summary for the complete original generated instance.
    pub tickets: tickets::Summary,
    /// Number passing the measured-load checks, whether or not the ticket also passes.
    pub load_admitted: usize,
    /// Number withheld by measured-load checks.
    pub load_withheld: usize,
    /// Number retained after both qualifications.
    pub admitted: usize,
    /// Number withheld by either or both qualifications.
    pub withheld: usize,
}

impl Summary {
    /// Find evidence by the original named trip, independent of filtered alternative indices.
    #[must_use]
    pub fn for_trip(&self, pour: &str, load: &str, alternative: &str) -> Option<&CandidateResult> {
        self.candidates.iter().find(|c| c.key.pour == pour && c.key.load == load && c.alternative == alternative)
    }
}

/// Construct the natural evidence key for a generated candidate.
#[must_use]
pub fn candidate_key(pour: &str, load: &str, trip: &Trip, trace: &Trace) -> CandidateKey {
    CandidateKey {
        pour: pour.to_owned(),
        load: load.to_owned(),
        route: trace.route.clone(),
        truck: trip.truck.clone(),
        batch: trip.batch,
        added_hold: trace.added_hold,
    }
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn finding(code: &'static str, constraint: Option<&str>, detail: impl Into<String>) -> Finding {
    Finding { code, constraint: constraint.map(str::to_owned), detail: detail.into() }
}

fn add_work(total: &mut usize, count: usize, limit: usize, label: &str) -> Result<()> {
    *total = total.checked_add(count).ok_or_else(|| invalid("load qualification work count overflowed"))?;
    if *total > limit {
        return Err(invalid(format!("load qualification exceeds {limit} aggregate {label}")));
    }
    Ok(())
}

fn evidence_budget(route_segments: &BTreeMap<String, Vec<String>>, evidence: &[CandidateEvidence]) -> Result<()> {
    if evidence.len() > 2048 || route_segments.len() > 512 {
        return Err(invalid("load qualification exceeds 2048 evidence entries or 512 route mappings"));
    }
    let mut items = 0;
    for (route, segments) in route_segments {
        if !nonempty(route) || segments.is_empty() || segments.len() > 512 || segments.iter().any(|s| !nonempty(s)) {
            return Err(invalid("a supplied route mapping requires a route id and 1..=512 nonblank segments"));
        }
        add_work(&mut items, segments.len(), MAX_EVIDENCE_ITEMS, "evidence items")?;
    }
    let mut constraints = 0;
    for entry in evidence {
        let audit = &entry.audit;
        add_work(&mut constraints, audit.constraints.len(), MAX_TOTAL_CONSTRAINTS, "constraints")?;
        for count in [
            audit.constraints.len(),
            audit.required_constraints.len(),
            audit.gross.batches.len(),
            audit.context.route_segments.len(),
        ] {
            add_work(&mut items, count, MAX_EVIDENCE_ITEMS, "evidence items")?;
        }
        if let Some(rule) = &audit.context.route_rule {
            add_work(&mut items, rule.precedence.len(), MAX_EVIDENCE_ITEMS, "evidence items")?;
        }
        for constraint in &audit.constraints {
            if let Some(rule) = &constraint.rule {
                add_work(&mut items, rule.precedence.len(), MAX_EVIDENCE_ITEMS, "evidence items")?;
            }
            if let Some(permit) = &constraint.permit {
                add_work(&mut items, permit.route_segments.len(), MAX_EVIDENCE_ITEMS, "evidence items")?;
            }
        }
    }
    Ok(())
}

fn original_keys(expanded: &Expanded) -> Result<BTreeSet<CandidateKey>> {
    expanded.instance.validate()?;
    if expanded.instance.pours.len() != expanded.traces.len() {
        return Err(invalid("route evidence count does not match the original pour count"));
    }
    let mut keys = BTreeSet::new();
    for (pour, pour_traces) in expanded.instance.pours.iter().zip(&expanded.traces) {
        if pour.loads.len() != pour_traces.len() {
            return Err(invalid("route evidence count does not match the original load count"));
        }
        for (load, traces) in pour.loads.iter().zip(pour_traces) {
            if load.alternatives.len() != traces.len() {
                return Err(invalid("every original candidate requires its route timing trace"));
            }
            for (trip, trace) in load.alternatives.iter().zip(traces) {
                if trace.ticket.is_some() {
                    return Err(invalid(
                        "measured-load qualification requires the original unticketed candidate expansion",
                    ));
                }
                if !nonempty(&trace.route)
                    || trace.added_hold.0 < 0
                    || trace.arrived < trip.depart
                    || trace.arrived > trip.discharge
                {
                    return Err(invalid("invalid route timing trace in measured-load qualification"));
                }
                if !keys.insert(candidate_key(&pour.id, &load.id, trip, trace)) {
                    return Err(invalid("duplicate natural candidate identity in route expansion"));
                }
            }
        }
    }
    if keys.len() != expanded.counts.generated {
        return Err(invalid("load qualification must receive every original generated candidate before filtering"));
    }
    Ok(keys)
}

fn bind_candidate(
    trip: &Trip,
    trace: &Trace,
    requested: u64,
    entry: &CandidateEvidence,
    route_segments: &BTreeMap<String, Vec<String>>,
    findings: &mut Vec<Finding>,
) -> bool {
    let audit = &entry.audit;
    if entry.volume_yd3 != requested {
        findings.push(finding(
            "evidence_volume_mismatch",
            None,
            "evidence volume does not equal the requested indivisible load volume",
        ));
    }
    if audit.context.vehicle != trip.truck {
        findings.push(finding(
            "evidence_vehicle_mismatch",
            None,
            "the supplied audit vehicle is not this candidate's truck",
        ));
    }
    if audit.context.at_micros != trip.depart.0 {
        findings.push(finding(
            "evidence_departure_mismatch",
            None,
            "the supplied audit time is not this candidate's planned departure",
        ));
    }
    let segments = route_segments.get(&trace.route);
    match segments {
        None => findings.push(finding(
            "missing_route_segments",
            None,
            "no complete supplied segment mapping exists for this candidate's route",
        )),
        Some(segments) if audit.context.route_segments != *segments => findings.push(finding(
            "evidence_route_mismatch",
            None,
            "the supplied audit route does not equal this candidate's complete declared route segment sequence",
        )),
        _ => {}
    }
    // A nominal requested-volume label cannot contradict an independently observed drum volume.
    // No mass is inferred from volume, and no volume is invented when the audit contains none.
    let requested = Rational::from_integer(i128::from(requested));
    let mut permit_invalid = false;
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
            findings.push(finding(
                "drum_volume_mismatch",
                Some(&constraint.id),
                "the requested load volume is outside the supplied drum observation envelope",
            ));
        }
        if constraint.kind != CheckKind::Permit {
            continue;
        }
        let Some(permit) = constraint.permit.as_ref().filter(|p| p.evidence.as_deref().is_some_and(nonempty)) else {
            continue;
        };
        let vehicle = nonempty(&permit.vehicle) && permit.vehicle != trip.truck;
        let route = segments.is_some_and(|s| s.iter().any(|part| !permit.route_segments.contains(part)));
        // Loaded travel is [departure, arrival): expiry exactly at arrival covers the journey.
        // The unchanged standalone audit additionally checks validity at the departure instant.
        let time = permit.valid_from_micros > trip.depart.0
            || permit.valid_until_micros <= trip.depart.0
            || permit.valid_until_micros < trace.arrived.0;
        if vehicle || route || time {
            permit_invalid = true;
            findings.push(finding(
                "permit_journey_invalid",
                Some(&constraint.id),
                format!("permit does not cover this loaded outbound journey: vehicle={vehicle}, route={route}, interval={time}"),
            ));
        }
    }
    permit_invalid
}

fn audit_candidate(
    key: CandidateKey,
    trip: &Trip,
    trace: &Trace,
    volume: u64,
    entry: Option<CandidateEvidence>,
    route_segments: &BTreeMap<String, Vec<String>>,
) -> CandidateResult {
    let mut result = CandidateResult {
        key,
        alternative: trip.id.clone(),
        requested_volume_yd3: volume,
        supplied_volume_yd3: entry.as_ref().map(|e| e.volume_yd3),
        departure: trip.depart,
        arrival: trace.arrived,
        audit: None,
        audit_error: None,
        findings: Vec::new(),
        load_admitted: false,
        load_refusal: Some(RefusalCode::LegalLoadExceeded),
        ticket_admitted: false,
        ticket_refusal: None,
        admitted: false,
        refusal: Some(RefusalCode::LegalLoadExceeded),
    };
    let Some(entry) = entry else {
        result.findings.push(finding(
            "missing_load_evidence",
            None,
            "no supplied measured-load audit matches this original candidate",
        ));
        return result;
    };
    // Evaluate the caller's audit verbatim even when the candidate binding will fail. This preserves
    // the observations and all constraints instead of silently correcting context to make it pass.
    match limits::audit(&entry.audit) {
        Ok(report) => result.audit = Some(report),
        Err(error) => {
            result.findings.push(finding("audit_error", None, error.to_string()));
            result.audit_error = Some(error);
        }
    }
    let permit_invalid = bind_candidate(trip, trace, volume, &entry, route_segments, &mut result.findings);
    result.load_admitted = result.findings.is_empty() && result.audit.as_ref().is_some_and(|r| r.admissible);
    result.load_refusal = if result.load_admitted {
        None
    } else if permit_invalid || result.audit.as_ref().is_some_and(|r| r.refusal == Some(RefusalCode::LoadPermitInvalid))
    {
        Some(RefusalCode::LoadPermitInvalid)
    } else if let Some(error) = &result.audit_error {
        Some(error.refusal_code())
    } else {
        Some(RefusalCode::LegalLoadExceeded)
    };
    result.refusal = result.load_refusal;
    result
}

/// Audit all original generated candidates, evaluate all original ticket forecasts, then retain only
/// candidates passing both. The returned instance is ready for the existing insertion, repair and oracle.
///
/// Missing candidate evidence is a retained 103 refusal. Duplicate or unused evidence identities and
/// malformed input shape refuse the whole request with 606. No supplied audit context is rewritten.
pub fn qualify(
    expanded: Expanded,
    tickets: BTreeMap<String, Ticket>,
    route_segments: BTreeMap<String, Vec<String>>,
    evidence: Vec<CandidateEvidence>,
) -> Result<(Expanded, Summary)> {
    evidence_budget(&route_segments, &evidence)?;
    let keys = original_keys(&expanded)?;
    let mut by_key = BTreeMap::new();
    for entry in evidence {
        if !keys.contains(&entry.key) {
            return Err(invalid("load evidence identifies no original generated candidate"));
        }
        if by_key.insert(entry.key.clone(), entry).is_some() {
            return Err(invalid("duplicate measured-load evidence for one candidate"));
        }
    }
    let mut candidates = Vec::with_capacity(keys.len());
    for (pour, pour_traces) in expanded.instance.pours.iter().zip(&expanded.traces) {
        for (load, traces) in pour.loads.iter().zip(pour_traces) {
            for (trip, trace) in load.alternatives.iter().zip(traces) {
                let key = candidate_key(&pour.id, &load.id, trip, trace);
                let entry = by_key.remove(&key);
                candidates.push(audit_candidate(key, trip, trace, load.volume_yd3, entry, &route_segments));
            }
        }
    }
    // Ticket qualification MUST see the unfiltered original expansion: otherwise supplied revolution
    // forecasts for load-refused candidates become false "unknown timing alternative" input errors.
    let (mut qualified, ticket_summary) = tickets::qualify(expanded, tickets)?;
    let ticket_refusals: BTreeMap<_, _> =
        ticket_summary.withheld.iter().map(|w| (w.identity.clone(), w.error.code)).collect();
    let mut admitted = BTreeSet::new();
    for candidate in &mut candidates {
        let identity = (candidate.key.pour.clone(), candidate.key.load.clone(), candidate.alternative.clone());
        candidate.ticket_refusal = ticket_refusals.get(&identity).copied();
        candidate.ticket_admitted = candidate.ticket_refusal.is_none();
        candidate.admitted = candidate.load_admitted && candidate.ticket_admitted;
        candidate.refusal = candidate.load_refusal.or(candidate.ticket_refusal);
        if candidate.admitted {
            admitted.insert(candidate.key.clone());
        }
    }
    for (pour, pour_traces) in qualified.instance.pours.iter_mut().zip(&mut qualified.traces) {
        for (load, traces) in pour.loads.iter_mut().zip(pour_traces) {
            let mut trips = Vec::new();
            let mut retained_traces = Vec::new();
            for (trip, trace) in std::mem::take(&mut load.alternatives).into_iter().zip(std::mem::take(traces)) {
                if admitted.contains(&candidate_key(&pour.id, &load.id, &trip, &trace)) {
                    trips.push(trip);
                    retained_traces.push(trace);
                }
            }
            load.alternatives = trips;
            *traces = retained_traces;
        }
    }
    let load_admitted = candidates.iter().filter(|c| c.load_admitted).count();
    let summary = Summary {
        load_admitted,
        load_withheld: candidates.len() - load_admitted,
        admitted: admitted.len(),
        withheld: candidates.len() - admitted.len(),
        candidates,
        tickets: ticket_summary,
    };
    Ok((qualified, summary))
}
