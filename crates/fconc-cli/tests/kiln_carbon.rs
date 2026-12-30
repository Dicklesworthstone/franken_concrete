//! `fconc kiln carbon` against `crates/fconc-world/reference/kiln_carbon.py`, which was written from the words of 40 CFR
//! 98 and does the same with other code (plan §24, BD-035).

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const AVERAGE: &str = include_str!("../../../fixtures/kiln_carbon/average_dry_kiln.json");
const TWO: &str = include_str!("../../../fixtures/kiln_carbon/two_kilns.json");
const ANSWERS: &str = include_str!("../../../fixtures/kiln_carbon/answers.json");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/kiln_carbon").join(name)
}

fn saved(case: &str, text: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("kiln-carbon-{case}.json"));
    std::fs::write(&path, text).unwrap();
    path
}

fn said(file: &Path, exit: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["kiln", "carbon", "--input"]).arg(file).output().unwrap();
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

/// Every field that the reference gives, in the command's answer.
fn same(answer: &Json, expected: &Json, name: &str) {
    let Json::Obj(fields) = expected else { panic!("an object") };
    assert_eq!(fields.len(), 6, "{name}");
    for (key, value) in fields {
        assert_eq!(at(answer, &["data", key]), value, "{key} of {name}");
    }
}

/// What the reference says about a file.
fn reference(file: &Path) -> Json {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../fconc-world/reference/kiln_carbon.py");
    let out = Command::new("python3").args(["-I", "-B", script]).arg(file).output().unwrap();
    assert!(out.status.success(), "kiln_carbon.py: {}", String::from_utf8_lossy(&out.stderr));
    Json::parse(String::from_utf8(out.stdout).unwrap().trim()).unwrap()
}

fn changed(text: &str, changes: &[(&str, &str)]) -> String {
    changes.iter().fold(text.to_owned(), |text, (from, to)| {
        let new = text.replace(from, to);
        assert_ne!(new, text, "{from}");
        new
    })
}

#[test]
fn the_examples_get_the_answers_of_the_reference() {
    let answers = Json::parse(ANSWERS).unwrap();
    let Json::Obj(answers) = &answers else { panic!("an object") };
    assert_eq!(answers.len(), 2);
    for (name, expected) in answers {
        let answer = said(&fixture(name), 0);
        same(&answer, expected, name);
        assert_eq!(at(&answer, &["epistemic", "decision_grade"]), &Json::Bool(false));
    }
}

#[test]
fn files_that_were_never_tried_get_the_answers_of_the_reference() {
    for (case, changes) in [
        // Nothing measured in the stack, no cement, and a kiln whose size nobody tells.
        (
            "bare",
            &[
                ("  \"cement_short_tons\": \"1712000\",\n", ""),
                ("      \"measured_co2_t\": \"812450.5\",\n", ""),
                ("\"65.12\"", "\"66.999\""),
                ("\"61400\"", "\"61400.25\""),
            ][..],
        ),
        // Both stacks measured: the paragraphs of 98.86(a), and no fuel that still wants anything.
        ("measured", &[("\"rated_mmbtu_per_hour\": \"360\"", "\"measured_co2_t\": \"433217.77\"")][..]),
        // A small kiln, with more tires than the rule lets a large one take unmeasured.
        ("small", &[("\"360\"", "\"250\""), ("\"4800\"", "\"9800\""), ("\"3.4\"", "\"0\"")][..]),
        ("tires", &[("\"360\"", "\"250.01\""), ("\"4800\"", "\"9800\""), ("\"0.62\"", "\"12.345\"")][..]),
        // Municipal waste of which the plant knows the biogenic part, and gas by its measured heat.
        (
            "waste",
            &[
                ("\"Wood and Wood Residuals (dry basis)\"", "\"Municipal Solid Waste\""),
                ("\"10300\"", "\"10300\", \"biogenic_pct\": \"51.5\""),
                ("\"262000000\"", "\"462000000.5\", \"mmbtu_per_unit\": \"0.001037\""),
            ][..],
        ),
    ] {
        let file = saved(case, &changed(TWO, changes));
        same(&said(&file, 0), &reference(&file), case);
    }
    // Without fuels only the stone is told, and the total stays open.
    let start = AVERAGE.find("\"fuels\"").unwrap();
    let end = start + AVERAGE[start..].find(']').unwrap() + 1;
    let file = saved("no-fuels", &format!("{}\"fuels\": null{}", &AVERAGE[..start], &AVERAGE[end..]));
    let answer = said(&file, 0);
    same(&answer, &reference(&file), "no-fuels");
    assert_eq!(at(&answer, &["data", "plant", "co2_t"]), &Json::Null);
    assert_eq!(at(&answer, &["data", "among_plants", "per_t_clinker"]), &Json::Null);
    assert_eq!(text(at(&answer, &["data", "plant", "stone_co2_t"])), "492931.2");
}

#[test]
fn it_says_what_is_worth_measuring_and_where_the_plant_stands() {
    let two = said(&fixture("two_kilns.json"), 0);
    let kilns = rows(at(&two, &["data", "kilns"]));
    // The stack of one kiln was measured, so its fuels want nothing. The other is large and burns petroleum coke by the
    // heat of its analysis, where the rule wants its carbon.
    let wanted = |kiln: &Json, name: &str| {
        let fuels = rows(at(kiln, &["fuels"]));
        let row = fuels.iter().find(|row| text(at(row, &["fuel"])) == name).unwrap();
        text(at(row, &["still_wanted"])).to_owned()
    };
    assert_eq!(wanted(&kilns[0], "Petroleum Coke"), "nothing");
    assert_eq!(wanted(&kilns[1], "Petroleum Coke"), "its measured carbon");
    assert_eq!(wanted(&kilns[1], "Natural gas"), "its measured heat");
    assert_eq!(wanted(&kilns[1], "Bituminous"), "nothing");
    assert_eq!(text(at(&kilns[0], &["measured_less_worked_out_pct"])), "-1.1");
    assert_eq!(at(&kilns[1], &["measured_co2_t"]), &Json::Null);
    // North measured neither its uncalcined oxides nor the carbon in its feed.
    let assumed = rows(at(&two, &["data", "assumed"]));
    let north = assumed.iter().filter(|row| text(at(row, &["kiln"])) == "north").count();
    assert_eq!((north, assumed.len()), (3, 5));
    let average = said(&fixture("average_dry_kiln.json"), 0);
    assert_eq!(text(at(&average, &["data", "kilns"]).pick("clinker_factor")), "0.5321");
    let place = at(&average, &["data", "among_plants", "per_t_clinker", "yours_is"]);
    assert_eq!(text(place), "between the middle and the highest quarter");
}

#[test]
fn wrong_files_are_refused_in_plain_words() {
    for (case, from, to, exit, why) in [
        ("schema", "fconc.kiln.carbon.v1", "fconc.kiln.year.v1", 2, "schema must be fconc.kiln.carbon.v1"),
        ("year", "\"2025\"", "\"2022\"", 2, "year must be from 2023 to 2026"),
        (
            "field",
            "\"dry_short_tons\": \"71500\"",
            "\"wet_short_tons\": \"71500\"",
            2,
            "Unknown field raw_materials.wet",
        ),
        ("bare", "\"768000\"", "768000", 3, "exact decimal string"),
        ("month", "\"month\": \"12\"", "\"month\": \"11\"", 2, "month \\\"11\\\" stands there twice"),
        ("name", "\"name\": \"south\"", "\"name\": \"north\"", 2, "name \\\"north\\\" stands there twice"),
        (
            "lime",
            ", \"cao_pct\": \"64.7\", \"uncalcined_cao_pct\": \"1.9\"",
            "",
            2,
            "month 02 needs cao_pct and mgo_pct",
        ),
        ("more", "\"uncalcined_cao_pct\": \"1.9\"", "\"uncalcined_cao_pct\": \"64.8\"", 2, "more uncalcined than all"),
        ("whole", "\"cao_pct\": \"64.7\"", "\"cao_pct\": \"98.7\"", 2, "come to more than 100%"),
        ("fuel", "\"Bituminous\"", "\"Coal\"", 2, "the rule has no fuel \\\"Coal\\\"; it has Anthracite; Bituminous"),
        ("unit", "\"unit\": \"scf\"", "\"unit\": \"therms\"", 2, "unit of Natural gas is \\\"scf\\\" or \\\"mmbtu\\\""),
        ("twice", "\"fuel\": \"Bituminous\"", "\"fuel\": \"Tires\"", 2, "fuel \\\"Tires\\\" stands there twice"),
        ("gas", "\"262000000\"", "\"262000000\", \"carbon_pct\": \"70\"", 2, "carbon_pct is for fuels in short tons"),
        ("both", "\"1523000\"", "\"1523000\", \"mmbtu_per_unit\": \"1\"", 2, "needs no mmbtu_per_unit"),
        ("stack", "\"812450.5\"", "\"8000\"", 2, "less than the biogenic CO2 of its fuels"),
        ("fine", "\"0.14\"", "\"0.1234\"", 2, "at most 3 decimals"),
    ] {
        let wrong = TWO.replacen(from, to, 1);
        assert_ne!(wrong, TWO, "{case}");
        let said = said(&saved(case, &wrong), exit).encode();
        assert!(said.contains(why), "{case}: {said}");
    }
}

/// One field of the only row of a list.
trait Pick {
    fn pick(&self, key: &str) -> &Json;
}

impl Pick for Json {
    fn pick(&self, key: &str) -> &Json {
        let [row] = rows(self) else { panic!("one row: {}", self.encode()) };
        at(row, &[key])
    }
}
