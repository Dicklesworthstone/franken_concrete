//! What it costs to bring cement from a plant or port to a county, by truck, train or barge (plan §44.32, BD-119).
//!
//! `tools/twin/route_net.py` measures the ways on public maps, and `tools/twin/route_table.py` puts them with a line of
//! cost for each carrier in `archive/twin/route.json`, which is compiled in. A ton goes by truck all the way, or by
//! train or barge to a terminal and on by truck. The program answers the same questions, and `tests/twin_route.rs` holds
//! both to the same dollars.

use super::plants::{field, items, text};
use super::shock::{half_up, percent as share, whole};
use super::{CliError, integer, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::collections::BTreeMap;

pub(super) const TABLE: &str = include_str!("../../../../archive/twin/route.json");
const WAYS: [&str; 3] = ["truck", "rail", "barge"];
const TRUCK: usize = 0;
const RAIL: usize = 1;
const BARGE: usize = 2;
/// Dollars per ton for which an answer says how much of the market is within reach.
const BANDS: [i64; 5] = [10, 20, 30, 40, 50];
/// The longest list of terminals or counties in an answer.
const MOST: usize = 25;
const LIMITATION: &str = "These costs are worked out from public rates. None is a price that somebody paid for cement, and no row is a delivery that happened. The truck and barge rates are what grain pays, and a barge's only downstream. The rail line is the mean of sampled waybills for cement, and railroads may disguise what a contract pays. By these rates the train was the cheaper way for only about a fifth of the cement that did take it (`checks.rail_chosen`): cement's trucks may cost more than grain's, or large customers of the railroads pay less than the mean. What a terminal charges is not public, and it is left out unless --terminal gives it. What a plant can make, whom it sells to and what it asks are not looked at, so the cheapest way does not tell who supplies whom, or how. Roads were measured up to 600 km from a plant or port and up to 240 km from a terminal, and a way that needs a longer one is left out. A way by rail may use tracks that no single railroad runs. A way over a lake or the sea has a length and no cost. County tons are a state's or an area's total split by people.";

/// Thousandths of a dollar per ton, and the terminal between if there is one.
type Cost = (i64, Option<usize>);

/// The cheapest way that was found to a county: thousandths of a dollar per ton, the carrier, and the terminal between.
#[derive(Clone, Copy)]
struct Way {
    cost: i64,
    by: usize,
    stop: Option<usize>,
}

/// A road to a county from a place or terminal, with its cost.
struct Road {
    county: usize,
    km: i64,
    cost: i64,
}

/// A way by rail or barge from a place to a terminal, with its cost.
struct Leg {
    by: usize,
    stop: usize,
    km: i64,
    cost: i64,
}

/// All ways of the table with their costs.
struct Ways<'a> {
    table: &'a Json,
    /// Tons that each county uses.
    tons: Vec<i64>,
    places: usize,
    /// What a ton pays at a terminal.
    terminal: i64,
    /// From each place and then from each terminal.
    roads: Vec<Vec<Road>>,
    legs: Vec<Vec<Leg>>,
    /// From each place over a lake or the sea: a terminal and the kilometres to it.
    ships: Vec<Vec<(usize, i64)>>,
}

fn number(value: &Json) -> i64 {
    text(value).parse().expect("the compiled route table holds whole numbers")
}

/// A number that the table holds as a number: kilometres, and the place of a row in a list.
fn count(value: &Json) -> i64 {
    let Json::Int(n) = value else { panic!("the compiled route table should hold a number here") };
    i64::try_from(*n).expect("a small number")
}

fn index(value: &Json) -> usize {
    usize::try_from(count(value)).expect("the place of a row in a list")
}

/// Thousandths of a dollar as dollars and cents.
fn dollars(thousandths: i64) -> Json {
    let cents = half_up(thousandths, 10);
    let sign = if cents < 0 { "-" } else { "" };
    Json::Str(format!("{sign}{}.{:02}", cents.abs() / 100, cents.abs() % 100))
}

/// Some fields of a row of the table.
fn some(row: &Json, keys: &[&'static str]) -> Vec<(&'static str, Json)> {
    keys.iter().map(|key| (*key, field(row, key).clone())).collect()
}

/// A county as an object.
fn county(row: &Json) -> Vec<(&'static str, Json)> {
    ["code", "state", "name", "tons"].into_iter().zip(items(row).iter().cloned()).collect()
}

impl<'a> Ways<'a> {
    /// `terminal` is in thousandths of a dollar per ton, and `percent` has each carrier's rate in percent of the table's.
    fn new(table: &'a Json, terminal: i64, percent: [i64; 3]) -> Self {
        // Each carrier's lines: up to how many kilometres, thousandths at the start and for each 1000 km.
        let lines = WAYS.map(|way| {
            let read = |line: &Json| {
                let to = field(line, "to_km");
                let to = if *to == Json::Null { i64::MAX } else { number(to) };
                (to, number(field(line, "fixed")), number(field(line, "per_1000_km")))
            };
            items(field(field(field(table, "rates"), way), "lines")).iter().map(read).collect::<Vec<_>>()
        });
        let cost = |by: usize, km: i64| {
            let (_, fixed, rise) = lines[by].iter().find(|line| km <= line.0).expect("the last line has no end");
            half_up((fixed * 1000 + rise * km) * percent[by], 100_000)
        };
        let road = |pair: &[Json]| {
            let km = count(&pair[1]);
            Road { county: index(&pair[0]), km, cost: cost(TRUCK, km) }
        };
        let rail = |row: &Json| -> Vec<Leg> {
            let known = items(row).iter().enumerate().filter(|(_, km)| **km != Json::Null);
            known.map(|(stop, km)| (stop, count(km))).map(|(stop, km)| leg(RAIL, stop, km, cost(RAIL, km))).collect()
        };
        let mut legs: Vec<Vec<Leg>> = items(field(table, "rail")).iter().map(rail).collect();
        let mut ships = vec![Vec::new(); legs.len()];
        for row in items(field(table, "water")) {
            let [place, stop, km, river] = items(row) else { panic!("a way by water has four numbers") };
            let (place, stop, km) = (index(place), index(stop), count(km));
            if count(river) == 1 {
                legs[place].push(leg(BARGE, stop, km, cost(BARGE, km)));
            } else {
                ships[place].push((stop, km));
            }
        }
        Self {
            table,
            tons: items(field(table, "counties")).iter().map(|row| number(&items(row)[3])).collect(),
            places: legs.len(),
            terminal,
            roads: items(field(table, "road"))
                .iter()
                .map(|row| items(row).chunks_exact(2).map(road).collect())
                .collect(),
            legs,
            ships,
        }
    }

    /// Of each carrier and county, the cheapest way from a place and its terminal.
    fn of(&self, place: usize) -> [Vec<Option<Cost>>; 3] {
        let mut found = WAYS.map(|_| vec![None; self.tons.len()]);
        for road in &self.roads[place] {
            found[TRUCK][road.county] = Some((road.cost, None));
        }
        for leg in &self.legs[place] {
            for road in &self.roads[self.places + leg.stop] {
                let way = (leg.cost + self.terminal + road.cost, Some(leg.stop));
                let known = &mut found[leg.by][road.county];
                if known.is_none_or(|known| way < known) {
                    *known = Some(way);
                }
            }
        }
        found
    }

    /// The cheapest way from a place to each county; of equal ones the truck, then the train.
    fn best(&self, place: usize) -> Vec<Option<Way>> {
        let of = self.of(place);
        let one = |county: usize| {
            let ways = of.iter().enumerate().filter_map(|(by, found)| {
                let (cost, stop) = found[county]?;
                Some(Way { cost, by, stop })
            });
            ways.min_by_key(|way| way.cost)
        };
        (0..self.tons.len()).map(one).collect()
    }

    /// The cheapest way to each county over all places, and the place it starts from.
    fn cheapest(&self) -> Vec<(Way, usize)> {
        let mut found: Vec<Option<(Way, usize)>> = vec![None; self.tons.len()];
        for place in 0..self.places {
            for (known, way) in found.iter_mut().zip(self.best(place)) {
                if let Some(way) = way
                    && known.is_none_or(|(known, _)| way.cost < known.cost)
                {
                    *known = Some((way, place));
                }
            }
        }
        found.into_iter().map(|one| one.expect("a way leads to every county")).collect()
    }

    /// Tons used in some counties.
    fn used(&self, counties: &[usize]) -> i64 {
        counties.iter().map(|county| self.tons[*county]).sum()
    }

    /// Tons used where a ton costs at most so many dollars to bring; `costs` has a number for each county reached.
    fn within(&self, costs: &[Option<i64>]) -> Json {
        let band = |most: &i64| {
            let near = costs.iter().zip(&self.tons).filter(|(cost, _)| cost.is_some_and(|cost| cost <= most * 1000));
            Json::obj(vec![("dollars_per_t", whole(*most)), ("tons", whole(near.map(|(_, tons)| tons).sum()))])
        };
        Json::Arr(BANDS.iter().map(band).collect())
    }

    /// How cement would come to all counties if each took the cheapest way there is.
    fn nation(&self, found: &[(Way, usize)]) -> Json {
        let all: i64 = self.tons.iter().sum();
        let paid: i64 = found.iter().zip(&self.tons).map(|((way, _), tons)| way.cost * tons).sum();
        let carried = |(by, name): (usize, &&str)| {
            let mine: Vec<usize> = (0..found.len()).filter(|county| found[*county].0.by == by).collect();
            Json::obj(vec![
                ("way", Json::str(name)),
                ("counties", whole(i64::try_from(mine.len()).expect("a small number"))),
                ("tons", whole(self.used(&mine))),
                ("percent", share(self.used(&mine), all)),
            ])
        };
        let costs: Vec<Option<i64>> = found.iter().map(|(way, _)| Some(way.cost)).collect();
        Json::obj(vec![
            ("tons", whole(all)),
            ("dollars_per_t", dollars(half_up(paid, all))),
            ("ways", Json::Arr(WAYS.iter().enumerate().map(carried).collect())),
            ("within", self.within(&costs)),
        ])
    }

    /// How much of the market a place can bring cement to at what cost, and for whom nobody can do it for less.
    fn reach(&self, best: &[Option<Way>], first: &[usize]) -> Vec<(&'static str, Json)> {
        let costs: Vec<Option<i64>> = best.iter().map(|way| way.map(|way| way.cost)).collect();
        let counties = whole(i64::try_from(first.len()).expect("a small number"));
        vec![
            ("within", self.within(&costs)),
            ("cheapest_for", Json::obj(vec![("counties", counties), ("tons", whole(self.used(first)))])),
        ]
    }

    /// One short row for each county that is reached, in the table's order: its code, the dollars per ton, the carrier,
    /// the place the ton starts from and the terminal between.
    fn map(&self, found: impl Iterator<Item = Option<(Way, usize)>>) -> Json {
        let id = |key: &str, at: usize| field(&items(field(self.table, key))[at], "id").clone();
        let row = |(county, found): (&Json, Option<(Way, usize)>)| {
            let (way, place) = found?;
            Some(Json::Arr(vec![
                items(county)[0].clone(),
                dollars(way.cost),
                Json::str(WAYS[way.by]),
                id("origins", place),
                way.stop.map_or(Json::Null, |stop| id("terminals", stop)),
            ]))
        };
        Json::Arr(items(field(self.table, "counties")).iter().zip(found).filter_map(row).collect())
    }

    fn road(&self, from: usize, county: usize) -> Option<&Road> {
        self.roads[from].iter().find(|road| road.county == county)
    }

    /// A way with its terminal and kilometres. `stop` is a terminal and the kilometres to it, and a ship has no cost.
    fn shown(
        &self,
        place: usize,
        county: usize,
        name: &str,
        cost: Option<i64>,
        stop: Option<(usize, i64)>,
    ) -> Vec<(&'static str, Json)> {
        let from = stop.map_or(place, |(stop, _)| self.places + stop);
        let road = self.road(from, county).expect("every way ends on a road");
        let terminal = stop.map(|(stop, _)| &items(field(self.table, "terminals"))[stop]);
        vec![
            ("way", Json::str(name)),
            ("dollars_per_t", cost.map_or(Json::Null, dollars)),
            ("terminal", terminal.map_or(Json::Null, |row| Json::obj(some(row, &["id", "name", "state"])))),
            ("km", stop.map_or(Json::Null, |(_, km)| whole(km))),
            ("truck_km", whole(road.km)),
        ]
    }

    fn way(&self, place: usize, county: usize, way: Way) -> Vec<(&'static str, Json)> {
        let stop = way.stop.map(|stop| {
            let leg = self.legs[place].iter().find(|leg| leg.by == way.by && leg.stop == stop);
            (stop, leg.expect("the way goes through this terminal").km)
        });
        self.shown(place, county, WAYS[way.by], Some(way.cost), stop)
    }

    /// Each carrier's cheapest way, the cheapest first, and what a terminal may cost before the truck is cheaper.
    fn all(&self, place: usize, county: usize) -> Json {
        let of = self.of(place);
        let truck = of[TRUCK][county].map(|(cost, _)| cost);
        let mut ways: Vec<Way> = Vec::new();
        for (by, found) in of.iter().enumerate() {
            ways.extend(found[county].map(|(cost, stop)| Way { cost, by, stop }));
        }
        ways.sort_by_key(|way| (way.cost, way.by));
        let mut rows: Vec<Json> = Vec::new();
        for way in ways {
            let spare = truck.filter(|_| way.stop.is_some()).map(|truck| truck - way.cost + self.terminal);
            let mut row = self.way(place, county, way);
            row.push(("terminal_may_cost", spare.map_or(Json::Null, dollars)));
            rows.push(Json::obj(row));
        }
        let ends = self.ships[place].iter().filter_map(|(stop, km)| {
            let road = self.road(self.places + stop, county)?;
            Some((road.km, *km, *stop))
        });
        if let Some((_, km, stop)) = ends.min() {
            let mut row = self.shown(place, county, "ship", None, Some((stop, km)));
            row.push(("terminal_may_cost", Json::Null));
            rows.push(Json::obj(row));
        }
        Json::Arr(rows)
    }

    /// The terminals on a place's own cheapest ways, with the counties and tons behind each, the most tons first.
    fn stops(&self, best: &[Option<Way>]) -> Json {
        let mut behind: BTreeMap<(usize, &str), Vec<usize>> = BTreeMap::new();
        for (county, way) in best.iter().enumerate() {
            if let Some(Way { by, stop: Some(stop), .. }) = way {
                behind.entry((*stop, WAYS[*by])).or_default().push(county);
            }
        }
        let mut rows: Vec<_> = behind.into_iter().map(|(end, mine)| (self.used(&mine), end, mine.len())).collect();
        rows.sort_by_key(|(tons, end, _)| (-tons, *end));
        let shown = |(tons, (stop, way), counties): &(i64, (usize, &str), usize)| {
            let mut row = some(&items(field(self.table, "terminals"))[*stop], &["id", "name", "state"]);
            row.push(("way", Json::str(way)));
            row.push(("counties", whole(i64::try_from(*counties).expect("a small number"))));
            row.push(("tons", whole(*tons)));
            Json::obj(row)
        };
        Json::Arr(rows.iter().take(MOST).map(shown).collect())
    }

    /// All places that reach a county, the cheapest first.
    fn reaching(&self, county: usize) -> Json {
        let mut rows: Vec<(usize, Way)> = Vec::new();
        for place in 0..self.places {
            rows.extend(self.best(place)[county].map(|way| (place, way)));
        }
        rows.sort_by_key(|(place, way)| (way.cost, *place));
        let shown = |(place, way): (usize, Way)| {
            let mut row = some(&items(field(self.table, "origins"))[place], &["id", "name", "state", "kind"]);
            row.extend(self.way(place, county, way));
            Json::obj(row)
        };
        Json::Arr(rows.into_iter().map(shown).collect())
    }

    /// What a place can reach, through which terminals, and the largest counties that nobody reaches for less.
    fn out_of(&self, place: usize) -> Vec<(&'static str, Json)> {
        let (cheapest, best) = (self.cheapest(), self.best(place));
        let mut first: Vec<usize> = (0..cheapest.len()).filter(|county| cheapest[*county].1 == place).collect();
        let mut said = self.reach(&best, &first);
        first.sort_by_key(|county| (-self.tons[*county], *county));
        let shown = |at: &usize| {
            let mut row = county(&items(field(self.table, "counties"))[*at]);
            row.extend(self.way(place, *at, cheapest[*at].0));
            Json::obj(row)
        };
        said.push(("terminals", self.stops(&best)));
        said.push(("markets", Json::Arr(first.iter().take(MOST).map(shown).collect())));
        said.push(("map", self.map(best.iter().map(|way| way.map(|way| (way, place))))));
        said
    }

    /// The nation, and each place's part in it.
    fn everywhere(&self) -> Vec<(&'static str, Json)> {
        let cheapest = self.cheapest();
        let mut first = vec![Vec::new(); self.places];
        for (county, (_, place)) in cheapest.iter().enumerate() {
            first[*place].push(county);
        }
        let shown = |(place, row): (usize, &Json)| {
            let mut said = some(row, &["id", "name", "state", "kind"]);
            said.extend(self.reach(&self.best(place), &first[place]));
            Json::obj(said)
        };
        let places = items(field(self.table, "origins")).iter().enumerate().map(shown).collect();
        let map = self.map(cheapest.iter().copied().map(Some));
        vec![("nation", self.nation(&cheapest)), ("places", Json::Arr(places)), ("map", map)]
    }
}

fn leg(by: usize, stop: usize, km: i64, cost: i64) -> Leg {
    Leg { by, stop, km, cost }
}

/// Dollars with at most two decimals, up to 1000, in thousandths of a dollar.
fn price(asked: &str) -> Option<i64> {
    let (whole, cents) = asked.split_once('.').unwrap_or((asked, "0"));
    let digits = |part: &str, most: usize| (1..=most).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole, 4) || !digits(cents, 2) {
        return None;
    }
    let thousandths = whole.parse::<i64>().ok()? * 1000 + format!("{cents:0<3}").parse::<i64>().ok()?;
    (thousandths <= 1_000_000).then_some(thousandths)
}

pub(super) fn route(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["from", "to", "terminal", "truck", "rail", "barge"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled route table is JSON");
    let (origins, counties) = (items(field(&table, "origins")), items(field(&table, "counties")));
    let from = match opts.optional("from") {
        Some(id) => Some(origins.iter().position(|row| text(field(row, "id")) == id).ok_or_else(|| {
            CliError::usage(format!("No plant or port has the id {id:?}; fconc twin route lists them under `places`"))
        })?),
        None => None,
    };
    let to = match opts.optional("to") {
        Some(code) => Some(counties.iter().position(|row| text(&items(row)[0]) == code).ok_or_else(|| {
            CliError::usage(format!("No county of the 48 joined states has the code {code:?}; one is 48029"))
        })?),
        None => None,
    };
    let terminal = opts.optional("terminal").map_or(Some(0), price);
    let terminal = terminal
        .ok_or_else(|| CliError::usage("--terminal takes dollars per ton from 0 to 1000, with at most two decimals"))?;
    let mut percent = [100; 3];
    for (way, percent) in WAYS.iter().zip(&mut percent) {
        if let Some(asked) = opts.optional(way) {
            let asked = i64::try_from(integer(asked, way)?).ok().filter(|asked| (1..=1000).contains(asked));
            *percent = asked.ok_or_else(|| CliError::usage(format!("--{way} takes a percentage from 1 to 1000")))?;
        }
    }

    let ways = Ways::new(&table, terminal, percent);
    let said = match (from, to) {
        (Some(place), Some(county)) => vec![("ways", ways.all(place, county))],
        (None, Some(county)) => vec![("places", ways.reaching(county))],
        (Some(place), None) => ways.out_of(place),
        (None, None) => ways.everywhere(),
    };
    let given = |key: &'static str| (key, field(&table, key).clone());
    let part = |key: &'static str| {
        let found = said.iter().find(|(name, _)| *name == key);
        (key, found.map_or(Json::Null, |(_, value)| value.clone()))
    };
    Ok(VerbOutput::TwinRoute(JsonDocument(Json::obj(vec![
        ("scope", Json::str("LeastCostNotObserved")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("rates"),
        (
            "assumed",
            Json::obj(vec![
                ("terminal_dollars_per_t", dollars(terminal)),
                ("truck_percent", whole(percent[TRUCK])),
                ("rail_percent", whole(percent[RAIL])),
                ("barge_percent", whole(percent[BARGE])),
            ]),
        ),
        ("county_tons", Json::str("ModelBasedDisaggregation")),
        ("from", from.map_or(Json::Null, |place| origins[place].clone())),
        ("to", to.map_or(Json::Null, |at| Json::obj(county(&counties[at])))),
        part("ways"),
        part("nation"),
        part("places"),
        part("within"),
        part("cheapest_for"),
        part("terminals"),
        part("markets"),
        part("map"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
