//! Strict registered plans and separately dated specimen observations.

use super::CliError;
use crate::app::scenario::{array, integer, object, rational, required, text};
use fconc_core::acceptance::{
    AcceptanceProtocol, CalculationMode, Cure, InvalidationReason, InvalidationRecord, ProtocolSpec, Psi, SeriesKey,
    SpecimenAssignment, SpecimenDisposition, SpecimenPopulation, SpecimenResult, SpecimenRole, SpecimenSize, TestPlan,
    TestPlanSpec, season::SeasonRequest,
};
use fconc_core::gaterec::json::Json;
use fconc_core::ids::{
    Claim, ExternalDetermination, GraphEdition, Id, IdKind, IdMint, Lab, Mix, Project, Protocol, RuleEdition, Sample,
    Specimen, Test,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, Span};
use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, CliError>;

pub(super) struct Parsed {
    pub request: SeasonRequest,
    pub ids: LocalIds,
    pub identity_map: Json,
}

pub(super) struct LocalIds {
    mint: IdMint,
    names: BTreeMap<(String, String), u128>,
}

impl LocalIds {
    fn new() -> Result<Self> {
        Ok(Self { mint: IdMint::new(731)?, names: BTreeMap::new() })
    }

    fn named<K: IdKind>(&mut self, value: &Json, context: &str) -> Result<Id<K>> {
        let label = text(value, context)?;
        if label.trim().is_empty() || label.len() > 128 {
            return Err(CliError::usage(format!("{context} needs 1 to 128 bytes and cannot be blank")));
        }
        let key = (K::NAME.to_owned(), label.to_owned());
        if let Some(raw) = self.names.get(&key) {
            return Ok(Id::from_persisted_bytes(raw.to_le_bytes())?);
        }
        let id = self.mint.mint::<K>()?;
        self.names.insert(key, id.raw());
        Ok(id)
    }

    pub(super) fn label<K: IdKind>(&self, id: Id<K>) -> String {
        self.names
            .iter()
            .find(|((kind, _), raw)| kind == K::NAME && **raw == id.raw())
            .map(|((_, label), _)| label.clone())
            .unwrap_or_else(|| id.to_string())
    }

    pub(super) fn mapping(&self) -> Json {
        Json::Arr(
            self.names
                .iter()
                .map(|((kind, label), raw)| {
                    Json::obj(vec![
                        ("kind", Json::str(kind)),
                        ("label", Json::str(label)),
                        ("synthetic_id", Json::Str(format!("{kind}:{raw:032x}"))),
                    ])
                })
                .collect(),
        )
    }
}

fn micros(value: &Json, name: &str) -> Result<i64> {
    i64::try_from(integer(value, name)?)
        .map_err(|_| CliError::domain(RefusalCode::TimeOverflow, format!("{name} exceeds signed i64 microseconds")))
}

fn instant(source: &Json, name: &str) -> Result<ConcreteTime> {
    Ok(ConcreteTime::from_micros(micros(required(source, name)?, name)?))
}

fn reason(value: &Json) -> Result<InvalidationReason> {
    match text(value, "invalidation reason")? {
        "DamagedSpecimen" => Ok(InvalidationReason::DamagedSpecimen),
        "MalformedSpecimen" => Ok(InvalidationReason::MalformedSpecimen),
        "ProcedureDeviation" => Ok(InvalidationReason::ProcedureDeviation),
        _ => Err(CliError::usage("unsupported pre-registered invalidation reason")),
    }
}

fn role(value: &Json) -> Result<SpecimenRole> {
    match text(value, "specimen role")? {
        "Acceptance" => Ok(SpecimenRole::Acceptance),
        "Reserve" => Ok(SpecimenRole::Reserve),
        "Contingency" => Ok(SpecimenRole::Contingency),
        "Companion" => Ok(SpecimenRole::Companion),
        _ => Err(CliError::usage("specimen role must be Acceptance, Reserve, Contingency or Companion")),
    }
}

fn protocol(value: &Json, ids: &mut LocalIds) -> Result<AcceptanceProtocol> {
    object(
        value,
        "protocol",
        &[
            "id",
            "version",
            "criterion",
            "graph",
            "approval",
            "project",
            "family",
            "specified_psi",
            "test_age_us",
            "age_tolerance_us",
            "reporting_lag_us",
            "specimen",
            "lab",
            "method",
            "invalidation_reasons",
            "pinned_at_us",
        ],
    )?;
    let size = match text(required(value, "specimen")?, "specimen")? {
        "6x12" => SpecimenSize::Cyl6x12,
        "4x8" => SpecimenSize::Cyl4x8,
        _ => return Err(CliError::usage("specimen must be 6x12 or 4x8")),
    };
    let version = u16::try_from(integer(required(value, "version")?, "protocol.version")?)
        .map_err(|_| CliError::usage("protocol.version must fit u16"))?;
    Ok(AcceptanceProtocol::pin(
        ProtocolSpec {
            id: ids.named::<Protocol>(required(value, "id")?, "protocol.id")?,
            version,
            criterion: ids.named::<RuleEdition>(required(value, "criterion")?, "criterion")?,
            graph: ids.named::<GraphEdition>(required(value, "graph")?, "graph")?,
            approval: ids.named::<ExternalDetermination>(required(value, "approval")?, "approval")?,
            series: SeriesKey {
                project: ids.named::<Project>(required(value, "project")?, "project")?,
                family: ids.named::<Mix>(required(value, "family")?, "family")?,
                specified_strength: Psi::new(rational(required(value, "specified_psi")?, "specified_psi")?.into())?,
            },
            test_age: Span::from_micros(micros(required(value, "test_age_us")?, "test_age_us")?),
            age_tolerance: Span::from_micros(micros(required(value, "age_tolerance_us")?, "age_tolerance_us")?),
            reporting_lag: Span::from_micros(micros(required(value, "reporting_lag_us")?, "reporting_lag_us")?),
            population: SpecimenPopulation {
                size,
                cure: Cure::StandardCured,
                lab: ids.named::<Lab>(required(value, "lab")?, "lab")?,
                method: ids.named::<RuleEdition>(required(value, "method")?, "method")?,
            },
            invalidation_reasons: array(required(value, "invalidation_reasons")?, "invalidation_reasons")?
                .iter()
                .map(reason)
                .collect::<Result<Vec<_>>>()?,
            pinned_at: instant(value, "pinned_at_us")?,
        },
        CalculationMode::Sim,
    )?)
}

pub(super) fn parse(value: &Json) -> Result<Parsed> {
    object(
        value,
        "quality season",
        &["schema", "protocol", "season_start_us", "season_end_us", "as_of_us", "roster", "reports"],
    )?;
    if text(required(value, "schema")?, "schema")? != "FMT-QUALITY-SEASON-1" {
        return Err(CliError::usage("quality season requires FMT-QUALITY-SEASON-1"));
    }
    let mut ids = LocalIds::new()?;
    let protocol = protocol(required(value, "protocol")?, &mut ids)?;
    let rows = array(required(value, "roster")?, "roster")?;
    // Mint complete plan identities before any result is read. Report availability cannot renumber a plan.
    let mut ordered =
        rows.iter().map(|row| Ok((text(required(row, "test")?, "test")?, row))).collect::<Result<Vec<_>>>()?;
    ordered.sort_by(|a, b| a.0.cmp(b.0));
    let mut roster = Vec::new();
    let mut by_label = BTreeMap::new();
    for (label, row) in ordered {
        object(
            row,
            "roster entry",
            &["test", "sample", "first_contact_at_us", "sampled_at_us", "registered_at_us", "assignments"],
        )?;
        let test = ids.named::<Test>(required(row, "test")?, "test")?;
        let sample = ids.named::<Sample>(required(row, "sample")?, "sample")?;
        let mut assignment_rows = array(required(row, "assignments")?, "assignments")?
            .iter()
            .map(|row| Ok((text(required(row, "specimen")?, "specimen")?, row)))
            .collect::<Result<Vec<_>>>()?;
        assignment_rows.sort_by(|a, b| a.0.cmp(b.0));
        let mut assignments = Vec::new();
        for (_, assignment) in assignment_rows {
            object(assignment, "assignment", &["specimen", "role", "age_us"])?;
            assignments.push(SpecimenAssignment {
                specimen: ids.named::<Specimen>(required(assignment, "specimen")?, "specimen")?,
                age: Span::from_micros(micros(required(assignment, "age_us")?, "age_us")?),
                role: role(required(assignment, "role")?)?,
                population: protocol.spec().population,
            });
        }
        let plan = TestPlan::register(
            &protocol,
            TestPlanSpec {
                test,
                sample,
                assignments,
                first_contact_at: instant(row, "first_contact_at_us")?,
                sampled_at: instant(row, "sampled_at_us")?,
                registered_at: instant(row, "registered_at_us")?,
            },
        )?;
        if by_label.insert(label.to_owned(), plan.clone()).is_some() {
            return Err(CliError::domain(RefusalCode::AcceptanceSeriesBroken, "a roster test is repeated"));
        }
        roster.push(plan);
    }
    let identity_map = ids.mapping();
    let mut reports = Vec::new();
    for report in array(required(value, "reports")?, "reports")? {
        object(report, "report", &["test", "specimens"])?;
        let label = text(required(report, "test")?, "report.test")?;
        let plan = by_label.get(label).ok_or_else(|| {
            CliError::domain(
                RefusalCode::TestPlanUnregistered,
                "report.test is absent from the complete registered roster",
            )
        })?;
        let mut results = Vec::new();
        for result in array(required(report, "specimens")?, "reported specimens")? {
            object(
                result,
                "specimen result",
                &["specimen", "broken_at_us", "reported_at_us", "strength_psi", "invalidation"],
            )?;
            let specimen = ids.named::<Specimen>(required(result, "specimen")?, "reported specimen")?;
            let disposition = match (result.get("strength_psi"), result.get("invalidation")) {
                (Some(strength), None) => {
                    SpecimenDisposition::Measured(Psi::new(rational(strength, "strength_psi")?.into())?)
                }
                (None, Some(invalidation)) => {
                    object(invalidation, "invalidation", &["reason", "evidence", "determination"])?;
                    SpecimenDisposition::Invalidated(InvalidationRecord {
                        specimen,
                        protocol: protocol.spec().id,
                        reason: reason(required(invalidation, "reason")?)?,
                        evidence: ids.named::<Claim>(required(invalidation, "evidence")?, "invalidation.evidence")?,
                        determination: ids.named::<ExternalDetermination>(
                            required(invalidation, "determination")?,
                            "invalidation.determination",
                        )?,
                    })
                }
                _ => {
                    return Err(CliError::usage("each specimen result needs exactly one strength_psi or invalidation"));
                }
            };
            results.push(SpecimenResult {
                specimen,
                disposition,
                broken_at: instant(result, "broken_at_us")?,
                reported_at: instant(result, "reported_at_us")?,
            });
        }
        results.sort_by_key(|result| result.specimen);
        reports.push(plan.assemble(results)?);
    }
    Ok(Parsed {
        request: SeasonRequest {
            protocol,
            roster,
            reports,
            season_start: instant(value, "season_start_us")?,
            season_end: instant(value, "season_end_us")?,
            as_of: instant(value, "as_of_us")?,
        },
        ids,
        identity_map,
    })
}
