//! Complete-panel replay checks for BD-009/BD-058: paired scoring, denominators and time units.

use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::{Rational, Result};
use fconc_ledger::forecast_registry::Quantile;
use fconc_ledger::forecast_registry::scorecard::{
    ForecastPair, PanelDesign, Period, PeriodFrequency, RegisteredQuantiles, RegistrationMetadata, Resolution,
    ResolutionSpec, Sha256Ref, Target, VintageKind, evaluate,
};

fn n(value: i128) -> Rational {
    Rational::integer(value)
}

fn r(numerator: i128, denominator: i128) -> Rational {
    Rational::new(numerator, denominator).unwrap()
}

fn digest(value: usize) -> Sha256Ref {
    Sha256Ref::parse(&format!("{value:064x}")).unwrap()
}

fn quantiles(baseline: bool) -> Vec<Quantile> {
    [(r(1, 10), -1), (r(1, 2), 0), (r(9, 10), 1)]
        .into_iter()
        .map(|(level, value)| Quantile { level, value: n(if baseline { 0 } else { value }), weight: n(1) })
        .collect()
}

fn target(series: &str, period: &str) -> Target {
    Target {
        lane: "TOY-PAIR-01".into(),
        series: series.into(),
        period: Period::parse(period).unwrap(),
        measurand: "synthetic monthly index change".into(),
        unit: "index_points".into(),
        support: format!("synthetic support for {series}"),
        source: "synthetic://paired-scorecard".into(),
        vintage: format!("{period}-first"),
    }
}

fn metadata(id: usize, target: &Target, baseline: bool) -> RegistrationMetadata {
    RegistrationMetadata {
        registration_sha256: digest(id),
        author: "synthetic-test".into(),
        protocol: if baseline { "null0-v1" } else { "candidate-v1" }.into(),
        build_sha256: digest(if baseline { 10000 } else { 10001 }),
        target: target.clone(),
        recorded_at: ConcreteTime::from_micros(10),
        information_cutoff: ConcreteTime::from_micros(20),
        input_available_at: ConcreteTime::from_micros(5),
        horizon: Span::from_micros(100),
    }
}

fn pair(id: usize, series: &str, period: &str, outcome: Option<i128>) -> ForecastPair {
    let target = target(series, period);
    let candidate = RegisteredQuantiles::new(metadata(id * 2 + 1, &target, false), quantiles(false)).unwrap();
    let baseline = RegisteredQuantiles::new(metadata(id * 2 + 2, &target, true), quantiles(true)).unwrap();
    let resolution = outcome.map(|value| {
        Resolution::new(ResolutionSpec {
            target,
            snapshot_sha256: digest(20000 + id),
            vintage_kind: VintageKind::FirstPrint,
            published_at: ConcreteTime::from_micros(30),
            captured_at: ConcreteTime::from_micros(40),
            outcome: n(value),
        })
        .unwrap()
    });
    ForecastPair::new(candidate, baseline, resolution).unwrap()
}

fn design() -> PanelDesign {
    PanelDesign {
        lane: "TOY-PAIR-01".into(),
        candidate_protocol: "candidate-v1".into(),
        baseline_protocol: "null0-v1".into(),
        expected_series: vec!["plant-a".into(), "plant-b".into()],
        expected_periods: vec![Period::parse("2026-01").unwrap(), Period::parse("2026-02").unwrap()],
    }
}

fn panel() -> Vec<ForecastPair> {
    vec![
        pair(0, "plant-a", "2026-01", Some(0)),
        pair(1, "plant-b", "2026-01", Some(2)),
        pair(2, "plant-a", "2026-02", Some(1)),
        pair(3, "plant-b", "2026-02", None),
    ]
}

fn refuses<T: core::fmt::Debug>(result: Result<T>, code: RefusalCode) {
    assert_eq!(result.unwrap_err().code, code);
}

fn replace_candidate(pair: &ForecastPair, mutate: impl FnOnce(&mut RegistrationMetadata)) -> Result<ForecastPair> {
    let mut metadata = pair.candidate().metadata().clone();
    mutate(&mut metadata);
    let candidate = RegisteredQuantiles::new(metadata, pair.candidate().forecast().quantiles().to_vec())?;
    ForecastPair::new(candidate, pair.baseline().clone(), pair.resolution().cloned())
}

fn change_target(pair: &ForecastPair, mutate: impl Fn(&mut Target)) -> ForecastPair {
    let mut candidate = pair.candidate().metadata().clone();
    let mut baseline = pair.baseline().metadata().clone();
    mutate(&mut candidate.target);
    mutate(&mut baseline.target);
    let resolution = pair.resolution().map(|resolution| {
        let mut spec = resolution.spec().clone();
        mutate(&mut spec.target);
        Resolution::new(spec).unwrap()
    });
    ForecastPair::new(
        RegisteredQuantiles::new(candidate, pair.candidate().forecast().quantiles().to_vec()).unwrap(),
        RegisteredQuantiles::new(baseline, pair.baseline().forecast().quantiles().to_vec()).unwrap(),
        resolution,
    )
    .unwrap()
}

#[test]
fn paired_scores_preserve_unresolved_denominators_and_complete_periods() {
    let inputs = panel();
    let original = inputs.clone();
    let report = evaluate(design(), inputs).unwrap();
    assert_eq!(report.expected_pairs(), 4);
    assert_eq!(report.resolved_pairs(), 3);
    assert_eq!(report.periods.len(), 2);
    assert_eq!(report.complete_periods(), 1);
    assert_eq!(report.frequency(), PeriodFrequency::Month);
    assert_eq!(report.rows.iter().map(|row| row.pair.clone()).collect::<Vec<_>>(), original);
    let january = &report.periods[0];
    assert_eq!(january.expected_pairs, 2);
    assert_eq!(january.resolved_pairs, 2);
    assert!(january.unresolved_series.is_empty());
    let january_mean = january.complete_period_mean.unwrap();
    assert_eq!(january_mean.candidate_loss, r(6, 5));
    assert_eq!(january_mean.baseline_loss, r(3, 2));
    assert_eq!(january_mean.baseline_minus_candidate, r(3, 10));
    assert_eq!(report.rows[0].scores.unwrap().baseline_minus_candidate, r(-1, 5));
    assert_eq!(report.rows[1].scores.unwrap().baseline_minus_candidate, r(4, 5));

    let february = &report.periods[1];
    assert_eq!(february.expected_pairs, 2);
    assert_eq!(february.resolved_pairs, 1);
    assert_eq!(february.unresolved_series, vec!["plant-b"]);
    assert_eq!(february.resolved_subset_mean.unwrap().candidate_loss, r(7, 10));
    assert_eq!(february.complete_period_mean, None);
    assert_eq!(report.complete_panel_mean, None);
    assert_eq!(report.rows[3].scores, None);
    assert!(report.rows[3].pair.resolution().is_none());
}

#[test]
fn full_panel_average_uses_period_means_and_exact_paired_differences() {
    let mut pairs = panel();
    pairs[3] = pair(3, "plant-b", "2026-02", Some(-2));
    let report = evaluate(design(), pairs).unwrap();
    assert_eq!(report.complete_periods(), 2);
    let february = report.periods[1].complete_period_mean.unwrap();
    assert_eq!(february.candidate_loss, r(29, 20));
    assert_eq!(february.baseline_loss, r(9, 4));
    assert_eq!(february.baseline_minus_candidate, r(4, 5));
    let mean = report.complete_panel_mean.unwrap();
    assert_eq!(mean.candidate_loss, r(53, 40));
    assert_eq!(mean.baseline_loss, r(15, 8));
    assert_eq!(mean.baseline_minus_candidate, r(11, 20));
}

#[test]
fn a_wholly_unresolved_period_survives_without_an_average() {
    let mut pairs = panel();
    pairs[2] = pair(2, "plant-a", "2026-02", None);
    let report = evaluate(design(), pairs).unwrap();
    assert_eq!(report.expected_pairs(), 4);
    assert_eq!(report.resolved_pairs(), 2);
    assert_eq!(report.periods[1].expected_pairs, 2);
    assert_eq!(report.periods[1].resolved_pairs, 0);
    assert_eq!(report.periods[1].resolved_subset_mean, None);
    assert_eq!(report.periods[1].unresolved_series, vec!["plant-a", "plant-b"]);
    assert_eq!(report.complete_panel_mean, None);
}

#[test]
fn input_permutations_have_the_same_canonical_scorecard() {
    let expected = evaluate(design(), panel()).unwrap();
    let mut reversed = panel();
    reversed.reverse();
    let mut reversed_design = design();
    reversed_design.expected_series.reverse();
    reversed_design.expected_periods.reverse();
    assert_eq!(evaluate(reversed_design, reversed).unwrap(), expected);
}

#[test]
fn a_complete_registered_matrix_is_mandatory_even_for_unresolved_outcomes() {
    let mut missing = panel();
    missing.pop();
    refuses(evaluate(design(), missing), RefusalCode::UnregisteredOrLateResolution);
    let mut reduced_design = design();
    reduced_design.expected_series.pop();
    refuses(evaluate(reduced_design, panel()), RefusalCode::ResolutionSourceMismatch);
    let mut reduced_design = design();
    reduced_design.expected_periods.pop();
    refuses(evaluate(reduced_design, panel()), RefusalCode::ResolutionSourceMismatch);
    let mut duplicate = panel();
    duplicate.push(pair(10, "plant-b", "2026-02", None));
    refuses(evaluate(design(), duplicate), RefusalCode::DigestMismatch);
    let mut duplicate = design();
    duplicate.expected_series.push("plant-a".into());
    refuses(evaluate(duplicate, panel()), RefusalCode::SegmentPoolUnregistered);
    let mut duplicate = design();
    duplicate.expected_periods.push(Period::parse("2026-01").unwrap());
    refuses(evaluate(duplicate, panel()), RefusalCode::SegmentPoolUnregistered);
    let mut empty = design();
    empty.expected_periods.clear();
    refuses(evaluate(empty, vec![]), RefusalCode::UnregisteredOrLateResolution);
}

#[test]
fn chronological_availability_registration_and_resolution_boundaries_are_checked() {
    let original = pair(0, "plant-a", "2026-01", Some(0));
    for (recorded, available, horizon) in [(20, 5, 100), (21, 5, 100), (10, 11, 100), (10, 5, -1)] {
        refuses(
            replace_candidate(&original, |metadata| {
                metadata.recorded_at = ConcreteTime::from_micros(recorded);
                metadata.input_available_at = ConcreteTime::from_micros(available);
                metadata.horizon = Span::from_micros(horizon);
            }),
            RefusalCode::UnregisteredOrLateResolution,
        );
    }
    assert!(
        replace_candidate(&original, |metadata| {
            metadata.input_available_at = metadata.recorded_at;
        })
        .is_ok()
    );
    refuses(
        replace_candidate(&original, |metadata| {
            metadata.information_cutoff = ConcreteTime::from_micros(21);
        }),
        RefusalCode::UnregisteredOrLateResolution,
    );
    refuses(
        replace_candidate(&original, |metadata| {
            metadata.horizon = Span::from_micros(101);
        }),
        RefusalCode::UnregisteredOrLateResolution,
    );
    let mut spec = original.resolution().unwrap().spec().clone();
    spec.published_at = ConcreteTime::from_micros(19);
    refuses(
        ForecastPair::new(
            original.candidate().clone(),
            original.baseline().clone(),
            Some(Resolution::new(spec).unwrap()),
        ),
        RefusalCode::UnregisteredOrLateResolution,
    );
    let mut spec = original.resolution().unwrap().spec().clone();
    spec.captured_at = ConcreteTime::from_micros(29);
    refuses(Resolution::new(spec), RefusalCode::UnregisteredOrLateResolution);
    let mut spec = original.resolution().unwrap().spec().clone();
    spec.published_at = ConcreteTime::from_micros(20);
    spec.captured_at = ConcreteTime::from_micros(20);
    assert!(
        ForecastPair::new(
            original.candidate().clone(),
            original.baseline().clone(),
            Some(Resolution::new(spec).unwrap()),
        )
        .is_ok()
    );
}

#[test]
fn every_target_axis_and_later_revisions_refuse_substitution() {
    let original = pair(0, "plant-a", "2026-01", Some(0));
    for axis in 0..8 {
        let mut spec = original.resolution().unwrap().spec().clone();
        match axis {
            0 => spec.target.lane = "different-lane".into(),
            1 => spec.target.series = "plant-z".into(),
            2 => spec.target.period = Period::parse("2026-02").unwrap(),
            3 => spec.target.measurand = "different quantity".into(),
            4 => spec.target.unit = "kg".into(),
            5 => spec.target.support = "different population".into(),
            6 => spec.target.source = "different publisher".into(),
            7 => spec.target.vintage = "later-print".into(),
            _ => unreachable!(),
        }
        refuses(
            ForecastPair::new(
                original.candidate().clone(),
                original.baseline().clone(),
                Some(Resolution::new(spec).unwrap()),
            ),
            RefusalCode::ResolutionSourceMismatch,
        );
    }
    let mut spec = original.resolution().unwrap().spec().clone();
    spec.vintage_kind = VintageKind::Revised;
    refuses(
        ForecastPair::new(
            original.candidate().clone(),
            original.baseline().clone(),
            Some(Resolution::new(spec).unwrap()),
        ),
        RefusalCode::ResolutionSourceMismatch,
    );
    refuses(
        replace_candidate(&original, |metadata| metadata.target.unit = "kg".into()),
        RefusalCode::ResolutionSourceMismatch,
    );
}

#[test]
fn cross_lane_protocol_source_support_frequency_and_score_pooling_are_refused() {
    let mut pairs = panel();
    pairs[0] = change_target(&pairs[0], |target| target.lane = "OTHER-LANE".into());
    refuses(evaluate(design(), pairs), RefusalCode::PooledNonIndependent);
    let mut mixed = design();
    mixed.expected_periods[1] = Period::parse("2026-Q2").unwrap();
    refuses(evaluate(mixed, panel()), RefusalCode::PooledNonIndependent);
    let mut pairs = panel();
    pairs[0] = replace_candidate(&pairs[0], |metadata| metadata.protocol = "candidate-v2".into()).unwrap();
    refuses(evaluate(design(), pairs), RefusalCode::UnregisteredLearningChange);
    let original = pair(0, "plant-a", "2026-01", Some(0));
    refuses(
        replace_candidate(&original, |metadata| metadata.protocol = "null0-v1".into()),
        RefusalCode::UnregisteredLearningChange,
    );
    for axis in 0..4 {
        let mut pairs = panel();
        pairs[2] = change_target(&pairs[2], |target| match axis {
            0 => target.source = "synthetic://other".into(),
            1 => target.support = "different population".into(),
            2 => target.unit = "kg".into(),
            _ => target.measurand = "different measurand".into(),
        });
        refuses(evaluate(design(), pairs), RefusalCode::ResolutionSourceMismatch);
    }
    let mut altered = quantiles(false);
    altered[0].weight = n(2);
    refuses(
        ForecastPair::new(
            RegisteredQuantiles::new(original.candidate().metadata().clone(), altered).unwrap(),
            original.baseline().clone(),
            original.resolution().cloned(),
        ),
        RefusalCode::ImproperScore,
    );
    let mut altered = quantiles(false);
    altered[0].level = r(1, 5);
    refuses(
        ForecastPair::new(
            RegisteredQuantiles::new(original.candidate().metadata().clone(), altered).unwrap(),
            original.baseline().clone(),
            original.resolution().cloned(),
        ),
        RefusalCode::ImproperScore,
    );

    let mut pairs = panel();
    let original = &pairs[2];
    let mut candidate = original.candidate().forecast().quantiles().to_vec();
    let mut baseline = original.baseline().forecast().quantiles().to_vec();
    candidate[0].weight = n(2);
    baseline[0].weight = n(2);
    pairs[2] = ForecastPair::new(
        RegisteredQuantiles::new(original.candidate().metadata().clone(), candidate).unwrap(),
        RegisteredQuantiles::new(original.baseline().metadata().clone(), baseline).unwrap(),
        original.resolution().cloned(),
    )
    .unwrap();
    refuses(evaluate(design(), pairs), RefusalCode::ImproperScore);
}

#[test]
fn original_hashes_and_build_changes_are_preserved_without_protocol_relabelling() {
    let mut pairs = panel();
    pairs[2] = replace_candidate(&pairs[2], |metadata| metadata.build_sha256 = digest(55555)).unwrap();
    let original = pairs[2].candidate().metadata().clone();
    let report = evaluate(design(), pairs).unwrap();
    assert_eq!(report.rows[2].pair.candidate().metadata(), &original);
    assert_eq!(report.design.candidate_protocol, "candidate-v1");
    assert_eq!(report.rows[2].pair.candidate().metadata().build_sha256, digest(55555));
    let mut pairs = panel();
    pairs[2] = replace_candidate(&pairs[2], |metadata| metadata.registration_sha256 = digest(1)).unwrap();
    refuses(evaluate(design(), pairs), RefusalCode::DigestMismatch);
    assert_eq!(Sha256Ref::parse(&digest(123).to_hex()).unwrap(), digest(123));
}

#[test]
fn nineteen_series_over_eight_months_remain_eight_calendar_units() {
    let expected_series: Vec<_> = (0..19).map(|index| format!("district-{index:02}")).collect();
    let periods: Vec<_> = (1..=8).map(|month| format!("2026-{month:02}")).collect();
    let mut pairs = Vec::new();
    for period in &periods {
        for series in &expected_series {
            pairs.push(pair(pairs.len(), series, period, None));
        }
    }
    let panel = PanelDesign {
        expected_series,
        expected_periods: periods.iter().map(|period| Period::parse(period).unwrap()).collect(),
        ..design()
    };
    let report = evaluate(panel, pairs).unwrap();
    assert_eq!(report.expected_pairs(), 152);
    assert_eq!(report.resolved_pairs(), 0);
    assert_eq!(report.periods.len(), 8);
    assert_eq!(report.complete_periods(), 0);
    assert_eq!(report.complete_panel_mean, None);
    assert!(report.periods.iter().all(|period| period.expected_pairs == 19 && period.unresolved_series.len() == 19));
}

#[test]
fn large_exact_losses_can_be_averaged_without_overflowing_their_sum() {
    let mut pairs = vec![pair(0, "plant-a", "2026-01", Some(0)), pair(1, "plant-b", "2026-01", Some(0))];
    for pair in &mut pairs {
        let forecast = vec![Quantile { level: r(1, 2), value: n(0), weight: n(2) }];
        let mut spec = pair.resolution().unwrap().spec().clone();
        spec.outcome = n(i128::MAX);
        *pair = ForecastPair::new(
            RegisteredQuantiles::new(pair.candidate().metadata().clone(), forecast.clone()).unwrap(),
            RegisteredQuantiles::new(pair.baseline().metadata().clone(), forecast).unwrap(),
            Some(Resolution::new(spec).unwrap()),
        )
        .unwrap();
    }
    let mut panel = design();
    panel.expected_periods.pop();
    let report = evaluate(panel.clone(), pairs.clone()).unwrap();
    let mean = report.complete_panel_mean.unwrap();
    assert_eq!(mean.candidate_loss, n(i128::MAX));
    assert_eq!(mean.baseline_loss, n(i128::MAX));
    assert_eq!(mean.baseline_minus_candidate, n(0));
    let original = &pairs[0];
    let forecast = vec![Quantile { level: r(1, 2), value: n(0), weight: n(4) }];
    pairs[0] = ForecastPair::new(
        RegisteredQuantiles::new(original.candidate().metadata().clone(), forecast.clone()).unwrap(),
        RegisteredQuantiles::new(original.baseline().metadata().clone(), forecast).unwrap(),
        original.resolution().cloned(),
    )
    .unwrap();
    refuses(evaluate(panel, pairs.clone()), RefusalCode::ImproperScore);
    // Both rows must share the overflowing score specification before arithmetic is attempted.
    let original = &pairs[1];
    let forecast = vec![Quantile { level: r(1, 2), value: n(0), weight: n(4) }];
    pairs[1] = ForecastPair::new(
        RegisteredQuantiles::new(original.candidate().metadata().clone(), forecast.clone()).unwrap(),
        RegisteredQuantiles::new(original.baseline().metadata().clone(), forecast).unwrap(),
        original.resolution().cloned(),
    )
    .unwrap();
    let mut panel = design();
    panel.expected_periods.pop();
    refuses(evaluate(panel, pairs), RefusalCode::QuantityOverflow);
}

#[test]
fn malformed_metadata_and_period_spellings_fail_without_normalization() {
    for value in ["2026-00", "2026-13", "2026-Q0", "2026-Q5", "0000-01", "26-01", "2026-1", "2026-q1", "2026-01 "] {
        refuses(Period::parse(value), RefusalCode::ResolutionSourceMismatch);
    }
    for value in ["2026-01", "9999-12", "0001-Q1", "2026-Q4"] {
        assert_eq!(Period::parse(value).unwrap().to_string(), value);
    }
    for value in ["", "0", &"A".repeat(64), &"g".repeat(64)] {
        refuses(Sha256Ref::parse(value), RefusalCode::DigestMismatch);
    }
    let original = pair(0, "plant-a", "2026-01", Some(0));
    for value in ["", " leading", "trailing ", "line\nbreak"] {
        refuses(
            replace_candidate(&original, |metadata| metadata.author = value.into()),
            RefusalCode::ResolutionSourceMismatch,
        );
    }
    let mut metadata = original.candidate().metadata().clone();
    let snapshot = metadata.clone();
    let registered = RegisteredQuantiles::new(metadata.clone(), quantiles(false)).unwrap();
    metadata.target.source = "mutated caller allocation".into();
    assert_eq!(registered.metadata(), &snapshot);
}

#[test]
fn tiny_equal_losses_cancel_the_average_divisor_before_expanding_denominators() {
    let mut pairs = vec![pair(0, "plant-a", "2026-01", Some(0)), pair(1, "plant-b", "2026-01", Some(0))];
    for pair in &mut pairs {
        let forecast = vec![Quantile { level: r(1, 2), value: n(0), weight: n(2) }];
        let mut spec = pair.resolution().unwrap().spec().clone();
        spec.outcome = r(1, i128::MAX);
        *pair = ForecastPair::new(
            RegisteredQuantiles::new(pair.candidate().metadata().clone(), forecast.clone()).unwrap(),
            RegisteredQuantiles::new(pair.baseline().metadata().clone(), forecast).unwrap(),
            Some(Resolution::new(spec).unwrap()),
        ).unwrap();
    }
    let mut panel = design();
    panel.expected_periods.pop();
    let report = evaluate(panel, pairs).unwrap();
    let mean = report.complete_panel_mean.unwrap();
    assert_eq!(mean.candidate_loss, r(1, i128::MAX));
    assert_eq!(mean.baseline_loss, r(1, i128::MAX));
    assert_eq!(mean.baseline_minus_candidate, n(0));
}
