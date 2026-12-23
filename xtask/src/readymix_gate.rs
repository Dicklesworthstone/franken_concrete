//! GATE-TWIN-RMX-01 (plan §44.27; BD-114): `check-twin-rmx`.
//!
//! [`BUILDER`] rebuilds the list of ready-mix places from the archived lines of EPA's registry, and [`TESTS`] counts
//! the sites again with other code, compares positions with counties, and plants the mistakes of `FX-TWIN-RMX-01`. The
//! gate runs both and adds the committed list up itself.
//!
//! How many ready-mix plants the country has is not answered, and not checked here (FCONC-REF-820). The table's own
//! `checks` say how the list compares with Census's counts and with the plants that reported to OSHA.

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};
use crate::plants_gate::{list, rebuilt_and_tested, text};

const GATE: &str = "GATE-TWIN-RMX-01";
const PLACES: (&str, &str, i32) = (GATE, "ReadymixPlacesWrong", 8);

/// Rebuilds the table; with `--check` it compares and writes nothing.
pub const BUILDER: &str = "tools/twin/readymix_table.py";
/// The table's tests.
pub const TESTS: &str = "tools/twin/test_readymix_table.py";
/// The table that `fconc twin readymix` compiles in.
pub const TABLE: &str = "archive/twin/readymix.json";
/// What the build reads, and the scripts whose functions it uses.
pub const INPUTS: [&str; 8] = [
    "tools/twin/haul_table.py",
    "tools/twin/plant_table.py",
    "tools/twin/market_table.py",
    "archive/twin/extract-readymix/sites.jsonl.gz",
    "planning/research/R6_samples/OSHA-ITA/ita_300a_cy2024_naics327320.csv",
    "planning/research/R6_samples/CEN-CBP/cbp23co_naics327310_327320.csv",
    "planning/research/R6_samples/CEN-CBP/cbp23st_naics3273_allLFO.csv",
    "archive/first-print/2026-12-23/CEN-CENPOP/4f754a3bda9714e5820d73bfac44ef1dab2b8c371f6c136305474cda7a752014/CenPop2020_Mean_CO.txt",
];
/// The tests [`TESTS`] holds, less the one that needs the object store.
pub const TESTS_NEEDED: usize = 14;

/// The gate over what the two scripts printed and the table's bytes.
#[must_use]
pub fn check_twin_rmx(rebuild: &Result<String, String>, tests: &Result<String, String>, table: &[u8]) -> CheckRun {
    let mut run = rebuilt_and_tested(GATE, TABLE, TESTS_NEEDED, rebuild, tests, table);
    let doc = Json::parse(&String::from_utf8_lossy(table)).unwrap_or(Json::Null);
    let (mut by_state, mut ids, mut repeated) = (BTreeMap::new(), BTreeSet::new(), Vec::new());
    let mut wrong = Vec::new();
    for place in list(&doc, "places") {
        let Some((state, sites)) = sound(place) else {
            wrong.push(place.encode());
            continue;
        };
        *by_state.entry(state).or_insert(0usize) += 1;
        repeated.extend(sites.iter().filter(|site| !ids.insert(**site)).copied());
    }
    let stated: BTreeMap<&str, usize> = list(&doc, "states")
        .iter()
        .filter_map(|row| Some((text(row, "state"), text(row, "places").parse().ok()?)))
        .filter(|(_, places)| *places > 0)
        .collect();
    let counted =
        format!("{} places in {} states, {} sites", by_state.values().sum::<usize>(), stated.len(), ids.len());
    let sites_agree = text(&doc, "sites").parse() == Ok(ids.len());
    if ids.is_empty() || !sites_agree || by_state != stated || !repeated.is_empty() || !wrong.is_empty() {
        wrong.truncate(3);
        let detail = format!("{counted}; places not sound: {wrong:?}; sites in two places: {repeated:?}");
        run.violations.push(violation(PLACES, detail));
    }
    let rule = "pass rule: as each state's row says, and each of EPA's sites in one place";
    run.arith.push(("places".to_owned(), format!("{counted}; {rule}")));
    run
}

/// A place's state and the ids of its sites, if its position is on US ground and it has a sign of life.
fn sound(place: &Json) -> Option<(&str, Vec<&str>)> {
    let Json::Arr(row) = place else { return None };
    let [Json::Str(state), _, _, _, _, _, north, east, Json::Bool(_), Json::Str(signs), Json::Arr(sites)] =
        row.as_slice()
    else {
        return None;
    };
    let on_us_ground = match (north, east) {
        (Json::Null, Json::Null) => true,
        (Json::Str(north), Json::Str(east)) => {
            let (north, east): (f64, f64) = (north.parse().ok()?, east.parse().ok()?);
            (17.0..72.0).contains(&north) && (-180.0..-64.0).contains(&east)
        }
        _ => false,
    };
    let known = signs.split(' ').all(|sign| ["air", "emissions", "toxics", "water"].contains(&sign));
    let sites: Vec<&str> =
        sites.iter().filter_map(|site| if let Json::Str(id) = site { Some(id.as_str()) } else { None }).collect();
    (on_us_ground && known && !sites.is_empty()).then_some((state.as_str(), sites))
}
