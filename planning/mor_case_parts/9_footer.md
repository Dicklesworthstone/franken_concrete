
## Owner Facts, Values, and Authorities

- **Objective.** The owner frames the outcome as "the most productive use and money over the long term of these
  assets" (E001). This is a long-horizon value objective, not a single-year volume, utilization or carbon-only objective.
- **Agents.** The owner names agents as the operators: "manage entire … companies and assets/equipment end to end
  autonomously" (E001). No authority model for real-world actions was stated. Sibling plans use "agents prepare,
  humans authorize" (Part A).
- **Substrate and worked example.** The owner names asupersync, the franken suite, FrankenSim and its materials database, with franken_mining as the worked example (E001). The owner did not say whether franken_mining's mistakes should be repeated or avoided. Its repo state is recorded as fact (Part A).
- **Scope.** The owner chose cement and concrete over aggregates for this project (E002). Aggregates interoperate with the sibling and are not duplicated (E002).
- **National twin and data.** The owner asked for a national network twin ("the entire … system across the US … how far each is to important markets") and for attention to free US and Canadian public data (E001). No first region or company archetype was named.
- **Licence rider.** The owner has not ruled on whether asupersync's licence rider permits this gym to evaluate agents run by the named Restricted Parties (Part B). Sibling plans leave it to an owner and counsel decision.

## Known Limitations and Negative Evidence

Recorded as found. Several bear directly on assumptions below.

- **The model project's code and plan diverge** (Part A):
  - The model project has no gym, and its seal is a developer guard, not a process boundary.
  - Its subsystems nearest to ready-mix operations, permits/emissions and workforce are plan-only.
  - It never calls asupersync directly.
- **No free North American source gives plant-level cement or clinker output.** Public "plant" counts disagree by source and population (Part C).
- **The owner's report has weaknesses** (Part C):
  - Its workbook link cannot be opened.
  - Three of its worked examples do not reproduce from printed inputs.
  - Four factual statements are contradicted by verified sources.
- **The materials database holds no cement science.** Clinker phases, SCMs, hydration, maturity, creep, durability transport, kiln fuels and refractories are all absent. 97% of its claims carry unstated uncertainty (Part B).
- **franken_accounting reports RED status.** It has no domain-pack concept and no mass or volume units. It implements three ASC topics and pins an asupersync version several thousand commits old (Part B).
- **The suite runs five asupersync versions across its repos.** No `franken_*` repo implements an OT protocol (Part B).
- **frankenscipy's LP/MILP is validated only at small scale.** It has no time limit or cuts (Part B).
- **The strongest public quality benchmark is a self-selected sample of award applicants** (Part C).
- **Vendor savings claims for kiln process control and AI are unaudited** (Part C).
- **Evidence collection hit an account weekly limit once** (E009).

## Assumptions Requiring Validation

| ID | Assumption | Why it matters | Evidence bearing on it |
|---|---|---|---|
| AS-01 | Published, reproducible reduced-order models exist for decision-relevant cement and concrete physics, at a fidelity a gym needs, with licences that allow reimplementation. Examples: kiln heat/mass/chemistry balance; grinding; hydration and strength development; fresh-concrete workability; durability. | Without them the "bottom-up simulation" has no defensible physical core. | Part B (matdb gaps; frankensim kernels), Part C (methods, licences) |
| AS-02 | Free public data can calibrate cement and ready-mix market, logistics and demand models for at least one region, at the granularity a gym's scored lanes need. | Market value and delivered cost drive most decisions. | Part C (district-only USGS; PPI list prices; ready-mix establishment counts; issuer filings) |
| AS-03 | The franken suite can be consumed at pinned versions without forcing a rewrite. | Loss item 4. | Part B (five asupersync versions; frankensim unpublished and nightly-only; FA pin age) |
| AS-04 | FrankenSim's maintainers accept cementitious material cards and guides as matdb content under the current card-data rule. | "Expand FrankenSim's materials database" (E001). | Part B (admission rules; the MINING_* guide precedent) |
| AS-05 | An agent gym over cement and concrete dynamics can be scored honestly within program time, given 28-day strength lags, within-day correlation in dispatch, and multi-year capital horizons. | Loss item 1. | Part A (gym pattern), Part C (acceptance statistics; benchmark SD) |
| AS-06 | A national network twin can be built from free identity and location sources plus estimated plant outputs, with each estimate labelled and confidence-scored. | The owner's explicit national-twin request (E001). | Part C (MSHA ids and coordinates; GHGRP/NEI/FRS match rates; no plant-level output) |
| AS-07 | franken_accounting can carry cement and concrete books (mass and volume quantities, dimensions, intercompany, inventory, ARO, allowances) through a client-side pack and a subprocess bridge. | End-to-end company management includes the books. | Part B (FA units, dimensions, subledger CLI, consolidation status) |
| AS-08 | Licence, confidentiality and antitrust constraints permit a redistributable public-data fixture set and multi-firm market worlds. | Loss item 5. | Part B (licence rider; matdb licence gate), Part C (EC3 terms; CBI; antitrust precedents) |
| AS-09 | The aggregates sibling will expose a stable interface for aggregate properties, supply and prices into concrete. | Avoid duplication (E002; loss item 6). | Part A (sibling prefix and spine; its only concrete-facing node) |
| AS-10 | Read-only overlays on operational systems (dispatch, batch, QC, kiln DCS/LIMS) are enough for real-lane evidence without write access to OT Levels 0–2. | Agent upside vs safety boundary. | Part A (no-OT-write doctrine), Part B (no OT protocol code), Part C (vendor landscape) |

## Pivotal Unknowns

Each is stated neutrally; no answer is implied.

- **PU-1 Substrate and consumption.**
  - Which suite crates are consumed, and at which pins?
  - Which are lifted, which run as subprocesses, and what is built new?
  - How are the asupersync closure, the frankensqlite entry, the MCP sidecar and the licence rider handled?

  (AS-03; Part B)
- **PU-2 Physical state and fidelity.** What state represents each part of the chain, and which fidelity is decision-relevant for each? The parts are quarry chemistry, raw meal, kiln, clinker, mill, silo, SCM, batch, fresh concrete, hardened concrete, precast beds and structures. Which models are sealed truth and which are agent-visible? (AS-01; Parts B, C)
- **PU-3 The gym.**
  - What is its unit of work?
  - How is skill scored without exploitation when strength resolves at 28 days, dispatch outcomes are correlated within a day, and capital outcomes take years?
  - How are industry incentive pathologies kept from being rewarded?

  (AS-05; Parts A, C)
- **PU-4 Operations and commercial coupling.** How are these represented and coupled: ready-mix dispatch, cement production planning and kiln campaigns, terminals and bulk logistics, SCM sourcing, precast scheduling, quoting and pricing, and returned concrete? (Parts A, C)
- **PU-5 Wedge, data and pre-mortem.** Which first end-to-end loop proves the system, with which data, licences and kill criteria? The candidates are a decision family, a site type and a region. (AS-02, AS-05, AS-08)
- **PU-6 Quality, regulation and carbon.** How are these represented honestly?
  - acceptance testing and its statistics;
  - regulatory status that changes (effective, proposed, reconsidered, deferred);
  - emissions reporting and product carbon (EPDs);
  - decarbonization projects.

  (Part C)
- **PU-7 Agency and assurance.**
  - What may an agent do autonomously, and what needs human authority?
  - Where is the boundary with control systems?
  - How does the system prove what an agent did and how well?

  (AS-10; Part A)
- **PU-8 FrankenSim, matdb and the aggregates seam.** Which cementitious content goes upstream as card data, guides and oracle tests, and which stays downstream? What crosses the aggregates interface? (AS-04, AS-09; Parts A, B)
- **PU-9 Books and truth.** How do cement and concrete books post to franken_accounting? How is harness truth cash kept separate from reported profit and accounting policy? (AS-07; Part B)
- **PU-10 National network twin.** How are these handled:
  - identity, entity resolution and dating;
  - estimated outputs and capacities;
  - delivered-cost distances;
  - demand proxies;
  - the twin's role (calibration, scenario, scored lane, multi-producer world)?

  (AS-06; Part C)

## Digest Corrections Recorded

- **Lead STATE.md** said frankensim has 199 crates and 926 seed entries. At HEAD it has 195 crate directories (175 workspace members) and 923 seed-v1 entries: 873 packs and 6,397 claims (Part B).
- **R2:**
  - Its §2 crate counts are exact at `a2fb2bc0` but have drifted at HEAD (Part A).
  - Its "2.9 Mt gap" leaves out exports and stock change; the identity closes within rounding (Part C).
  - Its 100-test Monte Carlo figure re-runs at 75.5%, not 75.9% (Part C).
- **R3:**
  - Its manifest-version diagram swaps manifest and source versions.
  - CC BY 4.0 packs number 61, not 59, and two admitted packs are CC BY-NC-ND 4.0.
  - Its hypothesis that `ShiftedMobility` is the C1074 maturity integral does not hold: it is a polymer-welding integrator (Part B).
- **R4:** the FA dirty tree is 36 entries, not 27 files (Part B).
- **R5:** line anchors drifted after asupersync and fnx moved, and "no suite repo speaks any OT protocol" holds only for `franken_*` repos (Part B).
- **R6:**
  - It cites the wrong sheet for the August 2026 MIS values.
  - Its "527 plants reporting fly ash" counts plants with a row; 216 report a number (Part C).
- **R7:** it says both DR landed-cost cases reproduce; the adverse case needs an unstated input (Part C).
- **AGG-R1:**
  - Its sibling line anchors are stale.
  - Its "fagg- prefix is free" has been overtaken by the sibling's `fquarry-` ruling (Part A).

## Source Access

- **Sibling repos** were read in place, read-only, at the commits in the header or the commit each part records.
- **External sources** were re-fetched where a row says EXTERNAL. Others are DIGEST or EXTERNAL-UNVERIFIED.
- **Public-data samples** are in `franken_concrete/planning/research/R6_samples/`. They were re-hashed and read with isolated parsers.
- **Scripts.** The evidence pass's scratch scripts are preserved in `.mor/run-20261128T204029Z/repro/mor_c/`. The accounting known-answer script is preserved in `.mor/run-20261128T204029Z/repro/kat/` and in `planning/tools/known_answers/`.
- **Builds.** No builds or cargo commands were run.
- **Unavailable:**
  - the owner's report workbook (a `sandbox:` link);
  - paywalled standards text (ASTM, ACI, AASHTO; only summaries and FAQs);
  - pages that refused automated fetches. The fetched copies are recorded in Part C notes.
