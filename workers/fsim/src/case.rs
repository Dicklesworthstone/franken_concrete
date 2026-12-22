//! Case files: one placed section, its weather and what was measured in it.
//!
//! Every number in a case file is a decimal string in the units of its source, and is converted here. A series is one
//! string of numbers with single spaces. `cases/extract_austin.py` writes the two that ship.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;

use crate::hydration::{Inputs, Mix, ZERO_C};
use crate::weather::{Moment, Weather, vertical};

const KG_M3: f64 = 0.453_592_37 / 0.764_554_857_984; // from lb/yd3
const W_M_K: f64 = 1.730_735; // from BTU/(h ft F)
const J_KG_K: f64 = 4186.8; // from BTU/(lb F)
const MPH: f64 = 0.447_04;
const INCH: f64 = 0.0254;

/// Kelvin from degrees Fahrenheit.
#[must_use]
pub fn kelvin(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) / 1.8 + ZERO_C
}

/// Degrees Fahrenheit from kelvin.
#[must_use]
pub fn fahrenheit(kelvin: f64) -> f64 {
    (kelvin - ZERO_C) * 1.8 + 32.0
}

/// A thermometer cast into the section.
#[derive(Clone, Debug)]
pub struct Sensor {
    /// Its name in the source, and the corner of the section it was near.
    pub name: String,
    /// Distance from the two outer faces, m.
    pub at: [f64; 2],
    /// What it read, F, every hour from the first hour after placement until it failed.
    pub seen_f: Vec<f64>,
}

/// One case.
#[derive(Clone, Debug)]
pub struct Case {
    /// The case's name.
    pub name: String,
    /// BLAKE3 of the file's bytes.
    pub digest: String,
    /// Half the width and half the depth of the section, m.
    pub half: [f64; 2],
    /// Temperature of the concrete when placed, K.
    pub placed_k: f64,
    /// The mix.
    pub mix: Mix,
    /// Named sets of hydration and thermal inputs.
    pub inputs: Vec<(String, Inputs)>,
    /// The weather around it.
    pub weather: Weather,
    /// The thermometers.
    pub sensors: Vec<Sensor>,
    /// Another program's hourly centre temperature from the same inputs, F.
    pub concreteworks_f: Vec<(String, Vec<f64>)>,
    /// Compressive strength of cylinders of the same concrete: age in hours, strength in psi.
    pub cylinders: Vec<(f64, f64)>,
}

/// A place in a case file, and its path for messages.
pub(crate) struct At<'a>(pub(crate) &'a Json, pub(crate) String);

impl<'a> At<'a> {
    pub(crate) fn get(&self, key: &str) -> Result<At<'a>, String> {
        let path = format!("{}.{key}", self.1);
        self.0.get(key).map(|v| At(v, path.clone())).ok_or(format!("{path} is missing"))
    }

    pub(crate) fn text(&self) -> Result<&'a str, String> {
        if let Json::Str(s) = self.0 { Ok(s) } else { Err(format!("{} is not a string", self.1)) }
    }

    pub(crate) fn list(&self) -> Result<Vec<At<'a>>, String> {
        let Json::Arr(items) = self.0 else { return Err(format!("{} is not a list", self.1)) };
        Ok(items.iter().enumerate().map(|(i, v)| At(v, format!("{}[{i}]", self.1))).collect())
    }

    pub(crate) fn numbers(&self) -> Result<Vec<f64>, String> {
        let one = |s: &str| s.parse::<f64>().ok().filter(|v| v.is_finite());
        let all: Option<Vec<f64>> = self.text()?.split(' ').map(one).collect();
        all.ok_or(format!("{} is not a list of decimal numbers", self.1))
    }

    pub(crate) fn number(&self) -> Result<f64, String> {
        match self.numbers()?[..] {
            [v] => Ok(v),
            _ => Err(format!("{} is not one number", self.1)),
        }
    }

    fn positive(&self, key: &str) -> Result<f64, String> {
        let at = self.get(key)?;
        at.number()?.gt(&0.0).then(|| at.number()).ok_or(format!("{} is not above zero", at.1))?
    }
}

impl Case {
    /// Reads a case file.
    ///
    /// # Errors
    /// The first field that is missing or is not what the format says, named by its path.
    pub fn read(text: &str) -> Result<Self, String> {
        let doc = Json::parse(text).map_err(|e| e.to_string())?;
        let root = At(&doc, "case".to_owned());
        let (section, placed, mix) = (root.get("section")?, root.get("placed")?, root.get("mix_lb_per_yd3")?);
        let [cement, ash, water, coarse, fine] =
            ["cement", "fly_ash", "water", "coarse", "fine"].map(|k| mix.positive(k));
        let mut inputs = Vec::new();
        for i in root.get("inputs")?.list()? {
            let one = Inputs {
                activation: i.positive("activation_j_mol")?,
                tau_h: i.positive("tau_h")?,
                beta: i.positive("beta")?,
                alpha_u: i.positive("alpha_u")?,
                heat: i.positive("hu_j_kg")?,
                conductivity: i.positive("k_btu_h_ft_f")? * W_M_K,
                aggregate_cp: i.positive("cp_aggregate_btu_lb_f")? * J_KG_K,
            };
            if one.alpha_u > 1.0 {
                return Err(format!("{}.alpha_u is above 1", i.1));
            }
            inputs.push((i.get("name")?.text()?.to_owned(), one));
        }
        let measured = root.get("measured")?;
        hourly(&measured)?;
        let mut sensors = Vec::new();
        for s in measured.get("sensors")?.list()? {
            let at = s.get("at_in")?.list()?;
            let [x, y] = &at[..] else { return Err(format!("{}.at_in is not two numbers", s.1)) };
            let name = format!("{} {}", s.get("name")?.text()?, s.get("corner")?.text()?);
            sensors.push(Sensor { name, at: [x.number()? * INCH, y.number()? * INCH], seen_f: s.get("f")?.numbers()? });
        }
        let theirs = root.get("concreteworks_centre")?;
        hourly(&theirs)?;
        let theirs = theirs.get("predicted")?.list()?;
        let cylinders = root.get("cylinder_psi")?;
        let (ages, strengths) = (cylinders.get("age_h")?.numbers()?, cylinders.get("f_c")?.numbers()?);
        if ages.len() != strengths.len() || ages[0] <= 0.0 || !ages.is_sorted_by(|a, b| a < b) {
            return Err(format!("{} needs one strength for each age, in order of age", cylinders.1));
        }
        Ok(Self {
            name: root.get("case")?.text()?.to_owned(),
            digest: hash_bytes(text.as_bytes()).to_hex(),
            half: [section.positive("width_in")? * INCH / 2.0, section.positive("depth_in")? * INCH / 2.0],
            placed_k: kelvin(placed.get("temperature_f")?.number()?),
            mix: Mix {
                cementitious: (cement? + ash?) * KG_M3,
                water: water? * KG_M3,
                aggregate: (coarse? + fine?) * KG_M3,
            },
            inputs,
            weather: weather(&root, &placed)?,
            sensors,
            concreteworks_f: theirs
                .iter()
                .map(|p| Ok((p.get("name")?.text()?.to_owned(), p.get("f")?.numbers()?)))
                .collect::<Result<_, String>>()?,
            cylinders: ages.into_iter().zip(strengths).collect(),
        })
    }
}

fn hourly(at: &At<'_>) -> Result<(), String> {
    let steps = (at.get("from_h")?.number()?, at.get("step_h")?.number()?);
    if steps == (1.0, 1.0) { Ok(()) } else { Err(format!("{} is not hourly from the first hour", at.1)) }
}

fn weather(root: &At<'_>, placed: &At<'_>) -> Result<Weather, String> {
    let w = root.get("weather")?;
    let when = |at: At<'_>| Moment::parse(at.text()?).ok_or(format!("{} is not YYYY-MM-DDTHH:MM", at.1));
    let (start, poured) = (when(w.get("start_local")?)?, when(placed.get("local_time")?)?);
    let step_h = w.positive("step_min")? / 60.0;
    let start_h = 24.0 * (f64::from(start.day) - f64::from(poured.day)) + start.hour - poured.hour;
    let latitude = root.get("site")?.get("latitude_deg")?.number()?.to_radians();
    let (air, wind) = (w.get("air_f")?.numbers()?, w.get("wind_mph")?.numbers()?);
    let today = w.get("solar_wh_m2_today")?.numbers()?;
    if air.len() < 3 || air.len() != wind.len() || air.len() != today.len() || start_h > 0.0 {
        return Err(format!("{} needs three series of one length that start before placement", w.1));
    }
    // The station adds sunlight up from midnight, so an interval's share is a difference, and midnight's reset is none.
    let sun = today.windows(2).enumerate().map(|(i, pair)| {
        let level = (pair[1] - pair[0]).max(0.0) / step_h;
        vertical(level, latitude, start.after((i as f64 + 0.5) * step_h))
    });
    Ok(Weather {
        start_h,
        step_h,
        sun: sun.collect(),
        kelvin: air.into_iter().map(kelvin).collect(),
        wind: wind.into_iter().map(|v| v * MPH).collect(),
    })
}
