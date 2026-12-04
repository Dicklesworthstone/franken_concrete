//! `GATE-SPEC-EXEC-01` (plan P6 §36.2, IR-22, IR-29): `check-spec-exec`.
//!
//! Verifies that the executable specification holds end-to-end:
//! 1. `FX-ENV-EX-01` decodes strictly through `fconc_wire::decode::decode_envelope` and `FX-ENV-EPI-01` through
//!    `fconc_wire::decode::decode_epistemic_fragment`, refusing planted corruptions (`top-level flags`, duplicate keys
//!    `175`, forged `decision_grade`, non-string `age_s`).
//! 2. `FX-GATEREC-01`: a `GateRecord` recomputes byte-identically from its JSON-lines run log alone, and an edited
//!    record or edited log fails `fconc_core::gaterec::verify`.
//! 3. `FMT-VERBS-1` parity: `registries/verbs.toml` agrees row-for-row with compiled `fconc_wire::verbs::ALL`
//!    (names, output schemas, exits, refusals, examples); every verb has at least one `fconc ...` example, never
//!    exits 1, and every listed refusal is registered with its exit in `exits`.
//! 4. `FX-SPEC-MUT-01`: planted mutations (drifted `verbs.toml` example unit, dropped exit class, swapped output
//!    schema) fail the exact same parity check that the unmutated registry passes.

use std::collections::BTreeSet;

use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::{GateRecError, GateRecord, GateRun, GateVerdict, verify as verify_gaterec};
use fconc_core::refusal::RefusalCode;
use fconc_wire::decode::{decode_envelope, decode_epistemic_fragment};
use fconc_wire::verbs::{ALL, VerbSpec};

use crate::toml::{self, Value, get};

use super::{CheckRun, violation};

/// Source inputs hashed into `GATE-SPEC-EXEC-01`'s `FMT-GATEREC-1` record.
pub const SOURCES: [&str; 5] = [
    "registries/verbs.toml",
    "crates/fconc-wire/src/verbs.rs",
    "crates/fconc-wire/src/decode.rs",
    "fixtures/env/fx-env-ex-01.json",
    "fixtures/env/fx-env-epi-01.json",
];

const ENV_FIX: (&str, &str, i32) = ("GATE-SPEC-EXEC-01", "EnvelopeFixtureFailed", 8);
const GATEREC_FIX: (&str, &str, i32) = ("GATE-SPEC-EXEC-01", "GateRecRecomputeFailed", 8);
const VERB_PARITY: (&str, &str, i32) = ("GATE-SPEC-EXEC-01", "VerbRegistryDrift", 8);
const SPEC_MUT: (&str, &str, i32) = ("GATE-SPEC-EXEC-01", "SpecMutationUndetected", 8);

fn str_field<'a>(keys: &'a [(String, Value)], key: &str) -> Option<&'a str> {
    match get(keys, key) {
        Some(Value::Str(s)) => Some(s.as_str()),
        _ => None,
    }
}

fn arr_field<'a>(keys: &'a [(String, Value)], key: &str) -> Option<&'a [String]> {
    match get(keys, key) {
        Some(Value::Arr(items)) => Some(items.as_slice()),
        _ => None,
    }
}

#[derive(Clone, Debug)]
struct RegistryVerbRow {
    name: String,
    output_schema: String,
    examples: Vec<String>,
    exits: Vec<u8>,
    refusals: Vec<u16>,
}

fn parse_registry_verbs(verbs_toml: &str) -> Result<Vec<RegistryVerbRow>, String> {
    let doc = toml::parse(verbs_toml)?;
    let mut rows = Vec::new();
    for (table, keys) in &doc.tables {
        if table != "verb" {
            return Err(format!("verbs.toml: unexpected table [[{table}]]"));
        }
        let name = str_field(keys, "name").ok_or("verbs.toml: missing string `name`")?.to_owned();
        let output_schema =
            str_field(keys, "output_schema").ok_or_else(|| format!("verbs.toml: {name}: missing output_schema"))?.to_owned();
        let examples = arr_field(keys, "examples")
            .ok_or_else(|| format!("verbs.toml: {name}: missing examples array"))?
            .to_vec();
        let exits = arr_field(keys, "exits")
            .ok_or_else(|| format!("verbs.toml: {name}: missing exits array"))?
            .iter()
            .map(|e| e.parse::<u8>().map_err(|_| format!("verbs.toml: {name}: non-u8 exit {e:?}")))
            .collect::<Result<Vec<_>, _>>()?;
        let refusals = arr_field(keys, "refusals")
            .ok_or_else(|| format!("verbs.toml: {name}: missing refusals array"))?
            .iter()
            .map(|r| r.parse::<u16>().map_err(|_| format!("verbs.toml: {name}: non-u16 refusal {r:?}")))
            .collect::<Result<Vec<_>, _>>()?;
        rows.push(RegistryVerbRow { name, output_schema, examples, exits, refusals });
    }
    Ok(rows)
}

fn compare_registry_and_compiled(rows: &[RegistryVerbRow], compiled: &[&VerbSpec]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen_names = BTreeSet::new();
    if rows.len() != compiled.len() {
        problems.push(format!(
            "registries/verbs.toml has {} verbs but fconc_wire::verbs::ALL has {}",
            rows.len(),
            compiled.len()
        ));
    }
    for (idx, row) in rows.iter().enumerate() {
        if !seen_names.insert(row.name.as_str()) {
            problems.push(format!("{}: duplicate verb row in registries/verbs.toml", row.name));
        }
        if row.examples.is_empty() {
            problems.push(format!("{}: has zero examples", row.name));
        }
        for ex in &row.examples {
            if ex != "fconc" && !ex.starts_with("fconc ") {
                problems.push(format!("{}: example {ex:?} does not invoke \"fconc\"", row.name));
            }
        }
        if row.exits.contains(&1) {
            problems.push(format!("{}: registers forbidden exit class 1", row.name));
        }
        for &r in &row.refusals {
            match RefusalCode::from_number(r) {
                None => problems.push(format!("{}: refusal {r} is not in RefusalCode::ALL", row.name)),
                Some(code) => {
                    if !row.exits.contains(&code.exit()) {
                        problems.push(format!(
                            "{}: refusal {r} has exit {} which is absent from verb exits {:?}",
                            row.name,
                            code.exit(),
                            row.exits
                        ));
                    }
                }
            }
        }
        let Some(spec) = compiled.get(idx) else { continue };
        if row.name != spec.name {
            problems.push(format!("row {idx}: name {:?} != compiled {:?}", row.name, spec.name));
        }
        if row.output_schema != spec.output_schema {
            problems.push(format!(
                "{}: output_schema {:?} != compiled {:?}",
                row.name, row.output_schema, spec.output_schema
            ));
        }
        if row.exits.as_slice() != spec.exits {
            problems.push(format!("{}: exits {:?} != compiled {:?}", row.name, row.exits, spec.exits));
        }
        if row.refusals.as_slice() != spec.refusals {
            problems.push(format!("{}: refusals {:?} != compiled {:?}", row.name, row.refusals, spec.refusals));
        }
        let compiled_examples: Vec<String> = spec.examples.iter().map(|s| (*s).to_owned()).collect();
        if row.examples != compiled_examples {
            problems.push(format!(
                "{}: examples in registries/verbs.toml drift from generated verbs.rs",
                row.name
            ));
        }
    }
    problems
}

/// Runs `GATE-SPEC-EXEC-01` against the committed registry and fixtures.
#[must_use]
pub fn check_spec_exec(verbs_toml: &str, fx_ex: &str, fx_epi: &str) -> CheckRun {
    let mut run = CheckRun::default();

    // 1. FX-ENV-EX-01 and FX-ENV-EPI-01 decode strictly, and planted corruptions refuse.
    let mut env_ok = 0usize;
    match decode_envelope(fx_ex) {
        Ok(dec) if dec.v == 1 && dec.exit != 1 => env_ok += 1,
        Ok(dec) => run.violations.push(violation(ENV_FIX, format!("FX-ENV-EX-01: invalid v={} or exit={}", dec.v, dec.exit))),
        Err(err) => run.violations.push(violation(ENV_FIX, format!("FX-ENV-EX-01: strict decode failed: {err}"))),
    }
    match decode_epistemic_fragment(fx_epi) {
        Ok(epi) if !epi.decision_grade => env_ok += 1,
        Ok(_) => run.violations.push(violation(ENV_FIX, "FX-ENV-EPI-01: expected decision_grade=false".to_owned())),
        Err(err) => run.violations.push(violation(ENV_FIX, format!("FX-ENV-EPI-01: strict decode failed: {err}"))),
    }
    let bad_flags = fx_ex.replacen("\"data\":", "\"flags\":{},\"data\":", 1);
    let bad_dup = fx_ex.replacen("\"v\":1,", "\"v\":1,\"v\":1,", 1);
    let bad_age = fx_ex.replacen("\"age_s\":\"4500\"", "\"age_s\":4500", 1);
    let bad_grade = fx_epi.replacen("\"decision_grade\":false", "\"decision_grade\":true", 1);
    let mut env_neg_ok = 0usize;
    for (label, orig, text, want_code, is_epi) in [
        ("top-level-flags", fx_ex, &bad_flags, None, false),
        ("duplicate-key", fx_ex, &bad_dup, Some(175u16), false),
        ("non-string-age_s", fx_ex, &bad_age, Some(175u16), false),
        ("forged-decision-grade", fx_epi, &bad_grade, None, true),
    ] {
        if text == orig {
            run.violations.push(violation(ENV_FIX, format!("corrupted {label} mutation did not alter fixture text")));
            continue;
        }
        let err = if is_epi {
            decode_epistemic_fragment(text).err()
        } else {
            decode_envelope(text).err()
        };
        match err {
            None => run.violations.push(violation(ENV_FIX, format!("corrupted {label} decoded unexpectedly"))),
            Some(err) => {
                if want_code.is_none_or(|c| err.refusal.map(RefusalCode::number) == Some(c)) {
                    env_neg_ok += 1;
                } else {
                    run.violations.push(violation(
                        ENV_FIX,
                        format!("corrupted {label} failed with {:?}, want refusal {:?}", err.refusal, want_code),
                    ));
                }
            }
        }
    }
    run.step("env-fixtures", format!("{env_ok}/2 positive and {env_neg_ok}/4 corrupted envelope controls"));

    // 2. FX-GATEREC-01: gate record recomputes byte-identically from run log; edited record or log refuses.
    let cmd: Vec<String> = ["cargo", "run", "-p", "xtask", "--", "check-spec-exec"].map(str::to_owned).to_vec();
    let mut gaterec_ok = false;
    match GateRun::start("FX-GATEREC-01", "M0", &cmd, ToolchainPin::current()).and_then(|mut gr| {
        gr.input("fx-env-ex-01.json", fx_ex.as_bytes(), 1_795_910_400_000_000);
        gr.step("decode", "FX-ENV-EX-01 decoded");
        gr.arith("decoded", "2 of 2 envelope fixtures pass");
        gr.finish(GateVerdict::Pass)
    }) {
        Ok(finished) => {
            match (
                GateRecord::from_run_log(&finished.log),
                verify_gaterec(&finished.record_bytes, &finished.log),
            ) {
                (Ok(rebuilt), Ok(verified)) if rebuilt.encode() == finished.record_bytes && verified == finished.record => {
                    let forged_rec = String::from_utf8(finished.record_bytes.clone())
                        .unwrap_or_default()
                        .replacen("{\"kind\":\"Pass\"}", "{\"kind\":\"Fail\"}", 1)
                        .into_bytes();
                    let forged_log = String::from_utf8(finished.log.clone())
                        .unwrap_or_default()
                        .replacen("FX-ENV-EX-01 decoded", "FX-ENV-EX-01 forged", 1)
                        .into_bytes();
                    let rec_mutated = forged_rec != finished.record_bytes;
                    let log_mutated = forged_log != finished.log;
                    let rec_caught = rec_mutated
                        && matches!(verify_gaterec(&forged_rec, &finished.log), Err(GateRecError::RecordMismatch { .. }));
                    let log_caught = log_mutated
                        && matches!(
                            verify_gaterec(&finished.record_bytes, &forged_log),
                            Err(GateRecError::LogDigestMismatch { .. })
                        );
                    if rec_caught && log_caught {
                        gaterec_ok = true;
                    } else {
                        run.violations.push(violation(
                            GATEREC_FIX,
                            format!(
                                "FX-GATEREC-01 tamper checks failed: rec_mutated={rec_mutated} rec_caught={rec_caught}, log_mutated={log_mutated} log_caught={log_caught}"
                            ),
                        ));
                    }
                }
                (rebuilt, verified) => {
                    run.violations.push(violation(
                        GATEREC_FIX,
                        format!("FX-GATEREC-01 recompute failed: rebuilt={rebuilt:?}, verified={verified:?}"),
                    ));
                }
            }
        }
        Err(err) => {
            run.violations.push(violation(GATEREC_FIX, format!("FX-GATEREC-01 harness failed: {err}")));
        }
    }
    run.step("fx-gaterec-01", format!("recompute and tamper guards ok={gaterec_ok}"));

    // 3. FMT-VERBS-1 parity: registries/verbs.toml vs fconc_wire::verbs::ALL.
    let compiled: Vec<&VerbSpec> = ALL.iter().map(|v| v.spec()).collect();
    let rows = match parse_registry_verbs(verbs_toml) {
        Ok(r) => r,
        Err(e) => {
            run.violations.push(violation(VERB_PARITY, e));
            return run;
        }
    };
    let total_examples: usize = rows.iter().map(|r| r.examples.len()).sum();
    let parity_problems = compare_registry_and_compiled(&rows, &compiled);
    for p in parity_problems {
        run.violations.push(violation(VERB_PARITY, p));
    }
    run.step("fmt-verbs-1", format!("{} verbs, {total_examples} examples checked against verbs::ALL", rows.len()));

    // 4. FX-SPEC-MUT-01: three planted registry mutations must each be caught by the exact same check.
    let mut mut_caught = 0usize;
    if !rows.is_empty() {
        // Mutation 1: rename unit flag in an example (`--fc-psi` -> `--fc-mpa`, or append `--mutated-unit`).
        let mut m1 = rows.clone();
        if let Some(fcr) = m1.iter_mut().find(|r| r.name == "quality fcr") {
            fcr.examples = fcr.examples.iter().map(|e| e.replace("--fc-psi", "--fc-mpa")).collect();
        }
        if m1.iter().zip(rows.iter()).all(|(a, b)| a.examples == b.examples) {
            m1[0].examples[0].push_str(" --mutated-unit");
        }
        if !compare_registry_and_compiled(&m1, &compiled).is_empty() {
            mut_caught += 1;
        } else {
            run.violations.push(violation(SPEC_MUT, "FX-SPEC-MUT-01 unit mutation was not detected".to_owned()));
        }

        // Mutation 2: drop exit 0 from a verb row.
        let mut m2 = rows.clone();
        m2[0].exits.retain(|&e| e != 0);
        if !compare_registry_and_compiled(&m2, &compiled).is_empty() {
            mut_caught += 1;
        } else {
            run.violations.push(violation(SPEC_MUT, "FX-SPEC-MUT-01 dropped-exit mutation was not detected".to_owned()));
        }

        // Mutation 3: swap output_schema on a verb row.
        let mut m3 = rows.clone();
        m3[0].output_schema = "FMT-MUTATED-SCHEMA-999".to_owned();
        if !compare_registry_and_compiled(&m3, &compiled).is_empty() {
            mut_caught += 1;
        } else {
            run.violations.push(violation(SPEC_MUT, "FX-SPEC-MUT-01 schema-swap mutation was not detected".to_owned()));
        }
    }
    run.step("fx-spec-mut-01", format!("{mut_caught}/3 planted registry mutations detected"));
    run.arith.push((
        "spec_exec".to_owned(),
        format!(
            "envelope fixtures: {env_ok}/2 pass, {env_neg_ok}/4 corruptions refused; FX-GATEREC-01 ok={gaterec_ok}; FMT-VERBS-1: {} verbs / {total_examples} examples match verbs::ALL; FX-SPEC-MUT-01: {mut_caught}/3 mutations caught; pass rule: 0 violations",
            rows.len()
        ),
    ));
    run
}
