//! GATE-TWIN-RMX-01 over the committed list of ready-mix places, and each way it must fail.

use std::path::{Path, PathBuf};

use xtask::plants_gate::run_script;
use xtask::readymix_gate::{BUILDER, TABLE, TESTS, check_twin_rmx};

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
fn the_committed_list_passes_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(TABLE)).unwrap();
    let rebuild = run_script(&root(), &[BUILDER, "--check"]);
    let tests = run_script(&root(), &[TESTS]);
    let run = check_twin_rmx(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);

    // A place that changed its state, one in Europe, one without a sign of life, and one of EPA's sites twice.
    let places = String::from_utf8(table.clone()).unwrap();
    let last = |line: &str| line.trim_end_matches(',').rsplit('"').nth(1).unwrap().to_owned();
    let mut lines = places.lines().filter(|line| line.starts_with("[\"AL\""));
    let (first, second) = (last(lines.next().unwrap()), last(lines.next().unwrap()));
    let planted = [
        ("\n[\"AL\",", "\n[\"AK\",".to_owned()),
        (",\"-8", ",\"8".to_owned()),
        (",\"water\",[", ",\"\",[".to_owned()),
        (second.as_str(), first),
    ];
    for (from, to) in planted {
        let run = check_twin_rmx(&rebuild, &tests, &altered(&table, from, &to));
        assert_eq!(failures(&run), ["TableNotRebuilt", "ReadymixPlacesWrong"], "{to}");
    }
    let run = check_twin_rmx(&rebuild, &tests, &table[..table.len() / 2]);
    assert_eq!(failures(&run), ["TableNotRebuilt", "ReadymixPlacesWrong"]);

    let fewer = Ok("Ran 14 tests in 1.0s\n\nOK (skipped=1)\n".to_owned());
    assert_eq!(failures(&check_twin_rmx(&rebuild, &fewer, &table)), ["TestsDidNotRun"]);
    let broken = Err("exited Some(3)".to_owned());
    assert_eq!(failures(&check_twin_rmx(&broken, &broken, &table)), ["ScriptFailed", "ScriptFailed"]);
}
