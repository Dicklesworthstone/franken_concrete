//! GATE-CAPSULE-01 (plan §36.5; IR-22): `check-capsule`, the reproduction half. Every script in the recompute set
//! of `planning/integrate/gpr/scripts/RUN_INDEX.md` is re-run under `python3 -I -S`. A missing script, a failed run
//! or a changed output fails the gate.
//!
//! **Registered tolerance.** Some scripts print a float's full repr, and its last bit depends on the host's libm:
//! glibc and Apple libm differ in `erf` and `exp`. So each row pins two digests (sha256 of stdout, first 16 hex
//! digits): the reference host's exact digest, and the digest of stdout with every decimal float rewritten at
//! [`SIG_DIGITS`] significant digits ([`canonical`]). The second must match; the first is reported.
//!
//! The other half, a ledger listing each old conclusion as changed, survived or unsupported, does not exist yet,
//! and neither does `registries/capsule/` (FMT-CAPSULE-1). The gate's record says so.

use super::lifts::hex;
use super::sha256::sha256;
use super::{CheckRun, violation};

const MISSING: (&str, &str, i32) = ("GATE-CAPSULE-01", "ScriptMissing", 8);
const FAILED: (&str, &str, i32) = ("GATE-CAPSULE-01", "ScriptFailed", 8);
const CHANGED: (&str, &str, i32) = ("GATE-CAPSULE-01", "OutputChanged", 8);

/// Where the run index and the scripts live, relative to the checkout.
pub const SCRIPTS: &str = "planning/integrate/gpr/scripts";

/// The significant digits a float in a script's stdout is compared at.
pub const SIG_DIGITS: usize = 12;

/// A recompute-set row: the script under [`SCRIPTS`], its exact stdout digest on the reference host, and the
/// digest of its [`canonical`] stdout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pinned {
    /// Path under [`SCRIPTS`].
    pub script: String,
    /// The reference host's exact digest (reported, not required).
    pub exact: String,
    /// The digest at [`SIG_DIGITS`] significant digits (required).
    pub twelve: String,
}

fn digest16(bytes: &[u8]) -> String {
    hex(&sha256(bytes))[..16].to_owned()
}

fn hex16(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The rows of the run index's "Recompute set" table: the first backticked cell is the script, the last two its
/// exact and 12-digit digests.
///
/// # Errors
/// No "## Recompute set" section, a row without a script and two 16-hex-digit digests, or no rows at all.
pub fn recompute_set(index: &str) -> Result<Vec<Pinned>, String> {
    let start = index.find("\n## Recompute set").ok_or("RUN_INDEX.md: no \"## Recompute set\" section")?;
    let section = &index[start + 1..];
    let section = section[3..].find("\n## ").map_or(section, |e| &section[..e + 3]);
    let mut rows = Vec::new();
    for line in section.lines().filter(|l| l.starts_with("| `")) {
        let ticks: Vec<&str> = line.split('`').skip(1).step_by(2).collect();
        match ticks.as_slice() {
            [script, .., exact, twelve] if hex16(exact) && hex16(twelve) => rows.push(Pinned {
                script: (*script).to_owned(),
                exact: exact.to_ascii_lowercase(),
                twelve: twelve.to_ascii_lowercase(),
            }),
            _ => return Err(format!("RUN_INDEX.md: row {line:?} has no script and two 16-hex-digit digests")),
        }
    }
    if rows.is_empty() {
        return Err("RUN_INDEX.md: the recompute set has no rows".to_owned());
    }
    Ok(rows)
}

/// `stdout` with every decimal float token (digits, then `.digits` and/or an exponent) rewritten as `{:.11e}`, which
/// is correctly rounded on every host. A digit run that follows a letter, digit, `.` or `_` is left alone, and so are
/// integers and non-finite values.
#[must_use]
pub fn canonical(stdout: &[u8]) -> Vec<u8> {
    let b = stdout;
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let blocked = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'.' || b[i - 1] == b'_');
        if !b[i].is_ascii_digit() || blocked {
            out.push(b[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        let mut float = false;
        if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            float = true;
        }
        if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
            let mut j = i + 1;
            if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
                j += 1;
            }
            if j < b.len() && b[j].is_ascii_digit() {
                while j < b.len() && b[j].is_ascii_digit() {
                    j += 1;
                }
                i = j;
                float = true;
            }
        }
        let tok = &b[start..i];
        let value = std::str::from_utf8(tok).ok().and_then(|t| t.parse::<f64>().ok()).filter(|v| float && v.is_finite());
        match value {
            Some(v) => out.extend_from_slice(format!("{v:.prec$e}", prec = SIG_DIGITS - 1).as_bytes()),
            None => out.extend_from_slice(tok),
        }
    }
    out
}

/// What one script run gave: `None` when the script is not in the checkout, `Some(Err)` when it could not run or
/// exited non-zero, `Some(Ok(stdout))` otherwise.
pub type Outcome = Option<Result<Vec<u8>, String>>;

/// GATE-CAPSULE-01's reproduction half over the run index and a runner that executes one script by its path under
/// [`SCRIPTS`]. `python` names the interpreter for the arithmetic line.
///
/// # Errors
/// The run index does not parse.
pub fn check_capsule(index: &str, python: &str, mut run: impl FnMut(&str) -> Outcome) -> Result<CheckRun, String> {
    let set = recompute_set(index)?;
    let mut out = CheckRun::default();
    let (mut same, mut exact) = (0, 0);
    for p in &set {
        match run(&p.script) {
            None => out
                .violations
                .push(violation(MISSING, format!("{SCRIPTS}/{} is listed but not in the checkout", p.script))),
            Some(Err(e)) => out.violations.push(violation(FAILED, format!("{}: {e}", p.script))),
            Some(Ok(stdout)) => {
                let (got, got12) = (digest16(&stdout), digest16(&canonical(&stdout)));
                if got12 == p.twelve {
                    same += 1;
                } else {
                    out.violations.push(violation(
                        CHANGED,
                        format!("{}: digest at {SIG_DIGITS} significant digits {got12}, pinned {}", p.script, p.twelve),
                    ));
                }
                if got == p.exact {
                    exact += 1;
                }
                out.step(&p.script, format!("{} stdout bytes; exact {got}, at {SIG_DIGITS} digits {got12}", stdout.len()));
            }
        }
    }
    out.arith.push((
        "reproduce".to_owned(),
        format!(
            "{same} of {} recompute-set scripts in {SCRIPTS}/RUN_INDEX.md reproduce their pinned stdout digest at {SIG_DIGITS} significant digits under {python} -I -S ({exact} also match the reference host's exact digest); pass rule: all",
            set.len()
        ),
    ));
    out.arith.push((
        "not built".to_owned(),
        "the ledger listing each old conclusion as changed, survived or unsupported does not exist, so unlisted conclusions are not checked; registries/capsule/ (FMT-CAPSULE-1) is not built".to_owned(),
    ));
    Ok(out)
}

/// Runs `python3 -I -S <root>/<SCRIPTS>/<script>` from `root` and returns its outcome.
#[must_use]
pub fn run_script(root: &std::path::Path, script: &str) -> Outcome {
    let path = root.join(SCRIPTS).join(script);
    if !path.is_file() {
        return None;
    }
    let out = match std::process::Command::new("python3").args(["-I", "-S"]).arg(&path).current_dir(root).output() {
        Ok(o) => o,
        Err(e) => return Some(Err(format!("python3 could not start: {e}"))),
    };
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Some(Err(format!("exited {}: {}", out.status, err.lines().last().unwrap_or(""))));
    }
    Some(Ok(out.stdout))
}

/// The interpreter's version, as `python3 X.Y.Z`, or `python3 (version unknown)`.
#[must_use]
pub fn python_version() -> String {
    std::process::Command::new("python3")
        .args(["-I", "-S", "-c", "import sys; print(sys.version.split()[0])"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map_or_else(|| "python3 (version unknown)".to_owned(), |o| format!("python3 {}", String::from_utf8_lossy(&o.stdout).trim()))
}
