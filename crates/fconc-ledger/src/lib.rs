//! Durable content-addressed journals and exact forecast scoring (plan §§10, 12).
#![forbid(unsafe_code)]

pub mod archive;
pub mod cas;
pub mod durable;
pub mod forecast_registry;
pub mod journal;
mod mmr;
