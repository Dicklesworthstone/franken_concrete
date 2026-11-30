//! `f64` kernels for explanatory derivations (FX-QC-SDINT-01; GPR EM-24). They cover the regularized incomplete
//! gamma, χ² quantiles by bisection, the normal CDF and the two standard-deviation intervals of §20.7. No guard
//! reads them. Each result leaves through [`quantize`], which converts the `f64` exactly and rounds it half-even
//! to stated decimal places under a [`QuantizationEvent`] (INV-UNIT-2).

use crate::units::exact::{ExactError, QuantizationEvent, Rational, Resolution};

const LANCZOS: [f64; 9] = [
    0.999_999_999_999_809_9,
    676.520_368_121_885_1,
    -1_259.139_216_722_402_8,
    771.323_428_777_653_1,
    -176.615_029_162_140_6,
    12.507_343_278_686_905,
    -0.138_571_095_265_720_12,
    9.984_369_578_019_572e-6,
    1.505_632_735_149_311_6e-7,
];

/// ln Γ(x) for x > 0 (Lanczos, g = 7, nine terms; about 15 significant digits).
#[must_use]
pub fn ln_gamma(x: f64) -> f64 {
    use core::f64::consts::PI;
    if x < 0.5 {
        return (PI / (PI * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let t = x + 7.5;
    let mut a = LANCZOS[0];
    let mut k = 1.0;
    for c in &LANCZOS[1..] {
        a += c / (x + k);
        k += 1.0;
    }
    0.5 * (2.0 * PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}

fn prefactor(a: f64, x: f64) -> f64 {
    (a * x.ln() - x - ln_gamma(a)).exp()
}

fn series(a: f64, x: f64) -> f64 {
    let (mut ap, mut del) = (a, 1.0 / a);
    let mut sum = del;
    for _ in 0..10_000 {
        ap += 1.0;
        del *= x / ap;
        sum += del;
        if del.abs() < sum.abs() * f64::EPSILON {
            break;
        }
    }
    sum * prefactor(a, x)
}

fn continued_fraction(a: f64, x: f64) -> f64 {
    const TINY: f64 = 1e-300;
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / TINY;
    let mut d = 1.0 / b;
    let mut h = d;
    let mut i = 1.0;
    for _ in 0..10_000 {
        let an = -i * (i - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < TINY {
            d = TINY;
        }
        c = b + an / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < f64::EPSILON {
            break;
        }
        i += 1.0;
    }
    h * prefactor(a, x)
}

/// The regularized lower incomplete gamma P(a, x), for a > 0 and x ≥ 0.
#[must_use]
pub fn gamma_p(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        0.0
    } else if x < a + 1.0 {
        series(a, x)
    } else {
        1.0 - continued_fraction(a, x)
    }
}

/// Q(a, x) = 1 − P(a, x), computed directly in its tail.
#[must_use]
pub fn gamma_q(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        1.0
    } else if x < a + 1.0 {
        1.0 - series(a, x)
    } else {
        continued_fraction(a, x)
    }
}

/// The χ² CDF with `df` degrees of freedom.
#[must_use]
pub fn chi2_cdf(q: f64, df: f64) -> f64 {
    gamma_p(df / 2.0, q / 2.0)
}

/// The χ² quantile for `p` in (0, 1), by bisection until the bracket stops shrinking. NaN outside (0, 1).
#[must_use]
pub fn chi2_quantile(p: f64, df: f64) -> f64 {
    if !(p > 0.0 && p < 1.0) {
        return f64::NAN;
    }
    let (mut lo, mut hi) = (0.0_f64, df.max(1.0));
    while chi2_cdf(hi, df) < p && hi < 1e300 {
        hi *= 2.0;
    }
    for _ in 0..2_000 {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            break;
        }
        if chi2_cdf(mid, df) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Φ(z), the standard normal CDF, through P(Z > |z|) = Q(1/2, z²/2) / 2.
#[must_use]
pub fn normal_cdf(z: f64) -> f64 {
    let tail = 0.5 * gamma_q(0.5, 0.5 * z * z);
    if z < 0.0 { tail } else { 1.0 - tail }
}

fn quantiles(n: u32, level: f64) -> (f64, f64, f64) {
    let df = f64::from(n.saturating_sub(1));
    (df, chi2_quantile((1.0 - level) / 2.0, df), chi2_quantile((1.0 + level) / 2.0, df))
}

/// The central `level` confidence interval for σ given a sample s from `n` i.i.d. normal tests:
/// s·√(df/χ²₍₁₊ₗ₎/₂) to s·√(df/χ²₍₁₋ₗ₎/₂), df = n − 1. Not a posterior (§20.7).
#[must_use]
pub fn sigma_given_s(s: f64, n: u32, level: f64) -> (f64, f64) {
    let (df, ql, qh) = quantiles(n, level);
    (s * (df / qh).sqrt(), s * (df / ql).sqrt())
}

/// The central `level` sampling interval of s given a true σ: σ·√(χ²₍₁₋ₗ₎/₂/df) to σ·√(χ²₍₁₊ₗ₎/₂/df). This is the
/// documented-s floor policy's own exposure (FOIL-ACC-FLOOR, §20.7).
#[must_use]
pub fn s_given_sigma(sigma: f64, n: u32, level: f64) -> (f64, f64) {
    let (df, ql, qh) = quantiles(n, level);
    (sigma * (ql / df).sqrt(), sigma * (qh / df).sqrt())
}

/// Re-quantizes a kernel result at the kernel boundary (INV-UNIT-2). The `f64` is converted exactly (every finite
/// `f64` is m·2^e), scaled by 10^`places` and rounded half-even to whole units under a [`QuantizationEvent`] that
/// names `cause`. The quantized value is `output / 10^places`; the residual is exact. No rounding happens in `f64`.
///
/// # Errors
/// `Overflow` (172) for a non-finite value, more than 18 places, or a value whose exact form or scaled value does
/// not fit i128 (for example 1e-300, whose denominator is 2¹⁰⁷⁴); `MissingCause` (173) for an empty cause.
pub fn quantize(x: f64, places: u32, cause: &str) -> Result<QuantizationEvent, ExactError> {
    if places > 18 {
        return Err(ExactError::Overflow);
    }
    exact_f64(x)?.checked_mul(Rational::from_integer(10_i128.pow(places)))?.quantize(Resolution::UNIT, cause)
}

/// The exact rational value of a finite `f64`.
fn exact_f64(x: f64) -> Result<Rational, ExactError> {
    if !x.is_finite() {
        return Err(ExactError::Overflow);
    }
    let bits = x.to_bits();
    let biased = i32::try_from((bits >> 52) & 0x7ff).map_err(|_| ExactError::Overflow)?;
    let fraction = i128::from(bits & ((1_u64 << 52) - 1));
    let (mut mantissa, mut exponent) =
        if biased == 0 { (fraction, -1074) } else { (fraction | (1_i128 << 52), biased - 1075) };
    if mantissa == 0 {
        return Ok(Rational::from_integer(0));
    }
    let sign = if bits >> 63 == 1 { -1 } else { 1 };
    if exponent >= 0 {
        // mantissa < 2^53, so mantissa · 2^exponent fits i128 while exponent ≤ 73.
        if exponent > 73 {
            return Err(ExactError::Overflow);
        }
        return Ok(Rational::from_integer(sign * (mantissa << exponent)));
    }
    let twos = i32::try_from(mantissa.trailing_zeros()).map_err(|_| ExactError::Overflow)?.min(-exponent);
    mantissa >>= twos;
    exponent += twos;
    if -exponent > 126 {
        return Err(ExactError::Overflow);
    }
    Rational::new(sign * mantissa, 1_i128 << -exponent)
}
