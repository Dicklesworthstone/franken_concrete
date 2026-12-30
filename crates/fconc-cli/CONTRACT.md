# fconc-cli CONTRACT (read-only M0 calculators and supplied replays)

The canonical fconc binary exposes executable quality calculations, strict envelope verification, and discovery.
It is a partial BD-013 surface wired to `fconc-runtime` (`asupersync = "=0.7.0"` current-thread `Cx` probe reached
by `fconc doctor`). `doctor --sealer-socket PATH` lets a running sealer measure whether `fconc` runs as another user:
it creates the file that the sealer names in the folder `drop` beside the socket, and removes it. It prints
`separated` only when the sealer found another user and the socket belongs to another user than this one. It prints
`absent` with what the sealer found, `unmeasured` when the two disagree or the file could not be made, `unreachable`,
or `not configured`. `doctor` exits degraded in every case. Its `available` list holds the checks that passed just now
and the compiled commands. Local durable journal/CAS/MMR verification, restore checks and
recovery are available. Supplied scenarios can replay exact economic lifecycles, conserved physical transitions and paired
forecasts.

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
under a separate domain separator; identical path arguments do not hide a changed checkpoint or recovery plan.
Scenario replays bind the complete canonical result, including the BLAKE3 digest of the exact input file bytes,
so changed file contents at the same path change the envelope input hash. Low test outcomes
remain successful calculations and carry typed triggers, initial obligations and overlapping trend episodes. Each test
that sets something off says in `what_it_means` that the code requires steps and that the building official judges
significance (plan §20.7); the others have null there.

Registered commands: triage (also the bare invocation), capabilities, doctor, robot-docs, refusal explain, quality
fcr, quality evaluate, quality cores, quality investigate, load check, evidence derive, forecast score, forecast
lanes, kiln clinker, kiln calcine, batch water, econ replay, ledger audit, forecast replay, forecast calibration,
forecast results, sources audit, sources availability, ledger verify, ledger restore-verify, ledger anchor, ledger
recover (preview), ledger recover-apply, ledger backup, ledger restore, forecast import-preledger, forecast register,
certify, replay, and envelope verify. Five commands write. `ledger recover-apply`, `forecast import-preledger` and
`forecast register` change only the local store that `--store` names, `ledger backup` adds one file to the folder that
`--to` names, and `ledger restore` makes a new store. `forecast register` writes nothing without `--store`. The single
registry generates their metadata and typed outputs.

`robot-docs` tells a user who has only the program how to use it. `robot-docs` or `robot-docs guide` lists every
command; `robot-docs GROUP` the commands that begin with a word; `robot-docs COMMAND` one command with its options,
examples, mistakes, refusals and `explained`, the meaning of each field of its input and answer; `robot-docs file PATH`
an example's input file, compiled in byte for byte; `robot-docs schema ID`, `exit-codes` and `refusals` as before.
`--help` or `-h`, alone or after a command, prints the same and runs nothing. The guide, each group and each command
keep within 32,768 bytes, and `tests/robot_docs.rs` holds that every field of every example file, at any depth, is told
in its command's help. An unknown command or option names the one that is one slip away; no guess is ever run. A command
typed as one quoted word is told to leave the quotes out, and `robot-docs` takes it either way. A fix that the registry
gives as a command is shown only if this program has that command. `tests/outside/docs_client.py` is a program that
knows `fconc` only from `robot-docs` and `capabilities` and does 20 tasks with it (GATE-ROBOT-01). It does not show that
every field of every answer is explained: many say with their name what they are, and only the input files are held to
that.

A mistake in a command is refused and named, never passed over. `tests/registry_examples.rs` runs every registered
example with one mistake at a time: an option misspelled, given twice or unknown, a word too many, an unknown field in
the input file, a number without its quotes. Each must end with exit 2, 3 or 8, and `data.error` must contain the wrong
word or field. Left out are the nine commands whose examples need a ledger store, and changed files for `replay` and
`robot-docs file`, which know a file by its digest or its name. `envelope verify` checks the form that all answers
share: it takes unknown fields inside `data`, `x-fconc-untrusted` and `epistemic.calibration`.

Evidence requests name a transform and comma-separated
canonical evidence-class names; the core computes their partial-order meet and ceiling. These declarations are
hypothetical algebra inputs and are never admitted as observations, calibration or source verification.

## Invariants

- Only Sim is permitted. Global options may appear before or after a verb; duplicates refuse.
- Unknown options and malformed argument combinations refuse. A missing/unsupported record never silently
  switches to the no-record formula.
- The fcr target guard uses exact values and reports the exact floor in its refusal explanation.
- No handler writes an operational record, loads a real-world identity, sends a message, executes a dispatch,
  or silently promotes a toy result into a real claim.
- Standard output contains envelope JSON only. Diagnostic write failures use foundation I/O exit 5.
- Doctor distinguishes absent integrations from working calculations and reports the compiler actually used.
- Every advertised calculator example is self-contained. Scenario examples read checked-in fixtures from the
  repository root. Ledger diagnostics use the documented disposable durable_journal fixture; they never create
  or change that store themselves.

## Refusals

Usage errors exit 2. Core domain errors retain their registry code and exit. A requested world outside Sim uses
VerbNotAllowed. Negative/invalid strength, invalid specimens and wrong protocol age are checked by core.
Missing binary provenance is an explicit I/O failure; no successful result uses a guessed build hash.
No exit 1 or unknown-effect exit is produced by these read-only commands.

## Supplied driver clocks and staffed dispatch

`driver clocks --input PATH` parses one strict `fconc.driver.clocks.v1` document and delegates to the core
2025 federal property-carrier HOS profile. Complete contiguous history, explicit unknown support, source
edition, designated carrier-day boundary and the applicable 60/7 or 70/8 cycle remain visible. A completed
audit returns decision and planned-end clocks, historical/planned findings and separate short-haul,
ready-mix waiting and construction-restart eligibility. Failure to establish planned admission retains
105 in the audit payload; malformed clocks refuse 606, invalid intervals retain 171 and exact-wire failures
retain 175. No calculation authorizes a driver or discovers applicable law.

`dispatch plan` also accepts `fconc.dispatch.driver-qualified-routes.v1`, requiring all return-qualified
fields plus complete driver clocks with available OnDuty intervals and original-candidate assignments.
The shared planner checks whole chronological selections, including both driving legs and full trip
occupation. Missing bindings, unavailable time, shared-driver overlaps and accumulated-clock violations
withhold a complete combination. Fixed future driving must pass its independent baseline audit. Invalid
fixed work refuses 105 even if all requested pours wait; new assignments cannot cure that baseline.

`driver_qualification` retains all original bindings and baseline audits, independently of load, ticket
and return filtering. Initial, repaired and exact schedules each expose `driver_schedule` with the exact
reconstructed clocks that were evaluated and stable driver references on selected trips. One declared
driver per generated timing is supported. The qualified rolling replay also accepts staffed snapshots
with the continuous-history rules below. All evidence remains supplied Sim data and permission to release is false.

## What it does not claim

BD-011 completion, the KILL-AS fallback, a completed BD-013 or M0, general evidence/provenance registries, full
robot-agent ergonomics qualification, witnessed forecast admission, operational dispatch, protocol authority or real
concrete acceptance. The shell is synchronous because these commands are pure arithmetic and read-only
discovery; it does not claim an admitted runtime closure.

## Supplied scenario replays

Supplied scenario and source-audit commands accept exactly one `--input PATH`. The shared reader requires a regular UTF-8 file of at most
4 MiB, checks its type before and after opening, and bounds actual reads. Collections are bounded at 4096 entries.
The strict JSON parser rejects duplicate keys, floating numbers and exponent notation; each input object also
rejects unknown fields. Exact quantities accept decimal strings or reduced rational objects with canonical
integer strings and a positive denominator. Version and nominal-year fields use bounded JSON integers.
Malformed JSON and noncanonical exact values retain 175; file access failures exit 5, while invalid command
or scenario shapes exit 2.

`econ replay` recognizes immutable exposure identities, remeasures them, and partially or fully settles or
releases them. A `partial_settle` event requires the usual exposure alias, `at_us`, `discount` and `cause`,
a nonempty `cash` array, and exact `remaining_value_major` for the unpaid loss at that event date. The
remainder excludes those payments and is supplied explicitly, not inferred by subtracting cash from a
previous mark. It remains `Open`, including at a zero estimate, until a later full settlement or release.
It preserves currency, nominal year and basis, and discounts each actual payment at its actual payment date.
Every event is applied atomically. The result includes event and exposure detail, actual cash, open liability
and the exact zero-residual PV reconciliation. Quanta are authoritative; a supplementary major-unit rational
may be null if converting that representation alone overflows. Count fields are canonical integer strings.
The `partial_settle` history row's delta is cash PV plus the remaining liability PV minus the prior liability
PV and is included in `settlement_residual_pv`. Past payments remain cash after a later release; identities
cannot be paid twice within or across partial/full settlements. Empty payments, invalid remaining losses,
payment dates outside the previous-valuation/current-event interval and mismatched discounts refuse.
The supplied kernel is additive: it does not implement caps, nesting, allocation or automatic physical-to-
economic linkage. See `fixtures/econ/fx_disc_01.json`, `fixtures/econ/multi_exposure.json` and
`fixtures/econ/partial_settlement.json`.

`ledger audit` checks immutable species/reaction definitions, exact boundary flows, paired internal transfers,
reaction extents and every touched closing stock. It reports species and element balances, distinct HHV/LHV energy
checks, delivery reconciliation and balanced monetary postings. Observed readings remain intact: raw, arithmetic and
physical residuals are reported separately, with quantization receipts tied to their causes. With a `carbon` section
the answer also holds the carbon by state and the CO₂ of each movement by origin; without one its `carbon` is null. It
writes no journal. See `calcination_capture.json`, `observed_scale_bias.json` and `kiln_carbon.json` in
`fixtures/conservation/`.

`forecast replay` requires both registered forecasts for every expected series/period pair, including pairs
whose resolution is null. It validates shared targets, cutoff, horizon, score levels and weights, and checks
input availability and resolution chronology. Revisions and mismatched identities refuse. Complete period
and panel means are available only when their full expected matrix is resolved; partial results retain the
missing denominator and skill_count remains zero. Supplied registration, build and snapshot SHA-256 references
remain distinct from the file's BLAKE3 digest. Matching labels do not authenticate sources or certify physical
support. See `fixtures/forecast/paired_replay.json`.

`forecast calibration` judges whether forecasts hold the shares of outcomes that they promise (`FMT-CALIBRATION-IN-2`).
`promise` names the share that a range should hold, or the levels of the quantiles that the forecasts give. Each period
has one cell for every stratum: how many outcomes there are, and how many the range held, or how many lie below each
quantile and at or below it. `resolved_us` is null while one is missing. Without strata the one key is `all`. With a
`baseline`, a cell also has the sums of the widths and of both losses.

The answer (`FMT-CALIBRATION-OUT-2`) holds the verdict; for the whole and for each stratum an interval and a fault for
the range and for each quantile; the losses; and the state of each monitor. An interval is null where no single share
fits every period. `holds_for` says whether an interval may be read after every period or only once at a planned count.
A bad verdict still exits 0; put `claim` in the file to have an unfounded claim refused (247, exit 3). `skill_count`
stays zero. The rules are in the ledger's CONTRACT.md. See `archive/forecasts/replays/rl-con-08.json`;
`tools/week1/lane_report.py` writes such a file from the settled forecasts of a tape.

The 24 CLI regression tests cover executable valid scenarios, exact results, malformed inputs, substantive
domain refusals, missing forecast resolutions and file-content binding. Registry examples execute against
these fixtures. All outputs retain supplied-Sim or replay-only scope and conservative nondecision metadata.


### Load ticket checks

`fconc load check` evaluates a synthetic ticket's release forecast or discharge reading against its explicit
source, edition, validity interval, clock and limits. Time is in exact microseconds from first cement–water
contact. Release includes the trip to discharge and charged latency. Equality passes. A predicted overrun
returns 101. Missing operative terms or an actual discharge overrun return 102. Both are exit 3.
The command reports separate physical and ticket ages and a remaining margin for each stated limit.
It cannot authorize a load release, verify a waiver or authenticate a source.

### Delivery tickets (BD-007)

`fconc load tickets --input PATH` reads what happened to simulated loads (`FMT-LOADEV-1`, or a saved answer of
`fconc gym loads --events yes`) and works out every delivery ticket. Each comes as a complete `FMT-TICKET-1` with its
digest, and with its age and what was left of its discharge term when discharge began and when it ended. `summary` counts
both, because contracts differ in which of the two the limit is for. `mixes` gives the version that each mix code meant
and when, and `without_ticket` the loads that never got one. `fconc-wire`'s contract has the rules and the refusals.
Another world than Sim refuses 320. The answer says what the events say; it releases, bills and accepts nothing.


### Bills against tickets (BD-041)

`fconc recon run --loads PATH --billing PATH` reads loads as `load tickets` does, and contracts, invoices and credit
memos as one `fconc.recon.billing.v1` document. It works out what each delivered load cost by its contract and lists
every ticket, line and credit that does not fit, with the events, lines and credits behind it. `summary`, `contracts`
and `plants` have the sums. Money is exact: what was due is a span from the least to the most cents that some way of
rounding gives, and an item counts only what lies outside of it. `fconc-wire`'s contract has the rules.

A world other than Sim in either file refuses 320. The answer is a comparison of records that nobody has checked; it
bills, credits and claims nothing. `tests/recon_run.rs` holds it to the answers of `tools/recon/leaks.py`, which is
other code, and to a simulated day of 58 loads with right bills and with 20 planted mistakes. That is the test of
GATE-RMX-RECON-01, whose record belongs to M2 and does not exist yet.

### What each batch left over (BD-035)

`fconc recon margin --loads PATH --billing PATH --costs PATH [--revenue billed|agreed]` reads the first two files as
`recon run` does, and prices of materials, of a truck's hour and of the rest as one `fconc.recon.costs.v1` document.
`batches` has a row for each batch with what it was sold for, what its materials, trucks and other costs came to, and
what is left, also for an hour of the truck. `orders` and `customers` have the sums, the least for an hour first.
`billed` counts invoice lines less credits; `agreed` the least that the contracts give for the tickets, so that the
same loads can be put under other prices. `not_known` says why a batch is open; an open batch has no `left_usd` and is
in no sum, and `summary.not_counted` has the invoices and credits for it. `fconc-wire`'s contract has the rules.

A world other than Sim in any of the three files refuses 320. The answer adds up records that nobody has checked. It is
no profit, and it advises no price. `tests/recon_margin.rs` holds it to the plan's three loads and to the answers of
`tools/recon/margin.py`, which is other code, for four books by both ways.


### In-place core calculations

`fconc quality cores --fc-psi DECIMAL --cores A,B,C` requires exactly three nonempty strengths and computes the
exact mean, minimum, 85% mean threshold and 75% minimum threshold through `CoreAssessment`. It reports the two
inclusive predicates independently; a failed inequality is still a successful calculation. Input validation
retains core refusal codes. In-place core observations have a distinct measurand and synthetic fixture IDs.
Neither passing arithmetic nor the presence of report references implies acceptance, source verification or
permission to act. Investigation transitions are exposed through the core API and the supplied `quality investigate` replay; a persisted CLI case store remains open.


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

### The project's own forecasts in a cell

`forecast import-preledger --tape PATH --store PATH [--witnesses PATH]` reads a `FMT-PRELEDGER-1` tape and its witness
file, by default the one beside it, each at most 64 MiB. It checks every line and every RFC 3161 token
(`fconc_ledger::preledger`), then adds the lines that the cell lacks as one journal entry, byte for byte. The folder is
made if it does not exist. A second import of the same files adds nothing and leaves the checkpoint as it was.

| Case | Answer |
| --- | --- |
| A line, digest, cutoff, marker or token that is not what it claims; a second forecast of one series and period by one method | 222, exit 8; nothing is written |
| The tape's first line is no forecast (`day1.jsonl`, for one) | exit 2 |
| Another writer holds the cell | 224, exit 6 |
| The cell has bytes of an interrupted append | 240, exit 6; `ledger recover` shows them |
| A file cannot be read | exit 5 |

`lanes` counts what the cell holds after the import: `counted`, `late` and `unwitnessed` add up to `registrations`.
`replayed` is true if the tape is byte for byte the one that the lane's Python reader accepted for this build. Only that
reader knows the publishers' release calendars and can make a forecast again from its input. Certificates are not
checked for revocation.

### A forecast of one's own on a lane

`forecast register --lane ID --period P --artifact PATH [--tokens DIR] [--store PATH]` (plan §33.7) turns a
`FMT-FORECAST-REGISTER-IN-1` file into `FMT-PRELEDGER-1` lines by the lane's terms (`fconc_ledger::register`), which
are compiled in from `archive/forecasts/terms.json`. It reads no clock and uses no network: `request` holds what the
timestamp authority has to sign, and `--tokens` the answers, each in `DIGEST.tsr`. Without `--store` nothing is
written. With it the lines go through the same import as the project's tapes.

| Case | Answer |
| --- | --- |
| A file, lane or period in another form; `--tokens` without an answer for any of the forecasts | exit 2 |
| A duplicate key or a value that is no exact decimal | 175, exit 3 |
| A series that the lane doesn't have; a release date other than the one in the project's forecasts | 216, exit 3 |
| Quantiles that cross, or levels other than the lane's | 244, exit 3 |
| An answer that is no timestamp of the forecast; another forecast of the series and period by the same method | 222, exit 8; nothing is written |
| Written at or after the cutoff | exit 0, `Late` |
| The cell is held by another writer or has bytes of an interrupted append | 224 or 240, exit 6 |

Not checked: `recorded_at` beyond what the timestamp shows, the digests of the program and the data, and a release
date for a period that the project has not forecast (`release.on_tape` is false then). No registration enters a lane's
sealed test. Refusal 410 is not built.

`forecast results --store PATH [--lane ID] [--period P]` (plan §10.6) reads a cell under a shared lock, checks every
line and timestamp again and holds the forecasts against `archive/forecasts/outcomes.json` by `fconc_ledger::results`.
It writes nothing. Rows are rounded to six decimals, a half to the even digit; sums and comparisons are exact. It
lists at most 50 scored forecasts and says how many it left out.

| Case | Answer |
| --- | --- |
| No forecast fits `--lane` and `--period` | exit 2, with what the cell holds |
| A line or timestamp that is not what it claims, or a damaged cell | 222, exit 8 |
| A line with so many digits that its exact score does not fit | exit 0; that line has no score, `TooManyDigits` |
| The cell is held by a writer or has bytes of an interrupted append | 224 or 240, exit 6 |
| No such folder | exit 5 |

It tests nothing and counts no skill. It cannot see forecasts that were never put into the cell, or how many methods
were tried.

### Durable ledger diagnostics

`ledger verify --store PATH` takes a shared lock and checks the complete committed journal, referenced CAS
objects and MMR checkpoint. It refuses interrupted publication with code 240/exit 6 and committed corruption
with code 222/exit 8. It never opens a writer or changes the writer epoch. `ledger restore-verify` additionally
requires the exact independently retained cell, sequence, last-entry digest and MMR root; any mismatch is
239/exit 8. A held writer lock refuses 224/exit 6. Foundation I/O failures retain exit 5.

`ledger anchor --store PATH` prints the checkpoint as the line that a time stamp authority is to sign, with its
SHA-256 and the RFC 3161 request for it; a cell without entries is a usage error. With `--anchor FILE --token FILE` it
first checks that the answer in the token file is DigiCert's for exactly that line (else 222/exit 8), then that the
store still begins with the entries behind it (else 239/exit 8), then its age (225/exit 6). Only the last needs
`--as-of`; it may be 31 days, the registered cadence, or the number in `--within`, and `held.within_days` tells
which. Entries added since do not matter, and `entries_since` counts them. It writes nothing, uses
no network and reads no clock. An anchor file that is no JSON or has a key twice refuses 175/exit 3; JSON in another
form than the program writes is a usage error.

`ledger recover --store PATH` is a successful read-only preview for either a clean or interrupted store. It
reports the committed checkpoint, committed journal byte count, tail byte count and every relative orphan
filename. It does not create an archive, truncate a suffix, remove a file or apply recovery; `--apply` is a usage
error before opening the store.

`ledger recover-apply --store PATH --cell N --seq N --last HEX --root HEX` performs the recovery. The four values
are the ones the preview printed; any other checkpoint refuses 239/exit 8 and writes nothing. It holds the writer
lock, copies every uncommitted byte into `orphans/<receipt>/`, flushes the copies and their receipt, and only then
removes the originals. It never commits a journal tail, never changes the committed prefix, and refuses a damaged
one with 222. On a clean store it writes nothing and says so. If it is interrupted it refuses 240/exit 6 and can
be run again.

`ledger backup --store PATH --to DIR` reads a clean store under a shared lock and writes its committed history into
one file in `DIR`, named after the checkpoint, then reads that file back. `DIR` must exist and may not be inside the
store. A second backup of the same checkpoint checks the file and reports `writes_performed: false`; a damaged file is
222/exit 8 and is not replaced. `same_disk` tells whether store and backup are on one mounted disk. The file is neither
encrypted nor signed, and holds neither uncommitted bytes nor `orphans/`.

`ledger restore --from DIR --store NEW --cell N --seq N --last HEX --root HEX` makes a new store from it. The four
values are the ones to keep apart from the backup. If anything is at `NEW` already, or `NEW` is inside a store, exit 5. If `DIR` has backups of this
cell but none of this checkpoint, 239/exit 8, and the message names their sequence numbers and no digest. A damaged file
is 222/exit 8. The store is built in `.NEW.restoring-PID` beside its place, checked, and moved there whole, so a failure
leaves no store. A killed restore can leave that folder, which may be deleted. If only the last flush of the folder
fails, the store is there and the answer is 240/exit 6. Its next writer continues with a newer epoch than any in the
history. Nothing stops a second writer on the old store: whoever restores must retire it.

All checkpoint integers and byte counts are decimal strings. Hashes are lowercase hex. Non-UTF-8 orphan names
have `relative_path: null` and retain their exact platform OsStr bytes in `encoded_path_hex`. Paths are output
data, never interpolated into shell commands. The diagnostic envelope remains nondecision; code 240 describes
the store's interrupted publication, or an interrupted recovery, with `partial_recoverable`. No unknown effect and
no authority-bearing receipt is claimed: the recovery receipt names an archive folder and proves nothing about who
ran it.

The registry examples use the disposable fixture created by:
`cargo run --locked -p fconc-ledger --example durable_journal -- ./toy-ledger`.
It must be a new directory. The example's separately printed checkpoint can then be retained to check a backup, for
which the examples use an existing folder `./ledger-backups`.
These commands do not replay domain certificates, authenticate principals, register anchors or reconcile newer
external state. Doctor reports the local durable capability separately from the unimplemented runtime/sealer.

## Certificates and replays

`certify COMMAND...` runs another command and prints its FMT-CERT-1 certificate (the ledger's CONTRACT.md). `replay
--certificate PATH` takes a certificate, or a saved answer of `certify`, reads the named files again, runs the command
and compares.

- The files are those that the command's registry row names: an option followed by `PATH` or `FILE`. They are digested
  before and after the command runs; a file that changed in between is an I/O failure (exit 5).
- `certify` passes a refusal of its command on, with the code and exit. `replay` refuses 221 when the program now
  refuses a command that the certificate has an answer for.
- `replay` refuses 220 when the certificate promises more than the command gives: `BitwisePortable` for `twin bounds`,
  `Exact` for the others.
- No certificate (exit 2) for `certify` and `replay` themselves, `doctor`, `gym env`, `mirror verify`, the `ledger`
  commands on a store, `forecast import-preledger`, `forecast register` and `forecast results`.
- A replay runs only commands that read, but it does open the files that the certificate names.

## Source-rights audit

`sources audit --input PATH` evaluates the complete supplied source ancestry through
`fconc_core::source_rights`. The strict `fconc.sources.rights.v1` input includes source matrices, source
terms SHA-256 references, work kinds, confidentiality labels and the requested use context. Limits
are the existing 4 MiB file/4096-element bounds; exact cache ages and times use decimal strings.

The response reports the nine per-operation rights meets, all source-tagged obligations, the original
source and request declarations, and every violation for the selected operation. A valid audit exits
0 even when `admitted` is false: this command evaluates the metadata and never executes the requested
access, analysis, cache or publication. Invalid records refuse at the envelope level. Denied or
Unknown ancestors cannot be repaired by another source's permission. Missing notice entries retain
their source identity in the findings, even when two sources share identical notice bytes.

The parser supports Public labels and tenant, firm, CBI, personal-data and embargo restrictions;
catalog source names used in CBI labels are mapped to deterministic synthetic fixture IDs for this
audit. It does not read credentials or authenticate source identity, terms, grants, metadata, actual
purpose or completeness of ancestry. All claim limits remain false. Successful envelopes bind the
complete response and exact file bytes, so editing a file at the same path changes the result anchor.

The registered examples and robot guide explain every input variant. Black-box tests cover successful
attribution, dropped/relabelled notices, unknown terms, independent Access and explicit Denied rights,
tenant/CBI boundaries, conflicting ancestry, exact JSON rejection and source-byte anchor changes.

## The source registry and the archive (BD-106)

`mirror catalog [--family NAME]` and `mirror rights --source ID --op NAME` answer from `registries/sources.toml` and
`archive/first-print/`, both compiled in, through `fconc_core::source_registry`. `mirror verify --repo PATH
[--objects PATH]` reads the manifest and the files of a checkout. `mirror clocks [--source ID] [--at UTC]` lists the
manifest's dates. None of them writes or uses the network.

- The envelopes of `catalog` and `rights` say `ObservedPublic` and are dated by `last_evidence_us`: for `rights`, the
  day the newest cited page was read. They are never decision grade.
- `held` counts fetched files, those recorded as lost, extracts and failed fetches. A file fetched for several sources
  under one label counts for each of them.
- `rights` exits 0 whether the answer is yes or no; `allowed` holds it. Unknown and RequiresPermission are a no. For a
  label the strictest of its sources decides. `quotes` shows every cited sentence and marks those that grant the use.
  A source that is not in the registry refuses 250; an unknown operation is a usage error (exit 2).
- `clocks` keeps apart the period a file covers, its release, the server's last change and the capture. The period comes
  from the manifest or, with its place named in `covers_from`, from `archive/first-print/periods.jsonl`. With `--at`,
  `at_that_time` is `InHand` only for a file captured by then. A file captured later is `SameBytesOnline` if the server
  last changed it before then, and otherwise is never presented as what a reader then had. A release time that is
  missing for one series of a file counts as missing for the file. The plan's publication policies, events and
  `mirror availability` are not built (§33.7).
- `verify` compares length and SHA-256, or BLAKE3 for a file over 64 MiB, which it reads in parts. It checks every file
  before it answers. If any is missing it refuses 272, otherwise 222 if any changed, and the refusal names them all.
- Without `--objects`, files kept outside the repository are `NotChecked` and the exit is 4. A missing file that
  `losses.jsonl` records is `Lost`, with its cause, and is no error.
- A manifest line that cannot be read, or a path that leaves the checkout, exits 8. An unreadable file exits 5.
- `verify` trusts the manifest it is given. It does not show that the manifest is the original one.

## Complete supplied strength investigations

`quality investigate --input PATH` opens the individual-deficiency case from a complete supplied
acceptance test and applies ordered validity, structural, comparative-NDT, core, additional-testing,
remediation, skip and closure events through `StrengthInvestigation`. Three executable fixtures cover
closure without cores, inclusive passing core thresholds, and additional testing followed by remediation.
The strict input marker is `FMT-QUALITY-INVESTIGATION-1`; the robot guide documents every operand.

Protocol, graph, test, element, specimen, evidence and determination labels map to deterministic file-local
synthetic IDs with their kinds preserved. Every supplied determination must match all case-scope axes and
its branch, and retains its evidence and rationale. Original specimens cannot become in-place cores.
The built-in graph requires the appropriate follow-up and an explicit closure determination. Core numerical
predicates do not decide an engineering disposition. Exact event retries are idempotent, including after
closure, while replacements and skipped mandatory branches refuse.

The output preserves the original test even when it is invalidated, all supplied input, the synthetic ID map,
findings, exact core assessment, pending obligations and an event-by-event trace. Successful responses bind
the exact input bytes and complete result. This is a supplied Sim replay without durable writes, external
report verification or engineering authority. Arbitrary graph execution and a persistent case store remain
outside this command. Tests exercise all three complete routes, open cases, retry and scope behavior,
mandatory obligations, specimen reuse, wrong ages, malformed exact input and changed-byte anchors.

## Registered quality-season reporting

`quality season --input PATH` accepts `FMT-QUALITY-SEASON-1` and exposes the core reporting-season replay.
The root fields are `schema`, `protocol`, `season_start_us`, `season_end_us`, `as_of_us`, `roster` and `reports`.
Protocol identity, criterion/graph/approval, project/family, specified strength, exact test age, tolerance,
reporting lag, geometry, laboratory, method, allowed invalidation reasons and pin time are all explicit.
The complete roster contains test/sample identities, first-contact/sample/registration times and every
specimen assignment, with its original role and age. Reports are separate and refer to registered tests.
Each specimen observation retains break and report times and either an exact strength or a scoped
invalidation reason, evidence and determination. Canonical exact strings and strict unknown/duplicate-key
checks apply. Source labels mint synthetic identities in stable order before report values are decoded.

Output `FMT-QUALITY-SEASON-OUT-1` preserves every registered position. Pending/overdue tests have no mean,
criterion or future availability timestamp. Observed individual criteria remain usable while a three-test
window waits for an intervening report. Every evaluated rolling window names its exact registered members.
The report includes complete visible observations, retained invalidations, report deadlines and actual late
arrivals, current cases with pending obligations, the chronological case tape and historical merge aliases.
Protocol and roster identities remain available without exposing future report-only references.

`fixtures/quality/season_delayed_report.json` stops on day 14 with a missing fourth result and two separate
trend cases. `season_report_runout.json` advances the same input to day 17: the late result joins the two
episodes into one case with five overlapping windows. Sampling ended on day 8; the reporting continuation
does not discard later results. `ReportsComplete` leaves all case obligations unresolved, and no economic
value, acceptance decision or physical execution is inferred. The command is read-only supplied Sim data
with `decision_grade: false` and the normal eight false claim-limit flags.

## Source availability audit

`sources availability --input PATH` replays strict `fconc.sources.availability.v1` metadata through
`fconc_core::source_availability`. It reports five independent clocks, complete ordered history, lifecycle,
normalized archive coverage, every requested first-print support decision, immutable scoped assertions and
the current assertion head for each facet. The complete supplied input remains visible and its exact-byte
digest binds the envelope. No source, archive, policy, assertion or ledger is modified.

All supplied history, policy registration, archive audits and assertion searches must be known by the
scenario cutoff. Support requests independently check their own cutoff. Unsupported archive intervals or
invalid first-print captures are retained as refused rows (278) alongside the other results; an otherwise
valid audit still exits 0. Invalid clock history, assertion scope or malformed input refuses the command.
A reporting deadline alone cannot expire a publication window, and failed or empty queries cannot prove zero.

The executable fixture demonstrates explicit publication-window expiry, a failed query, late recovery,
admitted/refused/admitted partial-archive supports and a superseded production-availability assertion.
Regression tests also cover future information, prospective capture, repeal with preserved historical support,
strict JSON, scoped claim limits, canonical assertion digests and changed-file anchors. All metadata remains
supplied and unverified, and neither archive admission nor a claimed series establishes counted forecast skill.


## Pinned civil-time projection (`time project`, `GATE-TZ-01`)

`time project --input PATH` projects UTC instants to civil dates/months or resolves local wall readings through
`fconc_core::time::SiteCivilTime` over a caller-supplied pinned transition table (`fconc.time.project.v1`), never
consulting the host OS timezone database. All exact timestamps, offsets, and site namespaces cross JSON strictly
as canonical decimal strings (`scenario::load` + `ExactInt` / `parse_exact_u64`, refusing `175` on JSON numbers,
negative unsigned fields, or duplicate keys, and `172` on overflow).
Missing/blank `tzdb` or zone pins refuse `237`, spring-forward gaps or ambiguous fall-back folds under strict policy
refuse `238`, and out-of-support instants refuse `171`. The executable fixture `fixtures/time/chicago_dst_projection.json`
exercises the Chicago 2026 fall-back fold under `earlier` policy, and `tests/time_project.rs` exercises UTC<->civil
round-trip plus `238`, `237`, and `175` refusals.

## Dispatch reservations

`dispatch reservations --input PATH` replays a supplied `fconc.dispatch.reservations.v1` schedule.
Resources declare positive whole-slot capacities. Bookings identify every resource they need and a half-open
service window. Use `reserve` with an exclusive conversion deadline, or `book_order` with a firm order ID.
A `convert` event transfers the reserved slots to the order in place. A `cancel` event releases a cancellable
booking before service, and `tick` advances the simulation clock. Event IDs identify exact retries.

Queries report the minimum number of free slots throughout each requested window as of the final event.
The result includes the input digest, allocation states, order IDs, claims and replay counts.
A conflicting claim or an expired conversion returns `FCONC-REF-866` (exit 3).
The executable scenario in `fixtures/dispatch/reservations.json` covers a pump, four trucks and two pours.

## Market reservation comparison

`market reserve --input PATH` accepts `fconc.market.reserve.v1`. The plant window supplies volume, resource
identity, offer, exercise and expiry times, and the service interval. Terms define the fee, invoice credit
rule, projected delivery invoice and fulfillment cost, salvage margin, and alternative firm margin.
Every amount shares a nominal USD price year. The command returns the four capacity positions, cash
collected at booking, projected invoice and margins, exact break-even probability, and the preferred
choice at each supplied award probability. The worked scenario is `fixtures/market/reservation.json`.

## Batch yield audit

`yield audit --input PATH` reads `fconc.yield.audit.v1` and returns the exact input digest, supplied observations,
load mass residuals, volumetric yields, and the scoped cement reconciliation. The fixture is `fixtures/batch/yield_audit.json`.

## Causes of a yield difference

`yield causes --input PATH` reads `fconc.yield.causes.v1`: 8 to 400 readings of one silo with the cement received,
batched and designed between them, and optionally test weights on the batch scale, a weighed draw-down of the silo and
tests of fresh loads. `causes` gives one state for each of five causes and the measurement that settles it.
`with_batching` and `with_stock` give the two patterns in the readings with their 99% ranges and the least difference
that such readings would mostly show, `scale_test`, `draw_down`, `dosing` and `water` what the measurements say,
`noise_rule` the shares that KILL-CONS-1 compares. Shares are percent with two decimals, half away from 0. The rules
stand in `fconc-core`'s contract.

Refusals: 110 for a scale test that does not cover the batches or says nothing; 171 for a test outside of the period,
for a scale that was adjusted within it, and for two tests of the scale less than four fifths of the period apart; 172 if a
sum does not fit; 175 for a number without quotes; 190 for numbers or counts outside of what the method takes. The
command reads supplied records only, looks nothing up and shows no cause without its measurement.
`tests/yield_causes.rs` holds it to the answers of `tools/batch/causes.py`, which is other code, for 22 simulated
plants. The gate for planted faults belongs to M1, and its record does not exist yet.

## Dispatch plan

`dispatch plan --input PATH` accepts `fconc.dispatch.plan.v1`. The output retains selected trip identities,
waitlist reasons, total served volume and the exact comparison when the finite search fits its bound.
See `fixtures/dispatch/plan.json` for a complete schedule with a continuous pour and competing work.

## Raw-mix optimization

`rawmix solve --input PATH` reads a finite dry-lot scenario, costs in a common nominal USD year, and a pivot budget.
All stated LSF, SM and AM windows and denominator floors are imposed on each simultaneous assay.
Output reports the verified minimum cost, draws, achieved ratios, finite support, and named dual multipliers.
Insufficient stock or incompatible rows return a verified Farkas explanation (454). A pivot limit before any
feasible point returns refusal 451. After a feasible draw exists, exit 4 carries a degraded Sim result with its
lot quantities, exact cost, independently verified stock-only lower bound, absolute gap and budget code
451. The incumbent has `verified_optimal = false` even if its objective already matches the bound.
The fixture is `fixtures/rawmix/finite.json`.

## Maturity applicability

`maturity applicability --input PATH` accepts `fconc.maturity.applicability.v1` and reports the thermal clock,
individual exposures and an applicability decision for the supplied mix calibration. A scoped claim refusal
withholds the estimate while retaining the clock and its observations.

`dispatch plan` also accepts `fconc.dispatch.routes.v1` with route durations, shifts, offered plant starts,
truck/route payload qualifications, and allowed site holds. `fixtures/dispatch/routes.json` exercises this form.

## Which approvals cover a use (GATE-DETERM-01)

`quality approvals --input PATH` reads `fconc.quality.approvals.v1`: `approvals` and `uses`, at most 4,096 of each and
100,000 pairs. It emits `FMT-QUALITY-APPROVALS-OUT-1` and exits 0 whether or not a use is covered; read `uncovered`.
`fconc_core::determ` judges.

- An approval that software issued, whose document nobody verified, or that ends before it begins is not recorded: its
  row has `recorded: false`, the refusal and `why`, and it covers nothing. The others in the file are judged all the
  same.
- A use is covered by an approval of the kind that it needs, for the same `subject` byte by byte, all of whose
  conditions it meets, on a day from `valid_from` to `valid_through`, both included. A revocation counts from its
  `effective` day once it is `on_file` by `known_on`; an approval counts once it is on file by then. Without
  `known_on` that is the day of the use.
- `Dispatch` is a need that no approval meets, and no approval may be given as one.
- `why_not` lists, for a use that nothing covers, every approval of the same kind or for the same subject with all
  that is in the way. `revoked_from` of a covering approval is a revocation that is on file and still ahead.
- Two approvals or two uses with one id, an unknown field, kind or issuer, a day that is none, and more pairs than
  allowed are usage errors (exit 2).
- Nothing is authenticated: `document` and `verified` are the file's word. The answer binds the file's bytes by
  `input_digest`.

## Raw-mix recipe audit

`rawmix check --input SCENARIO --recipe RECIPE` evaluates a supplied quantity for each declared lot, on finite
assay support or an independent oxide box. It reports the signed slack of each original row, implicit
nonnegativity bounds and the exact cost. A well-formed candidate outside a limit returns a completed audit with
`feasible_on_set: false`. When given a successful solver envelope it also checks the scenario byte digest
and the original primal/dual proof. For a budget-limited solve the checker recomputes feasibility, cost,
the cheapest stock-only lower bound and the gap. A mismatched or inconsistent certificate refuses with 453.

`rawmix solve`, `mix solve` and both checks go through `fconc_core::wide_lp`: where a number on the way to an answer,
or in the check of its proof, does not fit `i128`, whole numbers of any length take over;
`fixtures/rawmix/five_lots.json` is such a case. `rawmix solve` writes out an answer that itself needs more than 38
digits, and `rawmix check` takes numbers of up to 1,000 digits from a saved answer. Beside each draw stands `about_t`
and beside the least cost `about_usd`, rounded to three decimals; the check refuses one that differs from the exact
number (453). `mix solve` refuses with 172 where the answer itself does not fit. `tests/solver_oracle.rs` sends the
120 mixes of `fixtures/solver/oracle.json` through both commands and compares with HiGHS.

## Ticket-qualified planning

`fconc.dispatch.ticketed-routes.v1` adds one dated discharge term per pour and first-contact evidence per load.
The generator filters candidates through the existing Sim forecast conduct check at the supplied start or finish
of discharge. Output includes the conduct scope, withheld reasons, and margins of selected trips.
Older timing inputs retain their existing behavior and identify their timing-only scope.

## Measured-load-qualified dispatch planning

`dispatch plan --input PATH` accepts `fconc.dispatch.load-qualified-routes.v1`, retaining every field of the
ticketed-route schema and adding two arrays. `route_segments` contains `{route, segments}` mappings for declared
route identities. `load_evidence` entries contain `pour`, `load`, `route`, `truck`, `batch_us`,
`added_site_hold_us`, `volume_yd3` and `audit`; the nested audit uses the complete `fconc.load.limits.v1` schema
and the existing exact quantity decoder. Candidate times, counts and volumes use canonical integer strings.
The input remains a regular UTF-8 file of at most 4 MiB, with strict object fields and duplicate-key rejection.

Evidence keys match original generated candidates by all six identity fields, before any qualification removes
alternatives. The declared volume must equal the requested indivisible load volume. The nested audit's vehicle,
ordered route-segment sequence and decision time must match the candidate's truck, supplied route mapping and
planned departure exactly; conflicting context is retained and refused, never rewritten to pass. Each evidenced
drum-volume interval must contain the requested volume. No nominal-density conversion supplies a missing weight.
The core also bounds aggregate evidence work across candidates, rather than applying independent per-audit limits
without a combined bound.

Every supplied load audit runs before ticket filtering, including audits whose candidates also fail their ticket.
The ticket qualifier sees the original expansion so that revolution evidence for a load-refused candidate is
still consumed and evaluated. Only candidates passing both checks enter the returned finite instance. Insertion,
bounded repair and the exact oracle all use that same instance; no later scheduling pass can restore a refused
candidate. A missing alternative for any required load leaves its entire pour waitlisted, with no partial
capacity allocation.

Permit scope is checked against the actual generated vehicle and declared route segments. Its validity must cover
the complete loaded outbound interval `[departure, site arrival)` in addition to the standalone audit's check at
departure. Expiry exactly at a later arrival passes; expiry before arrival or a known vehicle/route mismatch
uses 104. Departure itself must still fall inside the permit's half-open validity interval.
Missing candidate evidence, unknown measurements or scope, and uncertainty overlap fail closed with 103.
Per-candidate core audit failures remain explicit `audit_error` results, including arithmetic overflow 172.
Unmatched candidate evidence and exhausted aggregate work bounds refuse the complete request with 606.
Duplicate evidence or route-mapping rows and unknown JSON fields are usage errors; malformed
exact values and duplicate JSON members retain 175.

`load_qualification` reports `CompletedAudit`, every original candidate's full load report or audit error,
candidate-binding and journey findings, independent `load_refusal` and `ticket_refusal`, and combined admission.
The existing `ticket_qualification` retains full ticket refusal explanations. An otherwise valid planning request
still succeeds when every candidate is withheld and every pour is waitlisted. Selected trips in the insertion,
repair and oracle schedules include `load_audit_ref: {pour, load, alternative}`, a stable named identity matching
the candidate row's `identity`, independent of filtered array indices.

The complete supplied dispatch document is retained in `load_qualification.supplied`. Nested audits reuse the
containing file's exact-byte digest, explicitly labelled
`audit_digest_scope: "ContainingDispatchInputFile"`; the complete output remains bound into the envelope anchor.
The conduct scope is `SuppliedTicketAndLoadChecksAtPlannedDeparture`, with `permission_to_release: false`.
Observation availability, sources, permits and required-manifest completeness remain unauthenticated supplied
declarations. This path does not evaluate driver HOS or perform operational dispatch. The separate qualified
rolling-replay schema is described below. Older dispatch schemas retain their existing behavior and scopes.

Run `fconc dispatch plan --input fixtures/dispatch/load_qualified_routes.json`. Its overweight `T-heavy`
candidate and ticket-refused `T-ticket` candidate remain visible while all three schedulers select `T-ok` for
8 yd³. The fixture also exercises a permit expiring exactly at arrival. CLI regressions cover these independent
checks, contradictory candidate bindings, missing evidence, per-candidate errors, whole-pour withholding with
a competing order, stable audit links, exact decoding and deterministic source-byte provenance.

## Matched acceptance-scope mix comparison

`mix compare --input PATH` accepts a strict regular UTF-8 `fconc.mix.compare.v1` document of at most 4 MiB.
Top-level fields are `schema`, `at`, `reference`, `candidate` and optional `cement_response`; `at` must be
`Acceptance`. Each side supplies `mix`, a hexadecimal `mix_version`, `scope` and a documented `dispersion`
record. Labels are file-local synthetic identities and version digests are supplied `MixVersionId` values;
neither authenticates a historical record.

The common scope pins project, family, protocol/version, criterion `ACI318-19-26.12.3.1`, FCR rule
`Plan20.3.FCR`, specified psi, age/tolerance, specimen geometry/cure/lab/method, sampling point, and one named
population on a nonempty half-open microsecond interval. Both scopes must match exactly. Dispersion uses
`kind: Documented`, the same rule, `standard_deviation_psi`, `observations` and a record label. The existing
sample-factor table supports 15, 20, 25 and at least 30 observations; one record label cannot carry
contradictory dispersion or counts. Exact quantities are decimal strings or reduced rational objects;
counts, versions and clocks are canonical decimal strings.

Optional `cement_response` declares `material: Cement`, `volume_basis: YieldedConcreteYd3`, a positive exact
`psi_per_lb_per_yd3` and evidence label. Its optional price requires `currency: USD`, `basis: Nominal`, a
canonical year in 1–9999, nonnegative exact `usd_per_lb` and its own evidence label. No response, price,
currency, mass or volume conversion is inferred. Signed deltas preserve reference-minus-candidate direction.

Output `FMT-MIX-COMPARE-OUT-1` binds original bytes through `input_digest` and records `matched_scope`,
`comparison_kind: MatchedRequiredAverageFloor`, `acceptance_probability_status: NotEvaluated`, complete
reference/candidate calculations and signed `required_average_reduction_psi`. Each calculation retains the
record identity, sample count/factor, both formula branches, governing branch, floor, margin and source status.
Optional `cement_equivalent` echoes supplied assumptions, marks them `Assumed`, and sets
`actual_savings_established: false`; absent response or price leaves the corresponding result null.

Mean-only, scope, record or assumption-basis mismatches refuse 111; unsupported sample factors remain 115;
negative strength/dispersion retains 130, time overflow 169 and exact arithmetic overflow 172. Duplicate keys
and invalid exact-number representations retain 175. Schema/shape errors use exit 2, read errors exit 5, and
a completed valid calculation exit 0. This supplied Sim floor comparison does not prove equal acceptance
probabilities, actual savings, record authenticity, mix qualification or acceptance, and does not close the
full M1 matched-probability gate.

## Matched acceptance probability under supplied joint laws

`mix match-risk --input PATH` accepts a strict regular UTF-8 `fconc.mix.match-risk.v1` document of at
most 4 MiB. Fields are `schema`, `at: AcceptanceProbability`, `target_probability`, `reference`,
`candidate`, `reference_law`, `candidate_law` and optional `cement_response`. Both mix records and
the optional response/price assumptions use the unchanged `mix compare` shapes and matching rules.

Each law has `id`, the matching 64-hex `mix_version`, a supplied `evidence` label, `sampled_at_us`
and `paths`. Sample times are canonical i64 microsecond strings, strictly increasing, identical between
the two laws and inside the common support. A path has a unique `id`, a strictly positive exact
`probability`, and signed exact `offsets_psi` at every sample time. Weights sum exactly to one and
every test position has exactly zero expected offset. Limits per law are 1024 paths, 128 tests and 32768
offsets. Empty, oversized, nonnormalized, noncentered, conflicting or misbound laws refuse 111.

`FMT-MIX-MATCH-RISK-OUT-1` declares `law_scope: SuppliedFiniteJointLaw`,
`probability_semantics: ExactConditionalOnSuppliedLaw` and
`matching_rule: MinimumMeanAtOrAboveCommonProbability`. It binds original bytes with `input_digest`
and retains both complete supplied laws and documented-floor calculations. For each side it reports
the weighted path-threshold quantile, its cumulative probability bracket, the nonnegative physical
support bound, final required mean, all binding constraints, whole-series criterion/trigger probabilities,
overshoot, dependence diagnostics and exact path thresholds. The original floor and risk-matched mean
differences remain separate and signed ReferenceMinusCandidate.

Every individual test and overlapping three-test window is evaluated jointly. The final mean must also
meet the documented required-average floor; probabilities at that floor are null if it would imply
negative physical strengths. `achieved_probabilities_equal` exposes equality rather than inferring it
from a shared minimum target. Effective test counts describe model variance and never independent
calibration units. Optional response and price assumptions apply to the required-mean difference.

Run `fixtures/quality/matched_risk_dependence.json` to see equal marginal dispersion but different
dependence raise the candidate mean from 4692.96 to 5024 psi at a 99% target. Run
`fixtures/quality/matched_risk_variance.json` to see a 512-to-412 psi dispersion change under common
dependence lower the required mean from 5024 to 4824 psi. The latter fixture's explicit 8 psi per lb/yd³
response and USD 0.077/lb nominal price produce assumed 25 lb/yd³ and USD 1.925/yd³ equivalents.

Domain refusals retain 111, 115, 130, 169 and 172; malformed canonical encodings retain 175. Schema errors
use exit 2, read errors exit 5, and a completed calculation exit 0. Results explicitly retain
`empirical_calibration: NotAssessed` and `generalizes_to_unlisted_paths: false`. This supplied Sim
calculation provides no record authentication, mix qualification, actual-savings finding or operational
acceptance; empirical and sealed-world gate obligations remain open.

## Exact concrete mix proportions and independent audit

`mix solve --input PATH` reads `fconc.mix.solve.v1` through the strict, bounded scenario decoder.
It exposes the core moisture-aware absolute-volume LP without adding dependencies or alternate numerical
solvers. Every material retains its source, dry-stock basis, density basis, moisture and absorption.
`FullDeficitAbsorption` is required; delayed uptake belongs to the separate water kernel.
The output reconstructs the batch and rechecks the original-row certificate and cost. Finite stock
infeasibility returns verified Farkas multipliers (454); a budget stop before feasibility refuses 451,
while a checked incumbent uses degraded exit 4 with an optional verified dual lower bound and exact gap.

`mix check --input SCENARIO --recipe RECIPE` accepts `fconc.mix.recipe.v1` or a complete successful/degraded
solve envelope. A plain recipe names every material exactly once; order does not affect its interpretation.
The checker evaluates all original constraints and implicit nonnegativity bounds without rerunning the
solver. An infeasible candidate returns `feasible: false`. `as_batched` tells of every recipe, in rounded decimals,
the volume it makes at the stated air fraction, its yield, dosage water, ratios and mass, and whether it meets the
limits other than exact volume and water, judged with its own water; it is null where its numbers do not fit.
A saved solve must additionally match exact
scenario bytes, all source properties and physical batch fields, optimality or budget status, and any
claimed original-row proof. Malformed exact values retain refusal 175; altered proofs refuse 453.
The envelope binds both scenario and recipe digests and the full emitted result.

Fixtures: `fixtures/mix/absolute_volume.json` and `fixtures/mix/recipe.json`.
CLI regressions cover known-answer masses/cost, moisture and project-limit changes, independent recipe
and saved-proof checks, infeasibility, pivot-budget outcomes, tampering and strict wire/provenance rules.
This is a bounded CLI integration of BD-020, not closure of its broader solver qualification gates.

## Event-driven finite dispatch simulation

`dispatch simulate --input PATH` accepts `fconc.dispatch.simulate.v1`. Required fields are `schema`,
`initial`, `until_us`, `budget` and `events`. The initial snapshot must use finite `fconc.dispatch.plan.v1`
alternatives; route, ticket, measured-load, driver and returned-inventory schemas are not silently downgraded.
The budget has canonical string `max_records` and `max_decisions` counters, bounded at 16,384 and 64;
zero is allowed and causes a degraded result before the first tick that needs the exhausted resource.
There are at most 256 reveal events. All clocks and volumes retain
the shared lossless integer encoding, unknown fields refuse, and duplicate JSON members refuse 175.

Events have unique nonblank `id`, exact `at_us`, and a closed `kind`: `release_order` carries `order` in
the existing pour shape; `cancel_unstarted` names a `pour`; `block_resource` carries a `commitment` in the
existing resource-occupancy shape. Chronology and independent bounds are checked by the core simulator.
Only revealed orders enter the planner. Cancellation withdraws unstarted loads; acquired trips continue
their supplied timetable without claiming a returned-material disposition or new operational authority.

The simulator orders releases, reveals, revalidation and acquisitions at each tick. Reveals at the same
time use transcript order and produce one planning decision. Known commitment expiries cause replanning;
while dispatch is withheld by a conflict with acquired work, physical resource releases also retry it.
The core owns actual acquisitions, so a saved future selection cannot become completed history merely
through elapsed time. Existing public rolling-replan timetable semantics remain unchanged.

Results expose `started_at_us`, `as_of_us`, `until_us`, `stop`, `pending_at_us`, work counters, every decision, acquired-load
phases and elapsed-since-batch clocks, cancelled pour names, and separate batched/discharged/returned
volumes. The trace digest is BLAKE3 over `fconc-dispatch-trace-v1\0` followed by the canonical encoded trace.
Exact source bytes and the complete output are bound into the enclosing envelope. `Stop::Complete` means
the requested clock horizon was processed, not that all requested loads were delivered. Record or decision
exhaustion returns degraded exit 4 at an atomic tick boundary, retaining only committed execution facts.
`pending_at_us` identifies the first wholly unprocessed tick, including an initial tick that did not fit;
it is null on completion. `as_of_us` remains the initial clock if no tick was committed.
Scenario I/O errors use exit 8; usage and domain failures retain their registered classes.

`fixtures/dispatch/simulate.json` exercises a same-tick cancellation, completed truck release, outage and
new order. Its hand-derived result is 20 yd³ discharged and returned. Regression tests also cover repeat
determinism, hidden future orders, partial work budgets, mid-discharge horizons, malformed exact clocks,
unknown evidence fields and duplicate identities/JSON members. These tests do not close BD-021's full
two-target, freshness, tenant-schema, identity-mixing or LabRuntime gates. The command is a timing/capacity
Sim scenario with one native dispatcher and no permission to release equipment.

## Supplied route-phase dispatch execution

`dispatch simulate --input PATH` accepts `fconc.dispatch.simulate.routes.v1`. It uses the shared strict UTF-8 parser
and exact byte digest, reuses route expansion and the existing insertion/repair planner, then runs the selected
trips through `core::dispatch::simulation`. This is a bounded timing/capacity execution slice for BD-021; it does
not complete the sealed world, gym or operational dispatch integrations.

The outer document has these closed fields. Every integer, including ranks and budgets, is a canonical decimal
string. Microsecond clocks fit signed i64; durations are nonnegative signed i64 values.

| Field | Contract |
|---|---|
| `schema` | Exactly `fconc.dispatch.simulate.routes.v1`. |
| `snapshot` | One complete `fconc.dispatch.routes.v1` snapshot, including offered shifts and route phase durations. |
| `strategy` | Required `insertion` or `repair`; the original feasible selected timetable remains visible. |
| `until_us` | Required inclusive horizon, at or after the snapshot's `as_of_us`. |
| `delays` | Optional array of `{pour,load,batching_us,outbound_us,unloading_us,inbound_us}`; all four durations are required within each row. Omitted loads have zero extra delay. At most 256 rows. |
| `outages` | Optional array of `{id,resource,start_us,end_us}`; each half-open interval closes the entire named plant, pump or truck. At most 512 rows. |
| `cancellations` | Optional array of `{pour,at_us}`; at most one nonhistorical cancellation per known pour, at most 128 rows. |
| `desk_ranks` | Optional array of `{pour,rank}`; at most one u32 rank per known pour, at most 128 rows. Missing ranks are zero. |
| `max_events` | Optional positive budget, default and ceiling 16,384. |
| `max_work` | Optional positive conservative work budget, default and ceiling 2,000,000. |

Unknown fields, duplicate keyed-array identities, wrong schemas and negative delay syntax refuse with usage
exit 2. Duplicate JSON members and noncanonical integer encodings retain refusal 175. Unknown domain identities,
historical cancellations, reversed horizons and unsupported budgets retain the core domain refusal. Missing or
unreadable `--input` files retain the existing command's I/O exit 8. Qualified ticket/load/return/driver schemas are
rejected explicitly; no qualifying evidence is silently discarded.

At each tick, completion events release resources before calendar/order reveals, pending-work validation and
new acquisitions. Ascending desk rank and stable pour/load identity break acquisition ties independently of
input array order; the original load sequence within a pour remains binding. Full-resource outages pause the
affected phase and preserve its occupation. Half-open commitment and outage ends allow reuse at the exact end
tick. Actual load sequence, order closing time and maximum continuity gap are checked during execution.
Known unavoidable window failures withhold batching before material creation. A later queue-induced failure
returns already batched concrete without pretending it was delivered or washed away.

Cancellation before batching leaves the material unbatched. Once batching starts, cancellation preserves
custody and already-started physical work. Undelivered concrete returns on its original truck, reaches
`Retained`, and does not populate `actual.ready_us`; the truck remains occupied. A discharge already started
finishes physically. External hard truck commitments conservatively defer a new batch until the last supplied
truck claim ends, since a failed delivery has no supplied automatic custody release.

The output preserves the full supplied document, exact input-byte digest, original selected timetable,
planner search-limit flag, ordered actual events, per-load actual clocks/status/reason and conservation:
`requested_yd3 = delivered_yd3 + retained_yd3 + unbatched_yd3`. Only an actual `Discharged` event contributes
delivered volume. Retained volume includes every batched load that has not actually discharged, including
in-flight material at a horizon or budget stop. `selected_yd3` is an initial planning quantity.
Its output discriminator is `fconc.dispatch.simulate.routes.report.v1`. The original finite schema and its
`fconc.dispatch.simulation-report.v1` output retain their behavior. One registered command loads the input once
and selects the adapter by its exact schema. These variants appear in the existing input/output schema discovery
documents; their field sets and stop semantics remain separate.

`Complete`, `Horizon` and `Blocked` are successful executions with explicit remaining state. `Complete` means
all selected loads are terminal, not necessarily delivered. `EventLimit` and `WorkLimit` retain complete
partial state and return degraded exit 4. The separate `planning.budget_limited` flag also records an insertion
search limit, including when repair uses that initial result; a bounded search is not an infeasibility proof.

`result_digest` uses BLAKE3 `hash_domain("fconc.dispatch.simulate.routes.report.v1", payload)` over the canonical JSON
object containing these output fields in this order: `execution_policy`, `as_of_us`, `until_us`, `stopped_at_us`,
`stop`, `budget_limited`, `work`, `volume_balance`, `loads`, `events`. The policy records the initial strategy,
same-tick precedence and queue ordering. This digest excludes itself, the input bytes/digest, supplied metadata
and the planner presentation. Whitespace-only input changes therefore alter `input_digest` and the enclosing
anchor but preserve the actual-result digest. Neither digest is a sealed receipt or authentication claim.

Scope remains `Sim`, `TimingAndCapacityOnly`, `permission_to_release: false`, Synthetic/Assumed, no effect and
all eight no-claim flags false. Planned shift ends bound the original route alternatives; delayed actual phases
do not recheck shift ends, driver HOS, discharge terms, measured weights, permits or returned-lot genealogy.
The two fixtures under `fixtures/dispatch/simulation*.json` exercise real resource contention/outage timing and
cancelled-material truck custody. CLI regressions additionally cover actual queued expiry, horizons, budgets,
canonical integer/schema refusal, deterministic ordering and byte-versus-result provenance.

## Actual discharge-ticket admission during route execution

The same `dispatch simulate --input PATH` command also accepts `fconc.dispatch.simulate.ticketed.v1`.
Its closed top-level object has exactly `schema`, `simulation` and `tickets`. The nested `simulation` is
an unchanged `fconc.dispatch.simulate.routes.v1` document with an unqualified `fconc.dispatch.routes.v1`
snapshot. The adapter reads the containing file once and retains its complete exact-byte digest.
Planning remains timing/capacity selection; ticket admission occurs inside the physical executor.

`tickets` contains exactly one row for every original requested pour/load, including waitlisted demand.
Every row requires the following explicit fields; optional values use null rather than omitted members.

| Fields | Meaning |
|---|---|
| `pour`, `load` | Original requested load identity; duplicate rows refuse usage. |
| `edition` | Dated synthetic C94 label, such as `C94-21` or `C94-21a`; no edition is inferred. |
| `source` | `purchaser`, `producer-set` or `specification`; no source authentication is implied. |
| `anchor` | `first-contact`, `departed`, `arrived` or `pour-started`. |
| `assessment` | `start`; a supplied `finish` explicitly refuses 102 in this bounded mode. |
| `valid_from_us`, `valid_until_us` | Exact canonical microsecond strings for a nonempty half-open validity interval. |
| `limit_min`, `limit_revs` | Explicit nonnegative canonical integer strings or null; at least one limit is required. |
| `first_contact` | `batch_start` binds contact to actual batching; `{ "at_us": "..." }` fixes an observed contact permanently. |
| `readings` | Null or a closed object with exact cumulative `departure_revs`, `arrival_revs`, `discharge_revs` strings. |
| `release_forecast` | Null or a closed object with exact additional `to_discharge_revs` and nullable `stated_anchor_revs`. |

Minute and revolution limits fit u16; actual and forecast counters fit u32. Actual counters must be
monotone and are consumed only at the events they describe. A revolution-limited term requires both
actual readings and a separate release forecast. A future arrival/start anchor additionally requires its
forecast cumulative reading. Departure anchors agree with the actual departure count; first-contact
revolution origin is zero; a forecast start anchor equals the forecast assessment count. Coincident
events require consistent readings. No per-alternative planned forecast can replace an actual reading.

After `BatchCompleted` releases plant capacity, the load enters `AwaitingRelease` with the material
still in truck custody. Same-time cancellations and resource reveals occur before departure admission.
The ticketed policy completes due phases, reveals changes, validates pending work, completes any newly
due return transitions and then admits acquisitions, ordered by desk rank, pour and original load sequence.
The shared conduct checker evaluates release at the actual decision clock. Predicted arrival equals
actual release plus the nominal outbound duration; predicted start accounts for customer opening and
the selected site hold. This prediction excludes future realized travel delay, unloading delay, pump
queues and outages. Revolution forecasts are separately supplied, never copied from future actual
arrival/discharge observations. A predicted limit overrun records 101 and `ReleaseRefused`; the already
batched material remains at the plant, completes turnaround and becomes `Retained`, without departure.

After actual travel, opening/hold, predecessor completion and pump availability, the shared checker
evaluates `Discharge` using the actual clock and actual discharge reading. A failed limit records 102
and `DischargeRefused`. That load returns carrying its concrete, emits no `DischargeStarted` or
`Discharged`, and never emits `Ready`. The returned truck remains occupied. Successful admission starts
the actual unloading phase. Only actual discharge completion counts delivered volume. Time and turn
limits are inclusive, physical age always begins at immutable first contact, and a stated contractual
anchor does not make the material younger.

Output schema and result-digest domain are `fconc.dispatch.simulate.ticketed.report.v1`. The output retains
the existing physical fields and adds `conduct_scope: TimingCapacityAndSuppliedDischargeTerms`,
`ticket_assessment: DischargeStartOnly`, `release_prediction`, canonical `ticket_contracts` and ordered
`ticket_checks`. Each check records original pour/load, `Release` or `Discharge`, actual `at_us`, its
`source_event` index, immutable/stated clock, current reading, assessment time, nullable release prediction,
accepted flag and either exact margins or a refusal/reason. A check owns a corresponding `Departed`,
`DischargeStarted` or `Held` event with the same load and time. Refused action checks are successful
simulation results, not whole-command errors, and remain inspectable beside the conserved state.

The digest payload consists of the ordinary physical result fields in their existing order, followed by
`conduct_scope`, `ticket_assessment`, `release_prediction`, `ticket_contracts`, `ticket_checks`. Declarations
retain edition, source, limits, validity, anchor, contact and independent observations/forecasts, even if
the event prefix never reaches a check. Ticket row order does not affect the canonical result. Input
whitespace changes the exact-byte input binding separately. Original finite and unqualified route outputs
retain their prior bytes and digest domains.

Event/work limits retain only checks whose owning physical event committed, and preserve all batched
volume without inventing completion; a stopped `AwaitingRelease` is still retained material. Planning
search exhaustion is separately reported by `planning.budget_limited` and degraded exit 4. Malformed
terms, missing ticket coverage, undated edition, unsupported finish assessment, missing revolution inputs
or inconsistent counters refuse 102. Unknown extra load references refuse 606; unknown/missing object
fields and duplicate load rows are usage errors; duplicate JSON keys and noncanonical exact numbers retain
175. I/O uses exit 8. Actual 101/102 decisions do not turn a completed replay into an operational refusal.

`permission_to_release` remains false, with supplied Synthetic/Assumed inputs, no effect and conservative
epistemic metadata. This mode does not claim source authenticity, legal-load admission, driver HOS,
actual shift-end qualification, operational release, finish-assessed acceptance, or returned-lot disposition.
The release and queue fixtures under `fixtures/dispatch/simulation_ticketed_*.json` exercise plant retention
after delayed batching and actual pump-queue expiry with independent causal gate records.

## Actual-release load qualification during simulated execution

`dispatch simulate --input PATH` also accepts `fconc.dispatch.simulate.load-qualified.v1` with exactly `schema`,
`simulation`, `route_segments` and `load_evidence`. `simulation` must use the existing ticketed wrapper, whose
route snapshot stays unqualified. `route_segments` contains `{route, segments}` rows. `load_evidence` contains
`{pour, load, route, volume_yd3, observed_at_us, available_at_us, valid_until_us, audit}`; the nested audit uses
the existing strict `fconc.load.limits.v1` decoder. Exact counts and clocks are canonical decimal strings.
Duplicate rows and unknown fields refuse with usage errors; duplicate JSON members retain 175. Missing
evidence remains a runtime hold, while unknown load identities and oversized inputs refuse 606 before execution.

Actual release requires `batch_completed <= observed_at <= available_at <= actual_departure < valid_until`.
The unchanged audit's selected truck, ordered route segments, decision clock and volume must bind actual
execution. The existing exact standalone audit and these independent binding checks must both pass. Every
supplied permit covers the half-open loaded interval from actual departure to nominal arrival, with expiry
exactly at arrival allowed. The nominal prediction excludes future realized travel delays and outages; a
later physical journey may extend beyond that forecast. No planned audit is silently retimed or rewritten.

The output schema is `fconc.dispatch.simulate.load-qualified.report.v1`, with conduct scope
`TimingCapacitySuppliedDischargeTermsAndActualReleaseLoadLimits` and `permission_to_release: false`. It retains
the physical and ticket reports plus normalized route mappings, original audit declarations and `load_checks`.
Each check includes `batch_completed_us`, actual `at_us`, `predicted_arrival_us`, `source_event`, the standalone
audit or error, independent binding findings and refusal. A load refusal keeps completed material and the
truck at the plant; no departure or readiness is fabricated. Ticket and load predicates remain independent,
so a passing ticket can share its source Held event with a failed load check.

Only checks whose owning physical event committed appear in event/work-limited prefixes. The enclosing
`input_digest` binds every nested audit; `load_audit_digest_scope` is `ContainingDispatchInputFile`, and nested
audit renderings omit a misleading separately encoded input digest. A canonical result digest separately
binds declarations and actual checks, preserving identity under source whitespace and object-member reordering.
Simulation refusals are successful replay outcomes; event, work or planning exhaustion remains degraded exit 4.

The `simulation_load_limits.json` fixture delays release to minute 7. Its 8 yd³ point audit and ticket pass,
but the permit ends at minute 8 before nominal arrival at minute 9: 104 holds all 8 yd³. Extending the permit
through minute 9 admits the exact boundary. Availability, freshness and legal scope remain supplied Sim
declarations. No latent truth or planned evidence is promoted to an actual observation; driver HOS, source
authentication, complete legal discovery, actual future journey validity and operational release are outside
this bounded slice.

## Actual driver-hours admission during simulated execution

`dispatch simulate --input PATH` also accepts `fconc.dispatch.simulate.driver-qualified.v1`, with exactly
`schema`, `simulation`, `driver_clocks` and `driver_assignments`. The nested simulation is the complete
existing measured-load-qualified wrapper. Existing modes preserve their own conduct scopes and behavior.

Each `driver_clocks` row has `history`, an unchanged `fconc.driver.clocks.v1` declaration ending exactly
at the initial decision; `staffed_until_us`; nullable `standby_max_air_miles`; and `evidence`. Each
`driver_assignments` row has `pour`, `load`, `driver`, `truck`, `route`, nullable
`max_air_miles` and `evidence`. Duplicate or unknown identities, contradictory bindings and invalid
clocks are handled explicitly; no truck-to-driver identity inference occurs.

The output marker is `fconc.dispatch.simulate.driver-qualified.report.v1`, and conduct scope is
`TimingCapacitySuppliedDischargeTermsLoadLimitsAndActualDriverHours`. The report retains the complete
physical/ticket/load output, normalized initial driver declarations, assignments, `driver_checks` and
`driver_states`. A check retains Batch/Release/Return stage, actual gate time, nominal next driving
interval, owning `source_event`, effective clock, HOS audit/error, independent binding findings,
excluded future short-haul declarations and refusal. `driver_audit_digest_scope` declares
`ContainingDispatchInputFileAndCanonicalExecutionResult`.

Drivers are acquired with actual batching, remain occupied until actual Ready and cannot serve concurrent
trucks. Staffed continuation and elapsed truck outages are OnDuty; unsupported idle time is Unknown.
Observed travel is Driving. Future realized delays and initial future short-haul return/release claims
cannot establish admission, and no planned rest, replacement driver or handoff is fabricated.
A failed departure holds concrete at the plant. A failed site return produces `DriverHeld` without
Returned/Ready or movement; completed delivery stays delivered and any undisposed material stays retained.
Checks only appear with committed events within both budgets, and final driver states stop at the actual
reported clock.

The fixture `fixtures/dispatch/simulation_driver_hours.json` starts with eight minutes remaining in the
driver's fourteen-hour driving window. Nominal batching and outbound driving take four minutes and pass.
Five minutes of actual batch delay move departure to minute seven and nominal arrival to minute nine,
so driver admission refuses 105 while independent ticket/load checks pass. All eight yd³ and the driver
remain with the truck at the plant.

A completed hold is a successful replay outcome, exit 0; shape/domain errors retain exit 2/3, bounded
planning/execution retains degraded exit 4 and unreadable input retains exit 8. The declared
`permission_to_release` remains false. Observed active-driving overruns remain visible; this mode
does not authenticate records, discover all applicable rules, implement rest/relief policies or confer
real dispatch authority.

## Rolling dispatch revisions

`dispatch replan --input PATH` accepts `fconc.dispatch.replan.v1`: an initial finite
`fconc.dispatch.plan.v1` snapshot, an explicit initial selection by stable pour/load/alternative names,
and 1..=32 complete revisions. Each revision has a unique id, a complete finite snapshot,
`freeze_until_us`, and a set of explicit frozen pour/load identities. Unknown or duplicate selection
identities refuse; exact clocks and duplicate JSON members follow the shared strict wire contract.

The core verifies the original selection and derives the first checkpoint. Later revisions use only
that private checkpoint through `resume`; caller-authored internal checkpoints are not decoded.
The output retains original trips for completed, started, explicit and imminent commitments, including
when current alternative lists are reordered or emptied. Held partial pours keep their discharged
history and occupied capacity and may later recover. Unconfirmed withdrawn starts never become
executed history through clock progression alone. Retained-capacity conflicts withhold new dispatch.

Reports include complete-pour volume, discharged volume, warm-start count, budget flags, global
withholding, exact frozen trips, status/hold/wait reasons and old/replacement trips. Current snapshots
describe external commitments, excluding the retained trips the core books itself. The complete
result and exact source bytes are bound into the envelope.

Fixtures cover plant outage, exact truck return, full completion and partial-pour recovery.
Ten CLI regressions cover those paths plus capacity conflicts, explicit frozen identities,
bounded continuation search, unconfirmed future starts, reordered identities, malformed inputs,
original-timetable verification and deterministic byte provenance. The scope is supplied Sim
timing/capacity. The qualified schema below adds route, ticket and load checks without claiming BD-023 gate completion.

## Qualified rolling dispatch revisions

`dispatch replan --input PATH` also accepts `fconc.dispatch.qualified-replan.v1`. It uses the same outer
`initial`, `selection` and ordered `revisions` structure. The initial snapshot selects
`fconc.dispatch.load-qualified-routes.v1`, `fconc.dispatch.return-qualified-routes.v1` or
`fconc.dispatch.driver-qualified-routes.v1`; every revision retains that exact schema. A finite, route-only or ticket-only snapshot refuses
the qualified replay; no revision can downgrade the qualification scope. All snapshots use the same prepared
route expansion and ticket/load qualifier as `dispatch plan`.

The explicit initial selection is resolved against the qualified initial alternatives and verified by the
core timetable replay. A withheld candidate cannot become original selected history. Initial verified route
history and subsequent history derived from the core's private checkpoint allow only those exact natural
candidate identities to regenerate before the current decision clock. The clock is never lowered, and the
ordinary scheduling guard still excludes a past start for new work. Current route timing is regenerated
independently, so a changed frozen trip is held rather than silently substituted.

Each revision qualifies every regenerated candidate before calling core replan/resume. Revised weight,
axle/group/posting limits, permit coverage and discharge-ticket terms remain binding. A failed tentative
alternative can be replaced or waitlisted. A failed fixed alternative retains its historical phases and
remaining occupancy with a hold. Later feasible evidence can recover a held partial pour through the private
checkpoint. A withheld future start remains unconfirmed after its timestamp passes. Per-candidate load and
ticket outcomes remain distinct even when both checks refuse.

Historical admitting audit references and current qualification references are separate. References use
tagged snapshot identities (`Initial` or `Revision` with its id), snapshot digests and stable pour/load/alternative
identities. A withheld or changed current candidate cannot replace a trip's historical admitting reference.
Origin lookup binds the exact trip, requested volume and pump, including after a wholly waitlisted pour
is admitted again with changed order context. Current admission and exact-trip/context matching are reported
separately. Historical rendered route traces remain unchanged; the current candidate's audit exposes its
current departure and arrival forecast even when waiting at the site preserves the same discharge chronology.
Complete old history remains inspectable
when later snapshots omit completed candidates. An initial snapshot and a revision named `initial` have
different tagged identities.

The snapshot digest uses domain-separated BLAKE3 over `RecursiveKeySortedJsonV1`: object keys are sorted
recursively and array order is preserved. It identifies parsed snapshot content, independently of the outer
`input_digest` binding the exact replay file bytes. Nested load audits keep that containing-file digest scope.
Each snapshot retains its generation counts, ticket qualification, full load qualification and supplied inputs.

Preflight checks the complete replay before any expansion or load audit: at most 8,192 attempted candidate
combinations, 32,768 supplied constraints and 131,072 counted evidence items across the initial snapshot and
all revisions. Per-snapshot qualifier limits, at most 32 revisions and the 4 MiB strict input limit remain in
force. All exact timestamps, volumes and counts retain canonical string encoding and duplicate-key refusal.

The result uses `history_basis: SuppliedQualifiedSimTimetable` and `permission_to_release: false`.
Load-only chains retain `conduct_scope: SuppliedTicketAndLoadChecksAtEachSnapshot`.
Sources, observation availability, permit authority and manifest completeness remain supplied declarations;
the replay does not authenticate execution or authorize dispatch.
The worked scenario is `fixtures/dispatch/qualified_replan.json`.

Return-qualified chains pin the opening inventory schema, opening clock, money and opening lots, and
require the entire previous event array as an unchanged ordered prefix. Canonical object-key order is
ignored; event order is significant. New events cannot precede the previous dispatch clock, and the
replayed inventory must finish exactly at the current dispatch clock. A permitted complete handoff can
release a truck; clock advancement, expiry, partial cleanup and deleting old inputs cannot. Editing or adding
opening lots after the initial boundary refuses 606; newly returned material requires an explicit `receive`
event carrying its complete source declaration. Exact previously admitted progressing trips retain
historical custody admission, while future starts still require current clearance. Output carries
`SuppliedRollingReturnCustodyTicketAndLoadChecks`, scoped return audits and original `return_audit_ref` links.

Driver-qualified chains add immutable elapsed driver history and joint staffed continuation, with
`conduct_scope: SuppliedRollingDriverHoursReturnCustodyTicketAndLoadChecks`. The explicit initial selection
must pass the complete driver audit before any history is created. Each subsequent clock retains the
previous verified effective timeline through the new decision, including elapsed baseline work and rest.
Changing duty, radius or evidence, dropping an existing driver, changing its established clock basis or
jumping beyond prior coverage refuses 606. Equivalent interval splitting and segment renaming are allowed.
The future suffix may change, and new drivers may join with independently complete histories.

Warm starts, insertion and joint repair check all selected and retained duties together. Started trips
keep their original driver and driving-phase boundaries even when the pour is held. Held future trips do
not become executed history by the passage of time, and recovery at the exact start requires current
availability. Conflicting fixed duty retains history and withholds new work as `FrozenConductConflict`.
Every snapshot exposes original driver bindings and baseline audits; its `driver_schedule` exposes the
actual checkpoint-derived clocks, which can be sent to `driver clocks` for a separate audit. Selected and
retained trips link to the original driver binding and the current driver clock. Candidate assignability
remains distinct from the joint schedule's HOS admission.

The preflight additionally caps 131,072 aggregate driver records/bindings and 131,072 replayed return events.
The supplied profile and source declarations retain their existing limits. This is neither a new rule
engine nor observed operational execution. `fixtures/dispatch/driver_qualified_replan.json` demonstrates
a two-load pour held after its first trip starts, recovered with a later second trip, and completed with
both original driver histories intact.

## Load-water adjustment replay

`load adjust --input PATH` reads `fconc.load.adjust.v1` with a versioned protocol, independent measured and
physical initial quantities, and ordered event receipts. It uses the existing core `AdjustmentBook`
and `DeliveryWaterTruth` without combining their information paths. Admission modes, authority, location,
channel, time windows, increment/cumulative limits and remaining-load w/cm are enforced by the measured
book. Mixing counters and representative sample receipts explicitly name their adjustment.

Measured admission, mixing, sampling and discharge refusals with code 107 become per-event audit results.
Actual addition/discharge observations update physical truth independently, including unauthorized water.
Structural errors, contradictory receipt reuse, impossible physical operations and arithmetic failures
still refuse the complete replay. The wrapper's success means `CompletedAudit`, never permission;
`permission_to_actuate` is always false. The replay has no persistent or operational effects.

Global semantic receipts make exact retries idempotent across all six event kinds, including refused
requests and physical/measured discharges. Retries retain their first outcome and the current unchanged
state; conflicting id reuse refuses 107. Event identifiers are nonblank and at most 1024 UTF-8 bytes.
Physical water-source quantities require explicit known values; missing or null values refuse 198.
All counts and exact quantities use the existing canonical string/rational wire representation.
An empty load reports null w/cm while retaining cumulative water and receipts.

Outputs retain the protocol, initial and per-event/final measured and physical balances, w/cm and allowance
margins, remaining mixing/sample obligations, source-byte digest and receipt identities. Physical mobile
water remains distinct from dosage water. The episode assumes homogeneous discharge and supplies no
phase-evolution, strength, source-authentication or field-qualification claim.

Four fixtures under `fixtures/adjustment/` cover incremental additions, partial discharge, forbidden
water and single-before-discharge rules. Nine integration cases include twenty cumulative-excess sequences,
physical/measured noninterference, stale mixing/samples, duplicate and conflicting receipts, complete
discharge, protocol boundaries, strict inputs and deterministic source-byte binding. This exposes a
bounded BD-067/GATE-RMX-WATER-01 capability; broader qualification gates remain open.

## Supplied load-limit audit

`load limits --input PATH` accepts `fconc.load.limits.v1` with explicit pounds, feet and cubic yards.
It delegates exact arithmetic to `fconc_core::load_limits` and checks every declared bridge, axle-group,
gross, GVWR, posting, permit and drum bound. Gross contains certified tare, batch observations, retained
material and fuel/water, with conservative summed absolute uncertainty. Missing components and evidence
remain unknown. Nominal payload density and sealed physical mass are not decoder inputs.

A bridge bound retains the raw formula only as labelled arithmetic. Admission uses the nearest-500-lb
limit interval under a supplied tie rule, table edition and spacing convention; spacing uncertainty is
propagated through both endpoints. Axle-group observations require a feasible shared set of nonnegative
axle masses consistent with composed gross. Measured bridge spans must describe one possible axle layout,
and repeated drum-volume readings must intersect. A permissive outer bridge cannot hide another constraint.

Every missing required-manifest entry, unknown rule, incomplete measurement or ambiguous uncertainty
prevents admission with 103. Known vehicle, route or half-open validity mismatch of an evidenced permit
uses 104. Structural and exact-wire errors refuse the whole command; a completed audit preserves all
individual verdicts, evidence declarations, input-byte digest and rounding receipts. Top-level success
means `CompletedAudit`, while `admission_refusal` carries the audit's refusal when applicable.

The `admissible` flag is relative to caller-supplied rules and the caller's required manifest. The adapter
does not authenticate those declarations, discover applicable route law, establish legal completeness,
or grant production release: `permission_to_release` is always false. Five fixtures cover four- and
five-axle rounded limits, a half-increment tie, a binding inner group and a scoped permit. This is a bounded
BD-022 arithmetic capability. The supplied dispatch integration is documented above; authenticated evidence,
driver HOS, operational return integration and broader qualification gates remain open.

## Returned-concrete lifecycle replay

`load returns --input PATH` accepts `fconc.load.returns.v1` with `as_of_us`, a shared monetary basis,
`opening_lots` and ordered `events`. The strict regular UTF-8 file boundary, 4 MiB limit, duplicate-key
refusal 175 and canonical exact-number encoding apply. Wet mass and contained physical water are integer
microgram strings; supplied density derives volume. Physical water is independent of SSD dosage water.
Opening declarations retain source load, original ticket, source job, truck, SCM references, included
addition records, original first contact, cumulative turns, material deadline and source reuse authority.
Included additions are provenance within the supplied opening balance, not a second material inflow.

The adapter delegates to `fconc_core::returns::Book`. Events receive a new source, advance the clock, observe turns, split,
quarantine, reassign, deliver or transfer a complete available parent. Partial uses require a conserving
split first. Consumed ancestors remain in the genealogy and are unavailable for further use. Every child
inherits physical age and the source material's freshness and turn bounds. Active siblings still aboard
one truck share valid cumulative observations. One opening source per truck avoids implying an unmodeled
relationship between different source-relative drum counters.

A `receive` event has exactly `id`, `at_us`, `kind: "receive"` and `lot`, where `lot` uses the complete
opening-lot shape. The book records an independent received mass, physical-water and carrying-cost inflow;
it does not change the opening balance or reset the source's first contact, turn count or freshness. Each
source load may enter once across opening and received sources. A different source can enter a truck only
after all its prior returned material is terminal. A successful receipt exposes its source/root/truck/job,
amount and carrying cost; exact retries repeat none of those incoming legs.

Reassignment supplies scoped purchaser acceptance, an independent destination `DischargeTerm` and a complete
assessment forecast. A named anchor must already have occurred and agree with known monotone source readings.
The immutable accepted term and authority survive splits; `deliver` rechecks actual discharge, inherited
material bounds and authority validity without spending the accepted quantity allowance a second time.
Changing the original order cannot reset material age. Fresh reuse, stabilization and secondary-product
handoffs require source and scoped destination authority. Missing source authority quarantines the opening
lot. Reclaim and disposal require their own scoped permits and remain possible after material expiry.

Authority ids have stable definitions and global quantity budgets across descendants. Disposal additionally
requires an explicit evidenced nonnegative charge to the original source job, including any supplied zero.
Other supplied charges use the same job and declared money axes. Carrying costs are exact rational monetary
quanta allocated by wet mass and conserved independently of incurred `Money` charges. Neither becomes cash
settlement or salvage revenue. Optional cleanup wash water is a separately measured external inflow and
equal permitted handoff; it is not silently subtracted from the concrete's contained physical water.

First-seen event outcomes are recorded, including refusals. Exact semantic retries return their original
outcome; conflicting reuse refuses 231. Valid observations of time and cumulative turns survive an action
refusal, while parent consumption, children, permit-budget spending and charges commit together only on
success. An expired fresh-use attempt cannot mint a child, create salvage or release truck custody. The
command bounds combined opening/received source records, first-seen events, total material/stream identities and split fanout using the
core's limits. Structural parser failures and invalid/reused event identities refuse the whole replay;
disposition action refusals remain inspectable per-event results. A refused `receive` instead refuses the
entire containing replay, including a dispatch snapshot, so failed intake cannot present an empty truck as
available. The unaccepted suffix never advances a rolling checkpoint and can be corrected against the
preceding accepted event prefix. `custody_history_complete` states consistency of the supplied opening and
intake transcript only; `inventory_completeness_authenticated` remains false.

The output binds the exact containing input bytes and retains the full supplied scenario, per-event deltas,
final genealogy, occupied trucks, independent conservation balances, once-only charges, separate water
handoffs and authority usage. Success means `CompletedReplayAudit`, including any refused requested actions;
`permission_to_release` is always false. Terminal batch, processor and reclaimer entries are supplied material
contributions, not modeled finished products or younger complete batches. Sources and authority are not
authenticated, and no operational persistence, cash settlement, legal-load admission, HOS or field actuation
is established. `fixtures/returns/lifecycle.json` exercises split, reassignment, actual delivery, fresh
contribution, expired reuse refusal, permitted cleanup and exact retries.
`fixtures/returns/intake.json` starts empty, records newly received expired material, then clears it through
an explicitly permitted disposal while preserving its received balance. The same transition during rolling
dispatch appears in `fixtures/dispatch/return_intake_replan.json`.

## Returned-inventory-qualified dispatch planning

`dispatch plan --input PATH` also accepts `fconc.dispatch.return-qualified-routes.v1`. It requires every
ticketed and measured-load-qualified route field plus `returned_inventory`, a complete `fconc.load.returns.v1`
scenario. The adapter runs the same returned-lot decoder and replay as `load returns`, then requires its final
clock to equal the dispatch decision. Every original source truck remains bound to a registered one-slot
truck even after all its lots become terminal. Unknown or ambiguous resources and clock mismatches refuse 606.
An explicit empty `opening_lots` array is a valid supplied empty inventory, retaining exact zero balances and
the same clock/basis rules. The field remains required and cannot be replaced by null. Empty custody does not
bypass the ticket or measured-load qualification.

Custody is audited before any candidate filtering. All original ticket forecasts and load evidence are then
consumed and retained, followed by a recomputed custody filter on their survivors. An occupied source truck
withholds a fresh-batch candidate with 866. Expiry, quarantine, reassignment, partial handoff and refused
cleanup cannot free the truck's remaining inventory. The adapter infers neither a future disposal nor a
return to the home plant. Recorded terminal handoff removes this one exclusion; route timing, shifts and
other commitments still determine whether the candidate can be scheduled.

`return_qualification` contains separate custody/load/ticket verdicts and their conjunction for every
original candidate, shared per-truck active-lot witnesses and the complete inventory replay. The nested
`input_digest_scope` is `ContainingDispatchInputFile`; its digest binds the original complete file bytes.
Insertion, exchange repair and the oracle use the final common candidate set. Selected trips retain stable
`return_audit_ref` and `load_audit_ref` identities instead of relying on filtered array positions.

The top-level `conduct_scope` is `SuppliedReturnCustodyAtDecisionAndTicketLoadChecksAtPlannedDeparture`, with
`permission_to_release: false`. Qualified rolling replay accepts the same schema with the bound history
described above; finite timing-only replay still rejects it. Unbound past batch starts are rejected by the core
qualifier. Inventory completeness and authority remain supplied; this custody check alone establishes
neither driver HOS nor operational release. `return_qualified_routes.json` and `return_cleared_routes.json`
under `fixtures/dispatch/` compare
expired/quarantined material still on the only otherwise eligible truck with explicit permitted cleanup.

## Execution-derived dispatch economic replay

`dispatch economics --input PATH` accepts `fconc.dispatch.economics.v1` with exactly `schema`,
`simulation` and `contract`. The nested simulation uses the existing strict
`fconc.dispatch.simulate.routes.v1`, `fconc.dispatch.simulate.ticketed.v1`,
`fconc.dispatch.simulate.load-qualified.v1` or `fconc.dispatch.simulate.driver-qualified.v1` schema described above. All preserve the strict unqualified `fconc.dispatch.routes.v1` snapshot. Shared preparation preserves route
expansion, insertion/repair selection and planning limits. Ticketed, load-qualified and driver-qualified economics invoke the same internally
admitted physical run; it does not accept caller-authored execution/gate results. Qualified planned ticket,
load, driver or return snapshots remain refused; economic values grant no conduct admission.

Driver-qualified economics reuses the standalone driver decoder and execution renderer, runs one physical
simulation and includes the same checks, declarations and observed driver states in the canonical execution
digest. Its conduct scope is `TimingCapacitySuppliedDischargeTermsLoadLimitsAndActualDriverHours`.
A delivered load with a refused return preserves its released material and final service outcome; valid
service installments can settle while the driver/truck remain held. A loaded truck stranded before delivery
retains an unresolved material mark, and premature material settlement refuses. Neither cash dates nor
a zero book balance advance the driver's observed clock or create readiness. No implicit driver, detention
or stranded-truck charge is added. `fixtures/dispatch/economics_driver_installments.json` demonstrates this
separation with a delivered but return-stranded load and explicit service installments.

The contract requires `project`, `period`, `money`, `discounts`, `terms` and `payments`, and permits an
optional `partial_payments` array.
Project and payment/entity identities are content hashes. The fixed period has exact `start_us` and
`end_us`, starts no later than the simulation decision and ends strictly after its inclusive horizon.
Money uses the existing explicit currency, nominal year and delivery-basis decoder. Discount knots have
`at_us` and exact `factor`; the first is the decision with factor one, dates strictly increase and factors
are positive. Exact linear interpolation must cover every processed date and the economic horizon.

Every requested pour/load requires exactly one terms row with `pour`, `load`, `promised_by_us`,
`initial_service_quanta`, `delay_quanta_per_us`, `unserved_quanta`, `cancellation_quanta`,
`initial_return_quanta` and `return_quanta_per_yd3`. All amounts/rates use nonnegative exact monetary
quanta, as canonical decimal strings or already-reduced rational objects. The promise lies in the covered
period. Declining or waitlisting work preserves its service obligation and explicit unserved charge.
Material obligations arise only from actual batching and retain their original source load identity.

Payments contain `id`, `pour`, `load`, `component`, `at_us`, `quanta`, `entity` and `class`.
Component is `service` or `returned_material`; class uses the existing operating/investing/debt/owner/tax
cash classification. Payment quanta are exact nonnegative cash-lattice integers, not a rational valuation.
There is at most one full settlement per component and each payment identity is unique. A payment within
the processed prefix must follow the actual final contractual outcome. Premature settlement refuses;
beyond-prefix cash is explicitly deferred. A final zero charge releases the identity independently of
payment inputs, so later payment cannot reopen it. Actual payment amounts can differ from the liability
and retain their exact settlement residual.

Each optional partial payment has the full payment fields plus a nonnegative rational `remaining_quanta`
valuation excluding its paid cash. The same immutable exposure remains open, even with zero remaining
value. Both schedules share the 512-payment limit and globally unique cash identities. All records for
one load/component require distinct dates; its full settlement must occur after every installment.
Partial cash and remaining marks require the actual final outcome and defer together at a truncated
physical-tick boundary. Existing payment records remain full settlements.

The output is `fconc.dispatch.economics.report.v1`, with `scope: Sim`,
`conduct_scope: TimingAndCapacityOnly` for unqualified execution or
`TimingCapacityAndSuppliedDischargeTerms` for ticketed execution or
`TimingCapacitySuppliedDischargeTermsAndActualReleaseLoadLimits` for load-qualified execution,
`TimingCapacitySuppliedDischargeTermsLoadLimitsAndActualDriverHours` for driver-qualified execution,
`accounting_scope: SuppliedAdditiveLossContracts` and
`permission_to_release: false`. It preserves planning and actual execution, monetary basis, cash cutoff
and inclusivity, every recognized/finalized outcome, source physical event indices, generated postings,
exposure histories, cash flows, applied/deferred payments and all reconciliation totals. A complete physical
run uses the requested horizon for supplied cash; partial runs use their physical stopping clock. Work/event
budget cutoffs exclude same-time payments because that tick may be incomplete, while retaining already
committed physical-derived postings. Unresolved obligations keep their supplied initial valuation until
an implemented terminal event. No future outcome or payment silently closes an open liability.

The result digest uses domain `fconc.dispatch.economics.report.v1` and the canonical economic output fields,
including the underlying execution, excluding exact input bytes and explanatory metadata. The separate
`input_digest` binds exact source bytes, and the existing envelope anchor binds the full emitted result.
Source whitespace can therefore change provenance without changing the economic result digest.
Ticketed execution adds full canonical ticket declarations and check records to that hashed execution.
Load-qualified execution additionally retains the unchanged measured-load audits, route bindings and
actual release checks. Nonempty installment schedules add `applied_partial_payments` and
`deferred_partial_payments`, each retaining its explicit `remaining_quanta`, to the economic report.
The underlying `Held` event finalizes service loss and `Retained` finalizes returned-material loss using
the existing terms. Gate refusals do not create separate economic components or cash transactions.

All exact amounts, counts, timestamps and event indexes are strings or reduced rational string objects.
The bounded nominal-year field retains its existing JSON-integer exception. Unknown fields and duplicate
terms refuse; duplicate JSON members retain 175. Missing load coverage, invalid rates, dates or curves
refuse 606; duplicate payment/component identity retains 633 with exit 8. Scenario I/O uses exit 8.
Physical event/work exhaustion or planning search exhaustion produces degraded exit 4 with inspectable
partial state. Other usage/domain outcomes retain the registered closed exit classes.

`fixtures/dispatch/economics.json` scales the existing queue/outage scenario into minute clocks and supplies
a USD 2026 $3/minute lateness contract. Its hand-derived final charges total $42; an explicit $10 settlement
against a $12 liability leaves a -$2 settlement residual and $30 open liability. The cancellation fixture
retains eight yards, derives $10 service plus $16 returned-material loss, and settles service with $9 cash.
Its remaining $16 material liability does not dispose of concrete or release the truck.
`fixtures/dispatch/economics_ticketed_queue.json` supplies the ticketed pump-queue scenario with no payments.
Its expected final open liability is $129: $12 and $3 delivery delay, $100 unserved service and $14 for seven
retained yards. The shared execution retains fourteen delivered and seven retained yards, with no invented cash.

This bounded BD-025 integration supplies no revenue, profit, calibrated consequence law, policy score,
sealed continuation, source authentication, shared caps or alternative/nested losses.
The additive relationship between the two components is a supplied contract assumption. It does not close
BD-025 or grant operational accounting, material-disposition or dispatch authority.


## Simulated dispatch days (BD-099)

`gym play`, `gym loads`, `gym compare` and `gym env` run `fconc-world` and emit `FMT-GYM-PLAY-OUT-1`,
`FMT-GYM-LOADS-OUT-1`, `FMT-GYM-COMPARE-OUT-1` and `FMT-GYM-ENV-OUT-1`. Everything is `ToyFixture`, costs are assumptions, and nothing is written. Whole numbers are decimal
strings both ways.

- `gym play --seed SEED [--dispatcher nearest|rolling|punctual]` prints one finished day with its log and its cents, its
  `ceiling` and its `bad_luck` (BD-108). The total plus the bad luck is at most the ceiling, whoever dispatched.
- `gym loads --seed SEED [--dispatcher D] [--drum-rpm 1..30] [--retarder yes|no] [AIR --concrete-f F]` prints the
  batch ticket of every load of that day, and its concrete at each event and every 5 minutes (BD-110). `sources` names
  the document behind each value, and what it covers. A value outside that is `{"unknown":REASON}`. AIR is `--air-f F` or a
  measured day, `--plant MSHA_ID --day DATE --hours FILE`, as in `twin weather`; the answer then carries the file's
  `input_digest`. AIR and `--concrete-f` are given together or not at all.
- `gym compare --days COUNT [--from SEED] [--first D] [--second D]` plays 2 to 5,000 days with both dispatchers. It says
  whether the seeds are for tuning (below 10,000) or reporting. The answer holds no clock, so a rerun gives the same
  bytes. `mean_ceiling` is a mean that no dispatcher without foresight can pass, and `share_of_the_way` says how far the
  second goes from the first towards it.
- `gym env` reads `{"reset":"SEED"}` and `{"step":[ACTION, ...]}` lines of at most 1 MiB and answers each with one line:
  `seen`, `refused`, `error` or `done`. A refused step or a bad line changes nothing. The envelope follows when stdin
  ends, with every day played, its decisions and its refused steps. A finished day shows its `ceiling` and `bad_luck`; for
  an unfinished one they are null, because they would tell what is to come. A broken pipe exits 5.
- A view holds only what has happened. Seeds are public, though, so a program could look a day up with `gym play` first.
  `limitation` says so; hidden seeds wait for the sealer (GATE-SEAL-PLAY-01). Until then `alarm` watches for it (BD-108):
  a stake bet on the time of every load sent and every pour begun, before anybody can know it. Of 100 dispatchers that
  know nothing in advance at most 1 ever gets it to 100 times its start, and then `fired` is true. It counts each seed of
  the session once. A day played again is marked `repeat` and left out; a day given up runs on without orders and
  counts, so giving up days does not help. It sees foresight only in the timing of loads, and only within one session.
- `--ground san-antonio` on any of the four plays the days on real ground (BD-115): `archive/twin/ground.json`, compiled
  in, built by `tools/twin/ground_table.py`. `ground` then names the county, the credit due, the plants by EPA id and
  address in the order of their numbers, and `checks` of roads against straight lines. Sites lie where homes were built
  since 2020: `new_homes` is Census's estimate for the county and `new_homes_margin` its 90% margin. `ground` is null
  without the option. `scope` stays `ToyFixture`, because only the map is real, and `limitation` says so.
- `road_m` of an order, in `gym play` and in a view, is the metres by road to each plant. On real ground no rule gives
  them from the coordinates.
- `--slump-test yes` on any of the four gives the days sites that test every load's slump (BD-116). `rules` says so in
  `slump_test`, with the slump, its tolerance and the time to mix water in; `setting` does in `gym loads`, whose
  tickets then show `water_added`. The event `watered` is a load that got water. `gym loads` takes it only with 4 drum
  turns a minute and no retarder, which is the concrete that the sites know. Without the option nothing changes.
- `--orders us` on any of the four gives a day 26 to 45 orders of 29 yd³ on average in trucks of 10 yd³, instead of 10
  to 17 orders of 77 yd³ in trucks of 8.5 (`--orders saudi`, the default). `orders` says which, in `rules` or `setting`,
  and `truck_holds` and `mean_pour_s` follow it. The sizes are assumed, and `limitation` says so.
- `--late-sites yes` on any of the four gives the days sites that are ready some time after the ordered one, about 10
  minutes on average and an hour at most. `late_sites` says so, in `rules` or `setting`. In `gym play` an order's
  `ready` is the second when its crew can begin. In a view it is false until then. The event `ready` marks a site that
  was late.
  Without the option nothing changes.
- `--think-time yes` on any of the four lets the world go on while a dispatcher thinks (plan §28.6, BD-031). An answer
  costs 30 s and 0.05 s for each token; `half` and `double` are half and twice that. `rules` says so in `think_time`,
  `answer_ms`, `token_ms` and `bytes_a_token`, and the `setting` of `gym loads` in `think_time`. `gym play`, `gym
  compare` and each finished day of `gym env` then have `thinking`: the answers, their seconds, and the loads that
  lapsed. In `gym compare`, `--first-tokens` and `--second-tokens` let a dispatcher think so many tokens before each
  answer. `--first-allows yes` and `--second-allows yes` let `rolling` or `punctual` allow for that: it plans from the
  second in which its answer takes effect. `thinking.allows` says so. For `nearest`, or without `--think-time`, either is
  a usage error.
- In `gym env` a step may then say what the program thought, `{"step":[ACTION, ...],"thoughts":"TEXT"}`. The next
  view's `last_answer` tells the seconds that were charged and the trucks whose loads lapsed. Without the option
  `thoughts` is an error, because nobody would count them. A step that names its own latency, time or tokens changes
  nothing and gets an error that begins with FCONC-REF-328. `--think-time 30`, or any other number, refuses 328 (exit
  2). This crate owns the code. Without the option nothing changes.
- `--events yes` adds `load_events` to `gym loads`: what happened to each load as `FMT-LOADEV-1`, which `load tickets`
  reads. Its purchasers state the day's own limit, 90 minutes from first contact. It has no drum turns, because the day
  does not count them while a truck loads. Without the option nothing changes.
- An unknown dispatcher or ground, a missing option or a count out of range is a usage error (exit 2). A number that is
  not a canonical decimal refuses 172 or 175 (exit 3).

`tests/outside/dispatcher.py` is a program outside the process that plays a day through the pipe and must earn exactly
what `gym play --dispatcher nearest` reports, on real ground, with the slump test, with US-sized orders, with late
sites and when thinking takes time too. With `--thoughts COUNT` it sends so many tokens with each step. With
`--looks-up` it reads each day's trips in `gym play` first, and must set off the alarm within 8 days.

## The plant table (BD-102)

`twin plants [--state XX | --id MSHA_ID]` selects from `archive/twin/plants.json`, compiled in, and emits
`FMT-TWIN-PLANTS-OUT-1`. It reads no file and estimates nothing. `tools/twin/plant_table.py` builds the table from the
archived MSHA, EPA and USGS files, and `GATE-TWIN-TABLE-01` (`xtask check-twin-table`) rebuilds it.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us` (the latest capture of the dated source
  files) and is never decision grade. Its input hash covers the emitted data.
- Without `--id`, `plants` holds a short row for each selected plant. A state without plants gives an empty list.
- With `--id`, `plants` holds that plant's whole record and `nearest` every other plant by distance, in whole metres on
  the WGS84 ellipsoid between the points in `stands`. `metres` would be null for two ids within 1 km of each other,
  because one published position is then wrong; no pair of this build is.
- `stands` is where the plant is, and `stands.from` names the list: the site in EPA's registry that holds the plant's id
  in the emissions inventory (`EIS`), else in the list of toxic releases (`TRIS`), else of greenhouse gases (`E-GGRT`),
  else `MSHA`. `latitude`, `longitude`, `position` and `position_doubt_m` speak of MSHA's point.
- With `--id`, the plant's `co2_2023_check` holds its kiln report against EPA's workbook, from
  `archive/twin/kiln_claims.json`: whether they agree, the workbook's figure and row, and the ids of the claim and of its
  check. It is null for a plant without a report. The workbook is a younger source, so `last_evidence_us` is its time.
- With `--id`, `kiln_search` is null for a plant with a kiln report. For one without, it holds how many plants with
  kilns sent EPA a report, how many USGS counts, the share, and the id of the claim that no kiln was found.
- An unknown id, a state that is not two capital letters, both options together, and any other argument are usage errors
  (exit 2).
- `emissions_2023`, with `--id`, copies EPA's 2023 inventory rows for the plant's EIS id: amount, unit, line and EPA's
  own outlier flag. A pollutant without a row is not listed; it is never shown as zero.
- `districts` sets the 2023 kiln reports beside USGS's count of clinker plants in the same district: all 19 without an
  option, those of the state with `--state`, and with `--id` the one that counts the plant's own report. A number that
  USGS withholds is null. `co2_per_clinker` belongs to the district and to none of its plants. `nation` holds the same
  balance for the country, and what the kiln reports leave out: CO₂ from biomass and from fuel burned elsewhere on site.
- `stacks_2023`, with `--id`, lists the plant's monitored kiln stacks with hours, CO₂ by quarter, fuels and the rows of
  EPA's file. `unmonitored_2023` names kilns without a monitor and the CO₂ left for them.
- `limitation` states what the table can't say: no output in tonnes, no road distance, and no proof that a plant
  without a kiln report has no kiln.

## What a plant's reported CO2 is worth on a day (BD-006)

`claim assess --plant MSHA_ID [--as-of DAY] [--taken-for QUANTITY] [--for show|decide]` builds the claim about the
plant's kiln report for 2023 from `archive/twin/kiln_claims.json`, compiled in, and asks `fconc_core::claim_day`
whether it may be used so. It emits `FMT-CLAIM-ASSESS-OUT-1` and opens no file.

- A plant with a report has a claim on the three gases together (`reported-co2e`), a plant without one a claim that no
  kiln was found (`kiln-co2`). The ids are those that `tools/twin/kiln_claims.py` computes and `xtask check-claim`
  rebuilds.
- What counts is what was known at the end of the day, by UTC. EPA's answer was read on 2026-11-30. Its workbook was
  opened on 2026-12-23, and only from then on does the claim have a check and tell its risk. Without `--as-of` it is
  that day.
- Refusals: 206 for a day before the answer was read; 164 for another reported quantity; 405 for reported gases taken
  as what a kiln gave off, or the reverse; and with `--for decide` 402 while the claim tells no risk, and 207 for
  "none found". The first in the fixed order of guards is the refusal, `also_failed` lists the others, and `what`
  explains each. An unknown plant, day or word is a usage error (exit 2).
- `assessment` is the record whose hash is `digest`; `claim` and `check` are whole records. `tonnes` is null for "none
  found". `authority` is empty: this build records no decision to use a claim.
- The envelope is dated by the last file that counts on that day. An allowed use is no permission to act, and `Known`
  says what was reported, not that it is right.

## Who owned each plant, and when (BD-136)

`twin owners [--as-of DATE | --id MSHA_ID | --company WORDS]` answers from `archive/twin/owners.json`, compiled in, and
emits `FMT-TWIN-OWNERS-OUT-1`. It opens no file. `tools/twin/owners_table.py` builds the table from MSHA's history of
controllers and operators and from sales that USGS tells of, both in `archive/twin/owners/`.

- The envelope says `ObservedPublic`, dates the answer by the capture of MSHA's file and is never decision grade.
- `on` is null with `--id` or `--company`, `plant` and `sales` are null without `--id`, and `held` without `--company`.
  `record` and `limitation` are always there. `counts` comes with `on`.
- `--as-of` is a day that exists, from `since` to `through`, written year first. Nothing before 1994 was compared with
  USGS, so an earlier day is refused, while `--id` and `--company` show the older spells too.
- A day belongs to a spell if it lies between `from` and `to`, both included; null is open. A plant counts from
  `plant_from` to `plant_to`. Its number says nothing about how long it ran in that time.
- A spell keeps MSHA's name of the controller, and `companies` says which companies it stands for: MSHA writes some of
  them in two ways, and at some plants two owners into one name (`COMPANIES` in `owners_table.py`). Plants are counted by
  company. A plant with several counts under each of them, once in `plants`, and stands in `shared`. Often MSHA names
  only one of two owners, and then so does the answer.
- `record` counts sales in which control passed, those dated to 31 days or less, and partners' shares apart, and a change that MSHA never
  has counts as `never`, also where the buyer stood there before.
- `--company` finds letters anywhere in the name of a controller, a company or an operator, whatever their case. Fewer
  than three letters, or none found, is a usage error, like an unknown plant, two options together and a day out of
  range (exit 2). A number that MSHA files under cement and that is no cement plant is told as what it is.
- Names of persons are not in the table; `(a person)` stands for them. The table says nothing about shares, titles or
  market power, and nothing in it is an identity in the sense of ADR-ID-01: no id is minted here.
- `tests/twin_owners.rs` holds the command to the answers in `fixtures/twin/owners_answers.json`, which
  `owners_table.py --write` works out in another language from the same table.

## The terminal table (BD-107)

`twin terminals [--state XX | --id ID]` selects from `archive/twin/terminals.json`, compiled in, and emits
`FMT-TWIN-TERMINALS-OUT-1`. It reads no file and estimates nothing. `tools/twin/terminal_table.py` builds the table from
lines of EPA's facility registry and from Tennessee's list of approved cement sources, and `GATE-TWIN-TERM-01`
(`xtask check-twin-term`) rebuilds it.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us` and is never decision grade. `credit` names
  Tennessee's transport department, as its terms ask.
- Without `--id`, `terminals` holds a short row for each selected terminal, `states` the coverage of each selected state
  and `left_out` the records that only look like terminals. With `--id`, `terminals` holds that terminal's whole record,
  `states` its own state and `left_out` null.
- Every state is `Incomplete`. `found` is null, never 0, for a state without rows.
- An unknown id, a state that is not two capital letters, both options together, and any other argument are usage errors
  (exit 2).
- `limitation` states what the table can't say: that a state has no other terminals, that a `reported` terminal still
  runs, and any tonnage, capacity or supplying plant.

## The table of solved heat (BD-109, BD-111)

`twin heat [--case ID]` selects from `archive/twin/heat.json`, compiled in, and emits `FMT-TWIN-HEAT-OUT-1`. It reads no
file and solves nothing. `workers/fsim`, a program apart, solves four cases with FrankenSim's `fs-conduction`, and
`tools/twin/heat_table.py` sets its solutions beside the published measurements.

- The scope is `SolvedBesideMeasured`. The envelope says `ModelledUncalibrated` from `ObservedPublic` inputs, dates the
  answer by `last_evidence_us` (when the solutions were made) and is never decision grade. `made_with` names the commits
  of FrankenSim and of the worker, the compiler, and how many of the worker's tests ran and passed.
- Without `--case` each case is a short row with `far_off`; with it the whole record. Errors are computed less measured,
  so minus is too cold: in °F for the columns, in °C for the kilns.
- `reaches` holds the hour of 1,000, 2,000 and 3,000 psi by the computed and by the measured temperature, both read from
  the cylinders at the equivalent age. Null: not within the record.
- `what_moves_it`, in the record of a column, has a row for each of 13 inputs: what a tenth more and a tenth less of it,
  or 5 °F more and less, do to the computed peak of the centre and to its widest lead over another thermometer.
  `tools/twin/heat_moves.py` works them out with the numpy model, and the table refuses rows of another model or case.
- `fitted_to_its_own_shell` is true for the kiln whose lining was fitted to the shell it is shown beside.
- An unknown id and any other argument are usage errors (exit 2); the message names the command that lists the ids.
- `limitation` states what the cases can't say: nothing about another pour or kiln, no cracking, no core, and nothing on
  fuel or emissions.
- `tests/twin_heat.rs` holds the command to the table, `tools/twin/test_heat_table.py` the table to the solutions, and
  `xtask check-twin-heat` and `check-twin-kiln` the solutions to their pass rules.

## The table of docks (BD-145)

`twin docks [--state XX | --id ID]` selects from `archive/twin/docks.json`, compiled in, and emits
`FMT-TWIN-DOCKS-OUT-1`. It reads no file and estimates nothing. `tools/twin/docks_table.py` builds the table from the
Corps of Engineers' list of docks, the ship tracks of 2023 that NOAA publishes, customs' tons by district and month as
USGS prints them, and the Census Bureau's list of ports. `tools/twin/ship_stays.py` turns the tracks into stays.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us` and is never decision grade. `credit` names
  NOAA, the Corps and USGS.
- Without `--id`, `docks` holds a short row for each selected dock; with `--id` the whole record with its sure ships.
  `districts` holds each customs district of a dock that is shown, with all its docks, also those in another state.
  A dock on a river or a lake that no ship from the sea reaches has no district.
- `cement_ships` counts only calls with a reason to be sure, and each names it in `sure_by`: the dock takes nothing but
  cement (`dock`), the ship lay at such a dock within 30 days and mostly at docks for cement (`voyage`), or it carries
  cement by its name or by most of its calls (`ship`). The last takes four calls or more in the year, 60% of them at docks
  for cement and at least two where nothing else is handled. At docks on the Great Lakes only `ship` counts, for ships
  with stone and ore lie there in winter.
- `hours_at_the_dock` and `at_anchor_before` are hours in which a ship lay still, as the tracks show them.
  `at_anchor_before` is 0 for a ship that came straight in or from another dock, and never says why a ship waited.
  `ships` sums both up over all docks that a ship from the sea reaches, without the stays that the year cuts off.
- `silos_hold` and `unloads_an_hour` are null where the Corps does not tell them, never 0.
- `load_t` is customs' tons of a district and month, written to a call only if one country overseas sent them all
  (15,000 to 40,000 t; countries with less than 1,000 t don't count) and one sure ship of 150 m or more came there in that
  month, to a dock that takes nothing but cement. Cement from Canada and Mexico may come by land and is left aside.
  `tons_an_hour` in `ships` is `load_t` over `hours`, for the slowest, the middle and the fastest of these ships.
- No name or number of a ship is in the table or in the repository.
- An unknown id, a state that is not two capital letters, both options together, and any other argument are usage errors
  (exit 2). A state without a dock gets an empty list, which says nothing of whether cement is landed there.
- `limitation` states what the table can't say: what a ship carried, any barge, docks that nothing points to, and how
  old the surveys are.
- `tests/twin_docks.rs` holds the command to the table, and `tools/twin/test_docks_table.py` the table to its extracts.

## The weather table (BD-112)

`twin weather [--state XX | --id MSHA_ID [--day DATE --hours FILE [--concrete-f 32..120]]]` selects from
`archive/twin/weather.json`, compiled in, and emits `FMT-TWIN-WEATHER-OUT-1`. `tools/twin/weather_table.py` builds the
table and the hourly files from NOAA's station network, and `GATE-TWIN-WX-01` (`xtask check-twin-wx`) rebuilds it.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us` and is never decision grade. `credit` names NOAA
  and says that the readings were selected.
- `plants` has every selected plant. `station` is null for the one without a complete station, and `no_station_because` says
  why. `stations` holds short rows, or with `--id` the whole record with its twelve months.
- `FILE` must have the SHA-256 that the table gives the plant's station. Any other file refuses 222 (exit 8), and one that
  cannot be read exits 5. It is at most 4 MiB.
- `day.hours` has 24 rows by the station's standard time. A reading that the station does not have is null, never 0.
- With `--concrete-f` each row has the evaporation from fresh concrete, calculated by `fconc_world::weather`.
- `--day` without `--id` or `--hours`, `--concrete-f` without `--day`, a day outside 2023, an unknown id and a plant without a
  station are usage errors (exit 2).

## The fly ash table (BD-106)

`twin ash [--state XX | --id EIA_ID]` selects from `archive/twin/ash.json`, compiled in, and emits
`FMT-TWIN-ASH-OUT-1`. It reads no file and estimates nothing. `tools/twin/ash_table.py` builds the table from rows of
EIA's 2025 Form EIA-923 workbooks and lines of EPA's registry and inventory, and `xtask check-snap` (GATE-SNAP-01, in
part) rebuilds it.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us` and is never decision grade. `credit` names
  the publisher.
- Amounts are thousand short tons, as strings with EIA's one decimal. Null is a cell that EIA left empty, never 0.
- Without `--id`, `plants` holds a short row for each selected plant and `states` the totals of each selected state. With
  `--id`, `plants` holds that plant's whole record and `states` its own state. A state without plants gives empty lists.
- An unknown id, a state that is not two capital letters, both options together, and any other argument are usage errors
  (exit 2).
- `limitation` states what the table can't say: what the ash was sold for, whether it met ASTM C618, and anything about
  another year.

## The cement market table (BD-106)

`twin market [--state XX]` selects from `archive/twin/market.json`, compiled in, and emits `FMT-TWIN-MARKET-OUT-1`. It
reads no file and estimates nothing. `tools/twin/market_table.py` builds the table from USGS's archived workbook "Cement
in August 2026", and `xtask check-snap` (GATE-SNAP-01, in part) rebuilds it.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us` and is never decision grade. `credit` names
  the publisher.
- Amounts are metric tons as strings of digits. Each list of months follows `months`, January 2025 to August 2026. Null
  is a month that USGS withheld, never 0.
- `nation` is always shown. Without `--state`, `states` holds a short row for each of 52 and `destinations` is null. With
  it, `states` holds that state's months, `destinations` its parts, `clinker_made` and `shipped_from` the districts that
  contain it, and the two tables of imports only its customs districts.
- A place that USGS names neither as a destination nor as a customs district, a state that is not two capital letters,
  and any other argument are usage errors (exit 2).
- `limitation` states what the table can't say: what importers outside the survey sold, what one plant made, where
  imports were used, and any selling price.

## The trends table (BD-106)

`twin trends` shows `archive/twin/trends.json`, compiled in, and emits `FMT-TWIN-TRENDS-OUT-1`. It takes no argument
(any is a usage error, exit 2), reads no file and estimates nothing. `tools/twin/trends_table.py` builds the table from
archived files of BLS, the Census Bureau and Statistics Canada, and `xtask check-snap` (GATE-SNAP-01, in part) rebuilds
it.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us` and is never decision grade. `credit` holds
  the notice that Statistics Canada's licence asks for.
- `prices`, `construction`, `canada_sales` and `canada_rail` each have a `unit`, their own `months` and `rows`. Every
  list in a row follows those months. Figures are strings: indexes with three decimals, all others whole numbers.
- Null is a month without a published number, never 0, and `quality` gives the reason.
- `revised_since_october` names the months whose index BLS has changed since its report for October 2026.
- `limitation` states that nothing here is a price or a volume of concrete.

## The table of highway bids (BD-106)

`twin bids [--item CODE]` shows `archive/twin/bids.json`, compiled in, and emits `FMT-TWIN-BIDS-OUT-1`. It reads no
file and estimates nothing. `tools/twin/bids_table.py` builds the table from the rows of Caltrans's contract cost
pages (`archive/twin/extract-bids/`), and `xtask check-snap` (GATE-SNAP-01, in part) rebuilds it.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us`, the time of the last page, and is never
  decision grade.
- Without `--item`, `groups` holds six kinds of work in each year since 1993, `sizes` the bids since 2022 by job size,
  and `items` a short row for each of 57 items. With it, `groups` and `sizes` are null and the one item has its
  `years` and `recent`, one row per bid since 2022.
- `low`, `median` and `high` are prices that somebody bid; `dollars_per_yd3` is all dollars over all cubic yards.
  Figures are strings: prices with two decimals, counts, cubic yards and dollars as whole numbers.
- `left_out` counts the bids that are in no unit of volume, or at no price.
- A code that is not in the table, and any other argument, are usage errors (exit 2).
- `limitation` states that these are prices of concrete in place, not of ready-mix concrete, for expected quantities.

## The least haul of cement (BD-113)

`twin haul [--state XX] [--without NAME]` solves the problem in `archive/twin/haul.json`, compiled in, and emits
`FMT-TWIN-HAUL-OUT-1`. It reads no file. `tools/twin/haul_table.py` builds the table, and `xtask check-twin-haul`
(GATE-TWIN-HAUL-01) rebuilds it and compares both solvers.

- It is a calculation. The envelope's origin is `CounterfactualInference`, never `ObservedPublic`. It is dated by
  `last_evidence_us`, and its input hash covers the emitted data. `scope` is `LeastHaulNotObserved`, and `limitation`
  says that no row is a real shipment.
- `county_tons` is always `ModelBasedDisaggregation` (INV-TWIN-10): the total of a state, or of one of the 11 areas
  into which USGS divides five states, split by people. `checks` measures that guess in two ways.
- The plan is worked out on every call and shown only if its own values prove that no plan has fewer ton-metres.
- `--without` takes one origin away by its exact name. Every port that is left lands the same share more, and `more`
  says how many tons that is. `checks` is null then, because it belongs to the plan with every origin.
- `--state` keeps all origins and shows one state with its counties. An independent city that shares its name with a
  county ends in ` city`.
- Tons and ton-metres are whole numbers. Kilometres have one decimal, rounded from whole metres.
- An unknown origin, a state outside the table, a state that is not two capital letters, and any other argument are
  usage errors (exit 2).

## What a change would have done to US cement (BD-117)

`twin shock [--state XX --percent N | --district NAME --kilns N] [--from YYYY-MM] [--months N]` answers from
`archive/twin/shock.json`, compiled in, and emits `FMT-TWIN-SHOCK-OUT-1`. It reads no file.
`tools/twin/shock_table.py` builds the table and answers the same questions; `tests/twin_shock.rs` requires equal tons.

- It is a calculation. The envelope's origin is `CounterfactualInference`, never `ObservedPublic`. It is dated by
  `last_evidence_us`, and its input hash covers the emitted data. `scope` is `ChangeNotObserved`.
- With `--state`, the `change` of all `origins` adds up to `demand.change` exactly. `N` is a whole percent from -100 to
  100. An area's change is rounded to whole tons and split among the origins by the largest remainder.
- With `--district`, only that district is shown. `loss.by_month` has the months of the change and the five after them,
  which can run past the last month that USGS has reported. `low` and `high` are two standard errors away from
  `shipped_less`. `N` is at most the district's number of kilns.
- `limitation` says that who supplies whom is guessed, what a stopped kiln is taken to have made, that the loss
  is a habit and not the effect of a breakdown, and that who makes up for it is not settled. No field names such a
  district.
- Without a change it shows all twelve months, with `demand` and `loss` null. `checks` is in every answer.
- The months must lie within the twelve of the table. Half a pair of options, both pairs at once, `--from` or `--months`
  without a change, a state or district that the table does not hold, and any other argument are usage errors (exit 2).

## Cement that went by rail (BD-118)

`twin rail [--from REGION] [--to REGION]` answers from `archive/twin/rail.json`, compiled in, and emits
`FMT-TWIN-RAIL-OUT-1`. It reads no file. `tools/twin/rail_table.py` builds the table from the Surface Transportation
Board's public waybill sample.

- The envelope says `ObservedPublic` and `Derived`, and the numbers are estimates: each year of a move, and each year's
  total, comes with the standard `error` of its sample. Sums that the command adds, prices and checks have none. The
  answer is dated by `last_evidence_us`, and its input hash covers the emitted data. `scope` is `SampledPublic`.
- `REGION` is a code, or a region's name up to a comma or a hyphen. A name that no region or more than one has is a
  usage error (exit 2), as is any other argument.
- `moves` holds the pairs of regions that were asked for, the largest first: loads with both regions named and one bill
  from start to end. `moves_tons` adds them up by year. A null year, and a pair that is not there, can be real cement:
  the Board names a region only where at least three stations share the traffic, and loads on a new bill are left out.
- `filled` tons are guessed from a waybill's cars. The `error` beside them does not cover the guess.
- `regions` lists what can be asked for. It is null in an answer about a region.
- `prices` are bills, and railroads may disguise what a contract pays; `checks.railroads` sets dollars a ton beside the
  railroads' own reports. `limitation` says so too, and that no row is the shipment of a plant.

## What it costs to bring cement to a county (BD-119)

`twin route [--from ID] [--to FIPS] [--terminal DOLLARS] [--truck P] [--rail P] [--barge P]` answers from
`archive/twin/route.json`, compiled in, and emits `FMT-TWIN-ROUTE-OUT-1`. It reads no file. `tools/twin/route_net.py`
measures the ways and `tools/twin/route_table.py` builds the table.

- The envelope says `ModelledUncalibrated` and `CounterfactualInference`: these are costs of ways that nobody was seen
  to take, at grain's rates for trucks and barges and at the mean of the waybills for cement by rail. `scope` is
  `LeastCostNotObserved`. The answer is dated by `last_evidence_us`, and its input hash covers the emitted data.
- With both ends `ways` has each carrier's cheapest way. With `--to` alone `places` ranks all plants and ports that
  reach the county. With `--from` alone the answer is `within`, `cheapest_for`, `terminals`, `markets` and `map`. With
  neither it is `nation`, all `places` and `map`. The parts that were not asked for are null.
- `map` has one row for each county that is reached: code, dollars per ton, way, place and terminal (null for a truck all
  the way). From one place it is that place's cheapest way; without either end, the cheapest from any place.
- `ID` is a plant's MSHA id or a port's, such as `port:Houston, TX`, and `FIPS` has five digits. One that the table
  does not hold is a usage error (exit 2), as is any other argument.
- `--terminal` takes 0 to 1000 dollars a metric ton with at most two decimals. The percentages are whole, from 1 to
  1000. `assumed` repeats them.
- All costs are whole thousandths of a dollar, rounded half up once per leg, and shown in cents. Of equal ways the
  truck's comes first, then the train's. Of equal terminals or places the one that the table lists first is taken.
- Roads are measured up to 600 km from a plant or port and 240 km from a terminal. A carrier that needs a longer one
  is left out, so `ways` can be empty, with exit 0. `terminal_may_cost` is null where the place has no road to the
  county.
- A `ship` crosses a lake or the sea. Its `dollars_per_t` is null, and it is never the cheapest way.
- `county_tons` is always `ModelBasedDisaggregation` (INV-TWIN-10). No row says what a plant made, shipped or was
  paid, and `limitation` says why the cheapest way does not tell who supplies whom.
- `tests/twin_route.rs` holds the command to the answers in `fixtures/twin/route_answers.json`, which `route_table.py
  --write` works out in another language from the same table.

## How a kiln stops and starts (BD-120)

`twin stops [--plant ID] [--hours N] [--year YYYY]` answers from `archive/twin/stops.json`, compiled in, and emits
`FMT-TWIN-STOPS-OUT-1`. It reads no file. `tools/twin/stops_table.py` builds the table from EPA's files.

- The envelope says `Derived`, `ObservedPublic` and `Estimated`: the hours are the plants' own, and what they say of a
  kiln in general is an estimate from two. `scope` is `TwoKilnsByTheHour`. The answer is dated by `last_evidence_us`,
  and its input hash covers the emitted data.
- `plant`, `stop` and `year` are null unless their option is given. The options can be combined.
- `--plant` takes the MSHA id of an open or closed cement plant. One without a kiln stack in the greenhouse gas reports
  is a usage error (exit 2), as is any other argument.
- `--hours` is a whole number from 1 to the longest stop in the record. `a_year` is the number of stops that long or
  longer in 8,760 hours of record, to one decimal, rounded half up.
- `--year` takes one of the years on record, in four digits. Its answer has one row for each kiln, and two where the
  record has a hole. The hours of a stop count from the start of the row. A stop that the row cuts off has the hours
  that the row shows, and it is not in `lengths`.
- No row says why a kiln stopped or what it made. `limitation` says what the two kilns cannot show.
- `tests/twin_stops.rs` holds the command to the answers in `fixtures/twin/stops_answers.json`, which `stops_table.py
  --write` works out in another language from the same table.

## How much cement lies in stock (BD-121)

`twin stock [--district NAME [--kilns N --from YYYY-MM [--months N]]] [--year YYYY]` answers from
`archive/twin/stock.json`, compiled in, and emits `FMT-TWIN-STOCK-OUT-1`. It reads no file. `tools/twin/stock_table.py`
builds the table from USGS's yearbooks and monthly reports.

- The envelope says `Derived`, `ObservedPublic` and `Estimated`: the counts at the ends of a year are USGS's, and the
  months between are worked out. `scope` is `StocksBetweenYearlyCounts`. The answer is dated by `last_evidence_us`, and
  its input hash covers the emitted data.
- `districts` holds all 18, or the one that `--district` names. `years` is null without an option. With both options it
  holds one row.
- `--district` takes a name exactly as `districts` has it. An unknown name is a usage error (exit 2). So is a year
  outside the table, or one that `left_out` lists for the district.
- `--kilns` is from 1 to the kilns that the district had in that year, and the `--months` (1 if not given) end with
  the year at the latest. It needs `--district` and `--from`, and does not go with `--year`. `stopped` holds the
  answer and is null without it. With it the envelope says `ModelledUncalibrated` and `CounterfactualInference`, as
  for `twin shock`.
- The loss in cement is the clinker lost, times the year's `cement_per_clinker` or its median over all years, whichever
  is less, rounded half up from the whole clinker lost so far. `days` is rounded half up to one decimal from `stock`.
- `lowest` and `highest` are null where the season is not sure. The field explanations in `robot-docs schema` give the
  rule.
- No row says what one plant held, and nothing is said about the months after the last count.
- `tests/twin_stock.rs` holds the command to the answers in `fixtures/twin/stock_answers.json`, which `stock_table.py
  --write` works out in another language from the same table.

## What cement sold for (BD-122)

`twin price [--district NAME] [--year YYYY]` answers from `archive/twin/price.json`, compiled in, and emits
`FMT-TWIN-PRICE-OUT-1`. It reads no file. `tools/twin/price_table.py` builds the table from USGS's yearbooks and three
answers of BLS.

- The envelope says `Derived`, `ObservedPublic` and `Estimated`: USGS completed its survey with estimates, and
  `freight_from_sea` is worked out. `scope` is `MeanValueBeforeDelivery`. The answer is dated by `last_evidence_us`, and
  its input hash covers the emitted data.
- `districts` holds all 20 rows of USGS's table, or the one that `--district` names. Two of them are no district of the
  48 states: Alaska with Hawaii, and `Importers`. Their `off_mean`, `freight_from_sea` and `seaport` are null.
- `rows` holds all years of the district, or all districts in the year, or one row with both options. Without an option
  it holds the last year. `nation` always holds every year.
- An unknown name and a year outside the table are usage errors (exit 2). `United States` is not a district.
- `at_odds` and `checks` are always whole. The field explanations in `robot-docs schema` say what each number is.
- No row says what one plant charged, and none is a price on a site.
- `tests/twin_price.rs` holds the command to the answers in `fixtures/twin/price_answers.json`, which `price_table.py
  --write` works out in another language from the same table.

## What cement and concrete cost to make (BD-146)

`twin cost [--state XX] [--tons-not-made N]` answers from `archive/twin/cost.json`, compiled in, and emits
`FMT-TWIN-COST-OUT-1`. It reads no file. `tools/twin/cost_table.py` builds the table from the Economic Census of 2017
and 2022 and from USGS's yearbooks.

- The envelope says `Derived`, `ObservedPublic` and `Estimated`: Census filled in part of the numbers. `scope` is
  `MeanOfAnIndustry`. The answer is dated by `last_evidence_us`, and its input hash covers the emitted data.
- `cement` and `concrete` have each cost as a share of sales in 2022 and 2017, and in dollars of 2022 for a metric
  ton, by two ways, and for a cubic yard.
- `not_made` takes it that a ton of cement that is not made saves its materials, fuels and electricity and nothing
  else, and that the price stays. `asked` is null without `--tons-not-made`; with it, the dollars are whole ones, half
  a dollar up.
- `states` has a row for each industry in each state, or in the one of `--state`. A number that Census withheld is
  null. The program never works one out from the others.
- `checks` has the three rules and what they found for both years. A test holds the sentence in `limitation` to it.
- A state without either industry, and tons that are not a whole number from 1 to 1,000,000,000, are usage errors
  (exit 2).
- No row says what one plant spends.
- `tests/twin_cost.rs` holds the command to the answers in `fixtures/twin/cost_answers.json`, which `cost_table.py
  --write` works out in another language from the same table.

## What the kilns burned (BD-123)

`twin energy [--year YYYY] [--replace FUEL --with FUEL --percent N]` answers from `archive/twin/energy.json`, compiled
in, and emits `FMT-TWIN-ENERGY-OUT-1`. It reads no file. `tools/twin/energy_table.py` builds the table from USGS's
yearbooks, EPA's yearly workbooks and table C-1 of 40 CFR 98.

- The envelope says `Derived`, `ObservedPublic` and `Estimated`: the tons are a survey's, and their heat is a usual one.
  With a swap it says `ModelledUncalibrated` and `CounterfactualInference`. The answer is dated by `last_evidence_us`,
  and its input hash covers the emitted data.
- `kilns`, `power` and `carbon` hold every year, or the one that `--year` names. `--replace`, `--with` and `--percent`
  go together; without `--year` they ask about 2023, and the three lists then hold that year. `swapped` is null without
  them.
- A swap keeps the heat, by the higher heating value. It is worked out in whole numbers: tons, thousandths of a GJ and
  hundredths of a kg. The low and high ends are the least and the most of the four cases that two loose fuels make.
- A year outside the table, an unknown fuel, one fuel for itself, a percentage outside 1 to 100 and a part of the three
  options are usage errors (exit 2).
- `at_odds`, `checks`, `fuels` and `limitation` are always whole. The field explanations in `robot-docs schema` say what
  each number is. No row says what one plant burned.
- `tests/twin_energy.rs` holds the command to the answers in `fixtures/twin/energy_answers.json`, which
  `energy_table.py --write` works out in another language from the same table.

## Who gives way when demand changes (BD-124)

`twin swing [--percent N [--area NAME]]` answers from `archive/twin/swing.json`, compiled in, and emits
`FMT-TWIN-SWING-OUT-1`. It reads no file. `tools/twin/swing_table.py` builds the table from tables 9 and 18 of USGS's
yearbooks and from `price.json` and `route.json`.

- Without a question the envelope says `ObservedPublic` and the answer lists the areas, the sources and the checks;
  `swung` is null. With `--percent` it says `CounterfactualInference`. The answer is dated by `last_evidence_us`, and
  its input hash covers the emitted data.
- `--percent` is a whole number from -50 to 50, without 0. `--area` takes one of the listed areas and changes that one
  only. Anything else is a usage error (exit 2).
- The rule is worked out in whole numbers (`i128`), with a power of e of its own, so every machine finds the same tons.
  The loop that brings pull and use together settles for every question that can be asked; the tests try them all in the
  program that built the table.
- `after` is what USGS reported plus the change by the rule, so an error of the rule in 2023 itself does not count as an
  effect. Districts that would need more than their capacity are named in `too_full` and not held back.
- `limitation` and `checks` are always whole. No row says what one plant made or shipped.
- `tests/twin_swing.rs` holds the command to the answers in `fixtures/twin/swing_answers.json`, which
  `swing_table.py --write` works out in another language from the same table.

## The country's cement month by month (BD-125)

`twin run [--start YYYY] [--percent N [--area NAME]]` answers from `archive/twin/run.json` and the freight in
`swing.json`, both compiled in, and emits `FMT-TWIN-RUN-OUT-1`. It reads no file. `tools/twin/run_table.py` builds the
table from the monthly reports of USGS and from the tables of `twin swing`, `twin price` and `twin stock`.

- Every answer is a run, so the envelope always says `CounterfactualInference`. The answer is dated by
  `last_evidence_us`, and its input hash covers the emitted data.
- `--start` is a year from 2006 to 2026, and the run starts in its January. Without it the run starts in the month
  after the record. `--percent` is a whole number from -50 to 50, without 0. `--area` takes one of the listed areas
  and changes that one only. Anything else is a usage error (exit 2).
- A run that starts in 2006 to 2014 or in 2016 to 2024 uses the numbers that were fitted on the other of these two
  halves; `fitted_on` says which.
- `really` is what USGS counted, and null where it has not counted yet or withheld a number. No withheld number is
  worked out or taken as nothing.
- The rule is worked out in whole numbers (`i128`) and shares its power of e and its split of an area's demand with
  `twin swing`, so every machine finds the same tons.
- `limitation` and `checks` are always whole. No row says what one plant made or shipped.
- `tests/twin_run.rs` holds the command to the answers in `fixtures/twin/run_answers.json`, which
  `run_table.py --write` works out in another language from the same table.

## How hot a thick pour gets inside (BD-126)

`twin pour` answers from `archive/twin/pour.json`, compiled in, and emits `FMT-TWIN-POUR-OUT-1`. With `--plant` it
also reads the compiled `weather.json`. It opens no file. `tools/twin/pour_table.py` builds the table from the pours,
cements, curves and weather in `archive/twin/pour/`.

- Without options it lists the measured pours, and the envelope says `Derived` from `ObservedPublic`. With options it
  answers about one pour, and the envelope says `CounterfactualInference`: nobody has poured or measured it.
- `--shape`, `--thick-ft`, `--forms`, `--cement`, `--water`, `--placed-f` and the air are required. The air is
  `--air-f`, or `--plant` with `--month`. `--ash` and `--ash-class` go together, and `--wide-ft` does not go with a
  round column. Sizes have at most two decimals, everything else is whole. Anything else is a usage error (exit 2).
- The rule is worked out in whole numbers (`i64` for the cells, `i128` for what is worked out once), so every machine
  finds the same tenth of a degree. A pour is followed for 720 hours at most.
- `checks.lossless` holds nine laboratory mixes that lost no heat. The rule was not fitted to them and is too hot
  for each, so for pours far thicker than those judged it errs on the hot side.
- `eight_of_ten_f`, `place_at_most_f`, `tight_blanket_f`, `beyond` and `section` are always there; `section` is null
  without `--section`. `limitation` and `checks` are
  always whole. The command never says that a pour is safe.
- `tests/twin_pour.rs` holds the command to the answers in `fixtures/twin/pour_answers.json`, which
  `pour_table.py --write` works out in another language from the same table.

## How strong a changed mix gets (BD-127)

`mix change` answers from `archive/twin/mix.json`, compiled in, and emits `FMT-MIX-CHANGE-OUT-1`. It opens no file.
`tools/twin/mix_table.py` builds the table from the measurements in `archive/twin/mix/`.

- Without options it lists the measured mixes and swaps, and the envelope says `Derived` from `ObservedPublic`. With
  options it answers about one change, and the envelope says `CounterfactualInference`: nobody has tested the new mix.
- `--cement`, `--water` and `--psi` of the tested mix are required, and something has to change or be needed. What is
  not named stays as it was. Pounds are whole. `--ash-class` goes with ash in either mix. Anything else is a usage error
  (exit 2).
- `FCONC-REF-190` (exit 3) refuses a mix or a change of the water ratio outside of `tested`, Class C ash, slag against
  cement alone, and more ash against cement alone than two US reports tested. `fconc-core` owns the code.
- The answer is worked out in whole numbers (`i128`), so every machine finds the same ten psi.
- `by` tells whether the fitted rule or ACI's table answered. `eight_of_ten_psi`, `aci_table_psi`, `limitation` and
  `checks` are always there. The command never says that a mix is good enough.
- `tests/mix_change.rs` holds the command to the answers in `fixtures/twin/mix_answers.json`, which
  `mix_table.py --write` works out in another language from the same table.

## How many trucks are worth having (BD-130)

`gym fleet` answers from `archive/twin/fleet.json`, compiled in, and emits `FMT-GYM-FLEET-OUT-1`. It opens no file and
plays no day. `tools/twin/fleet_table.py` builds the table from the days that
`crates/fconc-world/examples/fleet_days.rs` played.

- Without options it lists the areas, their seasons and the means of the simulated days. With `--area` it answers
  about one business. The envelope says `CounterfactualInference` in both cases: nobody has run such a business.
- An unknown area, a cost outside its bounds or an option without `--area` is a usage error (exit 2).
- `--dispatcher` chooses who sends the trucks, `punctual` or `nearest`. `--crew-hour` and `--joint-cost` put other
  prices on the same days; the dispatcher goes on planning with the usual ones.
- `FCONC-REF-190` (exit 3) refuses a business with a month quieter or busier than the days that were played, and costs
  at which more or fewer trucks than were played would be best. `fconc-core` owns the code.
- The answer is worked out in whole numbers (`i128`), so every machine finds the same dollar.
- `scope` is `ToyFixture`, and `limitation` and `checks` are always there.
- `tests/fleet.rs` holds the command to the answers in `fixtures/twin/fleet_answers.json`, which `fleet_table.py
  --write` works out in another language from the same table.

## A dispatch day from a file (BD-140)

`gym day --input PATH` reads `fconc.gym.day.v1`, plays it `--days` times (10 to 1,000, 100 without it) with one of the
gym's dispatchers, and emits `FMT-GYM-DAY-OUT-1`. `scope` is `Sim`. It writes nothing and sends nothing.

- The file has the plants, the trucks by shift, the orders and the minutes of every drive. All numbers are strings. At
  most 20 plants, 200 trucks, 250 orders and 800 loads; volumes in steps of half a cubic yard; one stop for a plant.
- `begin_within_minutes` of an order has no default: without it `FCONC-REF-102` (exit 3). An order that no plant can
  reach with 6 minutes to spare is refused with `FCONC-REF-101`, a doubled id with `FCONC-REF-231`, a JSON number with
  `FCONC-REF-175`. An unknown field, a time that is none and an order that could only be loaded after `closes` are usage
  errors (exit 2); an unreadable file exits 5.
- The seeds of the plays are 0, 1, 2 and so on. The same file, options and build give the same bytes, and two files or
  fleets meet the same chances. `input_digest` is the file's.
- Of each order it tells the first pour, the crew's waiting and the end on half of the days and on nine in ten (`null`
  is never), and on how many days a pause was longer than the order allows, a load was refused or concrete was left
  over. A crew that does not get all of its concrete counts as waiting until `closes`, so a day with too few trucks
  never looks calm. `timetable` is the day on which everything takes its average. `--fleets yes` adds the same days with
  60 to 120% of the trucks.
- `limitation` is always there: where the spread of the times comes from, what is left out, and that no real day has
  been held against it. It gives no advice on what a purchaser accepts.
- `tests/gym_day.rs` holds every figure to `crates/fconc-world/reference/day.py own`, which reads the file and plays the
  day with other code, and one load to a sum done by hand.

## What a fuel's ash does to the clinker (BD-132)

`kiln ash --input PATH` reads `fconc.kiln.ash.v1` and emits `FMT-KILN-ASH-OUT-1`. The averages of U.S. coals and the
checks come from `archive/twin/clinker.json`, compiled in, which `tools/twin/clinker_table.py` builds from the files
in `archive/twin/clinker/`.

- Inputs: `heat_basis`, which must be `Gross`; `heat_gj_per_t` (2 to 12); `feed`, five oxides in percent; `fires`, 1
  to 100 choices of 1 to 20 fuels each; if wanted `target_lsf` (60 to 120) and `major_pct` (90 to 100). Numbers are
  exact decimal strings and are held in ten-thousandths. The heat shares of a fire must come to 100 within 1 and are
  scaled.
- A fuel names a `coal` of the table or gives `gj_per_t` (5 to 150), `ash_pct` (0 to 60) and, unless that is 0, the
  oxides of its `ash`. What it gives goes before the table's.
- `FCONC-REF-183` (exit 3) refuses heat on any basis but the gross one, and a fuel of which neither the file nor the
  table tells the heating value or the ash. This crate owns the code. Other faults are usage errors (exit 2), also a
  feed with a lime saturation outside of 60 to 150, and ash that leaves less than 1% of the clinker to the feed.
- The clinker's oxides are the feed's, scaled to `major_pct` less the ash's, plus the ash's. All of the ash stays.
  `phases` is null where Bogue's rule does not hold: with alumina below 0.64 of iron, or where a phase would be below
  nothing.
- `feed_lsf_for_target` changes the feed's lime alone. It is null without a target, or where no lime gives it.
- `alkalis` (K2O, Na2O and Na2O + 0.658 K2O) is told if the feed has both `k2o` and `na2o`, and null if it has neither.
  Then every ash that the file describes needs them too; one of the two alone is a usage error.
- The answer is worked out in whole numbers (`i128`). The envelope says `Assumed` and `Synthetic`, as for every
  supplied file, and is bound to the file's digest: the kiln is the caller's. `checks` tells how the rule did on
  thirteen measured burns, and `limitation` what it leaves out.
- `tests/kiln_ash.rs` holds the command to `fixtures/twin/clinker_answers.json`, which `clinker_table.py --write`
  works out with the same rule.

## The cheapest raw mix for a wanted clinker (BD-133)

`rawmix clinker --input PATH` reads `fconc.rawmix.clinker.v1` and emits `FMT-RAWMIX-CLINKER-OUT-1`. It joins the lots
and assays of `rawmix solve` with the fires of `kiln ash`, by the same functions.

- Inputs: 1 to 12 `lots`, 1 to 6 `members` with one assay of every lot, 1 to 12 `fires`; `windows` of the clinker's
  LSF, SM and AM; `clinker_t`; if wanted `limits`: `clinker_mgo_pct`, `clinker_na2oeq_pct` (Na2O + 0.658 K2O),
  `feed_so3_pct`, `feed_cl_pct`. A limit needs its analysis in every assay, that on alkalis also in every ash; a
  missing one is a usage error and never taken as zero.
- An assay may come to 102%, because laboratories' totals often lie a little above 100, and needs at least 10% of the
  five oxides. `kiln ash` takes the same total.
- For each fire the answer has the recipe of least cost whose clinker meets every window and limit with every member,
  and makes at least `clinker_t` with each. A clinker has at least 0.1% iron oxide, so that no ratio lacks a divisor.
- The draw is a linear program over `fconc_core::wide_lp`, whose proof is checked before anything is said. Each lot's
  analysis as clinker is rounded to 0.001% first, or to 0.01% where the exact answer would not fit into 38 digits;
  `assays_rounded_to_pct` says which.
- `worth` comes from solving again with one limit loosened by one step. `alone_usd_per_t` comes from solving for one
  member. Without a mix, `conflict` names the limits in the proof that there is none, and `enough_alone` the first
  step, up to 64, at which that limit alone lets one through.
- Refusals: 175 for a number that is no exact decimal in quotes, 177 for another basis or LSF convention or a lot
  without `loi_ref`, 178 without members, 179 for a lot without `custody`, 183 as `kiln ash`, 454 (exit 3) if no fire
  has a mix, 451 (exit 4) if a search needs more than 4096 pivots, 172 for an answer that does not fit, 453 (exit 8)
  if a proof fails. A file that cannot be read ends with exit 5, and everything else is a usage error (exit 2).
- The certificate scope is `TestedMembers`. Nothing is said of other assays, of grinding or of burning, and sulfur and
  chloride are limited in the feed alone.
- `tests/rawmix_clinker.rs` holds the command to `fixtures/rawmix/clinker_answers.json`, which
  `tools/twin/clinker_mix.py --write` works out with a solver of its own.

## When to run a mill (BD-141)

`mill hours --input PATH` reads `fconc.mill.hours.v1` and emits `FMT-MILL-HOURS-OUT-1`, scope `Sim`. `mill year` runs a
mill on the compiled prices of `archive/twin/power.json` and emits `FMT-MILL-YEAR-OUT-1`. The sums are
`fconc_world::mill_hours`. Neither writes or sends anything.

- The file has the mill (`tons_per_hour`, `power_kw`, `start_usd`, `runs_now`), the silo (`holds_tons`, `in_it_tons`,
  `keep_tons`) and 1 to 168 hours (`starts`, `price_usd_per_mwh`, `drawn_tons`, `must_stand`). All numbers are strings,
  tons with at most one decimal and prices with at most two. `start_usd` and `must_stand` may be left out.
- `plan` costs the least of all patterns of whole hours that never overfill the silo and stand where they must. A ton
  short of `keep_tons` counts $20,000 for each hour, so the plan goes below it only where it has to. What is left at the
  end counts at the price that the needed share of the given hours does not exceed.
- `until_full` is the same mill without a look at the prices, and `saves_usd` the difference with the silo's content
  counted. `runs_empty_at` names the first hour in which the silo cannot give what is drawn.
- `mill year` begins on 2025-01-01 and has four ways, which meet the same breakdowns. `planned` knows the next day's
  prices from 13:00 on and takes later days to be like the mean of the 14 days before. The four numbers under `plans`
  were chosen on the days before 2025, and `told` uses only the days after.
- Refusals: 175 for a number that is not a string or not canonical, 172 for one that does not fit (exit 3). Everything
  else is a usage error (exit 2) that names the field; an unreadable file exits 5.
- `limitation` is always there. `mill hours` knows no charge for the highest load and plans one mill at a time.
  `mill year` tells wholesale prices of the energy and no plant's bill; its breakdowns and starts are assumed.
- `tests/mill_hours.rs` holds both to `crates/fconc-world/reference/mill_hours.py`, on the two examples, 40 random files
  and three mills over two years. `tools/twin/test_power_table.py` holds that program's plans to a trial of every
  pattern of hours.

## What a mill costs on a tariff (BD-143)

`mill bill --input PATH` reads `fconc.mill.bill.v1` and emits `FMT-MILL-BILL-OUT-1`, scope `Sim`. The sums are
`fconc_world::mill_bill`. It writes and sends nothing.

- The file has the mill (`power_kw`, 1 to 50,000; `busy_percent`, 20 to 95 in steps of 5; `start_usd`, 0 to 20,000;
  `stops_apart_hours`, 10 to 1,000; `stop_hours`, 1 to 24), the silo (`holds_days`, 1 to 7; `lacking_usd_per_hour`, 0 to
  100,000), one to four `periods` with their price and charge, a charge for any hour, the `hours` of each period, the
  `year` (2000 to 2100) and its `holidays`. All numbers are strings.
- Of the rows in `hours` the first that fits an hour decides. An hour without a row, a period without an hour and a
  holiday in another year are usage errors.
- `ways` has the mean of the year for three rules: `until_full`, `never_in_dearest` and `best`. No rule costs less than
  `best` that knows the tariff, the silo, whether the mill runs and which charges of the month are paid.
- `run_if_silo_holds` tells the contents of the silo with which `best` starts a standing mill at three days of each
  month, as ranges in hours of sales. It is not always one range from 0 on.
- Nothing is drawn at random, so an answer has no error of chance. Averages are rounded down to a thousandth of a cent
  in each hour.
- Refusals: 175 for a number that is not a string or not canonical, 172 for one that does not fit (exit 3). Everything
  else is a usage error (exit 2) that names the field; an unreadable file exits 5.
- `limitation` is always there: the plant's other load is taken as even, the breakdowns are the file's, and no bill has
  been held against the command.
- `tests/mill_bill.rs` holds it to `crates/fconc-world/reference/mill_bill.py` on four tariffs.
  `tools/twin/test_mill_bill.py` holds that program to a sum over every breakdown of short spans, and to drawn luck.

## Whether the stock lasts from today on (BD-144)

`kiln stock --input PATH` reads `fconc.kiln.stock.v1` and emits `FMT-KILN-STOCK-OUT-1`, scope `Sim`. The days are
`fconc_world::kiln_stock`; the table compiled in is that of `kiln year`. It writes and sends nothing.

- The file has `today` (2000-01-01 to 2099-12-31), the kiln or the 2 to 5 kilns, the mills and the sales as for
  `kiln year`, whether the kiln `now` `runs` or `stands` (`now_each` for several, null where that is not known), an
  `overhaul` by its `days` and its first day (`starts_each` for several kilns, null for one without), both stores with `holds_tons`
  and `has_tons`, and at most 60 rows of `clinker_bought`. `clinker_offered` has the `tons` of one more shipload without a
  day, 1 to 5,000,000, and may be left out. All numbers are strings.
- 365 days are played 1,000 times. A play's kiln goes on from a minute of its record in which it did the same as now,
  each such minute being equally likely. Its sales miss the plan as a region's did in two years that follow each other:
  the first for the rest of this calendar year, the second for the next.
- `plan` is the file as it is, `without_overhaul` the same without one. `starts` has an overhaul from each week on that
  ends within the days, and nothing if it is under way. All meet the same plays.
- `moves` is null for one kiln. For several it has such rows for each kiln, with the others' overhauls as planned, and
  `starts` is empty. Each kiln goes on from a minute of its own.
- `offered` is `plan` with the offered clinker as one more delivery, today and on every seventh day after: 53 rows.
  `saves_tons` is `plan.short_tons` less the row's. `nearly_as_good` names the days that save at least nine tenths of the
  most, and none if no day saves anything. It is null without `clinker_offered`.
- `one_plant` has all five once more: each play's sales also miss by two years in a row of one plant against its region
  (`plants` in the table). It is meant as the upper end, as the first answer is the lower one.
- `plan.stock` tells the stock at the end of each month: a tenth of the plays have less than `one_in_ten_tons`.
- Refusals: 175 for a number that is not a string or not canonical, 172 for one that does not fit (exit 3). Everything
  else is a usage error (exit 2) that names the field; an unreadable file exits 5.
- `limitation` is always there. The count of plays that ran short is not called a chance, and no plant has been held
  against the command.
- `tests/kiln_stock.rs` holds it to `crates/fconc-world/reference/kiln_stock.py` on the three examples and on two plants
  that were never tried. `tools/twin/test_kiln_stock.py` tries the misses of sales on years that they do not come from.

## The CO2 of a plant's kilns by EPA's rule (BD-035)

`kiln carbon --input PATH` reads `fconc.kiln.carbon.v1` and emits `FMT-KILN-CARBON-OUT-1`, scope `Sim`. The sums are
`fconc_world::kiln_carbon`; the table compiled in is `archive/twin/carbon.json`. It writes and sends nothing.

- The file has the `year` (2023 to 2026, the years for which the table's edition of 40 CFR 98 holds), the plant's
  `cement_short_tons` or none, and 1 to 10 kilns. A kiln has its clinker for each of the twelve months with total and
  uncalcined CaO and MgO, its dust that did not go back for each quarter or `[]`, 1 to 50 raw materials, and its fuels.
  It may have `rated_mmbtu_per_hour` and `measured_co2_t`, the year's CO2 by an instrument in its stack. All numbers
  are strings; what was not measured is left out or null.
- `kilns` has equation by equation what each kiln gave off. A fuel's `way` says what its CO2 was worked out from: its
  measured carbon, the heat of a bill, its measured heat, or the rule's heat. `still_wanted` says what 98.33(b) wants
  beyond that, and is null if nobody told the size of the kiln.
- `plant.co2_t` adds the measured CO2 where there is one and the worked-out CO2 elsewhere, always without the biogenic
  part. `assumed` has a row for each number that the rule lets a plant take unmeasured, and the tons of CO2 that one
  point of it would change.
- `among_plants` has EPA's quarters of the US plants that measured their stacks in 2019. `report` has the numbers of
  98.86(a) if every kiln is measured, otherwise those of 98.86(b).
- Sums are exact fractions. Each printed number is rounded once, a half away from zero.
- Refusals: 175 for a number that is not a string or not canonical, 172 for one that does not fit (exit 3). Everything
  else is a usage error (exit 2) that names the field; an unreadable file exits 5.
- `limitation` is always there: it is no report to EPA and no word on whether a plant meets a rule, no mass is turned
  into CO2-equivalents, and `co2_per_t_cement` is not the footprint of a product.
- `tests/kiln_carbon.rs` holds it to `crates/fconc-world/reference/kiln_carbon.py` on the two examples and on six plants
  that were never tried. `tools/twin/test_carbon_table.py` holds that program to sums by hand and the table to the rule.

## When a kiln should have its overhaul (BD-142)

`kiln year --input PATH` reads `fconc.kiln.year.v1` and emits `FMT-KILN-YEAR-OUT-1`, scope `Sim`. The days are
`fconc_world::kiln_year`; the table compiled in is `archive/twin/kiln_year.json`. It writes and sends nothing.

- The file has the kiln (`tons_per_day`, 1 to 20,000, or `tons_per_day_each`, a list of 2 to 5 such numbers;
  `runs_percent`, 50 to 99, may be left out), the overhaul (`days`, 1 to 120, for each kiln; `starts`, `MM-DD` of a year
  without a leap day, or `starts_each`, a date for each kiln; both may be left out), the clinker store and the
  cement silos (`holds_tons`, 1 to 5,000,000), the mills (`tons_per_day`, 1 to 50,000; `clinker_per_ton`, 0.3 to 1)
  and the sales: twelve `months`, or `like`, one of 18 regions, with `year_tons`. All numbers are strings.
- 200 years are played with each of 52 starts, a week apart, and with the start in the file. All starts meet the same
  years. Each year is played twice in a row and counted the second time.
- `best` is the start with the least cement short, then the least clinker not made, then the earliest in the year.
  `nearly_as_good` has the starts within half a percent of the year's sales. `stores` plays half, once, twice and
  three times the clinker store with `best` and with the file's start. `one_plant` does so with sales that also miss as
  the output of single plants missed their region's (`plants` in the table).
- `ways` is null for one kiln. For several it has the best weeks for their overhauls together, in turn, evenly spread and
  each for itself, and the file's dates. In all other answers they stand together. Each kiln stops from a place of its
  own in the record. `each at its best` is never worse than the other three, but it need not be the best of all pairs.
- Refusals: 175 for a number that is not a string or not canonical, 172 for one that does not fit (exit 3). Everything
  else is a usage error (exit 2) that names the field; an unreadable file exits 5.
- `limitation` is always there: the years are made up from one kiln's stops and from the sales of whole regions, and
  no plant has been held against the command.
- `tests/kiln_year.rs` holds it to `crates/fconc-world/reference/kiln_year.py`, on the four examples and on a plant
  that was never tried.

## The time of a long command (`--timeout-s`; P5A §30.6, BD-008)

`gym compare`, `gym day`, `mill bill`, `mill year`, `kiln stock` and `kiln year` take `--timeout-s SECONDS`, 1 to 86,400.

- Without it a command has the `default_timeout_s` of its row in `registries/verbs.toml`. The generator refuses a row
  whose text tells another number, or that does not list refusal 624.
- The seconds begin when the command does, and are looked at before each step of the calculation. When they are over the
  command ends with 624 (exit 3). `data` then holds the error alone: no part of an answer, and no count of the steps.
- With time enough, the answer is the same byte for byte as with any other number of seconds.
- `certify` passes the refusal on. `replay` gives the command a day, whatever its certificate says, because no answer in
  time is not another answer.
- The other commands refuse the option (exit 2). Their `default_timeout_s` is a plan that nothing enforces.
- A build for the browser has no clock. It stops nothing, and refuses the option (exit 2).

## What a whole kiln line burns (BD-134)

`kiln line --input PATH` reads `fconc.kiln.line.v1` and emits `FMT-KILN-LINE-OUT-1`. The sums are
`fconc_world::kiln_line`; the table compiled in is `archive/twin/kiln_line.json`.

- Inputs: `heat_basis` `Net`; `like`, a line of the table, and `line`, settings that go before it, each setting whole;
  `changes`, at most 40, each from the line itself. Without `like` every setting has to be given. The answer shows the
  settings that were used.
- Limits: 2 to 8 stages, cyclones 40 to 100%, calciner 700 to 1100 °C, kiln gas 700 to 1400 °C, burning 1200 to 1500
  °C, clinker behind the cooler 20 to 700 °C, oxygen at most 15%, cooling air 500 to 6000 kg, a fuel's parts 97 to
  103% in sum and its heat 5 to 125 GJ/t, the meal's oxides and loss 90 to 102%.
- A change keeps the exchange of the line's cooler, unless it gives `clinker_out_c`.
- `heat_in_mj` and `heat_out_mj` add up to the same but for rounding. `clinker_making` is worked out from the heats of
  formation and not as a remainder.
- Refusals: 183 for another heat basis or a fuel without `gj_per_t`, 175 for a number that is not canonical, 172 for
  an answer that does not fit. A line that could not run (no hot air left for a burner, more air than the cooler
  blows, a top stage below 100 °C, a meal that makes no clinker) is a usage error (exit 2) that says why, and names
  the change.
- It claims no plant's fuel. `checks` tells how far it was from four lines, part by part.
- `tests/kiln_line.rs` holds the command to `fixtures/twin/kiln_line_answers.json`, which `tools/twin/kiln_line.py
  --write` works out.

## Which federal rules bind a plant (BD-131)

`reg binding` answers from `archive/twin/rules.json`, compiled in, and emits `FMT-REG-BINDING-OUT-1`. It opens no file
and asks no server. `tools/twin/rules_table.py` builds the table from `registries/regulatory_status.toml`.

- Inputs: `--site` (an MSHA id from `twin plants`, or `ready-mix`), `--valid` and `--record`; for a kiln also
  `--kiln-begun`, `--kiln-modified` and `--burns-waste`; `--rule` for one rule with all its documents.
- `FCONC-REF-126` (exit 2) refuses a question without both days. An unknown site or rule, a day before 1997-07-01, a
  `--record` after the last look at the documents, a kiln's day after `--valid`, and a kiln's option for a site that
  has none are usage errors (exit 2).
- `fconc_core::status` decides what binds by its dates. This crate decides whom a rule means: by the kiln's age and
  changes, by the waste that it burns, and by which of two limits on dust counts.
- Nothing is told from a document younger than `--record`. A fact that is missing makes `binds` Indeterminate and is
  named in `needs`; it never becomes a No. A proposal stands in `watch` and changes no `binds`. A pause of enforcement
  changes `enforcement` alone.
- Each rule carries its documents: the words, the address and the SHA-256 of the text as it was read.
- No answer says that a plant complies: every envelope's `epistemic.no_claim` rules that out. Permits, state rules, the
  limits for kilns that burn waste and the duties to monitor are not in it, and `limitation` says so.
- `tests/reg_binding.rs` holds the command to the answers in `fixtures/twin/rules_answers.json`, which `rules_table.py
  --write` works out from the dates alone, without `status`.

## How far a rule has got, and what binds because of it (BD-035)

`reg status --valid D --record D [--instrument ID] [--if-final DOCUMENT --from D]` emits `FMT-REG-STATUS-OUT-1`, scope
`FederalRules`. It reads twelve federal rules, laws and standards from `archive/twin/status.json`, compiled in, which
`tools/twin/status_table.py` builds from `registries/regulatory_instruments.toml`. `fconc_core::instrument` works out the
answer.

- `status` has the stage, the day on which it began, the day from which that could be known, its document, and
  `modifiers`: what moved a day or an edition and left the stage as it was.
- Each duty has a `binding`: `binds` with its reason, the paths with their conditions, what would have to be known,
  whether the agency enforces it, what is pending (`watch`), and the next day on which `binds` changes.
- Nothing pending changes `binds`. `--if-final` takes one pending document for final from a day after `--record`: the
  conditions that it would end are ended. The conditions that it would only word anew stay as they are, and `supposed`
  says so. Such an answer has class `ModelledUncalibrated` and origin `CounterfactualInference`.
- `source` holds the words and the document with its address and SHA-256. It is null for a change that no stored document
  tells.
- Refusals: 126 for one day without the other (exit 2). An unknown instrument, a document that was not pending, and days
  out of range are usage errors (exit 2).
- It does not say whether anybody complies, and it knows no state's rules, no permit and no contract.
- `tests/reg_status.rs` holds the command to the answers that `tools/twin/status_table.py` works out by itself on 34
  days, four of them suppositions. The gates `check-instruments` and `check-pending` hold the plan's cases.

## Which safety agency a workplace is under (BD-035)

`reg jurisdiction --facts PATH` reads `fconc.reg.jurisdiction.v1` and emits `FMT-REG-JURISDICTION-OUT-1`, scope `Sim`.
`fconc_core::jurisdiction` reads the agreement of March 29, 1979 between MSHA and OSHA. Its words come from
`archive/twin/agreement.json`, compiled in, which `tools/twin/agreement_table.py` copies from the stored page.

- The file has 1 to 200 `places`, each with a `name`, an `activity`, `on_mine_property` (true, false or null), for a
  concrete plant the side of its stockpile (`work`), and perhaps the agency that somebody names (`agency_named`).
- Each place gets MSHA, OSHA or Indeterminate, with the clause and its words. A missing fact is named in `needs`. Where
  the agreement does not say, `basis` is paragraph B.8, on who settles it.
- `--valid` and `--record`, given together, add the federal limits on silica dust under each agency that has a place in
  the file. They are the same rows as in `reg binding`.
- Refusals: 150 for an owner, an operator, a controller, a company or an industry code, 151 for an agency named without
  the facts that decide, 175 for a file that is not canonical JSON (exit 3); 126 for one day without the other (exit 2).
  Everything else is a usage error (exit 2); an unreadable file exits 5.
- It is a reading of the agreement and no agency's decision. `limitation` says so, and names the states' own programs and
  the rule for construction.
- `crates/fconc-core/tests/jurisdiction.rs` holds the reading to a second one for all 63 combinations of facts, and
  `tests/reg_jurisdiction.rs` holds the limits to `reg binding`.

## Units, bases and the ways between them (BD-032, BD-056)

`units convert`, `units explain` and `units bridges` reach `fconc_core::units`, which only libraries and gates had used.
They open no file but the one that `--input` names, and compute nothing in floating point.

- An amount is given as `--value` and `--from`, or as a file in `FMT-QTY-1`. The plan's commands take a claim; there is
  no store of claims to name one from yet.
- A unit is one of the library's sixteen, or one per another. `ton:short` and `ton:metric` are other names of `st` and
  `t`. A ton that does not say which refuses `FCONC-REF-162`, an unknown unit or bridge `FCONC-REF-163`, and two sides
  that measure different things `FCONC-REF-160`.
- A mass changes its moisture state, or becomes a volume, only through a bridge of the library and a number that the
  caller gives. Such an answer needs the material, the state and the support, because `FMT-QTY-1` has no incomplete
  basis. Shares of water say of which mass they are (`dry:`, `wet:`) and lie between 0 and 1. A unit weight is above 0
  and at most 1,000 lb/ft³, which catches one in kg/m³. CO₂ and water have no moisture state, and CO₂ becomes no
  volume, because `FMT-QTY-1` could not hold its origin. Each of these is a usage error.
- `--bridge` names the bridge that the caller expects. One that is shut refuses `FCONC-REF-161`, and one that is not on
  the way is a usage error.
- `result` is exact. After a change of basis it is the landed amount, in whole quanta, and every rounding has a receipt
  (`FMT-QUANT-1`). `decimal` has all decimals if there are at most twelve, else seven digits that count.
- `adds_up` in `units explain` is what the library answers when the amount is added to one on the same basis.
- `tests/units.rs` holds the commands to numbers worked out with Python's `fractions`, among them the plan's KA-CON-23
  and KA-CON-24.
- They do not say that an amount is right. `limitation` says so and is always there.

## What average a mix should aim at (BD-138)

`quality target` answers from `archive/twin/strength.json`, compiled in, and emits `FMT-QUALITY-TARGET-OUT-1`. It
opens no file. `tools/twin/strength_table.py` builds the table from the tests in `archive/twin/strength/tests.csv`.

- Without options it shows the tests behind it, and the envelope says `Derived` from `ObservedPublic`. With options it
  answers about one mix, and the envelope says `CounterfactualInference`.
- `--fc-psi`, `--sd-psi` and `--tests` are required together and whole. `--mean-psi` is at least the specified
  strength. `--record-months` (1 to 60 months, one for each test if they are uneven) and `--job-month` need each
  other. `--low-test-usd` takes at most eight whole prices and needs `--usd-per-100-psi` (at most two decimals) and
  `--yd3-per-test`; `--low-average-usd` is 0 if left out. Anything else is a usage error (exit 2).
- `FCONC-REF-190` (exit 3) refuses records of fewer than 15 tests, and deviations and changes between the months of
  the record and that of the job outside of `tested`. `fconc-core` owns the code. A record counts as the 15, 20, 25 or
  30 tests that it reaches.
- `rule` is `required_average_strength` of `fconc-core`, the arithmetic of `quality fcr`, rounded up to a whole psi.
- Margins are counted in spreads: the square root of the squares of the deviation and of `added_psi`, cut to a tenth
  of a psi. With months an aim is first multiplied by what the job's month is worth over the mean of the record's
  months (`by_month`), and the lists for known months are read.
- Shares are read on straight lines between the table's margins, a tenth of a spread apart from −2 to 5, in whole
  numbers. Below the first margin the first share holds, and past the last they are 0. Rounded half up: tests and
  averages to a hundredth of a percent, jobs to a percent.
- `one_in_100` is the least whole psi that meets both margins of `needs`, or of `needs_in_known_months`, and never
  less than `rule`. Those margins are rounded up.
- `least_cost` looks at the rule's aim and the 400 aims above it, 10 psi apart, and takes the lowest of equals;
  `at_most` says that it is the last of them.
- It is no design strength, no acceptance and no advice on a price. `limitation` says what the shares are and is
  always there.
- `tests/quality_target.rs` holds the command to the answers in `fixtures/twin/strength_answers.json`, which
  `strength_table.py --write` works out in another language from the same table, and the rule's aim to `quality fcr`.


## What an early break says about the 28-day test (BD-139)

`quality early` answers from `archive/twin/early.json`, compiled in, and emits `FMT-QUALITY-EARLY-OUT-1`. It opens no
file. `tools/twin/early_table.py` builds the table from the tests in `archive/twin/strength/tests.csv`.

- Without options it shows the samples behind it, and the envelope says `Derived` from `ObservedPublic`. With options
  it answers about one break, and the envelope says `CounterfactualInference`.
- `--age-days`, `--psi`, `--made-month` and `--fc-psi` are required together and whole. `--pairs` takes 1 to 30 pairs
  as MONTH:EARLY:LATE, broken at the same age. Anything else is a usage error (exit 2), and so is an age of 28 days or
  more.
- `FCONC-REF-190` (exit 3) refuses ages of 15 to 27 days, concretes specified above 5,000 psi, breaks weaker or
  stronger than all samples of that age (`least_psi`, `most_psi` in `by_age`), and pairs by which nothing would be
  gained. `fconc-core` owns the code.
- The gain is the level times the month's factor times ln(28 / age), from the table's four decimals, in whole numbers.
  With n pairs the level is (n · own + 4 · lists) / (n + 4), where `own` is the sum of their gains over the sum of
  their factors times the logarithm.
- Shares are read on straight lines between the steps of `misses`, 50 psi apart for each unit of the root of ln(28 /
  age). Before the first step the first share holds, after the last the last. Rounded half up: psi to whole ones,
  percent to tenths. `early_break_needed` is rounded up, and null where it would be weaker than all samples of that
  age.
- `weak_breaks` stands beside a break after six days or more that is below eight tenths of `--fc-psi`: how many such
  samples the forecasts had, how many low tests their chances add up to, and how many came. Else it is null.
- `aci_209_psi` is t / (4 + 0.85 t) at 28 days over the same at the age of the break.
- It is a forecast and no acceptance test, and it gives no reason for a weak break. `limitation` says so and is always
  there.
- `tests/quality_early.rs` holds the command to the answers in `fixtures/twin/early_answers.json`, which
  `early_table.py --write` works out in another language from the same table.

## When concrete sets on a cold or hot day (BD-137)

`mix setting` answers from `archive/twin/setting.json`, compiled in, and emits `FMT-MIX-SETTING-OUT-1`. It opens no
file. `tools/twin/setting_table.py` builds the table from the files in `archive/twin/setting/`.

- Without options it shows the rule and its checks, and the envelope says `Derived` from `ObservedPublic`. With
  `--lab` it answers about one mix, and the envelope says `CounterfactualInference`.
- `--lab` holds the hours to the initial and to the final set, with at most two decimals, the second above the first.
  `--lab-f` is 73 if left out. `--concrete-f` and `--hourly-f` exclude each other, take whole °F, and may both be left
  out: then only `by_temperature` is told. Anything else is a usage error (exit 2).
- `FCONC-REF-190` (exit 3) refuses temperatures and laboratory times outside of `tested`. `fconc-core` owns the code.
- An hour at a temperature counts by a table of millionths, one for each °F and rule. The hours are made up in whole
  numbers (`i128`), and the last temperature holds on. Times are rounded to a tenth of an hour.
- `earliest` and `latest` are the times at which 1/1.5 and 1.5 times the hours are made up (`range_percent`).
- `between_hours` is the difference of the two rounded times in `expected`. Its `shortest` and `longest` are 40% and
  150% of that (`between_shortest_percent`, `between_longest_percent`), rounded half up. It has no range from
  `earliest` and `latest`, because the time between the sets is told worse than either.
- It is no release of forms and says nothing about strength. `limitation` says so and is always there.
- `tests/mix_setting.rs` holds the command to the answers in `fixtures/twin/setting_answers.json`, which
  `setting_table.py --write` works out in another language from the same table.

## How long cold concrete needs for a strength (BD-129)

`mix wait` answers from `archive/twin/ripe.json`, compiled in, and emits `FMT-MIX-WAIT-OUT-1`. It opens no file.
`tools/twin/ripe_table.py` builds the table from the strengths in `archive/twin/ripe/tests.csv`.

- Without options it lists the mixes behind the rule, and the envelope says `Derived` from `ObservedPublic`. With
  options it answers about one pour, and the envelope says `CounterfactualInference`: nobody has tested that concrete.
- `--lab` and `--need-psi` are required, and one of `--concrete-f` and `--daily-f`. Ages have at most two decimals, and
  temperatures and strengths are whole. Anything else is a usage error (exit 2).
- `FCONC-REF-190` (exit 3) refuses temperatures, laboratory ages, gaps between them and strengths outside of `tested`,
  one strength alone, tests that do not enclose 28 days, a strength that the laboratory never reached, and more than
  90% of the strength at 28 days for concrete that ever has 80 °F or more. `fconc-core` owns the code.
- `expected` is always an age. `low_end` is null where that age lies beyond the laboratory's last test or above the
  limit for warm concrete. `at_most` marks an age by which the strength is there, though it may have been there sooner.
- The answer is worked out in whole numbers (`i128`), hour by hour. The logarithm is a series of eleven terms.
- It is no release of forms and no `MaturityCalibration`. `limitation` says so and is always there.
- `tests/mix_wait.rs` holds the command to the answers in `fixtures/twin/ripe_answers.json`, which
  `ripe_table.py --write` works out in another language from the same table.

## How deep the sea's salt gets into concrete (BD-135)

`mix salt` answers from `archive/twin/salt.json`, compiled in, and emits `FMT-MIX-SALT-OUT-1`. It opens no file.
`tools/twin/salt_table.py` builds the table from the files in `archive/twin/salt/`.

- Without options it lists the concretes behind the rule, and the envelope says `Derived` from `ObservedPublic`. With
  options it answers about one or two mixes, and the envelope says `CounterfactualInference`.
- `--exposure`, `--cement`, `--water` and `--level` are required. Weights are whole pounds in a cubic yard; `--level`
  and `--cover-in` have at most two decimals. `--ash-class` goes with ash. A new mix that is the same as the first is a
  usage error, like anything else that it does not know (exit 2).
- `FCONC-REF-190` (exit 3) refuses `deck` and `sea-air`, Class C ash, and weights, water ratios, shares, levels and
  covers outside of `tested`, which has the water ratios of each kind of mix apart. Slag together with ash or silica
  fume was never measured. `fconc-core` owns the code.
- Depths come at 2, 5, 10, 15 and 20 years, and covers are looked for between 24 and 240 months. Null is a depth of more
  than `deepest_in`, or a cover that is not reached in 20 years. `at_most` marks a cover that the level had reached by
  the second year.
- `new_over_old` is one number for all ages and levels, because the rule gives every mix the same clock and the same
  chloride at the surface.
- The answer is worked out in whole numbers (`i128`). The coefficient holds from the first day to the age asked for; it
  is never carried on to a later one.
- It is no service life, no qualification and no word on rust. `limitation` says so and is always there.
- `tests/mix_salt.rs` holds the command to the answers in `fixtures/twin/salt_answers.json`, which `salt_table.py
  --write` works out in another language from the same table.

## Which coal plants stop, and what ash is left (BD-128)

`twin closings [--near FIPS [--within-km N]] [--late N]` answers from `archive/twin/closings.json`, compiled in, and
emits `FMT-TWIN-CLOSINGS-OUT-1`. It opens no file. The counties come from the tables of `twin route` and `twin haul`.
`tools/twin/closings_table.py` builds the table from `archive/twin/extract-closings/`.

- `scope` is `PlansNotForecast` and the envelope says `CounterfactualInference`: it tells what is left if the listed
  closings come true and nothing else changes. `record` and `limitation` stand in every answer.
- `left` has two readings, side by side: closings in EPA's newest list, and also those that only its list of June 2024
  had. The command does not say which is nearer.
- A unit that burned coal in 2026 past its date stays in the count in every year. One that burned none is out of it,
  and `stops` tells whether it was `due` or is `idle`.
- With `--near`, `plants` and `other_plants` list everything within the distance, the nearest first. Without it
  `plants` holds only plants with a unit in doubt, and `other_plants` is null.
- An unknown county, `--within-km` without `--near`, or a number out of range is a usage error (exit 2). A county with
  no seller in reach is an answer: amounts of 0.0 and no percentage.
- All sums are in whole numbers. `tests/twin_closings.rs` holds the command to `fixtures/twin/closings_answers.json`,
  which the Python program works out from the same table.

## Places where concrete is mixed (BD-114)

`twin readymix [--state XX | --county FIPS]` shows `archive/twin/readymix.json`, compiled in, and emits
`FMT-TWIN-READYMIX-OUT-1`. It reads no file and estimates nothing. `tools/twin/readymix_table.py` builds the table from
the lines of EPA's registry that have a ready-mix code, and `xtask check-twin-rmx` (GATE-TWIN-RMX-01) rebuilds it.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us` and is never decision grade.
- Without an option, `places` is null and `states` has a row for each of the 50 states, DC and PR. With one, `places`
  lists that state's or county's places and `states` holds the state's row. `columns` names the cells of a place.
- A county without a place is an empty list and exit 0. A code that begins like no state's counties is a usage error.
- No answer adds the places up to a number of US plants (FCONC-REF-820). `checks` sets the list against Census's
  counts and OSHA's reports, and `limitation` says that it has gaps and closed plants.
- An unknown state, a state that is not two capital letters, a county code that is not five digits, both options at
  once, and any other argument are usage errors (exit 2).

## The table of air records (BD-106)

`twin air [--state XX | --id MSHA_ID]` shows `archive/twin/air.json`, compiled in, and emits `FMT-TWIN-AIR-OUT-1`. It
reads no file and estimates nothing. `tools/twin/air_table.py` builds the table from the lines of EPA's ICIS-Air file
that belong to a plant of `archive/twin/plants.json`, and `xtask check-snap` (GATE-SNAP-01, in part) rebuilds it.

- The envelope says `ObservedPublic`, dates the answer by `last_evidence_us` and is never decision grade.
- `nation` is always shown. Without `--id`, `plants` holds a short row for each plant and `rules` is null. With it,
  `plants` holds the one whole record and `rules` names the federal rules it is under.
- Every row of a list ends with its line in EPA's file. Null is a cell that EPA leaves empty, never 0.
- `linked_by` tells a link by EPA's registry id from one made by hand.
- An unknown id, a state that is not two capital letters, both options at once, and any other argument are usage
  errors (exit 2).
- `limitation` states that an entry is what an agency recorded, not a court's finding, and is no ranking of plants.

## Exact twin feasible-set bounds (BD-063/BD-072 bounded slice)

`twin bounds --input PATH` reads a regular UTF-8 file of at most 4 MiB under `fconc.twin.bounds.v1` and emits
`FMT-TWIN-BOUNDS-OUT-1`. It is a read-only supplied-Sim audit. `basis` declares `quantity: PeriodOutput`, `product:
Clinker|Cement`, `unit: MetricTonne`, one nonempty half-open i64 microsecond interval (`period_start_us`,
`period_end_us`), and a named `population`. Asset `upper` values bound output in that same period; a nameplate rate
cannot silently serve as period output. Every asset, disclosure and functional has a unique nonempty `id`. Coefficient
vectors follow asset order.

Inputs are `assets: [{id, upper}]`, `disclosures: [{id, coefficients, value, noise_variance, provenance_cluster,
scope_evidence}]`, `functionals: [{id, coefficients}]`, and an explicit `max_pivots_per_endpoint`. Exact quantities
are decimal strings or reduced numerator/positive-denominator objects; integer counts and clocks are canonical decimal
strings. Duplicate JSON keys refuse 175. Unknown fields refuse usage. The parser requires the common basis and each
disclosure's supplied scope-evidence reference; it does not authenticate them or construct a real ScopeCompatProof.

The core permits 1–32 assets, at most 128 supplied disclosures and 128 resulting inequalities. This command permits
1–32 requested functionals, at most 4096 pivots per endpoint and at most 16384 requested pivots across the request.
Equal provenance clusters fit once. Conflicting coefficients, values or noise variances in one cluster, negative upper
bounds/noise, shape/size errors and excessive budgets refuse 455. Incompatible product or quantity basis uses 166,
unsupported ton basis 162, invalid time support 171 and exact overflow 172.

With `quantity: Capacity` the basis is `{quantity, measure, population}`, and `fconc_core::capest` takes every figure
to that measure (GATE-TWIN-CAPM-01). Each asset and disclosure then needs the `year` of its figure and may name its
own `measure`. A total over a period becomes a rate by `total x 8760 / (hours per year x days / 365)` per year, if the
figure and the basis state the same operating hours; a noise variance is converted twice. Any other difference
refuses: product or kind 166, ton 162, period, operating hours or scope 171. `capacity_years` holds the first and the
last year of the figures and is null for period output, where `year` and `measure` are unknown fields. The
constraints, bounds and proofs are in the basis's units. `capest::identify` is not used: it refuses contradictory
figures, where this command proves the contradiction.

Every result preserves the original input digest, supplied basis and disclosure references, normalized constraint rows
and their provenance. `CertifiedBounds` contains exact feasible-set endpoints and two original-row optimal
certificates; the maximum certificate minimizes the **negative** functional. `InfeasibleCertified` contains Farkas
multipliers and row refusal 454, with a null interval and null data-identifiability. This is a completed audit (exit
0); callers must inspect the result state rather than interpret exit 0 as feasibility. `Incomplete` carries row
refusal 451, any verified endpoint/incumbent/dual-bound progress, and either `VerifiedFeasible` or `NotEstablished`.
Its interval and identifiability remain null, and any incomplete query makes the envelope degraded (exit 4). No bound
is invented when the pivot allowance is exhausted.

Positive-noise observations contribute to operator rank but do not impose exact equalities. A functional may be
statistically identified by its likelihood while its physical feasible-set interval is wide; no bare measured point is
emitted. `posterior_contraction` is null and `empirical_calibration` is `NotAssessed`. No prior enters the bounds.
EnSRF inference, observed source authentication, cross-source reconciliation, calibration, real-asset qualification
and operational authority are not established. The complete response remains Synthetic/Assumed and non-decision-grade.
