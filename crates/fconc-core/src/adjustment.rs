//! Order-bound water adjustments on a remaining, well-mixed simulation load (§19.3, §19.9).
//!
//! The decision gate uses the measured transcript. Physical delivery events are independent
//! and include unauthorized additions (ADR-RMX-12, INV-RMX-7).

use crate::refusal::RefusalCode;
use crate::units::{Rational, Result, UnitError};
use crate::water::WaterBatch;

fn refused(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::UnauthorizedWater, detail)
}

/// Aligned remaining load mass, cementitious mass and SSD-reference dosage (kg).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemainingLoad {
    mass_kg: Rational,
    cementitious_kg: Rational,
    water_kg: Rational,
}

impl RemainingLoad {
    /// Validate a measured or physical starting balance on one load.
    pub fn new(mass_kg: Rational, cementitious_kg: Rational, water_kg: Rational) -> Result<Self> {
        if cementitious_kg <= Rational::ZERO
            || water_kg < Rational::ZERO
            || cementitious_kg.checked_add(water_kg)? > mass_kg
        {
            return Err(refused("inconsistent load, cementitious or effective water mass"));
        }
        Ok(Self { mass_kg, cementitious_kg, water_kg })
    }

    /// Remaining load mass (kg).
    pub fn mass_kg(&self) -> Rational {
        self.mass_kg
    }
    /// Remaining actual cementitious mass (kg).
    pub fn cementitious_kg(&self) -> Rational {
        self.cementitious_kg
    }
    /// Effective dosage water in the remaining load (kg).
    pub fn water_kg(&self) -> Rational {
        self.water_kg
    }
    /// Dosage water/cementitious mass ratio, undefined on an empty load.
    pub fn wcm(&self) -> Result<Rational> {
        self.water_kg.checked_div(self.cementitious_kg)
    }

    fn added(self, kg: Rational) -> Result<Self> {
        if kg <= Rational::ZERO || self.mass_kg == Rational::ZERO {
            return Err(refused("water addition requires a positive measurement and nonempty load"));
        }
        Ok(Self { mass_kg: self.mass_kg.checked_add(kg)?, water_kg: self.water_kg.checked_add(kg)?, ..self })
    }

    fn discharged(self, kg: Rational) -> Result<(Self, Rational)> {
        if kg <= Rational::ZERO || kg > self.mass_kg {
            return Err(refused("discharge must be positive and within the remaining load"));
        }
        let mass_kg = self.mass_kg.checked_sub(kg)?;
        let fraction = mass_kg.checked_div(self.mass_kg)?;
        Ok((
            Self {
                mass_kg,
                cementitious_kg: self.cementitious_kg.checked_mul(fraction)?,
                water_kg: self.water_kg.checked_mul(fraction)?,
            },
            fraction,
        ))
    }
}

/// Adjustment count/discharge rule bound by the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdjustmentMode {
    /// No field addition allowed.
    Forbidden,
    /// One increment before any discharge.
    SingleBeforeDischarge,
    /// Repeated increments under the order's discharge limit.
    Incremental {
        /// Maximum fraction of the original batch discharged, on a solids basis (inclusive).
        max_discharged_fraction: Rational,
    },
}

/// Where a measured adjustment occurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdjustmentLocation {
    /// Batching plant.
    Plant,
    /// En route.
    InTransit,
    /// Placement site.
    Site,
}

/// One permitted location, elapsed-time window and delivery channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdjustmentPermit {
    /// Permitted location.
    pub location: AdjustmentLocation,
    /// True for automated measurement/delivery, false for manual.
    pub automated: bool,
    /// First permitted second after first water contact, inclusive.
    pub earliest_s: u64,
    /// Last permitted second after first water contact, inclusive.
    pub latest_s: u64,
    /// Optional cap on a single increment (kg).
    pub increment_max_kg: Option<Rational>,
}

/// Field-water portion of an order's versioned protocol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdjustmentProtocol {
    /// Source or order clause reference.
    pub source: String,
    /// Edition reference.
    pub edition: String,
    /// Count/discharge rule.
    pub mode: AdjustmentMode,
    /// Maximum remaining dosage w/cm.
    pub max_wcm: Rational,
    /// Optional absolute cumulative field allowance (kg).
    pub max_total_kg: Option<Rational>,
    /// Permitted parties or roles.
    pub authorizers: Vec<String>,
    /// Location, elapsed-time and channel permits.
    pub permits: Vec<AdjustmentPermit>,
    /// Mixing-speed revolutions required after each increment.
    pub min_mixing_revs: u32,
}

/// A measured request and its evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaterIncrement {
    /// Unique addition/measurement record for this load.
    pub record: String,
    /// Authorizing role or identity.
    pub authority: String,
    /// Measured kg of water.
    pub kg: Rational,
    /// Location of the increment.
    pub location: AdjustmentLocation,
    /// Whether this is an automated addition.
    pub automated: bool,
    /// Seconds elapsed from first water contact.
    pub elapsed_s: u64,
}

impl AdjustmentProtocol {
    fn validate(&self) -> Result<()> {
        if self.source.trim().is_empty()
            || self.edition.trim().is_empty()
            || self.max_wcm < Rational::ZERO
            || self.max_total_kg.is_some_and(|kg| kg < Rational::ZERO)
            || self.authorizers.iter().any(|s| s.trim().is_empty())
            || self
                .permits
                .iter()
                .any(|p| p.earliest_s > p.latest_s || p.increment_max_kg.is_some_and(|kg| kg < Rational::ZERO))
            || matches!(self.mode, AdjustmentMode::Incremental { max_discharged_fraction } if !(Rational::ZERO..=Rational::ONE).contains(&max_discharged_fraction))
        {
            return Err(refused("incomplete or inconsistent adjustment protocol"));
        }
        Ok(())
    }
}

/// Evidence linking representative sampling to the increment after which it occurred.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepresentativeSample {
    /// Unique sampling observation reference.
    pub record: String,
    /// Measured increment to which the post-adjustment sample applies.
    pub after_increment: String,
}

/// Authorized observation transcript for one load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdjustmentBook {
    protocol: AdjustmentProtocol,
    initial_cm_kg: Rational,
    remaining: RemainingLoad,
    increments: Vec<WaterIncrement>,
    cumulative_kg: Rational,
    revs_due: u32,
    sample_due: bool,
    samples: Vec<RepresentativeSample>,
}

impl AdjustmentBook {
    /// Bind an order's protocol to the independently measured starting quantities.
    pub fn new(protocol: AdjustmentProtocol, measured: RemainingLoad) -> Result<Self> {
        protocol.validate()?;
        Ok(Self {
            protocol,
            initial_cm_kg: measured.cementitious_kg,
            remaining: measured,
            increments: vec![],
            cumulative_kg: Rational::ZERO,
            revs_due: 0,
            sample_due: false,
            samples: vec![],
        })
    }
    /// Remaining measured load.
    pub fn remaining(&self) -> RemainingLoad {
        self.remaining
    }
    /// Cumulative authorized kg, including the water already discharged.
    pub fn cumulative_kg(&self) -> Rational {
        self.cumulative_kg
    }
    /// Admitted measurement records.
    pub fn increments(&self) -> &[WaterIncrement] {
        &self.increments
    }
    /// Revolutions still due at mixing speed.
    pub fn mixing_revs_due(&self) -> u32 {
        self.revs_due
    }
    /// Whether representative resampling is due.
    pub fn sample_due(&self) -> bool {
        self.sample_due
    }

    /// Admit and record a measured addition. Refusals leave the book unchanged, identical replays do nothing.
    pub fn admit(&mut self, inc: WaterIncrement) -> Result<()> {
        if let Some(prior) = self.increments.iter().find(|e| e.record == inc.record) {
            return if prior == &inc { Ok(()) } else { Err(refused("conflicting adjustment record replay")) };
        }
        if inc.record.trim().is_empty() || !self.protocol.authorizers.contains(&inc.authority) {
            return Err(refused("missing measurement record or listed authorizer"));
        }
        if self.revs_due > 0 || self.increments.last().is_some_and(|e| inc.elapsed_s < e.elapsed_s) {
            return Err(refused("preceding mixing incomplete or adjustment time moves backward"));
        }
        match self.protocol.mode {
            AdjustmentMode::Forbidden => return Err(refused("field water forbidden by order")),
            AdjustmentMode::SingleBeforeDischarge
                if !self.increments.is_empty() || self.remaining.cementitious_kg != self.initial_cm_kg =>
            {
                return Err(refused("order permits a single increment before discharge"));
            }
            AdjustmentMode::Incremental { max_discharged_fraction }
                if self.remaining.cementitious_kg
                    < self.initial_cm_kg.checked_mul(Rational::ONE.checked_sub(max_discharged_fraction)?)? =>
            {
                return Err(refused("order's discharge window has closed"));
            }
            _ => {}
        }
        if !self.protocol.permits.iter().any(|p| {
            p.location == inc.location
                && p.automated == inc.automated
                && (p.earliest_s..=p.latest_s).contains(&inc.elapsed_s)
                && p.increment_max_kg.is_none_or(|max| inc.kg <= max)
        }) {
            return Err(refused("location, time, channel or increment outside protocol"));
        }
        let remaining = self.remaining.added(inc.kg)?;
        let cumulative = self.cumulative_kg.checked_add(inc.kg)?;
        if remaining.water_kg > self.protocol.max_wcm.checked_mul(remaining.cementitious_kg)?
            || self.protocol.max_total_kg.is_some_and(|max| cumulative > max)
        {
            return Err(refused("cumulative water exceeds the allowance on the remaining load"));
        }
        self.increments.push(inc);
        self.cumulative_kg = cumulative;
        self.remaining = remaining;
        self.revs_due = self.protocol.min_mixing_revs;
        self.sample_due = true;
        Ok(())
    }

    /// Read the cumulative mixing-speed counter since the identified adjustment. A duplicate reading gives no extra credit.
    pub fn record_mixing_revolutions(&mut self, record: &str, revolutions: u32) -> Result<()> {
        if self.increments.last().is_none_or(|e| e.record != record) {
            return Err(refused("mixing evidence belongs to a different increment"));
        }
        self.revs_due = self.revs_due.min(self.protocol.min_mixing_revs.saturating_sub(revolutions));
        Ok(())
    }

    /// Representative sampling evidence, in accepted order.
    pub fn representative_samples(&self) -> &[RepresentativeSample] {
        &self.samples
    }

    /// Register a representative sample taken after the currently active adjustment.
    pub fn representative_sample(&mut self, record: &str) -> Result<()> {
        let increment = self.increments.last().ok_or_else(|| refused("no increment to sample"))?.record.clone();
        self.record_sample_for(&increment, record)
    }

    /// Register a sample for its stated increment. Replaying an identical receipt cannot clear a
    /// later increment's obligation. An unrecognized, stale or conflicting receipt refuses atomically.
    pub fn record_sample_for(&mut self, increment: &str, record: &str) -> Result<()> {
        if let Some(prior) = self.samples.iter().find(|s| s.record == record) {
            return if prior.after_increment == increment {
                Ok(())
            } else {
                Err(refused("conflicting sample receipt"))
            };
        }
        if record.trim().is_empty()
            || self.revs_due > 0
            || !self.sample_due
            || self.increments.last().is_none_or(|e| e.record != increment)
        {
            return Err(refused("expected a new representative sample after this increment's required mixing"));
        }
        self.samples.push(RepresentativeSample { record: record.to_owned(), after_increment: increment.to_owned() });
        self.sample_due = false;
        Ok(())
    }

    /// Record a well-mixed measured discharge, including preliminary sampling before adjustment.
    pub fn discharge_mixed(&mut self, kg: Rational) -> Result<()> {
        if self.revs_due > 0 {
            return Err(refused("discharge before required mixing"));
        }
        // A representative sample may be collected during partial discharge.
        if self.sample_due && kg == self.remaining.mass_kg {
            return Err(refused("final discharge with an outstanding representative sample"));
        }
        self.remaining = self.remaining.discharged(kg)?.0;
        Ok(())
    }
}

/// Physical observation, independent of admission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActualWaterAdded {
    /// Stable physical event reference.
    pub record: String,
    /// Authorizing reference, if one exists.
    pub authority: Option<String>,
    /// Actual kg added.
    pub kg: Rational,
}

/// True remaining dosage and mobile-water inventory for the well-mixed delivery episode.
/// Supported episode events are actual water addition and homogeneous discharge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryWaterTruth {
    remaining: RemainingLoad,
    mobile_kg: Rational,
    additions: Vec<ActualWaterAdded>,
}

impl DeliveryWaterTruth {
    /// Start at actual load mass with water and cementitious quantities from physical batching.
    pub fn new(actual_mass_kg: Rational, batch: &WaterBatch) -> Result<Self> {
        let remaining = RemainingLoad::new(actual_mass_kg, batch.input().cementitious_kg, batch.dosage_water_kg())?;
        let phases = batch.phases();
        let mut contents = batch
            .input()
            .cementitious_kg
            .checked_add(phases.mobile_kg)?
            .checked_add(phases.ice_kg)?
            .checked_add(phases.absorbed_kg)?
            .checked_add(phases.bound_kg)?
            .checked_add(phases.wash_solids_kg)?;
        for lot in &batch.input().aggregates {
            contents = contents.checked_add(lot.oven_dry_kg)?;
        }
        if contents > actual_mass_kg {
            return Err(refused("known constituent masses exceed the actual load mass"));
        }
        Ok(Self { remaining, mobile_kg: phases.mobile_kg, additions: vec![] })
    }
    /// Remaining true dosage and mass.
    pub fn remaining(&self) -> RemainingLoad {
        self.remaining
    }
    /// Mobile water actually in this remaining segment, kg.
    pub fn mobile_kg(&self) -> Rational {
        self.mobile_kg
    }
    /// Physical additions, including ones without authority.
    pub fn additions(&self) -> &[ActualWaterAdded] {
        &self.additions
    }

    /// Record what physically happened even when the conduct gate refused. Exact replays have no effect.
    pub fn observe(&mut self, actual: ActualWaterAdded) -> Result<()> {
        if actual.record.trim().is_empty() {
            return Err(refused("actual addition must have a physical event reference"));
        }
        if let Some(prior) = self.additions.iter().find(|a| a.record == actual.record) {
            return if prior == &actual { Ok(()) } else { Err(refused("conflicting physical event replay")) };
        }
        let remaining = self.remaining.added(actual.kg)?;
        let mobile = self.mobile_kg.checked_add(actual.kg)?;
        self.additions.push(actual);
        self.remaining = remaining;
        self.mobile_kg = mobile;
        Ok(())
    }

    /// Remove a homogeneous physical aliquot even after an unauthorized act.
    pub fn discharge_mixed(&mut self, kg: Rational) -> Result<()> {
        let (remaining, fraction) = self.remaining.discharged(kg)?;
        let mobile = self.mobile_kg.checked_mul(fraction)?;
        self.remaining = remaining;
        self.mobile_kg = mobile;
        Ok(())
    }
}
