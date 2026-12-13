# fconc-runtime CONTRACT (M0 shell runtime on asupersync =0.7.0)

`fconc-runtime` is the sole shell crate permitted to depend on `asupersync` at M0 (`ADR-PROG-13`,
`ADR-SUB-01..06`, `INV-SUB-2/3/4`, `INT-AS-001`). It confines `asupersync::Cx`, region construction,
and budget enforcement inside the shell layer so every core crate remains 100% std-only and `Cx`-free.

## Inputs

- Exact pinned crates.io `asupersync = "=0.7.0"` with `default-features = false` and tag-verified
  features `["runtime-core", "native-runtime", "process"]` (zero banned features: `slim-runtime-profile`,
  `sqlite`, `kafka`, and `nightly-outcome-try` are all off).
- Bounded poll and cost budgets (`u32` poll quota, `u64` cost quota in simulated microseconds) for
  diagnostic probes and shell-driven work closures.

## Outputs

- `DoctorProbeReport`: pure std/domain diagnostic record produced by `doctor_probe()` through a real,
  reached non-test `asupersync::runtime::Runtime` + `asupersync::Cx` checkpoint call site (`ADR-SUB-06`,
  `INT-AS-001`), never exposing `asupersync::Cx` across crate or wire boundaries.
- `RuntimeShell`: single-threaded current-thread runtime wrapper offering budgeted, checkpointed execution
  via `CancelGate` (`INV-SUB-4`).
- `RuntimeState::{Integrated, StdFallback}` and `StdFallbackShell` (`KILL-AS` fallback, plan P5A §30.11):
  std-only structured region, cooperative cancellation (`FallbackCancelToken`), orderly `std::thread::scope`
  teardown, linear obligation-leak accounting (`FallbackObligation`, refusing exit `8` on leak), and
  `DoctorProbeReport::std_fallback` printing `runtime: "std-fallback"` with `asupersync_claim_withdrawn: true`.

## Invariants

- **INV-SUB-2**: exactly one `asupersync` package identity (`=0.7.0`, crates.io registry source) per
  closure per target.
- **INV-SUB-3**: only `fconc-runtime` (and `fconc-projection` at M1) names `asupersync`; `fconc doctor`
  reaches a real non-test `asupersync::Cx` call site (`fconc_runtime::doctor_probe`).
- **INV-SUB-4**: `asupersync::Cx` never appears in any `fconc-core`, `fconc-wire`, `fconc-ledger`,
  `fconc-verify`, or `fconc-sealer` signature or wire schema.
- **Determinism**: `DoctorProbeReport` emits only deterministic capability, version, quota, and
  checkpoint status fields (no wall-clock timestamps or unseeded random identifiers).
- **Fallback cancellation**: cancellation propagates through the full ancestor chain, including
  descendants created before or after cancellation. Child cancellation never cancels an ancestor
  or a sibling region. Intermediate handle drops do not break propagation.
- **Fallback teardown**: a worker returning an error or unwinding after a panic cancels its region
  from that worker, before the coordinator waits for its join handle. Every spawned worker is
  joined before the region returns, independent of which worker failed. Successful results retain
  input order. Cancellation is cooperative; a worker that never checks its token cannot be
  preempted, and a process-aborting panic cannot run cleanup.

## Refusals

Runtime initialization or checkpoint cancellation returns `RuntimeError` mapped to closed exit classes
(`5` for foundation runtime I/O initialization failure, `4` when reported through `fconc doctor` degraded
posture, `8` for structural invariant breaches). No exit `1` is emitted.

## What it does not claim

- Full M1/M2 multi-region `fconcd` daemon supervision, `fsqlite` projection regions, `fa`/`fsim`
  subprocess orchestration, or `frankenlab` DPOR traces (`ADR-SUB-05`, `GATE-LAB-01`).
- OS-user sealer separation (owned by `fconc-sealer`, `GATE-SEAL-01`).
- Operational dispatch or Real-world authority.
