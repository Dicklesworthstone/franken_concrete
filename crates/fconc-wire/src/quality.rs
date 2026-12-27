//! Lossless views of the canonical simulation-only quality calculations.

use crate::Json;
use fconc_core::acceptance::{
    AcceptanceProtocol, Applicability, Branch, CriterionResult, Cure, FcrBranch, FcrRecord, FcrResult,
    InvalidationReason, ObligationNode, ObligationState, Psi, QualityTrigger, SpecimenSize, TrendEpisode,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::exact::Rational;

/// Lossless rational components; no rounded display number participates in a decision.
#[must_use]
pub fn rational(value: Rational, unit: &str) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.numerator().to_string())),
        ("denominator", Json::Str(value.denominator().to_string())),
        ("unit", Json::str(unit)),
    ])
}

/// Decode only a canonical, bounded exact integer string (ADR-SURF-06).
pub fn exact_integer(value: &Json) -> Result<i128, RefusalCode> {
    match value {
        Json::Str(text) => fconc_core::units::wire::parse_exact(text).map_err(|error| error.code),
        _ => Err(RefusalCode::NonCanonicalExactInteger),
    }
}

/// A normalized rational in an explicitly expected unit.
pub fn decode_rational(value: &Json, expected_unit: &str) -> Result<Rational, RefusalCode> {
    let Json::Obj(fields) = value else {
        return Err(RefusalCode::NonCanonicalExactInteger);
    };
    if fields.len() != 3 || value.keys().iter().any(|key| !["numerator", "denominator", "unit"].contains(key)) {
        return Err(RefusalCode::NonCanonicalExactInteger);
    }
    if value.get("unit") != Some(&Json::str(expected_unit)) {
        return Err(RefusalCode::BasisMismatch);
    }
    let num = exact_integer(value.get("numerator").ok_or(RefusalCode::NonCanonicalExactInteger)?)?;
    let den = exact_integer(value.get("denominator").ok_or(RefusalCode::NonCanonicalExactInteger)?)?;
    let result = Rational::new(num, den).map_err(|error| error.refusal_code())?;
    if den <= 0 || result.numerator() != num || result.denominator() != den {
        return Err(RefusalCode::NonCanonicalExactInteger);
    }
    Ok(result)
}

/// A required-strength calculation and the optional proposed target that was checked.
#[derive(Clone, Debug)]
pub struct FcrOutput {
    /// The immutable canonical calculation.
    pub result: FcrResult,
    /// The explicitly supplied proposed target, if any.
    pub target: Option<Psi>,
}

impl FcrOutput {
    /// Encode every quantity without float conversion or silent rounding.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let result = self.result;
        let basis = match result.basis().record() {
            FcrRecord::Documented { standard_deviation, observations, record } => Json::obj(vec![
                ("kind", Json::str("Documented")),
                ("standard_deviation", rational(standard_deviation.value(), "psi")),
                ("tests", Json::Str(observations.to_string())),
                ("record", Json::Str(record.to_string())),
            ]),
            FcrRecord::NoRecord => Json::obj(vec![("kind", Json::str("NoRecord"))]),
        };
        Json::obj(vec![
            ("scope", Json::str("SimToy")),
            ("maturity", Json::str(result.maturity())),
            ("rule", Json::Str(result.basis().rule().to_string())),
            ("source", Json::str(result.source())),
            ("table_evidence", Json::str(result.source_status())),
            ("specified_strength", rational(result.specified().value(), "psi")),
            ("basis", basis),
            ("k_n", result.sample_factor().map_or(Json::Null, |value| rational(value, "ratio"))),
            ("trend_candidate", result.three_test_average_branch().map_or(Json::Null, |value| rational(value, "psi"))),
            (
                "individual_candidate",
                result.individual_test_branch().map_or(Json::Null, |value| rational(value, "psi")),
            ),
            ("required_strength", rational(result.required_average().value(), "psi")),
            ("margin", rational(result.margin().value(), "psi")),
            (
                "governing",
                Json::str(match result.branch() {
                    FcrBranch::ThreeTestAverage => "ThreeTestAverage",
                    FcrBranch::IndividualTest => "IndividualTest",
                    FcrBranch::Both => "Both",
                    FcrBranch::NoRecord => "NoRecord",
                }),
            ),
            ("target", self.target.map_or(Json::Null, |value| rational(value.value(), "psi"))),
            (
                "target_meets_floor",
                self.target.map_or(Json::Null, |value| Json::Bool(result.check_target(value).is_ok())),
            ),
        ])
    }
}

fn branch_name(branch: Branch) -> &'static str {
    match branch {
        Branch::ProcessCorrection => "ProcessCorrection",
        Branch::ValidityReview => "ValidityReview",
        Branch::StructuralCalc => "StructuralCalc",
        Branch::ComparativeNdt => "ComparativeNdt",
        Branch::Cores => "Cores",
        Branch::AdditionalTests => "AdditionalTests",
        Branch::Remediation => "Remediation",
        Branch::Closure => "Closure",
        Branch::ProtectionAndCuring => "ProtectionAndCuring",
        Branch::ContractReview => "ContractReview",
    }
}

fn obligation(node: &ObligationNode) -> Json {
    let (applicability, reason) = match node.applicability() {
        Applicability::Mandatory => ("Mandatory", Json::Null),
        Applicability::Optional => ("Optional", Json::Null),
        Applicability::Inapplicable { reason } => ("Inapplicable", Json::str(reason)),
    };
    Json::obj(vec![
        ("branch", Json::str(branch_name(node.branch()))),
        ("applicability", Json::str(applicability)),
        ("reason", reason),
        (
            "state",
            Json::str(match node.state() {
                ObligationState::Pending => "Pending",
                ObligationState::Resolved => "Resolved",
                ObligationState::Skipped => "Skipped",
            }),
        ),
        (
            "determination",
            node.determination().map_or(Json::Null, |value| {
                Json::obj(vec![
                    ("record", Json::Str(value.record.to_string())),
                    ("protocol", Json::Str(value.protocol.to_string())),
                    ("branch", Json::str(branch_name(value.branch))),
                ])
            }),
        ),
    ])
}

fn trigger(value: &QualityTrigger) -> Json {
    match value {
        QualityTrigger::StrengthTrendNonconformance { window } => Json::obj(vec![
            ("kind", Json::str("StrengthTrendNonconformance")),
            ("window", Json::Arr(window.iter().map(|id| Json::Str(id.to_string())).collect())),
        ]),
        QualityTrigger::IndividualTestDeficiency { test } => {
            Json::obj(vec![("kind", Json::str("IndividualTestDeficiency")), ("test", Json::Str(test.to_string()))])
        }
        QualityTrigger::FieldCureDeficiency { field, standard } => Json::obj(vec![
            ("kind", Json::str("FieldCureDeficiency")),
            ("field", Json::Str(field.to_string())),
            ("standard", Json::Str(standard.to_string())),
        ]),
        QualityTrigger::TestValidityConcern { test, reason } => Json::obj(vec![
            ("kind", Json::str("TestValidityConcern")),
            ("test", Json::Str(test.to_string())),
            (
                "reason",
                Json::str(match reason {
                    InvalidationReason::DamagedSpecimen => "DamagedSpecimen",
                    InvalidationReason::MalformedSpecimen => "MalformedSpecimen",
                    InvalidationReason::ProcedureDeviation => "ProcedureDeviation",
                }),
            ),
        ]),
        QualityTrigger::ContractSpecificTrigger { clause } => {
            Json::obj(vec![("kind", Json::str("ContractSpecificTrigger")), ("clause", Json::Str(clause.to_string()))])
        }
    }
}

/// What a low test means, in the words of plan §20.7: it calls for steps, and it does not reject the concrete.
pub const LOW_TEST_MEANS: &str = "the code requires steps; the building official judges significance";

/// A criterion evaluation with the immutable protocol that defines its meaning.
#[derive(Clone, Debug)]
pub struct EvaluateOutput {
    /// Explicit toy protocol, without a claim of authority or source adoption.
    pub protocol: AcceptanceProtocol,
    /// Canonical, chronologically ordered mathematical outcomes and initial obligations.
    pub results: Vec<CriterionResult>,
    /// Connected components of overlapping low windows.
    pub trend_episodes: Vec<TrendEpisode>,
}

impl EvaluateOutput {
    /// Encode checks, triggers and obligations without an acceptance or permission verdict.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let protocol = self.protocol.spec();
        let results = self
            .results
            .iter()
            .map(|result| {
                Json::obj(vec![
                    ("test", Json::Str(result.test.to_string())),
                    ("protocol", Json::Str(result.protocol.to_string())),
                    ("test_mean", rational(result.mean.value(), "psi")),
                    ("running_avg3", result.running_avg3.map_or(Json::Null, |value| rational(value.value(), "psi"))),
                    ("single_ok", Json::Bool(result.single_ok)),
                    ("avg_ok", result.avg_ok.map_or(Json::Null, Json::Bool)),
                    ("triggers", Json::Arr(result.triggers.iter().map(trigger).collect())),
                    ("obligations", Json::Arr(result.obligations.iter().map(obligation).collect())),
                    ("what_it_means", if result.triggers.is_empty() { Json::Null } else { Json::str(LOW_TEST_MEANS) }),
                ])
            })
            .collect();
        let episodes = self
            .trend_episodes
            .iter()
            .map(|episode| {
                Json::obj(vec![
                    ("protocol", Json::Str(episode.protocol().to_string())),
                    ("tests", Json::Arr(episode.tests().iter().map(|id| Json::Str(id.to_string())).collect())),
                    (
                        "windows",
                        Json::Arr(
                            episode
                                .windows()
                                .iter()
                                .map(|window| Json::Arr(window.iter().map(|id| Json::Str(id.to_string())).collect()))
                                .collect(),
                        ),
                    ),
                ])
            })
            .collect();
        Json::obj(vec![
            ("scope", Json::str("SimToy")),
            ("rule", Json::str("plan §20.7 / §20.9 (SimToy)")),
            (
                "protocol",
                Json::obj(vec![
                    ("id", Json::Str(protocol.id.to_string())),
                    ("version", Json::Str(protocol.version.to_string())),
                    ("criterion", Json::Str(protocol.criterion.to_string())),
                    ("graph", Json::Str(protocol.graph.to_string())),
                    ("fixture_approval", Json::Str(protocol.approval.to_string())),
                    ("specified_strength", rational(protocol.series.specified_strength.value(), "psi")),
                    ("test_age_us", Json::Str(protocol.test_age.micros().to_string())),
                    ("age_tolerance_us", Json::Str(protocol.age_tolerance.micros().to_string())),
                    (
                        "specimen",
                        Json::str(match protocol.population.size {
                            SpecimenSize::Cyl6x12 => "6x12",
                            SpecimenSize::Cyl4x8 => "4x8",
                        }),
                    ),
                    (
                        "cure",
                        Json::str(match protocol.population.cure {
                            Cure::StandardCured => "Standard",
                            Cure::FieldCured => "Field",
                        }),
                    ),
                ]),
            ),
            ("tests", Json::Arr(results)),
            ("trend_episode_count", Json::Str(self.trend_episodes.len().to_string())),
            ("trend_episodes", Json::Arr(episodes)),
            (
                "limitation",
                Json::str(
                    "Toy arithmetic with synthetic preregistration; no source adoption, authority, structural acceptance, or exposure ledger.",
                ),
            ),
        ])
    }
}
