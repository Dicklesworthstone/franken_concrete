//! `check-robot-docs` (GATE-ROBOT-01): what it lets pass and what it names. The command itself runs the real `fconc`;
//! `tools/head_green.py` runs it as a step of its own.

use xtask::docs_gate::{Found, HIDDEN, LEAST, Task, check_robot_docs, tasks};

/// The client's lines for tasks that all end the same way, with the counting line that comes last.
fn printed(ended: &str, why: &str) -> String {
    let kind = |number: usize| ["usual", "refusal", "version"][number % 3];
    let line = |(number, (name, _)): (usize, &(&str, &str))| {
        let kind = kind(number);
        format!(r#"{{"task": "{name}", "kind": "{kind}", "ended": "{ended}", "why": {why}, "calls": 4}}"#)
    };
    let mut lines: Vec<String> = HIDDEN.iter().enumerate().map(line).collect();
    lines.push(r#"{"tasks": 20, "done": 20, "untold": 0, "wrong": 0}"#.to_owned());
    lines.join("\n")
}

fn good() -> Found {
    let done = tasks(&printed("done", "null")).expect("the client's lines");
    let stopped = |(task, (_, word)): (&Task, &(&str, &str))| {
        let why = format!("the help does not name {word}");
        ((*word).to_owned(), Task { ended: "untold".to_owned(), why, ..task.clone() })
    };
    let hidden = done.iter().zip(&HIDDEN).map(stopped).collect();
    Found { tasks: done, hidden }
}

fn names(found: &Found) -> Vec<&'static str> {
    check_robot_docs(found).violations.iter().map(|violation| violation.name).collect()
}

#[test]
fn twenty_done_tasks_pass_if_each_missing_word_is_noticed() {
    let found = good();
    assert_eq!((found.tasks.len(), found.tasks[0].calls, found.tasks[0].why.as_str()), (LEAST, 4, ""));
    let run = check_robot_docs(&found);
    assert_eq!((run.exit(), run.violations.len()), (0, 0));
    assert!(
        run.arith[0].1.starts_with("20 of 20 done in 80 calls: 7 the usual way, 7 from a refusal"),
        "{:?}",
        run.arith
    );
    assert!(run.arith[1].1.contains("named the word 20 times"), "{:?}", run.arith);
}

#[test]
fn a_task_that_fails_or_is_left_out_fails_the_gate() {
    let mut found = good();
    found.tasks[3].ended = "wrong".to_owned();
    assert_eq!(names(&found), ["TaskNotDone", "TooFewTasks"]);

    let mut found = good();
    found.tasks.pop();
    assert_eq!(names(&found), ["TooFewTasks"]);

    // Twenty tasks, but none about a version.
    let mut found = good();
    found.tasks.iter_mut().filter(|task| task.kind == "version").for_each(|task| task.kind = "usual".to_owned());
    assert_eq!(names(&found), ["TooFewTasks"]);
}

#[test]
fn a_client_that_knows_more_than_the_help_fails_the_gate() {
    // It is done although the word is gone.
    let mut found = good();
    found.hidden[2].1.ended = "done".to_owned();
    assert_eq!(names(&found), ["MissingWordNotNoticed"]);
    // It stops, but for another reason.
    let mut found = good();
    found.hidden[2].1.why = "the help has no example file".to_owned();
    assert_eq!(names(&found), ["MissingWordNotNoticed"]);
    // Nobody hid anything.
    assert_eq!(names(&Found { hidden: Vec::new(), ..good() }), ["MissingWordNotNoticed"]);
}

#[test]
fn a_line_that_the_client_never_prints_is_an_error() {
    let end = r#"{"tasks": 1}"#;
    let line = r#"{"task": "clock", "kind": "usual", "ended": "done", "why": null, "calls": 4}"#;
    assert_eq!(tasks(&format!("{line}\n{end}")).map(|tasks| tasks.len()), Ok(1));
    assert_eq!(tasks("").map(|tasks| tasks.len()), Ok(0));
    for broken in [line.replace("\"done\"", "7"), line.replace(", \"calls\": 4", ""), "Traceback".to_owned()] {
        assert!(tasks(&format!("{broken}\n{end}")).is_err(), "{broken}");
    }
}
