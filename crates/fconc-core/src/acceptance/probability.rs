//! Exact acceptance probabilities and minimum means for supplied finite joint test-series laws.
//!
//! A path contains the whole series, so dependence and overlapping windows are never replaced by marginal
//! probabilities. Positive rational path weights define the supplied law itself; they are not empirical
//! frequencies, fitted distributions or sealed-world truth. Every test position must have zero expected
//! offset before a location parameter can be called a mean. No distributional extrapolation is performed.

use super::protocol::individual_test_threshold;
use super::{
    AcceptanceComparisonScope, AcceptanceError, AcceptanceMix, CalculationMode, CementEquivalent,
    CementResponseAssumption, ComparisonAt, FcrResult, MatchedAcceptanceComparison, Psi, compare_at_acceptance,
};
use crate::ids::{ClaimId, MixVersionId};
use crate::refusal::RefusalCode;
use crate::time::ConcreteTime;
use crate::units::exact::Rational;
use std::collections::{BTreeMap, BTreeSet};

/// Maximum number of positive-weight paths in one supplied law.
pub const MAX_JOINT_PATHS: usize = 1024;
/// Maximum number of chronological test positions in one supplied law.
pub const MAX_SERIES_TESTS: usize = 128;
/// Maximum number of path/test offsets per law; both individual dimensions are checked as well.
pub const MAX_PATH_TEST_VALUES: usize = 32768;

/// One atom of a complete supplied joint law, rather than independently sampled marginal observations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointTestPath {
    /// Unique nonblank path label within its law.
    pub id: String,
    /// Strictly positive exact probability. All path probabilities must sum exactly to one.
    pub probability: Rational,
    /// Signed psi offsets at the law's chronological sample times, relative to a common proposed mean.
    pub offsets_psi: Vec<Rational>,
}

/// A complete finite probability law for one mix's whole series.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiniteJointLaw {
    /// Supplied law identity, not a statistical calibration or admission record.
    pub id: String,
    /// Mix version to which this law is explicitly attached.
    pub mix_version: MixVersionId,
    /// Caller-supplied assumption reference, never authenticated by this calculation.
    pub evidence: ClaimId,
    /// Strictly increasing sample times inside the comparison's common population/time support.
    pub sampled_at: Vec<ConcreteTime>,
    /// Positive-weight complete paths. Their order does not affect the result.
    pub paths: Vec<JointTestPath>,
}

/// One candidate with separate documented conduct-floor evidence and supplied probability assumptions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RiskMix {
    /// Existing documented record and acceptance scope.
    pub mix: AcceptanceMix,
    /// Assumed joint behavior of the whole test series.
    pub law: FiniteJointLaw,
}

/// Common target and two fully scoped supplied-law candidates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RiskMatchRequest {
    /// Reference mix and law.
    pub reference: RiskMix,
    /// Candidate mix and law.
    pub candidate: RiskMix,
    /// Strictly positive target probability, at most one, for every criterion to hold over the series.
    pub target_probability: Rational,
    /// Optional common response and price assumptions, applied to the matched mean difference.
    pub cement_response: Option<CementResponseAssumption>,
}

/// Exact critical mean of a whole path, preserving both criterion types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointPathThreshold {
    /// Original path label.
    pub id: String,
    /// Original probability; never normalized or reweighted.
    pub probability: Rational,
    /// Lowest mean at which every individual test meets its threshold.
    pub individual_mean_psi: Rational,
    /// Lowest mean at which every overlapping three-test mean meets f′c; absent for fewer than three tests.
    pub rolling_mean_psi: Option<Rational>,
    /// Maximum of the applicable individual and rolling thresholds.
    pub required_mean_psi: Rational,
}

/// Exact probabilities of whole-series mathematical events, conditional on a supplied law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeriesProbabilities {
    /// Every individual and every applicable overlapping three-test inequality holds.
    pub all_criteria: Rational,
    /// At least one individual-test deficiency occurs.
    pub any_individual_deficiency: Rational,
    /// At least one three-test trend nonconformance occurs.
    pub any_trend_nonconformance: Rational,
    /// Both kinds of trigger occur in the same series; prevents treating the events as disjoint.
    pub both_trigger_types: Rational,
}

/// Exact dependence diagnostics from the complete supplied law, not independent-unit counts or calibration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointDependence {
    /// Per-position offset variances in psi squared; every per-position expected offset was checked as zero.
    pub offset_variances_psi2: Vec<Rational>,
    /// Variance of the arithmetic average of all test offsets, retaining their dependence.
    pub variance_of_series_average_psi2: Rational,
    /// Average covariance over distinct position pairs; absent for a one-test series.
    pub average_pair_covariance_psi2: Option<Rational>,
    /// Average pairwise correlation only when all marginal variances are equal and strictly positive.
    /// This scalar does not assert exchangeability or replace the full joint law in the risk calculation.
    pub average_pair_correlation: Option<Rational>,
    /// Common marginal variance divided by the variance of the series average, when both are positive.
    /// It is a model variance-equivalent test count, never a count of independent calibration units.
    pub effective_test_count: Option<Rational>,
}

/// Why an exact lower bound is active at the chosen mean; ties retain every binding reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiskBinding {
    /// Existing documented required-average-strength conduct floor.
    DocumentedFloor,
    /// Weighted critical-mean quantile for the requested probability.
    ProbabilityTarget,
    /// Every positive-probability path must represent nonnegative physical test strengths.
    NonnegativeStrengthSupport,
}

/// Minimum admissible mean and independently inspectable finite-law threshold arithmetic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiniteRiskTarget {
    /// Canonical documented-floor calculation; truth-law variability never replaces the documented s.
    pub documented: FcrResult,
    /// Weighted critical-mean quantile before imposing conduct and physical-support lower bounds.
    pub probability_quantile_psi: Rational,
    /// Probability strictly below that quantile; it is less than the requested target.
    pub probability_below_quantile: Rational,
    /// Probability at the quantile, including all tied paths; it meets or exceeds the target.
    pub probability_at_quantile: Rational,
    /// Minimum mean for all supplied path strengths to be nonnegative, independent of the risk target.
    pub minimum_physical_mean: Psi,
    /// Maximum of the probability quantile, documented floor and physical-support bound.
    pub required_mean: Psi,
    /// Exact event probabilities at the chosen mean; a finite law can overshoot the target.
    pub probabilities: SeriesProbabilities,
    /// Probability in excess of the requested target, shown rather than described as exact equality.
    pub target_overshoot: Rational,
    /// Probabilities at the documented floor, or absent if that mean would imply negative physical strengths.
    pub probabilities_at_documented_floor: Option<SeriesProbabilities>,
    /// All lower bounds that attain the selected mean.
    pub binding: Vec<RiskBinding>,
    /// Computed from complete paths, not from an independence approximation.
    pub dependence: JointDependence,
    /// Exact thresholds in stable path-label order, sufficient to inspect the weighted quantile calculation.
    pub path_thresholds: Vec<JointPathThreshold>,
}

/// A common minimum probability target, retaining each side's actual achieved probability separately.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchedRiskComparison {
    /// Common scope and both original conduct-floor calculations. Its cement field is absent by design.
    pub floor_comparison: MatchedAcceptanceComparison,
    /// Requested minimum probability under each supplied law.
    pub target_probability: Rational,
    /// Reference's minimum mean under its own supplied dependence.
    pub reference: FiniteRiskTarget,
    /// Candidate's minimum mean under its own supplied dependence.
    pub candidate: FiniteRiskTarget,
    /// Signed reference-minus-candidate mean reduction; no clipping of adverse changes.
    pub required_mean_reduction_psi: Rational,
    /// Optional equivalent quantities using the common supplied response, not actual savings.
    pub cement: Option<CementEquivalent>,
}

fn r(value: i128) -> Rational {
    Rational::from_integer(value)
}

fn unmatched(detail: &'static str) -> AcceptanceError {
    AcceptanceError::new(RefusalCode::MixChangeUnmatched, detail)
}

fn valid_label(label: &str) -> bool {
    !label.trim().is_empty() && label.len() <= 128
}

struct LawAnalysis {
    thresholds: Vec<JointPathThreshold>,
    physical_minimum: Rational,
    dependence: JointDependence,
}

fn analyse_law(law: &FiniteJointLaw, mix: &AcceptanceMix) -> Result<LawAnalysis, AcceptanceError> {
    let count = law.sampled_at.len();
    if count == 0
        || count > MAX_SERIES_TESTS
        || law.paths.is_empty()
        || law.paths.len() > MAX_JOINT_PATHS
        || law.paths.len().checked_mul(count).is_none_or(|size| size > MAX_PATH_TEST_VALUES)
    {
        return Err(unmatched("finite law exceeds the nonempty path/test size limits"));
    }
    if !valid_label(&law.id) || law.mix_version != mix.version {
        return Err(unmatched("a named finite law must be attached to its supplied mix version"));
    }
    let AcceptanceComparisonScope { support, specified_strength, .. } = &mix.scope;
    if law.sampled_at.windows(2).any(|pair| pair[0] >= pair[1])
        || law.sampled_at.iter().any(|time| *time < support.start || *time >= support.end)
    {
        return Err(unmatched("sample times must increase strictly inside the common half-open support"));
    }
    let n = r(i128::try_from(count).map_err(|_| unmatched("test count cannot be represented exactly"))?);
    let individual_floor = individual_test_threshold(*specified_strength)?;
    let mut labels = BTreeSet::new();
    let mut ordered: Vec<_> = law.paths.iter().collect();
    ordered.sort_by(|a, b| a.id.cmp(&b.id));
    let mut total_probability = r(0);
    let mut means = vec![r(0); count];
    let mut variances = vec![r(0); count];
    let mut average_variance = r(0);
    let mut physical_minimum = r(0);
    let mut thresholds = Vec::with_capacity(law.paths.len());
    for path in ordered {
        if !valid_label(&path.id) || !labels.insert(path.id.clone()) || path.offsets_psi.len() != count {
            return Err(unmatched("paths need unique labels and one offset per chronological test position"));
        }
        if path.probability <= r(0) || path.probability > r(1) {
            return Err(unmatched("path probabilities must be strictly positive and at most one"));
        }
        total_probability = total_probability.checked_add(path.probability)?;
        let mut individual = None;
        let mut rolling = None;
        let mut series_average = r(0);
        for (index, offset) in path.offsets_psi.iter().copied().enumerate() {
            let weighted = path.probability.checked_mul(offset)?;
            means[index] = means[index].checked_add(weighted)?;
            variances[index] = variances[index].checked_add(weighted.checked_mul(offset)?)?;
            series_average = series_average.checked_add(offset.checked_div(n)?)?;
            physical_minimum = physical_minimum.max(offset.checked_neg()?);
            let bound = individual_floor.checked_sub(offset)?;
            individual = Some(individual.map_or(bound, |previous: Rational| previous.max(bound)));
            if index >= 2 {
                let window = &path.offsets_psi[index - 2..=index];
                let average = window[0].checked_add(window[1])?.checked_add(window[2])?.checked_div(r(3))?;
                let bound = specified_strength.value().checked_sub(average)?;
                rolling = Some(rolling.map_or(bound, |previous: Rational| previous.max(bound)));
            }
        }
        average_variance =
            average_variance.checked_add(path.probability.checked_mul(series_average)?.checked_mul(series_average)?)?;
        let individual = individual.ok_or_else(|| unmatched("a path has no test positions"))?;
        thresholds.push(JointPathThreshold {
            id: path.id.clone(),
            probability: path.probability,
            individual_mean_psi: individual,
            rolling_mean_psi: rolling,
            required_mean_psi: rolling.map_or(individual, |bound| individual.max(bound)),
        });
    }
    if total_probability != r(1) {
        return Err(unmatched(
            "finite-law probabilities must sum exactly to one; automatic normalization is forbidden",
        ));
    }
    if means.iter().any(|mean| *mean != r(0)) {
        return Err(unmatched(
            "every test position must have exactly zero expected offset before the optimizer may report a mean",
        ));
    }
    let variance_sum = variances.iter().try_fold(r(0), |sum, value| sum.checked_add(*value))?;
    let pair_covariance = if count > 1 {
        Some(
            average_variance
                .checked_mul(n)?
                .checked_mul(n)?
                .checked_sub(variance_sum)?
                .checked_div(n.checked_mul(n.checked_sub(r(1))?)?)?,
        )
    } else {
        None
    };
    let common_variance = variances[0];
    let homoscedastic = common_variance > r(0) && variances.iter().all(|variance| *variance == common_variance);
    let pair_correlation = if homoscedastic {
        pair_covariance.map(|covariance| covariance.checked_div(common_variance)).transpose()?
    } else {
        None
    };
    let effective_count = if homoscedastic && average_variance > r(0) {
        Some(common_variance.checked_div(average_variance)?)
    } else {
        None
    };
    Ok(LawAnalysis {
        thresholds,
        physical_minimum,
        dependence: JointDependence {
            offset_variances_psi2: variances,
            variance_of_series_average_psi2: average_variance,
            average_pair_covariance_psi2: pair_covariance,
            average_pair_correlation: pair_correlation,
            effective_test_count: effective_count,
        },
    })
}

fn probabilities(paths: &[JointPathThreshold], mean: Rational) -> Result<SeriesProbabilities, AcceptanceError> {
    let mut result = SeriesProbabilities {
        all_criteria: r(0),
        any_individual_deficiency: r(0),
        any_trend_nonconformance: r(0),
        both_trigger_types: r(0),
    };
    for path in paths {
        let single = path.individual_mean_psi > mean;
        let trend = path.rolling_mean_psi.is_some_and(|threshold| threshold > mean);
        if !single && !trend {
            result.all_criteria = result.all_criteria.checked_add(path.probability)?;
        }
        if single {
            result.any_individual_deficiency = result.any_individual_deficiency.checked_add(path.probability)?;
        }
        if trend {
            result.any_trend_nonconformance = result.any_trend_nonconformance.checked_add(path.probability)?;
        }
        if single && trend {
            result.both_trigger_types = result.both_trigger_types.checked_add(path.probability)?;
        }
    }
    Ok(result)
}

fn target(
    analysis: LawAnalysis,
    documented: FcrResult,
    probability: Rational,
) -> Result<FiniteRiskTarget, AcceptanceError> {
    let mut distribution = BTreeMap::new();
    for path in &analysis.thresholds {
        let mass = distribution.entry(path.required_mean_psi).or_insert(r(0));
        *mass = mass.checked_add(path.probability)?;
    }
    let mut cumulative = r(0);
    let mut quantile = None;
    for (mean, mass) in distribution {
        let below = cumulative;
        cumulative = cumulative.checked_add(mass)?;
        if cumulative >= probability {
            quantile = Some((mean, below, cumulative));
            break;
        }
    }
    let (quantile, below, at) =
        quantile.ok_or_else(|| unmatched("the finite law does not cover the requested probability"))?;
    let floor = documented.required_average().value();
    let selected = floor.max(quantile).max(analysis.physical_minimum);
    let result = probabilities(&analysis.thresholds, selected)?;
    let at_floor =
        if floor >= analysis.physical_minimum { Some(probabilities(&analysis.thresholds, floor)?) } else { None };
    let mut binding = Vec::new();
    for (bound, reason) in [
        (floor, RiskBinding::DocumentedFloor),
        (quantile, RiskBinding::ProbabilityTarget),
        (analysis.physical_minimum, RiskBinding::NonnegativeStrengthSupport),
    ] {
        if selected == bound {
            binding.push(reason);
        }
    }
    Ok(FiniteRiskTarget {
        documented,
        probability_quantile_psi: quantile,
        probability_below_quantile: below,
        probability_at_quantile: at,
        minimum_physical_mean: Psi::new(analysis.physical_minimum)?,
        required_mean: Psi::new(selected)?,
        probabilities: result,
        target_overshoot: result.all_criteria.checked_sub(probability)?,
        probabilities_at_documented_floor: at_floor,
        binding,
        dependence: analysis.dependence,
        path_thresholds: analysis.thresholds,
    })
}

/// Matches the minimum whole-series acceptance probability under two explicitly supplied finite joint laws.
///
/// Uses the existing matched-scope and documented-record checks, then computes a weighted critical-mean
/// quantile for all individual and all overlapping three-test criteria. A finite law can overshoot a target;
/// the actual probabilities are retained separately and are never described as necessarily equal. No paths
/// are discarded, no independence is imposed, no mean-only comparison is admitted, and no Monte Carlo or
/// calibration claim is made. Non-Sim use refuses 401; invalid or incompatible laws refuse 111; exact numeric
/// overflow refuses 172 without returning a partial estimate.
pub fn match_acceptance_risk(
    request: &RiskMatchRequest,
    mode: CalculationMode,
) -> Result<MatchedRiskComparison, AcceptanceError> {
    mode.require_sim()?;
    if request.target_probability <= r(0) || request.target_probability > r(1) {
        return Err(unmatched("target acceptance probability must be greater than zero and at most one"));
    }
    let floors =
        compare_at_acceptance(&request.reference.mix, &request.candidate.mix, ComparisonAt::Acceptance, None, mode)?;
    // Check both dimensions before sorting or comparing supplied path collections.
    let reference_analysis = analyse_law(&request.reference.law, &request.reference.mix)?;
    let candidate_analysis = analyse_law(&request.candidate.law, &request.candidate.mix)?;
    if request.reference.law.sampled_at != request.candidate.law.sampled_at {
        return Err(unmatched("risk matching requires identical series length and chronological sampling cadence"));
    }
    if request.reference.law.id == request.candidate.law.id {
        let left = &request.reference.law;
        let right = &request.candidate.law;
        let mut left_paths: Vec<_> = left.paths.iter().collect();
        let mut right_paths: Vec<_> = right.paths.iter().collect();
        left_paths.sort_by(|a, b| a.id.cmp(&b.id));
        right_paths.sort_by(|a, b| a.id.cmp(&b.id));
        if left.mix_version != right.mix_version || left.evidence != right.evidence || left_paths != right_paths {
            return Err(unmatched(
                "one finite-law identity cannot carry contradictory mix versions, paths or probabilities",
            ));
        }
    }
    let reference = target(reference_analysis, floors.reference(), request.target_probability)?;
    let candidate = target(candidate_analysis, floors.candidate(), request.target_probability)?;
    let reduction = reference.required_mean.value().checked_sub(candidate.required_mean.value())?;
    let cement = request.cement_response.map(|assumption| assumption.equivalent(reduction)).transpose()?;
    Ok(MatchedRiskComparison {
        floor_comparison: floors,
        target_probability: request.target_probability,
        reference,
        candidate,
        required_mean_reduction_psi: reduction,
        cement,
    })
}
