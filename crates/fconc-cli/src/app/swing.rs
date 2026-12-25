//! Which kilns and which ports give way when the demand for cement changes for years (plan §44.37, BD-124).
//!
//! `tools/twin/swing_table.py` fits two numbers to USGS's yearbooks, judges them on years that they were not fitted on,
//! and writes `archive/twin/swing.json`, which is compiled in. The program answers the same questions, and
//! `tests/twin_swing.rs` holds both to the same tons. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::shock::{half_up, percent, whole};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/swing.json");
/// A factor of one.
pub(super) const ONE: i128 = 1_000_000_000;
/// Room for a source's share in an area. The tons of all areas times this stay below a tenth of the largest `i128`.
const WIDE: i128 = 10_i128.pow(29);
const LIMITATION: &str = "`swung` is what the kilns and ports would have sent in `year` if buyers had wanted so much more or less for years, by a rule with two numbers for the whole country. It is no forecast of demand. The rule was fitted on some years and judged on others (`checks.fits`). There it puts fewer tons in the wrong district or port than the other rules. For the two sums, of all kilns and of all ports, `follow`, which knows no places, was a little nearer since 2013 and much farther off before. In the years named in `years_worse` another rule was nearer, and no change at all was in the latest ones. In the crash of 2009 and in the growth until 2022 the rule has the kilns make too much (`checks.swings`). Single ports are often far off: `miss` is a source's mean error in percent of its tons. The rule says that a district with idle kilns keeps more of its sales, and not why: cheaper cement would look so, and so would importers who ask more or stay away. The prices that were paid (`fconc twin price`) do not decide it. Other pairs of numbers fit nearly as well and give other answers (`checks.near`). Freight is at rates of 2024 for grain in trucks and barges and at the mean of the waybills for trains. The rule knows no owners, though a company that has kilns and terminals chooses which of them rests. Nor does it know contracts, duties, or what a ship costs, and it lets no new port open. It cannot say what a duty, a new kiln or a closed one would do: `checks.not_asked` shows that the years do not bear that out. Districts in `too_full` would have to make more than their capacity, so others would send part of that cement. For the first months after a change ask `fconc twin shock`. No row says what one plant made or shipped.";

pub(super) fn number(value: &Json) -> i64 {
    text(value).parse().expect("a compiled table holds whole numbers")
}

pub(super) fn numbers(value: &Json) -> Vec<i64> {
    items(value).iter().map(number).collect()
}

/// e to the x, both in billionths, by the same steps as in the program that built the table.
pub(super) fn power(x: i128) -> i128 {
    let y = x.div_euclid(256);
    let (mut term, mut total) = (ONE, ONE);
    for n in 1..=6 {
        term = (term * y).div_euclid(ONE * n);
        total += term;
    }
    for _ in 0..8 {
        total = total * total / ONE;
    }
    total
}

/// The freight from each source to each area in cents a ton.
pub(super) fn costs() -> Vec<Vec<i64>> {
    let table = Json::parse(TABLE).expect("the compiled swing table is JSON");
    items(field(&table, "origins")).iter().map(|o| numbers(field(o, "cents"))).collect()
}

/// What each source's freight to each area does to its sales there, in billionths of those of the nearest source.
pub(super) fn nearness(cost: &[Vec<i64>], freight: i128) -> Vec<Vec<i128>> {
    let areas = 0..cost[0].len();
    let least: Vec<i64> =
        areas.map(|area| cost.iter().map(|row| row[area]).min().expect("the table has sources")).collect();
    let near = |(cents, least): (&i64, &i64)| power((i128::from(least - cents) * ONE).div_euclid(100 * freight));
    cost.iter().map(|row| row.iter().zip(&least).map(near).collect()).collect()
}

/// Tons that each source sends if the areas split their demand by pull and freight.
pub(super) fn sent(near: &[Vec<i128>], pull: &[i128], demand: &[i64]) -> Vec<i128> {
    let part = |(area, tons): (usize, &i64)| {
        let all: i128 = pull.iter().zip(near).map(|(p, near)| p * near[area]).sum();
        i128::from(*tons) * WIDE / all.max(1)
    };
    let part: Vec<i128> = demand.iter().enumerate().map(part).collect();
    let share =
        |(p, near): (&i128, &Vec<i128>)| p * near.iter().zip(&part).map(|(n, part)| n * part).sum::<i128>() / WIDE;
    pull.iter().zip(near).map(share).collect()
}

/// The sources and the areas of the table's year.
struct World {
    near: Vec<Vec<i128>>,
    pull: Vec<i128>,
    /// Clinker made and what could be made, by district.
    made: Vec<i128>,
    capacity: Vec<i128>,
    /// The kilns' cement of the year.
    cement: i128,
    /// Dollars a ton that change a source's sales by the factor e, and what a full kiln pulls less than an idle one.
    freight: i128,
    idle: i128,
}

impl World {
    fn new(table: &Json) -> Self {
        let origins = items(field(table, "origins"));
        let freight = i128::from(number(field(table, "freight")));
        let kilns = || origins.iter().filter(|o| text(field(o, "kind")) == "kilns");
        let of = |o: &Json, key: &str| i128::from(number(field(o, key)));
        Self {
            near: nearness(&costs(), freight),
            pull: origins.iter().map(|o| of(o, "pull")).collect(),
            made: kilns().map(|o| of(o, "tons")).collect(),
            capacity: kilns().map(|o| of(o, "capacity")).collect(),
            cement: of(table, "cement"),
            freight,
            idle: of(table, "use"),
        }
    }

    /// Tons that each source sends and the use of each district's capacity in billionths, once pull and use fit.
    fn settled(&self, demand: &[i64]) -> (Vec<i128>, Vec<i128>) {
        let clinker: i128 = self.made.iter().sum();
        let before: Vec<i128> = self.made.iter().zip(&self.capacity).map(|(made, most)| made * ONE / most).collect();
        let mut now = before.clone();
        for _ in 0..1000 {
            let mut pull = self.pull.clone();
            for ((pull, now), before) in pull.iter_mut().zip(&now).zip(&before) {
                *pull = *pull * power((-self.idle * (now - before)).div_euclid(self.freight)) / ONE;
            }
            let sent = sent(&self.near, &pull, demand);
            let found: Vec<i128> = sent
                .iter()
                .zip(&self.capacity)
                .map(|(tons, most)| tons * clinker * ONE / (self.cement * most))
                .collect();
            if found.iter().zip(&now).all(|(found, now)| (found - now).abs() < 20_000) {
                return (sent, found);
            }
            for (now, found) in now.iter_mut().zip(&found) {
                let whole = 5 * self.freight * ONE;
                *now += ((found - *now) * whole).div_euclid(whole + 3 * self.idle * found);
            }
        }
        // `test_every_question_settles` in tools/twin/test_swing_table.py asks for the ends of what can be asked.
        unreachable!("pull and use settle for every demand that can be asked about")
    }
}

pub(super) fn tons(n: i128) -> i64 {
    i64::try_from(n).expect("tons of cement fit")
}

/// The tons before and after of some sources, and the change in percent.
fn totals(rows: &[(i64, i64)]) -> Json {
    let before: i64 = rows.iter().map(|(before, _)| before).sum();
    let after: i64 = rows.iter().map(|(_, after)| after).sum();
    Json::obj(vec![
        ("before", whole(before)),
        ("after", whole(after)),
        ("change_percent", percent(after - before, before)),
    ])
}

/// What each source sends if the demand of the areas, or of one, changes by so many percent.
fn swung(table: &Json, change: i64, area: Option<&str>) -> Json {
    let world = World::new(table);
    let areas: Vec<(&str, i64)> = items(field(table, "areas"))
        .iter()
        .map(|row| {
            let [name, tons] = items(row) else { panic!("the compiled swing table pairs an area with its tons") };
            (text(name), number(tons))
        })
        .collect();
    let demand: Vec<i64> = areas.iter().map(|(_, tons)| *tons).collect();
    let asked: Vec<i64> = areas
        .iter()
        .map(|(name, tons)| if area.is_none_or(|area| area == *name) { tons * (100 + change) / 100 } else { *tons })
        .collect();
    let (first, was) = world.settled(&demand);
    let (then, now) = world.settled(&asked);
    let kilns = world.capacity.len();
    let (mut moved, mut rows, mut too_full) = (Vec::new(), Vec::new(), Vec::new());
    for (i, origin) in items(field(table, "origins")).iter().enumerate() {
        let name = field(origin, "name");
        let before = number(field(origin, "tons"));
        // The rule gives the change, and USGS's count is what it changes.
        let more = match world.capacity.get(i) {
            Some(most) => now[i] * most / ONE - was[i] * most / ONE,
            None => then[i] - first[i],
        };
        let after = before + tons(more);
        let mut used = Json::Null;
        if let Some(most) = world.capacity.get(i).map(|most| tons(*most)) {
            used = Json::Arr(vec![percent(before, most), percent(after, most)]);
            if half_up(after * 1000, most) > 1000 {
                too_full.push(name.clone());
            }
        }
        moved.push((before, after));
        rows.push(Json::obj(vec![
            ("name", name.clone()),
            ("kind", field(origin, "kind").clone()),
            ("before", whole(before)),
            ("after", whole(after)),
            ("change_percent", percent(after - before, before)),
            ("use", used),
        ]));
    }
    let gone =
        |part: std::ops::Range<usize>| tons(then[part.clone()].iter().sum::<i128>() - first[part].iter().sum::<i128>());
    // Both without their sign, which is that of `change`: `percent` takes no part of less than nothing.
    let (by_kilns, by_all) = (gone(0..kilns) * change.signum(), gone(0..first.len()) * change.signum());
    Json::obj(vec![
        ("percent", whole(change)),
        ("area", area.map_or(Json::Null, Json::str)),
        ("demand", Json::Arr(vec![whole(demand.iter().sum()), whole(asked.iter().sum())])),
        ("clinker", totals(&moved[..kilns])),
        ("imports", totals(&moved[kilns..])),
        ("kilns_part", percent(by_kilns, by_all)),
        ("too_full", Json::Arr(too_full)),
        ("origins", Json::Arr(rows)),
    ])
}

pub(super) fn swing(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["percent", "area"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled swing table is JSON");
    let area = opts.optional("area");
    let answer = match opts.optional("percent") {
        None if area.is_some() => return Err(CliError::usage("--area goes with --percent")),
        None => Json::Null,
        Some(given) => {
            let change = given.parse::<i64>().ok();
            let change = change.filter(|n| n.to_string() == given && (1..=50).contains(&n.unsigned_abs()));
            let change =
                change.ok_or_else(|| CliError::usage("--percent is a whole number from -50 to 50, and not 0"))?;
            if let Some(name) = area {
                let known = items(field(&table, "areas")).iter().any(|row| text(&items(row)[0]) == name);
                if !known {
                    let words = format!("No area is called {name:?}; fconc twin swing lists them under `areas`");
                    return Err(CliError::usage(words));
                }
            }
            swung(&table, change, area)
        }
    };
    let given = |key: &'static str| (key, field(&table, key).clone());
    let origin = |origin: &Json| {
        Json::obj(["name", "kind", "tons", "capacity", "miss"].map(|key| (key, field(origin, key).clone())).to_vec())
    };
    Ok(VerbOutput::TwinSwing(JsonDocument(Json::obj(vec![
        ("scope", Json::str("WhoGivesWayOverYears")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("year"),
        given("freight"),
        given("use"),
        given("areas"),
        ("origins", Json::Arr(items(field(&table, "origins")).iter().map(origin).collect())),
        given("left_out"),
        given("left_out_percent"),
        given("at_odds"),
        ("swung", answer),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
