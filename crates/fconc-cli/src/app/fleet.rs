//! How many mixer trucks a ready-mix business is best off with (plan §44.43, BD-130).
//!
//! `crates/fconc-world/examples/fleet_days.rs` plays the same simulated days with fewer and with more trucks, on quiet and
//! on busy days and with two dispatchers. `tools/twin/fleet_table.py` puts their means together with the seasons of 55
//! areas and what delivery costs, and writes `archive/twin/fleet.json`, which is compiled in. The program works out one
//! business by the same rule, and `tests/fleet.rs` holds both to the same answers. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::pour::{between, decimal, nearest, scaled, word};
use super::shock::whole;
use super::{CliError, Options, options};
use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/fleet.json");
const VALUED: [&str; 7] = ["area", "yards-a-day", "dispatcher", "paid-hour", "own-year", "crew-hour", "joint-cost"];
/// The straight lines between the fleets that were played are worked out in thousandths.
const FINE: i128 = 1000;
/// Seconds that a driver who comes is paid for at least.
const SHIFT: i128 = 8 * 3600;
/// Cents that an hour of a waiting crew costs in the days that were played.
const CREW: i128 = 60_000;
/// Cents that a cold joint costs there.
const JOINT: i128 = 250_000;
/// More trucks than were played on the busiest days.
const MOST_TRUCKS: i128 = 150;
const LIMITATION: &str = "A toy with real seasons and surveyed costs, and no advice for a real business. The days are simulated: three plants, made-up orders of US size, sites that are ten minutes late on average, and a built-in dispatcher that does not know the future. Two assumed prices keep a fleet from being small: $600 for an hour that a crew waits and $2,500 for a cold joint. With almost any fleet nearly the same concrete is poured, and what more trucks earn is that crews wait less and fewer joints go cold. A business that does not pay for these, in money or in customers, would own fewer trucks, and with both prices at nothing the best fleet is smaller than any that was played. Other prices are put on the same days: the dispatcher plans with $600 whatever is asked. Assumed too are a price of $185 and materials of $112 for a cubic yard, $30 for disposing of one and $100 for one that never comes. What a truck and a paid hour cost is worked out from averages of 174 US producers in 2023. An average is not what one more truck costs, and the hour holds fuel and repairs, which a truck that stands does not use. The seasons are those of the cement that an area takes, not of one plant's concrete, and their mean over twelve years is flatter than most single years were. In a month the same number of drivers comes on every working day. Each is paid for eight hours at least, without extra pay for overtime, and can be called for some months only. No truck is ever in repair, no driver is ill and no week is busier than its month; each of these would call for more trucks. Rain and Saturdays are left out too. For the nation the rule can be held against one measured number, cubic yards for each truck and year (`checks`). What the survey found for single states goes only to those who took part, so no area's fleet could be checked.";

/// What a day brings and takes, in the order of the table: cents before drivers and trucks are paid, seconds that the
/// drivers are paid, seconds that the trucks are out, and hundredths of yards and of loads.
type Means = [i128; 5];

/// The fleets that were played at one level of demand, the smallest first.
struct Level {
    /// Hundredths of a percent of the usual demand.
    demand: i128,
    fleets: Vec<(i128, Means)>,
}

struct Rule {
    levels: Vec<Level>,
    /// Working days of each month, in hundredths.
    days: Vec<i128>,
}

/// A year with so many trucks.
struct Year {
    trucks: i128,
    /// What it brings after drivers and trucks are paid.
    cents: i128,
    /// How many drivers come in each month.
    drivers: Vec<i128>,
}

/// A number of the table without its point.
fn digits(value: &Json) -> i128 {
    i128::from(scaled(value))
}

/// About the best fleet of `punctual` at a level of demand, in ten-thousandths of a truck. A fleet is carried from one
/// level to another along this line.
fn middle(demand: i128) -> i128 {
    80_000 + 27 * demand
}

impl Level {
    /// The means of a day with the fleet that stands to this level as `trucks` to `demand`, in thousandths. None where
    /// fewer trucks are asked for than were played.
    fn at(&self, trucks: i128, demand: i128) -> Option<Means> {
        let (n, d) = (trucks * middle(self.demand), middle(demand)); // n / d trucks
        let ((fewest, _), (most, last)) = (self.fleets.first()?, self.fleets.last()?);
        if n < fewest * d {
            return None;
        }
        let Some(above) = self.fleets.iter().position(|(size, _)| n < size * d) else {
            // One more than were played: the driver is paid for a shift and changes nothing.
            let mut means = last.map(|value| FINE * value);
            means[1] += FINE * SHIFT * (n - most * d) / d;
            return Some(means);
        };
        let ((a, low), (b, high)) = (&self.fleets[above - 1], &self.fleets[above]);
        let between = |k: usize| FINE * low[k] + (FINE * (high[k] - low[k]) * (n - a * d)).div_euclid((b - a) * d);
        Some([0, 1, 2, 3, 4].map(between))
    }
}

impl Rule {
    /// The days of one dispatcher. `crew` is what a waiting hour of a crew costs and `joint` a cold joint, in cents.
    fn new(table: &Json, dispatcher: &str, crew: i128, joint: i128) -> Self {
        let mut levels: Vec<Level> = Vec::new();
        for row in items(field(table, "grid")).iter().map(items).filter(|row| text(&row[0]) == dispatcher) {
            let row: Vec<i128> = row[1..].iter().map(digits).collect();
            let [demand, trucks, cents, paid, road, yards, loads, crews, joints] = row[..] else {
                panic!("the compiled fleet table has ten columns")
            };
            let less = (crews * (CREW - crew)).div_euclid(CREW) + (joints * (JOINT - joint)).div_euclid(JOINT);
            let means = [cents + less, paid, road, yards, loads];
            match levels.last_mut().filter(|level| level.demand == demand) {
                Some(level) => level.fleets.push((trucks, means)),
                None => levels.push(Level { demand, fleets: vec![(trucks, means)] }),
            }
        }
        Self { levels, days: items(field(table, "working_days")).iter().map(digits).collect() }
    }

    /// The two levels around a demand that lies between the lowest and the highest.
    fn beside(&self, demand: i128) -> [&Level; 2] {
        let above =
            self.levels.iter().skip(1).position(|level| demand <= level.demand).expect("a demand that was played");
        [&self.levels[above], &self.levels[above + 1]]
    }

    /// The means of a day, in thousandths, or None where fewer trucks are asked for than were played.
    fn day(&self, trucks: i128, demand: i128) -> Option<Means> {
        let [under, over] = self.beside(demand);
        let (low, high) = (under.at(trucks, demand)?, over.at(trucks, demand)?);
        let part = |k: usize| ((high[k] - low[k]) * (demand - under.demand)).div_euclid(over.demand - under.demand);
        Some([0, 1, 2, 3, 4].map(|k| low[k] + part(k)))
    }

    /// Whether a truck fewer or a truck more than so many was not played for such a day.
    fn at_an_end(&self, trucks: i128, demand: i128) -> Option<&'static str> {
        self.beside(demand).into_iter().find_map(|level| {
            let ((fewest, _), (most, _)) = (level.fleets.first()?, level.fleets.last()?);
            let (one, d) = (middle(level.demand), middle(demand));
            if (trucks - 1) * one < fewest * d {
                Some("fewer")
            } else {
                ((trucks + 1) * one > most * d).then_some("more")
            }
        })
    }

    /// For 1, 2, … trucks: what such a day earns with the best number of drivers up to there, in thousandths of a cent,
    /// and that number, the fewest if several earn the same.
    fn drivers(&self, demand: i128, hour: i128) -> Vec<Option<(i128, i128)>> {
        let mut best: Option<(i128, i128)> = None;
        (1..=MOST_TRUCKS)
            .map(|n| {
                if let Some(means) = self.day(n, demand) {
                    let money = means[0] - hour * means[1] / 3600;
                    if best.is_none_or(|(most, _)| money > most) {
                        best = Some((money, n));
                    }
                }
                best
            })
            .collect()
    }

    /// A year with these demands, for each number of trucks that is enough for every month of it.
    fn years(&self, demands: &[i128], hour: i128, own: i128) -> Vec<Year> {
        let months: Vec<_> = demands.iter().map(|demand| self.drivers(*demand, hour)).collect();
        (1..=MOST_TRUCKS)
            .zip(0..)
            .filter_map(|(trucks, row): (i128, usize)| {
                let found: Vec<(i128, i128)> = months.iter().map(|month| month[row]).collect::<Option<_>>()?;
                let money: i128 = self.days.iter().zip(&found).map(|(days, (earned, _))| days * earned).sum();
                let cents = money.div_euclid(100 * FINE) - own * trucks;
                Some(Year { trucks, cents, drivers: found.into_iter().map(|(_, n)| n).collect() })
            })
            .collect()
    }

    /// The five numbers of a year that others have measured.
    fn facts(&self, year: &Year, demands: &[i128]) -> [(&'static str, Json); 5] {
        let sum = |k: usize| {
            let months = self.days.iter().zip(&year.drivers).zip(demands);
            let day = |n: i128, demand: i128| self.day(n, demand).expect("the best number of drivers was played")[k];
            months.map(|((days, n), demand)| days * day(*n, *demand)).sum::<i128>() / (100 * FINE)
        };
        let [paid, road, yards, loads] = [1, 2, 3, 4].map(sum);
        let shifts: i128 = self.days.iter().zip(&year.drivers).map(|(days, n)| days * n).sum();
        [
            ("yards_a_truck_year", whole(nearest(yards, 100 * year.trucks))),
            ("paid_hours_a_truck_year", whole(nearest(paid, 3600 * year.trucks))),
            ("yards_a_paid_hour", decimal(nearest(yards * 3600, 10 * paid), 1)),
            ("loads_a_driver_day", decimal(nearest(10 * loads, shifts), 1)),
            ("out_percent_of_paid_time", whole(nearest(100 * road, paid))),
        ]
    }
}

/// The year that earns most, that with the fewest trucks if several do.
fn best(years: &[Year]) -> &Year {
    years.iter().reduce(|best, year| if year.cents > best.cents { year } else { best }).expect("a year was played")
}

/// What the command says about one business.
fn told(table: &Json, opts: &Options) -> Result<Json, CliError> {
    let area = opts.required("area")?;
    let seasons = items(field(table, "seasons")).iter().map(items).find(|row| text(&row[0]) == area);
    let Some([_, factors]) = seasons else {
        let words = format!("No area is called {area:?}; fconc gym fleet lists them under `areas`");
        return Err(CliError::usage(words));
    };
    let costs = field(table, "costs");
    let cost = |name: &str, key: &str, low: i64, high: i64| match opts.optional(name) {
        Some(given) => between(given, name, 2, low, high).map(i128::from),
        None => Ok(digits(field(costs, key))),
    };
    let own = cost("own-year", "own_year", 1000, 1_000_000)?;
    let hour = cost("paid-hour", "paid_hour", 1, 1000)?;
    let crew = cost("crew-hour", "crew_hour", 0, 10_000)?;
    let joint = cost("joint-cost", "joint_cost", 0, 100_000)?;
    let dispatcher = match opts.optional("dispatcher") {
        Some(_) => word(opts, "dispatcher", &["punctual", "nearest"])?,
        None => "punctual",
    };
    let usual = digits(field(table, "usual_yards_a_day"));
    let yards = match opts.optional("yards-a-day") {
        Some(given) => i128::from(between(given, "yards-a-day", 0, 1, 1_000_000)?),
        None => i128::from(nearest(usual, 100)),
    };
    let factors: Vec<i128> = items(factors).iter().map(digits).collect();
    let demands: Vec<i128> = factors.iter().map(|part| i128::from(nearest(100 * part * yards, usual))).collect();
    let rule = Rule::new(table, dispatcher, crew, joint);
    let (least, most) = (rule.levels[0].demand, rule.levels[rule.levels.len() - 1].demand);
    let of_day = |demand: i128| nearest(demand * usual, 1_000_000);
    for (demand, month) in demands.iter().zip(1..) {
        if !(least..=most).contains(demand) {
            return Err(CliError::domain(
                RefusalCode::OutsideValidityBox,
                format!(
                    "In month {month:02} a working day of this business needs {} cubic yards. Days with {} to {} were played",
                    of_day(*demand),
                    of_day(least),
                    of_day(most)
                ),
            ));
        }
    }
    let years = rule.years(&demands, hour, own);
    let top = best(&years);
    for ((drivers, demand), month) in top.drivers.iter().zip(&demands).zip(1..) {
        if let Some(end) = rule.at_an_end(*drivers, *demand) {
            return Err(CliError::domain(
                RefusalCode::OutsideValidityBox,
                format!(
                    "With these costs {drivers} trucks a day would be best in month {month:02}, and such days were not played with {end}"
                ),
            ));
        }
    }
    // Whole ten thousands of dollars: other days would move them by as much (`quarters_of_the_days`).
    let less = |year: &Year| whole(10_000 * nearest(top.cents - year.cents, 1_000_000));
    let with = |trucks: i128| years.iter().find(|year| year.trucks == trucks);
    let near: Vec<i128> = years.iter().filter(|year| top.cents - year.cents <= own).map(|year| year.trucks).collect();
    let flat = vec![i128::from(nearest(1_000_000 * yards, usual)); factors.len()];
    let calm_years = rule.years(&flat, hour, own);
    let calm = best(&calm_years);
    let [calm_yards, ..] = rule.facts(calm, &flat);
    let count = |n: i128| Json::Str(n.to_string());
    let months = top.drivers.iter().zip(&demands).zip(&factors).zip(1..).map(|(((drivers, demand), factor), month)| {
        let poured = rule.day(*drivers, *demand).expect("the best number of drivers was played")[3];
        Json::Arr(vec![
            Json::Str(format!("{month:02}")),
            whole(nearest(*factor, 100)),
            whole(nearest(poured, 100 * FINE)),
            count(*drivers),
        ])
    });
    let others = (-3..=3).filter_map(|step| with(top.trucks + 4 * step));
    let mut fields = vec![
        ("area", Json::str(area)),
        ("yards_a_day", count(yards)),
        ("dispatcher", Json::str(dispatcher)),
        (
            "costs",
            Json::obj(
                [("own_year", own), ("paid_hour", hour), ("crew_hour", crew), ("joint_cost", joint)]
                    .map(|(key, cents)| (key, decimal(nearest(cents, 1), 2)))
                    .to_vec(),
            ),
        ),
        ("trucks", count(top.trucks)),
    ];
    fields.extend(rule.facts(top, &demands));
    fields.extend([
        ("nearly_as_good", Json::Arr(vec![count(near[0]), count(near[near.len() - 1])])),
        ("other_fleets", Json::Arr(others.map(|year| Json::Arr(vec![count(year.trucks), less(year)])).collect())),
        ("months", Json::Arr(months.collect())),
        ("without_seasons", Json::obj(vec![("trucks", count(calm.trucks)), calm_yards])),
    ]);
    Ok(Json::obj(fields))
}

pub(super) fn fleet(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let table = Json::parse(TABLE).expect("the compiled fleet table is JSON");
    let told = if args.is_empty() { Json::Null } else { told(&table, &opts)? };
    let given = |key: &'static str| (key, field(&table, key).clone());
    let listed = |key: &'static str| if args.is_empty() { given(key) } else { (key, Json::Null) };
    Ok(VerbOutput::GymFleet(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ToyFixture")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("survey"),
        given("costs"),
        given("days"),
        given("usual_yards_a_day"),
        given("years"),
        given("working_days"),
        ("told", told),
        listed("areas"),
        listed("seasons"),
        listed("columns"),
        listed("grid"),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
