//! Records the compiler that actually built this crate, for `det::ToolchainPin::current()`.
//!
//! It runs `$RUSTC -vV` (Cargo sets `RUSTC` and `TARGET` for build scripts) and exports the release line, the
//! commit date and the target triple. Nothing is guessed: if `rustc -vV` cannot be read the build fails.

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RUSTC");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let out = Command::new(&rustc)
        .arg("-vV")
        .output()
        .unwrap_or_else(|e| panic!("fconc-core build: cannot run `{rustc} -vV`: {e}"));
    assert!(out.status.success(), "fconc-core build: `{rustc} -vV` failed");
    let text = String::from_utf8(out.stdout).expect("fconc-core build: rustc -vV is not UTF-8");
    let field = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key).map(|v| v.trim().to_owned()))
            .unwrap_or_else(|| panic!("fconc-core build: `{key}` missing from rustc -vV"))
    };
    let release = field("release:");
    let commit_date = field("commit-date:");
    let target = std::env::var("TARGET").expect("fconc-core build: TARGET unset");
    println!("cargo:rustc-env=FCONC_RUSTC_RELEASE={release}");
    println!("cargo:rustc-env=FCONC_RUSTC_COMMIT_DATE={commit_date}");
    println!("cargo:rustc-env=FCONC_TARGET={target}");
}
