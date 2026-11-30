# fconc-core CONTRACT (M0 slice: BD-090)

Plan §31.4 lists `fconc-core` as crate 1: the shared types every crate may name. This contract covers only what
exists today: `blake3`, `det::ToolchainPin`, `gaterec` and `refusal`. `ConcreteTime`, integer masses, `Money`, `KernelCtl`,
`receipt`, `units` and `ids` are later beads (BD-005 onward) and are not claimed here.

The crate has no third-party dependency (ADR-PROG-13, ADR-SUB-12) and forbids `unsafe`. It builds on stable Rust
1.95.0 (`rust-toolchain.toml`; plan P-5).

## Inputs

- `blake3`: bytes.
- `det::ToolchainPin::current()`: nothing at run time. `build.rs` reads `$RUSTC -vV` and `$TARGET` at build time.
- `gaterec::GateRun`: a gate id, a leg, a command line and a toolchain pin; then inputs (bytes, or a digest, with a
  capture time in microseconds since the Unix epoch), seeds (`u64`), steps, arithmetic text, and one verdict.
- `gaterec::GateRecord::from_run_log` and `gaterec::verify`: run-log bytes, and record bytes.
- `gaterec::harness`: a directory, a `GateSpec`, and one closure per case.
- `refusal`: nothing at run time. The file is generated from `registries/refusals.toml` by `xtask gen-refusals`.

## Outputs

- `blake3`: a 32-byte `ContentHash` (plain BLAKE3).
- A run log (FMT-GATEREC-1): JSON lines, one event per step, each line canonical and numbered by `seq`:
  `start`, then any of `input`, `seed`, `step`, `arith`, then exactly one `verdict`.
- A gate record (FMT-GATEREC-1, version 1): one canonical JSON object and a newline. It holds the gate and leg, the
  verdict (`Pass`, `Fail`, `InsufficientEvidence{design}`, `NotRun{reason}`), the command line, input digests with
  capture times, seeds, the toolchain pin, the arithmetic, and the run log's BLAKE3, byte length and event count.
- The harness writes `<gate>__<leg>__<case>.runlog.jsonl` and `<gate>__<leg>__<case>.gaterec.json`, and a summary
  log with one line per case (gate, leg, case, verdict, record and log digests, command, inputs, seeds, last step).
- `refusal::RefusalCode`: one variant per active code (419 today). Each has `number`, `name`, `exit`,
  `effect_state`, `fix_cmd`, `fix_hint` and `section`. The type also provides `from_number`, `ALL`, and `Display`
  as `FCONC-REF-nnn`. `refusal::EffectState` gives the three effect states with their wire names, and
  `refusal::RETIRED` lists the six retired codes.

## Invariants

1. **A record is a function of its run log.** `GateRun::finish` derives the record with `GateRecord::from_run_log`,
   the same function a checker calls. `verify(record, log)` holds exactly when `record` equals
   `from_run_log(log).encode()` byte for byte (FX-GATEREC-01).
2. **One spelling.** Every log line and every record is the canonical encoding of its value; a reader refuses any
   other spelling (whitespace, escapes, key order, upper-case hex).
3. **No wall clock in persisted bytes** (INV-LEDGER-4). Capture times are data supplied by the caller. The same
   run writes the same bytes (tested).
4. **Integers only.** Persisted numbers are integers; arithmetic travels as text.
5. **The harness writes before it judges.** `run_pair` writes both cases' files, reads them back from disk and
   verifies them before it checks that the positive case passed and the negative case failed.
6. **The toolchain pin is what compiled the crate,** read from `rustc -vV`, never typed in.
7. **BLAKE3 is the lifted upstream code** (`registries/lifts.toml`), checked against `b3sum 1.8.7` on 22 official
   test-vector lengths, one-shot and incremental.
8. **The refusal enum is the registry.** `refusal.rs` is generated and never edited by hand. `xtask
   check-refusals` (GATE-REF-01, registry leg) fails when its bytes differ from a fresh generation. Exit 9 occurs
   exactly for `EffectUnknown`, and today only 240 is `PartialRecoverable` (tested).

## Refusals

`GateRecError`, each naming the run-log line or the record:

- `NotUtf8`; `Json` (outside the subset: floats, exponents, leading zeros, duplicate keys, lone surrogates, raw
  control characters, nesting over 64); `NonCanonical`.
- `Invalid`: empty log; no final newline; empty line; out-of-order `seq`; first event not `start`; second `start`;
  event after the verdict; no verdict; unknown event or field; malformed gate id; empty leg, command, name, design
  or reason; repeated input, seed or arithmetic name; digest not 64 lower-case hex digits; value out of range.
- `LogDigestMismatch`: the record names a different log.
- `RecordMismatch`: the record names this log but differs from the recomputed record; reports the first byte.

`HarnessError`: `Io`, `Record` (with gate, case and last step), `UnexpectedVerdict` (gate, case, expected, got, last
step), `BadCaseName`.

`refusal` defines every `FCONC-REF` code. This crate emits none of them yet.

## What it does not claim

- **Tamper evidence for a pair rewritten together.** Someone who edits a log and recomputes its record gets a
  self-consistent pair. Detection then rests on a digest held elsewhere: the summary log's `record_blake3`, and
  later the ledger anchor (ADR-LEDGER-05). The FX-GATEREC-01 test shows both halves.
- **That a gate's verdict is right.** The record proves what a run logged, not that the gate's pass rule is sound.
  Each gate's own tests carry that.
- **Kill semantics.** A `Fail` is terminal only through the kill that reads it (plan §36.2 rule 8); kills and the
  `gates.toml` registry are BD-060.
- **Signing.** Records are not signed. Release signing is DSR's Minisign contract (ADR-SUB-13).
- **Keyed BLAKE3, KDF or XOF output.** Only plain hashing and the upstream's derive-domain mode are lifted.
- **A complete refusal register.** 37 active codes have no name yet. Their variants are named `CodeNNN`, and
  `name()` returns `""` for them. 76 have neither `fix_cmd` nor `fix_hint`, so both accessors return `None`.
  GATE-REF-01's registry leg fails until the registry is completed. Each code's exit and effect state are as
  plan App. I.2 states them; this crate does not check that they are right. The refusal envelope (FMT-ENV-1) and
  robot docs are BD-013.
- **Bitwise identity across targets.** Records carry the target triple, so the same gate built for two targets
  writes two different records. The format itself is target-independent (no floats; tested on the golden bytes).
