//! Exact supplied-input returned-concrete custody, genealogy and disposition replay.
//!
//! Terminal lots are recorded transfers to a named batch, processor, reclaimer or disposal path.
//! They are not simulated processing yields, younger complete batches, revenue or release authority.

use crate::conduct::{
    AnchorEvent, CheckStage, DischargeCheck, DischargeTerm, LoadClock, LoadReading, check_sim_discharge,
};
use crate::econ::{ExactMoney, MonetaryBasis};
use crate::money::Money;
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime as Time, Interval, Span};
use crate::units::{Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum supplied opening return balances.
pub const MAX_OPENING_LOTS: usize = 256;
/// Maximum full source-provenance records across the opening boundary and later accepted receipts.
pub const MAX_SOURCE_LOTS: usize = 256;
/// Maximum concrete and separate wash-water child identities in a replay.
pub const MAX_LOTS: usize = 4096;
/// Maximum first-seen event receipts, including refused attempts.
pub const MAX_EVENTS: usize = 4096;
/// Maximum children in one conserving split.
pub const MAX_SPLIT_CHILDREN: usize = 64;

/// Wet returned-concrete mass and the physical water contained within it, both in micrograms.
/// Physical water is not SSD-corrected dosage water and is not additional to wet mass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Amount {
    /// Total wet mass, including the contained water.
    pub mass_ug: i128,
    /// Physical water already included in total wet mass.
    pub physical_water_ug: i128,
}

/// A recorded addition already included in an opening lot's mass and physical-water balance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Addition {
    /// Stable original addition record.
    pub id: String,
    /// Original observation time; never reset when the return is split or reassigned.
    pub at: Time,
    /// Included wet mass and physical water.
    pub amount: Amount,
    /// Supplied original observation reference, not authority to add more material.
    pub evidence: String,
}

/// Reason supplied by the original return record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReturnReason {
    /// Original order completed with retained material.
    Leftover,
    /// Site rejected the load.
    SiteRejected,
    /// Original customer term was exceeded; this does not replace the explicit material freshness bound.
    PastTerm,
    /// Original order was cancelled.
    OrderCancelled,
    /// Reason is explicitly unknown.
    Uncoded,
}

/// Supplied source-lot evidence allowing consideration for fresh dispositions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceAuthority {
    /// Stable source authority record.
    pub id: String,
    /// Exact original source load.
    pub source_load: String,
    /// Half-open validity of this supplied assertion.
    pub valid: Interval<Time>,
    /// Nonempty supplied source/document reference.
    pub evidence: String,
}

/// One supplied opening residual; a source load may appear only once in a book.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningLot {
    /// Unique opening lot identity.
    pub id: String,
    /// Original load identity, unique across all opening residuals.
    pub source_load: String,
    /// Original ticket reference retained as provenance, not a permanent destination contract.
    pub source_ticket: String,
    /// Original job to which all incurred return charges remain attributable.
    pub job: String,
    /// Truck carrying this retained inventory until a recorded terminal transfer.
    pub truck: String,
    /// Declared original wet load mass; the opening retained mass cannot exceed it.
    pub source_mass_ug: i128,
    /// Independently declared opening retained quantities.
    pub amount: Amount,
    /// Positive supplied unit weight, kg/m³; volume remains derived from wet mass.
    pub density_kg_m3: Rational,
    /// Supplied density observation reference.
    pub density_evidence: String,
    /// Original first cement-water contact inherited by every concrete child.
    pub first_contact: Time,
    /// Last supplied cumulative material-turn observation at opening.
    pub reading: LoadReading,
    /// Inclusive material freshness deadline; fresh destinations cannot extend it.
    pub fresh_until: Time,
    /// Optional inclusive lifetime material-turn ceiling, independent of a destination term.
    pub max_revolutions: Option<u32>,
    /// Supplied source of the material freshness declaration.
    pub freshness_evidence: String,
    /// Original return reason.
    pub reason: ReturnReason,
    /// Supplied opening residual/custody evidence.
    pub source_evidence: String,
    /// SCM source lot references retained unchanged through descendants.
    pub scm_lots: Vec<String>,
    /// Original additions already included in this opening balance.
    pub additions: Vec<Addition>,
    /// Missing authority quarantines fresh uses; cleanup transfers remain available.
    pub reuse_authority: Option<SourceAuthority>,
    /// Existing carrying cost, kept separate from newly incurred disposal/processing charges.
    pub carrying_cost: ExactMoney,
}

/// Purpose to which a supplied destination document or permit is expressly scoped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Independently accepting destination order.
    Reassign,
    /// Returned contribution to a named new batch.
    FreshReuse,
    /// Material handoff to a stabilization process.
    Stabilize,
    /// Material handoff to a secondary-product process.
    SecondaryProduct,
    /// Material handoff to a reclaimer, without a modeled aggregate yield.
    Reclaim,
    /// Permitted concrete disposal path.
    Disposal,
    /// Separate permitted wash-water path.
    WashWater,
}

/// Immutable supplied scoped document with a global quantity budget across descendants and retries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Authority {
    /// Stable identity; conflicting repeated definitions refuse 231.
    pub id: String,
    /// Original source load to which the document applies.
    pub source_load: String,
    /// Exact permitted use.
    pub purpose: Purpose,
    /// Exact accepting order, batch, processor or path.
    pub destination: String,
    /// Half-open validity interval.
    pub valid: Interval<Time>,
    /// Inclusive aggregate wet-mass allowance in micrograms.
    pub max_mass_ug: i128,
    /// Supplied purchase document, acceptance, permission or permit reference.
    pub evidence: String,
}

/// Exact requested partition of one entire parent lot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitChild {
    /// New child identity.
    pub id: String,
    /// Positive wet mass and its contained physical water.
    pub amount: Amount,
}

/// Destination discharge forecast checked by the existing conduct kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Forecast {
    /// Remaining duration after decision latency.
    pub to_discharge: Span,
    /// Explicit supplied Sim decision latency.
    pub latency: Span,
    /// Predicted turns after decision latency.
    pub to_discharge_revs: Option<u32>,
    /// Predicted turns during decision latency.
    pub latency_revs: Option<u32>,
}

/// One newly incurred cost, charged to the original job rather than changing carrying cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Charge {
    /// Must equal the original source job.
    pub job: String,
    /// Nonnegative lattice-valued amount on the book's monetary basis.
    pub amount: Money,
    /// Supplied charge observation/contract reference.
    pub evidence: String,
}

/// Explicit external wash-water inflow and matching separate permitted outflow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WashWater {
    /// New terminal water-stream child identity, disjoint from concrete lot identities.
    pub child: String,
    /// Positive external physical water mass in micrograms, never removed silently from concrete.
    pub physical_water_ug: i128,
    /// Supplied measured external inflow reference.
    pub inflow_evidence: String,
    /// Named terminal wash-water path.
    pub destination: String,
    /// Supplied separately scoped wash-water permit.
    pub authority: Option<Authority>,
}

/// Permitted material-state transitions. Every consuming operation names new child identities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation {
    /// Advance observation time without creating children, value or costs.
    Advance,
    /// Record one newly observed complete residual from a previously unreceived source load.
    ///
    /// This is an external material inflow, not a new opening balance or a fresh batch. The source's
    /// original contact, cumulative turns, material bounds, job and provenance remain unchanged.
    Receive {
        /// Full measured residual and source declaration, validated at this event's observation time.
        lot: Box<OpeningLot>,
    },
    /// Record actual cumulative turns without changing quantity, custody or carrying cost.
    Observe {
        /// Active lot identifying the source-relative shared truck reading.
        lot: String,
        /// Actual cumulative turns since the original material contact.
        revolutions: u32,
    },
    /// Consume the entire parent into exact mass/water-conserving children with inherited status.
    Split {
        /// Entire parent being partitioned.
        lot: String,
        /// Complete positive partition, with no implicit remainder.
        children: Vec<SplitChild>,
    },
    /// Explicitly consume into a quarantined child while retaining truck occupancy.
    Quarantine {
        /// Entire active parent.
        lot: String,
        /// New quarantined child identity.
        child: String,
        /// Supplied reason for withholding fresh uses.
        reason: String,
    },
    /// Independently accepted reassignment; the child remains on the original truck.
    Reassign {
        /// Entire active returned-material parent.
        lot: String,
        /// New assigned child identity.
        child: String,
        /// Independently accepting order identity.
        order: String,
        /// Supplied order acceptance, including its global mass allowance.
        authority: Option<Authority>,
        /// Explicit destination term; there is no default.
        term: Option<DischargeTerm>,
        /// Already observed named anchor; future anchor forecasts are refused.
        stated: Option<(AnchorEvent, LoadReading)>,
        /// Actual current cumulative source-relative reading, when supplied.
        revolutions: Option<u32>,
        /// Complete destination assessment horizon.
        forecast: Forecast,
    },
    /// Actual recorded delivery under the previously accepted immutable destination term.
    Deliver {
        /// Assigned parent whose immutable accepted contract governs delivery.
        lot: String,
        /// New terminal delivered-material identity.
        child: String,
        /// Actual cumulative reading at delivery, when supplied.
        revolutions: Option<u32>,
    },
    /// Entire material transfer to a named batch/processor/reclaimer/disposal path.
    Transfer {
        /// Entire active concrete parent.
        lot: String,
        /// New terminal contribution/handoff identity.
        child: String,
        /// FreshReuse, Stabilize, SecondaryProduct, Reclaim or Disposal only.
        purpose: Purpose,
        /// Named batch, processor, reclaimer or disposal path.
        destination: String,
        /// Supplied destination permission or permit.
        authority: Option<Authority>,
        /// Actual current cumulative source-relative reading, when supplied.
        revolutions: Option<u32>,
        /// Explicit original-job incurred charge; mandatory for Disposal, including declared zero.
        charge: Option<Charge>,
        /// Separate measured external water flow for disposal/reclaim cleanup only.
        wash_water: Option<Box<WashWater>>,
    },
}

/// Identified event in a monotone supplied Sim observation stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// Stable global idempotency identity.
    pub id: String,
    /// Supplied observation/action time.
    pub at: Time,
    /// Requested transition or observation.
    pub operation: Operation,
}

/// Material status distinct from an automatically derived age or eligibility flag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LotStatus {
    /// Returned material available for evidenced fresh use or cleanup.
    Returned,
    /// Fresh use is withheld; cleanup is still possible.
    Quarantined,
    /// Independently accepted reassignment, still occupying the original truck.
    Reassigned {
        /// Independently accepting order.
        order: String,
    },
    /// Recorded discharge to the independently accepting order.
    Delivered {
        /// Order under whose immutable stored term the material was discharged.
        order: String,
    },
    /// Recorded external material contribution/handoff, not a processed yield or revenue.
    Transferred {
        /// Recorded transfer purpose, without an inferred processing yield.
        purpose: Purpose,
        /// Named batch, processor, reclaimer or disposal path.
        destination: String,
    },
    /// Entire parent consumed once by this event; retained only as immutable genealogy.
    Consumed {
        /// Unique event that consumed the complete parent.
        event: String,
    },
}

/// Accepted destination contract; only the book creates it and descendants inherit it unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    /// Independently accepting order.
    pub order: String,
    /// Already consumed scoped acceptance quantity, not charged again on delivery.
    pub authority: Authority,
    /// Immutable destination term used at actual discharge.
    pub term: DischargeTerm,
    /// Already observed source-stated anchor; a future forecast is not admitted here.
    pub stated: Option<(AnchorEvent, LoadReading)>,
}

/// A concrete lot snapshot. Mutation is available only through the private book.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lot {
    /// Stable child identity.
    pub id: String,
    /// Opening or received root holding immutable source/job/custody/provenance declarations.
    pub root: String,
    /// Direct parent; none for an opening or independently received source root.
    pub parent: Option<String>,
    /// Creation event; none only for an opening lot.
    pub created_by: Option<String>,
    /// Creation/return timestamp.
    pub created_at: Time,
    /// Conserved wet mass and contained physical water.
    pub amount: Amount,
    /// Immutable ancestral first contact.
    pub first_contact: Time,
    /// Immutable inclusive fresh-use deadline.
    pub fresh_until: Time,
    /// Latest valid observed cumulative turns, including valid observations in refused attempts.
    pub reading: LoadReading,
    /// Exact inherited carrying cost.
    pub carrying_cost: ExactMoney,
    /// Current recorded material status.
    pub status: LotStatus,
    /// Accepted destination contract inherited by reassigned split children.
    pub assignment: Option<Assignment>,
}

/// One incurred charge recorded exactly once by a successful physical transfer event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobCharge {
    /// Causing event identity.
    pub event: String,
    /// Original source load.
    pub source_load: String,
    /// Original source job and supplied nonnegative charge.
    pub charge: Charge,
}

/// Separate measured process-water stream, fully balanced from external inflow to permitted outflow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaterReceipt {
    /// Unique terminal stream child identity.
    pub child: String,
    /// Causing event.
    pub event: String,
    /// Original concrete source load being cleaned up.
    pub source_load: String,
    /// Original job attribution.
    pub job: String,
    /// Supplied flow time.
    pub at: Time,
    /// Exactly equal external inflow and terminal outflow mass.
    pub physical_water_ug: i128,
    /// Supplied inflow measurement.
    pub inflow_evidence: String,
    /// Permitted destination path.
    pub destination: String,
    /// Scoped permit identity.
    pub authority: String,
}

/// Exact external returned-material inflow recorded by one successful receive event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntakeReceipt {
    /// New root lot retaining the complete supplied source provenance.
    pub lot: String,
    /// Original source load, accepted at most once across opening and later receipts.
    pub source_load: String,
    /// Truck whose prior active returned material must already have cleared.
    pub truck: String,
    /// Original source job; later disposition charges retain this attribution.
    pub job: String,
    /// Measured external wet mass and contained physical water.
    pub amount: Amount,
    /// Supplied incoming carrying cost, separate from incurred costs, cash and salvage revenue.
    pub carrying_cost: ExactMoney,
}

/// Material/cost effects of one successful event, not a claim of operational execution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    /// Causing event.
    pub event: String,
    /// Supplied action time.
    pub at: Time,
    /// Entire consumed concrete parents.
    pub consumed: Vec<String>,
    /// Minted concrete and optional separate water-stream children.
    pub created: Vec<String>,
    /// External intake, present only for a successful receive; no earlier opening total is rewritten.
    pub received: Option<IntakeReceipt>,
    /// Destination-term check for an accepted reassignment.
    pub discharge: Option<DischargeCheck>,
    /// Independently incurred job charge, if any.
    pub charge: Option<JobCharge>,
    /// Separate wash-water flow, if any.
    pub wash_water: Option<WaterReceipt>,
}

/// One original outcome or an exact idempotent replay of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Application {
    /// True only when the exact already-recorded event was retried.
    pub replayed: bool,
    /// Current monotone observation clock after this application.
    pub observed_at: Time,
    /// A valid supplied observation, propagated to active co-custodied source siblings even on refusal.
    pub observation: Option<(String, LoadReading)>,
    /// Successful atomic material/cost receipt or the original domain refusal.
    pub outcome: Result<Receipt>,
}

/// Registered supplied authority and its consumed global quantity allowance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorityUsage {
    /// Immutable first definition.
    pub authority: Authority,
    /// Sum across successful transfers/reassignments, never incremented by retries or refusals.
    pub used_mass_ug: i128,
}

/// Independently conserved concrete, contained water and carrying cost, plus separate incurred flows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Balance {
    /// Supplied opening concrete inventory.
    pub opening: Amount,
    /// Independently recorded returned-material inflows after the opening boundary.
    pub received: Amount,
    /// Live concrete inventory still occupying trucks.
    pub active: Amount,
    /// Recorded external concrete transfers.
    pub terminal: Amount,
    /// Original carrying cost.
    pub opening_cost: ExactMoney,
    /// Supplied carrying cost of subsequent accepted external returned-material inflows.
    pub received_cost: ExactMoney,
    /// Cost attached to active material.
    pub active_cost: ExactMoney,
    /// Cost attached to terminal material contributions.
    pub terminal_cost: ExactMoney,
    /// True when the exact shares of many loads do not add up within `i128`. Then each load's active cost is rounded to
    /// a whole quantum before it joins `active_cost`, and `terminal_cost` is what remains of the unrounded total.
    pub cost_totals_rounded: bool,
    /// Separately measured external wash-water inflows.
    pub wash_water_in_ug: i128,
    /// Separately permitted wash-water outflows; exactly equal to inflows.
    pub wash_water_out_ug: i128,
    /// Newly incurred costs; not a carrying-cost rewrite or salvage credit.
    pub incurred_cost: ExactMoney,
}

/// Private, bounded return inventory with immutable genealogy and idempotent event outcomes.
#[derive(Clone, Debug)]
pub struct Book {
    clock: Time,
    basis: MonetaryBasis,
    opening: BTreeMap<String, OpeningLot>,
    received: BTreeMap<String, OpeningLot>,
    lots: BTreeMap<String, Lot>,
    water: Vec<WaterReceipt>,
    charges: Vec<JobCharge>,
    authorities: BTreeMap<String, AuthorityUsage>,
    readings: BTreeMap<String, BTreeMap<Time, u32>>,
    events: BTreeMap<String, (Event, Application)>,
}

fn error(code: RefusalCode, detail: impl Into<String>) -> UnitError {
    UnitError::new(code, detail)
}

fn invalid(detail: impl Into<String>) -> UnitError {
    error(RefusalCode::InfeasibleAction, detail)
}

fn identity(detail: impl Into<String>) -> UnitError {
    error(RefusalCode::IdReuse, detail)
}

fn conservation(detail: impl Into<String>) -> UnitError {
    error(RefusalCode::ConservationViolation, detail)
}

fn text(value: &str, label: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 4096 {
        return Err(invalid(format!("{label} must be nonblank and at most 4096 bytes")));
    }
    Ok(())
}

fn id(value: &str, label: &str) -> Result<()> {
    text(value, label)?;
    if value.len() > 256 {
        return Err(invalid(format!("{label} exceeds 256 bytes")));
    }
    Ok(())
}

fn sum(a: i128, b: i128) -> Result<i128> {
    a.checked_add(b).ok_or_else(|| error(RefusalCode::QuantityOverflow, "return mass exceeds i128 micrograms"))
}

/// The nearest whole number, halves upwards.
fn nearest(value: Rational) -> Result<Rational> {
    let too_large = || error(RefusalCode::QuantityOverflow, "a return cost exceeds i128 quanta");
    let twice = value.denominator().checked_mul(2).ok_or_else(too_large)?;
    let over =
        value.numerator().checked_mul(2).and_then(|n| n.checked_add(value.denominator())).ok_or_else(too_large)?;
    Ok(Rational::integer(over.div_euclid(twice)))
}

impl Amount {
    fn validate(self, positive: bool) -> Result<Self> {
        if self.mass_ug < 0 || (positive && self.mass_ug == 0) || !(0..=self.mass_ug).contains(&self.physical_water_ug)
        {
            return Err(conservation("return wet mass must be nonnegative, with physical water contained within it"));
        }
        Ok(self)
    }

    fn add(self, other: Self) -> Result<Self> {
        Self {
            mass_ug: sum(self.mass_ug, other.mass_ug)?,
            physical_water_ug: sum(self.physical_water_ug, other.physical_water_ug)?,
        }
        .validate(false)
    }
}

fn active(status: &LotStatus) -> bool {
    matches!(status, LotStatus::Returned | LotStatus::Quarantined | LotStatus::Reassigned { .. })
}

fn terminal(status: &LotStatus) -> bool {
    matches!(status, LotStatus::Transferred { .. } | LotStatus::Delivered { .. })
}

fn cleanup(purpose: Purpose) -> bool {
    matches!(purpose, Purpose::Reclaim | Purpose::Disposal | Purpose::WashWater)
}

fn authority_error(purpose: Purpose, detail: impl Into<String>) -> UnitError {
    error(if cleanup(purpose) { RefusalCode::WashoutUnpermitted } else { RefusalCode::ReturnReuseUnauthorized }, detail)
}

impl Book {
    /// Establish an explicit supplied opening-return boundary, with one residual per original source load.
    /// An explicitly empty vector represents zero supplied returned inventory on the stated clock and basis.
    pub fn new(as_of: Time, basis: MonetaryBasis, opening: Vec<OpeningLot>) -> Result<Self> {
        if opening.len() > MAX_OPENING_LOTS {
            return Err(invalid("return book permits at most 256 supplied opening lots"));
        }
        let mut book = Self {
            clock: as_of,
            basis,
            opening: BTreeMap::new(),
            received: BTreeMap::new(),
            lots: BTreeMap::new(),
            water: Vec::new(),
            charges: Vec::new(),
            authorities: BTreeMap::new(),
            readings: BTreeMap::new(),
            events: BTreeMap::new(),
        };
        let mut sources = BTreeSet::new();
        let mut trucks = BTreeSet::new();
        for source in opening {
            for (value, label) in [
                (&source.id, "lot id"),
                (&source.source_load, "source load"),
                (&source.job, "source job"),
                (&source.truck, "source truck"),
            ] {
                id(value, label)?;
            }
            for (value, label) in [
                (&source.source_ticket, "original ticket reference"),
                (&source.source_evidence, "opening residual evidence"),
                (&source.density_evidence, "density evidence"),
                (&source.freshness_evidence, "material freshness evidence"),
            ] {
                text(value, label)?;
            }
            if !sources.insert(source.source_load.clone()) || book.opening.contains_key(&source.id) {
                return Err(identity(
                    "one source load can establish only one opening residual; lot aliases cannot import it twice",
                ));
            }
            if !trucks.insert(source.truck.clone()) {
                return Err(invalid(
                    "one opening source per truck is required; mixing different material-turn origins is outside this return book",
                ));
            }
            source.amount.validate(true)?;
            if source.source_mass_ug < source.amount.mass_ug {
                return Err(conservation("opening retained mass exceeds the declared original source load"));
            }
            if source.density_kg_m3 <= Rational::ZERO {
                return Err(invalid("derived return volume requires a positive measured density"));
            }
            if source.first_contact > source.reading.at
                || source.reading.at > as_of
                || source.fresh_until < source.first_contact
            {
                return Err(error(
                    RefusalCode::DischargeTermUnmet,
                    "opening contact, observation and material deadline chronology is inconsistent",
                ));
            }
            as_of.since(source.first_contact)?;
            if source.reading.at == source.first_contact && source.reading.revolutions.is_some_and(|turns| turns != 0) {
                return Err(error(
                    RefusalCode::DischargeTermUnmet,
                    "cumulative material turns start at zero at first contact",
                ));
            }
            if source.scm_lots.len() > 64 || source.additions.len() > 64 {
                return Err(invalid("opening lot exceeds 64 SCM references or recorded additions"));
            }
            let mut scm = BTreeSet::new();
            for lot in &source.scm_lots {
                id(lot, "SCM lot reference")?;
                if !scm.insert(lot) {
                    return Err(identity("duplicate SCM lot reference in one opening residual"));
                }
            }
            let mut additions = BTreeSet::new();
            let mut added = Amount { mass_ug: 0, physical_water_ug: 0 };
            for addition in &source.additions {
                id(&addition.id, "addition record")?;
                text(&addition.evidence, "addition evidence")?;
                if !additions.insert(&addition.id) {
                    return Err(identity("duplicate addition record in one opening residual"));
                }
                if addition.at < source.first_contact || addition.at > as_of {
                    return Err(invalid(
                        "recorded additions must lie between original contact and opening observation",
                    ));
                }
                added = added.add(addition.amount.validate(true)?)?;
            }
            if added.mass_ug > source.amount.mass_ug
                || added.physical_water_ug > source.amount.physical_water_ug
                || added.mass_ug - added.physical_water_ug > source.amount.mass_ug - source.amount.physical_water_ug
            {
                return Err(conservation("recorded included additions exceed opening water or non-water material"));
            }
            book.zero_cost().checked_add(&source.carrying_cost)?;
            if source.carrying_cost.quanta() < Rational::ZERO {
                return Err(invalid("opening carrying cost must be nonnegative"));
            }
            let known = source.reuse_authority.as_ref().is_some_and(|authority| {
                !authority.id.trim().is_empty()
                    && authority.source_load == source.source_load
                    && !authority.evidence.trim().is_empty()
            });
            if let Some(authority) = &source.reuse_authority {
                id(&authority.id, "source authority id")?;
                id(&authority.source_load, "source authority load")?;
                text(&authority.evidence, "source authority evidence")?;
            }
            let lot = Lot {
                id: source.id.clone(),
                root: source.id.clone(),
                parent: None,
                created_by: None,
                created_at: as_of,
                amount: source.amount,
                first_contact: source.first_contact,
                fresh_until: source.fresh_until,
                reading: source.reading,
                carrying_cost: source.carrying_cost.clone(),
                status: if known { LotStatus::Returned } else { LotStatus::Quarantined },
                assignment: None,
            };
            let mut readings = BTreeMap::from([(source.first_contact, 0)]);
            if let Some(turns) = source.reading.revolutions {
                readings.insert(source.reading.at, turns);
            }
            book.readings.insert(source.id.clone(), readings);
            book.lots.insert(lot.id.clone(), lot);
            book.opening.insert(source.id.clone(), source);
        }
        book.balance()?;
        Ok(book)
    }

    fn zero_cost(&self) -> ExactMoney {
        ExactMoney::from_quanta(Rational::ZERO, self.basis.clone())
    }

    /// Current monotone observation time, including first-seen refused attempts.
    #[must_use]
    pub const fn clock(&self) -> Time {
        self.clock
    }

    /// Shared monetary axes; the engine performs no currency or price-year conversions.
    #[must_use]
    pub const fn basis(&self) -> &MonetaryBasis {
        &self.basis
    }

    /// Immutable supplied source residuals and all original provenance declarations.
    #[must_use]
    pub const fn opening(&self) -> &BTreeMap<String, OpeningLot> {
        &self.opening
    }

    /// Later accepted source residuals, distinct from the immutable opening boundary.
    #[must_use]
    pub const fn received(&self) -> &BTreeMap<String, OpeningLot> {
        &self.received
    }

    /// Immutable provenance of an opening or received source root.
    #[must_use]
    pub fn source(&self, root: &str) -> Option<&OpeningLot> {
        self.opening.get(root).or_else(|| self.received.get(root))
    }

    /// All immutable source declarations: opening roots followed by received roots, each in id order.
    pub fn sources(&self) -> impl Iterator<Item = &OpeningLot> {
        self.opening.values().chain(self.received.values())
    }

    /// Whether an identified receive observation failed to enter the conserved material book.
    ///
    /// A failed receive leaves quantities, costs and source allowances unchanged, while its recorded
    /// outcome remains an unresolved intake observation. Later retries or successful events cannot
    /// silently erase that evidence. Check [`Self::check_intake_history`] before asserting availability.
    #[must_use]
    pub fn has_failed_receives(&self) -> bool {
        self.events.values().any(|(event, application)| {
            matches!(event.operation, Operation::Receive { .. }) && application.outcome.is_err()
        })
    }

    /// Refuse availability claims when a recorded receive lacks an accepted material balance.
    ///
    /// This checks the supplied transcript only; it does not authenticate completeness outside it.
    /// A refused proposed replay suffix must be corrected against the preceding accepted checkpoint.
    /// Material balances remain inspectable, but their known zero is not proof of empty custody.
    pub fn check_intake_history(&self) -> Result<()> {
        if self.has_failed_receives() {
            return Err(invalid("a recorded failed return receive prevents asserting complete supplied custody"));
        }
        Ok(())
    }

    /// Complete concrete genealogy, including consumed ancestors and terminal material handoffs.
    #[must_use]
    pub const fn lots(&self) -> &BTreeMap<String, Lot> {
        &self.lots
    }

    /// Once-only incurred job charges; these do not replace carrying cost.
    #[must_use]
    pub fn charges(&self) -> &[JobCharge] {
        &self.charges
    }

    /// Separate once-only measured and permitted wash-water streams.
    #[must_use]
    pub fn water(&self) -> &[WaterReceipt] {
        &self.water
    }

    /// Global supplied authority definitions and successful quantity consumption.
    #[must_use]
    pub const fn authorities(&self) -> &BTreeMap<String, AuthorityUsage> {
        &self.authorities
    }

    /// Exact mass-derived volume on the immutable supplied source unit-weight basis.
    pub fn volume_m3(&self, lot: &str) -> Result<Rational> {
        let lot = self.lot(lot)?;
        Rational::new(lot.amount.mass_ug, 1_000_000_000)?
            .checked_div(self.source(&lot.root).expect("registered source root").density_kg_m3)
    }

    /// Material age from original first contact; neither splitting nor reassignment resets it.
    pub fn age(&self, lot: &str) -> Result<Span> {
        self.clock.since(self.lot(lot)?.first_contact)
    }

    /// Known active wet concrete mass by original truck; expiry and quarantine do not free it.
    ///
    /// This is a quantity projection, not an availability decision. [`Self::check_intake_history`]
    /// must also pass because a refused receive may leave an unresolved incoming material observation.
    pub fn occupied_trucks(&self) -> Result<BTreeMap<String, i128>> {
        let mut trucks = BTreeMap::new();
        for lot in self.lots.values().filter(|lot| active(&lot.status)) {
            let truck = self.source(&lot.root).expect("registered source root").truck.clone();
            let entry = trucks.entry(truck).or_insert(0);
            *entry = sum(*entry, lot.amount.mass_ug)?;
        }
        Ok(trucks)
    }

    /// Verify independent mass, contained-water and exact carrying-cost closure.
    pub fn balance(&self) -> Result<Balance> {
        let zero = Amount { mass_ug: 0, physical_water_ug: 0 };
        let mut result = Balance {
            opening: zero,
            received: zero,
            active: zero,
            terminal: zero,
            opening_cost: self.zero_cost(),
            received_cost: self.zero_cost(),
            active_cost: self.zero_cost(),
            terminal_cost: self.zero_cost(),
            cost_totals_rounded: false,
            wash_water_in_ug: 0,
            wash_water_out_ug: 0,
            incurred_cost: self.zero_cost(),
        };
        for root in self.opening.values() {
            result.opening = result.opening.add(root.amount)?;
            result.opening_cost = result.opening_cost.checked_add(&root.carrying_cost)?;
        }
        for root in self.received.values() {
            result.received = result.received.add(root.amount)?;
            result.received_cost = result.received_cost.checked_add(&root.carrying_cost)?;
        }
        // By source load: all shares of one load's cost have parts of its own mass as denominators, so they always add up.
        let mut costs: BTreeMap<&str, (ExactMoney, ExactMoney)> = BTreeMap::new();
        for lot in self.lots.values() {
            let (here, gone) = costs.entry(&lot.root).or_insert_with(|| (self.zero_cost(), self.zero_cost()));
            if active(&lot.status) {
                result.active = result.active.add(lot.amount)?;
                *here = here.checked_add(&lot.carrying_cost)?;
            } else if terminal(&lot.status) {
                result.terminal = result.terminal.add(lot.amount)?;
                *gone = gone.checked_add(&lot.carrying_cost)?;
            }
        }
        let mut closed = result.active.add(result.terminal)? == result.opening.add(result.received)?;
        for (root, (here, gone)) in &costs {
            closed &= here.checked_add(gone)? == self.source(root).expect("registered source root").carrying_cost;
        }
        if !closed {
            return Err(conservation(
                "return inventory failed wet mass, physical water or exact carrying-cost closure",
            ));
        }
        let supplied = result.opening_cost.checked_add(&result.received_cost)?;
        let exact = costs.values().try_fold(self.zero_cost(), |sum, (here, _)| sum.checked_add(here));
        let (active_cost, rounded) = match exact.and_then(|here| Ok((supplied.checked_sub(&here)?, here))) {
            Ok((_, here)) => (here, false),
            // Loads of many different masses: their shares have no common denominator that fits.
            Err(_) => {
                let mut sum = self.zero_cost();
                for (here, _) in costs.values() {
                    let whole = ExactMoney::from_quanta(nearest(here.quanta())?, self.basis.clone());
                    sum = sum.checked_add(&whole)?;
                }
                (sum, true)
            }
        };
        result.terminal_cost = supplied.checked_sub(&active_cost)?;
        result.active_cost = active_cost;
        result.cost_totals_rounded = rounded;
        for flow in &self.water {
            result.wash_water_in_ug = sum(result.wash_water_in_ug, flow.physical_water_ug)?;
        }
        result.wash_water_out_ug = result.wash_water_in_ug;
        for charge in &self.charges {
            result.incurred_cost = result.incurred_cost.checked_add(&ExactMoney::from_money(&charge.charge.amount))?;
        }
        Ok(result)
    }

    fn lot(&self, name: &str) -> Result<&Lot> {
        self.lots.get(name).ok_or_else(|| invalid(format!("unknown return lot {name}")))
    }

    fn available(&self, name: &str) -> Result<Lot> {
        let lot = self.lot(name)?;
        if !active(&lot.status) {
            return Err(identity(format!("lot {name} has already been consumed or transferred")));
        }
        Ok(lot.clone())
    }

    fn new_id(&self, name: &str) -> Result<()> {
        id(name, "child identity")?;
        if self.lots.contains_key(name) || self.water.iter().any(|flow| flow.child == name) {
            return Err(identity(format!("child identity {name} is already in the return genealogy")));
        }
        if self.lots.len() + self.water.len() >= MAX_LOTS {
            return Err(invalid("return book exceeds 4096 concrete and water-stream identities"));
        }
        Ok(())
    }

    fn receive(&mut self, source: &OpeningLot, event: &Event) -> Result<IntakeReceipt> {
        self.new_id(&source.id)?;
        if self.opening.len() + self.received.len() >= MAX_SOURCE_LOTS {
            return Err(invalid("return book exceeds 256 combined opening and received source records"));
        }
        if self.sources().any(|prior| prior.source_load == source.source_load) {
            return Err(identity(
                "one source load can enter returned inventory only once across opening and received residuals",
            ));
        }
        if self.occupied_trucks()?.contains_key(&source.truck) {
            return Err(error(
                RefusalCode::CapacityDoubleAllocated,
                "received source truck still carries active returned material from an earlier source",
            ));
        }
        // Reuse exactly the opening-source validation: measured amount, source allowance, money axes,
        // original first contact, freshness, cumulative readings, SCM and included additions. This
        // temporary boundary validates one external receipt; it never changes this book's opening.
        let mut validated = Self::new(event.at, self.basis.clone(), vec![source.clone()])?;
        let mut root = validated.lots.remove(&source.id).expect("validated intake root");
        root.created_by = Some(event.id.clone());
        let readings = validated.readings.remove(&source.id).expect("validated intake readings");
        self.received.insert(source.id.clone(), source.clone());
        self.lots.insert(root.id.clone(), root);
        self.readings.insert(source.id.clone(), readings);
        Ok(IntakeReceipt {
            lot: source.id.clone(),
            source_load: source.source_load.clone(),
            truck: source.truck.clone(),
            job: source.job.clone(),
            amount: source.amount,
            carrying_cost: source.carrying_cost.clone(),
        })
    }

    fn child(
        &mut self,
        parent: &Lot,
        name: &str,
        amount: Amount,
        cost: ExactMoney,
        status: LotStatus,
        event: &Event,
    ) -> Result<()> {
        self.new_id(name)?;
        self.lots.insert(
            name.into(),
            Lot {
                id: name.into(),
                root: parent.root.clone(),
                parent: Some(parent.id.clone()),
                created_by: Some(event.id.clone()),
                created_at: event.at,
                amount,
                first_contact: parent.first_contact,
                fresh_until: parent.fresh_until,
                reading: parent.reading,
                carrying_cost: cost,
                status,
                assignment: parent.assignment.clone(),
            },
        );
        Ok(())
    }

    fn consume(&mut self, parent: &Lot, event: &Event) {
        self.lots.get_mut(&parent.id).expect("validated live parent").status =
            LotStatus::Consumed { event: event.id.clone() };
    }

    fn observe(&mut self, lot: &str, at: Time, turns: u32) -> Result<LoadReading> {
        let previous = self.available(lot)?;
        if at < previous.reading.at
            || previous.reading.revolutions.is_some_and(|old| turns < old)
            || (at == previous.reading.at && previous.reading.revolutions.is_some_and(|old| turns != old))
        {
            return Err(error(
                RefusalCode::DischargeTermUnmet,
                "cumulative turn observations cannot decrease or contradict the same instant",
            ));
        }
        if self.readings[&previous.root].iter().any(|(known_at, known)| match known_at.cmp(&at) {
            std::cmp::Ordering::Less => *known > turns,
            std::cmp::Ordering::Equal => *known != turns,
            std::cmp::Ordering::Greater => *known < turns,
        }) {
            return Err(error(
                RefusalCode::DischargeTermUnmet,
                "current observation contradicts known source-relative material turns",
            ));
        }
        let reading = LoadReading { at, revolutions: Some(turns) };
        // A named split does not remove its children from the mixer. Every still-on-truck sibling
        // experienced the same source-relative turns; terminal children retain their departure reading.
        for sibling in self.lots.values_mut().filter(|sibling| sibling.root == previous.root && active(&sibling.status))
        {
            sibling.reading = reading;
        }
        self.readings.get_mut(&previous.root).expect("registered source readings").insert(at, turns);
        Ok(reading)
    }

    fn remember_stated(&mut self, event: &Event) -> Result<()> {
        let Operation::Reassign { lot, stated: Some((_, reading)), .. } = &event.operation else {
            return Ok(());
        };
        let parent = self.available(lot)?;
        if reading.at < parent.first_contact || reading.at > event.at {
            return Err(error(
                RefusalCode::DischargeTermUnmet,
                "named reassignment anchor must already be observed after original contact",
            ));
        }
        if let Some(turns) = reading.revolutions {
            let readings = &self.readings[&parent.root];
            if readings.iter().any(|(at, known)| match at.cmp(&reading.at) {
                std::cmp::Ordering::Less => *known > turns,
                std::cmp::Ordering::Equal => *known != turns,
                std::cmp::Ordering::Greater => *known < turns,
            }) {
                return Err(error(
                    RefusalCode::DischargeTermUnmet,
                    "named anchor contradicts a known source/sibling cumulative-turn observation",
                ));
            }
            if reading.at >= parent.reading.at {
                self.observe(lot, reading.at, turns)?;
            } else {
                self.readings.get_mut(&parent.root).expect("registered source readings").insert(reading.at, turns);
            }
        }
        Ok(())
    }

    fn remember_authorities(&mut self, operation: &Operation) -> Result<()> {
        let definitions: Vec<&Authority> = match operation {
            Operation::Reassign { authority, .. } => authority.iter().collect(),
            Operation::Transfer { authority, wash_water, .. } => {
                authority.iter().chain(wash_water.iter().flat_map(|water| water.authority.iter())).collect()
            }
            _ => Vec::new(),
        };
        let mut pending = BTreeMap::new();
        for definition in definitions {
            id(&definition.id, "authority identity")?;
            if self.authorities.get(&definition.id).is_some_and(|prior| prior.authority != *definition)
                || pending.get(&definition.id).is_some_and(|prior: &&Authority| **prior != *definition)
            {
                return Err(identity("a stable authority id was repeated with conflicting supplied definitions"));
            }
            pending.insert(definition.id.clone(), definition);
        }
        for (name, definition) in pending {
            self.authorities
                .entry(name)
                .or_insert_with(|| AuthorityUsage { authority: definition.clone(), used_mass_ug: 0 });
        }
        Ok(())
    }

    fn fresh(
        &self,
        lot: &Lot,
        start: Time,
        finish: Time,
        total_turns: Option<u64>,
        overrun: RefusalCode,
    ) -> Result<()> {
        if lot.status == LotStatus::Quarantined {
            return Err(error(
                RefusalCode::ReturnReuseUnauthorized,
                "quarantined material may only be transferred to an allowed cleanup path",
            ));
        }
        let root = self.source(&lot.root).expect("registered source root");
        if finish > lot.fresh_until {
            return Err(error(overrun, "fresh disposition or assessment exceeds the inherited material deadline"));
        }
        if let Some(limit) = root.max_revolutions {
            let turns = total_turns.ok_or_else(|| {
                error(
                    RefusalCode::DischargeTermUnmet,
                    "material turn ceiling requires complete current and forecast readings",
                )
            })?;
            if turns > u64::from(limit) {
                return Err(error(overrun, "fresh disposition exceeds the inherited material turn ceiling"));
            }
        }
        let authority = root
            .reuse_authority
            .as_ref()
            .ok_or_else(|| error(RefusalCode::ReturnReuseUnauthorized, "source reuse authority is missing"))?;
        if authority.source_load != root.source_load
            || authority.evidence.trim().is_empty()
            || !authority.valid.contains(&start)
            || !authority.valid.contains(&finish)
        {
            return Err(error(
                RefusalCode::ReturnReuseUnauthorized,
                "source reuse authority does not cover this source and complete disposition horizon",
            ));
        }
        Ok(())
    }

    fn check_authority(
        &self,
        authority: &Authority,
        root: &OpeningLot,
        purpose: Purpose,
        destination: &str,
        start: Time,
        finish: Time,
    ) -> Result<()> {
        id(&authority.id, "destination authority id")?;
        text(&authority.evidence, "destination authority evidence")?;
        if authority.source_load != root.source_load
            || authority.purpose != purpose
            || authority.destination != destination
            || authority.max_mass_ug <= 0
            || !authority.valid.contains(&start)
            || !authority.valid.contains(&finish)
        {
            return Err(authority_error(
                purpose,
                "supplied authority has the wrong source, purpose, destination, quantity or validity",
            ));
        }
        Ok(())
    }

    fn authorize(
        &mut self,
        supplied: &Option<Authority>,
        root: &OpeningLot,
        purpose: Purpose,
        destination: &str,
        mass: i128,
        horizon: (Time, Time),
    ) -> Result<Authority> {
        let (start, finish) = horizon;
        id(destination, "destination")?;
        let authority = supplied
            .as_ref()
            .ok_or_else(|| authority_error(purpose, "required scoped destination authority or permit is missing"))?;
        if let Some(prior) = self.authorities.get(&authority.id)
            && prior.authority != *authority
        {
            return Err(identity("a stable authority id was reused with a different definition"));
        }
        self.check_authority(authority, root, purpose, destination, start, finish)?;
        let used = self.authorities.get(&authority.id).map_or(0, |prior| prior.used_mass_ug);
        let next = sum(used, mass)?;
        if next > authority.max_mass_ug {
            return Err(authority_error(
                purpose,
                "global source-authority quantity allowance is exhausted across descendants",
            ));
        }
        self.authorities
            .insert(authority.id.clone(), AuthorityUsage { authority: authority.clone(), used_mass_ug: next });
        Ok(authority.clone())
    }

    fn effect(&mut self, event: &Event) -> Result<Receipt> {
        let mut receipt = Receipt {
            event: event.id.clone(),
            at: event.at,
            consumed: vec![],
            created: vec![],
            received: None,
            discharge: None,
            charge: None,
            wash_water: None,
        };
        match &event.operation {
            Operation::Advance | Operation::Observe { .. } => {}
            Operation::Receive { lot } => {
                receipt.received = Some(self.receive(lot, event)?);
                receipt.created.push(lot.id.clone());
            }
            Operation::Split { lot, children } => {
                let parent = self.available(lot)?;
                if !(2..=MAX_SPLIT_CHILDREN).contains(&children.len()) {
                    return Err(invalid("a conserving split requires 2..=64 children"));
                }
                let mut total = Amount { mass_ug: 0, physical_water_ug: 0 };
                for child in children {
                    total = total.add(child.amount.validate(true)?)?;
                }
                if total != parent.amount {
                    return Err(conservation(
                        "split children must exactly partition parent wet mass and contained physical water",
                    ));
                }
                for child in children {
                    let fraction = Rational::new(child.amount.mass_ug, parent.amount.mass_ug)?;
                    self.child(
                        &parent,
                        &child.id,
                        child.amount,
                        parent.carrying_cost.checked_scale(fraction)?,
                        parent.status.clone(),
                        event,
                    )?;
                    receipt.created.push(child.id.clone());
                }
                self.consume(&parent, event);
                receipt.consumed.push(parent.id);
            }
            Operation::Quarantine { lot, child, reason } => {
                text(reason, "quarantine reason")?;
                let parent = self.available(lot)?;
                self.child(&parent, child, parent.amount, parent.carrying_cost.clone(), LotStatus::Quarantined, event)?;
                self.consume(&parent, event);
                receipt.consumed.push(parent.id);
                receipt.created.push(child.clone());
            }
            Operation::Reassign { lot, child, order, authority, term, stated, revolutions, forecast } => {
                let parent = self.available(lot)?;
                if forecast.to_discharge < Span::ZERO || forecast.latency < Span::ZERO {
                    return Err(error(RefusalCode::DischargeTermUnmet, "forecast time cannot be negative"));
                }
                let finish = event.at.checked_add(forecast.latency)?.checked_add(forecast.to_discharge)?;
                let turns = revolutions
                    .zip(forecast.latency_revs)
                    .zip(forecast.to_discharge_revs)
                    .map(|((current, latency), future)| u64::from(current) + u64::from(latency) + u64::from(future));
                self.fresh(&parent, event.at, finish, turns, RefusalCode::LoadPastSpecAge)?;
                if stated.is_some_and(|(_, reading)| reading.at > event.at) {
                    return Err(error(
                        RefusalCode::DischargeTermUnmet,
                        "a reassignment's named anchor must already be observed; delivery cannot inherit a forecast as fact",
                    ));
                }
                let check = check_sim_discharge(
                    term.as_ref(),
                    LoadClock { first_contact: parent.first_contact, stated: *stated },
                    LoadReading { at: event.at, revolutions: *revolutions },
                    CheckStage::Release {
                        to_discharge: forecast.to_discharge,
                        latency: forecast.latency,
                        to_discharge_revs: forecast.to_discharge_revs,
                        latency_revs: forecast.latency_revs,
                    },
                )
                .map_err(|failure| error(failure.code, failure.reason))?;
                let root = self.source(&parent.root).expect("registered source root").clone();
                let accepted = self.authorize(
                    authority,
                    &root,
                    Purpose::Reassign,
                    order,
                    parent.amount.mass_ug,
                    (event.at, finish),
                )?;
                self.child(
                    &parent,
                    child,
                    parent.amount,
                    parent.carrying_cost.clone(),
                    LotStatus::Reassigned { order: order.clone() },
                    event,
                )?;
                self.lots.get_mut(child).expect("created assignment child").assignment = Some(Assignment {
                    order: order.clone(),
                    authority: accepted,
                    term: term.expect("successful conduct check requires term"),
                    stated: *stated,
                });
                self.consume(&parent, event);
                receipt.consumed.push(parent.id);
                receipt.created.push(child.clone());
                receipt.discharge = Some(check);
            }
            Operation::Deliver { lot, child, revolutions } => {
                let parent = self.available(lot)?;
                let LotStatus::Reassigned { order } = &parent.status else {
                    return Err(error(
                        RefusalCode::ReturnReuseUnauthorized,
                        "delivery requires a previously accepted reassignment",
                    ));
                };
                let assignment =
                    parent.assignment.as_ref().ok_or_else(|| invalid("reassigned lot lost its stored acceptance"))?;
                self.fresh(&parent, event.at, event.at, revolutions.map(u64::from), RefusalCode::DischargeTermUnmet)?;
                let root = self.source(&parent.root).expect("registered source root");
                self.check_authority(&assignment.authority, root, Purpose::Reassign, order, event.at, event.at)?;
                let check = check_sim_discharge(
                    Some(&assignment.term),
                    LoadClock { first_contact: parent.first_contact, stated: assignment.stated },
                    LoadReading { at: event.at, revolutions: *revolutions },
                    CheckStage::Discharge,
                )
                .map_err(|failure| error(failure.code, failure.reason))?;
                self.child(
                    &parent,
                    child,
                    parent.amount,
                    parent.carrying_cost.clone(),
                    LotStatus::Delivered { order: order.clone() },
                    event,
                )?;
                self.consume(&parent, event);
                receipt.consumed.push(parent.id);
                receipt.created.push(child.clone());
                receipt.discharge = Some(check);
            }
            Operation::Transfer { lot, child, purpose, destination, authority, revolutions, charge, wash_water } => {
                if matches!(purpose, Purpose::Reassign | Purpose::WashWater) {
                    return Err(invalid(
                        "concrete transfers require a batch, processor, reclaimer or disposal purpose",
                    ));
                }
                if *purpose == Purpose::Disposal && charge.is_none() {
                    return Err(invalid(
                        "disposal requires an explicit evidenced nonnegative charge to the source job, including any declared zero",
                    ));
                }
                let parent = self.available(lot)?;
                if !cleanup(*purpose) {
                    self.fresh(&parent, event.at, event.at, revolutions.map(u64::from), RefusalCode::LoadPastSpecAge)?;
                }
                if wash_water.is_some() && !matches!(purpose, Purpose::Reclaim | Purpose::Disposal) {
                    return Err(invalid("separate cleanup wash water belongs only to a disposal or reclaim transfer"));
                }
                let root = self.source(&parent.root).expect("registered source root").clone();
                self.authorize(authority, &root, *purpose, destination, parent.amount.mass_ug, (event.at, event.at))?;
                self.child(
                    &parent,
                    child,
                    parent.amount,
                    parent.carrying_cost.clone(),
                    LotStatus::Transferred { purpose: *purpose, destination: destination.clone() },
                    event,
                )?;
                receipt.created.push(child.clone());
                if let Some(flow) = wash_water {
                    self.new_id(&flow.child)?;
                    if flow.physical_water_ug <= 0 {
                        return Err(conservation("external wash-water flow must have positive measured physical mass"));
                    }
                    text(&flow.inflow_evidence, "external wash-water inflow evidence")?;
                    let permit = self.authorize(
                        &flow.authority,
                        &root,
                        Purpose::WashWater,
                        &flow.destination,
                        flow.physical_water_ug,
                        (event.at, event.at),
                    )?;
                    let record = WaterReceipt {
                        child: flow.child.clone(),
                        event: event.id.clone(),
                        source_load: root.source_load.clone(),
                        job: root.job.clone(),
                        at: event.at,
                        physical_water_ug: flow.physical_water_ug,
                        inflow_evidence: flow.inflow_evidence.clone(),
                        destination: flow.destination.clone(),
                        authority: permit.id,
                    };
                    self.water.push(record.clone());
                    receipt.created.push(flow.child.clone());
                    receipt.wash_water = Some(record);
                }
                if let Some(charge) = charge {
                    if charge.job != root.job || charge.amount.quanta() < 0 {
                        return Err(invalid(
                            "incurred return costs must be nonnegative and charged to the original job",
                        ));
                    }
                    text(&charge.evidence, "incurred charge evidence")?;
                    self.zero_cost().checked_add(&ExactMoney::from_money(&charge.amount))?;
                    let record =
                        JobCharge { event: event.id.clone(), source_load: root.source_load, charge: charge.clone() };
                    self.charges.push(record.clone());
                    receipt.charge = Some(record);
                }
                self.consume(&parent, event);
                receipt.consumed.push(parent.id);
            }
        }
        self.balance()?;
        Ok(receipt)
    }

    /// Apply once, preserving original outcomes on exact retries and refusing conflicting identities.
    ///
    /// First-seen action refusals retain observation time and any valid supplied current-turn reading.
    /// Inventory, parent consumption, children, authority quotas and charges commit together only on success.
    /// Outer errors identify an invalid/reused event identity or an exhausted replay receipt budget.
    pub fn apply(&mut self, event: Event) -> Result<Application> {
        id(&event.id, "event id")?;
        if let Some((original, result)) = self.events.get(&event.id) {
            if *original != event {
                return Err(identity("event id reused with different time, operands, authority or terms"));
            }
            let mut replay = result.clone();
            replay.replayed = true;
            replay.observed_at = self.clock;
            return Ok(replay);
        }
        if self.events.len() >= MAX_EVENTS {
            return Err(invalid("return replay exceeds 4096 first-seen event outcomes"));
        }
        let mut observation = None;
        let outcome = if event.at < self.clock {
            Err(error(RefusalCode::TimeOverflow, "return event precedes the recorded observation clock"))
        } else {
            self.clock = event.at;
            let reading = match &event.operation {
                Operation::Observe { lot, revolutions } => Some((lot.as_str(), *revolutions)),
                Operation::Reassign { lot, revolutions: Some(turns), .. }
                | Operation::Transfer { lot, revolutions: Some(turns), .. }
                | Operation::Deliver { lot, revolutions: Some(turns), .. } => Some((lot.as_str(), *turns)),
                _ => None,
            };
            let observed = reading.map(|(lot, turns)| {
                self.observe(lot, event.at, turns).map(|reading| {
                    observation = Some((lot.to_owned(), reading));
                })
            });
            match observed
                .transpose()
                .and_then(|_| self.remember_stated(&event))
                .and_then(|_| self.remember_authorities(&event.operation))
            {
                Err(failure) => Err(failure),
                Ok(_) => {
                    // The immutable replay log is not copied into the tentative material transaction.
                    let mut trial = Self {
                        clock: self.clock,
                        basis: self.basis.clone(),
                        opening: self.opening.clone(),
                        received: self.received.clone(),
                        lots: self.lots.clone(),
                        water: self.water.clone(),
                        charges: self.charges.clone(),
                        authorities: self.authorities.clone(),
                        readings: self.readings.clone(),
                        events: BTreeMap::new(),
                    };
                    match trial.effect(&event) {
                        Err(failure) => Err(failure),
                        Ok(receipt) => {
                            self.received = trial.received;
                            self.lots = trial.lots;
                            self.water = trial.water;
                            self.charges = trial.charges;
                            self.authorities = trial.authorities;
                            self.readings = trial.readings;
                            Ok(receipt)
                        }
                    }
                }
            }
        };
        let result = Application { replayed: false, observed_at: self.clock, observation, outcome };
        self.events.insert(event.id.clone(), (event, result.clone()));
        Ok(result)
    }
}
