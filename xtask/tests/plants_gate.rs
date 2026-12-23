//! GATE-TWIN-TABLE-01 over the committed plant table, and each way it must fail.

use std::path::{Path, PathBuf};

use xtask::plants_gate::{BUILDER, TABLE, TESTS, check_twin_table, run_script};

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
    let run = check_twin_table(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);

    // One digit of one coordinate changed in the committed file, after the rebuild was compared.
    let written = String::from_utf8(table.clone()).unwrap();
    let moved = written.replacen("\"latitude\":\"33.", "\"latitude\":\"32.", 1);
    assert_ne!(moved, written);
    assert_eq!(failures(&check_twin_table(&rebuild, &tests, moved.as_bytes())), ["TableNotRebuilt"]);

    // One id written over another. The row count alone would not show it.
    let doubled = written.replacen("\"msha_id\":\"2300188\"", "\"msha_id\":\"2300134\"", 1);
    let run = check_twin_table(&rebuild, &tests, doubled.as_bytes());
    assert_eq!(failures(&run), ["TableNotRebuilt", "PlantRowsWrong"]);
    assert!(run.violations[1].detail.contains("99 rows by MSHA code, 98 distinct"), "{}", run.violations[1].detail);
    assert!(run.violations[1].detail.contains("missing: [\"2300188\"]"), "{}", run.violations[1].detail);

    // USGS counting a sixth plant in Missouri, which this table would then lack.
    let lost =
        written.replacen("\"usgs_plants\":\"5\",\"usgs_kilns\":\"5\"", "\"usgs_plants\":\"6\",\"usgs_kilns\":\"5\"", 1);
    let run = check_twin_table(&rebuild, &tests, lost.as_bytes());
    assert_eq!(failures(&run), ["TableNotRebuilt", "UsgsCountMissed"]);
    assert!(run.violations[1].detail.contains("(\"Missouri\", 1)"), "{}", run.violations[1].detail);

    // A test file that runs nothing exits 0 too.
    for empty in ["Ran 0 tests in 0.000s\n\nOK\n", "Ran 40 tests in 1.0s\n\nOK (skipped=3)\n", ""] {
        let run = check_twin_table(&rebuild, &Ok(empty.to_owned()), &table);
        assert_eq!(failures(&run), ["TestsDidNotRun"], "{empty:?}");
    }
    let broken = Err("exited Some(3)".to_owned());
    assert_eq!(failures(&check_twin_table(&broken, &broken, &table)), ["ScriptFailed", "ScriptFailed"]);
}

#[test]
fn a_script_that_refuses_is_an_error_with_its_last_line() {
    let error = run_script(&root(), &[BUILDER, "--check", "--no-such-option"]).unwrap_err();
    assert!(error.contains("unrecognized arguments"), "{error}");
}
