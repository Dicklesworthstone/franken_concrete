//! Checked rationals and receipted quantization (ADR-UNIT-13 domains 2 and 3; ADR-UNIT-03).
//!
//! A [`Rational`] has `i128` parts, is reduced after every step and keeps `den > 0`. A rational reaches the
//! integer lattice only through [`quantize_half_even`], which returns the [`QuantizationEvent`] that receipts it.
//!
//! Products and quotients cross-cancel before multiplying, which makes them refuse 172 exactly when the reduced
//! result does not fit. The plan's ADR-UNIT-13 asks for a 256-bit multiply-then-divide. Cancellation removes the
//! need. Take `a·b/c` with `g1 = gcd(a, c)` and `g2 = gcd(b, c/g1)`. For each prime, cancelling the smaller power
//! leaves it in at most one of the pair, so `a/g1` is coprime to `c/g1` and `b/g2` is coprime to `c/(g1·g2)`.
//! Hence `(a/g1)·(b/g2)` over `c/(g1·g2)` is already reduced. Its numerator *is* the result's numerator, and it
//! fits `i128` whenever the result does. A 256-bit intermediate would only carry values that cannot be returned.
//! FX-QTY-PRICE-01 (an i128-overflowing naive product with a fitting result) is a test in
//! `crates/fconc-core/tests/units.rs`. Sums are not cancelled the same way: [`Rational::checked_add`] can refuse when
//! the common denominator overflows even though the reduced sum would fit.

use super::{Result, UnitError};
use crate::refusal::RefusalCode;

fn overflow(what: &str) -> UnitError {
    UnitError::new(RefusalCode::QuantityOverflow, format!("{what} does not fit i128"))
}

const fn gcd(a: u128, b: u128) -> u128 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// An exact rational `num / den`: reduced, `den > 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    num: i128,
    den: i128,
}

impl Rational {
    /// Zero.
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// One.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// The integer `n`.
    #[must_use]
    pub const fn integer(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    /// `num / den`, reduced.
    ///
    /// # Errors
    /// 172 when `den` is zero or the reduced form does not fit (`i128::MIN` cannot be negated).
    pub fn new(num: i128, den: i128) -> Result<Self> {
        if den == 0 {
            return Err(UnitError::new(RefusalCode::QuantityOverflow, "a rational with denominator 0"));
        }
        let g = gcd(num.unsigned_abs(), den.unsigned_abs());
        let (n, d) = (i128_from(num.unsigned_abs() / g, num < 0)?, i128_from(den.unsigned_abs() / g, false)?);
        Ok(if den < 0 { Self { num: n.checked_neg().ok_or_else(|| overflow("a numerator"))?, den: d } } else { Self { num: n, den: d } })
    }

    /// The numerator.
    #[must_use]
    pub const fn num(self) -> i128 {
        self.num
    }

    /// The denominator, always positive.
    #[must_use]
    pub const fn den(self) -> i128 {
        self.den
    }

    /// Whether the value is an integer.
    #[must_use]
    pub const fn is_integer(self) -> bool {
        self.den == 1
    }

    /// `self + o`, over the least common denominator.
    ///
    /// # Errors
    /// 172 when the sum, or its unreduced numerator or denominator, does not fit.
    pub fn checked_add(self, o: Self) -> Result<Self> {
        let g = gcd(self.den.unsigned_abs(), o.den.unsigned_abs());
        let g = i128_from(g, false)?;
        let (a, b) = (self.den / g, o.den / g);
        let n1 = self.num.checked_mul(b).ok_or_else(|| overflow("a sum"))?;
        let n2 = o.num.checked_mul(a).ok_or_else(|| overflow("a sum"))?;
        let n = n1.checked_add(n2).ok_or_else(|| overflow("a sum"))?;
        let d = self.den.checked_mul(b).ok_or_else(|| overflow("a sum"))?;
        Self::new(n, d)
    }

    /// `self - o`.
    ///
    /// # Errors
    /// 172 as for [`Rational::checked_add`].
    pub fn checked_sub(self, o: Self) -> Result<Self> {
        self.checked_add(Self { num: o.num.checked_neg().ok_or_else(|| overflow("a difference"))?, den: o.den })
    }

    /// `self × o`, cross-cancelled first so that only a result that does not fit refuses.
    ///
    /// # Errors
    /// 172 when the result does not fit.
    pub fn checked_mul(self, o: Self) -> Result<Self> {
        let g1 = i128_from(gcd(self.num.unsigned_abs(), o.den.unsigned_abs()).max(1), false)?;
        let g2 = i128_from(gcd(o.num.unsigned_abs(), self.den.unsigned_abs()).max(1), false)?;
        let num = (self.num / g1).checked_mul(o.num / g2).ok_or_else(|| overflow("a product"))?;
        let den = (self.den / g2).checked_mul(o.den / g1).ok_or_else(|| overflow("a product"))?;
        Self::new(num, den)
    }

    /// `self ÷ o`.
    ///
    /// # Errors
    /// 172 when `o` is zero or the result does not fit.
    pub fn checked_div(self, o: Self) -> Result<Self> {
        if o.num == 0 {
            return Err(UnitError::new(RefusalCode::QuantityOverflow, "division by zero"));
        }
        let inv = Self::new(o.den, o.num)?;
        self.checked_mul(inv)
    }
}

impl core::fmt::Display for Rational {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.den == 1 { write!(f, "{}", self.num) } else { write!(f, "{}/{}", self.num, self.den) }
    }
}

fn i128_from(mag: u128, negative: bool) -> Result<i128> {
    if negative {
        if mag == 1u128 << 127 {
            return Ok(i128::MIN);
        }
        i128::try_from(mag).map(|v| -v).map_err(|_| overflow("a value"))
    } else {
        i128::try_from(mag).map_err(|_| overflow("a value"))
    }
}

/// `a × b ÷ c` exactly: cross-cancelled, so it refuses only when the reduced result does not fit (module doc).
///
/// # Errors
/// 172 when `c` is zero or the reduced result does not fit `i128`.
pub fn mul_div(a: i128, b: i128, c: i128) -> Result<Rational> {
    Rational::integer(a).checked_mul(Rational::new(b, c)?)
}

/// A declared resolution: results land on multiples of `quantum` (in the target's quanta).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution {
    /// The step, in quanta; at least 1.
    pub quantum: i128,
}

/// How a rational lands on the lattice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantRule {
    /// Round half to even, symmetric in sign.
    HalfEven,
}

/// The receipt for one rounding (FMT-QUANT-1): `input = output + residual`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuantizationEvent {
    /// The declared resolution.
    pub resolution: Resolution,
    /// The rule used.
    pub rule: QuantRule,
    /// The exact value before rounding, in quanta.
    pub input: Rational,
    /// The value on the lattice, in quanta.
    pub output: i128,
    /// `input − output`.
    pub residual: Rational,
}

/// Rounds `x` (in quanta) half-even to a multiple of `res.quantum` and returns the receipt.
///
/// # Errors
/// 172 when the quantum is not positive or the result does not fit.
pub fn quantize_half_even(x: Rational, res: Resolution) -> Result<QuantizationEvent> {
    if res.quantum < 1 {
        return Err(UnitError::new(RefusalCode::QuantityOverflow, "a resolution below one quantum"));
    }
    let steps = x.checked_div(Rational::integer(res.quantum))?;
    let (n, d) = (steps.num(), steps.den());
    let (fl, rem) = (n.div_euclid(d), n.rem_euclid(d));
    // 0 <= rem < d, so d - rem cannot overflow; round up past the half, and at the half only from an odd floor.
    let up = rem > d - rem || (rem == d - rem && fl.rem_euclid(2) == 1);
    let k = if up { fl.checked_add(1).ok_or_else(|| overflow("a rounded value"))? } else { fl };
    let output = k.checked_mul(res.quantum).ok_or_else(|| overflow("a rounded value"))?;
    let residual = x.checked_sub(Rational::integer(output))?;
    Ok(QuantizationEvent { resolution: res, rule: QuantRule::HalfEven, input: x, output, residual })
}
