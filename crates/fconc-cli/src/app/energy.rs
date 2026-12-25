//! What US cement kilns burned, the heat and CO2 of it, and the power of the plants (plan §44.36, BD-123).
//!
//! `tools/twin/energy_table.py` reads USGS's yearbooks and EPA's workbooks. The table that it writes,
//! `archive/twin/energy.json`, is compiled in, and `tools/twin/test_energy_table.py` checks it. The program answers the
//! same questions, and `tests/twin_energy.rs` holds both to the same words.

use super::plants::{field, items, text};
use super::shock::{half_up, tenths, whole};
use super::stock::rows;
use super::{CliError, integer, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/energy.json");
const LIMITATION: &str = "All numbers are for the country; none is of one plant. Two numbers are the ends of a range, because three fuels are no single substance and USGS's tables do not say what was in them: `solid` waste is taken for something between municipal waste and plastics, `liquid` waste for something between ethanol and used oil, and `oil` for something between No. 2 and No. 6. Wet waste could give less heat than the low end, and wood or by-products more CO2 for the same heat than either end and than coal, so a swap to solid waste could also raise the CO2. The CO2 of biomass in the wastes is counted. The other fuels have EPA's default heat, not that of the coal or gas which was burned. Heat is the higher heating value. The CO2 of the stone assumes 65% of lime in the clinker, and EPA says that it can be 60 to 67%; that is not in the range, and `checks.epa.lime` shows what it would do. The CO2 of the electricity is nowhere in the table. USGS rounds fuels to three digits and estimates part of the power. `checks.epa` sets the CO2 against what the plants reported to EPA, which is mostly measured in their stacks, but not in 2010, when a fifth was fuel reported apart. In 2011 and 2020 it lies outside the range, and in most years the middle of the range is above it. `checks.fall` cannot tell whether a ton came to need less heat, because the wastes may have changed, and `checks.part_load` shows no sure effect. `swapped` is no forecast: the kilns get the same heat from another fuel. For coal's place they would need 4 to 6% more gas than it says, because more of gas's heat leaves with the water in the flue gas, and would save 6 to 7% less CO2. Nobody asks whether a plant has a pipe, a burner or a permit for it.";

/// A number of the table without its point.
fn digits(value: &Json) -> i64 {
    text(value).replace('.', "").parse().expect("the compiled energy table holds numbers here")
}

/// Both ends of a number that the table gives as a range.
fn ends(row: &Json, key: &str) -> [i64; 2] {
    let [low, high] = items(field(row, key)) else { panic!("the compiled energy table has two ends for {key}") };
    [digits(low), digits(high)]
}

/// A year in which `percent` of the heat of one fuel had come from another.
fn swapped(table: &Json, year: &str, old: &str, new: &str, percent: i64) -> Result<Json, CliError> {
    let fuels = items(field(table, "fuels"));
    let known = |name: &str| fuels.iter().find(|fuel| text(field(fuel, "name")) == name);
    let (Some(before), Some(after)) = (known(old).filter(|_| old != new), known(new)) else {
        let names: Vec<&str> = fuels.iter().map(|fuel| text(field(fuel, "name"))).collect();
        return Err(CliError::usage(format!("--replace and --with are two different fuels of {}", names.join(", "))));
    };
    let of_all = rows(table, "kilns", &[("year", Some(year)), ("kilns", Some("all"))]);
    let of_year = rows(table, "carbon", &[("year", Some(year))]);
    // In hundredths of a ton, or of a thousand litres or cubic metres.
    let less = digits(field(&of_all[0], old)) * percent;
    let (mut more, mut change) = (Vec::new(), Vec::new());
    for (gj, kg) in ends(before, "gj").into_iter().zip(ends(before, "kg_co2_per_gj")) {
        for (other_gj, other_kg) in ends(after, "gj").into_iter().zip(ends(after, "kg_co2_per_gj")) {
            more.push(half_up(less * gj, 100 * other_gj));
            change.push(less * gj * (other_kg - kg));
        }
    }
    more.sort_unstable();
    change.sort_unstable();
    let both: i64 = ends(&of_year[0], "together").iter().sum();
    let extremes = |values: &[i64], shown: &dyn Fn(i64) -> Json| Json::Arr(vec![shown(values[0]), shown(values[3])]);
    Ok(Json::obj(vec![
        ("year", Json::str(year)),
        ("replace", Json::str(old)),
        ("with", Json::str(new)),
        ("percent", whole(percent)),
        ("less", whole(half_up(less, 100))),
        ("heat_tj", Json::Arr(ends(before, "gj").map(|gj| whole(half_up(less * gj, 100_000_000))).to_vec())),
        ("more", extremes(&more, &whole)),
        // Hundredths of a unit, thousandths of a GJ and hundredths of a kg make ten thousand million to the ton.
        ("co2_change", extremes(&change, &|n| whole(half_up(n, 10_000_000_000)))),
        ("of_all_percent", extremes(&change, &|n| tenths(half_up(n, 5_000_000 * both)))),
    ]))
}

pub(super) fn energy(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["year", "replace", "with", "percent"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled energy table is JSON");
    let years: Vec<&str> = items(field(&table, "carbon")).iter().map(|row| text(field(row, "year"))).collect();
    let (first, last) = (years.first().copied().unwrap_or(""), years.last().copied().unwrap_or(""));
    let year = opts.optional("year");
    if year.is_some_and(|year| !years.contains(&year)) {
        return Err(CliError::usage(format!("--year is from {first} to {last}")));
    }
    let (year, swap) = match (opts.optional("replace"), opts.optional("with"), opts.optional("percent")) {
        (None, None, None) => (year, Json::Null),
        (Some(old), Some(new), Some(percent)) => {
            let part = i64::try_from(integer(percent, "percent")?).ok().filter(|n| (1..=100).contains(n));
            let part = part.ok_or_else(|| CliError::usage("--percent is from 1 to 100"))?;
            let year = year.unwrap_or(last);
            (Some(year), swapped(&table, year, old, new, part)?)
        }
        _ => return Err(CliError::usage("--replace, --with and --percent go together")),
    };
    let given = |key: &'static str| (key, field(&table, key).clone());
    let of_year = |key: &'static str| (key, Json::Arr(rows(&table, key, &[("year", year)])));
    Ok(VerbOutput::TwinEnergy(JsonDocument(Json::obj(vec![
        ("scope", Json::str("FuelAndPowerOfUsCement")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("fuels"),
        given("stone_t_co2_per_t"),
        of_year("kilns"),
        of_year("power"),
        of_year("carbon"),
        ("swapped", swap),
        given("at_odds"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
