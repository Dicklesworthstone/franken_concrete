//! Black-box boundary, lossless-wire and nondecision tests for the Sim in-place core calculator.

use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use std::process::Command;

struct Response {
    stdout: String,
    value: Json,
}

fn invoke(args: &[&str], expected_exit: i32) -> Response {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().expect("run the core calculator");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 JSON");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(expected_exit), "fconc {args:?}\n{stdout}\n{stderr}");
    let value = Json::parse(stdout.trim()).expect("one JSON response");
    assert_eq!(value.get("v"), Some(&Json::Int(1)));
    assert_eq!(value.get("exit"), Some(&Json::Int(i128::from(expected_exit))));
    assert_eq!(value.get("world").and_then(|world| world.get("effects_real")), Some(&Json::Bool(false)));
    assert_eq!(value.get("epistemic").and_then(|state| state.get("decision_grade")), Some(&Json::Bool(false)));
    // All eight claim limits, through the product verifier; the names stay literals only in noclaim (GATE-FLAGS-01).
    let no_claim = value.get("epistemic").and_then(|state| state.get("no_claim")).expect("epistemic.no_claim");
    assert_eq!(NoClaimFlags::verify(no_claim), Ok(NoClaimFlags), "{stdout}");
    // Each name appears once in the response, so no flag is repeated or moved elsewhere in the envelope.
    for name in NoClaimFlags::NAMES {
        assert_eq!(stdout.matches(name).count(), 1, "{name}: {stdout}");
    }
    Response { stdout, value }
}

fn calculate(fc: &str, strengths: &str, exit: i32) -> Response {
    invoke(&["quality", "cores", "--fc-psi", fc, "--cores", strengths], exit)
}

fn data(response: &Response) -> &Json {
    response.value.get("data").expect("envelope data")
}

fn rational(data: &Json, name: &str, numerator: &str, denominator: &str) {
    let value = data.get(name).unwrap_or_else(|| panic!("missing exact quantity {name}"));
    assert_eq!(value.get("numerator"), Some(&Json::str(numerator)), "{name}");
    assert_eq!(value.get("denominator"), Some(&Json::str(denominator)), "{name}");
    assert_eq!(value.get("unit"), Some(&Json::str("psi")), "{name}");
}

fn refusal(fc: &str, strengths: &str, number: u16) {
    let response = calculate(fc, strengths, 3);
    assert!(
        response.value.encode().contains(&Json::str(&format!("FCONC-REF-{number}")).encode()),
        "{}",
        response.stdout
    );
}

#[test]
fn inclusive_core_boundaries_have_distinct_measurand_and_no_acceptance_verdict() {
    let response = calculate("4000", "3000,3600,3600", 0);
    assert_eq!(response.value.get("verb"), Some(&Json::str("quality cores")));
    assert_eq!(response.value.get("status"), Some(&Json::str("ok")));
    let data = data(&response);
    assert_eq!(data.get("scope"), Some(&Json::str("SimToy")));
    assert_eq!(data.get("maturity"), Some(&Json::str("ToyFixture")));
    assert_eq!(data.get("measurand"), Some(&Json::str("InPlaceCore")));
    assert_eq!(data.get("reference_status"), Some(&Json::str("Unverified")));
    rational(data, "specified_strength", "4000", "1");
    rational(data, "mean", "3400", "1");
    rational(data, "minimum", "3000", "1");
    rational(data, "mean_threshold", "3400", "1");
    rational(data, "minimum_threshold", "3000", "1");
    assert_eq!(data.get("mean_meets_threshold"), Some(&Json::Bool(true)));
    assert_eq!(data.get("minimum_meets_threshold"), Some(&Json::Bool(true)));
    for name in ["accepted", "acceptance", "structural_adequacy", "disposition", "overall_pass"] {
        assert!(data.get(name).is_none(), "a mathematical calculator must not emit {name}");
    }
    let Json::Arr(cores) = data.get("cores").expect("all core observations") else { panic!("cores must be an array") };
    assert_eq!(cores.len(), 3);
    assert_ne!(cores[0].get("specimen"), cores[1].get("specimen"));
    assert_ne!(cores[1].get("specimen"), cores[2].get("specimen"));
    assert_ne!(cores[0].get("specimen"), cores[2].get("specimen"));
    rational(&cores[0], "strength", "3000", "1");
}

#[test]
fn a_fractional_mean_shortfall_is_a_successful_calculation_with_one_false_predicate() {
    let response = calculate("4000", "3000,3599.9999,3600", 0);
    let data = data(&response);
    rational(data, "mean", "101999999", "30000");
    assert_eq!(data.get("mean_meets_threshold"), Some(&Json::Bool(false)));
    assert_eq!(data.get("minimum_meets_threshold"), Some(&Json::Bool(true)));
    assert_eq!(response.value.get("status"), Some(&Json::str("ok")));
}

#[test]
fn a_fractional_minimum_shortfall_does_not_disappear_in_the_passing_mean() {
    let response = calculate("4000", "2999.9999,3600.0001,3600", 0);
    let data = data(&response);
    rational(data, "mean", "3400", "1");
    rational(data, "minimum", "29999999", "10000");
    assert_eq!(data.get("mean_meets_threshold"), Some(&Json::Bool(true)));
    assert_eq!(data.get("minimum_meets_threshold"), Some(&Json::Bool(false)));
}

#[test]
fn fractional_specified_strength_changes_both_exact_thresholds() {
    let response = calculate("4000.01", "3400.0085,3400.0085,3400.0085", 0);
    let data = data(&response);
    rational(data, "specified_strength", "400001", "100");
    rational(data, "mean", "6800017", "2000");
    rational(data, "mean_threshold", "6800017", "2000");
    rational(data, "minimum_threshold", "1200003", "400");
    assert_eq!(data.get("mean_meets_threshold"), Some(&Json::Bool(true)));
    assert_eq!(data.get("minimum_meets_threshold"), Some(&Json::Bool(true)));
}

#[test]
fn exactly_three_nonempty_core_strengths_are_required() {
    for strengths in ["", "3000", "3000,3600", "3000,3600,3600,5000", "3000,,3600", "3000, ,3600"] {
        calculate("4000", strengths, 2);
    }
    invoke(&["quality", "cores", "--fc-psi", "4000"], 2);
    invoke(&["quality", "cores", "--fc-psi", "4000", "--cores", "3000,3600,3600", "--accept"], 2);
    invoke(&["quality", "cores", "--fc-psi", "4000", "--cores", "3000,3600,3600", "--cores", "4000,4000,4000"], 2);
}

#[test]
fn malformed_nonfinite_and_unrepresentable_strengths_are_refused_without_rounding() {
    for invalid in ["NaN", "inf", "Infinity", "-inf", "3e3", "1/3"] {
        refusal("4000", &format!("{invalid},3600,3600"), 175);
        refusal(invalid, "3000,3600,3600", 175);
    }
    refusal("4000", "-0.1,3600,3600", 130);
    refusal("0", "3000,3600,3600", 130);
    // A nonzero decimal with a reduced denominator greater than i128 cannot silently round to zero.
    refusal("4000", "0.0000000000000000000000000000000000000001,3600,3600", 172);
    refusal("4000", "170141183460469231731687303715884105728,3600,3600", 172);
}

#[test]
fn exact_large_integer_inputs_survive_beyond_binary_float_precision() {
    let response = calculate("9007199254740993", "9007199254740993,9007199254740993,9007199254740993", 0);
    let data = data(&response);
    rational(data, "mean", "9007199254740993", "1");
    rational(data, "mean_threshold", "153122387330596881", "20");
    rational(data, "minimum_threshold", "27021597764222979", "4");
}

#[test]
fn representable_means_do_not_refuse_transient_intermediate_overflow() {
    let tiny = "0.00000000000000000000000000000000000001";
    let complement = "0.99999999999999999999999999999999999999";
    for cores in [format!("{tiny},{complement},1"), format!("1,{tiny},{complement}"), format!("{complement},1,{tiny}")]
    {
        let response = calculate("1", &cores, 0);
        rational(data(&response), "mean", "2", "3");
    }
    let maximum = i128::MAX.to_string();
    let response = calculate("1", &format!("{maximum},{maximum},{maximum}"), 0);
    rational(data(&response), "mean", &maximum, "1");
    // This reduced mean's numerator really exceeds i128; a refusal remains required.
    refusal("1", &format!("{maximum},{maximum},0"), 172);
}

#[test]
fn unsupported_worlds_are_refused_and_sim_results_stay_nondecision() {
    for world in ["Replay", "Shadow", "Real"] {
        let response =
            invoke(&["quality", "cores", "--fc-psi", "4000", "--cores", "3000,3600,3600", "--world", world], 2);
        assert!(response.value.encode().contains(&Json::str("FCONC-REF-320").encode()), "{}", response.stdout);
    }
    invoke(&["--json", "quality", "cores", "--fc-psi=4000", "--cores=3000,3600,3600", "--world=Sim"], 0);
}

#[test]
fn repeated_identical_core_calculations_have_identical_envelope_bytes() {
    let args = ["quality", "cores", "--fc-psi", "4000", "--cores", "3000,3600,3600"];
    assert_eq!(invoke(&args, 0).stdout, invoke(&args, 0).stdout);
}
