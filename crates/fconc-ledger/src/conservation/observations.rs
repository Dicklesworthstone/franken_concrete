//! Arithmetic evidence never becomes a physical stock correction or causal attribution.
//!
//! When observations are supplied, all nonzero receipts in the same scenario are in scope and
//! must be consumed exactly once. There is no implicit unrelated-period classification: omitting
//! a link must not turn known rounding into a physical discrepancy. Receipt-only audits remain
//! valid. An exact value underlying a linked physical stock/flow must also be nonnegative.

use super::{Observation, ObservedResidual, Quantization, Reading, bounded, evidence, name, nonnegative};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::rational::{Resolution, quantize_half_even};
use fconc_core::units::{Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn receipts(values: &[Quantization]) -> Result<BTreeMap<String, &Quantization>> {
    bounded(values.len(), "quantization receipts")?;
    let mut result = BTreeMap::new();
    for value in values {
        name(&value.operation, "quantization operation")?;
        name(&value.unit, "quantization unit")?;
        evidence(value.cause, "quantization cause")?;
        if value.quantum <= 0 {
            return Err(UnitError::new(RefusalCode::QuantizationUnreceipted, "invalid quantization lattice"));
        }
        let reproduced = quantize_half_even(value.input, Resolution { quantum: value.quantum })?;
        // The legacy receipt is input-output; this ledger uses output-input explicitly.
        if reproduced.output != value.output
            || Rational::integer(value.output).checked_sub(value.input)? != value.residual
        {
            return Err(UnitError::new(RefusalCode::QuantizationUnreceipted, "invalid half-even receipt"));
        }
        if result.insert(value.operation.clone(), value).is_some() {
            return Err(UnitError::new(RefusalCode::IdReuse, "duplicate quantization operation"));
        }
    }
    Ok(result)
}

fn reading(
    value: &Reading,
    unit: &str,
    receipts: &BTreeMap<String, &Quantization>,
    used: &mut BTreeSet<String>,
) -> Result<Rational> {
    nonnegative(value.raw, "observed stock or flow")?;
    let Some(operation) = &value.quantization else {
        return Ok(Rational::ZERO);
    };
    let receipt = receipts.get(operation).ok_or_else(|| {
        UnitError::new(RefusalCode::QuantizationUnreceipted, "reading cites an unknown arithmetic operation")
    })?;
    if receipt.input < Rational::ZERO {
        return Err(UnitError::new(
            RefusalCode::QuantizationAsPhysicalResidual,
            "a physical stock or flow cannot cite a rounding receipt with a negative exact input",
        ));
    }
    if receipt.unit != unit || value.raw != Rational::integer(receipt.output) || !used.insert(operation.clone()) {
        return Err(UnitError::new(
            RefusalCode::QuantizationAsPhysicalResidual,
            "a rounding receipt must produce this exact reading, on the same unit, and cannot be reused",
        ));
    }
    Ok(receipt.residual)
}

pub(super) fn observe(
    values: &[Observation],
    receipts: &BTreeMap<String, &Quantization>,
) -> Result<Vec<ObservedResidual>> {
    bounded(values.len(), "observations")?;
    let mut ids = BTreeSet::new();
    let mut used = BTreeSet::new();
    let mut result = Vec::new();
    for observation in values {
        name(&observation.id, "observation")?;
        name(&observation.support, "observation support")?;
        name(&observation.unit, "observation unit")?;
        evidence(observation.evidence, "observation provenance")?;
        if !ids.insert(&observation.id) {
            return Err(UnitError::new(RefusalCode::IdReuse, "duplicate observation"));
        }
        if observation.attribution.is_some() {
            return Err(UnitError::new(
                RefusalCode::NonIdentifiable,
                "residual attribution needs a registered separating-measurement model",
            ));
        }
        bounded(observation.inputs.len(), "observed inputs")?;
        bounded(observation.outputs.len(), "observed outputs")?;
        let mut raw = observation.opening.raw;
        let mut arithmetic = reading(&observation.opening, &observation.unit, receipts, &mut used)?;
        for value in &observation.inputs {
            raw = raw.checked_add(value.raw)?;
            arithmetic = arithmetic.checked_add(reading(value, &observation.unit, receipts, &mut used)?)?;
        }
        for value in &observation.outputs {
            raw = raw.checked_sub(value.raw)?;
            arithmetic = arithmetic.checked_sub(reading(value, &observation.unit, receipts, &mut used)?)?;
        }
        raw = raw.checked_sub(observation.closing.raw)?;
        arithmetic = arithmetic.checked_sub(reading(&observation.closing, &observation.unit, receipts, &mut used)?)?;
        result.push(ObservedResidual {
            observation: observation.clone(),
            raw_residual: raw,
            quantization_contribution: arithmetic,
            physical_residual: raw.checked_sub(arithmetic)?,
        });
    }
    if !values.is_empty()
        && receipts.iter().any(|(operation, receipt)| receipt.residual != Rational::ZERO && !used.contains(operation))
    {
        return Err(UnitError::new(
            RefusalCode::QuantizationAsPhysicalResidual,
            "every nonzero rounding receipt in an observation scenario must be linked to exactly one reading",
        ));
    }
    Ok(result)
}
