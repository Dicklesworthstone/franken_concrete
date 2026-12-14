//! End-to-end exact floor comparisons and refusal of incompatible or mean-only inputs.

use fconc_core::gaterec::json::Json;
use fconc_core::units::exact::Rational;
use std::{path::Path, process::Command};

const INPUT: &str = include_str!("../../../fixtures/quality/matched_comparison.json");

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("object expected") };
    &mut fields.iter_mut().find(|(name, _)| name == key).unwrap().1
}

fn set(value: &mut Json, path: &[&str], replacement: Json) {
    let mut target = value;
    for key in path {
        target = field_mut(target, key);
    }
    *target = replacement;
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

fn q(value: &Json) -> Rational {
    Rational::new(text(field(value, "numerator")).parse().unwrap(), text(field(value, "denominator")).parse().unwrap())
        .unwrap()
}

fn r(num: i128, den: i128) -> Rational {
    Rational::new(num, den).unwrap()
}

fn run_raw(name: &str, raw: &str, expected: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mix-compare-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["mix", "compare", "--input"]).arg(path).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{raw}");
    let value = Json::parse(&raw).unwrap();
    assert_eq!(field(&value, "exit"), &Json::Int(i128::from(expected)));
    value
}

fn run(name: &str, input: &Json, expected: i32) -> Json {
    run_raw(name, &input.encode(), expected)
}

fn refusal(envelope: &Json, code: u16) {
    assert!(field(envelope, "refusal").encode().contains(&format!("FCONC-REF-{code}")), "{}", envelope.encode());
}

#[test]
fn known_answer_is_exact_reproducible_and_preserves_the_branch_change() {
    let envelope = run_raw("known-answer", INPUT, 0);
    assert_eq!(envelope, run_raw("known-answer", INPUT, 0));
    let data = field(&envelope, "data");
    assert_eq!(text(field(data, "schema")), "FMT-MIX-COMPARE-OUT-1");
    assert_eq!(text(field(data, "input_digest")), fconc_core::blake3::hash_bytes(INPUT.as_bytes()).to_hex());
    assert_eq!(text(field(data, "comparison_kind")), "MatchedRequiredAverageFloor");
    assert_eq!(text(field(data, "acceptance_probability_status")), "NotEvaluated");
    assert_eq!(text(field(data, "difference_direction")), "ReferenceMinusCandidate");
    let reference = field(data, "reference");
    let candidate = field(data, "candidate");
    assert_eq!(q(field(reference, "required_average_psi")), r(469296, 100));
    assert_eq!(q(field(candidate, "required_average_psi")), r(455208, 100));
    assert_eq!(text(field(reference, "governing_branch")), "IndividualTest");
    assert_eq!(text(field(candidate, "governing_branch")), "ThreeTestAverage");
    assert_eq!(q(field(reference, "three_test_average_psi")), r(468608, 100));
    assert_eq!(q(field(candidate, "individual_test_psi")), r(445996, 100));
    assert_eq!(text(field(reference, "observations")), "30");
    assert_eq!(text(field(reference, "source_status")), "FACT[U]");
    assert_eq!(q(field(data, "required_average_reduction_psi")), r(14088, 100));
    let cement = field(data, "cement_equivalent");
    assert_eq!(q(field(cement, "reduction_lb_per_yd3")), r(1761, 100));
    assert_eq!(q(field(cement, "reduction_usd_per_yd3")), r(135597, 100000));
    assert_eq!(field(cement, "actual_savings_established"), &Json::Bool(false));
    assert_eq!(field(field(&envelope, "epistemic"), "decision_grade"), &Json::Bool(false));
    assert_eq!(text(field(field(&envelope, "epistemic"), "weakest_class")), "Assumed");
}

#[test]
fn twenty_mean_only_requests_and_an_embedded_mean_cannot_be_comparisons() {
    for mean in 4500..4520 {
        let mut input = Json::parse(INPUT).unwrap();
        set(&mut input, &["at"], Json::str("MeanStrength"));
        let Json::Obj(candidate) = field_mut(&mut input, "candidate") else { unreachable!() };
        candidate.push(("mean_strength_psi".into(), Json::Str(mean.to_string())));
        refusal(&run(&format!("mean-only-{mean}"), &input, 3), 111);
    }
    let mut input = Json::parse(INPUT).unwrap();
    let Json::Obj(candidate) = field_mut(&mut input, "candidate") else { unreachable!() };
    candidate.retain(|(key, _)| key != "dispersion");
    candidate.push(("mean_strength_psi".into(), Json::str("4552.08")));
    refusal(&run("embedded-mean", &input, 3), 111);
}

#[test]
fn every_acceptance_scope_dimension_must_match() {
    let changes: &[(&[&str], &str)] = &[
        (&["project"], "other-project"),
        (&["family"], "other-family"),
        (&["protocol"], "other-protocol"),
        (&["protocol_version"], "2"),
        (&["criterion"], "other-criterion"),
        (&["fcr_rule"], "other-rule"),
        (&["specified_psi"], "5000"),
        (&["age_days"], "56"),
        (&["age_tolerance_days"], "1"),
        (&["specimen", "size"], "4x8"),
        (&["specimen", "cure"], "FieldCured"),
        (&["specimen", "lab"], "other-lab"),
        (&["specimen", "method"], "other-method"),
        (&["specimen", "sampling_point"], "plant"),
        (&["support", "population"], "other-population"),
        (&["support", "start_us"], "1"),
        (&["support", "end_us"], "86400000000"),
    ];
    for (index, (path, value)) in changes.iter().enumerate() {
        let mut input = Json::parse(INPUT).unwrap();
        set(field_mut(field_mut(&mut input, "candidate"), "scope"), path, Json::str(value));
        refusal(&run(&format!("scope-{index}"), &input, 3), 111);
    }
}

#[test]
fn documented_records_cannot_be_omitted_contradicted_or_attached_to_another_rule() {
    for (index, (key, value)) in
        [("kind", "NoRecord"), ("record", "synthetic-reference-sd-record"), ("rule", "another-fcr-rule")]
            .into_iter()
            .enumerate()
    {
        let mut input = Json::parse(INPUT).unwrap();
        set(&mut input, &["candidate", "dispersion", key], Json::str(value));
        refusal(&run(&format!("record-{index}"), &input, 3), 111);
    }
    let mut input = Json::parse(INPUT).unwrap();
    let Json::Obj(candidate) = field_mut(&mut input, "candidate") else { unreachable!() };
    candidate.retain(|(key, _)| key != "dispersion");
    refusal(&run("missing-record", &input, 3), 111);
    let mut input = Json::parse(INPUT).unwrap();
    set(&mut input, &["candidate", "dispersion", "observations"], Json::str("16"));
    refusal(&run("unregistered-count", &input, 3), 115);
}

#[test]
fn undocumented_cement_and_price_assumptions_are_never_filled_in() {
    let mut input = Json::parse(INPUT).unwrap();
    set(&mut input, &["cement_response"], Json::Null);
    let envelope = run("no-response", &input, 0);
    assert_eq!(field(field(&envelope, "data"), "cement_equivalent"), &Json::Null);
    let mut input = Json::parse(INPUT).unwrap();
    set(&mut input, &["cement_response", "price"], Json::Null);
    let envelope = run("no-price", &input, 0);
    let equivalent = field(field(&envelope, "data"), "cement_equivalent");
    assert_eq!(q(field(equivalent, "reduction_lb_per_yd3")), r(1761, 100));
    assert_eq!(field(equivalent, "reduction_usd_per_yd3"), &Json::Null);
}

#[test]
fn incompatible_response_and_money_bases_refuse_without_inventing_conversions() {
    let changes: &[(&[&str], &str)] = &[
        (&["material"], "Cementitious"),
        (&["volume_basis"], "CubicMetre"),
        (&["psi_per_lb_per_yd3"], "0"),
        (&["price", "currency"], "EUR"),
        (&["price", "basis"], "Real"),
        (&["price", "year"], "0"),
        (&["price", "usd_per_lb"], "-0.077"),
    ];
    for (index, (path, value)) in changes.iter().enumerate() {
        let mut input = Json::parse(INPUT).unwrap();
        set(field_mut(&mut input, "cement_response"), path, Json::str(value));
        refusal(&run(&format!("response-{index}"), &input, 3), 111);
    }
}

#[test]
fn reversal_and_each_sides_sample_factor_survive_the_wire() {
    let mut input = Json::parse(INPUT).unwrap();
    let reference = field(&input, "reference").clone();
    let candidate = field(&input, "candidate").clone();
    set(&mut input, &["reference"], candidate);
    set(&mut input, &["candidate"], reference);
    let envelope = run("reversed", &input, 0);
    let data = field(&envelope, "data");
    assert_eq!(q(field(data, "required_average_reduction_psi")), r(-14088, 100));
    assert_eq!(q(field(field(data, "cement_equivalent"), "reduction_lb_per_yd3")), r(-1761, 100));
    let mut input = Json::parse(INPUT).unwrap();
    set(&mut input, &["candidate", "dispersion", "observations"], Json::str("15"));
    let envelope = run("small-record", &input, 0);
    let data = field(&envelope, "data");
    assert_eq!(q(field(field(data, "candidate"), "sample_factor")), r(116, 100));
    assert_eq!(q(field(data, "required_average_reduction_psi")), r(525472, 10000));
}

#[test]
fn strict_json_and_large_exact_quantities_never_round_through_floats() {
    let mut input = Json::parse(INPUT).unwrap();
    set(&mut input, &["candidate", "dispersion", "standard_deviation_psi"], Json::Int(412));
    refusal(&run("json-number", &input, 3), 175);
    let duplicate = INPUT.replacen("\"observations\": \"30\"", "\"observations\": \"30\", \"observations\": \"15\"", 1);
    refusal(&run_raw("duplicate-key", &duplicate, 3), 175);
    let mut input = Json::parse(INPUT).unwrap();
    let Json::Obj(fields) = &mut input else { unreachable!() };
    fields.push(("invented".into(), Json::Bool(true)));
    run("unknown-field", &input, 2);
    let mut input = Json::parse(INPUT).unwrap();
    for side in ["reference", "candidate"] {
        set(&mut input, &[side, "scope", "specified_psi"], Json::str("9007199254740993"));
        set(&mut input, &[side, "dispersion", "standard_deviation_psi"], Json::str("0"));
    }
    let envelope = run("large-exact", &input, 0);
    let data = field(&envelope, "data");
    assert_eq!(q(field(field(data, "reference"), "required_average_psi")), r(9007199254740993, 1));
    assert_eq!(q(field(data, "required_average_reduction_psi")), r(0, 1));
}
