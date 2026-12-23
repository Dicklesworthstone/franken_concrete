//! `forecast import-preledger` on the project's own tapes: what it adds, what it answers, and that a wrong line adds
//! nothing.

use fconc_core::gaterec::json::Json;
use fconc_core::sha256::sha256;
use fconc_wire::verbs::Verb;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("fconc-import-{name}-{}", std::process::id()));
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

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} of {path:?}")))
}

fn import(tape: &str, store: &str, exit: i32) -> Json {
    fconc(&["forecast", "import-preledger", "--tape", tape, "--store", store], exit)
}

fn number(value: &Json, key: &str) -> usize {
    match at(value, &["data", key]) {
        Json::Str(text) => text.parse().unwrap(),
        other => panic!("{key}: {other:?}"),
    }
}

#[test]
fn the_registry_s_example_keeps_a_tape_and_a_second_run_adds_nothing() {
    let scratch = Scratch::new("example");
    let store = scratch.path("cell");
    let example = Verb::ForecastImportPreledger.spec().examples[0];
    let words: Vec<_> =
        example.split(' ').skip(1).map(|word| if word == "./forecast-cell" { store.as_str() } else { word }).collect();
    assert!(words.contains(&store.as_str()), "{example}");
    let first = fconc(&words, 0);
    let tape = fs::read(root().join("archive/forecasts/rl-con-04.jsonl")).unwrap();
    let rows = tape.split(|byte| *byte == b'\n').filter(|line| !line.is_empty()).count();

    assert_eq!(at(&first, &["data", "created"]), &Json::Bool(true));
    assert_eq!((number(&first, "added_registrations"), number(&first, "already_held")), (rows, 0));
    assert!(number(&first, "added_timestamps") >= rows);
    let digest: String = sha256(&tape).iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(at(&first, &["data", "input_digest"]), &Json::str(&digest));
    // The compiled-in list of lanes was made from this very tape.
    assert_eq!(at(&first, &["data", "replayed"]), &Json::Bool(true));
    let Json::Arr(lanes) = at(&first, &["data", "lanes"]) else { panic!("{first:?}") };
    let count = Json::str(&rows.to_string());
    assert_eq!((lanes.len(), lanes[0].get("lane")), (1, Some(&Json::str("RL-CON-04"))));
    assert_eq!((lanes[0].get("registrations"), lanes[0].get("counted")), (Some(&count), Some(&count)));
    assert_eq!(
        at(&first, &["world", "clock", "charge_rule"]),
        &Json::str("registries/action_classes.toml#local_import.charged_latency")
    );
    assert_eq!(at(&first, &["world", "effects_real"]), &Json::Bool(false));

    let Json::Obj(fields) = at(&first, &["data"]) else { panic!("{first:?}") };
    let schema = fconc(&["robot-docs", "schema", Verb::ForecastImportPreledger.spec().output_schema], 0);
    let Json::Arr(documented) = at(&schema, &["data", "fields"]) else { panic!("{schema:?}") };
    let given: Vec<_> = fields.iter().map(|(name, _)| Json::str(name)).collect();
    assert_eq!(&given, documented, "the answer has the fields that robot-docs lists");

    let second = fconc(&words, 0);
    assert_eq!(at(&second, &["data", "created"]), &Json::Bool(false));
    assert_eq!((number(&second, "added_registrations"), number(&second, "added_timestamps")), (0, 0));
    assert_eq!(at(&second, &["data", "checkpoint"]), at(&first, &["data", "checkpoint"]));
    let verified = fconc(&["ledger", "verify", "--store", &store], 0);
    assert_eq!(at(&verified, &["data", "checkpoint"]), at(&first, &["data", "checkpoint"]));
}

#[test]
fn a_wrong_line_or_a_wrong_file_imports_nothing() {
    let scratch = Scratch::new("refusals");
    let store = scratch.path("cell");
    let read = |name: &str| fs::read_to_string(root().join("archive/forecasts").join(name)).unwrap();
    let (tape, witnesses) = (read("rl-con-04.jsonl"), read("rl-con-04.witness.jsonl"));
    let copy = scratch.path("copy.jsonl");
    let beside = scratch.path("copy.witness.jsonl");
    fs::write(&beside, &witnesses).unwrap();

    // One digit of one forecast.
    let changed = tape.replacen("\"level\":\"0.5\",\"value\":\"", "\"level\":\"0.5\",\"value\":\"1", 1);
    assert_ne!(changed, tape);
    fs::write(&copy, changed).unwrap();
    let refused = import(&copy, &store, 8);
    assert_eq!(at(&refused, &["refusal", "code"]), &Json::str("FCONC-REF-222"));
    assert_eq!(at(&refused, &["effect_state", "state"]), &Json::str("none"));
    assert!(!Path::new(&store).exists());

    // Half of the tape is a tape, but no longer the one that the lane's reader accepted; the timestamps of the other
    // half belong to nothing on it.
    let half: String = tape.split_inclusive('\n').take(tape.lines().count() / 2).collect();
    fs::write(&copy, &half).unwrap();
    assert_eq!(at(&import(&copy, &store, 8), &["refusal", "code"]), &Json::str("FCONC-REF-222"));
    fs::write(&beside, "").unwrap();
    let kept = import(&copy, &store, 0);
    assert_eq!(at(&kept, &["data", "replayed"]), &Json::Bool(false));
    let Json::Arr(lanes) = at(&kept, &["data", "lanes"]) else { panic!("{kept:?}") };
    assert_eq!(lanes[0].get("counted"), Some(&Json::str("0")));
    assert_eq!(lanes[0].get("unwitnessed"), Some(&Json::str(&half.lines().count().to_string())));

    // The sealed test designs, a missing file, a folder, and a tape whose witness file must be named.
    let unused = scratch.path("unused");
    import("archive/forecasts/day1.jsonl", &unused, 2);
    import(&scratch.path("missing.jsonl"), &unused, 5);
    let unnamed = scratch.path("tape");
    fs::write(&unnamed, &tape).unwrap();
    import(&unnamed, &unused, 2);
    fs::create_dir(scratch.path("folder.jsonl")).unwrap();
    import(&scratch.path("folder.jsonl"), &unused, 2);
    fconc(&["forecast", "import-preledger", "--tape", &copy], 2);
    fconc(&["forecast", "import-preledger", "--tape", &copy, "--store", &unused, "--apply"], 2);
    assert!(!Path::new(&unused).exists());
    let named = fconc(
        &[
            "forecast",
            "import-preledger",
            "--tape",
            &unnamed,
            "--store",
            &unused,
            "--witnesses",
            "archive/forecasts/rl-con-04.witness.jsonl",
        ],
        0,
    );
    assert_eq!(at(&named, &["data", "replayed"]), &Json::Bool(true));

    // Bytes that an interrupted append left behind must be dealt with first.
    let mut journal = fs::OpenOptions::new().append(true).open(Path::new(&unused).join("journal")).unwrap();
    std::io::Write::write_all(&mut journal, b"stray").unwrap();
    drop(journal);
    let interrupted = import("archive/forecasts/rl-con-04.jsonl", &unused, 6);
    assert_eq!(at(&interrupted, &["refusal", "code"]), &Json::str("FCONC-REF-240"));
    assert_eq!(at(&interrupted, &["effect_state", "state"]), &Json::str("partial_recoverable"));
}
