//! Exact least-cost absolute-volume concrete proportions on declared dry/SSD and water bases.
//!
//! Inputs are supplied material properties and project limits, not evidence of qualification or strength.
//! Aggregate absorption is fully taken up: dosage water is metered water plus D(m-a).
use super::{Certificate, Program, R, RefusalCode, Result, Row, SolveOutcome, UnitError};
use std::collections::BTreeSet;

/// Whether dry material contributes to the cementitious denominator or to aggregate SSD volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Qualified cement, counted in the caller-declared cementitious denominator.
    Cement,
    /// Caller-qualified supplementary cementitious material, also subject to the combined SCM cap.
    Scm,
    /// Noncementitious dry powder; never silently included in w/cm.
    Filler,
    /// Aggregate with moisture and absorption fractions relative to oven-dry mass.
    Aggregate {
        /// Total water per kg oven-dry aggregate.
        moisture: R,
        /// Fully absorbed water per kg oven-dry aggregate.
        absorption: R,
    },
}

/// One source lot; optimization variables are kg of dry powder or oven-dry aggregate.
#[derive(Clone, Debug)]
pub struct Material {
    /// Unique source-lot identity, preserved in reports.
    pub id: String,
    /// Caller-supplied property/source reference; never authenticated by this calculator.
    pub source: String,
    /// Cementitious classification or aggregate moisture properties.
    pub kind: Kind,
    /// Dry powder particle density, or saturated-surface-dry aggregate particle density, kg/m3.
    pub density_kg_m3: R,
    /// Required minimum dry/oven-dry draw.
    pub minimum_dry_kg: R,
    /// Available dry/oven-dry inventory, inclusive.
    pub available_dry_kg: R,
    /// Nominal USD per kg on that same dry/oven-dry basis.
    pub usd_per_dry_kg: R,
}

/// A supplied absolute-volume mix request. Every quantity refers to the entire requested batch.
#[derive(Clone, Debug)]
pub struct Mix {
    /// Requested fresh batch volume in cubic metres.
    pub volume_m3: R,
    /// Supplied air volume divided by requested fresh volume.
    pub air_fraction: R,
    /// Effective dosage water in kg, after full aggregate absorption.
    pub dosage_water_kg: R,
    /// Supplied water density, kg/m3.
    pub water_density_kg_m3: R,
    /// Nominal cost of metered water, USD/kg.
    pub water_usd_per_kg: R,
    /// Minimum total mass of cement and SCM.
    pub minimum_cementitious_kg: R,
    /// Inclusive upper limit on dosage water / cementitious mass.
    pub max_water_cementitious_ratio: R,
    /// Inclusive combined SCM / cementitious mass ceiling.
    pub max_scm_fraction: R,
    /// Ordered sources; at most 31, leaving one LP variable for metered water.
    pub materials: Vec<Material>,
}

/// Physical and purchasing quantities for one selected source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draw {
    /// Source-lot identity.
    pub material: String,
    /// Optimization draw on the declared dry/oven-dry basis.
    pub dry_kg: R,
    /// Scale mass including supplied aggregate moisture.
    pub batched_kg: R,
    /// SSD aggregate mass, or None for a dry powder.
    pub ssd_kg: Option<R>,
    /// Signed aggregate contribution to effective dosage water, D(m-a).
    pub free_water_kg: R,
    /// Particle/SSD absolute volume, excluding free water and air.
    pub absolute_volume_m3: R,
    /// Source cost on the same dry basis as its inventory.
    pub cost_usd: R,
}

/// Recomputed physical and cost report, produced only for a feasible recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    /// Ordered source draws.
    pub draws: Vec<Draw>,
    /// Nonnegative water to add at batching.
    pub metered_water_kg: R,
    /// Supplied effective dosage, rechecked from metered water and signed aggregate contributions.
    pub dosage_water_kg: R,
    /// Water physically carried into the batch, including water inside aggregate.
    pub total_water_kg: R,
    /// Mass of cement plus caller-qualified SCM.
    pub cementitious_kg: R,
    /// Actual dosage water / cementitious ratio.
    pub water_cementitious_ratio: R,
    /// Actual combined SCM / cementitious ratio.
    pub scm_fraction: R,
    /// Sum of wet/as-batched material and metered water masses.
    pub batched_mass_kg: R,
    /// Particles + effective water + supplied air; equals requested volume exactly.
    pub volume_m3: R,
    /// Material plus metered water cost in nominal USD.
    pub cost_usd: R,
}

fn invalid(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::SolverInputRefused, detail)
}

impl Kind {
    fn binder(&self) -> bool {
        matches!(self, Self::Cement | Self::Scm)
    }
}

impl Material {
    fn factors(&self) -> Result<(R, R, Option<R>)> {
        match self.kind {
            Kind::Aggregate { moisture, absorption } => {
                let ssd = R::ONE.checked_add(absorption)?;
                Ok((ssd.checked_div(self.density_kg_m3)?, moisture.checked_sub(absorption)?, Some(ssd)))
            }
            _ => Ok((R::ONE.checked_div(self.density_kg_m3)?, R::ZERO, None)),
        }
    }
}

impl Mix {
    fn validate(&self) -> Result<()> {
        if self.materials.is_empty() || self.materials.len() > 31 {
            return Err(invalid("expected 1..=31 material sources"));
        }
        if self.volume_m3 <= R::ZERO
            || self.air_fraction < R::ZERO
            || self.air_fraction >= R::ONE
            || self.dosage_water_kg < R::ZERO
            || self.water_density_kg_m3 <= R::ZERO
            || self.water_usd_per_kg < R::ZERO
            || self.minimum_cementitious_kg <= R::ZERO
            || self.max_water_cementitious_ratio <= R::ZERO
            || self.max_scm_fraction < R::ZERO
            || self.max_scm_fraction > R::ONE
        {
            return Err(invalid("invalid batch volume, air, dosage, density, cost or cementitious limits"));
        }
        let mut ids = BTreeSet::new();
        for material in &self.materials {
            if material.id.trim().is_empty()
                || material.source.trim().is_empty()
                || !ids.insert(&material.id)
                || material.density_kg_m3 <= R::ZERO
                || material.minimum_dry_kg < R::ZERO
                || material.available_dry_kg < material.minimum_dry_kg
                || material.usd_per_dry_kg < R::ZERO
            {
                return Err(invalid(
                    "each source needs a unique id, reference, positive density and nonnegative dry-basis bounds/cost",
                ));
            }
            if let Kind::Aggregate { moisture, absorption } = material.kind
                && (moisture < R::ZERO || absorption < R::ZERO)
            {
                return Err(invalid("aggregate moisture and absorption must be nonnegative oven-dry fractions"));
            }
        }
        if !self.materials.iter().any(|m| m.kind.binder()) {
            return Err(invalid("at least one cementitious source is required"));
        }
        Ok(())
    }

    /// Compile a bounded exact LP. Columns are material dry kg in input order, then metered water kg.
    /// Constraint names use indices so arbitrary source labels cannot collide.
    pub fn constraints(&self) -> Result<(Vec<String>, Program)> {
        self.validate()?;
        let n = self.materials.len();
        let mut cost: Vec<_> = self.materials.iter().map(|m| m.usd_per_dry_kg).collect();
        cost.push(self.water_usd_per_kg);
        let mut program = Program { cost, rows: Vec::new() };
        let mut names = Vec::new();
        let mut add = |name: String, a: Vec<R>, limit: R| {
            names.push(name);
            program.rows.push(Row { a, limit });
        };
        for (i, m) in self.materials.iter().enumerate() {
            let mut upper = vec![R::ZERO; n + 1];
            upper[i] = R::ONE;
            add(format!("material[{i}].stock"), upper.clone(), m.available_dry_kg);
            upper[i] = R::ONE.checked_neg()?;
            add(format!("material[{i}].minimum"), upper, m.minimum_dry_kg.checked_neg()?);
        }
        let mut volumes = vec![R::ZERO; n + 1];
        let mut water = vec![R::ZERO; n + 1];
        let mut binder_min = vec![R::ZERO; n + 1];
        let mut wc = vec![R::ZERO; n + 1];
        let mut scm = vec![R::ZERO; n + 1];
        for (i, m) in self.materials.iter().enumerate() {
            let (volume, free_water, _) = m.factors()?;
            volumes[i] = volume;
            water[i] = free_water;
            if m.kind.binder() {
                binder_min[i] = R::ONE.checked_neg()?;
                wc[i] = self.max_water_cementitious_ratio.checked_neg()?;
                scm[i] = self.max_scm_fraction.checked_neg()?;
            }
            if matches!(m.kind, Kind::Scm) {
                scm[i] = scm[i].checked_add(R::ONE)?;
            }
        }
        water[n] = R::ONE;
        let solid_volume = self
            .volume_m3
            .checked_mul(R::ONE.checked_sub(self.air_fraction)?)?
            .checked_sub(self.dosage_water_kg.checked_div(self.water_density_kg_m3)?)?;
        let negative = |a: &[R]| a.iter().map(|v| v.checked_neg()).collect::<Result<Vec<_>>>();
        add("absolute_volume.upper".into(), volumes.clone(), solid_volume);
        add("absolute_volume.lower".into(), negative(&volumes)?, solid_volume.checked_neg()?);
        add("dosage_water.upper".into(), water.clone(), self.dosage_water_kg);
        add("dosage_water.lower".into(), negative(&water)?, self.dosage_water_kg.checked_neg()?);
        add("cementitious.minimum".into(), binder_min, self.minimum_cementitious_kg.checked_neg()?);
        add("water_cementitious.maximum".into(), wc, self.dosage_water_kg.checked_neg()?);
        add("scm_fraction.maximum".into(), scm, R::ZERO);
        Ok((names, program))
    }

    /// Solve the original exact model; every terminal proof and returned incumbent is independently verified.
    pub fn solve(&self, max_pivots: u32) -> Result<SolveOutcome<Certificate>> {
        self.constraints()?.1.solve_with_budget(max_pivots)
    }

    /// Recheck all constraints and reconstruct source masses, water, absolute volume and exact cost.
    pub fn batch(&self, point: &[R]) -> Result<Batch> {
        let (_, program) = self.constraints()?;
        let audit = program.inspect(point)?;
        if !audit.feasible {
            return Err(UnitError::new(
                RefusalCode::CertificateRejected,
                "recipe violates the original mix constraints",
            ));
        }
        let metered = point[self.materials.len()];
        let mut dosage = metered;
        let mut total_water = metered;
        let mut binder = R::ZERO;
        let mut scm = R::ZERO;
        let mut batch_mass = metered;
        let mut volume = self
            .volume_m3
            .checked_mul(self.air_fraction)?
            .checked_add(self.dosage_water_kg.checked_div(self.water_density_kg_m3)?)?;
        let mut draws = Vec::new();
        for (m, &dry) in self.materials.iter().zip(point) {
            let (v, free, ssd) = m.factors()?;
            let free_water = dry.checked_mul(free)?;
            dosage = dosage.checked_add(free_water)?;
            let batched = if let Kind::Aggregate { moisture, .. } = m.kind {
                let carried = dry.checked_mul(moisture)?;
                total_water = total_water.checked_add(carried)?;
                dry.checked_add(carried)?
            } else {
                dry
            };
            let absolute = dry.checked_mul(v)?;
            volume = volume.checked_add(absolute)?;
            batch_mass = batch_mass.checked_add(batched)?;
            if m.kind.binder() {
                binder = binder.checked_add(dry)?;
            }
            if matches!(m.kind, Kind::Scm) {
                scm = scm.checked_add(dry)?;
            }
            draws.push(Draw {
                material: m.id.clone(),
                dry_kg: dry,
                batched_kg: batched,
                ssd_kg: ssd.map(|factor| dry.checked_mul(factor)).transpose()?,
                free_water_kg: free_water,
                absolute_volume_m3: absolute,
                cost_usd: dry.checked_mul(m.usd_per_dry_kg)?,
            });
        }
        if dosage != self.dosage_water_kg || volume != self.volume_m3 {
            return Err(UnitError::new(
                RefusalCode::CertificateRejected,
                "reconstructed water or absolute volume differs",
            ));
        }
        Ok(Batch {
            draws,
            metered_water_kg: metered,
            dosage_water_kg: dosage,
            total_water_kg: total_water,
            cementitious_kg: binder,
            water_cementitious_ratio: dosage.checked_div(binder)?,
            scm_fraction: scm.checked_div(binder)?,
            batched_mass_kg: batch_mass,
            volume_m3: volume,
            cost_usd: audit.objective,
        })
    }
}
