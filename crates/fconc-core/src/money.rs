//! Money (ADR-UNIT-01, ADR-UNIT-11): an `i128` count of 10⁻⁴ minor units with its currency, price year and price
//! basis. Two amounts combine only when all three agree (161). An amount with an unstated price year may be shown
//! and never calibrates (170). A per-ton price carries its [`TonBasis`]; an unstated one refuses 162.

use crate::blake3::ContentHash;
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime, Interval};
use crate::units::measure::TonBasis;
use crate::units::rational::{QuantizationEvent, Rational, Resolution, mul_div, quantize_half_even};
use crate::units::{Mass, MassBasis, Material, Quantity, Result, UnitError, unit};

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
            return Err(UnitError::new(
                RefusalCode::QuantizationUnreceipted,
                format!("{v} is finer than 10⁻⁴ of a minor unit"),
            ));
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
        let q = self
            .q
            .checked_add(o.q)
            .ok_or_else(|| UnitError::new(RefusalCode::QuantityOverflow, "a money sum overflows i128"))?;
        Ok(Self { q, ..self.clone() })
    }

    /// `self - o` on one currency, year and basis, including the full signed range.
    ///
    /// # Errors
    /// 161 on any differing axis; 172 on overflow.
    pub fn checked_sub(&self, o: &Self) -> Result<Self> {
        self.agree(o)?;
        let q = self
            .q
            .checked_sub(o.q)
            .ok_or_else(|| UnitError::new(RefusalCode::QuantityOverflow, "a money difference overflows i128"))?;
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
            return Err(UnitError::new(
                RefusalCode::PriceYearUnstated,
                "an amount with no stated dollar-year used to calibrate",
            ));
        }
        Ok(self)
    }

    /// The amount in `to` at an exact `rate` (units of `to` per unit of `self.currency`), landed at `res`.
    ///
    /// This is arithmetic only; use [`FxQuote`] to require a dated, evidenced nominal-year quote.
    ///
    /// # Errors
    /// 161 for a nonpositive rate; 173 when off the lattice with no resolution; 172 on overflow.
    pub fn convert(
        &self,
        to: Currency,
        rate: Rational,
        res: Option<Resolution>,
    ) -> Result<(Self, Option<QuantizationEvent>)> {
        if rate.num() <= 0 {
            return Err(UnitError::new(RefusalCode::BasisMismatch, "an FX rate must be positive"));
        }
        let x = fx_quanta(self.q, rate, self.currency, to)?;
        land(x, res, to, self.year.clone(), self.basis)
    }
}

// Cross-cancel ALL factors before multiplying: neither (q * rate) * scale nor
// q * (rate * scale) is safe when a later factor cancels an overflowing numerator or denominator.
// The positive rate is validated by Money::convert. Unsigned magnitudes preserve i128::MIN.
fn fx_quanta(q: i128, rate: Rational, from: Currency, to: Currency) -> Result<Rational> {
    if q == 0 {
        return Ok(Rational::ZERO);
    }
    let mut numerators = [q.unsigned_abs(), rate.num().unsigned_abs(), to.quanta_per_major().unsigned_abs()];
    let mut denominators = [rate.den().unsigned_abs(), from.quanta_per_major().unsigned_abs()];
    for numerator in &mut numerators {
        for denominator in &mut denominators {
            let divisor = gcd(*numerator, *denominator);
            *numerator /= divisor;
            *denominator /= divisor;
        }
    }
    let overflow =
        || UnitError::new(RefusalCode::QuantityOverflow, "the reduced FX result does not fit i128 rational parts");
    let numerator = numerators.into_iter().try_fold(1_u128, u128::checked_mul).ok_or_else(overflow)?;
    let denominator = denominators.into_iter().try_fold(1_u128, u128::checked_mul).ok_or_else(overflow)?;
    let denominator = i128::try_from(denominator).map_err(|_| overflow())?;
    let signed = if q < 0 && numerator == i128::MIN.unsigned_abs() {
        i128::MIN
    } else {
        let magnitude = i128::try_from(numerator).map_err(|_| overflow())?;
        if q < 0 { -magnitude } else { magnitude }
    };
    Rational::new(signed, denominator)
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn land(
    x: Rational,
    res: Option<Resolution>,
    c: Currency,
    y: PriceYear,
    b: PriceBasis,
) -> Result<(Money, Option<QuantizationEvent>)> {
    if res.is_none() && x.is_integer() {
        return Ok((Money::from_quanta(x.num(), c, y, b), None));
    }
    let res = res.ok_or_else(|| {
        UnitError::new(
            RefusalCode::QuantizationUnreceipted,
            format!("{x} quanta is off the lattice and no resolution is declared"),
        )
    })?;
    let ev = quantize_half_even(x, res)?;
    Ok((Money::from_quanta(ev.output, c, y, b), Some(ev)))
}

/// An evidenced unit price pinned to the entire mass basis it can price.
///
/// Unlike the arithmetic-only [`PricePerTon`], this rejects applying a dry-material price to wet
/// material or transferring a price across material or support boundaries. Evidence is an immutable
/// content reference; source retrieval, authenticity and calibration eligibility remain with callers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialPrice {
    per_ton: PricePerTon,
    mass_basis: MassBasis,
    evidence: ContentHash,
}

impl MaterialPrice {
    /// Pins a price, stated ton, complete expected mass basis and evidence digest.
    ///
    /// # Errors
    /// 162 for unstated tons; 170 for an unstated year; 161 for an inconsistent CO₂ basis.
    pub fn new(per_ton: PricePerTon, mass_basis: MassBasis, evidence: ContentHash) -> Result<Self> {
        per_ton.ton.unit_id()?;
        per_ton.price.for_calibration()?;
        if (mass_basis.material == Material::Co2) != mass_basis.co2.is_some() {
            return Err(UnitError::new(RefusalCode::BasisMismatch, "material and CO₂ accounting basis disagree"));
        }
        if let Some(co2) = &mass_basis.co2
            && co2.denominator != crate::units::measure::Co2Denominator::FacilityYear
        {
            return Err(UnitError::new(RefusalCode::BasisMismatch, "an intensity cannot be priced as a total mass"));
        }
        Ok(Self { per_ton, mass_basis, evidence })
    }

    /// The pinned unit price.
    #[must_use]
    pub const fn per_ton(&self) -> &PricePerTon {
        &self.per_ton
    }

    /// The entire expected mass basis.
    #[must_use]
    pub const fn mass_basis(&self) -> &MassBasis {
        &self.mass_basis
    }

    /// The price evidence reference, not a claim that its source was verified.
    #[must_use]
    pub const fn evidence(&self) -> ContentHash {
        self.evidence
    }

    /// The exact cost in money quanta, with no intermediate rounding.
    ///
    /// # Errors
    /// 171 for differing support; 161 for differing material, moisture or CO₂ basis; 172 on overflow.
    pub fn cost_exact(&self, mass: &Quantity<Mass>) -> Result<Rational> {
        if self.mass_basis.support != mass.basis().support {
            return Err(UnitError::new(
                RefusalCode::SupportMismatch,
                "price and quantity have different spatial or temporal support",
            ));
        }
        if self.mass_basis != *mass.basis() {
            return Err(mismatch("material price mass basis", &self.mass_basis, mass.basis()));
        }
        let ton = unit(self.per_ton.ton.unit_id()?, "mass")?;
        mul_div(mass.quanta(), self.per_ton.price.quanta(), ton.quanta)
    }

    /// Prices the matched mass and lands only at the explicitly requested monetary resolution.
    /// A supplied resolution always produces a receipt, even for an integral input or zero residual.
    ///
    /// # Errors
    /// The refusals from [`Self::cost_exact`], or 173 when rounding is needed without a resolution.
    pub fn cost(
        &self,
        mass: &Quantity<Mass>,
        resolution: Option<Resolution>,
    ) -> Result<(Money, Option<QuantizationEvent>)> {
        let price = &self.per_ton.price;
        land(self.cost_exact(mass)?, resolution, price.currency, price.year.clone(), price.basis)
    }
}

/// A positive, evidenced FX quote for one nominal year and a half-open validity interval.
///
/// Rates are major units of `to` per major unit of `from`; differing minor-unit scales (including JPY)
/// are handled explicitly. A quote does not deflate real-price money or change its price basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FxQuote {
    from: Currency,
    to: Currency,
    rate: Rational,
    nominal_year: u16,
    validity: Interval<ConcreteTime>,
    evidence: ContentHash,
}

impl FxQuote {
    /// Pins the currency direction, positive rate, nominal year, validity interval and source digest.
    ///
    /// # Errors
    /// 161 for identical currencies or a nonpositive rate; 170 for year zero.
    pub fn new(
        from: Currency,
        to: Currency,
        rate: Rational,
        nominal_year: u16,
        validity: Interval<ConcreteTime>,
        evidence: ContentHash,
    ) -> Result<Self> {
        if from == to || rate.num() <= 0 {
            return Err(UnitError::new(
                RefusalCode::BasisMismatch,
                "an FX quote needs distinct currencies and a positive rate",
            ));
        }
        if nominal_year == 0 {
            return Err(UnitError::new(RefusalCode::PriceYearUnstated, "an FX quote needs a stated nominal year"));
        }
        Ok(Self { from, to, rate, nominal_year, validity, evidence })
    }

    /// The quoted currency direction.
    #[must_use]
    pub const fn currencies(&self) -> (Currency, Currency) {
        (self.from, self.to)
    }

    /// Exact major-unit exchange rate.
    #[must_use]
    pub const fn rate(&self) -> Rational {
        self.rate
    }

    /// The nominal year to which this quote applies.
    #[must_use]
    pub const fn nominal_year(&self) -> u16 {
        self.nominal_year
    }

    /// The quote's half-open validity interval.
    #[must_use]
    pub const fn validity(&self) -> Interval<ConcreteTime> {
        self.validity
    }

    /// Source evidence reference; this alone is not source authentication.
    #[must_use]
    pub const fn evidence(&self) -> ContentHash {
        self.evidence
    }

    /// Converts matching nominal-year money while preserving its price basis.
    ///
    /// # Errors
    /// 161 for a currency/year mismatch or real-price input; 170 for an unstated year;
    /// 205 outside the quote's interval; arithmetic/quantization refusals from [`Money::convert`].
    pub fn convert(
        &self,
        money: &Money,
        at: ConcreteTime,
        resolution: Option<Resolution>,
    ) -> Result<(Money, Option<QuantizationEvent>)> {
        if money.currency != self.from {
            return Err(mismatch("FX source currency", &self.from, &money.currency));
        }
        match money.year {
            PriceYear::Unstated => {
                return Err(UnitError::new(RefusalCode::PriceYearUnstated, "FX requires a stated nominal year"));
            }
            PriceYear::Nominal { year } if year == self.nominal_year => {}
            _ => {
                return Err(UnitError::new(
                    RefusalCode::BasisMismatch,
                    "FX requires the quote's nominal year; real-price conversion needs a deflator bridge",
                ));
            }
        }
        if !self.validity.contains(&at) {
            return Err(UnitError::new(
                RefusalCode::StaleEvidence,
                "conversion time is outside the FX quote's half-open validity interval",
            ));
        }
        money.convert(self.to, self.rate, resolution)
    }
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
