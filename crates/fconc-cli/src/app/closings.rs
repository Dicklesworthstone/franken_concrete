//! Which US coal units are due to stop burning coal, and what fly ash that leaves near a county (plan §44.41, BD-128).
//!
//! `tools/twin/closings_table.py` puts EPA's list of units and their closing years beside the ash that each plant sold
//! in 2025, judges earlier editions of that list by the coal that was burned afterwards, and writes
//! `archive/twin/closings.json`, which is compiled in. The program answers the same questions, and
//! `tests/twin_closings.rs` holds both to the same answers. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::pour::between;
use super::shock::{half_up, whole};
use super::{CliError, haul, options, route};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use fconc_world::haul::metres;
use std::collections::{BTreeMap, BTreeSet};

const TABLE: &str = include_str!("../../../../archive/twin/closings.json");
/// The first and the last year for which an answer tells what is left at its end.
const FIRST: i64 = 2025;
const LAST: i64 = 2030;
const LIMITATION: &str = "`left` is no forecast of ash. It takes the listed closings as they stand and lets every other unit sell what it sold in 2025, shared out among a plant's units by their capacity. That a unit goes on selling as much is assumed; nothing here tests it. `sold` rests on EPA's newest list, of November 2025. By EPA's account it holds only closings that owners had filed with EIA for 2030 or sooner; nine units have later years all the same. The list of June 2024 also held closings announced elsewhere, and `sold_if_announced` takes those too where the newest list has no year. Some owners have given them up since, and nothing here tells which. How well earlier lists came true is in `record`: many units stopped later than planned, and others stopped without any plan. Mostly the lists told too much coal to be left, and more so the farther ahead (`by_edition`); an answer for the end of 2030 looks a year further ahead than any that was judged. The record counts a unit past its date as gone. An answer knows more: a unit past its date stays in every year if it burned coal in 2026 (`overdue_percent`; some run on by federal order), and a unit that burned none from January to September 2026 is gone, though one that no plan had ended by then (`idle`) may only be out for repair. Distances are straight lines from the middle of a county. EIA does not say what class an ash has, whether it met ASTM C618, who bought it or for what. Ash of bituminous coal is mostly low in lime and that of subbituminous coal mostly high; lignite and refined coal can give either. The plants in `other_plants` burned coal too, and EIA shows no sale of their ash; nothing here tells whether any of it can be had or is fit for concrete. Plants that sold ash in 2025 without burning coal that year are left out, and so are ash dug from landfills and ponds, imports, slag and natural pozzolans.";

/// Why a unit stops: EPA's newest list has a year for it, only the list of June 2024 has one, or it burned no coal in
/// 2026 though no plan had ended it by then.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Why {
    Announced,
    Due,
    Idle,
}

/// Which closings count: those of the newest list alone, or also those that only the list of June 2024 has.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Plans {
    Filed,
    Announced,
}

/// Tenths of a megawatt; the last year on coal by EPA's newest list, or by that of June 2024 if the newest has none;
/// and whether it burned coal in 2026, if that is known.
struct Unit {
    size: i64,
    due: Option<i64>,
    announced: Option<i64>,
    burns: Option<bool>,
}

/// A plant that sold ash: its row, how far away it is, the short tons it sold in 2025, and its units.
struct Seller<'a> {
    row: &'a Json,
    metres: Option<i64>,
    tons: i64,
    units: Vec<Unit>,
}

impl Unit {
    /// The last year in which it counts as burning coal and why it stops, if anything is known to end it.
    fn end(&self, late: i64, plans: Plans) -> Option<(i64, Why)> {
        if self.burns == Some(false) {
            return Some((FIRST, if self.due.is_some_and(|due| due <= FIRST) { Why::Due } else { Why::Idle }));
        }
        let due = self.due.filter(|due| *due > FIRST).map(|due| (due + late, Why::Due));
        let announced = self.announced.filter(|_| plans == Plans::Announced).map(|year| (year + late, Why::Announced));
        due.or(announced)
    }

    fn runs_after(&self, year: i64, late: i64, plans: Plans) -> bool {
        self.end(late, plans).is_none_or(|(last, _)| last > year)
    }

    fn is_overdue(&self) -> bool {
        self.due.is_some_and(|due| due <= FIRST) && self.burns != Some(false)
    }

    fn is_idle(&self) -> bool {
        matches!(self.end(0, Plans::Filed), Some((_, Why::Idle)))
    }
}

impl Seller<'_> {
    fn coal(&self) -> &str {
        text(field(self.row, "main_coal"))
    }

    /// The capacity of the chosen units, in tenths of a megawatt.
    fn size(&self, chosen: impl Fn(&Unit) -> bool) -> i64 {
        self.units.iter().filter(|unit| chosen(unit)).map(|unit| unit.size).sum()
    }

    /// What the chosen units sold in 2025, shared out by capacity, in short tons.
    fn sold_by(&self, chosen: impl Fn(&Unit) -> bool) -> i64 {
        half_up(self.tons * self.size(chosen), self.size(|_| true))
    }

    fn percent(&self, size: i64) -> Json {
        whole(half_up(100 * size, self.size(|_| true)))
    }

    /// Tenths of a megawatt by the year after which they burn no more coal, and why.
    fn stops(&self, late: i64) -> BTreeMap<(i64, Why), i64> {
        let mut stops = BTreeMap::new();
        for unit in &self.units {
            if let Some(end) = unit.end(late, Plans::Announced) {
                *stops.entry(end).or_insert(0) += unit.size;
            }
        }
        stops
    }

    fn shown(&self, late: i64) -> Json {
        let stop = |((year, why), size): ((i64, Why), i64)| {
            let why = match why {
                Why::Announced => "announced",
                Why::Due => "due",
                Why::Idle => "idle",
            };
            Json::Arr(vec![whole(year), self.percent(size), Json::str(why)])
        };
        let given = |key: &str| field(self.row, key).clone();
        let left = |plans: Plans| thousands(self.sold_by(|unit| unit.runs_after(LAST, late, plans)));
        Json::obj(vec![
            ("eia_id", given("eia_id")),
            ("name", given("name")),
            ("state", given("state")),
            ("km", kilometres(self.metres)),
            ("main_coal", given("main_coal")),
            ("sold_2025", given("sold")),
            ("made_2025", given("made")),
            ("left_2030", left(Plans::Filed)),
            ("left_2030_if_announced", left(Plans::Announced)),
            ("stops", Json::Arr(self.stops(late).into_iter().map(stop).collect())),
            ("overdue_percent", self.percent(self.size(Unit::is_overdue))),
            ("coal_in_epa_list", Json::Bool(!items(field(self.row, "units")).is_empty())),
        ])
    }
}

fn number(value: &Json) -> i64 {
    text(value).parse().expect("the compiled table of closings holds whole numbers")
}

/// A year or a yes or no that may be unknown.
fn known<T>(value: &Json, read: impl Fn(&Json) -> T) -> Option<T> {
    if matches!(value, Json::Null) { None } else { Some(read(value)) }
}

fn truth(value: &Json) -> bool {
    matches!(value, Json::Bool(true))
}

/// Thousand short tons with one decimal at most, as short tons.
fn short_tons(amount: &str) -> i64 {
    let (thousands, tenths) = amount.split_once('.').unwrap_or((amount, "0"));
    let read = |digits: &str| digits.parse::<i64>().expect("the compiled table of closings has one decimal at most");
    read(thousands) * 1000 + read(tenths) * 100
}

/// Short tons as thousands with one decimal.
fn thousands(tons: i64) -> Json {
    let tenths = half_up(tons, 100);
    Json::Str(format!("{}.{}", tenths / 10, tenths % 10))
}

fn kilometres(metres: Option<i64>) -> Json {
    metres.map_or(Json::Null, |far| whole(half_up(far, 1000)))
}

/// The units of a plant. One without a coal unit in EPA's list counts as a single unit that no plan ends.
fn units(plant: &Json) -> Vec<Unit> {
    let listed = items(field(plant, "units"));
    if listed.is_empty() {
        return vec![Unit { size: 1, due: None, announced: None, burns: known(field(plant, "coal_in_2026"), truth) }];
    }
    let read = |unit: &Json| {
        let unit = items(unit);
        Unit {
            size: number(&unit[1]),
            due: known(&unit[2], number),
            burns: known(&unit[3], truth),
            announced: known(&unit[4], number),
        }
    };
    listed.iter().map(read).collect()
}

/// A county by its five digits, as an object, and its middle in metres from the earth's centre.
fn county(code: &str) -> Result<(Json, [i64; 3]), CliError> {
    let codes = Json::parse(route::TABLE).expect("the compiled route table is JSON");
    let places = Json::parse(haul::TABLE).expect("the compiled haul table is JSON");
    let at = items(field(&codes, "counties")).iter().position(|row| text(&items(row)[0]) == code);
    let at = at.ok_or_else(|| {
        CliError::usage(format!("No county of the 48 joined states has the code {code:?}; one is 48029"))
    })?;
    // Both tables list the same counties in the same order; tools/twin/test_closings_table.py checks it.
    let place = items(&items(field(&places, "places"))[at]);
    let name = vec![("code", Json::str(code)), ("state", place[0].clone()), ("name", place[1].clone())];
    Ok((Json::obj(name), haul::point(&place[3..])))
}

pub(super) fn closings(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["near", "within-km", "late"], &[])?;
    let late = opts.optional("late").map_or(Ok(0), |given| between(given, "late", 0, 0, 10))?;
    let near = opts.optional("near").map(county).transpose()?;
    if near.is_none() && opts.optional("within-km").is_some() {
        return Err(CliError::usage("--within-km goes with --near"));
    }
    let reach = opts.optional("within-km").map_or(Ok(300), |given| between(given, "within-km", 0, 1, 5000))?;

    let table = Json::parse(TABLE).expect("the compiled table of closings is JSON");
    let mut sellers = Vec::new();
    let mut others = Vec::new();
    for row in items(field(&table, "plants")) {
        let far = near.as_ref().map(|(_, middle)| metres(*middle, haul::point(items(field(row, "at")))));
        if far.is_some_and(|far| far > 1000 * reach) {
            continue;
        }
        let tons = known(field(row, "sold"), |sold| short_tons(text(sold))).unwrap_or(0);
        if tons > 0 {
            sellers.push(Seller { row, metres: far, tons, units: units(row) });
        } else {
            others.push((far, row));
        }
    }
    // The table is in the order of EIA's numbers, which stays among plants at the same distance.
    sellers.sort_by_key(|seller| seller.metres);
    others.sort_by_key(|(far, _)| *far);

    let sold: i64 = sellers.iter().map(|seller| seller.tons).sum();
    let left = |year: i64| {
        let mut row = vec![("end_of", whole(year))];
        for (plans, names) in [
            (Plans::Filed, ["sold", "percent", "plants"]),
            (Plans::Announced, ["sold_if_announced", "percent_if_announced", "plants_if_announced"]),
        ] {
            let runs = |unit: &Unit| unit.runs_after(year, late, plans);
            let tons: i64 = sellers.iter().map(|seller| seller.sold_by(runs)).sum();
            let running = sellers.iter().filter(|seller| seller.size(runs) > 0).count();
            let percent = if sold == 0 { Json::Null } else { whole(half_up(100 * tons, sold)) };
            row.extend(names.into_iter().zip([thousands(tons), percent, Json::Str(running.to_string())]));
        }
        Json::obj(row)
    };
    let by_coal = |kind: String| {
        let mine = || sellers.iter().filter(|seller| seller.coal() == kind);
        let left = |plans: Plans| {
            thousands(mine().map(|seller| seller.sold_by(|unit| unit.runs_after(LAST, late, plans))).sum())
        };
        Json::obj(vec![
            ("main_coal", Json::str(&kind)),
            ("sold_2025", thousands(mine().map(|seller| seller.tons).sum())),
            ("left_2030", left(Plans::Filed)),
            ("left_2030_if_announced", left(Plans::Announced)),
        ])
    };
    let total = |chosen: fn(&Unit) -> bool| thousands(sellers.iter().map(|seller| seller.sold_by(chosen)).sum());
    // Without a county, only the plants whose ash is in doubt.
    let is_shown = |seller: &&Seller| {
        near.is_some() || seller.size(Unit::is_overdue) > 0 || seller.stops(late).keys().any(|(year, _)| *year <= LAST)
    };
    let made: i64 = others.iter().filter_map(|(_, row)| known(field(row, "made"), |made| short_tons(text(made)))).sum();
    let other = |(far, row): &(Option<i64>, &Json)| {
        let given = |key: &str| field(row, key).clone();
        Json::obj(vec![
            ("eia_id", given("eia_id")),
            ("name", given("name")),
            ("state", given("state")),
            ("km", kilometres(*far)),
            ("made_2025", given("made")),
            ("sold_2025", given("sold")),
        ])
    };
    let kinds: BTreeSet<String> = sellers.iter().map(|seller| seller.coal().to_owned()).collect();
    let given = |key: &'static str| (key, field(&table, key).clone());
    Ok(VerbOutput::TwinClosings(JsonDocument(Json::obj(vec![
        ("scope", Json::str("PlansNotForecast")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("edition"),
        ("unit", Json::str("thousand short tons")),
        ("near", near.as_ref().map_or(Json::Null, |(county, _)| county.clone())),
        ("within_km", if near.is_some() { whole(reach) } else { Json::Null }),
        ("late_years", whole(late)),
        ("sellers", Json::Str(sellers.len().to_string())),
        ("sold_2025", thousands(sold)),
        ("left", Json::Arr((FIRST..=LAST).map(left).collect())),
        ("overdue_sold_2025", total(Unit::is_overdue)),
        ("idle_sold_2025", total(Unit::is_idle)),
        ("by_coal", Json::Arr(kinds.into_iter().map(by_coal).collect())),
        ("plants", Json::Arr(sellers.iter().filter(is_shown).map(|seller| seller.shown(late)).collect())),
        ("others", Json::Str(others.len().to_string())),
        ("others_made_2025", thousands(made)),
        ("other_plants", if near.is_some() { Json::Arr(others.iter().map(other).collect()) } else { Json::Null }),
        given("record"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
