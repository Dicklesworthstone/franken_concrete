# FrankenConcrete

FrankenConcrete is a design for two things built on one typed ledger:

1. **A simulation of the US cement and concrete industry.** It is built bottom-up and is honest about its evidence.
   It includes a national network twin of every clinker and grinding plant and major terminal, with each one's
   delivered-cost distance to its markets.
2. **A gym** in which AI agents run those assets and companies. Their performance is measured in a way they cannot
   game.

The assets in scope are quarries that feed kilns, kiln lines and finish mills, silos and terminals, barge, rail and
mixer-truck fleets, ready-mix, precast and products plants, the quote book, and the balance sheet. The decisions run
on every clock:

| Decision | Clock |
|---|---|
| Dispatch and release of a load | minutes |
| Mix design (f′cr, cementitious content, SCM share) | decided weekly, resolved at 28 days |
| Raw mix, fuels, refractory and outages | a campaign, over months |
| Quotes and price books | a contract, over quarters |
| Fleet, siting and closures | a network, over years |
| Kiln lines, M&A and decarbonization | a franchise, over decades |

The website, <https://franken-concrete.com>, runs the real `fconc` command line in your browser.

> **Status: usable for simulation and study, and before its first milestone (M0).** What runs today:
>
> - **The twin.** Real plants, terminals, markets, stocks, weather, prices and permits, each with its public source,
>   what a change in demand or a stopped kiln would have done, and what it costs to bring cement to any county.
> - **The gym's first loop.** Ready-mix days with real loads, traffic and weather, played by three dispatchers of our own
>   or by your program, against a ceiling on what anyone could earn. It is a toy: a good score proves no skill in a real
>   yard.
> - **Forecasts on the record.** Public monthly figures are forecast before they appear, with timestamps from outside,
>   and scored once they do.
> - **Calculators.** Strength, mixes, raw meal, loads, drivers' hours and the cost of late trucks, in exact numbers.
>
> A journal keeps records through crashes, and a saved answer can be certified and run again.
>
> What is missing: gym days scored by a sealer under another user account, a check of M0 by someone independent, and a
> second disk for the archive. The physics of kilns and columns runs on FrankenSim in a program of its own, and
> `fconc twin heat` shows four solved cases, not one of yours. Nothing here connects to a real plant. By the plan's own
> seven conditions (§0.5) no part counts as "Implemented".
> `fconc doctor` says what your copy can do; it exits 4 while anything is missing.

## Find what you need

Each line leads to a section with commands that you can copy. `fconc robot-docs guide` lists every command.

**Begin.** For everybody:

| To | Command |
|---|---|
| [Build the program and find a command](#build-it-and-look-around) | `robot-docs` |
| [Convert units without a silent guess](#convert-units-and-wet-mass-to-dry) | `units convert` |
| [Give a long calculation more time](#give-a-long-command-its-time) | `--timeout-s` |

**Concrete.** If you design, place or test it:

| To | Command |
|---|---|
| [Find the cheapest mix within its limits](#optimize-concrete-proportions-and-verify-saved-recipes) | `mix solve` |
| [Work out the required average strength and judge test results](#run-the-quality-calculators) | `quality fcr` |
| [See what tests did after such a margin on real jobs](#choose-how-strong-a-mix-should-be-on-average) | `quality target` |
| [Know the strength after a change of the mix](#tell-how-strong-a-changed-mix-gets) | `mix change` |
| [Read a 28-day strength from a 7-day break](#read-an-early-break) | `quality early` |
| [Know when it sets](#tell-when-concrete-sets-on-a-cold-or-hot-day) | `mix setting` |
| [Know when cold concrete is strong enough](#tell-how-long-cold-concrete-needs) | `mix wait` |
| [Check whether a maturity curve fits a curing history](#evaluate-a-supplied-curing-history) | `maturity applicability` |
| [Know how hot a thick pour gets inside](#tell-how-hot-a-thick-pour-gets) | `twin pour` |
| [Know how deep the salt of the sea gets](#tell-how-deep-the-seas-salt-gets) | `mix salt` |
| [Check which approvals cover a pour](#check-which-approvals-cover-a-pour) | `quality approvals` |
| [Judge cores after a low test](#investigate-low-strength-results-and-assess-in-place-cores) | `quality cores` |
| [Go through a whole low-strength investigation](#replay-a-complete-low-strength-investigation) | `quality investigate` |
| [Follow tests that come in after the season](#follow-quality-results-after-the-sampling-season) | `quality season` |
| [Compare the margins of two mixes](#compare-documented-margins-on-the-same-acceptance-scope) | `mix compare` |
| [Find the average that keeps to a chosen risk](#compare-acceptance-risk-with-the-full-supplied-dependence) | `mix match-risk` |

**Ready-mix plants and trucks.** If you run them:

| To | Command |
|---|---|
| [Play tomorrow with your plants, trucks and orders](#try-out-a-dispatch-day-of-your-own) | `gym day` |
| [Choose the size of a fleet](#find-how-many-trucks-are-worth-having) | `gym fleet` |
| [Write the delivery ticket of every load](#get-every-loads-delivery-ticket) | `load tickets` |
| [Hold invoices against tickets](#check-the-invoices-against-the-tickets) | `recon run` |
| [Know what each load, order and customer leaves over](#see-what-a-load-leaves-over) | `recon margin` |
| [Check batch weights against the truck scale and the silo](#reconcile-measured-batch-yield) | `yield audit` |
| [Find out why cement goes missing](#find-out-where-a-plants-cement-goes) | `yield causes` |
| [Check a load against its discharge limit](#check-a-simulated-load-ticket) | `load check` |
| [Check axle and gross weights](#audit-every-supplied-load-limit) | `load limits` |
| [Check water that was added after batching](#replay-load-water-adjustments-and-physical-observations) | `load adjust` |
| [Hold trucks and pumps without promising one twice](#reserve-dispatch-capacity-in-simulation) | `dispatch reservations` |
| [Schedule whole pours](#schedule-complete-pours) | `dispatch plan` |
| [Run a schedule through a day](#execute-a-supplied-dispatch-day) | `dispatch simulate` |
| [Schedule within weight limits](#schedule-with-measured-load-limits) | `dispatch plan` |
| [Run a day with queues and breakdowns](#execute-dispatch-events-with-queues-and-disruptions) | `dispatch simulate` |
| [Hold tickets against the day that was run](#check-discharge-tickets-against-actual-simulated-execution) | `dispatch simulate` |
| [Hold weights against the day that was run](#check-measured-loads-at-actual-simulated-release) | `dispatch simulate` |
| [Hold drivers' hours against the day that was run](#recheck-driver-hours-against-actual-execution) | `dispatch simulate` |
| [Tell what late loads cost](#connect-dispatch-outcomes-to-economic-exposures) | `dispatch economics` |
| [Plan again after a breakdown](#replan-dispatch-through-disruptions-and-partial-pour-recovery) | `dispatch replan` |
| [Keep weight checks through new plans](#keep-load-qualification-through-rolling-revisions) | `dispatch replan` |
| [Follow returned concrete](#track-returned-concrete-through-delivery-reuse-and-cleanup) | `load returns` |
| [Keep trucks that still hold concrete out of a new plan](#keep-occupied-return-trucks-out-of-new-dispatch) | `dispatch plan` |
| [Check drivers' hours](#audit-driver-hours-from-complete-supplied-histories) | `driver clocks` |
| [Give each route a driver](#staff-complete-route-schedules-with-jointly-checked-drivers) | `dispatch plan` |
| [Keep drivers and returned loads through new plans](#keep-staffed-dispatch-and-returned-custody-continuous-across-revisions) | `dispatch replan` |
| [Decide between a paid reservation and a firm job](#compare-a-paid-reservation-with-a-firm-job) | `market reserve` |

**Cement plants.** If you run a kiln, a mill or a silo:

| To | Command |
|---|---|
| [Find the cheapest raw meal](#find-a-least-cost-dry-raw-meal-blend) | `rawmix solve` |
| [Find the raw meal for a clinker, with the ash of the fuel](#find-the-raw-mix-for-a-wanted-clinker) | `rawmix clinker` |
| [Work out what limestone gives up in the kiln](#calculate-kiln-reactions-and-batch-water) | `kiln calcine` |
| [See what a fuel's ash does to the clinker](#tell-what-a-fuels-ash-does-to-the-clinker) | `kiln ash` |
| [Work out the fuel of a whole kiln line](#work-out-what-a-kiln-line-burns) | `kiln line` |
| [Choose the weeks of the overhaul](#choose-when-the-kiln-has-its-overhaul) | `kiln year` |
| [See whether the stock lasts](#see-whether-the-stock-lasts-from-today-on) | `kiln stock` |
| [Work out the CO2 of the kilns](#work-out-the-co2-of-a-plants-kilns) | `kiln carbon` |
| [Grind when power is cheap](#choose-the-hours-for-grinding) | `mill hours` |
| [Avoid the charge for the month's highest load](#avoid-the-charge-for-the-highest-load) | `mill bill` |
| [See which federal rules bind a plant](#see-which-federal-rules-bind-a-plant) | `reg binding` |
| [Follow a rule from proposal to repeal](#follow-a-rule-from-proposal-to-repeal) | `reg status` |
| [Tell which safety agency a workplace is under](#tell-which-safety-agency-a-workplace-is-under) | `reg jurisdiction` |
| [See what inspectors found](#see-what-inspectors-found-at-a-cement-plant) | `twin air` |
| [See how real kilns stop and start](#see-how-a-kiln-really-stops-and-starts) | `twin stops` |
| [See how far physics is off for real kilns and columns](#compare-a-real-kiln-and-real-columns-with-physics) | `twin heat` |

**Cement in the United States.** If you study the industry:

| To | Command |
|---|---|
| [Find every cement plant](#list-the-real-us-cement-plants) | `twin plants` |
| [See who owned it when](#see-who-owned-a-cement-plant-and-when) | `twin owners` |
| [Find the terminals](#list-the-real-us-cement-terminals) | `twin terminals` |
| [See docks, silos and cement ships](#see-where-cement-comes-ashore) | `twin docks` |
| [See where concrete is mixed](#see-where-concrete-is-mixed) | `twin readymix` |
| [See who ships to whom](#see-where-cement-goes-and-where-it-comes-from) | `twin market` |
| [Play two years of the country, month by month](#run-the-countrys-cement-month-by-month) | `twin run` |
| [See the least that cement must travel](#see-how-far-cement-must-travel) | `twin haul` |
| [Change the demand or stop a kiln](#ask-what-a-change-would-have-done-to-us-cement) | `twin shock` |
| [See what went by rail](#see-what-cement-went-by-rail) | `twin rail` |
| [Work out what it costs to bring cement to a county](#see-what-it-costs-to-bring-cement-somewhere) | `twin route` |
| [See who gives way when demand changes](#see-who-gives-way-when-demand-changes) | `twin swing` |
| [See how much lies in stock](#see-how-much-cement-lies-in-stock) | `twin stock` |
| [Follow prices, construction and Canada](#follow-prices-construction-and-canada) | `twin trends` |
| [See what cement sold for](#see-what-cement-sold-for) | `twin price` |
| [See what cement and concrete cost to make](#see-what-cement-and-concrete-cost-to-make) | `twin cost` |
| [See what concrete costs in place](#see-what-concrete-costs-in-place) | `twin bids` |
| [See what the kilns burned](#see-what-the-kilns-burned) | `twin energy` |
| [See where each power plant's ash went](#see-where-each-power-plants-fly-ash-went) | `twin ash` |
| [See how long that ash may last](#see-how-long-the-ash-near-you-may-last) | `twin closings` |
| [Look up the weather at a plant](#look-up-the-weather-a-plant-really-had) | `twin weather` |
| [See what a sum tells about each plant's part of it](#bound-supplied-plant-output-without-inventing-identified-measurements) | `twin bounds` |

**The gym.** If you write a dispatcher or an AI agent:

| To | Command |
|---|---|
| [Dispatch a day with your own program](#dispatch-a-simulated-ready-mix-day) | `gym play` |
| [Drive on the roads of a real county](#dispatch-on-a-real-map) | `gym play` |
| [Let the sites test the slump](#let-the-sites-test-the-concrete) | `gym play` |
| [Take orders as large as in the United States](#give-the-day-us-sized-orders) | `gym play` |
| [Let sites be late](#let-sites-be-late) | `gym play` |
| [Make slow thinking cost time](#let-thinking-take-time) | `gym compare` |

**Forecasts.** If you want to see or beat one:

| To | Command |
|---|---|
| [See what is forecast](#inspect-the-public-forecast-lanes) | `forecast lanes` |
| [See the scores so far](#see-how-the-forecasts-did) | `forecast results` |
| [Put your own forecast beside them](#put-your-own-forecast-on-a-public-lane) | `forecast register` |
| [See whether the ranges hold](#see-whether-forecast-ranges-hold-what-they-promise) | `forecast calibration` |
| [See whether the weather helps](#forecast-cement-from-its-weather) | `forecast calibration` |
| [Look up what was first printed about a month](#look-up-what-usgs-first-printed-about-a-month-of-cement) |  |
| [Run the price forecasts again](#replay-the-public-ppi-forecasts) |  |
| [Keep them in a ledger](#keep-the-real-forecasts-in-a-ledger-cell) | `forecast import-preledger` |
| [Score any forecast](#score-a-complete-hypothetical-forecast) | `forecast score` |

**Evidence, records and proof.** If you check others, or this project:

| To | Command |
|---|---|
| [Ask whether a figure may be used for a purpose](#ask-whether-a-figure-may-be-used) | `claim assess` |
| [See what kind of evidence a derived number is](#inspect-evidence-derivations) | `evidence derive` |
| [See what a licence lets you do](#audit-source-rights-before-using-data) | `sources audit` |
| [See what the archive holds](#see-what-the-archive-holds-and-what-each-source-allows) | `mirror catalog` |
| [See what a source could have told on a day](#check-source-clocks-and-historical-archive-support) | `sources availability` |
| [Certify an answer and run it again](#certify-an-answer-and-run-it-again) | `certify` |
| [Go through a whole ledger of losses, masses or forecasts](#replay-complete-supplied-scenarios) | `econ replay` |
| [Keep, back up and restore a ledger](#preserve-and-recover-a-local-ledger) | `ledger verify` |
| [Rehearse a release](#rehearse-a-release) |  |

**The project.** If you work on it:

| To | Command |
|---|---|
| [Know where to begin](#start-here) |  |
| [Read the plan](#the-plan) |  |
| [See what is done and what is open](#the-issue-graph) |  |
| [Find your way in the code and its checks](#the-code) |  |
| [See what lies where](#repository-layout) |  |
| [See the related projects](#related-projects) |  |
| [Know the sources and caveats](#sources-and-caveats) |  |
| [Read the licence](#license) |  |

## Build it and look around

The workspace uses the pinned stable Rust 1.95.0 toolchain. Build the binary once:

```bash
cargo build --locked -p fconc-cli
./target/debug/fconc robot-docs guide
./target/debug/fconc robot-docs mix
./target/debug/fconc robot-docs mix solve
./target/debug/fconc robot-docs file fixtures/mix/absolute_volume.json
```

`robot-docs guide` lists every command with one line on each. `robot-docs mix` shows the commands of a group, and
`robot-docs mix solve` one whole command: its options, examples, usual mistakes and refusals, and what each field of
its input file and of its answer means. `fconc mix solve --help` prints the same. `robot-docs file` prints the input
files of the examples from the program itself, so a copy without this repository can show how such a file looks. The
guide and each command's help fit in one read of 32 KB. After a slip of the hand (`mix sovle`, `--imput`) the error
names what was probably meant. This help is meant to be enough for a program that knows nothing else:
[`docs_client.py`](crates/fconc-cli/tests/outside/docs_client.py) does 20 tasks with it, from a unit to a whole
simulated day, and stops where a word is missing.

Without Rust you can run the website's engine with Node 20 or newer. The script fetches 3 MB once and keeps it beside
itself. That engine is older than this repository: it has the calculators, but not the twin.

```bash
curl -O https://franken-concrete.com/fconc.mjs
node fconc.mjs quality fcr --fc-psi 4000 --sd-psi 600 --tests 30
```

### Read an answer

Every command prints one JSON document of the same form, whether it could answer or not:

| Field | What it tells |
|---|---|
| `status`, `exit` | `ok` with 0, `refused` when a rule forbids the answer, `failed` after a slip in the command (2) or when a file cannot be read (5). The program ends with the same number, never with 1 |
| `data` | The answer. After a refusal or a slip, `data.error` says in a sentence what is wrong |
| `epistemic` | How far to trust it. `weakest_class` is the weakest evidence that went in, `origins` tells made-up inputs (`Synthetic`) from public records (`ObservedPublic`), and `decision_grade` says whether a real decision may rest on it |
| `refusal` | Empty, or the code with its reason |
| `anchor` | Digests of the program and the data, so that the same answer can be made again |

Exact numbers are text, often as a fraction: `{"numerator": "4898", "denominator": "1", "unit": "psi"}`. No program
that reads them rounds them by accident. No answer today is of `decision_grade`, and `no_claim` lists eight things that
none of them does, among them signing off a structure and accepting a mix.

```bash
./target/debug/fconc robot-docs schema FMT-QUALITY-FCR-OUT-1
./target/debug/fconc robot-docs exit-codes
./target/debug/fconc refusal explain 131
./target/debug/fconc envelope verify --file fixtures/env/fx-env-ex-01.json
./target/debug/fconc doctor
```

`robot-docs schema` describes a file format, field by field. `refusal explain` says when a code is refused, with its exit
class and the fix; `robot-docs refusals` lists every code. `envelope verify` checks that a saved answer has the right
form, not that its numbers are right; for that, see [certified answers](#certify-an-answer-and-run-it-again). `doctor`
checks the toolchain and the runtime, and exits 4 while something is missing. Give it `--sealer-socket PATH` to let a
running sealer measure whether `fconc` works as another user than the sealer.

The executable command metadata and examples come from [`registries/verbs.toml`](registries/verbs.toml).
After changing that registry, run `python3 tools/gen_verbs.py`; use `--check` to detect generated-source drift.

## Convert units, and wet mass to dry

A short ton is 9% lighter than a metric one, sand is weighed wet and specified dry, and a moisture of 6% can mean two
things. `units convert` turns an amount into another unit exactly, and asks when it is not clear what is meant.

```sh
fconc units convert --value 100 --from st --to t
fconc units convert --value 564 --from lb/yd3 --to kg/m3
fconc units convert --value 0.05 --from fraction:wet --to fraction:dry
```

100 short tons are 90.718474 metric tons, 564 lb of cement in a cubic yard are 334.6079 kg in a cubic metre, and water
that is 0.05 of the wet mass is 0.0526 of the dry one. A plain `ton` is refused, because it does not say which.

A mix asks for 1,300 lb of sand in the state in which its pores are full and its surface is dry (SSD). In the bin each
pound of dry sand holds 0.06 lb of water, and its pores take 0.012 lb of that. How much sand goes on the scale?

```sh
fconc units convert --value 1300 --from lb --to lb --material aggregate --state ssd --support load,instant \
  --to-state as_batched --moisture dry:0.06 --absorption dry:0.012
fconc units convert --value 39500 --from lb --to yd3 --material concrete --state as_batched --support load,instant \
  --unit-weight-pcf 144
```

1,361.66 lb, and 61.66 lb of that is water that the batch must not get a second time (`free_water`). The second command
tells what 39,500 lb of concrete yield at 144 lb a cubic foot: 10.16 cubic yards. An amount in another state, or a
volume from a mass, has to say what it is an amount of and what it holds for; plain units need neither. The unit
weight has to be that of the concrete as it was weighed.

```sh
fconc units explain --input fixtures/units/ssd_sand.json
fconc units explain --value 8 --from yd3 --material concrete --support load,instant
fconc units bridges
```

`units explain` gives an amount in every unit and says whether amounts like it add up. Eight cubic yards on a ticket do
not, because nobody knows their mass. `units bridges` lists the 16 units and the 9 registered ways between bases, each
with its reason. One of them is shut: the constant 2000/2205 of EPA's Subpart H, which has only been quoted so far.

- **Every answer is exact.** It is a fraction of two whole numbers, with the decimals beside it. An amount with a basis
  is held in whole micrograms, or in steps as small for volumes and energies. If it falls between two of them it is
  rounded, and `receipts` shows what was lost.
- **`quantity` is a file format** (`FMT-QTY-1`): the number of quanta in quotes, the dimension, the unit and the whole
  basis. Save it, and `--input` takes it. A number without quotes, a missing field or another unit is refused.
- **What it does not do.** It checks no scale and no moisture probe. There is no way from a volume back to a mass, from
  a higher to a lower heating value, or between test cylinders of two sizes, because no rule for these is registered.

A clock time has the same trouble twice a year. `time project` turns a local time into UTC, or back, with the clock
changes that you supply. Half past one on 1 November 2026 came twice in Chicago, and the example's file says that the
earlier one is meant. An hour that the clock skipped is refused, unless the file sets another rule.

```sh
fconc time project --input fixtures/time/chicago_dst_projection.json
```

## Give a long command its time

`gym compare`, `gym day`, `mill bill`, `mill year`, `kiln stock` and `kiln year` play many days or years. If one of them
has no answer after its seconds, it stops with refusal 624 and exit 3, and tells no part of an answer. So what these
commands tell never depends on how fast a machine is. `kiln stock`, `kiln year` and `mill year` have 60 seconds, the
other three have 300, and `--timeout-s` gives them any other number, up to a day:

```sh
fconc gym compare --days 200 --first rolling --second punctual --timeout-s 600
```

The other commands take no such option. `mix solve` and `rawmix solve` count their steps instead, with the `max_pivots`
of their file. In a browser nothing is stopped, for the program has no clock there.

## Optimize concrete proportions and verify saved recipes

`mix solve` turns supplied material stocks, moisture, particle densities and project limits into exact,
least-cost absolute-volume proportions. `mix check` independently audits a proposed recipe or verifies a saved
solver result against the original constraints, reconstructed physical batch and cost certificate.

```bash
cargo run --locked -p fconc-cli -- mix solve --input fixtures/mix/absolute_volume.json
cargo run --locked -p fconc-cli -- mix check --input fixtures/mix/absolute_volume.json --recipe fixtures/mix/recipe.json
# Recheck the solver's proof without running optimization again:
cargo run --locked -p fconc-cli -- mix solve --input fixtures/mix/absolute_volume.json > /tmp/fconc-mix-solve.json
cargo run --locked -p fconc-cli -- mix check --input fixtures/mix/absolute_volume.json --recipe /tmp/fconc-mix-solve.json
```

The scenario pins `FullDeficitAbsorption`, a common nominal USD year, target volume and air fraction, dosage
water, finite dry stocks, minimum cementitious content, maximum water/cementitious ratio and maximum SCM
fraction. Cement, SCM and filler use dry-particle density. Aggregate stock is oven-dry mass, density is SSD,
and moisture and absorption are fractions of oven-dry mass. Exact input quantities are decimal strings or
objects with canonical string `numerator` and `denominator`; integer counts are strings.

The worked one-cubic-metre fixture yields 150 kg cement, 150 kg SCM and 1,800 kg oven-dry stone. The stone
contributes 1,836 kg SSD mass, 1,872 kg wet batch mass and 36 kg free water. Metered water is 114 kg, dosage
water is 150 kg, total water is 186 kg, and batch mass is 2,286 kg. Both dosage w/cm and SCM fraction are
exactly `1/2`; the certified cost is `11307/250` USD in the supplied price year.

A completed optimum includes named original-row dual multipliers. Certified infeasibility returns refusal
454 with a Farkas explanation. If the pivot budget expires after finding a feasible batch, exit 4 retains that
batch with `verified_optimal: false`. Its checked lower bound is then 0, as no price may be negative.
A budget exhausted before a feasible point returns refusal 451. A well-formed but infeasible plain recipe
is a completed audit with `feasible: false`, signed constraint slacks and no reconstructed batch. Recipes in whole
kilograms nearly always miss the exact volume and water, so `as_batched` tells what any recipe really makes: its
volume and yield, its own water and water/cementitious ratio, and whether it meets the other limits. Altered
saved scenario bytes, physical fields or certificates are rejected.

These commands evaluate supplied Sim material properties and project constraints. They establish neither
strength, workability or durability nor source authentication, material qualification or permission to batch.

## Run the quality calculators

Calculate the required average strength from a documented standard deviation and test count:

```bash
./target/debug/fconc quality fcr --fc-psi 4000 --sd-psi 600 --tests 30
./target/debug/fconc quality fcr --fc-psi 4000 --sd-psi 600 --tests 30 --target-psi 4897.99
./target/debug/fconc quality fcr --fc-psi 6000 --no-record
```

The first calculation returns exactly **4,898 psi**. The second refuses with `FCONC-REF-131` and exit 3 because
the proposed target is below that unrounded floor. The explicitly selected no-record case returns 7,300 psi.
Finite-record factors are supported at 15, 20 and 25 tests, and the unadjusted factor at 30 or more; other
small-record counts are rejected instead of interpolated without a captured rule.

Evaluate tests assembled from standard-cured cylinders. Semicolons separate tests and commas separate specimens:

```bash
./target/debug/fconc quality evaluate --fc-psi 4000 \
  --tests '3500,3500;4000,4000;4500,4500' --specimen 6x12 \
  --age-days 28 --protocol-age-days 28
./target/debug/fconc quality evaluate --fc-psi 4000 \
  --tests '3950,3950;3950,3950;3950,3950' --specimen 6x12 \
  --age-days 28 --protocol-age-days 28
```

The first series meets both inclusive mathematical thresholds. The second produces a `StrengthTrendNonconformance`
trigger and its initial process-correction obligation. Low results are successful calculations with typed triggers and
follow-up obligations, and each says what it means: "the code requires steps; the building official judges
significance". Invalid specimen assembly and protocol age are refusals. A 6×12 test needs at least two cylinders; a
4×8 test needs at least three. Protocol ages are 7, 28, 56 or 90 days. Actual decimal ages remain exact to
microseconds, with `--tolerance-seconds` available explicitly. The CLI preregisters a complete synthetic specimen plan
before assembling each test, then uses the same immutable protocol and criterion engine as the core API.

## Choose how strong a mix should be on average

Concrete is designed to be stronger on average than what is specified, so that few tests come out low. The usual rule
takes the margin from the deviation of past tests (`quality fcr`, above). It is meant to let about 1 average of three
tests in 100 fall below the specified strength. `quality target` tells what real tests did after such a record. It has
36,015 tests from seven years of Tennessee's public work. In them 30 tests of one mix were followed by 30 more 196
times, and most of what is said here rests on those.

```sh
fconc quality target
fconc quality target --fc-psi 4000 --sd-psi 600 --tests 30
fconc quality target --fc-psi 4000 --sd-psi 600 --tests 30 --mean-psi 5300
fconc quality target --fc-psi 4000 --sd-psi 600 --tests 30 --record-months 3,4,5 --job-month 7
fconc quality target --fc-psi 4000 --sd-psi 600 --tests 30 --low-test-usd 2000,10000,50000 --usd-per-100-psi 0.97 --yd3-per-test 100
```

The first command shows the tests behind it. The second asks about 4,000 psi concrete whose last 30 tests had a
deviation of 600 psi. The rule asks for an average of 4,898 psi. After such an aim 5.18% of the real tests would have
been more than 500 psi too low, and 10.45% of the averages of three below 4,000 psi. An aim of 5,638 psi would have
kept both to 1 in 100. The third judges an average of your own: at 5,300 psi 3.21% of the averages are low.

The fourth says when the tests were made. Concrete tests stronger in the cold months, so a record from March to May
flatters a mix that is needed in July. There 1 in 100 takes 5,802 psi. Where the months lie farther apart than they
did for any job behind the table, the command refuses.

The fifth weighs money. Say that 100 psi more cost $0.97 a cubic yard and that there is a test for every 100 yd³. If a
low test costs you $2,000, the rule's own aim is the cheapest. At $10,000 it is 130 psi more. At $50,000 it is 5,628
psi: the stronger concrete costs $7.08 a cubic yard, and what low tests cost falls from $25.91 to $3.42.

- **The rule takes tests to be independent, and they are not.** Had each mix been sold for all that the rule allows
  after its last 30 tests, 6.9% of the averages in the next 30 would have been low, where independent tests give 0.7%.
  37.8% of these jobs would have had at least one, where 11.5% were to be expected.
- **A small deviation is partly luck.** Records with a deviation of 500 to 750 psi were followed by 10.8% low averages
  after the rule, those above 1,000 psi by 2.9%. So margins are not counted in deviations but in *spreads*: the square
  root of the squares of the deviation and of 600 psi. A deviation of 600 psi makes a spread of 849. Below 500 psi
  there are only eleven jobs; the table tells 20.1% for them, and they had 7.8%.
- **The season is part of it.** The same mix tested 8.3% stronger in February and 5.3% weaker in July than on average.
  The margin that keeps the averages to 1 in 100 is 1.93 spreads, and 1.65 if the months are known. Dealt out again in
  random order the same tests need 1.15.
- **Tests made close together have something in common.** Without the season, two tests of a mix from one day
  correlate by 0.3 on one contract and by 0.19 on two. If they are 1 to 14 days apart it is 0.14 and 0.01. Whether
  that comes from the plant, the crew or the laboratory, the lists cannot tell.
- **For later years it holds roughly.** Margins taken from the tests made until 2021 let 1.1% of the tests and 1.7% of
  the averages through in 2022 to 2024, where 1% was meant. Those are only 49 jobs; for the averages anything from
  0.8% to 3.1% fits them. The 600 psi were chosen with all years in view.
- **Nearly all of it is 3,000 psi concrete**, 182 of the 196 jobs. It reached 5,669 psi on average, so nobody saw what
  a plant does that aims near the limit. The shares read these tests as if they had been aimed there. A plant that did
  so might watch them more closely.
- **Some tests are left out.** For 7,145 the lists leave the design number empty, most of them since 2023, so they
  belong to no mix. 1.83% of them fell below the required strength, and 0.6% of those that count.
- **It is one state's public work.** The cylinders were cast on site by many hands. Your own tests, in the order in
  which they were made, tell more about your plant.
- **The rule's aim stays the least.** The contract, the code and the engineer decide; no aim below it is ever told.
  What a low test costs, with cores, delay and removal, only you know.

`python3 -I tools/twin/strength_table.py --check` rebuilds the table in about a minute from
`archive/twin/strength/tests.csv`. `lists.csv` beside it names the 363 weekly lists, which the Internet Archive kept,
with their SHA-256. The Tennessee Department of Transportation (https://www.tn.gov/tdot) made them; it does not
endorse what is said here.

## Tell how strong a changed mix gets

Fly ash and slag are used to save cement, and extra water makes concrete easier to place. All of them change how strong
it is after 28 days. `mix change` starts from one mix that was tested. It tells how strong a changed one gets, how far
off that may be, and how much cement a needed strength takes.

```sh
fconc mix change
fconc mix change --cement 564 --water 254 --psi 5200 \
  --new-cement 423 --new-ash 141 --ash-class F --need-psi 4500
fconc mix change --cement 611 --water 275 --psi 5630 --new-water 300
```

The first command lists the measured mixes and swaps. The second puts Class F ash in place of a quarter of the cement,
all in pounds for a cubic yard. The tested 5,200 psi would fall to 4,190, and about eight of ten such changes end
between 3,230 and 5,430. For 4,500 psi this blend would need 599 pounds of cement and ash, 449 of them cement. The third
adds 25 pounds of water to a mix without ash or slag, and 5,630 psi become 5,070.

- **A recipe alone tells little.** Two laboratories with the same recipe are often a third apart. A strength told from
  the recipe with nothing tested is off by 25.0%, and by 29.5% if ACI's table of strength by water ratio tells it. So
  the command asks for a tested mix. All these errors are root mean squares.
- **It was judged on tests that it had not seen.** It was fitted on 419 mixes published by I-C. Yeh and 187 from other
  studies. Told without the study in question, the changes inside a study are off by 15.7%. ACI's table is off by 24.2%,
  and saying that nothing changes by 26.5%. For 43 concretes made in Illinois the three are 14.0, 28.3 and 31.2%.
- **Ash in place of cement alone** was tested by four US laboratories. In 12 swaps the rule is off by 14.5% and ACI's
  table by 34.5%. In most of these swaps the air, the water or the pounds changed as well; `swaps` shows it.
- **Expect less rather than more.** The Illinois mixes that were made weaker lost 7.7% more than the rule told, in the
  mean. 14% of them ended below the range and 1% above it.
- **It refuses what nobody can tell.** Laboratories that put slag in place of cement alone, and changed nothing else,
  found from 24.2% less strength to 18.7% more. That swap is refused. So are Class C ash, more than 31% of ash in place
  of cement alone, and mixes unlike the tested ones.
- **It is no mix design.** It knows the strength at 28 days, and nothing about placing, frost, salt or shrinkage. Trial
  batches or field records qualify a mix.

`python3 -I tools/twin/mix_table.py --check` rebuilds the table in seconds from the four files in `archive/twin/mix/`.
`NOTICE.md` there names their authors and licences.

## Read an early break

Many sites break a cylinder after 7 days to see where a concrete is heading, and take it for 70% of the strength at
28. `quality early` tells what real samples did. It has 3,202 early breaks, 1 to 14 days old, each with the 28-day
test of the same sample, from seven years of Tennessee's public work.

```sh
fconc quality early
fconc quality early --age-days 7 --psi 2800 --made-month 6 --fc-psi 4000
fconc quality early --age-days 7 --psi 3400 --made-month 6 --fc-psi 4000 --pairs 4:3650:5080,5:3500:4890,5:3720:5160
fconc quality early --age-days 3 --psi 2100 --made-month 10 --fc-psi 3000
```

The first command shows the samples behind it. The second asks about a break of 2,800 psi after 7 days, made in June,
of concrete specified at 4,000 psi. By the printed curve that is just enough: 4,009 psi. Samples gained 1,337 psi
after their 7-day breaks on average, but less in summer and less in 2024 than before, so 903 psi are told here. That
makes 3,703 psi, and a chance of 79.1% that the test is low. A break of 3,705 psi would bring it down to one in ten.
Breaks as weak as this are rare, so the answer says how far they bear such chances out: 12 samples, 3.2 low tests
told, two seen.

The third adds three earlier samples of the same mix: the month, the early break and the 28-day test of each. Their
own level is 1,100 psi against the 795 of the lists, so the answer uses 926: 4,451 psi are to be expected, and 18.6%
would be low. The fourth reads a break after 3 days: 3,874 psi are to be expected, and 7.3% would be low.

- **What is still to come is an amount, not a percentage.** The weakest tenth of the 7-day breaks gained 1,430 psi,
  the strongest 1,410 psi. That is 52% and 21% of the break. So dividing by 0.7 flatters strong concrete.
- **One rule covers 1 to 14 days**: the gain grows with the logarithm of 28 / age. Halving the age adds as much again.
- **It was nearer than the printed curves at every age.** On contracts that it had not seen it was off by 493 psi at 7
  days, ACI 209's curve by 894 and fib's by 610. ACI's curve told the strongest quarter 1,137 psi too much on average.
  The weakest quarter it told right on average; there it was off by 576 psi and the rule by 482.
- **The season counts.** Samples made in January gained half as much again as those made in July.
- **The gain fell after 2021.** Its level was 1,043 to 1,128 psi in 2018 to 2021, then 894, 864 and 795. The answer
  uses the newest year, which has 28 contracts, so its level may as well be 692 or 912. The lists don't say which
  cements were used, so they can't tell why it fell.
- **The chances held on average, not in each year.** Where 10.9% was told, 10.2% came out low, and where 66.1% was
  told, 68.1%. But in 2019 and 2020 fewer were low than told, and in each year since then more. The worst was 2022:
  53.4% told, 64.2% seen.
- **Few tests were really low.** At the strength required, 50 breaks had a chance of 5% or more, which adds up to 10.3
  low ones. Seven came, of four samples. For a line 500 psi higher it was 52.1 told and 46 seen. None of the breaks
  without a warning ended below the required strength.
- **Some are missing.** 730 early breaks have no 28-day test in the lists. 20 of them were weak, and only 21 weak ones
  have a test, so of half of the weak breaks the end is not known.
- **An odd early break is mostly real.** Where a 7-day break differed from the usual one of its mix, 93% of the
  difference was still there at 28 days.
- **Your own pairs help.** Four weigh about as much as the lists. Any number from two to eight does nearly as well.
- **In laboratories concrete gained more.** Their level was 1,112 and 1,166 psi with cement alone, about as in
  Tennessee before 2022, and up to 1,919 with slag or fly ash. The rule told too little in all ten sets. In percent it
  was nearest in six of them and never the farthest off.
- **It accepts nothing.** Only the test at the specified age decides. Refused are breaks after more than 14 days,
  breaks weaker or stronger than all samples of that age, and concretes specified above 5,000 psi: those in the lists
  gained half as much again as the others of the same years.

`python3 -I tools/twin/early_table.py --check` rebuilds the table in about a minute from the tests that `quality
target` uses too. The Tennessee Department of Transportation (https://www.tn.gov/tdot) made them; it does not endorse
what is said here.

## Tell when concrete sets on a cold or hot day

A crew that finishes a slab waits for the concrete to set: not at all for the first hours, and then all at once. On a
cold day that takes much longer than in the laboratory, on a hot one it comes early. `mix setting` takes the two times
that a laboratory measured for a mix, initial and final set by ASTM C403, and the temperature of the concrete. It
tells when both sets come, with a range.

```sh
fconc mix setting
fconc mix setting --lab 4.7:6.3
fconc mix setting --lab 4.7:6.3 --concrete-f 50
fconc mix setting --lab 4.7:6.3 --hourly-f 62,58,55,52,50,48,46
```

The first command shows the rule and how it was tried. The second gives a table for one mix, from 41 to 121 °F. The
third asks for 50 °F. This mix set after 4.7 and 6.3 hours in the laboratory; at 50 °F it is expected to after 8.1 and
10.9. The first set may come after 5.4 hours or only after 12.2. The fourth gives a temperature for each hour, and the
last one holds on. There the two sets are expected after 7.6 and 10.7 hours.

- **One number stands for all mixes.** It comes from 228 measured times of 55 mixes, plain and with fly ash or slag,
  in eight reports and theses. Each document was also judged by the number that the other seven give, and that is off
  by 17.4%. Without any correction it is off by 57.7%.
- **The usual rule of thumb fits some mixes only.** The ready-mix association's cold-weather sheet says that 20 °F
  less doubles the time. For 50 °F that gives 10.4 hours to the first set where this rule gives 8.1. In the cold it is
  off by 36.5% for the first set and 39.5% for the final one, this rule by 19.7% and 23.4%. But ten concretes with one
  cement, rich in alkalis, kept to the rule of thumb at 45 °F (off by 11.6%). They took 1.2 to 1.4 times as long as
  this rule tells, by how warm their mortar is taken to have been. The same mixes with another cement and less water
  reducer kept to this rule (10.6%).
- **So test your mix once at the temperature that you expect.** That tells more than any rule. It is the answer
  itself: `--lab` is only for a test at 68 to 78 °F. A test on the other side of 73 °F misleads: a number from it was
  off by 27.9% where this rule was off by 21.0%.
- **The range is wide because of that.** `latest` is up to half as long again, and `earliest` two thirds. It is the
  narrowest that holds nine of ten tests of each set, in the cold and in the heat; 219 of the 228 lie in it.
- **On hot jobs be ready early.** On five paving jobs in Texas, mortar beside the road set about a seventh sooner than
  told.
- **It tells the time for finishing badly.** At 50 °F it expects 2.8 hours between the two sets, but 1.1 to 4.2 are
  possible. On warm concrete that time was shorter than told in 45 of 62 tests.
- **It knows no crew.** The sets are those of mortar against a needle. When a finisher can walk on a slab, or a saw
  can cut it, differs from them: note it once for your mix. It refuses concrete colder than 41 °F or hotter than 121
  °F, and it is not leave to take down forms.

`python3 -I tools/twin/setting_table.py --check` rebuilds the table in a second from the files in
`archive/twin/setting/`. They were read from eight public reports and theses, which the table names with their pages.

## Tell how long cold concrete needs

A laboratory tests concrete at 73 °F. On a cold site the same concrete gains strength more slowly, and on a hot one
faster. `mix wait` takes a mix's strengths in the laboratory and the temperature of the concrete itself. It tells after
how many days a needed strength is there.

```sh
fconc mix wait
fconc mix wait --lab 1:1550,3:2900,7:4030,28:5500 --need-psi 3000 --concrete-f 50
fconc mix wait --lab 1:1550,3:2900,7:4030,28:5500 --need-psi 4125 --daily-f 70,62,55,50,46
```

The first command lists the mixes behind the rule. The second asks for 3,000 psi at 50 °F. In the laboratory this mix
had them after 3.3 days. At 50 °F it takes 7.4 days, or 12.2 with room for 18% less strength than told. The third gives
a temperature for each day, and the last one holds on. 4,125 psi take 18.7 days there instead of 7.7, and 49.3 with
that room.

- **The rule is an old one, and nothing in it is fitted.** A day counts by the degrees above 32 °F (Nurse and Saul's
  rule). At 50 °F everything takes 2.28 times as long as at 73 °F.
- **It was taken because it rarely tells far too much.** On 113 cold tests it is off by 14.8% (root mean square). The
  same rule with the older datum of 14 °F is off by 16.1%, Arrhenius's rule by 14.0% and counting plain days by 25.3%.
  But in only 2 of these tests was the strength more than 18% below what it told. For the others it was 23, 7 and 42.
- **Later tests do not speak for it.** On 58 tests that it was not chosen on it is off by 10.0%, and counting plain
  days by 8.0%: most of them were near 73 °F. In the nine cold ones, nearly all from one bridge deck, it told 13% too
  little.
- **It depends on the mix.** In the cold it told 28% too little for one mix and 16% too much for another, which had 35%
  fly ash.
- **It says so where it cannot tell.** No rule could tell the first hours, so nothing is told below 40% of the strength
  at 28 days. Concrete at 80 °F or more can end weaker than the laboratory's, so for it nothing is told above 90%. It
  refuses concrete colder than 41 °F or hotter than 106 °F, and strengths that the laboratory never reached.
- **It is not leave to take down forms.** It helps to plan when to test. Take the temperature of the coldest place that
  matters. Cylinders cured beside the concrete, sensors or tests in place, and the engineer in charge decide.

`python3 -I tools/twin/ripe_table.py --check` rebuilds the table in a second from the strengths in
`archive/twin/ripe/tests.csv`. They were typed from five public reports and theses, which the table names with their
pages.

## Evaluate a supplied curing history

`fconc maturity applicability --input fixtures/quality/curing_applicability.json` integrates a temperature
history from first contact to the observation time and checks whether the supplied mix calibration covers the
whole curing history. In the example, 24 h at 35 °C accumulates 360/11 reference hours. A dry or undocumented
interval can leave the thermal clock calculable while withholding a strength estimate, including after rewetting.
Results describe a simulated mix and its supplied calibration.

## Tell how hot a thick pour gets

Cement gives off heat while it hardens, and the middle of a thick footing or column cannot get rid of it. Concrete that
gets too hot can crack years later, so owners set a limit, often 160 °F. `twin pour` works out the hottest place inside
before the concrete is ordered. It was tested on 60 bridge members in Iowa, Texas, Alabama and North Carolina whose
temperatures were measured.

```sh
fconc twin pour
fconc twin pour --shape ground --thick-ft 6 --wide-ft 20 --forms wood --blanket \
  --cement 448 --ash 207 --ash-class F --water 261 --placed-f 70 --air-f 70
fconc twin pour --shape formed --thick-ft 5 --wide-ft 11 --forms wood --blanket \
  --cement 315 --ash 105 --ash-class C --slag 207 --water 264 --placed-f 65 --plant 1300095 --month 3
```

The first command lists the measured pours. The second asks about a footing 6 ft deep. Its middle would reach 150.8 °F
after 44 hours, and eight of ten such pours would end between 139.1 and 158.7 °F. To stay at or under 160 °F with that
room, the concrete may be 71 °F at most when it is placed. The third puts a pier cap in the March air of Mason City,
Iowa. With `--section` the answer also holds the temperatures all over the cross-section, every six hours.

- **It was judged on pours that it had not seen.** With numbers fitted on Iowa's pours it misses the peaks elsewhere by
  7.0 °F, and the other way round it misses Iowa's by 7.0 °F. All these errors are root mean squares.
- **The published equations run cold, and that is the dangerous side.** Without the fitted numbers they miss by 18.8 °F
  in Iowa and 15.1 °F elsewhere, and every time too low. Seven pours went over 160 °F. The equations would have let six
  of them pass, and the command none.
- **It beats the engineers' program when only the mix is known.** Iowa's researchers ran ConcreteWorks for the same 36
  members. It missed by 15.3 °F, 35 times too cold. In Texas and Alabama the concrete's own heat had been measured in a
  calorimeter first, and there the program missed by 6.2 °F and this command by 7.5 °F. So where a limit is close, have
  the heat measured.
- **The trade's quick rule runs hot.** It adds 16 °F for each 100 pounds of cement and misses by 19.9 and 14.6 °F. It
  lets none of the seven pass, but holds back nine good pours. The command holds back three.
- **It is no guarantee.** Up to one pour in ten got hotter than the upper end, and the worst was 22.9 °F hotter than
  told.
- **Fly ash keeps thick concrete cooler, and slag hardly does.** The Bureau of Reclamation let nine mixes harden
  without losing any heat (`checks.lossless`). With 671 pounds of cement in a yard the concrete warmed by 103 °F. With
  half of that slag it was 104 °F, and with 70% slag 98 °F. A quarter of fly ash gave 92 °F, half of it 72 °F.
- **It runs hot for very thick pours.** Next to no heat leaves the middle of those. For the nine mixes the command says
  18.0 °F too much in the mean. The published equations without the fitted numbers miss them by only 8.0 °F. Why real
  members up to 10 ft got hotter than these equations say is not known.
- **Good blankets make a pour hotter.** Those in Iowa were sold as R 5 and held back far less. If the footing's
  blankets did what they are sold for, it would reach 154.3 °F (`tight_blanket_f`).
- **It does not tell whether the surface cracks.** That depends on how much colder the surface is than the middle, and
  on that the rule did no better than a guess at the mean.

`python3 -I tools/twin/pour_table.py --check` rebuilds the table from the numbers in the repository, in about a minute.
`tools/twin/pour_extract.py` reads the measured curves out of the drawings in two of the six reports.

## Tell how deep the sea's salt gets

Salt from sea water slowly moves into concrete, and once enough of it is at the steel, the steel can rust. `mix salt`
tells from the mix how deep a level of chloride gets with the years, when it is at a cover, and which of two mixes keeps
it out better. It is for sound concrete that stands in the sea: under water, in the tide or in the splash.

```sh
fconc mix salt
fconc mix salt --exposure sea --cement 700 --water 280 --level 0.4 --cover-in 1.5
fconc mix salt --exposure sea --cement 700 --water 280 --level 0.4 --cover-in 1.5 --new-cement 280 --new-slag 420 --new-water 266
```

The first command lists the concretes behind the rule. The second asks when 0.4% of chloride, counted on the weight of
the cement, is 1.5 inches deep in a plain mix. The rule expects it after 4.4 years, but it may be 2 or less, and it may
be 18.7. The third puts 420 lb of slag in place of as much cement and takes out 14 lb of water. The level is then 0.47
times as deep at any age, or 0.33 to 0.66 times. After 20 years it is expected at 1.2 inches, and at the earliest it is
at the cover after 9.4.

- **What it learned from.** 40 concretes: slabs on Sweden's west coast for up to 20 years, blocks in the splash at
  Zhanjiang in southern China, and cores from twelve bridges in Florida. More water lets salt in. Silica fume, ash and
  most of all slag keep it out.
- **It was tried on coasts that it did not know.** Fitted without Sweden, it misses the depths there by 16.0%; without
  Florida, the ones there by 31.4%. A single number for all mixes misses by 33.1% and 41.2%. In 10 of Sweden's 17 slabs
  the salt had reached the middle, so they cannot show that too much is told. In the 7 others the rule misses by 23.7%
  and the single number by 14.9%. At a level of 1% the rule tells too little there and misses by 35.7%.
- **Its form was chosen by the same trials,** which flatters it. One setting matters: with the other choice Sweden is
  missed by 28.3%.
- **It compares two mixes better than it tells a depth.** It named the better one in 75 of 77 pairs of different mixes
  in Sweden and in 40 of 51 in Florida. If the range of `new_over_old` reaches past 1, the two cannot be told apart.
- **A usual program compares as well.** The coefficient of Life-365, with this rule's salt at the surface, named 76 and
  40 of the same pairs. It misses Sweden's depths by 14.7% and Florida's by 68.0%, where the water is warm and it tells
  far too much.
- **Cracks undo it.** In Florida 0.4% was found deeper than 2 inches in 17 of 41 cores on cracks, and in 1 of 68 beside
  them. At the one bridge without ash or slag it was in all 9 on cracks. The command knows only sound concrete.
- **It refuses road decks.** In Virginia, 16 decks of one specification took up salt at rates from 0.18 to 2.62 · 10⁻¹²
  m²/s. The mix on paper does not tell which. It also refuses concrete that only the sea's wind reaches, Class C ash,
  covers of more than 2 inches and mixes unlike those that were measured, such as slag with a water ratio of 0.40.
- **It is no service life.** Which level matters is for you to say, and the answer ends when the salt is there. It says
  nothing about rust, and it qualifies no mix and no cover.

`python3 -I tools/twin/salt_table.py --check` rebuilds the table in a second from the files in `archive/twin/salt/`.
`NOTICE.md` there names the four publications they were read from.

## Check which approvals cover a pour

```sh
fconc quality approvals --input fixtures/quality/approvals.json
```

An approval covers one version of a mix, on its conditions and between two days, and it can be revoked. This command
takes a file with approvals and a list of uses. For each use it names the approval that covers it, or tells what is in
the way. In the example the approval of version 3 of a mix was revoked from September 15, 2026, and the letter that
says so came on file on September 21:

| Use | Covered? |
| --- | --- |
| A pour on August 11 | Yes, and the approval runs through February 28, 2027 |
| A pour on September 18, as known that day | Yes: nobody had the letter yet |
| The same pour, as known in October | No: revoked from September 15 |
| A pour of version 4 on September 10 | No: the approval on file is for version 3, and what a software agent wrote about version 4 is no approval |
| Fly ash delivered on December 31, and on January 1 | Yes, and no: the approval of its source ended with the year |
| Sending a truck | No: no approval is a permission to dispatch |

A use may name the day whose knowledge counts (`known_on`); without it, that is the day of the use. The names have to
match to the letter, so write the version of a mix into its name. An approval that software issued, that nobody
checked against its document, or that ends before it begins is listed as not recorded and covers nothing. The command
takes the file's word for all of this: it reads no letter, checks no signature and approves nothing itself.

## Investigate low-strength results and assess in-place cores

The core API now has a complete **bounded Sim path for an individual deficient test**. It retains the original
acceptance test and records validity review, element-scoped structural calculations, conditional core testing,
any explicitly required additional testing or remediation, and a separate closing determination. Each outside
finding is scoped to the protocol version, graph edition, test, element and branch. Mandatory work cannot be
skipped, findings cannot be overwritten, and exact retries are idempotent. Invalidating a test preserves its
original observations. A calculation-supported no-core route is available; comparative NDT stays optional.

Run the example to exercise both the no-core and core routes through explicit closure:

```bash
cargo run --locked -p fconc-core --example strength_investigation
```

The separate core calculator accepts exactly three in-place core strengths:

```bash
./target/debug/fconc quality cores --fc-psi 4000 --cores 3000,3600,3600
./target/debug/fconc quality cores --fc-psi 4000 --cores 2999.9999,3600.0001,3600
./target/debug/fconc robot-docs schema FMT-QUALITY-CORES-OUT-1
```

The first result has an exact mean of **3,400 psi** and minimum of **3,000 psi**, meeting the inclusive
85% mean and 75% individual thresholds. The second has the same passing mean but a failing minimum. Both are
successful calculations with separate mathematical predicates. Neither emits an overall acceptance decision,
structural sign-off or automatic remediation instruction. Core reports have a distinct measurand, all three
observations remain visible, and an acceptance specimen cannot be reused as a core within an investigation.

This implements the individual-deficiency branch of BD-015/BD-059. It does not authenticate outside authorities,
interpret arbitrary graph editions, persist cases, or implement statistical uncertainty and economic exposure.
The CLI exposes both the core arithmetic and the complete supplied `quality investigate` replay described below;
the same investigation state machine remains available through the Rust API and example.

## Replay a complete low-strength investigation

`quality investigate` carries a supplied individual-deficiency case through the existing acceptance engine:
validity review, structural findings, optional comparative NDT, three-core assessment, additional testing,
remediation and explicit closure. Try the three complete routes from the repository root:

```bash
cargo run --locked -p fconc-cli -- quality investigate --input fixtures/quality/investigation_no_core.json
cargo run --locked -p fconc-cli -- quality investigate --input fixtures/quality/investigation_cores.json
cargo run --locked -p fconc-cli -- quality investigate --input fixtures/quality/investigation_follow_up.json
```

The result shows the original acceptance test, exact core mean and minimum when present, all findings,
pending mandatory branches and every event's effect on the case. Invalidating a test preserves its original
observations. Determinations must match the protocol version, graph, test, element and branch; changed
findings cannot overwrite earlier ones. Exact retries remain idempotent.

These files demonstrate supplied Sim cases. Their references do not authenticate engineering reports or
confer acceptance authority, and the command does not persist a case or perform remediation. The complete
input and output bind to the result digest. This exposes the substantive BD-015/BD-059 investigation path;
authenticated determinations, arbitrary graph execution and durable case storage remain open.

## Follow quality results after the sampling season

`quality season` keeps a complete registered test roster and evaluates results on their actual reporting
clock. A missing middle report blocks the windows that need it; it cannot make nonconsecutive tests count
as a new three-test window. Late results still enter their original sampling position after season end.

```sh
fconc quality season --input fixtures/quality/season_delayed_report.json
fconc quality season --input fixtures/quality/season_report_runout.json
fconc robot-docs schema FMT-QUALITY-SEASON-IN-1
```

The fixtures contain seven tests at 3950 psi against a 4000 psi specification. On day 14, tests 1–3 and
5–7 form two separate low-trend cases while test 4 is still unreported. Its report arrives on day 17,
after the sampling season ended on day 8. The new windows join the two episodes into one case containing
all seven tests and five failing windows. The original surviving case ID remains unchanged, and an explicit
alias preserves the retired case ID.

The output distinguishes pending reports, overdue unknown outcomes, reported results and unresolved
rolling windows. Individual deficiencies retain their own investigations; a low trend only creates its
process-correction obligation. Complete reporting does not close those obligations or establish acceptance.
This is a bounded supplied Sim replay, without authenticated roster completeness, sealed consequence laws
or economic settlement.

## Compare documented margins on the same acceptance scope

`mix compare` compares two documented required-average-strength floors after matching their acceptance scope.
It checks project, continuing family, protocol and edition, specified strength, age and tolerance, specimen
geometry/cure/lab/method, sampling point and common population/time support. The existing exact FCR calculation
then retains each record's sample count, sample factor, both formula branches, governing branch, floor and
margin. Mean-only comparisons, different scopes and contradictory reuse of one record identity refuse 111.

```sh
fconc mix compare --input fixtures/quality/matched_comparison.json
fconc robot-docs schema FMT-MIX-COMPARE-IN-1
fconc robot-docs schema FMT-MIX-COMPARE-OUT-1
```

The 4000 psi fixture compares two records with 30 observations each:

| Quantity | Reference | Candidate |
| --- | ---: | ---: |
| Documented standard deviation, psi | 512 | 412 |
| Three-test-average branch, psi | 4686.08 | 4552.08 |
| Individual-test branch, psi | 4692.96 | 4459.96 |
| Required-average floor, psi | **4692.96** | **4552.08** |
| Governing branch | `IndividualTest` | `ThreeTestAverage` |

The exact floor reduction is **140.88 psi**. With the fixture's explicitly supplied linear response of
8 psi per lb/yd³, the equivalent cement-intensity reduction is **17.61 lb/yd³**. At its explicitly supplied
nominal 2026 price of USD 0.077/lb, the equivalent cost difference is **USD 1.35597/yd³**. All differences use
`ReferenceMinusCandidate`, so a higher candidate floor gives a negative reduction. Omitting the response
leaves cement equivalents absent; omitting its price leaves the cost equivalent absent. No response, price or
mass/volume conversion is inferred.

The report binds the exact input bytes and echoes the supplied scope and assumptions. It declares
`comparison_kind: MatchedRequiredAverageFloor`, `acceptance_probability_status: NotEvaluated`, and
`actual_savings_established: false`. This is a supplied Sim comparison using the documented toy formula basis.
It does not establish equal stochastic acceptance probabilities, authenticate the dispersion records, qualify
a mix, issue acceptance or demonstrate actual savings. The full matched-probability and ICC evaluation in
`GATE-QC-MATCH-01` remains open.

## Compare acceptance risk with the full supplied dependence

`mix match-risk` finds the minimum mean strength that meets a common probability target while retaining
the documented required-average-strength floor. Supply complete weighted joint test-series paths: the
calculation preserves their dependence and evaluates every individual test and overlapping three-test
window with exact rational arithmetic.

```sh
fconc mix match-risk --input fixtures/quality/matched_risk_dependence.json
fconc mix match-risk --input fixtures/quality/matched_risk_variance.json
fconc robot-docs schema FMT-MIX-MATCH-RISK-IN-1
```

The fixtures make two different effects visible at a 99% minimum acceptance-probability target:

| Supplied comparison | Reference mean | Candidate mean | Reference minus candidate |
| --- | ---: | ---: | ---: |
| Same marginal sd, 512 psi; independent paths versus perfectly common variation | 4692.96 psi | 5024 psi | −331.04 psi |
| Common variation on both sides; sd falls from 512 to 412 psi | 5024 psi | 4824 psi | 200 psi |

The first example shows why a floor-only or marginal-variance comparison can miss a meaningful change
in whole-series risk. The second gives an assumed cement equivalent of 25 lb/yd³ and USD 1.925/yd³
under the fixture's explicitly supplied response and nominal price. Signed adverse differences remain
visible.

Outputs retain the full laws, each path's critical mean, quantile brackets, achieved probabilities,
target overshoot, trigger intersections, binding floors and dependence diagnostics. A shared minimum
target can produce different achieved probabilities on finite supports. Every test position must have
exactly zero expected offset, and probabilities must sum to one without automatic normalization.

These probabilities are exact **conditional on the supplied finite laws**. They do not establish empirical
calibration, behavior on unlisted paths, authenticated records, actual savings or operational acceptance.

## Try out a dispatch day of your own

The days of `gym play` are drawn by the program. `gym day` takes one of yours from a file: your plants, trucks and orders, and
how many minutes each drive takes. It plays that day 100 times, each time with other times for loading, driving, pouring
and washing, and tells what became of each order.

```sh
fconc gym day --input fixtures/gym/day.json
fconc gym day --input fixtures/gym/day.json --dispatcher nearest
fconc gym day --input fixtures/gym/day.json --days 40 --fleets yes
fconc gym day --input fixtures/gym/day_stop.json
fconc robot-docs gym day
```

The first file is a made-up day: two plants, 15 trucks and 12 orders with 62 loads, 582 cubic yards in all.

- **Each order.** When its first concrete comes, how long its crew waits and when it is done, on half of the days and on
  nine in ten; and on how many days a limit is broken. The mat at pier 4 starts on time. Then its crew waits up to 19
  minutes in all on half of the days, and up to 33 on nine in ten. On four of the 100 days a pause is longer than the
  30 minutes that the order allows, and on one a load comes too late and is refused.
- **A timetable.** Which truck takes which load from which plant, and when, on the day on which everything takes its
  average. Beside each load stands between what times its loading began on eight days of ten.
- **Plan, or first come first served?** `punctual`, which plans all loads of the next hours together, lets the crews
  wait 1.4 hours a day in all. `nearest` serves each order from its nearest plant as it comes: 2.5 hours, and the mat
  has too long a pause on 14 days.
- **How many trucks?** `--fleets yes` plays the same days with fewer and more of them. With nine trucks the crews wait
  20.2 hours a day, with twelve 4.6, with fifteen 1.3 and with seventeen 0.9. The eighteenth changes nothing.
- **What if?** In the second file the south plant stands still from 10:00 to 11:30, and at ten somebody calls for 30
  cubic yards at 13:00. The dispatcher hears of either when it happens. The mat pays for it: on half of the days it
  starts 23 minutes late or more, and on 41 of the 100 days a pause is too long.

Write your own file from the example; the last command explains every field. A day may have up to 20 plants, 200 trucks,
250 orders and 800 loads. Two things it never guesses: how long a drive takes, and within how many minutes of loading
the discharge must begin, which is the purchaser's to say. A plant that is too far for that limit never loads for the
order, and if no plant is near enough the day is refused. For a few loads whose best plan you want proven, use
`dispatch plan` further below; it refuses days as large as this one.

It has never been held against a real day of a US producer. How much a load, a drive or a pour varies was measured in
Hong Kong and Colombia, and is the same at every hour, so a rush hour has to be in your `drive_minutes`. An empty truck
that stands at a plant is never driven to another one. A plant stop takes the dispatcher by surprise, planned or not.
Trucks do not break down, drivers' hours are not counted and no legal weight is checked. Nothing is sent to anybody.

A second program, `crates/fconc-world/reference/day.py own FILE 100 punctual`, works out the same figures.

## Find how many trucks are worth having

A mixer truck costs money all year, and in the north it has little to do in winter. `gym fleet` tells how many trucks
a business with three plants is best off with, how many drivers each month needs, and what a smaller or a larger fleet
would lose.

```sh
fconc gym fleet
fconc gym fleet --area Minnesota
fconc gym fleet --area 'Texas, southern'
fconc gym fleet --area Minnesota --dispatcher nearest
fconc gym fleet --area 'Texas, southern' --dispatcher nearest
fconc gym fleet --area Minnesota --yards-a-day 600 --paid-hour 95
```

Behind it are the same 200 simulated days, with US-sized orders and late sites, played with few and with many trucks,
on quiet and on busy days, by two of the gym's dispatchers: `punctual` plans all loads of the next hours, `nearest`
serves each order from the plant nearest to it, first come first served. The seasons are real: the cement that each of
55 areas took month by month from 2014 to 2025, by USGS. A survey of 174 US producers for 2023 gives what a truck
costs in a year, $37,498.60, and an hour of a driver with the truck, $77.81. For a business that pours 956 cubic yards
on an average working day:

| | Trucks | Drivers in the quietest month | in the busiest | Cubic yards a truck and year | Trucks with `nearest` |
|---|---|---|---|---|---|
| Minnesota | 48 | 14 | 48 | 5,056 | 56 |
| Southern Texas | 35 | 33 | 35 | 6,933 | 44 |

- **The seasons cost trucks.** If every month were alike, 35 trucks would do. The last command asks about a smaller
  business with dearer hours: 32 trucks.
- **Planning saves trucks.** If every month were alike, `punctual` needs 35 trucks, `rolling`, which plans less well,
  35, and `nearest` 44. With 35 trucks `nearest` earns $18,321 a day less than `punctual`, and 84% of that goes to
  waiting crews and cold joints.
- **Near the best it matters little.** In Minnesota 46 to 51 trucks do almost as well: none of these fleets loses more
  in a year than one truck costs. Four trucks fewer lose about $200,000, give or take $40,000 for the luck of the
  days, and four more $70,000, give or take $18,000.
- **Two assumed prices decide it:** $600 for an hour that a crew waits, and $2,500 for a cold joint. With almost any
  fleet nearly the same concrete is poured; what more trucks earn is that crews wait less and fewer joints go cold. A
  business that does not pay for these needs fewer trucks, and with both prices at nothing the best fleet is smaller
  than any that was played. Give your own prices with `--crew-hour` and `--joint-cost`.
- **One number can be held against the country.** With such fleets everywhere, a US truck would carry 6,470 cubic
  yards a year with `punctual` and 5,077 with `nearest`. Producers reported 5,380 for 2023 and between 5,489 and 5,808
  for the four years before. From another of the association's surveys a software vendor quotes 4,937 for 2024 and
  4,403 for 2025. Before it was worked out, a quarter either way of 5,380 was set as the limit. If crews waited for
  nothing, or if joints cost nothing, `punctual` would come to 6,900 or 6,914, beyond that limit.
- **It is still a toy.** No truck is ever in repair here, and no week is busier than its month. A real business needs
  more trucks for both.

The program that plays the days is `crates/fconc-world/examples/fleet_days.rs`. From them
`python3 -I tools/twin/fleet_table.py --check` rebuilds the table.

## Get every load's delivery ticket

A delivery ticket says what was batched, when, for whom and how long it may be used. `load tickets` works all of them out
from what happened to each load:

```sh
fconc load tickets --input fixtures/tickets/morning.json
fconc gym loads --seed 3 --slump-test yes --events yes > /tmp/day.json
fconc load tickets --input /tmp/day.json
```

The first file is an invented morning with five batches. A producer's mix code, 4000-AE, changes its meaning at eight
o'clock, so each ticket names the exact mix design by a digest; a ticket that gives only the code is refused. One load is
turned away and driven to another site. It gets a new ticket but not a new age: its discharge ends 94 minutes after the
water met the cement, and its ticket allows 90. Another batch is divided between two trucks.

The other two commands do the same for a simulated day. Its sites refuse a load only when discharge would begin after 90
minutes, or when the slump is off, so none begins late. Of the 58 loads that were poured, 8 ended later than that. Both
counts are in the answer, because contracts differ in which one the limit is for.

The tickets say what the events say. Nobody checks here whether those are true.

## Check the invoices against the tickets

A concrete producer charges for more than concrete: for small orders, trucks that wait, Saturdays and leftovers. Such
charges are easy to forget. `recon run` holds the invoices and credit memos against the delivery tickets and the
contracts, and lists what does not fit:

```sh
fconc recon run --loads fixtures/tickets/morning.json --billing fixtures/recon/morning.json
```

The loads are those of the invented morning above, a Saturday. One customer pays the prices and most of the extra
charges that a supplier in St. Louis quoted to the state in 2015 (`fixtures/recon/NOTICE.md`). Everything else is made
up, and the bills have mistakes on purpose. For the 30.5 cubic yards that were delivered, customers were charged
$914.00 too little and $60.50 too much:

- **Forgotten.** A load of 6 cubic yards is on no invoice at all: $801.00.
- **Left out.** One bill lacks the charge for a Saturday, $50. Another lacks $30 for half a cubic yard of leftover
  concrete and $6 for a truck that waited 3 minutes longer than is free.
- **An old price.** One load was billed at the price from before June 1, $27 too little.
- **Too much.** A bill is for 8 cubic yards, and the site signed for 7.5.
- **To ask.** A credit of $25 does not say why it was given.

Each item names its tickets, the events with their times, the invoice lines and the credits, and says in words why it
is there. A refused load that was billed and then credited in full is right, and so it is no item. Contracts rarely
say how a part of a minute or a cent is rounded, so an amount counts only if no way of rounding makes it right. What
the records leave open stands under `unsettled`, such as a truck that nobody signed for.

An item is no claim. People decide what to bill, and there may be good reasons for a lower bill. The command reads
simulated loads only. No producer's records have been compared, so nothing here says how much money producers lose in
this way.

## See what a load leaves over

An invoice says what a load brought in, not what was left of it. `recon margin` takes three things off: the materials
that the scale weighed, the hours that the truck was away, and whatever else a batch costs you. It gives the rest for
each batch, each order and each customer:

```sh
fconc recon margin --loads fixtures/recon/plan_loads.json --billing fixtures/recon/plan_billing.json --costs fixtures/recon/plan_costs.json
```

These are three made-up loads at $185.00 a cubic yard. Materials cost $112.00 a cubic yard, and a truck with its driver
$78.00 an hour. The small load also pays for its size and for the time that the truck had to wait:

| Load | Truck back after | Left over | For a cubic yard | For an hour of the truck |
|---|---|---|---|---|
| 8.5 cubic yards | 99 minutes | $491.80 | $57.86 | $298.06 |
| 7 cubic yards | 144 minutes | $323.80 | $46.26 | $134.92 |
| 4 cubic yards | 129 minutes | $267.30 | $66.83 | $124.33 |

By the cubic yard the small load looks like the best of the three. By the hour of its truck it is the worst, and on a
busy day a plant runs out of trucks first. The answer therefore lists orders and customers by the hour, the least first.
On a slack day every load that leaves something over is welcome.

Now the invented Saturday morning, whose bills the section above checks. Its costs are in a file of the same form, with
a price for each material on the batch records:

```sh
fconc recon margin --loads fixtures/tickets/morning.json --billing fixtures/recon/morning.json --costs fixtures/recon/costs.json
fconc recon margin --loads fixtures/tickets/morning.json --billing fixtures/recon/morning.json --costs fixtures/recon/costs.json --revenue agreed
```

- One order had two batches. The first left $246.94. The second was called off after it had been loaded, and lost
  $254.96. The order as a whole cost more than it brought.
- One of the five batches stays open, because nobody wrote down when its truck was done. `not_known` says so, and no
  sum has that batch.
- The other four left $611.99, by what was billed. With `--revenue agreed` the command leaves the invoices aside and
  takes what the contracts say: $729.49. The difference is what those bills left out, charged too much or gave back.

With other prices in the contracts, `agreed` tells what the same loads would have brought under them.

What is left still has to pay for the plant, the office and the owners, so it is no profit. Nobody writes down a truck's
way back; it is taken to last as long as the way out. The command reads simulated loads only. It advises no price and
drops no customer.

## Reconcile measured batch yield

`fconc yield audit --input fixtures/batch/yield_audit.json` compares truck net weight with the summed component
weights and calculates cubic yards using measured and reference concrete densities. It reconciles the loads with
opening stock, receipts, other withdrawals and closing stock for the declared plant, silo and period.
A second, independent weighing of all the cement in the same loads can distinguish scale indication error from actual
overbatch. The optional `calibrations` input also accepts dated multipoint scale checkweights and their uncertainty.
`fixtures/batch/checkweight_audit.json` shows how a supported scale correction changes the inferred cement use.
The report preserves raw indications, flags batches outside calibration support, and exposes disagreement
between the calibrated result and an independent weighing.

## Find out where a plant's cement goes

A concrete plant knows what its delivery tickets say, what its batch scale showed and how full the silo is. The three
never quite agree, and there are several reasons why. `yield causes` says which of them fit a month of records, how
large they are, and which measurement would settle what stays open:

```sh
fconc yield causes --input fixtures/batch/causes.json
```

The plant is simulated. In 43 readings of its silo it used 50,078 lb more cement than its mix designs ask for, $3,756
at $150 a ton. The scale showed 0.64% less than was used (0.54 to 0.75%), and the gap grows with the cement batched.
The scale may show too little, deliveries may be lighter than their tickets, or cement is lost: all of this looks the
same, so each stays `Indeterminate`. The fresh concrete of 42 loads was a little lighter than its batches allow, as if
each cubic yard had 1.2 gallons more water. The range runs from 0.3 to 2.1, too wide to tell.

```sh
fconc yield causes --input fixtures/batch/causes_settled.json
```

Here the same month has two more measurements. Test weights show that the scale reads 0.65 to 0.75% too little. That
explains the pattern, and what is left for the deliveries is too small for these records. It also means that the
batches really got 0.92 to 1.14% more cement than designed, where the scale itself admits 0.38%. And the trucks' water
meters counted water in 21 loads that no ticket names.

A cause is `Shown` only by its own measurement, never by a pattern. How soon a pattern can be seen depends on the
level sensor and on how much cement goes through the silo. Take a silo that holds three days' cement and readings that
are off by 1% of the full silo. A scale error of 0.7% then stands out after 22 readings in two plants of three, and
after 43 in all of them. With readings off by 3%, 43 are enough in three plants of four. Where the silo holds eight
days' cement, 22 good readings show the error in one plant of twelve. Cement that lies 3% lighter in the silo than
assumed is harder to see: 43 good readings show it in half of the busy plants and in a third of the slow ones.
`least_percent` gives this limit for your own records.

Some things fool it. A level sensor that drifts by 3% of the silo in a month looks like a scale that is off. A scale
that shows too much hides deliveries that are short by the same share. And a test of the scale says little about the
days before an adjustment, so the command asks whether there was one.

All of this was tried on simulated plants only, and the errors of their sensors are assumptions. Real cement packs in
a full silo and swells when air is blown in, which shows up as a wrong density. No producer's records have been read.

## Check a simulated load ticket

A purchaser-specified 60-minute ticket has 50 minutes on its physical clock. The remaining trip takes nine minutes,
and the release decision costs another minute. This example reaches the limit exactly:

```bash
./target/debug/fconc load check --stage release --source purchaser --edition C94-21 \
  --valid-until-us 86400000000 --limit-min 60 --at-us 3000000000 \
  --to-discharge-us 540000000 --latency-us 60000000
```

The response gives `remaining_us: "0"`. One additional microsecond refuses release with `FCONC-REF-101`.
Use `--stage discharge` with actual readings to check an observed discharge. A ticket may specify minutes,
revolutions or both. A later clock origin can change the ticket reading while physical age still runs from first
cement–water contact. All inputs here describe a synthetic ticket. The command has no dispatch effect.

## Audit every supplied load limit

`load limits` compares recorded load measurements with every supplied bridge, axle-group, gross, GVWR,
posting, permit and drum constraint. It retains the individual results, so a permissive outer-bridge result
cannot hide a tighter tandem, vehicle rating or route posting.

```bash
fconc load limits --input fixtures/load_limits/bridge_4_axle.json
fconc load limits --input fixtures/load_limits/bridge_5_axle.json
fconc load limits --input fixtures/load_limits/bridge_tie.json
fconc load limits --input fixtures/load_limits/binding_group.json
fconc load limits --input fixtures/load_limits/scoped_permit.json
```

The `fconc.load.limits.v1` document declares units (`lb`, `ft`, `yd3`), vehicle and route context,
the recorded gross components, a `required_constraints` manifest and the supplied constraints. Each
observation has an exact value, absolute uncertainty and evidence reference. Gross adds certified tare,
batch-scale observations, retained material and separately accounted fuel/water, with uncertainties
summed conservatively. Missing evidence remains unknown; nominal density cannot replace measured load.

Bridge calculations preserve the exact raw formula and show how the supplied spacing convention and
nearest-500-lb tie rule produce the binding limit interval. In the worked four-axle, 25-foot case, the
raw result is `176000/3` lb and the rounded limit is 58,500 lb. A recorded 58,600 lb load with ±50 lb
uncertainty is noncompliant. The five-axle, 35-foot case rounds 69,875 lb to 70,000 lb; 69,950 ±50 lb
is compliant with that supplied constraint. The separate tie fixture requires an explicit policy.

All declared requirements must be present. Unknown axle configuration, missing route/rule pins, missing
observations and intervals that cannot establish compliance remain `Indeterminate` and refuse admission
with 103. Evidence-backed permits must cover the vehicle, every declared route segment and the decision
time within a half-open validity window; known scope failures use 104. Contradictory group measurements
also prevent admission, including overlapping groups whose readings cannot describe the same load.
Measured bridge spans must fit one possible axle layout, and repeated drum-volume readings must agree.

The output is a `CompletedAudit` even when a constraint refuses: inspect `verdict`, `admissible` and
`admission_refusal`, together with each constraint's measurements, limits, findings and rounding receipts.
The entire decoded input and its byte digest remain attached. These results cover only the supplied Sim
rules and manifest; they do not authenticate evidence or establish that all applicable law was supplied.
`permission_to_release` is always false.

## Replay load-water adjustments and physical observations

`load adjust` evaluates a supplied order's water-adjustment rules against a measured load while tracking
actual water additions and discharge independently. It exposes cumulative allowances, remaining-binder
limits, mixing obligations and representative sampling through one strict replay command.

```bash
fconc load adjust --input fixtures/adjustment/incremental.json
fconc load adjust --input fixtures/adjustment/partial_discharge.json
fconc load adjust --input fixtures/adjustment/forbidden.json
fconc load adjust --input fixtures/adjustment/single_before_discharge.json
```

The `fconc.load.adjust.v1` document supplies a sourced protocol, independent `measured` and `physical`
starting quantities, and ordered `events`. Protocols support `Forbidden`, `SingleBeforeDischarge` and
`Incremental` modes. Admission checks the authorizer, location, manual or automated channel, inclusive
elapsed-time window, per-increment cap, cumulative allowance, permitted discharge fraction and w/cm
against the remaining cementitious mass.

`admit`, `mixing`, `sample` and `measured_discharge` affect only measured evidence and its obligations.
`actual_add` and `actual_discharge` affect only physical truth. An unauthorized actual addition still changes
physical water and w/cm; it cannot grant measured admission. Mixing counters are cumulative since a named
increment, and representative samples explicitly identify their increment. Identical semantic receipt
retries preserve the original outcome without redosing or discharging again. Conflicting id reuse refuses
107. IDs are nonblank and bounded to 1,024 UTF-8 bytes.

The incremental fixture admits two 5 kg additions, records the required mixing and samples, then discharges
101 kg. Both final states contain 909 kg of load, 90 kg of binder and 45 kg of dosage water, for w/cm
`1/2`; duplicate discharge receipts leave those balances unchanged. The forbidden fixture retains a refused
request and an observed unauthorized hose addition in separate measured and physical histories.

Every event reports its outcome, refusal reason when applicable, and both resulting states. Final output
includes remaining mass, binder, dosage water, physical mobile water, cumulative admitted water, allowance
margins, mixing/sample obligations and immutable receipt identities. All quantities are exact; an empty
load has `wcm: null`. Every physical water source must be quantified, including explicit zero for known
absence; missing sources refuse 198.

A protocol refusal is retained inside a completed audit so subsequent physical observations remain visible.
Top-level success means only that the supplied replay was evaluated, and `permission_to_actuate` is always
false. The episode assumes homogeneous discharge and supports water addition/discharge; it establishes no
source authentication, field qualification, strength prediction or permission to operate equipment.

## Reserve dispatch capacity in simulation

`fconc dispatch reservations --input fixtures/dispatch/reservations.json` replays a supplied schedule of
hard commitments. An allocation can require a pump and several trucks together. A booking succeeds only when
every pool can cover the entire service window. Converting a live option transfers its existing slots to the
order. Another booking can claim an unconverted option's slots at its expiry tick.

In the fixture, the first pour converts and holds three of four trucks and the only pump. The second option
expires. The final queries return one free truck during the first pour, zero free pumps, and all four trucks
during the later window. Exact retries leave these counts unchanged. The command simulates reusable slots
and does not dispatch equipment or calculate fees.

## Schedule complete pours

`fconc dispatch plan --input fixtures/dispatch/plan.json` chooses among supplied trips for each load.
Plant, truck and pump occupancy, frozen bookings, delivery windows and continuity between loads constrain the choice.
The result lists every selected trip and explains each waitlisted pour. On small scenarios an exact search also
returns its best schedule and the difference in served cubic yards. A bounded repair pass retries waitlisted pours
and can move one previously accepted pour while keeping frozen bookings in place. In the example it moves the deck
to later trips, fits the 7 yd³ footing, and raises served volume from 16 yd³ to the exact optimum of 23 yd³.

Use `fconc dispatch plan --input fixtures/dispatch/routes.json` to generate the trips themselves. Supply
plant-to-site travel times, truck shift bounds and batch starts, payload qualifications and service durations.
The result traces departure, site arrival, discharge, washout, plant return and readiness for the next trip.
Generated trips enter the same whole-pour capacity and continuity checks as explicitly timed trips.

In `fixtures/dispatch/ticketed_routes.json`, candidate trips must also meet the supplied order's discharge terms.
The checker retains the original cement–water contact time when a load moves, uses the declared contractual clock,
and requires a matching revolution forecast when the term limits drum turns. Of five timing-feasible starts in
the fixture, one reaches the planned discharge exactly at both limits and is admitted. The result identifies the
term or evidence issue for each withheld alternative.

## Execute a supplied dispatch day

`dispatch simulate` advances the existing finite scheduler through an ordered event scenario. The simulator
owns which batches actually start and which discharge and return phases complete. Orders enter at their
reveal time; planned future work remains distinct from executed Sim history.

```bash
./target/debug/fconc dispatch simulate --input fixtures/dispatch/simulate.json
./target/debug/fconc robot-docs schema FMT-DISPATCH-SIMULATE-OUT-1
```

The scenario includes an initial `fconc.dispatch.plan.v1` snapshot, `until_us`, explicit record and decision
budgets, and ordered events. `release_order` introduces a new pour, `block_resource` adds a supplied capacity
closure, and `cancel_unstarted` withdraws the named pour's unstarted loads. Acquired trips retain their exact
original phase times. Cancellation does not reroute a truck already in flight or dispose of its material.

At a shared timestamp, completed resources release first, all reveals apply in input order, the planner
revalidates the continuation, and new work acquires resources. A cancellation exactly at batch time therefore
prevents that batch. Commitment expiry triggers another decision, and a resource release retries dispatch
while a conflict holds it. The output includes the event trace and its BLAKE3 digest, every planning decision,
execution phases and elapsed times, and separate batched, discharged and returned volumes.

The worked scenario finishes 20 yd³: an initial 8 yd³ pour, a 7 yd³ pour scheduled after a plant outage, and a
newly revealed 5 yd³ order. A separate 8 yd³ order is withdrawn at its planned start and never batches.
If a work limit is reached, exit 4 returns the last complete event tick and its partial physical totals.
`pending_at_us` identifies the first wholly unprocessed tick; it is null on completion. Unexecuted planned
work contributes no discharged volume, and returned volume counts loads whose trucks completed their return,
not returned-concrete inventory.

This is a supplied-input timing and capacity simulation with one native dispatcher. It does not admit
qualified-route schemas, establish load/HOS/quality permission, or implement sealed traffic, policy
qualification, material genealogy or the complete Micro-Drum world. A completed simulation horizon does not
mean every requested order was served.

## Schedule with measured load limits

`dispatch plan` can also require each generated trip to pass supplied measured load limits and its discharge
ticket before scheduling it:

```bash
fconc dispatch plan --input fixtures/dispatch/load_qualified_routes.json
```

The `fconc.dispatch.load-qualified-routes.v1` schema extends the ticketed-route input with `route_segments`
and `load_evidence`. Each route mapping supplies its complete segment sequence. Each evidence entry names
the pour, load, route, truck, batch start and additional site hold, declares the requested volume, and contains
a complete `fconc.load.limits.v1` audit. The audit's vehicle, segment sequence and decision time must match
the generated truck, route and departure. The evidence entry's declared volume must match the requested load;
supplied drum observations must also contain that volume within their uncertainty envelope.

In the fixture, `T-heavy` passes its ticket but exceeds the rounded four-axle bridge limit. `T-ticket` passes
its load audit but exceeds its ticket's revolution limit. `T-ok` passes both checks and is selected for the
8 yd³ pour by the insertion planner, bounded repair pass and exact oracle. Its permit expires exactly at site
arrival, covering the whole loaded outbound interval `[departure, arrival)`. Expiry before arrival withholds
the trip even when the standalone load audit passed at departure.

All three schedulers receive the same qualified alternatives. Neither repair nor the oracle can bring back a
withheld trip. If one required load has no admissible alternative, the whole pour remains waitlisted and its
partial allocation does not consume capacity needed by other orders.

The response retains every original candidate in `load_qualification.candidates`, including candidates refused
by both checks. Each row carries its complete load audit or audit error, binding findings, separate load and
ticket refusal codes, and combined admission result. `ticket_qualification` retains the ticket explanations.
Selected trips carry `load_audit_ref: {pour, load, alternative}`, which identifies the same audit after filtering
changes alternative indices. The full supplied input is retained. Every nested audit's `input_digest` binds the
exact containing dispatch file, identified by `audit_digest_scope: "ContainingDispatchInputFile"`.

These are supplied Sim measurements, rules, permit scopes and ticket forecasts. The command does not authenticate
them, establish observation availability or legal completeness, evaluate driver HOS, or release a truck.
`permission_to_release` remains false. Existing timing-only and ticket-only inputs keep their stated scopes.

## Execute dispatch events with queues and disruptions

The `fconc.dispatch.simulate.routes.v1` mode of `dispatch simulate` takes a route-based planning snapshot,
chooses its insertion or repair schedule, and executes
the selected loads through batching, outbound travel, site queues, discharge, washout, return and turnaround.
Actual phase events determine delivery and truck availability. The report keeps the original proposed trips
beside the actual clocks, including phases that have not happened.

```bash
fconc dispatch simulate --input fixtures/dispatch/simulation.json
fconc dispatch simulate --input fixtures/dispatch/simulation_cancellation.json
```

The `fconc.dispatch.simulate.routes.v1` document contains `snapshot`, `strategy` (`insertion` or `repair`) and `until_us`.
Optional `delays` add explicit service and travel durations per load; `outages` close a complete plant, pump or
truck over a half-open interval; `cancellations` withdraw orders; and `desk_ranks` order simultaneous resource
requests. Completed resources release before same-tick cancellations and new acquisitions. Outages pause the
affected physical phase while preserving its occupied resources.

The first fixture uses small synthetic microsecond clocks to make every transition visible. A plant outage
from 2 to 5 and a delayed outbound journey change the execution order:

| Pour | Proposed batch | Actual batch | Actual discharge | Actual truck ready |
|---|---:|---:|---:|---:|
| alpha, 8 yd³ | 0 | 0 | 8–12 | 17 |
| beta, 7 yd³ | 2 | 7 | 17–21 | 26 |
| gamma, 6 yd³ | 4 | 5 | 13–17 | 22 |

Gamma's lower desk rank wins the plant queue when the outage ends and the pump queue when both waiting loads
become ready. All 21 yd³ are actually delivered. The cancellation fixture keeps 8 yd³ on its original truck
after returning to the plant; the next 7 yd³ never batch because that truck remains occupied. Neither a
cancelled order nor an elapsed planned return time erases concrete custody.

`volume_balance` always partitions requested volume into delivered, retained and unbatched whole cubic yards.
Retained volume includes material still batching, traveling or waiting, as well as returned undelivered loads.
`Complete` means every selected load reached a terminal state; held and cancelled work can still be present.
An event or work limit returns exit 4 with the partial event log and conserved state. `result_digest` identifies
the canonical execution result and policy; `input_digest` separately binds the exact supplied file bytes.
Route-mode output identifies itself as `fconc.dispatch.simulate.routes.report.v1`; the finite revealed-order
mode above retains `fconc.dispatch.simulation-report.v1`. The input and output variants are listed by the
existing `FMT-DISPATCH-SIMULATE-IN-1` and `FMT-DISPATCH-SIMULATE-OUT-1` discovery commands.

The route mode accepts only `fconc.dispatch.routes.v1` snapshots and reports
`TimingAndCapacityOnly` with `permission_to_release: false`. Qualified ticket, measured-load, return and driver
snapshots refuse. Planned shift bounds filter the initial alternatives, but actual delayed phases do not
recheck shift ends, driver hours, discharge terms or legal-load evidence. Sealed traffic models, observed
execution and operational release remain outside this command.

## Check discharge tickets against actual simulated execution

`dispatch simulate` also accepts `fconc.dispatch.simulate.ticketed.v1`. Wrap the existing route simulation
in `simulation` and supply one explicit `tickets` row for every requested load. This mode checks a load
when batching has actually completed and checks it again when the actual pump becomes available.

```bash
fconc dispatch simulate --input fixtures/dispatch/simulation_ticketed_release.json
fconc dispatch simulate --input fixtures/dispatch/simulation_ticketed_queue.json
```

The release fixture adds five minutes to batching. The resulting departure decision occurs at minute 7;
the nominal route predicts discharge at minute 9 against a six-minute term. Refusal 101 keeps all eight
yards at the plant in truck custody. The queue fixture releases beta with a passing six-minute prediction,
then checks again after the actual pump queue: its age is ten minutes against a seven-minute term.
Refusal 102 returns those seven yards without a discharge event. The other fourteen yards are delivered.

Each ticket names its dated C94 edition, source, validity interval, clock anchor and explicit minute and/or
revolution limits. `first_contact` is either the actual `batch_start` or a fixed observed `at_us`; delays,
changed anchors and cancellations never reset an observed contact. The initial execution slice supports
discharge **start** assessment and explicitly refuses finish assessment.

For revolution limits, `readings` declares cumulative `departure_revs`, `arrival_revs` and `discharge_revs`
at the corresponding actual events. A separate `release_forecast` declares additional `to_discharge_revs`
and any future `stated_anchor_revs`. The release time forecast uses the nominal remaining route, opening
time and site hold from the actual departure decision; it does not use future realized delays or pump
queues. Both time and revolution equality pass. Forecasts and actual observations remain visibly separate.

The report uses `fconc.dispatch.simulate.ticketed.report.v1`. It retains all physical transitions, the
complete declared terms and each gate's exact clock, reading, forecast, margin or refusal, with its owning
physical event index. The distinct result digest binds those declarations and decisions, including in a
budget-limited prefix. Refused concrete remains in the conserved material balance and occupies its truck.

This is `TimingCapacityAndSuppliedDischargeTerms` in supplied Sim data, with `permission_to_release: false`.
The wrapper does not authenticate terms or observations, admit measured legal loads or driver hours, or
convert a planned qualified-route snapshot into actual evidence. Those snapshots continue to refuse.

## Check measured loads at actual simulated release

`dispatch simulate` accepts `fconc.dispatch.simulate.load-qualified.v1` to compose measured-load admission with
the existing actual discharge-ticket gates. Its `simulation` field contains the complete ticketed wrapper;
`route_segments` maps each selected route to an ordered segment sequence; `load_evidence` supplies one unchanged
`fconc.load.limits.v1` audit per original pour/load, together with the route, requested volume and observation,
availability and expiry clocks.

```sh
fconc dispatch simulate --input fixtures/dispatch/simulation_load_limits.json
fconc robot-docs schema FMT-DISPATCH-SIMULATE-IN-1
fconc robot-docs schema FMT-DISPATCH-SIMULATE-OUT-1
```

The fixture batches an 8 yd³ load with a five-minute delay. It reaches actual release at minute 7, with nominal
arrival at minute 9. Its ticket and point-in-time load audit pass, but its permit expires at minute 8. The
actual-release check refuses with 104, retains all 8 yd³ at the plant and keeps the truck occupied. No departure
or ready event is invented. Extending that supplied permit through minute 9 admits the boundary: the required
journey interval is half-open, so permit expiry exactly at nominal arrival passes.

Release requires `batch_completed <= observed_at <= available_at <= actual_departure < valid_until`.
The audit decision time, truck, ordered route segments and whole requested volume must match actual selected
execution. Any observed drum-volume envelope must contain that requested volume. The auditor preserves the
supplied gross, axle, bridge, GVWR, posting, permit and drum constraints; it does not infer mass from volume or
rewrite a planned audit's context after a delay. Missing, stale, unavailable or misbound evidence fails closed.
The permit prediction uses nominal outbound duration from actual departure and excludes future realized delays
and outages.

The output schema is `fconc.dispatch.simulate.load-qualified.report.v1`. `load_checks` links each decision to its
owning physical `Held` or `Departed` event and retains actual batch/release clocks, nominal arrival, the original
standalone audit or error, binding findings and refusal. Ticket and load checks are independent: a passing ticket
can share a `Held` event with a refused load check. Event and work limits retain only committed checks and
conserve all completed material, including a load stopped while awaiting release.

`input_digest` binds the complete containing file and every nested audit; `load_audit_digest_scope` makes that
binding explicit. A separate canonical `result_digest` covers normalized declarations and execution, remaining
stable under source whitespace or object-member reordering. The report declares
`TimingCapacitySuppliedDischargeTermsAndActualReleaseLoadLimits` with `permission_to_release: false`.
Observation availability, freshness, legal rules and permit authority remain supplied Sim declarations.
This does not establish the eventual actual journey's legality, authenticated sources, complete route law,
driver HOS, returned-lot disposition or operational release, and does not close BD-021/BD-022.

## Recheck driver hours against actual execution

Driver-qualified simulation composes discharge tickets, measured-load admission and driver hours while
tracking the driver's actual occupancy. The same driver cannot serve two trucks concurrently and remains
attached until the truck is actually ready or custody is explicitly resolved.

```sh
fconc dispatch simulate --input fixtures/dispatch/simulation_driver_hours.json
```

This fixture starts with eight minutes left in the driver's fourteen-hour driving window. Nominal
two-minute batching plus two-minute outbound driving pass at the initial decision. A five-minute actual
batching delay moves departure to minute seven; the new two-minute next-leg forecast would finish at
minute nine. Driver admission therefore refuses **105**, while ticket and measured-load checks both pass.
All **eight yd³** stay on the truck at the plant, with the driver still occupied.

The input `fconc.dispatch.simulate.driver-qualified.v1` wraps the complete load-qualified simulation
and adds initial observed driver clocks, explicit staffed availability and per-load driver/truck/route
assignments. Admission is checked at batching, actual departure and return-driving start. If a return
cannot start, `DriverHeld` keeps the truck and driver at the site; completed deliveries remain delivered,
and undisposed concrete remains retained.

Reports preserve event-owned checks, effective clocks, independent HOS audits, excluded future short-haul
claims and final observed occupancy. Predictions use only the nominal next driving leg. Future realized
disruptions and planned rest cannot manufacture admission; later actual driving overruns remain visible.
This supplied Sim mode confers no operational release authority or automatic relief/rest policy.

## Connect dispatch outcomes to economic exposures

`dispatch economics` executes the route scenario and derives an additive loss lifecycle from its actual
events. Supply explicit terms for every requested load, including waitlisted work, along with the project,
covered period, monetary basis, discount curve and any actual payment records.

```bash
fconc dispatch economics --input fixtures/dispatch/economics.json
fconc dispatch economics --input fixtures/dispatch/economics_cancellation.json
fconc dispatch economics --input fixtures/dispatch/economics_ticketed_queue.json
fconc dispatch economics --input fixtures/dispatch/economics_load_installments.json
fconc dispatch economics --input fixtures/dispatch/economics_driver_installments.json
fconc robot-docs schema FMT-DISPATCH-ECONOMICS-OUT-1
```

Each requested load recognizes a service obligation. Actual discharge completion determines its delay
charge; cancelled or unserved work uses the corresponding supplied contract charge. A separate returned-material
obligation begins only when batching actually starts. Delivery releases that obligation, while an actual
retained return values the material still in truck custody. The same economic identity survives price,
schedule and execution changes. Actual cash comes only from explicit dated payments. Full settlement closes the exposure; an explicit
installment records cash and separately values the unpaid balance while preserving its identity.

The first fixture supplies a USD 2026 contract charging $3 per minute of late completion. Its expected
physical finish times are 12, 21 and 17 minutes against promises at 8, 12 and 16 minutes: $12 + $27 + $3
in service consequences. The first obligation then settles with a separately supplied $10 payment.

| Expected accounting result | Delivery-delay fixture | Cancellation fixture |
|---|---:|---:|
| Final contractual loss before cash settlement | $42 | $26 |
| Actual supplied cash | $10 | $9 |
| Settlement residual | −$2 | −$1 |
| Remaining open liability | $30 | $16 |

The cancellation fixture retains eight yards on the truck. Its $10 service consequence and $16 material
consequence remain distinct; the $9 payment settles service only. Valuing or settling returned material
never clears the physical custody record.

Driver-qualified economic replay preserves a practical distinction: delivery, payment and truck readiness
are separate events. If a delivered truck cannot start its return because of driver hours, its material
exposure remains released and valid service installments can settle, while the driver and truck stay held
at the site. If undelivered concrete is stranded, its material exposure remains unresolved until an actual
implemented final outcome. Payments never dispose of concrete, free a driver or advance the observed
physical clock. The `economics_driver_installments.json` fixture exercises the delivered-but-stranded case.

That fixture delivers 8 yd³ and holds the truck and driver at minute 14. A $10 installment at minute 15
records an explicit $25 unpaid estimate, followed by $27 final cash at minute 20. Its supplied discount
curve gives $30.10 cash present value, $4 settlement residual and zero remaining liability. Financial
settlement leaves the driver occupied and the observed physical clock at minute 14.

The nested `simulation` can also use the ticketed, measured-load-qualified or driver-qualified wrapper. Economics then consumes the same internally
checked execution and binds its complete ticket checks and terms. The queue fixture produces $12 and $3
of service delay for the two delivered loads, $100 of unserved service for beta, and $14 for its retained
seven yards: $129 of open liability and zero cash. These consequences arise from the actual `Held` and
`Retained` events; a refusal code is not a separate priced loss.

Optional `contract.partial_payments` records use the full payment fields plus `remaining_quanta`, an exact
valuation of the unpaid loss excluding the recorded cash. Installments require actual finalized outcomes;
a zero remainder stays open until a later final settlement. Cash identities are globally unique, each
load/component has distinct payment dates, and its final settlement follows every installment.

The load-and-installments fixture holds eight yards when a permit expires before nominal arrival. It
records a $30 service installment with an $80 remainder at minute 10, a $5 material installment with a
$10 remainder at minute 12, and a $90 final service payment at minute 20. Under its explicit discount
curve, $125 cash has PV $103.40; the open material liability has PV $8.80. Accounted PV is exactly
$112.20, with zero reconciliation residual. None of these payments clears the retained truck.

The output includes the underlying execution, every exposure and causal posting, applied and deferred
full/partial payments, and exact PV reconciliation. Amounts preserve monetary quanta and rational discounting. The
supplied positive discount knots use exact linear interpolation with no extrapolation.

Partial execution retains unresolved obligations and defers payments outside its safe event prefix.
An unresolved obligation keeps its supplied initial valuation until an implemented outcome event; elapsed
time alone does not supply a new mark. These are explicit additive loss contracts, with no revenue, profit,
calibrated policy score, sealed valuation or operational release claim.

## Replan dispatch through disruptions and partial-pour recovery

`dispatch replan` evaluates a supplied timetable followed by up to 32 complete finite-scenario revisions.
The initial selection names every pour and its selected load/alternative identities; explicitly waitlisted
pours use `trips: null`. Each revision supplies its own decision time, freeze horizon and optional explicit
frozen load identities. The initial timetable is verified before any revision is applied.

```bash
cargo run --locked -p fconc-cli -- dispatch replan --input fixtures/dispatch/replan.json
cargo run --locked -p fconc-cli -- dispatch replan --input fixtures/dispatch/replan_recovery.json
```

Started and completed trips preserve their exact original phases even when later snapshots remove their
offered alternatives. Imminent and explicitly frozen trips also retain their commitments. Unfrozen future
loads can move to another plant or truck; changes report both the old and replacement trips. A partially
delivered pour with no feasible continuation is held with its history and remaining resource occupancy
intact, and can resume when a later revision restores a viable continuation.

The outage fixture reroutes the second deck load around plant downtime and admits another pour exactly
when the first truck returns. Its three revisions retain 24 yd³ of complete-pour service while discharged
volume advances from 0 to 16 to 24 yd³. The recovery fixture first holds an 8 yd³ partial delivery, then
recovers all 24 yd³ of planned service without double-booking the retained truck.

Reports distinguish `complete_pour_yd3` from `discharged_yd3`, and include frozen reasons, holds, waitlist
reasons, warm starts, changes and search-limit flags. Conflicting retained capacity withholds new dispatch.
Search exhaustion is reported as a limit, never an infeasibility proof. A withdrawn future start does not
become executed history merely because its scheduled time has passed.

These finite replay examples use `fconc.dispatch.plan.v1` alternatives. Commitments describe downtime and other work, excluding retained trips that the
replanner books itself. Checkpoints are produced internally during this replay and cannot be supplied by
the caller. Results describe timing and capacity on a supplied Sim timetable, not authenticated execution
or permission to dispatch.

## Keep load qualification through rolling revisions

Use qualified replay when revised measurements, route permits and discharge-ticket terms must remain
binding throughout the schedule:

```bash
fconc dispatch replan --input fixtures/dispatch/qualified_replan.json
```

The fixture starts with two 8 yd³ loads. Its first revision holds the second load after revised weight
evidence fails, preserving the first truck's started work and occupancy. The next revision restores a
qualified second load at a later start, and the final revision retains both completed loads after all
current alternatives and load-evidence entries have been removed.

The outer schema is `fconc.dispatch.qualified-replan.v1`. Its `initial` snapshot and every revision's `scenario` must
use `fconc.dispatch.load-qualified-routes.v1`, `return-qualified-routes.v1` or `driver-qualified-routes.v1`, including
the complete ticket and measured-load evidence. The initial selection must name alternatives that passed both checks.
Each revision regenerates the applicable candidates and applies the same qualification before replanning; a finite or
ticket-only snapshot is rejected in this mode.

A tentative trip that loses qualification can move to a qualified alternative. A started, imminent or
explicitly frozen trip retains its exact history and remaining occupied capacity when revised evidence
withholds it, and the affected pour is held. A later valid continuation can recover the held pour through
the controller's private checkpoint. Elapsed time cannot turn an unconfirmed withdrawn start into a delivery.

Only identities from the verified initial selection or an internally verified prior checkpoint can regenerate
past starts. Ordinary new candidates remain subject to the current decision clock. Current evidence must
match the regenerated candidates, including retained history and valid future alternatives.

Audit references identify both the candidate and its snapshot. Historical admitting evidence remains attached
to the original trip, while current eligibility is reported separately. Each snapshot has a tagged initial or
revision identity and a digest over recursively key-sorted JSON; the outer `input_digest` still binds the exact
replay file bytes. All per-candidate refusals and complete supplied audit inputs remain inspectable.

The entire replay is bounded before qualification by 8,192 attempted candidate combinations, 32,768 supplied
constraints and 131,072 counted evidence items, in addition to the 32-revision and 4 MiB input limits. The scope
is supplied Sim ticket and load checks at each snapshot, with `permission_to_release: false`. Evidence
authentication, complete route-law discovery, driver HOS and operational dispatch remain outside this replay.

## Track returned concrete through delivery, reuse and cleanup

`load returns` replays returned material as conserved lots with their original source load, job, truck,
first-contact clock, physical water and carrying cost. A split consumes its parent and creates explicit
children. Reassignment preserves material age and requires an independently accepting order; actual delivery
checks the stored acceptance again. Fresh reuse, stabilization, secondary-product and reclaim destinations
are recorded material contributions, with explicit destination authority.

```bash
fconc load returns --input fixtures/returns/lifecycle.json
fconc robot-docs schema FMT-LOAD-RETURNS-IN-1
```

The worked fixture starts with **10,000 kg** of returned concrete, including **1,000 kg** of physical water,
on one truck. It partitions the lot into **3,000 kg** accepted and delivered to another order, **2,000 kg**
contributed to an authorized fresh batch, and **5,000 kg** retained for cleanup. An attempt to reuse the final
lot one microsecond after its inherited freshness deadline is refused. A subsequent permitted disposal
records that material, a separate **200 kg** external wash-water inflow and handoff, and the original-job
charge. The supplied costs are **$1,000** of conserved carrying value and **$75** of additional incurred
charges; these remain separate from revenue and cash settlement. Retrying three events adds no material,
charges or authority consumption.

Expiry does not create salvage, free the truck or consume a lot. Missing source reuse authority quarantines
the material for permitted reclaim or disposal. All active split descendants still aboard the same truck
share cumulative drum-turn observations, including valid observations on refused actions. A destination's
quantity allowance is shared across descendants; delivery does not spend an accepted assignment twice.
Disposal requires an explicit evidenced charge to the source job, including a supplied zero when applicable.

The input schema is `fconc.load.returns.v1`. Exact quantities are integer microgram strings, density is a
supplied exact rational, and carrying cost uses rational monetary quanta on one declared currency, price-year
and delivery basis. The output includes event outcomes, immutable genealogy, remaining truck custody,
authority usage, original-job charges and independent mass, contained-water and carrying-cost balances.
The replay admits one opening residual per source load and one opening source per truck; it does not mix
different source-relative drum counters. A named destination clock anchor must already be observed and
consistent with recorded material readings.

A day may have many partly emptied trucks, such as the fourteen of the next file:

```bash
fconc load returns --input fixtures/returns/busy_day.json
```

Each part of a split load carries an exact share of its cost. The shares of many loads may have no common denominator
that fits the command's exact numbers. Then the two cost totals are rounded, load by load, to a whole millionth of the
currency, and `cost_totals_rounded` appears among the balances. The cost of each lot stays exact, and the two totals
still add up to what came in.

New returns can enter after the opening snapshot through explicit `receive` events:

```bash
fconc load returns --input fixtures/returns/intake.json
fconc dispatch replan --input fixtures/dispatch/return_intake_replan.json
```

Each event carries a complete returned-lot declaration, including its original source, job, first contact,
reading and freshness bounds. Incoming mass, physical water and carrying cost remain separate from the
opening balance. A receipt cannot capture the same source twice under another name, and a truck cannot
receive a second source while old returned material remains aboard. Expired material still occupies the
truck. The rolling example receives **5,000 kg** after an empty opening snapshot, withholds new batching,
then admits **8 yd³** only after a recorded permitted disposal. An invalid intake refuses the containing
replay instead of treating the truck as empty.

This is a bounded supplied-input Sim audit with `permission_to_release: false`. It does not authenticate
purchasers or permits, model a complete blended batch or processing yield, predict recovered-product quality,
post an operational ledger, evaluate driver HOS or authorize field release.

## Keep occupied return trucks out of new dispatch

Returned material now also constrains `dispatch plan`. The schema `fconc.dispatch.return-qualified-routes.v1`
adds a complete `returned_inventory` replay to the existing ticket and measured-load route inputs. Its final
inventory clock must exactly match the planning decision, and source truck identities must match registered
individual trucks. An explicit empty `opening_lots` array represents a supplied empty inventory while keeping
the same qualification schema and every ticket/load check; omitting the array is an input error.

```bash
fconc dispatch plan --input fixtures/dispatch/return_qualified_routes.json
fconc dispatch plan --input fixtures/dispatch/return_cleared_routes.json
```

In the first fixture, one truck fails measured-load checks, a second fails its ticket, and the otherwise
eligible truck still holds **5,000 kg** of expired, quarantined return stock. All three scheduling paths
therefore waitlist the pour and serve **0 yd³**. The second fixture adds an explicitly permitted disposal
charged to the original job. That removes the return-custody exclusion, allowing the otherwise qualified
truck to serve **8 yd³**. Partial disposal, an unpermitted cleanup or merely advancing past material expiry
cannot create an empty truck.

The result keeps every original candidate's independent custody, load and ticket verdicts, plus their combined
decision. Selected trips link to both load and return audits by stable identities. The full return replay and
per-truck active lot witnesses remain inspectable and bound to the containing input file's exact-byte digest.
Insertion, repair and the exact comparator all use the same filtered candidates.

This decision snapshot assumes no future cleanup time. Recorded clearance removes the custody exclusion;
ordinary route, shift and booking constraints still apply. It does not imply travel back to the plant,
authenticated inventory completeness or operational permission. The qualified rolling replay accepts this
schema with the continuous inventory transcript described below.

## Audit driver hours from complete supplied histories

`driver clocks` evaluates one driver's recorded history and proposed duties against the supported **2025
federal property-carrier** profile. It reports exact clocks at the decision and at the proposed end, with
historical violations kept separate from future admission.

```bash
fconc driver clocks --input fixtures/hos/driver_clocks_ordinary.json
fconc driver clocks --input fixtures/hos/driver_clocks_short_haul.json
```

The `fconc.driver.clocks.v1` input identifies the driver, decision, normal reporting location, rule source and
edition, coverage, carrier's 60/7 or 70/8 cycle, and designated 24-hour day boundary. Every duty segment has
exact microsecond endpoints, a status and evidence reference. Segments must partition the complete coverage;
unknown history remains unknown. The rule thresholds are fixed in the engine:

| Clock | Supported ordinary property-carrier rule |
|---|---|
| Daily rest | 10 consecutive hours off duty/sleeper before the next driving window |
| Daily driving | At most 11 hours within that window |
| Elapsed window | No driving beyond 14 hours after coming on duty |
| Driving interruption | 30 consecutive non-driving minutes before driving beyond 8 accumulated hours |
| Cumulative duty | 60 hours in 7 or 70 hours in 8 designated carrier days; ordinary restart after 34 consecutive hours off duty |

The implementation follows the supplied-rule scope of [49 CFR Part 395, 2025 edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol5/xhtml/CFR-2025-title49-vol5-part395.html).
It treats carrier days as designated 24-hour periods, independently of civil-midnight daylight-saving changes.
Ordinary breaks may combine non-driving statuses, including other on-duty work. A separately reported
ready-mix waiting claim requires the specific qualifying location and no other work.

Short-haul eligibility requires supported reporting-location radius, return/release and retained-record
declarations. Radius means **air miles**, not road miles. A failed short-haul claim can still pass under
independently established ordinary rules. Construction-materials 24-hour restart eligibility is separately
checked against its supplied scope, primary use, active-site, placarding and applicable radius evidence.
Neither exception removes the other applicable clocks. Unsupported editions, missing support and planned
violations retain refusal **105** in the completed audit.

The result is a supplied Sim calculation: `permission_to_release` remains false. It authenticates no source,
does not determine the governing jurisdiction, and does not implement split-sleeper extensions, emergency
or adverse-condition relief, or a general intrastate rule engine.

## Staff complete route schedules with jointly checked drivers

The `fconc.dispatch.driver-qualified-routes.v1` schema extends return-qualified planning with `driver_clocks`
and `driver_assignments`. It retains all ticket, measured-load and returned-custody checks.

```bash
fconc dispatch plan --input fixtures/dispatch/driver_qualified_routes.json
```

Each roster entry supplies a complete clock and explicit available intervals that are already recorded as
on-duty time. Each assignment binds one driver to an original generated timing by pour, load, route, truck,
batch start and added site hold. Missing bindings withhold affected schedules; duplicate, unmatched or
rewritten identities refuse. This version uses one supplied driver per generated timing.

The planner derives driving from both the outbound and return route legs. The driver remains occupied
through batching, waiting, unloading, washout, return and turnaround. Only declared available on-duty
intervals can be replaced; fixed work and recorded rest remain intact. It invents no off-duty gaps.
Already fixed future driving must independently pass its baseline audit; proposed trips cannot repair
missing eligibility evidence for that fixed work.

Insertion, repair and the exact small-instance comparator evaluate complete chronological driver schedules.
Two trips on different trucks cannot double-book the same driver or each independently spend that driver's
remaining hours. A repair can change a prior assignment even when no truck, plant or pump conflicts.

`driver_qualification` keeps the original candidate bindings and baseline audits. Every reported schedule
has its own `driver_schedule` with assignments, reconstructed duty clocks and findings; selected trips name
their driver and link to that audit. Snapshot checks can be continued through the qualified rolling replay.

## Keep staffed dispatch and returned custody continuous across revisions

```bash
fconc dispatch replan --input fixtures/dispatch/driver_qualified_replan.json
```

The worked replay starts with a two-load, **16 yd³** pour. At the first revision, the lead truck has already
started and a new load restriction holds the remaining trip. The next revision recovers the pour with a later
second trip; the final revision records both completed trips. The first driver's elapsed work survives every
revision, including the held partial pour. Each result exposes the actual reconstructed clock for a separate
`driver clocks` audit, alongside the original driver, ticket, load and custody references.

The outer schema remains `fconc.dispatch.qualified-replan.v1`. Its initial snapshot chooses load-, return-, or
driver-qualified routes, and every revision keeps that same schema. A staffed revision supplies a complete
clock whose elapsed duty, radius and evidence match the previous verified timetable through the **new**
decision time. It may change the future suffix and explicitly available on-duty windows. An elapsed driving
interval cannot become rest, an existing driver cannot disappear, and a clock cannot jump beyond the preceding
coverage. Started trips retain their original driver and every driving phase; held future starts remain
unconfirmed. Warm starts and repair searches check cumulative driver hours and overlapping assignments together.

Returned inventory keeps the original opening lots, monetary basis and complete event prefix. Append explicit
receives, disposal, delivery or other supported lifecycle events, finishing at the new decision time.
Only a valid complete disposition frees the occupied truck; deleting a lot or an earlier event does not.
Object-key reordering is harmless, while event reordering and backdating are rejected. Newly returned loads
enter through their own conserved receipts; adding them to a later opening-lot array is rejected.

All of these results remain supplied-input Sim calculations with `permission_to_release: false`. They do not
authenticate driver records, inventory completeness, legal applicability or operational execution.

## Compare a paid reservation with a firm job

`fconc market reserve --input fixtures/market/reservation.json` compares two uses of a 100 yd³ plant window.
In the example, taking the option collects $600 immediately and records $0 of delivered concrete revenue.
An award credits that payment against the delivery invoice and yields a projected $6,000 margin. Expiry frees
the entire window and leaves $1,600 including salvage. The competing firm job yields $4,000.

The two choices have equal expected margin at an award probability of exactly 6/11. At 50% the firm job wins
($4,000 versus $3,800). At 60% the reservation wins ($4,240 versus $4,000). The example's probabilities,
prices and costs are supplied assumptions.

## Find a least-cost dry raw-meal blend

`fconc rawmix solve --input fixtures/rawmix/finite.json` selects dry tonnes from stockpiled lots, enforcing
LSF, silica modulus and alumina modulus windows across every supplied joint assay. Positive denominator floors
prevent an empty oxide denominator from satisfying a modulus. The result includes lot draws, the achieved
chemistry of each member and an exact dual lower bound on cost. An impossible blend returns refusal 454
with the participating constraint rows. If the pivot budget expires after a feasible draw is found, exit 4
returns that draw, its verified cost, a lower bound and the remaining gap. If no feasible draw was verified,
exit 4 returns refusal 451.

The worked example needs 100 dry tonnes. The first assay alone allows 50 tonnes from each lot for $1,200.
Satisfying both assays requires 25 tonnes of limestone and 75 tonnes of corrective for a minimum of $1,300
in the example's nominal USD basis. The calculation describes the supplied pre-fuel assay members.

A quarry usually has more to mix. `fixtures/rawmix/five_lots.json` blends limestone, marl, clay, sand and iron ore
so that three weekly assays at two decimals all stay inside their windows. The exact numbers on the way to such an
answer outgrow 38 digits, so a second solver counts with whole numbers of any length and takes the same steps. Its
answer is checked against the original constraints like any other. An answer that itself needs more than 38 digits
is written out in full; `about_t` and `about_usd` always give the tonnes and the cost to three decimals.

Another program has judged the solver. `xtask check-solve` takes 100 made-up raw mixes and concretes that have a least
cost, and twenty that no recipe meets, and compares each answer with that of HiGHS, an open solver that computes in
rounded numbers. HiGHS answers rows that a Python script wrote out by itself. Then come twenty small problems of each
of six kinds on which rounding goes wrong: two limits that miss each other by a trillionth, rows that are nearly the
same twice, coefficients below 10⁻¹². A simplex on Python's fractions proved their answers, and the solver has to give
exactly those. HiGHS misses 33 of them.

For independently bounded assays, use `fixtures/rawmix/outer_box.json`. The solver checks the limiting
oxide combinations for each modulus and denominator and reports their exact ranges. A failure applies to
the declared outer box. Correlated physical assays can occupy a smaller, feasible region inside it.

To audit an existing recipe, run `fconc rawmix check --input fixtures/rawmix/finite.json --recipe fixtures/rawmix/recipe.json`.
The supplied 50/50 recipe costs $1,200 and fails the second assay's upper LSF limit. The report shows the signed
slack of each constraint. Passing all constraints establishes feasibility. To reverify optimality, pass the saved
JSON response from `rawmix solve` as the recipe. The checker binds it to the original scenario bytes and rechecks
the primal draws, objective and dual multipliers independently. It also accepts an interrupted solve's
saved result and checks the draw, cost, lower bound and gap against the original lots and assay constraints.

## Find the raw mix for a wanted clinker

`rawmix solve` keeps the feed inside its windows. A kiln wants its clinker inside them, and the fuel's ash joins on
the way. `rawmix clinker` counts it in and finds the cheapest mix for each choice of fuel.

```sh
fconc rawmix clinker --input fixtures/rawmix/clinker.json
```

The file has the five materials of the kiln in Alabama as the plant analyzed them in three months of 2006 and 2007.
The thesis keeps their names secret, so they are called by what they look like. Stocks and prices are made up. The
clinker is to have a lime saturation of 94 to 98, and one recipe has to do for all three months.

- **The fuel decides the feed.** With Kentucky coal a tonne of clinker takes 1,518 kg of dry feed for $9.81: 72%
  quarry stone, 21% high-grade stone, 4% of what looks like coal ash, 2% like steel slag and 1% sand. To give a
  clinker of 94.0 in July, that feed has a lime saturation of 96.9. Gas brings no ash. The kiln then has to buy its
  clay and iron and more good lime with it, and the same clinker costs $11.02.
- **One recipe for all is dearer.** For April 2006 alone it would cost $8.35 with Kentucky coal, for July $8.64 and
  for April 2007 $8.85. That is what it is worth to know the stone before it is ground.
- **Every limit has its price.** Letting the alumina ratio go to 1.8 instead of 1.7 saves $0.99 a tonne, and a lime
  saturation of 93 instead of 94 saves $0.06. Each price comes from working the recipe out again.
- **If there is no mix, it says what is in the way:** the limits that clash, and how far each of them alone would have
  to give.

It also keeps limits on the clinker's magnesia and alkalis and on the feed's sulfur and chloride. The answer is exact
for the numbers in the file and has been compared with no plant's recipe; the thesis prints none. A cheapest recipe
lies on its limits, so leave room for sampling and weighing. Whether the feed can be ground and burned it does not
say.

## Calculate kiln reactions and batch water

`fconc kiln clinker` accepts the dry-clinker CaO and MgO percentages. For each oxide, supply the residual-carbonate equivalent and the noncarbonate contribution on that same basis. Select `h3` for the process factor or `carbonate-model` for the physical reaction terms. To start from a weighed feed, use `kiln calcine` with a separate conversion fraction for each mineral and a capture fraction for the generated gas.

```bash
fconc kiln calcine --calcite-kg 100.0869 --magnesite-kg 0 \
  --calcite-extent 1 --magnesite-extent 0 --capture-fraction 0.5
fconc batch water --cementitious-kg 400 --metered-kg 160 --ice-kg 0 \
  --admixture-water-kg 0 --wash-water-kg 0 --wash-solids-kg 0 \
  --aggregates 1000:0.04:0.02 --uptake immediate --events 'bind:10'
```

The first example releases 44.0095 kg of process CO₂ and splits it equally between stack and modeled storage. In the second, 1,000 kg of oven-dry aggregate at 4% moisture and 2% absorption contributes 20 kg to dosage water. The batch starts with 180 kg of dosage water and a w/cm of 0.45. Binding 10 kg leaves 170 kg mobile and preserves the dosage ratio. Use `--uptake delayed` and an event such as `uptake:1:6` to transfer 6 kg to an undersaturated first aggregate lot. Field additions use `field:record:authority:kg` and contribute once per distinct record.

## Tell what a fuel's ash does to the clinker

Coal, coke and tires leave their ash in the clinker. Ash is mostly silica, alumina and iron, so a kiln that changes
its fuel needs a feed with more or less lime.

```sh
fconc kiln ash --input fixtures/kiln/ash.json
```

The file gives the kiln's feed, its heat for a tonne of clinker and five choices of fuel. Lime saturation compares the
lime with what silica, alumina and iron can bind; here the feed has 100.5. Kentucky coal leaves 14.1 kg of ash in a
tonne of clinker and brings its saturation down to 97.5. Coal from the Powder River leaves 10.3 kg, and its ash has so
much lime that the clinker keeps 99.6. Natural gas leaves nothing. For a clinker of 95 the feed needs 97.9 with
Kentucky coal, but only 95.0 with gas.

Coke depends on its ash. Half coal and half of a coke with next to no ash leave 7.3 kg. With a coke of 11% ash, such
as a kiln in Alabama burned, it is 15.1 kg, more than with coal alone.

- **The coals are U.S. averages.** The table has eleven coals by state and rank, and petroleum coke. Heat and ash are
  what the middle power plant got in 2025, from EIA. What a coal's ash holds comes from USGS's samples of beds in the
  counties that sold it. For West Virginia and North Dakota these cover only part of the tons. Kilns do not report
  where their coal is from. If you have an analysis of your own fuel, give that, above all for coke.
- **It was held against thirteen burns at one kiln.** Two theses print the feed, the fuels and the clinker of a plant
  in Alabama, with tires, plastics, wood, litter and railway ties among the fuels. The feed's own saturation lies 6.3
  points above the clinker's on average. With the ash, the rule is 2.0 points too high at the heat that the plant's
  rates give, and 0.1 too low at the heat usual for U.S. dry kilns. Nothing was fitted.
- **It did not tell one burn from the next.** Without its average the rule is off by 2.5 points. The kiln kept its
  clinker so nearly alike that naming the mean every time would be off by only 1.0. So the burns agree with the size
  of the effect, but they do not show that the difference between two fuels is told right. That rests on adding up.
- **Potassium does tell the burns apart.** Give the feed's potassium and sodium, and the answer has the clinker's
  alkalis. In the thirteen burns 96 to 99% of the potassium told was found in the clinker, and the rule follows it
  from burn to burn. Sodium was too little and too roughly measured to say.
- **It leaves things out.** Dust that leaves the kiln is richer in lime than the feed, and sulfur circles inside. The
  phases are Bogue's, a rule of thumb.

`from_ash` is the lime and magnesia that came with the ash and gave off no carbon dioxide; `kiln clinker` asks for
them. `python3 -I tools/twin/clinker_table.py --check` rebuilds the table in seconds from the files in
`archive/twin/clinker/`. The table names their sources, and `burns.csv` the pages of the theses.

## Work out what a kiln line burns

How much fuel does a sixth preheater stage save, or a tighter kiln inlet, or drier fuel? `kiln line` works a whole
line out, from the raw meal through the preheater, the calciner and the kiln to the cooler, and compares changes to
it.

```sh
fconc kiln line --input fixtures/kiln/line.json
```

The file starts from a line of the table, a European reference plant with five stages and coal. A tonne of its clinker
takes 3.161 GJ of fuel, counted by the lower heating value. Of that, 1,745 MJ go into making clinker of the meal, 607
leave with the exhaust gas, 344 with the cooler's waste air, 72 with the clinker, and 391 through the walls.

| Change | MJ for a tonne of clinker |
|---|---|
| A sixth stage | −56 |
| One stage less | +87 |
| 100 kg of cold air leaking into the tower | +23 |
| One point more oxygen in the gas | +20 |
| A cooler that brings the clinker out 50 °C colder | −92 |
| A fifth of the calciner's fuel is water | +35 |

You can give your own line instead: how well each cyclone catches, leaks, meal, fuels, oxygen, temperatures, losses.
The answer has the temperature of each stage, the gas and its carbon dioxide, the hot air and all flows of heat.

- **Fuel is never an input.** It follows from the heat that each substance holds, by the tables of the U.S. Geological
  Survey (for two phases of the clinker, by a paper of 2020), and from the balance of every part. The cooler has one
  number of its own, found from the clinker's temperature behind it.
- **Four lines to compare with.** Two programs had worked out the reference plant at 3.197 and 3.135 GJ; this one
  tells 3.161 and 3.173. A plant in Brazil was measured at 3.183, and it tells 3.184. A plant in Ethiopia was measured
  at 3.417, and it tells 3.518.
- **The stages come out as the European reference document has them:** about 60 MJ less with a sixth, 90 more with
  four and 250 more with three; here 56, 87 and 241.
- **The parts are worse than the sum.** At the two measured plants the exhaust held 133 and 155 MJ more than told. The
  cooler's waste air held 90 less in Brazil and 134 more in Ethiopia. The program puts 23 to 28% of the fuel into the
  kiln, where the sources have 38 to 40%. So use it to compare changes, and not to split the fuel.
- **What you give stays as you gave it.** A sixth stage also needs more power for the fan, and a hotter calciner may
  leak more. The program does not know that. It leaves out alkalis, chlorine and a gas bypass.

`python3 -I tools/twin/kiln_line.py --check` works everything out a second time, in whole numbers like the program,
and rebuilds the table. `archive/twin/kiln_line/lines.json` has the four lines with their sources, and says for each
what was not printed and had to be assumed.

## Choose when the kiln has its overhaul

Once a year a cement kiln stands for some weeks to be repaired. Until it runs again, the plant sells from stock.

```sh
fconc kiln year --input fixtures/kiln_year/cold_region.json
fconc kiln year --input fixtures/kiln_year/warm_region.json
fconc robot-docs kiln year
```

A file describes the plant: what the kiln makes on a day without a stop, how long the overhaul takes, what the clinker
store and the cement silos hold, what the mills grind, and the sales of each month. The first plant sells with the
season of Michigan. Its overhaul takes 28 days, and the file asks about 5 April. The program plays the plant day by
day through 200 made-up years, with each week as the start.

| The overhaul begins on | Cement that the stock could not give, tons a year | In one year of ten more than |
|---|---|---|
| 8 January, the best | 29,174 | 82,236 |
| 5 April | 75,019 | 152,120 |
| 18 June | 98,011 | 172,370 |

- **Any week from Christmas to the end of February is about as good.** `nearly_as_good` lists them.
- **In winter the overhaul costs almost nothing.** Without any overhaul the plant would still be 28,743 tons short.
  The kiln makes enough in a year, 985,169 tons of clinker where 920,000 are needed, but in winter the stores are full
  and in autumn they are empty.
- **A larger store helps more than a better date.** With twice the clinker store the best date leaves 15,152 tons
  short, and with three times the store 5 April costs hardly more than January: 15,286 tons against 13,130.
- **Where the season is weak, the date hardly matters.** The second plant sells about the same all year. All 52 weeks
  stand in its `nearly_as_good`, so the repair crew or the price of power may decide.
- **Two things in the played years are real.** The kiln stops as one at Catskill, New York, did from 2003 to 2008, by
  the hours in its filings to EPA; `runs_percent` makes these stops longer or shorter. Sales miss the plan as 18
  regions missed the same month of the year before, from the counts of the U.S. Geological Survey.
- **One plant misses its plan by more than a region.** So `one_plant` plays the years again. Sales then also miss as the
  kilns of single plants missed what their region made, 1,050 years of a plant from their reports to EPA. That has the
  kilns' own trouble in it and is more than sales miss by, so your plant should lie between the two answers. Much more is
  short, 55,866 tons at the best start and 96,397 from 5 April. But the better week and the larger store save about as
  much as before.
- **It does not tell when real kilns stand.** In Michigan they make the least clinker in April, and not in January.
  Larger stores could be the reason, but no source here tells what they hold. A simple rule, that kilns stand when
  this needs the smallest store, was tried on the regions and missed by 13 and 26 days in the median. To say "in the
  middle of February" everywhere missed by 6 and 10. So the command is for your own plant, and no plant has been held
  against it.
- **What is left out:** bought clinker, ships, prices, frost, and mills that fail. Cement that the stock could not give
  is not always a lost sale.

The U.S. Geological Survey counted 124 kilns at 93 plants in 2019, so many plants have more than one. With
`tons_per_day_each` in the file, a number for each of up to five kilns, the command also lays their overhauls in turn
and apart, and it plays the dates in `starts_each`:

```sh
fconc kiln year --input fixtures/kiln_year/two_kilns_florida.json
fconc kiln year --input fixtures/kiln_year/two_kilns_michigan.json
```

Both files hold one plant with two kilns and little storage, which sells 900,000 tons a year. Only the season differs.

| The two overhauls | Short with Florida's season, tons a year | With Michigan's |
|---|---|---|
| together, in the best week | 30,863 | 61,012 |
| one right after the other | 21,714 | 61,012 |
| half a year apart | 16,038 | 93,309 |
| each in its own best week | 14,670 | 61,012 |
| from 8 January and from 5 February, as both files say | 38,187 | 61,012 |

- **The same two dates are the best plan in one place and the worst of these in the other.** In a northern winter the
  sales are so low that the stores last with both kilns standing. In Florida winter sells like summer. There one kiln
  should run while the other stands, and the stores need time to fill again between the two overhauls.
- **Storage decides how much this is worth.** With three times the clinker store the first four ways lie within a
  thousand tons of each other in Florida, and only January and February stay a bad choice.
- **What is assumed:** each kiln stops for itself, by its own part of the one record. What a crew costs that comes twice
  is not counted. The search for each kiln's own week moves one kiln at a time. In three plants for which all pairs of
  weeks were tried it came within 12 tons of the best pair.

`python3 -I tools/twin/kiln_year_table.py --check` rebuilds the real part from the tables of kiln stops, of stock and of plants.
`crates/fconc-world/reference/kiln_year.py` works the command out a second time.

## See whether the stock lasts from today on

`kiln year` finds a week that is good every year. But a plant lives in one year, with the stock that it has today. Can
the overhaul still wait until April? Will the cement last until the kiln is back? Is the ship with clinker worth it?

```sh
fconc kiln stock --input fixtures/kiln_stock/before_the_season.json
fconc kiln stock --input fixtures/kiln_stock/in_the_overhaul.json
fconc kiln stock --input fixtures/kiln_stock/one_of_two_stands.json
fconc robot-docs kiln stock
```

The file has the plant, what is in its stores today, whether the kiln runs, and what is planned: the overhaul, the
sales and the clinker that has been bought. The program plays the next 365 days 1,000 times. The first file is the plant
of the last section on 8 February, with 45,000 tons of clinker and 30,000 of cement. It has missed January, and its
overhaul is planned for 5 April.

| The overhaul begins on | Plays of 1,000 in which cement ran short | Tons short in the mean | In one play of ten more than |
|---|---|---|---|
| 15 February | 615 | 38,023 | 99,968 |
| 5 April, as planned | 833 | 79,863 | 156,296 |
| not at all | 580 | 32,879 | 89,033 |

- **Begin at once.** Up to 22 February the day hardly matters. Every week after that costs more. `twin cost` puts
  dollars on the missing tons with `--tons-not-made`.
- **The gap comes long after its cause.** With the overhaul in April a tenth of the plays have run short by 11 June and
  half of them by 2 August.
- **`plan.stock` is there to be compared with your own count.** At the end of May one play in ten has less than 12,260
  tons of cement and clinker, and half have less than 43,686. If you count less than the first number, something goes
  worse than planned, and it is time to play again from there.
- **Bought clinker helps only when there is room for it.** The second plant is in the third week of an overhaul of five
  and has a ship with 30,000 tons on 28 June. With the ship 206 of the plays run short, without it 946, most of them
  within two weeks.
- **On what day must a ship come?** The first file has `clinker_offered`: a ship with 30,000 tons that could still be
  bought. `offered` tries it on today and every seventh day after. On any day from 19 April to 13 September it does
  about the same, and at best 54,069 tons are short instead of 79,863. So in these five months price and freight may
  decide. Up to 15 March the ship changes nothing, because the store is full, and in December the season is over.
- **A late overhaul only looks good.** From 10 January on it costs nothing in these 365 days. But 61,645 tons are left
  at their end and not 115,217, so the gap comes in the next season: `left_tons` tells it.
- **The count of plays is not a chance.** The kiln's stops and the misses of sales are real, as in the last section,
  but one plant's sales miss the plan by more than those of a whole region. `one_plant` plays with more, and your plant
  should lie between the two. The first one is then 99,630 tons short with the overhaul as planned and 64,591 with the
  one from 15 February. The second runs short in 326 plays instead of 206.
- **Sales decide, and hardly the stops of the kiln.** If every plan of sales held, the second plant would never run
  short. With the stops of another kiln, at Glens Falls, New York, it runs short in 224 plays instead of 206.
- **How far do the misses of some years hold for others?** What 18 regions sold from 2015 to 2023 lay for 90 to 94%
  within the range that the years up to 2014 give for eight cases in ten. The other way round it was only 54 to 59%,
  because sales have not fallen since 2015 as they did from 2007 to 2010. The command plays with both.
- **Must the second kiln follow the first?** The third plant has two kilns and Florida's season. One kiln is in its
  overhaul until 21 February, and the other is planned to begin the day after: 23,541 tons are short in the mean. In
  `moves` each kiln's overhaul is moved while the others stay. If it begins on 5 April, 16,250 tons are short, and on
  2 August 8,483, because the stores have filled again; after that it hardly changes. So it pays to wait, if the
  kiln's brick lasts that long, which the command can't know.
- **What is left out:** what a crew would do when stock runs low, clinker that grinds otherwise than the plant's own,
  ships that come late, mills that fail, and prices. No plant has been held against it.

`crates/fconc-world/reference/kiln_stock.py` works the command out a second time, and `tools/twin/test_kiln_stock.py`
tries the misses on years that they do not come from.

## Work out the CO2 of a plant's kilns

A US cement plant that reports its greenhouse gases works them out by a federal rule, 40 CFR 98. `kiln carbon` does
these sums from a year of the plant's own records: clinker and its lime month by month, dust, raw materials and fuels.

```sh
fconc kiln carbon --input fixtures/kiln_carbon/average_dry_kiln.json
fconc kiln carbon --input fixtures/kiln_carbon/two_kilns.json
fconc robot-docs kiln carbon
```

The first file is a kiln that makes 907,029 tons of clinker a year. It burns what US dry kilns burned for a ton in
2023, by the count of the U.S. Geological Survey. What its clinker is made of and how much raw material it takes are
assumed. The answer is in metric tons:

| CO2 | Tons |
|---|---|
| from the raw materials, nearly all limestone | 492,931 |
| from the fuels | 282,486 |
| together | 775,418 |
| for each ton of clinker | 0.855 |
| for each ton of cement | 0.777 |

- **The stone gives off 63.6% of it**, and no other fuel changes that. One point less clinker in the cement saves
  8,530 tons.
- **How that compares.** EPA has published what plants gave off that measured their stacks in 2019. For a ton of clinker
  a quarter of them stayed under 0.787, half under 0.838, and a quarter went over 0.934.
- **What the plant did not measure** stands in `assumed`, with what one point of it changes. The rule lets a plant take
  0.2% for the organic carbon in its raw materials. One point more adds 51,550 tons. One point of lime that never was
  limestone, which the rule lets a plant leave out, takes 7,120 tons away.
- **The CO2 of biomass is told apart**, 12,747 tons here. It comes from 24% of the CO2 of the tires and 60% of that of
  the municipal waste, as the rule has it.

The second file is an invented plant with two kilns:

- The CO2 of the north kiln was measured in its stack: 812,451 tons, 1.1% less than the sums give. The measured number
  is the one that counts, and a large gap between the two would say that one of them is wrong.
- The south kiln has no such instrument, and by its rated heat the rule counts it as large. For some fuels the rule
  then wants more than its own tables, and `still_wanted` names what is missing: the measured carbon of the petroleum
  coke and the measured heat of the gas.
- `report` lists the numbers that the rule asks for and that these records can give, each with its paragraph.

Methane and nitrous oxide are told as their own masses, and nothing is turned into CO2-equivalents. Power, the quarry
and all transport are left out, so 0.777 is not the footprint of a product. Nobody has checked the records, and the
answer is no report to EPA: it does not say that a plant meets the rule, which also tells how to sample and weigh.

`python3 -I tools/twin/carbon_table.py --check` reads the rule's numbers out of its text again.
`crates/fconc-world/reference/kiln_carbon.py` works the command out a second time.

## Choose the hours for grinding

The mills take more than half of a cement plant's electricity, and they do not have to run all the time, because they
fill silos. Where the price changes by the hour, a mill with hours to spare can wait for the cheap ones.

```sh
fconc mill hours --input fixtures/mill/hours.json
fconc mill hours --input fixtures/mill/hours_repair.json
fconc robot-docs mill hours
```

The file has a mill of 130 tons an hour, its silo, and for each of the next 48 hours a price and what leaves the silo.
The prices are real, from the south of California on two days in April 2026, and below zero around noon. The mill has to
run 63% of the time. The answer names the 28 hours in which it should run. Power and two starts then cost $301.10. A
crew that runs it until the silo is full pays $2,580.55, but has 5,920 tons in the silo at the end instead of 3,320.
With that counted, the plan saves $120.42. No other choice of hours costs less. In the second file the mill has to stand
for eight hours.

What would that have saved over two years? `mill year` runs a mill on each hour's price from January 2025 to December
2026, with breakdowns.

```sh
fconc mill year --busy-percent 60
fconc mill year
fconc mill year --busy-percent 90
fconc mill year --area north
```

| The mill has to run | Until the silo is full, $ a MWh | Planned from the published prices | Saved |
|---|---|---|---|
| 60% of the time | 34.61 | 27.44 | 20.7% |
| 75% | 34.10 | 30.33 | 11.0% |
| 90% | 33.83 | 32.81 | 3.0% |

The table is for the area of Southern California Edison. In the north, where Pacific Gas and Electric delivers, the
saving at 75% is 7.1%.

- **Spare hours decide, and not the silo.** With a silo that lasts one day instead of three or seven, the plan saves
  about as much, but the silo runs empty now and then.
- **Tomorrow's prices are enough.** They come out in the afternoon before. The plan takes every later day to be like the
  mean of the past two weeks. Had it known all prices, it would have saved 11.9% instead of 11.0%.
- **It holds all year.** At 75% the plan saved 11% in both years, and between two and five dollars a MWh in each of the
  eight quarters. From April to June that was 20% and 26%, because power was cheap then anyway, and otherwise 7 to 13%.
- **A fixed timetable is not worth it here.** Standing at the same dear hours every day saves 0.4% at 75%, and costs
  4.4% more at 90%, because each start costs something too.
- **These are not a plant's bills.** They are wholesale prices of the energy alone. A plant also pays for the wires and
  often for its highest load of the month (the next section), and most plants do not buy at these prices. The cost of a
  start ($200) and the breakdowns (one in 100 hours of running, six hours long) are assumed. If the mill breaks every 40
  hours, the plan saves 7.5%.
- **Real plants do shift their mills.** The one at Cupertino in California took 9 MW less in the dear hours of August
  2009 than at night, by its raw mills and its quarry (Berkeley Lab, 2010). A trial at a South African plant in 2010
  found that it depends on how reliable the mills are and on how much cement is wanted.

`python3 -I tools/twin/power_table.py --check` rebuilds the prices from the files of the California ISO, if they are on
the machine, and `--fetch` gets them. `crates/fconc-world/reference/mill_hours.py` works both commands out a second
time.

## Avoid the charge for the highest load

Many tariffs also charge a plant for its highest load of the month, and more if it came in the dear hours of the day.
Then one hour of a mill on one evening costs as much as many days of its electricity, and the rest of that month's
evenings add nothing. So the question is no longer in which hours to run, but in which months to run in the dear hours
at all, and how empty the silo has to be for that.

```sh
fconc mill bill --input fixtures/mill/bill.json
fconc robot-docs mill bill
```

The tariff in the file is a real one: the City of Riverside, California, for large customers at high voltage in 2027.
The mill is made up. It takes 6,000 kW, has to run 75% of the time and fills a silo that lasts for three days. Its first
hour in a month's on-peak time adds $50,460 to that month's bill, the first mid-peak hour $25,200 and the first
off-peak hour $12,660.

| How the mill is run | A year costs | Saved | Hours on-peak |
|---|---|---|---|
| Until the silo is full, whatever the hour | $5,460,848 | | 896 |
| Never on-peak, else with a full silo | $4,721,905 | 13.5% | 0 |
| By the cheapest rule there is | $4,661,192 | 14.6% | 0.1 |

- **Standing in the dear hours does nearly all of it.** Only 1,194 hours of the year are on-peak, and a silo of three
  days easily lasts through four or six of them. The mill then starts 356 times a year, and not 125 times.
- **The cheapest rule also runs less at the middle price**: 1,545 hours instead of 2,057. It still pays that charge in
  every month, because at 75% the off-peak hours are not enough.
- **`run_if_silo_holds` is the rule for the crew.** On the first on-peak afternoon of July it says to start only if the
  silo has less than 2.3 hours of sales left. On the month's last one it says never: a month's charge for one afternoon
  is too much. The first mid-peak morning of the month is another matter: there the limit is 47 hours.
- **The mill breaks at random**, once in 100 hours of running, for six hours on average. The program does not play that
  with dice. It works back from the year's last hour and weighs every content of the silo, so the answer is the exact
  mean, and no other rule that cannot foresee a breakdown costs less.
- **What is left out:** the plant's other load. If that is highest at other times than the mill, the mill adds less to
  the bill than told here. Two mills share one charge, and the command works out one. Taxes, fixed fees and rules that
  keep last summer's highest load for a year are not in it. No plant's bill has been held against it.

`crates/fconc-world/reference/mill_bill.py` works it out a second time, and `tools/twin/test_mill_bill.py` holds that
program to a sum over every breakdown of short spans and to plays with drawn luck.

## See which federal rules bind a plant

Rules change, and so does what is known about them. `reg binding` tells which federal rules a US cement plant, or a
ready-mixed concrete plant, is under on a day: limits on what its kiln gives off, the yearly greenhouse gas report,
silica dust, drivers' hours and scrap tires as fuel. It asks for two days, the one in question (`--valid`) and the one
on which that was known (`--record`).

```sh
fconc reg binding --site 1300095 --kiln-begun 1970-05-01 --kiln-modified no --valid 2014-06-30 --record 2012-01-01
fconc reg binding --site 1300095 --kiln-begun 1970-05-01 --kiln-modified no --valid 2014-06-30 --record 2014-06-30
fconc reg binding --site 1300095 --valid 2026-12-25 --record 2026-12-25
fconc reg binding --site ready-mix --valid 2026-12-25 --record 2026-12-25
```

The first two ask about the same day in June 2014 at the plant in Mason City, Iowa, for a kiln begun in 1970:

| What the kiln may give off | As known at the start of 2012 | As known on the day itself |
|---|---|---|
| Dust | 0.04 pounds a ton of clinker | 0.30 pounds a ton of dry feed |
| Mercury | 55 pounds a million tons of clinker | no limit yet |
| Hydrocarbons | 24 parts in a million | no limit yet |
| Hydrogen chloride | 3 parts in a million | no limit yet |

In February 2013 EPA had raised the limit on dust to 0.07 pounds and given old kilns two more years for all four. Who
planned in 2012 could not know that, and `--record` keeps it out of the answer.

- **Every rule comes with its documents:** the words, the address and a digest of the text, from the Federal Register.
- **It asks for what it does not know.** The third command names no day on which the kiln was begun. The answer for
  many limits is then `Indeterminate`, and `needs` says which option would settle it. `--rule ID` shows one rule and
  all documents on it.
- **A proposal binds nobody** and stands under `watch`. EPA proposed in 2025 to end the greenhouse gas report. It is
  still due; the one for 2025 was put off twice, to March 10, 2027.
- **Cement and concrete plants have different limits on silica dust.** Ready-mixed concrete is under OSHA's 50
  micrograms in a cubic metre since 2018. Cement plants count as mines. A court stayed the mines' new limit of 50 in
  April 2025, and the one of 1973, about 100, goes on.
- **It never says that a plant complies.** Permits and states can ask for more, and neither is in it. Nor are the
  limits for kilns that burn waste, or the duties to monitor. This is no legal advice.

The rules were written down from the Federal Register first and then compared with the yearly printed editions of the
Code of Federal Regulations. `python3 -I tools/twin/rules_table.py --check` rebuilds the table, and `python3 -I
tools/twin/test_rules_table.py` repeats the comparison. The registry is `registries/regulatory_status.toml`.

## Follow a rule from proposal to repeal

A rule can be published and not yet in force, in force and stayed by a court, or stayed and about to be changed. Its
stage alone does not tell what counts. `reg status` follows twelve federal rules, laws and standards that touch cement
and concrete. For any day it tells how far each had got, what was pending, and what binds because of it:

```sh
fconc reg status --instrument mine-silica-2024 --valid 2026-12-28 --record 2026-12-28
fconc reg status --instrument carbon-capture-credit --valid 2027-06-01 --record 2026-12-28 --if-final 2025-17923 --from 2027-06-01
fconc reg status --valid 2026-12-28 --record 2026-12-28
```

The last one shows all twelve. Some of them on December 28, 2026:

| | Stage | What moved it, or may | What binds |
|---|---|---|---|
| The mines' silica rule of 2024, for cement plants too | final, its day taken back | stayed by a court, not enforced, changes proposed | the older limit |
| EPA's yearly greenhouse gas report | in force | its end is proposed; the report on 2025 is due March 10, 2027 | the report |
| Scrap tires burned in kilns | in force | old piles may count as fuel as they are | collected tires are fuel, old piles only when shredded |
| ASTM C94 for concrete on offshore platforms | in force | the edition of 2024 is proposed | the edition of 2007 |
| Buy America, federally funded building | in force | a new wording of the rules around it | precast concrete, but not cement or wet concrete |
| The tax credit for storing carbon dioxide | in force | EPA may end the reports that it rests on | the credit |

- **A proposal binds nobody.** It stands under `watch`, with the condition that it would end.
- **You can ask what a proposal would do.** The second command takes EPA's plan to end its greenhouse gas reports for
  final from June 1, 2027. Whoever stores carbon dioxide without raising oil then has only the tax office's safe harbor
  left, and nobody knows yet whether EPA will open the reporting system that it needs. Storage that raises oil keeps
  another way, an ISO standard. The answer is marked as a supposition.
- **A later document can change the answer for an earlier day.** In early April 2025 the mines' new silica limit was to
  bind from April 8, 2026. A court and MSHA have changed that since, and `--record` shows either state of knowledge.
- **It says what would have to be known.** Which edition of ASTM C94 counts on land hangs on the contract or the
  building code, so that answer is `Indeterminate`.
- **Every fact has its document,** with the words and a digest. One has none: the later versions of the rules behind
  concrete's environmental declarations could not be stored, and their `source` is null.

It says what documents say, never whether a plant complies, and it is no legal advice. The registry is
`registries/regulatory_instruments.toml`; `python3 -I tools/twin/status_table.py --check` rebuilds the table from it.

## Tell which safety agency a workplace is under

A cement plant counts as a mine in American safety law. The concrete plant beside it does not, even on the same land.
Two agencies share the work, MSHA for mines and OSHA for the rest, and they drew the line in an agreement in 1979.
`reg jurisdiction` reads that agreement for each workplace of a site:

```sh
fconc reg jurisdiction --facts fixtures/regulatory/workplaces.json
fconc reg jurisdiction --facts fixtures/regulatory/workplaces.json --valid 2026-12-25 --record 2026-12-25
```

The file has ten places of an invented company:

| Place | Agency | By |
|---|---|---|
| Quarry, and the crusher in it | MSHA | Appendix A |
| Kiln line and finish mills | MSHA | B.6.a |
| Concrete batch plant on the quarry's land | OSHA | B.6.b |
| The conveyor that brings stone to its stockpile | MSHA | Appendix A |
| Its mixer and truck yard | OSHA | Appendix A |
| Cement terminal in the harbor | OSHA | B.6.b |
| Silos for sale beside the kiln; a slag mill in town | open | B.8 |
| A terminal of which nobody told where it lies | open | a fact is missing |

- **Every answer has the clause and its words,** copied from OSHA's own page of the agreement.
- **It checks what somebody believes.** The file holds the batch plant on the quarry's land to be MSHA's (`agency_named`).
  `agrees` is false there: batch plants are OSHA's "whether or not located on mine property".
- **The agency decides the limit on silica dust.** The second command adds the federal limits of a day. On December 25,
  2026, the kiln line has the mines' limit of 1973, about 100 micrograms in a cubic metre, and the truck yard OSHA's 50.
- **What the agreement leaves open stays open.** It names cement terminals away from mine property only. For the others
  the answer has the paragraph that says who settles it.
- **Owners and industry codes are refused.** They decide nothing, and a cement company's concrete plant is under OSHA like
  any other.
- **MSHA's own list fits.** None of its 99 working cement sites is named as a terminal; eleven that were are abandoned.
  All 30 working sites named after ready-mix are sand or stone pits.

It reads an agreement and decides nothing. The agencies can settle a doubtful site between them, a state can run its own
program in place of OSHA's, and work on a construction site has another rule for silica. This is no legal advice.
`python3 -I tools/twin/agreement_table.py --check` copies the clauses out of the stored page again.

## See what inspectors found at a cement plant

`twin air` prints what EPA, the states and local agencies recorded about the air at each cement plant: full
inspections, stack tests with their results, violations, orders and penalties. It comes from the ICIS-Air file that
EPA's ECHO site published on December 20, 2026.

```sh
fconc twin air
fconc twin air --state TX
fconc twin air --id 0300256
```

All but five plants have a record, and four of those five are quarries. The stacks passed 8,465 tests and failed 269.
The agencies entered 663 high-priority violations, and settlements came to $56.9 million in penalties.

- **A record is no ranking.** Agencies differ in what they test and report, so more entries can mean closer watching.
- **A violation is an agency's entry.** It is not a court's finding.
- **A shared penalty shows in full at each plant it covers.** The national sum counts it once.
- **Some links were made by hand.** Seven records carry a registry id that EPA links to no plant here, or the code of
  another trade. Each lies in the plant's county and bears its operator's name.

`python3 -I tools/twin/air_table.py --check` rebuilds the table from the lines of EPA's file, and
`python3 -I tools/twin/test_air_table.py` counts everything again. `xtask check-snap` runs both.

## See how a kiln really stops and starts

`twin stops` shows how often two cement kilns stopped, for how long, and how they came back. They stood in New York,
and their owners had to report every hour to EPA: Catskill's from 2003 to 2010, and Glens Falls' each May to September
until 2018. We found no other public record of a cement kiln by the hour.

```sh
fconc twin stops
fconc twin stops --hours 48
fconc twin stops --year 2005
fconc twin stops --plant 3000585
```

The two kilns stopped 427 times in 58,221 and 60,960 hours of record. Most stops were short: 128 lasted an hour or two,
and 73 lasted two days or more. After about one start in four the kiln stood again within a day.

- **The longer a kiln stood, the longer it took to come back.** After a stop of an hour or two, Catskill's gas flow was
  at nine tenths of its level 9 hours after the start, in the middle of 43 cases. After two days or more it took 18
  hours. For Glens Falls it was 4 and 20 hours. So a stop costs more than the hours that the kiln stands.
- **The longest stops came with the slump.** All six of known length that lasted a month or more began in 2009 or 2010,
  when little cement was sold. `slump` says how many of the stops did. Glens Falls also stood through nearly all of July
  2002, where its record opens, and since when is not known.
- **Two kilns are not the country.** Glens Falls ran 73.7% of the hours of 2010 to 2018, and US stacks with one kiln
  71.9% on average, by their greenhouse gas reports. But its hourly record is of its good months. It ran 87.5% of May
  to September and only 63.7% of the rest of the year, which no hourly record shows.
- **The filings do not say why a kiln stopped.** A breakdown, an overhaul and a full silo look alike.
- **Gas is not clinker.** A kiln that is being heated burns fuel and makes none, and counts as running.
- **`--plant` has the yearly hours of a plant's kiln stacks from 2010 to 2023,** where they have a CO₂ monitor.

`python3 -I tools/twin/stops_table.py --check` rebuilds the table from the hours in the repository. For both kilns they
add up to the totals that the plants stated in the same filings. The filings themselves are not in the repository,
because they name people. `--fetch` gets them from EPA again.

## Compare a real kiln and real columns with physics

`twin heat` shows what FrankenSim, a physics solver, worked out in three dimensions for two real highway columns and two
real cement kilns, beside what was measured there.

```sh
fconc twin heat
fconc twin heat --case austin-column-8
fconc twin heat --case austin-column-9
fconc twin heat --case kiln-mugher
```

- **Two columns in Austin, Texas,** placed in November and December 2010 with thermometers cast into them. 32 of these
  worked. The solver got the mix, the shape, the temperature at placing and the weather of those days, and no
  thermometer. It comes out too cold:

  | At the most, °F | Column 8, measured | computed | Column 9, measured | computed |
  |---|---|---|---|---|
  | In the centre | 143.6 | 123.7 | 151.7 | 134.9 |
  | The centre above the corner | 80.7 | 60.2 | 89.1 | 68.9 |

  Both errors are on the unsafe side, so do not pass a limit on temperature or on that difference with these figures.
  ConcreteWorks, the program that Texas uses, is as far off with the same inputs. For a pour of your own ask
  `twin pour`, which reckons from 60 measured pours and says how far off it may be.
- **What decides the centre is the heat in the cement.** `what_moves_it` solves each column again with one input a tenth
  higher or lower. A tenth more heat in each pound of cement and fly ash warms the peak of column 8 by 7.3 °F, and a
  tenth more pounds by 6.5. Placing the concrete 5 °F cooler takes 4.8 °F off the peak. A tenth more wind or sunlight,
  or concrete that conducts heat a tenth better, moves it by 1 °F or less. So before a thick pour have the heat of your
  own cement measured. The solver took it from a formula, and no other single input comes near the 20 °F that are missing.
- **Strength comes earlier than computed.** By its real temperature the concrete 9 inches inside column 8's south face
  was at 3,000 psi after 24.7 hours, by the computed one after 33.9. At one corner of column 9 it was 1.4 hours
  later. Both hours read the cylinders of that concrete at its equivalent age. No core was tested.
- **A kiln from end to end:** gas, bed, brick and shell. Nobody publishes how much lining a kiln has left, so it was
  fitted to the measured shell of one kiln (Elizabeth, Brazil). Another kiln (Mugher, Ethiopia) was then computed with
  that lining. Its shell comes out 82 °C too cold on average, and 277 °C instead of 405 °C where it is hottest. The
  model does not predict a kiln whose shell nobody has scanned.

The solver is a program apart, [`workers/fsim/`](workers/fsim/), with its equations in
[`CONTRACT.md`](workers/fsim/CONTRACT.md) and [`KILN.md`](workers/fsim/KILN.md). It needs
[FrankenSim](https://github.com/Dicklesworthstone/frankensim) in the folder beside this one, so its solutions are kept
under `archive/twin/fsim/`. `python3 -I tools/twin/heat_table.py --check` works out every error from them again, and
refuses if a file of the solver has changed since. Two numpy programs solve the same cases and agree with FrankenSim
within half a degree Fahrenheit at every thermometer and a tenth of a degree Celsius along both kilns:

```sh
cd workers/fsim   # both need numpy
python3 reference/kiln1d.py cases/kiln-mugher.json --fit cases/kiln-elizabeth.json
python3 reference/section2d.py cases/austin-column-8.json --sun 0.45
```

## List the real US cement plants

`twin plants` prints the plants of the national twin. They come from public files kept in this repository: MSHA's mine
file and quarterly hours, EPA's facility registry, the kiln CO₂ reported to EPA for 2023, EPA's 2023 emissions
inventory, and USGS's 2023 yearbook. Nothing is estimated here.

```sh
fconc twin plants --state TX
fconc twin plants --id 2300284
fconc twin plants --id 0800159
fconc robot-docs schema FMT-TWIN-PLANTS-OUT-1
```

The first command lists 12 Texas sites. `--id` shows one plant in full: its mill hours by quarter, its EPA links with
the evidence for each, the line of the source file behind every cell, and the distance to every other plant. Ste.
Genevieve, Missouri, reported 2,960,358.3 tonnes of cement-process CO₂ for 2023, and its nearest neighbour, Selma, is
10.4 km away in a straight line.

`co2_2023_check` holds that report against the workbook that EPA published later. The workbook adds methane and nitrous
oxide as CO₂ and shows 2,966,781 tonnes; the three figures from EPA's interface give the same, and so do those of the
other 90 plants. The two ids name the claim and its check, each with its source file, row and time, in
`archive/twin/kiln_claims.json`. Both figures come from the plant's own report. So the match shows that the figure was
read correctly, and nobody has measured it a second time.

The third command shows Tampa, Florida, which only grinds and sent no kiln report. `kiln_search` says what that is
worth: EPA has reports from 91 of the 93 plants with kilns that USGS counts. So a missing report speaks against a kiln
without proving that there is none, and it is not a report of zero tonnes. Cantera Espinosa, Puerto Rico, did report
zero: it has a kiln, which stood cold all year.

The table has 100 plants. MSHA codes 99 of them as cement. It codes the 100th, Newberry, Florida, as crushed limestone,
but Newberry reported 806,015.6 tonnes from its kiln. All 91 kiln reports of 2023 are accounted for: 88 belong to plants
in the table and 3 to plants that have since closed.

USGS counts clinker plants too, district by district, from its own survey and without naming them. Its 93 plants agree
with these 91 reports in 17 of 19 districts. It has one more plant in Illinois and one more in Florida, and the table
shows both gaps: USGS also counts idle plants that could restart within six months, but no source says that this is why.
EPA's own history has one candidate in each: Dixon, Illinois, last reported for 2020, and Brooksville North, Florida, for
2016.

The two sources also check each other's tonnes. The kilns reported 0.850 tonnes of CO₂ per tonne of USGS's clinker. The
limestone gives up about 0.527 of that, and the remaining 0.323 is the heat of 3.3 GJ per tonne on petroleum coke or 3.7
on coal. The best kilns need about 3.3, so the sum closes with little to spare. `xtask check-twin-close` repeats it. By
district it is less certain: Florida's 0.715 leaves 2.1 GJ if coal gave the heat and 3.7 if natural gas gave all of it.
Every Florida kiln lists coal among its fuels, and EPA publishes no fuel amounts for a kiln with a CO₂ monitor.

`--id` shows every kiln stack that had a CO₂ monitor in 2023: its running hours, its CO₂ by quarter, the part from
biomass and the fuels in the plant's own words. At Mitchell, Indiana, a gas-fired fourth kiln was monitored from 23
April 2023 and ran 4,888 hours. Tijeras, New Mexico, burned coal and gas; Lebec, California, burned pistachio shells
with its coke. There are 123 such stacks, and 119 of them ran. `co2_by_year_t` goes back to 2010, but a rise in it can
be a new monitor rather than more clinker.

| Field | What it means |
| --- | --- |
| `kiln` | `observed` for the 87 plants that reported kiln CO₂ above zero for 2023. `none reported` is not proof that a plant has none; one plant in Puerto Rico filed a report of 0. |
| `position` | `disputed` for 12 plants where every place EPA gives is more than 5 km from MSHA's; `position_doubt_m` gives the gap. |
| `shown_as` | `quarry` for 4 sites that MSHA codes as cement and types as quarries, with almost no mill hours. |
| `stands` | Where the plant is: EPA's registered site, mostly its center, or MSHA's point for the 6 plants that EPA has no site for. MSHA gives one point for a whole mine, up to 44 km from the plant. Distances, weather and hauls start here. |
| `metres` | A straight line on the ground, never longer than the road. |

`--id` also lists what EPA's 2023 inventory holds for the plant: up to ten pollutants, in the file's own digits. The 87
kilns together put out 97,942 short tons of nitrogen oxides and 2,962 lb of mercury that year. EPA flags some rows as
outliers, and the table keeps the flag and its limit: Ste. Genevieve's 311 tons of dust (PM10) are marked `High` against
300. 93 plants have an inventory record; the other 7 show none, which is not zero.

Mill hours measure activity, not tonnes. No plant publishes its clinker or cement output, so the table has none for a plant.

`python3 -I tools/twin/plant_table.py --check` rebuilds the table and compares it byte for byte.
`python3 -I tools/twin/test_plant_table.py` traces its cells to the source lines. `xtask check-twin-table` runs both.

## See who owned a cement plant, and when

`twin owners` tells which company was behind each US cement plant on any day since the end of 1994. The names and days
come from the Mine Safety and Health Administration (MSHA), which writes down who controls and who runs each mine and
mill. The U.S. Geological Survey (USGS) tells of sales in its yearbooks, and the days were held against all of these.

```sh
fconc twin owners
fconc twin owners --as-of 2015-07-09
fconc twin owners --as-of 2015-07-10
fconc twin owners --id 1300125
fconc twin owners --company lafarge
```

The first command lists the companies of today with their plants. The next two are the day before and the day of the
merger of Holcim and Lafarge: Holcim goes from 9 plants to 16. The fourth is the plant in Davenport, Iowa. It went from
Martin Marietta to Lafarge in 1983, was Holcim's for eight days in July 2015, then Summit's, and has been Quikrete's
since February 2025. The last finds every plant that a company with "lafarge" in its name ever controlled or ran.

- **A third of the days are off by more than a month.** USGS tells of 60 sales in which control of a plant or a
  company passed, with 146 changes of owner. MSHA's day lies in the time that USGS gives for 83 of them, within 31
  days of it for 101, and within a year for 131. It is further off for 7, and at 8 the change never shows. `record`
  has these counts, and `--id` shows each sale of a plant with the Survey's own words and page.
- **Large takeovers come late.** Cemex bought Southdown at the end of September 2000, and eight of the twelve plants
  stand under Southdown until some time in 2001 or 2002. The merger of Argos and Summit stands a year too early: USGS has
  it completed in 2024, and MSHA on 12 January 2023.
- **A partner's share mostly does not show.** Of 13 changes in which only a partner's share in a plant was sold, MSHA
  has 3 within a year and 9 never. So one name does not mean one owner.
- **There are about as many plants as USGS counted.** In each of 15 years from 1994 to 2025 the two are at most 4 apart
  (`counts`). One plant, Victorville, counts twice since 2007, because its kiln has a number of its own.
- **Old names are gone.** When a company takes a new name, MSHA writes it over the old one. LaSalle, Illinois, stands
  under Eagle Materials from the beginning, though Eagle was split off from Centex in 2004 only. So look a company up by
  its last name.
- **Some names stand for two companies.** MSHA has Buda, Texas, under "Eagle Materials Inc & Heidelberger Zement Ag".
  The spells keep that name, and the plant counts under each of the two.
- **The controller is not always the company at the top.** `limitation` names cases.
- **Where a whole company was sold,** USGS often names the company and not each plant. The plants are then those that
  MSHA had under it before. So the days have been checked there, and the list of plants has not.
- **It is about owners and not about markets.** None of the public files used here tells how much each plant makes,
  and a number of plants is no share of anything. Where a person controlled a plant, the name is left out.

`python3 -I tools/twin/owners_table.py --check` rebuilds the table in a second from the files in `archive/twin/owners/`.
`NOTICE.md` there tells where they come from and what was left out.

## List the real US cement terminals

A terminal takes cement in by ship, barge, rail or truck, stores it and loads it out. `twin terminals` prints the ones
that two public registers name: EPA's facility registry and Tennessee's list of approved cement sources.

```sh
fconc twin terminals --state TX
fconc twin terminals --id EPA-01:110001670040
```

The table has 212 terminals in 44 states and Puerto Rico. We found no public file that lists them all (searched in
December 2026), so every state is `Incomplete`.
Six states have no row (Alaska, Delaware, New Hampshire, New Jersey, South Dakota and Vermont). They show no count
rather than 0: New Jersey's own list, for one, names terminals.

- **Status.** `closed` marks the 12 terminals that a record says are shut. `reported` means only that no record says so.
  Look at `last_reported`: 25 records are from 2026, 19 stop in 2004 and 48 carry no date.
- **Position.** EPA's own, with its word for how it was found. It is withheld for 18 terminals, for example where the
  point lies more than 40 km from EPA's other sites in the same town.
- **One place, one row.** EPA often holds two or three records for a terminal that changed hands. They become one row
  with every name and record kept. Rivals side by side in a port stay apart: three stand within 200 m on Clinton Drive
  in Houston.
- **Left out.** 59 records only look like cement terminals. `left_out` gives the reason for each: a plant, fly ash,
  asphalt, a drinks distributor.

These records give no tonnage, no capacity and no word on which plant supplies which terminal, so the table has none of
these. For docks that take cement from ships, `twin docks` has the tons that their silos hold where a federal survey
tells them. Other states publish lists that would add more. Seven say nothing about copying and seven forbid or limit
it, so neither group is copied here. `states` names each list and why it is not used.

`python3 -I tools/twin/terminal_table.py --check` rebuilds the table and compares it byte for byte, and
`python3 -I tools/twin/test_terminal_table.py` tests it. `xtask check-twin-term` runs both.

## See where cement comes ashore

Imported cement comes off a ship at a dock, waits in silos and leaves by truck, train or barge. How much do those
silos hold? How long does a ship lie there? `twin docks` answers from three public records: what the Corps of
Engineers wrote down about each dock, the ship tracks of 2023, and what customs counted in that port's district.

```sh
fconc twin docks --state MA
fconc twin docks --id 0Y5E
fconc twin docks --id 0UEB
fconc robot-docs twin docks
```

The list has 212 docks in the states on the coasts, rivers and lakes. For 136 of them the Corps tells what the silos
hold, and for 78 how fast a ship is unloaded, each with its own words beside the number. The tracks are 3,027,580,506
position reports, of which the program's tools kept only where a cargo ship lay still.

- **A ship can lie there for weeks.** 271 calls surely were for cement. Half of those lasted more than 111 hours, and
  one in ten more than 310.
- **Count on some 110 tons an hour, and not on the survey's rate.** For 9 ships customs tells the load, because
  nothing else came from overseas to that district in the month. In Boston, Portland and Seattle they landed 60 to 169
  metric tons an hour, nights and Sundays included, half of them 110 or less. The surveys of these docks say 150 to
  420 short tons.
- **A dock with a high rate is no faster.** Ships lay for 252 hours in the median where the survey says 250 short tons
  an hour or less, and for 256 where it says more.
- **Full silos don't explain it.** A ship with more than the silos hold could have to wait until enough is sold. A
  rule for that was fixed before the later ships were known, and missed the next four in South Boston by ten days in
  the mean. The survey's rate alone missed by six. So the rule is not in this program.
- **It sees a part of the ships.** No track says what a ship carried. So a call counts only if the dock takes nothing
  but cement, or if the ship's other calls tell. `imported_by_month_t` shows customs' tons beside the ships. In 8 of
  22 districts with imports not one ship is sure, and barges are missing everywhere. But in the 59 months in which
  customs counted next to nothing in a district, no sure ship came either.
- **The silos' sizes are old.** Most of the Corps' surveys have no date, and some are decades old. `null` means that
  they tell nothing.
- **No ship has a name here.** The Coast Guard asks that its reports are not passed on. So the table keeps only what a
  dock would have seen: the hour, the hours at the dock and at anchor before, the length and the draught.

`python3 -I tools/twin/docks_table.py --check` rebuilds the table from its extracts. `tools/twin/ship_stays.py` reads
the tracks from NOAA again, which takes a night, and keeps what it needs of them on your machine.

## See where concrete is mixed

We found no public list of US ready-mix plants (December 2026). Each needs permits for its dust and its wash water,
though, and EPA's Facility Registry collects permits from the states. `twin readymix` lists the places that hold one
under the industry code for ready-mix concrete, with name, address, position and county.

```sh
fconc twin readymix
fconc twin readymix --state GA
fconc twin readymix --county 48201
```

The registry of December 8, 2026 gives 8,677 places in 2,121 counties; 93 of them are in Harris County, Texas. This is
not the number of US plants, because the list errs both ways:

- **Some plants are missing.** The Census Bureau counted 6,356 ready-mix establishments in 2023, 202 of them in
  Wisconsin, where the list has 36 places. Of 1,065 addresses that reported ready-mix injuries to OSHA for 2024, 457
  are in the list. More may be there with their address written differently.
- **Some listed plants have closed.** Kansas has 430 places and 76 establishments. Old entries there stay open, and
  each portable plant has its own.
- **Some are not ready-mix plants.** The code is what the plant or its state wrote down. A few make blocks, precast
  pieces or sidewalks.

`python3 -I tools/twin/readymix_table.py --check` rebuilds the list from the lines of EPA's file, and
`python3 -I tools/twin/test_readymix_table.py` counts it again. `xtask check-twin-rmx` runs both.

## See where cement goes and where it comes from

Every month the U.S. Geological Survey (USGS) asks cement makers and importers what they shipped, and to which state.
`twin market` prints the answers for January 2025 to August 2026, with the clinker made and the imports.

```sh
fconc twin market
fconc twin market --state TX
```

In the first eight months of 2026 the country received 69.6 million metric tons of portland and blended cement, 4.3%
more than in the same months of 2025. Texas took 12.5 million, more than California (5.6 million) and Florida (5.5
million) together. Of the blended cement, 41.0 million tons were portland-limestone cement (Type IL).

Imports through customs came to 17.6 million tons, 0.9 million of them clinker. Turkey sent 5.5 million, worth $79.36 a
ton at the port, and Canada 3.1 million at $132.26.

- **Shipped is not used.** Importers outside the survey brought in another 1.9 million tons in 2025, by USGS's estimate,
  many into southern Texas. A state's figure can therefore be below what it used.
- **No single plant.** USGS shows clinker by district. Puerto Rico's is withheld, because it would show one company's
  data: those months are null and not zero.
- **Estimates are marked.** `estimated` names the kinds of cement for which USGS filled in companies that did not answer.
- **A port is not a market.** Imports are counted where they cleared customs. `usd_per_t` includes freight and insurance
  but no duty, and is not a selling price.
- **It will change.** USGS calls these figures preliminary and revises them.

`python3 -I tools/twin/market_table.py --check` rebuilds the table from the archived workbook and compares it byte for
byte, and `python3 -I tools/twin/test_market_table.py` traces every cell with a second reader. `xtask check-snap` runs
both.

## Run the country's cement month by month

`twin run` plays two years of United States cement. You say how much is wanted, and it works out month by month which of
18 kiln districts ships it, how much comes from abroad, and how much clinker the kilns make.

```sh
fconc twin run
fconc twin run --start 2008
fconc twin run --percent -20
fconc twin run --percent 15 --area "Texas, southern"
```

- **You can replay the past.** Started in January 2008, the run knows 2007 and then only what each area took. For 2009
  it has the kilns sell 61.5 million tons and make 58.8 million tons of clinker. They really sold 63.5 million and made
  56.2 million. Its numbers were fitted on runs from 2016 on.
- **It was judged on years that it had not seen.** From 2016 on it puts 6.2% of the first year's tons in the wrong place
  or month, and 7.6% of the second year's. The best rule that knows no places gets 8.8% and 10.5% wrong. For runs that
  start in 2006 to 2014 it is 7.8% and 11.5% against 10.6% and 14.4%.
- **Importers give way first, and more in the second year.** With 20% less demand, imports fall by 34.2% and then by
  45.1%. The kilns sell 16.9% less, and then 14.5%.
- **Yearly imports are its weak side.** They were 7.6% off in the first year on average and 15.4% in the second. For
  2008 the run was 40.3% too high.
- **Clinker follows the kilns' own sales.** That is right in a slump. Since 2016 it was no better than to repeat the
  usual months.
- **It says nothing about stocks,** and it forecasts no demand. Without `--start` it repeats the demand of the last
  twelve months.

`python3 -I tools/twin/run_table.py --check` rebuilds the table from the numbers in the repository, in a few minutes.

## See how far cement must travel

We found no public record of where each plant's cement goes (December 2026). USGS publishes how much each district's
plants shipped and how much each state took. `twin haul` works out the least those tons must travel, from 94 cement
plants and 34 customs districts to the counties of the 48 joined states and Washington, D.C., in January to August
2026. It proves on every call that no other way of moving the same totals travels less.

```sh
fconc twin haul
fconc twin haul --state TX
fconc twin haul --without Florida
```

In that plan an average ton travels 125.2 km, and half of the 68,312,212 metric tons no more than 100 km. The third
command closes Florida's plants and lets every port land the same share more. An average ton then travels 148.0 km,
and one used in Florida 322.4 km instead of 70.2.

- **A floor, not a record.** No row says where a real load went or what a real plant shipped. If the shares of the
  counties and ports are right, real cement travels farther: distances are straight lines, companies sell where their
  customers are, and much cement goes through a terminal first.
- **Where in a state it is used is a guess:** in proportion to people. USGS divides five states into 11 areas, whose
  totals are kept. People alone would have put 7% of those states' tons in the wrong area. If tons follow the jobs at
  ready-mix plants instead, a fifth of them move to another county, but the haul changes by less than 1%.
  With no guess at all, the floor is less than a third as high.
- **Ports fit in part.** If imports may land at any port, the least haul puts 67% of their tons where customs saw
  them. Sending every county's share to its nearest port gives 47%. Some busy ports, such as San Francisco, get
  nothing.
- **Prices don't.** `value_km` is the haul that one more ton at an origin would save. It does not follow the prices
  USGS published for 2023: the rank correlation is 0.265, and chance alone reaches 0.401 in one of 20 tries. So it is
  a distance and never a price.

`python3 -I tools/twin/haul_table.py --check` rebuilds the table and solves the problem with a second program, and
`python3 -I tools/twin/test_haul_table.py` tests both. `xtask check-twin-haul` runs them and compares the two
solutions.

## Ask what a change would have done to US cement

`twin shock` puts one change to the last twelve months that USGS reported: a state takes more or less cement, or some
of a district's kilns stop. It answers from how USGS's 18 districts behaved since 2004.

```sh
fconc twin shock
fconc twin shock --state TX --percent -10 --from 2026-03 --months 2
fconc twin shock --district Kansas --kilns 1 --from 2026-03 --months 2
```

Had Texas taken 10% less cement in March and April 2026, 326,331 metric tons would have stayed unsold. By the map, the
two Texas districts would have shipped 109,149 and 86,782 of them less, the ports 82,122, and Arkansas and Oklahoma
17,135. Had one of the three kilns in Kansas stood still in those months, it would have made 86,767 metric tons less
clinker. Going by the past, Kansas would have shipped about 34,407 metric tons less cement by September, within a
range of 24,977 to 43,837. The rest would have come from stocks or bought clinker, or been missed later.

- **Who supplies whom is a guess, but a tested one.** The map knows only distances and everybody's totals. A map with
  the totals of 2015 was tried on every month since. Given what each state took, it guessed a district's shipments from
  the same month a year before with a mean error of 7.14%. The nation's growth in its place gave 9.74%, and the map was
  closer in 116 of 128 months. Rail waybills, which the map never saw, test it again in the next section.
- **The cost of a stopped kiln is a habit of the past.** For each ton of clinker lost, a district has shipped 0.40 tons
  less over six months since 2016, and 0.62 to 2015. The answer uses the newer rate, which has no later years to be
  tried on. The older one explains only 7.4% of the squared error since: a month brings many other surprises.
- **It is not the effect of a breakdown.** Shipments are 0.11 tons lower already in the three months before, because
  some kilns stop when sales are poor. Others stop as planned, with stocks laid in. A breakdown may cost less or more.
- **Who sells what the district then does not is unknown.** The past months do not settle it, so no one is named.
- **It is no forecast.** The months are ones that happened. A stopped kiln is taken to have made an equal share of what
  its district made that month, and no other kiln runs harder for it. No row says what one plant made.
- **It is for months.** When demand changes for years, kilns and ports do not share alike: see `fconc twin swing`. For
  how that comes about month by month see `fconc twin run`.
- **The kilns are real.** USGS counts each district's kilns and their tons a day once a year. In none of 792 monthly
  figures since 2023 did a district make more clinker than that.

`python3 -I tools/twin/shock_table.py --check` rebuilds the table from USGS's archived reports. The same program answers
both questions too, and the tests hold the command to its tons.

## See what cement went by rail

`twin rail` shows how much cement went by rail from one region to another from 2021 to 2024. The Surface Transportation
Board publishes a sample of the railroads' waybills each year, about one in five.

```sh
fconc twin rail
fconc twin rail --to Houston
fconc twin rail --from 160 --to Phoenix
```

Houston's region got 880,495 metric tons by rail from San Antonio's in 2024, with a standard error of 99,227. Another
182,596 came from the region of Dallas. Railroads delivered 23,607,355 metric tons of cement that year, about a fifth of
what the country used.

- **Much of it is hidden.** The Board names a region only where at least three stations share the traffic. The rows hold
  7,275,938 of 2024's tons: loads with both ends named and one bill from start to end. A missing row or a null year can
  hide real cement.
- **Some tons are guessed, and some may count twice.** Where a waybill gives cars and no tons, the year's mean tons a
  car stand in, and `filled` says for how many tons. In 2024 it is 566,079 tons, and most of what left Indianapolis. A
  load that changed railroads can have two bills. The last bills hold 1,946,906 tons and the first ones 412,204, and
  the difference may be counted twice.
- **It tests the map behind `twin shock`.** Suppose cement is made or landed where it boards the train, and used where
  it leaves it. Then what one region sends another by rail is a floor for all that it sends there. The map lacks 6.7% to
  9.5% of these tons a year, and a map without distances 46.8% to 55.5%. In truth most cement on rails goes to a
  terminal, and trucks take it on from there.
- **The map's reach of 200 km is not settled by this.** It was chosen before these waybills were read. In 2023 a reach
  of 150 km lacks fewer tons, and in 2024 one of 300 km.
- **The tons fit other counts, but for one year.** The six largest railroads reported 21,685,557 metric tons for 2024.
  USGS counts 22,090,000 by rail in 2023, and the sample has 7% more. For 2022 it has 28% more, and the reason is not
  known.
- **The prices are not what shippers paid.** Railroads may disguise what a contract pays, and the Board warns that
  comparing the bills may mislead. The sample has $44.77 a ton where the railroads' own reports have $35.96.
- **No row speaks of a plant.** A region can hold several plants and terminals.

`python3 -I tools/twin/rail_table.py --check` rebuilds the table from the archived waybills, and
`python3 -I tools/twin/test_rail_table.py` adds the tons up again another way.

## See what it costs to bring cement somewhere

`twin route` works out what it costs to bring a ton of cement from a plant or port to a county: by truck all the way,
or by train or barge to a terminal and on by truck. It knows 94 plants, 31 ports, 268 terminals and 3,108 counties.
The ways between them are measured on public maps of roads, tracks and rivers.

```sh
fconc twin route --from 2300284 --to 47157
fconc twin route --from 2300284 --to 47157 --terminal 12.50 --truck 120
fconc twin route --to 48029
fconc twin route --from 2300284
fconc twin route
```

The first line asks for the way from Ste. Genevieve, Missouri, to Memphis. A barge goes 568 km down the Mississippi
and a truck does the rest, for $12.51 a metric ton. By truck all the way it is $36.21, and by train $36.74. So the
terminal in Memphis could charge $23.70 before the truck is as cheap. If every county took the cheapest way there is,
bringing a ton would cost $12.37 on average, and 58,032,963 of 68,312,212 tons at most $20. The last two answers
also have `map`, one short row for each county with its cheapest way, from which a map can be drawn.

- **It is a cost at public rates, and no price of cement.** Trucks and barges have the rates that USDA collects for
  grain. The line for trains goes through the waybills for cement, scaled to what the railroads themselves reported.
- **By these rates trucks look too cheap, or trains too dear.** Between regions where cement did go by rail, the train
  was the cheaper way for only 16% to 20% of the tons. If trucks cost half as much again, it would be for 72% to 92%.
  Either cement pays more for its trucks than grain does, or the railroads' large customers pay less than the mean.
  The table cannot tell which, and nothing was changed to fit. `--truck` and `--rail` let you try.
- **The ways are about as long as the real ones.** Waybills give the miles between two regions. Over the map's they
  are 1.01 in the middle of 149 pairs, and half of the pairs lie between 0.93 and 1.11.
- **What a terminal charges is missing.** We found no public figure, so it is left out unless you give it. At $20 a
  ton nearly all cement would come by truck alone.
- **The cheapest way is not the way that cement takes.** What a plant can make, whom it sells to and what it asks are
  not looked at. If all took the cheapest way, 4,371,977 tons would come by barge and 105,314 by train. In 2023 plants
  sent their terminals 8,760,000 tons by barge and 15,405,000 by train, by USGS's count.
- **Long ways by road are left out.** Roads are measured up to 600 km from a plant or port and 240 km from a terminal.
  Two places farther apart, with no terminal near the county, get an empty answer.
- **A way over a lake or the sea has a length and no cost.** We found no public rate for one (December 2026).
- **A county's tons are a guess.** They are a state's or an area's total, split by people.

`python3 -I tools/twin/route_table.py --check` rebuilds the table from the measured ways.
`python3 -I tools/twin/test_route_table.py` works its costs out a second time and holds the ways against the rivers'
own mile marks.

## See who gives way when demand changes

When people build less, some kilns and ports lose more than others. `twin swing` says which, for a change that lasts
for years. For the first months ask `twin shock`.

```sh
fconc twin swing
fconc twin swing --percent -20
fconc twin swing --percent 10 --area "Texas, southern"
```

- **Ports give way first.** Had the country taken 20% less cement in 2023, its kilns would have made 13.7% less clinker,
  and 40.9% less would have come through the ports. From 2006 to 2009 demand really fell by 44%. Kilns then made 37%
  less, and imports fell by 81%.
- **Kilns far from the sea lose most.** No ship's cement gives way for them. With the same 20%, Colorado and Wyoming
  lose 19.3% of their sales, Florida 9.5% and southern Texas 8.9%.
- **Growth on the coast comes by ship.** If southern Texas alone wanted 10% more, Houston and Galveston would land 13.9%
  more. All the country's kilns together would cover 19.1% of the growth.
- **The rule has two numbers for the whole country.** One says how much freight counts. The other says how much harder a
  district pulls when its kilns stand idle. Nobody knows why it does: cheaper cement would look the same as importers
  who stay away.
- **It was judged on years that it had not seen.** Fitted on the years to 2012, it put 11.2% of the tons since then in
  the wrong place. Guessing that nothing changes gave 11.7%, and in 2017, 2022 and 2023 it was the better guess. Fitted
  on the later years, the rule put 14.6% of the earlier tons in the wrong place, against 36.2%.
- **Do not plan with one port.** Its mean error is 15 to 114% of its tons. A district's is 6 to 14%.
- **It cannot answer for a duty, a new kiln or a closed one.** Both were tried, and the past did not bear them out.

`python3 -I tools/twin/swing_table.py --check` rebuilds the table from the numbers in the repository, in a few minutes.

## See how much cement lies in stock

A stopped kiln hurts nobody as long as its district can ship from stock. `twin stock` shows how many days of cement each
of USGS's 18 districts had at the end of each month from 2005 to 2023. USGS counts stocks once a year. Between two
counts the program adds the clinker that the kilns made and takes away the cement that was shipped.

```sh
fconc twin stock
fconc twin stock --district Michigan
fconc twin stock --district Kansas --year 2023
fconc twin stock --district Kansas --kilns 1 --from 2023-03 --months 3
```

- **Cold districts fill up in winter.** In Iowa, Nebraska and South Dakota the stock covers 106.1 days of mean shipments
  at the end of March and 47.6 at the end of October, in the middle of 19 years. Illinois, Michigan, and Indiana with
  Ohio rise and fall alike. So there is less to ship from if a kiln stops there in autumn than in spring.
- **In the other 14 districts no month is named.** The rise and fall does not come back well enough.
- **`--kilns` lets kilns stand still in a real year.** Suppose one of Kansas's three had stood from March to May 2023.
  At the end of October the stock would have covered 20.6 days and not 52.7. The least on record is 18.5. This takes
  the whole loss out of the stock. In the past a district shipped about half a ton less for each ton of clinker lost.
- **The months are worked out, not counted.** If one yearly count is hidden, the months on both sides miss it by 10.3
  days, and a straight line by 11.7. An error that comes back every year would look like a season too.
- **`days` is too high where much imported cement is sold.** The stocks include it, and the shipments do not.
- **It ends with 2023.** Carried on for a year without a new count, the account was 19.4 days off. Assuming that nothing
  had changed was 15.9 days off.
- **Low stocks may make a stop cost more, but this does not prove it.** For each ton of clinker lost in six months, a
  district shipped 0.622 t less if its stock was low for the season, and 0.418 t less if not. The difference changes too
  much from district to district: its standard error is 0.132.
- **Two counts are left out.** USGS says that Michigan's for 2022 and 2023 include stocks of no district.

`python3 -I tools/twin/stock_table.py --check` rebuilds the table from the numbers in the repository. The yearbooks
themselves are not in it, except for the last. `--fetch` gets them from USGS again.

## Follow prices, construction and Canada

`twin trends` prints what three statistics agencies published by December 2026: producer price indexes of cement and
concrete products (BLS), US construction spending by owner and kind of work (Census Bureau), and Canada's sales of
cement and ready-mix concrete and its rail shipments of cement (Statistics Canada).

```sh
fconc twin trends
```

In the year to November 2026 the price index of ready-mix concrete rose 3.5% and that of precast concrete 9.5%, while
cement rose only 0.1%. In the first ten months of 2026 the country spent 2.8% less on construction than a year before:
21.0% less on factories, but 2.7% more on highways and streets. Railways in Canada loaded 283,655 metric tons of cement
in October, 8.9% more than a year earlier.

- **An index is no price.** It compares a month with its base, mostly 1982. BLS can revise a month for four months;
  `preliminary` names those months.
- **Dollars are not concrete.** Spending covers all work and materials and is not adjusted for prices.
- **A missing month says why.** Statistics Canada withholds some months (x) and finds others too unreliable to publish
  (F). Both are null and not zero.

`python3 -I tools/twin/trends_table.py --check` rebuilds the table, and `python3 -I tools/twin/test_trends_table.py`
traces it cell by cell. `xtask check-snap` runs both.

Adapted from Statistics Canada, Monthly Survey of Manufacturing and Railway carloadings, October 2026. This does not
constitute an endorsement by Statistics Canada of this product.

## See what cement sold for

`twin price` shows what a metric ton of cement brought before delivery, by USGS district, for each year from 2003 to
2023, and how full the district's kilns were. The numbers are from 20 of USGS's yearbooks.

```sh
fconc twin price
fconc twin price --district Kansas
fconc twin price --year 2009
```

- **The price has doubled.** The nation's average went from $73.50 in 2003 to $151.00 in 2023, in dollars of the year.
  That is 105% more. The producer price index for cement, which asks other questions, rose by 119%. From year to year
  the two are 1.3 points apart on average.
- **It fell slowly in the slump and rose fast later.** Kilns were 87.5% full in 2006 and 49.3% in 2009. The price fell
  from $102.50 in 2007 to $88.00 in 2011. In 2022 and again in 2023 it rose by more than 9%.
- **Districts differ widely, but not for good.** In 2023 a ton brought $187.47 in Colorado and Wyoming and $110.86 in
  Kansas, which had been above the average from 2008 to 2014. In five years a district loses about 0.41 of its distance
  from the others.
- **Far from the sea cement was dearer.** Where it costs $10 more to bring cement from a seaport, the price was 2.4%
  higher, in the mean of all years. In 2005 to 2007, when the kilns were fullest, the link was weak. It was seen in this
  table before it was tested, so take it as a hint that imports hold prices down and not as proof.
- **It is not a price list.** The average covers all customers and kinds of cement and leaves out delivery. A district
  is where the seller's plant or terminal stands, and imported cement is in it. USGS estimates part of the values.
- **USGS's numbers contradict each other in seven rows.** `at_odds` lists them, and which number is used.

`python3 -I tools/twin/price_table.py --check` rebuilds the table from the numbers in the repository.

## See what cement and concrete cost to make

`twin cost` shows what US plants spent to make a ton of cement and a yard of ready-mixed concrete in 2022, and each
state's shares, wages and price of power. The numbers are from the Economic Census, which counts the plants once in
five years, beside USGS's tons and price.

```sh
fconc twin cost
fconc twin cost --state TX
fconc twin cost --tons-not-made 41840
```

| In 2022 | A ton of cement | A yard of concrete |
|---|---|---|
| Materials, parts and packaging | $24.95 to $26.76 | $57.29 |
| Fuels | $10.57 to $11.34 | $1.03 |
| Electricity | $9.41 to $10.09 | $0.49 |
| Pay | $11.66 to $12.51 | $15.85 |
| Benefits | $3.98 to $4.27 | $4.40 |
| Depreciation | $8.46 to $9.08 | $3.50 |
| Left for the head office, interest, taxes and the owners | 34.0% of sales | 15.9% of sales |

- **A ton that is not made loses about $90.** It saves its materials, fuels and electricity, $44.94 to $48.19, and
  would have sold for $138.00. In the example of `kiln stock`, a kiln that is overhauled seven weeks earlier leaves
  its plant 41,840 tons less short. The last command puts that at $3.8 to $3.9 million.
- **Two agencies agree about the cement in concrete.** Ready-mix producers told Census what they paid for cement, and
  USGS asked the sellers for the tons. At USGS's price the two are 0.1% apart for 2022 and 0.8% for 2017. Part of that
  is luck: the first has the freight in it and the second has not.
- **The count of 2017 is not good enough for dollars.** It has a sixth less sales than USGS's tons and price ask for,
  14.3% less electricity, and so few yards of concrete that each would hold 254.5 kg of cement. Three rules, written
  down before the results, leave 2017 with shares of sales alone. 2022 passes all three.
- **Power costs cement plants in California 12.17 cents a kWh and in Texas 5.25.** For 14 of the 25 states
  with a cement plant Census withholds the number, because it would show one company's.
- **It is no plant's cost.** It is the mean of an industry in dollars of 2022, and Census filled in part of it itself.

`python3 -I tools/twin/cost_table.py --check` rebuilds the table from the numbers in the repository.

## See what concrete costs in place

`twin bids` prints what California's highway agency, Caltrans, agreed to pay for concrete on its own jobs: 23,805
winning bids from January 1993 to December 2026, by item, year and job size. With `--item` it also lists each bid
since 2022 with its day, district, contract, cubic yards and price.

```sh
fconc twin bids
fconc twin bids --item 510053
```

Half the winning bids for bridge concrete (item 510053) were above $1,750 a cubic yard in 2021, $3,500 in 2024 and
$2,450 in 2026. Size matters as much as the year. Since 2022 a yard of structural concrete went for a median of $4,900
on jobs under 10 cubic yards, and of $1,250 on jobs of 1,000 and more.

- **It is not the price of ready-mix concrete.** The bid also pays for forms, placing, finishing and margin.
- **Follow one item.** The items within a group change over the years, so a group's median is no trend.
- **Trust the median.** The entries stay as Caltrans published them. One lists textured paving at $14 a cubic yard,
  which must be square feet: it cuts the average of its group for 2025 by two fifths and leaves the median alone.
- **Some concrete is missing.** Piles, barriers and precast pieces are bought by length or by the piece.

`python3 -I tools/twin/bids_table.py --check` rebuilds the table from the rows of 102 pages of Caltrans's Contract
Cost Data, and `python3 -I tools/twin/test_bids_table.py` computes every figure again. `xtask check-snap` runs both.
The pages themselves are not in the repository, because each holds a person's e-mail address; `--fetch FOLDER` asks
for them again.

## See what the kilns burned

`twin energy` shows what US cement kilns burned in each year from 2003 to 2023, the heat and CO₂ of it, and the power
that the plants used. The tons are from 20 of USGS's yearbooks, and the heat and CO₂ of a ton from EPA's reporting rule.

```sh
fconc twin energy
fconc twin energy --year 2009
fconc twin energy --replace coal --with gas --percent 100
```

- **Gas took coal's place.** Kilns burned 9,460,000 t of coal in 2003 and 4,180,000 t in 2023. Gas gave 3.4 to 3.6% of
  the heat then and 26.1 to 30.3% now. Tires and other wastes went from 9.4 to 14.6% to 15.3 to 27.2%.
- **Two numbers are the ends of a range.** The tables do not say what the wastes were. Liquid waste could be anything
  between ethanol and used oil, and solid waste anything between household waste and plastics.
- **A ton of clinker gives less CO₂.** Fuel and stone together gave 0.936 to 0.957 t in 2003 and 0.842 to 0.889 t in
  2023. Since 2004 the fuel's part fell by 49 to 112 kg. Closing wet kilns took off 32 to 48 kg and other fuels 51 to
  60 kg. Whether a ton came to need less heat cannot be told, because the wastes may have changed.
- **Two counts mostly agree.** What the plants reported to EPA lies inside the range in 12 of 14 years. The middle of
  the range is 1.2% off on average and 3.6% at most, and it is above EPA's number in most years. If the clinker had
  60% of lime and not the usual 65%, the middle would be 4.6% lower.
- **Ask what another fuel would have changed.** With gas in place of all coal, the CO₂ of 2023 would have been 7.0%
  lower. It is arithmetic at equal heat and no plan: a kiln needs a little more gas than that, and a pipe.

`python3 -I tools/twin/energy_table.py --check` rebuilds the table from the numbers in the repository.

## See where each power plant's fly ash went

Fly ash can replace part of the cement in concrete, and most of it comes from coal plants. `twin ash` prints what each
US power plant told the Energy Information Administration (EIA) about its fly ash for 2025.

```sh
fconc twin ash --state TX
fconc twin ash --id 3
```

The table has the 206 plants that reported an amount, out of 527 that were asked. Together they made 31.2 million short
tons. They sold 10.9 million, sent 11.5 million to landfills and 1.0 million to ponds, and the rest was used, stored or
hauled away. Texas sold most, 2.0 million. No plant in New York or New England reported selling any.

- **Sold for what?** EIA does not ask. `sold` covers every use, and nothing in the file says whether the ash met the
  concrete standard, ASTM C618.
- **Which coal.** `main_coal` names the coal that gave the plant most of its heat. It is null for 22 plants that burned
  none in 2025. They ran on oil, gas, petroleum coke, wood, paper-mill liquor or waste. Montour in Pennsylvania ran on
  gas and still sold 86,100 tons.
- **Which boiler.** Ash from fluidized beds and dry sulfur scrubbers is kept apart from ordinary fly ash.
- **Empty is not zero.** A cell that EIA left empty is null.
- **Position.** EPA's registry gives it. For three plants EPA's own inventory puts the plant more than 5 km away, and
  their notes say so.

`python3 -I tools/twin/ash_table.py --check` rebuilds the table and compares it byte for byte, and
`python3 -I tools/twin/test_ash_table.py` tests it against the workbook. `xtask check-snap` runs both.

## See how long the ash near you may last

Most fly ash comes from coal plants, and many of these are due to close or to turn to gas. `twin closings` tells which
units stop and when. It also tells how much of the ash that was sold near a county in 2025 came from units that go on,
and how well earlier lists of closings came true.

```sh
fconc twin closings
fconc twin closings --near 48201
fconc twin closings --near 08031 --within-km 500
fconc twin closings --near 08031 --within-km 500 --late 2
```

All amounts are thousand short tons. 117 coal plants sold 10,842.9 in 2025. If the closings that owners have filed
come true, units that sold 9,149.7 of it still run at the end of 2030, or 84%. With closings that were only announced
it is 8,320.1, or 77%. Within 300 km of Houston the 1,900.9 of 2025 become 1,760.3, or 1,530.9. Within 500 km of
Denver 1,079.1 become 906.5 or 787.6. If everything there happens two years late, it is 1,079.1 either way.

- **Two readings.** EPA's newest list of units holds, by EPA's account, only closings that owners had filed with EIA
  for 2030 or sooner. Its list of June 2024 also held other announcements. `sold` uses the first, `sold_if_announced`
  both. Some owners have given up their plans since, and nothing here tells which.
- **Plans come true late, or not at all.** Of the capacity that the lists of 2021 to 2024 had due in a year, 60% had
  stopped by its end. Around the US cement plants the lists missed the coal capacity left within 300 km by 11.6% (root
  mean square), and mostly told too much. Saying that nobody stops misses it by 19.7%.
- **What burned coal in 2026 is known.** Some units were due by 2025 and still ran, and they stay in the count. Units
  that burned none from January to September are out of it. Where no plan had ended one, it is called `idle`, because
  it may only be out for repair.
- **It is no forecast of ash.** It lets every unit that goes on sell what it sold in 2025, and nothing here tests
  that. EIA does not say what class an ash has or what it was used for.
- **Ash without a sale.** 90 more plants burned coal, and EIA shows no sale of their ash. Those that gave an account
  made 10,483.0 in 2025. `other_plants` names the ones near a county. Whether any of it can be had, or is fit for
  concrete, is not known here.

`python3 -I tools/twin/closings_table.py --check` rebuilds the table in seconds from the extracts in
`archive/twin/extract-closings/`. `--extract` makes these from the 19 archived files, if they are at hand.

## Look up the weather a plant really had

Weather decides how concrete warms, cools and dries. `archive/twin/weather.json` gives 99 of the 100 cement plants the
nearest station with a complete year of hourly readings in 2023, from NOAA's station network. For each month it has the
mean, lowest and highest temperature, the wind, and how many hours were cold (up to 40 °F) or hot (above 90 °F).
`archive/twin/weather/` holds every hour: temperature, dew point and wind at 82 stations.

```sh
fconc twin weather --state MT
fconc twin weather --id 2400014 --day 2023-07-16 --hours archive/twin/weather/USW00024132.txt --concrete-f 85
fconc gym loads --seed 3 --plant 2400014 --day 2023-04-15 --hours archive/twin/weather/USW00024132.txt --concrete-f 60
```

The first command lists Montana's plants with their stations. The second prints one day near Trident, hour by hour, and how
fast fresh concrete at 85 °F would dry. At 14:00 it was 31.1 °C with a wind of 5.1 m/s, and the concrete would lose 0.272
lb of water per square foot in an hour. Above about 0.2, cracks are likelier while the concrete is still soft; that day had
three such hours. The third puts a toy day's loads in the air that was measured near a real plant, each in the air of its own
hour. Of its 65 loads 31 leave in air of 40 °F or less and cool on the way. For the milder afternoon no source says how
concrete cools, so those temperatures are `unknown`.

- **Distance.** Half the stations are within 16 km of their plant. The farthest is 71 km away, and the table gives each
  distance. Ponce in Puerto Rico has no complete station on its side of the island.
- **Drying.** The rate is Menzel's equation on the hour's readings and not a measurement. The equation wants the wind half
  a metre above the concrete, and a station measures it about 10 m up, so the rate is more likely too high than too low.
- **Wrong readings.** Some impossible values passed NOAA's checks, such as 170 °C, or 0 °C on an August morning at a
  station under repair. They are left out, and `misread` counts them. One station with a failing humidity sensor is not
  used.
- **A second opinion.** NOAA's daily maximum and minimum are a separate product. `python3 -I tools/twin/weather_daily.py`
  downloads them and compares: the hourly table goes more than 1.1 °C outside them on 17 of 19,827 days.

`python3 -I tools/twin/weather_table.py --check` rebuilds the table and compares it byte for byte, and
`python3 -I tools/twin/test_weather_table.py` tests it. `xtask check-twin-wx` runs both. NOAA gives the data away (CC0).
It has not reviewed this table.

## Bound supplied plant output without inventing identified measurements

`twin bounds` computes exact feasible-set bounds for linear functionals of a supplied plant population. The common
basis names Clinker or Cement output in metric tonnes over an explicit period, with finite nonnegative bounds for
every asset. Exact disclosures constrain the physical feasible set; noisy disclosures contribute to
observation-operator identification without being converted into exact physical equalities. Copies from one provenance
cluster are fitted once. Conflicting operators, values or noise within a cluster refuse the model.

```sh
fconc twin bounds --input fixtures/twin/district_bounds.json
fconc twin bounds --input fixtures/twin/capacity_bounds.json
fconc robot-docs schema FMT-TWIN-BOUNDS-IN-1
fconc robot-docs schema FMT-TWIN-BOUNDS-OUT-1
```

The fixture supplies upper bounds of 1500, 1200 and 1000 tonnes for A, B and C, an exact district total `A + B =
2000`, a copy of that same disclosure, and a noisy observation of C. Its results are:

| Requested functional | Exact feasible-set interval, metric tonnes | Data identifiability |
| --- | --- | --- |
| A | [800, 1500] | `PartiallyIdentifiedSet` |
| B | [500, 1200] | `PartiallyIdentifiedSet` |
| A + B | [2000, 2000] | `IdentifiedFunctional` |
| A − B | [−400, 1000] | `UnidentifiedDirection` |
| C | [0, 1000] | `IdentifiedFunctional` from the noisy observation operator |

The last row separates statistical identification from exact physical bounds: observing C through a noisy operator
does not turn its supplied value of 600 into a measured point. No prior enters these bounds; `posterior_contraction`
is null and `empirical_calibration` remains `NotAssessed`.

The second file asks the same of capacities. There every figure names its year and, where it is not the basis's, its
own measure: clinker or cement, nameplate or permitted or another kind, the ton, the period, the operating hours and
which kilns it takes in. Plant B's 990,000 tonnes are the total of a year with 7,920 operating hours, so they count as
3,000 tonnes a day, and the district's 2,310,000 as 7,000. With at most 3,300 for A and 2,000 for C, A must have at
least 2,000 tonnes a day, B 1,700 and C 700. A figure for another product or in another ton than the basis's is
refused and never converted, and so is a yearly total whose source does not state its operating hours.

Every `CertifiedBounds` result contains exact rational endpoints and independently checked optimality proofs against
the original constraint rows. The upper-endpoint proof minimizes the **negative** functional. Contradictory exact
disclosures return `InfeasibleCertified` with a verified Farkas certificate, no interval and no identifiability
status. This is a completed audit with exit 0; inspect each result's state to determine whether the supplied model is
feasible. A pivot-budget stop returns `Incomplete`, preserves only verified endpoint or incumbent progress, leaves
interval and identifiability null, and produces degraded exit 4. It does not establish infeasibility.

The command admits up to 32 assets, 128 supplied disclosures, 128 resulting inequalities and 32 requested functionals,
with explicit per-endpoint and whole-request pivot limits. Exact input bytes, declared scope references, fitted
provenance clusters and original constraint identities remain in the report. This is a supplied Sim calculation;
source authentication, measured plant output, EnSRF inference, empirical calibration and qualification of real assets
remain outside this slice of BD-063/BD-072.

## Dispatch a simulated ready-mix day

`fconc gym` is a closed loop: a seed makes a day, somebody dispatches the trucks, and the day ends in dollars. A day has
3 plants, 35 trucks, 10 to 17 orders and about 110 loads, with traffic, plant stops, late orders and cancellations. Phase
times are US averages. The costs, and most of the spread, are assumptions, so this is a toy: a result compares two
dispatchers in a made-up world and is no evidence about a real plant.

```sh
fconc gym play --seed 3 --dispatcher nearest
fconc gym compare --days 200
fconc gym compare --days 200 --second punctual
fconc robot-docs schema FMT-GYM-ENV-OUT-1
```

`play` prints the whole day: every order, truck, event and cent. `compare` runs two built-in dispatchers over the same
days, so both meet the same orders and traffic. There are three:

- `nearest` sends the plant nearest the site.
- `rolling` looks ahead and repairs its plan. It is the default.
- `punctual` does the same with a better plan. It plans the loads in the order in which they must leave, not in the
  order in which sites need them, and it allows for work that takes longer than usual.

`compare` also prints a ceiling, an average that no dispatcher can pass without knowing the day in advance. Seeds below
10,000 are for tuning, and a comparison reports days from 10,000 up. Over the 200 reported days, in dollars a day:

| Dispatcher | Earns | More than `nearest` | 95% interval | Of the way to the ceiling |
|---|---|---|---|---|
| `nearest` | 25,536 | | | |
| `rolling` | 39,252 | 13,717 | 11,447 to 15,986 | 48.2% |
| `punctual` | 45,203 | 19,667 | 17,379 to 21,956 | 69.2% |
| Ceiling | 53,981 | | | |

The ceiling leaves out all waiting, so the best dispatcher possible is probably below it, and `punctual` is closer to
that one. `play` shows the ceiling of its day, and `env` shows it when the day is over.

These are toy dollars. The price of $185 a cubic yard, the materials of $112 and the truck hour of $78 are an
illustrative case, the other five rates are assumed, and the plants, orders and traffic are made up. The order of the
three does not hang on that. With the average US producer's price and materials of 2022 (`twin cost`: $110.02 and $57.29)
the same plays earn 9,170, 21,923 and 27,292 dollars a day. The order also stays if truck hours, waiting crews or missing
yards cost half or twice as much. For your own dollars take `lines`, the sum of each cost over the days, and `rules`, the
rates behind it.

`fconc gym loads` shows what happens to the concrete on the way:

```sh
fconc gym loads --seed 3 --dispatcher nearest --air-f 20 --concrete-f 60
```

Each load has a batch ticket, and readings of its age, drum turns, slump, temperature and yield stress until it pours.
They follow published measurements: slump in a truck mixer (Washington State DOT), cooling in a turning drum (ACI), warming
of 19 Texas loads, and yield stress from slump (NIST). A value outside what a source measured is `unknown`, with the
reason. On that day 38 of 59 loads begin to pour more than an inch away from the 4 in slump ordered. That is what one
plant's mix did in one report, and no forecast: a plant can batch wetter to arrive on target.

`fconc gym env` lets any program be the dispatcher. It reads one JSON request a line and answers each with one line:

```text
{"reset":"3"}
{"step":[{"load":{"truck":"0","order":"2"}}]}
{"step":[]}
```

Each reply shows only what has happened so far. Orders that have not come in, coming plant stops and the length of a
drive are not in it. [`crates/fconc-cli/tests/outside/dispatcher.py`](crates/fconc-cli/tests/outside/dispatcher.py) is a
complete dispatcher in 90 lines of Python. The rules and every source are in
[`crates/fconc-world/CONTRACT.md`](crates/fconc-world/CONTRACT.md).

Seeds are public, so a program could look a day up with `gym play` before it dispatches it. `env` ends with an `alarm` for
that. It bets a stake on how long each trip and pour will take, before anybody can know, and wins only if the dispatcher
timed its trucks as if it knew. At most one honest dispatcher in a hundred ever sets it off, whatever it does. The same
Python program looks days up first when it gets `--looks-up`, and a test requires the alarm to catch it within 8 days.

## Dispatch on a real map

The toy day has made-up plants, and its roads are 1.3 times as long as a straight line. With `--ground san-antonio` the
map is real: seven ready-mix plants of one operator in Bexar County, Texas, sites where homes went up there since 2020,
and the streets between them from the Census Bureau's files.

```sh
fconc gym play --seed 3 --ground san-antonio
fconc gym compare --days 40 --ground san-antonio
```

There are as many trucks and orders for each plant as in the toy, so 81 trucks and up to 39 orders. The way from a new
home to its nearest plant is 1.375 times as long as a straight line, a little more than the toy's guess. In `gym env`,
each order's `road_m` gives the distance to every plant.

Only the map is real. Orders, trucks, times and costs are still assumptions, and no number says anything about the firm
that owns the plants. A road is the shortest way along the streets: Census's files do not say which streets are one-way,
where a turn is forbidden or how fast traffic moves. Where the 37,501 homes went up is Census's estimate for each
neighborhood, from a sample of households. Shops, roads and other work are not in it.

`python3 -I tools/twin/ground_table.py --check` builds the map again from the archived files, and
`crates/fconc-world/reference/day.py` plays its days in Python.

## Let the sites test the concrete

On the toy day a site refuses a load only when it is more than 90 minutes old or the order was cancelled. With
`--slump-test yes` it also tests the slump, as real sites do. Concrete stiffens in the turning drum, so a dispatcher
that lets trucks wait loses loads.

```sh
fconc gym play --seed 3 --slump-test yes
fconc gym loads --seed 3 --dispatcher nearest --slump-test yes
fconc gym compare --days 40 --slump-test yes
```

The order is for 4 inches of slump, and a load may be 1 inch off. The plant mixes the concrete wetter, so that it is
right after the usual way to the site. A load that is too stiff gets water once, is mixed and is tested again. One
that is still off is refused, and so is one that is too wet. `gym loads` shows how much water each load got. The
option goes with `--ground san-antonio` too.

How fast slump falls was measured in truck mixers for Washington State, and what water gives back at the University of
Texas. The study from Washington measured several concretes, and the sites know the one that kept its slump best. With
three of the others they refused more loads, for one dispatcher up to 12 times as many. So no share of refused loads
is a forecast.

## Give the day US-sized orders

The toy's orders are those of one Saudi plant, 77 cubic yards on average, because no US source was found that says how
large orders are. But the average US load of 2023 was 8.5 cubic yards, in trucks that hold about 10, so many US orders
must be small. With `--orders us` a day has 26 to 45 orders of 29 cubic yards on average, in trucks that hold 10. It
needs as much concrete as before, on average.

```sh
fconc gym play --seed 3 --orders us
fconc gym compare --days 200 --orders us
fconc gym compare --days 200 --orders us --second punctual
```

Over the 200 reported days `nearest` now earns $27,775 a day, `rolling` $38,943 and `punctual` $45,456. `rolling` is
ahead of `nearest` by $11,167 a day, instead of $13,717 with the Saudi orders. So the order of the three stays the same,
and the leads depend on the orders. Only the average load is a US measurement. How the sizes spread, and the 10 yards,
are assumed.

## Let sites be late

On the toy day every crew is ready at the ordered time. Real crews often are not, and then trucks stand and wait. With
`--late-sites yes` a site is ready some time later, 10 minutes on average and an hour at most. The dispatcher learns it
when it happens.

```sh
fconc gym play --seed 3 --orders us --late-sites yes
fconc gym compare --days 200 --orders us --late-sites yes
fconc gym compare --days 200 --orders us --late-sites yes --second punctual
```

The 10 minutes come from Hong Kong, where trucks waited longer than that on 37% of 176 small pours. The same study
measured 118 larger pours. They were not used to set anything, so they test the simulated days:

| Pours of more than 20 m³ | Measured | `nearest` | `rolling` | `punctual` |
|---|---|---|---|---|
| Share of a pour in which the crew has no concrete | 13% | 16% | 19% | 13% |
| Time trucks wait and unload, against the pour's length | 127% | 135% | 116% | 130% |
| Pours where trucks wait more than 10 minutes on average | 52% | 40% | 23% | 30% |

If every crew is ready on time, that last row is only 19%, 5% and 8%. The comparison is printed by
`crates/fconc-world/reference/day.py us late match 1 60`. Over the 200 reported days `nearest` earns $26,290 a day,
`rolling` $37,736 and `punctual` $42,662. How the delays spread is assumed, and no US source was found that says why
trucks wait.

## Let thinking take time

On the toy day everything stands still while the dispatcher thinks, so a slow one loses nothing by it. With
`--think-time yes` the day goes on. An answer takes 30 seconds, and 0.05 seconds more for each of its tokens. Only then
do the trucks leave, and a load whose order was called off in the meantime stays behind.

```sh
fconc gym compare --days 200 --think-time yes
fconc gym compare --days 200 --think-time yes --second punctual
fconc gym compare --days 200 --think-time yes --first-tokens 5000 --second-tokens 5000
fconc gym compare --days 200 --think-time yes --first-tokens 5000 --second punctual --second-tokens 5000
fconc gym compare --days 200 --think-time yes --first rolling --first-tokens 5000 --second-tokens 5000 --second-allows yes
fconc gym compare --days 200 --think-time yes --first punctual --first-tokens 5000 --second punctual --second-tokens 5000 --second-allows yes
```

Over the 200 reported days, in dollars a day:

| Dispatcher | The day waits | An answer takes 30 seconds | And 5,000 tokens of thought | And it allows for them |
|---|---|---|---|---|
| `nearest` | 25,536 | 24,569 | 17,671 | |
| `rolling` | 39,252 | 38,632 | 12,754 | 31,902 |
| `punctual` | 45,203 | 44,698 | 25,794 | 40,374 |

Half a minute costs each of them less than a thousand dollars a day. With 5,000 tokens an answer takes nearly five
minutes, and the order changes: `rolling` falls behind `nearest`. It sends each truck as late as it can, and now every
truck leaves minutes after that. Most of what it loses goes to crews that wait and to pours that set before the next
truck comes. So a program that thinks for long must decide better by more than the delay costs.

**Most of that loss is avoidable.** In the last column the two planners think as long, but know it (`--second-allows
yes`). They plan from the second in which their answer takes effect, and they also send what the next answer would send
too late. That wins back about three quarters: 19,148 dollars a day for `rolling` and 14,579 for `punctual`. The rule
was chosen on 40 other days. `nearest` goes by the clock and has no plan to move. So whoever dispatches here with a slow
model should plan for the second in which the answer arrives, not for the one that the view shows.

A program outside plays under the same rules with `fconc gym env --think-time yes`. It can send what it thought along
with a step, and pays for each word of it:

```text
{"step":[{"load":{"truck":"0","order":"2"}}],"thoughts":"Order 2 is the furthest away, so its truck goes first."}
```

It cannot say how long it took: a step that names its own time gets an error with code 328 and changes nothing. What a
program thinks and does not send is not counted. The 30 seconds and the 0.05 are assumptions; no model was timed.
`--think-time half` and `double` try half and twice of them.

## Inspect the public forecast lanes

`fconc forecast lanes --json` lists eleven public lanes: nine planned ones, and two that forecast cement a second
time, [from its weather](#forecast-cement-from-its-weather). Each recorded protocol and forecaster build
has its own target periods, information cutoffs, input snapshot digests and counts. An empty version list means
the compiled archive contains no registration for that lane. The command works offline from any directory.

On December 24, 2026 the archive held 808 registrations in nine lanes. All 808 have a verified timestamp before
their cutoff. The three primary lanes also have witnessed Day-1 designs for a single skill test at month 24. Each
design reports a power shortfall at the registered effect size. Each amendment has its own timestamp and
specifies how to re-estimate dependence at months 12 and 18. The MSHA lane has a witnessed `NoSkillClaim`.
The registrations still contribute zero to the skill count.

Each lane's `settlements` field lists the batches that were scored or lost. The first real one is Statistics Canada's
ready-mix sales for October 2026, registered on December 1 and released on December 14:

| Province | Year-on-year log change | Forecast's score | Persistence's score |
|---|---:|---:|---:|
| British Columbia | −0.0614 | 0.0736 | 0.1681 |
| Ontario | 0.2315 | 0.4383 | 0.2485 |
| Quebec | 0.0795 | 0.0561 | 0.1404 |
| Mean | | 0.1893 | 0.1857 |

Lower is better. The forecast won in two provinces and lost on average, because Ontario's sales rose 26%, far outside
its range. One month of three series says nothing about skill. To settle a batch, and to replay that one exactly:

```bash
python3 -I tools/week1/settle.py show rl-con-07-rmx 2026-10
cargo run --locked -p fconc-cli -- forecast replay --input fixtures/forecast/ready_mix_2026_10.json
```

Each lane's `day1` field contains its original record and any amendment, with their digests and witness status.
Rebuild the catalog with `python3 -I tools/week1/forecast_lanes.py --write`. Use `--check` to verify it against
the source snapshots, registration tape prefixes, size receipts, frozen harness and signed timestamps.

The tapes owe work on fixed dates: each target must be registered before its cutoff, and some first prints must be
captured on release day. List what is due and the window for each act:

```bash
python3 -I tools/week1/tape_due.py
cargo run --locked -p xtask -- check-tape-ops
```

The first command works offline and exits 4 when something is due within three days. A missed act cannot be done
late, so it is recorded in `archive/forecasts/tape-ops/misses.jsonl`. One is recorded so far: nobody captured the
November PPI edition on its release day, December 15, so that month's six pairs cannot be scored.

One lane forecasts what California will pay for concrete in place, like for like: each winning highway bid
against the past year's price for the same item in jobs of about the same size. For January 2027 it says 3% less than
last year for structures, with an 80% range from 16% less to 12% more. Its baseline says "no change" with a range of
its own, so a win would mean more than having stated a range. On past months the forecast won by only 1.2%.

## See how the forecasts did

Once a figure is out, `fconc forecast results` holds the forecasts in a ledger against it: the project's, and yours if
you put them there. Beside each score stand the project's own and that of the lane's baseline, a simple rule.

```bash
cargo run --locked -p fconc-cli -- forecast import-preledger \
  --tape archive/forecasts/rl-con-07-rmx.jsonl --store ./results-cell
cargo run --locked -p fconc-cli -- forecast results --store ./results-cell --period 2026-10
```

So far that is one month of ready-mix sales in three Canadian provinces, whose
[table](#inspect-the-public-forecast-lanes) is above: a mean score of 0.1893 for the project's forecast and
0.1857 for the baseline, and less is better.

A forecast is scored only if it was written and signed before the lane's cutoff and names the lane's own measurand,
publication and weights. A line from elsewhere may state a later release date; the true one decides. What has no score
is listed with the reason. For the producer prices of November the project missed the first print, so nobody's
forecast of them is scored. The program knows the figures that were settled before it was built, in
`archive/forecasts/outcomes.json`, and looks nothing up.

## Put your own forecast on a public lane

The project forecasts public figures: cement shipments, producer prices, construction spending, ready-mix sales.
`fconc forecast register` lets you, or an agent of yours, forecast the same figures under the same terms, so that
nobody can doubt later when the forecast was made. You give three quantiles for each series. The lane adds what is
forecast, the publication that settles it, the score and the cutoff.

```bash
cargo run --locked -p fconc-cli -- forecast register --lane RL-CON-04 --period 2026-11 \
  --artifact fixtures/forecast/round_guess.json
cargo run --locked -p fconc-cli -- forecast register --lane RL-CON-04 --period 2026-11 \
  --artifact fixtures/forecast/round_guess.json --tokens fixtures/forecast/round_guess
```

The example guesses by hand how commercial and office building changed from October to November 2026. Census publishes
that on 4 January 2027, so the cutoff is 2 January. The first command prints each forecast's digest and a request for
a time stamp. The second one also has the answers of DigiCert's time stamp authority, which signed both digests on 26
December, and both forecasts count. With `--store DIR` they are kept in a ledger, which can hold the project's own
beside them.

The program sends nothing and does not know what time it is. `authority.how` in its answer is a shell line that sends
the requests with `curl` and puts the answers where `--tokens` finds them. Only the digests leave your machine. A
forecast that changes afterwards has another digest and needs another time stamp, and a ledger refuses a second
version by the same method with 222.

`fconc robot-docs file archive/forecasts/terms.json` lists the lanes with their series, and `fconc robot-docs forecast
register` tells every field of the file. A forecast that counts is one that was made in time. That says nothing about
skill, and it enters none of the project's own tests: such a test has to be sealed before the first figure that it
uses.

## See whether forecast ranges hold what they promise

A forecast with an 80% range should hold the outcome in 8 of 10 cases, and half of the outcomes should lie below its
middle. The MSHA lane forecasts how the mill hours of each cement plant change over a year. Its range runs from the
lowest to the highest of the plant's last eight changes. This file replays that rule on every quarter since 2003:

```bash
cargo run --locked -p fconc-cli -- forecast calibration --input archive/forecasts/replays/rl-con-08.json
```

The ranges held 5,643 of 7,640 outcomes, or 74%. The outcomes leave a true share between 69% and 76%, so the verdict is
`Miscalibrated`, and the fault is `TooNarrow`: the rule promises too much. Part of that is arithmetic. If changes were
all alike, a ninth would fall between the lowest and the highest of eight in only 7 of 9 cases.

- **Where it errs.** A tenth of the outcomes should lie below the range and a tenth above it. It was 13% on each side.
  The middle is a little low: 3,400 outcomes lie below it, which is 45%.
- **All plants of a quarter are one try,** because one recession hits them all. Counting each outcome as a try would make
  the answer look far more certain than it is. Neighbouring quarters go together a little as well. Allowing for that, the
  shortfall is still 7 standard errors.
- **Strata.** A file may name conditions, such as hot and cold weather. Each is judged as well, since a rule can be right
  on average and wrong in one of them.
- **Two alarms** may watch forecasts for as long as they run: one for ranges that hold too much or too little, and one
  for forecasts that are all too high or all too low. The chance that either ever goes off wrongly stays below the
  budget that the file names. Where forecasts overlap in time, that holds only if they are independent, as the file
  must then state. Here the first goes off after 53 of the 95 quarters, and the second stays quiet.
- **Against another rule.** The file also holds the losses of a baseline. This rule loses 30% less than one that repeats
  the latest change. That baseline states no range, which the score punishes by itself, so this is no sign of skill.
- **A claim** in the file that the forecasts are calibrated is refused with 247 unless the outcomes bear it out.

This is a replay, not a forecast. Nobody wrote these ranges down in advance, MSHA's file holds later corrections, and
only plants that are still open are in it. It counts for no skill, and the registered forecasts stay as they are.
`python3 -I tools/week1/replay_coverage.py --check` rebuilds the file from the archive and prints the standard errors.
For real forecasts, `python3 -I tools/week1/lane_report.py rl-con-07-rmx` writes such a file from those that have
settled. So far that lane has three outcomes, far too few for a verdict.

The two lanes on cement shipments do worse. USGS keeps every monthly report as it was issued, so this replay uses only
what was public before each cutoff, and it is scored on the numbers first printed:

```bash
cargo run --locked -p fconc-cli -- forecast calibration --input archive/forecasts/replays/rl-con-01.json
cargo run --locked -p fconc-cli -- forecast calibration --input archive/forecasts/replays/rl-con-02.json
python3 -I tools/data_rho/mis_replay.py --check
```

- **By origin,** shipments and clinker: 3,696 of 5,346 outcomes held, or 69%. **By destination:** 4,656 of 7,225, or 64%.
  Both are `Miscalibrated`, and the first alarm goes off after 32 and after 25 months with a forecast.
- **The registered test is easy to pass.** Its baseline repeats the latest change and has no range, which the score
  punishes by itself. On past spans of 24 months the test finds the first lane's rule better than that baseline in 11 of
  19. Against a plain range of the last three years it does so in none of 17. So a pass will not show skill by itself.
- **April, May and June never get a forecast.** The rule needs six months of a year in one report.

## Forecast cement from its weather

USGS prints a month of cement about ten weeks after it ends. By then the month's working days and its weather are long
known. Two lanes use that. They forecast the same outcomes as the first two cement lanes, from three things:
- the working days, Saturdays, rain and cold of the month and of the same month a year earlier. Rain and cold are NOAA's
  daily figures for the 48 contiguous states since 2004;
- how each state's shipments changed in the last 3 and 12 months;
- how odd the same month of last year was.

For November 2026 the rule says that the US shipped 5.5% more cement than in November 2025, with an 80% range from 0.1%
to 10.9%. That was registered and timestamped on December 24, 2026, and USGS will answer it early in 2027.

On past months, always from the reports of that time, the rule's loss was smaller than that of three others:

| | Than the first lanes' rule | Than a range of the last 36 changes | Than itself with other years' weather |
|---|---:|---:|---:|
| By destination | 39% | 35% | 19% |
| By origin | 24% | 19% | 5% |

```bash
cargo run --locked -p fconc-cli -- forecast calibration --input archive/forecasts/replays/rl-con-01-wx.json
cargo run --locked -p fconc-cli -- forecast calibration --input archive/forecasts/replays/rl-con-02-wx.json
python3 -I tools/data_rho/wx_replay.py --check
python3 -I tools/twin/state_weather.py show Texas 2026-05
```

- **How often it was ahead** of the range of the last 36 changes: by destination in 202 of 210 months, by origin in 187
  of 210 months.
- **Do its ranges hold?** Not quite. By origin 4,137 of 5,335 outcomes held, and by destination 6,121 of 7,998. That is
  78% and 77% where 80% is promised, and both are `Miscalibrated`. The upper end is too low: 12% of the outcomes lie
  above it, where a tenth should.
- **This is no proof of skill.** The rule was chosen on the months to 2017, and the later ones were looked at too before
  it was registered. Only the months from November 2026 on count.
- **The registered test is strict.** It is the second on each lane, so it may err only a third as often as the first:
  once in 360 times. It would have passed in 91 of 176 past spans of 24 months for the destinations and in 63 for the
  origins. The owner has not ruled on this design; the sealed record says so.

`tools/week1/wx_model.py` holds the rule, and `tools/week1/PRELEDGER.md` the monthly steps.

## Look up what USGS first printed about a month of cement

USGS corrects its monthly cement survey for up to two years, and its page shows only the last word. The archive here
holds every report since 2005 as it was issued: shipments by origin and by destination, and clinker, for each state or
district.

```bash
python3 -I tools/data_rho/mis_archive.py show
python3 -I tools/data_rho/mis_archive.py show 2A Wisconsin 2020-10
```

The first command counts what is there: 258 reports with 46,154 monthly figures, of which later reports changed 9,347.
The second shows one of them. Wisconsin's portland cement for October 2020 first came out as 102,160 tons, and a month
later as 214,443. Only the report for June 2024 is missing, because USGS does not serve it. `show 2A` lists the rows of a
table. A withheld figure stays `W`.

The rows of the reports add up to their printed totals. `tools/data_rho/test_mis_archive.py` tests that on 13,857 sums:
until 2023 three are off, by misprints of USGS. Since 2024 the destinations miss their total by up to 0.02%.

## Replay the public PPI forecasts

The PPI tape holds one batch of twelve forecasts per month across six BLS producer price series: November 2026,
recorded on November 30, and December 2026, recorded on December 22. Each series has an empirical forecast and a
seasonal-naive comparison. The rows keep their original `Unwitnessed` field; their sidecar holds a verified
timestamp for each one. They contribute zero to the skill count.

```bash
tape=archive/forecasts/rl-con-03.jsonl
python3 -I tools/week1/preledger.py verify $tape
cargo run --locked -p fconc-ledger --example replay_preledger -- $tape $(shasum -a 256 $tape | cut -d' ' -f1)
```

The second command verifies the tape against the supplied SHA-256, imports the original lines and rebuilds every
row from the journal's content store. The tape grows each month, so the example computes its digest; to detect a
changed tape, pass a digest you kept yourself. The command reports the journal head and Merkle root. Add
`--witness-sha256 SHA --publish DIR`, with the digest of `archive/forecasts/rl-con-03.witness.jsonl`, to archive
these forecasts together with their signed timestamp records. With the reported checkpoint,
`--restore` recovers the tape and `--restore-witness` recovers the timestamp sidecar.
[Forecast protocol and recording instructions](tools/week1/PRELEDGER.md) · [Original recording and replay](https://github.com/Dicklesworthstone/franken_concrete/actions/runs/46479352535)

## Keep the real forecasts in a ledger cell

`fconc forecast import-preledger` checks a tape and its signed timestamps, then keeps the lines, unchanged, in a local
cell. Several tapes can share one:

```bash
cargo run --locked -p fconc-cli -- forecast import-preledger \
  --tape archive/forecasts/rl-con-03.jsonl --store ./forecast-cell
cargo run --locked -p fconc-cli -- forecast import-preledger \
  --tape archive/forecasts/rl-con-04.jsonl --store ./forecast-cell
cargo run --locked -p fconc-cli -- ledger verify --store ./forecast-cell
```

A forecast counts if it was written, and its digest signed by the timestamp authority, before its cutoff. The answer
gives, for each lane, how many forecasts the cell holds and how many of them count. If a line was altered, a timestamp
belongs to another forecast, or a method forecasts the same month twice, the command refuses with 222 and writes
nothing. Running it again adds nothing. It says when a forecast was made, not whether it was any good.

The command checks the timestamps with a verifier written in Rust. The scripts under `tools/week1` have their own, and
`cargo run --locked -p xtask -- check-anchor` requires both to count the same forecasts. The tapes under
`archive/forecasts` stay the originals.

## Score a complete hypothetical forecast

`fconc forecast score` now computes exact weighted quantile, Winkler interval, WIS, binary Brier and
categorical Brier losses. Scalar rules require an explicit target unit shared by all predictions and the outcome.
The output retains the full forecast, each weight or alpha, the normalization and an exact rational score.

```bash
./target/debug/fconc forecast score --rule quantile \
  --quantiles '0.25:0:2;0.5:2:1;0.75:4:0.5' --outcome 3 --unit tonne
./target/debug/fconc forecast score --rule wis \
  --median 5 --intervals '0.2:0:10;0.5:3:7' --outcome 12 --unit index_points
./target/debug/fconc forecast score --rule brier --probability 0.8 --outcome 1
./target/debug/fconc robot-docs schema FMT-FORECAST-SCORE-IN-1
```

These return **17/8 tonne**, **5 index points**, and **1/25** respectively. Lower loss is better. Quantile weights
are not normalized; categorical Brier sums the errors across all categories and therefore differs from the
binary convention. Crossed quantiles, incoherent WIS intervals and invalid probability distributions refuse 244.
No probability clipping, sorting or automatic repair occurs.

This is the exact-arithmetic slice of BD-058. These Sim calculations do not register or witness a forecast,
authenticate an observed outcome, count skill, or implement CRPS, log score or inference. The eight claim-limit
flags remain false. `fconc robot-docs forecast score` shows every example.

## Ask whether a figure may be used

Each plant's reported CO₂ is kept as a claim: what was said, about what, and where and when it was read.
`claim assess` tells what that claim was worth on a day, and whether it may be used in the way you mean.

```sh
fconc claim assess --plant 2300284 --for decide
fconc claim assess --plant 2300284 --for decide --as-of 2026-12-01
fconc claim assess --plant 0405976 --for decide --taken-for reported-co2e
fconc robot-docs claim assess
```

The first command allows it: Ste. Genevieve reported 2,966,781.118 tonnes of three gases, counted as CO₂, and the
claim names the risk that comes with such a figure. EPA's workbook agreed with all 91 figures, which the claim counts
as a risk of 1 in 93 that one was misread. The second command is refused (402). On December 1 nobody had opened the
workbook yet, so nobody could say how often a figure is misread.

The third is wrong in three ways. Gem Hill, California, sent no kiln report. So its claim is not about reported CO₂
(405), it tells no risk (402), and "none found" is no number to decide by (207). The refusal is always the first one
in a fixed order, and `also_failed` lists the others, so you can mend them all at once.

`Known` means that this is what the plant reported, not that the figure is right. With a decision, write down
`digest`: it shows later what was known on that day, whatever has come in since.

## Inspect evidence derivations

The canonical `fconc-core::claim` module now computes the evidence partial order, transform ceilings,
origin/availability checks, exact validity support and the decision-grade metadata fold. Arithmetic on two
Measured inputs is Derived; an exact conversion preserves its input class; incomparable classes such as
Transferred and ModelledUncalibrated meet at Assumed. Copies retain every ancestral origin, latest availability
and validity restriction, so they cannot hide synthetic inputs or widen a model's support.

Exercise that algebra from the CLI:

```bash
./target/debug/fconc evidence derive --transform arithmetic --inputs Measured,Measured
./target/debug/fconc evidence derive --transform copy --inputs ModelledUncalibrated,Transferred
./target/debug/fconc evidence derive --transform extraction --inputs Measured
```

These return Derived, Assumed and Assertion respectively, with the transform ceiling, input meet and binding
constraint. The declared input labels are hypothetical: they do not authenticate observations or validate a
model. The enclosing envelope remains Synthetic/Assumed and non-decision-grade, now computed through the same
core summary used by library consumers. Support admission refuses missing/out-of-domain calibration support;
cutoffs reject information that arrived later; observed Shadow/Replay records retain their observed origin.

This is the evidence algebra and metadata admission slice of BD-006/BD-055. Content-addressed Claim bodies,
authenticated source records, risk-wrapper validation, authority/adoption and durable assessments remain open.
Calculator envelopes therefore do not invent persisted Claim IDs or claim/state pairs.

## Audit source rights before using data

The source-admission kernel checks each operation separately and retains the obligations of every
supplied ancestor. Run a complete source-rights audit from the repository root:

```bash
cargo run --locked -p fconc-cli -- sources audit --input fixtures/sources/attribution.json
cargo run --locked -p fconc-cli -- sources audit --input fixtures/sources/unhashed_terms.json
cargo run --locked -p fconc-cli -- robot-docs guide
```

The first example admits the declared produced-work publication with its inherited attribution.
The second reports unknown analysis rights because the terms are unhashed. A completed audit exits
0 in both cases; inspect `admitted` and `violations` before using the result. No access, cache,
export or publication is performed.

The report includes all nine operation rights, every inherited source-tagged obligation and all
blocking findings. Permissions bind one source, operation, terms digest and permission reference;
one grant cannot satisfy another ancestor. Notices, commercial purpose, shared adaptations,
cache limits, credentials and contractual restrictions are checked in their applicable contexts.
An ODbL derived-database obligation is distinguished from produced-work publication.
Tenant and CBI confidentiality remain separate from licence permissions.

`registries/sources.toml` holds the real rights of the 58 sources this project uses. Each publisher's terms page is
stored under `archive/terms/`, and every right beyond access cites a sentence quoted from one of those pages. Two
findings from reading them: EIA puts all its data in the public domain, and Statistics Canada's licence forbids linking
its data to identify a business. `cargo run -p xtask -- check-rights-ev` hashes the pages, finds each quote in its page
and refuses a right that no quoted sentence grants. `tools/week1/capture.py` reads the same file and will not fetch a
source whose terms do not let us keep a copy.

Inputs declare the source metadata, permission references and intended destination; the audit
does not authenticate them or establish that real ancestry is complete. The complete input is
bound to the response digest. This advances BD-003's admission kernel and canonical CLI;
mirror/export enforcement, authenticated permissions and the full integration gates remain open.

## See what the archive holds and what each source allows

```bash
cargo run --locked -p fconc-cli -- mirror catalog
cargo run --locked -p fconc-cli -- mirror rights --source USGS-14 --op CommercialAnalysis
cargo run --locked -p fconc-cli -- mirror rights --source DOT-TN --op CommercialAnalysis
cargo run --locked -p fconc-cli -- mirror verify --repo .
cargo run --locked -p fconc-cli -- mirror clocks --source USGS-14 --at 2026-12-01T00:00:00Z
```

`mirror catalog` lists every source in `registries/sources.toml`: what its publisher allows, use by use, and how many
files the archive holds of it, from when, and how many were lost.

`mirror rights` answers for one source and one use. The second command says yes and shows the sentence that allows it,
with the publisher, the address and the day it was read. The third says no: Tennessee's terms do not mention
commercial use, and silence is not permission. Read `allowed`, not the exit code, and meet the listed `obligations`.

`mirror verify` hashes every archived file again and compares it with the capture manifest. A missing file is
refused with `FCONC-REF-272`, a changed one with `FCONC-REF-222`. The largest files are kept outside the repository, so
the command above exits 4 and lists them as `NotChecked`; `--objects` names their folder and checks them too.

`mirror clocks` gives each file's dates: the period it covers, when it was published, when the server last changed it,
and when it was captured. Where the capture recorded no period, it was read from the file, and `covers_from` says where.
With `--at` it also says which files a forecaster could have had at that time. Only the ones marked `InHand` are safe
for a replay; a file published in time but captured later can hold a revision.

The answers about rights are this project's reading of the terms, not legal advice.

## Check source clocks and historical archive support

`sources availability` makes the source-availability checks executable:

```bash
cargo run --locked -p fconc-cli -- sources availability --input fixtures/sources/availability.json
```

It separates regulatory effective time, reporting deadline, expected publication, successful fetch and
observed release. Failed queries and unpublished or withheld responses remain distinct from an evidenced
true zero. The fixture retains a missed publication, explicit window expiry, an API failure and late recovery.
Confirmed discontinuation or an effective repeal stays retired even when historical data remains accessible.

Archive checks use exact half-open support intervals, explicit partial gaps and first-print capture times.
Prospective collection cannot manufacture a historical first print. Every requested support receives a result,
including refused rows, so check each row's `admitted` field. Scoped availability assertions retain their
searched catalog, exclusions, coverage and immutable supersession history; they do not claim universal absence.

This advances the source-clock and archive-admission prerequisites of BD-058/BD-010. Supplied metadata remains
unverified, no network request or durable write occurs, and these checks do not establish forecast skill.

## Certify an answer and run it again

`certify` runs any command that only reads its own words and named files, and prints what is needed to run it again:
the words, the digest of each file, the rules of the arithmetic and the digest of the answer. `replay` takes such a
certificate, checks that the files are still the same, runs the command and refuses unless every byte of the answer
comes back. The answer is the exit code and the envelope's `data`. The rest of the envelope, such as the program's own
digest, may differ.

```bash
cargo run --locked -p fconc-cli -- certify econ replay --input fixtures/econ/multi_exposure.json > /tmp/fconc-certificate.json
cargo run --locked -p fconc-cli -- replay --certificate /tmp/fconc-certificate.json
# A certificate of the same command that another build made, on a Linux server:
cargo run --locked -p fconc-cli -- replay --certificate fixtures/certificates/econ_exposures.json
```

Another answer refuses with 221, a changed file or an edited certificate with 222, and a missing numeric profile with
241. Every command calculates in whole numbers and fractions, so its certificate promises `Exact`. The one exception
is `twin bounds`: it inverts a matrix in floating point, uses only operations that are the same on every machine, and
promises `BitwisePortable`. A certificate that promises more than its command gives refuses with 220.

Some answers come from tables inside the program, such as those of `twin plants`. A newer program with newer tables then
rightly gives another answer, and the certificate names the program that gave the old one. A replay may take a day,
whatever time the command had: no answer in time is not another answer.

`doctor`, `gym env`, and the commands that write or read a whole folder can have no certificate. Paths are kept as they
were given, so replay from the folder where the command ran. Nobody signs a certificate: it says how an answer was
worked out, not that the inputs are true, and a wrong method gives the same bytes twice as well.

[`reference/certificate.py`](crates/fconc-ledger/reference/certificate.py) makes and checks certificates without any of
the Rust. It made the first hundred in `fixtures/certificates/registered.jsonl` from answers that the program had given
on a server; `xtask check-certificates` replays them all.

## Replay complete supplied scenarios

Three read-only commands exercise the economic, conservation and forecast cores with exact file-driven inputs.
Run these from the repository root after building the CLI:

```bash
cargo run --locked -p fconc-cli -- econ replay --input fixtures/econ/multi_exposure.json
cargo run --locked -p fconc-cli -- econ replay --input fixtures/econ/fx_disc_01.json
cargo run --locked -p fconc-cli -- econ replay --input fixtures/econ/partial_settlement.json
cargo run --locked -p fconc-cli -- ledger audit --input fixtures/conservation/calcination_capture.json
cargo run --locked -p fconc-cli -- ledger audit --input fixtures/conservation/kiln_carbon.json
cargo run --locked -p fconc-cli -- forecast replay --input fixtures/forecast/paired_replay.json
```

**Economic lifecycles.** `econ replay` recognizes an immutable subject/component/period/party exposure,
remeasures its value after new information, and closes it through actual settlement or release. Changing an
alias or overlapping period cannot recognize the same loss again. Every actual payment retains its own ID,
date, entity, class and monetary axes. Recognition and remeasurement never become cash. Discounted values
remain rational monetary quanta, so the discount fixture gives exactly **2000/11 USD** for a 200 USD payment
discounted by 10/11. The multi-exposure fixture settles two projects, releases a delay exposure and leaves a
warranty open. It reports actual cash PV **2900/11**, open liability **25**, accounted PV **3175/11**, and an
exactly zero reconciliation residual. Failed operations leave all core book state unchanged.

The economic file has `version: 1`, `anchor_us`, `money {currency, nominal_year, basis}` and ordered `events`.
Events use `recognize`, `remeasure`, `partial_settle`, `settle` or `release`; the complete fixtures show each
operand and causal reference. `partial_settle` records actual payments while retaining the same exposure
and an explicit `remaining_value_major` for the unpaid obligation. The remaining value excludes the new
payments. Each payment is discounted at its own date, and the remaining liability is discounted at the
event date. The resulting adjustment is cash PV plus remaining-liability PV minus the previous liability PV.
Even a zero remaining valuation stays open until an explicit final `settle` or `release`.

With many dates, write the discount factors as decimals. Fractions with many different denominators, such as those
of simple interest on different days, soon have no common denominator that fits: a trial year of 30 claims stopped
with refusal 172 at the ninth, and the same year with factors of six decimals went through.

The partial-settlement fixture begins with a **$100** liability. It records **$30** of cash at a discount
factor of 0.95 and an **$80** remaining liability valued later at 0.90. The exposure stays open with cash
PV **$28.50**, liability PV **$72**, and a **$0.50** adjustment. A final **$90** payment at 0.85 closes the
same exposure: total actual cash is **$120**, total cash PV is **$105**, settlement adjustments total **$5**,
and the reconciliation residual is exactly zero.

The durable economic journal stores partial settlements with the complete original operands, replays them
after reopening, and returns the original acknowledgment on an exact operation retry. Failed payments or
invalid remaining valuations change neither the book nor the committed journal. Existing full-settlement
records retain their encoding. Shared caps, alternatives, nested losses, allocation, supersession and
signed recoveries remain outside this additive contract.

**Conservation.** `ledger audit` checks supplied species formulas and balanced reaction rows, derives production
from reaction extents, and closes every affected species and element. Internal transfers have both endpoints:
capture moves carbon into storage. Separate checks cover one-basis HHV/LHV energy, delivered-mass identities,
and equal debits/credits. The fixture calcines carbonate, captures CO2 and moves it into storage. Raw scale
observations remain unchanged: a **+0.7%** scale discrepancy is reported, with causal attribution indeterminate.
Verified half-even arithmetic receipts are reported separately; they cannot be reused or supplied as a plug.
When observations exist, each supplied nonzero receipt must be linked to the nonnegative exact reading it
produced. The schema marker is `fconc.conservation.scenario.v1`.

**Where a kiln's carbon goes.** A scenario may say where the carbon of each fuel and mineral comes from. The audit
then reports the carbon at the end (clinker, kiln dust, air, capture plant, storage) and the CO₂ of every move by
origin: limestone, fossil fuel or biomass. `kiln_carbon.json` burns coal and a partly biogenic waste fuel for one
tonne of clinker, captures half of the CO₂ and loses a little of it. Do not add the moves up: a kilogram that is
captured and then stored has a row for each. Without the origin of one fuel the audit reports nothing and refuses. The
origins are the scenario's own statements, and no credit or CO₂e follows from them.

**Paired forecast scorecards.** `forecast replay` requires a complete declared series-by-period panel of candidate
and baseline registrations. It preserves original registration/build/source SHA-256 references and refuses
changed targets, revisions, late inputs, incompatible score specifications and mixed lanes/protocols. An
unresolved outcome remains an explicit row and stays in the denominator. The supplied two-series/two-month
fixture has **4 expected pairs, 3 resolved, 1 unresolved, and 1 complete period**; its complete-panel mean is null.
Series average within calendar periods, so adding series cannot inflate the number of time periods. The schema
marker is `FMT-FORECAST-REPLAY-1`; the fixture shows the complete registration, target and resolution objects.

Inputs are regular UTF-8 JSON files up to 4 MiB, with arrays up to 4096 entries. Exact amounts, counts and
microseconds use decimal strings; a rational may instead be an already reduced `{numerator, denominator}`
object with string components and a positive denominator. Economic `version` and `nominal_year` are bounded
JSON integers. Unknown or duplicate fields, exponent syntax and floating JSON numbers are refused. Successful
responses bind both the exact file-byte digest and the complete result, including original forecast metadata.

These commands replay supplied Sim inputs. They perform no durable writes, authenticate no source or witness,
and grant no operational or sealer authority. Forecast replay contributes **zero** to skill and performs no
inference. Exact label matching does not establish physical measurand/support equivalence. `robot-docs COMMAND`
and the core/ledger contracts tell the APIs and remaining boundaries.

## Preserve and recover a local ledger

The `fconc-ledger::durable` backend stores the existing canonical journal and content-addressed bodies on disk.
It holds an exclusive OS writer lock, persists writer generations across restarts, publishes objects before the
journal head, and rebuilds the same world/segment projections when reopened. A failed publication disables that
writer handle until the committed checkpoint has been inspected.

Create a fresh directory with two synthetic delivery events, close the writer, reopen it and verify the retained
checkpoint:

```bash
cargo run --locked -p fconc-ledger --example durable_journal -- ./toy-ledger
```

The example refuses an existing directory. It prints the exact cell, sequence, journal digest and MMR root.
Applications use `DurableJournal::create` or `open`, then `append` with the current writer token. `verify` reads
the complete committed prefix; `restore_verify` additionally requires an independently retained checkpoint.

Inspect that store through the CLI:

```bash
cargo run --locked -p fconc-cli -- ledger verify --store ./toy-ledger --json
cargo run --locked -p fconc-cli -- ledger recover --store ./toy-ledger --json
cargo run --locked -p fconc-cli -- ledger restore-verify --store ./toy-ledger \
  --cell 1 --seq 2 \
  --last a169693130c590529a01f775ae50759dd26a40b3998df56f3537bde86664551f \
  --root e0e768578ed67bb754f86ad8ea4c19db3856db66bf60d42cbc72f49bb4ea075b --json
```

Those expected digests belong to the two-event example above. For another store, use its independently retained
checkpoint. `ledger recover` previews the committed checkpoint, exact journal suffix length and uncommitted
filenames without modifying the store. `ledger recover-apply` takes the same four checkpoint options as
`restore-verify`, moves the uncommitted bytes into `orphans/` with a receipt, and refuses any other checkpoint with
**239**. Close the active writer before these commands; an open writer handle fences them with refusal **224**.

An interrupted append produces refusal **240** until recovery. `recovery_plan` is read-only;
`recover(path, expected_checkpoint)` rechecks the prepared checkpoint and archives the exact uncommitted suffix
and orphan files under a durable receipt before cleanup. A complete-looking suffix is never promoted, and a
new committed head is never rolled back. A damaged committed object remains corruption (**222**); a mismatched
restore checkpoint refuses **239**. See the [storage contract](crates/fconc-ledger/CONTRACT.md) for the file format,
failure semantics and API scope.

This is the local storage slice of BD-008/BD-057. It does not authenticate principals, execute certificates, send
outbox effects or qualify the full cross-platform crash gate. The example for the public price forecasts can
also publish immutable checkpoint archives; `durable_journal` exercises the appendable backend.

### Back up a ledger

Copy the committed history into a folder, best on another disk, make a new ledger from the copy, and read that with
a second program:

```bash
mkdir -p ledger-backups
cargo run --locked -p fconc-cli -- ledger backup --store ./toy-ledger --to ./ledger-backups --json
cargo run --locked -p fconc-cli -- ledger restore --from ./ledger-backups --store ./restored-ledger \
  --cell 1 --seq 2 \
  --last a169693130c590529a01f775ae50759dd26a40b3998df56f3537bde86664551f \
  --root e0e768578ed67bb754f86ad8ea4c19db3856db66bf60d42cbc72f49bb4ea075b --json
cargo run --locked -p fconc-verify -- ledger ./restored-ledger --checkpoint 1 2 \
  a169693130c590529a01f775ae50759dd26a40b3998df56f3537bde86664551f \
  e0e768578ed67bb754f86ad8ea4c19db3856db66bf60d42cbc72f49bb4ea075b
```

`ledger backup` prints the checkpoint. Keep all four parts of it somewhere else: a restore asks for them, and refuses a
file that is damaged or holds something else (**222**), and a folder that has only other backups of this ledger
(**239**). The backup folder has to exist, since a folder made by the command could stand where a disk is not mounted.
`ledger restore` replaces nothing. It builds the new ledger beside its place, checks it, and moves it there whole. Do not
write to the old ledger after that: one ledger has one writer, and two histories of it cannot be joined.

`fconc-verify ledger` reads a ledger with a reader of its own, which shares only the hash function with the code that
wrote it. `fconc-verify backup FILE` does the same for a file in the backup folder, so you can check a copy without
restoring it. Both take the four parts of the checkpoint;
without them, an older copy that is whole passes too.

### Have a ledger's state signed

Whoever can write to a ledger's folder can write all of it again, with other entries and digests that fit. Then
`ledger verify` finds nothing wrong. A time stamp from outside makes that visible:

```bash
cargo run --locked -p fconc-cli -- ledger anchor --store ./toy-ledger --json
cargo run --locked -p fconc-cli -- ledger anchor --store ./toy-ledger \
  --anchor fixtures/ledger/toy_anchor.txt --token fixtures/ledger/toy_anchor.tsr \
  --as-of 2027-01-26T00:00:00Z --within 31 --json
```

The first command prints the ledger's state as one line (`anchor.text`) and a request that holds only the line's
digest. An authority signs the digest together with the time; `authority.how` is a shell line that sends the request
to DigiCert and keeps line and answer in a new folder. The program itself uses no network.

The second command holds the practice ledger against its line, which DigiCert signed on December 27, 2026 (UTC). The
ledger still begins with those two entries, so the answer is good, and later entries would do no harm. If an entry is
gone, another stands in its place or it is another ledger, it refuses (**239**). An anchor more than `--within` days
old at the time you give is refused too (**225**); without `--within` it is 31 days.

Keep the line and the authority's answer apart from the ledger. They show that exactly these entries existed at that
time, and not that they are true. Someone who writes a ledger again can have the new one signed as well, but only with
a later time.

### Persist conserved inventory

`conservation::persistence::ConservedJournal` connects the physical balance checks to durable publication.
It stores one immutable chemistry/opening record followed by checked modeled transitions in a dedicated Sim
stream. Every append validates the candidate inventory before publication; reopening verifies the stored
bytes and replays every domain check. Even valid journal hashes cannot make a nonconserving transition pass.

```bash
cargo run --locked -p fconc-ledger --example conserved_journal -- ./conserved-ledger
```

This example transfers ten moles of CO2 from Gas to Captured, refuses a subsequent transfer that claims only
nine moles survive, verifies the unchanged checkpoint, and reopens the exact accepted inventory. It prints
the retained checkpoint and leaves the new directory available for inspection. The bounded API accepts at
most 4096 transitions after its opening and refuses the next append before publication. An uncertain write
disables inventory reads until explicit recovery and reopening. Typed `open` advances the fencing epoch
before domain replay, so even a failed domain replay may invalidate an old writer token.

Raw observations and arithmetic receipts remain separate audit inputs; their residuals do not become material
flows. See the [conserved persistence contract](crates/fconc-ledger/CONTRACT.md#durable-conserved-sim-inventory)
for the API, canonical encoding, limits and recovery behavior.

## Rehearse a release

Nothing has been released yet. `release/dsr/` describes how [dsr](https://github.com/Dicklesworthstone/doodlestein_self_releaser)
would build `fconc` and `fconc-verify` for Linux and for Macs with Apple's chips. The first command below asks `dsr` what
it would do, in a temporary folder with settings of its own; it builds and publishes nothing. The second reads what
`tools/head_green.py` brought back and names every gate that still stands between that commit and a release.

```bash
python3 -I tools/release.py plan
python3 -I tools/release.py qualify "target/head-green/$(git rev-parse HEAD)/head-green-out"
# A file, its .minisig and the public key of whoever should have signed it. No network:
cargo run --locked -p fconc-verify -- signature fixtures/release/test-key.pub fixtures/release/signed.txt.minisig fixtures/release/signed.txt
```

`qualify` writes a receipt only if every gate in force has a passing record of that commit. A second receipt binds each
built file to the same commit, toolchain, dependencies and machine type, and `fconc-verify release` compares the two.

## Start here

| If you want to… | Read |
|---|---|
| Understand the product and its bets | [`COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`](COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md), Parts 0 and I |
| See what gets built first, and when each milestone exits | Plan §41 (milestones M0–M4) and §43 (bead table) |
| Pick up work | The issue graph in [`.beads/`](.beads/) (below) |
| Know how the plan was made and revised | [`CHANGELOG.md`](CHANGELOG.md) and [`planning/PLAN_LOG_2026-11.md`](planning/PLAN_LOG_2026-11.md) |

## The plan

The plan has 18,350 lines in seven parts. Part 0 is document control. Part I is the thesis. Part II is the epistemic
core: claims and evidence, units and money, identity, forecasts, refusals and the ledger. Part III covers the chain
from kiln-feed chemistry to markets, regulation, carbon, accounting and capital. Part IV is the gym, agency and the
agent surface. Part V covers the substrate, sibling projects, FrankenSim and public data. Part VI covers
verification, gates, kills and risks. Part VII covers milestones, work packages and beads.

It is organized around five flagship worlds:

| Id | World |
|---|---|
| FC-1 | Metro ready-mix: 5–12 plants, 60–150 trucks, sealed jobsites and traffic, frozen rivals |
| FC-2 | Integrated cement plant: one preheater/precalciner line, cooler, two finish mills, silos, terminals |
| FC-3 | Precast/prestressed: beds, forms, curing, yard, engineering queue |
| FC-4 | Regional integrated company, with books through franken_accounting |
| FC-5 | National network twin: every clinker and grinding plant and major terminal; imports by customs district |

The plan defines 237 gates, each with a pass rule and its arithmetic, and 67 kill criteria, each with a fallback.
It spans five milestones:

| Milestone | Month | Exit |
|---|---|---|
| M0 | 0–3 | Spine, public-data mirror, sealer, Day-1 forecast tape |
| M1 | 6 | `Micro-Drum-01` (a sealed 3-plant ready-mix world) and `CementSpine-0` closed |
| M2 | 12 | Full FC-1, the FC-2 kiln, delivered-cost FC-5 |
| M3 | 18 | FC-3 precast; FC-5 behind the Fence; FA bridge live |
| M4 | 24 | FC-4 integrated company |

A milestone exits by one rule (IR-28 G01): every gate it lists has a terminal record. That record is one of a pass, a
fired kill whose fallback is green, an `InsufficientEvidence` verdict where the gate allows it, or `NotRun` for a gate
whose data has not arrived.

### How the plan is built

The assembled plan is generated. **Edit the parts, never the assembled file.**

```bash
cd planning
python3 -I tools/integrate/assemble.py --stats                      # parts + spine -> the assembled plan
python3 -I tools/integrate/xref.py ../COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md   # cross-reference check
```

- `planning/PLAN_SPINE.md` is binding on every part.
- `planning/plan_parts/` holds the parts (P01_lead, P2, P3A–C, P4, P5A–B, P6_lead, P7_lead and appendices A, B, D, G
  and H).
- Integration rulings IR-01 to IR-31 are recorded in plan §0.6. IR-31 is proposed and waits for the owner; its
  evidence is the [Vision Checklist](planning/integrate/reality_check/VISION_CHECKLIST.md) of 148 goals.

## The issue graph

The plan's bead table (§43) is turned into a [beads_rust](https://github.com/Dicklesworthstone/beads_rust) (`br`)
issue graph in `.beads/` (prefix `fcb`). It has 523 beads: 522 generated from the plan,
and one follow-up added by hand:

| Kind | Count | What each holds |
|---|---|---|
| Milestone epics | 5 | The milestone's §41 text, work packages and the exit rule |
| Seed beads | 151 | One per §43 row: dependencies, "done when", the plan excerpts it cites, the plan ids it owns, tests |
| Gate beads | 296 | One per gate leg: the verbatim definition, fixtures, how it can end, the kills that read it, tests |
| Kill beads | 67 | Trigger, disposition, quarantine and fallback, with tests that fire it and tests that don't |
| Deliverables | 3 | The Day-1 tape, the M0 smoke run, the economic-core fixtures |

The graph has 828 dependency edges and no cycles. Every registered plan id (formats, decisions, invariants, refusal
codes, fixtures, known-answer tests, exploits, open questions) and every planned command that is not built yet is owned
by exactly one bead. Every bead is meant to be readable without opening the plan.

```bash
br ready --json                 # what can start now (BD-001, BD-002, BD-090 at the outset)
br show <id>                    # one bead in full
bv --robot-triage               # graph-aware triage (never run bare `bv`; it opens a TUI)
```

The beads are generated from the plan. To change a bead, change the plan and rerun the chain. The full procedure is
in [`planning/integrate/beads/README.md`](planning/integrate/beads/README.md).

```bash
python3 -I planning/tools/beads/model.py && python3 -I planning/tools/beads/gen.py && \
python3 -I planning/tools/beads/own.py && python3 -I planning/tools/beads/gen.py && \
python3 -I planning/tools/beads/check.py && python3 -I planning/tools/beads/load.py && \
python3 -I planning/tools/beads/sync.py && br sync --flush-only && \
python3 -I planning/tools/beads/counts.py
```

## The code

A Cargo workspace on stable Rust 1.95.0 (`rust-toolchain.toml`, plan P-5), edition 2024, with no third-party
dependency in the core (ADR-PROG-13).

```bash
cargo test --workspace                          # unit, known-answer, golden and e2e tests
cargo clippy --workspace --all-targets -- -D warnings
python3 -I tools/quick_types.py                 # wrong types and unknown names in about 30 s, by rust-analyzer, without cargo; --fsim for workers/fsim. Not a compile
python3 -I tools/head_green.py                  # all of this block but its last line at one commit, as one remote rch job (GATE-HEAD-GREEN-01); --keep saves its gate records
python3 -I tools/readme_examples.py --build     # every `fconc` command in this file, and the results stated beside them
python3 -I tools/one_point.py run ledger --seed 7  # puts one small mistake at a time into the ledger's code, 59 drawn at random, and counts those that no test notices; also seal, conservation, rights, witness, calibration
cargo run -p xtask -- check-all                 # GATE-SCOPE-01, -CONTRACT-01, -REF-01 (registry and envelope legs), -LIFT-01, -UNIT-01, -MAIN-STABLE-01, -QUAL-FCR-01, -QUAL-CRIT-01, -QC-LB-01 (M0), -TZ-01, -QTY-EXACT-01, -OT-01 (M0), -CORE-01, -TICKET-LIMIT-01, -ATLAS-DAG-01, -FA-02, -CAPSULE-01 (reproduction half), -CLOSURE-01 (production and test), -FCST-SIZE-01 (M0, simulated), -FLAGS-01, -ANCHOR-01, -FCST-01, -REG-06, -CONS-01 (M0), -POST-01 (M0 toy), -KILN-SPECIES-01 (M0), -SCORE-01 (M0, Brier, genuine log and quantile scores), -CLAIM-01 (M0, no-laundering rules), -LEDGER-01 (M0, the journal rebuilt by xtask's own verifier), -CRASH-01 (M0 in part, a writer killed mid-publish and after each step, and the states a power failure may leave), -CONF-LATTICE-01 (M0, the confidentiality label), -REG-05 (M0 toy, three-valued regulatory logic), -UU-01 (M0 toy, UnmodeledRisk and Good–Turing), -DETERM-01 (M0 toy, recorded determinations), -ID-CONF-01 (M0, the identity evidence score), -TWIN-IDENT-01 (M0 toy, identifiability), -QC-PROT-01 (M0 toy algebra, the protocol run-out), -POST-03 (M0 toy, exposure identity and the consequence-cache key), -STACK-01 (M0, no verdict types in fconc-wire, Sim-only values stay in Sim), -ECON-01 (M0 toy, economic boundary), INT-AS-001 (M0, runtime identity and Cx call site), -ENV-01 (M0, strict FMT-ENV-1 example/envelope decode), -WIRE-LOSSLESS-01 (M0 leg a), -FQ-MASS-01 (M0 FC side), -SUITE-CONF-01 (M0 FC side), -REL-DSR-01 (M0 repo hygiene), -DATA-AVAIL-01 (M0, source clock/availability), -DATA-01 (M0, source rights, matdb 548, and Tenant/CBI 211/212/258 firewall), -DATA-02 (M0, both dates of each core source), -PROV-01 (M0, dual FMT-PROV-1 provenance and zero production readers), -TWIN-CAPM-01 (M0, the capacity measure on the twin's paths), -QC-RECOMP-01 (M0 toy, the old-chain optima recomputed), -DATA-RHO-01 (M0 in part, the lane planning record), -SPEC-EXEC-01 (M0, FX-ENV-EX/EPI, FX-GATEREC-01, FMT-VERBS-1 parity, FX-SPEC-MUT-01), -MS-DAG-01 (M0, milestone prerequisite DAG and 10/10 FX-MS-DAG-01 edges), -KILL-COHERENCE-01 (M0, FX-KILL-COHERENCE-01 kill/IE simulation), -TWIN-TABLE-01, -TWIN-CLOSE-01 (M1 leg), -TWIN-TERM-01, -SNAP-01 (in part: fly ash, cement, trends, bids and air records), -TWIN-WX-01, -TWIN-HAUL-01, -TWIN-HEAT-01, -TWIN-KILN-01, -TWIN-RMX-01, -TAPE-SETTLE-01, -TIME-01 (M1, a kept transcript has one trace of virtual time), -SOLVE-01 (M1, the exact solver against HiGHS on 120 mixes and against fractions on 120 hard problems), -RIGHTS-EV-01 (M0, the real source rights and the terms behind them), -REC-KEEP-01 (M0, a kept record of a whole run for every closed gate); records in target/gate-records/
cargo run -p xtask -- check-gym-loop            # GATE-LOOP-01: the 200 reported dispatch days; its record holds the comparison
cargo run -p xtask -- check-day-rules           # GATE-DSP-INVAR-01: the day engine's property tests
cargo run -p xtask -- check-twin-load           # GATE-TWIN-LOAD-01: each load's concrete against its sources and the Python reference
cargo run -p xtask -- check-day-ceiling         # GATE-DSP-CEIL-01: the ceiling on what a dispatcher can earn, and its method on days solved exactly
cargo run -p xtask -- check-ot-egress           # GATE-OT-01 (c): every command's example in a sandbox without a network (Linux)
cargo run -p xtask -- check-certificates        # GATE-LEDGER-01: replays 100 registered answers, and one for each example, on the real program
cargo run -p xtask -- check-seal-live           # GATE-SEAL-LIVE-01: attacks on the running sealer; NotRun (exit 4) until another user runs one
```

`fconc-core` so far holds `gaterec` (gate records and run logs, FMT-GATEREC-1), `det::ToolchainPin`, BLAKE3
lifted from FrankenSim (provenance in [`registries/lifts.toml`](registries/lifts.toml)), and plan §8's `units`,
`money` and `time`, checked canonical `ids`, and the exact `acceptance` quality calculations. `fconc-wire`
encodes their typed outputs and the generated verb registry; `fconc-cli` exposes the commands above. `fconc-verify`
is a second program, for checking ledgers, their backups and receipts: `fconc-verify release QUAL REL FILE` hashes a released file and demands every gate that
[`registries/gates.toml`](registries/gates.toml) asks of its milestone. A quantity
is an `i128` count of µg, 10⁻¹² m³ or 10⁻⁸ J. It carries a basis checked on every
operation: material, moisture state, support, and for CO₂ the origin, boundary, denominator and method. A basis
changes only through a bridge registered in [`registries/bridges.toml`](registries/bridges.toml), and a rounding
only through a receipted `QuantizationEvent`. `xtask` holds the
governance checks: the crate allowlist against [`registries/atlas.toml`](registries/atlas.toml), the
`CONTRACT.md` and refusal-ownership check, the dependency law and the module-boundary check. It also holds the
refusal-registry check, which compares [`registries/refusals.toml`](registries/refusals.toml) with the
`fconc-core::refusal` enum generated from it (`cargo run -p xtask -- gen-refusals`), and the lift check, which
checks every lifted file against its upstream commit through the git objects committed in
[`registries/lift-proofs/`](registries/lift-proofs/). The units gate runs 59 planted basis errors, 12 controls and
10⁶ round trips through each pair of exact bridges. The stable check holds main to Rust 1.95.0 with no feature
gates. Each check writes a gate record
and picks its leg from [`registries/gates.toml`](registries/gates.toml).

### Functional library slices

- **Exact arithmetic and allocation:** reduced rationals with widened intermediates, cause-bound half-even
  rounding and deterministic largest-remainder splits. Signed allocations conserve every quantum, including
  boundary cases that overflow naive intermediate arithmetic.
- **Material prices and FX:** evidence-referenced prices check the complete mass basis before costing. Dated
  FX quotes check currency direction, nominal year and validity interval; full-factor cancellation supports
  signed i128 amounts and differing currency scales without false intermediate overflow.
- **Identity and calendars:** typed canonical IDs and checked allocation; pinned civil projections with explicit
  DST fold/gap rules, source offsets and bounded support. Existing UTC and bitemporal APIs remain available.
- **Concrete acceptance in simulation:** exact f′cr floors and specimen-test means; immutable protocols and
  preregistered specimen assignments; sampling-order series evaluation; separate individual and trend triggers;
  and initial obligation algebra. Replay, Shadow and Real modes refuse. This is not an engineering approval.

Run the illustrative wet-mass → oven-dry mass → USD cost → CAD amount workflow:

```bash
cargo run --locked -p fconc-core --example quantitative_spine
```

It prints the exact quantization receipts and hashes of its synthetic input fixtures. Money quanta are
10⁻⁴ of a minor unit: one USD or CAD is 1,000,000 quanta; one JPY is 10,000 quanta. The example's FX rate is
illustrative, not a current market quote.

The core contract documents the remaining source-admission, durable-ledger and authority-verification work.
These library slices do not close the plan's full capability gates.

The plan's register lacked names for 37 codes and fixes for 76. Those have been written into the registry and
marked as not plan text.

## Repository layout

| Path | What it is |
|---|---|
| `COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md` | The assembled plan (generated) |
| `deep_research_prompt.md`, `deep-research-result-chatgpt.md` | The original research brief and its result: the program's first input |
| `MOR_CASE.md`, `MOR_CLAIMS.jsonl`, `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` | The modes-of-reasoning analysis: an evidence case (E-rows), 105 audited claims, and the report |
| `.mor/` | That analysis's run directory: raw passes, audits, reproduction scripts, final snapshot |
| `planning/STATE.md` | Where the project stands: decisions, what blocks what, and standing duties |
| `planning/PLAN_LOG_2026-11.md` | The dated operator log of how the plan was produced |
| `planning/PLAN_SPINE.md`, `planning/plan_parts/` | The plan's sources |
| `planning/research/` | Studies R2–R10, the public-data catalog (US and Canada) with samples, and the external deep review. R8 holds the sources of the dispatch days, R9 and R10 those of the kilns |
| `planning/mor_case_parts/`, `planning/idea_wizard/` | Sources of the evidence case; the idea-wizard pass (30 → 5 → 15) |
| `planning/brenner/` | The Brenner hypothesis workspace: passes, cross-examinations, adjudication, distillations |
| `planning/integrate/` | Review records: the deep-review disposition, two fresh-eyes rounds, the bead state |
| `planning/tools/` | Plan assembly and cross-reference checks, known-answer scripts, bead generation |
| `.beads/` | The issue graph (`issues.jsonl` is the shared record) |
| `Cargo.toml`, `crates/`, `xtask/` | The Rust workspace: shared core, lossless wire outputs, the `fconc` CLI and governance checks |
| `workers/fsim/` | The twin's heat physics on FrankenSim, outside the workspace: a kiln and a placed column, their real cases and the numpy models that check them |
| `registries/` | Normative registries: `atlas.toml` (crates, layers, allowed edges), `gates.toml`, `refusals.toml`, `bridges.toml` (basis bridges), `kills.toml` (kill dispositions), `lifts.toml` (files lifted from sibling repos) and `lift-proofs/` (the upstream git objects that bind each lift to its commit) |
| `archive/first-print/` | The Week-1 first-print archive (BD-002): `MANIFEST.jsonl` holds each capture's digests and time, and `periods.jsonl` the period of each file for which the manifest has none; files over 8 MiB are kept outside git, in a store that `tools/week1/objects.py verify` checks |
| `archive/regulatory/` | Pinned regulatory sources (GATE-REG-06): IRB 2026-36 with IRS Notice 2026-50, `MANIFEST.jsonl` (each capture's URL, digest and time) and `FX-REG-NOTICE-01.json`, a verbatim reading of the notice's §45Q verification routes |
| `archive/forecasts/` | The registration tapes with their timestamps, `settlements/` (what each batch scored) and `tape-ops/` (what was missed) |
| `archive/twin/` | `plants.json`, `terminals.json` and `ash.json`, the US cement plants, cement terminals and fly ash of the twin; `extract/`, `extract-terminals/` and `extract-ash/`, the source lines behind them; `state_lists.json`, what each state's own list would add |
| `archive/terms/` | The publishers' terms of use behind every right in `registries/sources.toml`, one folder per page |
| `tools/week1/` | `capture.py` (the first-print capture); the forecast pre-ledgers, witness, settlement and gate scripts (`PRELEDGER.md`); `reg_notice.py`, which pins and reads Notice 2026-50 |
| `tools/twin/` | `plant_table.py`, `terminal_table.py`, `ash_table.py` and `weather_table.py`, which build the four tables, and their tests |

## Related projects

FrankenConcrete is one of a family of industry plans by the same author, and it builds on the author's own
substrate:

- **franken_aggregates** (`fquarry-`): construction aggregates. Concrete consumes it by reference and never
  duplicates it (§35).
- **franken_mining**: the model plan, and the source of the mature gym pattern.
- **frankensim** and its `matdb`: the physics and materials database, with a cementitious expansion proposed here
  (§32).
- **franken_accounting**: the books, reached through a subprocess bridge (§25, §35).
- **asupersync** and the franken suite: the runtime and sibling crates (§30).

## Sources and caveats

`planning/brenner/` is the Brenner-method hypothesis workspace: the question of record, passes B1–B7,
cross-examinations X1–X7, the adjudication (`analyses/ADJ_lead_X1-X7.md`, rulings R-01 to R-12 and A-01 to A-13),
distillations and its own issue graph (`.beads/`, prefix `bb`). The plan cites its rulings by id.

The plan's numbers come from public sources as of late November 2026 and from cited research. Treat them as the plan
does, as claims with evidence classes and not settled facts.

## License

FrankenConcrete is licensed under the MIT License with the repository's Anthropic/OpenAI rider, the same terms as
FrankenSim. See [LICENSE](LICENSE) for the exact terms.

The public-data samples in `planning/research/R6_samples/` are excerpts from their publishers (US federal agencies,
Statistics Canada and others) and keep those publishers' terms. The `licence` column of
[`planning/research/R6_public_data_catalog.csv`](planning/research/R6_public_data_catalog.csv) records each one.
