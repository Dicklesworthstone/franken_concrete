//! `check-snap` (GATE-SNAP-01, in part) over the committed fly ash table, and each way it must fail.

use std::path::{Path, PathBuf};

use xtask::plants_gate::run_script;
use xtask::snap_gate::{BUILDER, TABLE, TESTS, check_snap};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn failures(run: &xtask::CheckRun) -> Vec<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

#[test]
fn the_committed_ash_table_passes_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(TABLE)).unwrap();
    let rebuild = run_script(&root(), &[BUILDER, "--check"]);
    let tests = run_script(&root(), &[TESTS]);
    let run = check_snap(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);

    let written = String::from_utf8(table.clone()).unwrap();
    let planted = |old: &str, new: &str| {
        let changed = written.replacen(old, new, 1);
        assert_ne!(changed, written, "{old}");
        check_snap(&rebuild, &tests, changed.as_bytes())
    };

    // An empty cell written as a zero leaves every sum as it was; only the rebuild shows it.
    let barry = "\"landfill\":null,\"ponds\":null,\"disposed_offsite\":null,\"sold\":\"31.7\"";
    let zero = barry.replacen("null", "\"0\"", 1);
    assert_eq!(failures(&planted(barry, &zero)), ["TableNotRebuilt"]);

    // A hundred tons more sold at one plant than its state and the nation add up to.
    let run = planted(barry, &barry.replace("31.7", "31.8"));
    assert_eq!(failures(&run), ["TableNotRebuilt", "AshTotalsWrong"]);
    assert_eq!(run.violations[1].detail, "sold: plants Some(109313), states Some(109312), nation Some(109312)");

    // A second decimal, which EIA never gives, is no amount.
    let run = planted(barry, &barry.replace("31.7", "31.70"));
    assert_eq!(failures(&run), ["TableNotRebuilt", "AshRowsWrong", "AshTotalsWrong"]);
    assert!(run.violations[1].detail.contains("without full rows: [\"3\"]"), "{}", run.violations[1].detail);

    // One id written over another.
    let run = planted("\"eia_id\":\"26\"", "\"eia_id\":\"3\"");
    assert_eq!(failures(&run), ["TableNotRebuilt", "AshRowsWrong"]);
    assert!(run.violations[1].detail.contains("206 plants, 205 distinct EIA ids"), "{}", run.violations[1].detail);

    // A file that is no table at all, and a test file that ran too little.
    let run = check_snap(&rebuild, &tests, b"{}\n");
    assert_eq!(failures(&run), ["TableNotRebuilt", "AshRowsWrong", "AshTotalsWrong"]);
    let few = Ok("Ran 16 tests in 1.0s\n\nOK (skipped=3)\n".to_owned());
    assert_eq!(failures(&check_snap(&rebuild, &few, &table)), ["TestsDidNotRun"]);
}
