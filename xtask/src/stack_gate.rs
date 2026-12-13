//! GATE-STACK-01 (plan P2.md:1593; ADR-GUARD-02, G-STACK-1; GPR R01; IR-15):
//! 1. **Wire scan:** every `.rs` file under `crates/fconc-wire/src` is lexed; comments and string/char literals are
//!    skipped, and every enum, struct, variant, and field declaration is checked against [`BANNED`] so no `fconc-wire`
//!    type asserts compliance, acceptance, qualification, verification, adequacy, clearance, sign-off, authorization,
//!    approval, certification, or a verdict as FC's own act.
//! 2. **`SimOnly` world gate (code 401, exit 3):** [`SimOnly<SimGateState>`] serializes cleanly in `Sim` and
//!    refuses code 401 (`TypedVerdictForbidden`, exit 3) in `Shadow`, `Real`, and `Replay`.
//! 3. **`FX-DETERM-01` recorded determination rendering:** a recorded `ExternalDetermination` renders with explicit
//!    `issuer`, `scope`, `issued_by_fc = false`, and all eight `no_claim` flags verified false (`NoClaimFlags::verify`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fconc_core::blake3::hash_bytes;
use fconc_core::claim::ExecutionMode;
use fconc_core::determ::{ExternalDetermination, Issuer, Key, Scope, Verification};
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::{NoClaimFlags, SimGateState, SimOnly};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;

use super::{CheckRun, violation};

const VERDICT: (&str, &str, i32) = ("GATE-STACK-01", "VerdictTypeInWire", 8);
const EMPTY: (&str, &str, i32) = ("GATE-STACK-01", "NothingScanned", 8);
const SIM_LEAK: (&str, &str, i32) = ("GATE-STACK-01", "SimOnlyLeak", 8);
const DETERM_RENDER: (&str, &str, i32) = ("GATE-STACK-01", "DeterminationRenderViolation", 8);

/// The scanned tree.
pub const ROOT: &str = "crates/fconc-wire/src";

/// Words that state a verdict: compliance, acceptance, qualification, verification, adequacy, clearance, sign-off,
/// authorization, and approval or certification, positive or negative, and the word `verdict` itself.
pub const BANNED: [&str; 25] = [
    "compliant",
    "noncompliant",
    "compliance",
    "conforming",
    "nonconforming",
    "conformant",
    "accepted",
    "acceptable",
    "unacceptable",
    "qualified",
    "disqualified",
    "prequalified",
    "verified",
    "adequate",
    "inadequate",
    "cleared",
    "signedoff",
    "signoff",
    "authorized",
    "authorised",
    "approved",
    "disapproved",
    "certified",
    "decertified",
    "verdict",
];

/// The `.rs` files under [`ROOT`], sorted.
#[must_use]
pub fn wire_files(root: &Path) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(&root.join(ROOT), &mut out);
    out.sort();
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Tok {
    Ident(usize, String),
    Punct(char),
}

/// The tokens of Rust source with comments and literals removed: identifiers (with their line) and punctuation.
fn lex(src: &str) -> Vec<Tok> {
    let b: Vec<char> = src.chars().collect();
    let (mut i, mut line, mut out) = (0, 1, Vec::new());
    let at = |k: usize| b.get(k).copied().unwrap_or('\0');
    // Skips a quoted literal starting at `k` (the opening quote), honouring backslash escapes.
    let quoted = |mut k: usize, q: char, line: &mut usize| {
        k += 1;
        while k < b.len() && b[k] != q {
            if b[k] == '\\' {
                k += 1;
            }
            if b.get(k) == Some(&'\n') {
                *line += 1;
            }
            k += 1;
        }
        k + 1
    };
    while i < b.len() {
        let c = b[i];
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c == '/' && at(i + 1) == '/' {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && at(i + 1) == '*' {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == '/' && at(i + 1) == '*' {
                    depth += 1;
                    i += 2;
                } else if b[i] == '*' && at(i + 1) == '/' {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    line += usize::from(b[i] == '\n');
                    i += 1;
                }
            }
        } else if c == '"' {
            i = quoted(i, '"', &mut line);
        } else if c == '\'' {
            // A character literal ('a', '\n', '\u{..}') or a lifetime ('a), which is not read.
            if at(i + 1) == '\\' || at(i + 2) == '\'' {
                i = quoted(i, '\'', &mut line);
            } else {
                i += 1;
                while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_') {
                    i += 1;
                }
            }
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_') {
                i += 1;
            }
            let word: String = b[start..i].iter().collect();
            let raw = (word == "r" || word == "br") && (at(i) == '"' || at(i) == '#');
            if raw {
                let mut hashes = 0;
                while at(i) == '#' {
                    hashes += 1;
                    i += 1;
                }
                i += 1;
                loop {
                    if i >= b.len() {
                        break;
                    }
                    if b[i] == '"' && (1..=hashes).all(|h| at(i + h) == '#') {
                        i += hashes + 1;
                        break;
                    }
                    line += usize::from(b[i] == '\n');
                    i += 1;
                }
            } else if word == "b" && (at(i) == '"' || at(i) == '\'') {
                i = quoted(i, at(i), &mut line);
            } else {
                out.push(Tok::Ident(line, word));
            }
        } else {
            if !c.is_whitespace() {
                out.push(Tok::Punct(c));
            }
            i += 1;
        }
    }
    out
}

/// The declared names: (line, what, name) for enum and struct names, enum variants and named fields.
fn declarations(toks: &[Tok]) -> Vec<(usize, &'static str, String)> {
    let mut out = Vec::new();
    let mut k = 0;
    while k < toks.len() {
        let kind = match &toks[k] {
            Tok::Ident(_, w) if w == "enum" => "enum",
            Tok::Ident(_, w) if w == "struct" => "struct",
            _ => {
                k += 1;
                continue;
            }
        };
        let Some(Tok::Ident(line, name)) = toks.get(k + 1) else {
            k += 1;
            continue;
        };
        out.push((*line, kind, name.clone()));
        // The body: the first `{` before a `;` (a unit or tuple struct has none).
        let mut j = k + 2;
        while j < toks.len() && toks[j] != Tok::Punct('{') && toks[j] != Tok::Punct(';') {
            j += 1;
        }
        if toks.get(j) != Some(&Tok::Punct('{')) {
            k += 2;
            continue;
        }
        let (mut depth, mut expect_variant) = (0usize, true);
        while j < toks.len() {
            match &toks[j] {
                Tok::Punct('{' | '(' | '[') => depth += 1,
                Tok::Punct('}' | ')' | ']') => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        break;
                    }
                }
                Tok::Punct(',') if depth == 1 => expect_variant = true,
                Tok::Ident(line, w) => {
                    let colon = toks.get(j + 1) == Some(&Tok::Punct(':'))
                        && toks.get(j + 2) != Some(&Tok::Punct(':'))
                        && (j == 0 || toks[j - 1] != Tok::Punct(':'));
                    if colon {
                        out.push((*line, "field", w.clone()));
                    } else if kind == "enum" && depth == 1 && expect_variant {
                        out.push((*line, "variant", w.clone()));
                        expect_variant = false;
                    }
                }
                Tok::Punct(_) => {}
            }
            j += 1;
        }
        k = j.max(k + 2);
    }
    out
}

/// The lower-case words of an identifier, split at underscores and CamelCase boundaries.
fn words(ident: &str) -> Vec<String> {
    let c: Vec<char> = ident.chars().collect();
    let (mut out, mut cur) = (Vec::new(), String::new());
    for (k, &ch) in c.iter().enumerate() {
        if ch == '_' {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        let prev = if k > 0 { c[k - 1] } else { '_' };
        let next_lower = c.get(k + 1).is_some_and(|n| n.is_lowercase());
        let boundary =
            ch.is_uppercase() && (prev.is_lowercase() || prev.is_ascii_digit() || (prev.is_uppercase() && next_lower));
        if boundary && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        cur.extend(ch.to_lowercase());
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The banned word an identifier states, if any: one of its words, or two adjacent words joined.
fn banned(ident: &str) -> Option<String> {
    let w = words(ident);
    let pairs = w.windows(2).map(|p| format!("{}{}", p[0], p[1]));
    w.iter().cloned().chain(pairs).find(|x| BANNED.contains(&x.as_str()))
}

/// Runs all three M0 legs of `GATE-STACK-01`: wire verdict scan, `SimOnly` world guard (401 in Shadow/Real/Replay),
/// and `FX-DETERM-01` recorded determination rendering with eight hard-false flags.
#[must_use]
pub fn check_stack(files: &[(String, Vec<u8>)]) -> CheckRun {
    check_stack_with(files, &SimGateState::serialize_sim_only, &|rec| rec.to_json())
}

/// Pluggable variant of [`check_stack`] for planted-negative control records.
#[must_use]
pub fn check_stack_with(
    files: &[(String, Vec<u8>)],
    sim_serialize: &dyn Fn(SimOnly<SimGateState>, ExecutionMode) -> Result<Json, RefusalCode>,
    render_determ: &dyn Fn(&fconc_core::determ::Recorded) -> Json,
) -> CheckRun {
    let mut run = CheckRun::default();
    let (mut decls, mut idents) = (0, 0);
    for (path, bytes) in files {
        let toks = lex(&String::from_utf8_lossy(bytes));
        idents += toks.iter().filter(|t| matches!(t, Tok::Ident(..))).count();
        let found = declarations(&toks);
        decls += found.len();
        for (line, what, name) in found {
            if let Some(word) = banned(&name) {
                let detail = format!("{path}:{line}: {what} `{name}` states `{word}` as FC's own act (G-STACK-1)");
                run.violations.push(violation(VERDICT, detail));
            }
        }
    }
    if decls == 0 {
        run.violations.push(violation(EMPTY, "no declaration was read; the scan proves nothing".to_owned()));
    }

    // Leg 2: #[sim_only] GateState serializes in Sim and refuses code 401 (exit 3) in Shadow, Real, and Replay.
    let gate_state = SimOnly::new(SimGateState::Held);
    let sim_ok = sim_serialize(gate_state, ExecutionMode::Sim).is_ok();
    if !sim_ok {
        run.violations.push(violation(SIM_LEAK, "SimOnly<SimGateState> failed to serialize in Sim".to_owned()));
    }
    let mut non_sim_refused = 0usize;
    for mode in [ExecutionMode::Shadow, ExecutionMode::Real, ExecutionMode::Replay] {
        match sim_serialize(gate_state, mode) {
            Err(code) if code.number() == 401 && code.exit() == 3 => {
                non_sim_refused += 1;
            }
            other => run.violations.push(violation(
                SIM_LEAK,
                format!("SimOnly<SimGateState> in {mode:?} did not refuse code 401 (exit 3): got {other:?}"),
            )),
        }
    }

    // Leg 3: FX-DETERM-01 recorded ExternalDetermination renders issuer, scope, issued_by_fc=false, and 8 false flags.
    let determ = ExternalDetermination {
        issuer: Issuer::Organization(Key(hash_bytes(b"fx-determ-01-dot-agency"))),
        scope: Scope::SourceApproval,
        subject_version: Key(hash_bytes(b"fx-determ-01-agg-pit-v1")),
        conditions: BTreeSet::from([Key(hash_bytes(b"fx-determ-01-cond-gradation"))]),
        valid_from: ConcreteTime::from_micros(1_767_225_600_000_000),
        valid_to: ConcreteTime::from_micros(1_798_761_600_000_000),
        source: Key(hash_bytes(b"fx-determ-01-signed-letter")),
        verification: Verification::Signature(Key(hash_bytes(b"fx-determ-01-sig"))),
    };
    let determ_ok = match determ.record() {
        Ok(recorded) => {
            let rendered = render_determ(&recorded);
            let issuer_ok = matches!(rendered.get("issuer"), Some(Json::Str(s)) if s.len() == 64);
            let scope_ok = rendered.get("scope") == Some(&Json::str("SourceApproval"));
            let not_fc = rendered.get("issued_by_fc") == Some(&Json::Bool(false));
            let flags_ok = rendered.get("no_claim").is_some_and(|v| NoClaimFlags::verify(v).is_ok());
            if !(issuer_ok && scope_ok && not_fc && flags_ok) {
                run.violations.push(violation(
                    DETERM_RENDER,
                    format!(
                        "FX-DETERM-01 rendering invalid (issuer={issuer_ok}, scope={scope_ok}, issued_by_fc_false={not_fc}, flags_false={flags_ok})"
                    ),
                ));
                false
            } else {
                true
            }
        }
        Err(code) => {
            run.violations.push(violation(DETERM_RENDER, format!("FX-DETERM-01 record failed: {code}")));
            false
        }
    };

    run.steps.push(("scan".to_owned(), format!("{} files under {ROOT}", files.len())));
    run.steps.push((
        "sim_only".to_owned(),
        format!("Sim ok={sim_ok}; Shadow/Real/Replay refused 401={non_sim_refused}/3"),
    ));
    run.steps.push(("fx_determ_01".to_owned(), format!("scoped rendering + 8 false flags ok={determ_ok}")));
    run.arith.push((
        "scan".to_owned(),
        format!(
            "{} files, {idents} identifiers outside comments and literals, {decls} declared enum, struct, variant and \
             field names; names stating a verdict ({} words): {}",
            files.len(),
            BANNED.len(),
            run.violations.iter().filter(|v| v.name == VERDICT.1).count()
        ),
    ));
    run.arith.push((
        "sim_only_and_determ".to_owned(),
        format!(
            "SimOnly<SimGateState>: Sim ok={sim_ok}, Shadow/Real/Replay refused code 401={non_sim_refused}/3; FX-DETERM-01 issuer+scope+8-false-flags ok={determ_ok}; pass rule: all true and 3/3"
        ),
    ));
    run
}
