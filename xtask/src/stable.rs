//! GATE-MAIN-STABLE-01 (plan §30.11, P5A): main builds on stable Rust 1.95.0, and no `fconc-*` crate enables a
//! feature gate (FCONC-REF-515).
//!
//! Three checks, each a pure function of what it is given:
//! - `rust-toolchain.toml` pins `channel = "1.95.0"` exactly (plan P-5; ADR-SUB-02);
//! - the compiler that built `fconc-core`, as its `ToolchainPin` records it, is stable 1.95.0;
//! - no inner attribute in an `fconc-*` crate's sources enables a feature, whether as `#![feature(…)]` or inside a
//!   `#![cfg_attr(…, feature(…))]`.

use super::toml::{self, Value, get};
use super::{CheckRun, violation};
use fconc_core::det::{ToolchainChannel, ToolchainPin};

/// The pinned toolchain (plan P-5).
pub const PINNED: &str = "1.95.0";

const FEATURE_GATE: (&str, &str, i32) = ("FCONC-REF-515", "FeatureGateInFconc", 8);
const UNPINNED: (&str, &str, i32) = ("GATE-MAIN-STABLE-01", "ToolchainNotPinned", 8);
const WRONG: (&str, &str, i32) = ("GATE-MAIN-STABLE-01", "BuiltOffPin", 8);

/// The inner attributes in `text` that enable a feature, as `(line number, line)`. An inner attribute is a line that
/// starts with `#!` after indentation; one that names `feature(` once whitespace is removed enables a feature.
#[must_use]
pub fn feature_attributes(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| l.trim_start().starts_with("#!"))
        .filter(|(_, l)| l.chars().filter(|c| !c.is_whitespace()).collect::<String>().contains("feature("))
        .map(|(i, l)| (i + 1, l.trim().to_owned()))
        .collect()
}

/// GATE-MAIN-STABLE-01 over `rust-toolchain.toml`, the compiling toolchain and `(path, text)` source files of
/// `fconc-*` crates.
///
/// # Errors
/// A `rust-toolchain.toml` outside the TOML subset.
pub fn check_stable(toolchain_toml: &str, pin: &ToolchainPin, files: &[(String, String)]) -> Result<CheckRun, String> {
    let mut run = CheckRun::default();
    // The subset reader takes `[[array]]` tables; the toolchain file's one `[toolchain]` table is read as one.
    let lines: Vec<&str> = toolchain_toml.lines().map(|l| if l.trim() == "[toolchain]" { "[[toolchain]]" } else { l }).collect();
    let doc = toml::parse(&lines.join("\n"))?;
    let channel = doc.tables.iter().find(|(t, _)| t == "toolchain").and_then(|(_, keys)| match get(keys, "channel") {
        Some(Value::Str(c)) => Some(c.clone()),
        _ => None,
    });
    match channel.as_deref() {
        Some(PINNED) => run.step("rust-toolchain.toml", format!("channel = \"{PINNED}\"")),
        other => run.violations.push(violation(UNPINNED, format!("rust-toolchain.toml pins {other:?}, not \"{PINNED}\""))),
    }
    let compiled = format!("rustc {} {} {}", pin.version, pin.channel.as_str(), pin.target);
    if pin.channel == ToolchainChannel::Stable && pin.version == PINNED {
        run.step("toolchain pin", compiled.clone());
    } else {
        run.violations.push(violation(WRONG, format!("fconc-core was built by {compiled}, not stable {PINNED}")));
    }
    let mut found = 0usize;
    for (path, text) in files {
        for (line, attr) in feature_attributes(text) {
            found += 1;
            run.violations.push(violation(FEATURE_GATE, format!("{path}:{line}: {attr}")));
        }
    }
    run.step("feature scan", format!("{} source files in fconc-* crates", files.len()));
    run.arith.push(("toolchain".to_owned(), format!("rust-toolchain.toml {}; fconc-core built by {compiled}", channel.as_deref().unwrap_or("unpinned"))));
    run.arith.push(("feature attributes".to_owned(), format!("{found} in {} fconc-* source files; pass rule: 0", files.len())));
    Ok(run)
}
