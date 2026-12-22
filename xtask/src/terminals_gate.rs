//! GATE-TWIN-TERM-01 (plan §44.14, §44.17; BD-107): `check-twin-term`.
//!
//! [`BUILDER`] rebuilds the terminal table from lines of EPA's facility registry and from Tennessee's list of approved
//! cement sources. [`TESTS`] traces its cells to raw source lines and plants the mistakes of `FX-TWIN-TERM-01`. The
//! gate runs both, checks that the file they agree on is the one the CLI compiles in, and reads the table itself:
//! every row cites a list, an entry and a place in it, no record is cited twice, and every state is `Incomplete`, with
//! no count where nothing was found.
//!
//! Not checked here: that a terminal exists or still runs. The two sources are records of permits and suppliers.

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};
use crate::plants_gate::{rebuilt_and_tested, text};

const GATE: &str = "GATE-TWIN-TERM-01";
const ROWS: (&str, &str, i32) = (GATE, "TerminalRowsWrong", 8);
const COVERAGE: (&str, &str, i32) = (GATE, "CoverageOverstated", 8);

/// Rebuilds the table; with `--check` it compares and writes nothing.
pub const BUILDER: &str = "tools/twin/terminal_table.py";
/// The table's tests.
pub const TESTS: &str = "tools/twin/test_terminal_table.py";
/// The table that `fconc twin terminals` compiles in.
pub const TABLE: &str = "archive/twin/terminals.json";
/// What is known of each state's own list.
pub const STATE_LISTS: &str = "archive/twin/state_lists.json";
/// The tests [`TESTS`] holds, less the one that needs the object store.
pub const TESTS_NEEDED: usize = 19;
/// The fifty states and Puerto Rico.
const STATES: usize = 51;

fn rows<'a>(doc: &'a Json, key: &str) -> &'a [Json] {
    match doc.get(key) {
        Some(Json::Arr(rows)) => rows,
        _ => &[],
    }
}

/// The gate over what the two scripts printed and the table's bytes.
#[must_use]
pub fn check_twin_term(rebuild: &Result<String, String>, tests: &Result<String, String>, table: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, TABLE, TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let terminals = rows(&doc, "terminals");
    let mut cited = Vec::new();
    let mut uncited = Vec::new();
    for terminal in terminals {
        let before = cited.len();
        for source in rows(terminal, "sources") {
            let (list, entry, row) = (text(source, "list"), text(source, "entry"), text(source, "row"));
            if !list.is_empty() && !entry.is_empty() && !row.is_empty() {
                cited.push((list, entry));
            }
        }
        if cited.len() - before != rows(terminal, "sources").len() || cited.len() == before {
            uncited.push(text(terminal, "id"));
        }
    }
    let citations = cited.len();
    cited.sort_unstable();
    cited.dedup();
    let counted = format!("{} terminals cite {citations} records, {} distinct", terminals.len(), cited.len());
    if terminals.is_empty() || !uncited.is_empty() || cited.len() != citations {
        run.violations.push(violation(ROWS, format!("{counted}; rows without a full citation: {uncited:?}")));
    }
    run.arith.push(("rows".to_owned(), format!("{counted}; pass rule: each row cites one or more, none twice")));

    let states = rows(&doc, "states");
    let mut wrong = Vec::new();
    for state in states {
        let code = text(state, "state");
        let count =
            |status: &str| terminals.iter().filter(|t| text(t, "state") == code && text(t, "status") == status).count();
        let (reported, closed) = (count("reported"), count("closed"));
        let right = match state.get("found") {
            Some(Json::Null) => reported + closed == 0,
            Some(found) => {
                reported + closed > 0
                    && text(found, "reported") == reported.to_string()
                    && text(found, "closed") == closed.to_string()
            }
            None => false,
        };
        if !right || text(state, "coverage") != "Incomplete" {
            wrong.push(code);
        }
    }
    let empty = states.iter().filter(|s| s.get("found") == Some(&Json::Null)).count();
    let coverage = format!("{} states, every one Incomplete; {empty} without a row have no count", states.len());
    if states.len() == STATES && wrong.is_empty() {
        run.arith.push(("coverage".to_owned(), coverage));
    } else {
        let detail = format!("{} states of {STATES}; wrong coverage or count: {wrong:?}", states.len());
        run.violations.push(violation(COVERAGE, detail));
    }
    run
}
