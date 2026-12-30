//! What a mill's electricity costs in a year on a tariff with charges for the highest load (plan §44.56, BD-143).
//!
//! `fconc mill bill` reads a mill, its silo and a tariff from a file. `fconc_world::mill_bill` works out what the year
//! costs on average if the mill runs until the silo is full, if it never runs in the dearest hours, and if it is run so
//! that nothing costs less. `tests/mill_bill.rs` holds the command to `crates/fconc-world/reference/mill_bill.py`.

use super::gym::num;
use super::mill::{amount, given};
use super::pour::decimal;
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::kernel::KernelCtl;
use fconc_wire::billing::{civil, written};
use fconc_world::mill_bill::{Hour, Mean, Mill, ONE, Period, Rule, work_out};
use std::cmp::Reverse;
use std::collections::BTreeMap;

const SCHEMA: &str = "fconc.mill.bill.v1";
/// Thousandths of a cent in a dollar.
const USD: i64 = 100_000;
const MOST_PERIODS: usize = 4;
const LIMITATION: &str = "The mean of a year for the mill, the silo and the tariff in your file; one real year lies above or below. The rest of the plant is taken to draw the same in every hour. If it draws the most at other times than the mill, the mill brings less of a charge than told here. Two mills share a charge, and this works out one. A charge is counted by the calendar month and for the whole power of the mill from its first hour in a period; your bill may have another month, a minimum, or a rule that keeps last summer's highest load for a year, and it has taxes and fixed fees that are not told here. The mill runs or stands for whole hours, always makes the same, and breaks at random with your numbers. The same is drawn from the silo in every hour, also at night and at weekends. A raw mill that dries with the kiln's gas cannot choose its hours like this. Check the tariff against your own contract. No plant's bill has been held against it, and nothing is sent to a mill.";

/// Which hours lie in a period.
struct Fits {
    period: usize,
    /// From January on.
    months: [bool; 12],
    weekdays: bool,
    from: i64,
    to: i64,
}

/// Three hours in which the limits of the silo are told, each with the charges that are paid by then.
struct Asked {
    month: u8,
    period: usize,
    states: [(usize, usize); 3],
}

/// What the file gives, in the units of `fconc_world::mill_bill`.
struct Own {
    mill: Mill,
    names: Vec<String>,
    periods: Vec<Period>,
    /// What the mill brings in charges in every month, whenever it runs.
    fixed: i64,
    hours: Vec<Hour>,
    year: i64,
    from: Json,
}

fn round(a: i128, b: i128) -> i64 {
    i64::try_from((2 * a + b).div_euclid(2 * b)).expect("the limits on the input keep every sum small")
}

fn flag(value: &Json, key: &str) -> Result<bool, CliError> {
    match given(value, key) {
        None => Ok(false),
        Some(Json::Bool(found)) => Ok(*found),
        Some(_) => Err(CliError::usage(format!("{key} is true or false"))),
    }
}

fn months(rule: &Json) -> Result<[bool; 12], CliError> {
    let Some(given) = given(rule, "months") else { return Ok([true; 12]) };
    let mut months = [false; 12];
    for month in s::array(given, "months")? {
        let one = Json::obj(vec![("months", month.clone())]);
        let month = usize::try_from(amount(&one, "months", 0, 1, 12)?).expect("at most 12");
        months[month - 1] = true;
    }
    Ok(months)
}

/// The period and the month of every hour of a year. The first rule that fits an hour decides.
fn calendar(year: i64, rules: &[Fits], holidays: &[&str], names: &[String]) -> Result<Vec<Hour>, CliError> {
    let first = (365 * (year - 1970)..).find(|&day| civil(day).0 == year).expect("the year begins within weeks");
    let days: Vec<i64> = (first..).take_while(|&day| civil(day).0 == year).collect();
    let dates: Vec<String> = days.iter().map(|&day| written(day)).collect();
    if let Some(other) = holidays.iter().find(|holiday| !dates.iter().any(|date| date == *holiday)) {
        return Err(CliError::usage(format!("holidays: {other:?} is no day of {year}")));
    }
    let mut hours = Vec::with_capacity(24 * days.len());
    for (&day, date) in days.iter().zip(&dates) {
        let works = (day + 3).rem_euclid(7) < 5 && !holidays.contains(&date.as_str());
        let month = usize::try_from(civil(day).1).expect("a month");
        for hour in 0..24 {
            let fits = |rule: &&Fits| {
                rule.months[month - 1] && (works || !rule.weekdays) && (rule.from..rule.to).contains(&hour)
            };
            let Some(rule) = rules.iter().find(fits) else {
                return Err(CliError::usage(format!("hours: no row fits {date} from {hour}:00 on")));
            };
            hours.push(Hour { period: rule.period, month: u8::try_from(month).expect("a month") });
        }
    }
    if let Some(unused) = (0..names.len()).find(|&period| hours.iter().all(|hour| hour.period != period)) {
        return Err(CliError::usage(format!("hours: no hour of {year} lies in {:?}", names[unused])));
    }
    Ok(hours)
}

impl Own {
    fn read(file: &Json) -> Result<Self, CliError> {
        let all =
            ["schema", "tariff_from", "year", "mill", "silo", "periods", "any_hour_usd_per_kw", "hours", "holidays"];
        s::object(file, "file", &all)?;
        if s::text(s::required(file, "schema")?, "schema")? != SCHEMA {
            return Err(CliError::usage(format!("schema must be {SCHEMA}")));
        }
        let (mill, silo) = (s::required(file, "mill")?, s::required(file, "silo")?);
        s::object(mill, "mill", &["power_kw", "busy_percent", "start_usd", "stops_apart_hours", "stop_hours"])?;
        s::object(silo, "silo", &["holds_days", "lacking_usd_per_hour"])?;
        let kw = amount(mill, "power_kw", 0, 1, 50_000)?;
        let share = amount(mill, "busy_percent", 0, 20, 95)?;
        if share % 5 != 0 {
            return Err(CliError::usage("busy_percent takes a multiple of 5 from 20 to 95"));
        }
        let mill = Mill {
            share,
            days: amount(silo, "holds_days", 0, 1, 7)?,
            start: amount(mill, "start_usd", 0, 0, 20_000)? * USD,
            gap: amount(mill, "stops_apart_hours", 0, 10, 1000)?,
            repair: amount(mill, "stop_hours", 0, 1, 24)?,
            lost: amount(silo, "lacking_usd_per_hour", 0, 0, 100_000)? * USD,
        };
        let rows = s::array(s::required(file, "periods")?, "periods")?;
        if rows.is_empty() || rows.len() > MOST_PERIODS {
            return Err(CliError::usage(format!("periods takes 1 to {MOST_PERIODS} rows, not {}", rows.len())));
        }
        let (mut names, mut periods) = (Vec::new(), Vec::new());
        for row in rows {
            s::object(row, "periods[]", &["name", "energy_usd_per_kwh", "highest_load_usd_per_kw"])?;
            let name = s::text(s::required(row, "name")?, "name")?.to_owned();
            if names.contains(&name) {
                return Err(CliError::usage(format!("periods: two have the name {name:?}")));
            }
            names.push(name);
            periods.push(Period {
                energy: amount(row, "energy_usd_per_kwh", 5, 0, 1)? * kw,
                month: amount(row, "highest_load_usd_per_kw", 2, 0, 100)? * 1000 * kw,
            });
        }
        let fixed = given(file, "any_hour_usd_per_kw").map(|_| amount(file, "any_hour_usd_per_kw", 2, 0, 100));
        let mut rules = Vec::new();
        for row in s::array(s::required(file, "hours")?, "hours")? {
            s::object(row, "hours[]", &["period", "months", "weekdays", "from", "to"])?;
            let name = s::text(s::required(row, "period")?, "period")?;
            let Some(period) = names.iter().position(|known| known == name) else {
                return Err(CliError::usage(format!("hours: {name:?} is not one of {}", names.join(", "))));
            };
            let (from, to) = (amount(row, "from", 0, 0, 23)?, amount(row, "to", 0, 1, 24)?);
            if from >= to {
                return Err(CliError::usage("hours: from must be before to; give a night as two rows"));
            }
            rules.push(Fits { period, months: months(row)?, weekdays: flag(row, "weekdays")?, from, to });
        }
        let holidays: &[Json] = match given(file, "holidays") {
            None => &[],
            Some(value) => s::array(value, "holidays")?,
        };
        let holidays: Vec<&str> = holidays.iter().map(|day| s::text(day, "holidays")).collect::<Result<_, _>>()?;
        let year = amount(file, "year", 0, 2000, 2100)?;
        let from = given(file, "tariff_from").map(|value| s::text(value, "tariff_from").map(Json::str)).transpose()?;
        Ok(Own {
            mill,
            hours: calendar(year, &rules, &holidays, &names)?,
            names,
            periods,
            fixed: fixed.transpose()?.unwrap_or(0) * 1000 * kw,
            year,
            from: from.unwrap_or(Json::Null),
        })
    }

    /// Money that every way pays: the charge that any hour of a month brings.
    fn always(&self) -> i64 {
        12 * self.fixed
    }

    /// All that a year costs, with the silo as full in the end as at the start.
    fn total(&self, mean: &Mean) -> i64 {
        let half = self.mill.high() / 2 / self.mill.unit() * self.mill.unit();
        let cheapest = self.periods.iter().map(|period| period.energy).min().expect("a tariff has a period");
        mean.cost + half * cheapest / 100 + self.always()
    }

    fn told(&self, way: &str, mean: &Mean, first: i64) -> Json {
        let total = self.total(mean);
        let sum = |counts: &[i64], of: fn(&Period) -> i64| -> i128 {
            counts.iter().zip(&self.periods).map(|(&count, period)| i128::from(count) * i128::from(of(period))).sum()
        };
        let one = i128::from(ONE);
        let usd = |millionths: i128| num(round(millionths, one * i128::from(USD)));
        let places = |millionths: i64, places: u32| {
            decimal(round(i128::from(millionths) * i128::from(10_i64.pow(places)), one), places)
        };
        let rows = self.names.iter().zip(mean.hours.iter().zip(&mean.months)).map(|(name, (&hours, &months))| {
            Json::obj(vec![
                ("name", Json::str(name)),
                ("run_hours", places(hours, 1)),
                ("months_paid", places(months, 2)),
            ])
        });
        Json::obj(vec![
            ("way", Json::str(way)),
            ("total_usd", num(round(i128::from(total), i128::from(USD)))),
            ("saves_usd", num(round(i128::from(first - total), i128::from(USD)))),
            ("saves_percent", decimal(round(1000 * i128::from(first - total), i128::from(first.max(1))), 1)),
            ("energy_usd", usd(sum(&mean.hours, |period| period.energy))),
            ("highest_load_usd", usd(sum(&mean.months, |period| period.month) + i128::from(self.always()) * one)),
            ("starts", places(mean.starts, 0)),
            ("lacking_hours", places(mean.short, 2)),
            ("periods", Json::Arr(rows.collect())),
        ])
    }

    /// For each month and each period but the one with the lowest charge: the first such hour of the first, the middle
    /// and the last day that has one, and the lower charges as paid.
    fn asked(&self) -> Vec<Asked> {
        let mut order: Vec<usize> = (0..self.periods.len()).collect();
        order.sort_by_key(|&period| (self.periods[period].month, period));
        let mut asked = Vec::new();
        for month in 1..=12 {
            for place in (1..order.len()).rev() {
                let mut firsts = BTreeMap::new();
                for (at, hour) in self.hours.iter().enumerate() {
                    if (hour.period, hour.month) == (order[place], month) {
                        firsts.entry(at / 24).or_insert(at);
                    }
                }
                let firsts: Vec<usize> = firsts.into_values().collect();
                let Some(&last) = firsts.last() else { continue };
                let paid = order[..place].iter().map(|&period| 1_usize << period).sum::<usize>();
                let states = [firsts[0], firsts[firsts.len() / 2], last].map(|hour| (hour, paid));
                asked.push(Asked { month, period: order[place], states });
            }
        }
        asked
    }

    /// Ranges of the silo's content in hours of sales.
    fn holds(&self, ranges: &[(usize, usize)]) -> Json {
        let hours = |level: usize| {
            let content = i128::try_from(level).expect("a silo is small") * i128::from(self.mill.unit());
            decimal(round(10 * content, i128::from(self.mill.share)), 1)
        };
        Json::Arr(ranges.iter().map(|&(first, last)| Json::Arr(vec![hours(first), hours(last)])).collect())
    }
}

/// `fconc mill bill`: what a mill's year costs on a tariff.
pub(super) fn bill(args: &[String], ctl: &KernelCtl<'_>) -> Result<VerbOutput, CliError> {
    let source = s::load(args)?;
    let own = Own::read(&source.value)?;
    let dearest = (0..own.periods.len())
        .max_by_key(|&period| (own.periods[period].month, Reverse(period)))
        .expect("a tariff has a period");
    let year = |rule: Rule, asked: &[(usize, usize)]| work_out(&own.mill, &own.hours, &own.periods, rule, asked, ctl);
    let (full, _) = year(Rule::UntilFull, &[])?;
    let (never, _) = year(Rule::NeverIn(dearest), &[])?;
    let asked = own.asked();
    let states: Vec<(usize, usize)> = asked.iter().flat_map(|asked| asked.states).collect();
    let (best, found) = year(Rule::Best, &states)?;
    let first = own.total(&full);
    let limits = asked.iter().zip(found.chunks_exact(3)).map(|(asked, found)| {
        Json::obj(vec![
            ("month", num(asked.month)),
            ("period", Json::str(&own.names[asked.period])),
            ("first_day", own.holds(&found[0])),
            ("middle_day", own.holds(&found[1])),
            ("last_day", own.holds(&found[2])),
        ])
    });
    let periods = own.names.iter().zip(&own.periods).enumerate().map(|(at, (name, period))| {
        Json::obj(vec![
            ("name", Json::str(name)),
            ("hours", num(own.hours.iter().filter(|hour| hour.period == at).count())),
            ("one_month_usd", num(round(i128::from(period.month), i128::from(USD)))),
        ])
    });
    Ok(VerbOutput::MillBill(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(source.digest.to_hex())),
        ("tariff_from", own.from.clone()),
        ("year", num(own.year)),
        ("periods", Json::Arr(periods.collect())),
        (
            "ways",
            Json::Arr(vec![
                own.told("until_full", &full, first),
                own.told("never_in_dearest", &never, first),
                own.told("best", &best, first),
            ]),
        ),
        ("run_if_silo_holds", Json::Arr(limits.collect())),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
