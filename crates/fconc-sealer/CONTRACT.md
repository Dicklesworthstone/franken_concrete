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
- The IPC socket's immediate parent must be a real, non-symlink directory with no
  other-user mode bits (`mode & 0o007 == 0`). Start the daemon with a private
  `0700` directory or a trusted `0770` group directory, **not** directly under
  `/tmp` or another world-searchable directory. After bind the socket is set
  to `0660`; provisioning the directory group controls which peer users can
  connect. Failure to inspect the directory or restrict the socket is a
  fail-closed exit `8`. This is local filesystem access control, **not** peer
  authentication or proof of separate-OS-user isolation.
- Any query for hidden seeds, members, packs, exposure states, or valuations refuses `FCONC-REF-601` (exit 7).
- Confirmation requires proven OS-user separation; absent separation refuses `FCONC-REF-618` (exit 7).
- Request-key reuse with a changed digest refuses `FCONC-REF-625` (exit 6); identical retries are idempotent.
- Missing commit, unknown/consumed/expired/cross-campaign quotes refuse `FCONC-REF-627` (exit 6).
- New admissions require a simulated instant inside the inclusive quote interval. Identical retries recover the original receipt even after expiry.
- Transcript payloads hash ordered JSON fields, including quote issue time and cost, the admission instant and confirmation flag, and the final charged cost. Heads from the earlier in-memory payload encoding differ.
- Transcript head rollback refuses `FCONC-REF-222` (exit 8).
- Pin movement during an open confirmation campaign refuses `FCONC-REF-519` (exit 6); finalized receipts carry
  the six-digest `INV-SUB-5` pin binding (`core_digest`, `spec_digest`, `artifact_digest`, `seed_commitment`,
  `closure_digest`, `numeric_profile_digest`) without exposing the raw cluster seed.

## Restarting the private service

The standalone `serve` command owns one durable journal at `SECRET_DIR/journal-v1`.
It takes the journal's exclusive writer lock before serving. Each accepted state
change commits one CAS body before the socket response is written. A status
request, a refusal, or an idempotent retry appends no row. After a restart,
admission and finalization retries return the original receipts, quote numbers
continue, and previously consumed quotes stay consumed.

Each private FCSJ v1 body contains five header bytes (`FCSJ` and version 1),
the 32-byte resulting transcript root, the 32-byte BLAKE3 digest of the canonical
response, and the validated request JSON with sorted object keys. Journal author
and stream references bind the configured key, horizon charge and separation
setting. Opening checks every committed row through the same service dispatcher.
The operation must advance the transcript exactly once and reproduce both digests.
The store stays under the private directory. The public socket does not export its rows.

An uncertain write withholds the receipt and disables the live service (240).
Stop the process, inspect the committed checkpoint with the durable-ledger tools,
recover interrupted publication if necessary, then reopen and retry with the
same admission or finalization key. A wrong key/configuration or inconsistent
nonempty history refuses 222. The service starts a fresh history when this
directory has no journal. Detecting removal or rollback of an entire valid store
requires an independently retained checkpoint. Earlier in-memory sessions have
no durable history to import. The current server takes its separation setting
from the operator. The journal does not authenticate peer OS accounts. An IPC
accept failure stops serving rather than silently skipping a failed listener;
individual client write failures are logged without repeating an already
committed request.

## Refusals

Owns `FCONC-REF-519` (`PinMoveInCampaign`), `FCONC-REF-601` (`SealedTruthOutsideSealer`),
`FCONC-REF-618` (`SealerSeparationAbsent`), `FCONC-REF-625` (`RequestKeyDigestChanged`), and `FCONC-REF-627`
(`ScoredBeforeCommit`); forwards `FCONC-REF-172` and `FCONC-REF-175` from `fconc-core` and `FCONC-REF-222` from
`fconc-ledger`.

## What it does not claim

M1+ quality/RMX worlds (`FX-NONINT-01`), `VoiLedger` privacy-budget differential queries, or OS-level user
account provisioning (the host operator provisions the dedicated OS user; the sealer verifies isolation and
refuses confirmation when separation is absent).
