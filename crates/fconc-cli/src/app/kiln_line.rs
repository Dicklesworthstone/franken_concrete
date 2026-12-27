//! The heat that a whole kiln line takes, and what a change to it would save (plan §44.47, BD-134).
//!
//! `fconc_world::kiln_line` does the sums. `tools/twin/kiln_line.py` does them too, sets them beside four lines that
//! others measured or worked out, and writes `archive/twin/kiln_line.json`, which is compiled in with what each
//! substance holds. `tests/kiln_line.rs` holds both to the same answers.

use super::kiln_ash::{UNIT, basis, decimal, half_up, label, number, within};
use super::plants::{field, items, text};
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_world::kiln_line::{
    CO2, Flow, Fuel, H2O, Heats, K, KG, Line, Losses, NAMES, NoLine, Steady, ZERO_C, meal, solve,
};

const TABLE: &str = include_str!("../../../../archive/twin/kiln_line.json");
const SCHEMA: &str = "fconc.kiln.line.v1";
const THE_LINE: &str = "the line";
const MOST_CHANGES: usize = 40;
const OXIDES: [&str; 5] = ["cao", "sio2", "al2o3", "fe2o3", "mgo"];
const ELEMENTS: [&str; 7] = ["c", "h", "s", "n", "o", "water", "ash"];
const LOSSES: [&str; 5] = ["tower", "calciner", "kiln", "duct", "cooler"];
const SETTINGS: [&str; 21] = [
    "cyclones_pct",
    "false_air_kg",
    "meal",
    "meal_water_pct",
    "meal_c",
    "air_c",
    "kiln_fuel",
    "calciner_fuel",
    "calcined_pct",
    "calciner_c",
    "kiln_gas_c",
    "burning_c",
    "clinker_out_c",
    "kiln_o2_pct",
    "calciner_o2_pct",
    "kiln_primary_air_kg",
    "calciner_primary_air_kg",
    "cooling_air_kg",
    "losses_mj",
    "free_lime_pct",
    "kiln_dust_kg",
];
const LIMITATION: &str = "A steady line with a calciner and a grate cooler, worked out from heat and mass balances alone. Trust the differences between cases more than one line's fuel: the program told the fuel of four lines to within 3%, but on the two that were measured its exhaust held 130 to 160 MJ/t too little heat and its cooler's waste air missed by 90 to 135 MJ/t, once each way. Its hot air from the cooler was 100 to 250 degrees colder than three of the sources have it. It puts 23 to 28% of the fuel into the kiln where the sources have 38 to 40%, so do not read kiln_share_pct as a plant's. A stage more or less changed the fuel by as much as the European reference document says, within 10 MJ/t. What you give stays as you gave it: how well cyclones catch, false air, losses, the calciner's and the kiln gas's temperature do not answer to a change, though in a plant they may. A change keeps the line's cooler unless it gives clinker_out_c. Gas and meal leave a stage at one temperature. Alkalis, sulfur in the meal, chlorine and a gas bypass are left out, and so is every limit of a fan, a burner or the kiln's lining. Nothing says that the kiln can burn this meal.";

/// A list of numbers of a line.
fn list(line: &Json, name: &str, low: i128, high: i128) -> Result<Vec<i128>, CliError> {
    s::array(s::required(line, name)?, name)?.iter().map(|value| within(value, name, low, high)).collect()
}

/// Five oxides, each 0 if it is left out, and their sum.
fn oxides(row: &Json) -> Result<([i128; 5], i128), CliError> {
    let mut out = [0; 5];
    for (slot, name) in out.iter_mut().zip(OXIDES) {
        if row.get(name).is_some() {
            *slot = number(row, name, 0, 100)?;
        }
    }
    Ok((out, out.iter().sum()))
}

fn fuel(line: &Json, name: &str) -> Result<Fuel, CliError> {
    let row = s::required(line, name)?;
    s::object(row, name, &["c", "h", "s", "n", "o", "water", "ash", "gj_per_t", "ash_oxides"])?;
    let mut parts = [0; 7];
    for (slot, element) in parts.iter_mut().zip(ELEMENTS) {
        if row.get(element).is_some() {
            *slot = number(row, element, 0, 100)?;
        }
    }
    let whole: i128 = parts.iter().sum();
    if !(97 * UNIT..=103 * UNIT).contains(&whole) {
        return Err(CliError::usage(format!("c, h, s, n, o, water and ash of {name} must add up to about 100")));
    }
    if row.get("gj_per_t").is_none() {
        return Err(basis(format!("{name} has no gj_per_t; give its net heating value as it is burnt")));
    }
    let [c, h, s_, n, o, water, ash] = parts;
    let (ash_oxides, total) = match row.get("ash_oxides") {
        Some(given) => {
            s::object(given, "ash_oxides", &OXIDES)?;
            oxides(given)?
        }
        None => ([0; 5], 0),
    };
    if ash > 0 && !(90 * UNIT..=102 * UNIT).contains(&total) {
        return Err(CliError::usage(format!("{name} leaves ash, so its ash_oxides must come to 90 to 102 percent")));
    }
    Ok(Fuel { c, h, s: s_, n, o, water, ash, ash_oxides, heat: number(row, "gj_per_t", 5, 125)? * 100_000 })
}

fn settings(heats: &Heats, line: &Json) -> Result<Line, CliError> {
    let celsius = |name: &str, low: i128, high: i128| Ok::<_, CliError>(number(line, name, low, high)? * 100 + ZERO_C);
    // Kilograms or megajoules for a tonne of clinker.
    let small = |name: &str, low: i128, high: i128| Ok::<_, CliError>(number(line, name, low, high)? * 100);
    let given = s::required(line, "meal")?;
    s::object(given, "meal", &["cao", "sio2", "al2o3", "fe2o3", "mgo", "loi"])?;
    let (ox, total) = oxides(given)?;
    let loi = number(given, "loi", 0, 60)?;
    if !(90 * UNIT..=102 * UNIT).contains(&(total + loi)) {
        return Err(CliError::usage("the meal's oxides and loi must come to 90 to 102 percent"));
    }
    if ox[..4].contains(&0) {
        return Err(CliError::usage("the meal needs some cao, sio2, al2o3 and fe2o3"));
    }
    let (meal, clay_water) = meal(heats, ox, loi).map_err(no_line)?;
    let cyclones = list(line, "cyclones_pct", 40, 100)?;
    let false_air: Vec<i128> = list(line, "false_air_kg", 0, 2000)?.iter().map(|kg| kg * 100).collect();
    if !(2..=8).contains(&cyclones.len()) || false_air.len() != cyclones.len() {
        return Err(CliError::usage("cyclones_pct and false_air_kg need a number for each stage, for 2 to 8 stages"));
    }
    let walls = s::required(line, "losses_mj")?;
    s::object(walls, "losses_mj", &LOSSES)?;
    let loss = |name: &str| Ok::<_, CliError>(number(walls, name, 0, 2000)? * 100);
    Ok(Line {
        cyclones,
        false_air,
        meal,
        clay_water,
        meal_water: number(line, "meal_water_pct", 0, 15)?,
        meal_t: celsius("meal_c", -40, 100)?,
        air_t: celsius("air_c", -50, 60)?,
        kiln_fuel: fuel(line, "kiln_fuel")?,
        calciner_fuel: fuel(line, "calciner_fuel")?,
        calcined: number(line, "calcined_pct", 0, 100)?,
        calciner_t: celsius("calciner_c", 700, 1100)?,
        kiln_gas_t: celsius("kiln_gas_c", 700, 1400)?,
        burning_t: celsius("burning_c", 1200, 1500)?,
        clinker_out_t: celsius("clinker_out_c", 20, 700)?,
        kiln_o2: number(line, "kiln_o2_pct", 0, 15)?,
        calciner_o2: number(line, "calciner_o2_pct", 0, 15)?,
        kiln_primary: small("kiln_primary_air_kg", 0, 1000)?,
        calciner_primary: small("calciner_primary_air_kg", 0, 1000)?,
        cooling_air: small("cooling_air_kg", 500, 6000)?,
        losses: Losses {
            tower: loss("tower")?,
            calciner: loss("calciner")?,
            kiln: loss("kiln")?,
            duct: loss("duct")?,
            cooler: loss("cooler")?,
        },
        free_lime: number(line, "free_lime_pct", 0, 5)? * 1000,
        kiln_dust: small("kiln_dust_kg", 0, 1000)?,
    })
}

fn no_line(why: NoLine) -> CliError {
    CliError::usage(why.0)
}

fn heats(table: &Json) -> Heats {
    let whole = |value: &Json| match value {
        Json::Int(value) => *value,
        _ => panic!("the compiled table should hold a whole number here"),
    };
    let given = field(table, "heats");
    let column = |name: &str| items(field(given, name)).iter().map(whole).collect::<Vec<_>>();
    let mol: Flow = column("mg_per_mol").try_into().expect("a molar mass for each substance");
    let rows: Vec<Vec<i128>> =
        items(field(given, "mj_per_kg")).iter().map(|row| items(row).iter().map(whole).collect()).collect();
    assert_eq!(rows.len(), NAMES.len(), "the compiled table holds every substance");
    Heats {
        grid: column("grid"),
        mol,
        rows,
        water: whole(field(given, "water_mj_per_kg")),
        clay_water: whole(field(given, "clay_water_mj_per_kg")),
    }
}

/// The settings of `line` with those of `change` in their place.
fn with(line: &Json, change: &Json) -> Json {
    let (Json::Obj(line), Json::Obj(change)) = (line, change) else { unreachable!("both were read as objects") };
    let mut out = line.clone();
    for (name, value) in change {
        match out.iter_mut().find(|(other, _)| other == name) {
            Some((_, old)) => old.clone_from(value),
            None => out.push((name.clone(), value.clone())),
        }
    }
    Json::Obj(out)
}

fn told(heats: &Heats, id: &str, r: &Steady, first: Option<&Steady>) -> Json {
    let celsius = |t: i128| decimal(t - ZERO_C, K, 0);
    // From billionths of a kilogram, or millijoules, for a kilogram of clinker.
    let tonne = |v: i128| decimal(v, 1_000_000, 0);
    let tenths = |v: i128| decimal(v, 1_000_000, 1);
    let (rest, oxygen) = heats.dry(&r.exhaust);
    let moles = |k: usize| half_up(r.exhaust[k] * 1_000_000, heats.mol[k]);
    let flows = |rows: &[(&'static str, i128)]| Json::obj(rows.iter().map(|(name, v)| (*name, tenths(*v))).collect());
    Json::obj(vec![
        ("id", Json::str(id)),
        ("stages", Json::Str(r.stages.len().to_string())),
        ("fuel_gj_per_t", decimal(r.heat, KG, 3)),
        ("more_than_the_line_mj", first.map_or(Json::Null, |first| tonne(r.heat - first.heat))),
        ("kiln_share_pct", decimal(100 * r.kiln_heat, r.heat, 1)),
        ("kiln_fuel_kg", tenths(r.kiln_fuel)),
        ("calciner_fuel_kg", tenths(r.calciner_fuel)),
        ("meal_kg", tonne(r.meal)),
        ("meal_fed_kg", tonne(r.fed)),
        ("stages_c", Json::Arr(r.stages.iter().map(|t| celsius(*t)).collect())),
        (
            "exhaust",
            Json::obj(vec![
                ("c", celsius(r.stages[0])),
                ("kg", tonne(r.exhaust.iter().sum())),
                // A mole of gas fills 22.414 litres at 0 C.
                ("nm3", decimal((rest + oxygen + moles(H2O)) * 22_414, 1_000_000_000_000, 0)),
                ("co2_pct_dry", decimal(100 * moles(CO2), rest + oxygen, 1)),
                ("o2_pct_dry", decimal(100 * oxygen, rest + oxygen, 1)),
                ("above_100c_mj", tonne(r.above_100)),
                ("dust_kg", tonne(r.dust)),
            ]),
        ),
        ("co2_kg", Json::obj(vec![("stone", tonne(r.stone_co2)), ("fuel", tonne(r.fuel_co2))])),
        (
            "cooler",
            Json::obj(vec![
                ("clinker_c", celsius(r.cooler.clinker_t)),
                ("air_c", celsius(r.cooler.air_t)),
                ("kiln_air_kg", tonne(r.second)),
                ("calciner_air_kg", tonne(r.third)),
                ("vent_kg", tonne(r.cooler.vent)),
                ("vent_c", celsius(r.cooler.vent_t)),
                ("exchange_pct", decimal(100 * r.gain, KG, 2)),
            ]),
        ),
        ("heat_in_mj", flows(&r.comes)),
        ("heat_out_mj", flows(&r.goes)),
    ])
}

/// `fconc kiln line --input PATH`.
pub(super) fn line(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let asked = &input.value;
    s::object(asked, "kiln line", &["schema", "heat_basis", "like", "line", "changes"])?;
    if s::text(s::required(asked, "schema")?, "schema")? != SCHEMA {
        return Err(CliError::usage(format!("schema must be {SCHEMA}")));
    }
    if asked.get("heat_basis") != Some(&Json::str("Net")) {
        return Err(basis("heat_basis must be Net: give every fuel's gj_per_t by the lower heating value".to_owned()));
    }
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let heats = heats(&table);
    let lines = items(field(&table, "lines"));
    let known = match asked.get("like") {
        None => Json::obj(vec![]),
        Some(name) => {
            let name = s::text(name, "like")?;
            let row = lines.iter().find(|row| text(field(row, "id")) == name).ok_or_else(|| {
                let all: Vec<_> = lines.iter().map(|row| text(field(row, "id"))).collect();
                CliError::usage(format!("no line {name:?} in the table; it has {}", all.join(", ")))
            })?;
            field(row, "line").clone()
        }
    };
    let given = match asked.get("line") {
        None => Json::obj(vec![]),
        Some(given) => {
            s::object(given, "line", &SETTINGS)?;
            given.clone()
        }
    };
    let own = with(&known, &given);
    let first = settings(&heats, &own)?;
    let steady = solve(&heats, &first, None).map_err(no_line)?;
    let mut cases = vec![told(&heats, THE_LINE, &steady, None)];
    let changes: &[Json] = match asked.get("changes") {
        None => &[],
        Some(list) => s::array(list, "changes")?,
    };
    if changes.len() > MOST_CHANGES {
        return Err(CliError::usage(format!("changes holds at most {MOST_CHANGES} entries")));
    }
    let mut ids = vec![THE_LINE];
    for row in changes {
        s::object(row, "change", &["id", "line"])?;
        let id = label(row)?;
        if ids.contains(&id) {
            return Err(CliError::usage(format!("two cases are called {id:?}")));
        }
        ids.push(id);
        let change = s::required(row, "line")?;
        s::object(change, "line", &SETTINGS)?;
        // Whatever goes wrong here goes wrong in this change.
        let blame = |error: CliError| CliError { what: format!("change {id:?}: {}", error.what), ..error };
        let changed = settings(&heats, &with(&own, change)).map_err(blame)?;
        // A change keeps the line's cooler, unless it says how cold the clinker is behind another one.
        let gain = change.get("clinker_out_c").is_none().then_some(steady.gain);
        let again = solve(&heats, &changed, gain).map_err(|why| blame(no_line(why)))?;
        cases.push(told(&heats, id, &again, Some(&steady)));
    }
    let promised = |fuel: &Fuel| decimal(fuel.by_elements(), 10_000 * UNIT, 1);
    Ok(VerbOutput::KilnLine(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("credit", field(&table, "credit").clone()),
        ("line", own),
        (
            "heat_by_elements_gj_per_t",
            Json::obj(vec![
                ("kiln_fuel", promised(&first.kiln_fuel)),
                ("calciner_fuel", promised(&first.calciner_fuel)),
            ]),
        ),
        ("cases", Json::Arr(cases)),
        ("checks", field(&table, "checks").clone()),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
