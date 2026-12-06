//! Robust pre-fuel blends over independent lot/oxide intervals (ADR-RAW-02).
use super::{Assay, Blend, Certificate, Model, Moduli, Program, R, Result, SolveOutcome, input, weighted};
use std::collections::BTreeMap;

/// Independent dry-basis bounds for one lot.
pub struct LotBox {
    /// Componentwise minimum mass percentages.
    pub low: Assay,
    /// Componentwise maximum mass percentages; their sum can exceed 100.
    pub high: Assay,
}

/// A conservative enclosure supplied by the caller.
pub struct OuterBox {
    /// Traceable origin of the stated bounds.
    pub support: String,
    /// Exactly one enclosure for every decision lot.
    pub assays: BTreeMap<String, LotBox>,
}

/// Exact range of one modulus and its minimum denominator at the optimum.
#[derive(Clone, Copy, Debug)]
pub struct FaceCheck {
    /// Lowest ratio in the entire box.
    pub minimum: R,
    /// Highest ratio in the entire box.
    pub maximum: R,
    /// Lowest denominator concentration in the entire box.
    pub min_denominator_pct: R,
}

/// Certified optimization result for the declared outer set.
pub struct OuterSolution {
    /// Stable source row for each multiplier.
    pub rows: Vec<String>,
    /// Exact certificate over the declared box and stock constraints.
    pub certificate: Certificate,
    /// Achieved limiting faces by LSF, SM and AM if a solution exists.
    pub checks: Option<[FaceCheck; 3]>,
}

impl Blend {
    fn outer_model(&self, outer: &OuterBox) -> Result<(Model, Vec<Moduli>, Vec<Moduli>)> {
        let mut model = self.stock_model()?;
        if !self.members.is_empty() || outer.support.trim().is_empty() || outer.assays.len() != self.lots.len() {
            return Err(input("supply only a supported outer box with one enclosure per lot"));
        }
        let mut lows = Vec::new();
        let mut highs = Vec::new();
        for lot in &self.lots {
            let bounds = outer.assays.get(&lot.id).ok_or_else(|| input("box lot identity does not match stock"))?;
            let (lo, hi) = (bounds.low, bounds.high);
            // The lower corner must allow some composition; upper corners may exceed mass closure.
            lo.validate()?;
            for (l, h) in [(lo.cao, hi.cao), (lo.sio2, hi.sio2), (lo.al2o3, hi.al2o3), (lo.fe2o3, hi.fe2o3)] {
                if h < l || h > R::integer(100) {
                    return Err(input("each oxide requires 0 <= low <= high <= 100 percent"));
                }
            }
            lows.push(lo.ratios()?);
            highs.push(hi.ratios()?);
        }
        self.add_chemistry(&mut model, "outer_box", &lows, &highs)?;
        Ok((model, lows, highs))
    }

    /// Named worst-face inequalities and objective for the supplied independent uncertainty box.
    pub fn outer_constraints(&self, outer: &OuterBox) -> Result<(Vec<String>, Program)> {
        let (model, _, _) = self.outer_model(outer)?;
        Ok((model.names, model.program))
    }

    /// Optimize one common draw against all independent per-lot oxide bounds.
    /// Draws are nonnegative, and each ratio's numerator and denominator use disjoint oxides.
    /// Their opposing extreme faces are therefore attained simultaneously for each individual row.
    pub fn solve_outer(&self, outer: &OuterBox, pivots: u32) -> Result<OuterSolution> {
        self.solve_outer_with_budget(outer, pivots)?.complete()
    }

    /// Retain a draw verified against every admitted box face when the pivot budget expires.
    pub fn solve_outer_with_budget(&self, outer: &OuterBox, pivots: u32) -> Result<SolveOutcome<OuterSolution>> {
        let (model, lows, highs) = self.outer_model(outer)?;
        let certificate = match model.optimize(self, pivots)? {
            SolveOutcome::Complete(proof) => proof,
            SolveOutcome::Budget(point) => return Ok(SolveOutcome::Budget(point)),
        };
        let checks = if let Certificate::Optimal { point, .. } = &certificate {
            let face = |j| -> Result<FaceCheck> {
                let (min_num, min_den) = weighted(&lows, point, j)?;
                let (max_num, max_den) = weighted(&highs, point, j)?;
                Ok(FaceCheck {
                    minimum: min_num.checked_div(max_den)?,
                    maximum: max_num.checked_div(min_den)?,
                    min_denominator_pct: min_den.checked_div(self.tonnes)?,
                })
            };
            Some([face(0)?, face(1)?, face(2)?])
        } else {
            None
        };
        Ok(SolveOutcome::Complete(OuterSolution { rows: model.names, certificate, checks }))
    }
}
