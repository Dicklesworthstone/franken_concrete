//! Exact, additive contingent-loss accounting (plan §27.9, BD-054).
//!
//! This is a supplied-input simulation kernel, not a source of economic observations. In a scored gym,
//! exposure state and contingent valuations belong behind the sealer; this module grants no access to it.
//! Each economic key has one lifetime. Later information remeasures that lifetime rather than recognizing
//! the same loss again. Actual payments have separate identities, dates and lattice-valued [`Money`].
//!
//! Discounted values stay exact rational **monetary quanta**, including values finer than the cash lattice.
//! Every dated operation supplies its discount factor relative to the book's anchor, where d(anchor)=1.
//! Recognized PV + remeasurement deltas + release deltas + settlement residuals equals actual cash PV +
//! open liability PV. A rejected transition changes nothing, including the discount and causal registries.
//!
//! The implemented component relation is additive. Allocation, supersession, alternatives, nested losses,
//! shared caps, signed recoveries and consequence-law admission need their own contracts;
//! they cannot be represented as silently additive transitions here.

use crate::blake3::{ContentHash, hash_domain};
use crate::money::{Currency, Money, PriceBasis, PriceYear};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime, Interval};
use crate::units::{Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

fn invalid(detail: impl Into<String>) -> UnitError {
    UnitError::new(RefusalCode::InfeasibleAction, detail)
}

fn duplicate(detail: impl Into<String>) -> UnitError {
    UnitError::new(RefusalCode::ExposureDoubleCounted, detail)
}

fn chronology(detail: impl Into<String>) -> UnitError {
    UnitError::new(RefusalCode::TimeOverflow, detail)
}

/// Immutable currency, price-year and delivery basis shared by exact valuations and lattice cash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonetaryBasis {
    currency: Currency,
    year: PriceYear,
    basis: PriceBasis,
}

impl MonetaryBasis {
    /// Preserve all three monetary axes; no conversion or price-year inference is performed.
    #[must_use]
    pub const fn new(currency: Currency, year: PriceYear, basis: PriceBasis) -> Self {
        Self { currency, year, basis }
    }

    /// Copy the axes of an actual cash amount.
    #[must_use]
    pub fn of(money: &Money) -> Self {
        Self::new(money.currency, money.year.clone(), money.basis)
    }

    /// Currency of both cash and valuation.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }

    /// The explicit price year (or the source's explicit lack of one).
    #[must_use]
    pub const fn year(&self) -> &PriceYear {
        &self.year
    }

    /// The point in the chain where the amount is measured.
    #[must_use]
    pub const fn price_basis(&self) -> PriceBasis {
        self.basis
    }

    /// A lattice amount on these axes.
    #[must_use]
    pub fn money(&self, quanta: i128) -> Money {
        Money::from_quanta(quanta, self.currency, self.year.clone(), self.basis)
    }

    fn agree(&self, other: &Self) -> Result<()> {
        // Reuse Money's three-axis refusal rather than weakening it for rational valuations.
        self.money(0).checked_add(&other.money(0)).map(|_| ())
    }
}

/// An exact rational number of monetary quanta, with immutable monetary axes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactMoney {
    quanta: Rational,
    basis: MonetaryBasis,
}

impl ExactMoney {
    /// A possibly fractional number of monetary quanta. This is not a cash payment.
    #[must_use]
    pub const fn from_quanta(quanta: Rational, basis: MonetaryBasis) -> Self {
        Self { quanta, basis }
    }

    /// Preserve a cash amount exactly when entering valuation arithmetic.
    #[must_use]
    pub fn from_money(money: &Money) -> Self {
        Self::from_quanta(Rational::integer(money.quanta()), MonetaryBasis::of(money))
    }

    /// Convert major monetary units to rational quanta without rounding to the cash lattice.
    pub fn from_major(value: Rational, basis: MonetaryBasis) -> Result<Self> {
        let quanta = value.checked_mul(Rational::integer(basis.currency.quanta_per_major()))?;
        Ok(Self::from_quanta(quanta, basis))
    }

    /// Exact monetary quanta, whose denominator need not be one.
    #[must_use]
    pub const fn quanta(&self) -> Rational {
        self.quanta
    }

    /// Axes retained by every arithmetic result.
    #[must_use]
    pub const fn basis(&self) -> &MonetaryBasis {
        &self.basis
    }

    /// Exact major currency units, suitable for a human-facing rational display.
    pub fn major(&self) -> Result<Rational> {
        self.quanta.checked_div(Rational::integer(self.basis.currency.quanta_per_major()))
    }

    /// Land on the cash lattice only if already exact (173 otherwise); never silently round.
    pub fn to_money(&self) -> Result<Money> {
        if !self.quanta.is_integer() {
            return Err(UnitError::new(
                RefusalCode::QuantizationUnreceipted,
                "a rational economic valuation is off the Money lattice; no quantization was authorized",
            ));
        }
        Ok(self.basis.money(self.quanta.num()))
    }

    /// Add exact amounts only when all monetary axes agree.
    pub fn checked_add(&self, other: &Self) -> Result<Self> {
        self.basis.agree(&other.basis)?;
        Ok(Self::from_quanta(self.quanta.checked_add(other.quanta)?, self.basis.clone()))
    }

    /// Subtract exact amounts only when all monetary axes agree.
    pub fn checked_sub(&self, other: &Self) -> Result<Self> {
        self.basis.agree(&other.basis)?;
        Ok(Self::from_quanta(self.quanta.checked_sub(other.quanta)?, self.basis.clone()))
    }

    /// Multiply a valuation by an exact dimensionless factor.
    pub fn checked_scale(&self, factor: Rational) -> Result<Self> {
        Ok(Self::from_quanta(self.quanta.checked_mul(factor)?, self.basis.clone()))
    }
}

/// A positive discount factor at an explicit instant, relative to the book's anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatedDiscount {
    at: ConcreteTime,
    factor: Rational,
}

impl DatedDiscount {
    /// Positive factors permit negative interest rates; no monotonicity is assumed.
    pub fn new(at: ConcreteTime, factor: Rational) -> Result<Self> {
        if factor <= Rational::ZERO {
            return Err(invalid("an economic discount factor must be strictly positive"));
        }
        Ok(Self { at, factor })
    }

    /// The instant to which this factor applies.
    #[must_use]
    pub const fn at(self) -> ConcreteTime {
        self.at
    }

    /// d(t), normalized to one at the anchor.
    #[must_use]
    pub const fn factor(self) -> Rational {
        self.factor
    }
}

/// The immutable content reference and actual date of a causal act or observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatedCause {
    id: ContentHash,
    at: ConcreteTime,
}

impl DatedCause {
    /// Causal provenance is supplied by the caller; this constructor does not admit its source.
    #[must_use]
    pub const fn new(id: ContentHash, at: ConcreteTime) -> Self {
        Self { id, at }
    }

    /// Content reference to the cause.
    #[must_use]
    pub const fn id(self) -> ContentHash {
        self.id
    }

    /// The cause's date, which cannot follow the transition it explains.
    #[must_use]
    pub const fn at(self) -> ConcreteTime {
        self.at
    }
}

/// A distinct additive economic consequence, not an act-specific charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LossComponent {
    /// Investigation work.
    Investigation,
    /// Repair, replacement or remediation.
    Remediation,
    /// Consequences of delay.
    Delay,
    /// Warranty obligation.
    Warranty,
    /// Contractual liquidated damages.
    LiquidatedDamages,
    /// Lost future business.
    Churn,
    /// A separately identified additive component.
    Other(ContentHash),
}

impl LossComponent {
    fn encode(self, bytes: &mut Vec<u8>) {
        match self {
            Self::Investigation => bytes.push(0),
            Self::Remediation => bytes.push(1),
            Self::Delay => bytes.push(2),
            Self::Warranty => bytes.push(3),
            Self::LiquidatedDamages => bytes.push(4),
            Self::Churn => bytes.push(5),
            Self::Other(id) => {
                bytes.push(6);
                bytes.extend_from_slice(id.as_bytes());
            }
        }
    }
}

/// Typed party/project scope prevents identical raw references from conflating their roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartyOrProject {
    /// A counterparty's economic scope.
    Party(ContentHash),
    /// A project's economic scope.
    Project(ContentHash),
}

/// The economic identity: subject, additive consequence, covered period and party/project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExposureKey {
    subject: ContentHash,
    component: LossComponent,
    period: Interval<ConcreteTime>,
    party: PartyOrProject,
}

impl ExposureKey {
    /// Build a nonempty half-open covered period. Recognition can precede its covered period.
    pub fn new(
        subject: ContentHash,
        component: LossComponent,
        start: ConcreteTime,
        end: ConcreteTime,
        party: PartyOrProject,
    ) -> Result<Self> {
        let period =
            Interval::new(start, end).map_err(|_| chronology("an exposure's covered period must have start < end"))?;
        Ok(Self { subject, component, period, party })
    }

    /// Subject whose economic consequence is being tracked.
    #[must_use]
    pub const fn subject(&self) -> ContentHash {
        self.subject
    }

    /// The additive consequence component.
    #[must_use]
    pub const fn component(&self) -> LossComponent {
        self.component
    }

    /// The half-open period belonging to this economic identity.
    #[must_use]
    pub const fn period(&self) -> &Interval<ConcreteTime> {
        &self.period
    }

    /// The party or project to which this exposure belongs.
    #[must_use]
    pub const fn party(&self) -> PartyOrProject {
        self.party
    }

    /// Canonical content identity. Act, valuation, recognition date and caller aliases are not identity.
    #[must_use]
    pub fn id(&self) -> ExposureId {
        let mut bytes = vec![1];
        bytes.extend_from_slice(self.subject.as_bytes());
        self.component.encode(&mut bytes);
        bytes.extend_from_slice(&self.period.start().to_le_bytes());
        bytes.extend_from_slice(&self.period.end().to_le_bytes());
        let (tag, id) = match self.party {
            PartyOrProject::Party(id) => (0, id),
            PartyOrProject::Project(id) => (1, id),
        };
        bytes.push(tag);
        bytes.extend_from_slice(id.as_bytes());
        ExposureId(hash_domain("fconc-econ-exposure-key-v1", &bytes))
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.subject == other.subject
            && self.component == other.component
            && self.party == other.party
            && self.period.start() < other.period.end()
            && other.period.start() < self.period.end()
    }
}

/// A content identity derived only from the immutable economic key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExposureId(ContentHash);

impl ExposureId {
    /// Read a persisted reference. The book still requires its matching immutable economic key
    /// to have been recognized before any transition can use this identity.
    #[must_use]
    pub const fn from_content_hash(hash: ContentHash) -> Self {
        Self(hash)
    }

    /// Stable content hash for persistence or display.
    #[must_use]
    pub const fn content_hash(self) -> ContentHash {
        self.0
    }
}

/// A separately identified actual payment; an exposure mark cannot create one implicitly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CashFlowId(ContentHash);

impl CashFlowId {
    /// Use the source payment's immutable content reference.
    #[must_use]
    pub const fn new(id: ContentHash) -> Self {
        Self(id)
    }

    /// Source payment reference.
    #[must_use]
    pub const fn content_hash(self) -> ContentHash {
        self.0
    }
}

/// Classification retained with actual cash; this slice does not compute enterprise/equity value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CashClass {
    /// Operating payments.
    Operating,
    /// Investing payments.
    Investing,
    /// Debt financing payments.
    DebtFinancing,
    /// Owner transfers.
    OwnerTransfer,
    /// Tax payments.
    Tax,
}

/// Actual nonnegative loss payment, with distinct date, entity and exposure ownership.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CashFlow {
    id: CashFlowId,
    class: CashClass,
    amount: Money,
    paid: DatedDiscount,
    entity: ContentHash,
    exposure: ExposureId,
}

impl CashFlow {
    /// Construct a payment. Lattice exactness and all three monetary axes belong to [`Money`].
    pub fn new(
        id: CashFlowId,
        class: CashClass,
        amount: Money,
        paid: DatedDiscount,
        entity: ContentHash,
        exposure: ExposureId,
    ) -> Result<Self> {
        if amount.quanta() < 0 {
            return Err(invalid("a loss settlement payment cannot be negative; recoveries need a separate contract"));
        }
        Ok(Self { id, class, amount, paid, entity, exposure })
    }

    /// The actual payment's immutable identity.
    #[must_use]
    pub const fn id(&self) -> CashFlowId {
        self.id
    }
    /// Payment class; no value boundary is inferred from it.
    #[must_use]
    pub const fn class(&self) -> CashClass {
        self.class
    }
    /// Actual cash, never a valuation mark.
    #[must_use]
    pub const fn amount(&self) -> &Money {
        &self.amount
    }
    /// Actual payment date and its explicit discount factor.
    #[must_use]
    pub const fn paid(&self) -> DatedDiscount {
        self.paid
    }
    /// Entity making the payment.
    #[must_use]
    pub const fn entity(&self) -> ContentHash {
        self.entity
    }
    /// Exactly one exposure owns this payment.
    #[must_use]
    pub const fn exposure(&self) -> ExposureId {
        self.exposure
    }
}

/// Monotone lifetime state. Closed economic identities cannot be recognized again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExposureState {
    /// A nonnegative contingent liability remains measurable.
    Open,
    /// Final actual cash has extinguished the liability.
    Settled,
    /// Liability reversed without creating cash.
    Released,
}

/// The complete implemented transition set; unsupported relations have no placeholder transition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExposureTransition {
    /// Open a new, structurally disjoint economic identity.
    Recognize {
        /// Immutable economic key.
        key: ExposureKey,
        /// Conditional loss valued at the event's date, not at the anchor.
        value: ExactMoney,
    },
    /// Replace the existing conditional valuation of one open exposure.
    Remeasure {
        /// Existing economic identity.
        exposure: ExposureId,
        /// Replacement conditional loss at the event's date.
        value: ExactMoney,
    },
    /// Fully extinguish the liability with separately identified actual payments.
    Settle {
        /// Existing economic identity.
        exposure: ExposureId,
        /// Actual payments since the previous valuation, each dated no later than settlement.
        cash: Vec<CashFlow>,
    },
    /// Record actual payments and explicitly revalue the unpaid loss without closing its identity.
    PartiallySettle {
        /// Existing economic identity, which remains open even when its current valuation is zero.
        exposure: ExposureId,
        /// Actual payments since the previous valuation, each dated no later than this event.
        cash: Vec<CashFlow>,
        /// Conditional value of the remaining unpaid loss at this event's date, excluding these payments.
        remaining_value: ExactMoney,
    },
    /// Fully reverse a liability with no cash flow.
    Release {
        /// Existing economic identity.
        exposure: ExposureId,
    },
}

/// A dated transition with retained causal provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EconomicEvent {
    dated: DatedDiscount,
    cause: DatedCause,
    transition: ExposureTransition,
}

impl EconomicEvent {
    /// Validation against the book occurs atomically in [`ExposureBook::apply`].
    #[must_use]
    pub const fn new(dated: DatedDiscount, cause: DatedCause, transition: ExposureTransition) -> Self {
        Self { dated, cause, transition }
    }

    /// Event instant and anchor-normalized discount factor, retained by canonical persistence.
    #[must_use]
    pub const fn dated(&self) -> DatedDiscount {
        self.dated
    }

    /// Supplied causal reference and its actual date.
    #[must_use]
    pub const fn cause(&self) -> DatedCause {
        self.cause
    }

    /// Immutable transition operands; validation still occurs in [`ExposureBook::apply`].
    #[must_use]
    pub const fn transition(&self) -> &ExposureTransition {
        &self.transition
    }
}

/// The accounting role of a posting; none is itself an actual payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostingKind {
    /// Initial anchor PV of the contingent loss.
    Recognize,
    /// Change in anchor PV after remeasurement.
    Remeasure,
    /// Actual cash PV less the reversed prior liability PV.
    Settle,
    /// Actual cash PV plus the remaining liability PV less the previous liability PV.
    PartiallySettle,
    /// Reversal of the prior liability without cash.
    Release,
}

/// An immutable exact posting with the before/after liability and any separately linked cash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posting {
    kind: PostingKind,
    dated: DatedDiscount,
    cause: DatedCause,
    liability_before_pv: ExactMoney,
    liability_after_pv: ExactMoney,
    delta_pv: ExactMoney,
    cash_pv: ExactMoney,
    cash: Vec<CashFlowId>,
}

impl Posting {
    /// Which transition created the posting.
    #[must_use]
    pub const fn kind(&self) -> PostingKind {
        self.kind
    }
    /// Event date and factor relative to the book anchor.
    #[must_use]
    pub const fn dated(&self) -> DatedDiscount {
        self.dated
    }
    /// The dated causal act retained for this transition.
    #[must_use]
    pub const fn cause(&self) -> DatedCause {
        self.cause
    }
    /// Previously measured liability in anchor PV.
    #[must_use]
    pub const fn liability_before_pv(&self) -> &ExactMoney {
        &self.liability_before_pv
    }
    /// Remaining liability in anchor PV.
    #[must_use]
    pub const fn liability_after_pv(&self) -> &ExactMoney {
        &self.liability_after_pv
    }
    /// Recognized PV, remeasurement/release delta, or settlement residual according to kind.
    #[must_use]
    pub const fn delta_pv(&self) -> &ExactMoney {
        &self.delta_pv
    }
    /// Anchor PV of actual payments attached to this transition (zero for a mark).
    #[must_use]
    pub const fn cash_pv(&self) -> &ExactMoney {
        &self.cash_pv
    }
    /// Actual payment identities, distinct from this posting.
    #[must_use]
    pub fn cash_ids(&self) -> &[CashFlowId] {
        &self.cash
    }
}

/// An exposure's private immutable identity, monotone state and complete posting history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exposure {
    id: ExposureId,
    key: ExposureKey,
    state: ExposureState,
    value: ExactMoney,
    valued_at: DatedDiscount,
    liability_pv: ExactMoney,
    history: Vec<Posting>,
}

impl Exposure {
    /// Content identity of the economic key.
    #[must_use]
    pub const fn id(&self) -> ExposureId {
        self.id
    }
    /// Identity cannot be altered by a remeasurement.
    #[must_use]
    pub const fn key(&self) -> &ExposureKey {
        &self.key
    }
    /// Current lifetime state.
    #[must_use]
    pub const fn state(&self) -> ExposureState {
        self.state
    }
    /// Latest conditional valuation in that valuation date's units; zero after closure.
    #[must_use]
    pub const fn value(&self) -> &ExactMoney {
        &self.value
    }
    /// Date and discount factor of the latest valuation or closure.
    #[must_use]
    pub const fn valued_at(&self) -> DatedDiscount {
        self.valued_at
    }
    /// Latest liability in anchor PV; zero after closure.
    #[must_use]
    pub const fn liability_pv(&self) -> &ExactMoney {
        &self.liability_pv
    }
    /// Complete ordered transition history, preserving every dated causal reference.
    #[must_use]
    pub fn history(&self) -> &[Posting] {
        &self.history
    }
}

/// Separately accumulated accounting terms; actual cash and open liabilities are never conflated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EconomicTotals {
    recognized_pv: ExactMoney,
    remeasurement_pv: ExactMoney,
    release_pv: ExactMoney,
    settlement_residual_pv: ExactMoney,
    cash_pv: ExactMoney,
    open_liability_pv: ExactMoney,
    cash: Money,
}

impl EconomicTotals {
    fn zero(basis: &MonetaryBasis) -> Self {
        let zero = ExactMoney::from_quanta(Rational::ZERO, basis.clone());
        Self {
            recognized_pv: zero.clone(),
            remeasurement_pv: zero.clone(),
            release_pv: zero.clone(),
            settlement_residual_pv: zero.clone(),
            cash_pv: zero.clone(),
            open_liability_pv: zero,
            cash: basis.money(0),
        }
    }

    fn with_posting(&self, posting: &Posting, cash: &Money) -> Result<Self> {
        let mut next = self.clone();
        let term = match posting.kind {
            PostingKind::Recognize => &mut next.recognized_pv,
            PostingKind::Remeasure => &mut next.remeasurement_pv,
            PostingKind::Settle | PostingKind::PartiallySettle => &mut next.settlement_residual_pv,
            PostingKind::Release => &mut next.release_pv,
        };
        *term = term.checked_add(&posting.delta_pv)?;
        next.cash_pv = next.cash_pv.checked_add(&posting.cash_pv)?;
        next.cash = next.cash.checked_add(cash)?;
        next.open_liability_pv = next
            .open_liability_pv
            .checked_sub(&posting.liability_before_pv)?
            .checked_add(&posting.liability_after_pv)?;
        if next.reconciliation_residual()?.quanta() != Rational::ZERO {
            return Err(invalid("economic postings do not reconcile to cash plus remaining liability"));
        }
        Ok(next)
    }

    /// All initially recognized contingent losses at their anchor PV.
    #[must_use]
    pub const fn recognized_pv(&self) -> &ExactMoney {
        &self.recognized_pv
    }
    /// Sum of exact changes in anchor PV from remeasurements.
    #[must_use]
    pub const fn remeasurement_pv(&self) -> &ExactMoney {
        &self.remeasurement_pv
    }
    /// Liability reversals on release, with no actual cash.
    #[must_use]
    pub const fn release_pv(&self) -> &ExactMoney {
        &self.release_pv
    }
    /// Actual payment PV plus the remaining liability PV less the previous liability at each settlement.
    #[must_use]
    pub const fn settlement_residual_pv(&self) -> &ExactMoney {
        &self.settlement_residual_pv
    }
    /// Actual cash discounted at each actual payment date.
    #[must_use]
    pub const fn cash_pv(&self) -> &ExactMoney {
        &self.cash_pv
    }
    /// Latest measured anchor PV of still-open liabilities.
    #[must_use]
    pub const fn open_liability_pv(&self) -> &ExactMoney {
        &self.open_liability_pv
    }
    /// Undiscounted actual money paid; recognition and remeasurement never increase this.
    #[must_use]
    pub const fn cash(&self) -> &Money {
        &self.cash
    }

    /// Sum the four exact posting terms before reconciling with outcomes.
    pub fn accounted_pv(&self) -> Result<ExactMoney> {
        self.recognized_pv
            .checked_add(&self.remeasurement_pv)?
            .checked_add(&self.release_pv)?
            .checked_add(&self.settlement_residual_pv)
    }

    /// Must remain exactly zero: postings minus actual cash PV minus open liability PV.
    pub fn reconciliation_residual(&self) -> Result<ExactMoney> {
        self.accounted_pv()?.checked_sub(&self.cash_pv)?.checked_sub(&self.open_liability_pv)
    }
}

/// An exact additive exposure book. Every mutation is checked completely before it is committed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExposureBook {
    anchor: ConcreteTime,
    last_at: ConcreteTime,
    basis: MonetaryBasis,
    discounts: BTreeMap<ConcreteTime, Rational>,
    causes: BTreeMap<ContentHash, ConcreteTime>,
    exposures: BTreeMap<ExposureId, Exposure>,
    cash: BTreeMap<CashFlowId, CashFlow>,
    totals: EconomicTotals,
}

impl ExposureBook {
    /// Begin a book at an explicit anchor, with d(anchor)=1 and no inferred observations.
    #[must_use]
    pub fn new(anchor: ConcreteTime, basis: MonetaryBasis) -> Self {
        let totals = EconomicTotals::zero(&basis);
        Self {
            anchor,
            last_at: anchor,
            basis,
            discounts: BTreeMap::from([(anchor, Rational::ONE)]),
            causes: BTreeMap::new(),
            exposures: BTreeMap::new(),
            cash: BTreeMap::new(),
            totals,
        }
    }

    /// Anchor relative to which every PV is measured.
    #[must_use]
    pub const fn anchor(&self) -> ConcreteTime {
        self.anchor
    }
    /// Monetary axes required of every valuation and payment.
    #[must_use]
    pub const fn basis(&self) -> &MonetaryBasis {
        &self.basis
    }
    /// Time of the latest accepted transition, initially the anchor.
    #[must_use]
    pub const fn last_at(&self) -> ConcreteTime {
        self.last_at
    }
    /// Look up an exposure without exposing mutable identity or state.
    #[must_use]
    pub fn exposure(&self, id: ExposureId) -> Option<&Exposure> {
        self.exposures.get(&id)
    }
    /// Canonical content-identity order, independent of aliases or map iteration randomness.
    pub fn exposures(&self) -> impl Iterator<Item = &Exposure> {
        self.exposures.values()
    }
    /// Actual cash payments in canonical identity order.
    pub fn cash_flows(&self) -> impl Iterator<Item = &CashFlow> {
        self.cash.values()
    }
    /// Independently accumulated exact accounting terms.
    #[must_use]
    pub const fn totals(&self) -> &EconomicTotals {
        &self.totals
    }

    fn check_discount(&self, dated: DatedDiscount, proposed: &mut BTreeMap<ConcreteTime, Rational>) -> Result<()> {
        if dated.at < self.anchor {
            return Err(chronology("economic dates cannot precede the book's anchor"));
        }
        if let Some(existing) = self.discounts.get(&dated.at).or_else(|| proposed.get(&dated.at))
            && *existing != dated.factor
        {
            return Err(UnitError::new(
                RefusalCode::BasisMismatch,
                "a dated discount factor conflicts with the book's anchor-normalized discount basis",
            ));
        }
        proposed.insert(dated.at, dated.factor);
        Ok(())
    }

    fn check_value(&self, value: &ExactMoney) -> Result<()> {
        self.basis.agree(value.basis())?;
        if value.quanta < Rational::ZERO {
            return Err(invalid("a contingent loss valuation cannot be negative"));
        }
        Ok(())
    }

    fn open_exposure(&self, id: ExposureId, settling: bool) -> Result<Exposure> {
        let exposure =
            self.exposures.get(&id).ok_or_else(|| invalid("an economic transition references an unknown exposure"))?;
        if exposure.state != ExposureState::Open {
            return Err(if settling {
                duplicate("a closed exposure cannot be settled again")
            } else {
                invalid("a remeasurement or release requires an open exposure")
            });
        }
        Ok(exposure.clone())
    }

    fn settlement_cash(
        &self,
        exposure: &Exposure,
        cash: &[CashFlow],
        at: ConcreteTime,
        discounts: &mut BTreeMap<ConcreteTime, Rational>,
    ) -> Result<(Money, ExactMoney)> {
        if cash.is_empty() {
            return Err(invalid("settlement requires actual payment records; use Remeasure or Release without cash"));
        }
        let mut paid = self.basis.money(0);
        let mut cash_pv = ExactMoney::from_quanta(Rational::ZERO, self.basis.clone());
        let mut seen = BTreeSet::new();
        for payment in cash {
            if payment.exposure != exposure.id {
                return Err(duplicate("a payment cannot settle an exposure other than its immutable owner"));
            }
            if self.cash.contains_key(&payment.id) || !seen.insert(payment.id) {
                return Err(duplicate("an actual cash identity cannot be used twice within or across settlements"));
            }
            if payment.paid.at < exposure.valued_at.at || payment.paid.at > at {
                return Err(chronology(
                    "actual settlement payments must follow the previous valuation and cannot follow settlement",
                ));
            }
            self.basis.agree(&MonetaryBasis::of(&payment.amount))?;
            self.check_discount(payment.paid, discounts)?;
            paid = paid.checked_add(&payment.amount)?;
            cash_pv =
                cash_pv.checked_add(&ExactMoney::from_money(&payment.amount).checked_scale(payment.paid.factor)?)?;
        }
        Ok((paid, cash_pv))
    }

    /// Apply one complete event or leave the entire book unchanged on any refusal or overflow.
    ///
    /// Distinct additive components, parties/projects, or nonoverlapping covered periods are structural
    /// disjointness witnesses. Overlapping periods for the same subject/component/party refuse 633, even
    /// when a caller changes an alias or a period boundary. Closed identities remain reserved forever.
    pub fn apply(&mut self, event: EconomicEvent) -> Result<ExposureId> {
        if event.dated.at < self.last_at {
            return Err(chronology("economic transitions must be replayed in nondecreasing date order"));
        }
        if event.cause.at > event.dated.at {
            return Err(invalid("an economic transition cannot be caused by a future act or observation"));
        }
        if let Some(at) = self.causes.get(&event.cause.id)
            && *at != event.cause.at
        {
            return Err(invalid("the same causal identity cannot acquire a different actual date"));
        }
        let mut discounts = BTreeMap::new();
        self.check_discount(event.dated, &mut discounts)?;
        let zero = ExactMoney::from_quanta(Rational::ZERO, self.basis.clone());
        let mut paid = self.basis.money(0);
        let mut cash_pv = zero.clone();
        let mut new_cash = Vec::new();

        let (mut exposure, kind, before, delta) = match event.transition {
            ExposureTransition::Recognize { key, value } => {
                let id = key.id();
                if self.exposures.contains_key(&id) || self.exposures.values().any(|old| key.overlaps(&old.key)) {
                    return Err(duplicate(
                        "this economic key is already recognized or overlaps an existing lifetime; remeasure the existing exposure",
                    ));
                }
                self.check_value(&value)?;
                let pv = value.checked_scale(event.dated.factor)?;
                let exposure = Exposure {
                    id,
                    key,
                    state: ExposureState::Open,
                    value,
                    valued_at: event.dated,
                    liability_pv: pv.clone(),
                    history: Vec::new(),
                };
                (exposure, PostingKind::Recognize, zero.clone(), pv)
            }
            ExposureTransition::Remeasure { exposure: id, value } => {
                let mut exposure = self.open_exposure(id, false)?;
                self.check_value(&value)?;
                let before = exposure.liability_pv.clone();
                let after = value.checked_scale(event.dated.factor)?;
                let delta = after.checked_sub(&before)?;
                exposure.value = value;
                exposure.liability_pv = after;
                (exposure, PostingKind::Remeasure, before, delta)
            }
            ExposureTransition::Release { exposure: id } => {
                let mut exposure = self.open_exposure(id, false)?;
                let before = exposure.liability_pv.clone();
                let delta = zero.checked_sub(&before)?;
                exposure.value = zero.clone();
                exposure.liability_pv = zero.clone();
                exposure.state = ExposureState::Released;
                (exposure, PostingKind::Release, before, delta)
            }
            ExposureTransition::Settle { exposure: id, cash } => {
                let mut exposure = self.open_exposure(id, true)?;
                (paid, cash_pv) = self.settlement_cash(&exposure, &cash, event.dated.at, &mut discounts)?;
                let before = exposure.liability_pv.clone();
                let delta = cash_pv.checked_sub(&before)?;
                exposure.value = zero.clone();
                exposure.liability_pv = zero;
                exposure.state = ExposureState::Settled;
                new_cash = cash;
                (exposure, PostingKind::Settle, before, delta)
            }
            ExposureTransition::PartiallySettle { exposure: id, cash, remaining_value } => {
                let mut exposure = self.open_exposure(id, true)?;
                self.check_value(&remaining_value)?;
                (paid, cash_pv) = self.settlement_cash(&exposure, &cash, event.dated.at, &mut discounts)?;
                let before = exposure.liability_pv.clone();
                let after = remaining_value.checked_scale(event.dated.factor)?;
                // Subtract the prior liability before adding cash to avoid an unnecessary positive overflow.
                let delta = after.checked_sub(&before)?.checked_add(&cash_pv)?;
                exposure.value = remaining_value;
                exposure.liability_pv = after;
                new_cash = cash;
                (exposure, PostingKind::PartiallySettle, before, delta)
            }
        };

        exposure.valued_at = event.dated;
        let posting = Posting {
            kind,
            dated: event.dated,
            cause: event.cause,
            liability_before_pv: before,
            liability_after_pv: exposure.liability_pv.clone(),
            delta_pv: delta,
            cash_pv,
            cash: new_cash.iter().map(CashFlow::id).collect(),
        };
        let totals = self.totals.with_posting(&posting, &paid)?;
        exposure.history.push(posting);
        let id = exposure.id;

        // All potentially failing validation and arithmetic happened above. No partial state is published.
        for payment in new_cash {
            self.cash.insert(payment.id, payment);
        }
        self.discounts.extend(discounts);
        self.causes.insert(event.cause.id, event.cause.at);
        self.exposures.insert(id, exposure);
        self.totals = totals;
        self.last_at = event.dated.at;
        Ok(id)
    }
}
