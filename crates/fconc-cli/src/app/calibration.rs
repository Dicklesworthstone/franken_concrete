//! `fconc forecast calibration`: do supplied forecasts hold what they promise?

use super::CliError;
use super::scenario::{array, integer, load, object, rational, required, text};
use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational;
use fconc_ledger::forecast_registry::calibration::{
    Alarm, CERTAIN, Cell, Judged, MonitorSpec, Period, Promise, START, Stratum, UNIT, Unusable, Verdict, report,
};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

/// The one key of `held` in a document without strata.
const ALL: &str = "all";

pub(super) fn judge(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = load(args)?;
    let value = &input.value;
    object(
        value,
        "calibration",
        &[
            "schema",
            "subject",
            "level",
            "confidence",
            "claim",
            "independent_periods",
            "least_periods",
            "strata",
            "monitor",
            "periods",
        ],
    )?;
    if text(required(value, "schema")?, "schema")? != "FMT-CALIBRATION-IN-1" {
        return Err(CliError::usage("forecast calibration requires schema FMT-CALIBRATION-IN-1"));
    }
    let subject = text(required(value, "subject")?, "subject")?;
    let promise = promise(value)?;
    let periods = array(required(value, "periods")?, "periods")?
        .iter()
        .map(|row| period(row, &promise.strata))
        .collect::<Result<Vec<_>, _>>()?;
    let found = report(&promise, &periods).map_err(refused)?;
    let strata = (promise.strata.iter().zip(&found.strata))
        .map(|(stratum, row)| {
            let mut fields = vec![("name", Json::str(&stratum.name))];
            fields.extend(judged(row, stratum.least_periods));
            Json::obj(fields)
        })
        .collect();
    let alarm = found.monitor.map(|state| {
        let first = state.fired.map_or(Json::Null, |number| Json::str(&periods[number].issued_us.to_string()));
        monitor(&state, first)
    });
    Ok(VerbOutput::ForecastCalibration(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ReplayOnly")),
        ("subject", Json::str(subject)),
        ("input_digest", Json::str(&input.digest.to_hex())),
        ("level", decimal(promise.level, UNIT)),
        ("confidence", decimal(promise.confidence, UNIT)),
        ("independent_periods", Json::Bool(promise.independent_periods)),
        ("verdict", Json::str(found.verdict.word())),
        ("whole", Json::obj(judged(&found.whole, promise.least_periods))),
        ("strata", Json::Arr(strata)),
        ("monitor", alarm.unwrap_or(Json::Null)),
        ("skill_count", Json::str("0")),
        (
            "limitation",
            Json::str(
                "The counts are supplied and not checked against registered forecasts. Only coverage is judged: a range that holds the promised share of outcomes can still be useless. The promise is read as holding in every period, whatever the earlier ones showed. Where periods overlap, verdicts and the alarm rest on the file's statement that they are independent. A ClopperPearson row holds for one reading at a planned number of periods.",
            ),
        ),
    ]))))
}

fn refused(error: Unusable) -> CliError {
    match error.code {
        Some(code) => CliError::domain(code, error.why),
        None => CliError::usage(error.why),
    }
}

fn promise(value: &Json) -> Result<Promise, CliError> {
    let strata = array(required(value, "strata")?, "strata")?
        .iter()
        .map(|row| {
            object(row, "stratum", &["name", "least_periods"])?;
            Ok(Stratum { name: text(required(row, "name")?, "stratum.name")?.to_owned(), least_periods: least(row)? })
        })
        .collect::<Result<_, CliError>>()?;
    let monitor = match required(value, "monitor")? {
        Json::Null => None,
        row => Some(monitor_spec(row)?),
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
        level: share(value, "level")?,
        confidence: share(value, "confidence")?,
        least_periods: least(value)?,
        independent_periods,
        strata,
        monitor,
        claim,
    })
}

/// A monitor's registration. A part that is missing reads as empty, which the report refuses with 248.
fn monitor_spec(row: &Json) -> Result<MonitorSpec, CliError> {
    object(row, "monitor", &["filtration", "increments", "budget", "instance", "restart"])?;
    let told = |name: &str| row.get(name).map_or(Ok(""), |value| text(value, name)).map(str::to_owned);
    Ok(MonitorSpec {
        filtration: told("filtration")?,
        increments: told("increments")?,
        budget: if row.get("budget").is_some() { share(row, "budget")? } else { 0 },
        instance: row.get("instance").map_or(Ok(0), |value| integer(value, "instance"))?,
        restart: told("restart")?,
    })
}

fn least(value: &Json) -> Result<usize, CliError> {
    usize::try_from(integer(required(value, "least_periods")?, "least_periods")?)
        .map_err(|_| CliError::usage("least_periods must be a count"))
}

/// A share with at most six decimals, in millionths.
fn share(value: &Json, name: &str) -> Result<i128, CliError> {
    let scaled = rational(required(value, name)?, name)?.checked_mul(Rational::from_integer(UNIT))?;
    if scaled.denominator() != 1 {
        return Err(CliError::usage(format!("{name} must have at most six decimals")));
    }
    Ok(scaled.numerator())
}

fn micros(value: &Json, name: &str) -> Result<i64, CliError> {
    i64::try_from(integer(value, name)?)
        .map_err(|_| CliError::usage(format!("{name} must fit signed 64-bit microseconds")))
}

fn period(row: &Json, strata: &[Stratum]) -> Result<Period, CliError> {
    object(row, "period", &["issued_us", "resolved_us", "held"])?;
    let Json::Obj(held) = required(row, "held")? else {
        return Err(CliError::usage("held must be an object of [held, of] pairs"));
    };
    let cells = held
        .iter()
        .map(|(name, pair)| {
            let place = strata.iter().position(|stratum| &stratum.name == name);
            let stratum = place
                .or((strata.is_empty() && name == ALL).then_some(0))
                .ok_or_else(|| CliError::usage(format!("held names {name:?}, which is not a registered stratum")))?;
            let [held, of] = array(pair, name)? else {
                return Err(CliError::usage(format!("held.{name} must be [held, of]")));
            };
            let count = |value: &Json| {
                u64::try_from(integer(value, name)?).map_err(|_| CliError::usage(format!("held.{name}: a count")))
            };
            Ok(Cell { stratum, held: count(held)?, of: count(of)? })
        })
        .collect::<Result<_, CliError>>()?;
    let resolved_us = match required(row, "resolved_us")? {
        Json::Null => None,
        at => Some(micros(at, "resolved_us")?),
    };
    Ok(Period { issued_us: micros(required(row, "issued_us")?, "issued_us")?, resolved_us, cells })
}

/// `value`/`whole` as a decimal without trailing zeros. `whole` is a power of ten.
fn decimal(value: i128, whole: i128) -> Json {
    let digits = whole.ilog10() as usize;
    let text = format!("{}.{:0digits$}", value / whole, value % whole);
    Json::str(text.trim_end_matches('0').trim_end_matches('.'))
}

fn count(value: usize) -> Json {
    Json::str(&value.to_string())
}

fn judged(row: &Judged, least: usize) -> Vec<(&'static str, Json)> {
    vec![
        ("verdict", Json::str(row.verdict.word())),
        ("periods", count(row.periods)),
        ("least_periods", count(least)),
        ("open_periods", count(row.open)),
        ("outcomes", Json::str(&row.outcomes.to_string())),
        ("held", Json::str(&row.held.to_string())),
        ("method", Json::str(row.method.word())),
        ("holds_for", Json::str(row.method.holds())),
        ("interval", Json::Arr(vec![decimal(row.interval.0, UNIT), decimal(row.interval.1, UNIT)])),
    ]
}

fn monitor(state: &Alarm, first: Json) -> Json {
    Json::obj(vec![
        ("alarm", Json::Bool(state.fired.is_some())),
        ("alarm_at_issued_us", first),
        ("false_alarm_budget", decimal(state.budget, CERTAIN)),
        ("periods", count(state.periods)),
        ("stake", decimal(state.stake, START)),
        ("highest_stake", decimal(state.highest, START)),
    ])
}
