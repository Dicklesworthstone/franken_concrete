//! GATE-SOLVE-01 over the stored problems, and each way it must fail.

use std::path::{Path, PathBuf};

use xtask::plants_gate::run_script;
use xtask::solve_gate::{BUILDER, PROBLEMS, TESTS, check_solve};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn failures(run: &xtask::CheckRun) -> Vec<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

/// The first line of the file that holds all these words, and the file with that line changed.
fn altered(problems: &str, holds: &[&str], change: impl Fn(&str) -> String) -> Vec<u8> {
    let line = problems.lines().find(|line| holds.iter().all(|word| line.contains(word))).unwrap();
    let changed = change(line);
    assert_ne!(changed, line);
    problems.replacen(line, &changed, 1).into_bytes()
}

/// The number behind the first `"name":"`, a hundred-millionth larger.
fn a_little_more(line: &str, name: &str) -> String {
    let start = line.find(&format!("\"{name}\":\"")).unwrap() + name.len() + 4;
    let end = start + line[start..].find('"').unwrap();
    let value: f64 = line[start..end].parse().unwrap();
    format!("{}{:.9}{}", &line[..start], value * (1.0 + 1e-8), &line[end..])
}

#[test]
fn the_stored_problems_pass_and_every_planted_failure_is_named() {
    let bytes = std::fs::read(root().join(PROBLEMS)).unwrap();
    let rebuild = run_script(&root(), &[BUILDER, "--check"]);
    let tests = run_script(&root(), &[TESTS]);
    let run = check_solve(&rebuild, &tests, &bytes);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);
    let told = |name: &str| &run.arith.iter().find(|(own, _)| own == name).unwrap().1;
    assert!(told("mixes").starts_with("100 with a least cost and 20 without a recipe agree with HiGHS"), "{run:?}");
    assert!(told("families").contains("tiny-pivot 20; 0 differ"), "{run:?}");

    let file = String::from_utf8(bytes).unwrap();
    let raw = ["\"command\":\"rawmix solve\"", "\"kind\":\"Optimal\""];
    let concrete = ["\"command\":\"mix solve\"", "\"kind\":\"Optimal\""];
    let none = ["\"command\":\"rawmix solve\"", "\"kind\":\"Infeasible\""];
    let other_kind = |line: &str| line.replacen("\"kind\":\"Optimal\"", "\"kind\":\"Infeasible\"", 1);
    // HiGHS says a little more, or the opposite; a price in the input that HiGHS did not see; a recipe where it had none.
    let planted = [
        altered(&file, &raw, |line| a_little_more(line, "cost")),
        altered(&file, &concrete, |line| a_little_more(line, "cost")),
        altered(&file, &raw, other_kind),
        altered(&file, &raw, |line| line.replace("\"usd_per_dry_t\":\"", "\"usd_per_dry_t\":\"1")),
        altered(&file, &concrete, |line| line.replacen("\"absorption\":\"0.0", "\"absorption\":\"0.1", 1)),
        altered(&file, &none, |line| line.replace("\"available_dry_t\":\"", "\"available_dry_t\":\"9")),
    ];
    for (at, planted) in planted.iter().enumerate() {
        let run = check_solve(&rebuild, &tests, planted);
        assert!(failures(&run).contains(&"TableNotRebuilt"), "{at}: {run:?}");
        assert!(failures(&run).contains(&"MixAnswerDiffers"), "{at}: {run:?}");
    }

    let of = |family: &str| format!("{{\"family\":\"{family}\"");
    let gap = of("infeasible");
    let planted = [
        altered(&file, &[&of("degenerate")], |line| line.replacen("\"least_cost\":\"-", "\"least_cost\":\"", 1)),
        altered(&file, &[&of("tiny-pivot")], |line| line.replacen("\"kind\":\"Optimal\"", "\"kind\":\"Unbounded\"", 1)),
        altered(&file, &[&of("unbounded")], |line| {
            line.replacen("\"kind\":\"Unbounded\"", "\"kind\":\"Infeasible\"", 1)
        }),
        altered(&file, &[&gap], |line| line.replacen("\"kind\":\"Infeasible\"", "\"kind\":\"Optimal\"", 1)),
    ];
    for (at, planted) in planted.iter().enumerate() {
        let run = check_solve(&rebuild, &tests, planted);
        assert_eq!(failures(&run), ["TableNotRebuilt", "ProblemsMissing", "FamilyAnswerDiffers"], "{at}: {run:?}");
    }

    // Half a file, a script that fails and too few tests.
    let run = check_solve(&rebuild, &tests, &file.as_bytes()[..file.len() / 2]);
    assert_eq!(failures(&run), ["TableNotRebuilt", "ProblemsMissing", "ProblemsMissing"]);
    let run = check_solve(&Err("no python3".to_owned()), &Ok("Ran 3 tests in 1s\nOK".to_owned()), file.as_bytes());
    assert_eq!(failures(&run), ["ScriptFailed", "TestsDidNotRun"]);
}
