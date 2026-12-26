//! A dry cement kiln along its length: gas, bed, inner wall and shell temperature, clinker minerals, fill and time.
//!
//! Steady state, gas and bed in opposite directions, `x = 0` at the burner. The equations are those of
//! `reference/kiln1d.py`, written a second time; `KILN.md` lists them, and `planning/research/R10_kiln_equations.md`
//! has their sources. The wall is either the reference's (brick alone, heat straight through) or `crate::lining`'s,
//! which is solved in three dimensions with the steel and with heat that moves along the kiln. The heat and the carbon
//! dioxide of calcination come from `fconc-core`, so this kiln and the plant's emissions there share one mass balance.

use std::f64::consts::PI;

use fconc_core::kiln::{ClinkerChemistry, OxidePartition};
use fconc_core::units::Rational;
use fs_math::det::{acos, atan, cos, exp, ln, pow, sin, sqrt, tan};

use crate::blocks::{Block, Cell, M, Row, largest, thomas};
use crate::heat::{Gases, Solids, Table, between};
use crate::kiln_case::{KilnCase, Pace};
use crate::lining::{BRICK, Lining, STEEL};

const SIGMA: f64 = 5.670_374e-8;
const R_GAS: f64 = 8.314_462;
/// 0 C in kelvin.
const ZERO: f64 = 273.15;
/// Molar masses, kg/mol: CO2, steam, nitrogen, oxygen.
const M_GAS: [f64; 4] = [0.044_01, 0.018_015, 0.028_014, 0.031_998];
const CO2_KG_MOL: f64 = 0.044_009_5; // as in fconc-core
/// Conductivity, W/(m K), and viscosity, Pa s, of CO2, nitrogen and oxygen at 300 and 1000 K. Steam is left out.
const CARRY: [Carrier; 3] = [
    (0, [16.77e-3, 70.78e-3], [15.0e-6, 41.18e-6]),
    (2, [25.97e-3, 65.36e-3], [17.89e-6, 41.54e-6]),
    (3, [26.49e-3, 71.55e-3], [20.65e-6, 49.12e-6]),
];
/// A gas by its place among the four, then its conductivity and its viscosity.
type Carrier = (usize, [f64; 2], [f64; 2]);
/// Molar masses of the solids, kg/mol.
mod molar {
    pub const CAO: f64 = 0.056_077_4;
    pub const SIO2: f64 = 0.060_084_3;
    pub const AL2O3: f64 = 0.101_961_3;
    pub const FE2O3: f64 = 0.159_688_2;
    pub const MGO: f64 = 0.040_304_4;
    pub const C2S: f64 = 0.172_239_1;
    pub const C3S: f64 = 0.228_316_5;
    pub const C3A: f64 = 0.270_193_5;
    pub const C4AF: f64 = 0.485_959_1;
}
/// Temperatures between which belite, the aluminates and alite form, C.
const FORM: [[f64; 2]; 3] = [[800.0, 1200.0], [1095.0, 1205.0], [1260.0, 1455.0]];
const LIQUID: [f64; 2] = [1338.0, 1450.0]; // C
const CLINKER_1450: f64 = 383.235 * 4186.8; // J/kg above 0 C
/// Share of the fuel burnt at shares of the flame's length.
const BURNT: ([f64; 7], [f64; 7]) =
    ([0.0, 0.24, 0.30, 0.33, 0.38, 0.45, 1.0], [0.0, 0.63, 0.74, 0.79, 0.84, 0.87, 1.0]);
/// Smith, Shen and Friedman (1982): k in 1/(atm m), then four coefficients, for CO2 alone and with as much steam.
const SMITH: [&[[f64; 5]]; 2] = [
    &[
        [0.3966, 0.4334e-1, 2.620e-4, -1.560e-7, 2.565e-11],
        [15.64, -0.4814e-1, 2.822e-4, -1.794e-7, 3.274e-11],
        [394.3, 0.5492e-1, 0.1087e-4, -0.3500e-7, 0.9123e-11],
    ],
    &[
        [0.4303, 5.150e-1, -2.303e-4, 0.9779e-7, -1.494e-11],
        [7.055, 0.7749e-1, 3.399e-4, -2.297e-7, 3.770e-11],
        [178.1, 1.907e-1, -1.824e-4, 0.5608e-7, -0.5122e-11],
    ],
];
const EPS_BED: f64 = 0.90;
const EPS_WALL: f64 = 0.85;
const EPS_FLAME: f64 = 0.85;
const DUST_M2_KG: f64 = 7.01;

/// Rows of a cell's state. Temperatures are in units of 1000 K.
mod row {
    pub const GAS: usize = 0;
    pub const BED: usize = 1;
    pub const WALL: usize = 2;
    pub const SHELL: usize = 3;
    pub const REACTED: usize = 4;
    pub const CO2: usize = 8;
    pub const TOP: usize = 9;
}
const HOT: [usize; 5] = [row::GAS, row::BED, row::WALL, row::SHELL, row::TOP];
/// How strongly the search for the steady state holds each unknown back.
const DRAG: Cell = [1.0, 1.0, 1.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
const PROBE: f64 = 1e-7;
/// Two answers agree when no temperature differs by more than this, K.
const AGREED_K: f64 = 0.01;

/// How heat gets through the wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wall {
    /// Straight through the brick, as in the reference.
    Radial,
    /// Through brick and steel in three dimensions, by `fs-conduction`.
    Solid,
}

/// The resistance of coating, less lost brick, laid out by share of a kiln's length.
#[derive(Clone, Debug)]
pub struct Profile {
    /// Where each zone starts, and where the last one ends.
    pub share: Vec<f64>,
    /// The resistance of each zone, m2 K/W of hot face.
    pub resistance: Vec<f64>,
}

/// Two streams of constant heat capacity that touch through constant conductances, in place of a kiln's own laws. The
/// textbooks have its exact answer, and the tests hold the solver to it.
#[derive(Clone, Copy, Debug)]
pub struct Exchanger {
    /// Heat that warms the gas stream by one kelvin, W/K.
    pub gas_w_k: f64,
    /// Heat that warms the bed stream by one kelvin, W/K.
    pub bed_w_k: f64,
    /// Conductance from gas to the bed's surface, W/(m K).
    pub to_top: f64,
    /// Conductance from the bed's surface to its inside, W/(m K).
    pub from_top: f64,
    /// Temperature at which the gas enters, K. The bed enters at the case's `meal_c`.
    pub gas_in_k: f64,
}

/// How the bed lies in each cell, and the space it leaves.
#[derive(Clone, Debug, Default)]
struct Bed {
    depth: Vec<f64>,
    angle: Vec<f64>,
    fill: Vec<f64>,
    speed: Vec<f64>,
    chord: Vec<f64>,
    open_wall: Vec<f64>,
    covered: Vec<f64>,
    gas_area: Vec<f64>,
    width: Vec<f64>,
}

/// What a kilogram of clinker is made of, as heat contents, J/kg above 25 C.
#[derive(Clone, Debug)]
struct Minerals {
    oxides: Table,
    /// What each of the four reactions adds at full extent; for calcite, per unit still present.
    adds: [Table; 4],
    clinker: Table,
    /// Heat of the liquid, J/kg.
    melt: f64,
    /// Calcite in the meal, mol of CO2 per second.
    co2: f64,
}

/// Fuel and air.
#[derive(Clone, Debug, Default)]
struct Fire {
    made_co2: f64,
    made_h2o: f64,
    o2_need: f64,
    o2_in: f64,
    n2: f64,
    release_w: f64,
    air_w: f64,
    dust_w: f64,
    /// Share of the fuel burnt before the start of each cell, and before the kiln's end.
    burnt: Vec<f64>,
    /// Clinker dust still in the gas there, kg/s.
    aloft: Vec<f64>,
}

/// Heat exchanged in one cell, W per metre of kiln.
struct Exchange {
    gas_bed: f64,
    gas_wall: f64,
    rad_bed: f64,
    rad_wall: f64,
    wall_bed: f64,
    sink: f64,
    speed: f64,
}

/// Every stream of heat across the kiln's outside, W above 25 C, counted at its ends and its shell.
#[derive(Clone, Copy, Debug)]
pub struct Account {
    /// Burnt in the kiln, less the share left unexplained.
    pub fuel: f64,
    /// Brought by the air.
    pub air: f64,
    /// Brought by the meal, with the heat its reactions will take or give.
    pub meal: f64,
    /// Brought by clinker dust from the cooler.
    pub dust: f64,
    /// Taken by the gas at the feed end.
    pub gas: f64,
    /// Taken by the clinker.
    pub clinker: f64,
    /// Lost by the shell.
    pub shell: f64,
}

/// One kiln, and after `solve` its steady state.
pub struct Kiln {
    /// The case it was made from.
    pub case: KilnCase,
    /// The wall it uses.
    pub wall: Wall,
    /// Distance of each cell's middle from the outlet, m.
    pub x: Vec<f64>,
    /// Turns per minute.
    pub rpm: f64,
    /// Residence time by the published formula, min.
    pub minutes: f64,
    /// Residence time by Saeman's bed depth, min.
    pub saeman_minutes: f64,
    /// Share of the fuel's heat that the plant's own figures leave over; `close` finds it.
    pub unexplained: f64,
    /// Coating less lost brick in each cell, m2 K/W.
    pub resistance: Vec<f64>,
    /// The same by zone, once fitted or taken from another kiln.
    pub profile: Option<Profile>,
    /// Turns after which the search for a steady state gives up.
    pub most_turns: usize,
    /// Turns the last solve took.
    pub turns: usize,
    /// How far the last solve is from balance, on the scale of its equations.
    pub left: f64,
    dx: f64,
    r_in: f64,
    r_brick: f64,
    r_out: f64,
    clinker: f64,
    ambient: f64,
    omega: f64,
    /// Whether the bed runs with the gas: the wrong way, for the tests.
    along: bool,
    exchanger: Option<Exchanger>,
    windows: [[f64; 2]; 4],
    bed: Bed,
    minerals: Minerals,
    fire: Fire,
    gases: Gases,
    brick: Table,
    lining: Option<Lining>,
    /// Hot-face and shell temperature of the solid wall, less those of the radial one, K.
    shift: [Vec<f64>; 2],
    /// Heat that leaves the solid wall, W.
    lining_out_w: f64,
    state: Vec<Cell>,
}

fn core<T>(r: Result<T, fconc_core::units::UnitError>) -> Result<T, String> {
    r.map_err(|e| e.to_string())
}

fn power(ends: [f64; 2], kelvin: f64) -> f64 {
    ends[0] * pow(kelvin / 300.0, ln(ends[1] / ends[0]) / ln(1000.0 / 300.0))
}

/// Total emissivity of the gas; between CO2 alone and equal parts, on the line in steam / (steam + CO2).
fn emissivity(kelvin: f64, co2_atm: f64, h2o_atm: f64, path_m: f64) -> f64 {
    let t = kelvin.clamp(600.0, 2400.0);
    let [dry, wet] = SMITH.map(|rows| {
        let one = |[k, b1, b2, b3, b4]: &[f64; 5]| {
            (b1 + b2 * t + b3 * t * t + b4 * t * t * t) * (1.0 - exp(-k * (co2_atm + h2o_atm) * path_m))
        };
        rows.iter().map(one).sum::<f64>()
    });
    let share = (h2o_atm / (h2o_atm + co2_atm)).min(0.5) / 0.5;
    (1.0 - share) * dry + share * wet
}

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let (n, sum) = values.fold((0_u32, 0.0), |(n, sum), v| (n + 1, sum + v));
    sum / f64::from(n)
}

impl Kiln {
    /// Sets a kiln up from its case, cut into `cells` equal lengths.
    ///
    /// # Errors
    /// Too few cells, a clinker analysis that cannot be, or what `fs-conduction` refuses.
    pub fn new(case: &KilnCase, cells: usize, wall: Wall) -> Result<Self, String> {
        if cells < 40 {
            return Err("a kiln needs at least 40 cells".to_owned());
        }
        let v = case.inputs;
        let dx = v.length_m / cells as f64;
        let r_out = v.shell_diameter_m / 2.0;
        let r_brick = r_out - v.shell_thickness_m;
        let r_in = r_brick - v.brick_thickness_m;
        let clinker = v.clinker_t_h / 3.6;
        let lining = match wall {
            Wall::Radial => None,
            Wall::Solid => Some(Lining::new([r_in, r_brick, r_out], v.length_m, cells).map_err(|e| e.to_string())?),
        };
        // Calcite gives way once its equilibrium pressure, 4.137e7 exp(-20474 / T) atm (Stanmore and Gilot 2005,
        // Eq. 1), passes that of the CO2 in the kiln gas, about a fifth of the whole, and is gone where it reaches the
        // whole.
        let gives = |share: f64| 20474.0 / ln(4.137e7 / (share * v.pressure_atm)) - ZERO;
        let [belite, aluminates, alite] = FORM;
        let mut kiln = Self {
            case: case.clone(),
            wall,
            x: (0..cells).map(|i| (i as f64 + 0.5) * dx).collect(),
            rpm: 0.0,
            minutes: 0.0,
            saeman_minutes: 0.0,
            unexplained: 0.0,
            resistance: vec![0.03; cells],
            profile: None,
            most_turns: 400,
            turns: 0,
            left: f64::NAN,
            dx,
            r_in,
            r_brick,
            r_out,
            clinker,
            ambient: v.ambient_c + ZERO,
            omega: 0.0,
            along: false,
            exchanger: None,
            windows: [[gives(0.2), gives(1.0)], belite, aluminates, alite],
            bed: Bed::default(),
            minerals: minerals(case, clinker)?,
            fire: Fire::default(),
            gases: Gases::nist(),
            brick: Table::integral(|t| between(&BRICK.0, &BRICK.1, t - ZERO)),
            lining,
            shift: [vec![0.0; cells], vec![0.0; cells]],
            lining_out_w: 0.0,
            state: Vec::new(),
        };
        kiln.lay_bed();
        kiln.light();
        kiln.state = kiln.x.iter().map(|x| first_guess(x / v.length_m)).collect();
        Ok(kiln)
    }

    /// Turns the bed round, so that it runs with the gas. No kiln does; the tests use it.
    #[must_use]
    pub fn bed_with_the_gas(mut self) -> Self {
        self.along = true;
        self
    }

    /// Replaces the kiln's laws by a plain heat exchanger's: no fire, no reactions, no wall.
    #[must_use]
    pub fn as_exchanger(mut self, e: Exchanger) -> Self {
        self.fire.burnt.fill(0.0);
        self.fire.aloft.fill(0.0);
        self.fire.dust_w = 0.0;
        self.fire.air_w = e.gas_w_k * (e.gas_in_k - 298.15);
        self.minerals.co2 = 0.0;
        self.exchanger = Some(e);
        self
    }

    fn cells(&self) -> usize {
        self.x.len()
    }

    /// Saeman's bed, from the outlet's lip up the kiln, and what follows from its depth.
    fn lay_bed(&mut self) {
        let (v, r) = (self.case.inputs, self.r_in);
        let slope = atan(v.slope_percent / 100.0);
        let shape = 1.77 * sqrt(v.repose_deg) * v.length_m / (slope.to_degrees() * 2.0 * r); // min x rpm
        self.rpm = match self.case.pace {
            Pace::Rpm(rpm) => rpm,
            Pace::Minutes(minutes) => shape / minutes,
        };
        self.minutes = shape / self.rpm;
        self.omega = 2.0 * PI * self.rpm / 60.0;
        let flow = self.clinker / v.bed_density_kg_m3;
        let repose = v.repose_deg.to_radians();
        let lift = 3.0 * tan(repose) / (4.0 * PI * self.rpm / 60.0) * flow;
        let fall = tan(slope) / cos(repose);
        let rate = |h: f64| lift * pow((r * r - (h - r) * (h - r)).max(1e-9), -1.5) - fall;
        let (mut h, s) = (0.02 * r, self.dx / 200.0);
        let mut bed = Bed::default();
        let mut seconds = 0.0;
        for _ in 0..self.cells() {
            for _ in 0..200 {
                h += s * rate(h + 0.5 * s * rate(h));
            }
            let angle = 2.0 * acos(1.0 - h / r); // the full angle that the bed covers
            let fill = (angle - sin(angle)) / (2.0 * PI);
            let area = fill * PI * r * r;
            let (chord, open) = (2.0 * r * sin(angle / 2.0), r * (2.0 * PI - angle));
            let gas_area = PI * r * r - area;
            seconds += self.dx * area / flow;
            bed.depth.push(h);
            bed.angle.push(angle);
            bed.fill.push(fill);
            bed.speed.push(flow / area);
            bed.chord.push(chord);
            bed.open_wall.push(open);
            bed.covered.push(r * angle);
            bed.gas_area.push(gas_area);
            bed.width.push(4.0 * gas_area / (open + chord));
        }
        self.saeman_minutes = seconds / 60.0;
        self.bed = bed;
    }

    /// Fuel, air, flame and dust.
    fn light(&mut self) {
        let v = self.case.inputs;
        let fuel = v.fuel_kg_h / 3600.0;
        let carbon = v.fuel_c_pct / 100.0 / 0.012_011 + v.fuel_s_pct / 100.0 / 0.032_06; // SO2 is counted as CO2
        let hydrogen = v.fuel_h_pct / 100.0 / 0.002_016;
        let need = fuel * (carbon + hydrogen / 2.0);
        let o2_in = (1.0 + v.excess_air) * need;
        let n2 = o2_in * 79.05 / 20.95;
        let first = (v.primary_air_kg_h / 3600.0 / ((o2_in + n2) * 0.028_965)).min(1.0);
        let air = |celsius: f64| o2_in * self.gases.o2.at(celsius + ZERO) + n2 * self.gases.n2.at(celsius + ZERO);
        let flame = v.flame_diameters * 2.0 * self.r_in;
        let edges: Vec<f64> = (0..=self.cells()).map(|i| i as f64 * self.dx).collect();
        let mut burnt: Vec<f64> = edges.iter().map(|x| between(&BURNT.0, &BURNT.1, x / flame)).collect();
        burnt[self.x.len()] = 1.0;
        let dust = v.dust_kg_per_kg_clinker * self.clinker;
        self.fire = Fire {
            made_co2: fuel * carbon,
            made_h2o: fuel * hydrogen,
            o2_need: need,
            o2_in,
            n2,
            release_w: fuel * v.fuel_net_kj_kg * 1e3 * (1.0 - self.unexplained),
            air_w: first * air(v.primary_air_c) + (1.0 - first) * air(v.secondary_air_c),
            // Dust from the cooler comes in at the air's temperature and falls evenly over the flame's length.
            dust_w: dust * self.minerals.clinker.at(v.secondary_air_c + ZERO),
            aloft: edges.iter().map(|x| dust * (1.0 - x / flame).clamp(0.0, 1.0)).collect(),
            burnt,
        };
    }

    fn flame_m(&self) -> f64 {
        self.case.inputs.flame_diameters * 2.0 * self.r_in
    }

    /// Heat in the bed that leaves cell `i`, or in the meal for `None`, W above 25 C.
    fn bed_heat(&self, kelvin: f64, reacted: &[f64], i: Option<usize>) -> f64 {
        if let Some(e) = self.exchanger {
            return e.bed_w_k * (kelvin - 298.15);
        }
        let m = &self.minerals;
        let extents = [1.0 - reacted[0], reacted[1], reacted[2], reacted[3]];
        let made: f64 = m.adds.iter().zip(extents).map(|(t, e)| e * t.at(kelvin)).sum();
        let aloft = &self.fire.aloft;
        let fallen = i.map_or(0.0, |i| if self.along { aloft[0] - aloft[i + 1] } else { aloft[i] });
        self.clinker * (m.oxides.at(kelvin) + made) + fallen * m.clinker.at(kelvin)
    }

    /// CO2, steam, nitrogen and oxygen that leave cell `i`, mol/s, with `co2` of the meal's carbon dioxide among them.
    fn gas_flow(&self, i: usize, co2: f64) -> [f64; 4] {
        let (f, burnt) = (&self.fire, self.fire.burnt[i + 1]);
        [burnt * f.made_co2 + co2, burnt * f.made_h2o, f.n2, f.o2_in - burnt * f.o2_need]
    }

    fn gas_heat(&self, i: usize, co2: f64, kelvin: f64) -> f64 {
        if let Some(e) = self.exchanger {
            return e.gas_w_k * (kelvin - 298.15);
        }
        let g = &self.gases;
        let tables = [&g.co2, &g.h2o, &g.n2, &g.o2];
        self.gas_flow(i, co2).iter().zip(tables).map(|(flow, t)| flow * t.at(kelvin)).sum()
    }

    /// W/m2 lost by the shell: radiation, and the larger of forced and natural convection.
    fn leaving(&self, kelvin: f64) -> f64 {
        let v = &self.case.inputs;
        let (diameter, warmer) = (2.0 * self.r_out, kelvin - self.ambient);
        let film = 0.5 * (kelvin + self.ambient);
        let k = power(CARRY[1].1, film);
        let nu = power(CARRY[1].2, film) / (v.pressure_atm * 101_325.0 * 0.028_965 / (R_GAS * film));
        let pr = 0.70;
        let forced = 0.027 * pow(v.wind_m_s * diameter / nu, 0.805) * pow(pr, 1.0 / 3.0);
        let lift = 9.806_65 / film * warmer.max(0.0) * diameter * diameter * diameter / (nu * nu) * pr;
        let natural = 0.13 * pow(lift, 0.33);
        let eps = 0.95 - 4.0e-4 * (kelvin - ZERO);
        let fourth = |t: f64| t * t * t * t;
        SIGMA * eps * (fourth(kelvin) - fourth(self.ambient)) + forced.max(natural) * k / diameter * warmer
    }

    fn exchange(&self, i: usize, [tg, tb, tw, top]: [f64; 4], co2: f64) -> Exchange {
        if let Some(e) = self.exchanger {
            let none = 0.0;
            return Exchange {
                gas_bed: e.to_top * (tg - top),
                sink: e.from_top * (top - tb),
                gas_wall: none,
                rad_bed: none,
                rad_wall: none,
                wall_bed: none,
                speed: none,
            };
        }
        let (v, bed) = (&self.case.inputs, &self.bed);
        let flow = self.gas_flow(i, co2);
        let total: f64 = flow.iter().sum();
        let share = flow.map(|f| f / total);
        let dry = 1.0 - share[1];
        let mix = |pick: fn(&Carrier) -> [f64; 2]| {
            CARRY.iter().map(|gas| share[gas.0] / dry * power(pick(gas), tg)).sum::<f64>()
        };
        let (k_g, mu) = (mix(|g| g.1), mix(|g| g.2));
        let volume = total * R_GAS * tg / (v.pressure_atm * 101_325.0); // m3/s
        let density = flow.iter().zip(M_GAS).map(|(f, m)| f * m).sum::<f64>() / volume;
        let (width, speed) = (bed.width[i], volume / bed.gas_area[i]);
        let re = density * speed * width / mu;
        let spin = density * self.omega * width * width / mu;
        let h_gb = 0.46 * k_g / width * pow(re, 0.535) * pow(spin, 0.104) * pow(bed.fill[i], -0.341);
        let h_gw = 1.54 * k_g / width * pow(re, 0.575) * pow(spin, -0.292);
        let path = 0.95 * (2.0 * self.r_in - bed.depth[i]);
        let clear = 1.0 - emissivity(tg, share[0] * v.pressure_atm, share[1] * v.pressure_atm, path);
        let dust = v.dust_kg_per_kg_clinker * self.clinker / volume;
        let mut e_g = 1.0 - clear * exp(-DUST_M2_KG * dust * path);
        if self.x[i] < self.flame_m() {
            e_g = e_g.max(EPS_FLAME);
        }
        // Radiation between the gas and two grey surfaces that see each other through it.
        let black = |t: f64| SIGMA * t * t * t * t;
        let (eg, eb, ew) = (black(tg), black(top), black(tw));
        let (a, b) = (bed.chord[i], bed.open_wall[i]);
        let (sb, sw) = (EPS_BED / (1.0 - EPS_BED) * a, EPS_WALL / (1.0 - EPS_WALL) * b);
        let across = a * (1.0 - e_g);
        let (m11, m22) = (sb + a * e_g + across, sw + b * e_g + across);
        let (r1, r2) = (sb * eb + a * e_g * eg, sw * ew + b * e_g * eg);
        let det = m11 * m22 - across * across;
        let (jb, jw) = ((r1 * m22 + across * r2) / det, (r2 * m11 + across * r1) / det);
        let k_b = v.bed_conductivity_w_mk;
        let alpha = k_b / (v.bed_density_kg_m3 * 1050.0);
        // Heat enters the bed through grains that lie on top only while they slide down the chord.
        let h_top = 2.0 * k_b / sqrt(PI * alpha * a / v.surface_speed_m_s);
        // The wall that has just come round under the bed.
        let turned = self.omega * self.r_in * self.r_in * bed.angle[i] / alpha;
        let h_wb = 11.6 * k_b / bed.covered[i] * pow(turned, 0.3);
        Exchange {
            gas_bed: h_gb * a * (tg - top),
            gas_wall: h_gw * b * (tg - tw),
            rad_bed: sb * (jb - eb),
            rad_wall: sw * (jw - ew),
            wall_bed: h_wb * bed.covered[i] * (tw - tb),
            sink: h_top * a * (top - tb),
            speed,
        }
    }

    /// Temperature of the brick's hot face, behind the coating, when `out` W/m pass through a wall at `wall` K.
    /// It is the radial wall's: what the solid wall changes is taken off.
    fn hot_face(&self, i: usize, wall: f64, out: f64) -> f64 {
        wall - out * self.resistance[i] / (2.0 * PI * self.r_in) - self.shift[0][i]
    }

    fn out_w_m(&self, shell: f64) -> f64 {
        2.0 * PI * self.r_out * self.leaving(shell)
    }

    /// How far cell `i` is from balance: gas, bed, wall, shell, four reactions, CO2, and the bed's surface.
    fn residual(&self, i: usize, before: Option<Cell>, own: Cell, after: Option<Cell>) -> Cell {
        let kelvin = |k: usize| own[k] * 1e3;
        let (tg, tb, tw, ts) = (kelvin(row::GAS), kelvin(row::BED), kelvin(row::WALL), kelvin(row::SHELL));
        let unit = self.minerals.co2.max(1.0);
        let co2 = own[row::CO2] * unit;
        let reacted = |cell: &Cell| -> [f64; 4] { std::array::from_fn(|k| cell[row::REACTED + k]) };
        let done = reacted(&own);
        let q = self.exchange(i, [tg, tb, tw, kelvin(row::TOP)], co2);
        let (fire, dust) = (&self.fire, &self.minerals.clinker);
        let falling = (fire.aloft[i] - fire.aloft[i + 1]) * dust.at(tg);
        let stream = |i: usize, cell: &Cell| {
            let t = cell[row::GAS] * 1e3;
            self.gas_heat(i, cell[row::CO2] * unit, t) + fire.aloft[i + 1] * dust.at(t)
        };
        let gas_in = before.map_or(fire.air_w + fire.dust_w, |b| stream(i - 1, &b));
        let gas = stream(i, &own);
        // The bed comes from the feed end, or (a wrong kiln, for the tests) from the burner's.
        let from = if self.along { before.map(|b| (i.wrapping_sub(1), b)) } else { after.map(|a| (i + 1, a)) };
        let bed = self.bed_heat(tb, &done, Some(i));
        let meal = self.case.inputs.meal_c + ZERO;
        let start = [0.0; 4];
        let (bed_in, had) = from.map_or_else(
            || (self.bed_heat(meal, &start, None), start),
            |(j, cell)| (self.bed_heat(cell[row::BED] * 1e3, &reacted(&cell), Some(j)), reacted(&cell)),
        );
        let freed = (done[0] - had[0]) * self.minerals.co2; // mol/s
        let carried = freed * self.gases.co2.at(tb);
        let burn = fire.release_w * (fire.burnt[i + 1] - fire.burnt[i]);
        let big = fire.release_w / self.cells() as f64;
        let dx = self.dx;
        let out = self.out_w_m(ts);
        let hot = self.hot_face(i, tw, out);
        let through = if self.r_brick > self.r_in {
            2.0 * PI / ln(self.r_brick / self.r_in) * (self.brick.at(hot) - self.brick.at(ts))
        } else {
            2.0 * PI * self.r_in * STEEL / self.case.inputs.shell_thickness_m * (hot - ts)
        };
        let lag = {
            let seconds = dx / self.bed.speed[i];
            seconds / (self.case.inputs.reaction_lag_s + seconds)
        };
        let from_gas = q.gas_bed + q.gas_wall + q.rad_bed + q.rad_wall;
        let mut left = [0.0; M];
        left[row::GAS] = (gas - gas_in - burn + from_gas * dx - carried + falling) / big;
        left[row::BED] = (bed - bed_in - (q.gas_bed + q.rad_bed + q.wall_bed) * dx + carried - falling) / big;
        left[row::WALL] = (out + q.wall_bed - q.gas_wall - q.rad_wall) * dx / big;
        left[row::SHELL] = (out - through) / 1e4;
        for (k, [low, high]) in self.windows.iter().enumerate() {
            let ready = ((tb - ZERO - low) / (high - low)).clamp(0.0, 1.0);
            left[row::REACTED + k] = done[k] - had[k] - lag * (ready - had[k]).max(0.0);
        }
        let co2_in = before.map_or(0.0, |b| b[row::CO2] * unit);
        left[row::CO2] = (co2 - co2_in - freed) / unit;
        left[row::TOP] = (q.sink - q.gas_bed - q.rad_bed) * dx / big;
        left
    }

    fn around(state: &[Cell], i: usize) -> (Option<Cell>, Cell, Option<Cell>) {
        (i.checked_sub(1).map(|j| state[j]), state[i], state.get(i + 1).copied())
    }

    fn residuals(&self, state: &[Cell]) -> Vec<Cell> {
        let one = |i| {
            let (before, own, after) = Self::around(state, i);
            self.residual(i, before, own, after)
        };
        (0..state.len()).map(one).collect()
    }

    /// Finds the steady state for the present wall, from the last one.
    ///
    /// # Errors
    /// No steady state was found.
    pub fn solve(&mut self) -> Result<(), String> {
        let mut state = self.state.clone();
        let mut step = 0.05;
        let mut left = self.residuals(&state);
        let mut size = largest(&left);
        self.turns = 0;
        while self.turns < self.most_turns && size >= 1e-9 && size.is_finite() {
            let rows: Vec<Row> = (0..state.len()).map(|i| self.slopes(&state, i, &left[i], step)).collect();
            let wanted: Vec<Cell> = left.iter().map(|cell| cell.map(|v| -v)).collect();
            let change = thomas(&rows, &wanted);
            let hottest = change.iter().flat_map(|c| HOT.map(|k| c[k].abs())).fold(0.0, f64::max);
            let share = (0.15 / hottest.max(1e-30)).min(1.0);
            for (cell, d) in state.iter_mut().zip(&change) {
                cell.iter_mut().zip(d).for_each(|(v, d)| *v += share * d);
                HOT.iter().for_each(|&k| cell[k] = cell[k].clamp(0.26, 3.1));
                cell[row::REACTED..row::REACTED + 4].iter_mut().for_each(|e| *e = e.clamp(0.0, 1.0));
            }
            left = self.residuals(&state);
            let fresh = largest(&left);
            step = (step * (size / fresh.max(1e-30)).clamp(0.3, 3.0)).min(1e12);
            size = fresh;
            self.turns += 1;
        }
        self.left = size;
        if size.is_nan() || size >= 1e-6 {
            return Err(format!("no steady state found: {size:.2e} from balance after {} turns", self.turns));
        }
        self.state = state;
        Ok(())
    }

    /// Slopes of cell `i`'s equations, by small steps of each unknown, with the drag that a step of the search adds.
    fn slopes(&self, state: &[Cell], i: usize, left: &Cell, step: f64) -> Row {
        let (before, own, after) = Self::around(state, i);
        let mut row = Row::ZERO;
        let fill = |block: &mut Block, c: usize, got: Cell| {
            for (line, (g, l)) in block.iter_mut().zip(got.iter().zip(left)) {
                line[c] = (g - l) / PROBE;
            }
        };
        for c in 0..M {
            let nudge = |mut cell: Cell| {
                cell[c] += PROBE;
                cell
            };
            fill(&mut row.own, c, self.residual(i, before, nudge(own), after));
            if before.is_some() {
                fill(&mut row.before, c, self.residual(i, before.map(nudge), own, after));
            }
            if after.is_some() {
                fill(&mut row.after, c, self.residual(i, before, own, after.map(nudge)));
            }
            row.own[c][c] += DRAG[c] / step;
        }
        row
    }

    /// Solves the solid wall for the heat that now enters it, and keeps how far it is from the radial one. Gives back
    /// the most that either face moved, K; zero for the radial wall.
    fn warm_the_wall(&mut self) -> Result<f64, String> {
        let Some(lining) = &self.lining else { return Ok(0.0) };
        let shell: Vec<f64> = self.kelvin(row::SHELL).collect();
        let into: Vec<f64> = shell.iter().map(|&t| self.out_w_m(t)).collect();
        let hot: Vec<f64> = self.kelvin(row::WALL).enumerate().map(|(i, t)| self.hot_face(i, t, into[i])).collect();
        let warm = lining.solve(&into, [&hot, &shell], &|t| self.leaving(t)).map_err(|e| e.to_string())?;
        let less = |a: &[f64], b: &[f64]| -> Vec<f64> { a.iter().zip(b).map(|(a, b)| a - b).collect() };
        let shift = [less(&warm.hot, &hot), less(&warm.shell, &shell)];
        let moves = shift.iter().zip(&self.shift).flat_map(|(new, old)| less(new, old));
        let moved = moves.map(f64::abs).fold(0.0, f64::max);
        self.lining_out_w = warm.out_w;
        self.shift = shift;
        Ok(moved)
    }

    fn kelvin(&self, row: usize) -> impl Iterator<Item = f64> + '_ {
        self.state.iter().map(move |cell| cell[row] * 1e3)
    }

    /// Finds the share of the fuel's heat that must be left out for clinker to leave at the stated temperature. Plant
    /// balances call it the unaccounted loss. Every published input stays as printed.
    ///
    /// # Errors
    /// No share does it, or no steady state was found.
    pub fn close(&mut self) -> Result<(), String> {
        const NEAR: f64 = 0.01; // K
        let mut near = self.unexplained;
        let mut f = self.miss(near)?;
        let (mut far, mut g) = (near, f);
        while f.abs() >= NEAR {
            // Walk towards the answer until it is passed.
            far = near + 0.05_f64.copysign(f);
            if !(-0.5..0.9).contains(&far) {
                return Err("no share of the fuel's heat gives the stated discharge".to_owned());
            }
            g = self.miss(far)?;
            if f * g <= 0.0 {
                break;
            }
            (near, f) = (far, g);
        }
        while f.abs() >= NEAR {
            let middle = near - f * (far - near) / (g - f);
            let h = self.miss(middle)?;
            if h.abs() < NEAR {
                break;
            }
            if h * f < 0.0 {
                (far, g, f) = (middle, h, f * 0.5); // Illinois: halve the side that stays
            } else {
                (near, f, g) = (middle, h, g * 0.5);
            }
        }
        Ok(())
    }

    /// Clinker's temperature less the stated one, with this share of the fuel's heat left out.
    fn miss(&mut self, share: f64) -> Result<f64, String> {
        self.unexplained = share;
        self.light();
        self.solve()?;
        Ok(self.discharge_c() - self.case.inputs.discharge_c)
    }

    /// Fits one resistance to each zone of the shell, so that its mean temperature is the measured one. With `close` it
    /// also finds the heat left unexplained.
    ///
    /// # Errors
    /// No steady state was found, or the fit did not settle.
    pub fn fit(&mut self, close: bool) -> Result<(), String> {
        let shell = self.case.shell.clone();
        let edge = &shell.zones_m;
        let share: Vec<f64> = edge.iter().map(|e| e / self.case.inputs.length_m).collect();
        let mut resistance = vec![0.03; edge.len() - 1];
        self.lay(&Profile { share: share.clone(), resistance: resistance.clone() });
        self.solve()?;
        for _ in 0..40 {
            if close {
                self.close()?;
            }
            let moved = self.warm_the_wall()?;
            let computed = self.shell_c(&shell.from_m, &shell.to_m);
            let flux = |t: f64| self.leaving(t) * self.r_out / self.r_in;
            let mut next = resistance.clone();
            let mut worst = 0.0_f64;
            for (z, value) in next.iter_mut().enumerate() {
                let zone = edge[z]..edge[z + 1];
                let read = |i: &usize| shell.scored[*i] && zone.contains(&(0.5 * (shell.from_m[*i] + shell.to_m[*i])));
                let over = |t: &[f64]| mean((0..t.len()).filter(read).map(|i| t[i])) + ZERO;
                let (goal, now) = (over(&shell.celsius), over(&computed));
                let inside = self.x.iter().zip(self.kelvin(row::WALL)).filter(|(x, _)| zone.contains(*x));
                let hot = mean(inside.map(|(_, t)| t));
                worst = worst.max((goal - now).abs());
                *value += (hot - goal) / flux(goal) - (hot - now) / flux(now);
            }
            if worst < AGREED_K && moved < AGREED_K {
                return Ok(());
            }
            resistance = next;
            self.lay(&Profile { share: share.clone(), resistance: resistance.clone() });
            self.solve()?;
        }
        Err("the wall's fit did not settle".to_owned())
    }

    /// Takes the wall from another kiln's fit and finds the steady state. Nothing is fitted to this kiln.
    ///
    /// # Errors
    /// No steady state was found.
    pub fn with_wall_of(&mut self, profile: &Profile) -> Result<(), String> {
        self.lay(profile);
        for _ in 0..40 {
            self.solve()?;
            if self.warm_the_wall()? < AGREED_K {
                return Ok(());
            }
        }
        Err("the wall did not settle".to_owned())
    }

    fn lay(&mut self, profile: &Profile) {
        let last = profile.resistance.len() - 1;
        let zone = |x: f64| (profile.share.partition_point(|&s| s <= x).max(1) - 1).min(last);
        let of = |x: &f64| profile.resistance[zone(x / self.case.inputs.length_m)];
        self.resistance = self.x.iter().map(of).collect();
        self.profile = Some(profile.clone());
    }

    // What comes out.

    /// Gas temperature in each cell, C.
    #[must_use]
    pub fn gas_c(&self) -> Vec<f64> {
        self.kelvin(row::GAS).map(|t| t - ZERO).collect()
    }

    /// Mean bed temperature in each cell, C.
    #[must_use]
    pub fn bed_c(&self) -> Vec<f64> {
        self.kelvin(row::BED).map(|t| t - ZERO).collect()
    }

    /// Temperature of the top of the bed, C.
    #[must_use]
    pub fn bed_surface_c(&self) -> Vec<f64> {
        self.kelvin(row::TOP).map(|t| t - ZERO).collect()
    }

    /// Temperature of the inner wall, on top of any coating, C.
    #[must_use]
    pub fn wall_c(&self) -> Vec<f64> {
        self.kelvin(row::WALL).map(|t| t - ZERO).collect()
    }

    /// Temperature of the outside of the steel in each cell, C.
    #[must_use]
    pub fn shell_by_cell_c(&self) -> Vec<f64> {
        self.kelvin(row::SHELL).zip(&self.shift[1]).map(|(t, shift)| t + shift - ZERO).collect()
    }

    /// Extent of a reaction in each cell: 0 calcite, 1 belite, 2 aluminates, 3 alite.
    #[must_use]
    pub fn reacted(&self, which: usize) -> Vec<f64> {
        self.state.iter().map(|cell| cell[row::REACTED + which]).collect()
    }

    /// CO2 from the meal in the gas that leaves each cell, mol/s.
    #[must_use]
    pub fn co2_mol_s(&self) -> Vec<f64> {
        self.state.iter().map(|cell| cell[row::CO2] * self.minerals.co2.max(1.0)).collect()
    }

    /// Speed of the gas in each cell, m/s.
    #[must_use]
    pub fn gas_m_s(&self) -> Vec<f64> {
        let co2 = self.co2_mol_s();
        let speed = |(i, cell): (usize, &Cell)| {
            let t = [row::GAS, row::BED, row::WALL, row::TOP].map(|k| cell[k] * 1e3);
            self.exchange(i, t, co2[i]).speed
        };
        self.state.iter().enumerate().map(speed).collect()
    }

    /// Depth of the bed, m, share of the tube it fills, and its speed, m/s, in each cell.
    #[must_use]
    pub fn bed_shape(&self) -> [&[f64]; 3] {
        [&self.bed.depth, &self.bed.fill, &self.bed.speed]
    }

    /// Mean shell temperature between pairs of distances from the outlet, C.
    #[must_use]
    pub fn shell_c(&self, from_m: &[f64], to_m: &[f64]) -> Vec<f64> {
        let edge: Vec<f64> = (0..=self.cells()).map(|i| i as f64 * self.dx).collect();
        let mut whole = vec![0.0];
        for t in self.shell_by_cell_c() {
            whole.push(whole[whole.len() - 1] + t * self.dx);
        }
        let area = |x: f64| between(&edge, &whole, x);
        from_m.iter().zip(to_m).map(|(&a, &b)| (area(b) - area(a)) / (b - a)).collect()
    }

    /// Root mean square and mean error of the shell over the scored readings, C.
    #[must_use]
    pub fn shell_error(&self) -> (f64, f64) {
        let s = &self.case.shell;
        s.error(&self.shell_c(&s.from_m, &s.to_m))
    }

    fn outlet(&self) -> usize {
        if self.along { self.cells() - 1 } else { 0 }
    }

    /// Temperature of the clinker as it leaves, C.
    #[must_use]
    pub fn discharge_c(&self) -> f64 {
        self.state[self.outlet()][row::BED] * 1e3 - ZERO
    }

    /// Heat that the liquid in the clinker holds, J/kg.
    #[must_use]
    pub fn liquid_j_kg(&self) -> f64 {
        self.minerals.melt
    }

    /// Clinker made, kg/s.
    #[must_use]
    pub fn clinker_kg_s(&self) -> f64 {
        self.clinker
    }

    /// Tetrahedra in the wall's mesh; none for the radial wall.
    #[must_use]
    pub fn elements(&self) -> usize {
        self.lining.as_ref().map_or(0, |l| l.elements)
    }

    /// Oxygen in the dry gas at the feed end, percent.
    #[must_use]
    pub fn o2_dry_pct(&self) -> f64 {
        let last = self.cells() - 1;
        let [co2, _, n2, o2] = self.gas_flow(last, self.co2_mol_s()[last]);
        100.0 * o2 / (co2 + n2 + o2)
    }

    /// The heat account.
    #[must_use]
    pub fn account(&self) -> Account {
        let last = self.cells() - 1;
        let (end, outlet) = (&self.state[last], self.outlet());
        let out = &self.state[outlet];
        let done: Vec<f64> = out[row::REACTED..row::REACTED + 4].to_vec();
        let radial = || self.kelvin(row::SHELL).map(|t| self.out_w_m(t)).sum::<f64>() * self.dx;
        Account {
            fuel: self.fire.release_w,
            air: self.fire.air_w,
            meal: self.bed_heat(self.case.inputs.meal_c + ZERO, &[0.0; 4], None),
            dust: self.fire.dust_w,
            gas: self.gas_heat(last, self.co2_mol_s()[last], end[row::GAS] * 1e3),
            clinker: self.bed_heat(out[row::BED] * 1e3, &done, Some(outlet)),
            shell: if self.lining.is_some() { self.lining_out_w } else { radial() },
        }
    }

    /// Heat in less heat out, as a share of what fuel and air bring.
    #[must_use]
    pub fn balance(&self) -> f64 {
        let a = self.account();
        (a.fuel + a.air + a.dust + a.meal - a.gas - a.clinker - a.shell) / (a.fuel + a.air)
    }
}

/// The state from which the search starts, at a share of the length.
fn first_guess(s: f64) -> Cell {
    let alite = (1.0 - 2.0 * s).clamp(0.0, 1.0);
    [
        2.1 - 0.8 * s,
        1.7 - 0.55 * s,
        1.75 - 0.5 * s,
        0.52 - 0.05 * s,
        1.0,
        1.0 - 0.8 * s,
        1.0 - s,
        alite,
        s,
        1.8 - 0.6 * s,
    ]
}

fn minerals(case: &KilnCase, clinker: f64) -> Result<Minerals, String> {
    let v = &case.inputs;
    // The carbonate still in the meal, its CO2 and its heat, from fconc-core. Magnesia is taken as calcined before.
    let exact = |x: f64| core(Rational::parse_decimal(&x.to_string()));
    let (cao, mgo) = (exact(v.clinker_cao_pct)?, exact(v.clinker_mgo_pct)?);
    let gone = core(cao.checked_mul(exact(v.calcined_at_inlet)?))?;
    let lime = core(OxidePartition::new(cao, Rational::ZERO, gone))?;
    let magnesia = core(OxidePartition::new(mgo, Rational::ZERO, mgo))?;
    let carbonate = core(core(ClinkerChemistry::new(lime, magnesia))?.carbonate_model())?;
    let float = |r: Rational| r.num() as f64 / r.den() as f64;
    let calcite = float(carbonate.calcite_co2) / CO2_KG_MOL; // mol per kg of clinker
    let calcine = float(carbonate.calcite_heat_gj_per_t) * 1e6; // J per kg of clinker

    let ox = [v.clinker_cao_pct, v.clinker_sio2_pct, v.clinker_al2o3_pct, v.clinker_fe2o3_pct, v.clinker_mgo_pct];
    let [cao, sio2, al2o3, fe2o3, mgo] = ox.map(|pct| pct / 100.0);
    let rest = 1.0 - (cao + sio2 + al2o3 + fe2o3 + mgo); // alkalis and sulphate: carried with lime's heat capacity
    let bogue = 4.071 * cao - 7.600 * sio2 - 6.718 * al2o3 - 1.430 * fe2o3;
    let c4af = fe2o3 / molar::FE2O3;
    let alumina = al2o3 / molar::AL2O3;
    let c3a = alumina - c4af;
    let silica = sio2 / molar::SIO2;
    let lime = cao / molar::CAO;
    let spare = lime - 2.0 * silica - 3.0 * c3a - 4.0 * c4af;
    let alite = (bogue.max(0.0) / molar::C3S).min(silica).min(spare);
    if c3a < 0.0 || alite < 0.0 {
        return Err("the clinker's analysis gives less than none of a mineral".to_owned());
    }
    let s = Solids::sourced();
    // Heat of formation from the oxides at 25 C, J/kg.
    let formed = |t: &Table, heat: f64, molar: f64| t.map(|_, h| h + heat * molar);
    let c2s = formed(&s.c2s, -717e3, molar::C2S);
    let c3s = formed(&s.c3s, -528e3, molar::C3S);
    let made_c3a = formed(&s.c3a, -15e3, molar::C3A);
    let made_c4af = formed(&s.c4af, -84e3, molar::C4AF);
    let cold = Table::sum(&[
        (lime + rest / molar::CAO, &s.cao),
        (silica, &s.sio2),
        (alumina, &s.al2o3),
        (c4af, &s.fe2o3),
        (mgo / molar::MGO, &s.mgo),
    ]);
    let adds = [
        Table::sum(&[(calcite, &s.caco3), (-calcite, &s.cao)]).map(|_, h| h - calcine),
        Table::sum(&[(silica, &c2s), (-2.0 * silica, &s.cao), (-silica, &s.sio2)]),
        Table::sum(&[
            (c3a, &made_c3a),
            (c4af, &made_c4af),
            (-3.0 * c3a - 4.0 * c4af, &s.cao),
            (-c3a - c4af, &s.al2o3),
            (-c4af, &s.fe2o3),
        ]),
        Table::sum(&[(alite, &c3s), (-alite, &c2s), (-alite, &s.cao)]),
    ];
    let full = |oxides: &Table| Table::sum(&[(1.0, oxides), (1.0, &adds[1]), (1.0, &adds[2]), (1.0, &adds[3])]);
    let solid = full(&cold);
    // What the plants' own heat content of clinker leaves for the liquid.
    let melt = CLINKER_1450 - (solid.at(1450.0 + ZERO) - solid.at(ZERO));
    let oxides = cold.map(|t, h| h + melt * ((t - ZERO - LIQUID[0]) / (LIQUID[1] - LIQUID[0])).clamp(0.0, 1.0));
    let clinker_heat = full(&oxides);
    Ok(Minerals { oxides, adds, clinker: clinker_heat, melt, co2: calcite * clinker })
}
