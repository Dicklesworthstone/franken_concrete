//! What happens to the concrete of each load, from the loading bay to discharge (plan §44.24, BD-110).
//!
//! Slump, temperature and yield stress come from published measurements, each named at its table. What a source did not
//! test is [`Unknown`], with the reason, and never the nearest thing it did test. Weights and the first slump are drawn
//! inside ASTM C94's tolerances. The day's log says when things happen; nothing here changes that. On a day whose sites
//! test the slump, a load has the slump that its plant and its site gave it ([`slump`](mod@crate::slump)).
//!
//! `reference/load.py` is a second implementation, and `tests/loads.rs` requires equal tickets and readings.

use crate::day::Day;
use crate::draws::{Stream, around, draw};
use crate::play::{Event, What};
use crate::slump::{HELD, after_water, dose, first, off};
use std::collections::BTreeMap;
use std::fmt;

/// Seconds in the drum at which slump was measured.
const MEASURED: [i64; 5] = [300, 900, 3600, 5400, 7200];
/// The slump ordered, 4 in, in micrometres.
pub const TARGET_UM: i64 = 100_000;
/// How far it may be off: 1 in (ASTM C94/C94M-20, 7.1.2, for a target of 2 to 4 in).
pub const TOLERANCE_UM: i64 = 25_000;
/// One material of the mix: its name, pounds per cubic yard, and the scale's tolerance in millionths.
///
/// The Pacific Northwest's average 4000 psi concrete: NRMCA Member National and Regional LCA Benchmark, V3.0 (Athena,
/// 2019), table B5, p. 74. The slump study's concrete was made there; its own mix is not printed. The tolerances are
/// those of ASTM C94/C94M-20: 9.1 cement, 9.2.1 aggregate weighed alone, 9.3 batch water.
pub const MIX: [(&str, i64, i64); 8] = [
    ("cement", 500, 10_000),
    ("fly_ash", 129, 10_000),
    ("slag_cement", 16, 10_000),
    ("water", 302, 10_000),
    ("crushed_coarse", 129, 20_000),
    ("natural_coarse", 1614, 20_000),
    ("crushed_fine", 75, 20_000),
    ("natural_fine", 1277, 20_000),
];
const WATER: usize = 3;
/// The highest air temperature at which ACI's cold-weather rule is used, in thousandths of a °F: cold weather is a
/// daily mean below it.
const COLD_AIR: i64 = 40_000;
/// The Texas trucks were tested in hotter air than this, in thousandths of a °F.
const HOT_AIR: i64 = 90_000;
/// The mean rise of 19 Texas truck loads, by seconds since batching, in thousandths of a °F: FHWA/TX-89+1117-2,
/// fig. 5.21, p. 177. The trucks arrived after 10 to 15 minutes (p. 48), and the first reading was then.
const HOT_RISE: [(i64, i64); 4] = [(900, 0), (1800, 1_250), (3600, 3_250), (5400, 6_000)];
/// A reading is taken at least this often while the drum turns, in seconds.
pub const EVERY: i64 = 300;

/// Why a value is not known.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unknown {
    /// Before its source's first measurement.
    Early,
    /// After its source's last measurement.
    Late,
    /// Its source did not test this drum speed.
    Speed,
    /// No temperature was given.
    NotGiven,
    /// No source covers this air temperature.
    Air,
    /// Its source did not test concrete at this temperature.
    Concrete,
    /// The slump it depends on is unknown.
    Slump,
    /// Its source stops at a slump of 100 mm.
    Stiff,
}

impl Unknown {
    /// The word for it, as the reference prints it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Early => "early",
            Self::Late => "late",
            Self::Speed => "speed",
            Self::NotGiven => "not_given",
            Self::Air => "air",
            Self::Concrete => "concrete",
            Self::Slump => "slump",
            Self::Stiff => "stiff",
        }
    }

    /// The reason in words.
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::Early => "before its source's first measurement",
            Self::Late => "after its source's last measurement",
            Self::Speed => "its source did not test this drum speed",
            Self::NotGiven => "no temperature was given, or the station has none for that hour",
            Self::Air => "no source covers this air temperature",
            Self::Concrete => "its source did not test concrete at this temperature",
            Self::Slump => "the slump is unknown",
            Self::Stiff => "its source stops at a slump of 100 mm",
        }
    }
}

/// A value, or why there is none.
pub type Known = Result<i64, Unknown>;

/// What the day does not say.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Setting {
    /// Drum turns a minute from the end of loading to discharge.
    pub rpm: i64,
    /// Whether the mix holds a retarder.
    pub retarder: bool,
    /// The air at the 24 full hours of the day, from midnight, in thousandths of a °F. A load meets the air of the hour
    /// nearest the end of its loading.
    pub air: [Option<i64>; 24],
    /// The concrete's in whole °F: at the end of loading in cold air, at the first reading on site in hot air.
    pub concrete: Option<i64>,
}

impl Default for Setting {
    fn default() -> Self {
        Self { rpm: 4, retarder: false, air: [None; 24], concrete: None }
    }
}

/// The straight line between the two measured points around `x`, rounded down.
fn along(points: &[(i64, i64)], x: i64) -> Known {
    if points.first().is_none_or(|first| x < first.0) {
        return Err(Unknown::Early);
    }
    for pair in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if x <= x1 {
            return Ok((y0 * (x1 - x) + y1 * (x - x0)).div_euclid(x1 - x0));
        }
    }
    Err(Unknown::Late)
}

/// Slump in micrometres after `turning` seconds in the drum, when it was `first` after five minutes.
///
/// WA-RD 831.1 (Trejo and Chen, WSDOT, 2014), table 7-4, p. 268: the mean of two tests, in millimetres, of a Class 4000
/// concrete mixed centrally and then turned in a truck mixer. The row for 8 rpm with retarder disagrees with itself in
/// inches; the millimetres are the ones that give the report's printed R² of 94%.
///
/// # Errors
///
/// [`Unknown`] for a drum speed or a time that the report did not test.
pub fn slump(setting: &Setting, first: i64, turning: i64) -> Known {
    let row: &[i64] = match (setting.rpm, setting.retarder) {
        (4, false) => &[98, 83, 60, 41, 10],
        (4, true) => &[102, 92, 35, 19, 10],
        (8, false) => &[95, 83, 38, 10, 0],
        (8, true) => &[121, 70, 41, 16, 6],
        (15, false) => &[137, 108, 22, 0],
        (15, true) => &[146, 98, 13, 6],
        _ => return Err(Unknown::Speed),
    };
    let points: Vec<_> = MEASURED.iter().zip(row).map(|(at, mm)| (*at, first * mm / row[0])).collect();
    along(&points, turning)
}

/// The concrete's temperature in thousandths of a °F, in air of `air` thousandths of a °F, when it was `concrete` °F at
/// first. `age` runs from the start of batching, `turning` from the end of loading.
///
/// In cold air, ACI 306R-88, eq. 3-6, p. 306R-7: in a revolving drum the drop in an hour is 0.25 (tr − ta), with tr the
/// temperature at the job. In hot air, the mean rise of 19 Texas loads.
///
/// # Errors
///
/// [`Unknown`] between the two, or outside what the Texas loads cover.
pub fn temperature(air: Option<i64>, concrete: Option<i64>, age: i64, turning: i64) -> Known {
    let (Some(air), Some(concrete)) = (air, concrete) else {
        return Err(Unknown::NotGiven);
    };
    let warm = 1000 * concrete;
    if air <= COLD_AIR {
        if warm < air {
            return Err(Unknown::Concrete);
        }
        return Ok((14_400 * warm + turning * air).div_euclid(14_400 + turning));
    }
    if air <= HOT_AIR {
        return Err(Unknown::Air);
    }
    if !(81..=90).contains(&concrete) {
        return Err(Unknown::Concrete); // the loads' first readings were 85.5 ± 4.5 °F (p. 178)
    }
    along(&HOT_RISE.map(|(at, rise)| (at, warm + rise)), age)
}

/// Yield stress in thousandths of a pascal, from slump in micrometres and density in g/m³.
///
/// NISTIR 6094 (Ferraris and de Larrard, 1998), eq. 19, p. 44: density / 347 × (300 − slump) + 212, in kg/m³ and
/// millimetres, for slumps above 100 mm (p. 50). It misses that report's mixtures by 162 Pa on average.
///
/// # Errors
///
/// [`Unknown`] for stiffer concrete, or when the slump is unknown.
pub fn yield_stress(slump: Known, density: i64) -> Known {
    match slump {
        Err(_) => Err(Unknown::Slump),
        Ok(um) if um <= 100_000 => Err(Unknown::Stiff),
        Ok(um) => Ok((density * (300_000 - um)).div_euclid(347_000) + 212_000),
    }
}

/// The concrete at one moment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reading {
    /// Seconds since midnight.
    pub at: i64,
    /// The event at that moment, if there was one.
    pub what: Option<What>,
    /// Seconds since batching began.
    pub age: i64,
    /// Thousandths of a drum turn since loading ended.
    pub turns: i64,
    /// Micrometres.
    pub slump: Known,
    /// Thousandths of a °F.
    pub temperature: Known,
    /// Thousandths of a pascal.
    pub yield_stress: Known,
}

/// One load: its ticket, and what is known of its concrete at each reading.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Load {
    /// The order's number.
    pub order: usize,
    /// The load's number within the order.
    pub number: u64,
    /// The truck that carries it.
    pub truck: usize,
    /// Half cubic yards.
    pub volume: i64,
    /// What the mix asks for, in thousandths of a pound, in the order of [`MIX`].
    pub wanted: [i64; 8],
    /// What the scales showed.
    pub weighed: [i64; 8],
    /// Grams per cubic metre, from the weights and the volume.
    pub density: i64,
    /// Thousandths of a pound of water that the site may still add when the truck arrives (C94's 12.7).
    pub water_left: i64,
    /// What the site added of it, on a day whose sites test the slump.
    pub water_added: i64,
    /// Slump five minutes after loading, in micrometres.
    pub first_slump: i64,
    /// The air when loading ended, in thousandths of a °F.
    pub air: Option<i64>,
    /// From the end of loading to the start of discharge, or to refusal.
    pub readings: Vec<Reading>,
}

impl Load {
    fn new(day: &Day, event: &Event) -> Option<Self> {
        let (order, number, volume) = (event.order?, event.load?, event.volume);
        let mut wanted = MIX.map(|(_, pounds, _)| 1000 * pounds * volume / 2);
        let design = wanted[WATER];
        if day.tests {
            wanted[WATER] -= HELD * volume / 2;
        }
        let mut weighed = wanted;
        for ((index, weight), (_, _, tolerance)) in (0_u64..).zip(&mut weighed).zip(MIX) {
            *weight = around(draw(day.seed, Stream::Weight, order as u64, 8 * number + index), *weight, tolerance);
        }
        // 1 lb = 453.59237 g; half a cubic yard = 0.382277428992 m³.
        let grams = i128::from(weighed.iter().sum::<i64>()) * 453_592_370_000;
        let density = i64::try_from(grams / (i128::from(volume) * 382_277_428_992)).ok()?;
        Some(Self {
            order,
            number,
            truck: event.truck?,
            volume,
            wanted,
            weighed,
            density,
            water_left: (design - weighed[WATER]).max(0),
            water_added: 0,
            first_slump: if day.tests {
                first(day, event.plant?, order, number)
            } else {
                TARGET_UM + off(day, order, number)
            },
            air: None,
            readings: Vec::new(),
        })
    }

    /// Reads the concrete at each event from the end of loading on, and every [`EVERY`] seconds between.
    fn read(&mut self, day: &Day, setting: &Setting, times: &[(What, i64)]) {
        let when = |wanted: What| times.iter().find(|(what, _)| *what == wanted).map(|(_, at)| *at);
        let (Some(batched), Some(loaded)) = (when(What::Loading), when(What::Loaded)) else {
            return;
        };
        self.air = usize::try_from((loaded + 1800) / 3600).ok().and_then(|hour| setting.air[hour.min(23)]);
        let end = times.iter().map(|(_, at)| *at).max().unwrap_or(loaded);
        let mut moments = BTreeMap::new();
        let mut at = loaded;
        while at < end {
            moments.insert(at, None);
            at += EVERY;
        }
        // A later event in the same second replaces an earlier one, as in the reference.
        moments.extend(times.iter().filter(|(_, at)| *at >= loaded).map(|(what, at)| (*at, Some(*what))));
        let mut first = self.first_slump;
        for (at, what) in moments {
            let (age, turning) = (at - batched, at - loaded);
            let slump = slump(setting, first, turning);
            if what == Some(What::Watered) {
                // This reading is of the load before its water.
                self.water_added = dose(first, turning) * self.volume / 2;
                first = after_water(day, self.order, self.number, first, turning);
            }
            self.readings.push(Reading {
                at,
                what,
                age,
                turns: setting.rpm * turning * 1000 / 60,
                slump,
                temperature: temperature(self.air, setting.concrete, age, turning),
                yield_stress: yield_stress(slump, self.density),
            });
        }
    }

    /// Whether the slump is within C94's tolerance when the pour begins; `None` when it is unknown or was refused.
    #[must_use]
    pub fn in_tolerance(&self) -> Option<bool> {
        let last = self.readings.last().filter(|r| r.what == Some(What::Pouring))?;
        last.slump.ok().map(|um| (um - TARGET_UM).abs() <= TOLERANCE_UM)
    }
}

/// The ticket on one line, then one line per reading, as `reference/load.py` prints them.
impl fmt::Display for Load {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "load {} {} {}", self.order, self.number, self.volume)?;
        for weight in self.weighed {
            write!(f, " {weight}")?;
        }
        let air = self.air.map_or_else(|| "-".to_owned(), |air| air.to_string());
        writeln!(f, " {} {} {} {} {air}", self.density, self.water_left, self.water_added, self.first_slump)?;
        let known = |value: Known| value.map_or_else(|why| format!("?{}", why.word()), |v| v.to_string());
        for r in &self.readings {
            let what = r.what.map_or("-", What::word);
            let (slump, warmth, stress) = (known(r.slump), known(r.temperature), known(r.yield_stress));
            writeln!(f, "{} {what} {} {} {slump} {warmth} {stress}", r.at, r.age, r.turns)?;
        }
        Ok(())
    }
}

/// The day's loads, in the order in which loading ended.
///
/// # Panics
///
/// When the day's sites test the slump and `setting` has another drum speed than 4 or a retarder. The engine decided
/// with neither, so the readings would contradict the day's log.
#[must_use]
pub fn loads(day: &Day, log: &[Event], setting: &Setting) -> Vec<Load> {
    assert!(!day.tests || (setting.rpm, setting.retarder) == (4, false), "the sites tested another concrete");
    let mut found = BTreeMap::new();
    let mut order = Vec::new();
    for event in log {
        let (Some(booking), Some(number)) = (event.order, event.load) else {
            continue;
        };
        let key = (booking, number);
        if event.what == What::Loading
            && let Some(load) = Load::new(day, event)
        {
            found.insert(key, (load, Vec::new()));
        }
        let kept =
            [What::Loading, What::Loaded, What::Left, What::Arrived, What::Watered, What::Pouring, What::Refused];
        if kept.contains(&event.what)
            && let Some((_, times)) = found.get_mut(&key)
        {
            times.push((event.what, event.at));
        }
        if event.what == What::Loaded {
            order.push(key);
        }
    }
    let finished = order.iter().filter_map(|key| found.remove(key));
    finished
        .map(|(mut load, times)| {
            load.read(day, setting, &times);
            load
        })
        .collect()
}
