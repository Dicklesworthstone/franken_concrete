//! `fconc twin closings` against the answers that `tools/twin/closings_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/closings_answers.json");

fn closings(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "closings"]).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{args:?}: {raw}");
    Json::parse(raw.trim()).unwrap()
}

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

fn number(value: &Json) -> f64 {
    text(value).parse().unwrap()
}

fn told(args: &[&str]) -> Json {
    field(&closings(args, 0), "data").clone()
}

/// What is left at the end of 2030 in the two readings: with the filed closings, and with those announced too.
fn left(data: &Json) -> (f64, f64) {
    let row = items(field(data, "left")).last().unwrap();
    assert_eq!(text(field(row, "end_of")), "2030");
    (number(field(row, "sold")), number(field(row, "sold_if_announced")))
}

fn plant<'a>(data: &'a Json, name: &str) -> &'a Json {
    items(field(data, "plants")).iter().find(|plant| text(field(plant, "name")) == name).unwrap()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 12);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (data, expected) = (told(&args), field(answer, "data"));
        for key in [
            "near",
            "within_km",
            "late_years",
            "sellers",
            "sold_2025",
            "left",
            "overdue_sold_2025",
            "idle_sold_2025",
            "by_coal",
            "others",
            "others_made_2025",
            "other_plants",
        ] {
            assert_eq!(field(&data, key), field(expected, key), "{args:?} {key}");
        }
        let (mine, theirs) = (items(field(&data, "plants")), items(field(expected, "plants")));
        assert_eq!(mine.len(), theirs.len(), "{args:?}");
        for (plant, expected) in mine.iter().zip(theirs) {
            assert_eq!(plant, expected, "{args:?}");
        }
    }
}

#[test]
fn it_is_labelled_as_plans_and_not_as_something_seen() {
    let response = closings(&[], 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "scope"), &Json::str("PlansNotForecast"));
    assert_eq!(field(data, "unit"), &Json::str("thousand short tons"));
    assert_eq!(field(data, "edition"), &Json::str("2025-11-28"));
    assert!(text(field(data, "credit")).contains("MIT licence"));
    assert!(text(field(data, "limitation")).contains("no forecast of ash"));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_ne!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
    for source in items(field(data, "sources")) {
        assert_eq!(text(field(source, "sha256")).len(), 64);
    }
}

#[test]
fn the_record_comes_with_every_answer() {
    for args in [&[][..], &["--near", "53033"]] {
        let data = told(args);
        let record = field(&data, "record");
        // Near the cement plants the plans of 2021 to 2024 came closer than every rival, and still many came true late.
        let judged = items(field(record, "judged"));
        let miss = |way: &str| {
            let row = judged.iter().find(|row| text(field(row, "way")) == way).unwrap();
            number(field(row, "near_percent"))
        };
        for rival in ["chances", "one_rate", "nobody_stops"] {
            assert!(miss("as_planned") < miss(rival), "{rival}");
        }
        for row in items(field(record, "on_time")) {
            assert!(number(field(row, "stopped_by_the_end_of_that_year_percent")) < 100.0);
        }
        assert_eq!(items(field(record, "by_edition")).len(), 7);
    }
}

#[test]
fn closings_that_were_only_announced_count_in_the_second_reading() {
    let nation = told(&[]);
    let (filed, announced) = left(&nation);
    assert!(announced < filed && filed < number(field(&nation, "sold_2025")), "{filed} {announced}");
    for row in items(field(&nation, "left")) {
        assert!(number(field(row, "sold_if_announced")) <= number(field(row, "sold")));
    }
    let data = told(&["--near", "48289", "--within-km", "30"]);
    let limestone =
        items(field(&data, "plants")).iter().find(|plant| text(field(plant, "name")).contains("Limestone")).unwrap();
    assert_eq!(field(limestone, "left_2030"), field(limestone, "sold_2025"));
    assert_eq!(field(limestone, "left_2030_if_announced"), &Json::str("0.0"));
    let [stop] = items(field(limestone, "stops")) else { panic!("one stop expected") };
    assert_eq!(items(stop), [Json::str("2029"), Json::str("100"), Json::str("announced")]);
}

#[test]
fn later_plans_leave_at_least_as_much() {
    let mut before = (0.0, 0.0);
    for late in ["0", "1", "2", "5", "10"] {
        let now = left(&told(&["--near", "48201", "--late", late]));
        assert!(now.0 >= before.0 && now.1 >= before.1, "{late}: {now:?} {before:?}");
        before = now;
    }
    // Ten years late, only what has stopped already is gone.
    assert_eq!(before.0, before.1);
}

#[test]
fn a_unit_that_burned_none_in_2026_is_told_apart_from_one_that_was_due() {
    let nation = told(&[]);
    let sandy = items(field(plant(&nation, "Sandy Creek Energy Station"), "stops"));
    assert_eq!(items(&sandy[0])[2], Json::str("idle"));
    let seattle = told(&["--near", "53033"]);
    let [centralia] = items(field(&seattle, "plants")) else { panic!("one plant expected") };
    assert_eq!(items(&items(field(centralia, "stops"))[0])[2], Json::str("due"));
    assert_eq!(left(&seattle), (0.0, 0.0));
    assert_eq!(field(&seattle, "idle_sold_2025"), &Json::str("0.0"));
}

#[test]
fn near_a_county_the_nearest_come_first_and_plants_without_a_sale_are_named() {
    let chicago = told(&["--near", "17031"]);
    let far: Vec<f64> = items(field(&chicago, "plants")).iter().map(|plant| number(field(plant, "km"))).collect();
    assert!(far.is_sorted() && far.iter().all(|km| *km <= 300.0), "{far:?}");
    assert_eq!(far.len() as f64, number(field(&chicago, "sellers")));
    let others = items(field(&chicago, "other_plants"));
    assert_eq!(others.len() as f64, number(field(&chicago, "others")));
    assert!(others.iter().any(|plant| text(field(plant, "name")) == "Powerton"));
    assert!(others.iter().all(|plant| [Json::Null, Json::str("0")].contains(field(plant, "sold_2025"))));
    let closer = told(&["--near", "17031", "--within-km", "150"]);
    assert!(number(field(&closer, "sellers")) < number(field(&chicago, "sellers")));
    // The nation lists only plants in doubt and does not name the others.
    let nation = told(&[]);
    assert!((items(field(&nation, "plants")).len() as f64) < number(field(&nation, "sellers")));
    assert_eq!((field(&nation, "other_plants"), field(&nation, "within_km")), (&Json::Null, &Json::Null));
}

#[test]
fn where_nothing_was_sold_there_is_no_percentage() {
    let data = told(&["--near", "06037"]);
    assert_eq!(field(&data, "sellers"), &Json::str("0"));
    for row in items(field(&data, "left")) {
        assert_eq!(field(row, "sold"), &Json::str("0.0"));
        assert_eq!((field(row, "percent"), field(row, "percent_if_announced")), (&Json::Null, &Json::Null));
    }
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    for (args, says) in [
        (&["--near", "02020"][..], "No county of the 48 joined states has the code"),
        (&["--near", "1703"], "No county of the 48 joined states has the code"),
        (&["--near", "Cook"], "No county of the 48 joined states has the code"),
        (&["--within-km", "100"], "--within-km goes with --near"),
        (&["--near", "17031", "--within-km", "0"], "--within-km is a whole number from 1 to 5000"),
        (&["--near", "17031", "--within-km", "5001"], "--within-km is a whole number from 1 to 5000"),
        (&["--near", "17031", "--within-km", "99.5"], "--within-km is a whole number from 1 to 5000"),
        (&["--late", "11"], "--late is a whole number from 0 to 10"),
        (&["--late", "-1"], "--late is a whole number from 0 to 10"),
        (&["--by", "2030"], "Unknown option --by"),
    ] {
        let response = closings(args, 2);
        let error = text(field(field(&response, "data"), "error"));
        assert!(error.contains(says), "{args:?}: {error}");
    }
}
