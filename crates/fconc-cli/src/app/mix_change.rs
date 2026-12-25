//! What a changed mix does to the strength of concrete at 28 days (plan §44.40, BD-127).
//!
//! `tools/twin/mix_table.py` fits three numbers to measured strengths, judges them on tests that they were not fitted on,
//! and writes `archive/twin/mix.json`, which is compiled in. The program works out one change by the same rule, and
//! `tests/mix_change.rs` holds both to the same answers. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::pour::{between, decimal, nearest, scaled, word};
use super::shock::{tenths, whole};
use super::swing::{ONE, power};
use super::{CliError, Options, options};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/mix.json");
const NEW: [&str; 4] = ["new-cement", "new-slag", "new-ash", "new-water"];
const VALUED: [&str; 11] = [
    "cement",
    "slag",
    "ash",
    "ash-class",
    "water",
    "psi",
    "new-cement",
    "new-slag",
    "new-ash",
    "new-water",
    "need-psi",
];
const LIMITATION: &str = "This tells what a change of the mix does to the strength at 28 days, and starts from a strength that was tested. It holds for the same cement, slag, ash, stone and sand, the same kind of admixture, and as much air. Where one of these changes too, it does not hold. The three numbers of the rule were fitted together on laboratory specimens. Other sets of tests give other numbers (`checks.fitted_on`), and they are no factors for a limit on the water ratio. About eight of ten tested changes ended inside of `eight_of_ten_psi`, or more. The US mixes that were made weaker and ended outside were nearly all below the low end (`weaker` in `checks`). For ash in place of cement alone there are 13 swaps in four US reports. Pounds and water stayed the same, and the air within 1.5 points, only in two of them (`swaps`). The one with half ash lost far more than the rule tells; so much is refused, and `checks` leaves it out. Between two mixes of cement alone the answer comes from ACI's table, which was nearer than the rule (`checks.cement_alone`). For more or less slag and nothing else the rule was about as far off as that table (`checks.by_change`). Slag in place of cement alone is refused, because laboratories found from a quarter less strength to a fifth more. Class C ash is refused too: no mix that is known to have it is behind the rule, and most studies are listed without the class of their ash. `early` comes from one laboratory in Illinois, at 22 °C; cold concrete is slower. Give `--need-psi` as the average that tests must reach, which is more than the specified strength. The least amounts of cement keep the new mix's water and shares. They say nothing about whether the concrete can be placed, how long it lasts or how much it shrinks. Against frost, salt or sulfate a specification may set a highest water ratio and limit slag and ash. No answer here qualifies a mix: trial batches or field records do.";

/// What goes into a cubic yard, in whole pounds.
struct Mix {
    cement: i128,
    slag: i128,
    ash: i128,
    water: i128,
}

/// The numbers of the table: hundredths, percent, percent, hundredths of ln(strength), and billionths.
struct Rule {
    water: i128,
    slag: i128,
    ash: i128,
    /// Half the width of the range between two blends, and where one mix is cement alone.
    blends: i128,
    cement_alone: i128,
    /// It is never less than this part of the change.
    of_change: i128,
    aci: Vec<(i128, i128)>,
}

/// A number of the table without its point.
fn digits(value: &Json) -> i128 {
    i128::from(scaled(value))
}

impl Mix {
    /// Cement, slag and ash.
    fn total(&self) -> i128 {
        self.cement + self.slag + self.ash
    }

    /// A part for each pound of cement, slag and ash, in billionths.
    fn ratio(&self, part: i128) -> i128 {
        part * ONE / self.total()
    }

    fn is_cement_alone(&self) -> bool {
        self.slag == 0 && self.ash == 0
    }

    fn described(&self) -> Vec<(&'static str, Json)> {
        let percent = |part: i128| whole(nearest(100 * part, self.total()));
        let pounds = |n: i128| whole(nearest(n, 1));
        vec![
            ("cement_lb", pounds(self.cement)),
            ("slag_lb", pounds(self.slag)),
            ("ash_lb", pounds(self.ash)),
            ("water_lb", pounds(self.water)),
            ("cementitious_lb", pounds(self.total())),
            ("water_ratio", decimal(nearest(100 * self.water, self.total()), 2)),
            ("slag_percent", percent(self.slag)),
            ("ash_percent", percent(self.ash)),
        ]
    }
}

impl Rule {
    fn new(table: &Json) -> Self {
        let rule = field(table, "rule");
        let width = field(table, "width");
        let row = |row: &Json| (digits(field(row, "water_ratio")) * (ONE / 100), digits(field(row, "ln")));
        Self {
            water: digits(field(rule, "water")),
            slag: digits(field(rule, "slag_percent")),
            ash: digits(field(rule, "ash_percent")),
            blends: digits(field(width, "blends")),
            cement_alone: digits(field(width, "cement_alone")),
            of_change: digits(field(width, "of_change")),
            aci: items(field(table, "aci")).iter().map(row).collect(),
        }
    }

    /// Water over what counts as cement, in billionths.
    fn worth(&self, mix: &Mix) -> i128 {
        100 * mix.water * ONE / (100 * mix.cement + self.slag * mix.slag + self.ash * mix.ash)
    }

    /// The logarithm of the new strength over the tested one, and how far around it eight of ten were, in billionths.
    fn change(&self, old: &Mix, new: &Mix) -> (i128, i128) {
        let (was, is) = (old.is_cement_alone(), new.is_cement_alone());
        let ln = if was && is {
            self.table(new) - self.table(old)
        } else {
            -(self.water * (self.worth(new) - self.worth(old))).div_euclid(100)
        };
        let least = if was || is { self.cement_alone } else { self.blends };
        (ln, (least * ONE).max(self.of_change * ln.abs()) / 100)
    }

    /// The logarithm of the strength in ACI's table, in billionths.
    fn table(&self, mix: &Mix) -> i128 {
        let at = mix.ratio(mix.water);
        let inner = &self.aci[1..self.aci.len() - 1];
        let n = inner.iter().position(|(ratio, _)| at < *ratio).unwrap_or(inner.len());
        let ((r0, y0), (r1, y1)) = (self.aci[n], self.aci[n + 1]);
        y0 + ((y1 - y0) * (at - r0)).div_euclid(r1 - r0)
    }
}

/// Refuses a mix that is unlike all that were tested.
fn tried(table: &Json, mix: &Mix, which: &str) -> Result<(), CliError> {
    let (all, plain) = (mix.total(), mix.is_cement_alone());
    let (kind, stuff) = if plain { ("Cement alone was", "cement") } else { ("Blends were", "cement, slag and ash") };
    let of_all = |part: i128, name: &str| format!("{part} lb of {name} in {all} lb of {stuff}");
    for row in items(field(table, "tested")) {
        let (n, d, said, unit) = match (text(field(row, "input")), plain) {
            ("cementitious_lb", false) | ("cement_alone_lb", true) => (all, 1, format!("{all} lb of {stuff}"), " lb"),
            ("water_ratio", false) | ("cement_alone_water_ratio", true) => (
                100 * mix.water,
                all,
                format!("{} lb of water for {all} lb of {stuff}", mix.water),
                " lb of water for each",
            ),
            ("slag_percent", false) => (100 * mix.slag, all, of_all(mix.slag, "slag"), "%"),
            ("ash_percent", false) => (100 * mix.ash, all, of_all(mix.ash, "ash"), "%"),
            ("cement_percent", false) => (100 * mix.cement, all, of_all(mix.cement, "cement"), "%"),
            _ => continue, // for the other kind of mix, or for a change
        };
        let (least, most) = (field(row, "least"), field(row, "most"));
        if n < digits(least) * d || n > digits(most) * d {
            return Err(CliError::domain(
                RefusalCode::OutsideValidityBox,
                format!("The {which} mix has {said}. {kind} tested with {} to {}{unit}", text(least), text(most)),
            ));
        }
    }
    Ok(())
}

/// The least and the most of one input among the measured mixes.
fn ends(table: &Json, input: &str) -> (i128, i128) {
    let row = items(field(table, "tested")).iter().find(|row| text(field(row, "input")) == input);
    let row = row.expect("the compiled mix table has this input");
    (digits(field(row, "least")), digits(field(row, "most")))
}

/// Whether the water ratio changes by more than so many hundredths.
fn moved(old: &Mix, new: &Mix, far: i128) -> bool {
    100 * (new.water * old.total() - old.water * new.total()).abs() > far * old.total() * new.total()
}

/// By how many hundredths the water ratio changed at most in the changes that were tested.
fn farthest(table: &Json, old: &Mix, new: &Mix) -> i128 {
    let plain = old.is_cement_alone() && new.is_cement_alone();
    ends(table, if plain { "cement_alone_water_ratio_change" } else { "water_ratio_change" }).1
}

/// The fewest whole pounds of cement, slag and ash, with the new mix's water and shares, that reach the strength needed:
/// by the middle of the answer, or by its low end.
fn least(table: &Json, rule: &Rule, old: &Mix, new: &Mix, psi: i128, need: i128, low: bool) -> Json {
    let [pounds, water] = if new.is_cement_alone() {
        ["cement_alone_lb", "cement_alone_water_ratio"]
    } else {
        ["cementitious_lb", "water_ratio"]
    };
    let ((few, many), (thin, thick)) = (ends(table, pounds), ends(table, water));
    let (all, far) = (new.total(), farthest(table, old, new));
    let mut first = None;
    for pounds in few..=many {
        // The same shares of so many pounds: everything times the new total, so that nothing is rounded.
        let trial =
            Mix { cement: new.cement * pounds, slag: new.slag * pounds, ash: new.ash * pounds, water: new.water * all };
        let hundred = 100 * trial.water;
        if hundred < thin * trial.total() || hundred > thick * trial.total() || moved(old, &trial, far) {
            continue;
        }
        let first = *first.get_or_insert(pounds);
        let (ln, half) = rule.change(old, &trial);
        if psi * power(if low { ln - half } else { ln }) >= need * ONE {
            return Json::obj(vec![
                ("cementitious_lb", whole(nearest(pounds, 1))),
                ("cement_lb", whole(nearest(trial.cement, all))),
                ("slag_lb", whole(nearest(trial.slag, all))),
                ("ash_lb", whole(nearest(trial.ash, all))),
                ("water_ratio", decimal(nearest(100 * new.water, pounds), 2)),
                ("is_fewest_tried", Json::Bool(pounds == first)),
            ]);
        }
    }
    Json::Null
}

/// What the command says about one change.
fn told(table: &Json, opts: &Options) -> Result<Json, CliError> {
    let pounds = |name: &str, usual: Option<i128>| match (opts.optional(name), usual) {
        (None, Some(usual)) => Ok(usual),
        _ => between(opts.required(name)?, name, 0, 0, 5000).map(i128::from),
    };
    let old = Mix {
        cement: pounds("cement", None)?,
        slag: pounds("slag", Some(0))?,
        ash: pounds("ash", Some(0))?,
        water: pounds("water", None)?,
    };
    let new = Mix {
        cement: pounds("new-cement", Some(old.cement))?,
        slag: pounds("new-slag", Some(old.slag))?,
        ash: pounds("new-ash", Some(old.ash))?,
        water: pounds("new-water", Some(old.water))?,
    };
    let strength = |name: &str| between(opts.required(name)?, name, 0, 1000, 20_000).map(i128::from);
    let psi = strength("psi")?;
    let need = if opts.optional("need-psi").is_some() { Some(strength("need-psi")?) } else { None };
    if need.is_none() && NEW.iter().all(|name| opts.optional(name).is_none()) {
        return Err(CliError::usage(
            "Say what changes, with --new-cement, --new-slag, --new-ash or --new-water, or what is needed, with --need-psi",
        ));
    }
    let class = if opts.optional("ash-class").is_some() { Some(word(opts, "ash-class", &["F", "C"])?) } else { None };
    if class.is_some() != (old.ash + new.ash > 0) {
        return Err(CliError::usage("--ash-class goes with ash in one of the two mixes, and ash needs it"));
    }
    let refused = |what: String| Err(CliError::domain(RefusalCode::OutsideValidityBox, what));
    if class == Some("C") {
        return refused("Too few of the mixes behind this rule had Class C ash. Test the new mix".to_owned());
    }
    tried(table, &old, "tested")?;
    tried(table, &new, "new")?;
    if (old.is_cement_alone() && new.slag > 0) || (new.is_cement_alone() && old.slag > 0) {
        let found = field(field(table, "checks"), "cement_to_slag");
        let end = |key: &str| text(field(found, key)).trim_start_matches(['-', '+']);
        return refused(format!(
            "One mix has slag and the other is cement alone. US laboratories that put slag in place of cement, and changed nothing else, found from {}% less to {}% more strength. Test the new mix",
            end("least_percent"),
            end("most_percent")
        ));
    }
    let (_, most) = ends(table, "ash_percent_from_cement_alone");
    let rich = [&old, &new].into_iter().find(|mix| 100 * mix.ash > most * mix.total());
    if let Some(rich) = rich.filter(|_| old.is_cement_alone() || new.is_cement_alone()) {
        return refused(format!(
            "One mix is cement alone and the other has {} lb of ash in {} lb. Not even two US reports tested more than {most}% of ash against cement alone. Test the new mix",
            rich.ash,
            rich.total()
        ));
    }
    let far = farthest(table, &old, &new);
    if moved(&old, &new, far) {
        let ratio = |mix: &Mix| decimal(nearest(100 * mix.water, mix.total()), 2);
        return refused(format!(
            "The water for each pound of cement, slag and ash goes from {} to {}. Changes of up to 0.{far:02} were tested. Test the new mix",
            text(&ratio(&old)),
            text(&ratio(&new))
        ));
    }
    let rule = Rule::new(table);
    let (ln, half) = rule.change(&old, &new);
    let [low, middle, high] = [ln - half, ln, ln + half].map(|ln| psi * power(ln));
    let tens = |n: i128| whole(10 * nearest(n, 10 * ONE));
    let aci = psi * power(rule.table(&new) - rule.table(&old));
    let percent = (2 * 1000 * (middle - psi * ONE) + psi * ONE).div_euclid(2 * psi * ONE);
    let early = items(field(table, "early")).iter().find(|row| {
        let [from, to] = items(field(row, "cement_percent")) else { panic!("the compiled mix table holds pairs here") };
        let share = 100 * new.cement;
        new.slag > 0 && digits(from) * new.total() <= share && share < digits(to) * new.total()
    });
    let needed = need.map(|need| {
        Json::obj(vec![
            ("psi", whole(nearest(need, 1))),
            ("expected_reaches", Json::Bool(middle >= need * ONE)),
            ("low_end_reaches", Json::Bool(low >= need * ONE)),
            ("least_for_expected", least(table, &rule, &old, &new, psi, need, false)),
            ("least_for_low_end", least(table, &rule, &old, &new, psi, need, true)),
        ])
    });
    let mut tested = old.described();
    tested.push(("psi", whole(nearest(psi, 1))));
    Ok(Json::obj(vec![
        ("tested", Json::obj(tested)),
        ("new", Json::obj(new.described())),
        ("ash_class", class.map_or(Json::Null, Json::str)),
        ("by", Json::str(if old.is_cement_alone() && new.is_cement_alone() { "aci_table" } else { "rule" })),
        ("expected_psi", tens(middle)),
        ("eight_of_ten_psi", Json::Arr(vec![tens(low), tens(high)])),
        ("change_percent", tenths(i64::try_from(percent).expect("a small number"))),
        ("aci_table_psi", tens(aci)),
        ("cement_change_lb", Json::Str((new.cement - old.cement).to_string())),
        ("early", early.cloned().unwrap_or(Json::Null)),
        ("need", needed.unwrap_or(Json::Null)),
    ]))
}

pub(super) fn change(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let table = Json::parse(TABLE).expect("the compiled mix table is JSON");
    let told = if args.is_empty() { Json::Null } else { told(&table, &opts)? };
    let given = |key: &'static str| (key, field(&table, key).clone());
    let listed = |key: &'static str| if args.is_empty() { given(key) } else { (key, Json::Null) };
    Ok(VerbOutput::MixChange(JsonDocument(Json::obj(vec![
        ("scope", Json::str("StrengthOfAChangedMix")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("reports"),
        given("rule"),
        given("width"),
        given("aci"),
        given("tested"),
        given("early"),
        ("told", told),
        listed("swaps"),
        listed("mixes"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
