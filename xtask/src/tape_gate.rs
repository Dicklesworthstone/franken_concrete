//! GATE-TAPE-OPS-01 (plan §44.3, §44.14; BD-092): `check-tape-ops`.
//!
//! [`SCRIPT`] works out offline, for one clock, every registration and capture the forecast tapes owe: `Done` inside
//! its window, still open, or `Missed`. A miss must have a record, and no lane may miss more than one act in six
//! months. The gate runs it three times: at the given clock, and on both sides of the end of the PPI release day of
//! 2026-12-15, whose edition nobody captured (`FX-TAPE-OPS-01`). It lists the registration tapes itself, so a lane
//! without a calendar fails.
//!
//! The answer depends on the clock, so this check is not part of `check-all`: a commit that passed would fail later.
//!
//! Not checked here: that a writer's calendar still matches the publisher's page, and the state rules themselves,
//! which `tools/week1/test_tape_due.py` tests one second either side of every window edge.

use std::collections::BTreeSet;
use std::path::Path;

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};

const FAILED: (&str, &str, i32) = ("GATE-TAPE-OPS-01", "ScriptFailed", 8);
const UNSCHEDULED: (&str, &str, i32) = ("GATE-TAPE-OPS-01", "TapeWithoutCalendar", 8);
const UNRECORDED: (&str, &str, i32) = ("GATE-TAPE-OPS-01", "MissWithoutRecord", 8);
const REPEATED: (&str, &str, i32) = ("GATE-TAPE-OPS-01", "MoreThanOneMissInSixMonths", 8);
const FIXTURE: (&str, &str, i32) = ("GATE-TAPE-OPS-01", "PlantedMissNotReported", 8);

/// The script, relative to the checkout.
pub const SCRIPT: &str = "tools/week1/tape_due.py";
/// The append-only miss records it reads.
pub const MISSES: &str = "archive/forecasts/tape-ops/misses.jsonl";
/// One second before and after the end of the PPI release day of 2026-12-15 in New York.
pub const FIXTURE_CLOCKS: [&str; 2] = ["2026-12-16T04:59:59Z", "2026-12-16T05:00:01Z"];
/// The act `FX-TAPE-OPS-01` replays.
pub const FIXTURE_ACT: &str = "rl-con-03 capture 2026-11";

/// Runs [`SCRIPT`] at `now` (its own clock when `None`). Its JSON on exit 0, 4 (an act is due soon) or 8 (a miss to
/// explain); anything else is an error.
pub fn run_script(root: &Path, now: Option<&str>) -> Result<String, String> {
    let mut command = std::process::Command::new("python3");
    command.args(["-I", SCRIPT, "--json"]).current_dir(root);
    if let Some(now) = now {
        command.args(["--now", now]);
    }
    let out = command.output().map_err(|e| format!("python3 could not start: {e}"))?;
    if matches!(out.status.code(), Some(0 | 4 | 8)) {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(format!("exited {:?}: {}", out.status.code(), err.lines().last().unwrap_or("")))
    }
}

fn text<'a>(j: &'a Json, key: &str) -> &'a str {
    match j.get(key) {
        Some(Json::Str(s)) => s,
        _ => "",
    }
}

fn items<'a>(j: &'a Json, key: &str) -> Option<&'a [Json]> {
    match j.get(key) {
        Some(Json::Arr(v)) => Some(v),
        _ => None,
    }
}

fn names(j: &Json, key: &str) -> Option<Vec<String>> {
    items(j, key)?.iter().map(|x| if let Json::Str(s) = x { Some(s.clone()) } else { None }).collect()
}

/// `TAPE ACT TARGET`, as the script names an act.
fn name(act: &Json) -> String {
    format!("{} {} {}", text(act, "tape"), text(act, "act"), text(act, "target"))
}

fn parse(output: &Result<String, String>) -> Result<Json, String> {
    let doc = Json::parse(output.as_ref().map_err(Clone::clone)?.trim()).map_err(|e| e.to_string())?;
    if text(&doc, "schema") != "tape-due/1" || items(&doc, "acts").is_none_or(<[Json]>::is_empty) {
        return Err("not a tape-due/1 report with acts".to_owned());
    }
    Ok(doc)
}

/// The gate over the script's output at the wanted clock (`now`) and at the two [`FIXTURE_CLOCKS`]. `tapes` lists the
/// registration tapes on disk by file name.
#[must_use]
pub fn check_tape_ops(
    now: &Result<String, String>,
    fixture: &[Result<String, String>; 2],
    tapes: &[String],
) -> CheckRun {
    let mut run = CheckRun::default();
    let mut read = |label: &str, output: &Result<String, String>| match parse(output) {
        Ok(doc) => Some(doc),
        Err(e) => {
            run.violations.push(violation(FAILED, format!("{label}: {e}")));
            None
        }
    };
    let (doc, before, after) =
        (read("now", now), read(FIXTURE_CLOCKS[0], &fixture[0]), read(FIXTURE_CLOCKS[1], &fixture[1]));
    if let Some(doc) = doc {
        let acts = items(&doc, "acts").unwrap_or_default();
        let scheduled: BTreeSet<&str> = acts.iter().map(|a| text(a, "tape")).collect();
        for tape in tapes {
            if !scheduled.contains(tape.trim_end_matches(".jsonl")) {
                run.violations.push(violation(UNSCHEDULED, format!("{tape} owes acts that no calendar lists")));
            }
        }
        // Read from the acts themselves, not from the script's own list of unrecorded misses.
        let missed: Vec<&Json> = acts.iter().filter(|a| text(a, "state") == "Missed").collect();
        for act in &missed {
            if !text(act, "note").starts_with("recorded: ") {
                run.violations.push(violation(UNRECORDED, format!("{} closed {}", name(act), text(act, "closes_at"))));
            }
        }
        match names(&doc, "over_miss_limit") {
            Some(lanes) => {
                for lane in lanes {
                    run.violations.push(violation(REPEATED, lane));
                }
            }
            None => run.violations.push(violation(FAILED, "now: no over_miss_limit list".to_owned())),
        }
        let done = acts.iter().filter(|a| text(a, "state") == "Done").count();
        run.arith.push((
            "acts".to_owned(),
            format!(
                "as of {}: {done} acts done in their windows, {} missed, {} open, over {} tapes",
                text(&doc, "as_of"),
                missed.len(),
                acts.len() - done - missed.len(),
                scheduled.len()
            ),
        ));
    }
    if let (Some(before), Some(after)) = (before, after) {
        let state = |doc: &Json| {
            let acts = items(doc, "acts").unwrap_or_default();
            acts.iter().find(|a| name(a) == FIXTURE_ACT).map_or("absent", |a| text(a, "state")).to_owned()
        };
        let got = (state(&before), state(&after));
        let listed = names(&after, "missed_unrecorded").is_some_and(|m| m.iter().any(|x| x == FIXTURE_ACT));
        if got != ("Due".to_owned(), "Missed".to_owned()) || !listed {
            run.violations.push(violation(
                FIXTURE,
                format!("{FIXTURE_ACT} is {} then {}, listed as unrecorded: {listed}", got.0, got.1),
            ));
        }
        run.arith.push(("fixture".to_owned(), format!("{FIXTURE_ACT}: {} then {} two seconds later", got.0, got.1)));
    }
    run
}
