//! GATE-FLAGS-01 (plan §11.7, ADR-GUARD-01): `check-flags`.
//!
//! Scan leg: the eight claim-limit names are literals only in `fconc-core::noclaim` (each exactly once) and its
//! golden file, which pins their wire bytes. Any other file under [`ROOTS`] that holds one fails
//! `FlagLiteralOutsideNoclaim`. The names come from `NoClaimFlags::NAMES`, so this module holds none.
//!
//! Envelope leg: for each real `fconc-wire` envelope given, each flag is set true, each flag is dropped, and the
//! flags object is moved out of `epistemic.no_claim` to top-level `flags`. Both `NoClaimFlags::verify` and the
//! full `FMT-ENV-1` envelope decoder (`fconc_wire::decode::decode_envelope`) must refuse every variant with exit 8
//! while admitting the unmodified envelopes, so a verifier that refuses everything fails too.

use std::path::{Path, PathBuf};

use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::{EffectState, RefusalCode};
use fconc_wire::decode::decode_envelope;

use super::{CheckRun, violation};

const OUTSIDE: (&str, &str, i32) = ("GATE-FLAGS-01", "FlagLiteralOutsideNoclaim", 8);
const SITE: (&str, &str, i32) = ("GATE-FLAGS-01", "NoclaimSiteChanged", 8);
const GOLDEN_DIFFERS: (&str, &str, i32) = ("GATE-FLAGS-01", "GoldenDiffers", 8);
const ACCEPTED: (&str, &str, i32) = ("GATE-FLAGS-01", "BadEnvelopeAccepted", 8);
const ENCODED_REFUSED: (&str, &str, i32) = ("GATE-FLAGS-01", "EncodedFlagsRefused", 8);
const UNREADABLE: (&str, &str, i32) = ("GATE-FLAGS-01", "EnvelopeUnreadable", 8);

/// The single literal site.
pub const NOCLAIM: &str = "crates/fconc-core/src/noclaim.rs";
/// The golden file: the eight false flags exactly as `NoClaimFlags::to_json` encodes them, followed by at most one
/// newline.
pub const GOLDEN: &str = "crates/fconc-core/tests/golden/noclaim.json";
/// The scanned roots: every crate, the xtask, the tools, the registries and the workflows.
pub const ROOTS: [&str; 5] = ["crates", "xtask", "tools", "registries", ".github"];

/// Every file under [`ROOTS`], as sorted repo-relative paths. Directories named `target` or `__pycache__`, and
/// directories starting with `.` below a root, are skipped.
#[must_use]
pub fn scanned_files(root: &Path) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if p.is_dir() {
                if !name.starts_with('.') && name != "target" && name != "__pycache__" {
                    walk(&p, out);
                }
            } else {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    for r in ROOTS {
        walk(&root.join(r), &mut out);
    }
    out.sort();
    out
}

fn count(hay: &[u8], needle: &[u8]) -> usize {
    hay.windows(needle.len()).filter(|w| *w == needle).count()
}

fn no_claim(env: &Json) -> Option<&Vec<(String, Json)>> {
    match env.get("epistemic")?.get("no_claim")? {
        Json::Obj(flags) => Some(flags),
        _ => None,
    }
}

fn with_no_claim(env: &Json, flags: Vec<(String, Json)>) -> Json {
    let Json::Obj(top) = env else { return env.clone() };
    Json::Obj(
        top.iter()
            .map(|(k, v)| match (k.as_str(), v) {
                ("epistemic", Json::Obj(e)) => (
                    k.clone(),
                    Json::Obj(
                        e.iter()
                            .map(|(ek, ev)| {
                                if ek == "no_claim" {
                                    (ek.clone(), Json::Obj(flags.clone()))
                                } else {
                                    (ek.clone(), ev.clone())
                                }
                            })
                            .collect(),
                    ),
                ),
                _ => (k.clone(), v.clone()),
            })
            .collect(),
    )
}

fn with_moved_flags(env: &Json, flags: Vec<(String, Json)>) -> Json {
    let Json::Obj(top) = env else { return env.clone() };
    let mut out: Vec<(String, Json)> = top
        .iter()
        .map(|(k, v)| match (k.as_str(), v) {
            ("epistemic", Json::Obj(e)) => (
                k.clone(),
                Json::Obj(e.iter().filter(|(ek, _)| ek != "no_claim").cloned().collect()),
            ),
            _ => (k.clone(), v.clone()),
        })
        .collect();
    out.push(("flags".to_owned(), Json::Obj(flags)));
    Json::Obj(out)
}

/// GATE-FLAGS-01 over `(repo-relative path, bytes)` files and `(label, encoded envelope)` envelopes. `verify` is the
/// flags verifier under test: `Ok` admits, `Err(exit)` refuses.
pub fn check_flags(
    files: &[(String, Vec<u8>)],
    envelopes: &[(String, String)],
    verify: &dyn Fn(&Json) -> Result<(), u8>,
) -> CheckRun {
    let mut run = CheckRun::default();
    let names = NoClaimFlags::NAMES;
    let (mut site_seen, mut golden_seen, mut holders) = (false, false, Vec::new());
    for (path, bytes) in files {
        if path == NOCLAIM {
            site_seen = true;
            for n in names {
                let c = count(bytes, n.as_bytes());
                if c != 1 {
                    run.violations.push(violation(
                        SITE,
                        format!("{path} holds {n} {c} times; the single literal site holds each name once"),
                    ));
                }
            }
        } else if path == GOLDEN {
            golden_seen = true;
            let want = NoClaimFlags.to_json().encode();
            let got: &[u8] = bytes;
            if got.strip_suffix(b"\n").unwrap_or(got) != want.as_bytes() {
                run.violations.push(violation(
                    GOLDEN_DIFFERS,
                    format!(
                        "{path} is {:?}; NoClaimFlags encodes {want:?}, followed by at most one newline",
                        String::from_utf8_lossy(got)
                    ),
                ));
            }
        } else {
            let hits: Vec<String> = names
                .iter()
                .map(|n| (n, count(bytes, n.as_bytes())))
                .filter(|h| h.1 > 0)
                .map(|(n, c)| format!("{n} x{c}"))
                .collect();
            if !hits.is_empty() {
                run.violations.push(violation(
                    OUTSIDE,
                    format!("{path}: {}; the names are literals only in {NOCLAIM} and {GOLDEN}", hits.join(", ")),
                ));
                holders.push(path.clone());
            }
        }
    }
    if !site_seen {
        run.violations.push(violation(SITE, format!("{NOCLAIM} is not among the scanned files")));
    }
    if !golden_seen {
        run.violations.push(violation(GOLDEN_DIFFERS, format!("{GOLDEN} is missing")));
    }
    run.step("scan", format!("{} files under {}", files.len(), ROOTS.join(", ")));
    run.arith.push((
        "scan".to_owned(),
        format!(
            "{} files under {}: the eight names appear outside {NOCLAIM} and {GOLDEN} in {} file(s){}; the site \
             holds each once: {}; the golden file matches the encoder: {}; pass rule: 0 files outside",
            files.len(),
            ROOTS.join(", "),
            holders.len(),
            if holders.is_empty() { String::new() } else { format!(" ({})", holders.join(", ")) },
            site_seen && !run.violations.iter().any(|v| v.name == SITE.1),
            golden_seen && !run.violations.iter().any(|v| v.name == GOLDEN_DIFFERS.1),
        ),
    ));

    let (mut refused, mut total, mut whole_refused, mut whole_total) = (0, 0, 0, 0);
    if envelopes.is_empty() {
        run.violations.push(violation(UNREADABLE, "no envelopes were given, so no variant was checked".to_owned()));
    }
    for (label, text) in envelopes {
        let parsed = Json::parse(text.trim()).ok();
        let (Some(env), Some(flags)) = (parsed.as_ref(), parsed.as_ref().and_then(no_claim)) else {
            run.violations
                .push(violation(UNREADABLE, format!("{label}: no epistemic.no_claim object in the encoded envelope")));
            continue;
        };
        if let Err(err) = decode_envelope(text.trim()) {
            run.violations.push(violation(
                ENCODED_REFUSED,
                format!("{label}: unmodified envelope failed decode_envelope ({err})"),
            ));
        }
        if let Err(exit) = verify(&Json::Obj(flags.clone())) {
            run.violations.push(violation(
                ENCODED_REFUSED,
                format!(
                    "{label}: the unmodified flags refuse with exit {exit}; the verifier must admit what the encoder \
                     writes"
                ),
            ));
        }
        for i in 0..flags.len() {
            let mut set = flags.clone();
            set[i].1 = Json::Bool(true);
            let mut dropped = flags.clone();
            dropped.remove(i);
            for (how, variant) in [("set true", set), ("missing", dropped)] {
                total += 1;
                whole_total += 1;
                let bytes = with_no_claim(env, variant).encode();
                let back = Json::parse(&bytes).ok();
                let result = back.as_ref().and_then(no_claim).map(|f| verify(&Json::Obj(f.clone())));
                match result {
                    Some(Err(8)) => refused += 1,
                    other => run.violations.push(violation(
                        ACCEPTED,
                        format!(
                            "{label}: flag {} {how}: {}",
                            flags[i].0,
                            match other {
                                Some(Ok(())) => "admitted".to_owned(),
                                Some(Err(e)) => format!("refused with exit {e}, not 8"),
                                None => "not re-parsed".to_owned(),
                            }
                        ),
                    )),
                }
                match decode_envelope(&bytes) {
                    Err(err) if err.exit == 8 => whole_refused += 1,
                    other => run.violations.push(violation(
                        ACCEPTED,
                        format!("{label}: whole-envelope decode for flag {} {how}: got {other:?}, want Err(exit 8)", flags[i].0),
                    )),
                }
            }
        }
        // Moving flags out of epistemic.no_claim to a top-level `flags` object must also exit 8 on whole-envelope decode.
        whole_total += 1;
        let moved_bytes = with_moved_flags(env, flags.clone()).encode();
        match decode_envelope(&moved_bytes) {
            Err(err) if err.exit == 8 => whole_refused += 1,
            other => run.violations.push(violation(
                ACCEPTED,
                format!("{label}: whole-envelope decode with moved top-level flags: got {other:?}, want Err(exit 8)"),
            )),
        }
        run.step(label, format!("{} flags + moved-flags whole-envelope check", flags.len()));
    }
    run.arith.push((
        "envelopes".to_owned(),
        format!(
            "{} real fconc-wire envelope(s) ({}), each encoded and parsed again: one flag set true and one flag \
             missing, per flag: {refused}/{total} refused with exit 8 by NoClaimFlags::verify; whole-envelope \
             decode_envelope (incl. moved top-level flags): {whole_refused}/{whole_total} refused with exit 8",
            envelopes.len(),
            envelopes.iter().map(|e| e.0.as_str()).collect::<Vec<_>>().join(", "),
        ),
    ));
    run
}

/// The envelopes the gate mutates: a successful read and a registered refusal, as `fconc-wire` encodes them.
#[must_use]
pub fn sample_envelopes() -> Vec<(String, String)> {
    use fconc_wire::envelope::Envelope;
    use fconc_wire::output::RefusalOutput;
    use fconc_wire::verbs::VerbOutput;
    // The first registered no-effect refusal with exit 8, chosen by property so xtask names no variant it would emit.
    let code = RefusalCode::ALL
        .into_iter()
        .find(|c| c.effect_state() == EffectState::NoEffect && c.exit() == 8)
        .expect("a no-effect exit-8 refusal is registered");
    vec![
        (
            "success".to_owned(),
            Envelope::success(VerbOutput::RefusalExplain(RefusalOutput(code)), "xtask", b"explain").encode(),
        ),
        (
            "refusal".to_owned(),
            Envelope::failure("quality fcr", code.exit(), Some(code), "a registered refusal", "xtask", b"refusal")
                .encode(),
        ),
    ]
}

/// The product verifier, as the gate calls it.
pub fn product_verify(flags: &Json) -> Result<(), u8> {
    NoClaimFlags::verify(flags).map(|_| ()).map_err(RefusalCode::exit)
}
