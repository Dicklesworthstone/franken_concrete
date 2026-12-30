//! A program that knows `fconc` only from its own help works with it (plan §29.9, GATE-ROBOT-01).

use std::process::Command;

const FCONC: &str = env!("CARGO_BIN_EXE_fconc");

/// The client's exit and its lines.
fn client(args: &[&str]) -> (Option<i32>, Vec<String>) {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/outside/docs_client.py");
    let output = Command::new("python3").args(["-I", "-B", script, FCONC]).args(args).output().expect("python3");
    let lines = String::from_utf8(output.stdout).expect("UTF-8").lines().map(str::to_owned).collect();
    (output.status.code(), lines)
}

#[test]
fn a_client_with_nothing_but_the_help_does_its_twenty_tasks() {
    let (exit, lines) = client(&[]);
    assert_eq!(exit, Some(0), "{}", lines.join("\n"));
    assert_eq!(lines.last().map(String::as_str), Some(r#"{"tasks": 20, "done": 20, "untold": 0, "wrong": 0}"#));
}

#[test]
fn it_stops_where_the_help_lacks_a_word() {
    let (exit, lines) = client(&["--only", "design_strength", "--hide", "required_strength"]);
    assert_eq!((exit, lines.len()), (Some(3), 2));
    assert!(lines[0].contains(r#""ended": "untold""#) && lines[0].contains("required_strength"), "{}", lines[0]);
}
