//! Actual-release measured-load admission over the existing supplied ticketed executor.

use super::{CliError, Json, JsonDocument, VerbOutput, count, execution_tickets, instant, rows, s, simulation, string};
use crate::app::load_limits as audit_cli;
use fconc_core::blake3::hash_domain;
use fconc_core::dispatch::simulation::LoadKey;
use fconc_core::dispatch::simulation::load_limits::{Check, Evidence, EvidenceSet};
use std::collections::BTreeMap;

pub(super) const INPUT_SCHEMA: &str = "fconc.dispatch.simulate.load-qualified.v1";
const OUTPUT_SCHEMA: &str = "fconc.dispatch.simulate.load-qualified.report.v1";
pub(super) const CONDUCT_SCOPE: &str = "TimingCapacitySuppliedDischargeTermsAndActualReleaseLoadLimits";

pub(super) struct Prepared {
    pub(super) ticketed: execution_tickets::Prepared,
    pub(super) evidence: EvidenceSet,
    pub(super) supplied: BTreeMap<LoadKey, Json>,
}

pub(super) fn prepare(doc: &Json, digest: &str) -> Result<Prepared, CliError> {
    s::object(doc, "actual-load-qualified simulation", &["schema", "simulation", "route_segments", "load_evidence"])?;
    if string(doc, "schema")? != INPUT_SCHEMA {
        return Err(CliError::usage(format!("expected {INPUT_SCHEMA}")));
    }
    let ticketed = execution_tickets::prepare(s::required(doc, "simulation")?, digest)?;
    let mut evidence = EvidenceSet::default();
    for row in s::array(s::required(doc, "route_segments")?, "route_segments")? {
        s::object(row, "actual route mapping", &["route", "segments"])?;
        let segments = rows(row, "segments", |value| s::text(value, "segment").map(str::to_owned))?;
        if evidence.route_segments.insert(string(row, "route")?, segments).is_some() {
            return Err(CliError::usage("duplicate actual route segment mapping"));
        }
    }
    let mut supplied = BTreeMap::new();
    for row in s::array(s::required(doc, "load_evidence")?, "actual load evidence")? {
        s::object(
            row,
            "actual load evidence",
            &["pour", "load", "route", "volume_yd3", "observed_at_us", "available_at_us", "valid_until_us", "audit"],
        )?;
        let key = LoadKey { pour: string(row, "pour")?, load: string(row, "load")? };
        let source = s::required(row, "audit")?;
        let entry = Evidence {
            route: string(row, "route")?,
            volume_yd3: count(s::required(row, "volume_yd3")?, "volume_yd3")?,
            observed_at: instant(row, "observed_at_us")?,
            available_at: instant(row, "available_at_us")?,
            valid_until: instant(row, "valid_until_us")?,
            audit: audit_cli::parse_input(source)?,
        };
        if evidence.loads.insert(key.clone(), entry).is_some() {
            return Err(CliError::usage("duplicate actual load evidence for one pour/load"));
        }
        supplied.insert(key, canonical(source.clone()));
    }
    Ok(Prepared { ticketed, evidence, supplied })
}

// Object field order is not semantic. Array order remains meaningful inside each supplied audit.
fn canonical(value: Json) -> Json {
    match value {
        Json::Obj(mut fields) => {
            for (_, value) in &mut fields {
                *value = canonical(value.clone());
            }
            fields.sort_by(|left, right| left.0.cmp(&right.0));
            Json::Obj(fields)
        }
        Json::Arr(values) => Json::Arr(values.into_iter().map(canonical).collect()),
        value => value,
    }
}

fn check(value: &Check, supplied: &BTreeMap<LoadKey, Json>) -> Json {
    let audit = match (&value.audit, supplied.get(&value.load)) {
        (Some(report), Some(source)) => {
            let mut rendered = audit_cli::render_audit(source, "", report);
            // The containing report's input_digest binds the complete source file. Avoid putting
            // exact file bytes into the separately canonical execution-result digest.
            if let Json::Obj(fields) = &mut rendered {
                fields.retain(|(name, _)| name != "input_digest");
            }
            rendered
        }
        _ => Json::Null,
    };
    Json::obj(vec![
        ("pour", Json::str(&value.load.pour)),
        ("load", Json::str(&value.load.load)),
        ("truck", Json::str(&value.truck)),
        ("route", Json::str(&value.route)),
        ("stage", Json::str("Release")),
        ("at_us", Json::Str(value.at.0.to_string())),
        ("batch_completed_us", Json::Str(value.batch_completed.0.to_string())),
        ("predicted_arrival_us", Json::Str(value.predicted_arrival.0.to_string())),
        ("source_event", Json::Str(value.event_index.to_string())),
        ("requested_volume_yd3", Json::Str(value.volume_yd3.to_string())),
        ("admitted", Json::Bool(value.admitted)),
        ("refusal", value.refusal.map_or(Json::Null, |code| Json::Str(code.to_string()))),
        (
            "findings",
            Json::Arr(
                value
                    .findings
                    .iter()
                    .map(|finding| {
                        Json::obj(vec![
                            ("code", Json::str(finding.code)),
                            ("constraint", finding.constraint.as_ref().map_or(Json::Null, |id| Json::str(id))),
                            ("detail", Json::str(&finding.detail)),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("audit", audit),
        (
            "audit_error",
            value.audit_error.as_ref().map_or(Json::Null, |error| {
                Json::obj(vec![
                    ("refusal", Json::Str(error.refusal_code().to_string())),
                    ("detail", Json::Str(error.to_string())),
                ])
            }),
        ),
    ])
}

fn declarations(evidence: &EvidenceSet, supplied: &BTreeMap<LoadKey, Json>) -> Json {
    Json::Arr(
        evidence
            .loads
            .iter()
            .map(|(key, entry)| {
                Json::obj(vec![
                    ("pour", Json::str(&key.pour)),
                    ("load", Json::str(&key.load)),
                    ("route", Json::str(&entry.route)),
                    ("volume_yd3", Json::Str(entry.volume_yd3.to_string())),
                    ("observed_at_us", Json::Str(entry.observed_at.0.to_string())),
                    ("available_at_us", Json::Str(entry.available_at.0.to_string())),
                    ("valid_until_us", Json::Str(entry.valid_until.0.to_string())),
                    ("audit", supplied[key].clone()),
                ])
            })
            .collect(),
    )
}

pub(super) fn execution_fields(
    physical: &fconc_core::dispatch::simulation::Report,
    strategy: &str,
    tickets: &fconc_core::dispatch::simulation::tickets::TicketSet,
    ticket_checks: &[fconc_core::dispatch::simulation::tickets::Check],
    evidence: &EvidenceSet,
    supplied: &BTreeMap<LoadKey, Json>,
    load_checks: &[Check],
) -> Vec<(&'static str, Json)> {
    let mut execution = execution_tickets::execution_fields(physical, strategy, tickets, ticket_checks);
    execution.iter_mut().find(|(name, _)| *name == "conduct_scope").expect("ticket scope").1 = Json::str(CONDUCT_SCOPE);
    execution.extend([
        ("load_prediction", Json::str("NominalOutboundFromActualReleaseWithoutFutureRealizedDisruptions")),
        ("load_audit_digest_scope", Json::str("ContainingDispatchInputFile")),
        (
            "route_segments",
            Json::Arr(
                evidence
                    .route_segments
                    .iter()
                    .map(|(route, segments)| {
                        Json::obj(vec![
                            ("route", Json::str(route)),
                            ("segments", Json::Arr(segments.iter().map(|segment| Json::str(segment)).collect())),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("load_evidence", declarations(evidence, supplied)),
        ("load_checks", Json::Arr(load_checks.iter().map(|row| check(row, supplied)).collect())),
    ]);
    execution
}

pub(super) fn run_input(input: s::ScenarioInput) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let prepared = prepare(&input.value, &input.digest.to_hex())?;
    let route = prepared.ticketed.simulation;
    let report = fconc_core::dispatch::simulation::simulate_with_load_limits(
        &route.expanded,
        &route.selection,
        &route.scenario,
        &prepared.ticketed.tickets,
        &prepared.evidence,
    )?;
    let degraded = simulation::degraded(report.ticketed.physical.stop).or(if route.planning_limited {
        Some("The dispatch planner reached its search budget; results describe only its selected execution.")
    } else {
        None
    });
    let execution = execution_fields(
        &report.ticketed.physical,
        &route.strategy,
        &prepared.ticketed.tickets,
        &report.ticketed.checks,
        &prepared.evidence,
        &prepared.supplied,
        &report.checks,
    );
    let digest = hash_domain(OUTPUT_SCHEMA, Json::obj(execution.clone()).encode().as_bytes());
    let mut fields = vec![
        ("schema", Json::str(OUTPUT_SCHEMA)),
        ("scope", Json::str("Sim")),
        ("permission_to_release", Json::Bool(false)),
        ("execution_model", Json::str("DeterministicSuppliedScenario")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("result_digest", Json::Str(digest.to_hex())),
        ("result_digest_domain", Json::str(OUTPUT_SCHEMA)),
        ("planning", route.planning),
    ];
    fields.extend(execution);
    fields.push(("supplied", input.value));
    fields.push(("limitation", Json::str("Supplied Sim observations, availability, freshness, rule and permit declarations only. A passing independent ticket check can share a Held event with a refused load check. Nominal permit coverage is not proof of the future actual journey. No source authentication, legal-manifest completeness, driver HOS or operational release authority.")));
    Ok((VerbOutput::DispatchSimulate(JsonDocument(Json::obj(fields))), degraded))
}
