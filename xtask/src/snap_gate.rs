//! GATE-SNAP-01, in part (plan §44.14, §44.17; BD-106): `check-snap`.
//!
//! The gate asks that each archived source family be read once into a table that rebuilds byte for byte, with every
//! cell traced and no withheld cell turned into a number. This check covers seven families. For EIA-923 [`BUILDER`]
//! rebuilds the fly ash table from rows of the archived workbooks and lines of EPA's files, and [`TESTS`] traces its
//! cells and plants the mistakes of `FX-SNAP-01`. For the USGS cement survey [`MARKET_BUILDER`] and [`MARKET_TESTS`] do
//! the same with the archived workbook, for PPI, C30 and StatCan [`TRENDS_BUILDER`] and [`TRENDS_TESTS`] do, and for
//! Caltrans's bids [`BIDS_BUILDER`] and [`BIDS_TESTS`] do, from the rows of its pages. For ECHO's air records
//! [`AIR_BUILDER`] and [`AIR_TESTS`] do. The check runs all ten, compares the files with the ones the CLI compiles in,
//! and adds up the plants, places, ports, owners, bids and penalties itself against the totals shown.
//!
//! MSHA's files, EPA's registry, inventory and greenhouse-gas reports are read into the plant table, which has a gate
//! of its own (`check-twin-table`). Every family now has a table, but none is an `FMT-SNAP-1`, so the gate as a whole
//! stays open.

use std::collections::BTreeSet;

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};
use crate::plants_gate::{list as rows, rebuilt_and_tested, text};

const GATE: &str = "GATE-SNAP-01";
const ROWS: (&str, &str, i32) = (GATE, "AshRowsWrong", 8);
const SUMS: (&str, &str, i32) = (GATE, "AshTotalsWrong", 8);
const MARKET_ROWS: (&str, &str, i32) = (GATE, "MarketRowsWrong", 8);
const MARKET_SUMS: (&str, &str, i32) = (GATE, "MarketTotalsWrong", 8);
const TRENDS_ROWS: (&str, &str, i32) = (GATE, "TrendsRowsWrong", 8);
const TRENDS_SUMS: (&str, &str, i32) = (GATE, "TrendsTotalsWrong", 8);
const BIDS_ROWS: (&str, &str, i32) = (GATE, "BidsRowsWrong", 8);
const BIDS_SUMS: (&str, &str, i32) = (GATE, "BidsTotalsWrong", 8);
const AIR_ROWS: (&str, &str, i32) = (GATE, "AirRowsWrong", 8);
const AIR_SUMS: (&str, &str, i32) = (GATE, "AirTotalsWrong", 8);

/// The checks of several tables as one. A gate record takes each name once, and every table's check counts its
/// `tests`, so those get the table's name.
#[must_use]
pub fn together(parts: impl IntoIterator<Item = (&'static str, CheckRun)>) -> CheckRun {
    let mut all = CheckRun::default();
    for (table, part) in parts {
        all.steps.extend(part.steps);
        all.violations.extend(part.violations);
        for (name, said) in part.arith {
            all.arith.push((if name == "tests" { format!("{table} tests") } else { name }, said));
        }
    }
    all
}

/// Rebuilds the table; with `--check` it compares and writes nothing.
pub const BUILDER: &str = "tools/twin/ash_table.py";
/// The table's tests.
pub const TESTS: &str = "tools/twin/test_ash_table.py";
/// The table that `fconc twin ash` compiles in.
pub const TABLE: &str = "archive/twin/ash.json";
/// The tests [`TESTS`] holds, less the two that need the object store.
pub const TESTS_NEEDED: usize = 14;
/// Rebuilds the cement market table; with `--check` it compares and writes nothing.
pub const MARKET_BUILDER: &str = "tools/twin/market_table.py";
/// That table's tests.
pub const MARKET_TESTS: &str = "tools/twin/test_market_table.py";
/// The table that `fconc twin market` compiles in.
pub const MARKET_TABLE: &str = "archive/twin/market.json";
/// The archived workbook, the only file that table is built from.
pub const MARKET_WORKBOOK: &str = "archive/first-print/2026-11-30/USGS-14/mis-202608-cemen.xlsx";
/// The tests [`MARKET_TESTS`] holds. They need nothing outside the repository.
pub const MARKET_TESTS_NEEDED: usize = 23;
/// Rebuilds the trends table; with `--check` it compares and writes nothing.
pub const TRENDS_BUILDER: &str = "tools/twin/trends_table.py";
/// That table's tests.
pub const TRENDS_TESTS: &str = "tools/twin/test_trends_table.py";
/// The table that `fconc twin trends` compiles in.
pub const TRENDS_TABLE: &str = "archive/twin/trends.json";
/// The tests [`TRENDS_TESTS`] holds. They need nothing outside the repository.
pub const TRENDS_TESTS_NEEDED: usize = 15;
/// Rebuilds the table of highway bids; with `--check` it compares and writes nothing.
pub const BIDS_BUILDER: &str = "tools/twin/bids_table.py";
/// That table's tests.
pub const BIDS_TESTS: &str = "tools/twin/test_bids_table.py";
/// The table that `fconc twin bids` compiles in.
pub const BIDS_TABLE: &str = "archive/twin/bids.json";
/// The rows of Caltrans's pages that the table is built from, with each page's address, time and digest.
pub const BIDS_EXTRACT: &str = "archive/twin/extract-bids";
/// The tests [`BIDS_TESTS`] holds, less the one that needs the fetched pages.
pub const BIDS_TESTS_NEEDED: usize = 10;
/// Rebuilds the table of air records; with `--check` it compares and writes nothing.
pub const AIR_BUILDER: &str = "tools/twin/air_table.py";
/// That table's tests.
pub const AIR_TESTS: &str = "tools/twin/test_air_table.py";
/// The table that `fconc twin air` compiles in.
pub const AIR_TABLE: &str = "archive/twin/air.json";
/// The lines of EPA's file that the table is built from.
pub const AIR_EXTRACT: &str = "archive/twin/extract-air";
/// The tests [`AIR_TESTS`] holds, less the one that needs EPA's whole file.
pub const AIR_TESTS_NEEDED: usize = 9;
/// The months of the edition, January 2025 to August 2026.
const MONTHS: usize = 20;
/// The states, with Washington, D.C., and Puerto Rico.
const STATES: usize = 52;
const KINDS: [&str; 3] = ["portland", "blended", "masonry"];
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

/// The months of one row: whole tons, and `None` where USGS withheld one.
type Months = Vec<Option<i64>>;

/// Whole tons or a withheld cell; `None` for anything else.
fn tons(cell: Option<&Json>) -> Option<Option<i64>> {
    match cell? {
        Json::Null => Some(None),
        Json::Str(shown) if !shown.is_empty() && shown.bytes().all(|b| b.is_ascii_digit()) => {
            shown.parse().ok().map(Some)
        }
        _ => None,
    }
}

/// A row's months, if each is whole tons or withheld and none is missing.
fn months(row: &Json, key: &str) -> Option<Months> {
    let cells: Option<Months> = rows(row, key).iter().map(|cell| tons(Some(cell))).collect();
    cells.filter(|cells| cells.len() == MONTHS)
}

/// The largest gap in any month between the sum of `parts` and `total`, or `None` if a row is not whole. A withheld
/// part adds nothing: USGS leaves it out of its totals too.
fn gap(parts: &[Option<Months>], total: Option<Months>) -> Option<i64> {
    let mut left = total?.into_iter().collect::<Option<Vec<i64>>>()?;
    for part in parts {
        for (left, cell) in left.iter_mut().zip(part.as_ref()?) {
            *left -= cell.unwrap_or(0);
        }
    }
    left.into_iter().map(i64::abs).max()
}

/// The same check for the cement market table. Its sums may miss a total by what USGS's rounding of single rows and of
/// its estimates explains: 5 t between rows of whole tons, 500 t in a month's list of destinations.
#[must_use]
pub fn check_market(rebuild: &Result<String, String>, tests: &Result<String, String>, table: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, MARKET_TABLE, MARKET_TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let (states, places) = (rows(&doc, "states"), rows(&doc, "destinations"));
    let mut wrong: Vec<String> = Vec::new();
    for place in places {
        for kind in KINDS {
            let cited = place.get("rows").map_or(0, |cited| rows(cited, kind).len());
            if months(place, kind).is_none() || cited != 3 {
                wrong.push(format!("{} {kind}", text(place, "destination")));
            }
        }
    }
    for part in ["clinker_made", "shipped_from"] {
        let bad = |row: &&Json| months(row, "months").is_none() || rows(row, "rows").len() != 3;
        wrong.extend(rows(&doc, part).iter().filter(bad).map(|row| format!("{} {part}", text(row, "district"))));
    }
    let mut named: Vec<&str> = states.iter().map(|state| text(state, "state")).collect();
    named.sort_unstable();
    named.dedup();
    let counted = format!("{} destinations in {} states, {MONTHS} months", places.len(), named.len());
    if named.len() != STATES || states.len() != STATES || !wrong.is_empty() {
        run.violations.push(violation(MARKET_ROWS, format!("{counted}; without full rows: {wrong:?}")));
    }
    run.arith.push(("market rows".to_owned(), format!("{counted}; pass rule: each month a number or withheld")));

    let nothing = Json::Null;
    let nation = doc.get("nation").unwrap_or(&nothing);
    let every = |list: &[Json], key: &str| -> Vec<Option<Months>> { list.iter().map(|row| months(row, key)).collect() };
    let mut sums: Vec<(String, Option<i64>, i64)> = Vec::new();
    for state in states {
        let code = text(state, "state");
        let own: Vec<Json> = places.iter().filter(|place| text(place, "state") == code).cloned().collect();
        let parts = [every(&own, "portland"), every(&own, "blended")].concat();
        // A withheld part leaves the state's month unknown, and this edition withholds none.
        sums.push((format!("{code} cement"), gap(&parts, months(state, "cement")), 0));
    }
    for kind in KINDS {
        sums.push((format!("destinations' {kind}"), gap(&every(places, kind), months(nation, kind)), 500));
    }
    let of_nation = |keys: [&str; 2]| keys.map(|key| months(nation, key));
    sums.push(("portland and blended".into(), gap(&of_nation(["portland", "blended"]), months(nation, "cement")), 0));
    let shipped = of_nation(["shipped_from_us_plants", "shipped_from_import_terminals"]);
    sums.push(("plants and terminals".into(), gap(&shipped, months(nation, "cement")), 5));
    let made = every(rows(&doc, "clinker_made"), "months");
    sums.push(("districts' clinker".into(), gap(&made, months(nation, "clinker_made")), 5));
    for table in ["imports", "clinker_imports"] {
        let all = doc.get(table).unwrap_or(&nothing);
        for when in ["month", "ytd"] {
            let total = all.get(when).and_then(|worth| tons(worth.get("t"))?);
            let ports: Option<i64> =
                rows(all, "by_customs_district").iter().map(|port| tons(port.get(when)).flatten()).sum();
            sums.push((format!("{table} by port, {when}"), total.zip(ports).map(|(a, b)| (a - b).abs()), 0));
        }
        let total = all.get("ytd").and_then(|worth| tons(worth.get("t"))?);
        let countries: Option<i64> =
            rows(all, "by_country").iter().map(|row| tons(row.get("ytd")?.get("t")).flatten()).sum();
        sums.push((format!("{table} by country, ytd"), total.zip(countries).map(|(a, b)| (a - b).abs()), 0));
    }
    let off = |(_, gap, most): &&(String, Option<i64>, i64)| gap.is_none_or(|gap| gap > *most);
    let unequal: Vec<String> =
        sums.iter().filter(off).map(|(what, gap, most)| format!("{what}: {gap:?} t apart, at most {most}")).collect();
    if unequal.is_empty() {
        let widest = sums.iter().filter_map(|(_, gap, _)| *gap).max().unwrap_or(0);
        run.arith.push(("market sums".to_owned(), format!("{} sums agree, the widest gap {widest} t", sums.len())));
    } else {
        run.violations.push(violation(MARKET_SUMS, unequal.join("; ")));
    }
    run
}

/// The same check for the trends table: each month has a number or says why not, the owners and kinds of construction
/// add up to within the million that the bureau rounds to, and the two rail divisions add up to Canada exactly.
#[must_use]
pub fn check_trends(rebuild: &Result<String, String>, tests: &Result<String, String>, table: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, TRENDS_TABLE, TRENDS_TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let part = |key: &str| doc.get(key).map_or(&[][..], |part| rows(part, "rows"));
    let (prices, spent, sold) = (part("prices"), part("construction"), part("canada_sales"));
    let index = |cell: &Json| {
        let Json::Str(shown) = cell else { return false };
        shown.split_once('.').is_some_and(|(whole, thousandths)| {
            thousandths.len() == 3
                && !whole.is_empty()
                && [whole, thousandths].concat().bytes().all(|b| b.is_ascii_digit())
        })
    };
    let bad_price = |row: &&Json| rows(row, "index").len() != 35 || !rows(row, "index").iter().all(index);
    let explained = |(cell, why): (&Json, &Json)| match (tons(Some(cell)), why) {
        (Some(None), Json::Str(why)) => why == "x" || why == "F",
        (Some(Some(_)), Json::Str(why)) => ["A", "B", "C", "D", "E"].contains(&why.as_str()),
        _ => false,
    };
    let bad_sale = |row: &&Json| {
        let (cells, whys) = (rows(row, "sales"), rows(row, "quality"));
        cells.len() != 36 || whys.len() != 36 || !cells.iter().zip(whys).all(explained)
    };
    let mut wrong: Vec<&str> = prices.iter().filter(bad_price).map(|row| text(row, "series_id")).collect();
    wrong.extend(sold.iter().filter(bad_sale).map(|row| text(row, "vector")));
    let counted = format!(
        "{} price indexes, {} lines of construction, {} Canadian series of sales",
        prices.len(),
        spent.len(),
        sold.len()
    );
    if (prices.len(), spent.len(), sold.len()) != (8, 50, 8) || !wrong.is_empty() {
        run.violations.push(violation(TRENDS_ROWS, format!("{counted}; without full rows: {wrong:?}")));
    }
    run.arith.push(("trends rows".to_owned(), format!("{counted}; pass rule: each month a number or a reason")));

    // A row's whole numbers, if there are as many as there should be.
    let whole = |row: &Json, keys: &[&str], count: usize| -> Option<Vec<i64>> {
        let cells = keys.iter().flat_map(|key| rows(row, key));
        cells.map(|cell| tons(Some(cell)).flatten()).collect::<Option<Vec<i64>>>().filter(|all| all.len() == count)
    };
    let line = |owner: &str, kind: &str| {
        let row = spent.iter().find(|row| text(row, "owner") == owner && text(row, "kind") == kind)?;
        whole(row, &["month", "annual_rate"], 12)
    };
    let rail = |place: &str| whole(part("canada_rail").iter().find(|row| text(row, "place") == place)?, &["tons"], 36);
    let mut sums = vec![("rail", rail("Canada"), rail("Eastern division"), rail("Western division"), 0)];
    for owner in ["all", "private", "public"] {
        sums.push((owner, line(owner, "Total"), line(owner, "Residential"), line(owner, "Nonresidential"), 1));
    }
    for kind in ["Total", "Residential", "Nonresidential"] {
        sums.push((kind, line("all", kind), line("private", kind), line("public", kind), 1));
    }
    let mut unequal = Vec::new();
    for (what, total, one, other, most) in &sums {
        let apart = match (total, one, other) {
            (Some(total), Some(one), Some(other)) => {
                total.iter().zip(one.iter().zip(other)).map(|(sum, (a, b))| (sum - a - b).abs()).max()
            }
            _ => None,
        };
        if apart.is_none_or(|apart| apart > *most) {
            unequal.push(format!("{what}: {apart:?} apart, at most {most}"));
        }
    }
    if unequal.is_empty() {
        run.arith.push(("trends sums".to_owned(), format!("{} sums agree in every month", sums.len())));
    } else {
        run.violations.push(violation(TRENDS_SUMS, unequal.join("; ")));
    }
    run
}

/// A price in whole cents, or `None` for anything but dollars with two decimals.
fn cents(row: &Json, key: &str) -> Option<i64> {
    let (dollars, cents) = text(row, key).split_once('.')?;
    in_cents(dollars, cents)
}

fn in_cents(dollars: &str, cents: &str) -> Option<i64> {
    let digits = [dollars, cents].concat();
    let plain = cents.len() == 2 && !dollars.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    if plain { digits.parse().ok() } else { None }
}

/// The same check for the table of highway bids: every row has whole counts and prices in order, every item has its
/// recent bids, and the items of each group and year add up to the group, to within the rounding of each row.
#[must_use]
pub fn check_bids(rebuild: &Result<String, String>, tests: &Result<String, String>, table: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, BIDS_TABLE, BIDS_TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let (groups, items) = (rows(&doc, "groups"), rows(&doc, "items"));
    let whole = |row: &Json, key: &str| tons(row.get(key)).flatten();
    let bad = |row: &Json| {
        let prices = ["low", "median", "high"].map(|key| cents(row, key));
        prices.contains(&None)
            || !prices.is_sorted()
            || ["bids", "yd3", "dollars"].iter().any(|key| whole(row, key).is_none())
    };
    let mut wrong: Vec<String> = Vec::new();
    for row in groups.iter().filter(|row| bad(row)) {
        wrong.push(format!("{} {}", text(row, "group"), text(row, "year")));
    }
    for row in rows(&doc, "sizes").iter().filter(|row| bad(row)) {
        wrong.push(format!("{} {}", text(row, "group"), text(row, "yd3_asked")));
    }
    let from = text(&doc, "recent_from");
    for item in items {
        let years = rows(item, "years");
        let recent = years.iter().filter(|row| text(row, "year") >= from).map(|row| whole(row, "bids"));
        let listed = i64::try_from(rows(item, "recent").len()).ok();
        if years.is_empty() || years.iter().any(bad) || recent.sum::<Option<i64>>() != listed {
            wrong.push(text(item, "code").to_owned());
        }
    }
    let counted = format!("{} groups by year, {} items", groups.len(), items.len());
    if (groups.len(), items.len()) != (204, 57) || !wrong.is_empty() {
        run.violations.push(violation(BIDS_ROWS, format!("{counted}; wrong rows: {wrong:?}")));
    }
    run.arith.push(("bids rows".to_owned(), format!("{counted}; pass rule: whole counts, prices in order")));

    let mut unequal = Vec::new();
    for group in groups {
        let (name, year) = (text(group, "group"), text(group, "year"));
        let of_group = items.iter().filter(|item| text(item, "group") == name);
        let parts: Vec<&Json> =
            of_group.flat_map(|item| rows(item, "years")).filter(|row| text(row, "year") == year).collect();
        // Every row is rounded to whole yards and dollars; counts are exact.
        let rounding = i64::try_from(parts.len()).unwrap_or(0);
        for (key, most) in [("bids", 0), ("yd3", rounding), ("dollars", rounding)] {
            let sum: Option<i64> = parts.iter().map(|row| whole(row, key)).sum();
            let apart = sum.zip(whole(group, key)).map(|(sum, total)| (sum - total).abs());
            if apart.is_none_or(|apart| apart > most) {
                unequal.push(format!("{name} {year} {key}: {apart:?} apart, at most {most}"));
            }
        }
    }
    let sum: Option<i64> = groups.iter().map(|row| whole(row, "bids")).sum();
    if sum.is_none() || sum != whole(&doc, "bids") {
        unequal.push(format!("all bids: {sum:?} in the groups, {:?} stated", whole(&doc, "bids")));
    }
    if unequal.is_empty() {
        run.arith.push(("bids sums".to_owned(), format!("{} sums agree", groups.len() * 3 + 1)));
    } else {
        run.violations.push(violation(BIDS_SUMS, unequal.join("; ")));
    }
    run
}

/// The results of a stack test, in the order of the table's rows.
const RESULTS: [&str; 3] = ["passed", "failed", "no_result"];

/// One cell of a row that is a list.
fn cell(row: &Json, at: usize) -> Option<&Json> {
    match row {
        Json::Arr(cells) => cells.get(at),
        _ => None,
    }
}

/// The stack tests of all years of a list, by result.
fn over_years(years: &[Json]) -> Option<[i64; 3]> {
    let mut sums = [0; 3];
    for year in years {
        for (at, sum) in sums.iter_mut().enumerate() {
            *sum += tons(cell(year, at + 1))??;
        }
    }
    Some(sums)
}

/// The stack tests that `key` states, by result.
fn stated(row: &Json, key: &str) -> Option<[i64; 3]> {
    let said = row.get(key)?;
    let mut counts = [0; 3];
    for (result, count) in RESULTS.iter().zip(&mut counts) {
        *count = tons(said.get(result))??;
    }
    Some(counts)
}

/// A penalty in whole cents: nothing for null, `None` for anything but dollars with two decimals or none.
fn penalty(cell: Option<&Json>) -> Option<i64> {
    match cell? {
        Json::Null => Some(0),
        Json::Str(shown) => {
            let (dollars, cents) = shown.split_once('.').unwrap_or((shown, "00"));
            in_cents(dollars, cents)
        }
        _ => None,
    }
}

/// The violations of one kind in a plant's list, and how many of them have no day of resolution.
fn of_kind(plant: &Json, kind: &str) -> (usize, usize) {
    let named = |row: &&Json| matches!(cell(row, 2), Some(Json::Str(is)) if is == kind);
    let found: Vec<&Json> = rows(plant, "violations").iter().filter(named).collect();
    (found.len(), found.iter().filter(|row| cell(row, 1) == Some(&Json::Null)).count())
}

/// The same check for the table of air records: each plant's lists agree with its own counts, and the plants add up to
/// the nation, with a settlement that several plants show counted once.
#[must_use]
pub fn check_air(rebuild: &Result<String, String>, tests: &Result<String, String>, table: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, AIR_TABLE, AIR_TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let (plants, nothing) = (rows(&doc, "plants"), Json::Null);
    let nation = doc.get("nation").unwrap_or(&nothing);
    let count = |row: Option<&Json>, key: &str| usize::try_from(tons(row?.get(key))??).ok();
    let sound = |plant: &Json| {
        let tested = stated(plant, "test_results");
        let failed = tested.and_then(|[_, failed, _]| usize::try_from(failed).ok());
        let urgent = plant.get("high_priority");
        failed == Some(rows(plant, "failed_tests").len())
            && tested == over_years(rows(plant, "tests"))
            && count(urgent, "all").zip(count(urgent, "open")) == Some(of_kind(plant, "high priority"))
    };
    let wrong: Vec<&str> = plants.iter().filter(|plant| !sound(plant)).map(|plant| text(plant, "msha_id")).collect();
    let ids: BTreeSet<&str> = plants.iter().map(|plant| text(plant, "msha_id")).collect();
    let records: usize = plants.iter().map(|plant| rows(plant, "records").len()).sum();
    let counted = format!("{} plants, {records} records", ids.len());
    if ids.len() != 100 || plants.len() != 100 || count(Some(nation), "records") != Some(records) || !wrong.is_empty() {
        run.violations.push(violation(AIR_ROWS, format!("{counted}; wrong plants: {wrong:?}")));
    }
    run.arith.push(("air rows".to_owned(), format!("{counted}; pass rule: each plant's lists agree with its counts")));

    let mut unequal = Vec::new();
    let mut tested = Some([0; 3]);
    for plant in plants {
        tested =
            tested.zip(stated(plant, "test_results")).map(|(sum, own)| std::array::from_fn(|at| sum[at] + own[at]));
    }
    if tested != stated(nation, "stack_tests") || tested != over_years(rows(nation, "stack_tests_by_year")) {
        unequal.push(format!("the plants' stack tests are {tested:?}"));
    }
    for kind in ["high priority", "other"] {
        let sum: usize = plants.iter().map(|plant| of_kind(plant, kind).0).sum();
        if count(nation.get("violations"), kind) != Some(sum) {
            unequal.push(format!("the plants' violations of kind {kind:?} are {sum}"));
        }
    }
    // One settlement stands at every plant it covers.
    let mut settled = BTreeSet::new();
    for action in plants.iter().flat_map(|plant| rows(plant, "actions")) {
        let named = |at: usize| match cell(action, at) {
            Some(Json::Str(shown)) => shown.as_str(),
            _ => "",
        };
        settled.insert((named(2), named(0), penalty(cell(action, 3))));
    }
    let once: Option<i64> = settled.iter().map(|(_, _, penalty)| *penalty).sum();
    if once.is_none() || once != penalty(nation.get("penalties_usd")) {
        unequal.push(format!("the {} settlements come to {once:?} cents", settled.len()));
    }
    if unequal.is_empty() {
        run.arith.push(("air sums".to_owned(), format!("tests, violations and {} settlements agree", settled.len())));
    } else {
        run.violations.push(violation(AIR_SUMS, unequal.join("; ")));
    }
    run
}
