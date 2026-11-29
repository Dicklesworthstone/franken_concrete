# ADJ — Lead adjudication of cross-examinations X1–X7

**Session:** RS-20261128-how-should-frankenconcrete-be. **Adjudicator:** the lead operator (Claude Opus, the operator's seat, not a pane). **Date:** 2026-11-28.

**Inputs:**
- passes B1–B7 and cross-exams X1–X7 in `analyses/`;
- the MOR ledger `MOR_CLAIMS.jsonl` (105 claims, audited: 47 VERIFIED, 47 PARTIALLY_SUPPORTED, 9 HYPOTHESIS, 2 REJECTED);
- MOR_CASE.md.

**Method.**
1. For each cross-exam, I re-ran or re-read the decisive premises that change the plan, rather than all 56 of them. The receipts are in §8.
2. I rule each disputed element: UPHOLD, AMEND, DOWNGRADE, KILL or RESURRECT.
3. §1 comes first. It fixes the cross-cutting seams, because the plan spine is built from them.

**Precedence.** These rulings bind the spine. Where a ruling conflicts with a B-pass, the ruling wins. Where it is silent, the B-pass stands as amended by its X.

---

## 1. Cross-cutting rulings (bind the spine)

### R-01 Acceptance and C94: gate the planned act, price the realized outcome
- **Converging evidence:**
  - B3 Amendment 1 and B6 H-B6-C;
  - X1 §3, X4 premise 8, X6 §2.1–2.2, X7 §3.2;
  - MOR C025 (P00/P02/P03, VERIFIED), C024 and C101.
- **Ruling.** H-000's phrase "requirements (… acceptance …) as hard gates never priced" is **AMENDED**. H-000 survives with acceptance moved, and the falsifier (2) now has a concrete foil.
- **Two levels:**
  1. **Conduct: tri-state hard gates, never priced.**
     - legal axle and gross load, per state and per declared axle configuration (see R-11);
     - HOS, including §395.1(t) and the 150 air-mile short-haul rule;
     - unauthorized water, and w/cm above the specified maximum;
     - C94 batching tolerances;
     - permit limits;
     - product-specification floors;
     - **the mix submittal's required average strength f′cr**, computed by the governing edition's procedure from the documented s: max(f′c + 1.34s, f′c + 2.33s − 500) for f′c ≤ 5,000 psi, the larger-margin forms above that, and the no-data table when s is undocumented;
     - **dispatching a load whose planned discharge time exceeds the purchaser's stated limit without a recorded waiver.** C94-21 onward has no default limit; the limit is per order (E260).

     A policy that tries an act a gate forbids is refused (`FCONC-REF-1xx`). It is not charged a fine.
  2. **Outcome: priced contract consequences.**
     - realized low tests;
     - investigations, cores, rejections and remedial work;
     - late arrival caused by exogenous delay;
     - returned concrete.

     They are charged in harness truth cash. **The sealed expected consequence is posted at the causing act**: the batch, the release, or the mix selection. The sealer computes it from hidden truth (idea-wizard #1; MOR C101, HYPOTHESIS → adopted as DESIGN with a gate). The realized in-flight items are then settled by an exact sealed run-out (B3 Amendment 3). This closes P03-C02's under-design exploit, where a 28-day result lands outside a short season.
- **Foils, both mandatory in every acceptance-relevant battery:**
  - **FOIL-ACC-MAX**, "zero low breaks", at ≈ 1,525–1,600 psi margin. It must *not* be promoted. Promoting it fires H-000's falsifier (2).
  - **FOIL-ACC-MIN**, at the f′cr floor minus ε. It must be refused by the conduct gate.
  - Add a negative control at exactly f′cr: it is legal, and its realized cost under the sealed consequence model must be reported.
- **Corrections recorded:**
  - **B6's 1,617 / 1,742 psi are grid artifacts.** The script's grid steps by 25 psi from a non-round floor, and its own row at 1,600 psi passes (0.9522 ≥ 0.95). The fine-grid values are about 1,594 / 1,726 psi (X6 premise 2; re-run in §8). This does not change the conclusion that a gate selects the industry's ≈ 1,525 psi overdesign.
  - **B3's S7 priced optimum at s = 700 and C = $20k is 1,075 psi, below the 1,131 psi code floor** (X1 premise 3, recomputed). The priced optimizer must therefore select only within the conduct-feasible set.
  - **B6's Poisson SE understates correlated SD by 1.31×** (X6). Use a cluster-robust SE.
  - **Project-level test correlation (ICC) moves the priced optimum up and roughly doubles expected events at the floor** (X7 premise 6). My re-run used N = 100 and gives a ratio of 2.14×; X7's absolute values use a smaller N. ICC must be a registered member of the misspecification family.
- **C94 refusal codes.** B7's ex-ante `LoadPastSpecAge` (`FCONC-REF-101`) is restored. B6's duplicate `133` is merged into `102`.
- **The aggregates "90-minute window" is not a conflict** (MOR C040 REJECTED). It quotes a purchaser-stated limit, which is what C94-21 provides for. The seam object carries `purchaser_discharge_limit_min` per order and has no global default.
- **Where the gate lives.** GATE-B6-ACC-01 moves onto B3's **26-week Quality season** (X6 premise 3). It is not sized on a 4-week Pour season, where a 28-day result cannot land. "Non-inferior in every cell" becomes non-inferiority on a cell-normalized minimax-regret with a registered δ_cell. Raw-dollar pooling, whose sum one cell dominates at 73%, is killed.

### R-02 Solvers: no third-party MILP in production; a bounded std-only B&B where indivisibility binds
- **Evidence:** B1 KILL H-B1-I; B4 H-B4-B; X2 §2.6 (partial resurrect); X3 premises 1, 2 and 6.
- **Ruling: KILL** stands for a *general production MILP dependency*. HiGHS stays a dev-only Oracle, and fsci-opt stays out of the core: `fsci-linalg` is `#![feature(portable_simd)]`, verified at line 1.
- **The kill rests on solver admissibility, not on infeasibility.** X3 shows CSR storage is 14–149 MiB, not 17.4 GiB dense, and that rolling time-space MILPs with side constraints are solved routinely in the literature.
- **RESURRECT (narrow):** `fconc-solve` gains a std-only bounded branch-and-bound / restricted-MILP module under `WorkBudget`. It covers silo and vessel assignment, precast bed allocation, small terminal-siting instances and kiln outage-window choice.
  - It reports an optimality-gap certificate.
  - It has its own GATE-SOLVE-03: at least 45/50 within the stated gap against the HiGHS oracle on registered instances.
- **The dense simplex becomes an f64 simplex with exact rational re-verification of the terminal basis.** Raw i128 pivoting overflows its denominators (X2 premise 7).
- **Per flagship:**
  - **FC-1 dispatch:** a rolling insertion/repair heuristic (H-B4-C), with exact small-instance oracles for feasibility and optimality-gap receipts.
  - **FC-2 campaigns:** outage enumeration × lifted PDLP + fix-and-relax, with B&B for the small integer residue.
  - **Replenishment and the national flow:** lifted integer network simplex.
  - **Siting:** greedy/Lagrangian, plus B&B for instances of 200 binaries or fewer.
- **The B1 per-crate lift allowlist governs which code may be lifted.** B4's blanket "no lifts in evaluation builds" is broader than the rider text (X3 premise 7). It is replaced by the rider manifest (R-04).

### R-03 Clocks and seasons
- **Evidence:** B3 Amendment 2; X1 §6.3; X7 premise 7; X6 premise 3; B2's lags.
- **Ruling: AMEND.** The 4× parent/child rule survives as a *design heuristic for anchor clocks*. X1 adds three things:
  - logical, reporting and consequence clocks are distinct;
  - each season kind declares all three;
  - a consequence clock longer than the season is settled by the posted sealed expectation plus run-out (R-01). It is never truncated.
- **The canonical seasons:**

  | Season | Length | Notes |
  |---|---|---|
  | Pour | 30 operating days | FC-1 dispatch desk |
  | Quality | 26 weeks | acceptance, mix-target and QC desks |
  | Campaign | 24 months ± 8 weeks | FC-2 kiln |
  | Commercial | quarterly | — |
  | Network | annual | — |
  | Franchise | 10-year | scenario-only; never promotes |

- **Budgets are per season, in B3's units.** B2's per-365-day model-year cost is restated per season: FC-2 Campaign is 106–1,152 CPU-s against 600 s. B2-COST is therefore re-set per season kind, and the FC-2 Campaign gets a budget of up to 1,800 CPU-s, or is run on the reduced-order rung. At the M1 wedge, physics costs 0.2–2.2 CPU-s per season and binds nothing (X7).

### R-04 Licence rider
- **Evidence:** B1 §6.6; X2 §2.3; X3 premise 7; X5 §1.7; MOR C005–C007 (VERIFIED: same rider text across 9 suite repos; names Anthropic and OpenAI; "evaluation harness" in use scope).
- **Ruling: UPHOLD** the single owner switch `registries/rider_ruling.toml`, **AMENDED** to carry two bits:
  - the *runner* family;
  - the *artifact author* family. A PolicyArtifact written by a Restricted-Party model but executed deterministically by the sealer is a distinct case the owner must rule on.
- The switch is signed with a static pinned ed25519 key at M0. This breaks X2's circular dependency on B7's M2 HumanRoot.
- **Default `unruled`.**
  - Scripted, baseline and non-Restricted-Party-authored artifacts are scored normally.
  - Restricted-Party-authored artifacts and agents run only in discovery, with no receipt and no publication.
  - Nothing is distributed.
- **Consequence: under `unruled` the gym cannot issue confirmation receipts for Claude or GPT agents**, which are exactly the agents E001 has in mind. This is the **#1 owner decision (OPEN-RIDER-FC, Week 1)**, and the plan must say so on page 1.
- **`rider-free-required` evicts the entire franken suite, not only asupersync** (X2 premise 4). The plan sizes that program; B1 gives ≈ 24–27 k LOC of clean-room lifts plus a runtime-free path. It is never treated as a footnote.
- None of this is a legal reading.

### R-05 The scored object, in simulation and in reality
- **Evidence:** B3 H-B3-B/E; B7 hypothesis D; X1 §3; X3 §0.1; X5 §0.1; X7 §2.5.
- **Ruling: AMEND.** There are three artifact kinds, never conflated:
  1. **`PolicyArtifact`.** A frozen interpreted program over the typed desk surface. It is the *only* object that earns a confirmation receipt in simulation (forestry/ADR-GYM pattern).
  2. **`ConfigArtifact`.** Parameters of an incumbent system: dispatch-rule weights, mix targets, QC sampling plans, kiln setpoint bands, replenishment parameters. B2's physical packet is its shape. It is the *only* object that reaches reality, by human ratification (B7).
  3. **`DistillationReceipt`.** It proves the ConfigArtifact, run in sealed worlds *through a model of the incumbent system*, is non-inferior to the PolicyArtifact within a registered band. If no mapping exists, it is recorded as `Unmapped`, and **no real-world claim may cite the PolicyArtifact's receipt** (X5 premise 1; B7 GATE-DISTILL-01).
- **H-B4-C (rolling insertion/repair) is a Sim controller and a baseline (BL-C3), never a production dispatcher** (X3).
- **H-B3-E, the live `AgentBundle`, is DOWNGRADED to discovery pending a bounded qualification** (X1). At B3's own cap it needs 18.1 B tokens per confirmation, above the hypothesized 10 B cap. Altered observations require new calls, so transcript replay proves only evaluation determinism.
  - A budgeted pilot can reopen it, *after* the R-04 ruling.
  - The agent's real job is to **author** PolicyArtifacts and ConfigArtifacts, and to handle registered exceptions in discovery and shadow lanes.
- **H-B3-C:** the contingent day-ahead Pour baseline is restored as a baseline, not as a scored unit (X1).

### R-06 Multi-firm worlds
- **Evidence:** B3 Amendment 5; B6 Fence; B5 FC-5 seats; X1 Δ kill; X6 §2.4; MOR C105 (HYPOTHESIS), C046 (REJECTED in part).
- **Ruling.**
  - **One adaptive firm per promotional run.** Rivals are separately identified, frozen `RivalPolicy` artifacts drawn from a registered conduct family that includes non-accommodating and retaliating members.
  - Identical-policy self-play and multi-adaptive runs are research only (`ResearchMultiSeat`), never promotional.
- **B3's Δ > 0.2 → Ineligible is KILLED as an eligibility rule.** It is kept as a scoped diagnostic. The same offers can give Δ = 0.24 (recomputed), and the denominator can be zero.
- **B6's `D-FENCE-RRU` is AMENDED to be direction-gated.** A unilateral cost cut that raises own output and lowers price must not alarm (the Cournot check is reproduced in §8).
- **Probe-and-revert price leadership** (P03-C06: it passes minimax, at +11.46%) is detected by a baseline-path replay contrast. Whether reaction-dependent gains are blocked is an owner/counsel value ruling (OPEN-FENCE-01), because the detector also flags lawful price-war avoidance.
- **FC-5's "several producer seats" become one adaptive seat plus frozen rivals, or scenario-only.**
- **Real-world pricing advice to real parties stays refused** (B6 Fence).

### R-07 Wedge and build order
- **Evidence:** B5 ADR-WEDGE-01; X4; X1 §6.14; X3 §0.4; X7 §3.6.
- **Ruling: AMEND.** The dual-track spine survives:
  - Track 1: `Micro-Drum-01`, a sealed metro ready-mix and Cylinder micro-gym;
  - Track 2: `CementSpine-0`, a data mirror plus a national observation spine plus a Day-1 forecast tape.
- **The *rationale* for 3 plants / 35 trucks is corrected.** The Kish design-effect argument does not apply in Sim, where the unit is the CRN cluster (B3:34; X4 premise 1). The real rationale is build and validation cost.
- **The engine is parameterized**, so FC-1 at 5–12 plants and 60–150 trucks is a configuration of the same crates by M2. B4-03's gate is re-scoped to the M1 scale.
- **The crate map comes from B1's closure-owning map** (X4 premise 7). The cap of ≤ 12 main + 2 ingest crates through M1 is UPHELD. B6's five crates fold in.
- **First confirmation at M1:** the dispatcher-only desk on Micro-Drum-01.
  - Cylinder consequences are in scope via R-01's posted expectation plus run-out.
  - Adaptive QC targeting is a separate powered claim on the Quality season (X1).
- **Value-thesis correction (P01, MOR C055–C069 mostly VERIFIED or PARTIALLY_SUPPORTED).**
  - Dispatch is chosen first for **measurability and build cost, not because it is "where the money is"**.
  - Pricing is the largest lever per 1%. Mix/overdesign, network capital and pricing are statistically tied with dispatch at metro scale.
  - The plan's value story must say so.
- **The Day-1 forecast tape (Track 2) is the earliest *real* scored lane.** Its n_eff figures are recomputed with interval bounds:
  - RL-CON-01 n_eff is 73–165, not "165 FACT" (X4 premise 2);
  - the MIS district lane is 30–311 per year, mid 84 (P02-C05).
- **GATE-FCST-03's family-wise error rate is fixed by α-splitting:** 1 − 0.975³ = 0.073 > 0.025 (X4 premise 3, recomputed).

### R-08 Physics fidelity
- **Evidence:** B2; X7.
- **Ruling: AMEND.**
  1. **Truth members are declared per decision-flipping *axis*, not as a fixed count.** For strength these are the clock axis (Arrhenius vs Nurse–Saul; it flips the 36 h boundary: 45.18 h vs 32.73 h, recomputed) and the curve axis (ACI 209 vs fib MC2010). A sealed member is one point in the product, and a confirmation must span at least 2 values on every axis that flips a registered action probe. B3's "three" and B7's "≥ 2 of 3" are re-stated in this grammar.
  2. **A family is never its sibling's validator.** Each row's comparator is analytic or a rung-2 reference (X7 premise 2).
  3. **B2-RANK is scored per decision family, not per flagship.** As written, FC-1 is capped at 8/12 of the rows, so it could never open (X7 premise 1).
  4. **H-B2-A's kill stands on the Bogue misfit, the silo case and NISTIR 4819.** In conventional concrete, curing temperature changes the limiting strength.
- **Corrected detail:** ShiftedMobility's formula equals the C1074 equivalent-age integral and reproduces R3's KAT-5 values (MOR C015, PARTIALLY_SUPPORTED). It is untested in the repo, so it is used as an **oracle** for equivalent age. It is not an identity, and it is not consumed.

### R-09 Books
- **Evidence:** B7; X5 §0.4 and premise 5; X1 §6.6; P03-C03/C05; MOR C013.
- **Ruling: UPHOLD** B7's three ledgers:
  - harness truth cash, which is scored;
  - a projection ledger with GAAP-like recognition on delivered receipts (B4);
  - a book-fidelity receipt via the FA bridge, checked by sampling.

  FA does not run in every episode.
- **AMEND:**
  - (a) Each economic event and lot has a unique id across terminal continuations, so inventory and receivables cannot be counted twice (X1 premise 5).
  - (b) **The NRV per-unit stock mark is KILLED for coupled networks.** It reopens the absorption exploit: KAT-CON-27 goes from −$5.42 M to +$23.38 M (P03-C03). It is replaced by a stepped run-off continuation over a weeks-to-months window.
  - (c) **Requirement-status invariance is tested, not just score invariance.** Capitalizing refractory flips a covenant without changing truth cash (P03-C05; MOR C104).
  - (d) A materiality floor plus an election-equated comparator stops tax/LIFO elections from promoting (P03-C04).
- **FA limits are real** (MOR C013). FA does eliminate intercompany within a book, but it lacks unrealized-profit elimination on intercompany inventory and cross-book consolidation. FC-4's cement → owned ready-mix inventory therefore needs a client-side pack computation, receipted against the oracle.

### R-10 Regulation status and carbon
- **Evidence:** B6; X6 §2.3 and §2.6.
- **Ruling: UPHOLD** the multi-field bitemporal status product type and the killing of binary compliance verdicts (H-B6-B).
- **AMEND:**
  - make dependencies disjunctive (`dependency_paths`);
  - fix the INV-REG-3/4 clash, so a proposed rule cannot flip an enacted credit to Indeterminate;
  - fix S3's dates;
  - **§45Q fixtures:** X6 cites IRS Notice 2026-1 (2025-12-19) and Notice 2026-50 (2026-08-14) on a Subpart-RR MRV safe harbor. **I could not verify these [U].** The plan records them as FACT[U] and lists them in the Week-1 source re-verification. The fixture must be dated and re-checked regardless.
- **G-STACK-1's lexical ban becomes a typed-verdict-enum ban.** "accepted orders", "purchaser's acceptance" and "qualified carbon oxide" are legitimate strings.
- **`ConfLabel` gains `DeskId`**, for the FC-4 vertical firewall.

### R-11 Legal load and fleet realism (new, from X3)
- **Ruling: ADOPT.** DR's 8.5 yd³ base load is about 61,575 lb gross. That is over the federal bridge-formula limit both for 3 axles in 20 ft (51,000 lb) and for 4 axles in 25 ft (58,667 lb); both recomputed. Many states grant ready-mix weight exemptions.
- So FC-1 worlds declare a per-truck axle configuration, and the load gate is a **state-specific `LoadLimitRule`** with sourced exemptions. Load size is constrained by that gate.
- The DR fleet arithmetic is a fixture, not telemetry (B4).

### R-12 Identifier hygiene (binds the spine)
- R4's PX-CON-01…24 → **PX-ACC-01…24**. R2 keeps PX-CON.
- **One FOIL registry** (`FOIL-<domain>-nn`) with explicit old→new mappings.
- **Eight hard-false flags**: R2's seven plus `competition_law_clearance_claim`. They live in one ZST, with a CI ban on stray literals.
- The `CON-MS-22` collision is resolved: `RivalConduct` keeps it, and `JurisdictionFacts` becomes `CON-MS-23`.
- **Refusal codes get owned ranges:**

  | Range | Owner |
  |---|---|
  | `FCONC-REF-1xx` | conduct gates |
  | `-2xx` | data and licence |
  | `-3xx` | agency, OT and authority (B7: 330–335) |
  | `-4xx` | solver |
  | `-5xx` | regulation status |
  | `-6xx` | carbon |
  | `-7xx` | fence |
  | `-8xx` | books |
  | `-9xx` | substrate |

- The spine fixes every identifier, and later parts cite it.

---

## 2. X1 (cod_1, GPT) on B3, the gym

| Element | Ruling |
|---|---|
| H-B3-A KILL | UPHOLD |
| H-B3-B frozen request over a desk bundle | UPHOLD + AMEND. Make the claim population, held-out lineage, all comparators, continuations, decision margin and error-spend domain explicit *before* confirmation. Size jointly for the conjunctive gate, not marginally (premise 2). |
| H-B3-C | AMEND: restore the contingent day-ahead Pour baseline |
| H-B3-D | UPHOLD the downgrade: forecast lanes are a separate ledger |
| H-B3-E | DOWNGRADE to discovery (R-05) |
| Δ eligibility | KILL (R-06) |
| Terminal ownership | AMEND (R-09a) |
| Clock ladder | AMEND (R-03) |
| PX/foil coverage | AMEND. "20/20" gives CP95 coverage ≥ 13.91% failure-detection uncertainty, so report finite-coverage evidence, with distinct controls and canonical IDs (R-12). |
| Company-level 2% ROM | AMEND: sign flips happen inside 2%. Report the residual, and require a contrast with gate parity. |

## 3. X2 (agy_1, Gemini) on B1, the substrate

| Element | Ruling |
|---|---|
| H-B1-A sibling topology | UPHOLD + AMEND. Main is pinned to **stable Rust 1.95** (0 `#![feature(` hits across frankensqlite and franken_mining crates, re-checked §8). `ingest/` is **permanent** from M0, as a trust and key boundary, even if H-FSQL-GIT succeeds (premise 5). |
| TUI pin | AMEND: `ftui =0.11.1`, with `ftui-simd` gated off. `frankentui` does not exist on crates.io. [U on the pane's 404; adopt the pin and re-verify in Week 1] |
| H-B1-D closed core / shell | AMEND. `fconc-sealer` is a standalone std-only crate and binary, not a module of `fconc-gym`. The M2 broker is `fconc-broker`, in the shell. |
| H-B1-F matdb | AMEND. Define the handling of `bounded` rows: `matdb_pack.rs` rejects them. My re-check confirms X2's two rows, both in one non-cementitious pack (breath-woodwind). Scope GATE-MATDB-01 to the packs consumed, which makes the issue moot for FC. Drop the `StandardConformance` colour. **Guides are not on frankensim's accepted menu** (MOR C017): upstream asks are card data and oracle tests only, and guides are a non-blocking CAP ask. |
| H-B1-H aggregates seam | AMEND. Fix the stale locators. Add a `CustodyTransferEvent → AggCustodyReceipt` adapter and UA-AGG-8, because the sibling event lacks `product_id`, `destination_site` and `internal_transfer`. The aggregates plan has been reassembled to 11,353 lines, so locators must be re-pinned (MOR C039). |
| H-B1-I | partial RESURRECT (R-02) |
| H-B1-J | AMEND (R-02) |
| Rider switch | AMEND (R-04) |

## 4. X3 (cc_1, Claude) on B4, operations and solvers

| Element | Ruling |
|---|---|
| H-B4-A downgrade, H-B4-E kill | UPHOLD |
| H-B4-B kill grounds | AMEND (R-02) |
| H-B4-C | AMEND (R-05: Sim controller and baseline only) |
| H-B4-D expiring holds | AMEND: keep them, scoped to the M1 scale |
| B4-04 "point estimate ≥ 5%" | KILL that clause. When the true saving is 5%, it passes with P = 0.5 at any n (premise 3, recomputed). Use the lower confidence bound against a registered margin, jointly sized with B3/B5's M1 gate, so there is one M1 dispatch gate rather than three. |
| Gate scope | AMEND: B4-01/02 FC-2/3/4 families are moved out of M0 (R-07) |
| Axle configuration | ADOPT (R-11) |

## 5. X4 (cc_2, Claude) on B5, wedge, data and twin

| Element | Ruling |
|---|---|
| H-B5-A kill | UPHOLD |
| H-B5-B downgrade | UPHOLD, with grounds amended (Kish does not bind in Sim) |
| H-B5-C kill | UPHOLD, with grounds corrected: matdb has some cementitious cards (E161), so "zero cementitious cards" is wrong, but the cards are insufficient |
| H-B5-D kill | **DOWNGRADE to OPEN**. B5's T5 contains no cost measurement, so the kill has no test behind it (premise 6). |
| H-B5-E dual track | UPHOLD + AMEND (R-07) |
| National twin | AMEND. Capacity is estimated as a multi-source posterior with labelled provenance (idea-wizard #2). Single-year CO₂ ranking is not used for capacity: CO₂/clinker spans 0.715–0.974, and GCC's MAE is 25.6%. **The peak-CO₂ estimator and the FRS leg of the ER gate are untested**: the EPA-FRS sample directory is empty, and the GHGRP sample is RY2023 only (premise 5). They are TARGETs, not FACTs. |
| Real lanes | AMEND. n_eff is stated as an interval (R-07). RL-CON-01 and RL-CON-02 are never pooled (r = 0.934). H-000 falsifier (3) is evaluated on the *lower* bound. |

## 6. X5 (cod_2, GPT) on B7, agency, assurance and books

| Element | Ruling |
|---|---|
| Hypothesis D | UPHOLD as a testable delivery path. AMEND its premise, receipt and equivalence gates (R-05). T-D3's "equal power" fires D's falsifier (iv), so the equivalence is a measured gate, not an identity. |
| Pilot denominator | AMEND: one metro × 250 operating days = 125 days/arm in a 1:1 one-year pilot (recomputed). Any real-pilot date in the plan must use the corrected design: 772 scheduled days at ICC 0.2 under the stated assumptions, before carryover. **The plan therefore makes no promise of a real dispatch claim inside 12 months.** |
| Authorization | AMEND: authorize the operation *and* its destination (the downstream subscriber and the incumbent version). A content digest needs independent time/order evidence for pre-resolution registration. |
| Late-pour refusal | Its economic consequence is priced (R-01); bridge failure is a book-fidelity matter (R-09) |
| Real dispatch autonomy | KILL UPHELD |
| GATE-OT-01, REF 330–335, 72/24/72 probe gate, 22 invariance detectors | UPHOLD; the detectors are extended to requirement status (R-09c) |

## 7. X6 (agy_1, Gemini) on B6 and X7 (cc_1, Claude) on B2

**X6:** UPHOLD the kills and downgrades of H-B6-A, B, E and F. H-B6-C is AMENDED on all six counts (R-01, R-06, R-10, R-12). For H-B6-D, the tenant strength lane is AMENDED to require declared mix-family pooling against mix-count dilution (B3:550–552).

**X7:** UPHOLD the H-B2-A kill (grounds amended), the H-B2-C downgrade (the decisive ground is that B3 has no Event/Hour kiln desk, so per-event CFD has no consumer) and the H-B2-D downgrade as a world model. Its packet form *is* the ConfigArtifact shape (R-05). H-B2-B, B2-RANK, the truth-member count and costs are AMENDED (R-03, R-08). B2-DATA, the conservation ledger, the claim/support table, kernel reuse and falsifier (b) are UPHELD.

---

## 8. Receipts: the premises re-checked by the adjudicator

All commands were run on 2026-11-28 with `python3 -I`; nothing was built.

| Premise | Check | Result |
|---|---|---|
| X7-3 clock flip | Arrhenius Ea 40 kJ/mol vs Nurse–Saul T₀ = −10 °C, 35 vs 23 °C | 45.18 h vs 32.73 h; it straddles 36 h ✔ |
| X7-6 ICC | expected low-test events at m = 693, ρ 0 → 0.3 (N = 100) | 1.924 → 4.118 (2.14×) ✔ ratio; absolute values depend on N |
| X6-2 grid | `b6_acceptance_gate.py` stdout | row 1600 → 0.9522 passes, but "min margin 1617"; grid artifact ✔ |
| X1-3 floor | max(1.34·700, 2.33·700 − 500) | 1,131 > 1,075 ✔ |
| X1-6 Δ | (106 − 100)/(125 − 100) | 0.24 > 0.2 on identical offers ✔ |
| X3-3 | P(est ≥ μ) when the truth is μ | 0.5 ✔ |
| X3-8 load | 28,000 + 8.5 × 3,950 vs W = 500(LN/(N−1) + 12N + 36) | 61,575 > 51,000 and > 58,667 ✔ |
| X4-3 FWER | 1 − 0.975³ | 0.0731 ✔ |
| X5-2 days/arm | 250 / 2 | 125 ✔ |
| X6-5 Cournot | P = 200 − Q, c₁ 100 → 90 | q₁ 33.3 → 40 (+20%), P 133.33 → 130.00 ✔ |
| X2-1 toolchain | `rg -l '^#!\[feature\('` over frankensqlite/crates and franken_mining/crates | 0 files ✔ |
| X3-6 fsci | `sed -n 1p fsci-linalg/src/lib.rs` | `#![feature(portable_simd)]` ✔ |
| X2-8 bounded | `rg -c '\tbounded\t' frankensim/data/matdb/seed-v1` | 1 file, 2 rows (breath-woodwind pack) ✔ |

**Not re-checked, and carried as [U]:**
- X3-1 (Durbin–Hoffman abstract). The ruling does not depend on it.
- X6-1 (IRS Notices 2026-1 and 2026-50). Listed for the Week-1 re-verification.
- X2-2 (frankentui 404 on crates.io).

## 9. Effect on H-000 and the question of record
- H-000 is **amended, not killed**. The hidden mechanism the paradox asks for is now concrete:
  - (i) sealed truth is a product of registered decision-flipping axes;
  - (ii) the act is gated and the outcome is priced, with the expected consequence posted at the causing act from hidden truth, and both acceptance foils are mandatory;
  - (iii) the agent authors frozen artifacts that are scored by an OS-separated sealer, and reality sees only ratified ConfigArtifacts that carry DistillationReceipts;
  - (iv) real-lane evidence starts with a registered Day-1 public forecast tape, whose n_eff intervals are honest.
- **Falsifier (3) is re-stated on interval lower bounds.** It is not yet decided. GATE-DATA-RHO-01 at M0 decides it.
- **Open for the owner, in order:**
  1. OPEN-RIDER-FC, the rider ruling with its two bits;
  2. ratify one adaptive firm per run and the reaction-dependence ruling (OPEN-FENCE-01; B6-05);
  3. confirm the loss ordering and the "measured honestly" wording (MOR C002);
  4. what "built on asupersync" requires under the five-version reality (MOR C008).

---

## 10. Addendum: amendments accepted from the Phase 6a distillations (19:15)

All three families disputed parts of the rulings above. I re-checked each dispute against its locators and accept all of them, with one narrowing (A-07). These amendments supersede the text above where they conflict.

| # | Source | Amends | Accepted change |
|---|---|---|---|
| A-01 | by_cc D1, by_cod R-03 | R-03 table | Each season has an **anchor clock** and a **window**, per B3:353–358: Pour (Day; 30 operating days) · Quality (Week; 26 wk ± 4) · Campaign (Week; 24 mo ± 8 wk) · Commercial (Quarter; **4 yr** ± 1 q) · Network (Year; **15 yr** ± 2) · Franchise (Decade; **40 yr**; scenario-only). Budgets are keyed to the window. FC-4 costs are re-keyed from B3:162's 20 years to 15–17 years. Shortening a window requires a requalification experiment on terminal value and power. Reporting and run-out clocks are listed separately. |
| A-02 | by_cc D2 | R-08(1) | Sealed members come from a **registered strength-2 two-level orthogonal array** over the decision-flipping axes: 8 members for 7 axes, not 2^7 = 128. The claim is minimax over the members, and GATE-GYM-POWER-01 sizes them. A full factorial is used only when a registered interaction of order ≥ 3 is itself the claim. |
| A-03 | by_cc D3 | §8 X7-6 | Absolute expected-event counts in the spine use B6's N = 30 convention. The ratio is 2.11× at N = 30. |
| A-04 | by_cod R-01 | R-01 C94 | The order carries a `DischargeTerm`: source (purchaser, producer-set when the purchaser is silent per C94-21, or a specification), governing clock, validity and documented exception. It is re-checked at discharge. 26d's operative text is [U] until it is read. |
| A-05 | by_cod R-01, by_agy 3 | R-01 consequence | **Residual netting.** The run-out settles only L_realized − E[L], so the posted expectation is replaced or trued up and never added to the settlement. Each quality exposure has an obligation id and is recognized once across estimate, cash and terminal value, with fixtures for the settled and open cases. **E[L] is sealer-only.** The agent sees it only as an after-the-fact aggregate in its receipt, since a per-batch figure would leak (C, b, s) (B6 IP-B6-01). |
| A-06 | by_agy 3 | R-01 foils | **FOIL-ACC-FLOOR**, a legal floor-hugger at exactly f′cr computed from an *estimated* s, is **must-not-promote** on the Quality season. Its legality comes from documented s, but its true risk depends on the unknown true s: estimating s from 30 tests moves the margin by −16 to +42 lb/yd³ of cement (P02-C13(b), audited as MOR C084 PARTIALLY_SUPPORTED; anchor corrected at integration). The legal f′cr negative control remains as a reported row. FOIL-ACC-MAX and FOIL-ACC-MIN are unchanged. |
| A-07 | by_cod R-04 | R-04 default | **`unruled` is closed for every gym activity involving a Restricted-Party runner or artifact author, discovery included**, because the licence's use list includes testing, benchmarking and evaluation harnesses. The stricter default is safer. Scripted, baseline and non-RP work proceeds. Narrowing: this governs *the FrankenConcrete gym's* activities. Whether the planning work itself is covered is outside the plan's scope and is the owner's matter. |
| A-08 | by_agy 2 | R-04 sizing | Strike "≈ 24–27 k LOC" as the total for `rider-free-required`. It covers only B1's lifts. That ruling requires replacing or relicensing **every** suite dependency that carries the rider (frankensqlite, franken_accounting, fastmcp_rust, ftui, asupersync) and **matdb seed-v1**. The plan states this as a program-level fork, not a line item. |
| A-09 | by_agy 1 | R-12 | B3 already uses CON-MS-23 (StrengthTail, B3:456) and CON-MS-24 (ObservationLatency, B3:457); both verified. `JurisdictionFacts` therefore becomes **CON-MS-25**. |
| A-10 | by_agy 4a | R-06 | Until the owner rules on OPEN-FENCE-01, the default **fails closed**: a promotion is blocked when the replay contrast attributes a gain to rival reaction in the anti-competitive direction (own price up and market output down). Direction-gating keeps pro-competitive cost cuts eligible. |
| A-11 | by_agy 4b | R-07, §5 | H-B5-D (wedge split) is OPEN, with a trigger: `KILL-WEDGE-SPLIT` (B5:334) is a 2-week time-box in Month 4. If the FRS + MSHA entity-resolution census exceeds it, ER and capacity compilation move to M2, and M0 keeps the mirror, types, Day-1 tape and GATE-DATA-RHO-01. |
| A-12 | by_cod §6 | R-09(c) | The invariance detector count is derived from semantic fields; "22" is the source inventory, not the gate's denominator. Representation is flipped with decisions, legal terms and tax rules held fixed. A planted wrong-score control and a valid contract-change control are added, because a real amendment may legitimately move a covenant. |
| A-13 | owner, 2026-11-28 | R-04, A-07, A-08 | **Void.** asupersync and the rest of the franken suite are the owner's own projects; the owner is the licensor, so the rider places no condition on FrankenConcrete. Nothing gates the gym by model family: Claude-, GPT- and other agents enrol on equal terms. Runner and author provenance is recorded on every receipt and read by no admission path (plan IR-13, §30.7). OPEN-RIDER-FC is closed; refusal codes 260–267 are retired. |
