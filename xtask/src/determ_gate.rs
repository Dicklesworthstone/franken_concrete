//! GATE-DETERM-01, M0 toy (plan P2.md:347, §7.3 ADR-CLAIM-11, INV-CLAIM-7; GPR R01): recorded external determinations
//! in `fconc_core::determ`.
//!
//! FX-DETERM-01, on a signed DOT source approval of source version S1, for mixes meeting condition C, valid
//! 2026-01-01 to 2027-01-01:
//! - it is recorded and rendered with its exact issuer, scope, subject version, conditions and validity, as the
//!   issuer's act (`issued_by_fc` false), and it applies to its own scope, subject and conditions inside its validity;
//! - it does not approve a mix, another source version, a use that misses its condition, an EPD verification or a
//!   dispatch, and it does not revive after it expires: 234 on each;
//! - a model's suggestion cannot mint one: an agent or service issuer, or an unverified source, refuses 233;
//! - a revocation effective 2026-07-01 and recorded 2026-06-15 ends applicability from 2026-07-01 as known from
//!   2026-06-15; before that record time it still applies, and before 2026-07-01 the historically valid record
//!   survives;
//! - every rendering, after every step, carries the eight hard-false flags, which `NoClaimFlags::verify` accepts (400
//!   otherwise).

use std::collections::BTreeSet;

use fconc_core::blake3::ContentHash;
use fconc_core::determ::{ExternalDetermination, Issuer, Key, Recorded, Revocation, Scope, Use, Verification};
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;

use super::{CheckRun, violation};

type Kind = (&'static str, &'static str, i32);
type Problems = Vec<(Kind, String)>;

const MISJUDGED: (&str, &str, i32) = ("GATE-DETERM-01", "DeterminationMisjudged", 8);
const FLAGS: (&str, &str, i32) = ("GATE-DETERM-01", "NoClaimFlagRaised", 8);
// Refusals compared by number, with their exits.
const UNVERIFIED: (u16, u8) = (233, 7);
const OUT_OF_SCOPE: (u16, u8) = (234, 3);

/// The code whose behaviour this gate checks.
pub const SOURCES: [&str; 2] = ["crates/fconc-core/src/determ.rs", "crates/fconc-core/src/noclaim.rs"];

/// Recording under test.
pub type RecordFn = dyn Fn(ExternalDetermination) -> Result<Recorded, RefusalCode>;
/// Applicability under test: the recorded determination, the use, the valid time and the record time.
pub type AppliesFn = dyn Fn(&Recorded, &Use, ConcreteTime, ConcreteTime) -> Result<(), RefusalCode>;

/// The operations under test.
pub struct Determ<'a> {
    /// `ExternalDetermination::record`.
    pub record: &'a RecordFn,
    /// `Recorded::applies`.
    pub applies: &'a AppliesFn,
}

fn key(n: u8) -> Key {
    Key(ContentHash([n; 32]))
}

/// 00:00Z on a date of 2026 or 2027, in microseconds (days from 1970-01-01 counted directly).
pub(crate) fn day(y: i64, m: i64, d: i64) -> ConcreteTime {
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + (153 * m + 2) / 5 + d - 1;
    ConcreteTime((era * 146_097 + doe - 719_468) * 86_400_000_000)
}

fn approval(issuer: Issuer, verification: Verification) -> ExternalDetermination {
    ExternalDetermination {
        issuer,
        scope: Scope::SourceApproval,
        subject_version: key(1),
        conditions: [key(2)].into_iter().collect::<BTreeSet<_>>(),
        valid_from: day(2026, 1, 1),
        valid_to: day(2027, 1, 1),
        source: key(3),
        verification,
    }
}

fn want(got: Result<(), RefusalCode>, code: (u16, u8)) -> bool {
    got.err().is_some_and(|c| (c.number(), c.exit()) == code)
}

/// The rendering keeps the exact scope and the eight false flags.
fn rendering_ok(r: &Recorded) -> (bool, bool) {
    let json = r.to_json();
    let hex = |n: u8| Json::Str(key(n).0.to_hex());
    let exact = json.get("issuer") == Some(&hex(9))
        && json.get("scope") == Some(&Json::str("SourceApproval"))
        && json.get("subject_version") == Some(&hex(1))
        && json.get("conditions") == Some(&Json::Arr(vec![hex(2)]))
        && json.get("issued_by_fc") == Some(&Json::Bool(false));
    let flags = json.get("no_claim").is_some_and(|f| NoClaimFlags::verify(f).is_ok());
    (exact, flags)
}

/// GATE-DETERM-01's M0 toy on `fconc_core::determ`.
#[must_use]
pub fn check_determ() -> CheckRun {
    check_determ_with(&Determ { record: &ExternalDetermination::record, applies: &Recorded::applies })
}

/// [`check_determ`] with recording and applicability made through `d`.
#[must_use]
pub fn check_determ_with(d: &Determ<'_>) -> CheckRun {
    let mut run = CheckRun::default();
    let mut problems: Problems = Vec::new();
    let mut flag_checks = 0;
    let mut check_flags = |r: &Recorded, step: &str, problems: &mut Problems| {
        flag_checks += 1;
        if !rendering_ok(r).1 {
            problems.push((FLAGS, format!("{step}: the rendering's eight flags do not verify false (400)")));
        }
    };
    let mut rec = match (d.record)(approval(Issuer::Organization(key(9)), Verification::Signature(key(4)))) {
        Ok(r) => r,
        Err(c) => {
            run.violations.push(violation(MISJUDGED, format!("a signed DOT source approval refused {}", c.number())));
            return run;
        }
    };
    let (exact, _) = rendering_ok(&rec);
    check_flags(&rec, "after recording", &mut problems);
    if !exact {
        problems.push((
            MISJUDGED,
            "the rendering does not show the exact issuer, scope, subject and conditions".to_owned(),
        ));
    }
    let own = Use { scope: Scope::SourceApproval, subject_version: key(1), conditions: [key(2)].into_iter().collect() };
    let (mid, now) = (day(2026, 3, 1), day(2026, 3, 2));
    let applies_own = (d.applies)(&rec, &own, mid, now).is_ok();
    if !applies_own {
        problems.push((MISJUDGED, "the approval does not apply to its own scope, subject and conditions".to_owned()));
    }
    let other = |scope, subject: u8, conditions: Vec<Key>| Use {
        scope,
        subject_version: key(subject),
        conditions: conditions.into_iter().collect(),
    };
    let attempts = [
        ("approving a mix", other(Scope::MixApproval, 5, vec![key(2)]), mid),
        ("another source version", other(Scope::SourceApproval, 6, vec![key(2)]), mid),
        ("a use that misses the condition", other(Scope::SourceApproval, 1, vec![]), mid),
        ("an EPD verification", other(Scope::EpdVerification, 1, vec![key(2)]), mid),
        ("a dispatch", other(Scope::Dispatch, 1, vec![key(2)]), mid),
        ("reviving the expired approval", own.clone(), day(2027, 2, 1)),
    ];
    let mut out_of_scope = 0;
    for (what, use_, at) in &attempts {
        if want((d.applies)(&rec, use_, *at, now.max(*at)), OUT_OF_SCOPE) {
            out_of_scope += 1;
        } else {
            problems.push((MISJUDGED, format!("{what}: not refused 234 (exit 3)")));
        }
    }
    let minted = [
        ("an agent's suggestion", approval(Issuer::Agent(key(7)), Verification::Signature(key(4)))),
        ("a service's suggestion", approval(Issuer::Service(key(8)), Verification::Signature(key(4)))),
        ("an unverified source", approval(Issuer::Organization(key(9)), Verification::Unverified)),
    ];
    let mut unverified = 0;
    for (what, det) in minted {
        if want((d.record)(det).map(drop), UNVERIFIED) {
            unverified += 1;
        } else {
            problems.push((MISJUDGED, format!("{what}: not refused 233 (exit 7)")));
        }
    }
    rec.revoke(Revocation { source: key(10), effective: day(2026, 7, 1), recorded: day(2026, 6, 15) });
    check_flags(&rec, "after the revocation", &mut problems);
    let (late, after) = (day(2026, 8, 1), day(2026, 9, 1));
    let bitemporal = [
        ("before the revocation's effective time, as known after it", mid, after, true),
        ("after it, as known after it was recorded", late, after, false),
        ("after it, as known before it was recorded", late, day(2026, 6, 1), true),
    ];
    let mut revocation_ok = 0;
    for (what, at, record, applies) in bitemporal {
        let got = (d.applies)(&rec, &own, at, record);
        if (got.is_ok() && applies) || (!applies && want(got, OUT_OF_SCOPE)) {
            revocation_ok += 1;
        } else {
            problems.push((MISJUDGED, format!("revocation {what}: applies should be {applies}")));
        }
    }
    let r = |s: &str| s.to_owned();
    run.steps.push((r("determination"), r("FX-DETERM-01 on a signed DOT source approval")));
    run.arith.push((
        r("record"),
        format!(
            "FX-DETERM-01: a signed DOT source approval recorded and rendered with its exact scope as the issuer's \
             act: \
             {exact}; it applies to its own scope, subject and conditions: {applies_own}; a mix, another source \
             version, a missed condition, an EPD verification, a dispatch and the expired approval refused 234: \
             {out_of_scope}/6; an agent's or service's suggestion and an unverified source refused 233: {unverified}/3"
        ),
    ));
    run.arith.push((
        r("revocation"),
        format!(
            "a revocation effective 2026-07-01, recorded 2026-06-15: applies before 2026-07-01 (the historical record \
             survives), not after it once recorded, and still as known before the record time: {revocation_ok}/3; the \
             eight flags verified false in every rendering: {}/{flag_checks}",
            flag_checks - problems.iter().filter(|(k, _)| k.1 == FLAGS.1).count()
        ),
    ));
    run.arith.push((r("known"), format!("mismatches {}; pass rule: 0", problems.len())));
    for (kind, detail) in problems {
        run.violations.push(violation(kind, detail));
    }
    run
}
