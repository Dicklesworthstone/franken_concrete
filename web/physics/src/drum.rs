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
//!
//! Four rules at the free surface are ours, because `fs-lbm` refuses a step when
//! a wet cell moves faster than 0.173 cells in it, or fills up with no surface
//! beside it to take the rest. A splash too small to fill a cell has no neighbour
//! to flow into, so it would hang in the air and only gain speed: `drop_crumbs`
//! lets it fall as a point. A nearly full surface cell with no air beside it turns
//! to concrete at once (`close_bubbles`), and what it lacks comes from the concrete
//! around it. No surface cell may move faster than [`FASTEST`].
//! And if a step is refused all the same, thin tails are drawn in, the fast surface
//! cells are slowed, cells strained too far are eased, and it is taken again. The mass
//! is kept throughout; `closed`, `limited` and `calmed` count how often the last three
//! rules had to act.
//!
//! Seen from the front of the truck the drum mixes anticlockwise, so the rising
//! side, where the load hangs, is the driver's left: `+x` in `src/models`.

use fs_exec::CancelGate;
use fs_lbm::core2::frame::RigidFrame2;
use fs_lbm::core2::{Cell, CollisionModel2, Grid};
use fs_lbm::equilibrium;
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
/// Seconds in one step of the flow with 64 cells across the drum. Fewer cells are wider
/// and take longer steps, so that concrete crosses the same share of a cell in each.
const STEP_AT_64: f64 = 1.0e-3;
/// The lattice only carries viscosities whose relaxation time stays under this.
const TAU_MOST: f64 = 3.0;
/// Most cells a surface cell crosses in a step. In a mixer's drum this is 5.1 m/s, which
/// concrete reaches after a fall of 1.3 m.
const FASTEST: f64 = 0.14;
/// The nine ways out of a cell, in the order of `fs-lbm`'s populations.
const WAYS: [[i32; 2]; 9] = [
    [0, 0],
    [1, 0],
    [0, 1],
    [-1, 0],
    [0, -1],
    [1, 1],
    [-1, 1],
    [-1, -1],
    [1, -1],
];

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
            radius_m: 1.17,
            blade_m: 0.40,
            lean_rad: 0.30,
            blades: 2,
            fill: 0.67,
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
/// Tooth size and width of each stage [m].
pub const MODULES: [f64; 3] = [0.0035, 0.0045, 0.006];
pub const FACES: [f64; 3] = [0.03, 0.045, 0.07];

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
            face_width_m: FACES[k],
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

/// A variable pump and a fixed motor in a closed loop, turning the drum. The motor's
/// size and its relief valves are those Danfoss gives for mixers of 8 to 12 m^3,
/// <https://assets.danfoss.com/documents/latest/89616/AB152886483128en-000301.pdf>.
/// The give of the oil, the slip and the efficiency are assumptions.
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
    /// Seconds in one step of the flow.
    dt: f64,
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
    /// Lone splashes: their cell, and how far they have fallen since they came to it.
    falling: Vec<(usize, [f64; 2])>,
    /// Nearly full surface cells turned to concrete, surface cells held to [`FASTEST`],
    /// and steps taken again.
    pub closed: u64,
    pub limited: u64,
    pub calmed: u32,
    pub time_s: f64,
}

/// Populations of a cell that moves at `u` without stress, under the force it carries.
fn plain(grid: &Grid, i: usize, rho: f64, u: [f64; 2]) -> [f64; 9] {
    let force = [0, 1].map(|k| grid.g[k] * rho + grid.fext[i][k]);
    let weight = equilibrium(1.0, 0.0, 0.0);
    let mut f = equilibrium(rho, u[0], u[1]);
    for q in 0..9 {
        let e = WAYS[q].map(f64::from);
        let eu = e[0] * u[0] + e[1] * u[1];
        let push: f64 = (0..2).map(|k| (3.0 * (e[k] - u[k]) + 9.0 * eu * e[k]) * force[k]).sum();
        f[q] -= 0.5 * weight[q] * push;
    }
    f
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
        if !(16..=72).contains(&cut.cells) || !(0.05..0.9).contains(&cut.fill) {
            return Err("a cut has 16 to 72 cells and is 5 to 90 percent full".into());
        }
        let n = cut.cells + 4;
        let dx = 2.0 * cut.radius_m / cut.cells as f64;
        let dt = STEP_AT_64 * 64.0 / cut.cells as f64;
        let nu = cut.viscosity_pa_s / DENSITY * dt / (dx * dx);
        let yielded = yield_stress_pa(cut.slump_mm) / DENSITY * (dt / dx) * (dt / dx);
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
        // Two relaxation times keep the walls where they are drawn at any viscosity.
        grid.collision = CollisionModel2::Trt { magic: 3.0 / 16.0 };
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
            dt,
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
            falling: Vec::new(),
            limited: 0,
            closed: 0,
            calmed: 0,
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
            let u = self.sim.grid.moments(i).u.map(|v| v * self.dx / self.dt);
            aside += cell * fill * (x * c - y * s);
            mass += cell * fill;
            spin += cell * fill * (x * u[1] - y * u[0] + self.drive.drum_rad_s * (x * x + y * y));
        }
        (aside, spin, mass)
    }

    /// Holds every surface cell to `most` cells a step.
    fn limit(&mut self, most: f64) {
        for i in 0..self.sim.grid.flags.len() {
            if self.sim.grid.flags[i] != Cell::Interface {
                continue;
            }
            let m = self.sim.grid.moments(i);
            let fast = m.u[0].hypot(m.u[1]);
            if fast > most {
                self.limited += 1;
                self.sim.grid.f[i] = plain(&self.sim.grid, i, m.rho, m.u.map(|v| v * most / fast));
            }
        }
    }

    /// Brings every wet cell with a count farther from rest than the share `most` of it
    /// back to that share. All nine counts go the same part of the way, so the cell keeps
    /// its mass and its speed. A thin surface cell can be slow and yet strained so far that
    /// a count turns negative on its way out, and slowing cells down does nothing for it.
    fn ease(&mut self, most: f64) {
        for i in 0..self.sim.grid.flags.len() {
            if !matches!(self.sim.grid.flags[i], Cell::Fluid | Cell::Interface) {
                continue;
            }
            let m = self.sim.grid.moments(i);
            let (f, rest) = (self.sim.grid.f[i], plain(&self.sim.grid, i, m.rho, m.u));
            let far = (0..9).map(|q| (f[q] / rest[q] - 1.0).abs()).fold(0.0, f64::max);
            if far > most {
                self.sim.grid.f[i] = std::array::from_fn(|q| rest[q] + (f[q] - rest[q]) * most / far);
            }
        }
    }

    /// Turns surface cells with no air beside them into concrete: those filled past
    /// `brim`, and past `full` those that no emptier surface cell touches either. What
    /// such a cell lacks is taken evenly from it and the concrete it touches, so the
    /// mass is kept.
    fn close_bubbles(&mut self, full: f64, brim: f64) {
        let n = self.sim.grid.nx;
        for i in 0..n * n {
            if self.sim.grid.flags[i] != Cell::Interface || self.sim.fill(i) <= full {
                continue;
            }
            let (mut share, mut open, filled) = (vec![i], false, self.sim.fill(i) > brim);
            for way in &WAYS[1..] {
                let s = (i as i64 + i64::from(way[0]) + i64::from(way[1]) * n as i64) as usize;
                match self.sim.grid.flags[s] {
                    Cell::Gas => open = true,
                    Cell::Interface => open |= !filled && self.sim.fill(s) <= full,
                    Cell::Fluid => share.push(s),
                    Cell::Wall => {}
                }
            }
            if open {
                continue;
            }
            let rho = |s: usize| self.sim.grid.f[s].iter().sum::<f64>();
            let k = 1.0 - (rho(i) - self.sim.mass[i]) / share.iter().map(|&s| rho(s)).sum::<f64>();
            for s in share {
                self.sim.grid.f[s] = self.sim.grid.f[s].map(|f| k * f);
                self.sim.grid.fext[s] = self.sim.grid.fext[s].map(|f| k * f);
                self.sim.mass[s] = self.sim.grid.f[s].iter().sum();
            }
            self.sim.grid.flags[i] = Cell::Fluid;
            self.closed += 1;
        }
    }

    /// Empties surface cells that hold less than `thin` and touch no concrete into
    /// their fullest neighbour. At the end of a thin tail two cells can run dry in the
    /// same step, and what the outer one owes would then find no surface to go to.
    fn draw_in_tails(&mut self, thin: f64) {
        let n = self.sim.grid.nx;
        for i in 0..n * n {
            if self.sim.grid.flags[i] != Cell::Interface || self.sim.fill(i) >= thin {
                continue;
            }
            let (mut to, mut touches) = (None::<usize>, false);
            for way in &WAYS[1..] {
                let s = (i as i64 + i64::from(way[0]) + i64::from(way[1]) * n as i64) as usize;
                match self.sim.grid.flags[s] {
                    Cell::Fluid => touches = true,
                    Cell::Interface => {
                        let room = self.sim.grid.f[s].iter().sum::<f64>() - self.sim.mass[s];
                        if self.sim.mass[i] <= room && to.is_none_or(|t| self.sim.mass[s] > self.sim.mass[t]) {
                            to = Some(s);
                        }
                    }
                    Cell::Gas | Cell::Wall => {}
                }
            }
            if let (Some(to), false) = (to, touches) {
                self.sim.mass[to] += self.sim.mass[i];
                self.sim.mass[i] = 0.0;
                self.sim.grid.flags[i] = Cell::Gas;
            }
        }
    }

    /// Lets lumps of surface cells that touch no concrete, and hold less than a cell
    /// and a half between them, fall as points: each is gathered in its heaviest cell
    /// and moves on when it has come half a cell. Steel stops it.
    fn drop_crumbs(&mut self) {
        let n = self.sim.grid.nx;
        let beside = |i: usize, way: [i32; 2]| (i as i64 + i64::from(way[0]) + i64::from(way[1]) * n as i64) as usize;
        let mut seen = vec![false; n * n];
        let mut falling = Vec::new();
        // The outermost two rows are always shell.
        for start in 0..n * n {
            if self.sim.grid.flags[start] != Cell::Interface || seen[start] {
                continue;
            }
            seen[start] = true;
            let (mut lump, mut next, mut loose) = (vec![start], 0, true);
            while next < lump.len() {
                for &way in &WAYS[1..] {
                    let s = beside(lump[next], way);
                    match self.sim.grid.flags[s] {
                        Cell::Fluid => loose = false,
                        Cell::Interface if !seen[s] => {
                            seen[s] = true;
                            lump.push(s);
                        }
                        _ => {}
                    }
                }
                next += 1;
            }
            let whole: f64 = lump.iter().map(|&i| self.sim.mass[i]).sum();
            if !loose || !(whole > 0.0 && whole < 1.5) {
                continue;
            }
            let (mut at, mut u) = (start, [0.0; 2]);
            for &i in &lump {
                if self.sim.mass[i] > self.sim.mass[at] {
                    at = i;
                }
                let m = self.sim.grid.moments(i);
                for k in 0..2 {
                    u[k] += self.sim.mass[i] * m.u[k] / whole;
                }
            }
            let fast = u[0].hypot(u[1]);
            if fast > FASTEST {
                self.limited += 1;
                u = u.map(|v| v * FASTEST / fast);
            }
            for &i in &lump {
                self.sim.grid.flags[i] = Cell::Gas;
                self.sim.mass[i] = 0.0;
            }
            let mut gone = self.falling.iter().find(|c| c.0 == at).map_or([0.0; 2], |c| c.1);
            let mut to = at;
            for k in 0..2 {
                gone[k] += u[k];
                if gone[k].abs() < 0.5 {
                    continue;
                }
                let way = gone[k].signum();
                let s = beside(to, if k == 0 { [way as i32, 0] } else { [0, way as i32] });
                gone[k] -= way;
                match self.sim.grid.flags[s] {
                    Cell::Gas => to = s,
                    Cell::Wall => (gone[k], u[k]) = (0.0, 0.0),
                    _ => {}
                }
            }
            seen[to] = true;
            self.sim.grid.flags[to] = Cell::Interface;
            self.sim.mass[to] = whole;
            self.sim.grid.fext[to] = self.sim.grid.fext[at];
            self.sim.grid.tau[to] = self.sim.grid.tau[at];
            self.sim.grid.f[to] = plain(&self.sim.grid, to, 1.0, u);
            falling.push((to, gone));
        }
        self.falling = falling;
    }

    /// Seconds in one step of the flow.
    pub fn dt(&self) -> f64 {
        self.dt
    }

    /// Advance the concrete and the drive together by one step of [`Drum::dt`].
    ///
    /// # Errors
    /// FrankenSim's own refusal, in words, when a step cannot be taken at all.
    pub fn step(&mut self) -> Result<(), String> {
        let dt = self.dt;
        let before = self.drive.drum_rad_s;
        self.drive.step(dt, self.wanted_rad_s, self.torque_nm);
        let after = self.drive.drum_rad_s;
        let w = 0.5 * (before + after);
        let turned = self.angle_rad + 0.5 * w * dt;
        let g = G * self.across * dt * dt / self.dx;
        let mid = 0.5 * (self.sim.grid.nx as f64 - 1.0);
        self.drop_crumbs();
        self.close_bubbles(0.9, 0.995);
        self.limit(FASTEST);
        RigidFrame2 {
            origin: [mid, mid],
            angular_velocity: w * dt,
            angular_acceleration: (after - before) * dt,
            ..RigidFrame2::default()
        }
        // Down, as the turning drum sees it.
        .prepare_step(&mut self.sim.grid, [-g * turned.sin(), -g * turned.cos()])
        .map_err(|e| e.to_string())?;
        let _ = update_tau(&mut self.sim.grid, self.law);
        // A refused step has changed nothing.
        let (mut most, mut full, mut thin) = (FASTEST, 0.9, 0.01);
        while let Err(e) = self.sim.step_with_momentum(&self.gate) {
            if most < 0.2 * FASTEST {
                return Err(e.to_string());
            }
            most *= 0.5;
            full -= 0.1;
            self.calmed += 1;
            self.draw_in_tails(thin);
            thin *= 5.0;
            self.close_bubbles(full, full);
            self.limit(most);
            self.ease(most / FASTEST);
        }
        self.angle_rad += w * dt;
        self.time_s += dt;
        let (aside, spin, mass) = self.moments();
        self.offset_m = aside / mass;
        // What the shaft must give: hold the load up its side, and spin it up.
        let load = (aside * G * self.across + (spin - self.spin_before) / dt) * self.length_m;
        self.spin_before = spin;
        // The oil and the frame smooth out what single cells do.
        self.torque_nm += (load - self.torque_nm) * (dt / 0.05);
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

    /// Velocity of the concrete against the drum [m/s], along the axes of the drum's
    /// frame: x and y for each cell in the order of [`Drum::read`], and nothing where
    /// there is no concrete.
    pub fn flows(&self, out: &mut Vec<f32>) {
        out.clear();
        for i in 0..self.sim.grid.flags.len() {
            let u = if self.sim.fill(i) > 0.0 { self.sim.grid.moments(i).u } else { [0.0; 2] };
            out.extend(u.map(|v| (v * self.dx / self.dt) as f32));
        }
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
        run_on(Cut::default().cells, slump, rpm, seconds)
    }

    fn run_on(cells: usize, slump: f64, rpm: f64, seconds: f64) -> Drum {
        let cut = Cut {
            slump_mm: slump,
            cells,
            ..Cut::default()
        };
        let mut d = Drum::new(cut, 8.41, 15.5_f64.to_radians(), 2_300.0).unwrap();
        let wet = d.sim.grid.flags.iter().filter(|f| matches!(f, Cell::Fluid | Cell::Interface)).count();
        let whole = d.mass();
        d.wanted_rad_s = rpm * RPM;
        let clock = std::time::Instant::now();
        let steps = (seconds / d.dt()) as usize;
        let mut mean = [0.0; 2];
        for k in 0..steps {
            d.step().unwrap();
            if k >= steps / 2 {
                mean[0] += d.torque_nm / (steps - steps / 2) as f64;
                mean[1] += d.drive.pressure_pa / (steps - steps / 2) as f64;
            }
        }
        println!(
            "{cells} cells, slump {slump} mm at {rpm} rpm: {:.1} rpm, {:.1} kN m, {:.1} MPa, load {:.2} m aside, {:.2} of {wet} cells held back and {:.2} closed a step, {} of {steps} steps taken again, mass {:+.1e}, {:.2} s for {seconds} s",
            d.drive.drum_rad_s / RPM,
            mean[0] / 1e3,
            mean[1] / 1e6,
            d.offset_m,
            d.limited as f64 / steps as f64,
            d.closed as f64 / steps as f64,
            d.calmed,
            d.mass() / whole - 1.0,
            clock.elapsed().as_secs_f64()
        );
        assert!((d.mass() / whole - 1.0).abs() < 1e-9);
        // Our own rules at the surface must stay the exception.
        assert!((d.limited as f64) < 0.01 * (wet * steps) as f64);
        assert!((d.closed as f64) < 0.01 * (wet * steps) as f64);
        assert!(f64::from(d.calmed) < 0.001 * steps as f64);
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

    /// The end of a thin tail goes into the cell next to it, with all it holds.
    #[test]
    fn a_thin_tail_is_drawn_in() {
        let mut d = Drum::new(Cut::default(), 8.41, 15.5_f64.to_radians(), 2_300.0).unwrap();
        let n = d.side().0;
        let clear = |d: &Drum, i: usize| {
            (0..25).all(|k| d.sim.grid.flags[i + (k / 5) * n + k % 5 - 2 * n - 2] == Cell::Gas)
        };
        let end = (3 * n..n * (n - 3)).find(|&i| clear(&d, i)).unwrap();
        for (i, fill) in [(end, 0.004), (end + 1, 0.3)] {
            d.sim.grid.flags[i] = Cell::Interface;
            d.sim.grid.f[i] = equilibrium(1.0, 0.0, 0.0);
            d.sim.mass[i] = fill;
        }
        let whole = d.mass();
        d.draw_in_tails(0.01);
        assert!(d.sim.grid.flags[end] == Cell::Gas && d.sim.mass[end] == 0.0);
        assert!((d.sim.mass[end + 1] - 0.304).abs() < 1e-12);
        assert!((d.mass() / whole - 1.0).abs() < 1e-12);
    }

    /// A slow surface cell strained until its counts turn negative on the way out holds
    /// nothing up. Easing it leaves its mass and its speed alone.
    #[test]
    fn a_strained_cell_does_not_stop_the_drum() {
        let cut = Cut {
            cells: 24,
            ..Cut::default()
        };
        let mut d = Drum::new(cut, 8.41, 15.5_f64.to_radians(), 2_300.0).unwrap();
        d.wanted_rad_s = 3.0 * RPM;
        while d.time_s < 2.0 {
            d.step().unwrap();
        }
        let n = d.side().0;
        let slow = |d: &Drum, i: usize| {
            let u = d.sim.grid.moments(i).u;
            u[0].hypot(u[1]) < 0.01
        };
        // Beside air above and concrete below, half full.
        let at = (n..n * (n - 1))
            .find(|&i| {
                d.sim.grid.flags[i] == Cell::Interface
                    && (0.2..0.6).contains(&d.sim.fill(i))
                    && slow(&d, i)
                    && (0..n * n).any(|s| d.sim.grid.flags[s] == Cell::Fluid && (s == i - n - 1 || s == i - n + 1))
            })
            .unwrap();
        // Three times the counts of rest along one diagonal, taken from what does not move.
        let more = 2.0 * equilibrium(1.0, 0.0, 0.0)[5];
        for q in [5, 6, 7, 8] {
            d.sim.grid.f[at][q] += more;
        }
        d.sim.grid.f[at][0] -= 4.0 * more;
        let (whole, tries) = (d.mass(), d.calmed);

        let mut eased = Drum::new(cut, 8.41, 15.5_f64.to_radians(), 2_300.0).unwrap();
        eased.sim = d.sim.clone();
        let was = eased.sim.grid.moments(at);
        eased.ease(0.5);
        let now = eased.sim.grid.moments(at);
        assert!((now.rho - was.rho).abs() < 1e-12);
        assert!((0..2).all(|k| (now.u[k] - was.u[k]).abs() < 1e-12));
        let rest = plain(&eased.sim.grid, at, now.rho, now.u);
        assert!((0..9).all(|q| (eased.sim.grid.f[at][q] / rest[q] - 1.0).abs() < 0.5 + 1e-9));

        d.step().unwrap();
        assert!(d.calmed > tries, "the step was not refused, so this tests nothing");
        assert!((d.mass() / whole - 1.0).abs() < 1e-12);
    }

    /// The plant and the pump scene run small and slow loads on the coarsest cells, for as
    /// long as somebody looks on: 1, 2 and 3 cubic yards, 6 in the drum that feeds the pump.
    #[test]
    fn small_loads_on_coarse_cells_run_on() {
        for (cells, fill, rpm) in [(24, 0.13, 14.0), (24, 0.21, 14.0), (24, 0.28, 3.0), (20, 0.45, 3.0), (28, 0.13, 18.0)] {
            let cut = Cut {
                cells,
                fill,
                slump_mm: 127.0,
                ..Cut::default()
            };
            let mut d = Drum::new(cut, 8.41 * fill / Cut::default().fill, 15.5_f64.to_radians(), 2_300.0).unwrap();
            d.wanted_rad_s = rpm * RPM;
            let whole = d.mass();
            let mut steps = 0.0;
            while d.time_s < 60.0 {
                d.step().unwrap();
                steps += 1.0;
            }
            println!(
                "{cells} cells, {:.0} % full at {rpm} rpm: {} of {steps} steps taken again, mass {:+.1e}",
                fill * 100.0,
                d.calmed,
                d.mass() / whole - 1.0
            );
            assert!((d.mass() / whole - 1.0).abs() < 1e-9);
            assert!(f64::from(d.calmed) < 0.003 * steps);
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

    /// The page runs coarser cells than 64, to keep up with the clock. The motor must
    /// feel nearly the same load from them.
    #[test]
    fn coarser_cells_ask_the_same_of_the_motor() {
        let fine = run_on(64, 100.0, 12.0, 12.0).torque_nm;
        for cells in [44, 36] {
            let d = run_on(cells, 100.0, 12.0, 12.0);
            picture(&d);
            assert!((d.time_s - 12.0).abs() < 2.0 * d.dt());
            assert!((d.torque_nm / fine - 1.0).abs() < 0.2, "{cells} cells: {} of {fine} N m", d.torque_nm);
        }
    }

    /// Once the drum turns steadily the load stays where it is, seen from outside. So
    /// over a whole turn its mean flow against the drum must undo the drum's turning.
    #[test]
    fn the_flow_undoes_the_turning() {
        let cut = Cut {
            cells: 40,
            ..Cut::default()
        };
        let mut d = Drum::new(cut, 8.41, 15.5_f64.to_radians(), 2_300.0).unwrap();
        d.wanted_rad_s = 12.0 * RPM;
        while d.time_s < 8.0 {
            d.step().unwrap();
        }
        let (n, dx) = d.side();
        let mid = 0.5 * (n as f64 - 1.0);
        let (mut fills, mut flows) = (Vec::new(), Vec::new());
        let (mut drift, mut turning, mut pace, mut steps) = ([0.0_f64; 2], 0.0_f64, 0.0_f64, 0.0_f64);
        let until = d.angle_rad + TAU;
        while d.angle_rad < until {
            d.step().unwrap();
            d.read(&mut fills);
            d.flows(&mut flows);
            assert_eq!(flows.len(), 2 * fills.len());
            let (mut whole, mut wet, mut fast) = (0.0_f64, 0.0_f64, 0.0_f64);
            let (mut u, mut at) = ([0.0_f64; 2], [0.0_f64; 2]);
            for (i, fill) in fills.iter().map(|f| f64::from(*f)).enumerate() {
                let v = [f64::from(flows[2 * i]), f64::from(flows[2 * i + 1])];
                if fill <= 0.0 {
                    assert!(v == [0.0; 2]);
                    continue;
                }
                let place = [((i % n) as f64 - mid) * dx, ((i / n) as f64 - mid) * dx];
                for k in 0..2 {
                    u[k] += fill * v[k];
                    at[k] += fill * place[k];
                }
                whole += fill;
                wet += 1.0;
                fast += v[0].hypot(v[1]);
            }
            let w = d.drive.drum_rad_s;
            let seen = [(u[0] - w * at[1]) / whole, (u[1] + w * at[0]) / whole];
            let (sin, cos) = d.angle_rad.sin_cos();
            drift[0] += seen[0] * cos - seen[1] * sin;
            drift[1] += seen[0] * sin + seen[1] * cos;
            turning += w * at[0].hypot(at[1]) / whole;
            pace += fast / wet;
            steps += 1.0;
        }
        let shell = d.drive.drum_rad_s * d.cut().radius_m;
        let left = drift[0].hypot(drift[1]) / steps;
        println!(
            "the load drifts at {left:.4} m/s where the drum would carry it at {:.3}, and flows at {:.3} m/s on average, the shell at {shell:.3}",
            turning / steps,
            pace / steps
        );
        assert!(left < 0.1 * turning / steps);
        assert!(pace > 0.0 && pace / steps < shell);
    }
}
