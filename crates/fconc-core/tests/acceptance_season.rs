//! Report-time quality seasons, checked against exact criteria and independently assembled series.

use fconc_core::acceptance::season::*;
use fconc_core::acceptance::*;
use fconc_core::ids::*;
use fconc_core::time::{ConcreteTime, Span};
use std::collections::BTreeSet;

const DAY: i64 = 86_400_000_000;

fn day(value: i64) -> ConcreteTime {
    ConcreteTime::from_micros(value * DAY)
}

fn psi(value: i128) -> Psi {
    Psi::from_integer(value).unwrap()
}

fn fixture(strengths: &[i128], report_days: &[i64]) -> SeasonRequest {
    fixture_with_age(strengths, report_days, 7, 3)
}

fn fixture_with_age(strengths: &[i128], report_days: &[i64], age: i64, lag: i64) -> SeasonRequest {
    assert_eq!(strengths.len(), report_days.len());
    let mut ids = IdMint::new(775).unwrap();
    let protocol = AcceptanceProtocol::pin(
        ProtocolSpec {
            id: ids.mint::<Protocol>().unwrap(),
            version: 1,
            criterion: ids.mint::<RuleEdition>().unwrap(),
            graph: ids.mint::<GraphEdition>().unwrap(),
            approval: ids.mint::<ExternalDetermination>().unwrap(),
            series: SeriesKey {
                project: ids.mint::<Project>().unwrap(),
                family: ids.mint::<Mix>().unwrap(),
                specified_strength: psi(4000),
            },
            test_age: Span::from_days(age).unwrap(),
            age_tolerance: Span::ZERO,
            reporting_lag: Span::from_days(lag).unwrap(),
            population: SpecimenPopulation {
                size: SpecimenSize::Cyl6x12,
                cure: Cure::StandardCured,
                lab: ids.mint::<Lab>().unwrap(),
                method: ids.mint::<RuleEdition>().unwrap(),
            },
            invalidation_reasons: vec![InvalidationReason::DamagedSpecimen],
            pinned_at: day(-1),
        },
        CalculationMode::Sim,
    )
    .unwrap();
    let mut roster = Vec::new();
    let mut reports = Vec::new();
    for (index, (&strength, &reported)) in strengths.iter().zip(report_days).enumerate() {
        let sampled_at = day(i64::try_from(index + 1).unwrap());
        let assignments = (0..2)
            .map(|_| SpecimenAssignment {
                specimen: ids.mint::<Specimen>().unwrap(),
                age: protocol.spec().test_age,
                role: SpecimenRole::Acceptance,
                population: protocol.spec().population,
            })
            .collect();
        let plan = TestPlan::register(
            &protocol,
            TestPlanSpec {
                test: ids.mint::<Test>().unwrap(),
                sample: ids.mint::<Sample>().unwrap(),
                first_contact_at: sampled_at,
                sampled_at,
                registered_at: sampled_at,
                assignments,
            },
        )
        .unwrap();
        let results = plan
            .spec()
            .assignments
            .iter()
            .map(|assignment| SpecimenResult {
                specimen: assignment.specimen,
                broken_at: sampled_at.checked_add(protocol.spec().test_age).unwrap(),
                reported_at: day(reported),
                disposition: SpecimenDisposition::Measured(psi(strength)),
            })
            .collect();
        reports.push(plan.assemble(results).unwrap());
        roster.push(plan);
    }
    SeasonRequest {
        protocol,
        season_start: day(0),
        season_end: day(i64::try_from(strengths.len() + 1).unwrap()),
        as_of: day(*report_days.iter().max().unwrap()),
        roster,
        reports,
    }
}

fn run(request: &SeasonRequest) -> SeasonReport {
    replay(request, CalculationMode::Sim).unwrap()
}

fn refused(request: &SeasonRequest, code: u16) {
    assert_eq!(replay(request, CalculationMode::Sim).unwrap_err().refusal_code().number(), code);
}

fn trend_cases(report: &SeasonReport) -> Vec<&QualityCase> {
    report.cases.iter().filter(|case| case.kind == CaseKind::StrengthTrendNonconformance).collect()
}

#[test]
fn delayed_middle_report_merges_existing_episodes_without_restarting_the_case() {
    let mut request = fixture(&[3950; 7], &[8, 9, 10, 17, 12, 13, 14]);
    request.as_of = day(14);
    let before = run(&request);
    assert_eq!(before.status, SeasonStatus::ReportRunOut);
    assert_eq!(before.report_horizon, day(17));
    assert_eq!(before.tests.len(), 7);
    assert_eq!(before.tests[3].report_status, ReportStatus::Pending);
    assert!(before.tests[3].report.is_none());
    assert!(before.tests[3].criterion.is_none());
    let earlier = trend_cases(&before);
    assert_eq!(earlier.len(), 2);
    assert_eq!(earlier[0].opened_at, day(10));
    assert_eq!(earlier[1].opened_at, day(14));
    assert_eq!(earlier[0].windows.len(), 1);
    assert_eq!(earlier[1].windows.len(), 1);
    assert_eq!(before.events.len(), 2);
    for position in 3..=5 {
        let RollingWindowStatus::Pending { missing, .. } = &before.tests[position].rolling else {
            panic!("an unavailable middle report cannot make its neighbours consecutive");
        };
        assert_eq!(missing, &[request.roster[3].spec().test]);
    }

    request.as_of = day(17);
    let after = run(&request);
    assert_eq!(after.status, SeasonStatus::ReportsComplete);
    assert_eq!(after.events[..before.events.len()], before.events);
    let cases = trend_cases(&after);
    assert_eq!(cases.len(), 1);
    assert_eq!(cases[0].id, earlier[0].id);
    assert_eq!(cases[0].opened_at, day(10));
    assert_eq!(cases[0].updated_at, day(17));
    assert_eq!(cases[0].tests.len(), 7);
    assert_eq!(cases[0].windows.len(), 5);
    assert_eq!(cases[0].obligations.len(), 1);
    assert_eq!(cases[0].obligations[0].branch(), Branch::ProcessCorrection);
    assert_eq!(cases[0].obligations[0].state(), ObligationState::Pending);
    assert_eq!(after.aliases, vec![CaseAlias { retired: earlier[1].id, survivor: earlier[0].id, at: day(17) }]);
    assert_eq!(after.resolve_case(earlier[1].id), Some(cases[0]));
    assert_eq!(after.events.len(), 5);
    assert!(
        matches!(after.tests[3].report_status, ReportStatus::Reported { available_at, beyond_lag: true } if available_at == day(17))
    );
}

#[test]
fn unreported_middle_is_never_spliced_out_of_the_registered_series() {
    let mut request = fixture(&[3950; 4], &[8, 20, 10, 11]);
    request.as_of = day(11);
    let report = run(&request);
    assert_eq!(report.tests.iter().filter(|test| test.report.is_some()).count(), 3);
    assert!(report.cases.is_empty());
    assert!(report.events.is_empty());
    // A compacted known-report series would falsely treat 1,3,4 as consecutive and create a low trend.
    let compacted: Vec<_> = report.tests.iter().filter_map(|test| test.report.clone()).collect();
    assert_eq!(evaluate_criterion(&request.protocol, &compacted).unwrap()[2].avg_ok, Some(false));
    for test in &report.tests[2..] {
        assert!(matches!(test.rolling, RollingWindowStatus::Pending { .. }));
        assert_eq!(test.criterion.as_ref().unwrap().running_avg3, None);
    }
}

#[test]
fn a_last_day_ninety_day_test_runs_past_the_season_and_retains_late_reporting() {
    let mut request = fixture_with_age(&[3499], &[95], 90, 3);
    request.season_end = day(2);
    request.as_of = day(2);
    let season_end = run(&request);
    assert_eq!(season_end.report_horizon, day(94));
    assert_eq!(season_end.status, SeasonStatus::ReportRunOut);
    assert!(season_end.cases.is_empty());
    assert!(season_end.tests[0].report.is_none());
    request.as_of = day(95);
    let settled_reports = run(&request);
    assert_eq!(settled_reports.status, SeasonStatus::ReportsComplete);
    assert_eq!(settled_reports.report_horizon, day(94));
    assert_eq!(settled_reports.cases.len(), 1);
    assert_eq!(settled_reports.cases[0].opened_at, day(95));
    assert!(matches!(settled_reports.tests[0].report_status, ReportStatus::Reported { beyond_lag: true, .. }));
    assert!(settled_reports.cases[0].obligations.iter().all(|node| node.state() == ObligationState::Pending));
}

#[test]
fn an_overdue_absent_report_remains_unknown_indefinitely() {
    let mut request = fixture(&[3499], &[8]);
    request.reports.clear();
    request.as_of = day(11);
    assert_eq!(run(&request).tests[0].report_status, ReportStatus::Pending);
    request.as_of = day(12);
    let late = run(&request);
    assert_eq!(late.status, SeasonStatus::ReportRunOut);
    assert_eq!(late.tests[0].report_status, ReportStatus::Overdue);
    assert!(late.tests[0].criterion.is_none());
    assert!(late.cases.is_empty());
    request.as_of = day(2000);
    let much_later = run(&request);
    assert_eq!(much_later.status, SeasonStatus::ReportRunOut);
    assert_eq!(much_later.tests[0].report_status, ReportStatus::Overdue);
    assert!(much_later.tests[0].report.is_none());
}

#[test]
fn future_strengths_arrival_times_and_result_order_do_not_change_the_observed_prefix() {
    let mut request = fixture(&[3950; 4], &[8, 9, 10, 20]);
    request.as_of = day(11);
    let before = run(&request);
    let results: Vec<_> = request.reports[3]
        .specimen_results()
        .iter()
        .rev()
        .map(|result| SpecimenResult {
            disposition: SpecimenDisposition::Measured(psi(1000)),
            reported_at: day(100),
            ..*result
        })
        .collect();
    request.reports[3] = request.roster[3].assemble(results).unwrap();
    assert_eq!(run(&request), before);
    request.reports.pop();
    assert_eq!(run(&request), before);
}

#[test]
fn one_deficient_individual_and_a_trend_are_separate_cases_with_separate_obligations() {
    let mut request = fixture(&[3499, 4000, 4501], &[8, 9, 10]);
    let individual = run(&request);
    assert_eq!(individual.cases.len(), 1);
    assert_eq!(individual.cases[0].kind, CaseKind::IndividualTestDeficiency);
    assert_eq!(individual.tests[2].criterion.as_ref().unwrap().avg_ok, Some(true));
    assert_eq!(individual.cases[0].tests, vec![request.roster[0].spec().test]);
    assert_eq!(individual.cases[0].obligations[0].branch(), Branch::ValidityReview);

    request = fixture(&[3499, 3950, 3950], &[8, 9, 10]);
    let both = run(&request);
    assert_eq!(both.cases.len(), 2);
    assert_eq!(both.cases[0].kind, CaseKind::IndividualTestDeficiency);
    assert_eq!(both.cases[1].kind, CaseKind::StrengthTrendNonconformance);
    assert_eq!(both.cases[1].obligations.len(), 1);
    assert_eq!(both.cases[1].obligations[0].branch(), Branch::ProcessCorrection);
    assert!(both.aliases.is_empty());
}

#[test]
fn two_stage_episode_mergers_preserve_transitive_identity_resolution() {
    let request = fixture_with_age(&[3950; 11], &[8, 9, 10, 30, 12, 13, 14, 20, 16, 17, 18], 7, 30);
    let mut early_request = request.clone();
    early_request.as_of = day(18);
    let early = run(&early_request);
    let ids: Vec<_> = trend_cases(&early).iter().map(|case| case.id).collect();
    assert_eq!(ids.len(), 3);
    early_request.as_of = day(20);
    let middle = run(&early_request);
    assert_eq!(trend_cases(&middle).len(), 2);
    assert_eq!(middle.aliases, vec![CaseAlias { retired: ids[2], survivor: ids[1], at: day(20) }]);
    let final_report = run(&request);
    assert_eq!(trend_cases(&final_report).len(), 1);
    assert_eq!(final_report.cases[0].id, ids[0]);
    assert_eq!(final_report.cases[0].windows.len(), 9);
    assert_eq!(final_report.aliases.len(), 2);
    assert_eq!(final_report.aliases[1], CaseAlias { retired: ids[1], survivor: ids[0], at: day(30) });
    for id in ids {
        assert_eq!(final_report.resolve_case(id).unwrap().id, final_report.cases[0].id);
    }
    assert_eq!(final_report.events[..middle.events.len()], middle.events);
}

#[test]
fn same_time_reports_and_roster_input_order_have_one_canonical_output() {
    let request = fixture(&[3499, 3950, 3498, 3950, 3950, 4500, 3950], &[20; 7]);
    let canonical = run(&request);
    let mut permuted = request.clone();
    permuted.roster.reverse();
    permuted.reports.rotate_left(3);
    assert_eq!(run(&permuted), canonical);
    permuted.reports.reverse();
    assert_eq!(run(&permuted), canonical);
    assert!(canonical.events.iter().all(|event| event.at == day(20)));
}

#[test]
fn full_series_cases_match_the_existing_independent_batch_criterion_and_episode_builder() {
    // Vary both actual strengths and arrival order. The oracle evaluates the full registered series in
    // one call and joins all failing windows without using the season's event replay or case identities.
    let choices = [3499, 3950, 4000, 4500];
    let mut state = 729_271_u64;
    for _ in 0..128 {
        let mut strengths = Vec::new();
        let mut arrivals = Vec::new();
        for index in 0..11 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            strengths.push(choices[(state >> 32) as usize % choices.len()]);
            arrivals.push(19 + i64::try_from((state >> 40) % 20).unwrap() + index % 2);
        }
        let request = fixture_with_age(&strengths, &arrivals, 7, 50);
        let report = run(&request);
        let oracle = evaluate_criterion(&request.protocol, &request.reports).unwrap();
        let episodes = trend_episodes(&oracle);
        let expected: BTreeSet<_> = episodes.iter().map(|episode| episode.windows().to_vec()).collect();
        let actual: BTreeSet<_> = trend_cases(&report).iter().map(|case| case.windows.clone()).collect();
        assert_eq!(actual, expected);
        let expected_individual: BTreeSet<_> =
            oracle.iter().filter(|result| !result.single_ok).map(|result| result.test).collect();
        let actual_individual: BTreeSet<_> = report
            .cases
            .iter()
            .filter(|case| case.kind == CaseKind::IndividualTestDeficiency)
            .map(|case| case.tests[0])
            .collect();
        assert_eq!(actual_individual, expected_individual);
        let visible: Vec<_> = report.tests.iter().map(|test| test.criterion.clone().unwrap()).collect();
        assert_eq!(visible, oracle);
    }
}

#[test]
fn a_test_is_not_observed_until_every_retained_specimen_report_is_visible() {
    let mut request = fixture(&[3499], &[8]);
    let mut results = request.reports[0].specimen_results().to_vec();
    results[1].reported_at = day(12);
    request.reports[0] = request.roster[0].assemble(results).unwrap();
    request.as_of = day(8);
    let early = run(&request);
    assert!(early.tests[0].report.is_none());
    assert!(early.cases.is_empty());
    request.as_of = day(12);
    let late = run(&request);
    assert_eq!(late.cases[0].opened_at, day(12));
    assert_eq!(late.tests[0].report_status, ReportStatus::Reported { available_at: day(12), beyond_lag: true });
}

#[test]
fn roster_reuses_unknown_reports_and_rewritten_plans_refuse() {
    let request = fixture(&[3950; 3], &[8, 9, 10]);
    let mut bad = request.clone();
    bad.roster[1] = bad.roster[0].clone();
    refused(&bad, 864);

    bad = request.clone();
    let mut plan = bad.roster[1].spec().clone();
    plan.sample = bad.roster[0].spec().sample;
    bad.roster[1] = TestPlan::register(&bad.protocol, plan).unwrap();
    refused(&bad, 864);

    bad = request.clone();
    let mut plan = bad.roster[1].spec().clone();
    plan.assignments[0].specimen = bad.roster[0].spec().assignments[0].specimen;
    bad.roster[1] = TestPlan::register(&bad.protocol, plan).unwrap();
    refused(&bad, 106);

    bad = request.clone();
    bad.reports[1] = bad.reports[0].clone();
    refused(&bad, 864);

    bad = request.clone();
    let mut plan = bad.roster[2].spec().clone();
    plan.sampled_at = day(2);
    plan.first_contact_at = day(2);
    plan.registered_at = day(2);
    bad.roster[2] = TestPlan::register(&bad.protocol, plan).unwrap();
    refused(&bad, 860);

    bad = request.clone();
    bad.roster.pop();
    bad.reports.remove(0);
    refused(&bad, 864);
}

#[test]
fn protocol_changes_and_non_sim_or_field_cure_inputs_refuse() {
    let request = fixture(&[3950; 3], &[8, 9, 10]);
    for mode in [CalculationMode::Replay, CalculationMode::Shadow, CalculationMode::Real] {
        assert_eq!(replay(&request, mode).unwrap_err().refusal_code().number(), 401);
    }
    let mut bad = request.clone();
    let mut spec = bad.protocol.spec().clone();
    spec.reporting_lag = Span::from_days(4).unwrap();
    bad.protocol = AcceptanceProtocol::pin(spec, CalculationMode::Sim).unwrap();
    refused(&bad, 860);

    let mut bad = request.clone();
    let mut spec = bad.protocol.spec().clone();
    spec.population.cure = Cure::FieldCured;
    bad.protocol = AcceptanceProtocol::pin(spec, CalculationMode::Sim).unwrap();
    refused(&bad, 164);
}

#[test]
fn support_and_explicit_size_bounds_refuse_without_shortening_the_roster() {
    let request = fixture(&[3950; 3], &[8, 9, 10]);
    let mut bad = request.clone();
    bad.season_end = bad.season_start;
    refused(&bad, 864);
    bad = request.clone();
    bad.as_of = day(-1);
    refused(&bad, 864);
    bad = request.clone();
    bad.season_start = day(2);
    refused(&bad, 864);
    bad = request.clone();
    bad.season_end = day(3);
    refused(&bad, 864);
    bad = request.clone();
    bad.roster.clear();
    bad.reports.clear();
    refused(&bad, 864);
    bad = request;
    bad.roster.resize(MAX_SEASON_TESTS + 1, bad.roster[0].clone());
    refused(&bad, 864);
}

#[test]
fn report_horizon_overflow_is_a_time_refusal_not_completion() {
    let mut request = fixture(&[3950], &[8]);
    let contact = ConcreteTime::from_micros(i64::MAX - DAY);
    let mut plan = request.roster[0].spec().clone();
    plan.first_contact_at = contact;
    plan.sampled_at = contact;
    plan.registered_at = contact;
    request.roster = vec![TestPlan::register(&request.protocol, plan).unwrap()];
    request.reports.clear();
    request.season_start = contact;
    request.season_end = ConcreteTime::from_micros(i64::MAX);
    request.as_of = contact;
    refused(&request, 169);
}

#[test]
fn an_observed_zero_or_low_strength_does_not_become_a_conduct_refusal() {
    let request = fixture(&[0, 3499, 3500], &[8, 9, 10]);
    let report = run(&request);
    assert_eq!(report.status, SeasonStatus::ReportsComplete);
    assert_eq!(report.cases.iter().filter(|case| case.kind == CaseKind::IndividualTestDeficiency).count(), 2);
    assert_eq!(trend_cases(&report).len(), 1);
    assert!(report.tests[2].criterion.as_ref().unwrap().single_ok);
}
