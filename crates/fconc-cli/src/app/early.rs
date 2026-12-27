//! What an early break of a concrete says about its 28-day test (plan §44.52, BD-139).
//!
//! `tools/twin/early_table.py` fits it on seven years of a state's samples that were broken early and again at 28 days,
//! and writes `archive/twin/early.json`, which is compiled in: the strength still to come is a level times a factor for
//! the month times ln(28 / age), however strong the concrete is. `tests/quality_early.rs` holds both programs to the
//! same answers. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::pour::{between, decimal, scaled};
use super::shock::whole;
use super::target::rounded;
use super::{CliError, Options, options};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/early.json");
const VALUED: [&str; 5] = ["age-days", "psi", "made-month", "fc-psi", "pairs"];
/// The logarithms of the table and their roots have four decimals, the factors of the months three.
const PLACES: i128 = 10_000;
const FACTOR: i128 = 1000;
/// The most pairs of one's own.
const PAIRS: usize = 30;
const LIMITATION: &str = "A forecast from past samples of one state's public work, not a test: only the 28-day break, or the one the contract names, decides whether the concrete is accepted. The gain after the early break fell after 2021 and has stayed lower; the level told is that of the newest year, which rests on few contracts. The chances held on average over six years, not in each: in the first two fewer tests were low than told, and in each year since then more. In laboratories concretes gained more after the early break than these samples do now, many with slag or fly ash much more, so for them it tells too little. Nothing is known here of the cement, the admixtures or how the cylinders were kept. Only four samples with a forecast came out below the specified strength, and of half of the weak early breaks in the lists the 28-day test is missing.";

/// An early break. What is still to come is `up / down` psi.
struct Sample<'a> {
    early: i64,
    /// The root of ln(28 / age), with four decimals.
    root: i128,
    up: i128,
    down: i128,
    /// The weakest break of this age among the samples.
    least: i64,
    misses: &'a Json,
}

/// A mix's own samples: the month in which each was made, its early break at the same age, and its 28-day test.
type Own = Vec<(i64, i64, i64)>;

/// A level in psi for each unit of ln(28 / age), above and below a line, and the one of the asker's own pairs.
struct Level {
    up: i128,
    down: i128,
    own: Option<i64>,
}

impl Sample<'_> {
    /// The strength at 28 days if the sample misses the rule by this many psi for each unit of the root.
    fn moved(&self, miss: i64) -> i64 {
        let gain = self.up * PLACES + i128::from(miss) * self.root * self.down;
        self.early + rounded(gain, self.down * PLACES)
    }

    /// The least early break after which this miss still ends at `limit` or above. None if it is weaker than all that
    /// were seen at this age.
    fn needed(&self, limit: i64, miss: i64) -> Option<i64> {
        let gain = self.up * PLACES + i128::from(miss) * self.root * self.down;
        let psi = limit - i64::try_from(gain.div_euclid(self.down * PLACES)).expect("a few thousand psi");
        (psi >= self.least).then_some(psi)
    }

    /// The share of samples that would end below `limit`, in percent, on straight lines between the table's steps.
    fn below(&self, limit: i64) -> Json {
        let counts = items(field(self.misses, "below_per_million"));
        let count = |step: usize| i128::from(scaled(&counts[step]));
        let width = self.root * self.down * i128::from(scaled(field(self.misses, "apart_psi")));
        let first = i128::from(scaled(field(self.misses, "first_psi"))) * self.root * self.down;
        let over = (i128::from(limit - self.early) * self.down - self.up) * PLACES - first;
        let (n, d) = match usize::try_from(over.div_euclid(width)) {
            Err(_) if over < 0 => (count(0), 1),
            Ok(step) if step + 1 < counts.len() => {
                (count(step) * width + (count(step + 1) - count(step)) * over.rem_euclid(width), width)
            }
            _ => (count(counts.len() - 1), 1),
        };
        decimal(rounded(n, 1000 * d), 1)
    }
}

/// The pairs that somebody gives, as MONTH:EARLY:LATE.
fn own_pairs(opts: &Options) -> Result<Own, CliError> {
    let Some(given) = opts.optional("pairs") else { return Ok(Vec::new()) };
    let one = |pair: &str| match pair.split(':').collect::<Vec<_>>()[..] {
        [month, early, late] => Ok((
            between(month, "pairs' month", 0, 1, 12)?,
            between(early, "pairs' early break", 0, 500, 20_000)?,
            between(late, "pairs' 28-day test", 0, 500, 20_000)?,
        )),
        _ => Err(CliError::usage("--pairs is MONTH:EARLY:LATE, with commas between the pairs")),
    };
    let pairs = given.split(',').map(one).collect::<Result<Own, _>>()?;
    if pairs.len() > PAIRS {
        return Err(CliError::usage(format!("--pairs takes at most {PAIRS} pairs")));
    }
    Ok(pairs)
}

/// The level of the lists, drawn towards that of one's own pairs by their number.
fn level(table: &Json, factors: &[i128], log: i128, own: &[(i64, i64, i64)]) -> Level {
    let rule = field(table, "rule");
    let here = i128::from(scaled(field(rule, "level_psi")));
    if own.is_empty() {
        return Level { up: here, down: 1, own: None };
    }
    let weight = i128::from(scaled(field(rule, "own_pairs_weight")));
    let n = i128::try_from(own.len()).expect("a short list");
    let gained = own.iter().map(|&(_, early, late)| i128::from(late - early)).sum::<i128>() * FACTOR * PLACES;
    let for_each = own.iter().map(|&(month, ..)| of_month(factors, month)).sum::<i128>() * log;
    Level {
        up: n * gained + weight * here * for_each,
        down: for_each * (n + weight),
        own: Some(rounded(gained, for_each)),
    }
}

fn of_month(factors: &[i128], month: i64) -> i128 {
    factors[usize::try_from(month - 1).expect("months begin at 1")]
}

/// What the command says about one early break.
fn told(table: &Json, opts: &Options) -> Result<Json, CliError> {
    let age = between(opts.required("age-days")?, "age-days", 0, 1, 27)?;
    let early = between(opts.required("psi")?, "psi", 0, 1, 30_000)?;
    let month = between(opts.required("made-month")?, "made-month", 0, 1, 12)?;
    let fc = between(opts.required("fc-psi")?, "fc-psi", 0, 2000, 20_000)?;
    let own = own_pairs(opts)?;
    let outside = |what: String| Err(CliError::domain(RefusalCode::OutsideValidityBox, what));
    let ages = items(field(table, "by_age"));
    let Some(row) = ages.get(usize::try_from(age - 1).expect("ages begin at 1")) else {
        return outside(format!("The breaks behind this rule are 1 to {} days old, not {age}", ages.len()));
    };
    let tested = field(table, "tested");
    let (weakest, strongest) = (scaled(field(tested, "specified_from_psi")), scaled(field(tested, "specified_to_psi")));
    if fc > strongest {
        return outside(format!(
            "The samples behind this rule were specified at {weakest} to {strongest} psi; stronger ones gained about half as much again after the early break"
        ));
    }
    let (least, most) = (scaled(field(row, "least_psi")), scaled(field(row, "most_psi")));
    if !(least..=most).contains(&early) {
        return outside(format!(
            "A break of {early} psi is outside of what the samples behind this rule had at {age} days, {least} to {most} psi"
        ));
    }
    let log = i128::from(scaled(field(row, "log")));
    let by_month = items(field(table, "by_month"));
    let factors: Vec<i128> = by_month.iter().map(|month| i128::from(scaled(field(month, "factor")))).collect();
    let level = level(table, &factors, log, &own);
    if level.up <= 0 {
        return outside("By these pairs the concrete gains nothing after the early break; look at them again".into());
    }
    let misses = field(table, "misses");
    let sample = Sample {
        early,
        root: i128::from(scaled(field(row, "root"))),
        up: level.up * of_month(&factors, month) * log,
        down: level.down * FACTOR * PLACES,
        least,
        misses,
    };
    let worst: Vec<(&Json, i64)> = items(field(misses, "worst_percent"))
        .iter()
        .map(|row| (field(row, "percent"), scaled(field(row, "psi"))))
        .collect();
    let one_in_ten = worst.iter().find(|(percent, _)| text(percent) == "10").expect("the table has one in ten").1;
    let needed = worst.iter().rev().map(|&(percent, miss)| {
        let psi = sample.needed(fc, miss).map_or(Json::Null, whole);
        Json::obj(vec![("below_specified_percent", percent.clone()), ("psi", psi)])
    });
    // A break that worries: after six days or more, less than eight tenths of what was specified.
    let weak = age >= 6 && 5 * early < 4 * fc;
    Ok(Json::obj(vec![
        ("age_days", whole(age)),
        ("early_psi", whole(early)),
        ("made_month", whole(month)),
        ("fc_psi", whole(fc)),
        ("level_psi", whole(rounded(level.up, level.down))),
        (
            "own_pairs",
            level.own.map_or(Json::Null, |psi| {
                let pairs = i64::try_from(own.len()).expect("a short list");
                Json::obj(vec![("pairs", whole(pairs)), ("level_psi", whole(psi))])
            }),
        ),
        ("gain_psi", whole(rounded(sample.up, sample.down))),
        ("expected_psi", whole(sample.moved(0))),
        (
            "eight_of_ten_psi",
            Json::obj(vec![
                ("from", whole(sample.moved(one_in_ten))),
                ("to", whole(sample.moved(scaled(field(misses, "best_10_percent_psi"))))),
            ]),
        ),
        ("below_specified_percent", sample.below(fc)),
        ("more_than_500_below_percent", sample.below(fc - 500)),
        ("early_break_needed", Json::Arr(needed.collect())),
        ("weak_breaks", if weak { field(field(table, "checks"), "weak_breaks").clone() } else { Json::Null }),
        ("aci_209_psi", whole(rounded(i128::from(early * 560 * (80 + 17 * age)), i128::from(20 * 556 * age)))),
    ]))
}

pub(super) fn early(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let told = if args.is_empty() { Json::Null } else { told(&table, &opts)? };
    let given = |key: &'static str| (key, field(&table, key).clone());
    Ok(VerbOutput::QualityEarly(JsonDocument(Json::obj(vec![
        ("scope", Json::str("EarlyBreakOfAConcrete")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("left_out"),
        given("tested"),
        given("rule"),
        ("told", told),
        given("by_age"),
        given("by_month"),
        given("by_year"),
        given("by_strength"),
        given("misses"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
