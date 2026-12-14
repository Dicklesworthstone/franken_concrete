//! Actual driver occupancy and HOS admission composed with the ticket/load-qualified executor.

use super::{CliError, Json, JsonDocument, VerbOutput, execution_load_limits, instant, s, simulation, string};
use crate::app::driver_clocks as clock_cli;
use fconc_core::blake3::hash_domain;
use fconc_core::dispatch::simulation::drivers::{Assignment, Check, Driver, EvidenceSet, Stage, State};
use fconc_core::dispatch::simulation::{LoadKey, simulate_with_drivers};
use fconc_core::time::ConcreteTime as Time;
use fconc_core::units::Rational;
use std::collections::BTreeMap;

pub(super) const INPUT_SCHEMA: &str = "fconc.dispatch.simulate.driver-qualified.v1";
const OUTPUT_SCHEMA: &str = "fconc.dispatch.simulate.driver-qualified.report.v1";
pub(super) const CONDUCT_SCOPE: &str = "TimingCapacitySuppliedDischargeTermsLoadLimitsAndActualDriverHours";
const LIMITATION: &str = "Supplied Sim observed initial duty records and explicit staffed-on-duty continuation, not authenticated driver records. No future planned rest is promoted to execution. Initial future short-haul return/release declarations are excluded; independently established ordinary rules remain available. Nominal next-driving predictions exclude future realized delays and outages. Active driving excursions are retained in observed clocks, not retrospectively prevented. Refused return driving leaves truck, driver and any material at the actual site; no relief driver, rest policy or custody handoff is invented. No intrastate rule discovery, source authentication or operational release authority.";

fn radius(value: &Json, name: &str) -> Result<Option<Rational>, CliError> {
    match s::required(value, name)? {
        Json::Null => Ok(None),
        value => s::rational(value, name).map(Some),
    }
}

fn evidence(value: &Json) -> Result<EvidenceSet, CliError> {
    s::object(value, "driver-qualified simulation", &["schema", "simulation", "driver_clocks", "driver_assignments"])?;
    if string(value, "schema")? != INPUT_SCHEMA {
        return Err(CliError::usage(format!("expected {INPUT_SCHEMA}")));
    }
    let mut drivers = Vec::new();
    for row in s::array(s::required(value, "driver_clocks")?, "driver_clocks")? {
        s::object(row, "staffed driver", &["history", "staffed_until_us", "standby_max_air_miles", "evidence"])?;
        drivers.push(Driver {
            history: clock_cli::parse_input(s::required(row, "history")?)?,
            staffed_until: instant(row, "staffed_until_us")?,
            standby_max_air_miles: radius(row, "standby_max_air_miles")?,
            evidence: string(row, "evidence")?,
        });
    }
    let mut assignments = BTreeMap::new();
    for row in s::array(s::required(value, "driver_assignments")?, "driver_assignments")? {
        s::object(
            row,
            "actual driver assignment",
            &["pour", "load", "driver", "truck", "route", "max_air_miles", "evidence"],
        )?;
        let key = LoadKey { pour: string(row, "pour")?, load: string(row, "load")? };
        let assignment = Assignment {
            driver: string(row, "driver")?,
            truck: string(row, "truck")?,
            route: string(row, "route")?,
            max_air_miles: radius(row, "max_air_miles")?,
            evidence: string(row, "evidence")?,
        };
        if assignments.insert(key, assignment).is_some() {
            return Err(CliError::usage("duplicate driver assignment for one original pour/load"));
        }
    }
    Ok(EvidenceSet { drivers, assignments })
}

pub(super) struct Prepared {
    pub(super) load_qualified: execution_load_limits::Prepared,
    pub(super) drivers: EvidenceSet,
}

pub(super) fn prepare(value: &Json, digest: &str) -> Result<Prepared, CliError> {
    let drivers = evidence(value)?;
    let load_qualified = execution_load_limits::prepare(s::required(value, "simulation")?, digest)?;
    Ok(Prepared { load_qualified, drivers })
}

fn number(value: impl ToString) -> Json {
    Json::Str(value.to_string())
}

fn rational(value: Option<Rational>) -> Json {
    value.map_or(Json::Null, |value| {
        Json::obj(vec![("numerator", number(value.numerator())), ("denominator", number(value.denominator()))])
    })
}

fn instants(values: &[Time]) -> Json {
    Json::Arr(values.iter().map(|at| number(at.0)).collect())
}

fn declarations(evidence: &EvidenceSet) -> Json {
    let mut entries: Vec<_> = evidence.drivers.iter().collect();
    entries.sort_by(|left, right| left.history.driver.cmp(&right.history.driver));
    Json::Arr(
        entries
            .into_iter()
            .map(|entry| {
                Json::obj(vec![
                    ("history", clock_cli::serialize_clock(&entry.history)),
                    ("staffed_until_us", number(entry.staffed_until.0)),
                    ("standby_max_air_miles", rational(entry.standby_max_air_miles)),
                    ("evidence", Json::str(&entry.evidence)),
                ])
            })
            .collect(),
    )
}

fn assignments(evidence: &EvidenceSet) -> Json {
    Json::Arr(
        evidence
            .assignments
            .iter()
            .map(|(key, binding)| {
                Json::obj(vec![
                    ("pour", Json::str(&key.pour)),
                    ("load", Json::str(&key.load)),
                    ("driver", Json::str(&binding.driver)),
                    ("truck", Json::str(&binding.truck)),
                    ("route", Json::str(&binding.route)),
                    ("max_air_miles", rational(binding.max_air_miles)),
                    ("evidence", Json::str(&binding.evidence)),
                ])
            })
            .collect(),
    )
}

fn check(value: &Check) -> Json {
    let clock = value.clock.as_ref().map_or(Json::Null, clock_cli::serialize_clock);
    let audit = value.audit.as_ref().map_or(Json::Null, |audit| {
        let mut audit =
            clock_cli::render_audit(&clock, "", "ContainingDispatchInputFileAndCanonicalExecutionResult", audit);
        if let Json::Obj(fields) = &mut audit {
            fields.retain(|(name, _)| name != "input_digest");
        }
        audit
    });
    Json::obj(vec![
        ("pour", Json::str(&value.load.pour)),
        ("load", Json::str(&value.load.load)),
        ("driver", value.driver.as_deref().map_or(Json::Null, Json::str)),
        ("truck", Json::str(&value.truck)),
        ("route", Json::str(&value.route)),
        (
            "stage",
            Json::str(match value.stage {
                Stage::Batch => "Batch",
                Stage::Release => "Release",
                Stage::Return => "Return",
            }),
        ),
        ("at_us", number(value.at.0)),
        ("predicted_driving_start_us", number(value.predicted_driving_start.0)),
        ("predicted_driving_end_us", number(value.predicted_driving_end.0)),
        ("source_event", number(value.event_index)),
        ("admitted", Json::Bool(value.admitted)),
        ("refusal", value.refusal.map_or(Json::Null, |code| Json::Str(code.to_string()))),
        ("findings", Json::Arr(value.findings.iter().map(|finding| Json::str(finding)).collect())),
        ("ignored_short_haul_starts_us", instants(&value.ignored_short_haul_starts)),
        ("effective_clock", clock),
        ("audit", audit),
        (
            "audit_error",
            value.audit_error.as_ref().map_or(Json::Null, |error| {
                Json::obj(vec![("refusal", Json::Str(error.code.to_string())), ("detail", Json::str(&error.detail))])
            }),
        ),
    ])
}

fn state(value: &State) -> Json {
    Json::obj(vec![
        ("driver", Json::str(&value.driver)),
        (
            "occupied_by",
            value.occupied_by.as_ref().map_or(Json::Null, |key| {
                Json::obj(vec![("pour", Json::str(&key.pour)), ("load", Json::str(&key.load))])
            }),
        ),
        ("observed_clock", clock_cli::serialize_clock(&value.observed_clock)),
        ("ignored_short_haul_starts_us", instants(&value.ignored_short_haul_starts)),
    ])
}

pub(super) fn execution_fields(
    mut execution: Vec<(&'static str, Json)>,
    evidence: &EvidenceSet,
    checks: &[Check],
    states: &[State],
) -> Vec<(&'static str, Json)> {
    execution.iter_mut().find(|(name, _)| *name == "conduct_scope").expect("load-qualified scope").1 =
        Json::str(CONDUCT_SCOPE);
    execution.extend([
        ("driver_execution_model", Json::str("ObservedPhaseDutiesWithStaffedOnDutyContinuation")),
        ("driver_prediction", Json::str("NominalNextDrivingLegWithoutFutureRealizedDisruptions")),
        ("driver_audit_digest_scope", Json::str("ContainingDispatchInputFileAndCanonicalExecutionResult")),
        ("driver_clocks", declarations(evidence)),
        ("driver_assignments", assignments(evidence)),
        ("driver_checks", Json::Arr(checks.iter().map(check).collect())),
        ("driver_states", Json::Arr(states.iter().map(state).collect())),
    ]);
    execution
}

pub(super) fn run_input(input: s::ScenarioInput) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let Prepared { load_qualified: prepared, drivers: evidence } = prepare(&input.value, &input.digest.to_hex())?;
    let route = prepared.ticketed.simulation;
    let report = simulate_with_drivers(
        &route.expanded,
        &route.selection,
        &route.scenario,
        &prepared.ticketed.tickets,
        &prepared.evidence,
        &evidence,
    )?;
    let physical = &report.load_qualified.ticketed.physical;
    let degraded = simulation::degraded(physical.stop).or(if route.planning_limited {
        Some("The dispatch planner reached its search budget; results describe only its selected execution.")
    } else {
        None
    });
    let execution = execution_fields(
        execution_load_limits::execution_fields(
            physical,
            &route.strategy,
            &prepared.ticketed.tickets,
            &report.load_qualified.ticketed.checks,
            &prepared.evidence,
            &prepared.supplied,
            &report.load_qualified.checks,
        ),
        &evidence,
        &report.checks,
        &report.drivers,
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
    fields.push(("limitation", Json::str(LIMITATION)));
    Ok((VerbOutput::DispatchSimulate(JsonDocument(Json::obj(fields))), degraded))
}
