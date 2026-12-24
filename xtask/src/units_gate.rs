//! GATE-UNIT-01 (plan §8.11): planted basis errors, positive controls, and `Exact`-bridge round trips.
//!
//! Each planted error is a real call into `fconc-core` that mixes two bases (or omits one), and it passes only when
//! the call refuses with the expected code. The controls make the same calls on agreeing bases and must succeed,
//! so a checker that refuses everything fails the gate. Expected codes are numbers here, not `RefusalCode`
//! variants, so that this file names codes without emitting them (GATE-CONTRACT-01's ownership scan).
//!
//! The corpus is authored for this gate (59 cases over the plan's families). It is not drawn from field data.

use super::kills::Kill;
use super::toml::{self, Value, get};
use super::{CheckRun, violation};
use fconc_core::money::{Currency, Money, PriceBasis, PricePerTon, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::bridge::{self, BRIDGES, BasisBridge, BridgeMethod};
use fconc_core::units::measure::{
    Capacity, CapacityKind, CapacityMeasure, CapacityProduct, CapacitySource, Co2Basis, Co2Boundary, Co2Denominator,
    Co2Method, Co2Origin, Cure, FractionBasis, MassRateUnit, MoistureFraction, OperatingCalendar, OriginShare,
    PeriodSpec, PlantCount, PlantPopulation, ProcessCarbon, Specimen, StrengthMeasurand, TimeUnit, TonBasis,
    UncertaintySemantics, WaterDosage, WaterState,
};
use fconc_core::units::rational::{Rational, Resolution};
use fconc_core::units::{
    Mass, MassBasis, Material, MoistureState, Quantity, Result, Spatial, Support, Temporal, UnitError, Volume,
    VolumeBasis, VolumeOrigin, unit,
};

const MISSED: (&str, &str, i32) = ("GATE-UNIT-01", "PlantedErrorMissed", 8);
const CONTROL: (&str, &str, i32) = ("GATE-UNIT-01", "ControlRefused", 8);
const ROUND_TRIP: (&str, &str, i32) = ("GATE-UNIT-01", "BridgeRoundTripBroken", 8);
const REGISTRY: (&str, &str, i32) = ("GATE-UNIT-01", "BridgeRegistryDisagreement", 8);
const NO_KILL_ROW: (&str, &str, i32) = ("GATE-UNIT-01", "KillRowMissing", 8);

/// The registry path.
pub const BRIDGES_TOML: &str = "registries/bridges.toml";

/// Compares `registries/bridges.toml` with `fconc-core`'s `BRIDGES`, row by row and field by field.
///
/// # Errors
/// A parse error, an unknown table, or a row missing a field.
pub fn bridge_disagreements(text: &str) -> std::result::Result<Vec<String>, String> {
    let doc = toml::parse(text)?;
    let mut out: Vec<String> = Vec::new();
    let mut rows: Vec<Vec<(String, String)>> = Vec::new();
    for (table, keys) in &doc.tables {
        if table != "bridge" {
            return Err(format!("bridges: unknown table [[{table}]]"));
        }
        let mut row: Vec<(String, String)> = Vec::new();
        for (k, v) in keys {
            let v = match v {
                Value::Str(x) => x.clone(),
                Value::Bool(b) => b.to_string(),
                other => return Err(format!("bridges: `{k}` has an unexpected value {other:?}")),
            };
            row.push((k.clone(), v));
        }
        if get(keys, "id").is_none() {
            return Err("bridges: a [[bridge]] row without `id`".to_owned());
        }
        rows.push(row);
    }
    let want = |b: &BasisBridge| -> Vec<(String, String)> {
        let mut r = vec![("id", b.id.to_owned()), ("from", b.from.to_owned()), ("to", b.to.to_owned())];
        match b.method {
            BridgeMethod::Exact => r.push(("method", "exact".to_owned())),
            BridgeMethod::Regulatory { rule, num, den } => {
                r.push(("method", "regulatory".to_owned()));
                r.push(("rule", rule.to_owned()));
                r.push(("constant", format!("{num}/{den}")));
            }
        }
        r.push(("evidence", b.evidence.to_owned()));
        r.push(("usable", b.usable.to_string()));
        r.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
    };
    for b in &BRIDGES {
        match rows.iter().find(|r| r.iter().any(|(k, v)| k == "id" && v == b.id)) {
            None => out.push(format!("{} is in BRIDGES and not in {BRIDGES_TOML}", b.id)),
            Some(r) if *r != want(b) => out.push(format!("{}: {BRIDGES_TOML} has {r:?}, BRIDGES has {:?}", b.id, want(b))),
            Some(_) => {}
        }
    }
    for r in &rows {
        let id = r.iter().find(|(k, _)| k == "id").map_or("", |(_, v)| v.as_str());
        if !BRIDGES.iter().any(|b| b.id == id) {
            out.push(format!("{id} is in {BRIDGES_TOML} and not in BRIDGES"));
        }
    }
    Ok(out)
}

/// One planted basis error.
pub struct Planted {
    /// Its id.
    pub id: &'static str,
    /// Its family.
    pub family: &'static str,
    /// The refusal number it must raise.
    pub expect: u16,
    /// The call.
    pub run: fn() -> Result<()>,
}

/// One positive control.
pub struct Control {
    /// Its id.
    pub id: &'static str,
    /// The call, which must succeed.
    pub run: fn() -> Result<()>,
}

const PLANT: Support = Support { spatial: Spatial::Plant, temporal: Temporal::Period };

fn kg(n: i128, material: Material, moisture: MoistureState) -> Result<Quantity<Mass>> {
    Quantity::from_units(n, "kg", MassBasis::new(material, moisture, PLANT)?)
}

fn on(n: i128, material: Material, support: Support) -> Result<Quantity<Mass>> {
    Quantity::from_units(n, "kg", MassBasis::new(material, MoistureState::OvenDry, support)?)
}

fn usd(major: i128, year: PriceYear, basis: PriceBasis) -> Result<Money> {
    Money::from_major(Rational::integer(major), Currency::Usd, year, basis)
}

const fn y(year: u16) -> PriceYear {
    PriceYear::Nominal { year }
}

fn dry(num: i128, den: i128) -> Result<MoistureFraction> {
    Ok(MoistureFraction { value: Rational::new(num, den)?, basis: FractionBasis::DryBasis })
}

fn wet(num: i128, den: i128) -> Result<MoistureFraction> {
    Ok(MoistureFraction { value: Rational::new(num, den)?, basis: FractionBasis::WetBasis })
}

fn measure(product: CapacityProduct, kind: CapacityKind, ton: TonBasis) -> CapacityMeasure {
    CapacityMeasure {
        product,
        kind,
        reference_period: PeriodSpec::PeriodTotal { days: 365 },
        operating_calendar: OperatingCalendar::HoursPerYear(8_000),
        units: MassRateUnit { ton, per: TimeUnit::Year },
        source_scope: "plant, both kilns".to_owned(),
        uncertainty: UncertaintySemantics::Point,
        basis: CapacitySource::DisclosedAudited,
    }
}

fn clinker_nameplate() -> Capacity {
    Capacity {
        value: Rational::integer(1_200_000),
        measure: measure(CapacityProduct::Clinker, CapacityKind::Nameplate, TonBasis::Metric),
    }
}

fn want(edit: fn(&mut CapacityMeasure)) -> Result<()> {
    let mut m = measure(CapacityProduct::Clinker, CapacityKind::Nameplate, TonBasis::Metric);
    edit(&mut m);
    clinker_nameplate().require(&m)
}

fn co2(origin: Co2Origin, boundary: Co2Boundary, denominator: Co2Denominator, method: Co2Method) -> Quantity<Mass> {
    Quantity::from_quanta(1_000_000_000_000, MassBasis::co2(Co2Basis { origin, boundary, denominator, method }, PLANT))
}

fn ghgrp(origin: Co2Origin) -> Quantity<Mass> {
    co2(origin, Co2Boundary::FacilityGhgrp { edition: 2023 }, Co2Denominator::FacilityYear, Co2Method::EqH3)
}

const CARBONATE: Co2Origin = Co2Origin::Process { source: ProcessCarbon::RawCarbonate };

fn count(n: u32, p: PlantPopulation) -> Result<PlantCount> {
    PlantCount::new(n, Some(p))
}

fn volume(origin: VolumeOrigin) -> Quantity<Volume> {
    Quantity::from_quanta(764_554_857_984, VolumeBasis { material: Material::Concrete, origin, support: PLANT })
}

const fn cyl(specimen: Specimen, cure: Cure, age_days: u16) -> StrengthMeasurand {
    StrengthMeasurand::AcceptanceTest { specimen, cure, age_days }
}

const STD28: StrengthMeasurand = cyl(Specimen::Cyl6x12, Cure::StandardCured, 28);

fn done<T>(r: Result<T>) -> Result<()> {
    r.map(|_| ())
}

/// The code a control reports when a call succeeds with the wrong answer: 161, looked up by number so that this file
/// emits nothing.
fn unexpected() -> RefusalCode {
    RefusalCode::from_number(161).unwrap_or(RefusalCode::ALL[0])
}

/// The 59 planted basis errors.
#[must_use]
pub fn planted() -> Vec<Planted> {
    use CapacityKind as K;
    use MoistureState::{AsBatched, OvenDry, Ssd};
    let p = |id, family, expect, run| Planted { id, family, expect, run };
    vec![
        // Ton basis (ADR-UNIT-04).
        p("PE-TON-01", "ton", 162, || done(unit("ton", "mass"))),
        p("PE-TON-02", "ton", 162, || done(unit("tons", "mass"))),
        p("PE-TON-03", "ton", 162, || done(TonBasis::Unstated.unit_id())),
        p("PE-TON-04", "ton", 162, || {
            let price = PricePerTon { price: usd(150, y(2023), PriceBasis::MillNet)?, ton: TonBasis::Unstated };
            done(price.cost(&kg(1_000, Material::Cement, OvenDry)?, None))
        }),
        p("PE-TON-05", "ton", 162, || done(bridge::tons(Rational::integer(10), TonBasis::Unstated, TonBasis::Metric))),
        p("PE-TON-06", "ton", 162, || done(bridge::tons(Rational::integer(10), TonBasis::Short, TonBasis::Unstated))),
        // Price (ADR-UNIT-11).
        p("PE-PRICE-01", "price", 161, || {
            let cad = Money::from_major(Rational::integer(10), Currency::Cad, y(2023), PriceBasis::MillNet)?;
            done(usd(10, y(2023), PriceBasis::MillNet)?.checked_add(&cad))
        }),
        p("PE-PRICE-02", "price", 161, || done(usd(10, y(2023), PriceBasis::MillNet)?.checked_add(&usd(10, y(2024), PriceBasis::MillNet)?))),
        p("PE-PRICE-03", "price", 161, || {
            let real = PriceYear::Real { base_year: 2023, deflator: "PPI-cement".to_owned() };
            done(usd(10, y(2023), PriceBasis::MillNet)?.checked_add(&usd(10, real, PriceBasis::MillNet)?))
        }),
        p("PE-PRICE-04", "price", 161, || done(usd(10, y(2023), PriceBasis::MillNet)?.checked_add(&usd(10, y(2023), PriceBasis::Delivered)?))),
        p("PE-PRICE-05", "price", 161, || done(usd(82, y(2023), PriceBasis::FobPlant)?.try_cmp(&usd(82, y(2023), PriceBasis::FobPort)?))),
        p("PE-PRICE-06", "price", 170, || done(usd(46, PriceYear::Unstated, PriceBasis::Delivered)?.for_calibration().map(Money::quanta))),
        p("PE-PRICE-07", "price", 170, || {
            let price = PricePerTon { price: usd(150, PriceYear::Unstated, PriceBasis::MillNet)?, ton: TonBasis::Metric };
            let (cost, _) = price.cost(&kg(1_000, Material::Cement, OvenDry)?, None)?;
            done(cost.for_calibration().map(Money::quanta))
        }),
        // Capacity: kind, product and period (ADR-UNIT-08; FX-CAP-MEAS-01 is PE-CAP-02..04).
        p("PE-CAP-01", "capacity", 166, || done(Capacity::bare(Rational::integer(1_200_000)))),
        p("PE-CAP-02", "capacity", 166, || {
            let cement = Capacity { value: Rational::integer(1_300_000), measure: measure(CapacityProduct::Cement, K::Nameplate, TonBasis::Metric) };
            cement.require(&measure(CapacityProduct::Clinker, K::Nameplate, TonBasis::Metric))
        }),
        p("PE-CAP-03", "capacity", 171, || want(|m| m.reference_period = PeriodSpec::InstantRate)),
        p("PE-CAP-04", "capacity", 162, || {
            let short = Capacity { value: Rational::integer(1_300_000), measure: measure(CapacityProduct::Clinker, K::Nameplate, TonBasis::Short) };
            short.require(&measure(CapacityProduct::Clinker, K::Nameplate, TonBasis::Metric))
        }),
        p("PE-CAP-05", "capacity", 166, || want(|m| m.kind = K::Demonstrated)),
        p("PE-CAP-06", "capacity", 166, || {
            let observed = Capacity { value: Rational::integer(900_000), measure: measure(CapacityProduct::Clinker, K::ObservedOutput, TonBasis::Metric) };
            observed.require(&measure(CapacityProduct::Clinker, K::SustainableEffective, TonBasis::Metric))
        }),
        p("PE-CAP-07", "capacity", 166, || done(clinker_nameplate().as_demand())),
        p("PE-CAP-08", "capacity", 171, || want(|m| m.operating_calendar = OperatingCalendar::HoursPerYear(8_760))),
        p("PE-CAP-09", "capacity", 171, || want(|m| m.source_scope = "kiln 1".to_owned())),
        p("PE-CAP-10", "capacity", 162, || {
            let unstated = Capacity { value: Rational::integer(1_200_000), measure: measure(CapacityProduct::Clinker, K::Nameplate, TonBasis::Unstated) };
            unstated.require(&measure(CapacityProduct::Clinker, K::Nameplate, TonBasis::Unstated))
        }),
        // Moisture (ADR-UNIT-06).
        p("PE-MOIST-01", "moisture", 161, || done(kg(500, Material::Aggregate, OvenDry)?.checked_add(&kg(500, Material::Aggregate, AsBatched)?))),
        p("PE-MOIST-02", "moisture", 161, || done(kg(500, Material::Aggregate, Ssd)?.try_cmp(&kg(500, Material::Aggregate, OvenDry)?))),
        p("PE-MOIST-03", "moisture", 161, || done(wet(5, 100)?.require(FractionBasis::DryBasis))),
        p("PE-MOIST-04", "moisture", 161, || done(bridge::from_oven_dry(&kg(500, Material::Aggregate, OvenDry)?, AsBatched, wet(5, 100)?, Resolution { quantum: 1 }))),
        p("PE-MOIST-05", "moisture", 163, || done(bridge::to_oven_dry(&kg(500, Material::Aggregate, OvenDry)?, dry(6, 100)?, Resolution { quantum: 1 }))),
        p("PE-MOIST-06", "moisture", 163, || done(bridge::from_oven_dry(&kg(500, Material::Aggregate, AsBatched)?, Ssd, dry(12, 1000)?, Resolution { quantum: 1 }))),
        p("PE-MOIST-07", "moisture", 163, || done(bridge::moisture_fraction(wet(1, 1)?, FractionBasis::DryBasis))),
        p("PE-MOIST-08", "moisture", 161, || {
            done(bridge::surface_water(&kg(500, Material::Aggregate, OvenDry)?, dry(6, 100)?, wet(12, 1000)?, Resolution { quantum: 1 }))
        }),
        // Material.
        p("PE-MAT-01", "material", 161, || done(kg(1, Material::Clinker, OvenDry)?.checked_add(&kg(1, Material::Cement, OvenDry)?))),
        p("PE-MAT-02", "material", 161, || done(kg(1, Material::Cement, OvenDry)?.try_cmp(&kg(1, Material::Concrete, OvenDry)?))),
        p("PE-MAT-03", "material", 161, || done(kg(1, Material::Aggregate, AsBatched)?.checked_sub(&kg(1, Material::Water, AsBatched)?))),
        // Specimen and measurand family (ADR-UNIT-07; G-MEAS-1).
        p("PE-SPEC-01", "specimen", 164, || STD28.pool(cyl(Specimen::Cyl4x8, Cure::StandardCured, 28))),
        p("PE-SPEC-02", "specimen", 164, || STD28.pool(cyl(Specimen::Cyl6x12, Cure::FieldCured, 28))),
        p("PE-SPEC-03", "specimen", 164, || STD28.pool(cyl(Specimen::Cyl6x12, Cure::StandardCured, 7))),
        p("PE-SPEC-04", "specimen", 164, || STD28.pool(StrengthMeasurand::MortarCube { age_days: 28 })),
        p("PE-SPEC-05", "specimen", 405, || StrengthMeasurand::Core.resolve_contract()),
        p("PE-SPEC-06", "specimen", 405, || StrengthMeasurand::MaturityEstimate.resolve_contract()),
        p("PE-SPEC-07", "specimen", 405, || StrengthMeasurand::MixDesign.resolve_contract()),
        // CO₂ scope (ADR-UNIT-10).
        p("PE-CO2-01", "co2", 161, || done(ghgrp(CARBONATE).checked_add(&ghgrp(Co2Origin::FossilFuel)))),
        p("PE-CO2-02", "co2", 161, || {
            let a1a3 = co2(CARBONATE, Co2Boundary::ProductA1A3 { pcr: "NSF PCR cement 2023".to_owned() }, Co2Denominator::FacilityYear, Co2Method::EqH3);
            done(ghgrp(CARBONATE).checked_add(&a1a3))
        }),
        p("PE-CO2-03", "co2", 161, || {
            let cems = co2(CARBONATE, Co2Boundary::FacilityGhgrp { edition: 2023 }, Co2Denominator::FacilityYear, Co2Method::Cems);
            done(ghgrp(CARBONATE).checked_add(&cems))
        }),
        p("PE-CO2-04", "co2", 161, || {
            let b = Co2Boundary::FacilityGhgrp { edition: 2023 };
            let a = co2(CARBONATE, b.clone(), Co2Denominator::PerTonneClinker, Co2Method::EqH3);
            done(a.try_cmp(&co2(CARBONATE, b, Co2Denominator::PerTonneCement, Co2Method::EqH3)))
        }),
        p("PE-CO2-05", "co2", 168, || {
            let a = co2(CARBONATE, Co2Boundary::FacilityGhgrp { edition: 2023 }, Co2Denominator::PerTonneClinker, Co2Method::EqH3);
            done(a.checked_add(&a.clone()))
        }),
        p("PE-CO2-06", "co2", 161, || done(Co2Origin::decode("unknown"))),
        p("PE-CO2-07", "co2", 161, || {
            let share = |origin, n| Ok::<_, UnitError>(OriginShare { origin, share: Rational::new(n, 8)? });
            done(Co2Origin::mixed(vec![share(CARBONATE, 3)?, share(Co2Origin::FossilFuel, 3)?]))
        }),
        p("PE-CO2-08", "co2", 161, || done(MassBasis::new(Material::Co2, OvenDry, PLANT))),
        // Plant population (ADR-UNIT-09).
        p("PE-POP-01", "population", 165, || done(PlantCount::new(93, None))),
        p("PE-POP-02", "population", 161, || done(count(93, PlantPopulation::MybClinkerPlants)?.try_cmp(&count(91, PlantPopulation::GhgrpSubpartHFacilities)?))),
        p("PE-POP-03", "population", 161, || done(count(84, PlantPopulation::MshaSic324100)?.try_cmp(&count(97, PlantPopulation::Nei327310HgReporting)?))),
        p("PE-POP-04", "population", 161, || done(count(97, PlantPopulation::Mcs2026Plants)?.try_cmp(&count(101, PlantPopulation::MybCementPlantsWithGrinding)?))),
        // Water dosage versus water-phase state (ADR-UNIT-15).
        p("PE-WATER-01", "water", 405, || {
            let state = WaterState { free_water: kg(120, Material::Water, AsBatched)?, cementitious: kg(256, Material::Cement, OvenDry)? };
            done(WaterDosage::from_state(&state))
        }),
        p("PE-WATER-02", "water", 171, || {
            let load = Support { spatial: Spatial::Load, temporal: Temporal::Interval };
            let dose = WaterDosage { water: on(120, Material::Water, Support { spatial: Spatial::Load, temporal: Temporal::Instant })?, cementitious: on(256, Material::Cement, load)? };
            done(dose.within(Rational::new(45, 100)?))
        }),
        // Support (§8.7).
        p("PE-SUP-01", "support", 171, || {
            let facility = Support { spatial: Spatial::Facility, temporal: Temporal::Period };
            done(on(1, Material::Clinker, PLANT)?.checked_add(&on(1, Material::Clinker, facility)?))
        }),
        p("PE-SUP-02", "support", 171, || {
            let instant = Support { spatial: Spatial::Plant, temporal: Temporal::Instant };
            done(on(1, Material::Clinker, PLANT)?.try_cmp(&on(1, Material::Clinker, instant)?))
        }),
        // Volume (§8.4; G-YIELD-3).
        p("PE-VOL-01", "volume", 167, || done(volume(VolumeOrigin::Reported).checked_add(&volume(VolumeOrigin::Reported)))),
        p("PE-VOL-02", "volume", 167, || done(volume(VolumeOrigin::FromMass).checked_add(&volume(VolumeOrigin::Reported)))),
    ]
}

/// The positive controls: the same calls on agreeing bases.
#[must_use]
pub fn controls() -> Vec<Control> {
    use MoistureState::{AsBatched, OvenDry};
    let c = |id, run| Control { id, run };
    vec![
        c("OK-TON", || done(bridge::tons(Rational::integer(1), TonBasis::Short, TonBasis::Metric))),
        c("OK-PRICE", || {
            let price = PricePerTon { price: usd(150, y(2023), PriceBasis::MillNet)?, ton: TonBasis::Metric };
            let (cost, _) = price.cost(&kg(1_000, Material::Cement, OvenDry)?, None)?;
            done(cost.for_calibration()?.checked_add(&usd(10, y(2023), PriceBasis::MillNet)?))
        }),
        c("OK-CAP", || want(|_| ())),
        c("OK-MOIST", || {
            let (wetm, _) = bridge::from_oven_dry(&kg(500, Material::Aggregate, OvenDry)?, AsBatched, dry(6, 100)?, Resolution { quantum: 1 })?;
            done(wetm.checked_add(&kg(1, Material::Aggregate, AsBatched)?))
        }),
        c("OK-FRACTION", || done(bridge::moisture_fraction(wet(5, 100)?, FractionBasis::DryBasis)?.require(FractionBasis::DryBasis))),
        c("OK-MAT", || done(kg(1, Material::Clinker, OvenDry)?.checked_add(&kg(1, Material::Clinker, OvenDry)?))),
        c("OK-SPEC", || {
            STD28.pool(STD28)?;
            StrengthMeasurand::Core.resolve_world()?;
            StrengthMeasurand::MaturityEstimate.resolve_world()?;
            STD28.resolve_contract()
        }),
        c("OK-CO2", || done(ghgrp(CARBONATE).checked_add(&ghgrp(CARBONATE)))),
        c("OK-CO2-MIX", || {
            let share = |origin, n| Ok::<_, UnitError>(OriginShare { origin, share: Rational::new(n, 8)? });
            done(Co2Origin::mixed(vec![share(CARBONATE, 5)?, share(Co2Origin::FossilFuel, 3)?]))
        }),
        c("OK-POP", || done(count(93, PlantPopulation::MybClinkerPlants)?.try_cmp(&count(92, PlantPopulation::MybClinkerPlants)?))),
        c("OK-WATER", || {
            // 110 kg over 256 kg is 0.4297, within 0.45; `within` returning false would fail the control.
            let dose = WaterDosage { water: kg(110, Material::Water, AsBatched)?, cementitious: kg(256, Material::Cement, OvenDry)? };
            dose.within(Rational::new(45, 100)?).map(|ok| ok.then_some(()))?.ok_or_else(|| UnitError::new(unexpected(), "110/256 judged above 0.45"))
        }),
        c("OK-VOL", || done(volume(VolumeOrigin::FromMass).checked_add(&volume(VolumeOrigin::FromMass)))),
    ]
}

/// SplitMix64.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    /// The next value.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `[lo, hi]`.
    pub fn range(&mut self, lo: i128, hi: i128) -> i128 {
        let span = u128::try_from(hi - lo).unwrap_or(0) + 1;
        lo + i128::try_from(u128::from(self.next_u64()) % span).unwrap_or(0)
    }
}

/// One bridge pair's round trips: `(pair, trials, first mismatch)`.
pub type Trips = (&'static str, u32, Option<String>);

/// Runs `n` random round trips through each pair of `Exact` bridges.
#[must_use]
pub fn round_trips(seed: u64, n: u32) -> Vec<Trips> {
    let mut rng = Rng(seed);
    let mut out: Vec<Trips> = Vec::new();
    let mut pair = |name: &'static str, f: &mut dyn FnMut(&mut Rng) -> std::result::Result<(), String>| {
        let mut first = None;
        for _ in 0..n {
            if let Err(e) = f(&mut rng) {
                first = Some(e);
                break;
            }
        }
        out.push((name, n, first));
    };
    pair("exact-st-t / exact-t-st", &mut |r| {
        let x = Rational::new(r.range(-1_000_000_000_000_000_000, 1_000_000_000_000_000_000), r.range(1, 1_000_000)).map_err(|e| e.to_string())?;
        let back = bridge::tons(x, TonBasis::Short, TonBasis::Metric).and_then(|t| bridge::tons(t, TonBasis::Metric, TonBasis::Short)).map_err(|e| e.to_string())?;
        if back == x { Ok(()) } else { Err(format!("{x} st came back as {back}")) }
    });
    pair("moisture-wet-dry / moisture-dry-wet", &mut |r| {
        let den = r.range(1, 1_000_000_000_000);
        let f = wet(r.range(0, den - 1), den).map_err(|e| e.to_string())?;
        let back = bridge::moisture_fraction(f, FractionBasis::DryBasis).and_then(|d| bridge::moisture_fraction(d, FractionBasis::WetBasis)).map_err(|e| e.to_string())?;
        if back == f { Ok(()) } else { Err(format!("{f:?} came back as {back:?}")) }
    });
    for (name, to) in [("mass-dry-batched / mass-batched-dry", MoistureState::AsBatched), ("mass-dry-ssd / mass-ssd-dry", MoistureState::Ssd)] {
        pair(name, &mut |r| {
            let res = Resolution { quantum: 1 };
            let d = Quantity::from_quanta(r.range(0, 1_000_000_000_000_000_000), MassBasis::new(Material::Aggregate, MoistureState::OvenDry, PLANT).map_err(|e| e.to_string())?);
            let f = dry(r.range(0, 300), 1_000).map_err(|e| e.to_string())?;
            let (moved, _) = bridge::from_oven_dry(&d, to, f, res).map_err(|e| e.to_string())?;
            let (back, _) = bridge::to_oven_dry(&moved, f, res).map_err(|e| e.to_string())?;
            if back == d { Ok(()) } else { Err(format!("{} µg at {} came back as {}", d.quanta(), f.value, back.quanta())) }
        });
    }
    out
}

/// KILL-UNIT-1's evaluation (plan §8.11; §36.4): `(fired, text)`.
///
/// The trigger is that basis checks catch no planted error that plain dimensional units miss. Here the dimension
/// is a type, so plain dimensional units catch exactly the caught cases whose expected code is 160. When the kill
/// fires, the text is its disposition: class and bound, quarantine, fallback, the fallback gates' state and so
/// whether the default residual exit holds, and reentry.
///
/// What the corpus tries is a basis checked at run time, which is the fallback. While the registry says that the kill
/// is in force, because the basis was never made a type, those catches do not speak against it: the text gives the
/// registry's reason and the same disposition.
#[must_use]
pub fn kill_unit_1(row: &Kill, caught: usize, dimensional: usize, total: usize, fallback_green: bool) -> (bool, String) {
    let extra = caught.saturating_sub(dimensional);
    let in_force = !row.in_force.is_empty();
    if extra > 0 && !in_force {
        return (false, format!("not fired: extra catches {extra} of {total}; {} needs 0 extra ({})", row.class, row.bound));
    }
    let gates = row.fallback_gates.join(", ");
    let state = if fallback_green { "green" } else { "not green" };
    let exit = if fallback_green { "holds" } else { "does not hold" };
    let why = if in_force { format!("in force {}", row.in_force) } else { format!("fired: {} ({})", row.class, row.bound) };
    (
        true,
        format!(
            "{why}; quarantine: {}; fallback: {}; fallback gates {gates}: {state}; residual exit {}: {exit}; reentry: {}",
            row.quarantine, row.fallback, row.residual_exit, row.reentry
        ),
    )
}

/// GATE-UNIT-01 over the shipped corpus: see [`check_corpus`].
///
/// # Errors
/// What [`bridge_disagreements`] refuses.
pub fn check_units(bridges_toml: &str, kills: &[Kill], seed: u64, n: u32) -> std::result::Result<CheckRun, String> {
    check_corpus(bridges_toml, kills, &planted(), &controls(), seed, n)
}

/// GATE-UNIT-01: the bridge registry agrees with the code, every planted error is refused with its code, every
/// control is accepted, and every `Exact` bridge pair round-trips on `n` random values from `seed`. The record also
/// carries KILL-UNIT-1's evaluation from its `registries/kills.toml` row.
///
/// # Errors
/// What [`bridge_disagreements`] refuses.
pub fn check_corpus(
    bridges_toml: &str,
    kills: &[Kill],
    cases: &[Planted],
    ctl: &[Control],
    seed: u64,
    n: u32,
) -> std::result::Result<CheckRun, String> {
    let mut run = CheckRun::default();
    let disagree = bridge_disagreements(bridges_toml)?;
    run.step("bridge registry", format!("{} rows in BRIDGES; {} disagreements", BRIDGES.len(), disagree.len()));
    for d in disagree {
        run.violations.push(violation(REGISTRY, d));
    }
    let (mut caught, mut dimensional) = (0usize, 0usize);
    let name = |n: u16| RefusalCode::from_number(n).map_or("?", RefusalCode::name);
    for c in cases {
        match (c.run)() {
            Err(e) if e.code.number() == c.expect => {
                caught += 1;
                dimensional += usize::from(c.expect == 160);
                run.step(c.id, format!("{} refused {} {}", c.family, e.code, e.code.name()));
            }
            Err(e) => run.violations.push(violation(MISSED, format!("{}: refused {} {}, expected {} {}: {}", c.id, e.code, e.code.name(), c.expect, name(c.expect), e.detail))),
            Ok(()) => run.violations.push(violation(MISSED, format!("{}: accepted, expected refusal {} {}", c.id, c.expect, name(c.expect)))),
        }
    }
    let mut accepted = 0usize;
    for c in ctl {
        match (c.run)() {
            Ok(()) => {
                accepted += 1;
                run.step(c.id, "accepted");
            }
            Err(e) => run.violations.push(violation(CONTROL, format!("{}: {e}", c.id))),
        }
    }
    let exact = BRIDGES.iter().filter(|b| b.method == BridgeMethod::Exact).count();
    let trips = round_trips(seed, n);
    let mut clean = 0usize;
    for (pair, trials, first) in &trips {
        match first {
            None => {
                clean += 1;
                run.step(pair, format!("{trials} round trips, bit-exact"));
            }
            Some(e) => run.violations.push(violation(ROUND_TRIP, format!("{pair}: {e}"))),
        }
    }
    run.arith.push(("planted".to_owned(), format!("{caught} of {} planted basis errors refused with the expected code; pass rule: all", cases.len())));
    run.arith.push((
        "KILL-UNIT-1 trigger".to_owned(),
        format!(
            "plain dimensional units catch {dimensional} of {}; basis checks at run time catch {caught}; extra catches {}; trigger (0 extra) {}",
            cases.len(),
            caught.saturating_sub(dimensional),
            if caught > dimensional { "not met" } else { "met" }
        ),
    ));
    run.arith.push(("controls".to_owned(), format!("{accepted} of {} positive controls accepted; pass rule: all", ctl.len())));
    run.arith.push((
        "round trips".to_owned(),
        format!("{clean} of {} Exact bridge pairs ({exact} Exact bridges) bit-exact on {n} values each, seed {seed:#018x}; pass rule: all", trips.len()),
    ));
    // The fallback's gate is this gate, judged on everything above.
    let green = run.violations.is_empty();
    match kills.iter().find(|k| k.id == "KILL-UNIT-1") {
        Some(row) => {
            let (_, text) = kill_unit_1(row, caught, dimensional, cases.len(), green);
            run.arith.push(("KILL-UNIT-1 disposition".to_owned(), text));
        }
        None => run.violations.push(violation(NO_KILL_ROW, "registries/kills.toml has no KILL-UNIT-1 row".to_owned())),
    }
    Ok(run)
}
