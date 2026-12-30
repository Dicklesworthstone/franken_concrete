# fconc-core CONTRACT (M0 slice: BD-090, BD-005)

Plan §31.4 lists `fconc-core` as crate 1: the shared types every crate may name. This contract covers only what
exists today: `blake3`, `sha256`, `det::ToolchainPin`, `gaterec`, `refusal`, and BD-005's `units`, `money` and `time`.
Typed IDs, bounded pinned civil calendars and simulation-only acceptance calculations extend that slice.
`claim` adds canonical evidence derivation, metadata admission and the epistemic summary floor.
`econ` adds exact supplied-input contingent-loss lifecycles and reconciliation to separately dated actual cash.
`kernel` adds the budget and the cancellation of a long calculation.
Ledger receipts, authenticated source registries and admitted production decisions are later work.

The crate has no third-party dependency (ADR-PROG-13, ADR-SUB-12) and forbids `unsafe`. It builds on stable Rust
1.95.0 (`rust-toolchain.toml`; plan P-5).

## Inputs

- `blake3`, `sha256`: bytes.
- `det::ToolchainPin::current()`: nothing at run time. `build.rs` reads `$RUSTC -vV` and `$TARGET` at build time.
- `gaterec::GateRun`: a gate id, a leg, a command line and a toolchain pin; then inputs (bytes, or a digest, with a
  capture time in microseconds since the Unix epoch), seeds (`u64`), steps, arithmetic text, and one verdict.
- `gaterec::GateRecord::from_run_log` and `gaterec::verify`: run-log bytes, and record bytes.
- `gaterec::harness`: a directory, a `GateSpec`, and one closure per case.
- `refusal`: nothing at run time. The file is generated from `registries/refusals.toml` by `xtask gen-refusals`.
- `units`: integer quanta or exact rationals, a unit id from `UNITS`, and a basis value per dimension (`MassBasis`:
  material, moisture state, support, and for CO₂ a `Co2Basis`; `VolumeBasis`; `EnergyBasis`). Bridges take a
  measured `MoistureFraction` and a declared `Resolution`. `wire::parse_exact` takes a string.
- `money`: an amount in 10⁻⁴ minor units (or exact major units) with currency, `PriceYear` and `PriceBasis`; a
  `PricePerTon` with its `TonBasis`; an exact currency rate. `MaterialPrice` pins the full expected mass basis
  and evidence digest. `FxQuote` pins direction, nominal year, positive rate, validity interval and evidence.
- `ids`: a ledger-reserved namespace and its durable high-water mark; external IDs are not mint inputs.
- `units::exact`: reduced rational inputs, declared resolution and a causing event; keyed allocation weights.
- `time`: UTC microseconds and spans; validity, collection, availability and recording times; or an explicit
  calendar owner, zone, tzdb edition, bounded transition table and fold/gap policy. No host tzdb is consulted.
- `acceptance`: simulation mode, exact strengths, a documented record or explicit no-record basis, an immutable
  protocol, preregistered specimen assignments and complete result or documented-invalidation sets.

## Outputs

- `blake3`: a 32-byte `ContentHash` (plain BLAKE3). `sha256`: the 32 bytes of FIPS 180-4's digest.
- A run log (FMT-GATEREC-1): JSON lines, one event per step, each line canonical and numbered by `seq`:
  `start`, then any of `input`, `seed`, `step`, `arith`, then exactly one `verdict`.
- A gate record (FMT-GATEREC-1, version 1): one canonical JSON object and a newline. It holds the gate and leg, the
  verdict (`Pass`, `Fail`, `InsufficientEvidence{design}`, `NotRun{reason}`), the command line, input digests with
  capture times, seeds, the toolchain pin, the arithmetic, and the run log's BLAKE3, byte length and event count.
- The harness writes `<gate>__<leg>__<case>.runlog.jsonl` and `<gate>__<leg>__<case>.gaterec.json`, and a summary
  log with one line per case (gate, leg, case, verdict, record and log digests, command, inputs, seeds, last step).
- `refusal::RefusalCode`: one variant per active code (419 today). Each has `number`, `name`, `meaning`
  (when the code is refused), `exit`, `effect_state`, `fix_cmd`, `fix_hint` and `section`. The type also provides `from_number`, `ALL`, and `Display`
  as `FCONC-REF-nnn`. `refusal::EffectState` gives the three effect states with their wire names, and
  `refusal::RETIRED` lists the six retired codes.
- `units::Quantity<D>`: `q` quanta of dimension `D` (`Mass` µg, `Volume` 10⁻¹² m³, `Energy` 10⁻⁸ J) with its basis.
  Sums, differences and comparisons return a quantity or the refusal of the first disagreeing axis. `to_units`
  gives an exact `Rational`.
- `units::rational`: `Rational` (reduced, `den > 0`), `mul_div`, and `QuantizationEvent {resolution, rule, input,
  output, residual}` from `quantize_half_even`. `input = output + residual` holds exactly.
- `units::bridge::BRIDGES`: nine bridges (eight `Exact`, one `Regulatory`). Between them they convert ton counts
  between short and metric, moisture fractions between wet and dry basis, and masses between oven-dry and
  as-batched or SSD. They also give surface water, and volume as mass over a unit weight. `registries/bridges.toml`
  lists the same rows, and `xtask check-units` compares the two.
- `units::measure`: `CapacityMeasure`, `PlantCount` over `PlantPopulation`, `Co2Origin` and `Co2Basis`,
  `StrengthMeasurand`, `WaterDosage` and `WaterState`, `MoistureFraction`, `TonBasis`.
- `units::wire`: canonical decimal strings for exact integers.
- `money::Money` and `time::{ConcreteTime, Span, QuadStamp}`, with checked arithmetic and the as-of rule
  `available ≤ t ∧ recorded ≤ anchor`.

The exact-arithmetic backend also returns cause-bound rounding receipts (`residual = output − input`) and
keyed largest-remainder allocations whose integer outputs sum exactly to the input. Its receipt type is
distinct from the existing `units::rational::QuantizationEvent`, whose residual retains `input − output`.
`ids::Id<K>` has a canonical 16-byte encoding and a checked allocator that cannot wrap and reuse a sequence.
The ledger must reserve namespaces, atomically persist allocation state and fence stale writers.

Pinned civil projections return UTC, the original reading and offset, calendar-qualified date/month and a
table digest binding its owner, zone, edition, interval, transitions and policies. Civil dates from different
calendars are incomparable. A source-stated offset is required where the chosen gap/fold rule says so.

`acceptance` returns exact f′cr floors, specimen-test means, distinct individual/trend triggers, connected
overlapping trend episodes and initial obligations. Results enter series in sampling order. Mandatory steps
cannot be skipped, and resolving a branch requires a determination reference scoped to its protocol/branch.
These are toy calculations: no building acceptance, structural adequacy or compliance verdict is emitted.

Material costing rejects mismatched moisture, material, support and CO₂ accounting bases. Dated FX refuses
wrong currency/year, real-price money without a deflator bridge and times outside its half-open interval.
Cross-cancellation covers the amount, rate and both currency scales before applying the reduced size budget;
all five existing currencies remain supported. A declared monetary resolution is honored even when the input
is integral and produces a receipt. Evidence digests identify inputs; they do not authenticate their sources.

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
9. **No implicit conversion** (INV-UNIT-1). Two quantities combine only on equal bases. A basis changes only through
   a function in `units::bridge`, and each such function names a registered bridge. A `Regulatory` bridge stays
   unusable until its rule text is captured (OPEN-UNIT-1: `subpart-h-st-t` refuses 161).
10. **Integers on the ledger, a receipt for every rounding** (INV-UNIT-2, INV-UNIT-4). Integer arithmetic is checked:
    overflow refuses 172 (169 for time), and nothing wraps or saturates. A value off the lattice becomes an integer
    only through `quantize_half_even` and its `QuantizationEvent`; otherwise it refuses 173.
11. **Reduced results decide the size budget.** Both rational APIs use the same 256-bit intermediate engine.
    Sums, differences, products and quotients reduce before checking their i128 numerator and positive
    denominator budgets. This removes false overflow from common denominators, negation of `i128::MIN`,
    reciprocal construction and resolution scaling. Independent big-integer oracle vectors, signed boundaries
    and the existing FX-QTY-PRICE-01 fixture exercise these cases.
12. **A missing basis component refuses** (INV-UNIT-3): an unstated ton 162, a bare plant count 165, a capacity
    without its `CapacityMeasure` 166, an unstated price year used to calibrate 170, a CO₂ origin that cannot be
    named 161. There is no `Unknown` origin and no unit `"ton"`.
13. **Exact integers cross JSON as canonical strings** (INV-UNIT-5). The form is `-?(0|[1-9][0-9]*)`. Anything else
    refuses 175, and a canonical value outside `i128` refuses 172.
14. **Civil time names its calendar** (INV-UNIT-6). A projection carries its site's tzdb version and the rule for the
    hour that comes twice and the one that is missing. An unpinned one refuses 237, and an hour that the rule does not
    settle 238 (GATE-TZ-01).
15. **The basis guard is no pass of its own** (G-BASIS-1). The checks of 9 to 14 sit in the functions that make and
    combine these types, so what renders, exports, scores or decides with them never gets a mixed quantity. It does not
    cover commands that work on plain whole numbers and name the unit in the field (`_lb`, `_us`, `_usd`).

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

`refusal` defines every `FCONC-REF` code. `units`, `money` and basic UTC time return `units::UnitError {code, detail}`.
Civil projections return `TimeError`; acceptance returns `AcceptanceError`; exact arithmetic returns `ExactError`. They
use the codes below, each registered to this crate in `registries/refusals.toml`:

- 160 `DimensionMismatch`, 161 `BasisMismatch`, 162 `TonBasisUnstated`, 163 `SilentConversion`.
- 164 `MeasurandMismatch`, 165 `PopulationUnstated`, 166 `CapacityBasisUnstated`, 167 `VolumeWithoutMassBasis`.
- 168 `NonAdditiveAggregation` (a CO₂ intensity summed), 169 `TimeOverflow`, 170 `PriceYearUnstated`,
  171 `SupportMismatch`.
- 150 `JurisdictionFromOwnerOrNaics` and 151 `JurisdictionWithoutBoundary`, from `jurisdiction`.
- 205 `StaleEvidence` for FX quotes outside their validity interval.
- 231 `IdReuse` for exhausted ID sequences; 206 for an unavailable as-of record; 237/238 for unpinned or
  unresolved civil-time rules.
- Acceptance uses 106, 115–117, 130–132, 164, 169, 172/173, 234, 401, 860, 864 and 871 for its documented
  protocol, arithmetic, mode and obligation refusals.
- 172 `QuantityOverflow`, 173 `QuantizationUnreceipted`, 175 `NonCanonicalExactInteger`, 405
  `MeasurandFamilyCrossing`.

The plant calculations return `units::UnitError` with the following domain meanings.

- 184 `ProcessCo2Identity` rejects impossible oxide partitions, carbonate reaction extents and capture fractions. Dry clinker must accommodate both the measured oxide equivalents and the CO₂ retained in residual carbonates.
- 198 `WaterSourcesIncomplete` identifies a registered batch-water source without a quantity. Enter explicit zero for a known zero contribution. 190 `OutsideValidityBox` rejects an unusable cementitious denominator, and 226 `ConservationViolation` rejects a transfer beyond the available physical water or aggregate uptake capacity.
- 107 `UnauthorizedWater` covers field additions outside the measured adjustment protocol and conflicting evidence receipts. Replaying an accepted receipt preserves its original increment and the outstanding obligations on later increments.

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
- **That every name and fix is plan text.** 37 names and 76 fix hints were written into the registry because the
  plan's register lacks them. They are marked `name_authored` and `fix_source = "authored:…"`. Each code's exit
  and effect state are as plan App. I.2 states them; this crate does not check that they are right. Nor does it
  provide the refusal envelope (FMT-ENV-1) or robot docs; those are BD-013.
- **Production acceptance.** All acceptance operations require `CalculationMode::Sim`. Replay, Shadow and
  Real refuse 401. Sample-size adjustment factors exist only for 15, 20, 25 and at least 30 observations; other
  counts refuse instead of inventing interpolation. Statistical uncertainty, consequence draws and economic
  exposures remain unimplemented. A determination reference is only a scoped toy token; this layer does not
  authenticate its issuer, subject, signature or revocation, and cannot authorize a real decision.
- **A complete timezone database.** The caller supplies a bounded table and explicit edition. The digest binds
  those bytes but does not prove source authenticity or admission. Tests use synthetic fixtures.
- **Compile-time basis safety.** The basis is a value checked at run time, not a type parameter. The plan's
  `Quantity<D, B>` is not built; what ships is KILL-UNIT-1's fallback, `Quantity<D>` with a checked basis.
  Dimensions are checked at compile time.
- **That a conversion measures anything** (plan §8.11). An exact bridge is exact arithmetic on a reported value, and a
  receipted quantization is exact bookkeeping of a rounding.
- **The rest of §8.** The exact backend implements largest-remainder allocation (FX-QTY-ALLOC-01); BD-056 still owns numeric profiles, admitted tzdb source ingestion and GATE-TZ-01 evidence.
  `fconc-wire::quantity` holds the JSON form of a quantity and of a rounding's receipt. `Estimated` bridges need claims
  (BD-006). Specimen and cure bridges do not exist (OPEN-UNIT-2), so pooling across them refuses 164.
- **That `QuadStamp::new` uses the right code.** A validity period that ends before it starts refuses 169, which
  the registry describes as failed time arithmetic. The registry has no closer code.
- **Bitwise identity across targets.** Records carry the target triple, so the same gate built for two targets
  writes two different records. The format itself is target-independent (no floats; tested on the golden bytes).

## Exact decimal input and immutable claim limits

The existing rational API accepts exact decimal input without a floating-point conversion. Parsing validates
the spelling, reduces the decimal fraction before enforcing the i128 numerator/denominator budget, and returns
175 for malformed input or 172 for a reduced result outside the budget. No implicit quantization occurs.
Independent Python Fraction fixtures exercise arithmetic, ordering and extreme cancellation through this API.

`noclaim::NoClaimFlags` is zero-sized and encodes exactly eight false flags from one literal definition. Its
verifier refuses a missing, repeated, extra, nonboolean or true flag with 400 (exit 8). This is an immutable
claim-limit building block, not the complete evidence DAG or decision-grade evaluator.

## Order discharge terms (BD-007)

`conduct::DischargeTerm` requires a source, rule edition ID, nonempty half-open validity interval, clock,
and at least one explicit limit in minutes or drum revolutions. A producer-set source assumes the purchaser
was silent. A specification source carries its source ID. An explicitly stated zero limit is representable.

`check_sim_discharge` takes the original first-contact time, the matching event for a source-stated clock,
cumulative load revolutions, and an actual or forecast discharge. A release forecast charges both decision
latency and the remaining journey, including drum turns in each interval when the term limits revolutions.
Every declared limit is inclusive. The result reports physical and contractual age separately and gives
the remaining margin for each stated limit. A source-stated event may be forecast within the charged
release horizon. Its time and counter are both relative to the original first contact. Missing, expired
or indeterminate terms and actual overruns refuse 102. Predicted overruns refuse 101. Checked time
overflow refuses 169.

These calculations use synthetic observations. Order authentication, waivers, persisted load genealogy,
vehicle load limits and driver eligibility require separate evidence and checks.

## Evidence algebra and metadata admission (BD-006/BD-055 slice)

`claim` owns the eight-class partial order and NL-1 transform ceilings. The three middle classes
ModelledUncalibrated, Transferred and Elicited are incomparable; distinct pairs meet at Assumed. There is no
total `Ord` implementation. Arithmetic, aggregation and formula transforms cap at Derived; exact conversions
retain the input class; extraction caps at Assertion. Computed results have private fields, and a proposed
stronger stored label is refused.

`Evidence::leaf` accepts explicitly declared acquisition metadata. It does not authenticate the declaration;
source ingress must establish provenance before using observed labels. `Evidence::derive` computes class and
retains every ancestral origin, the latest availability and every support constraint. Model validation and
transfer support cannot disappear through copying or a broader child support. `ValiditySupport` and
`SupportPoint` use typed axes and exact inclusive intervals; missing coordinates never match a restriction.
`admit` checks support, synthetic/counterfactual origin, information cutoff and assertion decision inputs.
Shadow and Replay restrict effects without changing an observed record's origin.

`KnowledgeState` prevents a usable numeric rendering for every state except Known and Estimated.
`EpistemicSummary` combines evidence, assessed states, calibration and requested use and lists every failed
condition once in the plan's declaration order. Its risk-presence input means the caller has already validated
one complete UnmodeledRisk wrapper; this module does not fabricate one. A metadata grade grants no execution
permission. The CLI's descriptive synthetic assumptions always remain non-decision-grade.

Refusals 200, 201, 202, 206, 207, 208, 404 and 407 belong to this core slice. The minted `ids::ClaimId` is not a
content hash. Metadata validation alone does not close BD-006, BD-055 or GATE-CLAIM-01.

## One claim as a record (GATE-CLAIM-01)

`claim_record` holds a `Claim`: what is said, about what, by whom, read where or made from which claims, and who may read
it. Its id is the BLAKE3 hash of its canonical bytes, in the domain `org.frankenconcrete.claim.v1`.

- No call sets a class. A reading has the class of its acquisition, and `derive` computes every other with NL-1. An
  agent's own word stays an Assertion, and what words mean is at most Elicited (201).
- `derive` keeps the inputs' ids, every disclosure under them, every restriction on readers and every support. None of
  its times is earlier than an input's.
- `adopt` records a decision to use a claim. `may_be_called` refuses a higher class that rests on it (203). A claim that
  does not say what its model leaves out (`with_risk`) cannot be adopted (402).
- A claim that nothing was found says how good the search was. `says_none` gives the share that the search finds, and
  refuses 209 when nobody looked, when the look could not have found it, or when nobody knows. No mass and no words are
  derived from such a claim (207), and no derived claim says more for the search than the best input does (209).
- `holds_at` refuses 208 outside any support and for a use that does not say where it is. `visible_as_of` refuses 206
  for what came later than the decision or the journal's end.
- `replacing` names the claim that this one corrects, which stays as it is. It must be about the same subject, measurand
  and period (164).
- `verify_against_source` makes a second claim, which says what stands at a place in a pinned file and whether that
  agrees. A blank locator, method, reviewer or uncertainty refuses 232. A newer file makes the check stale. It holds
  where the claim holds. A look that could not have told anything checks nothing (209).
- `independent` refuses two claims that rest on one disclosure (243). The caller states which disclosure a reading
  belongs to, and answers for it.

### A claim on one day

`claim_day` computes a `ClaimAssessment` from a claim, a day and the records that came after the claim: checks, newer
claims, decisions and calibrations. Only what was known by that day counts, so a later record never changes an earlier
assessment. Its `digest` (domain `org.frankenconcrete.claim-assessment.v1`) is what a decision keeps of what it saw.
Nothing sets the colour or the state; there is no function for it.

- The state is `Stale` once a claim has taken this one's place, else `Conflicted` if the last check found something
  else in the source, else `Unknown` for "none found", else `Known` for a class of at least Derived and `Estimated`
  below. Of two checks at one moment the one that disagrees counts.
- The plan leaves open what a colour is. Here it is the evidence class under which the value may be shown: the claim's
  own, at most ModelledUncalibrated once the claim did badly against outcomes, and none while its state permits no
  number.
- `may_be_used` asks every guard about one use of a claim and returns the assessment or a `Refused`. It gives no
  permission to act. `Refused` puts the failures into the plan's fixed order of guards, each code once: the first is
  the refusal, and `also` holds the rest. Within a guard, and for codes that no guard raises and that come last, the
  lower number is first.
- 206 comes before a claim could be known, 160, 164 and 405 for a use as another quantity, 208 outside its support,
  407 for a synthetic claim about the real world, 209 for an absence without a search that could have found something,
  and 211 for readers who may not read it. To decide by a claim it must also tell its risk (402), be known or
  estimated (207) and be more than an assertion (202).

### The bytes

The bytes are `FMT-CLAIM-1`. They leave out four fields of plan §7.4: the family and the additivity follow from the
measurand, and the representation and the determinism class have one value each so far. A claim with another value
needs a format with another number. `tools/twin/kiln_claims.py` is a second implementation. Nothing here opens the
source file: `xtask check-claim` and `xtask check-reg-notice` do that for theirs.


## Matched acceptance-scope floor comparisons

`acceptance::compare_at_acceptance` matches project, continuing family, protocol identity/version, criterion
and FCR rule editions, specified strength, age/tolerance, specimen geometry/cure/lab/method, sampling point,
and common population/time support before reusing `required_average_strength` for both documented records.
It preserves original counts, sample factors, both formula branches, exact floors and margins, governing
branches and the signed floor delta. Differences are always reference minus candidate, including negative
results when the candidate requires a higher floor.

Mean-only or no-record requests, contradictory use of a claim identity, invalid common scope and unmatched
scopes refuse 111. Documented sample-count factors retain the existing 115 refusal for unsupported counts;
strength admission and checked arithmetic retain their existing typed errors. Only the bounded Sim formula
calculation is exposed; this function does not treat matching deterministic floors as equality of stochastic
acceptance probabilities.

An optional `CementResponseAssumption` derives exact signed equivalent lb/yd³ and nominal USD/yd³ only from a
supplied positive common response and a coherent nonnegative nominal price/year. A missing response or price
does not acquire a default. No recipe, actual material savings, probability equality, record authentication
or protocol admission is inferred. This adds no dependencies or stochastic simulation and uses a fixed
two-record workload. Full matched-probability/ICC evaluation and `GATE-QC-MATCH-01` remain open.

## Exact matched risk under supplied finite joint laws

`acceptance::match_acceptance_risk` accepts a `RiskMatchRequest` with two `RiskMix` values, each retaining
the existing documented acceptance scope and dispersion record, plus a `FiniteJointLaw`. This Sim-only
calculation matches the complete scope before comparing any probability. A non-Sim call refuses 401.
Each law pins a supplied mix version, law identity, evidence reference and identical chronological sample
schedule strictly inside the common half-open population support. Reusing one law identity with
contradictory content refuses 111; path order alone does not change law identity or results.

A `JointTestPath` is a complete series of signed psi offsets and a strictly positive exact probability.
Each law contains 1–1024 paths, 1–128 tests and at most 32768 offsets. Weights must sum exactly to one,
path labels must be unique, and each test position must have exactly zero expected offset. No
renormalization, independent resampling, Gaussian approximation or unlisted-path extrapolation is allowed.
Malformed or oversized laws and invalid probability targets refuse 111; checked arithmetic retains 172.

Each path's critical mean is the maximum of its individual-test thresholds and all overlapping three-test
average thresholds, using the same canonical individual criterion helper as ordinary acceptance. The
weighted threshold quantile is the smallest location meeting the positive target probability, which must
not exceed one. The returned mean is the maximum of that quantile, the existing documented required-average
floor and the lower bound ensuring every supplied physical strength is nonnegative. Supplied model
variability never substitutes for the documented sample standard deviation in that conduct floor.

`FiniteRiskTarget` retains the quantile, probabilities immediately below and at it, physical bound, achieved
probabilities, target overshoot, all binding bounds and stable path-label-ordered thresholds. Whole-series
individual deficiency, rolling nonconformance and their intersection are retained separately, avoiding
double counting. Dependence diagnostics retain per-position variances, variance of the series average and,
when defined, average pair covariance/correlation and a variance-equivalent effective count. These model
diagnostics neither assert exchangeability nor count independent calibration units.

The two sides share a minimum target, not a guarantee that discrete achieved probabilities are equal.
Optional common cement response and price assumptions apply to the signed required-mean difference,
independently of the retained documented-floor difference. This bounded exact conditional calculation
does not authenticate records, calibrate the supplied laws, qualify a mix, issue acceptance, establish
actual savings or close the complete empirical/sealed-world `GATE-QC-MATCH-01` obligations.

## Individual low-strength investigations (BD-015/BD-059 slice)

`acceptance::StrengthInvestigation` opens only for an individually deficient, validated immutable test in Sim.
It pins protocol/version, graph, test and element, preserves the original test, and derives branch applicability
from retained outside findings. Validity review is mandatory. A confirmed low result requires element-scoped
structural calculation; a significant-reduction finding requires cores. Comparative NDT is optional. An outside
core disposition can require additional tests or remediation. Closure requires every applicable mandatory node
and a distinct, explicitly recorded closing determination. Invalidating a test retains its original result.

`ScopedDetermination` requires evidence and rationale and binds the complete case scope plus branch. Every
referenced calculation or core report must occur in its determination. A determination ID cannot be rebound
within a case. All failed transitions leave the case unchanged; repeated identical transitions are idempotent,
including after closure. Findings and nodes cannot be mutated externally, and new findings cannot replace old
ones. `Closed` describes completion of the toy procedure, never structural adequacy or acceptance.

`CoreAssessment` is separate from standard-cured `StrengthTest`. Exactly three distinct in-place cores give an
exact mean, minimum and separate inclusive 85%/75% predicates. All observations remain retained. An investigation
refuses changed scope or specified-strength basis, acceptance-specimen reuse, missing core reports, out-of-order
branches, skipped mandatory work and conflicting determinations. Arithmetic never chooses a disposition.

Means try a sorted exact sum before an exact centered fallback, preserving complementary fractions and equal
maximum-size observations without rounding. This remains bounded i128-component evaluation: if both working
paths overflow their reduced components, refusal 172 is returned even if a wider accumulator could represent
the final mean. Source observations retain their original order.

This graph is deliberately bounded to the individual-deficiency path. It does not provide authenticated issuer
admission, global case deduplication, durable case storage, arbitrary graph interpretation, statistical confidence
intervals, consequence draws or automatic economic exposure posting. It does not close the complete BD-015/BD-059 gates. The example
`strength_investigation` exercises both calculation-supported no-core closure and the explicit core route.

## Confidentiality labels (P2 §7.3 ADR-CLAIM-08; GATE-CONF-LATTICE-01 toy)

`conf::ConfLabel` is a product label: a set of compartments (tenant, firm, desk, a desk's customer) and a set of
restriction tags (MNPI of an issuer in a window, CBI of a source, personal data, an embargo), plus the origins it
was joined from. `flows_to` is the order (both sets subsets) and `join` is set union, so every pair of labels has a
least upper bound and `readers(a ∨ b) = readers(a) ∩ readers(b)`: no join adds a reader. `readers` is computed
against a caller-supplied `Directory` of compartment members and restriction clearances over a principal
universe; a compartment or restriction the directory does not list admits nobody, and the empty label admits
the whole universe. `restricted_population` is P3C ADR-FENCE-08's predicate: any tenant, desk or customer
compartment, or any CBI restriction.

`join_fenced` is the Fence's join (P3C §22.6) and refuses 702 when the result holds two firms' private compartments.
`lower` raises a label freely (it is a join) and lowers it only under a `Declassify` act whose `from` and `to` carry
the same compartments and restrictions and whose reason is not blank; otherwise it refuses 408. Refusals 408 and 702
belong to this slice.

The plan names `LabelOrigin`, `ReasonId`, `DeclassifyScope` and `ReaderSet` without fields; here they are opaque
references, a reason string and a set of principal references. This toy does not attach labels to claims or
receipts, enforce them at ingest or release, verify that a `Declassify` authority holds that power, refuse 211 or
212 at release, or keep P3C's release ledger.

## Three-valued regulatory applicability (P3C §23.3–23.5 ADR-REG-02; GATE-REG-05 toy)

`status` holds the closed `IndeterminateReason`, the Kleene `Tri` with `and3` and `or3` (of two Indeterminate
operands, the first one's reason is kept), and `binds_of`: the OR over paths of the AND over each path's
conditions, Indeterminate (`missing_facts`) for an empty path or no path. `Obligation::binding_at(valid, record)` is
a pure function of the obligation and both times. A `Condition` reads only the inputs recorded at or before the
record time and keeps them distinct: a repeal or vacatur is false from its effective date; a verified stay is false
within its period and an unverified one is Indeterminate (`stay_scope_unverified`); absent evidence is
Indeterminate (`missing_facts`); the latest recorded effective or final stage is true from its date and false
before it; a later recorded stage that ends the instrument (vacated, repealed, withdrawn, superseded, voluntary) is
false from its own date and changes nothing before it; planned and proposed stages never make a condition true and
enter `watch`. An `AccruedDuty` path is false
outside its period. An enforcement pause sets `enforcement` only. Dates in another calendar are incomparable and
give `missing_facts`.

This toy folds each `StatusFact`'s validity into its input's date, reads a stay's scope as its period and uses
opaque instrument references. Obligation classes and `EvidenceState` are M1 work (P3C §23). It emits no refusal.

## How far a rule has got, and what binds because of it (P3C §23.3 ADR-REG-01, -02; GATE-REG-01, GATE-REG-02)

`instrument::Instruments::read` takes the table of `tools/twin/status_table.py`. It refuses, with a text and no code, a
table that names no real day, an unknown stage or a condition that is not there. `status` gives an instrument on a
day by what was known on a day: the stage, the changes that count, what is pending, and how each duty binds by
`status::Condition`.

- What is pending never changes `binds`; it stands in `watch`. Only a `Supposed` action does, and only by ending the
  conditions that the table says it would end.
- A pause in enforcement stands in `paused` and leaves `binds` as it is.
- A later word on a day replaces the earlier one from the day on which it could be known. Before an instrument's first
  day it has no stage and every duty is `Indeterminate(MissingFacts)`.
- It does not check the documents, says nothing about compliance, and emits no refusal.

## Whose rules on safety count at a workplace (P3C §23.3 ADR-REG-05, INV-REG-7; GATE-REG-03)

`jurisdiction::claim` reads the agreement of March 29, 1979 between MSHA and OSHA. Its inputs are the work, whether
the place lies on mine property (a `Tri`), and for a concrete plant the side of its stockpile. The output is the
agency and the clause that says so. A fact that is missing gives `Indeterminate(MissingFacts)` and no clause; a case
that the agreement does not settle gives `Indeterminate(Classification)` and paragraph B.8, on who settles it.

- `admits` refuses the fields that name an owner or an industry code (150). They are no inputs of `claim`.
- `JurisdictionClaim::agrees_with` compares the agency that somebody names. It refuses 151 where the facts that decide
  are missing.
- It is a reading of the agreement and no agency's decision about a site. It knows no state's own program, no later
  arrangement between the agencies and no rule for construction. It says nothing on whether a place meets a rule.

## The UnmodeledRisk wrapper and Good–Turing admission (P2 §7.3 ADR-CLAIM-06; GATE-UU-01 toy)

`uu::UnmodeledRisk` holds one or more typed components (`RefClass` ε, `MissingMass`, `StressBound`, `SetValued`,
`FlipMargin`, `NotDecisionRelevant`) under a `CombineRule`. A wrapper with no component refuses 402, and a
`NotDecisionRelevant` whose robustness check did not run and pass refuses 236. `render` gives one line per component
after the rule, and `verify_rendered` refuses 402 for a rendering that drops one. `mass` sums ε and registered bounds
capped at 1 under `UnionBound`, takes the largest under `MaxOf`, and gives none otherwise. `good_turing(n, n1)` is
n1/n. `admit_missing_mass` admits a `MissingMass` only with a registration for its taxonomy (OPEN-CLAIM-2: none is
registered by default, so none is admitted), a stationarity check that ran and passed, every observation under the
declared taxonomy edition, and at least the registered `n_min`; otherwise it refuses 235. Refusals 235, 236 and 402
belong to this slice. References are opaque and a stress bound is text; the wrapper is not yet attached to claims.

## Recorded external determinations (P2 §7.3 ADR-CLAIM-11, INV-CLAIM-7; GATE-DETERM-01 toy)

`determ::ExternalDetermination::record` records an approval, qualification, acceptance or clearance issued by a party
with that authority; an agent or service issuer, an unverified source or an empty validity refuses 233, so a model's
suggestion cannot mint one (`ModelAssessment` is a separate type). `Recorded::applies(use, at, record)` refuses 234
outside the exact scope, subject version and conditions, outside the validity, for any `Dispatch` use, and after a
revocation that is effective at `at` and recorded by `record`; the historically valid record survives. Every
`to_json` rendering states `issued_by_fc: false` and carries the eight hard-false flags. Refusal 233 belongs to this
slice; 234 is shared with the acceptance slice. Signatures and `VerifyAgainstSource` acts are referenced, not checked.

## Identity evidence scoring (P2 §9.3 ADR-ID-08, §9.6; GATE-ID-CONF-01)

`identity::score(items, facet, at, dispositions)` is P2 §9.6's one normative formula. A supporting item contributes
`w·s·exp(−age/τ)`, aged from its original observation, or `w·s` with no τ; a contradicting item contributes `w·s`,
undecayed, until a reviewer's `Disposition` recorded by `at` supersedes it. Within a provenance cluster only the
strongest item counts. `c_for` and `c_against` are `1 − Π(1 − ε_k)` over supporting and contradicting clusters, and
`score = c_for·(1 − c_against)`. Inputs are exact (rational weights and strengths, τ a `Span`); `c_against` is exact,
so `Conflicted` (`c_against ≥ 2/5`) is decided exactly. The decay needs `exp`, so the module is a registered float
kernel (INV-UNIT-2): `c_for` and the score are computed in f64 and leave as half-even `QuantizationEvent`s at 12
places. A decaying score more than 10⁻⁹ below 0.30 is `Stale{since}` (since found by bisection), one within 10⁻⁹ of it
`Indeterminate`, and otherwise the facet is `Known`. Scores are `Heuristic`, never probabilities, until
GATE-ID-CAL-01. Weights, strengths and τ are the caller's (the plan's ASSUMED values). `IdLink`, `IdResolution`, Tier A
shipping and calibration are later work. It emits no refusal.

## Twin identifiability (P5B §34, INV-TWIN-7; GATE-TWIN-IDENT-01 toy)

`twin::Problem` holds finite nonnegative plant bounds and supplied disclosures (linear operators with a value,
a nonnegative noise variance, zero for an exact identity, and a provenance cluster). `bound_model(c)` compiles
`0 <= x <= capacity` and exact disclosures into the existing zero-dependency exact linear solver. Positive-noise
observations remain likelihood inputs; they never become exact physical equalities. The model supports 1–32
plants, at most 128 supplied disclosures, and at most 128 inequalities after deduplication. Row origins name
plant positions and provenance clusters, in deterministic order.

`bounds_with_budget(c, max_pivots_per_endpoint)` uses at most two linear solves, each with its own explicit pivot
limit. Completed bounds carry independently verified optimal certificates for `c` and `-c`. An inconsistent
physical feasible set returns a verified Farkas proof and no identifiability status, including when `c` lies in
the observation row space. Interruption retains certified endpoint progress and any independently verified
feasible incumbent/dual bound; it never reports a complete interval or identified status. `verify_bounds` checks
both proofs and all claimed values/status against the original problem without optimizing again.

After certifying a nonempty feasible set, `identifiability(c)` comes from the operators alone, in exact rationals:
`IdentifiedFunctional` when `c` is in their row space, `UnidentifiedDirection` with a nullspace basis when every
operator annihilates `c`, and otherwise `PartiallyIdentifiedSet` with its exact feasible bounds. The compatibility
entry point permits 4096 pivots per endpoint and reports `BudgetExhausted` rather than returning an unproved
status. A noisy observation can identify a parameter statistically while its exact feasible-set interval stays
wide; `IdentifiedFunctional` does not authorize rendering it as a measured point.

`contraction(c, prior)` remains the separate prior-relative diagnostic `Var(post)/Var(prior)`: a registered float
kernel (INV-UNIT-2) with quantized output and no influence on the data status or identified bounds. Its admission
checks physical feasibility and exact covariance symmetry/positive semidefiniteness. It remains a Gaussian
diagnostic, not a box-truncated posterior. Disclosures from one cluster are fitted once; conflicting coefficients,
values **or noise variances** refuse with `TwinError::ClusterConflict`, independent of input order. Negative
capacities/noise, malformed dimensions, exceeded model limits, invalid priors and arithmetic/proof failures have
typed errors. The CLI maps malformed supplied models to 455, arithmetic overflow to 172 and bad proofs to 453.
The EnSRF, authenticated source/scope admission, real observations, calibration and the rendering guard remain
outside this bounded BD-063/BD-072 slice; the `capest` measure wrapper is documented separately below.

## The twin's capacity estimate (P5B §34.4, ADR-UNIT-08, GPR A06; GATE-TWIN-CAPM-01)

`capest::CapacityEstimate` is never a bare number: P2 §8.7's one `CapacityMeasure`, an interval of exact rationals in
that measure's units, its `IntervalSemantics` (PosteriorCredible, IdentifiedSet, Frequentist, Disclosed), the
posterior digest kept apart from the definition, the twin's `DataIdentifiability`, an optional
`PosteriorContraction` (none without a prior), `EmpiricalCalibration` and the vintage span. Three twin paths check the
measure where a figure enters or leaves: `ingest` (a disclosed figure into a plant's slot), `CapacityEstimate::export`
(a period total becomes an instantaneous rate only through the source's stated operating calendar) and `identify`
(plant bounds and disclosures into `twin::Problem`, then the twin's identifiability). A figure that cannot stand
where the slot requires refuses 166 (another product or kind), 162 (another ton basis, never silently scaled) or 171
(another period, operating calendar or source scope, or a period total offered as a rate with no calendar); `identify`
returns the twin's own `TwinError` apart from these. It emits no new refusal. Not built: the EnSRF posterior, sealed
worlds, FMT-TWIN-1 and `evidence_class` (its type lives in `claim`, which leaves this crate at M2).

## The consequence-cache key (P4 §27.9, GPR EM-04; GATE-POST-03 toy)

`cachekey::ConsequenceLaw` is the complete conditional law and evaluation contract behind a money-valued consequence:
outcome-family version, exposure state, policy continuation, ICC, tail family, serial dependence, cure conditions,
lab-bias member, time basis, discount, currency, specification and rule editions, cap and coverage terms, consequence
cost, μ, s, N, and the Monte Carlo algorithm and accuracy contract (structured parts as opaque references, scalars as
exact rationals). `key()` is the domain-separated digest of all twenty fields; `trigger_key()` digests only the
thirteen a trigger count depends on. `TriggerCountCache` holds `TriggerCounts`, never money, and
`ConsequenceCache::value_counts` turns counts into money only under the full key of the law being valued.
`ConsequenceCache::get` under a key other than the law's full key, counts from another trigger-count law, and a
second different value under one full key each refuse 639 and quarantine the receipt. Refusal 639 belongs to this
slice. It values nothing itself: the caller supplies E[L].

## The economic boundary (P4 §27.9, ADR-GYM-22, GPR EM-19; GATE-ECON-01 toy)

`boundary::GroupLedger` holds one group's actual payments, each with its date, discount factor, entity and class
(`Flow`: operating, investing, unlevered tax, the registered tax shield, debt draw and repayment, interest, fees, owner
contributions and distributions, intra-group transfers), and its non-cash inventory movements. `value` reads it at the
anchor (d = 1) under `EconomicBoundary::EnterpriseValue`, the default objective: the present value of operating,
investing, tax, tax-shield and fee payments plus the terminal holdings at their continuation values; or under
`EquityValue`, the reconciliation view: terminal equity after all liabilities (group cash carried forward on the curve,
plus holdings, less the debt principal outstanding), less the present value of owner flows. Borrowing adds cash and an
equal liability, never value; a purchase then consumed counts once; an intra-group transfer moves entity cash and
never group cash. `reconcile` gives both views and the debt's NPV on the ledger's curve, which is exactly their
difference (0 for debt priced on the curve). A date outside [anchor, horizon] or before an earlier event refuses 169;
a second factor for one date or another monetary basis, 161; a payment whose sign contradicts its class, a repayment
of more principal than the group owes or a holding driven below zero, 606; a holding with no continuation value, 641
(no caller-supplied terminal value). Refusal 641 belongs to this slice. It does not compute tax, accrue unpaid interest or value options.

## Exact economic exposure lifecycles (BD-054)

`econ::ExposureBook` replays additive contingent losses through recognize, remeasure, partial settlement,
full settlement and release.
An immutable `ExposureKey` binds the subject, typed loss component, nonempty half-open covered period and
party/project scope. Its content identity excludes the recognition date, valuation, causal act and CLI alias.
A second recognition of the same or overlapping subject/component/party period refuses 633, including after
settlement or release. Distinct components, parties/projects or disjoint periods provide structural disjointness;
a later act concerning the same exposure remeasures it instead of creating another charge.

Valuations use `ExactMoney`, a reduced rational number of monetary quanta retaining currency, price year and
price basis. Actual payments use lattice-valued `Money` and distinct immutable cash IDs, dates, entities,
classes and exposure owners. Each event supplies a positive `DatedDiscount`, normalized to one at the book
anchor. A date cannot acquire conflicting factors. Negative rates are permitted; no monotonicity is assumed.
Payment PV uses each payment's actual date, not the later settlement date. Off-lattice PV stays rational;
conversion to cash refuses 173 unless already exact.

Every accepted path maintains the exact identity:

`recognized PV + remeasurement deltas + release deltas + settlement residuals = actual cash PV + open liability PV`.

Recognition and remeasurement never create cash. Settlement posts actual cash PV minus the previous liability
PV and closes the exposure; release reverses that liability without a payment. `PartiallySettle` records one
or more actual payments together with an explicit `remaining_value` of the unpaid loss at the event date.
Its posting is actual cash PV plus remaining liability PV minus previous liability PV, accumulated with the
settlement residuals. The new estimate excludes the attached payments; it is never inferred by subtracting
cash from an old estimate. The exposure keeps its original identity and stays `Open`, even at a zero current
estimate: a conditional valuation of zero is not evidence that the economic lifetime has ended. Later
partial payments, remeasurement, full settlement or release operate on that same identity. Release reverses
only the remaining liability and preserves every already-recorded payment.

Complete histories retain the
before/after liability, delta, dated cause and actual cash links. Event chronology, future causal inputs, reused
cash, wrong exposure ownership, monetary axes and arithmetic are checked before any book state changes. A
refusal or overflow leaves exposures, cash, totals, causes and discount-factor registrations unchanged.
Partial settlement applies the full settlement cash rules: at least one supplied payment, each dated from
the previous valuation through the current event inclusively, unique cash identities, and matching monetary
axes. A negative or incompatible remainder refuses before publication. An empty payment list must instead
use remeasurement or release.

Behavioral tests include 10,000 deterministic varied-date paths, multi-project lifecycles, recognition-date
invariance, multiple payment dates and atomic refusals. FX-DISC-01 gives exactly 2000/11 USD for a 200 USD payment
discounted by 10/11, including its fractional monetary quanta; the erroneous 100 + 100/1.1 convention is rejected
by the known answer. The installment known answer recognizes $100, records $30 at discount 0.95 while valuing
the remaining $80 at discount 0.9, then closes with $90 paid at discount 0.85. It retains one exposure and
exactly $120 cash, $105 cash PV and $5 settlement residual. A two-installment sweep confirms that changing
interim remaining-loss estimates changes the posting decomposition, never fully settled cash value.

This is a supplied-input Sim kernel. It does not authenticate economic facts, grant sealer access, infer a
consequence law, compute enterprise/equity value, or automatically connect the acceptance graph to exposures.
Allocation, supersession, alternative/nested losses, shared caps and signed recoveries
remain outside this additive lifecycle contract. BD-054 and the full economic gates remain open.

## Registered quality-series reporting and case continuity (BD-066 / BD-030 bounded slice)

`acceptance::season::replay` accepts one immutable Sim protocol, half-open sampling-season support, an
explicit observation cutoff, the complete registered `TestPlan` roster, and any complete supplied reports.
It admits at most 512 tests and 8192 assigned specimens. Every report must retain exactly its registered
protocol and plan. Duplicate tests, samples or specimens, unsupported modes, changed protocols, out-of-support
plans and overflowing report horizons refuse. The roster's authenticity and completeness are supplied
assumptions; this pure replay does not establish an append-only external history.

The replay orders the complete roster by sampling time and test identity. A test becomes observable when
the last of its retained specimen reports arrives. Future outcomes and arrival timestamps are absent from
observed results. Missing tests remain `Pending` through their inclusive report deadline and `Overdue`
afterward. They are never assigned an outcome. Individual results may be evaluated while their three-test
window remains pending. A rolling window always uses exactly three adjacent registered positions; removing
an unreported middle test cannot make its neighbors consecutive.

Report deadlines include the actual first-contact clock, protocol age, tolerance and reporting lag. The
season's report horizon is the maximum of those deadlines and season end. It is a forecast bound, not a
truncation rule: late reports remain admissible and retain `beyond_lag`. `ReportsComplete` means every
registered report is visible, and does not close investigations or settle economic losses.

Individual deficiencies and connected low-trend episodes have separate `QualityCase` records and initial
obligation sets. Every trigger is dated by its actual report availability. An extending window preserves
the original case identity. A newly observed window connecting existing trend cases keeps the oldest
opening-time/identity, emits a merge event and preserves the retired identities as chronological aliases.
`resolve_case` follows alias chains. A connected trend has one process-correction case, never one case per
overlapping window; it does not acquire an investigation, cores or remediation merely because it is low.

The seven-test known answer reports tests 1–3 and 5–7 first, producing two independent trend episodes. The
late fourth report exposes the intervening registered windows, merges the episodes and leaves one case
with five windows and seven tests. The former right-side case remains resolvable. Tests also compare 128
complete-series scenarios with the existing criterion evaluator and batch episode builder, and exercise
90-day reporting, missing reports, future-data independence, identity reuse and checked-clock overflow.

This capability records initial procedural obligations only. It does not interpret arbitrary graph
editions, authenticate authorities, resolve case branches, infer a consequence law, settle economic cash,
provide sealed worlds or issue acceptance. The full quality-season promotion and exposure gates remain open.

## The source registry (BD-095, BD-106)

`source_registry` reads the text of `registries/sources.toml` with `toml`, a strict reader of the few TOML forms that
the registries use. `Registry::parse` returns the terms pages, quoted clauses, sources and labels, and refuses a row
that cites a page, clause or source which is not listed. `SourceRow::right` gives what the terms say about one
operation, by the rule of `source_rights`. The module takes text and opens no file, so it cannot tell whether a quote
stands in its page; `xtask check-rights-ev` checks that, with the same functions.

## Source-rights admission (BD-003 bounded slice)

`source_rights` implements the nine-operation matrix and inherited obligations from plan section 33.
A `SourceRights` record freezes one supplied catalog key, complete operation matrix, work kind, terms
SHA-256 reference and confidentiality label. Omitted operations remain Unknown. Missing terms make
permissions beyond Access Unknown; explicit denials remain denials. Catalog keys are distinct from
ledger-admitted SourceIds and do not claim real source identity.

`LicenceObligations::derive` retains the complete transitive ancestry, unions obligations by original
source and joins confidentiality labels. Exact repeated sources are idempotent; conflicting records
under the same key refuse 222. The operation-specific meet preserves every permission requirement:
one ancestor's grant never satisfies another's. Grants bind source, operation, terms and their
reference. A permission does not turn Unknown or Denied into Granted.

`audit` returns a structured report containing all violations. It checks use purpose, the matching
publication kind, notice preservation, share-alike scope, declared cache age, credential names,
contract acknowledgments and confidentiality independently. Produced-work publication does not
inherit a derived-database-only ODbL requirement, but still carries its notice. A commercial internal
analysis remains commercial. No tier is accepted as authorization. Grants and all supporting
references are supplied declarations, not authenticated authorities.

Invalid declarations/derivations use 172 (bounded size), 204 (empty ancestry), 222 (conflicting source
identity), 250 (invalid source key) or 253 (malformed terms/obligations). Audit findings use 211/212 for
confidentiality/CBI flow, 253 for prohibited or ungranted non-matdb use, 548 (`MatdbRightNotPermitted`,
`IR-27 F09`) as the sole rights refusal for matdb packs (`is_matdb_pack = true`), 254 for incompatible
ODbL derived publication, 256 for an absent declared credential, 258 (`SuppressedOrCbiImputed`) when a
`CellValue::Suppressed` or `CellValue::CbiWithheld` cell is coerced to `Observed`, 274 for a dropped
inherited notice and 275 for an unknown non-matdb operation. The report distinguishes a successful audit
from an admitted use; neither runs the requested source operation.

Tests cover all 125 three-ancestor meet combinations, transitive and duplicate lineage, distinct
permission requirements, exact permission scope, independent confidentiality, operation-specific
denials, missing terms, ODbL produced-work and derived-database cases, commercial purpose, notice
loss, cache boundaries and input validation. This is the reusable admission kernel. It does not fetch
sources, authenticate terms/grants, enforce a mirror or export boundary, manage credentials, verify
complete real ancestry, or close BD-003 and its full integration gates.

## Source availability, clocks and first-print support

`source_availability` checks one supplied source reporting cycle with separate regulatory-effective,
reporting-deadline, expected-publication, successful-fetch and observed-release clocks. Publication-delay
policies must be recorded before the deadline and history cannot predate that policy. A deadline alone
changes neither publication nor lifecycle. Failed HTTP/API/schema responses never prove zero; a true zero
requires explicit evidence. Ordered history retains missing publications, failures, window expiry, confirmed
access changes and late releases. Confirmed discontinuation or an effective recorded repeal stays retired;
late publication can recover a window-expiry retirement without deleting its history. Historical reads use
only events recorded by the requested time and the effective date of a repeal.

Archive availability is AuthenticVintages, bounded Partial coverage with explicit ordered gaps, or
ProspectiveOnly with an exact start. Support is nonempty half-open UTC intervals. Historical coverage cannot
exceed the audit date; an audit must be available by the requested cutoff. Supplied captures always undergo
support, first-print and publication/capture/cutoff checks, even with an authentic historical archive.
Prospective support additionally requires an actual first-print capture published since collection began.
Source retirement never deletes historical archive support.

Availability assertions retain the source, facet, searched catalog digest, search time, exclusions and exact
coverage in [0,1]. A NoComprehensiveSeriesFound or SparseOnly claim is confined to that search scope.
Canonical immutable bytes use domain-separated BLAKE3. Revisions must supersede the current source/facet
head with a nondecreasing search time; exact retries retain the original bytes and cannot roll the head back.
History and assertion collections are bounded at 4096 records.

These checks emit 276 for invalid clocks or misclassified responses, 277 for an unscoped or invalid assertion,
and 278 for archive overclaim. All proof, policy-registration, capture and source metadata is supplied;
cryptographic authentication, network retrieval, durable source catalogs and forecast-skill admission remain
outside this kernel. Core fixtures exercise clock separation, error/zero precedence, ordered recovery,
repeal timing, partial-gap boundaries, prospective capture and immutable scoped supersession.

## Numeric profiles and cross-ISA fixtures (P2 §12.2–§12.5; GATE-NUMPROF-01 toy)

`numprof` owns `DeterminismClass` (`Exact`, `BitwisePortable`, `DeterministicPerIsa`, `ThreadVariant`),
`NumericProfile` (`FMT-NUMPROF-1`), canonical profile digest verification (`verify_certificate_profile`),
portable float canonicalization/reduction helpers (`canonicalize_float`, `sum_sequential`, `sum_pairwise`),
threshold-adjacent exact re-checks (`decide_threshold`), and the `FX-NUM-PROFILE-01` failure-mode fixture suite
(`run_fx_num_profile_01`). Missing or all-zero profile digests refuse `FCONC-REF-241` (`NumericProfileMissing`,
exit 8), profile digest mismatches refuse `FCONC-REF-222` (`DigestMismatch`, exit 8), and `ThreadVariant`,
inconsistent `BitwisePortable` profiles (FMA enabled, platform libm, non-portable float rules), `NaN`, or a
claimed class exceeding its profile refuse `FCONC-REF-220` (`DeterminismClassExceeded`, exit 8). A
`DeterministicPerIsa` profile replayed on a different target returns `DifferentIsaNotRelabelled` and is never
relabelled `BitwisePortable` or `Exact`. M1 `fconc-world` kernel profiles remain later work (BD-069).


## CI-10 leakage-reconciler qualification (`KILL-CONS-1`, `FX-KILL-CONS-01`; P2 §12.5)

`kill_cons` evaluates `FX-KILL-CONS-01` using pure exact [`units::Rational`] arithmetic (zero floats).
Absence of a tenant qualification export returns `KillCons1Verdict::NotRun { reason: "no_tenant" }`
(`IR-27 F24`, `IR-28 G08`). When the 90% LCB of CI-10 residual noise exceeds `1/100` of monthly cement usage,
`evaluate_kill_cons_1` returns `KillCons1Verdict::InsufficientEvidenceRecord` (`ie_only = true`,
`kills_fired = 0`, `other_quarantines = 0`), refusing attribution for `(tenant, plant, period)` while shipping
the money chain and raw unattributed residuals with a separating measurement in `next_action`. When the 90% LCB
is at or below `1/100` (even if the point estimate exceeds `1/100`), it returns
`KillCons1Verdict::NoRecordNextPeriod`. `assert_reconciler_conclusion` refuses `FCONC-REF-409`
(`NoValueFromInconclusive`, exit 3) if any receipt asserts "no value" from an inconclusive or IE outcome.

## Solver verified-gap admission (`ADR-ATLAS-04`, `FCONC-REF-452`; P5A §31.6; BD-060)

`solver::check_verified_gap` verifies exact rational relative optimality gaps (`|incumbent - verified_bound| / max(|verified_bound|, 1)`)
against a problem family's registered maximum gap bound. Verified gaps strictly above the bound refuse
`FCONC-REF-452` (`GapAboveBound`, exit 4), directing the caller to label the incumbent `heuristic`.

## Sim dispatch reservations (BD-067, §19.3 and §22.4)

`reservation::ReservationBook` models hard commitments on fixed pools of reusable slots.
Each booking reserves its entire resource bundle across a half-open service interval. Admission
checks the peak simultaneous commitment in each pool. A contractual reservation can convert to
one order strictly before its deadline. Its allocation ID, quantities and service interval
survive conversion. Expiry releases all slots at the deadline. Cancellable allocations can
release their bundle before service starts. Exact event retries are idempotent. Failed actions
leave the clock and capacity unchanged.

This simulation covers firm orders and binding options. Soft-hold priority, economic settlement,
probabilistic demand and consumable material inventory require separate models.

## Paid reservation economics

`reservation::market` runs the reservation, award, expiry and competing firm job through the shared
`ReservationBook` on separate simulated paths for the same indivisible plant window. A non-refundable
option fee is cash collected at booking. Delivered revenue at booking is zero. If the contract credits
the fee, the projected delivery invoice balance falls by that amount upon fulfillment. If the option
expires, the entire window becomes available at the exclusive deadline.

The comparison reports exact expected margins at the supplied probabilities and the set of break-even
probabilities in [0, 1]. It supports endpoint ties, identical payoffs, and a conversion margin on either
side of the expiry margin. Monetary arithmetic respects the registered currency, basis and price year.

## Yield and cement reconciliation

`yield_audit` reconciles raw gross, tare and component weights, measured and reference densities and ticket volume.
Opening and closing stock uncertainty propagates through the period cement balance. Independent cement weights
must match the instrument-separation, plant, silo, period and exact load-coverage requirements. Missing independent
measurements leave the cause unidentified. All calculations use checked rationals.

## Whole-pour scheduling

`dispatch::plan` allocates complete pours from caller-supplied trip choices against plant, truck and pump
calendars. Frozen commitments consume the same book. Partial allocations roll back if later loads cannot be placed.
The bounded small-instance oracle compares complete schedules on served volume in cubic yards.

The bounded repair pass starts from the insertion result. It may rearrange one previously accepted complete pour
to admit a waitlisted pour. Each accepted move preserves immutable commitments and all prior admissions. The result
reports search truncation and a residual gap when the exact comparator is available.

`dispatch::plan_with_constraint` checks the entire tentative selection after assembling each complete
whole-pour chain. A refused combination backtracks to later alternatives. Retained pours participate in
every check; a repair exchange replaces both affected itineraries together. A shared driver or cumulative
duty constraint can therefore trigger a repair even when no plant, truck or pump occupancy overlaps.
The independent exact oracle applies the same deterministic schedule predicate. Invalid fixed work refuses
instead of being hidden by an empty selection. Constraint work has a separate bounded budget, and its
declared cost is included in the oracle's enumeration bound. Exhaustion reports a search limit, not a proof
of infeasibility. Seven regressions include independent tick/cumulative-work enumeration and driver-only
rerouting; the interface itself does not supply or authenticate a governing HOS rule.

## Supplied driver hours and jointly staffed routes

`hos::audit` evaluates a complete contiguous duty history and planned suffix using the fixed supported
2025 federal property-carrier profile. The supplied rule pin, carrier-day origin and 60/7 or 70/8 cycle
remain explicit; absent or unsupported evidence does not become a zero starting balance. Driving is checked
against daily rest, eleven-hour driving, fourteen-hour elapsed, eight-hour driving interruption and
carrier-day cumulative-duty clocks. Historical findings remain visible without permanently disqualifying
later driving after a supported reset. The decision clock uses no future duty segments.

Short-haul, ready-mix waiting and construction-restart eligibility are reported independently. Failure to
establish an exception does not forbid an independently established ordinary-rule path. Thirty consecutive
non-driving minutes can include other on-duty work under the ordinary break rule. Reporting-location radii
are supplied geodesic upper bounds, never road travel distances. Fixed thresholds cannot be enlarged through
input configuration; unmodeled rule editions and extensions do not silently receive relief.

`dispatch::drivers::prepare` binds original generated candidates to complete driver clocks and explicit
available OnDuty intervals before ticket/load/custody filtering. Stable natural identities retain the
original trip and route trace, preventing filtered indices or changed trip times from reusing a binding.
Selected trips replace only available on-duty work and preserve every fixed duty/rest interval. Both
outbound and return legs are driving, and the driver is occupied through the full truck itinerary.
Overlapping driver use and joint cumulative-clock failures withhold the complete combination. All selected
clocks are rebuilt chronologically, independent of pour insertion priority; no per-candidate HOS filter
assumes that exception eligibility is monotone.

Insertion, bounded whole-pour exchanges and the exact oracle share this complete-selection constraint.
Each resulting driver audit retains the actual reconstructed clock. An unused driver with unknown history
does not poison another driver's assignments, while invalid immutable future driving cannot be hidden by
waitlisting new work. All source and eligibility declarations remain supplied Sim evidence. There is no
operational release, jurisdiction discovery or general intrastate engine. Rolling continuity is described below.

## Scale checkweights

`yield_audit::calibration` estimates weighed cement from recorded indications using a scoped multipoint
inverse curve, instrument error bounds and elapsed-time drift. A replacement curve supersedes its predecessor.
Readings outside the active curve's load or effective-time range retain their raw evidence and prevent a
period-wide calibrated estimate. Independent weighing remains a separate comparison.

## Causes of a yield difference

`yield_causes::causes` takes the readings of one silo and fits them by least squares to two series: the book stock
(received, less batched, less other withdrawals) and the cement batched so far. If the scale shows 1 + b times the
truth, the deliveries lack a share s of their tickets and the cement weighs 1 + d times what its level is taken for,
the first coefficient is (1 - s) / (1 + d) and the second, divided by the first, 1 - 1 / ((1 + b)(1 - s)). So the
pattern that grows with the batching is b - s(1 + b), the sum of both faults, and a shortage of 1% also looks like
cement that is 1% heavier. Fresh concrete gives its extra water from its weight and air.

Ranges are Student's t at 99%. Where the errors of the readings last, the range is widened by the correlation k that
is left after the fit, and t counts n(1 - k)/(1 + k) readings. On simulated plants it holds the truth 99 times in 100
for independent errors, 97 where four fifths of an error are left a day later (43 readings), and 92 where nine tenths
are (22 readings).

Invariants:

- A pattern alone never makes a cause `Shown`. Only `ScaleTest` (scale, dosing), `DrawDown` (silo) and a water meter's
  count (field water) do, and `DeliveriesOrLosses` is never shown, because no measurement here separates it.
- One test shows the scale of its day. For the whole period the scale's error is taken to lie anywhere between the
  test and the range of the pattern, and the dosing follows from that. A scale that showed the same on a second day,
  at least four fifths of the period away, is taken at its test. One that was adjusted within the period is refused
  (171).
- A meter shows water only beyond its stated error, and rules it out only if the weight of the concrete leaves room
  for no more than 2 gallons beside it.
- A scale counts as off beyond 0.2% (one division at 500 divisions of load: NIST Handbook 44, 2.20, Table 6, Class III
  L), dosing beyond 0.5%, water beyond 0.3 gallons a cubic yard. The silo is ruled out if its density lies within 2%,
  and shown if it is surely off and its likeliest value lies beyond 2%.
- Where `kill_cons` refuses attribution, every state that rests on the readings is `Unknown`.
- All numbers are exact fractions of any length (`wide_lp::Long`); a square root is rounded up at the tenth decimal.

Refusals: 110, 171, 172 and 190, as `causes` documents them. Non-claims: a level sensor that drifts cannot be told
from a scale that is off or from short deliveries; two faults that cancel are not seen; a test shows the scale of its
day; nothing here is a finding about a real plant. That the levels are read at rest is the caller's to keep.

## Thermal maturity and curing applicability

`maturity` integrates a contiguous, logged thermal history by the exact Nurse–Saul relation. A calibrated
hyperbolic strength estimate requires supported mix, dosage, age, temperatures and moisture evidence throughout
the history. Elapsed thermal age remains observable when strength inference is refused. The estimate carries
the supplied calibration residual bound and cannot authorize a structural action.

## Route-to-trip expansion

`dispatch::routes` expands declared route durations, truck availability and load qualifications into finite trip
alternatives. It enforces payload, home-plant and shift limits and uses checked microsecond arithmetic for each
service phase. Trace records preserve generated times and filtering counts.

## Exact linear reference solver

`solver::lp` owns the small exact linear reference model available to the M0 CLI. The same types
back the public `fconc-solve` interface. Primal/dual equality, Farkas infeasibility and recession
certificates are rechecked on the caller's original rows. `solver::lp::rawmix` uses these certificates
for the declared dry-assay blend, and `Program::inspect` evaluates a supplied point independently of search.

`wide_lp` solves the same programs with whole numbers of any length when `solver::lp` outgrows `i128` on the way to an
answer that fits. Both choose rows and columns by the same rule; their answers, incumbents and refusals agree at every
pivot budget wherever `solver::lp` can answer. `wide_lp::verify` is separate from both tableaus and works on the
caller's original rows. No floating point is used. `solve` and `solve_wide` refuse an answer that does not itself fit
two `i128` with 172. `solve_long`, `blend` and `blend_in_box` give it as a `Proof`, whose numbers (`Long`) have any
length; `verify_long` and `inspect` take such numbers, and `Long::read` reads up to 1,000 digits (172 beyond, 175 for a
fraction that is not in lowest terms). GATE-SOLVE-01 (`fixtures/solver/oracle.json`) holds the solver to HiGHS on 120
mixes and to a simplex on Python's fractions on 120 hard problems of six kinds.
`fixtures/solver/wide.json` holds nine raw-mix programs with the answers of `tools/recomp/wide_lp.py`, a simplex on
Python's fractions that shares no code with either solver.

## The control of a long calculation (P5A §30.6, ADR-SUB-07)

- Input: `kernel::KernelCtl` holds a `WorkBudget`, a number of steps that is the same on every machine, and a
  `CancelProbe`, which the program around the calculation answers. The calculation calls `KernelCtl::step` before each
  of its steps. `KernelCtl::free` has neither limit.
- Output: `step` gives `Ok`, or `Stopped` with the steps done and what ended them (`By::Budget`, `By::Probe`).
  `KernelCtl::done` tells the steps so far.
- Invariants: with a budget of `n` steps, exactly the first `n` are allowed. The step that is refused is not counted.
  No module here reads a clock, and none knows a runtime or a `Cx`.
- Refusal: 624 (exit 3) for `Stopped`. `wide_lp::solve_long` answers 451 instead, or shows the feasible point that it has,
  whoever stopped it.
- What it does not claim: that a calculation takes any given time. It holds no seed, hour or numeric class; a calculation
  takes the first two as arguments, and the third stands on its certificate.

## Absolute-volume concrete mix proportions (BD-020 bounded slice)

`solver::lp::mix::Mix` compiles supplied batch volume, air fraction, dosage water, particle densities,
nominal costs, dry/oven-dry source inventory, minimum cementitious mass, maximum w/cm and the combined SCM
fraction into a bounded exact LP. It supports 1–31 source lots plus one nonnegative metered-water variable.
Cement and caller-qualified SCM enter the cementitious denominator; filler does not.

Powder densities are on a dry-particle basis. Aggregate densities are SSD, while inventory, cost, total
moisture and absorption use oven-dry mass. The explicit full-deficit absorption model gives dosage water
`metered + Σ D(m − a)`; the aggregate absolute volume is `D(1 + a)/density_SSD`. Powder volumes,
aggregate SSD volumes, effective-water volume and supplied air close the requested volume exactly.
Wet aggregate and its absorbed water therefore cannot be counted twice.

Every completed result carries an independently checked optimum or Farkas certificate against the original
rows. A pivot limit may return a verified feasible incumbent and a verified dual lower bound; it never
claims optimality from interruption. `Mix::batch` independently checks a recipe and recomputes dry and
as-batched masses, SSD masses, signed free water, total carried water, dosage w/cm, SCM fraction, volume and cost.

Invalid source definitions and dimensions use 455, unsupported exact arithmetic 172, interrupted search
without a verified feasible recipe 451, and false recipe/certificate claims 453. Synthetic known answers
cover a one-m³ 300-kg-binder mix, wet/SSD/dry aggregate equivalence, tightened w/cm, combined SCM limits,
source stock infeasibility, excess water, filler exclusion and corrupted proofs.

This is supplied-property proportioning. It does not predict strength, workability or durability, authenticate
source qualifications, adopt project specifications, mint approved mix versions, or authorize batching.
Admixtures and other water sources must first be represented on the declared dosage basis; delayed aggregate
uptake and evolving water compartments remain in the separate water kernel.

## Rolling dispatch and retained partial pours (BD-023 bounded slice)

`dispatch::replan` verifies a supplied prior schedule before using it, retains exact completed, started,
imminent and explicitly frozen trip identities and times, and reserves remaining occupancy once. Feasible
whole pours are warm-started; bounded insertion and one-incumbent exchange repair tentative work around
revised alternatives and hard capacity. Started loads keep their original physical clock.

Results distinguish Scheduled, Completed, Held partial pours and Waitlisted orders. Conflicting fixed
occupancy withholds all new dispatch. A private report checkpoint supports `resume` across subsequent
decisions, including a held pour with only some loads executed; editing the public report cannot alter
that history. Withheld future starts do not silently become completed history as the clock advances.

`replan_with_constraint` and `resume_with_constraint` add a bounded complete-selection conduct check
to warm starts, insertion backtracking and joint exchanges. Each probe receives every immutable frozen
load, independently of whether its partial pour has a complete itinerary. A rejected fixed baseline
retains the physical history and withholds new work as `FrozenConductConflict`. Driver-only conflicts
can trigger exchange even when plant, truck and pump calendars do not overlap. One shared million-unit
conduct budget bounds the revision; exhaustion reports a search limit. `Report::assess` reads the private
checkpoint, so editable public reporting fields cannot mint historical assignments or progress.

Inputs remain supplied finite Sim alternatives, not authenticated execution, route, HOS, axle-load or
qualification evidence. There is no real dispatch effect, traffic world, persisted checkpoint decoder
or claim that a bounded unsuccessful search proves infeasibility.

## Continuous driver and custody history in rolling dispatch

`dispatch::drivers::rolling::History::start` establishes both physical feasibility and the complete initial
driver audit. `rolling::prepare` binds each revision to that opaque history before independent candidate
filters run. The previous effective timeline is immutable through the new decision: elapsed duty, radius
and evidence must agree piecewise, with equivalent interval splitting and segment renaming permitted.
The original coverage start, existing roster, rule/cycle/carrier-day basis and eligibility declarations
remain; new drivers may join with complete clocks. Short-haul declarations are append-only for newly
starting tours. A decision beyond the preceding coverage or an elapsed-history rewrite refuses 606.

The joint rolling constraint includes started and completed duties even when their whole pour is held or
their original route is no longer offered. It preserves the original driver, assignment evidence, radius
and every driving-phase boundary. A retained future start that was withheld never creates elapsed driving.
Recovery exactly at its start still requires current availability. Started remainders must match retained
phase evidence or explicitly available OnDuty; contradictory fixed work withholds continuation. Every
candidate consumes the same complete driver timeline and million-unit joint-search budget. Its audit
retains the actual clock, conflicts and assignments; bad fixed conduct preserves physical history under
`FrozenConductConflict`. Initial unsupported driver admission refuses 105.

`dispatch::returns::prepare` seals original custody assessments before ticket/load filtering. Its opaque
`History` retains exact admitted trips and phase evidence, allowing progressing started/completed batches
to retain their original admission while active stock continues to block new batching. `Prepared::start`
checks the initial qualified selection physically; `Prepared::advance` reads the private replan checkpoint.
Public summary edits, omitted immutable trips, changed phase evidence and unconfirmed past starts cannot
mint history. A previously held trip recovering exactly at its start needs current custody admission.
The core token binds trip history; the CLI additionally binds the complete return-input transcript.

These are bounded supplied-Sim continuations, with no authentication of field execution, persisted
checkpoint decoder or operational release. Driver clocks retain their fixed supported rule profile.
The return transcript retains its opening inventory; additional returned loads enter only through explicit
conserved intake events, described below.

## Supplied load-limit arithmetic (BD-022 bounded slice)

`load_limits::audit` evaluates every supplied constraint and a required-name manifest. Gross adds evidenced
certified tare, batch-scale observations, retained material and separately accounted fuel/water with their
conservative absolute uncertainty envelopes. Fixed and bridge constraints retain independently observed
axle-group weights; drum constraints use independently observed volume.

Raw bridge arithmetic never replaces the nearest-500-lb limit. The caller must pin the tie convention,
table edition, source precedence and measured-spacing convention. Measurement uncertainty propagates
through both endpoints. An observation's upper bound at or below the limit's lower bound is compliant;
an observation's lower bound above the limit's upper bound is noncompliant; overlap is indeterminate.
Missing measurements, evidence, route law, axle configuration, required constraints or policy pins also
prevent admission. Exceeded and indeterminate bounds use 103; known vehicle, route or half-open validity
violations of an evidenced permit use 104. A permissive permit never erases another supplied bound.

Exact prefix-mass difference constraints require jointly feasible nonnegative axle masses across every
supplied group and composed gross envelope. Contradictory measurements fail closed even when each
individual constraint looks compliant. The original measured bridge spans must also admit a common
nondecreasing axle layout before rounding, and repeated drum-volume observations must intersect.
The arithmetic is bounded to 32 axles, 512 constraints and 1,024 batch entries. Rounding receipts retain
input, output, increment, policy, cause and exact `residual = output - input`, matching the `units::exact`
convention. Arithmetic overflow refuses 172.

Results preserve every constraint and finding, including after a known refusal. `admit_sim` admits only a
fully compliant supplied-input audit. It does not authenticate rules or observations, prove the caller's
manifest contains every applicable legal bound, or grant operational release. Jurisdiction and exemption
discovery, HOS, sealed physical audits and returns remain separate work. Dispatch composition follows below.

## Measured-load qualification of generated dispatch candidates

`dispatch::load_limits::qualify` composes the measured load-limit engine with the existing discharge-ticket
qualifier. It audits every original generated route candidate before ticket filtering, allowing the ticket
qualifier to consume all supplied revolution forecasts. The returned finite instance retains only candidates
that pass both checks; the existing insertion planner, exchange repair and exact comparator consume that
same instance. Every original candidate keeps independent load and ticket outcomes, even when both refuse.

Evidence keys contain pour, load, route, truck, batch start and additional site hold. The unmodified nested
audit must describe the candidate's truck, complete declared route segment sequence, departure instant and
requested whole-yard volume. An evidenced drum-volume envelope must include that volume. Known permits
must cover the actual vehicle, route and loaded outbound interval `[depart, arrive_site)`; equality at arrival
is valid, but a permit expired at departure is not. Candidate scope is checked independently of the supplied
audit context, which is retained rather than rewritten.

Missing evidence, mismatched bindings and indeterminate load limits withhold the candidate with 103; known
invalid permit scope or validity uses 104. Core audit errors, including overflow 172, remain per-candidate
results. Duplicate or unmatched evidence identities and malformed expansion shapes refuse the request with
606. Aggregate work is limited to 8,192 constraints, 32,768 counted evidence items, 2,048 evidence entries and
512 route mappings. Stable named trip lookup survives alternative-index remapping.

This composes supplied Sim measurements and forecasts. It does not authenticate observation availability,
discover complete applicable law, implement driver HOS or authorize a vehicle's release. The existing payload,
capacity, shift, site-window, continuity and ticket constraints remain in force.

## Verified route history during rolling replanning

`replan::route_history` first replays the supplied initial selection against its qualified finite instance.
Only a valid selection can produce an opaque `routes::History`. Later `Report::route_history` calls derive
the token from the report's private checkpoint, including retained held trips. Editing the report's public
presentation fields cannot add history identities. The token carries the prior decision clock and stable
pour/load/alternative identities; generated alternative identities encode the complete route, truck, batch
and additional-hold key independently of input array positions.

`routes::expand_with_history` can regenerate a pre-decision start only for an identity in that verified token,
and rejects a decision earlier than the token's clock. Ordinary `routes::expand` continues to discard every
past start. Both paths keep the current decision clock and apply the same route, payload, shift and window
checks. History permits current re-evaluation of an old candidate; it does not grant a new departure or alter
the historical trip.

Ticket and measured-load qualification run on the regenerated candidates before the existing replan/resume
controller receives them. A changed or newly withheld frozen alternative still holds its pour and keeps its
original remaining occupancy. The controller's unchanged past-start guard prevents new work from being
scheduled in history. A previously withheld future trip retains its unconfirmed-start state after its planned
start passes; a history token cannot turn elapsed time into physical execution.

## Returned-concrete custody and disposition replay

`returns::Book` evaluates a supplied opening return inventory and identified events. Each source load has at
most one opening residual, bounded by its declared original wet mass, and each truck has one opening source.
The latter bound avoids silently combining different source-relative drum counters. Mass and contained physical water are
integer micrograms; water is part of wet mass, not additional mass or SSD dosage. Positive supplied density
derives volume without replacing the mass balance. Opening source/job/truck references, first cement-water
contact, SCM lots and original addition records remain immutable provenance through every descendant.

`Operation::Receive` introduces a newly returned source through a boxed `OpeningLot` declaration at the
event clock. It uses the same source, amount, density, age, turn, addition and authority validator as the
opening boundary. The opening amounts and costs remain immutable; `Balance::received` and `received_cost`
record the additional incoming legs, so opening plus received equals active plus terminal material and
carrying cost. An intake receipt identifies the new source, root, truck, job, amount and carrying cost.
Expired or over-turn material still enters physical custody; receiving it does not renew its fresh-use limits.
The combined opening and received source registry is bounded at 256 complete provenance records.

The same source load cannot be captured again under another root or event, and a truck cannot receive a
different source while any old returned descendants remain active. Once all old material is terminal, a
new source on that truck starts its own original source-relative readings. Exact retries reuse the original
receipt without repeating intake, mass, water or cost. Invalid intake makes no partial material or quota
change. Its recorded refusal remains in the event history: `check_intake_history` refuses 606 and custody
qualification refuses to assert available trucks from that unresolved transcript. Caller errors and invalid
event identities must still be propagated. An accepted later intake cannot erase an earlier recorded failure.

Every consuming event replaces its whole parent with named children. Splits conserve wet mass, physical water
and exact carrying cost, using the existing economic arithmetic without silently rounding fractional carrying
cost to cash. Consumed parents remain genealogy and cannot be used again. Missing source reuse authority
quarantines fresh uses; expiry, quarantine and refused actions leave the material in truck custody. Advancing
the observation clock creates no material, salvage value, children or incurred charges.

The inclusive `fresh_until` and optional cumulative lifetime-turn ceiling are source material bounds inherited
unchanged by children. The original customer's ticket remains provenance. Reassignment independently checks
the destination's explicit discharge term using the original first contact and observed cumulative turns,
including the supplied travel/latency forecast. The stored assignment carries its term and scoped acceptance
through splits. A later delivery rechecks the actual discharge and applicable authority validity, spends no
second quantity allowance, and only then records a terminal delivered child and releases active custody.
This bounded lifecycle supports first-contact terms and already observed named anchors. Future or unconfirmed
named anchors refuse 102; no forecast is promoted into an actual anchor. Named anchors must also be consistent
with known source-relative cumulative observations, including the zero counter at original first contact.

Fresh-reuse, stabilization and secondary-product events record terminal contributions or handoffs to a named
batch or processor. They establish no younger complete batch, transformed composition or recovered-product
yield. Reclaim and disposal remain available to expired or quarantined lots with separately scoped permits.
Optional wash water is an explicitly measured external physical-water inflow and matching separate permitted
terminal outflow; it is never silently subtracted from the returned concrete.

Source and destination authorities are supplied assertions with explicit identity, scope and validity.
Destination quantity allowances apply globally across descendants. Inconsistent reused identities refuse 231;
failed requests cannot partially consume inventory, budgets, carrying cost or incurred charges. Nonnegative
incurred `Money` charges must retain the original job and the book's monetary basis, separately from the exact
carrying-cost transfers. Disposal requires an explicit evidenced charge, including any supplied zero; omitted
cost is not silently treated as free disposal. Every successful disposition records those supplied legs once.

Global semantic event receipts include refused attempts. Exact retries return the original outcome without
repeating material, budget or cost changes; conflicting reuse refuses 231. Observation time never moves backward.
Valid cumulative-turn observations are retained independently of an action refusal and propagated to every
active descendant still aboard the source truck. Terminal children retain their departure reading. A split or
lower-count retry cannot avoid a previously observed lifetime limit. Material/cost transitions remain atomic.

The implementation bounds opening lots, total child identities, split fan-out and event receipts. Conservation reports
separate active and terminal concrete, physical water, carrying cost, external wash streams and incurred job charges.
Cost closes exactly for each source load. If the exact shares of many loads have no common denominator within `i128`,
each load's active cost is rounded to a whole quantum before it is added, the terminal total is the rest of what was
supplied, and `cost_totals_rounded` says so. No lot's own cost is rounded. This is a supplied Sim inventory boundary.
It does not authenticate source balances or authorities, establish concrete quality, simulate processing or chemical
evolution, post an operational ledger, evaluate HOS, or grant permission to dispatch equipment.

## Returned-inventory qualification of new dispatch

`dispatch::returns::audit` inspects an original route expansion against a supplied return book.
`dispatch::returns::qualify` recomputes that decision from the book and removes conflicting alternatives
from an expansion already qualified by ticket and measured-load checks. The original audit preserves
independent custody refusals even for candidates that those other checks withhold. Scheduling, bounded
repair and the exact comparator consume the same final filtered instance.

Book and dispatch decision clocks must be identical. Every opening or subsequently received source truck, including a fully terminal
source, must match a registered one-slot truck resource. Returned, quarantined and reassigned material remains
active custody; any positive active mass excludes new batching on that truck with 866. Expiry and partial
cleanup do not release its remaining custody. A recorded complete terminal handoff or delivery removes this
exclusion without asserting home-plant arrival, an unmodeled cleanup duration or availability under other
commitments and shifts. The snapshot supplies no future cleanup time, so all new-batch alternatives on an
occupied truck remain withheld throughout that snapshot.

Trip and trace filtering is aligned and retains ticket evidence, natural candidate identities and original
generation diagnostics. Shared per-truck witnesses retain active genealogy, source/job/ticket, wet mass,
contained water, first contact, freshness, cumulative reading and status. Qualifiers do not trust edited
public summaries as permission. Malformed shapes, unknown resources, clock mismatches and any pre-decision
batch start refuse 606. These snapshot APIs grant no route-history exception and do not bind rolling inventory history,
authenticate inventory completeness, mix returned material into a new batch or authorize operational release.

An explicitly empty opening inventory is valid, closes at zero wet mass, water and carrying cost, and cannot
mint material through later events. It retains its supplied observation clock and monetary basis. This allows
the same qualification path for a declared empty fleet; it does not authenticate that declaration or remove
the independent ticket/load checks.

## Event-driven finite dispatch simulation (BD-021 bounded slice)

`dispatch::simulate::run` executes an initial finite timing/capacity instance and a supplied reveal transcript
on an exact virtual microsecond clock. `ReleaseOrder` appends newly known demand in transcript priority order;
`CancelUnstarted` withdraws only loads that have not acquired their truck and plant; `BlockResource` adds known
external occupancy beginning no earlier than its reveal. Initial, revealed and cancelled order identities remain
in one bounded identity spine. Invalid or oversized intermediate reveals cannot be hidden by a later cancellation.
Future reveal contents never enter the planning instance before their registered time.

At each shared tick the engine records completed plant, pump and truck releases, applies every reveal in input
order, revalidates and replans once, then acquires discharge phases and selected batch starts. Controller decisions
also occur when external occupancy expires, and on physical releases while a frozen conflict withholds new work,
so a conflict can recover as soon as its acquired resource phase ends. Other physical phases reuse the checked
continuation. Half-open calendars allow a returned truck to begin its next batch at the exact same tick.

A selected future itinerary remains tentative. Only the engine's `BatchStarted` transition creates an execution.
The private event-decision seam binds every advancing old trip to that exact acquisition; a planned time alone,
a changed public report, a withdrawn candidate or a missed held start cannot mint physical history. The existing
public `replan` and `resume` APIs retain their original inclusive supplied-timetable semantics. Cancelled unstarted
work never becomes an acquired load, while already acquired trips preserve their supplied chronology and original
batch clock. The report separately carries cancellation identities, acquired volume, completed discharge volume,
returned-truck volume, in-flight phases, checked elapsed ages and every controller hold/wait/search limitation.

Reveals must have unique nonblank IDs and nondecreasing clocks inside the inclusive run interval. Equal-time input
order is meaningful. At most 256 reveals, 64 controller decisions and 16,384 trace records are admitted, along with
the existing 128-pour, 256-load, 2,048-alternative and 512-resource/commitment bounds on the accumulated instance.
Caller budgets may be smaller, including zero. A tick is staged atomically: record or decision exhaustion returns
the last fully committed clock, `pending_at`, the unmodified prefix and a typed stop reason. It cannot commit half
a reveal group or release a truck without the other events at that tick. `until` is inclusive; a batch started at
the horizon is in flight rather than counted as discharged. Exact age subtraction refuses overflow with 169.

This slice runs supplied finite Sim timetables and one existing insertion/repair controller. A conflicting new
occupancy observation withholds new starts while preserving acquired timetables; the conflict remains visible and
is not a claim of physical feasibility. Cancellation does not redirect in-flight concrete or model its disposition.
The module does not supply stochastic traffic, observed travel, measured load/HOS qualification, discharge-term
admission, quality consequences, policy interpretation, sealer isolation or real dispatch authority. It does not
complete the full BD-021/Micro-Drum gates. Fifteen regression cases specify exact event tapes, independent occupancy
checks, same-tick ordering, delayed information, expiry/release recovery, no invented held starts, atomic budgets,
in-flight horizons, malformed reveals, identity preservation and checked age arithmetic.

## Supplied-Sim dispatch execution

The companion `dispatch::simulate::run` above owns staged reveals and controller replanning while preserving
acquired timetables. This separate `dispatch::simulation` executor models actual delayed service, physical
queues and retained material for an already selected route scenario. Its actual clocks are not revised
`replan::FrozenTrip` alternatives; neither entry point silently substitutes for the other.

`dispatch::simulation::simulate` executes an existing `routes::Expanded` and an explicitly selected,
physically replayed timetable. It does not rerun insertion, repair or the exact oracle. Public expansion
shapes, selected alternatives, route trace chronology, resource identities and nonnegative duration
assumptions are checked before execution. Selected starts before the decision refuse: this entry point has
no initial actual-state checkpoint from which historical work could be reconstructed. Any ticket evidence
in an expansion also refuses, including evidence on an unselected alternative. A forecast qualification
must never silently stand in for actual release or discharge checks.

This is a **TimingAndCapacityOnly** preparatory BD-021 slice. Inputs are the supplied route durations and
site holds, additional per-load batching/outbound/unloading/inbound delays, full-resource outage calendars,
order-cancellation reveal times, supplied desk ranks, an inclusive horizon, and explicit work/event budgets.
The full supplied outage calendar is available to the timing kernel. It is not an observation-filtered,
sealed world or a policy evaluation interface. All clocks are checked integer microseconds and every load
is an indivisible positive whole number of cubic yards. Unrelated input-array permutations preserve the
event transcript and load-state output; the customer's load sequence itself remains meaningful input.

Planned clocks are preserved separately from actual clocks. Batching acquires a plant bay and an identified
truck and puts that load's material in truck custody. Each actual phase start schedules a completion event
from its supplied service duration. No elapsed planned clock creates an arrival, discharge or truck release.
Batching, outbound travel, site waiting, discharge, site washout, inbound travel and plant turnaround have
separate states. Site readiness is the later of actual arrival and the customer's opening, plus the supplied
additional hold. A delayed or occupied pump queues arrived loads while keeping their trucks occupied.

Outages are half-open full-resource closures. They prevent acquisition and pause work requiring the closed
resource while preserving its occupation. Batching requires both plant and truck, discharge requires pump
and truck, and travel/cleanup requires the truck. Overlapping closure intervals are unioned by elapsed time;
they cannot count the same delay twice. Service completion at an outage's start occurs before the reveal,
and acquisition at the outage's end is permitted. These assumptions model time/capacity consequences, not
mechanical failure, chemical evolution or partial production rates.

At each event clock, actual phase completions release their resources first, including causal zero-duration
travel and cleanup successors. Outage endings precede new outage/cancellation reveals. Pending actions are
validated before acquisition, then competition between trucks for a plant or pump follows ascending supplied desk
rank and stable order/load identity. A truck takes its own loads in planned order of pour start, and so does a driver
who serves several trucks: neither takes a load while an earlier one of its own is still waiting to batch. Planned
pour starts also rise along every customer sequence, so the two orders agree and no set of loads can wait for each
other (FX-DSP-FIT-01). A predecessor is validated before its load-sequence suffix. Pump service follows the original
customer sequence, with continuity measured against the previous **actual** discharge completion.
No load can discharge after a failed required predecessor. Window or continuity failure withholds unbatched
work; already batched, undelivered loads return with their material intact. Future calendar assumptions may
prove a load impossible before batching, but never populate actual-event clocks.

Plant and pump acquisitions check their full prospective occupied interval against hard commitments and
already active work, including future multi-bay capacity peaks. A zero-current-conflict test alone is not
sufficient. Truck custody has no promised release when material is retained, so this finite executor uses
an explicit conservative rule: batching on a truck waits until the latest end of every supplied external
commitment on that truck. This can defer a nominal trip that fitted before a later commitment. An impossible
window caused by that rule is reported as `ExternalCommitment`. It does not estimate a cleanup deadline or
silently discard material to satisfy a future promise.

Cancellation before acquisition prevents batching. Cancellation during batching completes the already
started batch, retains it at the home plant and performs supplied turnaround. Cancellation during loaded
travel completes that already started leg, then returns without discharge or site washout. Cancellation
while waiting at site starts the supplied return leg. Once discharge has started, this indivisible-load
model lets that service complete; it does not invent a physically precise partial pour. A discharge
completion at the cancellation tick transfers delivered volume before the cancellation reveal. All
completed history remains immutable. Later loads in the cancelled order are withheld.

Only an actual discharge-completion event contributes delivered volume. A delivered truck remains occupied
through washout, return and turnaround, and is released only by its `Ready` event. An undelivered returned
load reaches `Retained` with no `Ready` event, preserving truck custody indefinitely under this scenario.
Another selected load cannot reuse that truck. No implicit disposal, washout of concrete, fresh-use
authority, return-inventory intake or operational ledger posting follows from the report.

Every stopping report closes the exact balance:

`requested_yd3 = delivered_yd3 + retained_yd3 + unbatched_yd3`.

Retained volume includes all batched material whose discharge has not completed, whether at a plant, on
the road, queued at site, being discharged, or returned. Unbatched volume includes unselected, cancelled,
held and still-waiting loads. Selected volume is reported separately from physical delivery. This is a
whole-volume lifecycle balance, not wet mass, composition, carrying value or a claim of complete-pour service.

The executor stops when all selected loads reach terminal states, at the horizon, when no future transition
exists, or when an event/work budget is exhausted. Terminal completion does not consume irrelevant later
scenario reveals. Limits are at most 16,384 events and 2,000,000 conservative work units; validation is
separately bounded by the existing instance limits and at most 512 outages. Event/work exhaustion preserves
the exact partial state and transcript rather than reporting completion. A state-changing transition is
applied only after its event is accepted into the output budget. An order-cancellation event is the shared
witness for its affected in-progress loads. A horizon or exhausted budget never fills absent actual clocks.

Malformed selection, shapes, chronology, unknown/duplicate scenario identities, historical selected starts,
qualified traces, negative delays or out-of-range bounds refuse `InfeasibleAction` (606). Checked clock/span
overflow refuses `TimeOverflow`. This bounded executor does not simulate seeded traffic, authenticate any
input, evaluate HOS/legal loads/discharge terms, grant release permission, freeze interpreted policies,
resume a persisted checkpoint, or close the full BD-021 / Micro-Drum / sealed-gym gates.

## Actual-execution discharge ticket gates

`dispatch::simulation::simulate_with_tickets` adds explicit release and discharge-start gates to the
physical executor. The existing `simulate` entry point preserves its timing-only event tape, actual
clocks and work accounting. The new entry point requires exactly one `simulation::tickets::Ticket` for
every original requested load, including unselected orders, with a dated C94 label, an explicit
`DischargeTerm`, start assessment, and either fresh-at-batch or fixed observed first-contact provenance.
There is no inferred 90-minute rule, default edition or implicit ticket. Missing coverage, undated
editions, finish assessment and missing revolution-limited evidence refuse 102 before execution; an
unknown load refuses 606. Finish assessment is explicitly unsupported: a future completion cannot be
treated as an actual discharge observation.

Fresh first contact binds to the actual `BatchStarted` clock, including resource-induced batching
delays. An observed first contact is immutable even if batching, travel or pump admission moves later.
The shared conduct checker retains physical age from that original contact independently of contractual
FirstContact, Departed, Arrived or PourStarted anchors. The term's validity remains half-open and both
minute and revolution limits are inclusive at their exact boundary.

Ticketed batching completion emits `BatchCompleted`, releases the plant, and leaves truck and material
in `AwaitingRelease`. Same-tick outage and cancellation reveals then occur before release admission.
A cancellation at batch completion cannot start travel or create a release check. A truck outage can
leave completed material waiting after the plant has been released. The actual departure decision
invokes `check_sim_discharge` with `CheckStage::Release`; a limit overrun is 101 and unsupported term,
validity or reading evidence remains 102. The release prediction uses actual decision time plus the
selected route's **nominal** outbound duration, then the customer's opening and selected additional site
hold. It is an earliest nominal prediction, not a promise of actual pump availability. Realized future
travel delays, future outage effects and later actual drum observations are not included in that
prediction. Every future clock and turn increment is separately labeled in `Prediction`.

Actual release, arrival and discharge-start cumulative turn observations are separate from the explicit
release forecast. Static cumulative readings must be monotone; malformed counters refuse before
execution. Future contractual anchor counts come only from the release forecast, with departure/count
chronology and coincident-event equality enforced. At actual discharge admission, sequence, customer
opening, site hold, truck availability and pump capacity must first permit the action. Only then is the
actual discharge observation consumed and `CheckStage::Discharge` evaluated using actual departure,
arrival and attempted start clocks. Coincident actual event clocks require equal cumulative readings,
and an observation at first contact must be zero. The discharge gate never substitutes the release
forecast for an actual reading. Queueing, realized travel delay, term expiry or excess actual turns may
therefore produce 102 after a successful release prediction.

A refused gate emits a genuine `Held` event, with `ReleaseRefused` or `DischargeRefused`, and never emits
`DischargeStarted` or `Discharged` for that load. At-plant material follows `Held` through `Returned` and
supplied turnaround to `Retained` without an outbound journey. A site refusal completes the supplied
return leg and turnaround with undelivered material. No `Ready` event clears the truck or its custody.
Admission failures propagate in original customer sequence before a later suffix action acquires a
resource in that pass. Volume remains in the existing exact physical conservation balance.

The ticketed report wraps the unchanged physical report plus at most two typed checks per load. Each
check identifies its original load, actual decision, current reading, contact/anchor, assessment time,
separate optional prediction, registered result and the index of its owning physical event. A successful
check belongs to `Departed` or `DischargeStarted`; a refused check belongs to `Held`. A check is appended
only after that event fits the event and work budgets. A truncated prefix cannot contain an uncommitted
check, a future actual clock or an invented terminal result. `BatchCompleted` is recorded as an event;
the existing public `Actual` structure gains no inferred clock field.

`dispatch::economics::run_with_tickets` runs this gated executor internally and applies the same actual
event derivation as timing-only economics. A conduct calculation itself creates no fee, exposure or
cash. Its actual `Held` event resolves the existing Service obligation; actual `Retained` resolves the
existing ReturnedMaterial obligation. A prefix ending before those events keeps the corresponding
obligations unresolved. The existing economic identities are unchanged, and payment does not clear
physical material or truck custody.

This remains a bounded supplied-Sim slice. Stage-addressed observations and explicit forecasts are
scenario inputs, not authenticated sensor evidence. It does not implement finish-assessed terms, actual
HOS/shift/legal-load requalification, return-inventory intake, policy observation filtering, live release
authority or the full BD-021 / BD-025 gates.

## Actual-execution measured-load admission

`dispatch::simulation::simulate_with_load_limits` composes explicit ticketed execution with independent
measured-load checks at actual departure. `simulation::load_limits::EvidenceSet` holds route-to-segment
mappings and stage-addressed evidence by original pour/load identity. Each evidence row supplies its selected
route, whole requested volume, observation/availability/expiry clocks, and a complete unchanged
`load_limits::AuditInput`. Missing rows fail closed when release is attempted; unknown load identities and
oversized evidence refuse before execution with 606.

The physical executor records batch completion before same-tick reveals. Release requires
`batch_completed <= observed_at <= available_at <= actual_departure < valid_until`. The audit vehicle, ordered
route segment sequence, declared volume and audit decision time must bind exactly to actual selected execution.
Requested volume must lie inside any independently observed drum-volume envelope; no mass is inferred from
volume. The existing exact auditor checks every supplied gross, axle, bridge, posting, GVWR, drum and permit
constraint without rewriting its context. Permits must cover `[actual_departure, nominal_arrival)`; expiry
exactly at nominal arrival passes, but an already expired permit cannot admit even a zero-duration journey.
The prediction uses nominal outbound duration only, never future realized travel delay or outages.

Ticket and measured-load outcomes remain independent. A failed load check emits the existing `ReleaseRefused`
Held event and retains all completed concrete and truck custody at the plant through turnaround; no Departed
or Ready event is invented. A passing ticket check may therefore share its owning Held event with a refused
load check. Each check is committed only with that event within both event and work budgets. Unprocessed
future checks and actual clocks never appear in a bounded prefix; refused predecessors still prevent suffix
acquisitions.

The new report wraps the existing ticketed physical report and at most one load check per selected load, with
original identities, actual batch/release clocks, nominal arrival, source event index, standalone audit or
error, binding findings and refusal. Availability, freshness, rule pins, manifests and permit authority remain
supplied declarations. This does not prove actual later journey validity, authenticate sources, discover
complete route law, evaluate driver HOS, release equipment or close BD-021/BD-022.

## Actual driver occupancy and hours-of-service admission

`simulation::simulate_with_drivers` composes the existing supplied ticket and measured-load executor with
`simulation::drivers::EvidenceSet`. Each driver history ends exactly at the initial dispatch decision;
explicit staffed availability continues as OnDuty, not inferred rest. Stable per-load assignments bind
the driver to the selected truck and route, with supplied radius/evidence declarations. Missing
assignments refuse before batching, and conflicting identities or unsupported shapes refuse the request.

Driver acquisition occurs with actual batching. The driver remains occupied until actual Ready and
cannot occupy a second truck even when plant and pump capacity are available. Retained concrete or a
refused site return keeps that occupancy. The new driver-qualified mode adds `AwaitingReturn`,
`DriverHeld` and `ReturnStarted`; older simulator modes retain their event/status behavior.

The executor checks batching, actual loaded departure and actual return-driving acquisition. Each
effective clock contains observed duty to the gate plus only nominal batching/next-leg driving, as
applicable. Actual elapsed outbound/return travel is Driving, elapsed truck outages are OnDuty, and
unsupported unoccupied continuation is Unknown. Initial future short-haul return/release declarations
are excluded and reported; independently established ordinary rules remain available. Future realized
delays and outages do not enter admission predictions, and no planned rest becomes an observed fact.

A refused departure keeps batched material at the plant. A refused return leaves the driver and truck
at the actual site; no Returned, Ready, movement, relief driver or custody handoff is invented. If delivery
already completed, its discharged quantity remains delivered. A nominally admitted active driving leg
can subsequently overrun a limit; its realized duration remains visible in the observed clock.

Checks preserve stage, actual decision, predicted driving interval, effective clock, shared HOS audit
or error, independent binding findings and source event. They append only with the owning committed
event and consume bounded work, so event/work prefixes never expose a future actual check. Final states
retain observed clocks and occupancy at the reported stop. Bounds are 128 drivers, 256 assignments,
8192 aggregate initial records and the existing per-clock HOS segment limit including possible phase
and outage splits. Admission failure reports 105 without pricing the refusal.

This is supplied Sim conduct evidence with no source authentication, automatic rest/recovery policy,
full jurisdictional rule discovery or operational dispatch authority. The complete BD-022 and
`GATE-RMX-HOS-01` obligations remain open.

## Economic consequences of actual dispatch (BD-025 bounded slice)

`dispatch::economics::run` invokes the physical route executor internally and derives a supplied additive
contract lifecycle from the resulting events. A caller cannot submit a fabricated execution report. The
contract contains a stable project identity, immutable covered period, monetary axes, complete per-load terms,
an exact discount curve and separately identified actual payments. Every requested load requires terms,
including waitlisted work. Unknown or omitted load contracts refuse, so declining every order cannot erase
the denominator or its service obligations.

Every request recognizes one Service exposure at the initial decision with the supplied initial valuation.
The immutable economic key uses a length-prefixed original pour/load identity, component, covered period and
project; changes to prices, alternatives, input bytes, work budgets, runtime horizons or payment dates cannot
create a second identity. Service is the contract's liquidated-damages component; ReturnedMaterial is its
separate additive remediation component. Their additive relationship is an explicit input-model assumption,
not evidence that a real contract permits both charges.

Unselected work immediately resolves to its supplied unserved charge. Actual discharge completion resolves
Service to `max(finish - promised_by, 0) * delay_quanta_per_us`. Per-load cancellation or failed delivery
resolves to its cancellation or unserved charge. Cancellation during batching may return directly without a
per-load hold; its actual Retained event resolves that service obligation. A whole-order cancellation after
discharge begins does not overwrite the delivered outcome. ReturnedMaterial is recognized only at actual
BatchStarted, released on actual Discharged, or remeasured at Retained to actual whole load volume times its
supplied per-yard charge. Calculating or settling that charge never releases the truck's concrete custody.

A zero final charge deterministically releases its exposure without cash. Positive final charges remain open
until a separately supplied full actual settlement. Settlement amounts may differ from the prior valuation;
the exact residual is recorded. Recognition and remeasurement never create cash. One payment may settle only
one load/component, and globally duplicate cash identities refuse 633. Existing `Payment` and `Contract`
records keep their full-settlement meaning. `PartialPayment` explicitly adds a nonnegative rational
`remaining_quanta` valuation of the unpaid loss, excluding its actual cash. `run_with_partial_payments`
applies the existing `PartiallySettle` transition after actual finalization; zero remaining value stays
open. Payments for one load/component have distinct dates, and its one full settlement must follow
every installment. Input row order and cash hashes cannot choose between same-time valuations.
A payment before its final contractual outcome refuses. Released identities cannot be resurrected by a
later payment, and the presence of a future payment never changes an earlier posting or zero-charge release.

Knots start at the initial decision with discount factor one, have strictly increasing times and positive
factors, and interpolate linearly using exact Rational arithmetic and i128 clock differences. Increasing
factors are allowed; extrapolation refuses. The half-open economic period must start no later than the
initial decision and end strictly after the inclusive requested simulation horizon. Promise clocks lie in
that period. Limits are 256 complete load terms, 1,024 discount knots and 512 combined full/partial payments, alongside the
physical executor's bounds. Malformed bounds, periods, terms, dates and incomplete coverage refuse 606;
duplicate payment/component identities refuse 633 and checked rational overflow retains 172.

The output retains every recognized obligation, finalization clock and causal trigger, actual physical tape
indices, the complete generated EconomicEvent sequence, the exact ExposureBook, and applied/deferred payment
records. Economic postings follow physical event order at shared clocks; actual payments follow all physical
postings at their date, even when other loads execute later. Every transition uses the existing book's exact
PV reconciliation. Complete physical runs admit supplied payments through the requested horizon; other stops
use the physical stopping clock. Event/work-budget stops may be mid-tick, so cash exactly at that cutoff is
deferred while already committed physical-derived postings at that clock remain present. Truncated runs keep
unresolved service and material obligations and never infer their future outcome, payment or disappearance.
An unresolved obligation retains its supplied initial valuation until an implemented finalization event;
elapsed time alone does not accrue a new delay mark or supply a calibrated terminal continuation.

This is a supplied contract and valuation bridge, not revenue, profit, a complete economic boundary, a policy
score, sealed consequence-law admission, actual source authentication or operational release authority.
The `ExecutionAdmission` selector composes timing, ticketed or measured-load-qualified execution with
the same economic derivation. `run_with_load_limits` retains actual ticket and load checks alongside the
physical tape; neither loss terms nor payment schedules alter conduct admission. A load refusal feeds
existing service and material finalization events without adding a priced refusal component.
Applied and deferred installments retain their explicit remaining valuations, and a truncated physical
tick cannot publish either the installment cash or its remaining-liability mark.

The additive `DriverAdmission` and `DriverQualifiedReport` types expose `economics::run_with_drivers`
without changing the existing admission enum or report field sets. It validates the same contract and
optional installment schedule, runs driver-qualified simulation exactly once and derives the book from
that unchanged physical tape. The report preserves all ticket, measured-load and driver checks and observed
driver states. Economic prices and payment dates never grant HOS admission or advance the physical clock.

Prebatch HOS refusal creates no batched-material exposure. A load stranded before delivery retains its
unresolved material mark until an implemented physical finalization event; a horizon or cash record does
not supply one. Once Discharged occurs, the material exposure stays released and the contractual service
outcome stays final even if return driving later refuses. Valid service installments and full settlement
therefore coexist with a physically held truck/driver, without adding implicit detention, driver or vehicle
costs. Incomplete event ticks still defer cash and its remaining mark together.

It does not implement shared caps, nested or alternative losses, signed recoveries,
material disposal, quality consequences or the complete BD-025/sealed-gym gates.
