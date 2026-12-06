//! A dual certificate from the minimum-cost stock allocation before chemistry constraints.
use super::{Blend, Certificate, Model, R, RefusalCode, Result, SolveOutcome, UnitError};

impl Model {
    pub(super) fn optimize(&self, blend: &Blend, pivots: u32) -> Result<SolveOutcome<Certificate>> {
        let mut outcome = self.program.solve_with_budget(pivots)?;
        if let SolveOutcome::Budget(incumbent) = &mut outcome {
            // Fill the requirement with available lots in price order. Equal-priced marginal lots
            // give the same price and dual. Zero stock cannot set the marginal price.
            let mut lots: Vec<_> = blend.lots.iter().collect();
            lots.sort_by_key(|lot| lot.cost);
            let mut remaining = blend.tonnes;
            let mut price = None;
            for lot in lots {
                if lot.tonnes >= remaining {
                    price = Some(lot.cost);
                    break;
                }
                remaining = remaining.checked_sub(lot.tonnes)?;
            }
            let price =
                price.ok_or_else(|| UnitError::new(RefusalCode::CertificateRejected, "incumbent exceeds stock"))?;
            // stock_model starts with dry_tonnes.max, dry_tonnes.min and one cap per lot.
            let mut weights = vec![R::ZERO; self.names.len()];
            weights[1] = price;
            for (cap, lot) in weights[2..].iter_mut().zip(&blend.lots) {
                if lot.cost < price {
                    *cap = price.checked_sub(lot.cost)?;
                }
            }
            let bound = self.program.verified_lower_bound(weights)?.ok_or_else(|| {
                UnitError::new(RefusalCode::CertificateRejected, "raw-mix stock lower bound did not verify")
            })?;
            incumbent.lower_bound = Some(bound);
        }
        Ok(outcome)
    }
}
