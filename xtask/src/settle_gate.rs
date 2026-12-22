//! GATE-TAPE-SETTLE-01 (plan §44.4, §44.14; BD-093): `check-tape-settle`.
//!
//! [`SCRIPT`] recomputes every recorded settlement from the archived first prints. [`TESTS`] settles a hand-computed
//! month of each of the six tapes, plants a revision, a withheld cell and a late capture, and shows that no registered
//! row disappears. The gate runs both, and counts the recorded rows itself.
//!
//! Not checked here: that a publisher's file is genuine. Its digest and capture time come from the capture manifest.

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};
use crate::plants_gate::tests_run;

const FAILED: (&str, &str, i32) = ("GATE-TAPE-SETTLE-01", "ScriptFailed", 8);
const ROWS: (&str, &str, i32) = ("GATE-TAPE-SETTLE-01", "RowsNotRecomputed", 8);
const TOO_FEW: (&str, &str, i32) = ("GATE-TAPE-SETTLE-01", "TestsDidNotRun", 8);

/// The settlement script.
pub const SCRIPT: &str = "tools/week1/settle.py";
/// Its tests.
pub const TESTS: &str = "tools/week1/test_settle.py";
/// The recorded settlements, one file per tape.
pub const LOGS: &str = "archive/forecasts/settlements";
/// The tests [`TESTS`] holds.
pub const TESTS_NEEDED: usize = 20;

/// The gate over what the two scripts printed and `(tape, recorded rows)` of each file in [`LOGS`].
#[must_use]
pub fn check_tape_settle(
    verify: &Result<String, String>,
    tests: &Result<String, String>,
    logs: &[(String, usize)],
) -> CheckRun {
    let mut run = CheckRun::default();
    match verify {
        Ok(out) => {
            let doc = Json::parse(out.trim()).ok();
            let verified = doc.as_ref().and_then(|d| d.get("verified_rows"));
            for (tape, rows) in logs {
                let count = verified.and_then(|v| v.get(tape));
                if count != Some(&Json::Str(rows.to_string())) {
                    let detail = format!("{tape} holds {rows} rows; the script recomputed {count:?}");
                    run.violations.push(violation(ROWS, detail));
                }
            }
            let total: usize = logs.iter().map(|(_, rows)| rows).sum();
            if total == 0 {
                run.violations.push(violation(ROWS, format!("{LOGS} holds no settlement")));
            }
            run.arith.push(("rows".to_owned(), format!("{total} recorded settlements on {} tapes", logs.len())));
        }
        Err(e) => run.violations.push(violation(FAILED, e.clone())),
    }
    match tests.as_ref().map(|out| tests_run(out)) {
        Ok(Some((ran, skipped))) if ran >= TESTS_NEEDED && skipped == 0 => {
            run.arith
                .push(("tests".to_owned(), format!("{ran} passed; pass rule: at least {TESTS_NEEDED}, none skipped")));
        }
        Ok(counts) => {
            let detail = format!("(ran, skipped) = {counts:?}; at least {TESTS_NEEDED} must pass and none be skipped");
            run.violations.push(violation(TOO_FEW, detail));
        }
        Err(e) => run.violations.push(violation(FAILED, e.clone())),
    }
    run
}
