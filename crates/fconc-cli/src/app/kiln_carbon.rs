//! A year's CO2 of a cement plant's kilns from the plant's own records (plan §24, BD-035).
//!
//! `fconc kiln carbon` works by equations H-1 to H-5, C-1 to C-3, C-8 and C-9 of 40 CFR 98. `fconc_world::kiln_carbon`
//! does the sums in exact fractions, and this file reads the records and rounds what it prints, halves away from zero.
//! `tools/twin/carbon_table.py` reads the rule's numbers out of its text into `archive/twin/carbon.json`, which is
//! compiled in. `tests/kiln_carbon.rs` holds the command to `crates/fconc-world/reference/kiln_carbon.py`.

use super::gym::num;
use super::mill::{amount, given};
use super::plants::{field, items, text};
use super::{CliError, Json, JsonDocument, VerbOutput, options, scenario as s};
use fconc_core::units::{Rational, Result as Exact};
use fconc_world::kiln_carbon::{Burn, Fire, Fuel, Given, Kiln, Kind, Lot, Rule, Wanted, Way, Worked, work_out};

const TABLE: &str = include_str!("../../../../archive/twin/carbon.json");
const SCHEMA: &str = "fconc.kiln.carbon.v1";
const MOST_KILNS: usize = 10;
const MOST_MATERIALS: usize = 50;
/// The most short tons in a row of the file, and the most units of a fuel.
const MOST_TONS: i64 = 100_000_000;
const MOST_UNITS: i64 = 1_000_000_000_000;
const OXIDES: [&str; 4] = ["cao_pct", "uncalcined_cao_pct", "mgo_pct", "uncalcined_mgo_pct"];
const LIES: [&str; 4] = [
    "in the lowest quarter",
    "between the lowest quarter and the middle",
    "between the middle and the highest quarter",
    "in the highest quarter",
];
const LIMITATION: &str = "This adds up the records that you supplied by the equations of 40 CFR 98 subparts H and C, and nobody has checked the records. It is no report to EPA and does not say that a plant meets any rule: the rule also says how to sample, weigh and calibrate, what to do about missing data, and which other sources of the plant to count. All numbers are masses of CO2, methane or nitrous oxide, and nothing is turned into CO2-equivalents. Where measured_co2_t is given, co2_t takes it in place of the sum that was worked out, so stone_co2_t and fuel_co2_t need not add up to co2_t. Biogenic CO2 is told apart and is not in co2_t. EPA's quarters are those of the plants that measured their stacks in 2019, and they mix kinds of kilns and of cement. Electricity, quarrying and transport are left out, so co2_per_t_cement is not the footprint of a product.";

/// Whole numbers with so many decimals as a fraction.
fn scaled(units: i64, places: u32) -> Exact<Rational> {
    Rational::new(units.into(), 10_i128.pow(places))
}

/// A number of the file with at most so many decimals.
fn number(row: &Json, key: &str, places: u32, high: i64) -> Result<Rational, CliError> {
    Ok(scaled(amount(row, key, places, 0, high)?, places)?)
}

/// The same for a field that may be left out or null.
fn maybe(row: &Json, key: &str, places: u32, high: i64) -> Result<Option<Rational>, CliError> {
    given(row, key).map(|_| number(row, key, places, high)).transpose()
}

/// A percentage as a part of one, if it is given.
fn share(row: &Json, key: &str) -> Result<Option<Rational>, CliError> {
    given(row, key).map(|_| Ok(scaled(amount(row, key, 3, 0, 100)?, 5)?)).transpose()
}

/// A number of a fuel's row in the compiled table.
fn stored(of: &Json, key: &str) -> Rational {
    Rational::parse_decimal(text(field(of, key))).expect("the table holds decimals")
}

/// Rounded, a half away from zero, with so many decimals.
fn places(number: Rational, digits: u32) -> Result<Json, CliError> {
    let scaled = number.checked_mul(Rational::integer(10_i128.pow(digits)))?;
    let (n, d) = (scaled.num().unsigned_abs(), scaled.den().unsigned_abs());
    let nearest = n / d + u128::from(n % d >= d - n % d);
    let sign = if number < Rational::ZERO && nearest > 0 { "-" } else { "" };
    let unit = 10_u128.pow(digits);
    let (whole, rest) = (nearest / unit, nearest % unit);
    Ok(Json::Str(match digits {
        0 => format!("{sign}{whole}"),
        _ => format!("{sign}{whole}.{rest:0width$}", width = digits as usize),
    }))
}

fn or_null(number: Option<Rational>, digits: u32) -> Result<Json, CliError> {
    number.map_or(Ok(Json::Null), |number| places(number, digits))
}

/// a/b, or None if there is no b.
fn ratio(a: Rational, b: Rational) -> Exact<Option<Rational>> {
    if b == Rational::ZERO { Ok(None) } else { a.checked_div(b).map(Some) }
}

fn percent(part: Option<Rational>) -> Exact<Option<Rational>> {
    part.map(|part| part.checked_mul(Rational::integer(100))).transpose()
}

fn fuel(row: &Json) -> Fuel {
    let (name, under) = (text(field(row, "name")), text(field(row, "under")));
    let kind = match name {
        "Tires" => Kind::Tires,
        "Municipal Solid Waste" => Kind::Free,
        "Natural gas" => Kind::Clean,
        _ if name.starts_with("Distillate") => Kind::Clean,
        _ if under.starts_with("Biomass") => Kind::Free,
        _ => Kind::Fossil,
    };
    Fuel {
        kind,
        waste: under == "Other fuels—solid" && name != "Plastics",
        heat: stored(row, "mmbtu_per_unit"),
        gases: ["kg_co2_per_mmbtu", "kg_ch4_per_mmbtu", "kg_n2o_per_mmbtu"].map(|key| stored(row, key)),
        biogenic: stored(row, "biogenic_pct").checked_div(Rational::integer(100)).expect("a percentage fits"),
    }
}

/// A name of the file: 1 to 200 bytes that can be printed, and none twice.
fn name<'a>(row: &'a Json, key: &str, before: &[&str]) -> Result<&'a str, CliError> {
    let name = s::text(s::required(row, key)?, key)?;
    if name.is_empty() || name.len() > 200 || name.chars().any(char::is_control) {
        return Err(CliError::usage(format!("{key} needs 1 to 200 bytes that can be printed")));
    }
    if before.contains(&name) {
        return Err(CliError::usage(format!("{key} {name:?} stands there twice")));
    }
    Ok(name)
}

/// The months of clinker or the quarters of dust, each once.
fn lots(kiln: &Json, key: &str, when: &str, all: &[&str]) -> Result<Vec<Lot>, CliError> {
    let rows = s::array(s::required(kiln, key)?, key)?;
    let (mut seen, mut lots) = (Vec::new(), Vec::new());
    for row in rows {
        let [cao, left_cao, mgo, left_mgo] = OXIDES;
        s::object(row, key, &[when, "short_tons", cao, left_cao, mgo, left_mgo])?;
        let at = name(row, when, &seen)?;
        if !all.contains(&at) {
            return Err(CliError::usage(format!("{when} takes {} to {}", all[0], all[all.len() - 1])));
        }
        seen.push(at);
        let tons = number(row, "short_tons", 2, MOST_TONS)?;
        let mut oxides = [None; 4];
        for (oxide, key) in oxides.iter_mut().zip(OXIDES) {
            *oxide = share(row, key)?;
        }
        if tons > Rational::ZERO && (oxides[0].is_none() || oxides[2].is_none()) {
            return Err(CliError::usage(format!("{key} of {when} {at} needs cao_pct and mgo_pct")));
        }
        let [cao, left_cao, mgo, left_mgo] = oxides.map(|part| part.unwrap_or(Rational::ZERO));
        if left_cao > cao || left_mgo > mgo {
            return Err(CliError::usage(format!("{key} of {when} {at} has more uncalcined than all of an oxide")));
        }
        if cao.checked_add(mgo)? > Rational::ONE {
            return Err(CliError::usage(format!("{key} of {when} {at}: its CaO and MgO come to more than 100%")));
        }
        lots.push(Lot { tons, oxides });
    }
    Ok(lots)
}

/// A kiln of the file with the names that its answer needs.
struct Own<'a> {
    name: &'a str,
    materials: Vec<&'a str>,
    fuels: Vec<&'a str>,
    kiln: Kiln,
}

const MONTHS: [&str; 12] = ["01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12"];
const QUARTERS: [&str; 4] = ["1", "2", "3", "4"];

fn burns<'a>(rows: &'a [Json], known: &[Json]) -> Result<(Vec<&'a str>, Vec<Burn>), CliError> {
    let (mut names, mut burns) = (Vec::new(), Vec::new());
    for row in rows {
        s::object(row, "fuels", &["fuel", "unit", "amount", "mmbtu_per_unit", "carbon_pct", "biogenic_pct"])?;
        let fuel_name = name(row, "fuel", &names)?;
        let of = known.iter().find(|one| text(field(one, "name")) == fuel_name).ok_or_else(|| {
            let all: Vec<_> = known.iter().map(|one| text(field(one, "name"))).collect();
            CliError::usage(format!("the rule has no fuel {fuel_name:?}; it has {}", all.join("; ")))
        })?;
        let (unit, usual) = (s::text(s::required(row, "unit")?, "unit")?, text(field(of, "unit")));
        let billed = unit == "mmbtu";
        if !billed && unit != usual {
            return Err(CliError::usage(format!("unit of {fuel_name} is {usual:?} or \"mmbtu\"")));
        }
        let (heat, carbon) = (maybe(row, "mmbtu_per_unit", 6, 1_000)?, share(row, "carbon_pct")?);
        if billed && heat.is_some() {
            return Err(CliError::usage(format!("{fuel_name} is given in mmbtu and needs no mmbtu_per_unit")));
        }
        if heat == Some(Rational::ZERO) {
            return Err(CliError::usage("mmbtu_per_unit must be more than 0"));
        }
        if carbon.is_some() && unit != "short tons" {
            return Err(CliError::usage(format!(
                "carbon_pct is for fuels in short tons, and {fuel_name} is in {unit}"
            )));
        }
        names.push(fuel_name);
        burns.push(Burn {
            of: fuel(of),
            amount: number(row, "amount", 2, MOST_UNITS)?,
            billed,
            heat,
            carbon,
            biogenic: share(row, "biogenic_pct")?,
        });
    }
    Ok((names, burns))
}

fn kiln<'a>(row: &'a Json, before: &[&str], known: &[Json]) -> Result<Own<'a>, CliError> {
    let fields =
        ["name", "rated_mmbtu_per_hour", "measured_co2_t", "clinker", "dust_not_returned", "raw_materials", "fuels"];
    s::object(row, "kilns", &fields)?;
    let own = name(row, "name", before)?;
    let clinker = lots(row, "clinker", "month", &MONTHS)?;
    if clinker.len() != MONTHS.len() {
        return Err(CliError::usage(
            "clinker needs each month from 01 to 12 once, with 0 short_tons if there was none",
        ));
    }
    let dust = lots(row, "dust_not_returned", "quarter", &QUARTERS)?;
    if !dust.is_empty() && dust.len() != QUARTERS.len() {
        return Err(CliError::usage("dust_not_returned needs each quarter from 1 to 4 once, or nothing at all: []"));
    }
    let (mut materials, mut raw) = (Vec::new(), Vec::new());
    let rows = s::array(s::required(row, "raw_materials")?, "raw_materials")?;
    if rows.is_empty() || rows.len() > MOST_MATERIALS {
        return Err(CliError::usage(format!("raw_materials needs 1 to {MOST_MATERIALS} rows")));
    }
    for row in rows {
        s::object(row, "raw_materials", &["name", "dry_short_tons", "organic_carbon_pct"])?;
        materials.push(name(row, "name", &materials)?);
        raw.push((number(row, "dry_short_tons", 2, MOST_TONS)?, share(row, "organic_carbon_pct")?));
    }
    let told = given(row, "fuels").map(|rows| burns(s::array(rows, "fuels")?, known)).transpose()?;
    let (fuels, burned) = told.unzip();
    let size = maybe(row, "rated_mmbtu_per_hour", 2, 100_000)?;
    let measured = maybe(row, "measured_co2_t", 2, MOST_TONS)?;
    let kiln = Kiln { clinker, dust, raw, fuels: burned, size, measured };
    Ok(Own { name: own, materials, fuels: fuels.unwrap_or_default(), kiln })
}

/// What came of one kiln.
fn told(own: &Own<'_>, of: &Worked, rule: &Rule) -> Result<Json, CliError> {
    let tonnes = of.clinker.tons.checked_mul(rule.metric)?;
    let apart = of.whole.zip(own.kiln.measured).map(|(whole, measured)| measured.checked_sub(whole)).transpose()?;
    let off = of.whole.zip(apart).map(|(whole, apart)| ratio(apart, whole)).transpose()?.flatten();
    let factors = own
        .kiln
        .dust
        .iter()
        .map(|lot| if lot.tons > Rational::ZERO { places(rule.factor(lot)?, 4) } else { Ok(Json::Null) });
    let fuels = of.fuels.iter().flatten().zip(&own.fuels).map(|(row, name)| {
        let [co2, methane, nitrous] = row.gases;
        let way = match row.way {
            Way::Carbon => "measured carbon",
            Way::Bill => "heat of a bill",
            Way::Heat => "measured heat",
            Way::Default => "the rule's heat",
        };
        let wanted = row.wanted.map_or(Json::Null, |wanted| {
            Json::str(match wanted {
                Wanted::Nothing => "nothing",
                Wanted::Carbon => "its measured carbon",
                Wanted::Heat => "its measured heat",
            })
        });
        Ok(Json::obj(vec![
            ("fuel", Json::str(name)),
            ("way", Json::str(way)),
            ("heat_mmbtu", places(row.heat, 0)?),
            ("heat_pct", or_null(percent(Some(row.part))?, 1)?),
            ("co2_t", places(co2, 1)?),
            ("biogenic_co2_t", places(row.biogenic, 1)?),
            ("ch4_t", places(methane, 2)?),
            ("n2o_t", places(nitrous, 3)?),
            ("still_wanted", wanted),
        ]))
    });
    let fuels = fuels.collect::<Result<Vec<_>, CliError>>()?;
    let fossil = of.fire.map(|fire| fire.gases[0].checked_sub(fire.biogenic)).transpose()?;
    let heat = of.fire.map(|fire| ratio(fire.heat, of.clinker.tons)).transpose()?.flatten();
    Ok(Json::obj(vec![
        ("name", Json::str(own.name)),
        ("clinker_t", places(tonnes, 0)?),
        ("clinker_factor", or_null(ratio(of.clinker.co2, tonnes)?, 4)?),
        ("clinker_co2_t", places(of.clinker.co2, 1)?),
        ("dust_co2_t", places(of.dust.co2, 1)?),
        ("dust_factors", Json::Arr(factors.collect::<Result<Vec<_>, CliError>>()?)),
        ("organic_co2_t", places(of.organic, 1)?),
        ("stone_co2_t", places(of.stone, 1)?),
        ("fuels", if of.fuels.is_some() { Json::Arr(fuels) } else { Json::Null }),
        ("fuel_co2_t", or_null(fossil, 1)?),
        ("biogenic_co2_t", or_null(of.fire.map(|fire| fire.biogenic), 1)?),
        ("worked_out_co2_t", or_null(of.whole, 1)?),
        ("measured_co2_t", or_null(own.kiln.measured, 1)?),
        ("measured_less_worked_out_t", or_null(apart, 1)?),
        ("measured_less_worked_out_pct", or_null(percent(off)?, 1)?),
        ("heat_mmbtu_per_short_ton", or_null(heat, 2)?),
    ]))
}

/// What the plant did not measure, what the rule lets it take, and what one point of it changes.
fn assumed(kilns: &[(Own<'_>, Worked)], rule: &Rule) -> Result<Json, CliError> {
    let hundredth = rule.metric.checked_div(Rational::integer(100))?;
    let mut rows = Vec::new();
    for (own, _) in kilns {
        let mut add = |what: String, taken: Rational, change: Rational| -> Result<(), CliError> {
            rows.push(Json::obj(vec![
                ("kiln", Json::str(own.name)),
                ("what", Json::Str(what)),
                ("taken_as_pct", or_null(percent(Some(taken))?, 1)?),
                ("one_point_co2_t", places(change, 1)?),
            ]));
            Ok(())
        };
        for (lots, place) in [(&own.kiln.clinker, "clinker"), (&own.kiln.dust, "dust")] {
            for (at, name, coefficient) in [(1, "CaO", rule.lime), (3, "MgO", rule.magnesia)] {
                let mut tons = Rational::ZERO;
                for lot in lots.iter().filter(|lot| lot.oxides[at].is_none()) {
                    tons = tons.checked_add(lot.tons)?;
                }
                if tons > Rational::ZERO {
                    let change = tons.checked_mul(coefficient)?.checked_mul(hundredth)?.checked_neg()?;
                    add(format!("uncalcined {name} in the {place}"), Rational::ZERO, change)?;
                }
            }
        }
        for ((tons, carbon), name) in own.kiln.raw.iter().zip(&own.materials) {
            if carbon.is_none() && *tons > Rational::ZERO {
                let change = tons.checked_mul(rule.gas)?.checked_mul(hundredth)?;
                add(format!("organic carbon in {name}"), rule.organic, change)?;
            }
        }
    }
    Ok(Json::Arr(rows))
}

/// The arithmetic mean of an oxide over the months or quarters in which there was any.
fn mean(lots: &[&Lot], oxide: usize) -> Exact<Option<Rational>> {
    let (mut sum, mut count) = (Rational::ZERO, 0);
    for lot in lots.iter().filter(|lot| lot.tons > Rational::ZERO) {
        sum = sum.checked_add(lot.oxides[oxide].unwrap_or(Rational::ZERO))?;
        count += 1;
    }
    ratio(sum, Rational::integer(count))
}

/// The sums over the kilns of a plant.
struct Plant {
    clinker: Given,
    dust: Given,
    stone: Rational,
    /// None as soon as the fuels of one kiln are not told.
    fire: Option<Fire>,
    counts: Option<Rational>,
    cement: Option<Rational>,
}

fn plant(kilns: &[(Own<'_>, Worked)], cement: Option<Rational>) -> Exact<Plant> {
    let none = Given { tons: Rational::ZERO, co2: Rational::ZERO };
    let (fire, zero) = (Some(Fire::NONE), Some(Rational::ZERO));
    let mut sum = Plant { clinker: none, dust: none, stone: Rational::ZERO, fire, counts: zero, cement };
    let and = |a: Given, b: Given| -> Exact<Given> {
        Ok(Given { tons: a.tons.checked_add(b.tons)?, co2: a.co2.checked_add(b.co2)? })
    };
    for (_, of) in kilns {
        sum.clinker = and(sum.clinker, of.clinker)?;
        sum.dust = and(sum.dust, of.dust)?;
        sum.stone = sum.stone.checked_add(of.stone)?;
        let both = sum.fire.zip(of.fire);
        sum.fire = both.map(|(all, one)| all.and(one.heat, one.gases, one.biogenic)).transpose()?;
        sum.counts = sum.counts.zip(of.counts).map(|(all, one)| all.checked_add(one)).transpose()?;
    }
    Ok(sum)
}

/// The numbers that 98.86 asks for and that the file can give.
fn report(kilns: &[(Own<'_>, Worked)], plant: &Plant, rule: &Rule) -> Result<Json, CliError> {
    // The paragraphs of (b) for kilns whose CO2 is worked out, and of (a) for plants that measure all of it.
    let apart = kilns.iter().any(|(own, _)| own.kiln.measured.is_none());
    let ran = kilns.iter().filter(|(_, of)| of.clinker.tons > Rational::ZERO).count();
    let mut raw = Rational::ZERO;
    for (tons, _) in kilns.iter().flat_map(|(own, _)| &own.kiln.raw) {
        raw = raw.checked_add(*tons)?;
    }
    let tonnes = |of: &Given| of.tons.checked_mul(rule.metric);
    let mut rows = vec![
        ([3, 2], "cement production, short tons".to_owned(), or_null(plant.cement, 2)?),
        ([4, 3], "number of kilns".to_owned(), num(kilns.len())),
        ([4, 3], "number of operating kilns".to_owned(), num(ran)),
        ([16, 0], "clinker production, metric tons".to_owned(), places(tonnes(&plant.clinker)?, 2)?),
        (
            [17, 0],
            "clinker's factor, by tons, t of CO2 a t".to_owned(),
            or_null(ratio(plant.clinker.co2, tonnes(&plant.clinker)?)?, 5)?,
        ),
        (
            [18, 0],
            "dust's factor, by tons, t of CO2 a t".to_owned(),
            or_null(ratio(plant.dust.co2, tonnes(&plant.dust)?)?, 5)?,
        ),
    ];
    let clinker: Vec<_> = kilns.iter().flat_map(|(own, _)| &own.kiln.clinker).collect();
    let dust: Vec<_> = kilns.iter().flat_map(|(own, _)| &own.kiln.dust).collect();
    for (lots, place, [worked, measured]) in [(clinker, "clinker", [19, 4]), (dust, "dust not returned", [23, 0])] {
        for (at, oxide) in ["total CaO", "non-calcined CaO", "total MgO", "non-calcined MgO"].iter().enumerate() {
            let what = format!("mean {oxide} in the {place}, weight fraction");
            let under = if measured == 0 { 0 } else { measured + at };
            rows.push(([worked + at, under], what, or_null(mean(&lots, at)?, 5)?));
        }
    }
    rows.push(([27, 8], "dust not returned, short tons".to_owned(), places(plant.dust.tons, 2)?));
    rows.push(([28, 0], "raw materials, dry short tons".to_owned(), places(raw, 2)?));
    let rows = rows.into_iter().filter_map(|([worked, measured], what, value)| {
        let (letter, number) = if apart { ("b", worked) } else { ("a", measured) };
        (number > 0).then(|| {
            let paragraph = Json::Str(format!("98.86({letter})({number})"));
            Json::obj(vec![("paragraph", paragraph), ("what", Json::Str(what)), ("value", value)])
        })
    });
    Ok(Json::Arr(rows.collect()))
}

/// Where a number lies among EPA's quarters of plants.
fn among(plants: &Json, key: &str, number: Option<Rational>) -> Result<Json, CliError> {
    let Some(number) = number else { return Ok(Json::Null) };
    let bounds = items(field(plants, key));
    let decimal = |bound: &Json| Rational::parse_decimal(text(bound)).expect("the table holds decimals");
    let above = bounds.iter().filter(|bound| number > decimal(bound)).count();
    let [low, middle, high] = bounds else { unreachable!("the table has three bounds") };
    Ok(Json::obj(vec![
        ("lowest_quarter_under", low.clone()),
        ("middle", middle.clone()),
        ("highest_quarter_over", high.clone()),
        ("yours", places(number, 3)?),
        ("yours_is", Json::str(LIES[above])),
    ]))
}

/// `fconc kiln carbon`.
pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["input"], &[])?;
    let source = s::read(opts.required("input")?)?;
    let file = &source.value;
    s::object(file, "input", &["schema", "year", "cement_short_tons", "kilns"])?;
    if s::text(s::required(file, "schema")?, "schema")? != SCHEMA {
        return Err(CliError::usage(format!("schema must be {SCHEMA}")));
    }
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let of_rule = field(&table, "rule");
    let [first, last] = items(field(of_rule, "years")) else { unreachable!("the table has two years") };
    let (first, last) = (text(first), text(last));
    let year = s::text(s::required(file, "year")?, "year")?;
    if year.len() != 4 || !year.bytes().all(|byte| byte.is_ascii_digit()) || year < first || year > last {
        let edition = text(field(of_rule, "edition"));
        return Err(CliError::usage(format!(
            "year must be from {first} to {last}: the rule here is that of {edition}"
        )));
    }
    let cement = maybe(file, "cement_short_tons", 2, MOST_TONS)?;
    if cement == Some(Rational::ZERO) {
        return Err(CliError::usage("cement_short_tons must be more than 0, or left out"));
    }
    let rows = s::array(s::required(file, "kilns")?, "kilns")?;
    if rows.is_empty() || rows.len() > MOST_KILNS {
        return Err(CliError::usage(format!("kilns needs 1 to {MOST_KILNS} rows")));
    }
    let rule = Rule::read(of_rule).expect("the compiled table has the rule's numbers");
    let known = items(field(&table, "fuels"));
    let (mut names, mut kilns) = (Vec::new(), Vec::new());
    for row in rows {
        let own = kiln(row, &names, known)?;
        names.push(own.name);
        let of = work_out(&rule, &own.kiln)?;
        if of.counts.is_some_and(|counts| counts < Rational::ZERO) {
            let what = format!("measured_co2_t of kiln {:?} is less than the biogenic CO2 of its fuels", own.name);
            return Err(CliError::usage(what));
        }
        kilns.push((own, of));
    }
    let all = plant(&kilns, cement)?;
    if all.clinker.tons == Rational::ZERO {
        return Err(CliError::usage("no kiln made any clinker in that year"));
    }
    let (clinker_t, cement_t) =
        (all.clinker.tons.checked_mul(rule.metric)?, cement.map(|tons| tons.checked_mul(rule.metric)).transpose()?);
    let each_t = all.counts.map(|counts| counts.checked_div(clinker_t)).transpose()?;
    let each_cement_t = all.counts.zip(cement_t).map(|(counts, cement)| counts.checked_div(cement)).transpose()?;
    let clinker_part = cement_t.map(|cement| clinker_t.checked_div(cement)).transpose()?;
    // One point of the cement that is no longer clinker: a hundredth of the cement times the CO2 of a tonne of clinker,
    // which is the CO2 over the hundredfold part of clinker.
    let point = all.counts.zip(percent(clinker_part)?).map(|(counts, part)| counts.checked_div(part)).transpose()?;
    let stone_part = all.counts.map(|counts| ratio(all.stone, counts)).transpose()?.flatten();
    let gas = |at: usize| all.fire.map(|fire| fire.gases[at]);
    let biogenic = all.fire.map(|fire| fire.biogenic);
    let fossil = all.fire.map(|fire| fire.gases[0].checked_sub(fire.biogenic)).transpose()?;
    let measured = kilns.iter().filter(|(own, _)| own.kiln.measured.is_some()).count();
    let plants = field(&table, "plants");
    let of_kilns = kilns.iter().map(|(own, of)| told(own, of, &rule)).collect::<Result<Vec<_>, _>>()?;
    Ok(VerbOutput::KilnCarbon(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(source.digest.to_hex())),
        ("year", Json::str(year)),
        (
            "plant",
            Json::obj(vec![
                ("clinker_t", places(clinker_t, 0)?),
                ("cement_t", or_null(cement_t, 0)?),
                ("co2_t", or_null(all.counts, 1)?),
                ("measured_kilns", num(measured)),
                ("stone_co2_t", places(all.stone, 1)?),
                ("fuel_co2_t", or_null(fossil, 1)?),
                ("biogenic_co2_t", or_null(biogenic, 1)?),
                ("ch4_t", or_null(gas(1), 2)?),
                ("n2o_t", or_null(gas(2), 3)?),
                ("stone_pct", or_null(percent(stone_part)?, 1)?),
                ("co2_per_t_clinker", or_null(each_t, 3)?),
                ("co2_per_t_cement", or_null(each_cement_t, 3)?),
                ("clinker_pct_of_cement", or_null(percent(clinker_part)?, 1)?),
                ("one_point_less_clinker_t", or_null(point, 1)?),
            ]),
        ),
        (
            "among_plants",
            Json::obj(vec![
                ("year", field(plants, "year").clone()),
                ("per_t_clinker", among(plants, "clinker", each_t)?),
                ("per_t_cement", among(plants, "cement", each_cement_t)?),
            ]),
        ),
        ("kilns", Json::Arr(of_kilns)),
        ("assumed", assumed(&kilns, &rule)?),
        ("report", report(&kilns, &all, &rule)?),
        ("credit", field(&table, "credit").clone()),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
