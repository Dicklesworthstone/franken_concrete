//! The repository's Python tools, run by `cargo test --workspace` (the DSR required check; plan ADR-SUB-13). Before
//! this file they ran only in `.github/workflows/`, which the plan does not use as a check.

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn run(args: &[&str]) -> String {
    let out = Command::new("python3").args(args).current_dir(root()).output().expect("python3 starts");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "python3 {args:?} exited {:?}\n{text}", out.status.code());
    text
}

/// `tools/week1`'s unit tests pass offline, and discovery finds at least the 131 tests these sixteen files hold,
/// so an emptied directory cannot pass. They cover the capture and its offline verification; the BLS, MIS, C30,
/// StatCan and MSHA pre-ledgers; the verified export, the lane inventory and the PPI request replay; the
/// forecast-size rehearsal and the Day-1 TestSpecs; the RFC 3161 witness; GATE-ANCHOR-01's planted backdates;
/// GATE-FCST-01's receipt; and GATE-REG-06's reading of Notice 2026-50. The MSHA rebuild test skips where the local
/// ProdQ capture is absent.
#[test]
fn week1_tool_unit_tests_pass() {
    let text = run(&["-I", "-S", "-m", "unittest", "discover", "-s", "tools/week1", "-t", "tools/week1", "-p", "test_*.py"]);
    let ran: usize = text
        .lines()
        .find_map(|l| l.strip_prefix("Ran ").and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse().ok()))
        .expect("unittest prints how many tests ran");
    assert!(ran >= 131, "{ran} tests ran\n{text}");
}

/// `registries/verbs.toml` and the generated `crates/fconc-wire/src/verbs.rs` agree (`tools/gen_verbs.py --check`).
#[test]
fn generated_verbs_match_the_registry() {
    run(&["-I", "tools/gen_verbs.py", "--check"]);
}

/// The committed public forecast tape replays from its captured BLS bytes (`preledger.py verify`). The history that
/// `archive/forecasts/request.toml` pins (`prior_tape_sha256`) is a whole-line prefix of the tape, so a later
/// recording may append rows but not rewrite them. A copy with one changed field refuses 222 (exit 8), and no
/// prefix of it hashes to the pin.
#[test]
fn committed_forecast_tape_replays_and_keeps_its_pinned_history() {
    const TAPE: &str = "archive/forecasts/rl-con-03.jsonl";
    let text = run(&["-I", "tools/week1/preledger.py", "verify", TAPE]);
    assert!(text.contains("\"verified_rows\": "), "{text}");
    let request = std::fs::read_to_string(root().join("archive/forecasts/request.toml")).unwrap();
    let pin = request
        .lines()
        .find_map(|l| l.strip_prefix("prior_tape_sha256 = \"")?.strip_suffix('"'))
        .expect("request.toml pins prior_tape_sha256")
        .to_owned();
    let keeps_pin = |bytes: &[u8]| {
        (1..=bytes.len())
            .filter(|&e| bytes[e - 1] == b'\n')
            .any(|e| xtask::lifts::hex(&xtask::sha256::sha256(&bytes[..e])) == pin)
    };
    let bytes = std::fs::read(root().join(TAPE)).unwrap();
    assert!(keeps_pin(&bytes), "no whole-line prefix of {TAPE} hashes to the pinned {pin}");

    let tampered = String::from_utf8(bytes).unwrap().replacen("week1-bls-script", "week1-bls-scriqt", 1);
    let copy = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("rl-con-03-tampered.jsonl");
    std::fs::write(&copy, &tampered).unwrap();
    let out = Command::new("python3")
        .args(["-I", "tools/week1/preledger.py", "verify"])
        .arg(&copy)
        .current_dir(root())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(8), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid pre-ledger row 1"));
    assert!(!keeps_pin(tampered.as_bytes()));
}
