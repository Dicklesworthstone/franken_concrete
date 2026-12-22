//! GATE-SNAP-01, in part (plan §44.14, §44.17; BD-106): `check-snap`.
//!
//! The gate asks that each archived source family be read once into a table that rebuilds byte for byte, with every
//! cell traced and no withheld cell turned into a number. This check covers EIA-923: [`BUILDER`] rebuilds the fly ash
//! table from rows of the archived workbooks and lines of EPA's files, and [`TESTS`] traces its cells and plants the
//! mistakes of `FX-SNAP-01`. The check runs both, compares the file with the one the CLI compiles in, and adds up the
//! plants itself, in tenths of a thousand tons, against the totals shown for the states and the nation.
//!
//! MSHA's files, EPA's registry, inventory and greenhouse-gas reports are read into the plant table, which has a gate
//! of its own (`check-twin-table`). USGS, PPI, C30 and StatCan have readers only in the forecast scripts, and ECHO is
//! not archived, so the gate as a whole stays open.

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};
use crate::plants_gate::{rebuilt_and_tested, text};

const GATE: &str = "GATE-SNAP-01";
const ROWS: (&str, &str, i32) = (GATE, "AshRowsWrong", 8);
const SUMS: (&str, &str, i32) = (GATE, "AshTotalsWrong", 8);

/// Rebuilds the table; with `--check` it compares and writes nothing.
pub const BUILDER: &str = "tools/twin/ash_table.py";
/// The table's tests.
pub const TESTS: &str = "tools/twin/test_ash_table.py";
/// The table that `fconc twin ash` compiles in.
pub const TABLE: &str = "archive/twin/ash.json";
/// The tests [`TESTS`] holds, less the two that need the object store.
pub const TESTS_NEEDED: usize = 14;
/// Where a plant's ash went, as the table names it.
const FATES: [&str; 8] = [
    "landfill",
    "ponds",
    "disposed_offsite",
    "sold",
    "used_onsite",
    "sold_or_used_offsite",
    "stored_onsite",
    "stored_offsite",
];

fn rows<'a>(doc: &'a Json, key: &str) -> &'a [Json] {
    match doc.get(key) {
        Some(Json::Arr(rows)) => rows,
        _ => &[],
    }
}

/// `Some(tenths)` of an amount with at most one decimal, `Some(0)` for an empty cell, `None` for anything else.
fn tenths(row: &Json, key: &str) -> Option<i64> {
    let shown = match row.get(key)? {
        Json::Null => return Some(0),
        Json::Str(shown) => shown,
        _ => return None,
    };
    let digits = shown.strip_prefix('-').unwrap_or(shown);
    let (whole, part) = digits.split_once('.').unwrap_or((digits, "0"));
    if part.len() != 1 || !format!("{whole}{part}").bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let size: i64 = format!("{whole}{part}").parse().ok()?;
    Some(if digits.len() == shown.len() { size } else { -size })
}

/// The check over what the two scripts printed and the table's bytes.
#[must_use]
pub fn check_snap(rebuild: &Result<String, String>, tests: &Result<String, String>, table: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, TABLE, TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let plants = rows(&doc, "plants");
    let mut ids: Vec<&str> = plants.iter().map(|p| text(p, "eia_id")).collect();
    ids.sort_unstable();
    ids.dedup();
    // A plant is wrong without its rows, or if an amount is neither a number nor an empty cell.
    let whole = |p: &&Json| {
        let ash = rows(p, "ash");
        !ash.is_empty()
            && ash.iter().all(|a| !text(a, "row").is_empty() && FATES.iter().all(|fate| tenths(a, fate).is_some()))
            && p.get("rows").is_some_and(|r| !rows(r, "fuel").is_empty() && !text(r, "program").is_empty())
    };
    let wrong: Vec<&str> = plants.iter().filter(|p| !whole(p)).map(|p| text(p, "eia_id")).collect();
    let counted = format!("{} plants, {} distinct EIA ids", plants.len(), ids.len());
    if plants.is_empty() || ids.len() != plants.len() || !wrong.is_empty() {
        run.violations.push(violation(ROWS, format!("{counted}; without full rows: {wrong:?}")));
    }
    run.arith.push(("rows".to_owned(), format!("{counted}; pass rule: each id once, each amount cited")));

    let mut unequal = Vec::new();
    for fate in FATES {
        let ash = plants.iter().flat_map(|p| rows(p, "ash"));
        let of = |key: &str| -> Option<i64> { rows(&doc, key).iter().map(|r| tenths(r, fate)).sum() };
        let sum: Option<i64> = ash.map(|a| tenths(a, fate)).sum();
        if sum.is_none() || sum != of("states") || sum != of("national") {
            unequal.push(format!("{fate}: plants {sum:?}, states {:?}, nation {:?}", of("states"), of("national")));
        }
    }
    if unequal.is_empty() && !plants.is_empty() {
        run.arith.push(("sums".to_owned(), "plants, states and nation agree on every amount, in tenths".to_owned()));
    } else {
        run.violations.push(violation(SUMS, unequal.join("; ")));
    }
    run
}
