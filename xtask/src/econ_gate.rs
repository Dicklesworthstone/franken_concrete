//! GATE-ECON-01, M0 toy (plan P4 §27.9, §27.22, ADR-GYM-22; IR-14; GPR EM-19): the FX-ECON boundary fixtures on
//! `fconc_core::boundary`.
//!
//! One discount curve throughout: d = 1 at the anchor (2026-01-01, day 0), 4/5 at day 180 and 3/4 at the horizon
//! (day 365). Amounts are exact dollars. The expected values below were worked by hand from the plan's definitions,
//! not read back from the module.
//!
//! The base group (entities A and B): an owner puts in $100,000 on day 0; A buys 100 t of cement for $20,000 on day 0;
//! on day 180 A sells 60 t for $30,000 and pays $2,000 of (unlevered) tax, and B spends $10,000 of capex; on day 365
//! A distributes $40,000. Cement's continuation value is $200/t, so 40 t remain worth $8,000 at the horizon. Both
//! views give $400: −20,000 + 24,000 − 8,000 − 1,600 + 6,000.
//!
//! - FX-ECON-BORROW-01: the base plus $50,000 drawn on day 0, repaid on day 180 with $12,500 interest (on the curve:
//!   62,500 × 4/5 = 50,000) and a $500 fee: each view moves by exactly −$500.
//! - FX-ECON-CONSUME-01: 100 t bought for $20,000 on day 0 and consumed on day 180: −$20,000, counted once.
//! - FX-ECON-ATCOST-01: 100 t bought for $20,000 and sold at cost the same day: operating surplus 0 and value 0; sold
//!   at cost on day 180 instead: operating surplus still 0, value −$4,000, the carrying cost.
//! - FX-ECON-ENDDRAW-01: the base plus $1,000,000 drawn at the horizon: each view stays $400.
//! - FX-ECON-ENTITY-01: the base plus $30,000 and 20 t moved from A to B on day 180: both views and group cash
//!   unchanged; A's cash −$30,000 and B's +$30,000.
//! - FX-ECON-RECON-01: the base plus the BORROW-01 loan, a $1,000 tax shield on day 180, and $30,000 drawn on day 180
//!   with $2,000 interest at the horizon and the principal still outstanding (on the curve: 24,000 = 1,500 + 22,500):
//!   EnterpriseValue = EquityValue = $700 exactly (400 − 500 + 800). With $3,000 interest instead, EquityValue −
//!   EnterpriseValue is exactly that loan's NPV, −$750.
//! - On every fixture, EquityValue − EnterpriseValue equals the debt's NPV on the curve.
//! - Refusals: a held item with no continuation value 641; a fee with the wrong sign, consuming more than is held and
//!   repaying more than was drawn 606; a second factor for one date 161; a payment after the horizon 169.
//!
//! Not built: the M1 leg, tax computation, accrued interest, the company tier (P3C §26's FX-CAP-EVEQ-01 and
//! FX-CAP-BOUNDARY-01, GATE-CAP-05).

use std::collections::BTreeMap;

use fconc_core::blake3::ContentHash;
use fconc_core::boundary::{CashEvent, EconomicBoundary, Entity, Flow, GroupLedger, Item, StockEvent};
use fconc_core::econ::{DatedDiscount, ExactMoney, MonetaryBasis};
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;

use super::{CheckRun, violation};

type Kind = (&'static str, &'static str, i32);
type Problems = Vec<(Kind, String)>;
/// The continuation values per unit at the horizon.
pub type Continuation = BTreeMap<Item, ExactMoney>;

const FIXTURE: Kind = ("GATE-ECON-01", "BoundaryFixtureFailed", 8);
const IDENTITY: Kind = ("GATE-ECON-01", "ReconciliationBroken", 8);
const GUARD: Kind = ("GATE-ECON-01", "LedgerGuardFailed", 8);

/// The code whose behaviour this gate checks.
pub const SOURCES: [&str; 2] = ["crates/fconc-core/src/boundary.rs", "crates/fconc-core/src/econ.rs"];

/// A ledger's value under a boundary, as the gate reads it.
pub type ValueFn = dyn Fn(&GroupLedger, EconomicBoundary, &Continuation) -> Result<ExactMoney, RefusalCode>;

const DAY: i64 = 86_400_000_000;
/// 2026-01-01T00:00:00Z.
const ANCHOR: i64 = 1_767_225_600_000_000;
const QPM: i128 = Currency::Usd.quanta_per_major();

fn hash(tag: u8, n: u64) -> ContentHash {
    let mut b = [0_u8; 32];
    b[0] = tag;
    b[1..9].copy_from_slice(&n.to_be_bytes());
    ContentHash(b)
}

fn at(d: i64) -> ConcreteTime {
    ConcreteTime::from_micros(ANCHOR + DAY * d)
}

fn basis() -> MonetaryBasis {
    MonetaryBasis::new(Currency::Usd, PriceYear::Nominal { year: 2026 }, PriceBasis::Delivered)
}

/// The curve's factor on a fixture day.
fn factor(d: i64) -> Rational {
    match d {
        0 => Rational::ONE,
        180 => Rational::new(4, 5).unwrap_or(Rational::ONE),
        _ => Rational::new(3, 4).unwrap_or(Rational::ONE),
    }
}

fn dated(d: i64) -> Result<DatedDiscount, String> {
    DatedDiscount::new(at(d), factor(d)).map_err(|e| format!("{e:?}"))
}

fn usd(n: i128) -> ExactMoney {
    ExactMoney::from_quanta(Rational::integer(n * QPM), basis())
}

const A: Entity = Entity(ContentHash([0xA0; 32]));
const B: Entity = Entity(ContentHash([0xB0; 32]));

fn cement() -> Item {
    Item(hash(0xCE, 1))
}

fn continuation() -> Continuation {
    [(cement(), usd(200))].into_iter().collect()
}

/// One step of a fixture.
enum Step {
    Cash(i64, Entity, Flow, i128),
    Stock(i64, Entity, i128),
}

fn ledger(steps: &[Step]) -> Result<GroupLedger, String> {
    let mut l = GroupLedger::new(at(0), dated(365)?, basis()).map_err(|c| format!("ledger refused {}", c.number()))?;
    for s in steps {
        let r = match *s {
            Step::Cash(d, entity, flow, dollars) => {
                let amount = basis().money(dollars * QPM);
                l.record_cash(CashEvent { dated: dated(d)?, entity, flow, amount })
            }
            Step::Stock(d, entity, tonnes) => {
                l.record_stock(StockEvent { at: at(d), entity, item: cement(), quantity: Rational::integer(tonnes) })
            }
        };
        r.map_err(|c| format!("a fixture step was refused {}", c.number()))?;
    }
    Ok(l)
}

fn base() -> Vec<Step> {
    vec![
        Step::Cash(0, A, Flow::OwnerContribution, 100_000),
        Step::Cash(0, A, Flow::Operating, -20_000),
        Step::Stock(0, A, 100),
        Step::Cash(180, A, Flow::Operating, 30_000),
        Step::Stock(180, A, -60),
        Step::Cash(180, A, Flow::Tax, -2_000),
        Step::Cash(180, B, Flow::Investing, -10_000),
        Step::Cash(365, A, Flow::OwnerDistribution, -40_000),
    ]
}

fn with(mut steps: Vec<Step>, extra: Vec<Step>) -> Vec<Step> {
    steps.extend(extra);
    // Events are replayed in date order; the sort is stable, so same-day steps keep their order.
    steps.sort_by_key(|s| match s {
        Step::Cash(d, ..) | Step::Stock(d, ..) => *d,
    });
    steps
}

fn borrow() -> Vec<Step> {
    vec![
        Step::Cash(0, A, Flow::DebtDraw, 50_000),
        Step::Cash(0, A, Flow::Fee, -500),
        Step::Cash(180, A, Flow::DebtRepay, -50_000),
        Step::Cash(180, A, Flow::Interest, -12_500),
    ]
}

/// Whole dollars of an exact amount, for the record.
fn dollars(m: &ExactMoney) -> String {
    let q = m.quanta();
    let v = Rational::new(q.num(), q.den().saturating_mul(QPM)).unwrap_or(Rational::ZERO);
    format!("{v}")
}

struct Views {
    enterprise: ExactMoney,
    equity: ExactMoney,
}

fn views(v: &ValueFn, l: &GroupLedger) -> Result<Views, String> {
    let c = continuation();
    let read = |b| v(l, b, &c).map_err(|code| format!("valuation refused {}", code.number()));
    Ok(Views { enterprise: read(EconomicBoundary::EnterpriseValue)?, equity: read(EconomicBoundary::EquityValue)? })
}

/// Checks both views against `want` dollars, and the identity Equity − Enterprise = debt NPV.
fn expect(
    v: &ValueFn,
    l: &GroupLedger,
    want: (i128, i128),
    what: &str,
    problems: &mut Problems,
) -> Result<Views, String> {
    let got = views(v, l)?;
    if got.enterprise != usd(want.0) || got.equity != usd(want.1) {
        problems.push((
            FIXTURE,
            format!(
                "{what}: EnterpriseValue {} and EquityValue {}, want {} and {}",
                dollars(&got.enterprise),
                dollars(&got.equity),
                want.0,
                want.1
            ),
        ));
    }
    let r = l.reconcile(&continuation()).map_err(|c| format!("reconcile refused {}", c.number()))?;
    let gap = got.equity.checked_sub(&got.enterprise).map_err(|e| format!("{e:?}"))?;
    if gap != r.debt_npv {
        problems.push((
            IDENTITY,
            format!("{what}: EquityValue − EnterpriseValue {} ≠ debt NPV {}", dollars(&gap), dollars(&r.debt_npv)),
        ));
    }
    Ok(got)
}

fn refused<T>(r: Result<T, RefusalCode>, code: u16) -> bool {
    r.err().is_some_and(|c| c.number() == code)
}

fn fixtures(v: &ValueFn, problems: &mut Problems) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    let base_l = ledger(&base())?;
    expect(v, &base_l, (400, 400), "the base group", problems)?;
    let b = ledger(&with(base(), borrow()))?;
    let got = expect(v, &b, (-100, -100), "FX-ECON-BORROW-01", problems)?;
    lines.push(format!(
        "FX-ECON-BORROW-01: the base ($400 in each view) plus $50,000 borrowed on day 0 and repaid on day 180 with \
         $12,500 interest on the curve and a $500 fee: EnterpriseValue {}, EquityValue {} (each −$500, the fee)",
        dollars(&got.enterprise),
        dollars(&got.equity)
    ));
    let consume =
        ledger(&[Step::Cash(0, A, Flow::Operating, -20_000), Step::Stock(0, A, 100), Step::Stock(180, A, -100)])?;
    let got = expect(v, &consume, (-20_000, -20_000), "FX-ECON-CONSUME-01", problems)?;
    lines.push(format!(
        "FX-ECON-CONSUME-01: 100 t bought for $20,000 on day 0 and consumed on day 180: EnterpriseValue {}, \
         EquityValue {} (counted once)",
        dollars(&got.enterprise),
        dollars(&got.equity)
    ));
    let same_day = ledger(&[
        Step::Cash(0, A, Flow::Operating, -20_000),
        Step::Stock(0, A, 100),
        Step::Cash(0, A, Flow::Operating, 20_000),
        Step::Stock(0, A, -100),
    ])?;
    let later = ledger(&[
        Step::Cash(0, A, Flow::Operating, -20_000),
        Step::Stock(0, A, 100),
        Step::Cash(180, A, Flow::Operating, 20_000),
        Step::Stock(180, A, -100),
    ])?;
    let surplus = |l: &GroupLedger| l.group_cash().map(|m| dollars(&m)).unwrap_or_default();
    let g1 = expect(v, &same_day, (0, 0), "FX-ECON-ATCOST-01 (same day)", problems)?;
    let g2 = expect(v, &later, (-4_000, -4_000), "FX-ECON-ATCOST-01 (day 180)", problems)?;
    lines.push(format!(
        "FX-ECON-ATCOST-01: 100 t bought for $20,000 and sold at cost the same day: operating surplus {}, value {}; \
         sold at cost on day 180: operating surplus {}, value {} (the carrying cost)",
        surplus(&same_day),
        dollars(&g1.enterprise),
        surplus(&later),
        dollars(&g2.enterprise)
    ));
    let end = ledger(&with(base(), vec![Step::Cash(365, A, Flow::DebtDraw, 1_000_000)]))?;
    let got = expect(v, &end, (400, 400), "FX-ECON-ENDDRAW-01", problems)?;
    lines.push(format!(
        "FX-ECON-ENDDRAW-01: the base plus $1,000,000 drawn at the horizon: EnterpriseValue {}, EquityValue {}",
        dollars(&got.enterprise),
        dollars(&got.equity)
    ));
    let moved = ledger(&with(
        base(),
        vec![
            Step::Cash(180, A, Flow::IntraGroup { to: B }, -30_000),
            Step::Stock(180, A, -20),
            Step::Stock(180, B, 20),
        ],
    ))?;
    let got = expect(v, &moved, (400, 400), "FX-ECON-ENTITY-01", problems)?;
    let cash = |l: &GroupLedger, e: Option<Entity>| {
        e.map_or_else(|| l.group_cash(), |e| l.entity_cash(e)).map(|m| dollars(&m)).unwrap_or_default()
    };
    let entity_ok = cash(&moved, None) == cash(&base_l, None)
        && moved.entity_cash(A).ok() == base_l.entity_cash(A).ok().and_then(|m| m.checked_sub(&usd(30_000)).ok())
        && moved.entity_cash(B).ok() == base_l.entity_cash(B).ok().and_then(|m| m.checked_add(&usd(30_000)).ok());
    if !entity_ok {
        problems.push((FIXTURE, "FX-ECON-ENTITY-01: entity or group cash moved wrongly".to_owned()));
    }
    lines.push(format!(
        "FX-ECON-ENTITY-01: the base plus $30,000 and 20 t moved from A to B on day 180: EnterpriseValue {}, \
         EquityValue {}, group cash {} (base {}), A's cash −$30,000 and B's +$30,000: {entity_ok}",
        dollars(&got.enterprise),
        dollars(&got.equity),
        cash(&moved, None),
        cash(&base_l, None)
    ));
    let loan = |interest: i128| {
        vec![
            Step::Cash(180, A, Flow::TaxShield, 1_000),
            Step::Cash(180, A, Flow::DebtDraw, 30_000),
            Step::Cash(365, A, Flow::Interest, -interest),
        ]
    };
    let recon = ledger(&with(with(base(), borrow()), loan(2_000)))?;
    let got = expect(v, &recon, (700, 700), "FX-ECON-RECON-01", problems)?;
    let off = ledger(&with(with(base(), borrow()), loan(3_000)))?;
    let off_got = expect(v, &off, (700, -50), "FX-ECON-RECON-01 (off-curve loan)", problems)?;
    let off_npv = off.reconcile(&continuation()).map(|r| dollars(&r.debt_npv)).unwrap_or_default();
    lines.push(format!(
        "FX-ECON-RECON-01: the base, the BORROW-01 loan, a $1,000 tax shield and $30,000 drawn on day 180 with $2,000 \
         interest at the horizon and the principal outstanding: EnterpriseValue {}, EquityValue {}; with $3,000 \
         interest instead, EnterpriseValue {}, EquityValue {}, the loan's NPV {}",
        dollars(&got.enterprise),
        dollars(&got.equity),
        dollars(&off_got.enterprise),
        dollars(&off_got.equity),
        off_npv
    ));

    // The ledger's guards.
    let mut guards = 0;
    let mut missing = Continuation::new();
    missing.insert(Item(hash(0xCE, 2)), usd(1));
    guards += usize::from(refused(base_l.value(EconomicBoundary::EnterpriseValue, &missing), 641));
    let mut l = ledger(&[])?;
    let wrong_fee = CashEvent { dated: dated(0)?, entity: A, flow: Flow::Fee, amount: basis().money(500 * QPM) };
    guards += usize::from(refused(l.record_cash(wrong_fee), 606));
    let over = StockEvent { at: at(0), entity: A, item: cement(), quantity: Rational::integer(-1) };
    guards += usize::from(refused(l.record_stock(over), 606));
    let skew = DatedDiscount::new(at(0), factor(180)).map_err(|e| format!("{e:?}"))?;
    let second = CashEvent { dated: skew, entity: A, flow: Flow::Operating, amount: basis().money(QPM) };
    guards += usize::from(refused(l.record_cash(second), 161));
    let late = DatedDiscount::new(at(366), factor(365)).map_err(|e| format!("{e:?}"))?;
    let after = CashEvent { dated: late, entity: A, flow: Flow::Operating, amount: basis().money(QPM) };
    guards += usize::from(refused(l.record_cash(after), 169));
    let mut borrower = ledger(&[Step::Cash(0, A, Flow::DebtDraw, 50_000)])?;
    let overpaid = CashEvent { dated: dated(180)?, entity: A, flow: Flow::DebtRepay, amount: basis().money(-50_001 * QPM) };
    guards += usize::from(refused(borrower.record_cash(overpaid), 606));
    if guards != 6 {
        problems.push((GUARD, format!("ledger guards {guards}/6")));
    }
    lines.push(format!(
        "refused: a held item with no continuation value 641, a fee paid in, consuming more than is held and repaying \
         more than was drawn 606, a second factor for one date 161, a payment after the horizon 169: {guards}/6"
    ));
    Ok(lines)
}

/// Runs the gate on `fconc_core`'s own valuation.
#[must_use]
pub fn check_econ() -> CheckRun {
    check_econ_with(&|l: &GroupLedger, b, c: &Continuation| l.value(b, c))
}

/// Runs the gate with ledgers valued by `v`.
#[must_use]
pub fn check_econ_with(v: &ValueFn) -> CheckRun {
    let mut run = CheckRun::default();
    let mut problems = Problems::new();
    run.steps.push(("fixtures".to_owned(), "FX-ECON-BORROW-01..RECON-01 and the ledger guards".to_owned()));
    match fixtures(v, &mut problems) {
        Ok(lines) => run.arith.extend(lines.into_iter().enumerate().map(|(i, l)| (format!("fixture {}", i + 1), l))),
        Err(e) => problems.push((FIXTURE, format!("a fixture could not be built: {e}"))),
    }
    run.arith.push(("known".to_owned(), format!("mismatches {}; pass rule: 0", problems.len())));
    for (kind, detail) in problems {
        run.violations.push(violation(kind, detail));
    }
    run
}
