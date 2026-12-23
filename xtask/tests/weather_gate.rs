//! GATE-TWIN-WX-01 over the committed weather table and hours, and each way it must fail.

use std::path::{Path, PathBuf};

use xtask::plants_gate::run_script;
use xtask::weather_gate::{BUILDER, CONCRETE_F, HOTTEST, HOURLY, REFERENCE, TABLE, TESTS, check_twin_wx};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn failures(run: &xtask::CheckRun) -> Vec<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

#[test]
fn the_committed_hours_pass_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(TABLE)).unwrap();
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(root().join(HOURLY))
        .unwrap()
        .map(|entry| entry.unwrap())
        .map(|entry| (entry.file_name().into_string().unwrap(), std::fs::read(entry.path()).unwrap()))
        .collect();
    files.sort();
    let rebuild = run_script(&root(), &[BUILDER, "--check"]);
    let tests = run_script(&root(), &[TESTS]);
    let hottest = format!("{HOURLY}/{HOTTEST}.txt");
    let dried = run_script(&root(), &[REFERENCE, "year", &hottest, CONCRETE_F]);
    let run = check_twin_wx(&rebuild, &tests, &dried, &table, &files);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);

    // One reading of one hour changed, in a file that the comparison of evaporation does not read.
    let at = files.iter().position(|(name, _)| !name.contains(HOTTEST)).unwrap();
    let mut spoiled = files.clone();
    let digit = spoiled[at].1.iter().rposition(|byte| *byte == b'1').unwrap();
    spoiled[at].1[digit] = b'2';
    assert_eq!(failures(&check_twin_wx(&rebuild, &tests, &dried, &table, &spoiled)), ["HoursNotTheTables"]);
    // A station's file missing.
    spoiled.remove(at);
    assert_eq!(failures(&check_twin_wx(&rebuild, &tests, &dried, &table, &spoiled)), ["HoursNotTheTables"]);

    // Two plants under one id: the table is not the rebuilt one, and its rows are wrong.
    let written = String::from_utf8(table.clone()).unwrap();
    let twice = written.replacen("\"msha_id\":\"2400015\"", "\"msha_id\":\"2400014\"", 1);
    assert_ne!(twice, written);
    let run = check_twin_wx(&rebuild, &tests, &dried, twice.as_bytes(), &files);
    assert_eq!(failures(&run), ["TableNotRebuilt", "WeatherRowsWrong"]);

    // The second program's number for the last hour that has one, a millionth higher.
    let printed = dried.clone().unwrap();
    let mut lines: Vec<String> = printed.lines().map(str::to_owned).collect();
    let hour = lines.iter().rposition(|line| line != "-").unwrap();
    lines[hour] = (lines[hour].parse::<i64>().unwrap() + 1).to_string();
    let run = check_twin_wx(&rebuild, &tests, &Ok(lines.join("\n") + "\n"), &table, &files);
    assert_eq!(failures(&run), ["EvaporationDiffers"]);
    assert!(run.violations[0].detail.contains(&format!("Some({hour})")), "{}", run.violations[0].detail);

    let skipped = Ok("Ran 14 tests in 1.0s\n\nOK (skipped=3)\n".to_owned());
    assert_eq!(failures(&check_twin_wx(&rebuild, &skipped, &dried, &table, &files)), ["TestsDidNotRun"]);
    let broken = Err("exited Some(3)".to_owned());
    let run = check_twin_wx(&broken, &broken, &broken, &table, &files);
    assert_eq!(failures(&run), ["ScriptFailed", "ScriptFailed", "EvaporationDiffers"]);
}
