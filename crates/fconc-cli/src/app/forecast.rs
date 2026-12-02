//! Hypothetical proper-score calculators, delegated to the canonical forecast registry arithmetic.

use super::{CliError, Options, integer, options};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::{Rational, UnitError};
use fconc_ledger::forecast_registry::{
    BinaryForecast, CategoricalForecast, CentralInterval, Quantile, QuantileForecast, WisForecast,
};
use fconc_wire::forecast::{Forecast, Interval, QuantilePoint, ScoreOutput};
use fconc_wire::verbs::VerbOutput;

const MAX_ENTRIES: usize = 1024;

pub(super) fn score(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(
        args,
        &[
            "rule",
            "outcome",
            "unit",
            "quantiles",
            "alpha",
            "lower",
            "upper",
            "median",
            "intervals",
            "probability",
            "probabilities",
        ],
        &[],
    )?;
    let rule = options.required("rule")?;
    let allowed: &[&str] = match rule {
        "quantile" => &["unit", "quantiles"],
        "winkler" => &["unit", "alpha", "lower", "upper"],
        "wis" => &["unit", "median", "intervals"],
        "brier" => &["probability"],
        "categorical" => &["probabilities"],
        _ => {
            return Err(CliError::domain(
                RefusalCode::ImproperScore,
                "Supported rules are quantile, winkler, wis, brier and categorical. This build does not score log densities or CRPS; a finite quantile grid cannot be relabelled CRPS.",
            ));
        }
    };
    for name in options.values.keys() {
        if !matches!(name.as_str(), "rule" | "outcome") && !allowed.contains(&name.as_str()) {
            return Err(CliError::usage(format!("--{name} does not apply to --rule {rule}")));
        }
    }
    let raw_outcome = options.required("outcome")?;
    let output = match rule {
        "quantile" => {
            let unit = target_unit(&options)?;
            let outcome = decimal(raw_outcome, "outcome")?;
            let quantiles = triples(options.required("quantiles")?, "quantiles")?
                .into_iter()
                .map(|[level, value, weight]| Quantile { level, value, weight })
                .collect();
            let forecast = QuantileForecast::new(quantiles).map_err(domain)?;
            let score = forecast.score(outcome).map_err(domain)?;
            let points = forecast
                .quantiles()
                .iter()
                .map(|point| QuantilePoint { level: point.level, value: point.value, weight: point.weight })
                .collect();
            ScoreOutput { forecast: Forecast::Quantile { points, outcome, unit }, score }
        }
        "winkler" => {
            let unit = target_unit(&options)?;
            let outcome = decimal(raw_outcome, "outcome")?;
            let interval = CentralInterval::new(
                decimal(options.required("alpha")?, "alpha")?,
                decimal(options.required("lower")?, "lower")?,
                decimal(options.required("upper")?, "upper")?,
            )
            .map_err(domain)?;
            let score = interval.winkler(outcome).map_err(domain)?;
            ScoreOutput { forecast: Forecast::Winkler { interval: wire_interval(&interval), outcome, unit }, score }
        }
        "wis" => {
            let unit = target_unit(&options)?;
            let outcome = decimal(raw_outcome, "outcome")?;
            let median = decimal(options.required("median")?, "median")?;
            let intervals = triples(options.required("intervals")?, "intervals")?
                .into_iter()
                .map(|[alpha, lower, upper]| CentralInterval::new(alpha, lower, upper))
                .collect::<Result<Vec<_>, _>>()
                .map_err(domain)?;
            let forecast = WisForecast::new(median, intervals).map_err(domain)?;
            let score = forecast.score(outcome).map_err(domain)?;
            let intervals = forecast.intervals().iter().map(wire_interval).collect();
            ScoreOutput { forecast: Forecast::Wis { median: forecast.median(), intervals, outcome, unit }, score }
        }
        "brier" => {
            let outcome = match raw_outcome {
                "0" => false,
                "1" => true,
                _ => return Err(CliError::usage("--rule brier requires --outcome 0 or 1")),
            };
            let forecast = BinaryForecast::new(decimal(options.required("probability")?, "probability")?)
                .map_err(domain)?;
            let score = forecast.brier(outcome).map_err(domain)?;
            ScoreOutput { forecast: Forecast::Binary { probability: forecast.probability(), outcome }, score }
        }
        "categorical" => {
            let outcome = usize::try_from(integer(raw_outcome, "outcome")?)
                .map_err(|_| CliError::usage("--outcome exceeds the supported class-index range"))?;
            let probabilities = entries(options.required("probabilities")?, ',', "probabilities")?
                .into_iter()
                .map(|value| decimal(value, "probabilities"))
                .collect::<Result<Vec<_>, _>>()?;
            let forecast = CategoricalForecast::new(probabilities).map_err(domain)?;
            let score = forecast.brier(outcome).map_err(domain)?;
            ScoreOutput {
                forecast: Forecast::Categorical { probabilities: forecast.probabilities().to_vec(), outcome },
                score,
            }
        }
        _ => unreachable!("rule validated before parsing its operands"),
    };
    Ok(VerbOutput::ForecastScore(output))
}

fn domain(error: UnitError) -> CliError {
    CliError::domain(error.refusal_code(), error.to_string())
}

fn decimal(text: &str, name: &str) -> Result<Rational, CliError> {
    Rational::parse_decimal(text)
        .map_err(|error| CliError::domain(error.refusal_code(), format!("--{name}: {error}")))
}

fn target_unit(options: &Options) -> Result<String, CliError> {
    let unit = options.required("unit")?;
    if unit.len() > 64
        || !unit.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        || !unit.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"_./^-".contains(&byte))
    {
        return Err(CliError::usage(
            "--unit requires an ASCII label starting with a letter, at most 64 bytes, using letters, digits, _, ., /, ^ or -; for example index_points or kg/m^3",
        ));
    }
    Ok(unit.to_owned())
}

fn entries<'a>(text: &'a str, separator: char, option: &str) -> Result<Vec<&'a str>, CliError> {
    let values: Vec<_> = text.split(separator).take(MAX_ENTRIES + 1).map(str::trim).collect();
    if values.len() > MAX_ENTRIES || values.iter().any(|value| value.is_empty()) {
        return Err(CliError::usage(format!("--{option} requires 1 to {MAX_ENTRIES} nonempty entries")));
    }
    Ok(values)
}

fn triples(text: &str, option: &str) -> Result<Vec<[Rational; 3]>, CliError> {
    entries(text, ';', option)?
        .into_iter()
        .map(|row| {
            let mut fields = row.split(':').map(str::trim);
            let (Some(first), Some(second), Some(third), None) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                return Err(CliError::usage(format!("--{option} requires semicolon-separated triples A:B:C")));
            };
            if [first, second, third].iter().any(|field| field.is_empty()) {
                return Err(CliError::usage(format!("--{option} contains an empty triple component")));
            }
            Ok([decimal(first, option)?, decimal(second, option)?, decimal(third, option)?])
        })
        .collect()
}

fn wire_interval(interval: &CentralInterval) -> Interval {
    Interval { alpha: interval.alpha(), lower: interval.lower(), upper: interval.upper() }
}
