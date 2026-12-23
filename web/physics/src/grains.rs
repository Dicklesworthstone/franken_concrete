//! Clinker nodules rolling in a slice of the kiln. The whole of this solver is
//! ours: FrankenSim has none for beds of grains.
//!
//! Grains are balls that push back like a spring and a dashpot when they touch,
//! hold each other by a sideways spring that slips at Coulomb's limit (Cundall
//! and Strack, Geotechnique 29 (1979) 47, <https://doi.org/10.1680/geot.1979.29.1.47>),
//! and resist rolling with a torque of fixed share, "model A" of Ai et al., Powder
//! Technology 206 (2011) 269, <https://doi.org/10.1016/j.powtec.2010.09.030>, which
//! stands for the corners real nodules have. The slice runs on into itself at
//! its two ends, so it has no side walls. Gravity leans by the kiln's slope and
//! walks the grains downhill.
//!
//! The kiln's frame, as in `src/models/kiln-dims.ts`: `x` down the axis, `y` up
//! square to it, `z` to the viewer, whose side of the shell goes down.
//!
//! The grains are softer than clinker, which keeps the steps long; at rest the
//! deepest overlap by one to three hundredths of their size. Air, dust, heat and
//! sticking are left out.

const G: f64 = 9.806_65;
const PI: f64 = core::f64::consts::PI;

/// Mass of a nodule's own volume [kg/m^3]: 1,400 loose in the bed, as
/// `KILN_MASS.bed` counts it, at a packing of 0.6.
const DENSITY: f64 = 1_400.0 / PACKING;
const PACKING: f64 = 0.6;
/// How springy a knock is: speed after over speed before. An assumption.
const BOUNCE: f64 = 0.3;
/// Friction between grains, and the share of the radius at which a grain
/// resists rolling. Assumptions, set together so that the rolling bed leans at
/// the 36 degrees of `KILN.repose`; a test measures it.
const GRIP: f64 = 0.45;
const ROLLING: f64 = 0.04;
/// The same on the shell. Its coating is clinker that has stuck, as rough as the
/// grains are large, so that they lodge in it instead of rolling along it. On a
/// smooth shell so thin a bed would slide to and fro instead of rolling.
const COATING: [f64; 2] = [1.0, 1.0];
/// Sideways stiffness against head-on stiffness, inside the 2/3 to 1 of Mindlin.
const SIDEWAYS: f64 = 0.8;
/// Steps in the shortest knock.
const STEPS_A_KNOCK: f64 = 18.0;
/// How far apart grains may be and still be on a list, in radii of the smallest.
/// A wider margin makes longer lists, a narrower one more of them.
const MARGIN: f64 = 0.7;
/// Shelves for the pairs that do not touch yet, by the gap between them.
const SHELVES: usize = 8;
/// The rows of cells that touch a cell's own and come after it, as steps in y and z.
const AHEAD: [(usize, isize); 4] = [(0, 1), (1, -1), (1, 0), (1, 1)];
/// Below this rate the rolling torque fades out [rad/s].
const ROLL_RATE: f64 = 0.3;
/// Most grains a slice may hold: `MAX_GRAINS` in `src/models/kiln-bed.ts`.
pub const MOST: usize = 6_000;

type V3 = [f64; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn times(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The short way round a slice that runs on into itself.
fn short_way(mut d: V3, length: f64) -> V3 {
    if d[0] > 0.5 * length {
        d[0] -= length;
    } else if d[0] < -0.5 * length {
        d[0] += length;
    }
    d
}

/// Numbers from a seed (Marsaglia's xorshift64*), so that a run can be repeated.
struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1_u64 << 53) as f64
    }
}

/// The slice and what is in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slice {
    /// Clear radius inside the lining, and the length of the slice [m].
    pub radius: f64,
    pub length: f64,
    /// Share of the bore the bed fills.
    pub fill: f64,
    /// Least and greatest radius of a grain [m].
    pub grains: [f64; 2],
    /// Drop per metre of kiln.
    pub slope: f64,
    pub seed: u64,
}

/// Two grains that touch, or have touched since the list was made.
#[derive(Clone, Copy)]
struct Pair {
    i: u32,
    j: u32,
    /// Sum of their radii, and the radius that rolling resistance works at [m].
    both: f64,
    arm: f64,
    damper: Damper,
    /// How far their sideways spring is wound.
    wound: V3,
}

/// Two grains that may touch before the list is made again.
#[derive(Clone, Copy)]
struct Near {
    i: u32,
    j: u32,
    both: f64,
}

/// A grain as the list looks at it, next to the others of its cell.
#[derive(Clone, Copy)]
struct Spot {
    at: V3,
    radius: f64,
    i: u32,
}

pub struct Bed {
    slice: Slice,
    at: Vec<V3>,
    speed: Vec<V3>,
    spin: Vec<V3>,
    push: Vec<V3>,
    twist: Vec<V3>,
    radius: Vec<f64>,
    mass: Vec<f64>,
    /// Friction and rolling resistance on the shell: [`COATING`], except in tests.
    coat: [f64; 2],
    /// Sideways spring of each grain on the wall.
    wall: Vec<V3>,
    pairs: Vec<Pair>,
    /// Pairs on shelf `k` were at least `k / SHELVES` of the margin apart.
    near: [Vec<Near>; SHELVES],
    /// How far apart grains may be and still be on a list, and how much of
    /// that they can have used up [m].
    skin: f64,
    used: f64,
    stiff: f64,
    /// The dashpot for a mass of 1 kg. It grows with the root of the mass.
    loss: f64,
    dt: f64,
    gravity: V3,
    /// Turn of the shell [rad].
    pub turn: f64,
    pub time: f64,
}

/// The dashpot between two bodies.
#[derive(Clone, Copy)]
struct Damper {
    loss: f64,
    /// Share of the push that is left when the dashpot works at the speed in
    /// the middle of the step instead of at its start. Without it a knock gives
    /// back less the longer the steps are.
    ease: f64,
}

impl Damper {
    /// For a knock in which this mass moves: of two grains, the product of
    /// their masses over the sum. `loss` is the dashpot for 1 kg.
    fn new(mass: f64, loss: f64, dt: f64) -> Self {
        let root = mass.sqrt();
        Self {
            loss: loss * root,
            ease: 1.0 / (1.0 + 0.5 * loss * dt / root),
        }
    }
}

/// What two bodies at a point do to each other: the force and the rolling
/// torque on the first, and the new sideways spring.
struct Knock {
    stiff: f64,
    damper: Damper,
    grip: f64,
    rolling: f64,
}

impl Knock {
    /// `n` points from the first body to the second, `past` is the speed of the
    /// second's surface over the first's, `roll` the first's spin less the second's.
    fn force(&self, deep: f64, n: V3, past: V3, roll: V3, arm: f64, wound: &mut V3, dt: f64) -> (V3, V3) {
        let closing = dot(past, n);
        let press = (self.stiff * deep - self.damper.loss * closing).max(0.0) * self.damper.ease;
        let slide = sub(past, times(n, closing));
        // The spring turns with the contact, then winds on.
        let mut w = sub(*wound, times(n, dot(*wound, n)));
        w = add(w, times(slide, dt));
        let stiff = SIDEWAYS * self.stiff;
        let loss = SIDEWAYS.sqrt() * self.damper.loss;
        let mut pull = add(times(w, stiff), times(slide, loss));
        let square = dot(pull, pull);
        let most = self.grip * press;
        // Most contacts hold, so the root is taken only where one slips.
        if square > most * most {
            pull = times(pull, most / square.sqrt());
            // Slipping: the spring keeps only what friction can hold.
            let wide = dot(w, w).sqrt() * stiff;
            if wide > most {
                w = times(w, most / wide);
            }
        }
        *wound = w;
        let fast = dot(roll, roll);
        let rate = if fast > ROLL_RATE * ROLL_RATE { fast.sqrt() } else { ROLL_RATE };
        let torque = times(roll, -self.rolling * arm * press / rate);
        (add(times(n, -press), pull), torque)
    }
}

impl Bed {
    /// Fills the slice with loose grains and lets them fall in a heap. Nothing
    /// turns yet.
    ///
    /// # Errors
    /// Sizes that make no bed, or more grains than [`MOST`].
    pub fn new(slice: Slice) -> Result<Self, String> {
        let [small, large] = slice.grains;
        if !(slice.radius.is_finite()
            && small > 0.0
            && large >= small
            && slice.radius > 8.0 * large
            && slice.length >= 8.0 * large
            && (0.01..=0.4).contains(&slice.fill)
            && slice.slope.abs() < 0.2)
        {
            return Err("The slice is too small for its grains, or its fill is out of range".into());
        }
        let volume = PACKING * slice.fill * PI * slice.radius * slice.radius * slice.length;
        // Mean cube of an even spread of radii.
        let cube = 0.25 * (small + large) * (small * small + large * large);
        let count = (volume / (4.0 / 3.0 * PI * cube)).round() as usize;
        if !(20..=MOST).contains(&count) {
            return Err(format!("The slice would hold {count} grains; it may hold 20 to {MOST}"));
        }
        let mut dice = Dice(slice.seed ^ 0x9E37_79B9_7F4A_7C15);
        if dice.0 == 0 {
            dice.0 = 1;
        }
        let radius: Vec<f64> = (0..count).map(|_| small + (large - small) * dice.roll()).collect();
        let mass: Vec<f64> = radius.iter().map(|r| DENSITY * 4.0 / 3.0 * PI * r.powi(3)).collect();
        // Rows wide enough for the largest, from the bottom of the bore up.
        let pitch = 2.05 * large;
        let columns = (slice.length / pitch) as usize;
        let mut at = Vec::with_capacity(count);
        let mut y = -slice.radius + 1.1 * large;
        'fill: while y < slice.radius {
            let half = (slice.radius - 1.05 * large).powi(2) - y * y;
            let half = half.max(0.0).sqrt();
            let across = (2.0 * half / pitch) as usize;
            for a in 0..across {
                for c in 0..columns {
                    if at.len() == count {
                        break 'fill;
                    }
                    let shake = [0.0; 3].map(|_: f64| 0.02 * large * (dice.roll() - 0.5));
                    at.push([
                        (c as f64 + 0.5) * slice.length / columns as f64 + shake[0],
                        y + shake[1],
                        -half + (a as f64 + 0.5) * 2.0 * half / across as f64 + shake[2],
                    ]);
                }
            }
            y += pitch;
        }
        if at.len() < count {
            return Err("The grains do not fit in the slice".into());
        }

        // Stiff enough that the weight of the bed presses the lowest grains together by
        // about a hundredth of their size.
        let heavy = DENSITY * 4.0 / 3.0 * PI * large.powi(3);
        let light = DENSITY * 4.0 / 3.0 * PI * small.powi(3);
        let layers = depth(slice.fill) * slice.radius / (2.0 * large);
        let stiff = heavy * G * layers / (0.02 * large);
        let knock = PI * (0.5 * light / stiff).sqrt();
        let lean = (1.0 + slice.slope * slice.slope).sqrt();
        let mut bed = Self {
            slice,
            speed: vec![[0.0; 3]; count],
            spin: vec![[0.0; 3]; count],
            push: vec![[0.0; 3]; count],
            twist: vec![[0.0; 3]; count],
            coat: COATING,
            wall: vec![[0.0; 3]; count],
            pairs: Vec::new(),
            near: Default::default(),
            // Never more than this, so that the slice is at least three cells long.
            skin: (MARGIN * small).min(0.6 * large),
            used: f64::INFINITY,
            at,
            radius,
            mass,
            stiff,
            loss: 2.0 * dashpot(BOUNCE) * stiff.sqrt(),
            dt: knock / STEPS_A_KNOCK,
            gravity: [G * slice.slope / lean, -G / lean, 0.0],
            turn: 0.0,
            time: 0.0,
        };
        bed.step(2.5, 0.0)?;
        bed.time = 0.0;
        Ok(bed)
    }

    /// Length of one step [s].
    #[must_use]
    pub fn dt(&self) -> f64 {
        self.dt
    }
    #[must_use]
    pub fn count(&self) -> usize {
        self.at.len()
    }
    /// Middle of every grain [m], `x` from 0 to the slice's length.
    #[must_use]
    pub fn places(&self) -> &[V3] {
        &self.at
    }
    #[must_use]
    pub fn radii(&self) -> &[f64] {
        &self.radius
    }

    /// Two grains that have just met.
    fn pair(&self, i: u32, j: u32) -> Pair {
        let [a, b] = [i as usize, j as usize];
        let (ri, rj) = (self.radius[a], self.radius[b]);
        let (mi, mj) = (self.mass[a], self.mass[b]);
        Pair {
            i,
            j,
            both: ri + rj,
            arm: ri * rj / (ri + rj),
            damper: Damper::new(mi * mj / (mi + mj), self.loss, self.dt),
            wound: [0.0; 3],
        }
    }

    /// Lists every two grains that could touch before the margin is used up:
    /// those that touch now, with the sideways springs they had, and the others
    /// on shelves by their gap.
    fn list(&mut self) {
        let Slice { radius, length, grains, .. } = self.slice;
        let reach = 2.0 * grains[1] + self.skin;
        let long = (length / reach) as usize;
        let wide = (2.0 * radius / reach) as usize;
        let cell = |p: &V3| {
            let x = ((p[0] / length * long as f64) as usize).min(long - 1);
            let [y, z] = [p[1], p[2]].map(|v| (((v / radius + 1.0) * 0.5 * wide as f64).max(0.0) as usize).min(wide - 1));
            (y * wide + z) * long + x
        };
        // The grains sorted by cell: cell `c` has the spots from `first[c]` to `first[c + 1]`.
        let homes: Vec<usize> = self.at.iter().map(cell).collect();
        let mut first = vec![0_usize; long * wide * wide + 1];
        for h in &homes {
            first[*h] += 1;
        }
        let mut sum = 0;
        for f in &mut first {
            sum += *f;
            *f = sum;
        }
        let mut spots = vec![Spot { at: [0.0; 3], radius: 0.0, i: 0 }; homes.len()];
        for (i, h) in homes.iter().enumerate().rev() {
            first[*h] -= 1;
            spots[first[*h]] = Spot { at: self.at[i], radius: self.radius[i], i: i as u32 };
        }

        // The old pairs of each first grain, chained from the last one back.
        let old = core::mem::take(&mut self.pairs);
        let mut last = vec![u32::MAX; homes.len()];
        let mut before = vec![u32::MAX; old.len()];
        for (k, p) in old.iter().enumerate() {
            before[k] = core::mem::replace(&mut last[p.i as usize], k as u32);
        }

        let mut pairs = Vec::with_capacity(old.len());
        let mut near = core::mem::take(&mut self.near);
        near.iter_mut().for_each(Vec::clear);
        for c in 0..long * wide * wide {
            let [from, to] = [first[c], first[c + 1]];
            if from == to {
                continue;
            }
            // What lies ahead of this cell: the next one in its row, and three in each of the
            // rows after it. So every two cells that touch are looked at once.
            let [x, z, y] = [c % long, c / long % wide, c / long / wide];
            let mut runs = [[0_usize; 2]; 9];
            let mut count = 0;
            let mut ahead = |row: usize, a: usize, b: usize| {
                let run = [first[row + a], first[row + b + 1]];
                if run[0] < run[1] {
                    runs[count] = run;
                    count += 1;
                }
            };
            let next = if x + 1 < long { x + 1 } else { 0 };
            ahead(c - x, next, next);
            for (up, over) in AHEAD {
                let (y, z) = (y + up, z.wrapping_add_signed(over));
                if y >= wide || z >= wide {
                    continue;
                }
                let row = (y * wide + z) * long;
                ahead(row, x.saturating_sub(1), (x + 1).min(long - 1));
                if x == 0 {
                    ahead(row, long - 1, long - 1);
                } else if x == long - 1 {
                    ahead(row, 0, 0);
                }
            }
            for s in from..to {
                let a = spots[s];
                for k in 0..=count {
                    let [start, end] = if k == 0 { [s + 1, to] } else { runs[k - 1] };
                    for b in &spots[start..end] {
                        let d = short_way(sub(b.at, a.at), length);
                        let both = a.radius + b.radius;
                        let square = dot(d, d);
                        if square >= (both + self.skin) * (both + self.skin) {
                            continue;
                        }
                        let (i, j) = (a.i.min(b.i), a.i.max(b.i));
                        if square < both * both {
                            let mut pair = self.pair(i, j);
                            let mut o = last[i as usize];
                            while let Some(p) = old.get(o as usize) {
                                if p.j == j {
                                    pair.wound = p.wound;
                                    break;
                                }
                                o = before[o as usize];
                            }
                            pairs.push(pair);
                        } else {
                            let shelf = (square.sqrt() - both) / self.skin * SHELVES as f64;
                            near[(shelf as usize).min(SHELVES - 1)].push(Near { i, j, both });
                        }
                    }
                }
            }
        }
        self.pairs = pairs;
        self.near = near;
        self.used = 0.0;
    }

    /// From grain `i` to grain `j`, the short way round the slice.
    fn between(&self, i: usize, j: usize) -> V3 {
        short_way(sub(self.at[j], self.at[i]), self.slice.length)
    }

    /// Moves the pairs that have met since the last step from their shelves to
    /// the list of those that touch.
    fn meet(&mut self) {
        let mut near = core::mem::take(&mut self.near);
        for (k, shelf) in near.iter_mut().enumerate() {
            // Not enough of the margin is used up for these to have met.
            if self.used <= k as f64 / SHELVES as f64 * self.skin {
                break;
            }
            let mut o = 0;
            while let Some(&p) = shelf.get(o) {
                let d = self.between(p.i as usize, p.j as usize);
                if dot(d, d) < p.both * p.both {
                    let pair = self.pair(p.i, p.j);
                    self.pairs.push(pair);
                    shelf.swap_remove(o);
                } else {
                    o += 1;
                }
            }
        }
        self.near = near;
    }

    /// Adds the forces and torques of every touch, with the shell turning at `rate`.
    fn load(&mut self, rate: f64) {
        self.meet();
        let (stiff, dt, length) = (self.stiff, self.dt, self.slice.length);
        // Cut to one length, so that one check of an index does for all of them.
        let count = self.at.len();
        let (at, radius) = (&self.at[..count], &self.radius[..count]);
        let (speed, spin) = (&self.speed[..count], &self.spin[..count]);
        let (push, twist) = (&mut self.push[..count], &mut self.twist[..count]);
        for p in &mut self.pairs {
            let (i, j) = (p.i as usize, p.j as usize);
            let d = short_way(sub(at[j], at[i]), length);
            let square = dot(d, d);
            if square >= p.both * p.both {
                p.wound = [0.0; 3];
                continue;
            }
            let apart = square.sqrt().max(1e-9);
            let n = times(d, 1.0 / apart);
            let (ri, rj) = (radius[i], radius[j]);
            let past = sub(sub(speed[j], speed[i]), cross(add(times(spin[i], ri), times(spin[j], rj)), n));
            let knock = Knock {
                stiff,
                damper: p.damper,
                grip: GRIP,
                rolling: ROLLING,
            };
            let roll = sub(spin[i], spin[j]);
            let (f, t) = knock.force(p.both - apart, n, past, roll, p.arm, &mut p.wound, dt);
            push[i] = add(push[i], f);
            push[j] = sub(push[j], f);
            let turn = cross(n, f);
            twist[i] = add(twist[i], add(times(turn, ri), t));
            twist[j] = add(twist[j], sub(times(turn, rj), t));
        }

        let [grip, rolling] = self.coat;
        let (mass, wall) = (&self.mass[..count], &mut self.wall[..count]);
        for i in 0..count {
            let (p, r) = (at[i], radius[i]);
            let room = self.slice.radius - r;
            let square = p[1] * p[1] + p[2] * p[2];
            if square <= room * room {
                wall[i] = [0.0; 3];
                continue;
            }
            let out = square.sqrt();
            let n = [0.0, p[1] / out, p[2] / out];
            // The shell's surface turns from +y towards +z.
            let shell = times([0.0, -n[2], n[1]], rate * self.slice.radius);
            let past = sub(sub(shell, speed[i]), cross(times(spin[i], r), n));
            let knock = Knock {
                stiff,
                damper: Damper::new(mass[i], self.loss, dt),
                grip,
                rolling,
            };
            let roll = sub(spin[i], [rate, 0.0, 0.0]);
            let (f, t) = knock.force(out - room, n, past, roll, r, &mut wall[i], dt);
            push[i] = add(push[i], f);
            twist[i] = add(twist[i], add(times(cross(n, f), r), t));
        }
    }

    /// Moves on by `seconds`, to the nearest whole step, with the shell turning
    /// at `rate` [rad/s], the viewer's side down when it is positive.
    ///
    /// # Errors
    /// A time or a rate that is not a number, or a grain that has left the shell.
    pub fn step(&mut self, seconds: f64, rate: f64) -> Result<(), String> {
        if !(seconds.is_finite() && seconds >= 0.0 && rate.is_finite() && rate.abs() < 2.0) {
            return Err("Time and rate must be numbers, and the shell must turn slowly".into());
        }
        for _ in 0..(seconds / self.dt).round() as usize {
            self.tick(rate);
        }
        let most = self.slice.radius + self.slice.grains[1];
        if self.at.iter().any(|p| !(p[0].is_finite() && p[1] * p[1] + p[2] * p[2] < most * most)) {
            return Err("A grain has gone through the shell".into());
        }
        Ok(())
    }

    fn tick(&mut self, rate: f64) {
        if self.used >= self.skin {
            self.list();
        }
        self.load(rate);
        let (dt, long) = (self.dt, self.slice.length);
        let fall = times(self.gravity, dt);
        let count = self.at.len();
        let (radius, mass) = (&self.radius[..count], &self.mass[..count]);
        let (at, speed, spin) = (&mut self.at[..count], &mut self.speed[..count], &mut self.spin[..count]);
        let (push, twist) = (&mut self.push[..count], &mut self.twist[..count]);
        let mut fast = 0.0_f64;
        for i in 0..count {
            let m = mass[i];
            let turn = 0.4 * m * radius[i] * radius[i];
            speed[i] = add(speed[i], add(times(push[i], dt / m), fall));
            spin[i] = add(spin[i], times(twist[i], dt / turn));
            push[i] = [0.0; 3];
            twist[i] = [0.0; 3];
            let mut p = add(at[i], times(speed[i], dt));
            if p[0] < 0.0 {
                p[0] += long;
            } else if p[0] >= long {
                p[0] -= long;
            }
            at[i] = p;
            fast = fast.max(dot(speed[i], speed[i]));
        }
        // Two grains can close at twice the speed of the fastest.
        self.used += 2.0 * fast.sqrt() * dt;
        self.turn += rate * dt;
        self.time += dt;
    }

    /// Angle from straight down to the middle of the bed, up the rising side
    /// [rad]. A flat bed's surface leans by the same angle.
    #[must_use]
    pub fn lean(&self) -> f64 {
        let (mut y, mut z) = (0.0, 0.0);
        for (p, m) in self.at.iter().zip(&self.mass) {
            y += m * p[1];
            z += m * p[2];
        }
        (-z).atan2(-y)
    }

    /// Energy of the bed: moving, height, and what the springs hold [J].
    #[must_use]
    pub fn energy(&self) -> f64 {
        let mut sum = 0.0;
        for i in 0..self.at.len() {
            let (m, r) = (self.mass[i], self.radius[i]);
            sum += 0.5 * m * dot(self.speed[i], self.speed[i])
                + 0.2 * m * r * r * dot(self.spin[i], self.spin[i])
                - m * self.gravity[1] * (self.at[i][1] + self.slice.radius);
            let deep = self.at[i][1].hypot(self.at[i][2]) + r - self.slice.radius;
            if deep > 0.0 {
                sum += 0.5 * self.stiff * (deep * deep + SIDEWAYS * dot(self.wall[i], self.wall[i]));
            }
        }
        for p in &self.pairs {
            let (i, j) = (p.i as usize, p.j as usize);
            let d = self.between(i, j);
            let deep = p.both - dot(d, d).sqrt();
            if deep > 0.0 {
                sum += 0.5 * self.stiff * (deep * deep + SIDEWAYS * dot(p.wound, p.wound));
            }
        }
        sum
    }
}

/// Depth of a flat bed that fills this share of a bore, in radii of the bore.
fn depth(fill: f64) -> f64 {
    // Half the angle that the bed takes up, seen from the bore's middle.
    let (mut low, mut high) = (0.0, PI);
    for _ in 0..60 {
        let half = 0.5 * (low + high);
        if half - half.sin() * half.cos() < fill * PI {
            low = half;
        } else {
            high = half;
        }
    }
    1.0 - low.cos()
}

/// Share of critical damping at which two grains that meet part at `bounce` of
/// their speed. They let go as soon as they would have to pull, which is before
/// the spring is back at its length: Schwager and Poeschel, Granular Matter 9
/// (2007) 465, <https://arxiv.org/abs/cond-mat/0701278>.
fn dashpot(bounce: f64) -> f64 {
    let back = |z: f64| {
        let w = (1.0 - z * z).sqrt();
        (-z / w * (PI - (2.0 * z * w).atan2(1.0 - 2.0 * z * z))).exp()
    };
    let (mut low, mut high) = (0.0, 0.999);
    for _ in 0..60 {
        let middle = 0.5 * (low + high);
        if back(middle) > bounce {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 3.6 turns a minute.
    const RATE: f64 = 3.6 * PI / 30.0;

    fn slice() -> Slice {
        Slice {
            radius: 1.97,
            length: 0.8,
            fill: 0.09,
            grains: [0.036, 0.06],
            slope: 0.035,
            seed: 7,
        }
    }

    /// A bed with a handful of grains placed by hand and no gravity.
    fn bare(at: &[V3], radius: f64) -> Bed {
        let mut b = Bed::new(Slice { fill: 0.03, slope: 0.0, ..slice() }).unwrap();
        let n = at.len();
        b.at = at.to_vec();
        b.speed = vec![[0.0; 3]; n];
        b.spin = vec![[0.0; 3]; n];
        b.push = vec![[0.0; 3]; n];
        b.twist = vec![[0.0; 3]; n];
        b.wall = vec![[0.0; 3]; n];
        b.radius = vec![radius; n];
        b.mass = vec![DENSITY * 4.0 / 3.0 * PI * radius.powi(3); n];
        b.pairs.clear();
        b.used = f64::INFINITY;
        b.gravity = [0.0; 3];
        b
    }

    /// Two grains that meet head on part at the share of their speed they were given.
    #[test]
    fn a_knock_gives_back_its_share() {
        let mut b = bare(&[[0.3, 0.0, 0.0], [0.42, 0.0, 0.0]], 0.05);
        b.speed = vec![[0.5, 0.0, 0.0], [-0.5, 0.0, 0.0]];
        b.step(0.2, 0.0).unwrap();
        let back = (b.speed[1][0] - b.speed[0][0]) / 1.0;
        println!("bounce {back:.4} against {BOUNCE}");
        assert!((back / BOUNCE - 1.0).abs() < 0.05);
        assert!((b.speed[0][0] + b.speed[1][0]).abs() < 1e-12);
    }

    /// Where in a step two grains meet must not matter much, and not at all on the mean.
    #[test]
    fn knocks_give_back_their_share_on_the_mean() {
        let mut all = Vec::new();
        for k in 0..20 {
            let mut b = bare(&[[0.3, 0.0, 0.0], [0.42 + 7e-4 * f64::from(k), 0.0, 0.0]], 0.05);
            b.speed = vec![[0.5, 0.0, 0.0], [-0.5, 0.0, 0.0]];
            b.step(0.2, 0.0).unwrap();
            all.push(b.speed[1][0] - b.speed[0][0]);
        }
        let mean = all.iter().sum::<f64>() / 20.0;
        println!("20 knocks give back {mean:.4} on the mean, against {BOUNCE}: {all:.3?}");
        assert!((mean / BOUNCE - 1.0).abs() < 0.02);
        assert!(all.iter().all(|v| (v / BOUNCE - 1.0).abs() < 0.1));
    }

    /// One grain let go on a smooth shell that stands still rolls down it: a ball that does not
    /// slip gains 5/7 of the slope's pull, less what rolling costs it.
    #[test]
    fn a_grain_rolls_down_the_shell() {
        let r = 0.05;
        let from = 40.0 * PI / 180.0;
        let hang = slice().radius - r;
        let mut b = bare(&[[0.3, -hang * from.cos(), hang * from.sin()]], r);
        b.coat = [0.8, 0.2];
        b.gravity = [0.0, -G, 0.0];
        b.step(0.25, 0.0).unwrap();
        let v = dot(b.speed[0], b.speed[0]).sqrt();
        // Integrate the same balance along the arc.
        let (mut a, mut u) = (from, 0.0_f64);
        let h = 1e-5;
        for _ in 0..(b.time / h) as usize {
            let press = G * a.cos() + u * u / hang;
            u += h * 5.0 / 7.0 * (G * a.sin() - b.coat[1] * press);
            a -= h * u / hang;
        }
        println!("rolls at {v:.4} m/s after {:.3} s, by the balance {u:.4}", b.time);
        assert!((v / u - 1.0).abs() < 0.03);
        assert!((b.spin[0][0].abs() * r / v - 1.0).abs() < 0.03);
    }

    /// With the shell still, nothing feeds the bed: its energy only falls.
    #[test]
    fn a_still_bed_only_loses_energy() {
        let mut b = Bed::new(slice()).unwrap();
        b.step(3.0, RATE).unwrap();
        // Gravity along the axis is left out, since the slice runs on into itself.
        b.gravity[0] = 0.0;
        let mut last = b.energy();
        let first = last;
        let mut worst = 0.0_f64;
        for _ in 0..200 {
            b.step(0.01, 0.0).unwrap();
            let now = b.energy();
            worst = worst.max((now - last) / first);
            last = now;
        }
        println!("energy {first:.1} J falls to {last:.1} J; largest rise in 10 ms {:.2e} of it", worst);
        assert!(last < first);
        assert!(worst < 1e-4);
    }

    /// The bed rolls at the angle its material keeps, and most of the overlaps stay small.
    #[test]
    fn the_rolling_bed_keeps_its_angle_of_repose() {
        let mut b = Bed::new(slice()).unwrap();
        b.step(12.0, RATE).unwrap();
        let (mut sum, mut low, mut high) = (0.0, f64::INFINITY, f64::NEG_INFINITY);
        for _ in 0..80 {
            b.step(0.1, RATE).unwrap();
            let lean = b.lean() * 180.0 / PI;
            sum += lean;
            (low, high) = (low.min(lean), high.max(lean));
        }
        let mut deepest = 0.0_f64;
        for p in &b.pairs {
            let (i, j) = (p.i as usize, p.j as usize);
            let d = b.between(i, j);
            let both = b.radius[i] + b.radius[j];
            deepest = deepest.max((both - dot(d, d).sqrt()) / both);
        }
        let mean = sum / 80.0;
        println!("{} grains lean {mean:.1} degrees ({low:.1} to {high:.1}); deepest overlap {:.1} %", b.count(), 1e2 * deepest);
        assert!((mean - 36.0).abs() < 2.0);
        assert!(deepest < 0.1);
    }

    /// Every two grains that touch are on the list, once.
    #[test]
    fn the_list_misses_no_touch() {
        let mut b = Bed::new(slice()).unwrap();
        b.step(2.0, RATE).unwrap();
        let (mut lists, mut most) = (0, 0);
        for _ in 0..200 {
            let mut touch = Vec::new();
            for i in 0..b.count() {
                for j in i + 1..b.count() {
                    let d = b.between(i, j);
                    let both = b.radius[i] + b.radius[j];
                    if dot(d, d) < both * both {
                        touch.push((i as u32, j as u32));
                    }
                }
            }
            let used = b.used;
            b.tick(RATE);
            lists += usize::from(b.used < used);
            most = most.max(touch.len());
            let mut listed: Vec<_> = b.pairs.iter().map(|p| (p.i, p.j)).collect();
            listed.sort_unstable();
            assert!(listed.windows(2).all(|w| w[0] != w[1]), "a pair is listed twice");
            assert!(touch.iter().all(|t| listed.binary_search(t).is_ok()), "a touch is not listed");
        }
        println!("{lists} lists in 200 steps, up to {most} touch");
        assert!(lists > 1 && most > b.count());
    }

    #[test]
    fn the_springs_suit_the_depth_of_the_bed() {
        assert!((depth(0.5) - 1.0).abs() < 1e-9);
        for fill in [0.03, 0.06, 0.12] {
            // The share of the circle that a cap of this height cuts off.
            let d = depth(fill);
            let cap = (1.0 - d).acos() - (1.0 - d) * (d * (2.0 - d)).sqrt();
            assert!((cap / PI - fill).abs() < 1e-9);

            let b = Bed::new(Slice { fill, ..slice() }).unwrap();
            let mut deep: Vec<f64> = b
                .pairs
                .iter()
                .map(|p| {
                    let d = b.between(p.i as usize, p.j as usize);
                    1.0 - dot(d, d).sqrt() / p.both
                })
                .filter(|d| *d > 0.0)
                .collect();
            deep.sort_by(f64::total_cmp);
            let deep = deep[deep.len() * 99 / 100];
            println!("{:.0} % full, {} grains at rest: 99 of 100 overlaps are under {:.2} %", 1e2 * fill, b.count(), 1e2 * deep);
            assert!((0.005..0.025).contains(&deep));
        }
    }

    /// The slice behind the page's "nodules" stays within reach of a slow computer. This counts
    /// the work, because time depends on what else the machine is doing.
    #[test]
    fn the_nodules_on_the_page_ask_for_little() {
        let mut b = Bed::new(Slice { length: 1.1, fill: 0.06, grains: [0.03, 0.05], ..slice() }).unwrap();
        b.step(4.0, RATE).unwrap();
        let steps = (1.0 / b.dt).round() as usize;
        let (mut lists, mut pairs) = (0, 0);
        for _ in 0..steps {
            let used = b.used;
            b.tick(RATE);
            lists += usize::from(b.used < used);
            pairs += b.pairs.len();
        }
        let each = pairs as f64 / (steps * b.count()) as f64;
        println!("{} grains: {steps} steps and {lists} lists a second, {each:.2} pairs a step for each grain", b.count());
        assert!(steps < 4_000);
        assert!(lists < 400);
        assert!(each < 1.6);
    }

    #[test]
    fn the_same_seed_gives_the_same_bed() {
        let run = |seed| {
            let mut b = Bed::new(Slice { fill: 0.04, seed, ..slice() }).unwrap();
            b.step(0.5, RATE).unwrap();
            b.at
        };
        assert_eq!(run(3), run(3));
        assert_ne!(run(3), run(4));
    }

    #[test]
    fn it_refuses_what_it_cannot_hold() {
        assert!(Bed::new(Slice { length: 30.0, ..slice() }).is_err());
        assert!(Bed::new(Slice { grains: [0.5, 0.6], ..slice() }).is_err());
        let mut b = Bed::new(Slice { fill: 0.03, ..slice() }).unwrap();
        assert!(b.step(f64::NAN, 0.0).is_err());
    }

    #[test]
    fn it_steps_fast_enough() {
        let mut b = Bed::new(slice()).unwrap();
        b.step(4.0, RATE).unwrap();
        let start = std::time::Instant::now();
        b.step(4.0, RATE).unwrap();
        let took = start.elapsed().as_secs_f64();
        println!("{} grains, {} on the list, dt {:.2e} s: {:.0} steps a second, {:.1} times real time", b.count(), b.pairs.len(), b.dt, 4.0 / b.dt / took, 4.0 / took);
    }
}
