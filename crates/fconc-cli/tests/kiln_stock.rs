//! `fconc kiln stock` against `crates/fconc-world/reference/kiln_stock.py`, which does the same with other code (plan
//! §44.57, BD-144).

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const BEFORE: &str = include_str!("../../../fixtures/kiln_stock/before_the_season.json");
const DURING: &str = include_str!("../../../fixtures/kiln_stock/in_the_overhaul.json");
const TWO: &str = include_str!("../../../fixtures/kiln_stock/one_of_two_stands.json");
const ANSWERS: &str = include_str!("../../../fixtures/twin/kiln_stock_answers.json");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/kiln_stock").join(name)
}

fn saved(case: &str, text: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("kiln-stock-{case}.json"));
    std::fs::write(&path, text).unwrap();
    path
}

fn said(file: &Path, exit: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["kiln", "stock", "--input"]).arg(file).output().unwrap();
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

fn number(value: &Json) -> i64 {
    text(value).parse().unwrap()
}

/// Every field that the reference gives, in the command's answer.
fn same(answer: &Json, expected: &Json, name: &str) {
    let Json::Obj(fields) = expected else { panic!("an object") };
    assert_eq!(fields.len(), 10, "{name}");
    for (key, value) in fields {
        assert_eq!(at(answer, &["data", key]), value, "{key} of {name}");
    }
}

#[test]
fn the_examples_get_the_answers_of_the_reference() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(rows(&answers).len(), 3);
    for answer in rows(&answers) {
        let name = text(at(answer, &["file"]));
        same(&said(&fixture(name), 0), at(answer, &["data"]), name);
    }
}

/// What the reference says about a file that no example has.
fn reference(file: &Path) -> Json {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../fconc-world/reference/kiln_stock.py");
    let out = Command::new("python3").args(["-I", "-B", script]).arg(file).output().unwrap();
    assert!(out.status.success(), "kiln_stock.py: {}", String::from_utf8_lossy(&out.stderr));
    Json::parse(String::from_utf8(out.stdout).unwrap().trim()).unwrap()
}

/// Over a leap day, with a kiln that stands, deliveries on one day and no overhaul.
#[test]
fn a_plant_that_was_never_tried_gets_the_answer_of_the_reference() {
    let other = r#"{
        "schema": "fconc.kiln.stock.v1",
        "today": "2027-12-31",
        "kiln": {"tons_per_day": "1234.5", "runs_percent": "71.3", "now": "stands"},
        "clinker_store": {"holds_tons": "17001", "has_tons": "333"},
        "clinker_bought": [{"on": "2028-02-29", "tons": "4000"}, {"on": "2028-02-29", "tons": "41"}],
        "clinker_offered": {"tons": "2500"},
        "mills": {"tons_per_day": "1900.5", "clinker_per_ton": "0.777"},
        "cement_silos": {"holds_tons": "9000", "has_tons": "9000"},
        "sales": {"like": "Florida", "year_tons": "400003"}
    }"#;
    let file = saved("other", other);
    let found = said(&file, 0);
    same(&found, &reference(&file), "other");
    assert_eq!(at(&found, &["data", "without_overhaul"]), &Json::Null);
    assert_eq!(text(at(&found, &["data", "until"])), "2028-12-29");
}

/// One of three kilns runs, one stands, of one nothing is known, and only the last has an overhaul, which is under way.
#[test]
fn three_kilns_get_the_answer_of_the_reference() {
    let three = TWO
        .replacen(r#"["1600", "1400"]"#, r#"["1600", "1000.5", "700"]"#, 1)
        .replacen(r#"[null, "runs"]"#, r#"["runs", "stands", null]"#, 1)
        .replacen(r#"["2027-01-25", "2027-02-22"]"#, r#"[null, null, "2027-02-01"]"#, 1);
    let file = saved("three", &three);
    let found = said(&file, 0);
    same(&found, &reference(&file), "three");
    let moves = rows(at(&found, &["data", "moves"]));
    assert_eq!(moves.len(), 3);
    assert!(moves.iter().all(|kiln| rows(at(kiln, &["starts"])).is_empty()));
    assert_ne!(at(&found, &["data", "without_overhaul"]), &Json::Null);
}

/// The first kiln stands until 21 February. If the second one follows at once, cement is short in most of the plays.
#[test]
fn the_second_kiln_should_wait_until_the_stores_have_filled() {
    let answer = said(&fixture("one_of_two_stands.json"), 0);
    let moves = rows(at(&answer, &["data", "moves"]));
    assert_eq!(moves.len(), 2);
    assert_eq!(rows(at(&moves[0], &["starts"])).len(), 0);
    let second = rows(at(&moves[1], &["starts"]));
    assert_eq!((second.len(), text(at(&moves[1], &["kiln"]))), (49, "2"));
    assert_eq!(text(at(&second[2], &["starts"])), "2027-02-22");
    for key in ["plays_short", "short_tons", "one_in_ten_tons"] {
        assert_eq!(at(&second[2], &[key]), at(&answer, &["data", "plan", key]), "{key}");
    }
    let short = |row: &Json| number(at(row, &["short_tons"]));
    assert_eq!(text(at(&second[25], &["starts"])), "2027-08-02");
    assert!(5 * short(&second[25]) < 2 * short(&second[2]), "{}", second[25].encode());
    assert_eq!(rows(at(&answer, &["data", "starts"])).len(), 0);
    // A plant with one kiln has no kilns to move against each other.
    assert_eq!(at(&said(&fixture("in_the_overhaul.json"), 0), &["data", "moves"]), &Json::Null);
}

#[test]
fn an_early_overhaul_and_bought_clinker_help() {
    let planned = said(&fixture("before_the_season.json"), 0);
    let starts = rows(at(&planned, &["data", "starts"]));
    assert_eq!(starts.len(), 49);
    assert_eq!(text(at(&starts[8], &["starts"])), "2027-04-05");
    // The planned week is one of them, with the same plays.
    for key in ["plays_short", "short_tons", "one_in_ten_tons"] {
        assert_eq!(at(&starts[8], &[key]), at(&planned, &["data", "plan", key]), "{key}");
    }
    let alone = at(&planned, &["data", "one_plant"]);
    assert_eq!(rows(at(alone, &["starts"])).len(), 49);
    assert_eq!(at(&rows(at(alone, &["starts"]))[8], &["short_tons"]), at(alone, &["plan", "short_tons"]));
    let short = |row: &Json| number(at(row, &["short_tons"]));
    assert!(2 * short(&starts[1]) < short(&starts[8]), "{}", starts[1].encode());
    assert!(short(at(&planned, &["data", "without_overhaul"])) < short(&starts[1]));

    // In winter the store is full, and all of a ship finds no room.
    let ship = "\"clinker_bought\": [{\"on\": \"2027-03-01\", \"tons\": \"30000\"}], \"mills\"";
    let winter = said(&saved("winter", &BEFORE.replacen("\"mills\"", ship, 1)), 0);
    let room = |answer: &Json| number(at(answer, &["data", "plan", "no_room_tons"]));
    assert_eq!(room(&winter), room(&planned) + 30_000);
    assert_eq!(at(&winter, &["data", "plan", "short_tons"]), at(&planned, &["data", "plan", "short_tons"]));
    // An offer that comes on 1 March is that same plan.
    let march = &rows(at(&planned, &["data", "offered", "arrivals"]))[3];
    assert_eq!(text(at(march, &["on"])), "2027-03-01");
    for key in ["plays_short", "short_tons", "one_in_ten_tons", "no_room_tons"] {
        assert_eq!(at(march, &[key]), at(&winter, &["data", "plan", key]), "{key}");
    }

    let during = said(&fixture("in_the_overhaul.json"), 0);
    assert_eq!(rows(at(&during, &["data", "starts"])).len(), 0);
    // One plant's sales miss by more than a region's, so its stock runs out in more of the plays.
    let plan = |key: &str| number(at(&during, &["data", key, "plays_short"]));
    let alone = number(at(&during, &["data", "one_plant", "plan", "plays_short"]));
    assert!(2 * alone > 3 * plan("plan"), "{alone} and {}", plan("plan"));
    let alone = DURING.replacen("{\"on\": \"2027-06-28\", \"tons\": \"30000\"}", "", 1);
    assert_ne!(alone, DURING);
    let alone = said(&saved("alone", &alone), 0);
    let plays = |answer: &Json| number(at(answer, &["data", "plan", "plays_short"]));
    assert!(2 * plays(&during) < plays(&alone), "{} and {}", plays(&during), plays(&alone));
    assert_eq!(at(&during, &["epistemic", "decision_grade"]), &Json::Bool(false));
}

/// The store is full until the overhaul, and sales are over by winter: in between the ship may come when it likes.
#[test]
fn an_offered_ship_helps_only_between_the_overhaul_and_the_winter() {
    let answer = said(&fixture("before_the_season.json"), 0);
    let offered = at(&answer, &["data", "offered"]);
    let good: Vec<&str> = rows(at(offered, &["nearly_as_good"])).iter().map(text).collect();
    assert_eq!((good.first(), good.last()), (Some(&"2027-04-19"), Some(&"2027-09-13")));
    let arrivals = rows(at(offered, &["arrivals"]));
    assert_eq!(arrivals.len(), 53);
    assert_eq!(good.len(), 22);
    assert_eq!(text(at(&arrivals[0], &["saves_tons"])), "0");
    let of = |row: &Json, key: &str| number(at(row, &[key]));
    let plan = at(&answer, &["data", "plan"]);
    for row in arrivals {
        assert_eq!(of(row, "saves_tons"), of(plan, "short_tons") - of(row, "short_tons"));
        // What comes finds a use as cement, or no room, or is there in the end.
        assert!(of(row, "saves_tons") >= 0 && of(row, "saves_tons") * 92 <= 30_100 * 100, "{}", row.encode());
        assert!(of(row, "no_room_tons") <= of(plan, "no_room_tons") + 30_001);
    }
    // Sales that miss by more leave more short, but the days on which the ship helps are the same.
    let alone = at(&answer, &["data", "one_plant", "offered"]);
    assert_eq!(rows(at(alone, &["arrivals"])).len(), 53);
    assert_eq!(at(alone, &["nearly_as_good"]), at(offered, &["nearly_as_good"]));
    // Without an offer the field is there and empty.
    let without = said(&fixture("in_the_overhaul.json"), 0);
    assert_eq!(at(&without, &["data", "offered"]), &Json::Null);
}

#[test]
fn wrong_files_are_refused_in_plain_words() {
    for (case, from, to, exit, why) in [
        ("schema", "fconc.kiln.stock.v1", "fconc.kiln.year.v1", 2, "schema must be fconc.kiln.stock.v1"),
        ("field", "\"has_tons\": \"45000\"", "\"have_tons\": \"45000\"", 2, "Unknown field clinker_store.have_tons"),
        ("today", "2027-02-08", "2027-02-29", 2, "today takes a day from 2000-01-01 to 2099-12-31"),
        ("over", "2027-04-05", "2027-01-11", 2, "if the overhaul still goes on"),
        ("far", "2027-04-05", "2028-02-08", 2, "one of the 365 days"),
        ("now", "\"runs\"", "\"warm\"", 2, "now takes runs or stands"),
        ("full", "\"45000\"", "\"60001\"", 2, "clinker_store: has_tons is 60001, and holds_tons only 60000"),
        ("part", "\"0.92\"", "\"0.2\"", 2, "from 0.3 to 1"),
        ("bare", "\"1000000\"", "1000000", 3, "exact decimal string"),
        ("region", "Michigan", "Ohio", 2, "Indiana and Ohio; Michigan"),
        ("ship", "\"30000\"}", "\"30000\", \"on\": \"2027-05-03\"}", 2, "Unknown field clinker_offered.on"),
        ("nothing", "{\"tons\": \"30000\"}", "{\"tons\": \"0\"}", 2, "from 1 to"),
    ] {
        let wrong = BEFORE.replacen(from, to, 1);
        assert_ne!(wrong, BEFORE, "{case}");
        let said = said(&saved(case, &wrong), exit).encode();
        assert!(said.contains(why), "{case}: {said}");
    }
    let dates = r#"["2027-01-25", "2027-02-22"]"#;
    for (case, file, from, to, why) in [
        ("both", TWO, "\"now_each\": [null, \"runs\"]", "\"now\": \"runs\"", "either tons_per_day with now or"),
        ("each", BEFORE, "\"now\": \"runs\"", "\"now_each\": [\"runs\"]", "now_each goes with tons_per_day_each"),
        ("does", TWO, "[null, \"runs\"]", "[\"runs\"]", "now_each takes runs, stands or null for each kiln"),
        ("one-kiln", TWO, "[\"1600\", \"1400\"]", "[\"1600\"]", "tons_per_day_each takes 2 to 5 kilns, not 1"),
        ("rate", TWO, "\"1400\"", "\"20001\"", "tons_per_day_each takes"),
        ("start", TWO, "starts_each", "starts", "overhaul takes starts_each with several kilns"),
        ("dates", TWO, dates, "[\"2027-02-22\"]", "starts_each takes a day or null for each kiln"),
        ("none", TWO, dates, "[null, null]", "starts_each has no day"),
        ("gone", TWO, "2027-01-25", "2027-01-11", "if the overhaul still goes on"),
        ("lone", BEFORE, "\"starts\": \"2027-04-05\"", "\"starts_each\": [\"2027-04-05\"]", "in tons_per_day_each"),
    ] {
        let wrong = file.replacen(from, to, 1);
        assert_ne!(wrong, file, "{case}");
        let said = said(&saved(case, &wrong), 2).encode();
        assert!(said.contains(why), "{case}: {said}");
    }
    let past = DURING.replacen("2027-06-28", "2027-06-13", 1);
    assert!(said(&saved("past", &past), 2).encode().contains("on takes one of the 365 days"));
    // An overhaul of 28 days that began 27 days ago has its last day today.
    said(&saved("last", &BEFORE.replacen("2027-04-05", "2027-01-12", 1)), 0);
}
