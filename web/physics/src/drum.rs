//! Concrete tumbling in a mixer drum, and the drive that turns it.
//!
//! The drum is cut square to its axis. `fs-lbm` steps fresh concrete in that
//! cut as a yield-stress liquid with a free surface, in the frame of the drum:
//! shell and blades are walls that stand still there, and gravity goes round.
//! The same cut gives the torque the concrete puts on the shaft, which loads a
//! hydraulic motor through three planetary stages (`fs-machine`).
//!
//! What the cut leaves out is flow along the drum. The page draws the helix by
//! showing each station of the drum the same flow at its own blade's phase.

use fs_exec::CancelGate;
use fs_lbm::core2::frame::RigidFrame2;
use fs_lbm::core2::{Cell, Grid};
use fs_lbm::freesurface::{ContactModel, FreeSurface};
use fs_lbm::rheology::{Rheology, update_tau};
use fs_machine::MachineFrameSpec;
use fs_machine::gears::{PlanetaryGearsetSpec, analyze_planetary_gearset};

const G: f64 = 9.806_65;
const TAU: f64 = core::f64::consts::TAU;
/// Normal-weight concrete, fresh [kg/m^3].
pub const DENSITY: f64 = 2_350.0;
/// Plastic viscosity [Pa s]. Concretes without superplasticizer take 1.51 s on
/// average to sink by their first 100 mm (NISTIR 6094, page 42), and equation 20
/// there, 0.025 times density times that time, makes it this.
pub const VISCOSITY: f64 = 0.025 * DENSITY * 1.51;
/// One step of the flow [s].
pub const DT: f64 = 1.0e-3;
/// The lattice only carries viscosities whose relaxation time stays under this.
const TAU_MOST: f64 = 3.0;

/// A drum seen square to its axis, and what is in it. SI units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    /// Inside radius of the shell.
    pub radius_m: f64,
    /// Height of each blade off the shell, and how far its tip leans into the turn.
    pub blade_m: f64,
    pub lean_rad: f64,
    /// Starts of the helix: blades met by one cut.
    pub blades: usize,
    /// Share of the cut the concrete fills.
    pub fill: f64,
    /// Slump of the load [mm], and its plastic viscosity [Pa s].
    pub slump_mm: f64,
    pub viscosity_pa_s: f64,
    /// Cells across the drum.
    pub cells: usize,
}

impl Default for Cut {
    fn default() -> Self {
        Self {
            radius_m: 1.19,
            blade_m: 0.40,
            lean_rad: 0.30,
            blades: 2,
            fill: 0.44,
            slump_mm: 100.0,
            viscosity_pa_s: VISCOSITY,
            cells: 64,
        }
    }
}

/// Yield stress [Pa] of concrete that slumps this far [mm]: Hu, de Larrard and
/// Gjorv (Materials and Structures 29, 1996), `s = 300 - 270 tau / rho`, as
/// NISTIR 6094 gives it in equation 18, <https://doi.org/10.6028/NIST.IR.6094>.
#[must_use]
pub fn yield_stress_pa(slump_mm: f64) -> f64 {
    (DENSITY / 270.0 * (300.0 - slump_mm)).max(50.0)
}

/// Teeth of the three stages between the motor and the drum: sun, planet, ring,
/// and how many planets share the load.
pub const STAGES: [[usize; 4]; 3] = [[17, 28, 73, 3], [20, 32, 84, 4], [20, 32, 84, 4]];
/// Tooth size of each stage [m].
pub const MODULES: [f64; 3] = [0.0035, 0.0045, 0.006];

/// Turns of the sun for one turn of the carrier in each stage, from the
/// stage's own velocity constraints.
///
/// # Errors
/// FrankenSim's refusal, if the teeth would not assemble.
pub fn gearing() -> Result<[f64; 3], String> {
    let mut out = [1.0; 3];
    for (k, [sun, planet, ring, planets]) in STAGES.into_iter().enumerate() {
        let spec = PlanetaryGearsetSpec {
            id: format!("stage {}", k + 1),
            frame: MachineFrameSpec::default(),
            module_m: MODULES[k],
            pressure_angle_rad: 20.0_f64.to_radians(),
            face_width_m: 0.06,
            sun_teeth: sun,
            planet_teeth: planet,
            ring_teeth: ring,
            num_planets: planets,
            planet_pinhole_errors_m: vec![0.0; planets],
            planet_mesh_stiffness_n_per_m: 1.0e9,
        };
        out[k] = analyze_planetary_gearset(&spec, 100.0, 100.0, 0.0, &mut || false)
            .map_err(|e| e.to_string())?
            .fixed_ring_ratio;
    }
    Ok(out)
}

/// A variable pump and a fixed motor in a closed loop, turning the drum.
#[derive(Debug, Clone, Copy)]
pub struct Drive {
    /// Motor displacement [m^3/rad]: 89 cm^3 a turn.
    displacement: f64,
    /// Oil the loop gives up for each pascal: bulk stiffness and slip [m^3/Pa], [m^3/(s Pa)].
    compliance: f64,
    slip: f64,
    relief_pa: f64,
    efficiency: f64,
    ratio: f64,
    /// Drum, blades and the gears behind them, about the drum's axis [kg m^2].
    inertia: f64,
    pub pressure_pa: f64,
    pub drum_rad_s: f64,
}

impl Drive {
    fn new(ratio: f64, inertia: f64) -> Self {
        Self {
            displacement: 89.0e-6 / TAU,
            compliance: 3.0e-3 / 1.4e9,
            slip: 2.0e-12,
            relief_pa: 42.0e6,
            efficiency: 0.88,
            ratio,
            inertia,
            pressure_pa: 0.0,
            drum_rad_s: 0.0,
        }
    }

    /// Advance with the pump set to turn an unloaded drum at `wanted`, against
    /// `load` [N m] on the drum: `p' = (d (wanted - w) - slip p) / c` and
    /// `J w' = e d p - load`. Implicit, because the oil is far stiffer than a step.
    fn step(&mut self, dt: f64, wanted: f64, load: f64) {
        let d = self.displacement * self.ratio;
        let a = 1.0 + dt * self.slip / self.compliance;
        let b = dt * d / self.compliance;
        let q = dt * self.efficiency * d / self.inertia;
        let free = self.drum_rad_s - dt * load / self.inertia;
        let pressure = (self.pressure_pa + b * (wanted - free)) / (a + b * q);
        self.pressure_pa = pressure.clamp(-self.relief_pa, self.relief_pa);
        self.drum_rad_s = free + q * self.pressure_pa;
    }
}

/// The running drum.
pub struct Drum {
    cut: Cut,
    dx: f64,
    sim: FreeSurface,
    law: Rheology,
    gate: CancelGate,
    pub drive: Drive,
    stages: [f64; 3],
    /// Length of drum that carries a load like this cut's [m], and the share of
    /// gravity that acts across an axis tilted this way.
    length_m: f64,
    across: f64,
    /// Turned so far, positive as the drum turns, and the pump's setting [rad/s].
    pub angle_rad: f64,
    pub wanted_rad_s: f64,
    /// Torque of the concrete on the drum [N m].
    pub torque_nm: f64,
    /// How far the middle of the load hangs out to the rising side [m].
    pub offset_m: f64,
    spin_before: f64,
    /// Steps whose splashes were too thin to carry their momentum exactly.
    pub thin: u32,
    pub time_s: f64,
}

/// True where the shell or a blade fills this point of the drum's own frame.
fn solid(cut: &Cut, x: f64, y: f64, half: f64) -> bool {
    if x.hypot(y) >= cut.radius_m {
        return true;
    }
    (0..cut.blades).any(|k| {
        let foot = TAU * k as f64 / cut.blades as f64;
        let (s, c) = foot.sin_cos();
        // Along the blade from its foot on the shell towards the axis, and across it.
        let (uy, ux) = (foot + cut.lean_rad).sin_cos();
        let (px, py) = (x - cut.radius_m * c, y - cut.radius_m * s);
        let along = -(px * ux + py * uy);
        let across = (px * uy - py * ux).abs();
        along > -0.05 && along < cut.blade_m && across < half
    })
}

impl Drum {
    /// A drum at rest with its load lying level in the bottom.
    ///
    /// # Errors
    /// FrankenSim's own refusal, or a cut that is not a drum.
    pub fn new(cut: Cut, volume_m3: f64, tilt_rad: f64, inertia: f64) -> Result<Self, String> {
        if !(16..=160).contains(&cut.cells) || !(0.05..0.9).contains(&cut.fill) {
            return Err("a cut has 16 to 160 cells and is 5 to 90 percent full".into());
        }
        let n = cut.cells + 4;
        let dx = 2.0 * cut.radius_m / cut.cells as f64;
        let nu = cut.viscosity_pa_s / DENSITY * DT / (dx * dx);
        let yielded = yield_stress_pa(cut.slump_mm) / DENSITY * (DT / dx) * (DT / dx);
        // Below the rate of shear this sets, the load creeps instead of standing still.
        let law = Rheology::HerschelBulkley {
            k: nu,
            n: 1.0,
            yield_stress_over_density: yielded,
            regularization_time: 0.97 * ((TAU_MOST - 0.5) / 3.0 - nu) / yielded,
            minimum_shear_rate: 1.0e-9,
        };
        let mut grid = Grid::uniform(n, n, 0.6);
        grid.periodic_x = false;
        grid.periodic_y = false;
        let place = |i: usize| (i as f64 - 0.5 * (n as f64 - 1.0)) * dx;
        let half = 0.75 * dx;
        let mut inside = Vec::new();
        for y in 0..n {
            for x in 0..n {
                let i = grid.idx(x, y);
                grid.flags[i] = if solid(&cut, place(x), place(y), half) {
                    Cell::Wall
                } else {
                    inside.push(i);
                    Cell::Gas
                };
            }
        }
        // Rows come lowest first.
        let load = (cut.fill * inside.len() as f64).round() as usize;
        for &i in inside.iter().take(load) {
            grid.flags[i] = Cell::Fluid;
        }
        let stages = gearing()?;
        let mut drum = Self {
            dx,
            sim: FreeSurface::new(grid, 0.0, ContactModel::Neutral),
            law,
            gate: CancelGate::new_clock_free(),
            drive: Drive::new(stages.iter().product(), inertia),
            stages,
            length_m: 0.0,
            across: tilt_rad.cos(),
            angle_rad: 0.0,
            wanted_rad_s: 0.0,
            torque_nm: 0.0,
            offset_m: 0.0,
            spin_before: 0.0,
            thin: 0,
            time_s: 0.0,
            cut,
        };
        let wet: f64 = (0..n * n).map(|i| drum.sim.fill(i)).sum();
        drum.length_m = volume_m3 / (wet * dx * dx);
        Ok(drum)
    }

    /// Moment of the load's mass about the axis and the load's own spin, for one
    /// metre of drum, and that mass. In the world, positive the way the drum turns.
    fn moments(&self) -> (f64, f64, f64) {
        let n = self.sim.grid.nx;
        let mid = 0.5 * (n as f64 - 1.0);
        let (s, c) = self.angle_rad.sin_cos();
        let cell = DENSITY * self.dx * self.dx;
        let (mut aside, mut spin, mut mass) = (0.0, 0.0, 0.0);
        for i in 0..n * n {
            let fill = self.sim.fill(i);
            if fill <= 0.0 {
                continue;
            }
            let x = ((i % n) as f64 - mid) * self.dx;
            let y = ((i / n) as f64 - mid) * self.dx;
            let u = self.sim.grid.moments(i).u.map(|v| v * self.dx / DT);
            aside += cell * fill * (x * c - y * s);
            mass += cell * fill;
            spin += cell * fill * (x * u[1] - y * u[0] + self.drive.drum_rad_s * (x * x + y * y));
        }
        (aside, spin, mass)
    }

    /// Advance the concrete and the drive together by one [`DT`].
    ///
    /// # Errors
    /// FrankenSim's own refusal, in words, when a step cannot be taken at all.
    pub fn step(&mut self) -> Result<(), String> {
        let before = self.drive.drum_rad_s;
        self.drive.step(DT, self.wanted_rad_s, self.torque_nm);
        let after = self.drive.drum_rad_s;
        let w = 0.5 * (before + after);
        let turned = self.angle_rad + 0.5 * w * DT;
        let g = G * self.across * DT * DT / self.dx;
        let mid = 0.5 * (self.sim.grid.nx as f64 - 1.0);
        RigidFrame2 {
            origin: [mid, mid],
            angular_velocity: w * DT,
            angular_acceleration: (after - before) * DT,
            ..RigidFrame2::default()
        }
        // Down, as the turning drum sees it.
        .prepare_step(&mut self.sim.grid, [-g * turned.sin(), -g * turned.cos()])
        .map_err(|e| e.to_string())?;
        update_tau(&mut self.sim.grid, self.law);
        if self.sim.step_with_momentum(&self.gate).is_err() {
            self.thin += 1;
            self.sim.step();
        }
        self.angle_rad += w * DT;
        self.time_s += DT;
        let (aside, spin, mass) = self.moments();
        self.offset_m = aside / mass;
        // What the shaft must give: hold the load up its side, and spin it up.
        let load = (aside * G * self.across + (spin - self.spin_before) / DT) * self.length_m;
        self.spin_before = spin;
        // The oil and the frame smooth out what single cells do.
        self.torque_nm += (load - self.torque_nm) * (DT / 0.05);
        Ok(())
    }

    /// Fill of every cell in the drum's frame. The shell and the blades read -1.
    pub fn read(&self, out: &mut Vec<f32>) {
        out.clear();
        out.extend((0..self.sim.grid.flags.len()).map(|i| {
            if self.sim.grid.flags[i] == Cell::Wall {
                -1.0
            } else {
                self.sim.fill(i) as f32
            }
        }));
    }

    /// Speed of the concrete in every cell against the drum [m/s].
    pub fn speeds(&self, out: &mut Vec<f32>) {
        out.clear();
        out.extend((0..self.sim.grid.flags.len()).map(|i| {
            if self.sim.fill(i) <= 0.0 {
                return 0.0;
            }
            let u = self.sim.grid.moments(i).u;
            (u[0].hypot(u[1]) * self.dx / DT) as f32
        }));
    }

    /// Cells along a side of the grid, and the side of a cell [m].
    #[must_use]
    pub fn side(&self) -> (usize, f64) {
        (self.sim.grid.nx, self.dx)
    }
    #[must_use]
    pub fn cut(&self) -> &Cut {
        &self.cut
    }
    #[must_use]
    pub fn stages(&self) -> [f64; 3] {
        self.stages
    }
    /// Concrete in the cut, in cells.
    #[must_use]
    pub fn mass(&self) -> f64 {
        self.sim.ledger_mass()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RPM: f64 = TAU / 60.0;

    fn run(slump: f64, rpm: f64, seconds: f64) -> Drum {
        let cut = Cut {
            slump_mm: slump,
            ..Cut::default()
        };
        let mut d = Drum::new(cut, 7.6, 0.21, 5_200.0).unwrap();
        let whole = d.mass();
        d.wanted_rad_s = rpm * RPM;
        let clock = std::time::Instant::now();
        let steps = (seconds / DT) as usize;
        let mut mean = [0.0; 2];
        for k in 0..steps {
            d.step().unwrap();
            if k >= steps / 2 {
                mean[0] += d.torque_nm / (steps - steps / 2) as f64;
                mean[1] += d.drive.pressure_pa / (steps - steps / 2) as f64;
            }
        }
        println!(
            "slump {slump} mm at {rpm} rpm: {:.1} rpm, {:.1} kN m, {:.1} MPa, {} thin of {steps}, mass {:+.1e}, {:.2} s for {seconds} s",
            d.drive.drum_rad_s / RPM,
            mean[0] / 1e3,
            mean[1] / 1e6,
            d.thin,
            d.mass() / whole - 1.0,
            clock.elapsed().as_secs_f64()
        );
        assert!((d.mass() / whole - 1.0).abs() < 1e-6);
        d.torque_nm = mean[0];
        d
    }

    fn picture(d: &Drum) {
        let mut f = Vec::new();
        d.read(&mut f);
        let n = d.side().0;
        let (s, c) = d.angle_rad.sin_cos();
        let mid = 0.5 * (n as f64 - 1.0);
        for row in (0..n).step_by(2).rev() {
            let line: String = (0..n)
                .map(|col| {
                    let (x, y) = (col as f64 - mid, row as f64 - mid);
                    let (a, b) = (x * c + y * s + mid, -x * s + y * c + mid);
                    let most = n as f64 - 1.0;
                    if a < 0.0 || b < 0.0 || a > most || b > most {
                        return ' ';
                    }
                    match f[b.round() as usize * n + a.round() as usize] {
                        v if v < 0.0 => '#',
                        v if v > 0.5 => 'o',
                        _ => ' ',
                    }
                })
                .collect();
            println!("{line}");
        }
    }

    /// The stages assemble, and multiply out to a mixer gearbox's reduction.
    #[test]
    fn the_teeth_make_a_mixer_gearbox() {
        let r = gearing().unwrap();
        println!("{r:?} = {:.2}", r.iter().product::<f64>());
        assert!((r[0] - (1.0 + 73.0 / 17.0)).abs() < 1e-12);
        assert!((130.0..150.0).contains(&r.iter().product::<f64>()));
    }

    /// The blades carry the load up the rising side, a stiffer load asks more
    /// of the motor, and nothing is lost from the cut.
    #[test]
    fn a_stiff_load_turns_harder() {
        let wet = run(180.0, 12.0, 12.0);
        picture(&wet);
        let stiff = run(60.0, 12.0, 12.0);
        picture(&stiff);
        assert!(wet.torque_nm > 5e3 && wet.torque_nm < 62e3);
        assert!(stiff.torque_nm > wet.torque_nm);
    }
}
