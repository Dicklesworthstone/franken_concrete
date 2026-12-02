//! Atomic exact inventory transitions and complete elemental checks.

use super::{
    Audit, Chemistry, Direction, ElementBalance, Observation, Quantization, SpeciesBalance, Stock, StockKey,
    Transition, TransitionAudit, bounded, checks, evidence, name, nonnegative, observations, positive, violation,
};
use fconc_core::blake3::ContentHash;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::balance::Element;
use fconc_core::units::{HeatingValue, Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

type Movements = BTreeMap<StockKey, [Rational; 3]>;
type Elements = BTreeMap<(String, Element), [Rational; 4]>;

/// In-memory conserved inventory with immutable chemistry and unique event identities.
///
/// Applying an event clones the candidate state and swaps it in only after all material,
/// energy, delivery and posting checks pass. A failed event cannot consume its identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConservedLedger {
    chemistry: Chemistry,
    inventory: BTreeMap<StockKey, Rational>,
    causes: BTreeSet<ContentHash>,
    energy: BTreeMap<String, (HeatingValue, i128)>,
    deliveries: BTreeSet<String>,
    journals: BTreeSet<String>,
}

impl ConservedLedger {
    /// Create a supplied starting inventory; unknown chemistry, negative amounts and repeated
    /// stock keys refuse 226/231. This is an opening assertion, not an admitted physical survey.
    pub fn new(chemistry: Chemistry, opening: Vec<Stock>) -> Result<Self> {
        bounded(opening.len(), "opening inventory")?;
        let mut inventory = BTreeMap::new();
        for stock in opening {
            chemistry.stock_key(&stock.key)?;
            nonnegative(stock.moles, "opening inventory")?;
            if inventory.insert(stock.key, stock.moles).is_some() {
                return Err(UnitError::new(RefusalCode::IdReuse, "duplicate opening stock"));
            }
        }
        Ok(Self {
            chemistry,
            inventory,
            causes: BTreeSet::new(),
            energy: BTreeMap::new(),
            deliveries: BTreeSet::new(),
            journals: BTreeSet::new(),
        })
    }

    /// Current exact inventory in compartment/species order, including zero stocks.
    pub fn inventory(&self) -> Vec<Stock> {
        self.inventory.iter().map(|(key, moles)| Stock { key: key.clone(), moles: *moles }).collect()
    }

    /// Validate and atomically apply one complete event.
    ///
    /// Refusals: 226 impossible transition, 161 mixed bases, 172 arithmetic overflow,
    /// 204 missing cause/flow provenance, or 231 reused event/delivery/posting identity.
    /// On every refusal, all inventory, account continuity and identity state stays unchanged.
    pub fn apply(&mut self, transition: &Transition) -> Result<TransitionAudit> {
        let mut candidate = self.clone();
        let checked = candidate.apply_inner(transition)?;
        *self = candidate;
        Ok(checked)
    }

    fn apply_inner(&mut self, transition: &Transition) -> Result<TransitionAudit> {
        evidence(transition.cause, "transition cause")?;
        if !self.causes.insert(transition.cause) {
            return Err(UnitError::new(RefusalCode::IdReuse, "transition cause was already applied"));
        }
        bounded(self.causes.len(), "scenario transitions")?;
        bounded(transition.flows.len(), "boundary flows")?;
        bounded(transition.transfers.len(), "internal transfers")?;
        bounded(transition.reactions.len(), "reaction extents")?;
        bounded(transition.closing.len(), "closing inventory")?;
        if transition.flows.is_empty()
            && transition.transfers.is_empty()
            && transition.reactions.is_empty()
            && transition.energy.is_empty()
            && transition.deliveries.is_empty()
            && transition.journals.is_empty()
        {
            return Err(violation("an empty event has no conserved transition"));
        }
        let mut movements = Movements::new();
        for flow in &transition.flows {
            self.chemistry.stock_key(&flow.key)?;
            name(&flow.boundary, "physical boundary")?;
            evidence(flow.evidence, "physical flow evidence")?;
            positive(flow.moles, "boundary flow")?;
            let lane = match flow.direction {
                Direction::Input => 0,
                Direction::Output => 1,
            };
            add_movement(&mut movements, flow.key.clone(), lane, flow.moles)?;
        }
        for transfer in &transition.transfers {
            positive(transfer.moles, "internal transfer")?;
            if transfer.from == transfer.to {
                return Err(violation("an internal transfer needs distinct compartments"));
            }
            for (compartment, lane) in [(&transfer.from, 1), (&transfer.to, 0)] {
                let key = StockKey { compartment: compartment.clone(), species: transfer.species.clone() };
                self.chemistry.stock_key(&key)?;
                add_movement(&mut movements, key, lane, transfer.moles)?;
            }
        }
        for extent in &transition.reactions {
            name(&extent.compartment, "reaction compartment")?;
            positive(extent.moles, "reaction extent")?;
            for (species, coefficient) in &self.chemistry.reaction(&extent.reaction)?.stoichiometry {
                let key = StockKey { compartment: extent.compartment.clone(), species: species.clone() };
                let amount = extent.moles.checked_mul(Rational::integer(i128::from(*coefficient)))?;
                add_movement(&mut movements, key, 2, amount)?;
            }
        }
        bounded(movements.len(), "touched stocks")?;
        let mut closing = BTreeMap::new();
        for stock in &transition.closing {
            self.chemistry.stock_key(&stock.key)?;
            nonnegative(stock.moles, "closing inventory")?;
            if closing.insert(stock.key.clone(), stock.moles).is_some() {
                return Err(violation("each touched stock needs exactly one closing assertion"));
            }
        }
        if !movements.keys().eq(closing.keys()) {
            return Err(violation("closing assertions must cover exactly every affected stock and reaction species"));
        }
        let opening = self.inventory.clone();
        let mut species = Vec::new();
        for (key, amounts) in &movements {
            let initial = opening.get(key).copied().unwrap_or(Rational::ZERO);
            let expected = initial.checked_add(amounts[0])?.checked_sub(amounts[1])?.checked_add(amounts[2])?;
            let final_amount = closing[key];
            if expected != final_amount {
                return Err(violation(format!("species {} in {} does not close", key.species, key.compartment)));
            }
            self.inventory.insert(key.clone(), final_amount);
            species.push(SpeciesBalance {
                key: key.clone(),
                opening: initial,
                input: amounts[0],
                output: amounts[1],
                reaction_net: amounts[2],
                closing: final_amount,
            });
        }
        bounded(self.inventory.len(), "inventory stocks")?;
        let elements = element_balances(&self.chemistry, &opening, &self.inventory, &species)?;
        checks::additional(transition)?;
        self.additional_continuity(transition)?;
        Ok(TransitionAudit {
            cause: transition.cause,
            species,
            elements,
            additional_checks: [transition.energy.len(), transition.deliveries.len(), transition.journals.len()],
        })
    }

    fn additional_continuity(&mut self, transition: &Transition) -> Result<()> {
        for balance in &transition.energy {
            if let Some((basis, previous)) = self.energy.get(&balance.key) {
                if *basis != balance.basis {
                    return Err(UnitError::new(
                        RefusalCode::BasisMismatch,
                        "energy account changed heating-value basis",
                    ));
                }
                if *previous != balance.opening.quanta {
                    return Err(violation("energy opening does not match the previous closing"));
                }
            }
            self.energy.insert(balance.key.clone(), (balance.basis, balance.closing.quanta));
        }
        for delivery in &transition.deliveries {
            if !self.deliveries.insert(delivery.load.clone()) {
                return Err(UnitError::new(RefusalCode::IdReuse, "delivery identity was already reconciled"));
            }
        }
        for entry in &transition.journals {
            if !self.journals.insert(entry.id.clone()) {
                return Err(UnitError::new(RefusalCode::IdReuse, "journal entry identity was already posted"));
            }
        }
        bounded(self.energy.len(), "energy accounts")?;
        bounded(self.deliveries.len(), "delivery identities")?;
        bounded(self.journals.len(), "journal identities")?;
        Ok(())
    }
}

fn add_movement(values: &mut Movements, key: StockKey, lane: usize, amount: Rational) -> Result<()> {
    let totals = values.entry(key).or_insert([Rational::ZERO; 3]);
    totals[lane] = totals[lane].checked_add(amount)?;
    Ok(())
}

fn add_elements(
    chemistry: &Chemistry,
    values: &mut Elements,
    key: &StockKey,
    lane: usize,
    moles: Rational,
) -> Result<()> {
    for (element, atoms) in &chemistry.species(&key.species)?.atoms {
        let amount = moles.checked_mul(Rational::integer(i128::from(*atoms)))?;
        let totals = values.entry((key.compartment.clone(), *element)).or_insert([Rational::ZERO; 4]);
        totals[lane] = totals[lane].checked_add(amount)?;
    }
    Ok(())
}

fn element_balances(
    chemistry: &Chemistry,
    opening: &BTreeMap<StockKey, Rational>,
    closing: &BTreeMap<StockKey, Rational>,
    species: &[SpeciesBalance],
) -> Result<Vec<ElementBalance>> {
    let compartments: BTreeSet<_> = species.iter().map(|balance| &balance.key.compartment).collect();
    let mut values = Elements::new();
    for (inventory, lane) in [(opening, 0), (closing, 3)] {
        for (key, moles) in inventory {
            if compartments.contains(&key.compartment) {
                add_elements(chemistry, &mut values, key, lane, *moles)?;
            }
        }
    }
    for balance in species {
        add_elements(chemistry, &mut values, &balance.key, 1, balance.input)?;
        add_elements(chemistry, &mut values, &balance.key, 2, balance.output)?;
    }
    let mut result = Vec::new();
    for ((compartment, element), amounts) in values {
        if amounts[0].checked_add(amounts[1])?.checked_sub(amounts[2])? != amounts[3] {
            return Err(violation(format!("element {} in {compartment} does not close", element.symbol())));
        }
        result.push(ElementBalance {
            compartment,
            element,
            opening: amounts[0],
            input: amounts[1],
            output: amounts[2],
            closing: amounts[3],
        });
    }
    Ok(result)
}

/// Replay one whole supplied scenario, including independent raw observations.
///
/// Receipts are verified before reading measurements. A linked receipt must reproduce the
/// reading and can be used once. A model failure returns no partial result; observational
/// nonclosure returns its exact residual. Any requested cause attribution refuses 213.
pub fn audit(
    chemistry: Chemistry,
    opening: Vec<Stock>,
    transitions: &[Transition],
    quantizations: &[Quantization],
    observed: &[Observation],
) -> Result<Audit> {
    bounded(transitions.len(), "scenario transitions")?;
    let receipts = observations::receipts(quantizations)?;
    let observations = observations::observe(observed, &receipts)?;
    let mut ledger = ConservedLedger::new(chemistry, opening)?;
    let mut checked = Vec::with_capacity(transitions.len());
    for transition in transitions {
        checked.push(ledger.apply(transition)?);
    }
    Ok(Audit {
        inventory: ledger.inventory(),
        transitions: checked,
        quantizations: quantizations.to_vec(),
        observations,
    })
}
