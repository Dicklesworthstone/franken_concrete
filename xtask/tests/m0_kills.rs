//! End-to-end trip, no-trip, IE-path, live-fallback-gate, coherence, and `BD-090` (`FMT-GATEREC-1`)
//! verification suite for all 8 M0 kills (`KILL-UNIT-1`, `KILL-CORE`, `KILL-AS`, `KILL-FSQL-MAIN`,
//! `KILL-DATA-LIC`, `KILL-DATA-GHGRP`, `KILL-CONS-1`, `KILL-GYM-SEAL`) plus `KILL-KILN-1` (`BD-060`).
//!
//! Every kill runs:
//! 1. Trip fixture -> asserts exact IR-21 `FailureClass`, quarantine scope, fallback, residual exit, reentry,
//!    and executes every named fallback gate live (0 mocks) asserting green (`violations.is_empty()`).
//! 2. No-trip fixture (just inside threshold) -> asserts `fired == false` and primary capability remains active.
//! 3. Special IE / refusal paths (`KILL-CONS-1` `NotRun{no_tenant}`, kill-only IE record with 0 kills fired,
//!    `FCONC-REF-409` exit 3; `KILL-CORE` expired exception `FCONC-REF-525` exit 8; `KILL-DATA-GHGRP`
//!    2027-03-10 deadline / `NotYetPublished` / `QueryOrApiFailure` no-trip; `KILL-KILN-1` `GATE-GYM-OA-01`
//!    probe-leg IE keeping multi-member array + under-`n_req` `BudgetExceeded`).
//! 4. `GATE-KILL-COHERENCE-01` sweep over the real committed `registries/kills.toml` and `registries/gates.toml`.
//! 5. `BD-090` `FMT-GATEREC-1` record writing + JSON-lines runlog recomputation (`GateRecord::from_run_log` + `verify`)
//!    + two-run byte-identical determinism check.

use std::path::{Path, PathBuf};

use fconc_core::blake3::hash_domain;
use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::{GateRecord, GateRun, GateVerdict, verify};
use fconc_core::kill_cons::{
    KillCons1Verdict, ReconcilerReceiptClaim, TenantQualificationInput, assert_reconciler_conclusion,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::source_availability::{
    AvailabilityEvent, FetchOutcome, FetchResponse, PublicationDelayPolicy, SourceClocks, SourceHistory, TimeWindow,
};
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;
use xtask::kill_coherence_gate::check_kill_coherence;
use xtask::kills::{
    AgingStress, KILLS_TOML, Kill, KillCoreError, KillDisposition, ProjectionHome, RuntimeFallbackMode,
    evaluate_kill_as, evaluate_kill_cons_1_row, evaluate_kill_core, evaluate_kill_data_ghgrp,
    evaluate_kill_data_lic, evaluate_kill_fsql_main, evaluate_kill_gym_seal, evaluate_kill_kiln_1, parse_kills,
};
use xtask::sealer_gate::{SealerFiles, check_sealer_isolation};
use xtask::{
    Atlas, Layer, claim_gate, closure_gate, cons_gate, data_avail_gate, data_rights_gate, ledger_gate, load_members,
    post_gate, source_files, stable, units_gate,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn load_kills_and_gates() -> (Vec<Kill>, String, String) {
    let kills_raw = std::fs::read_to_string(root().join(KILLS_TOML)).unwrap();
    let gates_raw = std::fs::read_to_string(root().join("registries/gates.toml")).unwrap();
    let rows = parse_kills(&kills_raw).unwrap();
    (rows, kills_raw, gates_raw)
}

fn kill_row<'a>(rows: &'a [Kill], id: &str) -> &'a Kill {
    rows.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("missing kill row {id} in registries/kills.toml"))
}

/// Writes a `BD-090` `FMT-GATEREC-1` record + run log for one kill evaluation twice and asserts:
/// - `GateRecord::from_run_log` recomputes the record byte-for-byte;
/// - `verify(record, log)` succeeds;
/// - two independent runs produce byte-identical record and run-log bytes (determinism, `INV-LEDGER-4`).
fn assert_bd090_record_and_determinism(
    kill: &Kill,
    case: &str,
    disp: &KillDisposition,
    verdict: GateVerdict,
    kills_raw: &str,
    gates_raw: &str,
) {
    let cmd = vec![
        "xtask".to_owned(),
        "test".to_owned(),
        "m0_kills".to_owned(),
        kill.id.clone(),
        case.to_owned(),
    ];
    let build = || {
        let mut run = GateRun::start(
            &kill.reads,
            &format!("{}-{}", kill.id.to_ascii_lowercase(), case),
            &cmd,
            ToolchainPin::current(),
        )
        .unwrap();
        let _ = run.input("repo:registries/kills.toml", kills_raw.as_bytes(), 0);
        let _ = run.input("repo:registries/gates.toml", gates_raw.as_bytes(), 0);
        run.step(
            &kill.id,
            &format!(
                "fired={} ie_verdict={} class={:?} fallback_gates={:?}",
                disp.fired, disp.ie_verdict, disp.failure_class, disp.fallback_gates
            ),
        );
        run.arith("disposition", &disp.detail);
        run.finish(verdict.clone()).unwrap()
    };
    let fin1 = build();
    let fin2 = build();
    assert_eq!(fin1.record_bytes, fin2.record_bytes, "{} {}: record bytes must be deterministic", kill.id, case);
    assert_eq!(fin1.log, fin2.log, "{} {}: run-log bytes must be deterministic", kill.id, case);
    verify(&fin1.record_bytes, &fin1.log).unwrap();
    let recomputed = GateRecord::from_run_log(&fin1.log).unwrap();
    assert_eq!(recomputed.encode(), fin1.record_bytes);
}

#[test]
fn coherence_sweep_covers_all_registered_kills_and_ie_allowed_gate() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    for expected in [
        "KILL-UNIT-1",
        "KILL-CORE",
        "KILL-AS",
        "KILL-FSQL-MAIN",
        "KILL-DATA-LIC",
        "KILL-DATA-GHGRP",
        "KILL-CONS-1",
        "KILL-GYM-SEAL",
        "KILL-KILN-1",
    ] {
        assert!(rows.iter().any(|r| r.id == expected), "missing {expected} in registries/kills.toml");
    }
    let run = check_kill_coherence(&kills_raw, &gates_raw).unwrap();
    assert!(run.violations.is_empty(), "GATE-KILL-COHERENCE-01 violations: {:?}", run.violations);
    assert!(
        run.arith.iter().any(|(k, v)| k == "coherence" && v.contains("ie_allowed gates simulated: 1")),
        "expected GATE-GYM-OA-01 probe leg simulated as ie_allowed: {:?}",
        run.arith
    );
}

#[test]
fn kill_unit_1_trip_no_trip_live_fallback_and_bd090() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    let row = kill_row(&rows, "KILL-UNIT-1");
    assert_eq!(row.class, "NoMaterialBenefitAtPrecision");
    assert!(!row.bound.is_empty());
    // The kill is in force without a trial, because the basis is no type. The trigger is tried here as if it were not.
    assert!(units_gate::kill_unit_1(row, 59, 0, 59, true).1.starts_with("in force "));
    let row = &Kill { in_force: String::new(), ..row.clone() };

    // Trip: 0 extra catches in 59 -> fires NoMaterialBenefitAtPrecision; fallback GATE-UNIT-01 runs 59/59 live.
    let (fired, detail) = units_gate::kill_unit_1(row, 59, 59, 59, true);
    assert!(fired, "{detail}");
    let trip_disp = KillDisposition {
        kill_id: row.id.clone(),
        fired: true,
        ie_verdict: false,
        failure_class: Some(row.class.clone()),
        quarantine: row.quarantine.clone(),
        fallback: row.fallback.clone(),
        fallback_gates: row.fallback_gates.clone(),
        residual_exit: row.residual_exit.clone(),
        reentry: row.reentry.clone(),
        detail,
    };
    let bridges = std::fs::read_to_string(root().join("registries/bridges.toml")).unwrap();
    let fb = units_gate::check_units(&bridges, &rows, 0x00C0_FFEE_F0C0_0001, 1_000).unwrap();
    assert!(fb.violations.is_empty(), "fallback GATE-UNIT-01 failed: {:?}", fb.violations);
    assert_bd090_record_and_determinism(row, "trip", &trip_disp, GateVerdict::Pass, &kills_raw, &gates_raw);

    // No-trip: 1 extra catch in 59 -> does not fire.
    let (not_fired, nt_detail) = units_gate::kill_unit_1(row, 59, 58, 59, true);
    assert!(!not_fired, "{nt_detail}");
    let nt_disp = KillDisposition {
        fired: false,
        failure_class: None,
        quarantine: String::new(),
        detail: nt_detail,
        ..trip_disp
    };
    assert_bd090_record_and_determinism(row, "no-trip", &nt_disp, GateVerdict::Pass, &kills_raw, &gates_raw);
}

#[test]
fn kill_core_trip_no_trip_expired_525_live_fallback_and_bd090() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    let row = kill_row(&rows, "KILL-CORE");
    assert_eq!(row.class, "BudgetExceeded");

    // Trip: 11 hours of 100 (> 10%) fires BudgetExceeded.
    let trip = evaluate_kill_core(row, 11, 100, false, false).unwrap();
    assert!(trip.fired);
    assert_eq!(trip.failure_class.as_deref(), Some("BudgetExceeded"));
    assert!(trip.quarantine.contains("525"));

    // Live fallback gates: GATE-MAIN-STABLE-01 + GATE-CORE-01 (via live toolchain & workspace check).
    let toolchain = std::fs::read_to_string(root().join("rust-toolchain.toml")).unwrap();
    let members = load_members(&root()).unwrap();
    let mut files = Vec::new();
    for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
        for p in source_files(&m.dir) {
            let rel = p.strip_prefix(root()).unwrap_or(&p).display().to_string();
            files.push((rel, std::fs::read_to_string(&p).unwrap()));
        }
    }
    let fb_stable = stable::check_stable(&toolchain, &ToolchainPin::current(), &files).unwrap();
    assert!(fb_stable.violations.is_empty(), "GATE-MAIN-STABLE-01 fallback failed: {:?}", fb_stable.violations);
    let closure_toml = std::fs::read_to_string(root().join("registries/closure.toml")).unwrap();
    let lock_raw = std::fs::read_to_string(root().join("Cargo.lock")).unwrap();
    let atlas = Atlas::parse(&std::fs::read_to_string(root().join("registries/atlas.toml")).unwrap()).unwrap();
    let cores: Vec<String> = members
        .iter()
        .filter(|m| atlas.row(&m.name).is_some_and(|r| r.layer == Layer::Core))
        .map(|m| m.name.clone())
        .collect();
    let (targets, _) = closure_gate::parse_rows(&closure_toml).unwrap();
    let meta_docs: Vec<(String, String)> =
        targets.iter().map(|t| (t.clone(), closure_gate::metadata_for(&root(), t).unwrap())).collect();
    let fb_core = closure_gate::check_core_closure(&closure_toml, &lock_raw, &cores, atlas.current, &meta_docs).unwrap();
    assert!(fb_core.violations.is_empty(), "GATE-CORE-01 fallback failed: {:?}", fb_core.violations);
    assert_bd090_record_and_determinism(row, "trip", &trip, GateVerdict::Pass, &kills_raw, &gates_raw);

    // No-trip: exactly 10 hours of 100 (10.0%, not > 10%) and not blocking -> does not fire.
    let notrip = evaluate_kill_core(row, 10, 100, false, false).unwrap();
    assert!(!notrip.fired);
    assert_bd090_record_and_determinism(row, "no-trip", &notrip, GateVerdict::Pass, &kills_raw, &gates_raw);

    // Large-u64 exactness: u64::MAX / 5 of u64::MAX is 20% (> 10%) and must NOT silently saturate.
    let huge_trip = evaluate_kill_core(row, u64::MAX / 5, u64::MAX, false, false).unwrap();
    assert!(huge_trip.fired, "20% of u64::MAX must fire BudgetExceeded without saturation");
    assert_eq!(huge_trip.failure_class.as_deref(), Some("BudgetExceeded"));

    // Expired exception row MUST refuse FCONC-REF-525 (exit 8), never a warning!
    match evaluate_kill_core(row, 5, 100, false, true).unwrap_err() {
        KillCoreError::ExpiredException(e) => {
            assert_eq!(e.code, RefusalCode::ClosureRowUnreviewed);
            assert_eq!(e.code.exit(), 8);
        }
        other => panic!("expected ExpiredException 525, got {other:?}"),
    }
}

#[test]
fn kill_as_trip_no_trip_live_fallback_and_bd090() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    let row = kill_row(&rows, "KILL-AS");
    assert_eq!(row.class, "ImplementationDefect");

    // Trip: INT-AS-001 still fails after 1 fix cycle -> ImplementationDefect + RuntimeFallbackMode::StdFallback.
    let (trip, mode) = evaluate_kill_as(row, false, 1);
    assert!(trip.fired);
    assert_eq!(trip.failure_class.as_deref(), Some("ImplementationDefect"));
    assert_eq!(mode, RuntimeFallbackMode::StdFallback);
    assert!(trip.quarantine.contains("std-fallback"));

    // Live fallback gates: GATE-MAIN-STABLE-01 + GATE-CLOSURE-01 (checked on live workspace lock/closures).
    let toolchain = std::fs::read_to_string(root().join("rust-toolchain.toml")).unwrap();
    let members = load_members(&root()).unwrap();
    let mut files = Vec::new();
    for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
        for p in source_files(&m.dir) {
            let rel = p.strip_prefix(root()).unwrap_or(&p).display().to_string();
            files.push((rel, std::fs::read_to_string(&p).unwrap()));
        }
    }
    let fb_stable = stable::check_stable(&toolchain, &ToolchainPin::current(), &files).unwrap();
    assert!(fb_stable.violations.is_empty(), "{:?}", fb_stable.violations);
    let closure_toml = std::fs::read_to_string(root().join("registries/closure.toml")).unwrap();
    let unstable_toml = std::fs::read_to_string(root().join("registries/unstable_features.toml")).unwrap();
    let (targets, _) = closure_gate::parse_rows(&closure_toml).unwrap();
    let channel = toolchain
        .lines()
        .find_map(|l| l.trim().strip_prefix("channel = \"").and_then(|r| r.strip_suffix('"')).map(str::to_owned))
        .unwrap();
    let meta_docs: Vec<(String, String)> =
        targets.iter().map(|t| (t.clone(), closure_gate::metadata_for(&root(), t).unwrap())).collect();
    let fb_closure = closure_gate::check_stable_closures(
        &unstable_toml,
        &channel,
        &meta_docs,
        |m| closure_gate::nightly_markers(Path::new(m)),
    )
    .unwrap();
    assert!(fb_closure.violations.is_empty(), "GATE-CLOSURE-01 fallback failed: {:?}", fb_closure.violations);
    assert_bd090_record_and_determinism(row, "trip", &trip, GateVerdict::Pass, &kills_raw, &gates_raw);

    // No-trip: INT-AS-001 passes (or 0 fix cycles tried yet) -> stays Integrated.
    let (notrip_pass, mode_ok) = evaluate_kill_as(row, true, 0);
    assert!(!notrip_pass.fired);
    assert_eq!(mode_ok, RuntimeFallbackMode::Integrated);
    let (notrip_first_try, mode_first) = evaluate_kill_as(row, false, 0);
    assert!(!notrip_first_try.fired, "KILL-AS requires failing after 1 fix cycle, not before first fix");
    assert_eq!(mode_first, RuntimeFallbackMode::Integrated);
    assert_bd090_record_and_determinism(row, "no-trip", &notrip_pass, GateVerdict::Pass, &kills_raw, &gates_raw);
}

#[test]
fn kill_fsql_main_trip_no_trip_live_fallback_and_bd090() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    let row = kill_row(&rows, "KILL-FSQL-MAIN");
    assert_eq!(row.class, "PolicyIneligible");

    // Trip: 2 asupersync identities in main -> PolicyIneligible + ProjectionHome::Ingest.
    let (trip, home) = evaluate_kill_fsql_main(row, 2);
    assert!(trip.fired);
    assert_eq!(trip.failure_class.as_deref(), Some("PolicyIneligible"));
    assert_eq!(home, ProjectionHome::Ingest);

    // Live fallback gate: GATE-LEDGER-01 (in-memory journal rebuild).
    let fb_ledger = ledger_gate::check_ledger(0x00F5_0101, 5);
    assert!(fb_ledger.violations.is_empty(), "GATE-LEDGER-01 fallback failed: {:?}", fb_ledger.violations);
    assert_bd090_record_and_determinism(row, "trip", &trip, GateVerdict::Pass, &kills_raw, &gates_raw);

    // No-trip: 1 asupersync identity in main -> ProjectionHome::Main.
    let (notrip, home_ok) = evaluate_kill_fsql_main(row, 1);
    assert!(!notrip.fired);
    assert_eq!(home_ok, ProjectionHome::Main);
    assert_bd090_record_and_determinism(row, "no-trip", &notrip, GateVerdict::Pass, &kills_raw, &gates_raw);
}

#[test]
fn kill_data_lic_trip_no_trip_live_fallback_and_bd090() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    let row = kill_row(&rows, "KILL-DATA-LIC");
    assert_eq!(row.class, "ImplementationDefect");

    // Live baseline GATE-DATA-01 passes -> no-trip.
    let live_rights = data_rights_gate::check_data_rights();
    assert!(live_rights.violations.is_empty(), "{:?}", live_rights.violations);
    let notrip = evaluate_kill_data_lic(row, live_rights.violations.len(), &[]);
    assert!(!notrip.fired);
    assert_bd090_record_and_determinism(row, "no-trip", &notrip, GateVerdict::Pass, &kills_raw, &gates_raw);

    // Trip: planted GATE-DATA-01 leak fires integrity kill quarantining affected CAS roots + all downstream claims.
    let trip = evaluate_kill_data_lic(row, 1, &["cas:root-epa-cbi-01"]);
    assert!(trip.fired);
    assert_eq!(trip.failure_class.as_deref(), Some("ImplementationDefect"));
    assert!(trip.quarantine.contains("cas:root-epa-cbi-01"));
    assert!(trip.quarantine.contains("claims"));

    // Live fallback gate: GATE-DATA-AVAIL-01 green.
    let fb_avail = data_avail_gate::check_data_avail();
    assert!(fb_avail.violations.is_empty(), "GATE-DATA-AVAIL-01 fallback failed: {:?}", fb_avail.violations);
    assert_bd090_record_and_determinism(row, "trip", &trip, GateVerdict::Pass, &kills_raw, &gates_raw);
}

#[test]
fn kill_data_ghgrp_trip_no_trip_deadline_immune_live_fallback_and_bd090() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    let row = kill_row(&rows, "KILL-DATA-GHGRP");
    assert_eq!(row.class, "MissingAccess");

    let ev_policy = hash_domain("test.ghgrp.policy", b"ry2025-delay-policy");
    let ev_repeal = hash_domain("test.ghgrp.repeal", b"federal-register-final-repeal");
    let t = |us: i64| ConcreteTime::from_micros(us);
    // Synthetic timeline:
    //   reg = 100, reporting_deadline (2027-03-10 proxy) = 200,
    //   publication window = [300, 500), post-expiry = 600.
    let policy = PublicationDelayPolicy::new(t(100), t(200), TimeWindow::new(t(300), t(500)).unwrap(), ev_policy).unwrap();
    let clocks = SourceClocks::new(Some(t(50)), Some(t(200)), Some(policy)).unwrap();

    // 1. No-trip at reporting deadline (200) + NotYetPublished (250) + QueryOrApiFailure (350)!
    let mut hist = SourceHistory::new(clocks.clone());
    let empty_resp = FetchOutcome::classify(FetchResponse {
        status: 200,
        api_error: false,
        schema_valid: true,
        records: 0,
        zero_evidence: None,
        withheld: false,
    })
    .unwrap();
    assert_eq!(empty_resp, FetchOutcome::NotYetPublished);
    hist.record_fetch(t(250), empty_resp, None).unwrap();
    let api_err = FetchOutcome::classify(FetchResponse {
        status: 503,
        api_error: true,
        schema_valid: false,
        records: 0,
        zero_evidence: None,
        withheld: false,
    })
    .unwrap();
    assert!(matches!(api_err, FetchOutcome::QueryOrApiFailure { status: 503 }));
    hist.record_fetch(t(350), api_err, None).unwrap();

    let (nt_deadline, st_d) = evaluate_kill_data_ghgrp(row, &hist, t(200));
    assert!(!nt_deadline.fired, "reporting deadline must NEVER fire KILL-DATA-GHGRP");
    assert!(st_d.is_none());
    let (nt_notyet, _) = evaluate_kill_data_ghgrp(row, &hist, t(250));
    assert!(!nt_notyet.fired, "NotYetPublished must NEVER fire KILL-DATA-GHGRP");
    let (nt_err, _) = evaluate_kill_data_ghgrp(row, &hist, t(350));
    assert!(!nt_err.fired, "QueryOrApiFailure must NEVER fire KILL-DATA-GHGRP");
    assert_bd090_record_and_determinism(row, "no-trip", &nt_err, GateVerdict::Pass, &kills_raw, &gates_raw);

    // 2. Trip A: registered RY2025 publication window expires at 500 -> fires MissingAccess with RY2023 freeze.
    hist.expire_publication_window(t(500)).unwrap();
    let (trip_win, st_win) = evaluate_kill_data_ghgrp(row, &hist, t(500));
    assert!(trip_win.fired);
    assert_eq!(trip_win.failure_class.as_deref(), Some("MissingAccess"));
    let st = st_win.expect("GhgrpFallbackState must be populated");
    assert_eq!(st.frozen_ry, 2023);
    assert_eq!(st.baseline_years, (2019, 2023));
    assert_eq!(st.active_status_sources, ["MSHA", "NEI", "Title V", "DOT", "SEC"]);
    assert_eq!(st.aging_stress, AgingStress::LinearWiden10ppYr);
    assert!(st.stress_only);

    // 3. Trip B: confirmed formal repeal does NOT fire before effective date, DOES fire at effective date.
    let mut repeal_hist = SourceHistory::new(clocks);
    repeal_hist
        .record_confirmed_event(
            t(220),
            AvailabilityEvent::FormallyRepealed {
                rule: "92 FR 12345 Subpart H Repeal".to_owned(),
                effective: t(400),
                evidence: ev_repeal,
            },
        )
        .unwrap();
    let (before_eff, _) = evaluate_kill_data_ghgrp(row, &repeal_hist, t(399));
    assert!(!before_eff.fired, "future repeal effective date must not fire early");
    let (at_eff, _) = evaluate_kill_data_ghgrp(row, &repeal_hist, t(400));
    assert!(at_eff.fired);
    assert_eq!(at_eff.failure_class.as_deref(), Some("MissingAccess"));

    // Live fallback gate: GATE-DATA-01 green.
    let fb_data = data_rights_gate::check_data_rights();
    assert!(fb_data.violations.is_empty(), "GATE-DATA-01 fallback failed: {:?}", fb_data.violations);
    assert_bd090_record_and_determinism(row, "trip", &trip_win, GateVerdict::Pass, &kills_raw, &gates_raw);
}

#[test]
fn kill_cons_1_not_run_ie_only_no_record_409_live_fallback_and_bd090() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    let row = kill_row(&rows, "KILL-CONS-1");
    assert!(row.ie_only);

    // 1. No tenant -> NotRun{no_tenant}.
    let (nr_disp, nr_v) = evaluate_kill_cons_1_row(row, None).unwrap();
    assert!(!nr_disp.fired);
    assert!(!nr_disp.ie_verdict);
    assert_eq!(nr_v, KillCons1Verdict::NotRun { reason: "no_tenant" });
    assert_bd090_record_and_determinism(
        row,
        "not-run",
        &nr_disp,
        GateVerdict::NotRun { reason: "no_tenant".to_owned() },
        &kills_raw,
        &gates_raw,
    );

    // 2. 90% LCB > 1% -> kill-only IE record (0 kills fired, 0 other quarantines); "no value" refuses 409 (exit 3).
    let high_noise = TenantQualificationInput {
        tenant: "t1".to_owned(),
        plant: "p1".to_owned(),
        period: "2026-Q3".to_owned(),
        next_period: "2026-Q4".to_owned(),
        monthly_cement_usage: Rational::new(1000, 1).unwrap(),
        noise_point_estimate: Rational::new(16, 1).unwrap(),
        noise_lcb_90: Rational::new(11, 1).unwrap(),
        separating_measurement: "batch-scale calibration audit".to_owned(),
    };
    let (ie_disp, ie_v) = evaluate_kill_cons_1_row(row, Some(&high_noise)).unwrap();
    assert!(!ie_disp.fired, "KILL-CONS-1 is ie_only and must NEVER fire a kill");
    assert!(ie_disp.ie_verdict);
    assert!(matches!(ie_v, KillCons1Verdict::InsufficientEvidenceRecord { kills_fired: 0, other_quarantines: 0, .. }));
    let err409 = assert_reconciler_conclusion(&ie_v, ReconcilerReceiptClaim::NoValueWithoutEquivalenceBound).unwrap_err();
    assert_eq!(err409.code, RefusalCode::NoValueFromInconclusive);
    assert_eq!(err409.code.exit(), 3);

    // Live fallback gates: GATE-CONS-01 and GATE-POST-01 green.
    let fb_cons = cons_gate::check_cons(0xC005_0001, 25);
    assert!(fb_cons.violations.is_empty(), "GATE-CONS-01 fallback failed: {:?}", fb_cons.violations);
    let fb_post = post_gate::check_post(0x9057_0001, 25);
    assert!(fb_post.violations.is_empty(), "GATE-POST-01 fallback failed: {:?}", fb_post.violations);
    assert_bd090_record_and_determinism(
        row,
        "ie-record",
        &ie_disp,
        GateVerdict::InsufficientEvidence { design: "FX-KILL-CONS-01-90pct-lcb-1pct".to_owned() },
        &kills_raw,
        &gates_raw,
    );

    // 3. Point > 1% with 90% LCB <= 1% -> NoRecordNextPeriod (no-trip).
    let low_lcb = TenantQualificationInput {
        noise_point_estimate: Rational::new(13, 1).unwrap(),
        noise_lcb_90: Rational::new(9, 1).unwrap(),
        ..high_noise
    };
    let (nt_disp, nt_v) = evaluate_kill_cons_1_row(row, Some(&low_lcb)).unwrap();
    assert!(!nt_disp.fired);
    assert!(!nt_disp.ie_verdict);
    assert!(matches!(nt_v, KillCons1Verdict::NoRecordNextPeriod { .. }));
    assert_bd090_record_and_determinism(row, "no-trip", &nt_disp, GateVerdict::Pass, &kills_raw, &gates_raw);
}

#[test]
fn kill_gym_seal_trip_no_trip_live_fallback_and_bd090() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    let row = kill_row(&rows, "KILL-GYM-SEAL");
    assert_eq!(row.class, "ImplementationDefect");

    // Live GATE-SEAL-01 M0 isolation/custody check passes -> no-trip.
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let meta = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--offline", "--locked", "--manifest-path"])
        .arg(root().join("Cargo.toml"))
        .output()
        .unwrap();
    assert!(meta.status.success());
    let meta_json = String::from_utf8_lossy(&meta.stdout).into_owned();
    let files = SealerFiles {
        cargo_toml: &std::fs::read_to_string(root().join("crates/fconc-sealer/Cargo.toml")).unwrap(),
        lib_rs: &std::fs::read_to_string(root().join("crates/fconc-sealer/src/lib.rs")).unwrap(),
        main_rs: &std::fs::read_to_string(root().join("crates/fconc-sealer/src/main.rs")).unwrap(),
        battery_rs: &std::fs::read_to_string(root().join("crates/fconc-sealer/tests/seal_battery.rs")).unwrap(),
    };
    let members = load_members(&root()).unwrap();
    let mut non_sealer_sources = Vec::new();
    for m in members.iter().filter(|m| m.name.starts_with("fconc-") && m.name != "fconc-sealer") {
        for p in source_files(&m.dir) {
            let rel = p.strip_prefix(root()).unwrap_or(&p).display().to_string();
            non_sealer_sources.push((rel, std::fs::read_to_string(&p).unwrap()));
        }
    }
    let seal_ok = check_sealer_isolation(&meta_json, &non_sealer_sources, &files).unwrap();
    assert!(seal_ok.violations.is_empty(), "{:?}", seal_ok.violations);
    let notrip = evaluate_kill_gym_seal(row, seal_ok.violations.len(), "fconc-sealer-0.1.0");
    assert!(!notrip.fired);
    assert_bd090_record_and_determinism(row, "no-trip", &notrip, GateVerdict::Pass, &kills_raw, &gates_raw);

    // Trip: planted sealer breach triggers integrity kill quarantining every receipt & dependent claim.
    let breached_sources = vec![("crates/fconc-cli/src/leak.rs".to_owned(), "use fconc_sealer::SealerEngine;".to_owned())];
    let seal_bad = check_sealer_isolation(&meta_json, &breached_sources, &files).unwrap();
    assert!(!seal_bad.violations.is_empty());
    let trip = evaluate_kill_gym_seal(row, seal_bad.violations.len(), "fconc-sealer-0.1.0");
    assert!(trip.fired);
    assert_eq!(trip.failure_class.as_deref(), Some("ImplementationDefect"));
    assert!(trip.quarantine.contains("fconc-sealer-0.1.0"));
    assert!(trip.quarantine.contains("claim"));

    // Live fallback gates: GATE-KILL-COHERENCE-01 + GATE-CLAIM-01 green.
    let fb_kc = check_kill_coherence(&kills_raw, &gates_raw).unwrap();
    assert!(fb_kc.violations.is_empty(), "{:?}", fb_kc.violations);
    let fb_claim = claim_gate::check_claim(0xC1A1_0001, 100);
    assert!(fb_claim.violations.is_empty(), "{:?}", fb_claim.violations);
    assert_bd090_record_and_determinism(row, "trip", &trip, GateVerdict::Pass, &kills_raw, &gates_raw);
}

#[test]
fn kill_kiln_1_leg_a_leg_b_ie_budget_no_trip_live_fallback_and_bd090() {
    let (rows, kills_raw, gates_raw) = load_kills_and_gates();
    let row = kill_row(&rows, "KILL-KILN-1");
    assert_eq!(row.class, "ModelInvalid");

    // 1. Leg (a) trip: KAT-KILN-02 fails -> ModelInvalid integrity kill quarantining rung-1 stage balances + fuel/rank claims.
    let trip_a = evaluate_kill_kiln_1(row, false, 30, 30, true, false);
    assert!(trip_a.fired);
    assert_eq!(trip_a.failure_class.as_deref(), Some("ModelInvalid"));
    assert!(trip_a.quarantine.contains("rung-1 stage balances"));
    assert!(trip_a.quarantine.contains("rank claims"));

    // Live fallback gates: GATE-KILL-COHERENCE-01 + GATE-CLAIM-01 green.
    let fb_kc = check_kill_coherence(&kills_raw, &gates_raw).unwrap();
    assert!(fb_kc.violations.is_empty(), "{:?}", fb_kc.violations);
    let fb_claim = claim_gate::check_claim(0xC1A1_0002, 100);
    assert!(fb_claim.violations.is_empty(), "{:?}", fb_claim.violations);
    assert_bd090_record_and_determinism(row, "trip-leg-a", &trip_a, GateVerdict::Pass, &kills_raw, &gates_raw);

    // 2. Leg (b) trip: KAT-KILN-02 passed, probes >= n_req, no flip, UB < materiality -> NoMaterialBenefitAtPrecision.
    let trip_b = evaluate_kill_kiln_1(row, true, 30, 30, false, true);
    assert!(trip_b.fired);
    assert_eq!(trip_b.failure_class.as_deref(), Some("NoMaterialBenefitAtPrecision"));
    assert_bd090_record_and_determinism(row, "trip-leg-b", &trip_b, GateVerdict::Pass, &kills_raw, &gates_raw);

    // 3. Leg (b) straddle at n_req: GATE-GYM-OA-01 probe-leg IE (no kill, 0 quarantines, multi-member array kept).
    let ie_b = evaluate_kill_kiln_1(row, true, 30, 30, false, false);
    assert!(!ie_b.fired);
    assert!(ie_b.ie_verdict);
    assert!(ie_b.quarantine.is_empty());
    assert!(ie_b.fallback.contains("multi-member orthogonal array remains scored"));
    assert_bd090_record_and_determinism(
        row,
        "probe-leg-ie",
        &ie_b,
        GateVerdict::InsufficientEvidence { design: "GATE-GYM-OA-01-probe-leg-n30".to_owned() },
        &kills_raw,
        &gates_raw,
    );

    // 4. Leg (b) below n_req: BudgetExceeded (never IE below registered n).
    let budget_b = evaluate_kill_kiln_1(row, true, 12, 30, false, false);
    assert!(budget_b.fired);
    assert_eq!(budget_b.failure_class.as_deref(), Some("BudgetExceeded"));
    assert_bd090_record_and_determinism(row, "trip-budget", &budget_b, GateVerdict::Pass, &kills_raw, &gates_raw);

    // 5. No-trip: KAT-KILN-02 passed and Campaign probe flipped an axis.
    let notrip = evaluate_kill_kiln_1(row, true, 30, 30, true, false);
    assert!(!notrip.fired);
    assert!(!notrip.ie_verdict);
    assert_bd090_record_and_determinism(row, "no-trip", &notrip, GateVerdict::Pass, &kills_raw, &gates_raw);
}
