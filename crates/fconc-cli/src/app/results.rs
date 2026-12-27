//! `forecast results`: the forecasts that a ledger holds against the figures that came out (plan §10.6, §33.7; BD-009).

use super::mix::check::rounded;
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_core::sha256::sha256;
use fconc_core::units::Rational;
use fconc_ledger::preledger::{Registration, Standing, held};
use fconc_ledger::register::utc;
use fconc_ledger::results::{Fate, Figure, Figures, OUTCOMES, Tally, ends, fate, tallies};
use fconc_ledger::witness::Verifier;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::Path;

/// One read holds about this many rows.
const ROWS: usize = 50;
const LIMITATION: &str = "A score measures distance: less is better, and 0 is a forecast that was exactly right. Few months say nothing about skill. The series of one month move together, and so may months that follow each other, so many rows are not much evidence. No test is made here and no skill is claimed. The figures are the first prints that the project had settled when this program was built; later revisions change nothing. A forecast that was late or not signed in time is never scored. A ledger shows only what was put into it, and somebody who tries many methods will find one that did well by chance.";

/// One method's forecasts for one period, the newest first: why they have no score, and until when they could be signed.
type Group<'a> = (Reverse<String>, [&'a str; 4], (&'static str, Option<&'a str>), i64);

/// To six decimals, or null if the exact number has too many digits. A cell may hold lines from anywhere, and an odd
/// one must not keep the others from being told.
fn six(value: Rational) -> Json {
    rounded(value, 6).unwrap_or(Json::Null)
}

fn mean(sum: Option<Rational>, of: usize) -> Json {
    let mean = sum.and_then(|sum| sum.checked_div(Rational::integer(of as i128)).ok());
    mean.map_or(Json::Null, six)
}

fn count(n: usize) -> Json {
    Json::Str(n.to_string())
}

fn method([lane, forecaster, protocol]: [&str; 3], tally: &Tally) -> Json {
    Json::obj(vec![
        ("lane", Json::str(lane)),
        ("forecaster", Json::str(forecaster)),
        ("learning_protocol", Json::str(protocol)),
        ("periods", Json::Arr(tally.periods.iter().map(|period| Json::str(period)).collect())),
        ("scored", count(tally.scored)),
        ("mean_score", mean(tally.score, tally.scored)),
        ("project_mean_score", mean(tally.project, tally.scored)),
        ("baseline_mean_score", mean(tally.baseline, tally.scored)),
        ("better_than_project", count(tally.beat_project)),
        ("better_than_baseline", count(tally.beat_baseline)),
        ("figure_inside_range", count(tally.inside)),
    ])
}

fn row(digest: &str, forecast: &Registration, figure: &Figure, score: Rational, inside: bool) -> Json {
    let quantiles = forecast.quantiles.quantiles().iter().map(|quantile| six(quantile.value));
    Json::obj(vec![
        ("digest", Json::str(digest)),
        ("lane", Json::str(&forecast.lane)),
        ("series", Json::str(&forecast.series)),
        ("period", Json::str(&forecast.target)),
        ("forecaster", Json::str(&forecast.forecaster)),
        ("learning_protocol", Json::str(&forecast.protocol)),
        ("quantiles", Json::Arr(quantiles.collect())),
        ("figure", six(figure.value)),
        ("published_at", Json::str(&figure.published_at)),
        ("published_at_basis", Json::str(&figure.published_basis)),
        ("source_sha256", Json::str(&figure.source)),
        ("inside_range", Json::Bool(inside)),
        ("score", six(score)),
        ("project_score", six(figure.project)),
        ("baseline_score", six(figure.baseline)),
        ("baseline_rule", Json::str(&figure.rule)),
    ])
}

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["store", "lane", "period"], &[])?;
    let store = options.required("store")?;
    let (lane, period) = (options.optional("lane"), options.optional("period"));
    let figures = Figures::read(OUTCOMES).map_err(|what| CliError::usage(format!("the settled figures: {what}")))?;
    let (book, checkpoint) = held(Path::new(store), &mut Verifier::digicert()).map_err(|error| CliError {
        exit: error.exit(),
        code: error.refusal(),
        also: Vec::new(),
        what: format!("Cannot read the forecasts in {store:?}: {error}"),
    })?;

    let asked = |forecast: &Registration| {
        lane.is_none_or(|lane| lane == forecast.lane) && period.is_none_or(|period| period == forecast.target)
    };
    let mut book = book;
    if lane.is_some() || period.is_some() {
        let lanes = book.lanes().into_iter().map(|(name, held)| {
            let periods: Vec<_> = held.targets.into_iter().collect();
            format!("{name} ({})", periods.join(", "))
        });
        let lanes: Vec<_> = lanes.collect();
        book.keep(asked);
        if book.forecasts().next().is_none() {
            let lanes = if lanes.is_empty() { "no forecast".to_owned() } else { lanes.join(", ") };
            return Err(CliError::usage(format!("No forecast in {store:?} fits. It holds {lanes}")));
        }
    }
    let mut scored = Vec::new();
    let mut others: BTreeMap<Group<'_>, usize> = BTreeMap::new();
    for (digest, forecast) in book.forecasts() {
        let why = match fate(&book, digest, &figures) {
            Some(Fate::Scored { figure, score, inside }) => {
                scored.push((digest, forecast, figure, score, inside));
                continue;
            }
            Some(Fate::NoFigure(status)) => ("NoFigure", Some(status)),
            Some(Fate::OtherTerms) => ("OtherTerms", None),
            Some(Fate::TooLong) => ("TooManyDigits", None),
            Some(Fate::DoesNotCount(Standing::Late)) => ("Late", None),
            Some(Fate::DoesNotCount(_)) => ("Unwitnessed", None),
            Some(Fate::Waiting) | None => ("NotSettledYet", None),
        };
        let method = [&*forecast.lane, &*forecast.target, &*forecast.forecaster, &*forecast.protocol];
        *others.entry((Reverse(ends(&forecast.target)), method, why, figures.cutoff(forecast))).or_default() += 1;
    }
    // The newest first, and what belongs together side by side.
    scored.sort_by_cached_key(|(_, row, ..)| {
        (Reverse(ends(&row.target)), [&row.lane, &row.series, &row.forecaster, &row.protocol].map(String::clone))
    });
    let rows = scored
        .iter()
        .take(ROWS)
        .map(|(digest, forecast, figure, score, inside)| row(digest, forecast, figure, *score, *inside));
    let methods = tallies(&book, &figures);
    let methods = methods.iter().map(|(key, tally)| method(*key, tally)).collect();
    let not_scored = others.iter().map(|((_, [lane, period, forecaster, protocol], (why, status), cutoff), n)| {
        Json::obj(vec![
            ("lane", Json::str(lane)),
            ("period", Json::str(period)),
            ("forecaster", Json::str(forecaster)),
            ("learning_protocol", Json::str(protocol)),
            ("why", Json::str(why)),
            ("settlement", status.map_or(Json::Null, Json::str)),
            ("cutoff", Json::str(&utc(*cutoff))),
            ("forecasts", count(*n)),
        ])
    });
    let (settled, without) = figures.count();
    let digest: String = sha256(OUTCOMES.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(VerbOutput::ForecastResults(JsonDocument(Json::obj(vec![
        ("scope", Json::str("KeptForecastsAgainstFirstPrints")),
        ("store", Json::str(store)),
        ("checkpoint", super::ledger::checkpoint_json(checkpoint)),
        (
            "figures",
            Json::obj(vec![
                ("file", Json::str("archive/forecasts/outcomes.json")),
                ("sha256", Json::Str(digest)),
                ("settled", count(settled)),
                ("without_figure", count(without)),
                ("latest", figures.latest().map_or(Json::Null, Json::str)),
            ]),
        ),
        ("scored", count(scored.len())),
        ("methods", Json::Arr(methods)),
        ("forecasts", Json::Arr(rows.collect())),
        ("forecasts_left_out", count(scored.len().saturating_sub(ROWS))),
        ("not_scored", Json::Arr(not_scored.collect())),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
