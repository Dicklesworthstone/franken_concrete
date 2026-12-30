//! The US cement terminals in this build: public records, selected and never estimated (plan §44.17, BD-107).
//!
//! `tools/twin/terminal_table.py` builds `archive/twin/terminals.json` from lines of EPA's facility registry and from
//! Tennessee's list of approved cement sources, and `tools/twin/test_terminal_table.py` checks it against them. This
//! module only selects from it.

use super::plants::{field, items, selection, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/terminals.json");
const LIMITATION: &str = "We found no public file that lists every terminal (searched in December 2026). A site is here only if it holds a permit under a name that says what it is, or supplies cement to Tennessee, so every state is Incomplete and a state without rows may well have terminals. `reported` means only that no record calls the site shut; many records are old or carry no date. These records give no tonnage, no capacity and no word on which plant supplies a terminal; for docks that take cement from ships, `fconc twin docks` has the tons that their silos hold where a federal survey tells them.";
/// What the short list shows of a terminal; `--id` shows the whole record.
const SUMMARY: [&str; 10] =
    ["id", "name", "state", "town", "address", "latitude", "longitude", "position", "status", "last_reported"];

pub(super) fn terminals(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "id"], &[])?;
    let (state, id) = selection(&opts)?;
    let table = Json::parse(TABLE).expect("the compiled terminal table is JSON");
    let all = items(field(&table, "terminals"));
    let chosen = id.map(|id| {
        all.iter().find(|terminal| text(field(terminal, "id")) == id).ok_or_else(|| {
            CliError::usage(format!("No terminal has id {id:?}; run fconc twin terminals for the ids in this build"))
        })
    });
    let chosen = chosen.transpose()?;
    // One terminal is shown with what is known of its own state's coverage.
    let state = chosen.map_or(state, |terminal| Some(text(field(terminal, "state"))));
    let of_state = |key: &str| -> Vec<Json> {
        let rows = items(field(&table, key)).iter();
        rows.filter(|row| state.is_none_or(|state| text(field(row, "state")) == state)).cloned().collect()
    };
    let shown = match chosen {
        Some(terminal) => vec![terminal.clone()],
        None => of_state("terminals")
            .iter()
            .map(|terminal| Json::obj(SUMMARY.iter().map(|key| (*key, field(terminal, key).clone())).collect()))
            .collect(),
    };
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(["last_evidence_us", "credit", "sources"].map(|key| (key, field(&table, key).clone())));
    output.extend([
        ("terminals_in_table", Json::Str(all.len().to_string())),
        ("terminals", Json::Arr(shown)),
        ("states", Json::Arr(of_state("states"))),
        ("left_out", if chosen.is_some() { Json::Null } else { Json::Arr(of_state("left_out")) }),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::TwinTerminals(JsonDocument(Json::obj(output))))
}
