//! Public dispatch reservation replay and its refusal boundary.
use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(path: &Path, expected: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .args(["dispatch", "reservations", "--input"])
        .arg(path)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(expected), "{}", String::from_utf8_lossy(&out.stdout));
    Json::parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap()
}

#[test]
fn confirmed_pour_retains_slots_and_expired_option_frees_the_adjacent_window() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dispatch/reservations.json");
    let result = run(&fixture, 0);
    let data = result.get("data").unwrap();
    assert_eq!(data.get("applied_events"), Some(&Json::str("4")));
    assert_eq!(data.get("duplicate_events"), Some(&Json::str("1")));
    let Json::Arr(states) = data.get("allocations").unwrap() else { panic!("allocations") };
    assert_eq!(states.len(), 2);
    assert_eq!(states[0].get("status"), Some(&Json::str("Ordered")));
    assert_eq!(states[1].get("status"), Some(&Json::str("Expired")));
    let Json::Arr(queries) = data.get("availability").unwrap() else { panic!("availability") };
    assert_eq!(queries.len(), 3);
    for (q, n) in queries.iter().zip(["1", "0", "4"]) {
        assert_eq!(q.get("available_slots"), Some(&Json::str(n)));
    }
    let raw = std::fs::read_to_string(fixture).unwrap();
    let invalid = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dispatch-conversion-at-expiry.json");
    std::fs::write(&invalid, raw.replace("\"at_us\": \"8\"", "\"at_us\": \"10\"")).unwrap();
    let refused = run(&invalid, 3);
    assert!(refused.get("refusal").unwrap().encode().contains("866"));
}
