//! The economic boundary (plan P4 §27.9, ADR-GYM-22; GPR EM-19; IR-14): the M0 toy that GATE-ECON-01 checks.
//!
//! One group ledger holds actual cash, each payment with its date, discount factor, entity and class, and the
//! non-cash stock movements of inventory. Two views value it at the anchor (d(anchor) = 1):
//! - [`EconomicBoundary::EnterpriseValue`], the default objective: the present value of unlevered free cash flow
//!   (operating, investing, and tax recorded on an unlevered basis), plus the separately valued financing effects
//!   (fees, and a registered tax shield), plus the terminal operating assets at their continuation values;
//! - [`EconomicBoundary::EquityValue`], the reconciliation view: owner distributions less owner contributions, plus
//!   terminal equity after all liabilities: cash carried forward on the discount curve, plus operating assets, less
//!   the debt principal outstanding at its settlement amount.
//!
//! Borrowing adds cash and an equal liability, not wealth. A purchase then consumed counts once, as its cash. An
//! intra-group transfer moves entity cash and never group cash. [`GroupLedger::reconcile`] gives both views and their
//! difference, which is exactly the net present value of the debt's principal and interest on the ledger's curve:
//! 0 for debt priced on that curve.
//!
//! Refusals: a date outside [anchor, horizon], or before an earlier event, 169; a second discount factor for one
//! date, or a payment in another monetary basis, 161; a payment whose sign contradicts its class, a repayment of more
//! principal than the group owes, or a holding driven below zero, 606; a terminal holding with no continuation value,
//! 641 (no caller-supplied terminal value). This toy does not compute tax, accrue unpaid interest, or value options;
//! the caller records tax on an unlevered basis and the shield separately.

use std::collections::BTreeMap;

use crate::blake3::ContentHash;
use crate::econ::{DatedDiscount, ExactMoney, MonetaryBasis};
use crate::money::Money;
use crate::refusal::RefusalCode;
use crate::time::ConcreteTime;
use crate::units::{Rational, UnitError};

/// A group entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Entity(pub ContentHash);

/// An inventory item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Item(pub ContentHash);

/// Which value a ledger is read at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EconomicBoundary {
    /// Unlevered free cash flow plus separately valued financing effects; the default objective.
    EnterpriseValue,
    /// Owner flows plus terminal equity after all liabilities; the reconciliation view.
    EquityValue,
}

/// The class of an actual payment, signed as the group's inflow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    /// Operating receipts and payments; either sign.
    Operating,
    /// Capital spending and asset sales; either sign.
    Investing,
    /// Tax on an unlevered basis; either sign.
    Tax,
    /// The registered financing tax shield, the levered tax saving; either sign.
    TaxShield,
    /// Debt principal received; an inflow.
    DebtDraw,
    /// Debt principal repaid; an outflow.
    DebtRepay,
    /// Interest paid; an outflow.
    Interest,
    /// Financing fees paid; an outflow.
    Fee,
    /// Owner capital received; an inflow.
    OwnerContribution,
    /// Owner distributions paid; an outflow.
    OwnerDistribution,
    /// Cash moved from the payment's entity to another group entity; an outflow of the sender.
    IntraGroup {
        /// The receiving entity.
        to: Entity,
    },
}

impl Flow {
    /// Whether a signed amount (in quanta) fits the class.
    const fn admits(self, quanta: i128) -> bool {
        match self {
            Self::DebtDraw | Self::OwnerContribution => quanta >= 0,
            Self::DebtRepay | Self::Interest | Self::Fee | Self::OwnerDistribution | Self::IntraGroup { .. } => {
                quanta <= 0
            }
            Self::Operating | Self::Investing | Self::Tax | Self::TaxShield => true,
        }
    }

    const fn enterprise(self) -> bool {
        matches!(self, Self::Operating | Self::Investing | Self::Tax | Self::TaxShield | Self::Fee)
    }

    const fn owner(self) -> bool {
        matches!(self, Self::OwnerContribution | Self::OwnerDistribution)
    }

    const fn debt(self) -> bool {
        matches!(self, Self::DebtDraw | Self::DebtRepay | Self::Interest)
    }

    const fn principal(self) -> bool {
        matches!(self, Self::DebtDraw | Self::DebtRepay)
    }
}

/// One actual payment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashEvent {
    /// Payment date and its discount factor.
    pub dated: DatedDiscount,
    /// Paying or receiving entity.
    pub entity: Entity,
    /// Class.
    pub flow: Flow,
    /// The group's signed inflow, on the cash lattice.
    pub amount: Money,
}

/// One non-cash stock movement: a receipt (positive) or a consumption or shipment (negative).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StockEvent {
    /// Movement date.
    pub at: ConcreteTime,
    /// Holding entity.
    pub entity: Entity,
    /// Item.
    pub item: Item,
    /// Signed quantity.
    pub quantity: Rational,
}

/// The ledger's terminal state at the horizon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terminal {
    /// Group cash carried forward to the horizon on the discount curve.
    pub cash_forward: ExactMoney,
    /// Holdings at their continuation values.
    pub operating_assets: ExactMoney,
    /// Debt principal outstanding.
    pub debt_outstanding: ExactMoney,
}

/// Both views and their difference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reconciliation {
    /// [`EconomicBoundary::EnterpriseValue`].
    pub enterprise: ExactMoney,
    /// [`EconomicBoundary::EquityValue`].
    pub equity: ExactMoney,
    /// Present value of debt principal and interest, less the principal outstanding at the horizon.
    pub debt_npv: ExactMoney,
}

fn code(e: UnitError) -> RefusalCode {
    e.code
}

/// One group's cash and stock over [anchor, horizon].
#[derive(Clone, Debug)]
pub struct GroupLedger {
    basis: MonetaryBasis,
    anchor: ConcreteTime,
    horizon: DatedDiscount,
    last: ConcreteTime,
    factors: BTreeMap<ConcreteTime, Rational>,
    cash: Vec<CashEvent>,
    stock: BTreeMap<(Entity, Item), Rational>,
}

impl GroupLedger {
    /// An empty ledger. The horizon must follow the anchor (169).
    pub fn new(anchor: ConcreteTime, horizon: DatedDiscount, basis: MonetaryBasis) -> Result<Self, RefusalCode> {
        if horizon.at() <= anchor {
            return Err(RefusalCode::TimeOverflow);
        }
        let factors = [(anchor, Rational::ONE), (horizon.at(), horizon.factor())].into_iter().collect();
        Ok(Self { basis, anchor, horizon, last: anchor, factors, cash: Vec::new(), stock: BTreeMap::new() })
    }

    /// The horizon and its discount factor.
    #[must_use]
    pub const fn horizon(&self) -> DatedDiscount {
        self.horizon
    }

    fn date(&self, at: ConcreteTime) -> Result<(), RefusalCode> {
        if at < self.anchor || at > self.horizon.at() || at < self.last {
            return Err(RefusalCode::TimeOverflow);
        }
        Ok(())
    }

    /// Records a payment; a refused one changes nothing.
    pub fn record_cash(&mut self, e: CashEvent) -> Result<(), RefusalCode> {
        let at = e.dated.at();
        self.date(at)?;
        if self.factors.get(&at).is_some_and(|f| *f != e.dated.factor()) || MonetaryBasis::of(&e.amount) != self.basis {
            return Err(RefusalCode::BasisMismatch);
        }
        if !e.flow.admits(e.amount.quanta()) {
            return Err(RefusalCode::InfeasibleAction);
        }
        if e.flow == Flow::DebtRepay {
            let left = self.sum(Flow::principal)?.checked_add(&ExactMoney::from_money(&e.amount)).map_err(code)?;
            if left.quanta() < Rational::ZERO {
                return Err(RefusalCode::InfeasibleAction);
            }
        }
        self.factors.insert(at, e.dated.factor());
        self.last = at;
        self.cash.push(e);
        Ok(())
    }

    /// Records a stock movement; a holding cannot go below zero (606). A refused one changes nothing.
    pub fn record_stock(&mut self, e: StockEvent) -> Result<(), RefusalCode> {
        self.date(e.at)?;
        let held = self.stock.get(&(e.entity, e.item)).copied().unwrap_or(Rational::ZERO);
        let after = held.checked_add(e.quantity).map_err(code)?;
        if after < Rational::ZERO {
            return Err(RefusalCode::InfeasibleAction);
        }
        self.last = e.at;
        self.stock.insert((e.entity, e.item), after);
        Ok(())
    }

    fn zero(&self) -> ExactMoney {
        ExactMoney::from_quanta(Rational::ZERO, self.basis.clone())
    }

    /// Present value at the anchor of the payments whose class passes `keep`.
    fn pv(&self, keep: impl Fn(Flow) -> bool) -> Result<ExactMoney, RefusalCode> {
        let mut total = self.zero();
        for e in self.cash.iter().filter(|e| keep(e.flow)) {
            let pv = ExactMoney::from_money(&e.amount).checked_scale(e.dated.factor()).map_err(code)?;
            total = total.checked_add(&pv).map_err(code)?;
        }
        Ok(total)
    }

    /// Undiscounted signed cash of the payments whose class passes `keep`.
    fn sum(&self, keep: impl Fn(Flow) -> bool) -> Result<ExactMoney, RefusalCode> {
        let mut total = self.zero();
        for e in self.cash.iter().filter(|e| keep(e.flow)) {
            total = total.checked_add(&ExactMoney::from_money(&e.amount)).map_err(code)?;
        }
        Ok(total)
    }

    /// An entity's undiscounted cash balance, counting transfers it sends and receives.
    pub fn entity_cash(&self, entity: Entity) -> Result<ExactMoney, RefusalCode> {
        let mut total = self.zero();
        for e in &self.cash {
            let amount = ExactMoney::from_money(&e.amount);
            if e.entity == entity {
                total = total.checked_add(&amount).map_err(code)?;
            }
            if e.flow == (Flow::IntraGroup { to: entity }) {
                total = total.checked_sub(&amount).map_err(code)?;
            }
        }
        Ok(total)
    }

    /// The group's undiscounted cash: every payment but intra-group transfers.
    pub fn group_cash(&self) -> Result<ExactMoney, RefusalCode> {
        self.sum(|f| !matches!(f, Flow::IntraGroup { .. }))
    }

    /// The terminal state; every holding needs a continuation value per unit (641).
    pub fn terminal(&self, continuation: &BTreeMap<Item, ExactMoney>) -> Result<Terminal, RefusalCode> {
        let mut assets = self.zero();
        for ((_, item), held) in &self.stock {
            if *held == Rational::ZERO {
                continue;
            }
            let unit = continuation.get(item).ok_or(RefusalCode::TerminalInventoryIncomplete)?;
            assets = assets.checked_add(&unit.checked_scale(*held).map_err(code)?).map_err(code)?;
        }
        let group = self.pv(|f| !matches!(f, Flow::IntraGroup { .. }))?;
        let inverse = Rational::ONE.checked_div(self.horizon.factor()).map_err(code)?;
        let debt = self.sum(Flow::principal)?;
        Ok(Terminal {
            cash_forward: group.checked_scale(inverse).map_err(code)?,
            operating_assets: assets,
            debt_outstanding: debt,
        })
    }

    /// The ledger's value at the anchor under `boundary`.
    pub fn value(
        &self,
        boundary: EconomicBoundary,
        continuation: &BTreeMap<Item, ExactMoney>,
    ) -> Result<ExactMoney, RefusalCode> {
        let t = self.terminal(continuation)?;
        let d = self.horizon.factor();
        match boundary {
            EconomicBoundary::EnterpriseValue => {
                let flows = self.pv(Flow::enterprise)?;
                flows.checked_add(&t.operating_assets.checked_scale(d).map_err(code)?).map_err(code)
            }
            EconomicBoundary::EquityValue => {
                let owner = self.pv(Flow::owner)?;
                let equity =
                    t.cash_forward.checked_add(&t.operating_assets).and_then(|x| x.checked_sub(&t.debt_outstanding));
                let terminal = equity.and_then(|x| x.checked_scale(d)).map_err(code)?;
                terminal.checked_sub(&owner).map_err(code)
            }
        }
    }

    /// Both views and the debt's net present value, which is their difference.
    pub fn reconcile(&self, continuation: &BTreeMap<Item, ExactMoney>) -> Result<Reconciliation, RefusalCode> {
        let enterprise = self.value(EconomicBoundary::EnterpriseValue, continuation)?;
        let equity = self.value(EconomicBoundary::EquityValue, continuation)?;
        let t = self.terminal(continuation)?;
        let outstanding = t.debt_outstanding.checked_scale(self.horizon.factor()).map_err(code)?;
        let debt_npv = self.pv(Flow::debt)?.checked_sub(&outstanding).map_err(code)?;
        Ok(Reconciliation { enterprise, equity, debt_npv })
    }
}
