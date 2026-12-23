//! GATE-TWIN-TABLE-01 (plan §44.13, §44.14; BD-102): `check-twin-table`.
//!
//! [`BUILDER`] rebuilds the plant table from the archived MSHA and EPA files, and [`TESTS`] traces its cells to raw
//! source lines, checks its distances another way and plants the mistakes of `FX-TWIN-TABLE-01`. The gate runs both,
//! checks that the file they agree on is the one the CLI compiles in, and counts the rows itself. It also sets the
//! kiln reports beside USGS's count of clinker plants in each of its 19 districts: they agree in 17, and USGS has one
//! more in Illinois and in Florida.
//!
//! Not checked here: the MSHA hours file, EPA's national file and EPA's emissions inventory are too large for the
//! repository, so the rebuild starts from unchanged lines copied out of them. Two tests compare the hours lines and
//! the inventory's lines with the originals. They run only where the object store holds those files, and the record
//! says how many were skipped.

use std::path::Path;

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};
use crate::{lifts::hex, sha256::sha256};

const GATE: &str = "GATE-TWIN-TABLE-01";
const ROWS: (&str, &str, i32) = (GATE, "PlantRowsWrong", 8);
const COUNTS: (&str, &str, i32) = (GATE, "UsgsCountMissed", 8);

/// Rebuilds the table; with `--check` it compares and writes nothing.
pub const BUILDER: &str = "tools/twin/plant_table.py";
/// The table's tests.
pub const TESTS: &str = "tools/twin/test_plant_table.py";
/// The table that `fconc twin plants` compiles in.
pub const TABLE: &str = "archive/twin/plants.json";
/// The tests [`TESTS`] holds, less the two that need the object store.
pub const TESTS_NEEDED: usize = 38;
/// Plants that MSHA types by their quarry and not as `Facility` (§44.13).
pub const QUARRY_TYPED: [&str; 11] = [
    "2300134", "2300188", "2302171", "2302434", "1200063", "3300161", "3400023", "3401289", "0203243", "1300125",
    "0400034",
];

/// Runs a script from the checkout: what it printed, or why it failed.
pub fn run_script(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new("python3").arg("-I").args(args).current_dir(root).output();
    let out = out.map_err(|e| format!("python3 could not start: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if out.status.success() {
        Ok(text)
    } else {
        Err(format!("{args:?} exited {:?}: {}", out.status.code(), text.trim().lines().last().unwrap_or("")))
    }
}

pub(crate) fn text<'a>(j: &'a Json, key: &str) -> &'a str {
    match j.get(key) {
        Some(Json::Str(s)) => s,
        _ => "",
    }
}

/// The list at `key`; empty where there is none.
pub(crate) fn list<'a>(j: &'a Json, key: &str) -> &'a [Json] {
    match j.get(key) {
        Some(Json::Arr(items)) => items,
        _ => &[],
    }
}

/// `(ran, skipped)` of a `unittest` run that ended `OK`.
pub(crate) fn tests_run(output: &str) -> Option<(usize, usize)> {
    let number = |s: &str| s.split(|c: char| !c.is_ascii_digit()).find(|n| !n.is_empty())?.parse().ok();
    let ran = number(output.lines().find(|l| l.starts_with("Ran "))?)?;
    let end = output.lines().rev().find(|l| l.starts_with("OK"))?;
    Some((ran, number(end).unwrap_or(0)))
}

/// What the table gates share: the script rebuilt `table`, byte for byte, and at least `needed` of its tests passed.
pub(crate) fn rebuilt_and_tested(
    gate: &'static str,
    path: &str,
    needed: usize,
    rebuild: &Result<String, String>,
    tests: &Result<String, String>,
    table: &[u8],
) -> CheckRun {
    let failed = (gate, "ScriptFailed", 8);
    let mut run = CheckRun::default();
    let digest = hex(&sha256(table));
    match rebuild {
        Ok(out) if out.contains(&format!("sha256 {digest}")) => run.step("rebuild", out.trim()),
        Ok(out) => {
            let detail = format!("{path} is {digest}; the rebuild gave: {}", out.trim());
            run.violations.push(violation((gate, "TableNotRebuilt", 8), detail));
        }
        Err(e) => run.violations.push(violation(failed, e.clone())),
    }
    match tests.as_ref().map(|out| tests_run(out)) {
        Ok(Some((ran, skipped))) if ran - skipped.min(ran) >= needed => run.arith.push((
            "tests".to_owned(),
            format!("{} passed, {skipped} skipped; pass rule: at least {needed} pass", ran - skipped),
        )),
        Ok(counts) => {
            let detail = format!("(ran, skipped) = {counts:?}; at least {needed} must pass");
            run.violations.push(violation((gate, "TestsDidNotRun", 8), detail));
        }
        Err(e) => run.violations.push(violation(failed, e.clone())),
    }
    run
}

/// The gate over what the two scripts printed and the table's bytes.
#[must_use]
pub fn check_twin_table(rebuild: &Result<String, String>, tests: &Result<String, String>, table: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, TABLE, TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let plants = list(&doc, "plants");
    let coded = plants.iter().filter(|p| text(p, "listed_by") == "MSHA industry code");
    let mut ids: Vec<&str> = coded.map(|p| text(p, "msha_id")).collect();
    let missing: Vec<&str> = QUARRY_TYPED.into_iter().filter(|id| !ids.contains(id)).collect();
    let listed = ids.len();
    ids.sort_unstable();
    ids.dedup();
    let rows = format!("{listed} rows by MSHA code, {} distinct; {} rows in all", ids.len(), plants.len());
    if (listed, ids.len()) != (99, 99) || !missing.is_empty() {
        run.violations.push(violation(ROWS, format!("{rows}; quarry-typed plants missing: {missing:?}")));
    }
    run.arith.push(("rows".to_owned(), format!("{rows}; pass rule: 99 distinct ids by code, the 11 named among them")));

    // USGS's own census, district by district: its plants less the kiln reports counted here.
    let districts = list(&doc, "districts");
    let gaps: Vec<(&str, i64)> = districts
        .iter()
        .map(|d| (text(d, "district"), text(d, "usgs_plants").parse::<i64>(), text(d, "kiln_reports").parse::<i64>()))
        .map(|(name, usgs, here)| (name, usgs.unwrap_or(i64::MAX).saturating_sub(here.unwrap_or(0))))
        .filter(|(_, gap)| *gap != 0)
        .collect();
    let counted = format!("{} districts; USGS's plants less the reports here, where not 0: {gaps:?}", districts.len());
    if districts.len() != 19 || gaps != [("Illinois", 1), ("Florida", 1)] {
        run.violations.push(violation(COUNTS, counted.clone()));
    }
    run.arith.push(("usgs".to_owned(), format!("{counted}; pass rule: 19, and 1 each in Illinois and Florida")));
    run
}
