//! `GATE-FQ-IFACE-00` (M0 leg; plan P5A §35.8, RISK-05): `check-fq-schema`.
//!
//! Diffs FC's compiled FQ seam schema copy (`fconc_wire::agg::FQ_SCHEMA_COPY`) field-by-field against
//! `registries/fq_schema_pin.toml`, verifies the pinned sibling plan design block in `planning/plan_parts/P5A.md`
//! against `plan_block_sha256` (emitting a warning `WARN_EXIT = 4` on sibling plan drift), checks 0 `MassLb` fields,
//! and exercises `SeamMode::Copied` provenance variants (`CopiedFrom` and `FcSourced`).

use fconc_core::blake3::hash_bytes;
use fconc_wire::agg::{CopiedProvenance, FQ_SCHEMA_COPY, SeamMode, diff_fq_schema, fq_schema_digest};

use crate::lifts::hex;
use crate::sha256::sha256;
use crate::toml::{self, Value, get};

use super::{CheckRun, WARN_EXIT, violation};

/// Source inputs hashed into `GATE-FQ-IFACE-00`'s `FMT-GATEREC-1` record.
pub const SOURCES: [&str; 3] = [
    "registries/fq_schema_pin.toml",
    "crates/fconc-wire/src/agg.rs",
    "planning/plan_parts/P5A.md",
];

const SCHEMA_DRIFT_FAIL: (&str, &str, i32) = ("FCONC-REF-560", "AggSchemaDrift", 8);
const PLAN_DRIFT_WARN: (&str, &str, i32) = ("FCONC-REF-560", "AggSchemaDrift", WARN_EXIT);

const PLAN_BLOCK_START: &str = "// fconc-wire::agg (core). Field names follow the sibling where it defines them; no fquarry-* dependency.";
const PLAN_BLOCK_END: &str = "// fconc-runtime::fa_bridge";

struct FqPin {
    plan_block_sha256: String,
    objects: Vec<(String, Vec<(String, String)>)>,
    deferred_count: usize,
}

fn parse_fq_pin(pin_toml: &str) -> Result<FqPin, String> {
    let doc = toml::parse(pin_toml)?;
    let plan_block_sha256 = match get(&doc.top, "plan_block_sha256") {
        Some(Value::Str(s)) => s.clone(),
        _ => return Err("fq_schema_pin.toml: missing top-level `plan_block_sha256`".to_owned()),
    };
    let mut objects = Vec::new();
    let mut seen_objects = std::collections::BTreeSet::new();
    let mut deferred_count = 0usize;
    for (table, keys) in &doc.tables {
        if table != "object" {
            return Err(format!("fq_schema_pin.toml: unexpected table [[{table}]]"));
        }
        let name = match get(keys, "name") {
            Some(Value::Str(s)) => s.clone(),
            _ => return Err("fq_schema_pin.toml: [[object]] missing string `name`".to_owned()),
        };
        if !seen_objects.insert(name.clone()) {
            return Err(format!("fq_schema_pin.toml: duplicate [[object]] {name:?}"));
        }
        let raw_fields = match get(keys, "fields") {
            Some(Value::Arr(a)) => a,
            _ => return Err(format!("fq_schema_pin.toml: {name}: missing `fields` array")),
        };
        let mut fields = Vec::with_capacity(raw_fields.len());
        for entry in raw_fields {
            let Some((fname, fty)) = entry.split_once(':') else {
                return Err(format!("fq_schema_pin.toml: {name}: field {entry:?} must be \"name:Type\""));
            };
            fields.push((fname.to_owned(), fty.to_owned()));
        }
        if let Some(Value::Arr(def)) = get(keys, "deferred_m1_plan_fields") {
            deferred_count += def.len();
        }
        objects.push((name, fields));
    }
    Ok(FqPin { plan_block_sha256, objects, deferred_count })
}

/// Extracts the normative `// fconc-wire::agg (core)` design block from `planning/plan_parts/P5A.md`.
///
/// # Errors
/// Returns an error if the start or end sentinel line is missing.
pub fn extract_p5a_fq_block(p5a_md: &str) -> Result<String, String> {
    let lines: Vec<&str> = p5a_md.lines().collect();
    let start = lines
        .iter()
        .position(|l| *l == PLAN_BLOCK_START)
        .ok_or("P5A.md: missing `// fconc-wire::agg (core)` design block start")?;
    let end = lines[start..]
        .iter()
        .position(|l| l.starts_with(PLAN_BLOCK_END))
        .map(|off| start + off)
        .ok_or("P5A.md: missing `// fconc-runtime::fa_bridge` end sentinel")?;
    Ok(lines[start..end].join("\n").trim().to_owned())
}

/// Runs `GATE-FQ-IFACE-00` (`check-fq-schema`) over `registries/fq_schema_pin.toml` and `planning/plan_parts/P5A.md`.
///
/// # Errors
/// Returns an error if `registries/fq_schema_pin.toml` fails to parse.
pub fn check_fq_schema(pin_toml: &str, p5a_md: &str) -> Result<CheckRun, String> {
    let pin = parse_fq_pin(pin_toml)?;
    let mut run = CheckRun::default();

    // 1. Field-level diff of FC's compiled `FQ_SCHEMA_COPY` against `registries/fq_schema_pin.toml`.
    let compiled_digest = fq_schema_digest().to_hex();
    let total_fields: usize = FQ_SCHEMA_COPY.iter().map(|o| o.fields.len()).sum();
    let mut field_drifts = 0usize;
    if let Err((_, diffs)) = diff_fq_schema(&pin.objects) {
        field_drifts = diffs.len();
        for d in diffs {
            run.violations.push(violation(SCHEMA_DRIFT_FAIL, format!("[{}] {}: {}", d.kind, d.object, d.detail)));
        }
    }
    run.step(
        "schema-copy-diff",
        format!(
            "{} objects / {total_fields} compiled fields diffed against pin (digest={compiled_digest}, drifts={field_drifts}, deferred_m1_fields={})",
            FQ_SCHEMA_COPY.len(),
            pin.deferred_count
        ),
    );

    // 2. Compare the pinned sibling plan design block in P5A.md against `plan_block_sha256` (warn on upstream drift).
    let mut plan_matched = false;
    match extract_p5a_fq_block(p5a_md) {
        Err(err) => {
            run.violations.push(violation(SCHEMA_DRIFT_FAIL, err));
        }
        Ok(block) => {
            let actual_sha256 = hex(&sha256(block.as_bytes()));
            if block.lines().any(|l| l.split("//").next().unwrap_or("").contains("MassLb")) {
                run.violations.push(violation(
                    SCHEMA_DRIFT_FAIL,
                    "P5A.md FQ seam block re-introduces retired MassLb".to_owned(),
                ));
            }
            if actual_sha256 == pin.plan_block_sha256 {
                plan_matched = true;
            } else {
                run.violations.push(violation(
                    PLAN_DRIFT_WARN,
                    format!(
                        "P5A.md §35.4 FQ design block moved: actual sha256={actual_sha256}, pinned={}",
                        pin.plan_block_sha256
                    ),
                ));
            }
            run.step("plan-block-pin", format!("sha256={actual_sha256}, matches_pin={plan_matched}"));
        }
    }

    // 3. Verify `KILL-FQ-BYREF` fallback `SeamMode::Copied` provenance variants validate and reject empty/zero provenance.
    let copied_ok = CopiedProvenance::CopiedFrom { sibling_rev: "fq-rev-0001".to_owned(), row: "AGG-57".to_owned() };
    let fc_ok = CopiedProvenance::FcSourced { source: "supplier-submittal-01".to_owned(), receipt: hash_bytes(b"rec-1") };
    let copied_bad = CopiedProvenance::CopiedFrom { sibling_rev: String::new(), row: "AGG-57".to_owned() };
    let fc_bad = CopiedProvenance::FcSourced { source: "submittal".to_owned(), receipt: fconc_core::blake3::ContentHash([0; 32]) };
    let mode_ok = matches!(SeamMode::Copied(copied_ok.clone()), SeamMode::Copied(_))
        && copied_ok.validate().is_ok()
        && fc_ok.validate().is_ok()
        && copied_bad.validate().is_err_and(|e| e.refusal.map(|c| c.number()) == Some(560))
        && fc_bad.validate().is_err_and(|e| e.refusal.map(|c| c.number()) == Some(560));
    if !mode_ok {
        run.violations.push(violation(SCHEMA_DRIFT_FAIL, "SeamMode::Copied provenance validation failed".to_owned()));
    }
    run.step("seam-mode-copied", format!("CopiedFrom and FcSourced provenance checks ok={mode_ok}"));

    run.arith.push((
        "fq_schema".to_owned(),
        format!(
            "objects: {}, compiled fields: {total_fields}, field drifts: {field_drifts}, deferred M1 sibling fields: {}, plan block pin match: {plan_matched}, SeamMode::Copied ok: {mode_ok}; violations: {}; pass rule: 0 schema copy drifts (warn exit 4 on sibling plan move)",
            FQ_SCHEMA_COPY.len(),
            pin.deferred_count,
            run.violations.len()
        ),
    ));
    Ok(run)
}
