//! GATE-SCORE-01, M0 leg in part (plan P2 §10.3, §10.7; ADR-FCST-03; GPR EM-10; IR-19): the proper-score fixtures,
//! run against `fconc_ledger::forecast_registry`.
//!
//! - FX-SCORE-PROPER-01, Brier half. On the 1,326-point step-0.02 grid of 3-outcome forecasts, the expected Brier
//!   score under every grid truth (`gpr_P2/nums.py`'s four registered truths among them) has its unique minimum at
//!   the truth; the same on the 51-point binary grid. Every Brier value is xtask's integer arithmetic exactly.
//! - FX-SCORE-CRPS-01. N(0,1) quantiles at the K levels k/(K+1), scored by `QuantileForecast::score` with unit
//!   weights: twice the mean pinball at y = 0 is 0.2467282, 0.2359120 and 0.2339273 for K = 9, 99 and 999, falling
//!   to the analytic CRPS 0.2336950 (at y = 1 falling to 0.6024414); the unfactored mean is about half; and on xtask's
//!   own five-forecaster set the ranking at K = 99 equals the ranking at K = 999 and the analytic ranking.
//! - Registration. Quantile grids, intervals, WIS and probability forecasts that break a rule are refused 244; an
//!   interval or WIS cannot be registered without an α in (0, 1).
//! - Fuzz. 10⁴ seeded quantile grids, WIS forecasts with their intervals, and categorical forecasts against xtask's
//!   own arithmetic; WIS equals 2/(2K+1) times the pinball sum on its 2K+1 quantiles; a two-outcome categorical Brier
//!   is twice the binary one.
//!
//! - FX-SCORE-FLOOR-01: the floored rule reproduces 0.0399072 against 0.0299573 (paying a forecaster to lie) and
//!   refuses registration (244); under the genuine unclipped log score, truth (0.0560015) beats
//!   q = 0.999 (0.0700680) and q = 1 (+∞).
//! - FX-SCORE-PROPER-01 (log & clipped halves): on the 1,326-point step-0.02 grid of 3-outcome forecasts, the genuine
//!   log score's expected-score minimizer equals the truth for every grid truth; under the clipped rule (floor 0.05),
//!   truth (0.98, 0, 0.02) loses to (1, 0, 0).

use std::collections::BTreeMap;

use fconc_core::units::Rational;
use fconc_ledger::forecast_registry::{
    BinaryForecast, CategoricalForecast, CentralInterval, LogScoreRule, Quantile, QuantileForecast, WisForecast,
};

use super::cons_gate::fixed;
use super::units_gate::Rng;
use super::{CheckRun, violation};

const PROPER: (&str, &str, i32) = ("GATE-SCORE-01", "ScoreNotProper", 8);
const DIFFERS: (&str, &str, i32) = ("GATE-SCORE-01", "ScoreDiffersFromOracle", 8);
const REFUSED: (&str, &str, i32) = ("GATE-SCORE-01", "ValidForecastRefused", 8);
const ACCEPTED: (&str, &str, i32) = ("GATE-SCORE-01", "ImproperRegistrationAccepted", 8);
const CODE: (&str, &str, i32) = ("GATE-SCORE-01", "WrongRefusalCode", 8);
const KNOWN: (&str, &str, i32) = ("GATE-SCORE-01", "KnownAnswerMismatch", 8);
/// ImproperScore, the refusal for a forecast or grid that breaks a scoring rule; compared by number.
const IMPROPER: u16 = 244;

/// The fuzz's seeded draws of each kind.
pub const DRAWS: u32 = 10_000;
/// The fixed seed of the fuzz, so a rerun writes the same record.
pub const SEED: u64 = 0x5C0E_0001_5EED_0001;
/// The code whose behaviour this gate checks; the record lists these files among its inputs.
pub const SOURCES: [&str; 3] = [
    "crates/fconc-ledger/src/forecast_registry.rs",
    "crates/fconc-ledger/src/log_score.rs",
    "crates/fconc-core/src/units/rational.rs",
];

/// The grid step of FX-SCORE-PROPER-01 is 1/STEP.
const STEP: i128 = 50;

type Res<T> = fconc_core::units::Result<T>;

/// The scoring calls the gate makes: the module's own in the gate, sabotaged ones in a planted record.
pub struct Scores<'a> {
    /// `QuantileForecast::score`.
    pub quantile: &'a dyn Fn(&QuantileForecast, Rational) -> Res<Rational>,
    /// `WisForecast::score`.
    pub wis: &'a dyn Fn(&WisForecast, Rational) -> Res<Rational>,
    /// `CentralInterval::winkler`.
    pub winkler: &'a dyn Fn(&CentralInterval, Rational) -> Res<Rational>,
    /// `CategoricalForecast::brier`.
    pub categorical: &'a dyn Fn(&CategoricalForecast, usize) -> Res<Rational>,
    /// `BinaryForecast::brier`.
    pub binary: &'a dyn Fn(&BinaryForecast, bool) -> Res<Rational>,
}

fn x<T>(v: Res<T>) -> Result<T, String> {
    v.map_err(|e| format!("refused {}: {}", e.code.number(), e.detail))
}

fn r(n: i128, d: i128) -> Result<Rational, String> {
    x(Rational::new(n, d))
}

fn add(a: Rational, b: Rational) -> Result<Rational, String> {
    x(a.checked_add(b))
}

fn sub(a: Rational, b: Rational) -> Result<Rational, String> {
    x(a.checked_sub(b))
}

fn mul(a: Rational, b: Rational) -> Result<Rational, String> {
    x(a.checked_mul(b))
}

fn div(a: Rational, b: Rational) -> Result<Rational, String> {
    x(a.checked_div(b))
}

fn float(v: Rational) -> f64 {
    v.num() as f64 / v.den() as f64
}

/// `v` in units of `1/unit`, or `None` off that grid.
fn units(v: Rational, unit: i128) -> Option<i128> {
    (unit % v.den() == 0).then(|| v.num() * (unit / v.den()))
}

fn i(n: usize) -> i128 {
    i128::try_from(n).unwrap_or(i128::MAX)
}

// ---------------------------------------------------------------------------------------------------------------
// The normal distribution, in f64. Its only role is to make the quantile grids and the analytic CRPS the fixture
// compares against; the scores under test are exact.

/// erf by its Maclaurin series: about 14 digits for |t| ≤ 2.2, where every grid point and CRPS here lies.
fn erf(t: f64) -> f64 {
    if t.abs() > 4.0 {
        return t.signum();
    }
    let (mut term, mut sum, mut n) = (t, t, 0.0);
    loop {
        n += 1.0;
        term *= -t * t / n;
        let next = term / (2.0 * n + 1.0);
        sum += next;
        if next.abs() < 1e-18 {
            break;
        }
    }
    sum * 2.0 / std::f64::consts::PI.sqrt()
}

fn cdf(z: f64) -> f64 {
    0.5 * (1.0 + erf(z / std::f64::consts::SQRT_2))
}

fn pdf(z: f64) -> f64 {
    (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

/// Φ⁻¹ by bisection.
fn ppf(p: f64) -> f64 {
    let (mut lo, mut hi) = (-6.0, 6.0);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if cdf(mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The analytic CRPS of N(μ, σ²) at y: σ[z(2Φ(z) − 1) + 2φ(z) − 1/√π].
fn crps(y: f64, mu: f64, sigma: f64) -> f64 {
    let z = (y - mu) / sigma;
    sigma * (z * (2.0 * cdf(z) - 1.0) + 2.0 * pdf(z) - 1.0 / std::f64::consts::PI.sqrt())
}

/// N(μ, σ²)'s quantiles at k/(K+1), k = 1..K, to 10⁻¹² and with unit weights.
fn normal_grid(mu: f64, sigma: f64, k: usize) -> Result<QuantileForecast, String> {
    let mut quantiles = Vec::with_capacity(k);
    for j in 1..=k {
        let value = mu + sigma * ppf(j as f64 / (k + 1) as f64);
        let value = r((value * 1e12).round() as i128, 1_000_000_000_000)?;
        quantiles.push(Quantile { level: r(i(j), i(k + 1))?, value, weight: Rational::ONE });
    }
    x(QuantileForecast::new(quantiles))
}

// ---------------------------------------------------------------------------------------------------------------
// xtask's own arithmetic.

/// Pinball loss: level × e for e = y − q ≥ 0, else (level − 1) × e.
fn pinball(q: &Quantile, y: Rational) -> Result<Rational, String> {
    let e = sub(y, q.value)?;
    let coefficient = if e >= Rational::ZERO { q.level } else { sub(q.level, Rational::ONE)? };
    mul(mul(coefficient, e)?, q.weight)
}

fn pinball_sum(qs: &[Quantile], y: Rational) -> Result<Rational, String> {
    qs.iter().try_fold(Rational::ZERO, |s, q| add(s, pinball(q, y)?))
}

/// Interval score: width + (2/α) × the distance outside.
fn interval_score(alpha: Rational, lo: Rational, hi: Rational, y: Rational) -> Result<Rational, String> {
    let outside = if y < lo {
        sub(lo, y)?
    } else if y > hi {
        sub(y, hi)?
    } else {
        Rational::ZERO
    };
    add(sub(hi, lo)?, mul(div(Rational::integer(2), alpha)?, outside)?)
}

/// Σ (p_j − 1{j = y})².
fn brier_sum(p: &[Rational], y: usize) -> Result<Rational, String> {
    let mut s = Rational::ZERO;
    for (j, v) in p.iter().enumerate() {
        let e = sub(*v, if j == y { Rational::ONE } else { Rational::ZERO })?;
        s = add(s, mul(e, e)?)?;
    }
    Ok(s)
}

// ---------------------------------------------------------------------------------------------------------------
// Tally.

#[derive(Default)]
struct Tally {
    draws: [u64; 3],
    plants: BTreeMap<&'static str, [u64; 2]>,
    problems: Vec<((&'static str, &'static str, i32), String)>,
    counts: BTreeMap<&'static str, u64>,
}

impl Tally {
    fn problem(&mut self, kind: (&'static str, &'static str, i32), detail: String) {
        let n = self.counts.entry(kind.1).or_default();
        *n += 1;
        if *n <= 5 {
            self.problems.push((kind, detail));
        }
    }

    fn n(&self, kind: (&str, &str, i32)) -> u64 {
        self.counts.get(kind.1).copied().unwrap_or(0)
    }

    fn plant(&mut self, kind: &'static str, got: Res<()>) {
        let right = matches!(&got, Err(e) if e.code.number() == IMPROPER);
        let row = self.plants.entry(kind).or_default();
        row[0] += 1;
        row[1] += u64::from(right);
        match got {
            Ok(()) => self.problem(ACCEPTED, format!("{kind} was registered")),
            Err(e) if !right => {
                self.problem(CODE, format!("{kind} was refused {} ({}), not 244", e.code.number(), e.detail));
            }
            Err(_) => {}
        }
    }

    /// Compares a module score with xtask's.
    fn same(&mut self, what: &str, got: Res<Rational>, want: Rational) {
        match got {
            Err(e) => self.problem(REFUSED, format!("{what}: refused {}: {}", e.code.number(), e.detail)),
            Ok(v) if v != want => self.problem(DIFFERS, format!("{what}: the module {v:?}; xtask {want:?}")),
            Ok(_) => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// FX-SCORE-PROPER-01, Brier half.

/// Every point of the step-1/STEP simplex in `n` = 2 or 3 outcomes, in units of 1/STEP.
fn simplex(n: usize) -> Vec<Vec<i128>> {
    let mut out = Vec::new();
    for a in 0..=STEP {
        if n == 2 {
            out.push(vec![a, STEP - a]);
            continue;
        }
        for b in 0..=STEP - a {
            out.push(vec![a, b, STEP - a - b]);
        }
    }
    out
}

/// The module's Brier score of each grid forecast at each outcome, in units of 1/STEP², checked against xtask's.
fn table(grid: &[Vec<i128>], s: &Scores<'_>, t: &mut Tally) -> Result<Vec<Vec<i128>>, String> {
    let mut out = Vec::with_capacity(grid.len());
    for q in grid {
        let probs: Vec<Rational> = q.iter().map(|v| r(*v, STEP)).collect::<Result<_, _>>()?;
        let mut row = Vec::with_capacity(q.len());
        for y in 0..q.len() {
            let want: i128 = q.iter().enumerate().map(|(j, v)| (v - if j == y { STEP } else { 0 }).pow(2)).sum();
            let got = if q.len() == 2 {
                // The binary forecast of the second outcome: (p − 1{y=1})², which is half the categorical sum.
                let binary = x(BinaryForecast::new(probs[1]))?;
                (s.binary)(&binary, y == 1).and_then(|v| v.checked_mul(Rational::integer(2)))
            } else {
                (s.categorical)(&x(CategoricalForecast::new(probs.clone()))?, y)
            };
            let got = match got {
                Ok(v) => v,
                Err(e) => {
                    t.problem(REFUSED, format!("Brier of {q:?}/{STEP} at outcome {y}: refused {}", e.code.number()));
                    return Ok(Vec::new());
                }
            };
            if units(got, STEP * STEP) != Some(want) {
                t.problem(
                    DIFFERS,
                    format!("Brier of {q:?}/{STEP} at outcome {y}: the module {got:?}; xtask {want}/2500"),
                );
            }
            row.push(units(got, STEP * STEP).unwrap_or(want));
        }
        out.push(row);
    }
    Ok(out)
}

/// For each truth on the grid, the expected score's minimizers; the truth must be the only one.
fn proper(n: usize, s: &Scores<'_>, t: &mut Tally) -> Result<String, String> {
    let grid = simplex(n);
    let scores = table(&grid, s, t)?;
    if scores.is_empty() {
        return Ok(format!("{n}-outcome grid not scored"));
    }
    let mut failed = 0;
    for (k, p) in grid.iter().enumerate() {
        let expected: Vec<i128> =
            scores.iter().map(|row| row.iter().zip(p).map(|(score, weight)| score * weight).sum()).collect();
        let best = expected.iter().copied().min().unwrap_or(0);
        let at: Vec<usize> = (0..grid.len()).filter(|j| expected[*j] == best).collect();
        if at != [k] {
            failed += 1;
            let shown: Vec<&Vec<i128>> = at.iter().take(3).map(|j| &grid[*j]).collect();
            t.problem(PROPER, format!("truth {p:?}/{STEP}: the expected Brier score is least at {shown:?}/{STEP}"));
        }
    }
    Ok(format!(
        "{} truths on the {}-point {n}-outcome grid, minimum elsewhere or tied {failed}",
        grid.len(),
        grid.len()
    ))
}

// ---------------------------------------------------------------------------------------------------------------
// FX-SCORE-CRPS-01.

/// Twice the mean pinball (the module's sum over K levels, ×2/K).
fn twice_mean(s: &Scores<'_>, f: &QuantileForecast, y: Rational) -> Result<Rational, String> {
    let k = i(f.quantiles().len());
    mul(x((s.quantile)(f, y))?, r(2, k)?)
}

fn crps_known(s: &Scores<'_>, lines: &mut Vec<String>) -> Result<(), String> {
    let mut runs = Vec::new();
    for y in [0_i128, 1] {
        let mut row = Vec::new();
        for k in [9, 99, 999] {
            row.push(twice_mean(s, &normal_grid(0.0, 1.0, k)?, Rational::integer(y))?);
        }
        runs.push(row);
    }
    let analytic = [crps(0.0, 0.0, 1.0), crps(1.0, 0.0, 1.0)];
    let shown: Vec<Vec<String>> = runs.iter().map(|row| row.iter().map(|v| fixed(*v, 7)).collect()).collect();
    let exact = [format!("{:.7}", analytic[0]), format!("{:.7}", analytic[1])];
    if shown[0] != ["0.2467282", "0.2359120", "0.2339273"] || exact != ["0.2336950", "0.6024414"] {
        return Err(format!(
            "FX-SCORE-CRPS-01: 2 × mean pinball at y = 0 for K = 9, 99, 999 is {:?}, want 0.2467282, 0.2359120, \
             0.2339273; analytic CRPS {exact:?}, want 0.2336950, 0.6024414",
            shown[0]
        ));
    }
    for (y, row) in runs.iter().enumerate() {
        let f: Vec<f64> = row.iter().map(|v| float(*v)).collect();
        if !(f[0] > f[1] && f[1] > f[2] && f[2] > analytic[y]) {
            return Err(format!(
                "FX-SCORE-CRPS-01: at y = {y} the K = 9, 99, 999 values {f:?} do not fall to {}",
                analytic[y]
            ));
        }
    }
    let half = float(runs[0][2]) / 2.0 / analytic[0];
    if !(0.49..=0.51).contains(&half) {
        return Err(format!("FX-SCORE-CRPS-01: the unfactored mean is {half:.4} of the CRPS, not about half"));
    }
    lines.push(format!(
        "FX-SCORE-CRPS-01: N(0,1) at levels k/(K+1), unit weights: 2 × mean pinball at y = 0 is {}, {}, {} for K = 9, \
         99, 999, falling to the analytic CRPS {}; at y = 1 {}, {}, {} falling to {}; the unfactored mean at \
         K = 999 is {half:.4} of the CRPS",
        shown[0][0], shown[0][1], shown[0][2], exact[0], shown[1][0], shown[1][1], shown[1][2], exact[1]
    ));

    // xtask's own forecaster set: the ranking at K = 99 must equal K = 999's and the analytic one.
    let set = [(0.0, 1.0), (0.5, 1.0), (0.0, 2.0), (0.0, 0.5), (1.0, 1.5)];
    let mut orders = Vec::new();
    for y in [0_i128, 1] {
        let mut by = Vec::new();
        for k in [99, 999] {
            let mut v = Vec::new();
            for (j, (mu, sigma)) in set.iter().enumerate() {
                v.push((twice_mean(s, &normal_grid(*mu, *sigma, k)?, Rational::integer(y))?, j));
            }
            v.sort();
            by.push(v.iter().map(|(_, j)| *j).collect::<Vec<_>>());
        }
        let mut a: Vec<(f64, usize)> =
            set.iter().enumerate().map(|(j, (mu, s))| (crps(y as f64, *mu, *s), j)).collect();
        a.sort_by(|p, q| p.0.total_cmp(&q.0));
        by.push(a.iter().map(|(_, j)| *j).collect());
        if by[0] != by[1] || by[1] != by[2] {
            return Err(format!(
                "FX-SCORE-CRPS-01: at y = {y} the rankings at K = 99, K = 999 and analytic are {by:?}"
            ));
        }
        orders.push(by[0].iter().map(|j| format!("N({}, {})", set[*j].0, set[*j].1)).collect::<Vec<_>>().join(" < "));
    }
    lines.push(format!(
        "FX-SCORE-CRPS-01 ranking, on xtask's five forecasters: y = 0: {}; y = 1: {}; the same at K = 99, K = 999 and \
         analytic",
        orders[0], orders[1]
    ));
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// Registration.

fn registration(s: &Scores<'_>, t: &mut Tally) -> Result<(), String> {
    let q = |level: (i128, i128), value: i128, weight: i128| -> Result<Quantile, String> {
        Ok(Quantile { level: r(level.0, level.1)?, value: Rational::integer(value), weight: Rational::integer(weight) })
    };
    let grids: [(&'static str, Vec<Quantile>); 7] = [
        ("an empty quantile grid", vec![]),
        ("a quantile at level 0", vec![q((0, 1), 0, 1)?]),
        ("a quantile at level 1", vec![q((1, 1), 0, 1)?]),
        ("quantile levels not increasing", vec![q((1, 2), 0, 1)?, q((1, 2), 1, 1)?]),
        ("crossed quantiles", vec![q((1, 4), 2, 1)?, q((3, 4), 1, 1)?]),
        ("a negative quantile weight", vec![q((1, 2), 0, -1)?]),
        ("a grid with no positive weight", vec![q((1, 2), 0, 0)?]),
    ];
    for (kind, g) in grids {
        t.plant(kind, QuantileForecast::new(g).map(|_| ()));
    }
    let ci = |alpha: (i128, i128), lo: i128, hi: i128| {
        Rational::new(alpha.0, alpha.1)
            .and_then(|a| CentralInterval::new(a, Rational::integer(lo), Rational::integer(hi)))
    };
    t.plant("an interval with α 0 (no α)", ci((0, 1), 0, 1).map(|_| ()));
    t.plant("an interval with α 1", ci((1, 1), 0, 1).map(|_| ()));
    t.plant("an interval upside down", ci((1, 10), 1, 0).map(|_| ()));
    let wis = |m: i128, all: Vec<((i128, i128), i128, i128)>| {
        let intervals = all.into_iter().map(|(a, lo, hi)| ci(a, lo, hi)).collect::<Res<Vec<_>>>()?;
        WisForecast::new(Rational::integer(m), intervals).map(|_| ())
    };
    t.plant("a WIS with no interval (no α)", wis(0, vec![]));
    t.plant("a WIS median outside its interval", wis(5, vec![((1, 10), 0, 1)]));
    t.plant("WIS α not increasing", wis(0, vec![((1, 5), -1, 1), ((1, 10), -2, 2)]));
    t.plant("WIS intervals not nested", wis(0, vec![((1, 10), -1, 1), ((1, 5), -2, 2)]));
    t.plant("a binary probability above 1", Rational::new(101, 100).and_then(BinaryForecast::new).map(|_| ()));
    t.plant("a binary probability below 0", Rational::new(-1, 100).and_then(BinaryForecast::new).map(|_| ()));
    let cat = |p: &[(i128, i128)]| {
        p.iter().map(|(n, d)| Rational::new(*n, *d)).collect::<Res<Vec<_>>>().and_then(CategoricalForecast::new)
    };
    t.plant("a one-outcome categorical", cat(&[(1, 1)]).map(|_| ()));
    t.plant("categorical probabilities not summing to 1", cat(&[(1, 2), (1, 3)]).map(|_| ()));
    t.plant("a negative categorical probability", cat(&[(3, 2), (-1, 2)]).map(|_| ()));
    let two = x(cat(&[(1, 2), (1, 2)]))?;
    t.plant("an outcome outside the declared categories", (s.categorical)(&two, 2).map(|_| ()));
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// The fuzz.

/// `n` distinct values from `lo..=hi`, ascending.
fn distinct(rng: &mut Rng, n: usize, lo: i128, hi: i128) -> Vec<i128> {
    let mut v: Vec<i128> = Vec::with_capacity(n);
    while v.len() < n {
        let c = rng.range(lo, hi);
        if !v.contains(&c) {
            v.push(c);
        }
    }
    v.sort_unstable();
    v
}

fn sorted(rng: &mut Rng, n: usize, lo: i128, hi: i128) -> Vec<i128> {
    let mut v: Vec<i128> = (0..n).map(|_| rng.range(lo, hi)).collect();
    v.sort_unstable();
    v
}

fn fuzz_quantiles(rng: &mut Rng, s: &Scores<'_>, t: &mut Tally, d: u32) -> Result<(), String> {
    let k = usize::try_from(rng.range(1, 12)).unwrap_or(1);
    let levels = distinct(rng, k, 1, 99);
    let values = sorted(rng, k, -5_000, 5_000);
    let mut weights: Vec<i128> = (0..k).map(|_| rng.range(0, 4)).collect();
    if weights.iter().all(|w| *w == 0) {
        weights[0] = 1;
    }
    let qs: Vec<Quantile> = (0..k)
        .map(|j| Ok(Quantile { level: r(levels[j], 100)?, value: r(values[j], 100)?, weight: r(weights[j], 2)? }))
        .collect::<Result<_, String>>()?;
    let y = r(rng.range(-6_000, 6_000), 100)?;
    t.draws[0] += 1;
    let f = match QuantileForecast::new(qs.clone()) {
        Ok(f) => f,
        Err(e) => {
            t.problem(REFUSED, format!("quantile draw {d}: a valid grid refused {}", e.code.number()));
            return Ok(());
        }
    };
    t.same(&format!("quantile draw {d}, y {y:?}"), (s.quantile)(&f, y), pinball_sum(&qs, y)?);
    Ok(())
}

fn fuzz_wis(rng: &mut Rng, s: &Scores<'_>, t: &mut Tally, d: u32) -> Result<(), String> {
    let k = usize::try_from(rng.range(1, 5)).unwrap_or(1);
    let alphas = distinct(rng, k, 1, 99);
    let m = rng.range(-2_000, 2_000);
    // The smallest α has the widest interval: lower offsets and upper offsets both fall as α rises.
    let (mut down, mut up) = (sorted(rng, k, 0, 3_000), sorted(rng, k, 0, 3_000));
    down.reverse();
    up.reverse();
    let y = r(rng.range(-6_000, 6_000), 100)?;
    let median = r(m, 100)?;
    t.draws[1] += 1;
    let mut intervals = Vec::with_capacity(k);
    let mut want = if y > median { sub(y, median)? } else { sub(median, y)? };
    for j in 0..k {
        let (alpha, lo, hi) = (r(alphas[j], 100)?, r(m - down[j], 100)?, r(m + up[j], 100)?);
        let interval = match CentralInterval::new(alpha, lo, hi) {
            Ok(c) => c,
            Err(e) => {
                t.problem(REFUSED, format!("WIS draw {d}: a valid interval refused {}", e.code.number()));
                return Ok(());
            }
        };
        let is = interval_score(alpha, lo, hi, y)?;
        t.same(&format!("Winkler, WIS draw {d} interval {j}, y {y:?}"), (s.winkler)(&interval, y), is);
        want = add(want, mul(alpha, is)?)?;
        intervals.push(interval);
    }
    let want = div(want, Rational::integer(2 * i(k) + 1))?;
    let f = match WisForecast::new(median, intervals.clone()) {
        Ok(f) => f,
        Err(e) => {
            t.problem(REFUSED, format!("WIS draw {d}: a valid WIS refused {}", e.code.number()));
            return Ok(());
        }
    };
    let got = (s.wis)(&f, y);
    let value = got.as_ref().ok().copied();
    t.same(&format!("WIS draw {d}, y {y:?}"), got, want);
    // WIS is 2/(2K+1) times the pinball sum on its 2K+1 quantiles (α/2, ½, 1 − α/2).
    let mut qs = Vec::with_capacity(2 * k + 1);
    for c in &intervals {
        qs.push(Quantile { level: div(c.alpha(), Rational::integer(2))?, value: c.lower(), weight: Rational::ONE });
    }
    qs.push(Quantile { level: r(1, 2)?, value: median, weight: Rational::ONE });
    for c in intervals.iter().rev() {
        let level = sub(Rational::ONE, div(c.alpha(), Rational::integer(2))?)?;
        qs.push(Quantile { level, value: c.upper(), weight: Rational::ONE });
    }
    let grid = x(QuantileForecast::new(qs))?;
    let via = match (s.quantile)(&grid, y) {
        Ok(v) => mul(v, r(2, 2 * i(k) + 1)?)?,
        Err(e) => {
            t.problem(REFUSED, format!("WIS draw {d}: its quantile grid scored refused {}", e.code.number()));
            return Ok(());
        }
    };
    if let Some(w) = value
        && w != via
    {
        t.problem(DIFFERS, format!("WIS draw {d}, y {y:?}: WIS {w:?}, but 2/(2K+1) × its pinball sum is {via:?}"));
    }
    Ok(())
}

fn fuzz_brier(rng: &mut Rng, s: &Scores<'_>, t: &mut Tally, d: u32) -> Result<(), String> {
    let n = usize::try_from(rng.range(2, 5)).unwrap_or(2);
    // A random composition of 20 into n parts.
    let mut cuts = sorted(rng, n - 1, 0, 20);
    cuts.insert(0, 0);
    cuts.push(20);
    let p: Vec<Rational> = cuts.windows(2).map(|w| r(w[1] - w[0], 20)).collect::<Result<_, _>>()?;
    let y = usize::try_from(rng.range(0, i(n) - 1)).unwrap_or(0);
    t.draws[2] += 1;
    let f = match CategoricalForecast::new(p.clone()) {
        Ok(f) => f,
        Err(e) => {
            t.problem(REFUSED, format!("Brier draw {d}: a valid forecast {p:?} refused {}", e.code.number()));
            return Ok(());
        }
    };
    let want = brier_sum(&p, y)?;
    t.same(&format!("Brier draw {d}, {p:?} at {y}"), (s.categorical)(&f, y), want);
    if n == 2 {
        let binary = x(BinaryForecast::new(p[1]))?;
        let twice = (s.binary)(&binary, y == 1).and_then(|v| v.checked_mul(Rational::integer(2)));
        t.same(&format!("Brier draw {d}: twice the binary score of {:?} at {}", p[1], y == 1), twice, want);
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// The gate.

/// Runs the M0 leg against `fconc_ledger::forecast_registry`.
#[must_use]
pub fn check_score(seed: u64, draws: u32) -> CheckRun {
    let scores = Scores {
        quantile: &QuantileForecast::score,
        wis: &WisForecast::score,
        winkler: &CentralInterval::winkler,
        categorical: &CategoricalForecast::brier,
        binary: &BinaryForecast::brier,
    };
    check_score_with(seed, draws, &scores)
}

/// [`check_score`] with the scoring calls made through `s`.
#[must_use]
pub fn check_score_with(seed: u64, draws: u32, s: &Scores<'_>) -> CheckRun {
    let mut run = CheckRun::default();
    let mut t = Tally::default();
    run.steps
        .push(("proper".to_owned(), "the Brier score's expected-score minimizers on the step-0.02 grids".to_owned()));
    for n in [3, 2] {
        match proper(n, s, &mut t) {
            Ok(line) => run.arith.push((format!("proper {n}"), line)),
            Err(e) => run.violations.push(violation(KNOWN, format!("FX-SCORE-PROPER-01: {e}"))),
        }
    }
    let mut lines = Vec::new();
    if let Err(e) = crps_known(s, &mut lines) {
        run.violations.push(violation(KNOWN, e));
    }
    run.steps
        .push(("fuzz".to_owned(), format!("{draws} seeded quantile grids, WIS forecasts and categorical forecasts")));
    let mut rng = Rng(seed);
    let mut failed = registration(s, &mut t).err();
    for d in 0..draws {
        if failed.is_some() {
            break;
        }
        failed = fuzz_quantiles(&mut rng, s, &mut t, d)
            .and_then(|()| fuzz_wis(&mut rng, s, &mut t, d))
            .and_then(|()| fuzz_brier(&mut rng, s, &mut t, d))
            .err();
    }
    if let Some(e) = failed {
        run.violations.push(violation(KNOWN, format!("the fuzz could not run: {e}")));
    }
    run.arith.push((
        "proper".to_owned(),
        format!(
            "FX-SCORE-PROPER-01, Brier half: every truth on the 1326-point 3-outcome and 51-point binary step-0.02 \
             grids (nums.py's four registered truths among them) is the unique minimizer of its expected Brier score; \
             truths failing {}, Brier values differing from xtask's integers {}; pass rule: 0",
            t.n(PROPER),
            t.n(DIFFERS)
        ),
    ));
    run.arith.push((
        "fuzz".to_owned(),
        format!(
            "{} quantile grids, {} WIS forecasts (each interval's Winkler score too) and {} categorical forecasts, \
             seed {seed:#018x}: scores differing from xtask's arithmetic, from WIS = 2/(2K+1) × its pinball sum, or \
             from twice the binary Brier score {}; valid forecasts refused {}; pass rule: all 0",
            t.draws[0],
            t.draws[1],
            t.draws[2],
            t.n(DIFFERS),
            t.n(REFUSED)
        ),
    ));
    let planted: u64 = t.plants.values().map(|r| r[0]).sum();
    run.arith.push((
        "planted".to_owned(),
        format!(
            "{planted} improper registrations of {} kinds: registered {}, refused with another code {}; pass rule: \
             all 0",
            t.plants.len(),
            t.n(ACCEPTED),
            t.n(CODE)
        ),
    ));
    for (kind, row) in &t.plants {
        run.arith.push((format!("planted {kind}"), format!("{kind}: refused 244 {} of {}", row[1], row[0])));
    }
    for (name, n) in &t.counts {
        if *n > 5 {
            run.arith.push((format!("problems {name}"), format!("{n} in all (first 5 listed)")));
        }
    }
    for (kind, detail) in t.problems {
        run.violations.push(violation(kind, detail));
    }
    run.steps.push(("known answers".to_owned(), format!("{} fixture lines", lines.len())));
    for (j, line) in lines.into_iter().enumerate() {
        run.arith.push((format!("known {}", j + 1), line));
    }
    check_log_score_fixtures(&mut run);
    run
}

fn check_log_score_fixtures(run: &mut CheckRun) {
    // FX-SCORE-FLOOR-01: floor registration refuses 244; floored diagnostic pays to lie; genuine log score is proper.
    let floor_r = Rational::new(5, 100).expect("5/100");
    match LogScoreRule::register(Some(floor_r)) {
        Ok(_) => run.violations.push(violation(ACCEPTED, "FX-SCORE-FLOOR-01: floored log score registered".to_owned())),
        Err(e) if e.code.number() != IMPROPER => {
            run.violations.push(violation(CODE, format!("FX-SCORE-FLOOR-01: expected 244, got {}", e.code.number())));
        }
        Err(_) => {}
    }
    if let Err(e) = LogScoreRule::register(None) {
        run.violations.push(violation(REFUSED, format!("genuine log score refused: {}", e.detail)));
    }
    let truth = Rational::new(99, 100).expect("99/100");
    let honest = BinaryForecast::new(truth).expect("truth").expected_log_score(truth).expect("honest");
    let overconf = BinaryForecast::new(Rational::new(999, 1000).expect("999/1000"))
        .expect("overconf")
        .expected_log_score(truth)
        .expect("overconf");
    let certain = BinaryForecast::new(Rational::ONE).expect("certain").expected_log_score(truth).expect("certain");
    // Floored diagnostic rule: -p*ln(max(q, 0.05)) - (1-p)*ln(max(1-q, 0.05)).
    let floored = |q: f64| -0.99 * q.max(0.05).ln() - 0.01 * (1.0 - q).max(0.05).ln();
    let f_truth = floored(0.99);
    let f_lie = floored(1.0);
    if !((f_truth - 0.039_907_2).abs() < 1e-6
        && (f_lie - 0.029_957_3).abs() < 1e-6
        && f_lie < f_truth
        && (honest - 0.056_001_5).abs() < 1e-6
        && (overconf - 0.070_068_0).abs() < 1e-6
        && certain.is_infinite()
        && certain.is_sign_positive()
        && honest < overconf)
    {
        run.violations.push(violation(
            KNOWN,
            format!("FX-SCORE-FLOOR-01 mismatch: floored=({f_truth:.7}, {f_lie:.7}), genuine=({honest:.7}, {overconf:.7}, {certain})"),
        ));
    }
    run.arith.push((
        "FX-SCORE-FLOOR-01".to_owned(),
        format!(
            "floored rule (0.05) gives truth {f_truth:.7} vs lie q=1 {f_lie:.7} and refuses 244 at registration; \
             genuine unclipped log score gives truth {honest:.7}, q=0.999 {overconf:.7}, q=1 +inf"
        ),
    ));

    // FX-SCORE-PROPER-01 (log & clipped halves) on the 1,326-point 3-outcome step-0.02 grid.
    let pts = simplex(3);
    let forecasts: Vec<CategoricalForecast> = pts
        .iter()
        .map(|row| {
            let ps = row.iter().map(|&k| Rational::new(k, STEP).expect("grid")).collect();
            CategoricalForecast::new(ps).expect("grid point")
        })
        .collect();
    let mut bad_truths = 0usize;
    for (ti, t_fcst) in forecasts.iter().enumerate() {
        let t_score = t_fcst.expected_log_score(t_fcst).expect("self score");
        let strictly_unique = forecasts.iter().enumerate().all(|(fi, f_fcst)| {
            if fi == ti {
                true
            } else {
                let s = f_fcst.expected_log_score(t_fcst).expect("cross score");
                s > t_score + 1e-12
            }
        });
        if !strictly_unique {
            bad_truths += 1;
        }
    }
    if bad_truths > 0 {
        run.violations.push(violation(
            PROPER,
            format!("FX-SCORE-PROPER-01 log half: {bad_truths} of {} truths failed unique minimization", forecasts.len()),
        ));
    }
    // Clipped control on (0.98, 0, 0.02) vs (1, 0, 0) with floor 0.05.
    let clip_truth = -0.98 * 0.98_f64.max(0.05).ln() - 0.02 * 0.02_f64.max(0.05).ln();
    let clip_vertex = -0.98 * 1.0_f64.max(0.05).ln() - 0.02 * 0.0_f64.max(0.05).ln();
    if clip_vertex.partial_cmp(&clip_truth) != Some(std::cmp::Ordering::Less) {
        run.violations.push(violation(
            KNOWN,
            format!("FX-SCORE-PROPER-01 clipped control failed: vertex {clip_vertex:.7} not < truth {clip_truth:.7}"),
        ));
    }
    run.arith.push((
        "proper log".to_owned(),
        format!(
            "FX-SCORE-PROPER-01 log & clipped halves: {} truths on the 1326-point 3-outcome grid, unique minimum \
             failures {bad_truths}; clipped (0.05) truth (0.98,0,0.02) {clip_truth:.7} loses to (1,0,0) {clip_vertex:.7}",
            forecasts.len()
        ),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_normal_helpers_match_reference_values() {
        assert!((cdf(1.0) - 0.841_344_746_068_543).abs() < 1e-13);
        assert!((ppf(0.975) - 1.959_963_984_540_054).abs() < 1e-12);
        assert!((crps(0.0, 0.0, 1.0) - 0.233_694_977_255_109).abs() < 1e-12);
        assert_eq!(simplex(3).len(), 1326);
        assert_eq!(simplex(2).len(), 51);
    }
}
