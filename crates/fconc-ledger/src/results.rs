//! What became of the forecasts in a cell (plan §10.6: INV-FCST-1, INV-FCST-2 and INV-FCST-6; BD-009).
//!
//! The project settles its own forecasts on the first print of each lane's publication. `forecast_lanes.py` writes the
//! figures, with the scores of its forecast and of the lane's baseline, to `archive/forecasts/outcomes.json`. [`fate`]
//! holds any forecast of the same lane, series and period against that figure by the same score.
//!
//! A line in a cell may come from anywhere and names its own terms and release date, so its own word is not enough: a
//! forecast is scored only if it has the lane's terms and weights, and only if it was written and signed before the
//! cutoff of the lane as well as its own.
//!
//! The scores of one month's series go together, and so may those of neighbouring months. [`Tally`] adds them up; it
//! tests nothing.

use crate::preledger::{Book, Registration, Standing, instant, terms, text};
use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational;
use std::collections::{BTreeMap, BTreeSet};

/// The settled figures that this build knows, written by `tools/week1/forecast_lanes.py`.
pub const OUTCOMES: &str = include_str!("../../../archive/forecasts/outcomes.json");

/// A published figure on its lane's measurand, with what the project's two forecasts of it scored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Figure {
    /// The figure as it was settled.
    pub value: Rational,
    /// When it came out, as far as the project can tell.
    pub published_at: String,
    /// What that moment is: for some lanes the publisher's stamp, for others the last look before the figure was there.
    pub published_basis: String,
    /// The SHA-256 of the archived publication.
    pub source: String,
    /// The score of the project's forecast.
    pub project: Rational,
    /// The score of the lane's baseline, a simple rule that the project registered beside its forecast.
    pub baseline: Rational,
    /// The name of that rule.
    pub rule: String,
}

/// How one series of a lane ended for one period.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Settled {
    /// The last moment at which a forecast on this lane could count.
    cutoff: i64,
    /// What the lane's forecasts are about.
    terms: Json,
    /// The levels that are scored, with their weights.
    grid: Vec<(Rational, Rational)>,
    /// The figure, or why there is none.
    figure: Result<Figure, String>,
}

/// The settled figures by lane, series and period.
#[derive(Clone, Debug, Default)]
pub struct Figures(BTreeMap<[String; 3], Settled>);

fn list<'a>(row: &'a Json, key: &str) -> Result<&'a [Json], String> {
    match row.get(key) {
        Some(Json::Arr(items)) => Ok(items),
        _ => Err(format!("{key} is not a list")),
    }
}

fn number(row: &Json, key: &str) -> Result<Rational, String> {
    Rational::parse_decimal(text(row, key)?).map_err(|error| error.to_string())
}

/// A score, written as a fraction of whole numbers.
fn score(row: &Json, key: &str) -> Result<Rational, String> {
    let parts = text(row, key)?.split_once('/').and_then(|(n, d)| Some((n.parse().ok()?, d.parse().ok()?)));
    let (n, d) = parts.ok_or_else(|| format!("{key} is not a fraction"))?;
    Rational::new(n, d).map_err(|error| error.to_string())
}

impl Figures {
    /// Reads `outcomes.json`.
    ///
    /// # Errors
    /// What is wrong with the text.
    pub fn read(outcomes: &str) -> Result<Self, String> {
        let all = Json::parse(outcomes).map_err(|error| error.to_string())?;
        let mut found = BTreeMap::new();
        for publication in list(&all, "publications")? {
            let (lane, period) = (text(publication, "lane")?, text(publication, "period")?);
            let levels = list(publication, "levels")?;
            let grid = levels.iter().map(|row| Ok((number(row, "level")?, number(row, "weight")?)));
            let grid = grid.collect::<Result<Vec<_>, String>>()?;
            let terms = terms(publication.get("terms").ok_or("a publication has no terms")?);
            let cutoff = instant(publication, "cutoff")?;
            for row in list(publication, "series")? {
                let figure = match text(row, "status")? {
                    "Resolved" => Ok(Figure {
                        value: number(row, "figure")?,
                        published_at: text(publication, "published_at")?.to_owned(),
                        published_basis: text(publication, "published_at_basis")?.to_owned(),
                        source: text(publication, "source_sha256")?.to_owned(),
                        project: score(row, "project")?,
                        baseline: score(row, "baseline")?,
                        rule: text(publication, "baseline_rule")?.to_owned(),
                    }),
                    why => Err(why.to_owned()),
                };
                let key = [lane, text(row, "series")?, period].map(str::to_owned);
                let settled = Settled { cutoff, terms: terms.clone(), grid: grid.clone(), figure };
                if found.insert(key, settled).is_some() {
                    return Err("a series is settled twice".to_owned());
                }
            }
        }
        Ok(Self(found))
    }

    /// How many series have a figure, and how many ended without one.
    #[must_use]
    pub fn count(&self) -> (usize, usize) {
        let settled = self.0.values().filter(|settled| settled.figure.is_ok()).count();
        (settled, self.0.len() - settled)
    }

    /// The last moment at which this forecast could count: its cutoff, or the lane's if that is known and earlier.
    #[must_use]
    pub fn cutoff(&self, forecast: &Registration) -> i64 {
        let key = [&forecast.lane, &forecast.series, &forecast.target].map(String::clone);
        self.0.get(&key).map_or(forecast.cutoff, |settled| settled.cutoff.min(forecast.cutoff))
    }

    /// When the newest of the figures came out.
    #[must_use]
    pub fn latest(&self) -> Option<&str> {
        self.0.values().filter_map(|settled| settled.figure.as_ref().ok()).map(|figure| &*figure.published_at).max()
    }
}

/// What became of one forecast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate<'a> {
    /// It counts, and the figure is out.
    Scored {
        /// The figure.
        figure: &'a Figure,
        /// The forecast's score; less is better.
        score: Rational,
        /// Whether the figure lies between its lowest and its highest quantile.
        inside: bool,
    },
    /// It counts, but the project has no figure to settle it with; its log says why, mostly `Missed`.
    NoFigure(&'a str),
    /// It counts, and this build knows no figure yet.
    Waiting,
    /// It names another measurand, publication, score, level or weight than the lane.
    OtherTerms,
    /// It counts, and its values have so many digits that the exact score doesn't fit.
    TooLong,
    /// It was late or not signed in time, by its own cutoff or by the lane's.
    DoesNotCount(Standing),
}

/// Holds the forecast with this digest against the figure that its lane settles it by; `None` if the book lacks it.
#[must_use]
pub fn fate<'a>(book: &Book, digest: &str, figures: &'a Figures) -> Option<Fate<'a>> {
    let (forecast, standing) = (book.get(digest)?, book.standing(digest)?);
    if standing != Standing::Counted {
        return Some(Fate::DoesNotCount(standing));
    }
    let key = [&forecast.lane, &forecast.series, &forecast.target].map(String::clone);
    let Some(settled) = figures.0.get(&key) else { return Some(Fate::Waiting) };
    let grid = forecast.quantiles.quantiles();
    let same_grid = grid.iter().map(|one| (one.level, one.weight)).eq(settled.grid.iter().copied());
    if forecast.terms != settled.terms || !same_grid {
        return Some(Fate::OtherTerms);
    }
    // A release date that the forecast named itself may have been later than the true one.
    if let Some(standing) = book.standing_at(digest, settled.cutoff).filter(|standing| *standing != Standing::Counted) {
        return Some(Fate::DoesNotCount(standing));
    }
    Some(match &settled.figure {
        Err(why) => Fate::NoFigure(why),
        Ok(figure) => {
            let inside = grid.first().is_some_and(|least| least.value <= figure.value)
                && grid.last().is_some_and(|most| figure.value <= most.value);
            match forecast.quantiles.score(figure.value) {
                Ok(score) => Fate::Scored { figure, score, inside },
                Err(_) => Fate::TooLong,
            }
        }
    })
}

/// The month in which a period ends, for putting months and quarters in one order.
#[must_use]
pub fn ends(period: &str) -> String {
    match period.split_once("-Q").and_then(|(year, quarter)| Some((year, quarter.parse::<u32>().ok()?))) {
        Some((year, quarter @ 1..=4)) => format!("{year}-{:02}", 3 * quarter),
        _ => period.to_owned(),
    }
}

/// A running sum; `None` from the first one on that has too many digits.
fn plus(sum: Option<Rational>, score: Rational) -> Option<Rational> {
    sum?.checked_add(score).ok()
}

/// The scored forecasts of one method on one lane, added up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tally {
    /// The months or quarters scored.
    pub periods: BTreeSet<String>,
    /// How many forecasts were scored.
    pub scored: usize,
    /// The sum of their scores; `None`, as for the next two, if it has too many digits.
    pub score: Option<Rational>,
    /// The sum of the scores of the project's forecasts of the same figures.
    pub project: Option<Rational>,
    /// The sum of the scores of the lane's baseline for the same figures.
    pub baseline: Option<Rational>,
    /// How many figures lay inside the forecast's range.
    pub inside: usize,
    /// How many forecasts scored better than the project's.
    pub beat_project: usize,
    /// How many scored better than the lane's baseline.
    pub beat_baseline: usize,
}

impl Default for Tally {
    fn default() -> Self {
        Self {
            periods: BTreeSet::new(),
            scored: 0,
            score: Some(Rational::ZERO),
            project: Some(Rational::ZERO),
            baseline: Some(Rational::ZERO),
            inside: 0,
            beat_project: 0,
            beat_baseline: 0,
        }
    }
}

/// The scored forecasts of a cell by lane, forecaster and learning protocol.
#[must_use]
pub fn tallies<'a>(book: &'a Book, figures: &Figures) -> BTreeMap<[&'a str; 3], Tally> {
    let mut methods: BTreeMap<[&str; 3], Tally> = BTreeMap::new();
    for (digest, forecast) in book.forecasts() {
        let Some(Fate::Scored { figure, score, inside }) = fate(book, digest, figures) else { continue };
        let method = methods.entry([&forecast.lane, &forecast.forecaster, &forecast.protocol]).or_default();
        method.periods.insert(forecast.target.clone());
        method.scored += 1;
        method.score = plus(method.score, score);
        method.project = plus(method.project, figure.project);
        method.baseline = plus(method.baseline, figure.baseline);
        method.inside += usize::from(inside);
        method.beat_project += usize::from(score < figure.project);
        method.beat_baseline += usize::from(score < figure.baseline);
    }
    methods
}

#[cfg(test)]
mod tests;
