//! Inspect a supplied point against original linear inequalities without searching for an optimum.
use super::{Program, dot, input};
use crate::units::{Rational as R, Result};

/// Independent evaluation in the original row order and units.
pub struct PointAudit {
    /// Value of the supplied point, even if it violates a constraint.
    pub objective: R,
    /// Original right-hand side minus original left-hand side, per row.
    pub slacks: Vec<R>,
    /// Whether every explicit inequality and implicit variable bound holds.
    pub feasible: bool,
}

impl Program {
    /// Inspect the supplied values. A negative row slack identifies a violated inequality.
    pub fn inspect(&self, point: &[R]) -> Result<PointAudit> {
        self.validate()?;
        if point.len() != self.cost.len() {
            return Err(input("candidate width must match the objective"));
        }
        let slacks = self.rows.iter().map(|r| r.limit.checked_sub(dot(&r.a, point)?)).collect::<Result<Vec<_>>>()?;
        let feasible = point.iter().chain(&slacks).all(|&v| v >= R::ZERO);
        Ok(PointAudit { objective: dot(&self.cost, point)?, slacks, feasible })
    }
}
