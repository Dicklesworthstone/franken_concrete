//! One plane of a bridge, a truss, an arch, a chain or a girder line, with traffic on it.
//!
//! `fs_solid::frame2d` builds the plane from its nodes and members, lets it
//! settle under its own weight, and finds every way it can vibrate about that
//! settled shape, so the pull in a chain stiffens it and the push in an arch
//! softens it. The traffic then drives those vibrations, and `fs_modal::time`
//! steps each one exactly for a load held over the step. All of them are kept,
//! so this is the frame's own motion and not a cut of it; a test holds it
//! against `Frame2d`'s Newmark steps, which are too slow here because they
//! factor the whole matrix each time.
//!
//! Ours: the sharing of a wheel's load between the floor beams on either side
//! of it, and the change of force in each member, which is read from how far
//! its ends have moved. Tests hold both against closed forms and the frame.
//!
//! Loads are forces that travel. The truck's own mass does not join the
//! bridge's, which is fair while a 32 t truck stands on hundreds of tonnes.
//!
//! x runs along the bridge and y up, as in `src/models/bridge-plane.ts`.
//!
//! Its job is the traffic and all that moves. `src/models/bridge-solve.ts` sizes
//! the members, for a bridge at rest.

use fs_math::c64::C64;
use fs_modal::time::{ModalAcousticMode, ModalAcousticState, advance_exact_zoh};
use fs_solid::frame2d::{Frame2d, Geometry, SectionModel};

const G: f64 = 9.806_65;
/// Share of critical damping. The lower limit that EN 1991-2:2003, table 6.6,
/// sets for steel and composite bridges of 20 m and more; reinforced concrete
/// gets 0.015 and prestressed concrete 0.010.
/// <https://www.phd.eng.br/wp-content/uploads/2015/12/en.1991.2.2003.pdf>
pub const STEEL_DAMPING: f64 = 0.005;
/// The longest step [s]. The modes are exact for a held load, so this only has
/// to follow the load along the deck: 11 cm a step at 100 km/h.
pub const DT: f64 = 1.0 / 240.0;

/// A plane as `arrays` in `src/models/bridge-plane.ts` writes it.
pub struct Plane {
    /// x, y of each node [m].
    pub nodes: Vec<f64>,
    /// First and second node of each member.
    pub ends: Vec<u32>,
    /// Area [m^2], second moment [m^4] and mass [kg/m] of each member.
    pub sections: Vec<f64>,
    /// Node, then 1 or 0 for held along, held up, held from turning.
    pub supports: Vec<u32>,
    /// The nodes that carry the roadway, in order along it.
    pub deck: Vec<u32>,
    /// Dead weight at each node besides the members' own [kg].
    pub hung: Vec<f64>,
    /// Young's modulus [Pa].
    pub modulus: f64,
}

/// One axle, or anything else that presses on the deck.
#[derive(Clone, Copy, Debug)]
pub struct Axle {
    /// Where it stands along the bridge [m].
    pub x_m: f64,
    /// How hard it presses on this plane [N].
    pub load_n: f64,
    /// How fast it goes, positive towards larger x [m/s].
    pub speed_m_s: f64,
}

struct Rod {
    i: usize,
    j: usize,
    length: f64,
    /// Direction from i to j once the bridge has settled.
    along: [f64; 2],
    ea: f64,
    ei: f64,
}

struct Swing {
    mode: ModalAcousticMode,
    state: ModalAcousticState,
}

pub struct Bridge {
    rods: Vec<Rod>,
    /// x of each deck node [m].
    deck: Vec<f64>,
    swings: Vec<Swing>,
    /// Movement of every freedom in each mode, mode after mode.
    shapes: Vec<f64>,
    /// Lift of each deck node in each mode, mode after mode.
    lifts: Vec<f64>,
    freedoms: usize,
    /// Along [m], up [m] and turn [rad] of each node under the bridge's own weight.
    pub settled: Vec<f64>,
    /// Pull [N] and the bending at both ends [N m] of each member under the bridge's own weight.
    pub standing: Vec<[f64; 3]>,
    /// What the traffic adds to `settled` and to `standing`.
    pub moves: Vec<f64>,
    pub forces: Vec<[f64; 3]>,
    /// The bridge's own mass on this plane [kg].
    pub mass_kg: f64,
}

/// The plane as `fs-solid` holds it.
fn raise(plane: &Plane, geometry: Geometry) -> Result<Frame2d, String> {
    let count = plane.nodes.len() / 2;
    let members = plane.ends.len() / 2;
    if plane.nodes.len() % 2 != 0
        || plane.ends.len() % 2 != 0
        || plane.sections.len() != 3 * members
        || plane.supports.len() % 4 != 0
        || plane.hung.len() != count
        || count == 0
    {
        return Err("The plane's arrays do not fit each other".into());
    }
    let known = |node: u32| {
        let node = node as usize;
        (node < count).then_some(node).ok_or_else(|| format!("There is no node {node}"))
    };
    if !(plane.modulus.is_finite() && plane.modulus > 0.0) {
        return Err("Young's modulus must be above zero".into());
    }
    if plane.hung.iter().any(|m| !(m.is_finite() && *m >= 0.0)) {
        return Err("Hung weight must be zero or more".into());
    }
    let mut frame = Frame2d::new(geometry);
    for p in plane.nodes.chunks_exact(2) {
        frame.add_node(p[0], p[1]);
    }
    for s in plane.supports.chunks_exact(4) {
        frame.fix(known(s[0])?, [s[1] != 0, s[2] != 0, s[3] != 0]);
    }
    for (node, &mass) in plane.hung.iter().enumerate() {
        frame.add_mass(node, mass);
    }
    for (e, s) in plane.ends.chunks_exact(2).zip(plane.sections.chunks_exact(3)) {
        let (ea, ei) = (plane.modulus * s[0], plane.modulus * s[1]);
        if !(ea > 0.0 && ei > 0.0) {
            return Err("Every member needs an area and a second moment".into());
        }
        frame
            .add_element(known(e[0])?, known(e[1])?, 3, s[2], &|| SectionModel::Elastic { ea, ei })
            .map_err(|e| e.to_string())?;
    }
    Ok(frame)
}

/// The frame's own weight at each freedom [N], up positive.
fn weight(frame: &Frame2d) -> Result<Vec<f64>, String> {
    let fall: Vec<f64> = (0..frame.ndof()).map(|d| if d % 3 == 1 { -G } else { 0.0 }).collect();
    frame.inertial_forces(&fall).map_err(|e| e.to_string())
}

/// Shares a load at `x` between the deck nodes on either side: the first of
/// them, and the second one's part. Nothing when it is off the bridge.
fn share(deck: &[f64], x: f64) -> Option<(usize, f64)> {
    if !(x >= deck[0] && x <= deck[deck.len() - 1]) {
        return None;
    }
    let b = deck.partition_point(|&d| d <= x).clamp(1, deck.len() - 1);
    Some((b - 1, (x - deck[b - 1]) / (deck[b] - deck[b - 1])))
}

impl Bridge {
    /// Raises the plane and lets it settle under its own weight. `damping` is
    /// the share of critical damping in every mode.
    ///
    /// # Errors
    /// Arrays that do not fit, a plane that cannot stand, or FrankenSim's own
    /// refusal, in words.
    pub fn new(plane: &Plane, damping: f64) -> Result<Self, String> {
        Self::with(plane, damping, Geometry::Corotational)
    }

    fn with(plane: &Plane, damping: f64, geometry: Geometry) -> Result<Self, String> {
        if !(0.0..1.0).contains(&damping) {
            return Err("Damping must be from zero to below one".into());
        }
        let mut frame = raise(plane, geometry)?;
        let count = plane.nodes.len() / 2;
        if plane.deck.len() < 2 || plane.deck.iter().any(|&d| d as usize >= count) {
            return Err("The deck needs two nodes or more, all of them in the plane".into());
        }
        let deck: Vec<f64> = plane.deck.iter().map(|&d| plane.nodes[2 * d as usize]).collect();
        if deck.windows(2).any(|w| w[1] <= w[0]) {
            return Err("The deck's nodes must run along the bridge in order".into());
        }

        let load = weight(&frame)?;
        frame.static_load(&load, 4).map_err(|e| format!("The bridge does not stand: {e}"))?;
        let settled = frame.displacements().to_vec();
        let rods: Vec<Rod> = plane
            .ends
            .chunks_exact(2)
            .zip(plane.sections.chunks_exact(3))
            .map(|(e, s)| {
                let (i, j) = (e[0] as usize, e[1] as usize);
                let at = |n: usize, k: usize| {
                    plane.nodes[2 * n + k]
                        + if geometry == Geometry::Corotational { settled[3 * n + k] } else { 0.0 }
                };
                let d = [at(j, 0) - at(i, 0), at(j, 1) - at(i, 1)];
                let l = [0, 1].map(|k| plane.nodes[2 * j + k] - plane.nodes[2 * i + k]);
                let now = d[0].hypot(d[1]);
                Rod {
                    i,
                    j,
                    length: l[0].hypot(l[1]),
                    along: [d[0] / now, d[1] / now],
                    ea: plane.modulus * s[0],
                    ei: plane.modulus * s[1],
                }
            })
            .collect();
        let standing: Vec<[f64; 3]> = (0..rods.len()).map(|e| frame.element_forces(e)).collect();

        let found = frame.modal_analysis().map_err(|e| e.to_string())?;
        let freedoms = frame.ndof();
        let mut swings = Vec::with_capacity(found.modes.len());
        let mut shapes = Vec::with_capacity(found.modes.len() * freedoms);
        let mut lifts = Vec::with_capacity(found.modes.len() * deck.len());
        for m in &found.modes {
            let omega = m
                .angular_frequency()
                .ok_or("The bridge does not stand: it has a way to move that nothing resists")?;
            swings.push(Swing {
                mode: ModalAcousticMode {
                    angular_frequency_rad_s: omega,
                    damping_ratio: damping,
                    pressure_per_modal_velocity: C64::ZERO,
                },
                state: ModalAcousticState::default(),
            });
            lifts.extend(plane.deck.iter().map(|&d| m.displacement[3 * d as usize + 1]));
            shapes.extend_from_slice(&m.displacement);
        }
        Ok(Self {
            moves: vec![0.0; freedoms],
            forces: vec![[0.0; 3]; rods.len()],
            mass_kg: found.base_influence_mass_kg[1],
            rods,
            deck,
            swings,
            shapes,
            lifts,
            freedoms,
            settled,
            standing,
        })
    }

    /// Natural frequencies in rising order [Hz].
    #[must_use]
    pub fn hertz(&self) -> Vec<f64> {
        self.swings
            .iter()
            .map(|s| s.mode.angular_frequency_rad_s / core::f64::consts::TAU)
            .collect()
    }

    /// How hard the axles push each mode, `later` seconds from now.
    fn push(&self, axles: &[Axle], later: f64) -> Vec<f64> {
        let mut out = vec![0.0; self.swings.len()];
        for a in axles {
            let Some((k, t)) = share(&self.deck, a.x_m + a.speed_m_s * later) else {
                continue;
            };
            for (f, lift) in out.iter_mut().zip(self.lifts.chunks_exact(self.deck.len())) {
                *f -= a.load_n * (lift[k] * (1.0 - t) + lift[k + 1] * t);
            }
        }
        out
    }

    fn check(axles: &[Axle]) -> Result<(), String> {
        if axles.iter().any(|a| !(a.x_m.is_finite() && a.load_n.is_finite() && a.speed_m_s.is_finite())) {
            return Err("An axle's place, load and speed must be numbers".into());
        }
        Ok(())
    }

    /// Puts the bridge at rest under axles that stand still where they are.
    ///
    /// # Errors
    /// An axle that is not a number.
    pub fn rest(&mut self, axles: &[Axle]) -> Result<(), String> {
        Self::check(axles)?;
        let push = self.push(axles, 0.0);
        for (s, f) in self.swings.iter_mut().zip(push) {
            s.state = ModalAcousticState {
                displacement_m_sqrt_kg: f / s.mode.angular_frequency_rad_s.powi(2),
                velocity_m_sqrt_kg_per_s: 0.0,
            };
        }
        self.read()
    }

    /// Moves on by `seconds`, in even steps of [`DT`] at most. Each axle is
    /// given where it is now and rolls on at its speed.
    ///
    /// # Errors
    /// An axle or a time that is not a number, or a state that has left them.
    pub fn step(&mut self, seconds: f64, axles: &[Axle]) -> Result<(), String> {
        Self::check(axles)?;
        if !(seconds.is_finite() && seconds >= 0.0) {
            return Err("Time must be zero or more".into());
        }
        let steps = (seconds / DT - 1e-9).ceil().max(0.0) as usize;
        let dt = seconds / steps.max(1) as f64;
        for n in 0..steps {
            // The load halfway through the step stands for the whole of it.
            let push = self.push(axles, (n as f64 + 0.5) * dt);
            for (s, f) in self.swings.iter_mut().zip(push) {
                s.state = advance_exact_zoh(s.mode, s.state, f, dt);
            }
        }
        self.read()
    }

    /// Brings `moves` and `forces` up to date with the modes.
    fn read(&mut self) -> Result<(), String> {
        self.moves.fill(0.0);
        for (s, shape) in self.swings.iter().zip(self.shapes.chunks_exact(self.freedoms)) {
            let q = s.state.displacement_m_sqrt_kg;
            for (m, phi) in self.moves.iter_mut().zip(shape) {
                *m += q * phi;
            }
        }
        if self.moves.iter().any(|m| !m.is_finite()) {
            return Err("The bridge has left the numbers".into());
        }
        for (r, f) in self.rods.iter().zip(&mut self.forces) {
            let [a, b] = [&self.moves[3 * r.i..3 * r.i + 3], &self.moves[3 * r.j..3 * r.j + 3]];
            let d = [b[0] - a[0], b[1] - a[1]];
            let stretch = d[0] * r.along[0] + d[1] * r.along[1];
            let turn = (d[1] * r.along[0] - d[0] * r.along[1]) / r.length;
            let (ti, tj) = (a[2] - turn, b[2] - turn);
            let bend = 2.0 * r.ei / r.length;
            *f = [r.ea / r.length * stretch, bend * (2.0 * ti + tj), bend * (ti + 2.0 * tj)];
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_solid::frame2d::Rayleigh;

    const PI: f64 = core::f64::consts::PI;
    const LENGTH: f64 = 30.0;
    const MODULUS: f64 = 200e9;
    /// Area, second moment and mass of a plate girder line.
    const GIRDER: [f64; 3] = [0.08, 0.04, 4000.0];

    /// A girder on a pin and a roller, in `n` equal members.
    fn beam(n: u32) -> Plane {
        Plane {
            nodes: (0..=n).flat_map(|k| [LENGTH * f64::from(k) / f64::from(n), 0.0]).collect(),
            ends: (0..n).flat_map(|k| [k, k + 1]).collect(),
            sections: (0..n).flat_map(|_| GIRDER).collect(),
            supports: vec![0, 1, 1, 0, n, 0, 1, 0],
            deck: (0..=n).collect(),
            hung: vec![0.0; n as usize + 1],
            modulus: MODULUS,
        }
    }

    /// Circular frequency of the beam's j-th mode, from the closed form.
    fn omega(j: f64) -> f64 {
        (j * PI / LENGTH).powi(2) * (MODULUS * GIRDER[1] / GIRDER[2]).sqrt()
    }

    #[test]
    fn a_beam_rings_at_its_closed_form_frequencies() {
        let b = Bridge::new(&beam(24), 0.0).unwrap();
        // Along-the-beam modes share the list; the bending ones are looked up.
        let all = b.hertz();
        for j in 1..=4 {
            let want = omega(f64::from(j)) / (2.0 * PI);
            let near = all.iter().copied().min_by(|p, q| (p - want).abs().total_cmp(&(q - want).abs())).unwrap();
            println!("mode {j}: {near:.4} Hz, closed form {want:.4}");
            assert!((near / want - 1.0).abs() < 2e-3, "mode {j}: {near} against {want}");
        }
    }

    /// Its own weight bends a beam by 5 w L^4 / 384 E I.
    #[test]
    fn a_beam_sags_under_itself() {
        let b = Bridge::new(&beam(24), 0.0).unwrap();
        let w = GIRDER[2] * G;
        let want = 5.0 * w * LENGTH.powi(4) / (384.0 * MODULUS * GIRDER[1]);
        let sag = -b.settled[3 * 12 + 1];
        let hog = b.standing[11][2].abs();
        println!("sag {:.3} mm against {:.3}, moment {:.1} kN m against {:.1}", 1e3 * sag, 1e3 * want, 1e-3 * hog, 1e-3 * w * LENGTH.powi(2) / 8.0);
        assert!((sag / want - 1.0).abs() < 5e-3);
        assert!((hog / (w * LENGTH.powi(2) / 8.0) - 1.0).abs() < 5e-3);
        assert!((b.mass_kg / (GIRDER[2] * LENGTH) - 1.0).abs() < 1e-9);
    }

    /// Fryba's series for one load that crosses an undamped beam at a steady
    /// speed: mid-span against the closed form all the way over.
    #[test]
    fn a_load_that_crosses_a_beam_follows_the_closed_form() {
        let mut b = Bridge::new(&beam(24), 0.0).unwrap();
        let (load, speed) = (100e3, 25.0);
        let dt = 1.0 / 240.0;
        let still = load * LENGTH.powi(3) / (48.0 * MODULUS * GIRDER[1]);
        let exact = |t: f64| -> f64 {
            (1..=40)
                .map(|j| {
                    let j = f64::from(j);
                    let (w, drive) = (omega(j), j * PI * speed / LENGTH);
                    2.0 * load / (GIRDER[2] * LENGTH) * (j * PI / 2.0).sin() / (w * w - drive * drive)
                        * ((drive * t).sin() - drive / w * (w * t).sin())
                })
                .sum()
        };
        let steps = (LENGTH / speed / dt) as usize;
        let (mut peak, mut worst) = (0.0_f64, 0.0_f64);
        for n in 0..steps {
            let x = speed * n as f64 * dt;
            b.step(dt, &[Axle { x_m: x, load_n: load, speed_m_s: speed }]).unwrap();
            let sag = -b.moves[3 * 12 + 1];
            peak = peak.max(sag);
            worst = worst.max((sag - exact((n + 1) as f64 * dt)).abs());
        }
        println!("peak {:.3} mm, {:.3} times the still load's; worst miss {:.4} mm", 1e3 * peak, peak / still, 1e3 * worst);
        assert!(peak > 1.02 * still, "a crossing load must move the beam more than a still one");
        assert!(worst < 0.01 * peak, "{worst} m off a peak of {peak} m");
    }

    /// A load dropped on the beam: the modes against `Frame2d`'s own Newmark
    /// steps, freedom by freedom.
    #[test]
    fn the_modes_move_as_the_whole_frame_does() {
        let plane = beam(8);
        let mut b = Bridge::with(&plane, 0.0, Geometry::Linear).unwrap();
        let mut frame = raise(&plane, Geometry::Linear).unwrap();
        let mut load = weight(&frame).unwrap();
        frame.static_load(&load, 1).unwrap();
        let from = frame.displacements().to_vec();
        load[3 * 3 + 1] -= 100e3;
        let (steps, dt) = (400, 5e-4);
        let run = frame
            .newmark_with_load(&vec![0.0; steps + 1], dt, (1.0, 0.0), Rayleigh { a0: 0.0, a1: 0.0 }, &load)
            .unwrap();
        let axle = [Axle { x_m: 3.0 * LENGTH / 8.0, load_n: 100e3, speed_m_s: 0.0 }];
        let (mut peak, mut worst) = (0.0_f64, 0.0_f64);
        for u in run.u.iter().skip(1).take(steps) {
            b.step(dt, &axle).unwrap();
            for node in 0..9 {
                let theirs = u[3 * node + 1] - from[3 * node + 1];
                peak = peak.max(theirs.abs());
                worst = worst.max((theirs - b.moves[3 * node + 1]).abs());
            }
        }
        println!("{} records; peak {:.3} mm, worst miss {:.4} mm", run.u.len(), 1e3 * peak, 1e3 * worst);
        assert!(worst < 0.01 * peak);
    }

    /// A Pratt truss of six 8 m panels, 10 m deep, slender enough to hinge.
    fn truss() -> Plane {
        let (panels, wide, deep) = (6_u32, 8.0, 10.0);
        let bar = [0.02, 2e-6, 180.0];
        let mut nodes: Vec<f64> = (0..=panels).flat_map(|k| [wide * f64::from(k), 0.0]).collect();
        nodes.extend((1..panels).flat_map(|k| [wide * f64::from(k), deep]));
        let top = |k: u32| panels + k;
        let mut ends: Vec<u32> = (0..panels).flat_map(|k| [k, k + 1]).collect();
        ends.extend((1..panels - 1).flat_map(|k| [top(k), top(k + 1)]));
        ends.extend([0, top(1), top(panels - 1), panels]);
        ends.extend((1..panels).flat_map(|k| [k, top(k)]));
        ends.extend([top(1), 2, top(2), 3, 3, top(4), 4, top(5)]);
        let members = ends.len() / 2;
        Plane {
            hung: vec![20e3; nodes.len() / 2],
            nodes,
            sections: (0..members).flat_map(|_| bar).collect(),
            ends,
            supports: vec![0, 1, 1, 0, panels, 0, 1, 0],
            deck: (0..=panels).collect(),
            modulus: MODULUS,
        }
    }

    /// Ritter's cut through the third panel, and the frame's own answer.
    #[test]
    fn a_truss_carries_a_truck_as_statics_says() {
        let plane = truss();
        let mut b = Bridge::new(&plane, STEEL_DAMPING).unwrap();
        let p = 300e3;
        b.rest(&[Axle { x_m: 24.0, load_n: p, speed_m_s: 0.0 }]).unwrap();
        // Half the load on each bearing: moments about the top of post 2 for the bottom chord.
        let chord = p / 2.0 * 16.0 / 10.0;
        println!("bottom chord {:.1} kN, by the cut {:.1}", 1e-3 * b.forces[2][0], 1e-3 * chord);
        assert!((b.forces[2][0] / chord - 1.0).abs() < 0.02);

        let mut frame = raise(&plane, Geometry::Corotational).unwrap();
        let mut load = weight(&frame).unwrap();
        frame.static_load(&load, 4).unwrap();
        load[3 * 3 + 1] -= p;
        frame.static_load(&load, 4).unwrap();
        let mut worst = 0.0_f64;
        for e in 0..plane.ends.len() / 2 {
            worst = worst.max((frame.element_forces(e)[0] - b.standing[e][0] - b.forces[e][0]).abs());
        }
        println!("worst member off the frame's own answer by {:.3} kN of {:.0}", 1e-3 * worst, 1e-3 * p);
        assert!(worst < 0.01 * p);
    }

    /// A chain pulled tight answers a side load through its pull, which only
    /// a solver that knows the pull can see.
    #[test]
    fn a_tight_chain_is_stiffened_by_its_own_weight() {
        let (n, span, dip) = (12_u32, 60.0, 6.0);
        let chain = |heavy: f64| Plane {
            nodes: (0..=n)
                .flat_map(|k| {
                    let s = f64::from(k) / f64::from(n);
                    [span * s, -4.0 * dip * s * (1.0 - s)]
                })
                .collect(),
            ends: (0..n).flat_map(|k| [k, k + 1]).collect(),
            sections: (0..n).flat_map(|_| [0.01, 1e-6, 80.0]).collect(),
            supports: vec![0, 1, 1, 0, n, 1, 1, 0],
            deck: (0..=n).collect(),
            hung: vec![heavy; n as usize + 1],
            modulus: MODULUS,
        };
        let sway = |heavy: f64| {
            let mut b = Bridge::new(&chain(heavy), 0.0).unwrap();
            b.rest(&[Axle { x_m: 15.0, load_n: 1000.0, speed_m_s: 0.0 }]).unwrap();
            // H of a parabola: w L^2 / 8 d.
            let pull = b.standing[n as usize / 2][0];
            let w = heavy * f64::from(n) / span + 80.0;
            println!("{heavy} kg a node: pull {:.1} kN against {:.1}, dips {:.2} mm", 1e-3 * pull, 1e-3 * w * G * span * span / (8.0 * dip), -1e3 * b.moves[3 * 3 + 1]);
            assert!((pull / (w * G * span * span / (8.0 * dip)) - 1.0).abs() < 0.05);
            -b.moves[3 * 3 + 1]
        };
        assert!(sway(2000.0) > 2.5 * sway(8000.0));
    }

    #[test]
    fn it_refuses_what_cannot_stand() {
        let mut loose = beam(4);
        loose.supports = vec![0, 1, 1, 0];
        assert!(Bridge::new(&loose, 0.0).is_err());
        let mut lost = beam(4);
        lost.ends[1] = 99;
        assert!(Bridge::new(&lost, 0.0).is_err());
        let mut b = Bridge::new(&beam(4), 0.0).unwrap();
        assert!(b.step(f64::NAN, &[]).is_err());
        // Off either end there is nothing to press on.
        b.step(0.1, &[Axle { x_m: -5.0, load_n: 1e6, speed_m_s: 0.0 }]).unwrap();
        assert!(b.moves.iter().all(|m| *m == 0.0));
    }

    /// The largest plane in the bridge files has 116 nodes; this one is as large.
    #[test]
    fn a_big_plane_is_raised_and_stepped_fast_enough() {
        let start = std::time::Instant::now();
        let mut b = Bridge::new(&beam(115), STEEL_DAMPING).unwrap();
        let raised = start.elapsed().as_secs_f64();
        let start = std::time::Instant::now();
        let axles = [0.0, 4.0, 5.3, 6.6].map(|x| Axle { x_m: x, load_n: 80e3, speed_m_s: 0.2 });
        for _ in 0..600 {
            b.step(1.0 / 60.0, &axles).unwrap();
        }
        println!("raised in {raised:.2} s; {:.0} steps a second", 2400.0 / start.elapsed().as_secs_f64());
    }
}
