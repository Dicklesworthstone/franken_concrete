# fconc-verify CONTRACT (`M0:IV`)

Independent, zero-third-party-dependency offline verifier for FrankenConcrete ledgers, `FMT-GATEREC-1` gate
records and run logs, `FMT-ENV-1` wire envelopes, and DSR qualification/release receipts (`GATE-LEDGER-01`,
`GATE-REL-DSR-01` part (e), `GATE-PROV-01`).

## Inputs

- A local durable ledger store directory (`ledger` subcommand / `verify_ledger_store`).
- A `FMT-GATEREC-1` gate record JSON file paired with its JSON-lines run log (`gaterec` / `verify_gate_record`).
- A `FMT-ENV-1` envelope JSON file (`envelope` / `verify_envelope_bytes`).
- A qualification receipt JSON file, a release receipt JSON file, optional required-check list, and optional
  revocation list (`release` / `verify_release_binding`).

## Outputs

Structured verification results in canonical JSON; exit `0` on verified pass, `2` on usage error, `3` on
wire exact-integer / duplicate-key refusal (`175`), `5` on unreadable input I/O, `6` on unrecovered
interrupted ledger publication (`240`), `8` on verification / binding / revocation / missing-check failure
(`222`, `400`, `527`, `528`). Never exits `1`.

## Invariants

- Strictly read-only and offline: opens no network sockets and writes no bytes to any verified store.
- Zero external crates (`external = []` in `registries/atlas.toml`); std-only core crate.
- Qualification and release receipts must bind identical `source_commit`, `toolchain_hash`, `closure_digest`,
  and `numeric_profile_digest` (`FCONC-REF-528` on any mismatch).
- Every required foundational check must appear in the qualification receipt (`FCONC-REF-527` if missing).
- `AgentProvenance` (`FMT-PROV-1`) is verified structurally on receipts and is never read by any pass/fail,
  admission, or revocation decision (`ADR-SUB-10`, `GATE-PROV-01`).

## Refusals

Owns `FCONC-REF-526` (`WorkflowOrForeignRelease`), `FCONC-REF-527` (`RequiredCheckMissing`), and
`FCONC-REF-528` (`ReleaseBindingMismatch`); forwards `FCONC-REF-222` (`DigestMismatch`) from `fconc-ledger`.

## What it does not claim

Minisign cryptographic signature verification over external public keys (handled alongside `dsr release verify`
until signature primitives are admitted to the core closure), external TSA network checks, or M1+ solver/world
replay beyond `FMT-GATEREC-1` log recomputation.
