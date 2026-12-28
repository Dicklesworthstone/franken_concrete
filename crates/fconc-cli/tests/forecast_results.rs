//! `forecast results` over a ledger with the project's forecasts and one of somebody else's.

use fconc_core::gaterec::json::Json;
use fconc_wire::verbs::Verb;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const TAPE: &str = "archive/forecasts/rl-con-07-rmx.jsonl";

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("fconc-results-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).into_os_string().into_string().unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs the command in the repository's root and returns its envelope.
fn fconc(args: &[&str], exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).current_dir(root()).args(args).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "fconc {args:?}\n{stdout}");
    assert!(output.stderr.is_empty());
    Json::parse(stdout.trim()).unwrap()
}

fn import(tape: &str, store: &str) -> Json {
    fconc(&["forecast", "import-preledger", "--tape", tape, "--store", store], 0)
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} of {path:?}")))
}

fn word<'a>(value: &'a Json, path: &[&str]) -> &'a str {
    match at(value, path) {
        Json::Str(word) => word,
        other => panic!("{path:?}: {other:?}"),
    }
}

fn rows<'a>(value: &'a Json, name: &str) -> &'a [Json] {
    match at(value, &["data", name]) {
        Json::Arr(rows) => rows,
        other => panic!("{name}: {other:?}"),
    }
}

#[test]
fn the_registrys_examples_score_the_first_settled_month() {
    let scratch = Scratch::new("own");
    let store = scratch.path("cell");
    let tapes = [TAPE, "archive/forecasts/rl-con-03.jsonl", "archive/forecasts/rl-con-04.jsonl"];
    for tape in tapes {
        import(tape, &store);
    }
    let before = fconc(&["ledger", "verify", "--store", &store], 0);
    let run = |example: &str| {
        let words =
            example.split(' ').skip(1).map(|word| if word == "./forecast-cell" { store.as_str() } else { word });
        fconc(&words.collect::<Vec<_>>(), 0)
    };
    let october = fconc(&["forecast", "results", "--store", &store, "--lane", "RL-CON-07", "--period", "2026-10"], 0);

    let known = fs::read_to_string(root().join("archive/forecasts/settlements/rl-con-07-rmx.jsonl")).unwrap();
    let known: Vec<_> = known.lines().map(|line| Json::parse(line).unwrap()).collect();
    let forecasts = rows(&october, "forecasts");
    assert_eq!((word(&october, &["data", "scored"]), forecasts.len()), ("6", 6));
    for row in forecasts {
        let same = |line: &&Json| {
            word(line, &["series"]) == word(row, &["series"]) && word(line, &["target_period"]) == "2026-10"
        };
        let line = known.iter().find(same).unwrap();
        let still = word(row, &["learning_protocol"]).contains("persistence");
        let (digest, score) =
            if still { ("baseline_sha256", "baseline_score") } else { ("candidate_sha256", "project_score") };
        assert_eq!(word(row, &["digest"]), word(line, &[digest]));
        assert_eq!(word(row, &["score"]), word(row, &[score]));
        assert_eq!(word(row, &["source_sha256"]), word(line, &["snapshot_sha256"]));
    }
    let methods = rows(&october, "methods");
    let forecast = methods.iter().find(|row| !word(row, &["learning_protocol"]).contains("persistence")).unwrap();
    let fields = ["scored", "mean_score", "project_mean_score", "baseline_mean_score", "better_than_baseline"];
    // (0.0735674 + 0.4382709 + 0.0560835) / 3 and (0.1681439 + 0.2484999 + 0.1403541) / 3
    let wanted = ["3", "0.189307", "0.189307", "0.185666", "2"];
    assert_eq!((methods.len(), fields.map(|field| word(forecast, &[field]))), (2, wanted));
    assert_eq!((word(forecast, &["figure_inside_range"]), word(forecast, &["better_than_project"])), ("2", "0"));

    // The whole ledger: November's producer prices have no first print, and December's figures are not out.
    let examples = Verb::ForecastResults.spec().examples;
    let all = run(examples[0]);
    let missed: Vec<_> = rows(&all, "not_scored").iter().filter(|row| word(row, &["period"]) == "2026-11").collect();
    let missed: Vec<_> = missed.iter().filter(|row| word(row, &["lane"]) == "RL-CON-03").collect();
    assert_eq!(missed.len(), 2);
    for row in missed {
        let said = [&["why"], &["settlement"], &["forecasts"], &["cutoff"]].map(|path| word(row, path));
        assert_eq!(said, ["NoFigure", "Missed", "6", "2026-12-13T13:30:00.000000Z"]);
    }
    // Every forecast is in one of the two lists, and none was late or unsigned.
    let left: usize =
        rows(&all, "not_scored").iter().map(|row| word(row, &["forecasts"]).parse::<usize>().unwrap()).sum();
    let scored: usize = word(&all, &["data", "scored"]).parse().unwrap();
    let held = tapes.map(|tape| fs::read_to_string(root().join(tape)).unwrap().lines().count());
    assert_eq!(scored + left, held.iter().sum::<usize>());
    // The second example asks for one lane and one month: all of that tape, with a score or without.
    let one = run(examples[1]);
    let waiting = rows(&one, "not_scored").iter().map(|row| {
        assert_eq!((word(row, &["lane"]), word(row, &["period"])), ("RL-CON-04", "2026-11"));
        word(row, &["forecasts"]).parse::<usize>().unwrap()
    });
    assert_eq!(word(&one, &["data", "scored"]).parse::<usize>().unwrap() + waiting.sum::<usize>(), held[2]);
    let whys = rows(&all, "not_scored").iter().map(|row| word(row, &["why"]));
    assert!(whys.clone().all(|why| ["NotSettledYet", "NoFigure"].contains(&why)), "{:?}", whys.collect::<Vec<_>>());
    // Nothing was written.
    let after = fconc(&["ledger", "verify", "--store", &store], 0);
    assert_eq!(at(&after, &["data", "checkpoint"]), at(&before, &["data", "checkpoint"]));
    assert_eq!(at(&all, &["data", "checkpoint"]), at(&before, &["data", "checkpoint"]));
}

#[test]
fn a_forecast_that_was_not_signed_gets_no_score() {
    let scratch = Scratch::new("unsigned");
    // The project's own lines without their timestamps.
    let (tape, store) = (scratch.path("rl-con-07-rmx.jsonl"), scratch.path("cell"));
    fs::copy(root().join(TAPE), &tape).unwrap();
    fs::write(scratch.path("rl-con-07-rmx.witness.jsonl"), "").unwrap();
    import(&tape, &store);
    let answer = fconc(&["forecast", "results", "--store", &store, "--period", "2026-10"], 0);
    assert_eq!((word(&answer, &["data", "scored"]), rows(&answer, "methods").len()), ("0", 0));
    let left: Vec<_> = rows(&answer, "not_scored").iter().map(|row| word(row, &["why"])).collect();
    assert_eq!(left, ["Unwitnessed", "Unwitnessed"]);

    // Somebody else's forecasts, signed in time, are in the same answer.
    let (artifact, tokens) = ("fixtures/forecast/round_guess.json", "fixtures/forecast/round_guess");
    let register = ["forecast", "register", "--lane", "RL-CON-04", "--period", "2026-11", "--artifact", artifact];
    fconc(&[&register[..], &["--tokens", tokens, "--store", &store]].concat(), 0);
    let own = fconc(&["forecast", "results", "--store", &store, "--lane", "RL-CON-04"], 0);
    let scored: usize = word(&own, &["data", "scored"]).parse().unwrap();
    let waiting: usize =
        rows(&own, "not_scored").iter().map(|row| word(row, &["forecasts"]).parse::<usize>().unwrap()).sum();
    // Census publishes the figure on 4 January 2027. A build that knows it scores both.
    assert_eq!(scored + waiting, 2);
}

#[test]
fn what_cannot_be_read_or_is_not_there_is_said() {
    let scratch = Scratch::new("errors");
    let store = scratch.path("cell");
    fconc(&["forecast", "results", "--store", &store], 5);
    fconc(&["forecast", "results"], 2);
    import(TAPE, &store);
    // A lane or a period that the ledger lacks is a slip more often than a question.
    let none = fconc(&["forecast", "results", "--store", &store, "--lane", "RL-CON-7"], 2);
    let said = word(&none, &["data", "error"]);
    assert!(said.contains("RL-CON-07") && said.contains("2026-10"), "{said}");
    fconc(&["forecast", "results", "--store", &store, "--period", "2026-13"], 2);

    let journal = Path::new(&store).join("journal");
    let mut bytes = fs::read(&journal).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    fs::write(&journal, bytes).unwrap();
    let damaged = fconc(&["forecast", "results", "--store", &store], 8);
    assert_eq!(word(&damaged, &["refusal", "code"]), "FCONC-REF-222");
}
