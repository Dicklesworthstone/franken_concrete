//! GATE-TAPE-SETTLE-01 over the recorded settlements, and each way it must fail.

use std::path::Path;

use xtask::plants_gate::run_script;
use xtask::settle_gate::{LOGS, SCRIPT, TESTS, check_tape_settle};

fn failures(run: &xtask::CheckRun) -> Vec<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

#[test]
fn the_recorded_settlements_pass_and_every_planted_failure_is_named() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut logs: Vec<(String, usize)> = std::fs::read_dir(root.join(LOGS))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| {
            let rows = std::fs::read_to_string(&path).unwrap().lines().count();
            (path.file_stem().unwrap().to_string_lossy().into_owned(), rows)
        })
        .collect();
    logs.sort();
    let (verify, tests) = (run_script(root, &[SCRIPT, "verify"]), run_script(root, &[TESTS]));
    let run = check_tape_settle(&verify, &tests, &logs);
    assert!(run.violations.is_empty(), "{:?}", run.violations);

    // A row that the script did not recompute, a tape it never opened, and no settlement at all.
    let mut more = logs.clone();
    more[0].1 += 1;
    assert_eq!(failures(&check_tape_settle(&verify, &tests, &more)), ["RowsNotRecomputed"]);
    let unknown = [("rl-con-99".to_owned(), 1)];
    assert_eq!(failures(&check_tape_settle(&verify, &tests, &unknown)), ["RowsNotRecomputed"]);
    assert_eq!(failures(&check_tape_settle(&verify, &tests, &[])), ["RowsNotRecomputed"]);

    // A test file that ran nothing, or skipped a test, exits 0 too.
    for empty in ["Ran 0 tests in 0.000s\n\nOK\n", "Ran 20 tests in 1.0s\n\nOK (skipped=1)\n", ""] {
        assert_eq!(failures(&check_tape_settle(&verify, &Ok(empty.to_owned()), &logs)), ["TestsDidNotRun"]);
    }
    let broken = Err("exited Some(1)".to_owned());
    assert_eq!(failures(&check_tape_settle(&broken, &broken, &logs)), ["ScriptFailed", "ScriptFailed"]);
}
