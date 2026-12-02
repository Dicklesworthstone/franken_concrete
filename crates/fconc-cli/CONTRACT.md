# fconc-cli CONTRACT (read-only M0 calculators)

The canonical fconc binary exposes executable quality calculations and discovery. It is a partial BD-013 surface.
The asupersync integration, sealer and operational simulation are not connected; doctor reports that explicitly
and exits degraded. Local durable journal/CAS/MMR verification, restore checks and recovery preview are available.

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
the build digest. The input digest binds a domain-separated canonical argument array and, for forecast lanes,
the compiled lane inventory. Ledger diagnostics additionally bind their complete canonical inspection output
under a separate domain separator; identical path arguments do not hide a changed checkpoint or recovery plan. Low test outcomes
remain successful calculations and carry typed triggers, initial obligations and overlapping trend episodes.

Registered commands: triage (also the bare invocation), capabilities, doctor, robot-docs,
refusal explain, quality fcr, quality evaluate, quality cores, load check, evidence derive, forecast score,
forecast lanes, ledger verify, ledger restore-verify and ledger recover (preview). The single registry generates their metadata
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
- Every advertised calculator example is self-contained. Ledger examples use the documented disposable
  durable_journal fixture; they never create or change that store themselves.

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


### Proper forecast-score calculations

`fconc forecast score` delegates exact arithmetic to `fconc-ledger::forecast_registry`. It selects one
explicit rule and rejects options belonging to another rule. Scalar rules require one common, caller-declared
`--unit` label and a decimal `--outcome`; no unit conversion or evidence admission occurs.

- `--rule quantile --quantiles 'LEVEL:VALUE:WEIGHT;...'` uses strictly increasing levels in (0,1),
  nondecreasing values and nonnegative weights with at least one positive weight. The pinball losses are summed
  with the supplied weights, without normalization; the finite grid is never labelled CRPS.
- `--rule winkler --alpha A --lower L --upper U` uses the explicit miscoverage alpha in (0,1).
- `--rule wis --median M --intervals 'ALPHA:LOWER:UPPER;...'` requires increasing alphas and nested intervals
  containing the median. It uses median weight 1/2, interval weight alpha/2 and denominator K+1/2.
- `--rule brier --probability P --outcome 0|1` computes the binary squared error.
- `--rule categorical --probabilities P0,P1,... --outcome INDEX` uses a zero-based outcome index, at least two
  classes and exact unit-sum probabilities. It sums errors across all classes, without averaging them.

Quantile, interval and category lists are bounded at 1024 entries. Malformed argument shapes, duplicate flags
and inapplicable flags use exit 2. Invalid score specifications retain ImproperScore 244; decimal syntax retains
175 and unrepresentable exact arithmetic retains 172. Unknown score families, including log and CRPS in this
bounded implementation, refuse 244. All outputs echo the complete forecast, its weights or alphas, outcome,
normalization and exact score. Probability scores are dimensionless; scalar scores retain the declared unit.

This is the read-only scoring slice of BD-058. It does not close GATE-SCORE-01, which also requires complete
distribution/log/CRPS fixtures, and it does not register, witness, resolve or infer skill from forecasts.


### Durable ledger diagnostics

`ledger verify --store PATH` takes a shared lock and checks the complete committed journal, referenced CAS
objects and MMR checkpoint. It refuses interrupted publication with code 240/exit 6 and committed corruption
with code 222/exit 8. It never opens a writer or changes the writer epoch. `ledger restore-verify` additionally
requires the exact independently retained cell, sequence, last-entry digest and MMR root; any mismatch is
239/exit 8. A held writer lock refuses 224/exit 6. Foundation I/O failures retain exit 5.

`ledger recover --store PATH` is a successful read-only preview for either a clean or interrupted store. It
reports the committed checkpoint, committed journal byte count, tail byte count and every relative orphan
filename. It does not create an archive, truncate a suffix, remove a file or apply recovery; `--apply` is a usage
error before opening the store. Apply is exposed by `fconc_ledger::durable::recover(path, expected_checkpoint)`,
which rechecks the complete checkpoint while exclusively locked and archives bytes with a receipt.

All checkpoint integers and byte counts are decimal strings. Hashes are lowercase hex. Non-UTF-8 orphan names
have `relative_path: null` and retain their exact platform OsStr bytes in `encoded_path_hex`. Paths are output
data, never interpolated into shell commands. The diagnostic envelope remains nondecision; code 240 describes
the inspected store's existing interrupted publication with `partial_recoverable`, not a new write by this CLI.
No unknown effect, authority-bearing receipt or successful application is claimed.

The registry examples use the disposable fixture created by:
`cargo run --locked -p fconc-ledger --example durable_journal -- ./toy-ledger`.
It must be a new directory. The example's separately printed checkpoint can then be retained to check a backup.
These commands do not replay domain certificates, authenticate principals, verify anchors or reconcile newer
external state. Doctor reports the local durable capability separately from the unimplemented runtime/sealer.
