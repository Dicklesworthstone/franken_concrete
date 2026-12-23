//! GATE-SPEC-EXEC-01, its FMT-VERBS-1 leg (plan §36.2; IR-22): every example in `registries/verbs.toml` runs on the
//! real `fconc` binary, and its response decodes under the contract the registry and the robot docs publish.
//!
//! For each example:
//! - the envelope carries exactly the fields `fconc robot-docs schema FMT-ENV-1` documents;
//! - it names the example's verb, and its `exit` equals the process exit;
//! - the exit is one of the verb's registered exit classes, and never 2: an example the CLI cannot parse is broken;
//! - a refusal is one of the verb's registered refusals;
//! - on success, `data` carries exactly the fields `fconc robot-docs schema <output schema>` documents, where the
//!   robot docs list any.
//!
//! FX-SPEC-MUT-01 (plan §36.2 rule 10): planted registry mutations (a unit renamed in an example, an exit class
//! dropped, an output schema swapped) run through the same check on the same binary, and each must fail it. The
//! mutations are made to the generated `VerbSpec` in memory; that `registries/verbs.toml` and the generated
//! `verbs.rs` agree is checked separately (`tools/gen_verbs.py --check`, run by `xtask/tests/python_tools.rs` and CI).
//!
//! Four ledger verbs' examples need a store on disk; `ledger_cli.rs` runs them against its fixture. Every live
//! example response and the committed `FX-ENV-EX-01` / `FX-ENV-EPI-01` fixtures are also strictly decoded through
//! `fconc_wire::decode::decode_envelope` (`FMT-ENV-1`).

use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use fconc_wire::verbs::{ALL, Verb, VerbSpec};
use std::collections::BTreeSet;
use std::process::Command;

/// Verbs whose examples need a ledger store on disk (see the module comment).
const NEEDS_STORE: [&str; 4] = ["ledger verify", "ledger restore-verify", "ledger recover", "ledger recover-apply"];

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

/// The `fields` the binary documents for a schema id; empty where the robot docs list none.
fn documented(id: &str) -> BTreeSet<String> {
    let (exit, stdout) = fconc(&["robot-docs".to_owned(), "schema".to_owned(), id.to_owned()]);
    assert_eq!(exit, 0, "fconc robot-docs schema {id}: {stdout}");
    let envelope = Json::parse(stdout.trim()).expect("one JSON envelope");
    match envelope.get("data").and_then(|data| data.get("fields")) {
        Some(Json::Arr(items)) => items
            .iter()
            .map(|item| match item {
                Json::Str(name) => name.clone(),
                other => panic!("{id}: a documented field is not a string: {other:?}"),
            })
            .collect(),
        other => panic!("{id}: the robot docs carry no fields list: {other:?}"),
    }
}

/// Every way one example's response departs from its published contract.
fn departures(
    spec: &VerbSpec,
    exit: i32,
    stdout: &str,
    envelope: &BTreeSet<String>,
    data: &BTreeSet<String>,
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
    if exit == 0 && !data.is_empty() {
        let got = keys(value.get("data"));
        if got.as_ref() != Some(data) {
            out.push(format!("data fields {got:?}; {} documents {data:?}", spec.output_schema));
        }
    }
    out
}

/// Runs every example of one verb; returns (examples run, successes whose data fields were checked, departures).
fn run_examples(spec: &VerbSpec, envelope: &BTreeSet<String>) -> (usize, usize, Vec<String>) {
    let data = documented(spec.output_schema);
    let (mut ran, mut checked_data, mut problems) = (0, 0, Vec::new());
    for example in spec.examples {
        let words = example_words(example);
        assert_eq!(words.first().map(String::as_str), Some("fconc"), "{example}");
        let (exit, stdout) = fconc(&words[1..]);
        ran += 1;
        checked_data += usize::from(exit == 0 && !data.is_empty());
        let found = departures(spec, exit, &stdout, envelope, &data);
        problems.extend(found.into_iter().map(|p| format!("`{example}`: {p}")));
    }
    (ran, checked_data, problems)
}

#[test]
fn every_registry_example_runs_and_decodes_under_its_published_contract() {
    let envelope = documented("FMT-ENV-1");
    assert!(envelope.contains("data") && envelope.contains("refusal"), "{envelope:?}");
    let (mut ran, mut checked_data, mut skipped, mut problems) = (0, 0, Vec::new(), Vec::new());
    for verb in ALL {
        let spec = verb.spec();
        if NEEDS_STORE.contains(&spec.name) {
            skipped.push(spec.name);
            continue;
        }
        let (r, c, p) = run_examples(spec, &envelope);
        (ran, checked_data) = (ran + r, checked_data + c);
        problems.extend(p);
    }
    let listed = problems.join("\n");
    assert!(problems.is_empty(), "{} departures over {ran} registry examples:\n{listed}", problems.len());
    assert_eq!(skipped, NEEDS_STORE);
    // 30 examples over 15 verbs on 2026-12-01; the 27 outside the ledger verbs run here. A floor, so that a registry
    // emptied of examples cannot pass.
    assert!(ran >= 27, "only {ran} examples ran");
    assert!(checked_data >= 10, "only {checked_data} successful examples had documented data fields to check");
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
    let envelope = documented("FMT-ENV-1");
    let data = documented(spec.output_schema);
    assert!(data.contains("mean"), "{data:?}");
    let (exit, stdout) = fconc(&example_words(spec.examples[0])[1..]);
    assert_eq!((exit, departures(spec, exit, &stdout, &envelope, &data)), (0, Vec::new()));

    let named = |text: &str, exit: i32, needle: &str| {
        let found = departures(spec, exit, text, &envelope, &data);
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

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// FX-SPEC-MUT-01: each planted registry mutation makes the release check above fail, on the real binary.
#[test]
fn fx_spec_mut_01_a_mutated_registry_row_fails_the_release_check() {
    let envelope = documented("FMT-ENV-1");
    let fcr = *Verb::QualityFcr.spec();
    let cores = *Verb::QualityCores.spec();
    for spec in [fcr, cores] {
        assert_eq!(run_examples(&spec, &envelope).2, Vec::<String>::new(), "{}: the unmutated control", spec.name);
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
        let (ran, _, problems) = run_examples(&spec, &envelope);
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
