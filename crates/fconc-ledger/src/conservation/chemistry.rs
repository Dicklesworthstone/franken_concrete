//! Immutable supplied chemistry and complete elemental reaction checks.

use super::{Reaction, Species, StockKey, bounded, evidence, name, violation};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::balance::Element;
use fconc_core::units::{Rational, Result, UnitError};
use std::collections::BTreeMap;

/// Validated formulas and reaction rows for a supplied Sim scenario.
///
/// Every row closes every element before any extent is accepted. Source-claim references do
/// not establish independent matdb admission, thermodynamic feasibility or empirical validity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chemistry {
    species: BTreeMap<String, Species>,
    reactions: BTreeMap<String, Reaction>,
}

impl Chemistry {
    /// Validate the complete registry, including unused reaction rows.
    ///
    /// Refuses 226 for missing/invalid formulas or nonconserving reactions, 231 for duplicate
    /// identifiers, 204 for missing reaction provenance, and 172 on arithmetic overflow.
    pub fn new(species: Vec<Species>, reactions: Vec<Reaction>) -> Result<Self> {
        bounded(species.len(), "species registry")?;
        bounded(reactions.len(), "reaction registry")?;
        let mut registry = Self { species: BTreeMap::new(), reactions: BTreeMap::new() };
        for species in species {
            name(&species.id, "species")?;
            if species.atoms.is_empty() || species.atoms.values().any(|count| *count == 0) {
                return Err(violation("a species needs a complete nonzero elemental formula"));
            }
            if registry.species.insert(species.id.clone(), species).is_some() {
                return Err(UnitError::new(RefusalCode::IdReuse, "duplicate species identifier"));
            }
        }
        for reaction in reactions {
            name(&reaction.id, "reaction")?;
            evidence(reaction.enthalpy_claim, "reaction enthalpy claim")?;
            bounded(reaction.stoichiometry.len(), "reaction stoichiometry")?;
            let mut elements = BTreeMap::<Element, Rational>::new();
            let mut consumed = false;
            let mut produced = false;
            for (id, coefficient) in &reaction.stoichiometry {
                if *coefficient == 0 {
                    return Err(violation("reaction coefficients cannot be zero"));
                }
                consumed |= *coefficient < 0;
                produced |= *coefficient > 0;
                let species = registry.species(id)?;
                for (element, count) in &species.atoms {
                    let amount = Rational::integer(i128::from(*coefficient))
                        .checked_mul(Rational::integer(i128::from(*count)))?;
                    let old = elements.get(element).copied().unwrap_or(Rational::ZERO);
                    elements.insert(*element, old.checked_add(amount)?);
                }
            }
            if !consumed || !produced || elements.values().any(|net| *net != Rational::ZERO) {
                return Err(violation(format!("reaction {} does not close every participating element", reaction.id)));
            }
            if registry.reactions.insert(reaction.id.clone(), reaction).is_some() {
                return Err(UnitError::new(RefusalCode::IdReuse, "duplicate reaction identifier"));
            }
        }
        Ok(registry)
    }

    /// Look up a species; unknown chemistry refuses 226 rather than acquiring an empty formula.
    pub fn species(&self, id: &str) -> Result<&Species> {
        self.species.get(id).ok_or_else(|| violation(format!("unknown species {id}")))
    }

    /// Look up a prevalidated reaction row; unknown rows refuse 226.
    pub fn reaction(&self, id: &str) -> Result<&Reaction> {
        self.reactions.get(id).ok_or_else(|| violation(format!("unknown reaction {id}")))
    }

    pub(super) fn stock_key(&self, key: &StockKey) -> Result<()> {
        name(&key.compartment, "stock compartment")?;
        self.species(&key.species)?;
        Ok(())
    }
}
