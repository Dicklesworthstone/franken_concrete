//! GATE-TAPE-OPS-01 over the committed archive at a fixed clock, and each way it must fail.

use std::path::{Path, PathBuf};

use xtask::anchor_gate::registration_tapes;
use xtask::tape_gate::{FIXTURE_ACT, FIXTURE_CLOCKS, MISSES, check_tape_ops, run_script};

type Output = Result<String, String>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// The script's real output just after the first miss was recorded, and at the two fixture clocks.
fn real() -> (Output, [Output; 2], Vec<String>) {
    let at = |now: &str| run_script(&root(), Some(now));
    let tapes = registration_tapes(&root().join("archive/forecasts")).unwrap();
    (at("2026-12-23T00:00:00Z"), FIXTURE_CLOCKS.map(at), tapes)
}

fn failures(run: &xtask::CheckRun) -> Vec<(&str, &str)> {
    run.violations.iter().map(|v| (v.name, v.detail.as_str())).collect()
}

#[test]
fn the_committed_archive_passes_and_every_planted_failure_is_named() {
    let (now, fixture, tapes) = real();
    let run = check_tape_ops(&now, &fixture, &tapes);
    assert!(run.violations.is_empty(), "{:?}", failures(&run));
    assert_eq!(run.exit(), 0);
    assert_eq!(
        run.arith[0].1.split(", ").take(2).collect::<Vec<_>>(),
        ["as of 2026-12-23T00:00:00.000000Z: 9 acts done in their windows", "1 missed"]
    );
    assert_eq!(run.arith[1].1, format!("{FIXTURE_ACT}: Due then Missed two seconds later"));

    // At the fixture clock the committed miss record did not exist yet, so the same archive fails.
    let run = check_tape_ops(&fixture[1], &fixture, &tapes);
    assert_eq!(failures(&run), [("MissWithoutRecord", "rl-con-03 capture 2026-11 closed 2026-12-16T05:00:00.000000Z")]);
    assert_eq!(run.exit(), 8);

    // A registration tape that no calendar covers.
    let mut more = tapes.clone();
    more.push("rl-con-09.jsonl".to_owned());
    let run = check_tape_ops(&now, &fixture, &more);
    assert_eq!(failures(&run), [("TapeWithoutCalendar", "rl-con-09.jsonl owes acts that no calendar lists")]);

    // A recorded miss does not excuse a second one in the same lane.
    let limit = now.as_ref().unwrap().replacen("\"over_miss_limit\": []", "\"over_miss_limit\": [\"RL-CON-03\"]", 1);
    assert_ne!(&limit, now.as_ref().unwrap());
    let run = check_tape_ops(&Ok(limit), &fixture, &tapes);
    assert_eq!(failures(&run), [("MoreThanOneMissInSixMonths", "RL-CON-03")]);

    // The fixture must change state across the end of release day.
    let [before, after] = &fixture;
    let run = check_tape_ops(&now, &[before.clone(), before.clone()], &tapes);
    assert_eq!(failures(&run)[0].0, "PlantedMissNotReported");
    let run = check_tape_ops(&now, &[after.clone(), after.clone()], &tapes);
    assert_eq!(failures(&run)[0].0, "PlantedMissNotReported");

    // A script that fails, or prints something else, is a failure and not a pass.
    for bad in [Err("exited Some(3): tape_due: bad manifest".to_owned()), Ok("{}".to_owned()), Ok(String::new())] {
        let run = check_tape_ops(&bad, &fixture, &tapes);
        assert_eq!(failures(&run)[0].0, "ScriptFailed", "{bad:?}");
        assert_eq!(run.exit(), 8);
    }
}

#[test]
fn a_bad_clock_is_an_error_and_the_miss_records_are_committed() {
    let err = run_script(&root(), Some("yesterday")).unwrap_err();
    assert!(err.starts_with("exited Some(3): tape_due: "), "{err}");
    assert!(root().join(MISSES).is_file());
}
