//! Exact, independently verifiable feasible-set intervals with bounded simplex work.

use super::{DataIdentifiability, Problem, Rational, TwinError, q};
use crate::blake3::ContentHash;
use crate::refusal::RefusalCode;
use crate::solver::lp::{Certificate, Incumbent, Program, Row, SolveOutcome};
use crate::units::{Rational as R, UnitError};

/// Compatibility budget used by identifiability and Gaussian feasibility admission, per linear solve.
pub const DEFAULT_MAX_PIVOTS: u32 = 4096;

/// Provenance of an inequality in a bound's original-row certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundRow {
    /// `x[plant] <= capacity[plant]`; nonnegativity is implicit in the solver.
    Capacity {
        /// Zero-based position in the caller's plant vector.
        plant: usize,
    },
    /// One side of an exact disclosure, fitted once per provenance cluster.
    Disclosure {
        /// Original disclosure's cluster.
        cluster: ContentHash,
        /// True for `a*x <= value`, false for `-a*x <= -value`.
        upper: bool,
    },
}

/// Original linear programs whose certificates establish a functional's two endpoints.
#[derive(Clone, Debug)]
pub struct BoundModel {
    /// Row origins, in the same order in both programs.
    pub row_sources: Vec<BoundRow>,
    /// Deduplicated observation clusters, including noisy rows that are not exact constraints.
    pub provenance_clusters: Vec<ContentHash>,
    /// Minimize the supplied functional.
    pub minimum: Program,
    /// Minimize the negative of the supplied functional; negate its cost for the upper endpoint.
    pub maximum: Program,
}

/// Both extreme values, original-row certificates and the separate operator-based status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertifiedBounds {
    /// Least feasible functional value.
    pub lower: Rational,
    /// Greatest feasible functional value.
    pub upper: Rational,
    /// Certificate for minimizing the functional.
    pub minimum: Certificate,
    /// Certificate for minimizing its negative.
    pub maximum: Certificate,
    /// Computed only after the physical feasible set is certified nonempty; it never reads a prior.
    pub identifiability: DataIdentifiability,
}

/// Progress on one endpoint. A feasible sample is not an extreme-value certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundProgress {
    /// An optimal certificate, in the endpoint program's objective orientation.
    Certified(Certificate),
    /// Pivot limit reached. A supplied incumbent has independently verified feasibility and any dual bound.
    Budget {
        /// None means no feasible point was established before interruption.
        incumbent: Option<Incumbent>,
    },
}

/// Outcome of a finite-box functional query. An incomplete search never invents an identified interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundsOutcome {
    /// Both endpoints are optimal and independently verified.
    Certified(CertifiedBounds),
    /// The exact identities and capacities contradict one another.
    Infeasible {
        /// Farkas certificate valid against either endpoint program's original rows.
        certificate: Certificate,
    },
    /// At least one endpoint exceeded its pivot limit. No identifiability status is assigned.
    Incomplete {
        /// Lower-endpoint progress.
        minimum: BoundProgress,
        /// Upper-endpoint progress, minimizing the negative functional.
        maximum: BoundProgress,
    },
}

fn solver_error(error: UnitError) -> TwinError {
    match error.code {
        RefusalCode::QuantityOverflow => TwinError::Overflow,
        RefusalCode::SolveBudgetExhausted => TwinError::BudgetExhausted,
        RefusalCode::SolverInputRefused => TwinError::Shape,
        _ => TwinError::CertificateRejected,
    }
}

fn neg(values: &[R]) -> Result<Vec<R>, TwinError> {
    values.iter().map(|value| value.checked_neg().map_err(solver_error)).collect()
}

fn solve(program: &Program, max_pivots: u32) -> Result<BoundProgress, TwinError> {
    match program.solve_with_budget(max_pivots) {
        Ok(SolveOutcome::Complete(proof @ (Certificate::Optimal { .. } | Certificate::Infeasible { .. }))) => {
            program.verify(&proof).map_err(solver_error)?;
            Ok(BoundProgress::Certified(proof))
        }
        // Every variable has a finite upper bound. A ray cannot be a valid certificate here.
        Ok(SolveOutcome::Complete(Certificate::Unbounded { .. })) => Err(TwinError::CertificateRejected),
        Ok(SolveOutcome::Budget(incumbent)) => Ok(BoundProgress::Budget { incumbent: Some(incumbent) }),
        Err(error) if error.code == RefusalCode::SolveBudgetExhausted => Ok(BoundProgress::Budget { incumbent: None }),
        Err(error) => Err(solver_error(error)),
    }
}

impl Problem {
    /// Compile exact constraints and the two endpoint objectives, in deterministic original-row order.
    ///
    /// All variables are nonnegative and have a supplied finite capacity. Zero-noise disclosures contribute
    /// two closed inequalities; positive-noise observations affect the operator status but cannot become hard
    /// physical equalities. The limits are 1–32 plants, 128 input disclosures and 128 resulting inequalities.
    pub fn bound_model(&self, functional: &[Rational]) -> Result<BoundModel, TwinError> {
        let fitted = self.fitted()?;
        let n = self.capacities.len();
        if functional.len() != n {
            return Err(TwinError::Shape);
        }
        let mut rows = Vec::new();
        let mut row_sources = Vec::new();
        for (plant, capacity) in self.capacities.iter().enumerate() {
            let mut a = vec![R::ZERO; n];
            a[plant] = R::ONE;
            rows.push(Row { a, limit: (*capacity).into() });
            row_sources.push(BoundRow::Capacity { plant });
        }
        for disclosure in fitted.iter().filter(|d| d.noise_var == q(0)) {
            let a: Vec<R> = disclosure.coefficients.iter().map(|r| (*r).into()).collect();
            let limit: R = disclosure.value.into();
            let opposite = Row { a: neg(&a)?, limit: limit.checked_neg().map_err(solver_error)? };
            rows.push(Row { a, limit });
            rows.push(opposite);
            row_sources.push(BoundRow::Disclosure { cluster: disclosure.cluster, upper: true });
            row_sources.push(BoundRow::Disclosure { cluster: disclosure.cluster, upper: false });
        }
        let cost: Vec<R> = functional.iter().map(|r| (*r).into()).collect();
        let maximum = Program { cost: neg(&cost)?, rows: rows.clone() };
        Ok(BoundModel {
            row_sources,
            provenance_clusters: fitted.iter().map(|d| d.cluster).collect(),
            minimum: Program { cost, rows },
            maximum,
        })
    }

    /// Find the least and greatest feasible value of a functional, with at most two bounded linear solves.
    /// `max_pivots_per_endpoint` applies separately to each endpoint, including phase-one feasibility work.
    /// A budget hit preserves verified feasible points and available bounds, but yields no complete interval
    /// or identifiability label. Exact contradictions return a Farkas proof instead of a status.
    pub fn bounds_with_budget(
        &self,
        functional: &[Rational],
        max_pivots_per_endpoint: u32,
    ) -> Result<BoundsOutcome, TwinError> {
        let model = self.bound_model(functional)?;
        let minimum = solve(&model.minimum, max_pivots_per_endpoint)?;
        if let BoundProgress::Certified(certificate @ Certificate::Infeasible { .. }) = minimum {
            return Ok(BoundsOutcome::Infeasible { certificate });
        }
        let maximum = solve(&model.maximum, max_pivots_per_endpoint)?;
        if let BoundProgress::Certified(certificate @ Certificate::Infeasible { .. }) = maximum {
            return Ok(BoundsOutcome::Infeasible { certificate });
        }
        if let (
            BoundProgress::Certified(minimum @ Certificate::Optimal { cost: lo, .. }),
            BoundProgress::Certified(maximum @ Certificate::Optimal { cost: neg_hi, .. }),
        ) = (&minimum, &maximum)
        {
            let lower = (*lo).into();
            let upper = neg_hi.checked_neg().map_err(solver_error)?.into();
            let bounds = CertifiedBounds {
                lower,
                upper,
                minimum: minimum.clone(),
                maximum: maximum.clone(),
                identifiability: self.classify(functional, lower, upper)?,
            };
            self.verify_bounds(functional, &bounds)?;
            return Ok(BoundsOutcome::Certified(bounds));
        }
        Ok(BoundsOutcome::Incomplete { minimum, maximum })
    }

    /// Verify both endpoints against the original problem, without optimizing, and recompute their status.
    /// Public result fields are never trusted as proofs.
    pub fn verify_bounds(&self, functional: &[Rational], bounds: &CertifiedBounds) -> Result<(), TwinError> {
        let model = self.bound_model(functional)?;
        model.minimum.verify(&bounds.minimum).map_err(solver_error)?;
        model.maximum.verify(&bounds.maximum).map_err(solver_error)?;
        let (Certificate::Optimal { cost: lo, .. }, Certificate::Optimal { cost: neg_hi, .. }) =
            (&bounds.minimum, &bounds.maximum)
        else {
            return Err(TwinError::CertificateRejected);
        };
        let upper: Rational = neg_hi.checked_neg().map_err(solver_error)?.into();
        if bounds.lower != (*lo).into()
            || bounds.upper != upper
            || bounds.lower > bounds.upper
            || bounds.identifiability != self.classify(functional, bounds.lower, bounds.upper)?
        {
            return Err(TwinError::CertificateRejected);
        }
        Ok(())
    }

    pub(super) fn check_feasible(&self) -> Result<(), TwinError> {
        let model = self.bound_model(&vec![q(0); self.capacities.len()])?;
        match solve(&model.minimum, DEFAULT_MAX_PIVOTS)? {
            BoundProgress::Certified(Certificate::Optimal { .. }) | BoundProgress::Budget { incumbent: Some(_) } => {
                Ok(())
            }
            BoundProgress::Certified(Certificate::Infeasible { .. }) => Err(TwinError::Infeasible),
            BoundProgress::Budget { incumbent: None } => Err(TwinError::BudgetExhausted),
            BoundProgress::Certified(Certificate::Unbounded { .. }) => Err(TwinError::CertificateRejected),
        }
    }
}
