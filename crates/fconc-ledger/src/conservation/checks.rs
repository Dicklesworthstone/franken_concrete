//! Energy, delivery and double-entry checks retain their distinct semantics.

use super::{Transition, bounded, name, violation};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::{HeatingValue, Rational, Result, UnitError};
use std::collections::BTreeSet;

pub(super) fn additional(transition: &Transition) -> Result<()> {
    bounded(transition.energy.len(), "energy balances")?;
    bounded(transition.deliveries.len(), "delivery reconciliations")?;
    bounded(transition.journals.len(), "journal entries")?;
    let mut energy_ids = BTreeSet::new();
    for balance in &transition.energy {
        name(&balance.key, "energy account")?;
        if !energy_ids.insert(&balance.key) {
            return Err(violation("duplicate energy account in one transition"));
        }
        if balance.basis == HeatingValue::NotApplicable {
            return Err(UnitError::new(RefusalCode::BasisMismatch, "an energy balance declares HHV or LHV"));
        }
        bounded(balance.inputs.len(), "energy inputs")?;
        bounded(balance.outputs.len(), "energy outputs")?;
        for amount in std::iter::once(&balance.opening)
            .chain(&balance.inputs)
            .chain(&balance.outputs)
            .chain(std::iter::once(&balance.closing))
        {
            if amount.basis != balance.basis {
                return Err(UnitError::new(RefusalCode::BasisMismatch, "mixed heating-value bases"));
            }
            if amount.quanta < 0 {
                return Err(violation("energy stocks and flows cannot be negative"));
            }
        }
        let mut expected = Rational::integer(balance.opening.quanta);
        for input in &balance.inputs {
            expected = expected.checked_add(Rational::integer(input.quanta))?;
        }
        for output in &balance.outputs {
            expected = expected.checked_sub(Rational::integer(output.quanta))?;
        }
        if expected != Rational::integer(balance.closing.quanta) {
            return Err(violation(format!("energy account {} does not close", balance.key)));
        }
    }
    let mut delivery_ids = BTreeSet::new();
    for delivery in &transition.deliveries {
        name(&delivery.load, "delivery load")?;
        if !delivery_ids.insert(&delivery.load) {
            return Err(violation("duplicate delivery in one transition"));
        }
        if [delivery.ticketed, delivery.rejected, delivery.returned, delivery.delivered]
            .iter()
            .any(|amount| *amount < 0)
        {
            return Err(violation("delivery quantities cannot be negative"));
        }
        let expected = Rational::integer(delivery.ticketed)
            .checked_sub(Rational::integer(delivery.rejected))?
            .checked_sub(Rational::integer(delivery.returned))?;
        if expected != Rational::integer(delivery.delivered) {
            return Err(violation("ticketed - rejected - returned must equal delivered mass"));
        }
    }
    let mut entry_ids = BTreeSet::new();
    for entry in &transition.journals {
        name(&entry.id, "journal entry")?;
        if !entry_ids.insert(&entry.id) {
            return Err(violation("duplicate journal entry in one transition"));
        }
        if entry.currency.len() != 3
            || !entry.currency.bytes().all(|byte| byte.is_ascii_uppercase())
            || entry.price_year == 0
        {
            return Err(UnitError::new(RefusalCode::BasisMismatch, "posting needs currency and price year"));
        }
        bounded(entry.postings.len(), "postings")?;
        if entry.postings.len() < 2 {
            return Err(violation("a journal entry needs at least two postings"));
        }
        let mut debit = Rational::ZERO;
        let mut credit = Rational::ZERO;
        for posting in &entry.postings {
            name(&posting.account, "posting account")?;
            if posting.debit < 0 || posting.credit < 0 || (posting.debit == 0) == (posting.credit == 0) {
                return Err(violation("a posting must have exactly one positive debit or credit"));
            }
            debit = debit.checked_add(Rational::integer(posting.debit))?;
            credit = credit.checked_add(Rational::integer(posting.credit))?;
        }
        if debit != credit {
            return Err(violation(format!("journal entry {} is unbalanced", entry.id)));
        }
    }
    Ok(())
}
