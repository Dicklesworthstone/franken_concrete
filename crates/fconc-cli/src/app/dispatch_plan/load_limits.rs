//! Bind supplied measured load audits to generated ticket-qualified dispatch candidates.
use super::{CliError, Json, count, instant, rows, s, string};
use crate::app::load_limits as audit_cli;
use fconc_core::dispatch::{load_limits as q, routes::Expanded, tickets};
use fconc_core::load_limits::Finding;
use fconc_core::refusal::RefusalCode;
use fconc_core::time::Span;
use std::collections::{BTreeMap, BTreeSet};

const LIMITATION: &str = "Supplied Sim candidate measurements, rule pins, required manifests, route segments and ticket forecasts only. Evidence identity is checked against the generated trip; sources, observation availability, legal completeness and permits are not authenticated. Driver HOS and operational release are outside this calculation.";

struct Input {
    route_segments: BTreeMap<String, Vec<String>>,
    evidence: Vec<q::CandidateEvidence>,
    supplied_audits: BTreeMap<q::CandidateKey, Json>,
}

fn candidate_key(row: &Json) -> Result<q::CandidateKey, CliError> {
    let hold = i64::try_from(count(s::required(row, "added_site_hold_us")?, "added_site_hold_us")?)
        .map_err(|_| CliError::usage("added_site_hold_us must fit i64 microseconds"))?;
    Ok(q::CandidateKey {
        pour: string(row, "pour")?,
        load: string(row, "load")?,
        route: string(row, "route")?,
        truck: string(row, "truck")?,
        batch: instant(row, "batch_us")?,
        added_hold: Span(hold),
    })
}

fn read(doc: &Json) -> Result<Input, CliError> {
    let declared_routes = rows(doc, "routes", |row| string(row, "id"))?.into_iter().collect::<BTreeSet<_>>();
    let mut route_segments = BTreeMap::new();
    for row in s::array(s::required(doc, "route_segments")?, "route_segments")? {
        s::object(row, "route segment mapping", &["route", "segments"])?;
        let route = string(row, "route")?;
        if !declared_routes.contains(&route) {
            return Err(CliError::usage("route segment mapping identifies an undeclared route"));
        }
        let segments = rows(row, "segments", |value| s::text(value, "route segment").map(str::to_owned))?;
        if route_segments.insert(route, segments).is_some() {
            return Err(CliError::usage("duplicate route segment mapping"));
        }
    }
    let mut evidence = Vec::new();
    let mut supplied_audits = BTreeMap::new();
    for row in s::array(s::required(doc, "load_evidence")?, "load_evidence")? {
        s::object(
            row,
            "candidate load evidence",
            &["pour", "load", "route", "truck", "batch_us", "added_site_hold_us", "volume_yd3", "audit"],
        )?;
        let key = candidate_key(row)?;
        let supplied = s::required(row, "audit")?;
        let audit = audit_cli::parse_input(supplied)?;
        if supplied_audits.insert(key.clone(), supplied.clone()).is_some() {
            return Err(CliError::usage("duplicate candidate load evidence"));
        }
        evidence.push(q::CandidateEvidence {
            key,
            volume_yd3: count(s::required(row, "volume_yd3")?, "volume_yd3")?,
            audit,
        });
    }
    Ok(Input { route_segments, evidence, supplied_audits })
}

fn reference(pour: &str, load: &str, alternative: &str) -> Json {
    Json::obj(vec![("pour", Json::str(pour)), ("load", Json::str(load)), ("alternative", Json::str(alternative))])
}

fn key(value: &q::CandidateKey) -> Json {
    Json::obj(vec![
        ("pour", Json::str(&value.pour)),
        ("load", Json::str(&value.load)),
        ("route", Json::str(&value.route)),
        ("truck", Json::str(&value.truck)),
        ("batch_us", Json::Str(value.batch.0.to_string())),
        ("added_site_hold_us", Json::Str(value.added_hold.0.to_string())),
    ])
}

fn refusal(value: Option<RefusalCode>) -> Json {
    value.map_or(Json::Null, |code| Json::Str(code.to_string()))
}

fn findings(values: &[Finding]) -> Json {
    Json::Arr(
        values
            .iter()
            .map(|finding| {
                Json::obj(vec![
                    ("code", Json::str(finding.code)),
                    ("constraint", finding.constraint.as_ref().map_or(Json::Null, |id| Json::str(id))),
                    ("detail", Json::str(&finding.detail)),
                ])
            })
            .collect(),
    )
}

fn candidate(
    value: &q::CandidateResult,
    supplied: &BTreeMap<q::CandidateKey, Json>,
    digest: &str,
) -> Result<Json, CliError> {
    let audit = if let Some(report) = &value.audit {
        let source = supplied.get(&value.key).ok_or_else(|| {
            CliError::domain(RefusalCode::InfeasibleAction, "candidate audit lost its original supplied input")
        })?;
        audit_cli::render_audit(source, digest, report)
    } else {
        Json::Null
    };
    let error = value.audit_error.as_ref().map_or(Json::Null, |error| {
        Json::obj(vec![
            ("refusal", Json::Str(error.refusal_code().to_string())),
            ("detail", Json::Str(error.to_string())),
        ])
    });
    Ok(Json::obj(vec![
        ("identity", reference(&value.key.pour, &value.key.load, &value.alternative)),
        ("candidate", key(&value.key)),
        ("requested_volume_yd3", Json::Str(value.requested_volume_yd3.to_string())),
        ("supplied_volume_yd3", value.supplied_volume_yd3.map_or(Json::Null, |volume| Json::Str(volume.to_string()))),
        ("depart_us", Json::Str(value.departure.0.to_string())),
        ("arrive_site_us", Json::Str(value.arrival.0.to_string())),
        ("load_admitted", Json::Bool(value.load_admitted)),
        ("load_refusal", refusal(value.load_refusal)),
        ("ticket_admitted", Json::Bool(value.ticket_admitted)),
        ("ticket_refusal", refusal(value.ticket_refusal)),
        ("admitted", Json::Bool(value.admitted)),
        ("refusal", refusal(value.refusal)),
        ("findings", findings(&value.findings)),
        ("audit", audit),
        ("audit_error", error),
    ]))
}

/// Qualify every generated candidate, retaining load results even when its ticket also refuses.
pub(super) fn qualify(
    expanded: Expanded,
    tickets: BTreeMap<String, tickets::Ticket>,
    doc: &Json,
    digest: &str,
) -> Result<(Expanded, tickets::Summary, Json), CliError> {
    let input = read(doc)?;
    let (expanded, report) = q::qualify(expanded, tickets, input.route_segments, input.evidence)?;
    let candidates = report
        .candidates
        .iter()
        .map(|value| candidate(value, &input.supplied_audits, digest))
        .collect::<Result<Vec<_>, _>>()?;
    let output = Json::obj(vec![
        ("evaluation", Json::str("CompletedAudit")),
        ("scope", Json::str("SuppliedCandidateMeasurementsAndRules")),
        ("permission_to_release", Json::Bool(false)),
        ("audit_digest_scope", Json::str("ContainingDispatchInputFile")),
        ("generated", Json::Str(report.candidates.len().to_string())),
        ("load_admitted", Json::Str(report.load_admitted.to_string())),
        ("load_withheld", Json::Str(report.load_withheld.to_string())),
        ("ticket_admitted", Json::Str(report.tickets.admitted.to_string())),
        ("admitted", Json::Str(report.admitted.to_string())),
        ("withheld", Json::Str(report.withheld.to_string())),
        ("candidates", Json::Arr(candidates)),
        ("supplied", doc.clone()),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok((expanded, report.tickets, output))
}

/// Add a stable identity reference to each selected trip without relying on filtered vector indices.
pub(super) fn link_schedule(mut schedule: Json) -> Json {
    if let Json::Arr(pours) = &mut schedule {
        for pour in pours {
            let Some(Json::Str(pour_id)) = pour.get("pour") else { continue };
            let pour_id = pour_id.clone();
            let Json::Obj(fields) = pour else { continue };
            let Some((_, Json::Arr(trips))) = fields.iter_mut().find(|(name, _)| name.as_str() == "trips") else {
                continue;
            };
            for trip in trips {
                let (Some(Json::Str(load)), Some(Json::Str(alternative))) = (trip.get("load"), trip.get("alternative"))
                else {
                    continue;
                };
                let audit_ref = reference(&pour_id, load, alternative);
                if let Json::Obj(fields) = trip {
                    fields.push(("load_audit_ref".into(), audit_ref));
                }
            }
        }
    }
    schedule
}
