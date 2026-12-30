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

These BD-008/BD-057 slices rely on the caller to allocate distinct cell namespaces and authenticate principals.
The durable backend provides local filesystem writer exclusion and crash-interruption recovery as described below.
It does not provide distributed leases, external witnessing, execution permissions, signed certificates,
outbox delivery or a completed milestone gate. The generic journal's index identifies opaque committed bodies;
the optional conservation adapter below supplies domain checks for its own canonical Sim records.

## Durable local cells (BD-057 storage slice)

`durable::DurableJournal::create(path, cell)` initializes a new directory whose parent already exists; an existing
path is refused without modification. Initialization must finish before use. A failed initialization is retained
for inspection and is not automatically repaired. `open(path)` verifies the committed prefix, refuses interrupted
state, and durably advances the writer epoch even if no entry has yet been appended. The permanent `writer.lock`
file stays locked until the handle is dropped; it is never replaced or unlinked. This is a cooperative local
filesystem protocol, using file locks, atomic same-filesystem renames and directory `sync_all`; network and
uncooperative writers are outside its contract. The filesystem must implement those durability primitives.

The original CAS and journal-row bytes remain unchanged. The `journal` file frames each canonical row with a
four-byte little-endian length; only 163- and 227-byte rows are admitted. A 129-byte `HEAD` contains `FCLH` and
version 1, cell (u64), sequence (u64), last-entry digest, MMR root, committed journal length (u64), writer epoch
(u32), and a 32-byte BLAKE3 checksum under `org.frankenconcrete.durable.head.v1`. Only the prefix selected by this
checked head is visible. Reads validate all committed rows and reachable bodies before classifying interruptions.

Append prepares the body without advancing the visible in-memory journal. It writes and flushes a pending marker,
stages and flushes new objects, renames each child before its parent and the body root last, flushes both changed
directories, appends and flushes the framed row, then writes and flushes `HEAD.next`, renames it to `HEAD` and flushes the cell
directory. The pending marker is removed and its directory flushed before success is acknowledged. Existing CAS
objects are verified before deduplication. A failed publication poisons the handle: the committed head may already
have advanced, so callers must recover and inspect it before retrying. Stale tokens refuse before any allocation
or filesystem mutation. Live append does not copy or replay the historical journal.

`verify(path)` is read-only and returns the verified checkpoint. `restore_verify(path, expected)` additionally
requires an independently retained exact cell/sequence/last/MMR checkpoint, detecting a valid but rolled-back
snapshot. It verifies storage bytes, not domain certificates or a newer external book. `recovery_plan(path)` is
read-only and lists the verified checkpoint, committed length, suffix length and relative uncommitted filenames.
`recover(path, expected)` acquires the exclusive lock and rechecks that checkpoint before any cleanup. It never
promotes a valid-looking suffix or rolls back a committed new head.

Recovery copies uncommitted files and the exact journal suffix into `orphans/<receipt-digest>/`, flushes each copy,
then writes and flushes the `FCLR` version-1 receipt and archive directories. The receipt binds the complete head
and each source name, offset, length and content digest. Only after this evidence is durable may recovery truncate
the suffix and remove originals. Interrupted recovery can be retried; earlier receipts remain intact. A clean
recovery is a no-op. Unreferenced torn objects are interruption evidence; missing or damaged committed objects
remain corruption and cannot be repaired by quarantine.

Refusals are DigestMismatch (222, exit 8), WriterFenced (224, exit 6), RestoreFrontierMismatch (239, exit 8) and
InterruptedPublishUnrecovered (240, exit 6, PartialRecoverable). Foundation I/O before publication has exit 5;
an interrupted publication or cleanup reports 240 and requires inspection before retry. OS write permission
errors are not relabelled corruption.

Run `cargo run --locked -p fconc-ledger --example durable_journal -- NEW_DIRECTORY` for two synthetic events,
close/reopen and checkpoint verification. Focused tests cover canonical known answers, independent restoration,
body corruption, torn/complete uncommitted tails, writer fencing, process exclusion and injected publication and
recovery boundaries.

`DurableJournal::append_with` and `durable::recover_with` do the same as `append` and `recover`, and call back after
each step. The steps are the public enums `Boundary` and `RecoveryBoundary`. They exist for tests: an error returned
there interrupts the operation like a failing disk. `xtask check-crash` stops and kills a writer after each step, and
works out which states a power failure may leave there. Its model lets each unflushed name and content be there or not,
independently. By that model these flushes are needed, and no others:
- in an append: the new objects, the names in `objects`, the journal, `HEAD.next`, and the names in the cell's folder;
- in a recovery: each copy, the receipt, and the names in the archive and in `orphans`.

No real power cut has been tested, and a disk that reports a flush it did not make is outside the model. Cross-ISA
certificate replay and outbox requirements are not covered. BD-057 and GATE-CRASH-01 remain open.

## Anchors (ADR-LEDGER-05)

`anchor::Anchor` is a checkpoint as one line of canonical JSON, `{"cell":…,"last":…,"root":…,
"schema":"ledger-anchor/1","seq":…}`, all values as text. A timestamp authority signs the line's SHA-256; the nonce of
the request is the first eight bytes, without the last bit, of SHA-256 over `fconc ledger anchor`, a zero byte and
that digest. `tools/week1/anchor_example.py` makes the same bytes from this description.

- **`Anchor::read`** takes only the text that `Anchor::of` writes, with at most one newline after it, since the
  signature is over the bytes, and none without entries, which would hold for every cell. A key twice refuses 175.
- **`Anchor::signed`** gives the authority's time, checked as for forecasts (`witness`): pinned DigiCert root,
  certificates valid at that time, this digest, this nonce.
- **`held`** checks the whole store under a shared lock and compares the checkpoint of its first `seq` entries with
  the anchor's. All four parts must be equal; otherwise 239. Later entries do not matter.
- **`age`** refuses 225 if the anchor is older than the days that the caller allows. `CADENCE_DAYS`, 31, is the
  registered cadence, and `fconc ledger anchor` holds to it where the user gives a time and no number of days.
- **Not claimed:** that the entries are true, that no other ledger was kept, or that a certificate was not revoked.
  Whoever writes the store again can get a new anchor, but only with a later time. Nothing here sends a request or
  keeps an anchor.

## Replay a public forecast tape

Run `cargo run --locked -p fconc-ledger --example replay_preledger -- TAPE EXPECTED_SHA256`. Supply a SHA-256
retained independently of the tape under examination. Python 3.11 or newer and the corresponding archived input snapshot are
required. Replay selects the verifier from the registrations for MIS origins and destinations (01/02), BLS PPI (03),
Census C30 (04), StatCan (07) and MSHA mill hours (08). The verifier reproduces complete forecast batches from
the captured inputs and checks the expected tape digest before
streaming exact canonical JSON lines to the journal. Each line retains its registration hash, information cutoff,
source snapshot and status at recording. External timestamp tokens live in witness sidecars. Replay partitions by lane, series and protocol, rebuilds the index, and
compares each recovered body to the original bytes in sequence. The JSON report contains the tape digest,
journal head, MMR root and counts. Replay runs in memory by default. The optional immutable archive can preserve
the verified tape and its signed witness sidecar together (see “Preserve forecast witnesses with the tape” below).
Both modes contribute zero to forecast skill.

## Conserved model replay and raw observations (BD-008)

`conservation::Chemistry` validates a supplied, immutable formula and reaction registry. Molecular amounts are
exact moles; atomic balances are exact moles of each element. Every reaction consumes and produces species,
and every element in every participating formula must close, including unused registered reaction rows.
The shared `fconc_core::units::balance` vocabulary keeps element, species, energy, quantity reconciliation,
double-entry and quantization semantics distinct.

`ConservedLedger` applies whole transitions atomically. Each transition names external physical flows with
provenance references, paired internal transfers, and registered stoichiometry times reaction extents.
Closing assertions must cover exactly every touched compartment/species stock. All species close, then all
elements in each affected compartment close over the complete inventory, including untouched species.
Negative stocks, omitted reaction products and fabricated closing adjustments refuse 226. Transition causes
cannot be replayed twice. Failed validation or arithmetic leaves inventory and every identity/continuity
registry unchanged.

Additional checks close energy on one declared HHV/LHV basis and preserve account continuity across events;
reconcile ticketed minus rejected minus returned mass to delivered mass; and require equal debits and credits
on a stated currency/year basis. Delivery and posting identities cannot be reused. These are arithmetic
identities, not a physical-feasibility, payment-authentication or settlement claim. A reaction's enthalpy
reference does not automatically create a heat flow; thermodynamic sufficiency remains a separate model.

`audit` also retains complete raw observed opening, input, output and closing readings. Nonclosure is reported
without changing those readings. Only a verified half-even arithmetic receipt that produced the exact cited
reading on the same unit may account for its quantization contribution; each receipt is used once. Linked
physical readings cannot have a negative exact pre-round amount. When observations are supplied, all supplied
nonzero arithmetic receipts are in scope and must be linked; receipt-only audits remain supported. Raw residual,
arithmetic contribution and remaining physical residual are separately returned. A receipt cannot serve as a
freely supplied physical correction. Attribution without a separating-measurement model refuses 213; an
unattributed raw residual remains available without such a request.

Fourteen behavioral tests cover the plan's single-table calcination answer, carbon-preserving capture/storage,
omitted products, nonclosing oxygen, false stocks, mixed energy bases, discontinuous accounts, duplicate events,
delivery/posting identities, late refusal and overflow atomicity, 200 fractional transfers, raw +0.7% scale bias,
and forged/reused/misapplied rounding evidence. This is supplied Sim arithmetic with no source admission,
sealer authority or completed million-case/cross-ISA gate. The ordinary opaque journal API does not infer
conservation semantics from arbitrary event bytes.

## Carbon by state, CO₂ by origin (plan §24.4; GATE-KILN-SPECIES-01)

`conservation::carbon::report` replays a scenario and returns the plan's two records. The caller supplies `Accounts`:
a name for the period, what the masses are per, the origin of the CO₂ that each reaction makes (or a mix with exact
shares), and the state of the carbon in each stock.

- `ElementalCarbon` is the carbon in one state at the end: feed, clinker, gas, captured, stored, or a product with its
  stream. The states always add up to the carbon that the scenario began with or took in. What went into the air
  counts as gas.
- `SpeciesMass` is one movement of CO₂ or CO from one origin: emitted, captured, stored, utilized or leaked. What is
  captured and then stored has a record for each move.
- A gas stock is taken as well mixed, so what leaves it has its origins in proportion. Inside one event the reactions
  come first, then transfers and outflows in the order listed.
- What leaves the capture plant or the storage without reaching storage or a product counts as leaked.

It refuses 161 for a gas without an origin, also one that is there from the start or comes in from outside, and 226
for carbon in a stock without a state. Masses are exact fractions of a kilogram, so nothing is rounded. Each record
names the digest of its scenario and the event behind it, and can be read back with `from_json`. CH₄ and N₂O are left
out: the plan's atomic-weight table has no hydrogen or nitrogen. The origins are the caller's statements. No credit,
CO₂e or avoided emission follows from them.

## Durable conserved Sim inventory

Run the following from the workspace root, supplying a new path whose parent already exists:

```sh
cargo run --locked -p fconc-ledger --example conserved_journal -- NEW_DIRECTORY
```

The example creates a supplied CO2 formula and an opening Gas inventory of ten moles, then publishes a paired
transfer to Captured. It attempts to move those ten moles to Stored while asserting that only nine survive;
the entire request refuses ConservationViolation (226), leaving the inventory and checkpoint unchanged.
After dropping the writer, it verifies the independently retained checkpoint and absence of uncommitted files,
reopens the typed journal, and checks the reconstructed inventory. The emitted JSON reports sequence two
(one opening plus one accepted transition), the refusal, exact inventory, and refreshed writer token status.
The directory is retained for inspection; the example does not replace existing stores. It uses a synthetic
principal, segment and cell 1, with no real-world authority or admitted-source claim.

`conservation::persistence::ConservedJournal::create(path, cell, segment, author, opening)` validates and encodes
the complete `Opening` before creating the directory. The opening contains species formulas, reaction rows and
starting stocks. `append(writer, author, &transition)` checks the clean handle and writer generation before
validating a private candidate. It then encodes and durably publishes the event through the existing storage
backend, installing the candidate only after acknowledgment. Success returns a `PublishedTransition` with
both the checkpoint and checked balances. Domain refusal leaves durable bytes and inventory unchanged.
After 4096 transitions, append refuses QuantityOverflow (172) before candidate validation or publication,
preserving the last accepted 4097-row stream (one opening plus 4096 transitions) for reopening. Reused
event identities refuse 231; this API does not silently acknowledge a duplicate request as an idempotent success.

`open(path, segment)` first uses `DurableJournal::open`: it verifies the clean committed prefix and durably
advances the writer's fencing epoch. It then reconstructs and checks every conserved-domain record. Consequently,
a **failed typed open can still fence an old writer token**: a wrong segment or invalid domain body can refuse
after the underlying epoch has advanced. This preserves conservative fencing and does not change the domain
checkpoint. Retain the new handle's `writer()` token after every successful reopen. Typed open is not a read-only
diagnostic; use the existing `durable::verify`/`restore_verify` functions for read-only storage checks.

The journal is dedicated to one Sim segment. Independent `persistence::rebuild(&journal, segment)` reconstructs
the storage projection from verified rows, CAS and MMR before replaying semantics. Another world or segment,
an opaque body, a missing/repeated opening, or a transition before its opening refuses 222; valid hashes cannot
make an impossible material transition pass the domain checks. Generic opaque journal APIs remain available
and do not acquire these semantics automatically.

`Record::{Opening, Transition}` has a bounded canonical little-endian codec: header `FCCONS`, NUL and version 1;
one record-kind byte; u32 collection lengths; u16 UTF-8 byte lengths; and reduced signed-i128 numerators with
positive-i128 denominators. Maps have strict element/string key order; vector order is preserved. Limits are
4 MiB per body, 4096 entries per collection, 256 bytes per string, and 4096 transitions after one opening.
Unknown versions/tags, noncanonical fractions, duplicate/reordered map keys, trailing bytes and decode-budget
violations refuse 222. Encoding-budget overflow refuses 172. Encoding alone does not validate a transition
against its required prior inventory; use the typed append or rebuild for that check.

An uncertain append retains the storage backend's refusal 240 and recovery semantics. The handle refuses
`inventory()`, `checkpoint()` and further appends so callers cannot read an old projection as the acknowledged
result. Drop it, inspect `durable::recovery_plan`, recover against the explicitly retained/prepared checkpoint,
and reopen to learn which committed events survived before deciding whether to retry. Failed initialization
also retains its directory for inspection; it is not automatically repaired.

Persistence covers supplied chemistry, the opening assertion, and modeled transitions. **Raw observations and
quantization receipts remain separate inputs to `conservation::audit`; this adapter does not persist them or
turn their residuals into material flows.** Principal and evidence references remain unauthenticated supplied
Sim inputs. The codec and durable balances establish neither matdb admission, thermodynamic feasibility,
payment/settlement, external witnessing, certificate execution nor completed milestone gates.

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

## Paired supplied forecast scorecards (BD-009/BD-058)

`forecast_registry::scorecard` freezes caller-supplied registration metadata and complete quantile grids,
then validates a complete declared candidate/baseline panel. Every expected series/period cell needs both
registrations, including an explicit unresolved outcome. Input availability, registration before cutoff,
matched cutoff/horizon/score specification, source/vintage/target-label equality and publication/capture order
are checked before scoring. Revisions, reused registration hashes, undeclared cells, missing registrations,
changed protocol identities and mixed lanes/frequencies are refused. Builds may change without rewriting
the protocol identity or original registration metadata.

Exact losses and baseline-minus-candidate differences are retained for every resolved pair. Original SHA-256
registration, build and source references remain distinct from any BLAKE3 replay identity. Series average
within a calendar period; incomplete periods retain their expected denominator and explicitly named resolved
subset mean. Complete-period means require every expected series, and the complete-panel mean requires every
declared period. Nineteen series over eight months remain eight calendar units. Means first try an exact sum,
then a divide-first fallback on sum overflow, preserving both tiny equal rational losses and maximum-size
integer losses within the bounded arithmetic contract.

Thirteen behavioral tests cover known answers, complete and partial panels, deterministic input permutations,
every target axis, revisions, chronology, protocol/weight/frequency mismatches, original hash/build retention,
calendar aggregation and exact size boundaries. These are unverified supplied replay labels and timestamps;
matching them does not authenticate sources, witnesses, first-print status or physical measurand/support
compatibility. The report provides no inference, independent-sample assertion or contribution to forecast skill.
The live-tape adapter needs a declared mapping for horizon and support, which existing tape rows do not supply.

## Do forecasts hold what they promise? (BD-009; ADR-FCST-07)

`forecast_registry::calibration::report(promise, periods)` judges whether forecasts hold what they promise: the share of
outcomes inside a range, or the share below each quantile that they name.

| Part | Rule |
|---|---|
| Period | The forecasts made at one time. It counts once, by its share, because its outcomes may go together. |
| Order | Periods count in the order in which their forecasts were made, up to the first that is still open. Outcomes counted as they come in would show the quick ones first, and bad news is often slow. |
| Quantile | At level p, at most p of the outcomes lie below it, and at least p at or below it. The two differ only where outcomes hit it. Faults: `TooHigh`, `TooLow`. |
| Range | It should hold the promised share. With quantiles it runs from the lowest to the highest, and promises at least its share with its ends and at most its share strictly inside. Faults: `TooNarrow`, `TooWide`. |
| Interval | One outcome a period: Clopper and Pearson, on whole numbers; it holds for one reading at a number of periods fixed in advance. Read after every period at 90%, it wrongly excludes a true 80% in 19% of cases within 24 periods. Otherwise by betting (Waudby-Smith and Ramdas 2024), which holds at every moment. Ends are rounded outwards to 0.0001. There is none if the share changed so much that no single one fits every period. |
| Bet | It shrinks as periods come in and grows as they agree. No bet can lose more than half of a stake. |
| `Miscalibrated` | A promise is ruled out, for the whole or for a stratum. Half of the allowed error goes to the whole and half to the strata, in equal parts. Within each, half goes to the range and half to the quantiles. If it is ruled out from both sides, the fault is `Unsteady`. |
| `Calibrated` | No interval excludes its promise, and the whole and each stratum have their registered minimum of periods. |
| `InsufficientEvidence` | Everything else. |
| Monitor | Two stakes, that the watched share is too high and that it is too low, bet anew each period with what was known when its forecasts were made. It fires when their mean has grown 1/budget times, so its chance of a false alarm is at most the budget. Part of each stake is kept back for every later start, 1/(t(t + 1)) for the t-th period, so that a fault that begins late is not hidden by the good periods before it. Where periods overlap, the bound rests on the caller's word that they are independent. It never says that a forecast is good. |
| What it watches | `Range`: the share that every range between two quantiles holds, from the outermost inwards. `Side`: the share below each quantile, which shows forecasts that are all too high or all too low. |
| Budget | The monitors of one program share one budget, and the j-th gets budget/(j(j + 1)). |
| Losses | Mean width, mean loss and a baseline's, each period counting once, and the difference with its standard error (Newey and West, at most 120 lags; none with fewer than `lags` + 2 periods). A description and no test. |
| Support | How many of the outcomes that were asked for had a forecast. |

It refuses 217 for periods that overlap and are not declared independent, 247 for a claim that the outcomes do not bear
out, and 248 for a monitor without a filtration, increments, a budget, an instance number or a restart rule, or two that
spend one budget twice. `alarms` gives the monitors alone.

All arithmetic is in whole numbers, and every rounding goes against the bettor. `reference/calibration.py` computes the
same report a second time; `fconc-cli`'s tests compare the two on 100 made-up documents and on five real replays. Both
have one author. GATE-POST-01 measures the monitor's false alarms.

**Not built:** a test of whole distributions (the plan's randomized PIT). No lane states one; all state quantiles. The
counts are the caller's: nothing here checks them against registered forecasts, and coverage says nothing about
usefulness.

## Certificates of answers (BD-008; plan §12.4; FMT-CERT-1)

`certificate::Certificate` holds a command, the program's digest, the option, path, length and object digest of every
file that the command read, a determinism class, a registered numeric profile (FMT-NUMPROF-1, whole, with its digest)
and the exit and object digest of the answer: the canonical JSON of the envelope's `data`. `anchor` is null, since no
certificate is anchored yet. The last field, `certificate`, is the object digest of all the others in their order.

`Certificate::read` refuses 241 without a registered profile or its digest, 220 for a class that the profile does not
give, and 222 when the text is not exactly what its fields encode to. So no field can be added, left out or edited.
Text that is no certificate has no code. Only `Exact` and `BitwisePortable` profiles are registered. `same_inputs`
refuses 222 for a changed file and `same_answer` 221 for another answer.

`reference/certificate.py` does the same in Python with a BLAKE3 of its own. A certificate proves nothing by itself,
because anyone can write one with a right digest: the replay does. `fconc-cli` runs it.

## Back up a durable cell, and make one from a backup (FX-RESTORE-01)

`durable::backup(store, folder)` takes a verified snapshot under the shared lock and publishes it as the archive
described in the next section, then reads the file back. `durable::restore(folder, checkpoint, store)` makes a new cell:
the archive's objects, the rows as the journal, and a HEAD with the checkpoint and the newest writer epoch among the
rows. Opening it raises the epoch as for any cell, so a writer token of the history is stale (224).

The new cell is built in a folder beside its place. Every file and folder is flushed, the whole is read back like any
store and compared with the checkpoint, and one rename puts it in place. An error before the rename leaves nothing. An
error in the flush after it is `Interrupted` (240): the cell is there and whole, and only its name may be lost in a
power cut. A test fails each of these steps in turn. An existing path is never replaced, and a place inside a cell is
refused. With backups of the cell in the folder but none of this checkpoint, the refusal is 239; without any, an I/O
error.

The four checkpoint values must come from somewhere else than the backup. The file's own name proves only that it is
undamaged. A restored cell and its original share their identity, and nothing here can tell which of two writers is
right: the caller retires the original. No key is backed up, and no newer external state is reconciled.

## Publish and restore an immutable checkpoint

`archive::publish(directory, &journal)` stores a snapshot of one cell's prefix in an existing local directory.
The caller retains the returned checkpoint independently. Opening the archive requires all four fields of that
checkpoint (cell, sequence, journal head and MMR root). The directory must support atomic renames and directory fsync.
Where it has hard links, the finished file gets its name by one, which never replaces another file. exFAT and FAT have
none; there the file is moved once nothing has that name, and two processes that publish one checkpoint move the same
bytes. `archive::held(directory)` lists the checkpoints that its files are named after. After publishing a verified tape, a second process can recover its exact JSONL:

```sh
cargo run --locked -p fconc-ledger --example replay_preledger -- TAPE EXPECTED_SHA256 --publish DIR
cargo run --locked -p fconc-ledger --example replay_preledger -- --restore DIR ROWS JOURNAL_HEAD MMR_ROOT > recovered.jsonl
```

The forecast example uses cell 1. Its publish report supplies the three restore arguments. Restore needs only
the checkpoint and archive, and emits bodies in original journal order. It rebuilds and checks the entire index
before output. Journal service identity and Replay world are checked for all rows.

The file's name is `CELL-SEQUENCE-HEAD-ROOT.fcla`: the two numbers in decimal, the two digests in lower-case hex.
The FCLA v1 file starts with `FCLA` and version byte 1, cell and sequence as little-endian u64, then the two
32-byte digests (head, MMR root). Exactly `sequence` journal row frames follow. Reachable CAS object frames
follow in depth-first, left-to-right, first-reference order from those rows; every distinct address occurs once.
Each frame starts with a little-endian u32 byte length. The reader checks the header, each frame and implied
object address, all reachable trees, the chain, the MMR and EOF. Malformed and truncated published files refuse
with DigestMismatch (222, exit 8). An absent published name is a file-not-found error.

The writer flushes and syncs the complete private staging file before giving it the immutable checkpoint name,
then syncs the containing directory. Readers open only the exact checkpoint name. A crash before that can
leave a private staging file. A crash between the naming and the directory sync can leave either outcome; every visible
checkpoint is complete. A retry verifies an existing destination and syncs the directory before acknowledging
success. Older published prefixes remain independently readable. This operation archives a sealed in-memory
prefix. The `durable` backend above separately provides local writer fencing, head selection and staged-file
recovery for an appendable cell. Distributed leases, signing and outbox reconciliation remain open.

### Preserve forecast witnesses with the tape

Add `--witness-sha256 EXPECTED_SIDECAR_SHA256` to the replay or publish command to verify both pins and
every signed timestamp against its registration. Partial coverage is supported. Repeated valid tokens stay in
their original order and count once per registration in `witnessed_before_cutoff`. The original
`unwitnessed` and `late` counts describe the markers at registration. Skill count stays zero.

The sidecar occupies one additional journal entry in a separate Replay stream. The `registrations` field
counts forecasts, and `rows` gives the checkpoint sequence required for restoration. With that checkpoint,
`--restore` emits the original tape and `--restore-witness DIR ROWS JOURNAL_HEAD MMR_ROOT` emits the exact
timestamp sidecar. Requesting witnesses from a registration-only checkpoint refuses with 222.

The witness pin is the SHA-256 of the sidecar, which grows with each month's batch. For the November 2026 PPI batch
alone (the first twelve lines of `archive/forecasts/rl-con-03.witness.jsonl`) it is
`a136a3265799fac685ecd6d7700b76d0a2fac750e8519741ac8abe21c503046c`.

## The project's real forecasts in a durable cell (BD-009)

`preledger::import(store, tape, witnesses, verifier)` keeps the lines of a forecast tape and its witness file in a
durable cell, in one Shadow stream, one journal entry for each import. `preledger::read` checks them without keeping
them. Everything is checked before anything is written, and what the cell already holds is checked again.

- **A line** must be in the one form that the scripts write: ASCII, keys in order, no spaces. Its digest must be that of
  its forecast, and its quantiles must be a forecast that can be scored. Its input must have been fetched before it was
  written.
- **The cutoff** must follow from the line's own rule: 45 days after the month, 15 after the quarter, the first of the
  month, or two days before the release that the line names.
- **The marker** `Late` stands exactly on the lines that were written at or after their cutoff.
- **One forecast** for each lane, series, period, forecaster and protocol. A second one refuses.
- **A timestamp** is an RFC 3161 token over the forecast's digest and the request's number, by a signer whose
  certificate is for timestamps and leads to the pinned DigiCert root, valid at the token's time. `witness` checks the
  signatures with its own DER reader and RSA arithmetic. It knows only RSA with SHA-256 and keys of 2,048 to 8,192 bits.
- **Counting.** `recorded_at < t_hi + 1 s <= information_cutoff`. A forecast without a timely token is `Unwitnessed`.

Anything else refuses 222. A tape whose first line is no `FMT-PRELEDGER-1` forecast is `NotATape` (exit 2).

`tests/preledger.rs` reads every real tape, and 17 minted timestamps on which `tools/week1/witness.py` gave the
expected verdicts. Both verifiers have one author, so their agreement is no independent review. Not checked: that a
release date in a line is the publisher's, that the forecast follows from its input (the lane's Python reader checks
both), revocation, and the signing-certificate attribute.

## A forecast of one's own on a lane (BD-009)

`register::draft(file, lane, period)` makes `FMT-PRELEDGER-1` lines from somebody else's quantiles and the lane's
terms in `archive/forecasts/terms.json`, which `tools/week1/forecast_lanes.py --write` reads from the lanes' tapes.
The lines are of the same form as the project's own, with `size_receipt` null, so `preledger` keeps and counts them by
its rules.

- **The cutoff** follows from the lane's rule. Where it counts from a release, the date in the project's own tape
  decides; for a period without one the file's date is taken, and the result says so.
- **The lane's series and levels** are the only ones taken (216, 244), and no name may begin with `week1-`.
- **A request** (`Line::request`) is an RFC 3161 query for the forecast's digest. Its number follows from the digest,
  so the same forecast always has the same request, and `Line::witness` can check an answer without having kept
  anything. An old answer to it is no weaker: it shows that the forecast existed even earlier.

`tools/week1/register_example.py` makes the same lines with other code. The two real timestamps in
`fixtures/forecast/round_guess` were asked for with it, and `fconc-cli/tests/forecast_register.rs` needs the command
to find them.

## Forecasts against published figures (BD-009)

`preledger::held` reads and checks all forecasts of a cell without a writer, and `results::fate` says what became of
each. The figures are the project's settlements (`tools/week1/settle.py`), which `forecast_lanes.py --write` copies to
`archive/forecasts/outcomes.json` with the lane's terms and cutoff.

- **A score** needs the figure of the same lane, series and period; the lane's `basis`, `measurand`, `resolution`,
  `score`, `unit`, levels and weights (INV-FCST-2, INV-FCST-6); and a line written, and signed, before its own cutoff
  and the lane's (INV-FCST-1).
- **The lane's cutoff** is the one in the project's own registration. `import` takes the release date that a line
  states, so without this a forecast made after the publication could count.
- **Known answer.** The scores of the project's own forecasts, worked out again here, equal those that the Python code
  settled them with, as fractions.
- **Not claimed:** skill. `Tally` adds up scores that go together within a month and counts nothing as independent.

## Durable supplied-Sim economic exposures (BD-008 / BD-025 bounded slice)

`economic::EconomicJournal` persists one dedicated supplied-Sim stream. Its opening fixes the anchor and
complete currency, price-year/deflator and delivery basis. Later canonical records retain exact dated
recognize, remeasure, partial/full settlement and release operands and distinct operation identities. Append checks domain
rules and exact zero PV reconciliation before publication. Identical payload-and-author retries return
the original acknowledgment across restart; changed identity reuse refuses 231.

The partial-settlement record preserves the original exposure identity, every actual payment date and the
explicit remaining unpaid valuation. Replaying it keeps the exposure open and checks exact cash PV plus
remaining liability against the posting terms. A zero estimate does not imply closure. Original partial
receipts remain retryable after later installments or final settlement, without recording cash twice.

The canonical `FCECON`, NUL, version-1 body keeps all original record and transition bytes unchanged.
Transition tags are recognize 0, remeasure 1, full settlement 2, release 3 and partial settlement 4.
Tag 4 encodes the 32-byte exposure digest, remaining `ExactMoney` (reduced signed-i128 numerator,
positive-i128 denominator and full monetary basis), then the same u32-length ordered cash vector as tag 2.
Every cash record retains its identity, class, lattice amount and basis, payment time and exact discount,
entity and exposure owner. Unknown tags, truncated fields, noncanonical fractions and trailing bytes refuse
222. Negative remaining amounts can be represented canonically but refuse the economic rules on append
or rebuild. Partial and full settlements share the 4096-payment bound across the entire history.

Reopening verifies the journal, CAS and MMR and replays the complete economic history under the writer lock
before publishing a new writer epoch. It reconstructs exposure lifetimes, cash and original prefix receipts.
A mixed stream, duplicate identity or invalid economic transition refuses even when byte hashes are valid.
No partial projection or epoch update is exposed when semantic opening fails.

Domain bounds are 4097 committed rows (one opening plus 4096 events), 4 MiB per body, 16 MiB aggregate
body bytes, 4096 total cash flows and 256 UTF-8 bytes per deflator. Economic readers check storage limits
before allocating oversized CAS bodies; generic journal APIs retain their previous behavior.
Uncertain publication disables projection reads and even old retries until explicit durable recovery
and reopen. Read-only `verify_store` checks a locked snapshot and can bind an independently retained
exact checkpoint without advancing the epoch.

The `economic_journal` example creates a fresh synthetic store, reopens it and demonstrates a surviving
open warranty and exact settlement reconciliation. Stored source/principal identifiers are not authenticated;
these are supplied simulation operands, not sealer truth, general accounting or full gym scoring.
