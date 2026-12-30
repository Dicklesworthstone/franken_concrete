//! The two-phase simplex of [`crate::solver::lp`] once more, on whole numbers of any length.
//!
//! `solver::lp` keeps every number of its tableau as a reduced pair of `i128`. Ordinary raw mixes outgrow that on the
//! way although their answers do not: five lots with three assays need some 200 bits in the tableau and 100 in the
//! answer. Here the tableau holds whole numbers over one common denominator (Bareiss 1968, Edmonds 1967). Each of
//! them is a minor of the problem's own matrix, so it stays as short as it can be, and every division comes out even.
//!
//! Both solvers choose rows and columns by the same rule, so they walk the same way to the same answer. This one is
//! asked only when the other refuses with 172. Its answer is a [`Proof`], whose numbers may have any length, and it is
//! checked against the original rows before anyone sees it, by code that knows nothing of either tableau. [`solve`]
//! gives it as a [`Certificate`] of `i128` pairs, if it fits; [`blend`] and [`blend_in_box`] give it as it is.
use crate::kernel::{KernelCtl, Never, WorkBudget};
use crate::refusal::RefusalCode;
use crate::solver::lp::rawmix::outer::OuterBox;
use crate::solver::lp::rawmix::{Assay, Blend};
use crate::solver::lp::{Certificate, DualBound, Incumbent, Program, SolveOutcome};
use crate::units::{Rational as R, Result, UnitError};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;

/// A whole number: its sign and its digits to the base 2³², the lowest first and the highest not 0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Int {
    negative: bool,
    digits: Vec<u32>,
}

fn compare(a: &[u32], b: &[u32]) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

fn sum(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (long, short) = if a.len() < b.len() { (b, a) } else { (a, b) };
    let mut carry = 0;
    let mut digits: Vec<u32> = long
        .iter()
        .enumerate()
        .map(|(at, digit)| {
            carry += u64::from(*digit) + u64::from(short.get(at).copied().unwrap_or(0));
            let low = carry as u32;
            carry >>= 32;
            low
        })
        .collect();
    digits.push(carry as u32);
    digits
}

/// `a - b` for `a` not below `b`.
fn difference(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut borrow = 0;
    a.iter()
        .enumerate()
        .map(|(at, digit)| {
            let taken = u64::from(b.get(at).copied().unwrap_or(0)) + borrow;
            let digit = u64::from(*digit);
            borrow = u64::from(digit < taken);
            (digit + (borrow << 32) - taken) as u32
        })
        .collect()
}

fn trailing_zeros(digits: &[u32]) -> usize {
    let whole = digits.iter().take_while(|digit| **digit == 0).count();
    whole * 32 + digits.get(whole).map_or(0, |digit| digit.trailing_zeros() as usize)
}

/// The digits without their lowest `bits` bits.
fn shifted(digits: &[u32], bits: usize) -> Vec<u32> {
    let rest = digits.get(bits / 32..).unwrap_or_default();
    let within = bits % 32;
    let mut out: Vec<u32> = rest
        .iter()
        .enumerate()
        .map(|(at, digit)| {
            let above = u64::from(rest.get(at + 1).copied().unwrap_or(0)) << 32;
            ((above | u64::from(*digit)) >> within) as u32
        })
        .collect();
    trim(&mut out);
    out
}

fn trim(digits: &mut Vec<u32>) {
    while digits.last() == Some(&0) {
        digits.pop();
    }
}

impl Int {
    fn new(value: i128) -> Self {
        let mut rest = value.unsigned_abs();
        let mut digits = Vec::new();
        while rest != 0 {
            digits.push(rest as u32);
            rest >>= 32;
        }
        Self { negative: value < 0, digits }
    }

    fn of(negative: bool, mut digits: Vec<u32>) -> Self {
        trim(&mut digits);
        Self { negative: negative && !digits.is_empty(), digits }
    }

    fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    fn is_positive(&self) -> bool {
        !self.negative && !self.is_zero()
    }

    fn negated(self) -> Self {
        Self::of(!self.negative, self.digits)
    }

    fn minus(&self, other: &Self) -> Self {
        if self.negative != other.negative {
            return Self::of(self.negative, sum(&self.digits, &other.digits));
        }
        match compare(&self.digits, &other.digits) {
            Ordering::Less => Self::of(!self.negative, difference(&other.digits, &self.digits)),
            _ => Self::of(self.negative, difference(&self.digits, &other.digits)),
        }
    }

    fn times(&self, other: &Self) -> Self {
        let mut digits = vec![0u32; self.digits.len() + other.digits.len()];
        for (at, a) in self.digits.iter().enumerate() {
            let mut carry = 0;
            for (place, b) in digits[at..].iter_mut().zip(other.digits.iter().chain(std::iter::once(&0))) {
                carry += u64::from(*a) * u64::from(*b) + u64::from(*place);
                *place = carry as u32;
                carry >>= 32;
            }
        }
        Self::of(self.negative != other.negative, digits)
    }

    /// The quotient by a divisor that leaves no remainder, from the lowest digit up. A remainder would give a wrong
    /// number and not an error; [`verify`] stands between that and any answer.
    fn over(&self, divisor: &Self) -> Self {
        let zeros = trailing_zeros(&divisor.digits);
        let mut rest = shifted(&self.digits, zeros);
        let by = shifted(&divisor.digits, zeros);
        let Some(&lowest) = by.first() else { return Self::default() };
        // The inverse of an odd number modulo 2³². It is its own inverse in three bits; each round doubles them.
        let mut inverse = lowest;
        for _ in 0..4 {
            inverse = inverse.wrapping_mul(2u32.wrapping_sub(lowest.wrapping_mul(inverse)));
        }
        let mut quotient = vec![0u32; (rest.len() + 1).saturating_sub(by.len())];
        for (at, place) in quotient.iter_mut().enumerate() {
            let digit = rest[at].wrapping_mul(inverse);
            *place = digit;
            let mut carry = 0;
            for (target, factor) in rest[at..].iter_mut().zip(by.iter().chain(std::iter::repeat(&0))) {
                let product = u64::from(digit) * u64::from(*factor) + carry;
                let (left, borrow) = target.overflowing_sub(product as u32);
                *target = left;
                carry = (product >> 32) + u64::from(borrow);
            }
        }
        Self::of(self.negative != divisor.negative, quotient)
    }

    /// The greatest common divisor of two numbers, by halving and subtracting.
    fn common(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::of(false, if self.is_zero() { other.digits.clone() } else { self.digits.clone() });
        }
        let (zeros, others) = (trailing_zeros(&self.digits), trailing_zeros(&other.digits));
        let (mut a, mut b) = (shifted(&self.digits, zeros), shifted(&other.digits, others));
        while !b.is_empty() {
            b = shifted(&b, trailing_zeros(&b));
            if compare(&a, &b) == Ordering::Greater {
                std::mem::swap(&mut a, &mut b);
            }
            b = difference(&b, &a);
            trim(&mut b);
        }
        let twos = zeros.min(others);
        let mut power = vec![0; twos / 32 + 1];
        power[twos / 32] = 1 << (twos % 32);
        Self::of(false, a).times(&Self::of(false, power))
    }

    /// The number that these decimal digits write, if they write it in the one way that is allowed.
    fn read(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('-').unwrap_or(text);
        let written = digits.bytes().all(|byte| byte.is_ascii_digit());
        if !written || digits.is_empty() || (digits.starts_with('0') && text != "0") {
            return None;
        }
        let mut value = Self::default();
        for part in digits.as_bytes().chunks(9) {
            let own = part.iter().fold(0, |all, byte| all * 10 + i128::from(byte - b'0'));
            let place = Self::new(10i128.pow(u32::try_from(part.len()).ok()?));
            value = value.times(&place).minus(&Self::new(-own));
        }
        Some(Self::of(text.starts_with('-'), value.digits))
    }

    fn to_i128(&self) -> Option<i128> {
        if self.digits.len() > 4 {
            return None;
        }
        let size = self.digits.iter().rev().fold(0u128, |all, digit| (all << 32) | u128::from(*digit));
        i128::try_from(size).ok().map(|size| if self.negative { -size } else { size })
    }
}

impl fmt::Display for Int {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut digits = self.digits.clone();
        // Nine decimal digits each, the lowest first.
        let mut parts = Vec::new();
        while !digits.is_empty() {
            let mut rest = 0;
            for digit in digits.iter_mut().rev() {
                let value = (rest << 32) | u64::from(*digit);
                *digit = (value / 1_000_000_000) as u32;
                rest = value % 1_000_000_000;
            }
            trim(&mut digits);
            parts.push(rest);
        }
        let first = parts.pop().unwrap_or(0);
        write!(out, "{}{first}", if self.negative { "-" } else { "" })?;
        parts.iter().rev().try_for_each(|part| write!(out, "{part:09}"))
    }
}

/// The most digits that [`Long::read`] takes for each part of a fraction.
pub const MOST_DIGITS: usize = 1_000;

/// A fraction in lowest terms. Its two whole numbers may have any length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Long {
    num: Int,
    den: Int,
}

impl From<R> for Long {
    fn from(value: R) -> Self {
        Self { num: Int::new(value.num()), den: Int::new(value.den()) }
    }
}

impl PartialOrd for Long {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Long {
    fn cmp(&self, other: &Self) -> Ordering {
        let left = self.num.times(&other.den).minus(&other.num.times(&self.den));
        if left.is_zero() {
            Ordering::Equal
        } else if left.negative {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    }
}

impl Long {
    /// `num / den`, for a `den` above 0.
    pub(crate) fn ratio(num: i128, den: i128) -> Self {
        Self::new(&Int::new(num), &Int::new(den))
    }

    /// `num / den`, for a `den` above 0.
    fn new(num: &Int, den: &Int) -> Self {
        let divisor = num.common(den);
        Self { num: num.over(&divisor), den: den.over(&divisor) }
    }

    /// The number as two `i128`.
    ///
    /// # Errors
    /// 172 if it does not fit.
    pub fn short(&self) -> Result<R> {
        let fitted = self.num.to_i128().zip(self.den.to_i128());
        let (num, den) = fitted.ok_or_else(|| {
            UnitError::new(
                RefusalCode::QuantityOverflow,
                "the exact answer itself needs numbers of more than 38 digits; round the input to fewer digits",
            )
        })?;
        R::new(num, den)
    }

    /// The fraction of these two whole numbers in decimal digits, as [`Long::digits`] writes them.
    ///
    /// # Errors
    /// 175 if a number is not written in the one way that is allowed, if the denominator is not above 0 or if the
    /// fraction can be reduced, and 172 beyond [`MOST_DIGITS`].
    pub fn read(numerator: &str, denominator: &str) -> Result<Self> {
        if numerator.len().max(denominator.len()) > MOST_DIGITS {
            return Err(UnitError::new(RefusalCode::QuantityOverflow, "a number has more than 1,000 digits"));
        }
        Int::read(numerator)
            .zip(Int::read(denominator).filter(Int::is_positive))
            .map(|(num, den)| Self { num, den })
            .filter(|value| Self::new(&value.num, &value.den) == *value)
            .ok_or_else(|| {
                UnitError::new(
                    RefusalCode::NonCanonicalExactInteger,
                    "a fraction needs two whole numbers in plain digits, in lowest terms and with a denominator above 0",
                )
            })
    }

    /// Whether the number is below 0.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.num.negative
    }

    /// The numerator, which carries the sign, and the denominator in decimal digits.
    #[must_use]
    pub fn digits(&self) -> (String, String) {
        (self.num.to_string(), self.den.to_string())
    }

    /// The whole number nearest to this one times 10 to the power of `places`; half goes away from 0.
    fn scaled(&self, places: usize) -> Int {
        let ten = Int::new(10);
        let unit = (0..places).fold(Int::new(1), |unit, _| unit.times(&ten));
        // The whole part of (2 x |value| x unit + 1) / 2, found bit by bit.
        let below = self.den.times(&Int::new(2));
        let above = Int::of(false, sum(&self.num.times(&unit).times(&Int::new(2)).digits, &self.den.digits));
        let mut found = Int::default();
        for bit in (0..32 * ((above.digits.len() + 2).saturating_sub(below.digits.len()))).rev() {
            let mut next = found.digits.clone();
            next.resize(next.len().max(bit / 32 + 1), 0);
            next[bit / 32] |= 1 << (bit % 32);
            let next = Int::of(false, next);
            if compare(&below.times(&next).digits, &above.digits) != Ordering::Greater {
                found = next;
            }
        }
        Int::of(self.num.negative, found.digits)
    }

    /// The number times 10 to the power of `places`, rounded as [`Long::decimal`] does. None if it does not fit.
    pub(crate) fn rounded(&self, places: usize) -> Option<i128> {
        self.scaled(places).to_i128()
    }

    /// The number to so many decimals; half goes away from 0.
    #[must_use]
    pub fn decimal(&self, places: usize) -> String {
        let found = self.scaled(places);
        let sign = if found.negative { "-" } else { "" };
        let digits = format!("{:0>width$}", Int::of(false, found.digits).to_string(), width = places + 1);
        let (whole, part) = digits.split_at(digits.len() - places);
        if places == 0 { format!("{sign}{whole}") } else { format!("{sign}{whole}.{part}") }
    }

    pub(crate) fn negated(&self) -> Self {
        Self { num: self.num.clone().negated(), den: self.den.clone() }
    }

    pub(crate) fn times(&self, other: &Self) -> Self {
        Self::new(&self.num.times(&other.num), &self.den.times(&other.den))
    }

    pub(crate) fn minus(&self, other: &Self) -> Self {
        self.plus(&other.negated())
    }

    pub(crate) fn plus(&self, other: &Self) -> Self {
        let num = self.num.times(&other.den).minus(&other.num.times(&self.den).negated());
        Self::new(&num, &self.den.times(&other.den))
    }

    /// The quotient by a number above 0.
    pub(crate) fn over(&self, other: &Self) -> Result<Self> {
        if !other.num.is_positive() {
            return Err(rejected("a ratio has nothing to be divided by"));
        }
        Ok(Self::new(&self.num.times(&other.den), &self.den.times(&other.num)))
    }
}

/// What a [`Certificate`] says, in numbers of any length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Proof {
    /// A feasible point and multipliers that give the same total.
    Optimal {
        /// The decision values in the caller's order.
        point: Vec<Long>,
        /// Nonnegative multipliers, one for each row.
        weights: Vec<Long>,
        /// The least cost.
        cost: Long,
    },
    /// Multipliers under which the rows contradict each other.
    Infeasible {
        /// Nonnegative multipliers, one for each row.
        weights: Vec<Long>,
    },
    /// A feasible point and a direction in which the cost falls without end.
    Unbounded {
        /// The decision values in the caller's order.
        point: Vec<Long>,
        /// A direction that leaves no row.
        direction: Vec<Long>,
    },
}

fn long(values: &[R]) -> Vec<Long> {
    values.iter().map(|value| Long::from(*value)).collect()
}

impl From<&Certificate> for Proof {
    fn from(proof: &Certificate) -> Self {
        match proof {
            Certificate::Optimal { point, weights, cost } => {
                Self::Optimal { point: long(point), weights: long(weights), cost: Long::from(*cost) }
            }
            Certificate::Infeasible { weights } => Self::Infeasible { weights: long(weights) },
            Certificate::Unbounded { point, direction } => {
                Self::Unbounded { point: long(point), direction: long(direction) }
            }
        }
    }
}

impl Proof {
    /// The proof in pairs of `i128`.
    ///
    /// # Errors
    /// 172 if a number of it does not fit.
    pub fn short(&self) -> Result<Certificate> {
        let short = |values: &[Long]| values.iter().map(Long::short).collect::<Result<Vec<_>>>();
        Ok(match self {
            Self::Optimal { point, weights, cost } => {
                Certificate::Optimal { point: short(point)?, weights: short(weights)?, cost: cost.short()? }
            }
            Self::Infeasible { weights } => Certificate::Infeasible { weights: short(weights)? },
            Self::Unbounded { point, direction } => {
                Certificate::Unbounded { point: short(point)?, direction: short(direction)? }
            }
        })
    }
}

/// The values as whole numbers over their least common denominator.
fn over_one_denominator(values: &[R]) -> (Vec<Int>, Int) {
    let mut all = Int::new(1);
    for value in values.iter().filter(|value| value.den() != 1) {
        let den = Int::new(value.den());
        all = all.times(&den.over(&all.common(&den)));
    }
    let whole = values.iter().map(|value| Int::new(value.num()).times(&all.over(&Int::new(value.den())))).collect();
    (whole, all)
}

fn exhausted() -> UnitError {
    UnitError::new(RefusalCode::SolveBudgetExhausted, "pivot budget exhausted before a terminal certificate")
}

fn rejected(why: &str) -> UnitError {
    UnitError::new(RefusalCode::CertificateRejected, why)
}

/// Every entry is a whole number over `denominator`, which is above 0. The last column is the right-hand side.
struct Table<'a> {
    rows: Vec<Vec<Int>>,
    basis: Vec<usize>,
    reduced: Vec<Int>,
    denominator: Int,
    ctl: &'a KernelCtl<'a>,
}

impl Table<'_> {
    /// Begin a phase: the reduced costs of all columns for the present basis.
    fn price(&mut self, cost: &[Int]) {
        let used: Vec<_> = self.rows.iter().zip(&self.basis).filter(|(_, basic)| !cost[**basic].is_zero()).collect();
        let reduced = cost.iter().enumerate().map(|(column, own)| {
            used.iter()
                .fold(own.times(&self.denominator), |left, (row, basic)| left.minus(&cost[**basic].times(&row[column])))
        });
        self.reduced = reduced.collect();
    }

    fn pivot(&mut self, row: usize, column: usize) -> Result<()> {
        self.ctl.step().map_err(|_| exhausted())?;
        let pivot_row = self.rows[row].clone();
        let pivot = pivot_row[column].clone();
        let denominator = std::mem::replace(&mut self.denominator, pivot.clone());
        let others = self.rows.iter_mut().enumerate().filter(|(at, _)| *at != row).map(|(_, other)| other);
        for other in others.chain(std::iter::once(&mut self.reduced)) {
            let scale = other[column].clone();
            for (value, above) in other.iter_mut().zip(&pivot_row) {
                *value = value.times(&pivot).minus(&scale.times(above)).over(&denominator);
            }
        }
        // Only the removal of artificial variables can meet a negative pivot.
        if pivot.negative {
            self.denominator = pivot.negated();
            for value in self.rows.iter_mut().flatten().chain(&mut self.reduced) {
                *value = std::mem::take(value).negated();
            }
        }
        self.basis[row] = column;
        Ok(())
    }

    /// Bland's rule, as in `solver::lp`: the first column that lowers the cost enters, and of the rows that bind first
    /// the one with the lowest basic variable leaves. A column that no row stops is returned: a ray.
    fn minimize(&mut self, admitted: usize) -> Result<Option<usize>> {
        loop {
            let Some(column) = (0..admitted).find(|&column| self.reduced[column].negative) else { return Ok(None) };
            let mut leaving: Option<usize> = None;
            for (at, row) in self.rows.iter().enumerate().filter(|(_, row)| row[column].is_positive()) {
                let sooner = leaving.is_none_or(|best| {
                    let other = &self.rows[best];
                    let end = row.len() - 1;
                    let gap = row[end].times(&other[column]).minus(&other[end].times(&row[column]));
                    gap.negative || (gap.is_zero() && self.basis[at] < self.basis[best])
                });
                if sooner {
                    leaving = Some(at);
                }
            }
            let Some(row) = leaving else { return Ok(Some(column)) };
            self.pivot(row, column)?;
        }
    }

    fn point(&self, variables: usize) -> Vec<Long> {
        let mut point = vec![Long::from(R::ZERO); variables];
        for (row, &basic) in self.rows.iter().zip(&self.basis) {
            if let (Some(value), Some(end)) = (point.get_mut(basic), row.last()) {
                *value = Long::new(end, &self.denominator);
            }
        }
        point
    }
}

/// The present point if it is a feasible one, with a bound where the costs give one by themselves.
fn interrupted<T>(program: &Program, table: &Table<'_>, bound: Option<DualBound>) -> Result<SolveOutcome<T>> {
    // A point on the way may be too long for `i128` though the last one is not: then there is nothing to show yet.
    let point = table.point(program.cost.len()).iter().map(Long::short).collect::<Result<Vec<_>>>();
    let point = point.map_err(|_| exhausted())?;
    match program.inspect(&point) {
        Ok(audit) if audit.feasible => {
            Ok(SolveOutcome::Budget(Incumbent { point, cost: audit.objective, lower_bound: bound }))
        }
        _ => Err(exhausted()),
    }
}

/// A budget of pivots, and nobody who stops it earlier.
fn pivots(most: u32) -> KernelCtl<'static> {
    KernelCtl::new(WorkBudget::steps(most.into()), &Never)
}

/// Solve by whole numbers alone, without asking `solver::lp` first.
///
/// # Errors
/// As [`solve_long`]; 172 when the answer itself does not fit two `i128`.
pub fn solve_wide(program: &Program, max_pivots: u32) -> Result<SolveOutcome<Certificate>> {
    match solve_long(program, &pivots(max_pivots))? {
        SolveOutcome::Budget(incumbent) => Ok(SolveOutcome::Budget(incumbent)),
        SolveOutcome::Complete(proof) => {
            let proof = proof.short()?;
            verify(program, &proof)?;
            Ok(SolveOutcome::Complete(proof))
        }
    }
}

/// Solve by whole numbers alone, and give the answer at whatever length it has. A step of `ctl` is a pivot. Stopped
/// by either of its limits, it shows the feasible point that it has.
///
/// # Errors
/// 455 for a malformed program, 451 when it is stopped before a feasible point, and 453 when the answer does not
/// verify against the original rows.
pub fn solve_long(program: &Program, ctl: &KernelCtl<'_>) -> Result<SolveOutcome<Proof>> {
    // This also checks the program's shape. It is a bound of 0 if no cost is negative, and none otherwise.
    let bound = program.verified_lower_bound(vec![R::ZERO; program.rows.len()])?;
    let (n, m) = (program.cost.len(), program.rows.len());
    let slack_end = n + m;
    let width = slack_end + program.rows.iter().filter(|row| row.limit < R::ZERO).count();
    let mut table = Table {
        rows: Vec::with_capacity(m),
        basis: Vec::with_capacity(m),
        reduced: Vec::new(),
        denominator: Int::new(1),
        ctl,
    };
    // Row `i` times `scales[i]` is whole. Its slack and its artificial variable are then counted in finer units.
    let mut scales = Vec::with_capacity(m);
    let mut artificial_scales = Vec::new();
    for (i, row) in program.rows.iter().enumerate() {
        let (whole, scale) = over_one_denominator(&[&row.a[..], &[row.limit][..]].concat());
        let mut entries = vec![Int::default(); width + 1];
        for (at, value) in whole.into_iter().enumerate() {
            entries[if at == n { width } else { at }] = value;
        }
        entries[n + i] = Int::new(1);
        if row.limit < R::ZERO {
            entries = entries.into_iter().map(Int::negated).collect();
            let artificial = slack_end + artificial_scales.len();
            entries[artificial] = Int::new(1);
            table.basis.push(artificial);
            artificial_scales.push(scale.clone());
        } else {
            table.basis.push(n + i);
        }
        table.rows.push(entries);
        scales.push(scale);
    }
    // Multipliers on the original rows, from the reduced costs of the slacks and the unit of the costs.
    let weights = |table: &Table<'_>, unit: &Int| -> Vec<Long> {
        let below = table.denominator.times(unit);
        let reduced = table.reduced[n..slack_end].iter().zip(&scales);
        reduced.map(|(value, scale)| Long::new(&value.times(scale), &below)).collect()
    };
    let checked = |proof: Proof| {
        if proven(program, &proof) { Ok(SolveOutcome::Complete(proof)) } else { Err(rejected(UNPROVEN)) }
    };
    if width > slack_end {
        // The original artificials all cost 1, so one that is counted `s` times finer costs 1/s.
        let unit = artificial_scales.iter().fold(Int::new(1), |all, s| all.times(&s.over(&all.common(s))));
        let mut cost = vec![Int::default(); width + 1];
        for (own, scale) in cost[slack_end..width].iter_mut().zip(&artificial_scales) {
            *own = unit.over(scale);
        }
        table.price(&cost);
        match table.minimize(width) {
            Err(_) => return interrupted(program, &table, bound),
            Ok(Some(_)) => return Err(rejected("negative unbounded artificial objective")),
            Ok(None) => {}
        }
        let mut basic = table.rows.iter().zip(&table.basis);
        if basic.any(|(row, &basic)| basic >= slack_end && row[width].is_positive()) {
            return checked(Proof::Infeasible { weights: weights(&table, &unit) });
        }
        for i in 0..m {
            if table.basis[i] >= slack_end {
                let column = (0..slack_end)
                    .find(|&column| !table.rows[i][column].is_zero())
                    .ok_or_else(|| rejected("dependent slack basis"))?;
                if table.pivot(i, column).is_err() {
                    return interrupted(program, &table, bound);
                }
            }
        }
    }
    let (mut cost, unit) = over_one_denominator(&program.cost);
    cost.resize(width + 1, Int::default());
    table.price(&cost);
    let ray = match table.minimize(slack_end) {
        Err(_) => return interrupted(program, &table, bound),
        Ok(ray) => ray,
    };
    let point = table.point(n);
    checked(if let Some(column) = ray {
        let mut direction = vec![Long::from(R::ZERO); n];
        let mut finer = &Int::new(1);
        if column < n {
            direction[column] = Long::from(R::ONE);
        } else {
            finer = &scales[column - n];
        }
        for (row, &basic) in table.rows.iter().zip(&table.basis) {
            if let Some(step) = direction.get_mut(basic) {
                *step = Long::new(&row[column].times(finer).negated(), &table.denominator);
            }
        }
        Proof::Unbounded { point, direction }
    } else {
        let total = table.reduced[width].clone().negated();
        let cost = Long::new(&total, &table.denominator.times(&unit));
        Proof::Optimal { point, weights: weights(&table, &unit), cost }
    })
}

const UNPROVEN: &str = "certificate does not verify against original program";

/// `start` less the products of the pairs: the numerator over some denominator above 0, so its sign is right.
fn less<'a>(start: &Long, pairs: impl Iterator<Item = (&'a Long, &'a Long)>) -> Int {
    let (mut num, mut den) = (start.num.clone(), start.den.clone());
    for (a, b) in pairs.filter(|(a, b)| !a.num.is_zero() && !b.num.is_zero()) {
        let below = a.den.times(&b.den);
        num = num.times(&below).minus(&a.num.times(&b.num).times(&den));
        den = den.times(&below);
    }
    num
}

/// The conditions of `Program::verify` in numbers of any length, for a program of sound shape.
fn proven(program: &Program, proof: &Proof) -> bool {
    let zero = Long::from(R::ZERO);
    let costs = long(&program.cost);
    let rows: Vec<_> = program.rows.iter().map(|row| long(&row.a)).collect();
    let limits: Vec<_> = program.rows.iter().map(|row| Long::from(row.limit)).collect();
    let nonnegative =
        |values: &[Long], count: usize| values.len() == count && values.iter().all(|value| !value.num.negative);
    // A point uses no more of a row than its limit, and a direction no more than 0.
    let kept = |point: &[Long], level: bool| {
        nonnegative(point, costs.len())
            && rows
                .iter()
                .zip(&limits)
                .all(|(row, limit)| !less(if level { &zero } else { limit }, row.iter().zip(point)).negative)
    };
    // The multipliers price no variable above its cost.
    let priced = |weights: &[Long], own: bool| {
        nonnegative(weights, rows.len())
            && costs.iter().enumerate().all(|(at, cost)| {
                let start = if own { cost.negated() } else { zero.clone() };
                !less(&start, weights.iter().zip(rows.iter().map(|row| &row[at]))).is_positive()
            })
    };
    match proof {
        Proof::Optimal { point, weights, cost } => {
            kept(point, false)
                && priced(weights, true)
                && less(cost, point.iter().zip(&costs)).is_zero()
                && less(&cost.negated(), weights.iter().zip(&limits)).is_zero()
        }
        Proof::Infeasible { weights } => {
            priced(weights, false) && less(&zero, weights.iter().zip(&limits)).is_positive()
        }
        Proof::Unbounded { point, direction } => {
            kept(point, false) && kept(direction, true) && less(&zero, direction.iter().zip(&costs)).is_positive()
        }
    }
}

/// `Program::verify`, and the same conditions in numbers of any length where that refuses with 172.
///
/// # Errors
/// 455 for a malformed program and 453 for a proof that does not hold.
pub fn verify(program: &Program, proof: &Certificate) -> Result<()> {
    let checked = program.verify(proof);
    if outgrown(&checked) { verify_long(program, &Proof::from(proof)) } else { checked }
}

/// The conditions of `Program::verify` for a proof of any length.
///
/// # Errors
/// 455 for a malformed program and 453 for a proof that does not hold.
pub fn verify_long(program: &Program, proof: &Proof) -> Result<()> {
    program.verified_lower_bound(vec![R::ZERO; program.rows.len()])?;
    if proven(program, proof) { Ok(()) } else { Err(rejected(UNPROVEN)) }
}

/// What a point leaves of each row, below 0 where it breaks the row, and what it costs.
///
/// # Errors
/// 455 for a malformed program or a point of another size.
pub fn inspect(program: &Program, point: &[Long]) -> Result<(Vec<Long>, Long)> {
    program.verified_lower_bound(vec![R::ZERO; program.rows.len()])?;
    if point.len() != program.cost.len() {
        return Err(UnitError::new(RefusalCode::SolverInputRefused, "the point has another size than the program"));
    }
    let total = |values: &[R]| {
        let used = values.iter().zip(point).filter(|(value, _)| **value != R::ZERO);
        used.fold(Long::from(R::ZERO), |all, (value, own)| all.plus(&own.times(&Long::from(*value))))
    };
    let left = program.rows.iter().map(|row| Long::from(row.limit).plus(&total(&row.a).negated())).collect();
    Ok((left, total(&program.cost)))
}

fn outgrown<T>(outcome: &Result<T>) -> bool {
    outcome.as_ref().is_err_and(|error| error.code == RefusalCode::QuantityOverflow)
}

/// Solve by `solver::lp`, and by whole numbers of any length where that refuses with 172.
///
/// # Errors
/// As [`solve_wide`].
pub fn solve(program: &Program, max_pivots: u32) -> Result<SolveOutcome<Certificate>> {
    let outcome = program.solve_with_budget(max_pivots);
    if outgrown(&outcome) { solve_wide(program, max_pivots) } else { outcome }
}

/// Numerator and denominator of the lime saturation (100 C over 2.8 S + 1.18 A + 0.65 F), silica and alumina ratios.
fn ratios(assay: Assay) -> Result<[(R, R); 3]> {
    let lime_taken = assay
        .sio2
        .checked_mul(R::new(28, 10)?)?
        .checked_add(assay.al2o3.checked_mul(R::new(118, 100)?)?)?
        .checked_add(assay.fe2o3.checked_mul(R::new(65, 100)?)?)?;
    Ok([
        (assay.cao.checked_mul(R::integer(100))?, lime_taken),
        (assay.sio2, assay.al2o3.checked_add(assay.fe2o3)?),
        (assay.al2o3, assay.fe2o3),
    ])
}

/// What a blend of the lots has of the numerators and denominators, one assay for each lot in order.
fn blended(assays: &[Assay], point: &[Long]) -> Result<[(Long, Long); 3]> {
    let nothing = || (Long::from(R::ZERO), Long::from(R::ZERO));
    let mut all = [nothing(), nothing(), nothing()];
    for (assay, draw) in assays.iter().zip(point) {
        for (total, (num, den)) in all.iter_mut().zip(ratios(*assay)?) {
            *total = (total.0.plus(&draw.times(&num.into())), total.1.plus(&draw.times(&den.into())));
        }
    }
    Ok(all)
}

/// No blend costs less than the cheapest lots that make up the tonnes, chemistry aside: the bound of `solver::lp`.
fn stock_bound(blend: &Blend, program: &Program) -> Result<DualBound> {
    let mut lots: Vec<_> = blend.lots.iter().collect();
    lots.sort_by_key(|lot| lot.cost);
    let mut missing = blend.tonnes;
    let mut price = None;
    for lot in lots {
        if lot.tonnes >= missing {
            price = Some(lot.cost);
            break;
        }
        missing = missing.checked_sub(lot.tonnes)?;
    }
    let price = price.ok_or_else(|| rejected("incumbent exceeds stock"))?;
    // The rows of a blend begin with the tonnes from above, the tonnes from below and the stock of each lot.
    let mut weights = vec![R::ZERO; program.rows.len()];
    weights[1] = price;
    for (weight, lot) in weights[2..].iter_mut().zip(&blend.lots).filter(|(_, lot)| lot.cost < price) {
        *weight = price.checked_sub(lot.cost)?;
    }
    program.verified_lower_bound(weights)?.ok_or_else(|| rejected("raw-mix stock lower bound did not verify"))
}

fn assay_of<'a, T>(assays: &'a BTreeMap<String, T>, lot: &str) -> Result<&'a T> {
    assays
        .get(lot)
        .ok_or_else(|| UnitError::new(RefusalCode::SolverInputRefused, "assay lot identity does not match stock"))
}

/// The cheapest blend for a finite set of assays, proved, and what it holds of each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blended {
    /// The names of the rows, in the order of the multipliers.
    pub rows: Vec<String>,
    /// The answer and its proof.
    pub proof: Proof,
    /// For each member the lime saturation, silica and alumina ratio, each with its denominator in percent.
    pub checks: Vec<[(Long, Long); 3]>,
}

/// The least and the most that one ratio of a blend can be within an [`OuterBox`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    /// The ratio at its lower face.
    pub minimum: Long,
    /// The ratio at its upper face.
    pub maximum: Long,
    /// The least denominator, in percent.
    pub min_denominator_pct: Long,
}

/// The cheapest blend for every assay in a box, proved, and what it holds at the box's faces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Boxed {
    /// The names of the rows, in the order of the multipliers.
    pub rows: Vec<String>,
    /// The answer and its proof.
    pub proof: Proof,
    /// The three ratios, if there is a blend.
    pub checks: Option<[Face; 3]>,
}

/// The cheapest blend for a finite set of assays, as `Blend::solve_with_budget`, but not stopped by long numbers.
///
/// # Errors
/// As `Blend::solve_with_budget`, but 172 only for an input that does not fit by itself.
pub fn blend(blend: &Blend, max_pivots: u32) -> Result<SolveOutcome<Blended>> {
    let outcome = blend.solve_with_budget(max_pivots);
    if outgrown(&outcome) {
        return blend_wide(blend, max_pivots);
    }
    Ok(match outcome? {
        SolveOutcome::Budget(incumbent) => SolveOutcome::Budget(incumbent),
        SolveOutcome::Complete(solved) => {
            let long = |member: [(R, R); 3]| member.map(|(value, below)| (value.into(), below.into()));
            let checks = solved.checks.into_iter().map(long).collect();
            SolveOutcome::Complete(Blended { rows: solved.rows, proof: Proof::from(&solved.certificate), checks })
        }
    })
}

/// The proof, or the point at which the pivots ran out, with the bound that the stocks alone give.
fn long_or_stopped(blend: &Blend, program: &Program, max_pivots: u32) -> Result<SolveOutcome<Proof>> {
    Ok(match solve_long(program, &pivots(max_pivots))? {
        SolveOutcome::Budget(point) => {
            SolveOutcome::Budget(Incumbent { lower_bound: Some(stock_bound(blend, program)?), ..point })
        }
        complete => complete,
    })
}

fn blend_wide(blend: &Blend, max_pivots: u32) -> Result<SolveOutcome<Blended>> {
    let (rows, program) = blend.constraints()?;
    let proof = match long_or_stopped(blend, &program, max_pivots)? {
        SolveOutcome::Complete(proof) => proof,
        SolveOutcome::Budget(incumbent) => return Ok(SolveOutcome::Budget(incumbent)),
    };
    let mut checks = Vec::new();
    if let Proof::Optimal { point, .. } = &proof {
        let tonnes = Long::from(blend.tonnes);
        for member in &blend.members {
            let assays: Result<Vec<_>> =
                blend.lots.iter().map(|lot| assay_of(&member.assays, &lot.id).copied()).collect();
            let mut values = blended(&assays?, point)?;
            for value in &mut values {
                *value = (value.0.over(&value.1)?, value.1.over(&tonnes)?);
            }
            checks.push(values);
        }
    }
    Ok(SolveOutcome::Complete(Blended { rows, proof, checks }))
}

/// The cheapest blend for every assay in a box, as `Blend::solve_outer_with_budget`, but not stopped by long numbers.
///
/// # Errors
/// As `Blend::solve_outer_with_budget`, but 172 only for an input that does not fit by itself.
pub fn blend_in_box(blend: &Blend, outer: &OuterBox, max_pivots: u32) -> Result<SolveOutcome<Boxed>> {
    let outcome = blend.solve_outer_with_budget(outer, max_pivots);
    if outgrown(&outcome) {
        return blend_in_box_wide(blend, outer, max_pivots);
    }
    Ok(match outcome? {
        SolveOutcome::Budget(incumbent) => SolveOutcome::Budget(incumbent),
        SolveOutcome::Complete(solved) => {
            let checks = solved.checks.map(|faces| {
                faces.map(|face| Face {
                    minimum: face.minimum.into(),
                    maximum: face.maximum.into(),
                    min_denominator_pct: face.min_denominator_pct.into(),
                })
            });
            SolveOutcome::Complete(Boxed { rows: solved.rows, proof: Proof::from(&solved.certificate), checks })
        }
    })
}

fn blend_in_box_wide(blend: &Blend, outer: &OuterBox, max_pivots: u32) -> Result<SolveOutcome<Boxed>> {
    let (rows, program) = blend.outer_constraints(outer)?;
    let proof = match long_or_stopped(blend, &program, max_pivots)? {
        SolveOutcome::Complete(proof) => proof,
        SolveOutcome::Budget(incumbent) => return Ok(SolveOutcome::Budget(incumbent)),
    };
    let mut checks = None;
    if let Proof::Optimal { point, .. } = &proof {
        let boxes = blend.lots.iter().map(|lot| assay_of(&outer.assays, &lot.id)).collect::<Result<Vec<_>>>()?;
        let lows = blended(&boxes.iter().map(|range| range.low).collect::<Vec<_>>(), point)?;
        let highs = blended(&boxes.iter().map(|range| range.high).collect::<Vec<_>>(), point)?;
        let tonnes = Long::from(blend.tonnes);
        let face = |at: usize| -> Result<Face> {
            Ok(Face {
                minimum: lows[at].0.over(&highs[at].1)?,
                maximum: highs[at].0.over(&lows[at].1)?,
                min_denominator_pct: lows[at].1.over(&tonnes)?,
            })
        };
        checks = Some([face(0)?, face(1)?, face(2)?]);
    }
    Ok(SolveOutcome::Complete(Boxed { rows, proof, checks }))
}

#[cfg(test)]
mod tests;
