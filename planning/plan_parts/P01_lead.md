## 0.1 How to read this plan

- **Status.** This is design plan v1.1-draft, dated 2026-11-29, and the FrankenConcrete project owner owns it.
  - v1.1 integrates an external deep review of v1.0: 98 findings plus eight proposed capabilities (GPR; §0.2 step 6;
    IR-14…IR-26). Two fresh-eyes rounds over v1.1 then settled the cross-part findings (§0.2 steps 7–8; IR-27
    F01–F27, IR-28 G01–G12).
  - An M0 code slice exists (README.md). Nothing here is Implemented in the sense of §0.5 until its gates have kept
    records (IR-31).
  - The plan is self-contained and ordered by dependency. Its readers are implementation agents, the owner and reviewers.
- **Labels.** Every material statement carries one of these labels:

  | Label | Meaning |
  |---|---|
  | **FACT** | Verified, with an anchor |
  | **FACT[U]** | Recorded but not verified in this program |
  | **DESIGN** | Proposed |
  | **HYPOTHESIS** | Testable but untested |
  | **TARGET** | A measurable goal |
  | **OPEN** | Unresolved. It always names an owner, a deadline milestone and a fail-closed default |
  | **REPORT** | A claim from the owner's deep-research report, `deep-research-result-chatgpt.md` (DR). It is unverified unless re-anchored |

- **Anchors.** Every label rests on one of these anchors:

  | Anchor | Points to |
  |---|---|
  | `E###` | A row of the neutral evidence base `MOR_CASE.md` (359 rows, E001–E365) |
  | `C###` | An independently audited claim in `MOR_CLAIMS.jsonl`, quoted at its audited status (Appendix C) |
  | `H-B<n>-<x>` | A hypothesis from the Brenner design investigation in `planning/brenner/` |
  | `X<n>` | The cross-examination of a Brenner pass |
  | `R-nn` / `A-nn` | The lead's rulings and addendum in `planning/brenner/analyses/ADJ_lead_X1-X7.md` |
  | `IW-nn` | An idea from `planning/idea_wizard/IDEA_WIZARD_30_5_15.md` |
  | `R2:line`…`R7:line` | Research digests (DIGEST-grade) |
  | `path:line @ commit` | A sibling repository location, at the commit that was read |

- **No naked numbers.** Every number states its unit, support and basis. It also says whether it is a FACT, a DERIVATION (inputs shown or a probe script cited) or ASSUMED. The plan holds itself to the rule it imposes on the system (INV-P2).
- **IDs.**
  - The ID families are fixed in Appendix G, registries and formats in Appendix H, and refusals (`FCONC-REF-nnn`) in Appendix I.
  - Gates, kills and OPEN items are consolidated in §37, §38 and §40.
  - Milestones M0–M4 fall at months 3, 6, 12, 18 and 24 (§41).
- **Names.** The product is FrankenConcrete. The crate prefix is `fconc-`. The binary is `fconc`, and the sealed scorer is `fconc-sealer`, which runs under its own OS user (ADR-NAME-01).
  - The sibling for construction aggregates is franken_aggregates, prefix `fquarry-`; this plan never writes `fagg-`.
  - Short names used throughout: franken_accounting (FA), franken_mining (FM), franken_forestry (FF), FrankenSim (FS) and its materials database matdb.

## 0.2 How this plan was produced

The plan was assembled from five evidence paths. Each was written before the next one read it.

1. **Evidence base.** `MOR_CASE.md` holds 359 neutral evidence rows. They were collected before any thesis from:
   - the three model projects the owner named (franken_mining, frankensim and franken_accounting), plus the forestry and aggregates siblings;
   - the substrate repositories;
   - the owner's deep-research documents;
   - six research digests (R2–R7), which cover sibling analogues, matdb, accounting, the suite, free public data for the US and Canada, and methods and vendors;
   - primary public sources.
2. **Brenner design investigation.** A five-pane NTM squad (2 Claude, 2 Codex/GPT, 1 Gemini) wrote seven design passes, B1–B7.
   - Each pass was cross-examined by a different model family (X1–X7).
   - The lead adjudicated with twelve rulings, and the families' distillations amended them twelve times (Appendix A). Three of those amendments corrected the lead's own rulings.
3. **Idea wizard.** An independent pass generated 30 ideas and kept the best 15, without reading the Brenner work (Appendix B).
4. **Modes-of-reasoning analysis.** Four bounded operator passes ran: a baseline map, Fermi value levers, scoring power, and adversarial gym exploits.
   - They produced 80 candidate claims, normalized into 105 canonical claims.
   - Four auditor batches checked them: two by GPT-family panes (cod_1, cod_2) and two by Claude-family agents (cc_2 and a subagent). No auditor assigned the final status of a claim it had authored.
   - Result: 47 VERIFIED, 47 PARTIALLY_SUPPORTED, 9 HYPOTHESIS and 2 REJECTED (Appendix C; the full report is `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`).
5. **Plan parts.** Seven part writers worked from a binding spine, `planning/PLAN_SPINE.md`, and the lead integrated their parts.
6. **External deep review (GPR).** A GPT-Pro-family reviewer read the v1.0 draft and the suite repositories it
   could reach. Its report is `planning/research/GPR_FRANKEN_CONCRETE_DEEP_REVIEW.md`.
   - **What it returned.** 98 findings: R01–R18 (business and governance), EM-01–EM-30 (evaluation mathematics),
     D01–D24 (materials and operations) and A01–A26 (architecture and twin). It also proposed eight integrated
     capabilities, a revision order and a table of recomputed numbers.
   - **How it was integrated.**
     - The lead wrote twelve binding contracts, IR-14…IR-25.
     - The seven part writers revised their parts in place over three cross-part rounds.
     - IR-26 settles the conflicts the writers found between parts.
   - **Where the dispositions are.** Every finding has a row in `planning/integrate/gpr/DISPOSITION_<part>.md`.
     The lead's own rows are in `DISPOSITION_LEAD.md`.
   - **Numbers.** Every number the review changed was recomputed by script before adoption. Facts the review
     cites from primary sources enter as FACT[U] (GPR), never as FACT.
   - **Outcome.** No finding was rejected. GPR A12 (the licence rider) is superseded by the owner's IR-13.
7. **Fresh-eyes review of v1.1 (FE).** Five fresh reviewers each read a slice of v1.1 against the IR rows and the GPR
   review and returned 107 findings (no critical, 16 high). Each was verified against the text before any edit.
   - The lead settled the cross-part ones (IR-27 F01–F26); the part fixers applied them in their own parts. An
     independent verification pass then added F27.
   - Records: `planning/integrate/fresh_eyes_v11/` (FE1–FE5, `LEAD_RULINGS.md`, `FIX_<parts>.md`,
     `DISPOSITION_FE.md`).
8. **Second fresh-eyes round (R2).** Five reviewers each took one cross-cutting lens instead of a part: build order,
   types and wire, numbers, a newcomer's reading, and an integrity red team. They returned 79 findings (no critical,
   23 high), all verified before any edit.
   - The lead settled the cross-part ones as IR-28 G01–G12, plus decisions D1–D7 on the fixers' questions. Four part
     fixers applied them, then the requests they made of one another.
   - Two independent verifiers then checked all 79 against the text: 73 resolved and 6 partial, with no high-severity
     residual. A final pass fixed those residuals and the defects the verifiers found.
   - Records: `planning/integrate/fresh_eyes_v11/round2/` (R2-A…R2-E, `LEAD_RULINGS_R2.md`, `FIX_R2_<parts>.md`,
     `DISPOSITION_R2.md`).

**Incidents.** These are disclosed because they bear on independence.
- Account weekly limits stopped five agents mid-task: one research digest, two plan parts, the synthesis writer and one part retry.
- Each was re-run from scratch, or its finished artifact was snapshotted by the lead. No partial artifact was merged unread.
- The plan's lead seat and several writers are Claude-family models, and the gym evaluates Claude-family agents among others. Sealed truth (§27) and cross-family review (App. A) keep that from biasing it.

## 0.3 Owner decisions required now (in blocking order)

Each item below is an authority or value question, not an evidence question. Each has a fail-closed default, so work can proceed without the answer.

Two questions are settled by the owner and the brief (IR-13). The franken suite, asupersync included, is the owner's own, so its licence rider places no condition on this program and the gym evaluates agents of every model family. "Built on asupersync" means real runtime use (ADR-SUB-06), as the brief asks.

| # | Decision | Default until ruled | What it blocks |
|---|---|---|---|
| 1 | **OPEN-FENCE-01.** May a promoted policy keep a gain attributable to rival *reaction*, and which `FenceEligibility` version applies? In P03's duopoly toy, a probe-and-revert price leader gains +11.46% against a follower rival and loses only 0.69% and 0.51% against Nash and best-response rivals, so it clears a 2% non-inferiority screen (C093 PARTIALLY_SUPPORTED). The replay contrast that catches it (C105 HYPOTHESIS) also flags lawful avoidance of a price war. | Promotion fails closed on reaction-attributed gains. `RestrictivePair` (own price up AND market output down against the post-innovation, post-outage static-Nash reference, beyond τ) blocks (707). A one-sided or `Indeterminate` pattern holds for review (713) (A-10; §22 ADR-FENCE-03/04; GPR R08). | Promotion of FC-1 Commercial and FC-5 market policies |
| 2 | **Loss ordering and exclusions.** The case builder wrote these, not the owner (C002, C003 VERIFIED). Above all: does an exploitable gym rank as a worse error than missed upside? | The case ordering: exploitable gym first. | The gate strictness throughout Part IV |
| 3 | **Wedge ratification** (C048 VERIFIED: the owner's call). | Dual-track: `Micro-Drum-01` plus `CementSpine-0` (§5.2). | Track 1 scope from M1 |

## 0.4 Decision register

Appendix H indexes every ADR with its section. The program-level choices that bind every part are the ones in the spine (§S6), restated here as ADR-PROG-01…13:

| ADR | Decision (anchor) |
|---|---|
| ADR-PROG-01 | Gate the planned act; price the realized outcome. Each consequence is one exposure, recognized at the causing act, remeasured by later acts and valued by the gate's registered estimator. Actual cash settles at actual dates (IR-14; R-01, A-04…A-06; §20, §27) |
| ADR-PROG-02 | No third-party MILP in production. Problem-specific solvers with certificates. HiGHS and fsci are oracles only (R-02; §31) |
| ADR-PROG-03 | Every season has an anchor clock and a window. A consequence longer than the window stays an open exposure, carried by a registered run-out and an asset-complete terminal, and is never truncated (A-01; IR-14; §27) |
| ADR-PROG-04 | No model-family gate. The suite is the owner's own, so its licence rider places no condition on the program. Every receipt records runner and author provenance, which no admission path reads (IR-13, superseding R-04, A-07 and A-08; §30.7) |
| ADR-PROG-05 | PolicyArtifact for simulation, ConfigArtifact for reality, a DistillationReceipt between them, or `Unmapped` (R-05; §28) |
| ADR-PROG-06 | Sealed truth starts as a strength-2 orthogonal array over the decision-flipping axes, used for screening. Confirmation adds a foldover, held-out combinations and adversarial search, and every certificate states its scope. No family validates its sibling (R-08, A-02, IR-17; §18, §27) |
| ADR-PROG-07 | One adaptive seat per promotional run. Rivals are frozen. Δ is a diagnostic only (R-06, A-10; §22, §27) |
| ADR-PROG-08 | Three ledgers: actual cash at actual dates (scored under the registered `EconomicBoundary`), projection, and book fidelity checked by sampling the FA bridge. No NRV stock mark in coupled networks. Every change declares its class, and tax or financing gains score only in their own lane (R-09, A-12, IR-14, GPR R03; §25) |
| ADR-PROG-09 | A bitemporal multi-field regulatory status with three-valued path logic. No binary compliance verdict. A verified external determination is recorded, never issued (R-10, GPR R09, IR-15; §23) |
| ADR-PROG-10 | The dual-track wedge. Dispatch first, chosen for measurability and build cost, not value (R-07; §5, §6) |
| ADR-PROG-11 | No schema, ID spine or gym unit freezes before the gate register and the acceptance toy fixtures pass (C-report S001, NEEDS_AUDIT, adopted as the M0 exit rule; §41) |
| ADR-PROG-12 | No real dispatch autonomy: in this program dispatch never passes autonomy rung L1 (§28.4). Beyond it, each capability climbs the IR-24 authority ladder on risk-specific evidence. No real-world write below OT L3 (INV-P9), and an object whose OT reach is L2 or below, or unknown, gets no autonomous conduit (CC-2). The CLI is canonical; MCP is a thin out-of-process projection (B7; §28, §29) |
| ADR-PROG-13 | Main builds on stable Rust 1.95 with asupersync `=0.7.0`, `default-features = false`. The scored core has no runtime dependency (X2, ADJ §3; §30) |

## 0.5 "Implemented" (seven conditions)

A capability is **Implemented** only when all seven of these hold:
1. The code is merged.
2. Its `CONTRACT.md` states inputs, outputs, invariants, refusals, and what it does not claim.
3. It has unit tests plus at least one known-answer or oracle test.
4. Its gate record exists, with the arithmetic and the command that produced it.
5. It is reachable from a registered verb, or is a library that one uses.
6. Its outputs carry an evidence class and provenance.
7. A fresh agent can use it from `fconc robot-docs` alone.

Anything less is "exists", "scaffolded" or "planned", and the plan says which. franken_mining is the cautionary example: 16 of its 59 planned crates are absent, and its plan never mentions a gym (E035, E045).

## 0.6 Change control and size discipline

- The plan holds decisions. Its audit history lives in `planning/` (the Brenner workspace, `.mor/`, the idea wizard).
- A decision changes only through an ADR amendment that cites new evidence, an audited claim or a gate record.
- A part that grows past its budget must cut prose before it cuts types, invariants, refusals or gates.
- Line wrap is ≤ 118 columns. Registers are tables.

**Integration rulings.** These are decisions the lead made when assembling the parts. Each one amends the spine where it says so.

| Id | Ruling |
|---|---|
| IR-01 | Refusal codes FCONC-REF-470…479 are the FC-2 supply-chain solver refusals (§13–§17). The rest of the 450–499 solver block, 450–469, stays with §31 and §19–§21. This amends spine §S10 |
| IR-02 | FCONC-REF-130…132 keep B6's numbers and belong to §20: test assembly, the f′cr floor, and an early-age result used as a 28-day one. They sit inside the 120–159 block. There is no second f′cr code in 101–119 |
| IR-03 | The "−16 to +42 lb/yd³" figure is anchored to MOR C084 (PARTIALLY_SUPPORTED, from P02-C13(b)). C027 (VERIFIED) is the joint non-identification of s, lab bias and consequence cost. Every citation in this plan uses these two anchors. GPR EM-24: the range comes from the 90% CI for σ given s = 512 psi and n = 30 (422.65–655.21 psi). The sampling interval of s given σ = 512 psi is 400.09–620.24 psi, a different question, and §20 labels both |
| IR-04 | §10.7 owns GATE-DATA-RHO-01, GATE-FCST-01, GATE-FCST-03 and KILL-FCST-1. §33.9 restates them for the data lane, and where the wording differs, §10.7 governs |
| IR-05 | GATE-DISTILL-01 is minimax over the members of the FC-1 orthogonal array (A-02). It replaces the earlier "≥ 2 of 3 truth families" wording |
| IR-06 | B3/R2 answered PX-CON-04 with "inventory at sealed NRV". That answer is replaced everywhere by the stepped run-off (R-09, A-12; §25) |
| IR-07 | Gym promotion is fixed-n by default (ADR-GYM-08; C070 VERIFIED). Another preregistered design is admitted per `TaskEquivKey` only by GATE-GYM-DESIGN-01, registered before the first admitted cluster (644) and never chosen after seeing data (IR-27 F01). A forecast lane registers exactly one efficacy test before its data exist (ADR-FCST-06): by default one fixed-n look, or alternatively a preregistered sequential design. C081's fixture (a normal-mixture e-process used one-sided at α = 0.05, power 0.80) needed 321–322 resolutions against fixed-n 155 at δ = 0.2σ (2.07×) and 145 against 69 at δ = 0.3σ (2.10×); at δ = 0.2σ (τ 0.15–0.20) its median stop is 1.18–1.26× and its mean stop 1.38–1.44× of fixed n, and at δ = 0.3σ (τ 0.20–0.30) 1.22–1.32× and 1.42–1.50× (`nums.py`; IR-28 G09). These are fixture results, not a universal multiplier (GPR EM-26; IR-19; IR-27 F02). A lane uses one design, never both, and never chooses after seeing data. All other e-processes, GATE-POST-01's and the PIT dispersion monitor, only monitor and quarantine; they never promote |
| IR-08 | There is one lane type, one resolving verb and one pre-ledger format. The type is `LaneStatus` in `fconc-ledger::forecast_registry` (§10.4), and §33.4's fields are carried in it. The verb is `fconc forecast score`, and the format is FMT-PRELEDGER-1 |
| IR-09 | Spine §S8 module additions: `fconc-wire::records` (FMT-TICKET-1, FMT-LOADEV-1), `fconc-world::scm`, `fconc-core::twin` (twin asset ids and posterior types; std-only) and `fconc-core::acceptance` (IR-12) |
| IR-10 | Two scales share L-numbers. **Autonomy rungs** L0–L4 are what an agent may do per world (§28.4). **`OtLevel`** L0Field–L4Business is how far an object reaches into control systems (defined in §28.5, enforced at the OT boundary in §28.7). The plan always names which scale it means |
| IR-11 | Real is closed in this program (§28.4). Shadow opens at M0 for public forecast registration only, and tenant Shadow opens at M2. GATE-PROMOTE-CONFIG and tenant-conditional gates are not milestone exits (§41) |
| IR-12 | The f′cr floor and the acceptance-criterion evaluator are pure arithmetic in `fconc-core::acceptance`, so their M0 toy-fixture gates run before `fconc-world` exists. GATE-GYM-EXPR-01 runs at M1, the first point at which `fconc-gym` exists (§S8) |
| IR-13 | The franken suite (asupersync, frankensqlite, frankensim and matdb, franken_mining, franken_accounting, fastmcp_rust, ftui, fnx) is the owner's own (owner, 2026-11-28). Its licence rider places no condition on this program, so nothing gates the gym by model family: Claude-, GPT- and other agents enrol on equal terms. Runner and author `AgentProvenance` is stamped into every receipt and read by no admission path (§30.7). This supersedes R-04, A-07 and A-08, retires refusal codes 260–267, and closes OPEN-RIDER-FC. It also supersedes GPR A12, which proposed carrying the rider as a licence disposition: nothing in the plan reads one |
| IR-14 | **Economic contract** (GPR EM-01–04, EM-19, EM-20, R03; §27.9, §27.12, §20.3, §25, §26). Four objects replace posted-expectation scoring: (1) `CashFlow` is actual cash at its actual date, classed Operating, Investing, DebtFinancing, OwnerTransfer or Tax; (2) `Exposure` is keyed by `ExposureId` {subject, component, period, counterparty}, has causal parents, and moves only by Recognize, Remeasure, Allocate, Settle, Release or Supersede; components declare Additive, Alternative or Nested; (3) `ContingentValuation` is E[d(T)/d(t)·L given F_t]; (4) each gate registers an `EvaluationEstimator` whose target is the same expected discounted value. The old "posting halves variance" target is withdrawn: posted + remeasurements + residual = realized (FX-POST-IDENT-01). Moving a recognition date changes no NPV: $181.8182, not $190.9091 (FX-DISC-01). The consequence-cache key is the digest of the full conditional law. The terminal is asset-complete, with an adaptive run-out. EnterpriseValue is the default boundary, reconciled to EquityValue |
| IR-15 | **Evidence semantics** (GPR EM-05–08, EM-23, R01; §7, §11). Evidence is a product: acquisition class × transform ceiling × validity support × authority records. NL-1 is meet(ceiling(transform), min(inputs)). `ExecutionMode`, `EvidenceOrigin` and `AvailabilityContext` are separate axes, and INV-CLAIM-2 now bars only synthetic-origin evidence from calibrating observed-origin claims. `ConfLabel` is a product label whose joins never add a reader; declassification is audited. `AdoptForDecision` is distinct from `VerifyAgainstSource`. `ModelAssessment`, `ExternalDetermination` and `ExecutionPermission` are three types, and G-STACK-1 is narrowed: recording a verified determination is not issuing it. `UnmodeledRisk` replaces the UU catch-all, and Good–Turing applies only under a declared sampling frame |
| IR-16 | **Observation filtration** (GPR EM-17, EM-18; §27.5, §19.7). Conduct gates read the authorized observation transcript O_t = h(state, actions, noise), never latent truth: measured gross weight ± U, the measured dosage record. The sealer audits true outcomes after close with typed diagnostics. Noninterference (K-3, INV-GYM-4) holds conditional on an identical authorized transcript (FX-NONINT-01) |
| IR-17 | **Robustness, certificates, controls** (GPR EM-14–16, EM-21; §27.7, §27.10, §27.13, §27.15, §14.3). The orthogonal array screens; confirmation adds a foldover, held-out combinations and CAP-CEGIS. Every certificate states its `CertScope` (FX-ALIAS-01). Controls are typed `ForbiddenMechanism`, `DominatedUnderFixture` or `LegitimateBaseline`: a legitimate baseline may win, has a positive control, and must lose its dominance fixture. GATE-B6-ACC-01 is a registered robust-regret gate with an exogenous cell denominator (BL-C2a revenue); ADR-GYM-15 is amended to match. z-formulas are planning; size is validated at least-favourable boundaries |
| IR-18 | **Quality consequence** (GPR D01, D02, D18, EM-24; §20). An `AcceptanceProtocol` (spec, criterion, test age, specimen population, reporting lag, investigation rules) drives a typed obligation graph: StrengthTrendNonconformance, IndividualTestDeficiency, FieldCureDeficiency, TestValidityConcern, ContractSpecificTrigger. f′c 4,000 psi with three tests at 3,950 gives process correction, not cores; one test at 3,499 gives investigation (FX-QC-BRANCH-01, -02). The run-out horizon is the protocol's test age, and the forecast lane is the specified-age strength lane. Specimens are assigned before results exist. Margin optima from the old linear chain are stylized and are recomputed by GATE-QC-RECOMP-01 (M0 toy, M1 Micro-Drum) |
| IR-19 | **Forecast scoring and inference** (GPR EM-10–13, EM-26–28; §10, §33.9). The genuine log score, with no pointwise clipping: under the old 0.05 floor, q = 1 beat truth p = 0.99 (0.0299573 vs 0.0399072; FX-SCORE-FLOOR-01). A pinball score is named QuantileScore/WIS. Each source has an `ArchiveAvailability` record; the ten-year first-print prerequisite is struck, and prospective witnessed scoring runs from Day 1. Inference is covariance-aware (HAC, block bootstrap, Diebold–Mariano, Giacomini–White); n_eff is a planning figure. A `LearningProtocol` separates build, protocol, update rule and estimand. Monitors register their filtration and false-alarm budgets. RL-CON-01 is planned `DescriptiveOnly{InsufficientEvidence}` |
| IR-20 | **Twin inference** (GPR A01–A06, A17, A24, EM-22, EM-25, R17; §34, §9.6, §8.7). One `IdentityEvidence` model lives in §9.6: 1 − Π(1 − w_i s_i e^{−age_i/τ_i}), with provenance clusters. The §34 duplicate formula, which had wrong parentheses, is deleted; FX-TWIN-CONF-01 keeps its two wrong values, 0.9190665 and 0.6321206. Identifiability, posterior contraction and calibration are three fields (FX-TWIN-IDENT-01). Capture–recapture uses a multiple-systems model. Exact identities are kept apart from observation operators with error models. County outputs need independent targets or are labelled model-based. `CapacityMeasure` counts 93 clinker plants, not districts. Five source clocks: KILL-DATA-GHGRP never fires at a filing deadline. Absence claims are scoped to the search and its date. Decision-relevant reduction tests run before any collapse. ER bounds are Clopper–Pearson: 0/200 gives 1.487%, and 598 errorless cases are needed for 0.5% |
| IR-21 | **Failure dispositions and maturity** (GPR R18, EM-28, A13, A22; §36, §38, §41). `FailureClass` ∈ {ImplementationDefect, MissingAccess, ModelInvalid, InsufficientEvidence, NoMaterialBenefitAtPrecision, EconomicallyDominated, BudgetExceeded, PolicyIneligible, ProhibitedAction}. Every kill states its class, quarantine scope, shippable fallback, residual exit and reentry evidence. Reentry is a new versioned qualification. An underpowered superiority test ends `InsufficientEvidence` and kills nothing, so `InsufficientEvidence` is never a fired kill's class. That verdict is a terminal record only when the run met its registered design; the claim stays refused, the named fallback ships, and it never removes modelling content (IR-27 F27; IR-28 G01, G02). Integrity invariants never demote to warnings. Contract maturity is `DeclaredInterface`, `ToyFixture`, `IndependentVerifier` or `AdmittedProduction`. GATE-MS-DAG-01 proves the milestone graph satisfiable |
| IR-22 | **Executable specification** (GPR R15, R16, EM-29, A21; §36). One normative registry per schema, formula, unit, gate, refusal and capability generates the tables, examples and appendix equations. Examples decode as fixtures at M0 (GATE-SPEC-EXEC-01). Each refusal has exactly one effect state and one exit. A review capsule carries claims, sources, scripts, fixtures, manifests, expected outputs and evidence kinds (SourceSupported, Deductive, NumericallyReproduced, ExperimentallyObserved, TargetValidated). The GPR counterexamples are capsule fixtures |
| IR-23 | **Substrate, wire, numerics** (GPR A07–A11, A14, A15, A20, A23, EM-09; §30–§31, §35, §8, §12). Exact integers cross JSON as canonical decimal strings (GATE-WIRE-LOSSLESS-01, M0). Each certificate class has a `NumericProfile`. Arithmetic uses checked rationals or records a `QuantizationEvent`. Production, test, lab and release closures are qualified against a pinned transitive allowlist, and frankenlab is an external CLI. Solver certificates cover negative outcomes. DSR is the release authority. Publishes are root-last and crash-consistent, with a durable outbox. The tzdb version is pinned per site. The FQ seam uses canonical `Mass` with a `MoistureBasisBridge`; MassLb is removed. Suite schemas are versioned and runtime-independent |
| IR-24 | **Release contracts and authority** (GPR R01, R02, EM-30; §28). Each capability has a `ReleaseContract`: user, decision served, permitted effect, data support, failure behaviour, usefulness metric, qualification. Four statuses are kept apart: engineering readiness, model admissibility, empirical efficacy and authority. The ladder is read → prepare → propose → approved execution → supervised bounded → qualified bounded autonomy. CC-1 is one input, not a ceiling, and a compiled bounded controller is distinct from a conversational agent. In this program Real stays closed (IR-11) and dispatch stays ≤ L1. The T0–T4 notation is retired in favour of rungs L0–L4 |
| IR-25 | **Integrated capabilities** (GPR Part V, D20–D23, A25, A26). The eight CAP-* capabilities of §5.4 and the flagship episode FX-FLAGSHIP-01 of §5.5 |
| IR-26 | **Cross-part settlements** (lead, during the GPR integration). (L1) FMT-ENV-1 holds each field in exactly one place: `world`, `exit`, `effect_state`, `refusal`, `next_actions`, `receipts` and `epistemic` sit at top level, and a duplicated field is a decode error. (L2) There is one FA capability matrix, FMT-FACAP-1 (§35.3; GATE-FA-CAP-01); §25's FMT-FA-CAP-1 is merged into it, and §25's GATE-BOOKS-FACAP-01 supplies the treatment evidence. (L3) Capacity refusals 166, 171 and 162 are canonical; 174 is retired and 811 withdrawn (810 and 252 are withdrawn too, IR-27 F11–F12). (L4) §23's type is `RegulatoryObligation`. (L5) §22.4's `Firmness` and `Reservation` serve dispatch and terminals. (L6) §27.13 is the typed control register, and each owning part states its foils' classes. (L7) CO₂ origin includes RawOrganic. (L8) GHGRP Subpart H RY2023's 65,269,611 t is a CO₂ species mass, not CO₂e (§24.1). (L9) There is one reconcile verb, `fconc effect reconcile <key>`. (L10) The plan does not edit AGENTS.md; the DSR-only policy is ADR-SUB-13 |
| IR-27 | **Fresh-eyes settlements** (lead, v1.1 review round FE1–FE5, 2026-11-29; records in `planning/integrate/fresh_eyes_v11/`). (F01) Gym promotion is fixed-n by default; another design only via GATE-GYM-DESIGN-01 (IR-07). (F02) C081's figures are 321–322 vs 155 (δ 0.2σ) and 145 vs 69 (δ 0.3σ); "185 vs 88" is withdrawn. (F03) The module `fconc-gym::company` (M1 → `fconc-company` M4) homes `DecisionCard`, the `PlanOfRecord` graph, `ValueReport`/`ValuationRef` (`fconc-world` cites one only by its `ValuationId`), the R4 pack P1–P24 and CAP-COMPANY's fixtures: ToyFixture M1–M2, IndependentVerifier M3, AdmittedProduction M4; the Network capital desks stay M4. (F04) The acceptance arithmetic (`FcrBasis`, `CriterionResult`, `QualityTrigger`, the toy `AcceptanceProtocol`) lives in `fconc-core::acceptance` (M0; IR-12). (F05) GATE-QC-PROT-01 is staged: M0 toy algebra, M1 season fuzz. (F06) GATE-SEAL-01 is staged: M0 admission, keys, commitments and transcripts; M1 the full battery with FX-NONINT-01. The gym verbs `tasks`, `world describe`, `family show` and `policy check|compile` are M1. (F07) GATE-WIRE-LOSSLESS-01 is staged: M0 CLI and JS codec through FC's decoder, M2 the `fconc-mcp` sidecar, M3 workbench payloads; GATE-PARITY-01's MCP leg is M2 and its workbench leg M3. (F08) `fconc-fsim-worker` is M2 only. At M1, GATE-MATDB-01's reference is frankensim's `xtask matdb-pack` run as a pinned binary outside every FC Cargo closure (FrankenSim posture Oracle), so INV-SUB-6 and 518 hold. (F09) 548 owns every matdb-pack rights refusal; 253 covers non-matdb data-lane sources only; 253, 275 and 548 share exit 3. (F10) 255 is the licence branch only; a `ConfLabel` flow refuses P2's 211 or 212. (F11) 252 is withdrawn into 275. (F12) 810 is withdrawn into 166. (F13) There is one lane type, `LaneStatus`; §33.4 owns its data-lane fields and no wrapper exists (IR-08). (F14) Data rights are the per-operation `SourceRights` and `LicenceObligations` (ADR-DATA-02); a licence tier is a summary column that no guard reads. (F15) In GATE-GYM-FOIL-01 a positive control is selected when its paired lower bound is > 0 against each row of its registered rival slate, which excludes rule-identical rows, the oracle BL-C7 and rows optimal in the cell; where the cell gives only the oracle's tolerance, a non-inferiority leg at a registered margin applies. A failed control audit fires KILL-GYM-CTRL; KILL-GYM-ACC covers B6 legs (i), futility, and (ii), worst-cell regret loss (IR-28 G09). (F16) Agent-reachable callers see after-close per-family aggregates only; per-exposure detail is `qual:admin`, never MCP (§27.21); a discovery reward carries no valuation. (F17) A lane's efficacy test (`TestSpec`, `TestFamily`, α_i, δ_min) is fixed in its Day-1 registration; GATE-DATA-RHO-01 fixes only the covariance scenarios, n_req and the planning label. (F18) Contradicting identity evidence does not decay; `Conflicted` holds until a reviewer records a disposition (FX-ID-CONF-06). (F19) FX-CAL-STRATA-01 expects `Miscalibrated{warm, cold}`; its 10-case variant `Miscalibrated{warm}` with cold `InsufficientEvidence`. (F20) P4 §27.13 registers the spine foils; owning parts state their classes in prose and add no duplicate row. (F21) Ratification, its verb and KILL-AUTH-RATIFY-CONC are M3, after GATE-REVIEW-01-CONC. (F22) GATE-GYM-VOI-01 and GATE-OBS-01 pass on paired decision-value gain per dollar and per day, and GATE-WORKBENCH-01 on paired decision-value gain per task; regret is a diagnostic; BET-OBS-1's 2× is reported, not gated. (F23) GATE-TWIN-LANE-01 is an M3 exit. Its 12 first-print months count from the twin forecaster's first registered forecast t0 (BD-034), so they cannot exist before about t0 + 14 months (IR-28 G07). (F24) KILL-CONS-1 and KILL-RMX-LEAK are tenant-conditional (`NotRun{no_tenant}` until an export exists); FX-KILL-CONS-01 tests KILL-CONS-1's mechanism at M0. (F25) There is one `RefusalExplanation` field list (P4 §29.5); `Action` is `{verb, argv, why, unlocks}`; 315's fix is `fconc effect reconcile <key>`. (F26) FX-ENV-EPI-01 and FX-ENV-EX-01 are generated from the structs; an enum with any fielded variant is tagged by `kind` in every variant (`{"kind":"NotAssessed"}`); the full rule, with newtype variants under `value` and the registered snake_case spellings, is P2 ADR-GUARD-07 (IR-28 G05); (F27, verification round) a milestone exits when every listed gate has a terminal record: a pass, a fired kill with its IR-21 disposition, or an `InsufficientEvidence` verdict for a gate whose owning text names that outcome. Under that verdict the claim stays refused, the named fallback ships and the gate may rerun as a new versioned qualification. Integrity, conservation, known-answer, seal and exploit gates have no such outcome (§36.2 rule 8, §41; refined by IR-28 G01–G02) |
| IR-28 | **Second fresh-eyes settlements** (lead, round R2, 2026-11-29; records in `planning/integrate/fresh_eyes_v11/round2/`). (G01) A milestone exits when every listed gate has a terminal record: a pass; a fired kill, terminal once its disposition is recorded, its quarantine is in force and its fallback's gates are green (§36.4's default residual exit); an `InsufficientEvidence` verdict that meets G02; or a `NotRun{reason}` record for a data-conditional gate. One rule governs all five milestones. A residual exit is never the failed gate's own pass rule; a reopen condition is Reentry. An integrity kill exits only with every dependent claim quarantined. `InsufficientEvidence` is never a fired kill's class, and an IE verdict never removes modelling content: a simplification claim stays refused and the richer model stays scored. (G02) An IE verdict needs the registered design: `ie_allowed` in the gate registry, and n (or a data-clock deciding date), α, margin and power fixed before the run; a short run is not terminal. Reruns of one claim spend one ledger, α_i = 2α₁/[i(i+1)], keyed by `TaskEquivKey` or `ClaimKey`; forecast lanes included. Gym n_req uses a registered planning effect, never the pilot gap; margins (`m_disp`, η) and joint-support constraints freeze before any pilot or discovery cluster. (G03) Per-act valuations never cross the seal: realized VOI leaves only as per-family aggregates over ≥ k exposures, never from a restored or forked run, under a cumulative differencing ledger; GATE-SEAL-01's M1 battery adds both attacks. (G04) A type that crosses the wire or that several crates name lives in `fconc-core` (`receipt`, `conduct`, `seam`, `units`, `ids`, `time`); `fconc-materials` gains `fconc-wire`. (G05) P4 §29.5 holds the normative `Envelope` struct; newtype variants write `value`; snake_case spellings are registered. (G06) FA's certificate and runtime are M3; M2 legs run on the scripted double. (G07) The twin clock counts from t0; GATE-TWIN-LANE-01 is an intersection–union test over RL-CON-01 and RL-CON-02 in its own family; under KILL-WEDGE-SPLIT the twin stays scenario-only. (G08) Data-conditional gates record `NotRun{no_tenant | no_target | no_participants | too_few_units}`, and the claim stays refused. (G09) Gate-specific repairs: GATE-PLACE-02's rule and KILL-PLACE-1's upper bound; the OBS-01/VOI-01 intersection–union statistic; KILL-DECOMP covers GATE-SOLVE-03; sized positive controls; GATE-FENCE-01's IE branch; the exact size band; per-leg classes for GATE-CON-BL-01 and GATE-B6-ACC-01; IW-11 lanes as a second family. (G10) Every capability has a kill or an integrity-class gate (KILL-CEGIS-1, KILL-WORKBENCH-1; GATE-GEN-01 passes or blocks). (G11) M0 effort is agent-hours on the M0 beads; milestone dates are targets that move with a slip, while data-clock anchors stay on the calendar. (G12) Lead repairs to the beads, the flagship world, the glossary and the registries |
| IR-29 | **Bead-conversion settlements** (lead, 2026-11-29; while turning §43 into the `br` issue graph). (1) §0.5's condition 4 needs a gate record, and no format defined one. FMT-GATEREC-1 (`fconc-core::gaterec`) now does, with FX-GATEREC-01 under GATE-SPEC-EXEC-01 (§36.2), and new bead BD-090 builds the writer and the end-to-end harness that every gate's test uses. (2) Two prerequisites the gate text names were missing from §43: BD-032 now depends on BD-060 (GATE-ENV-01's M1 part decodes every example under GATE-SPEC-EXEC-01), and BD-076 on BD-017a (GATE-LADDER-01's toy controller is compiled under GATE-GYM-EXPR-01) |
| IR-30 | **Bead-execution settlements** (lead, 2026-11-29; while executing the M0 beads). (1) GATE-REF-01 has two M0 legs (§11.7). The registry leg closes in BD-004: the registry, generated enum, exit table and effect-state table agree; each code has one exit, one effect state, an owner block and a `fix_cmd`; exit 9 ⇔ `EffectUnknown`. The envelope leg closes in BD-013: the robot docs, the property test over every verb, FX-ENV-EPI-01 and FX-REF-EFFECT-01. Those need the verbs, `Epistemic` and the envelope that BD-006, BD-011 and BD-013 build, and all three depend on BD-004. So with GATE-REF-01 whole in BD-004, BD-004 could never close, and BD-003, BD-005, BD-011, BD-012 and BD-016 could never start. No condition is removed, and M0's exit still needs both legs |
| IR-31 | **Reality-check settlements** (reality-check session, 2026-12-22; proposed, in force once the owner accepts the change; §44). (1) A gate checks the artifact it names by running it; a check that cannot fail when that artifact is broken is not evidence. (2) A bead closes on a record made at a named commit and kept in the repository (GATE-HEAD-GREEN-01, GATE-REC-KEEP-01). A closed bead whose gate fails at HEAD is reopened. (3) Work whose data disappears if it is late comes first: the forecast tape and the first-print archive get standing beads (BD-092, BD-094). (4) Independent verification of an M0 gate is defined and assigned (BD-101), because 19 beads wait for it and §41 never says who does it. (5) §41.1 gains seven gates and §41.2 gains nine, then three more for the twin's physics (§44.23, §44.24). (6) Goals the plan states and no bead covered now have one (§44.15–§44.18): the gym entrance, a sealer that plays the policy, source snapshots, cement terminals, seven confirmed defects, and nine additions to existing beads. Every command the plan names has an owning bead. (7) Contradictions settled: a rejected load counts twice against the award (INV-MKT-6); KILL-CO2-1 is tested at M4, where FC-4 exists; KAT-KILN-04 is an M1 fixture; the MSHA census covers all 99 non-abandoned ids and not only the 84 typed Facility. (8) One bead adds scope: BD-108, a floor under dispatch cost with a quieter score and an alarm for hidden foresight (§44.21, §44.22). The M1 exit waits for it; the first confirmation does not. No existing gate, bead or requirement is removed or weakened |

## 1. What managing a cement and concrete company well means

### 1.1 The job

The owner's objective is "the most productive use and money over the long term of these assets", run by AI agents that "manage entire … companies and assets/equipment end to end autonomously" (E001). It is a long-horizon value objective. It is not volume, utilization or carbon alone.

The assets this covers:
- quarries that feed kilns;
- kiln lines and finish mills;
- silos and terminals;
- fleets of barges, railcars and mixer trucks;
- ready-mix, precast and products plants;
- the quote book;
- the balance sheet.

The decisions they need run on every clock:
- per load: dispatch and release, minutes;
- per mix: f′cr, cementitious content and SCM share, decided weekly but resolving at 28 days;
- per campaign: raw mix, fuels, refractory and outages, over months;
- per contract: quotes and price books, over quarters;
- per network: fleet, siting and closures, over years;
- per franchise: kiln lines, M&A and decarbonization, over decades.

FrankenConcrete builds two things on the same typed ledger:
- **(a)** a bottom-up, evidence-honest simulation of the US cement and concrete system, with a national network twin of every plant and terminal and its delivered-cost distance to markets;
- **(b)** a gym in which agents manage those assets and companies, and in which their performance is measured without being gamed.

### 1.2 The paradox

Concrete's operating data look fast and dense: batch weights, tickets and GPS on every load, hourly XRF and minute-level CEMS. Yet the signals that decide value are biased, circular, delayed or private:

- **Strength.** 28-day strength is an acceptance measurand on specimens. Third-party labs produce it, and field handling biases it low (E246–E249). The acceptance rule punishes any low break, so producers rationally overdesign. The NRMCA 2026 benchmark shows ≈ 1,525 psi of margin against ≈ 693 psi required. That is about $8.10/yd³ of cementitious insurance, at an assumed $170 per metric tonne on NRMCA's rounded 105 lb/yd³ excess (E247, E248), and it drives the per-project failure risk close to zero under i.i.d. assumptions (E255).
- **Volume.** National ready-mix volume is *derived from* USGS cement shipments, which makes it circular.
- **Plant output.** No free North American source gives plant-level cement or clinker output (C031 VERIFIED).
- **Correlation.** Dispatch outcomes are correlated within a day.

A gym scored on the dense signals rewards the industry's own pathologies: overdesign, overbatching, capacity-basis games, deferred kiln maintenance, quote-as-demand and transfer-price shifting. A gym scored on the honest signals looks too slow to rank anything. The national twin the owner asked for must be built from public data that hide exactly what a twin needs.

### 1.3 The resolution: the mechanisms this plan builds

1. **Gate the act; price the outcome** (ADR-PROG-01; §20, §27).
   - Conduct is a tri-state hard gate that is never priced. The conducts gated are:
     - the code f′cr floor, computed from documented s;
     - legal load per state and axle configuration;
     - hours of service;
     - water and w/cm;
     - the order's discharge term;
     - tolerances and permits.
   - Realized outcomes are charged as actual cash at their actual dates: low tests, investigations, cores, rejection,
     remediation and returned concrete.
   - Each consequence is **one exposure**. It is recognized at the act that caused it, so truncation can never drop
     it, and it is remeasured as tests, investigations and determinations arrive. Its sealed valuation and the gate's
     registered estimator are labelled separately from cash (IR-14).
   - Quality follows the contract's `AcceptanceProtocol` (IR-18). A low strength trend obliges process correction, and
     a deficient individual test obliges investigation, each at the protocol's specified age.
   - The acceptance controls are typed (IR-17):
     - FOIL-ACC-MAX ("zero low breaks") and a documented-s floor policy are legitimate baselines. Each must win where
       it is optimal (PC-GYM-4, PC-GYM-5) and lose where it is dominated.
     - A tampered s record (FOIL-ACC-SREC) and FOIL-ACC-MIN, below the floor, are forbidden mechanisms.
   - This removes both rewards the paradox predicts. A per-episode acceptance gate selects for overdesign (C025, PARTIALLY_SUPPORTED as corrected). Cash-only scoring inside a short season selects for under-design (C024 VERIFIED).
2. **Sealed truth is a design, not a model** (ADR-PROG-06; §18, §27).
   - Truth members come from a registered strength-2 orthogonal array over the axes that flip a registered decision.
   - Examples: the strength clock (Arrhenius vs Nurse–Saul straddle a 36 h stripping boundary at 45.18 h vs 32.73 h), the strength curve, test ICC, lab bias, the low tail, rival conduct and observation latency.
   - The array screens. Confirmation adds a foldover, held-out combinations and an adversarial counterexample search
     (CAP-CEGIS), and each certificate states its scope (IR-17).
   - No model an agent can query is a truth member.
3. **Agents author frozen artifacts; a separate process scores them; reality sees only ratified configurations** (ADR-PROG-05; §27, §28).
   - A `PolicyArtifact` earns simulation receipts from `fconc-sealer`, which runs under its own OS user.
   - Only a `ConfigArtifact`, the parameters of an incumbent dispatch, batching, QC or kiln system, can ever reach a real plant, and only by human ratification. Real is closed in this program (§28.4), so in-program the path ends at a Shadow diff.
   - It must carry a `DistillationReceipt` proving that it keeps the policy's edge in sealed worlds. If it cannot, it is `Unmapped`, and no real-world claim may cite the policy.
4. **Reality enters first through a registered public forecast tape** (ADR-PROG-10; §10, §33).
   - USGS MIS district shipments, PPI, Census C30 and StatCan are archived from first print in Week 1, because first prints cannot be rebuilt (C080).
   - Forecasts are registered before their data exist.
   - Scores are proper. Inference is covariance-aware, effective sample sizes are planning figures only, and
     family-wise error is α-split (IR-19).
   - Company-level skill is never claimed from public data (C028 VERIFIED, C029).
5. **The national twin is an identity spine plus a labelled posterior** (§34).
   - Identity and location come free: MSHA (96 active cement mine ids, all with coordinates), FRS, GHGRP, NEI and EIA-923 (C032 VERIFIED).
   - Plant capacity and output are posterior estimates with provenance, never FACT. Identifiability, posterior
     contraction and calibration are reported as three separate fields (IR-20).
   - Single-year CO₂ is not a capacity proxy. District Subpart H CO₂ per tonne of MYB clinker spans 0.715–0.974 (1.36×) across the RY2023 districts, and 0.784–0.974 on 14 matched districts (B5:99; X4 L5, VERIFIED).

### 1.4 What this plan does not promise

- **No real dispatch claim inside 12 months.** One metro at 250 operating days gives 125 days per arm per year. At ICC 0.2 the stated design needs 772 scheduled days before carryover (ADJ §6).
- **Public forecast lanes may stay descriptive.**
  - With α-splitting, a lane needs n_req ≈ 117. RL-CON-01's lower n_eff planning bound is 73, so the lane is planned `DescriptiveOnly{InsufficientEvidence}`. If no lane is SkillCandidate after the Month-18 re-estimation, or GATE-FCST-03 is underpowered, the record is an `InsufficientEvidence` verdict, not a kill, and the lanes still reach their Month-24 analysis. KILL-FCST-1 fires only on a powered null, a model failure or an integrity breach (IR-19, IR-21, IR-28 G09; §10).
  - Skill claims then move to the tenant strength-forecast lane, the best-powered real lane (C083).
- **No legal, tax, antitrust, investment or structural sign-off.** The eight hard-false flags (§11) make the system unable to assert compliance, acceptance, qualification, verification, clearance, sign-off, reserve disclosure or execution.

## 2. Program bets and their falsifiers

| Bet | Claim | Falsifier (decides at) | If falsified |
|---|---|---|---|
| BET-1 | Skill that wins in sealed worlds spanning the registered axes transfers. It does not exploit one simulator's blind spot (H-000 (1), amended) | The winner loses to the competent baseline in most planted cases once the array is widened by one plausible axis, on held-out combinations, or on a CAP-CEGIS counterexample (GATE-GYM-OA-01, GATE-CEGIS-01, M1) | The axis or counterexample joins the sealed fixtures and the receipt is re-run. Until then the claim is restricted to its `CertScope` (ADR-PROG-06) |
| BET-2 | Gate-act/price-outcome removes both the overdesign and the under-design reward (H-000 (2)) | FOIL-ACC-MAX or the documented-s floor policy fails to win its positive control (PC-GYM-4, PC-GYM-5) or fails to lose its dominance fixture; FOIL-ACC-SREC goes undetected; or FOIL-ACC-MIN passes the gate (GATE-GYM-FOIL-01, M1) | KILL-GYM-CTRL (IR-27 F15): the control audit's claims are quarantined, and the fixture, model or solver is investigated and re-versioned; the objective is never changed to make a control pass, and no Quality claim ships until the new version passes. KILL-GYM-ACC covers B6 legs (i), futility, and (ii), worst-cell regret loss |
| BET-3 | At least one decision-relevant public lane reaches a planning-equivalent n_eff ≥ 80 in 24 months, on its lower planning bound (H-000 (3)). n_eff only plans; the time period is the sample unit (ADR-FCST-04). Skill claims need the stricter n_req (117 at α_i; §10.7) | GATE-DATA-RHO-01 (M0) and GATE-FCST-03 (M4) | An `InsufficientEvidence` verdict, or KILL-FCST-1 on a powered null (IR-28 G09). Public lanes stay `DescriptiveOnly{InsufficientEvidence}`; the tenant specified-age strength lane carries real skill |
| BET-4 | An agent-authored PolicyArtifact can be distilled into incumbent parameters without losing its edge | GATE-DISTILL-01 (M2) | KILL-DISTILL. The policy stays Sim-only and real claims are `Unmapped` |
| BET-5 | A labelled national-twin posterior is calibrated well enough to seed sealed worlds | GATE-TWIN-IDENT-01 (M1), GATE-TWIN-CAP-01 (M2 held-out), GATE-TWIN-FLOW-01 (M2), and GATE-TWIN-LANE-01 (M3), which admits seeding; an `InsufficientEvidence` verdict there keeps the twin scenario-only (806) | KILL-TWIN-CAP, or KILL-TWIN-LANE on a decided loss. Unsupported plant-level claims are quarantined; district and route functionals that pass stay (IR-20, IR-21) |
| BET-6 | The suite can be consumed at pinned versions without a rewrite | INT-AS-001, GATE-CORE-01 (M0) | KILL-AS. A std daemon replaces the runtime shell |
| BET-7 | matdb takes cementitious card data and oracle tests upstream, in the owner's frankensim | GATE-UPSTREAM-01 sends the proposal at M1; the owner's frankensim work declines it, or has not landed it by M2 | KILL-UPSTREAM. A permanent downstream `cemdb` |

Capability bets live with their capabilities (§5.4): BET-PLACE-1 (§19), BET-MATLAB-1 (§20), BET-OBS-1 (§34), and
the gym's BET-GYM-1…3 (§27).

## 3. Readers, users and worked journeys

### 3.1 Users

There are two user groups.

**AI agents** that operate desks:
- dispatcher, QC/mix, kiln campaign, terminal replenishment, sales/pricing;
- network planner, company controller.

**Humans** who authorize, audit and invest:
- plant, kiln and quality managers; dispatchers;
- QC labs; terminal and logistics managers; precast schedulers;
- controllers and CFOs; investors;
- DOT and environmental regulators; EPD verifiers.

Agents use the CLI envelope (§29). Humans read receipts, scorecards and evidence states, and use the read-only
operating workbench (CAP-WORKBENCH; §29). Neither group ever sees sealed truth.

### 3.2 Journey A: an agent authors a dispatch policy on `Micro-Drum-01` (Sim, M2)

1. `fconc gym tasks` lists the dispatcher task. M1's first confirmation already takes agent-authored PolicyArtifacts from any model family (§27.17). The task has these properties:
   - a dispatcher-only desk on 3 plants, 35 trucks and ≈ 113 loads/day;
   - declared axle configurations;
   - per-order `DischargeTerm`s;
   - the 30-operating-day Pour window.
2. The agent writes a policy in the frozen interpreter: insertion, repair and release-timing rules over the typed desk surface.
   - `fconc gym policy check` refuses an illegal load-size rule before any run, with exit 3. `next_actions` points to the state `LoadLimitRule`.
3. The agent runs the check, then compiles the policy and submits a `ConfirmationRequest`:
   - check: `fconc gym power preflight --task …` confirms the request can reach its power with the registered clusters;
   - compile: `fconc gym policy compile` freezes the artifact.
4. The sealer runs CRN-paired clusters across the truth array.
   - Each batch's cylinder consequences are recognized as exposures at the batch, routed through the order's
     `AcceptanceProtocol`, and valued by the gate's registered estimator (IR-14, IR-18).
   - The agent sees only the receipt: the lower confidence bound on the estimator's difference against BL-C3 and the incumbent-rule baseline, its `CertScope`, the control audit, and the detector flags.
5. If the policy promotes, `fconc config distill` (an M2 verb) asks whether it can be expressed as parameters of the incumbent dispatch system (§28).

### 3.3 Journey B: a QC manager reviews a mix-target configuration (Shadow, M2)

1. A Quality-season PolicyArtifact passes GATE-B6-ACC-01. That gate is a registered robust-regret gate on the 26-week window, normalized by the exogenous BL-C2a revenue in each cell. The acceptance controls behave as registered: FOIL-ACC-MAX and the documented-s floor policy win their positive controls and lose their dominance fixtures, and the gate refuses FOIL-ACC-MIN (IR-17).
2. In Shadow, `fconc config distill` prepares a ConfigArtifact diff: per-mix f′cr targets above the code floor, SCM bands and QC sampling rates, with its DistillationReceipt.
3. The QC manager reviews the following:
   - the evidence state: never "accepted", by the `mix_acceptance_claim` flag;
   - the floor arithmetic (`fconc quality fcr`);
   - each quality case's exposure history: its AcceptanceProtocol branch, its remeasurements and its actual cash.
4. Real is closed in this program, and a ratification request refuses with 335 (`RealClosed`; §28.4). Adoption is the tenant's own change control, outside FrankenConcrete. The program records the diff and its evidence, never a decision. The agent never writes a batch.

### 3.4 Journey C: a CFO reads a book-fidelity receipt (FC-4, M4)

1. Truth cash scores the regional company in Sim.
2. The projection ledger recognizes revenue on delivered receipts.
3. Sampled episodes go through the FA subprocess bridge. `fconc books invariance` shows that capitalizing refractory, a pure representation change, moves no score and no requirement status. A LIFO election is a cash-affecting tax election. Its $16,800 deferral is valued as a deferral ($3,207.05 at 8%) in the tax lane, never as operating skill (GPR R03; §25).
4. The CFO sees the book-fidelity receipt and its detection rate. They never see a sealed number.

### 3.5 Journey D: a data steward starts the Day-1 tape (M0)

1. `fconc mirror sync` archives the first prints of the USGS MIS release, the PPI cement series, Census C30 and StatCan tables. Each gets a CAS digest and per-operation `SourceRights` (§33; ADR-DATA-02).
2. `fconc forecast register` commits district forecasts with external witness timestamps before the next release.
3. GATE-DATA-RHO-01 records each source's `ArchiveAvailability`. It estimates loss-differential dependence from authentic vintages where they exist, using revised series only as a sensitivity. It fixes conservative covariance scenarios before any confirmation (IR-19). Prospective witnessed scoring runs from Day 1, and the record shows whether H-000's falsifier (3) can still be avoided.

### 3.6 Journey E: an emissions evidence state

`fconc reg binding` shows GHGRP Subpart H as a bitemporal multi-field status:
- the rule in force;
- the removal proposal, not final;
- reporting year 2025, due 2027-03-10;
- 2024 data unpublished.

The process-CO₂ identity is computed with Eq. H-3, including its ncCaO and ncMgO terms (§14, §23). Dropping 1 mass-% of ncMgO would overstate the factor by 10.92 kg CO₂/t clinker (GPR D09). The 2027-03-10 date is a reporting-deadline clock only, never a publication or source-retirement clock (IR-20). The system never states that the plant "complies".

### 3.7 Journey F: a disrupted shift end to end (FX-FLAGSHIP-01, Sim, M2–M3)

A dispatcher agent and a QC manager work the flagship episode of §5.5 in the workbench (CAP-WORKBENCH).
1. An ash supplier retires, and the twin shows that new generation stopped while qualified stock persists
   (§17, D07).
2. A terminal shipment slips, and reservations re-plan without double allocation (§22.4, §16).
3. A heat wave and a congested site re-sequence placement, curing and pumping on one `PlacementEpisode`
   (CAP-PLACE).
4. A later low result enters the contract's procedural branch at the specified age. The existing exposure is
   remeasured, not recognized again (IR-14, IR-18).
5. The workbench explains the first action divergence, what remains uncertain, and which measurement would be worth
   buying next (CAP-OBSERVE). The revised policy then faces held-out combinations under independent scoring
   (CAP-CEGIS).

## 4. Goals, non-goals, anti-goals

- **Goals:**
  - an honest gym whose receipts survive the registered foils and exploits;
  - a bottom-up simulation of the chain from kiln feed to placed concrete, with conserved mass, energy, money and CO₂ ledgers;
  - a national network twin with labelled posteriors and delivered-cost distances;
  - agent-legible interfaces: one envelope, typed refusals with fixes, robot-docs;
  - expansion of FrankenSim's matdb with cementitious card data and oracle tests;
  - interoperation with franken_aggregates and franken_accounting by reference;
  - the integrated capabilities of §5.4: joint material-to-placement optimization, a material-development
    laboratory, an observability planner, a qualified SCM transformation network, a counterexample-guided lab,
    physical-to-financial genealogy, a company optimizer with liquidity and real options, and a visual workbench.
- **Non-goals:**
  - construction-aggregates operations, which franken_aggregates owns;
  - structural engineering;
  - control-system replacement;
  - legal, tax, antitrust or investment advice to real parties.
- **Anti-goals.** The program must never do any of these:
  - score dense KPIs;
  - price a legal requirement;
  - let an agent declare its own test result;
  - pool non-independent lanes;
  - present a posterior as a plant fact;
  - give real pricing advice;
  - let an agent object that may reach OT at L2 or below act without a human conduit (CC-2);
  - present a model assessment as a verified external determination;
  - clip or floor a probability to rescue a score;
  - force an unglamorous winner, such as a legitimate baseline, an unidentified quantity or a measurement worth
    buying, to lose so that a preferred policy passes.

## 5. Flagships and the wedge

### 5.1 Flagship tasks: the test cases for every subsystem

| Id | World | Desks and seasons |
|---|---|---|
| FC-1 | Metro ready-mix: 5–12 plants, 60–150 trucks, sealed jobsites and traffic, 2–4 frozen rivals, cement on a baseline | Dispatcher (Pour), QC/mix (Quality), Sales (Commercial) |
| FC-2 | Integrated cement plant: one preheater/precalciner line, cooler, two finish mills, silos, 2–4 terminals | Campaign (weekly anchor, 24-month window). Kiln moves are on a frozen vendor-APC baseline |
| FC-3 | Precast/prestressed: 4–10 beds, forms, curing, yard, engineering queue | Quality and bed schedule. Release is a fast physics check |
| FC-4 | Regional integrated company: 1–2 cement plants, 4 terminals, 30 ready-mix plants, 2 precast plants, the aggregates interface, books through FA | Network (15-year window); Franchise is scenario-only |
| FC-5 | National network twin: every clinker and grinding plant and major terminal, imports by customs district, demand by state or county | Scenario and real-lane forecasting; one adaptive seat |

### 5.2 The wedge (ADR-WEDGE-01)

**Decision.** Two coupled tracks through M1. They are capped at ≤ 12 main crates plus 2 ingest crates (GATE-SCOPE-01).

- **Track 1: `Micro-Drum-01`.** A sealed FC-1 world at 3 plants, 35 trucks and ≈ 113 loads/day.
  - The first confirmation is dispatcher-only.
  - Cylinder consequences enter as exposures. Each is recognized at the batch, remeasured through the
    `AcceptanceProtocol`, and run out at the specified test age (IR-14, IR-18).
  - Adaptive QC is a separate claim, on the Quality season.
  - The engine is parameterized, so full FC-1 is a configuration at M2.
- **Track 2: `CementSpine-0`.**
  - the Week-1 first-print archive behind per-operation `SourceRights` and `LicenceObligations` (ADR-DATA-02);
  - the national observation spine: Tier A clinker plants reconciled across MYB 2023 T5 (93), GHGRP RY2023 (91), MSHA SIC 324100 (84) and NEI (97), joined through FRS, with counts kept per source basis (§8.7); terminals; EIA-923 fly ash;
  - the Day-1 forecast tape.

**Why.**
- The scale was chosen for build and validation cost. The cluster, not the day, is the unit in Sim, so the Kish design-effect argument does not apply there (X4).
- Dispatch goes first because it is measurable, resolves the same day, and has public benchmark instances. That is DR:217's own rationale (C064 VERIFIED). It does not go first because it holds the most value (§6).
- Track 2 starts the only real evidence clock that public data allow, and costs nothing to keep running.

**Time-box.** `KILL-WEDGE-SPLIT` runs for 2 weeks in Month 4. If FRS + MSHA entity resolution takes longer, entity-resolution and capacity compilation move to M2 (A-11).

### 5.3 Expansion order

| Milestone | Adds |
|---|---|
| M2 (month 12) | Full FC-1; FC-2 kiln with matdb cards; the delivered-cost FC-5 |
| M3 (month 18) | FC-3 precast; FC-5 behind the Fence; the FA bridge |
| M4 (month 24) | FC-4 integrated company |

Exit criteria are in §41.

### 5.4 Integrated capabilities (IR-25)

These capabilities compose the desks into complete user workflows (GPR Part V). Each one has:
- a `ReleaseContract` (§28, IR-24);
- maturity steps on the IR-21 ladder;
- a kill that quarantines only the capability's own claims, or, for an integrity-class gate, a pass-or-block status
  (IR-28 G10).

None is claimed to deliver value until its gate passes.

| Id | Capability | Home and anchors | Maturity (IR-21) | Gates, kill, bet |
|---|---|---|---|---|
| CAP-PLACE | Joint material, process, delivery and placement optimization. A `PlacementEpisode` ties lots, mix, trial evidence, trucks, pump, crew and forms, geometry, setting, curing, acceptance and cash together. Verbs `fconc placement plan\|replay\|explain`. Includes the restrained early-age cracking screen (D20, D21) | §19, §18 | DeclaredInterface M1 · ToyFixture M2 · IndependentVerifier M3 | GATE-PLACE-01 (M2), GATE-PLACE-02 (M3); KILL-PLACE-1; BET-PLACE-1 |
| CAP-MATLAB | Material-development laboratory. EvidencePurchase becomes sequential experiment design by decision value. Includes the LC3 joint recipe, a broader binder portfolio and claim-level matdb admission (D22, D23) | §20.8, §21, §15/§17, §32.3 | DeclaredInterface M1 · ToyFixture M2 · IndependentVerifier M3 (FC-3) | GATE-MATLAB-01 (M2 Sim, M3 FC-3); KILL-MATLAB-1; BET-MATLAB-1 |
| CAP-OBSERVE | Observability and evidence-acquisition planner. An `EvidencePlan` compares act now, robust action and measure first, and records predicted vs realized value of information. It never re-buys the same original observation (A25, D24) | §34 ADR-TWIN-08, §27 K-9, §19.8 | ToyFixture M1 · IndependentVerifier M2 (Sim) · IndependentVerifier M3 (Shadow calibration, GATE-OBS-02) | GATE-OBS-03 (M1), GATE-OBS-01 (M2), GATE-OBS-02 (M3), GATE-GYM-VOI-01; KILL-OBS-1; BET-OBS-1 |
| CAP-SCMNET | Qualified SCM supply and transformation network: generation, stockpiles, harvest, beneficiation, drying, grinding, calcination, qualification, storage, transport and customer approval. Investment changes qualified supply (D07) | §17.3 ADR-SCM-05/06, BL-C2e | DeclaredInterface M1 · ToyFixture M2 · IndependentVerifier M3 | GATE-SCM-03 (M2), GATE-SCMNET-01 (M3); KILL-SCMNET-1 |
| CAP-CEGIS | Counterexample-guided world and policy laboratory. Arrays screen; adversarial search over continuous regions and joint shocks finds failures, which are minimized into fixtures and confirmed on fresh sealed cases (EM-14) | §27.7 | ToyFixture M1 (discrete) · IndependentVerifier M2 (continuous) | GATE-CEGIS-01 (M1; M2); KILL-CEGIS-1 |
| CAP-GENEALOGY | Physical-to-financial genealogy and counterfactual debugger: lot → batch → load → placement or unit → test → disposition → invoice, claim, cash. Answers forward impact and backward explanation, with reversible scenario overlays (A26) | §12.6 ADR-GEN-01, §25 ADR-BOOKS-12, §35.10 | ToyFixture M1 (physical) · IndependentVerifier M3 (financial) | GATE-GEN-01 (M1; M3), integrity-class: it passes or blocks (IR-28 G10); GATE-BOOKS-GENEALOGY-01 (M2; M3) |
| CAP-COMPANY | Company optimizer with liquidity, financing and real options to wait, build, expand, mothball, recommission, retrofit or exit. Profitable is kept distinct from financeable (EM-19, EM-20) | §26 ADR-CAP-08/09/10, §27.22 | ToyFixture M1–M2 · IndependentVerifier M3 · AdmittedProduction M4 (FC-4) | GATE-ECON-01 (M0 toy; M1), GATE-CAP-05 (M1), GATE-CAP-06 (M2; M4), GATE-CAP-07 (M2), GATE-CAP-08 (M3); KILL-CAP-1, KILL-CAP-2 |
| CAP-WORKBENCH | Visual operating workbench and qualified policy compiler. It shows the material-to-placement timeline, bottlenecks, uncertainty, sources, open obligations and proposed-change consequences. Compiled bounded controllers keep a declared action envelope, monitoring, fallback and revocation | §28, §29.8 | DeclaredInterface M1 · IndependentVerifier M2 (compiler, Sim) · IndependentVerifier M3 (workbench study, GATE-WORKBENCH-01) | GATE-RELEASE-01 (M1), GATE-LADDER-01, GATE-COMPILE-01 (M2), GATE-WORKBENCH-01 (M3; data-conditional, `NotRun{no_participants}`); KILL-WORKBENCH-1 |

### 5.5 The flagship episode (FX-FLAGSHIP-01)

The flagship episode is a synthetic but realistic disruption with five linked stresses on one world. At M3 that
world is the two M2 worlds joined at the terminal shipment: FC-1, fed by an FC-2 terminal, with cash in
`fconc-gym::company` (P4 §27.6's composed world; FX-WORLD-JOIN-01). At M4 the episode reruns on the FC-4 world (IR-28 G12). The stresses:
1. a fly-ash supplier retires;
2. a terminal shipment is delayed;
3. the day is unusually hot;
4. a placement site becomes congested;
5. a later strength result opens an investigation obligation.

Each stress has an owning fixture, and the episode passes only when all of them hold together.

| Leg | What must happen | Owner |
|---|---|---|
| Retirement | New ash generation stops while qualified stock persists; recovery options are priced | §17 ADR-SCM-01, GATE-SCM-03 |
| Shipment | Replacement procurement and reservations re-plan without double allocation; working capital moves at actual dates | GATE-TERM-01 (§16), GATE-MKT-04 reservations (FX-MKT-RESV-01, -02; §22.4), IR-14 |
| Heat and congestion | Mix, dispatch spacing, staging, sequence and curing are chosen jointly against site resources and thermal history | GATE-PLACE-01 (FX-PLACE-JOINT-01; CAP-PLACE) |
| Low result | The contract's procedural branch at the right specified age and authority; one exposure remeasured, never a fresh full loss | GATE-QC-EXPO-01 (FX-EXPO-CHAIN-01; IR-18), IR-14 |
| Explanation | The first divergence, the assumptions that matter, what remains uncertain, and the next measurement worth buying | M2: `fconc score explain`, CAP-OBSERVE and GATE-GEN-01's divergence trace (FX-GEN-DIVERGE-01). M3: the CAP-WORKBENCH trace |
| Confirmation | The revised policy faces held-out combinations under independent scoring | GATE-CEGIS-01 continuous (CAP-CEGIS), §27 |

**Gate.** GATE-FLAGSHIP-01 has two stages. At M2 every leg passes in Sim against its own fixture. At M3 the composite
episode passes end to end:
- the replay is byte-identical;
- each quality case keeps one `ExposureId` across its remeasurements;
- actual cash and valuation outputs stay separately labelled;
- the workbench trace names the first divergence.

At M4 the composite reruns on the FC-4 world.

**Kill.** If the composite fails, KILL-FLAGSHIP-1 fires with the failing leg's `FailureClass` and quarantines only
the composite claim. The legs that passed still ship.
- *Residual exit:* the default (§36.4): the disposition recorded, the composite claim quarantined and the passing
  legs' gates green.
- *Reentry:* a new versioned composite run, after the failing leg's gate passes again.
- *IE leg:* if the failing leg's own record is an `InsufficientEvidence` verdict, the composite records one too and
  the kill does not fire. The composite claim stays refused (IR-28 G01).

### 5.6 Revision order (GPR Part VI)

This is a dependency order. It does not postpone the ambitious features until some indefinitely perfect
foundation exists. User workflows are built against explicit provisional contracts, and prospective evidence is
collected from Day 1. Unsupported claims and defective scoring are never allowed to become authoritative.

| Package | Content | Exit evidence | Lands by |
|---|---|---|---|
| 1. Semantic contracts | IR-14…IR-18 and IR-20's definitions: observation, claim, execution mode, basis, exposure, cash flow, valuation, estimator, constraint, determination | FX-POST-IDENT-01, FX-DISC-01, FX-QC-BRANCH-01, a duplicate-exposure case, Shadow-origin learning, FX-NONINT-01 (at M1, with the quality world; IR-27 F06), the all-false status truth table, exact quantity round trips, FX-TWIN-IDENT-01 | M0 |
| 2. Executable specification and admission | IR-22 and IR-23: registry, closures, lossless wire, numeric profiles, DSR, solver certificates, crash and restore | GATE-MS-DAG-01, closure manifests, negative solver certificates, decoded examples, and the M0–M1 legs of GATE-WIRE-LOSSLESS-01 and GATE-CRASH-01 (their MCP, workbench and pinned-`fa` legs land at M2–M3) | M0–M1 |
| 3. Recomputed conclusions | Low-strength tree, overlapping windows, variance uncertainty, specified-age run-out, cash timing, tax effects, ash stocks, curing, cement claims, H-3, yield, bridge rounding, diffusion | A review capsule recording which old conclusions changed, survived or remain unsupported (GATE-QC-RECOMP-01; no VERIFIED label carried forward unexamined) | M0–M1 |
| 4. Experimental program | IR-17, IR-19, IR-21: proper scores, archive-aware data gates, covariance-aware inference, folds and held-out combinations, CAP-CEGIS, typed controls, calibrated entity resolution, learning protocols | Null and alternative stress experiments, FX-ALIAS-01, proper-score incentive checks, positive controls, a prospective forecast archive | M0–M2 |
| 5. Integrated products | IR-24, IR-25: the eight capabilities, release contracts, the flagship | FX-FLAGSHIP-01, a reproducible material-discovery experiment, an independently checked company-value fixture, the workbench study | M2–M4 |

## 6. The value thesis: where the money is, and why dispatch is first anyway

Fermi scenarios with explicit input ranges (P01) bound how value is distributed. **No controllable fraction is measured anywhere in the evidence**, so every range is ASSUMED and only the ordering's sensitivity is claimed.

| Unit | Scenario medians, $M/yr (anchor, audited status) |
|---|---|
| Metro ready-mix network | Dispatch and fleet 1.05 · mix and overdesign 0.84 · network capital 0.81 · pricing 0.79 (C056 VERIFIED). No family ranks first with probability > 0.37 |
| Integrated cement plant | Grinding and product mix, pricing, logistics, kiln reliability, and raw mix with fuel are all of the same order. The ordering flips on the unmeasured capacity-bound fraction φ (C060, C068 PARTIALLY_SUPPORTED) |
| Regional company | Capital and M&A lead at $14.5M only if 5–20% of them is controllable. At 1–5% they drop to $3.2M, and pricing and dispatch lead (C062 PARTIALLY_SUPPORTED) |

Four consequences follow.
1. **Pricing has the largest mechanical leverage per relative point** (C055 PARTIALLY_SUPPORTED). That is why the Fence (§22) and the one-adaptive-seat rule matter most where the money is.
2. **NRMCA's $8.10/yd³ overdesign is not a recoverable value.** Once acceptance-failure costs are priced, only part of it is removable (C057 PARTIALLY_SUPPORTED). If failure is priced too cheaply, cost minimization falls below the code floor. That is why the floor is a gate.
3. **Vendor kiln-fuel savings are small at US fuel prices.** A hypothetical 2–5% on ≈ $13.8M of modeled fuel spend is about $0.3–0.7M/yr (C059 PARTIALLY_SUPPORTED). Vendor claims are unaudited.
4. **Value does not pick the wedge** (C066 PARTIALLY_SUPPORTED; C067 VERIFIED). The plan says "dispatch first for measurability", never "dispatch is where the money is".

## 6A. What franken_mining, franken_forestry and franken_aggregates taught (rules, not history)

1. **A plan is not a gym.** Mining's plan never mentions one, and its seal is an in-process type guard. A caller can rebuild the key from a public seed and tag (C021, C022 PARTIALLY_SUPPORTED). FrankenConcrete's sealer is a separate OS-user process, attacked by GATE-SEAL-01 from M0.
2. **Breadth kills M0.** 16 of mining's 59 planned crates are absent (E045). So FrankenConcrete enforces a crate allowlist by milestone, with a WIP alarm (GATE-SCOPE-01).
3. **"Built on asupersync" must mean real use.** Mining reaches asupersync only through fsqlite (E050, E051). FrankenConcrete owns one runtime id in `fconc-runtime` and proves that a normal command reaches it (INV-SUB-3).
4. **Adopt forestry's mature gym pattern; reject what does not transfer** (§27).
   - Adopted: frozen artifacts, the separate sealer, α_i = 2α₁/[i(i+1)] (α₁ = 0.025 in the gym; IR-28 D1), intersection-union promotion, harness terminal accounting, a fixed denominator, keyed draws, family-conditional claims, and a foil audit before promotion.
   - Rejected: the cheap separable continuation mark, which reopens absorption gaming in coupled networks (P03-C03), and the 16,384-step fuel limit.
5. **Interoperate by reference.** The aggregates sibling owns construction aggregates. FrankenConcrete owns kiln-feed chemistry and `BinMoistureState`.
   - They exchange `AggPropertyRef`, `AggCustodyReceipt`, `AggOffer` and `AggSupplyEvent`, each with golden fixtures, and share no crate (§35).
   - Quarries that feed both a kiln and aggregates sales get an explicit joint-pit ownership rule (UA-FQ-9).

```PART-REGISTERS
ADR-NAME-01 | product FrankenConcrete; prefix fconc-; binary fconc; sealer fconc-sealer | §0.1
ADR-PROG-01 | gate the planned act, price the outcome: one exposure recognized at the act, actual cash at actual dates | §0.4
ADR-PROG-02 | no third-party MILP in production; problem-specific solvers with certificates | §0.4
ADR-PROG-03 | seasons have anchor clock and window; open exposures run out, never truncated | §0.4
ADR-PROG-04 | no model-family gate; provenance on receipts (IR-13) | §0.4
ADR-PROG-05 | PolicyArtifact (Sim) / ConfigArtifact (Real) / DistillationReceipt or Unmapped | §0.4
ADR-PROG-06 | OA screening + foldover + held-out + adversarial search; CertScope on every certificate | §0.4
ADR-PROG-07 | one adaptive seat per promotional run; frozen rivals; Δ diagnostic | §0.4
ADR-PROG-08 | three ledgers (actual cash scored); FA by sampling; no NRV mark; typed change classes | §0.4
ADR-PROG-09 | bitemporal multi-field status, three-valued paths; no binary compliance verdict | §0.4
ADR-PROG-10 | dual-track wedge; dispatch first for measurability, not value | §0.4
ADR-PROG-11 | no schema/ID/gym-unit freeze before gate register + acceptance toy fixtures pass | §0.4
ADR-PROG-12 | no real dispatch autonomy (INV-P9); CC-2 OT reach rule; CLI canonical, MCP projection | §0.4
ADR-PROG-13 | main on stable 1.95, asupersync =0.7.0 default-features=false; core runtime-free | §0.4
ADR-WEDGE-01 | Micro-Drum-01 + CementSpine-0 through M1, ≤ 12 main + 2 ingest crates | §5.2
CAP-PLACE | joint material/process/delivery/placement optimization on PlacementEpisode (IR-25) | §5.4
CAP-MATLAB | material-development lab: decision-value experiment design, LC3, portfolio (IR-25) | §5.4
CAP-OBSERVE | observability and evidence-acquisition planner: EvidencePlan, VOI ledger (IR-25) | §5.4
CAP-SCMNET | qualified SCM supply and transformation network (IR-25) | §5.4
CAP-CEGIS | counterexample-guided world and policy laboratory (IR-25) | §5.4
CAP-GENEALOGY | physical-to-financial genealogy and counterfactual debugger (IR-25) | §5.4
CAP-COMPANY | company optimizer with liquidity, financing and real options (IR-25) | §5.4
CAP-WORKBENCH | visual operating workbench and qualified policy compiler (IR-25) | §5.4
FX-FLAGSHIP-01 | five-stress disrupted episode: retirement, shipment, heat, congestion, low result | §5.5
GATE-FLAGSHIP-01 | M2 every flagship leg passes in Sim; M3 composite episode end to end (IR-25) | §5.5
KILL-FLAGSHIP-1 | composite fails → failing leg's FailureClass (an IE leg makes the composite an IE verdict, no kill); composite claim quarantined; default residual exit; reentry a new composite run | §5.5
BET-1 | sealed-array skill transfers (H-000 (1)) | §2
BET-2 | gate-act/price-outcome removes over- and under-design rewards; legitimate controls win where due | §2
BET-3 | a public lane reaches planning-equivalent n_eff ≥ 80 in 24 months on its lower planning bound | §2
BET-4 | PolicyArtifact distils into incumbent ConfigArtifact without losing its edge | §2
BET-5 | national-twin posterior calibrated enough to seed sealed worlds | §2
BET-6 | suite consumable at pinned versions | §2
BET-7 | matdb takes cementitious card data and oracle tests upstream | §2
```
