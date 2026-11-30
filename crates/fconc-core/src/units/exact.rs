//! Exact arithmetic and receipted quantization (plan §8.3, ADR-UNIT-13/14).
//!
//! Reduced numerator and positive denominator must each fit i128: that is the size budget. Products and sums
//! are widened before reduction, so an overflowing intermediate never causes a false refusal. No operation
//! rounds implicitly. An off-lattice value becomes an integer only through a quantization receipt.

use crate::refusal::RefusalCode;
use std::cmp::Ordering;
use std::fmt;

/// A refused exact-arithmetic operation. No partial output is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactError {
    /// The reduced result, integer output or receipt exceeds its declared i128 size budget.
    Overflow,
    /// A denominator or divisor is zero, so no finite exact result exists.
    DivisionByZero,
    /// An integer was requested for an off-lattice rational without a quantization receipt.
    QuantizationRequired,
    /// The resolution is not positive, or the selected rule is invalid for this operation.
    InvalidResolution,
    /// A quantization receipt has no causing event reference.
    MissingCause,
    /// Keys repeat, or the nonnegative allocation weights do not sum exactly to one.
    InvalidAllocation,
    /// An exact-integer token has a forbidden spelling or is not a JSON string where required.
    NonCanonicalInteger,
    /// A receipt's output, residual or declared rule is inconsistent with its input.
    InvalidReceipt,
}

impl ExactError {
    /// Registered refusal: arithmetic size/undefined result (172), unreceipted quantization (173),
    /// or noncanonical exact-integer wire spelling (175).
    #[must_use]
    pub const fn refusal_code(self) -> RefusalCode {
        match self {
            Self::Overflow | Self::DivisionByZero => RefusalCode::QuantityOverflow,
            Self::NonCanonicalInteger => RefusalCode::NonCanonicalExactInteger,
            Self::QuantizationRequired
            | Self::InvalidResolution
            | Self::MissingCause
            | Self::InvalidAllocation
            | Self::InvalidReceipt => RefusalCode::QuantizationUnreceipted,
        }
    }
}

impl fmt::Display for ExactError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let detail = match self {
            Self::Overflow => "exact result exceeds the i128 size budget",
            Self::DivisionByZero => "zero denominator or divisor",
            Self::QuantizationRequired => "off-lattice result needs a quantization receipt",
            Self::InvalidResolution => "invalid quantization resolution or rule",
            Self::MissingCause => "quantization receipt needs a causing event reference",
            Self::InvalidAllocation => "allocation requires unique keys and nonnegative weights summing to one",
            Self::NonCanonicalInteger => "noncanonical exact-integer token",
            Self::InvalidReceipt => "quantization receipt does not reproduce its declared arithmetic",
        };
        write!(f, "{}: {detail}", self.refusal_code())
    }
}

impl std::error::Error for ExactError {}

// Magnitudes are widened separately from the sign, including for i128::MIN. Field order makes Ord compare
// the most significant half first. No operation depends on the host's endianness.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct U256 {
    hi: u128,
    lo: u128,
}

impl U256 {
    const ZERO: Self = Self { hi: 0, lo: 0 };
    const ONE: Self = Self { hi: 0, lo: 1 };

    const fn from_u128(value: u128) -> Self {
        Self { hi: 0, lo: value }
    }

    fn product(a: u128, b: u128) -> Self {
        let mask = u128::from(u64::MAX);
        let (a0, a1) = (a & mask, a >> 64);
        let (b0, b1) = (b & mask, b >> 64);
        let (p00, p01, p10, p11) = (a0 * b0, a0 * b1, a1 * b0, a1 * b1);
        let (lo, carry1) = p00.overflowing_add(p01 << 64);
        let (lo, carry2) = lo.overflowing_add(p10 << 64);
        let hi = p11 + (p01 >> 64) + (p10 >> 64) + u128::from(carry1) + u128::from(carry2);
        Self { hi, lo }
    }

    fn checked_add(self, rhs: Self) -> Result<Self, ExactError> {
        let (lo, carry) = self.lo.overflowing_add(rhs.lo);
        let hi = self.hi.checked_add(rhs.hi).and_then(|v| v.checked_add(u128::from(carry)));
        Ok(Self { hi: hi.ok_or(ExactError::Overflow)?, lo })
    }

    // Caller established self >= rhs, or deliberately subtracts from a 257-bit shifted remainder.
    fn wrapping_sub(self, rhs: Self) -> Self {
        let (lo, borrow) = self.lo.overflowing_sub(rhs.lo);
        Self { hi: self.hi.wrapping_sub(rhs.hi).wrapping_sub(u128::from(borrow)), lo }
    }

    fn bit_len(self) -> u32 {
        if self.hi == 0 { 128 - self.lo.leading_zeros() } else { 256 - self.hi.leading_zeros() }
    }

    fn bit(self, at: u32) -> u128 {
        if at < 128 { (self.lo >> at) & 1 } else { (self.hi >> (at - 128)) & 1 }
    }

    fn set_bit(&mut self, at: u32) {
        if at < 128 {
            self.lo |= 1u128 << at;
        } else {
            self.hi |= 1u128 << (at - 128);
        }
    }

    fn div_rem(self, divisor: Self) -> Result<(Self, Self), ExactError> {
        if divisor == Self::ZERO {
            return Err(ExactError::DivisionByZero);
        }
        if self < divisor {
            return Ok((Self::ZERO, self));
        }
        if self.hi == 0 && divisor.hi == 0 {
            return Ok((Self::from_u128(self.lo / divisor.lo), Self::from_u128(self.lo % divisor.lo)));
        }
        if divisor == Self::ONE {
            return Ok((self, Self::ZERO));
        }
        let mut quotient = Self::ZERO;
        let mut remainder = Self::ZERO;
        for at in (0..self.bit_len()).rev() {
            let carry = remainder.hi >> 127;
            remainder =
                Self { hi: (remainder.hi << 1) | (remainder.lo >> 127), lo: (remainder.lo << 1) | self.bit(at) };
            if carry != 0 || remainder >= divisor {
                remainder = remainder.wrapping_sub(divisor);
                quotient.set_bit(at);
            }
        }
        Ok((quotient, remainder))
    }

    fn to_u128(self) -> Result<u128, ExactError> {
        if self.hi == 0 { Ok(self.lo) } else { Err(ExactError::Overflow) }
    }
}

fn gcd(mut a: U256, mut b: U256) -> Result<U256, ExactError> {
    while b != U256::ZERO {
        let remainder = a.div_rem(b)?.1;
        a = b;
        b = remainder;
    }
    Ok(a)
}

fn signed(magnitude: u128, negative: bool) -> Result<i128, ExactError> {
    if negative && magnitude == 1u128 << 127 {
        Ok(i128::MIN)
    } else {
        let value = i128::try_from(magnitude).map_err(|_| ExactError::Overflow)?;
        Ok(if negative { -value } else { value })
    }
}

/// A reduced fraction with an i128 numerator and a strictly positive i128 denominator.
///
/// Every operation reduces its widened result before applying this size budget. Exact arithmetic does not
/// describe sensor precision or measurement uncertainty; those belong to the quantity's evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    num: i128,
    den: i128,
}

impl Rational {
    /// Constructs and reduces a fraction, moving any denominator sign to the numerator.
    /// A zero denominator refuses; a reduced numerator or positive denominator outside i128 refuses.
    pub fn new(num: i128, den: i128) -> Result<Self, ExactError> {
        Self::from_wide(U256::from_u128(num.unsigned_abs()), U256::from_u128(den.unsigned_abs()), (num < 0) ^ (den < 0))
    }

    /// An integer on the exact lattice, including i128::MIN.
    #[must_use]
    pub const fn from_integer(value: i128) -> Self {
        Self { num: value, den: 1 }
    }

    /// The reduced signed numerator.
    #[must_use]
    pub const fn numerator(self) -> i128 {
        self.num
    }

    /// The reduced positive denominator.
    #[must_use]
    pub const fn denominator(self) -> i128 {
        self.den
    }

    fn from_wide(num: U256, den: U256, negative: bool) -> Result<Self, ExactError> {
        if den == U256::ZERO {
            return Err(ExactError::DivisionByZero);
        }
        if num == U256::ZERO {
            return Ok(Self::from_integer(0));
        }
        let common = gcd(num, den)?;
        let num = signed(num.div_rem(common)?.0.to_u128()?, negative)?;
        let den = i128::try_from(den.div_rem(common)?.0.to_u128()?).map_err(|_| ExactError::Overflow)?;
        Ok(Self { num, den })
    }

    fn add(self, rhs: Self, subtract: bool) -> Result<Self, ExactError> {
        let a = U256::product(self.num.unsigned_abs(), rhs.den as u128);
        let b = U256::product(rhs.num.unsigned_abs(), self.den as u128);
        let a_negative = self.num < 0;
        let b_negative = (rhs.num < 0) ^ subtract;
        let (num, negative) = if a_negative == b_negative {
            (a.checked_add(b)?, a_negative)
        } else if a >= b {
            (a.wrapping_sub(b), a_negative)
        } else {
            (b.wrapping_sub(a), b_negative)
        };
        Self::from_wide(num, U256::product(self.den as u128, rhs.den as u128), negative)
    }

    /// Adds fractions without overflowing an intermediate cross-product.
    pub fn checked_add(self, rhs: Self) -> Result<Self, ExactError> {
        self.add(rhs, false)
    }

    /// Subtracts fractions, including cancellation against an i128::MIN numerator.
    pub fn checked_sub(self, rhs: Self) -> Result<Self, ExactError> {
        self.add(rhs, true)
    }

    /// Multiplies fractions, reducing the 256-bit products before checking the i128 budget.
    pub fn checked_mul(self, rhs: Self) -> Result<Self, ExactError> {
        Self::from_wide(
            U256::product(self.num.unsigned_abs(), rhs.num.unsigned_abs()),
            U256::product(self.den as u128, rhs.den as u128),
            (self.num < 0) ^ (rhs.num < 0),
        )
    }

    /// Divides fractions exactly; a zero divisor refuses.
    pub fn checked_div(self, rhs: Self) -> Result<Self, ExactError> {
        Self::from_wide(
            U256::product(self.num.unsigned_abs(), rhs.den as u128),
            U256::product(self.den as u128, rhs.num.unsigned_abs()),
            (self.num < 0) ^ (rhs.num < 0),
        )
    }

    /// Negates a fraction, refusing if its positive numerator cannot be represented.
    pub fn checked_neg(self) -> Result<Self, ExactError> {
        Ok(Self { num: self.num.checked_neg().ok_or(ExactError::Overflow)?, den: self.den })
    }

    /// Compares by widened cross-products. Every pair of valid rationals can be compared exactly.
    pub fn checked_cmp(self, rhs: Self) -> Result<Ordering, ExactError> {
        Ok(self.cmp(&rhs))
    }

    /// Returns an integer only when the fraction already lies on the lattice; never rounds.
    pub fn to_integer_exact(self) -> Result<i128, ExactError> {
        if self.den == 1 { Ok(self.num) } else { Err(ExactError::QuantizationRequired) }
    }

    /// Rounds half-even to a declared lattice and records output, residual and causing event reference.
    ///
    /// Residual is output minus input (FX-QTY-ALLOC-01). A reversing value produces reversing output and
    /// residual whenever both signed results fit the size budget. FX-QTY-MOIST-01's dry residual is -5/53.
    pub fn quantize(self, resolution: Resolution, cause: impl Into<String>) -> Result<QuantizationEvent, ExactError> {
        let cause = cause.into();
        require_cause(&cause)?;
        let output = half_even_output(self, resolution)?;
        Ok(QuantizationEvent {
            resolution,
            rule: QuantRule::HalfEven,
            input: self,
            output,
            residual: Self::from_integer(output).checked_sub(self)?,
            cause,
        })
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 { self.num.fmt(f) } else { write!(f, "{}/{}", self.num, self.den) }
    }
}

// Shared only inside units: each public quantization API immediately constructs its own signed receipt.
// Computing output separately prevents the legacy input-minus-output convention from depending on whether
// the opposite residual's numerator is representable. There is no public unreceipted rounding operation.
pub(super) fn half_even_output(input: Rational, resolution: Resolution) -> Result<i128, ExactError> {
    if resolution.rule != QuantRule::HalfEven {
        return Err(ExactError::InvalidResolution);
    }
    let denominator = U256::product(input.den as u128, resolution.quantum as u128);
    let (mut quotient, remainder) = U256::from_u128(input.num.unsigned_abs()).div_rem(denominator)?;
    let complement = denominator.wrapping_sub(remainder);
    if remainder > complement || (remainder == complement && quotient.lo & 1 == 1) {
        quotient = quotient.checked_add(U256::ONE)?;
    }
    let magnitude = U256::product(quotient.to_u128()?, resolution.quantum as u128).to_u128()?;
    signed(magnitude, input.num < 0)
}

impl Ord for Rational {
    fn cmp(&self, rhs: &Self) -> Ordering {
        match (self.num < 0, rhs.num < 0) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (negative, _) => {
                let comparison = U256::product(self.num.unsigned_abs(), rhs.den as u128)
                    .cmp(&U256::product(rhs.num.unsigned_abs(), self.den as u128));
                if negative { comparison.reverse() } else { comparison }
            }
        }
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}

/// Forms a * b / denominator in widened arithmetic and returns the reduced exact fraction.
pub fn mul_div(a: i128, b: i128, denominator: i128) -> Result<Rational, ExactError> {
    Rational::from_wide(
        U256::product(a.unsigned_abs(), b.unsigned_abs()),
        U256::from_u128(denominator.unsigned_abs()),
        (a < 0) ^ (b < 0) ^ (denominator < 0),
    )
}

/// Forms a * b / denominator with a 256-bit product and returns an integer only if division is exact.
/// Off-lattice results need mul_div followed by Rational::quantize.
pub fn mul_div_exact(a: i128, b: i128, denominator: i128) -> Result<i128, ExactError> {
    mul_div(a, b, denominator)?.to_integer_exact()
}

/// Registered quantization rules (ADR-UNIT-13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuantRule {
    /// Nearest lattice point, exact ties to the even multiple; sign-symmetric.
    HalfEven,
    /// Parts sum to the integer whole; equal remainders ordered by allocation key.
    LargestRemainder,
}

/// A positive lattice spacing and its declared quantization rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Resolution {
    quantum: i128,
    rule: QuantRule,
}

impl Resolution {
    /// One base quantum, with half-even rounding.
    pub const UNIT: Self = Self { quantum: 1, rule: QuantRule::HalfEven };

    /// Declares half-even rounding to a positive number of base quanta.
    pub fn new(quantum: i128) -> Result<Self, ExactError> {
        if quantum <= 0 {
            return Err(ExactError::InvalidResolution);
        }
        Ok(Self { quantum, rule: QuantRule::HalfEven })
    }

    /// The number of base quanta in a lattice interval.
    #[must_use]
    pub const fn quantum(self) -> i128 {
        self.quantum
    }

    /// The declared rounding rule.
    #[must_use]
    pub const fn rule(self) -> QuantRule {
        self.rule
    }
}

/// A rounding receipt, separate from physical measurement or reconciliation residuals (FMT-QUANT-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuantizationEvent {
    /// The declared lattice and rule.
    pub resolution: Resolution,
    /// Same rule as the resolution, also explicit in the receipt format.
    pub rule: QuantRule,
    /// The exact value before rounding.
    pub input: Rational,
    /// The resulting integer quanta.
    pub output: i128,
    /// Output minus input, exactly, in base quanta.
    pub residual: Rational,
    /// Caller's nonempty causing event reference; no timestamp or random id is generated here.
    pub cause: String,
}

impl QuantizationEvent {
    /// Rechecks receipt arithmetic, lattice and cause. Half-even receipts also reproduce the rounding.
    /// A largest-remainder receipt additionally needs its complete split checked with verify_allocation.
    pub fn verify(&self) -> Result<(), ExactError> {
        require_cause(&self.cause)?;
        if self.rule != self.resolution.rule
            || self.output % self.resolution.quantum != 0
            || Rational::from_integer(self.output).checked_sub(self.input)? != self.residual
        {
            return Err(ExactError::InvalidReceipt);
        }
        if self.rule == QuantRule::HalfEven && self.input.quantize(self.resolution, &self.cause)? != *self {
            return Err(ExactError::InvalidReceipt);
        }
        Ok(())
    }
}

/// One keyed part of a receipted integer split.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllocationPart {
    /// Stable key used to break equal remainders, in ascending string order.
    pub key: String,
    /// The exact share, allotted quanta and rounding residual.
    pub event: QuantizationEvent,
}

fn require_cause(cause: &str) -> Result<(), ExactError> {
    if cause.trim().is_empty() { Err(ExactError::MissingCause) } else { Ok(()) }
}

/// Splits integer quanta by exact, nonnegative weights summing to one, with a receipt per input key.
///
/// Returned parts retain input order; equal remainders are broken by ascending key, independently of that order.
/// Negative totals reverse the corresponding positive split, including every residual. Allocation uses one base
/// quantum. The rational size budget applies to every exact share and receipt as well as the weights.
pub fn apportion(
    total: i128,
    weights: &[(String, Rational)],
    cause: impl Into<String>,
) -> Result<Vec<AllocationPart>, ExactError> {
    let cause = cause.into();
    require_cause(&cause)?;
    if weights.is_empty() {
        return Err(ExactError::InvalidAllocation);
    }
    let mut keys = std::collections::BTreeSet::new();
    let mut sum = Rational::from_integer(0);
    for (key, weight) in weights {
        if key.trim().is_empty() || !keys.insert(key) || weight.num < 0 {
            return Err(ExactError::InvalidAllocation);
        }
        sum = sum.checked_add(*weight)?;
    }
    if sum != Rational::from_integer(1) {
        return Err(ExactError::InvalidAllocation);
    }

    let magnitude = total.unsigned_abs();
    let mut bases = Vec::with_capacity(weights.len());
    let mut remainders = Vec::with_capacity(weights.len());
    let mut inputs = Vec::with_capacity(weights.len());
    let mut allocated = 0u128;
    for (_, weight) in weights {
        inputs.push(Rational::from_integer(total).checked_mul(*weight)?);
        let (base, remainder) =
            U256::product(magnitude, weight.num as u128).div_rem(U256::from_u128(weight.den as u128))?;
        let base = base.to_u128()?;
        allocated = allocated.checked_add(base).ok_or(ExactError::Overflow)?;
        bases.push(base);
        remainders.push(remainder.to_u128()?);
    }
    let remaining = usize::try_from(magnitude.checked_sub(allocated).ok_or(ExactError::InvalidAllocation)?)
        .map_err(|_| ExactError::InvalidAllocation)?;
    if remaining >= weights.len() {
        return Err(ExactError::InvalidAllocation);
    }
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by(|&a, &b| {
        U256::product(remainders[b], weights[a].1.den as u128)
            .cmp(&U256::product(remainders[a], weights[b].1.den as u128))
            .then_with(|| weights[a].0.cmp(&weights[b].0))
    });
    for &at in order.iter().take(remaining) {
        bases[at] = bases[at].checked_add(1).ok_or(ExactError::Overflow)?;
    }
    let resolution = Resolution { quantum: 1, rule: QuantRule::LargestRemainder };
    weights
        .iter()
        .zip(inputs)
        .zip(bases)
        .map(|(((key, _), input), base)| {
            let output = signed(base, total < 0)?;
            Ok(AllocationPart {
                key: key.clone(),
                event: QuantizationEvent {
                    resolution,
                    rule: QuantRule::LargestRemainder,
                    input,
                    output,
                    residual: Rational::from_integer(output).checked_sub(input)?,
                    cause: cause.clone(),
                },
            })
        })
        .collect()
}

/// Recomputes an entire split, including its key-order tie-break and every residual.
pub fn verify_allocation(
    total: i128,
    weights: &[(String, Rational)],
    cause: &str,
    parts: &[AllocationPart],
) -> Result<(), ExactError> {
    if apportion(total, weights, cause)? == parts { Ok(()) } else { Err(ExactError::InvalidReceipt) }
}

/// Parses a canonical signed decimal integer. Syntax errors refuse 175; out-of-range values refuse 172.
/// No whitespace, plus sign, exponent, decimal point, leading zero, Unicode digit or negative zero is admitted.
pub fn parse_i128(text: &str) -> Result<i128, ExactError> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty()
        || !digits.bytes().all(|b| b.is_ascii_digit())
        || (digits.len() > 1 && digits.starts_with('0'))
        || text == "-0"
    {
        return Err(ExactError::NonCanonicalInteger);
    }
    text.parse().map_err(|_| ExactError::Overflow)
}

/// Renders the one canonical decimal spelling of an exact integer.
#[must_use]
pub fn format_i128(value: i128) -> String {
    value.to_string()
}

/// Parses one canonical JSON string token holding an exact integer; JSON numbers and escapes refuse 175.
/// Object-level duplicate-key detection is the containing wire decoder's responsibility.
pub fn parse_json_i128(token: &str) -> Result<i128, ExactError> {
    let text = token.strip_prefix('"').and_then(|s| s.strip_suffix('"')).ok_or(ExactError::NonCanonicalInteger)?;
    parse_i128(text)
}

/// Renders a canonical JSON string token, preserving integers beyond JavaScript's exact-number range.
#[must_use]
pub fn format_json_i128(value: i128) -> String {
    format!("\"{value}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_products_and_divisions_cover_the_high_limbs() {
        let product = U256::product(u128::MAX, u128::MAX);
        assert_eq!(product, U256 { hi: u128::MAX - 1, lo: 1 });
        assert_eq!(product.div_rem(U256::from_u128(u128::MAX)).unwrap(), (U256::from_u128(u128::MAX), U256::ZERO));
        let whole = U256 { hi: u128::MAX, lo: u128::MAX };
        let denominator = U256 { hi: 1u128 << 127, lo: 17 };
        assert_eq!(whole.div_rem(denominator).unwrap(), (U256::ONE, whole.wrapping_sub(denominator)));
        assert_eq!(whole.div_rem(whole).unwrap(), (U256::ONE, U256::ZERO));
        assert_eq!(U256::ZERO.div_rem(U256::ZERO), Err(ExactError::DivisionByZero));
    }

    #[test]
    fn wide_division_matches_native_arithmetic_on_bounded_random_values() {
        let mut state = 0xd3c8_69a5_0174_42bdu64;
        for _ in 0..10_000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let a = u128::from(state);
            state = state.rotate_left(23).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let b = u128::from(state);
            let product = a * b;
            let divisor = u128::from(state.rotate_right(19)) + 1;
            assert_eq!(U256::product(a, b), U256::from_u128(product));
            let (q, r) = U256::from_u128(product).div_rem(U256::from_u128(divisor)).unwrap();
            assert_eq!((q.lo, r.lo), (product / divisor, product % divisor));
            let widened = U256::product(a | (1u128 << 100), b | (1u128 << 119));
            let (q, r) = widened.div_rem(U256::from_u128(a | (1u128 << 100))).unwrap();
            assert_eq!(q, U256::from_u128(b | (1u128 << 119)));
            assert_eq!(r, U256::ZERO);
        }
    }
}
