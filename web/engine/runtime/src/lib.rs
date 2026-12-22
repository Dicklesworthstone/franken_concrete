//! Browser stand-in for `crates/fconc-runtime`.
//!
//! The product crate drives asupersync, which this target cannot build with the product's features. The CLI reaches
//! it only from `fconc doctor`, so this crate offers the two calls `doctor` makes and reports the runtime as absent.
//! It never claims a probe ran.

#![forbid(unsafe_code)]

use fconc_core::gaterec::json::Json;

/// Why the runtime is absent.
pub struct RuntimeError {
    /// Diagnostic explanation.
    pub detail: String,
}

/// The report `doctor` prints under `runtime`.
pub struct DoctorProbeReport {
    reason: String,
}

impl DoctorProbeReport {
    /// The only state this build has.
    #[must_use]
    pub fn std_fallback(reason: impl Into<String>) -> Self {
        Self { reason: reason.into() }
    }

    /// The report as JSON.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("state", Json::str("NotInBrowserBuild")),
            ("runtime", Json::str("none")),
            ("reason", Json::str(&self.reason)),
        ])
    }
}

/// There is no runtime to probe in a page.
///
/// # Errors
/// Always.
pub fn doctor_probe() -> Result<DoctorProbeReport, RuntimeError> {
    Err(RuntimeError { detail: "The asupersync runtime is not part of the browser build of fconc.".to_owned() })
}
