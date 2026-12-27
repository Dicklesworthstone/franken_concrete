//! Public solver interface over the bounded, exact core reference implementation.
#![forbid(unsafe_code)]

pub use fconc_core::solver::lp::{Certificate, DualBound, Incumbent, Program, Row, SolveOutcome, audit, mix, rawmix};
pub use fconc_core::wide_lp;
