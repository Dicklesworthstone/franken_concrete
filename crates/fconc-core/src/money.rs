//! Money (ADR-UNIT-01, ADR-UNIT-11): an `i128` count of 10⁻⁴ minor units with its currency, price year and price
//! basis. Two amounts combine only when all three agree (161). An amount with an unstated price year may be shown
//! and never calibrates (170). A per-ton price carries its [`TonBasis`]; an unstated one refuses 162.

use crate::refusal::RefusalCode;
use crate::units::measure::TonBasis;
use crate::units::rational::{QuantizationEvent, Rational, Resolution, mul_div, quantize_half_even};
use crate::units::{Mass, Quantity, Result, UnitError, unit};

/// Quanta per minor unit.
pub const QUANTA_PER_MINOR: i128 = 10_000;

/// An ISO 4217 currency with its minor-unit digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Currency {
    /// US dollar (2).
    Usd,
    /// Canadian dollar (2).
    Cad,
    /// Mexican peso (2).
    Mxn,
    /// Euro (2).
    Eur,
    /// Japanese yen (0).
    Jpy,
}

impl Currency {
    /// Quanta per major unit.
    #[must_use]
    pub const fn quanta_per_major(self) -> i128 {
        match self {
            Self::Jpy => QUANTA_PER_MINOR,
            Self::Usd | Self::Cad | Self::Mxn | Self::Eur => 100 * QUANTA_PER_MINOR,
        }
    }
}

/// The dollar-year of an amount.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PriceYear {
    /// Current dollars of `year`.
    Nominal {
        /// The year.
        year: u16,
    },
    /// Constant dollars of `base_year` under a named deflator.
    Real {
        /// Base year.
        base_year: u16,
        /// The deflator series.
        deflator: String,
    },
    /// The source does not say (E334); shown, never calibrated.
    Unstated,
}

/// Where in the chain a price is struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PriceBasis {
    /// Mill net.
    MillNet,
    /// FOB plant.
    FobPlant,
    /// FOB port.
    FobPort,
    /// Delivered.
    Delivered,
    /// Net of freight.
    NetOfFreight,
    /// Landed (FOB + ocean + port and storage + inland).
    Landed,
}

/// An amount of money.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Money {
    q: i128,
    /// Currency.
    pub currency: Currency,
    /// Price year.
    pub year: PriceYear,
    /// Price basis.
    pub basis: PriceBasis,
}

fn mismatch(axis: &str, a: &impl core::fmt::Debug, b: &impl core::fmt::Debug) -> UnitError {
    UnitError::new(RefusalCode::BasisMismatch, format!("money {axis}: {a:?} vs {b:?}"))
}

impl Money {
    /// `q` quanta.
    #[must_use]
    pub const fn from_quanta(q: i128, currency: Currency, year: PriceYear, basis: PriceBasis) -> Self {
        Self { q, currency, year, basis }
    }

    /// An exact number of major units (`"150"` dollars), landed only if it is a whole number of quanta.
    ///
    /// # Errors
    /// 173 when off the lattice; 172 on overflow.
    pub fn from_major(v: Rational, currency: Currency, year: PriceYear, basis: PriceBasis) -> Result<Self> {
        let x = v.checked_mul(Rational::integer(currency.quanta_per_major()))?;
        if !x.is_integer() {
            return Err(UnitError::new(RefusalCode::QuantizationUnreceipted, format!("{v} is finer than 10⁻⁴ of a minor unit")));
        }
        Ok(Self::from_quanta(x.num(), currency, year, basis))
    }

    /// The quanta.
    #[must_use]
    pub const fn quanta(&self) -> i128 {
        self.q
    }

    fn agree(&self, o: &Self) -> Result<()> {
        if self.currency != o.currency {
            return Err(mismatch("currency", &self.currency, &o.currency));
        }
        if self.year != o.year {
            return Err(mismatch("price year", &self.year, &o.year));
        }
        if self.basis != o.basis {
            return Err(mismatch("price basis", &self.basis, &o.basis));
        }
        Ok(())
    }

    /// `self + o` on one currency, year and basis.
    ///
    /// # Errors
    /// 161 on any differing axis; 172 on overflow.
    pub fn checked_add(&self, o: &Self) -> Result<Self> {
        self.agree(o)?;
        let q = self.q.checked_add(o.q).ok_or_else(|| UnitError::new(RefusalCode::QuantityOverflow, "a money sum overflows i128"))?;
        Ok(Self { q, ..self.clone() })
    }

    /// Orders two amounts on one currency, year and basis.
    ///
    /// # Errors
    /// 161 on any differing axis.
    pub fn try_cmp(&self, o: &Self) -> Result<core::cmp::Ordering> {
        self.agree(o)?;
        Ok(self.q.cmp(&o.q))
    }

    /// The amount, admitted as a calibration input.
    ///
    /// # Errors
    /// 170 for an unstated price year.
    pub fn for_calibration(&self) -> Result<&Self> {
        if self.year == PriceYear::Unstated {
            return Err(UnitError::new(RefusalCode::PriceYearUnstated, "an amount with no stated dollar-year used to calibrate"));
        }
        Ok(self)
    }

    /// The amount in `to` at an exact `rate` (units of `to` per unit of `self.currency`), landed at `res`.
    ///
    /// # Errors
    /// 173 when off the lattice with no resolution; 172 on overflow.
    pub fn convert(&self, to: Currency, rate: Rational, res: Option<Resolution>) -> Result<(Self, Option<QuantizationEvent>)> {
        let per = Rational::new(to.quanta_per_major(), self.currency.quanta_per_major())?;
        let x = Rational::integer(self.q).checked_mul(rate)?.checked_mul(per)?;
        land(x, res, to, self.year.clone(), self.basis)
    }
}

fn land(x: Rational, res: Option<Resolution>, c: Currency, y: PriceYear, b: PriceBasis) -> Result<(Money, Option<QuantizationEvent>)> {
    if x.is_integer() {
        return Ok((Money::from_quanta(x.num(), c, y, b), None));
    }
    let res = res.ok_or_else(|| UnitError::new(RefusalCode::QuantizationUnreceipted, format!("{x} quanta is off the lattice and no resolution is declared")))?;
    let ev = quantize_half_even(x, res)?;
    Ok((Money::from_quanta(ev.output, c, y, b), Some(ev)))
}

/// A price per ton of a stated basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PricePerTon {
    /// The price of one ton.
    pub price: Money,
    /// Which ton.
    pub ton: TonBasis,
}

impl PricePerTon {
    /// The cost of `mass` at this price: `mass × price / ton`, through a 256-bit intermediate, landed at `res`.
    ///
    /// # Errors
    /// 162 for an unstated ton; 173 when off the lattice with no resolution; 172 on overflow.
    pub fn cost(&self, mass: &Quantity<Mass>, res: Option<Resolution>) -> Result<(Money, Option<QuantizationEvent>)> {
        let ton = unit(self.ton.unit_id()?, "mass")?;
        let x = mul_div(mass.quanta(), self.price.quanta(), ton.quanta)?;
        land(x, res, self.price.currency, self.price.year.clone(), self.price.basis)
    }
}
