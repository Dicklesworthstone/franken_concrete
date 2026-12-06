//! Sim hard-capacity commitments for reusable dispatch resources (plan §§19.3, 22.4).
//!
//! Each resource is a pool of interchangeable slots. One allocation can require
//! several pools over the same half-open service interval. An outstanding option
//! holds those slots until its deadline, even if service starts much later.

use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime, Interval};
use crate::units::{Result, UnitError};
use std::collections::BTreeMap;

fn invalid(detail: impl Into<String>) -> UnitError {
    UnitError::new(RefusalCode::InfeasibleAction, detail)
}

fn conflict(detail: impl Into<String>) -> UnitError {
    UnitError::new(RefusalCode::CapacityDoubleAllocated, detail)
}

/// Initial holder and contractual conversion deadline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holder {
    /// A binding option, convertible strictly before the deadline.
    Reservation {
        /// Exclusive conversion deadline.
        expires: ConcreteTime,
    },
    /// A firm order; its original identity is retained after cancellation.
    Order(String),
}

/// An indivisible claim on one or more reusable resource pools.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allocation {
    /// Stable scenario identity, preserved on conversion.
    pub id: String,
    /// Service window occupied in every named pool.
    pub service: Interval<ConcreteTime>,
    /// Number of slots needed simultaneously in each named pool.
    pub slots: BTreeMap<String, u64>,
    /// Contract permits cancellation before service begins.
    pub cancellable: bool,
    /// Current holder.
    pub holder: Holder,
}

/// Read-only allocation state at the simulation clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// A binding option occupies the service window.
    Reserved,
    /// The order occupies its service window.
    Ordered,
    /// Option deadline reached before conversion.
    Expired,
    /// Explicitly released before service.
    Cancelled,
}

/// A reservation book operation. It affects only this simulation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation {
    /// Create a contractual option or book an order directly.
    Book(Allocation),
    /// Transfer the same allocation to a firm order.
    Convert {
        /// Existing binding option.
        allocation: String,
        /// New order identity.
        order: String,
    },
    /// Release an active allocation under its cancellation rule.
    Cancel(String),
    /// Advance time, including to the exact tick of an option's expiry.
    Tick,
}

/// Stable replay key, simulation time, and operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Idempotency key shared across all event kinds.
    pub id: String,
    /// Time of the original action.
    pub at: ConcreteTime,
    /// Immutable event payload.
    pub operation: Operation,
}

#[derive(Clone, Debug)]
struct Entry {
    allocation: Allocation,
    cancelled: bool,
}

impl Entry {
    fn status(&self, at: ConcreteTime) -> Status {
        if self.cancelled {
            return Status::Cancelled;
        }
        match self.allocation.holder {
            Holder::Order(_) => Status::Ordered,
            Holder::Reservation { expires } if at >= expires => Status::Expired,
            Holder::Reservation { .. } => Status::Reserved,
        }
    }
}

/// In-memory Sim book of hard commitments, with monotone event time and atomic multiresource booking.
#[derive(Debug)]
pub struct ReservationBook {
    capacity: BTreeMap<String, u64>,
    entries: BTreeMap<String, Entry>,
    events: BTreeMap<String, Event>,
    clock: ConcreteTime,
}

impl ReservationBook {
    /// Bind pool capacities for this replay, in positive whole slots.
    pub fn new(clock: ConcreteTime, capacity: BTreeMap<String, u64>) -> Result<Self> {
        if capacity.is_empty() || capacity.iter().any(|(name, slots)| name.trim().is_empty() || *slots == 0) {
            return Err(invalid("resource pools require a name and positive capacity"));
        }
        Ok(Self { capacity, entries: BTreeMap::new(), events: BTreeMap::new(), clock })
    }

    /// Last committed simulation time.
    pub fn clock(&self) -> ConcreteTime {
        self.clock
    }

    /// Allocations in stable identity order, including expired and cancelled records.
    pub fn allocations(&self) -> impl Iterator<Item = (&Allocation, Status)> {
        self.entries.values().map(|e| (&e.allocation, e.status(self.clock)))
    }

    /// Lowest uncommitted slot count anywhere in a current or future window, given the book now.
    pub fn available(&self, resource: &str, window: Interval<ConcreteTime>) -> Result<u64> {
        if *window.start() < self.clock {
            return Err(invalid("availability requires a current or future interval"));
        }
        self.available_at(self.clock, resource, window)
    }

    fn available_at(&self, now: ConcreteTime, resource: &str, window: Interval<ConcreteTime>) -> Result<u64> {
        let capacity = self.capacity.get(resource).ok_or_else(|| invalid(format!("unknown resource {resource}")))?;
        let mut changes = BTreeMap::<ConcreteTime, i128>::new();
        for entry in self.entries.values() {
            if matches!(entry.status(now), Status::Expired | Status::Cancelled) {
                continue;
            }
            let claim = &entry.allocation;
            let Some(slots) = claim.slots.get(resource) else { continue };
            let start = *window.start().max(claim.service.start());
            let end = *window.end().min(claim.service.end());
            if start < end {
                *changes.entry(start).or_default() += i128::from(*slots);
                *changes.entry(end).or_default() -= i128::from(*slots);
            }
        }
        let mut used = 0;
        let mut peak = 0;
        for delta in changes.into_values() {
            used += delta;
            peak = peak.max(used);
        }
        u64::try_from(i128::from(*capacity) - peak).map_err(|_| conflict("committed capacity exceeds pool"))
    }

    fn check_order(&self, order: &str) -> Result<()> {
        if order.trim().is_empty() {
            return Err(invalid("order identity is empty"));
        }
        if self.entries.values().any(|entry| matches!(&entry.allocation.holder, Holder::Order(id) if id == order)) {
            return Err(conflict(format!("order {order} already owns an allocation")));
        }
        Ok(())
    }

    /// Apply a new event once. Returns false for an exact retry, even after later events.
    /// Every refusal leaves the clock and all allocations unchanged.
    pub fn apply(&mut self, event: Event) -> Result<bool> {
        if let Some(prior) = self.events.get(&event.id) {
            return if prior == &event {
                Ok(false)
            } else {
                Err(conflict("event identity reused with changed content"))
            };
        }
        let at = event.at;
        if event.id.trim().is_empty() || at < self.clock {
            return Err(invalid("new event requires an identity and monotone event time"));
        }
        match &event.operation {
            Operation::Book(allocation) => {
                if allocation.id.trim().is_empty() || allocation.slots.is_empty() || *allocation.service.start() < at {
                    return Err(invalid(
                        "booking requires an identity, resource claims and a current or future service window",
                    ));
                }
                if self.entries.contains_key(&allocation.id) {
                    return Err(conflict("allocation identity already used"));
                }
                match &allocation.holder {
                    Holder::Reservation { expires } if *expires <= at || expires > allocation.service.start() => {
                        return Err(invalid("option deadline must follow booking and precede or equal service start"));
                    }
                    Holder::Order(order) => self.check_order(order)?,
                    _ => {}
                }
                for (resource, slots) in &allocation.slots {
                    if *slots == 0 {
                        return Err(invalid("slot claim must be positive"));
                    }
                    if *slots > self.available_at(at, resource, allocation.service)? {
                        return Err(conflict(format!("insufficient slots in pool {resource}")));
                    }
                }
                self.entries.insert(allocation.id.clone(), Entry { allocation: allocation.clone(), cancelled: false });
            }
            Operation::Convert { allocation, order } => {
                self.check_order(order)?;
                let entry = self.entries.get_mut(allocation).ok_or_else(|| invalid("unknown allocation"))?;
                if entry.status(at) != Status::Reserved {
                    return Err(conflict("conversion requires an unexpired reservation"));
                }
                entry.allocation.holder = Holder::Order(order.clone());
            }
            Operation::Cancel(id) => {
                let entry = self.entries.get_mut(id).ok_or_else(|| invalid("unknown allocation"))?;
                if matches!(entry.status(at), Status::Expired | Status::Cancelled)
                    || !entry.allocation.cancellable
                    || at >= *entry.allocation.service.start()
                {
                    return Err(invalid("cancellation unavailable for these terms, state or service time"));
                }
                entry.cancelled = true;
            }
            Operation::Tick => {}
        }
        self.clock = at;
        self.events.insert(event.id.clone(), event);
        Ok(true)
    }
}
