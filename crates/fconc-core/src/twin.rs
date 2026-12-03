//! Identifiability is not contraction (plan P5B §34 ADR on the twin's three fields, INV-TWIN-7; GPR A02; IR-20): the
//! M0 toy of `fconc-core::twin` that GATE-TWIN-IDENT-01 checks.
//!
//! Plant quantities `x` are observed only through public disclosures: linear operators `a·x`, each from one
//! provenance cluster, with a noise standard deviation (0 for an exact identity such as an audited district total),
//! and each plant lies in `[0, capacity]`. A linear functional `c·x` gets its [`DataIdentifiability`] from the
//! operators alone:
//!
//! - `IdentifiedFunctional` when `c` lies in the operators' row space (the data pin it down, e.g. a district sum);
//! - `UnidentifiedDirection` when every operator annihilates `c` (`A·c = 0`: moving along `c` leaves every observation
//!   unchanged, e.g. plant A − plant B under one total), with a basis of the operators' nullspace;
//! - otherwise `PartiallyIdentifiedSet`, with the exact bounds of `c·x` over the feasible set under the exact
//!   identities and the capacities (e.g. each plant's `[max(0, T − cap_B), min(cap_A, T)]`).
//!
//! [`Problem::contraction`] is the separate, prior-relative diagnostic `Var(post)/Var(prior)` under a Gaussian prior
//! and the disclosures' Gaussian noise; a prior never enters the identifiability. Disclosures from one cluster are one
//! observation: they are fitted once, and two that disagree are an input error ([`TwinError::ClusterConflict`]).
//!
//! Every input is exact (`units::exact::Rational`), and so is the identifiability. The contraction needs a matrix
//! inverse, so this module is a registered float kernel (INV-UNIT-2, P2 §12.2): it is computed in `f64` and leaves only
//! as half-even `QuantizationEvent`s at [`PLACES`] places. This toy holds no EnSRF, no `CapacityEstimate`, no
//! `EmpiricalCalibration` and no rendering guard.

use std::collections::BTreeMap;

use crate::acceptance::stats::quantize;
use crate::blake3::ContentHash;
use crate::units::exact::{QuantizationEvent, Rational};

/// Decimal places of the quantized contraction.
pub const PLACES: u32 = 9;

/// One public disclosure: `Σ coefficients·x = value`.
#[derive(Clone, Debug, PartialEq)]
pub struct Disclosure {
    /// One coefficient per plant.
    pub coefficients: Vec<Rational>,
    /// The disclosed value.
    pub value: Rational,
    /// Its noise variance in the value's units squared; 0 for an exact identity.
    pub noise_var: Rational,
    /// The original disclosure's provenance cluster.
    pub cluster: ContentHash,
}

/// Plants with capacities and the disclosures about them.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    /// Each plant's capacity; each quantity lies in `[0, capacity]`.
    pub capacities: Vec<Rational>,
    /// The disclosures.
    pub disclosures: Vec<Disclosure>,
}

/// What the data alone say about a functional.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataIdentifiability {
    /// The data determine it.
    IdentifiedFunctional,
    /// The exact identities and capacities bound it.
    PartiallyIdentifiedSet {
        /// The least feasible value.
        lo: Rational,
        /// The greatest feasible value.
        hi: Rational,
    },
    /// No observation moves with it; a basis of the operators' nullspace.
    UnidentifiedDirection {
        /// The basis.
        nullspace: Vec<Vec<Rational>>,
    },
}

/// A Gaussian prior on the plant quantities.
#[derive(Clone, Debug, PartialEq)]
pub struct GaussianPrior {
    /// Prior means.
    pub mean: Vec<Rational>,
    /// Prior covariance, row-major `n × n`.
    pub covariance: Vec<Rational>,
    /// The prior family's digest.
    pub family: ContentHash,
}

/// The prior-relative diagnostic `Var(post)/Var(prior)` of a functional; never a status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosteriorContraction {
    /// `Var(post)/Var(prior)`, quantized.
    pub var_ratio: QuantizationEvent,
    /// The posterior mean of the functional, quantized.
    pub mean: QuantizationEvent,
    /// Its posterior standard deviation, quantized.
    pub sd: QuantizationEvent,
    /// The prior family it is relative to.
    pub prior_family: ContentHash,
}

/// Why a problem cannot be assessed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwinError {
    /// A coefficient vector, capacity list or prior of the wrong size.
    Shape,
    /// Two disclosures from one cluster disagree.
    ClusterConflict,
    /// The exact identities and capacities admit no quantities.
    Infeasible,
    /// Exact arithmetic overflowed.
    Overflow,
    /// The prior is singular for this functional.
    DegeneratePrior,
    /// A result could not be quantized.
    Quantization,
}

impl PosteriorContraction {
    /// A quantized value as a rational.
    #[must_use]
    pub fn value(event: &QuantizationEvent) -> Rational {
        Rational::new(event.output, 10_i128.pow(PLACES)).expect("a nonzero denominator")
    }
}

type Row = Vec<Rational>;

fn q(n: i128) -> Rational {
    Rational::from_integer(n)
}

fn dot(a: &[Rational], b: &[Rational]) -> Result<Rational, TwinError> {
    let mut s = q(0);
    for (x, y) in a.iter().zip(b) {
        s = s.checked_add(x.checked_mul(*y).map_err(|_| TwinError::Overflow)?).map_err(|_| TwinError::Overflow)?;
    }
    Ok(s)
}

/// Row-reduces `rows` (each with `width` columns) in place; returns the pivot columns.
fn rref(rows: &mut [Row], width: usize) -> Result<Vec<usize>, TwinError> {
    let mut pivots = Vec::new();
    let mut r = 0;
    for col in 0..width {
        let Some(p) = (r..rows.len()).find(|&i| rows[i][col] != q(0)) else { continue };
        rows.swap(r, p);
        let lead = rows[r][col];
        for x in &mut rows[r] {
            *x = x.checked_div(lead).map_err(|_| TwinError::Overflow)?;
        }
        for i in 0..rows.len() {
            if i != r && rows[i][col] != q(0) {
                let f = rows[i][col];
                for j in 0..rows[i].len() {
                    let d = f.checked_mul(rows[r][j]).map_err(|_| TwinError::Overflow)?;
                    rows[i][j] = rows[i][j].checked_sub(d).map_err(|_| TwinError::Overflow)?;
                }
            }
        }
        pivots.push(col);
        r += 1;
    }
    Ok(pivots)
}

impl Problem {
    /// One disclosure per cluster (the first); refuses when two in one cluster disagree or sizes differ.
    fn fitted(&self) -> Result<Vec<&Disclosure>, TwinError> {
        let n = self.capacities.len();
        let mut by: BTreeMap<ContentHash, &Disclosure> = BTreeMap::new();
        for d in &self.disclosures {
            if d.coefficients.len() != n {
                return Err(TwinError::Shape);
            }
            match by.get(&d.cluster) {
                Some(e) if e.coefficients != d.coefficients || e.value != d.value => {
                    return Err(TwinError::ClusterConflict);
                }
                Some(_) => {}
                None => {
                    by.insert(d.cluster, d);
                }
            }
        }
        Ok(by.into_values().collect())
    }

    /// The functional's status from the operators and exact identities alone.
    pub fn identifiability(&self, functional: &[Rational]) -> Result<DataIdentifiability, TwinError> {
        let n = self.capacities.len();
        if functional.len() != n {
            return Err(TwinError::Shape);
        }
        let rows: Vec<Row> = self.fitted()?.iter().map(|d| d.coefficients.clone()).collect();
        let mut base = rows.clone();
        let rank = rref(&mut base, n)?.len();
        let mut with = rows.clone();
        with.push(functional.to_vec());
        if rref(&mut with, n)?.len() == rank {
            return Ok(DataIdentifiability::IdentifiedFunctional);
        }
        let mut annihilated = true;
        for r in &rows {
            annihilated &= dot(r, functional)? == q(0);
        }
        if annihilated {
            return Ok(DataIdentifiability::UnidentifiedDirection { nullspace: nullspace(&rows, n)? });
        }
        let (lo, hi) = self.bounds(functional)?;
        Ok(DataIdentifiability::PartiallyIdentifiedSet { lo, hi })
    }

    /// The least and greatest `c·x` over `{exact identities hold, 0 ≤ x ≤ capacity}`, by vertex enumeration.
    fn bounds(&self, c: &[Rational]) -> Result<(Rational, Rational), TwinError> {
        let n = self.capacities.len();
        let exact: Vec<&Disclosure> = self.fitted()?.into_iter().filter(|d| d.noise_var == q(0)).collect();
        let mut best: Option<(Rational, Rational)> = None;
        // Each plant is free, at 0, or at its capacity; a vertex fixes enough plants that the system is determined.
        for code in 0..3_usize.pow(n as u32) {
            let fixed: Vec<Option<Rational>> = (0..n)
                .map(|i| match code / 3_usize.pow(i as u32) % 3 {
                    0 => None,
                    1 => Some(q(0)),
                    _ => Some(self.capacities[i]),
                })
                .collect();
            let free: Vec<usize> = (0..n).filter(|i| fixed[*i].is_none()).collect();
            // Augmented system over the free plants.
            let mut rows: Vec<Row> = Vec::new();
            for d in &exact {
                let mut rhs = d.value;
                for (i, f) in fixed.iter().enumerate() {
                    if let Some(v) = f {
                        rhs = rhs
                            .checked_sub(d.coefficients[i].checked_mul(*v).map_err(|_| TwinError::Overflow)?)
                            .map_err(|_| TwinError::Overflow)?;
                    }
                }
                let mut row: Row = free.iter().map(|&i| d.coefficients[i]).collect();
                row.push(rhs);
                rows.push(row);
            }
            let pivots = rref(&mut rows, free.len() + 1)?;
            if pivots.contains(&free.len()) || pivots.len() != free.len() {
                continue; // inconsistent, or not a vertex
            }
            let mut x: Vec<Rational> = fixed.iter().map(|f| f.unwrap_or(q(0))).collect();
            for (k, &col) in pivots.iter().enumerate() {
                x[free[col]] = rows[k][free.len()];
            }
            if x.iter().zip(&self.capacities).any(|(v, cap)| *v < q(0) || v > cap) {
                continue;
            }
            let value = dot(c, &x)?;
            best = Some(match best {
                None => (value, value),
                Some((lo, hi)) => (lo.min(value), hi.max(value)),
            });
        }
        best.ok_or(TwinError::Infeasible)
    }

    /// `Var(post)/Var(prior)` of the functional under `prior` and the fitted disclosures' Gaussian noise.
    pub fn contraction(
        &self,
        functional: &[Rational],
        prior: &GaussianPrior,
    ) -> Result<PosteriorContraction, TwinError> {
        let n = self.capacities.len();
        if functional.len() != n || prior.mean.len() != n || prior.covariance.len() != n * n {
            return Err(TwinError::Shape);
        }
        let fitted = self.fitted()?;
        let rows: Vec<Vec<f64>> = fitted.iter().map(|d| d.coefficients.iter().map(|r| to_f64(*r)).collect()).collect();
        let values: Vec<f64> = fitted.iter().map(|d| to_f64(d.value)).collect();
        let sigma = |i: usize, j: usize| to_f64(prior.covariance[i * n + j]);
        let mean_of = |i: usize| to_f64(prior.mean[i]);
        // S = A Σ Aᵀ + R, K = Σ Aᵀ S⁻¹; posterior Σ' = Σ − K A Σ, mean' = μ + K (b − A μ).
        let m = rows.len();
        let sa: Vec<Vec<f64>> =
            (0..n).map(|i| (0..m).map(|k| (0..n).map(|j| sigma(i, j) * rows[k][j]).sum()).collect()).collect();
        let mut s: Vec<Vec<f64>> =
            (0..m).map(|k| (0..m).map(|l| (0..n).map(|i| rows[k][i] * sa[i][l]).sum::<f64>()).collect()).collect();
        for (k, d) in fitted.iter().enumerate() {
            s[k][k] += to_f64(d.noise_var);
        }
        let s_inv = invert(&s).ok_or(TwinError::DegeneratePrior)?;
        let k_gain: Vec<Vec<f64>> =
            (0..n).map(|i| (0..m).map(|l| (0..m).map(|k| sa[i][k] * s_inv[k][l]).sum()).collect()).collect();
        let c: Vec<f64> = functional.iter().map(|r| to_f64(*r)).collect();
        let prior_var: f64 = (0..n).map(|i| (0..n).map(|j| c[i] * sigma(i, j) * c[j]).sum::<f64>()).sum();
        if prior_var <= 0.0 {
            return Err(TwinError::DegeneratePrior);
        }
        // cᵀ K A Σ c = (Kᵀ c)ᵀ (A Σ c).
        let kc: Vec<f64> = (0..m).map(|l| (0..n).map(|i| k_gain[i][l] * c[i]).sum()).collect();
        let asc: Vec<f64> = (0..m).map(|l| (0..n).map(|i| sa[i][l] * c[i]).sum()).collect();
        let post_var = prior_var - kc.iter().zip(&asc).map(|(a, b)| a * b).sum::<f64>();
        let innovation: Vec<f64> =
            (0..m).map(|k| values[k] - (0..n).map(|i| rows[k][i] * mean_of(i)).sum::<f64>()).collect();
        let prior_mean: f64 = (0..n).map(|i| c[i] * mean_of(i)).sum();
        let mean = prior_mean + kc.iter().zip(&innovation).map(|(a, b)| a * b).sum::<f64>();
        let var = post_var.max(0.0);
        let qz = |x: f64, cause: &str| quantize(x, PLACES, cause).map_err(|_| TwinError::Quantization);
        Ok(PosteriorContraction {
            var_ratio: qz(var / prior_var, "twin contraction var_ratio")?,
            mean: qz(mean, "twin posterior mean")?,
            sd: qz(var.sqrt(), "twin posterior sd")?,
            prior_family: prior.family,
        })
    }
}

fn to_f64(r: Rational) -> f64 {
    r.numerator() as f64 / r.denominator() as f64
}

/// A basis of `{v : rows·v = 0}`, from the reduced row echelon form.
fn nullspace(rows: &[Row], n: usize) -> Result<Vec<Row>, TwinError> {
    let mut m = rows.to_vec();
    let pivots = rref(&mut m, n)?;
    let mut basis = Vec::new();
    for free in (0..n).filter(|c| !pivots.contains(c)) {
        let mut v = vec![q(0); n];
        v[free] = q(1);
        for (k, &p) in pivots.iter().enumerate() {
            v[p] = m[k][free].checked_neg().map_err(|_| TwinError::Overflow)?;
        }
        basis.push(v);
    }
    Ok(basis)
}

/// Gauss–Jordan inverse with partial pivoting; `None` when singular.
fn invert(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut m: Vec<Vec<f64>> = a
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut row = r.clone();
            row.extend((0..n).map(|j| if i == j { 1.0 } else { 0.0 }));
            row
        })
        .collect();
    for col in 0..n {
        let p = (col..n).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))?;
        if m[p][col].abs() < 1e-300 {
            return None;
        }
        m.swap(col, p);
        let lead = m[col][col];
        for x in &mut m[col] {
            *x /= lead;
        }
        let pivot = m[col].clone();
        for (i, row) in m.iter_mut().enumerate() {
            if i != col {
                let f = row[col];
                for (x, p) in row.iter_mut().zip(&pivot) {
                    *x -= f * p;
                }
            }
        }
    }
    Some(m.into_iter().map(|r| r[n..].to_vec()).collect())
}
