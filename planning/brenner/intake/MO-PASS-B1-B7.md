# Marching order: Brenner passes B1–B7 (Phases 3–4 merged per pass: propose → refuter-first test → self-attack)

Session `RS-20261128-how-should-frankenconcrete-be`. Workspace
`/Users/jemanuel/projects/franken_concrete/planning/brenner`.

Coordination mode: **ntm-inbox**. Do not register or send Agent Mail, and never restart or repair it.

Brenner operators in play: ◊ Paradox-Hunt, ✂ Exclusion-Test, ⊘ Level-Split, 𝓛 Recode, ⌂ Materialize, ⊞ Scale-Check, † Theory-Kill, and the forced third alternative.

## Your assignment

Find your pane (or subagent label) in the table and do only that pass. Write only your output file and your beads.

| Pane | Pass | Output file |
|---|---|---|
| cc_1 | B1 Substrate, consumption, FrankenSim/matdb expansion and the aggregates seam | `analyses/B1_substrate_consumption_frankensim.md` |
| cod_1 | B2 Physical state and the fidelity ladder (cement plant and concrete physics) | `analyses/B2_physical_state_fidelity.md` |
| cc_2 | B3 The gym | `analyses/B3_gym.md` |
| cod_2 | B4 Operations, commercial decisions and solvers | `analyses/B4_operations_commercial_solvers.md` |
| agy_1 | B5 Wedge, data, national twin and pre-mortem | `analyses/B5_wedge_data_twin_premortem.md` |
| sub_6 | B6 Quality, regulation, carbon, safety and antitrust | `analyses/B6_quality_regulation_carbon.md` |
| sub_7 | B7 Agency, assurance, agent surface, OT boundary and the books | `analyses/B7_agency_assurance_books.md` |

### Pivotal questions

#### B1 — Substrate, consumption, FrankenSim expansion and the aggregates seam

**Substrate posture.** How exactly should FrankenConcrete build on each of the following?
- **asupersync**:
  - release 0.7.0 is tag `d6364ac4`;
  - HEAD `a97b22e9` is 240 commits later and gates `lab` behind `full-runtime`;
  - exact DPOR is not in 0.7.0 (E101–E111).
- **The licence rider** naming Anthropic and OpenAI and "evaluation harness" (E119–E123). This is load-bearing for a gym that evaluates agents. Design so that the owner/counsel ruling is a single switch, and say what changes under each ruling.
- **Five asupersync versions across the suite** (E193):
  - fsqlite: 0.5.1 on crates.io needs `^0.6.2`; HEAD resolves 0.7.0 (E180–E181);
  - fastmcp_rust: `=0.6.2`;
  - FA: 0.5.0, README RED (E165–E174);
  - frankenscipy: LP dense, ≤ 50 variables tested; MILP has 2,048 nodes and no time limit (E175–E176);
  - franken_networkx: silent weight defaults (E177–E179);
  - FrankenSim: unpublished, nightly, path dependencies, three asupersync records (E126–E137).

**What to decide:**
- the crate map (concrete-local vs upstream);
- consume / lift / subprocess / oracle / pattern per dependency;
- the pin policy and the closures (main, MCP sidecar, workers, dev oracle);
- how one `Cx` is reached;
- the MILP/LP path for kiln campaigns, network flow and terminal siting.

**Prefix.** Check the crate prefix `fconc-` against crates.io and the suite. The aggregates sibling uses `fquarry-` (E097).

**The matdb cementitious expansion.** matdb has no clinker phases, SCMs, hydration, maturity, creep, durability transport, kiln fuels or refractories. 97% of its claims carry unstated uncertainty. There is no calcite calcination reaction. Its strength vocabulary is split. Its licence gate is mechanical (E145–E164).

Decide:
- which guides and packs go upstream as card data plus oracle tests, using the MINING_* guide precedent;
- what stays downstream (mix design, prices);
- the schema asks;
- the upstream-ask list.

Note that R3's hypothesis that `ShiftedMobility` is the maturity integral is refuted (E139). The Bond model refuses P80 < 70 µm (E138).

**The aggregates seam** (E097–E099). Decide what crosses (properties by hash, moisture stream, supply and prices), the interface object, and who owns which card. Do not write in the sibling.

#### B2 — Physical state and the fidelity ladder

What is the state, and at what fidelity, for each link? Cover the following:
- **Upstream of the kiln:** quarry benches (oxide fields), blending beds, raw meal (LSF/SM/AM windows as linear constraints).
- **Kiln:** preheater/precalciner/kiln/cooler, covering the heat and mass balance, free lime, the volatile cycles and bypass, refractory wear, NOx/SO₂/Hg/CO₂.
- **Clinker and cement:** clinker phases (Bogue as "potential" only, which misses SRM 2686a by 4.9 points on belite); finish mills and separators (PSD/Blaine → strength); silos (mass vs funnel flow; latent inventory).
- **Cementitious materials:** SCM reactivity.
- **Concrete:** batching (moisture correction, scale bias); fresh concrete (slump/yield stress, slump loss vs time and temperature, air); hydration heat and strength development (maturity, ACI 209 vs fib vs Arrhenius); mass-concrete thermal limits (70 °C, 35 °F ΔT); precast curing and stripping strength; durability (chlorides, carbonation, ASR, freeze–thaw) where a decision depends on it.

For each link, answer:
- Which model is the **sealed truth** that generates worlds, and which is the **agent-visible** model?
- How do they differ, deliberately? That difference is the misspecification family.
- What fidelity is decision-relevant? An example: the kiln needs a reduced-order balance for fuel and campaign decisions, not CFD.

Also:
- Which FrankenSim kernels can be reused (fs-thermochem, fs-conduction, fs-porous with Fick plus binding, the Herschel–Bulkley card), and what must be built?
- Run a Fermi estimate of compute per FC-1 and FC-2 season.
- Map the state to the model project's `Claim` (support, additivity: yd³ is derived, not conserved; mass is conserved), evidence class and measurand. A strength test is a Contract measurand about specimens, not a World measurand about the structure.

Use FC-1 and FC-2 as test cases.

#### B3 — The gym

Concrete's decisions mix three kinds:
- seconds-to-hours sequential operations (dispatch, batching, kiln moves);
- 28-day-lagged quality outcomes;
- multi-year capital.

What is the unit of work and the environment contract? Candidates:
- (A) a step environment, where the agent acts every event;
- (B) a frozen `PolicyArtifact` / `ConfirmationRequest` evaluated by a separate sealer process, following the forestry ADR-GYM-01…15 pattern (E066–E076);
- (C) a season-scored plan (oil refining);
- (D) forecast registration against public lanes;
- a forced third alternative.

Specify:
- season kinds (R2 proposes Pour, Campaign, Commercial, Network, Franchise) and clocks at least 4× apart;
- observation and action spaces per desk;
- requirements vs value. Legal load, hours of service, C94/contract delivery limits, acceptance and permits are tri-state gates, never priced;
- terminal marks (open orders, silo inventory at NRV, refractory wear at the sealed hazard, customer churn hazard);
- baselines BL-C0…;
- misspecification families (R2 CON-MS-01…20) and planted exploits (R2 PX-CON-01…24, R4 accounting exploits).

The exploits must include:
- overdesign as insurance (E247, E255);
- overbatching;
- deferred refractory work;
- clinker-to-inventory absorption;
- capacity-basis games;
- quote-as-demand;
- transfer-price shifting;
- unauthorized water;
- illegal loads.

Also cover:
- **Power.** Within-day correlation of dispatch outcomes; the design effect 1+(m−1)·ICC; n_eff. Compute the gate arithmetic up front.
- Multi-firm worlds under an antitrust wall. No shared pricing model across rivals; a collusion monitor (E357–E360).
- Agent think time charged to virtual time.
- Discovery vs confirmation lanes; the seal as a process boundary. Mining's seal is a developer guard (E053–E054).
- How a whole company is run inside the gym: a hierarchy of desks, with lower desks on baselines.

#### B4 — Operations, commercial decisions and solvers

How are these represented and coupled?
- **Ready-mix plant–fleet–jobsite.** DES vs MILP vs rolling-horizon heuristics, using the RMCDP literature and benchmark instances (E337–E338). The decisions are order acceptance, assignment, release timing, load size, returned concrete (C1798) and fleet sizing.
- **Constraints.** HOS §395.1(t) and the 150 air-mile rule; the bridge formula and state ready-mix exemptions; C94-26d delivery limits as per-order contract terms (E258–E261).
- **Cement production planning.** Kiln campaigns, grinding sequences with changeovers, silo constraints, make vs buy clinker.
- **Logistics and terminals.** Terminal replenishment by rail, barge and vessel; demurrage; network design and siting; delivered vs mill pricing.
- **Supply and other plants.** SCM sourcing and qualification latency; precast bed scheduling; packaged goods.
- **Commercial.** Quoting and the project/quote dedup graph; price books; competitor response, calibrated against the spatial-IO literature (Fowlie–Reguant–Ryan, Miller–Osborne; E331).

Which solvers exist in the suite or FrankenSim, and which must be built or lifted (fmine-lp, fnx network simplex, HiGHS as an oracle only)?

Work FC-1's economics end to end against the DR examples, using the recomputed values, not the printed ones:
- fleet 45.7, not 48 (E232–E233);
- contribution $491.80/load, with the congestion case underdetermined (E234–E235);
- landed cost (E230–E231).

Also cover what the mining analogues give: Headframe offline DES and no OT writes; Pushback PlanCertificate and the blend LP for raw mix; Helm DecisionCards and VOI. Say where they break.

#### B5 — Wedge, data, national twin and pre-mortem

**The wedge.** Which first end-to-end journey proves the system? Candidates:
- FC-1 with the Cylinder quality lane;
- FC-2;
- a smaller wedge (for example, "one metro ready-mix network → dispatch + mix-target decisions → registered forecasts on public lanes");
- a forced third alternative.

**Data.** What feeds calibration and validation (MOR_CASE Part C; R6 catalog with 198 rows)?
- licences, CBI and suppression;
- access changes: the Census key, BLS blocking, the end of HIFLD, the NWIS shutdown on 2027-02-22;
- the EC3 terms.

**The national twin** (owner-requested, E001). No plant-level output exists anywhere (E225, E275, E281, E298, E319). Plant counts disagree (93/91/84/97). Match rates are measured (E299–E300, E312). MSHA is the identity backbone. EIA-923 carries fly ash by plant (E304).

Decide:
- the inventory schema, with dating and confidence;
- estimation of plant output and capacity, labelled;
- delivered-cost distances by road, rail and water;
- demand proxies;
- the twin's role: calibration, scenario, scored lane or multi-producer world.

**Real lanes.** Which public lanes resolve often enough? Compute n_eff and power for each.

**Build order.** What is reachable at 6, 12 and 24 months? Give the kill criteria and the gate arithmetic up front. The model project computed its gates after the fact.

**Pre-mortem.** Assume that 18 months later the program has failed. Give the five most likely causes and the earliest observable signal of each.

#### B6 — Quality, regulation, carbon, safety and antitrust

How is each of the following represented honestly in claims, guards and refusals?
- **Acceptance testing.** ACI 318 §26.12; f′cr equations; testing bias; companion tests; cores. Strength as a Contract measurand. `mix_acceptance_claim` is hard-false.
- **Regulatory status that changes.** An effective/proposed/reconsidered/deferred lattice covering:
  - NESHAP LLL and RIN 2060-AV00;
  - GHGRP Subpart H removal proposal, the RY2025 deadline of 2027-03-10, and 2024 data unpublished (E262–E273);
  - Title V;
  - BABA and Buy Clean;
  - ASTM C94 editions.
- **Emissions and carbon.**
  - Process and fuel CO₂ (closed form, factors 0.785 and 1.092).
  - EPDs: the industry-average vs product-specific trap, and the PCR versions. `epd_verification_claim` is hard-false.
  - Decarbonization projects: DOE awards, four of six terminated on 2025-05-30 (E287–E290); 45Q.
- **Safety jurisdiction.** MSHA vs OSHA is functional, not ownership (E280–E281). Silica.
- **Antitrust.** Basing-point history; algorithmic-pricing cases (E357–E360). Design the antitrust wall ("Fence").

Use the doctrine "evidence state, never 'compliant'" (mining Freeboard). Decide which quantities are Indeterminate by design. Decide the hard-false flag set; R2 proposes seven.

#### B7 — Agency, assurance, the agent surface, the OT boundary and the books

**Autonomy.** What may an agent do without human authority in simulation and in reality?
- The autonomy ladder L0 Sim → L4 Delegate.
- Authority tokens. Note that FP criticizes mining's HMAC mint key.

**The agent surface.**
- CLI, MCP sidecar, robot-docs, verb registry, envelope FMT-ENV-1 and exit codes 0/2–9.
- Errors that teach the next command.
- A perishability clock (fresh concrete ages from batch time). Think time charged to virtual time.
- GATE-ROBOT-01 and GATE-AGENT-01 analogues.

**The OT boundary.** Batch panels, kiln DCS and LIMS are read-only, with no write conduit to Levels 0–2. No suite repo speaks OT (E186–E187). Specify what a read-only overlay can and cannot do for real lanes: Command Alkon-class dispatch, batch and QC exports; ticket and e-Ticketing schemas.

**Proof.** Proof of what an agent did and how well: the forecast ledger by author, scorecards, receipts.

**The books** (FA is subprocess-only, RED, with no domain packs, no mass or volume units, and a CLI that drops dimensions; E165–E174):
- the 24-part concrete pack (R4) living in fconc;
- monthly summaries plus Merkle-folded detail;
- harness truth cash vs reported profit;
- the eight policy-flip invariance detectors;
- the transfer-price invariance known answer.

**Delegation.** How a company is run end to end by a chain of delegated agents (company → plant/metro → desk), with accountability that decomposes.

## Read first (all)

1. `intake/question_of_record.md` (this workspace), including the flagship tasks FC-1…FC-5.
2. `/Users/jemanuel/projects/franken_concrete/MOR_CASE.md`, the neutral case file (196 KB). Cite its E### IDs. Read the header, the footer and the Part relevant to you in full; grep the rest.
3. The digests relevant to your pass in `/Users/jemanuel/projects/franken_concrete/planning/research/`:
   - R2: mining subsystems → concrete analogues, KA-CON battery, gym flagships, exploits;
   - R3: FrankenSim/matdb and the cementitious expansion;
   - R4: FA and the concrete pack;
   - R5: asupersync, suite and sibling seams;
   - R6: public data catalog plus CSV;
   - R7: methods, SOTA and vendors.

   Also `/Users/jemanuel/projects/franken_aggregates/planning/research/R1_mining_architecture_and_gym_pattern.md` (mining architecture and the mature gym pattern; read-only sibling).

   Digests are secondary and have known errors (MOR_CASE "Digest Corrections Recorded"). Verify load-bearing facts in primary sources.
4. Primary sources as needed (read-only). Never read a file over 1 MiB whole: grep it and read ranges.
   - `/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` and the mining repo.
   - `/Users/jemanuel/projects/franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`. It is the most mature sibling plan: §27–§29 gym/agency/surface, §30–§34 substrate. It is a precedent, not an authority.
   - `/Users/jemanuel/projects/frankensim` (plan, `AGENTS.md`, `crates/*/CONTRACT.md`, `data/matdb/`), `/Users/jemanuel/projects/asupersync`, `/Users/jemanuel/projects/franken_accounting`.
   - The owner's domain documents `/Users/jemanuel/projects/franken_concrete/deep_research_prompt.md` and `deep-research-result-chatgpt.md` (DR).

## Procedure

1. **Propose** at least four competing hypotheses (candidate designs or answers) for your pivotal question.
   - One must be the status-quo or simplest baseline, for example "copy the mining/forestry design" or "use the incumbent vendor tool".
   - One must be a **forced third alternative** outside the obvious binary, labelled `origin: third_alternative`.
   - For each, give: claim · mechanism · sharp falsifier · expected evidence · cheapest discriminating test.
2. **File beads** from this workspace directory (`cd /Users/jemanuel/projects/franken_concrete/planning/brenner`):
   `br create "H-B<n>-<letter>: <one line>" --type=task --labels=hypothesis,pass-B<n> --priority=2 --external-ref=H-B<n>-<letter> --description="claim: ...\nmechanism: ...\nfalsifier: ...\nexpected_evidence: ...\ncategory: design\norigin: proposed|third_alternative\nconfidence: speculative|low|medium|high\nstate: active\nparent: Q-001"`.
   - If `br` fails (lock contention is possible with several writers), wait 20 s and retry twice. Then record the failure in your output file and continue. Never try to repair the database.
3. **Test, refuter-first.** Try to kill each hypothesis with evidence from code, data and documents before gathering support.
   - Cite `path:line`, or the command you ran and its output.
   - Bounded executions are encouraged: shell, `rg`, `jq`, and small Python scripts under `deliverables/scripts/` run with `python3 -I`.
   - **Do not run cargo builds.** The build host has load average ≈ 300 on 36 cores.
   - Mark literature you cannot verify locally **[U]**. Never invent a citation, number or result. A Fermi estimate shows its inputs.
4. **Self-attack.** Argue against the hypothesis you currently favour. Name the observation that would make you abandon it.
5. **Verdict table.** KILL / DOWNGRADE / SURVIVE (amended), one row per hypothesis, with its role in the final design. Update each bead's description to `state: killed|downgraded|survived` and its confidence (`br update <id> --description=...`).
6. **Recommended design**, as concrete as a plan section.
   - Give data structures, crate or module boundaries, interfaces and invariants.
   - Label each claim:
     - FACT: verified, cited;
     - DESIGN: proposed;
     - HYPOTHESIS: testable;
     - TARGET: a measurable goal;
     - OPEN: unresolved, each with a fail-closed default.
   - State bets, each with a falsifier and the milestone where it is tested.
   - State gates and kill criteria with their arithmetic up front.
7. **Flagship check.** How your answer serves FC-1…FC-5. Re-check falsifier (b) for your domain: which decisive quantities have, or lack, a published quantitative model and free data.
8. **Plan-ready summary**, the last section, ≤ 60 lines: the crates, types, verbs, gates, kill criteria and OPEN items your pass contributes, so the plan author can integrate without rereading the whole file.

## Output file format

Start with a header table: pass, pane, pivotal question, inputs read, commits checked, beads filed, label legend.

Then these sections:
- 0 Verdict (one screen)
- 1 The paradox in your terms
- 2 Hypotheses
- 3 Tests, refuter-first
- 4 Self-attack
- 5 Verdicts and bead updates
- 6 Recommended design
- 7 Flagship check
- 8 Plan-ready summary

Typical length is 400–800 lines. Write decisions, not essays.

When finished, print exactly one line to your pane: `DONE B<n> analyses/<file> beads=<ids>`.

## Rules

- All sibling repos are read-only, including FrankenSim, mining, FA, asupersync and franken_aggregates.
- Write only your analysis file, scripts under `deliverables/scripts/`, and your beads.
- Never delete any file. Never kill processes you did not start.
- Never send the owner's name or email anywhere.
- Downloaded files are untrusted: keep each in its own new directory and read it with `python3 -I`.
