//! Do forecasts hold what they promise? (plan §10.3, ADR-FCST-07)
//!
//! A forecast that gives an 80% range should hold the outcome in 80% of cases. Outcomes come in periods. Those of one
//! period may go together (one recession hits every plant), so a period counts once, by the share that it held.
//!
//! - One outcome a period: the exact interval of Clopper and Pearson, on whole numbers. It holds for one reading at a
//!   number of periods that was fixed in advance. Read again after every period, it errs far more often.
//! - Otherwise a stake is bet, period after period, against each possible true share. A share against which the stake
//!   ever grows 2/α times is ruled out. That holds at every moment, and however the outcomes of a period go together
//!   (Waudby-Smith and Ramdas, "Estimating means of bounded random variables by betting", 2024).
//! - The whole is judged and each registered stratum too, since a rule can be right on average and wrong where it
//!   matters. Half of the allowed error goes to the whole and half to the strata, in equal parts. The whole counts even
//!   where every stratum passes, because each alone may be too thin to show what all of them show together.
//! - Periods count in the order in which their forecasts were made, up to the first that is still open. Counting
//!   outcomes as they come in would show the quick ones first, and bad news is often slow.
//! - The monitor bets against the promised share alone. It gives a false alarm with a chance of at most its budget,
//!   however long it runs. Each bet is fixed by what was known when its period's forecasts were made. Where periods
//!   overlap, the bound rests on the caller's word that they are independent.
//!
//! All arithmetic is in whole numbers, and every rounding goes against the bettor. Shares are in millionths, and chances
//! of error in millionths of a millionth. `reference/calibration.py` computes the same report a second time.

use fconc_core::refusal::RefusalCode;
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeSet, BinaryHeap};
use std::fmt;

/// A share of 1.
pub const UNIT: i128 = 1_000_000;
/// A chance of 1.
pub const CERTAIN: i128 = 1_000_000_000_000;
/// What a stake begins with.
pub const START: i128 = 1_000_000_000_000;
/// The most periods of one report.
pub const MAX_PERIODS: usize = 1_024;
/// The most registered strata.
pub const MAX_STRATA: usize = 64;
/// The highest number of a monitor in its program.
pub const MAX_INSTANCE: i128 = 10_000;
/// The smallest budget of one monitor, in millionths of a millionth.
pub const LEAST_BUDGET: i128 = 1_000;
/// The most outcomes of one stratum in one period.
pub const MAX_OUTCOMES: u64 = 1_000_000_000;
/// A stake is cut off here, which only takes from it.
const MOST: i128 = START * START;
/// The largest bet, so that no stake is ever lost whole.
const BOLD: i128 = 750_000;
/// The ends of an interval are given to 0.0001.
const GRID: i128 = 100;
const LN2: i128 = 693_147;

/// Why a report was refused.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unusable {
    /// The registered code, or none for an input that is not of the described shape.
    pub code: Option<RefusalCode>,
    /// What is wrong.
    pub why: String,
}

impl fmt::Display for Unusable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}

impl std::error::Error for Unusable {}

fn shape(why: impl Into<String>) -> Unusable {
    Unusable { code: None, why: why.into() }
}

/// A condition under which the promise must hold too.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stratum {
    /// Its name.
    pub name: String,
    /// The fewest periods for the verdict `Calibrated`.
    pub least_periods: usize,
}

/// What a monitor needs before it may run. Without any of these it refuses 248.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MonitorSpec {
    /// What is known when a period's forecasts are made.
    pub filtration: String,
    /// What is bet on.
    pub increments: String,
    /// The program's budget for false alarms, in millionths. Its `instance`-th monitor gets
    /// budget / (instance × (instance + 1)), so that all of them together never spend more than the budget.
    pub budget: i128,
    /// The number of this monitor in its program, from 1.
    pub instance: i128,
    /// What happens after an alarm.
    pub restart: String,
}

impl MonitorSpec {
    /// Its share of the program's budget, in millionths of a millionth.
    #[must_use]
    pub const fn share(&self) -> i128 {
        self.budget * UNIT / (self.instance * (self.instance + 1))
    }
}

/// What was promised, and how it is judged. Fixed before the outcomes are looked at.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Promise {
    /// The share of outcomes that the forecasts should hold, in millionths.
    pub level: i128,
    /// The confidence of each interval, in millionths.
    pub confidence: i128,
    /// The fewest periods for the verdict `Calibrated` on the whole.
    pub least_periods: usize,
    /// Whether the outcomes of one period say nothing about another's. Needed where forecasts were made before the
    /// outcomes of an earlier period were known.
    pub independent_periods: bool,
    /// The registered strata; there may be none.
    pub strata: Vec<Stratum>,
    /// The monitor, if one runs.
    pub monitor: Option<MonitorSpec>,
    /// What somebody says of these forecasts. It is refused unless the outcomes say it too.
    pub claim: Option<Verdict>,
}

/// The outcomes of one stratum in one period.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cell {
    /// The stratum's place in [`Promise::strata`], or 0 if there are none.
    pub stratum: usize,
    /// How many outcomes the forecasts held. It is not read while the period is open.
    pub held: u64,
    /// How many outcomes there are.
    pub of: u64,
}

/// The forecasts that were made at one time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Period {
    /// When they were made, in microseconds since 1970.
    pub issued_us: i64,
    /// When the last of their outcomes was known, or none while one is missing.
    pub resolved_us: Option<i64>,
    /// Their outcomes.
    pub cells: Vec<Cell>,
}

/// What the outcomes say about the promise.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Verdict {
    /// Nothing speaks against it, and there are as many periods as were asked for.
    Calibrated,
    /// Too few periods, or a doubt that is not strong enough.
    InsufficientEvidence,
    /// It is ruled out.
    Miscalibrated,
}

impl Verdict {
    /// Its name.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Calibrated => "Calibrated",
            Self::InsufficientEvidence => "InsufficientEvidence",
            Self::Miscalibrated => "Miscalibrated",
        }
    }
}

/// How an interval was computed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Method {
    /// Exact, for one outcome a period.
    ClopperPearson,
    /// By betting, for periods with several outcomes.
    Betting,
}

impl Method {
    /// Its name.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::ClopperPearson => "ClopperPearson",
            Self::Betting => "Betting",
        }
    }

    /// When its intervals and verdicts keep their confidence.
    #[must_use]
    pub const fn holds(self) -> &'static str {
        match self {
            Self::ClopperPearson => "OnePlannedReading",
            Self::Betting => "EveryReading",
        }
    }
}

/// One row of the report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Judged {
    /// What the outcomes say.
    pub verdict: Verdict,
    /// The periods that count.
    pub periods: usize,
    /// The first period that is still open, and all after it.
    pub open: usize,
    /// The outcomes in the periods that count.
    pub outcomes: u64,
    /// How many of them were held.
    pub held: u64,
    /// How the interval was computed.
    pub method: Method,
    /// The lowest and the highest true share that the outcomes leave, in millionths, rounded outwards.
    pub interval: (i128, i128),
}

/// Where the monitor stands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Alarm {
    /// The most that its chance of a false alarm may be, in millionths of a millionth.
    pub budget: i128,
    /// The periods it has bet on.
    pub periods: usize,
    /// The stake now, of [`START`].
    pub stake: i128,
    /// The highest stake.
    pub highest: i128,
    /// The period, from 0, whose outcome set it off.
    pub fired: Option<usize>,
}

/// The whole report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    /// The worst verdict of all rows.
    pub verdict: Verdict,
    /// All strata together.
    pub whole: Judged,
    /// Each stratum, in the registered order.
    pub strata: Vec<Judged>,
    /// The monitor, if one was registered.
    pub monitor: Option<Alarm>,
}

/// One period of one row.
#[derive(Clone, Copy)]
struct Row {
    issued: i64,
    resolved: Option<i64>,
    held: u64,
    of: u64,
}

impl Row {
    /// The outcomes of one stratum, or of all.
    fn of(period: &Period, stratum: Option<usize>) -> Self {
        let mut row = Self { issued: period.issued_us, resolved: period.resolved_us, held: 0, of: 0 };
        for cell in period.cells.iter().filter(|cell| stratum.is_none_or(|number| cell.stratum == number)) {
            row.held += cell.held;
            row.of += cell.of;
        }
        row
    }
}

/// What the truth is bet to be, against a given share.
#[derive(Clone, Copy)]
enum Side {
    Above,
    Below,
}

/// Judges a promise by the outcomes so far.
///
/// # Errors
/// 217 when forecasts were made before an earlier period's outcomes were known and the periods are not declared
/// independent, 247 for a claim that the outcomes do not bear out, 248 for a monitor without one of its parts, and no
/// code for an input of the wrong shape.
pub fn report(promise: &Promise, periods: &[Period]) -> Result<Report, Unusable> {
    check(promise, periods)?;
    let alpha = (UNIT - promise.confidence) * UNIT;
    let count = i128::try_from(promise.strata.len()).expect("at most 64 strata");
    let (half, each) = if count == 0 { (alpha, alpha) } else { (alpha / 2, alpha / (2 * count)) };
    let pooled: Vec<Row> = periods.iter().map(|period| Row::of(period, None)).collect();
    let whole = judge(&pooled, promise.level, alpha, half, promise.least_periods);
    let strata: Vec<Judged> = (promise.strata.iter().enumerate())
        .map(|(number, stratum)| {
            let rows: Vec<Row> =
                (periods.iter()).map(|period| Row::of(period, Some(number))).filter(|row| row.of > 0).collect();
            judge(&rows, promise.level, alpha, each, stratum.least_periods)
        })
        .collect();
    let verdict = strata.iter().map(|row| row.verdict).fold(whole.verdict, Verdict::max);
    if let Some(claim) = promise.claim.filter(|claim| ![verdict, Verdict::InsufficientEvidence].contains(claim)) {
        let (claim, verdict) = (claim.word(), verdict.word());
        return Err(Unusable {
            code: Some(RefusalCode::CalibrationUnsupported),
            why: format!("the forecasts are said to be {claim}, but their outcomes give {verdict}"),
        });
    }
    let monitor = promise.monitor.as_ref().map(|spec| watch(&pooled, promise.level, spec));
    Ok(Report { verdict, whole, strata, monitor })
}

/// The registered monitor alone, as [`report`] gives it.
///
/// # Errors
/// As [`report`], but for 247.
pub fn alarm(promise: &Promise, periods: &[Period]) -> Result<Option<Alarm>, Unusable> {
    check(promise, periods)?;
    let pooled: Vec<Row> = periods.iter().map(|period| Row::of(period, None)).collect();
    Ok(promise.monitor.as_ref().map(|spec| watch(&pooled, promise.level, spec)))
}

fn check(promise: &Promise, periods: &[Period]) -> Result<(), Unusable> {
    let inside = |value: i128| 0 < value && value < UNIT;
    if !inside(promise.level) || !inside(promise.confidence) {
        return Err(shape("the promised share and the confidence lie between 0 and 1"));
    }
    let names: BTreeSet<_> = promise.strata.iter().map(|stratum| stratum.name.as_str()).collect();
    if names.len() != promise.strata.len() || names.contains("") || names.len() > MAX_STRATA {
        return Err(shape(format!("each of at most {MAX_STRATA} strata needs a name of its own")));
    }
    if periods.len() > MAX_PERIODS {
        return Err(shape(format!("a report takes at most {MAX_PERIODS} periods")));
    }
    for (number, period) in periods.iter().enumerate() {
        let wrong = |why: &str| Err(shape(format!("period {number}: {why}")));
        if number > 0 && periods[number - 1].issued_us >= period.issued_us {
            return wrong("periods stand in the order in which their forecasts were made, one row for each time");
        }
        if period.resolved_us.is_some_and(|at| at <= period.issued_us) {
            return wrong("an outcome is known only after its forecast was made");
        }
        let strata: BTreeSet<_> = period.cells.iter().map(|cell| cell.stratum).collect();
        if strata.is_empty() || strata.len() != period.cells.len() {
            return wrong("each period needs outcomes, and one pair of counts for each stratum it has");
        }
        if strata.last().is_some_and(|last| *last >= promise.strata.len().max(1)) {
            return wrong("a stratum that is not registered");
        }
        if period.cells.iter().any(|cell| cell.of == 0 || cell.of > MAX_OUTCOMES || cell.held > cell.of) {
            return wrong("from 0 to all of the outcomes were held, and there is at least one");
        }
    }
    let early = |pair: &[Period]| pair[0].resolved_us.is_none_or(|at| at > pair[1].issued_us);
    if !promise.independent_periods && periods.windows(2).any(early) {
        return Err(Unusable {
            code: Some(RefusalCode::PooledNonIndependent),
            why: "some forecasts were made before the outcomes of the period before were known. Periods that overlap \
                  can be judged together only if they are declared independent"
                .into(),
        });
    }
    if let Some(spec) = &promise.monitor {
        let told = [&spec.filtration, &spec.increments, &spec.restart].iter().all(|text| !text.trim().is_empty());
        let numbers = inside(spec.budget) && (1..=MAX_INSTANCE).contains(&spec.instance);
        if !told || !numbers || spec.share() < LEAST_BUDGET {
            return Err(Unusable {
                code: Some(RefusalCode::MonitorBudgetUnregistered),
                why: format!(
                    "a monitor names its filtration, its increments, its restart rule, a budget between 0 and 1 and \
                     its number from 1 to {MAX_INSTANCE}, and its share of that budget is at least one in a billion"
                ),
            });
        }
    }
    Ok(())
}

/// The periods before the first that is still open.
fn counted(rows: &[Row]) -> &[Row] {
    &rows[..rows.iter().position(|row| row.resolved.is_none()).unwrap_or(rows.len())]
}

/// One row of the report. `alpha` is the error of its interval, and `split` its part of what the report may err.
fn judge(rows: &[Row], level: i128, alpha: i128, split: i128, least: usize) -> Judged {
    let used = counted(rows);
    let method = if rows.iter().all(|row| row.of == 1) { Method::ClopperPearson } else { Method::Betting };
    let held = used.iter().map(|row| row.held).sum();
    let test = |alpha: i128| {
        let placed = if method == Method::Betting { bets(used, alpha) } else { Vec::new() };
        move |share: i128, side: Side| match method {
            Method::ClopperPearson => rare(used.len() as u64, held, share, side, alpha),
            Method::Betting => highest(&placed, share, side) * alpha >= 2 * CERTAIN * START,
        }
    };
    let (usual, careful) = (test(alpha), test(split));
    let verdict = if careful(level, Side::Above) || careful(level, Side::Below) {
        Verdict::Miscalibrated
    } else if used.len() >= least && !usual(level, Side::Above) && !usual(level, Side::Below) {
        Verdict::Calibrated
    } else {
        Verdict::InsufficientEvidence
    };
    Judged {
        verdict,
        periods: used.len(),
        open: rows.len() - used.len(),
        outcomes: used.iter().map(|row| row.of).sum(),
        held,
        method,
        interval: interval(&usual),
    }
}

/// The outermost shares that are ruled out from below and from above, or 0 and 1. `out` is monotone in the share.
fn interval(out: &dyn Fn(i128, Side) -> bool) -> (i128, i128) {
    let steps = UNIT / GRID;
    let (mut low, mut high) = (0, steps);
    if out(0, Side::Above) {
        let mut beyond = steps;
        while beyond - low > 1 {
            let middle = (low + beyond) / 2;
            if out(middle * GRID, Side::Above) { low = middle } else { beyond = middle }
        }
    }
    if out(UNIT, Side::Below) {
        let mut beyond = 0;
        while high - beyond > 1 {
            let middle = (beyond + high) / 2;
            if out(middle * GRID, Side::Below) { high = middle } else { beyond = middle }
        }
    }
    (low * GRID, high * GRID)
}

// ----------------------------------------------------------------------------------------------------------- betting
/// The natural logarithm of a whole number from 1, in millionths, rounded down by at most a few.
fn ln(n: i128) -> i128 {
    let whole = 127 - i128::from(n.leading_zeros());
    let (mut x, mut part) = ((n << 40) >> whole, 0); // from 1 to 2, with 40 bits behind the point
    for bit in 1..=20 {
        x = (x * x) >> 40;
        if x >= 2 << 40 {
            x >>= 1;
            part += 1 << (20 - bit);
        }
    }
    (((whole << 20) + part) * LN2) >> 20
}

/// How much to bet, from the shares that are known so far.
struct Bettor {
    log: i128,
    known: i128,
    total: i128,
    spread: i128,
}

impl Bettor {
    fn new(alpha: i128) -> Self {
        Self { log: ln(2 * CERTAIN) - ln(alpha), known: 0, total: UNIT / 2, spread: UNIT * UNIT / 4 }
    }

    fn learns(&mut self, share: i128) {
        self.known += 1;
        self.total += share;
        self.spread += (share - self.total / (self.known + 1)).pow(2);
    }

    /// For the `turn`-th period, from 1.
    fn bet(&self, turn: i128) -> i128 {
        let spread = (self.spread / (self.known + 1)).max(1);
        (2 * self.log * UNIT.pow(4) / (spread * turn * ln(turn + 1))).isqrt().min(BOLD)
    }
}

struct Bet {
    size: i128,
    /// The share that was held, rounded down and up.
    low: i128,
    high: i128,
}

/// The bet on each period. It looks at no outcome that was still unknown when the period's forecasts were made.
fn bets(rows: &[Row], alpha: i128) -> Vec<Bet> {
    let mut bettor = Bettor::new(alpha);
    let mut coming = BinaryHeap::new();
    let mut turn = 0;
    rows.iter()
        .map(|row| {
            turn += 1;
            while let Some(&Reverse((at, share))) = coming.peek() {
                if at > row.issued {
                    break;
                }
                coming.pop();
                bettor.learns(share);
            }
            let (held, of) = (i128::from(row.held) * UNIT, i128::from(row.of));
            let low = held / of;
            coming.push(Reverse((row.resolved.unwrap_or(i64::MAX), low)));
            Bet { size: bettor.bet(turn), low, high: (held + of - 1) / of }
        })
        .collect()
}

/// A stake after one more bet that gains `gain` for each unit.
fn after(stake: i128, size: i128, gain: i128) -> i128 {
    (stake * (UNIT * UNIT + size * gain) / (UNIT * UNIT)).min(MOST)
}

/// The most that a stake against `share` reaches.
fn highest(placed: &[Bet], share: i128, side: Side) -> i128 {
    let (mut stake, mut top) = (START, START);
    for bet in placed {
        let gain = match side {
            Side::Above => bet.low - share,
            Side::Below => share - bet.high,
        };
        stake = after(stake, bet.size, gain);
        top = top.max(stake);
    }
    top
}

/// Two stakes against the promised share, one on too many outcomes held and one on too few. The alarm is their mean.
fn watch(rows: &[Row], level: i128, spec: &MonitorSpec) -> Alarm {
    let budget = spec.share();
    let (mut up, mut down) = (START, START);
    let mut alarm = Alarm { budget, periods: 0, stake: START, highest: START, fired: None };
    for (number, bet) in bets(counted(rows), budget).iter().enumerate() {
        up = after(up, bet.size, bet.low - level);
        down = after(down, bet.size, level - bet.high);
        alarm.periods = number + 1;
        alarm.stake = (up + down) / 2;
        alarm.highest = alarm.highest.max(alarm.stake);
        if alarm.fired.is_none() && alarm.stake * budget >= CERTAIN * START {
            alarm.fired = Some(number);
        }
    }
    alarm
}

// ------------------------------------------------------------------------------------------------------------- exact
/// A whole number of any size, its lowest digit first and its highest never 0.
#[derive(Clone)]
struct Big(Vec<u64>);

impl Big {
    fn times(&mut self, by: u64) {
        let mut carry = 0;
        for digit in &mut self.0 {
            let product = u128::from(*digit) * u128::from(by) + carry;
            *digit = product as u64;
            carry = product >> 64;
        }
        if carry > 0 {
            self.0.push(carry as u64);
        }
        self.trim();
    }

    /// Divides by a number that goes in without a rest.
    fn over(&mut self, by: u64) {
        let mut rest = 0;
        for digit in self.0.iter_mut().rev() {
            let part = (rest << 64) | u128::from(*digit);
            *digit = (part / u128::from(by)) as u64;
            rest = part % u128::from(by);
        }
        debug_assert!(rest == 0, "the division has a rest");
        self.trim();
    }

    fn plus(&mut self, other: &Self) {
        self.0.resize(self.0.len().max(other.0.len()), 0);
        let mut carry = 0;
        for (place, digit) in self.0.iter_mut().enumerate() {
            let sum = u128::from(*digit) + u128::from(other.0.get(place).copied().unwrap_or(0)) + carry;
            *digit = sum as u64;
            carry = sum >> 64;
        }
        if carry > 0 {
            self.0.push(carry as u64);
        }
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn against(&self, other: &Self) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

/// Whether so many held outcomes of `n`, or still more ([`Side::Above`]) or fewer, have a chance of at most `alpha`/2
/// when each is held with a chance of `share`.
fn rare(n: u64, held: u64, share: i128, side: Side, alpha: i128) -> bool {
    // As many or more held are as many or fewer missed.
    let (most, share) = match side {
        Side::Above => (n - held, UNIT - share),
        Side::Below => (held, share),
    };
    if most == n {
        return false; // the chance is 1
    }
    let common = gcd(share, UNIT);
    let [yes, no, all] = [share, UNIT - share, UNIT].map(|part| (part / common) as u64);
    if no == 0 {
        return true; // all n are certain, and fewer were seen
    }
    // The chance of j is C(n, j) yes^j no^(n-j) / all^n.
    let (mut term, mut whole) = (Big(vec![1]), Big(vec![1]));
    for _ in 0..n {
        term.times(no);
        whole.times(all);
    }
    let mut sum = term.clone();
    for j in 0..most {
        term.times((n - j) * yes);
        term.over((j + 1) * no);
        sum.plus(&term);
    }
    sum.times(2 * CERTAIN as u64);
    whole.times(alpha as u64);
    sum.against(&whole) != Ordering::Greater
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
}
