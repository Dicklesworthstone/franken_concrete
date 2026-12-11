//! Supplied contract consequences derived from actual dispatch execution (bounded BD-025 slice).
//!
//! Every requested load owns a service obligation, including waitlisted work. Returned-material
//! obligations begin only when concrete is actually batched. Physical outcomes remeasure the same
//! identities; only separately supplied actual payment records create cash. This is an additive
//! supplied-input Sim contract, not a sealed valuation law, revenue model or policy score.

use super::routes::Expanded;
use super::simulation::{self, EventKind, LoadKey, Stop};
use super::{Selection, invalid};
use crate::blake3::{ContentHash, hash_domain};
use crate::econ::{
    CashClass, CashFlow, CashFlowId, DatedCause, DatedDiscount, EconomicEvent, ExactMoney, ExposureBook, ExposureId,
    ExposureKey, ExposureTransition, LossComponent, MonetaryBasis, PartyOrProject,
};
use crate::refusal::RefusalCode;
use crate::time::{ConcreteTime as Time, Interval};
use crate::units::{Rational, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum supplied discount knots for one bounded scenario.
pub const MAX_DISCOUNTS: usize = 1_024;
/// Maximum supplied full settlement records: two distinct components for each of 256 loads.
pub const MAX_PAYMENTS: usize = 512;

/// Structurally distinct additive components under the supplied dispatch contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Component {
    /// One accepted service obligation for every requested load.
    Service,
    /// One material-remediation obligation for each actually batched load.
    ReturnedMaterial,
}

/// Explicit monetary-quanta terms for one requested load; all amounts and rates are nonnegative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terms {
    /// Contractual discharge-completion deadline, within the declared economic period.
    pub promised_by: Time,
    /// Supplied service valuation at initial acceptance, before physical outcomes are known.
    pub initial_service_quanta: Rational,
    /// Additive service charge for each microsecond actual discharge completion exceeds the deadline.
    pub delay_quanta_per_us: Rational,
    /// Final service charge for unselected or otherwise undeliverable work.
    pub unserved_quanta: Rational,
    /// Final service charge when cancellation prevents discharge.
    pub cancellation_quanta: Rational,
    /// Supplied returned-material valuation when concrete is actually batched.
    pub initial_return_quanta: Rational,
    /// Final contractual remediation charge per cubic yard retained on a returned truck.
    pub return_quanta_per_yd3: Rational,
}

/// A supplied, independently identified full settlement, never inferred from a calculated charge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payment {
    /// Original immutable cash-source identity, globally unique within this contract.
    pub id: ContentHash,
    /// Original requested load.
    pub load: LoadKey,
    /// The single additive obligation extinguished by this payment.
    pub component: Component,
    /// Actual payment date. A payment outside the executed economic prefix remains deferred.
    pub at: Time,
    /// Actual nonnegative cash-lattice quanta; may differ from the final contingent valuation.
    pub quanta: i128,
    /// Supplied paying entity identity.
    pub entity: ContentHash,
    /// Actual cash classification; no enterprise/equity boundary is inferred.
    pub class: CashClass,
}

/// Complete supplied economic assumptions, independent of the simulator's work budget and horizon.
#[derive(Clone, Debug)]
pub struct Contract {
    /// Stable economic project identity, retained across reruns and repricing.
    pub project: ContentHash,
    /// Immutable half-open covered period, including every instant of the inclusive execution interval.
    pub period: Interval<Time>,
    /// Explicit currency, price year and price basis for every valuation and actual payment.
    pub basis: MonetaryBasis,
    /// Strictly ascending positive knots, starting at the decision with factor one. Intermediate
    /// factors use exact linear interpolation; extrapolation is refused.
    pub discounts: Vec<DatedDiscount>,
    /// Exactly one contract for every requested load, including those waitlisted by the selection.
    pub terms: BTreeMap<LoadKey, Terms>,
    /// At most one full settlement per load/component. No partial settlements or inferred cash.
    pub payments: Vec<Payment>,
}

/// The supplied acceptance, actual physical transition or separate cash record behind a posting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// Initial acceptance of the requested service obligation.
    Accepted,
    /// The fixed supplied selection leaves this requested load unselected.
    Unselected,
    /// Actual concrete batching creates material custody.
    BatchStarted,
    /// Actual discharge completion resolves the service and returned-material risks.
    Discharged,
    /// A per-load cancellation prevented batching or discharge.
    Cancelled,
    /// An actual per-load hold made delivery unavailable.
    Held,
    /// Undelivered concrete completed its return and remains in custody.
    Retained,
    /// A separately supplied full actual settlement.
    Payment,
}

/// One generated posting with original load identity and inspectable execution provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostingRecord {
    /// Original load identity; independent of aliases and array position.
    pub load: LoadKey,
    /// Additive obligation affected.
    pub component: Component,
    /// The causal trigger.
    pub trigger: Trigger,
    /// Index in the generated physical event tape, absent for acceptance, selection and cash records.
    pub source_event: Option<usize>,
    /// Full checked economic transition with actual date, discount and causal content reference.
    pub event: EconomicEvent,
}

/// One recognized obligation and whether its supplied contractual outcome has become known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Original load identity.
    pub load: LoadKey,
    /// Distinct additive component.
    pub component: Component,
    /// Immutable economic key; independent of budgets, prices, candidate choices and payment dates.
    pub exposure: ExposureId,
    /// Actual acceptance or batch clock at which the obligation was recognized.
    pub recognized_at: Time,
    /// Whether an executed terminal outcome has fixed this component's contract charge.
    pub finalized: bool,
    /// Actual date of finalization, absent for unresolved obligations.
    pub finalized_at: Option<Time>,
    /// Terminal physical/selection trigger, absent for unresolved obligations.
    pub final_trigger: Option<Trigger>,
    /// Finalizing physical tape index, absent for selection or unresolved obligations.
    pub source_event: Option<usize>,
}

/// Coupled physical execution and exact supplied economic lifecycle, with every request retained.
#[derive(Debug)]
pub struct Report {
    /// Actual execution generated internally from the same supplied scenario and selection.
    pub physical: simulation::Report,
    /// Exact exposures, posting histories, actual cash and reconciliation totals.
    pub book: ExposureBook,
    /// Recognized obligations in original load/component identity order; unresolved ones remain present.
    pub outcomes: Vec<Outcome>,
    /// Economic events in actual date order, with all physical causes before payments at a shared tick.
    pub postings: Vec<PostingRecord>,
    /// Explicit actual payments applied after their obligation's final outcome.
    pub applied_payments: Vec<Payment>,
    /// Supplied payments beyond the safe executed cash prefix; these create no cash or closure.
    pub deferred_payments: Vec<Payment>,
    /// Cash cutoff: requested horizon on complete execution, otherwise the physical stopping clock.
    pub economic_horizon: Time,
    /// Whether cash at the cutoff is processed. False on a possibly incomplete work/event-budget tick;
    /// committed physical economic transitions at that same clock are still retained.
    pub payment_horizon_inclusive: bool,
}

/// Exact economic consequences of an internally executed ticket-admitted physical scenario.
///
/// Checks describe the admission decisions; they are not separate loss components or cash flows.
/// Their event indices refer to the unchanged physical tape in [`Self::economic`].
#[derive(Debug)]
pub struct TicketedReport {
    /// Existing service/material obligations derived from the actual gated execution.
    pub economic: Report,
    /// Release and discharge checks bound to their actual physical outcome events.
    pub checks: Vec<simulation::tickets::Check>,
}

fn duplicate(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::ExposureDoubleCounted, detail)
}

fn subject(load: &LoadKey) -> ContentHash {
    let mut bytes = Vec::new();
    for value in [&load.pour, &load.load] {
        bytes.extend_from_slice(&(value.len() as u64).to_le_bytes());
        bytes.extend_from_slice(value.as_bytes());
    }
    hash_domain("fconc-dispatch-economic-subject-v1", &bytes)
}

fn key(contract: &Contract, load: &LoadKey, component: Component) -> Result<ExposureKey> {
    ExposureKey::new(
        subject(load),
        match component {
            Component::Service => LossComponent::LiquidatedDamages,
            Component::ReturnedMaterial => LossComponent::Remediation,
        },
        *contract.period.start(),
        *contract.period.end(),
        PartyOrProject::Project(contract.project),
    )
}

fn cause(exposure: ExposureId, trigger: Trigger, at: Time, payment: Option<ContentHash>) -> DatedCause {
    let mut bytes = exposure.content_hash().as_bytes().to_vec();
    bytes.push(match trigger {
        Trigger::Accepted => 0,
        Trigger::Unselected => 1,
        Trigger::BatchStarted => 2,
        Trigger::Discharged => 3,
        Trigger::Cancelled => 4,
        Trigger::Held => 5,
        Trigger::Retained => 6,
        Trigger::Payment => 7,
    });
    bytes.extend_from_slice(&at.0.to_le_bytes());
    if let Some(payment) = payment {
        bytes.extend_from_slice(payment.as_bytes());
    }
    DatedCause::new(hash_domain("fconc-dispatch-economic-cause-v1", &bytes), at)
}

fn discount(contract: &Contract, at: Time) -> Result<DatedDiscount> {
    match contract.discounts.binary_search_by_key(&at, |knot| knot.at()) {
        Ok(i) => Ok(contract.discounts[i]),
        Err(i) if i > 0 && i < contract.discounts.len() => {
            let left = contract.discounts[i - 1];
            let right = contract.discounts[i];
            let fraction = Rational::new(
                i128::from(at.0) - i128::from(left.at().0),
                i128::from(right.at().0) - i128::from(left.at().0),
            )?;
            let factor =
                left.factor().checked_add(right.factor().checked_sub(left.factor())?.checked_mul(fraction)?)?;
            DatedDiscount::new(at, factor)
        }
        _ => Err(invalid("economic discount knots do not cover the required date; extrapolation is forbidden")),
    }
}

fn validate_contract(expanded: &Expanded, scenario: &simulation::Scenario, contract: &Contract) -> Result<()> {
    let anchor = expanded.instance.as_of;
    if *contract.period.start() > anchor || *contract.period.end() <= scenario.until {
        return Err(invalid("economic period must cover the initial clock and inclusive simulation horizon"));
    }
    if contract.discounts.is_empty()
        || contract.discounts.len() > MAX_DISCOUNTS
        || contract.payments.len() > MAX_PAYMENTS
        || contract.terms.len() > 256
    {
        return Err(invalid("dispatch economics requires bounded terms, at most 1024 discount knots and 512 payments"));
    }
    if contract.discounts[0].at() != anchor
        || contract.discounts[0].factor() != Rational::ONE
        || contract.discounts.windows(2).any(|pair| pair[0].at() >= pair[1].at())
        || contract.discounts.iter().any(|knot| knot.factor() <= Rational::ZERO)
    {
        return Err(invalid("discount knots must be positive, strictly time ordered and anchored at factor one"));
    }
    let requested: BTreeSet<_> = expanded
        .instance
        .pours
        .iter()
        .flat_map(|pour| pour.loads.iter().map(move |load| LoadKey { pour: pour.id.clone(), load: load.id.clone() }))
        .collect();
    if requested.len() != contract.terms.len() || contract.terms.keys().any(|load| !requested.contains(load)) {
        return Err(invalid("every requested load, including waitlisted work, requires exactly one economic contract"));
    }
    for terms in contract.terms.values() {
        if !contract.period.contains(&terms.promised_by)
            || [
                terms.initial_service_quanta,
                terms.delay_quanta_per_us,
                terms.unserved_quanta,
                terms.cancellation_quanta,
                terms.initial_return_quanta,
                terms.return_quanta_per_yd3,
            ]
            .iter()
            .any(|amount| *amount < Rational::ZERO)
        {
            return Err(invalid("economic terms require an in-period promise and nonnegative exact amounts and rates"));
        }
    }
    let mut cash_ids = BTreeSet::new();
    let mut settlements = BTreeSet::new();
    for payment in &contract.payments {
        if !requested.contains(&payment.load) || payment.at < anchor || payment.quanta < 0 {
            return Err(invalid("payments require known loads, nonnegative actual amounts and nonhistorical dates"));
        }
        if !cash_ids.insert(payment.id) || !settlements.insert((payment.load.clone(), payment.component)) {
            return Err(duplicate(
                "cash identities cannot repeat; each load/component permits only one full settlement",
            ));
        }
    }
    Ok(())
}

struct Derivation<'a> {
    contract: &'a Contract,
    outcomes: BTreeMap<(LoadKey, Component), Outcome>,
    postings: Vec<PostingRecord>,
}

impl Derivation<'_> {
    fn recognize(
        &mut self,
        load: &LoadKey,
        component: Component,
        at: Time,
        value: Rational,
        trigger: Trigger,
        source_event: Option<usize>,
    ) -> Result<()> {
        let key = key(self.contract, load, component)?;
        let exposure = key.id();
        if self.outcomes.contains_key(&(load.clone(), component)) {
            return Err(duplicate("a dispatch component cannot be recognized twice"));
        }
        let event = EconomicEvent::new(
            discount(self.contract, at)?,
            cause(exposure, trigger, at, None),
            ExposureTransition::Recognize { key, value: ExactMoney::from_quanta(value, self.contract.basis.clone()) },
        );
        self.postings.push(PostingRecord { load: load.clone(), component, trigger, source_event, event });
        self.outcomes.insert(
            (load.clone(), component),
            Outcome {
                load: load.clone(),
                component,
                exposure,
                recognized_at: at,
                finalized: false,
                finalized_at: None,
                final_trigger: None,
                source_event: None,
            },
        );
        Ok(())
    }

    fn finalized(&self, load: &LoadKey, component: Component) -> bool {
        self.outcomes.get(&(load.clone(), component)).is_some_and(|outcome| outcome.finalized)
    }

    fn finalize(
        &mut self,
        load: &LoadKey,
        component: Component,
        at: Time,
        value: Rational,
        trigger: Trigger,
        source_event: Option<usize>,
    ) -> Result<()> {
        let index = (load.clone(), component);
        let outcome = self
            .outcomes
            .get(&index)
            .ok_or_else(|| invalid("an actual outcome has no recognized dispatch obligation"))?;
        if outcome.finalized {
            return Err(invalid("a dispatch obligation already has its final contractual outcome"));
        }
        let exposure = outcome.exposure;
        let transition = if value == Rational::ZERO {
            // The explicit zero-final-charge contract extinguishes this obligation regardless of
            // future payment inputs. A later payment cannot resurrect a released identity.
            ExposureTransition::Release { exposure }
        } else {
            ExposureTransition::Remeasure {
                exposure,
                value: ExactMoney::from_quanta(value, self.contract.basis.clone()),
            }
        };
        let event = EconomicEvent::new(discount(self.contract, at)?, cause(exposure, trigger, at, None), transition);
        self.postings.push(PostingRecord { load: load.clone(), component, trigger, source_event, event });
        let outcome = self.outcomes.get_mut(&index).expect("recognized obligation");
        outcome.finalized = true;
        outcome.finalized_at = Some(at);
        outcome.final_trigger = Some(trigger);
        outcome.source_event = source_event;
        Ok(())
    }
}

/// Execute a supplied physical dispatch scenario and derive its exact additive contract lifecycle.
///
/// Service recognition covers every request at the initial decision. Fixed unselected work immediately
/// resolves to its explicit unserved charge. Returned-material recognition requires actual batching.
/// An incomplete execution keeps unresolved service and material obligations; no future physical phase
/// or payment is inferred. Positive finalized charges remain contingent liabilities until separately
/// supplied actual settlement. A final zero charge releases the identity without creating cash.
///
/// Discount knots use exact linear interpolation and must cover the economic horizon. A completed
/// physical run permits supplied payments through `scenario.until`; other stops use `stopped_at`, with
/// payments at an event/work-budget cutoff deferred because that physical tick may be incomplete.
/// All accepted payments follow physical-derived postings at their date. This does not clear retained
/// material custody, establish economic completeness, grant dispatch authority or supply a sealed score.
pub fn run(
    expanded: &Expanded,
    selection: &Selection,
    scenario: &simulation::Scenario,
    contract: &Contract,
) -> Result<Report> {
    validate_contract(expanded, scenario, contract)?;
    let physical = simulation::simulate(expanded, selection, scenario)?;
    derive(scenario, contract, physical)
}

/// Execute explicit ticket checks before deriving consequences from the same physical event tape.
///
/// Missing or unsupported ticket evidence refuses before execution. A failed release or discharge
/// admission does not create a fee for the check itself. The resulting actual `Held` and `Retained`
/// events resolve the existing service and material obligations under their supplied contract.
/// Retained-material recognition still requires batching, and final valuation still requires an
/// actual return. Payments never clear truck custody. The timing-only [`run`] contract is unchanged.
pub fn run_with_tickets(
    expanded: &Expanded,
    selection: &Selection,
    scenario: &simulation::Scenario,
    tickets: &simulation::tickets::TicketSet,
    contract: &Contract,
) -> Result<TicketedReport> {
    validate_contract(expanded, scenario, contract)?;
    let checked = simulation::simulate_with_tickets(expanded, selection, scenario, tickets)?;
    Ok(TicketedReport { economic: derive(scenario, contract, checked.physical)?, checks: checked.checks })
}

fn derive(scenario: &simulation::Scenario, contract: &Contract, physical: simulation::Report) -> Result<Report> {
    let economic_horizon = if physical.stop == Stop::Complete { scenario.until } else { physical.stopped_at };
    let payment_horizon_inclusive = !matches!(physical.stop, Stop::EventLimit | Stop::WorkLimit);
    discount(contract, economic_horizon)?;
    let loads: BTreeMap<_, _> = physical.loads.iter().map(|load| (load.key.clone(), load)).collect();
    let mut derived = Derivation { contract, outcomes: BTreeMap::new(), postings: Vec::new() };
    for (load, terms) in &contract.terms {
        derived.recognize(
            load,
            Component::Service,
            physical.as_of,
            terms.initial_service_quanta,
            Trigger::Accepted,
            None,
        )?;
        if loads[load].planned.is_none() {
            derived.finalize(
                load,
                Component::Service,
                physical.as_of,
                terms.unserved_quanta,
                Trigger::Unselected,
                None,
            )?;
        }
    }
    for (index, event) in physical.events.iter().enumerate() {
        let Some(load) = &event.load else { continue };
        let terms = &contract.terms[load];
        match event.kind {
            EventKind::BatchStarted => derived.recognize(
                load,
                Component::ReturnedMaterial,
                event.at,
                terms.initial_return_quanta,
                Trigger::BatchStarted,
                Some(index),
            )?,
            EventKind::Discharged => {
                let late = (i128::from(event.at.0) - i128::from(terms.promised_by.0)).max(0);
                let charge = terms.delay_quanta_per_us.checked_mul(Rational::integer(late))?;
                derived.finalize(load, Component::Service, event.at, charge, Trigger::Discharged, Some(index))?;
                derived.finalize(
                    load,
                    Component::ReturnedMaterial,
                    event.at,
                    Rational::ZERO,
                    Trigger::Discharged,
                    Some(index),
                )?;
            }
            EventKind::Cancelled | EventKind::Held => {
                let cancellation = event.detail.as_deref() == Some("Cancelled");
                let charge = if cancellation { terms.cancellation_quanta } else { terms.unserved_quanta };
                let trigger = if cancellation { Trigger::Cancelled } else { Trigger::Held };
                if !derived.finalized(load, Component::Service) {
                    derived.finalize(load, Component::Service, event.at, charge, trigger, Some(index))?;
                }
            }
            EventKind::Retained => {
                // A cancellation during batching returns directly to the plant and never emits a
                // per-load Held event. Resolve that service obligation only at its actual outcome.
                if !derived.finalized(load, Component::Service) {
                    let charge = if event.detail.as_deref() == Some("Cancelled") {
                        terms.cancellation_quanta
                    } else {
                        terms.unserved_quanta
                    };
                    derived.finalize(load, Component::Service, event.at, charge, Trigger::Retained, Some(index))?;
                }
                let charge =
                    terms.return_quanta_per_yd3.checked_mul(Rational::integer(i128::from(loads[load].volume_yd3)))?;
                derived.finalize(
                    load,
                    Component::ReturnedMaterial,
                    event.at,
                    charge,
                    Trigger::Retained,
                    Some(index),
                )?;
            }
            _ => {}
        }
    }
    let mut payments = contract.payments.clone();
    payments.sort_by_key(|payment| (payment.at, payment.id));
    let mut applied_payments = Vec::new();
    let mut deferred_payments = Vec::new();
    for payment in payments {
        if payment.at > economic_horizon || (payment.at == economic_horizon && !payment_horizon_inclusive) {
            deferred_payments.push(payment);
            continue;
        }
        let outcome = derived
            .outcomes
            .get(&(payment.load.clone(), payment.component))
            .ok_or_else(|| invalid("an actual payment targets material or service with no recognized obligation"))?;
        if !outcome.finalized || outcome.finalized_at.is_none_or(|at| at > payment.at) {
            return Err(invalid("a full settlement cannot precede its actual final contractual outcome"));
        }
        let exposure = outcome.exposure;
        let dated = discount(contract, payment.at)?;
        let cash = CashFlow::new(
            CashFlowId::new(payment.id),
            payment.class,
            contract.basis.money(payment.quanta),
            dated,
            payment.entity,
            exposure,
        )?;
        let event = EconomicEvent::new(
            dated,
            cause(exposure, Trigger::Payment, payment.at, Some(payment.id)),
            ExposureTransition::Settle { exposure, cash: vec![cash] },
        );
        derived.postings.push(PostingRecord {
            load: payment.load.clone(),
            component: payment.component,
            trigger: Trigger::Payment,
            source_event: None,
            event,
        });
        applied_payments.push(payment);
    }
    // Stable sorting preserves causal order within a physical tick, including zero-duration phases.
    // Actual cash always follows all accepted physical-derived postings at the same date.
    derived.postings.sort_by_key(|record| (record.event.dated().at(), record.trigger == Trigger::Payment));
    let mut book = ExposureBook::new(physical.as_of, contract.basis.clone());
    for record in &derived.postings {
        book.apply(record.event.clone())?;
    }
    Ok(Report {
        physical,
        book,
        outcomes: derived.outcomes.into_values().collect(),
        postings: derived.postings,
        applied_payments,
        deferred_payments,
        economic_horizon,
        payment_horizon_inclusive,
    })
}
