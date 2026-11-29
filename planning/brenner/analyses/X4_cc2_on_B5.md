# X4 — cc_2 cross-examines B5 (Wedge, Data, National Twin, Pre-Mortem)

| Field | Value |
|---|---|
| Pass | X4, Phase 5 cross-examination, wave 1 (`intake/MO-X-cross-exam.md`) |
| Attacker | pane `cc_2` (Claude family) |
| Target | `analyses/B5_wedge_data_twin_premortem.md` (Gemini family, pane `agy_1`), 421 lines |
| Session | `RS-20261128-how-should-frankenconcrete-be` |
| Also read | `intake/question_of_record.md` (H-000 :130-150; FC-1…FC-5 :59-89); `MOR_CASE.md` rows E044-E052, E067, E072, E119-E123, E145-E164, E218-E219, E246-E248, E258-E260, E269-E275, E299-E318, E329, E337-E338, E344, E347, E356; R2 `planning/research/R2_mining_subsystems_and_concrete_analogues.md:682-683, 712-751`; R4 `planning/research/R4_franken_accounting_and_concrete_pack.md:1036-1038`; B1 :19-40, :236-280, :381; B3 :24-34, :353-358, :558-578; B4 :12-18, :296-304, :536-545; B6 :24-39, :119; B7 :31, :44, :584, :803 |
| Re-run | `python3 -I deliverables/scripts/b5_empirical_probes.py`, `b5_verify_twin_and_lanes.py` and `b5_district_co2_check.py`. All exit 0 and reproduce B5's printed numbers. |
| Own checks | Scratch script `x4_checks.py`, stdlib, run with `python3 -I` on `R6_samples/USGS-MIS/mis-202608-cemen.xlsx` in 1.5 s. Its full source is in Appendix A, because this pass may write only this file. |
| Beads updated | `bb-ooq`, `bb-ykn`, `bb-6ts`, `bb-d40`, `bb-3kl` (§7) |
| Labels | VERIFIED / WRONG / UNVERIFIABLE (locator audit) · **[U]** unverified · DESIGN for my proposals |

---

## 0. Bottom line

B5's data work is careful and mostly reproduces. Its wedge verdict rests on three premises that do not hold as stated:

1. **The Kish argument for 3 plants does not apply in simulation.** It is the headline reason Micro-Drum-01 is "Kish-optimal" and the main reason H-B5-B was downgraded. In a sealed simulator the unit of replication is the CRN cluster (season seed), not the day, so within-day ICC does not bind. B3:34 already states this. The 3-plant choice can still be defended on scope and exact-oracle grounds, but it is not FC-1, which `question_of_record.md:60` defines as 5–12 plants.
2. **The real-lane n_eff headlines are labelled FACT but are point estimates from T = 8 YoY months.**
   - RL-CON-01 is quoted at 165 per 24 months. A month bootstrap puts ρ̂ in [−0.001, 0.310]. A one-factor χ²₇ bound gives ρ ≤ 0.45 and n_eff 73. A plausible YoY ac₁ of 0.35 gives 79 even at the point estimate.
   - Falsifier (3) is therefore *not shown cleared* for RL-CON-01. RL-CON-02 is more robust.
   - B5's own GATE-DATA-RHO-01 is the right repair. The plan should carry intervals, not FACT labels.
3. **Track 2's spine compilation was never shown to be cheap.** The cheapest test B5 named for H-B5-D (B5:48, "measure marginal cost of tabular spine vs M4 rewrite") was not run. T5 lists entity-resolution difficulties that *raise* the cost. The local samples cannot test the multi-year peak-CO₂ estimator (RY2023 only) or the FRS leg of the ER gate (the `EPA-FRS/` sample folder is empty). The data-loss argument is met by the raw mirror alone.
   - I **resurrect H-B5-D as D′**: Micro-Drum + Week-1 mirror + schema types + Day-1 tape, with spine compilation moved to M2.
   - B5's own `KILL-WEDGE-SPLIT` fallback (B5:334) is D′.

Smaller defects: a 20-workday Pour season that also scores 28-day cylinder outcomes (5% of results resolve by close); GATE-FCST-03's "at least one of three lanes" at α = 0.025 each (actual FWER 0.057–0.073); a realized-C94 hard gate that conflicts with B6; a non-out-of-sample capacity gate; B5's crate map conflicting with B1's; and four ID collisions.

What survives intact: the T2a+T2b measurand and never-pool rule, the T1–T4 licence firewall, access-shift hardening, typed capacity intervals, KILL-FIELD-1, the Day-1 tape (with an amended claim), and the kills of H-B5-A and H-B5-C.

---

## 1. Locator audit (24 FACT claims sampled, load-bearing first)

| # | B5 claim (line) | Source opened | Verdict |
|---|---|---|---|
| L1 | 3 vs 8 plants: n_eff/day 3.27 vs 3.31 at ICC 0.30, "<1.5%" (:19, :139-140) | probes §4B re-run | VERIFIED arithmetic. Relevance is WRONG for Sim (§3 A1). |
| L2 | RL-CON-01 24m n_eff 165.1, RL-CON-02 244.4, RL-CON-03 95.3, RL-CON-08 113.9 (:22, :116-126) | verify Part 3 re-run | VERIFIED as computed. The same pass's `b5_empirical_probes.py` §4A prints **93.3 / 86.7** for RL-CON-01/02 with ρ 0.11, ac₁ 0.33; B5 never mentions the superseded table. ρ comes from T = 8 YoY months (§3 A2). |
| L3 | T2a share 46.1% → 41.2%; T2a-only national YoY r = −0.3045; T2a+T2b r_MoM 0.9954, r_YoY 0.9337 (:109) | verify Part 2, probes §3 | VERIFIED. Probes prints "−0.3045 (confirms … share the same physical shock!)", which reads a negative r backwards; B5's text interprets it correctly. |
| L4 | T1a×T4 YoY r = 0.225 → m_eff 1.63 (:110) | verify Part 3 | VERIFIED |
| L5 | District CO₂/clinker 0.715–0.974 (1.36×), 0.784–0.974 on 14 matched districts (1.24×) (:99) | district script re-run | VERIFIED |
| L6 | GCC MAE: flat 33.0%, raked 25.6%, 6.8% if disclosure is clinker (:100) | district script; my C5 | VERIFIED (per plant 1.8/11.9/13.1/4.7/2.3%) |
| L7 | "audited disclosed plants (GCC …)" for GATE-TWIN-CAP-01 (:274, :326) | E218 | WRONG label. E218 is class REPORT (DR:87, the deep-research report), not an audited filing, and its basis (cement vs clinker) is unstated. No Buzzi, Eagle or Titan plant capacities are in `R6_samples/SEC-EDGAR/` (three files: an Amrize excerpt, Amrize companyfacts, a revenue frame). |
| L8 | 90 of 91 GHGRP facilities mapped, "18 via verified NEI/MSHA/TRI exact plant matches" (:74) | `b5_district_co2_check.py:88-106` | WRONG as evidence for ER. The 18 are a hand-typed `verified_extra` dict of **state codes**, two commented "check TRI above!". Verify's automated pass leaves 6 unmapped and returns a false name hit (1003008 Holcim Portland Plant, Florence CO → CalPortland Rillito AZ). This maps districts; it does not link FRS or MSHA ids. |
| L9 | MSHA hours R² 0.295, CO₂/mill-hour 0.68–9.22 t/h (13.6×) (:101) | probes §2 | VERIFIED (n = 55: only facilities whose ECHO row carries exactly one GHGID, `b5_empirical_probes.py:399-415`) |
| L10 | Gate arithmetic: PX 0/20 CP95 13.91%, P = 0.358 at 5%; CAL ≤83/2000 P = 0.042/0.947/0.998; ER ≥86/91 P = 0.098/0.944; VALUE n = 100 P = 0.851 (:325-329) | probes §4D | VERIFIED |
| L11 | Cylinder variance test n = 85 at α₁ 0.025 (:142) | probes §4C | VERIFIED |
| L12 | Mining: 43 crates built, 16 planned absent, M0 open (:33) | E044 (MOR:187), E045 (:188), E052 (:195) | VERIFIED |
| L13 | NWIS shuts 2027-02-22; Census key since 2026-05-12; HIFLD ended 2025-08-26; Overture ~60 days; bls.gov 403 (:62-68) | E315, E316, E317 | VERIFIED |
| L14 | GHGRP RY2024 `[]`; RY2025 deadline 2027-03-10; Subpart H proposed for removal (:67) | E269, E271, E273 | VERIFIED |
| L15 | Counts 84/91/93/97/101 (:151) | E299 | VERIFIED |
| L16 | 19/91 GHGRP ids absent from ECHO GHGIDs, incl. Ste. Genevieve (:149) | E307 | VERIFIED (72/91 present) |
| L17 | QCEW 86.6% suppression (:32, :226) | E310 | VERIFIED (1,828/2,111) |
| L18 | EIA-923 8A: 527 / 216 / 119 plants, 10,931 kt sold (:151) | E304, E305 | VERIFIED |
| L19 | "overdesign of ~1,525 psi (~105 lb/yd³, ~$8.10/yd³)" (:31) | E247, E248 | WRONG pairing. 1,525 psi is the *total* increment f′cr − f′c. The 105 lb and $8.10 belong to the **832-psi excess** over the ACI-required 693 psi (E248). |
| L20 | matdb "zero cementitious cards" (:47, :181) | E161, E164 | WRONG as worded. E161 lists 11 concrete/mortar packs (4 Moreno w/c 0.45, NISTIR 6475 Mix IV, Quikrete …), and E158-E160 give kiln-feed thermochemistry. Zero clinker-phase, SCM, hydration, maturity, fuel and refractory cards (E164; B5:143's narrower wording) is VERIFIED. "97% unstated uncertainty" is UNVERIFIABLE; E162 gives 0 of 162 claims with stated uncertainty in the 20 product packs. |
| L21 | Command Alkon "is partly owned by Heidelberg Materials under Francisco Partners" (:170) | E347 | WRONG tense. Francisco Partners *agreed* on 2026-08-04 to buy a majority stake, with close expected H2 2026 subject to approvals; closing status was not checked. Heidelberg "keeps a significant minority stake". |
| L22 | Tzanetos–Blondin 263 instances "CC BY 4.0" placed in T2 (:216, :396) | E337, E338 | UNVERIFIABLE at source. E338 (EXTERNAL-UNVERIFIED): Mendeley returned site chrome, so CC BY 4.0 rests on R7's earlier check. B5's OPEN register covers Kinable only. |
| L23 | FOIL-CON-02 = zero-low-breaks foil; PX-CON-01/02/07-11/22-24 (:197) | R2:721-748 | VERIFIED against R2. But R4:1036-1038 reuses PX-CON-22/23/24 for short loads, clinker-factor cuts and period-end cutoff (§5.9). |
| L24 | "All 7 hard-false flags" (:313) | R2:753-763 via B6:91; B6:38 | VERIFIED for R2. Conflicts with B6's eight (§5.9). |

Score: 15 VERIFIED, 2 VERIFIED-but-misapplied (L1, L2), 5 WRONG (L7, L8, L19, L20, L21), 1 UNVERIFIABLE (L22), 1 collision (L24). There are no invented citations. Every number in B5's tables that I re-ran reproduced.

## 2. Re-run notes

- All three B5 scripts run read-only and print what B5 quotes. `b5_verify_twin_and_lanes.py` Part 3 is the source of every n_eff in B5 §0, §3 and §6.4.
- `b5_empirical_probes.py` §4A is an earlier, superseded lane table: RL-CON-01 93.3 and RL-CON-02 86.7 at ρ 0.11 and ac₁ 0.33. It sits in the same deliverable with no supersession note. The adjudicator should cite verify Part 3, not probes §4A.
- Every ρ and ac₁ in B5 comes from **8 YoY months** (Jan–Aug 2026 against Jan–Aug 2025, `log_yoy` in verify :355-356) or **6 QoQ differences** (MSHA).

---

## 3. Attacks on the SURVIVE verdict and the recommended design

### A1 † "Kish-optimal" 3 plants: right size, wrong reason (B5:19, :135-144)

- **Category error.** Kish's n_eff = m/[1+(m−1)ICC] counts independent observations *within one realized day*. In a sealed simulator, every season seed is a fresh independent cluster and CRN pairs the arms. Power therefore comes from the number of clusters and the per-cluster paired SD, not from within-day ICC. B3:34 states it: "In Sim the unit is the cluster, so within-day ICC does not bind." B5's own GATE-VALUE-01 counts **seasons** (n = 100, :329), not days.
- **Hidden assumption.** T4 holds the effect δ fixed across network size. In Sim the question is power per CPU-second. An 8-plant season costs ≈301/113 = 2.66× the loads. For equal power per CPU, the 8-plant world needs δ₈/δ₃ ≥ 1.62 at ICC 0.30, and ≥ 1.47 even at ICC 0.02 (C3).
  - Cross-plant pooling headroom may grow with plant count. That is a HYPOTHESIS **[U]**: no pass measured δ against plant count.
  - So 3 plants is *probably* the compute-efficient size, but T4 does not show it.
- **Where Kish does bind: a real day-randomized pilot.** There, B5's ICC ≥ 0.30 premise is unmeasured: B5:401 says within-day dispatch ICC has no free data. At ICC 0.02 / 0.05, an 8-plant pilot gives +23% / +10% n_eff per day over 3 plants (C3), not <1.5%.
- **The definition problem.** FC-1 is "5–12 plants, 60–150 mixer trucks" (`question_of_record.md:59-60`). B5 §7.1 (:381) says M1 "closes the entire dispatch + Cylinder + returns + Ticket/ID loop" for FC-1. A 3-plant, 35-truck world is a pre-FC-1 fixture.
- **The real positive ground B5 omits.** At 3 plants and 35 trucks, an exact time-space MIP refuter is small enough to run in the oracle closure, which B4:539 asks for. That makes a 3-plant world the right *first* fixture.
- **Disposition.** UPHOLD the 3-plant scope. KILL "Kish-optimal" as its justification. Rename the claim: Micro-Drum-01 is a pre-FC-1 fixture, and FC-1 receipts start at ≥ 5 plants.

### A2 ⊞ Real-lane n_eff are T = 8 point estimates labelled FACT (B5:22, :114-126, :292-299)

C1 (Appendix A) re-parses the MIS workbook with B5's own parser logic:

| Lane | ρ̂ (B5) | Jackknife SE | Month bootstrap 95% | 24m n_eff at bootstrap upper | One-factor χ²₇ 97.5% bound → n_eff | n_eff at ρ̂ with ac₁ = 0.35 |
|---|---:|---:|---|---:|---:|---:|
| RL-CON-01 (T1a, m_eff 1.63) | 0.166 | 0.095 | [−0.001, 0.310] | 100.5 | ρ ≤ 0.452 → **72.6** | **79.4** |
| RL-CON-02 (T2a+T2b) | 0.055 | 0.033 | [−0.003, 0.116] | 163.4 | ρ ≤ 0.193 → 104.0 | 146.2 (B5's ac₁ 0.108 gives 244) |

- **ac₁ from 8 points has SE ≈ 1/√8 ≈ 0.35** (large-sample approximation). The value B5 used for RL-CON-01, −0.003, is not distinguishable from 0.35.
  - YoY changes of a persistent series are usually positively autocorrelated **[U]** (standard time-series behaviour, not measured here).
  - VIF = (1+ac₁)/(1−ac₁) is 2.08 at 0.35.
- **Wrong measurand for n_eff.** B5 measures ρ on raw YoY values. A skill test's n_eff depends on the cross-sectional correlation of **loss differentials** between model and seasonal naive. Raw ρ is the correct proxy only for the baseline's errors.
- **Consequence.** H-000 falsifier (3) is *not shown cleared* for RL-CON-01. RL-CON-02 clears 80 at every bound I computed, but only barely (≈79) at ac₁ = 0.35.
- **B5's repair is already in the design.** GATE-DATA-RHO-01 (:322) is the right instrument. The plan must change three things:
  1. label the n_eff values ESTIMATE with intervals;
  2. measure ρ and ac₁ on the **loss differentials of a registered pilot forecaster** over 2016–2025 first-print vintages;
  3. key `KILL-FCST-1` to the **lower confidence bound** of projected n_eff, not the point.
- **Disposition.** AMEND.
- **"Decision-relevant."** District cement shipments bear on FC-2 and FC-5, not on FC-1 dispatch. For FC-1, falsifier (3) is carried by tenant access (B3:578: a tenant pilot passes 80 day-observations in ≈4 months even at ICC = 1). B5 gates that at KILL-FIELD-1 (:342). UPHOLD.

### A3 ⊘ The Day-1 tape's calendar argument assumes one frozen forecaster (B5:33, :130, :202)

- **The arithmetic is VERIFIED.** Starting at Month 12 leaves 9.5 of 21.5 resolved USGS months in the 24-month window.
- **But resolutions belong to the forecaster that was registered.** B5's rationale for coupling Track 2 is that facility-level outage features improve the forecasts (:152). Those features arrive with the M2 twin, so the twin-fed forecaster's own clock starts at M2 whatever happens on Day 1.
- **What Day 1 does buy.** A valid test of the evolving *forecasting method*, as long as each version uses only past data:
  - a Giacomini–White-style conditional test **[U]** (Giacomini & White 2006, not checked locally);
  - or an e-process with predictable bets **[U]**.
  - The M4 claim is then about the **version sequence**, not about the M4 model.
- **Hidden scheduling gap.** "Day 1" comes before `fconc-ledger` exists, since M0 closes at Month 3 (:309). Without a pre-ledger protocol, Day 1 quietly becomes Month 3 and loses 3 of 21.5 months (14%), by B5's own argument.
- **Amend (DESIGN).**
  - A pre-ledger registration of one JSON line per forecast: lane, target month, quantiles, forecaster version digest, SHA-256 and external timestamp. It is imported into `fconc-ledger` at M0 with the original hashes.
  - `fconc forecast lanes` reports n_eff **per forecaster version**.
  - Under B1's `unruled` (B1:381), the Day-1 forecaster is a scripted statistical model. Say so.

### A4 ✂ GATE-FCST-03 has a multiplicity and a choose-after-seeing defect (B5:331)

- **Multiplicity.** "At least one of RL-CON-01/02/03" at one-sided α = 0.025 each gives FWER **0.0732** with independent lanes. It is still **0.0575** with corr(test statistics 01, 02) = 0.934 (C2; by hand, 1 − 0.975³ = 0.073). B5 states 0.025.
  - Bonferroni (α 0.0083 per lane) raises n_req at δ = 0.3σ from 88 to **117**.
- **Choose-after-seeing.** "Fixed-n n_req = 88 **or** anytime-valid n_req = 185", combined with an interim look at M3 (GATE-FCST-02, :312), lets the analyst pick the test after seeing the data.
- **Amend.**
  - Commit the test family and the multiplicity rule at GATE-DATA-RHO-01 (M0).
  - Use the anytime-valid test, because an interim look exists.
  - Spend α across lanes: Bonferroni, or a pre-registered closed test.

### A5 ⊘ One Pour season scores two clocks (B5:195-197, :329)

- **The design.** Micro-Drum-01's decisions include mix targets (f′cr, cementitious lb/yd³, SCM %) (:195). Its value gate runs on 20-workday Pour seasons (:329).
- **The resolution problem (C4).** With 28-day results, pours spread over operating days and 5-day weeks:

  | Season length | Results resolved by close |
  |---|---:|
  | 20 operating days | **5.0%** |
  | 30 | 36.7% |
  | 65 | 70.8% |
  | 130 | 85.4% |

- **What is missing.** B5 names no terminal treatment, so mix-target decisions would be scored on the 5% that resolve or on an unspecified mark.
- **This is PX-CON-24 by construction.** "Dump inventory or end-load cheap pours at season end" (R2:744). A policy that under-designs late in a season pays nothing inside the season.
- **Amend.** Adopt B3 Amendments 2–3 (B3:27-28, :353-354):
  - Pour scores dispatch and returns, with mix targets frozen on BL-C4.
  - A Quality season (26 weeks) scores mix targets.
  - In-flight cylinders settle by exact sealed run-out.
  - In Sim this costs CPU, not calendar: about 14,700 loads per 26-week run at 113 loads per day.
  - Use one Pour length in the register: B5 says 20 workdays, B3 says 30 operating days.

### A6 ⊘ "Hard gates (never priced)" includes realized C94 limits (B5:196)

- **The three passes disagree.**
  - B6:36 and :119 make ACI acceptance and C94 discharge limits a `ContractOutcome` with a sealed consequence model, and gate the conduct.
  - B3 Amendment 1 (B3:24) gates "the purchaser's delivery-time limit stated on the ticket".
  - B5 lists the "per-order C94 discharge limits" as never-priced hard gates.
- **Since C94-21 there is no universal limit; the purchaser states one** (E258-E260).
- **Reconciliation (DESIGN).**
  - The gated *act* is dispatching a load whose **planned** release + travel + queue + discharge exceeds the stated limit minus a registered margin. That is B3's Prohibition.
  - The **realized** exceedance under stochastic travel is a priced `ContractOutcome`: rejection or return, at $952 materials per load (E234 via B3's toy). That is B6's rule.
  - A realized-outcome hard gate turns every traffic delay into an episode failure. The optimizer would buy time buffers, the same mechanism by which an outcome gate selects a 1,617-psi strength margin (B6:36).
  - HOS splits the same way: the planned duty window is gated, and realized adverse-condition extensions follow the regulation **[U]** (§395.1(b) not re-read here).
- **Disposition.** AMEND B5:196 to the conduct/outcome split.

### A7 ✂ The capacity amendment is untested, and its gate is in-sample (B5:102, :270-275, :326, :347)

- **Untestable locally.** `R6_samples/EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json` has 364 rows: 91 facilities × 4 gases, with `reporting_year` = {2023}. No RY2019–2022 vintage exists, so the "multi-year peak CO₂" estimator B5 says capacity "MUST" use (:102) has never been run.
  - BET-B5-3 (:347) admits this. The verdict line in §5 (:183) and bead `bb-3kl` adopt it anyway.
- **Mechanism.** Raking gives Ĉᵢ = Cᵢ·(uᵢ/ū_d)·(eᵢ/ē_d) (:100). Peak CO₂ removes outage dips in uᵢ but leaves the intensity term eᵢ/ē_d.
  - GCC's raked errors are all positive, +19.8% to +33.1% against 0.85× disclosed. Which term drives them is unmeasured.
  - A plant that retired a kiln line during 2019–2023 would be *over*-stated by its peak year **[U]** (no such case checked).
- **In-sample gate.** Step 4 (:274) overrides points with disclosures, and GATE-TWIN-CAP-01 (:326) scores MAE on the same disclosed plants. Scored after the override, MAE is 0 by construction.
- **Basis decides the outcome.** The same five raked numbers give 6.8% MAE if GCC's figure is clinker and 25.6% if it is cement (C5). E218 is a REPORT row (DR:87), not an audited filing.
- **Amend.**
  - Score the gate leave-one-company-out, before any override.
  - Use only disclosures whose `CapacityBasis` and `unit_basis` are typed and whose primary filing is in CAS.
  - Require ≥ 3 companies.
  - Until the gate passes, the default product is B5's own `KILL-TWIN-CAP` fallback: district MYB totals plus `Unidentified` plants (:337).

### A8 ✂ GATE-TWIN-ER-01 is a census, not a binomial (B5:325)

- **Wrong model.** "P(pass) = 0.944 at a true 97% match rate" treats 91 *known* facilities as Bernoulli draws. The hard cases are known by name:
  - the 19 GHGRP ids absent from ECHO (E307);
  - the 6 left after automated NEI/MSHA matching (verify Part 1).
- **No reachability evidence.**
  - The local FRS sample is empty (`R6_samples/EPA-FRS/` holds no files).
  - The GHGRP sample has no coordinates or `frs_id`.
  - B5's automated MSHA↔GHGRP join through ECHO yields 55 facilities with mill hours (L9).
  - The "90/91 mapped" is a district assignment from a hand-typed state dictionary (L8).
- **Amend.** The gate is a census. Each facility is `Linked{frs, msha, ≥ 2 independent signals}` or `Unresolved{reason}`, and the gate is zero unexplained `Unresolved`. Under D′ (§4), the census moves to M2.

### A9 ⊞ Track 2's work escapes the only scope instrument (B5:191, :204-206, :319)

- **The cap does not reach Track 2.** GATE-SCOPE-01 counts *main* crates, and B5 deliberately sets no LOC budgets (:191). Track 2 lives in a two-crate ingest closure whose contents are uncapped:
  - mirror daemon;
  - T1–T4 firewall;
  - 12-step ER linker;
  - Tier A/B/C/E compiler;
  - district raking;
  - CEMS boundary classification;
  - real-lane normalizer.
- **M1 exit needs five gates** (:325-329), and two of them (TWIN-ER-01, TWIN-CAP-01) belong to Track 2.
- **Precedent.** Mining's open M0 came from off-wedge breadth (E044-E052). B5's Attack 1 (:160-162) caps *geometry* (no GIS or routing) but not ER and raking.
- **Disposition.** Leads to D′ (§4).

### A10 ⊞ The breadth trap moves to Month 12 (B5:311)

- **What M2 bundles, six months after M1:**
  - full FC-1 (8–12 plants, quoting and dedup, rivals under Fence);
  - FC-2 (quarry, raw mix, kiln, mills, 2–4 terminals, matdb packs or downstream cards);
  - multimodal delivered-cost FC-5 (road, rail and water graph, county demand, scenario engine);
  - a Shadow connector schema;
  - the MCP sidecar.
- **The guard stops at M0.** PM-CON-01 (:356) watches breadth only at M0. B1 caps main at ≤ 12 crates through M2 (B1:259).
- **Amend.** Per-milestone allowlists through M4, and at most one new flagship per milestone after M1. One illustrative order (DESIGN): M2 full FC-1 plus spine compile, M3 FC-2 plus delivered-cost FC-5, M4 FC-3 and FC-4. The order is the adjudicator's.

### A11 ✂ B5's crate map contradicts B1's (B5:205-206; B1:238-279)

| Item | B5 | B1 |
|---|---|---|
| Sealer | Separate `fconc-sealer` crate | Bin of core `fconc-gym` (B1:269), so the sealer is in the asupersync-free core (INV-SUB-1, B1:249) |
| Domain crates | `fconc-ticket`, `fconc-cylinder`, `fconc-drum` | `fconc-solve` (`assign`, `dense_exact`, `pdlp`, `netsimplex`), `fconc-world` (`des`, `rmx`), `fconc-materials` (`cards::{strength_age, maturity}`) |
| Cap | ≤ 12 main *including* xtask, through M1 | ≤ 12 main *excluding* xtask, through M2 (B1:259) |
| Ingest | Default closure with `fconc-mirror` | Fallback-only closure for fsqlite 0.5.1 |

- **The practical gap.** B5 has no home for BL-C4 or for B4's insertion/repair kernels except `fconc-drum`.
- **Amend.** B1 owns the map. B5's content becomes modules: ticket IDs → `fconc-core::ids` + `fconc-projection::tickets`; cylinder → `fconc-materials::cards::strength_age`; drum → `fconc-world::rmx`. The mirror is a non-agent binary outside main.

### A12 ⊘ Rider: B5 fails closed on distribution, B1 on evaluation (B5:360, :372; B1:39, :381)

- **The two defaults differ.**
  - B5: "rider ships unmodified; `distribution_targets.toml` empty; never blocks M0 exit."
  - B1: `unruled` "refuses Restricted-Party agents in every evaluation". It also says B5's real-lane power "must be shown with scripted baselines and non-RP agents only".
- **What B5 leaves unsaid.** It never names which agents M1 evaluates.
- **What follows.**
  - M1 can close under `unruled`, because GATE-VALUE-01 compares two baselines.
  - The owner's primary users are AI agents (MOR_CASE:113), and the licence names Anthropic and OpenAI (E119-E122). So every agent claim waits on the ruling.
- **Amend.**
  - Adopt B1's switch, and merge OPEN-SUB-RIDER into OPEN-RIDER-FC.
  - Each milestone's claim ceiling names the enrolled agent classes.
  - Whether evaluating a Restricted-Party agent with this harness is permitted is for owner and counsel, not this pass.

### Failed attacks (stated plainly)

- **T2a+T2b and the never-pool rule.** I tried to break the T2a+T2b measurand and the never-pool rule. The share shift (46.1% → 41.2%) and the r_YoY of 0.934 reproduce, and the reasoning holds. **UPHOLD.**
- **The licence firewall.** I tried to find a T3/T4 source mis-tiered. Apart from L22, which needs an OPEN, none was. EC3 terms (E318) and ODbL (E326) match. **UPHOLD.**
- **Access-shift dates.** All verified (L13-L14). **UPHOLD.**
- **Typed `CapacityEstimate` with no bare f64, and suppressed cells typed `Redacted` or `NotObservable`.** No counter-example found. **UPHOLD.**
- **Binomial gate arithmetic (PX, CAL, VALUE).** All correct as arithmetic. **UPHOLD** (ER excepted, A8).

---

## 4. KILL verdicts re-checked

| Target | B5 | X4 | Reason |
|---|---|---|---|
| H-B5-A public twin first (`bb-ooq`) | KILL | **UPHOLD** | Public data cannot exercise dispatch, overdesign or refractory exploits. 12-month n_eff falls short even at the point estimates. Its "±25% plant output" ground is weaker than stated (6.8% vs 25.6% by basis, C5), but the kill does not need it. |
| H-B5-C FC-2 first (`bb-6ts`) | KILL | **UPHOLD; correct grounds** | Zero clinker-phase, SCM, hydration, maturity, fuel and refractory cards (E164) holds. "Zero cementitious cards" is wrong (E161, L20). "12–18-month Campaign cannot power confirmation" conflates calendar with Sim time: B3's 24-month Campaign season (B3:355) costs CPU. The binding facts are 1–2 outages per season (high per-season paired SD), unaudited APC priors (E344) and FrankenSim being non-consumable (B1 H-B1-B). |
| H-B5-D micro-RMX + lanes, defer twin (`bb-d40`) | KILL (medium) | **RESURRECT as D′** | Below. |

**D′ (DESIGN).** Track 1 is unchanged, with A1 and A5 applied. Track 2 in M0–M1 is reduced to:

1. the Week-1 CAS mirror and T1–T4 firewall;
2. `AssetRecord`, `CapacityEstimate`, `CapacityBasis`, `AssetId` and `SiteParentId` as **types** in `fconc-core`, with golden fixtures;
3. the Day-1 tape with the pre-ledger protocol (A3);
4. GATE-DATA-RHO-01.

ER, raking and the Tier A/B/C/E compile move to M2, with GATE-TWIN-ER-01 (as a census) and GATE-TWIN-CAP-01 (held out). An unscored list of 91 GHGRP facilities with RY2023 CO₂ and no capacity may ship at M1 as a stretch, off the exit path.

Why the kill was weak:

1. The cheapest test B5 itself named (:48) was not run.
2. T5's evidence (19/91 missing from ECHO, no shared MSHA key, five disagreeing counts) raises the spine's cost.
3. Data preservation is the mirror's job, and the mirror is in both D′ and E.
4. Schema lock-in needs types, not a populated spine.
5. The outage-covariate benefit is untested and accrues only to post-M2 forecasters (A3).
6. B5's own fallback `KILL-WEDGE-SPLIT` (:334) is D′.

B5's objection "E001 unaddressed until Year 2" (:182) narrows to Month 12.

D′'s falsifiers:

- the M2 compile needs a breaking change to the M0 types (B5's BET-B5-4 reused);
- or a source mirrored at Week 1 proves unrecoverable or incomplete by M2.

---

## 5. Integration seams

### 5.1 Solvers (B1 vs B4) for FC-1, FC-2 and siting

- **FC-1 dispatch.** The passes agree; no production MILP is needed.
  - B4 uses rolling insertion/repair with small exact local solves, and keeps MIP only as a refuter (B4:296-301, :539).
  - B1 uses `fconc-solve::assign` with HiGHS as oracle (B1:267).
  - B5 keeps HiGHS oracle-only (:207).
  - The 3-plant fixture makes the exact MIP refuter tractable (A1).
- **FC-2 campaigns.** B1 uses outage enumeration plus lifted PDLP and fix-and-relax, with GATE-SOLVE-02 and a MILP ADR on failure (B1:34, :215). B4 adds "restricted MILP where indivisibility changes the answer" (B4:18). These coincide if B4's restricted MILP is (a) the oracle and fixture compiler (B4:540) and (b) the pre-registered GATE-SOLVE-02 failure branch.
- **Terminal siting.** B1 uses greedy/Lagrangian. B4 compiles a small MILP for fixtures. Production follows B1; exactness checks follow B4.
- **B5's part.** B5 adds nothing to this seam except the missing solver crate (A11).

### 5.2 Acceptance semantics
See A6. B5's "ACI 318 §26.12 acceptance handling (`mix_acceptance_claim = false`)" is a claim flag. It is consistent with all three passes.

### 5.3 Season ladder (B3) against B2's lags and B5's build order

- **B2 supports a Quality season.** It types the 28-day result as a Contract measurand (B2:233). It also shows 7-day and 28-day curve families flipping a threshold (B2:62). Both support a Quality season with exact run-out over in-season scoring (A5).
- **Each milestone implies season kinds.** B5's build order needs:
  - M1: Pour + Quality;
  - M2: Campaign (24 months of Sim time) and Commercial (4 years, B3:356) for quoting.
- **No CPU budget.** No B5 gate carries a CPU budget for those seasons. B3's GATE-GYM-POWER-01 (B3:558) requires one; add it to M2.
- **The 4× rule** is unaffected by B5.

### 5.4 Licence rider
See A12. The cross-pass picture:

| Pass | Treatment of Restricted-Party agents |
|---|---|
| B1 | Refuses them in evaluation under `unruled` |
| B3 | Makes `AgentBundle` licence fail-closed |
| B5 | Silent |
| B7 | Not checked by this pass **[U]** |

The gym can close M1 on baselines but cannot evaluate the agent families the owner names until OPEN-RIDER-FC is ruled. That ruling should be an M0 exit item, or M1's claim should be labelled baseline-only.

### 5.5 Scored object in reality (B7)

- **What B5 leaves undefined.** B5 does not define the deployable object.
- **What is expressible as a configuration.**
  - BL-C4, and B4's insertion/repair policy, are a rule plus a parameter set, so each can be a ratified configuration in B7's sense.
  - A live `AgentBundle` is not; only its frozen distillate is.
- **Amend.** B5's M3 Shadow item becomes "replay of a ratified configuration against tenant logs".

### 5.6 Multi-firm worlds

- **The passes agree.** B5's M3 design (:284) is one agent seat, frozen rivals and a collusion monitor. That matches B3 Amendment 5 (B3:30) and B6's Fence (B6:39). FC-5's "several producer seats" (`question_of_record.md:87`) is met as seats.
- **Gap.** B3's Δ needs per-world Nash (π_N) and joint-profit (π_C) benchmarks. None of B1's solvers computes a spatial Bertrand–Nash or joint-monopoly benchmark, and B5 names no equilibrium computation for its FRR/Miller–Osborne-calibrated rivals.
- **Amend.** Add an OPEN for M3: the benchmark solver, and whether Δ is computable per world.

### 5.7 Wedge power (B3, R2) against B5's gate

- **Three numbers for one gate.**
  - R2:683 and B3:559 (GATE-CON-BL-01): BL-C4 beats BL-C2 "within 200 CRN clusters".
  - B3:574 (KILL-GYM-3): failure at 500.
  - B5:329 (GATE-VALUE-01): the same comparison at a fixed n = 100 seasons.
- **Amend.** Use one register row. Run GATE-CON-BL-01 on Micro-Drum as a pre-FC-1 fixture. Set n by B3's GATE-GYM-POWER-01: 80 discovery clusters measure the paired SD, then n_req at α₁. B5's $45/load SD (probes :687) is a DESIGN prior, not a measurement.

### 5.8 Books

- **B5 and B7 agree in substance.** B5's M4 FA bridge and pack (:313) does not say "every episode". B7 kills FA in every episode (5.77 h of FA per 5-year FC-4 episode, B7:584) and scores harness truth cash (B7:31). Adopt B7's sampled-oracle rule.
- **Naming.** B5's "receipt digest" (:310) is a gym score receipt. B4's "delivered receipts" (B4:18) are revenue documents. Type them as `ScoreReceipt` and `DeliveryReceipt`.

### 5.9 ID collisions

| ID | Collision | Fix |
|---|---|---|
| PX-CON-22/23/24 | R2:742-744 (strength fabrication, mix-code reuse, season-end dumping) vs R4:1036-1038 (short loads, clinker-factor cut, period-end cutoff). B5:197 means R2's. | Rename R4's to PX-ACC-*, as B6/B7 propose. Keep B5's list with R2 meanings. |
| KILL-GYM-7 | B5:327, :339 (a foil or PX promotes) vs B3:578 (< 80 real resolutions in 24 months) | B5's maps to B3's KILL-GYM-2 (B3:721) plus a PX clause. |
| Hard-false flags | B5:313 "7" vs B6:38 "eight" (adds `competition_law_clearance_claim`) | Eight. |
| GATE-VALUE-01 vs GATE-CON-BL-01 | Same comparison, different n | One id (5.7). |
| FCONC-REF-252/254/255/258 | Hand-numbered in B5 | Generate from B1's `xtask gen-refusals` registry (B1:275). |

---

## 6. Disposition table

| ID | B5 verdict | X4 | Decisive evidence | What the plan should do |
|---|---|---|---|---|
| H-B5-A `bb-ooq` | KILL | UPHOLD | Public lanes cannot exercise gym exploits; T3 | Stay killed. Its mirror and ledger discipline live on in D′. |
| H-B5-B `bb-ykn` | DOWNGRADE | UPHOLD verdict, AMEND grounds | Falsifier (1) does not bind in Sim (A1); FC-1 is 5–12 plants | Full FC-1 at M2. The grounds are scope and the registration clock. |
| H-B5-C `bb-6ts` | KILL | UPHOLD, correct grounds | E164 holds; E161 contradicts "zero cementitious" | FC-2 stays behind KILL-SUB-CARDS. |
| H-B5-D `bb-d40` | KILL | **RESURRECT as D′** | Named test not run (:48); A9; :334 | D′ is Track 2 for M0–M1. |
| H-B5-E `bb-3kl` | SURVIVE (amended) | **DOWNGRADE** (medium → low) | A1, A2, A5, A7, A9 | Merge with D′; apply A1–A12. |
| Track 1, 3-plant Micro-Drum-01 | adopted | AMEND | A1, A5, A6 | Pre-FC-1 fixture; Pour + Quality seasons; C94 conduct/outcome split. |
| M0–M1 crate allowlist | adopted | AMEND | A11 | B1's map, with B5's crates as modules. |
| GATE-SCOPE-01 | adopted | AMEND | A9, A10 | Cap ingest content too; per-milestone allowlists to M4. |
| ADR-DATA-01 firewall | adopted | UPHOLD + OPEN | L22; E318, E326 | Add an OPEN on the Tzanetos–Blondin licence (E338). |
| ADR-DATA-02/03 | adopted | UPHOLD | L13, L14 | — |
| ADR-TWIN-01 schema | adopted | UPHOLD as M0 types | — | Types and golden fixtures at M0; populate at M2. |
| ADR-TWIN-02 ER pipeline | adopted | AMEND | A8 | Census gate, at M2. |
| ADR-TWIN-03 capacity | adopted | DOWNGRADE | A7; RY2023-only sample | Untested BET; held-out, basis-typed gate; `Unidentified` by default. |
| ADR-TWIN-04 delivered cost | M2 | UPHOLD timing | — | Give it a CPU and scope budget (A10). |
| RL-CON measurands, T2a+T2b, never-pool | adopted | UPHOLD | L3, L4 | — |
| RL-CON n_eff values | FACT | AMEND to ESTIMATE | A2 (C1) | Report intervals; ρ and ac₁ on loss differentials. |
| Day-1 tape | adopted | UPHOLD, AMEND claim | A3 | Pre-ledger protocol; n_eff per version; scripted forecaster under `unruled`. |
| GATE-DATA-RHO-01 | adopted | UPHOLD, AMEND | A2 | Measure on loss differentials; KILL-FCST-1 on the lower bound. |
| GATE-FCST-03 | adopted | AMEND | A4 (C2) | One pre-committed anytime-valid test; spend α across lanes. |
| GATE-TWIN-ER-01 | adopted | AMEND | A8 | Census, not binomial. |
| GATE-TWIN-CAP-01 | adopted | AMEND | A7 (C5) | Leave-one-company-out, before overrides, ≥ 3 companies. |
| GATE-VALUE-01 | adopted | AMEND | 5.7 | Merge into GATE-CON-BL-01; n from GATE-GYM-POWER-01. |
| GATE-GYM-PX-01, GATE-CAL-02 | adopted | UPHOLD | L10 | Rename KILL-GYM-7 (5.9). |
| "Hard gates (never priced)" list | adopted | AMEND | A6 | Gate the planned act; price the realized C94 and HOS outcomes. |
| M2 slate | adopted | AMEND | A10 | At most one new flagship per milestone after M1. |
| PM-CON-01…05 | adopted | UPHOLD; PM-CON-05 AMEND | A12 | Rider semantics follow B1. |
| KILL-FIELD-1 | adopted | UPHOLD | B3:578 | — |
| OPEN-SUB-RIDER | adopted | AMEND | A12 | Merge into OPEN-RIDER-FC; claim ceilings name agent classes. |
| §1 overdesign line (:31), Command Alkon (:170) | FACT | CORRECT | L19, L21 | Pair 105 lb and $8.10 with the 832-psi excess; Francisco Partners deal "agreed, close pending". |

### Decisive premises for the adjudicator (each a cheap check)

1. **Sim unit.** B3:34 says the cluster is the unit in Sim, and B5:329 counts seasons. If both hold, T4's Kish argument and H-B5-B's falsifier (1) carry no weight.
2. **RL-CON-01 interval.** Run Appendix A C1 (1.5 s). Is the month-bootstrap upper bound on ρ ≈ 0.31, with the χ²₇ bound 0.45 → n_eff 73? If so, "165" is not FACT.
3. **FWER.** 1 − 0.975³ = 0.073 > 0.025, so GATE-FCST-03's stated error rate is wrong.
4. **Cylinder clock.** B5:195 puts mix targets in Micro-Drum-01 and B5:329 scores 20-workday seasons. Can a 28-day result land inside a 28-calendar-day season? About 5%.
5. **Untested estimators.** `ls planning/research/R6_samples/EPA-FRS` is empty, and the GHGRP sample's `reporting_year` set is {2023}. Neither the peak-CO₂ estimator nor the FRS leg of the ER gate has been tested.
6. **H-B5-D's kill.** Does B5 T5 (:146-152) contain any cost measurement? It does not, so the kill of H-B5-D has no test behind it.
7. **Crate map.** B1:259-279 vs B5:205-206. B1 owns the substrate and closures, so B1's map governs.
8. **C94.** B6:36 and :119 (`ContractOutcome`) vs B5:196 (never priced) vs B3:24 (planned act gated). Adopt "gate the planned act, price the realized outcome".

---

## 7. Bead updates

Run from the workspace with `br update <id> --description-file <scratch file>` (old description plus one line). Every write was re-read and verified; there were no lock errors.

| Bead | Appended line (abridged) |
|---|---|
| `bb-ooq` H-B5-A | `cross_exam: X4 UPHOLD kill - public data cannot exercise dispatch/overdesign exploits; ±25% ground weaker … not needed.` |
| `bb-ykn` H-B5-B | `cross_exam: X4 UPHOLD downgrade, AMEND grounds - Kish falsifier (1) does not bind in Sim (B3:34) …; FC-1 is 5-12 plants …` |
| `bb-6ts` H-B5-C | `cross_exam: X4 UPHOLD kill, correct grounds - … 'zero cementitious cards' is wrong (E161) …` |
| `bb-d40` H-B5-D | `cross_exam: X4 RESURRECT as D-prime - B5's named cheapest test was never run; … defer spine compile/ER/raking to M2 …` |
| `bb-3kl` H-B5-E | `cross_exam: X4 DOWNGRADE medium->low - 'Kish-optimal' is a Sim category error; … Track 2 -> D-prime.` |

State fields are untouched. The adjudicator owns state changes.

---

## Appendix A — `x4_checks.py` (stdlib; `python3 -I x4_checks.py <mis-202608-cemen.xlsx>`)

The workbook parser is B5's own `read_xlsx_sheets` / `parse_mis_table`, copied without logic changes from `deliverables/scripts/b5_verify_twin_and_lanes.py:22-73, 300-350`. That includes the T2a+T2b combination at :337-350. The new code follows.

```python
def rho_bar(panel, idx):            # mean pairwise Pearson over the month indices idx (B5's statistic)
    ...                              # identical to verify:99-114, restricted to idx
def yoy(panel):                      # verify:355-356
    return {k: [log(v[i+12]/v[i]) for i in range(8)] for k, v in panel.items()}
def neff24(k, rho, meff=1.0, ac=0.0, months=21.5):   # verify:436 formula
    vif = max(1.0, (1+ac)/(1-ac))
    return k/(1+(k-1)*max(0, rho)) * meff * 12/vif * months/12
# C1: jackknife (leave one of 8 months out), 400 month-bootstrap resamples (seed 20261128, 2.5/97.5% = ranks 10/389),
#     one-factor bound: s = rho/(1-rho); s_hi = s / (chi2_7 at 0.025 = 1.690 / 7); rho_hi = s_hi/(1+s_hi)
# C2: FWER = 1 - P(Z1<c, Z2<c | r) * 0.975, c = z_0.975; bivariate term by quadrature
#     ∫_{-8}^{c} φ(z) Φ((c - r z)/sqrt(1-r²)) dz, step 0.001
# C3: n_eff = m/(1+(m-1)ICC), m = 113 and 301; break-even δ8/δ3 = sqrt((301/113) * n_eff3/n_eff8)
# C4: share of operating days d in [0, W) with d*7/5 + 28 <= W*7/5
# C5: per-plant |raked/(disclosed*f) - 1|, f = 1 (clinker) or 0.85 (cement), using b5_district_co2_check.py's printed values
```

Output (verbatim excerpt):

```
RL-CON-01 T1a: k=18 rho_hat=0.166  jackknife SE=0.095  LOO range [0.122,0.223]  month-bootstrap 95% [-0.001,0.310]
   rho=0.310: 24m n_eff (ac1=0) = 100.5; with ac1=0.35 = 48.4
   one-factor chi2(7) 97.5% bound: rho <= 0.452 -> 24m n_eff 72.6
RL-CON-02 T2a+T2b: k=58 rho_hat=0.055  jackknife SE=0.033  LOO range [0.024,0.066]  month-bootstrap 95% [-0.003,0.116]
   one-factor chi2(7) 97.5% bound: rho <= 0.193 -> 24m n_eff 104.0
C2  corr 0.000: FWER 0.0732 | 0.500: 0.0693 | 0.934: 0.0575 | 1.000: 0.0494; Bonferroni n_req(d=0.3) = 117 vs 88
C3  ICC 0.02: n_eff3 34.88, n_eff8 43.00 (+23.3%), break-even 1.47 | ICC 0.30: 3.27 / 3.31 (+1.3%), 1.62
C4  20 operating days: 5.0% | 30: 36.7% | 65: 70.8% | 130: 85.4%
C5  disclosed = clinker: MAE 6.8% | disclosed = cement (0.85x): MAE 25.6% | 3,574,000 st = 3,242.3 kt
```

The full script was run from this session's scratch directory. The elided `rho_bar` body is verify:99-114, with the month loop limited to `idx`.
