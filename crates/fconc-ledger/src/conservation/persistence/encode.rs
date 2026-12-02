//! Versioned little-endian encoding, without serde or floating-point values.

use super::{MAGIC, MAX_BYTES, MAX_ITEMS, MAX_TEXT, Opening, Record, Result, budget};
use crate::conservation::*;
use fconc_core::units::balance::Element;
use fconc_core::units::{HeatingValue, Rational};

pub(super) fn record(value: &Record) -> Result<Vec<u8>> {
    let mut encoder = Encoder { bytes: Vec::new() };
    encoder.raw(MAGIC)?;
    match value {
        Record::Opening(value) => {
            encoder.byte(0)?;
            encoder.opening(value)?;
        }
        Record::Transition(value) => {
            encoder.byte(1)?;
            encoder.transition(value)?;
        }
    }
    Ok(encoder.bytes)
}

struct Encoder {
    bytes: Vec<u8>,
}

impl Encoder {
    fn raw(&mut self, bytes: &[u8]) -> Result<()> {
        if self.bytes.len().checked_add(bytes.len()).is_none_or(|len| len > MAX_BYTES) {
            return Err(budget());
        }
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }

    fn byte(&mut self, value: u8) -> Result<()> {
        self.raw(&[value])
    }

    fn integer(&mut self, value: i128) -> Result<()> {
        self.raw(&value.to_le_bytes())
    }

    fn rational(&mut self, value: Rational) -> Result<()> {
        self.integer(value.num())?;
        self.integer(value.den())
    }

    fn text(&mut self, value: &str) -> Result<()> {
        if value.len() > MAX_TEXT {
            return Err(budget());
        }
        self.raw(&(value.len() as u16).to_le_bytes())?;
        self.raw(value.as_bytes())
    }

    fn count(&mut self, len: usize) -> Result<()> {
        if len > MAX_ITEMS {
            return Err(budget());
        }
        self.raw(&(len as u32).to_le_bytes())
    }

    fn vector<T>(&mut self, values: &[T], encode: fn(&mut Self, &T) -> Result<()>) -> Result<()> {
        self.count(values.len())?;
        for value in values {
            encode(self, value)?;
        }
        Ok(())
    }

    fn opening(&mut self, value: &Opening) -> Result<()> {
        self.vector(&value.species, Self::species)?;
        self.vector(&value.reactions, Self::reaction)?;
        self.vector(&value.inventory, Self::stock)
    }

    fn species(&mut self, value: &Species) -> Result<()> {
        self.text(&value.id)?;
        self.count(value.atoms.len())?;
        for (element, count) in &value.atoms {
            let tag = match element {
                Element::H => 0,
                Element::C => 1,
                Element::N => 2,
                Element::O => 3,
                Element::Na => 4,
                Element::Mg => 5,
                Element::Al => 6,
                Element::Si => 7,
                Element::P => 8,
                Element::S => 9,
                Element::Cl => 10,
                Element::K => 11,
                Element::Ca => 12,
                Element::Fe => 13,
            };
            self.byte(tag)?;
            self.raw(&count.to_le_bytes())?;
        }
        Ok(())
    }

    fn reaction(&mut self, value: &Reaction) -> Result<()> {
        self.text(&value.id)?;
        self.count(value.stoichiometry.len())?;
        for (species, coefficient) in &value.stoichiometry {
            self.text(species)?;
            self.raw(&coefficient.to_le_bytes())?;
        }
        self.raw(value.enthalpy_claim.as_bytes())
    }

    fn key(&mut self, value: &StockKey) -> Result<()> {
        self.text(&value.compartment)?;
        self.text(&value.species)
    }

    fn stock(&mut self, value: &Stock) -> Result<()> {
        self.key(&value.key)?;
        self.rational(value.moles)
    }

    fn flow(&mut self, value: &BoundaryFlow) -> Result<()> {
        self.key(&value.key)?;
        self.text(&value.boundary)?;
        self.byte(match value.direction {
            Direction::Input => 0,
            Direction::Output => 1,
        })?;
        self.rational(value.moles)?;
        self.raw(value.evidence.as_bytes())
    }

    fn transfer(&mut self, value: &Transfer) -> Result<()> {
        self.text(&value.species)?;
        self.text(&value.from)?;
        self.text(&value.to)?;
        self.rational(value.moles)
    }

    fn extent(&mut self, value: &ReactionExtent) -> Result<()> {
        self.text(&value.reaction)?;
        self.text(&value.compartment)?;
        self.rational(value.moles)
    }

    fn basis(&mut self, value: HeatingValue) -> Result<()> {
        self.byte(match value {
            HeatingValue::Higher => 0,
            HeatingValue::Lower => 1,
            HeatingValue::NotApplicable => 2,
        })
    }

    fn energy_amount(&mut self, value: &EnergyAmount) -> Result<()> {
        self.integer(value.quanta)?;
        self.basis(value.basis)
    }

    fn energy(&mut self, value: &EnergyBalance) -> Result<()> {
        self.text(&value.key)?;
        self.basis(value.basis)?;
        self.energy_amount(&value.opening)?;
        self.vector(&value.inputs, Self::energy_amount)?;
        self.vector(&value.outputs, Self::energy_amount)?;
        self.energy_amount(&value.closing)
    }

    fn delivery(&mut self, value: &DeliveryReconciliation) -> Result<()> {
        self.text(&value.load)?;
        self.integer(value.ticketed)?;
        self.integer(value.rejected)?;
        self.integer(value.returned)?;
        self.integer(value.delivered)
    }

    fn posting(&mut self, value: &Posting) -> Result<()> {
        self.text(&value.account)?;
        self.integer(value.debit)?;
        self.integer(value.credit)
    }

    fn journal(&mut self, value: &BalancedJournalEntry) -> Result<()> {
        self.text(&value.id)?;
        self.text(&value.currency)?;
        self.raw(&value.price_year.to_le_bytes())?;
        self.vector(&value.postings, Self::posting)
    }

    fn transition(&mut self, value: &Transition) -> Result<()> {
        self.raw(value.cause.as_bytes())?;
        self.vector(&value.flows, Self::flow)?;
        self.vector(&value.transfers, Self::transfer)?;
        self.vector(&value.reactions, Self::extent)?;
        self.vector(&value.closing, Self::stock)?;
        self.vector(&value.energy, Self::energy)?;
        self.vector(&value.deliveries, Self::delivery)?;
        self.vector(&value.journals, Self::journal)
    }
}
