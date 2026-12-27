//! The project's ready-mix forecasts of October 2026 against the figures that Statistics Canada printed in December.

use super::*;
use crate::preledger::read;
use crate::witness::Verifier;

const TAPE: &str = include_str!("../../../../archive/forecasts/rl-con-07-rmx.jsonl");
const WITNESSES: &str = include_str!("../../../../archive/forecasts/rl-con-07-rmx.witness.jsonl");

fn book(witnesses: &str) -> Book {
    read(TAPE, witnesses, &mut Verifier::digicert()).unwrap()
}

/// The settled figures with one text changed, and only October's, since later months will be settled too.
fn figures(changes: &[(&str, &str)]) -> Figures {
    let mut text = OUTCOMES.to_owned();
    for (old, new) in changes {
        assert!(text.contains(old), "{old}");
        text = text.replace(old, new);
    }
    let mut figures = Figures::read(&text).unwrap();
    figures.0.retain(|key, _| key[0] == "RL-CON-07" && key[2] == "2026-10");
    assert_eq!(figures.0.len(), 3);
    figures
}

/// What became of October's six forecasts.
fn october<'a>(book: &'a Book, figures: &'a Figures) -> Vec<(&'a Registration, Fate<'a>)> {
    let rows = book.forecasts().filter(|(_, forecast)| forecast.target == "2026-10");
    let rows: Vec<_> = rows.map(|(digest, row)| (row, fate(book, digest, figures).unwrap())).collect();
    assert_eq!(rows.len(), 6);
    rows
}

/// The scores in `outcomes.json` were worked out by `tools/week1/settle.py`.
#[test]
fn the_projects_own_forecasts_get_the_scores_that_settled_them() {
    let (book, figures) = (book(WITNESSES), figures(&[]));
    for (forecast, fate) in october(&book, &figures) {
        let Fate::Scored { figure, score, inside } = fate else { panic!("{forecast:?} is not scored") };
        let still = forecast.protocol.contains("persistence");
        assert_eq!(score, if still { figure.baseline } else { figure.project }, "{}", forecast.series);
        assert_eq!(figure.rule, "statcan-null0-persistence-yoy-log-v1");
        // Ontario's sales rose by 26%; the other two provinces were inside the forecast's range.
        assert_eq!(inside, !still && !forecast.series.ends_with("Ontario"), "{}", forecast.series);
    }
    let methods = tallies(&book, &figures);
    let of = |still: bool| methods.iter().find(|(key, _)| key[2].contains("persistence") == still).unwrap().1;
    let (forecast, still) = (of(false), of(true));
    assert_eq!((methods.len(), forecast.scored, still.scored), (2, 3, 3));
    assert_eq!((forecast.score, still.score), (forecast.project, still.baseline));
    // The forecast was better in two provinces of three, and the lane's baseline on average.
    assert_eq!((forecast.beat_baseline, forecast.inside, forecast.beat_project), (2, 2, 0));
    assert_eq!((still.beat_project, still.inside, still.beat_baseline), (1, 0, 0));
    assert!(forecast.score > forecast.baseline);
    // November's forecasts wait.
    let waiting = book.forecasts().filter(|(digest, _)| fate(&book, digest, &figures) == Some(Fate::Waiting));
    assert!(waiting.count() >= 6);
    assert_eq!(fate(&book, "none", &figures), None);
}

/// INV-FCST-1: no figure reaches a forecast that was late or not signed in time.
#[test]
fn only_a_forecast_that_counts_is_scored() {
    let known = figures(&[]);
    let unsigned = book("");
    for (_, fate) in october(&unsigned, &known) {
        assert_eq!(fate, Fate::DoesNotCount(Standing::Unwitnessed));
    }
    assert!(tallies(&unsigned, &known).is_empty());

    // The six were written at 20:47:06.262 on 1 December and signed within the next two seconds. By their own release
    // date they count; had the lane's true cutoff been earlier, that would not help them.
    let signed = book(WITNESSES);
    for (cutoff, standing) in
        [("2026-12-01T20:47:06.262447Z", Standing::Late), ("2026-12-01T20:47:06.262448Z", Standing::Unwitnessed)]
    {
        let earlier = figures(&[("2026-12-12T13:30:00.000000Z", cutoff)]);
        for (forecast, fate) in october(&signed, &earlier) {
            assert_eq!(fate, Fate::DoesNotCount(standing));
            assert!(earlier.cutoff(forecast) < forecast.cutoff && known.cutoff(forecast) == forecast.cutoff);
        }
        assert!(tallies(&signed, &earlier).is_empty());
    }
    let just = figures(&[("2026-12-12T13:30:00.000000Z", "2026-12-01T20:47:08.000000Z")]);
    assert!(october(&signed, &just).iter().all(|(_, fate)| matches!(fate, Fate::Scored { .. })));
}

/// INV-FCST-2 and INV-FCST-6: the lane's own publication, measurand and score, or none.
#[test]
fn a_forecast_with_other_terms_is_not_scored() {
    let signed = book(WITNESSES);
    for change in [
        ("StatCan-16100048-first-print", "StatCan-16100048-revised"),
        ("ln(X[t]/X[t-12])", "ln(X[t]/X[t-1])"),
        ("\"unit\": \"1\"", "\"unit\": \"%\""),
        ("\"weight\": \"1\"", "\"weight\": \"2\""),
        ("\"level\": \"0.9\"", "\"level\": \"0.95\""),
    ] {
        let others = figures(&[change]);
        for (_, fate) in october(&signed, &others) {
            assert_eq!(fate, Fate::OtherTerms, "{change:?}");
        }
        assert!(tallies(&signed, &others).is_empty());
    }
    // The same weight in other digits is the same weight.
    let same = figures(&[("\"weight\": \"1\"", "\"weight\": \"1.0\"")]);
    assert!(october(&signed, &same).iter().all(|(_, fate)| matches!(fate, Fate::Scored { .. })));
}

#[test]
fn a_period_that_ended_without_a_figure_says_why() {
    let (signed, missed) = (book(WITNESSES), figures(&[("Resolved", "Missed")]));
    assert_eq!((missed.count(), missed.latest()), ((0, 3), None));
    for (_, fate) in october(&signed, &missed) {
        assert_eq!(fate, Fate::NoFigure("Missed"));
    }
    assert_eq!(figures(&[]).count(), (3, 0));
    assert_eq!(figures(&[]).latest(), Some("2026-12-14T13:30:00.000000Z"));
    // Every figure of this build can be read, and a damaged list cannot.
    assert!(Figures::read(OUTCOMES).unwrap().count().0 >= 3);
    for (old, new) in [("Quebec", "Ontario"), ("735674322941/", ""), ("\"0.231512656319\"", "null"), ("cutoff", "cut")]
    {
        assert!(OUTCOMES.contains(old), "{old}");
        assert!(Figures::read(&OUTCOMES.replace(old, new)).is_err(), "{old}");
    }
}

#[test]
fn months_and_quarters_have_one_order() {
    assert_eq!(["2027-Q1", "2026-Q4", "2027-02"].map(ends), ["2027-03", "2026-12", "2027-02"]);
    // Whatever else a line may call its period stays as it is.
    assert_eq!(["2027-Q5", "2027-Q", ""].map(ends), ["2027-Q5", "2027-Q", ""]);
}

/// A figure with so many digits that no sum fits: the forecasts are told apart from the others, and nothing panics.
#[test]
fn a_score_with_too_many_digits_is_no_error() {
    let signed = book(WITNESSES);
    let tiny = "0.00000000000000000000000000000000000001";
    let long = figures(&[("\"-0.061369335465\"", &format!("\"{tiny}\"")[..])]);
    let fates = october(&signed, &long);
    let too_long = fates.iter().filter(|(_, fate)| *fate == Fate::TooLong);
    assert!(too_long.clone().count() == 2 && too_long.clone().all(|(row, _)| row.series.ends_with("Columbia")));
    assert!(tallies(&signed, &long).values().all(|tally| tally.scored == 2 && tally.score.is_some()));
    // One score fits by itself, and the sum with the others doesn't.
    let huge = format!("{}/1", i128::MAX);
    let long = figures(&[("735674322941/10000000000000", &huge[..])]);
    for tally in tallies(&signed, &long).values() {
        assert_eq!((tally.scored, tally.project, tally.score.is_some()), (3, None, true));
    }
}
