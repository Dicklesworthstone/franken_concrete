//! GATE-QTY-EXACT-01 (plan §8.3, §8.11; ADR-UNIT-13/14; INV-UNIT-2, INV-UNIT-4) over `fconc_core::units::exact`.
//! The known answers are transcribed from the plan's table (FX-QTY-ALLOC-01, -MOIST-01, -PRICE-01, -NEG-01 and
//! FX-WIRE-INT-01). Seeded chains of allocation, moisture and price steps check that parts sum to the whole, that
//! every receipt's output minus its residual is its input, and that nothing wraps. A source scan refuses an `f64`
//! rounding call in any fconc-* non-test source (it would be a rounding without a `QuantizationEvent`, 173) and
//! `f64` outside a registered kernel (INV-UNIT-2).

use fconc_core::gaterec::json::Json;
use fconc_core::units::exact::{
    ExactError, Rational, Resolution, apportion, format_i128, format_json_i128, mul_div, parse_i128, parse_json_i128,
    verify_allocation,
};
use fconc_wire::decode::parse_strict_json;

use super::{CheckRun, violation};

const KNOWN: (&str, &str, i32) = ("GATE-QTY-EXACT-01", "KnownAnswerMismatch", 8);
const CHAIN: (&str, &str, i32) = ("GATE-QTY-EXACT-01", "ConservationBroken", 8);
const ROUNDING: (&str, &str, i32) = ("GATE-QTY-EXACT-01", "UnreceiptedRounding", 8);
const FLOAT: (&str, &str, i32) = ("GATE-QTY-EXACT-01", "FloatOutsideKernel", 8);

/// Files that may hold `f64` arithmetic: kernels whose results leave through a `QuantizationEvent`, transcendental
/// proper-scoring rules (`-ln(p)` in `log_score.rs`), or `ADR-LEDGER-04` numeric-profile fixtures (`numprof.rs`).
/// The identity score (P2 §9.6) needs `exp`; its inputs and `c_against` are exact, and `c_for` and the score leave
/// quantized. The twin contraction (P5B §34) needs a matrix inverse; its inputs are exact and it leaves quantized.
pub const KERNELS: [&str; 5] = [
    "crates/fconc-core/src/acceptance/stats.rs",
    "crates/fconc-core/src/identity.rs",
    "crates/fconc-core/src/numprof.rs",
    "crates/fconc-core/src/twin.rs",
    "crates/fconc-ledger/src/log_score.rs",
];
/// The pass rule's number of fuzzed chains.
pub const CHAINS: u64 = 1_000_000;
/// The fixed seed of the chains, so a rerun writes the same record.
pub const SEED: u64 = 0x5eed_0e8a_c701_0001;
const ROUNDING_CALLS: [&str; 5] = [".round()", ".round_ties_even()", ".floor()", ".ceil()", ".trunc()"];

type Outcome = Result<(), String>;

fn r(n: i128, d: i128) -> Result<Rational, String> {
    Rational::new(n, d).map_err(|e| format!("{e:?}"))
}

fn x<T>(v: Result<T, ExactError>) -> Result<T, String> {
    v.map_err(|e| format!("refused {}: {e:?}", e.refusal_code().number()))
}

/// FX-QTY-ALLOC-01: 1 µg in thirds gives parts (1, 0, 0) and residuals (+2/3, −1/3, −1/3), three receipts.
fn alloc_01() -> Outcome {
    let third = r(1, 3)?;
    let weights: Vec<(String, Rational)> = ["a", "b", "c"].iter().map(|k| ((*k).to_owned(), third)).collect();
    let parts = x(apportion(1, &weights, "FX-QTY-ALLOC-01"))?;
    let outputs: Vec<i128> = parts.iter().map(|p| p.event.output).collect();
    let residuals: Vec<Rational> = parts.iter().map(|p| p.event.residual).collect();
    if outputs != [1, 0, 0] || residuals != [r(2, 3)?, r(-1, 3)?, r(-1, 3)?] {
        return Err(format!("parts {outputs:?}, residuals {residuals:?}; expected (1, 0, 0) and (2/3, -1/3, -1/3)"));
    }
    x(verify_allocation(1, &weights, "FX-QTY-ALLOC-01", &parts))
}

/// FX-QTY-MOIST-01: 1 t wet at 6% dry basis is 50,000,000,000,000/53 µg dry, 943,396,226,415 µg after a receipt
/// with a 5/53 µg residual; back-converted, 999,999,999,999.9 µg quantizes to 10¹² µg with its own receipt, so the
/// wet mass out equals the wet mass in (no physical residual).
fn moist_01() -> Outcome {
    let wet = Rational::from_integer(1_000_000_000_000);
    let dry = x(wet.checked_mul(r(100, 106)?))?;
    let d = x(dry.quantize(Resolution::UNIT, "FX-QTY-MOIST-01:dry"))?;
    let back = x(Rational::from_integer(d.output).checked_mul(r(106, 100)?))?;
    let w = x(back.quantize(Resolution::UNIT, "FX-QTY-MOIST-01:wet"))?;
    x(d.verify())?;
    x(w.verify())?;
    let want = (r(50_000_000_000_000, 53)?, 943_396_226_415, r(-5, 53)?, r(9_999_999_999_999, 10)?, 1_000_000_000_000);
    if (dry, d.output, d.residual, back, w.output) != want {
        return Err(format!(
            "D {dry:?} -> {} (residual {:?}); back {back:?} -> {}; expected {want:?}",
            d.output, d.residual, w.output
        ));
    }
    Ok(())
}

/// FX-QTY-PRICE-01: 10⁸ t (10²⁰ µg) at $150/t and CAD/USD 1.362345678912 is 20,435,185,183,680,000 money quanta
/// (10⁶ per dollar). The plain i128 product of the scaled factors overflows; the widened path is exact.
fn price_01() -> Outcome {
    let scaled = 100_000_000_000_000_000_000_i128 * 150_000_000; // µg × money quanta per t: 1.5 × 10²⁸
    let rate = 1_362_345_678_912_i128; // CAD/USD × 10¹²
    if scaled.checked_mul(rate).is_some() {
        return Err("the plain i128 product was expected to overflow (2.04 × 10⁴⁰)".to_owned());
    }
    let cad = x(mul_div(scaled, rate, 1_000_000_000_000_000_000_000_000))?; // ÷ (10¹² µg per t × 10¹²)
    let event = x(cad.quantize(Resolution::UNIT, "FX-QTY-PRICE-01"))?;
    x(event.verify())?;
    if event.output != 20_435_185_183_680_000 || event.residual != Rational::from_integer(0) {
        return Err(format!("{} quanta (residual {:?}); expected 20,435,185,183,680,000 exactly", event.output, event.residual));
    }
    Ok(())
}

/// FX-QTY-NEG-01: ±2.5 quanta round half-even to ±2, sign-symmetrically, and a reversal nets to zero.
fn neg_01() -> Outcome {
    let p = x(r(5, 2)?.quantize(Resolution::UNIT, "FX-QTY-NEG-01:+"))?;
    let n = x(r(-5, 2)?.quantize(Resolution::UNIT, "FX-QTY-NEG-01:-"))?;
    let net = x(p.residual.checked_add(n.residual))?;
    if (p.output, n.output) != (2, -2) || net != Rational::from_integer(0) {
        return Err(format!("+2.5 -> {} ({:?}), -2.5 -> {} ({:?})", p.output, p.residual, n.output, n.residual));
    }
    Ok(())
}

/// FX-WIRE-INT-01: extremes round-trip byte-identically as strings; a JSON number, `-0` and `007` refuse 175.
/// Returns the cases and whether the strict JSON parser rejects a duplicate key.
fn wire_int_01() -> (Vec<(String, Outcome)>, bool) {
    let mut cases = Vec::new();
    for v in [(1_i128 << 53) + 1, i128::from(u64::MAX) + 1, i128::MIN, i128::MAX, -1] {
        let token = format_json_i128(v);
        let ok = parse_json_i128(&token) == Ok(v)
            && parse_json_i128(&token).map(format_json_i128).as_deref() == Ok(token.as_str())
            && parse_i128(&format_i128(v)) == Ok(v);
        cases.push((format!("round trip {v}"), if ok { Ok(()) } else { Err(format!("{token} does not round-trip")) }));
    }
    for bad in ["1", "\"-0\"", "\"007\""] {
        let got = parse_json_i128(bad).map_err(|e| e.refusal_code().number());
        cases.push((format!("refuse {bad}"), if got == Err(175) { Ok(()) } else { Err(format!("{got:?}, expected 175")) }));
    }
    let duplicate = Json::parse("{\"a\":\"1\",\"a\":\"2\"}").is_err()
        && parse_strict_json("{\"a\":\"1\",\"a\":\"2\"}")
            .err()
            .is_some_and(|e| e.refusal.map(|c| c.number()) == Some(175));
    (cases, duplicate)
}

/// One seeded chain: an allocation over 2–4 weights, a moisture conversion and a price, each receipted.
fn chain(next: &mut impl FnMut() -> u64) -> Outcome {
    let total = i128::from(next() % 2_000_000_000_001) - 1_000_000_000_000;
    let k = 2 + next() % 3;
    let den = 2 + next() % 999;
    let mut cuts: Vec<u64> = (1..k).map(|_| next() % (den + 1)).collect();
    cuts.sort_unstable();
    cuts.push(den);
    let mut weights = Vec::new();
    let mut prev = 0;
    for (i, c) in cuts.iter().enumerate() {
        weights.push((format!("k{i}"), r(i128::from(c - prev), i128::from(den))?));
        prev = *c;
    }
    let parts = x(apportion(total, &weights, "chain:allocation"))?;
    let sum: i128 = parts.iter().map(|p| p.event.output).sum();
    let mut residual = Rational::from_integer(0);
    for p in &parts {
        residual = x(residual.checked_add(p.event.residual))?;
    }
    if sum != total || residual != Rational::from_integer(0) {
        return Err(format!("allocation of {total}: parts sum {sum}, residuals sum {residual:?}"));
    }
    let half = r(1, 2)?;
    let neg_half = r(-1, 2)?;
    let receipted = |input: Rational, cause: &str| -> Result<i128, String> {
        let e = x(input.quantize(Resolution::UNIT, cause))?;
        if x(Rational::from_integer(e.output).checked_sub(e.residual))? != input || e.residual > half || e.residual < neg_half {
            return Err(format!("{cause}: output {} residual {:?} for input {input:?}", e.output, e.residual));
        }
        Ok(e.output)
    };
    let factor = r(100 + i128::from(next() % 21), 100)?;
    let dry = receipted(x(Rational::from_integer(total).checked_div(factor))?, "chain:dry")?;
    let price = r(100_000_000 + i128::from(next() % 100_000_000), 1_000_000_000_000)?;
    receipted(x(Rational::from_integer(dry).checked_mul(price))?, "chain:price")?;
    Ok(())
}

/// Runs `n` seeded chains; returns the number that held and up to five failures.
#[must_use]
pub fn chains(n: u64, seed: u64) -> (u64, Vec<String>) {
    let mut s = seed;
    let mut next = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let (mut ok, mut bad) = (0, Vec::new());
    for step in 0..n {
        match chain(&mut next) {
            Ok(()) => ok += 1,
            Err(m) if bad.len() < 5 => bad.push(format!("chain {step}: {m}")),
            Err(_) => {}
        }
    }
    (ok, bad)
}

/// The lines a source scan counts, with 1-based numbers: comment lines are skipped, and the scan stops at the
/// file's first `#[cfg(test)]`.
pub fn production_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .take_while(|(_, l)| !l.trim_start().starts_with("#[cfg(test)]"))
        .filter(|(_, l)| !l.trim_start().starts_with("//"))
        .map(|(i, l)| (i + 1, l))
}

/// Scans `(path, text)` sources: lines after a file's first `#[cfg(test)]` and comment lines are skipped, and only
/// paths under a `src/` directory count. Returns the number of files scanned and each finding.
#[must_use]
pub fn scan(files: &[(String, String)]) -> (usize, Vec<(bool, String)>) {
    let mut found = Vec::new();
    let mut scanned = 0;
    for (path, text) in files.iter().filter(|(p, _)| p.contains("/src/")) {
        scanned += 1;
        let kernel = KERNELS.contains(&path.as_str());
        for (n, line) in production_lines(text) {
            for call in ROUNDING_CALLS.iter().filter(|c| line.contains(**c)) {
                found.push((true, format!("{path}:{n}: `{call}` rounds without a QuantizationEvent (173; INV-UNIT-2)")));
            }
            if !kernel && (line.contains("f64") || line.contains("f32")) {
                found.push((false, format!("{path}:{n}: floating point outside a registered kernel (INV-UNIT-2)")));
            }
        }
    }
    (scanned, found)
}

/// GATE-QTY-EXACT-01 over `n` chains and the given sources.
#[must_use]
pub fn check_qty(n: u64, files: &[(String, String)]) -> CheckRun {
    let mut run = CheckRun::default();
    let (wire, duplicate) = wire_int_01();
    let mut known: Vec<(String, Outcome)> = vec![
        ("FX-QTY-ALLOC-01".to_owned(), alloc_01()),
        ("FX-QTY-MOIST-01".to_owned(), moist_01()),
        ("FX-QTY-PRICE-01".to_owned(), price_01()),
        ("FX-QTY-NEG-01".to_owned(), neg_01()),
    ];
    known.extend(wire.into_iter().map(|(id, o)| (format!("FX-WIRE-INT-01 {id}"), o)));
    let total = known.len();
    let mut passed = 0;
    for (id, o) in known {
        match o {
            Ok(()) => {
                passed += 1;
                run.step(&id, "exact");
            }
            Err(e) => run.violations.push(violation(KNOWN, format!("{id}: {e}"))),
        }
    }
    let (ok, bad) = chains(n, SEED);
    for b in bad {
        run.violations.push(violation(CHAIN, b));
    }
    let (scanned, found) = scan(files);
    let (rounding, float) = (found.iter().filter(|f| f.0).count(), found.iter().filter(|f| !f.0).count());
    for (is_rounding, detail) in found {
        run.violations.push(violation(if is_rounding { ROUNDING } else { FLOAT }, detail));
    }
    let line = |run: &mut CheckRun, name: &str, text: String| run.arith.push((name.to_owned(), text));
    line(&mut run, "known answers", format!(
        "{passed} of {total} FX-QTY-ALLOC-01, -MOIST-01, -PRICE-01, -NEG-01 and FX-WIRE-INT-01 cases exact; pass rule: all"
    ));
    line(&mut run, "duplicate key", format!(
        "the strict JSON parser {} a duplicate key and fconc_wire::decode::parse_strict_json refuses it with code 175",
        if duplicate { "rejects" } else { "ACCEPTS" }
    ));
    line(&mut run, "chains", format!(
        "{ok} of {n} seeded allocation, moisture and price chains conserve, receipt exactly and never wrap; pass rule: all"
    ));
    line(&mut run, "rounding scan", format!(
        "{rounding} f64 rounding calls and {float} floating-point lines outside kernels in {scanned} fconc-* non-test sources; pass rule: 0 and 0"
    ));
    line(&mut run, "physical residual", "227 (quantization residual vs physical-residual audit) is verified through fconc_ledger::conservation in GATE-CONS-01 (check-cons)".to_owned());
    if !duplicate {
        run.violations.push(violation(KNOWN, "FX-WIRE-INT-01 duplicate key: accepted by the strict JSON parser".to_owned()));
    }
    run
}
