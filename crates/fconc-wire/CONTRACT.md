# fconc-wire CONTRACT (read-only M0 surface)

This crate implements the output and exact-value decoder slice of FMT-ENV-1 used by the M0 quality calculators.
It does not claim the complete BD-013 envelope/agent gate or the full evidence DAG.

## Inputs

- A generated VerbOutput: typed quality calculation/evaluation, or a discovery document.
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
  metadata. Both paths have zero charged latency, and the build hash identifies the running binary.
- Status follows refusal/exit. Exit 1 is never emitted. A read-only command cannot emit an effect-bearing refusal.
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
The read-only envelope constructor converts an attempted effect-bearing failure to a verification failure.

## What it does not claim

Full FMT-ENV-1 decoding, generic dynamic extensions, observed evidence admission, decision-grade claims, input
authorization, source verification, sealed scorer receipts, authenticity of externally supplied envelope bytes,
or the completed envelope gate. The raw JSON subset deliberately has no floating estimate type; these commands
produce exact values only. Discovery documents are machine-readable shape notes, not complete JSON Schema.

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
