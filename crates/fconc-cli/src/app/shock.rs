//! What a change in a state's demand or a stopped kiln would have done to US cement (plan §44.30, BD-117).
//!
//! `tools/twin/shock_table.py` builds `archive/twin/shock.json`, which is compiled in: the last twelve months of USGS's
//! districts, who supplies whom by distance, and how much less a district shipped in the past after its kilns made less.
//! The program answers the same questions, and `tests/twin_shock.rs` holds both to the same tons.

use super::plants::{field, items, selection, text};
use super::{CliError, integer, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use fconc_world::haul::shares;

const TABLE: &str = include_str!("../../../../archive/twin/shock.json");
const MILLION: i64 = 1_000_000;
const LIMITATION: &str = "This is a change against months that happened, worked out from how USGS's districts behaved before, and no forecast. Who supplies a state is guessed from distance and everybody's totals; `fconc twin rail` sets the guess beside the part that is public. A stopped kiln is taken to have made an equal share of what its district made that month, which is less than it can make, and no other kiln runs harder for it. What a district ships less after its kilns make less is a habit of the past and not the effect of a breakdown: some kilns stopped because sales were poor (`checks.loss.before`), and others were planned for with stocks. The range holds only how well the months since 2016 pin down that habit, and not the other surprises of a month. The answer ends five months after the change; some sales are lost later. Who sells what the district then does not is not settled, so nobody is named. If demand stays changed for years, kilns keep more of their sales and imports give way more than here: see `fconc twin swing`. Stocks are those of the end of 2023, the last in the archive by district. No row says what one plant made or shipped.";

fn number(value: &Json) -> i64 {
    text(value).parse().expect("the compiled shock table holds whole numbers")
}

/// A number that the table holds as a number: kilns, tons a day, days in a month.
fn count(value: &Json) -> i64 {
    let Json::Int(n) = value else { panic!("the compiled shock table should hold a number here") };
    i64::try_from(*n).expect("a small number")
}

/// Whole numbers go on the wire as text.
pub(super) fn whole(n: i64) -> Json {
    Json::Str(n.to_string())
}

/// n/d to the nearest whole number, halves away from zero.
pub(super) fn half_up(n: i64, d: i64) -> i64 {
    (2 * n.abs() + d) / (2 * d) * n.signum()
}

/// n of d in percent with one decimal; null for a part of nothing.
pub(super) fn percent(n: i64, d: i64) -> Json {
    if d == 0 {
        return Json::Null;
    }
    tenths(half_up(n * 1000, d))
}

/// So many tenths as a number with one decimal.
pub(super) fn tenths(n: i64) -> Json {
    let sign = if n < 0 { "-" } else { "" };
    Json::Str(format!("{sign}{}.{}", n.abs() / 10, n.abs() % 10))
}

/// The month after `month`, both as `YYYY-MM`.
fn next(month: &str) -> String {
    let (year, number) = month.split_once('-').expect("a month of the table");
    match number {
        "12" => format!("{}-01", year.parse::<u32>().expect("a year") + 1),
        _ => format!("{year}-{:02}", number.parse::<u32>().expect("a month") + 1),
    }
}

/// Of one origin's twelve numbers, those of the months asked for.
fn sum(row: &Json, key: &str, months: &std::ops::Range<usize>) -> i64 {
    items(field(row, key))[months.clone()].iter().map(number).sum()
}

pub(super) fn shock(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["state", "percent", "district", "kilns", "from", "months"], &[])?;
    let (state, _) = selection(&opts)?;
    let (district, change, kilns) = (opts.optional("district"), opts.optional("percent"), opts.optional("kilns"));
    if state.is_some() && district.is_some() {
        return Err(CliError::usage("Give --state or --district, not both"));
    }
    if state.is_some() != change.is_some() || district.is_some() != kilns.is_some() {
        return Err(CliError::usage("--state goes with --percent, and --district with --kilns"));
    }
    let table = Json::parse(TABLE).expect("the compiled shock table is JSON");
    let year: Vec<&str> = items(field(&table, "year")).iter().map(text).collect();
    let asked = state.is_some() || district.is_some();
    let (start, length) = (opts.optional("from"), opts.optional("months"));
    if !asked && (start.is_some() || length.is_some()) {
        return Err(CliError::usage("--from and --months go with --state or --district"));
    }
    let start = start.unwrap_or(year[0]);
    let first = year.iter().position(|month| *month == start);
    let length = usize::try_from(length.map_or(Ok(if asked { 1 } else { 12 }), |text| integer(text, "months"))?);
    let months = match (first, length) {
        (Some(first), Ok(length)) if (1..=year.len() - first).contains(&length) => first..first + length,
        _ => {
            let (from, to) = (year[0], year[year.len() - 1]);
            return Err(CliError::usage(format!("The months must be one or more in a row from {from} to {to}")));
        }
    };
    let origins = items(field(&table, "origins"));
    let days: i64 = items(field(&table, "days"))[months.clone()].iter().map(count).sum();

    // What each origin ships more, by the map, when the state's areas take some percent more.
    let mut more = vec![0; origins.len()];
    let mut moved = Json::Null;
    if let (Some(state), Some(change)) = (state, change) {
        let change = change.parse::<i64>().ok().filter(|p| (-100..=100).contains(p));
        let change = change.ok_or_else(|| CliError::usage("--percent takes a whole number from -100 to 100"))?;
        let own: Vec<&Json> =
            items(field(&table, "areas")).iter().filter(|area| text(field(area, "state")) == state).collect();
        if own.is_empty() {
            return Err(CliError::usage(format!("{state} is not one of the 48 joined states or DC")));
        }
        let (mut taken, mut extra) = (0, 0);
        for area in own {
            let tons = sum(area, "taken", &months);
            let part = half_up(tons * change, 100);
            let from: Vec<i64> = items(field(area, "from")).iter().map(number).collect();
            for (total, tons) in more.iter_mut().zip(shares(part.abs(), &from).expect("every area has a supplier")) {
                *total += tons * part.signum();
            }
            taken += tons;
            extra += part;
        }
        moved = Json::obj(vec![("state", Json::str(state)), ("taken", whole(taken)), ("change", whole(extra))]);
    }

    let mut loss = Json::Null;
    if let (Some(name), Some(kilns)) = (district, kilns) {
        let origin = origins.iter().find(|o| text(field(o, "name")) == name && o.get("kilns").is_some());
        let origin = origin.ok_or_else(|| {
            CliError::usage(format!("No district is called {name:?}; fconc twin shock lists them under `origins`"))
        })?;
        let all = count(field(origin, "kilns"));
        let stopped = i64::try_from(integer(kilns, "kilns")?).ok().filter(|n| (1..=all).contains(n));
        let stopped = stopped.ok_or_else(|| CliError::usage(format!("{name} has 1 to {all} kilns to stop")))?;
        let made = &items(field(origin, "clinker"))[months.clone()];
        let lost: Vec<i64> = made.iter().map(|tons| half_up(number(tons) * stopped, all)).collect();
        let habit = field(&table, "loss");
        let rate: Vec<i64> = items(field(habit, "per_million")).iter().map(number).collect();
        let mut month = start.to_owned();
        let (mut total, mut rows) = (0, Vec::new());
        for t in 0..lost.len() + rate.len() - 1 {
            let of =
                |(k, rate): (usize, &i64)| t.checked_sub(k).and_then(|m| lost.get(m)).map_or(0, |tons| tons * rate);
            let less = half_up(rate.iter().enumerate().map(of).sum(), MILLION);
            rows.push(Json::obj(vec![
                ("month", Json::str(month.as_str())),
                ("clinker_lost", whole(lost.get(t).copied().unwrap_or(0))),
                ("shipped_less", whole(less)),
            ]));
            total += less;
            month = next(&month);
        }
        let gone: i64 = lost.iter().sum();
        let wide = half_up(gone * number(field(habit, "range")), MILLION);
        loss = Json::obj(vec![
            ("district", Json::str(name)),
            ("kilns", whole(stopped)),
            ("clinker_lost", whole(gone)),
            ("shipped_less", whole(total)),
            ("low", whole(total - wide)),
            ("high", whole(total + wide)),
            ("by_month", Json::Arr(rows)),
        ]);
    }

    let row = |(origin, more): (&Json, &i64)| {
        let shipped = sum(origin, "shipped", &months);
        let kilns = origin.get("kilns").map(count);
        let given = |key: &str| origin.get(key).cloned().unwrap_or(Json::Null);
        let used = kilns.map_or(Json::Null, |_| {
            percent(sum(origin, "clinker", &months), count(field(origin, "tons_a_day")) * days)
        });
        Json::obj(vec![
            ("name", field(origin, "name").clone()),
            ("shipped", whole(shipped)),
            ("change", if state.is_some() { whole(*more) } else { Json::Null }),
            ("change_percent", if state.is_some() { percent(*more, shipped) } else { Json::Null }),
            ("kilns", kilns.map_or(Json::Null, whole)),
            ("kilns_used_percent", used),
            ("days_of_maintenance", given("days_of_maintenance")),
            ("clinker_stock", given("clinker_stock")),
            ("cement_stock", given("cement_stock")),
        ])
    };
    let shown = origins.iter().zip(&more).filter(|(o, _)| district.is_none_or(|name| text(field(o, "name")) == name));
    let shown = Json::Arr(shown.map(row).collect());
    Ok(VerbOutput::TwinShock(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ChangeNotObserved")),
        ("last_evidence_us", field(&table, "last_evidence_us").clone()),
        ("credit", field(&table, "credit").clone()),
        ("sources", field(&table, "sources").clone()),
        ("months", Json::Arr(year[months].iter().map(|month| Json::str(month)).collect())),
        ("demand", moved),
        ("loss", loss),
        ("origins", shown),
        ("checks", field(&table, "checks").clone()),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
