//! GATE-TWIN-HAUL-01 (plan §44.26; BD-113): `check-twin-haul`.
//!
//! [`BUILDER`] rebuilds the haul table from the archived files, and [`TESTS`] adds its tons up again from USGS's rows
//! and plants the mistakes of `FX-TWIN-HAUL-01`. The gate runs both. Then it solves the committed table itself with
//! [`fconc_world::haul`]: a second program must prove the same least haul and give every origin the same value.
//!
//! That real cement moves like this is not claimed, and not checked here. The table's own `checks` say how far the
//! model agrees with customs records and with prices.

use fconc_core::gaterec::json::Json;
use fconc_world::haul::{Point, costs, least_haul};

use super::{CheckRun, violation};
use crate::plants_gate::{list, rebuilt_and_tested, text};

const GATE: &str = "GATE-TWIN-HAUL-01";
const HAUL: (&str, &str, i32) = (GATE, "LeastHaulDiffers", 8);

/// Rebuilds the table; with `--check` it compares and writes nothing.
pub const BUILDER: &str = "tools/twin/haul_table.py";
/// The table's tests.
pub const TESTS: &str = "tools/twin/test_haul_table.py";
/// The table that `fconc twin haul` compiles in.
pub const TABLE: &str = "archive/twin/haul.json";
/// What the build reads, and the scripts whose functions it uses.
pub const INPUTS: [&str; 9] = [
    "tools/twin/plant_table.py",
    "tools/twin/market_table.py",
    "archive/twin/market.json",
    "archive/twin/plants.json",
    "planning/research/R6_samples/USGS-MYB/myb1-2023-cemen-ERT.xlsx",
    "planning/research/R6_samples/CEN-CBP/cbp23co_naics327310_327320.csv",
    "planning/research/R6_samples/CEN-CBP/cbp23st_naics3273_allLFO.csv",
    "archive/first-print/2026-12-23/CEN-CENPOP/4f754a3bda9714e5820d73bfac44ef1dab2b8c371f6c136305474cda7a752014/CenPop2020_Mean_CO.txt",
    "archive/first-print/2026-12-23/CEN-GAZ/cf262fc92b2326f7a8c62a89d156a60eb17d64d6d35f7a62310c43bb08972c06/2024_Gaz_place_national.zip",
];
/// The tests [`TESTS`] holds.
pub const TESTS_NEEDED: usize = 26;

/// The gate over what the two scripts printed and the table's bytes.
#[must_use]
pub fn check_twin_haul(rebuild: &Result<String, String>, tests: &Result<String, String>, table: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, TABLE, TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let values = list(&doc, "origins").iter().map(|origin| text(origin, "value_m").to_owned()).collect();
    let written = (text(&doc, "haul_tm").to_owned(), values);
    match solved(&doc) {
        Some(found) if found == written => run.arith.push((
            "least haul".to_owned(),
            format!(
                "{} ton-metres, proven, and the values of {} origins; pass rule: equal to the table's",
                found.0,
                found.1.len()
            ),
        )),
        Some(found) => {
            let other = found.1.iter().zip(&written.1).position(|(ours, theirs)| ours != theirs);
            let detail = format!(
                "the table says {} ton-metres and the second solver {}; the first different value is that of origin \
                 {other:?}",
                written.0, found.0
            );
            run.violations.push(violation(HAUL, detail));
        }
        None => run.violations.push(violation(HAUL, "the second solver proves no plan for this table".to_owned())),
    }
    run
}

/// The least haul and each origin's value. `None` if the table cannot be read or no plan is proven.
fn solved(doc: &Json) -> Option<(String, Vec<String>)> {
    let (mut sites, mut supply) = (Vec::new(), Vec::new());
    for origin in list(doc, "origins") {
        supply.push(text(origin, "tons").parse().ok()?);
        sites.push(list(origin, "sites").iter().map(|site| point(list(site, "at"))).collect::<Option<Vec<Point>>>()?);
    }
    let (mut ground, mut demand) = (Vec::new(), Vec::new());
    for place in list(doc, "places") {
        let Json::Arr(row) = place else { return None };
        let [_, _, Json::Str(tons), at @ ..] = row.as_slice() else { return None };
        demand.push(tons.parse().ok()?);
        ground.push(point(at)?);
    }
    let cost = costs(&sites, &ground)?;
    let plan = least_haul(&cost, &supply, &demand)?;
    let values = plan.values.iter().map(ToString::to_string).collect();
    plan.proven(&cost, &supply, &demand).then(|| (plan.haul(&cost).to_string(), values))
}

fn point(at: &[Json]) -> Option<Point> {
    let [Json::Int(x), Json::Int(y), Json::Int(z)] = at else { return None };
    Some([i64::try_from(*x).ok()?, i64::try_from(*y).ok()?, i64::try_from(*z).ok()?])
}
