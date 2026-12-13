//! Exact commercial comparison of two alternatives for one indivisible plant window (§22.9).
use super::{Allocation, Event, Holder, Operation, ReservationBook, Status, invalid};
use crate::money::Money;
use crate::time::{ConcreteTime, Interval};
use crate::units::{Rational, Result};
use std::cmp::Ordering;
use std::collections::BTreeMap;

/// The whole available plant window. Each dispatch slot represents one cubic yard.
pub struct PlantWindow {
    /// Plant resource ID.
    pub plant: String,
    /// Whole cubic yards in the indivisible job.
    pub volume_yd3: u64,
    /// Time of the initial offer.
    pub offered_at: ConcreteTime,
    /// When the award would exercise the option.
    pub exercise_at: ConcreteTime,
    /// Exclusive option deadline.
    pub expires: ConcreteTime,
    /// Service interval shared by both alternatives.
    pub service: Interval<ConcreteTime>,
}

impl PlantWindow {
    fn book(&self, id: &str, holder: Holder) -> Result<ReservationBook> {
        let capacity = BTreeMap::from([(self.plant.clone(), self.volume_yd3)]);
        let mut book = ReservationBook::new(self.offered_at, capacity.clone())?;
        let allocation =
            Allocation { id: id.to_owned(), service: self.service, slots: capacity, cancellable: false, holder };
        book.apply(Event { id: "offer".into(), at: self.offered_at, operation: Operation::Book(allocation) })?;
        Ok(book)
    }

    fn snapshot(&self, book: &ReservationBook) -> Result<Position> {
        let (allocation, status) = book.allocations().next().ok_or_else(|| invalid("missing modelled allocation"))?;
        Ok(Position {
            allocation_id: allocation.id.clone(),
            holder: allocation.holder.clone(),
            status,
            at: book.clock(),
            available_yd3: book.available(&self.plant, self.service)?,
        })
    }
}

/// Paid, non-refundable option and the two jobs' economic assumptions.
/// All amounts must have matching currency, price year and basis.
pub struct Terms {
    /// Cash collected when the binding option is granted.
    pub fee: Money,
    /// Apply the collected fee as a payment against the projected conversion invoice.
    pub credit_on_conversion: bool,
    /// Gross delivery invoice if the converted order is fulfilled.
    pub gross_invoice: Money,
    /// Cost to fulfill the converted job.
    pub fulfillment_cost: Money,
    /// Margin realizable from other work on expiry.
    pub salvage_margin: Money,
    /// Delivered margin from accepting the competing firm order.
    pub firm_margin: Money,
}

/// State observed in the shared dispatch book.
pub struct Position {
    /// Stable allocation identity through conversion or expiry.
    pub allocation_id: String,
    /// Actual book holder.
    pub holder: Holder,
    /// Actual book status.
    pub status: Status,
    /// Time at which the book was queried.
    pub at: ConcreteTime,
    /// Lowest free cubic yards during the service window.
    pub available_yd3: u64,
}

/// The paths and economic outcomes for the stated contract.
pub struct Comparison {
    /// State immediately after collecting the option payment.
    pub reserved: Position,
    /// Simulated cash collected at booking.
    pub fee_cash: Money,
    /// Revenue from concrete delivered at booking (always zero).
    pub delivered_revenue_at_booking: Money,
    /// State after successful exercise.
    pub converted: Position,
    /// Fee applied to the gross delivery invoice when fulfilled.
    pub invoice_credit: Money,
    /// Remaining invoice after applying the fee on fulfillment.
    pub invoice_balance: Money,
    /// Paid fee plus remaining invoice less fulfillment cost.
    pub converted_margin: Money,
    /// Option status at its exact deadline if unexercised.
    pub expired: Position,
    /// Retained fee plus salvage from the released window.
    pub expired_margin: Money,
    /// Direct firm order on its own alternative path.
    pub firm: Position,
    /// Supplied firm margin, comparable to the two reserve outcomes.
    pub firm_margin: Money,
}

/// Run paid hold, conversion, expiry and direct booking through dispatch's reservation book.
pub fn compare(window: &PlantWindow, terms: &Terms) -> Result<Comparison> {
    if terms.fee.quanta() < 0 || terms.gross_invoice.quanta() < 0 || terms.fulfillment_cost.quanta() < 0 {
        return Err(invalid("option fee, invoice and fulfillment cost must be nonnegative"));
    }
    let zero = terms.fee.checked_sub(&terms.fee)?;
    let invoice_credit = if terms.credit_on_conversion { terms.fee.clone() } else { zero.clone() };
    let invoice_balance = terms.gross_invoice.checked_sub(&invoice_credit)?;
    if invoice_balance.quanta() < 0 {
        return Err(invalid("option credit exceeds the gross invoice"));
    }
    let converted_margin = invoice_balance.checked_sub(&terms.fulfillment_cost)?.checked_add(&terms.fee)?;
    let expired_margin = terms.fee.checked_add(&terms.salvage_margin)?;
    terms.firm_margin.try_cmp(&converted_margin)?;

    let option = Holder::Reservation { expires: window.expires };
    let mut award = window.book("option", option.clone())?;
    let reserved = window.snapshot(&award)?;
    award.apply(Event {
        id: "award".into(),
        at: window.exercise_at,
        operation: Operation::Convert { allocation: reserved.allocation_id.clone(), order: "awarded-job".into() },
    })?;
    let converted = window.snapshot(&award)?;
    let mut lapse = window.book("option", option)?;
    lapse.apply(Event { id: "deadline".into(), at: window.expires, operation: Operation::Tick })?;
    let expired = window.snapshot(&lapse)?;
    let firm = window.snapshot(&window.book("firm", Holder::Order("firm-job".into()))?)?;
    Ok(Comparison {
        reserved,
        fee_cash: terms.fee.clone(),
        delivered_revenue_at_booking: zero,
        converted,
        invoice_credit,
        invoice_balance,
        converted_margin,
        expired,
        expired_margin,
        firm,
        firm_margin: terms.firm_margin.clone(),
    })
}

/// Exact set of award probabilities at which the two choices have equal value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakEven {
    /// One equality in [0,1], including endpoint ties.
    At(Rational),
    /// The two choices have identical value throughout [0,1].
    All,
    /// There is no tie on [0,1].
    None,
}

/// Compare reserve versus firm at a particular award probability.
pub struct Valuation {
    /// Expected reserve margin in exact major currency units.
    pub reserve_margin: Rational,
    /// Reserve margin compared with the firm margin.
    pub ordering: Ordering,
}

/// Exact major currency units, preserving the money lattice without rounding.
pub fn major(amount: &Money) -> Result<Rational> {
    Rational::new(amount.quanta(), amount.currency.quanta_per_major())
}

impl Comparison {
    /// Probability at which the reserve and firm margins are equal.
    pub fn break_even(&self) -> Result<BreakEven> {
        let low = major(&self.expired_margin)?;
        let high = major(&self.converted_margin)?;
        let firm = major(&self.firm_margin)?;
        if high == low {
            return Ok(if firm == low { BreakEven::All } else { BreakEven::None });
        }
        if !(low.min(high)..=low.max(high)).contains(&firm) {
            return Ok(BreakEven::None);
        }
        let p = firm.checked_sub(low)?.checked_div(high.checked_sub(low)?)?;
        Ok(BreakEven::At(p))
    }

    /// Treat the supplied award probability as a scenario assumption.
    pub fn at(&self, probability: Rational) -> Result<Valuation> {
        if !(Rational::ZERO..=Rational::ONE).contains(&probability) {
            return Err(invalid("award probability must lie in [0, 1]"));
        }
        let reserve_margin = major(&self.converted_margin)?
            .checked_mul(probability)?
            .checked_add(major(&self.expired_margin)?.checked_mul(Rational::ONE.checked_sub(probability)?)?)?;
        Ok(Valuation { reserve_margin, ordering: reserve_margin.cmp(&major(&self.firm_margin)?) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refusal::RefusalCode;

    #[test]
    fn accepting_the_competing_order_on_the_held_slot_is_refused() {
        let window = PlantWindow {
            plant: "plant".into(),
            volume_yd3: 100,
            offered_at: ConcreteTime(0),
            exercise_at: ConcreteTime(4),
            expires: ConcreteTime(10),
            service: Interval::new(ConcreteTime(20), ConcreteTime(30)).unwrap(),
        };
        let mut held = window.book("option", Holder::Reservation { expires: window.expires }).unwrap();
        let firm = window.book("firm", Holder::Order("firm-job".into())).unwrap();
        let proposed = firm.allocations().next().unwrap().0.clone();
        let error = held
            .apply(Event {
                id: "accept-competing-order".into(),
                at: window.exercise_at,
                operation: Operation::Book(proposed),
            })
            .unwrap_err();
        assert_eq!(error.code, RefusalCode::CapacityDoubleAllocated);
        assert_eq!(held.allocations().count(), 1);
        assert_eq!(held.available(&window.plant, window.service).unwrap(), 0);
    }
}
