//! Do forecasts hold what they promise? (plan §10.3, ADR-FCST-07)
//!
//! A forecast that gives an 80% range should hold the outcome in 80% of cases, and one that names the level below which
//! half of the outcomes fall should have half of them there. Outcomes come in periods. Those of one period may go
//! together (one recession hits every plant), so a period counts once, by its share.
//!
//! - One outcome a period: the exact interval of Clopper and Pearson, on whole numbers. It holds for one reading at a
//!   number of periods that was fixed in advance. Read again after every period, it errs far more often.
//! - Otherwise a stake is bet, period after period, against each possible true share. A share against which the stake
//!   ever grows 2/α times is ruled out. That holds at every moment, and however the outcomes of a period go together
//!   (Waudby-Smith and Ramdas, "Estimating means of bounded random variables by betting", 2024).
//! - A quantile at level p promises two things: at most p of the outcomes lie below it, and at least p at or below it.
//!   So a range between two quantiles promises at most its share strictly inside, and at least its share when the
//!   outcomes on its ends count as well. Only forecasts with steps, where outcomes can hit a quantile, have a gap
//!   between the two.
//! - The whole is judged and each registered stratum too, since a rule can be right on average and wrong where it
//!   matters. Half of the allowed error goes to the whole and half to the strata, in equal parts. The whole counts even
//!   where every stratum passes, because each alone may be too thin to show what all of them show together. Within a
//!   row half goes to the range and half to the quantiles.
//! - Periods count in the order in which their forecasts were made, up to the first that is still open. Counting
//!   outcomes as they come in would show the quick ones first, and bad news is often slow.
//! - A monitor bets against the promise alone. It keeps part of its stake back for every later start, so a fault that
//!   begins after many good periods is not hidden by what the good ones cost. It gives a false alarm with a chance of
//!   at most its budget, however long it runs. Each bet is fixed by what was known when its period's forecasts were
//!   made. Where periods overlap, the bound rests on the caller's word that they are independent.
//! - Losses are compared with a baseline's by their mean difference and its standard error (Newey and West). That is a
//!   description and no test: only a lane's registered test decides on skill.
//!
//! All arithmetic is in whole numbers, and every rounding goes against the bettor. Shares are in millionths. Chances of
//! error, widths and losses are in millionths of a millionth. `reference/calibration.py` computes the same report a
//! second time.

use fconc_core::refusal::RefusalCode;
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeSet, BinaryHeap};
use std::fmt;

/// A share of 1.
pub const UNIT: i128 = 1_000_000;
/// A chance of 1, and a width or a loss of 1.
pub const CERTAIN: i128 = 1_000_000_000_000;
/// What a stake begins with.
pub const START: i128 = 1_000_000_000_000;
/// The most periods of one report.
pub const MAX_PERIODS: usize = 1_024;
/// The most registered strata.
pub const MAX_STRATA: usize = 64;
/// The most quantiles of one forecast.
pub const MAX_QUANTILES: usize = 99;
/// The highest number of a monitor in its program.
pub const MAX_INSTANCE: i128 = 10_000;
/// The most monitors of one report.
pub const MAX_MONITORS: usize = 16;
/// The smallest budget of one monitor, in millionths of a millionth.
pub const LEAST_BUDGET: i128 = 1_000;
/// Over how many periods losses may go together: ten years of months. With more, the sums could leave 128 bits.
pub const MAX_LAGS: usize = 120;
/// The most outcomes of one stratum in one period.
pub const MAX_OUTCOMES: u64 = 1_000_000_000;
/// The largest mean width or loss of a cell. A lane with larger ones needs a larger unit.
pub const MAX_LOSS: i128 = 1_000 * CERTAIN;
/// A stake is cut off here, which only takes from it.
const MOST: i128 = START * START;
/// The most of a stake that one bet can lose.
const BOLD: i128 = 500_000;
/// The largest bet, for promises next to 0 or 1.
const LARGEST: i128 = 100 * UNIT;
/// A monitor's bets stop shrinking after so many periods.
const STEADY: i128 = 12;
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

/// What a monitor watches.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Watch {
    /// How many outcomes the ranges hold: every range that two quantiles span, from the outermost inwards.
    Range,
    /// How many outcomes lie at or below each quantile. It shows forecasts that are all too high or all too low, which
    /// ranges can hide.
    Side,
}

impl Watch {
    /// Its name.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Range => "Range",
            Self::Side => "Side",
        }
    }
}

/// What a monitor needs before it may run. Without any of these it refuses 248.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MonitorSpec {
    /// What it watches.
    pub watches: Watch,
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
    /// The levels of the quantiles that the forecasts give, rising, in millionths; none if they give a range alone.
    pub quantiles: Vec<i128>,
    /// The share of outcomes that the range should hold, in millionths. With quantiles, the range runs from the lowest
    /// to the highest.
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
    /// Over how many periods losses may go together, if the cells give losses.
    pub lags: Option<usize>,
    /// How many outcomes the forecasts were meant for, and how many had one.
    pub support: Option<(u64, u64)>,
    /// The monitors that run.
    pub monitors: Vec<MonitorSpec>,
    /// What somebody says of these forecasts. It is refused unless the outcomes say it too.
    pub claim: Option<Verdict>,
}

/// Sums over the forecasts of a cell, each in millionths of a millionth of the lane's unit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Losses {
    /// How wide their ranges are.
    pub width: i128,
    /// Their losses.
    pub loss: i128,
    /// The baseline's losses on the same outcomes.
    pub baseline_loss: i128,
}

/// The outcomes of one stratum in one period. While the period is open, only their number is read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cell {
    /// The stratum's place in [`Promise::strata`], or 0 if there are none.
    pub stratum: usize,
    /// How many outcomes there are.
    pub of: u64,
    /// How many of them the ranges held.
    pub held: u64,
    /// How many lie below each quantile, and how many at or below it.
    pub lines: Vec<[u64; 2]>,
    /// The widths and losses, if the promise has [`Promise::lags`].
    pub losses: Option<Losses>,
}

impl Cell {
    /// For forecasts that give a range alone.
    #[must_use]
    pub const fn range(stratum: usize, held: u64, of: u64) -> Self {
        Self { stratum, of, held, lines: Vec::new(), losses: None }
    }

    /// How many outcomes lie strictly between two quantiles, and how many if those on the two count as well.
    fn between(&self, low: usize, high: usize) -> [u64; 2] {
        // Two quantiles in one place have nothing between them, and their hits count on both sides.
        [self.lines[high][0].saturating_sub(self.lines[low][1]), self.lines[high][1] - self.lines[low][0]]
    }

    /// The same for the whole range. Forecasts that give a range alone say only how many it held.
    fn inside(&self) -> [u64; 2] {
        if self.lines.is_empty() { [self.held; 2] } else { self.between(0, self.lines.len() - 1) }
    }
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

/// How a promise fails.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    /// The range holds more than it promises.
    TooWide,
    /// The range holds less than it promises.
    TooNarrow,
    /// More outcomes lie below the quantile than its level.
    TooHigh,
    /// Fewer outcomes lie at or below the quantile than its level.
    TooLow,
    /// Too many in some periods and too few in others.
    Unsteady,
}

impl Fault {
    /// Its name.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::TooWide => "TooWide",
            Self::TooNarrow => "TooNarrow",
            Self::TooHigh => "TooHigh",
            Self::TooLow => "TooLow",
            Self::Unsteady => "Unsteady",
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

/// What the outcomes say about one promised share: the range's, or a quantile's level.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Part {
    /// What they say.
    pub verdict: Verdict,
    /// How the promise fails, if it does.
    pub fault: Option<Fault>,
    /// The outcomes below the quantile, or strictly inside the range.
    pub under: u64,
    /// Those at or below the quantile, or held by the range with its ends.
    pub up_to: u64,
    /// The lowest and the highest true share that the outcomes leave, in millionths, rounded outwards. None if the
    /// share changed so much that no single one fits every period.
    pub interval: Option<(i128, i128)>,
}

/// Mean widths and losses, each period counting once, in millionths of a millionth of the lane's unit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scored {
    /// The mean width of the ranges, the mean loss and the baseline's.
    pub means: Losses,
    /// What the baseline loses more, on average.
    pub difference: i128,
    /// The standard error of the difference, from `lags` + 2 periods on.
    pub standard_error: Option<i128>,
}

/// One row of the report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Judged {
    /// The worst verdict of the range and the quantiles.
    pub verdict: Verdict,
    /// The periods that count.
    pub periods: usize,
    /// The first period that is still open, and all after it.
    pub open: usize,
    /// The outcomes in the periods that count.
    pub outcomes: u64,
    /// How the intervals were computed.
    pub method: Method,
    /// The range.
    pub range: Part,
    /// Each quantile, in the order of the levels.
    pub quantiles: Vec<Part>,
    /// Widths and losses, if there are any.
    pub score: Option<Scored>,
}

/// Where a monitor stands.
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
    /// The share of the outcomes asked for that had a forecast, in millionths.
    pub support: Option<i128>,
    /// The monitors, in the registered order.
    pub monitors: Vec<Alarm>,
}

/// One period of one row, with the cells of its strata added up.
struct Row {
    issued: i64,
    resolved: Option<i64>,
    cell: Cell,
}

impl Row {
    /// The outcomes of one stratum, or of all; none if the period has no such stratum.
    fn of(period: &Period, stratum: Option<usize>) -> Option<Self> {
        let mut cells = period.cells.iter().filter(|cell| stratum.is_none_or(|number| cell.stratum == number));
        let mut sum = cells.next()?.clone();
        for cell in cells {
            sum.of += cell.of;
            sum.held += cell.held;
            for (line, more) in sum.lines.iter_mut().zip(&cell.lines) {
                line[0] += more[0];
                line[1] += more[1];
            }
            if let (Some(all), Some(more)) = (&mut sum.losses, &cell.losses) {
                all.width += more.width;
                all.loss += more.loss;
                all.baseline_loss += more.baseline_loss;
            }
        }
        Some(Self { issued: period.issued_us, resolved: period.resolved_us, cell: sum })
    }

    /// The outcomes that count for one promised share.
    fn tally(&self, [low, high]: [u64; 2], times: u64) -> Tally {
        Tally { issued: self.issued, resolved: self.resolved, low, high, of: times * self.cell.of }
    }
}

/// One period's outcomes for one promised share. `low` and `high` differ where outcomes hit a quantile.
#[derive(Clone, Copy)]
struct Tally {
    issued: i64,
    resolved: Option<i64>,
    low: u64,
    high: u64,
    of: u64,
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
/// independent, 247 for a claim that the outcomes do not bear out, 248 for a monitor without one of its parts or two
/// that spend one budget twice, and no code for an input of the wrong shape.
pub fn report(promise: &Promise, periods: &[Period]) -> Result<Report, Unusable> {
    check(promise, periods)?;
    let alpha = (UNIT - promise.confidence) * UNIT;
    let count = i128::try_from(promise.strata.len()).expect("at most 64 strata");
    let (half, each) = if count == 0 { (alpha, alpha) } else { (alpha / 2, alpha / (2 * count)) };
    let pooled = all(periods);
    let whole = judge(promise, &pooled, alpha, half, promise.least_periods);
    let strata: Vec<Judged> = (promise.strata.iter().enumerate())
        .map(|(number, stratum)| {
            let rows: Vec<Row> = periods.iter().filter_map(|period| Row::of(period, Some(number))).collect();
            judge(promise, &rows, alpha, each, stratum.least_periods)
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
    let support = promise.support.map(|(asked, forecast)| i128::from(forecast) * UNIT / i128::from(asked));
    let monitors = promise.monitors.iter().map(|spec| watch(promise, &pooled, spec)).collect();
    Ok(Report { verdict, whole, strata, support, monitors })
}

/// The registered monitors alone, as [`report`] gives them.
///
/// # Errors
/// As [`report`], but for 247.
pub fn alarms(promise: &Promise, periods: &[Period]) -> Result<Vec<Alarm>, Unusable> {
    check(promise, periods)?;
    let pooled = all(periods);
    Ok(promise.monitors.iter().map(|spec| watch(promise, &pooled, spec)).collect())
}

/// Every period with all its strata together.
fn all(periods: &[Period]) -> Vec<Row> {
    periods.iter().filter_map(|period| Row::of(period, None)).collect()
}

fn check(promise: &Promise, periods: &[Period]) -> Result<(), Unusable> {
    let inside = |value: i128| 0 < value && value < UNIT;
    if !inside(promise.level) || !inside(promise.confidence) {
        return Err(shape("the promised share and the confidence lie between 0 and 1"));
    }
    if let (Some(first), Some(last)) = (promise.quantiles.first(), promise.quantiles.last()) {
        let rising = promise.quantiles.windows(2).all(|pair| pair[0] < pair[1]);
        if !rising || !inside(*first) || !inside(*last) || promise.quantiles.len() > MAX_QUANTILES {
            return Err(shape(format!("the levels of at most {MAX_QUANTILES} quantiles rise between 0 and 1")));
        }
        if promise.level != last - first {
            return Err(shape("the range runs from the lowest quantile to the highest"));
        }
    }
    let names: BTreeSet<_> = promise.strata.iter().map(|stratum| stratum.name.as_str()).collect();
    if names.len() != promise.strata.len() || names.contains("") || names.len() > MAX_STRATA {
        return Err(shape(format!("each of at most {MAX_STRATA} strata needs a name of its own")));
    }
    if promise.lags.is_some_and(|lags| lags > MAX_LAGS) {
        return Err(shape(format!("losses go together over at most {MAX_LAGS} periods")));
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
            return wrong("each period needs outcomes, and one cell for each stratum it has");
        }
        if strata.last().is_some_and(|last| *last >= promise.strata.len().max(1)) {
            return wrong("a stratum that is not registered");
        }
        if period.cells.iter().any(|cell| cell.of == 0 || cell.of > MAX_OUTCOMES || cell.held > cell.of) {
            return wrong("from 0 to all of the outcomes were held, and there is at least one");
        }
        if !period.cells.iter().all(|cell| in_order(cell, promise.quantiles.len())) {
            return wrong(
                "each quantile needs the outcomes below it and those at or below it, no fewer than for a lower one",
            );
        }
        if period.cells.iter().any(|cell| cell.losses.is_some() != promise.lags.is_some()) {
            return wrong("widths and losses belong to a promise with a baseline, and then to every cell");
        }
        let fits = |cell: &Cell, value: i128| 0 <= value && value <= MAX_LOSS * i128::from(cell.of);
        if period.cells.iter().any(|cell| {
            cell.losses.is_some_and(|sum| ![sum.width, sum.loss, sum.baseline_loss].into_iter().all(|v| fits(cell, v)))
        }) {
            return wrong("a mean width or loss lies between 0 and 1,000");
        }
    }
    if let Some((asked, forecast)) = promise.support {
        let judged: u64 = periods.iter().flat_map(|period| &period.cells).map(|cell| cell.of).sum();
        if asked == 0 || forecast > asked || judged > forecast {
            return Err(shape(
                "no more outcomes are judged than had a forecast, and no more had one than were asked for",
            ));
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
    check_monitors(promise)
}

/// Whether a cell counts its outcomes along the quantiles, and holds those from the lowest to the highest.
fn in_order(cell: &Cell, quantiles: usize) -> bool {
    let rising = |pair: &[[u64; 2]]| pair[0][0] <= pair[1][0] && pair[0][1] <= pair[1][1];
    cell.lines.len() == quantiles
        && cell.lines.iter().all(|[under, up_to]| under <= up_to && *up_to <= cell.of)
        && cell.lines.windows(2).all(rising)
        && match (cell.lines.first(), cell.lines.last()) {
            (Some([under, _]), Some([_, up_to])) => cell.held == up_to - under,
            _ => true,
        }
}

fn check_monitors(promise: &Promise) -> Result<(), Unusable> {
    let refuse = |why: String| Err(Unusable { code: Some(RefusalCode::MonitorBudgetUnregistered), why });
    if promise.monitors.len() > MAX_MONITORS {
        return Err(shape(format!("a report takes at most {MAX_MONITORS} monitors")));
    }
    for spec in &promise.monitors {
        let told = [&spec.filtration, &spec.increments, &spec.restart].iter().all(|text| !text.trim().is_empty());
        let numbers = 0 < spec.budget && spec.budget < UNIT && (1..=MAX_INSTANCE).contains(&spec.instance);
        if !told || !numbers || spec.share() < LEAST_BUDGET {
            return refuse(format!(
                "a monitor names its filtration, its increments, its restart rule, a budget between 0 and 1 and its \
                 number from 1 to {MAX_INSTANCE}, and its share of that budget is at least one in a billion"
            ));
        }
        if spec.watches == Watch::Side && promise.quantiles.is_empty() {
            return Err(shape("a monitor of the side needs forecasts that give quantiles"));
        }
    }
    let numbers: BTreeSet<_> = promise.monitors.iter().map(|spec| spec.instance).collect();
    let budgets: BTreeSet<_> = promise.monitors.iter().map(|spec| spec.budget).collect();
    if numbers.len() < promise.monitors.len() || budgets.len() > 1 {
        return refuse("monitors of one program share its budget, and each has a number of its own".into());
    }
    Ok(())
}

/// The periods before the first that is still open.
fn counted(rows: &[Row]) -> &[Row] {
    &rows[..rows.iter().position(|row| row.resolved.is_none()).unwrap_or(rows.len())]
}

/// One row of the report. `alpha` is the error of its intervals, and `split` its part of what the report may err.
fn judge(promise: &Promise, rows: &[Row], alpha: i128, split: i128, least: usize) -> Judged {
    let used = counted(rows);
    let method = if rows.iter().all(|row| row.cell.of == 1) { Method::ClopperPearson } else { Method::Betting };
    let count = promise.quantiles.len() as i128;
    let error = Errors { interval: alpha, verdict: if count == 0 { split } else { split / 2 }, least };
    let held: Vec<Tally> = used.iter().map(|row| row.tally(row.cell.inside(), 1)).collect();
    let range = part(&held, method, promise.level, error, [Fault::TooWide, Fault::TooNarrow]);
    let quantiles: Vec<Part> = (promise.quantiles.iter().enumerate())
        .map(|(number, level)| {
            let line: Vec<Tally> = used.iter().map(|row| row.tally(row.cell.lines[number], 1)).collect();
            let error = Errors { verdict: split / (2 * count), ..error };
            part(&line, method, *level, error, [Fault::TooHigh, Fault::TooLow])
        })
        .collect();
    Judged {
        verdict: quantiles.iter().map(|part| part.verdict).fold(range.verdict, Verdict::max),
        periods: used.len(),
        open: rows.len() - used.len(),
        outcomes: used.iter().map(|row| row.cell.of).sum(),
        method,
        range,
        quantiles,
        score: promise.lags.and_then(|lags| scored(used, lags)),
    }
}

/// What one interval and one verdict may err, and the fewest periods for `Calibrated`.
#[derive(Clone, Copy)]
struct Errors {
    interval: i128,
    verdict: i128,
    least: usize,
}

/// One promised share. `faults` names what it means if the true share is higher and if it is lower.
fn part(rows: &[Tally], method: Method, share: i128, error: Errors, faults: [Fault; 2]) -> Part {
    let sum = |of: fn(&Tally) -> u64| rows.iter().map(of).sum::<u64>();
    let (under, up_to) = (sum(|row| row.low), sum(|row| row.high));
    let test = |alpha: i128| {
        let placed = if method == Method::Betting { bets(rows, alpha, i128::MAX) } else { Vec::new() };
        move |share: i128, side: Side| match (method, side) {
            (Method::ClopperPearson, Side::Above) => rare(rows.len() as u64, under, share, side, alpha),
            (Method::ClopperPearson, Side::Below) => rare(rows.len() as u64, up_to, share, side, alpha),
            (Method::Betting, _) => highest(&placed, share, side) * alpha >= 2 * CERTAIN * START,
        }
    };
    let (usual, careful) = (test(error.interval), test(error.verdict));
    let fault = match (careful(share, Side::Above), careful(share, Side::Below)) {
        (true, true) => Some(Fault::Unsteady),
        (true, false) => Some(faults[0]),
        (false, true) => Some(faults[1]),
        (false, false) => None,
    };
    let verdict = if fault.is_some() {
        Verdict::Miscalibrated
    } else if rows.len() >= error.least && !usual(share, Side::Above) && !usual(share, Side::Below) {
        Verdict::Calibrated
    } else {
        Verdict::InsufficientEvidence
    };
    Part { verdict, fault, under, up_to, interval: interval(&usual) }
}

/// The outermost shares that are ruled out from below and from above, or 0 and 1. `out` is monotone in the share.
fn interval(out: &dyn Fn(i128, Side) -> bool) -> Option<(i128, i128)> {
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
    (low < high).then_some((low * GRID, high * GRID))
}

/// Mean widths and losses, and the standard error of the difference by Newey and West.
fn scored(rows: &[Row], lags: usize) -> Option<Scored> {
    let count = rows.len() as i128;
    let cells: Vec<(Losses, i128)> =
        rows.iter().map(|row| Some((row.cell.losses?, i128::from(row.cell.of)))).collect::<Option<_>>()?;
    if cells.is_empty() {
        return None;
    }
    let mean = |of: fn(&Losses) -> i128| cells.iter().map(|(sum, size)| of(sum) / size).sum::<i128>() / count;
    let means = Losses {
        width: mean(|sum| sum.width),
        loss: mean(|sum| sum.loss),
        baseline_loss: mean(|sum| sum.baseline_loss),
    };
    let gains: Vec<i128> = cells.iter().map(|(sum, size)| (sum.baseline_loss - sum.loss).div_euclid(*size)).collect();
    let difference = gains.iter().sum::<i128>().div_euclid(count);
    let off: Vec<i128> = gains.iter().map(|gain| gain - difference).collect();
    let together = |lag: usize| off.iter().zip(&off[lag..]).map(|(a, b)| a * b).sum::<i128>();
    let weight = |lag: usize| (lags + 1 - lag) as i128;
    let mut around = weight(0) * together(0);
    for lag in 1..=lags.min(rows.len() - 1) {
        around += 2 * weight(lag) * together(lag);
    }
    let error = (around.max(0) / (count * count * weight(0))).isqrt();
    Some(Scored { means, difference, standard_error: (rows.len() >= lags + 2).then_some(error) })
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
        (2 * self.log * UNIT.pow(4) / (spread * turn * ln(turn + 1))).isqrt()
    }
}

struct Bet {
    size: i128,
    /// The share of [`Tally::low`], rounded down, and that of [`Tally::high`], rounded up.
    low: i128,
    high: i128,
}

/// The bet on each period. It looks at no outcome that was still unknown when the period's forecasts were made. After
/// `steady` periods the bets stop shrinking.
fn bets(rows: &[Tally], alpha: i128, steady: i128) -> Vec<Bet> {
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
            let [low, high, of] = [row.low, row.high, row.of].map(i128::from);
            coming.push(Reverse((row.resolved.unwrap_or(i64::MAX), (low + high) * UNIT / (2 * of))));
            Bet { size: bettor.bet(turn.min(steady)), low: low * UNIT / of, high: (high * UNIT + of - 1) / of }
        })
        .collect()
}

/// A stake after one more bet that gains `gain` for each unit and can lose at most `loss`.
fn after(stake: i128, size: i128, gain: i128, loss: i128) -> i128 {
    let most = if loss == 0 { LARGEST } else { LARGEST.min(BOLD * UNIT / loss) };
    (stake * (UNIT * UNIT + size.min(most) * gain) / (UNIT * UNIT)).min(MOST)
}

/// The most that a stake against `share` reaches.
fn highest(placed: &[Bet], share: i128, side: Side) -> i128 {
    let (mut stake, mut top) = (START, START);
    for bet in placed {
        stake = match side {
            Side::Above => after(stake, bet.size, bet.low - share, share),
            Side::Below => after(stake, bet.size, share - bet.high, UNIT - share),
        };
        top = top.max(stake);
    }
    top
}

/// Two stakes, one that the watched share is too high and one that it is too low. Their mean is the alarm. A part of
/// each is kept back for every later start: 1/(t(t + 1)) of it for the t-th period.
fn watch(promise: &Promise, rows: &[Row], spec: &MonitorSpec) -> Alarm {
    let (tallies, shares, times) = watched(promise, counted(rows), spec.watches);
    let (least, most) = (shares / times, (shares + times - 1) / times);
    let budget = spec.share();
    let (mut up, mut down) = (0, 0);
    let mut alarm = Alarm { budget, periods: 0, stake: START, highest: START, fired: None };
    for (turn, bet) in (1..).zip(bets(&tallies, budget, STEADY)) {
        let (fresh, kept) = (START / (turn * (turn + 1)), START / (turn + 1));
        up = after(up + fresh, bet.size, bet.low - most, most);
        down = after(down + fresh, bet.size, least - bet.high, UNIT - least);
        alarm.stake = (up + down) / 2 + kept;
        alarm.highest = alarm.highest.max(alarm.stake);
        if alarm.fired.is_none() && alarm.stake * budget >= CERTAIN * START {
            alarm.fired = Some(alarm.periods);
        }
        alarm.periods += 1;
    }
    alarm
}

/// The outcomes that a monitor watches, and the sum and the number of the shares that were promised for them.
fn watched(promise: &Promise, rows: &[Row], what: Watch) -> (Vec<Tally>, i128, i128) {
    let levels = &promise.quantiles;
    let (counts, shares, times): (Vec<[u64; 2]>, i128, u64) = match what {
        Watch::Side => {
            let sum = |row: &Row, side: usize| -> u64 { row.cell.lines.iter().map(|line| line[side]).sum() };
            let counts = rows.iter().map(|row| [sum(row, 0), sum(row, 1)]).collect();
            (counts, levels.iter().sum(), levels.len() as u64)
        }
        Watch::Range if levels.is_empty() => (rows.iter().map(|row| [row.cell.held; 2]).collect(), promise.level, 1),
        Watch::Range => {
            let pairs: Vec<(usize, usize)> = (0..levels.len() / 2).map(|low| (low, levels.len() - 1 - low)).collect();
            let held = |row: &Row| {
                pairs
                    .iter()
                    .map(|(low, high)| row.cell.between(*low, *high))
                    .fold([0_u64; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
            };
            let counts = rows.iter().map(held).collect();
            (counts, pairs.iter().map(|(low, high)| levels[*high] - levels[*low]).sum(), pairs.len() as u64)
        }
    };
    let tallies = rows.iter().zip(counts).map(|(row, count)| row.tally(count, times)).collect();
    (tallies, shares, i128::from(times))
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
/// when each comes with a chance of `share`.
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
