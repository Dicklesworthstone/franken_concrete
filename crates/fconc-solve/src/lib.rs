//! Public solver interface over the bounded, exact core reference implementation.
#![forbid(unsafe_code)]

pub use fconc_core::solver::lp::{Certificate, Program, Row, audit, rawmix};
