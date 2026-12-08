//! Bind supplied complete driver clocks to the same joint schedule checked by every planner.
use super::{CliError, Json, TripIdentity, count, instant, rows, s, string, window};
use crate::app::driver_clocks as audit_cli;
use fconc_core::dispatch::{Instance, Selection, drivers as q, load_limits::CandidateKey, replan, routes::Expanded};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::Span;
use std::collections::BTreeMap;

const LIMITATION: &str = "Supplied Sim driver identities, contiguous duty histories, fixed future work and rest, staffed availability, candidate assignments and geodesic radii only. Candidate assignability establishes an explicit binding; new work additionally needs covered availability, while rolling history retains verified assignments; hours of service are evaluated on each complete selected driver timeline. Fixed future driving must already pass its independent baseline audit; a proposed trip cannot repair missing exception support for that fixed work. Original bindings remain visible even when ticket, measured-load or return-custody checks remove their candidates. No inferred rest, driver substitution, authentication of records or legal applicability, or operational release is established. Historical continuity is stated separately by the containing rolling replay.";

pub(super) struct Prepared {
    constraint: Constraint,
    digest: String,
    supplied: Json,
    links: BTreeMap<TripIdentity, (String, bool)>,
    bindings: BTreeMap<TripIdentity, q::Assignment>,
}

enum Constraint {
    Snapshot(q::Prepared),
    Rolling(q::rolling::Prepared),
}

impl Constraint {
    fn baseline(&self) -> &[q::DriverAudit] {
        match self {
            Self::Snapshot(value) => value.baseline(),
            Self::Rolling(value) => value.baseline(),
        }
    }

    fn candidates(&self) -> &[q::CandidateBinding] {
        match self {
            Self::Snapshot(value) => value.candidates(),
            Self::Rolling(value) => value.candidates(),
        }
    }
}

pub(super) use q::rolling::History;

fn invalid(detail: impl Into<String>) -> CliError {
    CliError::domain(RefusalCode::InfeasibleAction, detail)
}

fn number(value: impl ToString) -> Json {
    Json::Str(value.to_string())
}

fn refusal(value: Option<RefusalCode>) -> Json {
    value.map_or(Json::Null, |code| Json::Str(code.to_string()))
}

fn driver_ref(driver: &str) -> Json {
    Json::obj(vec![("driver", Json::str(driver))])
}

fn reference(pour: &str, load: &str, alternative: &str) -> Json {
    Json::obj(vec![("pour", Json::str(pour)), ("load", Json::str(load)), ("alternative", Json::str(alternative))])
}

fn key(value: &CandidateKey) -> Json {
    Json::obj(vec![
        ("pour", Json::str(&value.pour)),
        ("load", Json::str(&value.load)),
        ("route", Json::str(&value.route)),
        ("truck", Json::str(&value.truck)),
        ("batch_us", number(value.batch.0)),
        ("added_site_hold_us", number(value.added_hold.0)),
    ])
}

fn candidate_key(row: &Json) -> Result<CandidateKey, CliError> {
    let hold = i64::try_from(count(s::required(row, "added_site_hold_us")?, "added_site_hold_us")?)
        .map_err(|_| CliError::usage("added_site_hold_us must fit i64 microseconds"))?;
    Ok(CandidateKey {
        pour: string(row, "pour")?,
        load: string(row, "load")?,
        route: string(row, "route")?,
        truck: string(row, "truck")?,
        batch: instant(row, "batch_us")?,
        added_hold: Span(hold),
    })
}

fn driver_plan(row: &Json) -> Result<q::DriverPlan, CliError> {
    s::object(row, "driver clock and staffed availability", &["clock", "available"])?;
    Ok(q::DriverPlan {
        clock: audit_cli::parse_input(s::required(row, "clock")?)?,
        available: rows(row, "available", |span| {
            s::object(span, "staffed availability", &["start_us", "end_us"])?;
            window(span, "start_us", "end_us")
        })?,
    })
}

fn assignment(row: &Json) -> Result<q::Assignment, CliError> {
    s::object(
        row,
        "candidate driver assignment",
        &["pour", "load", "route", "truck", "batch_us", "added_site_hold_us", "driver", "max_air_miles", "evidence"],
    )?;
    let max_air_miles = match s::required(row, "max_air_miles")? {
        Json::Null => None,
        value => Some(s::rational(value, "max_air_miles")?),
    };
    Ok(q::Assignment {
        key: candidate_key(row)?,
        driver: string(row, "driver")?,
        max_air_miles,
        evidence: string(row, "evidence")?,
    })
}

/// Bind the original candidate universe before any independent qualifier removes alternatives.
pub(super) fn prepare(expanded: &Expanded, doc: &Json, digest: &str) -> Result<Prepared, CliError> {
    prepare_with_history(expanded, doc, digest, None)
}

pub(super) fn prepare_with_history(
    expanded: &Expanded,
    doc: &Json,
    digest: &str,
    history: Option<&History>,
) -> Result<Prepared, CliError> {
    let plans = rows(doc, "driver_clocks", driver_plan)?;
    let assignments = rows(doc, "driver_assignments", assignment)?;
    let declared: BTreeMap<_, _> = assignments.iter().map(|a| (a.key.clone(), a.clone())).collect();
    let constraint = match history {
        None => Constraint::Snapshot(q::prepare(expanded, plans, assignments)?),
        Some(previous) => Constraint::Rolling(q::rolling::prepare(expanded, plans, assignments, previous)?),
    };
    let links = constraint
        .candidates()
        .iter()
        .filter_map(|candidate| {
            candidate.driver.as_ref().map(|driver| {
                (
                    (candidate.key.pour.clone(), candidate.key.load.clone(), candidate.alternative.clone()),
                    (driver.clone(), candidate.assignable),
                )
            })
        })
        .collect();
    let bindings = constraint
        .candidates()
        .iter()
        .filter_map(|candidate| {
            declared.get(&candidate.key).map(|binding| {
                (
                    (candidate.key.pour.clone(), candidate.key.load.clone(), candidate.alternative.clone()),
                    binding.clone(),
                )
            })
        })
        .collect();
    let supplied = Json::obj(vec![
        ("driver_clocks", s::required(doc, "driver_clocks")?.clone()),
        ("driver_assignments", s::required(doc, "driver_assignments")?.clone()),
    ]);
    Ok(Prepared { constraint, digest: digest.to_owned(), supplied, links, bindings })
}

fn driver_audit(value: &q::DriverAudit, digest: &str) -> Result<Json, CliError> {
    if value.clock.driver != value.audit.driver
        || value.clock.as_of != value.audit.as_of
        || *value.clock.coverage.end() != value.audit.evaluated_through
    {
        return Err(invalid("driver audit lost its exact evaluated chronology"));
    }
    let supplied = audit_cli::serialize_clock(&value.clock);
    Ok(audit_cli::render_audit(&supplied, digest, "ContainingDispatchInputFile", &value.audit))
}

fn candidate(value: &q::CandidateBinding) -> Json {
    Json::obj(vec![
        ("identity", reference(&value.key.pour, &value.key.load, &value.alternative)),
        ("candidate", key(&value.key)),
        ("driver", value.driver.as_ref().map_or(Json::Null, |driver| Json::str(driver))),
        ("assignable", Json::Bool(value.assignable)),
        ("refusal", refusal(value.refusal)),
        ("reasons", Json::Arr(value.reasons.iter().map(|reason| Json::str(reason)).collect())),
    ])
}

/// Report binding coverage separately from the nonmonotonic joint hours-of-service calculation.
pub(super) fn summary(value: &Prepared) -> Result<Json, CliError> {
    let candidates = value.constraint.candidates();
    let assignable = candidates.iter().filter(|candidate| candidate.assignable).count();
    Ok(Json::obj(vec![
        ("evaluation", Json::str("CompletedDriverBindingAudit")),
        ("scope", Json::str("SuppliedDriverClocksAndCandidateBindings")),
        ("permission_to_release", Json::Bool(false)),
        ("input_digest", Json::str(&value.digest)),
        ("input_digest_scope", Json::str("ContainingDispatchInputFile")),
        ("binding_scope", Json::str("OriginalRoutedCandidatesBeforeTicketLoadAndCustodyFilters")),
        (
            "binding_interpretation",
            Json::str(if matches!(&value.constraint, Constraint::Rolling(_)) {
                "VerifiedRetainedAssignmentOrDeclaredDriverWithCoveredNewAvailability"
            } else {
                "DeclaredDriverAndCoveredOnDutyAvailabilityOnly"
            }),
        ),
        ("hos_scope", Json::str("CompleteSelectedSchedule")),
        ("generated", number(candidates.len())),
        ("assignable", number(assignable)),
        ("withheld", number(candidates.len() - assignable)),
        ("candidates", Json::Arr(candidates.iter().map(candidate).collect())),
        (
            "baseline_drivers",
            Json::Arr(
                value
                    .constraint
                    .baseline()
                    .iter()
                    .map(|driver| driver_audit(driver, &value.digest))
                    .collect::<Result<_, _>>()?,
            ),
        ),
        ("supplied", value.supplied.clone()),
        ("limitation", Json::str(LIMITATION)),
    ]))
}

/// Retain the reconstructed chronology, its complete audit, and every stable selected assignment.
pub(super) fn selection_audit(value: &Prepared, input: &Instance, selection: &Selection) -> Result<Json, CliError> {
    let Constraint::Snapshot(constraint) = &value.constraint else {
        return Err(invalid("rolling driver audits require the private replan checkpoint"));
    };
    render_selection(&constraint.audit_selection(input, selection)?, &value.digest, false)
}

fn render_selection(report: &q::SelectionAudit, digest: &str, rolling: bool) -> Result<Json, CliError> {
    let assignments = report
        .assignments
        .iter()
        .map(|assignment| {
            Json::obj(vec![
                ("identity", reference(&assignment.key.pour, &assignment.key.load, &assignment.alternative)),
                ("candidate", key(&assignment.key)),
                ("driver", Json::str(&assignment.driver)),
                ("evidence", Json::str(&assignment.evidence)),
                ("driver_audit_ref", driver_ref(&assignment.driver)),
            ])
        })
        .collect();
    Ok(Json::obj(vec![
        ("evaluation", Json::str("CompletedSelectedDriverAudit")),
        (
            "scope",
            Json::str(if rolling {
                "SuppliedRetainedAndSelectedDriverTimeline"
            } else {
                "SuppliedCompleteSelectedDriverTimeline"
            }),
        ),
        ("permission_to_release", Json::Bool(false)),
        ("admissible", Json::Bool(report.admissible)),
        ("admission_refusal", refusal(report.refusal)),
        (
            "drivers",
            Json::Arr(report.drivers.iter().map(|driver| driver_audit(driver, digest)).collect::<Result<_, _>>()?),
        ),
        ("assignments", Json::Arr(assignments)),
        ("conflicts", Json::Arr(report.conflicts.iter().map(|detail| Json::str(detail)).collect())),
        ("limitation", Json::str(LIMITATION)),
    ]))
}

pub(super) fn plan(value: &Prepared, input: &Instance) -> Result<fconc_core::dispatch::Report, CliError> {
    let Constraint::Snapshot(constraint) = &value.constraint else {
        return Err(invalid("rolling driver snapshots require dispatch replan"));
    };
    Ok(constraint.plan(input)?)
}

pub(super) fn start(value: &Prepared, input: &Instance, selection: &Selection) -> Result<History, CliError> {
    let Constraint::Snapshot(constraint) = &value.constraint else {
        return Err(invalid("driver history must start from an initial qualified snapshot"));
    };
    Ok(History::start(constraint, input, selection)?)
}

pub(super) fn rolling_constraint(value: &Prepared) -> Result<&dyn replan::ReplanConstraint, CliError> {
    match &value.constraint {
        Constraint::Rolling(constraint) => Ok(constraint),
        Constraint::Snapshot(_) => Err(invalid("rolling driver snapshot lost its verified history")),
    }
}

pub(super) fn report_audit(value: &Prepared, report: &replan::Report) -> Result<Json, CliError> {
    match &value.constraint {
        Constraint::Rolling(constraint) => render_selection(&constraint.audit_report(report)?, &value.digest, true),
        Constraint::Snapshot(_) => Err(invalid("rolling driver audit lost its verified history")),
    }
}

pub(super) fn advance(value: &Prepared, report: &replan::Report) -> Result<History, CliError> {
    match &value.constraint {
        Constraint::Rolling(constraint) => Ok(constraint.advance(report)?),
        Constraint::Snapshot(_) => Err(invalid("rolling driver checkpoint lost its verified history")),
    }
}

pub(super) fn binding<'a>(value: &'a Prepared, key: &TripIdentity) -> Option<&'a q::Assignment> {
    value.bindings.get(key)
}

/// Resolve selected driver links by original natural identity, never a filtered array position.
pub(super) fn link_schedule(value: &Prepared, mut schedule: Json) -> Result<Json, CliError> {
    let Json::Arr(pours) = &mut schedule else {
        return Err(invalid("driver-linked schedule must contain its ordered pours"));
    };
    for pour in pours {
        let pour_id = string(pour, "pour")?;
        let Json::Obj(fields) = pour else {
            return Err(invalid("driver-linked schedule contains a malformed pour"));
        };
        let Some((_, Json::Arr(trips))) = fields.iter_mut().find(|(name, _)| name == "trips") else {
            continue;
        };
        for trip in trips {
            let identity = (pour_id.clone(), string(trip, "load")?, string(trip, "alternative")?);
            let (driver, assignable) =
                value.links.get(&identity).ok_or_else(|| invalid("selected trip lost its original driver binding"))?;
            if !assignable {
                return Err(invalid("selected trip has no fully covered driver availability"));
            }
            if trip.get("driver").is_some() || trip.get("driver_audit_ref").is_some() {
                return Err(invalid("selected trip repeats its driver identity or audit reference"));
            }
            let Json::Obj(fields) = trip else {
                return Err(invalid("driver-linked schedule contains a malformed trip"));
            };
            fields.push(("driver".into(), Json::str(driver)));
            fields.push(("driver_audit_ref".into(), driver_ref(driver)));
        }
    }
    Ok(schedule)
}
