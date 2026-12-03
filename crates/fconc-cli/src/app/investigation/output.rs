//! Complete lossless case results; procedure closure never becomes structural acceptance.

use fconc_core::acceptance::{
    Applicability, Branch, CoreDisposition, FollowUpDisposition, InvestigationNode, InvestigationScope,
    InvestigationStatus, ObligationState, ScopedDetermination, SpecimenDisposition, SpecimenSize,
    StrengthInvestigation, StructuralFinding, ValidityFinding,
};
use fconc_core::blake3::ContentHash;
use fconc_core::gaterec::json::Json;
use fconc_wire::core_assessment::CoreOutput;
use fconc_wire::quality::rational;

pub(super) fn status(value: InvestigationStatus) -> &'static str {
    match value {
        InvestigationStatus::Open => "Open",
        InvestigationStatus::Closed => "Closed",
    }
}

fn branch(value: Branch) -> &'static str {
    match value {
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

fn scope(value: InvestigationScope) -> Json {
    Json::obj(vec![
        ("protocol", Json::Str(value.protocol.to_string())),
        ("protocol_version", Json::Str(value.protocol_version.to_string())),
        ("graph", Json::Str(value.graph.to_string())),
        ("test", Json::Str(value.test.to_string())),
        ("element", Json::Str(value.element.to_string())),
    ])
}

fn determination(value: &ScopedDetermination) -> Json {
    Json::obj(vec![
        ("record", Json::Str(value.id().to_string())),
        ("scope", scope(value.scope())),
        ("branch", Json::str(branch(value.branch()))),
        ("evidence", Json::Arr(value.evidence().iter().map(|id| Json::Str(id.to_string())).collect())),
        ("rationale", Json::str(value.rationale())),
        ("authority_status", Json::str("UnverifiedSyntheticReference")),
    ])
}

fn node(value: &InvestigationNode) -> Json {
    let (applicability, reason) = match value.applicability() {
        Applicability::Mandatory => ("Mandatory", Json::Null),
        Applicability::Optional => ("Optional", Json::Null),
        Applicability::Inapplicable { reason } => ("Inapplicable", Json::str(reason)),
    };
    Json::obj(vec![
        ("branch", Json::str(branch(value.branch()))),
        ("applicability", Json::str(applicability)),
        ("reason", reason),
        (
            "state",
            Json::str(match value.state() {
                ObligationState::Pending => "Pending",
                ObligationState::Resolved => "Resolved",
                ObligationState::Skipped => "Skipped",
            }),
        ),
        ("determination", value.determination().map_or(Json::Null, determination)),
    ])
}

pub(super) fn pending(case: &StrengthInvestigation) -> Json {
    Json::Arr(
        case.nodes()
            .iter()
            .filter(|node| {
                node.applicability() == Applicability::Mandatory && node.state() != ObligationState::Resolved
            })
            .map(|node| Json::str(branch(node.branch())))
            .collect(),
    )
}

pub(super) fn encode(
    case: &StrengthInvestigation,
    supplied: &Json,
    digest: ContentHash,
    identities: Json,
    trace: Vec<Json>,
) -> Json {
    let test = case.original_test();
    let observations = test
        .specimen_results()
        .iter()
        .map(|value| {
            let (disposition, strength) = match value.disposition {
                SpecimenDisposition::Measured(strength) => ("Measured", rational(strength.value(), "psi")),
                SpecimenDisposition::Invalidated(_) => ("Invalidated", Json::Null),
            };
            Json::obj(vec![
                ("specimen", Json::Str(value.specimen.to_string())),
                ("broken_at_us", Json::Str(value.broken_at.micros().to_string())),
                ("reported_at_us", Json::Str(value.reported_at.micros().to_string())),
                ("disposition", Json::str(disposition)),
                ("strength", strength),
            ])
        })
        .collect();
    let population = test.plan().spec().assignments[0].population;
    Json::obj(vec![
        ("scope", Json::str("SuppliedSimInvestigation")),
        ("maturity", Json::str("ToyFixture")),
        ("input_digest", Json::Str(digest.to_hex())),
        ("writes_performed", Json::Bool(false)),
        ("status", Json::str(status(case.status()))),
        ("case_scope", scope(case.scope())),
        ("specified_strength", rational(case.specified_strength().value(), "psi")),
        (
            "original_test",
            Json::obj(vec![
                ("id", Json::Str(test.id().to_string())),
                ("measurand", Json::str("StandardCuredAcceptance")),
                (
                    "specimen_size",
                    Json::str(match population.size {
                        SpecimenSize::Cyl6x12 => "6x12",
                        SpecimenSize::Cyl4x8 => "4x8",
                    }),
                ),
                ("mean", rational(test.mean().value(), "psi")),
                ("first_contact_at_us", Json::Str(test.plan().spec().first_contact_at.micros().to_string())),
                ("sampled_at_us", Json::Str(test.plan().spec().sampled_at.micros().to_string())),
                ("specimens", Json::Arr(observations)),
            ]),
        ),
        (
            "validity_finding",
            case.validity_finding().map_or(Json::Null, |finding| {
                Json::str(match finding {
                    ValidityFinding::LowStrengthConfirmed => "LowStrengthConfirmed",
                    ValidityFinding::TestInvalidated => "TestInvalidated",
                })
            }),
        ),
        (
            "structural_finding",
            case.structural_finding().map_or(Json::Null, |finding| {
                Json::str(match finding {
                    StructuralFinding::AdequacyNotSignificantlyReduced => "AdequacyNotSignificantlyReduced",
                    StructuralFinding::SignificantlyReduced => "SignificantlyReduced",
                })
            }),
        ),
        (
            "core_disposition",
            case.core_disposition().map_or(Json::Null, |finding| {
                Json::str(match finding {
                    CoreDisposition::NoFurtherAction => "NoFurtherAction",
                    CoreDisposition::AdditionalTestsRequired => "AdditionalTestsRequired",
                    CoreDisposition::RemediationRequired => "RemediationRequired",
                })
            }),
        ),
        (
            "follow_up_disposition",
            case.follow_up_disposition().map_or(Json::Null, |finding| {
                Json::str(match finding {
                    FollowUpDisposition::NoFurtherAction => "NoFurtherAction",
                    FollowUpDisposition::RemediationRequired => "RemediationRequired",
                })
            }),
        ),
        (
            "core_assessment",
            case.core_assessment().map_or(Json::Null, |result| CoreOutput { result: result.clone() }.to_json()),
        ),
        ("branches", Json::Arr(case.nodes().iter().map(node).collect())),
        ("pending_mandatory", pending(case)),
        ("event_count", Json::Str(trace.len().to_string())),
        ("trace", Json::Arr(trace)),
        ("synthetic_identity_map", identities),
        ("supplied", supplied.clone()),
        (
            "limitations",
            Json::Arr(vec![
                Json::str(
                    "All inputs and IDs describe one synthetic case; no real identity, source or authority is authenticated.",
                ),
                Json::str(
                    "Closure completes the supplied procedure only; no structural acceptance, compliance or permission to act is issued.",
                ),
                Json::str(
                    "The fixed individual-deficiency graph is used; a supplied graph label is recorded, not interpreted as an arbitrary graph edition.",
                ),
                Json::str(
                    "The synthetic protocol is pinned at zero and specimens assigned at one microsecond; all are standard-cured acceptance specimens with zero age tolerance and reporting lag.",
                ),
                Json::str("Case replay has no durable effects or economic exposure linkage."),
            ]),
        ),
    ])
}
