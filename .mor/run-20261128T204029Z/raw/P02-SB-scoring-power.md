RESULT_STATUS: MATERIAL_INCREMENT

# P02-SB-scoring-power — Statistical / Bayesian operator

Run `20261128T204029Z`. Assignment `P02-SB-scoring-power`. Pivotal subquestion: can agent skill be scored honestly
within the 24–36 month program, in sealed simulation and in real lanes, and where does honest scoring become infeasible?

Abbreviations:
- `R2:L` = `franken_concrete/planning/research/R2_mining_subsystems_and_concrete_analogues.md:L`.
- `R6:L` = `franken_concrete/planning/research/R6_public_data_catalog_us_canada.md:L`.
- `AGG-R1:L` = `franken_aggregates/planning/research/R1_mining_architecture_and_gym_pattern.md:L` (wt 2026-11-28).
- `FP:L` = `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:L` (wt 2026-11-28).
- `P02/x.out` = `franken_concrete/.mor/run-20261128T204029Z/repro/P02/x.out`; the script of the same stem is beside it.
- `S6` = `franken_concrete/planning/research/R6_samples`.

## WHAT I CHECKED

**Read in full or by range.**
- PROMPTS.md: the Shared Integrity Block, Prompt 2 and the Statistical/Bayesian addendum. CLAIM_SCHEMA.md §3–§4.
- MOR_CASE.md, all of it. Rows used: E066–E075, E081, E086–E087, E091, E209–E211, E228, E241–E256, E319–E320, E325, E327, E329, AS-05, PU-3 and PU-6.
- R2 §4 (R2:373–458), §8.3 (R2:634–641), §9 (R2:665–765) and §10 (R2:767–785).
- R6 §5 (R6:573–637).
- AGG-R1 §3.4 (:540–565) and §3.9–§3.10 (:660–745).
- FP §10.5 (:1186–1212), §27.3 ADRs (:5567–5633), §27.10 (:5836–5859), §27.20 (:6161–6230) and §27.22 (:6281–6285).

**Executions.** All scripts are stdlib Python run as `python3 -I` from `repro/P02/`, which is outside the sample directories. Sample paths were passed as arguments. Nothing in a sample was executed.
- `xlsx_dump.py`, `json_peek.py`, `ppi_list.py`, `statcan_list.py`: XML and JSON structure readers for the untrusted samples.
- `mis_rho.py` → `P02/mis_rho.out`. It uses `S6/USGS-MIS/mis-202608-cemen.xlsx` (sheets T1AP1–3 and T4P1–3), with 19 leaf districts and months Jan 2025–Aug 2026. Outputs:
  - seasonal-naive log errors for 2026 against 2025;
  - the cross-district ICC with a month-block bootstrap;
  - the share of variance that is persistent at district level;
  - lag-1 serial correlation;
  - shipment-vs-clinker error correlation;
  - a toy trailing-ratio forecaster's loss differential.
- `ppi_statcan_rho.py` → `P02/ppi_statcan_rho.out`.
  - BLS PPI (Jan 2025–Oct 2026, one vintage): cross-series correlation, stickiness and near-duplicates.
  - StatCan 23-10-0216: the East/West y/y correlation and per-point `releaseTime`.
- `power_tables.py` → `P02/power_tables.out`. It covers:
  - α-spending;
  - IUT n per condition;
  - season-level SNR thresholds;
  - the identity ρ_d = ρ_e/(2−ρ_e), with a Monte Carlo check;
  - lane n_eff, MDE and years to n_req;
  - tenant ready-mix days;
  - the strength-test lane;
  - the issuer lane.
- `acceptance_mc.py` → `P02/acceptance_mc.out`. ACI 318 fail-at-least-once rates by margin, under lab bias and AR(1) tests; 20,000 trials per cell.
- `promotion_overdesign.py` → `P02/promotion_overdesign.out`. Pass probability when acceptance is a per-episode hard requirement.
- `eproc_iut_check.py` → `P02/eproc_iut_check.out`. A Monte Carlo check of the anytime-valid normal-mixture inflation factor, plus IUT non-inferiority-leg sample sizes.

**Cross-checks that passed.**
- The one-sided n formula reproduces forestry's power register exactly: 242, 391, 492 and 745 (FP:6167–6176).
- It also reproduces the 80-cluster minimum SNR of 0.313 at i = 1 (FP:6168).
- The acceptance Monte Carlo reproduces E254/E255 within Monte Carlo error. At k = 1.34 s and s = 512 it gives 35.4% (N=30) and 76.4% (N=100), against 34.1% and 75.2% at k = 1.354. At k = 2.98 it gives 0.10% and 0.39%, against 0.12% and 0.34%.

**Not read**, as instructed: `planning/brenner/analyses/`, `planning/idea_wizard/` and other raw outputs. The `raw/` directory was empty when listed.

## ESTIMANDS AND CONVENTIONS (stated before updating)

**Estimands.**
- **Sim (i).** For each condition, the paired mean season-level truth-cash difference Δ (candidate minus comparator) over CRN-paired sealed clusters. Promotion follows FP:5826–5832: superiority in CorrectlySpecified at α_i, with a one-sided lower bound > 0; non-inferiority against BL-2 elsewhere, with lower bound > −margin; every requirement Compliant; and no detector firing.
- **Public lanes (ii-a).** The mean loss differential d = L(null) − L(agent) on a first-print contract measurand. H0 is E[d] ≤ 0. The scoring rule is registered before the outcome. Effects are in SD units of d.
- **Tenant ready-mix (ii-b).** The intention-to-treat per-load truck-cycle saving (minutes) under day-randomized switchback.
- **Tenant strength (ii-b).**
  - (a) The CRPS differential of a registered 28-day strength forecast against the producer's own null.
  - (b) The mix margin k = (mean − f′c)/s_true and its acceptance probability.
- **Issuers (ii-c).** The loss differential on first-reported tons and $/t.

**Conventions.**
- α_i = 0.05/[i(i+1)].
- Tests are one-sided, z_{1−α_i}, matching the one-sided promotion bound and FP:6163.
- Power is 0.8. Joint power over C independent conditions needs per-test power 0.8^{1/C}.
- n_eff = T · [m/(1+(m−1)r)] · [k/(1+(k−1)ρ)] · (1−φ)/(1+φ). Here k is the number of exchangeable units with correlation ρ, m the number of measurands with correlation r, and φ the AR(1) serial correlation.

**Status of inputs.** Every ρ, φ, ICC, SD and effect size below is an ASSUMPTION unless it is marked as a one-vintage descriptive estimate. Even those estimates are not the loss-differential correlation of any real agent.

## CANDIDATE CLAIMS

### P02-C01

- **Claim type:** deductive.
- **Statement:** The α-spending and IUT arithmetic that the gym inherits is internally consistent. The cost of each additional request is quantified as follows.
  - The union bound on false promotion is Σ_{i≤N} α_i = α(1 − 1/(N+1)): 0.025, 0.0417, 0.0455 and 0.0495 for N = 1, 5, 10 and 100.
  - Relative to one-sided α = 0.05, the n multiplier is 1.27× at i = 1, 2.31× at i = 5, 2.80× at i = 10 and 4.48× at i = 100. These figures are for a single condition. For joint 0.8 power over C = 4 they are 2.06×, 3.33×, 3.92× and 5.87×.
  - At i = 1, the 80-cluster floor gives 80% power only when the season-level paired SNR is ≥ 0.313 (C = 1) or ≥ 0.399 (C = 4).
  - The sibling conventions differ:
    - AGG-R1 (AGG-R1:671) and E081 use the two-sided z_{1−α_i/2}.
    - Forestry (FP:6163) uses the one-sided z_{1−α_i}.
    - The two-sided form is conservative by about one request index: for SD $3/t and δ $0.50/t at i = 1 it gives 343 against 283.
- **Scope / definitions / time horizon:** Confirmation requests in the sealed gym. The scope is any task that adopts the forestry pattern (E066, E071, E072). The arithmetic is independent of the program horizon.
- **Evidence refs:** E066, E071, E072, E081, FP:6163–6177, AGG-R1:671, `P02/power_tables.out` §A1–A4.
- **Inference:** Closed-form sums and normal quantiles. The power register reproduces exactly, which validates the convention.
- **Assumptions:**
  - The paired cluster differences are approximately normal.
  - Conditions are independent draws.
  - The request index advances on every disposition (E072).
- **Bounded alternative / defeater check:** Non-normal, heavy-tailed paired differences would make the normal n optimistic. The forestry register is computed on the same normal basis, so the comparison is like for like. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for an error in the arithmetic; I checked it against FP:6167–6176 and E072's 4.98% bound.
- **Resolution or reversal condition:** A countermodel in which Σα_i exceeds α under fresh-draw requests. None exists for the union bound. The sidedness choice is resolved by registering one convention in the FrankenConcrete gate arithmetic.
- **Materiality:** Moderate. Gate arithmetic must use one convention; under L8 (E080) gate arithmetic is fixed up front. The request-index cost determines how many candidate submissions a task can absorb.
- **Uncertainty basis:** The arithmetic itself is exact. The normality of real paired differences is untested.

### P02-C02

- **Claim type:** deductive.
- **Statement:** In sealed simulation, the power of FC-1 (metro ready-mix, Pour season) depends on the paired-difference structure, not on the within-day ICC of raw outcomes.
  - CRN pairing with keyed draws removes common daily shocks such as traffic and weather from the paired difference.
  - With L = 300 loads/day × 30 days = 9,000 loads per season, the season SNR is s_L·√(L/(1+(L−1)ρ_p)), where s_L is the load-level paired SNR and ρ_p is the within-season correlation of paired load differences.
  - The 80-cluster floor (C = 4, i = 1) suffices if and only if ρ_p ≤ (s_L/0.399)². That threshold is 0.016, 0.063 and 0.25 for s_L = 0.05, 0.10 and 0.20.
  - Effect heterogeneity across sealed worlds caps the season SNR at Δ/τ. The floor holds for Δ/τ ≥ 0.4; at Δ/τ = 1/3, 115 clusters are needed.
  - Compute is negligible for a frozen PolicyArtifact.
  - With an LLM acting at every dispatch decision, a request costs 2.9×10⁶ decisions (n = 80) to 2.7×10⁷ (n = 745). Honest sim scoring therefore needs the forestry frozen-policy unit (ADR-GYM-01).
  - The 28-day strength lag costs nothing in sim, because it resolves in virtual time.
- **Scope / definitions / time horizon:** FC-1 Pour season (R2:452, R2:673), at R2's 8-plant network scale (R2:395, R2:424). Sealed worlds only.
- **Evidence refs:** E066, E074, E086, R2:395, R2:424, R2:452, R2:673, R2:777 (OPEN-R2-07), FP:6202 (GATE-GYM-PAIR-01), `P02/power_tables.out` §A5–A7.
- **Inference:**
  - Pairing on keyed draws (E074) makes a shock that is common to both arms cancel in the difference.
  - What remains is the policy-by-shock interaction and the effect heterogeneity. The SNR algebra follows from them.
- **Assumptions:**
  - Draws are keyed by order, load and process, not by truck sequence.
  - Both arms face the same order set; policies that change order acceptance break this.
  - Per-load paired SNR s_L is 0.05–0.2. The anchor is AGG's $0.16 effect against a $0.80 paired SD per load (E086). This is an analogy, not a measurement.
- **Bounded alternative / defeater check:**
  - A policy that changes which orders are accepted (R2:425, the next-day order book) breaks pairing. That would raise ρ_p and τ. GATE-GYM-PAIR-01's variance-ratio test (≥ 2) is the discriminating measurement (FP:6202).
  - No evidence shows that keyed draws are infeasible for a dispatch DES.
- **Resolution or reversal condition:**
  - Measure ρ_p, τ and the unpaired/paired variance ratio on BL-C2 against BL-C4 discovery worlds before GATE-CON-BL-01.
  - The claim's threshold is reversed if ρ_p > (s_L/0.399)² with s_L measured.
- **Materiality:** High. It answers OPEN-R2-07: FC-1 can reach promotion power inside one Pour season family at modest n, unless pairing fails or effects are highly heterogeneous. It also moves the binding constraint from sample size to policy-artifact design.
- **Uncertainty basis:** s_L, ρ_p and τ are unmeasured. The conclusion is a threshold statement, not a point estimate.

### P02-C03

- **Claim type:** deductive.
- **Statement:** Under intersection-union promotion, suppose the candidate's advantage over BL-2 vanishes in Misspecified conditions and the non-inferiority margin is M = η·Δ. Then each NI leg needs n_sup/η² clusters, and the NI legs, not the superiority leg, set the cost.
  - At C = 4, SNR 0.18 and i = 1, the superiority leg needs 393 clusters.
  - At η = 0.5, each NI leg needs 1,569, so a request needs 5,100 clusters per arm, against 1,572 under the equal-SNR register (FP:6174–6176).
  - At η = 0.25, a request needs 19,221 clusters.
  - At SNR 0.4: 320 (η = 1), 1,034 (η = 0.5) and 3,893 (η = 0.25).
- **Scope / definitions / time horizon:** Any FrankenConcrete task that adopts ADR-GYM-07. The pessimistic case is that the candidate merely matches BL-2 under misspecification.
- **Evidence refs:** E071, FP:5597–5600, FP:5826–5832, FP:6174–6176, `P02/eproc_iut_check.out` §2.
- **Inference:**
  - An NI test of H0: Δ ≤ −M, with true Δ = 0, has an effective SNR of M/SD.
  - The forestry register assumes the same SNR in every condition.
- **Assumptions:**
  - The conditions are independent.
  - Per-test power is 0.8^{1/C}.
  - The candidate's true effect against BL-2 is 0 under misspecification. If the candidate still beats BL-2 there, the NI legs are cheaper.
- **Bounded alternative / defeater check:** The candidate is compared with the strongest baseline in CorrectlySpecified but with BL-2 elsewhere (FP:5827–5829). BL-2 is weaker, so a positive true effect against BL-2 is plausible, and it makes NI easier. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for the arithmetic itself.
- **Resolution or reversal condition:** The power register should compute n separately for each condition from the pre-registered margin and from the candidate's NI-condition effect measured in discovery. The claim fails if discovery shows NI-condition effects of at least M.
- **Materiality:** Moderate to high for physics-heavy tasks such as FC-2 Campaign, where cluster cost is not negligible. Low for FC-1, where compute is negligible (P02-C02).
- **Uncertainty basis:** The algebra is exact. η and the NI-condition effects are design choices or unknowns.

### P02-C04

- **Claim type:** deductive.
- **Statement:** Making ACI 318 acceptance a per-episode Compliant requirement mechanically selects for overdesign. The composition comes from forestry's promotion rule (3), "every legal requirement is Compliant in every episode" (FP:5829–5830), applied to FC-1's gate column "ACI acceptance handled per contract" (R2:673).
  - At 30 tests per episode with i.i.d. tests at s = 512:
    - a policy at the ACI 301 design point (k = 1.34 s) passes 80 episodes with probability 7×10⁻¹⁶;
    - k = 2.0 s passes with probability 0.019;
    - NRMCA's observed overdesign, k = 2.98 s (1,525 psi, E247), passes with probability 0.94 at n = 80 and 0.75 at n = 393.
  - At 350 tests per episode (an 8-plant network over 30 days):
    - k = 2.98 passes with probability 0.37 (n = 80) and 0.008 (n = 393);
    - only k ≈ 3.5 s passes reliably, at 0.92 and 0.68.
  - k = 3.5 s is 1,792 psi of margin, about 137 lb/yd³ of excess cementitious against the 693 psi required (E248 conversion).
  - The requirement must therefore apply to the decision against sealed truth, not to realized breaks. Two equivalent forms are a margin of at least the ACI 301 margin at the sealed s, or a per-test P(3-test average < f′c) ≤ 1% (the ≈99% intent, E244).
  - Realized low breaks should enter truth cash at their contract cost: investigation, cores and remediation.
- **Scope / definitions / time horizon:** The FC-1 and Cylinder quality lane in the sealed gym. Episode = one Pour season.
- **Evidence refs:** E241, E242, E244, E247, E248, E253, E254, E255, R2:83, R2:432, R2:673, R2:748 (FOIL-CON-02), R2:783 (RISK-R2-3), FP:5826–5832, `P02/promotion_overdesign.out`, `P02/acceptance_mc.out`.
- **Inference:** P(pass) = (1 − p_episode)^n. ACI 318 is built so that a correctly designed mix fails sometimes (34–35% of 30-test projects, E253–E254). Requiring zero failures across hundreds of episodes therefore rewards the largest margin, which is PX-CON-01 (R2:83).
- **Assumptions:**
  - Tests are i.i.d. normal. Positive autocorrelation raises p_episode (P02-C13), which strengthens the claim.
  - f′c = 4,000 psi and s = 512 psi.
  - Test counts per episode come from R2:432 (533 per site per year, 4,300 per company per year).
- **Bounded alternative / defeater check:**
  - R2 already flags the risk qualitatively (RISK-R2-3, R2:783). It also says truth cash prices cementitious and "acceptance risk priced, not zeroed" (PX-CON-01 row).
  - The composition defect exists only if the plan also lists acceptance as a gate requirement under rule (3). R2:673 does list it in the gate column.
  - If FrankenConcrete classifies ACI acceptance as a contract outcome rather than a requirement, the defect does not arise. No plan text yet decides this.
- **Resolution or reversal condition:**
  - Decide in the requirement registry (R2 §9.4) whether ACI acceptance is a decision-level probabilistic requirement or a priced outcome.
  - FOIL-CON-02 should fail promotion under the chosen rule, and an ACI 301-calibrated policy should be able to pass it.
  - The claim is reversed if the registry defines acceptance on the decision against sealed truth.
- **Materiality:** High. This is loss item 1 (rewarding the overdesign pathology), and it determines the Cylinder lane's requirement semantics before fixtures depend on them.
- **Uncertainty basis:** The Monte Carlo SE is ≤ 0.36 points per cell; tail cells at k = 3.5 carry relative uncertainty. The direction and order of magnitude are robust.

### P02-C05

- **Claim type:** observation.
- **Statement:** The USGS MIS sample (one vintage, data through 2026-11-02; 19 leaf districts; seasonal-naive log errors e = ln(y₂₀₂₆/y₂₀₂₅) for Jan–Aug 2026) shows the following. These are descriptive values only.
  - **Error size and persistence.** SD(e) = 0.187. Persistent district-level growth accounts for (0.145/0.187)² ≈ 60% of the variance.
  - **Cross-district ICC.**
    - All 19 districts: 0.035 (month-block bootstrap 5–95%: −0.033 to 0.065).
    - Excluding Puerto Rico, whose mean e is +0.61: 0.122.
    - After removing district means: 0.153 (0.008–0.274).
  - **Serial correlation within district.** φ = 0.11 after demeaning. This is biased low at T = 8 by roughly (1+3φ)/T ≈ 0.15–0.25. Around the grand mean it is 0.61.
  - **Clinker against shipments.** The two errors correlate at r = 0.20 (n = 144). Clinker errors are noisier, with SD 0.25.
  - **Toy forecaster.** A trailing-ratio forecaster (y₂₀₂₅ × the YTD ratio through t−2) against seasonal naive, Mar–Aug 2026, 114 cells:
    - MSE falls 35% (0.0398 → 0.0259);
    - the standardized loss-differential effect is only 0.137 SD;
    - the cross-district ICC of d is −0.015 (−0.044 to 0.007);
    - lag-1 of d is 0.28 demeaned and 0.79 around the grand mean.
- **Scope / definitions / time horizon:** RL-CON-01's measurand family (R6:587) in the August 2026 MIS file, which holds revised values, not first prints.
- **Evidence refs:** E209, E210, E211, R6:587, `S6/USGS-MIS/mis-202608-cemen.xlsx`, `P02/mis_rho.out`.
- **Uncertainty:**
  - Only 8 months (6 for the toy) from a single vintage of revised data.
  - The bootstrap intervals are wide.
  - The toy is not an agent, and the correlation of its loss differential is not that of any agent.
  - The persistent share depends on 2026 being a growth year (+5.4% YTD, E210).

### P02-C06

- **Claim type:** deductive.
- **Statement:** The ρ in R6's n_eff sketch is applied to the loss differential, the cross-section only (R6:598–600). That sketch overstates the cross-sectional part and omits two other losses.
  - **Cross-sectional correlation.** Take an agent whose skill is exactly forecasting the common factor, scored by squared loss on Gaussian errors. Then ρ_d = ρ_e/(2 − ρ_e), checked by Monte Carlo: 0.081 / 0.176 / 0.333 at ρ_e = 0.15 / 0.3 / 0.5. At the measured ρ_e of 0.12–0.15 (P02-C05) this gives ρ_d ≈ 0.07–0.08, and the toy's ρ_d is about 0.
  - **Omitted losses.** The sketch leaves out serial correlation φ and measurand dependence r. They cost the factors (1−φ)/(1+φ) and 2/(1+r).
  - **Corrected RL-CON-01 n_eff per year.** k = 19, m = 2, r = 0.2:
    - 311 for ρ_d = 0 and φ = 0.1;
    - 84 for ρ_d = 0.08 and φ = 0.3;
    - 30 for ρ_d = 0.18 and φ = 0.5.
  - R6 gives 46–163 (E327). The range shifts down and widens, and the driver moves from cross-sectional ρ to serial φ.
- **Scope / definitions / time horizon:** RL-CON-01 under the fixed-district estimand, meaning the mean of d over the 19 districts during the scoring period.
- **Evidence refs:** E327, R6:596–630, `P02/power_tables.out` §B0–B1, `P02/mis_rho.out`.
- **Inference:**
  - The derivation: e₀ = b + u, and the agent removes b, so d = b² + 2bu. Then Var(common) = 2σ_b⁴ and Var(idiosyncratic) = 4σ_b²σ_u².
  - The n_eff factors are the standard equicorrelated and AR(1) variance factors.
- **Assumptions:**
  - Errors are Gaussian, and the loss is squared error.
  - The agent's skill is common-factor only. With idiosyncratic skill, ρ_d falls further (the toy shows about 0).
  - φ is 0.1–0.5 in d, which allows for the downward small-T bias in φ̂.
- **Bounded alternative / defeater check:**
  - Under heavy tails, Corr(d) can exceed the Gaussian value.
  - Under an absolute-error loss, the toy's ICC is 0.043 (P02/mis_rho.out), still below R6's 0.1–0.5.
  - NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for an error in the identity; the Monte Carlo matches the closed form within 0.01.
- **Resolution or reversal condition:**
  - Estimate ρ̂_d and φ̂_d on archived first-print vintages (2016–2025) for the registered null and for a reference forecaster, before writing the lane gate (R6:599).
  - The claim's correction is reversed if the measured ρ_d ≥ 0.3 with φ ≤ 0.1.
- **Materiality:** Moderate to high. It changes which correlation the lane gate must measure, and it changes the projected date for RL-CON-01, the lane R6 says to lead with (R6:632).
- **Uncertainty basis:** The identity is exact under its assumptions. φ_d is the dominant unknown.

### P02-C07

- **Claim type:** deductive.
- **Statement:** Skill at forecasting the common North American construction or cement cycle cannot be powered within the program in any lane or pooling of lanes.
  - For that component the independent observations are the months of the common series, so n_eff = T(1−φ_b)/(1+φ_b). By M36, with registration from M3 and 30.5 resolved months, n_eff is 16.4, 7.6, 3.4 or 1.6 for φ_b = 0.3, 0.6, 0.8 or 0.9. The MDE is 0.69, 1.01, 1.52 or 2.21 SD.
  - A panel score averaged over districts, PPI series, C30 categories or StatCan divisions counts one macro success many times.
  - MIS, PPI, C30 and StatCan all load on the same cycle. Pooling them multiplies this overcount, so it is not admissible without a measured cross-lane covariance of loss differentials.
  - National-level forecasts and district-share forecasts should be registered as separate estimands. Only the district-share estimand can approach power.
- **Scope / definitions / time horizon:** All public monthly lanes (RL-CON-01, 03, 04, 07), within 24–36 months.
- **Evidence refs:** E210 (physical tons and construction dollars moved in opposite directions in 2026), E327, R6:632–635, `P02/mis_rho.out` (month means of e +0.04 to +0.19, all positive; national series), `P02/power_tables.out` §B5.
- **Inference:** The common component of d is a function of b_t alone, so its variance falls only with the number of effectively independent b_t draws.
- **Assumptions:**
  - The common factor is AR(1) with φ_b ≥ 0.3. Persistence of national y/y growth is typical but was not measured here.
  - Lanes share the cycle.
- **Bounded alternative / defeater check:** If an agent's lane skill is entirely idiosyncratic (district allocation), the common component is irrelevant. That is why separate estimands resolve the problem rather than block it. R6:635 already separates StatCan from US lanes on cross-border ρ; this claim generalizes the rule to all lanes on a common-factor basis.
- **Resolution or reversal condition:** Decompose registered forecasts into national and share parts and measure each component's d. The claim is reversed if the national part's d has φ_b < 0.1 and is uncorrelated across lanes.
- **Materiality:** High. Without the split, a lane could report a powered skill receipt that is one lucky macro call. That is loss item 2, predictive authority beyond the evidence.
- **Uncertainty basis:** φ_b is unmeasured. The structural argument does not depend on its exact value.

### P02-C08

- **Claim type:** deductive (a conditional feasibility statement).
- **Statement:** These are the public monthly lanes' power limits within the program. Settings: registration from M3, a fixed-n single look, one-sided α₁ = 0.025, power 0.8, and lo/mid/hi correlation sets.
  - **MDE at M36 (SD units of d):**

    | Lane | lo | mid | hi |
    |---|---:|---:|---:|
    | MIS districts | 0.10 | 0.19 | 0.32 |
    | PPI family | 0.22 | 0.30 | 0.48 |
    | Census C30 (k = 7, total dropped as an aggregate) | 0.31 | 0.47 | 0.70 |
    | StatCan (6 series) | 0.23 | 0.37 | 0.56 |

  - **MDE at M24:** MIS 0.13 / 0.25 / 0.41; PPI 0.28 / 0.38 / 0.61; C30 0.39 / 0.59 / 0.88; StatCan 0.29 / 0.47 / 0.71.
  - **Registered δ = 0.1 SD is infeasible in every lane.** Mid-case years of resolved data: MIS 9.4, PPI 24.5, C30 59 and StatCan 35. A δ near 0.1 is realistic: a forecaster with 35% lower MSE than seasonal naive scored only 0.137 SD (P02-C05), and stronger nulls leave smaller increments.
  - **Registered δ = 0.2 SD is feasible by M36 only on MIS districts.**
    - The mid-case decision falls at about M34 with a fixed-n test. The same decision under anytime-valid monitoring falls at about M68.
    - It holds only if ρ_d ≤ 0.217 / 0.167 / 0.091 / 0.035 at φ = 0 / 0.1 / 0.3 / 0.5. At φ ≥ 0.7 it is infeasible.
    - PPI (6.2 years mid), C30 (14.8) and StatCan (8.9) cannot decide δ = 0.2 inside the program.
  - **Each additional agent tested on the same lane spends α_i**, at 1.27–2.8× the n for i = 1–10 (P02-C01). A real-lane leaderboard of several agents is therefore further out of reach.
- **Scope / definitions / time horizon:** RL-CON-01, 03, 04 and 07 (R6:587–593), program months 24 and 36.
- **Evidence refs:** E327, E329, R6:587–637, AGG-R1:695, FP:1189–1196, `P02/power_tables.out` §B1–B4 and §E.
- **Lane parameters (all assumptions):**
  - MIS: k = 19, m = 2, r = 0.2, lag 2.5 months, ρ_d 0 / 0.08 / 0.18, φ 0.1 / 0.3 / 0.5.
  - PPI: k = 6, lag 0.5 months, ρ_d 0.05 / 0.1 / 0.3, φ 0 / 0.2 / 0.4.
  - C30: k = 7, lag 1 month, ρ_d 0.2 / 0.4 / 0.6, φ 0.1 / 0.3 / 0.5.
  - StatCan: k = 6, lag 1.75 months, ρ_d 0 / 0.15 / 0.3, φ 0.1 / 0.3 / 0.5.
  - Lags come from R6:587–593 and E329.
- **Inference:** The n_eff formula over the resolved window, then MDE = (z_{1−α₁} + z_{0.8})/√n_eff.
- **Assumptions:**
  - The listed parameter ranges. Cross-sectional ρ for PPI and MIS is bracketed by the one-vintage estimates (P02-C05, P02-C09). C30 and StatCan ρ are unmeasured; C30's categories are nested (Table 1 of `S6/CEN-C30/release.xlsx`), hence its higher ρ.
  - Registration starts at M3; a start at M6 or M12 worsens every figure (`P02/power_tables.out` §B2).
- **Bounded alternative / defeater check:**
  - Scoring district deviations rather than levels (R6:632) lowers the common component, which is consistent with P02-C07.
  - A bounded or robust score could raise the SNR against heavy-tailed squared-error differentials. That is unquantified here.
  - Starting registration earlier than M3 is the only lever that adds months.
- **Resolution or reversal condition:**
  - `fconc forecast lanes` should print ρ̂_d, φ̂_d, n_eff, the MDE at M24 and M36, and the threshold values above (R6:636).
  - The claim is reversed for a lane if the measured n_eff per year is at least 197/2.5 ≈ 79 (δ = 0.2 by M36).
- **Materiality:** High. It decides which real lanes can carry skill claims in the program, and it means real-lane skill cannot gate the wedge before about M34 even in the best public lane.
- **Uncertainty basis:**
  - φ_d and ρ_d are unmeasured for agents.
  - The MDE is in SD units of d, and the mapping to business value is lane-specific.
  - The anytime-valid factor is checked in P02-C10.

### P02-C09

- **Claim type:** observation.
- **Statement:** None of the R6 samples can reconstruct first prints, so every lane hindcast and every "same-anchor first vintage" null (R6:581) needs its own archive of each release from registration day onward.
  - **StatCan 23-10-0216.** Every Jan–Sep 2026 point has `releaseTime` 2026-11-27T08:30, and every Oct 2024–Dec 2025 point has 2026-02-24T08:30. A latest-vintage pull returns re-released values, not first prints.
  - **BLS PPI.**
    - 2026M07–M10 carry footnote "P" ("subject to monthly revisions up to four months after original publication"), so the 2025 values in the sample are final values.
    - Monthly changes are sticky: 3 to 13 of 21 monthly changes per series are below 0.1% in absolute value, and the monthly-change SD is 0.28–0.59%.
    - Cross-series correlation of monthly changes averages 0.096 (standardized ICC 0.107).
    - WPU1322 is identical to PCU327310327310 (r = 1.000), and WPU1333 to PCU327320327320 (r = 0.998).
    - RL-CON-03's "plus 72 'final' re-resolutions" (R6:589) are re-scorings of the same months and add almost no independent information. Counting them would double n.
  - **Census C30.** The release carries one preliminary month (Sep 2026p) and two revised months (Aug and Jul 2026r).
  - **StatCan East/West.** The y/y correlation is −0.23 over 12 months; lag-1 is 0.15 (East) and 0.47 (West).
- **Scope / definitions / time horizon:** The R6 samples as stored on 2026-11-28.
- **Evidence refs:** E228, E319, E320, R6:581, R6:589, R6:593, `S6/BLS-PPI/bls_ppi_v1_2025_2026.json`, `S6/STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json`, `S6/CEN-C30/release.xlsx`, `P02/ppi_statcan_rho.out`, `P02/statcan_list.py` output.
- **Uncertainty:**
  - `releaseTime` may mark a re-release rather than a changed value. Whether StatCan's values changed is not determinable from one pull.
  - The PPI correlations rest on 21 months, and the StatCan correlations on 12.

### P02-C10

- **Claim type:** deductive (Monte Carlo verification).
- **Statement:** The sibling factor for anytime-valid monitoring ("≈ 2.1–2.3× fixed-n", FP:1191; AGG-R1:695) holds only when the normal-mixture scale τ is tuned to the registered δ.
  - With 4,000 paths, the best horizon for 80% power is 321–322 at δ = 0.2 (τ 0.15–0.20), or 2.07× the one-sided fixed-n of 155.
  - At δ = 0.3 it is 145 against 69 (τ 0.2–0.3), or 2.10×.
  - A mis-tuned τ = 0.05 costs 2.95× at δ = 0.2 and 3.74× at δ = 0.3.
  - Inside a fixed program the efficient design is a registered fixed-n single look at a registered analysis month. FP:5857 requires "never mixed" in confirmation, and the same discipline applies here. If monitoring is required, τ must be registered with δ.
- **Scope / definitions / time horizon:** Real-lane forecast skill tests.
- **Evidence refs:** FP:1191, AGG-R1:695, E072, `P02/eproc_iut_check.out` §1.
- **Inference:** Simulated Gaussian random walks with drift δ against the boundary S_n² ≥ (n + 1/τ²)(2 ln(1/α) + ln(1 + nτ²)), used one-sided.
- **Assumptions:**
  - Increments are Gaussian with unit variance.
  - The mixture is two-sided and applied one-sided, which is slightly conservative.
- **Bounded alternative / defeater check:** A one-sided (half-normal) mixture would be slightly more efficient; a quantile SE of about ±3% applies. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK beyond that.
- **Resolution or reversal condition:** Re-run with the registered score's empirical increment distribution.
- **Materiality:** Moderate. It roughly halves the time to a powered decision if the lanes use a fixed-n single look.
- **Uncertainty basis:** Monte Carlo quantile error of a few percent.

### P02-C11

- **Claim type:** deductive (threshold, the competent null form).
- **Statement:** Whether a real ready-mix lane can be scored is determined by ICC_day · (σ/(c·δ))². The real L2 pilot randomizes days (AGG-R1:562) and has no CRN.
  - Total days needed: N_days = 4(z_{1−α_i} + z_{0.8})²[ICC·σ²(1−R²) + (1−ICC)σ²/m]/(cδ)². Here:
    - σ is the per-load SD of cycle time;
    - δ is the true per-load saving;
    - m is loads per day;
    - R² is the share of between-day variance removed by blocking and covariates;
    - c is adherence to recommendations.
  - At σ = 24 min, δ = 3 min (3% of the 99-min cycle in E233), m = 300, R² = 0.3, c = 0.8 and i = 1, N_days = 55 / 120 / 230 / 448 / 667 for ICC = 0.02 / 0.05 / 0.1 / 0.2 / 0.3.
  - The ICC thresholds for 125 / 250 / 375 pilot days are:
    - 0.05 / 0.11 / 0.17 at σ = 24 and δ = 3;
    - 0.15 / 0.31 / 0.47 at δ = 5;
    - 0.02 / 0.05 / 0.07 at σ = 36 and δ = 3.
  - A single-plant tenant (m = 60) needs more days; for example, 267 at ICC 0.1.
  - Honest scoring is infeasible within the program when a pilot can start no earlier than about M18 (so at most about 375 days remain) and the ICC exceeds these thresholds. It is also infeasible if δ/σ ≲ 0.08 unless ICC ≲ 0.05.
- **Scope / definitions / time horizon:** Tenant ready-mix dispatch lane, FC-1's real counterpart, at the R2 network scale (R2:395: 75,294 loads/yr, about 300/day).
- **Evidence refs:** E086, E232, E233, E363, AGG-R1:562, AGG-R1:682–689, R2:395, R2:424, R2:772 (OPEN-R2-02), `P02/power_tables.out` §C.
- **Inference:** A two-arm comparison of day means with a two-level variance. Because the threshold is a closed form in ICC, the honest output is a threshold, not a verdict.
- **Assumptions:**
  - σ, δ, ICC, R² and c are all unmeasured (OPEN-R2-02).
  - Carryover between switchback days is negligible; otherwise transition days are lost.
  - The tenant runs about 250 operating days a year.
- **Bounded alternative / defeater check:**
  - Randomizing by plant within a day would raise the effective n, but the plants share a fleet (interference). AGG-R1:562 and R2:673 both choose day randomization.
  - DR:221 (E363) recommends matched control plants and days, which is consistent with this.
- **Resolution or reversal condition:**
  - Estimate ICC_day, σ and the between-day R² from 2–3 months of shadow (L1) tenant data before registering the pilot.
  - Print N_days and the ICC* threshold.
  - Do not open the pilot if the projected N_days exceeds the remaining pilot days.
- **Materiality:** High. It decides whether FC-1's real lane can carry a claim inside the program, and it depends on tenant access (OPEN-R2-09).
- **Uncertainty basis:** Entirely assumption-driven. Thresholds are given in place of an answer.

### P02-C12

- **Claim type:** deductive.
- **Statement:** A tenant strength-forecast lane is the best-powered real lane. Its 28-day lag is not the binding constraint.
  - The lane registers a predictive distribution of each 28-day result before the break and scores it by CRPS against the producer's historical mean and s.
  - At 533 tests per site per year (R2:432), n_eff per year is 381 / 190 / 80 / 21 for (cluster size, ICC) = (5, 0.1) / (10, 0.2) / (20, 0.3) / (50, 0.5). The one-year MDE is 0.14 / 0.20 / 0.31 / 0.61 SD.
  - At 4,300 tests per company per year, n_eff per year is 3,071 / 1,536 / 642 / 169, and the one-year MDE is 0.05 / 0.07 / 0.11 / 0.22 SD.
  - The 28-day lag plus about 2 weeks of reporting costs about 1.5 months, or 4.5% of a 33-month window.
  - The binding constraints are data access (OPEN-R2-09) and the cluster structure of lab, material source and season.
- **Scope / definitions / time horizon:** Real tenant QC data; a forecast lane, not a causal claim.
- **Evidence refs:** E241, E249, R2:431–432, R2:779 (OPEN-R2-09), `P02/power_tables.out` §D1 and §D5.
- **Inference:** The equicorrelated design effect over clusters such as mix × plant × lab × month.
- **Assumptions:**
  - Cluster sizes and ICCs are unmeasured.
  - The measurand is the reported test from the testing agency. A lab change is a regime change in the measurand.
  - Tests marked invalid follow a registered denominator rule (E073 pattern), so a tenant cannot drop bad breaks after the fact.
- **Bounded alternative / defeater check:** If the clusters are lab-quarters with persistent bias and only 3–5 labs, n_eff collapses toward the number of lab-quarters, which falls in the (50, 0.5) row or below. That case is why ICC must be measured per lab.
- **Resolution or reversal condition:** Measure the ICC of the CRPS differential by lab and month on a tenant's historical breaks, using HindcastOnly to set n_req, before registration. The claim is reversed if the measured n_eff per year is below about 79.
- **Materiality:** Moderate to high. It identifies the one real lane where skill (strength prediction) can plausibly be confirmed within the program.
- **Uncertainty basis:** Cluster structure is unknown, and tenant access is unresolved.

### P02-C13

- **Claim type:** deductive.
- **Statement:** Realized acceptance outcomes cannot honestly score a mix-target decision (choosing f′cr or cementitious content) in real lanes. In sim, the decision must be scored against sealed truth. Four results support this.
  - **(a) Lab bias.** A constant bias of −100 / −200 / −300 psi raises the 30-test P(fail ≥ 1) at the ACI 301 point from 35% to 55% / 74% / 90%. Under-design by 0.34 s (k = 1.0) gives 69%. So a lab reading about 170–200 psi low cannot be told apart from an agent under-designing by 0.34 s. Estimating the bias to ±0.1 s needs about 59–132 companion pairs per lab, assuming the SD of a pair difference is 200–300 psi. Companion testing is common practice (73%, E249).
  - **(b) Estimating s.** With 30 tests, the 90% interval for s is 423–655 psi at s = 512. The governing margin then ranges 566–1,027 psi against 693, or −16 to +42 lb/yd³. Noise from estimating s is therefore of the same order as the excess NRMCA observes (104 lb/yd³, E248).
  - **(c) Detecting under-design.** Telling k = 1.0 from k = 1.34 takes:
    - 129 i.i.d. tests parametrically (x̄ and s);
    - about 362 tests under clustering (ICC 0.2, cluster size 10);
    - 480 tests (16 independent 30-test projects) by failure counts.

    At the observed k ≈ 2.98, per-test failure rates are about 0.004%, so realized failures carry essentially no information about the decision.
  - **(d) Autocorrelation.** AR(1) correlation φ = 0.3 / 0.5 between tests raises the ACI 301 point's 30-test failure rate from 35.8% to 43.8% / 47.9%. The fail-at-least-once rates in E253–E255 are i.i.d. lower bounds.

  **Consequences.**
  - In sim, score the exact acceptance probability given the sealed mean, s, bias and correlation (Rao–Blackwellized). The realized-failure indicator at p ≈ 0.35 adds an SD of 0.48 per project that is pure noise.
  - In real lanes:
    - allow only registered strength forecasts (P02-C12);
    - allow parametric margin calibration, with lab bias identified;
    - allow no causal mix-target skill claim without randomized mix assignment, which submittal approvals (R2:434) make impractical within the program.
- **Scope / definitions / time horizon:** The Cylinder quality lane (FC-1), in sim and with tenant data. Inputs: f′c = 4,000 psi, s = 512 psi.
- **Evidence refs:** E241–E249, E253–E255, R2:431–434, R2:640, R2:774 (OPEN-R2-04), R2:783, `P02/acceptance_mc.out`, `P02/power_tables.out` §D2–D4.
- **Inference:**
  - Monte Carlo of ACI 318 rules under the stated variants.
  - The interval for s uses the chi-square (Wilson–Hilferty approximation).
  - SE(k̂) ≈ √((1 + k²/2)/n).
- **Assumptions:**
  - Lower tails are normal.
  - Lab bias is constant within the lab.
  - The SD of a companion pair difference (200–300 psi) is assumed, not sourced.
  - s = 512 comes from self-selected award applicants (E246, E355), so typical producers may have a higher s.
- **Bounded alternative / defeater check:**
  - A non-normal lower tail would make the parametric route biased, though still more efficient than counts.
  - Cores and companion tests can identify lab bias; E249's 73% companion-testing share suggests the data often exist.
  - NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for an argument that realized failures are an unbiased decision score in short windows.
- **Resolution or reversal condition:**
  - Tenant data on companion pairs gives b̂ and the SD of a pair difference.
  - A sealed-world test: an agent with the correct margin and a lab biased −200 psi must not be penalized by the requirement.
  - The claim is reversed if real-lane mix assignments can be randomized at the plant-week level.
- **Materiality:** High. It defines how PU-6's acceptance statistics enter the gym and the real lane, and it closes an exploit path: rewarding a lab-assignment or curing choice is not mix skill.
- **Uncertainty basis:** The Monte Carlo SE is ≤ 0.36 points. The lab-bias and companion-pair SDs are assumed.

### P02-C14

- **Claim type:** deductive.
- **Statement:** Honest skill scoring on the quarterly issuer lane (RL-CON-05) is infeasible within the program, and even at the best case of the stated ranges.
  - With k = 4 issuers (only Amrize is FACT, R6:591), 2 measurands (r = 0.3) and about 10.7 resolved quarters by M36, the MDE is 0.48 / 0.67 / 0.97 SD for ρ = 0.3 / 0.5 / 0.8.
  - With all correlations at zero, the MDE is 0.30 SD.
  - For the one FACT issuer the MDE is 0.69–1.06 SD.
  - Years to δ = 0.2 are 15–64 (k = 4) or 32–75 (k = 1).
  - This confirms R6:634 and AGG-R1:693 by a different method: MDE within the window rather than years to n = 155. The new results are the stricter k = 1 case and the zero-correlation bound.
  - Merger and acquisition breaks (Holcim→Amrize, Giant→Heidelberg; R6:591) shorten usable series further.
- **Scope / definitions / time horizon:** RL-CON-05, program months 24–36.
- **Evidence refs:** E220, E221, E325, E327, R6:591, R6:634, AGG-R1:693, AGG-R1:733–736, `P02/power_tables.out` §B1–B3 and §E.
- **Inference:** The n_eff formula with a 1-month lag and quarterly periods.
- **Assumptions:**
  - φ is 0–0.4, and the price–volume correlation r is 0.3.
  - Membership of Eagle, Cemex US and Titan America is FACT[U].
- **Bounded alternative / defeater check:** Adding issuers is the only lever, and it is limited by the number of US cement issuers that disclose tons and $/t. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK.
- **Resolution or reversal condition:** None within the program. Publish calibration reports only.
- **Materiality:** Moderate. It confirms the existing posture and closes off issuer-lane skill as a wedge gate.
- **Uncertainty basis:** Low for the conclusion. The best-case bound already fails the realistic δ.

### P02-C15

- **Claim type:** design_option.
- **Statement:** A scoring-power gate set for FrankenConcrete, derived from P02-C01 to P02-C14:
  - **G1.** One registered sidedness convention: one-sided z_{1−α_i}. The power register computes n separately for each IUT condition from that condition's margin and expected effect (P02-C01, P02-C03).
  - **G2.** GATE-CON-BL-01 measures s_L, ρ_p, τ and the CRN variance ratio on FC-1 discovery worlds before any confirmation request is accepted. Promotion uses the 80-floor only if ρ_p ≤ (s_L/0.399)² (P02-C02).
  - **G3.** ACI acceptance is a requirement on the decision against sealed truth (margin ≥ ACI 301 margin at true s), never on realized breaks. Realized breaks enter truth cash at contract cost. FOIL-CON-02 must fail, and an ACI 301-calibrated policy must be able to pass (P02-C04, P02-C13).
  - **G4.** Every lane registers national and share components as separate estimands, and lanes are never pooled (P02-C07).
  - **G5.** `fconc forecast lanes` prints ρ̂_d, φ̂_d, n_eff, the MDE at M24 and M36, and the ρ_d threshold for the registered δ. Lanes use a registered fixed-n single look unless monitoring is required, in which case τ is registered (P02-C06, P02-C08, P02-C10).
  - **G6.** First-print archives start on registration day. "Final" re-resolutions are a separate estimand and are never added to n (P02-C09).
  - **G7.** Tenant lanes open only after shadow data give ICC_day (dispatch) or the ICC by lab and month (strength), and only if the projected N_days or n_eff fits inside the remaining program (P02-C11, P02-C12).
  - **G8.** The issuer lane is calibration-only (P02-C14).
- **Supporting claim ids:** P02-C01, P02-C02, P02-C03, P02-C04, P02-C06, P02-C07, P02-C08, P02-C09, P02-C10, P02-C11, P02-C12, P02-C13, P02-C14.
- **Scope / definitions / time horizon:** Gym gates and real-lane design, months 0–36. Downstream consumers are gym gates, real-lane design and the wedge.
- **Evidence refs:** As for the supporting claims.
- **Inference:**
  - Each gate converts an unknown parameter into a measured precondition with a printed threshold. This is the competent null form: feasibility is set by the unknown ICC or ρ, so state the thresholds and measure them before committing.
  - Breakpoints:
    - G2 fails if pairing gives a variance ratio below 2;
    - G7 fails if tenant access is never granted (OPEN-R2-09).
- **Assumptions:**
  - FrankenConcrete adopts the forestry confirmation pattern (R2:667).
  - Tenant shadow data become available.
- **Resolution or reversal condition:**
  - Prototype: run G2 on a toy FC-1 DES and G5 on 2016–2025 archived MIS vintages.
  - Promotion threshold: the measured values sit inside the thresholds.
  - Retirement threshold: a gate whose measured parameter makes the task unpowered marks that task Ineligible for real-lane claims.
- **Materiality:** High. These are cheap to fix in months 0–3 and costly once fixtures depend on requirement semantics and lane estimands (Decision Contract, "Changeability").
- **Uncertainty basis:** The gates rest on claims whose thresholds are exact but whose parameters are unmeasured.

## SUMMARY: WHERE HONEST SCORING BECOMES INFEASIBLE (within 24–36 months)

| Lane | Feasible when | Infeasible when | Claims |
|---|---|---|---|
| Sealed sim, FC-1 Pour, frozen policy | ρ_p ≤ (s_L/0.399)²; Δ/τ ≥ 0.4; compute is negligible | An LLM acts per decision (≥ 2.9×10⁶ decisions per request); NI margins tight with zero NI effect (×4–×16 clusters); acceptance used as a per-episode hard requirement (promotes k ≳ 3.5 s) | C01–C04 |
| MIS districts | δ ≥ 0.2 by about M34 (fixed-n) if ρ_d ≤ 0.09 at φ = 0.3 (≤ 0.035 at φ = 0.5) | δ = 0.1 (needs about 9 years mid); anytime-valid δ = 0.2 (about M68); any national-cycle skill | C05–C08, C10 |
| PPI, C30, StatCan | δ ≥ 0.3–0.5 at M36 | δ ≤ 0.2 inside the program (6–15 years mid) | C08, C09 |
| Tenant ready-mix days | ICC_day ≤ ICC*, e.g. 0.11 (250 days) or 0.17 (375 days) at σ = 24, δ = 3 min, m = 300 | ICC above threshold; δ/σ ≲ 0.08 unless ICC ≲ 0.05 | C11 |
| Tenant strength forecasts | n_eff 80–3,000 per year; MDE 0.05–0.3 SD in a year | Lab-quarter clustering with few labs | C12 |
| Tenant mix-target decisions | Parametric margin calibration (129–362 tests) with lab bias identified | Realized-failure scoring; causal skill without randomized mix assignment | C13 |
| Issuers | Never, for skill | Always; best-case MDE 0.30 SD | C14 |
