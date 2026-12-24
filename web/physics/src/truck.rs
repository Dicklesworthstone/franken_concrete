//! A four-axle concrete mixer on its springs.
//!
//! The truck is ten rigid bodies in one `fs_mbd` tree with fifteen freedoms: the
//! body moves any way it likes, each axle bounces and rolls under it, and the
//! two drive axles hang on walking beams that rock. FrankenSim steps that tree.
//! The springs, the tyres and the road ([`crate::road`]) that load it are ours.
//!
//! Metres, `y` up, `+z` forward, `+x` to the driver's left, `z = 0` 1.1 m behind
//! the back of the cab. The tree lives in a frame that travels with the truck
//! along its path, so speeding up, braking and turning lean on every mass like a
//! tilt of gravity. Wheels that roll let the body move fore and aft over them; once
//! the truck stands, its brakes lock them and the casings of the tyres hold it. What
//! this leaves out: sideslip (each tyre is held to the path by the stiffness of its
//! casing), the wheels' own spin, and the bend of the chassis rails.
//!
//! The front springs and the saddles hold the body down as well as up, with the
//! same stiffness: on the inside of a hard turn a truck's springs go from being
//! pressed to being pulled (Winkler and Ervin, page 11), and the axle hangs from
//! them. So the truck stands until its inner drive wheels are off the road. The
//! free play that real springs have in between is left out.
//!
//! Sources:
//! - Tyres: Pezo, Marshek and Hudson, Texas CTR report 1190-2F (1989),
//!   <https://library.ctr.utexas.edu/digitized/texasarchive/phase2/1190-2F.pdf>.
//! - Walking beams: FHWA-RD-07-1008-02 (2010), table 5.5,
//!   <https://www.utep.edu/engineering/ctis/_files/docs/reports/2008-2012/3intpave-research-report-fhwa-rd-07-1008-02.pdf>.
//! - Front springs: Yin, Song and Liu, Sensors 19 (2019) 1133, table 2,
//!   <https://pmc.ncbi.nlm.nih.gov/articles/PMC6427269/>.
//! - Front dampers: Chalmers report TME180 (2025), table 2, half a truck,
//!   <https://odr.chalmers.se/bitstreams/7d77919e-58ba-46d4-b899-7e301090ce42/download>.
//! - Air springs: Firestone engineering manual (2022), style 233-2,
//!   <https://www.firestoneairide.com/content/dam/fsip/pdfs/airstroke/EMDG_Metric_2022.pdf>.
//! - How trucks tip: Winkler and Ervin, Rollover of heavy commercial vehicles, UMTRI-99-19 (1999),
//!   <https://comt.ca/english/programs/trucking/Stability/UMTRI%20Rollover%20of%20Heavy%20Commercial%20Vehicles%201999.pdf>.

use crate::road::Road;
use fs_ga::{Mat3, Se3, So3, Twist, Vec3, Wrench};
use fs_mbd::articulated::motion::{
    FreeFloatingMotionError, FreeFloatingMotionLoads, FreeFloatingMotionState,
    step_free_floating_with_forcing,
};
use fs_mbd::articulated::{
    ArticulatedModel, BaseState, FreeFloatingBaseState, JointModel, Kinematics, Link,
    SpatialInertia, forward_kinematics,
};

const G: f64 = 9.806_65;
/// One step [s].
pub const DT: f64 = 1.0 / 480.0;

/// Tyre radius with no load on it, and where the axles are [m]. The axles, their
/// tracks and the masses are those of `src/models/mixer-size.ts`.
pub const TYRE_R: f64 = 0.531;
pub const STEER_Z: f64 = 2.755;
pub const LIFT_Z: f64 = -1.18;
pub const DRIVE_Z: [f64; 2] = [-2.48, -3.75];
const TRUNNION_Z: f64 = 0.5 * (DRIVE_Z[0] + DRIVE_Z[1]);
const HALF_BEAM: f64 = 0.5 * (DRIVE_Z[0] - DRIVE_Z[1]);
/// Half the track: single tyres in front and on the lifting axle, the middle of
/// a pair of tyres on the drive axles [m].
const SINGLE_X: f64 = 1.04;
const DUAL_X: f64 = 0.914;

/// With an empty drum and the lifting axle up [kg].
pub const EMPTY_KG: f64 = 13_300.0;
/// Axles with their wheels, hubs and brakes [kg]. The tandem's is FHWA's. The
/// other two are assumptions for axles of 20,000 and 13,500 lb.
const STEER_KG: f64 = 900.0;
const LIFT_KG: f64 = 750.0;
const TANDEM_KG: f64 = 2_200.0;
/// The rest of the empty truck in three blocks: mass, middle and size. An
/// assumption that puts 42 percent of the empty truck on its steer axle. With a full
/// load, whose weight moves forward as the nose dips, that axle then comes to just
/// under 20,000 lb and the tandem to just under 40,000 lb.
const BLOCKS: [(f64, [f64; 3], [f64; 3]); 3] = [
    // Engine, cab and cooling.
    (3_480.0, [0.0, 1.5, 2.25], [2.2, 2.0, 2.4]),
    // Frame, tanks and driveline.
    (2_770.0, [0.0, 0.95, -1.5], [0.9, 0.35, 8.5]),
    // Drum, its pedestals and the chutes.
    (3_200.0, [0.0, 2.5, -2.3], [2.2, 2.2, 5.0]),
];
/// The middle of a load that lies straight in the drum [m]: that of 8.41 m^3 lying
/// level in the shell of `src/models/mixer-size.ts` (`heldBelow`, `onAxis`).
const LOAD_AT: [f64; 2] = [2.36, -1.52];
/// Half the length, height and width of the load, for its inertia [m].
const LOAD_HALF: [f64; 3] = [0.9, 0.7, 1.9];
/// What the drum can hold [kg].
pub const MOST_LOAD_KG: f64 = 22_000.0;

/// A tyre's stiffness [N/m]: 6,090 lb/in for an 18-22.5 wide single at 100 psi,
/// 5,020 lb/in for a radial 11R24.5 at 110 psi. Damping [N s/m] is the 4 kN s/m
/// that FHWA gives a pair.
const WIDE_TYRE: f64 = 6_090.0 * LB_IN;
const TYRE: f64 = 5_020.0 * LB_IN;
const LB_IN: f64 = 175.126_8;
const TYRE_LOSS: f64 = 2_000.0;
/// Each tyre's grip on its line, and fore and aft on the place where it stands
/// [N/m], [N s/m], and friction on dry asphalt. Assumptions: they carry the side
/// force and hardly move the truck.
const HOLD: f64 = 4.0e5;
const HOLD_LOSS: f64 = 1.3e4;
const FRICTION: f64 = 0.8;
/// The hardest the truck speeds up or brakes [m/s^2]: an assumption, 0.6 g, or
/// what its tyres can grip with a tenth to spare if that is less.
const MOST_PULL: f64 = 0.6 * G;
const SPARE_GRIP: f64 = 0.9;
/// How fast the driver makes good what the truck has slipped ahead or behind while it
/// rolls [1/s]. An assumption, far slower than any of its springs.
const DRIVER: f64 = 0.1;
/// Slower than this the truck stands with its brakes on [m/s].
const STANDS: f64 = 0.01;

/// Springs on each side of the truck: stiffness [N/m], damping [N s/m] and how
/// far out they sit [m]. The spacing is an assumption, from the width of a frame.
struct Side {
    rate: f64,
    loss: f64,
    out: f64,
}
const LEAVES: Side = Side {
    rate: 252_604.0,
    loss: 12_000.0,
    out: 0.43,
};
const SADDLES: Side = Side {
    rate: 4.0e6,
    loss: 8.0e4,
    out: 0.5,
};
/// Two bags; their stiffness follows their load, see [`bag_rate`]. Damping as in front.
const BAGS_OUT: f64 = 0.40;
const BAGS_LOSS: f64 = 12_000.0;
/// Rubber stops: the front axle meets one this far up, an assumption, and the
/// lifted axle rests on one at the model's `pusherLift` [m], [N/m].
const STEER_STOP: f64 = 0.10;
const LIFT_STOP: f64 = 0.11;
const STOP_RATE: f64 = 2.0e6;
/// Load the driver's regulator holds on the lifting axle [N], how fast it lets
/// air in and out, and how fast the bags fill or empty [s]. Assumptions.
const LIFT_LOAD: f64 = 6_000.0 * G;
const REGULATOR_S: f64 = 2.0;
const FILL_S: f64 = 1.0;
/// How fast motion is taken out of a truck that is put on the road [1/s]: twice the
/// pace of a loaded one's rocking, which would go on for half a minute.
const CALM: f64 = 7.0;
/// Rubber bushings at the four beam ends twist this much [N m/rad]: 30 MN/m each,
/// an assumption. They let the axles roll against each other but not together.
const BUSHINGS: f64 = 30.0e6 * SADDLES.out * SADDLES.out;
const BUSHINGS_LOSS: f64 = 5.0e3;
/// Heights where side force passes from axle to body: leaf springs in front,
/// the tandem's upper rods behind [m]. Typical values, assumed.
const FRONT_ROLL_Y: f64 = 0.58;
const REAR_ROLL_Y: f64 = 0.74;

/// Links in order. Each after the first has one joint, so `link - 1` is its coordinate.
const STEER: [usize; 2] = [1, 2];
const LIFT: [usize; 2] = [3, 4];
const SADDLE: usize = 5;
const TRUNNION: usize = 6;
const BEAMS: usize = 7;
const DRIVES: [usize; 2] = [8, 9];
const LINKS: usize = 10;
const JOINTS: usize = LINKS - 1;

/// What the driver and the drum do during a step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drive {
    /// The speed to be at when the step ends [m/s]. The truck gets there as fast
    /// as its tyres allow.
    pub speed_m_s: f64,
    /// Angle of the front wheels, positive to the left [rad].
    pub steer_rad: f64,
    /// Share of any slowing that the wheel brakes do, from 0 to 1. The engine
    /// does the rest through the drive axles.
    pub braking: f64,
    /// Concrete in the drum [kg], and how far to the left of the middle it hangs [m].
    pub load_kg: f64,
    pub load_x_m: f64,
    /// The lifting axle: 0 on the road, 1 up.
    pub lift: f64,
}

impl Default for Drive {
    fn default() -> Self {
        Self {
            speed_m_s: 0.0,
            steer_rad: 0.0,
            braking: 1.0,
            load_kg: 0.0,
            load_x_m: 0.0,
            lift: 1.0,
        }
    }
}

/// What the page reads. The pose is measured from the empty truck standing on
/// a flat road with its lifting axle up.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gauges {
    /// How far the body has moved at `x = y = z = 0`: left, up, forward [m].
    pub moved_m: [f64; 3],
    /// Turn about `+x` (nose down) and about `+z` (left side up) [rad].
    pub pitch_rad: f64,
    pub roll_rad: f64,
    /// Steer axle, lifting axle, front and rear drive axle: height of the hubs'
    /// middle over a flat road [m] and the turn about `+z` [rad].
    pub hub_m: [f64; 4],
    pub hub_roll_rad: [f64; 4],
    /// Load on the road under the left and the right end of each axle [N].
    pub load_n: [[f64; 2]; 4],
    pub speed_m_s: f64,
    pub distance_m: f64,
}

impl Gauges {
    /// Load under one axle [N].
    #[must_use]
    pub fn axle_n(&self, axle: usize) -> f64 {
        self.load_n[axle][0] + self.load_n[axle][1]
    }
}

/// The end of an axle, where its tyre or its pair of tyres stands.
#[derive(Clone, Copy)]
struct End {
    axle: usize,
    side: usize,
    link: usize,
    x: f64,
    /// Hub height in the link's own frame.
    y: f64,
    z: f64,
    tyres: f64,
    rate: f64,
}

pub struct Truck {
    model: ArticulatedModel,
    state: FreeFloatingMotionState,
    ends: [End; 8],
    /// Where the foot of each tyre was, fore and aft of its place, when the brakes
    /// last locked the wheels [m]. Nothing while they roll.
    locked: Option<[f64; 8]>,
    pub road: Road,
    /// Hub heights of the empty truck, lifting axle down and just touching [m].
    rest: [f64; 4],
    gauges: Gauges,
    /// Load each side's spring carries when its joint reads zero [N].
    leaf_n: f64,
    saddle_n: f64,
    /// The lifting axle: how far it has been told up, and where the regulator
    /// last found each bag.
    up: f64,
    bag_m: [f64; 2],
    load: [f64; 2],
    mass_kg: f64,
    /// Scales every damper. One, except in a test.
    loss: f64,
    pub time_s: f64,
}

/// Stiffness of an air spring at the load it carries [N], [N/m]: Firestone's
/// table for a 233-2 bellows at 285 mm.
fn bag_rate(load: f64) -> f64 {
    const TABLE: [[f64; 2]; 5] = [
        [17_480.0, 164_000.0],
        [24_140.0, 208_000.0],
        [30_730.0, 251_000.0],
        [38_280.0, 299_000.0],
        [45_040.0, 345_000.0],
    ];
    if load <= TABLE[0][0] {
        return TABLE[0][1] * (load / TABLE[0][0]).max(0.0);
    }
    for pair in TABLE.windows(2) {
        let ([a, ka], [b, kb]) = (pair[0], pair[1]);
        if load <= b {
            return ka + (kb - ka) * (load - a) / (b - a);
        }
    }
    TABLE[4][1]
}

fn at(x: f64, y: f64, z: f64) -> Result<Se3, String> {
    Se3::from_parts(So3::identity(), Vec3::new(x, y, z)).map_err(|e| e.to_string())
}

fn diagonal(x: f64, y: f64, z: f64) -> Mat3 {
    Mat3 {
        m: [x, 0.0, 0.0, 0.0, y, 0.0, 0.0, 0.0, z],
    }
}

/// A vector of the world seen from a body with this attitude.
fn into(rotation: Mat3, v: Vec3) -> Vec3 {
    let m = rotation.m;
    Vec3::new(
        m[0] * v.x + m[3] * v.y + m[6] * v.z,
        m[1] * v.x + m[4] * v.y + m[7] * v.z,
        m[2] * v.x + m[5] * v.y + m[8] * v.z,
    )
}

/// Adds a force of the world at a point of a link, both in the link's own axes.
fn push_at(push: &mut Wrench, point: Vec3, force: Vec3) {
    *push = Wrench::new(push.torque + point.cross(force), push.force + force);
}

/// Where the tyres at the end of an axle meet the road, and how that place moves.
struct Foot {
    /// In the axes of the link that carries the hub [m].
    at: Vec3,
    /// In the world [m], [m/s].
    place: Vec3,
    speed: Vec3,
    /// The same, fore and aft, for a wheel that its brake locks to the body.
    locked: [f64; 2],
}

/// The foot of a hub that stands `high` over the road. A wheel turns on its axle, so
/// the foot stays straight below the hub however far the beam or the body that
/// carries it has pitched, and only the lean of the axle takes it aside.
fn foot(seen: &Kinematics, end: &End, high: f64) -> Foot {
    let (pose, twist) = (&seen.world_from_link[end.link], &seen.body_twist[end.link]);
    let turned = pose.rotation().matrix();
    let hub = Vec3::new(end.x, end.y, 0.0);
    let down = into(turned, Vec3::new(0.0, -1.0, 0.0));
    let leg = Vec3::new(0.0, down.y, down.z).scale(high / down.y.hypot(down.z));
    let hub_speed = twist.linear + twist.angular.cross(hub);
    let lean = Vec3::new(0.0, twist.angular.y, twist.angular.z);
    let frame = seen.world_from_link[0].rotation().matrix();
    let below = Vec3::new(0.0, -high, 0.0);
    let hub_place = pose.translation() + turned.apply(hub);
    Foot {
        at: hub + leg,
        place: hub_place + turned.apply(leg),
        speed: turned.apply(hub_speed + lean.cross(leg)),
        locked: [
            hub_place.z + frame.apply(below).z,
            turned.apply(hub_speed).z + frame.apply(seen.body_twist[0].angular.cross(below)).z,
        ],
    }
}

/// The body with this much concrete in its drum, this far to the left.
fn body(load_kg: f64, load_x: f64) -> Result<SpatialInertia, String> {
    let mut parts: Vec<(f64, [f64; 3], [f64; 3])> = BLOCKS
        .iter()
        .map(|&(m, c, s)| {
            let own = [
                m / 12.0 * (s[1] * s[1] + s[2] * s[2]),
                m / 12.0 * (s[0] * s[0] + s[2] * s[2]),
                m / 12.0 * (s[0] * s[0] + s[1] * s[1]),
            ];
            (m, c, own)
        })
        .collect();
    let [a, b, c] = LOAD_HALF.map(|v| v * v * load_kg / 5.0);
    parts.push((
        load_kg,
        [load_x, LOAD_AT[0], LOAD_AT[1]],
        [b + c, a + c, a + b],
    ));
    let mass: f64 = parts.iter().map(|p| p.0).sum();
    let middle = [0, 1, 2].map(|k| parts.iter().map(|p| p.0 * p.1[k]).sum::<f64>() / mass);
    let mut about = [0.0; 9];
    for (m, centre, own) in parts {
        let d = [0, 1, 2].map(|k| centre[k] - middle[k]);
        let square = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        for i in 0..3 {
            about[4 * i] += own[i] + m * square;
            for j in 0..3 {
                about[3 * i + j] -= m * d[i] * d[j];
            }
        }
    }
    SpatialInertia::new(
        mass,
        Vec3::new(middle[0], middle[1], middle[2]),
        Mat3 { m: about },
    )
    .map_err(|e| e.to_string())
}

/// The tree. `hubs` are the hub heights at rest: steer, lifting and drive axles.
fn machine(hubs: [f64; 3]) -> Result<ArticulatedModel, String> {
    let word = |e: fs_mbd::articulated::ArticulatedError| e.to_string();
    let (x, y, z) = (
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let slide = JointModel::prismatic(y, None).map_err(word)?;
    let hinge = |axis: Vec3| JointModel::revolute(axis, None).map_err(word);
    let solid = |m: f64, up: f64, about: Mat3| {
        SpatialInertia::new(m, Vec3::new(0.0, up, 0.0), about).map_err(word)
    };
    // Spring seats and rods that bounce with an axle but do not roll with it.
    let seat = 100.0;
    let small = diagonal(5.0, 5.0, 5.0);
    let beams = 300.0;
    let drive = 0.5 * (TANDEM_KG - 2.0 * seat - beams);
    // Axle beam and wheels: most of the mass is out at the hubs.
    let axle = |m: f64, wheel: f64, out: f64| {
        let across = 2.0 * wheel * out * out + (m - 2.0 * wheel) * 0.24;
        diagonal(18.0, across + 5.0, across)
    };
    ArticulatedModel::new(vec![
        Link::new("body", None, Se3::identity(), JointModel::FIXED, body(0.0, 0.0)?),
        Link::new(
            "steer seat",
            Some(0),
            at(0.0, FRONT_ROLL_Y, STEER_Z)?,
            slide,
            solid(seat, 0.0, small)?,
        ),
        Link::new(
            "steer axle",
            Some(STEER[0]),
            Se3::identity(),
            hinge(z)?,
            solid(
                STEER_KG - seat,
                hubs[0] - FRONT_ROLL_Y,
                axle(STEER_KG - seat, 270.0, SINGLE_X),
            )?,
        ),
        Link::new(
            "lift seat",
            Some(0),
            at(0.0, FRONT_ROLL_Y, LIFT_Z)?,
            slide,
            solid(seat, 0.0, small)?,
        ),
        Link::new(
            "lift axle",
            Some(LIFT[0]),
            Se3::identity(),
            hinge(z)?,
            solid(
                LIFT_KG - seat,
                hubs[1] - FRONT_ROLL_Y,
                axle(LIFT_KG - seat, 220.0, SINGLE_X),
            )?,
        ),
        Link::new(
            "saddles",
            Some(0),
            at(0.0, REAR_ROLL_Y, TRUNNION_Z)?,
            slide,
            solid(seat, 0.0, small)?,
        ),
        Link::new(
            "trunnion",
            Some(SADDLE),
            Se3::identity(),
            hinge(z)?,
            solid(seat, 0.0, small)?,
        ),
        Link::new(
            "beams",
            Some(TRUNNION),
            at(0.0, hubs[2] - REAR_ROLL_Y, 0.0)?,
            hinge(x)?,
            solid(beams, 0.0, diagonal(40.0, 115.0, 80.0))?,
        ),
        Link::new(
            "front drive axle",
            Some(BEAMS),
            at(0.0, 0.0, HALF_BEAM)?,
            hinge(z)?,
            solid(drive, 0.0, axle(drive, 300.0, DUAL_X))?,
        ),
        Link::new(
            "rear drive axle",
            Some(BEAMS),
            at(0.0, 0.0, -HALF_BEAM)?,
            hinge(z)?,
            solid(drive, 0.0, axle(drive, 300.0, DUAL_X))?,
        ),
    ])
    .map_err(word)
}

impl Truck {
    /// A truck at rest on this road with `drive`'s load and lifting axle.
    ///
    /// # Errors
    /// FrankenSim's own refusal, in words, or a load the drum cannot hold.
    pub fn new(road: Road, drive: Drive) -> Result<Self, String> {
        // The empty truck, lifting axle up, from its balance about the trunnion.
        let sprung: f64 = BLOCKS.iter().map(|b| b.0).sum();
        let whole = sprung + STEER_KG + LIFT_KG + TANDEM_KG;
        if (whole - EMPTY_KG).abs() > 1.0 {
            return Err(format!("the parts weigh {whole} kg, not {EMPTY_KG}"));
        }
        let moment = BLOCKS
            .iter()
            .map(|b| b.0 * (b.1[2] - TRUNNION_Z))
            .sum::<f64>()
            + STEER_KG * (STEER_Z - TRUNNION_Z)
            + LIFT_KG * (LIFT_Z - TRUNNION_Z);
        let front = moment / (STEER_Z - TRUNNION_Z) * G;
        let rear = EMPTY_KG * G - front;
        let hubs = [
            TYRE_R - front / (2.0 * WIDE_TYRE),
            TYRE_R,
            TYRE_R - rear / (8.0 * TYRE),
        ];
        let model = machine(hubs)?;
        let end = |axle: usize, side: usize| {
            let left = if side == 0 { 1.0 } else { -1.0 };
            match axle {
                0 | 1 => End {
                    axle,
                    side,
                    link: [STEER[1], LIFT[1]][axle],
                    x: left * SINGLE_X,
                    y: hubs[axle] - FRONT_ROLL_Y,
                    z: [STEER_Z, LIFT_Z][axle],
                    tyres: 1.0,
                    rate: [WIDE_TYRE, TYRE][axle],
                },
                _ => End {
                    axle,
                    side,
                    link: DRIVES[axle - 2],
                    x: left * DUAL_X,
                    y: 0.0,
                    z: DRIVE_Z[axle - 2],
                    tyres: 2.0,
                    rate: 2.0 * TYRE,
                },
            }
        };
        let up = drive.lift.clamp(0.0, 1.0);
        let mut joint_position = vec![0.0; JOINTS];
        joint_position[LIFT[0] - 1] = up * LIFT_STOP;
        let mut truck = Self {
            model,
            state: FreeFloatingMotionState {
                base: FreeFloatingBaseState::stationary(Se3::identity()),
                joint_position,
                joint_velocity: vec![0.0; JOINTS],
            },
            ends: core::array::from_fn(|k| end(k / 2, k % 2)),
            locked: Some([0.0; 8]),
            road,
            rest: [hubs[0], hubs[1], hubs[2], hubs[2]],
            gauges: Gauges::default(),
            leaf_n: 0.5 * (front - STEER_KG * G),
            saddle_n: 0.5 * (rear - TANDEM_KG * G),
            up,
            bag_m: [up * LIFT_STOP; 2],
            load: [0.0; 2],
            mass_kg: EMPTY_KG,
            loss: 1.0,
            time_s: 0.0,
        };
        let still = Drive {
            speed_m_s: 0.0,
            ..drive
        };
        for _ in 0..(6.0 / DT) as usize {
            truck.step(DT, still)?;
            truck.calm();
        }
        truck.time_s = 0.0;
        Ok(truck)
    }

    /// Takes some of its speed from every part. The truck comes to rest sooner, and
    /// where it would have anyway.
    fn calm(&mut self) {
        let keep = 1.0 - CALM * DT;
        self.state.base.twist_body = self.state.base.twist_body.scale(keep);
        for rate in &mut self.state.joint_velocity {
            *rate *= keep;
        }
    }

    #[must_use]
    pub fn gauges(&self) -> &Gauges {
        &self.gauges
    }
    /// How far each axle's middle stands above where the empty truck has it, the
    /// lifting axle's from where it just touches the road [m].
    #[must_use]
    pub fn hubs_up(&self) -> [f64; 4] {
        core::array::from_fn(|k| self.gauges.hub_m[k] - self.rest[k])
    }
    /// Truck and load together [kg].
    #[must_use]
    pub fn mass_kg(&self) -> f64 {
        self.mass_kg
    }

    /// Puts a bump on the road this far ahead of the steer axle, and returns
    /// where that is along the road [m].
    pub fn bump(&mut self, ahead_m: f64, length_m: f64, height_m: f64, side: crate::road::Side) -> f64 {
        let at_m = self.gauges.distance_m + STEER_Z + ahead_m;
        // Bumps the whole truck has passed are taken up again.
        let behind = self.gauges.distance_m + DRIVE_Z[1];
        self.road
            .bumps
            .retain(|b| b.at_m + 0.5 * b.length_m > behind - 1.0);
        self.road.bumps.push(crate::road::Bump {
            at_m,
            length_m: length_m.max(0.1),
            height_m,
            side,
        });
        at_m
    }

    fn kinematics(
        model: &ArticulatedModel,
        s: &FreeFloatingMotionState,
    ) -> Result<Kinematics, FreeFloatingMotionError> {
        forward_kinematics(
            model,
            BaseState::prescribed(s.base.world_from_base, s.base.twist_body, Twist::zero()),
            &s.joint_position,
            &s.joint_velocity,
        )
        .map_err(FreeFloatingMotionError::Dynamics)
    }

    fn fill(&mut self, load_kg: f64, load_x: f64) -> Result<(), String> {
        if self.load == [load_kg, load_x] {
            return Ok(());
        }
        if !(0.0..=MOST_LOAD_KG).contains(&load_kg) || !(load_x.abs() <= 1.0) {
            return Err(format!(
                "a drum holds up to {MOST_LOAD_KG} kg within 1 m of its middle, not {load_kg} kg at {load_x} m"
            ));
        }
        self.model
            .set_link_inertia(0, body(load_kg, load_x)?)
            .map_err(|e| e.to_string())?;
        self.load = [load_kg, load_x];
        self.mass_kg = EMPTY_KG + load_kg;
        Ok(())
    }

    /// Advance by one step of `dt` seconds: [`DT`], or less.
    ///
    /// # Errors
    /// FrankenSim's own refusal, a load the drum cannot hold, or a truck on its side.
    pub fn step(&mut self, dt: f64, drive: Drive) -> Result<(), String> {
        self.fill(drive.load_kg, drive.load_x_m)?;
        let speed = self.gauges.speed_m_s;
        let before = self.gauges;
        let asked = (drive.speed_m_s - speed) / dt;
        let brakes = if asked < 0.0 {
            drive.braking.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let all: f64 = (0..4).map(|k| before.axle_n(k)).sum::<f64>().max(1.0);
        let driven = (before.axle_n(2) + before.axle_n(3)).max(1.0);
        // The driven tyres have the most to do for the weight on them.
        let grip = FRICTION / (self.mass_kg * (brakes / all + (1.0 - brakes) / driven));
        let most = MOST_PULL.min(SPARE_GRIP * grip);
        let pull = asked.clamp(-most, most);
        let mean = speed + 0.5 * pull * dt;
        // The path bends as the front wheels point, about the middle of the tandem.
        let aside = mean * mean * drive.steer_rad.clamp(-0.8, 0.8).tan() / (STEER_Z - TRUNNION_Z);
        // The wheels are locked where they came to stand.
        self.locked = match self.locked {
            _ if speed.abs() > STANDS || drive.speed_m_s.abs() > STANDS => None,
            None => {
                let seen = Self::kinematics(&self.model, &self.state).map_err(|e| e.to_string())?;
                Some(self.ends.map(|end| foot(&seen, &end, self.gauges.hub_m[end.axle]).locked[0] - end.z))
            }
            held => held,
        };
        let (mass, locked) = (self.mass_kg, self.locked);
        let bag_n = 0.5 * (LIFT_LOAD - LIFT_KG * G) * (1.0 - self.up);
        let bag = bag_rate(bag_n);
        let raise = self.up * 0.75 * LIFT_KG * G;
        let (loss, bag_m, leaf_n, saddle_n) = (self.loss, self.bag_m, self.leaf_n, self.saddle_n);
        let (model, road, ends) = (&self.model, &self.road, &self.ends);
        let mut now = before;
        let still = [Wrench::default(); LINKS];
        let idle = [0.0; JOINTS];
        let done = step_free_floating_with_forcing(
            model,
            &self.state,
            FreeFloatingMotionLoads {
                generalized_force: &idle,
                external_body_wrench: &still,
                gravity_world: Vec3::new(-aside, -G, -pull),
            },
            dt,
            |elapsed, s, push, effort| {
                let seen = Self::kinematics(model, s)?;
                let gone = before.distance_m + elapsed * (speed + 0.5 * pull * elapsed);
                let going = speed + pull * elapsed;
                let base = &seen.world_from_link[0];
                let frame = base.rotation().matrix();
                // Nothing but the driver keeps a rolling truck to its place on the path.
                let slipping = frame.apply(seen.body_twist[0].linear).z;
                let made_good = match locked {
                    Some(_) => 0.0,
                    None => DRIVER * (2.0 * slipping + DRIVER * base.translation().z),
                };
                let along = mass * (pull - made_good);
                for (k, end) in ends.iter().enumerate() {
                    let pose = &seen.world_from_link[end.link];
                    let turned = pose.rotation().matrix();
                    let hub = pose.translation() + turned.apply(Vec3::new(end.x, end.y, 0.0));
                    let (ground, slope) = road.under(end.side, gone + end.z);
                    let squash = TYRE_R - (hub.y - ground);
                    now.load_n[end.axle][end.side] = 0.0;
                    if squash <= 0.0 {
                        continue;
                    }
                    let foot = foot(&seen, end, TYRE_R - squash);
                    let load = (end.rate * squash
                        + loss * TYRE_LOSS * end.tyres * (going * slope - foot.speed.y))
                        .max(0.0);
                    let hold = |out: f64, rate: f64| {
                        -end.tyres * (HOLD * out + loss * HOLD_LOSS * rate)
                    };
                    let held = before.load_n[end.axle][end.side];
                    let share = brakes * held / all
                        + if end.axle > 1 {
                            (1.0 - brakes) * held / driven
                        } else {
                            0.0
                        };
                    let mut side = hold(foot.place.x - end.x, foot.speed.x);
                    let mut fore = along * share;
                    if let Some(stood) = locked {
                        fore += hold(foot.locked[0] - end.z - stood[k], foot.locked[1]);
                    }
                    let grip = (FRICTION * load / side.hypot(fore).max(1.0)).min(1.0);
                    side *= grip;
                    fore *= grip;
                    now.load_n[end.axle][end.side] = load;
                    if end.axle > 1 {
                        // Rods to the frame take what would rock the beams.
                        push_at(
                            &mut push[end.link],
                            foot.at,
                            into(turned, Vec3::new(side, load, 0.0)),
                        );
                        push_at(
                            &mut push[0],
                            into(frame, foot.place - base.translation()),
                            into(frame, Vec3::new(0.0, 0.0, fore)),
                        );
                    } else {
                        push_at(
                            &mut push[end.link],
                            foot.at,
                            into(turned, Vec3::new(side, load, fore)),
                        );
                    }
                }
                let (q, v) = (&s.joint_position, &s.joint_velocity);
                // A pair of springs, from how far each is squeezed and how fast.
                let mut pair = |slide: usize, roll: usize, out: f64, force: &dyn Fn(usize, f64, f64) -> f64| {
                    let (slide, roll) = (slide - 1, roll - 1);
                    let [left, right] = [0, 1].map(|k| {
                        let arm = if k == 0 { out } else { -out };
                        force(k, q[slide] + arm * q[roll], v[slide] + arm * v[roll])
                    });
                    effort[slide] -= left + right;
                    effort[roll] -= out * (left - right);
                };
                pair(STEER[0], STEER[1], LEAVES.out, &|_, d, r| {
                    leaf_n
                        + LEAVES.rate * d
                        + loss * LEAVES.loss * r
                        + STOP_RATE * (d - STEER_STOP).max(0.0)
                });
                pair(SADDLE, TRUNNION, SADDLES.out, &|_, d, r| {
                    saddle_n + SADDLES.rate * d + loss * SADDLES.loss * r
                });
                pair(LIFT[0], LIFT[1], BAGS_OUT, &|k, d, r| {
                    (bag_n + bag * (d - bag_m[k])).max(0.0) - raise
                        + loss * BAGS_LOSS * r
                        + STOP_RATE * (d - LIFT_STOP).max(0.0)
                });
                let [a, b] = DRIVES.map(|link| link - 1);
                let twist = BUSHINGS * (q[a] + q[b]) + loss * BUSHINGS_LOSS * (v[a] + v[b]);
                effort[a] -= twist;
                effort[b] -= twist;
                Ok(())
            },
            || false,
        )
        .map_err(|e| e.to_string())?;
        self.state = done.state_after;
        self.up += (drive.lift.clamp(0.0, 1.0) - self.up) * (dt / FILL_S).min(1.0);
        let (slide, roll) = (
            self.state.joint_position[LIFT[0] - 1],
            self.state.joint_position[LIFT[1] - 1],
        );
        for (k, bag) in self.bag_m.iter_mut().enumerate() {
            let arm = if k == 0 { BAGS_OUT } else { -BAGS_OUT };
            *bag += (slide + arm * roll - *bag) * (dt / REGULATOR_S).min(1.0);
        }
        now.speed_m_s = speed + pull * dt;
        now.distance_m = before.distance_m + mean * dt;
        self.time_s += dt;
        self.gauges = now;
        self.read()
    }

    /// Reads the pose into the gauges.
    fn read(&mut self) -> Result<(), String> {
        let seen = Self::kinematics(&self.model, &self.state).map_err(|e| e.to_string())?;
        let about_z = |m: Mat3| m.m[3].atan2(m.m[0]);
        let base = &seen.world_from_link[0];
        let turned = base.rotation().matrix();
        let g = &mut self.gauges;
        let p = base.translation();
        g.moved_m = [p.x, p.y, p.z];
        g.pitch_rad = turned.m[7].atan2(turned.m[8]);
        g.roll_rad = about_z(turned);
        for (axle, end) in self.ends.iter().step_by(2).enumerate() {
            let pose = &seen.world_from_link[end.link];
            let turned = pose.rotation().matrix();
            g.hub_m[axle] = (pose.translation() + turned.apply(Vec3::new(0.0, end.y, 0.0))).y;
            g.hub_roll_rad[axle] = about_z(turned);
        }
        if g.roll_rad.abs() > 0.5 || g.pitch_rad.abs() > 0.5 {
            return Err("the truck tipped over".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::road::{CLASS_B, Side as Wheels};

    const FULL: Drive = Drive {
        speed_m_s: 0.0,
        steer_rad: 0.0,
        braking: 1.0,
        load_kg: 8.4 * 2_350.0,
        load_x_m: 0.0,
        lift: 0.0,
    };

    fn flat(drive: Drive) -> Truck {
        Truck::new(Road::new(0.0, 1.95, 1), drive).unwrap()
    }

    fn run(t: &mut Truck, seconds: f64, drive: Drive) {
        for _ in 0..(seconds / DT).round() as usize {
            t.step(DT, drive).unwrap();
        }
    }

    /// Middle of all the mass: left, up and forward of the truck's own frame.
    fn middle(t: &Truck) -> Vec3 {
        let seen = Truck::kinematics(&t.model, &t.state).unwrap();
        let mut sum = Vec3::default();
        for (link, pose) in t.model.links().iter().zip(&seen.world_from_link) {
            let inertia = link.inertia();
            let at = pose.transform_point(inertia.center_of_mass()).unwrap();
            sum = sum + at.scale(inertia.mass());
        }
        sum.scale(1.0 / t.mass_kg())
    }

    /// How far to the left and ahead of its place under the truck each end of an axle stands [m].
    fn feet(t: &Truck) -> [[f64; 2]; 8] {
        let seen = Truck::kinematics(&t.model, &t.state).unwrap();
        t.ends.map(|end| {
            let at = foot(&seen, &end, TYRE_R).place;
            [at.x - end.x, at.z - end.z]
        })
    }

    /// How far the middle of all the mass is ahead of the feet's own middle, but for a constant [m].
    fn ahead(t: &Truck) -> f64 {
        middle(t).z - feet(t).iter().map(|f| f[1]).sum::<f64>() / 8.0
    }

    /// Standing still, the axles carry what the balance of the truck says, and
    /// the empty truck stands where its springs were cut to hold it.
    #[test]
    fn axle_loads_balance_the_weight() {
        let empty = flat(Drive::default());
        let g = empty.gauges();
        let kg = [0, 1, 2, 3].map(|k| g.axle_n(k) / G);
        println!("empty: {kg:.0?} kg, hubs {:.4?} m, moved {:.5?} m", g.hub_m, g.moved_m);
        assert!((kg.iter().sum::<f64>() / EMPTY_KG - 1.0).abs() < 1e-4);
        assert!(kg[1] == 0.0 && g.hub_m[1] - TYRE_R > 0.1);
        assert!(g.moved_m[1].abs() < 5e-4 && g.pitch_rad.abs() < 2e-4);

        let full = flat(FULL);
        let g = full.gauges();
        let kg = [0, 1, 2, 3].map(|k| g.axle_n(k) / G);
        println!(
            "full: {kg:.0?} kg ({:.0?} lb), body {:.1} mm down, nose {:.2} mrad down",
            kg.map(|v| v / 0.453_592_37),
            -g.moved_m[1] * 1e3,
            g.pitch_rad * 1e3
        );
        assert!((kg.iter().sum::<f64>() / full.mass_kg() - 1.0).abs() < 1e-4);
        // The regulator sets the lifting axle's share, and is still letting out the last of its air.
        assert!((kg[1] / (LIFT_LOAD / G) - 1.0).abs() < 0.01);
        assert!((kg[2] / kg[3] - 1.0).abs() < 0.005);
        // Locked wheels turn with the body, so they have rolled ahead as its nose went down.
        let feet = feet(&full);
        let ahead: [f64; 4] = core::array::from_fn(|k| 0.5 * (feet[2 * k][1] + feet[2 * k + 1][1]));
        let rolled = [0, 1, 2, 3].map(|k| g.hub_m[k] * g.pitch_rad);
        println!("feet {:.2?} mm ahead, by hand {:.2?}", ahead.map(|m| m * 1e3), rolled.map(|m| m * 1e3));
        assert!((0..4).all(|k| (ahead[k] / rolled[k] - 1.0).abs() < 0.08));
        // The rest is a balance on two supports, where the feet stand.
        let (steer, lift) = (STEER_Z + ahead[0], LIFT_Z + ahead[1]);
        let drive = TRUNNION_Z + 0.5 * (ahead[2] + ahead[3]);
        let front = (full.mass_kg() * (middle(&full).z - drive) - kg[1] * (lift - drive)) / (steer - drive);
        assert!((kg[0] / front - 1.0).abs() < 0.001, "{front}");
        assert!(kg[0] < 9_072.0 && kg[2] + kg[3] < 18_144.0);
    }

    /// The point of a walking beam: lift one drive axle and both still carry
    /// the same. Its rock is lightly damped, at 8 to 10 Hz on real trucks (the
    /// FHWA report, page 12).
    #[test]
    fn walking_beams_share_and_rock() {
        let mut t = flat(FULL);
        t.road.bumps.push(crate::road::Bump {
            at_m: DRIVE_Z[0],
            length_m: 1.2,
            height_m: 0.05,
            side: Wheels::Both,
        });
        run(&mut t, 6.0, FULL);
        let g = *t.gauges();
        println!(
            "one axle {:.0} mm up: {:.0} N and {:.0} N",
            (g.hub_m[2] - g.hub_m[3]) * 1e3,
            g.axle_n(2),
            g.axle_n(3)
        );
        assert!(g.hub_m[2] - g.hub_m[3] > 0.045);
        assert!((g.axle_n(2) / g.axle_n(3) - 1.0).abs() < 0.01);

        let mut t = flat(FULL);
        t.state.joint_velocity[BEAMS - 1] = 0.05;
        let (mut last, mut turns) = (0.0, Vec::new());
        let rest = t.state.joint_position[BEAMS - 1];
        for k in 0..240 {
            t.step(DT, FULL).unwrap();
            let q = t.state.joint_position[BEAMS - 1] - rest;
            if last < 0.0 && q >= 0.0 {
                turns.push(f64::from(k) - q / (q - last));
            }
            last = q;
        }
        let hz = (turns.len() - 1) as f64 / ((turns[turns.len() - 1] - turns[0]) * DT);
        // Two axles on their tyres either side of a pivot.
        let inertia = 40.0 + 2.0 * (18.0 + 850.0 * HALF_BEAM * HALF_BEAM);
        let by_hand =
            (2.0 * 4.0 * TYRE * HALF_BEAM * HALF_BEAM / inertia).sqrt() / core::f64::consts::TAU;
        println!("beams rock at {hz:.2} Hz, by hand {by_hand:.2} Hz");
        assert!((hz / by_hand - 1.0).abs() < 0.02);
        assert!((8.0..10.0).contains(&hz));
    }

    /// The body's slow motions with the dampers nearly off, against a rigid bar that can
    /// rise, pitch and go fore and aft on springs whose rates are those of spring
    /// and tyre in line. While the wheels roll it pitches about the middle of its
    /// mass. Once the brakes lock them the tyres hold it at the road, 2 m further
    /// down, and it rocks more slowly.
    #[test]
    fn the_body_bounces_at_the_pace_of_its_springs() {
        const RATE: usize = 60;
        const SECONDS: usize = 20;
        let slowest = [8.0, 0.0].map(|speed_m_s| {
            let mut t = flat(FULL);
            let drive = Drive { speed_m_s, ..FULL };
            for _ in 0..(6.0 / DT) as usize {
                t.step(DT, drive).unwrap();
                t.calm();
            }
            let inertia = t.model.links()[0].inertia();
            let (m, c) = (inertia.mass(), inertia.center_of_mass());
            let about = inertia.inertia_com().m[0];
            let axles = STEER_KG + LIFT_KG + TANDEM_KG;
            // How far the body's middle stands over the hubs and over the road.
            let (over, tall) = (c.y - t.gauges().hub_m[2], c.y);
            let inline = |a: f64, b: f64| a * b / (a + b);
            let bag = bag_rate(0.5 * (LIFT_LOAD - LIFT_KG * G));
            let held = if speed_m_s > 0.0 { 0.0 } else { HOLD };
            let mut stiff = [[0.0; 3]; 3];
            for (z, k, tyres) in [
                (STEER_Z, inline(2.0 * LEAVES.rate, 2.0 * WIDE_TYRE), 2.0),
                (LIFT_Z, inline(2.0 * bag, 2.0 * TYRE), 2.0),
                (TRUNNION_Z, inline(2.0 * SADDLES.rate, 8.0 * TYRE), 8.0),
            ] {
                // What each foot feels of a rise, a move forward and the nose going down.
                let (up, fore) = ([1.0, 0.0, c.z - z], [0.0, 1.0, -tall]);
                for i in 0..3 {
                    for j in 0..3 {
                        stiff[i][j] += k * up[i] * up[j] + held * tyres * fore[i] * fore[j];
                    }
                }
            }
            // The weight stands over the hubs and helps to topple it.
            stiff[2][2] -= m * G * over;
            // The axles go fore and aft with the body.
            let heavy = [
                [m, 0.0, 0.0],
                [0.0, m + axles, -axles * over],
                [0.0, -axles * over, about + axles * over * over],
            ];
            let left = |hz: f64| {
                let w = (core::f64::consts::TAU * hz).powi(2);
                let a: [[f64; 3]; 3] =
                    core::array::from_fn(|i| core::array::from_fn(|j| stiff[i][j] - w * heavy[i][j]));
                a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
                    - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
                    + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
            };
            let by_hand: Vec<f64> = (50..300)
                .map(|k| 0.01 * f64::from(k))
                .filter(|&hz| left(hz) * left(hz + 0.01) <= 0.0)
                .map(|hz| {
                    let (mut low, mut high) = (hz, hz + 0.01);
                    for _ in 0..30 {
                        let middle = 0.5 * (low + high);
                        if left(low) * left(middle) <= 0.0 {
                            high = middle;
                        } else {
                            low = middle;
                        }
                    }
                    low
                })
                .collect();
            assert!(by_hand.len() == 2, "{by_hand:?}");

            t.loss = 0.02;
            t.state.base.twist_body.linear.y = 0.05;
            t.state.base.twist_body.angular.x = 0.02;
            let mut film = Vec::new();
            for _ in 0..RATE * SECONDS {
                run(&mut t, 1.0 / RATE as f64, drive);
                let g = t.gauges();
                film.push([STEER_Z, TRUNNION_Z].map(|z| g.moved_m[1] - z * g.pitch_rad));
            }
            let mean = [0, 1].map(|k| film.iter().map(|m| m[k]).sum::<f64>() / film.len() as f64);
            let strength = |hz: f64| {
                (0..2)
                    .map(|k| {
                        let (mut re, mut im) = (0.0, 0.0);
                        for (j, m) in film.iter().enumerate() {
                            let u = j as f64 / film.len() as f64;
                            let window = 0.5 - 0.5 * (core::f64::consts::TAU * u).cos();
                            let turn = core::f64::consts::TAU * hz * j as f64 / RATE as f64;
                            re += window * (m[k] - mean[k]) * turn.cos();
                            im += window * (m[k] - mean[k]) * turn.sin();
                        }
                        re * re + im * im
                    })
                    .sum::<f64>()
            };
            for &want in &by_hand {
                let got = (0..400)
                    .map(|k| want * (0.8 + 0.001 * f64::from(k)))
                    .max_by(|&a, &b| strength(a).total_cmp(&strength(b)))
                    .unwrap();
                println!("at {speed_m_s} m/s the body moves at {got:.2} Hz, by hand {want:.2} Hz");
                assert!((got / want - 1.0).abs() < 0.04, "{got} against {want}");
            }
            by_hand[0]
        });
        assert!(slowest[1] < 0.8 * slowest[0], "{slowest:?}");
    }

    /// In a steady turn the wheels on the outside take the moment of the side
    /// force about the road, and in steady braking the front takes the moment
    /// of the braking force. The truck is calmed, so that both are steady, and the sums
    /// count what little the feet and the middle of the mass have moved.
    #[test]
    fn turning_and_braking_move_the_load_by_the_book() {
        let mut t = flat(FULL);
        let fast = Drive {
            speed_m_s: 8.0,
            ..FULL
        };
        run(&mut t, 4.0, fast);
        let turn = Drive {
            steer_rad: 0.13,
            ..fast
        };
        for _ in 0..(12.0 / DT) as usize {
            t.step(DT, turn).unwrap();
            t.calm();
        }
        let g = *t.gauges();
        let pull = 64.0 * 0.13_f64.tan() / (STEER_Z - TRUNNION_Z);
        let c = middle(&t);
        let feet = feet(&t);
        let moment: f64 = (0..8)
            .map(|k| (t.ends[k].x + feet[k][0]) * g.load_n[k / 2][k % 2])
            .sum();
        // A left turn throws the load to the right.
        let by_hand = t.mass_kg() * (G * c.x - pull * c.y);
        println!(
            "{:.2} g to the left: {:.1} kN m to the right, by hand {:.1}, body leans {:.2} degrees",
            pull / G,
            -moment / 1e3,
            -by_hand / 1e3,
            g.roll_rad.to_degrees()
        );
        assert!((moment / by_hand - 1.0).abs() < 0.02);
        assert!(g.roll_rad > 0.005, "a left turn leaves the left side high");

        let mut t = flat(FULL);
        let rest = *t.gauges();
        let was = ahead(&t);
        run(&mut t, 6.0, Drive { speed_m_s: 20.0, ..FULL });
        let mut speed = t.gauges().speed_m_s;
        for _ in 0..(3.0 / DT) as usize {
            speed -= 3.0 * DT;
            t.step(DT, Drive { speed_m_s: speed, ..FULL }).unwrap();
            t.calm();
        }
        let g = *t.gauges();
        let gained = g.axle_n(0) - rest.axle_n(0) + (g.axle_n(1) - rest.axle_n(1)) * (LIFT_Z - TRUNNION_Z) / (STEER_Z - TRUNNION_Z);
        let by_hand = t.mass_kg() * (3.0 * middle(&t).y + G * (ahead(&t) - was)) / (STEER_Z - TRUNNION_Z);
        println!(
            "braking at 3 m/s2: front gains {:.1} kN, by hand {:.1}, nose {:.2} degrees down",
            gained / 1e3,
            by_hand / 1e3,
            g.pitch_rad.to_degrees()
        );
        assert!((gained / by_hand - 1.0).abs() < 0.03);
        assert!((g.axle_n(2) / g.axle_n(3) - 1.0).abs() < 0.02);
        assert!(g.pitch_rad > rest.pitch_rad);
    }

    /// Asked for more than its tyres can do, the truck speeds up on the grip of its
    /// drive axles alone and keeps its place on the path; at a stop its wheels lock.
    #[test]
    fn it_speeds_up_no_harder_than_its_tyres_grip() {
        let mut t = flat(FULL);
        let weight = t.gauges().axle_n(2) + t.gauges().axle_n(3);
        run(&mut t, 2.0, Drive { speed_m_s: 25.0, ..FULL });
        let gained = 0.5 * t.gauges().speed_m_s;
        let most = FRICTION * weight / t.mass_kg();
        let slipped = t.gauges().moved_m[2];
        println!("speeds up at {gained:.2} m/s2; the drive axles' weight at rest would grip {most:.2}; slipped {slipped:.3} m");
        // The nose rises and puts more weight on them than they carry at rest.
        assert!(gained > 0.85 * most && gained < MOST_PULL);
        assert!(slipped.abs() < 0.2, "{slipped}");

        run(&mut t, 20.0, FULL);
        assert!(t.gauges().speed_m_s.abs() < 1e-9 && t.locked.is_some());
        let stood = t.gauges().moved_m[2];
        run(&mut t, 20.0, FULL);
        assert!((t.gauges().moved_m[2] - stood).abs() < 1e-3, "it creeps");
    }

    /// A street corner of 12 m, taken by a loaded truck at 4.5 m/s with a second to
    /// turn its wheels in, pushes it aside with 0.17 g. It leans, and stands.
    #[test]
    fn a_street_corner_does_not_tip_it() {
        let mut t = flat(FULL);
        let straight = Drive { speed_m_s: 4.5, ..FULL };
        run(&mut t, 4.0, straight);
        let wheels = ((STEER_Z - TRUNNION_Z) / 12.0).atan();
        let mut most = 0.0_f64;
        for k in 0..(8.0 / DT) as usize {
            let turned = (k as f64 * DT).min(1.0) * wheels;
            t.step(DT, Drive { steer_rad: turned, ..straight }).unwrap();
            most = most.max(t.gauges().roll_rad);
        }
        let g = t.gauges();
        println!(
            "{:.3} g: leans {:.2} degrees, {:.2} at most; the drive wheels carry {:.0} and {:.0} N on the inside",
            4.5 * 4.5 / 12.0 / G,
            g.roll_rad.to_degrees(),
            most.to_degrees(),
            g.load_n[2][0],
            g.load_n[3][0]
        );
        assert!(most < 0.12);
        assert!(g.load_n[2][0] > 0.0 && g.load_n[3][0] > 0.0);
    }

    /// Leaned on harder and harder, as on a tilt table, the loaded truck goes over
    /// once its inner drive wheels are off the road, "at only a few degrees of roll"
    /// (Winkler and Ervin, page 14). Of loaded trucks they say that logging trucks tip
    /// at 0.23 to 0.31 g and the best semitrailers at 0.5 g (page 3). A mixer of 31 t
    /// goes round 80 m at up to 55 km/h, which is 0.30 g (Actuators 14 (2025) 533,
    /// <https://www.mdpi.com/2076-0825/14/11/533>).
    #[test]
    fn it_tips_once_its_inner_drive_wheels_have_lifted() {
        let mut t = flat(FULL);
        let straight = Drive { speed_m_s: 8.0, ..FULL };
        run(&mut t, 4.0, straight);
        // 0.1 m/s^2 more every second.
        let (mut pull, mut lifted) = (0.0, None);
        let over = loop {
            let steer_rad = (pull * (STEER_Z - TRUNNION_Z) / 64.0_f64).atan();
            if t.step(DT, Drive { steer_rad, ..straight }).is_err() {
                break pull / G;
            }
            let g = t.gauges();
            if lifted.is_none() && g.load_n[2][0] == 0.0 && g.load_n[3][0] == 0.0 {
                lifted = Some((pull / G, g.roll_rad.to_degrees()));
            }
            pull += 0.1 * DT;
            assert!(pull < 6.0, "it never tips");
        };
        let (off, lean) = lifted.expect("it tipped with its inner wheels on the road");
        println!("inner drive wheels off at {off:.3} g and {lean:.1} degrees, over at {over:.3} g");
        assert!((0.2..0.3).contains(&off) && (2.0..8.0).contains(&lean));
        assert!((0.23..0.35).contains(&over) && over > off);
    }

    /// Concrete carried up one side of the drum leans the truck that way.
    #[test]
    fn a_load_to_one_side_leans_the_truck() {
        let t = flat(Drive {
            load_x_m: 0.25,
            ..FULL
        });
        let g = t.gauges();
        let moment: f64 = (0..4)
            .map(|k| {
                let out = if k < 2 { SINGLE_X } else { DUAL_X };
                out * (g.load_n[k][0] - g.load_n[k][1])
            })
            .sum();
        let by_hand = t.mass_kg() * G * middle(&t).x;
        println!(
            "0.25 m to the left: {:.1} kN m, by hand {:.1}, {:.2} degrees",
            moment / 1e3,
            by_hand / 1e3,
            g.roll_rad.to_degrees()
        );
        assert!((moment / by_hand - 1.0).abs() < 0.01);
        assert!(g.roll_rad < -0.005 && g.roll_rad > -0.06);
    }

    /// On a class B road the wheels' loads swing by some percent, more the
    /// faster the truck goes, and the empty truck's more than the full one's.
    #[test]
    fn the_road_shakes_it_harder_at_speed() {
        let swing = |drive: Drive| {
            let mut t = Truck::new(Road::new(CLASS_B, 1.95, 5), drive).unwrap();
            run(&mut t, 8.0, drive);
            let steps = (20.0 / DT) as usize;
            let mut sums = [[0.0; 2]; 4];
            let mut heave = [0.0; 2];
            for _ in 0..steps {
                t.step(DT, drive).unwrap();
                let g = t.gauges();
                for (k, s) in sums.iter_mut().enumerate() {
                    s[0] += g.axle_n(k);
                    s[1] += g.axle_n(k) * g.axle_n(k);
                }
                heave[0] += g.moved_m[1];
                heave[1] += g.moved_m[1] * g.moved_m[1];
            }
            let n = steps as f64;
            let spread = |s: [f64; 2]| (s[1] / n - (s[0] / n).powi(2)).max(0.0).sqrt();
            let share = sums.map(|s| spread(s) / (s[0] / n).max(1.0));
            println!(
                "{:.0} kg at {:.0} km/h: loads swing by {:.3?} of their mean, body by {:.1} mm",
                drive.load_kg,
                drive.speed_m_s * 3.6,
                share,
                spread(heave) * 1e3
            );
            share
        };
        let slow = swing(Drive { speed_m_s: 8.0, ..FULL });
        let fast = swing(Drive { speed_m_s: 22.0, ..FULL });
        let empty = swing(Drive { speed_m_s: 22.0, ..Drive::default() });
        assert!(fast[2] > slow[2] && fast[0] > slow[0]);
        assert!(empty[2] > fast[2]);
        assert!((0.03..0.35).contains(&fast[2]));
    }

    /// A speed bump: the axles meet it one after another, and halving the step
    /// changes the ride by very little.
    #[test]
    fn a_shorter_step_gives_the_same_ride() {
        let ride = |dt: f64| {
            let mut t = flat(FULL);
            let drive = Drive { speed_m_s: 6.0, ..FULL };
            t.bump(14.0, 3.7, 0.075, Wheels::Both);
            let clock = std::time::Instant::now();
            let steps = (5.0 / dt).round() as usize;
            let mut film = Vec::new();
            for k in 0..steps {
                t.step(dt, drive).unwrap();
                if (k + 1) % (0.025 / dt).round() as usize == 0 {
                    film.push(*t.gauges());
                }
            }
            println!(
                "{:.0} steps a second, {:.0} times as fast as life",
                steps as f64 / clock.elapsed().as_secs_f64(),
                5.0 / clock.elapsed().as_secs_f64()
            );
            film
        };
        let (coarse, fine) = (ride(DT), ride(0.5 * DT));
        let most = |f: &dyn Fn(&Gauges) -> f64| fine.iter().map(|g| f(g).abs()).fold(0.0, f64::max);
        let apart = |f: &dyn Fn(&Gauges) -> f64| {
            coarse
                .iter()
                .zip(&fine)
                .map(|(a, b)| (f(a) - f(b)).abs())
                .fold(0.0, f64::max)
        };
        let up = |g: &Gauges| g.hub_m[0] - TYRE_R;
        let when = |axle: usize| {
            (0..fine.len())
                .max_by(|&a, &b| fine[a].hub_m[axle].total_cmp(&fine[b].hub_m[axle]))
                .unwrap()
        };
        println!(
            "steer hub up {:.1} mm, peak load {:.0} N; a shorter step moves them {:.2} mm and {:.0} N",
            most(&up) * 1e3,
            most(&|g| g.axle_n(0)),
            apart(&up) * 1e3,
            apart(&|g| g.axle_n(0))
        );
        assert!(most(&up) > 0.045);
        assert!(apart(&up) < 0.02 * most(&up));
        assert!(apart(&|g| g.pitch_rad) < 0.02 * most(&|g| g.pitch_rad));
        assert!(when(0) < when(2) && when(2) < when(3));
    }

    /// The lifting axle comes down, takes its share, and goes up again.
    #[test]
    fn the_lifting_axle_takes_its_share_and_gives_it_back() {
        let mut t = flat(Drive { lift: 1.0, ..FULL });
        let (up, tandem) = (*t.gauges(), t.gauges().axle_n(2) + t.gauges().axle_n(3));
        run(&mut t, 20.0, FULL);
        let down = *t.gauges();
        println!(
            "hub {:.3} m up carries nothing and the tandem {:.0} N; down at {:.3} m, {:.0} N and {:.0} N",
            up.hub_m[1],
            tandem,
            down.hub_m[1],
            down.axle_n(1),
            down.axle_n(2) + down.axle_n(3)
        );
        assert!(up.axle_n(1) == 0.0);
        assert!((down.axle_n(1) / LIFT_LOAD - 1.0).abs() < 0.01);
        assert!(down.axle_n(2) + down.axle_n(3) < tandem - 0.5 * LIFT_LOAD);
        run(&mut t, 20.0, Drive { lift: 1.0, ..FULL });
        assert!((t.gauges().hub_m[1] - up.hub_m[1]).abs() < 1e-3);
    }

    #[test]
    fn it_refuses_what_a_mixer_cannot_do() {
        let mut t = flat(FULL);
        assert!(t.step(DT, Drive { load_kg: 40_000.0, ..FULL }).is_err());
        assert!(t.step(DT, Drive { load_kg: f64::NAN, ..FULL }).is_err());
    }
}
