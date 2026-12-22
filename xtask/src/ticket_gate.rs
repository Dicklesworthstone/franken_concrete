//! GATE-TICKET-LIMIT-01 (plan P2 §9.7, P3B ADR-RMX-03; A-04): no code path constructs a default `DischargeTerm`.
//! C94-21 removed the 1½-hour default, so a term's limit is stated by the purchaser, the producer when the
//! purchaser is silent, or a specification. It is never a constant in code.
//!
//! The static check reads fconc-* production sources. It fails on any of these:
//! - `Default` derived or implemented for `DischargeTerm`, or `DischargeTerm::default` called;
//! - a `pub` field on `DischargeTerm`, which would allow a struct literal outside `conduct`;
//! - a `const` or `static` term;
//! - a `DischargeTerm::new` call whose minute or revolution limit is an integer literal.
//!
//! The known answers run `fconc_core::conduct`. A term stating no limit refuses 102. A missing term refuses 102 at
//! release and at discharge rather than taking a default. A stated 90-minute term passes at 90 minutes and refuses
//! one microsecond later, so the limit comes from the term.

use fconc_core::conduct::{
    CheckStage, ClockAnchor, DischargeTerm, LoadClock, LoadReading, TermSource, check_sim_discharge,
};
use fconc_core::ids::{IdMint, RuleEdition};
use fconc_core::time::{ConcreteTime, Interval, Span};

use crate::qty_gate::production_lines;

use super::{CheckRun, violation};

const DEFAULT: (&str, &str, i32) = ("GATE-TICKET-LIMIT-01", "DefaultDischargeTerm", 8);

/// The plan's discharge-term refusal (P3B ADR-RMX-03): a missing, expired or overrun term refuses 102. The gate
/// takes the number from the plan, not from the code it checks.
pub const UNMET: u16 = 102;
const KNOWN: (&str, &str, i32) = ("GATE-TICKET-LIMIT-01", "KnownAnswerMismatch", 8);

/// Whether a source path holds test code: a `tests/` directory or a `tests.rs` module file.
fn test_file(path: &str) -> bool {
    path.contains("/tests/") || path.ends_with("/tests.rs")
}

/// The top-level arguments of the call whose `(` is at byte `open` of `text`, or `None` when it does not close.
fn call_args(text: &str, open: usize) -> Option<Vec<String>> {
    let (mut depth, mut args, mut cur) = (0_i32, Vec::new(), String::new());
    for c in text[open..].chars() {
        match c {
            '(' | '[' | '{' => {
                depth += 1;
                if depth > 1 {
                    cur.push(c);
                }
            }
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    // A multi-line call ends with a comma, which starts no further argument.
                    let last = cur.trim();
                    if !last.is_empty() {
                        args.push(last.to_owned());
                    }
                    return Some(args);
                }
                cur.push(c);
            }
            ',' if depth == 1 => args.push(std::mem::take(&mut cur).trim().to_owned()),
            _ => cur.push(c),
        }
    }
    None
}

/// Whether an argument is an integer literal or `Some` of one.
fn literal(arg: &str) -> bool {
    let inner = arg.strip_prefix("Some(").and_then(|a| a.strip_suffix(')')).unwrap_or(arg).trim();
    let number = inner.split_once(['u', 'i']).map_or(inner, |(n, _)| n).replace('_', "");
    !number.is_empty() && number.chars().all(|c| c.is_ascii_digit())
}

/// The static findings in `(path, text)` sources: only paths under a `src/` directory that are not test files count.
#[must_use]
pub fn scan(files: &[(String, String)]) -> (usize, usize, Vec<String>) {
    let (mut scanned, mut calls, mut found) = (0, 0, Vec::new());
    for (path, text) in files.iter().filter(|(p, _)| p.contains("/src/") && !test_file(p)) {
        scanned += 1;
        let lines: Vec<(usize, &str)> = production_lines(text).collect();
        for (i, (n, line)) in lines.iter().enumerate() {
            let t = line.trim();
            if t.contains("Default for DischargeTerm") || t.contains("DischargeTerm::default") || t.contains("DischargeTerm as Default") {
                found.push(format!("{path}:{n}: `{t}` gives DischargeTerm a default"));
            }
            if (t.starts_with("const ") || t.starts_with("pub const ") || t.starts_with("static ") || t.starts_with("pub static "))
                && t.contains(": DischargeTerm")
            {
                found.push(format!("{path}:{n}: a constant DischargeTerm"));
            }
            if t.starts_with("pub struct DischargeTerm") || t.starts_with("struct DischargeTerm") {
                let attrs = lines[..i].iter().rev().take_while(|(_, l)| {
                    let l = l.trim_start();
                    l.starts_with("#[") || l.starts_with("///")
                });
                for (an, a) in attrs.filter(|(_, l)| l.contains("derive(") && l.contains("Default")) {
                    found.push(format!("{path}:{an}: `{}` derives Default for DischargeTerm", a.trim()));
                }
                for (fn_, f) in lines[i + 1..].iter().take_while(|(_, l)| !l.trim_start().starts_with('}')) {
                    if f.trim_start().starts_with("pub") {
                        found.push(format!("{path}:{fn_}: DischargeTerm field `{}` is public, so a struct literal can bypass new", f.trim()));
                    }
                }
            }
        }
        let body: String = lines.iter().map(|(_, l)| format!("{l}\n")).collect();
        let mut from = 0;
        while let Some(k) = body[from..].find("DischargeTerm::new(") {
            let open = from + k + "DischargeTerm::new".len();
            from = open;
            calls += 1;
            let line = lines.get(body[..open].matches('\n').count()).map_or(0, |l| l.0);
            match call_args(&body, open) {
                Some(args) if args.len() == 6 => {
                    for (what, arg) in [("minute", &args[4]), ("revolution", &args[5])] {
                        if literal(arg) {
                            found.push(format!("{path}:{line}: DischargeTerm::new with a literal {what} limit `{arg}`"));
                        }
                    }
                }
                _ => found.push(format!("{path}:{line}: DischargeTerm::new without six readable arguments")),
            }
        }
    }
    (scanned, calls, found)
}

fn code(r: Result<impl std::fmt::Debug, fconc_core::conduct::ConductError>) -> Result<u16, String> {
    match r {
        Ok(v) => Err(format!("accepted: {v:?}")),
        Err(e) => Ok(e.code.number()),
    }
}

/// The known answers over `fconc_core::conduct`, as `(case, outcome)`.
#[must_use]
pub fn known_answers() -> Vec<(&'static str, Result<(), String>)> {
    const MINUTE: i64 = 60_000_000;
    let unmet = UNMET;
    let mut out = Vec::new();
    let Ok(edition) = IdMint::new(1).and_then(|mut m| m.mint::<RuleEdition>()) else {
        return vec![("mint", Err("could not mint a rule edition".to_owned()))];
    };
    let Ok(valid) = Interval::new(ConcreteTime::EPOCH, ConcreteTime(i64::MAX)) else {
        return vec![("interval", Err("could not build the validity interval".to_owned()))];
    };
    let expect = |got: Result<u16, String>, want: u16| match got {
        Ok(c) if c == want => Ok(()),
        Ok(c) => Err(format!("refused {c}, expected {want}")),
        Err(e) => Err(format!("{e}, expected refusal {want}")),
    };
    let no_limit = DischargeTerm::new(TermSource::Purchaser, edition, valid, ClockAnchor::FirstContact, None, None);
    out.push(("NO-LIMIT-REFUSES", expect(code(no_limit), unmet)));
    let clock = LoadClock { first_contact: ConcreteTime::EPOCH, stated: None };
    let at = |m: i64, extra: i64| LoadReading { at: ConcreteTime(m * MINUTE + extra), revolutions: None };
    let release = CheckStage::Release { to_discharge: Span(0), latency: Span(0), to_discharge_revs: None, latency_revs: None };
    out.push(("ABSENT-AT-DISCHARGE", expect(code(check_sim_discharge(None, clock, at(10, 0), CheckStage::Discharge)), unmet)));
    out.push(("ABSENT-AT-RELEASE", expect(code(check_sim_discharge(None, clock, at(10, 0), release)), unmet)));
    match DischargeTerm::new(TermSource::Purchaser, edition, valid, ClockAnchor::FirstContact, Some(90), None) {
        Err(e) => out.push(("STATED-90", Err(format!("a stated 90-minute term refused {}", e.code.number())))),
        Ok(term) => {
            let pass = check_sim_discharge(Some(&term), clock, at(90, 0), CheckStage::Discharge);
            out.push(("STATED-90-AT-90", pass.map(|_| ()).map_err(|e| format!("refused {} at 90 minutes", e.code.number()))));
            let over = check_sim_discharge(Some(&term), clock, at(90, 1), CheckStage::Discharge);
            out.push(("STATED-90-PAST", expect(code(over), unmet)));
        }
    }
    out
}

/// GATE-TICKET-LIMIT-01 over the sources and the known answers.
#[must_use]
pub fn check_ticket_limit(files: &[(String, String)]) -> CheckRun {
    let mut run = CheckRun::default();
    let (scanned, calls, found) = scan(files);
    let n = found.len();
    for f in found {
        run.violations.push(violation(DEFAULT, f));
    }
    let unmet = UNMET;
    let known = known_answers();
    let total = known.len();
    let mut passed = 0;
    for (case, outcome) in known {
        match outcome {
            Ok(()) => {
                passed += 1;
                run.step(case, "as expected");
            }
            Err(e) => run.violations.push(violation(KNOWN, format!("{case}: {e}"))),
        }
    }
    run.arith.push((
        "static".to_owned(),
        format!(
            "{n} default DischargeTerm constructions in {scanned} fconc-* production sources; DischargeTerm::new call sites checked for literal limits: {calls}; pass rule: 0"
        ),
    ));
    run.arith.push((
        "known answers".to_owned(),
        format!(
            "{passed} of {total} cases: no limit refuses {unmet}; a missing term refuses {unmet} at release and discharge; a stated 90-minute term passes at 90 and refuses past it; pass rule: all"
        ),
    ));
    run
}
