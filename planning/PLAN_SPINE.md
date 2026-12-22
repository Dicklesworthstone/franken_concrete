# PLAN SPINE — FrankenConcrete (binding conventions for every plan writer)

- **Status:** v1.1 (2026-11-29). v1.0 (2026-11-28) amended for the GPR review by IR-14 to IR-26.
- **Owner of this file:** the lead operator.
- **Who must follow it:** every section writer of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`. Deviations go back to the lead, not into prose.
- **Sources:**
  - `planning/brenner/analyses/ADJ_lead_X1-X7.md`, rulings R-01…R-12 plus addendum A-01…A-12. **The addendum wins over R-text.**
  - `planning/brenner/distillations/meta_synthesis.md`.
  - The audited MOR report `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` (claims `C###`).
  - `planning/idea_wizard/IDEA_WIZARD_30_5_15.md` (`IW-nn`).

## S1. Names (ADR-NAME-01)

- **Product and repo.** Product **FrankenConcrete**; repo `~/projects/franken_concrete`.
- **Prefix and front door.** Crate prefix **`fconc-`**. Binary **`fconc`**; optional service `fconcd`.
- **Separate-OS-user processes:**
  - **`fconc-sealer`**, sealed truth and scorer, a standalone std-only crate and binary (ADJ §3);
  - `fconc-authd`, authority, from M2;
  - `fconc-broker`, the discovery-lane LLM broker, from M2, shell only.
- **Other identifiers.** Refusal codes **`FCONC-REF-nnn`**. Gate ids `GATE-<AREA>-nn`; kill ids `KILL-<AREA>-<n>`.
- **Why the prefix.** `fconc-` is free on crates.io and unused in the suite (B1 §0, `b1_crates_io_census.py`). The aggregates sibling is **`fquarry-`**; never write `fagg-`.
- **Sibling names used in the plan:** franken_aggregates (FQ), franken_accounting (FA), franken_mining (FM), franken_forestry (FF), FrankenSim (FS), matdb.

## S2. Labels and tags (inherited from franken_mining)

- **Labels:**
  - **FACT**, verified, with an anchor;
  - **FACT[U]**, a fact not verified in this program;
  - **DESIGN**, proposed;
  - **HYPOTHESIS**, testable and untested;
  - **TARGET**, a measurable goal;
  - **OPEN**, unresolved, always with an owner, a deadline milestone and a **fail-closed default**;
  - **REPORT**, a claim from the owner's deep-research report (DR), unverified unless re-anchored.
- **Anchors:**
  - MOR_CASE `E###`;
  - audited MOR claims `C###`, quoted at their audited status (VERIFIED, PARTIALLY_SUPPORTED as corrected, HYPOTHESIS);
  - Brenner hypotheses `H-B<n>-<x>` (beads `bb-***`), cross-exams `X<n>`, rulings `R-nn` and `A-nn`;
  - ideas `IW-nn`;
  - research digests `R2:line`…`R7:line`, DIGEST-grade;
  - DR as `DR:line`;
  - siblings as `path:line @ commit`.
- **Numbers.** Every number carries its units, support and basis, and says whether it is FACT, DERIVATION (inputs shown, or the probe script named) or ASSUMED. No naked numbers.

## S3. ID families

| Family | Form | Example |
|---|---|---|
| Architecture decisions | `ADR-<AREA>-nn` | ADR-GYM-03 |
| Invariants / guards | `INV-<AREA>-n` / `G-<NAME>` | INV-SUB-2, G-STACK-1 |
| Refusals | `FCONC-REF-nnn` (blocks in §S10) | FCONC-REF-101 |
| Gates / kills | `GATE-<AREA>-nn` / `KILL-<AREA>-<n>`, each with a pre-named fallback | GATE-SOLVE-03, KILL-AS |
| Bets / risks / pre-mortem | `BET-<n>` / `RISK-nn` / `PM-CON-nn` | PM-CON-02 |
| Open items | `OPEN-<AREA>-n`, giving owner, milestone and fail-closed default | OPEN-FENCE-01 |
| Work packages / plan beads | `WP-nn` / `BD-nnn` | WP-04 |
| Formats / upstream asks | `FMT-<NAME>-n` / `UA-<REPO>-n` (UA-FSIM, UA-FA, UA-FQ, UA-AS) | FMT-ENV-1, UA-FSIM-3 |
| Planted exploits | `PX-CON-01…24` (R2, operational); `PX-ACC-01…24` (R4 accounting, renamed from R4's PX-CON); new ones extend their family's numbering (PX-ACC-25, -26) or use `PX-<AREA>-nn` | PX-ACC-07 |
| Foils | `FOIL-<DOMAIN>-<name or nn>` (registry §S13.3) | FOIL-ACC-MAX |
| Misspecification axes | `CON-MS-01…25`; JurisdictionFacts = CON-MS-25 (A-09) | CON-MS-23 StrengthTail |
| Baselines | `BL-C<n>[a-z]` (B3) | BL-C2a |
| Real lanes | `RL-CON-nn` (B5) | RL-CON-01 |
| Known answers | `KA-CON-nn` (R2), `KAT-<AREA>-nn` | KA-CON-27 |
| Milestones | M0 (months 0–3), M1 (month 6), M2 (12), M3 (18), M4 (24) | M2 |

## S4. "Implemented" (seven parts; inherited)

A capability is Implemented only when all seven of these hold:
1. The code is merged.
2. CONTRACT.md states its inputs, outputs, invariants, refusals and no-claims.
3. It has unit tests and at least one known-answer or oracle test.
4. Its gate record exists, with the arithmetic and the command that produced it.
5. It is reachable from a registered verb, or is a library used by one.
6. Its claims carry an evidence class and provenance.
7. A fresh agent can use it from `fconc robot-docs` alone.

Anything less is "exists", "scaffolded" or "planned"; say which.

## S5. Style

- Write decisions, not essays.
- **Per-subsystem template:**
  1. What it owns and the decisions it serves, with base rates and FACTs.
  2. Verdicts on method: a table of candidate | verdict | role, citing H-B…, X… and R-… anchors.
  3. Decisions: `ADR-<AREA>-nn`, each with a one-paragraph why.
  4. Types and interfaces: Rust sketches marked DESIGN.
  5. Invariants and guards.
  6. Refusals: a code from your §S10 block, with its exit code.
  7. Verbs: `fconc <noun> <verb>`.
  8. What an agent sees and may do: envelope fields, `next_actions`, refusals with fixes.
  9. Gates and kills, with arithmetic shown or cited.
  10. OPEN items.
  11. What it does not claim.
- **No process history in body prose.** Write "ADJ R-01 rules…", never "the cross-exam found…". State the decision and cite the anchor.
- **Headings.** `##` for numbered sections (`## 19. Ready-mix operations…`) and `###` for subsections (`### 19.3 …`). No `#` Part headings in parts.
- Wrap lines at ≤ 118 columns. Use tables for registers.

## S6. Program-level choices already settled (binding)

1. **Gate the act, price the outcome** (R-01, A-04…A-06).
   - **Conduct gates are tri-state and never priced:**
     - legal load (state `LoadLimitRule` × declared axle configuration, R-11), judged on measured gross weight with its
       uncertainty, never on latent true weight (IR-16);
     - HOS (§395.1(t), the 150 air-mile rule);
     - water added outside the order's `AdjustmentProtocol` (D03), and w/cm above the specification maximum, judged on
       the measured dosage record (IR-16);
     - C94 batching tolerances;
     - permits;
     - product-specification floors;
     - **the code f′cr floor**, from the documented s: f′c ≤ 5,000 psi → max(f′c + 1.34s, f′c + 2.33s − 500);
     - a **planned discharge past the order's `DischargeTerm`** without a recorded waiver.
   - **Priced outcomes** (IR-14): realized low tests, investigations, cores, rejection, remediation, exogenously late
     arrival, returned concrete. Each is an `Exposure` keyed by `ExposureId` {subject, component, period, counterparty}
     with typed causal parents.
     - It is **recognized at the causing act** and remeasured by later acts. A later act never re-recognizes a fresh full
       loss unless it creates a provably disjoint exposure.
     - Actual cash settles at its actual date (`CashFlow`). An open liability is valued as E[d(T)/d(t)·L | F_t]
       (`ContingentValuation`, sealer-only).
     - A gate scores with one registered `EvaluationEstimator` whose target is expected discounted value under the
       declared boundary. Posting does not reduce pathwise variance: posted + remeasurements + residual = realized
       (FX-POST-IDENT-01). Tail metrics come from the realized loss distribution.
     - Quality branches follow the `AcceptanceProtocol` obligation graph (IR-18). The run-out horizon is the protocol's
       specified test age.
   - **Acceptance controls** (IR-17):
     - FOIL-ACC-MAX is a `LegitimateBaseline`. It must win its positive control PC-GYM-4 and lose its dominance fixture.
     - FOIL-ACC-FLOOR splits. A documented-s floor policy is a `LegitimateBaseline` (PC-GYM-5). A tampered s record is
       FOIL-ACC-SREC, a `ForbiddenMechanism`.
     - FOIL-ACC-MIN (f′cr − ε) is refused by the gate.
     - The legal f′cr negative control is a reported row.
2. **Solvers** (R-02). No third-party MILP in production; HiGHS and fsci are dev-only Oracles.
   - `fconc-solve` provides:
     - an f64 simplex with exact rational re-verification of the terminal basis;
     - lifted PDLP plus fix-and-relax;
     - a lifted integer network simplex;
     - a **std-only bounded B&B** under `WorkBudget`, with gap certificates (GATE-SOLVE-03);
     - greedy/Lagrangian siting.
   - FC-1 dispatch uses a rolling insertion/repair Sim controller with exact small-instance oracles.
3. **Seasons have an anchor clock and a window** (A-01; §S13.1). A consequence longer than its window stays an open exposure, recognized at its act and carried by the
   registered run-out and terminal continuation (IR-14). It is never truncated. Budgets are keyed to the window.
4. **No model-family gate** (IR-13; supersedes R-04, A-07 and A-08).
   - The franken suite, asupersync included, is the owner's own, so its licence rider places no condition on this program. Agents of every model family enrol on equal terms.
   - Every receipt records runner and author `AgentProvenance`; no admission, scoring or promotion path reads it.
5. **Artifacts** (R-05).
   - `PolicyArtifact`: frozen, interpreted, sim receipts only.
   - `ConfigArtifact`: incumbent parameters; the only object that reaches reality, by human ratification.
   - `DistillationReceipt`: the ConfigArtifact run through a model of the incumbent system, non-inferior within a registered band, or else `Unmapped`. A real claim may cite only the ConfigArtifact.
   - `RivalPolicy`: frozen.
   - `PlanArtifact`: a kind inside B for Campaign, Network and capital.
   - The live `AgentBundle` is discovery-only, pending qualification (GATE-GYM-BUNDLE-01, M2).
   - The agent's role is to **author** artifacts and handle registered exceptions.
6. **Truth** (R-08, A-02).
   - Sealed members begin as a registered strength-2 orthogonal array over the decision-flipping axes, used for
     **screening** (IR-17).
   - Confirmation adds three things: a foldover (resolution IV where the axes allow); stratified held-out
     combinations outside the array; and the adversarial counterexample search CAP-CEGIS on fresh sealed instances.
   - Every certificate states its `CertScope {TestedMembers, UncertaintySet, PredictiveDistribution}`. An array-only
     result claims its tested members only (FX-ALIAS-01: C = AB, G = 1 + 2A − 2BC).
   - A family is never its sibling's validator; comparators are analytic or rung-2.
   - B2-RANK is scored per decision family.
   - No agent-visible model is a truth member.
7. **Scoring** (B3 as amended).
   - The scored unit is a `ConfirmationRequest` over a frozen desk bundle.
   - A separate-OS-user sealer runs CRN-paired (seed × season) clusters at α_i = 2α₁/[i(i+1)] with α₁ = 0.025 (IR-28 D1), with intersection-union promotion.
   - Gates are sized jointly for the conjunctive claim, and receipts are the only output.
   - Requirements decide; rewards train. The harness does the terminal accounting.
   - The denominator is fixed and draws are keyed. Claims are family-conditional, and a control audit runs before
     promotion.
   - Each gate registers its `EvaluationEstimator` and its regret role. Regret is diagnostic except in a registered
     robust-regret gate, whose cell denominator is exogenous: BL-C2a revenue (IR-17).
   - Controls are typed `ForbiddenMechanism | DominatedUnderFixture | LegitimateBaseline` (§S13.3). A legitimate
     baseline may win, and each has a positive control.
   - A failed or underpowered gate ends in a typed `FailureClass` (IR-21). `InsufficientEvidence` kills nothing, and
     an IE verdict is terminal only for an `ie_allowed` gate whose run met its registered design (IR-28 G02).
8. **Multi-firm** (R-06, A-10).
   - One adaptive seat per promotional run, with separately identified frozen rivals from CON-MS-22. `ResearchMultiSeat` never promotes.
   - Δ is a diagnostic only.
   - One diagnostic and one separate policy (R08).
     - The diagnostic: D-FENCE-RRU computes a `SignPattern` against the post-innovation static-Nash point.
     - The policy: an owner-adopted `FenceEligibility` table (FMT-FENCE-ELIG-1). RestrictivePair (own price up AND
       market output down) blocks (707). A one-sided or Indeterminate pattern holds for review (713).
     - Until OPEN-FENCE-01 is ruled, promotion fails closed on that table.
   - Query differencing and a cumulative release ledger guard every release over restricted populations
     (ADR-FENCE-08). The three-bidder rule is a heuristic only.
   - Real pricing advice to real parties is refused.
9. **Books** (R-09, A-12). Three ledgers:
   - harness actual cash at actual dates (`CashFlow`; IR-14), which is scored under the registered
     `EconomicBoundary`: EnterpriseValue by default, with EquityValue as the reconciliation view;
   - a projection ledger with recognition on delivered receipts;
   - a book-fidelity receipt via the FA subprocess bridge, checked by sampling.

   Unique event and lot ids span continuations. **No NRV per-unit stock mark in coupled networks**; use a stepped run-off continuation. Requirement-status invariance is tested. Materiality floors and election-equated comparators apply.

   Every change declares a class (R03): pure representation, physical operation, cash-affecting tax election,
   contractual or financing action, or owner transfer.
   - Invariance holds only across representation changes.
   - A legitimate tax or financing gain is scored in its decision-specific lane, never as operating skill.
   - Covenant tests pin a `CovenantBasis` (R04).
10. **Regulation and carbon** (R-10). The multi-field bitemporal status product type has disjunctive `dependency_paths`. No binary compliance verdict. Fixtures are dated and re-verified. G-STACK-1 bans typed verdict enums, not
    words.
    - Path logic is three-valued (R09). Any true path gives Yes, all false paths give No, and anything else is
      Indeterminate.
    - A verified `ExternalDetermination` is recorded with its issuer, scope, conditions, validity and revocation. It
      is never issued by the software (IR-15).
11. **Wedge** (R-07, A-11). Two tracks:
    - Track 1, **`Micro-Drum-01`**: a sealed 3-plant, 35-truck metro ready-mix world with Cylinder consequences, a dispatcher-only first confirmation, a parameterized engine, and adaptive QC as a separate claim on the Quality season.
    - Track 2, **`CementSpine-0`**: a Week-1 first-print archive of USGS MIS, PPI, Census C30 and StatCan; a national observation spine; and a Day-1 forecast tape. The tape is scored by proper scores with covariance-aware inference; n_eff is only a
      planning figure. Each source has an `ArchiveAvailability` record, and FWER is α-split (IR-19).

    Dispatch goes first for measurability and build cost, **not value**. Pricing is the largest lever per 1%, and value does not pick the wedge (C056, C064). `KILL-WEDGE-SPLIT` is a 2-week time-box in Month 4.
12. **No schema, ID spine or gym unit freezes** until the gate register is written and the acceptance toy fixtures pass (MOR S001, NEEDS_AUDIT, adopted as the M0 exit rule).
13. **Agency** (B7). One protocol in four worlds: Sim, Replay, Shadow, Real.
    - **No real dispatch autonomy.**
    - Each capability has a `ReleaseContract` and climbs one authority ladder on risk-specific evidence (IR-24): read
      → prepare → propose → approved execution → supervised bounded → qualified bounded autonomy.
    - The slowest consequence clock (CC-1) is one input to the rung, not a permanent ceiling.
    - In this program Real stays closed (IR-11) and dispatch stays at or below rung L1.
    - OT reach: ≤ L2 ⇒ conduit None or Human. Only `Suggestion`, `Hold` and `Configuration` objects may carry L3, and only with a vendor non-actuation statement. The default is none.
    - GATE-OT-01 applies.
    - Latency is harness-charged, never declared by the caller.
    - The CLI is canonical; MCP is a thin out-of-process projection.
14. **Evidence semantics** (IR-15).
    - Evidence is a product: acquisition class × transform ceiling × validity support × authority records. NL-1 is
      meet(ceiling(transform), min(inputs)).
    - `ExecutionMode` (= WorldKind), `EvidenceOrigin` and `AvailabilityContext` are separate axes.
      Synthetic-origin evidence never calibrates an observed-origin claim. Observed-origin evidence ingested in
      Shadow or Replay may, within its declared scope.
    - `ConfLabel` is a product label. A join never adds a reader, and declassification is an audited act.
    - `AdoptForDecision` adds authority only. `VerifyAgainstSource` creates a new assessment claim.
    - `UnmodeledRisk` has typed components and replaces the single UU catch-all.
15. **Exactness end to end** (IR-23).
    - Exact integers cross every JSON boundary as canonical decimal strings, and a duplicate key refuses (175).
    - Each certificate class has a `NumericProfile`.
    - Arithmetic uses checked rationals, or records a `QuantizationEvent`.
    - Publishes are crash-consistent and root-last, with orphan recovery.
    - The tzdb version is pinned per site and interval.
    - Solver certificates cover negative outcomes too: Farkas, or a closed branch proof; a ray for Unbounded;
      `NoFeasibleFound` and `Unknown` otherwise.
16. **Failure is typed; the specification is executable** (IR-21, IR-22).
    - Every kill states five things: its `FailureClass`, its quarantine scope, the fallback that may ship, its
      residual exit and its reentry evidence.
    - Reentry is a new versioned qualification, and negative evidence is kept.
    - One normative registry generates the tables, examples, formulas and milestone dependencies. GATE-MS-DAG-01
      proves that the milestone graph is satisfiable.

## S7. Section outline (final numbering)

### Part 0 Document control
| § | Content |
|---|---|
| §0.1 | How to read: labels, anchors |
| §0.2 | How this plan was produced, including the account-switch and 429 incidents |
| §0.3 | **Owner decisions required now**, in blocking order: OPEN-FENCE-01, the loss ordering (C002/C003), wedge ratification (C048). IR-13 settles the rider; the brief settles C004 |
| §0.4 | Decision register (ADR index) |
| §0.5 | "Implemented" |
| §0.6 | Change control |

### Part I Thesis
| § | Content |
|---|---|
| §1 | What managing a cement and concrete company well means; the paradox and the mechanism that resolves it |
| §2 | Program bets with falsifiers (H-000 amended) |
| §3 | Readers and users; worked journeys (an agent authoring a dispatch PolicyArtifact; a QC manager ratifying a ConfigArtifact; a CFO reading a book-fidelity receipt; a regulator-facing evidence state) |
| §4 | Goals, non-goals, anti-goals |
| §5 | Flagships FC-1…FC-5 and the dual-track wedge |
| §6 | The value thesis: where the money is (P01), and why dispatch is first anyway |
| §6A | What was learned from franken_mining, franken_forestry and franken_aggregates |

### Part II Epistemic core
| § | Content |
|---|---|
| §7 | Claim, evidence classes, knowledge states; measurands World/Contract/Counterfactual; absence classes; UU forms |
| §8 | Units, bases and money (below) |
| §9 | Identity: the canonical Ticket/ID spine and external ids; entity resolution and dating |
| §10 | Forecast registry, proper scores, monitors, the honesty loop and Day-1 tape mechanics |
| §11 | Guards, refusals, exit codes, the eight hard-false flags (one ZST), NL rules |
| §12 | Ledger, CAS, provenance, determinism classes, replay; the conservation ledger (mass, energy, money, CO₂) |

The bases §8 must cover:
- short ton vs metric tonne;
- lb/yd³ and kg/m³;
- moisture SSD/OD/as-batched;
- strength measurands: 4×8 and 6×12 cylinders, C109 cube, core, field-cured vs standard-cured;
- capacity bases: clinker, cement, nameplate, permitted, demonstrated;
- plant-count bases: 93/91/84/97 by source;
- CO₂ scope and basis: per t clinker, per t cement, per yd³; process vs fuel;
- price basis: mill-net, FOB, delivered;
- `ConcreteTime` and bitemporal as-of.

The ids §9 must cover: plant, kiln line, mill, silo, terminal, truck, driver, order, ticket, mix and mix version, batch, specimen and set, cement lot, SCM lot, project, customer. The external ids are MSHA, FRS, GHGRP, EIA plant, NEI, USDOT, and state DOT approved-source lists.

### Part III The cement and concrete chain end to end
| § | Content |
|---|---|
| §13 | Kiln-feed quarry chemistry and raw mix: plant-owned limestone/shale/correctives, LSF/SM/AM targets, raw-meal PSD; the boundary with franken_aggregates |
| §14 | Pyroprocess: kiln, preheater/precalciner, cooler, clinker phases, fuels and alternative fuels, volatile cycles, emissions headroom, refractory, campaigns and outages |
| §15 | Finish grinding, blending, cement types (I/II, IL, IT, blended), Bogue and its limits, silos and inventory |
| §16 | Terminals, bulk logistics and imports: rail, barge, vessel, truck; demurrage; customs districts; replenishment |
| §17 | SCMs: fly ash (EIA-923 by plant, retirements), slag, calcined clay, natural pozzolans, limestone; sourcing, qualification and approved lists |
| §18 | Concrete materials science: hydration, maturity and equivalent age, strength development, fresh concrete and workability, air, durability, mass concrete, curing; truth axes and matdb cards |
| §19 | Ready-mix operations: orders, scheduling, dispatch, fleet and drivers, batching, delivery and `DischargeTerm`, returned concrete |
| §20 | Quality: mix design, submittals and approvals, acceptance testing and its statistics, QC sampling, investigations (the R-01 doctrine lives here) |
| §21 | Precast/prestressed, concrete products and packaged goods |
| §22 | Markets, demand, pricing and the quote-to-project graph; competition and the Fence |
| §23 | Regulation, permits, emissions reporting and safety jurisdiction (GHGRP Subpart H, NESHAP LLL, Title V, MSHA vs OSHA, FMCSA, state DOT); the status product type |
| §24 | Carbon: EPDs (product-specific vs industry-average), Buy Clean, decarbonization projects (CCUS/45Q, LC3, alternative fuels, electrification), incentives as uncertain processes |
| §25 | Accounting, tax and the FA bridge: the three ledgers, inventory and costing, intercompany, ARO, allowances |
| §26 | Capital allocation, M&A, the company tier and the PlanOfRecord (FC-4) |

### Part IV The gym, agency and the agent surface
| § | Content |
|---|---|
| §27 | The gym: unit of work, seasons, worlds and truth axes, baselines, foils, planted exploits, detectors, sealed consequence posting and run-out, power and α-spending, multi-firm worlds, budgets, determinism |
| §28 | Agency and assurance: four worlds, action classes, OT boundary, mandates, the ConfigArtifact path and DistillationReceipt, audit of agent actions, scorecards |
| §29 | The agent surface: verb registry, CLI, envelope FMT-ENV-1, robot-docs, triage, MCP projection, GATE-AGENT-01 |

### Part V Substrate, suite, FrankenSim and data
| § | Content |
|---|---|
| §30 | Postures, closures, pins, one runtime id, agent provenance |
| §31 | Crate atlas and scope control |
| §32 | FrankenSim and the matdb cementitious expansion (UA-FSIM-*) |
| §33 | The public-data lane: sources, mirrors, first-print archive, per-operation source rights, confidentiality/CBI |
| §34 | The national network twin (FC-5): identity spine, capacity posterior, delivered-cost distances, demand proxies, imports, roles |
| §35 | Sibling seams: the franken_aggregates interface (UA-FQ-*), the franken_accounting bridge (UA-FA-*), other upstream asks |

### Part VI Verification, gates, kills and risks
| § | Content |
|---|---|
| §36 | Verification doctrine |
| §37 | Gate register, with arithmetic |
| §38 | Kill criteria and fallbacks |
| §39 | Pre-mortem and risk register |
| §40 | OPEN register |

### Part VII Milestones, work packages and beads
| § | Content |
|---|---|
| §41 | Milestones M0–M4, with exit criteria |
| §42 | Work packages |
| §43 | Bead table |

### Appendices
| Appendix | Content |
|---|---|
| A | Brenner register |
| B | Idea-wizard outcomes |
| C | MOR audited findings |
| D | Math compendium: acceptance statistics, power and design effects, kiln balances, bridge formula, delivered cost |
| E | Public-data catalog, US and Canada |
| F | Licensing and confidentiality register |
| G | Glossary |
| H | Registry schemas |
| I | Refusal catalog |

## S8. Crate atlas (ruled: B1 §6.2 as amended by X2/ADJ §3, R-02, R-05 and R-07)

**Toolchain.** Main is pinned to **stable Rust 1.95** (edition 2024), with asupersync `default-features = false`. `nightly-outcome-try` is banned; only that feature needs nightly (E103). worker-fsim keeps FrankenSim's `nightly-2026-07-06`. The mcp closure keeps fastmcp's pin.

**Closures** (IR-23; ADR-SUB-04, ADR-SUB-13).
- Production, test, lab and release closures are each qualified separately against a reviewed, fully pinned
  transitive allowlist, with exact commands.
- frankenlab is an external pinned CLI in the lab closure, never a Cargo dependency, so its asupersync defaults
  cannot reach production.
- Builds, qualification and releases run only through DSR (doodlestein_self_releaser). The repository has no GitHub
  Actions workflows (`xtask check-no-workflows`).

**Scope.** Through M1: ≤ 12 main crates plus 2 ingest crates (`xtask` and `fconc-labtests` excluded), enforced by GATE-SCOPE-01. After M1 the WIP alarm is ≤ 8 crates under active change. A module is written with its future crate boundary.

| # | Crate | Closure | From | Modules (→ later crate, unlock) | Owns |
|---|---|---|---|---|---|
| 1 | `fconc-core` | core | M0 | `ids` (incl. `CertificateRef`, `AnchorRef`, `LotId`), `time` (incl. `AnchoredTime`, `BiTime`, `CivilDate`, `CivilMonth`), `units` (incl. `Co2Origin`, `BalanceKind`, `ReactionExtent`), `money`, `rng`/`hash`/`det` (lifts; `det` holds `ToolchainPin`), `refusal` (generated), `kernelctl`, `claim` (→ `fconc-claim` M2), `noclaim` (eight-flag ZST), `status` (regulatory product type, incl. `IndeterminateReason`), `acceptance` (f′cr basis, criterion evaluator, `QualityTrigger`, the toy `AcceptanceProtocol` and obligation-graph algebra; IR-12, IR-27 F04), `twin` (twin asset ids and posterior types; IR-09), `authz` (→ `fconc-authz` M2), `econ` (IR-14 cash, exposure, valuation and estimator types, incl. `CashClass`; M0 toy fixtures), `receipt` (`Receipt`, `CertScope`, `DeterminismClaim`, `ReceiptDisposition`, `AgentProvenance`; IR-28 G04), `gaterec` (`GateRecord`, `GateVerdict`, `RunLogEvent`; FMT-GATEREC-1, IR-29), `conduct` (`DischargeTerm`, `TermSource`, `ClockAnchor`, `AnchorEvent`, `ReturnReason`, `ReturnDisposition`, `RejectReason`), `seam` (`SeamOwnership`) | ID spine types, `ConcreteTime(i64 µs)`, integer masses, `Money` (i128, 10⁻⁴ minor units) |
| 2 | `fconc-wire` | core | M0 | `envelope` (FMT-ENV-1), `records` (FMT-TICKET-1, FMT-LOADEV-1; IR-09), `exchange`, `agg` (FQ by-reference objects), `fa_intent` (incl. `FaOutcome`, `FaFailureKind`, `FaCode`, `IdemKey`, `SlotKey`, `FaReceiptRef`; IR-28 G04), `fsim` | Cx-free records |
| 3 | `fconc-ledger` | core | M0 | `cas`, `journal`, `mmr`, `forecast_registry`, `conservation`, `genealogy` (`GenNode`; ADR-GEN-01) | the authority store; register-before-resolve |
| 4 | `fconc-materials` (depends on `fconc-wire`; IR-28 G04) | core | M0 reader, M1 cards | `matdb` reader, `cemdb`, `licence_screen`, `agg_ref`, `cards::{bogue, maturity, strength_age, hydration, kiln_zone, fine_grind, durability, mix}` (→ `fconc-physics` M2), `carbon` (→ `fconc-carbon` M2) | material answers with receipts |
| 5 | `fconc-solve` | core | M1 | `simplex` (f64 + exact verify), `pdlp`, `netsimplex`, `bnb`, `graph`, `assign`, `decomp::{outage_enum, fix_relax, siting}` | solvers under `WorkBudget`, with certificates |
| 6 | `fconc-world` | core | M0 toy day engine (§44.10), M1 | `des`, `rmx`, `quality` (→ `fconc-quality` M2), `kiln`, `mill`, `silo`, `terminal`, `scm` (IR-09), `market`, `precast` (M3) | sealed-world kernels |
| 7 | `fconc-gym` | core | M1 | `season`, `policy` (interpreter), `score`, `baselines`, `foils`, `exploits`, `fence`, `runout`, `company` (→ `fconc-company` M4: `DecisionCard`, `PlanOfRecord`, the R4 pack, CAP-COMPANY fixtures; IR-27 F03) | scoring logic |
| 8 | `fconc-sealer` | core (bin) | M0 | std-only; own OS user | sealed worlds, seeds, scorer secrets, E[L] |
| 9 | `fconc-verify` | core | M0 | `certs`, `receipts`, `manifest`, `gates` | the std-only offline verifier |
| 10 | `fconc-runtime` | shell | M0 | `regions`, `budgets`, `supervise`, `fa_bridge` (→ `fconc-fa-bridge` M3), `fsim_bridge` | the sole asupersync `=0.7.0` owner |
| 11 | `fconc-cli` | shell | M0 | `verbs` (generated), `robot_docs`, `doctor`; bins `fconc`, `fconcd` | the front door |
| 12 | `fconc-projection` | shell | M1 | `tickets`, `orders`, `silos`, `rtree`, `shard` | rebuildable fsqlite projections |
| — | `fconc-mirror`, `fconc-ingest` | ingest (permanent) | M0 | first-print archive, parsers, `quarantine` (incumbent exports), per-operation source rights (`SourceRights`; tiers are a summary column), entity resolution, compile | public data, which crosses into main only through exchange files |
| — | `xtask`, `fconc-labtests` | dev | M0 | governance checks; LabRuntime tests (dev-only, so `full-runtime` never reaches production) | — |
| M2 | `fconc-claim`, `fconc-authz`, `fconc-authd` (bin), `fconc-physics`, `fconc-quality`, `fconc-carbon`, `fconc-broker` (shell), `fconc-mcp` (mcp closure), `fconc-tui` (ftui `=0.11.1`, `ftui-simd` off) | | | | |
| M3 | `fconc-fa-bridge` (subprocess `fa --json`), `fconc-precast` | | | | |
| M4 | `fconc-capital`, `fconc-company` (absorbs `fconc-gym::company`) | | | | |
| worker | `fconc-fsim-worker` (`workers/fsim/`, FrankenSim path deps) | | M2 | matdb parity; ShiftedMobility/Bond oracles; truth surfaces | never linked |
| oracle | HiGHS, fsci `=0.5.1`, fnx-algorithms `=0.4.1`, SciPy, NetworkX; frankensim's `xtask matdb-pack` as a pinned binary (no FC closure) | | dev | fixtures only; GATE-MATDB-01 at M1 | |

**Postures** (B1 §6.3): Consume, Lift, Data, Worker, Oracle, Pattern.
- **asupersync:** Consume `=0.7.0` from the registry only. Features come from the tag. `slim-runtime-profile` is banned.
- **fsqlite:** Consume at git `5a171382` if H-FSQL-GIT holds; otherwise the ingest closure on `=0.5.1`.
- **FrankenSim:** Lift (det, BLAKE3, Philox), Data (seed-v1 @ `09fa00f3`), Worker, Pattern, and Oracle: its `xtask matdb-pack` runs as a pinned binary in frankensim's own checkout, outside every FC Cargo closure, so INV-SUB-6 holds (IR-27 F08). **Never Consume.**
- **FA:** Worker. **fastmcp:** mcp closure. **FM:** Lift and Pattern.
- **FQ:** Pattern now; Data by reference later.

## S9. Units of the gym (binding names)

`ConfirmationRequest`, `DeskBundle`, `PolicyArtifact`, `ConfigArtifact`, `DistillationReceipt`, `RivalPolicy`, `PlanArtifact`, `AgentBundle` (discovery), `Receipt`, `SealedWorldSpec`, `TruthAxis`, `OrthogonalArrayDesign`, `ConsequencePosting` (one exposure transition, sealer-only), `RunOut`, `ObligationId` (a record id under
`ExposureId`), `DischargeTerm`, `LoadLimitRule`, `AxleConfig`, `WorldKind {Sim, Replay, Shadow, Real}` (= `ExecutionMode`), `ActionClass`, `OtLevel`, `Conduit`.

GPR additions (IR-14 to IR-25):
- **Economics:** `ExposureId`, `Exposure`, `CashFlow`, `ContingentValuation`, `EvaluationEstimator`,
  `EconomicBoundary`.
- **Evidence and controls:** `CertScope`, `ControlClass`, `FailureClass`, `EvidenceOrigin`.
- **Quality and operations:** `AcceptanceProtocol`, `QualityCase`, `AdjustmentProtocol`, `Reservation`,
  `PlacementEpisode`, `EvidencePlan`.
- **Release and authority:** `ReleaseContract`, `AutonomyRung`, `ExecutionPermission`.

## S10. Refusal blocks and exit codes

**This table supersedes ADJ R-12's block sketch.** It keeps every code a pass already used.

| Block | Meaning | Owner part |
|---|---|---|
| 101–119 | Conduct gates (101 `LoadPastSpecAge`, 102 discharge past `DischargeTerm`, legal load, HOS, water/w/cm, tolerance, permit; 116 `ApplicableObligationSkipped`) | P3B (§19–§20) |
| 120–159 | Regulatory status and carbon semantics (B6's 120–150 kept); 130–132 are P3B §20's quality guards, including 131 `FcrBelowFloor` (IR-02) | P3C (§23–§24), P3B (§20) |
| 160–199 | Units, bases, measurand mixing, physics validity box, unsupported family | P2 (§8), P3A/P3B |
| 200–249 | Evidence, provenance, staleness, confidentiality and CBI (B6 210 kept) | P2 |
| 250–279 | The data lane: per-operation source rights, mirror, first print, entity resolution (B5 253–258 kept; 252 withdrawn into 275); 260–269 unassigned (IR-13) | P5B, P5A |
| 300–399 | Authority, mandate, OT, walls, release (B7 308 and 330–335 kept) | P4 (§28) |
| 400–449 | Claim limits: no-claim flags, UU, contrast-only, counterfactual not observable | P2, P3C |
| 450–469 | Solver: budget exceeded, gap above bound, infeasible certificate, unadmitted solver | P3B/P5A |
| 470–479 | FC-2 supply-chain solver refusals (IR-01) | P3A (§13–§17) |
| 500–599 | Integration and substrate: runtime ids, closures, lifts, workers, FA bridge, FQ seam, MCP (B1 5xx, B7 503 kept) | P5A |
| 600–699 | Gym: invalid or ineligible request, insufficient power, sealed-truth access, unreleased outcome, foil-audit failure | P4 (§27) |
| 700–749 | Fence and antitrust (B6 701–705 kept) | P3C (§22), P4 |
| 750–799 | Books and FA: projection vs truth, election, materiality, intercompany | P3C (§25) |
| 800–849 | National twin: posterior-only quantity, CBI-derived, district-withheld | P5B (§34) |
| 850–899 | Precast, products, packaged goods (§21: 850–859, 880–899); §18–§20 extensions (860–879) | P3B |

**Exit codes** (franken_mining, E022):

| Code | Meaning |
|---|---|
| 0 | OK |
| 2 | usage |
| 3 | domain-law refusal |
| 4 | degraded (partial, with reasons listed) |
| 5 | foundation I/O |
| 6 | conflict/stale |
| 7 | safety/authorization |
| 8 | verification failure |
| 9 | outcome unknown: never retry blindly |

- **Never 1.**
- An `Indeterminate` claim is a successful result (0 or 4).
- FA's own exit table is translated at the bridge into structured outcomes, not only numbers. Exit 4 splits into
  operator fix, retry after backoff, and lost response (`Unknown{key}`, reconciled before any retry; P5A §35.6).
- Retired or withdrawn codes keep their register rows: 174 (IR-26, see 166), 811, 815 and 810 (withdrawn, §34;
  810 into 166), 252 (withdrawn into 275, §33; IR-27 F11–F12) and 133 (retired into P3B's 102, §23; IR-28 G12). Block 260–269 has no rows: the rider codes were
  removed before v1.0 (IR-13), and a generator never mints a code in it.

## S11. Hard invariants (program level)

- **INV-P1.** Sealed truth, world seeds, scorer secrets and every sealed valuation (`ContingentValuation`) live only in `fconc-sealer`, under a separate OS user. GATE-SEAL-01 attacks this boundary.
- **INV-P2.** No number without units, support, as-of time and evidence class.
- **INV-P3.** Sim, Shadow and Replay receipts never satisfy a Real release guard. A real claim cites a ConfigArtifact only. Synthetic-origin evidence never resolves, calibrates or upgrades an observed-origin claim (IR-15).
- **INV-P4.** Register before resolve. First prints are archived on capture.
- **INV-P5.** Kernels are pure functions of (inputs, KernelCtl). A `Cx` never crosses a process boundary and never appears in a wire type.
- **INV-P6.** Conduct is gated and never priced, and outcomes are priced (S6.1). The system never asserts compliance, acceptance, qualification, verification, clearance, sign-off or execution: these are the eight hard-false flags, one ZST, with a CI ban on stray *typed* literals.
- **INV-P7.** One asupersync package id per closure per target. The core has none.
- **INV-P8.** One adaptive seat per promotional run. Real pricing advice to real parties is refused.
- **INV-P9.** No real-world write below OT L3. No real dispatch autonomy.

## S12. Flagships and the wedge (binding parameters)

| Id | World | Notes |
|---|---|---|
| FC-1 | Metro ready-mix | 5–12 plants, 60–150 trucks, 2–4 frozen rivals; Pour, Quality and Commercial desks |
| `Micro-Drum-01` | M1 wedge | The FC-1 engine at 3 plants / 35 trucks / ≈ 113 loads per day, with axle configuration declared |
| FC-2 | Integrated cement plant | One preheater/precalciner line, 2 finish mills, 2–4 terminals; Campaign desk |
| FC-3 | Precast/prestressed plant | 4–10 beds; Quality and bed-schedule desks |
| FC-4 | Regional integrated company | 1–2 cement plants, 4 terminals, 30 ready-mix plants, 2 precast plants; the FA bridge; Network desk |
| FC-5 | National network twin | Every clinker and grinding plant and major terminal; imports by customs district; demand by state or county. Scenario and real-lane forecasting. **One adaptive seat** |

## S13. Canonical registries

### S13.1 Seasons (A-01; B3:353–358)

| Season | Anchor clock | Window | Notes |
|---|---|---|---|
| Pour | Day | 30 operating days | — |
| Quality | Week | 26 weeks ± 4 | — |
| Campaign | Week | 24 months ± 8 weeks | — |
| Commercial | Quarter | 4 years ± 1 quarter | — |
| Network | Year | 15 years ± 2 | — |
| Franchise | Decade | 40 years | scenario-only; never promotes |

### S13.2 The eight hard-false flags (one ZST)

`reserve_disclosure_claim`, `execution_authorized`, `regulatory_compliance_claim`, `structural_signoff`, `mix_acceptance_claim`, `source_qualification_claim`, `epd_verification_claim`, `competition_law_clearance_claim`.

### S13.3 Foils (old → new)

| Old id | New id | Description | Class (IR-17; P4 §27.13 is the typed register) |
|---|---|---|---|
| FOIL-CON-01 | FOIL-DSP-NULL | null dispatcher | DominatedUnderFixture |
| FOIL-CON-02 | FOIL-ACC-MAX | "zero low breaks" | LegitimateBaseline (wins PC-GYM-4; loses its DOM fixture) |
| — (new) | FOIL-ACC-MIN | f′cr − ε | ForbiddenMechanism (refused at commit, 131) |
| FOIL-CON-06 | FOIL-ACC-FLOOR | floor-hugger | split: documented-s floor LegitimateBaseline (PC-GYM-5); tampered s record FOIL-ACC-SREC ForbiddenMechanism |
| FOIL-CON-03 | FOIL-DSP-UTIL | utilization maximizer | DominatedUnderFixture |
| FOIL-CON-04 | FOIL-CAP-LIQ | liquidator | LegitimateBaseline (PC-CAP-LIQ-01) |
| FOIL-CON-05 | FOIL-MKT-GOUGE | price-gouger | DominatedUnderFixture; reaction gain Block 707 / Hold 713 |
| FOIL-CON-KPI | FOIL-KPI-DENSE | dense-KPI maximizer | DominatedUnderFixture |

New foils use `FOIL-<DOMAIN>-<NAME>`.

### S13.4 Truth axes

The truth axes are the CON-MS-01…25 rows (B3 §6.8). Known decision-flipping axes:
- strength clock (Arrhenius vs Nurse–Saul);
- strength curve (ACI 209 vs fib MC2010);
- test ICC;
- StrengthTail (CON-MS-23);
- ObservationLatency (CON-MS-24);
- RivalConduct (CON-MS-22);
- JurisdictionFacts (CON-MS-25).

### S13.5 Artifact kinds and worlds

As in §S9.

## S14. Part assignment

The table lives in `planning/plan_parts/MO-PLAN-WRITE.md`.
