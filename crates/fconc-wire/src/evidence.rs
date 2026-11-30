//! Read-only explanations of the canonical evidence algebra.
//!
//! Declared classes in an algebra request are hypothetical inputs, never source admission. The enclosing
//! calculator envelope retains its synthetic, assumption-grade provenance.

use crate::Json;
use fconc_core::claim::{ClaimError, ClassConstraint, DerivedClass, EvidenceClassKind, TransformKind, derive_class};

/// The immutable result of applying a transform ceiling to explicitly hypothetical input classes.
#[derive(Clone, Debug)]
pub struct DeriveOutput {
    inputs: Vec<EvidenceClassKind>,
    transform: TransformKind,
    result: DerivedClass,
}

impl DeriveOutput {
    /// Computes the result from these exact inputs; callers cannot substitute a different calculation.
    pub fn new(transform: TransformKind, inputs: Vec<EvidenceClassKind>) -> Result<Self, ClaimError> {
        let result = derive_class(transform, &inputs)?;
        Ok(Self { inputs, transform, result })
    }

    /// Explain each operand in the meet, including incomparable evidence classes.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("scope", Json::str("HypotheticalEvidence")),
            ("rule", Json::str("NL-1: meet(transform ceiling, meet(input classes))")),
            ("inputs", Json::Arr(self.inputs.iter().map(|class| Json::str(class.name())).collect())),
            ("transform", transform_json(self.transform)),
            ("ceiling", Json::str(self.result.ceiling().name())),
            ("weakest_input", Json::str(self.result.weakest_input().name())),
            ("output_class", Json::str(self.result.class().name())),
            (
                "binding_constraint",
                Json::str(match self.result.binding() {
                    ClassConstraint::TransformCeiling => "TransformCeiling",
                    ClassConstraint::InputEvidence => "InputEvidence",
                    ClassConstraint::Both => "Both",
                    ClassConstraint::IncomparableMeet => "IncomparableMeet",
                }),
            ),
            (
                "limitation",
                Json::str(
                    "Declared classes exercise the algebra only. No source, model validation, support, authority or observed claim is admitted.",
                ),
            ),
        ])
    }
}

/// The fielded transform enum always uses a kind tag (ADR-GUARD-07).
#[must_use]
pub fn transform_json(transform: TransformKind) -> Json {
    let name = match transform {
        TransformKind::Observation { class } => {
            return Json::obj(vec![("kind", Json::str("Observation")), ("class", Json::str(class.name()))]);
        }
        TransformKind::Copy => "Copy",
        TransformKind::ExactConversion => "ExactConversion",
        TransformKind::Arithmetic => "Arithmetic",
        TransformKind::Aggregation => "Aggregation",
        TransformKind::RegulatoryFormula => "RegulatoryFormula",
        TransformKind::EstimatedBridge => "EstimatedBridge",
        TransformKind::Model { validated } => {
            return Json::obj(vec![("kind", Json::str("Model")), ("validated", Json::Bool(validated))]);
        }
        TransformKind::Transfer => "Transfer",
        TransformKind::Elicitation => "Elicitation",
        TransformKind::Assumption => "Assumption",
        TransformKind::Extraction => "Extraction",
    };
    Json::obj(vec![("kind", Json::str(name))])
}
