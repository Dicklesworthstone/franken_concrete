//! `INT-AS-001` (plan §30.11, `ADR-SUB-01..06`, `INV-SUB-3`, `INV-SUB-4`): `check-runtime-ids`.
//!
//! Verifies across every target registered in `registries/closure.toml` that:
//! - `asupersync` resolves to exactly one crates.io registry package identity pinned to `0.7.0`
//!   (refuses `FCONC-REF-510` on wrong pin or duplicate identity and `FCONC-REF-511` on non-registry source);
//! - zero forbidden features (`slim-runtime-profile`, `sqlite`, `kafka`, `nightly-outcome-try`) are
//!   resolved on `asupersync` (refuses `FCONC-REF-512`);
//! - `fconc-runtime` is the sole workspace crate directly depending on `asupersync` (`INV-SUB-3`) and
//!   no `fconc-*` non-test source outside `crates/fconc-runtime/src/` imports `asupersync` or exposes
//!   `Cx` in type signatures (`INV-SUB-4`, refuses `FCONC-REF-513`);
//! - the reached non-test call-site census confirms that `fconc doctor`, in `crates/fconc-cli/src/app/doctor.rs`,
//!   invokes `fconc_runtime::doctor_probe()` (`ADR-SUB-06`, refuses `FCONC-REF-520`).

use crate::closure_gate::parse_metadata;
use crate::qty_gate::production_lines;

use super::{CheckRun, violation};

/// The file of `fconc doctor`, which has to ask the runtime.
pub const DOCTOR: &str = "crates/fconc-cli/src/app/doctor.rs";
/// Canonical crates.io registry source string in `cargo metadata`.
pub const CRATES_IO_SOURCE: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// Required pinned `asupersync` version (`ADR-SUB-01`).
pub const REQUIRED_VERSION: &str = "0.7.0";

/// Features forbidden on `asupersync` in production/test closures (`ADR-SUB-03`).
pub const BANNED_FEATURES: [&str; 4] = [
    "slim-runtime-profile",
    "sqlite",
    "kafka",
    "nightly-outcome-try",
];

const PIN_OR_DUP: (&str, &str, i32) = ("FCONC-REF-510", "AsupersyncIdentityOrPin", 8);
const SOURCE: (&str, &str, i32) = ("FCONC-REF-511", "NonRegistryAsupersyncSource", 8);
const FEAT: (&str, &str, i32) = ("FCONC-REF-512", "BannedAsupersyncFeature", 8);
const CONFINE: (&str, &str, i32) = ("FCONC-REF-513", "CxOutsideRuntime", 8);
const CENSUS: (&str, &str, i32) = ("FCONC-REF-520", "UnreachedRuntimeCallSite", 8);

fn strip_string_literals(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_str = false;
    let mut escaped = false;
    for ch in line.chars() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
            out.push(' ');
        } else if ch == '"' {
            in_str = true;
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

fn leaks_runtime_or_cx(line: &str) -> Option<&'static str> {
    let code = strip_string_literals(line);
    if code.contains("asupersync::") || code.contains("use asupersync") || code.contains("extern crate asupersync") {
        return Some("asupersync import/path outside fconc-runtime");
    }
    if code
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|tok| tok == "Cx")
    {
        return Some("Cx identifier outside fconc-runtime");
    }
    None
}

/// Runs `INT-AS-001` over `(triple, cargo metadata json)` documents and `(repo_rel_path, source_text)` files.
///
/// # Errors
/// Returns an error if a metadata document cannot be parsed.
pub fn check_runtime_ids(metadata: &[(String, String)], files: &[(String, String)]) -> Result<CheckRun, String> {
    let mut run = CheckRun::default();
    let mut target_ok = 0usize;
    let mut max_identities = 0usize;
    let mut banned_hits = 0usize;

    for (triple, json) in metadata {
        let md = parse_metadata(json)?;
        let pkgs = md.packages_named("asupersync");
        max_identities = max_identities.max(pkgs.len());
        if pkgs.is_empty() {
            run.violations.push(violation(PIN_OR_DUP, format!("{triple}: asupersync {REQUIRED_VERSION} absent from cargo metadata")));
        } else if pkgs.len() > 1 {
            let desc: Vec<String> = pkgs.iter().map(|(_, v, s, _)| format!("{v} ({s})")).collect();
            run.violations.push(violation(
                PIN_OR_DUP,
                format!("{triple}: expected 1 asupersync identity, found {}: {}", pkgs.len(), desc.join("; ")),
            ));
        }
        let mut this_ok = pkgs.len() == 1;
        for (id, version, source, features) in &pkgs {
            if version != REQUIRED_VERSION {
                this_ok = false;
                run.violations.push(violation(
                    PIN_OR_DUP,
                    format!("{triple}: asupersync version {version:?} != required {REQUIRED_VERSION:?}"),
                ));
            }
            if source != CRATES_IO_SOURCE {
                this_ok = false;
                run.violations.push(violation(
                    SOURCE,
                    format!("{triple}: asupersync source {source:?} is not crates.io registry ({CRATES_IO_SOURCE})"),
                ));
            }
            for f in features.iter().filter(|f| BANNED_FEATURES.contains(&f.as_str())) {
                this_ok = false;
                banned_hits += 1;
                run.violations.push(violation(FEAT, format!("{triple}: asupersync resolves banned feature {f:?}")));
            }
            let deps = md.workspace_dependents_of(id);
            if !deps.iter().any(|d| d == "fconc-runtime") {
                this_ok = false;
                run.violations.push(violation(
                    CONFINE,
                    format!("{triple}: fconc-runtime does not depend directly on asupersync"),
                ));
            }
            for dep in deps.iter().filter(|d| d.as_str() != "fconc-runtime") {
                this_ok = false;
                run.violations.push(violation(
                    CONFINE,
                    format!("{triple}: workspace crate {dep} depends directly on asupersync (only fconc-runtime allowed)"),
                ));
            }
        }
        if this_ok {
            target_ok += 1;
        }
        run.step(&format!("target {triple}"), format!("{} asupersync id(s)", pkgs.len()));
    }

    let mut scanned = 0usize;
    let mut leaks = 0usize;
    let mut doctor_call_sites = 0usize;
    for (path, text) in files.iter().filter(|(p, _)| p.starts_with("crates/fconc-") && p.contains("/src/")) {
        scanned += 1;
        let in_runtime = path.starts_with("crates/fconc-runtime/src/");
        for (line_no, line) in production_lines(text) {
            if !in_runtime
                && let Some(reason) = leaks_runtime_or_cx(line)
            {
                leaks += 1;
                run.violations.push(violation(CONFINE, format!("{path}:{line_no}: {reason}")));
            }
            if path == DOCTOR
                && strip_string_literals(line).contains("fconc_runtime::doctor_probe(")
            {
                doctor_call_sites += 1;
            }
        }
    }
    if doctor_call_sites == 0 {
        run.violations.push(violation(
            CENSUS,
            format!("{DOCTOR} does not call fconc_runtime::doctor_probe() (ADR-SUB-06)"),
        ));
    }

    run.step("confinement", format!("{scanned} fconc-* src files scanned, {leaks} leak(s)"));
    run.step("call-site census", format!("{doctor_call_sites} reached doctor_probe() site(s)"));
    run.arith.push((
        "identities".to_owned(),
        format!(
            "{target_ok} of {} registered targets resolve exactly 1 crates.io asupersync ={REQUIRED_VERSION} (max ids {max_identities}, banned features {banned_hits}); pass rule: all targets, 1 id, 0 banned",
            metadata.len()
        ),
    ));
    run.arith.push((
        "confinement".to_owned(),
        format!(
            "{leaks} asupersync/Cx leaks across {scanned} non-runtime fconc-* production sources; reached fconc_runtime::doctor_probe() sites: {doctor_call_sites}; pass rule: 0 leaks and >= 1 site"
        ),
    ));
    Ok(run)
}
