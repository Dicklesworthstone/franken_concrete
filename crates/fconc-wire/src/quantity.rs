//! A quantity as JSON (`FMT-QTY-1`), and the receipt of a rounding (`FMT-QUANT-1`); plan §8.3.
//!
//! `{"q":"589670081000","dim":"mass","unit":"ug","basis":{…}}` holds whole quanta of one dimension and says what they
//! are quanta of. `q` is a canonical decimal string, because a JSON number loses digits above 2^53. `unit` is always the
//! dimension's own quantum: an amount in another unit has to be converted first, and never on the way in. A field that
//! does not apply is null. A missing one refuses, and so does one that the format does not have.

use crate::Json;
use crate::decode::{WireDecodeError, parse_strict_json};
use crate::records::{Fields, bad, num, word};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::measure::{
    Co2Basis, Co2Boundary, Co2Denominator, Co2Method, Co2Origin, OriginShare, ProcessCarbon,
};
use fconc_core::units::rational::{QuantRule, QuantizationEvent, Rational};
use fconc_core::units::{
    Dim, Energy, EnergyBasis, HeatingValue, Mass, MassBasis, Material, MoistureState, Quantity, Spatial, Support,
    Temporal, UnitError, Volume, VolumeBasis, VolumeOrigin,
};

type Result<T> = std::result::Result<T, WireDecodeError>;

/// What substances are called.
pub const MATERIALS: [(&str, Material); 7] = [
    ("Clinker", Material::Clinker),
    ("Cement", Material::Cement),
    ("Concrete", Material::Concrete),
    ("Aggregate", Material::Aggregate),
    ("Water", Material::Water),
    ("Fuel", Material::Fuel),
    ("Co2", Material::Co2),
];
/// What the moisture states of a mass are called.
pub const MOISTURE_STATES: [(&str, MoistureState); 3] =
    [("OvenDry", MoistureState::OvenDry), ("Ssd", MoistureState::Ssd), ("AsBatched", MoistureState::AsBatched)];
/// What the places are called that a quantity can hold for.
pub const PLACES: [(&str, Spatial); 7] = [
    ("Element", Spatial::Element),
    ("Load", Spatial::Load),
    ("Plant", Spatial::Plant),
    ("Facility", Spatial::Facility),
    ("District", Spatial::District),
    ("State", Spatial::State),
    ("Nation", Spatial::Nation),
];
/// What the times are called that a quantity can hold for.
pub const TIMES: [(&str, Temporal); 3] =
    [("Instant", Temporal::Instant), ("Interval", Temporal::Interval), ("Period", Temporal::Period)];

const ORIGINS: [(&str, VolumeOrigin); 2] = [("FromMass", VolumeOrigin::FromMass), ("Reported", VolumeOrigin::Reported)];
const HEATING_VALUES: [(&str, HeatingValue); 3] =
    [("Higher", HeatingValue::Higher), ("Lower", HeatingValue::Lower), ("NotApplicable", HeatingValue::NotApplicable)];
const CARBON: [(&str, ProcessCarbon); 2] =
    [("RawCarbonate", ProcessCarbon::RawCarbonate), ("RawOrganic", ProcessCarbon::RawOrganic)];
const DENOMINATORS: [(&str, Co2Denominator); 5] = [
    ("FacilityYear", Co2Denominator::FacilityYear),
    ("PerTonneClinker", Co2Denominator::PerTonneClinker),
    ("PerTonneCement", Co2Denominator::PerTonneCement),
    ("PerCubicYard", Co2Denominator::PerCubicYard),
    ("PerCubicMetre", Co2Denominator::PerCubicMetre),
];
const METHODS: [(&str, Co2Method); 3] =
    [("Cems", Co2Method::Cems), ("EqH3", Co2Method::EqH3), ("Inventory", Co2Method::Inventory)];

fn refused(error: UnitError) -> WireDecodeError {
    WireDecodeError::refused(error.code, error.detail)
}

/// A quantity of any dimension that the format knows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AnyQuantity {
    /// Micrograms.
    Mass(Quantity<Mass>),
    /// Cubes of a tenth of a millimetre.
    Volume(Quantity<Volume>),
    /// Hundred-millionths of a joule.
    Energy(Quantity<Energy>),
}

impl AnyQuantity {
    /// The name of its dimension.
    #[must_use]
    pub const fn dimension(&self) -> &'static str {
        match self {
            Self::Mass(_) => Mass::NAME,
            Self::Volume(_) => Volume::NAME,
            Self::Energy(_) => Energy::NAME,
        }
    }

    /// The unit id of its quantum.
    #[must_use]
    pub const fn quantum(&self) -> &'static str {
        match self {
            Self::Mass(_) => Mass::QUANTUM,
            Self::Volume(_) => Volume::QUANTUM,
            Self::Energy(_) => Energy::QUANTUM,
        }
    }

    /// Its quanta.
    #[must_use]
    pub const fn quanta(&self) -> i128 {
        match self {
            Self::Mass(q) => q.quanta(),
            Self::Volume(q) => q.quanta(),
            Self::Energy(q) => q.quanta(),
        }
    }

    /// Its value in a registered unit, exactly.
    ///
    /// # Errors
    /// 162 for a ton that does not say which, 160 for a unit of another dimension, 163 for one that is not registered.
    pub fn to_units(&self, unit: &str) -> std::result::Result<Rational, UnitError> {
        match self {
            Self::Mass(q) => q.to_units(unit),
            Self::Volume(q) => q.to_units(unit),
            Self::Energy(q) => q.to_units(unit),
        }
    }

    /// Its JSON form.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let basis = match self {
            Self::Mass(q) => mass_basis(q.basis()),
            Self::Volume(q) => volume_basis(q.basis()),
            Self::Energy(q) => energy_basis(q.basis()),
        };
        Json::obj(vec![
            ("q", num(self.quanta())),
            ("dim", Json::str(self.dimension())),
            ("unit", Json::str(self.quantum())),
            ("basis", basis),
        ])
    }

    /// Reads the JSON form.
    ///
    /// # Errors
    /// 175 for a number that is not a canonical decimal string, 172 for one that does not fit, 163 for a unit that is
    /// not the dimension's quantum, 161 for CO₂ without its own basis or with an origin that does not add up; exit 8 for
    /// a missing field, one that the format does not have, or a word that it does not know.
    pub fn from_json(value: &Json) -> Result<Self> {
        let f = Fields::new(value, "the quantity", &["q", "dim", "unit", "basis"])?;
        let q = f.whole("q")?;
        let (dim, unit, basis) = (f.text("dim")?, f.text("unit")?, f.get("basis")?);
        let known = [(Mass::NAME, Mass::QUANTUM), (Volume::NAME, Volume::QUANTUM), (Energy::NAME, Energy::QUANTUM)];
        let Some((_, quantum)) = known.into_iter().find(|(name, _)| *name == dim) else {
            return Err(bad(format!("the quantity \"dim\" must be mass, volume or energy, not {dim:?}")));
        };
        if unit != quantum {
            return Err(WireDecodeError::refused(
                RefusalCode::SilentConversion,
                format!("a {dim} is written in {quantum}, not in {unit:?}; convert it first"),
            ));
        }
        Ok(if dim == Mass::NAME {
            Self::Mass(Quantity::from_quanta(q, read_mass_basis(basis)?))
        } else if dim == Volume::NAME {
            Self::Volume(Quantity::from_quanta(q, read_volume_basis(basis)?))
        } else {
            Self::Energy(Quantity::from_quanta(q, read_energy_basis(basis)?))
        })
    }

    /// Reads a file that holds one quantity.
    ///
    /// # Errors
    /// As [`from_json`](Self::from_json); also 175 for a key that stands twice, and exit 8 for what is not JSON.
    pub fn decode(source: &str) -> Result<Self> {
        Self::from_json(&parse_strict_json(source)?)
    }
}

fn support(value: Support) -> Json {
    Json::obj(vec![("spatial", word(&PLACES, &value.spatial)), ("temporal", word(&TIMES, &value.temporal))])
}

fn read_support(f: &Fields<'_>) -> Result<Support> {
    let f = Fields::new(f.get("support")?, "the support", &["spatial", "temporal"])?;
    Ok(Support { spatial: f.word("spatial", &PLACES)?, temporal: f.word("temporal", &TIMES)? })
}

fn mass_basis(basis: &MassBasis) -> Json {
    Json::obj(vec![
        ("material", word(&MATERIALS, &basis.material)),
        ("moisture", word(&MOISTURE_STATES, &basis.moisture)),
        ("support", support(basis.support)),
        ("co2", basis.co2.as_ref().map_or(Json::Null, co2_basis)),
    ])
}

fn read_mass_basis(value: &Json) -> Result<MassBasis> {
    let f = Fields::new(value, "the basis of a mass", &["material", "moisture", "support", "co2"])?;
    let (material, moisture) = (f.word("material", &MATERIALS)?, f.word("moisture", &MOISTURE_STATES)?);
    let support = read_support(&f)?;
    match f.maybe("co2", |f, key| read_co2_basis(f.get(key)?))? {
        None => MassBasis::new(material, moisture, support).map_err(refused),
        Some(_) if material != Material::Co2 => Err(WireDecodeError::refused(
            RefusalCode::BasisMismatch,
            "only a mass of Co2 has a CO₂ basis; for another material \"co2\" is null",
        )),
        Some(_) if moisture != MoistureState::OvenDry => Err(bad("a mass of Co2 has the moisture OvenDry")),
        Some(co2) => Ok(MassBasis::co2(co2, support)),
    }
}

fn volume_basis(basis: &VolumeBasis) -> Json {
    Json::obj(vec![
        ("material", word(&MATERIALS, &basis.material)),
        ("origin", word(&ORIGINS, &basis.origin)),
        ("support", support(basis.support)),
    ])
}

fn read_volume_basis(value: &Json) -> Result<VolumeBasis> {
    let f = Fields::new(value, "the basis of a volume", &["material", "origin", "support"])?;
    let (material, origin) = (f.word("material", &MATERIALS)?, f.word("origin", &ORIGINS)?);
    Ok(VolumeBasis { material, origin, support: read_support(&f)? })
}

fn energy_basis(basis: &EnergyBasis) -> Json {
    Json::obj(vec![("heating_value", word(&HEATING_VALUES, &basis.heating_value)), ("support", support(basis.support))])
}

fn read_energy_basis(value: &Json) -> Result<EnergyBasis> {
    let f = Fields::new(value, "the basis of an energy", &["heating_value", "support"])?;
    Ok(EnergyBasis { heating_value: f.word("heating_value", &HEATING_VALUES)?, support: read_support(&f)? })
}

fn co2_basis(basis: &Co2Basis) -> Json {
    let boundary = match &basis.boundary {
        Co2Boundary::FacilityGhgrp { edition } => {
            Json::obj(vec![("kind", Json::str("FacilityGhgrp")), ("edition", num(edition))])
        }
        Co2Boundary::ProductA1A3 { pcr } => {
            Json::obj(vec![("kind", Json::str("ProductA1A3")), ("pcr", Json::str(pcr))])
        }
        Co2Boundary::PhysicalStack => kind("PhysicalStack"),
    };
    Json::obj(vec![
        ("origin", co2_origin(&basis.origin)),
        ("boundary", boundary),
        ("denominator", word(&DENOMINATORS, &basis.denominator)),
        ("method", word(&METHODS, &basis.method)),
    ])
}

fn read_co2_basis(value: &Json) -> Result<Co2Basis> {
    let f = Fields::new(value, "the CO₂ basis", &["origin", "boundary", "denominator", "method"])?;
    let boundary = f.get("boundary")?;
    let boundary = match kind_of(boundary, "the boundary")? {
        "FacilityGhgrp" => {
            let f = Fields::new(boundary, "the boundary", &["kind", "edition"])?;
            Co2Boundary::FacilityGhgrp { edition: f.short("edition")? }
        }
        "ProductA1A3" => {
            Co2Boundary::ProductA1A3 { pcr: Fields::new(boundary, "the boundary", &["kind", "pcr"])?.text("pcr")? }
        }
        "PhysicalStack" => {
            Fields::new(boundary, "the boundary", &["kind"])?;
            Co2Boundary::PhysicalStack
        }
        other => return Err(bad(format!("no boundary of CO₂ is called {other:?}"))),
    };
    Ok(Co2Basis {
        origin: read_co2_origin(f.get("origin")?)?,
        boundary,
        denominator: f.word("denominator", &DENOMINATORS)?,
        method: f.word("method", &METHODS)?,
    })
}

fn co2_origin(origin: &Co2Origin) -> Json {
    match origin {
        Co2Origin::Process { source } => {
            Json::obj(vec![("kind", Json::str("Process")), ("source", word(&CARBON, source))])
        }
        Co2Origin::FossilFuel => kind("FossilFuel"),
        Co2Origin::BiogenicFuel => kind("BiogenicFuel"),
        Co2Origin::PurchasedElectricity => kind("PurchasedElectricity"),
        Co2Origin::Mixed { shares } => {
            let shares = shares
                .iter()
                .map(|each| Json::obj(vec![("origin", co2_origin(&each.origin)), ("share", fraction(each.share))]))
                .collect();
            Json::obj(vec![("kind", Json::str("Mixed")), ("shares", Json::Arr(shares))])
        }
    }
}

fn read_co2_origin(value: &Json) -> Result<Co2Origin> {
    const WHAT: &str = "the origin of the CO₂";
    let found = kind_of(value, WHAT)?;
    let keys: &[&str] = match found {
        "Process" => &["kind", "source"],
        "Mixed" => &["kind", "shares"],
        _ => &["kind"],
    };
    let f = Fields::new(value, WHAT, keys)?;
    match found {
        "Process" => Ok(Co2Origin::Process { source: f.word("source", &CARBON)? }),
        "FossilFuel" => Ok(Co2Origin::FossilFuel),
        "BiogenicFuel" => Ok(Co2Origin::BiogenicFuel),
        "PurchasedElectricity" => Ok(Co2Origin::PurchasedElectricity),
        "Mixed" => {
            let shares = f.list("shares", |each| {
                let f = Fields::new(each, "a share of the CO₂", &["origin", "share"])?;
                // A mix inside a mix is refused before it is read, so that a file can't nest without end.
                let origin = f.get("origin")?;
                if kind_of(origin, WHAT)? == "Mixed" {
                    let what = "a mixed CO₂ origin inside a mixed origin";
                    return Err(WireDecodeError::refused(RefusalCode::BasisMismatch, what));
                }
                Ok(OriginShare { origin: read_co2_origin(origin)?, share: read_fraction(f.get("share")?)? })
            })?;
            Co2Origin::mixed(shares).map_err(refused)
        }
        // The plan has no unknown origin: CO₂ whose origin cannot be named refuses.
        other => Err(WireDecodeError::refused(
            RefusalCode::BasisMismatch,
            format!("no origin of CO₂ is called {other:?}, and one that cannot be named is refused"),
        )),
    }
}

fn kind(name: &str) -> Json {
    Json::obj(vec![("kind", Json::str(name))])
}

fn kind_of<'a>(value: &'a Json, what: &str) -> Result<&'a str> {
    match value.get("kind") {
        Some(Json::Str(name)) => Ok(name),
        _ => Err(bad(format!("{what} must be an object that names its \"kind\""))),
    }
}

fn fraction(value: Rational) -> Json {
    Json::obj(vec![("numerator", num(value.num())), ("denominator", num(value.den()))])
}

fn read_fraction(value: &Json) -> Result<Rational> {
    let f = Fields::new(value, "a fraction", &["numerator", "denominator"])?;
    let (over, under) = (f.whole("numerator")?, f.whole("denominator")?);
    let found = Rational::new(over, under).map_err(refused)?;
    if (found.num(), found.den()) != (over, under) {
        let what = format!("the fraction {over}/{under} must be reduced and have a denominator above 0");
        return Err(WireDecodeError::refused(RefusalCode::NonCanonicalExactInteger, what));
    }
    Ok(found)
}

const RULES: [(&str, QuantRule); 1] = [("HalfEven", QuantRule::HalfEven)];

/// The receipt of a rounding: the exact value, the whole number of quanta it became, and what was left over, which is
/// the first less the second. `cause` says what was being worked out.
#[must_use]
pub fn receipt(event: &QuantizationEvent, cause: &str) -> Json {
    Json::obj(vec![
        ("resolution", num(event.resolution.quantum)),
        ("rule", word(&RULES, &event.rule)),
        ("input", fraction(event.input)),
        ("output", num(event.output)),
        ("residual", fraction(event.residual)),
        ("cause", Json::str(cause)),
    ])
}
