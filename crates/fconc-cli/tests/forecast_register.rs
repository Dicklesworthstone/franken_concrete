//! `forecast register` with the example in `fixtures/forecast`: two forecasts and DigiCert's own answers for them.
//!
//! `tools/week1/register_example.py` made the same lines with other code before this command existed and had their
//! digests signed. The answers are kept under those digests, so the command finds them only if it makes the same bytes.

use fconc_core::gaterec::json::Json;
use fconc_core::sha256::sha256;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ARTIFACT: &str = "fixtures/forecast/round_guess.json";
const TOKENS: &str = "fixtures/forecast/round_guess";

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("fconc-register-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).into_os_string().into_string().unwrap()
    }

    /// The example with one text changed.
    fn changed(&self, name: &str, old: &str, new: &str) -> String {
        let text = fs::read_to_string(root().join(ARTIFACT)).unwrap();
        assert_eq!(text.matches(old).count(), 1, "{old}");
        let path = self.path(name);
        fs::write(&path, text.replace(old, new)).unwrap();
        path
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

fn register(artifact: &str, more: &[&str], exit: i32) -> Json {
    let mut args = vec!["forecast", "register", "--lane", "RL-CON-04", "--period", "2026-11", "--artifact", artifact];
    args.extend_from_slice(more);
    fconc(&args, exit)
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

fn rows(value: &Json) -> &[Json] {
    let Json::Arr(rows) = at(value, &["data", "forecasts"]) else { panic!("{value:?}") };
    rows
}

fn standings(value: &Json) -> [&str; 3] {
    ["counted", "late", "unwitnessed"].map(|key| word(value, &["data", key]))
}

#[test]
fn the_example_is_what_was_signed_and_counts() {
    let bare = register(ARTIFACT, &[], 0);
    assert_eq!(standings(&bare), ["0", "0", "2"]);
    assert_eq!(word(&bare, &["data", "cutoff"]), "2027-01-02T15:00:00.000000Z");
    assert_eq!(at(&bare, &["data", "release", "on_tape"]), &Json::Bool(true));
    assert_eq!(
        (at(&bare, &["data", "kept"]), at(&bare, &["world", "effects_real"])),
        (&Json::Null, &Json::Bool(false))
    );
    let given = fs::read(root().join(ARTIFACT)).unwrap();
    let digest: String = sha256(&given).iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(word(&bare, &["data", "input_digest"]), digest);

    let kept: BTreeSet<_> = fs::read_dir(root().join(TOKENS))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    let made: BTreeSet<_> = rows(&bare).iter().map(|row| format!("{}.tsr", word(row, &["digest"]))).collect();
    assert_eq!(made, kept, "the command and register_example.py make the same lines");

    let signed = register(ARTIFACT, &["--tokens", TOKENS], 0);
    assert_eq!(standings(&signed), ["2", "0", "0"]);
    for (before, after) in rows(&bare).iter().zip(rows(&signed)) {
        assert_eq!((word(before, &["standing"]), at(before, &["signed_by"])), ("Unwitnessed", &Json::Null));
        // The authority gives whole seconds, 18:38:52, so it signed before the next one.
        assert_eq!(
            (word(after, &["standing"]), word(after, &["signed_by"])),
            ("Counted", "2026-12-26T18:38:53.000000Z")
        );
        for key in ["series", "digest", "request", "line"] {
            assert_eq!(at(before, &[key]), at(after, &[key]), "{key}");
        }
    }
}

#[test]
fn a_ledger_keeps_them_beside_the_projects_own_and_takes_no_second_version() {
    let scratch = Scratch::new("store");
    let store = scratch.path("cell");
    let first = register(ARTIFACT, &["--store", &store], 0);
    let kept = |value: &Json| {
        ["created", "added_registrations", "added_timestamps", "already_held"].map(|key| {
            match at(value, &["data", "kept", key]) {
                Json::Bool(made) => made.to_string(),
                Json::Str(count) => count.clone(),
                other => panic!("{key}: {other:?}"),
            }
        })
    };
    assert_eq!((kept(&first), standings(&first)), (["true", "2", "0", "0"].map(str::to_owned), ["0", "0", "2"]));
    // The authority's answers may come later.
    let later = register(ARTIFACT, &["--store", &store, "--tokens", TOKENS], 0);
    assert_eq!((kept(&later), standings(&later)), (["false", "0", "2", "2"].map(str::to_owned), ["2", "0", "0"]));
    // The ledger knows them from then on.
    let again = register(ARTIFACT, &["--store", &store], 0);
    assert_eq!((kept(&again), standings(&again)), (["false", "0", "0", "2"].map(str::to_owned), ["2", "0", "0"]));
    assert_eq!(at(&again, &["data", "kept", "checkpoint"]), at(&later, &["data", "kept", "checkpoint"]));

    // Other numbers by the same method for the same month, however good the reason.
    let other = scratch.changed("other.json", "\"value\": \"0.05\"", "\"value\": \"0.04\"");
    let refused = register(&other, &["--store", &store], 8);
    assert_eq!(word(&refused, &["refusal", "code"]), "FCONC-REF-222");
    assert!(word(&refused, &["refusal", "what"]).contains("already has another forecast"), "{refused:?}");
    // By another method they are another forecast.
    let method = scratch.changed("method.json", "round-guess-v1", "round-guess-v2");
    assert_eq!(kept(&register(&method, &["--store", &store], 0))[1], "2");

    let tape = "archive/forecasts/rl-con-04.jsonl";
    let imported = fconc(&["forecast", "import-preledger", "--tape", tape, "--store", &store], 0);
    let Json::Arr(lanes) = at(&imported, &["data", "lanes"]) else { panic!("{imported:?}") };
    let own = fs::read_to_string(root().join(tape)).unwrap().lines().count();
    assert_eq!(word(&lanes[0], &["registrations"]), (own + 4).to_string());
    assert_eq!(
        (word(&lanes[0], &["counted"]), word(&lanes[0], &["unwitnessed"])),
        ((own + 2).to_string().as_str(), "2")
    );
    fconc(&["ledger", "verify", "--store", &store], 0);
}

#[test]
fn what_was_late_or_does_not_belong_never_counts() {
    let scratch = Scratch::new("refusals");
    let refusal = |value: &Json| word(value, &["refusal", "code"]).to_owned();

    // Written after the cutoff: kept as what it is.
    let late = scratch.changed("late.json", "2026-12-26T18:38:51Z", "2027-01-03T09:00:00Z");
    assert_eq!(standings(&register(&late, &[], 0)), ["0", "2", "0"]);
    // A changed forecast has another digest, so no answer of the authority is found for it.
    let changed = scratch.changed("changed.json", "\"value\": \"0.08\"", "\"value\": \"0.09\"");
    let one = register(&changed, &["--tokens", TOKENS], 0);
    assert_eq!(standings(&one), ["1", "0", "1"]);

    // The two answers under each other's names.
    let bare = register(ARTIFACT, &[], 0);
    let digests: Vec<_> = rows(&bare).iter().map(|row| word(row, &["digest"]).to_owned()).collect();
    let swapped = scratch.path("swapped");
    fs::create_dir(&swapped).unwrap();
    for (from, to) in [(0, 1), (1, 0)] {
        let answer = root().join(TOKENS).join(format!("{}.tsr", digests[from]));
        fs::copy(answer, Path::new(&swapped).join(format!("{}.tsr", digests[to]))).unwrap();
    }
    let store = scratch.path("unused");
    let wrong = register(ARTIFACT, &["--tokens", &swapped, "--store", &store], 8);
    assert_eq!(refusal(&wrong), "FCONC-REF-222");
    // What a web server says instead of an answer.
    fs::write(Path::new(&swapped).join(format!("{}.tsr", digests[0])), "<html>").unwrap();
    assert_eq!(refusal(&register(ARTIFACT, &["--tokens", &swapped, "--store", &store], 8)), "FCONC-REF-222");
    // A folder without any answer for them is a mistake and no forecast without a timestamp.
    register(ARTIFACT, &["--tokens", "fixtures/forecast", "--store", &store], 2);
    register(ARTIFACT, &["--tokens", &scratch.path("missing"), "--store", &store], 2);

    let series = scratch.changed("series.json", "C30:Office", "C30:Offices");
    assert_eq!(refusal(&register(&series, &["--store", &store], 3)), "FCONC-REF-216");
    let crossed = scratch.changed("crossed.json", "\"value\": \"0.05\"", "\"value\": \"0.09\"");
    assert_eq!(refusal(&register(&crossed, &["--store", &store], 3)), "FCONC-REF-244");
    let number = scratch.changed("number.json", "\"value\": \"0.05\"", "\"value\": \"5%\"");
    assert_eq!(refusal(&register(&number, &["--store", &store], 3)), "FCONC-REF-175");
    let double = scratch.changed("double.json", "\"forecaster\":", "\"forecaster\": \"a\",\n  \"forecaster\":");
    assert_eq!(refusal(&register(&double, &["--store", &store], 3)), "FCONC-REF-175");
    register(&scratch.path("none.json"), &["--store", &store], 5);
    fconc(&["forecast", "register", "--lane", "RL-CON-05", "--period", "2026-11", "--artifact", ARTIFACT], 2);
    fconc(&["forecast", "register", "--lane", "RL-CON-04", "--period", "2031-02", "--artifact", ARTIFACT], 2);
    fconc(&["forecast", "register", "--lane", "RL-CON-04", "--artifact", ARTIFACT], 2);
    assert!(!Path::new(&store).exists());
}

#[test]
fn the_program_itself_lists_the_lanes_and_their_series() {
    let shown = fconc(&["robot-docs", "file", "archive/forecasts/terms.json"], 0);
    let terms = Json::parse(word(&shown, &["data", "text"])).unwrap();
    let Json::Arr(lanes) = at(&terms, &["lanes"]) else { panic!("no lanes") };
    let help = fconc(&["robot-docs", "forecast", "register"], 0);
    let Json::Arr(arguments) = at(&help, &["data", "arguments"]) else { panic!("{help:?}") };
    let named = format!("{:?}", arguments[0]);
    for entry in lanes {
        assert!(named.contains(word(entry, &["lane"])), "the help of --lane does not name {}", word(entry, &["lane"]));
    }
}
