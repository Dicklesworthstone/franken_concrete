//! Audit supplied load-limit evidence without authenticating law or authorizing release.
mod input;
mod output;

use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::load_limits as limits;

/// Decode a nested supplied audit with the same strict input contract as the standalone command.
pub(super) fn parse_input(value: &Json) -> Result<limits::AuditInput, CliError> {
    input::parse(value)
}

/// Render an unchanged supplied audit; callers identify the containing source-file digest scope.
pub(super) fn render_audit(supplied: &Json, source_digest: &str, report: &limits::AuditReport) -> Json {
    output::render(supplied, source_digest, report)
}

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = s::load(args)?;
    let request = input::parse(&source.value)?;
    let report = limits::audit(&request).map_err(|error| CliError::domain(error.refusal_code(), error.to_string()))?;
    Ok(VerbOutput::LoadLimits(JsonDocument(output::render(&source.value, &source.digest.to_hex(), &report))))
}
