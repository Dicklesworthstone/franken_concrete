//! The measures §8 types beyond plain quantities: CO₂ basis (ADR-UNIT-10), capacity (ADR-UNIT-08), plant
//! population (ADR-UNIT-09), strength measurands (ADR-UNIT-07), water dosage and state (ADR-UNIT-15) and
//! moisture fractions (ADR-UNIT-06).

use super::rational::Rational;
use super::{Mass, Quantity, Result, UnitError};
use crate::refusal::RefusalCode;

fn basis(axis: &str, a: &impl core::fmt::Debug, b: &impl core::fmt::Debug) -> UnitError {
    UnitError::new(RefusalCode::BasisMismatch, format!("{axis}: {a:?} vs {b:?}"))
}

/// Process CO₂'s carbon source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProcessCarbon {
    /// Carbonate in the raw meal.
    RawCarbonate,
    /// Organic carbon in the raw meal (TOC; Eqs. H-1 to H-5).
    RawOrganic,
}

/// The one CO₂-origin type (IR-28 G04). There is no `Unknown`: an origin that cannot be named refuses 161.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Co2Origin {
    /// Process CO₂.
    Process {
        /// Its carbon source.
        source: ProcessCarbon,
    },
    /// Fossil fuel combustion.
    FossilFuel,
    /// Biogenic fuel combustion.
    BiogenicFuel,
    /// Purchased electricity.
    PurchasedElectricity,
    /// A weighted mix of at least two non-mixed origins whose exact shares sum to 1.
    Mixed {
        /// The shares.
        shares: Vec<OriginShare>,
    },
}

/// One share of a mixed origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OriginShare {
    /// The origin; never `Mixed`.
    pub origin: Co2Origin,
    /// Its exact share.
    pub share: Rational,
}

impl Co2Origin {
    /// A weighted mix.
    ///
    /// # Errors
    /// 161 for fewer than two shares, a nested mix, a share outside (0, 1], or shares that do not sum to 1.
    pub fn mixed(shares: Vec<OriginShare>) -> Result<Self> {
        if shares.len() < 2 {
            return Err(UnitError::new(RefusalCode::BasisMismatch, "a mixed CO₂ origin needs at least two shares"));
        }
        let mut sum = Rational::ZERO;
        for s in &shares {
            if matches!(s.origin, Self::Mixed { .. }) {
                return Err(UnitError::new(RefusalCode::BasisMismatch, "a mixed CO₂ origin inside a mixed origin"));
            }
            if s.share.num() <= 0 || s.share.num() > s.share.den() {
                return Err(UnitError::new(RefusalCode::BasisMismatch, format!("CO₂ origin share {} is outside (0, 1]", s.share)));
            }
            sum = sum.checked_add(s.share)?;
        }
        if sum != Rational::ONE {
            return Err(UnitError::new(RefusalCode::BasisMismatch, format!("CO₂ origin shares sum to {sum}, not 1")));
        }
        Ok(Self::Mixed { shares })
    }

    /// Decodes an origin name.
    ///
    /// # Errors
    /// 161 for any other name, `"unknown"` included.
    pub fn decode(name: &str) -> Result<Self> {
        Ok(match name {
            "process_raw_carbonate" => Self::Process { source: ProcessCarbon::RawCarbonate },
            "process_raw_organic" => Self::Process { source: ProcessCarbon::RawOrganic },
            "fossil_fuel" => Self::FossilFuel,
            "biogenic_fuel" => Self::BiogenicFuel,
            "purchased_electricity" => Self::PurchasedElectricity,
            other => return Err(UnitError::new(RefusalCode::BasisMismatch, format!("CO₂ origin {other:?} cannot be named (no Unknown origin)"))),
        })
    }
}

/// A CO₂ accounting boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Co2Boundary {
    /// GHGRP facility boundary, by rule edition year.
    FacilityGhgrp {
        /// The edition.
        edition: u16,
    },
    /// Product life-cycle stages A1–A3 under a PCR.
    ProductA1A3 {
        /// The product category rule.
        pcr: String,
    },
    /// What leaves the stack.
    PhysicalStack,
}

/// What a CO₂ quantity is per.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Co2Denominator {
    /// A facility-year total.
    FacilityYear,
    /// Per tonne of clinker.
    PerTonneClinker,
    /// Per tonne of cement.
    PerTonneCement,
    /// Per cubic yard of concrete.
    PerCubicYard,
    /// Per cubic metre of concrete.
    PerCubicMetre,
}

/// How a CO₂ quantity was obtained.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Co2Method {
    /// Continuous emissions monitoring.
    Cems,
    /// 40 CFR 98 Subpart H Eq. H-3.
    EqH3,
    /// An inventory method.
    Inventory,
}

/// The basis every CO₂ quantity carries (ADR-UNIT-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Co2Basis {
    /// Origin.
    pub origin: Co2Origin,
    /// Boundary.
    pub boundary: Co2Boundary,
    /// Denominator.
    pub denominator: Co2Denominator,
    /// Method.
    pub method: Co2Method,
}

impl Co2Basis {
    /// The refusal for combining these two bases: any differing axis is 161.
    #[must_use]
    pub fn combine(&self, o: &Self) -> Option<UnitError> {
        if self.origin != o.origin {
            return Some(basis("CO₂ origin", &self.origin, &o.origin));
        }
        if self.boundary != o.boundary {
            return Some(basis("CO₂ boundary", &self.boundary, &o.boundary));
        }
        if self.denominator != o.denominator {
            return Some(basis("CO₂ denominator", &self.denominator, &o.denominator));
        }
        (self.method != o.method).then(|| basis("CO₂ method", &self.method, &o.method))
    }
}

/// The ton basis of a reported figure (ADR-UNIT-04). `Unstated` may label a REPORT row and never calibrates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TonBasis {
    /// 2,000 lb.
    Short,
    /// 1,000 kg.
    Metric,
    /// Not stated by the source.
    Unstated,
}

impl TonBasis {
    /// The unit id, for a stated basis.
    ///
    /// # Errors
    /// 162 for `Unstated`.
    pub fn unit_id(self) -> Result<&'static str> {
        match self {
            Self::Short => Ok("st"),
            Self::Metric => Ok("t"),
            Self::Unstated => Err(UnitError::new(RefusalCode::TonBasisUnstated, "the ton basis is unstated (ADR-UNIT-04)")),
        }
    }
}

/// What a capacity is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapacityProduct {
    /// Clinker.
    Clinker,
    /// Cement.
    Cement,
}

/// Which capacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapacityKind {
    /// Nameplate.
    Nameplate,
    /// Permit ceiling.
    Permitted,
    /// Demonstrated.
    Demonstrated,
    /// Sustainable effective.
    SustainableEffective,
    /// Saleable.
    Saleable,
    /// Observed output.
    ObservedOutput,
}

/// The reference period of a capacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeriodSpec {
    /// An instantaneous rate.
    InstantRate,
    /// A total over a period of this many days.
    PeriodTotal {
        /// Days.
        days: u16,
    },
}

/// Assumed operating hours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatingCalendar {
    /// Hours per year.
    HoursPerYear(u16),
    /// The source does not say.
    NotStated,
}

/// The time unit of a mass rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeUnit {
    /// Per hour.
    Hour,
    /// Per day.
    Day,
    /// Per year.
    Year,
}

/// A capacity's units: tons of a basis per time unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MassRateUnit {
    /// Ton basis.
    pub ton: TonBasis,
    /// Per.
    pub per: TimeUnit,
}

/// How a capacity's uncertainty is expressed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UncertaintySemantics {
    /// A point value.
    Point,
    /// An interval with this coverage, in percent.
    Interval {
        /// Coverage, percent.
        coverage_pct: u8,
    },
    /// A posterior, by reference.
    Posterior {
        /// The posterior's id.
        reference: String,
    },
}

/// The evidence source of a capacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapacitySource {
    /// Disclosed and audited.
    DisclosedAudited,
    /// A permit ceiling.
    PermitCeiling,
    /// The EnSRF posterior of §34.
    PosteriorEnSrf,
    /// A district-share prior.
    DistrictSharePrior,
    /// Not identified.
    Unidentified,
}

/// The canonical capacity measure (ADR-UNIT-08).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityMeasure {
    /// Clinker or cement.
    pub product: CapacityProduct,
    /// Which capacity.
    pub kind: CapacityKind,
    /// Rate or period total.
    pub reference_period: PeriodSpec,
    /// Operating hours.
    pub operating_calendar: OperatingCalendar,
    /// Ton basis over a time unit.
    pub units: MassRateUnit,
    /// Which plant, lines or mills, and what the source includes.
    pub source_scope: String,
    /// Uncertainty semantics.
    pub uncertainty: UncertaintySemantics,
    /// Evidence source.
    pub basis: CapacitySource,
}

/// A capacity value with its measure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capacity {
    /// The value, in `measure.units`.
    pub value: Rational,
    /// The measure.
    pub measure: CapacityMeasure,
}

impl Capacity {
    /// A capacity figure that arrived without a measure.
    ///
    /// # Errors
    /// 166 always: a capacity needs its `CapacityMeasure`.
    pub fn bare(value: Rational) -> Result<Self> {
        Err(UnitError::new(RefusalCode::CapacityBasisUnstated, format!("capacity {value} without a CapacityMeasure")))
    }

    /// Checks this capacity can stand where `want` is required.
    ///
    /// # Errors
    /// 166 for another product or kind; 162 for an unstated or different ton basis; 171 for another reference
    /// period, operating calendar or source scope.
    pub fn require(&self, want: &CapacityMeasure) -> Result<()> {
        let m = &self.measure;
        if m.product != want.product {
            return Err(UnitError::new(RefusalCode::CapacityBasisUnstated, format!("a {:?} capacity used as {:?} capacity", m.product, want.product)));
        }
        if m.kind != want.kind {
            return Err(UnitError::new(RefusalCode::CapacityBasisUnstated, format!("a {:?} capacity used as {:?}", m.kind, want.kind)));
        }
        m.units.ton.unit_id()?;
        if m.units.ton != want.units.ton {
            return Err(UnitError::new(RefusalCode::TonBasisUnstated, format!("a {:?}-ton capacity used as {:?}-ton", m.units.ton, want.units.ton)));
        }
        if m.reference_period != want.reference_period || m.units.per != want.units.per {
            return Err(UnitError::new(
                RefusalCode::SupportMismatch,
                format!("reference period {:?} per {:?} used as {:?} per {:?}", m.reference_period, m.units.per, want.reference_period, want.units.per),
            ));
        }
        if m.operating_calendar != want.operating_calendar {
            return Err(UnitError::new(RefusalCode::SupportMismatch, format!("operating calendar {:?} vs {:?}", m.operating_calendar, want.operating_calendar)));
        }
        if m.source_scope != want.source_scope {
            return Err(UnitError::new(RefusalCode::SupportMismatch, format!("source scope {:?} vs {:?}", m.source_scope, want.source_scope)));
        }
        Ok(())
    }

    /// Capacity offered as demand.
    ///
    /// # Errors
    /// 166 always: capacity is not demand (NL-CON-03).
    pub fn as_demand(&self) -> Result<Rational> {
        Err(UnitError::new(RefusalCode::CapacityBasisUnstated, "capacity used as demand (NL-CON-03)"))
    }
}

/// The population a plant count is drawn from (ADR-UNIT-09; §8.7's table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlantPopulation {
    /// Clinker plants, MYB T5 (93 in 2023).
    MybClinkerPlants,
    /// Cement plants including grinding, MYB T3 (101 in 2023).
    MybCementPlantsWithGrinding,
    /// GHGRP Subpart H reporting facilities (91 in RY2023).
    GhgrpSubpartHFacilities,
    /// MSHA SIC 324100 facility ids, active, idle or intermittent (84).
    MshaSic324100,
    /// NEI 2023 NAICS 327310 sites reporting Hg > 0 (97 of 105).
    Nei327310HgReporting,
    /// MCS 2026 plants in 34 states and PR, grinding-only included (97).
    Mcs2026Plants,
}

/// A plant count with its population.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlantCount {
    /// The count.
    pub n: u32,
    /// The population.
    pub population: PlantPopulation,
}

impl PlantCount {
    /// A count, which must name its population.
    ///
    /// # Errors
    /// 165 for a bare count.
    pub fn new(n: u32, population: Option<PlantPopulation>) -> Result<Self> {
        let population = population.ok_or_else(|| UnitError::new(RefusalCode::PopulationUnstated, format!("a bare plant count of {n}")))?;
        Ok(Self { n, population })
    }

    /// Orders two counts of one population.
    ///
    /// # Errors
    /// 161 for two populations.
    pub fn try_cmp(&self, o: &Self) -> Result<core::cmp::Ordering> {
        if self.population != o.population {
            return Err(basis("plant population", &self.population, &o.population));
        }
        Ok(self.n.cmp(&o.n))
    }
}

/// A strength specimen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Specimen {
    /// 6 × 12 in cylinder.
    Cyl6x12,
    /// 4 × 8 in cylinder.
    Cyl4x8,
}

/// A specimen's cure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cure {
    /// Standard-cured.
    StandardCured,
    /// Field-cured.
    FieldCured,
}

/// Which family a measurand belongs to (G-MEAS-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeasurandFamily {
    /// A contract measurand about specimens or a protocol.
    Contract,
    /// A measurand about the world.
    World,
    /// A submittal claim, not an observation.
    Claim,
}

/// A strength measurand (ADR-UNIT-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrengthMeasurand {
    /// An acceptance test.
    AcceptanceTest {
        /// Specimen.
        specimen: Specimen,
        /// Cure.
        cure: Cure,
        /// Age, days from first cement–water contact.
        age_days: u16,
    },
    /// A C109 mortar cube.
    MortarCube {
        /// Age, days.
        age_days: u16,
    },
    /// A core from an element.
    Core,
    /// A maturity estimate.
    MaturityEstimate,
    /// A mix-design claim.
    MixDesign,
}

impl StrengthMeasurand {
    /// Its family.
    #[must_use]
    pub const fn family(self) -> MeasurandFamily {
        match self {
            Self::AcceptanceTest { .. } | Self::MortarCube { .. } => MeasurandFamily::Contract,
            Self::Core | Self::MaturityEstimate => MeasurandFamily::World,
            Self::MixDesign => MeasurandFamily::Claim,
        }
    }

    /// Checks two results may be pooled: same measurand, specimen, cure and age, with no registered bridge
    /// between sizes or cures at M0 (OPEN-UNIT-2).
    ///
    /// # Errors
    /// 164 otherwise.
    pub fn pool(self, o: Self) -> Result<()> {
        (self == o).then_some(()).ok_or_else(|| UnitError::new(RefusalCode::MeasurandMismatch, format!("{self:?} pooled with {o:?}")))
    }

    /// Checks this measurand can resolve a contract (acceptance) claim.
    ///
    /// # Errors
    /// 405 for a world or claim measurand.
    pub fn resolve_contract(self) -> Result<()> {
        match self.family() {
            MeasurandFamily::Contract => Ok(()),
            f => Err(UnitError::new(RefusalCode::MeasurandFamilyCrossing, format!("a {f:?} measurand {self:?} resolving a Contract claim"))),
        }
    }

    /// Checks this measurand can resolve a claim about the world: the strength of the concrete in the element. A passing
    /// cylinder settles the contract and not that (G-MEAS-1).
    ///
    /// # Errors
    /// 405 for a contract or claim measurand.
    pub fn resolve_world(self) -> Result<()> {
        match self.family() {
            MeasurandFamily::World => Ok(()),
            f => Err(UnitError::new(RefusalCode::MeasurandFamilyCrossing, format!("a {f:?} measurand {self:?} resolving a World claim"))),
        }
    }
}

/// Mixing-water dosage: a Contract measurand, every admitted water source over actual cementitious mass, cumulative
/// and never rewritten (ADR-UNIT-15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaterDosage {
    /// Admitted water, signed by source.
    pub water: Quantity<Mass>,
    /// Actual cementitious mass.
    pub cementitious: Quantity<Mass>,
}

/// The water-phase state: a World measurand (free water over cementitious mass now).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaterState {
    /// Free water now.
    pub free_water: Quantity<Mass>,
    /// Cementitious mass.
    pub cementitious: Quantity<Mass>,
}

impl WaterDosage {
    /// A dosage taken from a state.
    ///
    /// # Errors
    /// 405 always: a state ratio is never the dosage.
    pub fn from_state(_state: &WaterState) -> Result<Self> {
        Err(UnitError::new(RefusalCode::MeasurandFamilyCrossing, "a water-phase state ratio used as the mixing-water dosage (ADR-UNIT-15)"))
    }

    /// The dimensioned w/cm gate: `water ≤ r_max × cementitious`, in mass.
    ///
    /// # Errors
    /// The basis refusal of the two masses, or 172.
    pub fn within(&self, r_max: Rational) -> Result<bool> {
        let lhs = Rational::integer(self.water.quanta());
        let rhs = Rational::integer(self.cementitious.quanta()).checked_mul(r_max)?;
        if self.water.basis().support != self.cementitious.basis().support {
            return Err(UnitError::new(RefusalCode::SupportMismatch, "water and cementitious mass on different supports"));
        }
        let d = lhs.checked_sub(rhs)?;
        Ok(d.num() <= 0)
    }
}

/// Whether a moisture fraction is water over dry solids or over wet total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FractionBasis {
    /// Water / dry solids.
    DryBasis,
    /// Water / wet total.
    WetBasis,
}

/// A moisture fraction with its basis (ADR-UNIT-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoistureFraction {
    /// The fraction.
    pub value: Rational,
    /// Its basis.
    pub basis: FractionBasis,
}

impl MoistureFraction {
    /// Checks the fraction is on `want`.
    ///
    /// # Errors
    /// 161 when it is not; convert with [`super::bridge::moisture_to_dry_basis`].
    pub fn require(self, want: FractionBasis) -> Result<Rational> {
        if self.basis != want {
            return Err(basis("moisture fraction basis", &self.basis, &want));
        }
        Ok(self.value)
    }
}
