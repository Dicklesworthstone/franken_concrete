//! `fconc kiln year` against `crates/fconc-world/reference/kiln_year.py`, which does the same with other code (plan
//! §44.55, BD-142).

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const COLD: &str = include_str!("../../../fixtures/kiln_year/cold_region.json");
const WARM: &str = include_str!("../../../fixtures/kiln_year/warm_region.json");
const ANSWERS: &str = include_str!("../../../fixtures/twin/kiln_year_answers.json");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/kiln_year").join(name)
}

fn saved(case: &str, text: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("kiln-year-{case}.json"));
    std::fs::write(&path, text).unwrap();
    path
}

fn said(file: &Path, exit: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["kiln", "year", "--input"]).arg(file).output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(exit), "{}: {said}", file.display());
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

fn text(value: &Json) -> &str {
    let Json::Str(text) = value else { panic!("a text: {}", value.encode()) };
    text
}

fn tons(value: &Json) -> i64 {
    text(value).parse().unwrap()
}

/// Every field that the reference gives, in the command's answer.
fn same(answer: &Json, expected: &Json, name: &str) {
    let Json::Obj(fields) = expected else { panic!("an object") };
    assert_eq!(fields.len(), 11, "{name}");
    for (key, value) in fields {
        assert_eq!(at(answer, &["data", key]), value, "{key} of {name}");
    }
}

#[test]
fn the_examples_get_the_answers_of_the_reference() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(rows(&answers).len(), 4);
    for answer in rows(&answers) {
        let name = text(at(answer, &["file"]));
        same(&said(&fixture(name), 0), at(answer, &["data"]), name);
    }
}

#[test]
fn a_plant_that_was_never_tried_gets_the_answer_of_the_reference() {
    let other = COLD
        .replace("\"tons_per_day\": \"3300\"", "\"tons_per_day\": \"1234.5\", \"runs_percent\": \"71.3\"")
        .replace("\"28\"", "\"41\"")
        .replace("\"04-05\"", "\"12-31\"")
        .replace("\"60000\"", "\"17001\"")
        .replace("\"0.92\"", "\"0.777\"")
        .replace("Michigan", "Florida")
        .replace("\"1000000\"", "\"400003\"");
    assert_eq!(other.matches("1234.5").count() + other.matches("400003").count() + other.matches("Florida").count(), 3);
    let file = saved("other", &other);
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../fconc-world/reference/kiln_year.py");
    let out = Command::new("python3").args(["-I", "-B", script]).arg(&file).output().unwrap();
    assert!(out.status.success(), "kiln_year.py: {}", String::from_utf8_lossy(&out.stderr));
    let expected = Json::parse(String::from_utf8(out.stdout).unwrap().trim()).unwrap();
    same(&said(&file, 0), &expected, "other");
}

#[test]
fn the_date_matters_in_a_cold_region_and_not_in_a_warm_one() {
    let cold = said(&fixture("cold_region.json"), 0);
    let (best, mine) = (at(&cold, &["data", "best", "short_tons"]), at(&cold, &["data", "yours", "short_tons"]));
    assert!(tons(mine) > 2 * tons(best), "{} and {}", mine.encode(), best.encode());
    assert_eq!(rows(at(&cold, &["data", "starts"])).len(), 52);
    assert_eq!(text(at(&cold, &["data", "region", "kilns_make_least", "month"])), "April");
    // With three times the store the April date costs hardly more than the best one.
    let large = rows(at(&cold, &["data", "stores"])).last().unwrap();
    assert!(tons(at(large, &["yours_short_tons"])) < tons(at(large, &["short_tons"])) + 5000, "{}", large.encode());
    // One plant's sales miss by more. So more is short, and yet the better week and the larger store save about as much.
    let region = rows(at(&cold, &["data", "stores"]));
    let alone = rows(at(&cold, &["data", "one_plant", "stores"]));
    assert_eq!(at(&region[1], &["short_tons"]), best);
    let short = |row: &Json| tons(at(row, &["short_tons"]));
    let saves = |stores: &[Json]| {
        [tons(at(&stores[1], &["yours_short_tons"])) - short(&stores[1]), short(&stores[1]) - short(&stores[2])]
    };
    assert!(2 * short(&alone[1]) > 3 * short(&region[1]), "{}", alone[1].encode());
    for (one, other) in saves(region).into_iter().zip(saves(alone)) {
        assert!(one > 10_000 && (one - other).abs() < one / 8, "{one} and {other}");
    }
    let warm = said(&fixture("warm_region.json"), 0);
    assert_eq!(rows(at(&warm, &["data", "nearly_as_good"])).len(), 52);
    assert_eq!(at(&warm, &["data", "yours"]), &Json::Null);
    assert_eq!(at(&warm, &["data", "region"]), &Json::Null);
}

/// One plant with two kilns, sold once with the season of Florida and once with Michigan's.
#[test]
fn where_two_overhauls_belong_depends_on_the_season() {
    let ways = |name: &str| -> Vec<(String, i64, i64)> {
        let answer = said(&fixture(name), 0);
        let ways = rows(at(&answer, &["data", "ways"]));
        assert!(ways.iter().all(|way| rows(at(way, &["starts"])).len() == 2));
        // `together` is the best of the weeks in which both stand.
        assert_eq!(at(&ways[0], &["short_tons"]), at(&answer, &["data", "best", "short_tons"]));
        let short = |way: &Json, key: &str| tons(at(way, &[key]));
        let told = ways.iter().map(|way| {
            (text(at(way, &["way"])).to_string(), short(way, "short_tons"), short(way, "one_plant_short_tons"))
        });
        told.collect()
    };
    let (florida, michigan) = (ways("two_kilns_florida.json"), ways("two_kilns_michigan.json"));
    for told in [&florida, &michigan] {
        let names: Vec<&str> = told.iter().map(|way| way.0.as_str()).collect();
        assert_eq!(names, ["together", "in turn", "spread evenly", "each at its best", "yours"]);
        assert_eq!(told.iter().map(|way| way.1).min(), Some(told[3].1), "{told:?}");
    }
    assert!(florida[2].1 < florida[0].1, "spread evenly beats together where the season is weak: {florida:?}");
    let worst = michigan[..4].iter().max_by_key(|way| way.1).unwrap();
    assert_eq!(worst.0, "spread evenly", "{michigan:?}");
    // With one plant's larger misses the same ways are good.
    assert!(florida[2].2 < florida[0].2 && michigan[2].2 > michigan[0].2, "{florida:?} {michigan:?}");
}

#[test]
fn it_says_what_is_real_in_its_years() {
    let cold = said(&fixture("cold_region.json"), 0);
    let real = at(&cold, &["data", "played_with"]);
    assert_eq!(text(at(real, &["stops_of"])), "Catskill, New York");
    assert_eq!(rows(at(real, &["overhauls"])).len(), 5);
    assert_eq!(["years_of_sales", "years_of_plants"].map(|key| tons(at(real, &[key]))), [320, 1050]);
    assert_eq!(at(&cold, &["epistemic", "decision_grade"]), &Json::Bool(false));
}

#[test]
fn wrong_files_are_refused_in_plain_words() {
    for (case, from, to, exit, why) in [
        ("schema", "fconc.kiln.year.v1", "fconc.kiln.year.v2", 2, "schema must be fconc.kiln.year.v1"),
        ("field", "\"overhaul\": {\"days\"", "\"overhaul\": {\"length\"", 2, "Unknown field overhaul.length"),
        ("date", "\"04-05\"", "\"02-29\"", 2, "without a leap day"),
        ("words", "\"04-05\"", "\"April\"", 2, "a month and a day"),
        ("long", "\"28\"", "\"121\"", 2, "from 1 to 120"),
        ("part", "\"0.92\"", "\"0.2\"", 2, "from 0.3 to 1"),
        ("bare", "\"1000000\"", "1000000", 3, "exact decimal string"),
        ("region", "Michigan", "Ohio", 2, "Indiana and Ohio; Michigan"),
        ("both", "\"like\": \"Michigan\"", "\"like\": \"Michigan\", \"months\": []", 2, "either months or like"),
    ] {
        let wrong = COLD.replacen(from, to, 1);
        assert_ne!(wrong, COLD, "{case}");
        let said = said(&saved(case, &wrong), exit).encode();
        assert!(said.contains(why), "{case}: {said}");
    }
    let two = std::fs::read_to_string(fixture("two_kilns_florida.json")).unwrap();
    for (case, from, to, exit, why) in [
        ("one", "[\"1600\", \"1400\"]", "[\"3000\"]", 2, "takes 2 to 5 kilns, not 1"),
        ("three-dates", "\"02-05\"]", "\"02-05\", \"03-05\"]", 2, "a date for each kiln in tons_per_day_each, not 3"),
        ("two-ways", "\"starts_each\"", "\"starts\": \"01-08\", \"starts_each\"", 2, "either starts or starts_each"),
        (
            "sum",
            "\"tons_per_day_each\"",
            "\"tons_per_day\": \"3000\", \"tons_per_day_each\"",
            2,
            "either tons_per_day or",
        ),
        ("no-date", "\"02-05\"", "\"02-30\"", 2, "a month and a day"),
        ("bare-each", "\"1400\"]", "1400]", 3, "exact decimal string"),
    ] {
        let wrong = two.replacen(from, to, 1);
        assert_ne!(wrong, two, "{case}");
        let said = said(&saved(case, &wrong), exit).encode();
        assert!(said.contains(why), "{case}: {said}");
    }
    let one_date = COLD.replacen("\"starts\": \"04-05\"", "\"starts_each\": [\"04-05\"]", 1);
    assert!(said(&saved("one-date", &one_date), 2).encode().contains("a date for each kiln in tons_per_day_each"));
    let eleven = WARM.replacen("\"79000\", ", "", 1);
    assert!(said(&saved("eleven", &eleven), 2).encode().contains("12 numbers, January first, not 11"));
    let share = WARM.replacen("\"93.5\"", "\"100\"", 1);
    assert!(said(&saved("share", &share), 2).encode().contains("from 50 to 99"));
}
