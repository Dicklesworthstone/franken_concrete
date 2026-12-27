//! Emit a checked incumbent in the normal degraded envelope. Only completed proofs can claim optimality.
use super::{Blend, CliError, Json, JsonDocument, Long, RefusalCode, VerbOutput, draws, exact};
use fconc_core::solver::lp::Incumbent;

pub(super) fn report(
    blend: &Blend,
    point: Incumbent,
    digest: &str,
    year: u16,
    outer: bool,
) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let bound = point
        .lower_bound
        .ok_or_else(|| CliError::domain(RefusalCode::CertificateRejected, "missing raw-mix lower bound"))?;
    let gap = point.cost.checked_sub(bound.value)?;
    let tonnes: Vec<_> = point.point.iter().map(|draw| Long::from(*draw)).collect();
    let fields = vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::str(digest)),
        ("certificate_scope", Json::str(if outer { "ConservativeOuter" } else { "TestedMembers" })),
        ("basis", Json::str("OvenDryMassPercent")),
        ("lsf_convention", Json::str("Uncorrected_2.8S_1.18A_0.65F")),
        ("nominal_usd_year", Json::Str(year.to_string())),
        ("total_dry_t", exact(blend.tonnes)),
        ("solve_status", Json::str("FeasibleIncumbent")),
        ("budget_code", Json::Str(RefusalCode::SolveBudgetExhausted.to_string())),
        ("verified_optimal", Json::Bool(false)),
        ("draws", draws(blend, &tonnes)),
        ("incumbent_cost_usd", exact(point.cost)),
        ("dual_lower_bound_usd", exact(bound.value)),
        ("gap_usd", exact(gap)),
        ("bound_basis", Json::str("Cheapest available inventory for required dry tonnes")),
    ];
    Ok((
        VerbOutput::RawmixSolve(JsonDocument(Json::obj(fields))),
        Some("Pivot budget exhausted with a verified feasible draw and cost lower bound."),
    ))
}
