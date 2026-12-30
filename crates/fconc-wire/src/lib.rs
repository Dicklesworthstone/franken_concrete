//! Lossless output for the registered M0 command surface.
//!
//! Physical quantities are exact rationals with decimal-string components. Calculator envelopes carry synthetic fixture scope. The forecast catalog describes
//! archived public registrations. Both carry immutable claim limits. This slice does not issue
//! permissions, or implement the complete evidence DAG planned in BD-006.

pub mod agg;
pub mod billing;
pub mod core_assessment;
pub mod decode;
pub mod envelope;
pub mod evidence;
pub mod exchange;
pub mod fa_intent;
mod fields;
pub mod forecast;
pub mod margin;
pub mod output;
pub mod quality;
pub mod quantity;
pub mod recon;
pub mod records;
pub mod tickets;
#[rustfmt::skip]
pub mod verbs;

pub use fconc_core::gaterec::json::Json;
