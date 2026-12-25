//! `fconc mix change` against the answers that `tools/twin/mix_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/mix_answers.json");
/// A tested mix of cement alone.
const PLAIN: [&str; 6] = ["--cement", "564", "--water", "254", "--psi", "5200"];
/// A tested blend with slag and ash.
const BLEND: [&str; 12] =
    ["--cement", "300", "--slag", "150", "--ash", "50", "--ash-class", "F", "--water", "200", "--psi", "6500"];

fn change(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["mix", "change"]).args(args).output().unwrap();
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

/// What the command says about a change of one of the two mixes.
fn told(tested: &[&str], change_to: &[&str]) -> Json {
    let args: Vec<&str> = tested.iter().chain(change_to).copied().collect();
    field(field(&change(&args, 0), "data"), "told").clone()
}

/// Why the command does not answer, after checking the code.
fn refused(tested: &[&str], change_to: &[&str]) -> String {
    let args: Vec<&str> = tested.iter().chain(change_to).copied().collect();
    let response = change(&args, 3);
    let refusal = field(&response, "refusal");
    assert_eq!(text(field(refusal, "code")), "FCONC-REF-190");
    text(field(refusal, "what")).to_owned()
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 11);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (response, expected) = (change(&args, 0), field(answer, "data"));
        let mine = field(field(&response, "data"), "told");
        // Piece by piece, so that a difference is easy to read.
        for key in [
            "tested",
            "new",
            "ash_class",
            "by",
            "expected_psi",
            "eight_of_ten_psi",
            "change_percent",
            "aci_table_psi",
            "cement_change_lb",
            "early",
            "need",
        ] {
            assert_eq!(field(mine, key), field(expected, key), "{args:?} {key}");
        }
        assert_eq!(mine, expected, "{args:?}");
    }
}

#[test]
fn without_options_it_lists_what_was_measured() {
    let response = change(&[], 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "told"), &Json::Null);
    assert_eq!(items(field(data, "mixes")).len(), 43);
    let swaps = items(field(data, "swaps"));
    assert_eq!(swaps.len(), 29);
    for swap in swaps {
        assert!(field(field(data, "reports"), text(field(swap, "report"))).get("sha256").is_some());
    }
    assert!(swaps.iter().any(|swap| field(swap, "alike") == &Json::Bool(true)));
    assert!(swaps.iter().any(|swap| field(swap, "alike") == &Json::Bool(false)));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_mix_that_is_only_asked_about_is_not_labelled_as_seen() {
    let args: Vec<&str> = PLAIN.iter().chain(&["--new-water", "240"]).copied().collect();
    let response = change(&args, 0);
    let data = field(&response, "data");
    assert_eq!((field(data, "mixes"), field(data, "swaps")), (&Json::Null, &Json::Null));
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
}

#[test]
fn water_and_ash_weaken_and_cement_strengthens() {
    for weaker in [&["--new-water", "215"][..], &["--new-cement", "270", "--new-ash", "80"], &["--new-cement", "280"]] {
        let said = told(&BLEND, weaker);
        assert!(number(field(&said, "expected_psi")) < 6500.0, "{weaker:?}");
        assert!(text(field(&said, "change_percent")).starts_with('-'), "{weaker:?}");
    }
    let stronger = told(&BLEND, &["--new-cement", "330"]);
    assert!(number(field(&stronger, "expected_psi")) > 6500.0);
    assert_eq!(field(&stronger, "cement_change_lb"), &Json::str("30"));
}

#[test]
fn between_two_mixes_of_cement_alone_acis_table_answers() {
    let said = told(&PLAIN, &["--new-water", "280"]);
    assert_eq!(field(&said, "by"), &Json::str("aci_table"));
    assert_eq!(field(&said, "expected_psi"), field(&said, "aci_table_psi"));
    assert_eq!(field(&said, "early"), &Json::Null);
    let said = told(&PLAIN, &["--new-cement", "464", "--new-ash", "100", "--ash-class", "F"]);
    assert_eq!(field(&said, "by"), &Json::str("rule"));
    assert_ne!(field(&said, "expected_psi"), field(&said, "aci_table_psi"));
    // The early strengths were measured on blends with slag.
    assert_eq!(field(&said, "early"), &Json::Null);
    assert_ne!(field(&told(&BLEND, &["--new-water", "210"]), "early"), &Json::Null);
}

#[test]
fn the_range_holds_the_answer_and_grows_with_the_change() {
    let ends = |said: &Json| {
        let [low, high] = items(field(said, "eight_of_ten_psi")) else { panic!("a pair expected") };
        let middle = number(field(said, "expected_psi"));
        assert!(number(low) < middle && middle < number(high));
        number(high) / number(low)
    };
    let small = ends(&told(&BLEND, &["--new-water", "210"]));
    let large = ends(&told(&BLEND, &["--new-water", "290"]));
    assert!(small < large, "{small} {large}");
    // It is wider where one of the mixes is cement alone.
    let plain = ends(&told(&PLAIN, &["--new-cement", "480", "--new-ash", "84", "--ash-class", "F"]));
    assert!(small < plain, "{small} {plain}");
}

#[test]
fn the_least_cement_reaches_the_strength_and_a_pound_less_does_not() {
    let said = told(&PLAIN, &["--need-psi", "5300"]);
    let need = field(&said, "need");
    assert_eq!(field(need, "expected_reaches"), &Json::Bool(false));
    let (middle, low) = (field(need, "least_for_expected"), field(need, "least_for_low_end"));
    assert!(number(field(low, "cementitious_lb")) > number(field(middle, "cementitious_lb")));
    let pounds: i64 = text(field(middle, "cementitious_lb")).parse().unwrap();
    for (asked, reaches) in [(pounds, true), (pounds - 1, false)] {
        let again = told(&PLAIN, &["--new-cement", &asked.to_string(), "--need-psi", "5300"]);
        assert_eq!(field(field(&again, "need"), "expected_reaches"), &Json::Bool(reaches), "{asked}");
    }
    assert_eq!(field(middle, "is_fewest_tried"), &Json::Bool(false));
    // The lower end of the tested range is told as such: still less might do.
    let easy = told(&PLAIN, &["--need-psi", "2200"]);
    let row = field(field(&easy, "need"), "least_for_expected");
    assert_eq!((text(field(row, "cementitious_lb")), field(row, "is_fewest_tried")), ("330", &Json::Bool(true)));
}

#[test]
fn swaps_that_the_rule_cannot_tell_are_refused() {
    let slag = refused(&PLAIN, &["--new-cement", "282", "--new-slag", "282"]);
    assert!(slag.contains("24.2% less to 18.7% more"), "{slag}");
    // With ash beside the slag, and the other way round, it is the same swap.
    refused(&PLAIN, &["--new-cement", "300", "--new-slag", "132", "--new-ash", "132", "--ash-class", "F"]);
    refused(&BLEND, &["--new-cement", "500", "--new-slag", "0", "--new-ash", "0"]);
    assert!(refused(&PLAIN, &["--new-cement", "423", "--new-ash", "141", "--ash-class", "C"]).contains("Class C"));
    // Nearly nobody tested a blend with so little slag or ash, and it is no way around the refusals.
    let crumbs = refused(&PLAIN, &["--new-cement", "554", "--new-slag", "10"]);
    assert!(crumbs.contains("554 lb of cement in 564 lb of cement, slag and ash"), "{crumbs}");
    refused(&["--cement", "560", "--slag", "4", "--water", "254", "--psi", "5200"], &["--new-slag", "250"]);
    // More ash than that was hardly ever put in place of cement alone, but between blends it was tried.
    let rich = refused(&PLAIN, &["--new-cement", "376", "--new-ash", "188", "--ash-class", "F"]);
    assert!(rich.contains("188 lb of ash in 564 lb") && rich.contains("more than 31% of ash"), "{rich}");
    told(&BLEND, &["--new-cement", "250", "--new-ash", "200", "--new-slag", "50"]);
    // Slag that comes in where both mixes have ash, or in place of the ash, was tried.
    told(&BLEND, &["--new-slag", "0", "--new-ash", "200"]);
    told(&BLEND, &["--new-slag", "200", "--new-ash", "0"]);
}

#[test]
fn mixes_unlike_all_that_were_tested_are_refused() {
    for (base, new, said) in [
        (
            PLAIN.as_slice(),
            &["--new-cement", "329"][..],
            "The new mix has 329 lb of cement. Cement alone was tested with 330 to 920 lb",
        ),
        (&PLAIN, &["--new-cement", "921", "--new-water", "300"], "The new mix has 921 lb of cement."),
        (&PLAIN, &["--new-water", "508"], "508 lb of water for 564 lb of cement. Cement alone was tested with 0.30 to"),
        (&PLAIN, &["--new-water", "169"], "169 lb of water"),
        (
            &PLAIN,
            &["--new-cement", "240", "--new-ash", "324", "--ash-class", "F"],
            "324 lb of ash in 564 lb of cement,",
        ),
        (&BLEND, &["--new-cement", "219"], "419 lb of cement, slag and ash. Blends were tested with 420 to 1050 lb"),
        (&BLEND, &["--new-cement", "851", "--new-water", "300"], "The new mix has 1051 lb"),
        (
            &BLEND,
            &["--new-water", "326"],
            "326 lb of water for 500 lb of cement, slag and ash. Blends were tested with",
        ),
        (&BLEND, &["--new-water", "119"], "119 lb of water"),
        (&BLEND, &["--new-water", "320"], "goes from 0.40 to 0.64. Changes of up to 0.22 were tested"),
    ] {
        let why = refused(base, new);
        assert!(why.contains(said), "{why}");
    }
    assert!(
        refused(&["--cement", "300", "--water", "150", "--psi", "4000"], &["--new-cement", "500"])
            .contains("tested mix")
    );
    // The ends themselves were tested.
    told(&PLAIN, &["--new-cement", "330", "--new-water", "150"]);
    told(&PLAIN, &["--new-cement", "920", "--new-water", "276"]);
    told(&BLEND, &["--new-cement", "850", "--new-water", "252"]);
    told(&BLEND, &["--new-water", "310"]);
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    let plain = PLAIN.as_slice();
    for (tested, new) in [
        (plain, &["--ash-class", "F", "--new-water", "240"][..]),
        (plain, &[]),
        (plain, &["--new-cement", "423", "--new-ash", "141"]),
        (plain, &["--new-cement", "423", "--new-ash", "141", "--ash-class", "N"]),
        (plain, &["--new-water", "240.5"]),
        (plain, &["--new-water", "-240"]),
        (plain, &["--new-water", "0240"]),
        (plain, &["--new-water", "5001"]),
        (plain, &["--need-psi", "999"]),
        (plain, &["--new-stone", "1800"]),
        (&["--cement", "564", "--water", "254"], &["--new-water", "240"]),
        (&["--cement", "564", "--psi", "5200"], &["--new-water", "240"]),
        (&["--water", "254", "--psi", "5200"], &["--new-water", "240"]),
        (&["--cement", "564", "--water", "254", "--psi", "20001"], &["--new-water", "240"]),
    ] {
        let args: Vec<&str> = tested.iter().chain(new).copied().collect();
        change(&args, 2);
    }
}
