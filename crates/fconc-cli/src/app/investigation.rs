//! Replay a complete supplied Sim investigation without issuing authority or writing state.

mod input;
mod output;

use super::{CliError, scenario};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

pub(super) fn replay(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = scenario::load(args)?;
    let mut ids = input::LocalIds::new()?;
    let mut case = input::open(&source.value, &mut ids)?;
    let events = scenario::array(scenario::required(&source.value, "events")?, "events")?;
    let mut trace = Vec::with_capacity(events.len());
    for (index, event) in events.iter().enumerate() {
        let before = case.clone();
        let action = input::apply(&mut case, event, &mut ids).map_err(|mut error| {
            error.what = format!("Investigation event {}: {}", index + 1, error.what);
            error
        })?;
        trace.push(Json::obj(vec![
            ("index", Json::Str((index + 1).to_string())),
            ("action", Json::str(action)),
            ("changed", Json::Bool(case != before)),
            ("status", Json::str(output::status(case.status()))),
            ("pending_mandatory", output::pending(&case)),
        ]));
    }
    Ok(VerbOutput::QualityInvestigate(JsonDocument(output::encode(
        &case,
        &source.value,
        source.digest,
        ids.mapping(),
        trace,
    ))))
}
