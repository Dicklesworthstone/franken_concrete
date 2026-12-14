//! End-to-end supplied finite joint laws, exact risk results and closed scope/numeric refusals.

use fconc_core::gaterec::json::Json;
use fconc_core::units::exact::Rational;
use std::{path::Path, process::Command};

const DEPENDENCE: &str = include_str!("../../../fixtures/quality/matched_risk_dependence.json");
const VARIANCE: &str = include_str!("../../../fixtures/quality/matched_risk_variance.json");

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

fn array(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("array expected") };
    items
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("array expected") };
    items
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

fn paths<'a>(input: &'a mut Json, side: &str) -> &'a mut Vec<Json> {
    array(field_mut(field_mut(input, side), "paths"))
}

fn run_raw(name: &str, raw: &str, expected: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mix-risk-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["mix", "match-risk", "--input"]).arg(path).output().unwrap();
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
fn dependence_changes_exact_risk_while_equal_marginals_and_documented_floors_stay_visible() {
    let envelope = run_raw("dependence", DEPENDENCE, 0);
    assert_eq!(envelope, run_raw("dependence", DEPENDENCE, 0));
    let data = field(&envelope, "data");
    assert_eq!(text(field(data, "schema")), "FMT-MIX-MATCH-RISK-OUT-1");
    assert_eq!(text(field(data, "law_scope")), "SuppliedFiniteJointLaw");
    assert_eq!(text(field(data, "probability_semantics")), "ExactConditionalOnSuppliedLaw");
    assert_eq!(text(field(data, "matching_rule")), "MinimumMeanAtOrAboveCommonProbability");
    assert_eq!(text(field(data, "input_digest")), fconc_core::blake3::hash_bytes(DEPENDENCE.as_bytes()).to_hex());
    assert_eq!(q(field(data, "target_probability")), r(99, 100));
    assert_eq!(text(field(data, "series_test_count")), "3");
    let reference = field(data, "reference");
    let candidate = field(data, "candidate");
    assert_eq!(q(field(reference, "required_mean_psi")), r(469296, 100));
    assert_eq!(q(field(candidate, "required_mean_psi")), r(5024, 1));
    assert_eq!(q(field(reference, "probability_quantile_psi")), r(14048, 3));
    assert_eq!(q(field(reference, "probability_below_quantile")), r(493, 512));
    assert_eq!(q(field(reference, "probability_at_quantile")), r(511, 512));
    assert_eq!(q(field(field(reference, "probabilities"), "all_criteria")), r(511, 512));
    assert_eq!(q(field(field(reference, "probabilities"), "any_individual_deficiency")), r(0, 1));
    assert_eq!(q(field(field(reference, "probabilities"), "any_trend_nonconformance")), r(1, 512));
    assert_eq!(q(field(field(reference, "probabilities"), "both_trigger_types")), r(0, 1));
    assert_eq!(q(field(field(candidate, "probabilities"), "all_criteria")), r(1, 1));
    assert_eq!(field(data, "achieved_probabilities_equal"), &Json::Bool(false));
    assert_eq!(q(field(data, "required_mean_reduction_psi")), r(-33104, 100));
    assert_eq!(q(field(data, "documented_floor_reduction_psi")), r(0, 1));
    for (side, correlation, effective) in [(reference, 0, 3), (candidate, 1, 1)] {
        assert_eq!(q(field(field(side, "documented_floor"), "required_average_psi")), r(469296, 100));
        let dependence = field(side, "dependence");
        assert_eq!(q(field(dependence, "average_pair_correlation")), r(correlation, 1));
        assert_eq!(q(field(dependence, "effective_test_count")), r(effective, 1));
        assert!(items(field(dependence, "offset_variances_psi2")).iter().all(|value| q(value) == r(262144, 1)));
        assert!(items(field(dependence, "offset_means_psi")).iter().all(|value| q(value) == r(0, 1)));
        assert_eq!(field(dependence, "joint_law_replaced_by_correlation"), &Json::Bool(false));
        assert_eq!(
            text(field(dependence, "effective_count_semantics")),
            "ModelVarianceEquivalentNeverIndependentCalibrationUnits"
        );
    }
    let cement = field(data, "cement_equivalent");
    assert_eq!(q(field(cement, "reduction_lb_per_yd3")), r(-4138, 100));
    assert_eq!(q(field(cement, "reduction_usd_per_yd3")), r(-318626, 100000));
    assert_eq!(field(cement, "actual_savings_established"), &Json::Bool(false));
    assert_eq!(text(field(data, "empirical_calibration")), "NotAssessed");
    assert_eq!(field(data, "generalizes_to_unlisted_paths"), &Json::Bool(false));
    assert_eq!(field(field(&envelope, "epistemic"), "decision_grade"), &Json::Bool(false));
    assert_eq!(text(field(field(&envelope, "epistemic"), "weakest_class")), "Assumed");
}

#[test]
fn variance_reduction_preserves_the_difference_between_documented_floor_and_matched_risk() {
    let envelope = run_raw("variance", VARIANCE, 0);
    let data = field(&envelope, "data");
    assert_eq!(q(field(field(data, "reference"), "required_mean_psi")), r(5024, 1));
    assert_eq!(q(field(field(data, "candidate"), "required_mean_psi")), r(4824, 1));
    assert_eq!(q(field(data, "required_mean_reduction_psi")), r(200, 1));
    assert_eq!(q(field(data, "documented_floor_reduction_psi")), r(14088, 100));
    assert_eq!(text(field(field(field(data, "reference"), "documented_floor"), "governing_branch")), "IndividualTest");
    assert_eq!(
        text(field(field(field(data, "candidate"), "documented_floor"), "governing_branch")),
        "ThreeTestAverage"
    );
    assert_eq!(q(field(field(data, "cement_equivalent"), "reduction_lb_per_yd3")), r(25, 1));
    assert_eq!(q(field(field(data, "cement_equivalent"), "reduction_usd_per_yd3")), r(1925, 1000));
    assert_eq!(field(data, "achieved_probabilities_equal"), &Json::Bool(true));
    for side in ["reference", "candidate"] {
        assert_eq!(q(field(field(data, side), "target_overshoot")), r(1, 100));
    }
}

#[test]
fn source_path_reordering_preserves_computed_risk_and_reordered_self_comparison_is_zero() {
    let mut input = Json::parse(DEPENDENCE).unwrap();
    let original = run("path-order-original", &input, 0);
    paths(&mut input, "reference_law").reverse();
    paths(&mut input, "candidate_law").reverse();
    let reordered = run("path-order-reversed", &input, 0);
    let original = field(&original, "data");
    let reordered = field(&reordered, "data");
    assert_ne!(field(original, "input_digest"), field(reordered, "input_digest"));
    for side in ["reference", "candidate"] {
        for name in ["required_mean_psi", "probabilities", "dependence", "path_thresholds", "binding"] {
            assert_eq!(field(field(original, side), name), field(field(reordered, side), name));
        }
    }
    let reference = field(&input, "reference").clone();
    let reference_law = field(&input, "reference_law").clone();
    set(&mut input, &["candidate"], reference);
    set(&mut input, &["candidate_law"], reference_law);
    paths(&mut input, "candidate_law").reverse();
    let result = run("same-law-different-path-order", &input, 0);
    assert_eq!(q(field(field(&result, "data"), "required_mean_reduction_psi")), r(0, 1));
}

#[test]
fn missing_joint_laws_and_twenty_mean_only_requests_cannot_be_risk_comparisons() {
    for key in ["at", "target_probability", "reference_law", "candidate_law"] {
        let mut input = Json::parse(VARIANCE).unwrap();
        let Json::Obj(fields) = &mut input else { unreachable!() };
        fields.retain(|(name, _)| name != key);
        refusal(&run(&format!("missing-{key}"), &input, 3), 111);
    }
    for mean in 4500..4520 {
        let mut input = Json::parse(VARIANCE).unwrap();
        set(&mut input, &["at"], Json::str("MeanStrength"));
        let Json::Obj(candidate) = field_mut(&mut input, "candidate") else { unreachable!() };
        candidate.push(("mean_strength_psi".into(), Json::Str(mean.to_string())));
        refusal(&run(&format!("mean-only-{mean}"), &input, 3), 111);
    }
}

#[test]
fn law_identity_cadence_support_weights_and_position_means_are_checked() {
    for attack in 0..15 {
        let mut input = Json::parse(VARIANCE).unwrap();
        match attack {
            0 => set(&mut input, &["target_probability"], Json::str("0")),
            1 => set(&mut input, &["target_probability"], Json::str("1.01")),
            2 => set(&mut paths(&mut input, "reference_law")[0], &["probability"], Json::str("0")),
            3 => set(&mut paths(&mut input, "reference_law")[0], &["probability"], Json::str("-0.125")),
            4 => set(&mut paths(&mut input, "reference_law")[0], &["probability"], Json::str("0.25")),
            5 => array(field_mut(&mut paths(&mut input, "reference_law")[0], "offsets_psi"))[0] = Json::str("-1023"),
            6 => {
                array(field_mut(&mut paths(&mut input, "reference_law")[0], "offsets_psi")).pop();
            }
            7 => {
                let id = field(&paths(&mut input, "reference_law")[1], "id").clone();
                set(&mut paths(&mut input, "reference_law")[0], &["id"], id);
            }
            8 => set(&mut input, &["reference_law", "id"], Json::str(" ")),
            9 => {
                let version = field(field(&input, "candidate"), "mix_version").clone();
                set(&mut input, &["reference_law", "mix_version"], version);
            }
            10 => array(field_mut(field_mut(&mut input, "candidate_law"), "sampled_at_us"))[0] = Json::str("2"),
            11 => array(field_mut(field_mut(&mut input, "reference_law"), "sampled_at_us")).swap(0, 1),
            12 => {
                let end = field(field(field(field(&input, "reference"), "scope"), "support"), "end_us").clone();
                array(field_mut(field_mut(&mut input, "reference_law"), "sampled_at_us"))[2] = end;
            }
            13 => {
                let id = field(field(&input, "reference_law"), "id").clone();
                set(&mut input, &["candidate_law", "id"], id);
            }
            14 => {
                set(
                    &mut input,
                    &["reference_law", "paths"],
                    Json::Arr(vec![Json::obj(vec![
                        ("id", Json::str("series-average-is-not-position-mean")),
                        ("probability", Json::str("1")),
                        ("offsets_psi", Json::Arr(vec![Json::str("1"), Json::str("-1"), Json::str("0")])),
                    ])]),
                );
            }
            _ => unreachable!(),
        }
        refusal(&run(&format!("law-attack-{attack}"), &input, 3), 111);
    }
}

#[test]
fn canonical_exact_inputs_duplicate_keys_and_unknown_fields_are_enforced() {
    for attack in 0..4 {
        let mut input = Json::parse(VARIANCE).unwrap();
        match attack {
            0 => set(&mut paths(&mut input, "reference_law")[0], &["probability"], Json::Int(1)),
            1 => array(field_mut(&mut paths(&mut input, "reference_law")[0], "offsets_psi"))[0] = Json::Int(-1024),
            2 => array(field_mut(field_mut(&mut input, "reference_law"), "sampled_at_us"))[0] = Json::Int(1),
            3 => set(
                &mut paths(&mut input, "reference_law")[0],
                &["probability"],
                Json::obj(vec![("numerator", Json::str("2")), ("denominator", Json::str("16"))]),
            ),
            _ => unreachable!(),
        }
        refusal(&run(&format!("noncanonical-{attack}"), &input, 3), 175);
    }
    let duplicate = VARIANCE.replacen(
        "\"target_probability\": \"0.99\"",
        "\"target_probability\": \"0.99\", \"target_probability\": \"0.90\"",
        1,
    );
    assert_ne!(duplicate, VARIANCE);
    refusal(&run_raw("duplicate-target", &duplicate, 3), 175);
    for object in ["root", "law", "path"] {
        let mut input = Json::parse(VARIANCE).unwrap();
        let value = match object {
            "root" => &mut input,
            "law" => field_mut(&mut input, "reference_law"),
            "path" => &mut paths(&mut input, "reference_law")[0],
            _ => unreachable!(),
        };
        let Json::Obj(fields) = value else { unreachable!() };
        fields.push(("invented".into(), Json::Bool(true)));
        run(&format!("unknown-{object}-field"), &input, 2);
    }
}

#[test]
fn work_dimensions_refuse_before_attempting_partial_probability_estimates() {
    for (path_count, test_count) in [(1025, 3), (1, 129), (257, 128)] {
        let mut input = Json::parse(VARIANCE).unwrap();
        let times = (0..test_count).map(|index| Json::Str((index + 1).to_string())).collect();
        let paths = (0..path_count)
            .map(|index| {
                Json::obj(vec![
                    ("id", Json::Str(format!("path-{index}"))),
                    (
                        "probability",
                        Json::obj(vec![
                            ("numerator", Json::str("1")),
                            ("denominator", Json::Str(path_count.to_string())),
                        ]),
                    ),
                    ("offsets_psi", Json::Arr(vec![Json::str("0"); test_count])),
                ])
            })
            .collect();
        set(&mut input, &["reference_law", "sampled_at_us"], Json::Arr(times));
        set(&mut input, &["reference_law", "paths"], Json::Arr(paths));
        refusal(&run(&format!("bound-{path_count}-{test_count}"), &input, 3), 111);
    }
}

#[test]
fn existing_scope_and_documented_record_requirements_still_govern_risk_matching() {
    for attack in 0..5 {
        let mut input = Json::parse(VARIANCE).unwrap();
        let code = match attack {
            0 => {
                set(&mut input, &["candidate", "scope", "age_days"], Json::str("56"));
                111
            }
            1 => {
                set(&mut input, &["candidate", "dispersion", "kind"], Json::str("NoRecord"));
                111
            }
            2 => {
                let record = field(field(field(&input, "reference"), "dispersion"), "record").clone();
                set(&mut input, &["candidate", "dispersion", "record"], record);
                111
            }
            3 => {
                set(&mut input, &["candidate", "dispersion", "observations"], Json::str("16"));
                115
            }
            4 => {
                set(&mut input, &["cement_response", "psi_per_lb_per_yd3"], Json::str("0"));
                111
            }
            _ => unreachable!(),
        };
        refusal(&run(&format!("conduct-scope-{attack}"), &input, 3), code);
    }
}

#[test]
fn optional_response_is_never_filled_in_and_reversal_retains_adverse_changes() {
    let mut input = Json::parse(VARIANCE).unwrap();
    set(&mut input, &["cement_response"], Json::Null);
    let no_response = run("no-response", &input, 0);
    assert_eq!(field(field(&no_response, "data"), "cement_equivalent"), &Json::Null);
    for (a, b) in [("reference", "candidate"), ("reference_law", "candidate_law")] {
        let left = field(&input, a).clone();
        let right = field(&input, b).clone();
        set(&mut input, &[a], right);
        set(&mut input, &[b], left);
    }
    let reverse = run("reverse-no-response", &input, 0);
    assert_eq!(q(field(field(&reverse, "data"), "required_mean_reduction_psi")), r(-200, 1));
    let mut input = Json::parse(VARIANCE).unwrap();
    set(&mut input, &["cement_response", "price"], Json::Null);
    let no_price = run("no-price", &input, 0);
    assert_eq!(field(field(field(&no_price, "data"), "cement_equivalent"), "reduction_usd_per_yd3"), &Json::Null);
}

#[test]
fn large_exact_strengths_and_degenerate_laws_do_not_round_through_floating_point() {
    let mut input = Json::parse(VARIANCE).unwrap();
    for (side, law) in [("reference", "reference_law"), ("candidate", "candidate_law")] {
        set(&mut input, &[side, "scope", "specified_psi"], Json::str("9007199254740993"));
        set(&mut input, &[side, "dispersion", "standard_deviation_psi"], Json::str("0"));
        for path in paths(&mut input, law) {
            set(path, &["offsets_psi"], Json::Arr(vec![Json::str("0"); 3]));
        }
    }
    let envelope = run("large-exact-degenerate", &input, 0);
    let data = field(&envelope, "data");
    for side in ["reference", "candidate"] {
        assert_eq!(q(field(field(data, side), "required_mean_psi")), r(9007199254740993, 1));
        assert_eq!(q(field(field(field(data, side), "probabilities"), "all_criteria")), r(1, 1));
        assert_eq!(field(field(field(data, side), "dependence"), "effective_test_count"), &Json::Null);
        assert_eq!(field(field(field(data, side), "dependence"), "average_pair_correlation"), &Json::Null);
    }
    assert_eq!(q(field(data, "required_mean_reduction_psi")), r(0, 1));
}
