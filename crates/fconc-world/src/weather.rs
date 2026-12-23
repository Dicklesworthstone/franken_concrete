//! Measured weather by the hour, and how fast it dries fresh concrete (plan §44.25, BD-112).
//!
//! The readings are the files of `archive/twin/weather/`, which `tools/twin/weather_table.py` takes from NOAA's hourly
//! station network. `reference/weather.py` is a second implementation, and `tests/weather.rs` requires equal numbers.

/// Hours in the year that a file covers.
const HOURS: usize = 365 * 24;
/// One, in the fixed-point numbers of [`exp`].
const ONE: i128 = 1_000_000_000_000_000;
/// Below this evaporation, in millionths of a lb/ft²/h, plastic shrinkage cracks will probably not occur (Portland
/// Cement Association, in TTI 141-1, 1972, p. 7).
pub const UNLIKELY: i64 = 100_000;
/// Above about this evaporation they are more likely (the same page).
pub const LIKELIER: i64 = 200_000;

/// The readings of one hour, in tenths of a °C and tenths of a metre a second.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Hour {
    /// The air's temperature.
    pub temperature: Option<i64>,
    /// The dew point.
    pub dew_point: Option<i64>,
    /// The wind.
    pub wind: Option<i64>,
}

/// Tenths of a °C as thousandths of a °F.
#[must_use]
pub fn fahrenheit(tenths: i64) -> i64 {
    180 * tenths + 32_000
}

/// e to the power `over / under`, times [`ONE`]. Good to twelve digits where the power is between -8 and 5.
fn exp(over: i128, under: i128) -> i128 {
    let part = over * ONE / under / 256;
    let (mut sum, mut term) = (ONE, ONE);
    for n in 1..=9 {
        term = term * part / ONE / n;
        sum += term;
    }
    for _ in 0..8 {
        sum = sum * sum / ONE;
    }
    sum
}

/// The pressure of saturated water vapour in kPa, times [`ONE`], at `milli_f` thousandths of a °F.
///
/// 0.61094 exp(17.625 t / (t + 243.04)), t in °C (Alduchov and Eskridge, J. Appl. Meteorol. 35, 1996).
fn vapour(milli_f: i64) -> i128 {
    let above_freezing = i128::from(milli_f) - 32_000;
    61_094 * exp(17_625 * above_freezing, 1000 * (above_freezing + 437_472)) / 100_000
}

impl Hour {
    /// The air's temperature in thousandths of a °F.
    #[must_use]
    pub fn air(&self) -> Option<i64> {
        self.temperature.map(fahrenheit)
    }

    /// Water lost from the surface of fresh concrete at `concrete` thousandths of a °F, in millionths of a lb/ft²/h.
    /// It is 0 where the dew point is above the concrete's temperature.
    ///
    /// Menzel's equation, 0.44 (`e_s` − `e_d`)(0.253 + 0.096 v), with v in miles an hour: Texas CTR 0-5106-1, eq. 3-35,
    /// p. 43. The report names no unit for the pressures; they are in psi, as `tests/weather.rs` shows with the chart of
    /// the Portland Cement Association.
    #[must_use]
    pub fn evaporation(&self, concrete: i64) -> Option<i64> {
        let (dew_point, wind) = (self.dew_point?, i128::from(self.wind?));
        let gap = vapour(concrete) - vapour(fahrenheit(dew_point));
        // 1 psi = 6.894757293168 kPa, and 1 mile an hour = 0.44704 m/s.
        let (over, under) = (440_000 * gap * (11_310_112 + 960_000 * wind), 6_894_757_293_168_000 * 44_704_000);
        i64::try_from(((over + under / 2) / under).max(0)).ok()
    }
}

/// One station's hours, from midnight to midnight UTC.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Year {
    days: Vec<String>,
    hours: Vec<Hour>,
}

impl Year {
    /// Reads a file of `archive/twin/weather/`: a line for each day, its date and then 24 times
    /// `temperature,dew point,wind`, with `-` for a value that is missing.
    ///
    /// # Errors
    ///
    /// The first line that is not one, or the number of lines when it is not 365.
    pub fn parse(text: &str) -> Result<Self, String> {
        let number = |value: &str| match value {
            "-" => Some(None),
            _ => value.parse::<i32>().ok().map(|n| Some(i64::from(n))),
        };
        let (mut days, mut hours) = (Vec::new(), Vec::with_capacity(HOURS));
        for (n, line) in text.lines().enumerate() {
            let mut cells = line.split(' ');
            days.push(cells.next().unwrap_or_default().to_owned());
            for cell in cells {
                let values: Option<Vec<_>> = cell.split(',').map(number).collect();
                let Some(&[temperature, dew_point, wind]) = values.as_deref() else {
                    return Err(format!("line {} has the hour {cell:?}", n + 1));
                };
                hours.push(Hour { temperature, dew_point, wind });
            }
            if hours.len() != 24 * days.len() {
                return Err(format!("line {} does not have 24 hours", n + 1));
            }
        }
        if hours.len() != HOURS {
            return Err(format!("{} days, not 365", days.len()));
        }
        Ok(Self { days, hours })
    }

    /// The 24 hours of the day `date`, written as in the file, by a clock that is `offset` hours ahead of UTC. The few
    /// hours that belong to the year before or after have no readings. `None` when the file does not have the day.
    #[must_use]
    pub fn day(&self, date: &str, offset: i64) -> Option<[Hour; 24]> {
        let first = i64::try_from(24 * self.days.iter().position(|day| day == date)?).ok()? - offset;
        let mut hours = [Hour::default(); 24];
        for (at, hour) in (first..).zip(&mut hours) {
            *hour = usize::try_from(at).ok().and_then(|at| self.hours.get(at)).copied().unwrap_or_default();
        }
        Some(hours)
    }
}
