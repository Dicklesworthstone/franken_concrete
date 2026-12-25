//! `fconc forecast calibration`: do supplied forecasts hold what they promise?

use super::CliError;
use super::scenario::{array, integer, load, object, rational, required, text};
use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational;
use fconc_ledger::forecast_registry::calibration::{
    Alarm, CERTAIN, Cell, Judged, Losses, MonitorSpec, Part, Period, Promise, START, Scored, Stratum, UNIT, Unusable,
    Verdict, Watch, report,
};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

/// The one key of `cells` in a document without strata.
const ALL: &str = "all";
const LIMITATION: &str = "The counts are supplied and not checked against registered forecasts. A promise is read as holding in every period, whatever the earlier ones showed. Where periods overlap, verdicts and alarms rest on the file's statement that they are independent. A ClopperPearson row holds for one reading at a planned number of periods. A lower loss than the baseline's is a description: only a lane's registered test decides on skill, and a baseline without a range is easy to beat.";

pub(super) fn judge(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = load(args)?;
    let value = &input.value;
    object(
        value,
        "calibration",
        &[
            "schema",
            "subject",
            "promise",
            "confidence",
            "claim",
            "independent_periods",
            "least_periods",
            "strata",
            "baseline",
            "support",
            "monitors",
            "periods",
        ],
    )?;
    if text(required(value, "schema")?, "schema")? != "FMT-CALIBRATION-IN-2" {
        return Err(CliError::usage("forecast calibration requires schema FMT-CALIBRATION-IN-2"));
    }
    let subject = text(required(value, "subject")?, "subject")?;
    let baseline = baseline(required(value, "baseline")?)?;
    let promise = promise(value, baseline.map(|(_, lags)| lags))?;
    let periods = array(required(value, "periods")?, "periods")?
        .iter()
        .map(|row| period(row, &promise))
        .collect::<Result<Vec<_>, _>>()?;
    let found = report(&promise, &periods).map_err(refused)?;
    let strata = (promise.strata.iter().zip(&found.strata))
        .map(|(stratum, row)| {
            let mut fields = vec![("name", Json::str(&stratum.name))];
            fields.extend(judged(&promise, row, stratum.least_periods));
            Json::obj(fields)
        })
        .collect();
    let monitors = (promise.monitors.iter().zip(&found.monitors))
        .map(|(spec, state)| {
            let first = state.fired.map_or(Json::Null, |number| Json::str(&periods[number].issued_us.to_string()));
            monitor(spec.watches, state, first)
        })
        .collect();
    let support = promise.support.zip(found.support).map(|((asked, forecast), share)| {
        Json::obj(vec![
            ("asked", Json::str(&asked.to_string())),
            ("forecast", Json::str(&forecast.to_string())),
            ("share", decimal(share, UNIT)),
        ])
    });
    let mut promised = vec![("range", decimal(promise.level, UNIT))];
    if !promise.quantiles.is_empty() {
        let levels = promise.quantiles.iter().map(|level| decimal(*level, UNIT)).collect();
        promised.push(("quantiles", Json::Arr(levels)));
    }
    let baseline = baseline.map(|(name, lags)| Json::obj(vec![("name", Json::str(name)), ("lags", count(lags))]));
    Ok(VerbOutput::ForecastCalibration(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ReplayOnly")),
        ("subject", Json::str(subject)),
        ("input_digest", Json::str(&input.digest.to_hex())),
        ("promise", Json::obj(promised)),
        ("confidence", decimal(promise.confidence, UNIT)),
        ("independent_periods", Json::Bool(promise.independent_periods)),
        ("baseline", baseline.unwrap_or(Json::Null)),
        ("verdict", Json::str(found.verdict.word())),
        ("whole", Json::obj(judged(&promise, &found.whole, promise.least_periods))),
        ("strata", Json::Arr(strata)),
        ("support", support.unwrap_or(Json::Null)),
        ("monitors", Json::Arr(monitors)),
        ("skill_count", Json::str("0")),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}

fn refused(error: Unusable) -> CliError {
    match error.code {
        Some(code) => CliError::domain(code, error.why),
        None => CliError::usage(error.why),
    }
}

// --------------------------------------------------------------------------------------------------------------- input
/// The baseline's name, and over how many periods losses may go together.
fn baseline(value: &Json) -> Result<Option<(&str, usize)>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    object(value, "baseline", &["name", "lags"])?;
    Ok(Some((text(required(value, "name")?, "baseline.name")?, small(required(value, "lags")?, "baseline.lags")?)))
}

fn promise(value: &Json, lags: Option<usize>) -> Result<Promise, CliError> {
    let told = required(value, "promise")?;
    object(told, "promise", &["range", "quantiles"])?;
    let (quantiles, level) = match (told.get("range"), told.get("quantiles")) {
        (Some(range), None) => (Vec::new(), share(range, "promise.range")?),
        (None, Some(levels)) => {
            let levels = array(levels, "promise.quantiles")?
                .iter()
                .map(|level| share(level, "promise.quantiles"))
                .collect::<Result<Vec<_>, _>>()?;
            let [first, .., last] = levels[..] else {
                return Err(CliError::usage("promise.quantiles needs two levels or more"));
            };
            (levels, last.saturating_sub(first))
        }
        _ => return Err(CliError::usage("promise holds either range or quantiles")),
    };
    let strata = array(required(value, "strata")?, "strata")?
        .iter()
        .map(|row| {
            object(row, "stratum", &["name", "least_periods"])?;
            Ok(Stratum { name: text(required(row, "name")?, "stratum.name")?.to_owned(), least_periods: least(row)? })
        })
        .collect::<Result<_, CliError>>()?;
    let monitors =
        array(required(value, "monitors")?, "monitors")?.iter().map(monitor_spec).collect::<Result<_, CliError>>()?;
    let support = match required(value, "support")? {
        Json::Null => None,
        row => {
            object(row, "support", &["asked", "forecast"])?;
            let number = |name: &str| whole(required(row, name)?, name);
            Some((number("asked")?, number("forecast")?))
        }
    };
    let claim = match required(value, "claim")? {
        Json::Null => None,
        word => Some(
            [Verdict::Calibrated, Verdict::Miscalibrated, Verdict::InsufficientEvidence]
                .into_iter()
                .find(|verdict| word == &Json::str(verdict.word()))
                .ok_or_else(|| {
                    CliError::usage("claim must be null, Calibrated, Miscalibrated or InsufficientEvidence")
                })?,
        ),
    };
    let independent_periods = match required(value, "independent_periods")? {
        Json::Bool(yes) => *yes,
        _ => return Err(CliError::usage("independent_periods must be true or false")),
    };
    Ok(Promise {
        quantiles,
        level,
        confidence: share(required(value, "confidence")?, "confidence")?,
        least_periods: least(value)?,
        independent_periods,
        strata,
        lags,
        support,
        monitors,
        claim,
    })
}

/// A monitor's registration. A part that is missing reads as empty, which the report refuses with 248.
fn monitor_spec(row: &Json) -> Result<MonitorSpec, CliError> {
    object(row, "monitor", &["watches", "filtration", "increments", "budget", "instance", "restart"])?;
    let told = |name: &str| row.get(name).map_or(Ok(""), |value| text(value, name)).map(str::to_owned);
    let watches = [Watch::Range, Watch::Side]
        .into_iter()
        .find(|what| row.get("watches") == Some(&Json::str(what.word())))
        .ok_or_else(|| CliError::usage("monitor.watches must be Range or Side"))?;
    Ok(MonitorSpec {
        watches,
        filtration: told("filtration")?,
        increments: told("increments")?,
        budget: row.get("budget").map_or(Ok(0), |value| share(value, "budget"))?,
        instance: row.get("instance").map_or(Ok(0), |value| integer(value, "instance"))?,
        restart: told("restart")?,
    })
}

fn period(row: &Json, promise: &Promise) -> Result<Period, CliError> {
    object(row, "period", &["issued_us", "resolved_us", "cells"])?;
    let Json::Obj(cells) = required(row, "cells")? else {
        return Err(CliError::usage("cells must be an object with one cell for each stratum"));
    };
    let cells = cells
        .iter()
        .map(|(name, value)| {
            let place = promise.strata.iter().position(|stratum| &stratum.name == name);
            let stratum = place
                .or((promise.strata.is_empty() && name == ALL).then_some(0))
                .ok_or_else(|| CliError::usage(format!("cells name {name:?}, which is not a registered stratum")))?;
            cell(value, stratum, promise)
        })
        .collect::<Result<_, CliError>>()?;
    let resolved_us = match required(row, "resolved_us")? {
        Json::Null => None,
        at => Some(micros(at, "resolved_us")?),
    };
    Ok(Period { issued_us: micros(required(row, "issued_us")?, "issued_us")?, resolved_us, cells })
}

fn cell(value: &Json, stratum: usize, promise: &Promise) -> Result<Cell, CliError> {
    let mut fields = vec!["of"];
    fields.extend(if promise.quantiles.is_empty() { &["held"][..] } else { &["under", "up_to"] });
    if promise.lags.is_some() {
        fields.extend(["width", "loss", "baseline_loss"]);
    }
    object(value, "cell", &fields)?;
    let number = |name: &str| whole(required(value, name)?, name);
    let line = |name: &str| {
        array(required(value, name)?, name)?.iter().map(|count| whole(count, name)).collect::<Result<Vec<_>, _>>()
    };
    let (held, lines) = if promise.quantiles.is_empty() {
        (number("held")?, Vec::new())
    } else {
        let (under, up_to) = (line("under")?, line("up_to")?);
        if [under.len(), up_to.len()] != [promise.quantiles.len(); 2] {
            return Err(CliError::usage("under and up_to need one count for each quantile"));
        }
        let held = up_to[up_to.len() - 1].checked_sub(under[0]);
        let held = held.ok_or_else(|| CliError::usage("up_to counts at least the outcomes of under"))?;
        (held, under.into_iter().zip(up_to).map(<[u64; 2]>::from).collect())
    };
    let sum = |name: &str| scaled(required(value, name)?, name, CERTAIN);
    let losses = match promise.lags {
        None => None,
        Some(_) => Some(Losses { width: sum("width")?, loss: sum("loss")?, baseline_loss: sum("baseline_loss")? }),
    };
    Ok(Cell { stratum, of: number("of")?, held, lines, losses })
}

fn least(value: &Json) -> Result<usize, CliError> {
    small(required(value, "least_periods")?, "least_periods")
}

fn small(value: &Json, name: &str) -> Result<usize, CliError> {
    usize::try_from(integer(value, name)?).map_err(|_| CliError::usage(format!("{name} must be a count")))
}

fn whole(value: &Json, name: &str) -> Result<u64, CliError> {
    u64::try_from(integer(value, name)?).map_err(|_| CliError::usage(format!("{name} must be a count")))
}

/// A share with at most six decimals, in millionths.
fn share(value: &Json, name: &str) -> Result<i128, CliError> {
    scaled(value, name, UNIT)
}

/// A decimal times `whole`, a power of ten. More decimals than that are refused.
fn scaled(value: &Json, name: &str, whole: i128) -> Result<i128, CliError> {
    let scaled = rational(value, name)?.checked_mul(Rational::from_integer(whole))?;
    if scaled.denominator() != 1 {
        return Err(CliError::usage(format!("{name} must have at most {} decimals", whole.ilog10())));
    }
    Ok(scaled.numerator())
}

fn micros(value: &Json, name: &str) -> Result<i64, CliError> {
    i64::try_from(integer(value, name)?)
        .map_err(|_| CliError::usage(format!("{name} must fit signed 64-bit microseconds")))
}

// -------------------------------------------------------------------------------------------------------------- answer
/// `value`/`whole` as a decimal without trailing zeros. `whole` is a power of ten.
fn decimal(value: i128, whole: i128) -> Json {
    let digits = whole.ilog10() as usize;
    let sign = if value < 0 { "-" } else { "" };
    let value = value.abs();
    let text = format!("{sign}{}.{:0digits$}", value / whole, value % whole);
    Json::str(text.trim_end_matches('0').trim_end_matches('.'))
}

fn count(value: usize) -> Json {
    Json::str(&value.to_string())
}

fn judged(promise: &Promise, row: &Judged, least: usize) -> Vec<(&'static str, Json)> {
    let quantiles = (promise.quantiles.iter().zip(&row.quantiles))
        .map(|(level, line)| {
            let mut fields = vec![("level", decimal(*level, UNIT))];
            fields.extend(part(line));
            fields.push(("under", Json::str(&line.under.to_string())));
            fields.push(("up_to", Json::str(&line.up_to.to_string())));
            Json::obj(fields)
        })
        .collect();
    let mut range = part(&row.range);
    range.push(("held", Json::str(&row.range.up_to.to_string())));
    vec![
        ("verdict", Json::str(row.verdict.word())),
        ("periods", count(row.periods)),
        ("least_periods", count(least)),
        ("open_periods", count(row.open)),
        ("outcomes", Json::str(&row.outcomes.to_string())),
        ("method", Json::str(row.method.word())),
        ("holds_for", Json::str(row.method.holds())),
        ("range", Json::obj(range)),
        ("quantiles", Json::Arr(quantiles)),
        ("score", row.score.as_ref().map_or(Json::Null, score)),
    ]
}

fn part(row: &Part) -> Vec<(&'static str, Json)> {
    let ends = |(low, high)| Json::Arr(vec![decimal(low, UNIT), decimal(high, UNIT)]);
    vec![
        ("verdict", Json::str(row.verdict.word())),
        ("fault", row.fault.map_or(Json::Null, |fault| Json::str(fault.word()))),
        ("interval", row.interval.map_or(Json::Null, ends)),
    ]
}

fn score(row: &Scored) -> Json {
    Json::obj(vec![
        ("mean_width", decimal(row.means.width, CERTAIN)),
        ("mean_loss", decimal(row.means.loss, CERTAIN)),
        ("baseline_mean_loss", decimal(row.means.baseline_loss, CERTAIN)),
        ("difference", decimal(row.difference, CERTAIN)),
        ("standard_error", row.standard_error.map_or(Json::Null, |error| decimal(error, CERTAIN))),
    ])
}

fn monitor(watches: Watch, state: &Alarm, first: Json) -> Json {
    Json::obj(vec![
        ("watches", Json::str(watches.word())),
        ("alarm", Json::Bool(state.fired.is_some())),
        ("alarm_at_issued_us", first),
        ("false_alarm_budget", decimal(state.budget, CERTAIN)),
        ("periods", count(state.periods)),
        ("stake", decimal(state.stake, START)),
        ("highest_stake", decimal(state.highest, START)),
    ])
}
