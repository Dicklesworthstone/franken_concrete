//! `fconc twin heat` against the archived table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/heat.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "heat"]).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{raw}");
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

#[test]
fn the_list_names_every_case_and_says_how_far_off_it_is() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let archived = Json::parse(TABLE).unwrap();
    let (shown, all) = (items(field(data, "cases")), items(field(&archived, "cases")));
    assert_eq!(shown.len(), all.len());
    for (short, full) in shown.iter().zip(all) {
        for key in short.keys() {
            assert_eq!(short.get(key), full.get(key), "{key}");
        }
        assert!(short.get("far_off").is_some());
        assert!(short.get("thermometers").is_none() && short.get("shell").is_none(), "--case shows the rows");
    }
    let made = field(data, "made_with");
    assert_eq!(made, field(&archived, "made_with"));
    assert_eq!(text(field(made, "frankensim")).len(), 40);
    assert_eq!(field(made, "tests_passed"), field(made, "tests_run"), "a solution is kept only when every test passed");
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(text(field(epistemic, "weakest_class")), "ModelledUncalibrated");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_column_shows_each_thermometer_beside_what_was_computed_there() {
    let response = run(&["--case", "austin-column-8"], 0);
    let cases = items(field(field(&response, "data"), "cases"));
    assert_eq!(cases.len(), 1);
    let thermometers = items(field(&cases[0], "thermometers"));
    assert_eq!(thermometers.len(), 11);
    for one in thermometers {
        let hours: usize = text(field(one, "hours")).parse().unwrap();
        assert_eq!(items(field(one, "computed_f")).len(), hours);
        assert_eq!(items(field(one, "measured_f")).len(), hours);
        assert_eq!(items(field(one, "reaches")).len(), 3);
    }
    // The centre peaked at 143.6 F in the concrete and at 123.7 F in the solution: the unsafe side.
    let centre = &thermometers[0];
    assert_eq!(text(field(centre, "name")), "C centre");
    assert_eq!(text(field(field(centre, "measured_peak"), "f")), "143.6");
    assert_eq!(text(field(field(centre, "computed_peak"), "f")), "123.7");
    let off = field(&cases[0], "far_off");
    assert_eq!((text(field(off, "centre_peak_f")), text(field(off, "widest_difference_f"))), ("-19.9", "-20.5"));
    // The heat in the cement decides the centre: a tenth more of it warms the peak by 7 F, a tenth more wind not at all.
    let moves = items(field(&cases[0], "what_moves_it"));
    let up = |input: &str| {
        let row = moves.iter().find(|row| text(field(row, "input")) == input).unwrap();
        text(&items(field(row, "centre_peak_f"))[0]).parse::<f64>().unwrap()
    };
    assert_eq!(moves.len(), 13);
    assert!(up("heat of a pound of cement and fly ash") > 7.0 && up("wind").abs() < 0.5);
}

#[test]
fn a_kiln_says_whether_its_lining_was_fitted_to_the_shell_it_is_shown_beside() {
    for (id, fitted, stretches) in [("kiln-elizabeth", true, 60), ("kiln-mugher", false, 7)] {
        let response = run(&["--case", id], 0);
        let case = &items(field(field(&response, "data"), "cases"))[0];
        assert_eq!(field(case, "fitted_to_its_own_shell"), &Json::Bool(fitted));
        assert_eq!(text(field(case, "lining_from")), "kiln-elizabeth");
        assert!(case.get("what_moves_it").is_none(), "only the columns were solved with other inputs");
        assert_eq!(items(field(case, "shell")).len(), stretches);
        assert_eq!(items(field(case, "inside")).len(), 30);
    }
}

#[test]
fn an_unknown_case_and_an_unknown_option_are_usage_errors() {
    for args in [&["--id", "kiln-mugher"][..], &["austin-column-8"], &["--case"]] {
        run(args, 2);
    }
    let response = run(&["--case", "kiln-of-mine"], 2);
    assert!(text(field(field(&response, "data"), "error")).ends_with("run fconc twin heat for the ids"));
}
