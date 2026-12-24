# fconc-verify CONTRACT (`M0:IV`)

Independent, zero-third-party-dependency offline verifier for FrankenConcrete ledgers, `FMT-GATEREC-1` gate
records and run logs, `FMT-ENV-1` wire envelopes, and DSR qualification/release receipts (`GATE-LEDGER-01`,
`GATE-REL-DSR-01` part (e), `GATE-PROV-01`).

## Inputs

- A local durable ledger store directory (`ledger PATH` / `ledger::verify_store`) or one backup file of a ledger
  (`backup FILE` / `ledger::verify_backup`), each with the checkpoint that the caller kept, if any.
- A dedicated durable conserved Sim store and its segment digest (`conserved` subcommand).
- A `FMT-GATEREC-1` gate record JSON file paired with its JSON-lines run log (`gaterec` / `verify_gate_record`).
- A `FMT-ENV-1` envelope JSON file (`envelope` / `verify_envelope_bytes`).
- A qualification receipt JSON file, a release receipt JSON file, the released file itself, an optional
  revocation list and optional extra gates (`release QUAL REL FILE [--revocations FILE] [EXTRA_GATE...]` /
  `verify_release_binding`).
- A Minisign public key, a `.minisig` file and the file it signs (`signature KEY SIGNATURE FILE` /
  `minisign::PublicKey::verify`).
- At build time, `registries/atlas.toml` (the current milestone) and `registries/gates.toml` (its gates).

## Outputs

Structured verification results in canonical JSON; exit `0` on verified pass, `2` on usage error, `3` on
wire exact-integer / duplicate-key refusal (`175`), `5` on unreadable input I/O, `6` on unrecovered
interrupted ledger publication (`240`) or while a writer has the ledger (`224`), `8` on verification / binding /
revocation / missing-check / wrong-checkpoint failure (`222`, `239`, `400`, `526`, `527`, `528`). Never exits `1`.

## Reading a ledger with other code

Run `fconc-verify ledger PATH [--checkpoint CELL SEQ LAST ROOT]` for a store, or `fconc-verify backup FILE` with the
same option for a file that `fconc ledger backup` made. `src/ledger.rs` is written from
[fconc-ledger's contract](../fconc-ledger/CONTRACT.md) and calls none of that crate's code: it takes BLAKE3 from
`fconc-core` and the type of a checkpoint from `fconc-ledger`. It links the rows, computes the MMR root from perfect
subtrees, checks every object under its own address and in the shape that its body's length gives, and rebuilds the
index. The report has the checkpoint, the number of objects, and the rows and body bytes of each world and segment.

Committed bytes that are missing or changed refuse 222. If those are whole and an interrupted append left something
beside them, the refusal is 240. A ledger that is whole but ends elsewhere than the given checkpoint refuses 239, and
without `--checkpoint` an older whole copy passes. A backup file under another name refuses 222, since a restore
looks for it by name. `conserved` and `economic` replay the domain rules with `fconc-ledger`'s own code.

## Offline conservation replay

Run `fconc-verify conserved PATH SEGMENT [--checkpoint CELL SEQ LAST ROOT]`. The
`conserved_journal` example reports all five identities. Supply an independently
retained checkpoint to detect a valid but unexpected prefix (239, exit 8).
The verifier takes a shared lock, checks the clean durable store, and replays
the opening chemistry and every transition from that same snapshot. A writer lock
conflict refuses 224. Mixed streams and malformed records refuse 222. A physical
balance violation retains its domain refusal (226), even if all journal hashes match.

The JSON report identifies the Sim world, segment, actual frontier, whether it
matched a supplied checkpoint, and the final molecular inventory in exact rational
moles for every compartment/species, including zero balances. The replay checks
supplied model records. The caller supplies the segment and checkpoint trust.

## Invariants

- Strictly read-only and offline: opens no network sockets and writes no bytes to any verified store.
- Zero external crates (`external = []` in `registries/atlas.toml`); std-only core crate.
- Qualification and release receipts must bind identical `source_commit`, `toolchain_hash`, `closure_digest`,
  and `numeric_profile_digest` (`FCONC-REF-528` on any mismatch).
- The released file's SHA-256 must be the release receipt's (`FCONC-REF-222` if not).
- Every gate with a leg in force at the current milestone must appear in the qualification receipt
  (`FCONC-REF-527` if one is missing). The command line can add gates and cannot remove any.
- A signature counts only as `minisign -S` makes it now: Ed25519 over the BLAKE2b-512 digest of the file, and over the
  trusted comment. The older kind, a second spelling of a signature and a key of small order are refused. The hash
  functions and the curve are written here, without another crate.
- `AgentProvenance` (`FMT-PROV-1`) is verified structurally on receipts and is never read by any pass/fail,
  admission, or revocation decision (`ADR-SUB-10`, `GATE-PROV-01`).

## Refusals

Owns `FCONC-REF-526` (`WorkflowOrForeignRelease`: a revoked file, or one that the named key has not signed), `FCONC-REF-527` (`RequiredCheckMissing`), and
`FCONC-REF-528` (`ReleaseBindingMismatch`); raises `FCONC-REF-222` (`DigestMismatch`) for a released file that is
not the one its receipt records. For a store or a backup it raises 222, `FCONC-REF-224` (`WriterFenced`),
`FCONC-REF-239` (`RestoreFrontierMismatch`) and `FCONC-REF-240` (`InterruptedPublishUnrecovered`) itself, as
`fconc-ledger` does. `conserved` and `economic` forward that crate's refusals.

## What it does not claim

Whose key a public key is: the caller names it, and `release` does not ask for a signature. No external TSA network
checks, and no M1+ solver/world replay beyond `FMT-GATEREC-1` log recomputation. A qualification receipt's `passed_gates` is the receipt's own
statement: `release` does not open the gate records behind it (`xtask check-head-green` and `check-rec-keep` do).

## Economic history verification

`fconc-verify economic PATH SEGMENT [--checkpoint CELL SEQ LAST ROOT]` independently loads a dedicated
supplied-Sim economic stream, verifies journal/CAS/MMR integrity and replays every domain transition.
It reports the retained monetary basis, exact quanta totals, exposure states and reconciliation residual.
An optional complete independent checkpoint must match exactly. A hash-valid journal containing invalid
economic transitions refuses. Inspection is read-only and cannot create, recover or advance an epoch.
Source identities, principals and checkpoint trust are caller supplied; verification does not confer
sealer truth or operational accounting authority.
