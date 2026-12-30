//! GATE-ROBOT-01 (plan §29.9): the program's own help is enough to work with it. `check-robot-docs` runs a client on the
//! real `fconc` that reads `robot-docs` and `capabilities` and nothing else of the project ([`CLIENT`]):
//!
//! - It does at least 20 tasks: the usual way, a refusal whose next step leads to the answer, and answers or files of
//!   another version. It checks each result against a formula, a public fact or another command.
//! - Then one word is taken out of the help for each task ([`HIDDEN`]). The client has to stop there and say which word
//!   is missing. One that went on would have known the word from somewhere else, and its success would prove nothing.
//!
//! It shows that the help suffices for a program that somebody wrote with care. How often a language model gets there is
//! GATE-AGENT-01's question.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};

const TASK: (&str, &str, i32) = ("GATE-ROBOT-01", "TaskNotDone", 8);
const FEW: (&str, &str, i32) = ("GATE-ROBOT-01", "TooFewTasks", 8);
const BLIND: (&str, &str, i32) = ("GATE-ROBOT-01", "MissingWordNotNoticed", 8);

/// The client.
pub const CLIENT: &str = "crates/fconc-cli/tests/outside/docs_client.py";
/// The pass rule's number of tasks.
pub const LEAST: usize = 20;
/// The kinds of tasks, with the fewest of each.
pub const KINDS: [(&str, usize); 3] = [("usual", 5), ("refusal", 5), ("version", 3)];
/// A word for each task that the help must have: a field, an option, a value or a refusal's number.
pub const HIDDEN: [(&str, &str); LEAST] = [
    ("clinker", "process_factor"),
    ("cement_content", "numerator"),
    ("design_strength", "required_strength"),
    ("water_cement", "immediate"),
    ("clock", "civil_to_utc"),
    ("mill", "energy_usd"),
    ("silica", "stayed_from"),
    ("dispatchers", "each_day"),
    ("record", "same_answer"),
    ("rights", "CommercialAnalysis"),
    ("dispatching", "idle"),
    ("both_days", "ready-mix"),
    ("misspelled", "gross_co2"),
    ("world", "--value"),
    ("bare_number", "175"),
    ("too_late", "remaining_us"),
    ("odd_count", "--tests"),
    ("fits", "verified"),
    ("other_answer", "the_answer"),
    ("other_file", "fconc.time.project.v1"),
];

/// How one task ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Task {
    /// Its name.
    pub name: String,
    /// `usual`, `refusal` or `version`.
    pub kind: String,
    /// `done`, `untold` (the help lacks a word) or `wrong`.
    pub ended: String,
    /// The word that is missing, or what was wrong.
    pub why: String,
    /// How often it asked the program.
    pub calls: i128,
}

/// What the client said.
#[derive(Clone, Debug, Default)]
pub struct Found {
    /// The tasks with the whole help.
    pub tasks: Vec<Task>,
    /// The same tasks, each without one word.
    pub hidden: Vec<(String, Task)>,
}

/// Reads the client's lines but the last one, which only counts them.
///
/// # Errors
///
/// When a line is no JSON object with the five fields.
pub fn tasks(printed: &str) -> Result<Vec<Task>, String> {
    let lines: Vec<&str> = printed.lines().collect();
    let task = |line: &&str| {
        let row = Json::parse(line).map_err(|e| format!("{line}: {e:?}"))?;
        let text = |key: &str| match row.get(key) {
            Some(Json::Str(text)) => Ok(text.clone()),
            Some(Json::Null) => Ok(String::new()),
            _ => Err(format!("no text {key:?} in {line}")),
        };
        let Some(Json::Int(calls)) = row.get("calls") else { return Err(format!("no number of calls in {line}")) };
        Ok(Task { name: text("task")?, kind: text("kind")?, ended: text("ended")?, why: text("why")?, calls: *calls })
    };
    lines.split_last().map_or(&[][..], |(_, before)| before).iter().map(task).collect()
}

/// Runs the client on the program at `program`, from the workspace's root.
///
/// # Errors
///
/// When Python or the client does not start, or the client prints something else than its lines.
pub fn ask(root: &Path, program: &Path) -> Result<Found, String> {
    let client = |more: &[&str]| {
        let run = Command::new("python3").args(["-I", "-B", CLIENT]).arg(program).args(more).current_dir(root).output();
        let run = run.map_err(|e| format!("python3 could not start: {e}"))?;
        // 0: all are done; 3: some are not, and the lines say which.
        if !matches!(run.status.code(), Some(0 | 3)) {
            return Err(format!("{CLIENT}: {}", String::from_utf8_lossy(&run.stderr)));
        }
        tasks(&String::from_utf8_lossy(&run.stdout))
    };
    let mut found = Found { tasks: client(&[])?, hidden: Vec::new() };
    for (name, word) in HIDDEN {
        // The equals sign keeps an option of `fconc` from being taken for one of the client.
        let hide = format!("--hide={word}");
        for task in client(&["--only", name, &hide])? {
            found.hidden.push((word.to_owned(), task));
        }
    }
    Ok(found)
}

/// GATE-ROBOT-01, over what the client said.
#[must_use]
pub fn check_robot_docs(found: &Found) -> CheckRun {
    let mut run = CheckRun::default();
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    let done: Vec<_> = found.tasks.iter().filter(|task| task.ended == "done").collect();
    for task in &done {
        *kinds.entry(&task.kind).or_default() += 1;
    }
    let count = |kind: &str| kinds.get(kind).copied().unwrap_or(0);
    let calls: i128 = found.tasks.iter().map(|task| task.calls).sum();
    // It has to stop at the very word that is gone.
    let noticed = |word: &str, task: &Task| task.ended == "untold" && task.why.contains(word);
    let blind: Vec<_> = found.hidden.iter().filter(|(word, task)| !noticed(word, task)).collect();
    run.step("tasks", format!("{} tasks with nothing but the program's help", found.tasks.len()));
    run.step("hidden words", format!("{} tasks once more, each without one word of the help", found.hidden.len()));
    run.arith.push((
        "tasks".to_owned(),
        format!(
            "{} of {} done in {calls} calls: {} the usual way, {} from a refusal to the answer, {} about a version; pass rule: all, and at least {LEAST}, {}, {} and {}",
            done.len(),
            found.tasks.len(),
            count("usual"),
            count("refusal"),
            count("version"),
            KINDS[0].1,
            KINDS[1].1,
            KINDS[2].1,
        ),
    ));
    run.arith.push((
        "hidden words".to_owned(),
        format!(
            "{} words of the help hidden, one for each task; the client stopped and named the word {} times; pass rule: {LEAST} of {LEAST}",
            found.hidden.len(),
            found.hidden.len() - blind.len()
        ),
    ));
    for task in found.tasks.iter().filter(|task| task.ended != "done") {
        run.violations.push(violation(TASK, format!("{}: {}: {}", task.name, task.ended, task.why)));
    }
    if done.len() < LEAST || KINDS.iter().any(|(kind, least)| count(kind) < *least) {
        run.violations.push(violation(FEW, format!("{} tasks done, by kind {kinds:?}", done.len())));
    }
    if found.hidden.len() != HIDDEN.len() {
        let detail = format!("{} words were hidden, not {}", found.hidden.len(), HIDDEN.len());
        run.violations.push(violation(BLIND, detail));
    }
    for (word, task) in blind {
        let detail = format!("{} without {word}: {} {}", task.name, task.ended, task.why);
        run.violations.push(violation(BLIND, detail));
    }
    run
}
