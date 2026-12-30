//! How hot thick concrete gets inside (plan §44.39, BD-126).
//!
//! `tools/twin/pour_table.py` fits three numbers to the measured peaks of 60 bridge members, judges them on pours that
//! they were not fitted on, and writes `archive/twin/pour.json`, which is compiled in. The program works out a new pour
//! by the same rule, and `tests/twin_pour.rs` holds both to the same degrees. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::shock::{tenths, whole};
use super::swing::{ONE, number, power};
use super::{CliError, Options, options, weather};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/pour.json");
/// Micrometres in a hundredth of a foot.
const FOOT: i128 = 3048;
/// Micrometres: about the size of a cell.
const CELL: i128 = 150_000;
/// A tenth of a pound in a cubic yard, in billionths of a kilogram in a cubic metre.
const KG: i128 = 59_327_642;
/// What concrete and soil conduct, in mW/(m K).
const CONDUCTS: i128 = 3046;
const SOIL_CONDUCTS: i128 = 1300;
/// What soil holds, in J/(m3 K).
const SOIL_HOLDS: i128 = 2_400_000;
const SOIL_CELLS: usize = 10;
/// How plywood of 19.1 mm and a blanket of 1 h·ft²·°F/BTU hold back the heat, in billionths of m2 K/W.
const WOOD: i128 = 159_167_000;
const BLANKET: i128 = 176_110_000;
/// Thousandths of its diameter: the side of the square that cools as slowly as a round column.
const ROUND: i128 = 923;
/// The ends of the table of speeds, in °C.
const COLD: i64 = -40;
const WARM: i64 = 120;
/// Hours at 22.8 °C, the end of the table of hardening.
const AGES: i128 = 4000;
/// Percent of a blanket of 1 h·ft²·°F/BTU: one that holds back all of the R 5 that it is sold as.
const TIGHT: i128 = 500;
/// Hours that a pour is followed at most.
const LONGEST: usize = 720;
/// A billion, and a million, for the sums over cells.
const BILLION: i64 = 1_000_000_000;
const MILLION: i64 = 1_000_000;
const VALUED: [&str; 14] = [
    "shape",
    "thick-ft",
    "wide-ft",
    "forms",
    "cement",
    "ash",
    "ash-class",
    "slag",
    "water",
    "placed-f",
    "air-f",
    "plant",
    "month",
    "limit-f",
];
const LIMITATION: &str = "This tells the hottest place inside one pour, for members like those that it was judged on: footings, columns, caps and walls of US bridges, 3.25 to 10 ft thick, in steel or wood forms and without cooling pipes. Its three numbers were fitted on these pours. `checks.rules` judges it by `told`: each pour by numbers that were fitted elsewhere, asked as this command asks, but with the air as it was measured. Up to one pour in ten got hotter than the upper end of `eight_of_ten_f`, the worst by much more (`spread.worst_f`), and `place_at_most_f` leaves room for that end only. Concrete that loses next to no heat stays cooler than this rule says: nine laboratory mixes that lost none all warmed less (`checks.lossless`), so for a pour far thicker than 10 ft it errs on the hot side. Only seven of these pours went over 160 °F (`checks.limit`), so that part is thinly tested. For the 21 pours of one bridge the report assumed the forms and the blankets, and took the first reading for the placing temperature. Blankets are one layer sold as R 5, as in Iowa; they held back far less, and where they hold more the pour gets hotter (`tight_blanket_f`). The cement is taken to be the mean of seven analyses of type I/II. Type III and masonry cement are not in the rule. Nor are retarders and accelerators, though some of the tested pours had them. Silica fume is best counted as cement. The class of the ash stands for its lime. Aggregate fills the yard with 5% air. The air has one temperature for days and is that of an airport nearby, there is no sun, all the concrete is placed at once, and the forms stay on until after the peak. A footing stands on soil as warm as the air. Inputs in `beyond` lie outside of what was tried. The time of the peak is rough (`checks.hour`). Whether the surface cracks depends on how much colder it is than the middle; the rule cannot tell that (`checks.difference`), so this command does not say it, and the outer cells of `section` are a picture and no forecast. None of this replaces thermometers in the concrete or the plan that an owner asks for.";

/// The concrete in a cubic yard, in tenths of a pound, and the lime in its ash in billionths.
struct Mix {
    cement: i128,
    ash: i128,
    slag: i128,
    water: i128,
    aggregate: i128,
    lime: i128,
}

/// How a mix hardens: how much warmer it would get if no heat got away, in millionths of °C; its activation energy over
/// the gas constant in billionths of K; its time in billionths of an hour; its shape in billionths; and what it holds in
/// J/(m3 K).
struct Hardens {
    rise: i128,
    energy: i128,
    time: i128,
    shape: i128,
    holds: i128,
}

/// What is poured where. Sizes are in hundredths of a foot, temperatures in millionths of °C, wind in tenths of m/s.
struct Pour {
    ground: bool,
    round: bool,
    thick: i128,
    wide: Option<i128>,
    wood: bool,
    blanket: bool,
    air: i64,
    wind: i128,
}

/// The fitted numbers in percent.
struct Rule {
    heat: i128,
    speed: i128,
    blanket: i128,
}

/// A cross-section in cells: columns from a side to the middle, rows from the top to the middle or the ground. The rest
/// is how much of a difference in temperature evens out in one step, in billionths.
struct Section {
    /// How wide and how high a cell is, in micrometres; no width where there are no sides.
    dx: Option<i128>,
    dy: i128,
    ground: bool,
    nx: usize,
    ny: usize,
    steps: i64,
    fx: i64,
    fy: i64,
    top: i64,
    side: i64,
    out: i64,
    into: i64,
    soil: i64,
}

fn times(a: i128, b: i128) -> i128 {
    (a * b).div_euclid(ONE)
}

fn small(n: i128) -> i64 {
    i64::try_from(n).expect("the sums of a pour stay far below 2^63")
}

/// Tenths of °F in millionths of °C.
fn celsius(tenths: i64) -> i64 {
    ((tenths - 320) * MILLION).div_euclid(18)
}

/// Millionths of °C in tenths of °F, to the nearest.
fn fahrenheit(millionths: i64) -> i64 {
    (millionths * 18 + MILLION / 2).div_euclid(MILLION) + 320
}

/// n/d to the nearest whole number, for numbers from 0.
pub(super) fn nearest(n: i128, d: i128) -> i64 {
    small((2 * n + d) / (2 * d))
}

/// A number of the table without its point: tenths or hundredths.
pub(super) fn scaled(value: &Json) -> i64 {
    text(value).replace('.', "").parse().expect("a compiled table holds decimals")
}

/// `n` with so many decimals.
pub(super) fn decimal(n: i64, places: u32) -> Json {
    if places == 0 {
        return whole(n);
    }
    let (unit, size) = (10_u64.pow(places), n.unsigned_abs());
    let sign = if n < 0 { "-" } else { "" };
    Json::Str(format!("{sign}{}.{:0width$}", size / unit, size % unit, width = places as usize))
}

impl Mix {
    fn cementitious(&self) -> i128 {
        self.cement + self.ash + self.slag
    }

    /// The aggregate that fills a cubic yard with 5% air. It is 2.62 times as heavy as water, cement 3.15, ash 2.4 and
    /// slag 2.9 times.
    fn filled(mut self) -> Self {
        let parts = [(self.water, 62_400), (self.cement, 196_560), (self.ash, 149_760), (self.slag, 180_960)];
        let room = 25_650_000 - parts.iter().map(|(tenths, heavy)| tenths * 100_000_000 / heavy).sum::<i128>();
        self.aggregate = (room * 163_488).div_euclid(100_000_000);
        self
    }

    /// The equations of Riding et al. (2012) for a cement of the table.
    fn hardens(&self, cement: &Json) -> Hardens {
        let of = |key: &str| i128::from(number(field(cement, key)));
        let total = self.cementitious();
        let [c, a, s, w] = [self.cement, self.ash, self.slag, self.water].map(|part| part * ONE / total);
        let ash = times(a, self.lime);
        let sulfated = times(times(times(of("c3a") + of("c4af"), c), of("so3")), c);
        let energy =
            41_230 * ONE + 1_416_000 * sulfated - 347_000 * of("alkali") - (198 * of("blaine") * ONE).div_euclid(100)
                + 29_600 * ash
                + 16_200 * s;
        let done = 1031 * w * ONE / (1000 * (194 * ONE / 1000 + w))
            + power(
                (-885 * ONE - 137_000 * times(of("c4af"), c) - 2_830_000 * times(of("alkali"), c) - 99_000 * ash)
                    .div_euclid(10_000),
            );
        let time = (2920 * ONE - 757 * times(of("c3s"), c) + 98_800 * times(of("na2o"), c) + 1440 * s + 4120 * ash)
            .div_euclid(1000);
        let shape = (-464 * ONE + 3410 * times(of("c3a"), c) - 846 * s).div_euclid(1000);
        let joules = 500 * of("c3s")
            + 260 * of("c2s")
            + 866 * of("c3a")
            + 420 * of("c4af")
            + 624 * of("so3")
            + 1186 * of("free_lime")
            + 850 * of("mgo");
        let heat = times(joules, c) + 461 * s + 1800 * ash;
        // Tenths of J/(kg K) times tenths of a pound.
        let held = total * 8000 + self.aggregate * 8374 + self.water * 41_870;
        Hardens {
            rise: total * times(heat, done.min(ONE)) * 10 / held,
            energy: (energy * 1000).div_euclid(8314),
            time: power(time),
            shape: power(shape),
            holds: held * KG / 10_000_000_000,
        }
    }

    /// The quick rule of the trade: 0.16 °F over the placing temperature for each pound of cement or its equal.
    fn quick(&self, placed: i64) -> i64 {
        let (total, part) = (self.cementitious(), 100 * self.slag);
        let slag = if part <= 20 * total {
            105
        } else if part <= 45 * total {
            100
        } else if part <= 65 * total {
            90
        } else {
            80
        };
        let ash = if self.lime > 15 * ONE / 100 { 80 } else { 50 };
        placed + nearest(16 * (100 * self.cement + slag * self.slag + ash * self.ash), 10_000)
    }
}

impl Hardens {
    /// How much faster than at 22.8 °C it hardens at each whole °C, in billionths.
    fn speeds(&self) -> Vec<i64> {
        let speed = |c: i64| {
            let kelvin = i128::from(27_315 + 100 * c);
            small(power((-self.energy * (29_595 - kelvin) * 100).div_euclid(kelvin * 29_595)))
        };
        (COLD..=WARM).map(speed).collect()
    }

    /// The part of the hardening that is done after each whole hour at 22.8 °C, in billionths.
    fn done(&self, speed: i128) -> Vec<i64> {
        let time = self.time * 100 / speed;
        let (mut ages, mut done) = (vec![0], vec![0]);
        for sixteenths in -64..=80 {
            let u = (sixteenths * ONE).div_euclid(16);
            ages.push(times(time, power((u * ONE).div_euclid(self.shape))));
            done.push(power(-power(-u)));
        }
        let mut at = 0;
        let part = |hour: i128| {
            let age = hour * ONE;
            while at + 1 < ages.len() && ages[at + 1] <= age {
                at += 1;
            }
            let Some(next) = ages.get(at + 1) else { return small(done[at]) };
            small(done[at] + ((done[at + 1] - done[at]) * (age - ages[at])).div_euclid(next - ages[at]))
        };
        (0..=AGES).map(part).collect()
    }
}

/// What a table says between two of its rows, which are `unit` apart.
fn lookup(table: &[i64], value: i64, unit: i64) -> i64 {
    let last = i64::try_from(table.len()).expect("a short table") - 2;
    let row = value.div_euclid(unit).clamp(0, last);
    let part = (value - row * unit).clamp(0, unit);
    let at = usize::try_from(row).expect("a row of the table");
    table[at] + ((table[at + 1] - table[at]) * part).div_euclid(unit)
}

fn slices(length: i128, least: i128, most: i128) -> i128 {
    ((length + CELL - 1) / CELL).max(least).min(most)
}

impl Section {
    fn new(pour: &Pour, holds: i128, blanket: i128) -> Self {
        let (mut thick, mut wide) = (pour.thick * FOOT, pour.wide.map(|wide| wide * FOOT));
        if pour.round {
            thick = thick * ROUND / 1000;
            wide = Some(thick);
        }
        let deep = if pour.ground { thick } else { thick / 2 };
        let ny = if pour.ground { slices(deep, 8, 16) } else { slices(deep, 4, 8) };
        // Beyond four times the thickness more width changes nothing in the middle.
        let half = wide.map(|wide| (wide / 2).min(2 * thick));
        let nx = half.map_or(1, |half| slices(half, 4, 8));
        let (dy, dx) = (deep / ny, half.map(|half| half / nx));
        // What evens out between two cells in an hour.
        let across = |size: i128| 3600 * CONDUCTS * 10_i128.pow(18) / (holds * size * size);
        let (fy, fx) = (across(dy), dx.map_or(0, across));
        let steps = ((3 * (fx + fy) + ONE - 1) / ONE).max(4);
        let film = 36 * ONE / (380 + 14 * pour.wind.min(50));
        let cover = if pour.blanket { BLANKET * blanket / 100 } else { 0 };
        let side = cover + if pour.wood { WOOD } else { 0 };
        let top = if pour.ground { cover } else { side };
        let hour = 3600 * 10_i128.pow(24);
        let lost =
            |size: i128, over: i128| hour / (steps * holds * size * (film + over + size * 1_000_000 / (2 * CONDUCTS)));
        let through = dy * 1_000_000 / (2 * CONDUCTS) + CELL * 1_000_000 / (2 * SOIL_CONDUCTS);
        Self {
            dx,
            dy,
            ground: pour.ground,
            nx: usize::try_from(nx).expect("eight columns at most"),
            ny: usize::try_from(ny).expect("sixteen rows at most"),
            steps: small(steps),
            fx: small(fx / steps),
            fy: small(fy / steps),
            top: small(lost(dy, top)),
            side: small(dx.map_or(0, |dx| lost(dx, side))),
            out: small(hour / (steps * holds * dy * through)),
            into: small(hour / (steps * SOIL_HOLDS * CELL * through)),
            soil: small(3600 * SOIL_CONDUCTS * 10_i128.pow(18) / (SOIL_HOLDS * CELL * CELL * steps)),
        }
    }

    /// The hottest place: in the middle column, and there in the middle row or, on the ground, in any. Cells stand half
    /// a cell away from the middle, so it is an eighth of the last difference warmer there.
    fn hottest(&self, now: &[Vec<i64>]) -> i64 {
        let middle = |y: usize| {
            let warm = now[self.nx - 1][y];
            if self.nx > 1 { warm + (warm - now[self.nx - 2][y]).div_euclid(8) } else { warm }
        };
        if self.ground {
            return (0..self.ny).map(middle).max().expect("there are rows");
        }
        let last = middle(self.ny - 1);
        last + (last - middle(self.ny - 2)).div_euclid(8)
    }
}

/// `n` billionths of a difference.
fn share(n: i64, difference: i64) -> i64 {
    (n * difference).div_euclid(BILLION)
}

/// The hottest place of a pour, hour by hour in millionths of °C, until a day after its peak.
fn solve(pour: &Pour, placed: i64, hardens: &Hardens, rule: &Rule) -> Vec<i64> {
    watch(pour, placed, hardens, rule, |_| {})
}

/// The same, and `seen` gets the temperatures of every hour: columns from the side to the middle, each from the top down
/// and on into the soil.
fn watch(pour: &Pour, placed: i64, hardens: &Hardens, rule: &Rule, mut seen: impl FnMut(&[Vec<i64>])) -> Vec<i64> {
    let s = Section::new(pour, hardens.holds, rule.blanket);
    let (speeds, done) = (hardens.speeds(), hardens.done(rule.speed));
    let (rise, air, ny) = (small(hardens.rise * rule.heat / 100), pour.air, s.ny);
    let deep = if s.ground { ny + SOIL_CELLS } else { ny };
    let mut column = vec![placed; ny];
    column.resize(deep, air);
    let mut now = vec![column; s.nx];
    let mut ages = vec![vec![0_i64; ny]; s.nx];
    let mut parts = ages.clone();
    let mut curve = Vec::new();
    for hour in 0..=LONGEST {
        seen(&now);
        curve.push(s.hottest(&now));
        let most = curve.iter().max().expect("an hour at least");
        if hour >= 36 && !curve[curve.len() - 24..].contains(most) {
            break;
        }
        for _ in 0..s.steps {
            let mut new = now.clone();
            for (x, column) in now.iter().enumerate() {
                for (y, warm) in column[..ny].iter().enumerate() {
                    let age = &mut ages[x][y];
                    *age += lookup(&speeds, warm - COLD * MILLION, MILLION) / s.steps;
                    let part = lookup(&done, *age, BILLION);
                    new[x][y] += share(rise, part - parts[x][y]);
                    parts[x][y] = part;
                }
                for y in 1..ny {
                    let flow = share(s.fy, column[y - 1] - column[y]);
                    new[x][y - 1] -= flow;
                    new[x][y] += flow;
                }
                new[x][0] -= share(s.top, column[0] - air);
                if s.ground {
                    new[x][ny - 1] -= share(s.out, column[ny - 1] - column[ny]);
                    new[x][ny] += share(s.into, column[ny - 1] - column[ny]);
                    for y in ny + 1..deep {
                        let flow = share(s.soil, column[y - 1] - column[y]);
                        new[x][y - 1] -= flow;
                        new[x][y] += flow;
                    }
                }
                if let Some(next) = now.get(x + 1) {
                    for y in 0..ny {
                        let flow = share(s.fx, column[y] - next[y]);
                        new[x][y] -= flow;
                        new[x + 1][y] += flow;
                    }
                }
            }
            if s.nx > 1 {
                for y in 0..ny {
                    new[0][y] -= share(s.side, now[0][y] - air);
                }
            }
            now = new;
        }
    }
    curve
}

/// The cells every six hours in °F, each hour in rows from the top down, and where their middles lie in feet.
fn section(s: &Section, seen: &[Vec<Vec<i64>>]) -> Json {
    let place = |size: i128, many: usize| {
        let middles = (0..many).map(|i| {
            let halves = 2 * i128::try_from(i).expect("sixteen cells at most") + 1;
            decimal(nearest(halves * size, 2 * FOOT), 2)
        });
        Json::Arr(middles.collect())
    };
    let row = |now: &[Vec<i64>], y: usize| now.iter().map(|column| tenths(fahrenheit(column[y]))).collect();
    let rows = |now: &Vec<Vec<i64>>| Json::Arr((0..s.ny).map(|y| Json::Arr(row(now, y))).collect());
    Json::obj(vec![
        ("across_ft", s.dx.map_or(Json::Null, |dx| place(dx, s.nx))),
        ("down_ft", place(s.dy, s.ny)),
        ("cells_f", Json::Arr(seen.iter().step_by(6).map(rows).collect())),
    ])
}

/// The peak in tenths of °F and the first hour of it.
fn peak(curve: &[i64]) -> (i64, usize) {
    let most = curve.iter().max().expect("an hour at least");
    (fahrenheit(*most), curve.iter().position(|warm| warm == most).expect("the peak is on the curve"))
}

/// A number with at most so many decimals between two others, in units of the last of them.
pub(super) fn between(given: &str, name: &str, places: usize, low: i64, high: i64) -> Result<i64, CliError> {
    let (sign, size) = given.strip_prefix('-').map_or((1, given), |size| (-1, size));
    let (before, after) = size.split_once('.').unwrap_or((size, ""));
    let digits = !before.is_empty()
        && (before == "0" || !before.starts_with('0'))
        && after.len() <= places
        && after.is_empty() != size.contains('.')
        && before.bytes().chain(after.bytes()).all(|byte| byte.is_ascii_digit());
    let unit = if places == 0 { 1 } else { 100 };
    let found = if digits { format!("{before}{after:0<places$}").parse::<i64>().ok() } else { None };
    let found = found.map(|n| sign * n).filter(|n| (low * unit..=high * unit).contains(n));
    found.ok_or_else(|| {
        let kind = if places == 0 { "a whole number" } else { "a number with at most two decimals" };
        CliError::usage(format!("--{name} is {kind} from {low} to {high}"))
    })
}

/// One of a few words.
pub(super) fn word<'a>(opts: &'a Options, name: &str, words: &[&str]) -> Result<&'a str, CliError> {
    let given = opts.required(name)?;
    if words.contains(&given) {
        return Ok(given);
    }
    Err(CliError::usage(format!("--{name} is one of {}", words.join(", "))))
}

/// What the command says about one pour.
fn told(table: &Json, opts: &Options) -> Result<Json, CliError> {
    let shape = word(opts, "shape", &["formed", "ground", "round"])?;
    let thick = between(opts.required("thick-ft")?, "thick-ft", 2, 2, 16)?;
    let wide = match opts.optional("wide-ft") {
        Some(_) if shape == "round" => return Err(CliError::usage("--wide-ft goes with --shape formed or ground")),
        Some(wide) => Some(between(wide, "wide-ft", 2, 2, 200)?),
        None => None,
    };
    let forms = word(opts, "forms", &["steel", "wood"])?;
    let pounds = |name: &str, low: i64, high: i64| match opts.optional(name) {
        None if low == 0 => Ok(0),
        _ => between(opts.required(name)?, name, 0, low, high),
    };
    let (cement, ash) = (pounds("cement", 100, 1200)?, pounds("ash", 0, 800)?);
    let (slag, water) = (pounds("slag", 0, 1000)?, pounds("water", 100, 500)?);
    let class = match opts.optional("ash-class") {
        None if ash == 0 => None,
        Some(_) if ash > 0 => Some(word(opts, "ash-class", &["F", "C"])?),
        _ => return Err(CliError::usage("--ash and --ash-class F or C go together")),
    };
    let placed = 10 * between(opts.required("placed-f")?, "placed-f", 0, 32, 110)?;
    let limit = 10 * opts.optional("limit-f").map_or(Ok(160), |given| between(given, "limit-f", 0, 100, 250))?;
    let (air, wind, station) = match (opts.optional("air-f"), opts.optional("plant"), opts.optional("month")) {
        (Some(air), None, None) => {
            let air = celsius(10 * between(air, "air-f", 0, -40, 120)?);
            (air, scaled(field(table, "wind_m_s")), Json::Null)
        }
        (None, Some(plant), Some(month)) => {
            let month = weather::month(plant, between(month, "month", 0, 1, 12)?)?;
            (month.air * MILLION / 10, month.wind, Json::Str(month.station))
        }
        _ => return Err(CliError::usage("Say how warm the air is with --air-f, or with --plant and --month")),
    };
    let tenth = |pounds: i64| i128::from(10 * pounds);
    let lime = match class {
        None => 0,
        Some("C") => 22 * ONE / 100,
        Some(_) => 9 * ONE / 100,
    };
    let mix =
        Mix { cement: tenth(cement), ash: tenth(ash), slag: tenth(slag), water: tenth(water), aggregate: 0, lime }
            .filled();
    let hardens = mix.hardens(field(table, "usual_cement"));
    let blanket = opts.switch("blanket");
    let pour = Pour {
        ground: shape == "ground",
        round: shape == "round",
        thick: thick.into(),
        wide: wide.map(i128::from),
        wood: forms == "wood",
        blanket,
        air,
        wind: wind.into(),
    };
    let fitted = |key: &str| i128::from(number(field(field(table, "rule"), key)));
    let rule = Rule { heat: fitted("heat"), speed: fitted("speed"), blanket: fitted("blanket") };
    let mut seen = Vec::new();
    let curve = watch(&pour, celsius(placed), &hardens, &rule, |now| seen.push(now.to_vec()));
    let (top, hour) = peak(&curve);
    let shown = opts.switch("section").then(|| section(&Section::new(&pour, hardens.holds, rule.blanket), &seen));
    let tight = blanket.then(|| peak(&solve(&pour, celsius(placed), &hardens, &Rule { blanket: TIGHT, ..rule })).0);
    let [cooler, hotter] = ["cooler_f", "hotter_f"].map(|end| scaled(field(field(table, "spread"), end)));
    // The warmest whole °F at which the upper end stays under the limit; 31 is taken to pass, and 111 to fail.
    let (mut low, mut high) = (31, 111);
    while high - low > 1 {
        let middle = (low + high) / 2;
        if peak(&solve(&pour, celsius(10 * middle), &hardens, &rule)).0 + hotter <= limit {
            low = middle;
        } else {
            high = middle;
        }
    }
    let total = mix.cementitious();
    let measures = [
        ("thick_ft", thick),
        ("cementitious_lb", nearest(total, 10)),
        ("ash_percent", nearest(100 * mix.ash, total)),
        ("slag_percent", nearest(100 * mix.slag, total)),
        ("water_ratio", nearest(100 * mix.water, total)),
        ("placed_f", placed),
        ("air_f", fahrenheit(air)),
    ];
    let beyond = items(field(table, "tested")).iter().zip(measures).filter_map(|(row, (name, asked))| {
        assert_eq!(text(field(row, "input")), name, "the compiled pour table lists its inputs in this order");
        let (least, most) = (field(row, "least"), field(row, "most"));
        if (scaled(least)..=scaled(most)).contains(&asked) {
            return None;
        }
        let places = text(least).split_once('.').map_or(0, |(_, after)| after.len());
        let asked = decimal(asked, u32::try_from(places).expect("two decimals at most"));
        Some(Json::obj(vec![
            ("input", Json::str(name)),
            ("asked", asked),
            ("least", least.clone()),
            ("most", most.clone()),
        ]))
    });
    Ok(Json::obj(vec![
        (
            "pour",
            Json::obj(vec![
                ("shape", Json::str(shape)),
                ("thick_ft", decimal(thick, 2)),
                ("wide_ft", wide.map_or(Json::Null, |wide| decimal(wide, 2))),
                ("forms", Json::str(forms)),
                ("blanket", Json::Bool(blanket)),
                ("cement_lb", whole(cement)),
                ("ash_lb", whole(ash)),
                ("ash_class", class.map_or(Json::Null, Json::str)),
                ("slag_lb", whole(slag)),
                ("water_lb", whole(water)),
                ("aggregate_lb", whole(nearest(mix.aggregate, 10))),
                ("placed_f", tenths(placed)),
                ("air_f", tenths(fahrenheit(air))),
                ("wind_m_s", tenths(wind)),
                ("station", station),
            ]),
        ),
        ("peak_f", tenths(top)),
        ("peak_hour", Json::Str(hour.to_string())),
        ("eight_of_ten_f", Json::Arr(vec![tenths(top + cooler), tenths(top + hotter)])),
        ("tight_blanket_f", tight.map_or(Json::Null, tenths)),
        ("quick_rule_f", tenths(mix.quick(placed))),
        ("limit_f", tenths(limit)),
        ("place_at_most_f", if low > 31 { whole(low) } else { Json::Null }),
        ("beyond", Json::Arr(beyond.collect())),
        ("curve_f", Json::Arr(curve.iter().step_by(6).map(|warm| tenths(fahrenheit(*warm))).collect())),
        ("section", shown.unwrap_or(Json::Null)),
    ]))
}

pub(super) fn pour(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &["blanket", "section"])?;
    let table = Json::parse(TABLE).expect("the compiled pour table is JSON");
    let told = if args.is_empty() { Json::Null } else { told(&table, &opts)? };
    let given = |key: &'static str| (key, field(&table, key).clone());
    let pours = if args.is_empty() { field(&table, "pours").clone() } else { Json::Null };
    Ok(VerbOutput::TwinPour(JsonDocument(Json::obj(vec![
        ("scope", Json::str("HeatInsideThickConcrete")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("reports"),
        given("rule"),
        given("spread"),
        given("tested"),
        ("told", told),
        ("pours", pours),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
