//! The boom of a concrete pump, in its own upright plane.
//!
//! Every section is a line of beam elements cut from its box of plates.
//! `fs_solid::frame2d` builds the boom in the pose it has, lets it droop under
//! its own weight and the concrete in its pipe, and finds how it can vibrate;
//! `fs_modal::time` steps those modes exactly for a force held over the step.
//! When a joint has turned by a quarter of a degree the frame is built again,
//! so its stiffness and its frequencies follow the pose.
//!
//! Ours: what pushes it. The concrete in the pipe is one column that friction
//! slows and the rams drive; its pressure, its friction and its turns at the
//! elbows press on the boom, and at every changeover of the rams the column
//! stops and starts again. The cylinders follow their levers, and the boom's
//! own inertia against that motion is a load as well.
//!
//! What this leaves out: sway across the plane, the give of the truck on its
//! legs, the swing of the end hose, and the levers at the joints, whose give is
//! counted with their cylinder's.
//!
//! Metres, radians, kilograms. `r` runs out from the slewing axis and `y` up, as
//! in `src/models/pump-boom.ts`, which holds the boom's sizes.
//!
//! Sources:
//! - Friction of concrete in the pipe: Morinaga's formula, (300 - S) Pa and
//!   (400 - S) Pa s/m for a slump of S mm, in Applied Sciences 14 (2024) 3101,
//!   <https://www.mdpi.com/2076-3417/14/7/3101>.
//! - The balance of the column in straights and elbows: Ren et al., Processes 11
//!   (2023) 1483, <https://doi.org/10.3390/pr11051483>.

use crate::drive::{Drive, Limits};
use fs_math::c64::C64;
use fs_modal::time::{ModalAcousticMode, ModalAcousticState, advance_exact_zoh};
use fs_solid::frame2d::{Frame2d, Geometry, SectionModel};

const G: f64 = 9.806_65;
const PI: f64 = core::f64::consts::PI;
/// The longest step [s].
pub const DT: f64 = 1.0 / 240.0;

const STEEL: f64 = 200e9;
/// Share of critical damping in every mode. An assumption, in the middle of the
/// 0.01 to 0.027 that Liu et al. give for three postures of a boom,
/// <https://doi.org/10.1155/2015/420935>.
const DAMPING: f64 = 0.02;
/// Where each section is cut into elements, as shares of its length. The first
/// piece is short: the give of the joint's cylinder is put into it.
const CUTS: [f64; 6] = [0.0, 0.08, 0.3, 0.55, 0.8, 1.0];
const PIECES: usize = CUTS.len() - 1;
/// How far a joint turns before the frame is built again [rad].
const STALE: f64 = 0.25 * PI / 180.0;
/// Each joint reaches its full rate in this long, and its full acceleration in
/// a quarter of it [s]. An assumption.
const JOINT_RISE: f64 = 1.2;

/// One section of the boom and the joint at its near end.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    /// Pin to pin [m].
    pub length: f64,
    /// Width over the cover plates, thickness of the webs and of the covers [m].
    pub width: f64,
    pub web: f64,
    pub cover: f64,
    /// Without concrete [kg], its middle along the section [m], and its inertia
    /// about that middle [kg m^2].
    pub mass: f64,
    pub centre: f64,
    pub inertia: f64,
    /// Joint angle: least, most [rad], and the rate at full oil [rad/s].
    pub stops: [f64; 2],
    pub rate: f64,
    /// Which way the section turns as the joint opens. The first joint's angle
    /// is the section's slope; the others open from folded to in line at pi.
    pub sense: f64,
    /// Lower and upper edge of the box along its length: x, low, high [m].
    pub outline: Vec<[f64; 3]>,
    /// Stiffness of the joint on its cylinder's oil [N m/rad], at even steps
    /// from the least angle to the most.
    pub stiff: Vec<f64>,
}

/// The pump: its line and its rams.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// Bore of the line, and its length from the rams to the boom's first pin [m].
    pub bore: f64,
    pub before: f64,
    /// Length and mass of the end hose [m], [kg/m].
    pub hose: f64,
    pub hose_kg_m: f64,
    /// Bore and stroke of the concrete cylinders [m].
    pub ram: f64,
    pub stroke: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    /// The first pin [m].
    pub pivot: [f64; 2],
    pub line: Line,
    pub sections: Vec<Section>,
}

/// What the operator asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct Hands {
    /// The joint angles to go to [rad].
    pub joints: Vec<f64>,
    /// Strokes in a minute; 0 stops the pump.
    pub strokes: f64,
    /// Whether the line is full of concrete, its density [kg/m^3] and slump [mm].
    pub full: bool,
    pub density: f64,
    pub slump: f64,
}

/// What the page reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gauges {
    /// The joint pins and the tip where they are, `r` and `y` [m].
    pub pins: Vec<[f64; 2]>,
    /// Slope from each pin to the next [rad].
    pub slopes: Vec<f64>,
    /// Joint angles as the cylinders have set them [rad].
    pub joints: Vec<f64>,
    /// Tip against the straight boom of `joints` [m].
    pub tip: [f64; 2],
    /// Turns of the pump: one is a stroke of each ram.
    pub turns: f64,
    /// Speed of the concrete in the line [m/s] and its pressure at the rams [Pa].
    pub flow: f64,
    pub pressure: f64,
    /// The boom's lowest frequency in this pose [Hz].
    pub hertz: f64,
}

struct Swing {
    mode: ModalAcousticMode,
    state: ModalAcousticState,
}

/// The boom as built in one pose.
struct Frame {
    slopes: Vec<f64>,
    full: bool,
    density: f64,
    swings: Vec<Swing>,
    /// Movement of every freedom in each mode, mode after mode.
    shapes: Vec<f64>,
    /// Mass at every freedom [kg].
    mass: Vec<f64>,
    /// Droop from the straight boom [m], [rad].
    settled: Vec<f64>,
    /// How each section's nodes share a load spread evenly along it.
    shares: [f64; PIECES + 1],
}

pub struct Boom {
    spec: Spec,
    drives: Vec<Drive>,
    frame: Frame,
    /// Movement from the straight boom, droop and all.
    moves: Vec<f64>,
    gauges: Gauges,
    /// Speed of the column [m/s].
    flow: f64,
    turns: f64,
}

fn outline(section: &Section, x: f64) -> [f64; 2] {
    let o = &section.outline;
    if x <= o[0][0] {
        return [o[0][1], o[0][2]];
    }
    for pair in o.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if x <= b[0] {
            let t = (x - a[0]) / (b[0] - a[0]);
            return [a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])];
        }
    }
    let last = o[o.len() - 1];
    [last[1], last[2]]
}

/// Area and second moment of a box of plates.
fn plates(section: &Section, x: f64) -> [f64; 2] {
    let [low, high] = outline(section, x);
    let (deep, wide) = (high - low, section.width);
    let (web, cover) = (section.web, section.cover);
    let inner = deep - 2.0 * cover;
    [
        2.0 * wide * cover + 2.0 * inner * web,
        2.0 * wide * cover * (0.5 * (deep - cover)).powi(2) + 2.0 * web * inner.powi(3) / 12.0,
    ]
}

/// Masses at the cuts of a section that keep its weight, its middle and its
/// inertia. The least change from an even spread that does so.
fn lumps(section: &Section) -> Result<[f64; PIECES + 1], String> {
    let x = CUTS.map(|c| c * section.length);
    let mut even = [0.0; PIECES + 1];
    for k in 0..PIECES {
        let half = 0.5 * (CUTS[k + 1] - CUTS[k]) * section.mass;
        even[k] += half;
        even[k + 1] += half;
    }
    // Each lump is changed in proportion to itself by a + b x + c x^2.
    let want = [
        section.mass,
        section.mass * section.centre,
        section.inertia + section.mass * section.centre * section.centre,
    ];
    let mut m = [[0.0; 4]; 3];
    for (row, line) in m.iter_mut().enumerate() {
        for (col, cell) in line.iter_mut().take(3).enumerate() {
            *cell = (0..=PIECES).map(|k| even[k] * x[k].powi((row + col) as i32)).sum();
        }
        line[3] = want[row];
    }
    for p in 0..3 {
        for r in 0..3 {
            if r != p {
                let f = m[r][p] / m[p][p];
                for c in p..4 {
                    m[r][c] -= f * m[p][c];
                }
            }
        }
    }
    let [a, b, c] = [0, 1, 2].map(|p| m[p][3] / m[p][p]);
    let out = core::array::from_fn(|k| even[k] * (a + x[k] * (b + x[k] * c)));
    if out.iter().any(|w: &f64| !(*w >= 0.0)) {
        return Err("A section's middle and inertia do not go with its length".into());
    }
    Ok(out)
}

/// Bends `[along, up]` of a section into the boom's plane.
fn turned(p: [f64; 2], slope: f64) -> [f64; 2] {
    let (s, c) = slope.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

impl Spec {
    fn check(&self) -> Result<(), String> {
        let line = [
            self.line.bore,
            self.line.before,
            self.line.hose,
            self.line.hose_kg_m,
            self.line.ram,
            self.line.stroke,
        ];
        if self.sections.is_empty() || line.iter().any(|v| !(v.is_finite() && *v > 0.0)) {
            return Err("The pump's sizes must be above zero".into());
        }
        for s in &self.sections {
            let sizes = [s.length, s.width, s.web, s.cover, s.mass, s.inertia, s.rate];
            if sizes.iter().any(|v| !(v.is_finite() && *v > 0.0))
                || !(s.stops[0] < s.stops[1])
                || s.outline.is_empty()
                || s.stiff.len() < 2
                || s.stiff.iter().any(|k| !(*k > 0.0))
                || s.outline.windows(2).any(|w| !(w[1][0] > w[0][0]))
                || s.outline.iter().any(|o| !(o[2] - o[1] > 2.0 * s.cover))
            {
                return Err("A section's sizes do not make a box".into());
            }
        }
        Ok(())
    }

    /// Slope of every section, or its rate or acceleration when the angles are rates.
    fn slopes(&self, joints: &[f64], rates: bool) -> Vec<f64> {
        let mut slope = 0.0;
        self.sections
            .iter()
            .zip(joints)
            .enumerate()
            .map(|(i, (s, q))| {
                slope += if i == 0 {
                    *q
                } else if rates {
                    s.sense * q
                } else {
                    s.sense * (q - PI)
                };
                slope
            })
            .collect()
    }

    /// Where a node is in its own section: along the pins' line, and up to the
    /// middle of the box. The pins themselves are on the line.
    fn place(&self, section: usize, cut: usize) -> [f64; 2] {
        let s = &self.sections[section];
        let x = CUTS[cut] * s.length;
        if cut == 0 || cut == PIECES {
            return [x, 0.0];
        }
        let [low, high] = outline(s, x);
        [x, 0.5 * (low + high)]
    }

    /// Every node of the straight boom, from the first pin out.
    fn nodes(&self, slopes: &[f64]) -> Vec<[f64; 2]> {
        let mut pin = self.pivot;
        let mut out = vec![pin];
        for (i, &slope) in slopes.iter().enumerate() {
            for cut in 1..=PIECES {
                let p = turned(self.place(i, cut), slope);
                out.push([pin[0] + p[0], pin[1] + p[1]]);
            }
            pin = out[out.len() - 1];
        }
        out
    }

    fn area(&self) -> f64 {
        0.25 * PI * self.line.bore * self.line.bore
    }

    /// The straight boom in one pose, not loaded yet.
    fn straight(&self, joints: &[f64], concrete: f64, geometry: Geometry) -> Result<Frame2d, String> {
        let word = |e: fs_solid::SolidError| e.to_string();
        let mut frame = Frame2d::new(geometry);
        for p in self.nodes(&self.slopes(joints, false)) {
            frame.add_node(p[0], p[1]);
        }
        frame.fix(0, [true; 3]);
        for (i, s) in self.sections.iter().enumerate() {
            let lumps = lumps(s)?;
            for k in 0..PIECES {
                let (from, to) = (self.place(i, k), self.place(i, k + 1));
                let long = (to[0] - from[0]).hypot(to[1] - from[1]);
                let [area, second] = plates(s, 0.5 * (from[0] + to[0]));
                let mut ei = STEEL * second;
                if k == 0 {
                    let at = (joints[i] - s.stops[0]) / (s.stops[1] - s.stops[0]) * (s.stiff.len() - 1) as f64;
                    let a = (at.max(0.0) as usize).min(s.stiff.len() - 2);
                    let t = (at - a as f64).clamp(0.0, 1.0);
                    let give = s.stiff[a] * (1.0 - t) + s.stiff[a + 1] * t;
                    ei = 1.0 / (1.0 / ei + 1.0 / (give * long));
                }
                let ea = STEEL * area;
                let node = PIECES * i + k;
                frame
                    .add_element(node, node + 1, 3, concrete, &|| SectionModel::Elastic { ea, ei })
                    .map_err(word)?;
            }
            for (k, m) in lumps.into_iter().enumerate() {
                frame.add_mass(PIECES * i + k, m);
            }
        }
        let hose = self.line.hose * (self.line.hose_kg_m + concrete);
        frame.add_mass(PIECES * self.sections.len(), hose);
        Ok(frame)
    }

    /// Builds the boom in one pose and lets it droop.
    ///
    /// FrankenSim's solver for a given load halves its steps while the sections
    /// look stretched, which here is always: it takes thousands of them. Its solver
    /// for a given movement does not, and tells which share of the load holds the boom
    /// there. So one freedom is moved until that share is the whole load.
    fn raise(&self, joints: &[f64], full: bool, density: f64) -> Result<Frame, String> {
        let word = |e: fs_solid::SolidError| format!("The boom does not hold: {e}");
        let concrete = if full { density * self.area() } else { 0.0 };
        let mut frame = self.straight(joints, concrete, Geometry::Corotational)?;
        let ones: Vec<f64> = (0..frame.ndof()).map(|d| if d % 3 == 2 { 0.0 } else { 1.0 }).collect();
        let mass = frame.inertial_forces(&ones).map_err(word)?;
        let load: Vec<f64> = mass.iter().enumerate().map(|(d, m)| if d % 3 == 1 { -G * m } else { 0.0 }).collect();
        // The freedom in which the weight does most of its work. As weight comes on, a boom
        // that stands always sinks there. The one that moves furthest may be the tip going
        // sideways, and in a folded boom it turns back before all the weight is on.
        let mut small = self.straight(joints, concrete, Geometry::Linear)?;
        small.static_load(&load, 1).map_err(word)?;
        let (guide, mut goal, _) = small
            .displacements()
            .iter()
            .zip(&load)
            .enumerate()
            .fold((1, 0.0_f64, 0.0_f64), |most, (d, (&u, &p))| if p * u > most.2 { (d, u, p * u) } else { most });
        let (mut before, mut share) = ([0.0; 2], 0.0_f64);
        for _ in 0..12 {
            let held = frame.displacement_control(&load, guide, &[goal]).map_err(word)?;
            share = held.last().map_or(0.0, |h| h.lambda);
            if (share - 1.0).abs() < 1e-7 {
                break;
            }
            let next = goal + (1.0 - share) * (goal - before[0]) / (share - before[1]);
            before = [goal, share];
            goal = next;
        }
        if !((share - 1.0).abs() < 1e-7) {
            return Err("The boom does not hold its own weight".into());
        }
        let found = frame.modal_analysis().map_err(word)?;
        let mut swings = Vec::with_capacity(found.modes.len());
        let mut shapes = Vec::with_capacity(found.modes.len() * mass.len());
        for m in &found.modes {
            swings.push(Swing {
                mode: ModalAcousticMode {
                    angular_frequency_rad_s: m.angular_frequency().ok_or("The boom does not hold")?,
                    damping_ratio: DAMPING,
                    pressure_per_modal_velocity: C64::ZERO,
                },
                state: ModalAcousticState::default(),
            });
            shapes.extend_from_slice(&m.displacement);
        }
        let mut shares = [0.0; PIECES + 1];
        for k in 0..PIECES {
            shares[k] += 0.5 * (CUTS[k + 1] - CUTS[k]);
            shares[k + 1] += 0.5 * (CUTS[k + 1] - CUTS[k]);
        }
        Ok(Frame {
            slopes: self.slopes(joints, false),
            full,
            density,
            swings,
            shapes,
            settled: frame.displacements().to_vec(),
            mass,
            shares,
        })
    }
}

/// Speed the rams give the concrete, as a share of a stroke for each turn of the
/// pump. The S-tube crosses in the first tenth of a stroke while both rams stand,
/// as in `pumping` in `src/models/pump.ts`.
fn push(turns: f64) -> f64 {
    const RISE: f64 = 0.08;
    let t = (2.0 * turns.rem_euclid(1.0)) % 1.0;
    let u = (t - 0.1) / 0.9;
    let part = (u / RISE).min((1.0 - u) / RISE).clamp(0.0, 1.0);
    part * 2.0 / (0.9 * (1.0 - RISE))
}

/// The column of concrete: speed, change of speed, density and friction.
#[derive(Clone, Copy)]
struct Column {
    speed: f64,
    gain: f64,
    density: f64,
    /// Loss of pressure along the pipe [Pa/m].
    loss: f64,
    /// The most that a column at rest can hold by friction [Pa/m].
    hold: f64,
}

impl Spec {
    fn friction(&self, slump: f64, speed: f64) -> f64 {
        4.0 / self.line.bore * ((300.0 - slump) + (400.0 - slump) * speed)
    }

    /// Pressure at every pin, the tip last [Pa]. The end hose hangs, open.
    fn pressures(&self, slopes: &[f64], c: Column) -> Vec<f64> {
        let mut out = vec![0.0; slopes.len() + 1];
        let climb = |rise: f64| {
            if c.speed > 0.0 {
                c.loss + c.density * (c.gain + G * rise)
            } else {
                // At rest the wall carries what it can.
                (c.density * G * rise - c.hold).max(0.0)
            }
        };
        let mut p = (self.line.hose * climb(-1.0)).max(0.0);
        out[slopes.len()] = p;
        for (i, (s, slope)) in self.sections.iter().zip(slopes).enumerate().rev() {
            p = (p + s.length * climb(slope.sin())).max(0.0);
            out[i] = p;
        }
        out
    }

    /// Forces of the moving column on every freedom, beyond its weight.
    fn drag(&self, slopes: &[f64], shares: &[f64], p: &[f64], c: Column) -> Vec<f64> {
        let area = self.area();
        let mut out = vec![0.0; 3 * (PIECES * slopes.len() + 1)];
        for (i, s) in self.sections.iter().enumerate() {
            let along = turned([1.0, 0.0], slopes[i]);
            let next = slopes.get(i + 1).map_or([0.0, -1.0], |&a| turned([1.0, 0.0], a));
            // Friction along the straight, less the part that is only its weight.
            let rub = area * (p[i] - p[i + 1] - c.density * s.length * c.gain);
            // The turn at its end.
            let turn = area * (p[i + 1] + c.density * c.speed * c.speed);
            for k in 0..2 {
                for (cut, share) in shares.iter().enumerate() {
                    out[3 * (PIECES * i + cut) + k] += rub * share * along[k];
                }
                out[3 * PIECES * (i + 1) + k] += turn * (along[k] - next[k]);
            }
        }
        out
    }
}

impl Boom {
    /// A boom at rest in this pose.
    ///
    /// # Errors
    /// Sizes that make no boom, a joint outside its stops, or FrankenSim's own
    /// refusal, in words.
    pub fn new(spec: Spec, hands: &Hands) -> Result<Self, String> {
        spec.check()?;
        Self::fit(&spec, hands)?;
        let frame = spec.raise(&hands.joints, hands.full, hands.density)?;
        let mut boom = Self {
            drives: hands.joints.iter().map(|&q| Drive::still(q)).collect(),
            moves: frame.settled.clone(),
            frame,
            spec,
            gauges: Gauges::default(),
            flow: 0.0,
            turns: 0.0,
        };
        boom.read(0.0)?;
        Ok(boom)
    }

    fn fit(spec: &Spec, hands: &Hands) -> Result<(), String> {
        if hands.joints.len() != spec.sections.len() {
            return Err("There is one angle for each joint".into());
        }
        for (s, q) in spec.sections.iter().zip(&hands.joints) {
            if !(s.stops[0] - 1e-9..=s.stops[1] + 1e-9).contains(q) {
                return Err(format!("A joint cannot turn to {q} rad"));
            }
        }
        if !((0.0..=60.0).contains(&hands.strokes)
            && (1000.0..=3000.0).contains(&hands.density)
            && (0.0..=290.0).contains(&hands.slump))
        {
            return Err("Strokes, density or slump are out of range".into());
        }
        Ok(())
    }

    #[must_use]
    pub fn gauges(&self) -> &Gauges {
        &self.gauges
    }

    /// Builds the frame again where the joints are now. The boom stays where it
    /// is and keeps its speed; only what it would settle to has changed.
    fn follow(&mut self, hands: &Hands) -> Result<(), String> {
        let joints: Vec<f64> = self.drives.iter().map(|d| d.at).collect();
        let mut fresh = self.spec.raise(&joints, hands.full, hands.density)?;
        let n = self.moves.len();
        let mut speed = vec![0.0; n];
        for (s, shape) in self.frame.swings.iter().zip(self.frame.shapes.chunks_exact(n)) {
            for (v, phi) in speed.iter_mut().zip(shape) {
                *v += s.state.velocity_m_sqrt_kg_per_s * phi;
            }
        }
        for (s, shape) in fresh.swings.iter_mut().zip(fresh.shapes.chunks_exact(n)) {
            let (mut at, mut rate) = (0.0, 0.0);
            for d in 0..n {
                at += shape[d] * fresh.mass[d] * (self.moves[d] - fresh.settled[d]);
                rate += shape[d] * fresh.mass[d] * speed[d];
            }
            s.state = ModalAcousticState {
                displacement_m_sqrt_kg: at,
                velocity_m_sqrt_kg_per_s: rate,
            };
        }
        self.frame = fresh;
        Ok(())
    }

    /// Moves on by `seconds`, in even steps of [`DT`] at most.
    ///
    /// # Errors
    /// Hands out of range, or FrankenSim's own refusal, in words.
    pub fn step(&mut self, seconds: f64, hands: &Hands) -> Result<(), String> {
        if !(seconds.is_finite() && seconds >= 0.0) {
            return Err("Time must be zero or more".into());
        }
        Self::fit(&self.spec, hands)?;
        let steps = (seconds / DT - 1e-9).ceil().max(0.0) as usize;
        let dt = seconds / steps.max(1) as f64;
        let mut pressure = self.gauges.pressure;
        for _ in 0..steps {
            pressure = self.tick(dt, hands)?;
        }
        self.read(pressure)
    }

    fn tick(&mut self, dt: f64, hands: &Hands) -> Result<f64, String> {
        // The joints, halfway through the step and at its end.
        let mut half = Vec::with_capacity(self.drives.len());
        for ((d, s), &goal) in self.drives.iter_mut().zip(&self.spec.sections).zip(&hands.joints) {
            let gain = s.rate / JOINT_RISE;
            let limits = Limits {
                speed: s.rate,
                gain,
                jerk: 4.0 * gain / JOINT_RISE,
            };
            let jerk = d.jerk(d.towards(goal, limits), limits, Some(s.stops), dt);
            half.push(d.after(0.5 * dt, jerk));
            *d = d.after(dt, jerk);
        }
        let slopes = self.spec.slopes(&half.iter().map(|d| d.at).collect::<Vec<_>>(), false);
        let turning = self.spec.slopes(&half.iter().map(|d| d.speed).collect::<Vec<_>>(), true);
        let gaining = self.spec.slopes(&half.iter().map(|d| d.gain).collect::<Vec<_>>(), true);

        // The column: the rams push it, or friction and its own weight slow it.
        let beat = hands.strokes / 120.0;
        let ratio = (self.spec.line.ram / self.spec.line.bore).powi(2) * self.spec.line.stroke;
        self.turns += beat * dt;
        let pushed = if hands.full { ratio * beat * push(self.turns) } else { 0.0 };
        let long = self.spec.line.before + self.spec.sections.iter().map(|s| s.length).sum::<f64>();
        let rise: f64 = self.spec.sections.iter().zip(&slopes).map(|(s, a)| s.length * a.sin()).sum();
        let slowing = self.spec.friction(hands.slump, self.flow) / hands.density + G * rise / long;
        let flow = pushed.max(self.flow - slowing.max(0.0) * dt).max(0.0);
        let column = Column {
            speed: 0.5 * (flow + self.flow),
            gain: (flow - self.flow) / dt,
            density: hands.density,
            loss: self.spec.friction(hands.slump, 0.5 * (flow + self.flow)),
            hold: self.spec.friction(hands.slump, 0.0),
        };
        self.flow = flow;
        let (mut load, mut pressure) = (vec![0.0; self.moves.len()], 0.0);
        if hands.full {
            let p = self.spec.pressures(&slopes, column);
            load = self.spec.drag(&slopes, &self.frame.shares, &p, column);
            if column.speed > 0.0 {
                pressure = p[0] + self.spec.line.before * (column.loss + column.density * column.gain).max(0.0);
            } else {
                pressure = p[0];
            }
        }

        // The boom's inertia against the motion of its own joints.
        let mut pin = [0.0; 2];
        for i in 0..slopes.len() {
            let mut end = pin;
            for cut in 1..=PIECES {
                let arm = turned(self.spec.place(i, cut), slopes[i]);
                let spin = turning[i] * turning[i];
                end = [
                    pin[0] - gaining[i] * arm[1] - spin * arm[0],
                    pin[1] + gaining[i] * arm[0] - spin * arm[1],
                ];
                let node = PIECES * i + cut;
                for k in 0..2 {
                    load[3 * node + k] -= self.frame.mass[3 * node + k] * end[k];
                }
            }
            pin = end;
        }

        let n = self.moves.len();
        self.moves.copy_from_slice(&self.frame.settled);
        for (s, shape) in self.frame.swings.iter_mut().zip(self.frame.shapes.chunks_exact(n)) {
            let force = shape.iter().zip(&load).map(|(phi, f)| phi * f).sum();
            s.state = advance_exact_zoh(s.mode, s.state, force, dt);
            for (m, phi) in self.moves.iter_mut().zip(shape) {
                *m += s.state.displacement_m_sqrt_kg * phi;
            }
        }
        let now = self.spec.slopes(&self.drives.iter().map(|d| d.at).collect::<Vec<_>>(), false);
        let off = now.iter().zip(&self.frame.slopes).fold(0.0_f64, |m, (a, b)| m.max((a - b).abs()));
        #[allow(clippy::float_cmp)]
        if off > STALE || self.frame.full != hands.full || self.frame.density != hands.density {
            self.follow(hands)?;
        }
        Ok(pressure)
    }

    fn read(&mut self, pressure: f64) -> Result<(), String> {
        if self.moves.iter().any(|m| !m.is_finite()) {
            return Err("The boom has left the numbers".into());
        }
        let joints: Vec<f64> = self.drives.iter().map(|d| d.at).collect();
        let nodes = self.spec.nodes(&self.spec.slopes(&joints, false));
        let pins: Vec<[f64; 2]> = nodes
            .iter()
            .zip(self.moves.chunks_exact(3))
            .step_by(PIECES)
            .map(|(p, m)| [p[0] + m[0], p[1] + m[1]])
            .collect();
        let last = self.moves.len() - 3;
        self.gauges = Gauges {
            slopes: pins.windows(2).map(|w| (w[1][1] - w[0][1]).atan2(w[1][0] - w[0][0])).collect(),
            pins,
            joints,
            tip: [self.moves[last], self.moves[last + 1]],
            turns: self.turns,
            flow: self.flow,
            pressure,
            hertz: self.frame.swings[0].mode.angular_frequency_rad_s / (2.0 * PI),
        };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEG: f64 = PI / 180.0;

    fn line() -> Line {
        Line {
            bore: 0.125,
            before: 12.0,
            hose: 3.0,
            hose_kg_m: 14.0,
            ram: 0.23,
            stroke: 2.1,
        }
    }

    /// The 39 m boom of `src/models/pump-boom.ts`, its joints' stiffness rounded.
    fn boom39() -> Spec {
        let section = |length, plates: [f64; 3], body: [f64; 3], stops: [f64; 2], rate, sense, outline: &[[f64; 3]], stiff| Section {
            length,
            width: plates[0],
            web: plates[1],
            cover: plates[2],
            mass: body[0],
            centre: body[1],
            inertia: body[2],
            stops: stops.map(|a| a * DEG),
            rate,
            sense,
            outline: outline.to_vec(),
            stiff: vec![stiff, stiff],
        };
        Spec {
            pivot: [-0.69, 3.65],
            line: line(),
            sections: vec![
                section(9.7, [0.48, 0.007, 0.01], [2590.0, 5.67, 21800.0], [-2.0, 90.0], 0.0268, 1.0,
                    &[[0.0, -0.15, 0.22], [1.6, -0.152, 0.276], [4.2, -0.134, 0.346], [7.2, -0.129, 0.401], [7.5, 0.075, 0.404], [9.55, 0.07, 0.412]], 5e7),
                section(8.1, [0.39, 0.006, 0.008], [1500.0, 4.8, 7970.0], [4.9, 185.0], 0.0628, 1.0,
                    &[[0.55, 0.05, 0.48], [2.5, -0.027, 0.383], [5.5, -0.289, 0.121], [6.15, -0.345, -0.055], [7.65, -0.24, -0.06]], 1.5e7),
                section(8.2, [0.31, 0.005, 0.006], [985.0, 4.75, 5260.0], [6.5, 251.0], 0.0713, -1.0,
                    &[[0.5, -0.3, -0.02], [2.6, -0.236, 0.134], [5.6, -0.125, 0.225], [6.5, 0.075, 0.27], [7.8, 0.075, 0.33]], 6e6),
                section(8.3, [0.24, 0.004, 0.005], [520.0, 4.14, 2080.0], [3.9, 234.0], 0.0892, 1.0,
                    &[[0.45, 0.02, 0.3], [4.1, 0.015, 0.255], [7.1, -0.025, 0.155], [8.0, -0.06, 0.08]], 2e6),
            ],
        }
    }

    fn hands(joints: [f64; 4]) -> Hands {
        Hands {
            joints: joints.map(|a| a * DEG).to_vec(),
            strokes: 0.0,
            full: true,
            density: 2400.0,
            slump: 150.0,
        }
    }
    const LEVEL: [f64; 4] = [0.0, 180.0, 180.0, 180.0];
    /// Up, over and down: the working pose in `src/models/pump.ts`.
    const ARCHED: [f64; 4] = [76.0, 118.0, 216.0, 124.0];

    /// A plain steel box, clamped by a stiff joint, against the closed form for
    /// a cantilever: 3.516 sqrt(EI / m) / L^2.
    #[test]
    fn a_plain_box_rings_as_a_cantilever_does() {
        let long = 10.0;
        let mut one = Section {
            length: long,
            width: 0.3,
            web: 0.006,
            cover: 0.008,
            mass: 0.0,
            centre: 0.5 * long,
            inertia: 0.0,
            stops: [-0.1, 0.1],
            rate: 0.05,
            sense: 1.0,
            outline: vec![[0.0, -0.2, 0.2], [long, -0.2, 0.2]],
            stiff: vec![1e14, 1e14],
        };
        let [area, second] = plates(&one, 1.0);
        one.mass = 7850.0 * area * long;
        one.inertia = one.mass * long * long / 12.0;
        let spec = Spec {
            pivot: [0.0; 2],
            line: Line { hose: 1e-6, hose_kg_m: 1e-6, ..line() },
            sections: vec![one],
        };
        let still = Hands { joints: vec![0.0], full: false, ..hands(LEVEL) };
        let b = Boom::new(spec, &still).unwrap();
        let want = 3.516 / (2.0 * PI * long * long) * (STEEL * second / (7850.0 * area)).sqrt();
        println!("cantilever {:.4} Hz, closed form {want:.4}", b.gauges.hertz);
        assert!((b.gauges.hertz / want - 1.0).abs() < 0.02);
        // And it droops by m g L^4 / 8 E I.
        let droop = 7850.0 * area * G * long.powi(4) / (8.0 * STEEL * second);
        println!("droop {:.3} mm, closed form {:.3}", -1e3 * b.gauges.tip[1], 1e3 * droop);
        assert!((-b.gauges.tip[1] / droop - 1.0).abs() < 0.02);
    }

    /// Lumped or not, every section weighs, balances and turns as listed.
    #[test]
    fn the_lumps_keep_each_sections_mass() {
        for s in &boom39().sections {
            let m = lumps(s).unwrap();
            let sum = |p: i32| (0..=PIECES).map(|k| m[k] * (CUTS[k] * s.length).powi(p)).sum::<f64>();
            assert!((sum(0) / s.mass - 1.0).abs() < 1e-9);
            assert!((sum(1) / sum(0) / s.centre - 1.0).abs() < 1e-9);
            assert!(((sum(2) - sum(1) * sum(1) / sum(0)) / s.inertia - 1.0).abs() < 1e-8);
        }
    }

    /// Stretched out level the boom is at its softest. Its frequency is held
    /// against Rayleigh's quotient of its own droop, which needs no modes.
    #[test]
    fn the_whole_boom_rings_slowly() {
        let b = Boom::new(boom39(), &hands(LEVEL)).unwrap();
        let (mut top, mut bottom) = (0.0, 0.0);
        for (m, u) in b.frame.mass.chunks_exact(3).zip(b.frame.settled.chunks_exact(3)) {
            top += m[1] * -u[1];
            bottom += m[1] * (u[0] * u[0] + u[1] * u[1]);
        }
        let rayleigh = (G * top / bottom).sqrt() / (2.0 * PI);
        let up = Boom::new(boom39(), &hands(ARCHED)).unwrap();
        let dry = Boom::new(boom39(), &Hands { full: false, ..hands(LEVEL) }).unwrap();
        println!(
            "level {:.3} Hz (Rayleigh {rayleigh:.3}), droop {:.3} m; empty {:.3} Hz; arched {:.3} Hz, droop {:.3} m",
            b.gauges.hertz, -b.gauges.tip[1], dry.gauges.hertz, up.gauges.hertz, -up.gauges.tip[1]
        );
        assert!((b.gauges.hertz / rayleigh - 1.0).abs() < 0.03);
        assert!(dry.gauges.hertz > b.gauges.hertz && up.gauges.hertz > b.gauges.hertz);
        assert!((0.1..1.0).contains(&b.gauges.hertz));
    }

    /// All that the column does to the boom adds up to the pressure at its two
    /// ends and the change of its momentum.
    #[test]
    fn the_columns_forces_balance_its_momentum() {
        let spec = boom39();
        let slopes = [1.2, 0.3, -0.5, -1.3];
        let c = Column { speed: 2.0, gain: -3.0, density: 2400.0, loss: 26e3, hold: 5e3 };
        let p = [9e5, 6e5, 4e5, 2e5, 5e4];
        let shares = [0.04, 0.15, 0.235, 0.25, 0.225, 0.1];
        let f = spec.drag(&slopes, &shares, &p, c);
        let a = spec.area();
        for k in 0..2 {
            let sum: f64 = f.iter().skip(k).step_by(3).sum();
            let first = turned([1.0, 0.0], slopes[0])[k];
            let last = [0.0, -1.0][k];
            let mut want = a * (p[0] * first - p[4] * last) + a * c.density * c.speed * c.speed * (first - last);
            for (s, slope) in spec.sections.iter().zip(slopes) {
                want -= a * c.density * s.length * c.gain * turned([1.0, 0.0], slope)[k];
            }
            println!("axis {k}: {sum:.3} N against {want:.3}");
            assert!((sum - want).abs() < 1e-6 * want.abs().max(1.0));
        }
    }

    /// Pumping shakes the tip; once it stops the boom rings at its own
    /// frequency and dies away at the damping it was given.
    #[test]
    fn changeovers_shake_the_boom_and_it_rings_down() {
        let mut b = Boom::new(boom39(), &hands(LEVEL)).unwrap();
        let on = Hands { strokes: 20.0, ..hands(LEVEL) };
        let rest = b.gauges.tip[1];
        let (mut low, mut high, mut most) = (0.0_f64, 0.0_f64, 0.0_f64);
        for _ in 0..60 * 60 {
            b.step(1.0 / 60.0, &on).unwrap();
            let y = b.gauges.tip[1] - rest;
            (low, high) = (low.min(y), high.max(y));
            most = most.max(b.gauges.pressure);
        }
        println!("20 strokes a minute: tip moves {:.1} to {:.1} mm, {:.1} bar at the rams", 1e3 * low, 1e3 * high, 1e-5 * most);
        assert!(high - low > 0.005 && high - low < 2.0);
        assert!(most < 85e5, "more than the pump can give");
        // Ten turns of the pump: strokes come in pairs.
        assert!((b.gauges.turns - 10.0).abs() < 1e-6);

        let off = hands(LEVEL);
        for _ in 0..5 * 60 {
            b.step(1.0 / 60.0, &off).unwrap();
        }
        let period = 1.0 / b.gauges.hertz;
        let (mut last, mut tops, mut rises) = (0.0, Vec::new(), Vec::new());
        let mut top = 0.0_f64;
        for n in 0..(12.0 * period * 240.0) as usize {
            b.step(DT, &off).unwrap();
            let y = b.gauges.tip[1] - rest;
            top = top.max(y);
            if last < 0.0 && y >= 0.0 {
                rises.push((n as f64 - y / (y - last)) * DT);
                tops.push(top);
                top = 0.0;
            }
            last = y;
        }
        let whole = (rises[rises.len() - 1] - rises[1]) / (rises.len() - 2) as f64;
        let fall = (tops[2] / tops[tops.len() - 1]).ln() / (2.0 * PI * (tops.len() - 3) as f64);
        println!("rings every {whole:.4} s against {period:.4}; damping {fall:.4}");
        assert!((whole / period - 1.0).abs() < 0.01);
        assert!((fall / DAMPING - 1.0).abs() < 0.1);
    }

    /// After a move the boom comes to rest where one built there stands.
    #[test]
    fn a_moved_boom_settles_where_it_should() {
        let mut b = Boom::new(boom39(), &hands([30.0, 170.0, 185.0, 175.0])).unwrap();
        let goal = hands([10.0, 178.0, 190.0, 160.0]);
        let mut shake = 0.0_f64;
        for n in 0..120 * 60 {
            b.step(1.0 / 60.0, &goal).unwrap();
            if n < 20 * 60 {
                let there = b.spec.raise(&b.gauges.joints, true, 2400.0).unwrap().settled;
                shake = shake.max((b.gauges.tip[1] - there[there.len() - 2]).abs());
            }
        }
        let there = Boom::new(boom39(), &goal).unwrap();
        println!("tip {:?} against {:?}; the move shook it by {:.1} mm", b.gauges.pins[4], there.gauges.pins[4], 1e3 * shake);
        for k in 0..2 {
            assert!((b.gauges.pins[4][k] - there.gauges.pins[4][k]).abs() < 0.01);
        }
        assert!(shake > 0.002, "starting and stopping must shake it");
    }

    /// Wherever its joints stand, the search finds how the boom hangs, full or empty.
    /// In the first four poses the tip goes sideways and turns back as the weight comes on.
    #[test]
    fn it_finds_how_it_hangs_in_every_pose() {
        let spec = boom39();
        let mut poses = vec![
            [53.22, 18.77, 153.16, 173.77],
            [79.03, 42.80, 164.02, 63.91],
            [11.74, 159.81, 63.59, 164.75],
            [11.16, 153.80, 209.70, 142.80],
        ];
        for k in 0..256_usize {
            poses.push(core::array::from_fn(|i| {
                let [low, high] = spec.sections[i].stops.map(f64::to_degrees);
                low + (high - low) * [0.04, 0.35, 0.65, 0.96][k >> (2 * i) & 3]
            }));
        }
        let mut deepest = 0.0_f64;
        for pose in &poses {
            for full in [false, true] {
                let hung = spec
                    .raise(&pose.map(|a| a * DEG), full, 2400.0)
                    .unwrap_or_else(|e| panic!("{pose:?}, full: {full}: {e}"));
                deepest = deepest.min(hung.settled[hung.settled.len() - 2]);
            }
        }
        println!("{} poses; the tip sinks by up to {:.2} m", poses.len(), -deepest);
    }

    #[test]
    fn it_refuses_what_it_cannot_do() {
        assert!(Boom::new(boom39(), &hands([100.0, 180.0, 180.0, 180.0])).is_err());
        let mut thin = boom39();
        thin.sections[1].cover = 0.3;
        assert!(Boom::new(thin, &hands(LEVEL)).is_err());
        let mut b = Boom::new(boom39(), &hands(LEVEL)).unwrap();
        assert!(b.step(0.1, &Hands { strokes: -1.0, ..hands(LEVEL) }).is_err());
        assert!(b.step(f64::NAN, &hands(LEVEL)).is_err());
    }

    #[test]
    fn it_steps_fast_enough() {
        let mut b = Boom::new(boom39(), &hands(LEVEL)).unwrap();
        let on = Hands { strokes: 20.0, ..hands(ARCHED) };
        let start = std::time::Instant::now();
        for _ in 0..30 * 60 {
            b.step(1.0 / 60.0, &on).unwrap();
        }
        println!("{:.0} steps a second while it moves", 30.0 * 240.0 / start.elapsed().as_secs_f64());
    }
}
