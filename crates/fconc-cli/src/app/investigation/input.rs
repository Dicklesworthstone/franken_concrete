//! Strict decoding of one hypothetical, individually deficient test and its ordered case events.

use super::CliError;
use crate::app::scenario::{array, integer, object, rational, required, text};
use fconc_core::acceptance::{
    AcceptanceProtocol, Branch, CalculationMode, CoreAssessment, CoreDisposition, CoreObservation, Cure,
    ElementEvidence, FollowUpDisposition, InvestigationScope, ProtocolSpec, Psi, ScopedDetermination, SeriesKey,
    SpecimenAssignment, SpecimenDisposition, SpecimenPopulation, SpecimenResult, SpecimenRole, SpecimenSize,
    StrengthInvestigation, StructuralFinding, TestPlan, TestPlanSpec, ValidityFinding,
};
use fconc_core::gaterec::json::Json;
use fconc_core::ids::{
    Claim, Element, ExternalDetermination, GraphEdition, Id, IdKind, IdMint, Lab, Mix, Project, Protocol, RuleEdition,
    Sample, Specimen, Test,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::Rational;
use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, CliError>;

/// File-local aliases map only to freshly minted synthetic IDs, never imported real identities.
pub(super) struct LocalIds {
    mint: IdMint,
    names: BTreeMap<(String, String), u128>,
}

impl LocalIds {
    pub(super) fn new() -> Result<Self> {
        Ok(Self { mint: IdMint::new(730)?, names: BTreeMap::new() })
    }

    fn named<K: IdKind>(&mut self, value: &Json, context: &str) -> Result<Id<K>> {
        let label = text(value, context)?;
        if label.trim().is_empty() || label.len() > 128 {
            return Err(CliError::usage(format!("{context} must have 1 to 128 bytes and cannot be blank")));
        }
        let key = (K::NAME.to_owned(), label.to_owned());
        if let Some(raw) = self.names.get(&key) {
            // The entry was minted here, with its kind retained in the map key.
            return Ok(Id::from_persisted_bytes(raw.to_le_bytes())?);
        }
        let id = self.mint.mint::<K>()?;
        self.names.insert(key, id.raw());
        Ok(id)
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

fn version(value: &Json) -> Result<u16> {
    u16::try_from(integer(value, "protocol version")?).map_err(|_| CliError::usage("protocol version must fit u16"))
}

fn age(value: &Json) -> Result<Span> {
    let micros = rational(value, "age_days")?.checked_mul(Rational::from_integer(86_400_000_000))?;
    if micros.denominator() != 1 {
        return Err(CliError::domain(
            RefusalCode::AgeNotProtocolAge,
            "age_days must have whole-microsecond resolution",
        ));
    }
    let micros = i64::try_from(micros.numerator())
        .map_err(|_| CliError::domain(RefusalCode::TimeOverflow, "age_days exceeds the time representation"))?;
    Ok(Span::from_micros(micros))
}

pub(super) fn open(value: &Json, ids: &mut LocalIds) -> Result<StrengthInvestigation> {
    object(value, "investigation scenario", &["schema", "protocol", "test", "events"])?;
    if text(required(value, "schema")?, "schema")? != "FMT-QUALITY-INVESTIGATION-1" {
        return Err(CliError::usage("unsupported quality investigation scenario schema"));
    }
    let p = required(value, "protocol")?;
    object(p, "protocol", &["label", "version", "graph", "specified_psi", "age_days", "specimen"])?;
    let size = match text(required(p, "specimen")?, "specimen")? {
        "6x12" => SpecimenSize::Cyl6x12,
        "4x8" => SpecimenSize::Cyl4x8,
        _ => return Err(CliError::usage("specimen must be 6x12 or 4x8")),
    };
    let protocol = AcceptanceProtocol::pin(
        ProtocolSpec {
            id: ids.named::<Protocol>(required(p, "label")?, "protocol label")?,
            version: version(required(p, "version")?)?,
            criterion: ids.mint.mint::<RuleEdition>()?,
            graph: ids.named::<GraphEdition>(required(p, "graph")?, "graph label")?,
            approval: ids.mint.mint::<ExternalDetermination>()?,
            series: SeriesKey {
                project: ids.mint.mint::<Project>()?,
                family: ids.mint.mint::<Mix>()?,
                specified_strength: Psi::new(rational(required(p, "specified_psi")?, "specified_psi")?.into())?,
            },
            test_age: age(required(p, "age_days")?)?,
            age_tolerance: Span::from_micros(0),
            reporting_lag: Span::from_micros(0),
            population: SpecimenPopulation {
                size,
                cure: Cure::StandardCured,
                lab: ids.mint.mint::<Lab>()?,
                method: ids.mint.mint::<RuleEdition>()?,
            },
            invalidation_reasons: Vec::new(),
            pinned_at: ConcreteTime::EPOCH,
        },
        CalculationMode::Sim,
    )?;
    let test = required(value, "test")?;
    object(test, "test", &["label", "element", "age_days", "specimens"])?;
    let sampled_at = ConcreteTime::from_micros(1);
    let broken_at = sampled_at.checked_add(age(required(test, "age_days")?)?)?;
    let mut assignments = Vec::new();
    let mut observations = Vec::new();
    for specimen in array(required(test, "specimens")?, "specimens")? {
        object(specimen, "acceptance specimen", &["label", "strength_psi"])?;
        let id = ids.named::<Specimen>(required(specimen, "label")?, "specimen label")?;
        assignments.push(SpecimenAssignment {
            specimen: id,
            age: protocol.spec().test_age,
            role: SpecimenRole::Acceptance,
            population: protocol.spec().population,
        });
        observations.push(SpecimenResult {
            specimen: id,
            broken_at,
            reported_at: broken_at,
            disposition: SpecimenDisposition::Measured(Psi::new(
                rational(required(specimen, "strength_psi")?, "strength_psi")?.into(),
            )?),
        });
    }
    let plan = TestPlan::register(
        &protocol,
        TestPlanSpec {
            test: ids.named::<Test>(required(test, "label")?, "test label")?,
            sample: ids.mint.mint::<Sample>()?,
            first_contact_at: sampled_at,
            sampled_at,
            registered_at: sampled_at,
            assignments,
        },
    )?;
    let test_result = plan.assemble(observations)?;
    Ok(StrengthInvestigation::open(
        &protocol,
        &test_result,
        ids.named::<Element>(required(test, "element")?, "test element")?,
        CalculationMode::Sim,
    )?)
}

fn scope(value: &Json, ids: &mut LocalIds) -> Result<InvestigationScope> {
    object(value, "determination scope", &["protocol", "version", "graph", "test", "element"])?;
    Ok(InvestigationScope {
        protocol: ids.named::<Protocol>(required(value, "protocol")?, "scope protocol")?,
        protocol_version: version(required(value, "version")?)?,
        graph: ids.named::<GraphEdition>(required(value, "graph")?, "scope graph")?,
        test: ids.named::<Test>(required(value, "test")?, "scope test")?,
        element: ids.named::<Element>(required(value, "element")?, "scope element")?,
    })
}

fn branch(value: &Json) -> Result<Branch> {
    match text(value, "branch")? {
        "ValidityReview" => Ok(Branch::ValidityReview),
        "StructuralCalc" => Ok(Branch::StructuralCalc),
        "ComparativeNdt" => Ok(Branch::ComparativeNdt),
        "Cores" => Ok(Branch::Cores),
        "AdditionalTests" => Ok(Branch::AdditionalTests),
        "Remediation" => Ok(Branch::Remediation),
        "Closure" => Ok(Branch::Closure),
        _ => Err(CliError::usage("branch must name a branch of the individual-deficiency graph")),
    }
}

fn determination(value: &Json, ids: &mut LocalIds) -> Result<Option<ScopedDetermination>> {
    if *value == Json::Null {
        return Ok(None);
    }
    object(value, "determination", &["id", "scope", "branch", "evidence", "rationale"])?;
    let record = ids.named::<ExternalDetermination>(required(value, "id")?, "determination id")?;
    let scope = scope(required(value, "scope")?, ids)?;
    let branch = branch(required(value, "branch")?)?;
    let mut evidence = Vec::new();
    for claim in array(required(value, "evidence")?, "determination evidence")? {
        evidence.push(ids.named::<Claim>(claim, "evidence label")?);
    }
    let rationale = text(required(value, "rationale")?, "rationale")?;
    if rationale.len() > 4096 {
        return Err(CliError::usage("determination rationale exceeds 4096 bytes"));
    }
    Ok(Some(ScopedDetermination::record(record, scope, branch, evidence, rationale.to_owned())?))
}

fn element_evidence(value: &Json, ids: &mut LocalIds) -> Result<ElementEvidence> {
    object(value, "element evidence", &["element", "claim"])?;
    Ok(ElementEvidence {
        element: ids.named::<Element>(required(value, "element")?, "evidence element")?,
        claim: ids.named::<Claim>(required(value, "claim")?, "evidence claim")?,
    })
}

fn core_disposition(value: &Json) -> Result<CoreDisposition> {
    match text(value, "core disposition")? {
        "NoFurtherAction" => Ok(CoreDisposition::NoFurtherAction),
        "AdditionalTestsRequired" => Ok(CoreDisposition::AdditionalTestsRequired),
        "RemediationRequired" => Ok(CoreDisposition::RemediationRequired),
        _ => Err(CliError::usage(
            "core disposition must be NoFurtherAction, AdditionalTestsRequired or RemediationRequired",
        )),
    }
}

fn follow_up(value: &Json) -> Result<FollowUpDisposition> {
    match text(value, "additional-testing disposition")? {
        "NoFurtherAction" => Ok(FollowUpDisposition::NoFurtherAction),
        "RemediationRequired" => Ok(FollowUpDisposition::RemediationRequired),
        _ => Err(CliError::usage("additional-testing disposition must be NoFurtherAction or RemediationRequired")),
    }
}

pub(super) fn apply(case: &mut StrengthInvestigation, value: &Json, ids: &mut LocalIds) -> Result<&'static str> {
    let action = text(required(value, "action")?, "event action")?;
    match action {
        "validity" => {
            object(value, "validity event", &["action", "finding", "determination"])?;
            let finding = match text(required(value, "finding")?, "validity finding")? {
                "LowStrengthConfirmed" => ValidityFinding::LowStrengthConfirmed,
                "TestInvalidated" => ValidityFinding::TestInvalidated,
                _ => return Err(CliError::usage("validity finding must be LowStrengthConfirmed or TestInvalidated")),
            };
            case.record_validity(finding, determination(required(value, "determination")?, ids)?)?;
            Ok("validity")
        }
        "structural" => {
            object(value, "structural event", &["action", "finding", "evidence", "determination"])?;
            let finding = match text(required(value, "finding")?, "structural finding")? {
                "AdequacyNotSignificantlyReduced" => StructuralFinding::AdequacyNotSignificantlyReduced,
                "SignificantlyReduced" => StructuralFinding::SignificantlyReduced,
                _ => {
                    return Err(CliError::usage(
                        "structural finding must be AdequacyNotSignificantlyReduced or SignificantlyReduced",
                    ));
                }
            };
            case.record_structural(
                finding,
                element_evidence(required(value, "evidence")?, ids)?,
                determination(required(value, "determination")?, ids)?,
            )?;
            Ok("structural")
        }
        "ndt" => {
            object(value, "ndt event", &["action", "evidence", "determination"])?;
            case.record_comparative_ndt(
                element_evidence(required(value, "evidence")?, ids)?,
                determination(required(value, "determination")?, ids)?,
            )?;
            Ok("ndt")
        }
        "cores" => {
            object(value, "cores event", &["action", "cores", "disposition", "determination"])?;
            let values = array(required(value, "cores")?, "cores")?;
            if values.len() != 3 {
                return Err(CliError::domain(
                    RefusalCode::TestAssemblyInvalid,
                    "exactly three in-place cores are required",
                ));
            }
            let mut observations = Vec::with_capacity(3);
            for core in values {
                object(core, "core", &["specimen", "strength_psi", "evidence"])?;
                observations.push(CoreObservation {
                    specimen: ids.named::<Specimen>(required(core, "specimen")?, "core specimen")?,
                    strength: Psi::new(rational(required(core, "strength_psi")?, "core strength_psi")?.into())?,
                    evidence: ids.named::<Claim>(required(core, "evidence")?, "core evidence")?,
                });
            }
            let cores: [CoreObservation; 3] = observations.try_into().expect("checked three-core count");
            let assessment =
                CoreAssessment::evaluate(case.scope(), case.specified_strength(), cores, CalculationMode::Sim)?;
            case.record_cores(
                assessment,
                core_disposition(required(value, "disposition")?)?,
                determination(required(value, "determination")?, ids)?,
            )?;
            Ok("cores")
        }
        "additional_tests" => {
            object(value, "additional-tests event", &["action", "disposition", "evidence", "determination"])?;
            case.record_additional_tests(
                follow_up(required(value, "disposition")?)?,
                element_evidence(required(value, "evidence")?, ids)?,
                determination(required(value, "determination")?, ids)?,
            )?;
            Ok("additional_tests")
        }
        "remediation" => {
            object(value, "remediation event", &["action", "evidence", "determination"])?;
            case.record_remediation(
                element_evidence(required(value, "evidence")?, ids)?,
                determination(required(value, "determination")?, ids)?,
            )?;
            Ok("remediation")
        }
        "skip" => {
            object(value, "skip event", &["action", "branch"])?;
            case.skip(branch(required(value, "branch")?)?)?;
            Ok("skip")
        }
        "close" => {
            object(value, "close event", &["action", "determination"])?;
            case.close(determination(required(value, "determination")?, ids)?)?;
            Ok("close")
        }
        _ => Err(CliError::usage(format!("unsupported investigation action {action:?}"))),
    }
}
