# fconc-cli CONTRACT (read-only M0 calculators)

The canonical fconc binary exposes executable quality calculations and discovery. It is a partial BD-013 surface.
The asupersync integration, ledger/CAS, sealer and operational simulation are not connected; doctor reports that
explicitly and exits degraded.

## Inputs

Canonical verb names and strict command-line options. Strengths are exact decimal psi. A required-average-strength
request supplies specified strength and either a documented standard deviation with a supported test count, or
an explicit no-record basis. An optional target is checked against the unrounded floor.

Criterion requests supply specified strength, semicolon-separated tests of comma-separated cylinder strengths,
specimen size, actual age and protocol age, with an optional tolerance. The CLI constructs clearly synthetic,
standard-cured specimens in the supplied chronological order. It pins a synthetic protocol, preregisters every
specimen assignment, and delegates assembly and criteria to the canonical acceptance engine. Protocol ages are
7, 28, 56 or 90 days; actual age may be an exact decimal. Fixture IDs and sample times are local to the call.

## Outputs

Exactly one fconc-wire JSON envelope on stdout and its matching process exit. Actual executable bytes determine
the build digest; a domain-separated canonical argument array determines the input digest. Low test outcomes
remain successful calculations and carry typed triggers, initial obligations and overlapping trend episodes.

Registered commands: triage (also the bare invocation), capabilities, doctor, robot-docs,
refusal explain, quality fcr, quality evaluate, quality cores, load check and evidence derive. The single registry generates their metadata
and typed outputs. Evidence requests name a transform and comma-separated canonical evidence-class names; the
core computes their partial-order meet and ceiling. These declarations are hypothetical algebra inputs and are
never admitted as observations, calibration or source verification.

## Invariants

- Only Sim is permitted. Global options may appear before or after a verb; duplicates refuse.
- Unknown options and malformed argument combinations refuse. A missing/unsupported record never silently
  switches to the no-record formula.
- The fcr target guard uses exact values and reports the exact floor in its refusal explanation.
- No handler writes an operational record, loads a real-world identity, sends a message, executes a dispatch,
  or silently promotes a toy result into a real claim.
- Standard output contains envelope JSON only. Diagnostic write failures use foundation I/O exit 5.
- Doctor distinguishes absent integrations from working calculations and reports the compiler actually used.
- Every advertised example is executable in the initial read-only surface.

## Refusals

Usage errors exit 2. Core domain errors retain their registry code and exit. A requested world outside Sim uses
VerbNotAllowed. Negative/invalid strength, invalid specimens and wrong protocol age are checked by core.
Missing binary provenance is an explicit I/O failure; no successful result uses a guessed build hash.
No exit 1 or unknown-effect exit is produced by these read-only commands.

## What it does not claim

BD-011 completion, the KILL-AS fallback, a completed BD-013 or M0, general evidence/provenance registries, full
robot-agent ergonomics qualification, forecast registration, operational dispatch, protocol authority or real
concrete acceptance. The shell is synchronous because these commands are pure arithmetic and read-only
discovery; it does not claim an admitted runtime closure.


### Load ticket checks

`fconc load check` evaluates a synthetic ticket's release forecast or discharge reading against its explicit
source, edition, validity interval, clock and limits. Time is in exact microseconds from first cement–water
contact. Release includes the trip to discharge and charged latency. Equality passes. A predicted overrun
returns 101. Missing operative terms or an actual discharge overrun return 102. Both are exit 3.
The command reports separate physical and ticket ages and a remaining margin for each stated limit.
It cannot authorize a load release, verify a waiver or authenticate a source.


### In-place core calculations

`fconc quality cores --fc-psi DECIMAL --cores A,B,C` requires exactly three nonempty strengths and computes the
exact mean, minimum, 85% mean threshold and 75% minimum threshold through `CoreAssessment`. It reports the two
inclusive predicates independently; a failed inequality is still a successful calculation. Input validation
retains core refusal codes. In-place core observations have a distinct measurand and synthetic fixture IDs.
Neither passing arithmetic nor the presence of report references implies acceptance, source verification or
permission to act. Investigation transitions are exposed through the core API, not a persisted CLI case store.
