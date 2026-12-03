//! `GATE-DATA-AVAIL-01` (plan P5B §33.9, GPR A17/R17/R18; IR-20): `check-data-avail`.
//!
//! Verifies all seven source-clock and scoped-availability fixtures on `fconc_core::source_availability`:
//! - `FX-DATA-CLOCK-01`: missing release before expected-publication window closes stays `NotYetPublished` / `Active`;
//!   early expiry refuses `276` without mutating state; expiry at window end transitions to `Retired`.
//! - `FX-DATA-CLOCK-02`: empty payload with HTTP/API/schema error classifies `QueryOrApiFailure`, never `TrueZeroRecords`
//!   even when `zero_evidence` is supplied.
//! - `FX-DATA-CLOCK-03`: late release after window expiry recovers to `Active`, keeps both `PublicationWindowExpired`
//!   and `LatePublication` events, and refuses subsequent first-release overwrites (`276`).
//! - `FX-DATA-CLOCK-04`: formal repeal is prospective (active before effective, retired at/after) while historical
//!   authentic vintages remain usable and out-of-coverage queries refuse `278`.
//! - `FX-DATA-CLOCK-05`: reporting deadline is distinct from publication window and never retires a source.
//! - `FX-DATA-AVAIL-01`: unscoped availability statement refuses `277`; scoped form encodes canonical exact bytes.
//! - `FX-DATA-AVAIL-02`: supersession appends a new head while preserving historical bytes and digest verbatim.

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::source_availability::{
    ArchiveAvailability, ArchiveKind, AvailabilityAssertionSpec, AvailabilityAssertions, AvailabilityClaim,
    AvailabilityEvent, CoverageFacet, FetchOutcome, FetchResponse, PublicationDelayPolicy, SourceClocks, SourceHistory,
    SourceLifecycle, TimeWindow,
};
use fconc_core::time::ConcreteTime;
use fconc_core::units::{Rational, UnitError};

use super::{CheckRun, violation};

/// Source inputs hashed into `GATE-DATA-AVAIL-01`'s `FMT-GATEREC-1` record.
pub const SOURCES: [&str; 1] = ["crates/fconc-core/src/source_availability.rs"];

const FIXTURE: (&str, &str, i32) = ("GATE-DATA-AVAIL-01", "AvailabilityFixtureFailed", 8);

/// Pluggable classifier callback for planted-negative testing.
pub type ClassifyFn = dyn Fn(FetchResponse) -> Result<FetchOutcome, UnitError>;

fn t(v: i64) -> ConcreteTime {
    ConcreteTime::from_micros(v)
}

fn win(start: i64, end: i64) -> TimeWindow {
    TimeWindow::new(t(start), t(end)).expect("valid time window")
}

fn ev(label: &str) -> ContentHash {
    hash_bytes(label.as_bytes())
}

fn base_history() -> SourceHistory {
    let policy = PublicationDelayPolicy::new(t(5), t(10), win(20, 30), ev("registered lag policy")).expect("policy");
    SourceHistory::new(SourceClocks::new(Some(t(1)), Some(t(10)), Some(policy)).expect("clocks"))
}

fn base_response() -> FetchResponse {
    FetchResponse {
        status: 200,
        api_error: false,
        schema_valid: true,
        records: 0,
        zero_evidence: None,
        withheld: false,
    }
}

fn base_assertion() -> AvailabilityAssertionSpec {
    AvailabilityAssertionSpec {
        source: "supplied public catalog".into(),
        facet: CoverageFacet::RealizedProduction,
        claim: AvailabilityClaim::NoComprehensiveSeriesFound,
        catalog_digest: ev("original catalog"),
        searched_at: t(100),
        exclusions: vec!["paid databases outside this catalog".into()],
        coverage: Rational::new(2, 10).expect("2/10"),
        supersedes: None,
    }
}

fn refused<T>(res: Result<T, UnitError>, code: u16) -> bool {
    res.err().is_some_and(|e| e.refusal_code().number() == code)
}

/// Runs `GATE-DATA-AVAIL-01` against `fconc_core::source_availability`.
#[must_use]
pub fn check_data_avail() -> CheckRun {
    check_data_avail_with(&FetchOutcome::classify)
}

/// Runs `GATE-DATA-AVAIL-01` with a pluggable `FetchOutcome::classify` function for planted-negative controls.
#[must_use]
pub fn check_data_avail_with(classify: &ClassifyFn) -> CheckRun {
    let mut run = CheckRun::default();
    let mut passed = 0usize;

    // 1. FX-DATA-CLOCK-01
    let mut h1 = base_history();
    let c1_ok = h1.record_fetch(t(10), FetchOutcome::NotYetPublished, None).is_ok()
        && h1.lifecycle_at(t(10)) == SourceLifecycle::Active
        && refused(h1.expire_publication_window(t(29)), 276)
        && h1.expire_publication_window(t(30)).is_ok()
        && h1.lifecycle_at(t(29)) == SourceLifecycle::Active
        && h1.lifecycle_at(t(30)) == SourceLifecycle::Retired;
    if c1_ok {
        passed += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-CLOCK-01 failed window-expiry lifecycle check".to_owned()));
    }

    // 2. FX-DATA-CLOCK-02
    let mut c2_ok = true;
    for failed in [
        FetchResponse { status: 503, ..base_response() },
        FetchResponse { api_error: true, ..base_response() },
        FetchResponse { schema_valid: false, ..base_response() },
        FetchResponse { status: 0, ..base_response() },
    ] {
        let with_zero = FetchResponse { zero_evidence: Some(ev("purported zero")), ..failed };
        if classify(with_zero).ok() != Some(FetchOutcome::QueryOrApiFailure { status: failed.status }) {
            c2_ok = false;
        }
    }
    let true_zero = FetchResponse { zero_evidence: Some(ev("explicit zero")), ..base_response() };
    c2_ok = c2_ok
        && classify(base_response()).ok() == Some(FetchOutcome::NotYetPublished)
        && classify(true_zero).ok() == Some(FetchOutcome::TrueZeroRecords { evidence: ev("explicit zero") })
        && classify(FetchResponse { withheld: true, ..base_response() }).ok() == Some(FetchOutcome::Withheld)
        && refused(classify(FetchResponse { records: 1, ..true_zero }), 276);
    if c2_ok {
        passed += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-CLOCK-02 failed error vs TrueZeroRecords classification".to_owned()));
    }

    // 3. FX-DATA-CLOCK-03
    let mut h3 = base_history();
    let c3_ok = h3.record_fetch(t(25), FetchOutcome::NotYetPublished, None).is_ok()
        && h3.expire_publication_window(t(30)).is_ok()
        && h3.record_fetch(t(36), FetchOutcome::Records(7), Some(t(35))).is_ok()
        && h3.lifecycle_at(t(31)) == SourceLifecycle::Retired
        && h3.lifecycle_at(t(36)) == SourceLifecycle::Active
        && h3.records().iter().any(|r| matches!(r.event, AvailabilityEvent::LatePublication))
        && h3.records().iter().any(|r| matches!(r.event, AvailabilityEvent::PublicationWindowExpired { .. }))
        && refused(h3.record_fetch(t(40), FetchOutcome::Records(8), Some(t(39))), 276);
    if c3_ok {
        passed += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-CLOCK-03 failed late-release recovery or immutability".to_owned()));
    }

    // 4. FX-DATA-CLOCK-04
    let mut h4 = base_history();
    let archive_ok = ArchiveAvailability::new(
        ArchiveKind::AuthenticVintages { coverage: win(0, 20) },
        t(24),
        ev("historical audit"),
    )
    .is_ok_and(|a| {
        a.require_first_print(win(0, 20), t(40), None).is_ok()
            && refused(a.require_first_print(win(19, 21), t(40), None), 278)
    });
    let c4_ok = h4
        .record_confirmed_event(
            t(12),
            AvailabilityEvent::FormallyRepealed {
                rule: "formal repeal citation".into(),
                effective: t(25),
                evidence: ev("confirmation"),
            },
        )
        .is_ok()
        && h4.lifecycle_at(t(24)) == SourceLifecycle::Active
        && h4.lifecycle_at(t(25)) == SourceLifecycle::Retired
        && h4.record_fetch(t(40), FetchOutcome::Records(10), Some(t(35))).is_ok()
        && h4.lifecycle_at(t(40)) == SourceLifecycle::Retired
        && archive_ok;
    if c4_ok {
        passed += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-CLOCK-04 failed prospective repeal or historical archive check".to_owned()));
    }

    // 5. FX-DATA-CLOCK-05
    let mut h5 = base_history();
    let mut unreg = SourceHistory::new(SourceClocks::new(None, Some(t(10)), None).expect("unreg clocks"));
    let c5_ok = h5.clocks().reporting_deadline() == Some(t(10))
        && h5.clocks().expected_publication() == Some(win(20, 30))
        && refused(h5.expire_publication_window(t(10)), 276)
        && refused(unreg.expire_publication_window(t(1_000)), 276)
        && unreg.lifecycle_at(t(1_000)) == SourceLifecycle::Active;
    if c5_ok {
        passed += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-CLOCK-05 failed reporting-deadline separation".to_owned()));
    }

    // 6. FX-DATA-AVAIL-01
    let mut a1 = AvailabilityAssertions::default();
    let mut bad_a = base_assertion();
    bad_a.source.clear();
    let av1_ok = refused(a1.append(bad_a), 277)
        && a1.records().is_empty()
        && a1.append(base_assertion()).is_ok_and(|dig| {
            a1.latest("supplied public catalog", CoverageFacet::RealizedProduction).is_some_and(|rec| {
                rec.digest() == dig
                    && rec.spec().coverage == Rational::new(1, 5).expect("1/5")
                    && std::str::from_utf8(rec.canonical_bytes())
                        .is_ok_and(|s| s.contains(r#""searched_at_us":"100""#))
            })
        });
    if av1_ok {
        passed += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-AVAIL-01 failed scoped availability assertion check".to_owned()));
    }

    // 7. FX-DATA-AVAIL-02
    let mut a2 = AvailabilityAssertions::default();
    let av2_ok = if let Ok(old) = a2.append(base_assertion()) {
        let old_bytes = a2.records()[0].canonical_bytes().to_vec();
        let mut update = base_assertion();
        update.catalog_digest = ev("catalog with new owner filing");
        update.claim = AvailabilityClaim::SparseOnly(3);
        update.coverage = Rational::new(3, 10).expect("3/10");
        update.searched_at = t(200);
        update.supersedes = Some(old);
        match a2.append(update.clone()) {
            Ok(new_d) => {
                new_d != old
                    && a2.records().len() == 2
                    && a2.records()[0].canonical_bytes() == old_bytes.as_slice()
                    && a2.records()[0].digest() == old
                    && a2.latest(&update.source, update.facet).is_some_and(|r| r.digest() == new_d)
                    && a2.append(base_assertion()).ok() == Some(old)
                    && a2.records().len() == 2
            }
            Err(_) => false,
        }
    } else {
        false
    };
    if av2_ok {
        passed += 1;
    } else {
        run.violations.push(violation(FIXTURE, "FX-DATA-AVAIL-02 failed immutable supersession history".to_owned()));
    }

    run.step("fixtures", format!("{passed}/7 FX-DATA-CLOCK-01..05 and FX-DATA-AVAIL-01..02"));
    run.arith.push((
        "availability".to_owned(),
        format!(
            "{passed} of 7 source-clock and scoped-availability fixtures (FX-DATA-CLOCK-01..05, FX-DATA-AVAIL-01..02) passed with exact 276/277/278 refusals; pass rule: 7/7"
        ),
    ));
    run
}
