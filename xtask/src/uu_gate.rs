//! GATE-UU-01, M0 toy (plan P2.md:338, §7.3 ADR-CLAIM-06; GPR EM-08; OPEN-CLAIM-2): the `UnmodeledRisk` wrapper and
//! Good–Turing admission in `fconc_core::uu`.
//!
//! - FX-UU-GT-01. For iid geometric categories (p_k = 0.2 · 0.8^k) at n = 100, xtask computes E[GT] = Σ p_k (1 −
//!   p_k)^(n−1), the true E[M₀] = Σ p_k (1 − p_k)^n and the bias Σ p_k² (1 − p_k)^(n−1), which must round to the
//!   plan's 0.044814, 0.044370 and 0.000444, with the bias within the theorem bound 1/n. Then 10⁴ seeded samples of
//!   100 draws: each sample's estimate comes from `good_turing(n, n1)` and its true missing mass from the categories
//!   it did not see, and both means must lie within 4 standard errors of E[GT] and E[M₀].
//! - FX-UU-GT-02. A registered taxonomy with a passing stationarity check is admitted with estimate n1/n and the
//!   registered bound. A failed or unrun stationarity check, an observation classified under a second taxonomy
//!   edition (a mid-sample regrouping), and a taxonomy with no registration (OPEN-CLAIM-2's fail-closed default) each
//!   refuse 235.
//! - FX-UU-GT-03. One draw gives a singleton fraction of 1 against E[M₀] = 0.888889, and is refused below the
//!   registered n_min (235).
//! - FX-UU-COMBO-01. A climate `StressBound`, a legal `FlipMargin`, a sensor `RefClass` ε and an unknown-chemistry
//!   `SetValued` all survive into the rendered wrapper; a rendering that drops any one refuses 402; a wrapper with no
//!   component refuses 402; a `NotDecisionRelevant` whose robustness check did not run, or failed, refuses 236, and
//!   one that passed is accepted.
//! - Combination: under `UnionBound` an ε of 1/100 and a registered bound of 1/10 give 11/100, and 3/4 with 1/2 is
//!   capped at 1; under `MaxOf` they give 1/10; `NotCombinable` gives no single mass.

use std::collections::{BTreeMap, BTreeSet};

use fconc_core::blake3::ContentHash;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::exact::Rational;
use fconc_core::uu::{
    CheckResult, CombineRule, GoodTuringAdmission, GtRegistration, Key, Outcome, UnmodeledRisk, UuComponent,
    admit_missing_mass, good_turing,
};

use super::units_gate::Rng;
use super::{CheckRun, violation};

const ESTIMATE: (&str, &str, i32) = ("GATE-UU-01", "GoodTuringDiffers", 8);
const ADMISSION: (&str, &str, i32) = ("GATE-UU-01", "AdmissionMisjudged", 8);
const RENDER: (&str, &str, i32) = ("GATE-UU-01", "RenderedWrapperDropsComponent", 8);
const KNOWN: (&str, &str, i32) = ("GATE-UU-01", "KnownAnswerMismatch", 8);
// Refusals compared by number, with their exits.
const INADMISSIBLE: (u16, u8) = (235, 3);
const UNCHECKED: (u16, u8) = (236, 3);
const MISSING: (u16, u8) = (402, 3);

/// The pass rule's Monte Carlo samples.
pub const SAMPLES: u32 = 10_000;
/// The fixed seed of the samples.
pub const SEED: u64 = 0x0001_6700_5EED_0001;
/// The code whose behaviour this gate checks.
pub const SOURCES: [&str; 1] = ["crates/fconc-core/src/uu.rs"];

/// Admission under test.
pub type AdmitFn = dyn Fn(&GoodTuringAdmission, &[GtRegistration]) -> Result<UuComponent, RefusalCode>;
/// Rendering under test.
pub type RenderFn = dyn Fn(&UnmodeledRisk) -> Vec<String>;

/// The operations under test.
pub struct Uu<'a> {
    /// `admit_missing_mass`.
    pub admit: &'a AdmitFn,
    /// `UnmodeledRisk::render`.
    pub render: &'a RenderFn,
}

const N: u64 = 100;

fn key(n: u8) -> Key {
    Key(ContentHash([n; 32]))
}

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).expect("a nonzero denominator")
}

fn float(x: Rational) -> f64 {
    x.numerator() as f64 / x.denominator() as f64
}

fn p(k: usize) -> f64 {
    0.2 * 0.8_f64.powi(k as i32)
}

/// (E[GT], E[M₀], bias) at sample size `n`.
fn expectations(n: u64) -> (f64, f64, f64) {
    let (mut gt, mut m0, mut bias) = (0.0, 0.0, 0.0);
    for k in 0..2_000 {
        let q = p(k);
        let tail = (1.0 - q).powi(n as i32 - 1);
        gt += q * tail;
        m0 += q * tail * (1.0 - q);
        bias += q * q * tail;
    }
    (gt, m0, bias)
}

/// One geometric draw by inversion.
fn draw(rng: &mut Rng) -> usize {
    let u = ((rng.next_u64() >> 11) + 1) as f64 / (1_u64 << 53) as f64;
    (u.ln() / 0.8_f64.ln()).floor() as usize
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

    /// Records `what` refused with `want`; returns whether it was.
    fn refused<T>(
        &mut self,
        kind: (&'static str, &'static str, i32),
        what: &str,
        got: Result<T, RefusalCode>,
        want: (u16, u8),
    ) -> bool {
        match got {
            Err(c) if (c.number(), c.exit()) == want => true,
            Err(c) => {
                self.problem(kind, format!("{what} refused {} (exit {}), not {}", c.number(), c.exit(), want.0));
                false
            }
            Ok(_) => {
                self.problem(kind, format!("{what} was accepted"));
                false
            }
        }
    }
}

/// FX-UU-GT-01. Returns its line of arithmetic.
fn gt01(rng: &mut Rng, samples: u32, t: &mut Tally) -> String {
    let (egt, em0, bias) = expectations(N);
    let six = |x: f64| format!("{x:.6}");
    if six(egt) != "0.044814" || six(em0) != "0.044370" || six(bias) != "0.000444" || bias > 1.0 / N as f64 {
        t.problem(KNOWN, format!("E[GT] {}, E[M0] {}, bias {}: not the plan's values", six(egt), six(em0), six(bias)));
    }
    let (mut est, mut miss) = (Vec::new(), Vec::new());
    for _ in 0..samples {
        let mut counts: BTreeMap<usize, u32> = BTreeMap::new();
        for _ in 0..N {
            *counts.entry(draw(rng)).or_default() += 1;
        }
        let n1 = counts.values().filter(|c| **c == 1).count() as u64;
        match good_turing(N, n1) {
            Some(x) if x == r(i128::from(n1), i128::from(N)) => est.push(float(x)),
            other => {
                t.problem(ESTIMATE, format!("good_turing({N}, {n1}) = {other:?}, not {n1}/{N}"));
                est.push(n1 as f64 / N as f64);
            }
        }
        miss.push(1.0 - counts.keys().map(|k| p(*k)).sum::<f64>());
    }
    let stats = |xs: &[f64]| {
        let m = xs.iter().sum::<f64>() / xs.len() as f64;
        let var = xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (xs.len() as f64 - 1.0);
        (m, (var / xs.len() as f64).sqrt())
    };
    let ((me, se), (mm, sm)) = (stats(&est), stats(&miss));
    let (ze, zm) = ((me - egt) / se, (mm - em0) / sm);
    if ze.abs() > 4.0 || zm.abs() > 4.0 {
        t.problem(ESTIMATE, format!("sample means {me:.6} (z {ze:.2}) and {mm:.6} (z {zm:.2}) miss E[GT] and E[M0]"));
    }
    format!(
        "FX-UU-GT-01: geometric p_k = 0.2·0.8^k at n = {N}: E[GT] {}, E[M0] {}, bias {} ≤ 1/n = 0.01; {samples} seeded \
         samples: mean estimate {me:.6} (z {ze:.2}), mean true missing mass {mm:.6} (z {zm:.2}); pass rule: the plan's \
         three values, |z| ≤ 4",
        six(egt),
        six(em0),
        six(bias)
    )
}

fn design(n: u64, n1: u64, outcome: Outcome, editions: &[u8]) -> GoodTuringAdmission {
    GoodTuringAdmission {
        taxonomy: key(1),
        frame: key(2),
        exposure: key(3),
        detection: key(4),
        stationarity: CheckResult { check: key(5), outcome },
        editions: editions.iter().map(|e| key(*e)).collect::<BTreeSet<_>>(),
        n,
        n1,
    }
}

/// FX-UU-GT-02 and -03. Returns their lines of arithmetic.
fn admission(u: &Uu<'_>, t: &mut Tally) -> Vec<(String, String)> {
    let registry = [GtRegistration { taxonomy: key(1), n_min: 30, bound: r(1, 10) }];
    let good = design(N, 4, Outcome::Passed, &[1]);
    let admitted = matches!((u.admit)(&good, &registry),
        Ok(UuComponent::MissingMass { estimate, bound, .. }) if estimate == r(1, 25) && bound == r(1, 10));
    if !admitted {
        t.problem(
            ADMISSION,
            "a registered, stationary, single-edition sample of 100 was not admitted at 1/25".to_owned(),
        );
    }
    let mut hit = 0;
    for (what, gt, reg) in [
        ("a failed stationarity check", design(N, 4, Outcome::Failed, &[1]), &registry[..]),
        ("an unrun stationarity check", design(N, 4, Outcome::NotRun, &[1]), &registry[..]),
        ("a mid-sample regrouping", design(N, 4, Outcome::Passed, &[1, 6]), &registry[..]),
        ("no registration for the taxonomy", design(N, 4, Outcome::Passed, &[1]), &[][..]),
    ] {
        hit += u32::from(t.refused(ADMISSION, &format!("FX-UU-GT-02: {what}"), (u.admit)(&gt, reg), INADMISSIBLE));
    }
    let (_, em0_1, _) = expectations(1);
    let one = good_turing(1, 1);
    if one != Some(r(1, 1)) || format!("{em0_1:.6}") != "0.888889" {
        t.problem(KNOWN, format!("FX-UU-GT-03: one draw gives {one:?} against E[M0] {em0_1:.6}"));
    }
    let below = t.refused(
        ADMISSION,
        "FX-UU-GT-03: one draw below n_min 30",
        (u.admit)(&design(1, 1, Outcome::Passed, &[1]), &registry),
        INADMISSIBLE,
    );
    vec![
        (
            "gt02".to_owned(),
            format!(
                "FX-UU-GT-02: a registered, stationary, single-edition sample of 100 with 4 singletons admitted at \
                 1/25 with bound 1/10: {admitted}; a failed or unrun stationarity check, a regrouped taxonomy and an \
                 unregistered taxonomy refused 235 (exit 3): {hit}/4"
            ),
        ),
        (
            "gt03".to_owned(),
            format!("FX-UU-GT-03: one draw gives 1 against E[M0] {em0_1:.6}; refused 235 below n_min 30: {below}"),
        ),
    ]
}

/// FX-UU-COMBO-01 and the combination rules. Returns their lines of arithmetic.
fn combo(u: &Uu<'_>, t: &mut Tally) -> Vec<(String, String)> {
    let gaps = vec![
        UuComponent::StressBound { scenario: key(10), bound: "climate: 1-in-50-year heat, kiln output -6%".to_owned() },
        UuComponent::FlipMargin { input: key(11), threshold_q: 1_250, decision: key(12) },
        UuComponent::RefClass { class: key(13), eps: r(1, 100) },
        UuComponent::SetValued { set: key(14) },
    ];
    let mut kept = false;
    let mut dropped = 0;
    match UnmodeledRisk::new(gaps.clone(), CombineRule::NotCombinable) {
        Ok(w) => {
            let rendered = (u.render)(&w);
            kept = w.verify_rendered(&rendered).is_ok();
            if !kept {
                t.problem(RENDER, "FX-UU-COMBO-01: the rendered wrapper drops a component".to_owned());
            }
            for (i, gap) in gaps.iter().enumerate() {
                let mut less = rendered.clone();
                less.retain(|line| *line != gap.render());
                dropped += u32::from(t.refused(
                    KNOWN,
                    &format!("a rendering without component {i}"),
                    w.verify_rendered(&less),
                    MISSING,
                ));
            }
        }
        Err(c) => t.problem(KNOWN, format!("FX-UU-COMBO-01: the four-gap wrapper refused {}", c.number())),
    }
    let robust = |outcome| UuComponent::NotDecisionRelevant { robustness: CheckResult { check: key(15), outcome } };
    let mut refused = 0;
    refused += u32::from(t.refused(
        KNOWN,
        "a wrapper with no component",
        UnmodeledRisk::new(vec![], CombineRule::MaxOf),
        MISSING,
    ));
    refused += u32::from(t.refused(
        KNOWN,
        "NotDecisionRelevant with an unrun check",
        UnmodeledRisk::new(vec![robust(Outcome::NotRun)], CombineRule::MaxOf),
        UNCHECKED,
    ));
    refused += u32::from(t.refused(
        KNOWN,
        "NotDecisionRelevant with a failed check",
        UnmodeledRisk::new(vec![robust(Outcome::Failed)], CombineRule::MaxOf),
        UNCHECKED,
    ));
    let passed = UnmodeledRisk::new(vec![robust(Outcome::Passed)], CombineRule::MaxOf).is_ok();
    if !passed {
        t.problem(KNOWN, "NotDecisionRelevant with a passed check was refused".to_owned());
    }
    let registry = [GtRegistration { taxonomy: key(1), n_min: 30, bound: r(1, 10) }];
    let mm = admit_missing_mass(&design(N, 4, Outcome::Passed, &[1]), &registry);
    let mass = |eps: Rational, extra: Option<UuComponent>, rule| {
        let mut c = vec![UuComponent::RefClass { class: key(13), eps }];
        c.extend(extra);
        UnmodeledRisk::new(c, rule).ok().and_then(|w| w.mass())
    };
    let big = UuComponent::RefClass { class: key(16), eps: r(1, 2) };
    let union = mass(r(1, 100), mm.clone().ok(), CombineRule::UnionBound);
    let capped = mass(r(3, 4), Some(big), CombineRule::UnionBound);
    let max = mass(r(1, 100), mm.clone().ok(), CombineRule::MaxOf);
    let none = mass(r(1, 100), mm.ok(), CombineRule::NotCombinable);
    if union != Some(r(11, 100)) || capped != Some(r(1, 1)) || max != Some(r(1, 10)) || none.is_some() {
        t.problem(KNOWN, format!("masses: union {union:?}, capped {capped:?}, max {max:?}, not combinable {none:?}"));
    }
    vec![
        (
            "combo".to_owned(),
            format!(
                "FX-UU-COMBO-01: climate StressBound, legal FlipMargin, sensor RefClass ε and unknown-chemistry \
                 SetValued all in the rendered wrapper: {kept}; a rendering without any one refused 402 (exit 3): \
                 {dropped}/4; no component refused 402 and NotDecisionRelevant with an unrun or failed check refused \
                 236: {refused}/3; with a passed check accepted: {passed}"
            ),
        ),
        (
            "combine".to_owned(),
            format!(
                "combination: UnionBound of ε 1/100 and bound 1/10 = {}, of 3/4 and 1/2 = {} (capped); MaxOf = {}; \
                 NotCombinable gives no single mass: {}",
                union.map_or_else(|| "none".to_owned(), |m| m.to_string()),
                capped.map_or_else(|| "none".to_owned(), |m| m.to_string()),
                max.map_or_else(|| "none".to_owned(), |m| m.to_string()),
                none.is_none()
            ),
        ),
    ]
}

/// GATE-UU-01's M0 toy on `fconc_core::uu`, with `samples` Monte Carlo samples.
#[must_use]
pub fn check_uu(seed: u64, samples: u32) -> CheckRun {
    check_uu_with(seed, samples, &Uu { admit: &admit_missing_mass, render: &UnmodeledRisk::render })
}

/// [`check_uu`] with admission and rendering made through `u`.
#[must_use]
pub fn check_uu_with(seed: u64, samples: u32, u: &Uu<'_>) -> CheckRun {
    let mut run = CheckRun::default();
    let mut t = Tally::default();
    let mut rng = Rng(seed);
    run.steps.push(("gt".to_owned(), format!("{samples} seeded geometric samples of {N}")));
    run.arith.push(("gt01".to_owned(), gt01(&mut rng, samples, &mut t)));
    run.arith.extend(admission(u, &mut t));
    run.arith.extend(combo(u, &mut t));
    run.arith.push((
        "known".to_owned(),
        format!(
            "estimates differing {}, admissions misjudged {}, renderings dropping a component {}, known answers \
             differing {}; pass rule: all 0",
            t.n(ESTIMATE),
            t.n(ADMISSION),
            t.n(RENDER),
            t.n(KNOWN)
        ),
    ));
    for (kind, detail) in t.problems {
        run.violations.push(violation(kind, detail));
    }
    run
}
