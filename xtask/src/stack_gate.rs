//! GATE-STACK-01, M0 scan leg (plan P2.md:1593; ADR-GUARD-02, G-STACK-1; GPR R01; IR-15): no `fconc-wire` type
//! asserts, as FC's own act, compliance, acceptance, qualification, verification, adequacy, clearance, sign-off or
//! authorization.
//!
//! Every `.rs` file under `crates/fconc-wire/src` is lexed. Comments, string literals and character literals are
//! skipped, so prose is not banned (R-10). The declarations are read from the tokens: the names of enums and structs,
//! every enum variant, and every named field (in a struct or a struct-like variant). A declared name whose words
//! (snake_case and CamelCase), alone or as an adjacent pair, are a verdict state fails `VerdictTypeInWire`: an enum
//! `Verdict`, a variant `Compliant` or `NonCompliant`, a field `approved`, a type `SignedOff`. A function, a local
//! or a type named only where it is used is not a declaration and is not read.
//!
//! Not built here: B3's `#[sim_only]` `GateState` and a serializer that refuses every world but Sim (401), since no
//! such marker exists yet; and the renderer-output leg for Shadow and Real worlds, which needs the M1 envelopes. The
//! FX-DETERM-01 leg (a recorded determination renders with its issuer and scope, all eight flags false) is shared
//! with GATE-DETERM-01 and runs in `check-determ`.

use std::path::{Path, PathBuf};

use super::{CheckRun, violation};

const VERDICT: (&str, &str, i32) = ("GATE-STACK-01", "VerdictTypeInWire", 8);
const EMPTY: (&str, &str, i32) = ("GATE-STACK-01", "NothingScanned", 8);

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

/// Scans `(path, source)` files.
#[must_use]
pub fn check_stack(files: &[(String, Vec<u8>)]) -> CheckRun {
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
    run.steps.push(("scan".to_owned(), format!("{} files under {ROOT}", files.len())));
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
    run
}
