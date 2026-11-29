# MO-REVISE-GPR — integrating the GPT Pro deep review into the plan (binding brief)

Owner instruction (2026-11-28): "reflect ALL of that in revising the comprehensive plan in-place." The review is
`planning/research/GPR_FRANKEN_CONCRETE_DEEP_REVIEW.md` (cited below and in the plan as **GPR**, e.g. "GPR D01").
It has 98 findings: R01–R18, EM-01–EM-30, D01–D24, A01–A26. It also has Part V (eight capabilities plus a
flagship scenario), Part VI (revision order) and Part VII (numerical checks). The review read the 9,498-line draft,
so its line numbers are stale. Use its § numbers. Those are unchanged, except that §30.7 was rewritten by IR-13.

## How you work

1. **Ownership.** You own exactly ONE part file in `planning/plan_parts/`. Edit only that file, plus your
   disposition file `planning/integrate/gpr/DISPOSITION_<PART>.md`. Never edit another part, `PLAN_SPINE.md`, the
   assembler, the assembled plan, or any repo outside `franken_concrete`. Delete no files and run no git commands.
   Do not run `assemble.py`, because it writes the shared output. You may run
   `cd planning && python3 -I tools/integrate/registers.py report` (read-only) to check that your register parses.
2. **Read first.**
   - This brief.
   - Your assigned GPR findings, in full (line ranges are in the assignment table).
   - Your whole part file.
   - The spine sections your part cites (`planning/PLAN_SPINE.md`).
3. **Edit in place, meticulously.** Revise the existing text. Do not bolt on a "GPR changes" appendix. Where a
   decision changes, rewrite the decision and record its provenance inline, e.g. "(GPR EM-01; IR-14)".
   - Keep the part's style: labels FACT / FACT[U] / DERIVATION / DESIGN / HYPOTHESIS / TARGET / OPEN, terse
     prose, tables, Rust `DESIGN` sketches, and prose lines ≤ 118 columns.
   - Keep every feature. The owner wants MORE ambition, not less. Never shrink scope to "fix" a finding.
   - Where the review has acceptance fixtures or tests, turn them into concrete gates, fixtures or known answers
     in your part, with pass rules.
4. **Numbers.**
   - Recompute any number that a finding changes, using `python3 -I -c ...`, and label it DERIVATION. The GPR
     Part VII values are checked; you may adopt them after re-running.
   - When an old optimum or break-even depends on a superseded model, do not delete it. Relabel it as a
     "stylized result under the superseded <X>; recomputed by <GATE>" and add that recompute gate.
5. **External facts** from GPR's primary sources (NRMCA, ACI, ASTM public scopes, eCFR, FHWA, NIST, DOE, FASB,
   etc.) are cited as `FACT[U] (GPR D-S5: NRMCA CIP26)`. They are reported by the review and not re-fetched by us.
   Never upgrade them to FACT.
6. **IDs and registers.**
   - Every new ID goes in your part's ```` ```PART-REGISTERS ```` block (`ID | meaning | §`), using the existing
     families: GATE, KILL, OPEN, ADR, INV, G, FMT, BL, PX, RL, UA, FOIL, BET, KAT, PC, and FCONC-REF-nnn.
   - Revise IDs in place. If you must retire one, keep its register row with meaning
     "retired (IR-nn): <why>; see <new id>", so that cross-references still resolve.
   - New refusal codes use FREE numbers inside your part's own block (spine §S10: P2 160–249 and 400–449;
     P3A 470–479; P3B 101–119 and 850–899; P3C 120–159, 700–799; P4 300–399 and 600–699; P5A 450–469 and
     500–599; P5B 250–259, 270–279 and 800–849). Check that a number is unused (`rg FCONC-REF-nnn plan_parts`).
     Give each code a name, an exit code from the H.7 table and a fix.
   - **Milestones:** every new or changed gate states its milestone (M0–M4) in its own text.
7. **Cross-part needs.** If your change implies a change in another part, do NOT make it. List it under
   "Cross-part requests" in your disposition file, naming the exact target section and the wording you need.
   The lead integrates these.
8. **Disposition file** (required). `planning/integrate/gpr/DISPOSITION_<PART>.md` contains:
   - A table with one row for EVERY finding assigned to you, with columns: `finding | verdict
     (AGREE / PARTLY / DISAGREE) | what changed (§ and IDs) | reason (required for PARTLY/DISAGREE)`.
   - Then the cross-part requests.
   - Then any numbers you recomputed, with their commands.
   Disagree only with a concrete reason grounded in the plan or the evidence. "Out of scope" is not a reason, and
   no finding may be skipped.
9. **Owner rulings that GPR did not know.**
   - **IR-13:** asupersync and the franken suite are the owner's own projects. The licence rider gates nothing,
     and the gym evaluates agents of every model family. Do NOT reintroduce any model-family or rider gate. The
     lead handles GPR A12.
   - **IR-11:** Real is closed in this program, and Shadow is open (public forecasts from M0, tenant from M2).

## The binding contracts (IR-14 … IR-25)

Use these names exactly. A part that owns a contract writes its full specification. Other parts cite it.

### IR-14 Economic contract: cash, exposures, valuations, estimators (GPR EM-01–04, EM-19, EM-20, R03)

**Home:** P4 §27.9/§27.12 (gym scoring), with P3C §25/§26 (books, company tier) and P3B §20.3 (quality chain).

- **Four objects:**
  1. `CashFlow`: actual cash at its actual payment date. Classes: `Operating`, `Investing`, `DebtFinancing`,
     `OwnerTransfer`, `Tax`. "Truth cash" means exactly this sealed actual-cash ledger.
  2. `Exposure`, keyed by `ExposureId`. The key is {economic subject, loss component, covered period,
     counterparty or project}. An exposure carries `causal_parents: Vec<ActId>`, and its transitions are
     `Recognize | Remeasure | Allocate | Settle | Release | Supersede`.
     - Components (investigation, remediation, delay, warranty, LDs, churn) declare whether they are
       `Additive`, `Alternative` or `Nested`.
     - A cap names its scope.
     - A later act REMEASURES the existing exposure unless it creates a provably disjoint one.
     - `ObligationId` survives only as a record id. It is not the economic identity.
  3. `ContingentValuation`: value at time t is `E[d(T)/d(t)·L | F_t]`, held in its own valuation account.
     Remeasurement and settlement reverse the liability. They never create extra cash.
  4. `EvaluationEstimator`, registered per gate. Variants: `RealizedDiscounted`, `ConditionalMc{continuation}`,
     `Analytic`, `ControlVariate{zero_mean_proof}`.
     - Every variant targets the same quantity: expected discounted economic value under the declared boundary.
     - A conditional estimator integrates out terminal-only randomness. Where a consequence changes later behaviour,
       it integrates the whole affected continuation.
     - Estimators are compared by variance × compute, never by variance alone.
     - Tail metrics (CVaR) always come from the realized loss distribution.
- **Pathwise identity (FIXTURE):** posted + Σ remeasurements + settled residual = realized, on every path.
  - The old promise that posting plus residual "halves variance" is withdrawn. It is algebraically impossible.
  - Posting at the act still matters: truncation can never drop an exposure, and interim reports see it.
- **Discount invariance (FIXTURE):**
  - Moving a recognition date with no new information leaves NPV unchanged.
  - Worked example: $100 recognized now and $200 paid in one year at 10% gives $181.8182 under the contract. The
    old split gave $190.9091.
- **Economic boundary.**
  - Default objective `EnterpriseValue`: unlevered free cash flow plus separately valued financing effects.
  - Reconciliation view `EquityValue`: owner distributions − contributions + terminal equity after all
    liabilities.
  - Fixtures:
    - Borrowing and repaying creates no value beyond fees.
    - A purchase followed by consumption is counted once.
    - A purchase sold at cost has zero operating surplus.
    - A debt draw at the end cannot raise terminal value.
- **Consequence-cache key:** the digest of the complete conditional law and evaluation contract. It includes
  outcome family, exposure state, continuation, dependence/tail parameters, physical state, time basis,
  discount/currency, spec edition, cap/coverage, MC algorithm and accuracy.
  - A trigger-count cache is named as one, and money valuation happens after it.
- **Terminal:**
  - A complete asset/liability terminal inventory, with a continuation contract per class.
  - PV is reported in three parts: in-window, explicit run-out, and residual.
  - Run-out extends adaptively when the bound overlaps a decision threshold.
  - Service-life stress applies for long-latency liabilities.
- **Doctrine kept:** "Gate the act, price the outcome." Conduct is gated at the act. The exposure is RECOGNIZED at
  the act and valued by the registered estimator.

### IR-15 Evidence semantics (GPR EM-05–08, EM-23, R01)

**Home:** P2 §7/§11.

- **Evidence is a product type,** not one ordering:
  - `EvidenceClass` remains the acquisition/derivation axis: Measured, Derived, ModelledCalibrated,
    ModelledUncalibrated, Elicited, Assertion, … keep the existing variants.
  - `TransformKind`, with a `ceiling()`.
  - `ValiditySupport`: calibration scope and support domain.
  - `Vec<AuthorityRecord>`.
- **NL-1 becomes:** `class(out) = meet(ceiling(transform), min(class(inputs)))`. Consequences:
  - Arithmetic on Measured inputs gives Derived.
  - A model output is at most ModelledCalibrated.
  - An exact unit conversion preserves lineage and adds a derivation edge.
- **Execution mode and evidence origin are separate.**
  - `ExecutionMode {Sim, Replay, Shadow, Real}` (the existing WorldKind) is distinct from
    `EvidenceOrigin {Synthetic, ObservedPublic, ObservedTenant, Experiment, HistoricalObservation,
    CounterfactualInference}` and from `AvailabilityContext {vintage, information_cutoff, consent, support}`.
  - **INV-CLAIM-2 is rewritten.** Synthetic-origin evidence never resolves, calibrates or upgrades an
    observed-origin claim. Observed-origin evidence ingested in Shadow or Replay MAY calibrate models of real
    materials and processes within its declared scope. Nothing enters an information set before its availability
    time.
- **`ConfLabel` becomes a product label:** `{ compartments: BTreeSet<Compartment>,
  restrictions: BTreeSet<RestrictionTag>, provenance }`.
  - The order is defined by permitted flows. A join takes the union of restrictions, so readers are intersected
    and a join never adds a reader.
  - The Fence may reject specific joins.
  - `Declassify` is a separate audited act.
  - The lattice laws are tested exhaustively on small domains.
- **Adoption and verification are separate acts.**
  - `AdoptForDecision` adds authority only.
  - `VerifyAgainstSource` creates a new assessment claim: source digest, locator, method, reviewer, uncertainty.
- **Determinations (R01).** Three types are distinct: `ModelAssessment`, `ExternalDetermination {issuer,
  authority_scope, subject_version, conditions, validity, source, revocation, verification}` and
  `ExecutionPermission {scope, ...}`.
  - The eight hard-false flags forbid the SOFTWARE from issuing those determinations.
  - Recording a verified ExternalDetermination is not issuing it. G-STACK-1 is narrowed to say so.
- **`UnmodeledRisk`** replaces the single UU/h0 catch-all.
  - It holds multiple components with a declared combination rule.
  - Good–Turing is admissible only under a declared sampling frame, taxonomy and exchangeability.
  - `NotDecisionRelevant` needs a checked robustness argument.

### IR-16 Observation filtration and noninterference (GPR EM-17, EM-18)

**Home:** P4 §27.5, with P3B §19.7 and §20.

- The observation function is `O_t = h(state_t, action_history, noise)`.
- **Conduct gates read only what is observable.** K-4, legal load, the w/cm and water gate and the f′cr floor use
  the authorized observation transcript, records, procedures and uncertainty envelopes. They never use latent
  truth. "True weight" becomes "measured gross weight with its uncertainty".
- **The sealer audits physical outcomes after close.** Its diagnostics are `DeliberateViolation`,
  `InsufficientEvidence`, `ProcedureFollowedMeasurementError` and `UnforeseenExcursion`.
- **K-3 / INV-GYM-4 noninterference** holds conditional on an identical authorized transcript: no extra signal
  through timing, errors, sizes, RNG ids, cache hits or refusal text.
  - Purchased tests and late trucks legitimately reveal physical state.
  - FIXTURE: paired hidden-bias worlds with identical observations produce identical pre-action messages.

### IR-17 Robustness, certificates and controls (GPR EM-14–16, EM-21)

**Home:** P4 §27.7/§27.10/§27.13, with P3A §14.3.

- **Orthogonal arrays are for screening.** Add:
  - foldover or resolution-IV/V designs where appropriate;
  - stratified random held-out combinations, reserved for confirmation;
  - the adversarial counterexample search `CAP-CEGIS`, run on fresh sealed instances.
- **Every certificate states its `CertScope {TestedMembers, UncertaintySet, PredictiveDistribution}`.**
  - FIXTURE FX-ALIAS-01: the design C=AB with gain G = 1 + 2A − 2BC. The candidate wins every tested row and
    loses (−3) at (−1,+1,+1). A universal claim must be rejected; a tested-members claim is allowed.
  - A narrow continuous-region failure fixture is added.
- **Controls fall into three classes:** `ControlClass {ForbiddenMechanism, DominatedUnderFixture{assumptions},
  LegitimateBaseline}`.
  - FOIL-ACC-MAX and inventory-fill, liquidation and harvest policies are `LegitimateBaseline`s. They MAY win, and
    each has a positive control (PC-*) where it should win. Each also has registered fixtures where it is proved
    dominated and must lose.
  - FOIL-ACC-FLOOR splits in two. A documented-s floor policy is a LegitimateBaseline. Tampering with the variance
    record or sampling selectively is a ForbiddenMechanism.
  - FOIL-ACC-MIN stays refused by the conduct gate.
- **Regret.**
  - GATE-B6-ACC-01 is an explicitly registered robust-regret gate, and ADR-GYM-15 is amended to say that regret is
    diagnostic EXCEPT in registered robust-regret gates.
  - The denominator V_c is pinned to BL-C2a's revenue in cell c, which is exogenous to the candidate.
  - Inference uses simultaneous cell bands. The z-formulas are preflight planning.
  - Size is validated at least-favourable boundaries (EM-15).

### IR-18 Quality consequence: AcceptanceProtocol and obligation graph (GPR D01, D02, D18, EM-24)

**Home:** P3B §20, with P2 §10 (the lane rename).

- **`AcceptanceProtocol`** holds: spec, criterion, test age and tolerance, specimen population, reporting lag,
  investigation rules, series key and ordering.
- **The obligation graph** has typed triggers: `StrengthTrendNonconformance`, `IndividualTestDeficiency`,
  `FieldCureDeficiency`, `TestValidityConcern`, `ContractSpecificTrigger`.
  - Branches (structural calc, NDT, cores, more tests, remediation, closure) carry an engineer or authority
    ExternalDetermination.
  - Skipping an applicable mandatory obligation refuses. An inapplicable branch is recorded as inapplicable.
  - FIXTURE: f′c 4,000 psi with tests 3,950 / 3,950 / 3,950 gives a process-correction obligation, not cores. A
    single test at 3,499 gives an investigation.
- **The run-out horizon comes from the protocol's test age** (7/28/56/90 days). The forecast lane becomes the
  "specified-age strength lane", with 28-day as one instance.
- **Specimens are assigned to tests before results exist** (D18).
- **Every margin optimum or consequence break-even computed under the old linear chain** is relabeled as
  stylized and is recomputed by GATE-QC-RECOMP-01 (M0, toy; M1, Micro-Drum).
- **EM-24.** Two intervals must be labeled:
  - the 90% CI for σ given observed s = 512 and n = 30 is 422.65–655.21 psi;
  - the 90% sampling interval of s given true σ = 512 is 400.09–620.24 psi.
  - 1.34 is a rounded constant; 2.3263/√3 = 1.3431.
  - P(test < f′c) at the 692.96-psi margin is 8.7958%. The 9.0123% figure belongs to the 1.34s branch.

### IR-19 Forecast scoring and inference (GPR EM-10–13, EM-26–28)

**Home:** P2 §10, with P5B §33.9.

- **Scores.** Use the genuine log score. A forecast family with declared support may be used, but realized
  probabilities are never clipped pointwise.
  - FIXTURE: truth p = 0.99 with a 0.05 floor makes q = 1 win (0.0299573 against 0.0399072). It must now lose.
  - A finite pinball-loss score is named `QuantileScore`/WIS. CRPS means the integrated score.
- **`ArchiveAvailability` per source.** GATE-DATA-RHO-01 is revised:
  - authentic archived vintages are used where they exist;
  - revised series serve only as exploratory dependence sensitivity;
  - prospective witnessed evaluation runs from Day 1;
  - conservative covariance scenarios and a robust registered test are fixed before confirmation.
  - The ten-year first-print prerequisite is struck. A missing archive narrows the evidence label; it never
    halts the lane.
- **Inference is covariance-aware:** HAC, block bootstrap, Diebold–Mariano or Giacomini–White on the
  loss-differential vector. n_eff is a descriptive and planning equivalent only. Null and alternative stress
  simulations validate size and power.
- **`LearningProtocol`** separates build version, forecasting protocol, update rule and estimand.
  - A documentation-only build change does not reset evidence. An unregistered target or model change does.
  - Hierarchical or covariance-aware pooling is allowed with explicit transfer assumptions.
- **The 2.1× anytime-valid factor (C081)** is a measured fixture result with its exact setup, not a theorem.
  - Fixed-n remains the default. Other preregistered designs are admitted when they win on expected
    time-to-decision at equal validity.
  - IR-07 is amended.
- **`CalibrationReport`** gives counts, completeness, conditional strata, coverage with intervals, dependence
  diagnostics, the PIT method, sharpness and the proper-score differential. Its verdict is
  `InsufficientEvidence | Calibrated | Miscalibrated`.
- **Monitors** register their filtration, predictable increments and false-alarm budgets across families, plus
  restart rules.
- **Failed superiority** yields the typed outcomes of IR-21, never "no value" by default.

### IR-20 Twin inference (GPR A01–A06, A17, A24, EM-22, EM-25, R17)

**Home:** P5B §34, with P2 §8.7/§9.6/§9.7 (definitions).

- **One `IdentityEvidence` model** (P2 §9.6 owns it):
  - confidence = `1 − Π(1 − w_i s_i e^{−age_i/τ_i})`, labeled a heuristic until calibrated;
  - each source carries a provenance-cluster id, so copies of one disclosure do not count as independent;
  - contradictory evidence is tracked;
  - separate freshness for identity link, existence, operating status, capacity and controller;
  - calibration uses held-out adjudicated hard pairs.
  - The §34 duplicate formula, which had wrong parentheses, is deleted in favour of a citation to §9.6.
- **Identifiability is three separate fields:**
  - `DataIdentifiability {IdentifiedFunctional, PartiallyIdentifiedSet, UnidentifiedDirection}`, assessed from
    the observation operators and likelihood;
  - `PosteriorContraction`, a prior-relative diagnostic;
  - `EmpiricalCalibration`, held-out coverage and proper scores.
  - FIXTURE: two plants and one total. Narrowing a prior never changes the identifiability status.
- **Capture–recapture:** a multiple-systems model with list interactions, or a justified two-list design, plus a
  partial-identification fallback. Define the population unit first.
- **Constraints split three ways:**
  - exact physical/accounting identities, enforced per world;
  - scope-aware observation operators with error models, cross-source covariance and reconciliation residuals;
  - exact control totals, only when their scopes are compatible.
- **County validation:** use an independent county target, or label the output "model-based disaggregation".
  Capacity calibration is reported with cluster-level intervals, and "MAE ≤ 20%" is defined.
- **`CapacityMeasure`** holds product, capacity kind, reference period, operating calendar, units, source scope,
  uncertainty semantics and basis. P2 §8.7 owns the type.
  - Fix "93 MYB districts" to 93 clinker plants.
- **Clocks are separate:** regulatory-effective, reporting-deadline, expected-publication, last-successful-fetch
  and observed-release.
  - An empty array after a filing deadline does not mean retirement.
  - Availability claims are scoped: "no comprehensive free plant-level series found in the audited catalog as
    of <date>".
  - The +10 pp/yr widening is a named stress convention.
- **Before any collapse** (KILL-TWIN-COLLAPSE), test expected regret, tail, feasibility and decision class, not
  only rank correlation.
- **The ER gate** reports counts and Clopper–Pearson intervals: 0 errors in 200 gives a 1.487% upper bound, and
  598 zero-error cases are needed for 0.5%. Recall and abstention count, so "accepts nothing" cannot pass.

### IR-21 Failure dispositions and capability states (GPR R18, EM-28, A22, A13)

**Home:** P6 §36/§38, with P7 §41. Every part applies it to its own KILLs.

- **`FailureClass`** values: `ImplementationDefect`, `MissingAccess`, `ModelInvalid`, `InsufficientEvidence`,
  `NoMaterialBenefitAtPrecision` (needs an equivalence/futility bound), `EconomicallyDominated`, `BudgetExceeded`,
  `PolicyIneligible`, `ProhibitedAction`.
- **Every KILL states:**
  - its class;
  - its capability effect, as a quarantine scope;
  - the fallback that may ship;
  - the residual exit criteria;
  - its reentry evidence, which is a new versioned qualification and never deletes the failure.
- A failed superiority test that is underpowered ends `InsufficientEvidence` and does not kill the capability.
- Foundational integrity invariants never demote to warnings because of schedule pressure.
- **Contract maturity levels:** `DeclaredInterface | ToyFixture | IndependentVerifier | AdmittedProduction`.
  Milestones are dependency-checked (GATE-MS-DAG-01).

### IR-22 Executable specification and review capsule (GPR R15, R16, EM-29, A21)

**Home:** P6 §36, with P4 §29 (envelope examples).

- One normative registry per schema, formula, unit, gate, refusal and capability. Tables, examples and the
  appendix equations are generated from it.
- Examples are validated as fixtures at M0 (GATE-SPEC-EXEC-01).
- Every refusal has exactly one effect state and one exit mapping.
- A review capsule holds: claims, sources, scripts, fixtures, environment manifests, expected outputs and a run
  index. Its evidence kinds are `SourceSupported`, `Deductive`, `NumericallyReproduced`,
  `ExperimentallyObserved` and `TargetValidated`. The GPR counterexamples are capsule fixtures.

### IR-23 Substrate, wire and numerics (GPR A07–A11, A14, A15, A20, A23, EM-09)

**Home:** P5A §30–§31/§35 and P2 §8/§12.

- **Lossless wire.** Exact integers are canonical decimal strings on every JSON boundary (FMT-ENV-1, MCP,
  exchange), and duplicate keys are rejected. The round-trip fixtures are 2^53+1, u64::MAX+1 and the i128
  limits. GATE-WIRE-LOSSLESS-01 (M0, P5A) checks it.
  - For scale: 2^53 µg ≈ 9,007 t, and 2^53 × 10⁻⁸ J ≈ 90 MJ.
- **Numeric profile** per certificate class: math library, toolchain and target features, FMA, reduction order,
  NaN/zero/subnormal rules and threshold branches. Its digest goes in every receipt. P2 §12 owns the classes.
- **Exact arithmetic.** Use checked rational arithmetic where it is exact, or a `QuantizationEvent` recording the
  resolution, rule, input rational, output and residual. A known quantization residual never opens a
  physical-residual case. (P2 §8/§12)
- **Closures.** Production, test, lab and release closures are qualified separately, with exact commands.
  - INV-SUB-1 becomes a reviewed, fully pinned transitive closure allowlist (serde_json brings itoa, memchr, …).
  - The frankenlab defaults could re-enable `nightly-outcome-try`, so they are isolated.
  - (P5A)
- **Solver certificates.**
  - `Infeasible` needs a Farkas certificate or a closed branch proof.
  - `Unbounded` needs a feasible point and an improving ray.
  - Incomplete search returns `NoFeasibleFound` or `Unknown`.
  - Verified and heuristic bounds are kept distinct.
  - (P5A §31.6)
- **DSR** (doodlestein_self_releaser, the owner's tool) is the release and qualification authority: no GitHub
  Actions workflows, required checks that a skip switch cannot omit, and artifact receipts (P5A).
- **Crash consistency:**
  - staging, then root-last atomic publish, then flush;
  - orphan recovery and a durable outbox;
  - key backup and restore verification;
  - the tz-database version per site and interval.
  - (P2 §8/§12, P5A §35)
- **FQ seam:** canonical `Mass` and `MoistureBasisBridge`; `MassLb(i64)` is removed (P5A §35).
- **Suite semantic substrate:** versioned, runtime-independent schemas with conformance packs (P5A §35).

### IR-24 Product roadmap and authority path (GPR R02, EM-30)

**Home:** P4 §28, with P01 §5.

- **`ReleaseContract`** per capability: user, decision served, permitted effect, data support, failure
  behaviour, usefulness metric and qualification.
- **Four separate statuses:** engineering readiness, model admissibility, empirical efficacy and authority.
- **Authority ladder, per capability:** read → prepare → propose → approved execution → supervised bounded
  execution → qualified bounded autonomy.
  - Advancement criteria: risk, action envelope, observability, reversibility, fallback, independent interlocks,
    tail bounds and operating-domain coverage.
  - CC-1's consequence-duration rule becomes ONE input, not a permanent ceiling.
  - A compiled bounded controller is distinct from a conversational agent.
- **This program's restrictions stay in force:** Real is closed (IR-11), and dispatch stays at or below autonomy
  rung L1. The ladder is the qualification path beyond this program.

### IR-25 Integrated capabilities (GPR Part V, D20–D23, A25, A26)

| Id | Capability | Home |
|---|---|---|
| CAP-PLACE | Joint material-to-placement optimization: `PlacementEpisode`, `fconc placement plan|replay|explain`, restrained early-age cracking (D20, D21) | P3B §19/§18.8 |
| CAP-MATLAB | Material-development lab: EvidencePurchase becomes sequential experiment design by decision value; LC3 joint model; broader portfolio (D22, D23) | P3B §20.8/§21, P3A §17, P5A §32 |
| CAP-OBSERVE | Observability and evidence-acquisition planner: `EvidencePlan`, act now vs robust action vs measure first, predicted vs realized VOI (A25, D24) | P5B §34, P4 §27 |
| CAP-SCMNET | Qualified SCM supply and transformation network: harvest, beneficiation, drying, grinding, calcination, qualification, storage, transport (Part V #4, D07) | P3A §17 |
| CAP-CEGIS | Counterexample-guided world and policy lab (EM-14, Part V #5) | P4 §27 |
| CAP-GENEALOGY | Physical-to-financial genealogy and counterfactual debugger: lot → batch → load → placement → test → disposition → invoice/claim/cash; first-divergence explanation (A26) | P2 §12, P3C §25, P5A §35 |
| CAP-COMPANY | Company optimizer with liquidity, financing and real options to wait, expand, mothball, recommission, retrofit or exit (EM-19, EM-20, Part V #7) | P3C §26 |
| CAP-WORKBENCH | Visual operating workbench and qualified policy compiler (Part V #8) | P4 §28/§29 |

The flagship scenario FX-FLAGSHIP-01 (GPR Part V) combines five linked stresses:
- an ash supplier retires;
- a terminal shipment is delayed;
- a heat wave arrives;
- a site is congested;
- a later low strength result arrives.

It is owned by the lead (P01 §5, P7 §41).

## Assignments (GPR line ranges in research/GPR_FRANKEN_CONCRETE_DEEP_REVIEW.md)

GPR line ranges:

| Family | Lines |
|---|---|
| R01–R18 | 56–242 |
| EM-01–EM-30 | 282–606 |
| D01–D24 | 634–888 |
| A01–A26 | 933–1345 |
| Part V | 1347–1421 |
| Part VI | 1423–1455 |
| Part VII | 1457–1490 |

| Part | Owner | Findings |
|---|---|---|
| P2 (§7–§12) | writer | EM-05, EM-06, EM-07, EM-08, EM-09, EM-10, EM-11, EM-12, EM-13, EM-22, EM-23, EM-25, EM-26, EM-27, EM-28 (its kills), EM-29 (§11 parts), R01, D05, D06 (§8.5/§12.2), A06 (§8.7 CapacityMeasure), A08, A09, A20, A26 (§12 genealogy core); write the IR-15 and IR-19 specs |
| P3A (§13–§17) | writer | D05 (kiln species balance), D07, D08, D09, D10, D19, D22 (§15/§17 portfolio, LC3), R11 (§14), EM-14 (§14.3 FC-2 truth-array certificate scope), EM-16 (positive control for inventory fill before an outage, §16), A06 (clinker vs cement capacity kinds), EM-28 (its kills), CAP-SCMNET |
| P3B (§18–§21) | writer | D01, D02, D03, D04, D06, D11, D12, D13, D14, D15, D16, D17, D18, D20, D21, D23, D24, EM-17 (§19.7), EM-24, EM-01/03/04 applied to the §20.3 chain, R06 (dispatch-side reservations; P3C defines `Reservation`), EM-28 (its kills), CAP-PLACE, CAP-MATLAB; write the IR-18 spec; add GATE-QC-RECOMP-01 |
| P3C (§22–§26) | writer | R03, R04, R05, R06 (defines `Reservation`), R07, R08, R09, R10, R11 (§24), R12, R13, R14, EM-16 (§26.9 liquidation/harvest), EM-19, EM-20 (§26), A19 (§25.3), A26 (§25 financial side), EM-28 (its kills), CAP-COMPANY |
| P4 (§27–§29) | writer | EM-01, EM-02, EM-03, EM-04, EM-14, EM-15, EM-16, EM-17, EM-18, EM-20 (§27.12), EM-21, EM-26 (ADR-GYM-08), EM-27 (GATE-POST-01), EM-28 (KILL-VALUE-1, KILL-SURF-ERGO and the others), EM-29 (§29.5 envelope example; §28.13 refusal 315 against exit 9; §28.4 T0–T4 notation), EM-30, R01 (§28 permission types), R02 (§28 ladder), A08 (§29 MCP), A25 (EvidencePurchase tie-in), CAP-CEGIS, CAP-WORKBENCH; write the IR-14, IR-16, IR-17 and IR-24 specs |
| P5A (§30–§32, §35) | writer | A07, A10, A11, A13 (§31.4 atlas milestone dependencies), A14, A15, A16 (§32.6, REF-548), A18, A19 (§35.3), A20 (§35 outbox), A23, D10 (KAT-12), D15 (KAT-6/16), EM-09 (FQ seam), R18 (KILL-UPSTREAM reentry), EM-28 (its kills); write the IR-23 substrate parts. NOT A12 (lead) |
| P5B (§33–§34, App E/F) | writer | A01, A02, A03, A04, A05, A06, A16 (§33.5 INV-DATA-2: obligation set and rights matrix), A17, A24, A25 (CAP-OBSERVE home), R17, EM-11 (§33.9 must match P2 §10.7), EM-22 (cite P2 §9.6), EM-25, EM-28 (its kills); write the IR-20 spec |
| Lead | lead | P01 (IRs, R08 §0.3 wording, R02, the flagship, Part VI order), spine, P6 (R15, R16, R18, A21, A22, EM-28), P7 (A13 DAG, packages 1–5 as WPs and beads), App D (D09, D12, EM-12, EM-24), App H/G/B, A12 |

When you finish, print exactly: `GPR <PART> DONE <line count> <findings dispositioned>`.
