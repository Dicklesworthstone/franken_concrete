//! `fconc reg jurisdiction`: a site taken apart by the agreement of 1979 between MSHA and OSHA (plan §23.3, BD-035).
//! `crates/fconc-core/tests/jurisdiction.rs` holds the reading itself to a second one for every combination of facts.

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/regulatory/workplaces.json")
}

fn saved(case: &str, places: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("jurisdiction-{case}.json"));
    std::fs::write(&path, format!(r#"{{"schema":"fconc.reg.jurisdiction.v1","places":{places}}}"#)).unwrap();
    path
}

fn run(args: &[&str], exit: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(exit), "{args:?}: {said}");
    fconc_wire::decode::decode_envelope(said.trim()).unwrap();
    Json::parse(said.trim()).unwrap()
}

fn asked(file: &Path, more: &[&str], exit: i32) -> Json {
    let mut args = vec!["reg", "jurisdiction", "--facts", file.to_str().unwrap()];
    args.extend(more);
    run(&args, exit)
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} in {}", value.encode())))
}

fn rows(value: &Json) -> &[Json] {
    let Json::Arr(rows) = value else { panic!("a list: {}", value.encode()) };
    rows
}

fn text(value: &Json) -> &str {
    let Json::Str(text) = value else { panic!("a text: {}", value.encode()) };
    text
}

#[test]
fn a_site_is_taken_apart_by_work_and_place() {
    let answer = asked(&fixture(), &[], 0);
    let places = rows(at(&answer, &["data", "places"]));
    let seen: Vec<(&str, &str)> = places
        .iter()
        .map(|place| {
            let clause = match at(place, &["basis"]) {
                Json::Null => "",
                basis => text(at(basis, &["clause"])),
            };
            (text(at(place, &["agency"])), clause)
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("MSHA", "App. A"),
            ("MSHA", "App. A"),
            ("MSHA", "B.6.a"),
            ("OSHA", "B.6.b"),
            ("MSHA", "App. A"),
            ("OSHA", "App. A"),
            ("OSHA", "B.6.b"),
            ("Indeterminate", "B.8"),
            ("Indeterminate", ""),
            ("Indeterminate", "B.8"),
        ]
    );
    for (key, count) in [("msha", "4"), ("osha", "3"), ("open", "3")] {
        assert_eq!(text(at(&answer, &["data", key])), count, "{key}");
    }
    // The file holds the concrete plant on the quarry's land to be MSHA's, which the agreement says in so many words
    // that it is not.
    assert_eq!(at(&places[2], &["agrees"]), &Json::Bool(true));
    assert_eq!(at(&places[3], &["agrees"]), &Json::Bool(false));
    assert!(text(at(&places[3], &["basis", "words"])).contains("whether or not located on mine property"));
    assert!(text(at(&places[3], &["line", "words"])).starts_with("Commences after arrival"));
    // A line is told for the plant as a whole only.
    assert_eq!(at(&places[4], &["line"]), &Json::Null);
    assert_eq!(text(at(&places[7], &["reason"])), "classification");
    assert_eq!(text(at(&places[8], &["reason"])), "missing_facts");
    assert!(text(at(&places[8], &["needs"])).contains("on_mine_property"));
    // Without the two days nothing is said of dust.
    for key in ["valid", "record", "silica"] {
        assert_eq!(at(&answer, &["data", key]), &Json::Null, "{key}");
    }
}

/// The rows on silica that `reg binding` gives for a site.
fn bound(site: &str, valid: &str, record: &str) -> Vec<Json> {
    let answer = run(&["reg", "binding", "--site", site, "--valid", valid, "--record", record], 0);
    let rules = rows(at(&answer, &["data", "rules"])).iter();
    rules.filter(|rule| text(at(rule, &["topic"])) == "silica dust at work").cloned().collect()
}

#[test]
fn two_places_on_one_site_have_different_limits_on_dust() {
    // On the last day the court had stayed MSHA's new limit. On the second it was still thought to begin in April.
    for (valid, record, msha) in [
        ("2017-01-01", "2017-01-01", "msha-silica-1973"),
        ("2026-05-01", "2025-01-01", "msha-silica-2024"),
        ("2026-12-25", "2026-12-25", "msha-silica-1973"),
    ] {
        let answer = asked(&fixture(), &["--valid", valid, "--record", record], 0);
        let silica = rows(at(&answer, &["data", "silica"]));
        let agencies: Vec<&str> = silica.iter().map(|of| text(at(of, &["agency"]))).collect();
        assert_eq!(agencies, ["MSHA", "OSHA"]);
        for (of, site) in silica.iter().zip(["1300095", "ready-mix"]) {
            assert_eq!(rows(at(of, &["rules"])), bound(site, valid, record), "{site} on {valid} by {record}");
        }
        let yes = rows(at(&silica[0], &["rules"])).iter().filter(|rule| text(at(rule, &["binds"])) == "Yes");
        assert_eq!(yes.map(|rule| text(at(rule, &["id"]))).collect::<Vec<_>>(), [msha], "{valid} by {record}");
    }
    // An agency without a place in the file is not told.
    let only = saved("only", r#"[{"name":"yard","activity":"concrete_plant"}]"#);
    let answer = asked(&only, &["--valid", "2026-12-25", "--record", "2026-12-25"], 0);
    let silica = rows(at(&answer, &["data", "silica"]));
    assert_eq!(silica.len(), 1);
    assert_eq!(text(at(&silica[0], &["agency"])), "OSHA");
}

#[test]
fn what_decides_nothing_or_rests_on_nothing_is_refused() {
    let code = |case: &str, places: &str, exit: i32, code: &str, words: &str| {
        let answer = asked(&saved(case, places), &[], exit);
        assert_eq!(text(at(&answer, &["refusal", "code"])), code, "{case}: {}", answer.encode());
        assert!(text(at(&answer, &["data", "error"])).contains(words), "{case}: {}", answer.encode());
    };
    for key in ["owner", "operator", "controller", "company", "naics", "sic"] {
        let row = format!(r#"[{{"name":"plant","activity":"cement_plant","{key}":"327310"}}]"#);
        code(key, &row, 3, "FCONC-REF-150", key);
    }
    code("no-work", r#"[{"name":"plant","agency_named":"MSHA"}]"#, 3, "FCONC-REF-151", "activity");
    let terminal = r#"[{"name":"plant","activity":"cement_terminal","agency_named":"OSHA"}]"#;
    code("no-place", terminal, 3, "FCONC-REF-151", "on_mine_property");
    // The same places without the name of an agency are answers, not errors.
    let bare = saved("bare", r#"[{"name":"a"},{"name":"b","activity":"cement_terminal"}]"#);
    assert_eq!(text(at(&asked(&bare, &[], 0), &["data", "open"])), "2");

    let answer = asked(&fixture(), &["--valid", "2026-12-25"], 2);
    assert_eq!(text(at(&answer, &["refusal", "code"])), "FCONC-REF-126");
    for (case, places, words) in [
        ("none", "[]", "1 to 200"),
        ("twice", r#"[{"name":"a"},{"name":"a"}]"#, "twice"),
        ("kind", r#"[{"name":"a","activity":"brickworks"}]"#, "stone_mill"),
        ("side", r#"[{"name":"a","activity":"cement_plant","work":"after_stockpile"}]"#, "no concrete_plant"),
        ("words", r#"[{"name":"a","on_mine_property":"yes"}]"#, "true, false or null"),
        ("field", r#"[{"name":"a","mine":true}]"#, "Unknown field"),
        ("agency", r#"[{"name":"a","activity":"quarry","agency_named":"EPA"}]"#, "MSHA, OSHA"),
    ] {
        let answer = asked(&saved(case, places), &[], 2);
        assert!(text(at(&answer, &["data", "error"])).contains(words), "{case}: {}", answer.encode());
    }
}
