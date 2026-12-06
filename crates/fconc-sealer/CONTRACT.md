# fconc-sealer CONTRACT (`M0:AP`)

Standalone, std-only sealer engine and `UnixStream` IPC server (`ADR-GYM-02`, `INV-P1`, `INV-GYM-1`,
`BD-014`, `GATE-SEAL-01` M0 leg).

## Inputs

- Private 32-byte sealer secret held inside a `0700` secret directory owned by the sealer OS user.
- Newline-delimited strict JSON requests over a Unix domain socket (`status`, `commit`, `quote`, `admit`,
  `finalize`), bounded to 64 KiB per frame, with canonical decimal-string integers and no duplicate keys.

## Outputs

- Chained `FMT-TRANSCRIPT-1` transcript entries (`root_i = BLAKE3(root_{i-1} || "\0" || canonical_entry)`).
- Domain-separated cluster seeds derived strictly internally via `BLAKE3("fconc-sealer-hkdf-v1\0" || secret || ...)`
  and never exposed on any wire surface or `Debug` output.
- Idempotent admission and finalization receipts keyed by `(request_key, policy_digest)` with horizon-max
  costed deadlines (never wall-clock timing).

## Invariants

- Zero third-party dependencies (`external = []`); no `asupersync` (`P5A §30.6`).
- Secret directory permissions are enforced on Unix (`mode & 0o077 == 0`, else `FCONC-REF-601`).
- Any query for hidden seeds, members, packs, exposure states, or valuations refuses `FCONC-REF-601` (exit 7).
- Confirmation requires proven OS-user separation; absent separation refuses `FCONC-REF-618` (exit 7).
- Request-key reuse with a changed digest refuses `FCONC-REF-625` (exit 6); identical retries are idempotent.
- Missing commit, unknown/consumed/expired/cross-campaign quotes refuse `FCONC-REF-627` (exit 6).
- New admissions require a simulated instant inside the inclusive quote interval. Identical retries recover the original receipt even after expiry.
- Transcript payloads hash ordered JSON fields, including quote issue time and cost, the admission instant and confirmation flag, and the final charged cost. Heads from the earlier in-memory payload encoding differ.
- Transcript head rollback refuses `FCONC-REF-222` (exit 8).

## Refusals

Owns `FCONC-REF-601` (`SealedTruthOutsideSealer`), `FCONC-REF-618` (`SealerSeparationAbsent`),
`FCONC-REF-625` (`RequestKeyDigestChanged`), and `FCONC-REF-627` (`ScoredBeforeCommit`); forwards
`FCONC-REF-172` and `FCONC-REF-175` from `fconc-core` and `FCONC-REF-222` from `fconc-ledger`.

## What it does not claim

M1+ quality/RMX worlds (`FX-NONINT-01`), `VoiLedger` privacy-budget differential queries, or OS-level user
account provisioning (the host operator provisions the dedicated OS user; the sealer verifies isolation and
refuses confirmation when separation is absent).
