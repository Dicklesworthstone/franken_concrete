//! Explicit model inputs and audited results.

use fconc_core::blake3::ContentHash;
use fconc_core::units::balance::Element;
use fconc_core::units::{HeatingValue, Rational};
use std::collections::BTreeMap;

/// A species formula in the supplied immutable Sim registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Species {
    /// Stable species identifier.
    pub id: String,
    /// Positive atom counts; empty formulas and zero counts are refused.
    pub atoms: BTreeMap<Element, u32>,
}

/// Reaction row: negative coefficients consume, positive coefficients produce.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaction {
    /// Stable row identifier in this registry.
    pub id: String,
    /// Complete nonzero coefficients by species identifier.
    pub stoichiometry: BTreeMap<String, i32>,
    /// Caller-declared enthalpy claim; no energy conversion is inferred from it.
    pub enthalpy_claim: ContentHash,
}

/// Inventory partitioned by explicit compartment and registered species.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StockKey {
    /// Compartment, silo, lot or component identity.
    pub compartment: String,
    /// Registered species identifier.
    pub species: String,
}

/// One molecular inventory; moles are neither a mass nor a volume reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stock {
    /// Inventory identity.
    pub key: StockKey,
    /// Nonnegative exact molecular amount in moles.
    pub moles: Rational,
}

/// Direction across the declared system boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Into the system.
    Input,
    /// Out of the system.
    Output,
}

/// An external material movement, distinct from a stock correction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundaryFlow {
    /// Inventory receiving or supplying the flow.
    pub key: StockKey,
    /// Explicit physical boundary identifier.
    pub boundary: String,
    /// Direction across that boundary.
    pub direction: Direction,
    /// Strictly positive molecular amount in moles.
    pub moles: Rational,
    /// Caller-declared physical-flow evidence, not a quantization receipt.
    pub evidence: ContentHash,
}

/// An internal transfer has one source and one destination and cannot delete an element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    /// Registered species, unchanged by transfer.
    pub species: String,
    /// Source compartment.
    pub from: String,
    /// Destination compartment.
    pub to: String,
    /// Strictly positive molecular amount in moles.
    pub moles: Rational,
}

/// Extent of a registered reaction in one compartment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReactionExtent {
    /// Registered reaction identifier.
    pub reaction: String,
    /// Compartment containing all balanced reactants and products.
    pub compartment: String,
    /// Strictly positive extent in moles of the registered reaction.
    pub moles: Rational,
}

/// An energy amount with its explicitly declared basis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnergyAmount {
    /// Nonnegative energy in 10^-8 J.
    pub quanta: i128,
    /// HHV, LHV or non-fuel convention.
    pub basis: HeatingValue,
}

/// Energy closes on one HHV or LHV basis; reaction claims are not automatic heat inputs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnergyBalance {
    /// Account or compartment.
    pub key: String,
    /// Declared HHV or LHV convention.
    pub basis: HeatingValue,
    /// Opening energy.
    pub opening: EnergyAmount,
    /// Declared inputs, including reaction heat if separately modeled.
    pub inputs: Vec<EnergyAmount>,
    /// Declared outputs.
    pub outputs: Vec<EnergyAmount>,
    /// Closing energy.
    pub closing: EnergyAmount,
}

/// An explicit delivery identity in micrograms; volume is not conserved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryReconciliation {
    /// Unique delivery identity within a transition.
    pub load: String,
    /// Ticketed mass in micrograms.
    pub ticketed: i128,
    /// Rejected mass in micrograms.
    pub rejected: i128,
    /// Returned mass in micrograms.
    pub returned: i128,
    /// Delivered mass in micrograms.
    pub delivered: i128,
}

/// A debit or credit; an entry cannot populate both sides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posting {
    /// Account identifier.
    pub account: String,
    /// Debit in declared minor units.
    pub debit: i128,
    /// Credit in declared minor units.
    pub credit: i128,
}

/// Double-entry posting on one currency and price-year basis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalancedJournalEntry {
    /// Entry identity, unique within a transition.
    pub id: String,
    /// Supplied three-letter uppercase currency identifier.
    pub currency: String,
    /// Explicit price year.
    pub price_year: u16,
    /// Complete postings; account admission beyond balance is not established.
    pub postings: Vec<Posting>,
}

/// One atomic modeled event with exactly one closing for every touched stock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transition {
    /// Unique causing event identity, never generated from wall-clock time.
    pub cause: ContentHash,
    /// External physical movements.
    pub flows: Vec<BoundaryFlow>,
    /// Paired internal movements.
    pub transfers: Vec<Transfer>,
    /// Extents from the immutable chemistry registry.
    pub reactions: Vec<ReactionExtent>,
    /// Asserted closings for exactly the stocks touched by this event.
    pub closing: Vec<Stock>,
    /// Additional energy identities.
    pub energy: Vec<EnergyBalance>,
    /// Additional delivery identities.
    pub deliveries: Vec<DeliveryReconciliation>,
    /// Additional balanced postings.
    pub journals: Vec<BalancedJournalEntry>,
}

/// Cause-bound arithmetic evidence, separate from physical observations and flows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantization {
    /// Operation identifier, unique within a scenario.
    pub operation: String,
    /// Causing event or calculation reference.
    pub cause: ContentHash,
    /// Arithmetic unit; linked readings must match it.
    pub unit: String,
    /// Exact input in the unit's quanta.
    pub input: Rational,
    /// Positive lattice resolution.
    pub quantum: i128,
    /// Claimed half-even output in quanta.
    pub output: i128,
    /// Output minus input; the older rational receipt uses the inverse convention.
    pub residual: Rational,
}

/// A reading may cite the exact arithmetic operation that produced it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// Original exact reading, retained without adjustment.
    pub raw: Rational,
    /// Optional producing arithmetic operation, never a physical correction term.
    pub quantization: Option<String>,
}

/// Raw observed period balance; nonclosure is a result, not a model refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    /// Period/measurement identity, unique within a scenario.
    pub id: String,
    /// Declared physical support/period identifier.
    pub support: String,
    /// Common quanta unit for every term and linked arithmetic receipt.
    pub unit: String,
    /// Caller-declared provenance; authentication is outside this Sim audit.
    pub evidence: ContentHash,
    /// Raw opening measurement.
    pub opening: Reading,
    /// Raw measured inputs.
    pub inputs: Vec<Reading>,
    /// Raw measured outputs.
    pub outputs: Vec<Reading>,
    /// Raw closing measurement.
    pub closing: Reading,
    /// Attribution is refused without a separating-measurement model.
    pub attribution: Option<String>,
}

/// Checked species identity with reaction production derived from extents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeciesBalance {
    /// Inventory being checked.
    pub key: StockKey,
    /// Opening moles.
    pub opening: Rational,
    /// Incoming moles.
    pub input: Rational,
    /// Outgoing moles.
    pub output: Rational,
    /// Produced minus consumed moles.
    pub reaction_net: Rational,
    /// Checked closing moles.
    pub closing: Rational,
}

/// An atomic balance has no production term.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementBalance {
    /// Compartment whose entire inventory is balanced.
    pub compartment: String,
    /// Conserved element.
    pub element: Element,
    /// Opening atomic moles across all species, including untouched species.
    pub opening: Rational,
    /// Incoming atomic moles.
    pub input: Rational,
    /// Outgoing atomic moles.
    pub output: Rational,
    /// Closing atomic moles across all species.
    pub closing: Rational,
}

/// Checked balances for one event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitionAudit {
    /// Causing event.
    pub cause: ContentHash,
    /// Species checks in key order.
    pub species: Vec<SpeciesBalance>,
    /// Element checks in compartment/element order.
    pub elements: Vec<ElementBalance>,
    /// Counts of energy, delivery and posting checks.
    pub additional_checks: [usize; 3],
}

/// Unadjusted observation with arithmetic contributions separated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedResidual {
    /// Complete original observation and provenance.
    pub observation: Observation,
    /// Opening + inputs - outputs - closing using raw terms.
    pub raw_residual: Rational,
    /// Signed contribution of rounded-minus-exact arithmetic terms.
    pub quantization_contribution: Rational,
    /// Raw minus arithmetic; not a causal estimate.
    pub physical_residual: Rational,
}

/// Successful whole-scenario replay; failures expose no partial inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Audit {
    /// Final molecular inventory.
    pub inventory: Vec<Stock>,
    /// Checked model transitions.
    pub transitions: Vec<TransitionAudit>,
    /// Validated arithmetic evidence.
    pub quantizations: Vec<Quantization>,
    /// Raw observations and unattributed residuals.
    pub observations: Vec<ObservedResidual>,
}
