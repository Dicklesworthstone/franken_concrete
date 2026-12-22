//! What the weather station saw, turned into what a formed vertical face feels.

use fs_math::det::{cos, pow, sin};
use std::f64::consts::PI;

/// Stefan-Boltzmann constant, W/(m2 K4).
pub const SIGMA: f64 = 5.670_374e-8;

/// A moment of local clock time: the day of the year and the hour of the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// 1 for 1 January.
    pub day: u32,
    /// Hours since midnight.
    pub hour: f64,
}

impl Moment {
    /// Reads `YYYY-MM-DDTHH:MM`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (date, time) = text.split_once('T')?;
        let mut date = date.split('-').map(str::parse::<u32>);
        let (year, month, day) = (date.next()?.ok()?, date.next()?.ok()?, date.next()?.ok()?);
        let (h, m) = time.split_once(':')?;
        let (h, m) = (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?);
        let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let lengths = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        let length = *lengths.get(month.checked_sub(1)? as usize)?;
        if date.next().is_some() || day == 0 || day > length || h > 23 || m > 59 {
            return None;
        }
        let before: u32 = lengths[..month as usize - 1].iter().sum();
        Some(Self { day: before + day, hour: f64::from(h) + f64::from(m) / 60.0 })
    }

    /// This moment `hours` later, within one year.
    #[must_use]
    pub fn after(self, hours: f64) -> Self {
        let total = self.hour + hours;
        let days = (total / 24.0).floor();
        Self { day: self.day + days as u32, hour: total - 24.0 * days }
    }
}

/// Mean over compass directions of the sunlight on a vertical face, W/m2, from that on level ground.
///
/// The beam and diffuse shares are Erbs, Klein and Duffie's (1982). Ground reflectance is 0.2 and solar noon is taken
/// at 12:30 by the clock, which is right for central Texas in winter to within a quarter of an hour.
#[must_use]
pub fn vertical(level: f64, latitude: f64, at: Moment) -> f64 {
    if level <= 0.0 {
        return 0.0;
    }
    let day = f64::from(at.day);
    let declination = 23.45_f64.to_radians() * sin(2.0 * PI * (284.0 + day) / 365.0);
    let hour = 15.0_f64.to_radians() * (at.hour - 12.5);
    let up = sin(latitude) * sin(declination) + cos(latitude) * cos(declination) * cos(hour);
    if up < 0.09 {
        // Within about five degrees of the horizon the beam's share is not known well: count it all as diffuse.
        return level * 0.6;
    }
    let above = 1367.0 * (1.0 + 0.033 * cos(2.0 * PI * day / 365.0)) * up;
    let kt = (level / above).min(1.0);
    let share = if kt <= 0.22 {
        1.0 - 0.09 * kt
    } else if kt <= 0.80 {
        0.9511 + kt * (-0.1604 + kt * (4.388 + kt * (-16.638 + kt * 12.336)))
    } else {
        0.165
    };
    let (beam, diffuse) = (level * (1.0 - share), level * share);
    beam * (1.0 - up * up).sqrt() / up / PI + 0.5 * diffuse + 0.1 * level
}

/// Convection from a vertical face to air moving at `wind` m/s, W/(m2 K) (FHWA/TX-05/0-1700-2, p. 88).
#[must_use]
pub fn convection(wind: f64) -> f64 {
    if wind <= 5.0 { (20.0 + 14.0 * wind) / 3.6 } else { 25.6 * pow(wind, 0.78) / 3.6 }
}

/// The air around the section over one time step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    /// Temperature, K.
    pub kelvin: f64,
    /// Wind speed, m/s.
    pub wind: f64,
    /// Sunlight on an average vertical face, W/m2.
    pub sun: f64,
}

/// Evenly spaced observations, in hours after placement.
#[derive(Clone, Debug)]
pub struct Weather {
    /// Time of the first observation (negative when it precedes placement).
    pub start_h: f64,
    /// Spacing of the observations, h.
    pub step_h: f64,
    /// Air temperature, K.
    pub kelvin: Vec<f64>,
    /// Wind speed, m/s.
    pub wind: Vec<f64>,
    /// Sunlight on an average vertical face over each interval, W/m2: one fewer than the observations.
    pub sun: Vec<f64>,
}

impl Weather {
    /// The last hour after placement that the observations cover.
    #[must_use]
    pub fn end_h(&self) -> f64 {
        self.start_h + self.step_h * (self.kelvin.len() - 1) as f64
    }

    /// The air at `t` hours after placement, linear between observations.
    #[must_use]
    pub fn at(&self, t: f64) -> Air {
        let read = |series: &[f64], offset: f64| {
            let x = ((t - self.start_h) / self.step_h - offset).clamp(0.0, (series.len() - 1) as f64);
            let i = (x as usize).min(series.len() - 2);
            series[i] + (x - i as f64) * (series[i + 1] - series[i])
        };
        Air { kelvin: read(&self.kelvin, 0.0), wind: read(&self.wind, 0.0), sun: read(&self.sun, 0.5) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_times_are_read_and_moved_across_midnight_and_leap_days() {
        assert_eq!(Moment::parse("2010-12-20T12:30"), Some(Moment { day: 354, hour: 12.5 }));
        assert_eq!(Moment::parse("2012-03-01T00:00"), Some(Moment { day: 61, hour: 0.0 }));
        assert_eq!(Moment { day: 354, hour: 12.5 }.after(24.0 + 12.0), Moment { day: 356, hour: 0.5 });
        assert_eq!(Moment { day: 354, hour: 12.5 }.after(-12.5), Moment { day: 354, hour: 0.0 });
        for bad in ["2010-02-29T00:00", "2010-13-01T00:00", "2010-00-01T00:00", "2010-12-20 12:30", "2010-12-20T24:00"]
        {
            assert_eq!(Moment::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_vertical_face_sees_the_low_winter_sun() {
        let lat = 30.22_f64.to_radians();
        let noon = Moment { day: 355, hour: 12.5 };
        // Winter solstice noon in Austin: the sun stands 90 - 30.22 - 23.45 = 36.3 degrees up.
        // Above the air 836 W/m2 falls on level ground, so 500 is a clearness of 0.598 and 44.4% of it is diffuse:
        // 278 * cot(36.3 deg) / pi + 222 / 2 + 50 = 281.3 (reference/section2d.py gives 281.331956).
        let got = vertical(500.0, lat, noon);
        assert!((got - 281.331_956).abs() < 1e-5, "{got}");
        assert_eq!(vertical(0.0, lat, noon), 0.0);
        assert_eq!(vertical(100.0, lat, Moment { day: 355, hour: 3.0 }), 60.0);
        // An overcast sky is all diffuse: half the sky plus a fifth of the ground's half.
        let grey = vertical(20.0, lat, noon);
        assert!((grey - 12.0).abs() < 0.1, "{grey}");
    }

    #[test]
    fn convection_is_the_reports() {
        assert_eq!(convection(0.0), 20.0 / 3.6);
        assert_eq!(convection(5.0), 25.0);
        assert!((convection(10.0) - 42.85).abs() < 0.01);
    }

    #[test]
    fn observations_are_joined_by_straight_lines_and_sunlight_is_centred_on_its_interval() {
        let w = Weather {
            start_h: -0.25,
            step_h: 0.25,
            kelvin: vec![280.0, 284.0, 282.0],
            wind: vec![1.0, 3.0, 2.0],
            sun: vec![0.0, 40.0],
        };
        assert_eq!(w.end_h(), 0.25);
        assert_eq!(w.at(-0.125), Air { kelvin: 282.0, wind: 2.0, sun: 0.0 });
        assert_eq!(w.at(0.0), Air { kelvin: 284.0, wind: 3.0, sun: 20.0 });
        assert_eq!(w.at(9.0), Air { kelvin: 282.0, wind: 2.0, sun: 40.0 });
    }
}
