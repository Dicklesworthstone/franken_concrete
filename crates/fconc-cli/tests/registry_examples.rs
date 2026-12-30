//! GATE-SPEC-EXEC-01, its FMT-VERBS-1 leg (plan §36.2; IR-22): every example in `registries/verbs.toml` runs on the
//! real `fconc` binary, and its response decodes under the contract the registry and the robot docs publish.
//!
//! For each example:
//! - the envelope carries exactly the fields `fconc robot-docs schema FMT-ENV-1` documents;
//! - it names the example's verb, and its `exit` equals the process exit;
//! - the exit is one of the verb's registered exit classes, and never 2: an example the CLI cannot parse is broken;
//! - a refusal is one of the verb's registered refusals;
//! - on success, and on a degraded answer (exit 4), `data` carries exactly the fields `fconc robot-docs schema <output
//!   schema>` documents: the fields every answer has, with whole groups of the `conditional_fields`; or, where the docs
//!   list `variants`, the fields of the variant that `data.schema` names. Only `robot-docs` itself lists none.
//!
//! Every input schema lists the arguments or the fields of the input, unless the verb takes none.
//!
//! Every documented group and variant is met at least once, by an example or by `ALSO`.
//!
//! Every example is also run with one certain mistake at a time: an option misspelled, doubled or unknown, a word too
//! many, an unknown field in the input file, a number without its quotes. Each must be refused, and the refusal must
//! name what was wrong. A new command comes under this test with its first example.
//!
//! FX-SPEC-MUT-01 (plan §36.2 rule 10): planted registry mutations (a unit renamed in an example, an exit class
//! dropped, an output schema swapped) run through the same check on the same binary, and each must fail it. The
//! mutations are made to the generated `VerbSpec` in memory; that `registries/verbs.toml` and the generated
//! `verbs.rs` agree is checked separately (`tools/gen_verbs.py --check`, run by `xtask/tests/python_tools.rs` and CI).
//!
//! Seven ledger verbs' examples need a store or a backup on disk; `ledger_cli.rs` and, for `ledger anchor`,
//! `ledger_anchor.rs` run them against such a store. The example of `forecast import-preledger` makes one;
//! `preledger.rs` runs it in a folder of its own. Every live
//! example response and the committed `FX-ENV-EX-01` / `FX-ENV-EPI-01` fixtures are also strictly decoded through
//! `fconc_wire::decode::decode_envelope` (`FMT-ENV-1`).

use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use fconc_wire::verbs::{ALL, Verb, VerbSpec};
use std::collections::BTreeSet;
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Verbs whose examples need a ledger store on disk, or make one (see the module comment).
const NEEDS_STORE: [&str; 9] = [
    "ledger verify",
    "ledger restore-verify",
    "ledger anchor",
    "ledger recover",
    "ledger recover-apply",
    "ledger backup",
    "ledger restore",
    "forecast import-preledger",
    "forecast results",
];

// The registry examples use plain tokens and single-quoted list arguments; no shell runs them.
fn example_words(example: &str) -> Vec<String> {
    let mut quoted = false;
    let mut word = String::new();
    let mut words = Vec::new();
    for character in example.chars() {
        if character == '\'' {
            quoted = !quoted;
        } else if character.is_whitespace() && !quoted {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        } else {
            word.push(character);
        }
    }
    assert!(!quoted, "unclosed quote in {example:?}");
    if !word.is_empty() {
        words.push(word);
    }
    words
}

fn fconc(args: &[String]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(args)
        .output()
        .expect("fconc runs");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 stdout");
    (output.status.code().expect("fconc exits with a code"), stdout)
}

fn keys(value: Option<&Json>) -> Option<BTreeSet<String>> {
    match value? {
        Json::Obj(fields) => Some(fields.iter().map(|(key, _)| key.clone()).collect()),
        _ => None,
    }
}

/// The one output whose fields the robot docs don't list: their own, which differ from topic to topic.
const NO_FIELDS: &str = "FMT-ROBOT-DOCS-OUT-1";

/// What the binary documents about one output's fields.
#[derive(Default)]
struct Fields {
    always: BTreeSet<String>,
    /// Groups that appear only in some cases, each whole.
    sometimes: Vec<BTreeSet<String>>,
    /// The other shapes of this output, by the `schema` that each one names.
    variants: Vec<(String, BTreeSet<String>)>,
}

impl Fields {
    fn exactly(names: &[&str]) -> Self {
        Self { always: names.iter().map(|name| (*name).to_owned()).collect(), ..Self::default() }
    }

    /// Every way `data` departs from these fields. `met` gets a line for each group and variant that it has.
    fn check(&self, id: &str, data: &Json, degraded: bool, met: &mut BTreeSet<String>) -> Vec<String> {
        let Some(mut got) = keys(Some(data)) else { return vec![format!("data fields: {id} documents an object")] };
        let mut out = Vec::new();
        if got.remove("degraded_reason") != degraded {
            out.push(format!("data fields: degraded_reason goes with exit 4 and with nothing else; got {got:?}"));
        }
        if !self.variants.is_empty() {
            let schema = data.get("schema");
            match self.variants.iter().find(|(name, _)| schema == Some(&Json::str(name))) {
                Some((name, fields)) if *fields == got => {
                    met.insert(format!("{id} variant {name}"));
                }
                Some((name, fields)) => out.push(format!("data fields {got:?}; {id} documents {fields:?} for {name}")),
                None => out.push(format!("data fields: {id} has no variant {schema:?}")),
            }
            return out;
        }
        let missing: Vec<_> = self.always.difference(&got).collect();
        let mut rest: BTreeSet<_> = got.difference(&self.always).cloned().collect();
        for group in self.sometimes.iter().filter(|group| group.is_subset(&got)) {
            rest.retain(|name| !group.contains(name));
            met.insert(format!("{id} group {group:?}"));
        }
        if !(missing.is_empty() && rest.is_empty()) {
            out.push(format!("data fields: {id} documents {missing:?}, not printed, and does not document {rest:?}"));
        }
        out
    }

    /// A line for each group and variant, as `check` writes them.
    fn cases(&self, id: &str) -> Vec<String> {
        let variants = self.variants.iter().map(|(name, _)| format!("{id} variant {name}"));
        variants.chain(self.sometimes.iter().map(|group| format!("{id} group {group:?}"))).collect()
    }
}

/// The names in a list of strings.
fn names(id: &str, list: Option<&Json>) -> BTreeSet<String> {
    let Some(Json::Arr(items)) = list else { panic!("{id}: the robot docs carry no fields list: {list:?}") };
    let name = |item: &Json| match item {
        Json::Str(name) => name.clone(),
        other => panic!("{id}: a documented field is not a string: {other:?}"),
    };
    items.iter().map(name).collect()
}

/// What `fconc robot-docs schema ID` says about the fields.
fn documented(id: &str) -> Fields {
    let (exit, stdout) = fconc(&["robot-docs".to_owned(), "schema".to_owned(), id.to_owned()]);
    assert_eq!(exit, 0, "fconc robot-docs schema {id}: {stdout}");
    let envelope = Json::parse(stdout.trim()).expect("one JSON envelope");
    let data = envelope.get("data").expect("data");
    let rows = |key: &str| match data.get(key) {
        Some(Json::Arr(rows)) => rows.clone(),
        None => Vec::new(),
        other => panic!("{id}: {key} is not a list: {other:?}"),
    };
    let schema = |row: &Json| match row.get("schema") {
        Some(Json::Str(name)) => name.clone(),
        other => panic!("{id}: a variant without a schema: {other:?}"),
    };
    Fields {
        always: names(id, data.get("fields")),
        sometimes: rows("conditional_fields").iter().map(|row| names(id, row.get("fields"))).collect(),
        variants: rows("variants").iter().map(|row| (schema(row), names(id, row.get("fields")))).collect(),
    }
}

/// Every way one example's response departs from its published contract.
fn departures(
    spec: &VerbSpec,
    exit: i32,
    stdout: &str,
    envelope: &BTreeSet<String>,
    data: &Fields,
    met: &mut BTreeSet<String>,
) -> Vec<String> {
    let Ok(value) = Json::parse(stdout.trim()) else {
        return vec!["stdout is not one JSON value".to_owned()];
    };
    let mut out = Vec::new();
    if let Err(err) = decode_envelope(stdout.trim()) {
        out.push(format!("FMT-ENV-1 strict decode failed: {err}"));
    }
    let got = keys(Some(&value));
    if got.as_ref() != Some(envelope) {
        out.push(format!("envelope fields {got:?}; FMT-ENV-1 documents {envelope:?}"));
    }
    if value.get("verb") != Some(&Json::str(spec.name)) {
        out.push(format!("verb {:?}, not {:?}", value.get("verb"), spec.name));
    }
    if value.get("exit") != Some(&Json::Int(i128::from(exit))) {
        out.push(format!("envelope exit {:?}, process exit {exit}", value.get("exit")));
    }
    if exit == 2 || !u8::try_from(exit).is_ok_and(|code| spec.exits.contains(&code)) {
        out.push(format!("exit {exit}; the registry allows {:?} and an example never exits 2", spec.exits));
    }
    match value.get("refusal") {
        Some(Json::Null) => {}
        Some(refusal) => {
            let code = refusal.get("code");
            if !spec.refusals.iter().any(|n| code == Some(&Json::Str(format!("FCONC-REF-{n:03}")))) {
                out.push(format!("refusal {code:?} is not registered for {}", spec.name));
            }
        }
        None => out.push("no refusal field".to_owned()),
    }
    if carries_data(&value) && spec.output_schema != NO_FIELDS {
        let got = value.get("data").unwrap_or(&Json::Null);
        out.extend(data.check(spec.output_schema, got, exit == 4, met));
    }
    out
}

/// A refusal has no result to check; a degraded answer has one.
fn carries_data(response: &Json) -> bool {
    ["ok", "degraded"].iter().any(|status| response.get("status") == Some(&Json::str(status)))
}

/// What running some examples found.
#[derive(Default)]
struct Ran {
    examples: usize,
    /// Answers whose data fields were checked.
    checked_data: usize,
    /// The documented groups and variants that some answer had.
    met: BTreeSet<String>,
    departures: Vec<String>,
}

impl Ran {
    fn add(&mut self, other: Self) {
        self.examples += other.examples;
        self.checked_data += other.checked_data;
        self.met.extend(other.met);
        self.departures.extend(other.departures);
    }
}

/// Runs every example of one verb.
fn run_examples(spec: &VerbSpec, envelope: &BTreeSet<String>) -> Ran {
    let data = documented(spec.output_schema);
    let mut ran = Ran::default();
    for example in spec.examples {
        let words = example_words(example);
        assert_eq!(words.first().map(String::as_str), Some("fconc"), "{example}");
        let (exit, stdout) = fconc(&words[1..]);
        ran.examples += 1;
        ran.checked_data += usize::from(
            spec.output_schema != NO_FIELDS && Json::parse(stdout.trim()).is_ok_and(|value| carries_data(&value)),
        );
        let found = departures(spec, exit, &stdout, envelope, &data, &mut ran.met);
        ran.departures.extend(found.into_iter().map(|p| format!("`{example}`: {p}")));
    }
    ran
}

/// Two answers that no example shows: the pivots run out with a feasible recipe in hand (exit 4).
const ALSO: [(Verb, &str); 2] =
    [(Verb::MixSolve, "fixtures/mix/absolute_volume.json"), (Verb::RawmixSolve, "fixtures/rawmix/outer_box.json")];

/// Lowers the fixture's pivot limit to the first one that leaves a feasible recipe, and checks that answer.
fn run_out_of_pivots(verb: Verb, fixture: &str, envelope: &BTreeSet<String>) -> Ran {
    let spec = verb.spec();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let scenario = std::fs::read_to_string(format!("{root}/{fixture}")).expect("the fixture is there");
    let (before, after) = scenario.split_once("\"max_pivots\": \"").expect("the fixture limits its pivots");
    let after = after.split_once('"').expect("a string ends").1;
    let path = std::env::temp_dir().join(format!("fconc-run-out-{}-{}.json", std::process::id(), spec.input_schema));
    let input = ["--input", path.to_str().expect("a UTF-8 folder for temporary files")];
    let words: Vec<String> = spec.name.split(' ').chain(input).map(str::to_owned).collect();
    for pivots in 1..=128 {
        std::fs::write(&path, format!("{before}\"max_pivots\": \"{pivots}\"{after}")).expect("the scenario is written");
        let (exit, stdout) = fconc(&words);
        if exit == 4 && Json::parse(stdout.trim()).is_ok_and(|value| carries_data(&value)) {
            let mut ran = Ran { examples: 1, checked_data: 1, ..Ran::default() };
            let data = documented(spec.output_schema);
            let found = departures(spec, exit, &stdout, envelope, &data, &mut ran.met);
            ran.departures = found.into_iter().map(|p| format!("{} at {pivots} pivots: {p}", spec.name)).collect();
            std::fs::remove_file(&path).expect("the scenario is removed");
            return ran;
        }
    }
    panic!("{}: no pivot limit up to 128 leaves a feasible recipe that is not proved cheapest", spec.name);
}

#[test]
fn only_an_input_without_arguments_has_no_fields() {
    for spec in ALL.iter().map(|verb| verb.spec()) {
        let input = documented(spec.input_schema);
        assert_eq!(input.always.is_empty(), spec.arguments.is_empty(), "{}", spec.input_schema);
        let output = documented(spec.output_schema);
        assert_eq!(output.always.is_empty(), spec.output_schema == NO_FIELDS, "{}", spec.output_schema);
    }
}

/// The commands share nothing, so four run at a time.
#[test]
fn every_registry_example_runs_and_decodes_under_its_published_contract() {
    let envelope = documented("FMT-ENV-1").always;
    assert!(envelope.contains("data") && envelope.contains("refusal"), "{envelope:?}");
    let (skipped, verbs): (Vec<_>, Vec<_>) =
        ALL.iter().map(|verb| verb.spec()).partition(|spec| NEEDS_STORE.contains(&spec.name));
    let next = AtomicUsize::new(0);
    let total = Mutex::new(Ran::default());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(spec) = verbs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let ran = run_examples(spec, &envelope);
                    total.lock().unwrap().add(ran);
                }
            });
        }
    });
    let mut total = total.into_inner().unwrap();
    for (verb, fixture) in ALSO {
        total.add(run_out_of_pivots(verb, fixture, &envelope));
    }
    total.departures.sort();
    let listed = total.departures.join("\n");
    assert!(
        total.departures.is_empty(),
        "{} departures over {} examples:\n{listed}",
        total.departures.len(),
        total.examples
    );
    let mut skipped: Vec<_> = skipped.iter().map(|spec| spec.name).collect();
    let mut needs_store = NEEDS_STORE;
    skipped.sort_unstable();
    needs_store.sort_unstable();
    assert_eq!(skipped, needs_store);
    let schemas: BTreeSet<_> = verbs.iter().map(|spec| spec.output_schema).collect();
    let unmet: Vec<_> =
        schemas.into_iter().flat_map(|id| documented(id).cases(id)).filter(|case| !total.met.contains(case)).collect();
    assert!(unmet.is_empty(), "documented cases that no answer had:\n{}", unmet.join("\n"));
    // 30 examples over 15 verbs on 2026-12-01; the 27 outside the ledger verbs run here. A floor, so that a registry
    // emptied of examples cannot pass.
    assert!(total.examples >= 27, "only {} examples ran", total.examples);
    assert!(total.checked_data >= 10, "only {} answers had documented data fields to check", total.checked_data);
}

/// One example with one certain mistake.
struct Mistake {
    words: Vec<String>,
    /// What the refusal has to name.
    wrong: String,
    /// The changed input file, removed after the run.
    file: Option<std::path::PathBuf>,
}

/// Takes the quotes off the first whole number of a document, and gives the name of its field.
fn unquote(value: &mut Json, field: &str) -> Option<String> {
    match value {
        Json::Str(text) => {
            let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
            let number = text.parse::<i128>().ok().filter(|_| digits)?;
            *value = Json::Int(number);
            Some(field.to_owned())
        }
        Json::Arr(items) => items.iter_mut().find_map(|item| unquote(item, field)),
        Json::Obj(fields) => fields.iter_mut().find_map(|(name, inner)| unquote(inner, name)),
        _ => None,
    }
}

/// Every certain mistake in the words of one example, and in the input files that they name.
fn mistakes(verb: &str, words: &[String]) -> Vec<Mistake> {
    static FILES: AtomicUsize = AtomicUsize::new(0);
    let mut found = Vec::new();
    let mut push = |words: Vec<String>, wrong: &str, file| {
        found.push(Mistake { words, wrong: wrong.to_owned(), file });
    };
    for (at, word) in words.iter().enumerate() {
        if word.starts_with("--") && word.len() > 2 {
            let mut misspelled = words.to_vec();
            misspelled[at].push('x');
            push(misspelled, &format!("{word}x"), None);
            let value = words.get(at + 1).filter(|value| !value.starts_with("--"));
            push(words.iter().chain([word]).chain(value).cloned().collect(), word, None);
        }
        // `robot-docs file` knows the examples' files by their names, and a certificate by its digest.
        if !word.ends_with(".json") || ["robot-docs", "replay"].contains(&verb) {
            continue;
        }
        let path = format!("{}/../../{word}", env!("CARGO_MANIFEST_DIR"));
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let document = Json::parse(&text).unwrap_or_else(|error| panic!("{word}: {error}"));
        let mut more = document.clone();
        let Json::Obj(fields) = &mut more else { panic!("{word} holds no object") };
        fields.push(("no_such_field".to_owned(), Json::str("1")));
        let mut bare = document;
        let number = unquote(&mut bare, "");
        for (changed, wrong) in [(more, Some("no_such_field".to_owned())), (bare, number)] {
            let Some(wrong) = wrong else { continue };
            let name = format!("fconc-wrong-{}-{}.json", std::process::id(), FILES.fetch_add(1, Ordering::Relaxed));
            let file = std::env::temp_dir().join(name);
            std::fs::write(&file, changed.encode()).expect("the changed file is written");
            let mut words = words.to_vec();
            words[at] = file.to_str().expect("a UTF-8 folder for temporary files").to_owned();
            push(words, &wrong, Some(file));
        }
    }
    for wrong in ["--no-such-option", "surplus"] {
        push(words.iter().cloned().chain([wrong.to_owned()]).collect(), wrong, None);
    }
    found
}

/// What is wrong with the answer to a mistake, if anything is.
fn passed_over(exit: i32, stdout: &str, wrong: &str) -> Option<String> {
    let (Ok(_), Ok(answer)) = (decode_envelope(stdout.trim()), Json::parse(stdout.trim())) else {
        return Some("the answer is not one envelope".to_owned());
    };
    if ![2, 3, 8].contains(&exit) || answer.get("exit") != Some(&Json::Int(i128::from(exit))) {
        return Some(format!("exit {exit}, and {:?} in the envelope", answer.get("exit")));
    }
    match answer.get("data").and_then(|data| data.get("error")) {
        Some(Json::Str(error)) if error.contains(wrong) => None,
        error => Some(format!("{wrong:?} is not named in {error:?}")),
    }
}

/// Whoever mistypes a command must learn it from the answer: a mistake that is passed over looks like an answer to what
/// was meant.
#[test]
fn a_certain_mistake_in_any_example_is_refused_by_name() {
    let mut runs = Vec::new();
    for spec in ALL.iter().map(|verb| verb.spec()).filter(|spec| !NEEDS_STORE.contains(&spec.name)) {
        for example in spec.examples {
            runs.extend(mistakes(spec.name, &example_words(example)[1..]));
        }
    }
    let next = AtomicUsize::new(0);
    let passed = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(Mistake { words, wrong, file }) = runs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let (exit, stdout) = fconc(words);
                    if let Some(file) = file {
                        std::fs::remove_file(file).expect("the changed file is removed");
                    }
                    if let Some(why) = passed_over(exit, &stdout, wrong) {
                        passed.lock().unwrap().push(format!("fconc {}: {why}", words.join(" ")));
                    }
                }
            });
        }
    });
    let mut passed = passed.into_inner().unwrap();
    passed.sort();
    assert!(passed.is_empty(), "{} of {} mistakes:\n{}", passed.len(), runs.len(), passed.join("\n"));
    assert!(runs.len() > 1_000, "only {} mistakes were tried", runs.len());
}

/// The test above must see an accepted mistake, an answer that does not say what was wrong, and one that is no envelope.
#[test]
fn a_mistake_that_is_passed_over_is_seen() {
    let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let (exit, answered) = fconc(&words("units convert --value 1 --from t --to kg"));
    assert_eq!(exit, 0, "{answered}");
    assert!(passed_over(exit, &answered, "surplus").is_some_and(|why| why.contains("exit 0")));
    let (exit, refused) = fconc(&words("units convert --value 1 --from t --to kg surplus"));
    assert_eq!((exit, passed_over(exit, &refused, "surplus")), (2, None));
    assert!(passed_over(exit, &refused, "sirplus").is_some_and(|why| why.contains("not named")));
    assert!(passed_over(3, &refused, "surplus").is_some_and(|why| why.contains("exit 3")));
    assert!(passed_over(exit, "", "surplus").is_some());
}

/// Rebuild an envelope with one change, so that `departures` must name it.
fn edited(stdout: &str, change: impl FnOnce(&mut Vec<(String, Json)>)) -> String {
    let Json::Obj(mut fields) = Json::parse(stdout.trim()).expect("one JSON envelope") else {
        panic!("not an object");
    };
    change(&mut fields);
    Json::Obj(fields).encode()
}

fn set(fields: &mut [(String, Json)], key: &str, value: Json) {
    fields.iter_mut().find(|(k, _)| k == key).unwrap_or_else(|| panic!("no {key}")).1 = value;
}

#[test]
fn a_response_that_departs_from_its_contract_is_named() {
    let spec = Verb::QualityCores.spec();
    let envelope = documented("FMT-ENV-1").always;
    let data = documented(spec.output_schema);
    assert!(data.always.contains("mean"), "{:?}", data.always);
    let (exit, stdout) = fconc(&example_words(spec.examples[0])[1..]);
    let found = |text: &str, exit: i32| departures(spec, exit, text, &envelope, &data, &mut BTreeSet::new());
    assert_eq!((exit, found(&stdout, exit)), (0, Vec::new()));

    let named = |text: &str, exit: i32, needle: &str| {
        let found = found(text, exit);
        assert!(found.iter().any(|p| p.contains(needle)), "{needle:?} not among {found:?}");
    };
    named(
        &edited(&stdout, |fields| {
            if let Some((_, Json::Obj(inner))) = fields.iter_mut().find(|(k, _)| k == "data") {
                inner.retain(|(k, _)| k != "mean");
            }
        }),
        0,
        "data fields",
    );
    named(&edited(&stdout, |fields| fields.push(("extra".to_owned(), Json::Null))), 0, "envelope fields");
    named(&edited(&stdout, |fields| set(fields, "verb", Json::str("quality fcr"))), 0, "verb");
    named(&edited(&stdout, |fields| set(fields, "exit", Json::Int(7))), 7, "exit 7");
    named(&edited(&stdout, |fields| set(fields, "exit", Json::Int(2))), 2, "never exits 2");
    named(&stdout, 3, "envelope exit");
    let foreign = Json::obj(vec![("code", Json::str("FCONC-REF-999"))]);
    named(&edited(&stdout, |fields| set(fields, "refusal", foreign)), 0, "not registered");
    named("{\"v\":1", 0, "not one JSON value");
}

/// A group comes whole or not at all, a variant has its own fields and no others, and only exit 4 has a reason.
#[test]
fn a_field_out_of_its_case_is_named() {
    let object = |names: &[&str]| Json::obj(names.iter().map(|name| (*name, Json::Null)).collect());
    let fields = Fields {
        sometimes: vec![BTreeSet::from(["b".to_owned(), "c".to_owned()]), BTreeSet::from(["d".to_owned()])],
        ..Fields::exactly(&["a"])
    };
    for (names, degraded, right) in [
        (&["a"][..], false, true),
        (&["a", "b", "c"], false, true),
        (&["a", "b", "c", "d"], false, true),
        (&["a", "d", "degraded_reason"], true, true),
        (&["b", "c"], false, false),
        (&["a", "b"], false, false),
        (&["a", "e"], false, false),
        (&["a"], true, false),
        (&["a", "degraded_reason"], false, false),
    ] {
        let mut met = BTreeSet::new();
        let found = fields.check("FMT-X", &object(names), degraded, &mut met);
        assert_eq!(found.is_empty(), right, "{names:?}: {found:?}");
        assert!(found.iter().all(|line| line.starts_with("data fields")), "{found:?}");
        assert!(met.iter().all(|case| fields.cases("FMT-X").contains(case)), "{met:?}");
    }
    let shape = |name: &str, names: &[&str]| (name.to_owned(), Fields::exactly(names).always);
    let fields =
        Fields { variants: vec![shape("one", &["schema"]), shape("two", &["schema", "x"])], ..Fields::default() };
    let answer = |schema: &str, more: &[&str]| {
        let more = more.iter().map(|name| (*name, Json::Null));
        Json::obj(std::iter::once(("schema", Json::str(schema))).chain(more).collect())
    };
    for (schema, more, right) in [
        ("one", &[][..], true),
        ("two", &["x"], true),
        ("one", &["x"], false),
        ("two", &[], false),
        ("three", &[], false),
    ] {
        let found = fields.check("FMT-X", &answer(schema, more), false, &mut BTreeSet::new());
        assert_eq!(found.is_empty(), right, "{schema} {more:?}: {found:?}");
    }
}

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// FX-SPEC-MUT-01: each planted registry mutation makes the release check above fail, on the real binary.
#[test]
fn fx_spec_mut_01_a_mutated_registry_row_fails_the_release_check() {
    let envelope = documented("FMT-ENV-1").always;
    let fcr = *Verb::QualityFcr.spec();
    let cores = *Verb::QualityCores.spec();
    for spec in [fcr, cores] {
        assert_eq!(
            run_examples(&spec, &envelope).departures,
            Vec::<String>::new(),
            "{}: the unmutated control",
            spec.name
        );
    }
    // A unit renamed in the registry (psi to MPa) without the command learning it.
    let renamed: Vec<&'static str> = fcr.examples.iter().map(|e| leak(e.replace("--fc-psi", "--fc-mpa"))).collect();
    let unit = VerbSpec { examples: Box::leak(renamed.into_boxed_slice()), ..fcr };
    // An exit class dropped from the row, so a successful example exits outside it.
    let exits = VerbSpec { exits: &[2, 3, 5], ..cores };
    // The row's output schema swapped for another verb's, so the documented data fields disagree.
    let schema = VerbSpec { output_schema: fcr.output_schema, ..cores };
    // Every renamed example is unparseable; the other two need one successful example to expose them.
    for (name, spec, needle, all) in [
        ("unit renamed", unit, "never exits 2", true),
        ("exit dropped", exits, "the registry allows [2, 3, 5]", false),
        ("schema swapped", schema, "data fields", false),
    ] {
        let Ran { examples: ran, departures: problems, .. } = run_examples(&spec, &envelope);
        let hits = problems.iter().filter(|p| p.contains(needle)).count();
        assert!(ran > 0 && hits >= 1 && (!all || hits == ran), "{name}: {needle:?} in {hits} of {ran}: {problems:?}");
    }
}

#[test]
fn fx_env_ex_01_and_fx_env_epi_01_decode_as_fixtures() {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let ex = std::fs::read_to_string(root.join("fixtures/env/fx-env-ex-01.json")).unwrap();
    let decoded = decode_envelope(&ex).unwrap_or_else(|e| panic!("fx-env-ex-01 failed strict decode: {e}"));
    assert_eq!(decoded.v, 1);
    assert_ne!(decoded.exit, 1);

    let epi = std::fs::read_to_string(root.join("fixtures/env/fx-env-epi-01.json")).unwrap();
    let dec_epi = fconc_wire::decode::decode_epistemic_fragment(&epi)
        .unwrap_or_else(|e| panic!("fx-env-epi-01 failed strict decode: {e}"));
    assert!(!dec_epi.decision_grade);

    let bad_flags = ex.replacen("\"data\":", "\"flags\":{},\"data\":", 1);
    assert_ne!(bad_flags, ex);
    assert!(decode_envelope(&bad_flags).is_err(), "top-level flags must be rejected");
}
