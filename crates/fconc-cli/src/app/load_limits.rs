//! Audit supplied load-limit evidence without authenticating law or authorizing release.
mod input;
mod output;

use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::load_limits as limits;

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = s::load(args)?;
    let request = input::parse(&source.value)?;
    let report = limits::audit(&request).map_err(|error| CliError::domain(error.refusal_code(), error.to_string()))?;
    Ok(VerbOutput::LoadLimits(JsonDocument(output::render(&source.value, &source.digest.to_hex(), &report))))
}
