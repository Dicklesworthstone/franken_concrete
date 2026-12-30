//! GATE-TWIN-HEAT-01 and GATE-TWIN-KILN-01 over the kept solutions, and each way they must fail.

use std::path::{Path, PathBuf};

use xtask::fsim_gate::{BUILDER, INPUTS, OUTCOMES, TESTS, check_twin_heat, check_twin_kiln};
use xtask::plants_gate::run_script;

type Files = Vec<(String, Vec<u8>)>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn files() -> Files {
    INPUTS.iter().map(|path| (format!("repo:{path}"), std::fs::read(root().join(path)).unwrap())).collect()
}

fn failures(run: &xtask::CheckRun) -> Vec<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

/// The files with the first `from` in `path` replaced, which must be there.
fn altered(files: &Files, path: &str, from: &str, to: &str) -> Files {
    let mut changed = files.clone();
    let (_, bytes) = changed.iter_mut().find(|(name, _)| name.ends_with(path)).unwrap();
    let written = String::from_utf8(bytes.clone()).unwrap();
    let other = written.replacen(from, to, 1);
    assert_ne!(other, written, "{from} is in {path}");
    *bytes = other.into_bytes();
    changed
}

#[test]
fn the_kept_solutions_pass_and_every_planted_failure_is_named() {
    let files = files();
    let (rebuild, tests) = (run_script(&root(), &[BUILDER, "--check"]), run_script(&root(), &[TESTS]));
    let (heat, kiln) = (
        |files: &Files| check_twin_heat(&rebuild, &tests, files),
        |files: &Files| check_twin_kiln(&rebuild, &tests, files),
    );
    for run in [heat(&files), kiln(&files)] {
        assert!(run.violations.is_empty(), "{:?}", run.violations);
        assert_eq!(run.exit(), 0);
        // A run log with one name twice is refused, and the gate then leaves no record.
        let names: std::collections::BTreeSet<_> = run.arith.iter().map(|(name, _)| name).collect();
        assert_eq!(names.len(), run.arith.len(), "{:?}", run.arith);
    }

    // A test of the worker that failed stops both gates, and one that never ran stops the gate that rests on it.
    let failed = altered(&files, OUTCOMES, "heat_in_is_heat_out ok", "heat_in_is_heat_out FAILED");
    assert_eq!(failures(&heat(&failed)), ["WorkerTestFailed"]);
    assert_eq!(failures(&kiln(&failed)), ["WorkerTestFailed"]);
    let renamed = altered(&files, OUTCOMES, "two_streams_match_the_textbook", "two_streams_match_a_guess");
    assert!(heat(&renamed).violations.is_empty());
    let run = kiln(&renamed);
    assert_eq!(failures(&run), ["WorkerTestFailed"]);
    assert!(run.violations[0].detail.contains("not there: [\"two_streams_match_the_textbook_in_both_directions\"]"));

    // A column that loses heat nobody counted, and a thermometer whose solution is another one's.
    let column = "archive/twin/fsim/austin-column-8.json";
    let lost = altered(&files, column, "\"lost_to_air\":\"5605", "\"lost_to_air\":\"5606");
    assert_eq!(failures(&heat(&lost)), ["HeatDoesNotAddUp"]);
    let elsewhere = altered(&files, column, "\"temperature_c\":\"17.78 17.78", "\"temperature_c\":\"17.78 47.78");
    assert_eq!(failures(&heat(&elsewhere)), ["FarFromTheNumpyModel"]);
    let shorter = altered(&files, column, "\"temperature_c\":\"17.78 17.78", "\"temperature_c\":\"17.78");
    assert_eq!(failures(&heat(&shorter)), ["FarFromTheNumpyModel"]);

    // A kiln that makes heat, one whose clinker stays too long, and one whose slope was read as another.
    let solution = "archive/twin/fsim/kiln-mugher-solid.json";
    let made = altered(&files, solution, "\"clinker\":\"1394", "\"clinker\":\"1397");
    assert_eq!(failures(&kiln(&made)), ["HeatDoesNotAddUp"]);
    let slow = altered(&files, solution, "\"residence_min\":\"24.2", "\"residence_min\":\"25.2");
    assert_eq!(failures(&kiln(&slow)), ["ResidenceTimeWrong"]);
    let steep = altered(&files, "workers/fsim/cases/kiln-mugher.json", "\"3.5\"", "\"4.5\"");
    assert_eq!(failures(&kiln(&steep)), ["ResidenceTimeWrong"]);

    // Files that are not there prove nothing.
    let gone = failures(&heat(&Vec::new())).join(" ");
    for name in ["TableNotRebuilt", "WorkerTestFailed", "HeatDoesNotAddUp", "ThermometerMissing"] {
        assert!(gone.contains(name), "{name}: {gone}");
    }
    let gone = failures(&kiln(&Vec::new())).join(" ");
    for name in ["TableNotRebuilt", "WorkerTestFailed", "HeatDoesNotAddUp", "ResidenceTimeWrong", "ShellErrorMissing"] {
        assert!(gone.contains(name), "{name}: {gone}");
    }
}

#[test]
fn a_script_that_fails_or_skips_its_tests_fails_both_gates() {
    let files = files();
    let rebuild = run_script(&root(), &[BUILDER, "--check"]);
    let fewer = Ok("Ran 19 tests in 1.0s\n\nOK\n".to_owned());
    let broken = Err("exited Some(3)".to_owned());
    for check in [check_twin_heat, check_twin_kiln] {
        assert_eq!(failures(&check(&rebuild, &fewer, &files)), ["TestsDidNotRun"]);
        assert_eq!(failures(&check(&broken, &broken, &files)), ["ScriptFailed", "ScriptFailed"]);
    }
}
