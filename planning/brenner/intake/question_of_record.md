# Question of Record — RS-20261128-how-should-frankenconcrete-be

## Question
How should FrankenConcrete be architected, and in what order built, so that it is two things:
- (a) a bottom-up, evidence-honest simulation of the US cement and concrete system, covering:
  - kiln-feed quarry chemistry, pyroprocess and clinker, finish grinding and blending;
  - terminals and bulk logistics, SCMs;
  - ready-mix, precast/prestressed, products, packaged goods, returned concrete;
  - quality, regulation and emissions, markets, accounting and capital;
  - a national network twin of plants, terminals and markets;
- (b) a gym in which AI agents manage cement and concrete assets and whole companies end to end, with performance measured without being gamed.

It is to be built on asupersync, the franken suite and FrankenSim with its materials database, and it interoperates with franken_aggregates.

## Paradox
Concrete's operational truth looks fast and dense, much denser than mining's or forestry's:
- batch weights, scale tickets and GPS every load;
- hourly XRF, minute-level CEMS;
- same-day dispatch outcomes.

Yet the signals that decide value are biased, circular, delayed or private:
- **Strength.** 28-day strength is an acceptance measurand about specimens, run by third parties, biased low by field handling (MOR_CASE E246–E249). The acceptance rule punishes any low break, so the industry rationally overdesigns by about 1,525 psi against about 690 psi required, spending about $8/yd³ of cementitious material as insurance (E247, E255).
- **Volume.** National ready-mix volume is derived from USGS cement shipments (Part C).
- **Plant output.** No free source anywhere gives plant-level cement or clinker output (E225, E275, E281, E298, E319).
- **Dispatch correlation.** Dispatch outcomes are correlated within a day, so about 75,000 loads a year may be only a few hundred independent observations.

A gym scored on the dense signals rewards the industry's own pathologies:
- overdesign and overbatching;
- capacity-basis games;
- deferred kiln maintenance;
- quote-as-demand;
- transfer-price shifting.

A gym scored on the honest signals may be too slow or noisy to rank policies.

The owner also wants a national twin of every plant and its distance to markets, built from public data that hides exactly the quantities a twin needs. Either the system is fast and flattering, or honest and too thin to matter, unless a hidden mechanism makes it both.

## Falsifier
The session stops if either holds:
- **(a) Already answered.** franken_mining's plan transfers to cement and concrete by renaming alone: at least 90% of its subsystems map with no new mechanism, and its testpit serves as the gym.
  - Check: MOR_CASE Part A (E010–E099) and `planning/research/R2_mining_subsystems_and_concrete_analogues.md` §3.
  - *Pre-check (operator, 2026-11-28 21:20Z): does not fire.*
    - R2 §3.16 names nine concrete subsystems with no mining analogue: terminals/import logistics, SCM qualification, submittals/approvals, the quote-to-project graph, precast beds, packaged goods, returned concrete, an antitrust wall, and the canonical ticket/ID spine.
    - The mining plan mentions "gym" zero times (E035).
    - Its operations twin, tailings, workforce and FA-bridge crates are plan-only (E045).
- **(b) Malformed.** No decision-relevant quantity in the chain has both a published quantitative model and free data to calibrate or score it.
  - *Pre-check: does not fire.* Each of the following has both:
    - process CO₂ (GHGRP Subpart H closed form, E269–E273);
    - acceptance statistics (ACI 318 and the NRMCA benchmark, E244–E255);
    - monthly district cement shipments (USGS MIS, E209);
    - plant-level fly-ash disposition (EIA-923, E304);
    - published spatial-IO parameters (E331);
    - an open strength dataset (UCI, CC BY 4.0, E339);
    - ready-mix dispatch benchmark instances (E337–E338; licence unverified).
  - Each pane must still re-check (b) for its own domain. If a decisive quantity in your pass has no published quantitative model and no free data, say so.

## Flagship tasks
These are concrete test cases for every pass, not a wedge decision. They come from R2 §9.1.
- **FC-1 Metro ready-mix network.**
  - The network: 5–12 plants, 60–150 mixer trucks, one metro, sealed jobsites and traffic, 2–4 competitors, cement supply on a baseline.
  - Decisions:
    - order acceptance and scheduling;
    - plant and truck assignment;
    - load size and release timing;
    - returned-concrete disposition;
    - mix targets (f′cr, cementitious, SCM %);
    - quoting and pricing;
    - fleet and drivers.
- **FC-2 Integrated cement plant with 2–4 terminals.**
  - The assets: quarry chemistry, raw mill, one kiln line (preheater/precalciner), cooler, two finish mills, silos, rail/barge terminals.
  - Decisions:
    - raw mix and correctives;
    - fuel and alternative-fuel mix;
    - kiln campaigns and refractory outages;
    - product schedule (Type I/II vs IL);
    - terminal replenishment;
    - emissions headroom;
    - make-vs-buy clinker.
- **FC-3 Precast/prestressed plant.**
  - The assets: 4–10 beds, forms, curing, yard, an engineering queue, erection.
  - Decisions: bed and form scheduling, curing regime, stripping and transfer strength, backlog and quoting.
- **FC-4 Regional integrated company.**
  - The assets: 1–2 cement plants, 4 terminals, 30 ready-mix plants, 2 precast plants, an aggregates interface, books in franken_accounting.
  - Decisions: capital allocation, M&A, decarbonization, transfer pricing, covenant and financing.
- **FC-5 National cement network twin.**
  - The scope: every US clinker and grinding plant and major terminal, imports by customs district, demand by state or county.
  - Several producer seats under an antitrust wall.
  - Uses: scenario analysis and real-lane forecast scoring.

## Scope
- Architecture and crate map; consumption posture toward asupersync, the suite, FrankenSim and franken_accounting; the aggregates seam.
- Physical state and fidelity:
  - raw mix, kiln and clinker, mills, silos;
  - hydration and strength, fresh concrete, durability, mass concrete, curing;
  - which models are sealed truth and which are agent-visible.
- The gym: unit of work, scoring, lanes, anti-exploitation, resolution lags, multi-firm worlds, the agent surface.
- Operations and commercial: dispatch, production planning, terminals and logistics, SCMs, precast, packaged goods, pricing and quotes, solvers.
- Quality, regulation, emissions and carbon, safety jurisdiction, antitrust.
- Agency and assurance: autonomy levels, authority, the OT boundary, audit of agent actions, the books.
- The FrankenSim and matdb cementitious expansion; the public-data lane; the national twin.
- Wedge, build order, kill criteria, pre-mortem.

## Out of Scope
- Writing implementation code in this session. Bounded probes and scripts in `deliverables/scripts/` are allowed.
- Construction-aggregates operations, which belong to `franken_aggregates`; only its interface is in scope.
- Structural engineering sign-off. Legal, tax, investment or antitrust advice to real parties. Any action on real plants, control systems, accounts or markets.
- Editing any sibling repository (FrankenSim, mining, FA, asupersync, franken_aggregates): all are read-only.

## Mode
fresh-question: a design-space investigation over code and documents.

## Provenance
- Owner request: MOR_CASE E001–E002.
- Evidence base: `/Users/jemanuel/projects/franken_concrete/MOR_CASE.md` (E001–E365, 359 rows).
- Digests: `/Users/jemanuel/projects/franken_concrete/planning/research/R2–R7`. Their errors are listed in "Digest Corrections Recorded".

## Stakes
The answer fixes the costliest-to-reverse choices:
- the claim, ledger and ticket/ID schemas;
- the gym's unit of work;
- the physical-fidelity ladder;
- the substrate posture;
- the wedge;
- the build order of a 24–36-month program.

The risks: a wrong gym design produces false claims that agents run concrete companies better. A wrong substrate choice forces a rewrite. A wrong wedge repeats the model project's open-M0 breadth problem.

## Initial paradox bead

H-000 (origin: anomaly_spawned, state: proposed):

```yaml
claim: A cement-and-concrete gym can be both fast and honest only if (i) agents are scored on harness truth cash in
  sealed worlds whose hidden truth model differs from any model the agent can query, across a declared family of
  misspecifications that includes the industry's measurement biases (field-cured low breaks, batch-scale and
  moisture bias, silo bulk density) and incentive pathologies (overdesign, overbatching, capacity bases), with
  requirements (legal load, HOS, acceptance, permits) as hard gates never priced; and (ii) every consequential
  forecast is registered before resolution and scored against public lanes that resolve monthly (USGS MIS district
  shipments, PPI, Census construction spending) or against tenant data where a real lane exists.
mechanism: Exploiting one simulator's blind spot does not transfer across a family of differently-wrong truth
  models; pricing acceptance risk instead of zeroing low breaks removes the overdesign reward; monthly public lanes
  convert slow, aggregated real truth into an unforgeable score record.
falsifier: (1) A policy that wins in sealed worlds loses to the competent-operator baseline when the truth family is
  widened by one plausible misspecification class in a majority of planted cases; or (2) a "zero low breaks"
  overdesign foil is promoted under the proposed score; or (3) no decision-relevant public lane yields >= 80
  independent resolutions within 24 months.
expected_evidence: Monthly USGS district shipments with ~75-day lag; PPI monthly; published dispersion of strength
  (NRMCA SD ~512 psi) and acceptance arithmetic; competing published model families for hydration and strength
  (ACI 209 vs fib MC2010 vs maturity) and for dispatch (DES vs MILP), which disagree materially.
category: phenomenological
origin: anomaly_spawned
confidence: speculative
parent: Q-001
session: RS-20261128-how-should-frankenconcrete-be
```

---

## Self-test
1. [x] Out of Scope names the read-only siblings and no code, and is hard to misread.
2. [x] Falsifiers (a) and (b) can be checked from MOR_CASE in under an hour, and both were pre-checked.
3. [x] Each scope bullet is bound to a named pass in `MO-PASS-B1-B7.md`.
