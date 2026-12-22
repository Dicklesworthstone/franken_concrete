//! Heat contents of the gases, oxides and clinker minerals in a kiln, as tables of J/mol above 25 C.
//!
//! Gases and oxides follow the Shomate equations of the NIST Chemistry WebBook. The clinker minerals and calcite follow
//! the heat capacities that Hanein, Glasser and Bannerman (2020) collected. `planning/research/R10_kiln_equations.md`
//! has every coefficient's source, and the printed values that must not be used.

use fs_math::det::sqrt;

/// 25 C in kelvin.
pub const T0: f64 = 298.15;
const LOW: f64 = 250.0;
const POINTS: usize = 2951; // to 3,200 K

/// A line through the points `(xs[i], ys[i])`, level beyond both ends.
#[must_use]
pub fn between(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    let i = xs.partition_point(|&q| q <= x);
    if i == 0 {
        return ys[0];
    }
    if i == xs.len() {
        return ys[i - 1];
    }
    ys[i - 1] + (ys[i] - ys[i - 1]) / (xs[i] - xs[i - 1]) * (x - xs[i - 1])
}

/// A quantity tabulated at every kelvin from 250 to 3,200 K, linear in between and level beyond both ends.
#[derive(Clone, Debug)]
pub struct Table(Vec<f64>);

/// A heat capacity in J/(mol K), as a function of kelvin.
type Capacity = Box<dyn Fn(f64) -> f64>;

impl Table {
    /// The integral of `f` over temperature, zero at 250 K.
    #[must_use]
    pub fn integral(f: impl Fn(f64) -> f64) -> Self {
        let values: Vec<f64> = (0..POINTS).map(|i| f(LOW + i as f64)).collect();
        let mut sum = 0.0;
        let mut table = vec![0.0];
        for pair in values.windows(2) {
            sum += 0.5 * (pair[0] + pair[1]);
            table.push(sum);
        }
        Self(table)
    }

    /// Heat content above 25 C from heat capacities that each hold up to a temperature.
    fn content(pieces: &[(f64, Capacity)]) -> Self {
        let last = pieces.len() - 1;
        let capacity = |t: f64| pieces[pieces.partition_point(|(top, _)| *top <= t).min(last)].1(t);
        let raw = Self::integral(capacity);
        let zero = raw.at(T0);
        raw.map(|_, h| h - zero)
    }

    /// The value at a temperature in kelvin.
    #[must_use]
    pub fn at(&self, kelvin: f64) -> f64 {
        if kelvin.is_nan() {
            return f64::NAN;
        }
        let x = (kelvin - LOW).clamp(0.0, (POINTS - 1) as f64);
        let i = (x as usize).min(POINTS - 2);
        self.0[i] + (self.0[i + 1] - self.0[i]) * (x - i as f64)
    }

    /// A table whose entries are `f(kelvin, this entry)`.
    #[must_use]
    pub fn map(&self, f: impl Fn(f64, f64) -> f64) -> Self {
        Self(self.0.iter().enumerate().map(|(i, &h)| f(LOW + i as f64, h)).collect())
    }

    /// The sum of tables, each with its factor.
    #[must_use]
    pub fn sum(parts: &[(f64, &Self)]) -> Self {
        Self((0..POINTS).map(|i| parts.iter().map(|(share, t)| share * t.0[i]).sum()).collect())
    }
}

fn shomate(a: f64, b: f64, c: f64, d: f64, e: f64) -> Capacity {
    Box::new(move |t| {
        let k = t / 1e3;
        a + b * k + c * k * k + d * k * k * k + e / (k * k)
    })
}

/// The gases of a kiln.
#[derive(Clone, Debug)]
pub struct Gases {
    /// Carbon dioxide.
    pub co2: Table,
    /// Steam.
    pub h2o: Table,
    /// Nitrogen, with the air's argon counted as nitrogen.
    pub n2: Table,
    /// Oxygen.
    pub o2: Table,
}

const ALL: f64 = 9999.0; // K, above any temperature here

impl Gases {
    /// The NIST tables.
    #[must_use]
    pub fn nist() -> Self {
        Self {
            co2: Table::content(&[
                (1200.0, shomate(24.997_35, 55.186_96, -33.691_37, 7.948_387, -0.136_638)),
                (ALL, shomate(58.166_39, 2.720_074, -0.492_289, 0.038_844, -6.447_293)),
            ]),
            h2o: Table::content(&[
                (1700.0, shomate(30.092_00, 6.832_514, 6.793_435, -2.534_480, 0.082_139)),
                (ALL, shomate(41.964_26, 8.622_053, -1.499_780, 0.098_119, -11.157_64)),
            ]),
            n2: Table::content(&[
                (500.0, shomate(28.986_41, 1.853_978, -9.647_459, 16.635_37, 0.000_117)),
                (2000.0, shomate(19.505_83, 19.887_05, -8.598_535, 1.369_784, 0.527_601)),
                (ALL, shomate(35.518_72, 1.128_728, -0.196_103, 0.014_662, -4.553_760)),
            ]),
            o2: Table::content(&[
                (700.0, shomate(31.322_34, -20.235_31, 57.866_44, -36.506_24, -0.007_374)),
                (2000.0, shomate(30.032_35, 8.772_972, -3.988_133, 0.788_313, -0.741_599)),
                (ALL, shomate(20.911_11, 10.720_71, -2.020_498, 0.146_449, 9.245_722)),
            ]),
        }
    }
}

/// The solids of a kiln, without the heat of the reactions that made them.
#[derive(Clone, Debug)]
pub struct Solids {
    /// Calcite.
    pub caco3: Table,
    /// Lime.
    pub cao: Table,
    /// Quartz.
    pub sio2: Table,
    /// Corundum.
    pub al2o3: Table,
    /// Haematite, at one heat capacity: NIST has no equation for it.
    pub fe2o3: Table,
    /// Periclase.
    pub mgo: Table,
    /// Belite.
    pub c2s: Table,
    /// Alite.
    pub c3s: Table,
    /// Tricalcium aluminate.
    pub c3a: Table,
    /// Ferrite.
    pub c4af: Table,
}

impl Solids {
    /// The tables of the sources named at the top of this file.
    #[must_use]
    pub fn sourced() -> Self {
        let whole = |f: Capacity| Table::content(&[(ALL, f)]);
        Self {
            caco3: Table::content(&[
                (600.0, Box::new(|t| 23.12 + 0.2634 * t - 19.86e-5 * t * t)),
                (ALL, Box::new(|_| 109.66)),
            ]),
            cao: whole(shomate(49.954_03, 4.887_916, -0.352_056, 0.046_187, -0.825_097)),
            sio2: Table::content(&[
                (847.0, shomate(-6.076_591, 251.675_5, -324.796_4, 168.560_4, 0.002_548)),
                (ALL, shomate(58.753_40, 10.279_25, -0.131_384, 0.025_210, 0.025_601)),
            ]),
            al2o3: whole(shomate(102.429_0, 38.749_80, -15.910_90, 2.628_181, -3.007_551)),
            fe2o3: whole(Box::new(|_| 103.9)),
            mgo: whole(shomate(47.259_95, 5.681_621, -0.872_665, 0.104_300, -1.053_955)),
            c2s: Table::content(&[
                (970.0, Box::new(|t| 249.689 - 2094.286 / sqrt(t))),
                (1700.0, Box::new(|t| 161.6203 + 1.8897e-5 * t * t)),
                (ALL, Box::new(|_| 199.6)),
            ]),
            c3s: whole(Box::new(|t| 333.9197 - 2.325_287e-3 * t - 2766.085 / sqrt(t) - 65_259.72 / (t * t))),
            c3a: whole(Box::new(|t| 260.579_52 + 4.790_68e-3 * t - 50.249_84e5 / (t * t))),
            c4af: whole(Box::new(|t| 374.426_16 + 18.2004e-3 * t)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gases_match_the_janaf_tables_at_1000_k() {
        let g = Gases::nist();
        for (table, kj) in [(&g.co2, 33.397), (&g.h2o, 26.000), (&g.n2, 21.463), (&g.o2, 22.703)] {
            assert!((table.at(1000.0) / 1e3 - kj).abs() < 0.02, "{} is not {kj}", table.at(1000.0) / 1e3);
            assert!(table.at(T0).abs() < 1e-9);
        }
    }

    #[test]
    fn a_table_is_a_line_between_kelvins_and_level_beyond_its_ends() {
        let line = Table::integral(|_| 2.0);
        assert!((line.at(300.25) - 100.5).abs() < 1e-9);
        assert_eq!(line.at(-5.0), 0.0);
        assert_eq!(line.at(9e9), line.at(3200.0));
        assert!(line.at(f64::NAN).is_nan());
        assert_eq!(between(&[0.0, 1.0, 3.0], &[0.0, 10.0, 30.0], 2.0), 20.0);
        assert_eq!(between(&[0.0, 1.0], &[4.0, 5.0], -1.0), 4.0);
        assert_eq!(between(&[0.0, 1.0], &[4.0, 5.0], 1.0), 5.0);
    }
}
