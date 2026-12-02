//! Read-only exact replay of supplied Sim conservation scenarios.

mod input;
mod output;

use super::{CliError, scenario};
use fconc_core::gaterec::json::Json;
use fconc_core::units::UnitError;
use fconc_ledger::conservation;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

pub(super) fn audit(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = scenario::load(args)?;
    let scenario = input::decode(&source.value)?;
    let result = conservation::audit(
        scenario.chemistry,
        scenario.opening,
        &scenario.transitions,
        &scenario.quantizations,
        &scenario.observations,
    )
    .map_err(domain)?;
    Ok(VerbOutput::LedgerAudit(JsonDocument(output::encode(result, source.digest))))
}

fn domain(error: UnitError) -> CliError {
    CliError::domain(error.code, error.detail)
}

fn exact(value: fconc_core::units::Rational) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}
