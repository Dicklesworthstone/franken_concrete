## Appendix D. Math compendium

Each formula is quoted from the section that owns it. The lead re-ran every numeric example in this appendix on 2026-11-28, and every GPR-revised number on 2026-11-29, using `python3 -I`. Each matched to the printed precision. The revised numbers come from `planning/integrate/gpr/scripts/lead/app_d_check.py`, part of the review capsule (§36.5; GATE-CAPSULE-01). Every row of the GPR review's Part VII table appears here: D.1 (the two s intervals, 1.3430899), D.3 (ncMgO), D.4 (yields), D.7 (posting identity, discounting, CVaR), D.8 (scores, ER bounds), D.9 (identity formula) and D.11 (DOE cohorts). The section's labels govern; this appendix adds none.

### D.1 Acceptance statistics (§20)

- **The code f′cr floor** (E242; §20). For f′c ≤ 5,000 psi: f′cr = max(f′c + 1.34ks, f′c + 2.33ks − 500), where k is the sample-size modification factor. Above 5,000 psi: f′cr = max(f′c + 1.34ks, 0.90f′c + 2.33ks).
  - 1.34 is a rounded specification constant, not an identity: 2.3263/√3 = 1.3430899 (GPR EM-24).
  - At k = 1 and s = 512 psi, the margins are 686.08 and 692.96 psi. The 2.33 branch governs when 2.33s − 500 > 1.34s, which is s > 500/0.99 ≈ 505 psi at k = 1. On the Snell grid in §20, that means from s = 550 up.
- **Two different intervals at s = 512 psi, n = 30, i.i.d. normal** (GPR EM-24; §20). They answer different
  questions and are always labelled:
  - the 90% confidence interval for σ given observed s is 422.65–655.21 psi;
  - the central 90% sampling interval of s given true σ = 512 psi is 400.09–620.24 psi.
- **Probability of a test below f′c at the floor**, with σ = 512 psi:
  - at the governing 692.96-psi margin it is Φ(−692.96/512) = 8.7958%;
  - 9.0123% belongs to the 1.34s branch (686.08 psi).
- **Branch fixture FX-QC-BRANCH-01** (IR-18; ACI 318 criteria for f′c ≤ 5,000 psi as FACT[U]):
  - f′c = 4,000 psi with three consecutive tests at 3,950 psi: the average criterion fails and no individual test
    is below f′c − 500 = 3,500 psi. That is a `StrengthTrendNonconformance`, which obliges process correction,
    not cores.
  - A single test at 3,499 psi is an `IndividualTestDeficiency`, which obliges investigation.
- **Event counts at the floor.** Use B6's N = 30 convention (A-03). Clustered tests at the test ICC multiply the expected events at the floor by ≈ 2.11× at N = 30 (§18 truth-axis table).
- **Joint non-identification.** From realized acceptance outcomes alone, s, lab bias and the consequence cost cannot be identified jointly (C027 VERIFIED). The same outcomes do not identify the effect of a chosen mix target in the observational setting (C084 PARTIALLY_SUPPORTED). This is why the floor policy is a typed control: a documented-s floor is a `LegitimateBaseline`, and a tampered s record is forbidden (IR-17). Margin optima computed under the old linear consequence chain are stylized, and GATE-QC-RECOMP-01 recomputes them (IR-18).

### D.2 Multiplicity, power and design effects (§10, §27, §28)

- **α-spending** (ADR-GYM-08; C070). α_i = α/[i(i + 1)], so Σ_{i≤n} α_i = α(1 − 1/(n + 1)) < α for every n. At α = 0.05 the first two looks are 0.025 and 0.00833.
- **Finite exploit coverage** (§27). With 0 promotions in n independent planted campaigns, the one-sided 95% Clopper–Pearson upper bound on the miss rate is 1 − 0.05^(1/n): 13.91% at n = 20 and 4.95% at n = 59.
- **Effective sample size of a public lane** (ADR-FCST-04; C077):

  n_eff/yr = 12 · k/(1 + (k − 1)ρ_d) · (1 − φ)/(1 + φ) · m/(1 + (m − 1)r)

  - k districts;
  - ρ_d, the cross-sectional correlation of the loss differentials;
  - φ, their lag-1 autocorrelation;
  - m measurands with correlation r.

  It is a **planning approximation only** (IR-19; GPR EM-12).
  - Confirmatory inference uses HAC or block-bootstrap variance on the loss-differential vector, in the
    Diebold–Mariano and Giacomini–White forms.
  - The test's size and power are validated by null and alternative stress simulation (GATE-FCST-SIZE-01).
  - n_eff is never a test's sample unit.
- **Required resolutions** (§10.5): n_req = ((z₁₋α + z₀.₈)/δ)² at δ = 0.3σ.
  - α = 0.025 gives 87.2 → 88.
  - α_i = 0.00833 gives 116.3 → 117.
  - RL-CON-01's lower planning bound is 73 < 117, so the lane is planned `DescriptiveOnly{InsufficientEvidence}`. If no lane is SkillCandidate after the Month-18 re-estimation, or GATE-FCST-03 straddles its bound, the record is an `InsufficientEvidence` verdict and the lanes reach Month 24. KILL-FCST-1 fires only on §10.7's powered null, a model failure or an integrity breach (IR-28 G09).
- **The ≈ 2.1× anytime-valid factor** (C081) is a fixture result, for a two-sided normal-mixture e-process used
  one-sided at α = 0.05 with power 0.80: 321–322 resolutions against fixed-n 155 at δ = 0.2σ (2.07×), and 145
  against 69 at δ = 0.3σ (2.10×). At δ = 0.2σ (τ 0.15–0.20) its median stop is 1.18–1.26× and its mean stop
  1.38–1.44× of fixed n; at δ = 0.3σ (τ 0.20–0.30) they are 1.22–1.32× and 1.42–1.50× of 69 (IR-28 G09). It is
  not a theorem or a universal multiplier (GPR EM-26; IR-27 F02). The earlier "185 vs 88" appeared in no C081
  record and is withdrawn; `gpr/scripts/P2/nums.py` reproduces C081's boundary at its seeds. Fixed-n is the default, and another preregistered design is
  admitted only where it wins on expected time-to-decision at equal validity (GATE-FCST-SEQ-01).
- **Aliasing counterexample FX-ALIAS-01** (GPR EM-14; §27.7).
  - Setup: an L8 screen whose design rows satisfy C = AB, with gain G = 1 + 2A − 2BC.
  - On every design row BC = A, so G = 1 > 0. At the untested point (−1, +1, +1), G = −3.
  - An array certificate therefore covers its tested members only (`CertScope::TestedMembers`).
- **Real-dispatch pilot power** (§28; C082 VERIFIED).
  - A tenant needs 55, 120, 230, 448 and 667 days at ICC 0.02–0.3. Inputs: σ 24 min, δ 3 min, 300 loads/day, R² 0.3, compliance 0.8.
  - The corrected design needs 772 scheduled days at ICC 0.2.
  - Override dilution f scales n by 1/(1 − f)².
- **The best-powered real lane** (C083 VERIFIED). Strength forecasting gives 533 tests/site/yr, which is n_eff 381, 190, 80 and 21 across the ICC grid in §28.

### D.3 Kiln-feed chemistry and kiln balances (§13–§15)

- **Moduli** (FACT[U], R7:232).
  - LSF = 100·CaO/(2.8·SiO₂ + 1.18·Al₂O₃ + 0.65·Fe₂O₃).
  - SM = SiO₂/(Al₂O₃ + Fe₂O₃).
  - AM = Al₂O₃/Fe₂O₃.
  - Known answer: CaO 64.0, SiO₂ 21.0, Al₂O₃ 5.5 and Fe₂O₃ 3.0 give LSF 95.18, SM 2.471 and AM 1.833.
- **Calcination enthalpy** (E160). ΔH = −635.09 − 393.522 + 1,206.92 = 178.308 kJ/mol, ≈ 1.78 GJ/t of calcite.
  - On SRM 2686a it is 2.038 GJ/t clinker. That is the calcite-derived CaO contribution only, at 298.15 K. It is
    not total chemical, net-reaction or kiln duty, and is never reported as any of them (KAT-12; FCONC-REF-554;
    GPR D10). The other reactions are carried by §14's reaction-extent ledger (ADR-KILN-09).
- **Process CO₂** (GHGRP Subpart H Eq. H-3; E267; §14, §24; GPR D09). EF_cli = (CaO − ncCaO)·0.785 + (MgO −
  ncMgO)·1.092 t CO₂/t clinker.
  - Each nc term is the oxide still present as carbonate in clinker, plus oxide introduced in non-carbonate form
    (FACT[U], GPR D09).
  - This is a reporting route, not the physical species flow (§14 ADR-KILN-06). It is generated from the same
    formula-registry AST as §14.4 (GATE-KILN-SPECIES-01).
  - Leaving out 1 mass-% of ncMgO overstates the factor by 1.092 × 0.010 = 10.92 kg CO₂/t clinker.
  - KA-B6-CO2-01 (ncMgO = 0): 0.785 × (0.655 − 0.005) + 1.092 × 0.015 = 0.5266 t/t.
  - KA-B6-CO2-02: 0.785 × 0.650 + 1.092 × 0.020 = 0.5321 t/t.
- **Bogue** is a potential phase composition, never a measured one (FCONC-REF-544).
  - On SRM 2686a it gives C₃S 64.24 against a certified 63.35 ± 1.29.
- **Refractory age replacement** (KAT-KILN-01; §14).
  - Minimize the cost rate C(T) = [c_p·R(T) + c_f·(1 − R(T))] / ∫₀ᵀ R(t) dt, with R(t) = exp(−(t/η)^β).
  - With β 2.5, η 12 months, c_p $1.0M and c_f $5.0M: T* = 5.92 months at $0.28850M/month.

### D.4 Legal load (§19; R-11)

- **Federal bridge formula** (E278): W = 500[LN/(N − 1) + 12N + 36] lb, rounded to the nearest 500 lb (FACT[U],
  GPR D12). L is the outer-axle spacing in ft and N the number of axles.
  - 3 axles at 20 ft give 51,000 lb.
  - 4 axles at 25 ft give 58,666.7 lb before rounding and **58,500 lb** after.
  - 5 axles at 35 ft give 69,875 lb before rounding and **70,000 lb** after.
- **Worked case.** With tare 28,000 lb and 3,950 lb/yd³ (DESIGN inputs, KA-CON-28), 8.5 yd³ is 61,575 lb gross, above both 51,000 and 58,500.
  - The load ceilings are (58,500 − 28,000)/3,950 = 7.72 yd³ on four axles, not the unrounded 7.76, and
    (70,000 − 28,000)/3,950 = 10.63 yd³ on five.
  - A `LoadLimitRule` is per state × `AxleConfig`, and an unknown configuration is `Indeterminate`.
  - The gate reads measured gross weight with its uncertainty, never true weight (IR-16).
- **Yield** (§19; GPR D11). The same 39,500 lb batch gives:
  - 39,500/146/27 = 10.0202943 yd³ at 146 pcf;
  - 9.8848849 yd³ at 148 pcf.
  - The difference between those two yields, 0.1354094 yd³, is a different quantity from the 0.1151151 yd³
    shortage against a 10-yd³ ticket at 148 pcf.

### D.5 Delivered cost (§34; ADR-TWIN-04)

- **Delivered cost:** c_od = h_orig + Σ_m r_m·d_od,m + transload + h_dest.
  - h is handling at origin and destination.
  - r_m is the rate for mode m (truck, rail, barge, vessel).
  - d_od,m is the distance by mode.
- It is solved with `fconc-solve::netsimplex`. The Miller–Osborne $0.46/t-mile prior has an unknown dollar-year (OPEN-DATA-MO-USD) and carries a ±2× interval.

### D.6 Sampled book fidelity (§25)

- The probability that a sample of k episodes contains at least one defect is 1 − (1 − p)^k.
  - FC-1 uses k = 30: 0.785 at a 5% defect rate, 0.958 at 10%.
  - FC-4 uses k = 10 one-year windows.

### D.7 The economic contract (§27; IR-14)

- **Pathwise identity** (GPR EM-01). posted + Σ remeasurements + settled residual = realized.
  - With one posting m, m + (L − m) = L on every path, so posting cannot reduce the variance of a fully settled
    score. Estimators are compared by variance × compute against the same target (FX-POST-IDENT-01).
- **Discount invariance** (GPR EM-02; FX-DISC-01).
  - Case: $100 recognized now, then a $200 loss paid in one year, at 10%.
  - The old split d(0)·100 + d(1)·(200 − 100) gives $190.9091. Actual payment at the actual date gives
    200/1.1 = $181.8182.
  - The $9.0909 difference is an artifact, so the contract values cash at its actual dates.
- **Tail.** A 4% chance of a $20M loss has CVaR95 = 0.04 × 20/0.05 = $16M (the plan's illustration checked out).
  Tail metrics come from the realized loss distribution.

### D.8 Proper scores and finite-sample bounds (§10, §9.7, §34; IR-19, IR-20)

- **Clipping breaks propriety** (GPR EM-10; FX-SCORE-FLOOR-01).
  - Setup: truth p = 0.99 and a pointwise probability floor of 0.05.
  - Forecasting the truth scores 0.0399072. Forecasting certainty (q = 1) scores 0.0299573, so false certainty
    wins. The genuine log score is used, unclipped.
- **Entity-resolution bounds** (GPR EM-25; one-sided 95% Clopper–Pearson):
  - 0 errors in 200 give 1.4867%;
  - 1 error in 200 gives 2.3498%;
  - a 0.5% bound needs 598 zero-error cases (⌈ln 0.05 / ln 0.995⌉), under the stated binomial model on a
    representative population.

### D.9 Identity evidence (§9.6; IR-20)

- **The single model.** confidence = 1 − Π(1 − w_i s_i e^{−age_i/τ_i}). It is a heuristic until it is calibrated on
  held-out adjudicated pairs (GATE-ID-CAL-01). Copies within one provenance cluster count once.
- **Contradictions do not decay** (IR-27 F18). c_against holds until a human disposition supersedes it, and
  `Conflicted` (c_against ≥ 0.40) stays set until a reviewer records one. FX-ID-CONF-06: the 0.42 contradiction aged
  10 years with no disposition stays `Conflicted`, at score 0.5413.
- **The deleted formula.** The §34 duplicate, with wrong parentheses, rose with stale evidence and appeared from no
  evidence. At initial 0.78 and age = τ it gave 0.9190665. With no evidence at age = τ it gave 0.6321206.
  FX-TWIN-CONF-01 keeps both values as must-fail cases.

### D.10 Diffusion and stability (§18; GPR D15, D16)

- **Chloride ingress with aging** (FX-MAT-CHLORIDE-01; KAT-FSIM-20/21).
  - Inputs: D(t) = D₀(t_ref/t)^m with D₀ = 10⁻¹² m²/s, t_ref = 1 yr, ages 1 → 25 yr, cover 50 mm.
  - Θ = ∫D dt is 24, 8 and 3.218876 D₀·yr for m = 0, 0.5 and 1.
  - C/C_s = erfc(x/(2√Θ)) is 0.19890, 0.02607 and 0.00045 respectively.
  - The terminal-D shortcut uses Θ = D(25 yr) × 24 yr = 4.8 D₀·yr and gives 0.00407. It must fail: the correct
    value at m = 0.5 is 8 D₀·yr.
- **Explicit 2D heat or diffusion stability.** It needs r_x + r_y ≤ ½. Each axis at r = 0.4 passes alone, but 0.4 +
  0.4 = 0.8 fails, and refusal 863 fires.

### D.11 Cohort arithmetic (§24; GPR R13)

- **DOE awarded share.** The five-project awarded cohort gives $1,275.9M / $1,337.6M = 95.3873%. The six-project
  selected-plus-awarded cohort (adding the $215.6M project) gives $1,275.9M / $1,553.2M = 82.1465%.
- A share is always printed with its cohort.
