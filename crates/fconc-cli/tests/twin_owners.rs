//! `fconc twin owners` against the answers that `tools/twin/owners_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/owners_answers.json");

fn owners(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "owners"]).args(args).output().unwrap();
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

fn data(args: &[&str]) -> Json {
    field(&owners(args, 0), "data").clone()
}

/// Which plants a company had on a day.
fn plants_of(day: &str, company: &str) -> Vec<String> {
    let said = data(&["--as-of", day]);
    let companies = items(field(field(&said, "on"), "companies"));
    let found = companies.iter().find(|row| text(field(row, "company")) == company);
    let plants: Vec<String> = found
        .map_or(Vec::new(), |row| items(field(row, "at")).iter().map(|at| text(&items(at)[0]).to_owned()).collect());
    if let Some(row) = found {
        assert_eq!(text(field(row, "plants")), plants.len().to_string());
    }
    plants
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 11);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (mine, expected) = (data(&args), field(answer, "data"));
        for key in ["on", "plant", "sales", "held"] {
            assert_eq!(field(&mine, key), field(expected, key), "{args:?} {key}");
        }
    }
}

#[test]
fn a_merger_moves_every_plant_in_one_day() {
    // Holcim and Lafarge became one company on 10 July 2015, by USGS's yearbook and by MSHA's record.
    let (lafarge, holcim) = (plants_of("2015-07-09", "Lafarge S A"), plants_of("2015-07-09", "Holcim Ltd"));
    let both = plants_of("2015-07-10", "Holcim Ltd");
    assert!(!lafarge.is_empty() && !holcim.is_empty());
    assert!(lafarge.iter().all(|plant| both.contains(plant)), "{lafarge:?} {both:?}");
    assert!(plants_of("2015-07-10", "Lafarge S A").is_empty());
}

#[test]
fn without_a_day_it_tells_of_the_last_one() {
    let (last, response) = (data(&[]), owners(&[], 0));
    let through = text(field(&last, "through")).to_owned();
    assert_eq!(field(&last, "on"), field(&data(&["--as-of", &through]), "on"));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(&last, "last_evidence_us"));
}

#[test]
fn the_record_says_how_often_the_days_are_right() {
    let said = data(&["--id", "1300125"]);
    assert_eq!(field(&said, "counts"), &Json::Null);
    let count =
        |whose: &str, key: &str| -> u32 { text(field(field(field(&said, "record"), whose), key)).parse().unwrap() };
    for whose in ["plants", "plants_dated_to_31_days", "sales", "shares"] {
        let (all, month, year) = (count(whose, "all"), count(whose, "within_31_days"), count(whose, "within_a_year"));
        assert!(count(whose, "in_time") <= month && month <= year);
        assert_eq!(all, year + count(whose, "farther") + count(whose, "never"));
        assert!(count(whose, "there_before") <= count(whose, "never"));
    }
    // What the answer always says about itself has the same numbers.
    let [all, month, never] = ["all", "within_31_days", "never"].map(|key| count("plants", key));
    let [shares, unseen] = ["all", "never"].map(|key| count("shares", key));
    let itself = format!(
        "of {all} changes of owner in the sales of plants and companies that USGS tells of, {month} stand within 31 days \
         of its time and {never} nowhere; of {shares} in the sales of a partner's share, {unseen} nowhere"
    );
    assert!(text(field(&said, "limitation")).contains(&itself), "{itself}");
    // Every sale of the plant has the Survey's own words and the page they stand on.
    for sale in items(field(&said, "sales")) {
        let usgs = field(sale, "usgs");
        assert!(text(field(usgs, "words")).len() > 20 && text(field(usgs, "page")).parse::<u32>().is_ok());
    }
}

#[test]
fn it_names_no_person() {
    let said = data(&["--id", "0801318"]);
    let first = &items(field(field(&said, "plant"), "spells"))[0];
    assert_eq!(text(field(first, "controller")), "(a person)");
}

#[test]
fn a_name_that_stands_for_two_companies_counts_under_both() {
    // MSHA has Buda, Texas, under "Eagle Materials Inc & Heidelberger Zement Ag".
    for company in ["Eagle Materials Inc", "Heidelberg Materials AG"] {
        assert!(plants_of("2015-07-10", company).contains(&"4102781".to_owned()), "{company}");
        let said = data(&["--company", company]);
        let found = items(field(&said, "held")).iter().any(|spell| text(field(spell, "msha_id")) == "4102781");
        assert!(found, "{company}");
    }
}

#[test]
fn questions_that_it_cannot_answer_are_usage_errors() {
    for (args, reason) in [
        (&["--as-of", "1994-12-30"][..], "1994-12-31 to"),
        (&["--as-of", "2030-01-01"], "1994-12-31 to"),
        (&["--as-of", "2015-02-29"], "written like"),
        (&["--as-of", "7/10/2015"], "written like"),
        (&["--id", "9999999"], "list the plants"),
        // MSHA files this one under cement; the table leaves it out and says why.
        (&["--id", "4000039"], "left out of this table: a quarry"),
        (&["--company", "la"], "at least three letters"),
        (&["--company", "éé"], "at least three letters"),
        (&["--company", "no such company"], "try a later one"),
        (&["--id", "1300125", "--as-of", "2015-07-10"], "one of --as-of"),
    ] {
        let response = owners(args, 2);
        let said = text(field(field(&response, "data"), "error")).to_owned();
        assert!(said.contains(reason), "{args:?}: {said}");
    }
}
