//! Strict bounded decoding, including canonical maps and reduced exact integers.

use super::{MAGIC, MAX_BYTES, MAX_ITEMS, MAX_TEXT, Opening, Record, Result, corrupt};
use crate::conservation::*;
use fconc_core::blake3::ContentHash;
use fconc_core::units::balance::Element;
use fconc_core::units::{HeatingValue, Rational};
use std::collections::BTreeMap;

pub(super) fn record(bytes: &[u8]) -> Result<Record> {
    if bytes.len() > MAX_BYTES {
        return Err(corrupt());
    }
    let mut decoder = Decoder { bytes };
    if decoder.take(MAGIC.len())? != MAGIC {
        return Err(corrupt());
    }
    let record = match decoder.byte()? {
        0 => Record::Opening(decoder.opening()?),
        1 => Record::Transition(decoder.transition()?),
        _ => return Err(corrupt()),
    };
    if !decoder.bytes.is_empty() {
        return Err(corrupt());
    }
    Ok(record)
}

struct Decoder<'a> {
    bytes: &'a [u8],
}

impl<'a> Decoder<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        if len > self.bytes.len() {
            return Err(corrupt());
        }
        let (head, tail) = self.bytes.split_at(len);
        self.bytes = tail;
        Ok(head)
    }

    fn fixed<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| corrupt())
    }

    fn byte(&mut self) -> Result<u8> {
        Ok(self.fixed::<1>()?[0])
    }

    fn integer(&mut self) -> Result<i128> {
        Ok(i128::from_le_bytes(self.fixed()?))
    }

    fn rational(&mut self) -> Result<Rational> {
        let numerator = self.integer()?;
        let denominator = self.integer()?;
        if denominator <= 0 {
            return Err(corrupt());
        }
        let value = Rational::new(numerator, denominator).map_err(|_| corrupt())?;
        if value.num() != numerator || value.den() != denominator {
            return Err(corrupt());
        }
        Ok(value)
    }

    fn text(&mut self) -> Result<String> {
        let len = usize::from(u16::from_le_bytes(self.fixed()?));
        if len > MAX_TEXT {
            return Err(corrupt());
        }
        String::from_utf8(self.take(len)?.to_vec()).map_err(|_| corrupt())
    }

    fn count(&mut self) -> Result<usize> {
        let count = u32::from_le_bytes(self.fixed()?) as usize;
        if count > MAX_ITEMS {
            return Err(corrupt());
        }
        Ok(count)
    }

    fn vector<T>(&mut self, decode: fn(&mut Self) -> Result<T>) -> Result<Vec<T>> {
        let count = self.count()?;
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            values.push(decode(self)?);
        }
        Ok(values)
    }

    fn hash(&mut self) -> Result<ContentHash> {
        Ok(ContentHash(self.fixed()?))
    }

    fn opening(&mut self) -> Result<Opening> {
        Ok(Opening {
            species: self.vector(Self::species)?,
            reactions: self.vector(Self::reaction)?,
            inventory: self.vector(Self::stock)?,
        })
    }

    fn element(&mut self) -> Result<Element> {
        const ELEMENTS: [Element; 14] = [
            Element::H,
            Element::C,
            Element::N,
            Element::O,
            Element::Na,
            Element::Mg,
            Element::Al,
            Element::Si,
            Element::P,
            Element::S,
            Element::Cl,
            Element::K,
            Element::Ca,
            Element::Fe,
        ];
        ELEMENTS.get(usize::from(self.byte()?)).copied().ok_or_else(corrupt)
    }

    fn species(&mut self) -> Result<Species> {
        let id = self.text()?;
        let count = self.count()?;
        let mut atoms = BTreeMap::<Element, u32>::new();
        for _ in 0..count {
            let element = self.element()?;
            let count = u32::from_le_bytes(self.fixed()?);
            if atoms.last_key_value().is_some_and(|(previous, _)| previous >= &element) {
                return Err(corrupt());
            }
            atoms.insert(element, count);
        }
        Ok(Species { id, atoms })
    }

    fn reaction(&mut self) -> Result<Reaction> {
        let id = self.text()?;
        let count = self.count()?;
        let mut stoichiometry = BTreeMap::<String, i32>::new();
        for _ in 0..count {
            let species = self.text()?;
            let coefficient = i32::from_le_bytes(self.fixed()?);
            if stoichiometry.last_key_value().is_some_and(|(previous, _)| previous >= &species) {
                return Err(corrupt());
            }
            stoichiometry.insert(species, coefficient);
        }
        Ok(Reaction { id, stoichiometry, enthalpy_claim: self.hash()? })
    }

    fn key(&mut self) -> Result<StockKey> {
        Ok(StockKey { compartment: self.text()?, species: self.text()? })
    }

    fn stock(&mut self) -> Result<Stock> {
        Ok(Stock { key: self.key()?, moles: self.rational()? })
    }

    fn flow(&mut self) -> Result<BoundaryFlow> {
        let key = self.key()?;
        let boundary = self.text()?;
        let direction = match self.byte()? {
            0 => Direction::Input,
            1 => Direction::Output,
            _ => return Err(corrupt()),
        };
        Ok(BoundaryFlow { key, boundary, direction, moles: self.rational()?, evidence: self.hash()? })
    }

    fn transfer(&mut self) -> Result<Transfer> {
        Ok(Transfer { species: self.text()?, from: self.text()?, to: self.text()?, moles: self.rational()? })
    }

    fn extent(&mut self) -> Result<ReactionExtent> {
        Ok(ReactionExtent { reaction: self.text()?, compartment: self.text()?, moles: self.rational()? })
    }

    fn basis(&mut self) -> Result<HeatingValue> {
        match self.byte()? {
            0 => Ok(HeatingValue::Higher),
            1 => Ok(HeatingValue::Lower),
            2 => Ok(HeatingValue::NotApplicable),
            _ => Err(corrupt()),
        }
    }

    fn energy_amount(&mut self) -> Result<EnergyAmount> {
        Ok(EnergyAmount { quanta: self.integer()?, basis: self.basis()? })
    }

    fn energy(&mut self) -> Result<EnergyBalance> {
        Ok(EnergyBalance {
            key: self.text()?,
            basis: self.basis()?,
            opening: self.energy_amount()?,
            inputs: self.vector(Self::energy_amount)?,
            outputs: self.vector(Self::energy_amount)?,
            closing: self.energy_amount()?,
        })
    }

    fn delivery(&mut self) -> Result<DeliveryReconciliation> {
        Ok(DeliveryReconciliation {
            load: self.text()?,
            ticketed: self.integer()?,
            rejected: self.integer()?,
            returned: self.integer()?,
            delivered: self.integer()?,
        })
    }

    fn posting(&mut self) -> Result<Posting> {
        Ok(Posting { account: self.text()?, debit: self.integer()?, credit: self.integer()? })
    }

    fn journal(&mut self) -> Result<BalancedJournalEntry> {
        Ok(BalancedJournalEntry {
            id: self.text()?,
            currency: self.text()?,
            price_year: u16::from_le_bytes(self.fixed()?),
            postings: self.vector(Self::posting)?,
        })
    }

    fn transition(&mut self) -> Result<Transition> {
        Ok(Transition {
            cause: self.hash()?,
            flows: self.vector(Self::flow)?,
            transfers: self.vector(Self::transfer)?,
            reactions: self.vector(Self::extent)?,
            closing: self.vector(Self::stock)?,
            energy: self.vector(Self::energy)?,
            deliveries: self.vector(Self::delivery)?,
            journals: self.vector(Self::journal)?,
        })
    }
}
