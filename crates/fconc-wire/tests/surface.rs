//! Lossless quantities, typed output and envelope safety invariants for the executable M0 surface.

use fconc_core::acceptance::{CalculationMode, FcrBasis, Psi, required_average_strength};
use fconc_core::ids::{Claim, IdMint, RuleEdition};
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::exact::Rational;
use fconc_wire::Json;
use fconc_wire::envelope::Envelope;
use fconc_wire::output::{JsonDocument, RefusalOutput};
use fconc_wire::quality::{FcrOutput, decode_rational, exact_integer, rational};
use fconc_wire::verbs::{ALL, VerbOutput};

const BUILD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[test]
fn exact_quantities_survive_javascript_sized_and_i128_boundaries() {
    for number in [i128::MIN, -9_007_199_254_740_993, -1, 0, 9_007_199_254_740_993, i128::MAX] {
        let encoded = rational(Rational::from_integer(number), "psi").encode();
        let decoded = Json::parse(&encoded).unwrap();
        assert_eq!(decode_rational(&decoded, "psi").unwrap(), Rational::from_integer(number));
        assert!(matches!(decoded.get("numerator"), Some(Json::Str(_))));
    }
    for bad in [Json::Int(12), Json::str("-0"), Json::str("+1"), Json::str("01"), Json::str("1e3"), Json::str("1.0")] {
        assert_eq!(exact_integer(&bad), Err(RefusalCode::NonCanonicalExactInteger));
    }
    assert_eq!(
        exact_integer(&Json::str("170141183460469231731687303715884105728")),
        Err(RefusalCode::QuantityOverflow)
    );
    assert!(Json::parse(r#"{"numerator":"1","numerator":"2","denominator":"1","unit":"psi"}"#).is_err());
    for text in [
        r#"{"numerator":"2","denominator":"2","unit":"psi"}"#,
        r#"{"numerator":"0","denominator":"2","unit":"psi"}"#,
        r#"{"numerator":"1","denominator":"-1","unit":"psi"}"#,
        r#"{"numerator":1,"denominator":"1","unit":"psi"}"#,
    ] {
        assert!(decode_rational(&Json::parse(text).unwrap(), "psi").is_err(), "{text}");
    }
    assert_eq!(decode_rational(&rational(Rational::from_integer(1), "ratio"), "psi"), Err(RefusalCode::BasisMismatch));
}

#[test]
fn quality_envelope_is_exact_scoped_and_has_only_the_normative_locations() {
    let mut ids = IdMint::new(1).unwrap();
    let basis = FcrBasis::documented(
        ids.mint::<RuleEdition>().unwrap(),
        Psi::from_integer(600).unwrap(),
        30,
        ids.mint::<Claim>().unwrap(),
    )
    .unwrap();
    let result = required_average_strength(Psi::from_integer(4000).unwrap(), basis, CalculationMode::Sim).unwrap();
    let envelope = Envelope::success(VerbOutput::QualityFcr(FcrOutput { result, target: None }), BUILD, b"example");
    let wire = Json::parse(&envelope.encode()).unwrap();
    assert_eq!(
        wire.keys(),
        [
            "v",
            "contract_version",
            "verb",
            "status",
            "exit",
            "world",
            "anchor",
            "data",
            "epistemic",
            "effect_state",
            "refusal",
            "next_actions",
            "receipts",
            "x-fconc-untrusted"
        ]
    );
    assert_eq!(envelope.exit(), 0);
    assert_eq!(wire.get("status"), Some(&Json::str("ok")));
    let epistemic = wire.get("epistemic").unwrap();
    assert_eq!(epistemic.get("decision_grade"), Some(&Json::Bool(false)));
    assert_eq!(epistemic.get("weakest_class"), Some(&Json::str("Assumed")));
    assert_eq!(NoClaimFlags::verify(epistemic.get("no_claim").unwrap()), Ok(NoClaimFlags));
    let data = wire.get("data").unwrap();
    assert_eq!(decode_rational(data.get("required_strength").unwrap(), "psi").unwrap(), Rational::from_integer(4898));
    assert_eq!(data.get("scope"), Some(&Json::str("SimToy")));
    assert_eq!(wire.get("effect_state").unwrap().get("state"), Some(&Json::str("none")));
    assert_eq!(wire.get("receipts"), Some(&Json::Arr(Vec::new())));
    assert_eq!(wire.get("world").unwrap().get("effects_real"), Some(&Json::Bool(false)));
}

#[test]
fn every_refusal_explanation_is_a_successful_read_not_an_effect_occurrence() {
    for code in RefusalCode::ALL {
        let envelope = Envelope::success(VerbOutput::RefusalExplain(RefusalOutput(code)), BUILD, b"explain");
        let wire = envelope.to_json();
        assert_eq!(envelope.exit(), 0, "{code}");
        assert_eq!(wire.get("refusal"), Some(&Json::Null), "{code}");
        assert_eq!(wire.get("data").unwrap().get("exit"), Some(&Json::Int(i128::from(code.exit()))));
        assert_eq!(wire.get("effect_state").unwrap().get("state"), Some(&Json::str("none")));
    }
}

#[test]
fn status_and_exit_are_computed_and_refusals_have_one_location() {
    let envelope =
        Envelope::failure("quality fcr", 0, Some(RefusalCode::FcrBelowFloor), "target below floor", BUILD, b"refusal");
    assert_eq!(envelope.exit(), 3);
    let wire = envelope.to_json();
    assert_eq!(wire.get("status"), Some(&Json::str("refused")));
    let refusal = wire.get("refusal").unwrap();
    assert!(refusal.get("exit").is_none());
    assert!(refusal.get("effect_state").is_none());
    assert_eq!(refusal.get("code"), Some(&Json::str("FCONC-REF-131")));
    let degraded = Envelope::degraded(VerbOutput::Doctor(JsonDocument(Json::Null)), BUILD, b"doctor", "pending");
    assert_eq!(degraded.exit(), 4);
    assert_eq!(degraded.to_json().get("status"), Some(&Json::str("degraded")));
    assert_eq!(degraded.to_json().get("effect_state").unwrap().get("state"), Some(&Json::str("none")));
    assert_eq!(Envelope::failure("unknown", 1, None, "usage", BUILD, b"").exit(), 8);
    for code in [315, 508] {
        let result = Envelope::failure("read", 9, RefusalCode::from_number(code), "invalid effect", BUILD, b"");
        assert_eq!(result.exit(), 8);
    }
}

#[test]
fn every_compiled_verb_has_documented_schemas_examples_and_no_exit_one() {
    assert!(ALL.iter().any(|verb| verb.spec().name == "load check"));
    assert!(ALL.iter().any(|verb| verb.spec().name == "evidence derive"));
    for verb in ALL {
        let spec = verb.spec();
        assert!(!spec.examples.is_empty());
        assert!(spec.input_schema.starts_with("FMT-"));
        assert!(spec.output_schema.starts_with("FMT-"));
        assert!(!spec.exits.contains(&1));
        for number in spec.refusals {
            assert!(RefusalCode::from_number(*number).is_some());
        }
    }
}
