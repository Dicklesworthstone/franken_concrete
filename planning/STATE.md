# Where FrankenConcrete stands

Written 2026-12-22. This page holds only what no command or generated file can tell you: decisions, what blocks what, and
standing duties. For counts and progress, ask the tools named below. How the plan was made is history, in
[`PLAN_LOG_2026-11.md`](PLAN_LOG_2026-11.md).

## Start here

1. `python3 -I tools/week1/tape_due.py` lists what the forecast tapes owe. A missed act can't be done late.
2. `git status -s` and `git fetch`: several sessions share this checkout.
3. `br ready` lists the unblocked beads. The plan's §44 (the bridge) explains their order.

## Which file is the truth

| Question | Answer |
| --- | --- |
| What does the program do today? | `README.md`, `fconc robot-docs [COMMAND]` and each crate's `CONTRACT.md` |
| Is the program's help enough for a program that knows nothing else? | `crates/fconc-cli/tests/outside/docs_client.py` does 20 tasks with it; `xtask check-robot-docs` (GATE-ROBOT-01) |
| What is planned, and why? | `planning/plan_parts/`. The plan at the root and the beads are generated from it. |
| Is a commit good? | `tools/head_green.py` at that commit |
| Which gates exist, and what must they show? | `registries/gates.toml` |
| Which real plants does the twin know? | `archive/twin/plants.json`, built by `tools/twin/plant_table.py` |
| Who owned a cement plant, and from when to when? | `archive/twin/owners.json`, built by `tools/twin/owners_table.py` from MSHA's history of controllers and the 75 sales that USGS tells of (`archive/twin/owners/`); `fconc twin owners` |
| Where is concrete mixed? | `archive/twin/readymix.json`, built by `tools/twin/readymix_table.py` |
| What real map can a gym day have? | `archive/twin/ground.json`, built by `tools/twin/ground_table.py` |
| Which real terminals? | `archive/twin/terminals.json`, built by `tools/twin/terminal_table.py` |
| Where does cement go, and what is made and imported? | `archive/twin/market.json`, built by `tools/twin/market_table.py` |
| How far must cement travel at least? | `archive/twin/haul.json`, built by `tools/twin/haul_table.py`; `fconc twin haul` |
| What would a change in demand or a stopped kiln do? | `archive/twin/shock.json`, built by `tools/twin/shock_table.py`; `fconc twin shock` |
| What cement really went from where to where? | By rail only: `archive/twin/rail.json`, built by `tools/twin/rail_table.py`; `fconc twin rail` |
| What does it cost to bring cement to a county? | `archive/twin/route.json`, built by `tools/twin/route_net.py` and `tools/twin/route_table.py`; `fconc twin route` |
| How do kilns stop and start again, and how many hours do they run? | `archive/twin/stops.json`, built by `tools/twin/stops_table.py`; `fconc twin stops` |
| How much cement lies in stock, by district and month? | `archive/twin/stock.json`, built by `tools/twin/stock_table.py`; `fconc twin stock` |
| What did cement sell for, by district and year, and how full were the kilns? | `archive/twin/price.json`, built by `tools/twin/price_table.py`; `fconc twin price` |
| What do cement and concrete cost to make, and what does a ton lose that is not made? | `archive/twin/cost.json`, built by `tools/twin/cost_table.py` from the Economic Census of 2017 and 2022; `fconc twin cost` |
| What did the kilns burn, how much heat, CO₂ and power is that, and what would another fuel have changed? | `archive/twin/energy.json`, built by `tools/twin/energy_table.py`; `fconc twin energy` |
| What does a break after a few days say about the 28-day test? | `archive/twin/early.json`, built by `tools/twin/early_table.py` from the same tests; `fconc quality early` |
| How often does concrete test low after a record of the same mix, and what average should a mix aim at? | `archive/twin/strength.json`, built by `tools/twin/strength_table.py` from the tests that `tools/twin/strength_extract.py` read out of a state's weekly lists; `fconc quality target` |
| When does concrete set that is colder or warmer than in the laboratory? | `archive/twin/setting.json`, built by `tools/twin/setting_table.py` from the files in `archive/twin/setting/`; `fconc mix setting` |
| How long does cold or warm concrete need for a strength that the laboratory reached at 73 °F? | `archive/twin/ripe.json`, built by `tools/twin/ripe_table.py` from the strengths in `archive/twin/ripe/tests.csv`; `fconc mix wait` |
| How deep does the sea's salt get into sound concrete with the years, and which of two mixes keeps it out better? | `archive/twin/salt.json`, built by `tools/twin/salt_table.py` from the files in `archive/twin/salt/`; `fconc mix salt` |
| Which coal plants stop, and how much of the fly ash near a county is left? | `archive/twin/closings.json`, built by `tools/twin/closings_table.py` from EPA's lists of units and EIA's record of coal burned; `fconc twin closings` |
| How does a given day of plants, trucks and orders go, and what do fewer trucks or a plant stop do to it? | a file like `fixtures/gym/day.json`, played by `fconc-world`'s engine; `fconc gym day` |
| How many mixer trucks is a ready-mix business best off with, and how many drivers does each month need? | `archive/twin/fleet.json`, built by `tools/twin/fleet_table.py` from the simulated days in `archive/twin/fleet/`; `fconc gym fleet` |
| Which federal rules is a cement or ready-mixed concrete plant under on a day, by what was known on a day? | `registries/regulatory_status.toml`, from which `tools/twin/rules_table.py` builds `archive/twin/rules.json`; `fconc reg binding` |
| How far had a federal rule, law or standard got on a day, what is pending, and what binds because of it? | `registries/regulatory_instruments.toml`, from which `tools/twin/status_table.py` builds `archive/twin/status.json`; `fconc reg status`. For a kiln's limits one by one, `fconc reg binding` |
| Is a workplace under MSHA or OSHA, and which limit on silica dust does that bring? | OSHA's page of the agreement of 1979 in `archive/twin/extract-agreement/`, from which `tools/twin/agreement_table.py` copies the clauses into `archive/twin/agreement.json`, and the facts of the caller's file; `fconc reg jurisdiction` |
| What does the ash of a kiln's fuels do to its clinker, and which feed does it need? | `archive/twin/clinker.json`, built by `tools/twin/clinker_table.py` from the burns, coals and deliveries in `archive/twin/clinker/`; `fconc kiln ash` |
| Which raw mix gives a wanted clinker at the least cost, with the fuel's ash in it? | The lots and assays in the caller's file; `fconc rawmix clinker`, held to the answers of `tools/twin/clinker_mix.py` |
| In which hours should a mill run when electricity has another price in each, and what does that save? | `archive/twin/power.json`, built by `tools/twin/power_table.py` from the California ISO's day-ahead prices, and the mill in the caller's file; `fconc mill year`, `fconc mill hours` |
| What does a mill cost on a tariff with charges for the highest load, and how full must the silo be to stand in the dear hours? | the mill, the silo and the tariff in the caller's file; `fconc mill bill`. `fixtures/mill/bill.json` has a real tariff |
| When in the year should a kiln have its overhaul, should several stand together or in turn, and how large a clinker store does a plant need? | `archive/twin/kiln_year.json`, built by `tools/twin/kiln_year_table.py` from the tables of kiln stops, of stock and of plants, and the plant in the caller's file; `fconc kiln year` |
| How much CO2 do a cement plant's kilns give off by EPA's rule, and which numbers are still to be measured? | `archive/twin/carbon.json`, built by `tools/twin/carbon_table.py` from the text of 40 CFR 98 subparts H and C and EPA's fact sheet in `archive/twin/extract-carbon/`, and the plant's records in the caller's file; `fconc kiln carbon` |
| Does a cement plant's stock last from today on, can the overhaul of its kiln or of one of its kilns wait, and when must bought clinker come? | the plant in the caller's file and the table of `fconc kiln year`; `fconc kiln stock` |
| At which docks does cement come ashore, what do their silos hold, and how long do ships lie there? | `archive/twin/docks.json`, built by `tools/twin/docks_table.py` from the Corps of Engineers' list of docks, NOAA's ship tracks of 2023 (`tools/twin/ship_stays.py`) and customs' tons; `fconc twin docks` |
| How hot do a real column and a real kiln get by physics, and how far off is that? | `archive/twin/heat.json`, built by `tools/twin/heat_table.py` from the solutions of `workers/fsim` on FrankenSim (`archive/twin/fsim/`), the measurements in `workers/fsim/cases/` and `tools/twin/heat_moves.py`, which changes one input at a time; `fconc twin heat` |
| How much fuel does a whole kiln line take, where does its heat go, and what would a change save? | `archive/twin/kiln_line.json`, built by `tools/twin/kiln_line.py` from the heat contents and the four lines in `archive/twin/kiln_line/`; `fconc kiln line`, over `fconc_world::kiln_line` |
| How can somebody else put a forecast on one of the project's lanes? | `fconc forecast register`; what each lane fixes is in `archive/forecasts/terms.json`, which `tools/week1/forecast_lanes.py --write` makes from the tapes |
| How did the forecasts do, the project's and others'? | `fconc forecast results` over a ledger; the figures are in `archive/forecasts/outcomes.json`, which `tools/week1/forecast_lanes.py --write` takes from `archive/forecasts/settlements/` |
| Which ways lead from one unit or basis to another? | `registries/bridges.toml` and `fconc-core::units`, which `check-units` holds to each other; `fconc units bridges` |
| Does a ledger still begin with the entries that it had on a day in the past? | `fconc ledger anchor` with the line and the time stamp from that day; the README's practice ledger has one in `fixtures/ledger/`, made by `tools/week1/anchor_example.py` |
| Do the invoices charge what the tickets and contracts say? | `fconc recon run`, for simulated loads; `tools/recon/leaks.py` is a second program for the same answers, and `fixtures/recon/` has the bills. No producer's records have been compared |
| What did a load, an order or a customer leave over after concrete, truck and other costs? | `fconc recon margin`, over the files of `recon run` and one with costs; `tools/recon/margin.py` is a second program for the same answers. No producer's records or costs have been read |
| Is a plant's batch scale off, are its deliveries short, or does it batch too much cement? | `fconc yield causes`, for one silo and its scale; `tools/batch/causes.py` is a second program for the same answers and simulates the plants in `fixtures/batch/`. No producer's records have been read |
| How strong does a concrete get after its mix is changed, and how much cement does a strength need? | `archive/twin/mix.json`, built by `tools/twin/mix_table.py` from the measurements in `archive/twin/mix/`; `fconc mix change` |
| How hot does a thick pour get inside, and how warm may its concrete be when placed? | `archive/twin/pour.json`, built by `tools/twin/pour_extract.py` and `tools/twin/pour_table.py`; `fconc twin pour` |
| What would each month of two years look like, for sales, imports and clinker, given what each area wants? | `archive/twin/run.json`, built by `tools/twin/run_table.py`; `fconc twin run` |
| Which kilns and ports would send less or more if demand changed for years? | `archive/twin/swing.json`, built by `tools/twin/swing_table.py`; `fconc twin swing` |
| How do prices, construction and Canada's sales move? | `archive/twin/trends.json`, built by `tools/twin/trends_table.py` |
| What did air inspectors find at each plant? | `archive/twin/air.json`, built by `tools/twin/air_table.py` |
| What does concrete cost in place? | `archive/twin/bids.json`, built by `tools/twin/bids_table.py` |
| What weather did each plant have? | `archive/twin/weather.json`, built by `tools/twin/weather_table.py` |
| What weather did each state have each month? | `archive/twin/state-weather.jsonl`, built by `tools/twin/state_weather.py` |
| What was captured, when, and what was lost? | `archive/first-print/MANIFEST.jsonl`; `fconc mirror catalog` and `clocks` |
| May a source be used for this? | `registries/sources.toml`; `fconc mirror rights` |

## Decisions by the owner

- **Scope.** US cement and concrete. Aggregates are an upstream interface to `franken_aggregates` (2026-11-28).
- **Licence.** asupersync and the franken suite are the owner's own, so their licence rider places no condition on this
  project (IR-13, 2026-11-29).
- **The toy loop may start before the M0 exit** (OPEN-LOOP-01, 2026-12-22). It stays `ToyFixture` and earns no receipt.
- **The twin gets real physics from FrankenSim and real data from real sources** (2026-12-22): §44.13, §44.17 and
  §44.23 to §44.25.
- **M0's scope** (2026-12-27, §44.8): 18 refusals that nothing raises yet belong to later units, and the lab closure
  belongs to M1. When M0's other gates pass, a draft release may be cut; the owner makes its signing key.

## Waiting for the owner

- Accept or change IR-31, the ruling that adds the bridge beads.
- A second user account on the machine, for the live sealer test (BD-096). `tools/seal_host.sh` makes it, once `sudo`
  asks the agents' account for a password. Without that a second account hides nothing from an agent.
- Which second disk keeps the archive (OPEN-ARCHIVE-01, BD-094).
- Who runs the capture calendar of §44.3.
- May the repository publish facts (mill, terminal, town) read from state lists whose terms say nothing about copying?
  Until then the terminal table uses only EPA's registry and Tennessee's list (§44.17). New York's list would add most:
  it links each mill to the terminals it ships through.
- Whether to reopen five closed gate beads that §44.8 questions: GATE-CONTRACT-01, GATE-TICKET-LIMIT-01, GATE-DATA-01,
  GATE-ECON-01 and KILL-CONS-1.

## What blocks what

The toy loop is built and can be played (`fconc gym`). Its beads close in this order: BD-091 (every test green at one
commit), BD-103 (known defects), BD-098 (engines fit for scoring), BD-099 (the loop itself). The twin's data and physics
do not wait for that chain.
