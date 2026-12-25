//! The least that US cement must travel, and what the loss of a district or port adds (plan §44.26, BD-113).
//!
//! `tools/twin/haul_table.py` builds `archive/twin/haul.json`, which is compiled in: what each origin shipped, what
//! each county took, and where they lie. The plan is worked out here on every call by [`fconc_world::haul`], and shown
//! only after its proof has been checked. It is a calculation, and no row says where real cement went.

use super::plants::{field, items, selection, text};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use fconc_world::haul::{Plan, Point, costs, least_haul, shares};

pub(super) const TABLE: &str = include_str!("../../../../archive/twin/haul.json");
/// Distances for which the tons that travel no farther are shown, in kilometres.
const BANDS: [i64; 5] = [50, 100, 200, 400, 800];
const LIMITATION: &str = "This is the least haul that fits USGS's totals, worked out and not observed: no row says where a real load went or what a real plant shipped. If the shares of counties and ports are right, real cement travels farther: distances here are straight lines, companies sell where their customers are, and much cement goes through a terminal first. The cement of each state, or of each area where USGS divides a state, is spread over its counties by the people living there; `checks` measures how far that guess is off. At most 1.5% of the plants' cement went abroad, to Alaska, Hawaii or Puerto Rico, and is counted as if it had stayed. Imports are placed at the town their customs district is named for. The values are kilometres of haul, not dollars: they do not follow the prices USGS published (`checks`). With --without, every port that is left lands the same share more, whether or not it has the berths, silos and trucks; a haul that falls means that the lost cement started far from its users.";

struct Origin {
    name: String,
    port: bool,
    tons: i64,
    sites: Vec<Point>,
}

struct Place {
    state: String,
    name: String,
    tons: i64,
    at: Point,
}

fn number(value: &Json) -> i64 {
    text(value).parse().expect("the compiled haul table holds whole numbers")
}

pub(super) fn point(at: &[Json]) -> Point {
    let axis = |i: usize| match &at[i] {
        Json::Int(metres) => i64::try_from(*metres).expect("a point on the earth"),
        _ => panic!("the compiled haul table holds metres"),
    };
    [axis(0), axis(1), axis(2)]
}

fn origins(table: &Json) -> Vec<Origin> {
    let read = |o: &Json| Origin {
        name: text(field(o, "name")).to_owned(),
        port: text(field(o, "kind")) == "port",
        tons: number(field(o, "tons")),
        sites: items(field(o, "sites")).iter().map(|site| point(items(field(site, "at")))).collect(),
    };
    items(field(table, "origins")).iter().map(read).collect()
}

fn places(table: &Json) -> Vec<Place> {
    let read = |row: &Json| {
        let row = items(row);
        Place {
            state: text(&row[0]).to_owned(),
            name: text(&row[1]).to_owned(),
            tons: number(&row[2]),
            at: point(&row[3..]),
        }
    };
    items(field(table, "places")).iter().map(read).collect()
}

/// Whole numbers go on the wire as text.
fn whole(n: i64) -> Json {
    Json::Str(n.to_string())
}

/// Metres as kilometres with one decimal, rounded to the nearest.
fn kilometres(metres: i64) -> Json {
    let tenths = (metres.abs() + 50) / 100;
    let sign = if metres < 0 && tenths > 0 { "-" } else { "" };
    Json::Str(format!("{sign}{}.{}", tenths / 10, tenths % 10))
}

/// Null for the mean of nothing.
fn mean(ton_metres: i64, tons: i64) -> Json {
    if tons == 0 { Json::Null } else { kilometres(ton_metres / tons) }
}

/// Who serves a set of places, the largest first.
fn from(origins: &[Origin], plan: &Plan, cost: &[Vec<i64>], of: &[usize]) -> Json {
    let mut rows = Vec::new();
    for ((origin, sent), row) in origins.iter().zip(&plan.sent).zip(cost) {
        let served = of.iter().filter_map(|j| sent.get(j).map(|tons| (*tons, tons * row[*j])));
        let (tons, hauled) = served.fold((0, 0), |(t, h), (tons, haul)| (t + tons, h + haul));
        if tons > 0 {
            rows.push((tons, &origin.name, hauled));
        }
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    let shown = |(tons, name, hauled): &(i64, &String, i64)| {
        Json::obj(vec![("origin", Json::str(name.as_str())), ("tons", whole(*tons)), ("mean_km", mean(*hauled, *tons))])
    };
    Json::Arr(rows.iter().map(shown).collect())
}

/// Tons and ton-metres that a set of places takes.
fn taken(places: &[Place], plan: &Plan, cost: &[Vec<i64>], of: &[usize]) -> (i64, i64) {
    let hauled = |j: &usize| {
        plan.sent.iter().zip(cost).map(|(sent, row)| sent.get(j).map_or(0, |tons| tons * row[*j])).sum::<i64>()
    };
    (of.iter().map(|j| places[*j].tons).sum(), of.iter().map(hauled).sum())
}

pub(super) fn haul(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "without"], &[])?;
    let (state, _) = selection(&opts)?;
    let table = Json::parse(TABLE).expect("the compiled haul table is JSON");
    let places = places(&table);
    if let Some(state) = state
        && !places.iter().any(|place| place.state == state)
    {
        return Err(CliError::usage(format!("{state} is not one of the 48 joined states or DC")));
    }
    let mut origins = origins(&table);
    let without = opts.optional("without");
    let lost = match without {
        None => None,
        Some(name) => {
            let at = origins.iter().position(|origin| origin.name == name).ok_or_else(|| {
                CliError::usage(format!("No origin is called {name:?}; fconc twin haul lists them under `origins`"))
            })?;
            Some(origins.remove(at))
        }
    };
    // What the lost origin shipped comes in through the ports that are left, each landing the same share more.
    let usual: Vec<i64> = origins.iter().map(|origin| if origin.port { origin.tons } else { 0 }).collect();
    let more = shares(lost.as_ref().map_or(0, |origin| origin.tons), &usual).expect("a port is left");
    for (origin, tons) in origins.iter_mut().zip(&more) {
        origin.tons += tons;
    }
    let ground: Vec<Point> = places.iter().map(|place| place.at).collect();
    let sites: Vec<Vec<Point>> = origins.iter().map(|origin| origin.sites.clone()).collect();
    let supply: Vec<i64> = origins.iter().map(|origin| origin.tons).collect();
    let demand: Vec<i64> = places.iter().map(|place| place.tons).collect();
    let cost = costs(&sites, &ground).expect("every origin of the compiled table has a site");
    let plan = least_haul(&cost, &supply, &demand).expect("the compiled table ships what it takes");
    assert!(plan.proven(&cost, &supply, &demand), "a plan that is not proven is not shown");
    let hauled = plan.haul(&cost);
    let tons: i64 = demand.iter().sum();

    let row = |i: usize| {
        let (origin, sent) = (&origins[i], &plan.sent[i]);
        let own: i64 = sent.iter().map(|(j, tons)| tons * cost[i][*j]).sum();
        Json::obj(vec![
            ("name", Json::str(origin.name.as_str())),
            ("kind", Json::str(if origin.port { "port" } else { "plants" })),
            ("tons", whole(origin.tons)),
            ("more", if lost.is_some() && origin.port { whole(more[i]) } else { Json::Null }),
            ("mean_km", mean(own, origin.tons)),
            ("value_km", kilometres(plan.values[i])),
        ])
    };
    let mut codes: Vec<&str> = places.iter().map(|place| place.state.as_str()).collect();
    codes.dedup();
    let of = |code: &str| -> Vec<usize> { (0..places.len()).filter(|j| places[*j].state == code).collect() };
    let short = |label: &'static str, name: &str, of: &[usize]| {
        let (tons, hauled) = taken(&places, &plan, &cost, of);
        Json::obj(vec![
            (label, Json::str(name)),
            ("tons", whole(tons)),
            ("mean_km", mean(hauled, tons)),
            ("from", from(&origins, &plan, &cost, of)),
        ])
    };
    let states =
        codes.iter().filter(|code| state.is_none_or(|one| one == **code)).map(|code| short("state", code, &of(code)));
    let counties = state.map_or(Json::Null, |state| {
        Json::Arr(of(state).into_iter().map(|j| short("county", &places[j].name, &[j])).collect())
    });
    let within = |km: i64| {
        let near = |(sent, row): (&std::collections::BTreeMap<usize, i64>, &Vec<i64>)| {
            sent.iter().filter(|(j, _)| row[**j] <= km * 1000).map(|(_, tons)| *tons).sum::<i64>()
        };
        Json::obj(vec![("km", whole(km)), ("tons", whole(plan.sent.iter().zip(&cost).map(near).sum()))])
    };
    let base = |value: &Json| if lost.is_some() { Json::Null } else { value.clone() };
    Ok(VerbOutput::TwinHaul(JsonDocument(Json::obj(vec![
        ("scope", Json::str("LeastHaulNotObserved")),
        ("last_evidence_us", field(&table, "last_evidence_us").clone()),
        ("months", field(&table, "months").clone()),
        ("credit", field(&table, "credit").clone()),
        ("sources", field(&table, "sources").clone()),
        // INV-TWIN-10: a state's total split over its counties is no county record.
        ("county_tons", Json::str("ModelBasedDisaggregation")),
        ("without", without.map_or(Json::Null, Json::str)),
        ("tons", whole(tons)),
        ("haul_tm", whole(hauled)),
        ("haul_tm_with_all", field(&table, "haul_tm").clone()),
        ("mean_km", mean(hauled, tons)),
        ("within", Json::Arr(BANDS.into_iter().map(within).collect())),
        ("origins", Json::Arr((0..origins.len()).map(row).collect())),
        ("states", Json::Arr(states.collect())),
        ("counties", counties),
        ("checks", base(field(&table, "checks"))),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
