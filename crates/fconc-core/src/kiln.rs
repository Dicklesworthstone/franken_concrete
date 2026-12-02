//! Clinker process CO₂ and carbonate decomposition (plan §14.4, §14.9, §32.5).
//!
//! Eq. H-3 is a factor per tonne of clinker. The separate physical paths derive species
//! masses from reaction extents or from an explicitly assumed carbonate source for each oxide.

use crate::refusal::RefusalCode;
use crate::units::{Rational, Result, UnitError};

// §32.5 reference atomic weights in 10⁻⁴ g/mol. All molecular weights use this one table.
const C: i128 = 120_107;
const CA: i128 = 400_780;
const MG: i128 = 243_050;
const O: i128 = 159_994;
const CO2: i128 = C + 2 * O;
const CAO: i128 = CA + O;
const MGO: i128 = MG + O;
const CALCITE: i128 = CAO + CO2;
const MAGNESITE: i128 = MGO + CO2;
const HUNDRED: Rational = Rational::integer(100);

fn invalid(message: &str) -> UnitError {
    UnitError::new(RefusalCode::ProcessCo2Identity, message)
}

fn scaled(value: Rational, numerator: i128, denominator: i128) -> Result<Rational> {
    value.checked_mul(Rational::new(numerator, denominator)?)
}

/// Assay partition, all as mass percentages of dry clinker on the same oxide-equivalent basis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OxidePartition {
    total_pct: Rational,
    residual_carbonate_equivalent_pct: Rational,
    noncarbonate_input_pct: Rational,
}

impl OxidePartition {
    /// Makes both sources of non-calcined oxide explicit, including stated zeros.
    ///
    /// # Errors
    /// 184 for negative or impossible fractions; 172 for an unrepresentable exact result.
    pub fn new(
        total_pct: Rational,
        residual_carbonate_equivalent_pct: Rational,
        noncarbonate_input_pct: Rational,
    ) -> Result<Self> {
        if !(Rational::ZERO..=HUNDRED).contains(&total_pct)
            || !(Rational::ZERO..=total_pct).contains(&residual_carbonate_equivalent_pct)
            || !(Rational::ZERO..=total_pct).contains(&noncarbonate_input_pct)
        {
            return Err(invalid("expected oxide mass percent in [0,100] and each non-calcined part in [0,total]"));
        }
        if residual_carbonate_equivalent_pct.checked_add(noncarbonate_input_pct)? > total_pct {
            return Err(invalid("residual carbonate plus non-carbonate input exceeds the total oxide assay"));
        }
        Ok(Self { total_pct, residual_carbonate_equivalent_pct, noncarbonate_input_pct })
    }

    fn calcined_fraction(self) -> Result<Rational> {
        let noncalcined = self.residual_carbonate_equivalent_pct.checked_add(self.noncarbonate_input_pct)?;
        self.total_pct.checked_sub(noncalcined)?.checked_div(HUNDRED)
    }
}

/// Dry-clinker oxide analysis with independent, explicit CaO and MgO partitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClinkerChemistry {
    cao: OxidePartition,
    mgo: OxidePartition,
}

/// Equation H-3 reporting factor and its additive terms in t CO₂/t clinker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct H3Factor {
    /// Calcined CaO fraction times the codified coefficient 0.785.
    pub cao_term: Rational,
    /// Calcined MgO fraction times the codified coefficient 1.092.
    pub mgo_term: Rational,
    /// Sum of the two Eq. H-3 terms.
    pub total: Rational,
}

/// Physical production per tonne of clinker under the calcite and magnesite source assumptions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarbonateModel {
    /// CO₂ released by calcite decomposition, t/t clinker.
    pub calcite_co2: Rational,
    /// CO₂ released by magnesite decomposition, t/t clinker.
    pub magnesite_co2: Rational,
    /// CO₂ from both carbonate reactions before capture, t/t clinker.
    pub gross_co2: Rational,
    /// Calcite-only reference reaction heat at 298 K, GJ/t clinker.
    pub calcite_heat_gj_per_t: Rational,
    /// Magnesite-only reference reaction heat at 298 K, GJ/t clinker (§32.5 reference assumption).
    pub magnesite_heat_gj_per_t: Rational,
}

impl ClinkerChemistry {
    /// Combines assays expressed on the same dry-clinker mass basis.
    ///
    /// # Errors
    /// 184 when the oxide equivalents plus CO₂ retained in residual carbonates exceed the dry mass;
    /// 172 on overflow.
    pub fn new(cao: OxidePartition, mgo: OxidePartition) -> Result<Self> {
        let oxide_pct = cao.total_pct.checked_add(mgo.total_pct)?;
        // Residual carbonate is reported as oxide equivalent. Its CO₂ is also present in dry clinker.
        let retained_ca_co2 = scaled(cao.residual_carbonate_equivalent_pct, CO2, CAO)?;
        let retained_mg_co2 = scaled(mgo.residual_carbonate_equivalent_pct, CO2, MGO)?;
        if oxide_pct.checked_add(retained_ca_co2)?.checked_add(retained_mg_co2)? > HUNDRED {
            return Err(invalid("oxide equivalents and retained carbonate CO₂ exceed 100 mass percent of clinker"));
        }
        Ok(Self { cao, mgo })
    }

    /// Evaluates the two codified terms of the §14.4 Eq. H-3 route.
    ///
    /// # Errors
    /// 172 on an unrepresentable exact result.
    pub fn h3_factor(self) -> Result<H3Factor> {
        let cao_term = scaled(self.cao.calcined_fraction()?, 785, 1000)?;
        let mgo_term = scaled(self.mgo.calcined_fraction()?, 1092, 1000)?;
        Ok(H3Factor { cao_term, mgo_term, total: cao_term.checked_add(mgo_term)? })
    }

    /// Assumes all calcined CaO originated in calcite and all calcined MgO in magnesite.
    /// Reference heats assume 178.321 and 100.591 kJ/mol, respectively (§32.5).
    ///
    /// # Errors
    /// 172 on an unrepresentable exact result.
    pub fn carbonate_model(self) -> Result<CarbonateModel> {
        let cao = self.cao.calcined_fraction()?;
        let mgo = self.mgo.calcined_fraction()?;
        let calcite_co2 = scaled(cao, CO2, CAO)?;
        let magnesite_co2 = scaled(mgo, CO2, MGO)?;
        Ok(CarbonateModel {
            calcite_co2,
            magnesite_co2,
            gross_co2: calcite_co2.checked_add(magnesite_co2)?,
            // (kJ/mol) / (g/mol) = kJ/g = GJ/t. Numerators share the molar-mass scale.
            calcite_heat_gj_per_t: scaled(cao, 1_783_210, CAO)?,
            magnesite_heat_gj_per_t: scaled(mgo, 1_005_910, MGO)?,
        })
    }
}

/// Pure carbonate feed masses entering the reaction model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarbonateFeed {
    calcite_kg: Rational,
    magnesite_kg: Rational,
}

/// Reaction products and the disposition of carbonate carbon, all in kilograms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Calcination {
    /// Unreacted calcite remaining in solids.
    pub unreacted_calcite_kg: Rational,
    /// Unreacted magnesite remaining in solids.
    pub unreacted_magnesite_kg: Rational,
    /// CaO produced by calcination.
    pub cao_kg: Rational,
    /// MgO produced by magnesite decomposition.
    pub mgo_kg: Rational,
    /// CO₂ produced, before any transfer to storage.
    pub gross_co2_kg: Rational,
    /// CO₂ going to stack after capture.
    pub stack_co2_kg: Rational,
    /// CO₂ transferred to the modeled storage stream.
    pub stored_co2_kg: Rational,
    /// Elemental C in residual solid carbonates.
    pub residual_carbon_kg: Rational,
    /// Elemental C in the stack CO₂ stream.
    pub stack_carbon_kg: Rational,
    /// Elemental C in the storage CO₂ stream.
    pub stored_carbon_kg: Rational,
}

impl CarbonateFeed {
    /// Weighs the individual carbonate species into the feed in kg.
    ///
    /// # Errors
    /// 184 on negative feed.
    pub fn new(calcite_kg: Rational, magnesite_kg: Rational) -> Result<Self> {
        if calcite_kg < Rational::ZERO || magnesite_kg < Rational::ZERO {
            return Err(invalid("carbonate feed masses must be nonnegative"));
        }
        Ok(Self { calcite_kg, magnesite_kg })
    }

    /// Decomposes the specified fraction of each feed into its oxide and CO₂. The capture
    /// fraction transfers a share of the generated gas to storage; the remainder goes to stack.
    ///
    /// # Errors
    /// 184 for a fraction outside [0,1]; 172 on an unrepresentable exact result.
    pub fn calcine_and_capture(
        self,
        calcite_extent: Rational,
        magnesite_extent: Rational,
        capture_fraction: Rational,
    ) -> Result<Calcination> {
        for fraction in [calcite_extent, magnesite_extent, capture_fraction] {
            if !(Rational::ZERO..=Rational::ONE).contains(&fraction) {
                return Err(invalid("calcination extents and capture fraction must lie in [0,1]"));
            }
        }
        let calcite = self.calcite_kg.checked_mul(calcite_extent)?;
        let magnesite = self.magnesite_kg.checked_mul(magnesite_extent)?;
        let unreacted_calcite_kg = self.calcite_kg.checked_sub(calcite)?;
        let unreacted_magnesite_kg = self.magnesite_kg.checked_sub(magnesite)?;
        let gross_co2_kg = scaled(calcite, CO2, CALCITE)?.checked_add(scaled(magnesite, CO2, MAGNESITE)?)?;
        let stored_co2_kg = gross_co2_kg.checked_mul(capture_fraction)?;
        let stack_co2_kg = gross_co2_kg.checked_sub(stored_co2_kg)?;
        Ok(Calcination {
            unreacted_calcite_kg,
            unreacted_magnesite_kg,
            cao_kg: scaled(calcite, CAO, CALCITE)?,
            mgo_kg: scaled(magnesite, MGO, MAGNESITE)?,
            gross_co2_kg,
            stack_co2_kg,
            stored_co2_kg,
            residual_carbon_kg: scaled(unreacted_calcite_kg, C, CALCITE)?.checked_add(scaled(
                unreacted_magnesite_kg,
                C,
                MAGNESITE,
            )?)?,
            stack_carbon_kg: scaled(stack_co2_kg, C, CO2)?,
            stored_carbon_kg: scaled(stored_co2_kg, C, CO2)?,
        })
    }
}
