//! The public-data edge: which uses a source's terms allow, before anything it published is used.
//!
//! The rules are the core's (`fconc_core::source_rights`), under this crate's name. This crate once had its own copy,
//! which refused commercial analysis of a non-commercial source even with a recorded permission (plan §44.15).
#![forbid(unsafe_code)]

pub use fconc_core::{conf, source_rights};
