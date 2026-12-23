//! What the page can call. Numbers cross as flat arrays in the module's memory,
//! and refusals as thrown strings. `web/src/client/physics.ts` gives them names.

use crate::boom::{self, Hands};
use crate::bridge::{self, Axle};
use crate::crane::{self, Goal, Levers, Load};
use crate::drum::{self, Cut};
use crate::grains;
use crate::road::{Road, Side};
use crate::slump;
use crate::trees::Stand;
use crate::truck::{self, Drive, Gauges};
use wasm_bindgen::prelude::*;

/// See [`crate::flank`].
#[wasm_bindgen]
pub fn flank(
    teeth: usize,
    module_m: f64,
    pressure_rad: f64,
    internal: bool,
    steps: usize,
) -> Result<Vec<f64>, String> {
    crate::flank(teeth, module_m, pressure_rad, internal, steps)
}

/// The most time one call may ask for [s]. A page that slept does not catch up.
const MOST_S: f64 = 0.25;

/// Whole steps of `dt` in the time asked for, keeping what is left over.
struct Owed(f64);

impl Owed {
    fn steps(&mut self, seconds: f64, dt: f64) -> usize {
        let asked = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
        self.0 = (self.0 + asked).min(MOST_S);
        let whole = (self.0 / dt + 1e-9).floor();
        self.0 = (self.0 - whole * dt).max(0.0);
        whole as usize
    }
}

/// Trees in the wind, which blows along `+x`.
#[wasm_bindgen]
pub struct Trees {
    inner: Stand,
}

#[wasm_bindgen]
impl Trees {
    /// Thirteen numbers a tree: see [`crate::trees::Tree`] for their order.
    #[wasm_bindgen(constructor)]
    pub fn new(trees: &[f64], speed_10m: f64, seed: u32) -> Result<Trees, String> {
        Ok(Self {
            inner: Stand::new(trees, speed_10m, seed)?,
        })
    }
    pub fn hertz(&self, tree: usize) -> Result<f64, String> {
        if 2 * tree >= self.inner.tips.len() {
            return Err(format!("there is no tree {tree}"));
        }
        Ok(self.inner.hertz(tree))
    }
    /// Advance by `dt` seconds and return where the tips' displacements sit:
    /// along and across the wind for each tree [m].
    pub fn step(&mut self, dt: f64) -> Result<*const f32, String> {
        self.inner.step(dt)?;
        Ok(self.inner.tips.as_ptr())
    }
}

/// A mixer drum cut square to its axis.
#[wasm_bindgen]
pub struct Drum {
    inner: drum::Drum,
    owed: Owed,
    row: Vec<f32>,
    cells: Vec<f32>,
}

#[wasm_bindgen]
impl Drum {
    /// Inside radius [m], blade height [m], its lean [rad], blades, share filled,
    /// slump [mm], plastic viscosity [Pa s], cells across, load [m^3], tilt [rad]
    /// and the drum's own inertia about its axis [kg m^2].
    #[wasm_bindgen(constructor)]
    pub fn new(cut: &[f64]) -> Result<Drum, String> {
        let &[
            radius_m,
            blade_m,
            lean_rad,
            blades,
            fill,
            slump_mm,
            viscosity_pa_s,
            cells,
            volume_m3,
            tilt_rad,
            inertia,
        ] = cut
        else {
            return Err(format!("a drum is 11 numbers, not {}", cut.len()));
        };
        let cut = Cut {
            radius_m,
            blade_m,
            lean_rad,
            blades: blades as usize,
            fill,
            slump_mm,
            viscosity_pa_s,
            cells: cells as usize,
        };
        Ok(Self {
            inner: drum::Drum::new(cut, volume_m3, tilt_rad, inertia)?,
            owed: Owed(0.0),
            row: Vec::new(),
            cells: Vec::new(),
        })
    }
    pub fn side(&self) -> usize {
        self.inner.side().0
    }
    pub fn cell(&self) -> f64 {
        self.inner.side().1
    }
    pub fn stages(&self) -> Vec<f64> {
        self.inner.stages().to_vec()
    }
    /// Set the pump to turn an unloaded drum at this many revolutions a minute.
    pub fn turn(&mut self, rpm: f64) {
        self.inner.wanted_rad_s = rpm * core::f64::consts::TAU / 60.0;
    }
    /// Advance and return where six numbers sit: angle [rad], speed [rad/s],
    /// torque [N m], oil pressure [Pa], time [s], how far out the load hangs [m].
    pub fn step(&mut self, seconds: f64) -> Result<*const f32, String> {
        for _ in 0..self.owed.steps(seconds, self.inner.dt()) {
            self.inner.step()?;
        }
        let d = &self.inner;
        self.row.clear();
        self.row.extend(
            [
                d.angle_rad,
                d.drive.drum_rad_s,
                d.torque_nm,
                d.drive.pressure_pa,
                d.time_s,
                d.offset_m,
            ]
            .map(|v| v as f32),
        );
        Ok(self.row.as_ptr())
    }
    pub fn fills(&mut self) -> *const f32 {
        self.inner.read(&mut self.cells);
        self.cells.as_ptr()
    }
    /// Two numbers a cell.
    pub fn flows(&mut self) -> *const f32 {
        self.inner.flows(&mut self.cells);
        self.cells.as_ptr()
    }
}

/// The numbers [`Truck::step`] gives, in order.
const TRUCK: &str = "x,y,z,pitch,roll,\
hub0,hub1,hub2,hub3,turn0,turn1,turn2,turn3,\
left0,right0,left1,right1,left2,right2,left3,right3,\
speed,distance,seconds";

/// A four-axle mixer on its springs.
#[wasm_bindgen]
pub struct Truck {
    inner: truck::Truck,
    owed: Owed,
    row: Vec<f32>,
}

/// Six numbers from the page: see [`Drive`] for their order.
fn drive(from: &[f64]) -> Result<Drive, String> {
    let &[speed_m_s, steer_rad, braking, load_kg, load_x_m, lift] = from else {
        return Err(format!("a drive is 6 numbers, not {}", from.len()));
    };
    if from.iter().any(|v| !v.is_finite()) {
        return Err(format!("{from:?} are not all numbers"));
    }
    Ok(Drive {
        speed_m_s,
        steer_rad,
        braking,
        load_kg,
        load_x_m,
        lift,
    })
}

#[wasm_bindgen]
impl Truck {
    /// `roughness` is ISO 8608's, in millionths of a cubic metre at 0.1 cycles a
    /// metre: 64 for the middle of class B, 0 for a flat floor.
    #[wasm_bindgen(constructor)]
    pub fn new(roughness: f64, seed: u32, start: &[f64]) -> Result<Truck, String> {
        if !(0.0..=1.0e4).contains(&roughness) {
            return Err(format!("{roughness} is not the roughness of a road"));
        }
        // Wheel tracks are 2.08 m apart in front and 1.83 m behind.
        let road = Road::new(roughness * 1.0e-6, 1.95, seed);
        Ok(Self {
            inner: truck::Truck::new(road, drive(start)?)?,
            owed: Owed(0.0),
            row: Vec::new(),
        })
    }

    pub fn names() -> String {
        TRUCK.to_string()
    }

    /// Advance towards what `to` asks for and return where the numbers named by
    /// [`Truck::names`] sit.
    pub fn step(&mut self, seconds: f64, to: &[f64]) -> Result<*const f32, String> {
        let to = drive(to)?;
        let steps = self.owed.steps(seconds, truck::DT);
        let from = self.inner.gauges().speed_m_s;
        for k in 1..=steps {
            // Reach the new speed evenly over the call.
            let speed_m_s = from + (to.speed_m_s - from) * k as f64 / steps as f64;
            self.inner.step(truck::DT, Drive { speed_m_s, ..to })?;
        }
        let g: Gauges = *self.inner.gauges();
        self.row.clear();
        self.row.extend(
            g.moved_m
                .into_iter()
                .chain([g.pitch_rad, g.roll_rad])
                .chain(self.inner.hubs_up())
                .chain(g.hub_roll_rad)
                .chain(g.load_n.into_iter().flatten())
                .chain([g.speed_m_s, g.distance_m, self.inner.time_s])
                .map(|v| v as f32),
        );
        Ok(self.row.as_ptr())
    }

    /// Put a bump this far ahead of the steer axle, under both wheels (0), the
    /// left (1) or the right (-1). Returns where it is along the road [m].
    pub fn bump(&mut self, ahead_m: f64, length_m: f64, height_m: f64, side: i32) -> f64 {
        let side = match side {
            0 => Side::Both,
            1.. => Side::Left,
            _ => Side::Right,
        };
        self.inner.bump(ahead_m, length_m, height_m, side)
    }
}

/// The front of a list that the page wrote.
struct Reader<'a>(&'a [f64]);

impl Reader<'_> {
    fn some<const N: usize>(&mut self) -> Result<[f64; N], String> {
        let (head, tail) = self.0.split_first_chunk::<N>().ok_or("the list is too short")?;
        self.0 = tail;
        Ok(*head)
    }
    /// A count, then that many groups of `N`.
    fn groups<const N: usize>(&mut self) -> Result<Vec<[f64; N]>, String> {
        let [count] = self.some::<1>()?;
        if !(0.0..=1000.0).contains(&count) {
            return Err(format!("{count} is not a count"));
        }
        (0..count as usize).map(|_| self.some::<N>()).collect()
    }
}

/// One plane of a bridge and the traffic on it.
#[wasm_bindgen]
pub struct Bridge {
    inner: bridge::Bridge,
    row: Vec<f32>,
}

fn press(axles: &[f64]) -> Result<Vec<Axle>, String> {
    if axles.len() % 3 != 0 {
        return Err(format!("an axle is 3 numbers, and {} do not divide", axles.len()));
    }
    Ok(axles
        .chunks_exact(3)
        .map(|a| Axle {
            x_m: a[0],
            load_n: a[1],
            speed_m_s: a[2],
        })
        .collect())
}

#[wasm_bindgen]
impl Bridge {
    /// The arrays of [`bridge::Plane`], and the share of critical damping.
    #[wasm_bindgen(constructor)]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        nodes: Vec<f64>,
        ends: Vec<u32>,
        sections: Vec<f64>,
        supports: Vec<u32>,
        deck: Vec<u32>,
        hung: Vec<f64>,
        modulus: f64,
        damping: f64,
    ) -> Result<Bridge, String> {
        let plane = bridge::Plane {
            nodes,
            ends,
            sections,
            supports,
            deck,
            hung,
            modulus,
        };
        Ok(Self {
            inner: bridge::Bridge::new(&plane, damping)?,
            row: Vec::new(),
        })
    }
    pub fn mass(&self) -> f64 {
        self.inner.mass_kg
    }
    pub fn hertz(&self) -> Vec<f64> {
        self.inner.hertz()
    }
    /// Three numbers a node, then three a member: see [`bridge::Bridge`]'s
    /// `settled` and `standing`.
    pub fn settled(&self) -> Vec<f64> {
        let b = &self.inner;
        b.settled.iter().chain(b.standing.iter().flatten()).copied().collect()
    }
    /// Three numbers an axle: where it stands [m], how hard it presses [N] and
    /// its speed [m/s]. Returns where the change that traffic makes sits, laid
    /// out as [`Bridge::settled`] is.
    pub fn step(&mut self, seconds: f64, axles: &[f64]) -> Result<*const f32, String> {
        self.inner.step(seconds.min(MOST_S), &press(axles)?)?;
        Ok(self.told())
    }
    /// The same with the axles standing still and the bridge at rest under them.
    pub fn rest(&mut self, axles: &[f64]) -> Result<*const f32, String> {
        self.inner.rest(&press(axles)?)?;
        Ok(self.told())
    }
    fn told(&mut self) -> *const f32 {
        let b = &self.inner;
        self.row.clear();
        self.row
            .extend(b.moves.iter().chain(b.forces.iter().flatten()).map(|v| *v as f32));
        self.row.as_ptr()
    }
}

/// A load on the hook of a tower crane.
#[wasm_bindgen]
pub struct Crane {
    inner: crane::Crane,
    owed: Owed,
    row: Vec<f32>,
}

/// The bucket with this share of its concrete, or -1 for the bare hook and -2
/// for the bundle of bars.
fn hung(load: f64) -> Load {
    if load == -1.0 {
        Load::Nothing
    } else if load == -2.0 {
        Load::Rebar
    } else {
        Load::Bucket { fill: load }
    }
}

#[wasm_bindgen]
impl Crane {
    #[wasm_bindgen(constructor)]
    pub fn new(slew: f64, reach: f64, hoist: f64, load: f64) -> Result<Crane, String> {
        Ok(Self {
            inner: crane::Crane::new(Goal { slew, reach, hoist }, hung(load))?,
            owed: Owed(0.0),
            row: Vec::new(),
        })
    }
    pub fn carry(&mut self, load: f64) -> Result<(), String> {
        self.inner.carry(hung(load))
    }
    pub fn send(&mut self, slew: f64, reach: f64, hoist: f64) -> Result<(), String> {
        self.inner.send(Goal { slew, reach, hoist })
    }
    /// Wind along `x` and `z` [m/s], and the height of whatever is under the load [m].
    pub fn around(&mut self, wind_x: f64, wind_z: f64, ground: f64) -> Result<(), String> {
        if !(wind_x.hypot(wind_z) < 60.0 && ground.is_finite()) {
            return Err("the wind or the ground is out of range".into());
        }
        self.inner.wind = [wind_x, wind_z];
        self.inner.ground = ground;
        Ok(())
    }
    /// Three levers, or none for the operator. Returns where eleven numbers sit:
    /// the fields of [`crane::Gauges`] in order, then 1 once the hook is where
    /// it was sent, then the period of the load's swing [s].
    pub fn step(&mut self, seconds: f64, levers: &[f64]) -> Result<*const f32, String> {
        let levers = match levers {
            [] => None,
            &[slew, trolley, hoist] => Some(Levers { slew, trolley, hoist }),
            _ => return Err(format!("there are 3 levers, not {}", levers.len())),
        };
        let steps = self.owed.steps(seconds, crane::DT);
        self.inner.step(steps as f64 * crane::DT, levers)?;
        let g = *self.inner.gauges();
        let row = [
            g.slew,
            g.reach,
            g.hoist,
            g.hang,
            g.swing_out,
            g.swing_side,
            g.turn,
            g.pull,
            g.footing,
            f64::from(u8::from(self.inner.arrived())),
            self.inner.period(g.hoist),
        ];
        self.row.clear();
        self.row.extend(row.map(|v| v as f32));
        Ok(self.row.as_ptr())
    }
}

/// The boom of a concrete pump in its own upright plane.
#[wasm_bindgen]
pub struct Boom {
    inner: boom::Boom,
    owed: Owed,
    row: Vec<f32>,
}

/// Strokes a minute, 1 if the line is full, density [kg/m^3], slump [mm], then
/// the joint angles [rad].
fn hands(from: &[f64]) -> Result<Hands, String> {
    let mut from = Reader(from);
    let [strokes, full, density, slump] = from.some()?;
    Ok(Hands {
        joints: from.0.to_vec(),
        strokes,
        full: full != 0.0,
        density,
        slump,
    })
}

#[wasm_bindgen]
impl Boom {
    /// The fields of [`boom::Spec`] in order, a count before every list.
    #[wasm_bindgen(constructor)]
    pub fn new(spec: &[f64], start: &[f64]) -> Result<Boom, String> {
        let mut from = Reader(spec);
        let pivot = from.some()?;
        let [bore, before, hose, hose_kg_m, ram, stroke] = from.some()?;
        let [count] = from.some::<1>()?;
        if !(1.0..=8.0).contains(&count) {
            return Err(format!("{count} is not a number of sections"));
        }
        let mut sections = Vec::new();
        for _ in 0..count as usize {
            let [length, width, web, cover, mass, centre, inertia, least, most, rate, sense] = from.some()?;
            sections.push(boom::Section {
                length,
                width,
                web,
                cover,
                mass,
                centre,
                inertia,
                stops: [least, most],
                rate,
                sense,
                outline: from.groups::<3>()?,
                stiff: from.groups::<1>()?.into_iter().flatten().collect(),
            });
        }
        let line = boom::Line {
            bore,
            before,
            hose,
            hose_kg_m,
            ram,
            stroke,
        };
        Ok(Self {
            inner: boom::Boom::new(boom::Spec { pivot, line, sections }, &hands(start)?)?,
            owed: Owed(0.0),
            row: Vec::new(),
        })
    }
    /// Returns where the numbers sit, for `n` sections: `r` and `y` of `n + 1`
    /// pins, `n` slopes, `n` joint angles, the tip's own movement (2), the
    /// pump's turns, the flow, the pressure and the lowest frequency.
    pub fn step(&mut self, seconds: f64, to: &[f64]) -> Result<*const f32, String> {
        let steps = self.owed.steps(seconds, boom::DT);
        self.inner.step(steps as f64 * boom::DT, &hands(to)?)?;
        let g = self.inner.gauges();
        self.row.clear();
        self.row.extend(
            g.pins
                .iter()
                .flatten()
                .chain(&g.slopes)
                .chain(&g.joints)
                .chain(&g.tip)
                .chain(&[g.turns, g.flow, g.pressure, g.hertz])
                .map(|v| *v as f32),
        );
        Ok(self.row.as_ptr())
    }
}

/// A cone of fresh concrete with its mould gone. It runs slower than the clock.
#[wasm_bindgen]
pub struct Cone {
    inner: slump::Cone,
    cells: Vec<f32>,
}

#[wasm_bindgen]
impl Cone {
    /// Slump of the concrete [mm], its plastic viscosity [Pa s], cells up the cone.
    #[wasm_bindgen(constructor)]
    pub fn new(slump_mm: f64, viscosity: f64, up: usize) -> Result<Cone, String> {
        Ok(Self {
            inner: slump::Cone::new(slump_mm, viscosity, up)?,
            cells: Vec::new(),
        })
    }
    pub fn side(&self) -> usize {
        self.inner.side()
    }
    pub fn cell(&self) -> f64 {
        self.inner.cell
    }
    pub fn time(&self) -> f64 {
        self.inner.time
    }
    /// How far the middle has sunk [m].
    pub fn sunk(&self) -> f64 {
        self.inner.sunk()
    }
    /// Runs until this time or until the cone is at rest, and returns whether it is.
    pub fn run(&mut self, until: f64) -> Result<bool, String> {
        while !self.inner.still && self.inner.time < until {
            self.inner.step()?;
        }
        Ok(self.inner.still)
    }
    /// Where the height of the concrete over each cell of the plate sits [m].
    pub fn heights(&mut self) -> *const f32 {
        self.inner.heights(&mut self.cells);
        self.cells.as_ptr()
    }
}

/// Clinker in a slice of the kiln: our own solver, not FrankenSim's.
#[wasm_bindgen]
pub struct Grains {
    inner: grains::Bed,
    owed: Owed,
    row: Vec<f32>,
}

#[wasm_bindgen]
impl Grains {
    #[wasm_bindgen(constructor)]
    pub fn new(
        radius: f64,
        length: f64,
        fill: f64,
        smallest: f64,
        largest: f64,
        slope: f64,
        seed: u32,
    ) -> Result<Grains, String> {
        Ok(Self {
            inner: grains::Bed::new(grains::Slice {
                radius,
                length,
                fill,
                grains: [smallest, largest],
                slope,
                seed: u64::from(seed),
            })?,
            owed: Owed(0.0),
            row: Vec::new(),
        })
    }
    pub fn radii(&self) -> Vec<f32> {
        self.inner.radii().iter().map(|r| *r as f32).collect()
    }
    /// How far the middle of the bed has climbed [rad], how far the shell has
    /// turned [rad], and the time [s].
    pub fn gauges(&self) -> Vec<f64> {
        vec![self.inner.lean(), self.inner.turn, self.inner.time]
    }
    /// Turns the shell at `rpm`, the viewer's side down, and returns where the
    /// grains' places sit: x, y, z of each [m].
    pub fn step(&mut self, seconds: f64, rpm: f64) -> Result<*const f32, String> {
        let dt = self.inner.dt();
        let steps = self.owed.steps(seconds, dt);
        self.inner
            .step(steps as f64 * dt, rpm * core::f64::consts::TAU / 60.0)?;
        self.row.clear();
        self.row
            .extend(self.inner.places().iter().flatten().map(|v| *v as f32));
        Ok(self.row.as_ptr())
    }
}
