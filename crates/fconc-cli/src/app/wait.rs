//! How long concrete needs for a strength when it is colder or warmer than in the laboratory (plan §44.42, BD-129).
//!
//! `tools/twin/ripe_table.py` compares the rules for it on measured strengths and writes `archive/twin/ripe.json`, which
//! is compiled in. The program adds up a pour's hours by the same rule, and `tests/mix_wait.rs` holds both to the same
//! answers. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::pour::{between, decimal, nearest, scaled};
use super::shock::{tenths, whole};
use super::swing::{ONE, power};
use super::{CliError, Options, options};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/ripe.json");
const VALUED: [&str; 4] = ["lab", "need-psi", "concrete-f", "daily-f"];
/// The logarithm of 2 in billionths.
const LN2: i128 = 693_147_181;
/// The datum of the older rule in °F.
const OLD_DATUM: i64 = 14;
/// The most tests and days that can be given.
const MOST: usize = 60;
const DAYS: [i64; 27] =
    [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 21, 28, 35, 42, 56, 70, 84, 112, 140, 168, 196, 224, 252];
const LIMITATION: &str = "This is about the concrete's own temperature, not the air's: thick concrete is warmer than the air for days, and a thin slab in the wind soon is not. Take the coldest place that matters, such as an edge or a corner, not the middle. The strengths must come from the same mix, tested at 73 °F. A load with more water or air than the laboratory's batch ends up weaker, and the range knows little of that: only seven of the tests set one truck's concrete against another truck's strengths in the laboratory. The rule was not taken because it is nearer than the others. In the cold the older one with a datum of 14 °F and Arrhenius's with 41.5 kJ/mol missed by about as much. It was taken because it told far too much less often (`by_rule` in `checks`). The later tests that judged it do not speak for it over the others, or even over counting plain days. Most were near 73 °F, and in the nine cold ones, nearly all from one bridge deck, it told 13% too little and was the farthest off of the four. It also depends on the mix: in the cold it told 28% too little for one and 16% too much for another, a mix with 35% fly ash (`mixes`). `low_end` leaves room for 18% less strength than told; even so, a few of the tests behind it had less (`less_than_low_end`). That room is the same at every temperature, so at 73 °F too it asks for more days than `in_lab`. How strong a mix is in its first hours no rule could tell, so nothing is told below 40% of its strength at 28 days, and `at_most` marks an age by which such a strength is passed if the rule holds. Concrete at 80 °F or more can end weaker than the laboratory's, so for it nothing is told above 90% of that strength: of 46 warm tests that would have been told more, 19 had less (`warm_end`). The tests were kept wet, and concrete that dries out stops gaining. None was ever frozen. In the warm bridge deck itself, two cores had a quarter less strength than told, and pullouts about a tenth less; in the cold one, pullouts had about a tenth more (`in_place`). Nobody should take down forms, open a road or cut strands on this answer: that takes cylinders cured beside the concrete, sensors with a calibration of the mix, or tests in place, and the engineer in charge.";

/// Hundredths of a day and psi.
type Test = (i64, i64);

/// The laboratory's strengths by age. Ages are in hundredths of an hour, times what an hour at 73 °F counts.
struct Curve {
    points: Vec<(i128, i128)>,
    /// In billionths of a psi.
    at_28: i128,
}

/// The logarithm of n/d in billionths, for n no less than d.
pub(super) fn ln(n: i128, mut d: i128) -> i128 {
    let mut twos = 0;
    while n >= 2 * d {
        d *= 2;
        twos += 1;
    }
    let y = (n - d) * ONE / (n + d);
    let square = y * y / ONE;
    let (mut term, mut total) = (y, 0);
    for odd in (1..22).step_by(2) {
        total += term / odd;
        term = term * square / ONE;
    }
    2 * total + twos * LN2
}

impl Curve {
    fn new(lab: &[Test], hour: i64) -> Self {
        let points = lab.iter().map(|&(days, psi)| (i128::from(24 * hour * days), i128::from(psi))).collect();
        let mut curve = Self { points, at_28: 0 };
        curve.at_28 = curve.read(i128::from(24 * hour * 2800)).expect("the laboratory tested at 28 days or later");
        curve
    }

    /// The strength in billionths of a psi, or none outside of the tests.
    fn read(&self, ripe: i128) -> Option<i128> {
        if ripe < self.points.first()?.0 {
            return None;
        }
        let pair = self.points.windows(2).find(|pair| ripe <= pair[1].0)?;
        let ((a, low), (b, high)) = (pair[0], pair[1]);
        Some(low * ONE + (high - low) * (ln(ripe, a) * ONE / ln(b, a)))
    }
}

/// The concrete's own temperature: one number for each day from the placing on, of which the last holds on.
struct Warmth(Vec<i64>);

impl Warmth {
    /// In the hour that ends so many hours after the placing.
    fn at(&self, hour: i64) -> i64 {
        let day = usize::try_from((hour - 1) / 24).expect("an hour from 1 on");
        self.0[day.min(self.0.len() - 1)]
    }
}

/// The least and the most that is told, in percent of the strength at 28 days.
struct Limits {
    floor: i128,
    ceiling: Option<i128>,
}

impl Limits {
    fn too_low(&self, psi: i128, at_28: i128) -> bool {
        100 * psi < self.floor * at_28
    }

    fn too_high(&self, psi: i128, at_28: i128) -> bool {
        self.ceiling.is_some_and(|most| 100 * psi > most * at_28)
    }
}

/// The first hour after which the curve tells `need` billionths of a psi. `counts` is what an hour at so many °F counts.
/// Where the first strength that is told is already enough, it may have been enough before. The hour in which the age
/// of the last test is passed has that test's strength.
fn when(lab: &[Test], warmth: &Warmth, counts: &dyn Fn(i64) -> i64, need: i128, limits: &Limits) -> Json {
    let curve = Curve::new(lab, counts(73));
    if limits.too_high(need, curve.at_28) {
        return Json::Null;
    }
    let (mut ripe, mut hour, mut before) = (0, 0, false);
    let last = curve.points[curve.points.len() - 1].0;
    while ripe < last {
        hour += 1;
        ripe += i128::from(100 * counts(warmth.at(hour)));
        let Some(told) = curve.read(ripe.min(last)).filter(|&told| !limits.too_low(told, curve.at_28)) else {
            continue;
        };
        if told >= need {
            return Json::obj(vec![
                ("hours", whole(hour)),
                ("days", tenths((10 * hour + 23) / 24)),
                ("at_most", Json::Bool(!before)),
            ]);
        }
        before = true;
    }
    Json::Null
}

/// The least and the most of one input among the tests, without their points.
fn ends(table: &Json, input: &str) -> (i64, i64) {
    let row = items(field(table, "tested")).iter().find(|row| text(field(row, "input")) == input);
    let row = row.expect("the compiled table has this input");
    (scaled(field(row, "least")), scaled(field(row, "most")))
}

fn refused(what: String) -> CliError {
    CliError::domain(RefusalCode::OutsideValidityBox, what)
}

/// The laboratory's tests, as `1:1550,3:2900,28:5500`.
fn tests(table: &Json, given: &str) -> Result<Vec<Test>, CliError> {
    let form = || {
        CliError::usage(
            "--lab is DAYS:PSI,DAYS:PSI,… with at most two decimals of a day and whole psi; ages rise, and strengths do not fall",
        )
    };
    let mut lab: Vec<Test> = Vec::new();
    for pair in given.split(',') {
        let (days, psi) = pair.split_once(':').ok_or_else(form)?;
        let days = between(days, "lab", 2, 0, 1000).map_err(|_| form())?;
        let psi = between(psi, "lab", 0, 1, 30_000).map_err(|_| form())?;
        if lab.last().is_some_and(|&(age, least)| days <= age || psi < least) || lab.len() == MOST {
            return Err(form());
        }
        lab.push((days, psi));
    }
    let (earliest, latest) = ends(table, "lab_days");
    let day = |days: i64| text(&decimal(days, 2)).trim_end_matches('0').trim_end_matches('.').to_owned();
    if let Some(&(days, _)) = lab.iter().find(|&&(days, _)| days < 10 * earliest || days > 100 * latest) {
        return Err(refused(format!(
            "The laboratory's test at {} days is outside of the ages behind this rule, {} to {latest} days. Leave it out",
            day(days),
            day(10 * earliest)
        )));
    }
    if lab.len() < 2 {
        return Err(refused(
            "One strength does not tell how fast this mix gets strong. It takes two or more, tested at 73 °F"
                .to_owned(),
        ));
    }
    if lab[0].0 > 2800 || lab[lab.len() - 1].0 < 2800 {
        return Err(refused(
            "The strength at 28 days has to lie between two of the laboratory's tests, or be one of them".to_owned(),
        ));
    }
    let (_, most) = ends(table, "lab_age_over_age_before");
    if let Some(pair) = lab.windows(2).find(|pair| pair[1].0 > most * pair[0].0) {
        return Err(refused(format!(
            "There is no laboratory test between {} and {} days. Gaps of up to {most} times the earlier age were tried",
            day(pair[0].0),
            day(pair[1].0)
        )));
    }
    Ok(lab)
}

/// The concrete's temperatures, whole °F.
fn warmth(table: &Json, opts: &Options) -> Result<Warmth, CliError> {
    let (name, given) = match (opts.optional("concrete-f"), opts.optional("daily-f")) {
        (Some(one), None) => ("concrete-f", vec![one]),
        (None, Some(many)) => ("daily-f", many.split(',').collect()),
        _ => {
            return Err(CliError::usage(
                "Give the concrete's own temperature with --concrete-f F, or day by day with --daily-f F,F,…",
            ));
        }
    };
    if given.len() > MOST {
        return Err(CliError::usage(format!("--{name} takes at most {MOST} days")));
    }
    let found = given.into_iter().map(|f| between(f, name, 0, -100, 300)).collect::<Result<Vec<_>, _>>()?;
    let (coldest, warmest) = ends(table, "concrete_f");
    if let Some(f) = found.iter().find(|f| !(coldest..=warmest).contains(*f)) {
        return Err(refused(format!(
            "Concrete at {f} °F is outside of what was tested, {coldest} to {warmest} °F. {}",
            if *f < coldest {
                "Colder, it hardly gains, and fresh concrete that freezes is damaged"
            } else {
                "Hotter, concrete often ends up weaker, and the usual rules fail"
            }
        )));
    }
    Ok(Warmth(found))
}

/// What the command says about one pour.
fn told(table: &Json, opts: &Options) -> Result<Json, CliError> {
    let need = between(opts.required("need-psi")?, "need-psi", 0, 1, 30_000)?;
    let lab = tests(table, opts.required("lab")?)?;
    let warmth = warmth(table, opts)?;
    let rule = field(table, "rule");
    let set = |key: &str| scaled(field(rule, key));
    let (datum, warm) = (set("datum_f"), set("warm_f"));
    let warm = warmth.0.iter().any(|&f| f >= warm);
    let limits = Limits {
        floor: i128::from(set("floor_percent")),
        ceiling: warm.then(|| i128::from(set("warm_ceiling_percent"))),
    };
    let counts = |f: i64| f - datum;
    let curve = Curve::new(&lab, counts(73));
    let (least, most) = ends(table, "lab_psi_28_days");
    let psi = curve.at_28 / ONE;
    if psi < i128::from(least) || psi > i128::from(most) {
        return Err(refused(format!(
            "This mix has {psi} psi at 28 days. The mixes behind this rule had {least} to {most} psi"
        )));
    }
    let strongest = lab[lab.len() - 1].1;
    if need > strongest {
        return Err(refused(format!(
            "The laboratory's concrete reached {strongest} psi in its last test, and {need} psi are asked for. Nothing tells whether this mix ever gets there"
        )));
    }
    let needed = i128::from(need) * ONE;
    if limits.too_high(needed, curve.at_28) {
        return Err(refused(format!(
            "Concrete that is as warm as {} °F can end weaker than the laboratory's. So nothing is told above {}% of the strength at 28 days, which is {} psi here",
            set("warm_f"),
            set("warm_ceiling_percent"),
            i128::from(set("warm_ceiling_percent")) * curve.at_28 / (100 * ONE)
        )));
    }
    let low = power(-ONE * i128::from(set("half_width")) / 100);
    let coldest = ends(table, "concrete_f").0;
    let speeds: Vec<i64> = items(field(table, "speeds")).iter().map(scaled).collect();
    let speed = |f: i64| speeds[usize::try_from(f - coldest).expect("no colder than the tests")];
    let tens = |n: i128| whole(10 * nearest(n, 10 * ONE));
    let of_28 = |psi: i64| whole(nearest(100 * i128::from(psi) * ONE, curve.at_28));
    let (mut ripe, mut hour, mut days) = (0, 0, Vec::new());
    for day in DAYS {
        while hour < 24 * day {
            hour += 1;
            ripe += i128::from(100 * counts(warmth.at(hour)));
        }
        let Some(told) = curve.read(ripe) else { continue };
        if limits.too_low(told, curve.at_28) || limits.too_high(told, curve.at_28) {
            continue;
        }
        days.push(Json::obj(vec![
            ("day", whole(day)),
            ("concrete_f", whole(warmth.at(hour))),
            ("lab_days", tenths(nearest(ripe, i128::from(240 * counts(73))))),
            ("expected_psi", tens(told)),
            ("low_end_psi", tens(told * low / ONE)),
        ]));
    }
    let tested = |&(days, psi): &Test| {
        let days = decimal(days, 2);
        Json::obj(vec![
            ("days", Json::str(text(&days).trim_end_matches('0').trim_end_matches('.'))),
            ("psi", whole(psi)),
            ("percent_of_28_days", of_28(psi)),
        ])
    };
    let others = vec![
        ("datum_14f", when(&lab, &warmth, &|f| f - OLD_DATUM, needed, &limits)),
        ("kj_41_5", when(&lab, &warmth, &speed, needed, &limits)),
    ];
    Ok(Json::obj(vec![
        ("lab", Json::Arr(lab.iter().map(tested).collect())),
        ("need_psi", whole(need)),
        ("need_percent_of_28_days", of_28(need)),
        ("concrete_f", Json::Arr(warmth.0.iter().map(|&f| whole(f)).collect())),
        ("in_lab", when(&lab, &Warmth(vec![73]), &counts, needed, &Limits { floor: 0, ceiling: None })),
        ("expected", when(&lab, &warmth, &counts, needed, &limits)),
        ("low_end", when(&lab, &warmth, &counts, (needed * ONE + low - 1) / low, &limits)),
        ("other_rules", Json::obj(others)),
        ("by_day", Json::Arr(days)),
    ]))
}

pub(super) fn wait(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let told = if args.is_empty() { Json::Null } else { told(&table, &opts)? };
    let given = |key: &'static str| (key, field(&table, key).clone());
    let mixes = if args.is_empty() { given("mixes") } else { ("mixes", Json::Null) };
    Ok(VerbOutput::MixWait(JsonDocument(Json::obj(vec![
        ("scope", Json::str("AgeOfColdOrWarmConcrete")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("rule"),
        given("tested"),
        given("times_as_long"),
        ("told", told),
        mixes,
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
