//! Verified feasible incumbents and available dual bounds at an interrupted simplex pivot.
use super::{Program, R, RefusalCode, Result, Tableau, UnitError, dot};

/// Independently verified lower bound in the original objective and row units.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualBound {
    /// Exact lower bound on every feasible objective.
    pub value: R,
    /// Nonnegative multipliers in original constraint order.
    pub weights: Vec<R>,
}

/// A verified feasible point. Its gap to the optimum may remain unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Incumbent {
    /// Decision values in caller order.
    pub point: Vec<R>,
    /// Objective recomputed on the original coefficients.
    pub cost: R,
    /// Independently verified lower bound, if one was established.
    pub lower_bound: Option<DualBound>,
}

/// A completed search or a pivot-budget interruption with a verified feasible incumbent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SolveOutcome<T> {
    /// Search completed with the requested result.
    Complete(T),
    /// Search interrupted. Feasibility is proved, optimality has not been established.
    Budget(Incumbent),
}

fn exhausted() -> UnitError {
    UnitError::new(RefusalCode::SolveBudgetExhausted, "pivot budget exhausted before a terminal certificate")
}

impl<T> SolveOutcome<T> {
    pub(super) fn complete(self) -> Result<T> {
        match self {
            Self::Complete(value) => Ok(value),
            Self::Budget(_) => Err(exhausted()),
        }
    }
}

pub(super) fn budget_hit<T>(outcome: &Result<T>) -> bool {
    outcome.as_ref().is_err_and(|e| e.code == RefusalCode::SolveBudgetExhausted)
}

impl Tableau {
    pub(super) fn point(&self, n: usize, rhs: usize) -> Vec<R> {
        let mut point = vec![R::ZERO; n];
        for (row, &b) in self.rows.iter().zip(&self.basis) {
            if b < n {
                point[b] = row[rhs];
            }
        }
        point
    }
}

impl Program {
    /// Independently verify nonnegativity and dual feasibility of a supplied witness and recompute its bound.
    pub fn verified_lower_bound(&self, weights: Vec<R>) -> Result<Option<DualBound>> {
        self.validate()?;
        Ok(self.lower_bound(&weights, &self.cost)?.map(|value| DualBound { value, weights }))
    }

    // For a negative-cost variable, an explicit singleton upper bound supplies a dual multiplier.
    // Variables with nonnegative costs already have the implicit lower bound zero.
    fn interruption_bound(&self) -> Option<DualBound> {
        let mut weights = vec![R::ZERO; self.rows.len()];
        for (j, cost) in self.cost.iter().enumerate().filter(|(_, c)| **c < R::ZERO) {
            let (i, row) = self
                .rows
                .iter()
                .enumerate()
                .find(|(_, r)| r.a[j] > R::ZERO && r.a.iter().enumerate().all(|(k, a)| j == k || *a == R::ZERO))?;
            weights[i] = cost.checked_neg().ok()?.checked_div(row.a[j]).ok()?;
        }
        // An optional dual witness can exceed bounded rational arithmetic independently of the feasible primal.
        self.verified_lower_bound(weights).ok().flatten()
    }

    pub(super) fn interrupted<T>(&self, table: &Tableau, rhs: usize) -> Result<SolveOutcome<T>> {
        let point = table.point(self.cost.len(), rhs);
        if !self.feasible(&point, false)? {
            return Err(exhausted());
        }
        let cost = dot(&self.cost, &point)?;
        let lower_bound = self.interruption_bound();
        Ok(SolveOutcome::Budget(Incumbent { point, cost, lower_bound }))
    }
}
