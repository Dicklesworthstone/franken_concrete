//! Which cause fits a ready-mix plant's differences in cement and water (plan P2 §12.2 to §12.5, GATE-YIELD-PLANT-01).
//!
//! A month of silo readings holds two patterns. One grows with the cement batched: the batch scale is off, deliveries
//! do not weigh what their tickets say, or cement is lost. The other follows the silo's own rise and fall: the density
//! that turns a level into pounds is wrong. One least-squares fit takes the two apart. Neither names its cause. Only
//! the measurement that separates the causes does (INV-CONS-2), and without it a cause that fits stays
//! [`State::Indeterminate`].
//!
//! Every number is exact, square roots apart, which are rounded up at the tenth decimal. `tools/batch/causes.py` is a
//! second implementation that shares no code with this one.
use crate::kill_cons::{KillCons1Verdict, TenantQualificationInput, evaluate_kill_cons_1};
use crate::refusal::RefusalCode;
use crate::units::{Rational as R, Result, UnitError};
use crate::wide_lp::Long;
use crate::yield_audit::calibration::CheckPoint;
use std::collections::BTreeMap;

/// The degrees of freedom of both tables. Between two of them the lower one counts, which widens a range a little.
const STEPS: [i128; 34] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 40,
    60, 100, 200,
];
/// Student's t for 99% between both limits, in thousandths.
const T: [i128; 34] = [
    63_657, 9_925, 5_841, 4_604, 4_032, 3_707, 3_499, 3_355, 3_250, 3_169, 3_106, 3_055, 3_012, 2_977, 2_947, 2_921,
    2_898, 2_878, 2_861, 2_845, 2_831, 2_819, 2_807, 2_797, 2_787, 2_779, 2_771, 2_763, 2_756, 2_750, 2_704, 2_660,
    2_626, 2_601,
];
/// The 90th percentile of chi-square, in thousandths.
const CHI: [i128; 34] = [
    2_706, 4_605, 6_251, 7_779, 9_236, 10_645, 12_017, 13_362, 14_684, 15_987, 17_275, 18_549, 19_812, 21_064, 22_307,
    23_542, 24_769, 25_989, 27_204, 28_412, 29_615, 30_813, 32_007, 33_196, 34_382, 35_563, 36_741, 37_916, 39_087,
    40_256, 51_805, 74_397, 118_498, 226_021,
];

/// What a scale may be off and still count as right: one division at a load of 500 divisions, two at 1,000 (NIST
/// Handbook 44, 2.20, Table 6, Class III L).
fn legal() -> Long {
    Long::ratio(2, 1_000)
}

/// What the density in a silo may be off and still count as right. The plan wants 3% found.
fn dense() -> Long {
    Long::ratio(2, 100)
}

/// The least excess of cement that NRMCA's quality survey asks its producers about.
fn dose() -> Long {
    Long::ratio(5, 1_000)
}

/// 1% of an ordinary mix's water, in gallons a cubic yard.
fn sip() -> Long {
    Long::ratio(3, 10)
}

fn zero() -> Long {
    Long::ratio(0, 1)
}

fn one() -> Long {
    Long::ratio(1, 1)
}

/// The place in the tables for so many degrees of freedom.
fn step(freedom: usize) -> usize {
    STEPS.iter().rposition(|least| usize::try_from(*least).is_ok_and(|least| least <= freedom)).unwrap_or(0)
}

/// Student's t at a place in the tables, and with it the standard errors that a difference needs to be mostly found:
/// nine times in ten from 22 readings on, if their errors are independent.
fn student(at: usize) -> (Long, Long) {
    (Long::ratio(T[at], 1_000), Long::ratio(T[at] + 2_000, 1_000))
}

/// A share in percent with two decimals.
#[must_use]
pub fn percent(share: &Long) -> String {
    share.times(&Long::ratio(100, 1)).decimal(2)
}

fn count(n: usize) -> i128 {
    // No count here exceeds the readings or tests of one file.
    i128::try_from(n).unwrap_or(i128::MAX)
}

fn refuse(code: RefusalCode, what: impl Into<String>) -> UnitError {
    UnitError::new(code, what)
}

fn outside(what: impl Into<String>) -> UnitError {
    refuse(RefusalCode::OutsideValidityBox, what)
}

/// The square root, never too small: ten decimals, the last one rounded up.
fn root(value: &Long) -> Result<Long> {
    if *value <= zero() {
        return Ok(zero());
    }
    let square = value
        .rounded(20)
        .ok_or_else(|| refuse(RefusalCode::QuantityOverflow, "the silo readings scatter too widely to be counted"))?;
    Ok(Long::ratio(square.isqrt() + 1, 10_000_000_000))
}

fn total<'a>(values: impl IntoIterator<Item = &'a Long>) -> Long {
    values.into_iter().fold(zero(), |all, value| all.plus(value))
}

fn dot(a: &[Long], b: &[Long]) -> Long {
    a.iter().zip(b).fold(zero(), |all, (a, b)| all.plus(&a.times(b)))
}

fn mean(values: &[Long]) -> Long {
    total(values).times(&Long::ratio(1, count(values.len().max(1))))
}

fn centred(values: &[R]) -> Vec<Long> {
    let values: Vec<Long> = values.iter().map(|value| Long::from(*value)).collect();
    let middle = mean(&values);
    values.iter().map(|value| value.minus(&middle)).collect()
}

/// One reading of the silo and what moved since the one before. Pounds of cement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The day, counted from any fixed one.
    pub day: i64,
    /// What the level says is in the silo.
    pub stock_lb: R,
    /// What the delivery tickets say came in.
    pub received_lb: R,
    /// What left the silo other than through the batch scale.
    pub other_lb: R,
    /// What the batch scale showed.
    pub batched_lb: R,
    /// What the mix designs ask for.
    pub designed_lb: R,
}

/// Test weights on the batch scale.
pub struct ScaleTest {
    /// The day of the test.
    pub day: i64,
    /// Whether somebody adjusted the scale between the first and the last reading.
    pub adjusted_in_period: bool,
    /// Another day on which the scale showed the same.
    pub same_on: Option<i64>,
    /// The record that shows it.
    pub evidence: String,
    /// The most that the scale weighs.
    pub capacity_lb: R,
    /// The certified weights that were there.
    pub test_weights_lb: R,
    /// What a point may be off.
    pub error_lb: R,
    /// The lightest batch of cement of the period.
    pub batches_from_lb: R,
    /// The heaviest one.
    pub batches_to_lb: R,
    /// The weights put on and what the scale showed, rising.
    pub points: Vec<CheckPoint>,
}

/// Cement drawn out of the silo and weighed.
pub struct DrawDown {
    /// The day it was drawn.
    pub day: i64,
    /// The record that shows it.
    pub evidence: String,
    /// What the level said before.
    pub before_lb: R,
    /// What it said afterwards.
    pub after_lb: R,
    /// The most that the difference of the two may be off by the reading alone.
    pub reading_error_lb: R,
    /// What the cement weighed.
    pub weighed_lb: R,
    /// What the weighing may be off.
    pub weighed_error_lb: R,
}

/// The weight and air of one sample of fresh concrete.
pub struct Fresh {
    /// Pounds a cubic foot.
    pub pcf: R,
    /// Percent of air.
    pub air_percent: R,
    /// What a cubic foot of the recorded batch would weigh without air.
    pub airfree_pcf: R,
}

/// One load that was tested on the site.
pub struct FreshTest {
    /// The day of the load.
    pub day: i64,
    /// Water that the ticket says was added after batching, gallons a cubic yard.
    pub ticket_gal_per_yd3: R,
    /// The sample, if one was weighed.
    pub fresh: Option<Fresh>,
    /// Water that the truck's meter counted into the drum after batching.
    pub metered: Option<Metered>,
}

/// The count of a truck's water meter, in gallons a cubic yard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Metered {
    /// What it counted.
    pub gal_per_yd3: R,
    /// What its difference from the ticket may be off.
    pub error_gal_per_yd3: R,
}

/// What is known of one plant's silo, batch scale and loads over one period.
pub struct Records {
    /// The plant.
    pub plant: String,
    /// The period in words, for the record of KILL-CONS-1.
    pub period: String,
    /// The silo's readings on rising days. The first one opens the period, so its movements must be 0.
    pub readings: Vec<Reading>,
    /// Test weights on the batch scale.
    pub scale_test: Option<ScaleTest>,
    /// A weighed draw-down of the silo.
    pub draw_down: Option<DrawDown>,
    /// Loads tested on the site.
    pub fresh_tests: Vec<FreshTest>,
}

/// Whether a range lies wholly beyond what is allowed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// All of it is above.
    Above,
    /// All of it is below.
    Below,
    /// Some of it is within the allowance.
    No,
}

/// The least and the most that something can be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Range {
    /// The least.
    pub low: Long,
    /// The most.
    pub high: Long,
}

impl Range {
    fn seen(&self, beyond: &Long) -> Seen {
        if self.low > *beyond {
            Seen::Above
        } else if self.high < beyond.negated() {
            Seen::Below
        } else {
            Seen::No
        }
    }

    fn within(&self, limit: &Long) -> bool {
        self.low >= limit.negated() && self.high <= *limit
    }

    /// Whether the middle lies beyond.
    fn likely_beyond(&self, limit: &Long) -> bool {
        let twice = self.low.plus(&self.high);
        let limit = limit.times(&Long::ratio(2, 1));
        twice > limit || twice < limit.negated()
    }

    /// The least range that holds both.
    fn with(&self, other: &Self) -> Self {
        Self { low: self.low.clone().min(other.low.clone()), high: self.high.clone().max(other.high.clone()) }
    }
}

/// A difference that the records show, with a range that holds it 99 times in 100 if the errors are independent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The likeliest value.
    pub best: Long,
    /// Its range.
    pub range: Range,
    /// Whether the range lies beyond the allowance.
    pub seen: Seen,
    /// The least true difference that such records mostly show.
    pub least: Long,
}

/// The two patterns in the silo's readings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patterns {
    /// What one reading is off, in pounds: its standard deviation.
    pub error_lb: Long,
    /// How much of a reading's error is taken to be there still at the next one.
    pub lasting: Long,
    /// What grows with the cement batched, as a share of it.
    pub with_batching: Finding,
    /// What follows the silo's rise and fall, as a share of it. None if the readings hardly follow the book.
    pub with_stock: Option<Finding>,
    variance: Long,
    at: usize,
}

fn patterns(readings: &[Reading]) -> Result<Option<Patterns>> {
    let mut rows = [vec![R::ZERO], vec![R::ZERO], vec![readings[0].stock_lb]];
    for (last, reading) in readings[1..].iter().enumerate() {
        let moved = reading.received_lb.checked_sub(reading.other_lb)?.checked_sub(reading.batched_lb)?;
        let (book, batched) = (rows[0][last].checked_add(moved)?, rows[1][last].checked_add(reading.batched_lb)?);
        rows[0].push(book);
        rows[1].push(batched);
        rows[2].push(reading.stock_lb);
    }
    let [book, batched, shown] = rows.map(|values| centred(&values));
    let (bb, uu, bu) = (dot(&book, &book), dot(&batched, &batched), dot(&book, &batched));
    let (bs, us) = (dot(&book, &shown), dot(&batched, &shown));
    let det = bb.times(&uu).minus(&bu.times(&bu));
    if det <= zero() {
        return Ok(None);
    }
    let p = bs.times(&uu).minus(&us.times(&bu)).over(&det)?;
    let q = us.times(&bb).minus(&bs.times(&bu)).over(&det)?;
    let fitted = book.iter().zip(&batched).map(|(b, u)| p.times(b).plus(&q.times(u)));
    let left: Vec<Long> = shown.iter().zip(fitted).map(|(shown, fitted)| shown.minus(&fitted)).collect();
    let squares = dot(&left, &left);
    let n = count(readings.len());
    let variance = squares.times(&Long::ratio(1, n - 3));
    // Errors that last from one reading to the next leave fewer independent ones: n (1 - k) / (1 + k). What a fit
    // leaves over shows too little of it, by about 3 and 5 readings.
    let again = if squares > zero() { dot(&left[1..], &left).over(&squares)? } else { zero() };
    let lasting = again.times(&Long::ratio(n, n - 5)).plus(&Long::ratio(3, n - 5)).clamp(zero(), Long::ratio(19, 20));
    let (more, less) = (one().plus(&lasting), one().minus(&lasting));
    let widened = variance.times(&more).over(&less)?;
    let independent = less.times(&Long::ratio(n, 1));
    let enough = |least: &i128| *least <= n - 3 && Long::ratio(*least + 1, 1).times(&more) <= independent;
    let at = STEPS.iter().rposition(enough).unwrap_or(0).max(1);
    let (t, find) = student(at);
    let (p_error, q_error) = (root(&widened.times(&uu).over(&det)?)?, root(&widened.times(&bb).over(&det)?)?);
    let (p_low, p_high) = (p.minus(&t.times(&p_error)), p.plus(&t.times(&p_error)));
    // The scale shows 1 + b times what goes into the batch, and the book takes out what it shows, so what grows with
    // the batching is b / (1 + b). The silo's readings show it in their own pounds, that is p times. Where they do not
    // tell p, it is taken to be at most a quarter off.
    let told = p_low >= Long::ratio(1, 2) && p_high <= Long::ratio(2, 1);
    let trusted = |p: &Long| if told { p.clone() } else { p.clone().clamp(Long::ratio(4, 5), Long::ratio(5, 4)) };
    let (middle, least, most) = (trusted(&p), trusted(&p_low), trusted(&p_high));
    let (low, high) = (q.minus(&t.times(&q_error)), q.plus(&t.times(&q_error)));
    let low = low.over(if low > zero() { &most } else { &least })?;
    let high = high.over(if high > zero() { &least } else { &most })?;
    if high >= one() {
        return Ok(None);
    }
    let share = |value: &Long| value.over(&one().minus(value));
    let range = Range { low: share(&low)?, high: share(&high)? };
    let least = legal().plus(&find.times(&q_error).over(&middle)?);
    let with_batching = Finding { best: share(&q.over(&middle)?)?, seen: range.seen(&legal()), range, least };
    // The readings move by p where the book moves by 1, so the cement weighs 1 / p of what they take it for.
    let with_stock = if p_low > Long::ratio(1, 10) {
        let heavier = |value: &Long| Ok::<_, UnitError>(one().over(value)?.minus(&one()));
        let range = Range { low: heavier(&p_high)?, high: heavier(&p_low)? };
        Some(Finding { best: heavier(&p)?, seen: range.seen(&zero()), range, least: find.times(&p_error) })
    } else {
        None
    };
    Ok(Some(Patterns { error_lb: root(&variance)?, lasting, with_batching, with_stock, variance, at }))
}

impl ScaleTest {
    /// What the scale is off over the weights it is used for, as a share of what lies on it.
    fn error(&self) -> Result<Range> {
        let bad = |what: &str| refuse(RefusalCode::BatchToleranceExceeded, what);
        let tenth = self.capacity_lb.checked_div(R::integer(10))?;
        if self.evidence.trim().is_empty() || self.test_weights_lb < tenth || self.test_weights_lb > self.capacity_lb {
            return Err(bad(
                "scale_test needs its evidence, and test weights of a tenth to all of the scale's capacity",
            ));
        }
        let rising = |pair: &[CheckPoint]| {
            pair[0].applied_lb < pair[1].applied_lb && pair[0].indicated_lb < pair[1].indicated_lb
        };
        let backed = |point: &CheckPoint| {
            let named = point.substitution_ref.as_ref().is_some_and(|text| !text.trim().is_empty());
            point.applied_lb <= self.capacity_lb && (point.applied_lb <= self.test_weights_lb || named)
        };
        if self.points.len() < 2 || !self.points.windows(2).all(rising) || !self.points.iter().all(backed) {
            return Err(bad(
                "scale_test needs two or more rising points up to the capacity, with a substitution_ref above the test weights",
            ));
        }
        let (first, last) = (self.batches_from_lb, self.batches_to_lb);
        let covers = self.points[0].applied_lb <= first && last <= self.points[self.points.len() - 1].applied_lb;
        if first <= R::ZERO || first > last || !covers {
            return Err(bad("the points of scale_test must reach from batches_from_lb to batches_to_lb"));
        }
        let between = self.points.iter().map(|point| point.applied_lb).filter(|at| first < *at && *at < last);
        let mut range: Option<Range> = None;
        for applied in [first, last].into_iter().chain(between) {
            let above = self.points.partition_point(|point| point.applied_lb < applied).max(1);
            let [from, to] = [above - 1, above]
                .map(|at| (Long::from(self.points[at].applied_lb), Long::from(self.points[at].indicated_lb)));
            let applied = Long::from(applied);
            let slope = to.1.minus(&from.1).over(&to.0.minus(&from.0))?;
            let shown = from.1.plus(&applied.minus(&from.0).times(&slope));
            let error = Long::from(self.error_lb);
            if shown.minus(&error) <= applied.times(&Long::ratio(1, 2)) {
                return Err(bad("by scale_test and its error_lb the scale may show less than half of what lies on it"));
            }
            let low = shown.minus(&error).over(&applied)?.minus(&one());
            let high = shown.plus(&error).over(&applied)?.minus(&one());
            range = Some(match range {
                None => Range { low, high },
                Some(range) => Range { low: range.low.min(low), high: range.high.max(high) },
            });
        }
        range.ok_or_else(|| bad("scale_test names no batch"))
    }
}

impl DrawDown {
    /// What the cement weighs beyond what the level readings take it for, as a share.
    fn error(&self) -> Result<Range> {
        let moved = self.before_lb.checked_sub(self.after_lb)?;
        if self.evidence.trim().is_empty() || moved <= self.reading_error_lb || self.weighed_lb <= self.weighed_error_lb
        {
            return Err(outside("draw_down needs its evidence, and must take out more than its readings may be off"));
        }
        let [moved, unsure, weighed, error] =
            [moved, self.reading_error_lb, self.weighed_lb, self.weighed_error_lb].map(Long::from);
        Ok(Range {
            low: weighed.minus(&error).over(&moved.plus(&unsure))?.minus(&one()),
            high: weighed.plus(&error).over(&moved.minus(&unsure))?.minus(&one()),
        })
    }
}

impl Fresh {
    /// Gallons a cubic yard beyond the batch, from the weight of the fresh concrete without its air.
    fn extra_gallons(&self) -> Result<Long> {
        let solid = one().minus(&Long::from(self.air_percent).times(&Long::ratio(1, 100)));
        if solid <= Long::ratio(3, 4) {
            return Err(outside("air_percent must be below 25"));
        }
        let (measured, batched) = (Long::from(self.pcf).over(&solid)?, Long::from(self.airfree_pcf));
        if measured <= Long::ratio(100, 1) || batched <= Long::ratio(100, 1) {
            return Err(outside("without its air a cubic foot of concrete weighs more than 100 lb"));
        }
        // Water of 62.4 lb a cubic foot thins the mortar; 7.48052 gallons make a cubic foot, and 27 of these a yard.
        let feet = solid.times(&Long::ratio(27, 1)).times(&batched.minus(&measured));
        Ok(feet.over(&measured.minus(&Long::ratio(624, 10)))?.times(&Long::ratio(748_052, 100_000)))
    }
}

/// What the tested loads say about water, in gallons a cubic yard beyond the ticket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Water {
    /// The loads tested.
    pub tests: usize,
    /// From the weight of the fresh concrete, if it was weighed on three days or more.
    pub by_weight: Option<Finding>,
    /// The loads whose truck counted its water.
    pub metered: usize,
    /// What the meters counted beyond the tickets, a load.
    pub metered_mean: Option<Long>,
    /// The metered loads with surely more than 0.3 gallons.
    pub over: usize,
    /// The metered loads with surely no more.
    pub clean: usize,
    /// What the weight says beyond the meter.
    pub not_metered: Option<Finding>,
}

/// The mean of the days and its range. Tests of one day share its moisture test and its tester: they count as one.
fn spread(days: &BTreeMap<i64, Vec<Long>>) -> Result<Option<Finding>> {
    if days.len() < 3 {
        return Ok(None);
    }
    let values: Vec<Long> = days.values().map(|values| mean(values)).collect();
    let best = mean(&values);
    let off: Vec<Long> = values.iter().map(|value| value.minus(&best)).collect();
    let error = root(&dot(&off, &off).times(&Long::ratio(1, count((days.len() - 1) * days.len()))))?;
    let (t, find) = student(step(days.len() - 1));
    let range = Range { low: best.minus(&t.times(&error)), high: best.plus(&t.times(&error)) };
    Ok(Some(Finding { seen: range.seen(&sip()), range, least: sip().plus(&find.times(&error)), best }))
}

fn water(tests: &[FreshTest]) -> Result<Option<Water>> {
    if tests.is_empty() {
        return Ok(None);
    }
    let mut light: BTreeMap<i64, Vec<Long>> = BTreeMap::new();
    let (mut rest, mut metered, mut over, mut clean) = (light.clone(), Vec::new(), 0, 0);
    for test in tests {
        let by_weight = test.fresh.as_ref().map(Fresh::extra_gallons).transpose()?;
        let ticket = Long::from(test.ticket_gal_per_yd3);
        if let Some(gallons) = &by_weight {
            light.entry(test.day).or_default().push(gallons.minus(&ticket));
        }
        if let Some(meter) = &test.metered {
            let (counted, error) = (Long::from(meter.gal_per_yd3), Long::from(meter.error_gal_per_yd3));
            if let Some(gallons) = &by_weight {
                rest.entry(test.day).or_default().push(gallons.minus(&counted));
            }
            let beyond = counted.minus(&ticket);
            over += usize::from(beyond.minus(&error) > sip());
            clean += usize::from(beyond.plus(&error) <= sip());
            metered.push(beyond);
        }
    }
    Ok(Some(Water {
        tests: tests.len(),
        by_weight: spread(&light)?,
        metered: metered.len(),
        metered_mean: (!metered.is_empty()).then(|| mean(&metered)),
        over,
        clean,
        not_metered: spread(&rest)?,
    }))
}

/// One cause of a difference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The batch scale shows more or less than it weighs out.
    Scale,
    /// Deliveries do not weigh what their tickets say, or cement leaves the silo past the scale.
    DeliveriesOrLosses,
    /// The cement in the silo is lighter or heavier than its level is taken for.
    Silo,
    /// The batches take more or less cement than the designs ask for.
    Dosing,
    /// Water went in after batching and stands on no ticket.
    FieldWater,
}

/// What the records say of one cause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Its separating measurement is there and shows it.
    Shown,
    /// Its separating measurement is there and leaves no room for it.
    RuledOut,
    /// The records fit it, and other causes as well.
    Indeterminate,
    /// The records do not show it. They would miss a small one.
    NotSeen,
    /// The records cannot tell.
    Unknown,
}

/// KILL-CONS-1's rule on noise, with the shares of a month's cement that it compares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Noise {
    /// What two readings a month apart are off.
    pub likeliest: R,
    /// What they are off at least, nine times in ten.
    pub at_least: R,
    /// The rule keeps every cause open, because the readings are too coarse.
    pub refused: bool,
}

/// What the records add up to, in pounds of cement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Totals {
    /// Came in by the tickets.
    pub received_lb: R,
    /// Left other than through the batch scale.
    pub other_lb: R,
    /// Went into batches by the scale.
    pub batched_lb: R,
    /// Was asked for by the designs.
    pub designed_lb: R,
    /// The last reading less the first.
    pub stock_change_lb: R,
    /// Came in, less what left otherwise, less what the silo gained.
    pub used_lb: R,
}

/// The whole answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The sums.
    pub totals: Totals,
    /// The patterns in the readings. None if the days are too much alike to take them apart.
    pub patterns: Option<Patterns>,
    /// What the scale is off by its test, as a share.
    pub scale: Option<Range>,
    /// What the cement in the silo weighs beyond what it is taken for, by the draw-down, as a share.
    pub density: Option<Range>,
    /// The cement batched beyond the designs by the scale's own word, as a share.
    pub batched_over_designed: Long,
    /// What really went into the batches beyond the designs, as a share. Only a tested scale tells, and one test only
    /// as far as the readings agree with it.
    pub dosing: Option<Range>,
    /// The tested loads.
    pub water: Option<Water>,
    /// The rule on noise.
    pub noise: Option<Noise>,
    /// Every cause and its state.
    pub causes: [(Cause, State); 5],
}

fn totals(readings: &[Reading]) -> Result<Totals> {
    let sum =
        |part: fn(&Reading) -> R| readings[1..].iter().try_fold(R::ZERO, |all, reading| all.checked_add(part(reading)));
    let (received_lb, other_lb) = (sum(|r| r.received_lb)?, sum(|r| r.other_lb)?);
    let (batched_lb, designed_lb) = (sum(|r| r.batched_lb)?, sum(|r| r.designed_lb)?);
    let stock_change_lb = readings[readings.len() - 1].stock_lb.checked_sub(readings[0].stock_lb)?;
    let used_lb = received_lb.checked_sub(other_lb)?.checked_sub(stock_change_lb)?;
    if batched_lb <= R::ZERO || designed_lb <= R::ZERO || used_lb <= R::ZERO {
        return Err(outside("the readings show no cement batched, designed or used"));
    }
    Ok(Totals { received_lb, other_lb, batched_lb, designed_lb, stock_change_lb, used_lb })
}

/// KILL-CONS-1: attribution is refused where the noise is surely above 1% of a month's cement.
fn noise(records: &Records, found: &Patterns, used_lb: R, days: i64) -> Result<Noise> {
    let likeliest = root(&found.variance.times(&Long::ratio(2, 1)))?;
    let at_least = likeliest.times(&root(&Long::ratio(STEPS[found.at] * 1_000, CHI[found.at]))?);
    let verdict = evaluate_kill_cons_1(Some(&TenantQualificationInput {
        tenant: records.plant.clone(),
        plant: records.plant.clone(),
        period: records.period.clone(),
        next_period: "the next period".to_owned(),
        monthly_cement_usage: used_lb.checked_mul(R::new(30, i128::from(days))?)?,
        noise_point_estimate: likeliest.short()?,
        noise_lcb_90: at_least.short()?,
        separating_measurement: "silo readings with less noise".to_owned(),
    }))?;
    match verdict {
        KillCons1Verdict::InsufficientEvidenceRecord { lcb_fraction, point_fraction, .. } => {
            Ok(Noise { likeliest: point_fraction, at_least: lcb_fraction, refused: true })
        }
        KillCons1Verdict::NoRecordNextPeriod { lcb_fraction, point_fraction, .. } => {
            Ok(Noise { likeliest: point_fraction, at_least: lcb_fraction, refused: false })
        }
        KillCons1Verdict::NotRun { reason } => Err(outside(reason)),
    }
}

/// What really went into the batches beyond the designs if the scale is off by a share within `error`.
fn really(dosed: &Long, error: &Range) -> Result<Range> {
    let share = |error: &Long| Ok::<_, UnitError>(dosed.over(&one().plus(error))?.minus(&one()));
    Ok(Range { low: share(&error.high)?, high: share(&error.low)? })
}

fn tested(range: &Range, limit: &Long) -> State {
    if range.seen(limit) != Seen::No {
        State::Shown
    } else if range.within(limit) {
        State::RuledOut
    } else {
        State::Indeterminate
    }
}

/// What a pattern alone says: it never shows a cause. Readings too coarse for KILL-CONS-1 say nothing.
fn pattern(seen: Option<Seen>, coarse: bool) -> State {
    match seen {
        None => State::Unknown,
        Some(_) if coarse => State::Unknown,
        Some(Seen::No) => State::NotSeen,
        Some(_) => State::Indeterminate,
    }
}

/// What the records of a period say of each cause.
///
/// # Errors
/// 190 for a number, a count or a day outside of what the method takes, and for a draw-down that shows nothing; 171
/// for a test outside of the readings' days, a scale that was adjusted between them, and two tests of it that lie less
/// than four fifths of the period apart; 110 for a scale test that does not show the scale's error over its batches; 172 if a
/// sum does not fit.
pub fn causes(records: &Records) -> Result<Report> {
    check(records)?;
    let readings = &records.readings;
    let days = readings[readings.len() - 1].day - readings[0].day;
    let totals = totals(readings)?;
    let patterns = patterns(readings)?;
    let scale = records.scale_test.as_ref().map(ScaleTest::error).transpose()?;
    let density = records.draw_down.as_ref().map(DrawDown::error).transpose()?;
    let water = water(&records.fresh_tests)?;
    let noise = patterns.as_ref().map(|found| noise(records, found, totals.used_lb, days)).transpose()?;
    let coarse = noise.as_ref().is_some_and(|noise| noise.refused);
    let dosed = Long::from(totals.batched_lb).over(&Long::from(totals.designed_lb))?;

    let batching = patterns.as_ref().map(|found| &found.with_batching);
    let stock = patterns.as_ref().and_then(|found| found.with_stock.as_ref());
    // One test speaks for its day. Over the period the scale was somewhere between it and what the readings say.
    let twice = records.scale_test.as_ref().is_some_and(|test| test.same_on.is_some());
    let over = scale
        .as_ref()
        .and_then(|error| if twice { Some(error.clone()) } else { batching.map(|found| error.with(&found.range)) });
    let (of_scale, of_rest) = match &scale {
        None => {
            let state = pattern(batching.map(|found| found.seen), coarse);
            (state, state)
        }
        Some(error) => {
            let rest = batching.map(|found| Range {
                low: found.range.low.minus(&error.high),
                high: found.range.high.minus(&error.low),
            });
            let state = tested(error, &legal());
            let sure = state != State::RuledOut || over.as_ref().is_some_and(|over| over.within(&legal()));
            let left = pattern(rest.map(|rest| rest.seen(&legal())), coarse);
            (if sure { state } else { State::Indeterminate }, left)
        }
    };
    let of_silo = match &density {
        Some(error) if error.within(&dense()) => State::RuledOut,
        Some(error) if error.seen(&zero()) != Seen::No && error.likely_beyond(&dense()) => State::Shown,
        _ => pattern(stock.map(|found| found.seen), coarse),
    };
    let dosing = over.as_ref().map(|error| really(&dosed, error)).transpose()?;
    let of_dosing = match &dosing {
        Some(range) => tested(range, &dose()),
        None if scale.is_some() => State::Indeterminate,
        None => {
            // Either the scale is right, or it carries the whole difference that grows with the batching.
            let mut may_be = vec![dosed.minus(&one())];
            if let Some(found) = batching.filter(|found| found.seen != Seen::No && !coarse) {
                let range = really(&dosed, &found.range)?;
                may_be.extend([range.low, range.high]);
            }
            if may_be.iter().any(|share| *share > dose() || *share < dose().negated()) {
                State::Indeterminate
            } else if coarse || batching.is_none() {
                State::Unknown
            } else {
                State::NotSeen
            }
        }
    };
    let of_water = water.as_ref().map_or(State::Unknown, |water| {
        let above = |found: &Option<Finding>| found.as_ref().is_some_and(|found| found.seen == Seen::Above);
        // The weight leaves no room for more than two gallons beside the meters.
        let agrees = |found: &Finding| found.seen != Seen::Above && found.range.high <= Long::ratio(2, 1);
        if water.over > 0 {
            State::Shown
        } else if water.clean == water.tests && water.not_metered.as_ref().is_some_and(agrees) {
            State::RuledOut
        } else if above(&water.by_weight) || above(&water.not_metered) {
            State::Indeterminate
        } else if water.by_weight.is_some() || water.metered == water.tests {
            State::NotSeen
        } else {
            State::Unknown
        }
    });
    Ok(Report {
        totals,
        patterns,
        scale,
        density,
        batched_over_designed: dosed.minus(&one()),
        dosing,
        water,
        noise,
        causes: [
            (Cause::Scale, of_scale),
            (Cause::DeliveriesOrLosses, of_rest),
            (Cause::Silo, of_silo),
            (Cause::Dosing, of_dosing),
            (Cause::FieldWater, of_water),
        ],
    })
}

/// Every number has one form and one range, so that the sums always fit, and every test belongs to the period.
fn check(records: &Records) -> Result<()> {
    let readings = &records.readings;
    if !(8..=400).contains(&readings.len()) || readings.windows(2).any(|pair| pair[0].day >= pair[1].day) {
        return Err(outside("readings must be 8 to 400, on rising days"));
    }
    let first = &readings[0];
    if [first.received_lb, first.other_lb, first.batched_lb, first.designed_lb].iter().any(|moved| *moved != R::ZERO) {
        return Err(outside("the first reading opens the period, so nothing moves before it"));
    }
    let (from, to) = (first.day, readings[readings.len() - 1].day);
    let mut days: Vec<i64> = records.fresh_tests.iter().map(|test| test.day).collect();
    days.extend(records.draw_down.as_ref().map(|test| test.day));
    days.extend(records.scale_test.iter().flat_map(|test| [Some(test.day), test.same_on]).flatten());
    let elsewhen = |what: &str| Err(refuse(RefusalCode::SupportMismatch, what));
    if days.iter().any(|day| !(from..=to).contains(day)) {
        return elsewhen("a test's day lies outside of the readings' days");
    }
    if let Some(test) = &records.scale_test {
        if test.adjusted_in_period {
            return elsewhen(
                "the scale was adjusted between the readings; end the file on that day and begin another one after it",
            );
        }
        if test.same_on.is_some_and(|day| 5 * (day - test.day).abs() < 4 * (to - from)) {
            return elsewhen("same_on must lie at least four fifths of the period away from the day of scale_test");
        }
    }
    if records.fresh_tests.iter().any(|test| test.fresh.is_none() && test.metered.is_none()) {
        return Err(outside("a tested load needs the weight of its concrete or the count of its water meter"));
    }
    let mut numbers = Vec::new();
    for r in readings {
        numbers.extend([r.stock_lb, r.received_lb, r.other_lb, r.batched_lb, r.designed_lb]);
    }
    if let Some(t) = &records.scale_test {
        numbers.extend([t.capacity_lb, t.test_weights_lb, t.error_lb, t.batches_from_lb, t.batches_to_lb]);
        numbers.extend(t.points.iter().flat_map(|point| [point.applied_lb, point.indicated_lb]));
    }
    if let Some(d) = &records.draw_down {
        numbers.extend([d.before_lb, d.after_lb, d.reading_error_lb, d.weighed_lb, d.weighed_error_lb]);
    }
    for test in &records.fresh_tests {
        numbers.push(test.ticket_gal_per_yd3);
        numbers.extend(test.metered.iter().flat_map(|meter| [meter.gal_per_yd3, meter.error_gal_per_yd3]));
        numbers.extend(test.fresh.iter().flat_map(|fresh| [fresh.pcf, fresh.air_percent, fresh.airfree_pcf]));
    }
    let (least, most) = (R::ZERO, R::integer(10_000_000));
    match numbers.iter().find(|value| **value < least || **value > most || 1_000 % value.den() != 0) {
        None => Ok(()),
        Some(value) => Err(outside(format!(
            "{}/{} is not a number from 0 to 10,000,000 with at most three decimals",
            value.num(),
            value.den()
        ))),
    }
}
