//! `fconc mill bill` against `crates/fconc-world/reference/mill_bill.py`, which does the same with other code (plan
//! §44.56, BD-143). That program needs numpy, so its answers are kept; `mill_bill.py --check` works them out again.

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const EXAMPLE: &str = include_str!("../../../fixtures/mill/bill.json");
const ANSWERS: &str = include_str!("../../../fixtures/twin/mill_bill_answers.json");

fn saved(case: &str, text: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mill-bill-{case}.json"));
    std::fs::write(&path, text).unwrap();
    path
}

fn said(case: &str, text: &str, exit: i32) -> Json {
    let file = saved(case, text);
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["mill", "bill", "--input"]).arg(file).output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(exit), "{case}: {said}");
    fconc_wire::decode::decode_envelope(said.trim()).unwrap();
    Json::parse(said.trim()).unwrap()
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} in {}", value.encode())))
}

fn rows(value: &Json) -> &[Json] {
    let Json::Arr(rows) = value else { panic!("a list: {}", value.encode()) };
    rows
}

#[test]
fn four_tariffs_get_the_answers_of_the_reference() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(rows(&answers).len(), 4);
    // Each is a whole year, so all run at once.
    std::thread::scope(|scope| {
        for (n, answer) in rows(&answers).iter().enumerate() {
            scope.spawn(move || {
                let own = at(answer, &["input"]);
                let input = if *own == Json::Null { EXAMPLE.to_owned() } else { own.encode() };
                let found = said(&format!("answer-{n}"), &input, 0);
                let Json::Obj(fields) = at(answer, &["data"]) else { panic!("an object") };
                assert_eq!(fields.len(), 3);
                for (key, value) in fields {
                    assert_eq!(at(&found, &["data", key]), value, "{key} of {}", at(answer, &["case"]).encode());
                }
                assert_eq!(at(&found, &["epistemic", "decision_grade"]), &Json::Bool(false));
            });
        }
    });
}

#[test]
fn wrong_files_are_refused_in_plain_words() {
    for (case, from, to, exit, why) in [
        ("schema", "fconc.mill.bill.v1", "fconc.mill.bill.v2", 2, "schema must be fconc.mill.bill.v1"),
        ("field", "\"holds_days\"", "\"holds_tons\"", 2, "Unknown field silo.holds_tons"),
        ("share", "\"75\"", "\"76\"", 2, "a multiple of 5 from 20 to 95"),
        ("busy", "\"75\"", "\"100\"", 2, "from 20 to 95"),
        ("bare", "\"6000\"", "6000", 3, "exact decimal string"),
        ("digits", "\"8.41\"", "\"8.415\"", 2, "at most 2 decimals"),
        ("name", "{\"period\": \"off-peak\"", "{\"period\": \"night\"", 2, "is not one of on-peak, mid-peak, off-peak"),
        ("twice", "{\"name\": \"mid-peak\"", "{\"name\": \"on-peak\"", 2, "two have the name"),
        (
            "gap",
            "\"from\": \"0\", \"to\": \"24\"",
            "\"from\": \"1\", \"to\": \"24\"",
            2,
            "no row fits 2027-01-01 from 0:00 on",
        ),
        ("turned", "\"from\": \"12\", \"to\": \"18\"", "\"from\": \"18\", \"to\": \"12\"", 2, "from must be before to"),
        ("month", "[\"6\", \"7\", \"8\", \"9\"]", "[\"6\", \"13\"]", 2, "from 1 to 12"),
        ("holiday", "\"2027-07-04\"", "\"2026-07-04\"", 2, "is no day of 2027"),
        ("flag", "\"weekdays\": true", "\"weekdays\": \"yes\"", 2, "weekdays is true or false"),
    ] {
        let wrong = EXAMPLE.replacen(from, to, 1);
        assert_ne!(wrong, EXAMPLE, "{case}");
        let said = said(case, &wrong, exit).encode();
        assert!(said.contains(why), "{case}: {said}");
    }
    // A period that no hour lies in is a slip in the rows.
    let unused = EXAMPLE.replace("\"period\": \"on-peak\"", "\"period\": \"mid-peak\"");
    assert!(said("unused", &unused, 2).encode().contains("no hour of 2027 lies in"));
}
