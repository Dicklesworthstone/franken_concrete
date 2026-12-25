//! US cement run month by month for two years from what each area wants (plan §44.38, BD-125).
//!
//! `tools/twin/run_table.py` fits three numbers to USGS's monthly record, judges them on years that they were not
//! fitted on, and writes `archive/twin/run.json`, which is compiled in. The program answers the same questions, and
//! `tests/twin_run.rs` holds both to the same tons. All sums are in whole numbers.

use super::plants::{field, items, text};
use super::shock::{percent, whole};
use super::swing::{ONE, costs, nearness, number, numbers, power, sent, tons};
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/run.json");
const YEAR: usize = 12;
/// Months of a run.
const SPAN: usize = 24;
/// Years that say how a district's kilns spread their clinker over the months.
const USUAL: usize = 5;
/// Months of sales that its kilns answer to.
const LATELY: usize = 3;
/// The mean of one to five whole numbers is a whole number of these parts.
const SIXTIETHS: i128 = 60;
/// The year of the first month on record.
const FIRST: usize = 2004;
const LIMITATION: &str = "A run says who would meet a demand that is given, and forecasts no demand. Without --start it repeats the demand of the last twelve months on record. It knows the months before its start and then only what each area wants, in portland and blended cement. Its numbers were fitted on some years and judged on others (`checks.fits`). There its sales and imports were nearer than those of the rules that know no places, in both years of the runs. Freight alone did nearly as well in the first year since 2016 (`freight_alone`), and the other two numbers earn their place in the second year and in the slump. A run that starts in 2006 to 2014 or in 2016 to 2024 uses the numbers of the other years, so its sales and imports beside `really` are no hindsight; those of 2015 and 2025 partly are. The rule for clinker has no fitted number, but it was chosen after a look at all years. It helps when sales fall by much. Since 2016 it was no better than to repeat the usual months, and it nearly always has a little too much clinker made (`checks.part`, `checks.runs`). The sum of a year's imports is often far off. The run has too much come from abroad in the slump of 2008 and 2009 and in the runs that start in 2011 to 2013. In those that start in 2021 to 2024 it leaves too little to the importers and too much to the kilns. `miss` says how far off a year of a district is, and no single month of one should be planned with. In no judged year did the nation's demand move further than `checks.demand` says, so a larger --percent goes beyond what was tried. The rule says that a district which sells less pulls harder after some months, and not why: cheaper cement would look so, and so would importers who stay away. Other numbers fit nearly as well (`checks.near`). It knows no prices, duties, owners or new kilns. Its freight is at the rates of 2024 and from the plants of today in every year, and after 2023 imports are divided among the ports as in 2023. No kiln breaks down in it but as often as usual. `checks.stocks` shows that a run says nothing about stocks. Districts in `too_full` would have to make more than their kilns can, so others would send part of that cement. No row says what one plant made or shipped.";

/// What USGS printed, month by month from January 2004 on.
struct Record {
    areas: Vec<String>,
    districts: Vec<String>,
    wanted: Vec<Vec<i64>>,
    sold: Vec<Vec<i64>>,
    /// Clinker, `None` where USGS withheld it.
    made: Vec<Vec<Option<i64>>>,
    imports: Vec<i64>,
}

/// The numbers of a run: those that were fitted on other years, if it starts in a year that was judged.
struct Rule {
    /// The month of the record at which the run starts.
    at: usize,
    pull: Vec<i128>,
    near: Vec<Vec<i128>>,
    freight: i128,
    idle: i128,
    memory: i128,
}

impl Rule {
    fn new(start: &Json, at: usize) -> Self {
        let of = |key: &str| i128::from(number(field(start, key)));
        Self {
            at,
            pull: numbers(field(start, "pull")).into_iter().map(i128::from).collect(),
            near: nearness(&costs(), of("freight")),
            freight: of("freight"),
            idle: of("use"),
            memory: of("memory"),
        }
    }
}

/// A run: what the areas want in each month, what each district sells and makes, and what is imported.
struct Months {
    demand: Vec<i64>,
    sold: Vec<Vec<i64>>,
    made: Vec<Vec<i64>>,
    imports: Vec<i64>,
}

fn maybe(value: &Json) -> Option<i64> {
    if matches!(value, Json::Null) { None } else { Some(number(value)) }
}

/// The sums over rows, month by month.
fn sums(rows: &[Vec<i64>]) -> Vec<i64> {
    (0..SPAN).map(|k| rows.iter().map(|row| row[k]).sum()).collect()
}

/// The name of a month, also beyond the record.
fn name(at: usize) -> String {
    format!("{}-{:02}", FIRST + at / YEAR, at % YEAR + 1)
}

impl Record {
    fn new(table: &Json) -> Self {
        let districts = items(field(table, "districts"));
        Self {
            areas: items(field(table, "areas")).iter().map(|area| text(area).to_owned()).collect(),
            districts: districts.iter().map(|d| text(field(d, "name")).to_owned()).collect(),
            wanted: items(field(table, "wanted")).iter().map(numbers).collect(),
            sold: districts.iter().map(|d| numbers(field(d, "sold"))).collect(),
            made: districts.iter().map(|d| items(field(d, "clinker")).iter().map(maybe).collect()).collect(),
            imports: numbers(field(table, "imports")),
        }
    }

    /// What the areas want in each month of a run, with `change` percent more in all of them or in one. A month that is
    /// not on record is like the one a year before.
    fn demand(&self, at: usize, change: i64, area: Option<&str>) -> Vec<Vec<i64>> {
        let row = |(name, wanted): (&String, &Vec<i64>)| {
            let mut known: Vec<i64> = wanted.iter().skip(at).take(SPAN).copied().collect();
            while known.len() < SPAN {
                let k = known.len();
                known.push(if k < YEAR { wanted[at + k - YEAR] } else { known[k - YEAR] });
            }
            if area.is_none_or(|area| area == name) {
                for tons in &mut known {
                    *tons = *tons * (100 + change) / 100;
                }
            }
            known
        };
        self.areas.iter().zip(&self.wanted).map(row).collect()
    }

    /// The months of a run.
    fn run(&self, rule: &Rule, change: i64, area: Option<&str>) -> Months {
        let (at, kilns) = (rule.at, self.sold.len());
        let before = at - YEAR..at;
        let all: i64 = self.sold.iter().chain([&self.imports]).map(|row| row[before.clone()].iter().sum::<i64>()).sum();
        let took: i64 = self.wanted.iter().map(|row| row[before.clone()].iter().sum::<i64>()).sum();
        let demand = self.demand(at, change, area);
        // A mean of each district's sales over those of the same month before the start.
        let mut kept = vec![ONE; kilns];
        let (mut sold, mut imports) = (vec![Vec::new(); kilns], Vec::new());
        for k in 0..SPAN {
            let mut now = rule.pull.clone();
            for (pull, kept) in now.iter_mut().zip(&kept) {
                *pull = *pull * power((-rule.idle * (kept - ONE)).div_euclid(rule.freight)) / ONE;
            }
            let wanted: Vec<i64> = demand.iter().map(|row| row[k]).collect();
            let shipped: Vec<i128> = sent(&rule.near, &now, &wanted)
                .into_iter()
                .map(|tons| tons * i128::from(all) / i128::from(took))
                .collect();
            for (d, tons) in shipped[..kilns].iter().enumerate() {
                let usual = i128::from(self.sold[d][at - YEAR + k % YEAR]);
                kept[d] += (tons * ONE / usual - kept[d]).div_euclid(rule.memory);
            }
            for (sold, shipped) in sold.iter_mut().zip(&shipped) {
                sold.push(tons(*shipped));
            }
            imports.push(tons(shipped[kilns..].iter().sum()));
        }
        let made = sold.iter().enumerate().map(|(d, run)| self.clinker(d, at, run)).collect();
        Months { demand: sums(&demand), sold, made, imports }
    }

    /// The clinker that a district's kilns make in each month of a run in which it sells `run`: that of the year before,
    /// spread as usual over its months, and more or less in step with the sales of the last three months.
    fn clinker(&self, district: usize, at: usize, run: &[i64]) -> Vec<i64> {
        let (made, sold) = (&self.made[district], &self.sold[district]);
        let usual: Vec<i128> = (0..YEAR)
            .map(|month| {
                let years = (1..=USUAL).filter_map(|back| (at + month).checked_sub(back * YEAR));
                let same: Vec<i128> = years.filter_map(|t| made[t].map(i128::from)).collect();
                // `tools/twin/run_table.py` refuses to build a table in which a month has no year.
                same.iter().sum::<i128>() * SIXTIETHS / i128::try_from(same.len()).expect("five years at most")
            })
            .collect();
        // Last year's level, by the months of it that USGS did not withhold.
        let last = made[at - YEAR..at].iter().zip(&usual);
        let last: Vec<(i128, i128)> =
            last.filter_map(|(tons, usual)| tons.map(|tons| (i128::from(tons), *usual))).collect();
        let level: i128 = last.iter().map(|(tons, _)| tons).sum();
        let of: i128 = last.iter().map(|(_, usual)| usual).sum();
        let known: Vec<i64> = sold[..at].iter().chain(run).copied().collect();
        let lately = |t: usize| -> i128 { known[t + 1 - LATELY..=t].iter().map(|tons| i128::from(*tons)).sum() };
        let month = |k: usize| {
            let then = lately(at - YEAR + k % YEAR);
            tons(usual[k % YEAR] * level * lately(at + k) / (of * then))
        };
        (0..run.len()).map(month).collect()
    }
}

/// The sum of a month over rows of the record, `None` where one is withheld.
fn counted(rows: &[Vec<Option<i64>>], t: usize) -> Option<i64> {
    rows.iter().map(|row| row[t]).sum()
}

/// A sum of the run: its months here and in the run beside it, what USGS counted, and the twelve months before.
struct Line {
    key: &'static str,
    months: Vec<i64>,
    beside: Option<Vec<i64>>,
    counted: Option<Vec<Option<i64>>>,
    before: Option<i64>,
}

fn or_null(tons: Option<i64>) -> Json {
    tons.map_or(Json::Null, whole)
}

fn list(row: &[i64]) -> Json {
    Json::Arr(row.iter().map(|tons| whole(*tons)).collect())
}

/// One of the two years of a run, with every sum.
fn year(lines: &[Line], at: usize, of: std::ops::Range<usize>) -> Json {
    let months = [at + of.start, at + of.end - 1].map(|t| Json::Str(name(t)));
    let mut row = vec![("months", Json::Arr(months.to_vec()))];
    for line in lines {
        let tons: i64 = line.months[of.clone()].iter().sum();
        let other = line.beside.as_ref().map_or(line.before, |beside| Some(beside[of.clone()].iter().sum()));
        let mut cells = vec![
            ("tons", whole(tons)),
            ("beside", or_null(other)),
            ("change_percent", other.map_or(Json::Null, |other| percent(tons - other, other))),
        ];
        if let Some(counted) = &line.counted {
            cells.push(("really", or_null(counted[of.clone()].iter().copied().sum())));
        }
        row.push((line.key, Json::obj(cells)));
    }
    Json::obj(row)
}

/// The answer to a question: a run that starts at month `at` of the record.
fn told(record: &Record, start: &Json, at: usize, change: Option<i64>, area: Option<&str>) -> Json {
    let rule = Rule::new(start, at);
    let run = record.run(&rule, change.unwrap_or(0), area);
    // Beside the run with the demand of the record, or beside the twelve months before if that was asked for.
    let beside = change.map(|_| record.run(&rule, 0, None));
    let known = SPAN.min(record.imports.len() - at);
    let some = |row: &Vec<i64>| -> Vec<Option<i64>> { row.iter().copied().map(Some).collect() };
    let sold: Vec<_> = record.sold.iter().map(some).collect();
    let line = |key, of: fn(&Months) -> Vec<i64>, rows: &[Vec<Option<i64>>]| Line {
        key,
        months: of(&run),
        beside: beside.as_ref().map(of),
        counted: Some((0..SPAN).map(|k| if k < known { counted(rows, at + k) } else { None }).collect()),
        before: (at - YEAR..at).map(|t| counted(rows, t)).sum(),
    };
    let lines = [
        Line {
            key: "demand",
            months: run.demand.clone(),
            beside: beside.as_ref().map(|beside| beside.demand.clone()),
            counted: None,
            before: Some(record.wanted.iter().map(|row| row[at - YEAR..at].iter().sum::<i64>()).sum()),
        },
        line("kilns", |run| sums(&run.sold), &sold),
        line("imports", |run| run.imports.clone(), &[some(&record.imports)]),
        line("clinker", |run| sums(&run.made), &record.made),
    ];
    let most = items(field(start, "capacity")).iter().map(number);
    let too_full = record.districts.iter().zip(&run.made).zip(most).filter_map(|((name, made), most)| {
        let over = made.chunks(YEAR).any(|year| year.iter().sum::<i64>() > most);
        over.then(|| Json::str(name))
    });
    let mut cells = vec![
        ("start", Json::Str(name(at))),
        ("percent", or_null(change)),
        ("area", area.map_or(Json::Null, Json::str)),
        ("freight", field(start, "freight").clone()),
        ("use", field(start, "use").clone()),
        ("memory", field(start, "memory").clone()),
        ("fitted_on", field(start, "fitted_on").clone()),
        ("known", Json::Str(known.to_string())),
        ("beside", Json::str(if beside.is_some() { "the_run_without_the_change" } else { "the_year_before" })),
        ("years", Json::Arr(vec![year(&lines, at, 0..YEAR), year(&lines, at, YEAR..SPAN)])),
        ("too_full", Json::Arr(too_full.collect())),
        ("months", Json::Arr((0..SPAN).map(|k| Json::Str(name(at + k))).collect())),
    ];
    let mut really = Vec::new();
    for line in &lines {
        cells.push((line.key, list(&line.months)));
        if let Some(counted) = &line.counted {
            really.push((line.key, Json::Arr(counted.iter().copied().map(or_null).collect())));
        }
    }
    cells.push(("really", Json::obj(really)));
    let district = |((name, sold), made): ((&String, &Vec<i64>), &Vec<i64>)| {
        Json::obj(vec![("name", Json::str(name)), ("sold", list(sold)), ("clinker", list(made))])
    };
    let rows = record.districts.iter().zip(&run.sold).zip(&run.made);
    cells.push(("districts", Json::Arr(rows.map(district).collect())));
    Json::obj(cells)
}

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["start", "percent", "area"], &[])?;
    let table = Json::parse(TABLE).expect("the compiled run table is JSON");
    let record = Record::new(&table);
    let area = opts.optional("area");
    let change = match opts.optional("percent") {
        None if area.is_some() => return Err(CliError::usage("--area goes with --percent")),
        None => None,
        Some(given) => {
            let change = given.parse::<i64>().ok();
            let change = change.filter(|n| n.to_string() == given && (1..=50).contains(&n.unsigned_abs()));
            Some(change.ok_or_else(|| CliError::usage("--percent is a whole number from -50 to 50, and not 0"))?)
        }
    };
    if let Some(name) = area.filter(|name| !record.areas.iter().any(|known| known == name)) {
        let words = format!("No area is called {name:?}; fconc twin run lists them under `areas`");
        return Err(CliError::usage(words));
    }
    // The last one begins where the record ends, and the others in a January.
    let starts = items(field(&table, "starts"));
    let (ahead, years) = starts.split_last().expect("the compiled run table has starts");
    let month = |start: &Json| text(field(start, "month")).to_owned();
    let start = match opts.optional("start") {
        None => Some(ahead),
        Some(year) => years.iter().find(|start| month(start) == format!("{year}-01")),
    };
    let start = start.ok_or_else(|| CliError::usage("--start is a year from 2006 to 2026"))?;
    let begins = month(start);
    let at = (0..=record.imports.len()).find(|at| name(*at) == begins).expect("a run starts in the record or after it");
    let answer = told(&record, start, at, change, area);
    let given = |key: &'static str| (key, field(&table, key).clone());
    let district = |d: &Json| Json::obj(["name", "miss"].map(|key| (key, field(d, key).clone())).to_vec());
    Ok(VerbOutput::TwinRun(JsonDocument(Json::obj(vec![
        ("scope", Json::str("MonthByMonth")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        ("starts", Json::Arr(years.iter().map(|start| Json::str(&month(start)[..4])).collect())),
        given("areas"),
        ("districts", Json::Arr(items(field(&table, "districts")).iter().map(district).collect())),
        ("run", answer),
        given("checks"),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
