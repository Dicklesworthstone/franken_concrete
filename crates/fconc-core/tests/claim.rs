//! Independent lattice oracle and admission regressions for the M0 evidence foundation.

use fconc_core::blake3::hash_bytes;
use fconc_core::claim::{
    AssessedEvidence, CalibrationStatus, ClassConstraint, EpistemicSummary, Evidence, EvidenceClassKind as Class,
    EvidenceOrigin as Origin, EvidencePurpose, EvidenceUse, ExecutionMode as Mode, IndetWhy, KnowledgeState, NotObsWhy,
    Reason, RedactWhy, SummaryContext, SummaryUse, SupportAxis, SupportId, SupportPoint, SupportRange,
    TransformKind as Transform, ValiditySupport, derive_class,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::exact::Rational;

// Explicit oracle, independent of the implementation's level comparison. Indices are
// Measured, Derived, ModelledCalibrated, ModelledUncalibrated, Transferred, Elicited, Assumed, Assertion.
const MEET: [[usize; 8]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7],
    [1, 1, 2, 3, 4, 5, 6, 7],
    [2, 2, 2, 3, 4, 5, 6, 7],
    [3, 3, 3, 3, 6, 6, 6, 7],
    [4, 4, 4, 6, 4, 6, 6, 7],
    [5, 5, 5, 6, 6, 5, 6, 7],
    [6, 6, 6, 6, 6, 6, 6, 7],
    [7, 7, 7, 7, 7, 7, 7, 7],
];

fn r(value: i128) -> Rational {
    Rational::from_integer(value)
}

fn scope(name: &[u8]) -> SupportId {
    SupportId::from_digest(hash_bytes(name))
}

fn temperature_domain(low: i128, high: i128) -> ValiditySupport {
    ValiditySupport::new(
        scope(b"maturity-model-v1/material-and-method-A"),
        &[(SupportAxis::CuringTemperatureCelsius, SupportRange::new(r(low), r(high)).unwrap())],
    )
    .unwrap()
}

fn temperature(value: i128) -> SupportPoint {
    SupportPoint::new(
        scope(b"maturity-model-v1/material-and-method-A"),
        &[(SupportAxis::CuringTemperatureCelsius, r(value))],
    )
    .unwrap()
}

fn leaf(class: Class, origin: Origin, at: i64) -> Evidence {
    Evidence::leaf(class, origin, ConcreteTime(at), None)
}

fn use_at(mode: Mode, target_origin: Origin, cutoff: i64, support: Option<&SupportPoint>) -> EvidenceUse<'_> {
    EvidenceUse {
        mode,
        purpose: EvidencePurpose::Calibration,
        target_origin,
        information_cutoff: ConcreteTime(cutoff),
        support,
    }
}

fn descriptive_context() -> SummaryContext {
    SummaryContext { mode: Mode::Sim, use_kind: SummaryUse::Descriptive, refusal_fired: false, risk_present: false }
}

#[test]
fn evidence_meet_matches_complete_oracle_and_lattice_laws() {
    for (a, &left) in Class::ALL.iter().enumerate() {
        assert_eq!(left.meet(left), left);
        assert_eq!(Class::from_name(left.name()), Some(left));
        assert_eq!(left.to_string(), left.name());
        for (b, &right) in Class::ALL.iter().enumerate() {
            let meet = left.meet(right);
            assert_eq!(meet, Class::ALL[MEET[a][b]], "{left:?} ∧ {right:?}");
            assert_eq!(meet, right.meet(left));
            assert!(left.at_least(meet) && right.at_least(meet));
            if left.at_least(right) && right.at_least(left) {
                assert_eq!(left, right);
            }
            for &third in &Class::ALL {
                assert_eq!(meet.meet(third), left.meet(right.meet(third)));
                if left.at_least(third) && right.at_least(third) {
                    assert!(meet.at_least(third), "meet must be the greatest lower bound");
                }
            }
        }
    }
    assert_eq!(Class::from_name("Modelled"), None);
    assert_eq!(Class::from_name("measured"), None);
    assert_eq!(Class::from_name(" Measured"), None);
}

#[test]
fn every_transform_ceiling_and_every_input_class_are_checked() {
    let transforms = [
        (Transform::Observation { class: Class::Elicited }, Class::Elicited),
        (Transform::Copy, Class::Measured),
        (Transform::ExactConversion, Class::Measured),
        (Transform::Arithmetic, Class::Derived),
        (Transform::Aggregation, Class::Derived),
        (Transform::RegulatoryFormula, Class::Derived),
        (Transform::EstimatedBridge, Class::Derived),
        (Transform::Model { validated: true }, Class::ModelledCalibrated),
        (Transform::Model { validated: false }, Class::ModelledUncalibrated),
        (Transform::Transfer, Class::Transferred),
        (Transform::Elicitation, Class::Elicited),
        (Transform::Assumption, Class::Assumed),
        (Transform::Extraction, Class::Assertion),
    ];
    for (transform, ceiling) in transforms {
        assert_eq!(transform.ceiling(), ceiling);
        let ceiling_idx = Class::ALL.iter().position(|&value| value == ceiling).unwrap();
        for (index, &input) in Class::ALL.iter().enumerate() {
            let result = derive_class(transform, &[input]).unwrap();
            assert_eq!(result.class(), Class::ALL[MEET[ceiling_idx][index]]);
            assert_eq!(result.ceiling(), ceiling);
            assert_eq!(result.weakest_input(), input);
            result.check_declared(result.class()).unwrap();
            result.check_declared(Class::Assertion).unwrap();
        }
        assert_eq!(derive_class(transform, &[]).unwrap_err().refusal_code(), RefusalCode::MissingEvidenceClass);
    }
}

#[test]
fn plan_known_answers_distinguish_arithmetic_models_copies_and_conversions() {
    let mass_over_density = derive_class(Transform::Arithmetic, &[Class::Measured, Class::Measured]).unwrap();
    assert_eq!(mass_over_density.class(), Class::Derived);
    assert_eq!(mass_over_density.binding(), ClassConstraint::TransformCeiling);
    assert_eq!(mass_over_density.check_declared(Class::Measured).unwrap_err().refusal_code().number(), 201);

    let model = derive_class(Transform::Model { validated: true }, &[Class::Measured]).unwrap();
    assert_eq!(model.class(), Class::ModelledCalibrated);
    assert_eq!(derive_class(Transform::ExactConversion, &[Class::Measured]).unwrap().class(), Class::Measured);
    let copy = derive_class(Transform::Copy, &[Class::Assertion]).unwrap();
    assert_eq!(copy.class(), Class::Assertion);
    assert_eq!(copy.binding(), ClassConstraint::InputEvidence);
    assert_eq!(derive_class(Transform::Arithmetic, &[Class::Derived]).unwrap().binding(), ClassConstraint::Both);

    let transferred_model = derive_class(Transform::Transfer, &[Class::ModelledUncalibrated]).unwrap();
    assert_eq!(transferred_model.class(), Class::Assumed);
    assert_eq!(transferred_model.binding(), ClassConstraint::IncomparableMeet);
    assert_eq!(
        transferred_model.check_declared(Class::Elicited).unwrap_err().refusal_code(),
        RefusalCode::ClassAboveCeiling
    );
}

#[test]
fn seeded_provenance_dag_class_folds_never_launder_a_weak_input() {
    let transforms = [Transform::Copy, Transform::Arithmetic, Transform::Transfer, Transform::Elicitation];
    let ceilings = [0, 1, 4, 5];
    let mut actual = Class::ALL.to_vec();
    let mut expected: Vec<_> = (0..8).collect();
    let mut seed = 0x8d96_f0ae_43b7_d211u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    // Each new node can use either source leaves or any earlier derived node. The independently indexed
    // table oracle supplies the expected class, including branching and reconvergent provenance paths.
    for _ in 0..100_000 {
        let left = next() as usize % actual.len();
        let right = next() as usize % actual.len();
        let transform = next() as usize % transforms.len();
        let expected_class = MEET[ceilings[transform]][MEET[expected[left]][expected[right]]];
        let calculated = derive_class(transforms[transform], &[actual[left], actual[right]]).unwrap().class();
        assert_eq!(calculated, Class::ALL[expected_class]);
        actual.push(calculated);
        expected.push(expected_class);
    }
}

#[test]
fn support_coordinates_are_typed_exact_bounded_and_complete() {
    let domain = temperature_domain(10, 30);
    assert!(domain.contains(&temperature(10)));
    assert!(domain.contains(&temperature(30)));
    assert!(!domain.contains(&temperature(9)));
    assert!(!domain.contains(&temperature(31)));
    let just_outside = SupportPoint::new(
        domain.scope(),
        &[(SupportAxis::CuringTemperatureCelsius, Rational::new(30_000_001, 1_000_000).unwrap())],
    )
    .unwrap();
    assert!(!domain.contains(&just_outside));
    assert!(!domain.contains(&SupportPoint::new(domain.scope(), &[]).unwrap()));
    let wrong_scope =
        SupportPoint::new(scope(b"different-material"), &[(SupportAxis::CuringTemperatureCelsius, r(20))]).unwrap();
    assert!(!domain.contains(&wrong_scope));
    assert!(!domain.contains(&SupportPoint::new(domain.scope(), &[(SupportAxis::SpecimenAgeDays, r(20))]).unwrap()));
    assert_eq!(SupportRange::new(r(2), r(1)).unwrap_err().refusal_code(), RefusalCode::ValidityOutsideSupport);
    let singleton = SupportRange::new(r(20), r(20)).unwrap();
    assert!(singleton.contains(r(20)));
    assert!(!singleton.contains(r(19)));
    assert!(
        ValiditySupport::new(
            domain.scope(),
            &[(SupportAxis::SpecimenAgeDays, singleton), (SupportAxis::SpecimenAgeDays, singleton)],
        )
        .is_err()
    );
    assert!(
        SupportPoint::new(
            domain.scope(),
            &[(SupportAxis::SpecimenAgeDays, r(28)), (SupportAxis::SpecimenAgeDays, r(56))],
        )
        .is_err()
    );
}

#[test]
fn calibrated_model_and_its_descendants_cannot_escape_validation_support() {
    let observed = leaf(Class::Measured, Origin::ObservedTenant, 10);
    let model = Evidence::derive(
        Transform::Model { validated: true },
        &[&observed],
        ConcreteTime(12),
        Some(temperature_domain(10, 30)),
    )
    .unwrap();
    assert_eq!(model.class(), Class::ModelledCalibrated);
    let within = temperature(20);
    model.admit(&use_at(Mode::Shadow, Origin::ObservedTenant, 12, Some(&within))).unwrap();
    let outside = temperature(31);
    assert_eq!(
        model.admit(&use_at(Mode::Shadow, Origin::ObservedTenant, 12, Some(&outside))).unwrap_err().refusal_code(),
        RefusalCode::ValidityOutsideSupport
    );
    assert_eq!(
        model.admit(&use_at(Mode::Shadow, Origin::ObservedTenant, 12, None)).unwrap_err().refusal_code(),
        RefusalCode::ValidityOutsideSupport
    );

    let copied =
        Evidence::derive(Transform::Copy, &[&model], ConcreteTime(13), Some(temperature_domain(0, 100))).unwrap();
    assert_eq!(copied.class(), Class::ModelledCalibrated);
    assert!(!copied.in_support(Some(&outside)), "a broader child domain cannot widen an ancestor");
    let conversion = Evidence::derive(Transform::ExactConversion, &[&copied], ConcreteTime(14), None).unwrap();
    assert!(!conversion.in_support(Some(&outside)));
    assert!(conversion.in_support(Some(&within)));

    for transform in [Transform::Model { validated: true }, Transform::EstimatedBridge, Transform::Transfer] {
        assert_eq!(
            Evidence::derive(transform, &[&observed], ConcreteTime(12), None).unwrap_err().refusal_code(),
            RefusalCode::ValidityOutsideSupport
        );
    }
}

#[test]
fn unsupported_calibrated_or_transferred_leaf_stays_unsupported_through_copies() {
    let point = temperature(20);
    for class in [Class::ModelledCalibrated, Class::Transferred] {
        let unsupported = leaf(class, Origin::ObservedPublic, 1);
        assert!(!unsupported.in_support(None));
        assert!(!unsupported.in_support(Some(&point)));
        let copied =
            Evidence::derive(Transform::Copy, &[&unsupported], ConcreteTime(2), Some(temperature_domain(0, 100)))
                .unwrap();
        assert!(!copied.in_support(Some(&point)), "a child cannot invent validation for an unsupported ancestor");
        assert_eq!(
            copied.admit(&use_at(Mode::Shadow, Origin::ObservedPublic, 2, Some(&point))).unwrap_err().refusal_code(),
            RefusalCode::ValidityOutsideSupport
        );
        let summary = EpistemicSummary::evaluate(
            &[AssessedEvidence::new(&copied, KnowledgeState::Known, CalibrationStatus::Calibrated, Some(&point))],
            SummaryContext {
                mode: Mode::Real,
                use_kind: SummaryUse::RealDecision,
                refusal_fired: false,
                risk_present: true,
            },
        );
        assert!(!summary.decision_grade());
        assert!(summary.reasons().contains(&Reason::OutsideValiditySupport));
    }
}

#[test]
fn synthetic_ancestry_survives_arithmetic_copy_and_exact_conversion() {
    let synthetic = leaf(Class::Measured, Origin::Synthetic, 2);
    let public = leaf(Class::Measured, Origin::ObservedPublic, 3);
    let combined = Evidence::derive(Transform::Arithmetic, &[&synthetic, &public], ConcreteTime(4), None).unwrap();
    let copied = Evidence::derive(Transform::Copy, &[&combined], ConcreteTime(4), None).unwrap();
    let converted = Evidence::derive(Transform::ExactConversion, &[&copied], ConcreteTime(4), None).unwrap();
    assert_eq!(converted.class(), Class::Derived);
    assert_eq!(
        converted.origins().iter().copied().collect::<Vec<_>>(),
        vec![Origin::Synthetic, Origin::ObservedPublic]
    );
    for mode in [Mode::Sim, Mode::Shadow, Mode::Replay, Mode::Real] {
        for target in
            [Origin::ObservedPublic, Origin::ObservedTenant, Origin::Experiment, Origin::HistoricalObservation]
        {
            let error = converted.admit(&use_at(mode, target, 4, None)).unwrap_err();
            assert_eq!(error.refusal_code(), RefusalCode::SyntheticToObserved);
            assert_eq!(error.refusal_code().exit(), 3);
        }
    }
    converted.admit(&use_at(Mode::Sim, Origin::Synthetic, 4, None)).unwrap();
}

#[test]
fn observed_shadow_and_replay_data_remain_observed_but_cannot_leak_back_in_time() {
    for origin in [Origin::ObservedPublic, Origin::ObservedTenant, Origin::Experiment, Origin::HistoricalObservation] {
        let observed = leaf(Class::Measured, origin, 100);
        for mode in [Mode::Shadow, Mode::Replay] {
            observed.admit(&use_at(mode, Origin::ObservedTenant, 100, None)).unwrap();
            assert_eq!(
                observed.admit(&use_at(mode, Origin::ObservedTenant, 99, None)).unwrap_err().refusal_code(),
                RefusalCode::AvailableAfterDecision
            );
        }
        let derived = Evidence::derive(Transform::Arithmetic, &[&observed], ConcreteTime(1), None).unwrap();
        assert_eq!(derived.available_at(), ConcreteTime(100), "a transform cannot backdate its input");
        assert_eq!(derived.origins().iter().copied().collect::<Vec<_>>(), vec![origin]);
        assert_eq!(
            derived.admit(&use_at(Mode::Replay, Origin::ObservedTenant, 99, None)).unwrap_err().refusal_code(),
            RefusalCode::AvailableAfterDecision
        );
        let later = Evidence::derive(Transform::Copy, &[&derived], ConcreteTime(150), None).unwrap();
        assert_eq!(later.available_at(), ConcreteTime(150));
    }
}

#[test]
fn counterfactuals_cannot_calibrate_observations_even_when_execution_is_sim() {
    let unchosen = leaf(Class::Derived, Origin::CounterfactualInference, 0);
    for mode in [Mode::Sim, Mode::Shadow, Mode::Replay, Mode::Real] {
        assert_eq!(
            unchosen.admit(&use_at(mode, Origin::ObservedPublic, 0, None)).unwrap_err().refusal_code(),
            RefusalCode::CounterfactualNotObservable
        );
    }
    unchosen.admit(&use_at(Mode::Sim, Origin::Synthetic, 0, None)).unwrap();
    assert!(unchosen.admit(&use_at(Mode::Replay, Origin::Synthetic, 0, None)).is_err());
}

#[test]
fn observation_relabel_and_unverified_assertion_decision_inputs_refuse() {
    let assertion = leaf(Class::Assertion, Origin::ObservedPublic, 0);
    assert_eq!(
        Evidence::derive(Transform::Observation { class: Class::Measured }, &[&assertion], ConcreteTime(0), None)
            .unwrap_err()
            .refusal_code(),
        RefusalCode::ClassAboveCeiling
    );
    let copied = Evidence::derive(Transform::Copy, &[&assertion], ConcreteTime(0), None).unwrap();
    let mut use_request = use_at(Mode::Shadow, Origin::ObservedPublic, 0, None);
    use_request.purpose = EvidencePurpose::Decision;
    assert_eq!(copied.admit(&use_request).unwrap_err().refusal_code(), RefusalCode::AssertionAsLeaf);
}

#[test]
fn every_non_numeric_knowledge_state_refuses_rendering_instead_of_becoming_zero() {
    for state in [KnowledgeState::Known, KnowledgeState::Estimated] {
        assert!(state.permits_number());
        state.require_number().unwrap();
    }
    let unavailable = [
        KnowledgeState::Unknown,
        KnowledgeState::Conflicted,
        KnowledgeState::Stale { since: ConcreteTime(10) },
        KnowledgeState::NotObservable(NotObsWhy::NoPublicSource),
        KnowledgeState::NotObservable(NotObsWhy::Unpublished),
        KnowledgeState::NotObservable(NotObsWhy::WrongMeasurand),
        KnowledgeState::Redacted(RedactWhy::WithheldBySource),
        KnowledgeState::Indeterminate(IndetWhy::NonIdentifiable),
        KnowledgeState::NotApplicable,
    ];
    for state in unavailable {
        assert!(!state.permits_number());
        assert_eq!(state.require_number().unwrap_err().refusal_code(), RefusalCode::NotObservableAsNumber);
    }
}

#[test]
fn descriptive_calculator_summary_is_computed_and_remains_ineligible() {
    let input = leaf(Class::Assumed, Origin::Synthetic, 0);
    let summary = EpistemicSummary::evaluate(
        &[AssessedEvidence::new(&input, KnowledgeState::Known, CalibrationStatus::NotAssessed, None)],
        descriptive_context(),
    );
    assert!(!summary.decision_grade());
    assert_eq!(summary.weakest_class(), Class::Assumed);
    assert!(summary.validity_ok());
    assert_eq!(summary.calibration(), CalibrationStatus::NotAssessed);
    assert_eq!(summary.states(), &[KnowledgeState::Known]);
    assert_eq!(
        summary.reasons().iter().map(|reason| reason.wire()).collect::<Vec<_>>(),
        vec!["unmodeled_risk_missing", "class_below_modelled_calibrated", "synthetic_origin", "world_not_real"]
    );
}

#[test]
fn summary_reports_all_failures_once_in_normative_order() {
    let input = Evidence::leaf(Class::Assumed, Origin::Synthetic, ConcreteTime(0), Some(temperature_domain(10, 30)));
    let assessment = AssessedEvidence::new(&input, KnowledgeState::Unknown, CalibrationStatus::Miscalibrated, None);
    let mut context = descriptive_context();
    context.refusal_fired = true;
    let summary = EpistemicSummary::evaluate(&[assessment, assessment], context);
    assert_eq!(
        summary.reasons(),
        &[
            Reason::RefusalFired,
            Reason::ClaimNotKnownOrEstimated,
            Reason::UnmodeledRiskMissing,
            Reason::ClassBelowModelledCalibrated,
            Reason::OutsideValiditySupport,
            Reason::SyntheticOrigin,
            Reason::MiscalibratedInStratum,
            Reason::WorldNotReal,
        ]
    );
    assert_eq!(summary.calibration(), CalibrationStatus::Miscalibrated);
    assert!(!summary.validity_ok());
    assert!(!summary.decision_grade());
}

#[test]
fn summary_requires_nonempty_input_and_appropriate_sim_receipt_context() {
    let input =
        Evidence::leaf(Class::ModelledCalibrated, Origin::Synthetic, ConcreteTime(0), Some(temperature_domain(10, 30)));
    let point = temperature(20);
    let assessments =
        [AssessedEvidence::new(&input, KnowledgeState::Estimated, CalibrationStatus::Calibrated, Some(&point))];
    // This tests the metadata fold with an already-validated risk wrapper, not an authority-bearing receipt.
    let context =
        SummaryContext { mode: Mode::Sim, use_kind: SummaryUse::SimReceipt, refusal_fired: false, risk_present: true };
    assert!(EpistemicSummary::evaluate(&assessments, context).decision_grade());
    let shadow = SummaryContext { mode: Mode::Shadow, ..context };
    assert_eq!(
        EpistemicSummary::evaluate(&assessments, shadow).reasons(),
        &[Reason::SyntheticOrigin, Reason::WorldNotReal]
    );
    let refused = SummaryContext { refusal_fired: true, ..context };
    assert_eq!(EpistemicSummary::evaluate(&assessments, refused).reasons(), &[Reason::RefusalFired]);
    let empty = EpistemicSummary::evaluate(&[], context);
    assert!(!empty.decision_grade());
    assert_eq!(empty.weakest_class(), Class::Assertion);
    assert_eq!(empty.calibration(), CalibrationStatus::NotAssessed);
    assert_eq!(empty.reasons(), &[Reason::ClaimNotKnownOrEstimated, Reason::ClassBelowModelledCalibrated]);
}

#[test]
fn summary_folds_incomparable_inputs_and_each_calibration_status_conservatively() {
    let left = leaf(Class::Elicited, Origin::ObservedTenant, 0);
    let right = leaf(Class::ModelledUncalibrated, Origin::HistoricalObservation, 0);
    let context = descriptive_context();
    for (right_status, expected_status) in [
        (CalibrationStatus::Calibrated, CalibrationStatus::Calibrated),
        (CalibrationStatus::InsufficientEvidence, CalibrationStatus::InsufficientEvidence),
        (CalibrationStatus::NotAssessed, CalibrationStatus::NotAssessed),
        (CalibrationStatus::Miscalibrated, CalibrationStatus::Miscalibrated),
    ] {
        let summary = EpistemicSummary::evaluate(
            &[
                AssessedEvidence::new(&left, KnowledgeState::Estimated, CalibrationStatus::Calibrated, None),
                AssessedEvidence::new(&right, KnowledgeState::Estimated, right_status, None),
            ],
            context,
        );
        assert_eq!(summary.weakest_class(), Class::Assumed);
        assert_eq!(summary.calibration(), expected_status);
        assert_eq!(summary.origins().len(), 2);
        assert!(!summary.reasons().contains(&Reason::SyntheticOrigin));
    }
}
