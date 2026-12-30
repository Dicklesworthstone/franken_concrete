//! `fconc reg status` against the answers that `tools/twin/status_table.py` works out on its own (plan §23, BD-035).

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/regulatory/status_answers.json");
const TODAY: &str = "2026-12-28";

fn envelope(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["reg", "status"]).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{args:?}: {raw}");
    Json::parse(raw.trim()).unwrap()
}

/// A value by the names of the fields on the way to it.
fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key}: {}", value.encode())))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

/// One instrument's answer.
fn asked(id: &str, valid: &str, record: &str, more: &[&str]) -> Json {
    let args = [&["--instrument", id, "--valid", valid, "--record", record][..], more].concat();
    let data = at(&envelope(&args, 0), &["data"]).clone();
    let rows = items(at(&data, &["instruments"]));
    assert_eq!(rows.len(), 1);
    rows[0].clone()
}

fn duty<'a>(instrument: &'a Json, id: &str) -> &'a Json {
    let found = items(at(instrument, &["duties"])).iter().find(|duty| text(at(duty, &["id"])) == id);
    at(found.unwrap_or_else(|| panic!("no {id}")), &["binding"])
}

fn documents(rows: &Json) -> Vec<Json> {
    items(rows).iter().map(|row| at(row, &["source", "document", "id"]).clone()).collect()
}

/// The command's answer in the form of the other program's.
fn retold(row: &Json) -> Json {
    let mut modifiers: Vec<(&str, &str)> = items(at(row, &["status", "modifiers"]))
        .iter()
        .map(|change| (text(at(change, &["kind"])), text(at(change, &["says"]))))
        .collect();
    modifiers.sort_unstable();
    let duties = items(at(row, &["duties"])).iter().map(|duty| {
        let binding = at(duty, &["binding"]);
        let paths = items(at(binding, &["paths"])).iter().map(|path| at(path, &["value"]).clone()).collect();
        let next = match at(binding, &["next"]) {
            Json::Null => Json::Null,
            next => Json::Arr(vec![at(next, &["day"]).clone(), at(next, &["binds"]).clone()]),
        };
        Json::obj(vec![
            ("id", at(duty, &["id"]).clone()),
            ("binds", at(binding, &["binds"]).clone()),
            ("reason", at(binding, &["reason"]).clone()),
            ("paths", Json::Arr(paths)),
            ("enforcement", at(binding, &["enforcement"]).clone()),
            ("watch", Json::Arr(documents(at(binding, &["watch"])))),
            ("next", next),
        ])
    });
    let pairs = modifiers.iter().map(|(kind, says)| Json::Arr(vec![Json::str(kind), Json::str(says)]));
    Json::obj(vec![
        ("id", at(row, &["id"]).clone()),
        ("stage", at(row, &["status", "stage"]).clone()),
        ("modifiers", Json::Arr(pairs.collect())),
        ("duties", Json::Arr(duties.collect())),
    ])
}

#[test]
fn it_answers_as_the_other_program_does() {
    let answers = Json::parse(ANSWERS).unwrap();
    let mut suppositions = 0;
    for case in items(&answers) {
        let (valid, record) = (text(at(case, &["valid"])), text(at(case, &["record"])));
        let mut args = vec!["--valid", valid, "--record", record];
        if let Json::Arr(words) = at(case, &["supposed"]) {
            args.extend(["--if-final", text(&words[0]), "--from", text(&words[1])]);
            suppositions += 1;
        }
        let data = at(&envelope(&args, 0), &["data"]).clone();
        let found = items(at(&data, &["instruments"])).iter().map(retold).collect();
        assert_eq!(&Json::Arr(found), at(case, &["instruments"]), "{args:?}");
    }
    assert!(items(&answers).len() >= 30 && suppositions >= 4);
}

#[test]
fn every_fact_has_its_document() {
    let data = at(&envelope(&["--valid", TODAY, "--record", TODAY], 0), &["data"]).clone();
    let mut without = Vec::new();
    let mut cited = 0;
    let mut check = |source: &Json, whose: &str| {
        if source == &Json::Null {
            without.push(whose.to_owned());
            return;
        }
        assert!(!text(at(source, &["quote"])).is_empty());
        assert!(text(at(source, &["document", "url"])).starts_with("https://"), "{whose}");
        let digest = text(at(source, &["document", "sha256"]));
        assert!(digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()), "{whose}");
        cited += 1;
    };
    for row in items(at(&data, &["instruments"])) {
        let id = text(at(row, &["id"]));
        check(at(row, &["status", "source"]), id);
        for change in items(at(row, &["status", "modifiers"])) {
            check(at(change, &["source"]), id);
        }
        for duty in items(at(row, &["duties"])) {
            for action in items(at(duty, &["binding", "watch"])) {
                check(at(action, &["source"]), id);
            }
            for path in items(at(duty, &["binding", "paths"])) {
                for condition in items(at(path, &["conditions"])) {
                    // What is not known has no document that says so.
                    if at(condition, &["value"]) != &Json::str("Indeterminate") {
                        check(at(condition, &["source"]), id);
                    }
                }
            }
        }
    }
    assert!(cited >= 40, "{cited}");
    // The product rules' later versions are known from what others wrote about them only.
    without.dedup();
    assert_eq!(without, ["concrete-declarations"]);
}

/// GATE-REG-02's case: the proposal to end the reports to EPA is watched, and the credit keeps its path until it is final.
#[test]
fn a_proposal_is_watched_and_does_not_bind() {
    let credit = asked("carbon-capture-credit", TODAY, TODAY, &[]);
    let stored = duty(&credit, "stored");
    assert_eq!(at(stored, &["binds"]), &Json::str("Yes"));
    let watch = items(at(stored, &["watch"]));
    assert_eq!(documents(at(stored, &["watch"])), [Json::str("2025-17923")]);
    assert_eq!((items(at(&watch[0], &["would_end"])).len(), items(at(&watch[0], &["would_reword"])).len()), (1, 0));

    let final_from = ["--if-final", "2025-17923", "--from", "2027-06-01"];
    let then = asked("carbon-capture-credit", "2027-06-01", TODAY, &final_from);
    let (stored, with_oil) = (duty(&then, "stored"), duty(&then, "stored-with-oil"));
    assert_eq!(at(stored, &["binds"]), &Json::str("Indeterminate"));
    assert!(!items(at(stored, &["needs"])).is_empty());
    assert_eq!(at(with_oil, &["binds"]), &Json::str("Yes"));
    let before = asked("carbon-capture-credit", "2027-05-31", TODAY, &final_from);
    let next = at(duty(&before, "stored"), &["next"]);
    assert_eq!((text(at(next, &["day"])), text(at(next, &["binds"]))), ("2027-06-01", "Indeterminate"));

    let args = |more: &[&'static str]| [&["--valid", "2027-06-01", "--record", TODAY][..], more].concat();
    for (more, origin, class) in
        [(&[][..], "ObservedPublic", "Derived"), (&final_from[..], "CounterfactualInference", "ModelledUncalibrated")]
    {
        let answer = envelope(&args(more), 0);
        assert_eq!(at(&answer, &["epistemic", "origins"]), &Json::Arr(vec![Json::str(origin)]));
        assert_eq!(at(&answer, &["epistemic", "weakest_class"]), &Json::str(class));
        assert_eq!(at(&answer, &["data", "supposed"]) == &Json::Null, more.is_empty());
    }
}

/// The rule of 2024 for mines: what was known a week before its day and on the day.
#[test]
fn a_later_document_changes_the_answer_for_the_same_day() {
    let told = |record| {
        let rule = asked("mine-silica-2024", "2026-04-08", record, &[]);
        let word = |path: &[&str]| at(&rule, path).clone();
        let older = at(duty(&rule, "older-limit"), &["binds"]).clone();
        (word(&["status", "stage"]), at(duty(&rule, "new-limit"), &["binds"]).clone(), older)
    };
    let (yes, no) = (Json::str("Yes"), Json::str("No"));
    assert_eq!(told("2025-04-10"), (Json::str("Effective"), yes.clone(), no.clone()));
    assert_eq!(told("2026-04-06"), (Json::str("Final"), no, yes));
}

#[test]
fn a_question_that_cannot_be_answered_is_refused() {
    for args in [&["--valid", TODAY][..], &["--record", TODAY], &[]] {
        let answer = envelope(args, 2);
        assert_eq!(at(&answer, &["refusal", "code"]), &Json::str("FCONC-REF-126"), "{args:?}");
    }
    let today = ["--valid", TODAY, "--record", TODAY];
    for (more, wanted) in [
        (&["--instrument", "asphalt"][..], "there are kiln-air-toxics, greenhouse-reports,"),
        (&["--if-final", "2025-17923"], "give both or neither"),
        (&["--from", "2027-06-01"], "give both or neither"),
        (&["--if-final", "2024-31350", "--from", "2027-06-01"], "was not pending on 2026-12-28; pending were"),
        (&["--if-final", "2025-17923", "--from", "2027-06"], "is no day"),
        (&["--if-final", "2025-17923", "--from", TODAY], "take a later --from"),
    ] {
        let answer = envelope(&[&today[..], more].concat(), 2);
        assert!(text(at(&answer, &["data", "error"])).contains(wanted), "{more:?}: {}", answer.encode());
    }
    for (valid, record, wanted) in [
        ("2026-02-30", TODAY, "is no day"),
        ("2002-06-13", TODAY, "is before 2002-06-14"),
        (TODAY, "2026-12-29", "is after 2026-12-28"),
    ] {
        let answer = envelope(&["--valid", valid, "--record", record], 2);
        assert!(text(at(&answer, &["data", "error"])).contains(wanted), "{valid} {record}: {}", answer.encode());
    }
    // Nothing was pending in 2020, and the message says so.
    let early = ["--valid", "2020-01-01", "--record", "2020-01-01", "--if-final", "2025-17923", "--from", "2021-01-01"];
    assert!(text(at(&envelope(&early, 2), &["data", "error"])).ends_with("pending were none"));
}
