//! GATE-TWIN-IDENT-01, M0 toy (plan P5B.md:1232, §34 identifiability, INV-TWIN-7; GPR A02; IR-20): identifiability
//! is not contraction, in `fconc_core::twin`.
//!
//! Two plants A and B (capacities 1,500 and 1,200 kt) under one exact district total T = 2,000 kt, and a third plant C
//! with its own noisy disclosure. Every status is asked under every prior; the status must never move. Under each,
//! xtask prints the posterior interval (mean ± 2 sd) beside the status:
//!
//! - FX-TWIN-IDENT-01: the sum is `IdentifiedFunctional`, A − B an `UnidentifiedDirection` (nullspace (−1, 1, 0)), and
//!   A and B `PartiallyIdentifiedSet`s [800, 1,500] and [500, 1,200] = [max(0, T − cap_other), min(cap, T)]. A ±1%
//!   prior on A's share narrows A's posterior to sd ≈ 20 kt (Var(post) against the diffuse prior's Var ≈ 0.0016) and
//!   changes no status.
//! - FX-TWIN-IDENT-02: a ρ_AB = −0.99 prior changes no status.
//! - FX-TWIN-IDENT-03: rescaling to short tons (× 10⁸ / 90,718,474, exact) and to shares of T changes no status and
//!   scales the bounds exactly.
//! - FX-TWIN-IDENT-04: uniform-share, capacity-proportional and CO₂-proportional priors give one feasible set and three
//!   printed intervals.
//! - FX-TWIN-IDENT-05: the total through two distributors (one provenance cluster) is fitted once: the posterior equals
//!   the one-disclosure posterior, and differs from counting it twice.
//! - FX-TWIN-IDENT-06: plant C, with an informative audited prior (variance 100) and its own disclosure (noise variance
//!   1,900), is `IdentifiedFunctional` while var_ratio = 0.95.

use std::collections::BTreeSet;

use fconc_core::blake3::ContentHash;
use fconc_core::twin::{DataIdentifiability, Disclosure, GaussianPrior, PosteriorContraction, Problem};
use fconc_core::units::exact::Rational;

use super::{CheckRun, violation};

const STATUS: (&str, &str, i32) = ("GATE-TWIN-IDENT-01", "IdentifiabilityWrong", 8);
const PRIOR: (&str, &str, i32) = ("GATE-TWIN-IDENT-01", "StatusMovedByPrior", 8);
const CLUSTER: (&str, &str, i32) = ("GATE-TWIN-IDENT-01", "ClusterFittedTwice", 8);
const KNOWN: (&str, &str, i32) = ("GATE-TWIN-IDENT-01", "KnownAnswerMismatch", 8);

/// The code whose behaviour this gate checks.
pub const SOURCES: [&str; 2] = [
    "crates/fconc-core/src/twin.rs",
    "crates/fconc-core/src/twin/bounds.rs",
];

/// The status under test; the prior is offered so that a rule which reads it can be planted.
pub type StatusFn = dyn Fn(&Problem, &[Rational], &GaussianPrior) -> Option<DataIdentifiability>;

type Problems = Vec<((&'static str, &'static str, i32), String)>;

fn q(n: i128) -> Rational {
    Rational::from_integer(n)
}

fn h(n: u8) -> ContentHash {
    ContentHash([n; 32])
}

fn fl(x: Rational) -> f64 {
    x.numerator() as f64 / x.denominator() as f64
}

fn total(value: Rational, noise_var: i128, cluster: u8) -> Disclosure {
    Disclosure { coefficients: vec![q(1), q(1), q(0)], value, noise_var: q(noise_var), cluster: h(cluster) }
}

/// A prior with means, variances and the A–B correlation `rho_ab` in hundredths.
fn prior(mean: [i128; 3], var: [i128; 3], rho_ab_hundredths: i128, family: u8) -> GaussianPrior {
    let mut covariance = vec![q(0); 9];
    for i in 0..3 {
        covariance[i * 3 + i] = q(var[i]);
    }
    // ρ·sd_A·sd_B with equal A and B variances is ρ·var_A.
    let ab = Rational::new(rho_ab_hundredths * var[0], 100).expect("nonzero");
    covariance[1] = ab;
    covariance[3] = ab;
    GaussianPrior { mean: mean.iter().map(|m| q(*m)).collect(), covariance, family: h(family) }
}

fn label(s: &DataIdentifiability) -> String {
    match s {
        DataIdentifiability::IdentifiedFunctional => "IdentifiedFunctional".to_owned(),
        DataIdentifiability::PartiallyIdentifiedSet { lo, hi } => format!("PartiallyIdentifiedSet [{lo}, {hi}]"),
        DataIdentifiability::UnidentifiedDirection { nullspace } => {
            let v: Vec<String> =
                nullspace.iter().map(|b| b.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")).collect();
            format!("UnidentifiedDirection ({})", v.join("; "))
        }
    }
}

fn sd(p: &PosteriorContraction) -> f64 {
    fl(PosteriorContraction::value(&p.sd))
}

fn mean(p: &PosteriorContraction) -> f64 {
    fl(PosteriorContraction::value(&p.mean))
}

/// GATE-TWIN-IDENT-01's M0 toy on `fconc_core::twin`.
#[must_use]
pub fn check_twin_ident() -> CheckRun {
    check_twin_ident_with(&|p, c, _| p.identifiability(c).ok())
}

/// [`check_twin_ident`] with the status made through `status`.
#[must_use]
pub fn check_twin_ident_with(status: &StatusFn) -> CheckRun {
    let mut run = CheckRun::default();
    let mut problems: Problems = Vec::new();
    let mut lines: Vec<(String, String)> = Vec::new();
    let caps = vec![q(1_500), q(1_200), q(1_000)];
    let c_own = Disclosure { coefficients: vec![q(0), q(0), q(1)], value: q(600), noise_var: q(1_900), cluster: h(9) };
    let base = Problem { capacities: caps.clone(), disclosures: vec![total(q(2_000), 0, 1), c_own.clone()] };
    let fns: [(&str, Vec<Rational>); 4] = [
        ("A + B", vec![q(1), q(1), q(0)]),
        ("A − B", vec![q(1), q(-1), q(0)]),
        ("A", vec![q(1), q(0), q(0)]),
        ("B", vec![q(0), q(1), q(0)]),
    ];
    let diffuse = prior([1_000, 1_000, 600], [250_000, 250_000, 100], 0, 10);
    let mut share = prior([1_200, 800, 600], [400, 250_000, 100], 0, 11);
    share.covariance[1] = q(0);
    share.covariance[3] = q(0);
    let anti = prior([1_000, 1_000, 600], [250_000, 250_000, 100], -99, 12);
    let uniform = prior([1_000, 1_000, 600], [160_000, 160_000, 100], 0, 13);
    let by_capacity = GaussianPrior {
        mean: vec![
            Rational::new(2_000 * 1_500, 2_700).expect("nonzero"),
            Rational::new(2_000 * 1_200, 2_700).expect("nonzero"),
            q(600),
        ],
        ..prior([0, 0, 600], [160_000, 160_000, 100], 0, 14)
    };
    let by_co2 = prior([1_100, 900, 600], [160_000, 160_000, 100], 0, 15);
    let priors = [&diffuse, &share, &anti, &uniform, &by_capacity, &by_co2];
    let expected = [
        DataIdentifiability::IdentifiedFunctional,
        DataIdentifiability::UnidentifiedDirection { nullspace: vec![vec![q(-1), q(1), q(0)]] },
        DataIdentifiability::PartiallyIdentifiedSet { lo: q(800), hi: q(1_500) },
        DataIdentifiability::PartiallyIdentifiedSet { lo: q(500), hi: q(1_200) },
    ];
    // FX-01 and FX-02: the expected statuses, and none moves under any of the six priors.
    for ((name, c), want) in fns.iter().zip(&expected) {
        let seen: BTreeSet<String> = priors.iter().filter_map(|p| status(&base, c, p)).map(|s| label(&s)).collect();
        match seen.len() {
            1 if seen.contains(&label(want)) => {}
            1 => problems.push((STATUS, format!("FX-TWIN-IDENT-01 {name}: {seen:?}, plan {}", label(want)))),
            _ => {
                problems.push((PRIOR, format!("FX-TWIN-IDENT-01/02 {name}: the status moved with the prior: {seen:?}")))
            }
        }
    }
    let a = &fns[2].1;
    let a_share = base.contraction(a, &share).ok();
    let a_sd = a_share.as_ref().map_or(f64::NAN, sd);
    let against_diffuse = a_sd * a_sd / 250_000.0;
    if (a_sd - 20.0).abs() >= 1.0 {
        problems.push((KNOWN, format!("FX-TWIN-IDENT-01: A's posterior sd under the ±1% share prior is {a_sd}")));
    }
    lines.push((
        "ident01".to_owned(),
        format!(
            "FX-TWIN-IDENT-01: under 6 priors, A + B {}, A − B {}, A {}, B {}; the ±1% share prior narrows A's \
             posterior to sd {a_sd:.1} kt, Var(post) against the diffuse prior's Var {against_diffuse:.4}, and moves \
             no status; FX-TWIN-IDENT-02: ρ_AB = −0.99 moves none",
            label(&expected[0]),
            label(&expected[1]),
            label(&expected[2]),
            label(&expected[3])
        ),
    ));
    // FX-03: rescaling to short tons and to shares of T.
    let tons = Rational::new(100_000_000, 90_718_474).expect("nonzero");
    let scale = |x: Rational| x.checked_mul(tons).expect("small");
    let rescaled = Problem {
        capacities: caps.iter().map(|c| scale(*c)).collect(),
        disclosures: vec![total(scale(q(2_000)), 0, 1), Disclosure { value: scale(q(600)), ..c_own.clone() }],
    };
    let of_t = Rational::new(1, 2_000).expect("nonzero");
    let by = |k: Rational, s: &DataIdentifiability| match s {
        DataIdentifiability::PartiallyIdentifiedSet { lo, hi } => DataIdentifiability::PartiallyIdentifiedSet {
            lo: lo.checked_mul(k).expect("small"),
            hi: hi.checked_mul(k).expect("small"),
        },
        other => other.clone(),
    };
    let mut ok03 = 0;
    for ((name, c), want) in fns.iter().zip(&expected) {
        let as_share: Vec<Rational> = c.iter().map(|x| x.checked_mul(of_t).expect("small")).collect();
        let in_tons = status(&rescaled, c, &diffuse) == Some(by(tons, want));
        let in_shares = status(&base, &as_share, &diffuse) == Some(by(of_t, want));
        if in_tons && in_shares {
            ok03 += 1;
        } else {
            problems.push((STATUS, format!("FX-TWIN-IDENT-03 {name}: tons {in_tons}, shares {in_shares}")));
        }
    }
    lines.push((
        "ident03".to_owned(),
        format!(
            "FX-TWIN-IDENT-03: in short tons (× 10⁸/90,718,474) and as shares of T, every status unchanged and every \
             bound scaled exactly: {ok03}/4"
        ),
    ));
    // FX-04: three priors, one feasible set, three intervals.
    let three = [("uniform share", &uniform), ("capacity-proportional", &by_capacity), ("CO₂-proportional", &by_co2)];
    let sets: BTreeSet<String> = three.iter().filter_map(|(_, p)| status(&base, a, p)).map(|s| label(&s)).collect();
    let intervals: Vec<String> = three
        .iter()
        .filter_map(|(n, p)| {
            base.contraction(a, p)
                .ok()
                .map(|s| format!("{n} [{:.0}, {:.0}]", mean(&s) - 2.0 * sd(&s), mean(&s) + 2.0 * sd(&s)))
        })
        .collect();
    if sets.len() != 1 || intervals.len() != 3 {
        problems.push((PRIOR, format!("FX-TWIN-IDENT-04: feasible sets {sets:?}, intervals {intervals:?}")));
    }
    lines.push((
        "ident04".to_owned(),
        format!(
            "FX-TWIN-IDENT-04: A's feasible set under three priors {sets:?}; posterior intervals (mean ± 2 sd) {}",
            intervals.join("; ")
        ),
    ));
    // FX-05: one cluster through two distributors is fitted once.
    let noisy = |extra: Vec<Disclosure>| {
        let mut d = vec![total(q(2_000), 100, 1), c_own.clone()];
        d.extend(extra);
        Problem { capacities: caps.clone(), disclosures: d }
    };
    let once = noisy(vec![]).contraction(a, &diffuse).ok();
    let copied = noisy(vec![total(q(2_000), 100, 1)]).contraction(a, &diffuse).ok();
    let twice = noisy(vec![total(q(2_000), 100, 2)]).contraction(a, &diffuse).ok();
    let fitted_once = once.is_some() && once == copied && once != twice;
    if !fitted_once {
        problems.push((CLUSTER, format!("FX-TWIN-IDENT-05: one {once:?}, a copy {copied:?}, a second {twice:?}")));
    }
    lines.push((
        "ident05".to_owned(),
        format!(
            "FX-TWIN-IDENT-05: a noisy total through two distributors in one cluster gives the one-disclosure \
             posterior, and an independent second cluster does not: {fitted_once}"
        ),
    ));
    // FX-06: identified while the prior dominates.
    let plant_c = [q(0), q(0), q(1)];
    let c_status = status(&base, &plant_c, &diffuse);
    let c_ratio = base.contraction(&plant_c, &diffuse).ok().map(|s| PosteriorContraction::value(&s.var_ratio));
    if c_status != Some(DataIdentifiability::IdentifiedFunctional)
        || c_ratio != Some(Rational::new(95, 100).expect("nonzero"))
    {
        problems.push((KNOWN, format!("FX-TWIN-IDENT-06: plant C {c_status:?} with var_ratio {c_ratio:?}")));
    }
    lines.push((
        "ident06".to_owned(),
        format!(
            "FX-TWIN-IDENT-06: plant C with an audited prior (variance 100) and its own disclosure (noise variance \
             1,900) is {} with var_ratio {}",
            c_status.as_ref().map_or_else(|| "unassessed".to_owned(), label),
            c_ratio.map_or_else(|| "none".to_owned(), |r| r.to_string())
        ),
    ));
    run.steps.push((
        "twin".to_owned(),
        "FX-TWIN-IDENT-01..06 on a two-plant total and a plant with its own disclosure".to_owned(),
    ));
    run.arith.extend(lines);
    run.arith.push(("known".to_owned(), format!("mismatches {}; pass rule: 0 (6/6 fixtures)", problems.len())));
    for (kind, detail) in problems {
        run.violations.push(violation(kind, detail));
    }
    run
}
