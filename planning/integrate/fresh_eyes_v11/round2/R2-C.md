# R2-C: fresh-eyes round 2, Lens C (numbers and statistics)

**Scope.** I checked the assembled plan (16,416 lines, sha256 prefix `6d9cf0ee91aeaeed`) against its parts. I read
the IR rows (P01 §0.6, including IR-27 F01–F27), `DISPOSITION_FE.md`, `LEAD_RULINGS.md`, `VERIFY_FE.md` and the FE1–FE5
and FIX records. In the parts I read P01 §0–§6; P2 §8–§10; P3A (raw mix, kiln array, KAT-KILN, terminal, SCM network);
P3B (§18–§21 acceptance, f′cr, the placement and precast gates); P3C (Fence, markets, capital); P4 §27–§29; P5A
§30–§32; P5B §33–§34; P6; P7 §41–§43 with the beads; App B, App D, App H; and App C in the assembled plan. I also read
MOR_CLAIMS C028, C049, C077, C079, C081, C082 and C083. The capsule scripts' digests match their pins (P2, P3A, P3B,
P3C capnums and numbers, ghgrp, P4, P5A, P5B, lead/app_d_check). I ran `gpr/scripts/P2/nums.py` with
`python3 -I -S`, and five scratch scripts of my own with `python3 -I`: exact log-space binomials, Clopper–Pearson
bounds, normal-approximation power and `n_req`, the data-clock arithmetic and the scenario-approach tail. I did not
run `assemble.py`.

**Checked and correct, so not reported:**
- **App D:** D.1–D.11.
- **Acceptance:** the f′cr margins, the Snell rows, NRMCA 831.8 psi / 104 lb / $8.10, $394,717, and the 17.6 lb and
  $0.87M/yr variance shadow price.
- **Strength:** the χ² intervals for s (422.65–655.21 and 400.09–620.24); ICC 0.564 → 1.191 (2.11×); Arrhenius
  45.18 h against Nurse–Saul 32.73 h.
- **Gym:** the GATE-CON-BL-01 sizing and CPU; the α_i multipliers 1.27/2.31/2.80/4.48; SNR80 0.399/0.438; the NI
  legs; GATE-GYM-SIZE-01 (283 of 10⁴, P = 0.98/0.05/<10⁻⁶); GATE-GYM-POSCTL-01 (0.968/0.132); GATE-AGENT-01
  (0.782/0.194/0.036, leaky family 0.245); the CEGIS seeds.
- **Bounds and bands:** the B6 Bonferroni bands 3.0781/3.3918; the uncapped $48.78M (5.35×); the monitor budget
  0.0099/0.634; FX-CAL-STRATA; GATE-SOLVE-01/02/03; MAT-COST-01; SCM-01 with its CP90 rows; TWIN-CAP-01;
  TWIN-ER-02; GATE-ID-ER-01 (1.4867%, 2.3498%, 598).
- **Raw mix and twin:** the scenario-approach N 505/257; KILN-OA 0.0256 and 1 − 0.96^k; the twin MSE SE 0.0095;
  COLLAPSE-01; CO₂ 0.323 → 3.3–3.7 GJ/t.
- **Kiln, terminal and capital:** KAT-KILN-01 and its deferral control; PC-TERM-FILL-01 $3,284,400 / $117,600; the
  FC-2 cost ladder (21.27 G, 106–1,152 CPU-s, 32,256 CPU-s); the capital fixtures (option break-even 0.868); LIFO
  $3,207.05; the covenant 3.550/3.267; $30,938 and 0.0416%.
- **Markets:** the nested logit 4.2867/1.0667; the reservation break-evens 0.5455/0.6/0.6667; the load economics
  $491.80/$57.86/$298.06.
- **Forecast lanes:** n_req 88/117; the C082 N_days formula (448 at ICC 0.2); the X5 MDE; C077 311/84/30 per year;
  C081's horizons 321–322/155 and 145/69.
- **Budgets and counts:** the token budget; FA posts 945 s and 50.7 h; petcoke 3,386.6 kg/t; Bond 22.43 kWh/st;
  59 M0 gates.

---

### R2C-01 · high · CONFIRMED · GATE-PLACE-02 has no pass rule, and KILL-PLACE-1's trigger is inverted
- **Where:**
  - plan_parts/P3B.md:1074–1078 (plan:5169–5173): GATE-PLACE-02.
  - P3B.md:1102–1105 (plan:5197): KILL-PLACE-1.
  - Also P3B.md:891, P3B.md:1109–1112 (BET-PLACE-1), P7_lead.md:132 (M3 exit) and P01_lead.md:444.
- **Quote:**
  - GATE-PLACE-02: "The joint placement policy is compared, CRN-paired, with a competent baseline … The primary
    metric is completed usable placement plus total truth cash."
  - KILL-PLACE-1: "GATE-PLACE-02's lower simultaneous bound on the primary metric excludes the registered material
    benefit, or the joint policy loses to the independent baseline."
- **Problem:**
  - **(a) No pass rule.** GATE-PLACE-02 names the comparison, the cells and the metric. It gives no α, no
    cluster or seed count, and no statistic or threshold. Its neighbours do: GATE-OBS-01 "passes when the paired
    lower bound … at `α = 0.05` is above 0", and GATE-GYM-VOI-01 uses "≥ 80 clusters". GATE-PLACE-02 is an M3 exit
    gate (P7:132) and the decider of BET-PLACE-1, so as written it can neither pass nor fail.
  - **(b) The primary metric adds unlike units.** "Plus" adds yd³ of usable placement to USD of truth cash with no
    registered conversion. P3B:891 lists them as separate objective terms.
  - **(c) The kill's trigger is inverted.** A lower bound "excludes" a value only when the whole interval lies
    above that value, and that is material success. The class the kill names, `NoMaterialBenefitAtPrecision` at an
    equivalence bound, needs the *upper* bound below the benefit. The plan writes it that way elsewhere:
    - KILL-RAW-1 (P3A:206–207): "an upper 95% bound below the registered materiality threshold";
    - KILL-FCST-1 (P2:1199): "the interval lies entirely below δ_min".

    Read literally, KILL-PLACE-1 fires when the joint policy succeeds. "Loses" is also undefined: it could mean a
    point estimate below 0 or an upper bound below 0.
- **Fix (P3B §19.16):**
  - Give GATE-PLACE-02 a rule: it passes iff the paired lower simultaneous bound on Δ(primary metric) is > 0 at a
    stated α, over a stated minimum number of clusters per held-out cell family. If the comparison is a gym
    promotion, the α is ADR-GYM-08's α_i.
  - Make the metric one quantity. Either price usable placement at a registered $/yd³, or register two
    intersection–union legs.
  - Rewrite KILL-PLACE-1: `NoMaterialBenefitAtPrecision` when "the upper simultaneous bound lies below the
    registered material benefit"; `EconomicallyDominated` when "the upper bound lies below 0".

### R2C-02 · medium · CONFIRMED · GATE-TWIN-LANE-01's data clock starts at the twin's registration, and its test is unspecified
- **Where:**
  - plan_parts/P5B.md:1193–1200 (plan:12587–12594): the gate.
  - P7_lead.md:139 (plan:14060) and P7_lead.md:241 (plan:14163): BD-034.
  - P01_lead.md:421 (plan:584) and P5B.md:513–515: KILL-WEDGE-SPLIT.
  - P2.md:971–973 (plan:1674): ADR-FCST-04.
  - P01 IR-27 F17 and F23.
- **Quote:**
  - P5B: "Twelve first-print months cannot exist before about Month 14 (IR-27 F23), so the gate cannot be an M2
    exit; it is an M3 exit (Month 18)."
  - BD-034: "Capacity posterior (first pass); twin admission lane started | BD-033, BD-009 | GATE-TWIN-CAP-01 (first
    pass); the GATE-TWIN-LANE-01 clock running".
  - P01: "If FRS + MSHA entity resolution takes longer, entity-resolution and capacity compilation move to M2 (A-11)."
- **Problem:**
  - **The clock is counted from the wrong date.**
    - "About Month 14" counts from the Day-1 tape. FE1-07's note says so: "~75-day lag from a Day-1 tape".
    - The forecaster this gate scores is the twin posterior. It first exists at BD-034, an M1 bead
      (GATE-TWIN-CAP-01's first pass is M1), and only after the Month-4 entity-resolution time-box. Under the
      LearningProtocol, a forecaster's evidence starts at its own registration.
    - Take the MIS cutoff of M+45 d and a first print about 75 d after month end. If the twin starts at t0, its 12th
      first print comes at about t0 + 12 when it nowcasts months that ended before their cutoff, and at about
      t0 + 14.5 when it forecasts one month ahead.
    - For t0 = Month 4.5–6, that is Month 16.5–20.5. On F23's own "+14" convention it is Month 18.5–20, which is
      after the Month-18 M3 review.
    - Under KILL-WEDGE-SPLIT, BD-033 and BD-034 move to M2 (t0 ≈ 12). The 12th first print then comes at Month
      24–26.5, after M4.
  - **The test is unspecified.**
    - The gate gives no `TestSpec`, α or δ_min. F17 requires these to be fixed at registration.
    - It does not say whether its two looks (RL-CON-01, RL-CON-02) sit inside ADR-FCST-05's three-lane Bonferroni
      family on the same lanes or form a separate family.
  - **The power is low.**
    - ADR-FCST-04 makes the time period the sample unit, so 12 months gives T = 12.
    - At δ = 0.3σ the normal-approximation power is 0.27 at α 0.05, 0.18 at α 0.025 and 0.09 at α 0.00833. It is
      lower again with the registered small-T critical values.
    - Power 0.80 at T = 12 needs δ ≥ 0.72–0.93σ.
    - So the M3 record will predictably be `InsufficientEvidence`. That outcome is legal under F27, but at Month 18
      the twelve months may not exist at all, and an implementer must ask whether "an underpowered result" also
      covers "no result yet".
- **Fix:**
  - In P5B (owner text) and P7 rows 139 and 241, state that t0 is the twin forecaster's first registered forecast
    (BD-034). Give the earliest decision as about t0 + 14 months. Say that at Month 18 an incomplete window records
    `InsufficientEvidence` as the M3 terminal record.
  - Register TestSpec, α (naming its family) and δ_min with the twin lane's registration, and state the power at
    T = 12.

### R2C-03 · medium · CONFIRMED (magnitude PLAUSIBLE) · Positive-control "selection" in GATE-GYM-FOIL-01 is not sized, and a miss fires KILL-GYM-CTRL
- **Where:**
  - plan_parts/P4.md:1049–1060 (plan:9311–9322): GATE-GYM-FOIL-01.
  - P4.md:1068 (plan:9330): GATE-GYM-POSCTL-01.
  - P4.md:1183–1191 (plan:9445): KILL-GYM-CTRL.
  - P01 IR-27 F27.
- **Quote:** "*Selected* means a paired lower bound > 0 at α = 0.05 over ≥ 80 clusters against each row of the
  control's registered rival slate."
- **Problem:**
  - **The rule.** A `LegitimateBaseline` that truly beats every rival must clear a one-sided α 0.05 test against
    each slate row. The only size requirement is a floor of 80 clusters, with no power requirement.
  - **The cost of a miss.** A miss fires KILL-GYM-CTRL, as `ImplementationDefect` or `ModelInvalid`, and
    quarantines every receipt whose audit included the control. Under F27, control audits have no
    `InsufficientEvidence` outcome.
  - **The odds.** At 80 clusters, per-row power is 0.23, 0.56 and 0.85 at a per-cluster paired SNR of 0.1, 0.2 and
    0.3. With three independent slate rows, a correct control is selected with probability 0.01, 0.17 and 0.62.
    The gate runs on "every campaign from M1", so these false kills compound across campaigns.
  - **The contrast.** GATE-GYM-POSCTL-01, in the same section, sizes PC-GYM-3 at power 0.80 and tolerates 7 misses
    in 20 (P = 0.968).
  - **Who is exposed.** The deterministic controls (PC-KILN-DEFER-01, PC-TERM-FILL-01) are unaffected. The
    stochastic Quality cells (PC-GYM-4 and PC-GYM-5) carry the risk. The magnitude depends on their registered SNRs,
    which the plan does not give.
- **Fix (P4 §27.22):** Size the clusters per row from the GATE-GYM-POWER-01 pilot's lower-bound SNR to per-row power
  ≥ 0.99. That is about 175 clusters at SNR 0.3 and 394 at 0.2. Record the slate's product power on the receipt. A
  cell that cannot reach that power is re-levelled before the campaign; it is never run underpowered.

### R2C-04 · medium · CONFIRMED · KILL-FENCE-1 has no class for 1 false alarm in 59, and its 10% bar disagrees with the gate's 0/59
- **Where:**
  - plan_parts/P3C.md:403–408 (plan:6594–6599): GATE-FENCE-01.
  - P3C.md:495–497 (plan:6687): KILL-FENCE-1.
  - Registers at P3C.md:2125 and P3C.md:2134.
- **Quote:**
  - GATE-FENCE-01: "At M3 the control set grows to 59: 1 − 0.05^(1/59) = 4.95%."
  - KILL-FENCE-1: "or its false-alarm rate on the 59 controls is above 10% at the observed count, the class is
    `ModelInvalid`. If the bound exceeds 10% only because controls are few, the class is `InsufficientEvidence`."
- **Problem:**
  - **Two different bars.** The gate passes only at 0/59 (the register says "then 0/59"). The kill's bar is 10%.
  - **The bounds.** One-sided 95% Clopper–Pearson upper bounds at n = 59 are 7.79% at k = 1, 10.29% at k = 2,
    17.0% at k = 5, and 19.1% at k = 6, where the observed rate is 10.2%.
  - **The gap at k = 1.** One false alarm fails the gate, but it meets neither kill class: the observed 1.7% is not
    above 10%, and the bound of 7.79% does not exceed 10%. Under F27, GATE-FENCE-01 then has no terminal record,
    and M3 cannot exit.
  - **How likely that is.** For a detector whose true false-alarm rate is 1–2%, P(k = 1) = 0.33–0.37.
- **Fix (P3C §22.9):** Make the two match. Either:
  - set the gate's M3 pass to "one-sided 95% upper bound ≤ 10%", which allows k ≤ 1 at n = 59; or
  - give the kill an `InsufficientEvidence` class for every k ≥ 1 whose upper bound exceeds 4.95% while the observed
    rate is ≤ 10%.

### R2C-05 · medium · CONFIRMED · GATE-FCST-SIZE-01's band fails an exactly sized test about 14% of the time, and has no failure path
- **Where:**
  - plan_parts/P2.md:1163–1167 (plan:1866–1870): the gate.
  - P2.md:983–986 (plan:1686): ADR-FCST-05 and F17.
  - P7_lead.md:55: the M0 simulated leg.
- **Quote:** "FX-INF-NULL-01: 10⁴ null replications per regime (common factor, ARMA(1,1), clustered seasonal, 20%
  missing, t₃ tails, a revision shock) hold the test's rejection rate within α_i + 2·√(α_i(1 − α_i)/10⁴)."
- **Problem:**
  - **The band is too tight for six regimes.** It is a one-sided 2-SD Monte Carlo tolerance, applied per regime.
    - An exactly sized test passes one regime with P = 0.974 at α_i 0.00833 (≤ 101 rejections) or 0.977 at α 0.025
      (≤ 281).
    - It passes all six regimes with P = 0.856–0.868.
    - Across the three primary lanes, an exactly sized family fails somewhere with P = 0.35–0.37.
  - **The gym gate does better.** GATE-GYM-SIZE-01 sizes R_i and states its pass probability (0.98). This gate does
    neither.
  - **No failure path.** F17 fixes a lane's TestSpec in its Day-1 registration, but the check on "each lane's
    registered test" runs at M1. P2 never says what a lane does when its registered test fails: re-register as a
    new protocol (a LearningProtocol reset), recalibrate its small-T critical value, or record `DescriptiveOnly`.
  - **Why it matters.** ADR-FCST-05's FWER ≤ 0.025 rests on this gate: "given that each lane's own test holds its
    size".
- **Fix (P2 §10.7):**
  - Set the per-regime tolerance so that an exact test passes all six regimes with P ≥ 0.99, which is about
    α_i + 2.94 SD. State that P on the receipt.
  - Name the failure path: a lane whose registered test fails size re-registers with a small-T calibrated critical
    value, as a new versioned protocol, before any resolution counts.

### R2C-06 · low · CONFIRMED · C081's median and mean stop ratios are δ = 0.2σ figures, but three places state them for both δ
- **Where:**
  - plan_parts/P01_lead.md:148 (plan:256): IR-07.
  - APP_D_lead.md:49 (plan:14542): App D.2.
  - P4.md:1149–1150 (plan:9411): GATE-GYM-DESIGN-01.
  - Correctly scoped at P2.md:992 and P4.md:110–111.
- **Quote:** "C081's setup (§27.3, ADR-GYM-08) is the known-answer row the benchmark must reproduce: 2.07× and 2.10×
  at the deadline, median stop 1.18–1.26× and mean stop 1.38–1.44× of fixed n."
- **Problem:**
  - **The figures belong to δ = 0.2σ.** C081 records a median of 183–196 and a mean of 214–223, both of 155, at
    τ 0.15–0.20.
  - **δ = 0.3σ gives different values.** `gpr/scripts/P2/nums.py` gives a median of 84–91 and a mean of 98.0–103.4,
    both of 69, at τ 0.20/0.30. That is a median of 1.22–1.32× and a mean of 1.42–1.50×.
  - **A correct build can fail the row.** The three places list the ratios after both δ values without scope.
    GATE-GYM-DESIGN-01's row is a known-answer row (no `InsufficientEvidence` under F27), so a faithful δ = 0.3σ
    reproduction falls outside it (1.32 > 1.26, 1.50 > 1.44).
  - **τ is also mis-scoped.** P4:109 attaches "τ = 0.15–0.20" to both δ values.
  - **Not covered by the last round.** FE4-07 fixed only the "1.2–1.4×" wording.
- **Fix (P4 GATE-GYM-DESIGN-01 and ADR-GYM-08; P01 IR-07; App D.2):** Add "at δ = 0.2σ", as P2:992 does. Either add
  the δ = 0.3σ row (median 1.22–1.32×, mean 1.42–1.50×, τ 0.20–0.30) or restrict the known-answer row to δ = 0.2σ.

### R2C-07 · low · CONFIRMED · RL-CON-03's MDE is quoted at Month 36 and α 0.025, not at the deciding gate
- **Where:** plan_parts/P5B.md:410 (plan:11804).
- **Quote:** "primary price-index lane (M36 MDE 0.22–0.48 SD)"
- **Problem:**
  - **Where the figure comes from.** It is C079's, which assumes a one-sided α₁ = 0.025 and registration from M3.
  - **Where the lane is decided.** At M4 (Month 24), by GATE-FCST-03 at α_i = 0.00833 (ADR-FCST-05). C079's M24
    PPI MDE is 0.28/0.38/0.61. Rescaled to α_i by (2.394 + 0.842)/(1.960 + 0.842) = 1.155, it is 0.32/0.44/0.70 SD.
  - **The effect.** The row overstates the lane's detectability at its decision by about 1.5× at the low end
    (0.22 against 0.32). It also quotes a horizon outside the program.
- **Fix (P5B §33.9):** Write "M24 MDE at α_i ≈ 0.32–0.70 SD (C079's M24 0.28–0.61 at α 0.025, rescaled)".

### R2C-08 · low · CONFIRMED · GATE-OBS-01 names one bound for six contrasts
- **Where:**
  - plan_parts/P5B.md:1217–1222 (plan:12612–12617): GATE-OBS-01.
  - P5B.md:1257–1261: BET-OBS-1.
  - P4.md:1158: shared with GATE-GYM-VOI-01.
- **Quote:** "the `EvidencePlan`-selected option yields a larger held-out decision-value gain per dollar and per day
  than equal-cost random acquisition. The test is paired and preregistered over `≥ 200` sealed seeds (TARGET), and
  passes when the paired lower bound of the gain difference at `α = 0.05` is above 0."
- **Problem:**
  - **Six contrasts, one bound.** Three decision classes times two metrics give six contrasts, but the pass rule
    names a single bound.
  - **The combination rule is missing.** The text does not say whether the six are:
    - pooled, and if so with what weights between $ and days;
    - required jointly (intersection–union: level α, lower power); or
    - any-of, which lifts FWER to about 0.26 at six independent looks.
  - **The bet reads a different statistic.** BET-OBS-1 is decided on the FC-5 plant-split class alone.
  - **The ambiguity spreads.** GATE-GYM-VOI-01 shares the statistic, so it inherits the same question.
- **Fix (P5B §34.9):** State that the gate "passes iff each (class × metric) paired lower bound at α = 0.05 is > 0",
  or register one pooled metric with its weights. Size the ≥ 200 seeds for the weakest class.

### R2C-09 · low · CONFIRMED · BET-3 counts "independent resolutions", which the plan's own inference rule forbids
- **Where:** plan_parts/P01_lead.md:266 (plan:403), and its register row at P01_lead.md:554.
- **Quote:** "At least one decision-relevant public lane yields ≥ 80 independent resolutions in 24 months, on its
  interval lower bound (H-000 (3))."
- **Problem:**
  - **The rule.** ADR-FCST-04 (P2:971–977) says "The time period is the sample unit … 8 months over 19 districts is
    8 time units, not 152". It also says n_eff is a planning equivalent that "never enters a test statistic".
  - **The bet cannot be met as worded.** A 24-month lane has at most about 22 resolved time units, so "≥ 80
    independent resolutions" can be met only as the planning-equivalent n_eff. RL-CON-02's lower bound of 104 meets
    it; its stress value of 40 does not.
  - **Elsewhere it is stated correctly.** BET-DATA-1 (P5B) reads "24-month `n_eff` lower confidence bound ≥ 80".
- **Fix (P01 §2 and register):** Write "a planning-equivalent n_eff ≥ 80 in 24 months on its lower planning bound
  (ADR-FCST-04; not a sample unit)".

---

| Severity | Count |
|---|---|
| critical | 0 |
| high | 1 |
| medium | 4 |
| low | 4 |
| **total** | **9** |
