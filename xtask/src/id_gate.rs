//! GATE-ID-CONF-01, M0 (plan P2.md:891, §9.6 ADR-ID-08; GPR EM-22, A01; IR-20): the identity evidence score in
//! `fconc_core::identity`, against the plan's worked example and xtask's own implementation of its formula.
//!
//! - The formula, twice: on 10⁵ seeded evidence sets (1–6 items over the five facets, both polarities, the plan's
//!   ASSUMED weights and strengths, three clusters, τ of none, 1, 3 or 10 years, and some dispositions) the module's
//!   exact c_against must equal xtask's exact product, its quantized c_for and score must equal xtask's within 10⁻¹²,
//!   and its state must follow θ_conflict = 2/5 exactly and θ_stale = 0.30 with the 10⁻⁹ threshold-adjacent band. A
//!   third of the as-of dates come before some of the evidence, which must then change nothing.
//! - FX-ID-CONF-01: no evidence scores 0, and on the same sets aging alone never raises a score.
//! - FX-ID-CONF-02: MSHA id (0.6) + NEI ≤ 1 km name (0.45) gives 0.78, + DOT id 0.89, + GHGRP id 0.956; an ECHO row in
//!   the GHGRP cluster leaves 0.956 (independently it would be 0.978).
//! - FX-ID-CONF-03: an MSHA coordinate 3 km away naming another site contradicts at 0.6 × 0.7 = 0.42 ≥ 0.40: the link
//!   is `Conflicted` with score 0.956 × 0.58 = 0.5545.
//! - FX-ID-CONF-04: with id-key Link items undecayed and the NEI item at τ = 10 y, the Link score is 0.933 at 10 y and
//!   0.920 (≥ 0.90) at 50 y; a lone MSHA status record (0.6, τ = 1 y) scores 0.60 at age 0 and 0.22 at one year, is
//!   `Known` at 0.68 y and `Stale` at 0.70 y, since ln 2 years after its observation.
//! - FX-ID-CONF-05: on the same sets, raising any supporting item's strength never lowers the score.
//! - FX-ID-CONF-06: the 0.42 contradiction aged 10 y with no disposition stays `Conflicted`, with c_against 0.42 and
//!   score 0.5413 ≤ 0.5545; a reviewer's disposition lifts it to `Known`.

use std::collections::BTreeMap;

use fconc_core::blake3::ContentHash;
use fconc_core::identity::{
    ClusterId, Disposition, FacetScore, FacetState, IdentityError, IdentityEvidence, IdentityFacet, Polarity, YEAR_US,
    score,
};
use fconc_core::ids::{IdMint, SourceId};
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::exact::Rational;

use super::units_gate::Rng;
use super::{CheckRun, violation};

const FORMULA: (&str, &str, i32) = ("GATE-ID-CONF-01", "ScoreDiffersFromFormula", 8);
const PROPERTY: (&str, &str, i32) = ("GATE-ID-CONF-01", "ScorePropertyBroken", 8);
const KNOWN: (&str, &str, i32) = ("GATE-ID-CONF-01", "KnownAnswerMismatch", 8);

/// The pass rule's random evidence sets.
pub const SETS: u32 = 100_000;
/// The fixed seed of the sets.
pub const SEED: u64 = 0x1DC0_0001_5EED_0001;
/// The code whose behaviour this gate checks.
pub const SOURCES: [&str; 1] = ["crates/fconc-core/src/identity.rs"];

/// The score under test.
pub type ScoreFn =
    dyn Fn(&[IdentityEvidence], IdentityFacet, ConcreteTime, &[Disposition]) -> Result<FacetScore, IdentityError>;

const FACETS: [IdentityFacet; 5] = [
    IdentityFacet::Link,
    IdentityFacet::Existence,
    IdentityFacet::OperatingStatus,
    IdentityFacet::Capacity,
    IdentityFacet::Controller,
];

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).expect("a nonzero denominator")
}

fn weights() -> [Rational; 5] {
    [r(3, 5), r(1, 2), r(1, 2), r(3, 5), r(1, 5)]
}

fn strengths() -> [Rational; 4] {
    [r(1, 1), r(9, 10), r(7, 10), r(2, 5)]
}

fn tau(years: i64) -> Option<Span> {
    Some(Span(years * YEAR_US))
}

fn taus() -> [Option<Span>; 4] {
    [None, tau(1), tau(3), tau(10)]
}

fn years(y: f64) -> ConcreteTime {
    ConcreteTime((y * YEAR_US as f64).round() as i64)
}

fn fl(x: Rational) -> f64 {
    x.numerator() as f64 / x.denominator() as f64
}

fn cluster(n: u64) -> ClusterId {
    let mut b = [0_u8; 32];
    b[..8].copy_from_slice(&n.to_be_bytes());
    ClusterId(ContentHash(b))
}

/// xtask's implementation of the plan's formula (P2 §9.6): `(c_for, exact c_against)`.
fn formula(
    items: &[IdentityEvidence],
    facet: IdentityFacet,
    at: ConcreteTime,
    disp: &[Disposition],
) -> (f64, Rational) {
    let mut support: BTreeMap<ClusterId, f64> = BTreeMap::new();
    let mut against: BTreeMap<ClusterId, Rational> = BTreeMap::new();
    for e in items.iter().filter(|e| e.facet == facet && e.observed <= at) {
        let base = e.weight.checked_mul(e.strength).expect("small");
        if e.polarity == Polarity::Contradicts {
            if !disp.iter().any(|d| d.cluster == e.cluster && d.at <= at) {
                let slot = against.entry(e.cluster).or_insert(r(0, 1));
                *slot = (*slot).max(base);
            }
            continue;
        }
        let age = (at.0 - e.observed.0) as f64;
        let ei = e.tau.map_or(fl(base), |t| fl(base) * (-age / t.0 as f64).exp());
        let slot = support.entry(e.cluster).or_insert(0.0);
        *slot = slot.max(ei);
    }
    let c_for = 1.0 - support.values().map(|e| 1.0 - e).product::<f64>();
    let keep = against
        .values()
        .fold(r(1, 1), |acc, e| acc.checked_mul(r(1, 1).checked_sub(*e).expect("small")).expect("small"));
    (c_for, r(1, 1).checked_sub(keep).expect("small"))
}

fn random_set(rng: &mut Rng, source: SourceId) -> (Vec<IdentityEvidence>, Vec<Disposition>) {
    let pick = |rng: &mut Rng, n: usize| rng.range(0, n as i128 - 1) as usize;
    let items: Vec<IdentityEvidence> = (0..rng.range(1, 6))
        .map(|_| IdentityEvidence {
            facet: FACETS[pick(rng, 5)],
            source,
            cluster: cluster(rng.range(0, 2) as u64),
            polarity: if rng.range(0, 4) == 0 { Polarity::Contradicts } else { Polarity::Supports },
            weight: weights()[pick(rng, 5)],
            strength: strengths()[pick(rng, 4)],
            observed: years(rng.range(0, 5_000) as f64 / 1_000.0),
            tau: taus()[pick(rng, 4)],
        })
        .collect();
    let dispositions = if rng.range(0, 3) == 0 {
        vec![Disposition { cluster: cluster(rng.range(0, 2) as u64), at: years(rng.range(0, 8_000) as f64 / 1_000.0) }]
    } else {
        vec![]
    };
    (items, dispositions)
}

#[derive(Default)]
struct Tally {
    problems: Vec<((&'static str, &'static str, i32), String)>,
    counts: BTreeMap<&'static str, u32>,
}

impl Tally {
    fn problem(&mut self, kind: (&'static str, &'static str, i32), detail: String) {
        let n = self.counts.entry(kind.1).or_default();
        *n += 1;
        if *n <= 5 {
            self.problems.push((kind, detail));
        }
    }

    fn n(&self, kind: (&str, &str, i32)) -> u32 {
        self.counts.get(kind.1).copied().unwrap_or(0)
    }
}

fn val(s: &FacetScore) -> f64 {
    fl(FacetScore::value(&s.score))
}

/// The random sets: the formula, FX-ID-CONF-01's aging and -05's monotonicity. Returns the count of sets.
fn sets(rng: &mut Rng, f: &ScoreFn, t: &mut Tally, n: u32, source: SourceId) -> u32 {
    for k in 0..n {
        let (items, disp) = random_set(rng, source);
        let facet = items[0].facet;
        // Evidence is observed in the first five years, so a third of these dates come before some of it.
        let t1 = years(rng.range(0, 15_000) as f64 / 1_000.0);
        let t2 = ConcreteTime(t1.0 + years(rng.range(1, 20_000) as f64 / 1_000.0).0);
        let Ok(got) = f(&items, facet, t1, &disp) else {
            t.problem(FORMULA, format!("set {k}: the module refused valid evidence"));
            continue;
        };
        let (c_for, c_against) = formula(&items, facet, t1, &disp);
        let want = c_for * (1.0 - fl(c_against));
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-12;
        if got.c_against != c_against || !close(fl(FacetScore::value(&got.c_for)), c_for) || !close(val(&got), want) {
            t.problem(
                FORMULA,
                format!(
                    "set {k}: module ({}, {}, {}) vs formula ({c_for}, {c_against}, {want})",
                    fl(FacetScore::value(&got.c_for)),
                    got.c_against,
                    val(&got)
                ),
            );
        }
        let seen = |e: &&IdentityEvidence| e.facet == facet && e.observed <= t1;
        let decays = items.iter().filter(seen).any(|e| e.polarity == Polarity::Supports && e.tau.is_some());
        let conflict = c_against >= r(2, 5);
        let adjacent = decays && (want - 0.30).abs() <= 1e-9;
        let state_ok = match got.state {
            FacetState::Conflicted => conflict,
            FacetState::Indeterminate => !conflict && adjacent,
            FacetState::Stale { .. } => !conflict && !adjacent && decays && want < 0.30,
            FacetState::Known => !(conflict || adjacent || (decays && want < 0.30)),
        };
        if !state_ok {
            t.problem(FORMULA, format!("set {k}: state {:?} with c_against {c_against}, score {want}", got.state));
        }
        // FX-ID-CONF-01: aging alone (no new observation after t1) never raises the score.
        let between = |at: ConcreteTime| at > t1 && at <= t2;
        let news = disp.iter().any(|d| between(d.at)) || items.iter().any(|e| between(e.observed));
        if let Ok(later) = f(&items, facet, t2, &disp)
            && val(&later) > val(&got) + 1e-12
            && !news
        {
            t.problem(PROPERTY, format!("set {k}: aging raised the score from {} to {}", val(&got), val(&later)));
        }
        // FX-ID-CONF-05: raising a supporting item's strength never lowers the score.
        if let Some(i) = items.iter().position(|e| e.facet == facet && e.polarity == Polarity::Supports) {
            let mut stronger = items.clone();
            stronger[i].strength = r(1, 1);
            if f(&stronger, facet, t1, &disp).is_ok_and(|s| val(&s) < val(&got) - 1e-12) {
                t.problem(PROPERTY, format!("set {k}: raising a supporting item's strength lowered the score"));
            }
        }
    }
    n
}

fn item(
    source: SourceId,
    n: u64,
    facet: IdentityFacet,
    polarity: Polarity,
    w: Rational,
    s: Rational,
    tau: Option<Span>,
) -> IdentityEvidence {
    IdentityEvidence { facet, source, cluster: cluster(n), polarity, weight: w, strength: s, observed: years(0.0), tau }
}

fn check(t: &mut Tally, what: &str, got: String, want: &str) {
    if got != want {
        t.problem(KNOWN, format!("{what}: {got}, plan {want}"));
    }
}

/// FX-ID-CONF-01..06's fixed answers. Returns their lines of arithmetic.
fn fixtures(f: &ScoreFn, t: &mut Tally, source: SourceId) -> Vec<(String, String)> {
    use IdentityFacet::{Link, OperatingStatus};
    use Polarity::{Contradicts, Supports};
    let p = |x: f64, places: usize| format!("{x:.places$}");
    let run = |items: &[IdentityEvidence], facet, at, d: &[Disposition]| f(items, facet, at, d).ok();
    let none = run(&[], Link, years(1.0), &[]).map_or(f64::NAN, |s| val(&s));
    check(t, "FX-ID-CONF-01 no evidence", p(none, 6), "0.000000");
    let msha = item(source, 1, Link, Supports, r(3, 5), r(1, 1), None);
    let nei = item(source, 2, Link, Supports, r(1, 2), r(9, 10), tau(10));
    let dot = item(source, 3, Link, Supports, r(1, 2), r(1, 1), None);
    let ghgrp = item(source, 4, Link, Supports, r(3, 5), r(1, 1), None);
    let echo = item(source, 4, Link, Supports, r(1, 2), r(1, 1), None);
    let contra = item(source, 5, Link, Contradicts, r(3, 5), r(7, 10), None);
    let at0 = years(0.0);
    let s = |items: &[IdentityEvidence], at| run(items, Link, at, &[]).map_or(f64::NAN, |x| val(&x));
    let (two, three, four) = (s(&[msha, nei], at0), s(&[msha, nei, dot], at0), s(&[msha, nei, dot, ghgrp], at0));
    check(t, "FX-ID-CONF-02 two clusters", p(two, 2), "0.78");
    check(t, "FX-ID-CONF-02 three clusters", p(three, 2), "0.89");
    check(t, "FX-ID-CONF-02 four clusters", p(four, 3), "0.956");
    let with_echo = s(&[msha, nei, dot, ghgrp, echo], at0);
    if with_echo.to_bits() != four.to_bits() {
        t.problem(KNOWN, format!("FX-ID-CONF-02: an ECHO copy in the GHGRP cluster moved 0.956 to {with_echo}"));
    }
    let conflicted = run(&[msha, nei, dot, ghgrp, contra], Link, at0, &[]);
    let c_score = conflicted.as_ref().map_or(f64::NAN, val);
    check(t, "FX-ID-CONF-03 score", p(c_score, 4), "0.5545");
    let c_state = conflicted.as_ref().map(|c| c.state);
    if c_state != Some(FacetState::Conflicted) {
        t.problem(KNOWN, format!("FX-ID-CONF-03: state {c_state:?}, not Conflicted"));
    }
    let ten = s(&[msha, nei, dot, ghgrp], years(10.0));
    let fifty = s(&[msha, nei, dot, ghgrp], years(50.0));
    check(t, "FX-ID-CONF-04 Link at 10 y", p(ten, 3), "0.933");
    check(t, "FX-ID-CONF-04 Link at 50 y", p(fifty, 3), "0.920");
    let status = [item(source, 6, OperatingStatus, Supports, r(3, 5), r(1, 1), tau(1))];
    let st = |y: f64| run(&status, OperatingStatus, years(y), &[]);
    let (s0, s1) = (st(0.0).map_or(f64::NAN, |x| val(&x)), st(1.0).map_or(f64::NAN, |x| val(&x)));
    check(t, "FX-ID-CONF-04 status at 0 y", p(s0, 2), "0.60");
    check(t, "FX-ID-CONF-04 status at 1 y", p(s1, 2), "0.22");
    let ln2 = years(2_f64.ln()).0;
    let early = st(0.68).map(|x| x.state);
    let since_ok =
        matches!(st(0.70).map(|x| x.state), Some(FacetState::Stale { since }) if (since.0 - ln2).abs() <= 60_000_000);
    if early != Some(FacetState::Known) || !since_ok {
        t.problem(KNOWN, format!("FX-ID-CONF-04: status at 0.68 y {early:?}, Stale from ln 2 y at 0.70 y: {since_ok}"));
    }
    let aged = run(&[msha, nei, dot, ghgrp, contra], Link, years(10.0), &[]);
    let lifted = run(
        &[msha, nei, dot, ghgrp, contra],
        Link,
        years(10.0),
        &[Disposition { cluster: cluster(5), at: years(9.0) }],
    );
    let (a_against, a_score) = aged.as_ref().map_or((f64::NAN, f64::NAN), |a| (fl(a.c_against), val(a)));
    check(t, "FX-ID-CONF-06 c_against at 10 y", p(a_against, 2), "0.42");
    check(t, "FX-ID-CONF-06 score at 10 y", p(a_score, 4), "0.5413");
    let (a_state, l_state) = (aged.as_ref().map(|a| a.state), lifted.as_ref().map(|l| l.state));
    if a_state != Some(FacetState::Conflicted) || a_score > c_score || l_state != Some(FacetState::Known) {
        t.problem(KNOWN, format!("FX-ID-CONF-06: aged {a_state:?}, lifted by a disposition {l_state:?}"));
    }
    let named = |x: Option<FacetState>| x.map_or_else(|| "refused".to_owned(), |s| format!("{s:?}"));
    vec![
        (
            "ex02".to_owned(),
            format!(
                "FX-ID-CONF-01/02: no evidence scores {}; MSHA id + NEI ≤ 1 km name {}, + DOT id {}, + GHGRP id {}; \
                 an ECHO copy in the GHGRP cluster leaves {}",
                p(none, 3),
                p(two, 2),
                p(three, 2),
                p(four, 3),
                p(with_echo, 3)
            ),
        ),
        (
            "ex03".to_owned(),
            format!(
                "FX-ID-CONF-03: a 0.42 contradiction gives {} at {}; FX-ID-CONF-06: aged 10 y with no disposition {}, \
                 c_against {}, score {} ≤ {}; a reviewer's disposition lifts it to {}",
                named(c_state),
                p(c_score, 4),
                named(a_state),
                p(a_against, 2),
                p(a_score, 4),
                p(c_score, 4),
                named(l_state)
            ),
        ),
        (
            "ex04".to_owned(),
            format!(
                "FX-ID-CONF-04: Link at 10 y {} and at 50 y {} (≥ 0.90); a lone MSHA status record {} at 0 y and {} \
                 at 1 y, {} at 0.68 y and Stale ln 2 y after its observation: {since_ok}",
                p(ten, 3),
                p(fifty, 3),
                p(s0, 2),
                p(s1, 2),
                named(early)
            ),
        ),
    ]
}

/// GATE-ID-CONF-01 on `fconc_core::identity`, with `n` random evidence sets.
#[must_use]
pub fn check_id_conf(seed: u64, n: u32) -> CheckRun {
    check_id_conf_with(seed, n, &score)
}

/// [`check_id_conf`] with the score made through `f`.
#[must_use]
pub fn check_id_conf_with(seed: u64, n: u32, f: &ScoreFn) -> CheckRun {
    let mut run = CheckRun::default();
    let mut t = Tally::default();
    let source: SourceId = IdMint::new(0x1D).and_then(|mut m| m.mint()).expect("a fresh id");
    let mut rng = Rng(seed);
    run.steps.push(("sets".to_owned(), format!("{n} seeded evidence sets")));
    let count = sets(&mut rng, f, &mut t, n, source);
    run.arith.push((
        "sets".to_owned(),
        format!(
            "{count} seeded evidence sets, seed {seed:#018x}: scores or states differing from xtask's formula {}; \
             FX-ID-CONF-01 aging that raised a score and FX-ID-CONF-05 a stronger supporting item that lowered one {}; \
             pass rule: 0, 0",
            t.n(FORMULA),
            t.n(PROPERTY)
        ),
    ));
    run.arith.extend(fixtures(f, &mut t, source));
    run.arith.push(("known".to_owned(), format!("fixture mismatches {}; pass rule: 0", t.n(KNOWN))));
    for (kind, detail) in t.problems {
        run.violations.push(violation(kind, detail));
    }
    run
}
