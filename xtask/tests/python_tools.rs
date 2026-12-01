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

/// `tools/week1`'s unit tests (BLS capture, the public pre-ledger, the forecast-size rehearsal) pass offline, and
/// discovery finds at least the 14 tests these three files hold, so an emptied directory cannot pass.
#[test]
fn week1_tool_unit_tests_pass() {
    let text = run(&["-I", "-S", "-m", "unittest", "discover", "-s", "tools/week1", "-t", "tools/week1", "-p", "test_*.py"]);
    let ran: usize = text
        .lines()
        .find_map(|l| l.strip_prefix("Ran ").and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse().ok()))
        .expect("unittest prints how many tests ran");
    assert!(ran >= 14, "{ran} tests ran\n{text}");
}

/// `registries/verbs.toml` and the generated `crates/fconc-wire/src/verbs.rs` agree (`tools/gen_verbs.py --check`).
#[test]
fn generated_verbs_match_the_registry() {
    run(&["-I", "tools/gen_verbs.py", "--check"]);
}
