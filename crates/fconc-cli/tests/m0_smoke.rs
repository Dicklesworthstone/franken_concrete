//! `BD-013` M0 deliverable (`fcb-00v.14.2`, plan §41.1): recorded smoke run of `fconc doctor`,
//! `fconc robot-docs`, and `fconc forecast lanes` through the BD-090 `fconc-core::gaterec` (`FMT-GATEREC-1`)
//! harness with byte-identical run-log recomputation (`FX-GATEREC-01`) and strict `FMT-ENV-1` decoding.

use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::{GateRecError, GateRecord, GateRun, GateVerdict, verify};
use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use fconc_wire::verbs::ALL;
use std::path::Path;
use std::process::Command;

fn run_fconc(args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(args)
        .output()
        .expect("fconc binary runs");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 stdout");
    (output.status.code().expect("exit code"), stdout)
}

fn execute_m0_smoke_record() -> (Vec<u8>, Vec<u8>) {
    let cmd = vec![
        "fconc".to_owned(),
        "doctor; robot-docs; forecast lanes".to_owned(),
    ];
    let mut run = GateRun::start("M0-SMOKE-01", "M0", &cmd, ToolchainPin::current()).expect("GateRun::start");

    // 1. `fconc doctor` (exits 4 Degraded while separate-OS-user sealer daemon is unattached, with runtime Integrated).
    let (doc_exit, doc_out) = run_fconc(&["doctor"]);
    assert!(doc_exit == 0 || doc_exit == 4, "fconc doctor unexpected exit {doc_exit}: {doc_out}");
    let doc_dec = decode_envelope(doc_out.trim()).expect("doctor envelope decodes strictly");
    assert_eq!(doc_dec.v, 1);
    assert_eq!(i32::from(doc_dec.exit), doc_exit);
    assert_eq!(doc_dec.verb, "doctor");
    let doc_json = Json::parse(doc_out.trim()).expect("doctor JSON");
    let rt = doc_json.get("data").and_then(|d| d.get("runtime")).expect("doctor data.runtime");
    assert_eq!(rt.get("state"), Some(&Json::str("Integrated")), "doctor runtime must report Integrated: {doc_out}");
    assert_eq!(rt.get("asupersync_version"), Some(&Json::str("0.7.0")));
    assert_eq!(rt.get("cx_checkpoint_ok"), Some(&Json::Bool(true)));
    let tc = doc_json.get("data").and_then(|d| d.get("toolchain")).expect("doctor data.toolchain");
    assert_eq!(tc.get("matches_pin"), Some(&Json::Bool(true)), "doctor toolchain pin must match stable 1.95.0");
    run.input("stdout:fconc-doctor", doc_out.as_bytes(), 0);
    run.step("doctor", &format!("exit={doc_exit}, FMT-ENV-1 decoded, runtime.state=Integrated (asupersync 0.7.0), toolchain_pin=true"));

    // 2. `fconc robot-docs`
    let (rd_exit, rd_out) = run_fconc(&["robot-docs"]);
    assert_eq!(rd_exit, 0, "fconc robot-docs failed: {rd_out}");
    let rd_dec = decode_envelope(rd_out.trim()).expect("robot-docs envelope decodes strictly");
    assert_eq!(rd_dec.v, 1);
    assert_eq!(rd_dec.exit, 0);
    assert_eq!(rd_dec.verb, "robot-docs");
    let rd_json = Json::parse(rd_out.trim()).expect("robot-docs JSON");
    let verbs = match rd_json.get("data").and_then(|d| d.get("registry")).and_then(|r| r.get("verbs")) {
        Some(Json::Arr(items)) => items,
        other => panic!("robot-docs missing data.registry.verbs array: {other:?}"),
    };
    assert_eq!(verbs.len(), ALL.len(), "robot-docs verb count must match compiled fconc_wire::verbs::ALL");
    run.input("stdout:fconc-robot-docs", rd_out.as_bytes(), 0);
    run.step("robot-docs", &format!("exit=0, FMT-ENV-1 decoded, verbs={}", verbs.len()));

    // 3. `fconc forecast lanes`
    let (fl_exit, fl_out) = run_fconc(&["forecast", "lanes"]);
    assert_eq!(fl_exit, 0, "fconc forecast lanes failed: {fl_out}");
    let fl_dec = decode_envelope(fl_out.trim()).expect("forecast lanes envelope decodes strictly");
    assert_eq!(fl_dec.v, 1);
    assert_eq!(fl_dec.exit, 0);
    assert_eq!(fl_dec.verb, "forecast lanes");
    let fl_json = Json::parse(fl_out.trim()).expect("forecast lanes JSON");
    let lanes = match fl_json.get("data").and_then(|d| d.get("lanes")) {
        Some(Json::Arr(items)) => items,
        other => panic!("forecast lanes missing data.lanes array: {other:?}"),
    };
    for (lane_id, want_role) in [
        ("RL-CON-01", "primary"),
        ("RL-CON-02", "primary"),
        ("RL-CON-03", "primary"),
        ("RL-CON-08", "activity_covariate"),
    ] {
        let entry = lanes
            .iter()
            .find(|item| item.get("lane") == Some(&Json::str(lane_id)))
            .unwrap_or_else(|| panic!("forecast lanes data.lanes missing {lane_id}"));
        assert_eq!(entry.get("role"), Some(&Json::str(want_role)), "unexpected role for {lane_id}: {entry:?}");
    }
    run.input("stdout:fconc-forecast-lanes", fl_out.as_bytes(), 0);
    run.step("forecast-lanes", &format!("exit=0, FMT-ENV-1 decoded, {} structured lanes verified (RL-CON-01..03 primary, RL-CON-08 covariate)", lanes.len()));

    run.arith(
        "m0_smoke",
        &format!(
            "3/3 M0 deliverable commands passed (doctor, robot-docs [{} verbs], forecast lanes [RL-CON-01..03,08]); 0 exit-1; 3/3 strict FMT-ENV-1 decoded",
            verbs.len()
        ),
    );
    let finished = run.finish(GateVerdict::Pass).expect("GateRun::finish");
    (finished.record_bytes, finished.log)
}

#[test]
fn bd_013_m0_smoke_run_records_and_recomputes_deterministically() {
    let (rec1, log1) = execute_m0_smoke_record();
    let (rec2, log2) = execute_m0_smoke_record();
    assert_eq!(rec1, rec2, "M0 smoke FMT-GATEREC-1 record must be deterministic across consecutive runs");
    assert_eq!(log1, log2, "M0 smoke JSON-lines run log must be deterministic across consecutive runs");

    let rebuilt = GateRecord::from_run_log(&log1).expect("recompute from run log");
    assert_eq!(rebuilt.encode(), rec1, "record must recompute byte-identically from run log (FX-GATEREC-01)");
    verify(&rec1, &log1).expect("verify record against run log");

    // Planted tamper checks: edited record or edited log must fail verification.
    let forged_rec = String::from_utf8(rec1.clone())
        .unwrap()
        .replacen("{\"kind\":\"Pass\"}", "{\"kind\":\"Fail\"}", 1)
        .into_bytes();
    assert_ne!(forged_rec, rec1);
    assert!(matches!(verify(&forged_rec, &log1), Err(GateRecError::RecordMismatch { .. })));

    let forged_log = String::from_utf8(log1.clone())
        .unwrap()
        .replacen("runtime.state=Integrated", "runtime.state=Forged", 1)
        .into_bytes();
    assert_ne!(forged_log, log1);
    assert!(matches!(verify(&rec1, &forged_log), Err(GateRecError::LogDigestMismatch { .. })));

    // Optional artifact write hook when FCONC_WRITE_M0_SMOKE_DIR is explicitly set by operator/CI.
    if let Ok(dir) = std::env::var("FCONC_WRITE_M0_SMOKE_DIR") {
        let dir_path = Path::new(&dir);
        std::fs::create_dir_all(dir_path).expect("create smoke record dir");
        std::fs::write(dir_path.join("M0-SMOKE-01__M0__smoke.gaterec.json"), &rec1).expect("write gaterec");
        std::fs::write(dir_path.join("M0-SMOKE-01__M0__smoke.runlog.jsonl"), &log1).expect("write runlog");
    }
}
