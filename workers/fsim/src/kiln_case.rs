//! Case files for a kiln: its inputs, each with the page it came from, and its published shell temperatures.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;

use crate::case::At;

/// One input as the case file gives it.
#[derive(Clone, Debug)]
pub struct Given {
    /// Its name.
    pub name: String,
    /// Its value, as written.
    pub value: String,
    /// The page it came from, or `assumed:` or `calculated:` and why.
    pub source: String,
}

macro_rules! inputs {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        /// The inputs of a kiln, in the units of their names.
        #[derive(Clone, Copy, Debug)]
        pub struct Inputs {
            $($(#[$doc])* pub $name: f64,)*
        }

        impl Inputs {
            const NAMES: &[&str] = &[$(stringify!($name)),*];

            fn read(find: impl Fn(&str) -> Result<f64, String>) -> Result<Self, String> {
                Ok(Self { $($name: find(stringify!($name))?,)* })
            }
        }
    };
}

inputs! {
    /// Length of the tube, m.
    length_m,
    /// Outside diameter of the steel shell, m.
    shell_diameter_m,
    /// Fall of the tube, percent of its length.
    slope_percent,
    /// Clinker made, t/h.
    clinker_t_h,
    /// Share of the calcite already gone from the meal when it enters the kiln.
    calcined_at_inlet,
    /// Temperature of the meal when it enters the kiln, C.
    meal_c,
    /// Lime in the clinker, mass percent.
    clinker_cao_pct,
    /// Silica in the clinker, mass percent.
    clinker_sio2_pct,
    /// Alumina in the clinker, mass percent.
    clinker_al2o3_pct,
    /// Iron oxide in the clinker, mass percent.
    clinker_fe2o3_pct,
    /// Magnesia in the clinker, mass percent.
    clinker_mgo_pct,
    /// Fuel burnt at the main burner, kg/h.
    fuel_kg_h,
    /// Net calorific value of the fuel, kJ/kg.
    fuel_net_kj_kg,
    /// Carbon in the fuel, mass percent.
    fuel_c_pct,
    /// Hydrogen in the fuel, mass percent.
    fuel_h_pct,
    /// Sulphur in the fuel, mass percent.
    fuel_s_pct,
    /// Air beyond what the fuel needs, as a share of that need.
    excess_air,
    /// Air blown through the burner, kg/h.
    primary_air_kg_h,
    /// Its temperature, C.
    primary_air_c,
    /// Temperature of the rest of the air, which comes from the cooler, C.
    secondary_air_c,
    /// Air around the shell, C.
    ambient_c,
    /// Wind over the shell, m/s.
    wind_m_s,
    /// Air pressure, atm.
    pressure_atm,
    /// Temperature at which the plant says clinker leaves the kiln, C. Only `Kiln::close` uses it.
    discharge_c,
    /// Thickness of the steel, m.
    shell_thickness_m,
    /// Thickness of whole brick, m.
    brick_thickness_m,
    /// Angle at which the bed slides, degrees.
    repose_deg,
    /// Bulk density of the bed, kg/m3.
    bed_density_kg_m3,
    /// Conductivity of the bed, W/(m K).
    bed_conductivity_w_mk,
    /// Speed of the grains that slide down the top of the bed, m/s.
    surface_speed_m_s,
    /// Length of the flame in inside diameters.
    flame_diameters,
    /// Clinker dust that the air carries back into the kiln, kg per kg of clinker.
    dust_kg_per_kg_clinker,
    /// Time by which reactions trail their temperature windows, s.
    reaction_lag_s,
}

/// Inputs that may be zero. The rest must be above it.
const MAY_BE_ZERO: &[&str] = &[
    "fuel_s_pct",
    "fuel_h_pct",
    "excess_air",
    "wind_m_s",
    "dust_kg_per_kg_clinker",
    "calcined_at_inlet",
    "reaction_lag_s",
];
/// Inputs that are shares of one.
const SHARES: &[&str] = &["calcined_at_inlet", "excess_air", "dust_kg_per_kg_clinker"];

/// How fast the tube turns: plants print one of the two, and the residence formula gives the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    /// Turns per minute.
    Rpm(f64),
    /// Minutes the bed takes from end to end.
    Minutes(f64),
}

/// Published shell temperatures. Distances are from the outlet, which is the burner's end.
#[derive(Clone, Debug)]
pub struct Shell {
    /// Where each reading starts, m.
    pub from_m: Vec<f64>,
    /// Where it ends, m.
    pub to_m: Vec<f64>,
    /// The mean temperature between the two, C.
    pub celsius: Vec<f64>,
    /// Whether the reading counts; the case file says which do not.
    pub scored: Vec<bool>,
    /// Edges of the zones that get one resistance each when the wall is fitted, m.
    pub zones_m: Vec<f64>,
}

impl Shell {
    /// Root mean square and mean error of computed temperatures over the scored readings, C.
    #[must_use]
    pub fn error(&self, computed: &[f64]) -> (f64, f64) {
        let gaps = self.scored_of(computed).zip(self.scored_of(&self.celsius)).map(|(a, b)| a - b);
        let gaps: Vec<f64> = gaps.collect();
        let n = gaps.len() as f64;
        ((gaps.iter().map(|g| g * g).sum::<f64>() / n).sqrt(), gaps.iter().sum::<f64>() / n)
    }

    /// How far the scored readings themselves spread about their mean, C.
    #[must_use]
    pub fn spread(&self) -> f64 {
        let seen: Vec<f64> = self.scored_of(&self.celsius).collect();
        let n = seen.len() as f64;
        let middle = seen.iter().sum::<f64>() / n;
        (seen.iter().map(|t| (t - middle) * (t - middle)).sum::<f64>() / n).sqrt()
    }

    fn scored_of<'a>(&'a self, values: &'a [f64]) -> impl Iterator<Item = f64> + 'a {
        values.iter().zip(&self.scored).filter(|(_, scored)| **scored).map(|(v, _)| *v)
    }
}

/// One kiln.
#[derive(Clone, Debug)]
pub struct KilnCase {
    /// The case's name.
    pub name: String,
    /// One line that names the plant and the day.
    pub what: String,
    /// BLAKE3 of the file's bytes.
    pub digest: String,
    /// What a reader must know before using it.
    pub caveats: Vec<String>,
    /// Every input as written, with its source.
    pub given: Vec<Given>,
    /// The inputs.
    pub inputs: Inputs,
    /// How fast it turns.
    pub pace: Pace,
    /// The published shell.
    pub shell: Shell,
    /// Oxygen measured in the dry gas at the feed end, percent.
    pub o2_dry_pct: f64,
}

impl KilnCase {
    /// Reads a case file.
    ///
    /// # Errors
    /// The first field that is missing, unknown, repeated or out of its range.
    pub fn read(text: &str) -> Result<Self, String> {
        let doc = Json::parse(text).map_err(|e| e.to_string())?;
        let root = At(&doc, "case".to_owned());
        let owned = |at: &At<'_>, key: &str| Ok::<_, String>(at.get(key)?.text()?.to_owned());
        let mut given: Vec<Given> = Vec::new();
        for row in root.get("inputs")?.list()? {
            let one =
                Given { name: owned(&row, "name")?, value: owned(&row, "value")?, source: owned(&row, "source")? };
            let known = Inputs::NAMES.contains(&one.name.as_str()) || ["rpm", "residence_min"].contains(&&*one.name);
            if !known || given.iter().any(|g| g.name == one.name) {
                return Err(format!("{}: {} is unknown or repeated", row.1, one.name));
            }
            given.push(one);
        }
        let find = |name: &str| {
            let row = given.iter().find(|g| g.name == name).ok_or(format!("no input is named {name}"))?;
            let value: f64 = row.value.parse().map_err(|_| format!("{name} is not a number"))?;
            let low = if MAY_BE_ZERO.contains(&name) { value >= 0.0 } else { value > 0.0 };
            let high = value.is_finite() && (value <= 1.0 || !SHARES.contains(&name));
            (low && high).then_some(value).ok_or(format!("{name} cannot be {value}"))
        };
        let inputs = Inputs::read(find)?;
        let thickness = inputs.shell_thickness_m + inputs.brick_thickness_m;
        if thickness >= inputs.shell_diameter_m / 2.0 {
            return Err("the wall fills the whole kiln".to_owned());
        }
        let pace = match (find("rpm"), find("residence_min")) {
            (Ok(rpm), Err(_)) => Pace::Rpm(rpm),
            (Err(_), Ok(minutes)) => Pace::Minutes(minutes),
            _ => return Err("a kiln needs either rpm or residence_min, and not both".to_owned()),
        };
        Ok(Self {
            name: owned(&root, "case")?,
            what: owned(&root, "what")?,
            digest: hash_bytes(text.as_bytes()).to_hex(),
            caveats: root
                .get("caveats")?
                .list()?
                .iter()
                .map(|c| c.text().map(str::to_owned))
                .collect::<Result<_, _>>()?,
            shell: shell(&root.get("shell")?, inputs.length_m)?,
            o2_dry_pct: root.get("inlet_o2_dry_pct")?.get("value")?.number()?,
            given,
            inputs,
            pace,
        })
    }
}

fn shell(at: &At<'_>, length: f64) -> Result<Shell, String> {
    let series = |key: &str| at.get(key)?.numbers();
    let (from_m, to_m, celsius, zones_m) =
        (series("from_m")?, series("to_m")?, series("celsius")?, series("wall_zones_m")?);
    let mut scored = vec![true; celsius.len()];
    for number in at.get("unscored")?.text()?.split_whitespace() {
        let i = number.parse::<usize>().ok().filter(|i| (1..=scored.len()).contains(i));
        scored[i.ok_or(format!("{}.unscored: there is no reading {number}", at.1))? - 1] = false;
    }
    let ordered = from_m.iter().zip(&to_m).all(|(a, b)| 0.0 <= *a && a < b && *b <= length);
    if from_m.len() != to_m.len() || to_m.len() != celsius.len() || !ordered {
        return Err(format!("{} needs one start, end and temperature for each reading, inside the kiln", at.1));
    }
    let ends = zones_m.first() == Some(&0.0) && zones_m.last() == Some(&length);
    if !ends || !zones_m.is_sorted_by(|a, b| a < b) {
        return Err(format!("{}.wall_zones_m must rise from 0 to the kiln's length", at.1));
    }
    for zone in zones_m.windows(2) {
        let inside = |i: usize| scored[i] && (zone[0]..zone[1]).contains(&(0.5 * (from_m[i] + to_m[i])));
        if !(0..celsius.len()).any(inside) {
            return Err(format!("{}: no scored reading between {} and {} m", at.1, zone[0], zone[1]));
        }
    }
    Ok(Shell { from_m, to_m, celsius, scored, zones_m })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MUGHER: &str = include_str!("../cases/kiln-mugher.json");

    #[test]
    fn both_kilns_read() {
        let mugher = KilnCase::read(MUGHER).unwrap();
        assert_eq!((mugher.shell.celsius.len(), mugher.pace), (7, Pace::Rpm(3.855)));
        let elizabeth = KilnCase::read(include_str!("../cases/kiln-elizabeth.json")).unwrap();
        assert_eq!(elizabeth.shell.celsius.len(), 60);
        assert_eq!(elizabeth.shell.scored.iter().filter(|s| **s).count(), 49);
        assert_eq!(elizabeth.pace, Pace::Minutes(18.5));
        assert!(elizabeth.given.iter().all(|g| !g.source.is_empty()));
    }

    #[test]
    fn a_damaged_case_is_refused_by_name() {
        let refused = |from: &str, to: &str, why: &str| {
            assert_eq!(MUGHER.matches(from).count(), 1, "{from}");
            let e = KilnCase::read(&MUGHER.replace(from, to)).unwrap_err();
            assert!(e.contains(why), "{e}");
        };
        refused("\"wind_m_s\"", "\"wind\"", "wind is unknown");
        refused("\"wind_m_s\"", "\"rpm\"", "rpm is unknown or repeated");
        refused("\"3.855\"", "\"-3.855\"", "either rpm or residence_min");
        refused("\"clinker_t_h\"", "\"residence_min\"", "clinker_t_h");
        refused("\"0.95\"", "\"1.95\"", "calcined_at_inlet cannot be 1.95");
        refused("44.53 53.53 66\"", "44.53 53.53 60\"", "wall_zones_m");
        refused("\"unscored\": \"\"", "\"unscored\": \"8\"", "no reading 8");
        refused("\"unscored\": \"\"", "\"unscored\": \"7\"", "no scored reading between 53.53 and 66");
    }
}
