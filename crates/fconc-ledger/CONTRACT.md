# fconc-ledger

## Inputs

An externally allocated nonzero cell namespace, a current writer token, an author identity, a world, a segment identity and event bytes. A verifier takes an independently held checkpoint, the ordered encoded rows and content-addressed objects. Principal fields and segment definitions are supplied as 32-byte identity references.

## Outputs

Append returns a checkpoint containing the cell, sequence, final entry digest and MMR root. Replay produces an index of sequence numbers and body references grouped by world and segment. Run `cargo run --example journal_replay -p fconc-ledger` for an append/export/replay and corruption example.

## Invariants

- The in-memory journal exposes one exclusive mutation path. Writer rotation fences earlier generations. Failure to match the writer occurs before content publication.
- A leaf object encodes byte 0 followed by payload. An interior encodes byte 1 followed by 1–16 ordered 32-byte child references. Leaves are 4 MiB except the final leaf. Empty content has a single empty leaf. Levels group from the left until one root remains. The claimed length determines the exact subtree shape.
- Object keys use BLAKE3 derive-key context `org.frankenconcrete.cas.object.v1` over the encoded object. Insertion and import verify addresses, and stored objects are immutable. Verification visits duplicate subtrees once per shape.
- Journal encoding starts with four ASCII bytes FCLJ and version byte 1, then sequence (u64), cell (u64), epoch (u32), author tag and references, segment, world tag, body root, body length (u64) and previous row digest. Integers are little-endian. Principal tags are human 0, agent 1, service 2 and sealer 3. Agents carry three references, model, version and desk, in order. Other authors carry one reference. World tags are Sim 0, Replay 1, Shadow 2 and Real 3. A decoder consumes the whole entry.
- The first entry has sequence one and a zero previous digest. Entry hashes use context `org.frankenconcrete.journal.entry.v1`. MMR parents hash the ordered left and right digests under `org.frankenconcrete.mmr.parent.v1`. A frontier hashes the u64 entry count followed by occupied peaks from highest to lowest, under `org.frankenconcrete.mmr.frontier.v1`.
- Replay checks contiguity, epoch monotonicity, cell identity, all reachable body trees and the trusted checkpoint before returning a projection.

## Refusals

A malformed object, unreachable body, broken chain or checkpoint mismatch returns DigestMismatch (222, exit 8). A stale writer or exhausted epoch returns WriterFenced (224, exit 6).

## What it does not claim

This in-memory BD-008 slice relies on the caller to allocate distinct cell namespaces and authenticate principals. It provides neither durable writer leases nor crash recovery, external witnessing, execution permissions, independent certificate replay or a completed milestone gate. Its index identifies committed bodies; interpreting their domain semantics belongs to the consumer.

## Replay a public forecast tape

Run `cargo run --locked -p fconc-ledger --example replay_preledger -- TAPE EXPECTED_SHA256`. Supply a SHA-256
retained independently of the tape under examination. Python 3.11 or newer and the corresponding archived input snapshot are
required. Replay selects the verifier from the registrations for MIS origins and destinations (01/02), BLS PPI (03),
Census C30 (04), StatCan (07) and MSHA mill hours (08). The verifier reproduces complete forecast batches from
the captured inputs and checks the expected tape digest before
streaming exact canonical JSON lines to the journal. Each line retains its registration hash, information cutoff,
source snapshot and status at recording. External timestamp tokens live in witness sidecars. Replay partitions by lane, series and protocol, rebuilds the index, and
compares each recovered body to the original bytes in sequence. The JSON report contains the tape digest,
journal head, MMR root and counts. This is an in-memory replay with zero contribution to forecast skill.

## Exact forecast scores (BD-058 slice)

The `forecast_registry` module accepts a complete immutable numeric forecast and one observed outcome.
It computes checked reduced-rational weighted quantile scores, Winkler interval scores, conventional WIS,
binary Brier, and summed categorical Brier. Scalar scores retain the target's units; Brier is dimensionless.
A caller must separately bind measurand, units, support, source, vintage, registration and witness.

Quantile levels are strictly increasing in (0,1), values cannot cross, and weights are nonnegative with at least
one positive weight. Weights are never normalized. WIS uses a median and nested central intervals with explicit,
increasing alpha values; its divisor is K + 0.5. Probabilities lie in [0,1], and a categorical distribution sums
to exactly one. Binary Brier uses the [0,1] convention; categorical Brier sums over all categories and uses [0,2].
Invalid specifications refuse ImproperScore (244, exit 3); unrepresentable arithmetic refuses QuantityOverflow
(172, exit 3). No score is clipped or silently reweighted.

Known-answer and property tests cover boundary probabilities, full distributions, WIS/quantile equivalence,
translation and scale, and Brier propriety over the registered 1,326-point probability grid. This arithmetic
does not authenticate outcomes, count skill, implement registration or resolution, or provide log score, CRPS,
calibration or inference. BD-058 and GATE-SCORE-01 remain open.

## Publish and restore an immutable checkpoint

`archive::publish(directory, &journal)` stores a snapshot of one cell's prefix in an existing local directory.
The caller retains the returned checkpoint independently. Opening the archive requires all four fields of that
checkpoint (cell, sequence, journal head and MMR root). The directory must support atomic same-filesystem hard
links and directory fsync. After publishing a verified tape, a second process can recover its exact JSONL:

```sh
cargo run --locked -p fconc-ledger --example replay_preledger -- TAPE EXPECTED_SHA256 --publish DIR
cargo run --locked -p fconc-ledger --example replay_preledger -- --restore DIR ROWS JOURNAL_HEAD MMR_ROOT > recovered.jsonl
```

The forecast example uses cell 1. Its publish report supplies the three restore arguments. Restore needs only
the checkpoint and archive, and emits bodies in original journal order. It rebuilds and checks the entire index
before output. Journal service identity and Replay world are checked for all rows.

The FCLA v1 file starts with `FCLA` and version byte 1, cell and sequence as little-endian u64, then the two
32-byte digests (head, MMR root). Exactly `sequence` journal row frames follow. Reachable CAS object frames
follow in depth-first, left-to-right, first-reference order from those rows; every distinct address occurs once.
Each frame starts with a little-endian u32 byte length. The reader checks the header, each frame and implied
object address, all reachable trees, the chain, the MMR and EOF. Malformed and truncated published files refuse
with DigestMismatch (222, exit 8). An absent published name is a file-not-found error.

The writer flushes and syncs the complete private staging file before linking the immutable checkpoint name,
then syncs the containing directory. Readers open only the exact checkpoint name. A crash before linking can
leave a private staging file. A crash between link and directory sync can leave either outcome; every visible
checkpoint is complete. A retry verifies an existing destination and syncs the directory before acknowledging
success. Older published prefixes remain independently readable. This operation archives a sealed in-memory
prefix. Live append leases, head selection, staged-file recovery, signing and outbox reconciliation remain open.
