//! Least-cost pre-fuel blending on supplied dry-basis joint assay scenarios (§13).
pub mod outer;
mod stock_bound;

use super::{Certificate, Program, Row, SolveOutcome, input};
use crate::refusal::RefusalCode;
use crate::units::{Rational as R, Result, UnitError};
use std::collections::{BTreeMap, BTreeSet};

/// An available oven-dry lot on a single cost basis.
#[derive(Debug)]
pub struct Lot {
    /// Stable lot identity.
    pub id: String,
    /// Maximum draw in dry metric tonnes.
    pub tonnes: R,
    /// Nominal USD per dry metric tonne.
    pub cost: R,
    /// Supplied custody reference into the kiln-feed stockpile.
    pub custody: String,
    /// Supplied loss-on-ignition reference on this dry basis.
    pub loi_ref: String,
}

/// Mass percentages of the four modelled oxide equivalents on the dry lot basis.
#[derive(Clone, Copy, Debug)]
pub struct Assay {
    /// Calcium oxide equivalent.
    pub cao: R,
    /// Silicon dioxide.
    pub sio2: R,
    /// Aluminium oxide.
    pub al2o3: R,
    /// Ferric oxide.
    pub fe2o3: R,
}

/// One simultaneous realization for all lots.
pub struct Member {
    /// Assay scenario identity.
    pub id: String,
    /// Original sampling support reference.
    pub support: String,
    /// Exactly one assay per lot identity.
    pub assays: BTreeMap<String, Assay>,
}

/// Inclusive dimensionless ratio bounds.
#[derive(Clone, Copy)]
pub struct Band {
    /// Lower limit.
    pub low: R,
    /// Upper limit.
    pub high: R,
}

/// A pre-fuel dry raw-meal target with three positive denominator floors.
pub struct Blend {
    /// Required dry metric tonnes, strictly positive.
    pub tonnes: R,
    /// LSF (100C/D), silica modulus and alumina modulus, respectively.
    pub windows: [Band; 3],
    /// Minimum concentration denominators in percentage points on the dry blend.
    pub floor_pct: [R; 3],
    /// Available lots in decision-variable order.
    pub lots: Vec<Lot>,
    /// Finite joint support against which one common blend is verified.
    pub members: Vec<Member>,
}

/// The registered LSF convention uses 1.18 on Al2O3, with no SO3 correction.
pub const MODULI: [&str; 3] = ["lsf", "sm", "am"];

impl Assay {
    fn validate(self) -> Result<()> {
        let values = [self.cao, self.sio2, self.al2o3, self.fe2o3];
        if values.iter().any(|v| *v < R::ZERO)
            || values.iter().try_fold(R::ZERO, |sum, v| sum.checked_add(*v))? > R::integer(100)
        {
            return Err(input("dry oxide percentages must be nonnegative and total at most 100"));
        }
        Ok(())
    }

    fn ratios(self) -> Result<[(R, R); 3]> {
        let d = self
            .sio2
            .checked_mul(R::new(28, 10)?)?
            .checked_add(self.al2o3.checked_mul(R::new(118, 100)?)?)?
            .checked_add(self.fe2o3.checked_mul(R::new(65, 100)?)?)?;
        Ok([
            (self.cao.checked_mul(R::integer(100))?, d),
            (self.sio2, self.al2o3.checked_add(self.fe2o3)?),
            (self.al2o3, self.fe2o3),
        ])
    }
}

/// Exact checked certificates and the mapping from each multiplier to its source row.
pub struct Solved {
    /// Ordered names of the linear inequalities.
    pub rows: Vec<String>,
    /// Result certified against every supplied simultaneous assay.
    pub certificate: Certificate,
    /// Per member, (modulus, achieved denominator percent) for LSF/SM/AM at the optimum.
    pub checks: Vec<[(R, R); 3]>,
}

type Moduli = [(R, R); 3];

struct Model {
    program: Program,
    names: Vec<String>,
}

impl Model {
    fn add(&mut self, name: String, a: Vec<R>, limit: R) {
        self.names.push(name);
        self.program.rows.push(Row { a, limit });
    }
}

fn weighted(assays: &[Moduli], point: &[R], index: usize) -> Result<(R, R)> {
    let mut num = R::ZERO;
    let mut den = R::ZERO;
    for (a, draw) in assays.iter().zip(point) {
        num = num.checked_add(draw.checked_mul(a[index].0)?)?;
        den = den.checked_add(draw.checked_mul(a[index].1)?)?;
    }
    Ok((num, den))
}

impl Blend {
    fn stock_model(&self) -> Result<Model> {
        if self.tonnes <= R::ZERO || self.lots.is_empty() || self.lots.len() > 12 {
            return Err(input("supply positive dry tonnes and 1..=12 lots"));
        }
        for b in &self.windows {
            if b.low < R::ZERO || b.low > b.high {
                return Err(input("invalid modulus window"));
            }
        }
        if self.floor_pct.iter().any(|f| *f <= R::ZERO) {
            return Err(UnitError::new(
                RefusalCode::ModulusDenominatorFloor,
                "every modulus needs a positive denominator floor",
            ));
        }
        let mut ids = BTreeSet::new();
        let mut model = Model { program: Program { cost: Vec::new(), rows: Vec::new() }, names: Vec::new() };
        let n = self.lots.len();
        model.add("dry_tonnes.max".into(), vec![R::ONE; n], self.tonnes);
        model.add("dry_tonnes.min".into(), vec![R::integer(-1); n], self.tonnes.checked_neg()?);
        for (i, lot) in self.lots.iter().enumerate() {
            if lot.id.trim().is_empty() || !ids.insert(&lot.id) || lot.tonnes < R::ZERO || lot.cost < R::ZERO {
                return Err(input("invalid or duplicate lot, stock or cost"));
            }
            if lot.custody.trim().is_empty() {
                return Err(UnitError::new(
                    RefusalCode::KilnFeedWithoutCustody,
                    "missing supplied stockpile custody reference",
                ));
            }
            if lot.loi_ref.trim().is_empty() {
                return Err(UnitError::new(RefusalCode::OxideBasisUndeclared, "missing loss-on-ignition reference"));
            }
            let mut a = vec![R::ZERO; n];
            a[i] = R::ONE;
            model.add(format!("lot[{i}].available"), a, lot.tonnes);
            model.program.cost.push(lot.cost);
        }
        Ok(model)
    }

    // For nonnegative draws and windows, the lower ratio row is tightest at
    // low numerator/high denominator; the upper row uses the opposite faces.
    // A fixed joint assay supplies the same point for both endpoints.
    fn add_chemistry(&self, model: &mut Model, prefix: &str, lows: &[Moduli], highs: &[Moduli]) -> Result<()> {
        for (j, &name) in MODULI.iter().enumerate() {
            let mut lower = Vec::new();
            let mut upper = Vec::new();
            let mut denominator = Vec::new();
            for (low, high) in lows.iter().zip(highs) {
                lower.push(self.windows[j].low.checked_mul(high[j].1)?.checked_sub(low[j].0)?);
                upper.push(high[j].0.checked_sub(self.windows[j].high.checked_mul(low[j].1)?)?);
                denominator.push(low[j].1.checked_neg()?);
            }
            model.add(format!("{prefix}.{name}.min"), lower, R::ZERO);
            model.add(format!("{prefix}.{name}.max"), upper, R::ZERO);
            model.add(
                format!("{prefix}.{name}.denominator"),
                denominator,
                self.floor_pct[j].checked_mul(self.tonnes)?.checked_neg()?,
            );
        }
        Ok(())
    }

    fn finite_model(&self) -> Result<(Model, Vec<Vec<Moduli>>)> {
        let mut model = self.stock_model()?;
        if self.members.is_empty() || self.members.len() > 12 {
            return Err(UnitError::new(
                RefusalCode::FeasibilitySetUnstated,
                "declare 1..=12 joint finite assay members",
            ));
        }
        let n = self.lots.len();
        let mut member_ids = BTreeSet::new();
        let mut chemistry = Vec::new();
        for (i, m) in self.members.iter().enumerate() {
            if m.id.trim().is_empty() || !member_ids.insert(&m.id) || m.support.trim().is_empty() || m.assays.len() != n
            {
                return Err(input("each distinct member needs an id, sampling support and an assay for every lot"));
            }
            let ratios = self
                .lots
                .iter()
                .map(|lot| {
                    let a = m.assays.get(&lot.id).ok_or_else(|| input("assay lot identity does not match stock"))?;
                    a.validate()?;
                    a.ratios()
                })
                .collect::<Result<Vec<_>>>()?;
            self.add_chemistry(&mut model, &format!("member[{i}]"), &ratios, &ratios)?;
            chemistry.push(ratios);
        }
        Ok((model, chemistry))
    }

    /// Named inequalities and objective in original lot order. Draws are implicitly nonnegative.
    pub fn constraints(&self) -> Result<(Vec<String>, Program)> {
        let (model, _) = self.finite_model()?;
        Ok((model.names, model.program))
    }

    /// Optimize a single set of draws across all declared assay members.
    pub fn solve(&self, pivots: u32) -> Result<Solved> {
        self.solve_with_budget(pivots)?.complete()
    }

    /// Retain a verified feasible draw and its independently checked cost bound when the budget expires.
    pub fn solve_with_budget(&self, pivots: u32) -> Result<SolveOutcome<Solved>> {
        let (model, chemistry) = self.finite_model()?;
        let certificate = match model.optimize(self, pivots)? {
            SolveOutcome::Complete(proof) => proof,
            SolveOutcome::Budget(point) => return Ok(SolveOutcome::Budget(point)),
        };
        let mut checks = Vec::new();
        if let Certificate::Optimal { point, .. } = &certificate {
            for assays in chemistry {
                let mut values = [(R::ZERO, R::ZERO); 3];
                for (j, v) in values.iter_mut().enumerate() {
                    let (num, den) = weighted(&assays, point, j)?;
                    *v = (num.checked_div(den)?, den.checked_div(self.tonnes)?);
                }
                checks.push(values);
            }
        }
        Ok(SolveOutcome::Complete(Solved { rows: model.names, certificate, checks }))
    }
}
