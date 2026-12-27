//! When concrete sets that is colder or warmer than in the laboratory (plan §44.50, BD-137).
//!
//! `tools/twin/setting_table.py` compares the rules for it on measured setting times and writes
//! `archive/twin/setting.json`, which is compiled in. The program adds up the hours by the same rule, and
//! `tests/mix_setting.rs` holds both to the same answers. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::pour::{between, decimal, scaled};
use super::shock::{half_up, tenths, whole};
use super::{CliError, Options, options};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/setting.json");
const VALUED: [&str; 4] = ["lab", "lab-f", "concrete-f", "hourly-f"];
/// The most hours whose temperature can be given.
const MOST: usize = 72;
const LIMITATION: &str = "This is about the concrete's own temperature, not the air's: a thin slab in the wind is soon as cold as the air, and a thick one stays warmer. The two times are those of ASTM C403, for mortar without the stones and kept from drying: 500 psi against a needle, and 4,000 psi. A finisher's foot, a saw and a slipform each ask for something else, so note once how your crew's start compares with them. Give times of the same mix with the same admixtures and doses; an accelerator, a retarder or more ash for a cold day makes it another mix. One number stands for all mixes here, and cements differ. At about 45 °F ten concretes with a cement of 1.0% alkalis took 1.2 to 1.4 times as long as told, by how warm their mortar is taken to have been, and followed the rule of thumb that 20 °F less doubles the time. Four of their 20 times came after `latest`. The same mixes with another cement and less water reducer kept to this rule (`keiths_cements`). So test your own mix once at the temperature that you expect: that tells more than any rule, and it is the answer itself, not something for --lab. A test on the other side of 73 °F misleads (`own_second_test`). The range between `earliest` and `latest` is the narrowest that holds nine of ten tests of each set, colder and warmer. On five paving jobs in Texas in summer and fall, mortar beside the road set about a seventh sooner than told (`at_paving_sites`). So on a hot day be ready early, and on a cold one be able to stay late. The time between the two sets, in which a slab is finished, is told much worse than either; on warm concrete it was shorter than told in 45 of 62 tests (`between`). Nothing was tested below 41 °F or above 121 °F, and concrete that freezes before it has set is damaged. Nobody should take down forms, cut joints or let traffic on by this answer: that takes the concrete itself.";

/// When both sets come, in hours above and below a line.
type Times = [(i128, i128); 2];

/// The numbers that count for one question.
struct Asked {
    /// Hundredths of an hour to the initial and to the final set in the laboratory.
    lab: [i64; 2],
    lab_f: i64,
    /// °F in each hour from the mixing on; the last holds on.
    warmth: Option<Vec<i64>>,
}

/// What an hour at each whole °F from the coldest on counts, in millionths of one at 73 °F.
struct Speeds {
    coldest: i64,
    counts: Vec<i128>,
}

impl Speeds {
    fn new(table: &Json, rule: &str) -> Self {
        let counts = items(field(field(table, "speeds"), rule)).iter().map(|n| i128::from(scaled(n))).collect();
        Self { coldest: ends(table, "concrete_f").0, counts }
    }

    fn at(&self, f: i64) -> i128 {
        self.counts[usize::try_from(f - self.coldest).expect("no colder than the tests")]
    }

    /// When the laboratory's hours are made up, or `above`/`below` times as many.
    fn times(&self, asked: &Asked, warmth: &[i64], above: i128, below: i128) -> Times {
        asked.lab.map(|hours| {
            let mut left = i128::from(hours) * self.at(asked.lab_f) * above;
            let mut hour = 0;
            loop {
                let full = 100 * self.at(warmth[hour.min(warmth.len() - 1)]) * below;
                if left <= full {
                    return (i128::try_from(hour).expect("a few hours") * full + left, full);
                }
                left -= full;
                hour += 1;
            }
        })
    }
}

/// Both times in tenths of an hour.
fn rounded(times: Times) -> [i64; 2] {
    times.map(|(n, d)| i64::try_from((20 * n + d) / (2 * d)).expect("a few hundred hours in tenths"))
}

fn row(times: Times) -> Vec<(&'static str, Json)> {
    let [first, last] = rounded(times);
    vec![("initial_hours", tenths(first)), ("final_hours", tenths(last))]
}

/// The time between the two sets that are told, with the range that the rule gives for it.
fn finishing(times: Times, rule: &Json) -> Json {
    let [first, last] = rounded(times);
    let part = |name: &str| tenths(half_up((last - first) * scaled(field(rule, name)), 100));
    Json::obj(vec![
        ("expected", tenths(last - first)),
        ("shortest", part("between_shortest_percent")),
        ("longest", part("between_longest_percent")),
    ])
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

/// The laboratory's two times, as `4.7:6.3`.
fn lab(table: &Json, given: &str) -> Result<[i64; 2], CliError> {
    let form = || {
        CliError::usage("--lab is INITIAL:FINAL in hours with at most two decimals, the final set after the initial")
    };
    let (first, last) = given.split_once(':').ok_or_else(form)?;
    let hours = |part: &str| between(part, "lab", 2, 0, 1000).map_err(|_| form());
    let found = [hours(first)?, hours(last)?];
    if found[0] >= found[1] {
        return Err(form());
    }
    for (hours, (name, input)) in found.into_iter().zip([("Initial", "initial_hours"), ("Final", "final_hours")]) {
        let (least, most) = ends(table, input);
        if hours < 10 * least || hours > 10 * most {
            return Err(refused(format!(
                "{name} set after {} hours in the laboratory is outside of the mixes behind this rule, {} to {} hours",
                text(&decimal(hours, 2)),
                text(&tenths(least)),
                text(&tenths(most))
            )));
        }
    }
    Ok(found)
}

/// The concrete's temperatures, whole °F.
fn warmth(table: &Json, opts: &Options) -> Result<Option<Vec<i64>>, CliError> {
    let (name, given) = match (opts.optional("concrete-f"), opts.optional("hourly-f")) {
        (None, None) => return Ok(None),
        (Some(one), None) => ("concrete-f", vec![one]),
        (None, Some(many)) => ("hourly-f", many.split(',').collect()),
        _ => {
            return Err(CliError::usage(
                "Give the concrete's own temperature once with --concrete-f F, or hour by hour with --hourly-f F,F,…",
            ));
        }
    };
    if given.len() > MOST {
        return Err(CliError::usage(format!("--{name} takes at most {MOST} hours")));
    }
    let found = given.into_iter().map(|f| between(f, name, 0, -100, 300)).collect::<Result<Vec<_>, _>>()?;
    let (coldest, hottest) = ends(table, "concrete_f");
    if let Some(f) = found.iter().find(|f| !(coldest..=hottest).contains(*f)) {
        return Err(refused(format!(
            "Concrete at {f} °F is outside of what was tested, {coldest} to {hottest} °F{}",
            if *f < coldest { ". Colder, it hardly sets, and fresh concrete that freezes is damaged" } else { "" }
        )));
    }
    Ok(Some(found))
}

/// What the command says about one mix.
fn told(table: &Json, opts: &Options) -> Result<Json, CliError> {
    let lab = lab(table, opts.required("lab")?)?;
    let rule = field(table, "rule");
    let lab_f = match opts.optional("lab-f") {
        Some(f) => between(f, "lab-f", 0, -100, 300)?,
        None => scaled(field(rule, "counted_at_f")),
    };
    let (coldest, warmest) = ends(table, "lab_f");
    if !(coldest..=warmest).contains(&lab_f) {
        return Err(refused(format!(
            "The laboratory's times have to come from {coldest} to {warmest} °F, where ASTM C403 has them made, not from {lab_f} °F"
        )));
    }
    let asked = Asked { lab, lab_f, warmth: warmth(table, opts)? };
    let range = i128::from(scaled(field(rule, "range_percent")));
    let speeds = Speeds::new(table, "rule");
    let tell = |speeds: &Speeds, above, below| match &asked.warmth {
        Some(warmth) => Json::obj(row(speeds.times(&asked, warmth, above, below))),
        None => Json::Null,
    };
    let others = ["double_per_20f", "kj_41_5"].map(|name| (name, tell(&Speeds::new(table, name), 100, 100)));
    let by_temperature = items(field(table, "times_as_long"))
        .iter()
        .map(|line| {
            let f = scaled(field(line, "concrete_f"));
            let mut told = vec![("concrete_f", whole(f))];
            told.extend(row(speeds.times(&asked, &[f], 100, 100)));
            Json::obj(told)
        })
        .collect();
    Ok(Json::obj(vec![
        (
            "lab",
            Json::obj(vec![
                ("concrete_f", whole(lab_f)),
                ("initial_hours", decimal(asked.lab[0], 2)),
                ("final_hours", decimal(asked.lab[1], 2)),
            ]),
        ),
        (
            "concrete_f",
            asked.warmth.as_ref().map_or(Json::Null, |all| Json::Arr(all.iter().map(|&f| whole(f)).collect())),
        ),
        ("expected", tell(&speeds, 100, 100)),
        ("earliest", tell(&speeds, 100, range)),
        ("latest", tell(&speeds, range, 100)),
        (
            "between_hours",
            asked.warmth.as_ref().map_or(Json::Null, |all| finishing(speeds.times(&asked, all, 100, 100), rule)),
        ),
        ("other_rules", if asked.warmth.is_some() { Json::obj(others.into()) } else { Json::Null }),
        ("by_temperature", Json::Arr(by_temperature)),
    ]))
}

pub(super) fn setting(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let told = if args.is_empty() { Json::Null } else { told(&table, &opts)? };
    let given = |key: &'static str| (key, field(&table, key).clone());
    Ok(VerbOutput::MixSetting(JsonDocument(Json::obj(vec![
        ("scope", Json::str("SettingOfColdOrWarmConcrete")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("rule"),
        given("tested"),
        given("times_as_long"),
        ("told", told),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
