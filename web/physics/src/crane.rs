//! A load on the hook of a tower crane.
//!
//! The rope, the hook block and the load are four bodies in one `fs_mbd` tree:
//! the falls lean along the jib and across it, they stretch, and the load turns
//! on its swivel. FrankenSim steps that tree under a trolley that moves as the
//! drives move it, so the swing, the way it changes as rope runs in and out,
//! and the throw outwards when the crane slews all come from its equations.
//!
//! Ours: the drives, which follow the operator's levers with limited
//! acceleration and jerk, the spring of the rope, the drag of the air, the
//! ground under the load, and the operator. The operator lifts before going
//! sideways and lowers after it, and knows two tricks. A change of speed that
//! lasts whole swings of the load leaves it hanging still: exactly so for the
//! trolley, and not quite for the jib, whose push turns with it. What swing is
//! left the operator takes out by following the load with the trolley and the jib.
//!
//! What this leaves out: the give of the jib and the mast, the separate swing
//! of the load under the hook block, and the pull of the load on the drives.
//!
//! Metres, `y` up, the jib along `+z` at slew 0 and turning towards `+x`, as in
//! `src/models/crane.ts`.
//!
//! Sources:
//! - Speeds: Potain MDT 139 data sheet, 33 LVF 15 hoist, 6 DVF 4 trolley and
//!   RVF 152 slewing,
//!   <https://storage.bigge.com/webstorage/crane-charts/MDT139-Data-Sheet-Imperial-ASCE.pdf>.
//! - Slewing takes 5 to 10 s to reach full speed (FEM guideline): Stolzner et al.
//!   (TU Munich, 2020), <https://mediatum.ub.tum.de/doc/1554045/0244077514143.pdf>.
//! - Rope: Casar Starlift, modulus 1.10e5 N/mm^2 and metallic area 0.513 d^2,
//!   <https://f.hubspotusercontent10.net/hubfs/20560760/Casar-Crane-Catalog.pdf>.
//! - Sizes and masses: `src/models/crane-size.ts`.

use crate::drive::{Drive, Limits};
use fs_ga::{Mat3, Se3, So3, So3Tangent, Twist, Vec3, Wrench};
use fs_mbd::articulated::motion::FreeFloatingMotionLoads;
use fs_mbd::articulated::motion::prescribed::{
    PrescribedBaseMotionState, PrescribedBasePath, step_prescribed_base_with_effort,
};
use fs_mbd::articulated::{ArticulatedModel, BaseState, JointModel, Link, SpatialInertia};

const G: f64 = 9.806_65;
/// One step [s].
pub const DT: f64 = 1.0 / 480.0;

/// The trolley's sheaves over the foundation [m].
pub const SHEAVES_Y: f64 = 0.32 + 3.33 + 25.0 + 2.0 + 2.27 - 0.42;
/// Where the trolley may go, and how far the hook hangs below its sheaves [m].
pub const REACH: [f64; 2] = [3.62, 50.0];
pub const HOIST: [f64; 2] = [2.48, SHEAVES_Y - 0.25];

/// Two falls of 12 mm rope [kg/m] each. The hook's saddle hangs this far under
/// the block's sheaves [m].
const FALLS: f64 = 2.0;
const ROPE_KG_M: f64 = 0.59;
const HOOK_DROP: f64 = 0.93;
/// Rope off the drum when the block is up at the trolley [m]: from the drum out
/// to the load-measuring sheave, back to the foot, and along the jib to its nose.
const ROPE_ALOFT: f64 = (10.15 - 1.35) + (10.15 - 2.02) + (51.05 - 2.02);
/// Stiffness of the rope's steel [N].
const ROPE_EA: f64 = 1.10e11 * 0.513 * 0.012 * 0.012;
/// Share of critical damping in the rope as the load bounces on it. An assumption.
const ROPE_LOSS: f64 = 0.02;

/// The block and hook, of which this much turns with the load [kg].
const BLOCK_KG: f64 = 130.0;
const HOOK_KG: f64 = 20.0;
const BUCKET_KG: f64 = 270.0;
const CONCRETE_KG: f64 = 2_400.0;
const REBAR_KG: f64 = 912.0;
/// Friction in the swivel [N m], met in full above this rate [rad/s]. Assumptions.
const SWIVEL: f64 = 3.0;
const SWIVEL_RATE: f64 = 0.01;

/// Air at 15 C [kg/m^3], and drag area: drag coefficient times frontal area
/// [m^2]. A 1.4 by 1.6 m drum at 0.8, a bundle of bars, the block alone, and the
/// falls at 1.2 for each metre. The coefficients are ordinary values for a short
/// cylinder and a rope.
const AIR: f64 = 1.225;
const BUCKET_DRAG: f64 = 0.8 * 1.4 * 1.6;
const REBAR_DRAG: f64 = 1.1;
const BLOCK_DRAG: f64 = 0.25;
const ROPE_DRAG: f64 = 1.2 * 0.012 * FALLS;

/// The ground, or whatever the load is set down on: stiffness [N/m], share of
/// critical damping, friction. Assumptions.
const GROUND: f64 = 1.5e6;
const GROUND_LOSS: f64 = 0.5;
const GROUND_GRIP: f64 = 0.6;

/// 0.8 rpm, reached in 8 s. The jerk is an assumption.
pub const SLEW: Limits = Limits {
    speed: 0.0838,
    gain: 0.0838 / 8.0,
    jerk: 0.02,
};
/// 328 ft/min. Acceleration and jerk are assumptions.
pub const TROLLEY: Limits = Limits {
    speed: 1.67,
    gain: 0.35,
    jerk: 0.7,
};
/// The hoist's speed follows its load, see [`hoist_speed`]. Acceleration and
/// jerk are assumptions.
const HOISTING: Limits = Limits {
    speed: 1.6,
    gain: 0.35,
    jerk: 0.7,
};

/// How fast the winch lifts this load on two falls [kg], [m/s].
fn hoist_speed(load: f64) -> f64 {
    const TABLE: [[f64; 2]; 4] = [
        [544.0, 1.600],
        [1_542.0, 1.123],
        [2_268.0, 0.782],
        [2_994.0, 0.599],
    ];
    if load <= TABLE[0][0] {
        return TABLE[0][1];
    }
    for pair in TABLE.windows(2) {
        let ([a, va], [b, vb]) = (pair[0], pair[1]);
        if load <= b {
            return va + (vb - va) * (load - a) / (b - a);
        }
    }
    TABLE[3][1]
}

/// What hangs on the hook. The bucket holds a cubic metre; `fill` is its share.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Load {
    Nothing,
    Bucket { fill: f64 },
    Rebar,
}

/// The operator's three levers: the speed each drive is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Levers {
    /// Towards `+x` [rad/s].
    pub slew: f64,
    /// Outwards [m/s].
    pub trolley: f64,
    /// Downwards [m/s].
    pub hoist: f64,
}

/// Where the operator is asked to bring the hook.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Goal {
    pub slew: f64,
    pub reach: f64,
    pub hoist: f64,
}

/// What the page reads.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gauges {
    pub slew: f64,
    pub reach: f64,
    /// Hook below the trolley's sheaves by the rope that is off the drum [m].
    pub hoist: f64,
    /// Hook below the trolley's sheaves along the falls as they are, stretched [m].
    pub hang: f64,
    /// How far the hook hangs from under the trolley: out along the jib, and
    /// across it towards the jib's `+x` [m].
    pub swing_out: f64,
    pub swing_side: f64,
    /// Turn of the load on its swivel [rad].
    pub turn: f64,
    /// Pull in the rope [N].
    pub pull: f64,
    /// Load on whatever the bucket stands on [N].
    pub footing: f64,
}

/// One drive's part of a move: up to speed, on, and down again in the same time.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Trip {
    speed: f64,
    up: f64,
    on: f64,
}

impl Trip {
    /// `swing` is the time that the drive speeds up in, or as many times that as it needs.
    fn new(way: f64, limits: Limits, swing: f64) -> Self {
        let mut up = swing;
        for n in 1..50 {
            up = f64::from(n) * swing;
            if (way.abs() / up).min(limits.speed) / up <= 0.9 * limits.gain {
                break;
            }
        }
        if way == 0.0 {
            return Self { speed: 0.0, up, on: -2.0 * up };
        }
        let speed = (way.abs() / up).min(limits.speed);
        Self {
            speed: speed * way.signum(),
            up,
            on: way.abs() / speed - up,
        }
    }
    fn end(&self) -> f64 {
        2.0 * self.up + self.on
    }
    fn lever(&self, t: f64) -> f64 {
        self.speed * (t / self.up).min((self.end() - t) / self.up).clamp(0.0, 1.0)
    }
}

struct Plan {
    goal: Goal,
    trips: [Trip; 3],
    starts: [f64; 3],
    time: f64,
}
/// The operator lets a swing be once it is smaller than this [m], and follows a
/// larger one hard enough to damp it by this share of critical. Assumptions.
const CALM: f64 = 0.06;
const FOLLOW: f64 = 0.25;

pub struct Crane {
    model: ArticulatedModel,
    state: PrescribedBaseMotionState,
    drives: [Drive; 3],
    load: Load,
    /// Rope off the drum when the tree's rope was last weighed [m].
    weighed: f64,
    plan: Option<Plan>,
    gauges: Gauges,
    /// Wind at the load along `+x` and `+z` [m/s].
    pub wind: [f64; 2],
    /// Height of what is under the load [m].
    pub ground: f64,
    /// Scales the air's density. One, except in tests.
    air: f64,
}

/// Links in order; each has one joint of the same number.
const ALONG: usize = 0;
const ACROSS: usize = 1;
const BLOCK: usize = 2;
const LOAD: usize = 3;
const LINKS: usize = 4;

fn boxed(mass: f64, y: f64, about: [f64; 3]) -> (f64, f64, [f64; 3]) {
    (mass, y, about)
}

/// Bodies on one upright axis, joined: mass, height and own inertia of each.
fn joined(parts: &[(f64, f64, [f64; 3])]) -> Result<SpatialInertia, String> {
    let mass: f64 = parts.iter().map(|p| p.0).sum();
    let y = parts.iter().map(|p| p.0 * p.1).sum::<f64>() / mass;
    let mut about = [0.0; 3];
    for (m, at, own) in parts {
        let off = m * (at - y) * (at - y);
        about[0] += own[0] + off;
        about[1] += own[1];
        about[2] += own[2] + off;
    }
    SpatialInertia::new(
        mass,
        Vec3::new(0.0, y, 0.0),
        Mat3 {
            m: [about[0], 0.0, 0.0, 0.0, about[1], 0.0, 0.0, 0.0, about[2]],
        },
    )
    .map_err(|e| e.to_string())
}

/// An upright cylinder.
fn cylinder(mass: f64, y: f64, radius: f64, high: f64) -> (f64, f64, [f64; 3]) {
    let across = mass * (radius * radius / 4.0 + high * high / 12.0);
    boxed(mass, y, [across, 0.5 * mass * radius * radius, across])
}

impl Load {
    /// Heights are from the hook's saddle. The bucket's own middle and that of
    /// its concrete are assumptions from its drawn outline.
    fn inertia(self) -> Result<SpatialInertia, String> {
        let hook = cylinder(HOOK_KG, -0.05, 0.08, 0.25);
        match self {
            Self::Nothing => joined(&[hook]),
            Self::Bucket { fill } => {
                if !(0.0..=1.0).contains(&fill) {
                    return Err("The bucket's fill runs from 0 to 1".into());
                }
                let high = 1.5 * fill.max(0.05);
                joined(&[
                    hook,
                    cylinder(BUCKET_KG, -1.45, 0.7, 1.6),
                    cylinder(fill * CONCRETE_KG, -2.2 + 0.55 * high, 0.55, high),
                ])
            }
            Self::Rebar => {
                let long = REBAR_KG * 6.0 * 6.0 / 12.0;
                joined(&[hook, boxed(REBAR_KG, -2.05, [long, long, 8.0])])
            }
        }
    }
    /// Lowest point below the saddle [m].
    fn drop(self) -> f64 {
        match self {
            Self::Nothing => 0.25,
            Self::Bucket { .. } => 2.35,
            Self::Rebar => 2.2,
        }
    }
    fn drag(self) -> f64 {
        BLOCK_DRAG
            + match self {
                Self::Nothing => 0.0,
                Self::Bucket { .. } => BUCKET_DRAG,
                Self::Rebar => REBAR_DRAG,
            }
    }
}

/// The falls as a rod that hangs from the trolley.
fn falls(hoist: f64) -> Result<SpatialInertia, String> {
    let long = hoist - HOOK_DROP;
    let mass = FALLS * ROPE_KG_M * long;
    joined(&[boxed(
        mass,
        -0.5 * long,
        [mass * long * long / 12.0, mass * 0.02, mass * long * long / 12.0],
    )])
}

/// The trolley's frame: place, motion and acceleration from the drives.
fn trolley(slew: Drive, reach: Drive) -> Result<BaseState, String> {
    let word = |e: fs_ga::GaError| e.to_string();
    let turned = So3::exp(So3Tangent::new(Vec3::new(0.0, slew.at, 0.0))).map_err(word)?;
    let (s, c) = slew.at.sin_cos();
    let pose = Se3::from_parts(turned, Vec3::new(reach.at * s, SHEAVES_Y, reach.at * c)).map_err(word)?;
    Ok(BaseState::prescribed(
        pose,
        Twist::new(
            Vec3::new(0.0, slew.speed, 0.0),
            Vec3::new(reach.at * slew.speed, 0.0, reach.speed),
        ),
        Twist::new(
            Vec3::new(0.0, slew.gain, 0.0),
            Vec3::new(
                reach.at * slew.gain + reach.speed * slew.speed,
                0.0,
                reach.gain,
            ),
        ),
    ))
}

/// Where a point `s` metres down the falls is in the trolley's frame, and how
/// it moves with the lean along, the lean across and `s` itself.
fn point(along: f64, across: f64, s: f64) -> ([f64; 3], [[f64; 3]; 3]) {
    let (sa, ca) = along.sin_cos();
    let (sb, cb) = across.sin_cos();
    (
        [s * sb, -s * ca * cb, -s * sa * cb],
        [
            [0.0, s * sa * cb, -s * ca * cb],
            [s * cb, s * ca * sb, s * sa * sb],
            [sb, -ca * cb, -sa * cb],
        ],
    )
}

/// Pull of the rope on the hook for this much stretch of the falls [N].
fn tension(paid: f64, stretch: f64, rate: f64, mass: f64) -> f64 {
    let stiff = FALLS * FALLS * ROPE_EA / (ROPE_ALOFT + FALLS * (paid - HOOK_DROP));
    (stiff * stretch + 2.0 * ROPE_LOSS * (stiff * mass).sqrt() * rate).max(0.0)
}

impl Crane {
    /// A crane at rest with its load hanging straight down.
    ///
    /// # Errors
    /// A place out of the crane's reach, or FrankenSim's own refusal, in words.
    pub fn new(at: Goal, load: Load) -> Result<Self, String> {
        if !(at.slew.is_finite()
            && (REACH[0]..=REACH[1]).contains(&at.reach)
            && (HOIST[0]..=HOIST[1]).contains(&at.hoist))
        {
            return Err("The hook cannot go there".into());
        }
        let word = |e: fs_mbd::articulated::ArticulatedError| e.to_string();
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        // The first lean has no body of its own; a kilogram at the sheaves stands for its pin.
        let pin = joined(&[boxed(1.0, 0.0, [0.01, 0.01, 0.01])])?;
        let block = joined(&[cylinder(BLOCK_KG - HOOK_KG, 0.6, 0.2, 0.7)])?;
        let model = ArticulatedModel::new(vec![
            Link::new("lean along", None, Se3::identity(), JointModel::revolute(x, None).map_err(word)?, pin),
            Link::new("falls", Some(ALONG), Se3::identity(), JointModel::revolute(z, None).map_err(word)?, falls(at.hoist)?),
            Link::new(
                "block",
                Some(ACROSS),
                Se3::identity(),
                JointModel::prismatic(Vec3::new(0.0, -1.0, 0.0), None).map_err(word)?,
                block,
            ),
            Link::new("load", Some(BLOCK), Se3::identity(), JointModel::revolute(y, None).map_err(word)?, load.inertia()?),
        ])
        .map_err(word)?;
        let drives = [at.slew, at.reach, at.hoist].map(Drive::still);
        let mut crane = Self {
            state: PrescribedBaseMotionState {
                time_s: 0.0,
                base: trolley(drives[0], drives[1])?,
                joint_position: vec![0.0, 0.0, at.hoist, 0.0],
                joint_velocity: vec![0.0; LINKS],
            },
            model,
            drives,
            load,
            weighed: at.hoist,
            plan: None,
            gauges: Gauges::default(),
            wind: [0.0; 2],
            ground: f64::NEG_INFINITY,
            air: 1.0,
        };
        let mass = crane.hung_kg();
        crane.state.joint_position[BLOCK] += mass * G / tension(at.hoist, 1.0, 0.0, mass);
        crane.read(mass * G, 0.0);
        Ok(crane)
    }

    /// Block, hook and load [kg].
    #[must_use]
    pub fn hung_kg(&self) -> f64 {
        self.model.links()[BLOCK].inertia().mass() + self.model.links()[LOAD].inertia().mass()
    }

    #[must_use]
    pub fn gauges(&self) -> &Gauges {
        &self.gauges
    }

    /// Seconds for one swing of the load from the trolley with this much rope
    /// off the drum, as a rigid pendulum.
    #[must_use]
    pub fn period(&self, hoist: f64) -> f64 {
        let (mut first, mut second) = (0.0, 0.0);
        for (link, down) in [(BLOCK, hoist), (LOAD, hoist)] {
            let i = self.model.links()[link].inertia();
            let s = down - i.center_of_mass().y;
            first += i.mass() * s;
            second += i.mass() * s * s + i.inertia_com().m[0];
        }
        let long = hoist - HOOK_DROP;
        let rope = FALLS * ROPE_KG_M * long;
        first += 0.5 * rope * long;
        second += rope * long * long / 3.0;
        core::f64::consts::TAU * (second / (G * first)).sqrt()
    }

    /// Hangs another load, or changes what is in the bucket.
    ///
    /// # Errors
    /// A fill outside 0 to 1.
    pub fn carry(&mut self, load: Load) -> Result<(), String> {
        if load != self.load {
            self.model
                .set_link_inertia(LOAD, load.inertia()?)
                .map_err(|e| e.to_string())?;
            self.load = load;
        }
        Ok(())
    }

    /// Where the load swings against where it would hang in this wind, across the
    /// jib and along it [m], and how fast [m/s].
    fn sway(&self) -> [[f64; 2]; 2] {
        let (q, v) = (&self.state.joint_position, &self.state.joint_velocity);
        let (p, d) = point(q[ALONG], q[ACROSS], q[BLOCK]);
        let rate = [0, 2].map(|k: usize| d[0][k] * v[ALONG] + d[1][k] * v[ACROSS] + d[2][k] * v[BLOCK]);
        let (sin, cos) = self.drives[0].at.sin_cos();
        let blow = [
            self.wind[0] * cos - self.wind[1] * sin,
            self.wind[0] * sin + self.wind[1] * cos,
        ];
        let push = 0.5 * AIR * self.air * self.load.drag() * blow[0].hypot(blow[1]);
        let lean = push * q[BLOCK] / (self.hung_kg() * G);
        [[p[0] - lean * blow[0], p[2] - lean * blow[1]], rate]
    }

    /// Hands the levers to the operator, who brings the hook to `goal`.
    ///
    /// # Errors
    /// A place out of the crane's reach.
    pub fn send(&mut self, goal: Goal) -> Result<(), String> {
        if !(goal.slew.is_finite()
            && (REACH[0]..=REACH[1]).contains(&goal.reach)
            && (HOIST[0]..=HOIST[1]).contains(&goal.hoist))
        {
            return Err("The hook cannot go there".into());
        }
        let [slew, reach, hoist] = self.drives.map(|d| d.at);
        // Sideways moves are made on the shorter rope, whose swing they are timed to.
        let swing = self.period(hoist.min(goal.hoist));
        let winch = Limits {
            speed: hoist_speed(self.hung_kg()),
            ..HOISTING
        };
        let start = 0.85 * winch.gain;
        let brisk = (winch.speed / start).min(((goal.hoist - hoist).abs() / start).sqrt()).max(0.5);
        let trips = [
            Trip::new(goal.slew - slew, SLEW, swing),
            Trip::new(goal.reach - reach, TROLLEY, swing),
            Trip::new(goal.hoist - hoist, winch, brisk),
        ];
        let starts = if goal.hoist < hoist {
            [trips[2].end(), trips[2].end(), 0.0]
        } else {
            [0.0, 0.0, trips[0].end().max(trips[1].end())]
        };
        self.plan = Some(Plan {
            goal,
            trips,
            starts,
            time: 0.0,
        });
        Ok(())
    }

    /// Whether the operator has brought the hook where it was sent.
    #[must_use]
    pub fn arrived(&self) -> bool {
        self.plan.is_none()
    }

    /// The operator's hands: the plan, and a light touch at the end of it.
    fn levers(&mut self, dt: f64) -> Levers {
        let [place, rate] = self.sway();
        let pace = core::f64::consts::TAU / self.period(self.drives[2].at);
        let size = place[0]
            .hypot(place[1])
            .hypot(rate[0].hypot(rate[1]) / pace);
        let Some(plan) = &mut self.plan else {
            return Levers::default();
        };
        plan.time += dt;
        let off = [plan.goal.slew, plan.goal.reach, plan.goal.hoist];
        let near = [2e-4, 5e-3, 5e-3];
        let swings = size > CALM;
        let mut done = !swings;
        let follow = 2.0 * FOLLOW * pace;
        let chase = [follow * place[0] / self.drives[1].at, follow * place[1], 0.0];
        let [slew, trolley, hoist] = core::array::from_fn(|k| {
            let (trip, t) = (&plan.trips[k], plan.time - plan.starts[k]);
            if t < trip.end() {
                done = false;
                return trip.lever(t);
            }
            let left = off[k] - self.drives[k].at;
            done &= left.abs() < near[k] && self.drives[k].speed.abs() < near[k];
            let home = if left.abs() < near[k] { 0.0 } else { 0.4 * left };
            home + if swings { chase[k] } else { 0.0 }
        });
        if done {
            self.plan = None;
        }
        Levers { slew, trolley, hoist }
    }

    /// Moves on by `seconds`, in even steps of [`DT`] at most. Without levers
    /// the operator works to the last goal, or holds still.
    ///
    /// # Errors
    /// A lever or a time that is not a number, or FrankenSim's own refusal.
    pub fn step(&mut self, seconds: f64, levers: Option<Levers>) -> Result<(), String> {
        if !(seconds.is_finite() && seconds >= 0.0) {
            return Err("Time must be zero or more".into());
        }
        if levers.is_some_and(|l| !(l.slew.is_finite() && l.trolley.is_finite() && l.hoist.is_finite())) {
            return Err("A lever must be a number".into());
        }
        if levers.is_some() {
            self.plan = None;
        }
        let steps = (seconds / DT - 1e-9).ceil().max(0.0) as usize;
        let dt = seconds / steps.max(1) as f64;
        for _ in 0..steps {
            let hands = levers.unwrap_or_else(|| self.levers(dt));
            self.tick(dt, hands)?;
        }
        Ok(())
    }

    fn tick(&mut self, dt: f64, hands: Levers) -> Result<(), String> {
        let mass = self.hung_kg();
        let winch = Limits {
            speed: hoist_speed(mass),
            ..HOISTING
        };
        let from = self.drives;
        let jerks = [
            from[0].jerk(hands.slew, SLEW, None, dt),
            from[1].jerk(hands.trolley, TROLLEY, Some(REACH), dt),
            from[2].jerk(hands.hoist, winch, Some(HOIST), dt),
        ];
        let after = |t: f64| [0, 1, 2].map(|k: usize| from[k].after(t, jerks[k]));
        let (half, end) = (after(0.5 * dt), after(dt));
        if (from[2].at - self.weighed).abs() > 0.01 {
            self.model
                .set_link_inertia(ACROSS, falls(from[2].at)?)
                .map_err(|e| e.to_string())?;
            self.weighed = from[2].at;
        }
        let centre = -self.model.links()[LOAD].inertia().center_of_mass().y;
        let drop = self.load.drop();
        let drag = 0.5 * AIR * self.air * self.load.drag();
        let rope_drag = 0.5 * AIR * self.air * ROPE_DRAG;
        let (wind, ground) = (self.wind, self.ground);
        let ground_loss = 2.0 * GROUND_LOSS * (GROUND * mass).sqrt();
        let (mut pull, mut footing) = (0.0, 0.0);
        let still = [Wrench::default(); LINKS];
        let idle = [0.0; LINKS];
        let done = step_prescribed_base_with_effort(
            &self.model,
            &self.state,
            PrescribedBasePath {
                midpoint: trolley(half[0], half[1])?,
                endpoint: trolley(end[0], end[1])?,
            },
            FreeFloatingMotionLoads {
                generalized_force: &idle,
                external_body_wrench: &still,
                gravity_world: Vec3::new(0.0, -G, 0.0),
            },
            dt,
            |elapsed, s, effort| {
                let [slew, reach, hoist] = if elapsed > 0.0 { half } else { from };
                let (q, v) = (&s.joint_position, &s.joint_velocity);
                let (sin, cos) = slew.at.sin_cos();
                // The wind as the jib sees it.
                let blow = [wind[0] * cos - wind[1] * sin, wind[0] * sin + wind[1] * cos];
                // Place, and speed over the ground, of a point down the falls.
                let seen = |down: f64, runs: bool| {
                    let (p, d) = point(q[ALONG], q[ACROSS], down);
                    let out = if runs { v[BLOCK] } else { 0.0 };
                    let own = [0, 1, 2].map(|k| d[0][k] * v[ALONG] + d[1][k] * v[ACROSS] + d[2][k] * out);
                    let over = [
                        own[0] + slew.speed * (reach.at + p[2]),
                        own[1],
                        own[2] + reach.speed - slew.speed * p[0],
                    ];
                    (p, d, over)
                };
                let mut press = |d: &[[f64; 3]; 3], force: [f64; 3], runs: bool| {
                    let along = |k: usize| d[k][0] * force[0] + d[k][1] * force[1] + d[k][2] * force[2];
                    effort[ALONG] += along(0);
                    effort[ACROSS] += along(1);
                    if runs {
                        effort[BLOCK] += along(2);
                    }
                };
                let air = |over: [f64; 3], area: f64| {
                    let past = [blow[0] - over[0], -over[1], blow[1] - over[2]];
                    let fast = (past[0] * past[0] + past[1] * past[1] + past[2] * past[2]).sqrt();
                    past.map(|u| area * fast * u)
                };
                let (_, d, over) = seen(q[BLOCK] + centre, true);
                press(&d, air(over, drag), true);
                let long = q[BLOCK] - HOOK_DROP;
                let (_, d, over) = seen(0.5 * long, false);
                press(&d, air(over, rope_drag * long), false);

                let (p, d, over) = seen(q[BLOCK] + drop, true);
                let deep = ground - (SHEAVES_Y + p[1]);
                footing = 0.0;
                if deep > 0.0 {
                    footing = (GROUND * deep - ground_loss * over[1]).max(0.0);
                    let slide = over[0].hypot(over[2]);
                    let grip = -GROUND_GRIP * footing / slide.max(0.05);
                    press(&d, [grip * over[0], footing, grip * over[2]], true);
                }

                pull = tension(hoist.at, q[BLOCK] - hoist.at, v[BLOCK] - hoist.speed, mass);
                effort[BLOCK] -= pull;
                effort[LOAD] -= SWIVEL * (v[LOAD] / SWIVEL_RATE).clamp(-1.0, 1.0);
                Ok(())
            },
            || false,
        )
        .map_err(|e| e.to_string())?;
        self.state = done.state_after;
        self.drives = end;
        if self.state.joint_position[ALONG].hypot(self.state.joint_position[ACROSS]) > 1.2 {
            return Err("The load has swung up to the jib".into());
        }
        self.read(pull, footing);
        Ok(())
    }

    fn read(&mut self, pull: f64, footing: f64) {
        let q = &self.state.joint_position;
        let (p, _) = point(q[ALONG], q[ACROSS], q[BLOCK]);
        self.gauges = Gauges {
            slew: self.drives[0].at,
            reach: self.drives[1].at,
            hoist: self.drives[2].at,
            hang: q[BLOCK],
            swing_out: p[2],
            swing_side: p[0],
            turn: q[LOAD],
            pull: pull / FALLS,
            footing,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: Load = Load::Bucket { fill: 1.0 };
    const HERE: Goal = Goal {
        slew: 0.0,
        reach: 25.0,
        hoist: 25.0,
    };

    /// Runs with the levers as given, calling `see` after every sixtieth of a second.
    fn run(c: &mut Crane, seconds: f64, levers: Option<Levers>, mut see: impl FnMut(f64, &Gauges)) {
        for n in 0..(seconds * 60.0).round() as usize {
            c.step(1.0 / 60.0, levers).unwrap();
            see(n as f64 / 60.0, c.gauges());
        }
    }

    /// Times where a wave rises through zero.
    #[derive(Default)]
    struct Rises {
        last: Option<(f64, f64)>,
        at: Vec<f64>,
    }
    impl Rises {
        fn see(&mut self, t: f64, v: f64) {
            if let Some((t0, v0)) = self.last {
                if v0 < 0.0 && v >= 0.0 {
                    self.at.push(t0 + (t - t0) * v0 / (v0 - v));
                }
            }
            self.last = Some((t, v));
        }
        fn period(&self) -> f64 {
            (self.at[self.at.len() - 1] - self.at[0]) / (self.at.len() - 1) as f64
        }
    }

    /// A small swing keeps the time of a rigid pendulum with the rope's weight in it.
    #[test]
    fn the_load_swings_in_a_pendulums_time() {
        for hoist in [5.0, 25.0] {
            let mut c = Crane::new(Goal { hoist, ..HERE }, FULL).unwrap();
            c.state.joint_position[ALONG] = 0.02;
            let hang = c.gauges.hang;
            let want = c.period(hang);
            let mut out = Rises::default();
            run(&mut c, 12.0 * want, Some(Levers::default()), |t, g| out.see(t, g.swing_out));
            println!("{hoist} m of rope: {:.4} s a swing against {want:.4}", out.period());
            assert!((out.period() / want - 1.0).abs() < 2e-3);
        }
    }

    /// The load bounces on the rope at sqrt(k / m).
    #[test]
    fn the_load_bounces_on_its_rope() {
        let mut c = Crane::new(HERE, FULL).unwrap();
        let level = c.gauges.hang;
        c.state.joint_velocity[BLOCK] = 0.05;
        let stiff = tension(25.0, 1.0, 0.0, c.hung_kg());
        let want = core::f64::consts::TAU / (stiff / c.hung_kg()).sqrt();
        let mut up = Rises::default();
        for n in 0..3 * 480 {
            c.step(DT, Some(Levers::default())).unwrap();
            up.see(n as f64 * DT, c.gauges.hang - level);
        }
        println!("stretch {:.1} mm; bounce {:.4} s against {want:.4}", 1e3 * (level - 25.0), up.period());
        assert!((up.period() / want - 1.0).abs() < 5e-3);
    }

    /// The trick: a run up to speed that lasts one swing leaves the load still.
    /// The same speed with the lever thrown over does not.
    #[test]
    fn an_operator_who_counts_the_swing_stops_it() {
        let last = |c: &mut Crane| {
            let mut most = 0.0_f64;
            run(c, 25.0, Some(Levers::default()), |_, g| most = most.max(g.swing_out.hypot(g.swing_side)));
            most
        };
        let mut quick = Crane::new(HERE, FULL).unwrap();
        run(&mut quick, 6.0, Some(Levers { trolley: 1.5, ..Levers::default() }), |_, _| {});
        let thrown = last(&mut quick);

        let mut calm = Crane::new(HERE, FULL).unwrap();
        let goal = Goal { reach: 45.0, ..HERE };
        calm.send(goal).unwrap();
        let (mut most, mut time) = (0.0_f64, 0.0);
        while !calm.arrived() {
            run(&mut calm, 0.5, None, |_, g| most = most.max(g.swing_out.abs()));
            time += 0.5;
            assert!(time < 120.0, "still {} m off", goal.reach - calm.gauges.reach);
        }
        let left = last(&mut calm);
        println!("lever thrown over: {thrown:.3} m of swing left; counted: {left:.4} m, {most:.2} m on the way, {time} s for 20 m");
        assert!((calm.gauges.reach - 45.0).abs() < 0.01);
        assert!(left < 0.03 && left < 0.05 * thrown);

        // A quarter turn, with the rope drawn in first and the trolley out on the way.
        let mut all = Crane::new(HERE, FULL).unwrap();
        all.send(Goal { slew: 1.57, reach: 40.0, hoist: 12.0 }).unwrap();
        let mut most = 0.0_f64;
        let mut time = 0.0;
        while !all.arrived() {
            run(&mut all, 0.5, None, |_, g| most = most.max(g.swing_out.hypot(g.swing_side)));
            time += 0.5;
            assert!(time < 200.0);
        }
        let left = last(&mut all);
        println!("quarter turn with hoist and trolley: {time} s, {most:.2} m of swing on the way, {left:.3} m left");
        assert!(left < 0.35 * most);
        assert!(left < 0.1);
    }

    /// In a steady wind the operator does not chase the lean that the wind gives the load.
    #[test]
    fn the_operator_arrives_in_a_wind() {
        let mut c = Crane::new(HERE, FULL).unwrap();
        c.wind = [5.0, 3.0];
        c.send(Goal { slew: -0.8, reach: 35.0, hoist: 30.0 }).unwrap();
        let mut time = 0.0;
        while !c.arrived() {
            run(&mut c, 0.5, None, |_, _| {});
            time += 0.5;
            assert!(time < 120.0);
        }
        let g = *c.gauges();
        println!("arrives after {time} s in the wind at {:.3} rad, {:.2} m and {:.2} m, leaning {:.3} m", g.slew, g.reach, g.hoist, g.swing_out.hypot(g.swing_side));
        assert!((g.slew + 0.8).abs() < 1e-3 && (g.reach - 35.0).abs() < 0.02 && (g.hoist - 30.0).abs() < 0.02);
    }

    /// Slewing throws the load outwards to where the rope lines up with its weight.
    #[test]
    fn slewing_throws_the_load_outwards() {
        let mut c = Crane::new(Goal { reach: 45.0, ..HERE }, FULL).unwrap();
        c.air = 0.0;
        let hands = Some(Levers { slew: SLEW.speed, ..Levers::default() });
        run(&mut c, 15.0, hands, |_, _| {});
        let whole = 8.0 * c.period(c.gauges.hang);
        let (mut sum, mut n) = (0.0, 0.0);
        run(&mut c, whole, hands, |_, g| {
            sum += g.swing_out;
            n += 1.0;
        });
        let mean = sum / n;
        // Moments about the trolley, by fixed point: every part leans by the same angle.
        let hang = c.gauges.hang;
        let mut lean = 0.0_f64;
        for _ in 0..50 {
            let (mut down, mut out) = (0.0, 0.0);
            for link in [BLOCK, LOAD] {
                let i = c.model.links()[link].inertia();
                let s = hang - i.center_of_mass().y;
                down += i.mass() * s;
                out += i.mass() * s * (45.0 + s * lean.sin());
            }
            let long = hang - HOOK_DROP;
            let rope = FALLS * ROPE_KG_M * long;
            down += 0.5 * rope * long;
            out += 0.5 * rope * long * 45.0;
            lean = (SLEW.speed * SLEW.speed * out / (G * down)).atan();
        }
        let want = hang * lean.sin();
        println!("thrown out {mean:.4} m on average, {want:.4} by the balance of moments");
        assert!((mean / want - 1.0).abs() < 0.03);
    }

    /// Rope drawn in slowly under a swinging load: energy over frequency keeps,
    /// so the angle grows as the length to the power -3/4.
    #[test]
    fn hoisting_a_swinging_load_widens_its_angle() {
        let mut c = Crane::new(Goal { hoist: 30.0, ..HERE }, FULL).unwrap();
        c.air = 0.0;
        c.state.joint_position[ALONG] = 0.03;
        let widest = |c: &mut Crane| {
            let mut most = 0.0_f64;
            run(c, 24.0, Some(Levers::default()), |_, g| most = most.max((g.swing_out / g.hang).abs()));
            most
        };
        let (wide, long) = (widest(&mut c), c.period(c.gauges.hang));
        run(&mut c, 75.0, Some(Levers { hoist: -0.2, ..Levers::default() }), |_, _| {});
        let (wider, short) = (widest(&mut c), c.period(c.gauges.hang));
        // The period goes as the root of the length.
        let want = (long / short).powf(1.5);
        println!("rope down to {:.2} m: angle grew {:.4} times, {want:.4} by the invariant", c.gauges.hang, wider / wide);
        assert!((wider / wide / want - 1.0).abs() < 0.03);
    }

    /// A steady wind leans the falls until weight balances drag.
    #[test]
    fn a_steady_wind_leans_the_falls() {
        let mut c = Crane::new(HERE, Load::Bucket { fill: 0.0 }).unwrap();
        c.wind = [0.0, 12.0];
        run(&mut c, 600.0, Some(Levers::default()), |_, _| {});
        let whole = 6.0 * c.period(c.gauges.hang);
        let (mut sum, mut n) = (0.0, 0.0);
        run(&mut c, whole, Some(Levers::default()), |_, g| {
            sum += g.swing_out;
            n += 1.0;
        });
        let hang = c.gauges.hang;
        let load = c.model.links()[LOAD].inertia();
        let block = c.model.links()[BLOCK].inertia();
        let long = hang - HOOK_DROP;
        let q = 0.5 * AIR * 144.0;
        let push = q * c.load.drag() * (hang - load.center_of_mass().y) + q * ROPE_DRAG * long * 0.5 * long;
        let down = G
            * (load.mass() * (hang - load.center_of_mass().y)
                + block.mass() * (hang - block.center_of_mass().y)
                + FALLS * ROPE_KG_M * long * 0.5 * long);
        let want = hang * (push / down).atan().sin();
        println!("an empty bucket in 12 m/s hangs {:.3} m downwind, {want:.3} by the balance", sum / n);
        assert!((sum / n / want - 1.0).abs() < 0.03);
    }

    /// Left alone in still air without drag, a swing neither grows nor dies.
    #[test]
    fn a_swing_keeps_its_energy() {
        let mut c = Crane::new(HERE, FULL).unwrap();
        c.air = 0.0;
        c.state.joint_position[ALONG] = 0.1;
        let swing = |c: &mut Crane| {
            let mut most = 0.0_f64;
            run(c, 12.0, Some(Levers::default()), |_, g| most = most.max(g.swing_out.abs()));
            most
        };
        let first = swing(&mut c);
        run(&mut c, 300.0, Some(Levers::default()), |_, _| {});
        let later = swing(&mut c);
        println!("a {first:.4} m swing is {later:.4} m after five minutes");
        assert!((later / first - 1.0).abs() < 5e-3);
    }

    /// The drives keep to their limits and stop at the ends of their travel.
    #[test]
    fn the_drives_keep_to_their_limits() {
        let mut c = Crane::new(HERE, Load::Nothing).unwrap();
        let hands = [
            Levers { slew: 1.0, trolley: 9.0, hoist: -9.0 },
            Levers { slew: -1.0, trolley: -9.0, hoist: 9.0 },
        ];
        let limits = [SLEW, TROLLEY, HOISTING];
        let mut last = c.drives;
        for n in 0..90 * 480 {
            c.step(DT, Some(hands[n / (45 * 480)])).unwrap();
            for k in 0..3 {
                let (d, l) = (c.drives[k], limits[k]);
                assert!(d.speed.abs() <= l.speed * 1.001, "drive {k} at {}", d.speed);
                assert!(d.gain.abs() <= l.gain * 1.001);
                assert!((d.gain - last[k].gain).abs() <= l.jerk * DT * 1.001);
            }
            last = c.drives;
            assert!(c.drives[1].at > REACH[0] - 0.01 && c.drives[1].at < REACH[1] + 0.01);
            assert!(c.drives[2].at > HOIST[0] - 0.01 && c.drives[2].at < HOIST[1] + 0.01);
        }
        println!("trolley ends at {:.3} m, hook at {:.3} m", c.drives[1].at, c.drives[2].at);
        assert!(c.drives[1].speed.abs() < 0.02 && c.drives[2].speed.abs() < 0.02);
    }

    /// Set down on the ground the bucket stands on it and the rope goes slack.
    #[test]
    fn the_bucket_can_be_set_down() {
        let mut c = Crane::new(HERE, FULL).unwrap();
        c.ground = SHEAVES_Y - 25.0 - 2.35 - 0.5;
        run(&mut c, 6.0, Some(Levers { hoist: 0.15, ..Levers::default() }), |_, _| {});
        let weight = c.hung_kg() * G;
        println!("footing {:.1} kN of {:.1}, pull {:.2} kN", 1e-3 * c.gauges.footing, 1e-3 * weight, 1e-3 * c.gauges.pull);
        assert!((c.gauges.footing / weight - 1.0).abs() < 0.01);
        assert!(c.gauges.pull < 50.0);
        run(&mut c, 8.0, Some(Levers { hoist: -0.15, ..Levers::default() }), |_, _| {});
        assert!(c.gauges.footing == 0.0 && (FALLS * c.gauges.pull / weight - 1.0).abs() < 0.05);
    }

    #[test]
    fn it_refuses_what_it_cannot_do() {
        assert!(Crane::new(Goal { reach: 60.0, ..HERE }, FULL).is_err());
        assert!(Crane::new(HERE, Load::Bucket { fill: 1.5 }).is_err());
        let mut c = Crane::new(HERE, FULL).unwrap();
        assert!(c.send(Goal { hoist: 0.0, ..HERE }).is_err());
        assert!(c.step(0.1, Some(Levers { slew: f64::NAN, ..Levers::default() })).is_err());
    }

    #[test]
    fn it_steps_fast_enough() {
        let mut c = Crane::new(HERE, FULL).unwrap();
        c.send(Goal { slew: 2.0, reach: 40.0, hoist: 10.0 }).unwrap();
        let start = std::time::Instant::now();
        run(&mut c, 60.0, None, |_, _| {});
        println!("{:.0} steps a second", 60.0 * 480.0 / start.elapsed().as_secs_f64());
    }
}
