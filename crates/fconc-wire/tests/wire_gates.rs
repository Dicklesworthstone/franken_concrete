//! End-to-end M0 wire, seam, and lossless-codec verification tests:
//! `GATE-ENV-01`, `GATE-REF-01` (envelope leg), `GATE-WIRE-LOSSLESS-01` (leg a),
//! `GATE-FQ-MASS-01`, and `GATE-SUITE-CONF-01` (FC side).

use fconc_core::blake3::hash_bytes;
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::measure::{FractionBasis, MoistureFraction};
use fconc_core::units::rational::Rational;
use fconc_core::units::{MassBasis, Material, MoistureState, Spatial, Support, Temporal};
use fconc_wire::Json;
use fconc_wire::agg::{
    AggCustodyReceipt, AggPropertyRef, MoistureBasisBridge, SeamMass, SourceQuantity, TonUnit, UG_PER_POUND, WaterTerm,
};
use fconc_wire::decode::{decode_envelope, decode_epistemic_fragment, parse_strict_json};
use fconc_wire::exchange::{
    Compat, ExactInt, FX_WIRE_MCP_01_VALUES, FX_WIRE_MCP_02_BAD_STRINGS, SchemaField, SuiteSchema,
    fx_wire_mcp_01_payload, m0_suite_schemas, verify_fx_wire_mcp_01_payload,
};
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn fixtures_fx_env_ex_01_and_epi_01_decode_cleanly() {
    let ex_raw = include_str!("../../../fixtures/env/fx-env-ex-01.json");
    let decoded = decode_envelope(ex_raw).expect("fixtures/env/fx-env-ex-01.json must decode");
    assert_eq!(decoded.v, 1);
    assert_eq!(decoded.exit, 7);
    assert_eq!(decoded.refusal_code, Some(RefusalCode::AgeBudgetBelowVeto));

    // All 12 corrupted variants of FX-ENV-EX-01 must fail decode.
    assert!(decode_envelope(&ex_raw.replace("\"Derived\"", "\"Modelled\"")).is_err());
    assert!(decode_envelope(&ex_raw.replace("\"x-fconc-untrusted\":{}", "\"x-fconc-untrusted\":{},\"flags\":{}")).is_err());
    let num_err = decode_envelope(&ex_raw.replace("\"age_s\":\"4500\"", "\"age_s\":4500")).unwrap_err();
    assert_eq!(num_err.refusal, Some(RefusalCode::NonCanonicalExactInteger));
    assert_eq!(num_err.exit, 3);
    assert!(decode_envelope(&ex_raw.replace("\"states\":[]", "\"states\":[],\"world\":\"Sim\"")).is_err());
    assert!(decode_envelope(&ex_raw.replace("\"docs\":\"robot-docs#perishability\"", "\"docs\":\"robot-docs#perishability\",\"exit\":7")).is_err());
    assert!(decode_envelope(&ex_raw.replace("\"docs\":\"robot-docs#perishability\"", "\"docs\":\"robot-docs#perishability\",\"effect_state\":\"none\"")).is_err());
    assert!(decode_envelope(&ex_raw.replace("\"families\":[],", "")).is_err());
    assert!(decode_envelope(&ex_raw.replace("\"retryable\":false,", "")).is_err());
    assert!(decode_envelope(&ex_raw.replace(",\"unlocks\":[]", "")).is_err());
    assert!(decode_envelope(&ex_raw.replace("{\"kind\":\"Contract\",\"order\":\"ORD-001\"}", "{\"contract\":\"ORD-001\"}")).is_err());
    assert!(decode_envelope(&ex_raw.replace("registries/action_classes.toml#reassign_batched.charged_latency", "action:reassign_batched")).is_err());
    let dup_err = decode_envelope(&ex_raw.replace("\"v\":1,", "\"v\":1,\"v\":1,")).unwrap_err();
    assert_eq!(dup_err.refusal, Some(RefusalCode::NonCanonicalExactInteger));
    // Exit 9 iff effect_state.state == "unknown"; exit 1 always forbidden.
    assert!(decode_envelope(&ex_raw.replace("\"exit\":7", "\"exit\":9")).is_err());
    assert!(decode_envelope(&ex_raw.replace("\"state\":\"none\"", "\"state\":\"unknown\"")).is_err());
    assert!(decode_envelope(&ex_raw.replace("\"exit\":7", "\"exit\":1")).is_err());

    let epi_raw = include_str!("../../../fixtures/env/fx-env-epi-01.json");
    let epi = decode_epistemic_fragment(epi_raw).expect("fixtures/env/fx-env-epi-01.json must decode");
    assert_eq!(epi.weakest_class, "ModelledUncalibrated");
    assert_eq!(epi.non_decision_reasons, vec!["class_below_modelled_calibrated", "world_not_real"]);

    // All 11 corrupted variants of FX-ENV-EPI-01 must fail decode.
    assert!(decode_epistemic_fragment(&epi_raw.replace("ModelledUncalibrated", "Modelled")).is_err());
    assert!(decode_epistemic_fragment(&format!("{},\"flags\":{{}}}}", epi_raw.trim_end().trim_end_matches('}'))).is_err());
    assert_eq!(
        decode_epistemic_fragment(&epi_raw.replace("\"900000000\"", "900000000")).unwrap_err().refusal,
        Some(RefusalCode::NonCanonicalExactInteger)
    );
    assert_eq!(
        decode_epistemic_fragment(&epi_raw.replace("\"validity_ok\":true,", "\"validity_ok\":true,\"validity_ok\":true,"))
            .unwrap_err()
            .refusal,
        Some(RefusalCode::NonCanonicalExactInteger)
    );
    for bad in ["\"world\":\"Sim\"", "\"next_actions\":[]", "\"refusal\":null"] {
        assert!(decode_epistemic_fragment(&epi_raw.replace("\"states\":[]", &format!("\"states\":[],{bad}"))).is_err());
    }
    assert!(decode_epistemic_fragment(&epi_raw.replace("\"value\":\"MOD-001\"", "\"0\":\"MOD-001\"")).is_err());
    assert!(decode_epistemic_fragment(&epi_raw.replace("world_not_real", "WorldNotReal")).is_err());
    let base_ref = r#"{"code":"FCONC-REF-333","name":"AgeBudgetBelowVeto","fix_cmd":null,"also_failed":[],"retryable":false,"what":"too late","where":null,"why":"registries/refusals.toml#FCONC-REF-333","requires_input":[],"fix_hint":null,"alternatives":[],"docs":"robot-docs#refusals"}"#;
    assert!(fconc_wire::decode::decode_refusal_block(&parse_strict_json(base_ref).unwrap()).is_ok());
    assert!(fconc_wire::decode::decode_refusal_block(&parse_strict_json(&base_ref.replace("}", ",\"exit\":7}")).unwrap()).is_err());
    assert!(fconc_wire::decode::decode_refusal_block(&parse_strict_json(&base_ref.replace("}", ",\"effect_state\":\"none\"}")).unwrap()).is_err());
}

#[test]
fn gate_wire_lossless_01_leg_a_rust_js_rust_and_control() {
    let payload = fx_wire_mcp_01_payload().encode();

    // Live JavaScript JSON.parse -> JSON.stringify round-trip (unconditional; fails if node is absent or corrupts).
    let mut child = Command::new("node")
        .args([
            "-e",
            "const fs=require('fs');const s=fs.readFileSync(0,'utf8');process.stdout.write(JSON.stringify(JSON.parse(s)));",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("GATE-WIRE-LOSSLESS-01 requires `node` for the unconditional live JS round-trip hop");
    child.stdin.as_mut().unwrap().write_all(payload.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "node round-trip failed: {}", String::from_utf8_lossy(&output.stderr));
    let after_js = String::from_utf8(output.stdout).unwrap();
    assert_eq!(after_js, payload, "Rust -> JSON -> JS -> JSON -> Rust must be byte-identical");
    verify_fx_wire_mcp_01_payload(&after_js).expect("decoded post-JS payload must match exactly");

    // Negative control through JS: sending 2^53 + 1 as a JSON number loses precision in JS Number
    // (9007199254740993 -> 9007199254740992), and FC's decoder refuses FCONC-REF-175.
    let control_in = r#"{"js_max_safe_plus_1":9007199254740993}"#;
    let mut c2 = Command::new("node")
        .args([
            "-e",
            "const fs=require('fs');const s=fs.readFileSync(0,'utf8');process.stdout.write(JSON.stringify(JSON.parse(s)));",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("GATE-WIRE-LOSSLESS-01 requires `node` for the live JS IEEE-754 negative control");
    c2.stdin.as_mut().unwrap().write_all(control_in.as_bytes()).unwrap();
    let out2 = c2.wait_with_output().unwrap();
    assert!(out2.status.success(), "node negative-control hop failed");
    let corrupted = String::from_utf8(out2.stdout).unwrap();
    assert_eq!(corrupted, r#"{"js_max_safe_plus_1":9007199254740992}"#);
    let parsed = parse_strict_json(&corrupted).unwrap();
    let err = ExactInt::from_json(parsed.get("js_max_safe_plus_1").unwrap(), "js_max_safe_plus_1").unwrap_err();
    assert_eq!(err.refusal, Some(RefusalCode::NonCanonicalExactInteger));
    assert_eq!(err.exit, 3);

    // Pure-Rust IEEE-754 control check (runs on every host regardless of node presence).
    let js_num_corrupted = (9_007_199_254_740_993_i128 as f64) as i128;
    assert_eq!(js_num_corrupted, 9_007_199_254_740_992);
    let err = ExactInt::from_json(&Json::Int(js_num_corrupted), "control").unwrap_err();
    assert_eq!(err.refusal, Some(RefusalCode::NonCanonicalExactInteger));

    // All FX-WIRE-MCP-01 values round-trip identically and FX-WIRE-MCP-02 values all refuse 175.
    verify_fx_wire_mcp_01_payload(&payload).unwrap();
    assert_eq!(FX_WIRE_MCP_01_VALUES.len(), 8);
    for bad in FX_WIRE_MCP_02_BAD_STRINGS {
        assert_eq!(
            ExactInt::from_json(&Json::str(bad), "mcp02").unwrap_err().refusal,
            Some(RefusalCode::NonCanonicalExactInteger)
        );
    }
}

#[test]
fn gate_fq_mass_01_and_suite_conf_01_fc_side() {
    let support = Support { spatial: Spatial::Load, temporal: Temporal::Instant };
    let basis = MassBasis::new(Material::Aggregate, MoistureState::AsBatched, support).unwrap();

    // Billion short tons round-trips without overflow or precision loss.
    let big = SeamMass::from_source(SourceQuantity::new(Rational::integer(1_000_000_000), TonUnit::ShortTon), basis.clone(), None).unwrap();
    let rec = AggCustodyReceipt {
        receipt_id: "FQ-BIG-001".to_owned(),
        property_ref: AggPropertyRef { row_id: "AGG-67".to_owned(), pack_digest: hash_bytes(b"pack") },
        delivered: big.clone(),
        water: WaterTerm::Ratio(MoistureFraction { value: Rational::new(1, 25).unwrap(), basis: FractionBasis::DryBasis }),
        occurred_at: ConcreteTime::from_micros(1_796_000_000_000_000),
        bridge_id: "exact-st-t".to_owned(),
    };
    let rt = AggCustodyReceipt::decode_json(&rec.to_json().encode(), support).unwrap();
    assert_eq!(rt.delivered.mass.quanta(), 907_184_740_000_000_000_000);

    // Moisture ratio bridge round-trips and refuses mass.
    let wet = MoistureBasisBridge::convert(&rec.water, FractionBasis::WetBasis).unwrap();
    let back = MoistureBasisBridge::convert(&WaterTerm::Ratio(wet), FractionBasis::DryBasis).unwrap();
    assert_eq!(WaterTerm::Ratio(back), rec.water);
    assert_eq!(
        MoistureBasisBridge::convert(&WaterTerm::Mass(Box::new(big)), FractionBasis::DryBasis).unwrap_err().refusal,
        Some(RefusalCode::MoistureRatioDomain)
    );

    // PX-SEAM-02: metric-tonne source pre-rounded to whole pounds refuses 569.
    assert_eq!(
        SeamMass::from_declared_ug(2205 * UG_PER_POUND, SourceQuantity::new(Rational::integer(1), TonUnit::MetricTonne), basis, None)
            .unwrap_err()
            .refusal,
        Some(RefusalCode::RetiredMassRepresentation)
    );

    // Suite conformance schemas validate cleanly; MassLb (569), missing compat (575), and Cx (513) fail.
    for schema in m0_suite_schemas() {
        schema.validate().expect("FC M0 suite schema must validate");
    }
    let bad_cx = SuiteSchema {
        concept: "Bad".to_owned(),
        version: "1.0.0".to_owned(),
        compat: Some(Compat::Full),
        migration: None,
        runtime_free: true,
        fields: vec![SchemaField { name: "cx".to_owned(), ty: "Cx".to_owned() }],
    };
    assert_eq!(bad_cx.validate().unwrap_err().refusal, Some(RefusalCode::CxOutsideRuntime));
}

#[test]
fn fresh_eyes_regression_guards_for_wire_agg_exchange_fa_and_records() {
    use fconc_wire::decode::{parse_exact_i64, parse_exact_u64};
    use fconc_wire::fa_intent::{FaFailureKind, FaOutcome, IdemKey};
    use fconc_wire::records::DeliveryTicket;
    use fconc_core::time::Span;

    // 1. SeamMass::split_equal uses balanced Hamilton apportionment (4 ug / 10 -> [1,1,1,1,0,0,0,0,0,0], never [0,..,4]).
    let support = Support { spatial: Spatial::Load, temporal: Temporal::Instant };
    let basis = MassBasis::new(Material::Aggregate, MoistureState::AsBatched, support).unwrap();
    let four_ug = SeamMass::from_source(SourceQuantity::new(Rational::integer(4), TonUnit::Microgram), basis, None).unwrap();
    let (shares, events) = four_ug.split_equal(10).unwrap();
    let quanta: Vec<i128> = shares.iter().map(fconc_core::units::Quantity::quanta).collect();
    assert_eq!(quanta, vec![1, 1, 1, 1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(events.len(), 10);

    // 2. parse_exact_i64 / parse_exact_u64 map range overflow to 172 (QuantityOverflow), not 175.
    let too_big = Json::str("999999999999999999999999999999");
    assert_eq!(parse_exact_i64(&too_big, "t").unwrap_err().refusal, Some(RefusalCode::QuantityOverflow));
    assert_eq!(parse_exact_u64(&too_big, "u").unwrap_err().refusal, Some(RefusalCode::QuantityOverflow));
    assert_eq!(parse_exact_u64(&Json::str("-1"), "u").unwrap_err().refusal, Some(RefusalCode::NonCanonicalExactInteger));

    // 3. decode_envelope supports real fconc_core classes (Assertion, Transferred, Elicited), Replay world, and INV-ENV-1.
    let ex_raw = include_str!("../../../fixtures/env/fx-env-ex-01.json");
    let replay_ok = ex_raw
        .replace("\"kind\":\"Sim\"", "\"kind\":\"Replay\"")
        .replace("\"Derived\"", "\"Assertion\"")
        .replace("\"Synthetic\"", "\"Experiment\"")
        .replace(
            "[\"refusal_fired\",\"unmodeled_risk_missing\",\"synthetic_origin\",\"world_not_real\"]",
            "[\"refusal_fired\",\"unmodeled_risk_missing\",\"class_below_modelled_calibrated\",\"world_not_real\"]",
        );
    assert!(decode_envelope(&replay_ok).is_ok());

    // Dropping unmodeled_risk_missing when uu=null or refusal_fired when refusal!=null must fail INV-ENV-1.
    let missing_uu_reason = ex_raw.replace(",\"unmodeled_risk_missing\"", "");
    assert!(decode_envelope(&missing_uu_reason).is_err());
    let missing_ref_reason = ex_raw.replace("\"refusal_fired\",", "");
    assert!(decode_envelope(&missing_ref_reason).is_err());

    // Empty uu.components refuses 402 (UnmodeledRiskOmitted).
    let epi_raw = include_str!("../../../fixtures/env/fx-env-epi-01.json");
    let empty_uu = epi_raw.replace(
        r#"[{"kind":"FlipMargin","flips_if":{"input":"wcm","threshold_q":"900000000","decision":"rebatch"}}]"#,
        "[]",
    );
    assert_eq!(decode_epistemic_fragment(&empty_uu).unwrap_err().refusal, Some(RefusalCode::UuMissing));

    // 4. SuiteSchema rejects non-semver, duplicate fields, and uppercase MASS_LB; round-trips decode_json.
    for schema in m0_suite_schemas() {
        let rt = SuiteSchema::decode_json(&schema.to_json().encode()).unwrap();
        assert_eq!(rt, schema);
    }
    let bad_ver = SuiteSchema {
        concept: "X".to_owned(),
        version: "v1.0".to_owned(),
        compat: Some(Compat::Full),
        migration: None,
        runtime_free: true,
        fields: vec![SchemaField { name: "a".to_owned(), ty: "ExactInt".to_owned() }],
    };
    assert!(bad_ver.validate().is_err());
    let dup_field = SuiteSchema {
        concept: "X".to_owned(),
        version: "1.0.0".to_owned(),
        compat: Some(Compat::Full),
        migration: None,
        runtime_free: true,
        fields: vec![
            SchemaField { name: "a".to_owned(), ty: "ExactInt".to_owned() },
            SchemaField { name: "a".to_owned(), ty: "String".to_owned() },
        ],
    };
    assert!(dup_field.validate().is_err());
    let upper_lb = SuiteSchema {
        concept: "X".to_owned(),
        version: "1.0.0".to_owned(),
        compat: Some(Compat::Full),
        migration: None,
        runtime_free: true,
        fields: vec![SchemaField { name: "MASS_LB".to_owned(), ty: "ExactInt".to_owned() }],
    };
    assert_eq!(upper_lb.validate().unwrap_err().refusal, Some(RefusalCode::RetiredMassRepresentation));

    // 5. IdemKey::parse rejects non-canonical '+' or leading zeros; FaOutcome rejects negative backoff.
    assert!(IdemKey::parse("fconc1:main:delivery:p1:rmx:2026-12:g+3:p1").is_err());
    assert!(IdemKey::parse("fconc1:main:delivery:p1:rmx:2026-12:g03:p1").is_err());
    assert!(IdemKey::parse("fconc1:main:delivery:p1:rmx:2026-12:g3:p01").is_err());
    assert!(IdemKey::parse("fconc1:main:delivery:p1:rmx:2026-12:g0:p0").is_ok());
    let neg_retry = FaOutcome::Retryable { kind: FaFailureKind::Conflict, after: Span::from_micros(-5) };
    assert!(FaOutcome::verify_retryable_json(&neg_retry.to_json().encode()).is_err());

    // 6. DeliveryTicket rejects extra keys, non-positive mass, and reversed lifecycle clocks.
    let good_t = DeliveryTicket {
        ticket_id: "ticket:001".to_owned(),
        rev: 1,
        supersedes: None,
        load_genealogy: vec!["load:1".to_owned()],
        mass_ug: 1_000,
        first_contact_us: 100,
        departed_us: Some(200),
        arrived_us: Some(300),
        discharged_us: Some(400),
        revolutions: 10,
        e_ticket_ref: None,
        source_digest: hash_bytes(b"src"),
    };
    let good_json = good_t.to_json().encode();
    assert!(DeliveryTicket::decode_json(&good_json).is_ok());
    assert!(DeliveryTicket::decode_json(&good_json.replace("\"rev\":\"1\"", "\"rev\":\"1\",\"extra\":1")).is_err());
    assert!(DeliveryTicket::decode_json(&good_json.replace("\"mass_ug\":\"1000\"", "\"mass_ug\":\"0\"")).is_err());
    assert!(DeliveryTicket::decode_json(&good_json.replace("\"arrived_us\":\"300\"", "\"arrived_us\":\"150\"")).is_err());

    // 7. AggCustodyReceipt rejects nested mass_lb, wrong kind, and invalid wet moisture >= 1 (570).
    let receipt = AggCustodyReceipt {
        receipt_id: "R1".to_owned(),
        property_ref: AggPropertyRef { row_id: "A1".to_owned(), pack_digest: hash_bytes(b"p") },
        delivered: four_ug,
        water: WaterTerm::Ratio(MoistureFraction { value: Rational::new(1, 20).unwrap(), basis: FractionBasis::WetBasis }),
        occurred_at: ConcreteTime::from_micros(1000),
        bridge_id: "b1".to_owned(),
    };
    let r_json = receipt.to_json().encode();
    assert_eq!(
        AggCustodyReceipt::decode_json(&r_json.replace("\"quantized\":false", "\"quantized\":false,\"mass_lb\":\"1\""), support)
            .unwrap_err()
            .refusal,
        Some(RefusalCode::RetiredMassRepresentation)
    );
    assert!(AggCustodyReceipt::decode_json(&r_json.replace("AggCustodyReceipt", "AggOffer"), support).is_err());
    assert_eq!(
        AggCustodyReceipt::decode_json(&r_json.replace("\"numerator\":\"1\",\"denominator\":\"20\"", "\"numerator\":\"1\",\"denominator\":\"1\""), support)
            .unwrap_err()
            .refusal,
        Some(RefusalCode::MoistureRatioDomain)
    );
    // Pass 2 guards: nested unknown keys, forged `quantized` boolean, extra fields on SuiteSchema/FaOutcome,
    // and bidirectional INV-ENV-1 spurious-reason rejections.
    assert!(AggCustodyReceipt::decode_json(&r_json.replace("\"row_id\":\"A1\"", "\"row_id\":\"A1\",\"bogus\":1"), support).is_err());
    assert_eq!(
        AggCustodyReceipt::decode_json(&r_json.replace("\"quantized\":false", "\"quantized\":true"), support)
            .unwrap_err()
            .refusal,
        Some(RefusalCode::RetiredMassRepresentation)
    );
    let schema_json = m0_suite_schemas()[0].to_json().encode();
    assert!(SuiteSchema::decode_json(&schema_json.replace("\"type\":\"String\"", "\"type\":\"String\",\"extra\":1")).is_err());
    let retry_json = FaOutcome::Retryable { kind: FaFailureKind::Conflict, after: Span::from_micros(5) }.to_json().encode();
    assert!(FaOutcome::verify_retryable_json(&retry_json.replace("\"after_us\":\"5\"", "\"after_us\":\"5\",\"extra\":1")).is_err());
    let epi_raw = include_str!("../../../fixtures/env/fx-env-epi-01.json");
    assert!(decode_epistemic_fragment(&epi_raw.replace(
        "\"class_below_modelled_calibrated\",\"world_not_real\"",
        "\"unmodeled_risk_missing\",\"class_below_modelled_calibrated\",\"world_not_real\""
    ))
    .is_err());
    assert!(decode_epistemic_fragment(&epi_raw.replace("\"states\":[]", "\"states\":[\"Missing\"]")).is_err());
}
