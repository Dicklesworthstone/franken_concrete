//! `GATE-ENV-01` (plan §11.7, `ADR-GUARD-06`, `ADR-GUARD-07`, `IR-26 L1`): `check-env`.
//!
//! Strictly verifies the committed `FX-ENV-EX-01` and `FX-ENV-EPI-01` fixtures, real emitted
//! `fconc_wire::envelope::Envelope` responses (success and refusal), all 12 corrupted variants of
//! `FX-ENV-EX-01`, all 11 corrupted variants of `FX-ENV-EPI-01`, and `INV-ENV-1` cross-field invariants
//! (including whole-envelope `no_claim` verification without repeating the eight flag names outside `noclaim.rs`).

use fconc_core::refusal::RefusalCode;
use fconc_wire::Json;
use fconc_wire::decode::{
    WireDecodeError, decode_envelope, decode_epistemic_fragment, decode_refusal_block, parse_strict_json,
};
use fconc_wire::envelope::Envelope;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

use super::{CheckRun, violation};

/// Inputs hashed into `GATE-ENV-01`'s `FMT-GATEREC-1` record.
pub const SOURCES: [&str; 4] = [
    "fixtures/env/fx-env-ex-01.json",
    "fixtures/env/fx-env-epi-01.json",
    "crates/fconc-wire/src/decode.rs",
    "crates/fconc-wire/src/envelope.rs",
];

const DECODE: (&str, &str, i32) = ("GATE-ENV-01", "ValidFixtureRejected", 8);
const CORRUPT: (&str, &str, i32) = ("GATE-ENV-01", "CorruptedEnvelopeAdmitted", 8);
const CODE: (&str, &str, i32) = ("GATE-ENV-01", "WrongRefusalCode", 8);

/// Envelope decode callback used by [`check_env_with`] for planted-negative testing.
pub type EnvDecodeFn = dyn Fn(&str) -> Result<u8, WireDecodeError>;

fn flip_first_no_claim_true(raw: &str) -> Option<String> {
    let idx = raw.find("\"no_claim\":{")?;
    let tail = &raw[idx..];
    let false_pos = tail.find(":false")?;
    let abs = idx + false_pos;
    let mut out = String::with_capacity(raw.len());
    out.push_str(&raw[..abs]);
    out.push_str(":true");
    out.push_str(&raw[abs + ":false".len()..]);
    Some(out)
}

/// Runs `GATE-ENV-01` against `fconc_wire::decode::decode_envelope`.
#[must_use]
pub fn check_env(ex_raw: &str, epi_raw: &str) -> CheckRun {
    check_env_with(ex_raw, epi_raw, &|s| decode_envelope(s).map(|d| d.exit))
}

/// Runs `GATE-ENV-01` with a pluggable envelope decoder (for planted-negative control records).
#[must_use]
pub fn check_env_with(ex_raw: &str, epi_raw: &str, env_decode: &EnvDecodeFn) -> CheckRun {
    let mut run = CheckRun::default();

    // 1. Valid fixtures and real emitted envelopes must decode cleanly.
    let ok_env = Envelope::success(
        VerbOutput::Capabilities(JsonDocument(Json::obj(vec![("ok", Json::Bool(true))]))),
        "0000000000000000000000000000000000000000000000000000000000000000",
        b"capabilities",
    )
    .encode();
    let ref_env = Envelope::failure(
        "quality fcr",
        3,
        RefusalCode::from_number(131),
        "below floor",
        "0000000000000000000000000000000000000000000000000000000000000000",
        b"quality fcr",
    )
    .encode();

    let mut valid_ok = 0usize;
    for (label, raw, want_exit) in [
        ("FX-ENV-EX-01", ex_raw, 7u8),
        ("emitted success envelope", ok_env.as_str(), 0u8),
        ("emitted refusal envelope", ref_env.as_str(), 3u8),
    ] {
        match env_decode(raw) {
            Ok(exit) if exit == want_exit => valid_ok += 1,
            Ok(exit) => run.violations.push(violation(DECODE, format!("{label}: decoded exit {exit}, want {want_exit}"))),
            Err(e) => run.violations.push(violation(DECODE, format!("{label}: rejected ({e})"))),
        }
    }
    match decode_epistemic_fragment(epi_raw) {
        Ok(ep) if ep.weakest_class == "ModelledUncalibrated" => valid_ok += 1,
        Ok(ep) => run.violations.push(violation(DECODE, format!("FX-ENV-EPI-01: unexpected class {}", ep.weakest_class))),
        Err(e) => run.violations.push(violation(DECODE, format!("FX-ENV-EPI-01: rejected ({e})"))),
    }

    // 2. Corrupted FX-ENV-EX-01 variants (12 normative + exit/INV-ENV-1 + whole-envelope no_claim = 17 cases).
    let mut ex_corrupt: Vec<(&'static str, String, Option<u16>)> = vec![
        ("Modelled class", ex_raw.replace("\"Derived\"", "\"Modelled\""), None),
        ("top-level flags", ex_raw.replace("\"x-fconc-untrusted\":{}", "\"x-fconc-untrusted\":{},\"flags\":{}"), None),
        ("JSON number exact int", ex_raw.replace("\"age_s\":\"4500\"", "\"age_s\":4500"), Some(175)),
        ("epistemic.world", ex_raw.replace("\"states\":[]", "\"states\":[],\"world\":\"Sim\""), None),
        ("refusal.exit", ex_raw.replace("\"docs\":\"robot-docs#perishability\"", "\"docs\":\"robot-docs#perishability\",\"exit\":7"), None),
        ("refusal.effect_state", ex_raw.replace("\"docs\":\"robot-docs#perishability\"", "\"docs\":\"robot-docs#perishability\",\"effect_state\":\"none\""), None),
        ("missing families", ex_raw.replace("\"families\":[],", ""), None),
        ("missing retryable", ex_raw.replace("\"retryable\":false,", ""), None),
        ("missing unlocks", ex_raw.replace(",\"unlocks\":[]", ""), None),
        ("untagged limit_source", ex_raw.replace("{\"kind\":\"Contract\",\"order\":\"ORD-001\"}", "{\"contract\":\"ORD-001\"}"), None),
        ("non-RegistryRef charge_rule", ex_raw.replace("registries/action_classes.toml#reassign_batched.charged_latency", "action:reassign_batched"), None),
        ("duplicate JSON key", ex_raw.replace("\"v\":1,", "\"v\":1,\"v\":1,"), Some(175)),
        ("exit 9 with state none", ex_raw.replace("\"exit\":7", "\"exit\":9"), None),
        ("exit 1 forbidden", ex_raw.replace("\"exit\":7", "\"exit\":1"), None),
        ("INV-ENV-1 missing unmodeled_risk_missing", ex_raw.replace(",\"unmodeled_risk_missing\"", ""), None),
        ("INV-ENV-1 missing refusal_fired", ex_raw.replace("\"refusal_fired\",", ""), None),
    ];
    if let Some(flipped) = flip_first_no_claim_true(ex_raw) {
        ex_corrupt.push(("whole-envelope no_claim flag true", flipped, Some(400)));
    }
    let mut ex_caught = 0usize;
    for (label, bad, want_code) in &ex_corrupt {
        match env_decode(bad) {
            Ok(_) => run.violations.push(violation(CORRUPT, format!("FX-ENV-EX-01 corruption admitted: {label}"))),
            Err(err) => {
                if let Some(code) = want_code
                    && err.refusal.map(RefusalCode::number) != Some(*code)
                {
                    run.violations.push(violation(
                        CODE,
                        format!("FX-ENV-EX-01 {label}: expected code {code}, got {:?}", err.refusal),
                    ));
                } else {
                    ex_caught += 1;
                }
            }
        }
    }

    // 3. Corrupted FX-ENV-EPI-01 variants (10 epistemic fragment cases + 2 refusal second-location cases).
    let epi_corrupt: Vec<(&'static str, String, Option<u16>)> = vec![
        ("Modelled class", epi_raw.replace("ModelledUncalibrated", "Modelled"), None),
        ("top-level flags", format!("{},\"flags\":{{}}}}", epi_raw.trim_end().trim_end_matches('}')), None),
        ("JSON number threshold_q", epi_raw.replace("\"900000000\"", "900000000"), Some(175)),
        ("duplicate key", epi_raw.replace("\"validity_ok\":true,", "\"validity_ok\":true,\"validity_ok\":true,"), Some(175)),
        ("epistemic.world", epi_raw.replace("\"states\":[]", "\"states\":[],\"world\":\"Sim\""), None),
        ("epistemic.next_actions", epi_raw.replace("\"states\":[]", "\"states\":[],\"next_actions\":[]"), None),
        ("epistemic.refusal", epi_raw.replace("\"states\":[]", "\"states\":[],\"refusal\":null"), None),
        ("tuple-indexed 0", epi_raw.replace("\"value\":\"MOD-001\"", "\"0\":\"MOD-001\""), None),
        ("PascalCase Reason", epi_raw.replace("world_not_real", "WorldNotReal"), None),
        (
            "empty uu.components",
            epi_raw.replace(
                r#"[{"kind":"FlipMargin","flips_if":{"input":"wcm","threshold_q":"900000000","decision":"rebatch"}}]"#,
                "[]",
            ),
            Some(402),
        ),
    ];
    let mut epi_caught = 0usize;
    for (label, bad, want_code) in &epi_corrupt {
        match decode_epistemic_fragment(bad) {
            Ok(_) => run.violations.push(violation(CORRUPT, format!("FX-ENV-EPI-01 corruption admitted: {label}"))),
            Err(err) => {
                if let Some(code) = want_code
                    && err.refusal.map(RefusalCode::number) != Some(*code)
                {
                    run.violations.push(violation(
                        CODE,
                        format!("FX-ENV-EPI-01 {label}: expected code {code}, got {:?}", err.refusal),
                    ));
                } else {
                    epi_caught += 1;
                }
            }
        }
    }
    // Refusal block IR-26 L1 second-location checks (refusal.exit & refusal.effect_state).
    let sample_code = RefusalCode::from_number(333).expect("registered refusal 333");
    let base_ref = format!(
        r#"{{"code":"{sample_code}","name":"{}","fix_cmd":null,"also_failed":[],"retryable":false,"what":"too late","where":null,"why":"registries/refusals.toml#{sample_code}","requires_input":[],"fix_hint":null,"alternatives":[],"docs":"robot-docs#refusals"}}"#,
        sample_code.name()
    );
    let mut ref_caught = 0usize;
    for extra in [",\"exit\":7", ",\"effect_state\":\"none\""] {
        let mut s = base_ref.trim_end_matches('}').to_owned();
        s.push_str(extra);
        s.push('}');
        if let Ok(parsed) = parse_strict_json(&s)
            && decode_refusal_block(&parsed).is_err()
        {
            ref_caught += 1;
        } else {
            run.violations.push(violation(CORRUPT, format!("refusal block second-location {extra} admitted")));
        }
    }

    run.step("valid", format!("{valid_ok} of 4 valid envelopes/fragments decoded"));
    run.step("corruptions", format!("{ex_caught}/{} EX, {epi_caught}/{} EPI, {ref_caught}/2 refusal rejected", ex_corrupt.len(), epi_corrupt.len()));
    run.arith.push((
        "valid".to_owned(),
        format!("{valid_ok} of 4 valid FMT-ENV-1 fixtures and emitted envelopes decoded cleanly; pass rule: all"),
    ));
    run.arith.push((
        "corruptions".to_owned(),
        format!(
            "{ex_caught} of {} FX-ENV-EX-01, {epi_caught} of {} FX-ENV-EPI-01, and {ref_caught} of 2 refusal second-location corruptions rejected with exact codes (175/400/402/exit-8); pass rule: all",
            ex_corrupt.len(),
            epi_corrupt.len()
        ),
    ));
    run
}
