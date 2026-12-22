## 36. Verification doctrine

### 36.1 Four claims that are never conflated

| Claim | Question | Evidence that can support it | Evidence that cannot |
|---|---|---|---|
| **Code correctness** | Does the kernel compute what its CONTRACT says? | Unit tests, known answers (KA-CON-*, KAT-*), pinned oracles (HiGHS, fsci, fnx, SciPy, matdb parity), property tests, replay | A gym receipt |
| **Model validity** | Does a world member behave like the plant along the axes that flip a decision? | Rung-2 references, analytic comparators, public calibration data, B2-RANK per decision family (§18, §27) | Agreement with a sibling family (A-02) |
| **Policy skill** | Does a frozen artifact beat the registered baselines across the truth array? | Sealer receipts: CRN-paired, α-spent, intersection-union, typed control audit passed (positive controls won, dominance fixtures lost; IR-17), scoped by `CertScope` | Dense KPIs; agent-declared results; transcript replay alone |
| **Real-world effect** | Did a ratified ConfigArtifact change outcomes at a real tenant? | Registered pilots with pre-committed power on tenant data; a DistillationReceipt linking it to its policy | Sim receipts (INV-P3); public-lane skill |

A statement in any envelope, report or scorecard names which of these four claims it makes. A receipt that supports one claim is refused if it is cited for another (FCONC-REF-4xx claim limits, §11).
Each claim also records its evidence kind (IR-22; §36.5). Evidence that is synthetic in origin never supports
model validity or real effect for an observed system (IR-15).

### 36.2 Rules

1. **Register before resolve.** Forecasts, power calculations, gate thresholds, truth arrays, foils and exploit batteries are committed to the ledger before the data or draws that resolve them exist (INV-P4).
2. **Every gate has a record.** A record holds the arithmetic, the command, the inputs' digests and the result. A gate without a record has not passed (§S4 item 4).
3. **Oracles are pinned and dev-only.** A disagreement with a pinned oracle is a defect until it is explained in a record. No oracle enters a production closure (R-02).
4. **Known answers are fixtures, not telemetry.** DR worked examples, KA-CON-* and KAT-* are arithmetic fixtures (B4). Some DR examples do not reproduce from their printed inputs; for example, the adverse fleet case needs an unstated input. They are kept with that defect recorded (E230–E235).
5. **Exploits and foils are evidence about the scorer.** A planted exploit's detection rate is reported as finite-coverage evidence (Clopper–Pearson bounds), never "n/n" (X1).
6. **Silent numbers fail closed.** fnx's silent weight default of 1.0 and similar defaults are refused at the boundary, never inherited (E-rows in MOR_CASE Part B).
7. **Fixtures carry dates.** Regulatory, incentive and price fixtures carry their as-of date and are re-verified on a schedule. The X6 §45Q notices are FACT[U] until re-verified (R-10). IRS Notice 2026-50 (IRB 2026-36) is pinned and assessed by GATE-REG-06 (§23); it does not stay a vague reference.
8. **Failure is typed** (IR-21; GPR R18, EM-28, A22).
   - A gate that does not pass ends in one `FailureClass`. A kill that fires states five things:
     - its class;
     - the capabilities and claims it quarantines;
     - the fallback that may ship;
     - the residual exit criteria;
     - the evidence that would re-enter it.
   - **Terminal records** (IR-27 F27, IR-28 G01). A milestone exits when every gate listed for it has one: a pass;
     a fired kill; an `InsufficientEvidence` verdict that meets the IE bullet below; or a `NotRun{reason}` record
     for a data-conditional gate (§41). One rule governs all five milestones.
   - **A fired kill is terminal** once its disposition is recorded, its quarantine is in force and the gates its
     fallback depends on are green. That is §36.4's default residual exit.
     - An integrity kill (seal, exploit, determinism, conservation, known answers) never demotes to a warning. The
       milestone exits only with every claim that depends on the breached invariant quarantined, and with
       GATE-KILL-COHERENCE-01 green for that state.
   - **IE verdicts** (IR-28 G01, G02). A superiority or non-inferiority gate whose interval still includes the
     required benefit ends `InsufficientEvidence` and fires no kill. `InsufficientEvidence` is never a fired kill's
     class.
     - The verdict is terminal only when two things hold: the gate's registry row has `ie_allowed`, and the run met
       the design registered before it. That design fixes n (for a data-clock gate, the deciding date and the n it
       yields), α and its family, the margin, and the power at the margin.
     - The record prints the achieved n and the design power. A run short of its registered n is not terminal.
     - Under the verdict the claim stays refused and the named fallback ships, but nothing is quarantined and no
       modelling content is removed. Where a kill's fallback is a simplification, the simplification claim stays
       refused and the richer model stays scored.
     - Integrity, conservation, known-answer, seal and exploit gates have no IE outcome.
   - **Labels that are not a gate's verdict.** Two records carry the `InsufficientEvidence` label without being a
     gate's verdict, so neither needs `ie_allowed`:
     - **Report gates.** GATE-CAL-01, GATE-ID-CAL-01, GATE-OBS-02, GATE-DATA-RHO-01 and GATE-POST-01's
       per-stratum calibration leg pass when their report is produced to its registered specification. An `InsufficientEvidence` value inside the report is the report's
       verdict on a stratum or lane, and the claims it would support stay refused.
     - **Kill-only IE records** (`ie_only` in `kills.toml`). The kill's trigger was evaluated and neither confirmed
       nor excluded. The record fires nothing, quarantines nothing and keeps the guarded claim refused. It is the
       kill's record and never stands in for the record of the gate the kill reads. Where that gate's own result
       is inconclusive, the gate needs `ie_allowed` and a registered design.
   - **One α ledger per claim** (IR-28 G02). The ledger is keyed by `TaskEquivKey` in the gym and by `ClaimKey`
     (capability, comparator class, population) elsewhere.
     - Reruns of one claim spend α_i = 2α₁/[i(i+1)], where α₁ is the claim's registered first-run level, so the
       total stays ≤ 2α₁.
     - A rerun never starts at fresh α. This covers the forecast lanes.
   - Reentry is a new versioned qualification. It never deletes the historical failure, and negative evidence is kept.
   - Foundational integrity invariants (INV-P1…P9, the conservation identities, the sealer boundary) never demote to
     warnings because of schedule pressure.
9. **Evidence has a clock** (GPR R18). Every evidence-dependent gate names the earliest date its evidence can exist:
   a specified test age, a release cadence, a season length or a tenant export. Milestones depend on those clocks
   and on contract maturity (IR-21), not on calendar hope. A fallback is a first-class state with its own exit,
   not an apology.
10. **The specification is executable** (IR-22; GPR R15, A21).
    - One normative registry per schema, formula, unit, gate, refusal and capability is authoritative. It records:
      - ids and owning modules;
      - type schemas and prerequisites;
      - milestone introduction;
      - admission predicates and evidence requirements;
      - fallbacks, reentry conditions and public-claim effects.
    - The gate registry is `registries/gates.toml` (FMT-GATE-1; App. H.1). Its `ie_allowed` flag and registered design
      decide mechanically whether an `InsufficientEvidence` verdict is terminal (rule 8; IR-28 G02).
    - Every gate run writes a gate record (FMT-GATEREC-1; `fconc-core::gaterec`; IR-29). It holds the gate id and
      leg, the verdict (`Pass`, `Fail`, `InsufficientEvidence{design}` or `NotRun{reason}`), the command line,
      input digests and capture times, seeds and the `ToolchainPin`, the arithmetic, and the digest of its run
      log. The run log is JSON lines, one event per step, and the record recomputes byte-identically from it
      (FX-GATEREC-01). This is how §0.5's condition 4 is checked. A `Fail` is terminal only through the kill that
      reads it (rule 8).
    - The prose reference tables, command schemas, robot-docs, App D equations and conformance fixtures are generated
      from it. Explanatory narrative stays handwritten.
    - GATE-SPEC-EXEC-01 decodes every example as a fixture.
    - FX-SPEC-MUT-01 mutates one registry dependency or unit type and proves that the inconsistent documentation
      cannot be released.
11. **Negative findings are scoped** (GPR R17). "Not found", "no free source" and "unavailable" name the catalog or
    search that was performed, its date and its access route. They are never universal (§33).
12. **Numbers the review changed are reproduced, not trusted.** The review capsule (§36.5) re-derives each one, and an
    old VERIFIED label is never carried forward because new code still prints the same number.

### 36.3 What verification never claims

These map onto the eight hard-false flags (§11): compliance, acceptance, qualification, EPD verification, competition-law clearance, structural sign-off, reserve disclosure and execution authority. A gate record can say "the evidence state is X as of t". It cannot say "the plant complies". It can record a verified `ExternalDetermination` made by an
authority with its scope, conditions, validity and revocation. Recording one is not issuing it (IR-15).

### 36.4 Failure dispositions (IR-21)

Each kill row in §38 and its owning section states every column of this table.

| Field | Content | Example (KILL-FCST-1, §10) |
|---|---|---|
| `FailureClass` | ImplementationDefect, MissingAccess, ModelInvalid, NoMaterialBenefitAtPrecision, EconomicallyDominated, BudgetExceeded, PolicyIneligible or ProhibitedAction. The enum also holds InsufficientEvidence, which is a gate's verdict and never a kill row's class (IR-28 G01) | read from the evidence, never assumed (§10.7 governs): NoMaterialBenefitAtPrecision, ModelInvalid, ImplementationDefect or ProhibitedAction. An underpowered or straddling result is an `InsufficientEvidence` verdict, not this kill (IR-28 G01, G09) |
| Quarantine scope | The capabilities and public claims withdrawn, and no others | public-lane skill claims only |
| Shippable fallback | What still ships, with its own exit | descriptive proper-score calibration reports, monitors and the prospective tape, which keeps accruing |
| Residual exit | The criteria the milestone uses in place of the failed gate. By default (IR-28 G01): the disposition is recorded, the quarantine is in force and the fallback's gates are green | the tape stays witnessed with 0 late registrations (GATE-FCST-01) |
| Reentry evidence | A new versioned qualification | a new registration on fresh prospective data, spending the lane's next α_i on its ledger (α₂ = α₁/3; IR-28 G02); the failed record is kept |

- **NoMaterialBenefitAtPrecision** needs a registered equivalence or futility bound. Without one, an underpowered null
  is InsufficientEvidence.
- **Residual exits are never circular** (IR-28 G01). A residual exit is never the failed gate's own pass rule, nor
  the negation of the kill's trigger. A condition that reopens the question is Reentry. A kill names criteria
  beyond the default only where its milestone needs them.
- **Coherence.** GATE-KILL-COHERENCE-01 (M0 registry; re-run at each milestone) evaluates every milestone with each
  registered kill fired, and again with each `ie_allowed` gate set to `InsufficientEvidence` and each kill-only IE
  record set (IR-28 G09). It proves
  that the remaining advertised product is internally coherent: no surviving claim cites a quarantined capability or
  an unearned verdict.
- **Typed quarantine.** A source outage quarantines its source-dependent claims and keeps the work toward restored
  access. A failed solver certificate quarantines that solver family and forbids "exact" claims from it, without
  erasing the roadmap.

### 36.5 The review capsule and evidence kinds (IR-22; GPR R16)

The capsule is the reproducible package behind every plan-level number. It lives at `planning/integrate/gpr/` and,
from M0, at `registries/capsule/`.

- **What it holds.** Claims, sources by digest, scripts, fixtures, environment manifests, expected outputs and a run
  index.
- **Evidence kinds.** Every capsule entry has one kind:
  - `SourceSupported`;
  - `Deductive`;
  - `NumericallyReproduced`;
  - `ExperimentallyObserved`;
  - `TargetValidated`.
- **What it covers.** The GPR counterexamples are capsule fixtures:
  - FX-POST-IDENT-01 and FX-DISC-01;
  - FX-ALIAS-01;
  - FX-SCORE-FLOOR-01;
  - FX-QC-BRANCH-01;
  - FX-TWIN-CONF-01 and FX-TWIN-IDENT-01;
  - the H-3 ncMgO term;
  - the yield and bridge-rounding cases;
  - the chloride aging case;
  - the DOE cohort shares;
  - the Clopper–Pearson bounds.
- **The recompute scripts.** The writers' scripts are kept under `planning/integrate/gpr/scripts/`. Each runs with
  `python3 -I -S`: stdlib only, no required argument, no absolute path. `scripts/RUN_INDEX.md` lists the reproduction
  set with its pinned stdout digests, and separately the lint tools, whose output follows the current text
  (fresh-eyes FE1-10).
- **GATE-CAPSULE-01** (M0). A clean checkout re-runs every script in the reproduction set under `python3 -I -S` and reproduces every pinned digest exactly
  (or within its registered tolerance). Each old conclusion is listed as changed, survived or unsupported. A missing
  script, a changed output or an unlisted conclusion fails the gate.

## 37. Gate register

<<GATES>>

The gates **due at each milestone** are listed in §41.

## 38. Kill criteria and fallbacks

Every kill names its fallback before the work starts. A kill that fires is a result, not a failure. It narrows the program to what survives.

Each kill's owning section states its IR-21 disposition: class, quarantine scope, shippable fallback, residual
exit and reentry evidence (§36.4). The table below indexes them.

<<KILLS>>

## 39. Pre-mortem and risk register

### 39.1 Pre-mortem: "it is month 18 and the program failed". Why?

| Id | Failure story | Early signal (month) | Pre-committed response |
|---|---|---|---|
| PM-CON-01 | **Breadth and open M0** (the mining repeat): kiln physics, routing, precast and books start before `Micro-Drum-01` closes; many partial crates exist and zero receipts | Months 2–3: PRs outside the M1 crate allowlist; the M0 exit bead stays open past month 3 | GATE-SCOPE-01 is a hard local allowlist. M0 exit is the only priority until it closes |
| PM-CON-02 | **The synthetic-only gym**: incumbent dispatch and batch vendors and operators refuse read-only exports, so skill is shown only on synthetic worlds (E347) | Months 9–12: no signed read-only export agreement | The leakage reconciler (IW #8, §19) offers value with no model, to earn data access. The strength-forecast tenant lane (C083) needs only lab exports. Real claims stay `Unmapped` rather than overstated |
| PM-CON-03 | **Public-data decay and correlation collapse**: GHGRP Subpart H removed, state lists behind dashboards, loss-differential ρ ≥ 0.30 pushing every lane below n_req | Months 1–3: GATE-DATA-RHO-01; Federal Register notices | The Week-1 first-print archive with `ArchiveAvailability` per source (IR-19). Lanes stay `DescriptiveOnly{InsufficientEvidence}` until evidence suffices. KILL-DATA-GHGRP fires only on a confirmed repeal or discontinuation, or when its registered window expires, never at a filing deadline such as 2027-03-10 (IR-20) |
| PM-CON-04 | **A laundered national twin**: single-year CO₂ raking, NAICS contamination or MSHA hours converted to tons produce false plant outputs; a practitioner audit finds > 30% errors | Months 4–6: GATE-TWIN-ER-01 misses | Posterior-only quantities with provenance (FCONC-REF-8xx), and identifiability, contraction and calibration as separate fields (IR-20). KILL-TWIN-CAP quarantines unsupported plant claims; district and route functionals that pass stay |
| PM-CON-05 | **A sealer, licence or antitrust breach**: an agent reads seeds; a share-alike licence contaminates a fixture; pricing state is shared across seats | Months 2–3: GATE-SEAL-01 (M0 leg), GATE-DATA-01 (per-operation source rights). Month 6: GATE-FENCE-01 (ingest and join rows) | KILL-GYM-SEAL. Per-operation `SourceRights` and `LicenceObligations` (ADR-DATA-02). One adaptive seat |
| PM-CON-06 | **Acceptance mis-scored**: the gym promotes overdesign or floor-hugging where they are dominated, or forbids them where they are optimal, and practitioners dismiss it | M0–M1: GATE-QC-RECOMP-01; GATE-GYM-FOIL-01 positive controls | KILL-GYM-CTRL when the control audit fails (IR-27 F15): no mix-target promotion; only flip comparisons; the fixture, model or solver is investigated. Control cells are re-derived from the recompute (IR-17, IR-18). KILL-GYM-ACC covers B6 legs (i), futility, and (ii), worst-cell regret loss (IR-28 G09) |
| PM-CON-07 | **No distillation**: policies win in Sim, but no incumbent system can express them | M2: GATE-DISTILL-01 | KILL-DISTILL: Sim-only research claims; the agent's real role narrows to authoring configs directly under human review |
| PM-CON-08 | **Semantic drift**: a rejected type returns (MassLb), two formulas for one quantity coexist, milestone references become unsatisfiable (GPR A21) | M0: GATE-SPEC-EXEC-01, GATE-MS-DAG-01, GATE-SUITE-CONF-01 | Registry-generated tables and fixtures; FX-SPEC-MUT-01 blocks release on any inconsistency (IR-22) |
| PM-CON-09 | **Scoring artifacts mistaken for skill**: a clipped score, a posting-variance claim or a discount split rewards the wrong policy (GPR EM-01, EM-02, EM-10) | M0: GATE-CAPSULE-01, GATE-SCORE-01, GATE-POST-01 | The counterexamples are permanent capsule fixtures; an estimator is admitted only with its target and variance×compute record (IR-14, IR-19) |
| PM-CON-10 | **The desks never compose**: each desk passes alone, but the integrated episode fails or the workbench confuses operators | M2–M3: GATE-FLAGSHIP-01, GATE-WORKBENCH-01 | KILL-FLAGSHIP-1 quarantines the composite claim only; failing legs are typed and re-entered by versioned qualification (IR-21, IR-25) |

### 39.2 Risk register

| Id | Risk | Likelihood / impact | Mitigation (anchor) |
|---|---|---|---|
| RISK-01 | Providers update a model under one name, so family comparisons silently mix versions | High / medium | `AgentProvenance` carries the model id and version on every receipt; results pool only at a matching version (§27.16, §30.7) |
| RISK-02 | The asupersync and fastmcp versions diverge further (five identities today) | High / medium | Five closures; production, test, lab and release closures qualified against pinned transitive allowlists; frankenlab as an external CLI; Cx-free wire; versioned suite schemas; GATE-SUB-DRIFT-01, GATE-CLOSURE-01, GATE-SUITE-CONF-01 (§30, §35; IR-23) |
| RISK-03 | matdb's v1 freeze or frankensim's own priorities hold up the cementitious cards | Medium / medium | Card data and oracle tests only; guides are a non-blocking CAP ask; KILL-UPSTREAM → permanent `cemdb` (§32) |
| RISK-04 | FA's admitted capabilities lag its code or its README, so the plan either over-claims or under-uses it | High / medium | One capability matrix, FMT-FACAP-1, with source evidence, a joint fixture and a maturity per treatment; no treatment claimed before its fixture passes (GATE-FA-CAP-01, GATE-BOOKS-FACAP-01); client-side pack fallback (576); KILL-FA-LOOP (§25, §35; IR-26 L2) |
| RISK-05 | The franken_aggregates interface drifts (its plan was reassembled twice on 2026-11-28) | High / low | By-reference objects; 10-row golden fixtures; GATE-FQ-IFACE-00 and GATE-FQ-IFACE-01; KILL-FQ-BYREF (§35) |
| RISK-06 | Token and compute cost of LLM-in-the-loop evaluation (18.1 B tokens per confirmation at B3's cap) | High / high | Artifacts, not live bundles, are the scored unit; GATE-GYM-BUNDLE-01 gates qualification (§27) |
| RISK-07 | Real pilot power is too low for a real dispatch claim within 24 months | High / medium | No such promise (§1.4); strength-forecast lane first; pre-committed power (§28) |
| RISK-08 | Regulatory fixtures go stale: GHGRP, NESHAP, §45Q, FASB topics | High / medium | Bitemporal status with dated fixtures; GATE-REG-01, GATE-REG-02, GATE-REG-03 and GATE-REG-04 (§23) |
| RISK-09 | The national-twin plant-count bases disagree (93/91/84/97), producing an identity spine that cannot be reconciled | Medium / medium | Basis-typed counts and `CapacityMeasure` (§8.7); GATE-TWIN-ID-01 and GATE-TWIN-RECON-01 (§34; IR-20) |
| RISK-10 | Physics cost exceeds the season budget for FC-2 Campaign (106–1,152 CPU-s against 600) | Medium / medium | Budget ≤ 1,800 CPU-s or a reduced-order rung; KILL-GYM-5 (§14, §27) |
| RISK-11 | An antitrust-sensitive output reaches a real party | Low / very high | Real pricing advice refused; the Fence; the `competition_law_clearance_claim` flag (§22) |
| RISK-12 | Agent write access to OT through an incumbent object's transitive reach | Low / very high | CC-2 transitive reach; L3 only for Suggestion, Hold and Configuration, with a vendor non-actuation statement; GATE-OT-01 (§28) |
| RISK-13 | A crash between publish steps leaves a root that names missing objects, or an FA commit whose response is lost is re-posted | Medium / high | Root-last publish, orphan recovery and `fconc ledger recover`; `Unknown{key}` reconciled before any retry; GATE-CRASH-01, GATE-OUTBOX-CRASH-01 (§12, §35; IR-23) |
| RISK-14 | A JavaScript or MCP client rounds an integer above 2^53 (2^53 µg ≈ 9,007 t) | High / high | Canonical decimal-string integers on every JSON boundary; duplicate keys refuse 175; GATE-WIRE-LOSSLESS-01 as a DSR required check (§8.3, §29, §35; IR-23) |
| RISK-15 | A posterior looks well determined by contraction alone, or an identity score rises with stale evidence | Medium / high | Identifiability, contraction and calibration reported apart; one corrected identity formula; GATE-TWIN-IDENT-01, GATE-ID-CAL-01 (§9.6, §34; IR-20) |
| RISK-16 | The gym can only reward the preferred policy, because legitimate baselines are treated as foils that must lose | Medium / high | Typed controls with positive controls (PC-*), dominance fixtures and recomputed cells; GATE-GYM-FOIL-01 (§27.13; IR-17) |
| RISK-17 | The GPR revision's own scope. M0 has 66 exit gates (26 before the GPR; 59 after the fresh-eyes staging, IR-27; 66 with IR-31), M1 has 94 distinct gate ids (IR-28 G11) and 8 more with IR-31, and the assembled plan has ≈ 18,200 lines (9,394 at v1.0). So M0 or M1 slips, or its gates pass on paper | High / medium | Most new M0 gates are std-only toy fixtures in `fconc-core` or registry checks in `xtask` (WP-25, WP-26). A gate is never waived. M0 effort is the agent-hours recorded on the M0 beads, which is KILL-CORE's denominator. An ex-ante agent-hour estimate for each M0 bead is recorded in Week 1 (BD-001), and the M0 exit review reports actuals against it. Milestone dates are targets: a late gate moves its milestone and every later one by the same amount. The data-clock anchors stay on the calendar: the Day-1 tape, GATE-DATA-RHO-01 at Month 3, the KILL-WEDGE-SPLIT time-box in Month 4, the Month-18 re-estimation and the Month-24 adjudication. §5.6's package order sets what is built first, GATE-MS-DAG-01 keeps every list satisfiable, and each exit review (BD-017, BD-036, BD-045, BD-049, BD-052) records any slip with its cause (§41, §43) |

## 40. OPEN register

Every OPEN item carries an owner, a deadline milestone and a fail-closed default in its section. The three owner decisions in §0.3 come first.

<<OPENS>>

```PART-REGISTERS
GATE-SPEC-EXEC-01 | M0: every registry example (FX-ENV-EX-01, FX-ENV-EPI-01, FMT-VERBS-1 examples) decodes as a fixture; FX-GATEREC-01 recomputes a gate record from its run log (IR-29); FX-SPEC-MUT-01 blocks release (IR-22) | §36.2
GATE-CAPSULE-01 | M0: clean checkout re-runs every capsule script; pinned outputs reproduce; each old conclusion listed (IR-22) | §36.5
GATE-KILL-COHERENCE-01 | M0 registry, each milestone: every kill fired in turn, every ie_allowed gate set in turn to IE, and every kill-only IE record set, leaves a coherent advertised product (IR-21; IR-28 G09) | §36.4
FX-SPEC-MUT-01 | mutate one registry dependency or unit type → generated docs inconsistent → release refused | §36.2
FX-KILL-COHERENCE-01 | fire each registered kill, and set each ie_allowed gate to IE, at each milestone; no surviving claim cites a quarantined capability or an unearned verdict | §36.4
FMT-GATEREC-1 | gate record (fconc-core::gaterec): gate and leg, verdict, command, input digests, seeds, ToolchainPin, arithmetic, run-log digest; recomputes from its JSON-lines run log (IR-29) | §36.2
FX-GATEREC-01 | a gate record recomputes byte-identically from its run log alone; an edited record or log fails (IR-29) | §36.2
FMT-GATE-1 | registries/gates.toml row: legs and milestones, owning §, prerequisites, data clock, ie_allowed, registered design (FMT-POWER-1), kill, fallback, NotRun reason (IR-28 G02) | §36.2
FMT-CAPSULE-1 | registries/capsule: claim, source digest, script, fixture, manifest, expected output, evidence kind | §36.5
```
