//! `fconc mix salt` against the answers that `tools/twin/salt_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/salt_answers.json");
const PLAIN: [&str; 6] = ["--exposure", "sea", "--cement", "700", "--water", "280"];

fn salt(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["mix", "salt"]).args(args).output().unwrap();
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

/// What the command says about 700 lb of cement and 280 lb of water, with more options.
fn told(more: &[&str]) -> Json {
    field(field(&salt(&[&PLAIN[..], more].concat(), 0), "data"), "told").clone()
}

/// Why the command does not answer, after checking the code.
fn refused(args: &[&str]) -> String {
    let response = salt(args, 3);
    let refusal = field(&response, "refusal");
    assert_eq!(text(field(refusal, "code")), "FCONC-REF-190");
    text(field(refusal, "what")).to_owned()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 10);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (salt(&args, 0), field(answer, "data"));
        let mine = field(field(&response, "data"), "told");
        // Piece by piece, so that a difference is easy to read.
        for key in ["level_percent", "cover_in", "mix", "new", "new_over_old"] {
            assert_eq!(field(mine, key), field(expected, key), "{args:?} {key}");
        }
        assert_eq!(mine, expected, "{args:?}");
    }
}

#[test]
fn without_options_it_lists_the_concretes_behind_the_rule() {
    let response = salt(&[], 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "told"), &Json::Null);
    let mixes = items(field(data, "mixes"));
    assert_eq!(mixes.len(), 40);
    for region in ["SWEDEN", "FLORIDA", "ZHANJIANG", "VIRGINIA", "TAMPA"] {
        assert_eq!(text(field(field(field(data, "sources"), region), "sha256")).len(), 64);
    }
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_mix_that_is_only_asked_about_is_not_labelled_as_seen() {
    let response = salt(&[&PLAIN[..], &["--level", "0.4"]].concat(), 0);
    assert_eq!(field(field(&response, "data"), "mixes"), &Json::Null);
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
}

#[test]
fn a_cover_is_reached_when_the_level_is_that_deep() {
    let mut before = [0.0; 3];
    for cover in ["0.75", "1.00", "1.25", "1.50", "1.75", "2.00"] {
        let said = told(&["--level", "0.7", "--cover-in", cover]);
        assert_eq!(text(field(&said, "cover_in")), cover);
        let mix = field(&said, "mix");
        let when = field(mix, "reaches_cover");
        let years = ["soonest", "expected", "latest"].map(|key| match field(when, key) {
            Json::Null => f64::INFINITY,
            found => number(field(found, "years")),
        });
        assert!(years[0] <= years[1] && years[1] <= years[2], "{cover}: {years:?}");
        // A deeper cover is reached no sooner.
        assert!(years.iter().zip(before).all(|(now, then)| *now >= then), "{cover}: {years:?}");
        before = years;
        for row in items(field(mix, "by_age")) {
            let Json::Str(depth) = field(row, "expected_in") else { continue };
            // Depths are rounded to a tenth of an inch.
            let (depth, cover): (f64, f64) = (depth.parse().unwrap(), cover.parse().unwrap());
            if number(field(row, "years")) < years[1] {
                assert!(depth <= cover + 0.05, "{cover}");
            } else {
                assert!(depth >= cover - 0.05, "{cover}");
            }
        }
    }
}

#[test]
fn what_keeps_salt_out_is_less_water_and_more_of_the_rest() {
    let ratio = |more: &[&str]| {
        let said = told(&[&["--level", "0.4"][..], more].concat());
        let found = field(&said, "new_over_old");
        let [low, expected, high] = ["low", "expected", "high"].map(|key| number(field(found, key)));
        assert!(low < expected && expected < high);
        expected
    };
    let ash = ratio(&["--new-cement", "560", "--new-ash", "140", "--ash-class", "F"]);
    let more_ash = ratio(&["--new-cement", "490", "--new-ash", "210", "--ash-class", "F"]);
    let most_ash = ratio(&["--new-cement", "420", "--new-ash", "280", "--ash-class", "F"]);
    assert!(more_ash < ash && ash < 1.0);
    // More than 30% ash counts no further.
    assert_eq!(more_ash.to_bits(), most_ash.to_bits());
    let less_water = ratio(&["--new-water", "266"]);
    assert!(ratio(&["--new-cement", "280", "--new-slag", "420", "--new-water", "266"]) < 0.6 * less_water);
    assert!(ratio(&["--new-cement", "651", "--new-silica", "49"]) < 1.0);
    assert!(ratio(&["--new-water", "245"]) < 1.0);
    assert!(ratio(&["--new-water", "315"]) > 1.0);
    // The level does not matter for the ratio, and a mix alone has none.
    let said = told(&["--level", "1", "--new-water", "315"]);
    assert_eq!(field(&said, "new_over_old"), field(&told(&["--level", "0.2", "--new-water", "315"]), "new_over_old"));
    let alone = told(&["--level", "0.4"]);
    assert_eq!((field(&alone, "new"), field(&alone, "new_over_old")), (&Json::Null, &Json::Null));
}

#[test]
fn what_nobody_measured_is_refused() {
    let of = |mix: &[&str], more: &[&str]| refused(&[mix, &["--level", "0.4"], more].concat());
    let sea = |parts: &[&'static str]| [&["--exposure", "sea"], parts].concat();
    for (mix, more, said) in [
        (sea(&["--cement", "640", "--water", "256"]), &[][..], "The first mix has 640 lb"),
        (sea(&["--cement", "1041", "--water", "400"]), &[], "Mixes with 650 to 1040 lb were measured"),
        (sea(&["--cement", "700", "--water", "244"]), &[], "Cement alone was measured with 0.35 to 0.50 lb of water"),
        (sea(&["--cement", "700", "--water", "351"]), &[], "The first mix has 351 lb of water for 700 lb"),
        (PLAIN.to_vec(), &["--new-cement", "669", "--new-silica", "31"], "31 lb of silica fume in 700 lb"),
        (PLAIN.to_vec(), &["--new-cement", "620", "--new-silica", "80"], "Mixes with 5 to 10% were measured"),
        (
            PLAIN.to_vec(),
            &["--new-cement", "350", "--new-slag", "350", "--new-water", "266"],
            "350 lb of slag in 700 lb",
        ),
        (
            PLAIN.to_vec(),
            &["--new-cement", "280", "--new-slag", "420"],
            "Mixes with slag were measured with 0.35 to 0.38 lb",
        ),
        (
            PLAIN.to_vec(),
            &["--new-cement", "210", "--new-slag", "450", "--new-silica", "40"],
            "slag together with ash or silica fume",
        ),
        (
            PLAIN.to_vec(),
            &[
                "--new-cement",
                "420",
                "--new-ash",
                "230",
                "--new-silica",
                "50",
                "--ash-class",
                "F",
                "--new-water",
                "255",
            ],
            "280 lb of silica fume and ash in 700 lb",
        ),
        (
            PLAIN.to_vec(),
            &["--new-cement", "560", "--new-ash", "140", "--ash-class", "C"],
            "Only one bridge behind this rule had Class C ash",
        ),
        (PLAIN.to_vec(), &["--cover-in", "3"], "--cover-in 3 is outside of 0.50 to 2.00"),
        (PLAIN.to_vec(), &["--cover-in", "0.49"], "--cover-in 0.49 is outside"),
    ] {
        let why = of(&mix, more);
        assert!(why.contains(said), "{why}");
    }
    for level in ["0.19", "1.01", "0"] {
        let why = refused(&[&PLAIN[..], &["--level", level]].concat());
        assert!(why.contains("is outside of 0.20 to 1.00"), "{why}");
    }
    // The ends themselves were measured.
    for (mix, more) in [
        (sea(&["--cement", "1040", "--water", "364"]), &["--cover-in", "0.5"][..]),
        (sea(&["--cement", "650", "--water", "325"]), &["--cover-in", "2.00"]),
        (sea(&["--cement", "140", "--slag", "560", "--water", "266"]), &[]),
        (sea(&["--cement", "665", "--silica", "35", "--water", "175"]), &[]),
    ] {
        for level in ["0.20", "1.00"] {
            salt(&[&mix[..], &["--level", level], more].concat(), 0);
        }
    }
}

#[test]
fn road_decks_and_sea_air_are_refused_with_the_reason() {
    let at = |exposure: &'static str| {
        refused(&["--exposure", exposure, "--cement", "700", "--water", "280", "--level", "0.4"])
    };
    let deck = at("deck");
    assert!(deck.contains("16 decks with one specification") && deck.contains("from 0.18 to 2.62"), "{deck}");
    assert!(at("sea-air").contains("only the sea's wind reaches"));
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    let level = ["--level", "0.4"];
    for args in [
        PLAIN.to_vec(),
        [&PLAIN[2..], &level].concat(),
        [&PLAIN[..4], &level].concat(),
        [&["--exposure", "lake"], &PLAIN[2..], &level].concat(),
        [&PLAIN[..], &["--level", "0.401"]].concat(),
        [&PLAIN[..], &["--level", "high"]].concat(),
        [&PLAIN[..], &level, &["--cover-in", "1.255"]].concat(),
        [&PLAIN[..], &level, &["--ash", "100"]].concat(),
        [&PLAIN[..], &level, &["--ash-class", "F"]].concat(),
        [&PLAIN[..], &level, &["--new-water", "280"]].concat(),
        [&PLAIN[..], &level, &["--new-water", "280.5"]].concat(),
        [&PLAIN[..], &level, &["--years", "50"]].concat(),
    ] {
        salt(&args, 2);
    }
}
