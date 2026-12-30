# fconc-wire CONTRACT (M0 surface)

This crate implements the output and exact-value decoder slice of FMT-ENV-1 used by the M0 quality calculators.
It does not claim the complete BD-013 envelope/agent gate or the full evidence DAG.

## Inputs

- A generated VerbOutput: quality, plant, economic, conservation or forecast calculations, ledger diagnostics,
  or a discovery document.
- The actual running executable's BLAKE3 digest and canonical invocation bytes supplied by the CLI.
- A generated RefusalCode and a diagnostic; arbitrary code names or exit/effect pairs cannot be supplied.
- Exact rational JSON objects with numerator, denominator and unit; strict JSON parsing rejects duplicate keys.

## Outputs

One JSON envelope with all fourteen normative top-level fields in wire order. Exact strengths and factors use
reduced rational objects with canonical decimal-string i128 components and an explicit unit. Counts and
microseconds are strings. The fixed u8 version and exit classes are numbers.

The registry generates Verb, VerbSpec, VerbOutput and registry text. Capabilities, schemas, examples and refusal
explanations read those generated definitions; tools/gen_verbs.py --check detects stale generated source.

## Invariants

- Every successful output is a compiled verb's typed variant.
- Calculator responses use Synthetic/Assumed input metadata and the canonical core epistemic summary, with
  decision_grade false and every claim limit false. No persisted Claim bodies are emitted, so claim/state
  pairs remain empty rather than inventing identities. The full claim/evidence system is not simulated by
  inventing higher evidence grades.
- The synthetic calculators use a fixture clock of zero. For the compiled forecast inventory, the anchor and
  clock give the latest archive evidence time, including the timestamp witnesses' upper bounds. Its input hash
  binds both the invocation and the inventory. Its Derived/ObservedPublic origin describes the registration
  metadata. Ledger diagnostics and the forecast import bind the invocation and their complete canonical output under a
  separate domain separator, so changes to checkpoints or recovery previews change the data hash. They retain
  the zero fixture clock and conservative Synthetic/Assumed summary. Supplied scenario replays use a distinct
  domain separator and bind their full canonical result, including the exact input file's BLAKE3 digest.
  A top-level `input_digest` selects this binding automatically for every supplied-file output, including
  additional input digests and certificate fields. Degraded results add or replace `degraded_reason` before
  computing the hash, so the anchor binds the final emitted payload. Argument-only calculations retain their
  invocation-only hash. The existing forecast-inventory and ledger-diagnostic domains take precedence.
  Changing file bytes or supplied metadata at the same path therefore changes the input hash. Supplied forecast
  SHA-256 reference strings retain their own labels and are never promoted to verified evidence by this binding.
  All these paths have zero charged latency,
  and the build hash identifies the running binary.
- `refusal.also_failed` lists what else is wrong with the same input, in the order of the guards and without the
  refusal's own code (`Envelope::with_also_failed`). It changes neither the code nor the exit.
- Status follows refusal/exit. Exit 1 is never emitted. Calculator failures cannot emit an effect-bearing refusal.
  Ledger verify, restore-verify and anchor may describe an existing interrupted publication with code 240, exit 6 and
  partial_recoverable, as declared in their compiled verb contracts; the diagnostic itself performs no durable
  write. Recovery preview does not declare this refusal and cannot emit it through the diagnostic constructor.
  An explanation of an exit-9 refusal is still an ordinary successful read with no effect.
- Refusal exits and effects occupy one location, at the envelope top level. There are no receipts or real effects.
- All eight claim-limit names come from the core zero-sized type.
- Suggested executable fixes are complete, static, registered discovery commands. Incomplete templates remain
  descriptive text and are never interpolated with caller strings.
- Rational decoding requires the expected unit, normalized components and positive denominator. It never
  round-trips through f64 or a JSON number.

## Refusals

Exact-value syntax and noncanonical components use the existing core NonCanonicalExactInteger code; unit
mismatch uses BasisMismatch; arithmetic retains UnitError's code. NoEffect domain codes keep their registry exit.
The ordinary read-only envelope constructor converts an attempted effect-bearing failure to a verification
failure. The separate ledger-diagnostic constructor admits a partial-recoverable failure only when the compiled
ledger verb declares both that refusal and its registered exit. The current declarations admit the existing
interrupted-publication code 240 for verify, restore-verify, anchor, recover-apply, backup, restore,
`forecast import-preledger`, `forecast register` and `forecast results`: exit 6 and partial_recoverable describe the store's incomplete publication or recovery. The formatter does not originate ledger-domain refusals or
depend on the ledger crate. It does not admit unknown effects or undeclared effect-bearing refusals. Recovery
preview retains effect state none; it performs no recovery itself. Five commands are of kind `write`, and
tools/gen_verbs.py admits only their classes: a `local_repair` (`ledger recover-apply`), which must take the digests it
confirms, a `local_import` (`forecast import-preledger`, `forecast register`), which only adds checked records, and a `local_copy`
(`ledger backup`, `ledger restore`), which adds a file or a store. The envelope names the class in `charge_rule`.

## What it does not claim

Generic dynamic extensions, observed evidence admission, decision-grade claims, input authorization, source
verification, sealed scorer receipts, authenticity of externally supplied envelope bytes, sibling-side
conformance legs (FQ/FA/fsim), or the M2 MCP sidecar. The raw JSON subset deliberately has no floating estimate
type; these commands produce exact values only. Discovery documents are machine-readable shape notes, not
complete JSON Schema.

## M0 Wire Decoder, Exchange Schemas, and Seams

- `decode`: strict, zero-dependency `FMT-ENV-1` envelope and `Epistemic` fragment decoder enforcing all 14
  normative top-level keys in wire order, one location per field (IR-26 L1), canonical decimal-string exact
  integers (refusing JSON numbers, `-0`, leading zeros, or duplicate keys with `FCONC-REF-175`), closed exit
  classes (never 1; exit 9 iff `effect_state.state == "unknown"`; `partial_recoverable` only for 240), and
  `NoClaimFlags::verify` (`FCONC-REF-400`). Wired into the CLI as `fconc envelope verify`.
- `exchange`: `ExactInt(i128)` canonical decimal codec (`FX-WIRE-INT-01`, `FX-WIRE-MCP-01`, `FX-WIRE-MCP-02`)
  and `SuiteSchema` (`FMT-SUITE-1`) validator refusing retired `MassLb` (`FCONC-REF-569`), runtime/`Cx` tokens
  (`FCONC-REF-513`), and undeclared compatibility classes (`FCONC-REF-575`).
- `agg`: FQ exchange objects (`SeamMass`, `SourceQuantity`, `WaterTerm`, `MoistureBasisBridge` refusing 570,
  `AggPropertyRef`, `AggCustodyReceipt`, `AggOffer`, `AggSupplyEvent`, `SeamMode`/`CopiedProvenance`, and
  `FQ_SCHEMA_COPY`/`diff_fq_schema` refusing `FCONC-REF-560` on schema drift) with zero `MassLb` types and exact
  conservation / quantization receipts (`FX-FQ-MASS-01`, `-02`, `FX-FQ-MOIST-01`, `FX-FQ-CONS-01`, `PX-SEAM-02`).
- `quantity`: `FMT-QTY-1` (`AnyQuantity`), a mass, volume or energy as whole quanta in a canonical decimal string, with
  its dimension, its quantum's unit and its complete basis, both ways; and `receipt`, which writes `FMT-QUANT-1`. A
  number that is no such string or a fraction that is not reduced refuses `FCONC-REF-175`, a unit that is not the
  dimension's quantum `FCONC-REF-163`, and CO₂ without its own basis, or with an origin that cannot be named or shares
  that do not make 1, `FCONC-REF-161`. A missing or unknown field, or a word that the format does not have, exits 8.
- `fa_intent`: Cx-free FA intent/outbox exchange types (`IdemKey`, `SlotKey`, `FaOutcome`, `CommitState`,
  `Retry`, `FaFailureKind`, `EnvKind`, `FaCode`, `FaReceiptRef`).
- `records`: `FMT-LOADEV-1` (`LoadBook`), what happened to each load, in order and by mass, with every field of plan
  §9.5. A mix version is the BLAKE3 digest of its design, whose lists are sorted by name. A mix code means a design from
  one time to another. A code that means two at once refuses `FCONC-REF-230`, and a ticket that names only a code refuses
  `FCONC-REF-229` and says which version the code meant then. A discharge term without a limit or a dated edition
  refuses 102. What is not known is null; a missing field refuses.
- `tickets`: `FMT-TICKET-1` (`DeliveryTicket`) and `project`, which works the tickets out from a `LoadBook`. A later
  ticket of a load is a new revision and names the digest of the one before. Age runs from the batch's first contact of
  water and cement, through splits, new tickets and other orders, and what was added before a split is shared by mass.
  A ticket whose mix version has no design in the book, or is not what its code meant or its batch held, refuses 229; an
  id that stands for two things refuses 231. Events out of order, more concrete returned than the truck held, and parts
  that don't add up exit 8. So do a split of a load that a site refused, a part of a ticketed load (or a part of that
  part) that goes to another order, refused concrete that goes back to the same order, and returned concrete that goes
  into a batch of the same file, because no ticket can say yet that a batch holds older concrete. A late discharge is
  reported with 102 inside the answer: it happened. A load that is past its time is late, also when its term limits the
  drum's turns too and nobody read them. `design_ug` puts the design's mass
  for the stated volume beside the scale's, and no tolerance is applied. Not checked: whether the events are true, whether
  a truck or a driver has two loads at once, what became of concrete that was neither signed for nor returned, and whether
  a later ticket states a longer limit than the one before.
- `billing`: `Billing`, what a producer agreed to charge, charged and gave back (`fconc.recon.billing.v1`). Every
  field must be there, null where a contract has no such clause. Prices have at most four decimals, amounts two and
  volumes three, all from 0 to less than a billion, as text; a JSON number refuses 175, another form exits 8. Local
  days and hours come from the document's own `clock`, which maps instants to local time.
- `recon`: `reconcile` holds a `Billing` against a `LoadBook`. A ticket counts as it was printed last; one that was
  printed again after its trip was over stands for two trips, and neither is judged. Nothing is due on the ticket of a
  load that was divided before it was unloaded: its parts have their own. Something is due only for a load that a site
  signed for, by the contract that covers its order on the local day of the ticket: the concrete at the price in force
  that day, and the clauses for small loads or orders, waiting, winter, odd hours, leftovers and each load. Lines and
  credits count for the ticket that they name; for a clause by the order, any of its tickets will do. An order's size
  is that of all its loads; a small one whose loads came under more than one contract stays open. A credit for a
  refused or wrongly billed load takes back the charge; one for lateness (the ticket's limit was passed) or goodwill
  is `conceded`; one without a cause, or with one that the records contradict, is an item to ask about. Two contracts
  for an order on one day, and an instant before the clock's first reading, exit 8.
- `recon` does not find what neither a ticket nor a contract says: a charge for an order that was cancelled, a wrong
  mix, water added against the rules. A truck that waited behind another one of its order is due the charge by the
  contract, and the item says so. What became of returned concrete is not looked at. A site that signed in cubic
  metres, leftovers of a ticket in cubic metres, a mix code without a price and an open trip are `unsettled`.
- `margin`: `margin` tells what each batch of a `LoadBook` left over, by a `Billing` and by `Costs`, prices of
  materials, trucks and the rest (`fconc.recon.costs.v1`; every field must be there, prices have at most four decimals).
  One batch is one row with all its parts and all its tickets. Materials are what the scale weighed and what was added
  on the way, a lot's own price before its name's; water from the site costs nothing. A truck counts from its loading
  (a part's truck from its allocation) to the end of its last trip with the batch, then as long again as its longest way
  out, and the truck that loaded also the minutes at the plant; but never past its next loading for another batch.
  Materials, trucks and other costs are rounded to the cent for each batch, a half upwards, and sums add these cents. A
  batch is open, and in no sum, when a trip has no end, a truck was loaded again before it was done, a material has no
  price, a cost by the cubic yard meets no ticket in cubic yards or, by the contracts, a charge can't be worked out. A
  charge for a whole order is in the order's sums and in no batch. Two contracts for an order on one day exit 8, and a
  cost beyond 128 bits refuses 172.
- `margin` does not say what a truck could have earned elsewhere in its hours, what returned concrete was worth, or
  what the plant and the office cost.

`evidence::DeriveOutput` is a typed explanation of hypothetical class inputs. Its constructor computes the
result from the exact supplied inputs and transform; callers cannot substitute a different computed label.
It renders both operands of NL-1 and the binding constraint. A Measured label in that explanation describes
the algebra example and never upgrades the enclosing response's evidence, origin or authority.



`core_assessment::CoreOutput` retains the complete immutable three-core assessment: case scope, specified
strength, all specimen/report references, exact strengths, mean, minimum, thresholds and both predicates.
It labels the measurand `InPlaceCore`, scope `SimToy` and reference status `Unverified`. There is no combined
acceptance or engineering-disposition field; the enclosing canonical nondecision limits remain false.


`forecast::ScoreOutput` serializes a complete hypothetical forecast and its exact score from the canonical
ledger scorer. The wire crate depends only on core types; it does not introduce a wire-to-ledger dependency or
recompute score arithmetic. Quantile levels and weights, interval alphas, and every categorical probability
remain visible as reduced rational objects. Scalar values carry the common declared target unit; binary and
categorical scores use ratio. A binary outcome is a JSON boolean; a categorical outcome is a canonical
zero-based integer string. Rule and normalization are explicit, including the difference between binary and
summed categorical Brier scores. The enclosing envelope retains Synthetic/Assumed and all nondecision limits.
This serialization does not authenticate caller-supplied records or create forecast, witness or skill claims.

## Source admission output

The generated `SourcesAudit` verb uses `JsonDocument` with schema `FMT-SOURCES-AUDIT-OUT-1`.
It retains supplied source/request metadata, terms and grant SHA-256 references, the distinct BLAKE3
input digest, operation-specific meets, source-tagged obligations and complete violation records.
The enclosing Sim response stays non-decision-grade with no effects and no authority-bearing receipt.
An inner `admitted: false` is a completed audit result, not a failed command or permission to proceed.

## Supplied investigation output

The generated `QualityInvestigate` verb uses `JsonDocument` and schema
`FMT-QUALITY-INVESTIGATION-OUT-1`. It retains original strength observations, supplied case and determination
metadata, computed graph branches, the complete event trace, pending obligations and any exact core
assessment. The full result and input-byte BLAKE3 digest participate in the scenario envelope binding.
Synthetic references and supplied determinations remain unverified; all nondecision and no-effect limits
remain in force. An open case is a successful replay with explicit pending mandatory branches.

## Source availability output

`SourcesAvailability` uses `JsonDocument` and `FMT-SOURCES-AVAILABILITY-OUT-1`. It keeps all five source
clocks distinct, identifies the history cutoff, preserves every support decision and reports immutable
assertion bytes with their domain-separated BLAKE3 identity. The full parsed input is retained. The scenario
envelope binds all output and exact input-file bytes, while retaining Synthetic/Assumed and no-effect limits.
Individual refused archive-support rows are successful audit data; they cannot be interpreted as permission
for those rows. No publisher, archive, capture, policy registration or evidence reference is authenticated.
