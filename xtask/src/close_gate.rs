//! GATE-TWIN-CLOSE-01, the M1 leg (plan §34.9, §44.13; BD-033): `check-twin-close`.
//!
//! Two public sums that were made apart have to fit: the kiln CO2 that each plant reports to EPA, and the clinker that
//! USGS counts in its own survey. The gate adds up the plant table's kiln reports itself, in whole hundredths of a
//! tonne, divides by USGS's clinker, takes off what the limestone gives up by equation H-3 of 40 CFR 98.83, and asks
//! whether the rest is a heat that kilns really use. It also adds up each plant's stacks.
//!
//! The two sums do not cover the same plants, so this is no identity. The gate requires the difference to be named:
//! USGS counts 93 plants and EPA has 91 reports, one fewer in Illinois and in Florida, and Puerto Rico's plant reports
//! no CO2 while USGS withholds its clinker.

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};
use crate::plants_gate::{list, text};

const GATE: &str = "GATE-TWIN-CLOSE-01";
/// The CO2 in EPA's 91 kiln reports of 2023, in hundredths of a tonne.
const REPORTED: i128 = 6_526_961_100;
/// The clinker that USGS counts for 2023 without Puerto Rico, in thousand tonnes.
const CLINKER_KT: i128 = 76_789;
/// Equation H-3 for a clinker of 65.5% CaO, 0.5 points of it not from carbonate, and 1.5% MgO: millionths of a tonne
/// of CO2 per tonne. The mass ratios 0.785 and 1.092 are the rule's own.
const PROCESS: i128 = 650 * 785 + 15 * 1_092;
/// Table C-1 of 40 CFR 98: hundredths of a kilogram of CO2 per million Btu.
const FUELS: [(&str, i128); 2] = [("petroleum coke", 10_241), ("bituminous coal", 9_328)];
/// Hundredths of a GJ per tonne: the range that §34.9 states for the country.
const HEAT: std::ops::RangeInclusive<i128> = 330..=370;

/// `1234.5` as 123450 hundredths. More than two decimals, a sign or anything else is refused.
fn hundredths(number: &str) -> Option<i128> {
    let (whole, part) = number.split_once('.').unwrap_or((number, "0"));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(part) || part.len() > 2 {
        return None;
    }
    let scale = if part.len() == 1 { 10 } else { 1 };
    whole.parse::<i128>().ok()?.checked_mul(100)?.checked_add(part.parse::<i128>().ok()? * scale)
}

/// The nearest whole quotient of two numbers above zero.
fn nearest(a: i128, b: i128) -> i128 {
    (2 * a + b) / (2 * b)
}

/// Tonnes of kiln CO2 of one plant and what its stacks add up to without biomass, in hundredths.
fn plant(p: &Json) -> Option<(i128, i128)> {
    let co2 = hundredths(text(p.get("co2_2023_t")?, "tonnes"))?;
    let mut stacks = match p.get("unmonitored_2023") {
        Some(Json::Null) => 0,
        Some(rest) => hundredths(text(rest, "co2_t"))?,
        None => return None,
    };
    for s in list(p, "stacks_2023") {
        stacks += hundredths(text(s, "co2_t"))? - hundredths(text(s, "biogenic_co2_t"))?;
    }
    Some((co2, stacks))
}

/// The gate over the bytes of the plant table.
#[must_use]
pub fn check_twin_close(table: &[u8]) -> CheckRun {
    let mut run = CheckRun::default();
    let Ok(doc) = Json::parse(&String::from_utf8_lossy(table)) else {
        run.violations.push(violation((GATE, "TableUnreadable", 8), "the plant table is not JSON".to_owned()));
        return run;
    };
    let null = Json::Null;
    let nation = doc.get("nation").unwrap_or(&null);

    let (mut total, mut reports, mut missed) = (0, 0, Vec::new());
    for p in list(&doc, "plants").iter().chain(list(&doc, "kilns_closed")) {
        if matches!(p.get("co2_2023_t"), Some(Json::Null)) {
            continue;
        }
        match plant(p) {
            Some((co2, stacks)) => {
                (total, reports) = (total + co2, reports + 1);
                if (co2 - stacks).abs() > 100 {
                    missed.push(format!("{} by {} hundredths of a tonne", text(p, "msha_id"), co2 - stacks));
                }
            }
            None => missed.push(format!("{} has a number that does not read", text(p, "msha_id"))),
        }
    }
    let stacks = format!("{reports} kiln reports; stacks that miss their plant's report by more than 1 t: {missed:?}");
    if !missed.is_empty() {
        run.violations.push(violation((GATE, "StacksMissed", 8), stacks.clone()));
    }
    run.arith.push(("stacks".to_owned(), format!("{stacks}; pass rule: none")));

    let districts = list(&doc, "districts");
    let by_district: Option<i128> = districts.iter().map(|d| hundredths(text(d, "co2_2023_t"))).sum();
    let clinker: i128 = text(nation, "usgs_clinker_kt").parse().unwrap_or(0);
    let sums = format!(
        "kiln CO2 of the plants {total}, of the districts {by_district:?}, of the country {:?}, in hundredths of a \
         tonne; clinker {clinker} kt",
        hundredths(text(nation, "co2_2023_t"))
    );
    let same = by_district == Some(total) && hundredths(text(nation, "co2_2023_t")) == Some(total);
    if !same || total != REPORTED || clinker != CLINKER_KT {
        run.violations.push(violation((GATE, "SumsMissed", 8), sums.clone()));
    }
    run.arith.push(("sums".to_owned(), format!("{sums}; pass rule: {REPORTED} three times, and {CLINKER_KT} kt")));

    // Millionths of a tonne of CO2 per tonne of clinker.
    let ratio = if clinker > 0 { nearest(total * 10, clinker) } else { 0 };
    let left = ratio - PROCESS;
    // Grams of CO2 per tonne of clinker over grams per GJ, in hundredths of a GJ. One million Btu is 1.055056 GJ.
    let heat = FUELS.map(|(fuel, kg)| (fuel, nearest(left.max(0) * 1_055_056 * 10_000, 1_000_000_000 * kg)));
    let shown = |millionths: i128| format!("0.{:03}", nearest(millionths.max(0), 1_000));
    let balance = format!(
        "{} t of CO2 per t of clinker, less {} from the limestone, leaves {}: {heat:?} hundredths of a GJ per t",
        shown(ratio),
        shown(PROCESS),
        shown(left)
    );
    let stated = ["co2_per_clinker", "process_co2_per_clinker", "left_for_fuel"].map(|key| text(nation, key));
    if stated != [shown(ratio), shown(PROCESS), shown(left)]
        || stated != ["0.850", "0.527", "0.323"]
        || heat.iter().any(|(_, gj)| !HEAT.contains(gj))
    {
        run.violations.push(violation((GATE, "BalanceMissed", 8), format!("{balance}; the table says {stated:?}")));
    }
    run.arith.push(("balance".to_owned(), format!("{balance}; pass rule: 0.850, 0.527, 0.323 and 3.30 to 3.70 GJ")));

    // The scope of the two sums differs, and the table has to say where.
    let number = |j: &Json, key: &str| text(j, key).parse::<i64>().unwrap_or(-1);
    let short: Vec<(&str, i64)> = districts
        .iter()
        .map(|d| (text(d, "district"), number(d, "usgs_plants") - number(d, "kiln_reports")))
        .filter(|(_, gap)| *gap != 0)
        .collect();
    let island = districts.iter().find(|d| text(d, "district") == "Puerto Rico");
    let withheld = island.is_some_and(|d| {
        matches!(d.get("usgs_clinker_kt"), Some(Json::Null)) && hundredths(text(d, "co2_2023_t")) == Some(0)
    });
    let (plants, all) = (number(nation, "usgs_plants"), number(nation, "kiln_reports"));
    let scope = format!(
        "USGS counts {plants} plants and EPA has {all} reports; short: {short:?}; Puerto Rico without CO2 and with its \
         clinker withheld: {withheld}"
    );
    let named = plants - all == short.iter().map(|(_, gap)| gap).sum::<i64>() && all == reports;
    if (plants, all) != (93, 91) || !named || !withheld {
        run.violations.push(violation((GATE, "ScopeUnnamed", 8), scope.clone()));
    }
    run.arith.push(("scope".to_owned(), format!("{scope}; pass rule: 93, 91, and the districts name both")));
    run
}
