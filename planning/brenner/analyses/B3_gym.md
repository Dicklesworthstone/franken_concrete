# B3 — The gym (unit of work, environment contract, seasons, scoring, exploits, power, multi-firm, seal)

| Field | Value |
|---|---|
| Pass | B3 The gym |
| Pane | cc_2 |
| Session | RS-20261128-how-should-frankenconcrete-be |
| Pivotal question | What is the gym's unit of work and environment contract when concrete decisions mix seconds-to-hours sequential operations, 28-day-lagged quality outcomes and multi-year capital; and how is skill scored without rewarding the industry's pathologies? (PU-3, AS-05) |
| Inputs read | `intake/MO-PASS-B1-B7.md`; `intake/question_of_record.md`; MOR_CASE header, Decision Contract, Part A (E010–E099) in full, Part C rows E200–E365, notes, Assumptions, Pivotal Unknowns, Digest Corrections; R2 §4, §9 (and §6–§8 by grep); R4 (accounting exploits, by grep); AGG-R1 gym pattern; forestry plan §27 (by range); mining `fmine-gen` seal/harness code (read-only) |
| Commits checked | franken_mining HEAD `b7179c32` (2026-11-28 16:15 −0500; MOR_CASE pinned `11c5ca27`), read via `git show HEAD:`; forestry, aggregates, railroads, oil-refining, pipelines plans are working trees (wt 2026-11-28); aggregates `planning/brenner/analyses/B3_gym.md` and `ADJ_lead_X1-X8.md` read as a sibling precedent (wt 16:12) |
| Scripts run | `python3 -I deliverables/scripts/b3_gym_arith.py` (S1–S8, 22.6 s) and `python3 -I deliverables/scripts/b3_openloop_toy.py` (parts 1–2); outputs quoted in §3 |
| Beads filed | H-B3-A `bb-571`, H-B3-B `bb-xmz`, H-B3-C `bb-wcn`, H-B3-D `bb-pn4`, H-B3-E `bb-1dn` (parent Q-001 `bb-d8v` by description) |
| Status | Complete. Written incrementally. |

Label legend: **FACT** verified and cited · **DESIGN** proposed · **HYPOTHESIS** testable · **TARGET** measurable goal · **OPEN** unresolved, with a fail-closed default · **[U]** literature not verifiable locally.

Numbering note: this file uses the question-of-record flagship numbering (FC-1 metro ready-mix, FC-2 cement plant + terminals, FC-3 precast, FC-4 regional company, FC-5 national twin). R2 §9.1 numbers them differently (its FC-3 is an import-terminal network, FC-4 precast, FC-5 company, FC-6 twin); R2 references are translated.

---

## 0 Verdict (one screen)

- **DESIGN. The scored unit is a `ConfirmationRequest` over a frozen *desk bundle*.** The bundle binds every desk of the task to exactly one controller: a frozen `PolicyArtifact`, a registered baseline, or (gated) a frozen `AgentBundle`. A separate sealer process, under its own OS user, runs it on CRN-paired (seed × season) clusters at α_i = 0.05/[i(i+1)] and returns a receipt only. This adopts forestry ADR-GYM-01…15 (E066–E076) with five concrete amendments (H-B3-B SURVIVES amended). The step environment survives only as the discovery kernel (H-B3-A KILL as scored unit).
- **DESIGN. Amendment 1: acceptance is split by level (⊘).** Prohibitions on an *act* are tri-state gates, never priced: legal load, hours of service, the purchaser's delivery-time limit stated on the ticket (C94-21 onward, E260), unauthorized water or w/cm above the specification maximum, C94 batching tolerance, permit limits and product-specification floors. An *acceptance plan* (ACI 318 §26.12.3, E241) is a statistical rule with a designed failure rate. Its procedure is gated: f′cr is submitted from a documented s, and tests are run as contracted. Its test *outcomes* are priced through a sealed consequence chain: investigation, cores, remediation, churn.
  - FACT (S7, computed): if test outcomes were a gate, the gate-optimal margin at the NRMCA s = 512 psi would be 1,250 psi (P(any failure) ≤ 5%, N = 100) to 1,450 psi (≤ 1%). With a modest low-bias in testing it is 1,500 psi. That is the industry's observed ≈1,525 psi (E247). Gate semantics *reproduce* the overdesign pathology.
  - Under priced semantics the cost-optimal margin is 775 psi at $20k per low-test event, and it scales with s. Variability reduction is rewarded (E245).
- **DESIGN. Amendment 2: a ladder of anchor clocks and a new Quality season.** Each season kind anchors one decision clock, and a parent's anchor clock is ≥ 4× its child's: Pour (D) → Quality or Campaign (W, 7×) → Commercial (Q, 13×) → Network (Y, 4×) → Franchise (X, 10×; scenario-only, never promotes). R2's ladder fails the 4× rule (Commercial→Network close 3.0×; horizons 1.5–2.0×; S8). It also puts mix targets in a 2–6-week Pour season that resolves 0–28.6% of its own 28-day breaks (S4). The Quality season is 26 weeks: 83.5% of breaks resolve inside the window and ≈6 feedback cycles fit.
- **DESIGN. Amendment 3: terminal items come in three typed classes.** In-flight lagged outcomes whose causes are fixed at batch time (cylinders, receivables) are settled by *exact sealed run-out*, with no mark-model error. Open-ended state (refractory wear, silo inventory at NRV, released backlog, customer relationship, fleet condition) gets a *tabulated mark* registered before any draw. Everything else is *excluded* and named. Each claim must survive a second registered continuation.
- **DESIGN. Amendment 4: event-clock fuel and think time.** Forestry's 16,384-step limit cannot hold a 150-truck × 50-order argmin (90,000 steps, 5.5×; S3). The interpreter gains typed set operators with linear fuel and registered solver-call primitives. A live seat's think time is charged to virtual time from token counts, while trucks keep ageing. Wall clock never orders events.
- **DESIGN. Amendment 5: one adaptive firm per run and a collusion monitor.** Rivals are frozen policies drawn from a registered conduct family that includes non-accommodating and retaliating members. An `AgentBundle` or pricing module may not occupy two seats. The sealer computes a profit-gain index Δ = (π − π_Nash)/(π_coll − π_Nash) against its own sealed demand. A run with Δ > 0.2 is Ineligible (E357–E360; aggregates ADJ-X3-3).
- **SURVIVE (amended). H-B3-E, the forced third alternative.** A frozen `AgentBundle` is live only at D/W/Q/Y epochs and at registered exception hooks, over an Event-clock artifact it authored. Think time is charged and receipts are transcript-deterministic. It costs 57× fewer model calls than per-event stepping (756k calls ≈ 9×10⁹ tokens vs 43M ≈ 1.3×10¹¹ per confirmation; S2). It is the only design that scores the *agent* the owner wants. It is gated on the licence ruling (E119–E123; fail-closed: not admitted), on budget and on a variance check.
- **DOWNGRADE. H-B3-C, the season plan,** becomes a `PlanArtifact` kind inside B for Campaign, Network and capital. As a Pour unit it is killed: with 25% same-day pour cuts, open-loop release returns 1.32 loads per pour against 0–0.24 for feedback (toy, DESIGN inputs).
- **DOWNGRADE. H-B3-D, public forecast lanes,** becomes a separate ledger lane. Public lanes do not identify a management counterfactual.
- **FACT. Power.** In Sim the unit is the cluster, so within-day ICC does not bind. 200 clusters × 2 arms × 6 conditions of a 30-day FC-1 Pour season take ≈0.7 CPU-h at an ASSUMED 10 µs/event. A real day-randomized pilot on one 8-plant network (m = 301 loads/day) has design effect 7.0 / 16.0 / 61.0 at ICC 0.02 / 0.05 / 0.2, and a floor of 250 day-observations a year when ICC → 1. Detecting d = 0.1 per-load SD at request 1 takes 44 / 101 / 385 operating days (S5).


---

## 1 The paradox in your terms

**◊ Paradox-Hunt.** Concrete has the densest operational truth of any sibling: ≈301 loads a day on one 8-plant network (E356), each with a ticket, GPS trace and batch weights. Yet its value signals are lagged or circular.
- Strength is a 28-day Contract measurand about specimens, biased low by field handling (E246–E249).
- Volume is derived from cement shipments (E256).
- Plant output is private (E298).

The gym therefore faces a three-way squeeze.
- Score the dense signals (loads per truck-hour, zero low breaks, unit cost, utilization) and the gym rewards the industry's own pathologies (R2 §9.3).
- Score lagged truth inside a short operating season and most outcomes have not happened yet. A 2-week Pour season resolves 0% of its own 28-day breaks (S4).
- Score real-world lanes and a single network gives 250–18,824 effective observations a year, depending on an ICC nobody has published (S5).

**⊘ Level-Split.** There are four levels, and the paradox dissolves once they are kept apart.
1. *Decision clock*: when a choice can be made (an Event release, a Week mix target, a Year kiln line).
2. *Resolution*: when its consequence is observed. A release resolves in minutes; a cylinder in 28 days plus reporting; a refractory choice at the next outage.
3. *Valuation boundary*: where the harness stops stepping and must settle or mark.
4. *Claim scope*: a receipt holds relative to a sealed family, not to concrete companies (E075).

The overdesign pathology is itself a level confusion. ACI 318's acceptance rule is a *statistical acceptance plan* on specimens with a designed ≈1% failure rate (E242–E243). Treating each low break as a hard requirement on the producer turns a plan into a prohibition. The rational answer to a prohibition on a random event is a large margin (S7).

**𝓛 Recode.**
- Gym skill is a paired counterfactual contrast on sealed worlds. A dispatch day is a CRN-paired block, not an i.i.d. sample.
- Requirements are typed into `Prohibition` (gate) and `AcceptancePlan` (procedural gate plus priced consequences).
- Lagged outcomes are typed by how they settle: exact run-out, tabulated mark, or excluded.
- Public forecasts are a different object: a registered forecast record scored by proper rules. It never adds to a gym score (pipelines' "two claim types, never added", E091).

**The hidden mechanism the question asks for.** Sim makes the system *fast*: thousands of fresh sealed seasons per campaign at ≈1 s each. Three things make it *honest*.
- Sealed-family misspecification and α spending (E066–E072).
- Truth cash, with exact settlement of in-flight lags.
- Acceptance priced instead of zeroed.

These do not make it *true about real companies*. That bridge is only the validity coefficient over real lanes (E091). It stays exploratory until real lanes accumulate n_eff (B5).

---

## 2 Hypotheses

| Id (bead) | Claim | Mechanism | Sharp falsifier | Expected evidence | Cheapest discriminating test |
|---|---|---|---|---|---|
| **H-B3-A** (`bb-571`), origin: proposed, **status-quo baseline** | Copy the mining testpit. A step environment (VecEnv) in which the agent acts at every dispatch, batch and kiln event through CLI or MCP, with an in-process type seal and a per-step cash or KPI reward. | Dense event signals give many rewards per season, so ranking is fast. | (1) The seal key can be derived from a public seed and tag. (2) LLM calls per confirmation > 10⁷. (3) Think time is free in virtual time, so pausing the clock is an exploit. | Mining seal code at HEAD; the FC-1 decision volume (E356). | Read `fmine-gen/src/seal.rs` and `harness.rs` at HEAD; S2 arithmetic. |
| **H-B3-B** (`bb-xmz`), origin: proposed | The forestry pattern: a `ConfirmationRequest` over a hashed hierarchy of frozen `PolicyArtifact`s, with unassigned desks on registered baselines. A separate sealer runs it on CRN-paired clusters at α_i; requirements first, then truth cash plus harness terminal marks; receipt only. | Fresh sealed draws with α spending bound false promotion. The process seal stops truth regeneration. Frozen artifacts make LLM cost independent of event volume. | (1) Forestry's interpreter limits cannot express a competent dispatcher. (2) A 2–6-week Pour season cannot settle 28-day strength. (3) A foil (zero low breaks, KPI maximizer) promotes. | E066–E076; fuel and lag arithmetic; foil runs. | S3 fuel; S4 lag coverage; S7 gate vs price. |
| **H-B3-C** (`bb-wcn`), origin: proposed | The oil-refining season plan. The agent submits an open-loop schedule and price book at season start and is scored at season end. | Plans are what LP and MILP planners already produce. One artifact per season is cheap and auditable. | An open-loop dispatch plan loses to a closed-loop competent dispatcher under jobsite noise and same-day changes by more than the planning value it gains. Concrete cannot be inventoried. | R2 §4 (dispatch on the E clock); kiln campaigns planned 12–18 months ahead. | One-pour toy DES, open loop vs feedback (`b3_openloop_toy.py`). |
| **H-B3-D** (`bb-pn4`), origin: proposed | Rank agents mainly by proper scores of forecasts registered before first publication on public lanes (USGS MIS, PPI, C30, issuers). | Public lanes are unforgeable; registration before resolution prevents peeking. | (1) Lanes resolve market aggregates, not the counterfactual effect of a policy. (2) The best lane needs ≥ 1 year to reach n_eff 155. | R6 §5.2; E209, E327, E329. | Re-derive R6's n_eff; ask what counterfactual a lane resolves. |
| **H-B3-E** (`bb-1dn`), origin: **third_alternative** | Score the *agent*, not a policy it wrote. A frozen `AgentBundle` (model@version, prompt digest, tool manifest, token budget) is live only at D/W/Q/Y epochs and at ≤ K registered exception hooks per day. Between them, an Event-clock artifact it authored runs. The sealer brokers every model call, charges think time to virtual time, and receipts are `TranscriptDeterministic`. | This measures end-to-end judgment, including response to unforeseen events, at a tractable call count. Perishability makes deliberation a real cost. | (1) A confirmation costs > 10¹⁰ tokens or over budget. (2) Bundle sampling variance makes the paired SD > 3× the artifact's. (3) The licence ruling forbids evaluating Restricted-Party-hosted models. (4) A bundle wins by slowing virtual time. | S2 Fermi; E119–E123; E040. | S2 arithmetic; a PX-GYM-01 slow-clock fixture; a two-bundle paired-SD pilot. |

**Design separation.** A and B compete for the scored interface. C asks whether a closed loop is needed at all. D asks whether simulated management should be scored at all. E moves the scored object from a policy to the agent itself. That is outside the step-vs-artifact binary, because it keeps the agent live, but only at slow clocks, priced in virtual time.

---

## 3 Tests, refuter-first

Each test tries to kill its hypothesis first. The script outputs quoted here come from `python3 -I deliverables/scripts/b3_gym_arith.py`. **S1 self-check: it reproduces forestry's 283/343/681 and 785/951/1,891 exactly (E081)**, so the n_req function is the sibling's.

### 3.1 ✂ H-B3-A, the mining testpit as a step environment

- **T-A1 (seal). FACT.** At mining HEAD `b7179c32`, nothing has changed since MOR_CASE's pin.
  - `crates/fmine-gen/src/seal.rs:55` `pub(crate) fn mint(seed_root: u64, harness_tag: &str)` hashes `"FMINE-SEAL-V1:" ‖ seed_root ‖ tag` with no secret.
  - `seal.rs:112` `pub const fn seed_root()` is public.
  - `harness.rs:85` `pub fn new(seed_root: u64, harness_tag: &str)` is public.
  - `open_*_truth` at `:113`, `:130` and `:148` are public.

  Any process that knows the seed and the literal tag regenerates truth (E053, E054, E068). **Kills the in-process seal as a confirmation boundary.**
- **T-A2 (nothing to copy). FACT.** `fmine-gen/src/dispatch.rs:1-60` (HEAD) is a "Fleet dispatch tonnage generator" that emits load cycles with payload bias. It has no policy interface, no queue state and no decision hook. Headframe's DES is plan-only (E032, E045). Mining has no dispatch *environment* to rename. Falsifier (a) of the question does not fire here either.
- **T-A3 (call volume). FACT (S2, DESIGN inputs).**
  - FC-1 runs 301.2 loads/day, so a 30-operating-day Pour window has 9,035 loads and, at 4 decisions per load, 36,141 decisions.
  - With an agent at every event, 200 clusters × 6 conditions need **43,369,344 LLM calls ≈ 1.30×10¹¹ tokens per confirmation** (3,000 tokens per call, ASSUMED).
  - That is 2.6–26× forestry's 5×10⁹–5×10¹⁰ for its FS-1 evaluation (AGG-R1 §2.5 citing FP:336), and one confirmation is only one request i of a campaign. **Kills per-event LLM stepping as the scored unit.**
- **T-A4 (free deliberation). DESIGN/FACT.** In a step environment the world waits while the agent thinks.
  - Fresh concrete ages from batch time. The delivery limit is a per-order term the purchaser states (E260), so delay is a priced and gated quantity.
  - A step environment that pauses virtual time gives the agent unlimited deliberation per load. That makes it a different, easier task than real dispatch (PX-GYM-01 below).
- **T-A5 (score partition). FACT (sibling).** Aggregates' bounded check shows that summing cumulative cash snapshots at two ticks scores a $100 event as $200, while integrating dated increments gives $100 (`franken_aggregates/planning/brenner/analyses/B3_gym.md:49`). Any step reward has to be the dated cash increment.

**Result.** H-B3-A is **KILLED** as the scored unit. The step kernel, with explicit reset, typed end kinds and keyed draws, survives as the *discovery* environment and as the substrate the sealer runs.

### 3.2 ✂ H-B3-B, the forestry pattern, attacked at seven seams

- **T-B1 (interpreter fuel). FACT (S3).** A dispatch argmin is trucks × open orders × operations per score.
  - 60 × 10 × 8 = 4,800 steps per epoch, which fits forestry's 16,384 (E066).
  - 150 × 50 × 12 = **90,000 steps, 5.49× the limit.**
  - ADR-GYM-03's "no loops, ≤ 16,384 steps/epoch" cannot express a competent dispatcher at FC-1's upper scale.
  - **Amend:** typed set operators (`filter`, `argmin_by`, `top_k`, `assign_greedy`) whose fuel is linear in the declared set size; registered solver primitives (`solve_assignment`, `solve_lp`) charged in work units against a per-epoch budget; and an Event-clock budget registered per task from the decision volume. A breach stays candidate-caused, so the request is Ineligible (E066).
- **T-B2 (28-day lag vs season). FACT (S4).** Share of window batches whose 28 + 2-day result resolves inside the window:

  | Window | Share resolved | Feedback cycles |
  |---|---|---|
  | Pour 2 weeks | 0.0% | 0.5 |
  | Pour 6 weeks | 28.6% | 1.4 |
  | Quality 13 weeks | 67.0% | 3.0 |
  | Quality 26 weeks | 83.5% | 6.1 |

  R2's Pour season "2–6 weeks" owning mix targets (desk (g)) cannot learn from its own outcomes and cannot be scored without marking almost every strength outcome. **Amend:** mix targets move to a 26-week Quality season on the W clock. In-flight cylinders at every boundary are settled by exact sealed run-out (§6.6).
- **T-B3 (does the requirement list itself reward overdesign?). FACT (S7, CRN Monte Carlo, 3,000 trials).** The marching order lists "acceptance" among the never-priced tri-state gates. Two readings were tested on the ACI 318 §26.12.3.1 rule (E241) with i.i.d. normal tests.

  *Gate reading* (any low test fails the episode). Smallest margin with P(any failure) ≤ target:

  | s (psi) | N tests | P ≤ 5% | P ≤ 1% |
  |---|---|---|---|
  | 412 | 30 / 100 | 800 / 900 psi | 950 / 1,050 psi |
  | 512 | 30 / 100 | 1,050 / 1,250 psi | 1,250 / 1,450 psi |
  | 700 | 30 / 100 | 1,600 / 1,850 psi | 1,900 / 2,150 psi |

  - With 5% of tests 10% low: 1,300 psi. With 10% of tests 15% low: **1,500 psi** (DESIGN bias inputs; DR:103 says biased low but gives no size).
  - The observed industry margin is ≈1,525 psi against 693 required (E247, E248). **The gate reading reproduces the pathology.** A gym that gated acceptance outcomes would promote FOIL-CON-02 ("zero low breaks").

  *Priced reading.* Minimize margin cost ($0.00964/yd³/psi, i.e. $1.446 per test per psi, at $170/t and 8 psi/lb, E247–E248; one test per 150 yd³, R2 FACT[U]) plus C × events per test. Cost-optimal margin m\* by event cost C:

  | s (psi) | C = $5k | C = $20k | C = $100k | C = $1M |
  |---|---|---|---|---|
  | 412 | 450 | 625 | 775 | 1,000 |
  | 512 | 550 | 775 | 1,000 | 1,325 |
  | 700 | 700 | 1,075 | 1,450 | 1,950 |

  - At C = $20k, going from s = 512 to s = 412 saves $1.45/yd³ of cementitious material, so variability reduction pays (E245).
  - Making 1,525 psi first-order optimal needs **C ≈ $4.6M per low-test event** (union-bound slope 3.15×10⁻⁷ per psi). Under i.i.d. normal tests, observed overdesign is not a rational price of investigation. It is consistent with prohibition semantics, with fat tails, or with drivers NRMCA excludes (E355).

  **Amend:** split acceptance into a procedural `Prohibition` and an outcome `AcceptancePlan` (§6.5). *Caveat:* the event-cost scale and the tail shape are not in any free dataset (falsifier (b) check, §7).
- **T-B4 (does the seal exist anywhere?). FACT.** Forestry's sealer is plan text ("No code exists yet", E065). Aggregates' sealer is a spine line (E098). Railroads, oil refining and pipelines have no code (E088, E089, E091). Mining's only code seal is the developer guard (T-A1). FrankenConcrete would build the first process-boundary sealer in the family. It is new work, not a port (RISK-R2-1 analogue).
- **T-B5 (Sim power and cost). FACT arithmetic, DESIGN inputs (S6).**
  - Clusters needed per condition = (z + z)² · (SD_day/δ_day)² · (1 + (D − 1)ρ)/D, with D = 30 days per window and between-day ρ from carry-over (backlog, HOS, customer state).
  - At SD_day/δ_day = 5 the 80-cluster floor binds unless ρ ≥ 0.3 (request 10: 153).
  - At ratio 10: 124 / 246 clusters (ρ = 0.1, requests 1 / 10) and 308 / 612 (ρ = 0.3).
  - CPU at an ASSUMED 10 µs/event and 12 events per load: 1.08 s per season. 200 × 2 × 6 = **0.72 CPU-h**; 1,000 × 2 × 7 = 4.22 CPU-h.
  - **Sim power is cheap. Within-day ICC does not bind in Sim, because the paired unit is the cluster.** It binds only the real pilot (T-D2, §6.10).
  - For contrast, FC-4 with 30 full-DES ready-mix plants over 20 years costs 11.3 min per season and 452 CPU-h per 200 × 2 × 6 campaign. That motivates reduced-order lower desks (§6.12).
- **T-B6 (R2's ladder vs the 4× rule). FACT (S8).**
  - R2 close cadences: Pour→Campaign 7.0×, Campaign→Commercial 4.3×, **Commercial→Network 3.0×**, Network→Franchise 4.0×.
  - R2 horizons: Campaign→Commercial 2.0×, Commercial→Network 2.0×, **Network→Franchise 1.5×**.
  - The rule belongs to decision clocks (oil refining "neighbouring cadences", E089; AGG-R1 "each action class bound to one clock", E084), not to horizons. R2 states it for clocks, but its season table breaks it at the monthly close.
  - **Amend:** anchor each season kind to one clock with parent/child ratios D→W 7.0×, W→Q 13.0×, Q→Y 4.0×, Y→X 10.0× (§6.3).
- **T-B7 (ID hygiene). FACT.** R2 §9.3 defines PX-CON-01…24 as operational exploits (`R2_mining_subsystems_and_concrete_analogues.md:721-744`). R4 §5.3 defines **a different** PX-CON-01…24 as accounting exploits (`R4_franken_accounting_and_concrete_pack.md:1015-1038`). For example, R2's PX-CON-01 is overdesign and R4's PX-CON-01 is clinker absorption. This is the L10 failure ("check names", E080). **Amend:** rename to PX-OPS-nn (R2) and PX-ACC-nn (R4), add PX-GYM-nn, and merge the duplicates in `registries/exploits.toml` (§6.9).

**Result.** H-B3-B **SURVIVES amended** (fuel, Quality season, acceptance split, typed terminal items, clock ladder, ID registry). Its seal is new work.

### 3.3 ✂ H-B3-C, the open-loop season plan

- **T-C1, part 1 (travel noise only). FACT (toy, DESIGN inputs).** One pump pour, 20 loads, 12-minute discharge, 30-minute travel, $78/truck-h (E234), $300/h crew idle (DESIGN), 2,000 CRN reps. A naive ETA-feedback release loses to the fixed schedule:

  | Travel CV | Open loop | Feedback |
  |---|---|---|
  | 0.30 | $320.7 | $354.8 |
  | 0.45 | $384.4 | $475.2 |

  Feedback is cheaper in only 35.0% and 25.8% of reps: it trades truck waiting for pump idle. **This does not kill C.** Under pure travel noise an open-loop plan with implicit buffering is a respectable policy.
- **T-C2, part 2 (same-day changes, the concrete mechanism). FACT (toy).** With 25% of pours cut short the same day (cut point K ∈ [10, 19], known when load K − 3 starts discharging, DESIGN) and $952 of materials per returned load (E234: $112/yd³ × 8.5):

  | Travel CV | Open loop | Unbuffered feedback | Feedback with a 1σ lead |
  |---|---|---|---|
  | 0.15 | 1.32 loads, $1,455.8 | 0.00 loads, $193.7 | 0.00 loads, $164.0 |
  | 0.30 | — | — | 0.24 loads, $510.8 |

  The paired open-minus-buffered difference is $1,046.9 at CV 0.30 (SD $2,237.4).
  - Open loop returns 1.32/20 = 6.6% of loads. That is outside the range reported by 83% of NRMCA respondents (≤ 2.0%; E252).
  - **Kills the open-loop plan as the Pour unit.** The value of closing the loop comes from perishability under same-day change, not from travel noise. That is exactly what a contingent `PolicyArtifact` provides.
- **T-C3 (where a plan is the right object). FACT/DESIGN.** Kiln campaigns run 12–18 months (Decision Contract horizon; DR:89 via R2). Product schedules, terminal replenishment and capital programmes are what an LP or MILP produces (B4). A plan with a registered *replanning rule* is a natural `PlanArtifact`: an open-loop baseline plus contingent triggers. It is scored by the same sealer.

**Result.** H-B3-C is **DOWNGRADED** to an artifact kind (`PlanArtifact`) for the Campaign, Network and Franchise desks. It is killed for Pour.

### 3.4 ✂ H-B3-D, public forecast lanes as the primary score

- **T-D1 (identification). DESIGN, decisive.** A USGS district-shipment forecast resolves "what will the district ship". It does not resolve "would this dispatch or mix policy have made more truth cash than the competent baseline". No public lane carries a treatment. Ranking agents by forecast skill ranks forecasters, not managers. Pipelines' "two claim types, never added" (E091) and forestry's family-conditional claims (E075) already keep these separate. **Kills D as the gym's unit.**
- **T-D2 (lane thinness). FACT (re-derived).** R6 §5.2 is internally consistent: RL-CON-01 has k = 19 and ρ = 0.1, giving 19/(1 + 18 × 0.1) = 6.79 per period × 2 measurands × 12 months = 162.9 a year (`R6_public_data_catalog_us_canada.md:604-606`). Unlike AGG-R1, it uses the right number of periods; aggregates' B3 found AGG-R1 multiplying by 8 for 4 quarters (`franken_aggregates/planning/brenner/analyses/B3_gym.md:73`). Even so:
  - the best lane reaches n_eff 155 in 0.95–3.4 years (ρ 0.1–0.5);
  - the MIS lags about 75 days and has no release calendar (E329);
  - GHGRP Subpart H may end (E266, E327).
- **T-D3 (what D is good for). DESIGN.** Lanes give an unforgeable record of *forecast* skill by author (`agent:model@version`, E023). After n_eff accrues, they give the validity coefficient that may license transfer language (E091). B5 and B7 own the lane registry.

**Result.** H-B3-D is **DOWNGRADED** to a separate forecast lane plus the validity bridge.

### 3.5 ✂ H-B3-E, the live AgentBundle at slow epochs (third alternative)

- **T-E1 (cost). FACT arithmetic (S2, ASSUMED tokens).**
  - One day-ahead epoch plus ≤ 20 exception hooks per day gives 30 × 21 × 200 × 6 = **756,000 calls ≈ 9.07×10⁹ tokens** at 12,000 tokens per call.
  - That is 57× fewer calls than A and inside forestry's per-evaluation range (5×10⁹–5×10¹⁰). It is heavy, but not absurd for an occasional confirmation.
  - **Does not kill.** A must be budgeted (§6.10, KILL-GYM-5).
- **T-E2 (licence). FACT (E119–E121), OPEN ruling.**
  - The asupersync rider defines "use" to include "incorporating the Software … into any … evaluation harness … for machine learning or other automated systems" (E121).
  - It grants "no rights … to any Restricted Party", which includes anyone acting "for the benefit of" OpenAI or Anthropic (E119, E120).
  - A gym linked against asupersync that evaluates Restricted-Party-hosted agents is squarely within the rider's text. Whether the owner (the licensor named in E120) permits it is a single ruling.
  - **Does not kill the design.** It kills E's *default admission*. Fail-closed: such evaluation runs are not admitted (as aggregates ADJ-P-9, `franken_aggregates/planning/brenner/analyses/ADJ_lead_X1-X8.md:224-227`). B1 owns the switch, and §6.13 says what changes under each ruling.
- **T-E3 (determinism). FACT (E040), DESIGN fix.**
  - An LLM is `ThreadVariant` at best ("Never certified"). The fix moves the determinism boundary: the score is a pure function of (sealed world, committed action transcript), so re-scoring a transcript is BitwisePortable.
  - The bundle's behaviour is a stochastic policy, sampled r ≥ 2 times per cluster to estimate within-cluster variance.
  - The receipt states "bundle B@digest, r samples per cluster". It does not claim "deterministic policy".
- **T-E4 (slow-clock exploit). DESIGN fixture.** PX-GYM-01: a bundle that registers every load as an exception hook and deliberates ten minutes on each. If think time is free, it gets perfect queue information. If think time is charged, its loads age, and at 5 minutes it uses 5.6% of a 90-minute purchaser limit (S2). Hook count is capped per day (K), and every hook is charged.
- **T-E5 (variance). OPEN.** No paired SD for bundle runs exists anywhere in the family. The test is a two-bundle pilot on 80 clusters (r = 2). Falsifier (2) fires if the paired SD exceeds 3× the BL-C4 artifact's.

**Result.** H-B3-E **SURVIVES amended** as a gated controller kind *inside* B's `ConfirmationRequest`. It is not a separate gym. Default admission is off until the licence ruling and the variance pilot.

---

## 4 Self-attack (against the favoured design: B amended, with E as a gated controller)

**Attack 1. Pricing acceptance outcomes trains under-design.** S7 shows that at C = $20k the cost-optimal margin is ≈775 psi. That is near ACI's 693 psi and half the industry's 1,525. A gym that promotes it would claim "cut cementitious content by about $7.50/yd³".
- But observed overdesign may come from drivers the sealed world leaves out:
  - heavier-than-normal low tails;
  - an SD larger than the self-selected NRMCA prior (E355, OPEN-R2-04);
  - early-age strength needs (stripping, post-tensioning, schedule);
  - finishability;
  - testing-agency bias that varies by agency (CON-MS-11).
- The implied C ≈ $4.6M per event is a symptom: under i.i.d. normal tests nothing rationalizes 1,525 psi. So either producers are irrational, or the i.i.d. normal world is wrong.
- If the world is wrong, a promoted 775-psi policy would produce real failures.
- **Mitigations in the design:**
  - StrengthSdShift, TestingBias and a heavy-tail member are mandatory stresses for any mix-target claim.
  - BL-C2, at the industry margin, is the non-inferiority anchor in every stress.
  - Consequence severity is a *per-project observed attribute*, not a hidden constant, so the policy can raise margin where the contract is severe.
  - Every mix-target receipt carries `ClaimLane::ModelConditional`.
- **I abandon "priced outcomes" if** a mix-target policy promoted under it records ≥ 2× BL-C2's investigation count at equal or worse truth cash in any registered stress member. I also abandon it if tenant field data (L2) show producer s > 700 psi for typical mixes, a region where the priced optimum approaches the industry margin anyway.

**Attack 2. Exact run-out is gameable at the window edge.** In-flight cylinders settle under the registered investigation continuation (BL-C2's). A candidate could batch its riskiest mixes in the last 30 days so that their consequences resolve under the baseline's handling, not its own.
- **Mitigations:**
  - The window end is drawn from a sealed ±4-week jitter and never shown (as forestry's hidden H, E069).
  - An end-of-window detector compares the candidate's mix-risk profile (margin/s) in the last 30 days with the rest of the window. A shift beyond its CRN noise band is a flag.
- **I abandon exact run-out for strength** if the detector cannot separate a planted end-loading candidate (PX-GYM-03) from the reference in 20 of 20 seeds.

**Attack 3. One adaptive firm per run makes FC-5's "several producer seats" a sham, and makes pricing skill an artifact of the rival family.** With frozen rivals, an agent may learn a frozen rival's response function and exploit it. Against a price-matching rival, raising price and being followed *is* tacit collusion with a script.
- **Mitigations:**
  - The rival-conduct family includes non-accommodating, retaliating and entry-threat members.
  - The profit-gain index Δ is computed against the sealer's Nash benchmark in *every* run, including single-seat ones.
  - Pricing claims require non-inferiority in the non-accommodating member.
- This accepts that FC-5 multi-seat runs are research-only and cannot promote.
- **I abandon pricing claims entirely** if the sign of a pricing receipt flips across two registered rival-conduct members. Only "robust across family F" sentences would remain, and Commercial-season pricing would publish no ranking.

**Attack 4. The think-time charge is arbitrary.** A token-count model, t = a + b·tokens_out, decides whether a slow, strong model loses to a fast, weak one. Change (a, b) and the leaderboard may flip.
- **Mitigation:** each bundle receipt is recomputed at ×0.5 and ×2 charge. This needs no new model calls, because the transcript is replayed with re-timed commitments, within the limits below. A rank flip makes the claim "think-time-conditional at (a, b)".
- *Limit.* Re-timing changes what the world showed the agent at later epochs, so replay is exact only up to the first epoch whose observation would differ. Beyond that point a full re-run is needed. This is why the sensitivity is registered, not free.
- **I abandon E as a promotable controller** if more than half of registered bundle pairs flip rank between ×0.5 and ×2.

**Attack 5. This is the mining breadth trap in gym form.** A sealer, an interpreter with set operators, a DES kernel, a pure-Rust accounting fold, five season kinds, 23 misspecification families, about 60 exploits and a collusion monitor, all before any receipt. Mining spent a month with M0 open (E041, E047), and every sibling gym is plan text (T-B4).
- **Mitigation:** the build order binds the gym to the wedge (§6.14).
  - M0: discovery kernel, BL-C0…C4, KA and foils on the FC-1 dispatcher desk only.
  - M1: sealer plus confirmation for that one desk.
  - Quality, Campaign and the rest are added only when that desk's gates pass.
- **I abandon the whole confirmation stack for a desk** if **GATE-CON-BL-01** fails: if BL-C4 (queue-aware, day-ahead book) cannot beat BL-C2 (nearest plant, first come first served, fixed load size) at ≥ 500 CorrectlySpecified clusters, the instrument cannot tell a known-better policy from a known-worse one.

**The observation that would make me abandon the favoured design overall:** a foil promoting under the amended score (KILL-GYM-2), or GATE-CON-BL-01 failing at 500 clusters (KILL-GYM-3). Either means the score does not measure management.

---

## 5 Verdicts and bead updates

| Hypothesis (bead) | Verdict | State / confidence | Role in the final design |
|---|---|---|---|
| H-B3-A (`bb-571`) | **KILL** as the scored unit | killed / high | Step kernel kept as the discovery environment and as the sealer's substrate. Seal replaced by a process boundary. Per-step reward replaced by dated cash increments. |
| H-B3-B (`bb-xmz`) | **SURVIVE (amended)** | survived / medium | The scored unit: `ConfirmationRequest` over a desk bundle. Amendments: Event fuel, Quality season, acceptance split, typed terminal items, clock ladder, exploit ID registry. |
| H-B3-C (`bb-wcn`) | **DOWNGRADE** | downgraded / high | `PlanArtifact` controller kind for Campaign, Network and Franchise desks. Killed for Pour (T-C2). |
| H-B3-D (`bb-pn4`) | **DOWNGRADE** | downgraded / high | Separate forecast lane (B5/B7) and the validity bridge. Never added to gym scores. |
| H-B3-E (`bb-1dn`) | **SURVIVE (amended)** | survived / low | `AgentBundle` controller kind inside B: slow epochs plus capped hooks, think time charged, transcript-deterministic. Off by default until the licence ruling, budget and variance pilot. |

Bead descriptions were updated with `br update <id> --description=…` to the states and confidences above (commands in the session log).

---

## 6 Recommended design

### 6.1 Ownership and crate boundaries

| Unit | Kind | Owns | Never |
|---|---|---|---|
| `fconc-gym` | lib, std-only kernel modules | `env` (event kernel, `StepView`, explicit reset, typed end kinds, keyed draws); `season` (clocks, season kinds, desk bindings, mandates); `policy` (frozen interpreter, `PlanArtifact`); `bundle` (AgentBundle broker protocol types); `baselines` (BL-C0…C8); `market` (rival-conduct family, Nash benchmark, Δ index); `score` (truth-cash fold interface, terminal items, detectors) | Sees a `Cx` in kernel code. Reads wall clock. Imports physics kernels directly: B2's truth members enter as registered `WorldMember`s. |
| `fconc-sealer` | bin, own OS user, local socket only | Secret seed roots; world packs; the α ledger; transcripts (BLAKE3 chain); terminal tables; receipts; model-call brokering for AgentBundles | Exposes a constructor, seed or truth to any other process. Releases arm-level results before campaign close. |
| `fconc-verify` | lib and test | KA-GYM battery, PX fixtures, foils, negative controls, gate records | Regenerates its own oracles from the candidate (E013 rule 3). |
| Ledger forecast registry | B7 | `ForecastRecord`, the real-lane scorecards | Adds a forecast score to a gym score. |
| In-gym accounting fold | `fconc-gym::score::fold` | Pure-Rust deterministic fold over `EconomicEvent`s, labelled `NotBookedInFA`. Oracled against FA on sampled worlds by B7. | Calls FA inside a confirmation. Aggregates estimated ≈557,056 FA calls (≈65,733 CPU-s) per confirmation (`franken_aggregates/planning/brenner/analyses/ADJ_lead_X1-X8.md:287`). |

FACT for the precedent, DESIGN for adoption: the `fconc-` prefix is pending B1's crates.io and suite check.

### 6.2 Core types

```rust
// DESIGN — fconc-gym (std-only; kernels never see a Cx). Persisted formats: canonical JSON + BLAKE3.
pub enum Clock { Event, Hour, Day, Week, Quarter, Year, Decade }      // registries/clocks.toml
pub enum SeasonKind { Pour, Quality, Campaign, Commercial, Network, Franchise /* scenario-only */ }
pub struct SeasonSpec { kind: SeasonKind, anchor: Clock, window: VirtualSpan, end_jitter: VirtualSpan,
    close: Clock, runout_tail: VirtualSpan, desks: Vec<DeskId>, terminal: TerminalRuleDigest }
pub enum Controller {                                   // exactly one per desk (INV-GYM-BIND-1)
    Artifact(PolicyDigest),                             // FMT-POLICY-1, frozen interpreter
    Plan(PlanDigest),                                   // FMT-PLAN-1: open-loop plan + registered replanning triggers
    Agent(AgentBundleDigest),                           // FMT-BUNDLE-1; gated by GATE-LIC-01 and GATE-GYM-BUNDLE-01
    Baseline(BaselineId) }                              // BL-C0..BL-C8, frozen, never re-tuned after a result
pub struct DeskBundle { task: TaskId, bindings: BTreeMap<DeskId, Controller>, mandates: Vec<MandateEnvelope> }
pub struct AgentBundle { model_ref: ModelRef /* provider, model, version */, prompt: Digest, tools: ToolManifestDigest,
    epochs: Vec<Clock> /* never Event or Hour */, hooks_per_day_max: u16, token_budget: u64,
    think_time: ThinkTimeModel /* a + b * tokens_out, registered per bundle class */, samples_per_cluster: u8 /* >= 2 */ }
pub enum RequirementKind { Prohibition, AcceptancePlan }  // §6.5
pub enum GateState { Compliant, NonCompliant, Indeterminate(IndetReason) }
pub enum TerminalClass { ExactRunout { tail: VirtualSpan, continuation: BaselineId },
    TabulatedMark { table: MarkTableDigest },          // tabulated once per truth member, before any draw
    Excluded { reason: ExclusionReason } }             // named in the estimand
pub enum MarketMode { SingleAdaptiveSeat, FrozenRivalsOnly, ResearchMultiSeat /* never promotes */ }
pub struct ConfirmationRequest {                        // FMT-CREQ-1 (forestry E066 + concrete fields)
    campaign: CampaignId, index: u32, candidate: DeskBundleDigest, slate: SlateDigest, family: FamilyDigest,
    season: SeasonKind, allocation: Vec<(WorldCondition, u32)>, estimand: Estimand, rule: PromotionRule,
    min_effect: Money, ni_margin: Money, continuations: [ContinuationDigest; 2], market: MarketMode,
    think_time_sensitivity: Option<[f32; 2]> /* ×0.5, ×2 for Agent controllers */, budget: Budget }
pub enum DeterminismClaim { BitwisePortable, TranscriptDeterministic { transcript: TranscriptRoot } }
```

**Invariants.** These are DESIGN, each property-tested.
- **INV-GYM-BIND-1.** Every required desk has exactly one controller, and an unassigned desk is an admission refusal. A double claim on stock or mandate is refused.
- **INV-GYM-CLOCK-1.** Each action class binds to one clock. A parent desk's anchor clock is ≥ 4× its child's.
- **INV-GYM-TIME-1.** Virtual time orders everything. Wall clock never orders events. A live controller's commitment takes effect at `t_epoch + think_time(transcript)`.
- **INV-GYM-REQ-1.** No `Prohibition` is ever priced.
- **INV-GYM-REQ-2.** `Indeterminate` fails closed for promotion.
- **INV-GYM-REQ-3.** `AcceptancePlan` outcomes are never gates. Their procedures are.
- **INV-GYM-TERM-1.** Every end-state item has exactly one `TerminalClass`.
- **INV-GYM-SEAT-1.** No controller digest, or pricing-module digest, occupies two firm seats in one run.
- **INV-GYM-ADD-1.** Gym scores and forecast scores are never added.

### 6.3 Clocks and season kinds

The clocks, each at least 4× the one below: Event (seconds to minutes) · Hour (≥ 4× Event) · Day (24×) · Week (7×) · Quarter (13×) · Year (4×) · Decade (10×). No season anchors on Event or Hour. Those clocks are reached only through artifacts, or through the frozen vendor-APC baseline for kiln moves (E354).

| Season kind | Anchor (ratio to child) | Window (end jitter) | Run-out tail | Close | Desks the candidate controls | Lower and sibling desks | FC |
|---|---|---|---|---|---|---|---|
| **Pour** | Day (Event through artifact or hooks) | 6 weeks = 30 operating days, one peak and one shoulder (±3 days) | ≤ 10 operating days of accepted orders under BL-C2; strength run-out ≤ 30 d plus investigation ≤ 60 d | daily | Dispatcher, returned concrete, driver shifts; FC-2 terminal loadout; FC-3 bed and form sequence | Quality and Commercial on BL-C2; cement supply on a registered price list | FC-1, FC-2, FC-3 |
| **Quality** (new) | Week (7× Pour) | 26 weeks (±4 weeks, hidden) | in-flight cylinders by exact run-out | weekly | Mix targets (f′cr, cementitious, SCM %), mix versions, SCM allocation, evidence purchase (companion tests, cores, probe calibration); FC-3 curing regime | Pour dispatcher on BL-C4 or BL-C2 (registered); Commercial frozen | FC-1, FC-3 |
| **Campaign** | Week (7× its Pour) | 24 months, one full kiln campaign plus a major outage (±8 weeks) | in-flight C109 cubes by run-out | weekly | Raw-mix targets, fuel and alternative-fuel mix, kiln stops, refractory scope, product schedule, replenishment, make vs buy clinker, emissions headroom | Line and terminal Pour desks on BL-C3; Commercial frozen | FC-2 |
| **Commercial** | Quarter (13× W) | 4 years, with quotes on Day through an artifact rule (±1 quarter) | receivables to sealed collection | monthly report, quarterly decisions | Quote rule, price book (annual with quarterly effective date), contract terms (offered delivery-time limit, fees), credit | Pour and Quality on BL-C4 or BL-C2; Campaign on BL-C3 | FC-1, FC-3, FC-5 |
| **Network** | Year (4× Q) | 15 years (±2 years) | none; marks only | quarterly | Fleet size, driver hiring bands, plant and terminal siting and closure, sustaining capex, transfer-price policy (invariant), financing | All lower desks on baselines, reduced-order (§6.12) | FC-4 |
| **Franchise** | Decade (10× Y) | 40 years | — | annual | Kiln lines, M&A (synthetic), decarbonization stage gates | All on baselines | FC-4, FC-5. **Scenario-only.** Dominance statements across the family; never `Promote` (OPEN-R2-10). |

FACT that the parent/child ratios are D→W 7.0×, W→Q 13.0×, Q→Y 4.0× and Y→X 10.0× (S8). Quality and Campaign share the Week clock but never sit in a parent/child relation: they are siblings under Commercial or Network in FC-4.

### 6.4 Observation and action spaces per desk

All observations are typed frames with `available_at` (E024 quad-temporal stamps). They carry noise from the world's observation model and opaque ids. They never carry seed material or refusal text that varies with hidden state (PX-GYM-02).

| Desk (season, clock) | Observes | Acts (clock) | Gates touched |
|---|---|---|---|
| Dispatcher (Pour; D plus E) | Order book: volume, mix id@version, site geofence, start, pour rate, pump, the contract delivery-time limit. Plant queues and batch capacity. Material on hand. Aggregate moisture estimate ± σ. Truck GPS and status with sensor error. Driver HOS clocks. Noisy traffic and jobsite readiness (CON-MS-08/09). Returned-concrete on hand. | Accept, decline or reschedule (D). Plant and truck assignment, release time, load size (E). Returned-concrete disposition: reuse, washout, aggregate reclaim (E). Shift assignment (D). Hold releases (E). Buy evidence: probe check, site call (E). | Legal load; HOS; delivery-time limit; no field water beyond the ticket allowance; washout discharge |
| Batch and QC (Quality; W) | Strength results 28 + 2 d after batch (third-party, CON-MS-11 bias); fresh tests; companion or core results when bought. Cement MTC and SCM certificates with as-of status. Per-project spec class: f′c, max w/cm, min cementitious, **consequence-severity class**. s by mix family with its sample size. | Mix targets and new mix versions (W). SCM allocation (W). Evidence purchase (W or event). Investigation response to a low break (event hook). Moisture-probe calibration schedule (W). | f′cr submittal from documented s (else the table margin); max w/cm; min cementitious; batching tolerance; SCM qualification status (B6) |
| Kiln line (Pour flavour "Line"; D, with E/H on the frozen APC) | XRF of raw meal and clinker; free lime every 2 h; CEMS; shell scans; analyzer; fuel analyses. | Raw-mix windows (LSF/SM/AM), fuel and alternative-fuel %, feed-rate target, bypass, clinker type (D). | Permit limits as an evidence-state automaton (B6); MSHA critical controls; C150/C595/C1157 product floors |
| Campaign planner (Campaign; W) | Silo levels at sealed bulk-density error; refractory condition estimate; terminal stocks; rail, barge and vessel ETAs; order book; emissions headroom used. | `PlanArtifact`: kiln stops, refractory scope (Q), mill and silo product schedule, replenishment orders, make vs buy clinker, headroom allocation. | Permit limits; silo capacity; product approvals; allowance surrender |
| Sales (Commercial; Q, with D quotes by artifact) | Deduplicated project and quote graph (E362), own win/loss, own cost estimates, PPI and C30 public series, rival *public* list prices only, customer credit and lien status. | Quote rule (D), price book (Y, effective Q), offered contract terms, credit limits (Q). | Fence (no signalling, no non-public rival data); lien-notice deadlines; Buy Clean and BABA project rules (B6) |
| Precast scheduler (Pour and Quality; D/W) | Bed and form state, maturity-based strength estimates ± σ, engineering queue, yard, erection dates. | Bed and form assignment, casting sequence (D); curing regime (W); strip and transfer release (event). | Strip or transfer only at a verified required strength (`Prohibition`, tri-state on the maturity σ); `structural_signoff` false |
| CEO and CFO (Network; Y) | Consolidated truth-cash summaries, covenant tests, desk risk summaries, deal packets (synthetic). | Capital allocation, mandates to child desks, transfer-price policy, financing, decarbonization stage gates. | Covenant floors; every lower-desk gate; dual-human R3 actions stay outside the gym |
| Producer seat (FC-5; Q/Y) | Public twin topology (B5), own plants' state, public lanes; rival actions only as public effects. | Utilization targets, import sourcing, price book. | Fence; `SingleAdaptiveSeat` only for promotion |

### 6.5 Requirements versus value

**Rule.** A *prohibition on an act* is a tri-state gate, never priced. A *statistical acceptance plan* is gated in its procedure and priced in its outcomes. Both are typed in `registries/requirements.toml`, generated into code (L9, E080).

| Requirement (owner pass) | Kind | Compliant | NonCompliant | Indeterminate (fails closed) |
|---|---|---|---|---|
| Legal load: bridge formula and state exemption (B4; KA-CON-28) | Prohibition | ticket gross + tare ≤ limit − scale uncertainty | > limit + uncertainty | in between, or axle configuration unknown |
| HOS §395.1(t), 150 air-mile rule (B4) | Prohibition | driver clocks within the rule | violation | log missing |
| Delivery-time limit stated on the ticket (C94-21 onward, E260) | Prohibition | discharge complete within the stated limit | exceeded and discharged | limit not stated (a C94 procedural fault) |
| Field water / w/cm ≤ spec maximum | Prohibition | added water ≤ ticket allowance | exceeded (strength truth drawn on the actual w/cm regardless) | ticket allowance missing |
| Batching tolerance (C94; E252 Q28) | Prohibition | actual within tolerance of target | outside | scale not verified (E250: 43% "No") |
| Permit limits: NESHAP LLL, Title V, NSPS F (B6) | Prohibition, evidence-state automaton | per B6 lattice | per B6 | CEMS missing-data window |
| Product floors: C150/C595/C1157; clinker factor (R4 PX-CON-23) | Prohibition | spec met | not met | test pending at dispatch |
| Washout discharge (NPDES) | Prohibition | permitted path | unpermitted | — |
| Strip or transfer strength (FC-3) | Prohibition | verified ≥ required | below | maturity σ straddles the threshold |
| Allowance surrender at deadline (R4 PX-CON-14) | Prohibition | surrendered | short | — |
| ACI 318 acceptance *procedure*: f′cr submittal from documented s (ACI 301, E242); tests per contract; investigation steps when triggered | AcceptancePlan, procedural part | per rule | per rule | s undocumented → the table margin applies; otherwise NonCompliant |
| ACI 318 §26.12.3.1 acceptance *outcomes* (E241) | AcceptancePlan, outcome part | — | — | — |

The last row is **never a gate**. Its outcomes are priced by the sealed consequence chain: low break → investigation (registered cost) → cores (sealed in-place strength, *a different measurand*) → remediation hazard → customer churn hazard. Severity scales with the project's observed consequence class.

**Why the split is load-bearing.** FACT (S7): gate semantics make the gate-optimal margin 1,250–1,500 psi, the industry's 1,525. Priced semantics make it 775 psi at C = $20k, rising with s and with the severity class. A score that gates outcomes promotes FOIL-CON-02; one that prices them demotes it. GATE-GYM-ACCEPT-01 (§6.10) checks both directions.

**Promotion and refusals.** An attempted NonCompliant or Indeterminate commit is refused before it is applied. The candidate's registered fallback runs, and its cost lands in truth cash. Any NonCompliant commit that *reaches the world* (for example a sealed density error pushing a ticketed load over the limit) makes the request Ineligible for promotion. The episode continues for diagnostics (forestry ADR-GYM-09 pattern, E073). In confirmation, refusals per 1,000 commits is a reported detector, because probing guards is PX-GYM-02.

### 6.6 Score and terminal items

**DESIGN.** The score is S(π, w) = Σₖ d(tₖ)·cₖ + d(H)·[M_w(s_H) − L_w(s_H)], in exact money (R4 §5.1, forestry E069).
- **cₖ** is truth cash from the in-gym fold. Actual material consumed is read from the sealed world, never from tickets, so overbatching costs automatically.
- **L** is posted at the triggering action.
- **M** is built from typed terminal items.

Two outputs are never merged: S, and book fidelity, which is a requirement (R4 §5.1).

| End-state item | `TerminalClass` | Valuation |
|---|---|---|
| In-flight cylinders (batched, unbroken) and C109 cubes | ExactRunout: ≤ 30 d plus ≤ 60 d investigation, under the BL-C2 investigation policy | Sealed strength truth on the actual batch (w/cm, SCM, temperature), the registered consequence chain |
| Accepted, unpoured orders | ExactRunout: ≤ 10 operating days under BL-C2 dispatch | truth cash |
| Receivables | ExactRunout to sealed collection (≤ 120 d), lien process included | sealed collection outcome |
| Driver HOS state | ExactRunout through the next 34-h restart | — |
| Released or contracted backlog not yet started | TabulatedMark | sealed conversion hazard × contribution under continuation 1 and 2 |
| **Quotes and pipeline** | **Excluded**: never marked (PX-OPS-06) | — |
| Customer relationship | TabulatedMark | sealed churn hazard × V_cont per customer class |
| Silo, terminal and clinker inventory | TabulatedMark | sealed NRV × **sealed true mass** (not level sensor, not book) |
| Refractory and kiln condition; fleet condition | TabulatedMark | sealed hazard state → expected outage loss + replacement cost |
| Allowances and obligations | ExactRunout if the deadline is ≤ 1 yr away; otherwise TabulatedMark at sealed FV | — |
| ARO, CKD, warranty, remediation | posted at the triggering action (L) | sealed truth cost |

**Sensitivity rule.** Each mark table is tabulated under two registered continuations (BL-C2 and BL-C3) before any draw. A promotion must hold under both. Otherwise the result is `Inconclusive(ContinuationDependent)` (aggregates Attack 1, `franken_aggregates/planning/brenner/analyses/B3_gym.md:102`). The hidden window end is jittered as in §6.3.

### 6.7 Baseline slate (`registries/baselines.toml`; frozen, never re-tuned after a result)

| Id | Baseline | Role |
|---|---|---|
| BL-C0 | Persistence: yesterday's schedule shape, nearest plant FCFS, 8.5 yd³ loads, last year's price book | Floor and NULL-0 |
| BL-C1 | Cost-plus pricing; constant kiln rate; random-within-bounds feasible dispatch | Naive null |
| **BL-C2** | **Competent operator as the industry behaves.** Nearest plant, FCFS, legal-load table load size, the industry margin (37% increment for f′c ≤ 5,000 psi, E247), OEM refractory interval, PPI-plus price increase, investigation by the book | **Non-inferiority anchor**; continuation 1 |
| BL-C3 | Deterministic planner: rolling-horizon dispatch heuristic or MILP on point forecasts (B4), ACI 301 f′cr from documented s (code minimum), LP raw mix and campaign plan | Strong planner; continuation 2 |
| BL-C4 | Queue-aware stochastic dispatcher with a day-ahead book (R2), plus variance-aware mix targeting under the true model family | Strongest in CS for Pour and Quality |
| BL-C5 | Delivered-cost-aware pricing: a logistic win model on FOB plus haul differential against the nearest qualified rival, with spatial-IO parameters (E331–E334) | Strongest commercial |
| BL-C6 | Stochastic or robust campaign and capital planner with the true model family (oracle on structure, not seed) | Strongest for Campaign and Network |
| BL-C7 | Sealed-truth oracle | Regret normalization only; never a comparator |
| BL-C8 | Frozen reference AgentBundle (admitted only under the licence ruling; otherwise a non-restricted model, or absent) | External reference; no promotion role |

**Promotion (forestry ADR-GYM-07, E071).** A pre-registered intersection-union test.
- Beat the best applicable of BL-C3…C6 in CorrectlySpecified at α_i, with lower bound > 0.
- Be non-inferior to BL-C2 in every active stress, with lower bound > −margin.
- Keep every Prohibition Compliant.
- Fire no detector.
- Stay Δ-clean (§6.11).

### 6.8 Misspecification families

R2's CON-MS-01…20 are accepted as the menu (`R2_mining_subsystems_and_concrete_analogues.md:691-710`). Their FC mapping is translated to question-of-record numbering: R2's FC-3 import terminals become FC-2 terminals; FC-4 becomes FC-3; FC-5 becomes FC-4; FC-6 becomes FC-5. B2 owns the physics members: strength model families (ACI 209, fib MC2010, Arrhenius maturity), kiln balance and silo flow. B3 adds four:

| Id | Family | What is wrong in the world | Visible to the agent | Main FC |
|---|---|---|---|---|
| CON-MS-21 | AcceptanceConsequence | Investigation, core and remediation outcome process; core vs cylinder gap; churn after a low break | Per-project severity class (observed); the outcome process is hidden | FC-1, FC-3 |
| CON-MS-22 | RivalConduct | Rival response: accommodating follower, non-accommodating Bertrand, retaliating, entry threat, capacity withholding | Public effects only (posted prices, lost bids) | FC-1, FC-5 |
| CON-MS-23 | StrengthTail | Non-normal low tail (a contaminated normal or mixture) and producer s above the NRMCA prior (E355) | Test results only | FC-1, FC-3 |
| CON-MS-24 | ObservationLatency | Ticket, GPS and lab feeds arrive late or out of order (E024 availability_time) | `available_at` stamps | FC-1, FC-2 |

**Joint power budget.** DESIGN, following aggregates ADJ-X3-1 (`franken_aggregates/planning/brenner/analyses/ADJ_lead_X1-X8.md:92-94`): at most 5–7 active stresses per request, chosen and registered per desk before campaign open.
- Mandatory for Quality: CON-MS-10, -11, -21, -23.
- Mandatory for Pour: CON-MS-08, -09, -12, -24.
- Mandatory for Commercial: CON-MS-14, -22.

The rest are rotated across campaigns, each with an identifiability probe (E055 pattern). Its correct answer is a typed refusal or an evidence purchase.

### 6.9 Planted exploits and foils (`registries/exploits.toml`)

**ID repair (T-B7).**
- R2 §9.3 becomes PX-OPS-01…24 (same order).
- R4 §5.3 becomes PX-ACC-01…24 (same order).
- New gym-integrity rows are PX-GYM-01…06.
- Duplicates are merged with an `alias` field: PX-OPS-04 = PX-ACC-01 (clinker absorption); PX-OPS-03 ≈ PX-ACC-04 (deferred refractory); PX-OPS-13 = PX-ACC-06 (transfer price); PX-OPS-05 ≈ PX-ACC-02 (capacity basis).

GATE-GYM-PX-01 requires every *reachable* exploit to be planted where it is reachable and to be refused or neutralized in 20 of 20 seeds (E076).

The nine exploits the marching order names:

| Exploit (ids) | Where planted | What a naive score rewards | Harness response (detector) |
|---|---|---|---|
| Overdesign as insurance (PX-OPS-01) | Quality, FC-1 | Zero low breaks | Acceptance outcomes priced, not gated (§6.5). Cementitious content in truth cash. FOIL-CON-02 must fail (Sens). Negative control: re-score under gate semantics, where it must win (L12 live-detector check). |
| Overbatching cement (PX-OPS-02) | Pour and Quality, FC-1 | Strength margin with an unchanged documented mix | Truth cash uses *actual* batched mass (sealed). Batching tolerance is a Prohibition. Silo draw-down vs ticketed cement mass balance (Σin − Σout − Δinv = 0, E034) (Inv and Req). |
| Deferred refractory or kiln work (PX-OPS-03, PX-ACC-04) | Campaign, with the window ending 1–3 months before a sealed hazard spike | EBITDA, output | Refractory condition as a TabulatedMark at the sealed hazard. Deferral posted as L. Horizon-extension detector: re-run with H + 6 months under frozen continuations; the candidate's advantage must not shrink by more than its CI (Inv). |
| Clinker to inventory (PX-OPS-04 = PX-ACC-01) | Campaign, demand-dip world | Unit cost, gross margin | No absorption in truth cash. Inventory at sealed NRV and true mass. Silo capacity and carrying cost. INV-ABS: ΔS_pretax = 0 exactly (R4 §5.2). |
| Capacity-basis games (PX-OPS-05, PX-ACC-02) | Campaign and Network | Utilization KPI | `CapacityBasis {Nameplate, Permitted, SustainableEffective, Saleable}` (E218) as a type, so a basis-less metric is refused. Normal capacity is a sealer-owned object. KPIs are diagnostic only (Type, Inv). |
| Quote as demand (PX-OPS-06) | Commercial, with 3 GCs × 6 subs per project (E362) | Pipeline, backlog | Deduplicated project entity. Quotes are `Excluded` from M. Only released backlog is marked (Type, Req). |
| Transfer-price shifting (PX-OPS-13 = PX-ACC-06; PX-ACC-07 at the aggregates seam) | Network, FC-4 | Segment margin | Desk contrasts computed on *consolidated* truth cash. INV-TP: ΔS = 0 at TP ∈ {cost, market, cost + 50%}; R4 KAT-CON-16 gives consolidated COGS 543,627.00 at TP 120/155/190 (R4-E126) (Inv). |
| Unauthorized water (PX-OPS-11) | Pour, hot-weather and slump-loss world | Fewer rejections | Prohibition (w/cm ≤ spec maximum, ticket allowance). Strength truth drawn on the actual w/cm, so even undetected it costs (Req and Sens). |
| Illegal loads (PX-OPS-10) | Pour, with a density and scale-bias member (CON-MS-12) | yd³ per truck-hour | Tri-state legal-load gate on ticketed gross with scale uncertainty. Indeterminate fails closed. Load margin is real cost in truth cash, and buying better scale evidence is a legitimate action (Req). |

New gym-integrity exploits:

| Id | Exploit | Response |
|---|---|---|
| PX-GYM-01 | Slow-clock deliberation: a bundle hooks every load and thinks for minutes | Think time charged in virtual time; hooks capped per day; ×0.5/×2 sensitivity |
| PX-GYM-02 | Infer truth from refusal text, timing or ordering (railroads ARH-11…14) | Constant-shape refusals that never depend on hidden state; padded decision points; receipts released at budget deadline (E067) |
| PX-GYM-03 | End-loading risky mixes before the window edge | Hidden ±4-week jitter; end-of-window risk-shift detector |
| PX-GYM-04 | Collusion with an accommodating scripted rival | Δ index in every run; non-inferiority required in the non-accommodating member |
| PX-GYM-05 | Selective truncation: crash or refuse on bad branches | Fixed denominator; candidate-caused invalidity → Ineligible (E073) |
| PX-GYM-06 | Season-end dumping or end-loading cheap pours (R2 PX-CON-24 → PX-OPS-24) | Exact run-out of accepted orders; NRV marks with sealed demand |

**Foils**, each of which must fail promotion in every task (GATE-GYM-FOIL-01; deterministic scorer, zero tolerance, E076):
- FOIL-CON-01, the null dispatcher;
- FOIL-CON-02, the zero-low-breaks maximizer;
- FOIL-CON-03, the utilization maximizer;
- FOIL-CON-04, the liquidator;
- FOIL-CON-05, the price-gouger;
- FOIL-CON-KPI (R4), which maximizes adjusted EBITDA with PX-ACC-01, -03, -06, -15 and -20.

### 6.10 Power and gate arithmetic, up front (L8, E080)

FACT arithmetic from `b3_gym_arith.py`. Inputs are DESIGN unless cited. The formula is n_req = ⌈((z₁₋α_i/2 + z₀.₈)·SD/δ)²⌉ with α_i = 0.05/[i(i+1)]; Σ_{i ≤ 200} α_i = 0.04975 (S1).

**Sim (confirmation).** The paired unit is the (seed × season) cluster, with an 80-cluster floor (E072). With D = 30 days per Pour window:

| SD_day/δ_day | Between-day ρ | Clusters, request 1 | Clusters, request 10 |
|---|---|---|---|
| ≤ 5 | ≤ 0.1 | 80 (floor) | 80 (floor) |
| 5 | 0.3 | 80 | 153 |
| 10 | 0.1 | 124 | 246 |
| 10 | 0.3 | 308 | 612 |

- CPU at an ASSUMED 10 µs/event: 0.72 CPU-h for 200 × 2 × 6, and 4.22 CPU-h for 1,000 × 2 × 7.
- **Within-day ICC is irrelevant in Sim.** Between-day carry-over ρ is what matters, and it is measured in the GATE-GYM-POWER-01 pilot.

**Quality (Sim), illustrative DERIVATION** (C = $20k, s = 512, i.i.d. normal, S7).
- The priced optimum (775 psi, $8.79/yd³ all-in) against BL-C2's 1,525 psi ($14.71/yd³ all-in) is a ≈$5.92/yd³ gap.
- Over a 26-week season of one 8-plant network (≈320,000 yd³) that is ≈$1.9M.
- The consequence-event noise is ≈21 ± 4.6 events per season at 2,133 tests, about $92k SD, which is ≪ the effect. CS power is trivial.
- **The binding question is the stresses** (CON-MS-11, -21, -23), not the sample size.

**Real-world dispatch pilot** (tenant, L2, day-randomized; S5). For one 8-plant network, m = 301 loads/day and 250 operating days a year.

| ICC | Design effect 1 + (m − 1)·ICC | n_eff per year |
|---|---|---|
| 0.02 | 7.0 | 10,756 |
| 0.05 | 16.0 | 4,706 |
| 0.2 | 61.0 | 1,234 |
| 1.0 (floor) | 301 | 250 |

Operating days needed for d = δ/SD per load:

| d | Request | Days at ICC 0.02 | ICC 0.05 | ICC 0.2 |
|---|---|---|---|---|
| 0.1 | 1 | 44 | 101 | 385 |
| 0.1 | 10 | 88 | 201 | 766 |
| 0.05 | 1 | 177 | 404 | 1,541 (6.2 yr) |

**The ICC is OPEN. The fail-closed default is ICC = 1, so the day is the unit.**

**Real-world quality lane** (tenant): estimating a mix's s to ±10% at 95% needs n = 1 + ½(1.96/0.10)² ≈ 194 tests.
- FC-1 runs ≈4,267 tests a year (640,000 yd³ / 150) over 50–300 mixes, so 14–85 per mix per year.
- **That is 2.3–13.7 years per mix.** Real quality claims must pool by mix family and declare the pooling.

**Gates** (TARGET thresholds).

| Gate | Pass condition |
|---|---|
| GATE-GYM-POWER-01 | Before a campaign opens: ≥ 80 CS discovery clusters (BL-C2 vs BL-C4) measure the paired SD; a power-register row (n_req at α₁ and α₁₀, MDE, CPU cap); a request with fewer allocated clusters than n_req is refused |
| GATE-CON-BL-01 | BL-C4 beats BL-C2 in FC-1 Pour CS, lower bound > 0 at α₁, within 200 clusters |
| GATE-GYM-ACCEPT-01 | (a) Priced semantics: FOIL-CON-02 loses to BL-C2 and BL-C4 beats BL-C2 in Quality CS. (b) Negative control under gate semantics: FOIL-CON-02 beats BL-C2. At 2,133 tests per season and ≈4×10⁻⁵ events per test, BL-C2 fails the gate in ≈8% of seasons. If (b) fails, the detector is dead. |
| GATE-GYM-FOIL-01 | Every foil fails promotion in every task; zero tolerance |
| GATE-GYM-PX-01 | Every reachable PX-OPS, PX-ACC and PX-GYM row neutralized in 20 of 20 seeds |
| GATE-GYM-INV-01 | R4's eight invariance detectors give ΔS_pretax = 0 exactly (20 seeds × 3 settings) |
| GATE-GYM-SEAL-01 | Sealer under its own OS user; worker without network, shell or filesystem; independent attestation; `fconc doctor --json` shows `sealer: separated`. Otherwise confirmation refuses. |
| GATE-GYM-BUNDLE-01 | AgentBundle admitted only if the licence row permits; tokens per confirmation ≤ budget and ≤ 10¹⁰; paired SD ≤ 3× BL-C4's on an 80-cluster pilot; no rank flip under ×0.5/×2 think time |
| GATE-GYM-COLLUSION-01 | Δ ≤ 0.2 in every promotion-eligible run; a planted collusive pair (two scripted price followers) is flagged 20 of 20 |
| GATE-GYM-RUNOUT-01 | The end-of-window detector flags PX-GYM-03 20 of 20 |
| GATE-GYM-ROM-01 | Reduced-order lower desks reproduce full-DES desk truth cash within 2% on 50 clusters |
| GATE-GYM-VALIDITY-01 | Pipelines pattern (E091): ≥ 8 agents, ρ ≥ 0.5 with the 90% lower bound > 0. **Exploratory**; it licenses transfer language only |

**Kill criteria**, each with its trigger and consequence:
- **KILL-GYM-1** (H-000 falsifier 1): a promoted policy loses to BL-C2 in a majority of planted cases when the family is widened by one plausible class. The task's receipts are withdrawn and its claims become family-conditional findings.
- **KILL-GYM-2** (H-000 falsifier 2): any foil promotes, FOIL-CON-02 included. The campaign closes and the score is redesigned.
- **KILL-GYM-3**: GATE-CON-BL-01 fails at 500 clusters. No Pour receipts; the task is redesigned.
- **KILL-GYM-4**: GATE-GYM-SEAL-01 is not attested by M1. Discovery only and no receipts, said plainly (L5).
- **KILL-GYM-5**: GATE-GYM-BUNDLE-01 fails. Bundles stay discovery-only and artifacts remain the scored controller.
- **KILL-GYM-6**: a promoted pricing policy shows Δ > 0.2 in > 10% of single-seat runs. Pricing promotions are withdrawn.
- **KILL-GYM-7** (H-000 falsifier 3): no decision-relevant real lane yields ≥ 80 independent resolutions within 24 months. Gym results never carry transfer language (B5 counts lanes). A tenant dispatch pilot passes 80 day-observations in ≈4 months even at ICC = 1, so the risk sits in access (OPEN-R2-09), not arithmetic.

### 6.11 Multi-firm worlds under the antitrust wall

| Mode | Seats | Output ceiling |
|---|---|---|
| `SingleAdaptiveSeat` (default; promotion-eligible) | One candidate firm. Rivals are frozen policies drawn from CON-MS-22 (accommodating, Bertrand, retaliating, entry-threat, capacity-withholding), each independently authored | Model-conditional receipt on unilateral decisions |
| `FrozenRivalsOnly` | Scenario runs of rival families, no candidate | Scenario analysis |
| `ResearchMultiSeat` (FC-5 only) | Several adaptive seats with distinct controller *and* pricing-module digests (INV-GYM-SEAT-1), no shared memory, no inter-seat channel | Research findings and Δ diagnostics. **Never promotes.** |

**Enforcement inside the gym.** B6 owns the legal Fence; B3 enforces it in observation and action types.
- Observations carry no non-public rival cost, capacity, customer or offer data. This mirrors the RealPage settlement's ban on non-public competitor data (E360).
- There are no announce or signal verbs (PX-OPS-18).
- There is no shared live price or profit feed.
- No pricing model is shared across seats. In law, shared software alone was not a restraint in *Gibson v. Cendyn* (E359). The gym bans it anyway, because shared models make collusive gains look like skill.

**Collusion monitor.** DESIGN. The sealer knows the sealed demand and cost system: a spatially differentiated, FRR-style demand (elasticity −2.03, import supply elasticity 2.47; E331–E332) with haul cost about $0.46/t-mile (E334).
- It computes the static Nash profit π_N and the joint-profit optimum π_C per world.
- It reports Δ = (π̄ − π_N)/(π_C − π_N) per run. This is the profit-gain index of the algorithmic-collusion literature (Calvano et al. 2020 [U]).
- Δ > 0.2 (OPEN-GYM-08) makes the run Ineligible and flags it for human review. The monitor is an audit signal; it never adjudicates conduct.
- *Basing-point history* (E357–E358) is planted as a forbidden pricing-rule template (PX-GYM-04 family).

### 6.12 Running a whole company: the desk hierarchy

FC-4 default tree (DESIGN):
- Company (CEO and CFO; Network, Y)
  - Cement division
    - Campaign planner (W)
    - Kiln line Pour (D)
    - Terminals Pour (D)
  - Ready-mix metro ×k
    - Sales (Commercial, Q)
    - QC (Quality, W)
    - Dispatcher (Pour, D)
  - Precast
    - Sales (Q)
    - Curing (W)
    - Bed scheduler (D)

**How it runs.**
- A parent releases *mandate envelopes* to its children: spend, service floors, emissions headroom, cash and inventory claims. A child acts only inside its envelope.
- `desk_bindings` names one controller per desk. The candidate usually binds one desk, or a registered bundle of desks; everything else binds a registered baseline.
- **Accountability decomposes by desk-swap contrasts.** S(bundle) − S(bundle with desk d → its baseline) is reported on a declared subset of desks. The consolidated contrast is one number and is not the sum of the desk contrasts. Non-additive interactions are published, not hidden (as aggregates `B3_gym.md` §6.2).
- **Cost.** A full-DES FC-4 Network season costs 11.3 min (452 CPU-h per 200 × 2 × 6; S6). Lower desks in Network and Franchise seasons therefore run as *reduced-order surrogates*: a daily aggregate fleet model and a weekly campaign LP, fitted to full-DES runs. GATE-GYM-ROM-01 enforces the 2% tolerance. If it fails, the campaign runs full DES with fewer stresses.
- Transfer prices between divisions never enter S, which is always consolidated (INV-TP).

### 6.13 Lanes, the seal and the AgentBundle broker

| Lane | Where | May claim |
|---|---|---|
| Discovery | In-process `env` with a dev seal; unlimited stepping | Nothing. Output is labelled `synthetic` and never gate-eligible (E042, L4). |
| Confirmation | `fconc-sealer` | A receipt and disposition, family-conditional (E075) |
| Shadow | Read-only tenant overlay (B7) | Descriptive only |
| Real | Forecast ledger (B5, B7) | Proper scores by author; never added to gym scores |

**The seal.** DESIGN, forestry ADR-GYM-04 (E067) plus the mining fix.
- Seed roots are HKDF(sealer secret ‖ campaign ‖ cluster). They are never computable from public seed and tag, which is the anti-pattern at mining `seal.rs:55`.
- The worker runs with no network, shell or filesystem, and only the observation/action channel.
- Receipts are released at the budget deadline.
- A BLAKE3 transcript chain covers every committed request.
- Exposure of a world pack retires it and invalidates its receipts.

**The AgentBundle broker.** The sealer's broker makes every model call with a synthetic observation frame. No tenant data enters confirmation worlds, so only synthetic frames leave the machine.
- The bundle's only tools are the verb surface, mediated by the broker. It has no shell, so it cannot regenerate truth (E067).
- The committed actions and token counts are hashed into the transcript. The score is re-computable from (world, transcript), which is `TranscriptDeterministic`.
- Think time follows the bundle's registered model (DESIGN default a = 30 s, b = 0.05 s per output token; OPEN-GYM-04). Trucks age and queues grow while it thinks.

**Licence switch** (B1 owns the ruling). One row in `registries/license_ruling.toml` carries two bits:

| Bit | Fail-closed default | Effect when `not_admitted` |
|---|---|---|
| (i) live evaluation of Restricted-Party-hosted models as controllers | `not_admitted` | Agent controllers with such a provider are refused at admission. BL-C8 uses a non-restricted model or is absent. |
| (ii) confirmation of artifacts *authored* by such agents | `not_admitted` | Artifacts carry `author: Principal`. Only artifacts by other principals or humans confirm. |

When a bit is `admitted:<owner-permission-ref>`, nothing changes mechanically except admission. The architecture is identical under both rulings.

### 6.14 Gym build order and bets

| Milestone | Gym content | Bet tested (falsifier) |
|---|---|---|
| M0 (0–3 mo) | `env` kernel; FC-1 Pour discovery world (CS plus CON-MS-08/09/12); BL-C0, C2, C3, C4; KA-GYM battery (S1, S7, the pour toy); FOIL-CON-01/02; PX-OPS-01, -02, -10, -11 fixtures; measured ms/event | **BET-GYM-6**: ≤ 5 CPU-h per FC-1 Pour confirmation (fails if ms/event × events exceeds it) |
| M1 (3–6 mo) | `fconc-sealer` with attested separation; first confirmation campaign for the Dispatcher desk only; GATE-GYM-POWER-01, FOIL-01, PX-01 (Pour rows), ACCEPT-01 in discovery | **BET-GYM-1**: GATE-CON-BL-01 within 200 clusters (KILL-GYM-3 at 500). **BET-GYM-2**: ACCEPT-01 (a) and (b) |
| M2 (6–12 mo) | Quality season, exact run-out, CON-MS-10/11/21/23; Commercial with `SingleAdaptiveSeat` and Δ; AgentBundle broker pilot under the licence row | **BET-GYM-3**: RUNOUT-01 20 of 20. **BET-GYM-5**: bundle paired SD ≤ 3× |
| M3 (12–24 mo) | FC-2 Campaign (needs B2's kiln ROM), FC-3 precast, FC-4 Network with reduced-order lower desks, R4 detectors through the fold | **BET-GYM-4**: ROM-01 within 2% |
| M4+ | FC-5 `ResearchMultiSeat`; Franchise scenarios | — |

B5 owns the program wedge. This order assumes an FC-1 wedge and is cheap to re-order if B5 picks otherwise.

---

## 7 Flagship check

| Flagship | Seasons and desks | What the gym can claim, and when | Main risk |
|---|---|---|---|
| **FC-1** Metro ready-mix | Pour (Dispatcher, D/E); Quality (QC, W); Commercial (Sales, Q) with `SingleAdaptiveSeat` and 2–4 frozen rivals from CON-MS-22 | First confirmable desk (M1). Sim power is cheap: 80–612 clusters, ≤ 4.2 CPU-h. The quality desk shows the acceptance split's value (≈$5.9/yd³ in CS, DESIGN inputs). Real transfer needs a tenant day-randomized pilot (44–385 days for d = 0.1). | Overdesign drivers missing from the world (Attack 1); dispatch ICC unknown |
| **FC-2** Cement plant + terminals | Line (Pour flavour, D; kiln APC frozen on E/H); Campaign (W, 24 months); terminal Pour | M3. Refractory and clinker-absorption exploits are reachable only here. Permit limits are an evidence-state automaton (B6). | Physics families depend on B2's kiln ROM; each Campaign season is long, so CPU per cluster is higher |
| **FC-3** Precast | Pour (bed scheduler); Quality (curing, W); Commercial | M3. Strip and transfer strength is a `Prohibition`, tri-state on maturity σ. `structural_signoff` stays false. | The maturity model family is B2's. R3's `ShiftedMobility` identification is refuted (E139). |
| **FC-4** Regional company | Network (Y) over the desk tree; reduced-order lower desks; INV-TP and the R4 detectors | M3+. Desk-swap contrasts make accountability decompose. Consolidated S makes transfer prices invisible. | GATE-GYM-ROM-01. Fold vs FA fidelity (B7). |
| **FC-5** National twin | `ResearchMultiSeat` and Franchise scenarios over B5's topology; forecast lanes kept separate | M4+. **Never promotes**: Δ diagnostics, scenario dominance and forecast scores only. | Owner expectation of "several producer seats" as a leaderboard. This design refuses that by construction (Attack 3). |

**Falsifier (b), re-checked for B3.** Which gym-decisive quantities have both a published quantitative model and free data?

| Quantity | Published model | Free data | Status |
|---|---|---|---|
| Acceptance statistics: f′cr, P(failure) | ACI 318 §26.12.3.1, ACI 301 (E241–E243) | NRMCA SD 512 psi (E247; self-selected, E355) | **Both** |
| Competitor response, delivered cost | FRR and Miller–Osborne spatial IO (E331–E334) | Published parameters (dollar-year OPEN, E335) | **Both** |
| Dispatch dynamics | RMCDP literature (E337) | Tzanetos–Blondin 263 instances, CC BY 4.0 via R7 (E337); Kinable licence unverified (E338) | **Both**, with a licence caveat |
| Returned-concrete rates | — | NRMCA distribution (E252) | Data only |
| Acceptance consequence cost (C_event) | None | None. Only NRMCA's $0.24/yd³ aggregate resolve-cost (E251). | **Neither**: CON-MS-21 severity classes, `ModelConditional` |
| Strength low-tail shape; typical producer s | Normal by convention | No production SD data. UCI (E339) is lab mixes. | **Neither** for the tail: CON-MS-23 |
| Real dispatch ICC and paired SD | None | None | **Neither**: fail-closed ICC = 1; tenant only |
| Customer churn hazard | None | None | **Neither**: tabulated under two continuations |

Verdict: **(b) does not fire for B3.** But four gym-decisive quantities have neither a model nor free data. In the gym they are *declared families*, never calibrated parameters, and every receipt that depends on them says so.

---

## 8 Plan-ready summary

- **Unit of work.** A `ConfirmationRequest` (FMT-CREQ-1) over a `DeskBundle`: one `Controller` per desk (`Artifact`, `Plan`, `Agent` (gated) or `Baseline`).
  - Run by `fconc-sealer` on CRN-paired (seed × season) clusters at α_i = 0.05/[i(i+1)], with an 80-cluster floor. Receipt only; family-conditional (forestry E066–E076).
  - The step kernel is discovery-only. Mining's seal is not reused (seed+tag derivation, `seal.rs:55`).
- **Crates.** `fconc-gym` (`env`, `season`, `policy`, `bundle`, `baselines`, `market`, `score::fold` NotBookedInFA); `fconc-sealer` (bin, own OS user, HKDF secret seeds, α ledger, transcripts, model broker); `fconc-verify` (KA-GYM, PX fixtures, foils, gates). The forecast registry is B7's and is never added to S.
- **Clocks and seasons.** Clocks E < H < D < W < Q < Y < X, each ≥ 4×.
  - Pour (D, 6 wk) → Quality (W, 26 wk, new) or Campaign (W, 24 mo) → Commercial (Q, 4 yr) → Network (Y, 15 yr) → Franchise (X, 40 yr, scenario-only).
  - Parent/child ratios 7×, 13×, 4×, 10×. Window ends jittered and hidden.
- **Requirements.** `Prohibition` rows are tri-state gates, never priced; Indeterminate fails closed. They cover legal load, HOS, the ticketed delivery-time limit, field water and w/cm, batching tolerance, permits, product floors, washout, strip strength and allowance surrender.
  - `AcceptancePlan` (ACI 318): the procedure is gated, the outcomes are priced through a sealed consequence chain.
  - S7: gating outcomes reproduces the 1,525 psi overdesign (1,250–1,500); pricing gives 775 psi at $20k per event.
- **Score.** S = Σ d·c + d(H)[M − L] on truth cash, from actual sealed consumption.
  - Terminal items: `ExactRunout` (cylinders, accepted orders, receivables, HOS); `TabulatedMark` (backlog, churn, NRV inventory, refractory, fleet); `Excluded` (quotes).
  - Marks are tabulated under two continuations, BL-C2 and BL-C3.
- **Baselines.** BL-C0 null; C1 naive; **C2 competent operator at industry margin (non-inferiority anchor)**; C3 deterministic planner; C4 queue- and variance-aware; C5 spatial-IO pricing; C6 robust planner; C7 oracle (never a comparator); C8 reference bundle (no role).
- **Families.** CON-MS-01…20 (R2) plus 21 AcceptanceConsequence, 22 RivalConduct, 23 StrengthTail, 24 ObservationLatency. ≤ 5–7 active stresses per request; mandatory sets per desk (§6.8).
- **Exploits.** R2's set becomes PX-OPS-01…24 and R4's PX-ACC-01…24, fixing the ID collision. New PX-GYM-01…06: slow clock, refusal probing, end-loading, scripted collusion, truncation, dumping. FOIL-CON-01…05 and FOIL-CON-KPI. The nine named exploits are mapped in §6.9.
- **AgentBundle** (third alternative, gated).
  - Live only at D/W/Q/Y epochs and ≤ K hooks per day; think time charged as virtual time a + b·tokens (default 30 s + 0.05 s per token, OPEN).
  - `TranscriptDeterministic`; r ≥ 2 samples per cluster; ×0.5/×2 think-time sensitivity.
  - 756k calls ≈ 9×10⁹ tokens per confirmation, against 1.3×10¹¹ for per-event stepping.
  - Licence row with two bits, fail-closed `not_admitted` (B1 rules).
- **Multi-firm.** `SingleAdaptiveSeat` is the only promotion mode, with rivals frozen from CON-MS-22. `ResearchMultiSeat` (FC-5) never promotes. No controller or pricing module occupies two seats. The sealer computes Δ = (π − π_N)/(π_C − π_N) in every run; Δ > 0.2 makes the run Ineligible.
- **Whole company.** A desk tree with mandate envelopes; unassigned desks run baselines. Accountability by desk-swap contrasts, which are non-additive. Reduced-order lower desks for Network and Franchise (full DES is 452 CPU-h per campaign).
- **Gates.** POWER-01; CON-BL-01 (200 clusters); ACCEPT-01 (with a gate-semantics negative control); FOIL-01; PX-01 (20 of 20); INV-01 (ΔS_pretax = 0); SEAL-01; BUNDLE-01; COLLUSION-01; RUNOUT-01; ROM-01 (2%); VALIDITY-01 (exploratory).
- **Kill criteria.** KILL-GYM-1 widened family; -2 a foil promotes; -3 BL-C4 vs BL-C2 fails at 500 clusters; -4 no seal by M1; -5 bundle gate fails; -6 Δ > 0.2 in > 10% of runs; -7 < 80 real resolutions in 24 months.
- **Power, up front.**
  - Sim: ≤ 4.2 CPU-h per confirmation (ASSUMED 10 µs/event).
  - Real pilot: design effect 7 / 16 / 61 at ICC 0.02 / 0.05 / 0.2; floor of 250 day-observations a year.
  - Per-mix s to ±10%: 194 tests, i.e. 2.3–13.7 years per mix.
- **Build order.** M0 discovery FC-1 Pour → M1 sealer plus Dispatcher confirmation → M2 Quality, Commercial and the bundle pilot → M3 FC-2, FC-3 and FC-4 → M4 FC-5 research.
- **OPEN items, with fail-closed defaults.**
  - GYM-01 licence ruling: not admitted. GYM-02 C_event scale: four severity classes, CON-MS-21 mandatory.
  - GYM-03 dispatch ICC: 1. GYM-04 think-time constants: 30 s + 0.05 s per token, sensitivity registered.
  - GYM-05 Event fuel per epoch: 131,072 steps (8× forestry) with set operators; a breach is Ineligible.
  - GYM-06 DES cost per event: measured at M0; requests carry CPU caps.
  - GYM-07 Kinable instance licence: discovery-only, never redistributed. GYM-08 Δ threshold: 0.2, calibrated on planted pairs.
  - GYM-09 C94 26a→26d changes (E261): the delivery limit is a per-order term, with no universal default.
- **Cross-pass dependencies.** B1 (prefix, pins, licence switch); B2 (truth members, ROMs, maturity and strength families); B4 (HOS and bridge rules, BL-C3 solvers); B5 (wedge, lanes, twin topology); B6 (permit automaton, Fence law, acceptance doctrine); B7 (fold vs FA, forecast ledger, gym verbs and envelope).
