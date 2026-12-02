//! GATE-POST-01, M0 toy leg (plan P4 §27.9, §27.22; IR-14; GPR EM-01, EM-02): the identity and discounting fixtures,
//! run against `fconc_core::econ`'s exposure book.
//!
//! Fuzz. 10⁴ seeded paths for each of the plan's four outcome families (`Requirement`, `ContractEconomic`,
//! `Physical`, `Credit`; P4's `ConsequencePosting`). The kernel has no family field, so each family is a lifecycle
//! profile of this gate's own: its two loss components, how often an exposure settles, is released or is left open,
//! and how many remeasurements and payments it may have. A path holds 2 to 5 exposures over two projects, open at the
//! same time. Each is recognized, remeasured 0 to 4 times, then settled with 1 to 4 payments at seeded dates,
//! released, or left open. Each path seeds its own discount curve: positive, not monotone, with d(anchor) = 1. Every
//! factor is n/10⁶, so this module keeps its books in integers (quanta × n) and its oracle shares no arithmetic with
//! the kernel.
//!
//! Per path, against the oracle:
//! - every valid event is accepted;
//! - each exposure's state and postings (kind, factor, liability before and after, delta, cash PV) and the six PV
//!   totals and undiscounted cash match;
//! - FX-POST-IDENT-01 holds pathwise on the kernel's own postings: recognized + Σ remeasurements + residual equals the
//!   realized cash PV (settled), 0 (released) or the open liability;
//! - a twin book recognizes one exposure later, at its value times d(t₀)/d(t₁) (no new information), and must give
//!   the same totals exactly;
//! - one planted invalid event (16 kinds) must be refused with the code the oracle predicts, leaving the book equal
//!   to its state before the event.
//!
//! Known answers: FX-DISC-01 ($181.8182, never the split convention's $190.9091), recognition on day 0, 182 or 365,
//! direct settlement against the full journal, and FX-POST-IDENT-01's m + (L − m) = L.
//!
//! Not built here: the gate's other legs (BD-025): the per-family, per-stratum calibration report (FX-MON-STRATA-01),
//! the budgeted e-process monitor (FX-MON-DELAY-01, FX-MON-MULTI-01), the truncation detector (PX-GYM-03) and the M1
//! leg on `Micro-Drum-01`. No code for them exists yet.

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::blake3::ContentHash;
use fconc_core::econ::{
    CashClass, CashFlow, CashFlowId, DatedCause, DatedDiscount, EconomicEvent, ExactMoney, ExposureBook, ExposureId,
    ExposureKey, ExposureState, ExposureTransition, LossComponent, MonetaryBasis, PartyOrProject, PostingKind,
};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;

use super::cons_gate::fixed;
use super::units_gate::Rng;
use super::{CheckRun, violation};

const IDENTITY: (&str, &str, i32) = ("GATE-POST-01", "PathIdentityBroken", 8);
const DIFFERS: (&str, &str, i32) = ("GATE-POST-01", "PostingDiffersFromOracle", 8);
const REFUSED: (&str, &str, i32) = ("GATE-POST-01", "ValidEventRefused", 8);
const ACCEPTED: (&str, &str, i32) = ("GATE-POST-01", "InvalidEventAccepted", 8);
const CODE: (&str, &str, i32) = ("GATE-POST-01", "WrongRefusalCode", 8);
const ATOMIC: (&str, &str, i32) = ("GATE-POST-01", "RefusalChangedBook", 8);
const MOVED: (&str, &str, i32) = ("GATE-POST-01", "RecognitionDateChangedTotals", 8);
const KNOWN: (&str, &str, i32) = ("GATE-POST-01", "KnownAnswerMismatch", 8);
// The refusals the kernel must give, compared by number: this gate checks them and emits none of them.
/// ExposureDoubleCounted.
const DOUBLE_COUNTED: u16 = 633;
/// TimeOverflow, the kernel's chronology refusal.
const CHRONOLOGY: u16 = 169;
/// InfeasibleAction.
const INFEASIBLE: u16 = 606;
/// BasisMismatch.
const BASIS: u16 = 161;

/// The pass rule's seeded paths per outcome family.
pub const PATHS: u32 = 10_000;
/// The fixed seed of the fuzz, so a rerun writes the same record.
pub const SEED: u64 = 0x9057_0001_5EED_0001;
/// The code whose behaviour this gate checks; the record lists these files among its inputs.
pub const SOURCES: [&str; 4] = [
    "crates/fconc-core/src/econ.rs",
    "crates/fconc-core/src/money.rs",
    "crates/fconc-core/src/time.rs",
    "crates/fconc-core/src/units/rational.rs",
];

/// Every fuzz discount factor is n/D.
const D: i128 = 1_000_000;
/// Fuzz events fall on days 0..=GRID after the anchor.
const GRID: usize = 40;
const DAY: i64 = 86_400_000_000;
/// The book anchor, 2026-01-01T00:00:00Z.
const ANCHOR: i64 = 1_767_225_600_000_000;
/// Covered periods are 30 days long.
const PERIOD: i64 = 30 * DAY;
/// Monetary quanta per US dollar.
const QPM: i128 = Currency::Usd.quanta_per_major();
/// The six PV totals, in [`Snapshot::totals`] order.
const TOTALS: [&str; 6] =
    ["recognized PV", "remeasurement PV", "release PV", "settlement residual PV", "cash PV", "open liability PV"];

/// The plan's four outcome families (P4 §27.9's `ConsequencePosting`). The kernel has no such field; each is a
/// lifecycle profile of this gate's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Family {
    /// Investigation and remediation after a low break.
    Requirement,
    /// Delay and liquidated damages.
    ContractEconomic,
    /// Warranty and remediation of field performance.
    Physical,
    /// Customer loss and credit loss.
    Credit,
}

const FAMILIES: [Family; 4] = [Family::Requirement, Family::ContractEconomic, Family::Physical, Family::Credit];

/// A family's lifecycle profile: two loss components, outcome weights out of 10 (settle, release, open), the most
/// remeasurements and payments per exposure, and the largest valuation or payment in dollars.
struct Profile {
    components: [LossComponent; 2],
    outcomes: [i128; 3],
    remeasures: i128,
    payments: i128,
    dollars: i128,
}

fn profile(family: Family) -> Profile {
    let (components, outcomes, remeasures, payments, dollars) = match family {
        Family::Requirement => ([LossComponent::Investigation, LossComponent::Remediation], [6, 3, 1], 4, 2, 250_000),
        Family::ContractEconomic => {
            ([LossComponent::Delay, LossComponent::LiquidatedDamages], [7, 1, 2], 3, 4, 500_000)
        }
        Family::Physical => ([LossComponent::Warranty, LossComponent::Remediation], [4, 2, 4], 4, 3, 1_000_000),
        Family::Credit => {
            ([LossComponent::Churn, LossComponent::Other(ContentHash([0xC7; 32]))], [5, 4, 1], 2, 1, 100_000)
        }
    };
    Profile { components, outcomes, remeasures, payments, dollars }
}

fn x<T>(v: fconc_core::units::Result<T>) -> Result<T, String> {
    v.map_err(|e| format!("refused {}: {}", e.code.number(), e.detail))
}

fn r(n: i128, d: i128) -> Result<Rational, String> {
    x(Rational::new(n, d))
}

fn hash(tag: u8, n: u64) -> ContentHash {
    let mut b = [0_u8; 32];
    b[0] = tag;
    b[1..9].copy_from_slice(&n.to_be_bytes());
    ContentHash(b)
}

fn day(d: usize) -> ConcreteTime {
    ConcreteTime::from_micros(ANCHOR + DAY * i64::try_from(d).unwrap_or(0))
}

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

fn money(quanta: Rational) -> ExactMoney {
    ExactMoney::from_quanta(quanta, basis())
}

/// A value in `[lo, hi]`.
fn pick(rng: &mut Rng, lo: usize, hi: usize) -> usize {
    let n = rng.range(i128::try_from(lo).unwrap_or(0), i128::try_from(hi).unwrap_or(0));
    usize::try_from(n).unwrap_or(lo)
}

/// `v` quanta in the oracle's units (quanta × 10⁶), or `None` off that grid.
fn units(v: Rational) -> Option<i128> {
    (D % v.den() == 0).then(|| v.num() * (D / v.den()))
}

// ---------------------------------------------------------------------------------------------------------------
// Paths.

#[derive(Clone, Copy, Debug)]
struct Pay {
    id: u64,
    day: usize,
    quanta: i128,
}

#[derive(Clone, Debug)]
enum Act {
    /// `units` is the anchor PV in oracle units, set by the generator from its own value and factor.
    Recognize {
        quanta: Rational,
        units: i128,
    },
    Remeasure(i128),
    Settle(Vec<Pay>),
    Release,
}

#[derive(Clone, Debug)]
struct Ev {
    day: usize,
    expo: usize,
    step: usize,
    act: Act,
    cause: u64,
    cause_day: usize,
}

#[derive(Clone)]
struct Path {
    curve: Vec<i128>,
    keys: Vec<ExposureKey>,
    ids: Vec<ExposureId>,
    events: Vec<Ev>,
}

fn plan(rng: &mut Rng, family: usize, path: u32) -> Result<Path, String> {
    let prof = profile(FAMILIES[family]);
    let mut curve = vec![D];
    for _ in 0..GRID {
        curve.push(rng.range(D / 2, D + D / 10));
    }
    let subject = hash(0x5B, (u64::try_from(family).unwrap_or(0) << 32) | u64::from(path));
    let most = prof.dollars * QPM;
    let (mut keys, mut ids, mut events) = (Vec::new(), Vec::new(), Vec::new());
    let mut slots: BTreeMap<(usize, i128), i64> = BTreeMap::new();
    let (mut cause, mut cash) = (0_u64, 0_u64);
    for i in 0..pick(rng, 2, 5) {
        // Two exposures with one component and project get disjoint periods; any others overlap in time.
        let (c, project) = (pick(rng, 0, 1), rng.range(0, 1));
        let slot = slots.entry((c, project)).or_insert(0);
        let start = ANCHOR + *slot * PERIOD;
        *slot += 1;
        let party = PartyOrProject::Project(hash(0x50, u64::try_from(project).unwrap_or(0)));
        let (from, to) = (ConcreteTime::from_micros(start), ConcreteTime::from_micros(start + PERIOD));
        let key = x(ExposureKey::new(subject, prof.components[c], from, to, party))?;
        ids.push(key.id());
        keys.push(key);
        let mut d = pick(rng, 0, 15);
        let q0 = rng.range(0, most);
        let mut acts = vec![(d, Act::Recognize { quanta: Rational::integer(q0), units: q0 * curve[d] })];
        for _ in 0..rng.range(0, prof.remeasures) {
            d += pick(rng, 1, 4);
            acts.push((d, Act::Remeasure(rng.range(0, most))));
        }
        let w = rng.range(1, 10);
        if w <= prof.outcomes[0] {
            let close = d + pick(rng, 1, 4);
            let mut pays = Vec::new();
            for _ in 0..rng.range(1, prof.payments) {
                cash += 1;
                pays.push(Pay { id: cash, day: pick(rng, d, close), quanta: rng.range(0, most) });
            }
            acts.push((close, Act::Settle(pays)));
        } else if w <= prof.outcomes[0] + prof.outcomes[1] {
            acts.push((d + pick(rng, 1, 4), Act::Release));
        }
        for (step, (at, act)) in acts.into_iter().enumerate() {
            cause += 1;
            let lag = pick(rng, 0, at.min(3));
            events.push(Ev { day: at, expo: i, step, act, cause, cause_day: at - lag });
        }
    }
    events.sort_by_key(|e| (e.day, e.expo, e.step));
    Ok(Path { curve, keys, ids, events })
}

fn dated(p: &Path, d: usize) -> Result<DatedDiscount, String> {
    x(DatedDiscount::new(day(d), r(p.curve[d], D)?))
}

fn payment(p: &Path, id: u64, d: usize, quanta: i128, owner: ExposureId) -> Result<CashFlow, String> {
    let amount = basis().money(quanta);
    x(CashFlow::new(CashFlowId::new(hash(0xCF, id)), CashClass::Operating, amount, dated(p, d)?, hash(0xE7, 1), owner))
}

fn event(p: &Path, ev: &Ev) -> Result<EconomicEvent, String> {
    let id = p.ids[ev.expo];
    let transition = match &ev.act {
        Act::Recognize { quanta, .. } => {
            ExposureTransition::Recognize { key: p.keys[ev.expo].clone(), value: money(*quanta) }
        }
        Act::Remeasure(q) => ExposureTransition::Remeasure { exposure: id, value: money(Rational::integer(*q)) },
        Act::Release => ExposureTransition::Release { exposure: id },
        Act::Settle(pays) => ExposureTransition::Settle {
            exposure: id,
            cash: pays.iter().map(|pay| payment(p, pay.id, pay.day, pay.quanta, id)).collect::<Result<_, _>>()?,
        },
    };
    Ok(EconomicEvent::new(dated(p, ev.day)?, DatedCause::new(hash(0xCA, ev.cause), day(ev.cause_day)), transition))
}

/// The same path with one exposure recognized later, at its value times d(t₀)/d(t₁): `(path, exposure, t₀, t₁)`.
fn twin(rng: &mut Rng, p: &Path) -> Result<Option<(Path, usize, usize, usize)>, String> {
    let k = p.keys.len();
    let first = pick(rng, 0, k - 1);
    for off in 0..k {
        let i = (first + off) % k;
        let Some(rec) = p.events.iter().position(|e| e.expo == i && e.step == 0) else { continue };
        let from = p.events[rec].day;
        let mut later: Vec<usize> = p.events.iter().filter(|e| e.expo == i && e.step > 0).map(|e| e.day).collect();
        for e in p.events.iter().filter(|e| e.expo == i) {
            if let Act::Settle(pays) = &e.act {
                later.extend(pays.iter().map(|pay| pay.day));
            }
        }
        // The move must not pass the exposure's next valuation, closure or payment.
        let bound = later.into_iter().min().unwrap_or((from + 3).min(GRID));
        let Act::Recognize { quanta, units } = &p.events[rec].act else { continue };
        if bound <= from {
            continue;
        }
        let to = pick(rng, from + 1, bound);
        let mut moved = p.clone();
        moved.events[rec].day = to;
        moved.events[rec].act =
            Act::Recognize { quanta: r(quanta.num() * p.curve[from], quanta.den() * p.curve[to])?, units: *units };
        moved.events.sort_by_key(|e| (e.day, e.expo, e.step));
        return Ok(Some((moved, i, from, to)));
    }
    Ok(None)
}

// ---------------------------------------------------------------------------------------------------------------
// The oracle, in units of 10⁻⁶ quanta.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    kind: PostingKind,
    day: usize,
    before: i128,
    after: i128,
    delta: i128,
    cash: i128,
}

struct Held {
    state: ExposureState,
    valued: usize,
    liability: i128,
    rows: Vec<Row>,
}

#[derive(Default)]
struct Oracle {
    held: BTreeMap<usize, Held>,
    totals: [i128; 6],
    cash: i128,
    last: usize,
    causes: BTreeMap<u64, usize>,
    cash_ids: BTreeSet<u64>,
}

impl Oracle {
    fn apply(&mut self, p: &Path, ev: &Ev) {
        let held = self.held.entry(ev.expo).or_insert(Held {
            state: ExposureState::Open,
            valued: ev.day,
            liability: 0,
            rows: Vec::new(),
        });
        let before = held.liability;
        let (kind, after, cash, slot) = match &ev.act {
            Act::Recognize { units, .. } => (PostingKind::Recognize, *units, 0, 0),
            Act::Remeasure(q) => (PostingKind::Remeasure, q * p.curve[ev.day], 0, 1),
            Act::Release => {
                held.state = ExposureState::Released;
                (PostingKind::Release, 0, 0, 2)
            }
            Act::Settle(pays) => {
                held.state = ExposureState::Settled;
                let mut pv = 0;
                for pay in pays {
                    pv += pay.quanta * p.curve[pay.day];
                    self.cash += pay.quanta;
                    self.cash_ids.insert(pay.id);
                }
                (PostingKind::Settle, 0, pv, 3)
            }
        };
        // A settlement posts its actual cash PV less the liability it reverses; every other posting, the change.
        let delta = if kind == PostingKind::Settle { cash - before } else { after - before };
        self.totals[slot] += delta;
        self.totals[4] += cash;
        self.totals[5] += after - before;
        held.liability = after;
        held.valued = ev.day;
        held.rows.push(Row { kind, day: ev.day, before, after, delta, cash });
        self.last = ev.day;
        self.causes.insert(ev.cause, ev.cause_day);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Reading a book back.

/// One posting as the gate reads it: kind, discount factor, liability before and after, delta and cash PV, each in
/// exact monetary quanta at the anchor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posted {
    /// Which transition made it.
    pub kind: PostingKind,
    /// d(t) of the transition.
    pub factor: Rational,
    /// Liability PV before.
    pub before: Rational,
    /// Liability PV after.
    pub after: Rational,
    /// Recognized PV, remeasurement or release delta, or settlement residual.
    pub delta: Rational,
    /// Actual cash PV attached.
    pub cash: Rational,
}

/// A book as the gate reads it: each exposure's state and postings; the six PV totals in quanta (recognized,
/// remeasurement, release, settlement residual, cash PV, open liability); and undiscounted cash in quanta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    /// State and postings per exposure.
    pub exposures: BTreeMap<ExposureId, (ExposureState, Vec<Posted>)>,
    /// The six PV totals.
    pub totals: [Rational; 6],
    /// Undiscounted actual cash.
    pub cash: i128,
}

/// Reads a book through its public accessors.
#[must_use]
pub fn snapshot(book: &ExposureBook) -> Snapshot {
    let posted = |p: &fconc_core::econ::Posting| Posted {
        kind: p.kind(),
        factor: p.dated().factor(),
        before: p.liability_before_pv().quanta(),
        after: p.liability_after_pv().quanta(),
        delta: p.delta_pv().quanta(),
        cash: p.cash_pv().quanta(),
    };
    let exposures = book.exposures().map(|e| (e.id(), (e.state(), e.history().iter().map(posted).collect()))).collect();
    let t = book.totals();
    let totals = [
        t.recognized_pv().quanta(),
        t.remeasurement_pv().quanta(),
        t.release_pv().quanta(),
        t.settlement_residual_pv().quanta(),
        t.cash_pv().quanta(),
        t.open_liability_pv().quanta(),
    ];
    Snapshot { exposures, totals, cash: t.cash().quanta() }
}

fn compare(o: &Oracle, p: &Path, s: &Snapshot) -> Option<String> {
    if s.exposures.len() != o.held.len() {
        return Some(format!("{} exposures in the book, {} in the oracle", s.exposures.len(), o.held.len()));
    }
    for (i, held) in &o.held {
        let Some((state, rows)) = s.exposures.get(&p.ids[*i]) else {
            return Some(format!("exposure {i} is not in the book"));
        };
        if *state != held.state {
            return Some(format!("exposure {i} is {state:?}; the oracle says {:?}", held.state));
        }
        if rows.len() != held.rows.len() {
            return Some(format!("exposure {i} has {} postings; the oracle has {}", rows.len(), held.rows.len()));
        }
        for (k, (got, want)) in rows.iter().zip(&held.rows).enumerate() {
            let same = got.kind == want.kind
                && got.factor.num() * D == got.factor.den() * p.curve[want.day]
                && [got.before, got.after, got.delta, got.cash].map(units)
                    == [want.before, want.after, want.delta, want.cash].map(Some);
            if !same {
                return Some(format!(
                    "exposure {i} posting {k}: the book has {got:?}; the oracle has {want:?} in 10⁻⁶ quanta, \
                     factor {}/10⁶",
                    p.curve[want.day]
                ));
            }
        }
    }
    for (k, name) in TOTALS.iter().enumerate() {
        if units(s.totals[k]) != Some(o.totals[k]) {
            return Some(format!("{name}: the book has {:?} quanta; the oracle {}·10⁻⁶", s.totals[k], o.totals[k]));
        }
    }
    (s.cash != o.cash).then(|| format!("cash: the book has {} quanta; the oracle {}", s.cash, o.cash))
}

/// FX-POST-IDENT-01 on the kernel's own postings, summed in integers: per exposure, Σ deltas equals the realized cash
/// PV (settled), 0 (released) or the open liability; for the book, the four posting terms equal cash PV plus open
/// liability.
fn identity(p: &Path, s: &Snapshot) -> Option<String> {
    for (id, (state, rows)) in &s.exposures {
        let name = p
            .ids
            .iter()
            .position(|i| i == id)
            .map_or_else(|| "an unknown exposure".to_owned(), |i| format!("exposure {i}"));
        let Some(all) =
            rows.iter().map(|r| Some([units(r.delta)?, units(r.cash)?, units(r.after)?])).collect::<Option<Vec<_>>>()
        else {
            return Some(format!("{name}: a posting is off the 10⁻⁶-quantum grid"));
        };
        let posted: i128 = all.iter().map(|a| a[0]).sum();
        let realized: i128 = all.iter().map(|a| a[1]).sum();
        let want = match state {
            ExposureState::Settled => realized,
            ExposureState::Released => 0,
            ExposureState::Open => all.last().map_or(0, |a| a[2]),
        };
        if posted != want {
            return Some(format!(
                "{name} ({state:?}): recognized + remeasurements + residual = {posted}, but the outcome is {want} \
                 (10⁻⁶ quanta)"
            ));
        }
    }
    let Some(t) = s.totals.iter().map(|v| units(*v)).collect::<Option<Vec<_>>>() else {
        return Some("a total is off the 10⁻⁶-quantum grid".to_owned());
    };
    (t[0] + t[1] + t[2] + t[3] != t[4] + t[5]).then(|| {
        format!(
            "the posted terms sum to {}, but cash PV + open liability is {}",
            t[0] + t[1] + t[2] + t[3],
            t[4] + t[5]
        )
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Planted invalid events.

/// The planted invalid events, each breaking one rule of the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Plant {
    Overlap,
    SettleClosed,
    CashReused,
    CashTwice,
    ForeignCash,
    PaidAfterClose,
    PaidBeforeValuation,
    Backdated,
    FutureCause,
    CauseRedated,
    NegativeValue,
    FactorConflict,
    ClosedRemeasure,
    EmptySettle,
    UnknownExposure,
    OtherCurrency,
}

/// One invalid event for the book's state in `o`, and the refusal it must get.
fn plant(rng: &mut Rng, p: &Path, o: &Oracle) -> Result<(Plant, EconomicEvent, u16), String> {
    let last = o.last;
    let open: Vec<usize> = o.held.iter().filter(|(_, h)| h.state == ExposureState::Open).map(|(i, _)| *i).collect();
    let closed: Vec<usize> = o.held.iter().filter(|(_, h)| h.state != ExposureState::Open).map(|(i, _)| *i).collect();
    let held: Vec<usize> = o.held.keys().copied().collect();
    let valued: Vec<usize> = open.iter().copied().filter(|i| o.held[i].valued > 0).collect();
    let causes: Vec<(u64, usize)> = o.causes.iter().filter(|(_, d)| **d > 0).map(|(c, d)| (*c, *d)).collect();
    let mut kinds = vec![Plant::UnknownExposure];
    if !held.is_empty() {
        kinds.push(Plant::Overlap);
    }
    if !closed.is_empty() {
        kinds.extend([Plant::SettleClosed, Plant::ClosedRemeasure]);
    }
    if !open.is_empty() {
        kinds.extend([Plant::CashTwice, Plant::NegativeValue, Plant::FactorConflict, Plant::EmptySettle]);
        kinds.push(Plant::OtherCurrency);
        if !o.cash_ids.is_empty() {
            kinds.push(Plant::CashReused);
        }
        if held.len() >= 2 {
            kinds.push(Plant::ForeignCash);
        }
        if last < GRID {
            kinds.extend([Plant::PaidAfterClose, Plant::FutureCause]);
        }
        if !valued.is_empty() {
            kinds.push(Plant::PaidBeforeValuation);
        }
        if last > 0 {
            kinds.push(Plant::Backdated);
        }
        if !causes.is_empty() {
            kinds.push(Plant::CauseRedated);
        }
    }
    let kind = kinds[pick(rng, 0, kinds.len() - 1)];
    let one = |v: &[usize], rng: &mut Rng| v[pick(rng, 0, v.len() - 1)];
    let here = dated(p, last)?;
    let cause = DatedCause::new(hash(0xCB, 0), day(last));
    // A cash identity no path uses.
    let fresh = u64::MAX;
    let remeasure = |i: usize| ExposureTransition::Remeasure { exposure: p.ids[i], value: money(Rational::ONE) };
    let settle = |i: usize, cash: Vec<CashFlow>| ExposureTransition::Settle { exposure: p.ids[i], cash };
    let (event, code) = match kind {
        Plant::Overlap => {
            let k = &p.keys[one(&held, rng)];
            let (s, e) = (k.period().start().micros(), k.period().end().micros());
            let shifted = (ConcreteTime::from_micros(s + 1), ConcreteTime::from_micros(e + 1));
            let key = x(ExposureKey::new(k.subject(), k.component(), shifted.0, shifted.1, k.party()))?;
            let t = ExposureTransition::Recognize { key, value: money(Rational::ONE) };
            (EconomicEvent::new(here, cause, t), DOUBLE_COUNTED)
        }
        Plant::SettleClosed => {
            let i = one(&closed, rng);
            (EconomicEvent::new(here, cause, settle(i, vec![payment(p, fresh, last, 1, p.ids[i])?])), DOUBLE_COUNTED)
        }
        Plant::CashReused => {
            let i = one(&open, rng);
            let used: Vec<u64> = o.cash_ids.iter().copied().collect();
            let id = used[pick(rng, 0, used.len() - 1)];
            (EconomicEvent::new(here, cause, settle(i, vec![payment(p, id, last, 1, p.ids[i])?])), DOUBLE_COUNTED)
        }
        Plant::CashTwice => {
            let i = one(&open, rng);
            let pay = payment(p, fresh, last, 1, p.ids[i])?;
            (EconomicEvent::new(here, cause, settle(i, vec![pay.clone(), pay])), DOUBLE_COUNTED)
        }
        Plant::ForeignCash => {
            let i = one(&open, rng);
            let others: Vec<usize> = held.iter().copied().filter(|j| *j != i).collect();
            let owner = p.ids[one(&others, rng)];
            (EconomicEvent::new(here, cause, settle(i, vec![payment(p, fresh, last, 1, owner)?])), DOUBLE_COUNTED)
        }
        Plant::PaidAfterClose => {
            let i = one(&open, rng);
            (EconomicEvent::new(here, cause, settle(i, vec![payment(p, fresh, last + 1, 1, p.ids[i])?])), CHRONOLOGY)
        }
        Plant::PaidBeforeValuation => {
            let i = one(&valued, rng);
            let before = payment(p, fresh, o.held[&i].valued - 1, 1, p.ids[i])?;
            (EconomicEvent::new(here, cause, settle(i, vec![before])), CHRONOLOGY)
        }
        Plant::Backdated => {
            let i = one(&open, rng);
            let earlier = DatedCause::new(hash(0xCB, 0), day(last - 1));
            (EconomicEvent::new(dated(p, last - 1)?, earlier, remeasure(i)), CHRONOLOGY)
        }
        Plant::FutureCause => {
            let i = one(&open, rng);
            (EconomicEvent::new(here, DatedCause::new(hash(0xCB, 0), day(last + 1)), remeasure(i)), INFEASIBLE)
        }
        Plant::CauseRedated => {
            let i = one(&open, rng);
            let (c, d) = causes[pick(rng, 0, causes.len() - 1)];
            (EconomicEvent::new(here, DatedCause::new(hash(0xCA, c), day(d - 1)), remeasure(i)), INFEASIBLE)
        }
        Plant::NegativeValue => {
            let i = one(&open, rng);
            let value = money(Rational::integer(-1 - rng.range(0, QPM)));
            (EconomicEvent::new(here, cause, ExposureTransition::Remeasure { exposure: p.ids[i], value }), INFEASIBLE)
        }
        Plant::FactorConflict => {
            let i = one(&open, rng);
            let other = x(DatedDiscount::new(day(last), r(p.curve[last] + 1, D)?))?;
            (EconomicEvent::new(other, cause, remeasure(i)), BASIS)
        }
        Plant::ClosedRemeasure => {
            let i = one(&closed, rng);
            let t =
                if rng.range(0, 1) == 0 { remeasure(i) } else { ExposureTransition::Release { exposure: p.ids[i] } };
            (EconomicEvent::new(here, cause, t), INFEASIBLE)
        }
        Plant::EmptySettle => (EconomicEvent::new(here, cause, settle(one(&open, rng), Vec::new())), INFEASIBLE),
        Plant::UnknownExposure => {
            let (from, to) = (ConcreteTime::from_micros(ANCHOR), ConcreteTime::from_micros(ANCHOR + PERIOD));
            let party = PartyOrProject::Project(hash(0x50, 9));
            let stranger = x(ExposureKey::new(hash(0xEE, 0), LossComponent::Investigation, from, to, party))?.id();
            let t = ExposureTransition::Remeasure { exposure: stranger, value: money(Rational::ONE) };
            (EconomicEvent::new(here, cause, t), INFEASIBLE)
        }
        Plant::OtherCurrency => {
            let i = one(&open, rng);
            let euros = MonetaryBasis::new(Currency::Eur, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered);
            let value = ExactMoney::from_quanta(Rational::ONE, euros);
            (EconomicEvent::new(here, cause, ExposureTransition::Remeasure { exposure: p.ids[i], value }), BASIS)
        }
    };
    Ok((kind, event, code))
}

// ---------------------------------------------------------------------------------------------------------------
// The fuzz.

/// How the fuzz applies an event: `ExposureBook::apply` in the gate, a sabotaged book in a planted record.
pub type Apply<'a> = &'a (dyn Fn(&mut ExposureBook, EconomicEvent) -> fconc_core::units::Result<ExposureId> + Sync);
/// How the gate reads a book back: [`snapshot`] in the gate, a sabotaged reading in a planted record.
pub type Read<'a> = &'a (dyn Fn(&ExposureBook) -> Snapshot + Sync);

#[derive(Default)]
struct Tally {
    paths: u64,
    /// Settled, released, open.
    outcomes: [u64; 3],
    events: u64,
    remeasures: u64,
    payments: u64,
    twins: u64,
    unmoved: u64,
    /// Planted, refused with the expected code.
    plants: BTreeMap<Plant, [u64; 2]>,
    problems: Vec<((&'static str, &'static str, i32), String)>,
    counts: BTreeMap<&'static str, u64>,
}

impl Tally {
    fn problem(&mut self, kind: (&'static str, &'static str, i32), detail: String) {
        let n = self.counts.entry(kind.1).or_default();
        *n += 1;
        if *n <= 5 {
            self.problems.push((kind, detail));
        }
    }

    fn add(&mut self, t: Tally) {
        self.paths += t.paths;
        for (sum, n) in self.outcomes.iter_mut().zip(t.outcomes) {
            *sum += n;
        }
        self.events += t.events;
        self.remeasures += t.remeasures;
        self.payments += t.payments;
        self.twins += t.twins;
        self.unmoved += t.unmoved;
        for (kind, row) in t.plants {
            let sum = self.plants.entry(kind).or_default();
            sum[0] += row[0];
            sum[1] += row[1];
        }
        for (kind, detail) in t.problems {
            if self.problems.iter().filter(|(k, _)| k.1 == kind.1).count() < 5 {
                self.problems.push((kind, detail));
            }
        }
        for (name, n) in t.counts {
            *self.counts.entry(name).or_default() += n;
        }
    }
}

/// Applies every event of `p` to a fresh book; `None` once a valid event is refused (the problem is recorded).
fn replay(p: &Path, apply: Apply<'_>, t: &mut Tally, at: &str) -> Result<Option<(ExposureBook, Oracle)>, String> {
    let mut book = ExposureBook::new(day(0), basis());
    let mut o = Oracle::default();
    for (k, ev) in p.events.iter().enumerate() {
        if let Err(e) = apply(&mut book, event(p, ev)?) {
            let detail = format!("{at}: event {k} ({:?}) refused {}: {}", ev.act, e.code.number(), e.detail);
            t.problem(REFUSED, detail);
            return Ok(None);
        }
        o.apply(p, ev);
    }
    Ok(Some((book, o)))
}

fn family_run(seed: u64, family: usize, paths: u32, apply: Apply<'_>, read: Read<'_>) -> Result<Tally, String> {
    let name = FAMILIES[family];
    let mut rng = Rng(seed);
    let mut t = Tally::default();
    for path in 0..paths {
        let p = plan(&mut rng, family, path)?;
        let at = format!("{name:?} path {path}");
        t.paths += 1;
        // The planted event goes in before event `cut`, against the state the earlier events left.
        let cut = pick(&mut rng, 0, p.events.len());
        let mut book = ExposureBook::new(day(0), basis());
        let mut o = Oracle::default();
        let mut whole = true;
        for k in 0..=p.events.len() {
            if k == cut {
                let (kind, ev, code) = plant(&mut rng, &p, &o)?;
                let before = book.clone();
                let got = apply(&mut book, ev);
                let right = matches!(&got, Err(e) if e.code.number() == code);
                let row = t.plants.entry(kind).or_default();
                row[0] += 1;
                row[1] += u64::from(right);
                match got {
                    Ok(_) => t.problem(ACCEPTED, format!("{at}: a planted {kind:?} event was accepted")),
                    Err(e) if !right => t.problem(
                        CODE,
                        format!(
                            "{at}: a planted {kind:?} event was refused {} ({}), not {code}",
                            e.code.number(),
                            e.detail
                        ),
                    ),
                    Err(_) => {}
                }
                if book != before {
                    t.problem(ATOMIC, format!("{at}: a planted {kind:?} event changed the book"));
                    book = before;
                }
            }
            let Some(ev) = p.events.get(k) else { break };
            if let Err(e) = apply(&mut book, event(&p, ev)?) {
                let detail = format!("{at}: event {k} ({:?}) refused {}: {}", ev.act, e.code.number(), e.detail);
                t.problem(REFUSED, detail);
                whole = false;
                break;
            }
            o.apply(&p, ev);
        }
        if !whole {
            continue;
        }
        t.events += p.events.len() as u64;
        for e in &p.events {
            match &e.act {
                Act::Remeasure(_) => t.remeasures += 1,
                Act::Settle(pays) => t.payments += pays.len() as u64,
                _ => {}
            }
        }
        for held in o.held.values() {
            t.outcomes[match held.state {
                ExposureState::Settled => 0,
                ExposureState::Released => 1,
                ExposureState::Open => 2,
            }] += 1;
        }
        let s = read(&book);
        if let Some(why) = compare(&o, &p, &s) {
            t.problem(DIFFERS, format!("{at}: {why}"));
        }
        if let Some(why) = identity(&p, &s) {
            t.problem(IDENTITY, format!("{at}: {why}"));
        }
        let Some((moved, i, from, to)) = twin(&mut rng, &p)? else {
            t.unmoved += 1;
            continue;
        };
        t.twins += 1;
        let at = format!("{at}, exposure {i} recognized on day {to} instead of {from}");
        let Some((book2, o2)) = replay(&moved, apply, &mut t, &at)? else { continue };
        let s2 = read(&book2);
        if let Some(why) = compare(&o2, &moved, &s2) {
            t.problem(DIFFERS, format!("{at}: {why}"));
        }
        if s2.totals != s.totals || s2.cash != s.cash {
            t.problem(MOVED, format!("{at}: totals {:?} became {:?}", s.totals, s2.totals));
        }
    }
    Ok(t)
}

/// One thread per family, each with its own SplitMix stream, so the record does not depend on the core count.
fn fuzz(seed: u64, paths: u32, apply: Apply<'_>, read: Read<'_>) -> Result<Vec<(Family, Tally)>, String> {
    let runs: Vec<Result<Tally, String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..FAMILIES.len())
            .map(|f| {
                let s = Rng(seed ^ u64::try_from(f).unwrap_or(0).wrapping_mul(0xD1B5_4A32_D192_ED03)).next_u64();
                scope.spawn(move || family_run(s, f, paths, apply, read))
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("a fuzz thread panicked".to_owned()))).collect()
    });
    FAMILIES.iter().copied().zip(runs).map(|(f, run)| run.map(|t| (f, t))).collect()
}

// ---------------------------------------------------------------------------------------------------------------
// Known answers.

enum Step {
    Recognize(Rational),
    Remeasure(Rational),
    /// Payments as `(day, factor, quanta)`.
    Settle(Vec<(i64, Rational, i128)>),
}

fn on(d: i64) -> ConcreteTime {
    ConcreteTime::from_micros(ANCHOR + d * DAY)
}

/// One exposure's journal, each step `(day, factor, step)`, read back after the last step.
fn journal(apply: Apply<'_>, read: Read<'_>, steps: Vec<(i64, Rational, Step)>) -> Result<Snapshot, String> {
    let party = PartyOrProject::Project(hash(0x50, 7));
    let key = x(ExposureKey::new(hash(0x4B, 1), LossComponent::Remediation, on(0), on(365), party))?;
    let id = key.id();
    let mut book = ExposureBook::new(on(0), basis());
    for (n, (d, factor, step)) in (0_u64..).zip(steps) {
        let t = match step {
            Step::Recognize(q) => ExposureTransition::Recognize { key: key.clone(), value: money(q) },
            Step::Remeasure(q) => ExposureTransition::Remeasure { exposure: id, value: money(q) },
            Step::Settle(pays) => {
                let mut cash = Vec::new();
                for (k, (pd, pf, q)) in (0_u64..).zip(pays) {
                    let paid = x(DatedDiscount::new(on(pd), pf))?;
                    let flow = CashFlow::new(
                        CashFlowId::new(hash(0x4D, k)),
                        CashClass::Operating,
                        basis().money(q),
                        paid,
                        hash(0xE7, 1),
                        id,
                    );
                    cash.push(x(flow)?);
                }
                ExposureTransition::Settle { exposure: id, cash }
            }
        };
        let event = EconomicEvent::new(x(DatedDiscount::new(on(d), factor))?, DatedCause::new(hash(0x4C, n), on(d)), t);
        x(apply(&mut book, event))?;
    }
    Ok(read(&book))
}

fn dollars(q: Rational) -> Result<Rational, String> {
    x(q.checked_div(Rational::integer(QPM)))
}

/// The four posting terms in dollars: the NPV the book has booked.
fn npv(s: &Snapshot) -> Result<Rational, String> {
    let mut sum = Rational::ZERO;
    for v in &s.totals[..4] {
        sum = x(sum.checked_add(*v))?;
    }
    dollars(sum)
}

/// FX-DISC-01 and its recognition-date and journal variants, and FX-POST-IDENT-01.
fn known(apply: Apply<'_>, read: Read<'_>, lines: &mut Vec<String>) -> Result<(), String> {
    let usd = |m: i128| Rational::integer(m * QPM);
    let (one, year) = (Rational::ONE, r(10, 11)?);
    // 1/√1.1 to six places: d(½) is any positive factor here, and the NPV must not depend on it.
    let half = r(953_463, 1_000_000)?;
    let want = r(2000, 11)?;
    let pay = |q: i128| Step::Settle(vec![(365, year, q * QPM)]);

    let s = journal(apply, read, vec![(0, one, Step::Recognize(usd(100))), (365, year, pay(200))])?;
    let got = npv(&s)?;
    let split = r(2100, 11)?;
    let (rec, residual, cash_pv) = (dollars(s.totals[0])?, dollars(s.totals[3])?, dollars(s.totals[4])?);
    if got != want || rec != Rational::integer(100) || residual != r(900, 11)? || cash_pv != want || s.cash != 200 * QPM
    {
        return Err(format!(
            "FX-DISC-01: NPV ${} (recognized {}, residual {}, cash PV {}, cash {} quanta), want $181.8182 = 2000/11",
            fixed(got, 4),
            fixed(rec, 4),
            fixed(residual, 4),
            fixed(cash_pv, 4),
            s.cash
        ));
    }
    let gap = x(split.checked_sub(got))?;
    lines.push(format!(
        "FX-DISC-01: $100 recognized now and $200 paid in one year at 10% book NPV ${} = recognized ${} + \
         settlement residual ${}, equal to the cash PV; cash $200 undiscounted, its PV kept as {}/{} quanta (off the \
         cash lattice); the split convention 100 + 100/1.1 would give ${}, ${} too much ([d(t₀) − d(t₁)]·m)",
        fixed(got, 4),
        fixed(rec, 4),
        fixed(residual, 4),
        s.totals[4].num(),
        s.totals[4].den(),
        fixed(split, 4),
        fixed(gap, 4)
    ));

    let mut each = Vec::new();
    for (d, factor) in [(0, one), (182, half), (365, year)] {
        // No new information: the value recognized on day d is $100 carried to d, 100·d(0)/d(t).
        let value = x(usd(100).checked_div(factor))?;
        let s = journal(apply, read, vec![(d, factor, Step::Recognize(value)), (365, year, pay(200))])?;
        each.push(npv(&s)?);
    }
    if each.iter().any(|v| *v != want) {
        let shown: Vec<String> = each.iter().map(|v| fixed(*v, 4)).collect();
        return Err(format!("FX-DISC-01: recognized on day 0, 182 and 365 the NPV is {shown:?}, want 181.8182 each"));
    }
    lines.push(format!(
        "FX-DISC-01, recognition date: $100 recognized on day 0, 182 (d = 0.953463, 1/√1.1 to six places) or 365 at \
         its value carried to that day, then $200 paid on day 365: NPV ${} each time",
        fixed(want, 4)
    ));

    let direct = journal(apply, read, vec![(365, year, Step::Recognize(usd(200))), (365, year, pay(200))])?;
    let full = journal(
        apply,
        read,
        vec![(0, one, Step::Recognize(usd(100))), (182, half, Step::Remeasure(usd(150))), (365, year, pay(200))],
    )?;
    let (a, b) = (npv(&direct)?, npv(&full)?);
    if a != want || b != want || direct.totals[4] != full.totals[4] {
        return Err(format!("FX-DISC-01: direct settlement ${}, full journal ${}", fixed(a, 4), fixed(b, 4)));
    }
    lines.push(format!(
        "FX-DISC-01, journal: settling $200 directly on day 365 and the full journal ($100 on day 0, $150 on day 182, \
         $200 paid on day 365) both book ${} with the same cash PV",
        fixed(a, 4)
    ));

    let s = journal(
        apply,
        read,
        vec![
            (0, one, Step::Recognize(usd(100))),
            (10, one, Step::Remeasure(usd(160))),
            (20, one, Step::Settle(vec![(20, one, 200 * QPM)])),
        ],
    )?;
    let terms = [dollars(s.totals[0])?, dollars(s.totals[1])?, dollars(s.totals[3])?];
    if terms != [100, 60, 40].map(Rational::integer) || npv(&s)? != Rational::integer(200) || s.cash != 200 * QPM {
        let shown: Vec<String> = terms.iter().map(|v| fixed(*v, 4)).collect();
        return Err(format!("FX-POST-IDENT-01: posted {shown:?}, want [100, 60, 40] summing to the realized 200"));
    }
    lines.push(
        "FX-POST-IDENT-01: posting $100, remeasuring to $160 and settling for $200 at d = 1 posts 100 + 60 + 40 = 200, \
         the realized loss: m + (L − m) = L, so the settled score has the realized distribution"
            .to_owned(),
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------
// The gate.

/// Runs the M0 toy leg: `paths` seeded paths per outcome family, then the known answers.
#[must_use]
pub fn check_post(seed: u64, paths: u32) -> CheckRun {
    check_post_with(seed, paths, &|book, e| book.apply(e), &snapshot)
}

/// [`check_post`] with events applied by `apply` and books read back by `read`, in the fuzz and the known answers.
#[must_use]
pub fn check_post_with(seed: u64, paths: u32, apply: Apply<'_>, read: Read<'_>) -> CheckRun {
    let mut run = CheckRun::default();
    run.steps.push((
        "fuzz".to_owned(),
        format!("{paths} seeded paths per outcome family against fconc_core::econ::ExposureBook"),
    ));
    match fuzz(seed, paths, apply, read) {
        Err(e) => run.violations.push(violation(KNOWN, format!("the fuzz could not run: {e}"))),
        Ok(families) => {
            let mut all = Tally::default();
            let mut per = Vec::new();
            for (family, t) in families {
                per.push((
                    format!("fuzz {family:?}"),
                    format!(
                        "{family:?}: {} paths, {} exposures ({} settled, {} released, {} open), {} events",
                        t.paths,
                        t.outcomes.iter().sum::<u64>(),
                        t.outcomes[0],
                        t.outcomes[1],
                        t.outcomes[2],
                        t.events
                    ),
                ));
                all.add(t);
            }
            let n = |name: &str| all.counts.get(name).copied().unwrap_or(0);
            run.arith.push((
                "fuzz".to_owned(),
                format!(
                    "{} families × {paths} paths, seed {seed:#018x}: {} exposures ({} settled, {} released, {} open), \
                     {} events, {} remeasurements, {} payments; valid events refused {}, postings or totals differing \
                     from the oracle {}, pathwise identity breaks {}; pass rule: all 0",
                    FAMILIES.len(),
                    all.outcomes.iter().sum::<u64>(),
                    all.outcomes[0],
                    all.outcomes[1],
                    all.outcomes[2],
                    all.events,
                    all.remeasures,
                    all.payments,
                    n(REFUSED.1),
                    n(DIFFERS.1),
                    n(IDENTITY.1)
                ),
            ));
            run.arith.push((
                "fuzz twins".to_owned(),
                format!(
                    "{} paths rerun with one exposure recognized later at its value carried by d(t₀)/d(t₁); totals \
                     changed {}; {} paths had no later day to move to; pass rule: 0",
                    all.twins,
                    n(MOVED.1),
                    all.unmoved
                ),
            ));
            let planted: u64 = all.plants.values().map(|r| r[0]).sum();
            run.arith.push((
                "fuzz planted".to_owned(),
                format!(
                    "{planted} planted invalid events of {} kinds: accepted {}, refused with another code {}, book \
                     changed {}; pass rule: all 0",
                    all.plants.len(),
                    n(ACCEPTED.1),
                    n(CODE.1),
                    n(ATOMIC.1)
                ),
            ));
            for (kind, row) in &all.plants {
                run.arith.push((
                    format!("planted {kind:?}"),
                    format!("{kind:?}: {} planted, {} refused as expected", row[0], row[1]),
                ));
            }
            run.arith.extend(per);
            for (kind, detail) in all.problems {
                run.violations.push(violation(kind, detail));
            }
            for (name, n) in &all.counts {
                if *n > 5 {
                    run.arith.push((format!("fuzz problems {name}"), format!("{n} in all (first 5 listed)")));
                }
            }
        }
    }
    let mut lines = Vec::new();
    if let Err(e) = known(apply, read, &mut lines) {
        run.violations.push(violation(KNOWN, e));
    }
    run.steps.push(("known answers".to_owned(), format!("{} fixture lines", lines.len())));
    for (i, line) in lines.into_iter().enumerate() {
        run.arith.push((format!("known {}", i + 1), line));
    }
    run.arith.push((
        "not built".to_owned(),
        "GATE-POST-01's other legs (BD-025): the per-family, per-stratum calibration report (FX-MON-STRATA-01), the \
         budgeted e-process monitor (FX-MON-DELAY-01, FX-MON-MULTI-01), the truncation detector (PX-GYM-03) and the \
         M1 leg on Micro-Drum-01; the kernel has no outcome-family field, so the families are this gate's profiles"
            .to_owned(),
    ));
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oracle_and_the_book_agree_on_a_short_fuzz() {
        let families = fuzz(SEED, 250, &|book, e| book.apply(e), &snapshot).unwrap();
        let mut all = Tally::default();
        for (_, t) in families {
            all.add(t);
        }
        assert!(all.problems.is_empty(), "{:?}", all.problems);
        assert!(all.twins > 900 && all.outcomes.iter().all(|n| *n > 100), "{} {:?}", all.twins, all.outcomes);
        assert_eq!(all.plants.len(), 16, "{:?}", all.plants);
        assert!(all.plants.values().all(|r| r[0] == r[1]), "{:?}", all.plants);
    }

    #[test]
    fn a_split_convention_reading_breaks_the_identity() {
        let p = plan(&mut Rng(SEED), 0, 0).unwrap();
        let (book, _) = replay(&p, &|b, e| b.apply(e), &mut Tally::default(), "path").unwrap().unwrap();
        let mut s = snapshot(&book);
        assert!(identity(&p, &s).is_none());
        let settled = s.exposures.values_mut().find(|(state, _)| *state == ExposureState::Settled);
        if let Some((_, rows)) = settled {
            let last = rows.last_mut().unwrap();
            last.delta = last.delta.checked_add(Rational::ONE).unwrap();
            assert!(identity(&p, &s).is_some());
        }
    }
}
