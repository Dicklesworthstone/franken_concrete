//! Structured concurrency runtime shell for FrankenConcrete (`ADR-PROG-13`, `ADR-SUB-01..06`, `INT-AS-001`).
//!
//! This crate is the sole M0 owner of `asupersync = "=0.7.0"` (`default-features = false`,
//! `features = ["runtime-core", "native-runtime", "process"]`). It keeps `asupersync::Cx` strictly
//! confined inside the shell layer (`INV-SUB-4`): callers receive pure domain diagnostics or a
//! `Cx`-free [`CancelGate`].

use asupersync::cx::Cx;
use asupersync::runtime::{Runtime, RuntimeBuilder};
use asupersync::types::Budget;
use fconc_core::gaterec::json::Json;
use std::fmt;

/// Exact pinned `asupersync` version required by `ADR-SUB-01`.
pub const ASUPERSYNC_PIN: &str = "0.7.0";

/// Stable call-site identifier for `INT-AS-001` / `ADR-SUB-06` census verification.
pub const DOCTOR_CALL_SITE: &str = "fconc_runtime::doctor_probe";

/// Default deterministic poll quota for `fconc doctor` runtime probe.
pub const DOCTOR_POLL_QUOTA: u32 = 1024;

/// Default deterministic cost quota (µs) for `fconc doctor` runtime probe.
pub const DOCTOR_COST_QUOTA: u64 = 1_000_000;

/// Runtime initialization or cancellation error (never maps to exit `1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeError {
    /// Closed CLI exit class (`5` foundation runtime error, `8` invariant violation).
    pub exit: u8,
    /// Diagnostic explanation.
    pub detail: String,
}

impl RuntimeError {
    fn init(detail: impl Into<String>) -> Self {
        Self { exit: 5, detail: detail.into() }
    }

    fn checkpoint(detail: impl Into<String>) -> Self {
        Self { exit: 8, detail: detail.into() }
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "runtime error (exit {}): {}", self.exit, self.detail)
    }
}

impl std::error::Error for RuntimeError {}

/// Deterministic diagnostic result returned by [`doctor_probe`].
///
/// Contains only pure domain/std fields so `asupersync::Cx` never leaks into `fconc-wire` or CLI schemas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DoctorProbeReport {
    /// Exact pinned `asupersync` version (`"0.7.0"`).
    pub asupersync_version: &'static str,
    /// Reached non-test `Cx` call site (`"fconc_runtime::doctor_probe"`).
    pub call_site: &'static str,
    /// Whether `cx.checkpoint_with(...)` completed without error inside `runtime.block_on(...)`.
    pub cx_checkpoint_ok: bool,
    /// Whether cancellation was requested on the request context.
    pub cancel_requested: bool,
    /// Remaining poll quota observed on `cx.budget()`.
    pub budget_poll_quota: u32,
    /// Configured cost quota observed on `cx.budget()`.
    pub budget_cost_quota: Option<u64>,
    /// Whether a bounded child scope was opened inside the request region.
    pub child_scope_opened: bool,
}

impl DoctorProbeReport {
    /// Canonical JSON projection embedded in `fconc doctor` output under `runtime`.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("state", Json::str("Integrated")),
            ("asupersync_version", Json::str(self.asupersync_version)),
            ("call_site", Json::str(self.call_site)),
            ("cx_checkpoint_ok", Json::Bool(self.cx_checkpoint_ok)),
            ("cancel_requested", Json::Bool(self.cancel_requested)),
            ("budget_poll_quota", Json::Str(self.budget_poll_quota.to_string())),
            (
                "budget_cost_quota",
                self.budget_cost_quota.map_or(Json::Null, |q| Json::Str(q.to_string())),
            ),
            ("child_scope_opened", Json::Bool(self.child_scope_opened)),
        ])
    }
}

/// `Cx`-free cancellation gate handed to synchronous core kernels (`INV-SUB-4`).
pub struct CancelGate<'a> {
    cx: &'a Cx,
}

impl CancelGate<'_> {
    /// Cooperative cancellation checkpoint backed by `asupersync::Cx::checkpoint`.
    pub fn checkpoint(&self) -> Result<(), RuntimeError> {
        self.cx.checkpoint().map_err(|err| RuntimeError::checkpoint(format!("cx.checkpoint refused: {err}")))
    }

    /// Non-blocking cancellation check backed by `asupersync::Cx::is_cancel_requested`.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cx.is_cancel_requested()
    }
}

/// Owned single-thread `asupersync` runtime shell for M0 CLI and supervision paths.
pub struct RuntimeShell {
    runtime: Runtime,
}

impl RuntimeShell {
    /// Constructs a current-thread `asupersync` runtime.
    pub fn new_current_thread() -> Result<Self, RuntimeError> {
        let runtime = RuntimeBuilder::current_thread()
            .build()
            .map_err(|err| RuntimeError::init(format!("asupersync RuntimeBuilder::current_thread failed: {err}")))?;
        Ok(Self { runtime })
    }

    /// Executes `work` inside a capability-bounded request `Cx` minted by the runtime, exposing only [`CancelGate`].
    pub fn run_budgeted<T, F>(&self, poll_quota: u32, cost_quota: u64, work: F) -> Result<T, RuntimeError>
    where
        F: FnOnce(&CancelGate<'_>) -> Result<T, RuntimeError>,
    {
        let budget = Budget::new().with_poll_quota(poll_quota).with_cost_quota(cost_quota);
        let cx = self.runtime.request_cx_with_budget(budget);
        self.runtime.block_on(async move {
            cx.checkpoint_with("fconc.runtime.run_budgeted")
                .map_err(|err| RuntimeError::checkpoint(format!("entry checkpoint failed: {err}")))?;
            let gate = CancelGate { cx: &cx };
            let out = work(&gate)?;
            cx.checkpoint_with("fconc.runtime.run_budgeted.exit")
                .map_err(|err| RuntimeError::checkpoint(format!("exit checkpoint failed: {err}")))?;
            Ok(out)
        })
    }
}

/// Real, reached non-test `asupersync::Cx` call site invoked by `fconc doctor` (`INT-AS-001`, `ADR-SUB-06`).
///
/// Builds a current-thread `asupersync::runtime::Runtime`, mints a capability-bounded `Cx` via
/// `Runtime::request_cx_with_budget`, opens a child region scope, runs `cx.checkpoint_with(...)` inside
/// `runtime.block_on(...)`, and returns a deterministic [`DoctorProbeReport`].
pub fn doctor_probe() -> Result<DoctorProbeReport, RuntimeError> {
    let shell = RuntimeShell::new_current_thread()?;
    let budget = Budget::new()
        .with_poll_quota(DOCTOR_POLL_QUOTA)
        .with_cost_quota(DOCTOR_COST_QUOTA);
    let cx = shell.runtime.request_cx_with_budget(budget);

    shell.runtime.block_on(async move {
        cx.checkpoint_with("fconc.doctor")
            .map_err(|err| RuntimeError::checkpoint(format!("doctor Cx checkpoint failed: {err}")))?;
        let child_budget = Budget::new().with_poll_quota(DOCTOR_POLL_QUOTA / 2);
        let scope = cx.scope_with_budget(child_budget);
        let observed = cx.budget();
        let child_scope_opened = scope.region_id() == cx.region_id()
            && scope.budget().remaining_polls() <= observed.remaining_polls()
            && scope.budget().remaining_polls() == DOCTOR_POLL_QUOTA / 2;
        let _region_id = cx.region_id();
        let _task_id = cx.task_id();
        Ok(DoctorProbeReport {
            asupersync_version: ASUPERSYNC_PIN,
            call_site: DOCTOR_CALL_SITE,
            cx_checkpoint_ok: true,
            cancel_requested: cx.is_cancel_requested(),
            budget_poll_quota: observed.remaining_polls(),
            budget_cost_quota: observed.remaining_cost(),
            child_scope_opened,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_as_001_doctor_probe_reaches_real_cx_deterministically() {
        let first = doctor_probe().expect("asupersync =0.7.0 doctor_probe must succeed");
        let second = doctor_probe().expect("second doctor_probe must succeed");
        assert_eq!(first, second, "doctor probe report must be deterministic");
        assert_eq!(first.asupersync_version, "0.7.0");
        assert_eq!(first.call_site, "fconc_runtime::doctor_probe");
        assert!(first.cx_checkpoint_ok);
        assert!(!first.cancel_requested);
        assert_eq!(first.budget_poll_quota, DOCTOR_POLL_QUOTA);
        assert_eq!(first.budget_cost_quota, Some(DOCTOR_COST_QUOTA));
        assert!(first.child_scope_opened);
    }

    #[test]
    fn runtime_shell_runs_budgeted_work_with_cx_free_cancel_gate() {
        let shell = RuntimeShell::new_current_thread().unwrap();
        let answer = shell
            .run_budgeted(64, 10_000, |gate| {
                gate.checkpoint()?;
                assert!(!gate.is_cancelled());
                Ok(42_u64)
            })
            .unwrap();
        assert_eq!(answer, 42);
    }
}
