//! Simulation-only three-core calculator. It delegates all thresholds and means to the canonical core.

use super::{CliError, options, parse_psi};
use fconc_core::acceptance::{CalculationMode, CoreAssessment, CoreObservation, InvestigationScope, Psi};
use fconc_core::ids::{Claim, Element, GraphEdition, IdMint, Protocol, Specimen, Test};
use fconc_wire::core_assessment::CoreOutput;
use fconc_wire::verbs::VerbOutput;

pub(super) fn check(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["fc-psi", "cores"], &[])?;
    let specified = parse_psi(options.required("fc-psi")?, "fc-psi")?;
    let mut values = options.required("cores")?.split(',');
    let (Some(first), Some(second), Some(third), None) = (values.next(), values.next(), values.next(), values.next())
    else {
        return Err(CliError::usage("--cores requires exactly three comma-separated in-place core strengths"));
    };
    let values = [first.trim(), second.trim(), third.trim()];
    if values.iter().any(|value| value.is_empty()) {
        return Err(CliError::usage("--cores contains an empty core strength"));
    }
    let strengths = [parse_psi(values[0], "cores")?, parse_psi(values[1], "cores")?, parse_psi(values[2], "cores")?];
    // These are disposable fixture references, not an admitted protocol, actual specimens or source claims.
    let mut mint = IdMint::new(1)?;
    let scope = InvestigationScope {
        protocol: mint.mint::<Protocol>()?,
        protocol_version: 1,
        graph: mint.mint::<GraphEdition>()?,
        test: mint.mint::<Test>()?,
        element: mint.mint::<Element>()?,
    };
    let cores = [
        observation(&mut mint, strengths[0])?,
        observation(&mut mint, strengths[1])?,
        observation(&mut mint, strengths[2])?,
    ];
    let result = CoreAssessment::evaluate(scope, specified, cores, CalculationMode::Sim)?;
    Ok(VerbOutput::QualityCores(CoreOutput { result }))
}

fn observation(mint: &mut IdMint, strength: Psi) -> Result<CoreObservation, CliError> {
    Ok(CoreObservation { specimen: mint.mint::<Specimen>()?, strength, evidence: mint.mint::<Claim>()? })
}
