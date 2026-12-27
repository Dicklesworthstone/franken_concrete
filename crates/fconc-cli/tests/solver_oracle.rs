//! Raw mixes and concretes through the real commands, against HiGHS's answers to rows that a Python script wrote.
use fconc_core::gaterec::json::Json;
use std::{path::Path, process::Command};

/// `tools/recomp/solver_oracle.py` made it: made-up mixes, each an input file, and what HiGHS finds.
const PROBLEMS: &str = include_str!("../../../fixtures/solver/oracle.json");

fn list<'a>(value: &'a Json, name: &str) -> &'a [Json] {
    let Some(Json::Arr(items)) = value.get(name) else { panic!("no list {name}") };
    items
}

fn text<'a>(value: &'a Json, name: &str) -> &'a str {
    let Some(Json::Str(text)) = value.get(name) else { panic!("no text {name}") };
    text
}

fn fconc(group: &str, verb: &str, files: &[(&str, &Path)], exit: i32) -> Json {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fconc"));
    command.args([group, verb]);
    for (option, path) in files {
        command.arg(option).arg(path);
    }
    let run = command.output().unwrap();
    assert_eq!(run.status.code(), Some(exit), "{files:?} {}", String::from_utf8_lossy(&run.stdout));
    Json::parse(std::str::from_utf8(&run.stdout).unwrap()).unwrap()
}

/// Solves the problems of one command and hands each least cost back to `check`. How many had one, how many had none,
/// and how many answers need a number of more than 38 digits.
fn solved(group: &str) -> [usize; 3] {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let (input, answer) = (folder.join(format!("oracle-{group}.json")), folder.join(format!("oracle-{group}-is.json")));
    let file = Json::parse(PROBLEMS).unwrap();
    let mut counts = [0; 3];
    for problem in list(&file, "mixes").iter().filter(|problem| text(problem, "command") == format!("{group} solve")) {
        let draw = text(problem, "draw");
        let highs = problem.get("highs").unwrap();
        std::fs::write(&input, problem.get("input").unwrap().encode()).unwrap();
        if text(highs, "kind") == "Infeasible" {
            let refused = fconc(group, "solve", &[("--input", &input)], 3);
            assert!(refused.get("refusal").unwrap().encode().contains("454"), "{draw}");
            counts[1] += 1;
            continue;
        }
        let solved = fconc(group, "solve", &[("--input", &input)], 0);
        let cost = solved.get("data").unwrap().get("minimum_cost_usd").unwrap();
        let part = |name: &str| text(cost, name).parse::<f64>().unwrap();
        let (own, known) = (part("numerator") / part("denominator"), text(highs, "cost").parse::<f64>().unwrap());
        assert!((own - known).abs() <= 1e-9 * known, "{draw}: {own} and not {known}");
        counts[0] += 1;
        let long = |word: &str| word.bytes().all(|byte| byte.is_ascii_digit()) && word.parse::<i128>().is_err();
        counts[2] += usize::from(solved.encode().split('"').any(|word| !word.is_empty() && long(word)));

        std::fs::write(&answer, solved.encode()).unwrap();
        let checked = fconc(group, "check", &[("--input", &input), ("--recipe", &answer)], 0);
        assert_eq!(checked.get("data").unwrap().get("verified_optimal"), Some(&Json::Bool(true)), "{draw}");
    }
    counts
}

#[test]
fn raw_mixes_cost_what_highs_finds_however_long_the_exact_numbers_are() {
    let [met, none, long] = solved("rawmix");
    assert_eq!((met, none), (60, 10));
    // These were refused with 172 while an answer had to fit 38 digits.
    assert!(long >= 5, "{long} long answers");
}

#[test]
fn concretes_cost_what_highs_finds() {
    let [met, none, _] = solved("mix");
    assert_eq!((met, none), (40, 10));
}
