# AGENTS.md — FrankenConcrete Operating Rules

Read `README.md`, `planning/PLAN_SPINE.md`, `planning/STATE.md`, and the relevant crate `CONTRACT.md` before changing code.

## 1. Git, Branches, and Worktrees (Strict)

- **NEVER use `git worktree`** in this repository for any reason. All development happens directly in the canonical repository checkout (`/Users/jemanuel/projects/franken_concrete`).
- **Always work on `main`.** Do not create topic or feature branches.
- **Keep `main` and `master` mirrored** locally and on `origin`: after pushing `main`, update `master` to the same commit (`git branch -f master main && git push origin main master`).
- **Coexist safely with concurrent agents:** run `git status -s` before editing; never discard, revert, or clobber uncommitted changes belonging to another session. Stage explicit file paths when committing (`git add <paths>`) rather than `git add -A` if unrelated dirty files are present.
- **No GitHub Actions workflows:** `.github/workflows/` is forbidden by `ADR-SUB-13` (`INV-SUB-9`). Releases and verification run via local tooling and `dsr`.

## 2. Rust Toolchain, Dependencies, and RCH Offload

- **Toolchain:** Pinned stable Rust `1.95.0` (`rust-toolchain.toml`), edition `2024`. Workspace lints enforce `#![forbid(unsafe_code)]`, `missing_docs = "warn"`, and `clippy::all` with `-D warnings`.
- **Zero-dependency core:** `fconc-core` MUST keep `[dependencies]` empty. Prefer std-only implementations in `fconc-wire`, `fconc-ledger`, `fconc-verify`, and `fconc-sealer` as well.
- **Runtime & forbidden crates:** `fconc-runtime` targets `asupersync = "0.7.0"` with `default-features = false` (or formally fires `KILL-AS` per `registries/kills.toml` if stable 1.95.0 cannot build it). Never add `tokio`, `rayon`, `serde` (to core), or any `fa*` crate to `Cargo.lock` (`ADR-SUB-01`..`15`).
- **RCH remote builds:** Always let `rch` offload `cargo` commands; **never** bypass RCH (`RCH_CARGO_WRAPPER_BYPASS=1` is prohibited unless explicitly authorized) and never weaken worker disk-safety floors. Under shared fleet load, avoid `RCH-E330` and slot contention by serializing builds (`-j 1`) and reducing debug symbols:
  ```bash
  CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only \
    rch exec -- cargo test --locked --workspace -j 1
  ```
  Do not launch overlapping `cargo` invocations for `franken_concrete` (`active_project_exclusion=1`).

## 3. Core Engineering Invariants

- **Exact wire representation:** Exact integers (`Quantity`, money, counts, microsecond timestamps) serialize as canonical base-10 strings on JSON boundaries (never JSON numbers, which lose precision in IEEE-754 doubles). Duplicate JSON keys MUST refuse `FCONC-REF-175`.
- **Closed exit classes:** CLI binaries MUST NEVER exit with status `1`; use only the closed `FMT-ENV-1` exit classes (`0, 2, 3, 4, 8, 9, 10`).
- **Determinism:** Never embed wall-clock timestamps, `HashMap` iteration order, or unseeded randomness in canonical or persisted bytes.
- **Registry parity:** `registries/{atlas,verbs,flags,refusals,gates,kills,closure,action_classes,lifts,bridges,owner_decisions,sources}.toml` are the machine-checked source of truth. Run `python3 tools/gen_verbs.py --check` and `cargo run --locked -p xtask -- check-all` after changes.

## 4. Beads & Plan Synchronization

- Use `br` (`/Users/jemanuel/.local/bin/br`) for issue state transitions and `bv --robot-triage` / `bv --robot-insights` for graph analysis. **Never run bare interactive `bv`** (TUI hangs non-interactive shells).
- Beads are generated from `planning/plan_parts/` via `planning/tools/beads/{model,gen,own,check,load,sync}.py`. Keep `planning/tools/beads/check.py` green whenever plan parts or bead generators change, and flush state with `br sync --flush-only`.
- Mark beads `in_progress` when starting work (`br update <id> --status in_progress`). Only mark a bead `closed` when **every** requirement and acceptance criterion is implemented and verified by passing checks. If a bead is partially complete, keep it `in_progress` and record the exact remaining items in a bead comment.

## 5. Ship Real Capability — No Process Porn or Ceremony

- **Product over paperwork:** Prioritize real running capabilities (strict wire decoding, runtime integration, offline verification, isolated sealer, ledger scoring/replay, rights enforcement) over doc scaffolding, refusal-code farming, or hollow test wrappers.
- **Kill-switch honesty:** Never claim a kill switch did not fire while shipping its fallback. If a kill switch's premise is unbuilt or fails, fire it honestly in `registries/kills.toml` and quarantine the affected claims.
- **Verification honesty:** Never weaken assertions to force green tests, never substitute mocks for live behavior while calling it end-to-end proof, never claim a command passed unless you ran it after the final edit, and never present author self-checks as independent review.
