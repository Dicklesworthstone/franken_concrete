//! `quality approvals`: which approval on file covers a use on a day, by what was known on a day (GATE-DETERM-01).
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const FIXTURE: &str = include_str!("../../../fixtures/quality/approvals.json");
const FROM: &str = "2026-03-01";
const THROUGH: &str = "2027-02-28";
const ON_FILE: &str = "2026-03-04";
const REVOKED: &str = "2026-09-15";
const TOLD: &str = "2026-09-21";

fn run(case: &str, input: &str, status: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("approvals-{case}.json"));
    std::fs::write(&path, input).unwrap();
    let out =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["quality", "approvals", "--input"]).arg(path).output().unwrap();
    let words = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(status), "{words}");
    Json::parse(&words).unwrap()
}

fn field<'a>(v: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(v, |v, k| v.get(k).unwrap_or_else(|| panic!("no {k} in {}", v.encode())))
}

fn items(v: &Json) -> &[Json] {
    match v {
        Json::Arr(items) => items,
        other => panic!("{} is no list", other.encode()),
    }
}

/// The reasons why one approval does not cover a use.
fn why(answer: &Json, approval: &str) -> String {
    let rows = items(field(answer, &["why_not"]));
    let row = rows.iter().find(|row| field(row, &["approval"]) == &Json::str(approval));
    row.map_or(String::new(), |row| field(row, &["why"]).encode())
}

#[test]
fn the_example_tells_which_uses_are_covered_and_why_the_others_are_not() {
    let out = run("example", FIXTURE, 0);
    let on_file = items(field(&out, &["data", "approvals"]));
    let recorded: Vec<_> = on_file.iter().map(|row| field(row, &["recorded"]) == &Json::Bool(true)).collect();
    assert_eq!(recorded, [true, true, false]);
    assert_eq!(field(&on_file[2], &["refusal"]), &Json::str("FCONC-REF-233"));
    assert_eq!(items(field(&on_file[2], &["why"])).len(), 2, "software issued it and nobody verified it");

    let uses = items(field(&out, &["data", "uses"]));
    let covered: Vec<_> = uses.iter().map(|row| field(row, &["covered"]) == &Json::Bool(true)).collect();
    assert_eq!(covered, [true, true, false, false, true, false, false]);
    for (row, covered) in uses.iter().zip(covered) {
        let refusal = if covered { Json::Null } else { Json::str("FCONC-REF-234") };
        assert_eq!(field(row, &["refusal"]), &refusal);
        assert_eq!(items(field(row, &["covered_by"])).is_empty(), !covered);
        assert_eq!(items(field(row, &["why_not"])).is_empty(), covered);
    }
    assert_eq!(items(field(&out, &["data", "uncovered"])).len(), 4);

    // In August nobody knew of the revocation, and on September 18 its letter was still on the way.
    for row in &uses[..2] {
        let by = &items(field(row, &["covered_by"]))[0];
        assert_eq!(field(by, &["through"]), &Json::str(THROUGH));
        assert_eq!(field(by, &["revoked_from"]), &Json::Null);
    }
    assert_eq!(why(&uses[2], "A1"), r#"["it was revoked from 2026-09-15"]"#);
    // Version 3's approval does not carry over, and an assistant's word is no approval.
    assert!(why(&uses[3], "A1").contains(r#"it is for \"4000-ash v3\""#), "{}", why(&uses[3], "A1"));
    assert_eq!(why(&uses[3], "A3"), r#"["it was never recorded as an approval"]"#);
    assert_eq!(why(&uses[5], "A2"), r#"["it ended with 2026-12-31"]"#);
    assert_eq!(why(&uses[6], "A1"), r#"["no approval is a permission to dispatch"]"#);
    assert_eq!(field(&out, &["data", "issued_by_fc"]), &Json::Bool(false));
}

/// Every pair of days around each date of the first approval, two subjects, and conditions met or not, against rules
/// that compare the days as they are written.
#[test]
fn an_approval_covers_exactly_its_days_its_subject_and_its_conditions() {
    let days = [
        "2026-02-28",
        FROM,
        "2026-03-02",
        "2026-03-03",
        ON_FILE,
        "2026-03-05",
        "2026-09-14",
        REVOKED,
        "2026-09-16",
        "2026-09-20",
        TOLD,
        "2026-09-22",
        "2027-02-27",
        THROUGH,
        "2027-03-01",
        "2028-02-29",
    ];
    let mut file = Json::parse(FIXTURE).unwrap();
    let (mut uses, mut expected) = (Vec::new(), Vec::new());
    for on in days {
        for known_on in days {
            for (subject, met) in [("4000-ash v3", 2), ("4000-ash v3", 1), ("4000-ash v5", 2)] {
                let words = ["placed by pump or chute", "fly ash from the listed source"];
                uses.push(Json::obj(vec![
                    ("id", Json::Str(uses.len().to_string())),
                    ("needs", Json::str("MixApproval")),
                    ("subject", Json::str(subject)),
                    ("meets", Json::Arr(words[..met].iter().map(|word| Json::str(word)).collect())),
                    ("on", Json::str(on)),
                    ("known_on", Json::str(known_on)),
                ]));
                let stands = on < REVOKED || known_on < TOLD;
                let inside = (FROM..=THROUGH).contains(&on) && ON_FILE <= known_on;
                let told = known_on >= TOLD;
                expected.push((subject == "4000-ash v3" && met == 2 && inside && stands, told));
            }
        }
    }
    let Json::Obj(fields) = &mut file else { unreachable!() };
    for (name, value) in fields {
        if name == "uses" {
            *value = Json::Arr(uses.clone());
        }
    }
    let out = run("grid", &file.encode(), 0);
    let answers = items(field(&out, &["data", "uses"]));
    assert_eq!(answers.len(), expected.len());
    assert!(expected.iter().any(|(covered, told)| *covered && *told));
    for ((asked, answer), (expected, told)) in uses.iter().zip(answers).zip(expected) {
        assert_eq!(field(answer, &["covered"]), &Json::Bool(expected), "{}", asked.encode());
        // The words agree with the verdict: a use that is not covered has a reason under every approval named.
        for row in items(field(answer, &["why_not"])) {
            assert!(!items(field(row, &["why"])).is_empty(), "{} {}", asked.encode(), row.encode());
        }
        if expected && told {
            let by = &items(field(answer, &["covered_by"]))[0];
            assert_eq!(field(by, &["revoked_from"]), &Json::str(REVOKED), "{}", asked.encode());
        }
    }
}

#[test]
fn a_file_that_cannot_be_read_as_meant_is_refused() {
    for (case, from, to, words) in [
        ("schema", "approvals.v1", "approvals.v2", "schema must be"),
        ("day", "\"valid_from\": \"2026-03-01\"", "\"valid_from\": \"2026-02-30\"", "is no day"),
        ("dispatch", "\"kind\": \"SourceApproval\"", "\"kind\": \"Dispatch\"", "permission to dispatch"),
        ("kind", "\"kind\": \"SourceApproval\"", "\"kind\": \"Approval\"", "must be one of"),
        ("issuer", "\"kind\": \"Agent\"", "\"kind\": \"Robot\"", "must be one of Human"),
        ("twice", "\"id\": \"A2\"", "\"id\": \"A1\"", "two approvals have the id"),
        ("space", "\"4000-ash v3\"", "\"4000-ash v3 \"", "without spaces at its ends"),
        ("extra", "\"approvals\": [", "\"note\": \"x\", \"approvals\": [", "Unknown field"),
    ] {
        assert!(FIXTURE.contains(from), "{case}");
        let out = run(case, &FIXTURE.replacen(from, to, 1), 2);
        let said = field(&out, &["data", "error"]).encode();
        assert!(said.contains(words), "{case}: {said}");
    }
    // An approval that ends before it begins stays in the list and covers nothing.
    let turned = FIXTURE.replacen("\"valid_through\": \"2027-02-28\"", "\"valid_through\": \"2026-02-28\"", 1);
    let out = run("turned", &turned, 0);
    let first = &items(field(&out, &["data", "approvals"]))[0];
    assert_eq!(field(first, &["refusal"]), &Json::str("FCONC-REF-233"));
    assert_eq!(field(first, &["why"]).encode(), r#"["it ends before it begins"]"#);
    assert_eq!(items(field(&out, &["data", "uncovered"])).len(), 6);
}
