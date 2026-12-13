//! Structured concurrency runtime shell for FrankenConcrete (`ADR-PROG-13`, `ADR-SUB-01..06`, `INT-AS-001`, `KILL-AS`).
//!
//! This crate is the sole M0 owner of `asupersync = "=0.7.0"` (`default-features = false`,
//! `features = ["runtime-core", "native-runtime", "process"]`). It keeps `asupersync::Cx` strictly
//! confined inside the shell layer (`INV-SUB-4`): callers receive pure domain diagnostics or a
//! `Cx`-free [`CancelGate`].
//!
//! When `KILL-AS` fires (`INT-AS-001` fails after one fix cycle), the crate preserves the exact
//! structured-concurrency vocabulary through [`RuntimeState::StdFallback`] and [`StdFallbackShell`]
//! backed purely by `std::sync::atomic` and `std::thread::scope` with cooperative cancellation,
//! orderly scoped teardown, and strict obligation-leak accounting.

use asupersync::cx::Cx;
use asupersync::runtime::{Runtime, RuntimeBuilder};
use asupersync::types::Budget;
use fconc_core::gaterec::json::Json;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Exact pinned `asupersync` version required by `ADR-SUB-01`.
pub const ASUPERSYNC_PIN: &str = "0.7.0";

/// Stable call-site identifier for `INT-AS-001` / `ADR-SUB-06` census verification.
pub const DOCTOR_CALL_SITE: &str = "fconc_runtime::doctor_probe";

/// Default deterministic poll quota for `fconc doctor` runtime probe.
pub const DOCTOR_POLL_QUOTA: u32 = 1024;

/// Default deterministic cost quota (µs) for `fconc doctor` runtime probe.
pub const DOCTOR_COST_QUOTA: u64 = 1_000_000;

/// Active runtime state reported by `fconc doctor` (`ADR-SUB-06`, `KILL-AS`, plan P5A §30.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeState {
    /// Normal M0+ state: backed by crates.io `asupersync = "=0.7.0"` with a reached `Cx` call site.
    Integrated,
    /// `KILL-AS` fallback state: `asupersync` claim withdrawn; backed by `std` threads/sockets preserving
    /// region, cancellation, teardown, and obligation vocabulary types (`doctor` prints `runtime: std-fallback`).
    StdFallback,
}

impl RuntimeState {
    /// Canonical JSON state token (`"Integrated"` or `"StdFallback"`).
    #[must_use]
    pub const fn as_json_state(self) -> &'static str {
        match self {
            Self::Integrated => "Integrated",
            Self::StdFallback => "StdFallback",
        }
    }

    /// Canonical `fconc doctor` runtime label (`"integrated"` or `"std-fallback"`).
    #[must_use]
    pub const fn doctor_label(self) -> &'static str {
        match self {
            Self::Integrated => "integrated",
            Self::StdFallback => "std-fallback",
        }
    }
}

/// Runtime initialization, cancellation, or obligation-accounting error (never maps to exit `1`).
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

    fn obligation_leak(detail: impl Into<String>) -> Self {
        Self { exit: 8, detail: detail.into() }
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "runtime error (exit {}): {}", self.exit, self.detail)
    }
}

impl std::error::Error for RuntimeError {}

/// Deterministic diagnostic result returned by [`doctor_probe`] or [`DoctorProbeReport::std_fallback`].
///
/// Contains only pure domain/std fields so `asupersync::Cx` never leaks into `fconc-wire` or CLI schemas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DoctorProbeReport {
    /// Active runtime state (`Integrated` or `StdFallback`).
    pub state: RuntimeState,
    /// Exact pinned `asupersync` version (`"0.7.0"` when `Integrated`, `"withdrawn"` when `StdFallback`).
    pub asupersync_version: &'static str,
    /// Reached non-test `Cx` call site (`"fconc_runtime::doctor_probe"` or `"fconc_runtime::StdFallbackShell"`).
    pub call_site: &'static str,
    /// Whether `cx.checkpoint_with(...)` (or fallback cancellation checkpoint) completed without error.
    pub cx_checkpoint_ok: bool,
    /// Whether cancellation was requested on the request context.
    pub cancel_requested: bool,
    /// Remaining poll quota observed on `cx.budget()`.
    pub budget_poll_quota: u32,
    /// Configured cost quota observed on `cx.budget()`.
    pub budget_cost_quota: Option<u64>,
    /// Whether a bounded child scope was opened inside the request region.
    pub child_scope_opened: bool,
    /// Optional fallback reason populated only when `state == RuntimeState::StdFallback`.
    pub fallback_reason: Option<String>,
}

impl DoctorProbeReport {
    /// Constructs a deterministic `KILL-AS` fallback report (`RuntimeState::StdFallback`) verifying that
    /// [`StdFallbackShell`] completes a real scoped checkpoint and obligation cycle.
    #[must_use]
    pub fn std_fallback(reason: impl Into<String>) -> Self {
        let shell = StdFallbackShell::new();
        let probe_ok = shell
            .run_region("fconc.doctor.std-fallback", |scope| {
                scope.checkpoint()?;
                let ob = scope.reserve_obligation("doctor-probe");
                ob.fulfill();
                Ok(())
            })
            .is_ok();
        Self {
            state: RuntimeState::StdFallback,
            asupersync_version: "withdrawn",
            call_site: "fconc_runtime::StdFallbackShell",
            cx_checkpoint_ok: probe_ok,
            cancel_requested: false,
            budget_poll_quota: DOCTOR_POLL_QUOTA,
            budget_cost_quota: Some(DOCTOR_COST_QUOTA),
            child_scope_opened: probe_ok,
            fallback_reason: Some(reason.into()),
        }
    }

    /// Canonical JSON projection embedded in `fconc doctor` output under `runtime`.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let mut fields = vec![
            ("state", Json::str(self.state.as_json_state())),
            ("runtime", Json::str(self.state.doctor_label())),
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
        ];
        if let Some(reason) = &self.fallback_reason {
            fields.push(("asupersync_claim_withdrawn", Json::Bool(true)));
            fields.push(("reason", Json::str(reason)));
        }
        Json::obj(fields)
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

/// Cooperative cancellation token for [`StdFallbackShell`] (`KILL-AS` std-backed vocabulary).
///
/// Supports structured downward-only propagation via [`child`](Self::child): cancelling a parent
/// token cancels every descendant region, while cancelling a child region never cancels its parent
/// shell or future sibling regions.
#[derive(Clone, Debug, Default)]
pub struct FallbackCancelToken {
    state: Arc<FallbackCancelState>,
}

#[derive(Debug, Default)]
struct FallbackCancelState {
    parent: Option<Arc<Self>>,
    cancelled: AtomicBool,
}

impl FallbackCancelToken {
    /// Creates a child token that observes cancellation of `self` (and any ancestor of `self`)
    /// without propagating its own cancellation upward to `self`.
    #[must_use]
    pub fn child(&self) -> Self {
        Self {
            state: Arc::new(FallbackCancelState {
                parent: Some(Arc::clone(&self.state)),
                cancelled: AtomicBool::new(false),
            }),
        }
    }

    /// Requests cooperative cancellation across every worker sharing this token or its descendants.
    pub fn cancel(&self) {
        self.state.cancelled.store(true, Ordering::SeqCst);
    }

    /// Returns `true` once cancellation has been requested on this token or any ancestor.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        let mut state = Some(self.state.as_ref());
        while let Some(current) = state {
            if current.cancelled.load(Ordering::SeqCst) {
                return true;
            }
            state = current.parent.as_deref();
        }
        false
    }

    /// Cooperative cancellation checkpoint returning exit `8` when cancelled.
    pub fn checkpoint(&self) -> Result<(), RuntimeError> {
        if self.is_cancelled() {
            Err(RuntimeError::checkpoint("std-fallback region cancelled at checkpoint"))
        } else {
            Ok(())
        }
    }
}

// Cancels from the worker's own stack on an error or unwind. Waiting to observe a
// failed JoinHandle can deadlock when an earlier handle is waiting for cancellation.
struct WorkerCancelGuard {
    cancel: FallbackCancelToken,
    succeeded: bool,
}

impl Drop for WorkerCancelGuard {
    fn drop(&mut self) {
        if !self.succeeded {
            self.cancel.cancel();
        }
    }
}

#[derive(Debug, Default)]
struct ObligationCounters {
    reserved: AtomicUsize,
    fulfilled: AtomicUsize,
    aborted: AtomicUsize,
    leaked: AtomicUsize,
}

/// Linear obligation token tracked inside a [`FallbackScope`]; dropping without [`fulfill`](Self::fulfill) or
/// [`abort`](Self::abort) increments the region's leak counter so region exit refuses with exit `8`.
pub struct FallbackObligation {
    name: &'static str,
    counters: Arc<ObligationCounters>,
    resolved: bool,
}

impl FallbackObligation {
    /// Label identifying this obligation.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Marks the obligation fulfilled (committed cleanly).
    pub fn fulfill(mut self) {
        self.resolved = true;
        self.counters.fulfilled.fetch_add(1, Ordering::SeqCst);
    }

    /// Marks the obligation cleanly aborted (rolled back without leaking).
    pub fn abort(mut self) {
        self.resolved = true;
        self.counters.aborted.fetch_add(1, Ordering::SeqCst);
    }
}

impl Drop for FallbackObligation {
    fn drop(&mut self) {
        if !self.resolved {
            self.counters.leaked.fetch_add(1, Ordering::SeqCst);
        }
    }
}

/// Deterministic summary of a completed [`FallbackScope`] region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FallbackRegionReceipt {
    /// Region name.
    pub region: &'static str,
    /// Total obligations reserved inside the region.
    pub obligations_reserved: usize,
    /// Total obligations fulfilled cleanly.
    pub obligations_fulfilled: usize,
    /// Total obligations cleanly aborted.
    pub obligations_aborted: usize,
    /// Whether cancellation had been requested by region exit.
    pub cancelled: bool,
}

/// Region scope passed to closures executing under [`StdFallbackShell`].
pub struct FallbackScope {
    region: &'static str,
    cancel: FallbackCancelToken,
    counters: Arc<ObligationCounters>,
}

impl FallbackScope {
    /// Returns the region's name.
    #[must_use]
    pub const fn region(&self) -> &'static str {
        self.region
    }

    /// Clones a handle to the region's cooperative cancellation token.
    #[must_use]
    pub fn cancel_token(&self) -> FallbackCancelToken {
        self.cancel.clone()
    }

    /// Requests cancellation of this region.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// Non-blocking cancellation query.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// Cooperative cancellation checkpoint returning exit `8` once cancelled.
    pub fn checkpoint(&self) -> Result<(), RuntimeError> {
        self.cancel.checkpoint()
    }

    /// Reserves a tracked obligation that MUST be fulfilled or aborted before the region closes.
    #[must_use]
    pub fn reserve_obligation(&self, name: &'static str) -> FallbackObligation {
        self.counters.reserved.fetch_add(1, Ordering::SeqCst);
        FallbackObligation { name, counters: Arc::clone(&self.counters), resolved: false }
    }

    /// Runs `tasks` concurrently on `std::thread::scope` and guarantees every spawned thread is joined before
    /// returning (orderly scoped teardown). A worker error or panic cancels its region immediately,
    /// independently of join order. Every remaining worker is joined, and successful results retain
    /// input order. Workers must cooperate with cancellation; an unresponsive worker cannot be preempted.
    pub fn run_scoped_workers<T, F>(&self, tasks: Vec<F>) -> Result<Vec<T>, RuntimeError>
    where
        T: Send,
        F: FnOnce(FallbackCancelToken) -> Result<T, RuntimeError> + Send,
    {
        self.checkpoint()?;
        std::thread::scope(|s| {
            let handles: Vec<_> = tasks
                .into_iter()
                .map(|task| {
                    let tok = self.cancel.clone();
                    s.spawn(move || {
                        let mut guard = WorkerCancelGuard { cancel: tok.clone(), succeeded: false };
                        let result = task(tok);
                        guard.succeeded = result.is_ok();
                        result
                    })
                })
                .collect();
            let mut results = Vec::with_capacity(handles.len());
            let mut first_err: Option<RuntimeError> = None;
            for handle in handles {
                match handle.join() {
                    Ok(Ok(val)) => results.push(val),
                    Ok(Err(err)) => {
                        self.cancel.cancel();
                        if first_err.is_none() {
                            first_err = Some(err);
                        }
                    }
                    Err(_) => {
                        self.cancel.cancel();
                        if first_err.is_none() {
                            first_err = Some(RuntimeError::checkpoint("std-fallback worker thread panicked"));
                        }
                    }
                }
            }
            if let Some(err) = first_err { Err(err) } else { Ok(results) }
        })
    }
}

/// `KILL-AS` fallback shell (`RuntimeState::StdFallback`): std-only structured region, cancellation,
/// scoped teardown, and linear obligation accounting without `asupersync`.
#[derive(Clone, Debug, Default)]
pub struct StdFallbackShell {
    cancel: FallbackCancelToken,
}

impl StdFallbackShell {
    /// Creates a new `StdFallbackShell`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns [`RuntimeState::StdFallback`].
    #[must_use]
    pub const fn state(&self) -> RuntimeState {
        RuntimeState::StdFallback
    }

    /// Clones the shell-level cancellation token.
    #[must_use]
    pub fn cancel_token(&self) -> FallbackCancelToken {
        self.cancel.clone()
    }

    /// Executes `work` inside a structured region and verifies zero leaked obligations on exit.
    ///
    /// Even if `work` returns `Err(_)`, every unresolved obligation dropped during unwind is accounted for;
    /// if any obligation leaked without [`FallbackObligation::fulfill`] or [`FallbackObligation::abort`],
    /// region close refuses with exit `8`.
    pub fn run_region<T, F>(&self, region: &'static str, work: F) -> Result<(T, FallbackRegionReceipt), RuntimeError>
    where
        F: FnOnce(&FallbackScope) -> Result<T, RuntimeError>,
    {
        let counters = Arc::new(ObligationCounters::default());
        let scope = FallbackScope {
            region,
            cancel: self.cancel.child(),
            counters: Arc::clone(&counters),
        };
        scope.checkpoint()?;
        let outcome = work(&scope);
        let reserved = counters.reserved.load(Ordering::SeqCst);
        let fulfilled = counters.fulfilled.load(Ordering::SeqCst);
        let aborted = counters.aborted.load(Ordering::SeqCst);
        let leaked = counters.leaked.load(Ordering::SeqCst);
        let resolved = fulfilled + aborted;
        if leaked > 0 || resolved != reserved {
            return Err(RuntimeError::obligation_leak(format!(
                "region {region} leaked obligation(s): reserved={reserved}, fulfilled={fulfilled}, aborted={aborted}, leaked={leaked}"
            )));
        }
        let val = outcome?;
        Ok((
            val,
            FallbackRegionReceipt {
                region,
                obligations_reserved: reserved,
                obligations_fulfilled: fulfilled,
                obligations_aborted: aborted,
                cancelled: scope.is_cancelled(),
            },
        ))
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
            state: RuntimeState::Integrated,
            asupersync_version: ASUPERSYNC_PIN,
            call_site: DOCTOR_CALL_SITE,
            cx_checkpoint_ok: true,
            cancel_requested: cx.is_cancel_requested(),
            budget_poll_quota: observed.remaining_polls(),
            budget_cost_quota: observed.remaining_cost(),
            child_scope_opened,
            fallback_reason: None,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn int_as_001_doctor_probe_reaches_real_cx_deterministically() {
        let first = doctor_probe().expect("asupersync =0.7.0 doctor_probe must succeed");
        let second = doctor_probe().expect("second doctor_probe must succeed");
        assert_eq!(first, second, "doctor probe report must be deterministic");
        assert_eq!(first.state, RuntimeState::Integrated);
        assert_eq!(first.state.doctor_label(), "integrated");
        assert_eq!(first.asupersync_version, "0.7.0");
        assert_eq!(first.call_site, "fconc_runtime::doctor_probe");
        assert!(first.cx_checkpoint_ok);
        assert!(!first.cancel_requested);
        assert_eq!(first.budget_poll_quota, DOCTOR_POLL_QUOTA);
        assert_eq!(first.budget_cost_quota, Some(DOCTOR_COST_QUOTA));
        assert!(first.child_scope_opened);
        assert_eq!(first.fallback_reason, None);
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

    #[test]
    fn kill_as_std_fallback_region_cancellation_teardown_and_obligations() {
        type WorkerTask<T> = Box<dyn FnOnce(FallbackCancelToken) -> Result<T, RuntimeError> + Send>;
        let shell = StdFallbackShell::new();
        assert_eq!(shell.state(), RuntimeState::StdFallback);
        assert_eq!(shell.state().doctor_label(), "std-fallback");

        // 1. Clean scoped worker teardown + fulfilled and aborted obligations.
        let joined = Arc::new(AtomicUsize::new(0));
        let (values, receipt) = shell
            .run_region("kill-as-clean", |scope| {
                let ob_ok = scope.reserve_obligation("commit-ledger");
                let ob_abort = scope.reserve_obligation("rollback-staging");
                let j1 = Arc::clone(&joined);
                let j2 = Arc::clone(&joined);
                let tasks: Vec<WorkerTask<u32>> = vec![
                    Box::new(move |tok| {
                        tok.checkpoint()?;
                        j1.fetch_add(1, Ordering::SeqCst);
                        Ok(10)
                    }),
                    Box::new(move |tok| {
                        tok.checkpoint()?;
                        j2.fetch_add(1, Ordering::SeqCst);
                        Ok(20)
                    }),
                ];
                let out = scope.run_scoped_workers(tasks)?;
                ob_ok.fulfill();
                ob_abort.abort();
                Ok(out)
            })
            .unwrap();
        assert_eq!(values, vec![10, 20]);
        assert_eq!(joined.load(Ordering::SeqCst), 2, "all scoped threads must be joined before region exit");
        assert_eq!(receipt.obligations_reserved, 2);
        assert_eq!(receipt.obligations_fulfilled, 1);
        assert_eq!(receipt.obligations_aborted, 1);
        assert!(!receipt.cancelled);

        // 2. Cooperative cancellation propagates and refuses at checkpoint with exit 8.
        let cancel_shell = StdFallbackShell::new();
        cancel_shell.cancel_token().cancel();
        let cancel_err = cancel_shell
            .run_region("kill-as-cancelled", |scope| {
                scope.checkpoint()?;
                Ok(())
            })
            .unwrap_err();
        assert_eq!(cancel_err.exit, 8);
        assert!(cancel_err.detail.contains("cancelled"));

        // 3. Worker failure triggers cooperative cancellation of its region (joining every sibling cleanly)
        //    WITHOUT poisoning subsequent unrelated regions on the same StdFallbackShell.
        let sibling_shell = StdFallbackShell::new();
        let sibling_done = Arc::new(AtomicUsize::new(0));
        let sibling_done_ref = Arc::clone(&sibling_done);
        let region_cancelled = Arc::new(AtomicBool::new(false));
        let region_cancelled_ref = Arc::clone(&region_cancelled);
        let worker_err = sibling_shell
            .run_region("kill-as-worker-cancel", |scope| {
                let tasks: Vec<WorkerTask<()>> = vec![
                    Box::new(|_tok| Err(RuntimeError::checkpoint("worker-1 failed"))),
                    Box::new(move |_tok| {
                        sibling_done_ref.fetch_add(1, Ordering::SeqCst);
                        Ok(())
                    }),
                ];
                let res = scope.run_scoped_workers(tasks);
                region_cancelled_ref.store(scope.is_cancelled(), Ordering::SeqCst);
                res
            })
            .unwrap_err();
        assert_eq!(worker_err.exit, 8);
        assert!(region_cancelled.load(Ordering::SeqCst), "failing worker must cancel its own region");
        assert!(
            !sibling_shell.cancel_token().is_cancelled(),
            "region-local cancellation must not poison the parent StdFallbackShell"
        );
        assert_eq!(sibling_done.load(Ordering::SeqCst), 1, "sibling thread must be joined even on peer error");
        let (followup, _) = sibling_shell
            .run_region("kill-as-followup-clean", |scope| {
                scope.checkpoint()?;
                Ok(77_u32)
            })
            .expect("subsequent region on same shell must succeed");
        assert_eq!(followup, 77);

        // 3b. Multi-level cancellation tree (root -> child -> grandchild) propagates strictly downward.
        let root_tok = FallbackCancelToken::default();
        let child_tok = root_tok.child();
        let sibling_tok = root_tok.child();
        let grandchild_tok = child_tok.child();
        grandchild_tok.cancel();
        assert!(grandchild_tok.is_cancelled());
        assert!(!child_tok.is_cancelled(), "grandchild cancel must not cancel parent");
        assert!(!root_tok.is_cancelled(), "grandchild cancel must not cancel root");
        let deep_gc = sibling_tok.child();
        assert!(!deep_gc.is_cancelled());
        root_tok.cancel();
        assert!(sibling_tok.is_cancelled(), "root cancel must cancel child");
        assert!(deep_gc.is_cancelled(), "root cancel must propagate to grandchild");

        // 4. Leaked obligation refuses region close with exit 8.
        let leak_err = shell
            .run_region("kill-as-leak", |scope| {
                let _leaked = scope.reserve_obligation("unfulfilled-commitment");
                Ok(())
            })
            .unwrap_err();
        assert_eq!(leak_err.exit, 8);
        assert!(leak_err.detail.contains("leaked obligation"));

        // 5. Doctor fallback JSON explicitly prints runtime: "std-fallback" and withdraws asupersync claim.
        let report = DoctorProbeReport::std_fallback("INT-AS-001 failed after one fix cycle");
        assert_eq!(report.state, RuntimeState::StdFallback);
        assert!(report.cx_checkpoint_ok);
        let encoded = report.to_json().encode();
        assert!(encoded.contains("\"state\":\"StdFallback\""), "{encoded}");
        assert!(encoded.contains("\"runtime\":\"std-fallback\""), "{encoded}");
        assert!(encoded.contains("\"asupersync_claim_withdrawn\":true"), "{encoded}");
    }
}
