//! Source clock and availability fixtures from plan GATE-DATA-AVAIL-01.
use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::source_availability::{
    ArchiveAvailability, ArchiveKind, AvailabilityAssertionSpec, AvailabilityAssertions, AvailabilityClaim,
    AvailabilityEvent, CoverageFacet, FetchOutcome, FetchResponse, FirstPrintCapture, PublicationDelayPolicy,
    SourceClocks, SourceHistory, SourceLifecycle, TimeWindow,
};
use fconc_core::time::ConcreteTime;
use fconc_core::units::{Rational, UnitError};

fn t(value: i64) -> ConcreteTime {
    ConcreteTime::from_micros(value)
}
fn window(start: i64, end: i64) -> TimeWindow {
    TimeWindow::new(t(start), t(end)).unwrap()
}
fn evidence(value: &str) -> ContentHash {
    hash_bytes(value.as_bytes())
}
fn policy() -> PublicationDelayPolicy {
    PublicationDelayPolicy::new(t(5), t(10), window(20, 30), evidence("registered lag policy")).unwrap()
}
fn history() -> SourceHistory {
    SourceHistory::new(SourceClocks::new(Some(t(1)), Some(t(10)), Some(policy())).unwrap())
}
fn refusal(error: UnitError, number: u16) {
    assert_eq!(error.refusal_code().number(), number);
    assert_eq!(error.refusal_code().exit(), 3);
}
fn response() -> FetchResponse {
    FetchResponse {
        status: 200,
        api_error: false,
        schema_valid: true,
        records: 0,
        zero_evidence: None,
        withheld: false,
    }
}

#[test]
fn fx_data_clock_01_missing_release_before_window_does_not_retire() {
    let mut history = history();
    history.record_fetch(t(10), FetchOutcome::NotYetPublished, None).unwrap();
    assert_eq!(history.lifecycle_at(t(10)), SourceLifecycle::Active);
    assert_eq!(history.clocks().reporting_deadline(), Some(t(10)));
    assert_eq!(history.clocks().expected_publication(), Some(window(20, 30)));
    assert_eq!(history.clocks().observed_release(), None);
    let before = history.clone();
    refusal(history.expire_publication_window(t(29)).unwrap_err(), 276);
    assert_eq!(history, before, "a refused retirement must have no effect");
    history.expire_publication_window(t(30)).unwrap();
    assert_eq!(history.lifecycle_at(t(29)), SourceLifecycle::Active);
    assert_eq!(history.lifecycle_at(t(30)), SourceLifecycle::Retired);
}

#[test]
fn fx_data_clock_02_http_api_and_schema_errors_cannot_be_true_zero() {
    for failed in [
        FetchResponse { status: 503, ..response() },
        FetchResponse { api_error: true, ..response() },
        FetchResponse { schema_valid: false, ..response() },
        FetchResponse { status: 0, ..response() },
    ] {
        let failed = FetchResponse { zero_evidence: Some(evidence("a purported zero")), ..failed };
        let outcome = FetchOutcome::classify(failed).unwrap();
        assert_eq!(outcome, FetchOutcome::QueryOrApiFailure { status: failed.status });
        let mut history = history();
        history.record_fetch(t(11), outcome, None).unwrap();
        assert_eq!(history.lifecycle_at(t(40)), SourceLifecycle::AtRisk);
        assert_eq!(history.clocks().last_successful_fetch(), None);
        assert_eq!(history.clocks().observed_release(), None);
    }
    assert_eq!(FetchOutcome::classify(response()).unwrap(), FetchOutcome::NotYetPublished);
    let zero = FetchResponse { zero_evidence: Some(evidence("explicit zero")), ..response() };
    assert_eq!(
        FetchOutcome::classify(zero).unwrap(),
        FetchOutcome::TrueZeroRecords { evidence: evidence("explicit zero") }
    );
    let withheld = FetchResponse { withheld: true, ..response() };
    assert_eq!(FetchOutcome::classify(withheld).unwrap(), FetchOutcome::Withheld);
    refusal(FetchOutcome::classify(FetchResponse { records: 1, ..zero }).unwrap_err(), 276);
    refusal(FetchOutcome::classify(FetchResponse { withheld: true, ..zero }).unwrap_err(), 276);
}

#[test]
fn fx_data_clock_03_late_release_recovers_and_keeps_both_events() {
    let mut history = history();
    history.record_fetch(t(25), FetchOutcome::NotYetPublished, None).unwrap();
    history.expire_publication_window(t(30)).unwrap();
    history.record_fetch(t(36), FetchOutcome::Records(7), Some(t(35))).unwrap();
    assert_eq!(history.lifecycle_at(t(31)), SourceLifecycle::Retired);
    assert_eq!(history.lifecycle_at(t(36)), SourceLifecycle::Active);
    assert_eq!(history.clocks().last_successful_fetch(), Some(t(36)));
    assert_eq!(history.clocks().observed_release(), Some(t(35)));
    assert!(history.records().iter().any(|record| matches!(record.event, AvailabilityEvent::LatePublication)));
    assert!(matches!(history.records().last().unwrap().event, AvailabilityEvent::Active));
    assert!(
        history
            .records()
            .iter()
            .any(|record| { matches!(record.event, AvailabilityEvent::PublicationWindowExpired { .. }) })
    );
    let before = history.clone();
    refusal(history.expire_publication_window(t(40)).unwrap_err(), 276);
    refusal(history.record_fetch(t(40), FetchOutcome::Records(8), Some(t(39))).unwrap_err(), 276);
    assert_eq!(history, before, "a revision cannot overwrite the first release");
}

#[test]
fn fx_data_clock_04_repeal_is_prospective_and_history_remains_usable() {
    let mut history = history();
    history
        .record_confirmed_event(
            t(12),
            AvailabilityEvent::FormallyRepealed {
                rule: "supplied formal repeal citation".into(),
                effective: t(25),
                evidence: evidence("confirmation"),
            },
        )
        .unwrap();
    assert_eq!(history.lifecycle_at(t(11)), SourceLifecycle::Active);
    assert_eq!(history.lifecycle_at(t(24)), SourceLifecycle::Active);
    assert_eq!(history.lifecycle_at(t(25)), SourceLifecycle::Retired);
    history.record_fetch(t(40), FetchOutcome::Records(10), Some(t(35))).unwrap();
    assert_eq!(history.lifecycle_at(t(40)), SourceLifecycle::Retired);

    let archive = ArchiveAvailability::new(
        ArchiveKind::AuthenticVintages { coverage: window(0, 20) },
        t(24),
        evidence("historical audit"),
    )
    .unwrap();
    archive.require_first_print(window(0, 20), t(40), None).unwrap();
    refusal(archive.require_first_print(window(19, 21), t(40), None).unwrap_err(), 278);
}

#[test]
fn fx_data_clock_05_deadline_is_not_publication_or_retirement() {
    let mut history = history();
    assert_eq!(history.clocks().regulatory_effective(), Some(t(1)));
    assert_eq!(history.clocks().reporting_deadline(), Some(t(10)));
    assert_eq!(history.clocks().expected_publication(), Some(window(20, 30)));
    refusal(history.expire_publication_window(t(10)).unwrap_err(), 276);
    refusal(TimeWindow::new(t(10), t(10)).unwrap_err(), 276);
    refusal(PublicationDelayPolicy::new(t(10), t(10), window(20, 30), evidence("late")).unwrap_err(), 276);
    refusal(SourceClocks::new(None, Some(t(11)), Some(policy())).unwrap_err(), 276);

    let mut unregistered = SourceHistory::new(SourceClocks::new(None, Some(t(10)), None).unwrap());
    refusal(unregistered.expire_publication_window(t(1_000)).unwrap_err(), 276);
    assert_eq!(unregistered.lifecycle_at(t(1_000)), SourceLifecycle::Active);
    let coincident = SourceClocks::new(Some(t(10)), Some(t(10)), Some(policy())).unwrap();
    assert_eq!(coincident.regulatory_effective(), coincident.reporting_deadline());
}

#[test]
fn malformed_fetches_and_backdated_events_do_not_mutate_clocks_or_history() {
    let mut history = history();
    for (at, outcome, published) in [
        (t(11), FetchOutcome::Records(0), Some(t(11))),
        (t(11), FetchOutcome::Records(1), None),
        (t(11), FetchOutcome::Records(1), Some(t(12))),
        (t(11), FetchOutcome::NotYetPublished, Some(t(10))),
        (t(11), FetchOutcome::QueryOrApiFailure { status: 500 }, Some(t(10))),
        (t(4), FetchOutcome::NotYetPublished, None),
    ] {
        let before = history.clone();
        refusal(history.record_fetch(at, outcome, published).unwrap_err(), 276);
        assert_eq!(history, before);
    }
    history.record_fetch(t(12), FetchOutcome::NotYetPublished, None).unwrap();
    let before = history.clone();
    refusal(history.record_fetch(t(11), FetchOutcome::NotYetPublished, None).unwrap_err(), 276);
    refusal(history.record_confirmed_event(t(13), AvailabilityEvent::Active).unwrap_err(), 276);
    refusal(history.record_confirmed_event(t(13), AvailabilityEvent::LatePublication).unwrap_err(), 276);
    assert_eq!(history, before);
}

#[test]
fn query_failure_preserves_last_success_and_discontinued_sources_stay_retired() {
    let mut history = history();
    history.record_fetch(t(12), FetchOutcome::NotYetPublished, None).unwrap();
    history.record_fetch(t(13), FetchOutcome::QueryOrApiFailure { status: 429 }, None).unwrap();
    assert_eq!(history.clocks().last_successful_fetch(), Some(t(12)));
    assert_eq!(history.lifecycle_at(t(13)), SourceLifecycle::AtRisk);
    history
        .record_confirmed_event(
            t(14),
            AvailabilityEvent::Discontinued { evidence: evidence("confirmed discontinuation") },
        )
        .unwrap();
    history.record_fetch(t(25), FetchOutcome::Records(1), Some(t(24))).unwrap();
    assert_eq!(history.lifecycle_at(t(25)), SourceLifecycle::Retired);
}

#[test]
fn partial_archive_boundaries_and_gap_union_are_exact() {
    let archive = ArchiveAvailability::new(
        ArchiveKind::Partial { coverage: window(0, 100), gaps: vec![window(60, 70), window(20, 30), window(30, 40)] },
        t(120),
        evidence("partial archive"),
    )
    .unwrap();
    for requested in [window(0, 20), window(40, 60), window(70, 100)] {
        archive.require_first_print(requested, t(120), None).unwrap();
    }
    for requested in
        [window(-1, 1), window(99, 101), window(19, 21), window(20, 30), window(29, 31), window(60, 61), window(0, 100)]
    {
        refusal(archive.require_first_print(requested, t(120), None).unwrap_err(), 278);
    }
    refusal(archive.require_first_print(window(0, 1), t(119), None).unwrap_err(), 278);
    for gaps in [vec![], vec![window(-1, 20)], vec![window(20, 40), window(30, 50)]] {
        refusal(
            ArchiveAvailability::new(
                ArchiveKind::Partial { coverage: window(0, 100), gaps },
                t(120),
                evidence("invalid archive"),
            )
            .unwrap_err(),
            278,
        );
    }
    refusal(
        ArchiveAvailability::new(
            ArchiveKind::AuthenticVintages { coverage: window(0, 100) },
            t(99),
            evidence("premature audit"),
        )
        .unwrap_err(),
        278,
    );
}

#[test]
fn prospective_start_does_not_invent_captures_or_exclude_a_later_first_print_of_an_older_period() {
    let archive =
        ArchiveAvailability::new(ArchiveKind::ProspectiveOnly { since: t(100) }, t(100), evidence("prospective audit"))
            .unwrap();
    let requested = window(10, 20);
    refusal(archive.require_first_print(requested, t(200), None).unwrap_err(), 278);
    let capture = FirstPrintCapture {
        support: requested,
        published_at: t(110),
        captured_at: t(111),
        first_print: true,
        evidence: evidence("captured source bytes"),
    };
    archive.require_first_print(requested, t(200), Some(capture)).unwrap();
    for invalid in [
        FirstPrintCapture { first_print: false, ..capture },
        FirstPrintCapture { published_at: t(99), ..capture },
        FirstPrintCapture { captured_at: t(109), ..capture },
        FirstPrintCapture { captured_at: t(201), ..capture },
        FirstPrintCapture { support: window(10, 19), ..capture },
    ] {
        refusal(archive.require_first_print(requested, t(200), Some(invalid)).unwrap_err(), 278);
    }
    let historical = ArchiveAvailability::new(
        ArchiveKind::AuthenticVintages { coverage: requested },
        t(100),
        evidence("historical audit"),
    )
    .unwrap();
    refusal(
        historical
            .require_first_print(requested, t(200), Some(FirstPrintCapture { first_print: false, ..capture }))
            .unwrap_err(),
        278,
    );
}

fn assertion() -> AvailabilityAssertionSpec {
    AvailabilityAssertionSpec {
        source: "supplied public catalog".into(),
        facet: CoverageFacet::RealizedProduction,
        claim: AvailabilityClaim::NoComprehensiveSeriesFound,
        catalog_digest: evidence("original catalog"),
        searched_at: t(100),
        exclusions: vec!["paid databases outside this catalog".into()],
        coverage: Rational::new(2, 10).unwrap(),
        supersedes: None,
    }
}

#[test]
fn fx_data_avail_01_unscoped_statement_refuses_and_scoped_form_passes() {
    let mut assertions = AvailabilityAssertions::default();
    let mut invalid = assertion();
    invalid.source.clear();
    refusal(assertions.append(invalid).unwrap_err(), 277);
    assert!(assertions.records().is_empty());
    let digest = assertions.append(assertion()).unwrap();
    let record = assertions.latest("supplied public catalog", CoverageFacet::RealizedProduction).unwrap();
    assert_eq!(record.digest(), digest);
    assert_eq!(record.spec().coverage, Rational::new(1, 5).unwrap());
    let json = std::str::from_utf8(record.canonical_bytes()).unwrap();
    assert!(json.contains(r#""coverage":{"numerator":"1","denominator":"5"}"#));
    assert!(json.contains(r#""searched_at_us":"100""#));
    assert!(json.contains("paid databases outside this catalog"));
}

#[test]
fn fx_data_avail_02_supersession_keeps_historical_bytes_and_digest() {
    let mut assertions = AvailabilityAssertions::default();
    let old = assertions.append(assertion()).unwrap();
    let old_bytes = assertions.records()[0].canonical_bytes().to_vec();
    let mut update = assertion();
    update.catalog_digest = evidence("catalog with new owner filing");
    update.claim = AvailabilityClaim::SparseOnly(3);
    update.coverage = Rational::new(3, 10).unwrap();
    update.searched_at = t(200);
    update.supersedes = Some(old);
    let new = assertions.append(update.clone()).unwrap();
    assert_ne!(old, new);
    assert_eq!(assertions.records().len(), 2);
    assert_eq!(assertions.records()[0].canonical_bytes(), old_bytes);
    assert_eq!(assertions.records()[0].digest(), old);
    assert_eq!(assertions.latest(&update.source, update.facet).unwrap().digest(), new);
    assert_eq!(assertions.append(update).unwrap(), new);
    assert_eq!(assertions.append(assertion()).unwrap(), old, "retry cannot rewrite the new head");
    assert_eq!(assertions.records().len(), 2);
    assert_eq!(assertions.latest("supplied public catalog", CoverageFacet::RealizedProduction).unwrap().digest(), new);
}

#[test]
fn assertion_predecessor_scope_time_and_coverage_are_fail_closed() {
    let mut assertions = AvailabilityAssertions::default();
    let old = assertions.append(assertion()).unwrap();
    for mut invalid in [
        AvailabilityAssertionSpec { catalog_digest: evidence("changed without supersession"), ..assertion() },
        AvailabilityAssertionSpec { source: "another catalog".into(), supersedes: Some(old), ..assertion() },
        AvailabilityAssertionSpec { facet: CoverageFacet::Capacity, supersedes: Some(old), ..assertion() },
        AvailabilityAssertionSpec { coverage: Rational::new(11, 10).unwrap(), supersedes: Some(old), ..assertion() },
        AvailabilityAssertionSpec { searched_at: t(99), supersedes: Some(old), ..assertion() },
        AvailabilityAssertionSpec { claim: AvailabilityClaim::SparseOnly(0), supersedes: Some(old), ..assertion() },
    ] {
        invalid.catalog_digest = evidence("changed catalog");
        let before = assertions.clone();
        refusal(assertions.append(invalid).unwrap_err(), 277);
        assert_eq!(assertions, before);
    }
}

#[test]
fn independent_histories_produce_identical_canonical_assertions() {
    let mut left = AvailabilityAssertions::default();
    let mut right = AvailabilityAssertions::default();
    assert_eq!(left.append(assertion()).unwrap(), right.append(assertion()).unwrap());
    assert_eq!(left.records()[0].canonical_bytes(), right.records()[0].canonical_bytes());
    assert_eq!(
        left.records()[0].digest(),
        fconc_core::blake3::hash_domain(
            "org.frankenconcrete.source-availability.assertion.v1",
            left.records()[0].canonical_bytes(),
        ),
    );
}

#[test]
fn future_policy_registration_cannot_change_an_earlier_fetch_or_retire_early() {
    let early_window = PublicationDelayPolicy::new(t(50), t(100), window(10, 20), evidence("policy")).unwrap();
    let mut history = SourceHistory::new(SourceClocks::new(None, Some(t(100)), Some(early_window)).unwrap());
    let before = history.clone();
    refusal(history.expire_publication_window(t(20)).unwrap_err(), 276);
    refusal(history.record_fetch(t(30), FetchOutcome::Records(1), Some(t(25))).unwrap_err(), 276);
    assert_eq!(history, before);
    history.expire_publication_window(t(50)).unwrap();
    assert_eq!(history.lifecycle_at(t(49)), SourceLifecycle::Active);
    assert_eq!(history.lifecycle_at(t(50)), SourceLifecycle::Retired);
}
