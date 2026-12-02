//! Known answers, refusal boundaries and proper-score properties for the bounded BD-058 slice.
use fconc_core::refusal::RefusalCode;
use fconc_core::units::{Rational, Result, UnitError};
use fconc_ledger::forecast_registry::{
    BinaryForecast, CategoricalForecast, CentralInterval, Quantile, QuantileForecast, WisForecast,
};

fn r(numerator: i128, denominator: i128) -> Rational {
    Rational::new(numerator, denominator).unwrap()
}

fn n(value: i128) -> Rational {
    Rational::integer(value)
}

fn q(level: Rational, value: i128, weight: Rational) -> Quantile {
    Quantile { level, value: n(value), weight }
}

fn improper<T: core::fmt::Debug>(result: core::result::Result<T, UnitError>) {
    let error = result.unwrap_err();
    assert_eq!(error.code, RefusalCode::ImproperScore);
    assert_eq!(error.code.exit(), 3);
}

fn standard_quantiles() -> QuantileForecast {
    QuantileForecast::new(vec![q(r(1, 10), -2, n(1)), q(r(1, 2), 0, n(1)), q(r(9, 10), 2, n(1))]).unwrap()
}

fn standard_wis() -> WisForecast {
    WisForecast::new(
        n(0),
        vec![
            CentralInterval::new(r(1, 5), n(-2), n(2)).unwrap(),
            CentralInterval::new(r(1, 2), n(-1), n(1)).unwrap(),
        ],
    ).unwrap()
}

#[test]
fn quantile_scores_are_exact_weighted_sums_without_normalization() {
    let forecast = standard_quantiles();
    assert_eq!(forecast.score(n(1)).unwrap(), r(9, 10));
    assert_eq!(forecast.score(n(-3)).unwrap(), r(29, 10));
    assert_eq!(forecast.score(n(0)).unwrap(), r(2, 5));
    assert_eq!(forecast.quantiles()[1].level, r(1, 2));

    let weighted = QuantileForecast::new(vec![
        q(r(1, 10), -2, r(1, 2)), q(r(1, 2), 0, n(2)), q(r(9, 10), 2, n(0)),
    ]).unwrap();
    assert_eq!(weighted.score(n(1)).unwrap(), r(23, 20));
}

#[test]
fn quantile_validation_refuses_incoherent_or_degenerate_specs() {
    improper(QuantileForecast::new(vec![]));
    for level in [n(-1), n(0), n(1), n(2)] {
        improper(QuantileForecast::new(vec![q(level, 0, n(1))]));
    }
    improper(QuantileForecast::new(vec![q(r(1, 2), 0, n(-1))]));
    improper(QuantileForecast::new(vec![q(r(1, 2), 0, n(0))]));
    improper(QuantileForecast::new(vec![q(r(1, 2), 0, n(1)), q(r(1, 2), 1, n(1))]));
    improper(QuantileForecast::new(vec![q(r(3, 4), 0, n(1)), q(r(1, 4), 1, n(1))]));
    improper(QuantileForecast::new(vec![q(r(1, 4), 1, n(1)), q(r(3, 4), 0, n(1))]));
    let point = QuantileForecast::new(vec![q(r(1, 4), 7, n(1)), q(r(3, 4), 7, n(1))]).unwrap();
    assert_eq!(point.score(n(7)).unwrap(), n(0));
}

#[test]
fn quantile_coefficients_cancel_before_unrepresentable_spans() {
    let forecast = QuantileForecast::new(vec![q(r(1, 2), i128::MIN, n(1))]).unwrap();
    assert_eq!(forecast.score(n(0)).unwrap(), n(1_i128 << 126));
    let zero_weight = QuantileForecast::new(vec![
        q(r(1, 4), i128::MIN, n(0)), q(r(1, 2), 0, n(1)),
    ]).unwrap();
    assert_eq!(zero_weight.score(n(0)).unwrap(), n(0));

    let overflowing = QuantileForecast::new(vec![q(r(1, 2), i128::MIN, n(4))]).unwrap();
    let error = overflowing.score(n(0)).unwrap_err();
    assert_eq!(error.code, RefusalCode::QuantityOverflow);
    assert_eq!(error.code.exit(), 3);
}

#[test]
fn winkler_known_answers_include_both_endpoints_and_tails() {
    let interval = CentralInterval::new(r(1, 5), n(-2), n(2)).unwrap();
    assert_eq!(interval.alpha(), r(1, 5));
    assert_eq!(interval.lower(), n(-2));
    assert_eq!(interval.upper(), n(2));
    for outcome in [-2, 0, 2] {
        assert_eq!(interval.winkler(n(outcome)).unwrap(), n(4));
    }
    assert_eq!(interval.winkler(n(-3)).unwrap(), n(14));
    assert_eq!(interval.winkler(n(3)).unwrap(), n(14));
    let point = CentralInterval::new(r(1, i128::MAX), n(0), n(0)).unwrap();
    assert_eq!(point.winkler(r(1, i128::MAX)).unwrap(), n(2));
}

#[test]
fn interval_specifications_require_explicit_valid_alpha_and_ordered_bounds() {
    for alpha in [n(-1), n(0), n(1), n(2)] {
        improper(CentralInterval::new(alpha, n(0), n(1)));
    }
    improper(CentralInterval::new(r(1, 5), n(2), n(1)));
    assert!(CentralInterval::new(r(1, 5), n(2), n(2)).is_ok());
}

#[test]
fn wis_known_answers_use_the_conventional_normalization() {
    let one = WisForecast::new(n(0), vec![CentralInterval::new(r(1, 5), n(-2), n(2)).unwrap()]).unwrap();
    assert_eq!(one.score(n(1)).unwrap(), r(3, 5));
    assert_eq!(one.score(n(3)).unwrap(), r(29, 15));

    let two = standard_wis();
    assert_eq!(two.median(), n(0));
    assert_eq!(two.intervals().len(), 2);
    assert_eq!(two.score(n(1)).unwrap(), r(14, 25));
    assert_eq!(two.score(n(3)).unwrap(), r(54, 25));
    assert_eq!(two.score(n(-3)).unwrap(), r(54, 25));
}

#[test]
fn wis_matches_the_independent_weighted_quantile_identity() {
    let wis = standard_wis();
    let quantiles = QuantileForecast::new(vec![
        q(r(1, 10), -2, r(2, 5)),
        q(r(1, 4), -1, r(2, 5)),
        q(r(1, 2), 0, r(2, 5)),
        q(r(3, 4), 1, r(2, 5)),
        q(r(9, 10), 2, r(2, 5)),
    ]).unwrap();
    for numerator in -40..=40 {
        let outcome = r(numerator, 8);
        assert_eq!(wis.score(outcome).unwrap(), quantiles.score(outcome).unwrap());
    }
}

#[test]
fn wis_point_forecasts_reduce_to_absolute_error_even_at_tiny_alpha() {
    let wis = WisForecast::new(
        n(0),
        vec![
            CentralInterval::new(r(1, i128::MAX), n(0), n(0)).unwrap(),
            CentralInterval::new(r(1, 2), n(0), n(0)).unwrap(),
        ],
    ).unwrap();
    for value in -10..=10 {
        assert_eq!(wis.score(n(value)).unwrap(), n(value.abs()));
    }
}

#[test]
fn wis_rejects_unnested_intervals_median_exclusion_and_repeated_levels() {
    let broad = CentralInterval::new(r(1, 5), n(-2), n(2)).unwrap();
    let narrow = CentralInterval::new(r(1, 2), n(-1), n(1)).unwrap();
    improper(WisForecast::new(n(0), vec![]));
    improper(WisForecast::new(n(3), vec![broad]));
    improper(WisForecast::new(n(0), vec![narrow, broad]));
    improper(WisForecast::new(n(0), vec![broad, broad]));
    improper(WisForecast::new(n(0), vec![broad, CentralInterval::new(r(1, 2), n(-3), n(1)).unwrap()]));
    improper(WisForecast::new(n(0), vec![broad, CentralInterval::new(r(1, 2), n(-1), n(3)).unwrap()]));
}

#[test]
fn binary_brier_known_answers_and_boundary_probabilities() {
    let forecast = BinaryForecast::new(r(4, 5)).unwrap();
    assert_eq!(forecast.probability(), r(4, 5));
    assert_eq!(forecast.brier(true).unwrap(), r(1, 25));
    assert_eq!(forecast.brier(false).unwrap(), r(16, 25));
    for outcome in [false, true] {
        assert_eq!(BinaryForecast::new(n(i128::from(outcome))).unwrap().brier(outcome).unwrap(), n(0));
        assert_eq!(BinaryForecast::new(n(i128::from(!outcome))).unwrap().brier(outcome).unwrap(), n(1));
    }
    improper(BinaryForecast::new(r(-1, 100)));
    improper(BinaryForecast::new(r(101, 100)));
}

#[test]
fn categorical_brier_is_a_sum_over_the_complete_distribution() {
    let forecast = CategoricalForecast::new(vec![r(1, 2), r(1, 3), r(1, 6)]).unwrap();
    assert_eq!(forecast.probabilities(), &[r(1, 2), r(1, 3), r(1, 6)]);
    assert_eq!(forecast.brier(0).unwrap(), r(7, 18));
    assert_eq!(forecast.brier(1).unwrap(), r(13, 18));
    assert_eq!(forecast.brier(2).unwrap(), r(19, 18));
    let certain = CategoricalForecast::new(vec![n(0), n(1), n(0)]).unwrap();
    assert_eq!(certain.brier(1).unwrap(), n(0));
    assert_eq!(certain.brier(2).unwrap(), n(2));

    let binary = BinaryForecast::new(r(4, 5)).unwrap();
    let categorical = CategoricalForecast::new(vec![r(1, 5), r(4, 5)]).unwrap();
    for outcome in [false, true] {
        assert_eq!(
            categorical.brier(usize::from(outcome)).unwrap(),
            binary.brier(outcome).unwrap().checked_mul(n(2)).unwrap(),
        );
    }
}

#[test]
fn categorical_specs_never_clip_or_normalize_probabilities() {
    for values in [
        vec![],
        vec![n(1)],
        vec![n(0), n(0)],
        vec![r(1, 3), r(1, 3)],
        vec![r(3, 4), r(3, 4)],
        vec![n(-1), n(2)],
        vec![r(999, 1000), r(2, 1000)],
    ] {
        improper(CategoricalForecast::new(values));
    }
    improper(CategoricalForecast::new(vec![r(1, 2), r(1, 2)]).unwrap().brier(2));
}

fn expected_brier(forecast: &CategoricalForecast, truth: &[Rational]) -> Result<Rational> {
    truth.iter().enumerate().try_fold(n(0), |sum, (category, probability)| {
        sum.checked_add(forecast.brier(category)?.checked_mul(*probability)?)
    })
}

#[test]
fn brier_truth_uniquely_minimizes_the_1326_point_simplex_grid() {
    // FX-SCORE-PROPER-01's step-0.02 grid, including its truth (0.98, 0, 0.02).
    // This covers the Brier leg; log-score/CRPS admission remains separate.
    let grid: Vec<_> = (0..=50).flat_map(|a| (0..=50 - a).map(move |b| [a, b, 50 - a - b])).collect();
    assert_eq!(grid.len(), 1326);
    for true_counts in [[49, 0, 1], [0, 0, 50], [17, 21, 12], [25, 25, 0], [10, 30, 10]] {
        let truth: Vec<_> = true_counts.iter().map(|&count| r(count, 50)).collect();
        let true_forecast = CategoricalForecast::new(truth.clone()).unwrap();
        let optimum = expected_brier(&true_forecast, &truth).unwrap();
        let mut minimizers = 0;
        for counts in &grid {
            let forecast = CategoricalForecast::new(counts.iter().map(|&count| r(count, 50)).collect()).unwrap();
            let loss = expected_brier(&forecast, &truth).unwrap();
            assert!(loss >= optimum, "forecast {counts:?} beats truth {true_counts:?}");
            if loss == optimum {
                assert_eq!(*counts, true_counts);
                minimizers += 1;
            }
        }
        assert_eq!(minimizers, 1);
    }
}

fn expected_quantile_score(forecast: &QuantileForecast) -> Rational {
    [(-1, r(1, 5)), (0, r(3, 5)), (1, r(1, 5))].into_iter().try_fold(
        n(0),
        |sum, (outcome, probability)| sum.checked_add(forecast.score(n(outcome))?.checked_mul(probability)?),
    ).unwrap()
}

#[test]
fn quantile_truth_minimizes_expected_loss_without_grid_rescaling() {
    let truthful = QuantileForecast::new(vec![q(r(1, 10), -1, n(1)), q(r(1, 2), 0, n(2)), q(r(9, 10), 1, n(1))]).unwrap();
    let optimum = expected_quantile_score(&truthful);
    let mut minimizers = 0;
    for low in -2..=2 {
        for median in low..=2 {
            for high in median..=2 {
                let candidate = QuantileForecast::new(vec![
                    q(r(1, 10), low, n(1)), q(r(1, 2), median, n(2)), q(r(9, 10), high, n(1)),
                ]).unwrap();
                let loss = expected_quantile_score(&candidate);
                assert!(loss >= optimum);
                if loss == optimum {
                    assert_eq!((low, median, high), (-1, 0, 1));
                    minimizers += 1;
                }
            }
        }
    }
    assert_eq!(minimizers, 1);
}

#[test]
fn scores_preserve_translation_and_positive_scale() {
    let original = standard_quantiles();
    let original_wis = standard_wis();
    let scale = r(3, 2);
    let offset = r(7, 3);
    let transform = |x: Rational| x.checked_mul(scale).unwrap().checked_add(offset).unwrap();
    let shifted = QuantileForecast::new(original.quantiles().iter().map(|entry| {
        Quantile { value: transform(entry.value), ..*entry }
    }).collect()).unwrap();
    let shifted_wis = WisForecast::new(
        transform(original_wis.median()),
        original_wis.intervals().iter().map(|interval| {
            CentralInterval::new(interval.alpha(), transform(interval.lower()), transform(interval.upper())).unwrap()
        }).collect(),
    ).unwrap();
    for outcome in -10..=10 {
        let outcome = r(outcome, 3);
        assert_eq!(shifted.score(transform(outcome)).unwrap(), original.score(outcome).unwrap().checked_mul(scale).unwrap());
        assert_eq!(shifted_wis.score(transform(outcome)).unwrap(), original_wis.score(outcome).unwrap().checked_mul(scale).unwrap());
    }
}
