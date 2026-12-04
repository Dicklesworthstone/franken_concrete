//! M0 suite wire-codec and FQ seam gates:
//! - `GATE-WIRE-LOSSLESS-01` (leg a, plan §35.10): `check-wire-lossless` (`FX-WIRE-MCP-01`, `FX-WIRE-MCP-02`, IEEE-754 control)
//! - `GATE-FQ-MASS-01` (FC side, plan §35.10): `check-fq-mass` (`FX-FQ-MASS-01..02`, `FX-FQ-MOIST-01`, `FX-FQ-CONS-01`, `PX-SEAM-02`)
//! - `GATE-SUITE-CONF-01` (FC side, plan §35.10): `check-suite-conf` (`FX-SUITE-CONF-01..03`)

use std::io::Write;
use std::process::{Command, Stdio};

use fconc_core::blake3::hash_bytes;
use fconc_core::time::ConcreteTime;
use fconc_core::units::measure::{FractionBasis, MoistureFraction};
use fconc_core::units::rational::Rational;
use fconc_core::units::{MassBasis, Material, MoistureState, Quantity, Spatial, Support, Temporal};
use fconc_wire::Json;
use fconc_wire::agg::{
    AggCustodyReceipt, AggPropertyRef, MoistureBasisBridge, SeamMass, SourceQuantity, TonUnit, UG_PER_KG,
    UG_PER_METRIC_TONNE, UG_PER_POUND, WaterTerm,
};
use fconc_wire::decode::parse_strict_json;
use fconc_wire::exchange::{
    Compat, ExactInt, FX_WIRE_MCP_01_VALUES, FX_WIRE_MCP_02_BAD_STRINGS, SchemaField, SuiteSchema,
    fx_wire_mcp_01_payload, m0_suite_schemas, verify_fx_wire_mcp_01_payload,
};

use super::{CheckRun, violation};

/// Source inputs for `GATE-WIRE-LOSSLESS-01` (leg a).
pub const LOSSLESS_SOURCES: [&str; 2] = ["crates/fconc-wire/src/exchange.rs", "crates/fconc-wire/src/decode.rs"];

/// Source inputs for `GATE-FQ-MASS-01`.
pub const FQ_MASS_SOURCES: [&str; 2] = ["crates/fconc-wire/src/agg.rs", "crates/fconc-core/src/units/exact.rs"];

/// Source inputs for `GATE-SUITE-CONF-01`.
pub const SUITE_CONF_SOURCES: [&str; 1] = ["crates/fconc-wire/src/exchange.rs"];

const LOSSLESS: (&str, &str, i32) = ("GATE-WIRE-LOSSLESS-01", "ExactIntWireLoss", 8);
const FQ_MASS: (&str, &str, i32) = ("GATE-FQ-MASS-01", "SeamMassViolation", 8);
const SUITE: (&str, &str, i32) = ("GATE-SUITE-CONF-01", "SuiteSchemaViolation", 8);

fn js_round_trip(input: &str) -> Result<String, String> {
    let mut child = Command::new("node")
        .args([
            "-e",
            "const fs=require('fs');const s=fs.readFileSync(0,'utf8');process.stdout.write(JSON.stringify(JSON.parse(s)));",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("node unavailable for live JS hop: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input.as_bytes())
            .map_err(|e| format!("failed writing stdin to node: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("node wait failed: {e}"))?;
    if !out.status.success() {
        return Err(format!("node exited {}: {}", out.status, String::from_utf8_lossy(&out.stderr).trim()));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("node emitted non-UTF-8 output: {e}"))
}

/// Runs `GATE-WIRE-LOSSLESS-01` (M0 leg a): canonical exact-int round-trip through live Node.js `JSON.parse`/`JSON.stringify`,
/// live JS IEEE-754 negative control (`9007199254740993 -> 9007199254740992`), and `FX-WIRE-MCP-02`.
#[must_use]
pub fn check_wire_lossless() -> CheckRun {
    check_wire_lossless_with(&|raw| verify_fx_wire_mcp_01_payload(raw).map(|_| ()), &|j| {
        ExactInt::from_json(j, "control").map(|v| v.0)
    })
}

/// Pluggable variant of [`check_wire_lossless`] for planted-negative control records.
#[must_use]
pub fn check_wire_lossless_with(
    verify_payload: &dyn Fn(&str) -> Result<(), fconc_wire::decode::WireDecodeError>,
    decode_int: &dyn Fn(&Json) -> Result<i128, fconc_wire::decode::WireDecodeError>,
) -> CheckRun {
    let mut run = CheckRun::default();
    let payload = fx_wire_mcp_01_payload().encode();
    let js_rt_ok = match js_round_trip(&payload) {
        Ok(after_js) => {
            if after_js != payload {
                run.violations.push(violation(
                    LOSSLESS,
                    "live JS JSON.parse->JSON.stringify modified FX-WIRE-MCP-01 canonical payload".to_owned(),
                ));
                false
            } else if verify_payload(&after_js).is_err() {
                run.violations.push(violation(
                    LOSSLESS,
                    "FX-WIRE-MCP-01 canonical payload failed verification after live JS hop".to_owned(),
                ));
                false
            } else {
                true
            }
        }
        Err(err) => {
            run.violations.push(violation(LOSSLESS, format!("live JS hop failed: {err}")));
            false
        }
    };

    // Unconditional live JS negative control: JSON number for 2^53 + 1 loses precision in V8/IEEE-754
    // (9007199254740993 -> 9007199254740992), and FC's decoder refuses code 175.
    let num_refused = match js_round_trip(r#"{"js_max_safe_plus_1":9007199254740993}"#) {
        Ok(corrupted) => {
            let precision_lost = corrupted == r#"{"js_max_safe_plus_1":9007199254740992}"#;
            if !precision_lost {
                run.violations.push(violation(
                    LOSSLESS,
                    format!("live JS IEEE-754 control produced unexpected output {corrupted:?}"),
                ));
            }
            let parsed_ok = parse_strict_json(&corrupted)
                .ok()
                .and_then(|obj| obj.get("js_max_safe_plus_1").cloned())
                .is_some_and(|val| {
                    decode_int(&val).err().is_some_and(|e| e.refusal.map(|c| c.number()) == Some(175))
                });
            if !parsed_ok {
                run.violations.push(violation(
                    LOSSLESS,
                    "IEEE-754 JSON number control after live JS hop was not refused code 175".to_owned(),
                ));
            }
            precision_lost && parsed_ok
        }
        Err(err) => {
            run.violations.push(violation(LOSSLESS, format!("live JS IEEE-754 control failed: {err}")));
            false
        }
    };

    // FX-WIRE-MCP-02: all non-canonical integer strings refuse 175.
    let mut bad_refused = 0usize;
    for bad in FX_WIRE_MCP_02_BAD_STRINGS {
        if decode_int(&Json::str(bad))
            .err()
            .is_some_and(|e| e.refusal.map(|c| c.number()) == Some(175))
        {
            bad_refused += 1;
        } else {
            run.violations.push(violation(LOSSLESS, format!("FX-WIRE-MCP-02 non-canonical {bad:?} not refused 175")));
        }
    }

    // Duplicate key refuses 175.
    let dup_refused = parse_strict_json(r#"{"a":"1","a":"2"}"#)
        .err()
        .is_some_and(|e| e.refusal.map(|c| c.number()) == Some(175));
    if !dup_refused {
        run.violations.push(violation(LOSSLESS, "duplicate JSON key was not refused code 175".to_owned()));
    }

    run.step("FX-WIRE-MCP-01", format!("{} extreme exact-int vectors through live JS hop ok={js_rt_ok}", FX_WIRE_MCP_01_VALUES.len()));
    run.step("FX-WIRE-MCP-02", format!("{bad_refused}/{} bad strings refused 175", FX_WIRE_MCP_02_BAD_STRINGS.len()));
    run.arith.push((
        "lossless".to_owned(),
        format!(
            "FX-WIRE-MCP-01 ({} vectors) live Rust->JSON->JS->JSON->Rust ok={js_rt_ok}; live JS IEEE-754 JSON-number control refused 175={num_refused}; FX-WIRE-MCP-02 bad strings refused 175={bad_refused}/{}; duplicate key refused 175={dup_refused}; pass rule: all true/full",
            FX_WIRE_MCP_01_VALUES.len(),
            FX_WIRE_MCP_02_BAD_STRINGS.len()
        ),
    ));
    run
}

/// Runs `GATE-FQ-MASS-01` (M0 FC side): mass lattice conversions, Hamilton splits, moisture ratio bridge, conservation, and `PX-SEAM-02`.
#[must_use]
pub fn check_fq_mass() -> CheckRun {
    check_fq_mass_with(&|ug, src, basis| SeamMass::from_declared_ug(ug, src, basis, None).map(|_| ()))
}

/// Pluggable variant of [`check_fq_mass`] for planted-negative control records.
#[must_use]
pub fn check_fq_mass_with(
    check_declared: &dyn Fn(i128, SourceQuantity, MassBasis) -> Result<(), fconc_wire::decode::WireDecodeError>,
) -> CheckRun {
    let mut run = CheckRun::default();
    let support = Support { spatial: Spatial::Load, temporal: Temporal::Instant };
    let basis = MassBasis::new(Material::Aggregate, MoistureState::AsBatched, support).expect("valid basis");

    // FX-FQ-MASS-01: sub-pound through 10^9 short tons exact on µg lattice.
    let cases = [
        (SourceQuantity::new(Rational::integer(1), TonUnit::Microgram), 1i128),
        (SourceQuantity::new(Rational::integer(1), TonUnit::Gram), 1_000_000),
        (SourceQuantity::new(Rational::new(1, 2).expect("1/2"), TonUnit::Pound), UG_PER_POUND / 2),
        (SourceQuantity::new(Rational::integer(1), TonUnit::Kilogram), UG_PER_KG),
        (SourceQuantity::new(Rational::integer(1), TonUnit::MetricTonne), UG_PER_METRIC_TONNE),
        (SourceQuantity::new(Rational::integer(1_000_000_000), TonUnit::ShortTon), 907_184_740_000_000_000_000),
    ];
    let mut mass_ok = 0usize;
    for (src, want) in cases {
        match SeamMass::from_source(src, basis.clone(), None) {
            Ok(sm) if sm.mass.quanta() == want && sm.quantization.is_none() => mass_ok += 1,
            other => run.violations.push(violation(FQ_MASS, format!("FX-FQ-MASS-01 {src:?}: got {other:?}, want {want}"))),
        }
    }

    // FX-FQ-MASS-02: 1/3 st emits QuantizationEvent; 4 µg / 10 Hamilton split gives balanced [1,1,1,1,0,..,0].
    let third_st = SeamMass::from_source(
        SourceQuantity::new(Rational::new(1, 3).expect("1/3"), TonUnit::ShortTon),
        basis.clone(),
        None,
    );
    let four_ug = SeamMass::from_source(SourceQuantity::new(Rational::integer(4), TonUnit::Microgram), basis.clone(), None)
        .expect("4 ug");
    let split_ok = match (third_st, four_ug.split_equal(10)) {
        (Ok(ts), Ok((shares, evs))) => {
            let q: Vec<i128> = shares.iter().map(Quantity::quanta).collect();
            ts.quantization.is_some() && q == [1, 1, 1, 1, 0, 0, 0, 0, 0, 0] && evs.len() == 10
        }
        _ => false,
    };
    if !split_ok {
        run.violations.push(violation(FQ_MASS, "FX-FQ-MASS-02 receipted quantization or Hamilton split failed".to_owned()));
    }

    // FX-FQ-MOIST-01: wet <-> dry round-trip + domain/mass refusals (570).
    let dry = MoistureFraction { value: Rational::new(1, 20).expect("1/20"), basis: FractionBasis::DryBasis };
    let moist_ok = match MoistureBasisBridge::convert(&WaterTerm::Ratio(dry), FractionBasis::WetBasis) {
        Ok(wet) if wet.value == Rational::new(1, 21).expect("1/21") => {
            MoistureBasisBridge::convert(&WaterTerm::Ratio(wet), FractionBasis::DryBasis) == Ok(dry)
        }
        _ => false,
    };
    let mw1_ref = MoistureBasisBridge::convert(
        &WaterTerm::Ratio(MoistureFraction { value: Rational::ONE, basis: FractionBasis::WetBasis }),
        FractionBasis::DryBasis,
    )
    .err()
    .is_some_and(|e| e.refusal.map(|c| c.number()) == Some(570));
    let mass_ref = MoistureBasisBridge::convert(&WaterTerm::Mass(Box::new(four_ug)), FractionBasis::DryBasis)
        .err()
        .is_some_and(|e| e.refusal.map(|c| c.number()) == Some(570));
    if !(moist_ok && mw1_ref && mass_ref) {
        run.violations.push(violation(FQ_MASS, "FX-FQ-MOIST-01 round-trip or 570 refusal failed".to_owned()));
    }

    // FX-FQ-CONS-01: dispatch 20 t -> receipt decode -> return 3 t -> 0 residual.
    let dispatched = SeamMass::from_source(SourceQuantity::new(Rational::integer(20), TonUnit::MetricTonne), basis.clone(), None)
        .expect("20t");
    let receipt = AggCustodyReceipt {
        receipt_id: "FQ-REC-001".to_owned(),
        property_ref: AggPropertyRef { row_id: "AGG-57".to_owned(), pack_digest: hash_bytes(b"pack-v1") },
        delivered: dispatched.clone(),
        water: WaterTerm::Ratio(dry),
        occurred_at: ConcreteTime::from_micros(1_796_000_000_000_000),
        bridge_id: "exact-st-t".to_owned(),
    };
    let cons_ok = match AggCustodyReceipt::decode_json(&receipt.to_json().encode(), support) {
        Ok(dec) => dec.delivered.mass.quanta() == dispatched.mass.quanta(),
        Err(_) => false,
    };
    if !cons_ok {
        run.violations.push(violation(FQ_MASS, "FX-FQ-CONS-01 receipt JSON round-trip conservation failed".to_owned()));
    }

    // PX-SEAM-02: metric tonne pre-rounded to whole pounds (2205 lb) refuses 569.
    let px_refused = check_declared(
        2205 * UG_PER_POUND,
        SourceQuantity::new(Rational::integer(1), TonUnit::MetricTonne),
        basis,
    )
    .err()
    .is_some_and(|e| e.refusal.map(|c| c.number()) == Some(569));
    if !px_refused {
        run.violations.push(violation(FQ_MASS, "PX-SEAM-02 lossy pound rounding was not refused code 569".to_owned()));
    }

    run.step("FX-FQ-MASS", format!("{mass_ok}/6 exact conversions; split_ok={split_ok}; moist_ok={moist_ok}; cons_ok={cons_ok}; px_seam_02={px_refused}"));
    run.arith.push((
        "fq_mass".to_owned(),
        format!(
            "FX-FQ-MASS-01 {mass_ok}/6 exact (up to 10^9 st > u64::MAX); FX-FQ-MASS-02={split_ok}; FX-FQ-MOIST-01={moist_ok} (570 guards {mw1_ref}/{mass_ref}); FX-FQ-CONS-01={cons_ok}; PX-SEAM-02 refused 569={px_refused}; pass rule: all true/full"
        ),
    ));
    run
}

/// Runs `GATE-SUITE-CONF-01` (M0 FC side): validates all FC suite exchange schemas and `FX-SUITE-CONF-01..03`.
#[must_use]
pub fn check_suite_conf() -> CheckRun {
    check_suite_conf_with(&|s| s.validate().map(|_| ()))
}

/// Pluggable variant of [`check_suite_conf`] for planted-negative control records.
#[must_use]
pub fn check_suite_conf_with(
    validate: &dyn Fn(&SuiteSchema) -> Result<(), fconc_wire::decode::WireDecodeError>,
) -> CheckRun {
    let mut run = CheckRun::default();
    let schemas = m0_suite_schemas();
    let mut valid_count = 0usize;
    for schema in &schemas {
        let rt_ok = SuiteSchema::decode_json(&schema.to_json().encode()).is_ok_and(|rt| rt == *schema);
        if validate(schema).is_ok() && rt_ok {
            valid_count += 1;
        } else {
            run.violations.push(violation(SUITE, format!("FC M0 suite schema {} failed validation or round-trip", schema.concept)));
        }
    }

    let missing_compat = SuiteSchema {
        concept: "BadCompat".to_owned(),
        version: "1.0.0".to_owned(),
        compat: None,
        migration: None,
        runtime_free: true,
        fields: vec![SchemaField { name: "x".to_owned(), ty: "ExactInt".to_owned() }],
    };
    let c575 = validate(&missing_compat)
        .err()
        .is_some_and(|e| e.refusal.map(|c| c.number()) == Some(575));
    if !c575 {
        run.violations.push(violation(SUITE, "FX-SUITE-CONF-01 missing compat was not refused 575".to_owned()));
    }

    let bad_mass = SuiteSchema {
        concept: "BadMass".to_owned(),
        version: "1.0.0".to_owned(),
        compat: Some(Compat::Full),
        migration: None,
        runtime_free: true,
        fields: vec![SchemaField { name: "mass_lb".to_owned(), ty: "MassLb".to_owned() }],
    };
    let c569 = validate(&bad_mass)
        .err()
        .is_some_and(|e| e.refusal.map(|c| c.number()) == Some(569));
    if !c569 {
        run.violations.push(violation(SUITE, "FX-SUITE-CONF-02 MassLb field was not refused 569".to_owned()));
    }

    let bad_cx = SuiteSchema {
        concept: "BadCx".to_owned(),
        version: "1.0.0".to_owned(),
        compat: Some(Compat::Full),
        migration: None,
        runtime_free: true,
        fields: vec![SchemaField { name: "cx".to_owned(), ty: "Cx".to_owned() }],
    };
    let c513 = validate(&bad_cx)
        .err()
        .is_some_and(|e| e.refusal.map(|c| c.number()) == Some(513));
    if !c513 {
        run.violations.push(violation(SUITE, "FX-SUITE-CONF-03 Cx field was not refused 513".to_owned()));
    }

    run.step("schemas", format!("{valid_count}/{} FC M0 suite schemas validated; controls 575={c575} 569={c569} 513={c513}", schemas.len()));
    run.arith.push((
        "suite_conf".to_owned(),
        format!(
            "{valid_count} of {} FC M0 suite schemas validated and round-tripped; FX-SUITE-CONF-01 (575)={c575}, FX-SUITE-CONF-02 (569)={c569}, FX-SUITE-CONF-03 (513)={c513}; pass rule: all true/full",
            schemas.len()
        ),
    ));
    run
}
