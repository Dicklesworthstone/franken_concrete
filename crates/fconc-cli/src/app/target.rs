//! What average a mix should aim at, by what real tests did after a record of the same mix (plan §44.51, BD-138).
//!
//! `tools/twin/strength_table.py` counts it on seven years of a state's strength tests and writes
//! `archive/twin/strength.json`, which is compiled in. The usual rule's aim is the one of `quality fcr`. The command
//! reads the shares of the table between its margins, and `tests/quality_target.rs` holds both programs to the same
//! answers. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::pour::{between, decimal, nearest, scaled};
use super::shock::whole;
use super::{CliError, Options, options};
use fconc_core::acceptance::{CalculationMode, FcrBasis, Psi, required_average_strength};
use fconc_core::gaterec::json::Json;
use fconc_core::ids::{Claim, IdMint, RuleEdition};
use fconc_core::refusal::RefusalCode;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/strength.json");
const VALUED: [&str; 10] = [
    "fc-psi",
    "sd-psi",
    "tests",
    "mean-psi",
    "record-months",
    "job-month",
    "low-test-usd",
    "low-average-usd",
    "usd-per-100-psi",
    "yd3-per-test",
];
/// The table's margins are a tenth of a spread apart, and the first is this many tenths.
const PER_SPREAD: i128 = 10;
const FIRST: i128 = -20;
/// Aims that `by_aim` shows: how many, and how far apart in psi.
const SHOWN: (i64, i64) = (8, 200);
/// Aims among which the least cost is looked for: how many more than the rule's own, and how far apart in psi.
const LOOKED_AT: (i64, i64) = (400, 10);
/// The most prices of a low test, and the most months of a record, in one question.
const PRICES: usize = 8;
const MONTHS: usize = 60;
const LIMITATION: &str = "These are shares of past tests in one state's public work, not the chance of a low test at your plant. Nearly all of the evidence is 3,000 psi concrete that was far stronger than required, so nobody saw what a plant does that aims lower: the shares read real tests as if the mix had been aimed there. The cylinders were cast on site, and what a month is worth is that state's. Below a deviation of about 500 psi it rests on eleven jobs only and tells far more low results than those had. The rule's aim is the least; the contract, the code and the engineer decide what a mix must reach. The prices are the asker's.";

/// One mix: its specified strength, the deviation and the spread of its record, the table's rows for a record of that
/// length, and what a psi of the record's average is worth in the job's month: `up` of `down`.
struct Mix<'a> {
    fc: i64,
    sd: i64,
    /// In tenths of a psi.
    spread: i128,
    seen: &'a Json,
    need: &'a Json,
    up: i128,
    down: i128,
}

impl Mix<'_> {
    /// How far an aim lies in the job's month above the limits of a single test (500 psi under the specified strength,
    /// or a tenth of it above 5,000 psi) and of an average, in tenths of a psi times `down`.
    fn over(&self, aim: i64) -> [i128; 2] {
        self.limits().map(|limit| i128::from(10 * aim) * self.up - limit * self.down)
    }

    /// Both limits in tenths of a psi.
    fn limits(&self) -> [i128; 2] {
        let test = if self.fc <= 5000 { 10 * self.fc - 5000 } else { 9 * self.fc };
        [test, 10 * self.fc].map(i128::from)
    }

    /// The part of `list` that fell farther below its record's average than `above`, on a straight line between the
    /// table's margins. Above and below a line.
    fn part(&self, list: &str, above: i128) -> (i128, i128) {
        let counts = items(field(self.seen, list));
        let count = |step: usize| counts.get(step).map(|count| i128::from(scaled(count)));
        let width = self.spread * self.down;
        let (step, rest) = ((above * PER_SPREAD).div_euclid(width), (above * PER_SPREAD).rem_euclid(width));
        let Ok(step) = usize::try_from(step - FIRST) else {
            return (count(0).expect("the table has margins") * width, width);
        };
        match (count(step), count(step + 1)) {
            (Some(here), Some(there)) => (here * width + (there - here) * rest, width),
            _ => (0, width),
        }
    }

    /// The parts of single tests and of averages of three that came out low for an aim.
    fn low(&self, aim: i64) -> [(i128, i128); 2] {
        let [test, average] = self.over(aim);
        [self.part("low_tests_per_million", test), self.part("low_averages_per_million", average)]
    }

    fn row(&self, aim: i64) -> Json {
        let percent = |(n, d): (i128, i128)| decimal(nearest(n, 100 * d), 2);
        let [test, average] = self.over(aim);
        let job = |length: &str| {
            let share = |kind: &str, above: i128| {
                let (n, d) = self.part(&format!("{length}_with_{kind}_per_1000"), above);
                whole(nearest(n, 10 * d))
            };
            Json::obj(vec![
                ("with_low_tests_percent", share("low_tests", test)),
                ("with_low_averages_percent", share("low_averages", average)),
            ])
        };
        let [tests, averages] = self.low(aim);
        let spreads = rounded(100 * average, self.spread * self.down);
        Json::obj(vec![
            ("aim_psi", whole(aim)),
            ("over_specified_psi", whole(aim - self.fc)),
            ("deviations", decimal(nearest(i128::from(100 * (aim - self.fc)), i128::from(self.sd)), 2)),
            ("spreads", decimal(spreads, 2)),
            ("low_tests_percent", percent(tests)),
            ("low_averages_percent", percent(averages)),
            ("jobs_of_10", job("jobs_of_10")),
            ("jobs_of_30", job("jobs_of_30")),
        ])
    }

    /// The least aim that keeps both kinds to 1 in 100, by the margins of the table; never less than the rule's own.
    fn one_in_100(&self, rule: i64) -> i64 {
        let [test, average] = self.limits();
        let need = [(test, "low_tests"), (average, "low_averages")].map(|(limit, kind)| {
            let margin = i128::from(hundredths(field(field(self.need, kind), "spreads")));
            let asked = (100 * limit + margin * self.spread) * self.down;
            let unit = 1000 * self.up;
            i64::try_from((asked + unit - 1) / unit).expect("a few thousand psi")
        });
        need.into_iter().fold(rule, i64::max)
    }
}

/// `n / d` rounded half up, also below zero.
pub(super) fn rounded(n: i128, d: i128) -> i64 {
    i64::try_from((2 * n + d).div_euclid(2 * d)).expect("a small number")
}

/// A number of the table with at most one decimal, in tenths.
fn tenths(value: &Json) -> i64 {
    let given = text(value);
    if given.contains('.') { scaled(value) } else { 10 * scaled(value) }
}

/// A number of the table with at most two decimals, in hundredths.
fn hundredths(value: &Json) -> i64 {
    let given = text(value);
    let (whole, part) = given.split_once('.').unwrap_or((given, ""));
    scaled(&Json::Str(format!("{whole}.{part:0<2}")))
}

/// What a test of each month is worth, in thousandths of the year's average.
fn worth(table: &Json) -> Vec<i64> {
    items(field(table, "by_month")).iter().map(|month| 1000 + tenths(field(month, "percent"))).collect()
}

/// The months of the record and of the job, if they are known.
fn months(opts: &Options) -> Result<Option<(Vec<i64>, i64)>, CliError> {
    let (record, job) = match (opts.optional("record-months"), opts.optional("job-month")) {
        (None, None) => return Ok(None),
        (Some(record), Some(job)) => (record, job),
        _ => return Err(CliError::usage("--record-months and --job-month need each other")),
    };
    let record = record.split(',').map(|m| between(m, "record-months", 0, 1, 12)).collect::<Result<Vec<_>, _>>()?;
    if record.len() > MONTHS {
        return Err(CliError::usage(format!("--record-months takes at most {MONTHS} months")));
    }
    Ok(Some((record, between(job, "job-month", 0, 1, 12)?)))
}

/// The average that the usual rule asks for, in whole psi, rounded up.
fn rule(fc: i64, sd: i64, record: u16) -> Result<i64, CliError> {
    // The two ids are scoped to this one calculation and name no evidence.
    let mut mint = IdMint::new(1)?;
    let sd = Psi::from_integer(i128::from(sd))?;
    let basis = FcrBasis::documented(mint.mint::<RuleEdition>()?, sd, record, mint.mint::<Claim>()?)?;
    let asked = required_average_strength(Psi::from_integer(i128::from(fc))?, basis, CalculationMode::Sim)?;
    let asked = asked.required_average().value();
    let up = (asked.numerator() + asked.denominator() - 1) / asked.denominator();
    Ok(i64::try_from(up).expect("a few thousand psi"))
}

/// What low tests and stronger concrete cost together, for each price of a low test.
fn least_cost(mix: &Mix, rule: i64, opts: &Options) -> Result<Json, CliError> {
    let Some(prices) = opts.optional("low-test-usd") else {
        if ["low-average-usd", "usd-per-100-psi", "yd3-per-test"].iter().any(|name| opts.optional(name).is_some()) {
            return Err(CliError::usage("The least cost needs --low-test-usd, --usd-per-100-psi and --yd3-per-test"));
        }
        return Ok(Json::Null);
    };
    let dollars = |given: &str, name: &str| between(given, name, 0, 0, 10_000_000);
    let prices = prices.split(',').map(|usd| dollars(usd, "low-test-usd")).collect::<Result<Vec<_>, _>>()?;
    if prices.len() > PRICES {
        return Err(CliError::usage(format!("--low-test-usd takes at most {PRICES} prices")));
    }
    let average_usd = opts.optional("low-average-usd").map_or(Ok(0), |usd| dollars(usd, "low-average-usd"))?;
    let cents = between(opts.required("usd-per-100-psi")?, "usd-per-100-psi", 2, 0, 100)?;
    let yards = between(opts.required("yd3-per-test")?, "yd3-per-test", 0, 1, 10_000)?;
    // Costs are counted in this part of a cent for a cubic yard.
    let unit = 1_000_000 * i128::from(yards) * mix.spread * mix.down;
    let last = rule + LOOKED_AT.0 * LOOKED_AT.1;
    let aims: Vec<(i64, [i128; 2])> = (0..=LOOKED_AT.0)
        .map(|n| rule + n * LOOKED_AT.1)
        .map(|aim| (aim, mix.low(aim).map(|(part, _)| part)))
        .collect();
    let by_price = prices
        .iter()
        .map(|&usd| {
            let cost = |&(aim, [tests, averages]): &(i64, [i128; 2])| {
                let low = 100 * (tests * i128::from(usd) + averages * i128::from(average_usd));
                let stronger = i128::from((aim - rule) * cents) * unit / 100;
                (low + stronger, aim, stronger, low)
            };
            let (_, aim, stronger, low) = aims.iter().map(cost).min().expect("the rule's own aim is among them");
            let at_rule = cost(&aims[0]).3;
            let usd_per_yd3 = |cost: i128| decimal(nearest(cost, unit), 2);
            Json::obj(vec![
                ("low_test_usd", whole(usd)),
                ("aim_psi", whole(aim)),
                ("over_rule_psi", whole(aim - rule)),
                ("at_most", Json::Bool(aim == last)),
                ("stronger_usd_per_yd3", usd_per_yd3(stronger)),
                ("low_usd_per_yd3", usd_per_yd3(low)),
                ("low_usd_per_yd3_at_rule", usd_per_yd3(at_rule)),
            ])
        })
        .collect();
    Ok(Json::obj(vec![
        ("low_average_usd", whole(average_usd)),
        ("usd_per_100_psi", decimal(cents, 2)),
        ("yd3_per_test", whole(yards)),
        ("by_price", Json::Arr(by_price)),
    ]))
}

/// The row of a list of the table for a record of so many tests.
fn of_record<'a>(table: &'a Json, list: &str, record: u16) -> &'a Json {
    let rows = items(field(table, list)).iter();
    let mut found = rows.filter(|row| text(field(row, "record_tests")) == record.to_string());
    found.next().expect("the table has each length of a record")
}

/// What the command says about one mix.
fn told(table: &Json, opts: &Options) -> Result<Json, CliError> {
    let fc = between(opts.required("fc-psi")?, "fc-psi", 0, 2000, 10_000)?;
    let sd = between(opts.required("sd-psi")?, "sd-psi", 0, 1, 10_000)?;
    let tests = between(opts.required("tests")?, "tests", 0, 1, 1_000_000)?;
    let Some(record) = [30_u16, 25, 20, 15].into_iter().find(|&record| tests >= i64::from(record)) else {
        return Err(CliError::domain(
            RefusalCode::OutsideValidityBox,
            format!(
                "A record of {tests} tests says too little about a mix's deviation; the rule and this table begin at 15"
            ),
        ));
    };
    let tested = |input: &str| {
        let found = items(field(table, "tested")).iter().find(|row| text(field(row, "input")) == input);
        let row = found.expect("the table tells what was tested");
        (field(row, "least"), field(row, "most"))
    };
    let (least, most) = tested("record_deviation_psi");
    let (least, most) = (scaled(least), scaled(most));
    if !(least..=most).contains(&sd) {
        return Err(CliError::domain(
            RefusalCode::OutsideValidityBox,
            format!("A deviation of {sd} psi is outside of the records behind this table, {least} to {most} psi"),
        ));
    }
    let mean = opts.optional("mean-psi").map(|psi| between(psi, "mean-psi", 0, 2000, 30_000)).transpose()?;
    if mean.is_some_and(|mean| mean < fc) {
        return Err(CliError::usage("--mean-psi is the mix's average, at least the specified strength"));
    }
    let months = months(opts)?;
    let added = scaled(field(table, "added_psi"));
    let list = |name: &str| if months.is_some() { format!("{name}_in_known_months") } else { name.to_string() };
    let (up, down) = months.as_ref().map_or((1, 1), |(of_record, of_job)| {
        let worth = worth(table);
        let of = |month: &i64| i128::from(worth[usize::try_from(month - 1).expect("months begin at 1")]);
        let tests = i128::try_from(of_record.len()).expect("a short list");
        (of(of_job) * tests, of_record.iter().map(of).sum::<i128>())
    });
    let (least, most) = tested("month_change_percent");
    if 1000 * (up - down) < i128::from(tenths(least)) * down || 1000 * (up - down) > i128::from(tenths(most)) * down {
        let change = decimal(rounded(1000 * (up - down), down), 1);
        return Err(CliError::domain(
            RefusalCode::OutsideValidityBox,
            format!(
                "From these months of the record to that of the job strength changes by {}%; between the records and jobs behind this table it was {} to {}%",
                text(&change),
                text(least),
                text(most)
            ),
        ));
    }
    let mix = Mix {
        fc,
        sd,
        spread: i128::from((100 * (sd * sd + added * added)).isqrt()),
        seen: of_record(table, &list("seen"), record),
        need: of_record(table, &list("needs"), record),
        up,
        down,
    };
    let rule = rule(fc, sd, record)?;
    let least_cost = least_cost(&mix, rule, opts)?;
    let (record_months, job_month) = months.map_or((Json::Null, Json::Null), |(of_record, of_job)| {
        (Json::Arr(of_record.into_iter().map(whole).collect()), whole(of_job))
    });
    Ok(Json::obj(vec![
        ("fc_psi", whole(fc)),
        ("deviation_psi", whole(sd)),
        ("record_tests", whole(i64::from(record))),
        ("spread_psi", whole(nearest(mix.spread, 10))),
        ("record_months", record_months),
        ("job_month", job_month),
        ("rule", mix.row(rule)),
        ("one_in_100", mix.row(mix.one_in_100(rule))),
        ("yours", mean.map_or(Json::Null, |mean| mix.row(mean))),
        ("by_aim", Json::Arr((0..SHOWN.0).map(|n| mix.row(rule + n * SHOWN.1)).collect())),
        ("least_cost", least_cost),
    ]))
}

pub(super) fn target(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let told = if args.is_empty() { Json::Null } else { told(&table, &opts)? };
    let given = |key: &'static str| (key, field(&table, key).clone());
    Ok(VerbOutput::QualityTarget(JsonDocument(Json::obj(vec![
        ("scope", Json::str("MarginOverTheSpecifiedStrength")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("tested"),
        given("added_psi"),
        ("told", told),
        given("needs"),
        given("needs_in_known_months"),
        given("rule_kept"),
        given("wander"),
        given("by_month"),
        given("by_required"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
