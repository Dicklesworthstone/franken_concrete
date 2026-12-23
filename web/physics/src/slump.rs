//! The slump test: a cone of fresh concrete with its mould gone.
//!
//! `fs-lbm` steps the whole cone in three dimensions as a yield-stress liquid
//! with a free surface on a plate it sticks to. The cone comes to rest by
//! itself, when no part of it is stressed past its yield stress, and how far it
//! has sunk is held against the published relation that the drum uses.
//!
//! Ours: the cone's outline on the lattice, and the rule for being at rest.
//!
//! What this leaves out: the mould is gone at once, where ASTM C143 lifts it in
//! 3 to 7 s, and the concrete has no stones, so it cannot shear off sideways.
//! Below its yield stress it creeps, very slowly, instead of standing rigid.
//!
//! It is too slow to follow the clock in a browser. `src/physics-build.ts` runs
//! it beforehand and the page plays the record.

use crate::drum::{DENSITY, yield_stress_pa};
use fs_exec::CancelGate;
use fs_lbm::d3q19::freesurface3::rheology::FreeSurfaceRheology3;
use fs_lbm::d3q19::freesurface3::{ContactModel3, FreeSurface3};
use fs_lbm::rheology::Rheology;

const G: f64 = 9.806_65;
/// The mould of ASTM C143: height, radius at the foot and at the top [m].
pub const HEIGHT: f64 = 0.3;
pub const FOOT: f64 = 0.1;
pub const TOP: f64 = 0.05;
/// Half the width of the plate [m]. A cone that sinks by 250 mm spreads to about 0.28.
const PLATE: f64 = 0.33;
/// The lattice takes no relaxation time above this: `fs_lbm::rheology::TAU_CAP`.
const TAU_MOST: f64 = 3.0;
/// The cone is at rest once fewer than this share of its cells still yield.
const STILL: f64 = 0.02;
/// Steps between looks at whether it is.
const LOOK: usize = 50;

pub struct Cone {
    sim: FreeSurfaceRheology3,
    gate: CancelGate,
    /// Cells along x and y, and up.
    wide: usize,
    high: usize,
    /// Side of a cell [m] and length of a step [s].
    pub cell: f64,
    pub dt: f64,
    pub time: f64,
    /// Height of the middle when the mould went [m].
    began: f64,
    /// Share of the cells that yielded at the last look.
    pub yielding: f64,
    pub still: bool,
    steps: usize,
}

/// The cone on the lattice, drawn `more` cells larger all round.
fn lattice(wide: usize, high: usize, up: usize, more: f64, tau: f64, gravity: f64) -> Result<FreeSurface3, String> {
    let mid = 0.5 * wide as f64;
    let size = up as f64 / HEIGHT;
    FreeSurface3::new(wide, wide, high, tau, [0.0, 0.0, -gravity], 0.0, ContactModel3::Neutral, |x, y, z| {
        let z = z as f64 + 0.5;
        let radius = size * (FOOT - (FOOT - TOP) * z / up as f64) + more;
        z < up as f64 + more && (x as f64 + 0.5 - mid).hypot(y as f64 + 0.5 - mid) < radius
    })
    .map_err(|e| e.to_string())
}

impl Cone {
    /// A full cone of concrete of this slump [mm] and plastic viscosity [Pa s],
    /// `up` cells high.
    ///
    /// # Errors
    /// A slump, a viscosity or a lattice out of range, or FrankenSim's refusal.
    pub fn new(slump_mm: f64, viscosity: f64, up: usize) -> Result<Self, String> {
        if !((20.0..=270.0).contains(&slump_mm) && (5.0..=500.0).contains(&viscosity) && (8..=32).contains(&up)) {
            return Err("Slump, viscosity or cells are out of range".into());
        }
        let wide = ((2.0 * PLATE / HEIGHT * up as f64) as usize).div_ceil(4) * 4;
        let high = (up + 3).div_ceil(4) * 4;
        let volume = core::f64::consts::PI / 3.0 * HEIGHT * (FOOT * FOOT + FOOT * TOP + TOP * TOP);
        // The surface's own cells start half full, so the outline is drawn larger
        // until the lattice holds the cone's volume.
        let wanted = volume * (up as f64 / HEIGHT).powi(3);
        let mut best = (f64::INFINITY, 0.0, 0.0);
        for k in 0..=24 {
            let more = 0.05 * f64::from(k);
            let held = lattice(wide, high, up, more, 1.0, 0.0)?.ledger_mass();
            if (held / wanted - 1.0).abs() < best.0 {
                best = ((held / wanted - 1.0).abs(), more, held);
            }
        }
        let (_, more, held) = best;
        // What is left of the difference goes into the size of a cell.
        let cell = (volume / held).cbrt();

        // Creep below the yield stress goes with dt / cell^2: this keeps it under
        // a tenth of a radian a second at the yield stress itself.
        let stress = yield_stress_pa(slump_mm) / DENSITY;
        let dt = (TAU_MOST - 0.5) / 3.0 * cell * cell * 0.1 / stress;
        let unit = dt / (cell * cell);
        let law = Rheology::HerschelBulkley {
            k: viscosity / DENSITY * unit,
            n: 1.0,
            yield_stress_over_density: stress * (dt / cell) * (dt / cell),
            // Stiffer at rest than the lattice's stiffest cell, which then marks what does not yield.
            regularization_time: 20.0 * (TAU_MOST - 0.5) / 3.0 / (stress * (dt / cell) * (dt / cell)),
            minimum_shear_rate: 1.0e-12,
        };
        let gate = CancelGate::new_clock_free();
        let mut flow = lattice(wide, high, up, more, 1.0, G * dt * dt / cell)?;
        // The product that puts a bounce-back wall halfway between cells at any viscosity.
        flow.set_trt_magic(3.0 / 16.0).map_err(|e| e.to_string())?;
        let sim = FreeSurfaceRheology3::uniform(flow, law, &gate).map_err(|e| e.to_string())?;
        let mut cone = Self {
            sim,
            gate,
            wide,
            high,
            cell,
            dt,
            time: 0.0,
            began: 0.0,
            yielding: 1.0,
            still: false,
            steps: 0,
        };
        cone.began = cone.middle();
        Ok(cone)
    }

    /// One step, or nothing once the cone is at rest.
    ///
    /// # Errors
    /// FrankenSim's refusal, in words.
    pub fn step(&mut self) -> Result<(), String> {
        if self.still {
            return Ok(());
        }
        self.sim.step_with_gate(&self.gate).map_err(|e| e.to_string())?;
        self.time += self.dt;
        self.steps += 1;
        if self.steps % LOOK == 0 {
            let (mut wet, mut yields) = (0_u32, 0_u32);
            for z in 0..self.high {
                for y in 0..self.wide {
                    for x in 0..self.wide {
                        if let Some(tau) = self.sim.relaxation_at([x, y, z]) {
                            wet += 1;
                            yields += u32::from(tau < TAU_MOST);
                        }
                    }
                }
            }
            self.yielding = f64::from(yields) / f64::from(wet.max(1));
            // At the very start it has not had the time to be stressed.
            self.still = self.yielding < STILL && self.time > 0.1;
        }
        Ok(())
    }

    /// Height of the concrete over every cell of the plate [m], row by row.
    pub fn heights(&self, out: &mut Vec<f32>) {
        out.clear();
        for y in 0..self.wide {
            for x in 0..self.wide {
                out.push(self.height(x, y) as f32);
            }
        }
    }

    fn height(&self, x: usize, y: usize) -> f64 {
        let full: f64 = (0..self.high)
            .filter_map(|z| self.sim.lattice().sample_at(x, y, z))
            .map(|s| s.fill_fraction)
            .sum();
        full * self.cell
    }

    /// Height of the middle of the cone [m].
    fn middle(&self) -> f64 {
        let m = self.wide / 2;
        0.25 * (self.height(m, m) + self.height(m - 1, m) + self.height(m, m - 1) + self.height(m - 1, m - 1))
    }

    /// How far the middle has sunk [m].
    #[must_use]
    pub fn sunk(&self) -> f64 {
        self.began - self.middle()
    }

    /// Cells along a side of the plate.
    #[must_use]
    pub fn side(&self) -> usize {
        self.wide
    }

    /// Concrete on the plate [m^3].
    #[must_use]
    pub fn volume(&self) -> f64 {
        self.sim.lattice().ledger_mass() * self.cell.powi(3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drum::VISCOSITY;

    /// The heap left when the cone stands still, against the relation of
    /// `yield_stress_pa`. Real concretes scatter about it by 195 Pa on average,
    /// which is 22 mm of slump: Ferraris and de Larrard, NISTIR 6094 (1998), page 44,
    /// <https://doi.org/10.6028/NIST.IR.6094>. Run it by its name with `--ignored`.
    #[test]
    #[ignore = "takes minutes"]
    fn the_cone_sinks_as_its_yield_stress_says() {
        let slump = 150.0;
        let start = std::time::Instant::now();
        let mut c = Cone::new(slump, VISCOSITY, 8).unwrap();
        let mut first = 0.0;
        let before = c.volume();
        while !c.still && c.time < 4.0 {
            c.step().unwrap();
            if first == 0.0 && c.steps % LOOK == 0 && c.sunk() > 0.1 {
                first = c.time;
            }
            if c.steps % 1000 == 0 {
                println!("{:.3} s: sunk {:.0} mm, {:.0} s gone", c.time, 1e3 * c.sunk(), start.elapsed().as_secs_f64());
            }
        }
        println!(
            "yield {:.0} Pa: sinks {:.0} mm in {:.2} s, the first 100 in {first:.2} s ({:.1} % still yields), the relation says {slump}; {:.0} steps a second, dt {:.1e} s, volume {:+.1e}",
            yield_stress_pa(slump),
            1e3 * c.sunk(),
            c.time,
            1e2 * c.yielding,
            c.steps as f64 / start.elapsed().as_secs_f64(),
            c.dt,
            c.volume() / before - 1.0,
        );
        assert!(c.still);
        assert!((c.volume() / before - 1.0).abs() < 1e-6);
        assert!((1e3 * c.sunk() - slump).abs() < 30.0);
    }

    #[test]
    fn it_refuses_what_is_no_concrete() {
        assert!(Cone::new(f64::NAN, 60.0, 12).is_err());
        assert!(Cone::new(100.0, 60.0, 200).is_err());
    }
}
