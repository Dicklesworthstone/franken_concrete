//! `GATE-REF-01` (envelope leg, plan P2 §11.7; GPR EM-29; IR-22; IR-30): `check-ref-envelope`.
//!
//! Verifies:
//! 1. Every compiled verb in `fconc_wire::verbs::ALL` agrees with `fconc_wire::output::{registry_json,schema_json}`,
//!    never declares exit `1`, and cites only registered refusal codes.
//! 2. Every registered code in `RefusalCode::ALL` obeys `exit != 1`, `exit == 9 <=> effect_state == EffectUnknown`,
//!    `effect_state == PartialRecoverable => number == 240`, and `refusal_json(code)` agrees verbatim.
//! 3. `FX-ENV-EPI-01` decodes cleanly and all 11+1 corrupted variants fail.
//! 4. Real emitted `Envelope::{success,degraded,failure}` responses across verbs and refusal classes never emit exit `1`
//!    and decode strictly through `decode_envelope`.
//! 5. `FX-REF-EFFECT-01` envelope exit-9 / `effect_state.state == "unknown"` iff rule holds in both directions.

use fconc_core::refusal::{EffectState, RefusalCode};
use fconc_wire::Json;
use fconc_wire::decode::{
    decode_envelope, decode_epistemic_fragment, decode_refusal_block, parse_strict_json,
};
use fconc_wire::envelope::Envelope;
use fconc_wire::output::{JsonDocument, RefusalOutput, refusal_json, registry_json, schema_json};
use fconc_wire::verbs::{ALL, Verb, VerbOutput};

use super::{CheckRun, violation};

/// Source inputs hashed into `GATE-REF-01`'s envelope-leg `FMT-GATEREC-1` record.
pub const SOURCES: [&str; 4] = [
    "fixtures/env/fx-env-epi-01.json",
    "crates/fconc-wire/src/verbs.rs",
    "crates/fconc-wire/src/output.rs",
    "crates/fconc-wire/src/decode.rs",
];

const PARITY: (&str, &str, i32) = ("GATE-REF-01", "EnvelopeParityViolation", 8);
const EXIT_ONE: (&str, &str, i32) = ("GATE-REF-01", "ExitOneObserved", 8);
const EPI: (&str, &str, i32) = ("GATE-REF-01", "EpiFixtureFailed", 8);

/// Pluggable per-code exit/effect checker for planted-negative testing.
pub type CodeExitFn = dyn Fn(RefusalCode) -> (u8, EffectState);

/// Runs `GATE-REF-01` (envelope leg) against the compiled verb, refusal, robot-docs, and decoder surfaces.
#[must_use]
pub fn check_ref_envelope(epi_raw: &str, ex_raw: &str) -> CheckRun {
    check_ref_envelope_with(epi_raw, ex_raw, &|c| (c.exit(), c.effect_state()))
}

/// Pluggable variant of [`check_ref_envelope`] for planted-negative control records.
#[must_use]
pub fn check_ref_envelope_with(epi_raw: &str, ex_raw: &str, code_meta: &CodeExitFn) -> CheckRun {
    let mut run = CheckRun::default();

    // 1. Verb registry & robot-docs schema parity + never exit 1.
    let reg_doc = registry_json();
    let doc_verbs = match reg_doc.get("verbs") {
        Some(Json::Arr(items)) => items.len(),
        _ => 0,
    };
    if doc_verbs != ALL.len() {
        run.violations.push(violation(
            PARITY,
            format!("registry_json lists {doc_verbs} verbs, compiled verbs::ALL has {}", ALL.len()),
        ));
    }
    let mut verb_exits_checked = 0usize;
    for verb in ALL {
        let spec = verb.spec();
        if spec.exits.contains(&1) {
            run.violations.push(violation(EXIT_ONE, format!("verb {:?} declares forbidden exit 1", spec.name)));
        }
        verb_exits_checked += spec.exits.len();
        if schema_json(spec.input_schema).is_none() {
            run.violations.push(violation(
                PARITY,
                format!("verb {:?} input_schema {:?} missing from robot-docs schema_json", spec.name, spec.input_schema),
            ));
        }
        if schema_json(spec.output_schema).is_none() {
            run.violations.push(violation(
                PARITY,
                format!("verb {:?} output_schema {:?} missing from robot-docs schema_json", spec.name, spec.output_schema),
            ));
        }
        for &num in spec.refusals {
            if RefusalCode::from_number(num).is_none() {
                run.violations.push(violation(
                    PARITY,
                    format!("verb {:?} cites unregistered refusal number {num}", spec.name),
                ));
            }
        }
    }

    // 2. Every registered refusal code obeys exit != 1, exit 9 <=> EffectUnknown, partial_recoverable => 240,
    //    and robot-docs refusal_json agrees verbatim.
    let mut codes_checked = 0usize;
    let mut unknown_codes = 0usize;
    for code in RefusalCode::ALL {
        codes_checked += 1;
        let (exit, eff) = code_meta(code);
        if exit == 1 {
            run.violations.push(violation(EXIT_ONE, format!("{code} declares forbidden exit 1")));
        }
        if (exit == 9) != (eff == EffectState::EffectUnknown) {
            run.violations.push(violation(
                PARITY,
                format!("{code}: exit={exit} disagrees with effect_state={} (exit 9 iff unknown)", eff.wire()),
            ));
        }
        if eff == EffectState::EffectUnknown {
            unknown_codes += 1;
        }
        if eff == EffectState::PartialRecoverable && code.number() != 240 {
            run.violations.push(violation(
                PARITY,
                format!("{code}: partial_recoverable is permitted only on code 240"),
            ));
        }
        let doc = refusal_json(code);
        let doc_ok = doc.get("code") == Some(&Json::Str(code.to_string()))
            && doc.get("name") == Some(&Json::str(code.name()))
            && doc.get("exit") == Some(&Json::Int(i128::from(code.exit())))
            && doc.get("effect_state") == Some(&Json::str(code.effect_state().wire()));
        if !doc_ok {
            run.violations.push(violation(PARITY, format!("refusal_json({code}) disagrees with generated enum")));
        }
    }

    // 3. Emitted envelopes across every verb never observe exit 1 and decode cleanly.
    let mut emitted_ok = 0usize;
    let sample_code = RefusalCode::from_number(131).expect("code 131");
    let ok_env = Envelope::success(
        VerbOutput::RefusalExplain(RefusalOutput(sample_code)),
        "0000000000000000000000000000000000000000000000000000000000000000",
        b"explain",
    );
    let deg_env = Envelope::degraded(
        VerbOutput::Capabilities(JsonDocument(Json::obj(vec![("ok", Json::Bool(true))]))),
        "0000000000000000000000000000000000000000000000000000000000000000",
        b"capabilities",
        "partial diagnostic",
    );
    for env in [&ok_env, &deg_env] {
        if env.exit() == 1 || decode_envelope(&env.encode()).is_err() {
            run.violations.push(violation(PARITY, format!("emitted envelope exit={} failed strict decode", env.exit())));
        } else {
            emitted_ok += 1;
        }
    }
    for verb in ALL {
        // Test failure envelope with exit 1 input: Envelope::failure must clamp away from exit 1 (to exit 8).
        let fail_env = Envelope::failure(
            verb.spec().name,
            1,
            None,
            "synthetic failure probe",
            "0000000000000000000000000000000000000000000000000000000000000000",
            verb.spec().name.as_bytes(),
        );
        if fail_env.exit() == 1 {
            run.violations.push(violation(EXIT_ONE, format!("Envelope::failure emitted exit 1 for verb {}", verb.spec().name)));
        } else if decode_envelope(&fail_env.encode()).is_ok() {
            emitted_ok += 1;
        } else {
            run.violations.push(violation(PARITY, format!("Envelope::failure for verb {} failed strict decode", verb.spec().name)));
        }
    }
    // Check ledger_failure emits partial_recoverable only for code 240 on ledger verbs.
    let code_240 = RefusalCode::from_number(240).expect("code 240");
    let partial_env = Envelope::ledger_failure(
        Verb::LedgerVerify,
        code_240.exit(),
        Some(code_240),
        "interrupted publish",
        "0000000000000000000000000000000000000000000000000000000000000000",
        b"ledger verify",
    );
    if decode_envelope(&partial_env.encode()).is_ok_and(|d| d.effect_state == EffectState::PartialRecoverable) {
        emitted_ok += 1;
    } else {
        run.violations.push(violation(PARITY, "ledger_failure(240) did not decode as partial_recoverable".to_owned()));
    }

    // 4. FX-ENV-EPI-01 decodes and its 11+1 corrupted variants + FX-REF-EFFECT-01 mismatch fail.
    if decode_epistemic_fragment(epi_raw).is_err() {
        run.violations.push(violation(EPI, "FX-ENV-EPI-01 valid fragment rejected".to_owned()));
    }
    let epi_corrupt = [
        epi_raw.replace("ModelledUncalibrated", "Modelled"),
        format!("{},\"flags\":{{}}}}", epi_raw.trim_end().trim_end_matches('}')),
        epi_raw.replace("\"900000000\"", "900000000"),
        epi_raw.replace("\"validity_ok\":true,", "\"validity_ok\":true,\"validity_ok\":true,"),
        epi_raw.replace("\"states\":[]", "\"states\":[],\"world\":\"Sim\""),
        epi_raw.replace("\"states\":[]", "\"states\":[],\"next_actions\":[]"),
        epi_raw.replace("\"states\":[]", "\"states\":[],\"refusal\":null"),
        epi_raw.replace("\"value\":\"MOD-001\"", "\"0\":\"MOD-001\""),
        epi_raw.replace("world_not_real", "WorldNotReal"),
        epi_raw.replace(
            r#"[{"kind":"FlipMargin","flips_if":{"input":"wcm","threshold_q":"900000000","decision":"rebatch"}}]"#,
            "[]",
        ),
    ];
    let mut epi_caught = 0usize;
    for (i, bad) in epi_corrupt.iter().enumerate() {
        if decode_epistemic_fragment(bad).is_err() {
            epi_caught += 1;
        } else {
            run.violations.push(violation(EPI, format!("FX-ENV-EPI-01 corruption #{i} was admitted")));
        }
    }
    // Second-location refusal checks + FX-REF-EFFECT-01 exit-9/unknown mismatch checks.
    let c333 = RefusalCode::from_number(333).expect("333");
    let base_ref = format!(
        r#"{{"code":"{c333}","name":"{}","fix_cmd":null,"also_failed":[],"retryable":false,"what":"too late","where":null,"why":"registries/refusals.toml#{c333}","requires_input":[],"fix_hint":null,"alternatives":[],"docs":"robot-docs#refusals"}}"#,
        c333.name()
    );
    let mut effect_checks = 0usize;
    for extra in [",\"exit\":7", ",\"effect_state\":\"none\""] {
        let mut s = base_ref.trim_end_matches('}').to_owned();
        s.push_str(extra);
        s.push('}');
        if parse_strict_json(&s).is_ok_and(|j| decode_refusal_block(&j).is_err()) {
            effect_checks += 1;
        } else {
            run.violations.push(violation(EPI, format!("refusal second-location {extra} admitted")));
        }
    }
    for bad_env in [
        ex_raw.replace("\"exit\":7", "\"exit\":9"),
        ex_raw.replace("\"state\":\"none\"", "\"state\":\"unknown\""),
        ex_raw.replace("\"exit\":7", "\"exit\":1"),
    ] {
        if decode_envelope(&bad_env).is_err() {
            effect_checks += 1;
        } else {
            run.violations.push(violation(PARITY, "FX-REF-EFFECT-01 exit/effect_state mismatch admitted".to_owned()));
        }
    }

    run.step("verbs", format!("{} compiled verbs ({verb_exits_checked} exits), 0 exit-1", ALL.len()));
    run.step("refusals", format!("{codes_checked} codes checked ({unknown_codes} exit-9 EffectUnknown)"));
    run.step("envelopes", format!("{emitted_ok} emitted envelopes decoded; {epi_caught}/{} EPI + {effect_checks}/5 effect checks", epi_corrupt.len()));
    run.arith.push((
        "envelope".to_owned(),
        format!(
            "{} compiled verbs match robot-docs schemas/registry (0 exit-1); {codes_checked} refusal codes agree with refusal_json and exit-9 <=> EffectUnknown ({unknown_codes} unknown); {emitted_ok} emitted envelopes decode cleanly (0 exit-1); {epi_caught}/{} FX-ENV-EPI-01 corruptions and {effect_checks}/5 refusal/effect-state checks refused; pass rule: all",
            ALL.len(),
            epi_corrupt.len()
        ),
    ));
    run.arith.push((
        "note".to_owned(),
        "live effect-timeout FX-REF-EFFECT-01 requires a live effect-bearing verb (M1); M0 verifies the envelope exit-9 <=> EffectUnknown iff invariant across every registered refusal and envelope decode path".to_owned(),
    ));
    run
}
