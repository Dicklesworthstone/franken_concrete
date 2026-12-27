//! End-to-end proper-score known answers, exact wire values and malformed-forecast refusals.

use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use fconc_wire::verbs::Verb;
use std::process::Command;

struct Response {
    stdout: String,
    value: Json,
}

fn run(args: &[&str], expected_exit: i32) -> Response {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().expect("run forecast calculator");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 JSON");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(expected_exit), "fconc {args:?}\n{stdout}\n{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let value = Json::parse(stdout.trim()).expect("one complete JSON envelope");
    assert_eq!(value.get("exit"), Some(&Json::Int(i128::from(expected_exit))));
    assert_eq!(value.get("world").and_then(|world| world.get("effects_real")), Some(&Json::Bool(false)));
    let epistemic = value.get("epistemic").expect("epistemic summary");
    assert_eq!(epistemic.get("decision_grade"), Some(&Json::Bool(false)));
    assert_eq!(epistemic.get("weakest_class"), Some(&Json::str("Assumed")));
    assert_eq!(NoClaimFlags::verify(epistemic.get("no_claim").expect("claim limits")), Ok(NoClaimFlags));
    assert_eq!(value.get("receipts"), Some(&Json::Arr(Vec::new())));
    for name in NoClaimFlags::NAMES {
        assert_eq!(stdout.matches(name).count(), 1, "{name}: {stdout}");
    }
    Response { stdout, value }
}

fn score(options: &[&str], exit: i32) -> Response {
    let mut args = vec!["forecast", "score"];
    args.extend_from_slice(options);
    run(&args, exit)
}

fn data(response: &Response) -> &Json {
    response.value.get("data").expect("calculation data")
}

fn exact(value: &Json, numerator: &str, denominator: &str, unit: &str) {
    assert_eq!(value.get("numerator"), Some(&Json::str(numerator)));
    assert_eq!(value.get("denominator"), Some(&Json::str(denominator)));
    assert_eq!(value.get("unit"), Some(&Json::str(unit)));
}

fn exact_score(response: &Response, numerator: &str, denominator: &str, unit: &str) {
    let data = data(response);
    assert_eq!(response.value.get("verb"), Some(&Json::str("forecast score")));
    assert_eq!(data.get("scope"), Some(&Json::str("SimToy")));
    assert_eq!(data.get("direction"), Some(&Json::str("LowerIsBetter")));
    assert_eq!(data.get("target_unit"), Some(&Json::str(unit)));
    exact(data.get("score").expect("exact score"), numerator, denominator, unit);
}

fn refused(options: &[&str], number: u16) {
    let response = score(options, 3);
    assert_eq!(
        response.value.get("refusal").and_then(|refusal| refusal.get("code")),
        Some(&Json::str(&format!("FCONC-REF-{number}"))),
        "{}",
        response.stdout
    );
}

// These trusted registry examples use plain tokens and single-quoted list arguments, without shell execution.
fn example_words(example: &str) -> Vec<String> {
    let mut quoted = false;
    let mut word = String::new();
    let mut words = Vec::new();
    for character in example.chars() {
        if character == '\'' {
            quoted = !quoted;
        } else if character.is_whitespace() && !quoted {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        } else {
            word.push(character);
        }
    }
    assert!(!quoted, "unclosed example quote");
    if !word.is_empty() {
        words.push(word);
    }
    words
}

#[test]
fn every_robot_docs_example_has_an_independent_exact_known_answer() {
    let answers = [
        ("QuantileScore", "17", "8", "tonne"),
        ("Winkler", "30", "1", "index_points"),
        ("WIS", "5", "1", "index_points"),
        ("BinaryBrier", "1", "25", "ratio"),
        ("CategoricalBrier", "13", "50", "ratio"),
    ];
    let examples = Verb::ForecastScore.spec().examples;
    assert_eq!(examples.len(), answers.len());
    for (example, (rule, numerator, denominator, unit)) in examples.iter().zip(answers) {
        let words = example_words(example);
        assert_eq!(words[0], "fconc");
        let args: Vec<_> = words[1..].iter().map(String::as_str).collect();
        let response = run(&args, 0);
        exact_score(&response, numerator, denominator, unit);
        assert_eq!(data(&response).get("rule"), Some(&Json::str(rule)));
        assert!(data(&response).get("normalization").is_some());
        assert!(data(&response).get("limitation").is_some());
        for absent in ["registered", "witnessed", "skill", "calibrated", "counted"] {
            assert!(data(&response).get(absent).is_none(), "a calculator cannot claim {absent}");
        }
    }
}

#[test]
fn quantile_operands_and_large_integer_outcomes_survive_the_wire_exactly() {
    let response = score(
        &[
            "--rule", "quantile",
            "--quantiles", "0.5:9007199254740993:2",
            "--outcome", "9007199254740994",
            "--unit", "index_points",
        ],
        0,
    );
    exact_score(&response, "1", "1", "index_points");
    let forecast = data(&response).get("forecast").unwrap();
    let Json::Arr(points) = forecast.get("quantiles").unwrap() else { panic!("quantile array") };
    exact(points[0].get("level").unwrap(), "1", "2", "ratio");
    exact(points[0].get("value").unwrap(), "9007199254740993", "1", "index_points");
    exact(points[0].get("weight").unwrap(), "2", "1", "ratio");
    exact(data(&response).get("outcome").unwrap(), "9007199254740994", "1", "index_points");
}

#[test]
fn binary_and_categorical_brier_keep_their_different_normalizations_and_outcomes() {
    let binary = score(&["--rule", "brier", "--probability", "0.8", "--outcome", "1"], 0);
    let categorical = score(&["--rule", "categorical", "--probabilities", "0.2,0.8", "--outcome", "1"], 0);
    exact_score(&binary, "1", "25", "ratio");
    exact_score(&categorical, "2", "25", "ratio");
    assert_eq!(data(&binary).get("outcome"), Some(&Json::Bool(true)));
    assert_eq!(data(&categorical).get("outcome"), Some(&Json::str("1")));
    let false_outcome = score(&["--rule", "brier", "--probability", "0.8", "--outcome", "0"], 0);
    exact_score(&false_outcome, "16", "25", "ratio");
    let certain_error = score(&["--rule", "brier", "--probability", "0", "--outcome", "1"], 0);
    exact_score(&certain_error, "1", "1", "ratio");
    let certain_correct = score(&["--rule", "categorical", "--probabilities", "0,1,0", "--outcome", "1"], 0);
    exact_score(&certain_correct, "0", "1", "ratio");
}

#[test]
fn probability_tails_are_neither_clipped_nor_rounded_to_binary_floating_point() {
    let response = score(
        &["--rule", "brier", "--probability", "0.9999999999999999999", "--outcome", "1"],
        0,
    );
    exact_score(&response, "1", "100000000000000000000000000000000000000", "ratio");
}

#[test]
fn tiny_alpha_wis_cancels_before_an_unrepresentable_unweighted_interval_score() {
    let tiny = "0.00000000000000000000000000000000000001";
    let interval = format!("{tiny}:0:0");
    let response = score(
        &["--rule", "wis", "--median", "0", "--intervals", &interval, "--outcome", "1", "--unit", "tonne"],
        0,
    );
    exact_score(&response, "1", "1", "tonne");
    refused(
        &[
            "--rule", "winkler", "--alpha", tiny,
            "--lower", "0", "--upper", "0", "--outcome", "1", "--unit", "tonne",
        ],
        172,
    );
}

#[test]
fn invalid_quantile_grids_and_weights_refuse_instead_of_sorting_or_repairing() {
    for points in [
        "0:1:1", "1:1:1", "0.5:1:-1", "0.5:1:0",
        "0.5:1:1;0.5:2:1",
        "0.75:1:1;0.25:2:1",
        "0.25:2:1;0.75:1:1",
    ] {
        refused(&["--rule", "quantile", "--quantiles", points, "--outcome", "1", "--unit", "tonne"], 244);
    }
}

#[test]
fn invalid_intervals_medians_and_probability_vectors_keep_improper_score_refusal() {
    for alpha in ["0", "1", "-0.1", "1.1"] {
        refused(
            &["--rule", "winkler", "--alpha", alpha, "--lower", "0", "--upper", "1", "--outcome", "1", "--unit", "tonne"],
            244,
        );
    }
    refused(
        &["--rule", "winkler", "--alpha", "0.2", "--lower", "2", "--upper", "1", "--outcome", "1", "--unit", "tonne"],
        244,
    );
    for intervals in ["0.5:0:10;0.2:3:7", "0.2:0:10;0.2:3:7", "0.2:0:10;0.5:-1:7", "0.2:6:10"] {
        refused(
            &["--rule", "wis", "--median", "5", "--intervals", intervals, "--outcome", "1", "--unit", "tonne"],
            244,
        );
    }
    for probability in ["-0.1", "1.1"] {
        refused(&["--rule", "brier", "--probability", probability, "--outcome", "1"], 244);
    }
    for probabilities in ["1", "0.1,0.2,0.6", "0.2,0.3,0.6", "-0.1,1.1", "0,0"] {
        refused(&["--rule", "categorical", "--probabilities", probabilities, "--outcome", "0"], 244);
    }
    refused(&["--rule", "categorical", "--probabilities", "0.1,0.6,0.3", "--outcome", "3"], 244);
}

#[test]
fn unsupported_score_families_refuse_without_relabelling_a_finite_grid() {
    for rule in ["crps", "log", "floored-log", "unknown"] {
        refused(&["--rule", rule], 244);
    }
}

#[test]
fn nonfinite_decimal_syntax_and_true_arithmetic_overflow_keep_exact_refusal_codes() {
    for value in ["NaN", "inf", "-inf", "1e-1", "1/2"] {
        refused(&["--rule", "brier", "--probability", value, "--outcome", "1"], 175);
    }
    refused(
        &["--rule", "brier", "--probability", "0.0000000000000000000000000000000000000001", "--outcome", "1"],
        172,
    );
    refused(
        &[
            "--rule", "quantile", "--quantiles", "0.5:0:4",
            "--outcome", "170141183460469231731687303715884105727", "--unit", "tonne",
        ],
        172,
    );
}

#[test]
fn malformed_missing_duplicate_and_inapplicable_options_are_usage_errors() {
    for options in [
        vec![],
        vec!["--rule", "brier", "--probability", "0.5"],
        vec!["--rule", "brier", "--probability", "0.5", "--outcome", "2"],
        vec!["--rule", "brier", "--probability", "0.5", "--outcome", "true"],
        vec!["--rule", "brier", "--probability", "0.5", "--outcome", "1", "--unit", "ratio"],
        vec!["--rule", "brier", "--probability", "0.5", "--outcome", "1", "--alpha", "0.2"],
        vec!["--rule", "brier", "--probability", "0.5", "--outcome", "1", "--rule", "wis"],
        vec!["--rule", "brier", "--probability", "0.5", "--outcome", "1", "--clip", "0.05"],
        vec!["--rule", "categorical", "--probabilities", "0.5,0.5", "--outcome", "01"],
        vec!["--rule", "quantile", "--quantiles", "0.5:1:1", "--outcome", "1"],
    ] {
        score(&options, 2);
    }
    for points in ["", "0.5:1", "0.5:1:1:1", "0.5::1", "0.5:1:1;", ";0.5:1:1"] {
        score(&["--rule", "quantile", "--quantiles", points, "--outcome", "1", "--unit", "tonne"], 2);
    }
    for probabilities in ["", ",0.5,0.5", "0.5,,0.5", "0.5,0.5,"] {
        score(&["--rule", "categorical", "--probabilities", probabilities, "--outcome", "0"], 2);
    }
    for unit in ["", "1", "two words", "kg\nm", "€"] {
        score(&["--rule", "quantile", "--quantiles", "0.5:1:1", "--outcome", "1", "--unit", unit], 2);
    }
    let overlong = "a".repeat(65);
    score(&["--rule", "quantile", "--quantiles", "0.5:1:1", "--outcome", "1", "--unit", &overlong], 2);
    let too_many = ["0"; 1025].join(",");
    score(&["--rule", "categorical", "--probabilities", &too_many, "--outcome", "0"], 2);
}

#[test]
fn robot_docs_discover_the_complete_scoring_surface_and_shape() {
    for id in ["FMT-FORECAST-SCORE-IN-1", "FMT-FORECAST-SCORE-OUT-1"] {
        let response = run(&["robot-docs", "schema", id], 0);
        assert_eq!(data(&response).get("id"), Some(&Json::str(id)));
        assert_eq!(data(&response).get("commands"), Some(&Json::Arr(vec![Json::str("forecast score")])));
        let Json::Arr(fields) = data(&response).get("fields").unwrap() else { panic!("documented fields") };
        assert!(!fields.is_empty());
    }
    let help = run(&["robot-docs", "forecast", "score"], 0);
    assert!(data(&help).get("notes").is_some_and(|notes| notes.get("forecast_inputs").is_some()));
    let capabilities = run(&["capabilities"], 0);
    assert!(capabilities.stdout.contains("forecast score"));
    let refusal = run(&["refusal", "explain", "244"], 0);
    assert_eq!(data(&refusal).get("code"), Some(&Json::str("FCONC-REF-244")));
}

#[test]
fn scoring_is_deterministic_and_other_worlds_stay_refused() {
    let options = ["--rule", "brier", "--probability", "0.8", "--outcome", "1"];
    assert_eq!(score(&options, 0).stdout, score(&options, 0).stdout);
    for world in ["Replay", "Shadow", "Real"] {
        let response = run(
            &["--world", world, "forecast", "score", "--rule", "brier", "--probability", "0.8", "--outcome", "1"],
            2,
        );
        assert_eq!(
            response.value.get("refusal").and_then(|refusal| refusal.get("code")),
            Some(&Json::str("FCONC-REF-320"))
        );
    }
    run(&["--json", "forecast", "--world=Sim", "score", "--rule=brier", "--probability=0.8", "--outcome=1"], 0);
}
