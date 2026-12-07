//! Budgeted two-phase simplex for small exact linear programs. Certificates are rechecked against the original rows.

use crate::refusal::RefusalCode;
use crate::units::{Rational as R, Result, UnitError};

/// A constraint `a · x <= limit` in the original units.
#[derive(Clone, Debug)]
pub struct Row {
    /// Coefficients, in objective column order.
    pub a: Vec<R>,
    /// Inclusive right-hand side.
    pub limit: R,
}

/// Minimize `cost · x` subject to the supplied inequalities and `x >= 0`.
#[derive(Clone, Debug)]
pub struct Program {
    /// Cost per unit of each variable.
    pub cost: Vec<R>,
    /// Closed upper bounds in caller order.
    pub rows: Vec<Row>,
}

/// A proof in the original row and column order, independent of the working tableau.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Certificate {
    /// Primal and nonnegative dual multipliers yield the same cost.
    Optimal {
        /// Feasible minimizing point.
        point: Vec<R>,
        /// Multipliers on the original inequalities.
        weights: Vec<R>,
        /// Exact common objective.
        cost: R,
    },
    /// A nonnegative combination has nonnegative coefficients and a strictly negative bound.
    Infeasible {
        /// Farkas multipliers for the original rows; nonnegative variable bounds are implicit.
        weights: Vec<R>,
    },
    /// A feasible origin and a feasible direction of strictly decreasing cost.
    Unbounded {
        /// Feasible starting point.
        point: Vec<R>,
        /// Recession direction.
        direction: Vec<R>,
    },
}

fn input(detail: &str) -> UnitError {
    UnitError::new(RefusalCode::SolverInputRefused, detail)
}

fn dot(a: &[R], b: &[R]) -> Result<R> {
    a.iter()
        .zip(b)
        .filter(|(x, y)| **x != R::ZERO && **y != R::ZERO)
        .try_fold(R::ZERO, |sum, (x, y)| sum.checked_add(x.checked_mul(*y)?))
}

impl Program {
    fn validate(&self) -> Result<()> {
        if self.cost.is_empty()
            || self.cost.len() > 32
            || self.rows.len() > 128
            || self.rows.iter().any(|row| row.a.len() != self.cost.len())
        {
            return Err(input("expected 1..=32 variables and at most 128 rows of the same width"));
        }
        Ok(())
    }

    fn feasible(&self, point: &[R], homogeneous: bool) -> Result<bool> {
        if point.len() != self.cost.len() || point.iter().any(|v| *v < R::ZERO) {
            return Ok(false);
        }
        for row in &self.rows {
            if dot(&row.a, point)? > if homogeneous { R::ZERO } else { row.limit } {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn lower_bound(&self, weights: &[R], costs: &[R]) -> Result<Option<R>> {
        if weights.len() != self.rows.len() || weights.iter().any(|x| *x < R::ZERO) {
            return Ok(None);
        }
        let mut reduced = costs.to_vec();
        let mut bound = R::ZERO;
        for (w, row) in weights.iter().zip(&self.rows).filter(|(w, _)| **w != R::ZERO) {
            bound = bound.checked_sub(w.checked_mul(row.limit)?)?;
            for (r, a) in reduced.iter_mut().zip(&row.a) {
                *r = r.checked_add(w.checked_mul(*a)?)?;
            }
        }
        Ok(reduced.iter().all(|x| *x >= R::ZERO).then_some(bound))
    }

    /// Recompute feasibility and the objective/bound identity, Farkas contradiction or recession ray.
    pub fn verify(&self, proof: &Certificate) -> Result<()> {
        self.validate()?;
        let valid = match proof {
            Certificate::Optimal { point, weights, cost } => {
                self.feasible(point, false)?
                    && dot(point, &self.cost)? == *cost
                    && self.lower_bound(weights, &self.cost)? == Some(*cost)
            }
            Certificate::Infeasible { weights } => {
                self.lower_bound(weights, &vec![R::ZERO; self.cost.len()])?.is_some_and(|v| v > R::ZERO)
            }
            Certificate::Unbounded { point, direction } => {
                self.feasible(point, false)? && self.feasible(direction, true)? && dot(direction, &self.cost)? < R::ZERO
            }
        };
        if !valid {
            return Err(UnitError::new(
                RefusalCode::CertificateRejected,
                "certificate does not verify against original program",
            ));
        }
        Ok(())
    }

    /// Solve to a certificate. Budget exhaustion is an error for this compatibility entry point.
    pub fn solve(&self, max_pivots: u32) -> Result<Certificate> {
        self.solve_with_budget(max_pivots)?.complete()
    }

    /// Solve with one pivot limit. Return the current basic point only after independently checking feasibility.
    /// A budget hit before any verified feasible primal remains a refusal.
    pub fn solve_with_budget(&self, max_pivots: u32) -> Result<SolveOutcome<Certificate>> {
        self.validate()?;
        let n = self.cost.len();
        let m = self.rows.len();
        let slack_end = n + m;
        let width = slack_end + self.rows.iter().filter(|r| r.limit < R::ZERO).count();
        let mut tb = Tableau { rows: Vec::new(), basis: Vec::new(), remaining: max_pivots };
        let mut artificial = slack_end;
        for (i, row) in self.rows.iter().enumerate() {
            let mut a = vec![R::ZERO; width + 1];
            a[..n].copy_from_slice(&row.a);
            a[n + i] = R::ONE;
            a[width] = row.limit;
            if row.limit < R::ZERO {
                for value in &mut a {
                    *value = value.checked_neg()?;
                }
                a[artificial] = R::ONE;
                tb.basis.push(artificial);
                artificial += 1;
            } else {
                tb.basis.push(n + i);
            }
            tb.rows.push(a);
        }
        let mut phase_one = vec![R::ZERO; width];
        phase_one[slack_end..].fill(R::ONE);
        let proof = if width > slack_end {
            let phase = tb.minimize(&phase_one, width);
            if budget_hit(&phase) {
                return self.interrupted(&tb, width);
            }
            if phase?.is_some() {
                return Err(UnitError::new(
                    RefusalCode::CertificateRejected,
                    "negative unbounded artificial objective",
                ));
            }
            let mut residual = R::ZERO;
            for (r, b) in tb.rows.iter().zip(&tb.basis) {
                if *b >= slack_end {
                    residual = residual.checked_add(r[width])?;
                }
            }
            if residual > R::ZERO {
                Some(Certificate::Infeasible { weights: tb.weights(n, m, &phase_one)? })
            } else {
                for i in 0..m {
                    if tb.basis[i] >= slack_end {
                        // The original slack columns span row space. A zero artificial basic
                        // can therefore always leave, including on a negative pivot.
                        let j = (0..slack_end)
                            .find(|&j| tb.rows[i][j] != R::ZERO)
                            .ok_or_else(|| UnitError::new(RefusalCode::CertificateRejected, "dependent slack basis"))?;
                        if tb.remaining == 0 {
                            return self.interrupted(&tb, width);
                        }
                        tb.pivot(i, j)?;
                    }
                }
                None
            }
        } else {
            None
        };
        let proof = match proof {
            Some(p) => p,
            None => {
                let mut cost = vec![R::ZERO; width];
                cost[..n].copy_from_slice(&self.cost);
                let phase = tb.minimize(&cost, slack_end);
                if budget_hit(&phase) {
                    return self.interrupted(&tb, width);
                }
                let ray = phase?;
                let point = tb.point(n, width);
                if let Some(j) = ray {
                    let mut direction = vec![R::ZERO; n];
                    if j < n {
                        direction[j] = R::ONE;
                    }
                    for (r, &b) in tb.rows.iter().zip(&tb.basis) {
                        if b < n {
                            direction[b] = r[j].checked_neg()?;
                        }
                    }
                    Certificate::Unbounded { point, direction }
                } else {
                    Certificate::Optimal { cost: dot(&self.cost, &point)?, point, weights: tb.weights(n, m, &cost)? }
                }
            }
        };
        self.verify(&proof)?;
        Ok(SolveOutcome::Complete(proof))
    }
}

struct Tableau {
    rows: Vec<Vec<R>>,
    basis: Vec<usize>,
    remaining: u32,
}

impl Tableau {
    fn reduced(&self, cost: &[R], j: usize) -> Result<R> {
        let mut value = cost[j];
        for (row, &b) in self.rows.iter().zip(&self.basis) {
            if cost[b] != R::ZERO && row[j] != R::ZERO {
                value = value.checked_sub(cost[b].checked_mul(row[j])?)?;
            }
        }
        Ok(value)
    }

    fn weights(&self, n: usize, m: usize, cost: &[R]) -> Result<Vec<R>> {
        (n..n + m).map(|j| self.reduced(cost, j)).collect()
    }

    fn pivot(&mut self, i: usize, j: usize) -> Result<()> {
        if self.remaining == 0 {
            return Err(UnitError::new(RefusalCode::SolveBudgetExhausted, "pivot budget exhausted before proof"));
        }
        self.remaining -= 1;
        let pivot = self.rows[i][j];
        for v in &mut self.rows[i] {
            *v = v.checked_div(pivot)?;
        }
        let row = self.rows[i].clone();
        for (k, other) in self.rows.iter_mut().enumerate() {
            let scale = other[j];
            if k != i && scale != R::ZERO {
                for (v, r) in other.iter_mut().zip(&row) {
                    if *r != R::ZERO {
                        *v = v.checked_sub(scale.checked_mul(*r)?)?;
                    }
                }
            }
        }
        self.basis[i] = j;
        Ok(())
    }

    /// Bland's rule in both entering and leaving choices prevents cycling on degenerate vertices.
    /// An entering column without a leaving row identifies an improving recession ray.
    fn minimize(&mut self, cost: &[R], admitted: usize) -> Result<Option<usize>> {
        loop {
            let mut entering = None;
            for j in 0..admitted {
                if self.reduced(cost, j)? < R::ZERO {
                    entering = Some(j);
                    break;
                }
            }
            let Some(j) = entering else { return Ok(None) };
            let mut best: Option<(R, usize, usize)> = None;
            for (i, row) in self.rows.iter().enumerate() {
                if row[j] > R::ZERO {
                    let candidate = (row[cost.len()].checked_div(row[j])?, self.basis[i], i);
                    if best.is_none_or(|old| candidate < old) {
                        best = Some(candidate);
                    }
                }
            }
            let Some((_, _, i)) = best else { return Ok(Some(j)) };
            self.pivot(i, j)?;
        }
    }
}

pub mod audit;
mod budget;
use budget::budget_hit;
pub use budget::{DualBound, Incumbent, SolveOutcome};
pub mod rawmix;
pub mod mix;
