//! Exact in-place core arithmetic, distinct from standard-cured acceptance-test results.

use crate::Json;
use crate::quality::rational;
use fconc_core::acceptance::CoreAssessment;

/// A complete three-core arithmetic result. It carries no engineering determination or overall acceptance.
#[derive(Clone, Debug)]
pub struct CoreOutput {
    /// Immutable canonical calculation and all three retained core observations.
    pub result: CoreAssessment,
}

impl CoreOutput {
    /// Emit exact strengths, thresholds and separate predicates. References remain explicitly unverified;
    /// the Sim calculation does not admit sources or authenticate an outside authority.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let result = &self.result;
        let scope = result.scope();
        Json::obj(vec![
            ("scope", Json::str("SimToy")),
            ("maturity", Json::str("ToyFixture")),
            ("measurand", Json::str("InPlaceCore")),
            ("source", Json::str("plan §20.9; three-core 85% mean and 75% minimum arithmetic")),
            ("reference_status", Json::str("Unverified")),
            (
                "case_scope",
                Json::obj(vec![
                    ("protocol", Json::Str(scope.protocol.to_string())),
                    ("protocol_version", Json::Str(scope.protocol_version.to_string())),
                    ("graph", Json::Str(scope.graph.to_string())),
                    ("test", Json::Str(scope.test.to_string())),
                    ("element", Json::Str(scope.element.to_string())),
                ]),
            ),
            ("specified_strength", rational(result.specified_strength().value(), "psi")),
            (
                "cores",
                Json::Arr(
                    result
                        .cores()
                        .iter()
                        .map(|core| {
                            Json::obj(vec![
                                ("specimen", Json::Str(core.specimen.to_string())),
                                ("evidence", Json::Str(core.evidence.to_string())),
                                ("strength", rational(core.strength.value(), "psi")),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("mean", rational(result.mean().value(), "psi")),
            ("minimum", rational(result.minimum().value(), "psi")),
            ("mean_threshold", rational(result.mean_threshold().value(), "psi")),
            ("minimum_threshold", rational(result.minimum_threshold().value(), "psi")),
            ("mean_meets_threshold", Json::Bool(result.mean_meets_threshold())),
            ("minimum_meets_threshold", Json::Bool(result.minimum_meets_threshold())),
        ])
    }
}
