//! How deep the sea's salt gets into sound concrete, by its mix and its age (plan §44.48, BD-135).
//!
//! `tools/twin/salt_table.py` fits the rule to concretes that stood in the sea, judges it on regions that it was not
//! fitted on, and writes `archive/twin/salt.json`, which is compiled in. The program works out one or two mixes by the
//! same rule, and `tests/mix_salt.rs` holds both to the same answers. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::pour::{between, decimal, nearest, scaled, word};
use super::shock::{tenths, whole};
use super::swing::{ONE, power};
use super::wait::ln;
use super::{CliError, Options, options};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/salt.json");
const NEW: [&str; 5] = ["new-cement", "new-silica", "new-ash", "new-slag", "new-water"];
const VALUED: [&str; 14] = [
    "exposure",
    "cement",
    "silica",
    "ash",
    "ash-class",
    "slag",
    "water",
    "level",
    "cover-in",
    "new-cement",
    "new-silica",
    "new-ash",
    "new-slag",
    "new-water",
];
const YEARS: [i128; 5] = [2, 5, 10, 15, 20];
/// The months in which a cover is looked for: before two years little was measured, and after twenty nothing.
const FIRST_MONTH: i128 = 24;
const LAST_MONTH: i128 = 240;
const LIMITATION: &str = "This tells how deep a level of chloride gets into sound concrete that stands in the sea: under water, in the tide or in the splash, for up to 20 years and down to 2 inches. It is no service life. It says nothing about when steel rusts, how fast, or whether a cover is enough, and which level matters is for you to say: that depends on the steel, the cement and how wet the concrete is. The level is in percent of the weight of cement, silica fume, ash and slag, and counts all chloride that acid dissolves. Cracks undo it. In Florida 0.4% was found deeper than 2 inches in 17 of 41 cores that were taken on cracks, and in 1 of 68 beside them; at the one bridge of cement alone, in all 9 on cracks (`checks.cracks`). Corners and thin members that are wet on two sides are reached sooner. Near the face rain and drying change the salt, so depths below half an inch are rough. How good it is was tried on coasts that the rule was not fitted on (`checks.left_out`). At a level of 0.4% it is off by 16% in Sweden and by 31% in Florida, where one number for all mixes is off by 33% and 41%. In Sweden 10 of 17 slabs had that much salt right to the middle, so they show only that one number tells too little; in the 7 others the rule is off by 24% and one number by 15%. At a level of 1% the rule tells too little in Sweden, and is off by 36%. Two things flatter these numbers: the form of the rule, and how strongly the fit pulls towards zero, were chosen by such trials (`checks.choices`). In Florida 52 cores lay inside of `low_in` to `high_in` and 17 outside, and 16 were too short or too coarsely cut to tell; one number for all mixes did as well (55 and 14), so the range says how far depths scatter, and not that the mix was understood. The better of two different mixes that were more than a fifth apart was named in 75 of 77 pairs in Sweden and in 40 of 51 in Florida, where for most bridges only the least cement and the most water of the specification are known. The coefficient of Life-365 names it as often, and is nearer than this rule in Sweden's cold water, but far too great in Florida's warm water. The range of `new_over_old` held for 7 to 9 of 10 pairs in each region, against 5 with one number; where it reaches past 1, the mixes cannot be told apart. Behind the slag are four concretes with 60 to 80% of it. Class C ash is refused, because only one bridge had it. The seas had 11 to 26 g of chloride in a litre and means of 11 to 24 °C; colder, hotter and brackish water was not measured. Road decks are refused: in Virginia, decks of one specification took up salt at rates 15 times apart (`checks.decks`). So is concrete that only the sea's wind reaches. No answer here qualifies a mix or a cover: the specification, tests of the mix and the engineer in charge do.";

/// What goes into a cubic yard, in whole pounds.
#[derive(PartialEq)]
struct Mix {
    cement: i128,
    silica: i128,
    ash: i128,
    slag: i128,
    water: i128,
}

impl Mix {
    /// Cement, silica fume, ash and slag.
    fn total(&self) -> i128 {
        self.cement + self.silica + self.ash + self.slag
    }

    /// Which water ratios were measured is told for each of these apart. None for slag with ash or silica fume.
    fn kind(&self) -> Option<(&'static str, &'static str)> {
        match (self.silica > 0, self.ash > 0, self.slag > 0) {
            (false, false, false) => Some(("water_ratio_cement_alone", "Cement alone was")),
            (true, false, false) => Some(("water_ratio_silica", "Mixes with silica fume were")),
            (false, true, false) => Some(("water_ratio_ash", "Mixes with ash were")),
            (true, true, false) => Some(("water_ratio_silica_and_ash", "Mixes with silica fume and ash were")),
            (false, false, true) => Some(("water_ratio_slag", "Mixes with slag were")),
            _ => None,
        }
    }

    /// `level` is in hundredths of a percent.
    fn described(&self, level: i128) -> Vec<(&'static str, Json)> {
        let pounds = |n: i128| whole(nearest(n, 1));
        let percent = |part: i128| whole(nearest(100 * part, self.total()));
        vec![
            ("cement_lb", pounds(self.cement)),
            ("silica_lb", pounds(self.silica)),
            ("ash_lb", pounds(self.ash)),
            ("slag_lb", pounds(self.slag)),
            ("water_lb", pounds(self.water)),
            ("cementitious_lb", pounds(self.total())),
            ("water_ratio", decimal(nearest(100 * self.water, self.total()), 2)),
            ("silica_percent", percent(self.silica)),
            ("ash_percent", percent(self.ash)),
            ("slag_percent", percent(self.slag)),
            ("level_lb", decimal(nearest(level * self.total(), 100), 2)),
        ]
    }
}

/// The numbers of the table: hundredths where they have a point, or else percent.
struct Rule<'a>(&'a Json);

impl Rule<'_> {
    fn digits(&self, key: &str) -> i128 {
        i128::from(scaled(field(self.0, key)))
    }

    /// A number with two decimals in billionths.
    fn billionths(&self, key: &str) -> i128 {
        self.digits(key) * (ONE / 100)
    }

    /// The logarithm of the coefficient that, held for so many months, gives the profile at that age. In billionths, of
    /// 10⁻¹² m²/s.
    fn logarithm(&self, mix: &Mix, months: i128) -> i128 {
        let total = mix.total();
        let wetter = 100 * mix.water - self.digits("from_water_ratio") * total;
        let mut out = self.billionths("level") + (self.billionths("water_ratio") * wetter).div_euclid(100 * total);
        for (name, cap, part) in [
            ("silica", "silica_counts_to_percent", mix.silica),
            ("ash", "ash_counts_to_percent", mix.ash),
            ("slag", "slag_counts_to_percent", mix.slag),
        ] {
            let most = self.digits(cap) * total;
            out += (self.billionths(name) * most.min(100 * part)).div_euclid(most);
        }
        out - self.billionths("years") * ln(months, 12) / ONE
    }
}

/// Where a level lies in one mix.
struct Front<'a> {
    rule: Rule<'a>,
    /// Where erfc is the level's part of the surface's chloride, in billionths.
    inverse: i128,
    /// How far the depth may be off: its logarithm, in billionths.
    half: i128,
}

impl Front<'_> {
    /// In micrometres. A depth that is off by a factor is a coefficient that is off by its square.
    fn depth(&self, mix: &Mix, months: i128, off: i128) -> i128 {
        // 4 D t in millionths of a millimetre, squared.
        let square = 1_262_304 * power(self.rule.logarithm(mix, months) + 2 * off) * months / 120;
        square.isqrt() * self.inverse / (ONE * 1000)
    }

    /// The first month in which the level is that deep, as years rounded up to a tenth.
    fn reaches(&self, mix: &Mix, cover: i128, off: i128) -> Json {
        let Some(months) = (FIRST_MONTH..=LAST_MONTH).find(|&months| self.depth(mix, months, off) >= cover) else {
            return Json::Null;
        };
        Json::obj(vec![
            ("years", tenths(nearest((10 * months + 11) / 12, 1))),
            ("at_most", Json::Bool(months == FIRST_MONTH)),
        ])
    }

    fn told(&self, mix: &Mix, level: i128, cover: Option<i128>, deepest: i128) -> Json {
        let inches = |months: i128, off: i128| {
            let depth = self.depth(mix, months, off);
            if depth > deepest { Json::Null } else { tenths(nearest(depth, 2540)) }
        };
        let by_age = YEARS
            .iter()
            .map(|&years| {
                Json::obj(vec![
                    ("years", whole(nearest(years, 1))),
                    ("expected_in", inches(12 * years, 0)),
                    ("low_in", inches(12 * years, -self.half)),
                    ("high_in", inches(12 * years, self.half)),
                ])
            })
            .collect();
        let mut out = mix.described(level);
        out.push(("by_age", Json::Arr(by_age)));
        out.push((
            "reaches_cover",
            cover.map_or(Json::Null, |cover| {
                Json::obj(vec![
                    ("soonest", self.reaches(mix, cover, self.half)),
                    ("expected", self.reaches(mix, cover, 0)),
                    ("latest", self.reaches(mix, cover, -self.half)),
                ])
            }),
        ));
        Json::obj(out)
    }
}

/// The least and the most of one input that was measured, as they are written.
fn ends<'a>(table: &'a Json, input: &str) -> (&'a Json, &'a Json) {
    let row = items(field(table, "tested")).iter().find(|row| text(field(row, "input")) == input);
    let row = row.expect("the compiled salt table has this input");
    (field(row, "least"), field(row, "most"))
}

fn refused(what: String) -> CliError {
    CliError::domain(RefusalCode::OutsideValidityBox, what)
}

/// Refuses a mix that is unlike all that stood in the sea.
fn measured(table: &Json, mix: &Mix, which: &str) -> Result<(), CliError> {
    let all = mix.total();
    // Whether n/d lies between the ends, which are written without their points.
    let inside = |n: i128, d: i128, input: &str| {
        let (least, most) = ends(table, input);
        n >= i128::from(scaled(least)) * d && n <= i128::from(scaled(most)) * d
    };
    let range = |input: &str| {
        let (least, most) = ends(table, input);
        format!("{} to {}", text(least), text(most))
    };
    if !inside(all, 1, "binder_lb") {
        return Err(refused(format!(
            "The {which} mix has {all} lb of cement, silica fume, ash and slag. Mixes with {} lb were measured",
            range("binder_lb")
        )));
    }
    let Some((input, kind)) = mix.kind() else {
        return Err(refused(format!(
            "The {which} mix has slag together with ash or silica fume. No such mix was measured"
        )));
    };
    if !inside(100 * mix.water, all, input) {
        return Err(refused(format!(
            "The {which} mix has {} lb of water for {all} lb of cement, silica fume, ash and slag. {kind} measured with {} lb of water for each",
            mix.water,
            range(input)
        )));
    }
    for (part, input, name) in [
        (mix.silica, "silica_percent", "silica fume"),
        (mix.ash, "ash_percent", "ash"),
        (mix.slag, "slag_percent", "slag"),
    ] {
        if part > 0 && !inside(100 * part, all, input) {
            return Err(refused(format!(
                "The {which} mix has {part} lb of {name} in {all} lb of cement, silica fume, ash and slag. Mixes with {}% were measured, and mixes without any",
                range(input)
            )));
        }
    }
    if mix.silica > 0 && mix.ash > 0 && !inside(100 * (mix.silica + mix.ash), all, "silica_and_ash_percent") {
        return Err(refused(format!(
            "The {which} mix has {} lb of silica fume and ash in {all} lb of cement, silica fume, ash and slag. Mixes with {}% of both together were measured",
            mix.silica + mix.ash,
            range("silica_and_ash_percent")
        )));
    }
    Ok(())
}

/// A number with at most two decimals, in hundredths, that has to lie inside of what was measured.
fn within(table: &Json, given: &str, name: &str, input: &str, why: &str) -> Result<i64, CliError> {
    let found = between(given, name, 2, 0, 100)?;
    let (least, most) = ends(table, input);
    if (scaled(least)..=scaled(most)).contains(&found) {
        return Ok(found);
    }
    Err(refused(format!("--{name} {given} is outside of {} to {}. {why}", text(least), text(most))))
}

/// What the command says about one question.
fn told(table: &Json, opts: &Options) -> Result<Json, CliError> {
    let exposure = word(opts, "exposure", &["sea", "deck", "sea-air"])?;
    let pounds = |name: &str, usual: Option<i128>| match (opts.optional(name), usual) {
        (None, Some(usual)) => Ok(usual),
        _ => between(opts.required(name)?, name, 0, 0, 5000).map(i128::from),
    };
    let old = Mix {
        cement: pounds("cement", None)?,
        silica: pounds("silica", Some(0))?,
        ash: pounds("ash", Some(0))?,
        slag: pounds("slag", Some(0))?,
        water: pounds("water", None)?,
    };
    let new = Mix {
        cement: pounds("new-cement", Some(old.cement))?,
        silica: pounds("new-silica", Some(old.silica))?,
        ash: pounds("new-ash", Some(old.ash))?,
        slag: pounds("new-slag", Some(old.slag))?,
        water: pounds("new-water", Some(old.water))?,
    };
    if new == old && NEW.iter().any(|name| opts.optional(name).is_some()) {
        return Err(CliError::usage("The new mix is the same as the other one"));
    }
    let class = if opts.optional("ash-class").is_some() { Some(word(opts, "ash-class", &["F", "C"])?) } else { None };
    if class.is_some() != (old.ash + new.ash > 0) {
        return Err(CliError::usage("--ash-class goes with ash in one of the two mixes, and ash needs it"));
    }
    let level = within(
        table,
        opts.required("level")?,
        "level",
        "level_percent",
        "It is percent of the weight of cement, silica fume, ash and slag. Less is hard to tell from what the concrete had from the start, and for more the rule was not tried",
    )?;
    let cover = match opts.optional("cover-in") {
        None => None,
        Some(given) => Some(within(
            table,
            given,
            "cover-in",
            "cover_in",
            "In sound concrete hardly any core had the salt deeper than that, so nothing shows whether the rule holds there. `new_over_old` compares two mixes without a cover",
        )?),
    };
    if exposure == "deck" {
        let decks = items(field(field(table, "checks"), "decks"));
        let alike = decks.iter().find(|row| text(field(row, "specified_water_ratio")) == "0.45");
        let said = |key: &str| text(field(alike.expect("the compiled salt table has these decks"), key));
        return Err(refused(format!(
            "Road decks are not told from their mix. In Virginia {} decks with one specification, no ash and no slag took up salt at rates from {} to {} · 10⁻¹² m²/s. Take cores",
            said("decks"),
            said("least"),
            said("most")
        )));
    }
    if exposure == "sea-air" {
        return Err(refused(
            "Concrete that only the sea's wind reaches is not told: how much salt comes to it depends on the place, and no such concrete is behind this rule. Take cores"
                .to_owned(),
        ));
    }
    if class == Some("C") {
        return Err(refused("Only one bridge behind this rule had Class C ash. Test the mix".to_owned()));
    }
    measured(table, &old, "first")?;
    if new != old {
        measured(table, &new, "new")?;
    }
    let least = scaled(ends(table, "level_percent").0);
    let at = usize::try_from(level - least).expect("no level below the least");
    let rule = Rule(field(table, "rule"));
    let front = Front {
        inverse: i128::from(scaled(&items(field(table, "erfc_inverse"))[at])),
        half: rule.billionths("half_width"),
        rule,
    };
    let (level, cover) = (i128::from(level), cover.map(|cover| 254 * i128::from(cover)));
    let deepest = front.rule.digits("deepest_in") * 2540;
    let mix = |mix: &Mix| front.told(mix, level, cover, deepest);
    let (mut other, mut ratio) = (Json::Null, Json::Null);
    if new != old {
        let apart = (front.rule.logarithm(&new, 12) - front.rule.logarithm(&old, 12)).div_euclid(2);
        let room = front.rule.billionths("ratio_half_width");
        let times = |off: i128| decimal(nearest(power(apart + off), ONE / 100), 2);
        other = mix(&new);
        ratio = Json::obj(vec![("expected", times(0)), ("low", times(-room)), ("high", times(room))]);
    }
    let hundredths = |n: i128| decimal(nearest(n, 1), 2);
    Ok(Json::obj(vec![
        ("level_percent", hundredths(level)),
        ("cover_in", cover.map_or(Json::Null, |cover| hundredths(cover / 254))),
        ("mix", mix(&old)),
        ("new", other),
        ("new_over_old", ratio),
    ]))
}

pub(super) fn salt(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let table = Json::parse(TABLE).expect("the compiled salt table is JSON");
    let told = if args.is_empty() { Json::Null } else { told(&table, &opts)? };
    let given = |key: &'static str| (key, field(&table, key).clone());
    let mixes = if args.is_empty() { given("mixes") } else { ("mixes", Json::Null) };
    Ok(VerbOutput::MixSalt(JsonDocument(Json::obj(vec![
        ("scope", Json::str("SaltInSoundConcreteInTheSea")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("rule"),
        given("tested"),
        ("told", told),
        mixes,
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
