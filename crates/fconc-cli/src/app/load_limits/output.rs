//! Lossless supplied-scope audit output, including every individual bridge rounding receipt.
use super::{Json, limits as l};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::exact::Rational;

const LIMITATION: &str = "Supplied Sim observations, uncertainty envelopes, rule editions, permit references and required-constraint manifest only. Sources and permits are not authenticated, applicable route law is not discovered, and manifest completeness is not established. A compliant arithmetic audit is not permission to release or operate a vehicle.";

fn exact(value: Rational) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.numerator().to_string())),
        ("denominator", Json::Str(value.denominator().to_string())),
    ])
}

fn interval(value: l::Interval) -> Json {
    Json::obj(vec![("lower", exact(value.lower)), ("upper", exact(value.upper))])
}

fn refusal(code: Option<RefusalCode>) -> Json {
    code.map_or(Json::Null, |code| Json::Str(code.to_string()))
}

fn verdict(value: l::Verdict) -> &'static str {
    match value {
        l::Verdict::Compliant => "Compliant",
        l::Verdict::NonCompliant => "NonCompliant",
        l::Verdict::Indeterminate => "Indeterminate",
    }
}

fn kind(value: l::CheckKind) -> &'static str {
    match value {
        l::CheckKind::Bridge => "Bridge",
        l::CheckKind::Axle => "Axle",
        l::CheckKind::Gross => "Gross",
        l::CheckKind::Gvwr => "GVWR",
        l::CheckKind::Posting => "Posting",
        l::CheckKind::Permit => "Permit",
        l::CheckKind::Drum => "Drum",
    }
}

fn scope(value: l::CheckScope) -> Json {
    match value {
        l::CheckScope::Gross => Json::obj(vec![("kind", Json::str("Gross"))]),
        l::CheckScope::DrumVolume => Json::obj(vec![("kind", Json::str("DrumVolume"))]),
        l::CheckScope::AxleGroup { first, last } => Json::obj(vec![
            ("kind", Json::str("AxleGroup")),
            ("first", Json::Str(first.to_string())),
            ("last", Json::Str(last.to_string())),
        ]),
    }
}

fn tie(value: l::TieRule) -> &'static str {
    match value {
        l::TieRule::HalfDown => "HalfDown",
        l::TieRule::HalfUp => "HalfUp",
        l::TieRule::HalfEven => "HalfEven",
    }
}

fn receipt(value: &l::RoundingReceipt) -> Json {
    let policy = match value.policy {
        l::PolicyRounding::Floor => Json::obj(vec![("kind", Json::str("Floor"))]),
        l::PolicyRounding::Nearest(rule) => {
            Json::obj(vec![("kind", Json::str("Nearest")), ("tie", Json::str(tie(rule)))])
        }
    };
    Json::obj(vec![
        ("input", exact(value.input)),
        ("increment", exact(value.increment)),
        ("policy", policy),
        ("output", exact(value.output)),
        ("residual", exact(value.residual)),
        ("residual_convention", Json::str("InputPlusResidualEqualsOutput")),
        ("cause", Json::str(&value.cause)),
    ])
}

fn bridge(value: &l::BridgeEvaluation) -> Json {
    Json::obj(vec![
        ("axle_count", Json::Str(value.axle_count.to_string())),
        ("measured_spacing_ft", interval(value.measured_spacing_ft)),
        ("applied_spacing_ft", interval(value.applied_spacing_ft)),
        ("raw_lb", interval(value.raw_lb)),
        ("rounded_lb", interval(value.rounded_lb)),
        ("table_edition", Json::str(&value.table_edition)),
        ("spacing_rounding", Json::Arr(value.spacing_rounding.iter().map(receipt).collect())),
        ("weight_rounding", Json::Arr(value.weight_rounding.iter().map(receipt).collect())),
    ])
}

fn findings(values: &[l::Finding]) -> Json {
    Json::Arr(
        values
            .iter()
            .map(|value| {
                Json::obj(vec![
                    ("code", Json::str(value.code)),
                    ("constraint", value.constraint.as_ref().map_or(Json::Null, |id| Json::str(id))),
                    ("detail", Json::str(&value.detail)),
                ])
            })
            .collect(),
    )
}

fn constraint(value: &l::ConstraintResult) -> Json {
    Json::obj(vec![
        ("id", Json::str(&value.id)),
        ("kind", Json::str(kind(value.kind))),
        ("scope", scope(value.scope)),
        ("verdict", Json::str(verdict(value.verdict))),
        ("refusal", refusal(value.refusal)),
        ("observed", value.observed.map_or(Json::Null, interval)),
        ("limit", value.limit.map_or(Json::Null, interval)),
        ("bridge", value.bridge.as_ref().map_or(Json::Null, bridge)),
        ("findings", findings(&value.findings)),
    ])
}

pub(super) fn render(supplied: &Json, digest: &str, report: &l::AuditReport) -> Json {
    Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::str(digest)),
        ("evaluation", Json::str("CompletedAudit")),
        ("rule_scope", Json::str("SuppliedRulesAndRequiredManifest")),
        ("permission_to_release", Json::Bool(false)),
        (
            "units",
            Json::obj(vec![("mass", Json::str("lb")), ("spacing", Json::str("ft")), ("volume", Json::str("yd3"))]),
        ),
        ("verdict", Json::str(verdict(report.verdict))),
        ("admissible", Json::Bool(report.admissible)),
        ("admission_refusal", refusal(report.refusal)),
        ("gross_lb", report.gross_lb.map_or(Json::Null, interval)),
        ("findings", findings(&report.findings)),
        ("constraints", Json::Arr(report.constraints.iter().map(constraint).collect())),
        ("supplied", supplied.clone()),
        ("limitation", Json::str(LIMITATION)),
    ])
}
