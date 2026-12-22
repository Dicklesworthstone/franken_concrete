//! Heat of hydration on equivalent age, and the thermal properties of hardening concrete.
//!
//! The model is Schindler and Folliard's, as FHWA/TX-05/0-1700-2 (2002) prints it and ConcreteWorks uses it: the degree
//! of hydration is `alpha_u * exp(-(tau / t_e)^beta)`, where the equivalent age `t_e` runs faster in warm concrete by
//! an Arrhenius factor. Conductivity falls and specific heat changes as the cement hydrates (same report, pp. 80-83).

use fs_math::det::{exp, pow};

/// The gas constant, J/(mol K), as the source report rounds it.
pub const GAS: f64 = 8.314;
/// The temperature at which equivalent age equals clock age: 22.8 C.
pub const REFERENCE_K: f64 = 295.95;
/// 0 C in kelvin.
pub const ZERO_C: f64 = 273.15;

/// The mix, in kg per cubic metre of concrete.
#[derive(Clone, Copy, Debug)]
pub struct Mix {
    /// Cement and supplementary cementitious materials.
    pub cementitious: f64,
    /// Mixing water.
    pub water: f64,
    /// Coarse and fine aggregate.
    pub aggregate: f64,
}

/// One set of hydration and thermal inputs.
#[derive(Clone, Copy, Debug)]
pub struct Inputs {
    /// Apparent activation energy, J/mol.
    pub activation: f64,
    /// Hydration time parameter, h.
    pub tau_h: f64,
    /// Hydration slope parameter.
    pub beta: f64,
    /// Ultimate degree of hydration.
    pub alpha_u: f64,
    /// Total heat of hydration, J per kg of cementitious material.
    pub heat: f64,
    /// Conductivity of the hardened concrete, W/(m K).
    pub conductivity: f64,
    /// Specific heat of the combined aggregate, J/(kg K).
    pub aggregate_cp: f64,
}

impl Inputs {
    /// Hours of equivalent age gained per clock hour at `kelvin`.
    #[must_use]
    pub fn rate(&self, kelvin: f64) -> f64 {
        exp(self.activation / GAS * (1.0 / REFERENCE_K - 1.0 / kelvin))
    }

    /// Degree of hydration at an equivalent age in hours.
    #[must_use]
    pub fn degree(&self, age_h: f64) -> f64 {
        if age_h <= 0.0 { 0.0 } else { self.alpha_u * exp(-pow(self.tau_h / age_h, self.beta)) }
    }

    /// Conductivity at a degree of hydration, W/(m K).
    #[must_use]
    pub fn conductivity_at(&self, alpha: f64) -> f64 {
        self.conductivity * (1.33 - 0.33 * alpha)
    }

    /// Heat capacity of the concrete per volume, J/(m3 K), at a degree of hydration and a temperature.
    #[must_use]
    pub fn capacity(&self, mix: &Mix, alpha: f64, kelvin: f64) -> f64 {
        let hydrated = 8.4 * (kelvin - ZERO_C) + 339.0;
        mix.cementitious * (alpha * hydrated + (1.0 - alpha) * 1140.0)
            + mix.aggregate * self.aggregate_cp
            + mix.water * 4187.0
    }
}

/// Compressive strength from cylinders of the same mix, read at the concrete's equivalent age instead of its clock age.
///
/// Between two tested ages the strength is linear in the logarithm of age. Nothing is fitted, and an age outside the
/// tested range has no value.
#[must_use]
pub fn strength(cylinders: &[(f64, f64)], age_h: f64) -> Option<f64> {
    let pair = cylinders.windows(2).find(|w| (w[0].0..=w[1].0).contains(&age_h))?;
    let ((t0, f0), (t1, f1)) = (pair[0], pair[1]);
    let share = fs_math::det::ln(age_h / t0) / fs_math::det::ln(t1 / t0);
    Some(f0 + share * (f1 - f0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOD1: Inputs = Inputs {
        activation: 35_959.0,
        tau_h: 16.207,
        beta: 0.965,
        alpha_u: 0.748_46,
        heat: 448_776.0,
        conductivity: 3.184_552_4,
        aggregate_cp: 837.36,
    };

    #[test]
    fn known_answers() {
        // Worked from the printed equations in 30-digit decimal arithmetic, outside this program.
        let near = |got: f64, want: f64| assert!((got / want - 1.0).abs() < 1e-12, "{got} is not {want}");
        assert_eq!(LOD1.rate(REFERENCE_K), 1.0);
        near(LOD1.rate(333.15), 5.113_366_506_840_605);
        near(LOD1.degree(24.0), 0.377_429_053_597_181_1);
        near(LOD1.conductivity_at(0.5), 3.710_003_546);
        let mix = Mix { cementitious: 319.0, water: 137.0, aggregate: 1930.0 };
        near(LOD1.capacity(&mix, 0.5, 313.15), 2_479_216.3);
        assert_eq!(LOD1.degree(0.0), 0.0);
    }

    #[test]
    fn strength_reads_the_cylinders_and_nothing_beyond_them() {
        let tests = [(12.0, 292.0), (24.0, 2117.0), (72.0, 4039.0)];
        assert_eq!(strength(&tests, 24.0), Some(2117.0));
        assert_eq!(strength(&tests, 12.0), Some(292.0));
        let mid = strength(&tests, 24.0 * 3.0_f64.sqrt()).unwrap();
        assert!((mid - 3078.0).abs() < 1e-9, "halfway in log age is halfway in strength, not {mid}");
        assert_eq!(strength(&tests, 11.9), None);
        assert_eq!(strength(&tests, 72.1), None);
    }
}
