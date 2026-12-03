//! The `UnmodeledRisk` wrapper and Good–Turing admission (plan P2 §7.3 ADR-CLAIM-06, §7.4; GPR EM-08; OPEN-CLAIM-2):
//! the M0 toy that GATE-UU-01 checks.
//!
//! A decision-facing claim carries exactly one [`UnmodeledRisk`] wrapper with one or more typed [`UuComponent`]s
//! under a declared [`CombineRule`]. One number must not pretend to cover a climate, a legal, a sensor and an
//! unknown-chemistry gap, so every component survives into the rendered wrapper, and a rendering that drops one is
//! refused 402 ([`UnmodeledRisk::verify_rendered`]). A wrapper with no component refuses 402, and a
//! `NotDecisionRelevant` component whose robustness check did not run and pass refuses 236.
//!
//! A `MissingMass` component holds a Good–Turing estimate of unseen-category mass, which is meaningful only under a
//! discrete exchangeable sampling model. [`admit_missing_mass`] admits one only with a registration for its taxonomy
//! (OPEN-CLAIM-2's fail-closed default: none is registered, so none is admitted), a stationarity check that ran and
//! passed, every observation classified under the declared taxonomy edition (no mid-sample regrouping), and at least
//! the registered `n_min` observations; anything else refuses 235.
//!
//! This toy refers to taxonomies, frames, scenarios, sets, checks and claims by opaque references, carries a stress
//! bound as text, and does not attach the wrapper to a claim or render it into an envelope.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::blake3::ContentHash;
use crate::refusal::RefusalCode;
use crate::units::exact::Rational;

/// An opaque reference to a registered taxonomy edition, frame, model, scenario, set, check, claim or decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key(pub ContentHash);

/// How a registered check ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Outcome {
    /// It ran and passed.
    Passed,
    /// It ran and failed.
    Failed,
    /// It did not run.
    NotRun,
}

/// A registered check and its outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CheckResult {
    /// The check.
    pub check: Key,
    /// Its outcome.
    pub outcome: Outcome,
}

/// The declared sampling design behind a Good–Turing estimate (the plan's `GoodTuringAdmission`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoodTuringAdmission {
    /// The taxonomy edition the categories come from.
    pub taxonomy: Key,
    /// The sampling frame.
    pub frame: Key,
    /// The exposure definition.
    pub exposure: Key,
    /// The detection model.
    pub detection: Key,
    /// The exchangeability or stationarity check.
    pub stationarity: CheckResult,
    /// Every taxonomy edition an observation in the sample was classified under.
    pub editions: BTreeSet<Key>,
    /// Observations.
    pub n: u64,
    /// Categories seen exactly once.
    pub n1: u64,
}

/// A registered concentration bound and minimum sample size for one taxonomy edition (OPEN-CLAIM-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GtRegistration {
    /// The taxonomy edition.
    pub taxonomy: Key,
    /// The fewest observations an admissible estimate needs.
    pub n_min: u64,
    /// The registered bound on missing mass.
    pub bound: Rational,
}

/// The Good–Turing estimate of unseen-category mass, `n1 / n`, or `None` when `n` is 0 or `n1 > n`.
#[must_use]
pub fn good_turing(n: u64, n1: u64) -> Option<Rational> {
    if n == 0 || n1 > n {
        return None;
    }
    Rational::new(i128::from(n1), i128::from(n)).ok()
}

/// A typed gap in what a claim models (ADR-CLAIM-06).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UuComponent {
    /// ε-contamination of a reference class.
    RefClass {
        /// The reference class.
        class: Key,
        /// Its contamination mass, in [0, 1].
        eps: Rational,
    },
    /// Unseen-category mass by Good–Turing, admitted by [`admit_missing_mass`].
    MissingMass {
        /// The declared design.
        gt: GoodTuringAdmission,
        /// `n1 / n`.
        estimate: Rational,
        /// The registered bound.
        bound: Rational,
    },
    /// A stress scenario's bound.
    StressBound {
        /// The scenario.
        scenario: Key,
        /// The bound as rendered.
        bound: String,
    },
    /// A set-valued answer.
    SetValued {
        /// The set.
        set: Key,
    },
    /// The decision flips when an input crosses a threshold; its probability is not stated.
    FlipMargin {
        /// The input claim.
        input: Key,
        /// The threshold, in the input claim's own quanta and basis.
        threshold_q: i128,
        /// The decision that flips.
        decision: Key,
    },
    /// Not decision-relevant, by a registered robustness check.
    NotDecisionRelevant {
        /// The robustness check.
        robustness: CheckResult,
    },
}

impl UuComponent {
    /// The component as one rendered line, naming its kind and every field.
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::RefClass { class, eps } => format!("ref_class {} eps {eps}", class.0),
            Self::MissingMass { gt, estimate, bound } => {
                format!(
                    "missing_mass taxonomy {} n {} n1 {} estimate {estimate} bound {bound}",
                    gt.taxonomy.0, gt.n, gt.n1
                )
            }
            Self::StressBound { scenario, bound } => format!("stress_bound {} {bound}", scenario.0),
            Self::SetValued { set } => format!("set_valued {}", set.0),
            Self::FlipMargin { input, threshold_q, decision } => {
                format!("flip_margin {} at {threshold_q} flips {} probability not_stated", input.0, decision.0)
            }
            Self::NotDecisionRelevant { robustness } => format!("not_decision_relevant {}", robustness.check.0),
        }
    }
}

/// How components combine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CombineRule {
    /// Contamination masses add, capped at 1.
    UnionBound,
    /// The largest mass.
    MaxOf,
    /// The worst case over the product of the sets.
    JointWorstCase,
    /// Each component renders separately.
    NotCombinable,
}

/// The one wrapper a decision-facing claim carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnmodeledRisk {
    components: Vec<UuComponent>,
    combine: CombineRule,
}

/// Admits a `MissingMass` component, or refuses 235: no registration for the taxonomy, a stationarity check that did
/// not run and pass, an observation classified under another edition, fewer than `n_min` observations, or `n1 > n`.
pub fn admit_missing_mass(gt: &GoodTuringAdmission, registry: &[GtRegistration]) -> Result<UuComponent, RefusalCode> {
    let refuse = RefusalCode::GoodTuringInadmissible;
    let reg = registry.iter().find(|r| r.taxonomy == gt.taxonomy).ok_or(refuse)?;
    let one_edition = gt.editions.len() == 1 && gt.editions.contains(&gt.taxonomy);
    if gt.stationarity.outcome != Outcome::Passed || !one_edition || gt.n < reg.n_min.max(1) {
        return Err(refuse);
    }
    let estimate = good_turing(gt.n, gt.n1).ok_or(refuse)?;
    Ok(UuComponent::MissingMass { gt: gt.clone(), estimate, bound: reg.bound })
}

impl UnmodeledRisk {
    /// A wrapper. No component refuses 402; a `NotDecisionRelevant` whose robustness check did not run and pass
    /// refuses 236.
    pub fn new(components: Vec<UuComponent>, combine: CombineRule) -> Result<Self, RefusalCode> {
        if components.is_empty() {
            return Err(RefusalCode::UuMissing);
        }
        let unchecked = |c: &UuComponent| match c {
            UuComponent::NotDecisionRelevant { robustness } => robustness.outcome != Outcome::Passed,
            _ => false,
        };
        if components.iter().any(unchecked) {
            return Err(RefusalCode::RobustnessUnchecked);
        }
        Ok(Self { components, combine })
    }

    /// The components, in their declared order.
    #[must_use]
    pub fn components(&self) -> &[UuComponent] {
        &self.components
    }

    /// The combination rule.
    #[must_use]
    pub const fn combine(&self) -> CombineRule {
        self.combine
    }

    /// The rendered wrapper: the combination rule, then one line per component in order.
    #[must_use]
    pub fn render(&self) -> Vec<String> {
        let rule = match self.combine {
            CombineRule::UnionBound => "union_bound",
            CombineRule::MaxOf => "max_of",
            CombineRule::JointWorstCase => "joint_worst_case",
            CombineRule::NotCombinable => "not_combinable",
        };
        std::iter::once(format!("combine {rule}")).chain(self.components.iter().map(UuComponent::render)).collect()
    }

    /// Checks that a rendering carries every component's line; one that drops a component refuses 402.
    pub fn verify_rendered(&self, rendered: &[String]) -> Result<(), RefusalCode> {
        if self.components.iter().all(|c| rendered.contains(&c.render())) {
            Ok(())
        } else {
            Err(RefusalCode::UuMissing)
        }
    }

    /// The combined contamination mass of the `RefClass` and `MissingMass` components (their ε and registered bound):
    /// summed and capped at 1 under `UnionBound`, the largest under `MaxOf`, and `None` under the other rules or
    /// when no component has a mass.
    #[must_use]
    pub fn mass(&self) -> Option<Rational> {
        let masses: Vec<Rational> = self
            .components
            .iter()
            .filter_map(|c| match c {
                UuComponent::RefClass { eps, .. } => Some(*eps),
                UuComponent::MissingMass { bound, .. } => Some(*bound),
                _ => None,
            })
            .collect();
        let one = Rational::from_integer(1);
        match self.combine {
            _ if masses.is_empty() => None,
            CombineRule::UnionBound => {
                let mut total = Rational::from_integer(0);
                for m in masses {
                    total = total.checked_add(m).ok()?;
                    if total.checked_cmp(one).ok()? != Ordering::Less {
                        return Some(one);
                    }
                }
                Some(total)
            }
            CombineRule::MaxOf => masses.into_iter().max(),
            CombineRule::JointWorstCase | CombineRule::NotCombinable => None,
        }
    }
}
