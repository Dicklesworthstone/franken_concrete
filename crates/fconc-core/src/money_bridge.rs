//! UA-FDIS-3. One receipt per amount. No implicit FX, rebasing, default law or rounding twice.
//! The receiver supplies independent expectations. Keep the receipt alongside the native value.

pub mod adapter;

#[cfg(test)]
mod tests;

/// Number of scale-six quanta in a scale-two minor unit for every admitted currency.
pub const STEP: i128 = 10_000;

/// The version covers the direction, scales and tie rule. There is deliberately no default.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rule {
    /// Whole cents to quanta, exact or refused.
    ExactV1,
    /// Concrete half-even settlement or explicitly selected historical replay.
    EvenV1,
    /// New Distributor settlement, nearest with ties away from zero.
    HalfAwayV1,
}

/// Refusals at the exchange boundary. Callers must not retry with a different rule.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Currency outside the versioned intersection.
    Currency,
    /// Unstated or invalid price metadata.
    Price,
    /// A well-formed source disagrees with the contract.
    Mismatch,
    /// An incompatible rule or direction.
    Rule,
    /// Malformed, noncanonical, misbound or arithmetically inconsistent evidence.
    Receipt,
    /// An integer result is outside the signed 128-bit domain.
    Overflow,
    /// The native unit definition is missing or incompatible.
    Unit,
}

/// Validated terms. None for the deflator explicitly denotes nominal prices.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Price {
    currency: String,
    year: u16,
    deflator: Option<String>,
    basis: String,
}

impl Price {
    /// Bind the price context once, before arithmetic. Year is the base year for a real price.
    pub fn new(currency: &str, year: u16, deflator: Option<&str>, basis: &str) -> Result<Self, Error> {
        if !matches!(currency, "USD" | "CAD" | "EUR") {
            return Err(Error::Currency);
        }
        let invalid = |s: &str| {
            s.is_empty() || s.len() > 128 || s.trim() != s || s.contains('|') || s.chars().any(char::is_control)
        };
        if year == 0 || deflator.is_some_and(invalid) {
            return Err(Error::Price);
        }
        match basis {
            "mill_net" | "fob_plant" | "fob_port" | "delivered" | "net_of_freight" | "landed" => {}
            _ => return Err(Error::Price),
        }
        Ok(Self { currency: currency.to_owned(), year, deflator: deflator.map(str::to_owned), basis: basis.to_owned() })
    }

    /// Exact ISO spelling.
    pub fn currency(&self) -> &str {
        &self.currency
    }

    /// Nominal or base year, optional real-price series, and price basis.
    pub fn terms(&self) -> (u16, Option<&str>, &str) {
        (self.year, self.deflator.as_deref(), &self.basis)
    }
}

/// Validated conversion evidence. Residual is always signed input minus settled value in quanta.
#[must_use = "persist the receipt with the amount"]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    price: Price,
    rule: Rule,
    quanta: i128,
    cents: i128,
    residual: i128,
}

impl Receipt {
    /// Expand a whole-cent amount. An exact conversion also has a receipt.
    pub fn expand(cents: i128, price: &Price) -> Result<Self, Error> {
        let quanta = cents.checked_mul(STEP).ok_or(Error::Overflow)?;
        Ok(Self { price: price.clone(), rule: Rule::ExactV1, quanta, cents, residual: 0 })
    }

    /// Settle directly from quanta, including both signed endpoints. Never take abs(input)
    /// or form the possibly out-of-range product of rounded cents and STEP.
    pub fn settle(quanta: i128, price: &Price, rule: Rule) -> Result<Self, Error> {
        if rule == Rule::ExactV1 {
            return Err(Error::Rule);
        }
        let whole = quanta.checked_div(STEP).ok_or(Error::Overflow)?;
        let part = quanta.checked_rem(STEP).ok_or(Error::Overflow)?;
        let ties_out = rule == Rule::HalfAwayV1 || (whole & 1) != 0;
        let half = STEP.unsigned_abs() / 2;
        let distance = part.unsigned_abs();
        let bump = if distance > half || (distance == half && ties_out) {
            part.signum()
        } else {
            0
        };
        let cents = whole.checked_add(bump).ok_or(Error::Overflow)?;
        let shift = bump.checked_mul(STEP).ok_or(Error::Overflow)?;
        let residual = part.checked_sub(shift).ok_or(Error::Overflow)?;
        Ok(Self { price: price.clone(), rule, quanta, cents, residual })
    }

    /// (Original or expanded quanta, whole cents, residual quanta).
    pub const fn amounts(&self) -> (i128, i128, i128) {
        (self.quanta, self.cents, self.residual)
    }

    /// Stated policy and price metadata.
    pub const fn context(&self) -> (Rule, &Price) {
        (self.rule, &self.price)
    }

    /// Canonical UTF-8 without a line ending. Embed as one string in JSON.
    pub fn wire(&self) -> String {
        let policy = match self.rule {
            Rule::ExactV1 => "2>6|exact.v1",
            Rule::EvenV1 => "6>2|midpoint_nearest_even.v1",
            Rule::HalfAwayV1 => "6>2|midpoint_away_from_zero.v1",
        };
        let (year, deflator, basis) = self.price.terms();
        let kind = match deflator {
            Some(_) => "real",
            None => "nominal",
        };
        let series = deflator.unwrap_or("");
        let code = self.price.currency();
        let (q, c, r) = self.amounts();
        format!("money.v1|{policy}|{code}|{kind}|{year}|{series}|{basis}|{q}|{c}|{r}")
    }

    /// Recompute from the source field. Exact byte equality checks all eleven fields, including
    /// signs, zero, precision, metadata and policy. This checks consistency, not authenticity.
    pub fn verify(wire: &str, price: &Price, rule: Rule) -> Result<Self, Error> {
        if wire.len() > 384 {
            return Err(Error::Receipt);
        }
        let index = if rule == Rule::ExactV1 { 9 } else { 8 };
        let source = wire.split('|').nth(index).ok_or(Error::Receipt)?;
        let input = source.parse::<i128>().map_err(|_| Error::Receipt)?;
        let receipt = match rule {
            Rule::ExactV1 => Self::expand(input, price)?,
            _ => Self::settle(input, price, rule)?,
        };
        if receipt.wire() != wire {
            return Err(Error::Receipt);
        }
        Ok(receipt)
    }
}
