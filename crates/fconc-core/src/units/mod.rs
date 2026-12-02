//! Units, bases and quantities (plan §8; ADR-UNIT-01…13; INV-UNIT-1…4).
//!
//! A [`Quantity<D>`] is an `i128` count of its dimension's quantum: µg of mass, 10⁻¹² m³ of volume, 10⁻⁸ J of
//! energy (ADR-UNIT-01). Every unit in [`UNITS`] is a whole number of quanta, so conversions between them are exact.
//! The dimension `D` is a type, checked by the compiler. The basis (`D::Basis`: material, moisture state, support,
//! CO₂ basis, heating value, volume origin) is a value, carried by every quantity and checked on every operation:
//! two quantities combine only on equal bases (ADR-UNIT-02, INV-UNIT-1), and every refusal names its code.
//!
//! Integer arithmetic is checked and refuses 172 on overflow; it never wraps or saturates (ADR-UNIT-13). Results
//! off the lattice are [`rational::Rational`]s, which land on it only through a receipted
//! [`rational::QuantizationEvent`].
//!
//! Basis typing here is at run time: `Quantity<D>` with a checked basis value. The plan's `Quantity<D, B>` with the
//! basis as a type parameter is not built (see `CONTRACT.md`); KILL-UNIT-1 measures what the basis check catches
//! beyond dimensions.

pub mod balance;
pub mod bridge;
pub mod exact;
pub mod measure;
pub mod rational;
pub mod wire;

use crate::refusal::RefusalCode;
use core::marker::PhantomData;
pub use rational::Rational;
pub use wire::parse_exact as parse_exact_integer;
use rational::{QuantizationEvent, Resolution, quantize_half_even};

/// A refused unit operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitError {
    /// The refusal.
    pub code: RefusalCode,
    /// What was wrong.
    pub detail: String,
}

impl UnitError {
    /// A refusal with its detail.
    #[must_use]
    pub fn new(code: RefusalCode, detail: impl Into<String>) -> Self {
        Self { code, detail: detail.into() }
    }

    /// The stable refusal code for this operation.
    #[must_use]
    pub const fn refusal_code(&self) -> RefusalCode {
        self.code
    }
}

impl core::fmt::Display for UnitError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} {} (exit {}): {}", self.code, self.code.name(), self.code.exit(), self.detail)
    }
}

impl std::error::Error for UnitError {}

/// The common error for exact quantities and arithmetic.
pub type QuantityError = UnitError;

/// The result of a unit operation.
pub type Result<T> = core::result::Result<T, UnitError>;

fn mismatch(axis: &str, a: &impl core::fmt::Debug, b: &impl core::fmt::Debug) -> UnitError {
    UnitError::new(RefusalCode::BasisMismatch, format!("{axis}: {a:?} vs {b:?}, and no registered bridge"))
}

/// A dimension: its name, its quantum and the basis its quantities carry.
pub trait Dim: 'static {
    /// The dimension's name.
    const NAME: &'static str;
    /// The quantum's unit id in [`UNITS`].
    const QUANTUM: &'static str;
    /// The basis every quantity of this dimension carries.
    type Basis: Basis;
}

/// A basis: the first axis on which two differ is the refusal for combining them.
pub trait Basis: Clone + PartialEq + Eq + core::fmt::Debug {
    /// The refusal for combining quantities on these two bases, if any. Some bases refuse even when equal (a
    /// reported volume is never additive, 167).
    fn combine(&self, other: &Self) -> Option<UnitError>;
}

/// What substance a quantity measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    /// Clinker.
    Clinker,
    /// Cement.
    Cement,
    /// Concrete.
    Concrete,
    /// Aggregate.
    Aggregate,
    /// Water.
    Water,
    /// Fuel.
    Fuel,
    /// Carbon dioxide; its quantities carry a [`measure::Co2Basis`].
    Co2,
}

/// A mass's moisture state (ADR-UNIT-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoistureState {
    /// Oven-dry.
    OvenDry,
    /// Saturated surface-dry.
    Ssd,
    /// As batched or as weighed, with its moisture.
    AsBatched,
}

/// The spatial support of a quantity (§8.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spatial {
    /// One structural element.
    Element,
    /// One load.
    Load,
    /// One plant.
    Plant,
    /// One reporting facility.
    Facility,
    /// A district.
    District,
    /// A state.
    State,
    /// The nation.
    Nation,
}

/// The temporal support of a quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Temporal {
    /// An instant.
    Instant,
    /// An interval.
    Interval,
    /// A reporting period.
    Period,
}

/// Where and over what time a quantity holds. A mismatch refuses 171.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Support {
    /// Spatial support.
    pub spatial: Spatial,
    /// Temporal support.
    pub temporal: Temporal,
}

impl Support {
    fn combine(self, other: Self) -> Option<UnitError> {
        (self != other).then(|| {
            UnitError::new(RefusalCode::SupportMismatch, format!("support {self:?} vs {other:?}"))
        })
    }
}

/// Mass (quantum: 1 µg).
#[derive(Debug)]
pub enum Mass {}

/// The basis of a mass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MassBasis {
    /// The substance.
    pub material: Material,
    /// Its moisture state.
    pub moisture: MoistureState,
    /// Its support.
    pub support: Support,
    /// For CO₂ only: origin, boundary, denominator and method (ADR-UNIT-10).
    pub co2: Option<measure::Co2Basis>,
}

impl MassBasis {
    /// A basis for a material other than CO₂.
    ///
    /// # Errors
    /// 161 for [`Material::Co2`], whose origin must be named ([`MassBasis::co2`]).
    pub fn new(material: Material, moisture: MoistureState, support: Support) -> Result<Self> {
        if material == Material::Co2 {
            return Err(UnitError::new(RefusalCode::BasisMismatch, "a CO₂ mass without its origin, boundary, denominator and method"));
        }
        Ok(Self { material, moisture, support, co2: None })
    }

    /// The basis of a CO₂ mass.
    #[must_use]
    pub const fn co2(basis: measure::Co2Basis, support: Support) -> Self {
        Self { material: Material::Co2, moisture: MoistureState::OvenDry, support, co2: Some(basis) }
    }
}

impl Basis for MassBasis {
    fn combine(&self, o: &Self) -> Option<UnitError> {
        if self.material != o.material {
            return Some(mismatch("material", &self.material, &o.material));
        }
        if self.moisture != o.moisture {
            return Some(mismatch("moisture state", &self.moisture, &o.moisture));
        }
        if let (Some(a), Some(b)) = (&self.co2, &o.co2) {
            if let Some(e) = a.combine(b) {
                return Some(e);
            }
            if a.denominator != measure::Co2Denominator::FacilityYear {
                return Some(UnitError::new(
                    RefusalCode::NonAdditiveAggregation,
                    format!("CO₂ {:?} is an intensity; sum the masses and the denominators, then divide", a.denominator),
                ));
            }
        }
        self.support.combine(o.support)
    }
}

impl Dim for Mass {
    const NAME: &'static str = "mass";
    const QUANTUM: &'static str = "ug";
    type Basis = MassBasis;
}

/// Volume (quantum: 10⁻¹² m³, the cube of 0.1 mm).
#[derive(Debug)]
pub enum Volume {}

/// Where a volume came from (§8.4: volume is derived, never conserved).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeOrigin {
    /// Batch mass over unit weight ([`bridge::volume_from_mass`]).
    FromMass,
    /// A volume as reported, with no mass basis. It is never summed (167).
    Reported,
}

/// The basis of a volume.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeBasis {
    /// The substance.
    pub material: Material,
    /// Where the volume came from.
    pub origin: VolumeOrigin,
    /// Its support.
    pub support: Support,
}

impl Basis for VolumeBasis {
    fn combine(&self, o: &Self) -> Option<UnitError> {
        if self.material != o.material {
            return Some(mismatch("material", &self.material, &o.material));
        }
        if self.origin == VolumeOrigin::Reported || o.origin == VolumeOrigin::Reported {
            return Some(UnitError::new(
                RefusalCode::VolumeWithoutMassBasis,
                "a volume without its mass and unit weight cannot be summed (G-YIELD-3)",
            ));
        }
        self.support.combine(o.support)
    }
}

impl Dim for Volume {
    const NAME: &'static str = "volume";
    const QUANTUM: &'static str = "1e-12m3";
    type Basis = VolumeBasis;
}

/// Energy (quantum: 10⁻⁸ J, which makes the IT Btu exact).
#[derive(Debug)]
pub enum Energy {}

/// Whether a fuel energy is on the higher or lower heating value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeatingValue {
    /// Higher heating value.
    Higher,
    /// Lower heating value.
    Lower,
    /// Not a fuel heating value (electricity, work).
    NotApplicable,
}

/// The basis of an energy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnergyBasis {
    /// Heating-value convention.
    pub heating_value: HeatingValue,
    /// Its support.
    pub support: Support,
}

impl Basis for EnergyBasis {
    fn combine(&self, o: &Self) -> Option<UnitError> {
        if self.heating_value != o.heating_value {
            return Some(mismatch("heating value", &self.heating_value, &o.heating_value));
        }
        self.support.combine(o.support)
    }
}

impl Dim for Energy {
    const NAME: &'static str = "energy";
    const QUANTUM: &'static str = "1e-8J";
    type Basis = EnergyBasis;
}

/// One registered unit: a whole number of its dimension's quanta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    /// Its id.
    pub id: &'static str,
    /// Its dimension.
    pub dim: &'static str,
    /// Quanta per unit.
    pub quanta: i128,
}

/// Every registered unit (ADR-UNIT-01). The `"ton"` of an unstated basis is deliberately absent: it refuses 162.
pub const UNITS: [Unit; 16] = [
    Unit { id: "ug", dim: "mass", quanta: 1 },
    Unit { id: "g", dim: "mass", quanta: 1_000_000 },
    Unit { id: "kg", dim: "mass", quanta: 1_000_000_000 },
    Unit { id: "lb", dim: "mass", quanta: 453_592_370 },
    Unit { id: "st", dim: "mass", quanta: 907_184_740_000 },
    Unit { id: "t", dim: "mass", quanta: 1_000_000_000_000 },
    Unit { id: "1e-12m3", dim: "volume", quanta: 1 },
    Unit { id: "m3", dim: "volume", quanta: 1_000_000_000_000 },
    Unit { id: "yd3", dim: "volume", quanta: 764_554_857_984 },
    Unit { id: "ft3", dim: "volume", quanta: 28_316_846_592 },
    Unit { id: "1e-8J", dim: "energy", quanta: 1 },
    Unit { id: "J", dim: "energy", quanta: 100_000_000 },
    Unit { id: "MJ", dim: "energy", quanta: 100_000_000_000_000 },
    Unit { id: "kWh", dim: "energy", quanta: 360_000_000_000_000 },
    Unit { id: "Btu", dim: "energy", quanta: 105_505_585_262 },
    Unit { id: "mmBtu", dim: "energy", quanta: 105_505_585_262_000_000 },
];

/// The registered unit `id` of dimension `dim`.
///
/// # Errors
/// 162 for a ton of unstated basis; 160 for a unit of another dimension; 163 for an unregistered unit.
pub fn unit(id: &str, dim: &str) -> Result<Unit> {
    if matches!(id, "ton" | "tons" | "T") {
        return Err(UnitError::new(RefusalCode::TonBasisUnstated, format!("{id:?} does not say short or metric (ADR-UNIT-04)")));
    }
    let u = UNITS
        .iter()
        .find(|u| u.id == id)
        .ok_or_else(|| UnitError::new(RefusalCode::SilentConversion, format!("no registered unit {id:?}")))?;
    if u.dim != dim {
        return Err(UnitError::new(RefusalCode::DimensionMismatch, format!("{id} is {}, not {dim}", u.dim)));
    }
    Ok(*u)
}

/// A quantity: `q` quanta of dimension `D` on a basis.
#[derive(Debug)]
pub struct Quantity<D: Dim> {
    q: i128,
    basis: D::Basis,
    _d: PhantomData<fn() -> D>,
}

impl<D: Dim> PartialEq for Quantity<D> {
    fn eq(&self, o: &Self) -> bool {
        self.q == o.q && self.basis == o.basis
    }
}

impl<D: Dim> Eq for Quantity<D> {}

impl<D: Dim> Clone for Quantity<D> {
    fn clone(&self) -> Self {
        Self { q: self.q, basis: self.basis.clone(), _d: PhantomData }
    }
}

impl<D: Dim> Quantity<D> {
    /// `q` quanta on `basis`.
    #[must_use]
    pub const fn from_quanta(q: i128, basis: D::Basis) -> Self {
        Self { q, basis, _d: PhantomData }
    }

    /// `value` whole units of `unit`, exactly.
    ///
    /// # Errors
    /// What [`unit`] refuses, or 172 on overflow.
    pub fn from_units(value: i128, unit_id: &str, basis: D::Basis) -> Result<Self> {
        let u = unit(unit_id, D::NAME)?;
        let q = value
            .checked_mul(u.quanta)
            .ok_or_else(|| UnitError::new(RefusalCode::QuantityOverflow, format!("{value} {unit_id} does not fit i128 quanta")))?;
        Ok(Self::from_quanta(q, basis))
    }

    /// An exact rational number of `unit`, landed on the lattice: exactly when it is a whole number of quanta,
    /// else through a half-even [`QuantizationEvent`] at `resolution`.
    ///
    /// # Errors
    /// What [`unit`] refuses; 173 when the value is off the lattice and no resolution is declared; 172 on overflow.
    pub fn from_rational(value: Rational, unit_id: &str, basis: D::Basis, resolution: Option<Resolution>) -> Result<(Self, Option<QuantizationEvent>)> {
        let u = unit(unit_id, D::NAME)?;
        let x = value.checked_mul(Rational::integer(u.quanta))?;
        if x.is_integer() {
            return Ok((Self::from_quanta(x.num(), basis), None));
        }
        let res = resolution.ok_or_else(|| {
            UnitError::new(RefusalCode::QuantizationUnreceipted, format!("{value} {unit_id} is not a whole number of quanta, and no resolution is declared"))
        })?;
        let ev = quantize_half_even(x, res)?;
        Ok((Self::from_quanta(ev.output, basis), Some(ev)))
    }

    /// The quanta.
    #[must_use]
    pub const fn quanta(&self) -> i128 {
        self.q
    }

    /// The basis.
    #[must_use]
    pub const fn basis(&self) -> &D::Basis {
        &self.basis
    }

    /// The value in `unit`, exactly.
    ///
    /// # Errors
    /// What [`unit`] refuses.
    pub fn to_units(&self, unit_id: &str) -> Result<Rational> {
        let u = unit(unit_id, D::NAME)?;
        Rational::new(self.q, u.quanta)
    }

    /// `self + o` on equal bases.
    ///
    /// # Errors
    /// The basis refusal, or 172 on overflow.
    pub fn checked_add(&self, o: &Self) -> Result<Self> {
        if let Some(e) = self.basis.combine(&o.basis) {
            return Err(e);
        }
        let q = self.q.checked_add(o.q).ok_or_else(|| UnitError::new(RefusalCode::QuantityOverflow, format!("{} sum overflows i128", D::NAME)))?;
        Ok(Self::from_quanta(q, self.basis.clone()))
    }

    /// `self − o` on equal bases.
    ///
    /// # Errors
    /// The basis refusal, or 172 on overflow.
    pub fn checked_sub(&self, o: &Self) -> Result<Self> {
        if let Some(e) = self.basis.combine(&o.basis) {
            return Err(e);
        }
        let q = self.q.checked_sub(o.q).ok_or_else(|| UnitError::new(RefusalCode::QuantityOverflow, format!("{} difference overflows i128", D::NAME)))?;
        Ok(Self::from_quanta(q, self.basis.clone()))
    }

    /// `self × k` for an integer `k`.
    ///
    /// # Errors
    /// 172 on overflow.
    pub fn checked_mul_int(&self, k: i128) -> Result<Self> {
        let q = self.q.checked_mul(k).ok_or_else(|| UnitError::new(RefusalCode::QuantityOverflow, format!("{} × {k} overflows i128", D::NAME)))?;
        Ok(Self::from_quanta(q, self.basis.clone()))
    }

    /// Orders two quantities on equal bases.
    ///
    /// # Errors
    /// The basis refusal.
    pub fn try_cmp(&self, o: &Self) -> Result<core::cmp::Ordering> {
        if let Some(e) = self.basis.combine(&o.basis) {
            return Err(e);
        }
        Ok(self.q.cmp(&o.q))
    }
}
