//! GATE-FCST-SIZE-01 (plan §10.7; GPR EM-12; IR-19; IR-28 D7): `check-fcst-size`, the M0 leg on simulated lanes.
//!
//! FX-INF-NULL-01 re-runs [`SCRIPT`] from seed [`SEED`] at both registered alphas (1/120 and 1/40) under
//! `python3 -I -S`. The script simulates 10⁴ null replications per regime in six regimes (common factor,
//! ARMA(1,1), clustered seasonal, 20% missing, t₃ tails, a revision shock) and prints a JSON receipt.
//!
//! The gate does not take the receipt's arithmetic on trust. It recomputes K_i, the smallest rejection count whose
//! exact Binomial(10⁴, alpha_i) distribution function reaches 0.99^(1/6), from the binomial recurrence in f64. It
//! also checks the plan's derivation: 111 and 297 at P = 0.9909 and 0.9910; the normal-approximation bands 110 and
//! 295 at P = 0.987; the old ±2 SD bands 101 and 281 at P = 0.856–0.868. Every regime's fresh null rejection count
//! must be at most K_i. The receipt must name the checked-out script's digest and agree with the recomputation:
//! the band, the calibration flag, power = rejections / 10⁴, the shortfall label (power below 0.80) and
//! FX-INF-SMALLT-01's 8 time units (not 152 panel cells). Power below 0.80 is reported, not failed (FX-INF-ALT-01).
//!
//! Not built: the M1 leg (each lane's registered test under GATE-DATA-RHO-01's covariance scenarios) and sealing
//! a receipt with a lane's Day-1 registration (GATE-FCST-01). The alternative is the script's 0.3 SD shift, not a
//! registered alternative. The gate record says so.

use super::lifts::hex;
use super::sha256::sha256;
use super::{CheckRun, violation};
use fconc_core::gaterec::json::Json;

const FAILED: (&str, &str, i32) = ("GATE-FCST-SIZE-01", "ScriptFailed", 8);
const OVERSIZED: (&str, &str, i32) = ("GATE-FCST-SIZE-01", "OversizedUnderNull", 8);
const DISAGREES: (&str, &str, i32) = ("GATE-FCST-SIZE-01", "ReceiptDisagrees", 8);
const DERIVATION: (&str, &str, i32) = ("GATE-FCST-SIZE-01", "PlanDerivationChanged", 8);

/// The script, relative to the checkout.
pub const SCRIPT: &str = "tools/week1/forecast_size.py";
/// The seed the receipts are re-run from.
pub const SEED: u32 = 1;
/// Null replications per regime (plan: 10⁴).
pub const REPS: u64 = 10_000;
/// The registered alphas, as denominators.
pub const ALPHAS: [u64; 2] = [120, 40];
/// The six regimes, by the receipt's names.
pub const REGIMES: [&str; 6] =
    ["common_factor", "arma_1_1", "clustered_seasonal", "missing_20pct", "student_t3", "revision_shock"];
/// The plan's derivation (§10.7): `(1/alpha, K, P at K to 4 places, normal-approximation band, old ±2 SD band)`.
const PLAN: [(u64, u64, &str, u64, u64); 2] = [(120, 111, "0.9909", 110, 101), (40, 297, "0.9910", 295, 281)];

/// The probability that an exactly sized test passes all six regimes when each may reject `k` times out of `n`:
/// `BinomCDF(k; n, 1/denom)^6`, summed by the binomial recurrence in f64.
#[must_use]
pub fn pass_probability(n: u64, denom: u64, k: u64) -> f64 {
    let p = 1.0 / denom as f64;
    let mut mass = (n as f64 * (-p).ln_1p()).exp();
    let mut cdf = mass;
    for i in 0..k.min(n) {
        mass *= (n - i) as f64 / (i + 1) as f64 * p / (1.0 - p);
        cdf += mass;
    }
    cdf.powi(REGIMES.len() as i32)
}

/// K_i: the smallest `k` with [`pass_probability`] at least 0.99.
#[must_use]
pub fn band(n: u64, denom: u64) -> u64 {
    (0..=n).find(|&k| pass_probability(n, denom, k) >= 0.99).unwrap_or(n)
}

/// The receipt with every non-integer number quoted as a string, so the integer-only JSON reader accepts it.
#[must_use]
pub fn quote_floats(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len() + 64);
    let (mut i, mut start, mut in_str) = (0, 0, false);
    while i < b.len() {
        match b[i] {
            b'\\' if in_str => i += 2,
            b'"' => {
                in_str = !in_str;
                i += 1;
            }
            b'-' | b'0'..=b'9' if !in_str => {
                let len = b[i..].iter().take_while(|c| matches!(c, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')).count();
                let tok = &text[i..i + len];
                if tok.contains(['.', 'e', 'E']) {
                    out.push_str(&text[start..i]);
                    out.push('"');
                    out.push_str(tok);
                    out.push('"');
                    start = i + len;
                }
                i += len;
            }
            _ => i += 1,
        }
    }
    out.push_str(&text[start..]);
    out
}

fn int(j: &Json, k: &str) -> Option<u64> {
    match j.get(k) {
        Some(Json::Int(v)) => u64::try_from(*v).ok(),
        _ => None,
    }
}

fn flag(j: &Json, k: &str) -> Option<bool> {
    match j.get(k) {
        Some(Json::Bool(v)) => Some(*v),
        _ => None,
    }
}

fn text<'a>(j: &'a Json, k: &str) -> Option<&'a str> {
    match j.get(k) {
        Some(Json::Str(s)) => Some(s),
        _ => None,
    }
}

fn float(j: &Json, k: &str) -> Option<f64> {
    match j.get(k) {
        Some(Json::Str(s)) => s.parse().ok(),
        Some(Json::Int(v)) => Some(*v as f64),
        _ => None,
    }
}

/// One run of [`SCRIPT`]: its exit code and stdout, or why it did not finish with 0 or 4.
pub type ScriptRun = Result<(i32, String), String>;

/// Runs [`SCRIPT`] from the checkout at alpha 1/`denom` under `python3 -I -S`.
pub fn run_script(root: &std::path::Path, denom: u64) -> ScriptRun {
    let path = root.join(SCRIPT);
    if !path.is_file() {
        return Err(format!("{SCRIPT} is missing"));
    }
    let out = std::process::Command::new("python3")
        .args(["-I", "-S"])
        .arg(&path)
        .args(["--seed", &SEED.to_string(), "--alpha", &format!("1/{denom}")])
        .current_dir(root)
        .output()
        .map_err(|e| format!("python3 could not start: {e}"))?;
    match out.status.code() {
        Some(c @ (0 | 4)) => Ok((c, String::from_utf8_lossy(&out.stdout).into_owned())),
        code => {
            let err = String::from_utf8_lossy(&out.stderr);
            Err(format!("exited {code:?}: {}", err.lines().last().unwrap_or("")))
        }
    }
}

/// GATE-FCST-SIZE-01's M0 leg over `runs`, one `(1/alpha, run)` per alpha. `script` is the checked-out script's
/// bytes; every receipt must name its digest. `python` names the interpreter in the record.
#[must_use]
pub fn check_fcst_size(script: &[u8], python: &str, runs: &[(u64, ScriptRun)]) -> CheckRun {
    let mut run = CheckRun::default();
    let digest = hex(&sha256(script));
    let mut derived = Vec::new();
    for (denom, k, p4, normal_k, old_k) in PLAN {
        let got = band(REPS, denom);
        let p = pass_probability(REPS, denom, got);
        let pn = pass_probability(REPS, denom, normal_k);
        let po = pass_probability(REPS, denom, old_k);
        if got != k || format!("{p:.4}") != p4 {
            run.violations.push(violation(
                DERIVATION,
                format!("alpha 1/{denom}: the exact binomial gives K = {got} (P = {p:.4}); the plan states {k} ({p4})"),
            ));
        }
        if format!("{pn:.3}") != "0.987" {
            run.violations.push(violation(
                DERIVATION,
                format!("alpha 1/{denom}: the normal-approximation band {normal_k} gives P = {pn:.4}; the plan states 0.987"),
            ));
        }
        if !(0.8555..0.8685).contains(&po) {
            run.violations.push(violation(
                DERIVATION,
                format!("alpha 1/{denom}: the old ±2 SD band {old_k} gives P = {po:.4}; the plan states 0.856–0.868"),
            ));
        }
        derived.push(format!("1/{denom}: K = {got} (P = {p:.4}; band {normal_k}: P = {pn:.4}; band {old_k}: P = {po:.4})"));
    }
    run.step("derivation", derived.join("; "));

    let (mut pairs, mut below) = (0, 0);
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut fresh_lines, mut calib_lines) = (Vec::new(), Vec::new());
    for (denom, outcome) in runs {
        let label = format!("alpha 1/{denom}");
        let k = band(REPS, *denom);
        let (code, stdout) = match outcome {
            Err(e) => {
                run.violations.push(violation(FAILED, format!("{label}: {e}")));
                continue;
            }
            Ok(x) => x,
        };
        let r = match Json::parse(quote_floats(stdout.trim()).as_str()) {
            Ok(j) => j,
            Err(e) => {
                run.violations.push(violation(FAILED, format!("{label}: the receipt is not JSON: {e}")));
                continue;
            }
        };
        let mut bad: Vec<String> = Vec::new();
        let header = (text(&r, "fixture"), text(&r, "origin"), text(&r, "mode"), text(&r, "seed"), text(&r, "alpha"));
        let want = (Some("FX-INF-NULL-01"), Some("Synthetic"), Some("Sim"), Some(SEED.to_string()), Some(format!("1/{denom}")));
        if header != (want.0, want.1, want.2, want.3.as_deref(), want.4.as_deref()) {
            bad.push(format!("the receipt is not an FX-INF-NULL-01 Synthetic Sim receipt for seed {SEED} at 1/{denom}"));
        }
        if text(&r, "script_sha256") != Some(digest.as_str()) {
            bad.push(format!("the receipt names script digest {:?}; the checkout's {SCRIPT} is {digest}", text(&r, "script_sha256")));
        }
        if int(&r, "replications_per_phase_per_regime") != Some(REPS) {
            bad.push(format!("{:?} replications per regime, not {REPS}", int(&r, "replications_per_phase_per_regime")));
        }
        if int(&r, "exact_binomial_max") != Some(k) {
            bad.push(format!("band {:?}; the exact binomial gives K = {k}", int(&r, "exact_binomial_max")));
        }
        let small = r.get("small_t_fixture");
        let small = (small.and_then(|s| int(s, "time_units")), small.and_then(|s| int(s, "panel_cells")));
        if small != (Some(8), Some(152)) {
            bad.push(format!("FX-INF-SMALLT-01 reports {:?} time units over {:?} panel cells, not 8 over 152", small.0, small.1));
        }
        let regimes = r.get("regimes");
        let (mut over, mut worst, mut oversized_screen) = (false, 0, 0);
        for name in REGIMES {
            let Some(g) = regimes.and_then(|x| x.get(name)) else {
                bad.push(format!("regime {name} is missing"));
                continue;
            };
            let fresh = int(g, "fresh_null_rejections").unwrap_or(u64::MAX);
            let screen = int(g, "screen_rejections").unwrap_or(u64::MAX);
            let alt = int(g, "alternative_rejections");
            worst = worst.max(fresh);
            if screen > k {
                oversized_screen += 1;
            }
            if fresh > k {
                over = true;
                run.violations.push(violation(
                    OVERSIZED,
                    format!("{label} {name}: {fresh} fresh null rejections in {REPS} replications; K = {k}"),
                ));
            }
            let Some(alt) = alt else {
                bad.push(format!("{name}: no alternative rejection count"));
                continue;
            };
            let power = alt as f64 / REPS as f64;
            if float(g, "power").is_none_or(|p| (p - power).abs() > 1e-12) {
                bad.push(format!("{name}: power {:?}, but {alt} of {REPS} alternative runs reject", float(g, "power")));
            }
            let short = alt * 5 < REPS * 4;
            if flag(g, "power_shortfall") != Some(short) {
                bad.push(format!("{name}: power_shortfall {:?}, but power is {power}", flag(g, "power_shortfall")));
            }
            pairs += 1;
            below += usize::from(short);
            lo = lo.min(power);
            hi = hi.max(power);
        }
        if flag(&r, "calibrated") != Some(oversized_screen > 0) {
            bad.push(format!("calibrated {:?}, but {oversized_screen} screens exceed K = {k}", flag(&r, "calibrated")));
        }
        if flag(&r, "fresh_null_within_band") != Some(!over) {
            bad.push(format!("fresh_null_within_band {:?}, but the counts say {}", flag(&r, "fresh_null_within_band"), !over));
        }
        if (*code == 0) == over {
            bad.push(format!("exit {code}, but the counts say within band {}", !over));
        }
        for b in bad {
            run.violations.push(violation(DISAGREES, format!("{label}: {b}")));
        }
        fresh_lines.push(format!("1/{denom}: at most {worst} of K = {k}"));
        let crit = |key: &str| float(&r, key).map_or_else(|| "?".to_owned(), |v| format!("{v:.3}"));
        calib_lines.push(format!(
            "1/{denom}: {oversized_screen} of 6 screens exceed K, critical value {} (normal {})",
            crit("critical"),
            crit("normal_critical")
        ));
        run.step(&label, format!("exit {code}; worst fresh null {worst} of K = {k}; {oversized_screen} of 6 screens over K"));
    }
    let n = runs.len();
    run.arith.push((
        "derivation".to_owned(),
        format!(
            "K_i = the smallest k with exact Binomial(10^4, alpha_i) CDF^6 >= 0.99, recomputed: {}; plan: 111 (0.9909) and 297 (0.9910), bands 110 and 295 at 0.987, 101 and 281 at 0.856-0.868; pass rule: equal",
            derived.join("; ")
        ),
    ));
    run.arith.push((
        "fresh null".to_owned(),
        format!(
            "{pairs} regime-alpha pairs from seed {SEED} under {python} -I -S, {REPS} null replications each: {}; pass rule: every pair at most K",
            fresh_lines.join("; ")
        ),
    ));
    run.arith.push((
        "calibration".to_owned(),
        format!(
            "the screen decides between the normal and the worst-regime calibrated critical value: {}",
            calib_lines.join("; ")
        ),
    ));
    let range = if pairs == 0 { "none".to_owned() } else { format!("{lo:.4} to {hi:.4}") };
    run.arith.push((
        "power".to_owned(),
        format!(
            "power at the script's alternative (a 0.3 SD shift) over {n} alphas: {range}; {below} of {pairs} pairs below 0.80, labelled on the receipt (FX-INF-ALT-01 reports a shortfall; it does not fail)"
        ),
    ));
    run.arith.push((
        "not built".to_owned(),
        "the M1 leg (each lane's registered test under GATE-DATA-RHO-01's covariance scenarios); sealing a receipt with a lane's Day-1 registration (GATE-FCST-01); the alternative is the script's 0.3 SD shift, not a registered one; one seed".to_owned(),
    ));
    run
}
