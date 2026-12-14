//! Complete registered quality-series replay on an explicit observation clock.

mod input;
mod output;

use super::{CliError, scenario};
use fconc_core::acceptance::{CalculationMode, season};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

pub(super) fn replay(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = scenario::load(args)?;
    let parsed = input::parse(&source.value)?;
    let report = season::replay(&parsed.request, CalculationMode::Sim)?;
    Ok(VerbOutput::QualitySeason(JsonDocument(output::encode(&parsed, &report, source.digest))))
}
