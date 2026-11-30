# xtask CONTRACT

Dev-layer governance checks (plan §31.5). No production crate depends on `xtask` (ADR-ATLAS-01); the atlas lists
it under `dev`, and GATE-SCOPE-01 does not count it. Built so far: `check-scope` (both legs), `check-contracts`,
`check-layers`, `check-modules` and `check-all`. The other §31.5 checks (`gen-*`, `check-lifts`, `check-atlas-dag`
and the rest) are not built and are not claimed.

## Inputs

- `registries/atlas.toml` (FMT-ATLAS-1): `current_milestone`, then one `[[crate]]` row per crate with `name`,
  `layer` (`core`, `shell`, `ingest`, `dev`), `milestone`, `deps` (workspace crates it may depend on, `M1:x` for an
  edge that opens at M1) and `external` (third-party crates it may depend on); and one `[[module]]` row per module
  that will leave its crate (`crate`, `module`, `future`, `milestone`; spine §S8's arrows).
- `registries/gates.toml` (FMT-GATE-1): one `[[gate]]` row per leg. `from`, `until` and `commands` choose the leg in
  force at `current_milestone`; its `leg` names the record.
- `registries/refusals.toml`: one `[[refusal]]` row per code, with `code` and the emitting `crate`.
- The workspace, from `cargo metadata --format-version 1 --no-deps --offline`.
- From M2 on, for the after-M1 leg: `git log` of the 14 days up to the HEAD commit's committer time.
- Each crate's `CONTRACT.md`, `build.rs` and `src/**/*.rs`.

The registries are read by a strict TOML subset (`xtask::toml`): basic strings, integers, booleans, one-line
string arrays, `[[array]]` tables and comments. Anything else is refused with its line number.

## Outputs

- One gate record and run log per check (FMT-GATEREC-1, through `fconc-core::gaterec::harness`), in
  `target/gate-records/` or `--records DIR`, as case `check-scope`, `check-contracts`, `check-layers` or
  `check-modules` of the leg in force. Every file read is an input with its BLAKE3; repository files carry capture time
  0, since their digest identifies them (INV-LEDGER-4).
- One stderr line per violation, `FCONC-REF-nnn Name (exit n): detail`; the arithmetic and verdict on stdout.
- Exit status (plan App. H.7; never 1): the largest exit class among the violations, so 0 clean, 4 a warning,
  8 a failure; 2 on bad usage; 5 when a registry, manifest, `cargo metadata` or `git` cannot be read.
- Verdict: `Fail` when any violation is above the warning class, else `Pass`. A WIP alarm (exit 4) warns and
  never fails (§31.8).

## Invariants

1. **The atlas is the allowlist.** A workspace crate without an atlas row is refused, whatever the count.
2. **Through M1, main = core + shell ≤ 12 and ingest ≤ 2** (spine §S8; ADJ R-07). Dev crates are not counted. An
   atlas row for a crate from M2 on is refused through M1.
3. **After M1, at most 8 main crates have commits in the 14 days up to HEAD.** The window is
   (HEAD − 14 days, HEAD], measured from HEAD's committer time, so the record depends on the repository, not on
   the wall clock. A breach warns with 533.
4. **Every normal and build edge is listed** in the atlas row of the crate that has it, open at the current
   milestone: workspace edges in `deps`, third-party edges in `external`. Dev-dependencies are exempt.
5. **No file that stays in a crate uses a module that will leave it** (ADR-ATLAS-02): no `crate::m`, no
   `crate::{…, m, …}`, no `self::m` or `super::m` from a top-level file, and no `m::` path in the crate root other
   than its `mod m;`. After the split the new crate depends on its host, so the host cannot depend back.
6. **Every crate has the five `##` headings:** Inputs, Outputs, Invariants, Refusals, What it does not claim
   (ADR-ATLAS-05; matched without regard to case).
7. **Every `FCONC-REF-nnn` code in a crate's source has a refusals row naming that crate.**
8. **The record is written whatever the verdict,** and each check is a pure function of what it read.

## Refusals

- **FCONC-REF-530 CrateCapExceeded (exit 8):** a crate outside the atlas, a post-M1 crate through M1, more than
  12 main or 2 ingest crates.
- **FCONC-REF-531 ContractIncomplete (exit 8):** a crate with no `CONTRACT.md`, a missing heading, a refusal code
  with no row, or a row naming another crate.
- **FCONC-REF-532 LayerViolation (exit 8):** a dependency edge the atlas does not allow at the current milestone,
  or a use of a module that will leave its crate from code that stays.
- **FCONC-REF-533 WipAlarm (exit 4):** after M1, more than 8 main crates changed in the 14 days up to HEAD.

## What it does not claim

- **Generated registries.** `registries/refusals.toml` and `registries/gates.toml` are hand-written. `gen-refusals`,
  `gen-verbs`, `gen-flags` and `gen-closure-table`, which generate them from the plan's registers, are not built;
  they are GATE-REF-01's and BD-004's remaining work.
- **The module scan is textual.** It reads paths, not resolved names: a `use` through a re-export or a macro is
  not seen, and a comment naming `crate::m` counts. Modules under `src/` only; `super::super::m` is not followed.
- **The WIP leg has not run on this repository's history.** It is not in force until M2; its tests use synthetic
  commits and a git repository built with fixed commit times.
- **Closure review.** `external` says which third-party crates may be named. Whether their transitive closure is
  admitted is ADR-SUB-12's `registries/closure.toml`.
- **Refusal semantics.** The refusal check finds code strings in source; it does not prove a code is emitted
  where its row says. GATE-REF-01 owns registry, enum, docs and exit agreement.
