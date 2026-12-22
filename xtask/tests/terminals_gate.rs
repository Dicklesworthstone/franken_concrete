//! GATE-TWIN-TERM-01 over the committed terminal table, and each way it must fail.

use std::path::{Path, PathBuf};

use xtask::plants_gate::run_script;
use xtask::terminals_gate::{BUILDER, TABLE, TESTS, check_twin_term};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn failures(run: &xtask::CheckRun) -> Vec<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

#[test]
fn the_committed_table_passes_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(TABLE)).unwrap();
    let rebuild = run_script(&root(), &[BUILDER, "--check"]);
    let tests = run_script(&root(), &[TESTS]);
    let run = check_twin_term(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);

    let written = String::from_utf8(table.clone()).unwrap();
    let spoiled = |from: &str, to: &str| {
        let changed = written.replacen(from, to, 1);
        assert_ne!(changed, written, "{from}");
        check_twin_term(&rebuild, &tests, changed.as_bytes())
    };
    // One digit of one coordinate changed after the rebuild was compared.
    assert_eq!(failures(&spoiled("\"latitude\":\"33.", "\"latitude\":\"32.")), ["TableNotRebuilt"]);
    // Stockton's second record put down to the first one: one record cited twice.
    let run = spoiled("\"entry\":\"110071687504\"", "\"entry\":\"110071134296\"");
    assert_eq!(failures(&run), ["TableNotRebuilt", "TerminalRowsWrong"]);
    // A row that no longer says where in the list it is.
    let run = spoiled(
        "\"list\":\"DOT-TN\",\"entry\":\"59900255\",\"row\":\"79\"",
        "\"list\":\"DOT-TN\",\"entry\":\"59900255\",\"row\":\"\"",
    );
    assert_eq!(failures(&run), ["TableNotRebuilt", "TerminalRowsWrong"]);
    assert!(run.violations[1].detail.contains("DOT-TN:59900255"), "{}", run.violations[1].detail);
    // A state called complete, and a state without a row given a count of 0.
    for (from, to) in [
        ("{\"state\":\"AL\",\"coverage\":\"Incomplete\"", "{\"state\":\"AL\",\"coverage\":\"Complete\""),
        (
            "{\"state\":\"AK\",\"coverage\":\"Incomplete\",\"found\":null",
            "{\"state\":\"AK\",\"coverage\":\"Incomplete\",\"found\":{\"reported\":\"0\",\"closed\":\"0\"}",
        ),
    ] {
        assert_eq!(failures(&spoiled(from, to)), ["TableNotRebuilt", "CoverageOverstated"], "{to}");
    }

    let skipped = Ok("Ran 20 tests in 1.0s\n\nOK (skipped=2)\n".to_owned());
    assert_eq!(failures(&check_twin_term(&rebuild, &skipped, &table)), ["TestsDidNotRun"]);
    let broken = Err("exited Some(3)".to_owned());
    assert_eq!(failures(&check_twin_term(&broken, &broken, &table)), ["ScriptFailed", "ScriptFailed"]);
}
