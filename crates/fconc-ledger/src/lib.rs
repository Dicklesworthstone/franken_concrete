//! In-memory content-addressed bodies and a hash-chained journal per authority cell (plan §12).
#![forbid(unsafe_code)]

pub mod cas;
pub mod journal;
mod mmr;
