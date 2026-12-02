//! Exact simulation batch water, on the oven-dry aggregate basis (§18.6, ADR-MAT-12).
//!
//! The dosage counts every water source against actual cementitious mass using the signed
//! SSD correction. Custody counts *all* water, including initially absorbed water and unmelted
//! ice. Neither a phase transfer nor a concentration of recycled solids can amend the dosage.

use crate::refusal::RefusalCode;
use crate::units::{Rational, Result, UnitError};

/// The observed water and SSD capacity of one aggregate lot, both per kg of oven-dry mineral.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AggregateMoisture {
    /// Oven-dry mineral in this batch, kg.
    pub oven_dry_kg: Rational,
    /// Actual water mass / oven-dry mass (not a percentage).
    pub moisture: Rational,
    /// Water mass at SSD / oven-dry mass.
    pub absorption: Rational,
}

/// Actual quantities at batching. Explicit zero declares that a source contributes nothing.
/// An absent measurement for a registered source refuses 198.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchWaterInput {
    /// Actual cementitious material in the load, kg.
    pub cementitious_kg: Rational,
    /// Metered liquid batch water, excluding the separately listed sources.
    pub metered_kg: Option<Rational>,
    /// Ice water equivalent, kg.
    pub ice_kg: Option<Rational>,
    /// Water carried in the admixtures, kg.
    pub admixture_water_kg: Option<Rational>,
    /// Liquid fraction of retained wash water, kg.
    pub wash_water_kg: Option<Rational>,
    /// Solids carried along with that wash water, kg.
    pub wash_solids_kg: Option<Rational>,
    /// Aggregate lots in batch order. An empty list denotes no aggregate.
    pub aggregates: Vec<AggregateMoisture>,
}

/// Physical uptake at batching for aggregate below SSD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UptakeTiming {
    /// Transfer the entire deficit from mobile water at batching.
    Immediate,
    /// Subsequent explicit transfers fill the deficit.
    Delayed,
}

/// One physical transfer with explicit source and destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterTransfer {
    /// Ice to mobile.
    MeltIce,
    /// Mobile to chemically bound.
    Bind,
    /// Mobile to bleed.
    Bleed,
    /// Mobile to evaporated.
    Evaporate,
    /// Mobile to a specific aggregate lot, up to that lot's remaining deficit.
    AggregateUptake {
        /// Zero-based index in the batch aggregate list.
        aggregate: usize,
    },
}

/// Physical compartments of this batch. All mass fields use kg.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaterPhaseState {
    /// Liquid mobile pore water.
    pub mobile_kg: Rational,
    /// Water in aggregate pores.
    pub absorbed_kg: Rational,
    /// Unmelted ice.
    pub ice_kg: Rational,
    /// Chemically bound water.
    pub bound_kg: Rational,
    /// Water separated by bleeding.
    pub bleed_kg: Rational,
    /// Water that has evaporated, retained here to close custody.
    pub evaporated_kg: Rational,
    /// Non-water solids carried by wash water.
    pub wash_solids_kg: Rational,
}

impl WaterPhaseState {
    /// Sum of water compartments, excluding wash solids.
    pub fn total_water_kg(&self) -> Result<Rational> {
        self.mobile_kg
            .checked_add(self.absorbed_kg)?
            .checked_add(self.ice_kg)?
            .checked_add(self.bound_kg)?
            .checked_add(self.bleed_kg)?
            .checked_add(self.evaporated_kg)
    }
}

/// Field addition already recorded by an external authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldWaterRecord {
    /// Stable reference to the addition.
    pub record: String,
    /// Reference to the authority for this addition.
    pub authority: String,
    /// Water actually added, kg.
    pub kg: Rational,
}

/// Closed batch inventory and cumulative dosage. Phase state can change only through conserving transfers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaterBatch {
    input: BatchWaterInput,
    correction_kg: Rational,
    dosage_kg: Rational,
    total_kg: Rational,
    phases: WaterPhaseState,
    deficits_kg: Vec<Rational>,
    additions: Vec<FieldWaterRecord>,
}

fn physical_error(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::ConservationViolation, detail)
}

fn nonnegative(kg: Rational, detail: &str) -> Result<Rational> {
    if kg < Rational::ZERO { Err(physical_error(detail)) } else { Ok(kg) }
}

fn source(kg: Option<Rational>, name: &str) -> Result<Rational> {
    let mass = kg.ok_or_else(|| UnitError::new(RefusalCode::WaterSourcesIncomplete, format!("missing {name}")))?;
    nonnegative(mass, &format!("negative {name}"))
}

impl WaterBatch {
    /// Weigh every source and establish the initial dosage and physical inventory. The signed
    /// dosage correction uses the SSD reference for both uptake timings; the physical transfers differ.
    pub fn new(input: BatchWaterInput, timing: UptakeTiming) -> Result<Self> {
        if input.cementitious_kg <= Rational::ZERO {
            return Err(UnitError::new(RefusalCode::OutsideValidityBox, "actual cementitious mass must be positive"));
        }
        let metered = source(input.metered_kg, "metered water")?;
        let ice_kg = source(input.ice_kg, "ice")?;
        let admix = source(input.admixture_water_kg, "admixture water")?;
        let wash_water = source(input.wash_water_kg, "retained wash water")?;
        let wash_solids_kg = source(input.wash_solids_kg, "retained wash solids")?;
        let liquid = metered.checked_add(admix)?.checked_add(wash_water)?;
        let mut phases = WaterPhaseState {
            mobile_kg: liquid,
            absorbed_kg: Rational::ZERO,
            ice_kg,
            bound_kg: Rational::ZERO,
            bleed_kg: Rational::ZERO,
            evaporated_kg: Rational::ZERO,
            wash_solids_kg,
        };
        let mut correction_kg = Rational::ZERO;
        let mut deficits_kg = Vec::with_capacity(input.aggregates.len());
        for lot in &input.aggregates {
            let dry = nonnegative(lot.oven_dry_kg, "negative oven-dry aggregate")?;
            let moisture = nonnegative(lot.moisture, "negative dry-basis moisture fraction")?;
            let absorption = nonnegative(lot.absorption, "negative dry-basis absorption fraction")?;
            let actual = dry.checked_mul(moisture)?;
            let capacity = dry.checked_mul(absorption)?;
            let absorbed = actual.min(capacity);
            phases.absorbed_kg = phases.absorbed_kg.checked_add(absorbed)?;
            phases.mobile_kg = phases.mobile_kg.checked_add(actual.checked_sub(absorbed)?)?;
            correction_kg = correction_kg.checked_add(actual.checked_sub(capacity)?)?;
            deficits_kg.push(capacity.checked_sub(absorbed)?);
        }
        let dosage_kg = nonnegative(liquid.checked_add(ice_kg)?.checked_add(correction_kg)?, "negative SSD dosage")?;
        dosage_kg.checked_div(input.cementitious_kg)?;
        let total_kg = phases.total_water_kg()?;
        let mut batch = Self { input, correction_kg, dosage_kg, total_kg, phases, deficits_kg, additions: Vec::new() };
        if timing == UptakeTiming::Immediate {
            // Surface water from every lot must be available before any below-SSD lot takes up water.
            for aggregate in 0..batch.deficits_kg.len() {
                let deficit = batch.deficits_kg[aggregate];
                if deficit > Rational::ZERO {
                    batch.transfer(WaterTransfer::AggregateUptake { aggregate }, deficit)?;
                }
            }
        }
        Ok(batch)
    }

    /// Unaltered batching inputs, with the separate source quantities and original lot readings.
    pub fn input(&self) -> &BatchWaterInput {
        &self.input
    }

    /// Signed sum of D(m − a), in kg, over the batch's aggregate lots.
    pub fn aggregate_correction_kg(&self) -> Rational {
        self.correction_kg
    }

    /// Cumulative SSD-reference dosage including recorded field additions.
    pub fn dosage_water_kg(&self) -> Rational {
        self.dosage_kg
    }

    /// Cumulative dosage / actual cementitious mass. A phase transfer leaves this quantity untouched.
    pub fn dosage_wcm(&self) -> Result<Rational> {
        self.dosage_kg.checked_div(self.input.cementitious_kg)
    }

    /// Total physical kg received at batching and in recorded additions, including initially absorbed water.
    pub fn total_water_kg(&self) -> Rational {
        self.total_kg
    }

    /// Physical compartment balances.
    pub fn phases(&self) -> &WaterPhaseState {
        &self.phases
    }

    /// Remaining aggregate uptake capacity, in the original lot order.
    pub fn remaining_uptake_kg(&self) -> &[Rational] {
        &self.deficits_kg
    }

    /// Accepted field addition records, in custody order.
    pub fn field_additions(&self) -> &[FieldWaterRecord] {
        &self.additions
    }

    /// Apply one event atomically. A refusal leaves custody, dosage and uptake capacity untouched.
    pub fn transfer(&mut self, kind: WaterTransfer, amount_kg: Rational) -> Result<()> {
        let kg = nonnegative(amount_kg, "negative transfer mass")?;
        let mut next = self.phases;
        let (from, to) = match kind {
            WaterTransfer::MeltIce => (&mut next.ice_kg, &mut next.mobile_kg),
            WaterTransfer::Bind => (&mut next.mobile_kg, &mut next.bound_kg),
            WaterTransfer::Bleed => (&mut next.mobile_kg, &mut next.bleed_kg),
            WaterTransfer::Evaporate => (&mut next.mobile_kg, &mut next.evaporated_kg),
            WaterTransfer::AggregateUptake { .. } => (&mut next.mobile_kg, &mut next.absorbed_kg),
        };
        if kg > *from {
            return Err(physical_error("water transfer exceeds its source compartment"));
        }
        *from = from.checked_sub(kg)?;
        *to = to.checked_add(kg)?;
        if let WaterTransfer::AggregateUptake { aggregate } = kind {
            let remaining =
                self.deficits_kg.get_mut(aggregate).ok_or_else(|| physical_error("unknown aggregate lot"))?;
            if kg > *remaining {
                return Err(physical_error("uptake exceeds this aggregate lot's remaining absorption deficit"));
            }
            *remaining = remaining.checked_sub(kg)?;
        }
        self.phases = next;
        Ok(())
    }

    /// Apply measured water from an already authorized field addition. This accounting API records
    /// the supplied evidence references; the order's adjustment protocol establishes their authority.
    /// Replaying an identical record has no additional effect.
    pub fn add_field_water(&mut self, record: &str, authority: &str, kg: Rational) -> Result<()> {
        if record.trim().is_empty() || authority.trim().is_empty() || kg <= Rational::ZERO {
            return Err(UnitError::new(
                RefusalCode::UnauthorizedWater,
                "a positive field addition needs a record and authority",
            ));
        }
        if let Some(prior) = self.additions.iter().find(|a| a.record == record) {
            if prior.authority == authority && prior.kg == kg {
                return Ok(());
            }
            return Err(UnitError::new(
                RefusalCode::UnauthorizedWater,
                "field addition conflicts with its existing record",
            ));
        }
        let dosage = self.dosage_kg.checked_add(kg)?;
        dosage.checked_div(self.input.cementitious_kg)?;
        let total = self.total_kg.checked_add(kg)?;
        let mobile = self.phases.mobile_kg.checked_add(kg)?;
        self.additions.push(FieldWaterRecord { record: record.to_owned(), authority: authority.to_owned(), kg });
        self.dosage_kg = dosage;
        self.total_kg = total;
        self.phases.mobile_kg = mobile;
        Ok(())
    }
}
