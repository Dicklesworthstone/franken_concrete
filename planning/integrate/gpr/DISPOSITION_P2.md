# GPR disposition: P2 (§7–§12)

Scope: claims and evidence (§7), units, bases and exact arithmetic (§8), identity (§9), forecast registration,
scoring and inference (§10), guards, envelope and refusals (§11), and the ledger, conservation and genealogy core
(§12). Source review: `planning/research/GPR_FRANKEN_CONCRETE_DEEP_REVIEW.md` (read as data). Binding brief:
`planning/plan_parts/MO-REVISE-GPR.md`. Edits are in place in `planning/plan_parts/P2.md` with inline provenance
"(GPR <id>; IR-nn)". External facts from the review are FACT[U] citing GPR; none was upgraded to FACT.

- P2.md is 1,988 lines after integration. No prose line and no register row exceeds 118 columns; only Markdown
  table rows are longer.
- `python3 -I tools/integrate/registers.py report` parses: 1,929 rows, 0 cross-part collisions. P2's block has
  317 rows and 0 internal duplicates.
- §7 and §11 together are the full **IR-15** specification. §10 is the full **IR-19** specification. P2's side of
  **IR-23** is in §8.3, §8.10, §12.2 and §12.5, and **IR-20**'s IdentityEvidence and CapacityMeasure are in §9.6
  and §8.7.
- **No id was retired**, because no feature was dropped.
  - Renamed refusals keep their numbers: 201 ClassAboveInputs → ClassAboveCeiling, and 407 SimToReal →
    SyntheticToObserved.
  - One variant was renamed: `CapacitySource::MultiYearGhgRaked` → `PosteriorEnSrf`, at P5B's request.
  - Two ids drafted during this pass were withdrawn before they reached the baseline, so they have no retired row:
    - refusal 215 ArchiveOverclaim duplicated P5B's FCONC-REF-278; 215 stays free;
    - OPEN-FCST-4 duplicated P5B's OPEN-DATA-RHO.
- **New refusal codes** are 172–175, 208, 227, 232–249, 408 and 409, all inside P2's blocks.
  - Each has a name, an H.7 exit and a fix in the §11.6 table.
  - Exits: 233 and 408 → 7; 239 and 241 → 8; 240 and 249 → 6; every other code → 3.
  - Effect state: every code is `NoEffect` except 240, which is `PartialRecoverable`.
  - The only free P2 codes now are 215 and 411–429.
- Every new or changed gate states its milestone. Every P2 kill states its IR-21 class, effect, fallback, residual
  exit and reentry.
- The model-family and rider gates are not reintroduced (IR-13). Real stays closed and Shadow stays open (IR-11).

## 1. Findings

| finding | verdict | what changed (§ and IDs) | reason |
|---|---|---|---|
| R01 verdict vs recorded determination | AGREE | §7.3 ADR-CLAIM-11 makes three types distinct: `ModelAssessment`, `ExternalDetermination{issuer, authority_scope, subject_version, conditions, validity, source, revocation, verification}`, and `ExecutionPermission`, whose home is P4 §28. Also: §7.4 types, §7.7 INV-CLAIM-7, refusals 233 (exit 7) and 234; GATE-DETERM-01 (M0 toy, M1 submittals) with FX-DETERM-01; §11.3 ADR-GUARD-02 and G-STACK-1 narrowed to software-issued verdicts; GATE-STACK-01 renders a recorded determination with its scope | The eight flags say the software never *issues* a determination. They do not forbid faithfully recording one. Future authority is a scoped permission object, never a global Boolean |
| EM-05 weakest-input laundering | AGREE | §7.3 ADR-CLAIM-03: Evidence = EvidenceClass × TransformKind (ceiling table) × ValiditySupport × AuthorityRecord. NL-1 becomes `class(out) = meet(ceiling(transform), min(class(inputs)))`. Also §7.4 types, §7.7 INV-CLAIM-4, §11.5 NL-1; refusal 201 renamed ClassAboveCeiling, new 208 ValidityOutsideSupport; GATE-CLAIM-01 (M0) adds FX-EVID-NL1-01…04 | Under the old rule, mass/density over Measured leaves came out "Measured", and a validated model had no support boundary |
| EM-06 worlds vs origins | AGREE | §7.3 ADR-CLAIM-09 separates ExecutionMode (= WorldKind), EvidenceOrigin and AvailabilityContext. INV-CLAIM-2 rewritten: synthetic origin never calibrates observed claims; observed evidence ingested in Shadow or Replay may, in scope. Also §7.8 worlds table, §11.3 G-ORIGIN, refusal 407 renamed SyntheticToObserved, FX-ORIGIN-01…03 | A real lab result read in Shadow is observed evidence. Barring it lost real learning without adding safety |
| EM-07 ConfLabel not closed | AGREE | §7.3 ADR-CLAIM-08 and §7.4: a product label (Compartment set × RestrictionTag set), join = union, readers intersect, with an old-enum mapping. `Declassify` is an audited act (408); licence obligations are a separate axis (A16). Also INV-CLAIM-5; GATE-CONF-LATTICE-01 (M0) with FX-CONF-LATTICE-01 (64 labels, 262,144 triples), FX-CONF-JOIN-01 and FX-CONF-FENCE-01 | The old enum could not represent Cbi∨Desk, two CBI sources or two desks |
| EM-08 Good–Turing not universal | AGREE | §7.3 ADR-CLAIM-06: the `UnmodeledRisk` wrapper holds typed components with a `CombineRule`. `GoodTuringAdmission` names frame, taxonomy, exposure, detection, exchangeability, n_min and bound. `NotDecisionRelevant` needs a robustness check that was actually run (236). G-UU revised (402, 235); GATE-UU-01 (M0 toy, M1 kernels) with FX-UU-GT-01…03 and FX-UU-COMBO-01; OPEN-CLAIM-2 defaults to no MissingMass | Missing-mass estimation needs its sampling assumptions, and one catch-all number cannot stand for unrelated gaps |
| EM-09 exactness on fixed quanta | AGREE | §8.3 ADR-UNIT-13 sets three domains: checked integer, checked rational (with a size budget, 256-bit widened products) and receipted `QuantizationEvent` (FMT-QUANT-1; 172, 173). Also ADR-UNIT-03 and ADR-UNIT-05 revised; §12.2 ADR-CONS-03 with a quantization ledger (227); INV-UNIT-2, INV-UNIT-4, INV-CONS-3, NL-13; GATE-QTY-EXACT-01 (M0) with FX-QTY-ALLOC-01, -MOIST-01, -PRICE-01 and -NEG-01 | 1 µg in thirds, W/(1 + m) and chained FX prices do not stay on the lattice. Exact base-unit conversions alone do not close the algebra |
| EM-10 improper scores | AGREE | §10.3 ADR-FCST-03 rewritten: genuine log score, QuantileScore/WIS named as such, integrated CRPS (analytic or numerically bounded) and Brier. Floors only as registered support mixtures; refusal 244. Also §10.4 `ScoreSpec`, INV-FCST-6, a Score column in the §10.5 table; GATE-SCORE-01 (M0) with FX-SCORE-FLOOR-01, -PROPER-01 and -CRPS-01 | Pointwise clipping is improper: the truth loses to q = 1. A 9-level pinball mean overstates CRPS by 5.6% |
| EM-11 impossible archive gate | AGREE | §10.3 ADR-FCST-02: each source carries P5B §33.4's `ArchiveAvailability`, which P2 reads and does not copy. Revised data are ExploratoryRevised only, and prospective evaluation starts Day 1. GATE-DATA-RHO-01 rewritten (M0, Month 3): ten-year prerequisite struck, predeclared Month-12/18 re-estimation, FX-ARCH-01…03. Also §10.4 `LaneStatus.rho_basis`; overclaims use P5B's 278 | A missing archive narrows the label and never halts the lane |
| EM-12 n_eff is a planning model | AGREE | §10.3 ADR-FCST-04: DM-HAC, block bootstrap or GW on the loss-differential vector. `n_eff` becomes `n_eff_planning` and never enters a test (246). §10.5 arithmetic relabelled "preflight planning". GATE-FCST-SIZE-01 (M0 simulated, M1 lanes) with FX-INF-NULL-01, -ALT-01 and -SMALLT-01 (8 months × 19 districts = 8 time units) | A power plan is not a finite-sample type-I guarantee; the whole test is stress-simulated |
| EM-13 learning across updates | AGREE | §10.3 ADR-FCST-08 `LearningProtocol` separates build, protocol, update rule and estimand (245). INV-FCST-3: never count as independent; a joint model needs a registered covariance. Also INV-FCST-8 and the §10.2 pooling row. OPEN-FCST-2 defaults to separate lanes with joint models via ADR-FCST-08; OPEN-FCST-3 is narrowed to the build-equivalence rule. GATE-LEARN-01 (M1) with FX-LEARN-01…04 | A documentation-only build keeps two years of evidence. A joint US/Canada model is allowed when it shows its covariance |
| EM-22 identity score semantics | AGREE | §9.3 ADR-ID-07 revised; ADR-ID-08 new. §9.5 adds IdentityEvidence, IdentityFacet and FacetScore. §9.6 score: per-item decay, max within a provenance cluster, c_for·(1 − c_against), θ_conflict 0.40 and θ_stale 0.30 (ASSUMED), τ per facet, `Heuristic` until calibrated. Also INV-ID-6 (242, 243, 247); GATE-ID-CONF-01 (M0) with FX-ID-CONF-01…05; GATE-ID-CAL-01 (M2), whose public run is P5B's GATE-TWIN-ER-02 | Copies of one disclosure multiplied certainty, and an old link stopped counting as identity. §34's variant rose with age (0.9190665) |
| EM-23 confirm vs verify | AGREE | §7.3 ADR-CLAIM-10, §7.4 `EvidenceAct`, INV-CLAIM-6, NL-12, refusal 232; FX-VERIFY-01…03 in GATE-CLAIM-01 (M0) | Adoption adds authority only. Verification is a new claim with digest, locator, method, reviewer and uncertainty |
| EM-25 ER gate overclaims 0.5% | AGREE | §9.7 GATE-ID-ER-01 rewritten (M2). It declares population and sampling, uses stratified hard-negative families plus a representative sample, and prints per-family counts with one-sided 95% CP bounds. Pass needs recall ≥ 0.80 and abstention ≤ 0.20; FX-ID-ER-01 fails a matcher that accepts nothing. The 598-case requirement is stated | ≤ 1/200 is kept only as an observed acceptance tolerance. 0/200 bounds the error at 1.487%, not 0.5% |
| EM-26 2.1× not universal | AGREE | §10.3 ADR-FCST-06: one efficacy design per lane at registration, fixed-n by default, other preregistered designs admitted. 2.1× is C081's fixture result (185/88). Also §10.4 `TestFamily{FixedSingleLook, Preregistered}`; GATE-FCST-SEQ-01 (M1) with FX-SEQ-BENCH-01 over null, target, large-effect, dependence and tail regimes | Registration, not a claimed universal cost, prevents test switching |
| EM-27 calibration and monitors | AGREE | §10.3 ADR-FCST-07 `CalibrationReport`: counts, completeness, strata with CP intervals, dependence, PIT, sharpness, score differential, support. Verdict: Calibrated, Miscalibrated{strata} or InsufficientEvidence. Monitors register filtration, predictable increments, a budget share and a restart rule (247, 248). Also §11.4 `CalibrationFlag`, INV-FCST-7; GATE-CAL-01 (M1) with FX-CAL-STRATA-01, -DELAY-01 and -MULTI-01 | A marginal 0.800 hid a cold stratum at 0.60. 100 monitors at 0.05 each would alarm with probability 0.9941 |
| EM-28 failed test is not falsification | AGREE | Every P2 kill is typed per IR-21: KILL-UNIT-1 NoMaterialBenefitAtPrecision (§8.11); KILL-FCST-1 (§10.7), default DescriptiveOnly{InsufficientEvidence}, with FX-KILL-FCST-01; KILL-CONS-1 InsufficientEvidence on a 90% LCB (§12.5). Also INV-FCST-9 and refusal 409 (no "no benefit" without an equivalence bound). RL-CON-01 is a planning label, not a kill | Scope: P2's kills. An underpowered lane is unproven, not worthless |
| EM-29 inconsistent examples | AGREE | §11.3 ADR-GUARD-03: exit 9 iff the addressed effect occurrence is unknown, matching P4's 315; a different command that is blocked exits 6 NoEffect. ADR-GUARD-04 gives one effect_state per code. ADR-GUARD-06 sets canonical field locations, exact `weakest_class` variants and generated examples. Also the Epistemic struct, INV-ENV-1…3, FX-ENV-EPI-01 and the §11.6 code table; GATE-REF-01 (M0) with FX-REF-EFFECT-01 | Scope: the §11 parts. P4 had already corrected the §29.5 example |
| D05 conservation ontology | AGREE | §12.2 ADR-CONS-01 rewritten into five balance kinds with reaction extents; observations are never forced to close, and the plug ban stays. ADR-CONS-02 becomes nine typed identities. Also §12.4 `BalanceKind` and `ConsDelta.kind`, INV-CONS-1 revised; GATE-CONS-01 (M0 types, M1 kernels) with FX-CONS-CALC-01, -CAPTURE-01, -SCALE-01 and -WATERDIM-01 | Calcination creates CO₂ species while conserving elements. A mass sum compared with w/cm fails dimensional checking |
| D06 dosage vs water state | AGREE | §8.5 ADR-UNIT-15: dosage is an immutable Contract measurand with signed aggregate terms; state is World compartments with conserving transfers (405). The w/cm gate is dimensioned (160); FX-WATER-01…03. The §12.2 water row is a SpeciesBalance, implemented by P3B ADR-MAT-12 `WaterLedger` | A drying placement must not look stronger |
| A06 capacity schema | AGREE | §8.7 ADR-UNIT-08 rewritten as `CapacityMeasure`: eight axes, posterior provenance kept separate, refusal 174, Rust struct. FX-CAP-MEAS-01 joins GATE-UNIT-01, now 59/59 with CP95 4.95%. `PosteriorEnSrf` adopted. A note says the 93 are clinker plants and the district rows are control records | The "93-district" gate text itself is P5B's |
| A08 lossless JSON | AGREE | §8.3 ADR-UNIT-14: canonical decimal strings on every JSON boundary; refusal 175 for a JSON number, -0, a leading zero or a duplicate key. Also the FMT-QTY-1 projection, FMT-PRELEDGER-1 strings, INV-UNIT-5, FX-WIRE-INT-01 (run across MCP and JS by P5A GATE-WIRE-LOSSLESS-01) | 2^53 µg is only ≈ 9,007 t, and one month of shipments is ≈ 894× that |
| A09 numeric profile | AGREE | §12.2 ADR-LEDGER-04 adds the profile classes Exact, BitwisePortable, DeterministicPerIsa and ThresholdAdjacent (exact re-check near tolerances). Also §12.4 `NumericProfile` (FMT-NUMPROF-1) and `Certificate.numeric_profile`, INV-LEDGER-5, refusal 241; GATE-NUMPROF-01 (M0 toy, M1 kernels) with FX-NUM-PROFILE-01 | Rust leaves libm precision unspecified, so a per-ISA result is never labelled Exact |
| A20 crash, restore, tz rules | AGREE | §12.2 ADR-LEDGER-06 publishes in order: stage, root last, journal and head, outbox. InterruptedPublish (240) is distinct from Corruption (222); keys are backed up; a restore is verified (239). Also §12.4 `StoreState` and `OutboxState`, INV-LEDGER-6; GATE-CRASH-01 (M0 journal/CAS, M2 outbox) with FX-CRASH-01 and FX-RESTORE-01. §8.10 ADR-UNIT-12 adds `SiteCivilTime` with tzdb version and fold/gap rules (237, 238), INV-UNIT-6, GATE-TZ-01 (M0) with FX-TZ-01 | Durability, recovery and historical civil time are now specified and tested |
| A26 genealogy | AGREE | New §12.6 ADR-GEN-01: a typed genealogy over the journal with forward and backward queries, exact revision closure, reversible Counterfactual overlays and a first-divergence explainer sealed until close. Also FMT-GEN-1, INV-GEN-1…3, refusal 249, the `fconc genealogy` verbs; GATE-GEN-01 (M1 physical, M3 financial with P3C §25) with FX-GEN-REVISE-01, -SPLIT-01 and -TRACE-01; OPEN-GEN-1 | CAP-GENEALOGY core (IR-25), cited not registered. The financial leg needs P3C and FA |

### Other binding contracts applied

- **IR-18.**
  - RL-TEN-STR is the specified-age strength lane (P3B X7).
  - ADR-CLAIM-02 has a specified-age acceptance test.
  - §8.6 cites P3B's 132 as AgeNotProtocolAge.
- **R17 (IR-20).** The §7.1 C031 base rate is scoped to "the audited catalog as of 2026-11".
- **IR-21.** §12.7 shows the maturity of each P2 contract (ToyFixture → IndependentVerifier → AdmittedProduction)
  by milestone, for GATE-MS-DAG-01.
- **IR-22.** One registry per schema, with generated examples (ADR-GUARD-06). FX-ENV-EPI-01 is a
  GATE-SPEC-EXEC-01 fixture.

### Requests from sibling dispositions, handled in P2

- **P5B 1 (§9.6).** Done:
  - the per-item form, labelled `Heuristic`;
  - a provenance cluster per item;
  - contradiction tracking;
  - five facets;
  - public calibration via GATE-TWIN-ER-02;
  - FX-TWIN-CONF-01 cited.
- **P5B 2 (GATE-ID-ER-01).** Done.
- **P5B 3 (CapacityMeasure).** Done: all eight fields and `PosteriorEnSrf`.
- **P5B 4.** Done:
  - `rho_basis`, `TestFamily{FixedSingleLook, Preregistered}`, FX-DATA-ARCHIVE-01 and 278 are cited;
  - KILL-FCST-1 defaults to InsufficientEvidence;
  - P2's own `ArchiveAvailability` copy, 215 and OPEN-FCST-4 were dropped.
- **P5B 5 (ConfLabel).** Done. Tenant, Desk and Customer compartments carry their ids. `Mnpi` and `Cbi{source}`
  are restriction tags. Licence obligations are never in the label.
- **P3B.**
  - X7 is done.
  - X8: 132 is cited as AgeNotProtocolAge. 116 is not cited in P2.
  - X9 is done: the water row cites ADR-MAT-12 and `WaterLedger`.
  - X15: there is no collision now, because P5A cites P2's FX-WIRE-INT-01.

## 2. Cross-part requests

| # | to | request |
|---|---|---|
| X1 | P3B §20.6 (SpecField `confirmed_by`, REF 115, `spec confirm`; lines ≈1376–1380, 1547, 1636) | Split "confirm" into `AdoptForDecision` (authority only) and `VerifyAgainstSource` (new assessment claim with digest, locator, method, reviewer, uncertainty). Cite P2 ADR-CLAIM-10 and INV-CLAIM-6, not INV-CLAIM-2. Line 537 should use INV-CLAIM-2's origin wording: synthetic-origin evidence never upgrades observed-origin evidence |
| X2 | P3B §18.10 | `WaterLedger` cites P2 ADR-UNIT-15 as the type home. The strength kernels read hydration and porosity histories (D06) |
| X3 | P4 §28.13 | 315 at exit 9 now matches P2 ADR-GUARD-03. State in §28.13 that a *different* command blocked by an unresolved occurrence exits 6 `NoEffect` (FX-REF-EFFECT-01), or confirm that no P4 code is that case |
| X4 | P4 §28 ADR-AUTH-11, GATE-POST-01 | Cite P2 ADR-CLAIM-11 for the three-type split. GATE-POST-01's e-process registers filtration, predictable increments, a budget share of the program-wide 0.05 and a restart rule (ADR-FCST-07, refusal 248) |
| X5 | P5B §34.4 (≈ line 796 comment) | Change `MultiYearGhgRaked` to `PosteriorEnSrf` (now P2's variant name) |
| X6 | P5B §33.9, §33.4 | §33.4's `ArchiveAvailability` stays the only definition; P2 §10.4 reads it. The §33.9 restatements of GATE-DATA-RHO-01 and KILL-FCST-1 must match §10.7 as revised (M0 Month 3; Month-12/18 re-estimation; FX-ARCH-01…03; DescriptiveOnly{InsufficientEvidence} default) |
| X7 | P5B GATE-TWIN-ER-01 (A06) | Correct "93 MYB districts" to the 93-plant clinker inventory, and enumerate district control records separately |
| X8 | P5A §35 | The outbox follows ADR-LEDGER-06 (`OutboxState`; root-last publish; `InterruptedPublish` 240 vs `Corruption` 222). Worker certificates carry the `NumericProfile` digest (FMT-CERT-1). FQ seam conversions use `Mass`, the `MoistureBasisBridge` and `QuantizationEvent`s (FMT-QUANT-1) |
| X9 | P3A §14 | Kiln mass and CO₂ use ElementBalance and SpeciesBalance with reaction extents (D05). FX-CONS-CALC-01 shares its molar masses. OPEN-CONS-2 (HHV/LHV) is still P3A's |
| X10 | P3C §25 | Genealogy financial edges `Bills`, `Settles` and `TitleTransfer` post through §25 (GATE-GEN-01 M3, FX-GEN-TRACE-01, OPEN-GEN-1). The duplicated-liability trace uses one IR-14 `ExposureId` |
| X11 | P3C §22 INV-FENCE-2 | Already on the product label. Cite refusal 408 (DeclassifyUnaudited) for any label lowering, beside 702 |
| X12 | Lead P01 line 212, APP_D line 30, P7_lead line 50 | Replace "KILL-FCST-1 is expected to fire for RL-CON-01" with "RL-CON-01 is planned `DescriptiveOnly{InsufficientEvidence}`; KILL-FCST-1 fires only if no lane is SkillCandidate after the Month-18 re-estimation or GATE-FCST-03 fails" (IR-21) |
| X13 | Lead P01 IR-07 (line 127) | Change "anytime-valid e-process at about 2.1× the sample (C081)" to "a preregistered sequential design; C081 measured 185 vs 88 (2.1×) in its fixture, not a universal multiplier" (EM-26) |
| X14 | Lead APP_D D.2, APP_G | Label `n_eff` a planning equivalent, never a test's sample unit (ADR-FCST-04). Add glossary entries: QuantizationEvent, NumericProfile, CapacityMeasure, IdentityEvidence, LearningProtocol, CalibrationReport, ExternalDetermination |
| X15 | P6 §36 | Register IR-21 fields for KILL-UNIT-1, KILL-FCST-1 and KILL-CONS-1. GATE-SPEC-EXEC-01 includes FX-ENV-EPI-01. The review capsule includes `gpr_P2/nums.py` and the §8.3, §10.7 and §12.5 known answers |
| X16 | P7 | Add WPs and beads by milestone. **M0:** GATE-CONF-LATTICE-01, GATE-UU-01 (toy), GATE-DETERM-01 (toy), GATE-QTY-EXACT-01, GATE-TZ-01, GATE-ID-CONF-01, GATE-SCORE-01, GATE-FCST-SIZE-01 (simulated), GATE-NUMPROF-01 (toy), GATE-CRASH-01 (journal/CAS). **M1:** GATE-FCST-SEQ-01, GATE-CAL-01, GATE-LEARN-01, GATE-GEN-01 (physical). **M2:** GATE-ID-CAL-01, GATE-CRASH-01 (outbox). **M3:** GATE-GEN-01 (financial). GATE-UNIT-01 is now 59/59 planted errors |

## 3. New ids

- **ADR:** ADR-CLAIM-09, -10, -11; ADR-UNIT-13, -14, -15; ADR-ID-08; ADR-FCST-08; ADR-GUARD-06; ADR-LEDGER-06;
  ADR-CONS-03; ADR-GEN-01.
- **INV and guards:**
  - INV-CLAIM-4…7; INV-UNIT-4…6; INV-ID-6; INV-FCST-6…9;
  - INV-LEDGER-5, -6; INV-CONS-3; INV-GEN-1…3;
  - G-ORIGIN.
- **REF:** 172, 173, 174, 175, 208, 227, 232–249, 408, 409.
- **GATE:** GATE-CONF-LATTICE-01, GATE-UU-01, GATE-DETERM-01, GATE-QTY-EXACT-01, GATE-TZ-01, GATE-ID-CONF-01,
  GATE-ID-CAL-01, GATE-SCORE-01, GATE-FCST-SIZE-01, GATE-FCST-SEQ-01, GATE-CAL-01, GATE-LEARN-01,
  GATE-NUMPROF-01, GATE-CRASH-01, GATE-GEN-01.
- **OPEN:** OPEN-CLAIM-2, OPEN-GEN-1.
- **FMT:** FMT-QUANT-1, FMT-NUMPROF-1, FMT-GEN-1.
- **FX:** 64 fixtures, all registered in P2's block. They cover:
  - evidence, origin, verification, labels, UnmodeledRisk and determinations;
  - quantities, the wire, capacity, water and time zones;
  - identity;
  - scores, archives, inference, sequential tests, calibration, learning and the kill;
  - the envelope and refusals;
  - numeric profiles, crashes, conservation and genealogy.
- **Changed meanings** (rows revised in place):
  - ADR-CLAIM-03/06/08, ADR-UNIT-01/03/08/12, ADR-ID-07, ADR-FCST-02…08;
  - ADR-GUARD-02…05, ADR-LEDGER-04, ADR-CONS-01/02;
  - INV-CLAIM-2, INV-UNIT-2, INV-FCST-3/4/5, INV-ENV-1/2/3, INV-CONS-1;
  - G-UU, G-CONS, G-STACK-1, REF 201, REF 407;
  - GATE-CLAIM-01, GATE-UNIT-01, GATE-ID-ER-01, GATE-DATA-RHO-01, GATE-FCST-03, GATE-STACK-01, GATE-REF-01,
    GATE-CONS-01;
  - KILL-UNIT-1, KILL-FCST-1, KILL-CONS-1;
  - OPEN-FCST-2/3, RL-TEN-STR;
  - FMT-CLAIM-1, FMT-QTY-1, FMT-FCST-1, FMT-PRELEDGER-1, FMT-CERT-1, FMT-CONS-1.
- **Retired:** none.

## 4. Recomputed numbers and commands

Script: `nums.py` in the session scratchpad (`…/scratchpad/gpr_P2/nums.py`), stdlib only. Run it with
`python3 -I nums.py`. Every value below is DERIVATION from that run; molar masses are FACT[U]. All 24 assigned
findings are dispositioned above.

- **EM-10 log score** (p = 0.99, floor 0.05).
  - Clipped rule: truth scores 0.0399072, but q = 1 scores 0.0299573 and wins.
  - Genuine log score: truth 0.0560015, q = 0.999 0.0700680, q = 1 infinite.
  - On the 1,326-point three-outcome grid, the log and Brier minimizers equal the truth. The clipped rule moves
    truth (0.98, 0, 0.02) to (1, 0, 0).
- **EM-10 CRPS for N(0,1).**
  - Analytic CRPS: 0.2336950 at y = 0 and 0.6024414 at y = 1.
  - Twice the mean pinball at y = 0 converges to the analytic value as K grows:

    | K | 2 × mean pinball (y = 0) |
    |---|---|
    | 9 | 0.2467282 |
    | 19 | 0.2427112 |
    | 99 | 0.2359120 |
    | 999 | 0.2339273 |

  - At y = 1 the same sequence runs from 0.6646462 down to 0.6030434.
- **EM-25 Clopper–Pearson** (one-sided 95% upper bound).

  | Errors / n | Upper bound |
  |---|---|
  | 0/200 | 1.4867% |
  | 1/200 | 2.3498% |
  | 0/598 | 0.4997% |
  | 0/597 | 0.5005% |
  | 0/59 | 4.9508% |
  | 0/40 | 7.2158% |

  - Zero-error sample sizes: 598 cases bound the error below 0.5%, 119 below 2.5% and 59 below 5%.
  - GATE-UNIT-01 and KILL-UNIT-1 use 0/59 → 4.95%.
- **A08 scale of 2^53 = 9,007,199,254,740,992 quanta.**

  | Quantum | 2^53 quanta |
  |---|---|
  | µg | ≈ 9,007.199 t |
  | 10⁻¹² m³ | ≈ 9,007 m³ (11,781 yd³) |
  | 10⁻⁸ J | ≈ 90.072 MJ |
  | 10⁻⁴ minor units | ≈ $9.0072e9 |
  | µs | ≈ 285.42 yr |

  - One month of national shipments (8,055,614 t, E209) is ≈ 894 × 2^53 µg.
- **EM-09 exact arithmetic.**
  - 1 µg split in thirds gives (1, 0, 0), with residuals +2/3, −1/3 and −1/3.
  - Moisture: 1 t wet at 6% dry basis is 50,000,000,000,000/53 µg dry. It quantizes to 943,396,226,415 µg with
    residual 5/53 µg. The back-conversion, 999,999,999,999.9 µg, quantizes to 10¹² with residual −0.1.
  - Price: 10²⁰ µg × 1.5e8 quanta/t × CAD/USD 1.362345678912 (= 21,286,651,233/15,625,000,000).
    - The naive intermediate is 3.1930e38, which exceeds i128::MAX (1.7014e38).
    - The exact result is the integer 20,435,185,183,680,000 quanta (≈ $20.44 billion).
  - Half-even rounding maps ±2.5 to ±2.
- **EM-22 identity score.**
  - Cumulative at age 0: 0.78, then 0.89, then 0.956.
  - An ECHO copy of the GHGRP record (same cluster) leaves 0.956; naive counting gives 0.978.
  - A contradiction with c_against 0.42 gives a reported score of 0.5545.
  - Link facet (keys do not decay; geo and name at τ = 10): 0.9332 at 10 y and 0.9202 at 50 y. Key-only: 0.9200.
  - One MSHA status record (τ = 1 y):

    | Age | Score |
    |---|---|
    | 0 | 0.60 |
    | 0.5 y | 0.3639 |
    | 1 y | 0.2207 |
    | 2 y | 0.0812 |

    It falls to the θ_stale of 0.30 after ln 2 = 0.69 y.
  - Superseded forms:
    - the old common-age form fell below 0.90 after 115.4 d (τ = 3) and 1.054 y (τ = 10);
    - the §34 variant gave 0.9190665, and 0.6321206 with no evidence.
- **EM-08 Good–Turing** (geometric species, r = 0.8).

  | n | E[M₀] | E[GT] | Bias | 1/n |
  |---|---|---|---|---|
  | 100 | 0.044370 | 0.044814 | 0.000444 | 0.01 |
  | 1 | 0.888889 | 1.000000 | 0.111111 | 1 |

  - The n = 1 case is why n_min exists.
- **EM-27 calibration.**
  - Marginal coverage: 0.75 × 0.8667 + 0.25 × 0.60 = 0.8000.
  - 90% CP intervals by stratum:

    | Stratum | Covered | 90% CP interval |
    |---|---|---|
    | Cold | 60/100 | 0.5130–0.6825 |
    | Warm | 260/300 | 0.8300–0.8978 |
    | Cold | 6/10 | 0.3035–0.8500 |

  - 100 null monitors alarm with P = 0.9941 at 0.05 each, and 0.0488 at a 0.0005 share each.
- **EM-12 and EM-26.**
  - 8 months × 19 districts is 152 cells but only 8 time units.
  - C081: 185/88 = 2.1023.
  - Planning sizes at δ = 0.3σ and power 0.80: z = 1.95996 → 87.21 → 88; z = 2.39398 (α_i = 0.025/3) → 116.32 → 117.
- **D05 calcination.**
  - Molar masses: CaCO₃ 100.0860, CaO 56.0770, CO₂ 44.0090.
  - 1,000 kg CaCO₃ yields 560.29 kg CaO and 439.71 kg CO₂.
  - Carbon is 120.007 kg before and after.
  - CO₂/CaO = 0.78480, against Eq. H-3's 0.785.
- **Lattice size** (inline): 6 atoms give 2^6 = 64 labels and 64³ = 262,144 triples.

## Round 2

Inbound cross-part requests and lead rulings L1, L3 and L7 (to be recorded as IR-26 in P01). All edits are in
P2.md, which is now 2,048 lines. `registers.py report` parses with 0 cross-part collisions. No prose line or
register row exceeds 118 columns.

| request | status | where in P2 (§, IDs) | note |
|---|---|---|---|
| L1 envelope single location (P4 (a)–(c)) | applied | §11.3 ADR-GUARD-06 (top level holds world, exit, effect_state, refusal, next_actions, receipts, epistemic; one location per field; a second location fails `fconc envelope verify`, exit 8; a duplicate key refuses 175; no equality check); `Epistemic` drops world, next_actions, refusal; new `RefusalBody {code, name, fix_cmd, also_failed}`; §11.4 INV-ENV-1 (world from `world.kind`), INV-ENV-3 revised; effect-state wire spelling (`none`, `partial_recoverable`, `unknown`); FX-ENV-EPI-01 now 9 corrupted variants; §7.8 `next_actions` named top level | P4's explanation fields (what, why, fix_hint, docs, requires_input) are allowed, since none copies a top-level field |
| L3 capacity refusals | applied | §8.7 ADR-UNIT-08: 166 for no measure, another product or kind, or capacity as demand (P3A item 5 wording); 171 for period, calendar or scope; 162 for ton basis. FX-CAP-MEAS-01 is now (166, 171, 162). §11.6: 166 wording; **174 retired** (row kept: "retired (IR-26) … see FCONC-REF-166"); INV-UNIT-3 list | P5B still cites 174 (FX-TWIN-CAPM-01/02, GATE-TWIN-CAPM-01, 811's note), so it should re-cite 166/171/162 (request R2-X1) |
| L7 CO₂ origin | applied | §8.8 ADR-UNIT-10: `Process{RawCarbonate \| RawOrganic}`, `FossilFuel`, `BiogenicFuel`, `PurchasedElectricity`, `Mixed` with shares (P3A §14.5 `CarbonOrigin`) | P3A item 6 wording, verbatim in substance |
| GHGRP RY2023 label | applied | §8.8 Denominator traps: "65,269,611 t as published (gas/characterization per P3C §24.1)" | No label picked |
| P3C X10 ConfLabel | applied | §7.4 `impl ConfLabel {join, readers, restricted_population}`: the join unions compartments and restrictions and never adds a reader; `restricted_population()` is true for any Tenant, Desk or Customer compartment or Cbi restriction. §7.9 FX-CONF-LATTICE-01: true on exactly 62 of 64 labels, preserved by every join | Confirmed: readers(a ∨ b) = readers(a) ∩ readers(b) |
| P3C X11 (a) genealogy | applied | §12.6 ADR-GEN-01 and types: `GenNode {Phys(PhysRef), Fin(FinRef), Claim}`, `EdgeBasis {Measured, Transformed, Assumed, Owned, Accepted}`, `GenEdge.id/basis/valid/supersedes` (append-only supersession), branch overlays (`BranchSpec` = P3C `Overlay`); FMT-GEN-1 row | P3C's `FinGenealogyEdge` is this edge with a Phys source and a Fin target |
| P3C X11 (b) ElementalCarbon | applied | §12.2 ADR-CONS-02 Elements row hosts `ElementalCarbon` states (Feed, Clinker, Gas, Captured, Stored, Product); §12.4 `CarbonState`, `ConsKey` adds carbon state; FX-CONS-CAPTURE-01 moves Gas → Captured → Stored | Transfers between states, never deletions |
| P4 (d) 315 at exit 9 | already present | §11.3 ADR-GUARD-03 (aligned in round 1), §11.7 FX-REF-EFFECT-01 | No other §11 mirror holds the old exit |
| P4 (e) ModelAssessmentRef, ExternalDeterminationRef | applied | §7.4: `ModelAssessment` struct, `ModelAssessmentRef`, `ExternalDeterminationRef`, `DeterminationRef`, exported by `fconc-core::claim`; `GenEdge.determination` uses the ref | |
| P4 (f) execution_authorized | applied | §11.3 ADR-GUARD-01: constant `false`, never read by a release or execution path; authority only via a scoped `ExecutionPermission` (P4 ADR-AUTH-11, GATE-PERM-01) | It was already one of the eight flags |
| P5A 1 ADR-UNIT-14 | applied | §8.3: the GATE-WIRE-LOSSLESS-01 sentence (FX-WIRE-MCP-01, FX-WIRE-MCP-02; all refuse 175); the grammar excludes whitespace, exponents and fractions; `v`/`exit` u8 exception | |
| P5A 2 ADR-LEDGER-06 | applied | §12.2 step 4: P5A ADR-FAB-06 state refinement; one verb, `fconc effect reconcile <key>`, dispatching by key kind; no second verb | `fconc ledger recover` stays, since it repairs the local store, not an effect |
| P5A 3 GATE-CRASH-01 | applied | §12.5: M2 outbox leg P5A GATE-OUTBOX-CRASH-01 (a) against an FA double, (b) at M3 against the pinned `fa`; §12.7 table; register row | |
| P5A 4 GATE-LEDGER-01 | applied | §12.5: M0 rebuild is `fconc-verify`'s in-memory rebuild; the fsqlite projection service is M1 (P5A §31.4); §12.7 table; register row | |
| Check P3A X9 | already present | §12.2 ADR-CONS-01 (ElementBalance, SpeciesBalance with reaction extents), ADR-CONS-02 | |
| Check P3B X7–X9 | already present | RL-TEN-STR specified-age (§10.5); §8.6 cites 132 AgeNotProtocolAge; ADR-UNIT-15 and the water row cite ADR-MAT-12 `WaterLedger` | |
| Check P5B 1–5 | already present | §9.6–§9.7 (per-item form, clusters, facets, GATE-TWIN-ER-02, FX-TWIN-CONF-01, CP reporting); §8.7 CapacityMeasure and `PosteriorEnSrf`; §10.4 `rho_basis`, `TestFamily`, 278; §7.4 label, licence axis separate | |

### Round 2 cross-part requests

| # | to | request |
|---|---|---|
| R2-X1 | P5B §34.6, §34.9 | Re-cite P2's 166 (cement as clinker), 171 (calendar-year total as a rate) and 162 (ton basis) in FX-TWIN-CAPM-01/02, GATE-TWIN-CAPM-01 "(174, 174, 162)" → "(166, 171, 162)", and 811's withdrawal note. 174 is retired (IR-26, L3) |
| R2-X2 | P4 §29.5 | Add `partial_recoverable` to the `effect_state.state` values (P2 code 240), beside `none` and `unknown`. Drop `epistemic.world` and the refusal's `exit`/`effect_state` (L1). Remove the decode-time equality rule in favour of rejecting a duplicated field |
| R2-X3 | P5A §35, P3C §25 | Name only `fconc effect reconcile <key>` for outbox reconciliation. An FA key dispatches internally to the FA bridge path, and `fconc books outbox reconcile` is not a public verb |

## Round 3

P2.md is now 2,054 lines. `registers.py report` parses with 0 cross-part collisions. No prose line or register row
exceeds 118 columns. No ids were added or retired.

| request | status | where in P2 | note |
|---|---|---|---|
| P4: `epistemic.calibration` vs P5B `empirical_calibration`; P5B lane fields | applied | §11.3 FMT-ENV-1 comment after `RefusalBody`: on twin and observe verbs, the P5B lane fields are top-level in the key order `obligations`, `conf`, `data_identifiability`, `posterior_contraction`, `empirical_calibration`, `warnings[]`; warning codes are UPPER_SNAKE from `registries/warnings.toml` (P5B §33.8). `epistemic.calibration` is a flag computed from `empirical_calibration`, never a second copy | Single location under L1: the evidence lives in `empirical_calibration`, and the flag is derived from it |
| P5A R2-3: `fconc ledger recover` scope | applied | §12.2 ADR-LEDGER-06 recovery paragraph: recovery replays the effect journals, the FA outbox journal included (P5A ADR-FAB-06), as well as CAS staging. `Submitted` with no recorded outcome becomes `Unknown` (exit 9 until `fconc effect reconcile`), never `Pending` and never resent | |
| GHGRP RY2023 figure | already present | §8.8 Denominator traps: "65,269,611 t as published (gas/characterization per P3C §24.1)" | Kept, because it does not contradict P3C's pin (t CO₂ species mass, Subpart H facility boundary, not CO₂e) |

## Erratum (fresh-eyes round, 2026-11-29; IR-27 F02)

The "185/88" figure above (the EM-26 row, cross-part request X13 and the C081 line of the recompute record) appears
in no C081 record or reproduction output. It was 88 × 2.10, not a measurement. C081's own figures, at one-sided
α = 0.05 and power 0.80, are 321–322 against fixed-n 155 at δ = 0.2σ (2.07×) and 145 against 69 at δ = 0.3σ (2.10×).
Its median stop is 1.18–1.26× and its mean stop 1.38–1.44× of fixed n. `scripts/P2/nums.py` now runs C081's
boundary at C081's seeds and prints 321/322/145/145. Its stdout digest is pinned in `scripts/RUN_INDEX.md`. The
plan text (IR-07, ADR-FCST-06, GATE-FCST-SEQ-01, FX-SEQ-BENCH-01, App. D.2) carries the corrected figures. The rows
above are kept as the historical record.

