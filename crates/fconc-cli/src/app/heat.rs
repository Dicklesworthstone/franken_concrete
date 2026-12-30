//! What FrankenSim computed for two real columns and two real kilns, beside what was measured there (plan §44.23 and
//! §44.24, BD-109 and BD-111).
//!
//! `workers/fsim` solves the cases apart from this program. `tools/twin/heat_table.py` sets its solutions beside the
//! measurements in `archive/twin/heat.json`, and `tools/twin/test_heat_table.py` checks it. This module only selects
//! from it.

use super::plants::{field, items, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/heat.json");
const LIMITATION: &str = "Four cases that lie in the past: nothing here is computed for a pour or a kiln of yours. The centre of both columns was computed 17 to 18 F too cold on average, which is the unsafe side for a limit on temperature, and the same inputs in ConcreteWorks are about as far off. The difference between centre and corner, from which thick concrete cracks, was computed 20 F too small. One mix family, one city, a week in autumn and one in winter; no cracking, no moisture, plain faces and steel forms. The strength at a place comes from cylinders by equivalent age, and no core was tested. The lining of kiln-elizabeth was fitted to the shell it is shown beside, so its small error proves nothing; kiln-mugher got that lining unseen and came out 82 C too cold, so the model does not predict a kiln whose shell nobody has scanned. Temperatures of gas, bed and wall were measured at neither kiln. Fuel and emissions advice must not be drawn from it.";
/// What the list shows of a case; `--case` shows the whole record.
const SUMMARY: [&str; 6] = ["id", "kind", "what", "source", "source_url", "far_off"];

pub(super) fn heat(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["case"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled table of solved cases is JSON");
    let all = items(field(&table, "cases"));
    let shown: Vec<Json> = match opts.optional("case") {
        Some(id) => {
            let found = all.iter().find(|case| text(field(case, "id")) == id);
            vec![
                found
                    .ok_or_else(|| CliError::usage(format!("No case has id {id:?}; run fconc twin heat for the ids")))?
                    .clone(),
            ]
        }
        None => {
            let short = |case: &Json| Json::obj(SUMMARY.iter().map(|key| (*key, field(case, key).clone())).collect());
            all.iter().map(short).collect()
        }
    };
    let mut output = vec![("scope", Json::str("SolvedBesideMeasured"))];
    output.extend(["last_evidence_us", "credit", "made_with"].map(|key| (key, field(&table, key).clone())));
    output.extend([("cases", Json::Arr(shown)), ("limitation", Json::str(LIMITATION))]);
    Ok(VerbOutput::TwinHeat(JsonDocument(Json::obj(output))))
}
