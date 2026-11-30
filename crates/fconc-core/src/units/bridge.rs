//! Basis bridges (ADR-UNIT-02, ADR-UNIT-05, ADR-UNIT-06; INV-UNIT-1): the only way a value changes basis.
//!
//! [`BRIDGES`] is the registry in code; `registries/bridges.toml` must list the same rows, which an `xtask` test
//! checks. An `Exact` bridge is exact arithmetic on a reported value. A `Regulatory` bridge applies a rule's constant
//! and stays unusable until the rule text is captured (OPEN-UNIT-1). Mass bridges divide or multiply by a measured
//! fraction, so their results are rationals landed through a receipted [`QuantizationEvent`].

use super::measure::{FractionBasis, MoistureFraction, TonBasis};
use super::rational::{QuantizationEvent, Rational, Resolution, quantize_half_even};
use super::{Mass, MassBasis, Material, MoistureState, Quantity, Result, UnitError, Volume, VolumeBasis, VolumeOrigin};
use crate::refusal::RefusalCode;

/// How a bridge computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeMethod {
    /// Exact arithmetic from definitions or a measured parameter supplied with the value.
    Exact,
    /// A rule's constant (`num/den`); usable only once the rule text is captured.
    Regulatory {
        /// The rule.
        rule: &'static str,
        /// Numerator of the constant.
        num: i128,
        /// Denominator of the constant.
        den: i128,
    },
}

/// One registered bridge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BasisBridge {
    /// Its id, as `fconc units convert --bridge` will name it.
    pub id: &'static str,
    /// The basis it reads.
    pub from: &'static str,
    /// The basis it writes.
    pub to: &'static str,
    /// How it computes.
    pub method: BridgeMethod,
    /// Why the arithmetic holds.
    pub evidence: &'static str,
    /// Whether it may run today.
    pub usable: bool,
}

/// Every registered bridge.
pub const BRIDGES: [BasisBridge; 9] = [
    BasisBridge {
        id: "exact-st-t",
        from: "ton:short",
        to: "ton:metric",
        method: BridgeMethod::Exact,
        evidence: "1 lb = 0.45359237 kg exactly (1959 international pound); 1 st = 2,000 lb, so 1 st = 45,359,237/50,000,000 t",
        usable: true,
    },
    BasisBridge {
        id: "exact-t-st",
        from: "ton:metric",
        to: "ton:short",
        method: BridgeMethod::Exact,
        evidence: "the inverse of exact-st-t",
        usable: true,
    },
    BasisBridge {
        id: "moisture-wet-dry",
        from: "fraction:wet",
        to: "fraction:dry",
        method: BridgeMethod::Exact,
        evidence: "m_d = m_w / (1 - m_w) for 0 <= m_w < 1 (ADR-UNIT-06)",
        usable: true,
    },
    BasisBridge {
        id: "moisture-dry-wet",
        from: "fraction:dry",
        to: "fraction:wet",
        method: BridgeMethod::Exact,
        evidence: "m_w = m_d / (1 + m_d) for m_d >= 0 (ADR-UNIT-06)",
        usable: true,
    },
    BasisBridge {
        id: "mass-dry-batched",
        from: "moisture:oven_dry",
        to: "moisture:as_batched",
        method: BridgeMethod::Exact,
        evidence: "wet mass = D (1 + m), m the total moisture on dry basis (ADR-UNIT-06)",
        usable: true,
    },
    BasisBridge {
        id: "mass-batched-dry",
        from: "moisture:as_batched",
        to: "moisture:oven_dry",
        method: BridgeMethod::Exact,
        evidence: "D = W / (1 + m) (ADR-UNIT-06)",
        usable: true,
    },
    BasisBridge {
        id: "mass-dry-ssd",
        from: "moisture:oven_dry",
        to: "moisture:ssd",
        method: BridgeMethod::Exact,
        evidence: "SSD mass = D (1 + a), a the absorption on dry basis (ADR-UNIT-06)",
        usable: true,
    },
    BasisBridge {
        id: "mass-ssd-dry",
        from: "moisture:ssd",
        to: "moisture:oven_dry",
        method: BridgeMethod::Exact,
        evidence: "D = S / (1 + a) (ADR-UNIT-06)",
        usable: true,
    },
    BasisBridge {
        id: "subpart-h-st-t",
        from: "ton:short",
        to: "ton:metric",
        method: BridgeMethod::Regulatory { rule: "40 CFR 98 Subpart H", num: 2000, den: 2205 },
        evidence: "the rule's regulatory short-to-metric constant (R2:495); OPEN-UNIT-1: unusable until the eCFR text is captured",
        usable: false,
    },
];

/// The registered bridge `id`.
///
/// # Errors
/// 163 for an unregistered id.
pub fn bridge(id: &str) -> Result<&'static BasisBridge> {
    BRIDGES
        .iter()
        .find(|b| b.id == id)
        .ok_or_else(|| UnitError::new(RefusalCode::SilentConversion, format!("no registered bridge {id:?}")))
}

fn usable(id: &str) -> Result<&'static BasisBridge> {
    let b = bridge(id)?;
    if !b.usable {
        return Err(UnitError::new(RefusalCode::BasisMismatch, format!("bridge {id} is registered but unusable: {}", b.evidence)));
    }
    Ok(b)
}

/// A count of tons moved from one stated ton basis to another, exactly.
///
/// # Errors
/// 162 when either basis is unstated; 172 on overflow.
pub fn tons(value: Rational, from: TonBasis, to: TonBasis) -> Result<Rational> {
    from.unit_id()?;
    to.unit_id()?;
    let st_in_t = Rational::new(45_359_237, 50_000_000)?;
    match (from, to) {
        (a, b) if a == b => Ok(value),
        (TonBasis::Short, TonBasis::Metric) => {
            usable("exact-st-t")?;
            value.checked_mul(st_in_t)
        }
        _ => {
            usable("exact-t-st")?;
            value.checked_div(st_in_t)
        }
    }
}

/// A moisture fraction moved between dry and wet basis, exactly.
///
/// # Errors
/// 163 outside the bridge's domain (`m_w` in [0, 1), `m_d` ≥ 0); 172 on overflow.
pub fn moisture_fraction(f: MoistureFraction, to: FractionBasis) -> Result<MoistureFraction> {
    if f.basis == to {
        return Ok(f);
    }
    let v = f.value;
    if v.num() < 0 {
        return Err(UnitError::new(RefusalCode::SilentConversion, format!("moisture fraction {v} is negative")));
    }
    let value = match to {
        FractionBasis::DryBasis => {
            usable("moisture-wet-dry")?;
            if v.num() >= v.den() {
                return Err(UnitError::new(RefusalCode::SilentConversion, format!("wet-basis fraction {v} is not below 1")));
            }
            v.checked_div(Rational::ONE.checked_sub(v)?)?
        }
        FractionBasis::WetBasis => {
            usable("moisture-dry-wet")?;
            v.checked_div(Rational::ONE.checked_add(v)?)?
        }
    };
    Ok(MoistureFraction { value, basis: to })
}

fn land(x: Rational, basis: MassBasis, res: Resolution) -> Result<(Quantity<Mass>, QuantizationEvent)> {
    let ev = quantize_half_even(x, res)?;
    Ok((Quantity::from_quanta(ev.output, basis), ev))
}

fn factor(f: MoistureFraction) -> Result<Rational> {
    let v = f.require(FractionBasis::DryBasis)?;
    if v.num() < 0 {
        return Err(UnitError::new(RefusalCode::SilentConversion, format!("moisture fraction {v} is negative")));
    }
    Rational::ONE.checked_add(v)
}

/// An oven-dry mass moved to `to` (as-batched with total moisture `f`, or SSD with absorption `f`), landed at `res`.
///
/// # Errors
/// 163 when the mass is not oven-dry, `to` is oven-dry, or the fraction is negative; 161 for a wet-basis fraction
/// (convert it with [`moisture_fraction`] first); 172 on overflow.
pub fn from_oven_dry(q: &Quantity<Mass>, to: MoistureState, f: MoistureFraction, res: Resolution) -> Result<(Quantity<Mass>, QuantizationEvent)> {
    if q.basis().moisture != MoistureState::OvenDry {
        return Err(UnitError::new(RefusalCode::SilentConversion, format!("from_oven_dry on a {:?} mass", q.basis().moisture)));
    }
    let id = match to {
        MoistureState::AsBatched => "mass-dry-batched",
        MoistureState::Ssd => "mass-dry-ssd",
        MoistureState::OvenDry => return Err(UnitError::new(RefusalCode::SilentConversion, "no bridge from oven-dry to oven-dry")),
    };
    usable(id)?;
    let x = Rational::integer(q.quanta()).checked_mul(factor(f)?)?;
    let mut basis = q.basis().clone();
    basis.moisture = to;
    land(x, basis, res)
}

/// An as-batched or SSD mass moved to oven-dry, given the fraction that state carries, landed at `res`.
///
/// # Errors
/// 163 when the mass is already oven-dry or the fraction is negative; 161 for a wet-basis fraction; 172 on overflow.
pub fn to_oven_dry(q: &Quantity<Mass>, f: MoistureFraction, res: Resolution) -> Result<(Quantity<Mass>, QuantizationEvent)> {
    let id = match q.basis().moisture {
        MoistureState::AsBatched => "mass-batched-dry",
        MoistureState::Ssd => "mass-ssd-dry",
        MoistureState::OvenDry => return Err(UnitError::new(RefusalCode::SilentConversion, "to_oven_dry on an oven-dry mass")),
    };
    usable(id)?;
    let x = Rational::integer(q.quanta()).checked_div(factor(f)?)?;
    let mut basis = q.basis().clone();
    basis.moisture = MoistureState::OvenDry;
    land(x, basis, res)
}

/// The surface (free) water on an oven-dry aggregate mass: D (m − a), negative below SSD (ADR-UNIT-15's signed term).
///
/// # Errors
/// 163 when the mass is not oven-dry; 161 for a wet-basis fraction; 172 on overflow.
pub fn surface_water(dry: &Quantity<Mass>, total: MoistureFraction, absorption: MoistureFraction, res: Resolution) -> Result<(Quantity<Mass>, QuantizationEvent)> {
    if dry.basis().moisture != MoistureState::OvenDry {
        return Err(UnitError::new(RefusalCode::SilentConversion, format!("surface water of a {:?} mass", dry.basis().moisture)));
    }
    let d = total.require(FractionBasis::DryBasis)?.checked_sub(absorption.require(FractionBasis::DryBasis)?)?;
    let x = Rational::integer(dry.quanta()).checked_mul(d)?;
    let basis = MassBasis { material: Material::Water, moisture: MoistureState::AsBatched, support: dry.basis().support, co2: None };
    land(x, basis, res)
}

/// A unit weight: mass quanta per volume quantum, exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitWeight(pub Rational);

impl UnitWeight {
    /// From pounds per cubic foot.
    ///
    /// # Errors
    /// 172 on overflow or a non-positive weight.
    pub fn lb_per_ft3(pcf: Rational) -> Result<Self> {
        if pcf.num() <= 0 {
            return Err(UnitError::new(RefusalCode::QuantityOverflow, "a unit weight must be positive"));
        }
        Ok(Self(pcf.checked_mul(Rational::new(453_592_370, 28_316_846_592)?)?))
    }
}

/// Volume as batch mass over unit weight (§8.4; KA-CON-23): exact when on the lattice, else receipted at `res`.
///
/// # Errors
/// 173 when off the lattice with no resolution; 172 on overflow.
pub fn volume_from_mass(m: &Quantity<Mass>, w: UnitWeight, res: Option<Resolution>) -> Result<(Quantity<Volume>, Option<QuantizationEvent>)> {
    let x = Rational::integer(m.quanta()).checked_div(w.0)?;
    let basis = VolumeBasis { material: m.basis().material, origin: VolumeOrigin::FromMass, support: m.basis().support };
    if x.is_integer() {
        return Ok((Quantity::from_quanta(x.num(), basis), None));
    }
    let res = res.ok_or_else(|| UnitError::new(RefusalCode::QuantizationUnreceipted, format!("volume {x} quanta is off the lattice and no resolution is declared")))?;
    let ev = quantize_half_even(x, res)?;
    Ok((Quantity::from_quanta(ev.output, basis), Some(ev)))
}
