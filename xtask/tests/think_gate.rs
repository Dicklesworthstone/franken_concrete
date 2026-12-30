//! GATE-TIME-01 over the kept transcript, and each way it must fail.

use std::path::Path;

use xtask::think_gate::{TRANSCRIPT, check_think_time};

fn kept() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join(TRANSCRIPT)).unwrap()
}

/// The names of what failed, each once.
fn failures(transcript: &str) -> Vec<&'static str> {
    let run = check_think_time(transcript);
    assert_eq!(run.exit(), if run.violations.is_empty() { 0 } else { 8 });
    let mut names: Vec<_> = run.violations.iter().map(|violation| violation.name).collect();
    names.dedup();
    names
}

/// The transcript with its first `from` replaced, which must be there.
fn altered(from: &str, to: &str) -> String {
    let kept = kept();
    let other = kept.replacen(from, to, 1);
    assert_ne!(other, kept, "{from} is in it");
    other
}

#[test]
fn the_kept_transcript_has_one_trace() {
    let run = check_think_time(&kept());
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);
    let end = kept().lines().next_back().unwrap().to_owned();
    assert!(run.arith[0].1.ends_with(&end), "{:?}", run.arith);
}

#[test]
fn another_time_in_the_trace_or_the_end_is_noticed() {
    let lines: Vec<String> = kept().lines().map(str::to_owned).collect();
    let trace = &lines[lines.len() - 2];
    let first = trace.trim_start_matches("[[").split("],[").next().unwrap();
    let (now, rest) = first.split_once(',').unwrap();
    let later = format!("\"{}\",{rest}", now.trim_matches('"').parse::<i64>().unwrap() + 1);
    assert_eq!(failures(&altered(&format!("[[{first}"), &format!("[[{later}"))), ["TraceDiffers"]);
    assert_eq!(failures(&altered(r#""answers":""#, r#""answers":"1"#)), ["TraceDiffers"]);
}

/// Whoever thought less than the transcript says has another day.
#[test]
fn thoughts_that_were_cut_change_the_times() {
    let kept = kept();
    let line = kept.lines().find(|line| line.contains(r#""thoughts":"#) && line.len() > 400).unwrap();
    let (step, _) = line.split_once(r#","thoughts":"#).unwrap();
    assert!(failures(&altered(line, &format!("{step}}}"))).contains(&"TraceDiffers"));
}

#[test]
fn a_step_that_says_how_long_it_took_or_is_missing_ends_the_replay() {
    let first = kept().lines().nth(1).unwrap().to_owned();
    let declared = format!("{},\"latency_s\":\"0\"}}", first.trim_end_matches('}'));
    assert_eq!(failures(&altered(&first, &declared)), ["TranscriptUnread"]);
    assert_eq!(failures(&altered(r#"{"reset":"#, r#"{"rest":"#)), ["TranscriptUnread"]);
    assert_eq!(failures(""), ["TranscriptUnread"]);
}

/// A transcript without thoughts, refusals and lapsed loads has a trace too, and it would show nothing.
#[test]
fn a_transcript_that_shows_nothing_is_not_enough() {
    let kept = kept();
    let lines: Vec<&str> = kept.lines().collect();
    let short = [&lines[..3], &lines[lines.len() - 2..]].concat().join("\n");
    assert_eq!(failures(&short), ["TraceDiffers", "TranscriptShowsTooLittle"]);
}
