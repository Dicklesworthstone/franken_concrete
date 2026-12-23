//! GATE-TWIN-HAUL-01 over the committed haul table, and each way it must fail.

use std::path::{Path, PathBuf};

use xtask::haul_gate::{BUILDER, TABLE, TESTS, check_twin_haul};
use xtask::plants_gate::run_script;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn failures(run: &xtask::CheckRun) -> Vec<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

/// The table with the first `from` replaced, which must be there.
fn altered(table: &[u8], from: &str, to: &str) -> Vec<u8> {
    let written = String::from_utf8(table.to_vec()).unwrap();
    let changed = written.replacen(from, to, 1);
    assert_ne!(changed, written);
    changed.into_bytes()
}

#[test]
fn the_committed_table_passes_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(TABLE)).unwrap();
    let rebuild = run_script(&root(), &[BUILDER, "--check"]);
    let tests = run_script(&root(), &[TESTS]);
    let run = check_twin_haul(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);

    // A least haul that is too high, and a value that is too high.
    for (from, to) in [("\"haul_tm\":\"8", "\"haul_tm\":\"9"), ("\"value_m\":\"0\"", "\"value_m\":\"1\"")] {
        let run = check_twin_haul(&rebuild, &tests, &altered(&table, from, to));
        assert_eq!(failures(&run), ["TableNotRebuilt", "LeastHaulDiffers"], "{to}");
    }
    // Places that take more than is shipped, and a table that is cut off.
    let run = check_twin_haul(&rebuild, &tests, &altered(&table, "[\"AL\",\"Autauga\",\"", "[\"AL\",\"Autauga\",\"1"));
    assert_eq!(failures(&run), ["TableNotRebuilt", "LeastHaulDiffers"]);
    assert!(run.violations[1].detail.contains("proves no plan"), "{}", run.violations[1].detail);
    let run = check_twin_haul(&rebuild, &tests, &table[..table.len() / 2]);
    assert_eq!(failures(&run), ["TableNotRebuilt", "LeastHaulDiffers"]);

    let fewer = Ok("Ran 19 tests in 1.0s\n\nOK\n".to_owned());
    assert_eq!(failures(&check_twin_haul(&rebuild, &fewer, &table)), ["TestsDidNotRun"]);
    let broken = Err("exited Some(3)".to_owned());
    assert_eq!(failures(&check_twin_haul(&broken, &broken, &table)), ["ScriptFailed", "ScriptFailed"]);
}
