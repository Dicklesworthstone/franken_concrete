//! Exact whole-series risk matching under supplied finite joint probability laws.

use super::{CliError, Json, JsonDocument, VerbOutput, mix_compare as m, scenario as s};
use fconc_core::acceptance::{
    CalculationMode, FiniteJointLaw, FiniteRiskTarget, JointDependence, JointPathThreshold, JointTestPath,
    MAX_JOINT_PATHS, MAX_PATH_TEST_VALUES, MAX_SERIES_TESTS, RiskBinding, RiskMatchRequest, RiskMix,
    SeriesProbabilities, match_acceptance_risk,
};
use fconc_core::ids::{Claim, MixVersionId};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;

const LIMITATION: &str = "Exact probabilities conditional on the explicitly supplied finite joint laws only. Positive path weights are model assumptions, not empirical frequencies, fitted distributions, calibration units or sealed truth. Every test position has exactly zero expected offset, allowing the optimized location to be called a mean. No independence or normality is imposed, and no behavior outside the listed complete paths is inferred. Both mixes meet the same minimum probability target; finite supports and the documented conduct floors can make their achieved probabilities unequal or above target. The supplied protocol references and records are not authenticated. This Sim calculation issues no acceptance, mix qualification, actual material-savings or operational permission claim.";

fn unmatched(detail: impl Into<String>) -> CliError {
    CliError::domain(RefusalCode::MixChangeUnmatched, detail)
}

fn required<'a>(value: &'a Json, key: &str) -> Result<&'a Json, CliError> {
    value.get(key).ok_or_else(|| unmatched(format!("risk matching requires {key}")))
}

fn law(value: &Json, ids: &mut m::LocalIds) -> Result<FiniteJointLaw, CliError> {
    s::object(value, "joint law", &["id", "mix_version", "evidence", "sampled_at_us", "paths"])?;
    let times = s::array(required(value, "sampled_at_us")?, "sampled_at_us")?;
    let paths = s::array(required(value, "paths")?, "paths")?;
    if times.is_empty()
        || times.len() > MAX_SERIES_TESTS
        || paths.is_empty()
        || paths.len() > MAX_JOINT_PATHS
        || paths.len().checked_mul(times.len()).is_none_or(|size| size > MAX_PATH_TEST_VALUES)
    {
        return Err(unmatched("finite law exceeds its nonempty path/test size limits"));
    }
    let sampled_at = times
        .iter()
        .map(|time| {
            let value = s::integer(time, "sampled_at_us")?;
            Ok(ConcreteTime::from_micros(
                i64::try_from(value)
                    .map_err(|_| CliError::domain(RefusalCode::TimeOverflow, "sample time exceeds i64 microseconds"))?,
            ))
        })
        .collect::<Result<Vec<_>, CliError>>()?;
    let mut parsed = Vec::with_capacity(paths.len());
    for path in paths {
        s::object(path, "joint path", &["id", "probability", "offsets_psi"])?;
        let offsets = s::array(required(path, "offsets_psi")?, "offsets_psi")?;
        if offsets.len() != sampled_at.len() {
            return Err(unmatched("every complete path must contain one offset per sampled_at_us position"));
        }
        parsed.push(JointTestPath {
            id: s::text(required(path, "id")?, "path id")?.to_owned(),
            probability: s::rational(required(path, "probability")?, "path probability")?.into(),
            offsets_psi: offsets
                .iter()
                .map(|offset| s::rational(offset, "test offset psi").map(Into::into))
                .collect::<Result<_, _>>()?,
        });
    }
    Ok(FiniteJointLaw {
        id: s::text(required(value, "id")?, "law id")?.to_owned(),
        mix_version: MixVersionId::from_persisted_digest(s::hash(required(value, "mix_version")?, "law mix_version")?),
        evidence: ids.named::<Claim>(value, "evidence")?,
        sampled_at,
        paths: parsed,
    })
}

fn probabilities(value: SeriesProbabilities) -> Json {
    Json::obj(vec![
        ("all_criteria", m::exact(value.all_criteria)),
        ("any_individual_deficiency", m::exact(value.any_individual_deficiency)),
        ("any_trend_nonconformance", m::exact(value.any_trend_nonconformance)),
        ("both_trigger_types", m::exact(value.both_trigger_types)),
    ])
}

fn dependence(value: &JointDependence) -> Json {
    Json::obj(vec![
        (
            "offset_means_psi",
            Json::Arr(
                value
                    .offset_variances_psi2
                    .iter()
                    .map(|_| m::exact(fconc_core::units::exact::Rational::from_integer(0)))
                    .collect(),
            ),
        ),
        ("offset_variances_psi2", Json::Arr(value.offset_variances_psi2.iter().copied().map(m::exact).collect())),
        ("variance_of_series_average_psi2", m::exact(value.variance_of_series_average_psi2)),
        ("average_pair_covariance_psi2", value.average_pair_covariance_psi2.map_or(Json::Null, m::exact)),
        ("average_pair_correlation", value.average_pair_correlation.map_or(Json::Null, m::exact)),
        ("effective_test_count", value.effective_test_count.map_or(Json::Null, m::exact)),
        ("effective_count_semantics", Json::str("ModelVarianceEquivalentNeverIndependentCalibrationUnits")),
        ("joint_law_replaced_by_correlation", Json::Bool(false)),
    ])
}

fn path(value: &JointPathThreshold) -> Json {
    Json::obj(vec![
        ("id", Json::str(&value.id)),
        ("probability", m::exact(value.probability)),
        ("individual_mean_psi", m::exact(value.individual_mean_psi)),
        ("rolling_mean_psi", value.rolling_mean_psi.map_or(Json::Null, m::exact)),
        ("required_mean_psi", m::exact(value.required_mean_psi)),
    ])
}

fn target(value: &FiniteRiskTarget, mix_input: &Json, law_input: &Json) -> Result<Json, CliError> {
    Ok(Json::obj(vec![
        ("documented_floor", m::calculation(value.documented, mix_input)?),
        ("supplied_joint_law", law_input.clone()),
        ("probability_quantile_psi", m::exact(value.probability_quantile_psi)),
        ("probability_below_quantile", m::exact(value.probability_below_quantile)),
        ("probability_at_quantile", m::exact(value.probability_at_quantile)),
        ("minimum_physical_mean_psi", m::exact(value.minimum_physical_mean.value())),
        ("required_mean_psi", m::exact(value.required_mean.value())),
        ("probabilities", probabilities(value.probabilities)),
        ("target_overshoot", m::exact(value.target_overshoot)),
        (
            "probabilities_at_documented_floor",
            value.probabilities_at_documented_floor.map_or(Json::Null, probabilities),
        ),
        (
            "binding",
            Json::Arr(
                value
                    .binding
                    .iter()
                    .map(|binding| {
                        Json::str(match binding {
                            RiskBinding::DocumentedFloor => "DocumentedFloor",
                            RiskBinding::ProbabilityTarget => "ProbabilityTarget",
                            RiskBinding::NonnegativeStrengthSupport => "NonnegativeStrengthSupport",
                        })
                    })
                    .collect(),
            ),
        ),
        ("dependence", dependence(&value.dependence)),
        ("path_thresholds", Json::Arr(value.path_thresholds.iter().map(path).collect())),
    ]))
}

pub(super) fn match_risk(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let value = &input.value;
    s::object(
        value,
        "risk comparison",
        &[
            "schema",
            "at",
            "target_probability",
            "reference",
            "candidate",
            "reference_law",
            "candidate_law",
            "cement_response",
        ],
    )?;
    if s::text(s::required(value, "schema")?, "schema")? != "fconc.mix.match-risk.v1" {
        return Err(CliError::usage("unsupported finite-law risk comparison schema"));
    }
    if s::text(required(value, "at")?, "at")? != "AcceptanceProbability" {
        return Err(unmatched("risk matching requires at=AcceptanceProbability; mean-only comparisons refuse 111"));
    }
    let reference_input = required(value, "reference")?;
    let candidate_input = required(value, "candidate")?;
    let reference_law = required(value, "reference_law")?;
    let candidate_law = required(value, "candidate_law")?;
    let mut ids = m::LocalIds::new()?;
    let reference = m::mix(reference_input, &mut ids)?;
    let candidate = m::mix(candidate_input, &mut ids)?;
    let response_input = value.get("cement_response");
    let request = RiskMatchRequest {
        reference: RiskMix { mix: reference, law: law(reference_law, &mut ids)? },
        candidate: RiskMix { mix: candidate, law: law(candidate_law, &mut ids)? },
        target_probability: s::rational(required(value, "target_probability")?, "target_probability")?.into(),
        cement_response: m::response(response_input, &mut ids)?,
    };
    let result = match_acceptance_risk(&request, CalculationMode::Sim)?;
    let output = Json::obj(vec![
        ("schema", Json::str("FMT-MIX-MATCH-RISK-OUT-1")),
        ("scope", Json::str("Sim")),
        ("law_scope", Json::str("SuppliedFiniteJointLaw")),
        ("probability_semantics", Json::str("ExactConditionalOnSuppliedLaw")),
        ("matching_rule", Json::str("MinimumMeanAtOrAboveCommonProbability")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("target_probability", m::exact(result.target_probability)),
        ("matched_scope", s::required(reference_input, "scope")?.clone()),
        ("series_test_count", Json::Str(request.reference.law.sampled_at.len().to_string())),
        ("reference", target(&result.reference, reference_input, reference_law)?),
        ("candidate", target(&result.candidate, candidate_input, candidate_law)?),
        (
            "achieved_probabilities_equal",
            Json::Bool(result.reference.probabilities.all_criteria == result.candidate.probabilities.all_criteria),
        ),
        ("difference_direction", Json::str("ReferenceMinusCandidate")),
        ("required_mean_reduction_psi", m::exact(result.required_mean_reduction_psi)),
        ("documented_floor_reduction_psi", m::exact(result.floor_comparison.required_average_reduction_psi())),
        ("cement_equivalent", m::cement(result.cement, response_input)),
        ("empirical_calibration", Json::str("NotAssessed")),
        ("generalizes_to_unlisted_paths", Json::Bool(false)),
        (
            "limits",
            Json::obj(vec![
                ("max_paths_per_law", Json::Str(MAX_JOINT_PATHS.to_string())),
                ("max_tests_per_series", Json::Str(MAX_SERIES_TESTS.to_string())),
                ("max_path_test_values_per_law", Json::Str(MAX_PATH_TEST_VALUES.to_string())),
            ]),
        ),
        ("limitations", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::MixMatchRisk(JsonDocument(output)))
}
