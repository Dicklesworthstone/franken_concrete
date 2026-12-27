//! Durable content-addressed journals and exact forecast scoring (plan §§10, 12).
#![forbid(unsafe_code)]

pub mod anchor;
pub mod archive;
pub mod cas;
pub mod certificate;
pub mod conservation;
pub mod durable;
pub mod economic;
pub mod forecast_registry;
pub mod journal;
pub mod log_score;
mod mmr;
pub mod preledger;
pub mod register;
pub mod results;
pub mod witness;

// Fork/exec briefly inherits other threads' file locks. Serialize subprocess
// tests with tests that close and immediately reopen a durable cell.
#[cfg(test)]
static FILE_PROCESS_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
