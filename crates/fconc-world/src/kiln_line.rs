//! The heat that a whole kiln line takes: preheater, calciner, kiln and cooler (plan §44.47, BD-134).
//!
//! [`solve`] works a line out from the clinker back to the raw meal and gives its fuel. Every part takes what the next
//! one gives, until nothing changes any more. A preheater stage mixes gas and meal, which leave at one temperature, and
//! its cyclone catches a given part of the meal. The calciner's fuel brings its gas and meal to a given temperature
//! with a given part of the stone calcined, and the kiln's fuel makes clinker of the rest. In the cooler the clinker
//! moves along as a bed while air blows up through it.
//!
//! All sums are in whole numbers: billionths of a kilogram, millionths of a kelvin and millijoules, for one kilogram of
//! clinker. Shares are in millionths. Heat is counted from the elements at 298.15 K. `tools/twin/kiln_line.py` does the
//! same steps in the same order, and `fconc kiln line` is held to its answers.

/// A flow of the sixteen substances, in billionths of a kilogram, in the order of the constants below.
pub type Flow = [i128; KINDS];
/// How many substances there are.
pub const KINDS: usize = 16;
/// The substances' names, in the order of a [`Flow`].
pub const NAMES: [&str; KINDS] = [
    "N2", "O2", "CO2", "H2O", "SO2", "CaCO3", "MgCO3", "CaO", "MgO", "SiO2", "Al2O3", "Fe2O3", "C2S", "C3S", "C3A",
    "C4AF",
];
const N2: usize = 0;
const O2: usize = 1;
/// Where carbon dioxide stands in a [`Flow`].
pub const CO2: usize = 2;
/// Where steam stands in a [`Flow`].
pub const H2O: usize = 3;
const SO2: usize = 4;
const CACO3: usize = 5;
const MGCO3: usize = 6;
const CAO: usize = 7;
const MGO: usize = 8;
const SIO2: usize = 9;
const AL2O3: usize = 10;
const FE2O3: usize = 11;
const C2S: usize = 12;
const C3S: usize = 13;
const C3A: usize = 14;
const C4AF: usize = 15;
/// CaO, SiO2, Al2O3, Fe2O3 and MgO, in which meals and ashes are given.
const FIVE: [usize; 5] = [CAO, SIO2, AL2O3, FE2O3, MGO];

/// A kilogram.
pub const KG: i128 = 1_000_000_000;
/// A kelvin.
pub const K: i128 = 1_000_000;
/// 0 °C.
pub const ZERO_C: i128 = 273_150_000;
const T0: i128 = 298_150_000;
const MILLION: i128 = 1_000_000;
const UNIT: i128 = 1_000_000_000_000;
const LAYERS: usize = 10;
const SLICES: i128 = 120;
const ROUNDS: usize = 400;
/// What the clinker's liquid holds beyond the solid phases, and between which temperatures it grows to that.
const MELT: i128 = 145_000_000;
const MELTS: [i128; 2] = [1200 * K + ZERO_C, 1450 * K + ZERO_C];
const FIRST_GAIN: i128 = 200_000_000;

/// The settings describe no line that could run. The words say why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoLine(pub &'static str);

/// What each substance holds at the temperatures of `grid`.
#[derive(Clone, Debug)]
pub struct Heats {
    /// Temperatures, the first one 298.15 K.
    pub grid: Vec<i128>,
    /// Milligrams per mole.
    pub mol: Flow,
    /// For each substance the millijoules in a kilogram at each temperature.
    pub rows: Vec<Vec<i128>>,
    /// The same for liquid water at 298.15 K.
    pub water: i128,
    /// And for the water bound in clay.
    pub clay_water: i128,
}

/// A fuel as it is burnt. Shares are millionths of its mass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fuel {
    /// Carbon.
    pub c: i128,
    /// Hydrogen, without the water's.
    pub h: i128,
    /// Sulfur.
    pub s: i128,
    /// Nitrogen.
    pub n: i128,
    /// Oxygen, without the water's.
    pub o: i128,
    /// Water.
    pub water: i128,
    /// Ash.
    pub ash: i128,
    /// CaO, SiO2, Al2O3, Fe2O3 and MgO in the ash.
    pub ash_oxides: [i128; 5],
    /// Net heat in millijoules per kilogram.
    pub heat: i128,
}

/// Heat that leaves through the walls of each part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Losses {
    /// The preheater's stages above the calciner.
    pub tower: i128,
    /// The calciner with its cyclone.
    pub calciner: i128,
    /// The kiln.
    pub kiln: i128,
    /// The duct that brings the cooler's air to the calciner.
    pub duct: i128,
    /// The cooler.
    pub cooler: i128,
}

/// A kiln line's settings.
#[derive(Clone, Debug)]
pub struct Line {
    /// The share of the meal that each cyclone catches, from the top down; the last is the calciner's.
    pub cyclones: Vec<i128>,
    /// Air that leaks into each stage.
    pub false_air: Vec<i128>,
    /// A kilogram of dry meal, from [`meal`].
    pub meal: Flow,
    /// Water bound in the clay, of the dry meal.
    pub clay_water: i128,
    /// Water that the meal carries, of the dry meal.
    pub meal_water: i128,
    /// The meal's temperature.
    pub meal_t: i128,
    /// The air's.
    pub air_t: i128,
    /// The kiln burner's fuel.
    pub kiln_fuel: Fuel,
    /// The calciner's.
    pub calciner_fuel: Fuel,
    /// The share of the limestone that the calciner calcines.
    pub calcined: i128,
    /// The calciner's temperature.
    pub calciner_t: i128,
    /// The kiln gas's at the kiln's inlet.
    pub kiln_gas_t: i128,
    /// The clinker's when it falls into the cooler.
    pub burning_t: i128,
    /// The clinker's behind the cooler.
    pub clinker_out_t: i128,
    /// Oxygen in the dry gas at the kiln's inlet.
    pub kiln_o2: i128,
    /// And behind the calciner.
    pub calciner_o2: i128,
    /// Cold air through the kiln's burner.
    pub kiln_primary: i128,
    /// And through the calciner's.
    pub calciner_primary: i128,
    /// Air blown into the cooler.
    pub cooling_air: i128,
    /// Heat through the walls.
    pub losses: Losses,
    /// Free lime in the clinker.
    pub free_lime: i128,
    /// Dust that goes round between kiln and calciner.
    pub kiln_dust: i128,
}

/// What the cooler does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cooler {
    /// The temperature of the air that goes to the burners.
    pub air_t: i128,
    /// The rest of the air, its temperature and its heat.
    pub vent: i128,
    /// Its temperature.
    pub vent_t: i128,
    vent_heat: i128,
    /// The clinker's temperature behind the cooler.
    pub clinker_t: i128,
    clinker_heat: i128,
}

/// The line once nothing changes any more.
#[derive(Clone, Debug)]
pub struct Steady {
    /// The cooler's only number: how far the air comes to the clinker's temperature in one layer, in billionths.
    pub gain: i128,
    /// The kiln's fuel.
    pub kiln_fuel: i128,
    /// The calciner's.
    pub calciner_fuel: i128,
    /// The heat of the kiln's fuel.
    pub kiln_heat: i128,
    /// The heat of all fuel.
    pub heat: i128,
    /// The stages' temperatures from the top down; the last is the calciner's.
    pub stages: Vec<i128>,
    /// The gas that leaves the top stage.
    pub exhaust: Flow,
    /// What it holds above 100 °C.
    pub above_100: i128,
    /// Carbon dioxide from the stone.
    pub stone_co2: i128,
    /// And from the fuel.
    pub fuel_co2: i128,
    /// Hot air to the kiln.
    pub second: i128,
    /// And to the calciner.
    pub third: i128,
    /// The cooler.
    pub cooler: Cooler,
    /// Dry meal that becomes clinker.
    pub meal: i128,
    /// Dry meal that is fed: with what the top cyclone does not catch.
    pub fed: i128,
    /// That dust.
    pub dust: i128,
    /// Where the heat comes from.
    pub comes: [(&'static str, i128); 2],
    /// And where it goes.
    pub goes: [(&'static str, i128); 7],
}

/// n/d to the nearest whole number, halves away from zero.
fn div(n: i128, d: i128) -> i128 {
    (2 * n.abs() + d) / (2 * d) * n.signum()
}

fn add(flows: &[&Flow]) -> Flow {
    std::array::from_fn(|k| flows.iter().map(|flow| flow[k]).sum())
}

fn times(flow: &Flow, n: i128, d: i128) -> Flow {
    flow.map(|kg| div(kg * n, d))
}

fn only(kind: usize, kg: i128) -> Flow {
    let mut out = [0; KINDS];
    out[kind] = kg;
    out
}

fn five(flow: &Flow) -> i128 {
    FIVE.iter().map(|&k| flow[k]).sum()
}

/// Air with 1% of moisture. Its argon counts as nitrogen.
fn air(kg: i128) -> Flow {
    let dry = div(kg * 99, 100);
    let oxygen = div(dry * 2314, 10_000);
    let mut out = [0; KINDS];
    (out[N2], out[O2], out[H2O]) = (dry - oxygen, oxygen, kg - dry);
    out
}

/// Air that has lost so much oxygen to a fire.
fn spent(kg: i128, oxygen: i128) -> Flow {
    let mut out = air(kg);
    out[O2] -= oxygen;
    out
}

/// Points of a flow's temperature and heat.
type Curve = Vec<[i128; 2]>;

/// Reads one column of a curve at a value of the other, which is column `key`.
fn between(rows: &[[i128; 2]], x: i128, key: usize) -> i128 {
    let i = (1..rows.len() - 1).take_while(|&i| x >= rows[i][key]).last().unwrap_or(0);
    let (a, b) = (rows[i], rows[i + 1]);
    a[1 - key] + div((x - a[key]) * (b[1 - key] - a[1 - key]), b[key] - a[key])
}

impl Heats {
    /// What a flow holds.
    #[must_use]
    pub fn of(&self, flow: &Flow, at: i128) -> i128 {
        let i = (1..self.grid.len() - 1).take_while(|&i| at >= self.grid[i]).last().unwrap_or(0);
        let (wide, x) = (self.grid[i + 1] - self.grid[i], at - self.grid[i]);
        let sum = flow.iter().zip(&self.rows).map(|(kg, row)| kg * (row[i] * wide + (row[i + 1] - row[i]) * x));
        div(sum.sum(), wide * KG)
    }

    /// The temperature at which a flow holds so much.
    fn temperature(&self, flow: &Flow, heat: i128) -> i128 {
        let want = heat * KG;
        let held = |i: usize| flow.iter().zip(&self.rows).map(|(kg, row)| kg * row[i]).sum::<i128>();
        let (mut i, mut low, mut high) = (0, held(0), held(1));
        while i < self.grid.len() - 2 && high <= want {
            i += 1;
            (low, high) = (high, held(i + 1));
        }
        self.grid[i] + div((want - low) * (self.grid[i + 1] - self.grid[i]), high - low)
    }

    /// A flow's heat at the table's temperatures, and with a liquid also where that begins and ends.
    fn curve(&self, flow: &Flow, melt: i128) -> Curve {
        let mut at = self.grid.clone();
        if melt > 0 {
            at.extend(MELTS);
            at.sort_unstable();
            at.dedup();
        }
        let wide = MELTS[1] - MELTS[0];
        at.into_iter()
            .map(|t| [t, self.of(flow, t) + div(melt * (t.clamp(MELTS[0], MELTS[1]) - MELTS[0]), wide)])
            .collect()
    }

    /// The dry gas without its oxygen, and the oxygen, in billionths of a mole.
    #[must_use]
    pub fn dry(&self, flow: &Flow) -> (i128, i128) {
        let moles = |k: usize| div(flow[k] * MILLION, self.mol[k]);
        (moles(N2) + moles(CO2) + moles(SO2), moles(O2))
    }

    /// The air with which a gas keeps so much oxygen, once `oxygen` is burnt.
    fn air_for(&self, gas: &Flow, oxygen: i128, percent: i128) -> Result<i128, NoLine> {
        let (rest, has) = self.dry(gas);
        let left = MILLION - percent;
        let lacks = percent * rest - left * has + div(left * oxygen * MILLION, self.mol[O2]);
        let gives = div(left * 99 * 2314 * MILLION, self.mol[O2]) - div(percent * 99 * 7686 * MILLION, self.mol[N2]);
        if gives <= 0 {
            return Err(NoLine("a gas can't keep that much oxygen"));
        }
        Ok(div(lacks * MILLION, gives))
    }

    /// The meal with so much of its limestone and all of its magnesite turned into oxides, and the gas.
    fn calcine(&self, meal: &Flow, share: i128) -> (Flow, i128) {
        let mut out = *meal;
        let (lime, magnesite) = (div(meal[CACO3] * share, MILLION), meal[MGCO3]);
        out[CACO3] -= lime;
        out[MGCO3] = 0;
        out[CAO] += div(lime * self.mol[CAO], self.mol[CACO3]);
        out[MGO] += div(magnesite * self.mol[MGO], self.mol[MGCO3]);
        let gas = div(lime * self.mol[CO2], self.mol[CACO3]) + div(magnesite * self.mol[CO2], self.mol[MGCO3]);
        (out, gas)
    }

    /// Bogue's phases, with exact molar masses.
    fn phases(&self, oxides: &Flow, free: i128) -> Result<Flow, NoLine> {
        let moles = |k: usize, kg: i128| div(kg * MILLION, self.mol[k]);
        let lime = moles(CAO, oxides[CAO] - free);
        let ferrite = moles(FE2O3, oxides[FE2O3]);
        let aluminate = moles(AL2O3, oxides[AL2O3]) - ferrite;
        let silica = moles(SIO2, oxides[SIO2]);
        let alite = lime - 4 * ferrite - 3 * aluminate - 2 * silica;
        let belite = silica - alite;
        if aluminate.min(alite).min(belite) < 0 {
            return Err(NoLine(
                "Bogue's rule finds no alite, belite or aluminate in this clinker; look at the meal's oxides",
            ));
        }
        let mut out = [0; KINDS];
        for (k, n) in [(C4AF, ferrite), (C3A, aluminate), (C3S, alite), (C2S, belite)] {
            out[k] = div(n * self.mol[k], MILLION);
        }
        (out[CAO], out[MGO]) = (free, oxides[MGO]);
        Ok(out)
    }

    /// The bed on the cooler's grate. The first `taken` of the air goes to the burners.
    fn cooler(&self, line: &Line, clinker: &Flow, taken: i128, gain: i128) -> Cooler {
        let (bed, wind) = (self.curve(clinker, MELT), self.curve(&air(KG), 0));
        let blown = line.cooling_air;
        let mut held = [between(&bed, line.burning_t, 0) - line.losses.cooler; LAYERS];
        let mut hot = [between(&bed, held[0], 1); LAYERS];
        let cold = between(&wind, line.air_t, 0);
        let (mut to_burners, mut away) = (0, 0);
        for column in 0..SLICES {
            let (mut warm, mut has) = (line.air_t, cold);
            for (held, hot) in held.iter_mut().zip(&mut hot) {
                warm += div((*hot - warm) * gain, KG);
                let then = between(&wind, warm, 0);
                *held -= div(blown * LAYERS as i128 * (then - has), SLICES * KG);
                *hot = between(&bed, *held, 1);
                has = then;
            }
            let mine = (taken * SLICES - column * blown).clamp(0, blown);
            to_burners += mine * has;
            away += (blown - mine) * has;
        }
        let vent = blown - taken;
        let (to_burners, vent_heat) = (div(to_burners, SLICES * KG), div(away, SLICES * KG));
        let clinker_heat = div(held.iter().sum(), LAYERS as i128);
        Cooler {
            air_t: between(&wind, div(to_burners * KG, taken), 1),
            vent,
            vent_t: between(&wind, div(vent_heat * KG, vent), 1),
            vent_heat,
            clinker_t: between(&bed, clinker_heat, 1),
            clinker_heat,
        }
    }
}

/// What a fire leaves and takes.
struct Fire {
    gas: Flow,
    ash: Flow,
    oxygen: i128,
    heat: i128,
}

impl Fuel {
    fn burn(&self, heats: &Heats, kg: i128) -> Fire {
        let of = |share: i128, n: i128, d: i128| div(kg * share * n, MILLION * d);
        let mut gas = [0; KINDS];
        gas[CO2] = of(self.c, heats.mol[CO2], 12_011);
        gas[H2O] = of(self.h, heats.mol[H2O], 2_016) + of(self.water, 1, 1);
        gas[SO2] = of(self.s, heats.mol[SO2], 32_060);
        gas[N2] = of(self.n, 1, 1);
        let oxygen =
            of(self.c, heats.mol[O2], 12_011) + of(self.h, heats.mol[O2], 4_032) + of(self.s, heats.mol[O2], 32_060)
                - of(self.o, 1, 1);
        let mut ash = [0; KINDS];
        for (k, share) in FIVE.into_iter().zip(self.ash_oxides) {
            ash[k] = div(kg * self.ash * share, MILLION * MILLION);
        }
        Fire { gas, ash, oxygen, heat: div(self.heat * kg, KG) }
    }

    /// The net heat that the elements promise by Mendeleev's rule, 0.339 C + 1.03 H - 0.109 (O - S) - 0.0251 water in
    /// GJ per tonne for each percent, here in tens of joules per kilogram.
    #[must_use]
    pub fn by_elements(&self) -> i128 {
        3390 * self.c + 10_300 * self.h - 1090 * (self.o - self.s) - 251 * self.water
    }
}

/// A kilogram of dry meal from its CaO, SiO2, Al2O3, Fe2O3 and MgO and its loss on ignition, and the water bound in its
/// clay. Lime and magnesia are taken as carbonates, and what the loss has beyond their gas is that water.
pub fn meal(heats: &Heats, oxides: [i128; 5], loss: i128) -> Result<(Flow, i128), NoLine> {
    let [cao, sio2, al2o3, fe2o3, mgo] = oxides;
    let mut out = [0; KINDS];
    out[CACO3] = div(cao * 1000 * heats.mol[CACO3], heats.mol[CAO]);
    out[MGCO3] = div(mgo * 1000 * heats.mol[MGCO3], heats.mol[MGO]);
    (out[SIO2], out[AL2O3], out[FE2O3]) = (sio2 * 1000, al2o3 * 1000, fe2o3 * 1000);
    let bound = loss * 1000 - (out[CACO3] + out[MGCO3] - (cao + mgo) * 1000);
    if bound < -5 * KG / 1000 {
        return Err(NoLine("the meal loses less on ignition than its lime and magnesia would as carbonates"));
    }
    Ok((out, div(bound.max(0), 1000)))
}

/// For each stage the meal that the calciner has not seen, and the meal that it has.
type Pairs = Vec<[i128; 2]>;

/// What goes down from each stage and up out of it, and the feed, for one part that enters the kiln.
fn tower(caught: &[i128]) -> (Pairs, Pairs, i128) {
    let n = caught.len();
    let (mut down, mut up) = (vec![[0; 2]; n], vec![[0; 2]; n]);
    for _ in 0..ROUNDS {
        for i in 0..n - 1 {
            for k in 0..2 {
                let above = if i > 0 { down[i - 1][k] } else { UNIT * (1 - k as i128) };
                let comes = above + up[i + 1][k];
                down[i][k] = div(comes * caught[i], MILLION);
                up[i][k] = comes - down[i][k];
            }
        }
        let comes = down[n - 2][0] + down[n - 2][1];
        down[n - 1][1] = div(comes * caught[n - 1], MILLION);
        up[n - 1][1] = comes - down[n - 1][1];
    }
    let kiln = down[n - 1][1];
    let scale = |flows: Pairs| -> Pairs { flows.into_iter().map(|pair| pair.map(|v| div(v * UNIT, kiln))).collect() };
    (scale(down), scale(up), div(UNIT * UNIT, kiln))
}

/// The steady line, for at least two stages and as much false air. Without a `gain` the cooler's number is found from
/// the clinker's temperature behind it.
///
/// # Errors
/// If the settings describe no line that could run.
pub fn solve(h: &Heats, line: &Line, gain: Option<i128>) -> Result<Steady, NoLine> {
    let n = line.cyclones.len();
    let (down, up, fed) = tower(&line.cyclones);
    // What the calciner turns out for one part that the kiln takes: some is lost at the top.
    let made = UNIT + up[0][1];
    // The stage in which clay gives off its water.
    let low = n.saturating_sub(3);
    let (find, mut gain) = (gain.is_none(), gain.unwrap_or(FIRST_GAIN));
    let (amb, tc, tg, losses) = (line.air_t, line.calciner_t, line.kiln_gas_t, line.losses);
    let (mut kiln_kg, mut calciner_kg) = (45_000_000, 72_000_000);
    let mut t: Vec<i128> = (1..=n as i128).map(|i| 600 * K + div((tc - 600 * K) * i, n as i128)).collect();
    let cold = |kg: i128| h.of(&air(kg), amb);
    let share = |flow: &Flow, part: i128| times(flow, part, UNIT);
    let mut off = 0;
    for _ in 0..ROUNDS {
        let kiln = line.kiln_fuel.burn(h, kiln_kg);
        let calciner = line.calciner_fuel.burn(h, calciner_kg);
        let kept = times(&calciner.ash, UNIT, made);
        let ash = add(&[&kiln.ash, &kept]);
        let whole = five(&h.calcine(&line.meal, MILLION).0);
        let room = KG - five(&ash);
        if room < KG / 2 {
            return Err(NoLine("the fuels' ash leaves no room for the meal in the clinker"));
        }
        // Dry meal for a kilogram of clinker, with the water in its clay.
        let meal = div(KG * room, whole);
        let raw = times(&line.meal, room, whole);
        let burnt = h.calcine(&raw, MILLION).0;
        let (half, stone) = h.calcine(&raw, line.calcined);
        let (half, stone) = (add(&[&half, &kept]), div(stone * made, UNIT));
        let late = div(half[CACO3] * h.mol[CO2], h.mol[CACO3]);
        let clinker = h.phases(&add(&[&burnt, &ash]), line.free_lime)?;
        let dust = times(&clinker, line.kiln_dust, KG);
        let kiln_air = h.air_for(&kiln.gas, kiln.oxygen, line.kiln_o2)?;
        let kiln_gas = add(&[&kiln.gas, &only(CO2, late), &spent(kiln_air, kiln.oxygen)]);
        let mixed = add(&[&kiln_gas, &calciner.gas, &only(CO2, stone), &air(line.false_air[n - 1])]);
        let calciner_air = h.air_for(&mixed, calciner.oxygen, line.calciner_o2)?;
        let calciner_gas = add(&[&mixed, &spent(calciner_air, calciner.oxygen)]);
        let (second, third) = (kiln_air - line.kiln_primary, calciner_air - line.calciner_primary);
        if second <= 0 || third <= 0 {
            return Err(NoLine(
                "the burners take no hot air: there is less oxygen or more primary and false air than they need",
            ));
        }
        if second + third >= line.cooling_air {
            return Err(NoLine("the burners take more air than the cooler blows"));
        }
        let c = h.cooler(line, &clinker, second + third, gain);
        let third_heat = h.of(&air(third), c.air_t);
        let need_kiln = between(&h.curve(&clinker, MELT), line.burning_t, 0) + h.of(&kiln_gas, tg) + h.of(&dust, tg)
            - h.of(&dust, tc)
            + losses.kiln
            - h.of(&half, tc)
            - h.of(&air(second), c.air_t)
            - cold(line.kiln_primary)
            - h.of(&kiln.gas, T0)
            - h.of(&kiln.ash, T0);
        let wet = div(div(meal * line.meal_water, MILLION) * fed, UNIT);
        let clay = div(div(meal * line.clay_water, MILLION) * fed, UNIT);
        let mut gases = vec![calciner_gas; n];
        for i in (0..n - 1).rev() {
            gases[i] = add(&[&gases[i + 1], &air(line.false_air[i])]);
            if i == low {
                gases[i][H2O] += clay;
            }
            if i == 0 {
                gases[i][H2O] += wet;
            }
        }
        // 75.3 J/(mol K) is the heat capacity of water.
        let wet_in = div(wet * (h.water + div((line.meal_t - T0) * 75_300, h.mol[H2O])), KG);
        let clay_in = div(clay * h.clay_water, KG);
        let before = t.clone();
        for _ in 0..5 {
            for i in 0..n - 1 {
                let mut comes = h.of(&gases[i + 1], t[i + 1])
                    + h.of(&share(&raw, up[i + 1][0]), t[i + 1])
                    + h.of(&share(&half, up[i + 1][1]), t[i + 1])
                    + cold(line.false_air[i])
                    - div(losses.tower, n as i128 - 1);
                if i > 0 {
                    comes += h.of(&share(&raw, down[i - 1][0]), t[i - 1]);
                    comes += h.of(&share(&half, down[i - 1][1]), t[i - 1]);
                } else {
                    comes += h.of(&share(&raw, fed), line.meal_t) + wet_in;
                }
                if i == low {
                    comes += clay_in;
                }
                let (fresh, old) = (share(&raw, down[i][0] + up[i][0]), share(&half, down[i][1] + up[i][1]));
                t[i] = h.temperature(&add(&[&gases[i], &fresh, &old]), comes);
            }
        }
        t[n - 1] = tc;
        let need_calciner = h.of(&calciner_gas, tc)
            + h.of(&share(&half, down[n - 1][1] + up[n - 1][1]), tc)
            + losses.calciner
            + h.of(&dust, tc)
            - h.of(&share(&raw, down[n - 2][0]), t[n - 2])
            - h.of(&share(&half, down[n - 2][1]), t[n - 2])
            - h.of(&kiln_gas, tg)
            - h.of(&dust, tg)
            - third_heat
            + losses.duct
            - cold(line.calciner_primary + line.false_air[n - 1])
            - h.of(&calciner.gas, T0)
            - h.of(&calciner.ash, T0);
        let next = |kg: i128, need: i128, heat: i128| div(kg * need, heat).clamp(kg / 4, 4 * kg);
        let next_kiln = next(kiln_kg, need_kiln, kiln.heat);
        let next_calciner = next(calciner_kg, need_calciner, calciner.heat);
        let moved = (next_kiln - kiln_kg).abs() + (next_calciner - calciner_kg).abs();
        let drift = before.iter().zip(&t).map(|(a, b)| (a - b).abs()).max().unwrap_or(0);
        off = if find { c.clinker_t - line.clinker_out_t } else { 0 };
        if moved <= 10 && drift <= 1000 && off.abs() <= 1000 {
            if c.air_t < amb {
                return Err(NoLine("the cooler loses more heat than the clinker brings into it"));
            }
            if t[0] < 100 * K + ZERO_C {
                return Err(NoLine("the top stage would be colder than 100 C"));
            }
            let above = |flow: &Flow, at: i128| h.of(flow, at) - h.of(flow, T0);
            let top = add(&[&share(&raw, up[0][0]), &share(&half, up[0][1])]);
            let fresh = share(&raw, fed);
            let air_in =
                line.cooling_air + line.kiln_primary + line.calciner_primary + line.false_air.iter().sum::<i128>();
            let exhaust = gases[0];
            let clinker_making =
                h.of(&clinker, T0) + h.of(&top, T0) + h.of(&only(CO2, stone + late), T0) + h.of(&only(H2O, clay), T0)
                    - clay_in
                    - h.of(&fresh, T0)
                    - h.of(&add(&[&kiln.ash, &calciner.ash]), T0);
            let water_heat = div(wet * h.water, KG);
            let walls = losses.tower + losses.calciner + losses.kiln + losses.duct + losses.cooler;
            let meal_and_air = above(&fresh, line.meal_t) + wet_in - water_heat + above(&air(air_in), amb);
            return Ok(Steady {
                gain,
                kiln_fuel: kiln_kg,
                calciner_fuel: calciner_kg,
                kiln_heat: kiln.heat,
                heat: kiln.heat + calciner.heat,
                exhaust,
                above_100: h.of(&exhaust, t[0]) - h.of(&exhaust, 100 * K + ZERO_C),
                stone_co2: stone + late,
                fuel_co2: kiln.gas[CO2] + calciner.gas[CO2],
                second,
                third,
                cooler: c,
                meal,
                fed: div(meal * fed, UNIT),
                dust: top.iter().sum(),
                comes: [("fuel", kiln.heat + calciner.heat), ("meal_and_air", meal_and_air)],
                goes: [
                    ("clinker_making", clinker_making),
                    ("exhaust", above(&exhaust, t[0])),
                    ("dust", above(&top, t[0])),
                    ("meal_water", h.of(&only(H2O, wet), T0) - water_heat),
                    ("vent", c.vent_heat - h.of(&air(c.vent), T0)),
                    ("clinker", c.clinker_heat - h.of(&clinker, T0)),
                    ("shells", walls),
                ],
                stages: t,
            });
        }
        if kiln_kg.max(calciner_kg) > KG || kiln_kg.min(calciner_kg) < KG / 10_000 {
            return Err(NoLine("no fuel keeps this line running"));
        }
        kiln_kg += div(next_kiln - kiln_kg, 2);
        calciner_kg += div(next_calciner - calciner_kg, 2);
        if find {
            let step = div(gain * off.clamp(-100 * K, 100 * K), 400 * K);
            gain = (gain + step).clamp(KG / 1000, 9 * KG / 10);
        }
    }
    Err(NoLine(if off.abs() > 1000 {
        "no cooler with this air leaves the clinker as cold or as hot as clinker_out_c"
    } else {
        "the line does not settle"
    }))
}
