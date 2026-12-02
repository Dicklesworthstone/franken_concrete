//! Lossless output for the registered M0 command surface.
//!
//! Physical quantities are exact rationals with decimal-string components. Every envelope records synthetic,
//! assumption-grade scope and immutable claim limits. This slice does not admit observed claims, issue
//! permissions, or implement the complete evidence DAG planned in BD-006.

pub mod core_assessment;
pub mod envelope;
pub mod evidence;
pub mod forecast;
pub mod output;
pub mod quality;
#[rustfmt::skip]
pub mod verbs;

pub use fconc_core::gaterec::json::Json;
