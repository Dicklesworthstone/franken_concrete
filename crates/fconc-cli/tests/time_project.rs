//! End-to-end CLI tests for `fconc time project` (`GATE-TZ-01` AC4, plan §8.10–§8.11).

use fconc_core::gaterec::json::Json;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_fconc")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

fn run_time_project(input_path: &std::path::Path) -> (i32, Json) {
    let out = Command::new(bin())
        .args(["time", "project", "--input"])
        .arg(input_path)
        .output()
        .expect("spawn fconc");
    let code = out.status.code().unwrap_or(-1);
    assert_ne!(code, 1, "CLI must never exit 1");
    let stdout = String::from_utf8(out.stdout).expect("UTF-8 stdout");
    let decoded = fconc_wire::decode::decode_envelope(&stdout)
        .unwrap_or_else(|e| panic!("strict FMT-ENV-1 decode failed: {e}\n{stdout}"));
    assert_eq!(i32::from(decoded.exit), code, "envelope exit must match process exit");
    let parsed = Json::parse(&stdout).unwrap_or_else(|e| panic!("invalid JSON stdout: {e}\n{stdout}"));
    (code, parsed)
}

fn json_str(v: &Json) -> Option<&str> {
    match v {
        Json::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

#[test]
fn fconc_time_project_golden_round_trip_and_refusals() {
    let fixture_path = repo_root().join("fixtures/time/chicago_dst_projection.json");
    let fixture_raw = std::fs::read_to_string(&fixture_path).unwrap();

    // 1. Golden civil_to_utc fold fixture (2026-11-01 01:30 America/Chicago under Earlier -> CDT UTC-5 = 1793514600000000).
    let (code, env) = run_time_project(&fixture_path);
    assert_eq!(code, 0, "{env:?}");
    let data = env.get("data").unwrap();
    assert_eq!(json_str(data.get("utc_us").unwrap()), Some("1793514600000000"));
    assert_eq!(json_str(data.get("offset_seconds").unwrap()), Some("-18000"));
    assert_eq!(json_str(data.get("civil_date").unwrap()), Some("2026-11-01"));
    assert_eq!(json_str(data.get("civil_month").unwrap()), Some("2026-11"));
    assert_eq!(json_str(data.get("tzdb_version").unwrap()), Some("fixture-us-rules-from-2007"));
    assert_eq!(json_str(data.get("zone").unwrap()), Some("America/Chicago"));
    let table_digest = json_str(data.get("table_digest").unwrap()).unwrap().to_owned();
    assert_eq!(table_digest.len(), 64);

    let tmp_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("time-project-{}", std::process::id()));
    std::fs::create_dir_all(&tmp_dir).unwrap();

    // 2. Round-trip back via utc_to_civil from 1793514600000000 -> identical local reading and table_digest.
    let utc_input = r#"{
      "schema": "fconc.time.project.v1",
      "site_namespace": "11",
      "zone": "America/Chicago",
      "tzdb": "fixture-us-rules-from-2007",
      "support_start_us": "1767225600000000",
      "support_end_us": "1798761600000000",
      "initial_offset_s": "-21600",
      "fold_rule": "earlier",
      "gap_rule": "refuse",
      "transitions": [
        { "at_us": "1772956800000000", "offset_after_s": "-18000" },
        { "at_us": "1793516400000000", "offset_after_s": "-21600" }
      ],
      "mode": "utc_to_civil",
      "utc_us": "1793514600000000"
    }"#;
    let p_utc = tmp_dir.join("utc_to_civil.json");
    std::fs::write(&p_utc, utc_input).unwrap();
    let (code_u, env_u) = run_time_project(&p_utc);
    assert_eq!(code_u, 0, "{env_u:?}");
    let du = env_u.get("data").unwrap();
    assert_eq!(json_str(du.get("civil_date").unwrap()), Some("2026-11-01"));
    assert_eq!(json_str(du.get("offset_seconds").unwrap()), Some("-18000"));
    assert_eq!(json_str(du.get("table_digest").unwrap()), Some(table_digest.as_str()));
    assert_eq!(json_str(du.get("local").unwrap().get("hour").unwrap()), Some("1"));
    assert_eq!(json_str(du.get("local").unwrap().get("minute").unwrap()), Some("30"));

    // 3. Spring-forward gap (2026-03-08 02:30 under gap_rule="refuse") refuses FCONC-REF-238 (exit 3).
    let gap_json = fixture_raw
        .replace("\"month\": \"11\"", "\"month\": \"3\"")
        .replace("\"day\": \"1\"", "\"day\": \"8\"")
        .replace("\"hour\": \"1\"", "\"hour\": \"2\"");
    let p_gap = tmp_dir.join("gap.json");
    std::fs::write(&p_gap, gap_json).unwrap();
    let (code_g, env_g) = run_time_project(&p_gap);
    assert_eq!(code_g, 3, "{env_g:?}");
    assert_eq!(json_str(env_g.get("refusal").unwrap().get("code").unwrap()), Some("FCONC-REF-238"));

    // 4. Ambiguous fall-back fold under require_source_offset with null offset refuses FCONC-REF-238 (exit 3).
    let amb_json = fixture_raw.replace("\"fold_rule\": \"earlier\"", "\"fold_rule\": \"require_source_offset\"");
    let p_amb = tmp_dir.join("ambiguous.json");
    std::fs::write(&p_amb, amb_json).unwrap();
    let (code_a, env_a) = run_time_project(&p_amb);
    assert_eq!(code_a, 3, "{env_a:?}");
    assert_eq!(json_str(env_a.get("refusal").unwrap().get("code").unwrap()), Some("FCONC-REF-238"));

    // 5. Empty tzdb pin refuses FCONC-REF-237 (exit 3).
    let unpinned_json = fixture_raw.replace("\"tzdb\": \"fixture-us-rules-from-2007\"", "\"tzdb\": \"\"");
    let p_unpin = tmp_dir.join("unpinned.json");
    std::fs::write(&p_unpin, unpinned_json).unwrap();
    let (code_p, env_p) = run_time_project(&p_unpin);
    assert_eq!(code_p, 3, "{env_p:?}");
    assert_eq!(json_str(env_p.get("refusal").unwrap().get("code").unwrap()), Some("FCONC-REF-237"));

    // 6. Exact integer sent as JSON number refuses FCONC-REF-175 (exit 3).
    let num_json = fixture_raw.replace("\"support_start_us\": \"1767225600000000\"", "\"support_start_us\": 1767225600000000");
    let p_num = tmp_dir.join("json_num.json");
    std::fs::write(&p_num, num_json).unwrap();
    let (code_n, env_n) = run_time_project(&p_num);
    assert_eq!(code_n, 3, "{env_n:?}");
    assert_eq!(json_str(env_n.get("refusal").unwrap().get("code").unwrap()), Some("FCONC-REF-175"));

    // 7. Duplicate JSON key refuses FCONC-REF-175 (exit 3).
    let dup_json = fixture_raw.replace("\"zone\": \"America/Chicago\",", "\"zone\": \"America/Chicago\", \"zone\": \"UTC\",");
    let p_dup = tmp_dir.join("dup_key.json");
    std::fs::write(&p_dup, dup_json).unwrap();
    let (code_d, env_d) = run_time_project(&p_dup);
    assert_eq!(code_d, 3, "{env_d:?}");
    assert_eq!(json_str(env_d.get("refusal").unwrap().get("code").unwrap()), Some("FCONC-REF-175"));

    // 8. Unknown top-level field (e.g. typo `stated_offset` instead of `stated_offset_s`) fails usage (exit 2).
    let typo_json = fixture_raw.replace("\"stated_offset_s\": null", "\"stated_offset\": \"-21600\"");
    let p_typo = tmp_dir.join("typo.json");
    std::fs::write(&p_typo, typo_json).unwrap();
    let (code_t, _env_t) = run_time_project(&p_typo);
    assert_eq!(code_t, 2);

    // 9. Zero site_namespace fails usage (exit 2); negative refuses 175 (exit 3); u64 overflow refuses 172 (exit 3).
    let zero_ns = fixture_raw.replace("\"site_namespace\": \"11\"", "\"site_namespace\": \"0\"");
    let p_zero = tmp_dir.join("zero_ns.json");
    std::fs::write(&p_zero, zero_ns).unwrap();
    assert_eq!(run_time_project(&p_zero).0, 2);

    let neg_ns = fixture_raw.replace("\"site_namespace\": \"11\"", "\"site_namespace\": \"-1\"");
    let p_neg = tmp_dir.join("neg_ns.json");
    std::fs::write(&p_neg, neg_ns).unwrap();
    let (code_neg, env_neg) = run_time_project(&p_neg);
    assert_eq!(code_neg, 3, "{env_neg:?}");
    assert_eq!(json_str(env_neg.get("refusal").unwrap().get("code").unwrap()), Some("FCONC-REF-175"));

    let ovf_ns = fixture_raw.replace("\"site_namespace\": \"11\"", "\"site_namespace\": \"999999999999999999999\"");
    let p_ovf = tmp_dir.join("ovf_ns.json");
    std::fs::write(&p_ovf, ovf_ns).unwrap();
    let (code_ovf, env_ovf) = run_time_project(&p_ovf);
    assert_eq!(code_ovf, 3, "{env_ovf:?}");
    assert_eq!(json_str(env_ovf.get("refusal").unwrap().get("code").unwrap()), Some("FCONC-REF-172"));
}
