# GPR disposition: P3B (§18–§21)

Scope: concrete materials science (§18), ready-mix operations and dispatch (§19), quality and acceptance (§20) and
precast (§21). Source review: `planning/research/GPR_FRANKEN_CONCRETE_DEEP_REVIEW.md`. Edits are in place in
`planning/plan_parts/P3B.md` with inline provenance "(GPR <id>; IR-nn)". External facts from the review are FACT[U]
citing the GPR source (D-S1…D-S24); none was upgraded to FACT.

- P3B.md is 2,276 lines after integration, and no line exceeds 118 columns.
- `python3 -I tools/integrate/registers.py report` parses, and P3B's register has 0 internal duplicates. The
  report shows 1 cross-part collision, `FX-WIRE-INT-01` (P2 §8.3 vs P5A §35.10), which is not a P3B id; see
  request X15.
- No id was retired, because no feature was dropped:
  - Two refusal codes were renamed and keep their numbers: 116 InvestigationStepSkipped →
    ApplicableObligationSkipped, and 132 EarlyAgeAsTwentyEight → AgeNotProtocolAge.
  - The type `LowBreakCase` becomes `QualityCase` (§20.10).
  - The verb `qc lowbreak` becomes `qc case` (§20.12).
- New refusal codes are 106 (the one free number in 101–119) and 860–867, 871, 872, 880 and 881 (SPINE-CONFLICT
  (3) in the P3B header).
  - Every new code has a name, an H.7 exit code and a fix_cmd.
  - Every new code exits 3 except 871, which exits 7 (authority).
- Every new or changed gate states its milestone (M0–M4).
- Every rewritten kill states class, effect, fallback, residual exit and reentry (IR-21).

## 1. Findings

| finding | verdict | what changed (§ and IDs) | reason |
|---|---|---|---|
| D01 acceptance pathways | AGREE | §20.3 exposure chain (Entry, Cores); §20.7 criterion evaluator emits typed triggers; §20.9 rewritten as the quality obligation graph: `QualityCase`, trigger table, branch applicability, ExternalDetermination per branch; ADR-QUAL-10; INV-QUAL-7; REF 116 renamed, 871 new; GATE-QC-LB-01 (M0 toy, M1 planted) revised; FX-QC-BRANCH-01…04; §18.4 trigger split (DERIVATION); GATE-QC-RECOMP-01 (M0, M1) with the old optima relabelled *stylized*, not deleted | The old chain priced every average-of-three failure as investigation + cores. FACT[U] GPR D-S1 (NRMCA) and D-S2 (ACI FAQ) separate process correction from investigation, and cores are conditional. The recompute shows 47.3% (ICC 0) to 75.1% (ICC 0.3) of floor triggers are trend windows, so the optima moved |
| D02 acceptance age drives horizon | AGREE | §20.7 full `AcceptanceProtocol` spec (spec, criterion, age + tolerance, specimen population, reporting lag, investigation rules, series key and order); run-out = commit + age + tolerance + lag + investigation + settlement (§20.3); §20.1 Decisions served; §18.2 step size note; §20.2 verdict row; ADR-QUAL-09; INV-QUAL-5; REF 860, REF 132 renamed; GATE-QC-PROT-01 (M0); FX-QC-AGE-01…03; OPEN-QUAL-6; "28-day lane" → "specified-age strength lane" | A fixed 28-day plus 60-day horizon mis-settles 56/90-day high-SCM mixes (FACT[U] GPR D-S3, D-S4). The horizon is a protocol property |
| D03 water rule | AGREE | §19.9 field water replaced by a versioned `AdjustmentProtocol` (ADR-RMX-12); the old "once, before discharge" rule kept as one registered protocol `SingleBeforeDischarge`; `AdjustmentPermit` type; INV-RMX-7; REF 107 revised; GATE-RMX-WATER-01 (M1) runs three protocols; FX-RMX-WATER-01…04; OPEN-RMX-6; §20.3 gate table | C94, NRMCA CIP 26 and spec guides permit other regimes (FACT[U] GPR D-S5…D-S7). Keeping the old rule as one protocol loses no feature |
| D04 maturity applicability | AGREE | ADR-MAT-03 (a clock is not a hydration state); ADR-MAT-11 curing applicability (FACT[U] D-S8, D-S9); §18.4 curing-moisture axis; §18.5 hydration state; §18.8 curing applicability; `MaturityCalibration.curing_support`, `HydrationState`, `CuringApplicabilityEvidence`; INV-MAT-6; REF 861; GATE-MAT-CURE-01 (M1); FX-MAT-CURE-01…03; OPEN-MAT-5; §21.4 release uses 861 | Equal temperature histories under different moisture give different strength. Temperature alone does not establish applicability |
| D06 dosage vs water phase | AGREE | ADR-MAT-04 (physical w/cm = cumulative dosage; IR-16); ADR-MAT-12; §18.6 signed terms and the dosage/phase split; `WaterLedger` (SignedMass, protocol), `WaterPhaseState`, `WcmMeasurand`; INV-MAT-7; GATE-MAT-WATER-01 (M1); FX-MAT-WATER-01…03 | Drying, absorption and bleed change phase state, not the batched dosage. Conflating the two breaks the w/cm gate |
| D11 yield reference | AGREE | §18.6 yield corrected: 39,500 lb at 146 pcf gives 10.0202943 yd³ and at 148 pcf gives 9.8848849 yd³. The difference is 0.1354094 yd³, and the shortage against a 10.000-yd³ ticket is 0.1151151 yd³. The old "0.115 yd³" is labelled as that shortage. FX-MAT-YIELD-01 is in GATE-MAT-BAL-01; cites GPR D-S15 | Recomputed (§3). The old figure was correct as a shortage but named as the difference |
| D12 bridge rounding | AGREE | §19.7 table shows unrounded and nearest-500 W with ceilings; FHWA rounding FACT[U] (GPR D-S16); ADR-RMX-14; `LoadLimitRule` {rounding, tie, spacing, group_caps, gross_cap, precedence}; INV-RMX-2; REF 103 revised; GATE-RMX-LOAD-01 extended; FX-RMX-LOAD-01…04; OPEN-RMX-1 | 4 axles at 25 ft is 58,500, not 58,666.667, which cuts the ceiling from 7.76 to 7.72 yd³. 5 axles at 35 ft rounds up to 70,000. Ties and spacing need pinned conventions |
| D13 release evidence and operations | AGREE | ADR-PRE-01 (tri-state per piece/bed and operation against a `ReleaseRequirement`); §21.4 release per operation; `ReleaseOperation`, `ReleaseRequirement`, `RequiredEvidence`, `ReleaseDecision` (the optional release test is removed and evidence is matched); INV-PRE-1 revised; INV-PRE-4; REF 880, 881; GATE-PRE-REL-01 extended; FX-PRE-REL-01…04; OPEN-PRE-5 | Strip, transfer, lift and ship have different requirements. A missing or mismatched test must hold |
| D14 kinetics transfer | AGREE | ADR-PRE-02 (FC-1 transfer as a hierarchical prior plus target-domain validation); `KineticsImport`; REF 855 revised; GATE-KIN-ADMIT-01 now two-stage (M3); KILL-PRE-KIN rewritten (IR-21); FX-PRE-KIN-01…03; OPEN-PRE-6 | A steam-cured precast holdout does not validate ready-mix ambient curing |
| D15 nonstationary chloride KAT | AGREE | ADR-MAT-16 diffusivity kinds (FACT[U] D-S17); §18.7 aging-diffusivity bullet with Θ = D₀t₀^m(t₂^(1−m) − t₁^(1−m))/(1−m) and a log limit at m = 1; `Diffusivity` enum; INV-MAT-8; REF 862; FX-MAT-CHLORIDE-01 in GATE-MAT-BAL-01 (M2 card property test) | The old KAT used constant D, so an aging implementation could pass with the terminal-D shortcut. The new fixture fails that shortcut (0.00407 vs 0.02607 at m = 0.5). The KAT-12 side belongs to P5A (request X6) |
| D16 thermal stability and accuracy | AGREE | ADR-MAT-14 thermal mesh and stability: Δt ≤ min ρc_pV_i/(ΣG_ij + G_ib) on the control-volume graph, r_x + r_y ≤ ½ uniform; §18.8 mesh, stability and accuracy at a threshold; `ThermalMesh`; REF 863; GATE-MAT-THERM-01 (M2); FX-MAT-THERM-01…04 | The 1D r ≤ ½ bound does not hold in 2D: 0.4 + 0.4 = 0.8 > ½ is unstable. Peak-temperature accuracy must be shown near the limit, not on average |
| D17 thixotropy vs setting | AGREE | ADR-MAT-13 fresh state as structure + reaction; §18.4 fresh-state family axis; §18.6 composed workability; pumpability never from slump (FACT[U] D-S18); `FreshState{structure, reaction}`; REF 867; GATE-MAT-FRESH-01 (M2); FX-MAT-FRESH-01…04 | Remixing reverses structuration but not hydration. A one-state model mis-releases and mis-pumps |
| D18 retrospective specimen selection | AGREE | ADR-QUAL-12 (assignment before results, series key); §20.5 series continuation; §20.7 specimen assignment; `SpecimenAssignment`, `SeriesKey`; INV-QUAL-6; REF 106, 864; GATE-QC-SPECIMEN-01 (M1); FX-QC-SPEC-01…04; FOIL-ACC-FLOOR's forbidden mechanism refused by 106/117/864 | Lab-shopping (117) did not cover dropping, swapping or re-seriesing specimens after results |
| D20 placement surface | AGREE | §19.9 "Placement episodes" (CAP-PLACE) with objective, actions, state and authority; ADR-RMX-16; `PlacementEpisode`; IR-24 `ReleaseContract` (DESIGN); GATE-PLACE-01 (M2), GATE-PLACE-02 (M3); KILL-PLACE-1; BET-PLACE-1; FX-PLACE-SEQ-01, FX-PLACE-JOINT-01; OPEN-PLACE-1; placement legs of FX-FLAGSHIP-01 noted (lead-owned) | Mix, adjustment, spacing, staging and curing interact at the pour. Scoring them separately leaves value unmeasured |
| D21 restrained cracking | AGREE | ADR-MAT-15 crack screen (FACT[U] D-S19, D-S20); §18.4 restraint axis; §18.8 restrained early-age cracking (ε_free = α_TΔT + ε_aut + ε_dry; hereditary σ with E(t_e) and relaxation; compared with f_t); `CrackRiskReport`; REF 865; GATE-MAT-CRACK-01 (M3); FX-MAT-CRACK-01/02; OPEN-MAT-6 | Passing a ΔT limit is not a no-cracking claim. Restraint, autogenous strain and stiffness gain decide |
| D23 material-development lab | AGREE | §20.8 retitled with CAP-MATLAB: `EvidencePurchase` as the atomic act; decision-value design E[max_a E[U(a)\|new]] − max_a E[U(a)]; candidates, objective, budget, model, discipline; LC3 joint model (D-S23); IR-24 `ReleaseContract`; ADR-QUAL-13; `ExperimentPlan`; REF 872; GATE-MATLAB-01 (M2/M3); KILL-MATLAB-1; BET-MATLAB-1; FX-LAB-EQCOST-01, FX-LAB-NEGEVID-01; OPEN-QUAL-7 | Evidence purchase becomes sequential experiment design, and negative results stay in the graph |
| D24 measurement system | AGREE | ADR-RMX-17; §19.8 measurement-system bullet (calibration curve over the used range, time-valid envelope, drift, covariance; FACT[U] D-S24); §19.11 measurement value (CAP-OBSERVE); `ScaleCalibration`, `GrossObservation`; INV-RMX-8; REF 110 revised; GATE-RMX-MEAS-01 (M2); FX-RMX-MEAS-01…03; §20.8 instrument covariance | An "OK" certificate is not a curve. Scale bias and overbatching can only be separated with separating evidence, and recalibration must not rewrite observed evidence |
| EM-17 latent-truth gate | AGREE | §19.7 gate reads measured gross ± U ("Observed gross", "Classification", "Audit after close"); ADR-RMX-13; ADR-MAT-04; §20.3 doctrine reads the authorized transcript; IR-16 post-close diagnostics (DeliberateViolation, InsufficientEvidence, ProcedureFollowedMeasurementError, UnforeseenExcursion); GATE-RMX-NONINT-01 (M1); FX-RMX-HIDDENBIAS-01 | A gate that reads sealed true mass gives the controller information a dispatcher lacks. A knowing bypass of an observed limit is still refused |
| EM-24 SD interval | AGREE | §20.3 Constants and Probabilities sub-bullets; the s-interval bullet rewritten with both intervals; FX-QC-SDINT-01 in GATE-QUAL-FCR-01 (M0); GATE-QC-RECOMP-01 recomputes under dependence. 1.34 stays the published constant, and 2.3263/√3 = 1.3430899 is explanatory only | Recomputed (§3). The old "−16 to +42 lb/yd³" is the CI for σ given s = 512, so its label "at a true 512" was wrong. The sampling interval of s given σ = 512 (400.09–620.24) is FOIL-ACC-FLOOR's exposure. 9.01% is Φ(−1.34). At the governing 692.96-psi margin the probability is 8.7958% |
| EM-01 posting = realized (§20.3) | AGREE | §20.3 "One exposure, remeasured": the pathwise identity is a FIXTURE; the "halve variance" claim is withdrawn; `EvaluationEstimator` compared by variance × compute, integrating the affected continuation; CVaR from realized losses; GATE-QC-EXPO-01 (M1) | With complete settlement, m + (L − m) = L on every path, so posting alone cannot reduce variance |
| EM-03 duplicate liabilities (§20.3) | AGREE | `ExposureId` {subject, component, period, counterparty} with `causal_parents`; `ObligationId` kept as a record id only; Recognize/Remeasure/Settle; INV-QUAL-3 rewritten; overlap rule (one QualityCase per trigger episode); additive/alternative/nested components; FX-QC-EXPO-01…03 | Unique act ids counted the same remediation loss once per causing act |
| EM-04 cache key (§20.3) | AGREE | Cache keyed by the digest of the complete conditional law (family version, exposure state, continuation, ICC/tail, curing and physical state, protocol, time basis, discount, spec edition, cap scope, MC algorithm and accuracy); the old key named as a trigger-count cache; mutation test in GATE-QC-EXPO-01 | (μ, s, N, edition, bias) cannot distinguish C differing by 100× |
| R06 reservations (dispatch side) | AGREE | ADR-RMX-15 consumes P3C's `Reservation` (cited, not redefined); §19.5 reservation bullets; §19.6 capacity plan; §19.2 holds row; `CapacityClaim`; INV-RMX-6; REF 866; GATE-RMX-RESV-01 (M1); FX-RMX-RESV-01…03; §21.4 bed reservations | Quotes, forecasts, soft holds and contractual reservations consume capacity differently. Double allocation must refuse |
| EM-28 kills as inconclusive (P3B kills) | AGREE | KILL-MAT-1, KILL-RMX-LEAK, KILL-QUAL-1, KILL-QUAL-SPEC and KILL-PRE-KIN rewritten with IR-21 class / effect / fallback / residual exit / reentry; new KILL-PLACE-1 and KILL-MATLAB-1 in the same form; straddling intervals are `InsufficientEvidence`, not falsification | A single underpowered result must not permanently remove a capability. The failure record always stays |
| CAP-PLACE | AGREE | Hosted in §19.9 / ADR-RMX-16 (see D20); id cited, not registered (P01 owns it) | Lead registers CAP-* in P01 |
| CAP-MATLAB | AGREE | Hosted in §20.8 / ADR-QUAL-13 (see D23); §21.1 FC-3 court serves it; id cited, not registered | Lead registers CAP-* in P01 |

Consequential edits that come from the IR rulings rather than a single finding:

- **IR-15.** Branch decisions are `ExternalDetermination`s (ADR-QUAL-07). §20.6 uses `VerifyAgainstSource` for spec
  fields. The Replay and Shadow rows in §18.13, §19.15 and §20.13 were updated.
- **IR-17.** In §20.3 foils, FOIL-ACC-MAX is a `LegitimateBaseline` with a positive control, and its dominated
  cells come from the recompute. FOIL-ACC-FLOOR splits into a `LegitimateBaseline` and a `ForbiddenMechanism`.
  GATE-B6-ACC-01 is noted as a robust-regret gate.
- **IR-24.** Dispatch stays ≤ L1. Release contracts were added for CAP-PLACE and CAP-MATLAB.

## 2. Cross-part requests

| # | to | request |
|---|---|---|
| X1 | Spine §S10 | The 850–899 row should read "P3B extensions: §21 (850–859, 880–899), §18–§20 (860–879)" (P3B SPINE-CONFLICT (3)). 106 is now used in 101–119 |
| X2 | Spine §S6.1 | Word quality posting per IR-14 ("one Exposure, recognized at the act, remeasured, settled at actual dates"), and replace "once before discharge" water with "per the order's AdjustmentProtocol" |
| X3 | P3C (ADR-MKT-01, INV-MKT-1) | Expose `Reservation` firmness {Quote, Forecast, SoftHold, Contractual} with conversion and expiry, and a `ReservationRef` that dispatch can consume. P3B's INV-RMX-6 / REF 866 assume one allocation is consumed at most once |
| X4 | P4 §27.9, §27.4, GATE-POST-01, INV-GYM-5 | Label the 444/686/882 optima (and any other optima from the old chain) *stylized*; GATE-QC-RECOMP-01 supplies the recompute. Change the cache key to the complete-law digest (EM-04), with `ObligationId` kept as a record id under `ExposureId`. Withdraw the variance-halving target in GATE-POST-01 and restate it as the pathwise identity plus an estimator fixture. INV-GYM-5 "recognized once" applies to `ExposureId` |
| X5 | P4 §27.5 K-4, §27.13, §27.10 | Replace "true weight" with measured gross ± U and a sealer audit (IR-16; P3B ADR-RMX-13). Register the PC id for FOIL-ACC-MAX's positive control. Choose dominated cells from GATE-QC-RECOMP-01 output |
| X6 | P5A KAT-12 / KAT-16 | Add the FX-MAT-CHLORIDE-01 values: Θ = 24, 8 and 3.218876 D₀·yr and C/C_s = 0.19890, 0.02607 and 0.00045 for m = 0, 0.5 and 1, plus the failing terminal shortcut 0.00407 (D₀ 10⁻¹² m²/s, 50 mm, ages 1→25 yr) |
| X7 | P2 §10 | Rename RL-TEN-STR's "28-day strength" lane to "specified-age strength lane" (age from the AcceptanceProtocol) |
| X8 | P2 §8.6 / NL-CON-11 | Cite REF 132 as AgeNotProtocolAge (was EarlyAgeAsTwentyEight) and REF 116 as ApplicableObligationSkipped |
| X9 | P2 §12 (D05) | The water conservation inequality should use the dosage vs phase split (P3B ADR-MAT-12, `WaterLedger` SignedMass) |
| X10 | P5B §34 (CAP-OBSERVE) | Accept P3B measurement candidates: scale calibration curve, moisture probe, gross-weight observation, maturity sensors |
| X11 | P3A §17 | Link LC3/SCM portfolio work (D22) to CAP-MATLAB's joint model (§20.8). No universal SCM score |
| X12 | Lead App D | D12 rounding (58,500 / 70,000; ceilings 7.72 / 10.63), EM-24 interval labels, D11 yield wording |
| X13 | P01 | Register CAP-PLACE and CAP-MATLAB pointing at P3B §19.9 and §20.8. The FX-FLAGSHIP-01 placement legs (heat, congestion) run on `PlacementEpisode` |
| X14 | P4 §28 (CAP-WORKBENCH); App G | Workbench placement replay (`fconc placement replay`). Glossary entries: AcceptanceProtocol, QualityCase, ExposureId, AdjustmentProtocol, PlacementEpisode, ReleaseRequirement, specified-age strength lane |
| X15 | P2 / P5A | Register collision unrelated to P3B: `FX-WIRE-INT-01` is defined in both P2 §8.3 and P5A §35.10 |

## 3. Recomputed numbers and commands

Script: `recompute.py` in the session scratchpad (`…/scratchpad/gpr_P3B/recompute.py`).

- Run with `python3 -I recompute.py`, using the stdlib only.
- χ² quantiles come by bisection on the regularized incomplete gamma (series plus continued fraction), and SciPy
  is used only as a cross-check.
- Each formula is shown so that every value can be re-derived without the script.

**EM-24** (n = 30, df 29, s = 512):

- χ²₀.₀₅ = 17.708366 and χ²₀.₉₅ = 42.556968. SciPy gives 17.70836618 and 42.55696780.
- The 90% CI for σ given s = 512 is s·√(df/χ²₀.₉₅) … s·√(df/χ²₀.₀₅) = 422.65–655.21 psi.
  - Margin max(1.34σ, 2.33σ − 500) = 566.35–1,026.64 psi.
  - Cement vs 692.96 at 8 psi/lb = −15.83 to +41.71 lb/yd³ (the old "−16 to +42").
- The sampling interval of s given σ = 512 is σ·√(χ²/df) = 400.09–620.24 psi.
  - Margin = 536.12–945.15 psi.
  - Cement = −19.60 to +31.52 lb/yd³.
- 2.3263/√3 = 1.3430899.
- Φ(−1.34) = 9.0123%.
- At s 512 the margin is 692.96 psi (the 2.33 branch), and Φ(−692.96/512) = 8.7958%.

**D11:**

- 39,500/(146·27) = 10.0202943 yd³.
- 39,500/(148·27) = 9.8848849 yd³.
- The difference is 0.1354094 yd³, and the shortage against 10.000 is 0.1151151 yd³.

**D12** W = 500[LN/(N−1) + 12N + 36], with the nearest 500 rounding ties up:

| axles, L | W raw | nearest 500 |
|---|---:|---:|
| 3 axles, 20 ft | 51,000.000 | 51,000 |
| 4 axles, 25 ft | 58,666.667 | 58,500 |
| 5 axles, 35 ft | 69,875.000 | 70,000 |
| 3 axles, 21 ft | 51,750.000 | tie (52,000 if ties go up) |

- 4-axle spacing sweep: 24 / 24.5 / 25 / 25.5 / 26 ft → 58,000 / 58,500 / 58,500 / 59,000 / 59,500.
- Ceilings (W − 28,000)/3,950: 5.8228, 7.7215 (7.7637 raw), 10.6329 (10.6013 raw), and 10.3797 at 69,000.
- Loads: 8.5 yd³ = 61,575 lb gross; 7 yd³ = 55,650 lb.

**D15** D(s) = D₀(s/1 yr)^−m, exposure from age 1 to 25 yr, 50 mm cover, D₀ = 10⁻¹² m²/s:

- Θ = 24.000000, 8.000000 and 3.218876 D₀·yr for m = 0, 0.5 and 1 (log limit).
- C/C_s = erfc(x/2√Θ) = 0.19890, 0.02607 and 0.00045.
- The terminal shortcut D(25)·24 yr = 4.8 D₀·yr gives 0.00407 and must fail.
- Constant D over 25 yr gives 0.20813 (the existing §18.7 value).
- Near m = 1: Θ(0.99) = 3.271242, Θ(0.999) = 3.224062, Θ(1.001) = 3.213701, continuous with the log limit.

**D16:**

- Explicit 1D stability needs r ≤ ½. On a uniform 2D grid it needs r_x + r_y ≤ ½.
- r_x = r_y = 0.4 sums to 0.8, so it is unstable and refuses 863.
- In general, Δt ≤ min_i ρc_pV_i/(Σ_j G_ij + G_ib).

**D01 trigger split** at the 692.96-psi floor, s 512, N 30:

- Windows = (N−2)·Φ(−m/(s·√(ρ + (1−ρ)/3))).
- Singles = N·Φ(−(m+500)/s).

| ICC | trend windows | single tests | total | window share |
|---|---:|---:|---:|---:|
| 0.0 | 0.2669 | 0.2971 | 0.5640 | 47.3% |
| 0.1 | 0.4530 | 0.2971 | 0.7501 | 60.4% |
| 0.2 | 0.6659 | 0.2971 | 0.9630 | 69.1% |
| 0.3 | 0.8938 | 0.2971 | 1.1909 | 75.1% |

The totals reproduce the existing 0.564 → 1.191 (2.11×). The old chain priced all of them as investigations.

**FX-QC-BRANCH-01/02:**

- 3,950 × 3 averages 3,950 < 4,000, which is a trend nonconformance. No test is below 3,500, so it is not an
  individual deficiency.
- 3,499 < 3,500 is an individual deficiency.

**IR-14 discount fixture** (cited, P4-owned):

- 200/1.1 = 181.8182.
- The old split, 100 + 100/1.1 = 190.9091.

**GATE-QC-RECOMP-01:**

- At M0 it reproduces the stylized table (693…1,418 psi; ≈ $64k break-even; $4.59M / $712k / $117k
  rationalization; 1,594 / 1,726 psi 1-psi-grid optima) under a `superseded_chain` flag. It then recomputes each
  number under the typed-trigger, one-exposure chain and records changed / survived / unsupported.
- These recomputations are a registered gate deliverable, not computed here. They need the elicited consequence
  families (OPEN-QUAL-1).
- The expected direction (lower optima) is labelled HYPOTHESIS in §20.3.

## Round 2

This round applies the lead rulings recorded as IR-26 and the requests that other parts addressed to P3B (full
wording in each `DISPOSITION_<PART>.md`). Afterwards P3B.md is 2,341 lines with no line over 118 columns.
`registers.py report` parses with 0 cross-part collisions; P3B has 266 ids and 0 internal duplicates.

| request | status | what changed (§ and IDs) |
|---|---|---|
| IR-26 L5: P3C §22.4 `Firmness`, `Reservation` and `ReservationRef` are canonical; a Quote never allocates; a fee is cash, never revenue (P3C 718); double allocation stays 866 | applied | §19.3 ADR-RMX-15 lists the five canonical variants and what dispatch does with each; P3B redefines none. The fee-as-cash rule (718) and 866 are stated. §19.12 `CapacityClaim` comments cite P3C §22.4. ADR-RMX-15 register row revised |
| IR-26 L6: P4 §27.13 is the foil register; FOIL-ACC-FLOOR splits; remove every "must not promote" | applied | Header SPINE-CONFLICT (2) now states the typed split. §20.3 foils: FOIL-ACC-FLOOR's documented-s policy is a `LegitimateBaseline` that may win (PC-GYM-5) and must lose FX-CTRL-FLOOR-DOM-01 20/20. Tampering and selective sampling are a `ForbiddenMechanism` (106, 117, 864). FOIL-ACC-MAX now cites PC-GYM-4 and FX-CTRL-MAX-DOM-01. No "must not promote" wording remains |
| P2 X1 (§20.6): split "confirm" into `AdoptForDecision` and `VerifyAgainstSource`; cite ADR-CLAIM-10 and INV-CLAIM-6; INV-CLAIM-2 origin wording at ≈537 | applied | §20.6 defines both acts. Verification mints an assessment claim (Measured for the text, Derived for a computed value, interpretation stays Elicited/Assertion) and goes `Stale` on a new digest. Adoption appends an `AuthorityRecord` only. A dependent act needs both, else 115 with `data.missing`. Also changed: §20.10 `SpecField{verification, adoption}`; 115 trigger and register row; ADR-QUAL-05 text and row; GATE-SPEC-01 (a blind adoption refuses 115; a new digest stales the verification); §20.12 verbs are `spec extract\|verify\|adopt\|compile`; the §20.13 envelope and next_actions; the 195 fix is `spec verify`. §18.16 now uses INV-CLAIM-2's origin wording |
| P2 X2: `WaterLedger` cites P2 ADR-UNIT-15 as type home; strength reads hydration and porosity histories | applied | ADR-MAT-12 heading and a §18.10 type comment cite ADR-UNIT-15 (dosage = Contract measurand; phase = World compartments; 405). The hydration and porosity clause was already present in ADR-MAT-12 and is now repeated at the type |
| P3A 8a: ADR-PRE-04 cites a C150 Type III `SpecClaim` (ADR-MILL-02; FX-CEM-TYPEIII-01) | applied | §21.3 ADR-PRE-04 and its register row |
| P3A 8b: refusal 190 adds the equal-mass SCM family substitution (ADR-SCM-04) | applied | §18.11: the 190 trigger adds the swap, with a note under the table (FX-SCM-EQMASS-01; fix `material evidence` on the supplied lot's `FamilyProfile`). The register row is revised. The phrase went to the trigger column because the fourth column holds the fix command |
| P3A 8c: §18 responses keyed by `ScmFamily`/`FamilyProfile`, no shared SCM score | applied | §18.5 has a new "SCM responses are keyed by family" bullet. The §18.9 `SCM reactivity` card is per-`ScmFamily` |
| P3A 8d: §20.8 CAP-MATLAB includes LC3 recipe experiments over FC-2's feasible set (ADR-MILL-04) | applied | §20.8 LC3 joint model has a new "LC3 recipe experiments" sub-bullet: clay activation, sulfate-optimum calorimetry and fineness, over FC-2's feasible recipes, mill state and costs. The card is keyed by `ScmFamily`/`BinderFamily` |
| P3C X6: cite canonical `Firmness`/`Reservation` in §19; FX-RMX-RESV-01…03 are the dispatch twins of FX-MKT-RESV-01/02 | applied | ADR-RMX-15 and `CapacityClaim` (as under L5). §19.5 names FX-RMX-RESV-01…03 as the dispatch-side twins of FX-MKT-RESV-01/02, running on the same `Reservation` records |
| P4: INV-RMX-2 uses measured gross ± U, and true weight is audited after close (IR-16; K-1, K-8) | applied | INV-RMX-2 already used measured gross ± U from round 1. The sealer's after-close audit of true weight is now added to the §19.13 text and the register row |
| P4: §20.3 posting text in exposure terms; cite FX-POST-IDENT-01, FX-DISC-01, FX-EXPO-CHAIN-01 | applied | §20.3 *Pathwise identity* is reworded as recognized + Σ remeasurements + residual = realized (FX-POST-IDENT-01), and a new *Discounting* line cites FX-DISC-01. *Fixtures* now cite P4's FX-EXPO-CHAIN-01, -CLAIM-01 and -PROJ-01. ADR-QUAL-11 says "exposure", and the §20.13 Sim row says "valuations". GATE-QC-EXPO-01 runs P4's fixtures on the quality families as the quality instance of GATE-POST-03 |
| (consequential) FX-QC-EXPO-01…03 duplicate P4's exposure fixtures | applied: 3 ids retired | FX-QC-EXPO-01, -02 and -03 are kept as register rows marked "retired (IR-14): duplicate …; see FX-EXPO-CHAIN-01 / -CLAIM-01 / -PROJ-01". No behaviour is lost |
| P4: FOIL-ACC-FLOOR "must not promote" → `LegitimateBaseline` | applied | See IR-26 L6 |
| P4: GATE-QC-RECOMP-01 also fixes the cell levels of PC-GYM-4/5 and FX-CTRL-*-DOM-01 | applied | §20.14 M1 pass rule: the recompute fixes the cell levels (C, bias, s, ICC, tail) of PC-GYM-4, PC-GYM-5, FX-CTRL-MAX-DOM-01 and FX-CTRL-FLOOR-DOM-01 and supplies them to P4 §27.10. Register row revised |
| P4: §20.8 `EvidencePurchase` is scored by K-9 and GATE-GYM-VOI-01 | applied | §20.8 *Scoring* sub-bullet: it is P5B's `EvidenceOption`; its value is the change in the objective; predicted VOI is registered first; realized VOI comes from a paired CRN replay; a restated observation scores zero |
| P5A 13: 458–459 taken by P5A §31.6; 460–469 stay P3B's; FX-MAT-CHLORIDE-01 runs as KAT-FSIM-20/21 and stays P3B's | applied | P3B used none of 458–469. The SPINE-CONFLICT (3) header records the reservation. §18.7 and GATE-MAT-BAL-01 name KAT-FSIM-20/21 as the oracle run of FX-MAT-CHLORIDE-01, which stays P3B's |
| P5B 3 (§19.8, D24): export the measurement-system record as the twin's observation-error model | applied | §19.8 has a new *Export to the twin* sub-bullet (P5B ADR-TWIN-03; CAP-OBSERVE) covering calibration function, time-valid envelope, drift, range, load-cell configuration and maintenance events, with shared error terms and no rewrite. A §19.12 comment notes `ScaleCalibration` is exported unchanged; the type already carried these fields |

Round 2 opens no new cross-part requests.
