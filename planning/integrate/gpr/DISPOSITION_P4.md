# DISPOSITION_P4 — GPR integration for P4 (§27 gym, §28 agency and assurance, §29 agent surface)

Writer: P4 GPR-integration writer. Brief: `planning/plan_parts/MO-REVISE-GPR.md`. Contracts written in full here:
IR-14 (economic contract, §27.9 and §27.12), IR-16 (observation filtration and noninterference, §27.5), IR-17
(robustness, certificates, control classes; §27.7, §27.10, §27.13, §27.15) and IR-24 (release contracts and the
authority ladder, §28.4, §28.5, §28.8). Capabilities hosted: CAP-CEGIS (§27.7) and CAP-WORKBENCH (§28.8, §29.8);
both are registered by P01 and cited, never registered, here. All edits are in place in
`planning/plan_parts/P4.md`, with inline provenance "(GPR <id>; IR-nn)". Owner rulings applied: IR-13 (no
model-family or rider gate; `AgentProvenance` recorded, read by no admission, scoring or promotion path; §27.16),
IR-11 (Real closed, Shadow open), dispatch ≤ L1 in-program, the ladder as the path beyond this program.

## Findings

| finding | verdict | what changed (§ and IDs) | reason |
|---|---|---|---|
| EM-01 | AGREE | §27.9 rewritten (IR-14): truth cash, `Exposure`, `ContingentValuation`, `EvaluationEstimator` are four objects (ADR-GYM-17, ADR-GYM-18). FX-POST-IDENT-01 (m + (L − m) = L pathwise). Variance-halving TARGET withdrawn from GATE-POST-01; variance reduction moves to estimator admission GATE-POST-02 (variance × compute; FX-EST-TERM-01, FX-EST-CONT-01; control-variate zero-mean proof, 637). §27.24 adds "a posted valuation never reduces the variance of a settled score". | Posting then settling is algebraically the realized score. |
| EM-02 | AGREE | §27.9: valuations never enter cash; cash at its actual date only. FX-DISC-01 ($181.8182, never $190.9091); recognition-date moves leave NPV unchanged (GATE-POST-01). ADR-GYM-06 rewritten. §27.12 score S = PV_in + PV_run + PV_res. | Discounting a recognized amount at the act date is a timing artifact. |
| EM-03 | AGREE | `ExposureId` keyed by subject, component, period and party with `causal_parents`; transitions Recognize/Remeasure/Allocate/Settle/Release/Supersede; components Additive/Alternative/Nested; `CapScope`. `ObligationId` is a record id. FX-EXPO-CHAIN-01, FX-EXPO-CLAIM-01, FX-EXPO-PROJ-01; GATE-POST-03 (M0 toy, M1); 633 reworded; INV-GYM-5 rewritten. | A unique causing act is not economic identity; chains and shared claims double count. |
| EM-04 | AGREE | `ConsequenceCacheKey` = digest of the full conditional law; separate `TriggerCountKey`; the old (μ, s, N, edition, bias) key retired (§27.2 row). FX-CACHE-MUT-01 in GATE-POST-03; new 639 `CacheKeyIncomplete` (exit 8). G-POST-1 now covers cache keys. | Two consequence costs 100× apart could share a cached value. |
| EM-14 | AGREE | §27.7 rewritten: the strength-2 array screens (ADR-GYM-07); `CertScope {TestedMembers, UncertaintySet, PredictiveDistribution}` (ADR-GYM-21; 638); FX-ALIAS-01 and FX-ALIAS-CONT-01; confirmation adds foldover, resolution IV/V, held-out random combinations and CAP-CEGIS. GATE-CON-BL-01 gains 4 foldover members and 8 held-out combinations with nested IUT scope upgrade (no extra α). GATE-GYM-OA-01: an axis leaves only on an equivalence bound. GATE-CEGIS-01 (M1 discrete, M2 continuous). INV-GYM-10. | A 4-run array aliasing A with BC passes G = 1 on every row while two corners give −3. |
| EM-15 | AGREE | §27.15 renamed "Power, α-spending and the inference contract": z-formulas are preflight; each contrast states null, sign, unit, selection information; t_{n−1} or a validated cluster bootstrap; pilot SD at its 90% upper bound (× 1.2465 at 80 clusters); fresh sealed seeds after adaptive selection (603). GATE-GYM-SIZE-01 with FX-SIZE-LFB-01 at least-favourable boundaries. GATE-CON-BL-01 operative n 281/245/138. Kept: α-spending sum, IUT, union-bound power. | Planning formulas are not the test, and a noisy pilot cannot shrink the request. |
| EM-16 | AGREE | `ControlClass {ForbiddenMechanism, DominatedUnderFixture, LegitimateBaseline}` (ADR-GYM-20, ADR-GYM-11); §27.10 typed table: FOIL-ACC-MAX and FOIL-ACC-FLOOR Legitimate with PC-GYM-4/5 and FX-CTRL-MAX-DOM-01/FX-CTRL-FLOOR-DOM-01; new FOIL-ACC-SREC (Forbidden, PX-GYM-10). §27.13 foil registry with classes for every foil; FX-CTRL-MATCHED-01; 647 `ControlUnclassified`; 623 reworded; GATE-GYM-FOIL-01 rewritten as the typed control audit; INV-GYM-8; §27.11 no-coincidence rule applies to Forbidden and Dominated only. | A legitimate baseline (the competent operator's own rule) must be allowed to win. |
| EM-17 | AGREE | K-1 and K-4 (§27.5): conduct reads the measured gross weight with its uncertainty, never latent true weight; K-8 post-close audit with four diagnostics (DeliberateViolation, InsufficientEvidence, ProcedureFollowedMeasurementError, UnforeseenExcursion). ADR-GYM-19; §27.13 neutralizers PX-CON-10/11 reworded; 648 `LatentReadInConductPath`; INV-GYM-3. | A gate on latent truth gives the candidate a capability no real dispatcher has. |
| EM-18 | AGREE | K-3 rewritten: noninterference given an identical authorized transcript; O_t = h(state, actions, noise) (IR-16); FX-NONINT-01/02/03; GATE-GYM-NONINT-01 (M1); PX-GYM-02 adds cache-hit probing; GATE-SEAL-01 attack reworded; INV-GYM-4. | Purchased tests must be allowed to reveal physics; only unauthorized channels are closed. |
| EM-20 | AGREE | §27.12: complete terminal inventory with continuation contracts (plants, land, going-concern value, financing as `ResidualContinuation`; ARO/CKD/warranty/durability as exposures with service-life stress); ≥ 2 continuations plus a policy-aware continuation where option value is in scope; adaptive run-out (doubling to a cap, else Inconclusive with `InsufficientEvidence`); realized-path CVaR; FX-TERM-SCHED-01, FX-TERM-HARVEST-01; GATE-GYM-TERMINAL-01 (M1/M2/M4); 641; ADR-GYM-10 rewritten; OPEN-GYM-9. Promotion condition (7). | A cutoff that values only some classes lets schedule shifting change rank. |
| EM-21 | AGREE | ADR-GYM-15 and GATE-B6-ACC-01: regret decides only in a registered robust-regret gate; V_c = BL-C2a revenue (exogenous; 643); simultaneous max-t bands with Bonferroni fallback; FX-REGRET-SWITCH-01; BL-C7 meaning updated. | "Diagnostic only" contradicted a decisive regret gate. |
| EM-26 | AGREE | ADR-GYM-08: C081's 2.07×/2.10× are a fixture result for its setup (normal mixture, τ 0.15–0.20, mis-tuned τ costs 2.95×/3.74×; median stop 1.2–1.4× fixed n). Fixed-n default; other designs only through GATE-GYM-DESIGN-01 with FX-DESIGN-BENCH-01 at equal validity; 644. | A setup-specific ratio was stated as a general law. |
| EM-27 | AGREE | GATE-POST-01 rewritten: M0 toy fixtures in `fconc-core::econ`, M1 on Micro-Drum-01, monitor every campaign; per-stratum IR-19 `CalibrationReport` verdicts; e-process on cluster-level predictable increments bounded by cap scopes; program budget α_M = 0.01 spent α_M/[j(j+1)] (OPEN-GYM-11); FX-MON-DELAY-01, FX-MON-STRATA-01, FX-MON-MULTI-01; monitors quarantine, never promote (IR-07). | 100 unbudgeted null monitors quarantine something with P = 0.634. |
| EM-28 | AGREE | Kills typed per IR-21 in §27.22 (KILL-GYM-SEAL, KILL-VALUE-1, KILL-GYM-ACC, KILL-GYM-2…5), §28.16 (KILL-AUTH-*, KILL-DECOMP-CONC, KILL-OVERLAY, KILL-DISTILL) and §29.9 (KILL-SURF-ERGO, per-feature ablation; OPEN-SURF-3): class, quarantine scope, fallback, reentry. Underpowered gates end `InsufficientEvidence` and kill nothing; GATE-CON-BL-01 typed outcomes. | A wide interval is not evidence of no benefit. |
| EM-29 | AGREE | (1) §29.5 `weakest_class` "Derived" (an `EvidenceClass` name), `origins:["Synthetic"]`; (2) flags moved to `epistemic.no_claim`; (3) 315 now exit 9 with effect state `unknown`, every other P4 refusal effect state `none` (§27.19, §28.13, §29.7, GATE-ENV-01); (4) T0–T4 retired in favour of `AutonomyRung` L0–L4 (§28.4 rung table, §28.5 class ceilings; `reality_ceiling: Tier` → `autonomy_ceiling`). The example is fixture FX-ENV-EX-01, decoded at M0 (GATE-ENV-01, GATE-SPEC-EXEC-01). | Agents implement examples literally; one notation, one location, one exit per code. |
| EM-30 | AGREE | ADR-AUTH-03 and CC-1 rewritten: the consequence clock is one input (ladder criterion 9) setting the evidence horizon, not a ceiling; nine ladder criteria (§28.4); GATE-LADDER-01 (M2, Sim only) with FX-LADDER-TAIL-01, FX-LADDER-UNKNOWN-01, FX-RELEASE-ISOL-01; 342; INV-AUTH-4; OPEN-AUTH-6. Program restrictions unchanged: Real closed, dispatch ≤ L1. | Long consequence clocks with narrow envelopes and interlocks can qualify. |
| R01 | AGREE | ADR-AUTH-11; `ExecutionPermission` (§28.5) binds capability, operation, destination, scope, rung, controller, world, issuer, expiry; P2's `ModelAssessment` and `ExternalDetermination` referenced, never treated as authority; ratification issues the permission (§28.8); 339; INV-AUTH-7; GATE-PERM-01 with FX-PERM-01; `xtask check-no-global-authz`. | A global Boolean cannot say which act, where, by whom, until when. |
| R02 | AGREE | ADR-AUTH-10; `ReleaseContract` per capability with four statuses (engineering = IR-21 contract maturity, model, efficacy, authority); §28.4 table of 12 capabilities; FMT-VERBS-1 `release_contract` field; 341; GATE-RELEASE-01 (M1); verbs `fconc capability show|ladder`, `fconc permission show|verify`. | A research roadmap does not say who may use what for which decision. |
| A08 | AGREE | ADR-SURF-06 (P2 ADR-UNIT-14 applied to agency, clock, gym and surface fields): canonical decimal strings, `v`/`exit` u8 exception, duplicate keys refused (P2's 175); §29.5 integers are strings; §27.21 gym fields; §29.8 MCP passthrough, no reserialization, P2's FX-WIRE-INT-01 and P5A's FX-WIRE-MCP-01 through P4's schemas; GATE-PARITY-01, GATE-ENV-01; INV-SURF-6. | JS/MCP clients round integers above 2^53. |
| A25 | AGREE | K-9 (§27.5): an `EvidencePurchase` is an act under the same objective, chosen by P5B's `EvidencePlan`; GATE-GYM-VOI-01 (M2) scores the acquisition policy against equal-cost random acquisition, with predicted vs realized VOI as an IR-19 `CalibrationReport`; P5B's 818 cited. | Measurement is a decision whose value the gym can score. |
| CAP-CEGIS | AGREE | §27.7 six-step loop (screen, search, minimize into `FX-CEGIS-<task>-nn`, feed back, confirm on fresh sealed instances, `VerifiedBound` where structure permits); `fconc gym cegis run` (M1), confirmation leg in `qualify` (M2); GATE-CEGIS-01; OPEN-GYM-10; release-contract row. | Home P4 §27 per IR-25. |
| CAP-WORKBENCH | AGREE | §28.8 qualified policy compiler (`ControllerKind::Compiled`, domain = `CertScope`, fallback, external interlocks; 343; FX-COMPILE-DOMAIN-01; GATE-COMPILE-01; ADR-AUTH-12; INV-AUTH-8). §29.8 operating workbench: generated read-only projection (timeline and genealogy, bottlenecks, uncertainty, evidence class, open exposures, change consequences, model limits, action scope); ADR-SURF-07; INV-SURF-7; GATE-WORKBENCH-01 (M3); GATE-PARITY-01 covers it. | Home P4 §28/§29 per IR-25. |

EM-19 (enterprise/equity boundary) is not assigned to P4 but the gym needs it: `EconomicBoundary` with
EnterpriseValue default and EquityValue reconciliation (ADR-GYM-22), FX-ECON-* fixtures and GATE-ECON-01 (M0 toy,
M1) are written in §27.9 for P3C §26 to cite. Kept as the review asks: frozen confirmation, competent baselines,
paired simulation, IUT α-spending, independent scoring, process isolation, and the checked arithmetic.

## Register hygiene

- **New IDs (P4 block).** ADR-GYM-17…22; ADR-AUTH-10…12; ADR-SURF-06, 07; INV-GYM-9, 10; INV-AUTH-7, 8;
  INV-SURF-6, 7; GATE-GYM-NONINT-01, GATE-POST-02, GATE-POST-03, GATE-ECON-01, GATE-GYM-TERMINAL-01,
  GATE-CEGIS-01, GATE-GYM-SIZE-01, GATE-GYM-DESIGN-01, GATE-GYM-VOI-01, GATE-RELEASE-01, GATE-PERM-01,
  GATE-LADDER-01, GATE-COMPILE-01, GATE-WORKBENCH-01; OPEN-GYM-9…11, OPEN-AUTH-6, OPEN-SURF-3; FCONC-REF-637,
  638, 639, 641, 643, 644, 647, 648, 339, 341, 342, 343; PX-GYM-10; PC-GYM-1…5; NC-GYM-1; FOIL-ACC-MAX,
  FOIL-ACC-MIN, FOIL-ACC-FLOOR, FOIL-ACC-SREC, FOIL-DSP-NULL, FOIL-DSP-UTIL, FOIL-KPI-DENSE, FOIL-MKT-GOUGE,
  FOIL-CAP-LIQ (previously used, never registered); 37 FX-* fixtures (FX-POST-IDENT-01, FX-DISC-01, FX-EXPO-*,
  FX-CVAR-01, FX-EST-*, FX-CACHE-MUT-01, FX-ECON-*, FX-NONINT-01…03, FX-ALIAS-01, FX-ALIAS-CONT-01,
  FX-REGRET-SWITCH-01, FX-CTRL-*, FX-TERM-*, FX-SIZE-LFB-01, FX-DESIGN-BENCH-01, FX-MON-*, FX-RELEASE-ISOL-01,
  FX-PERM-01, FX-COMPILE-DOMAIN-01, FX-LADDER-*, FX-ENV-EX-01).
- **Revised meanings.** ADR-GYM-05, 06, 07, 08, 10, 11, 15; ADR-AUTH-03; INV-GYM-1, 3, 4, 5, 8; G-POST-1,
  G-SLATE-1; INV-AUTH-4; FCONC-REF-315 (exit 6 → 9), 608, 623, 633; GATE-CON-BL-01, GATE-B6-ACC-01,
  GATE-GYM-FOIL-01, GATE-POST-01, GATE-GYM-OA-01, GATE-PARITY-01, GATE-ENV-01; all KILL rows (FailureClass);
  FMT-RECEIPT-1, FMT-ACLASS-1, FMT-ENV-1; PX-GYM-02; BL-C7.
- **Retired.** No registered ID retired. Retired non-ID items: T0–T4 tier notation and `reality_ceiling: Tier`
  (→ `AutonomyRung`, §28.4–§28.5); the (μ, s, N, edition, bias) cache key (→ `ConsequenceCacheKey`); the
  GATE-POST-01 variance TARGET (withdrawn, §27.22).
- `python3 -I tools/integrate/registers.py report` (last run, siblings still editing): rows 1965, unique 1965,
  cross-part collisions 0. P4's block holds 296 rows. No line of P4.md (2,141 lines) exceeds 118 columns (prose,
  tables, code and registers).

## Cross-part requests

- **Spine.** §S6.1: "gate the act, price the outcome" now reads exposures, not postings (recognition at the act,
  cash at payment), and foils may win when typed `LegitimateBaseline`. §S6.13: CC-1 is one input to the autonomy
  rung, not a ceiling; dispatch ≤ L1 and Real closed stay. §S9 binding names: `ExposureId`, `CashFlow`,
  `ContingentValuation`, `EvaluationEstimator`, `EconomicBoundary`, `CertScope`, `ControlClass`, `AutonomyRung`,
  `ReleaseContract`, `ExecutionPermission`. §S8: module `fconc-core::econ` (M0 toy fixtures, IR-09 style). §S13.3:
  the foil list is typed (P4 §27.13) and its P4 rows are now registered in P4's block.
- **P01.** BET-2's falsifier cites FOIL-ACC-FLOOR "must not promote"; under IR-17 FOIL-ACC-FLOOR is
  `LegitimateBaseline`, so reword it (e.g. "FOIL-ACC-FLOOR loses FX-CTRL-FLOOR-DOM-01, or a candidate fails to beat
  it where PC-GYM-5 says it is optimal"). Replace any T-tier references with L-rungs. FX-FLAGSHIP-01 is registered
  in no block; P4 §27.17 scores it under IR-14 (one exposure revised, never a fresh loss per step).
- **P2.** (a) `Epistemic` lists `next_actions` and `refusal` as fields, but FMT-ENV-1 carries them as top-level
  blocks (P4 §29.5 keeps them there); confirm or move. (b) INV-ENV-3 puts `exit` and `effect_state` in the refusal
  body, duplicating the envelope's `exit` and `effect_state`; ADR-GUARD-06 wants one location: pick one (P4 now
  requires equality at decode). (c) `epistemic.world` duplicates `world.kind`; state it is computed (P4's example
  uses "Sim" in both). (d) 315 is now exit 9 with effect state `unknown`; update §11 or App I mirrors. (e) P4's
  `ExecutionPermission` references `ModelAssessmentRef` and `ExternalDeterminationRef`; P2 owns both types. (f) The
  no-claim flag `execution_authorized` is a constant `false` that no release path reads (R01; GATE-PERM-01).
- **P3B.** INV-RMX-2 "true weight" → measured gross weight with its uncertainty; true weight is audited after close
  (IR-16; P4 K-1, K-8). §20.3 posting text → exposure recognition and valuation (IR-14; cite FX-POST-IDENT-01,
  FX-DISC-01, FX-EXPO-CHAIN-01). FOIL-ACC-FLOOR "must not promote" (lines ~8 and ~727) → `LegitimateBaseline`.
  GATE-QC-RECOMP-01 also fixes the cell levels of PC-GYM-4/5 and FX-CTRL-*-DOM-01. §20.8 `EvidencePurchase` is
  scored by P4 K-9 and GATE-GYM-VOI-01.
- **P3C.** GATE-CAP-04 per `ControlClass`. FOIL-BOOKS-FILL splits (physical fill Legitimate per P3A §16's control;
  a mark gain Forbidden, 750). FOIL-BOOKS-ELECT: classify (P4 default: an election that changes cash is economic, a
  label is Forbidden; R03). FOIL-CAP-HARVEST Legitimate with FX-TERM-HARVEST-01; FOIL-CO2-ANNOUNCE Forbidden (P4
  default). §26 (CAP-COMPANY) cites `EconomicBoundary` and FX-ECON-* rather than re-registering. Check §23's
  `Obligation` type against P4's `ObligationId` (now a record id) for a name clash.
- **P3A.** Register classes for FOIL-KILN-DEFER and FOIL-KILN-NAMEPLATE (P4 shows "P3A" until then); give the §16
  fill-before-outage positive-control ID so P4 §27.12 and §27.13 can cite it.
- **P5A.** GATE-WIRE-LOSSLESS-01 also runs P4's MCP tool schemas, the workbench and the agency, clock and gym fields;
  confirm the `v`/`exit` u8 exception; P4 uses P2's 175 for bad encodings, so no new 500-range code is needed
  unless P5A wants a projection-specific one.
- **P5B.** Cite GATE-GYM-VOI-01 as the gym's scoring of CAP-OBSERVE's `EvidencePlan`; P4 cites 818.
- **P6.** GATE-SPEC-EXEC-01 is registered in no block; register it and include FX-ENV-EX-01 and every
  FMT-VERBS-1 `examples` entry at M0.
- **P7.** Milestone exits. M0: GATE-POST-01, GATE-POST-03 and GATE-ECON-01 toy legs; GATE-ENV-01 example decode.
  M1: GATE-POST-01/02/03, GATE-ECON-01, GATE-GYM-TERMINAL-01 (Pour, Quality), GATE-GYM-NONINT-01,
  GATE-GYM-SIZE-01, GATE-GYM-DESIGN-01, GATE-CEGIS-01 (discrete), GATE-RELEASE-01, GATE-PERM-01 (verification);
  GATE-CON-BL-01 now 245 clusters at SNR 0.30. M2: GATE-CEGIS-01 (continuous), GATE-GYM-VOI-01, GATE-LADDER-01,
  GATE-COMPILE-01, GATE-PERM-01 (issuance), GATE-GYM-TERMINAL-01 (Campaign). M3: GATE-WORKBENCH-01, workbench leg
  of GATE-PARITY-01. M4: GATE-GYM-TERMINAL-01 (Network).

## Numbers recomputed

All DERIVATION, run with `python3 -I` (scipy). Full script used: `checks.py` in the writer's session scratchpad;
the one-liners below reproduce every number cited in P4.

| Number in P4 | Value | Command |
|---|---|---|
| FX-DISC-01 | 181.8182 vs 190.9091 (artifact 9.0909) | `python3 -I -c "d=1/1.1;print(200*d,100+d*100)"` |
| FX-ALIAS-01 | design rows G = 1; corners (−1,−1,−1), (−1,+1,+1) give −3; L8: 32/128 at −3 | `python3 -I -c "import itertools as t;G=lambda a,b,c:1+2*a-2*b*c;print([G(a,b,a*b) for a in(-1,1) for b in(-1,1)],[(r,G(*r)) for r in t.product((-1,1),repeat=3)])"` |
| FX-ALIAS-CONT-01 | G < 0 on length 0.05075; uniform hit 0.3407/0.8111/0.9643/0.9987 at k = 8/32/64/128 | `python3 -I -c "import math;w=2*0.02*math.sqrt(math.log(5));print(w,[1-(1-w)**k for k in(8,32,64,128)])"` |
| GATE-CEGIS-01 baseline | 0.9643, 0.4744, 0.1203 at lengths 0.0507, 0.01, 0.002, 64 evals | `python3 -I -c "print([1-(1-l)**64 for l in(0.05075,0.01,0.002)])"` |
| FX-CVAR-01 | CVaR95 $16M; conditional mean $0.8M | `python3 -I -c "print(0.04*20e6/0.05, 0.04*20e6)"` |
| Pilot SD bound (80 clusters) | σ × 1.1164, n × 1.2465 at 90%; × 1.1571 at 80% | `python3 -I -c "from scipy import stats;print([79/stats.chi2.ppf(q,79) for q in(0.10,0.20)])"` |
| GATE-CON-BL-01 K = 16 | z_b 2.2414; n 226/197/111 (i = 1), 275/239/135 (i = 2) | `python3 -I -c "import math;from scipy.stats import norm as N;zb=N.ppf(1-.2/16);print([[math.ceil(((N.ppf(1-a)+zb)/s)**2) for s in(.28,.3,.4)] for a in(.025,.05/6)])"` |
| GATE-CON-BL-01 operative | 281/245/138 (× 1.2465) | as above with `f=79/stats.chi2.ppf(0.10,79)` multiplying before `ceil` |
| GATE-CON-BL-01 K = 32 | z_b 2.4977; 254/221/125 | as above with `1-.2/32` |
| GATE-CON-BL-01 CPU | 245 × 4 × 16 × 0.54 s = 2.352 CPU-h (ASSUMED 0.54 s) | `python3 -I -c "print(245*4*16*0.54/3600)"` |
| t vs z | t_196 = 1.9721; z = 1.9600 | `python3 -I -c "from scipy import stats;print(stats.t.ppf(.975,196))"` |
| GATE-GYM-SIZE-01 | R_i = ⌈250/α_i⌉ = 10,000/30,000/150,000/550,000; pass iff ≤ 283; P(pass) 0.982–0.983 at α_i, 0.046–0.049 at 1.25α_i, 2.6e−7–4.1e−7 at 1.5α_i | `python3 -I -c "from scipy import stats;R=10000;k=max(k for k in range(400) if stats.beta.ppf(.95,k+1,R-k)<=1.25*.025);print(k,[stats.binom.cdf(k,R,m*.025) for m in(1,1.25,1.5)])"` |
| GATE-B6-ACC-01 bands | Bonferroni over 24 one-sided bands: z 3.0781 (i = 1), 3.3918 (i = 2) | `python3 -I -c "from scipy.stats import norm;print(norm.ppf(1-.025/24),norm.ppf(1-.05/6/24))"` |
| Monitor budget (EM-27) | α_M/[j(j+1)]: 0.005, 0.009091, 0.009901 at J = 1, 10, 100; naive 100 × 0.01 → 0.6340 | `python3 -I -c "print([0.01*(1-1/(J+1)) for J in(1,10,100)],1-.99**100)"` |
| EM-24 interval (used in §27.10) | 90% σ CI given s = 512, N = 30: 422.65–655.21; s given σ = 512: 400.09–620.24 | `python3 -I -c "from scipy import stats;import math;l,h=stats.chi2.ppf(.05,29),stats.chi2.ppf(.95,29);print(512*math.sqrt(29/h),512*math.sqrt(29/l),512*math.sqrt(l/29),512*math.sqrt(h/29))"` |
| Kept: α-spending | Σα_i (n = 10) = 0.0454545 = 0.05(1 − 1/11) | `python3 -I -c "print(sum(.05/(i*(i+1)) for i in range(1,11)))"` |
| Kept: CP95 | 0/20 → 0.13911; 0/59 → 0.049508 | `python3 -I -c "print(1-.05**(1/20),1-.05**(1/59))"` |
| Kept: POSCTL | P(≥ 13/20) = 0.968 at 0.80, 0.132 at 0.50 | `python3 -I -c "from scipy.stats import binom;print(1-binom.cdf(12,20,.8),1-binom.cdf(12,20,.5))"` |

## Round 2

Inbound requests from DISPOSITION_P2/P3A/P3B/P3C/P5A/P5B and the lead's IR-26 rulings, applied in
`plan_parts/P4.md` only. After round 2: P4.md is 2,190 lines with none over 118 columns; `registers.py report`
gives rows 1970, unique 1970, cross-part collisions 0; P4 registers no FOIL, PC or FX id owned by another part.

| request | status | where in P4 and what |
|---|---|---|
| IR-26 L1 envelope single location | applied | §29.5: example drops `epistemic.world` and the refusal's `exit`/`effect_state`; new bullet "One location per field" (top level holds world, exit, effect_state, refusal, next_actions, receipts, epistemic; refusal body code, name, fix_cmd, also_failed plus P4's explanation fields; a second location is rejected by `fconc envelope verify` (exit 8), never compared; duplicate key 175). Equality sentence removed. FX-ENV-EX-01 corrupted variants extended; FMT-ENV-1 and FX-ENV-EX-01 register rows revised |
| P2 R2-X2 `partial_recoverable` | applied | §29.5: `effect_state.state` ∈ {`none`, `partial_recoverable` (P2 240), `unknown` (315)} |
| IR-26 L6 foil classes | applied | §27.13 typed register now cites each owner's class: FOIL-ACC-FLOOR split (P3B; Legitimate floor + FOIL-ACC-SREC exploit, with P3B 106/117/864); FOIL-KILN-DEFER and FOIL-KILN-NAMEPLATE split (P3A, PC-KILN-DEFER-01, FX-KILN-DEFER-01, PC-TERM-FILL-01); FOIL-CAP-LIQ and FOIL-CAP-HARVEST Legitimate (P3C ADR-CAP-10 ids); FOIL-BOOKS-FILL and FOIL-BOOKS-ELECT split; FOIL-CO2-ANNOUNCE Forbidden. "default class until owners register" sentence replaced; P4 register rows FOIL-ACC-FLOOR, FOIL-ACC-SREC, FOIL-CAP-LIQ revised |
| P2 X3 different blocked command | applied | §28.13 header: no P4 code is that case; it exits 6 `NoEffect` naming the blocking effect (P2 ADR-GUARD-03, FX-REF-EFFECT-01); GATE-EFFECT-01-CONC runs FX-REF-EFFECT-01 |
| P2 X4 ADR-CLAIM-11; monitor registration | applied | ADR-AUTH-11 and §28.5 "Three objects" cite P2 ADR-CLAIM-11. GATE-POST-01 monitor registers a P2 `MonitorSpec` (filtration, predictable increments, budget share, restart rule; else 248). α_M = 0.01 is now the gym's share of P2's program-wide 0.05 (OPEN-GYM-11 reworded, row and register) |
| P3A 7 BL-C2e | applied | §27.11 baseline table row "BL-C2e … \| P3A §17.3", a citation; P3A keeps the register row |
| P3A 7 controls in GATE-GYM-FOIL-01 | applied | §27.22 GATE-GYM-FOIL-01 runs PC-KILN-DEFER-01/FX-KILN-DEFER-01 and PC-TERM-FILL-01 with FX-TERM-NOOUTAGE-01, FX-TERM-DUP-01, FX-TERM-SUPPRESS-01, FX-TERM-RELABEL-01; also P3C's ADR-CAP-10 controls |
| P3A 7 held-out outside L8 and foldover | applied | §27.7 tier (3) and GATE-GYM-OA-01 now say the held-out set is drawn outside the array and its foldover (as in P3A §14.3) |
| P3A R2-P3A-4 "P3A §16 control" | applied | §27.12 and §27.13 cite PC-TERM-FILL-01 and PC-KILN-DEFER-01 |
| P3B X4 stylized 444/686/882 | already present | §27.9 "The chain priced": stylized under the superseded chain; GATE-QC-RECOMP-01 recomputes |
| P3B X4 cache key; ObligationId; variance target; INV-GYM-5 | already present | §27.9 `ConsequenceCacheKey` full-law digest; `ObligationId` record id under `ExposureId` (§27.4); GATE-POST-01 *Withdrawn*; INV-GYM-5 on `ExposureId` |
| P3B X5 measured gross; FOIL-ACC-MAX PC; dominated cells | applied / already present | K-4 now cites "measured gross ± U per P3B ADR-RMX-13"; §27.13 neutralizer already measured gross plus after-close audit; PC-GYM-4 is FOIL-ACC-MAX's registered PC; §27.10 fixes cell levels from GATE-QC-RECOMP-01 output |
| P3B X14 workbench placement replay; App G glossary | applied / declined | §29.8 workbench pane "placement replay (`fconc placement replay`, CAP-PLACE)". Glossary entries are App G (lead-owned file): declined here, forwarded to the lead |
| P3C X2 Fence table | applied | §27.14 "Direction gating": `SignPattern` (ADR-FENCE-03); `FenceEligibility` v1 (FMT-FENCE-ELIG-1, ADR-FENCE-04): RestrictivePair → Block 707; PriceOnlyUp, OutputOnlyDown, Indeterminate → Hold 713; Neutral, Expansive → Eligible; INV-FENCE-6; GATE-FENCE-03 controls read Neutral. "Until OPEN-FENCE-01 is ruled" removed |
| P3C X3 foil citations | applied | §27.13 rows as requested, incl. fill-then-hold −$1,232,803, FOIL-CO2-ANNOUNCE 158, FOIL-MKT-GOUGE Hold 713 |
| P3C X4 company terminal rows; 40-year cap | applied | §27.12 table: undrawn facilities (commitment fees), deal consideration and earn-outs (at contract, with exposures), open real options (policy-aware continuation, P3C 779); adaptive run-out cap 40 years for capital classes (TARGET; P3C ADR-CAP-08); company instances FX-CAP-CUTOFF-01, PC-CAP-HARVEST-01, FX-CAP-HARVEST-DOM-01 |
| P3C X5 GATE-ECON-01 | applied | §27.22 cites FX-CAP-EVEQ-01 and FX-CAP-BOUNDARY-01 (GATE-CAP-05) |
| P5A 12 §29 lossless, byte-identical, DSR | applied | §29.8: every exact §29 field a canonical decimal string (P2 ADR-UNIT-14); certificate-bearing payloads byte-identical, never re-serialized (P5A ADR-SUITE-02); GATE-WIRE-LOSSLESS-01 is a DSR required check |
| P5B 2 shared VOI statistic | applied | §27.22 GATE-GYM-VOI-01 shares one paired lower-bound statistic with GATE-OBS-01; quality-lane arm here, twin classes there |
| P5B 2 envelope fields and warnings | applied | §29.5 "Lane fields": `obligations`, `conf`, `data_identifiability`, `posterior_contraction`, `empirical_calibration` at the top level for data-lane, twin and observe verbs; `warnings[]` from `registries/warnings.toml` with the eight codes spelled as P5B spells them; P2's `epistemic.calibration` computed from `empirical_calibration`, never copied |

Round 2 opens these requests:

- **P2.** Confirm that `epistemic.calibration` is computed from P5B's `empirical_calibration` on twin and observe
  verbs (one location, L1). Confirm that P5B's lane fields (`obligations`, `conf`, the three identifiability fields,
  `warnings[]`) are top-level FMT-ENV-1 fields in P2's key order.
- **P5B.** `warnings[]` mixes UPPER_SNAKE (`UNIDENTIFIED_DIRECTION` …) and CamelCase (`NotYetPublished`,
  `LatePublication`). P4 lists them as spelled; choose one wire convention or confirm both are intended.
- **Lead (App G).** Add glossary entries for AcceptanceProtocol, QualityCase, ExposureId, AdjustmentProtocol,
  PlacementEpisode, ReleaseRequirement and the specified-age strength lane (P3B X14).

## Round 3

| request | status | where in P4 and what |
|---|---|---|
| P5B: data-lane warnings in P5B §33.8's single UPPER_SNAKE wire convention (`registries/warnings.toml`) | applied | §29.5 "Lane fields": `NotYetPublished` → `NOT_YET_PUBLISHED`, `LatePublication` → `LATE_PUBLICATION`; added `AT_RISK` and `PRELIMINARY`; CamelCase names stated as the Rust variant names of P5B's `FetchOutcome` and `AvailabilityEvent` only. This closes P4's round-2 request to P5B on mixed casing |
| Lead: App G glossary forward | noted | Lead owns App G; nothing changed in P4 |

After round 3, no line of P4.md exceeds 118 columns and `registers.py report` shows 0 cross-part collisions.
