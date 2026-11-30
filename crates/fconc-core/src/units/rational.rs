//! API-compatible checked rationals and receipted quantization (ADR-UNIT-13, ADR-UNIT-03).
//!
//! Arithmetic uses the widened, reduced-i128 engine in [super::exact]. A sum, difference, product or quotient
//! refuses only when its reduced numerator or positive denominator cannot fit the declared size budget.
//!
//! This module preserves its existing receipt convention: input = output + residual. The cause-bearing
//! [super::exact::QuantizationEvent] uses the opposite residual direction, output minus input. Both APIs share
//! the rounding calculation, but construct their own signed residual directly; neither silently changes the
//! meaning of an existing receipt.

use super::{Result, UnitError, exact};
use crate::refusal::RefusalCode;

fn arithmetic_error(error: exact::ExactError) -> UnitError {
    UnitError::new(error.refusal_code(), error.to_string())
}

/// An exact reduced fraction with an i128 numerator and a strictly positive i128 denominator.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rational(exact::Rational);

impl Rational {
    /// Zero.
    pub const ZERO: Self = Self::integer(0);
    /// One.
    pub const ONE: Self = Self::integer(1);

    /// The integer n, including i128::MIN.
    #[must_use]
    pub const fn integer(n: i128) -> Self {
        Self(exact::Rational::from_integer(n))
    }

    /// The integer n, matching the exact engine's constructor spelling.
    #[must_use]
    pub const fn from_integer(n: i128) -> Self {
        Self::integer(n)
    }

    /// Constructs and reduces num / den, normalizing the denominator sign.
    ///
    /// # Errors
    /// 172 when the denominator is zero or the reduced numerator or positive denominator cannot fit.
    pub fn new(num: i128, den: i128) -> Result<Self> {
        exact::Rational::new(num, den).map(Self).map_err(arithmetic_error)
    }

    /// The reduced numerator.
    #[must_use]
    pub const fn num(self) -> i128 {
        self.0.numerator()
    }

    /// The reduced positive denominator.
    #[must_use]
    pub const fn den(self) -> i128 {
        self.0.denominator()
    }

    /// The reduced numerator, matching the exact engine's accessor spelling.
    #[must_use]
    pub const fn numerator(self) -> i128 {
        self.num()
    }

    /// The reduced positive denominator, matching the exact engine's accessor spelling.
    #[must_use]
    pub const fn denominator(self) -> i128 {
        self.den()
    }

    /// Whether the value is an integer.
    #[must_use]
    pub const fn is_integer(self) -> bool {
        self.den() == 1
    }

    /// Returns the integer value only when no quantization is necessary.
    ///
    /// # Errors
    /// 173 when the exact value is fractional and needs a quantization receipt.
    pub fn exact_integer(self) -> Result<i128> {
        self.0.to_integer_exact().map_err(arithmetic_error)
    }

    /// Parses an exact decimal without floats, exponents, plus signs or leading zeros.
    ///
    /// A fractional part must be nonempty; negative zero refuses. Trailing fractional zeros are
    /// accepted because declared source precision is a separate axis. Decimal factors are reduced
    /// before applying the same two-i128 size budget as arithmetic.
    ///
    /// # Errors
    /// 175 for a noncanonical decimal spelling; 172 when the reduced value cannot fit.
    pub fn parse_decimal(text: &str) -> Result<Self> {
        let bad = || UnitError::new(RefusalCode::NonCanonicalExactInteger, "expected an exact decimal string");
        let overflow = || arithmetic_error(exact::ExactError::Overflow);
        let (negative, body) = text.strip_prefix('-').map_or((false, text), |body| (true, body));
        let (whole, fraction) = match body.split_once('.') {
            Some((whole, fraction)) => {
                if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(bad());
                }
                (whole, fraction.trim_end_matches('0'))
            }
            None => (body, ""),
        };
        if whole.is_empty() || (whole.len() > 1 && whole.starts_with('0')) || !whole.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(bad());
        }
        if whole == "0" && fraction.is_empty() {
            return if negative { Err(bad()) } else { Ok(Self::ZERO) };
        }
        // After trimming decimal zeros the numerator cannot contain both a factor of two and
        // a factor of five. A fraction beyond 126 places therefore has a reduced denominator
        // of at least 2^127. These bounds also keep the temporary decimal buffer small.
        if whole.len() > 39 || fraction.len() > 126 {
            return Err(overflow());
        }
        let mut digits: Vec<u8> = whole.bytes().chain(fraction.bytes()).map(|b| b - b'0').collect();
        let mut twos = fraction.len();
        let mut fives = fraction.len();
        for (factor, remaining) in [(2_u8, &mut twos), (5_u8, &mut fives)] {
            while *remaining > 0 && digits.last().is_some_and(|last| last % factor == 0) {
                let mut carry = 0;
                for digit in &mut digits {
                    let current = carry * 10 + *digit;
                    *digit = current / factor;
                    carry = current % factor;
                }
                *remaining -= 1;
            }
        }
        let numerator = digits.into_iter().try_fold(0_u128, |n, digit| {
            n.checked_mul(10).and_then(|n| n.checked_add(u128::from(digit))).ok_or_else(overflow)
        })?;
        let denominator = 2_i128
            .checked_pow(twos as u32)
            .and_then(|n| 5_i128.checked_pow(fives as u32).and_then(|m| n.checked_mul(m)))
            .ok_or_else(overflow)?;
        let numerator = if negative && numerator == 1_u128 << 127 {
            i128::MIN
        } else {
            let value = i128::try_from(numerator).map_err(|_| overflow())?;
            if negative { -value } else { value }
        };
        Self::new(numerator, denominator)
    }

    /// Adds fractions, reducing the widened sum before applying the i128 size budget.
    ///
    /// # Errors
    /// 172 only when the reduced result does not fit.
    pub fn checked_add(self, other: Self) -> Result<Self> {
        self.0.checked_add(other.0).map(Self).map_err(arithmetic_error)
    }

    /// Subtracts fractions without first negating the other numerator.
    ///
    /// # Errors
    /// 172 only when the reduced result does not fit.
    pub fn checked_sub(self, other: Self) -> Result<Self> {
        self.0.checked_sub(other.0).map(Self).map_err(arithmetic_error)
    }

    /// Multiplies fractions with widened intermediate products and exact reduction.
    ///
    /// # Errors
    /// 172 only when the reduced result does not fit.
    pub fn checked_mul(self, other: Self) -> Result<Self> {
        self.0.checked_mul(other.0).map(Self).map_err(arithmetic_error)
    }

    /// Divides fractions directly, without materializing a possibly unrepresentable reciprocal.
    ///
    /// # Errors
    /// 172 when the divisor is zero or the reduced result does not fit.
    pub fn checked_div(self, other: Self) -> Result<Self> {
        self.0.checked_div(other.0).map(Self).map_err(arithmetic_error)
    }

    /// Negates a fraction when the resulting numerator fits.
    ///
    /// # Errors
    /// 172 when the numerator is i128::MIN.
    pub fn checked_neg(self) -> Result<Self> {
        self.0.checked_neg().map(Self).map_err(arithmetic_error)
    }
}

impl From<exact::Rational> for Rational {
    fn from(value: exact::Rational) -> Self {
        Self(value)
    }
}

impl From<Rational> for exact::Rational {
    fn from(value: Rational) -> Self {
        value.0
    }
}

// Retain the original diagnostic shape despite storing the checked backend as one private field.
impl core::fmt::Debug for Rational {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Rational").field("num", &self.num()).field("den", &self.den()).finish()
    }
}

impl core::fmt::Display for Rational {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

/// Computes a × b ÷ c with a 256-bit product and reduction before the i128 size check.
///
/// # Errors
/// 172 when c is zero or the reduced numerator or positive denominator does not fit.
pub fn mul_div(a: i128, b: i128, c: i128) -> Result<Rational> {
    exact::mul_div(a, b, c).map(Rational).map_err(arithmetic_error)
}

/// A declared resolution: results land on multiples of quantum, in the target's quanta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution {
    /// The step, in quanta; at least one.
    pub quantum: i128,
}

/// How a rational lands on the lattice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantRule {
    /// Round half to even, symmetric in sign.
    HalfEven,
}

/// The existing receipt format (FMT-QUANT-1): input = output + residual.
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
    /// Input minus output; this existing convention is unchanged.
    pub residual: Rational,
}

/// Rounds x half-even to a multiple of res.quantum and returns the existing receipt type.
///
/// The rounded-step denominator is widened internally, so a large quantum cannot cause an intermediate
/// refusal when the output and the legacy receipt's signed residual fit.
///
/// # Errors
/// 172 when the quantum is not positive or the output or residual exceeds the declared size budget.
pub fn quantize_half_even(x: Rational, res: Resolution) -> Result<QuantizationEvent> {
    if res.quantum < 1 {
        return Err(UnitError::new(RefusalCode::QuantityOverflow, "a resolution below one quantum"));
    }
    let resolution = exact::Resolution::new(res.quantum).map_err(arithmetic_error)?;
    let output = exact::half_even_output(x.0, resolution).map_err(arithmetic_error)?;
    let residual = x.checked_sub(Rational::integer(output))?;
    Ok(QuantizationEvent { resolution: res, rule: QuantRule::HalfEven, input: x, output, residual })
}
