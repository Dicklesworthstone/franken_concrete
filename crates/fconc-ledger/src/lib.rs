//! Content-addressed bodies, a hash-chained journal and exact forecast scoring (plan §§10, 12).
#![forbid(unsafe_code)]

pub mod cas;
pub mod forecast_registry;
pub mod journal;
mod mmr;
pub mod archive;
